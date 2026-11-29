//! The weekly check-in: when it's due, and the three-step flow that reviews
//! the week and locks in new targets.

use std::collections::BTreeSet;

use chrono::{Duration, NaiveDate};
use dioxus::prelude::*;
use openmacro_core::checkin::{self, CheckIn, Suggestion};
use openmacro_core::expenditure::DayStatus;
use openmacro_core::nutrients::Nutrient;
use openmacro_core::targets::MacroTargets;

use super::{Icon, fmt0};
use crate::back::use_back_handler;
use crate::prefs;
use crate::state::{AppState, CoachSnapshot, day_totals, today};

/// When the next check-in is due.
pub(super) fn due(state: &AppState, coach: &CoachSnapshot) -> NaiveDate {
    let last = coach.last_check_in.as_ref().map(|c| c.date);
    checkin::due_date(today(), (state.check_in_day)(), last)
}

/// Shows when the next check-in is; `only_when_due` hides it until then.
#[component]
pub fn CheckInCard(only_when_due: bool) -> Element {
    let mut state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let coach = coach.read();
    let due_date = due(&state, &coach);
    let days = (due_date - today()).num_days();
    if only_when_due && days > 0 {
        return rsx! {};
    }
    let (title, detail) = if days <= 0 {
        (
            "Your weekly check-in is ready".to_string(),
            "Review your week and update your targets.".to_string(),
        )
    } else {
        let when = if days == 1 {
            "tomorrow".to_string()
        } else {
            format!("in {days} days")
        };
        (
            format!("Next check-in {when}"),
            due_date.format("%A %-d %B").to_string(),
        )
    };
    let last = coach
        .last_check_in
        .as_ref()
        .map(|c| format!("Last check-in {}", c.date.format("%-d %b")));

    rsx! {
        section { class: if days <= 0 { "card checkin-card due" } else { "card checkin-card" },
            div {
                h2 { "{title}" }
                p { class: "muted small", "{detail}" }
                if let Some(last) = last {
                    p { class: "muted small", "{last}" }
                }
            }
            button {
                class: if days <= 0 { "primary" },
                onclick: move |_| state.check_in_open.set(true),
                if days <= 0 { "Check in" } else { "Check in early" }
            }
        }
    }
}

