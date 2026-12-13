//! First-run setup. Keep answers in memory until the user accepts a preview
//! calculated by the same coach as the dashboard.

use dioxus::prelude::*;
use openmacro_core::bmr::{ActivityLevel, BodyStats, Sex};
use openmacro_core::nutrients::NutrientProfile;
use openmacro_core::targets::MacroTargets;
use openmacro_core::units::CM_PER_INCH;

use super::dashboard::MacroDial;
use super::weigh_in::parse_weight;
use super::{FOOD_ART, Icon, fmt0, grouped};
use crate::back::use_back_handler;
use crate::prefs::{EnergyUnit, PREFS, Setup, WeightUnit};
use crate::state::{AppState, CoachSnapshot, Data, Goal, Profile, current_hour, today};

type Validation<T> = Result<T, &'static str>;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Aim {
    Lose,
    #[default]
    Maintain,
    Gain,
}

impl Aim {
    fn label(self) -> &'static str {
        match self {
            Self::Lose => "Lose",
            Self::Maintain => "Maintain",
            Self::Gain => "Gain",
        }
    }

    fn rate(self) -> f64 {
        // Same initial rates as the goal editor in Plan.
        match self {
            Self::Lose => -0.5,
            Self::Maintain => 0.0,
            Self::Gain => 0.25,
        }
    }
}

#[derive(Clone, Default)]
struct Answers {
    sex: Option<Sex>,
    age: String,
    height: String,
    weight: String,
    weight_unit: WeightUnit,
    energy: EnergyUnit,
    activity: Option<ActivityLevel>,
    aim: Aim,
    target: String,
    weigh_in: bool,
}

fn decimal(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    text.bytes()
        .all(|b| b.is_ascii_digit() || b == b'.')
        .then(|| text.parse().ok())
        .flatten()
}

fn convert(text: &mut String, factor: f64) {
    if let Some(value) = decimal(text) {
        *text = format!("{:.2}", value * factor)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
    }
}

impl Answers {
    fn switch_units(&mut self, next: WeightUnit) {
        if self.weight_unit != next {
            let factor = next.from_kg(self.weight_unit.to_kg(1.0));
            convert(&mut self.weight, factor);
            convert(&mut self.target, factor);
            convert(
                &mut self.height,
                if next == WeightUnit::Pounds {
                    1.0 / CM_PER_INCH
                } else {
                    CM_PER_INCH
                },
            );
            self.weight_unit = next;
        }
    }

    fn stats(&self) -> Validation<BodyStats> {
        let sex = self
            .sex
            .ok_or("Select the sex used for your starting estimate.")?;
        let age = self
            .age
            .trim()
            .parse::<u8>()
            .ok()
            .filter(|age| (18..=120).contains(age))
            .ok_or("Enter an age from 18 to 120. Guided targets are for adults.")?;
        let height_cm = decimal(&self.height)
            .map(|n| {
                if self.weight_unit == WeightUnit::Pounds {
                    n * CM_PER_INCH
                } else {
                    n
                }
            })
            .filter(|cm| (60.0..=275.0).contains(cm))
            .ok_or(if self.weight_unit == WeightUnit::Pounds {
                "Check your height in total inches."
            } else {
                "Check your height in centimetres."
            })?;
        let weight_kg = parse_weight(&self.weight, self.weight_unit)
            .ok_or("Check your current weight and the selected units.")?;
        Ok(BodyStats {
            sex,
            age_years: f64::from(age),
            height_cm,
            weight_kg,
            body_fat_fraction: None,
        })
    }

    fn plan(&self) -> Validation<(Profile, Goal)> {
        let stats = self.stats()?;
        let activity = self.activity.ok_or("Choose a typical level of activity.")?;
        let goal_weight_kg = if self.aim == Aim::Maintain {
            stats.weight_kg
        } else {
            let target = parse_weight(&self.target, self.weight_unit)
                .ok_or("Check the goal weight and its units.")?;
            match self.aim {
                Aim::Lose if target >= stats.weight_kg => {
                    return Err("Choose a goal below your current weight or change your goal.");
                }
                Aim::Gain if target <= stats.weight_kg => {
                    return Err("Choose a goal above your current weight or change your goal.");
                }
                _ => target,
            }
        };
        let profile = Profile {
            stats,
            activity,
            equation: Default::default(),
        };
        let goal = Goal {
            goal_weight_kg,
            rate_pct_per_week: self.aim.rate(),
        };
        Ok((profile, goal))
    }

