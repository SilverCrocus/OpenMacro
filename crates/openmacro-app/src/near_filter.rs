//! Eat out near me's filter chips and search, as plain rules the list and
//! the map both use (see docs/EAT_OUT_NEAR_ME.md).

use chrono::{Datelike, NaiveDateTime, Timelike};
use openmacro_core::hours::{Hours, Status};
use openmacro_core::places::{Place, without_accents};

/// A filter chip above the map. Chips combine: a place must pass them all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// A chain whose menu OpenMacro has.
    Nutrition,
    /// The best pick gets at least [`HIGH_PROTEIN`] of its energy from
    /// protein.
    HighProtein,
    /// Opening hours are known and say it's open now.
    OpenNow,
    /// Salad, poke and health-food places, and chains with bowls and salads.
    BowlsSalads,
    /// Vegetarian and vegan places, and ones tagged as having vegetarian food.
    Vegetarian,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Filter::Nutrition,
        Filter::HighProtein,
        Filter::OpenNow,
        Filter::BowlsSalads,
        Filter::Vegetarian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Filter::Nutrition => "Has nutrition",
            Filter::HighProtein => "High protein",
            Filter::OpenNow => "Open now",
            Filter::BowlsSalads => "Bowls & salads",
            Filter::Vegetarian => "Vegetarian",
        }
    }
}

/// *Open now* is offered only where at least this share of the places
/// nearby have known hours. OpenStreetMap has hours for 6–12% of places in
/// each capital (December 2026), so the chip waits until it's useful there.
pub const OPEN_NOW_COVERAGE: f64 = 0.25;

/// Whether *Open now* is worth offering, when `known` of `total` places
/// nearby have hours.
pub fn open_now_useful(known: usize, total: usize) -> bool {
    total > 0 && known as f64 >= total as f64 * OPEN_NOW_COVERAGE
}

/// Share of the best pick's energy from protein for *High protein*.
pub const HIGH_PROTEIN: f64 = 0.25;

/// Kinds of place that count as bowls and salads. Juice bars don't, though
/// they're near by in Overture's categories.
const BOWL_KINDS: [&str; 4] = ["Salads", "Poke & bowls", "Healthy", "Açaí bowls"];

/// What the filters need to know about a place.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts {
    /// A chain branch whose menu OpenMacro has.
    pub nutrition: bool,
    /// The share of its best pick's energy from protein, if it has a menu.
    pub protein_share: Option<f64>,
    /// Its chain's menu has a bowls and salads section.
    pub chain_bowls: bool,
    /// Whether it's open now, if its hours are known.
    pub open: Option<bool>,
}

/// Whether `place` passes every filter in `on`.
pub fn passes(place: &Place, facts: &Facts, on: &[Filter]) -> bool {
    on.iter().all(|f| match f {
        Filter::Nutrition => facts.nutrition,
        Filter::HighProtein => facts.protein_share.is_some_and(|s| s >= HIGH_PROTEIN),
        Filter::OpenNow => facts.open == Some(true),
        Filter::BowlsSalads => BOWL_KINDS.contains(&place.kind.as_str()) || facts.chain_bowls,
        Filter::Vegetarian => place.vegetarian,
    })
}

/// A place's status at `now`, if its hours are known and readable.
pub fn status(place: &Place, now: NaiveDateTime) -> Option<Status> {
    let hours = Hours::parse(place.hours.as_deref()?)?;
    Some(hours.status(
        now.weekday().num_days_from_monday() as usize,
        (now.hour() * 60 + now.minute()) as u16,
    ))
}

/// The words of a search, lower case, with apostrophes and accents
/// dropped, so "grilld" finds "Grill'd" and "cafe" finds "Café".
pub fn words(query: &str) -> Vec<String> {
    query.split_whitespace().map(simplify).collect()
}

fn simplify(text: &str) -> String {
    without_accents(&text.to_lowercase()).replace(['\'', '’', '‘', '`', '´'], "")
}

/// Whether every word is in the text.
pub fn found_in(words: &[String], text: &str) -> bool {
    let text = simplify(text);
    words.iter().all(|w| text.contains(w.as_str()))
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn place(kind: &str, hours: Option<&str>, vegetarian: bool) -> Place {
        Place {
            id: 1,
            name: "Somewhere".into(),
            lat: -37.81,
            lon: 144.96,
            kind: kind.into(),
            chain: None,
            suburb: None,
            website: None,
            hours: hours.map(Into::into),
            vegetarian,
        }
    }

    #[test]
    fn chips_combine() {
        let poke = place("Poke & bowls", None, false);
        let grilld = place("Burgers", None, false);
        let menu = Facts {
            nutrition: true,
            protein_share: Some(0.42),
            chain_bowls: true,
            open: Some(true),
        };
        assert!(passes(&poke, &Facts::default(), &[]));
        assert!(passes(&poke, &Facts::default(), &[Filter::BowlsSalads]));
        let acai = place("Açaí bowls", None, false);
        assert!(passes(&acai, &Facts::default(), &[Filter::BowlsSalads]));
        let juice = place("Juice & smoothies", None, false);
        assert!(!passes(&juice, &Facts::default(), &[Filter::BowlsSalads]));
        assert!(!passes(&poke, &Facts::default(), &[Filter::Nutrition]));
        assert!(!passes(&poke, &Facts::default(), &[Filter::HighProtein]));
        assert!(
            !passes(&poke, &Facts::default(), &[Filter::OpenNow]),
            "hours unknown"
        );
        assert!(passes(
            &grilld,
            &menu,
            &[
                Filter::Nutrition,
                Filter::HighProtein,
                Filter::OpenNow,
                Filter::BowlsSalads
            ]
        ));
        let light = Facts {
            protein_share: Some(0.2),
            ..menu.clone()
        };
        assert!(!passes(&grilld, &light, &[Filter::HighProtein]));
        assert!(!passes(&grilld, &menu, &[Filter::Vegetarian]));
        assert!(passes(
            &place("Café", None, true),
            &Facts::default(),
            &[Filter::Vegetarian]
        ));
    }

    #[test]
    fn open_now_uses_the_hours() {
        let cafe = place("Café", Some("Mo-Fr 07:00-15:00"), false);
        // 1 December 2026 is a Tuesday.
        let tuesday = |h, m| {
            NaiveDate::from_ymd_opt(2026, 12, 1)
                .unwrap()
                .and_hms_opt(h, m, 0)
                .unwrap()
        };
        assert_eq!(
            status(&cafe, tuesday(9, 0)),
            Some(Status::OpenUntil(15 * 60))
        );
        assert!(!status(&cafe, tuesday(16, 0)).unwrap().is_open());
        assert_eq!(status(&place("Café", None, false), tuesday(9, 0)), None);
        assert_eq!(
            status(&place("Café", Some("sunrise-sunset"), false), tuesday(9, 0)),
            None
        );
    }

    #[test]
    fn open_now_waits_for_enough_hours() {
        assert!(!open_now_useful(0, 0));
        assert!(!open_now_useful(9, 100));
        assert!(open_now_useful(25, 100));
        assert!(open_now_useful(3, 3));
    }

    #[test]
    fn search_words() {
        let w = words("  Grilld   hot ");
        assert_eq!(w, ["grilld", "hot"]);
        assert!(found_in(&w, "Grill'd · HotBird"));
        assert!(!found_in(&w, "Grill'd · Protein Pro"));
        assert!(found_in(&words("mcdonalds"), "McDonald’s"));
        assert!(found_in(&[], "anything"));
        assert!(found_in(&words("cafe"), "Café"));
        assert!(found_in(&words("CAFÉ"), "Cafe Vue"));
    }
}
