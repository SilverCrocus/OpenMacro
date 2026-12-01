//! The logging streak: how many days in a row have food logged.
//!
//! Logging every day is what makes the expenditure estimate sharp, so the
//! streak rewards exactly that, not hitting targets.

use std::collections::{BTreeMap, HashSet};

use chrono::{Duration, NaiveDate};
use openmacro_core::expenditure::DayStatus;
use openmacro_core::log::LogEntry;

use crate::state::WATER_ID;

/// Days in a row up to `today` with food logged, or marked fasted. Water
/// alone doesn't count. Today joins once something's logged; until then the
/// streak runs to yesterday, so it isn't lost before the day is over.
pub fn logging_streak(
    log: &[LogEntry],
    status: &BTreeMap<NaiveDate, DayStatus>,
    today: NaiveDate,
) -> u32 {
    let logged: HashSet<NaiveDate> = log
        .iter()
        .filter(|e| e.food_id.as_deref() != Some(WATER_ID))
        .map(|e| e.date)
        .chain(
            status
                .iter()
                .filter(|(_, s)| **s == DayStatus::Fasted)
                .map(|(d, _)| *d),
        )
        .collect();
    let mut day = if logged.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut days = 0;
    while logged.contains(&day) {
        days += 1;
        day -= Duration::days(1);
    }
    days
}

/// Whether a streak of `days` is worth celebrating: 3 days, a week, two,
/// three, a month, 50 days, then every 100.
pub fn is_milestone(days: u32) -> bool {
    matches!(days, 3 | 7 | 14 | 21 | 30 | 50) || (days >= 100 && days % 100 == 0)
}

#[cfg(test)]
mod tests {
    use openmacro_core::nutrients::NutrientProfile;

    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn entry(date: NaiveDate, food_id: &str) -> LogEntry {
        LogEntry {
            id: 0,
            date,
            hour: 12,
            name: "Food".into(),
            amount: "100 g".into(),
            nutrients: NutrientProfile::new(),
            food_id: Some(food_id.into()),
            meal: None,
        }
    }

    #[test]
    fn counts_days_in_a_row_back_from_today() {
        let log = [entry(day(8), "a"), entry(day(9), "b"), entry(day(10), "c")];
        assert_eq!(logging_streak(&log, &BTreeMap::new(), day(10)), 3);
        // A gap ends it.
        let log = [entry(day(7), "a"), entry(day(9), "b"), entry(day(10), "c")];
        assert_eq!(logging_streak(&log, &BTreeMap::new(), day(10)), 2);
    }

    #[test]
    fn today_unlogged_keeps_yesterdays_streak() {
        let log = [entry(day(8), "a"), entry(day(9), "b")];
        assert_eq!(logging_streak(&log, &BTreeMap::new(), day(10)), 2);
        // But a day missed before that ends it.
        assert_eq!(logging_streak(&log, &BTreeMap::new(), day(11)), 0);
    }

    #[test]
    fn fasted_days_count_and_water_alone_does_not() {
        let log = [entry(day(8), "a"), entry(day(10), "c")];
        let fasted = BTreeMap::from([(day(9), DayStatus::Fasted)]);
        assert_eq!(logging_streak(&log, &fasted, day(10)), 3);
        let log = [entry(day(9), "a"), entry(day(10), WATER_ID)];
        assert_eq!(logging_streak(&log, &BTreeMap::new(), day(10)), 1);
    }

    #[test]
    fn milestones() {
        let hits: Vec<u32> = (1..=400).filter(|d| is_milestone(*d)).collect();
        assert_eq!(hits, [3, 7, 14, 21, 30, 50, 100, 200, 300, 400]);
    }
}
