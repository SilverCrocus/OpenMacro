//! Places to eat near a point, for Eat out near me (docs/EAT_OUT_NEAR_ME.md).
//!
//! The places themselves live in `places.db` (`openmacro-foods`); this module
//! holds what they are and the distance maths, so the app's web preview can
//! search a built-in sample the same way.

/// A place to eat.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The place's number in this build of places.db. A new build numbers
    /// places afresh, so don't keep it.
    pub id: i64,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// What it serves, in our words: "Burgers", "Café", "Poke & bowls".
    pub kind: String,
    /// The id of the chain file whose menu this place serves, for a branch
    /// of a chain we have the nutrition of.
    pub chain: Option<String>,
    pub suburb: Option<String>,
    pub website: Option<String>,
    /// Opening hours in OpenStreetMap's syntax, when known (see [`crate::hours`]).
    pub hours: Option<String>,
    /// A vegetarian or vegan place, or one tagged as having vegetarian food.
    pub vegetarian: bool,
}

/// A place and how far away it is, in a straight line.
#[derive(Debug, Clone, PartialEq)]
pub struct Nearby {
    pub place: Place,
    pub metres: f64,
}

/// A suburb, for choosing where to look without the user's location. Its
/// centre is the average position of its places.
#[derive(Debug, Clone, PartialEq)]
pub struct Suburb {
    pub name: String,
    pub state: Option<String>,
    pub postcode: Option<String>,
    pub lat: f64,
    pub lon: f64,
}

impl Suburb {
    /// "Fitzroy VIC 3065".
    pub fn label(&self) -> String {
        [
            Some(self.name.as_str()),
            self.state.as_deref(),
            self.postcode.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
    }
}

/// `text` with the accents taken off Latin letters, so "cafe" finds
/// "Café" and "Pokéd" matches "Poked".
pub fn without_accents(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' => 'A',
            'ç' | 'č' => 'c',
            'Ç' | 'Č' => 'C',
            'è' | 'é' | 'ê' | 'ë' | 'ē' => 'e',
            'È' | 'É' | 'Ê' | 'Ë' | 'Ē' => 'E',
            'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
            'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' => 'I',
            'ñ' => 'n',
            'Ñ' => 'N',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' => 'O',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' => 'u',
            'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' => 'U',
            'ý' | 'ÿ' => 'y',
            'Ý' => 'Y',
            other => other,
        })
        .collect()
}

/// How far a search looks: out to the first radius that finds enough places.
pub const RADII_M: [f64; 3] = [2_000.0, 5_000.0, 10_000.0];

/// A search widens until it finds at least this many places.
pub const ENOUGH: usize = 10;

/// The Earth's mean radius.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// The great-circle distance between two points, in metres.
pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * a.sqrt().asin()
}

/// Rough walking time for a straight-line distance, at 5 km/h, in minutes
/// (at least 1).
pub fn walk_minutes(metres: f64) -> u32 {
    ((metres / 5_000.0 * 60.0).round() as u32).max(1)
}

/// "450 m", "1.2 km", "12 km".
pub fn distance_text(metres: f64) -> String {
    if metres < 950.0 {
        format!("{} m", ((metres / 10.0).round() * 10.0).max(10.0) as u32)
    } else if metres < 9_950.0 {
        format!("{:.1} km", metres / 1_000.0)
    } else {
        format!("{:.0} km", metres / 1_000.0)
    }
}

/// The places within `radius_m` of the point, nearest first.
pub fn within<'a>(
    places: impl IntoIterator<Item = &'a Place>,
    lat: f64,
    lon: f64,
    radius_m: f64,
) -> Vec<Nearby> {
    let mut found: Vec<Nearby> = places
        .into_iter()
        .map(|p| Nearby {
            metres: distance_m(lat, lon, p.lat, p.lon),
            place: p.clone(),
        })
        .filter(|n| n.metres <= radius_m)
        .collect();
    found.sort_by(|a, b| a.metres.total_cmp(&b.metres));
    found
}

/// Searches out to each of [`RADII_M`] in turn and stops at the first that
/// finds [`ENOUGH`] places, or the last. Returns how far it looked.
pub fn widening(mut search: impl FnMut(f64) -> Vec<Nearby>) -> (f64, Vec<Nearby>) {
    let mut last = (0.0, Vec::new());
    for radius in RADII_M {
        let found = search(radius);
        if found.len() >= ENOUGH {
            return (radius, found);
        }
        last = (radius, found);
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str, lat: f64) -> Place {
        Place {
            id: 0,
            name: name.into(),
            lat,
            lon: 144.96,
            kind: "Café".into(),
            chain: None,
            suburb: None,
            website: None,
            hours: None,
            vegetarian: false,
        }
    }

    #[test]
    fn distance_matches_a_known_pair() {
        // Melbourne GPO to Sydney GPO is about 713 km.
        let d = distance_m(-37.8136, 144.9631, -33.8688, 151.2093);
        assert!((d - 713_000.0).abs() < 5_000.0, "{d}");
    }

    #[test]
    fn accents_come_off() {
        assert_eq!(without_accents("Café Pokéd Ñandú"), "Cafe Poked Nandu");
        assert_eq!(without_accents("Phở 24"), "Phở 24", "other letters stay");
    }

    #[test]
    fn distances_read_naturally() {
        assert_eq!(distance_text(447.0), "450 m");
        assert_eq!(distance_text(3.0), "10 m");
        assert_eq!(distance_text(1_234.0), "1.2 km");
        assert_eq!(distance_text(12_400.0), "12 km");
        assert_eq!(walk_minutes(450.0), 5);
        assert_eq!(walk_minutes(20.0), 1);
    }

    #[test]
    fn widening_stops_at_enough() {
        let places: Vec<Place> = (0..12)
            .map(|i| place(&format!("P{i}"), -37.80 + 0.03 * f64::from(i) / 12.0))
            .collect();
        // All 12 lie within about 3.4 km north of the origin.
        let (radius, found) = widening(|r| within(&places, -37.80, 144.96, r));
        assert_eq!(radius, 5_000.0);
        assert_eq!(found.len(), 12);
        assert_eq!(found[0].place.name, "P0");
        // Few places: it looks the whole way out.
        let (radius, found) = widening(|r| within(&places[..2], -37.80, 144.96, r));
        assert_eq!((radius, found.len()), (10_000.0, 2));
    }
}
