//! Summary of the week, expenditure, weight trend and habits.

use chrono::Duration;
use dioxus::prelude::*;
use openmacro_core::expenditure::{DayStatus, EstimateStatus};
use openmacro_core::nutrients::Nutrient;

use super::{Count, Icon, Ring, Sparkline, fmt0};
use crate::prefs;
use crate::state::{AppState, CoachSnapshot, day_totals, today, week_start};

#[component]
pub fn Dashboard() -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let coach = coach.read();
    let today = today();
    let log = state.log.read();
    let weigh_ins = state.weigh_ins.read();

    // This week, consumed vs target.
    let start = week_start(today);
    let week: Vec<(String, f64, f64, bool)> = (0..7)
        .map(|i| {
            let date = start + Duration::days(i);
            let eaten = day_totals(&log, date).get_or_zero(Nutrient::Energy);
            (
                date.format("%a").to_string(),
                eaten,
                coach.target_for(date).kcal,
                date == today,
            )
        })
        .collect();
    let bar_max = week
        .iter()
        .map(|(_, e, t, _)| e.max(*t))
        .fold(1.0, f64::max);
    let week_logged: Vec<f64> = week
        .iter()
        .map(|(_, e, _, _)| *e)
        .filter(|e| *e > 0.0)
        .collect();
    let week_avg = (!week_logged.is_empty())
        .then(|| prefs::energy(week_logged.iter().sum::<f64>() / week_logged.len() as f64));

    let today_totals = day_totals(&log, today);
    // Days in a row with food logged, shown by the title.
    let streak = crate::streak::logging_streak(&log, &state.day_status.read(), today);
    let today_targets = coach.target_for(today);
    let today_kcal = today_totals.get_or_zero(Nutrient::Energy);
    let today_target = today_targets.kcal;
    // Name, tone, icon, eaten and target.
    let today_macros = [
        (
            "Protein",
            "protein",
            "drumstick",
            today_totals.get_or_zero(Nutrient::Protein),
            today_targets.protein_g,
        ),
        (
            "Fat",
            "fat",
            "drop",
            today_totals.get_or_zero(Nutrient::Fat),
            today_targets.fat_g,
        ),
        (
            "Carbs",
            "carbs",
            "wheat",
            today_totals.get_or_zero(Nutrient::Carbs),
            today_targets.carbs_g,
        ),
    ];
    let (left_text, is_over) = remaining_text(
        prefs::energy_value(today_kcal),
        prefs::energy_value(today_target),
    );
    let left_word = if is_over { "over" } else { "left" };
    // The figures count as the ring draws: eaten up from nothing, and what's
    // left down from the target.
    let left_value: i64 = left_text.parse().unwrap_or_default();
    let eaten_value = prefs::energy_value(today_kcal).round_ties_even() as i64;
    let target_value = prefs::energy_value(today_target).round_ties_even() as i64;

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
    let statuses = state.day_status.read();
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
    drop(statuses);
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
        .filter_map(|date| {
            let totals = day_totals(&log, date);
            let kcal = totals.get(Nutrient::Energy).filter(|k| *k > 0.0)?;
            let target = coach.target_for(date);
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

    // Water drunk today (logged from the tile), not the water inside foods.
    let water_ml: f64 = log
        .iter()
        .filter(|e| e.date == today && e.food_id.as_deref() == Some(crate::state::WATER_ID))
        .map(|e| e.nutrients.get_or_zero(Nutrient::Water))
        .sum();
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

    let date_text = today.format("%A %-d %B").to_string();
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

    rsx! {
        header { class: "page-header",
            div { class: "page-title",
                span { class: "eyebrow", "{date_text}" }
                h1 { "Dashboard" }
            }
            if streak > 0 {
                span {
                    class: "streak-chip",
                    role: "img",
                    aria_label: if streak == 1 { "Logged 1 day in a row" } else { "Logged {streak} days in a row" },
                    Icon { name: "flame" }
                    span { "{streak}" }
                }
            }
        }
        super::update::UpdateCard {}
        if !empty {
            super::checkin::CheckInCard { only_when_due: true }
        }
        if empty {
            section { class: "card welcome",
                h2 { "Welcome to OpenMacro" }
                p { class: "muted",
                    "Log what you eat with the + button and weigh in when you can. After a few days your expenditure estimate starts adapting to you."
                }
                p { class: "muted", "Set your age, height and weight under More so the starting estimate fits you." }
                // Only in the web preview: on a phone, demo data would mix
                // into real history and be sent to Health Connect.
                if cfg!(target_arch = "wasm32") {
                    button {
                        class: "primary",
                        onclick: move |_| state.replace_data(crate::seed::demo(today)),
                        "Explore with demo data"
                    }
                }
            }
        }
        // Number first: what's left today, with the ring beside it.
        section { class: if is_over { "card hero over" } else { "card hero" },
            div { class: "hero-text",
                span { class: "hero-figure",
                    Count { value: left_value, from: if is_over { 0 } else { target_value } }
                }
                span { class: "hero-label", "{energy_unit} {left_word}" }
                span { class: "hero-chip",
                    span { class: "num", Count { value: eaten_value, from: 0 } }
                    " eaten · "
                    span { class: "num", {prefs::energy(today_target)} }
                    " target"
                }
            }
            div { class: "hero-ring",
                Ring { fraction: today_kcal / today_target.max(1.0), size: 104, tone: "glow" }
                span { class: "hero-ring-icon", Icon { name: "flame" } }
            }
        }
        div { class: "macro-tiles",
            for (label , tone , icon , eaten , goal) in today_macros {
                section {
                    key: "{tone}",
                    class: if eaten > goal * 1.05 { "card macro-tile {tone} over" } else { "card macro-tile {tone}" },
                    div { class: "macro-tile-num",
                        span { class: "num", {fmt0(eaten)} }
                        span { class: "unit", " / {fmt0(goal)} g" }
                    }
                    span { class: "macro-tile-label", "{label}" }
                    div { class: "macro-tile-ring",
                        Ring { fraction: eaten / goal.max(1.0), size: 56, tone }
                        span { class: "macro-tile-icon", Icon { name: icon } }
                    }
                }
            }
        }
        div { class: "section-head",
            h2 { "This week" }
            if let Some(avg) = week_avg {
                span { class: "card-head-note", "Avg {avg} {energy_unit}" }
            }
        }
        section { class: "card",
            div { class: "week-bars",
                for (label , eaten , target , is_today) in week {
                    div { key: "{label}", class: if is_today { "week-col today" } else { "week-col" },
                        div { class: "week-bar-area",
                            div { class: "week-track" }
                            div { class: "week-bar", style: "height: {eaten / bar_max * 100.0}%" }
                            div { class: "week-target", style: "bottom: {target / bar_max * 100.0}%" }
                        }
                        span { class: "week-label", "{label}" }
                    }
                }
            }
        }
        // What was eaten set against what was burned, on a bar from a
        // deficit to a surplus, with the plan's mark.
        Link { to: super::insight::route("energy-balance"), class: "card link-tile energy-card",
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
                span { "−{prefs::energy(scale_kcal)}" }
                span { "0" }
                span { "+{prefs::energy(scale_kcal)}" }
            }
            div { class: "energy-legend",
                span {
                    Icon { name: "utensils" }
                    "Eating "
                    b { {eaten_avg.map_or("—".into(), prefs::energy)} }
                }
                span {
                    Icon { name: "flame" }
                    "Burning "
                    b { {prefs::energy(burned_avg)} }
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
            Link { to: super::insight::route("expenditure"), class: "card tile link-tile tone-exp",
                TileHead { title: "Expenditure", icon: "flame" }
                div { class: "tile-num", {prefs::energy(expenditure)} span { class: "unit", " {energy_unit}" } }
                div { class: "muted", "{status}" }
                Sparkline { values: exp_series, class: "exp" }
            }
            Link { to: super::insight::route("weight"), class: "card tile link-tile tone-trend",
                TileHead { title: "Weight trend", icon: "scale" }
                div { class: "tile-num", "{trend_text}" span { class: "unit", " {weight_unit}" } }
                div { class: "muted", "{trend_change_text}" }
                Sparkline { values: trend_series, class: "trend" }
            }
            Link { to: super::insight::route("macros"), class: "card tile link-tile tone-accent",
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
            Link { to: super::insight::route("goal"), class: "card tile link-tile tone-trend",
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
            Link { to: super::insight::route("nutrients"), class: "card tile link-tile tone-success",
                TileHead { title: "Nutrients", icon: "leaf" }
                if nutrient_days > 0 {
                    div { class: "tile-num", "{nutrients_met}" span { class: "unit", " of {nutrients_known}" } }
                    div { class: "muted", "On target, last 7 days" }
                } else {
                    div { class: "tile-num", "—" }
                    div { class: "muted", "Log a few days to see this" }
                }
            }
            Link { to: super::insight::route("body"), class: "card tile link-tile",
                TileHead { title: "Body", icon: "ruler" }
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
                TileHead { title: "Water", icon: "drop" }
                div { class: "tile-num", {fmt0(water_ml)} span { class: "unit", " / {fmt0(water_goal)} ml" } }
                div { class: "bar-track tile-progress",
                    div { class: "bar-fill water-fill", style: "width: {(water_ml / water_goal.max(1.0) * 100.0).min(100.0):.0}%" }
                }
                div { class: "water-buttons",
                    for ml in [250.0, 500.0] {
                        button {
                            key: "{ml}",
                            class: "chip",
                            aria_label: "Log {ml} ml of water",
                            onclick: move |_| state.log_water(today, ml),
                            "+{ml}"
                        }
                    }
                }
            }
            section { class: "card tile",
                TileHead { title: "Habits", icon: "calendar-check" }
                div { class: "habit", span { "Weigh-ins" } span { class: "num", "{weighed_days}/7" } }
                div { class: "habit", span { "Days logged" } span { class: "num", "{logged_days}/7" } }
            }
        }
        WeighInCard {}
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
        format!("+{rounded:.0}")
    } else {
        format!("−{:.0}", rounded.abs())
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

/// What is left of today's target, or how far past it, in the user's energy
/// unit. Both are rounded before subtracting, so the number always matches
/// the "eaten / target" figures shown beside it. `{:.0}` rounds ties to
/// even, so this rounds the same way.
fn remaining_text(eaten: f64, target: f64) -> (String, bool) {
    let left = target.round_ties_even() - eaten.round_ties_even();
    (fmt0(left.abs()), left < 0.0)
}

#[component]
fn WeighInCard() -> Element {
    let state = use_context::<AppState>();
    let mut input = use_signal(String::new);
    let mut saved = use_signal(|| false);
    let value = input()
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .map(prefs::kg_from_input)
        .filter(|kg| (20.0..400.0).contains(kg));
    let unit = prefs::weight_symbol();
    rsx! {
        section { class: "card",
            h2 { "Weigh in" }
            div { class: "amount-row",
                input {
                    class: "qty",
                    r#type: "text",
                    "inputmode": "decimal",
                    placeholder: "{unit}",
                    aria_label: "Weight in {unit}",
                    value: "{input}",
                    oninput: move |e| {
                        input.set(e.value());
                        saved.set(false);
                    },
                }
                button {
                    class: "primary",
                    disabled: value.is_none(),
                    onclick: move |_| {
                        if let Some(kg) = value {
                            state.add_weigh_in(today(), kg);
                            input.set(String::new());
                            saved.set(true);
                        }
                    },
                    "Save"
                }
            }
            if saved() {
                p { class: "muted pad", "Saved. Your trend and expenditure have been updated." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(signed(0.3), "0");
        assert_eq!(signed(-0.4), "0");
    }
}
