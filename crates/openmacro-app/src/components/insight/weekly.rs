//! Monday–Sunday review. Compare matching weekdays and never treat an
//! unfinished log as a low-intake day.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate};
use dioxus::prelude::*;
use openmacro_core::checkin::CheckIn;
use openmacro_core::expenditure::DayStatus;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::targets::MacroTargets;

use super::{AppState, CoachSnapshot, Icon, Macro, Route, prefs, signed, today};
use crate::state::{target_on, week_start};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Status {
    Complete,
    Partial,
    Fasted,
    Missing,
    Today,
    Future,
}

impl Status {
    fn description(self) -> &'static str {
        match self {
            Self::Complete => "Logged",
            Self::Partial => "Partly logged",
            Self::Fasted => "Fasted",
            Self::Missing => "No food logged",
            Self::Today => "Today",
            Self::Future => "Upcoming",
        }
    }
}

struct Day {
    date: NaiveDate,
    status: Status,
    totals: NutrientProfile,
    target: MacroTargets,
}

struct Week {
    days: [Day; 7],
    elapsed: usize,
}

impl Week {
    fn new(
        totals_by_date: &mut BTreeMap<NaiveDate, NutrientProfile>,
        statuses: &BTreeMap<NaiveDate, DayStatus>,
        check_ins: &[CheckIn],
        coach: &CoachSnapshot,
        start: NaiveDate,
        elapsed: usize,
    ) -> Self {
        let days = std::array::from_fn(|i| {
            let date = start + Duration::days(i as i64);
            let totals = totals_by_date.remove(&date).unwrap_or_default();
            let status = if i > elapsed {
                Status::Future
            } else if i == elapsed {
                Status::Today
            } else {
                match statuses.get(&date).copied().unwrap_or_default() {
                    DayStatus::Fasted => Status::Fasted,
                    DayStatus::Partial => Status::Partial,
                    DayStatus::Normal if totals.get_or_zero(Nutrient::Energy) > 0.0 => {
                        Status::Complete
                    }
                    DayStatus::Normal => Status::Missing,
                }
            };
            let target =
                target_on(date, check_ins, coach).unwrap_or_else(|| coach.target_for(date));
            Day {
                date,
                totals,
                status,
                target,
            }
        });
        Self { days, elapsed }
    }

    fn count(&self) -> usize {
        self.days
            .iter()
            .filter(|d| d.status == Status::Complete)
            .count()
    }

    fn averages(&self, metric: Macro) -> Option<(f64, f64)> {
        let mut eaten = 0.0;
        let mut target = 0.0;
        let mut count = 0;
        for day in self.days.iter().filter(|d| d.status == Status::Complete) {
            eaten += metric.eaten(&day.totals);
            target += metric.target(&day.target);
            count += 1;
        }
        (count > 0).then(|| (eaten / count as f64, target / count as f64))
    }

    // When either week has gaps compare only the weekdays logged in both.
    fn change(&self, previous: &Self, metric: Macro) -> Option<(f64, usize)> {
        let mut delta = 0.0;
        let mut count = 0;
        for (day, prior) in self.days.iter().take(self.elapsed).zip(&previous.days) {
            if day.status == Status::Complete && prior.status == Status::Complete {
                delta += metric.eaten(&day.totals) - metric.eaten(&prior.totals);
                count += 1;
            }
        }
        (count > 0).then(|| (delta / count as f64, count))
    }
}

fn week_label(start: NaiveDate) -> String {
    let end = start + Duration::days(6);
    let format = if start.month() == end.month() {
        "%-d"
    } else {
        "%-d %b"
    };
    format!("{}–{}", start.format(format), end.format("%-d %b %Y"))
}

