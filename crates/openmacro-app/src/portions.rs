//! Last-used quantities are derived from the diary. Editing, deleting or
//! undoing a log therefore changes the next suggestion without a second store.

use std::collections::HashMap;

use chrono::NaiveDate;
use openmacro_core::food::{Food, parse_quantity};

use crate::keypad::{self, Unit};
use crate::state::{LogEntry, PlateItem, WATER_ID, is_ai_food};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Portions(HashMap<String, String>);

impl Portions {
    /// A backdated entry can only see history through its own hour.
    pub fn from_log(log: &[LogEntry], date: NaiveDate, hour: u32) -> Self {
        let mut latest: HashMap<&str, &LogEntry> = HashMap::new();
        let time = |entry: &LogEntry| (entry.date, entry.hour, entry.id);
        for entry in log {
            let Some(id) = entry.food_id.as_deref() else {
                continue;
            };
            // AI keys are derived from names, which can describe different foods.
            if id.trim().is_empty()
                || id == WATER_ID
                || is_ai_food(Some(id))
                || (entry.date, entry.hour) > (date, hour)
            {
                continue;
            }
            let newest = latest.entry(id).or_insert(entry);
            if time(entry) > time(newest) {
                *newest = entry;
            }
        }
        Self(
            latest
                .into_iter()
                .map(|(id, e)| (id.to_owned(), e.amount.clone()))
                .collect(),
        )
    }

