//! Meal suggestions shared by the nearby list, map and comparison.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use chrono::{Datelike, NaiveDateTime};
use openmacro_core::eat_out::{Suggestions, suggest};
use openmacro_core::food::{Amount, Food};
use openmacro_core::hours::Status;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::places::{Nearby, walk_minutes};

use crate::eat_out::{self, Chain};
use crate::near_filter::{self, Filter, HIGH_PROTEIN, simplify};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Fit,
    Walk,
    Protein,
    Calories,
}

impl Sort {
    pub const ALL: [Self; 4] = [Self::Fit, Self::Walk, Self::Protein, Self::Calories];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fit => "Best fit",
            Self::Walk => "Shortest walk",
            Self::Protein => "Most protein",
            Self::Calories => "Fewest calories",
        }
    }
}

pub struct Criteria<'a> {
    pub filters: &'a [Filter],
    pub query: &'a str,
    pub sort: Sort,
    pub now: NaiveDateTime,
    pub clock_24h: bool,
    pub kcal_left: f64,
    pub kcal_target: f64,
    pub protein_left: f64,
    pub hour: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub near: Nearby,
    pub hours: Option<String>,
    pub open: bool,
    pub dish: Option<Dish>,
}

/// The portion used both to rank the dish and to log it.
#[derive(Debug, Clone, PartialEq)]
pub struct Dish {
    pub food: &'static Food,
    pub amount: Amount,
    pub nutrients: NutrientProfile,
    pub category: &'static str,
}

impl Dish {
    pub fn kcal(&self) -> f64 {
        self.nutrients.get_or_zero(Nutrient::Energy)
    }

    pub fn protein(&self) -> f64 {
        self.nutrients.get_or_zero(Nutrient::Protein)
    }
}

impl Criteria<'_> {
    // Reward closing the protein gap and protein per calorie, with a small
    // penalty for overshooting or walking further. Once the goal is met,
    // prefer the nearest fitting meal.
    fn score(&self, kcal: f64, protein: f64, walk: f64) -> f64 {
        if self.protein_left <= 0.0 {
            return -walk;
        }
        let covered = protein.min(self.protein_left) / self.protein_left.max(1.0);
        let extra = (protein - self.protein_left).max(0.0);
        0.65 * covered + 0.35 * (4.0 * protein / kcal) - 0.008 * extra - 0.006 * walk
    }

    /// Search and filter the menu before choosing a portion. A search can
    /// explicitly ask for a side, drink or breakfast outside normal hours.
    fn choose(&self, chain: &'static Chain, terms: &[&str]) -> Option<Dish> {
        let bowls = self.filters.contains(&Filter::BowlsSalads);
        let protein = self.filters.contains(&Filter::HighProtein);
        let budget = self.filters.contains(&Filter::UnderBudget);
        let mut choices = chain.choices(self.hour);
        for (choice, item) in choices.iter_mut().zip(&chain.items) {
            if !terms.is_empty() {
                let text = simplify(&format!("{} {}", item.food.name, item.category));
                choice.main = terms.iter().all(|term| text.contains(term));
            }
            choice.main &= (!bowls || item.category == "Bowls & salads")
                && (!protein || 4.0 * choice.protein_g >= HIGH_PROTEIN * choice.kcal)
                && (!budget || choice.kcal <= self.kcal_left);
        }

        // Reuse the menu's meal sizes, including whole slices and sushi
        // rolls. With no meal-sized fit, keep its lightest single serve.
        let suggestions = suggest(&choices, self.kcal_left, self.kcal_target, choices.len());
        let pick = match &suggestions {
            Suggestions::Lightest(picks) => picks.first()?,
            Suggestions::Fits(picks) => {
                let rank = |pick: &openmacro_core::eat_out::Pick| {
                    let choice = choices[pick.index];
                    let kcal = choice.kcal * f64::from(pick.count);
                    let protein = choice.protein_g * f64::from(pick.count);
                    match self.sort {
                        Sort::Calories => kcal,
                        Sort::Protein => -protein,
                        Sort::Fit | Sort::Walk => -self.score(kcal, protein, 0.0),
                    }
                };
                picks.iter().min_by(|a, b| rank(a).total_cmp(&rank(b)))?
            }
        };
        let item = &chain.items[pick.index];
        let amount = Amount::Servings {
            index: 0,
            count: f64::from(pick.count),
        };
        Some(Dish {
            food: &item.food,
            amount,
            nutrients: item.food.nutrients_for(amount)?,
            category: &item.category,
        })
    }

    fn compare(&self, a: &Row, b: &Row) -> Ordering {
        let distance = a.near.metres.total_cmp(&b.near.metres);
        let (Some(x), Some(y)) = (&a.dish, &b.dish) else {
            return distance;
        };
        match self.sort {
            Sort::Walk => distance,
            Sort::Protein => y.protein().total_cmp(&x.protein()),
            Sort::Calories => x.kcal().total_cmp(&y.kcal()),
            Sort::Fit => {
                let (ax, by) = (x.kcal(), y.kcal());
                if ax > self.kcal_left || by > self.kcal_left {
                    // All over-budget options follow the fits, lightest first.
                    ax.total_cmp(&by)
                } else {
                    let walk = |row: &Row| f64::from(walk_minutes(row.near.metres));
                    self.score(by, y.protein(), walk(b)).total_cmp(&self.score(
                        ax,
                        x.protein(),
                        walk(a),
                    ))
                }
            }
        }
        .then(distance)
    }
}

