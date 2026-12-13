//! Summary of the week, expenditure, weight trend and habits.

mod dial;
pub(super) use dial::MacroDial;

use chrono::{Duration, NaiveDate};
use dioxus::prelude::*;
use openmacro_core::expenditure::{DayStatus, EstimateStatus};
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::targets::MacroTargets;

use super::{Icon, Sparkline, fmt0, grouped, water};
use crate::state::{AppState, CoachSnapshot, current_hour, day_totals, today, week_start};
use crate::{Route, prefs};

pub(super) fn energy(kcal: f64) -> String {
    grouped(prefs::energy(kcal))
}

#[derive(Clone, Copy)]
pub(super) struct Meter {
    pub(super) name: &'static str,
    pub(super) tone: &'static str,
    pub(super) eaten: f64,
    pub(super) goal: f64,
}

impl Meter {
    pub(super) fn fraction(self) -> f64 {
        if self.goal > 0.0 {
            (self.eaten / self.goal).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub(super) fn over(self) -> bool {
        self.tone != "protein" && self.eaten > self.goal * 1.05
    }
}

pub(super) fn macros(totals: &NutrientProfile, target: MacroTargets) -> [Meter; 3] {
    [
        Meter {
            name: "Protein",
            tone: "protein",
            eaten: totals.get_or_zero(Nutrient::Protein),
            goal: target.protein_g,
        },
        Meter {
            name: "Fat",
            tone: "fat",
            eaten: totals.get_or_zero(Nutrient::Fat),
            goal: target.fat_g,
        },
        Meter {
            name: "Carbs",
            tone: "carbs",
            eaten: totals.get_or_zero(Nutrient::Carbs),
            goal: target.carbs_g,
        },
    ]
}

struct Day {
    date: NaiveDate,
    meters: [Meter; 4],
}

impl Day {
    fn new(date: NaiveDate, totals: &NutrientProfile, target: MacroTargets) -> Self {
        let kcal = Meter {
            name: "Calories",
            tone: "kcal",
            eaten: totals.get_or_zero(Nutrient::Energy),
            goal: target.kcal,
        };
        let [protein, fat, carbs] = macros(totals, target);
        Self {
            date,
            meters: [kcal, protein, fat, carbs],
        }
    }

    fn description(&self) -> String {
        let [kcal, protein, fat, carbs] = self.meters;
        let mut text = format!(
            "Open food log for {}. {} of {} {}.",
            self.date.format("%A %-d %B"),
            energy(kcal.eaten),
            energy(kcal.goal),
            prefs::energy_symbol()
        );
        for nutrient in [protein, fat, carbs] {
            text.push_str(&format!(
                " {} {:.0} of {:.0} grams.",
                nutrient.name, nutrient.eaten, nutrient.goal
            ));
        }
        text
    }
}

// Remount the same layout before restoring the dashboard's scroll position.
static LARGE_TEXT: GlobalSignal<bool> = Signal::global(|| false);

fn weekly_column(
    day: Day,
    today: NaiveDate,
    mut state: AppState,
    open: Callback<(Route, MouseEvent)>,
) -> Element {
    let date = day.date;
    let weekday = date.format("%a").to_string();
    let upcoming = date > today && day.meters.iter().all(|m| m.eaten <= 0.0);
    rsx! {
        button {
            key: "{date}",
            class: "weekly-column",
            class: if upcoming { "future" },
            aria_current: if date == today { "date" },
            aria_label: day.description(),
            onclick: move |event| {
                state.selected_date.set(date);
                open.call((Route::FoodLog {}, event));
            },
            span { class: "weekday",
                if LARGE_TEXT() { "{weekday:.1}" } else { "{weekday}" }
            }
            for meter in day.meters {
                span {
                    class: "weekly-meter {meter.tone}",
                    class: if meter.over() { "over" } else if meter.fraction() >= 1.0 { "met" },
                    span { style: "height: {meter.fraction() * 100.0:.2}%" }
                }
            }
        }
    }
}

#[component]
pub fn Dashboard() -> Element {
    let mut state = use_context::<AppState>();
    let open = super::navigation::use_open_page();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let coach = coach.read();
    let today = today();
    let log = state.log.read();
    let weigh_ins = state.weigh_ins.read();

    // This week, consumed vs target.
    let start = week_start(today);
    let check_ins = state.check_ins.read();
    let statuses = state.day_status.read();
    let target_on = |date| {
        crate::state::target_on(date, &check_ins, &coach).unwrap_or_else(|| coach.target_for(date))
    };
    let complete = |date: NaiveDate| {
        date < today && statuses.get(&date).copied().unwrap_or_default() == DayStatus::Normal
    };
    let week: Vec<_> = (0..7)
        .map(|i| {
            let date = start + Duration::days(i);
            Day::new(date, &day_totals(&log, date), target_on(date))
        })
        .collect();
    let week_logged: Vec<f64> = week
        .iter()
        .filter(|day| complete(day.date))
        .map(|day| day.meters[0].eaten)
        .filter(|e| *e > 0.0)
        .collect();
    let week_avg = (!week_logged.is_empty())
        .then(|| energy(week_logged.iter().sum::<f64>() / week_logged.len() as f64));

    let today_totals = day_totals(&log, today);
    // Days in a row with food logged, shown by the title.
    let streak = crate::streak::logging_streak(&log, &state.day_status.read(), today);
    let today_targets = coach.target_for(today);
    let today_kcal = today_totals.get_or_zero(Nutrient::Energy);
    let today_target = today_targets.kcal;
    let today_macros = macros(&today_totals, today_targets);
    let (left_text, is_over) = remaining_text(
        prefs::energy_value(today_kcal),
        prefs::energy_value(today_target),
    );
    let left_word = if is_over { "over" } else { "left" };
    let figure_class = match left_text.len() {
        0..=4 => "dial-figure",
        5 => "dial-figure long",
        _ => "dial-figure extra-long",
    };
    let left_text = grouped(left_text);

    // Expenditure tile.
    let expenditure = coach.expenditure_kcal();
    let status = match coach.expenditure_status() {
        EstimateStatus::Initial => "Initial estimate",
        EstimateStatus::Holding => "Holding",
        EstimateStatus::Updated => "Updating",
    };
    let exp_series: Vec<f64> = coach
        .expenditure
        .iter()
        .rev()
        .take(30)
        .rev()
        .map(|p| p.kcal)
        .collect();

    // Weight trend tile.
    let trend_now = coach.trend_kg();
    let trend_week_ago = coach.trend.iter().rev().nth(7).map(|t| t.trend_kg);
    let trend_change = trend_now.zip(trend_week_ago).map(|(a, b)| a - b);
    let trend_series: Vec<f64> = coach
        .trend
        .iter()
        .rev()
        .take(30)
        .rev()
        .map(|t| t.trend_kg)
        .collect();

    // Energy balance over the last 7 complete days, counted as the
    // expenditure estimate and its insight page count them: partly logged
    // days are left out, fasted days are 0, and each day is set against that
    // day's expenditure. Eaten and burned are each day's, averaged.
    let week_balance: Vec<(f64, f64)> = (1..=7)
        .map(|i| today - Duration::days(i))
        .filter_map(|date| {
            let eaten = match statuses.get(&date).copied().unwrap_or_default() {
                DayStatus::Partial => return None,
                DayStatus::Fasted => 0.0,
                DayStatus::Normal => Some(day_totals(&log, date).get_or_zero(Nutrient::Energy))
                    .filter(|k| *k > 0.0)?,
            };
            let burned = coach
                .expenditure
                .iter()
                .find(|p| p.date == date)
                .map_or(expenditure, |p| p.kcal);
            Some((eaten, burned))
        })
        .collect();

    let days = week_balance.len() as f64;
    let eaten_avg = (days > 0.0).then(|| week_balance.iter().map(|d| d.0).sum::<f64>() / days);
    let burned_avg = if days > 0.0 {
        week_balance.iter().map(|d| d.1).sum::<f64>() / days
    } else {
        expenditure
    };
    let balance = eaten_avg.map(|eaten| eaten - burned_avg);
    // The balance the goal asks for, to set it against.
    let plan_delta = super::plan::goal_numbers(&state, &coach).daily_delta;
    let (scale_kcal, balance_at, plan_at) = balance_scale(balance, plan_delta);

    // Calories and protein over the last 7 complete days that were logged.
    let recent: Vec<(f64, f64, f64, f64)> = (1..=7)
        .map(|i| today - Duration::days(i))
        .filter(|date| complete(*date))
        .filter_map(|date| {
            let totals = day_totals(&log, date);
            let kcal = totals.get(Nutrient::Energy).filter(|k| *k > 0.0)?;
            let target = target_on(date);
            Some((
                kcal,
                target.kcal,
                totals.get_or_zero(Nutrient::Protein),
                target.protein_g,
            ))
        })
        .collect();
    let macros_text = (!recent.is_empty()).then(|| {
        let n = recent.len() as f64;
        let kcal: f64 = recent.iter().map(|r| r.0).sum::<f64>() / n;
        let kcal_target: f64 = recent.iter().map(|r| r.1).sum::<f64>() / n;
        let protein: f64 = recent.iter().map(|r| r.2).sum::<f64>() / n;
        let protein_target: f64 = recent.iter().map(|r| r.3).sum::<f64>() / n;
        (
            format!("{:.0}%", kcal / kcal_target.max(1.0) * 100.0),
            format!(
                "Protein {} / {} g a day",
                fmt0(protein),
                fmt0(protein_target)
            ),
        )
    });

    // Goal progress from the first trend weight.
    let goal = (state.goal)();
    let goal_text = trend_now.map(|now| {
        let start = coach.trend.first().map_or(now, |t| t.trend_kg);
        let total = goal.goal_weight_kg - start;
        let progress = if total.abs() > 0.05 {
            ((now - start) / total).clamp(0.0, 1.0)
        } else {
            1.0
        };
        (
            prefs::weight((goal.goal_weight_kg - now).abs(), 1),
            progress,
        )
    });

    // Micronutrients over the last 7 complete days.
    let goals = super::insight::user_goals(&state, &coach);
    let (nutrient_rows, nutrient_days) = super::insight::nutrient_rows(
        &log,
        &state.day_status.read(),
        today - Duration::days(7),
        today,
        &goals,
    );
    let nutrients_known = nutrient_rows.iter().filter(|r| r.coverage > 0.0).count();
    let nutrients_met = nutrient_rows
        .iter()
        .filter(|r| r.coverage > 0.0 && r.standing == openmacro_core::micros::Standing::Met)
        .count();

    // The most recent body measurement, preferring waist.
    let body_latest = {
        use openmacro_core::body::{MeasurementKind, latest};
        let measurements = state.measurements.read();
        [MeasurementKind::Waist, MeasurementKind::BodyFat]
            .into_iter()
            .chain(MeasurementKind::ALL)
            .find_map(|k| latest(&measurements, k).map(|(_, v)| (k, v)))
            .map(|(k, v)| {
                let text = if k.is_length() {
                    format!("{:.1} {}", prefs::length_value(v), prefs::length_symbol())
                } else {
                    format!("{v:.1}%")
                };
                (k.label(), text)
            })
    };

    let water_ml = water::logged_ml(&log, today);
    let water_sizes = water::sizes(&log);
    let water_goal = state
        .coach_settings
        .read()
        .water_goal_ml
        .unwrap_or(crate::state::DEFAULT_WATER_GOAL_ML);

    // Habits this week.
    let weighed_days = (0..7)
        .filter(|i| {
            let d = start + Duration::days(*i);
            d <= today && weigh_ins.iter().any(|w| w.date == d)
        })
        .count();
    let logged_days = (0..7)
        .filter(|i| {
            let d = start + Duration::days(*i);
            d <= today
                && log
                    .iter()
                    .any(|e| e.date == d && e.nutrients.get_or_zero(Nutrient::Energy) > 0.0)
        })
        .count();

    let date_text = today.format("%a, %-d %B").to_string();
    let trend_text = trend_now.map_or("—".into(), |kg| prefs::weight(kg, 1));
    let trend_change_text = trend_change.map_or("Not enough data".into(), |c| {
        format!(
            "{:+.2} {} this week",
            prefs::weight_value(c),
            prefs::weight_symbol()
        )
    });
    let balance_text = balance.map_or("—".into(), |b| signed(prefs::energy_value(b)));
    let energy_unit = prefs::energy_symbol();
    let weight_unit = prefs::weight_symbol();

    let empty = state.is_empty();
    drop((log, weigh_ins));

    #[cfg(not(feature = "play-store"))]
    let updates = rsx! { super::update::UpdateCard {} };
    #[cfg(feature = "play-store")]
    let updates = rsx! {};
    rsx! {
        header { class: "dashboard-header",
            h1 { Icon { name: "brand" } "OpenMacro" }
            button {
                class: "nearby-link",
                onclick: move |_| state.open_nearby(today, current_hour()),
                Icon { name: "nearby" }
                "Near me"
            }
            if streak > 0 {
                span {
                    class: "streak-chip",
                    role: "img",
                    aria_label: if streak == 1 { "Logged 1 day in a row" } else { "Logged {streak} days in a row" },
                    Icon { name: "streak" }
                    span { if streak == 1 { "1 day" } else { "{streak} days" } }
                }
            }
        }
        {updates}
        if !empty {
            super::checkin::CheckInCard { only_when_due: true }
        }
        if empty {
            section { class: "card welcome",
                if prefs::PREFS.read().setup == prefs::Setup::Skipped && state.can_start_setup() {
                    h2 { "Set your own targets" }
                    p { "The dial shows example targets until you set up your profile." }
                    div { class: "welcome-actions",
                        button { class: "primary", onclick: move |_| prefs::PREFS.write().setup = prefs::Setup::Pending,
                            "Set up my plan"
                        }
                    }
                } else {
                    h2 { "Log your first meal" }
                    p { "Use + to add food or try Near me to find a meal that fits." }
                    div { class: "welcome-actions",
                        super::PageLink { to: Route::MoreSection { section: "profile".into() },
                            "Edit profile" Icon { name: "right" }
                        }
                        button { class: "primary", onclick: move |_| state.open_plate(today,current_hour()), "Log food" }
                    }
                }
            }
        }
        button {
            class: "daily-summary",
            class: if LARGE_TEXT() { "large-text" },
            onclick: move |event| {
                state.selected_date.set(today);
                open.call((Route::FoodLog {}, event));
            },
            MacroDial { totals: today_totals, target: today_targets }
            span { class: "dial-numbers",
                span { class: "visually-hidden", "Open today's food log. " }
                span { class: "dial-date", "{date_text}" }
                span { class: "dial-reading",
                    span { class: figure_class, "{left_text}" }
                    span {
                        class: "dial-unit", class: if is_over { "over" },
                        // Android can zoom text without changing CSS viewport units.
                        // At normal size this line is 16px × 1.4. Its style stays
                        // the same in both layouts so the switch cannot loop.
                        onresize: move |event| {
                            if let Ok(size) = event.get_content_box_size() {
                                let enlarged = size.height > 26.0;
                                if *LARGE_TEXT.peek() != enlarged {
                                    *LARGE_TEXT.write() = enlarged;
                                }
                            }
                        },
                        "{energy_unit} {left_word}"
                    }
                }
                span { class: "dial-context",
                    span { b { {energy(today_kcal)} } "Eaten" }
                    span { b { {energy(today_target)} } "Target" }
                }
            }
        }
        div { class: "daily-macros",
            for meter in today_macros {
                div { key: "{meter.tone}", class: "{meter.tone}",
                    span { "{meter.name}" }
                    b { class: if meter.over() { "over" }, {fmt0(meter.eaten)} }
                    small { " / {fmt0(meter.goal)} g" }
                }
            }
        }
        section { class: "weekly-summary",
            div { class: "section-head",
                h2 {
                    super::PageLink { class: "review-link", to: super::insight::route("week"), aria_label: "Open this week’s review",
                        "This week" Icon { name: "right" }
                    }
                }
                if let Some(avg) = week_avg {
                    span { class: "weekly-average", "Avg " strong { "{avg}" } " {energy_unit}" }
                }
            }
            div { class: "weekly-grid",
                div { class: "weekly-column labels", aria_hidden: "true",
                    span { }
                    span { class: "kcal", if energy_unit == "kJ" { "Energy" } else { "Calories" } }
                    for meter in today_macros {
                        span { class: "{meter.tone}", "{meter.name}" }
                    }
                }
                for day in week {
                    {weekly_column(day, today, state, open)}
                }
            }
        }
        // What was eaten set against what was burned, on a bar from a
        // deficit to a surplus, with the plan's mark.
        super::PageLink { to: super::insight::route("energy-balance"), class: "card link-tile energy-card",
            TileHead { title: "Energy balance", icon: "balance" }
            div { class: "energy-head",
                div { class: "tile-num", "{balance_text}" span { class: "unit", " {energy_unit}/day" } }
                span { class: "muted small", "Last 7 days" }
            }
            div { class: "energy-scale",
                div { class: "energy-track" }
                div { class: "energy-plan", style: "left: {plan_at:.1}%",
                    span { "Plan" }
                }
                if let Some(at) = balance_at {
                    div { class: "energy-marker", style: "left: {at:.1}%" }
                }
            }
            div { class: "energy-axis", aria_hidden: "true",
                span { "−{energy(scale_kcal)}" }
                span { "0" }
                span { "+{energy(scale_kcal)}" }
            }
            div { class: "energy-legend",
                span {
                    Icon { name: "utensils" }
                    "Eating "
                    b { {eaten_avg.map_or("—".into(), energy)} }
                }
                span {
                    Icon { name: "flame" }
                    "Burning "
                    b { {energy(burned_avg)} }
                }
                span { class: "energy-legend-plan",
                    "Plan "
                    b { {signed(prefs::energy_value(plan_delta))} }
                }
            }
        }
        div { class: "section-head",
            h2 { "Your progress" }
        }
        div { class: "tiles",
            super::PageLink { to: super::insight::route("expenditure"), class: "card tile link-tile tone-exp",
                TileHead { title: "Expenditure", icon: "flame" }
                div { class: "tile-num", {energy(expenditure)} span { class: "unit", " {energy_unit}" } }
                div { class: "muted", "{status}" }
                Sparkline { values: exp_series, class: "exp" }
            }
            super::PageLink { to: super::insight::route("weight"), class: "card tile link-tile tone-trend",
                TileHead { title: "Weight trend", icon: "trend" }
                div { class: "tile-num", "{trend_text}" span { class: "unit", " {weight_unit}" } }
                div { class: "muted", "{trend_change_text}" }
                Sparkline { values: trend_series, class: "trend" }
            }
            super::PageLink { to: super::insight::route("macros"), class: "card tile link-tile tone-accent",
                TileHead { title: "Calories and macros", icon: "pie" }
                match &macros_text {
                    Some((pct, protein)) => rsx! {
                        div { class: "tile-num", "{pct}" span { class: "unit", " of target" } }
                        div { class: "muted", "{protein}" }
                    },
                    None => rsx! {
                        div { class: "tile-num", "—" }
                        div { class: "muted", "Log a few days to see this" }
                    },
                }
                div { class: "muted small", "Last 7 days" }
            }
            super::PageLink { to: super::insight::route("goal"), class: "card tile link-tile tone-trend",
                TileHead { title: "Goal", icon: "flag" }
                match goal_text {
                    Some((left, progress)) => rsx! {
                        div { class: "tile-num", "{left}" span { class: "unit", " {weight_unit} to go" } }
                        div { class: "bar-track tile-progress",
                            div { class: "bar-fill goal-fill", style: "width: {progress * 100.0:.0}%" }
                        }
                        div { class: "muted", {format!("Goal {}", prefs::weight_text(goal.goal_weight_kg, 1))} }
                    },
                    None => rsx! {
                        div { class: "tile-num", "—" }
                        div { class: "muted", "Weigh in to track progress" }
                    },
                }
            }
            super::PageLink { to: super::insight::route("nutrients"), class: "card tile link-tile tone-success",
                TileHead { title: "Nutrients", icon: "leaf" }
                if nutrient_days > 0 {
                    div { class: "tile-num", "{nutrients_met}" span { class: "unit", " of {nutrients_known}" } }
                    div { class: "muted", "On target, last 7 days" }
                } else {
                    div { class: "tile-num", "—" }
                    div { class: "muted", "Log a few days to see this" }
                }
            }
            super::PageLink { to: super::insight::route("body"), class: "card tile link-tile",
                TileHead { title: "Body", icon: "body" }
                match body_latest {
                    Some((label, text)) => rsx! {
                        div { class: "tile-num", "{text}" }
                        div { class: "muted", "{label}" }
                    },
                    None => rsx! {
                        div { class: "tile-num", "—" }
                        div { class: "muted", "Add measurements" }
                    },
                }
            }
            section { class: "card tile tone-water",
                div { class: "water-head",
                    TileHead { title: "Water", icon: "drop" }
                    water::WaterButton { date: today }
                }
                div { class: "tile-num", {grouped(fmt0(water_ml))} span { class: "unit", " / {grouped(fmt0(water_goal))} ml" } }
                div { class: "bar-track tile-progress",
                    div { class: "bar-fill water-fill", style: "width: {(water_ml / water_goal.max(1.0) * 100.0).min(100.0):.0}%" }
                }
                div { class: "water-buttons",
                    for ml in water_sizes {
                        button {
                            key: "{ml}",
                            class: "chip",
                            aria_label: "Log {ml} ml of water",
                            onclick: move |_| state.log_water(today, current_hour(), ml),
                            "+{ml}"
                        }
                    }
                }
            }
            section { class: "card tile",
                TileHead { title: "Habits", icon: "habits" }
                div { class: "habit", span { "Weigh-ins" } span { class: "num", "{weighed_days}/7" } }
                div { class: "habit", span { "Days logged" } span { class: "num", "{logged_days}/7" } }
            }
        }
        super::weigh_in::WeighInCard {}
    }
}

/// A balance with its sign: "+120", "−463" with a true minus, which sits
/// level with the digits as a hyphen doesn't, or "0" when it rounds to
/// nothing rather than "+0".
fn signed(value: f64) -> String {
    let rounded = value.round_ties_even();
    if rounded == 0.0 {
        "0".into()
    } else if rounded > 0.0 {
        format!("+{}", grouped(fmt0(rounded)))
    } else {
        format!("−{}", grouped(fmt0(rounded.abs())))
    }
}

/// Where the energy balance and the plan's daily change sit on the balance
/// bar, as percentages from its left (deficit) end, and the energy each end
/// stands for: at least 500 kcal either side, in steps of 250, with room
/// around both marks.
fn balance_scale(balance: Option<f64>, plan: f64) -> (f64, Option<f64>, f64) {
    let biggest = balance.unwrap_or(0.0).abs().max(plan.abs());
    let range = ((biggest * 1.25 / 250.0).ceil() * 250.0).max(500.0);
    let at = |kcal: f64| (50.0 + kcal / range * 50.0).clamp(2.0, 98.0);
    (range, balance.map(at), at(plan))
}

/// A tile's symbol and title.
#[component]
fn TileHead(title: &'static str, icon: &'static str) -> Element {
    rsx! {
        div { class: "tile-head",
            span { class: "tile-icon", Icon { name: icon } }
            h3 { "{title}" }
        }
    }
}

/// Subtract the two visible figures. This matches `{:.0}` for energy and
/// grams, even when either value is exactly halfway between integers.
pub(super) fn displayed_left(eaten: f64, target: f64) -> f64 {
    target.round_ties_even() - eaten.round_ties_even()
}

/// Convert both totals before rounding, including when displaying kJ.
pub(super) fn energy_left(eaten: f64, target: f64) -> f64 {
    displayed_left(prefs::energy_value(eaten), prefs::energy_value(target))
}

pub(super) fn remaining_text(eaten: f64, target: f64) -> (String, bool) {
    let left = displayed_left(eaten, target);
    (fmt0(left.abs()), left < 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_numbers_use_grouped_digits() {
        for (raw, shown) in [
            ("0", "0"),
            ("999", "999"),
            ("-999", "-999"),
            ("-1200", "-1,200"),
            ("1548", "1,548"),
            ("12345", "12,345"),
            ("1234567", "1,234,567"),
        ] {
            assert_eq!(grouped(raw.to_string()), shown);
        }
    }

    #[test]
    fn each_row_uses_its_own_target() {
        let profile = NutrientProfile::from_macros(1000.0, 140.0, 75.0, 20.0);
        let target = MacroTargets {
            kcal: 2000.0,
            protein_g: 100.0,
            fat_g: 60.0,
            carbs_g: 0.0,
        };
        let day = Day::new(NaiveDate::default(), &profile, target);
        assert_eq!(day.meters.map(Meter::fraction), [0.5, 1.0, 1.0, 0.0]);
        assert_eq!(day.meters.map(Meter::over), [false, false, true, true]);
        let empty = Day::new(NaiveDate::default(), &NutrientProfile::default(), target);
        assert_eq!(empty.meters.map(Meter::fraction), [0.0; 4]);
        assert_eq!(empty.meters.map(Meter::over), [false; 4]);
    }

    #[test]
    fn remaining_against_target() {
        assert_eq!(remaining_text(988.0, 1894.0), ("906".into(), false));
        assert_eq!(remaining_text(0.0, 1894.0), ("1894".into(), false));
        assert_eq!(remaining_text(1894.0, 1894.0), ("0".into(), false));
        assert_eq!(remaining_text(2014.0, 1894.0), ("120".into(), true));
    }

    #[test]
    fn matches_the_rounded_figures() {
        // Shown as "1000 / 1895", so 895 left, not 894.
        assert_eq!(remaining_text(1000.4, 1894.6), ("895".into(), false));
        // Shown as "1894 / 1894": ties round to even, like `{:.0}`.
        assert_eq!(remaining_text(1894.5, 1893.6), ("0".into(), false));
        assert_eq!(remaining_text(1894.3, 1894.0), ("0".into(), false));
        assert_eq!(remaining_text(1894.7, 1894.0), ("1".into(), true));
    }

    #[test]
    fn rounds_like_the_figures_beside_it() {
        for eaten in [0.0, 0.5, 1.5, 2.5, 987.5, 1000.4, 1894.49, 1894.5, 2013.6] {
            for target in [1893.5, 1894.0, 1894.5, 1894.6, 2633.2] {
                let (text, over) = remaining_text(eaten, target);
                let diff =
                    fmt0(target).parse::<f64>().unwrap() - fmt0(eaten).parse::<f64>().unwrap();
                assert_eq!(text, fmt0(diff.abs()), "{eaten} of {target}");
                assert_eq!(over, diff < 0.0, "{eaten} of {target}");
            }
        }
    }

    #[test]
    fn the_balance_bar_fits_both_marks() {
        // 463 below expenditure, with a plan of 388 below: ±750 kcal.
        let (range, balance, plan) = balance_scale(Some(-463.0), -388.0);
        assert_eq!(range, 750.0);
        assert!((balance.unwrap() - 19.13).abs() < 0.01);
        assert!((plan - 24.13).abs() < 0.01);
        // Nothing logged, maintaining: ±500, the plan in the middle.
        assert_eq!(balance_scale(None, 0.0), (500.0, None, 50.0));
        // A surplus sits right of the middle.
        let (_, balance, _) = balance_scale(Some(200.0), 0.0);
        assert!(balance.unwrap() > 50.0);
        // Marks never leave the bar.
        let (_, balance, _) = balance_scale(Some(-5000.0), 0.0);
        assert!(balance.unwrap() >= 2.0);
    }

    #[test]
    fn balances_read_with_their_sign() {
        assert_eq!(signed(120.4), "+120");
        assert_eq!(signed(-463.0), "−463");
        assert_eq!(signed(-1234.9), "−1,235");
        assert_eq!(signed(0.3), "0");
        assert_eq!(signed(-0.4), "0");
    }
}