    fn preview(&self) -> Validation<MacroTargets> {
        let (profile, goal) = self.plan()?;
        let mut data = Data::empty(profile);
        data.goal = goal;
        let date = today();
        Ok(CoachSnapshot::compute(&data, date).target_for(date))
    }

    fn finish(&self, mut state: AppState, log: bool) {
        let Ok((profile, goal)) = self.plan() else {
            return;
        };
        if PREFS.peek().setup != Setup::Pending || !state.can_start_setup() {
            return;
        }
        state.profile.set(profile);
        state.goal.set(goal);
        {
            let mut prefs = PREFS.write();
            prefs.weight = self.weight_unit;
            prefs.energy = self.energy;
            prefs.setup = Setup::Finished;
        }
        if self.weigh_in {
            state.add_weigh_in(today(), profile.stats.weight_kg);
        }
        crate::feedback::Feedback::Success.play();
        if log {
            state.open_plate(today(), current_hour());
        }
    }
}

const ACTIVITY: [(ActivityLevel, &str, &str); 5] = [
    (
        ActivityLevel::Sedentary,
        "Mostly sitting",
        "Desk days with little walking",
    ),
    (
        ActivityLevel::Light,
        "Lightly active",
        "Some walking or 1–3 workouts a week",
    ),
    (
        ActivityLevel::Moderate,
        "Moderately active",
        "Often on your feet or 3–5 workouts",
    ),
    (
        ActivityLevel::Very,
        "Very active",
        "Physical work or training most days",
    ),
    (
        ActivityLevel::Extreme,
        "Extremely active",
        "Physical work and hard daily training",
    ),
];

