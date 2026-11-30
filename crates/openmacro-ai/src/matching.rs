//! Matching the model's foods to the food database.

use openmacro_core::food::{Food, FoodSource};
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_foods::FoodDb;

use crate::Item;

/// A model's item and the database food it matched, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct Matched {
    pub item: Item,
    pub food: Option<Food>,
}

impl Matched {
    /// Nutrients for the item's weight: from the matched food, or the
    /// model's own estimate when no food was close enough.
    pub fn nutrients(&self) -> NutrientProfile {
        match &self.food {
            Some(food) => food.per_100g.scaled(self.item.grams / 100.0),
            None => NutrientProfile::from_macros(
                self.item.kcal,
                self.item.protein_g,
                self.item.fat_g,
                self.item.carbs_g,
            ),
        }
    }
}

/// The searches to try for a model's food name, most specific first: all
/// its words, then fewer from the end (dropping descriptions like
/// "steamed"), then fewer from the start.
fn queries(name: &str) -> Vec<String> {
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    for n in (1..=words.len()).rev() {
        out.push(words[..n].join(" "));
    }
    for start in 1..words.len() {
        out.push(words[start..].join(" "));
    }
    out.dedup();
    out
}

/// Words in a name that say nothing about which food it is.
const FILLER: &[&str] = &["and", "with", "on", "the", "of", "in", "a", "or", "style"];

/// Ways of cooking. A cooked food has a different energy per gram from the
/// raw one, as it loses or takes up water.
const COOKED: &[&str] = &[
    "cooked",
    "boiled",
    "steamed",
    "baked",
    "roasted",
    "roast",
    "grilled",
    "broiled",
    "barbecued",
    "poached",
    "stewed",
    "braised",
    "sauteed",
    "microwaved",
    "toasted",
];

/// Words a database name may add, or leave out, without making it a
/// different food: how it was cut or trimmed, and the survey's notes on
/// fat and salt. Cooking words, in [`COOKED`], count the same way.
const NEUTRAL: &[&str] = &[
    "raw",
    "fresh",
    "plain",
    "regular",
    "nfs",
    "ns",
    "prepared",
    "unpeeled",
    "peeled",
    "drained",
    "flesh",
    "meat",
    "only",
    "lean",
    "whole",
    "sliced",
    "diced",
    "chopped",
    "piece",
    "cut",
    "trimmed",
    "oven",
    "no",
    "added",
    "fat",
    "as",
    "to",
    "type",
    "ingredient",
    "without",
    "salt",
    "from",
    "made",
    "composite",
];

/// Words that make a database food a different thing from the one asked
/// for, with very different energy per gram, unless the name asks for
/// them: dried rice is not cooked rice, and steak sauce is not steak.
const DIFFERENT: &[&str] = &[
    "dried",
    "dry",
    "dehydrated",
    "uncooked",
    "powder",
    "powdered",
    "concentrate",
    "flour",
    "mix",
    "sauce",
    "juice",
    "pie",
    "soup",
    "sandwich",
    "dressing",
    "seasoning",
    "flavored",
    "flavoured",
    "candied",
    "cake",
    "candy",
    "oil",
    "syrup",
    "drink",
    "chip",
    "bit",
    "roll",
    "topping",
    "meatless",
    "imitation",
    "substitute",
    "vegetarian",
    "vegan",
    "breaded",
    "battered",
    "coated",
    "fried",
    "skin",
];

/// Matches no further than this are a different food. A name's food word
/// missing, or a word that makes it a different food, is enough.
const MAX_DISTANCE: f64 = 3.0;

/// How many times more or less energy the matched food may have than the
/// model's own estimate before it is taken to be a different food, such as
/// dry lentils for cooked ones.
const MAX_ENERGY_RATIO: f64 = 1.5;

/// A word's simple singular form, so "chickpeas" finds "chickpea" and
/// "berries" finds "berry".
fn stem(word: &str) -> String {
    let w = word.to_lowercase();
    if w.len() > 4 && w.ends_with("ies") {
        format!("{}y", &w[..w.len() - 3])
    } else if w.len() > 4 && w.ends_with("oes") {
        w[..w.len() - 2].to_string()
    } else if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") {
        w[..w.len() - 1].to_string()
    } else {
        w
    }
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(stem)
        .collect()
}