#[component]
pub(super) fn WeeklyReview() -> Element {
    let mut state = use_context::<AppState>();
    let open = super::super::navigation::use_open_page();
    let snapshot = use_context::<Memo<CoachSnapshot>>();
    let coach = snapshot.read();
    let now = today();
    let this_week = week_start(now);
    let mut position = use_context::<Signal<super::Positions>>();
    let (selected, picked) = position
        .read()
        .review
        .unwrap_or((this_week, Macro::Calories));
    let log = state.log.read();
    let weigh_ins = state.weigh_ins.read();
    let statuses = state.day_status.read();
    let check_ins = state.check_ins.read();
    let first = log
        .iter()
        .map(|e| e.date)
        .chain(weigh_ins.iter().map(|w| w.date))
        .chain(statuses.keys().copied())
        .min()
        .map(week_start)
        .unwrap_or(this_week)
        .min(this_week);
    let start = selected.clamp(first, this_week);
    let prior = start - Duration::days(7);
    let elapsed = (now - start).num_days().clamp(0, 7) as usize;
    let mut totals = super::totals_by_date(&log, prior, start + Duration::days(6));
    let mut build = |date, n| Week::new(&mut totals, &statuses, &check_ins, &coach, date, n);
    let week = build(start, elapsed);
    let previous = build(prior, 7);
    let count = week.count();
    let unit = picked.unit();
    let tone = picked.tone();
    let summary = week.averages(picked);
    let change = week.change(&previous, picked);
    let has_incomplete = week
        .days
        .iter()
        .any(|day| day.status != Status::Complete && picked.eaten(&day.totals) > 0.0);
    let scale = week
        .days
        .iter()
        .map(|day| picked.eaten(&day.totals).max(picked.target(&day.target)))
        .fold(1.0, f64::max);
    let end = (start + Duration::days(elapsed as i64 - 1))
        .format("%-d %b")
        .to_string();
    let weight_days = week
        .days
        .iter()
        .filter(|d| d.date <= now && weigh_ins.iter().any(|w| w.date == d.date))
        .count();
    let trend_delta = |date| {
        coach
            .trend
            .iter()
            .find(|t| t.date == date)
            .map(|t| t.trend_kg)
    };
    let through = (start + Duration::days(6)).min(now);
    let delta = trend_delta(through)
        .zip(trend_delta(start - Duration::days(1)))
        .map(|(a, b)| signed(prefs::weight_value(a - b), 2, prefs::weight_symbol()));
    let day_label = if count == 1 { "day" } else { "days" };
    rsx! {
        div { class: "review-nav",
            button { class: "icon-btn", disabled: start == first, aria_label: "Previous week",
                onclick: move |_| position.write().review = Some((prior, picked)), Icon { name: "left" }
            }
            strong { aria_live: "polite", {week_label(start)} }
            button { class: "icon-btn", disabled: start == this_week, aria_label: "Next week",
                onclick: move |_| position.write().review = Some((start + Duration::days(7), picked)), Icon { name: "right" }
            }
        }
        section { class: "card week-story plot-{tone}",
            div { class: "reading-caption", "{picked.label()} per day" }
            if let Some((avg, _)) = summary {
                div { class: "reading-value", {super::number(avg, 0)} small { "{unit}" } }
                p { class: "week-comparison",
                    if let Some((diff, n)) = change {
                        strong { {signed(diff, 0, unit)} }
                        if n == count {
                            " vs last week · {n} matched {day_label}"
                        } else {
                            " vs last week on {n} of {count} logged days"
                        }
                    } else {
                        "Based on {count} fully logged {day_label}"
                    }
                }
            } else {
                h2 { "No complete food logs yet" }
                p { class: "week-comparison",
                    if start == this_week { "Your average will appear after a full day of logging." }
                    else { "Open a day below to review its food log." }
                }
            }
            div { class: "review-bars",
                for d in &week.days {
                    {
                        let date = d.date;
                        let value = picked.eaten(&d.totals);
                        let target = picked.target(&d.target);
                        let label = d.status.description();
                        let when = date.format("%A %-d %B").to_string();
                        let amount = if value > 0.0 || d.status == Status::Complete { super::number(value,0) } else { "—".into() };
                        rsx! {
                            button { class: "review-weekday", key: "{date}",
                                class: if d.status != Status::Complete { "incomplete" },
                                aria_current: if date == now { "date" },
                                aria_label: "Open food log for {when}. {label}. {amount} {unit} of {target:.0} {unit}.",
                                onclick: move |event| {
                                    state.selected_date.set(date);
                                    open.call((Route::FoodLog {}, event));
                                },
                                span { class: "review-rail",
                                    span { class: "review-fill", style: "height: {100.0 * value / scale:.2}%" }
                                    span { class: "review-goal", style: "bottom: {100.0 * target / scale:.2}%" }
                                }
                                span { {date.format("%a").to_string()} }
                            }
                        }
                    }
                }
            }
            div { class: "week-key",
                span { "Eaten" } span { "Target" } if has_incomplete { span { "Incomplete" } }
            }
        }
        div { class: "week-heading",
            h2 { "Daily averages" }
            if elapsed > 0 { span { "{count} of {elapsed} days" } }
        }
        div { class: "review-metrics", role: "group", aria_label: "Choose a weekly chart",
            for m in Macro::ALL {
                {
                    let name = m.label();
                    let color = m.tone();
                    let amounts = week.averages(m);
                    rsx! {
                        button {
                            key: "{name}", class: "review-metric plot-{color}", aria_pressed: "{m == picked}",
                            onclick: move |_| position.write().review = Some((start, m)),
                            span { "{name}" }
                            if let Some((average, goal)) = amounts {
                                strong { {super::number(average,0)} }
                                small { "/ " {super::number(goal,0)} " {m.unit()}" }
                            } else {
                                small { "—" }
                            }
                        }
                    }
                }
            }
        }
        p { class: "week-note",
            if elapsed == 0 {
                "This week starts today."
                if start > first { " Open last week to review earlier days." }
            }
            else {
                "Averages through {end} exclude partial, fasted and unlogged days. Comparisons use weekdays logged in both weeks."
            }
        }
        super::super::PageLink { class: "week-trend", to: super::route("weight"),
            span {
                strong { "Weight trend" }
                small { if weight_days == 1 { "Weighed in on 1 day" } else if weight_days == 0 { "No weigh-ins this week" } else { "Weighed in on {weight_days} days" } }
            }
            if let Some(delta) = delta.filter(|_| weight_days > 0) { b { "{delta}" } }
            Icon { name: "right" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn matches_only_complete_weekdays_before_today() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let mut data = crate::seed::demo(today);
        let start = week_start(today);
        let prior = start - Duration::days(7);
        data.day_status.insert(start, DayStatus::Partial);
        data.day_status
            .insert(prior + Duration::days(1), DayStatus::Fasted);
        let coach = CoachSnapshot::compute(&data, today);
        let build = |start, elapsed| {
            let mut totals =
                super::super::totals_by_date(&data.log, start, start + Duration::days(6));
            Week::new(
                &mut totals,
                &data.day_status,
                &data.check_ins,
                &coach,
                start,
                elapsed,
            )
        };
        let week = build(start, 5);
        let previous = build(prior, 7);
        assert_eq!(week.count(), 4);
        assert_eq!(week.days[5].status, Status::Today);
        assert_eq!(week.days[6].status, Status::Future);
        let (change, count) = week.change(&previous, Macro::Protein).unwrap();
        assert_eq!(count, 3);
        let sum = |w: &Week| {
            w.days[2..5]
                .iter()
                .map(|d| d.totals.get_or_zero(Nutrient::Protein))
                .sum::<f64>()
        };
        assert!((change - (sum(&week) - sum(&previous)) / 3.0).abs() < 1e-8);
        let monday = build(start, 0);
        assert_eq!(monday.count(), 0);
        assert_eq!(monday.averages(Macro::Protein), None);
        assert_eq!(monday.change(&previous, Macro::Protein), None);
    }

    #[test]
    fn calendar_ranges_show_the_month_boundary() {
        assert_eq!(
            week_label(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()),
            "30 Nov–6 Dec 2026"
        );
        assert_eq!(
            week_label(NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()),
            "7–13 Dec 2026"
        );
    }
}