#[component]
pub(super) fn Start() -> Element {
    let state = use_context::<AppState>();
    let mut step = use_signal(|| 0usize);
    let mut draft = use_signal(|| Answers {
        weight_unit: PREFS.peek().weight,
        energy: PREFS.peek().energy,
        ..Default::default()
    });
    let mut error = use_signal(|| None::<&'static str>);
    let n = step();
    let back = move || {
        error.set(None);
        if n > 0 {
            step.set(n - 1);
        } else {
            PREFS.write().setup = Setup::Skipped;
        }
    };
    let mut navigate_back = back;
    use_back_handler(move |_| navigate_back());
    use_effect(use_reactive((&n,), |(page,)| {
        document::eval("window.scrollTo(0,0)");
        if page > 0 {
            document::eval("document.querySelector('.setup h1')?.focus({preventScroll:true})");
        }
    }));
    let mut previous = back;
    let answer = draft.read();
    let weight_unit = answer.weight_unit.symbol();
    let advance = move |_| {
        let validation = match n {
            1 => draft.peek().stats().map(|_| ()),
            2 => draft
                .peek()
                .activity
                .ok_or("Choose a typical level of activity.")
                .map(|_| ()),
            3 => draft.peek().plan().map(|_| ()),
            _ => Ok(()),
        };
        error.set(validation.err());
        if validation.is_ok() {
            step.set(n + 1);
        }
    };

    rsx! {
        main { class: "setup",
            header { class: "setup-head",
                if n == 0 {
                    strong { Icon { name: "brand" } "OpenMacro" }
                } else {
                    button { class: "icon-btn", aria_label: "Back", onclick: move |_| previous(),
                        Icon { name: "left" }
                    }
                    div { class: "setup-progress", role: "progressbar", aria_label: "Plan setup",
                        aria_valuemin: "0", aria_valuemax: "4", aria_valuenow: "{n}",
                        for i in 1..=4 {
                            span { key: "{i}", class: if i <= n { "reached" } }
                        }
                    }
                }
                button { class: "setup-skip", onclick: move |_| PREFS.write().setup = Setup::Skipped, "Skip" }
            }
            section { class: "setup-step", key: "{n}",
                match n {
                    0 => rsx! { Introduction {} },
                    1 => rsx! {
                        h1 { tabindex: "-1", "Your starting point" }
                        p { "A few details help estimate how much energy you use each day." }
                        div { class: "setup-row",
                            span { "Units" }
                            div { class: "setup-switch", role: "group", aria_label: "Height and weight units",
                                for unit in [WeightUnit::Kilograms,WeightUnit::Pounds] {
                                    button { key: "{unit.symbol()}", aria_pressed: "{unit == answer.weight_unit}",
                                        onclick: move |_| { draft.write().switch_units(unit); error.set(None); },
                                        if unit == WeightUnit::Kilograms { "cm / kg" } else { "in / lb" }
                                    }
                                }
                            }
                        }
                        div { class: "setup-row",
                            span { "Sex" }
                            div { class: "setup-switch", role: "group", aria_label: "Sex for the estimate",
                                for (choice,label) in [(Sex::Female,"Female"),(Sex::Male,"Male")] {
                                    button { key: "{label}", aria_pressed: "{answer.sex == Some(choice)}",
                                        onclick: move |_| {draft.write().sex = Some(choice); error.set(None);}, "{label}" }
                                }
                            }
                        }
                        for (id, label, value, unit) in [
                            ("age", "Age", answer.age.as_str(), "years"),
                            ("height","Height",answer.height.as_str(), if answer.weight_unit == WeightUnit::Pounds {"in"} else {"cm"}),
                            ("weight","Weight",answer.weight.as_str(),weight_unit)
                        ] {
                            label { class: "setup-row", key: "{id}-{unit}",
                                span { "{label}" }
                                span { class: "setup-input",
                                    input { id: "setup-{id}", r#type: "text", inputmode: if id=="age" {"numeric"} else {"decimal"},
                                        autocomplete: "off", maxlength: "7", initial_value: "{value}", placeholder: "—",
                                        oninput: move |e| {
                                            let mut draft = draft.write();
                                            match id {
                                                "age" => draft.age = e.value(),
                                                "height" => draft.height = e.value(),
                                                _ => draft.weight = e.value()
                                            }
                                            error.set(None);
                                        }
                                    }
                                    small { "{unit}" }
                                }
                            }
                        }
                        p { class: "setup-note", "The starting estimate uses the adult Mifflin–St Jeor equation." }
                    },
                    2 => rsx! {
                        h1 { tabindex: "-1", "How active are you?" }
                        p { "Think about a typical week, including work and exercise." }
                        div { class: "setup-activity", role: "group", aria_label: "Typical activity",
                            for (i,(activity,title,detail)) in ACTIVITY.into_iter().enumerate() {
                                button {
                                    key: "{title}", aria_pressed: "{answer.activity == Some(activity)}",
                                    onclick: move |_| {draft.write().activity = Some(activity);error.set(None);},
                                    span { class: "activity-level", aria_hidden: "true",
                                        for k in 0..5 { i { key: "{k}", class: if k <= i { "filled" } } }
                                    }
                                    span { strong { "{title}" } small { "{detail}" } }
                                    if answer.activity == Some(activity) { Icon { name: "check" } }
                                }
                            }
                        }
                    },
                    3 => rsx! {
                        h1 { tabindex: "-1", "What’s your goal?" }
                        p { "Choose your starting plan. You can adjust your goal and pace later in Plan." }
                        div { class: "setup-aim", role: "group", aria_label: "Weight goal",
                            for goal in [Aim::Lose,Aim::Maintain,Aim::Gain] {
                                button { key: "{goal.label()}", aria_pressed: "{answer.aim == goal}",
                                    onclick: move |_| {draft.write().aim = goal;error.set(None);},
                                    GoalLine { goal }
                                    "{goal.label()}"
                                }
                            }
                        }
                        if answer.aim == Aim::Maintain {
                            div { class: "setup-row", span { "Stay around" } strong { "{answer.weight} {weight_unit}" } }
                        } else {
                            label { class: "setup-row",
                                span { "Goal weight" }
                                span { class: "setup-input",
                                    input { id: "setup-target", r#type: "text", inputmode: "decimal", maxlength: "7",
                                        placeholder: "—", initial_value: "{answer.target}", autocomplete: "off",
                                        oninput: move |e| {draft.write().target=e.value(); error.set(None);}
                                    }
                                    small { "{weight_unit}" }
                                }
                            }
                            p { class: "setup-note", "Starting pace is {answer.aim.rate().abs()}% of your body weight per week." }
                        }
                        div { class: "setup-row",
                            span { "Energy" }
                            div { class: "setup-switch", role: "group", aria_label: "Energy units",
                                for unit in [EnergyUnit::Kilocalories, EnergyUnit::Kilojoules] {
                                    button { key: "{unit.symbol()}", aria_pressed: "{unit == answer.energy}",
                                        onclick: move |_| draft.write().energy = unit, "{unit.symbol()}" }
                                }
                            }
                        }
                    },
                    _ => rsx! {
                        h1 { tabindex: "-1", "Your daily targets" }
                        p { "These are starting estimates. Weekly check-ins use your food log and weight trend to refine them." }
                        if let Ok(targets) = answer.preview() {
                            TargetPreview { targets, energy: answer.energy }
                            label { class: "setup-weigh",
                                input { r#type: "checkbox", checked: answer.weigh_in,
                                    onchange: move |e| draft.write().weigh_in = e.checked()
                                }
                                "Record {answer.weight} {weight_unit} as today’s weigh-in"
                            }
                        }
                    }
                }
            }
            footer { class: "setup-controls",
                if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
                if n == 4 {
                    button { class: "primary", onclick: move |_| draft.peek().finish(state,true), "Save and log food" }
                    button { class: "setup-alternate", onclick: move |_| draft.peek().finish(state,false), "Save and open dashboard" }
                } else {
                    button { class: "primary", onclick: advance,
                        match n { 0 => "Set up my plan", 3 => "Preview my targets", _ => "Continue" }
                    }
                }
                if n == 0 {
                    if cfg!(target_arch="wasm32") {
                        button { class: "setup-alternate demo", onclick: move |_| {
                            PREFS.write().setup = Setup::Finished;
                            state.replace_data(crate::seed::demo(today()));
                        }, "Explore with demo data" }
                    }
                    {restore()}
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn restore() -> Element {
    rsx! { super::more::BackupData {restore_only:true} }
}

#[cfg(target_arch = "wasm32")]
fn restore() -> Element {
    rsx! {}
}

#[component]
fn Introduction() -> Element {
    // Abstract illustration, never written to a profile or food log.
    let sample = NutrientProfile::from_macros(0.0, 76.0, 54.0, 65.0);
    let ring = MacroTargets {
        kcal: 0.0,
        protein_g: 100.0,
        fat_g: 100.0,
        carbs_g: 100.0,
    };
    rsx! {
        div { class: "setup-art", aria_hidden: "true",
            MacroDial { totals: sample, target: ring }
            img { class: "setup-bowl", src: "{FOOD_ART}/salad.svg", alt: "" }
            img { class: "setup-egg", src: "{FOOD_ART}/whole-eggs.svg", alt: "" }
            img { class: "setup-fruit", src: "{FOOD_ART}/avocado.svg", alt: "" }
            img { class: "setup-berry", src: "{FOOD_ART}/apple.svg", alt: "" }
        }
        h1 { "Find meals that" br {} "fit your " em { "day." } }
        p { "Track your macros and see what fits at nearby restaurants. Your plan adapts as you log." }
        p { class: "setup-note",
            if cfg!(target_arch="wasm32") { "Web preview · Data resets on refresh" }
            else { "Saved on this device · No account needed" }
        }
    }
}

#[component]
fn GoalLine(goal: Aim) -> Element {
    let (path, y) = match goal {
        Aim::Lose => ("M5 7C27 7 24 31 55 31", 31),
        Aim::Maintain => ("M5 20C17 20 16 14 30 19S42 17 55 19", 19),
        Aim::Gain => ("M5 31C27 31 24 7 55 7", 7),
    };
    rsx! {
        svg { "viewBox": "0 0 60 38", fill: "none", "aria-hidden":"true",
            path {d:path, stroke:"currentColor", stroke_width:"4", stroke_linecap:"round"}
            circle { cx:"55", cy:"{y}", r:"4.5",fill:"currentColor"}
        }
    }
}

#[component]
fn TargetPreview(targets: MacroTargets, energy: EnergyUnit) -> Element {
    let kcal = grouped(fmt0(energy.from_kcal(targets.kcal)));
    let totals = NutrientProfile::new();
    rsx! {
        div { class: "setup-total",
            MacroDial { totals, target:targets }
            div { strong { "{kcal}" } span { "{energy.symbol()} per day" } }
        }
        div { class: "setup-macros",
            for m in super::dashboard::macros(&NutrientProfile::new(),targets) {
                span { class: "{m.tone}", key: "{m.name}", "{m.name}" strong { "{fmt0(m.goal)} g" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Answers {
        Answers {
            sex: Some(Sex::Female),
            age: "31".into(),
            height: "172".into(),
            weight: "74,5".into(),
            activity: Some(ActivityLevel::Moderate),
            aim: Aim::Lose,
            target: "68".into(),
            ..Default::default()
        }
    }

    #[test]
    fn guided_setup_needs_complete_inputs_and_a_consistent_goal() {
        let mut answers = sample();
        assert!(Answers::default().plan().is_err());
        assert!(answers.plan().is_ok());
        answers.aim = Aim::Gain;
        assert!(answers.plan().is_err());
        answers.target = "75".into();
        assert!(answers.plan().is_ok());
        answers.aim = Aim::Lose;
        assert!(answers.plan().is_err());
        answers.aim = Aim::Maintain;
        let (_, goal) = answers.plan().unwrap();
        assert_eq!(goal.goal_weight_kg, 74.5);
        assert_eq!(goal.rate_pct_per_week, 0.0);
        answers.age = "16".into();
        assert!(answers.plan().is_err());
        answers.age = "42".into();
        for invalid in ["NaN", "-120", "1e3", "∞", "3000", ""] {
            answers.height = invalid.into();
            assert!(answers.plan().is_err());
        }
    }

    #[test]
    fn switching_units_converts_the_goal_and_measurements_together() {
        let mut answers = sample();
        let (profile, goal) = answers.plan().unwrap();
        for unit in [WeightUnit::Pounds, WeightUnit::Kilograms] {
            answers.switch_units(unit);
            let (again, target) = answers.plan().unwrap();
            assert!((profile.stats.weight_kg - again.stats.weight_kg).abs() < 0.02);
            assert!((profile.stats.height_cm - again.stats.height_cm).abs() < 0.02);
            assert!((goal.goal_weight_kg - target.goal_weight_kg).abs() < 0.02);
        }
    }

    #[test]
    fn starting_plan_matches_the_dashboard_with_or_without_a_weigh_in() {
        for aim in [Aim::Maintain, Aim::Lose, Aim::Gain] {
            let mut answers = sample();
            answers.aim = aim;
            if aim == Aim::Gain {
                answers.target = "81".into();
            }
            let (profile, goal) = answers.plan().unwrap();
            let mut data = Data::empty(profile);
            data.goal = goal;
            let date = today();
            let preview = answers.preview().unwrap();
            assert_eq!(
                CoachSnapshot::compute(&data, date).target_for(date),
                preview
            );
            data.weigh_ins.push(openmacro_core::trend::WeighIn {
                date,
                kg: profile.stats.weight_kg,
            });
            assert_eq!(
                CoachSnapshot::compute(&data, date).target_for(date),
                preview
            );
        }
    }
}
