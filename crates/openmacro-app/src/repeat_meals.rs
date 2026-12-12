//! Meals the logger can repeat from diary snapshots, including their original portions.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use openmacro_core::nutrients::Nutrient;

use crate::state::{LogEntry, WATER_ID};

#[derive(Clone, Debug, PartialEq)]
pub struct Meal {
    pub date: NaiveDate,
    pub hour: u32,
    pub title: String,
    pub entries: Vec<LogEntry>,
}

/// Match the diary's grouping of named meals within a clock hour. Unnamed
/// entries in that hour form a separate set. Singles already appear in Recent.
pub fn recent(log: &[LogEntry], date: NaiveDate, hour: u32, limit: usize) -> Vec<Meal> {
    if limit == 0 {
        return Vec::new();
    }
    let mut groups = BTreeMap::new();
    for entry in log {
        let slot = (entry.date, entry.hour);
        if slot >= (date, hour) || (date - entry.date).num_days() > 30 || entry.hour >= 24 {
            continue;
        }
        // Quick Add has no food ID, but a sauce entered by energy still
        // contributes to the meal. Water is tracked separately.
        if entry.food_id.as_deref() == Some(WATER_ID)
            || (entry.nutrients.get_or_zero(Nutrient::Energy) <= 0.0
                && (entry.food_id.is_none() || entry.nutrients.get_or_zero(Nutrient::Water) > 0.0))
        {
            continue;
        }
        let key = (entry.date, entry.hour, entry.meal.as_deref());
        groups.entry(key).or_insert_with(Vec::new).push(entry);
    }

    let mut groups: Vec<_> = groups
        .into_iter()
        .filter(|(_, items)| items.len() > 1)
        .collect();
    // Prefer meals within two hours of the selected clock time,
    // including across midnight. Recency wins within each group.
    groups.sort_by_key(|((day, time, _), _)| {
        let gap = time.abs_diff(hour);
        ((3..22).contains(&gap), Reverse((*day, *time)))
    });

    let mut seen = HashSet::new();
    groups
        .into_iter()
        .filter_map(|((date, hour, name), mut items)| {
            // Ignore entry order but keep repeated ingredients and changed
            // portions. Quick Adds can share the same name and "1 entry" label.
            let mut portions: Vec<_> = items
                .iter()
                .map(|item| {
                    let macros = [
                        Nutrient::Energy,
                        Nutrient::Protein,
                        Nutrient::Fat,
                        Nutrient::Carbs,
                    ]
                    .map(|n| item.nutrients.get_or_zero(n).to_bits());
                    (
                        item.food_id.as_deref(),
                        item.name.as_str(),
                        item.amount.as_str(),
                        macros,
                    )
                })
                .collect();
            portions.sort_unstable();
            if !seen.insert((name, portions)) {
                return None;
            }
            items.sort_by_key(|e| e.id);
            let title = match name {
                Some(title) if !title.trim().is_empty() => title.trim().to_string(),
                _ => food_title(&items, hour),
            };
            Some(Meal {
                date,
                hour,
                title,
                entries: items.into_iter().cloned().collect(),
            })
        })
        .take(limit)
        .collect()
}

