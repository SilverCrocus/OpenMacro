//! Eat out near me's filter chips and search, as plain rules the list and
//! the map both use (see docs/EAT_OUT_NEAR_ME.md).

use chrono::{Datelike, NaiveDateTime, Timelike};
use openmacro_core::hours::{Hours, Status};
use openmacro_core::places::{Nearby, Place, walk_minutes, without_accents};

/// Chips combine. Each result must pass all the selected filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// A chain whose menu OpenMacro has.
    Nutrition,
    /// The suggested portion fits the remaining calories.
    UnderBudget,
    /// A walk of at most five minutes.
    ShortWalk,
    /// The selected dish gets at least [`HIGH_PROTEIN`] of its energy from protein.
    HighProtein,
    /// Opening hours are known and say it's open now.
    OpenNow,
    /// Salad, poke and health-food places, and chains with bowls and salads.
    BowlsSalads,
    /// Vegetarian and vegan places, and ones tagged as having vegetarian food.
    Vegetarian,
}

impl Filter {
    pub const ALL: [Filter; 7] = [
        Filter::HighProtein,
        Filter::ShortWalk,
        Filter::UnderBudget,
        Filter::BowlsSalads,
        Filter::OpenNow,
        Filter::Nutrition,
        Filter::Vegetarian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Filter::Nutrition => "Has nutrition",
            Filter::UnderBudget => "Under budget",
            Filter::ShortWalk => "Walk ≤ 5 min",
            Filter::HighProtein => "High protein",
            Filter::OpenNow => "Open now",
            Filter::BowlsSalads => "Bowls & salads",
            Filter::Vegetarian => "Vegetarian options",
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

/// Venue checks run before searching a menu. For a chain with nutrition,
/// the matching dish must also pass the meal filters in `nearby_meals`.
pub fn passes(near: &Nearby, menu: bool, open: bool, on: &[Filter]) -> bool {
    on.iter().all(|f| match f {
        Filter::Nutrition | Filter::HighProtein | Filter::UnderBudget => menu,
        Filter::ShortWalk => walk_minutes(near.metres) <= 5,
        Filter::OpenNow => open,
        Filter::BowlsSalads => menu || BOWL_KINDS.contains(&near.place.kind.as_str()),
        Filter::Vegetarian => near.place.vegetarian,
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

pub fn simplify(text: &str) -> String {
    without_accents(&text.to_lowercase()).replace(['\'', '’', '‘', '`', '´'], "")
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
        let venue = |kind, vegetarian| Nearby {
            place: place(kind, None, vegetarian),
            metres: 420.0,
        };
        let poke = venue("Poke & bowls", false);
        let acai = venue("Açaí bowls", false);
        let juice = venue("Juice & smoothies", false);
        assert!(passes(&poke, false, false, &[]));
        assert!(passes(&poke, false, false, &[Filter::BowlsSalads]));
        assert!(passes(&acai, false, false, &[Filter::BowlsSalads]));
        assert!(!passes(&juice, false, false, &[Filter::BowlsSalads]));
        assert!(!passes(&poke, false, false, &[Filter::Nutrition]));
        assert!(!passes(&poke, false, false, &[Filter::HighProtein]));
        assert!(!passes(&poke, false, false, &[Filter::OpenNow]));
        let filters = [Filter::Vegetarian, Filter::ShortWalk, Filter::OpenNow];
        assert!(passes(&venue("Café", true), false, true, &filters));
        assert!(!passes(&venue("Café", false), false, true, &filters));
        assert!(!passes(&venue("Café", true), false, false, &filters));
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
        assert_eq!(simplify("Grill'd · HotBird"), "grilld · hotbird");
        assert_eq!(simplify("McDonald’s"), "mcdonalds");
        assert_eq!(simplify("CAFÉ"), "cafe");
    }
}