    pub fn previous(&self, food: &Food) -> Option<Portion> {
        Portion::from_label(food, self.0.get(&food.id)?)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Portion {
    pub qty: String,
    pub unit: Unit,
}

impl Portion {
    /// Use the same amount and current nutrition in the list, keypad and log.
    pub fn item(&self, food: &Food) -> Option<PlateItem> {
        keypad::item_for(food, &self.qty, self.unit)
    }

    /// Match both the serving label and its logged weight. A recipe may now
    /// have a different yield, or an offline food only a reconstructed portion.
    pub fn from_label(food: &Food, label: &str) -> Option<Self> {
        let (first, rest) = label.split_once(' ')?;
        // The keypad saves decimals. A mixed number in an older label still
        // belongs to the quantity, even though it contains a space.
        let (qty, unit_text, keypad_label) = match rest.split_once(' ') {
            Some((frac, unit)) if frac.contains('/') && parse_quantity(frac).is_some() => {
                (&label[..first.len() + 1 + frac.len()], unit, rest)
            }
            _ => (first, rest, label),
        };
        let count = parse_quantity(qty).filter(|n| *n > 0.0)?;
        let portion = |unit| Self {
            qty: qty.into(),
            unit,
        };
        let available = keypad::units(food);
        let weight = unit_text
            .strip_suffix(" g)")
            .and_then(|s| s.rsplit_once(" ("));
        // Reuse the keypad's plural handling, independent of quantity syntax.
        let parsed = keypad::amount_from_label(food, keypad_label).map(|(_, u)| u);
        let Some((name, grams)) = weight else {
            // A parenthesis in an unweighed serving belongs to its name.
            let unit = if unit_text.contains(" (") {
                Unit::Serving(food.servings.iter().position(|s| s.label == unit_text)?)
            } else {
                parsed?
            };
            return available.contains(&unit).then(|| portion(unit));
        };
        if !available.contains(&Unit::Grams) {
            return None;
        }
        let total = grams
            .parse::<f64>()
            .ok()
            .filter(|g| g.is_finite() && *g > 0.0)?;
        // Labels round to two decimals. A named "oz" may be 28 g,
        // distinct from the keypad's ounce, and names can repeat.
        let matches = |unit| {
            keypad::unit_grams(food, unit)
                .is_some_and(|g| g > 0.0 && (g * count - total).abs() <= 0.005_001)
        };
        if let Some(unit) = parsed.filter(|&u| matches(u)) {
            return Some(portion(unit));
        }
        for (i, serving) in food.servings.iter().enumerate() {
            if serving.label == name && matches(Unit::Serving(i)) {
                return Some(portion(Unit::Serving(i)));
            }
        }
        // Keep the recorded weight if a serving changed or vanished.
        Some(Self {
            qty: grams.into(),
            unit: Unit::Grams,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foods::food_by_id;
    use openmacro_core::food::{FoodSource, Serving};

    fn entry(id: i64, day: u32, hour: u32, food_id: &str, amount: &str) -> LogEntry {
        LogEntry {
            id,
            date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            hour,
            name: "Eggs".into(),
            amount: amount.into(),
            nutrients: Default::default(),
            food_id: Some(food_id.into()),
            meal: None,
        }
    }

    #[test]
    fn latest_eligible_entry_wins_even_after_backdating_or_undo() {
        let food = food_by_id("eggs").unwrap();
        let log = [
            entry(9, 11, 9, &food.id, "3 large (150 g)"),
            entry(2, 12, 8, &food.id, "1 large (50 g)"),
            entry(7, 11, 9, &food.id, "2 large (100 g)"),
            entry(10, 11, 8, &food.id, "1 large (50 g)"),
            entry(1, 11, 10, &food.id, "4 large (200 g)"),
            entry(11, 11, 9, "custom:1", "7 g"),
        ];
        let previous = |entries: &[LogEntry], hour| {
            Portions::from_log(entries, log[0].date, hour)
                .previous(food)
                .map(|p| p.qty)
        };
        assert_eq!(previous(&log, 7), None);
        assert_eq!(previous(&log, 9).as_deref(), Some("3"));
        assert_eq!(previous(&log[1..], 9).as_deref(), Some("2"));
        assert_eq!(previous(&log, 10).as_deref(), Some("4"));
    }

    #[test]
    fn avoids_name_based_ids_and_unusable_amounts() {
        let mut log = ["", "ai:eggs", WATER_ID, " "].map(|id| entry(1, 1, 1, id, "20 g"));
        log[0].food_id = None;
        assert_eq!(
            Portions::from_log(&log, log[0].date, 1),
            Portions::default()
        );
        let eggs = food_by_id("eggs").unwrap();
        for label in [
            "0 g",
            "NaN g",
            "-2 g",
            "1 large (abc g)",
            "2 unknown",
            "1/0 large",
        ] {
            assert_eq!(Portion::from_label(eggs, label), None, "{label}");
        }
    }

    #[test]
    fn named_ounces_and_keypad_ounces_retain_their_distinct_weights() {
        let almonds = food_by_id("almonds").unwrap();
        for unit in [Unit::Serving(0), Unit::Ounces, Unit::Grams] {
            let item = keypad::item_for(almonds, "1 1/2", unit).unwrap();
            let portion = Portion::from_label(almonds, &item.amount).unwrap();
            assert_eq!(portion.unit, unit);
            assert_eq!(portion.item(almonds).unwrap(), item);
        }
        let mixed = Portion::from_label(almonds, "1 1/2 oz (42.52 g)").unwrap();
        assert_eq!(mixed.qty, "1 1/2");
        assert_eq!(mixed.unit, Unit::Ounces);
    }

    #[test]
    fn changed_servings_and_rebuilt_foods_retain_logged_grams() {
        let mut food = food_by_id("eggs").unwrap().clone();
        food.id = "custom:1".into();
        food.source = FoodSource::Recipe;
        food.servings = vec![
            Serving::new("bowl (small)", 60.0),
            Serving::new("bowl (small)", 80.0),
        ];
        let old = keypad::item_for(&food, "3/4", Unit::Serving(1)).unwrap();
        let label = &old.amount;
        assert_eq!(
            Portion::from_label(&food, label).unwrap().unit,
            Unit::Serving(1)
        );
        food.servings[1].grams = 100.0;
        let edited = Portion::from_label(&food, label).unwrap();
        assert_eq!(edited.unit, Unit::Grams);
        assert_eq!(edited.item(&food).unwrap().grams, old.grams);
        let rebuilt =
            crate::food_search::rebuild(&food.id, &food.name, label, &old.nutrients).unwrap();
        assert_eq!(Portion::from_label(&rebuilt.food, label), Some(edited));
    }

    #[test]
    fn menu_items_without_weights_only_accept_known_servings() {
        let roll = crate::eat_out::food("chain:sushi-hub:california-roll").unwrap();
        for label in ["3 roll", "3 rolls"] {
            let portion = Portion::from_label(&roll, label).unwrap();
            assert_eq!(portion.unit, Unit::Serving(0));
            let item = portion.item(&roll).unwrap();
            assert_eq!(item.amount, "3 rolls");
            assert!(item.grams.is_none());
        }
        for label in ["200 g", "1 oz (28.35 g)", "2 rolls (200 g)", "2 slices"] {
            assert_eq!(Portion::from_label(&roll, label), None);
        }
    }
}