#[component]
pub fn CheckInSheet() -> Element {
    let mut state = use_context::<AppState>();
    let mut step = use_signal(|| 0usize);
    // The new average daily target once applied; None on a manual program.
    let mut applied = use_signal(|| None::<Option<f64>>);
    use_back_handler(move |_| state.check_in_open.set(false));
    let titles = ["Weigh in", "Review your week", "Your new targets"];
    let current = step();
    let (title, subtitle) = match applied() {
        Some(_) => ("All set", "Weekly check-in complete".to_string()),
        None => (
            titles[current],
            format!("Weekly check-in · step {} of 3", current + 1),
        ),
    };
    let progress = if applied().is_some() {
        100
    } else {
        (current + 1) * 100 / 3
    };

    rsx! {
        div { class: "sheet-backdrop",
            div { class: "sheet", role: "dialog", aria_label: "Weekly check-in",
                header { class: "sheet-header",
                    button {
                        class: "icon-btn",
                        aria_label: "Close check-in",
                        onclick: move |_| state.check_in_open.set(false),
                        Icon { name: "close" }
                    }
                    div {
                        div { class: "checkin-title", "{title}" }
                        div { class: "muted small", "{subtitle}" }
                    }
                }
                div { class: "checkin-progress",
                    div { class: "checkin-progress-fill", style: "width: {progress}%" }
                }
                div { class: "sheet-body",
                    match (applied(), current) {
                        (Some(target), _) => rsx! {
                            DoneStep { target }
                        },
                        (None, 0) => rsx! {
                            WeighInStep { on_next: move |_| step.set(1) }
                        },
                        (None, 1) => rsx! {
                            ReviewStep { on_next: move |_| step.set(2) }
                        },
                        (None, _) => rsx! {
                            UpdateStep { on_done: move |target| applied.set(Some(target)) }
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn WeighInStep(on_next: EventHandler<()>) -> Element {
    let state = use_context::<AppState>();
    let mut weight = use_signal(String::new);
    let last = state
        .weigh_ins
        .read()
        .iter()
        .max_by_key(|w| w.date)
        .copied();
    let value = weight()
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .map(prefs::kg_from_input)
        .filter(|kg| (20.0..400.0).contains(kg));
    let weighed_today = last.is_some_and(|w| w.date == today());
    let unit = prefs::weight_symbol();

    rsx! {
        p { class: "muted",
            "Your expenditure estimate needs at least one weigh-in a week. Weighing in most days, at the same time, gives the smoothest trend."
        }
        if let Some(last) = last {
            p { class: "muted small", "Last weigh-in: {prefs::weight_text(last.kg, 1)} on {last.date.format(\"%a %-d %b\")}" }
        }
        if weighed_today {
            p { "You've already weighed in today." }
            button { class: "primary wide", onclick: move |_| on_next.call(()), "Continue" }
        } else {
            label { class: "field",
                span { "Today's weight ({unit})" }
                input {
                    r#type: "text",
                    "inputmode": "decimal",
                    placeholder: "{unit}",
                    oninput: move |e| weight.set(e.value()),
                }
            }
            div { class: "button-row form-actions",
                button { onclick: move |_| on_next.call(()), "Skip" }
                button {
                    class: "primary",
                    disabled: value.is_none(),
                    onclick: move |_| {
                        if let Some(kg) = value {
                            state.add_weigh_in(today(), kg);
                            on_next.call(());
                        }
                    },
                    "Save and continue"
                }
            }
        }
    }
}

#[component]
fn ReviewStep(on_next: EventHandler<()>) -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let mut chosen = use_signal(BTreeSet::<NaiveDate>::new);
    let today = today();

    // Review the days since the last check-in (at most two weeks), up to yesterday.
    let reviews = {
        let coach = coach.read();
        let log = state.log.read();
        let statuses = state.day_status.read();
        let from = coach
            .last_check_in
            .as_ref()
            .map_or(today - Duration::days(7), |c| c.date)
            .max(today - Duration::days(14));
        let first_logged = log.iter().map(|e| e.date).min();
        // Before anything was logged there's nothing to review.
        let from = first_logged.map_or(today, |first| from.max(first));
        checkin::days_to_review(from, today - Duration::days(1), |date| {
            let logged = day_totals(&log, date)
                .get(Nutrient::Energy)
                .filter(|k| *k > 0.0);
            let status = statuses.get(&date).copied().unwrap_or_default();
            (logged, status, coach.target_for(date).kcal)
        })
    };

    let to_apply = reviews.clone();

    rsx! {
        if reviews.is_empty() {
            p { "Your logging looks complete. Nothing to review." }
        } else {
            p { class: "muted",
                "Days with nothing logged are left out of your expenditure estimate unless they were fasts. Days logged only partly would make it look too low. Tick any that apply."
            }
            ul { class: "review-list",
                for review in reviews.iter().copied() {
                    {
                        let selected = chosen().contains(&review.date);
                        let (question, detail) = match review.suggestion {
                            Suggestion::MaybeFasted => ("I fasted this day", "Nothing logged".to_string()),
                            Suggestion::MaybePartial => (
                                "I only logged part of this day",
                                format!("{} logged", prefs::energy_text(review.logged_kcal.unwrap_or(0.0))),
                            ),
                        };
                        rsx! {
                            li { key: "{review.date}",
                                button {
                                    class: if selected { "review-day selected" } else { "review-day" },
                                    role: "checkbox",
                                    aria_checked: "{selected}",
                                    onclick: move |_| {
                                        let mut set = chosen.write();
                                        if !set.remove(&review.date) {
                                            set.insert(review.date);
                                        }
                                    },
                                    span { class: "review-check", if selected { "✓" } }
                                    span { class: "review-text",
                                        strong { {review.date.format("%A %-d %b").to_string()} }
                                        span { class: "muted small", " · {detail}" }
                                        br {}
                                        span { "{question}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        button {
            class: "primary wide",
            onclick: move |_| {
                for review in &to_apply {
                    if chosen().contains(&review.date) {
                        let status = match review.suggestion {
                            Suggestion::MaybeFasted => DayStatus::Fasted,
                            Suggestion::MaybePartial => DayStatus::Partial,
                        };
                        state.set_day_status(review.date, status);
                    }
                }
                on_next.call(());
            },
            "Continue"
        }
    }
}

#[component]
fn UpdateStep(on_done: EventHandler<Option<f64>>) -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let coach = coach.read();
    let manual = state.manual_targets.read().is_some();
    let new_kcal = coach.expenditure_kcal();
    let old_kcal = coach.last_check_in.as_ref().map(|c| c.expenditure_kcal);
    let new_target = coach.live_target.kcal;
    let old_target = coach.average_target.kcal;
    let week = coach.live_week;
    let check_in = CheckIn {
        date: today(),
        expenditure_kcal: new_kcal,
        trend_kg: coach.trend_kg(),
        week: week.to_vec(),
        goal: Some((state.goal)()),
    };
    let change = |old: f64, new: f64| {
        let diff = new - old;
        if diff.abs() < 1.0 {
            "no change".to_string()
        } else {
            format!(
                "{:+.0} {}",
                prefs::energy_value(diff),
                prefs::energy_symbol()
            )
        }
    };
    let expenditure_line = match old_kcal {
        Some(old) => format!(
            "{} → {} ({})",
            prefs::energy(old),
            prefs::energy_text(new_kcal),
            change(old, new_kcal)
        ),
        None => prefs::energy_text(new_kcal),
    };
    // Before the first check-in the active target already follows the live estimate.
    let target_line = match old_kcal {
        Some(_) => format!(
            "{} → {} ({})",
            prefs::energy(old_target),
            prefs::energy_text(new_target),
            change(old_target, new_target)
        ),
        None => prefs::energy_text(new_target),
    };
    let average = |f: fn(&MacroTargets) -> f64| fmt0(week.iter().map(f).sum::<f64>() / 7.0);
    let macros = [
        ("Protein", average(|d| d.protein_g)),
        ("Fat", average(|d| d.fat_g)),
        ("Carbs", average(|d| d.carbs_g)),
    ];
    let holding =
        coach.expenditure_status() == openmacro_core::expenditure::EstimateStatus::Holding;

    rsx! {
        if holding {
            p { class: "notice",
                "Your expenditure estimate is holding at its last value: there hasn't been enough food logged, or a weigh-in, recently. It picks up again once you log a few days and weigh in."
            }
        }
            div { class: "update-summary",
                div { class: "update-row",
                    span { class: "muted", "Expenditure" }
                    strong { "{expenditure_line}" }
                }
                div { class: "update-row",
                    span { class: "muted", "Average daily target" }
                    strong { "{target_line}" }
                }
                for (name , grams) in macros {
                    div { key: "{name}", class: "update-row",
                        span { class: "muted", "{name}" }
                        strong { "{grams} g" }
                    }
                }
            }
            h3 { class: "section-title", "This week" }
            div { class: "checkin-week",
                for (i , day) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
                    div { key: "{i}", class: "checkin-day",
                        span { class: "muted small", "{day}" }
                        strong { {prefs::energy(week[i].kcal)} }
                    }
                }
            }
    if manual {
                p { class: "muted small",
                    "You're on a manual program, so your targets stay as you set them. The check-in records your expenditure estimate."
                }
            } else {
                p { class: "muted small",
                    "These targets stay fixed until your next check-in. Changing your goal or program updates them straight away."
                }
            }
            button {
                class: "primary wide",
                onclick: move |_| {
                    state.add_check_in(check_in.clone());
                    on_done.call((!manual).then_some(new_target));
                },
                "Apply new targets"
            }
        }
}

/// The end of the check-in: a short celebration, then back to the app.
#[component]
fn DoneStep(target: Option<f64>) -> Element {
    let mut state = use_context::<AppState>();
    let detail = match target {
        Some(kcal) => format!(
            "Your new target is {} a day on average, fixed until your next check-in.",
            prefs::energy_text(kcal)
        ),
        None => "Your expenditure estimate is recorded. Your manual targets stay as you set them."
            .to_string(),
    };
    // Sparks that burst out of the tick, in the macro colours.
    let sparks = (0..10).map(|i| {
        let colour = ["protein", "fat", "carbs", "accent", "trend"][i % 5];
        format!("--angle: {}deg; --spark: var(--{colour});", i * 36)
    });
    rsx! {
        div { class: "checkin-done",
            div { class: "done-badge", aria_hidden: "true",
                for (i , style) in sparks.enumerate() {
                    span { key: "{i}", class: "done-spark", style: "{style}" }
                }
                svg { class: "done-check", "viewBox": "0 0 52 52",
                    circle { class: "done-circle", cx: "26", cy: "26", r: "24", fill: "none" }
                    path { class: "done-tick", d: "M15 27l7.5 7.5L37 19", fill: "none" }
                }
            }
            h2 { "Check-in done" }
            p { class: "muted", "{detail}" }
            p { class: "muted small", "See you next week." }
            button {
                class: "primary wide",
                onclick: move |_| state.check_in_open.set(false),
                "Done"
            }
        }
    }
}