/// Whether two words are the same, allowing a short ending on one
/// ("chees" and "cheese"), but not a longer word ("meat" and "meatball").
fn same_word(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    short == long || (short.len() >= 4 && long.len() - short.len() <= 2 && long.starts_with(short))
}

fn is(word: &str, list: &[&str]) -> bool {
    list.contains(&word)
}

/// A restaurant item in the USDA data, named after the chain in capitals,
/// such as "DENNY'S, hash browns".
fn restaurant(name: &str) -> bool {
    let first = name.split(',').next().unwrap_or_default();
    first.chars().filter(|c| c.is_alphabetic()).count() >= 3
        && !first.chars().any(|c| c.is_lowercase())
}

/// How far a database food is from the name asked for: lower is closer.
/// - Each food word of the name it lacks counts 3; a cooking or other
///   neutral word only 0.5.
/// - Each word it adds counts 1, or 3 if the word makes it a different
///   food, such as "dried" or "sauce".
/// - Raw food for a name that says cooked counts 3, and fat added that the
///   name doesn't mention 1.
/// - Branded foods count 2 and restaurant foods 3, as the model names
///   generic foods.
fn distance(wanted: &[String], food: &Food) -> f64 {
    let have = words(&food.name);
    let asked = |h: &str| wanted.iter().any(|w| same_word(w, h));
    let mut d = 0.0;
    for w in wanted {
        if !have.iter().any(|h| same_word(w, h)) {
            d += if is(w, NEUTRAL) || is(w, COOKED) {
                0.5
            } else {
                3.0
            };
        }
    }
    for (i, h) in have.iter().enumerate() {
        let previous = if i > 0 { have[i - 1].as_str() } else { "" };
        // "no dressing", "without salt" and "with skin" add no new food.
        if matches!(previous, "no" | "without")
            || (previous == "with" && h == "skin")
            || asked(h)
            || is(h, FILLER)
            || is(h, NEUTRAL)
            || is(h, COOKED)
        {
            continue;
        }
        d += if is(h, DIFFERENT) { 3.0 } else { 1.0 };
    }
    if wanted.iter().any(|w| is(w, COOKED)) && have.iter().any(|h| h == "raw") {
        d += 3.0;
    }
    let fat_added = have.windows(2).any(|p| p[0] == "fat" && p[1] == "added");
    if fat_added && !["fat", "oil", "butter", "fried"].iter().any(|w| asked(w)) {
        d += 1.0;
    }
    if food.source == FoodSource::Branded {
        d += 2.0;
    }
    if restaurant(&food.name) {
        d += 3.0;
    }
    d
}