/// One result per branch. A venue without a meal can still offer a full
/// menu, a scan or directions. Reserve room for those even in dense areas.
pub fn results(found: Vec<Nearby>, criteria: Criteria<'_>) -> Vec<Row> {
    const LIMIT: usize = 60;
    const RESERVED: usize = 10;
    let words = near_filter::words(criteria.query);
    let weekday = criteria.now.weekday().num_days_from_monday() as usize;
    let vegetarian = criteria.filters.contains(&Filter::Vegetarian);
    let needs_dish = criteria.filters.iter().any(|f| {
        matches!(
            f,
            Filter::UnderBudget | Filter::HighProtein | Filter::BowlsSalads
        )
    });
    let mut menus = HashMap::new();
    let mut meals = Vec::new();
    let mut places = Vec::new();
    for near in found {
        let place = &near.place;
        let chain = place.chain.as_deref().and_then(eat_out::chain);
        let status = near_filter::status(place, criteria.now);
        let open = status.is_some_and(Status::is_open);
        if !near_filter::passes(&near, chain.is_some(), open, criteria.filters) {
            continue;
        }
        // For “grilld hot bird”, only “hot bird” must match a single dish.
        let mut terms = Vec::new();
        if !words.is_empty() {
            let named = simplify(&format!(
                "{} {} {} {}",
                place.name,
                place.kind,
                place.suburb.as_deref().unwrap_or_default(),
                chain.map_or("", |c| c.name.as_str())
            ));
            terms.extend(
                words
                    .iter()
                    .map(String::as_str)
                    .filter(|w| !named.contains(w)),
            );
        }
        let dish_search = !terms.is_empty();
        // Vegetarian tags describe the venue, never an individual dish.
        let dish = chain.filter(|_| !vegetarian).and_then(|chain| {
            menus
                .entry((chain.id.as_str(), terms))
                .or_insert_with_key(|(_, terms)| criteria.choose(chain, terms))
                .clone()
        });
        if dish.is_none() && (dish_search || (chain.is_some() && needs_dish)) {
            continue;
        }
        let row = Row {
            near,
            hours: status.map(|s| s.text(weekday, criteria.clock_24h)),
            open,
            dish,
        };
        if row.dish.is_some() {
            meals.push(row);
        } else {
            places.push(row);
        }
    }

    meals.sort_by(|a, b| criteria.compare(a, b));
    places.sort_by(|a, b| a.near.metres.total_cmp(&b.near.metres));
    if criteria.sort == Sort::Fit && words.is_empty() {
        // Lead with one fitting meal per chain. Further branches still
        // precede the lightest options that exceed the remaining budget.
        let mut seen = HashSet::new();
        let (mut first, rest): (Vec<_>, Vec<_>) = meals.into_iter().partition(|row| {
            row.dish.as_ref().is_some_and(|dish| {
                dish.kcal() <= criteria.kcal_left && seen.insert(dish.food.brand.as_deref())
            })
        });
        first.extend(rest);
        meals = first;
    }
    meals.truncate(LIMIT - places.len().min(RESERVED));
    meals.extend(places.into_iter().take(LIMIT - meals.len()));
    meals
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use openmacro_core::places::Place;

    use super::*;

    fn criteria<'a>(query: &'a str, filters: &'a [Filter]) -> Criteria<'a> {
        Criteria {
            filters,
            query,
            sort: Sort::Fit,
            now: NaiveDate::from_ymd_opt(2026, 12, 1)
                .unwrap()
                .and_hms_opt(12, 30, 0)
                .unwrap(),
            clock_24h: false,
            kcal_left: 1_500.0,
            kcal_target: 2_000.0,
            protein_left: 93.0,
            hour: 12,
        }
    }

    fn near(name: &str, kind: &str, chain: Option<&str>, metres: f64) -> Nearby {
        Nearby {
            place: Place {
                id: metres as i64,
                name: name.into(),
                lat: -37.81,
                lon: 144.96,
                kind: kind.into(),
                chain: chain.map(Into::into),
                suburb: None,
                website: None,
                hours: None,
                vegetarian: false,
            },
            metres,
        }
    }

    fn grilld(metres: f64) -> Nearby {
        near(
            "Grill'd Melbourne Central",
            "Burgers",
            Some("grilld"),
            metres,
        )
    }

    #[test]
    fn walk_and_hours_use_the_displayed_estimate_and_known_status() {
        let mut cafe = near("Pause & Sip", "Café", None, 450.0);
        cafe.place.hours = Some("Mo-Fr 07:00-15:00".into());
        let mut closed = cafe.clone();
        closed.place.hours = Some("Mo-Fr 07:00-11:00".into());
        let found = vec![grilld(200.0), grilld(460.0), closed, cafe.clone()];
        let rows = results(found.clone(), criteria("", &[Filter::OpenNow]));
        assert_eq!(rows.len(), 1);
        assert!(rows[0].open);
        assert_eq!(rows[0].hours.as_deref(), Some("Open until 3 pm"));
        assert!(rows[0].dish.is_none());
        assert_eq!(results(found, criteria("", &[Filter::ShortWalk])).len(), 3);
        assert_eq!(
            results(vec![cafe.clone()], criteria("cafe SIP", &[])).len(),
            1
        );
        assert!(results(vec![cafe], criteria("hotbird", &[])).is_empty());
    }

    #[test]
    fn search_and_chips_apply_to_the_same_dish() {
        let search =
            |q: &str, filters: &[Filter]| results(vec![grilld(420.0)], criteria(q, filters));
        for q in ["hot bird", "grilld hotbird", "Grill’d central HOTBIRD"] {
            let rows = search(q, &[Filter::HighProtein]);
            assert_eq!(rows[0].dish.as_ref().unwrap().food.name, "HotBird");
        }
        assert!(search("grilld sushi", &[]).is_empty());
        assert!(search("hotbird", &[Filter::BowlsSalads]).is_empty());
        assert!(search("mushroom magic", &[Filter::HighProtein]).is_empty());
        let rows = search("grilld", &[Filter::BowlsSalads, Filter::HighProtein]);
        let dish = rows[0].dish.as_ref().unwrap();
        assert_eq!(dish.category, "Bowls & salads");
        assert!(4.0 * dish.protein() / dish.kcal() >= HIGH_PROTEIN);
    }

    #[test]
    fn drinks_stay_browsable_and_can_be_requested_explicitly() {
        let boost = near(
            "Boost Juice",
            "Juice & smoothies",
            Some("boost-juice"),
            310.0,
        );
        let rows = results(vec![boost.clone()], criteria("", &[Filter::Nutrition]));
        assert!(rows[0].dish.is_none());
        assert!(results(vec![boost.clone()], criteria("", &[Filter::HighProtein])).is_empty());
        let rows = results(vec![boost], criteria("boost mango magic", &[]));
        assert!(
            rows[0]
                .dish
                .as_ref()
                .unwrap()
                .food
                .name
                .starts_with("Mango Magic")
        );
    }

    #[test]
    fn venue_tags_do_not_claim_a_dish_is_vegetarian() {
        let mut place = grilld(400.0);
        place.place.vegetarian = true;
        let rows = results(vec![place.clone()], criteria("", &[Filter::Vegetarian]));
        assert!(rows[0].dish.is_none());
        assert!(results(vec![place], criteria("hotbird", &[Filter::Vegetarian])).is_empty());
    }

    #[test]
    fn sushi_preview_matches_the_logged_servings_even_when_searched() {
        let sushi = near("Sushi Hub", "Sushi", Some("sushi-hub"), 240.0);
        let rows = results(
            vec![sushi],
            criteria("california roll", &[Filter::UnderBudget]),
        );
        let dish = rows[0].dish.as_ref().unwrap();
        assert_eq!(dish.food.name, "California Roll");
        let logged = crate::foods::plate_item(dish.food, dish.amount).unwrap();
        assert_eq!(logged.amount, "3 rolls");
        assert_eq!(logged.nutrients, dish.nutrients);
        for label in [&logged.amount[..], "3 roll"] {
            assert_eq!(
                crate::keypad::amount_from_label(dish.food, label),
                Some(("3".to_owned(), crate::keypad::Unit::Serving(0)))
            );
        }
        assert_eq!(
            dish.amount,
            Amount::Servings {
                index: 0,
                count: 3.0
            }
        );
        assert_eq!(
            dish.nutrients,
            dish.food.nutrients_for(dish.amount).unwrap()
        );
        assert!((dish.protein() - 3.0 * 5.3).abs() < 0.001);
        assert!(dish.kcal() <= 800.0);
    }

    #[test]
    fn smaller_protein_gap_changes_the_pick_and_budget_filters_actual_serves() {
        let mut c = criteria("", &[]);
        let large = results(vec![grilld(420.0)], criteria("", &[]));
        c.protein_left = 42.0;
        let small = results(vec![grilld(420.0)], c);
        assert!(
            large[0].dish.as_ref().unwrap().protein() > small[0].dish.as_ref().unwrap().protein()
        );
        for (left, expected) in [(401.0, 0), (402.0, 1)] {
            let mut c = criteria("hotbird", &[Filter::UnderBudget]);
            c.kcal_left = left;
            assert_eq!(results(vec![grilld(420.0)], c).len(), expected);
        }
    }

    #[test]
    fn best_fit_varies_chains_and_explicit_sorts_order_the_selected_portions() {
        let sushi = near("Sushi Hub", "Sushi", Some("sushi-hub"), 240.0);
        let found = vec![grilld(190.0), sushi, grilld(180.0)];
        let rows = results(found.clone(), criteria("", &[]));
        assert_eq!(rows[0].near.metres, 180.0);
        assert_eq!(rows[1].near.metres, 240.0);
        assert_eq!(rows[2].near.metres, 190.0);
        for sort in Sort::ALL {
            let mut c = criteria("", &[]);
            c.sort = sort;
            c.kcal_left = 0.0;
            let rows = results(found.clone(), c);
            let key = |r: &Row| match sort {
                Sort::Fit | Sort::Calories => r.dish.as_ref().unwrap().kcal(),
                Sort::Protein => -r.dish.as_ref().unwrap().protein(),
                Sort::Walk => r.near.metres,
            };
            assert!(rows.windows(2).all(|pair| key(&pair[0]) <= key(&pair[1])));
        }
    }

    #[test]
    fn ranks_before_limiting_and_keeps_independent_venues() {
        let mut found: Vec<_> = (1..=80).map(|n| grilld(f64::from(n))).collect();
        found.push(near("Sushi Hub", "Sushi", Some("sushi-hub"), 810.0));
        found.push(near("Nosh", "Poke & bowls", None, 860.0));
        let rows = results(found, criteria("", &[]));
        assert_eq!(rows.len(), 60);
        assert_eq!(rows[1].near.place.name, "Sushi Hub");
        assert_eq!(rows.last().unwrap().near.place.name, "Nosh");
    }
}