fn food_title(items: &[&LogEntry], hour: u32) -> String {
    let mut names = items
        .iter()
        .map(|item| item.name.split(',').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("Quick add"));
    let Some(first) = names.next() else {
        return match hour {
            5..=10 => "Breakfast",
            11..=14 => "Lunch",
            17..=21 => "Dinner",
            _ => "Snack",
        }
        .to_string();
    };
    match names.find(|name| !name.eq_ignore_ascii_case(first)) {
        Some(second) if first.chars().count() + second.chars().count() <= 36 => {
            format!("{first} & {second}")
        }
        _ => first.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use openmacro_core::nutrients::NutrientProfile;

    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 12).unwrap()
    }

    fn food(id: i64, days_ago: i64, hour: u32, name: &str) -> LogEntry {
        LogEntry {
            id,
            date: today() - Duration::days(days_ago),
            hour,
            name: name.into(),
            food_id: Some(name.into()),
            amount: "100 g".into(),
            nutrients: NutrientProfile::from_macros(120.0, 10.0, 4.0, 11.0),
            meal: None,
        }
    }

    #[test]
    fn keeps_hour_groups_and_named_meals_separate() {
        let mut log = vec![
            food(4, 1, 9, "Jam"),
            food(1, 1, 9, "Toast, toasted"),
            food(3, 1, 9, "Oats"),
            food(5, 1, 9, "Honey"),
            food(7, 1, 9, "Fruit"),
            food(6, 1, 9, "Rice"),
            food(2, 1, 8, "Milk"),
            food(8, 1, 9, WATER_ID),
        ];
        log[2].meal = Some("Porridge".into());
        log[3].meal = Some("Porridge".into());
        log[4].meal = Some("Fruit bowl".into());
        log[5].meal = Some("Fruit bowl".into());
        let meals = recent(&log, today(), 9, 10);
        assert_eq!(meals.len(), 3);
        let find = |name| meals.iter().find(|m| m.title == name).unwrap();
        assert_eq!(
            find("Toast & Jam").entries,
            [log[1].clone(), log[0].clone()]
        );
        assert_eq!(find("Porridge").entries, log[2..4]);
        assert_eq!(find("Fruit bowl").entries, [log[5].clone(), log[4].clone()]);
    }

    #[test]
    fn prefers_similar_times_and_limits_to_past_hours_in_last_month() {
        let mut log = Vec::new();
        for (days, hour, name) in [
            (-1, 1, "Tomorrow"),
            (0, 1, "Current"),
            (0, 2, "Later"),
            (31, 1, "Too old"),
            (30, 1, "Older"),
            (1, 23, "Late"),
            (1, 12, "Lunch"),
        ] {
            log.extend([food(1, days, hour, name), food(2, days, hour, "Tea")]);
        }
        let meals = recent(&log, today(), 1, 10);
        assert_eq!(meals.len(), 3);
        assert_eq!(meals[0].hour, 23);
        assert_eq!(meals[1].date, today() - Duration::days(30));
        assert_eq!(meals[2].hour, 12);
        assert_eq!(recent(&log, today(), 1, 1), meals[..1]);
        assert!(recent(&log, today(), 1, 0).is_empty());
    }

    #[test]
    fn ignores_order_but_keeps_changed_food_ids_and_portions() {
        let mut log: Vec<_> = (1..=4)
            .flat_map(|days| [food(1, days, 7, "Oats"), food(2, days, 7, "Milk")])
            .collect();
        log[2].id = 3;
        log[4].amount = "50 g".into();
        log[6].food_id = Some("custom:oats".into());
        let meals = recent(&log, today(), 8, 10);
        assert_eq!(meals.len(), 3);
        assert_eq!(meals[0].entries, log[..2]);
        assert_eq!(meals[1].entries[0].amount, "50 g");
        assert_eq!(meals[2].entries[0].food_id.as_deref(), Some("custom:oats"));
    }

    #[test]
    fn quick_adds_keep_their_values_and_water_alone_cannot_make_a_meal() {
        let quick = |id, days, kcal| LogEntry {
            food_id: None,
            amount: "1 entry".into(),
            nutrients: NutrientProfile::new().with(Nutrient::Energy, kcal),
            ..food(id, days, 18, "Quick add")
        };
        let log = [
            food(1, 1, 18, "Rice"),
            quick(2, 1, 30.0),
            food(3, 2, 18, "Rice"),
            quick(4, 2, 60.0),
            food(5, 3, 18, "Rice"),
            food(6, 3, 18, WATER_ID),
            quick(7, 4, 50.0),
            quick(8, 4, 80.0),
        ];
        let meals = recent(&log, today(), 18, 8);
        assert_eq!(meals.len(), 3);
        assert_eq!(meals[0].title, "Rice");
        assert_eq!(meals[0].entries[1], log[1]);
        assert_eq!(meals[1].entries[1], log[3]);
        assert_eq!(meals[2].title, "Dinner");
    }
}