/// The database food closest to `name`, among the results of every search
/// in [`queries`], with its [`distance`]. Ties go to the more specific
/// search and the better search rank. Foods without an energy value are
/// skipped.
pub fn closest_food(db: &FoodDb, name: &str, regions: u8) -> Option<(Food, f64)> {
    let wanted: Vec<String> = words(name).into_iter().filter(|w| !is(w, FILLER)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut best: Option<(f64, f64, Food)> = None;
    for (q, query) in queries(name).iter().enumerate() {
        for (rank, hit) in db
            .search(query, regions, 60)
            .unwrap_or_default()
            .into_iter()
            .enumerate()
        {
            if !seen.insert(hit.row_id) || hit.food.per_100g.get(Nutrient::Energy).is_none() {
                continue;
            }
            let d = distance(&wanted, &hit.food);
            let order = d + rank as f64 * 0.01 + q as f64 * 0.001;
            if best.as_ref().is_none_or(|(b, _, _)| order < *b) {
                best = Some((order, d, hit.food));
            }
        }
    }
    best.map(|(_, d, food)| (food, d))
}

/// The database food for `name`, if one is close enough to be the same
/// food.
pub fn best_food(db: &FoodDb, name: &str, regions: u8) -> Option<Food> {
    closest_food(db, name, regions)
        .filter(|(_, d)| *d < MAX_DISTANCE)
        .map(|(food, _)| food)
}

/// Whether the food's energy for the item's weight is near enough the
/// model's own estimate to be the same food. True when the model gave no
/// estimate.
fn plausible(item: &Item, food: &Food) -> bool {
    let Some(per_100g) = food.per_100g.get(Nutrient::Energy) else {
        return false;
    };
    if item.kcal <= 0.0 {
        return true;
    }
    let ratio = per_100g * item.grams / 100.0 / item.kcal;
    (1.0 / MAX_ENERGY_RATIO..=MAX_ENERGY_RATIO).contains(&ratio)
}

/// Matches each of the model's items to a database food: the closest one,
/// if it is close enough by name and its energy is plausible next to the
/// model's estimate.
pub fn match_items(db: &FoodDb, items: &[Item], regions: u8) -> Vec<Matched> {
    items
        .iter()
        .map(|item| Matched {
            item: item.clone(),
            food: best_food(db, &item.name, regions).filter(|f| plausible(item, f)),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_drop_words_from_either_end() {
        assert_eq!(
            queries("chicken breast, roasted"),
            vec![
                "chicken breast roasted",
                "chicken breast",
                "chicken",
                "breast roasted",
                "roasted",
            ]
        );
        assert_eq!(queries("rice"), vec!["rice"]);
        assert!(queries(" , ").is_empty());
    }

    fn food(name: &str, source: FoodSource, kcal: f64) -> Food {
        Food {
            id: name.into(),
            name: name.into(),
            brand: None,
            source,
            barcode: None,
            per_100g: NutrientProfile::from_macros(kcal, 0.0, 0.0, 0.0),
            servings: vec![],
        }
    }

    /// How far `found` is from the model's `name`.
    fn d(name: &str, found: &str) -> f64 {
        let wanted: Vec<String> = words(name).into_iter().filter(|w| !is(w, FILLER)).collect();
        distance(&wanted, &food(found, FoodSource::Common, 100.0))
    }

    #[test]
    fn words_are_singular() {
        assert_eq!(
            words("Berries, potatoes, glass"),
            ["berry", "potato", "glass"]
        );
        assert!(same_word("roast", "roasted"));
        assert!(!same_word("meat", "meatball"));
    }

    #[test]
    fn the_closest_food_is_the_same_food_in_the_same_state() {
        assert!(d("apple", "Apple, raw") < d("apple", "Apple, dried"));
        let rice = "white rice, cooked";
        assert!(d(rice, "Rice, white, cooked, no added fat") < d(rice, "Rice, white, uncooked"));
        let pork = "pork loin, roasted";
        assert!(d(pork, "Pork, loin, cooked, roasted") < d(pork, "Pork, loin roast, lean, raw"));
        assert!(
            d("hash browns", "Potato, hash brown, NFS") < d("hash browns", "DENNY'S, hash browns")
        );
        assert_eq!(d("chickpeas", "Chickpea"), 0.0);
        // "no dressing" adds no dressing.
        assert!(d("caesar salad", "Caesar salad, with romaine, no dressing") < MAX_DISTANCE);
    }

    #[test]
    fn different_foods_are_too_far_to_match() {
        assert!(d("steak", "Steak sauce") >= MAX_DISTANCE);
        // A mixed dish isn't one of its parts.
        assert!(d("chia seed pudding", "Chia seeds") >= MAX_DISTANCE);
        assert!(d("meatballs, cooked", "Cooked Prawn Meat") >= MAX_DISTANCE);
        assert!(d("egg white, cooked", "Egg, white, cooked, fat added") > 0.0);
    }

    #[test]
    fn matches_need_energy_near_the_models_estimate() {
        let item = Item {
            name: "black lentils, cooked".into(),
            grams: 90.0,
            kcal: 104.0,
            protein_g: 8.0,
            fat_g: 0.5,
            carbs_g: 18.0,
        };
        assert!(plausible(
            &item,
            &food("Lentils, cooked", FoodSource::Common, 116.0)
        ));
        // Dry lentils have three times the energy.
        let dry = food("Black lentils", FoodSource::Branded, 309.0);
        assert!(!plausible(&item, &dry));
        let no_estimate = Item { kcal: 0.0, ..item };
        assert!(plausible(&no_estimate, &dry));
    }

    #[test]
    fn unmatched_items_keep_the_models_estimate() {
        let item = Item {
            name: "mystery stew".into(),
            grams: 300.0,
            kcal: 360.0,
            protein_g: 20.0,
            fat_g: 15.0,
            carbs_g: 30.0,
        };
        let unmatched = Matched {
            item: item.clone(),
            food: None,
        };
        assert_eq!(unmatched.nutrients().get(Nutrient::Energy), Some(360.0));
    }
}
