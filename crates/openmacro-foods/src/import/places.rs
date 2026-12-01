//! Reads the Overture places CSV that `scripts/places/extract-overture.py`
//! writes, and turns it into places for `places.db`.
//!
//! - **Kinds:** each place gets one of our own kinds ("Burgers", "Café",
//!   "Poke & bowls") from its Overture category.
//! - **Chains:** a place is a branch of one of our chains when its own name
//!   has the chain's name in it. Overture's brand field is mostly left
//!   alone: it's missing from most Australian branches, and sometimes names
//!   another business. A branch shows as its chain's kind. Two exceptions:
//!   see [`NOT_BRANCHES`] and [`BRANDED`].
//! - **Suburbs and states:** states become "NSW", "VIC" and so on, and
//!   postcodes four digits.
//! - **Left out:** places marked closed, places below [`MIN_CONFIDENCE`],
//!   bars, wineries and other drinks-only venues (pubs stay, as most serve
//!   meals), and shops that only sell sweets.
//! - **Duplicates:** Overture merges several sources, so one shop can appear
//!   twice. Branches of the same chain within [`SAME_BRANCH_M`] of each
//!   other, and places with the same name within [`SAME_PLACE_M`], count as
//!   one, and the most confident is kept.

use std::collections::HashMap;
use std::path::Path;

use super::Result;
use crate::places::{Place, PlaceRecord, distance_m};

/// Overture's confidence that a place exists, from 0 to 1. Below this,
/// places are often closed or misplaced.
pub const MIN_CONFIDENCE: f64 = 0.5;

/// Two places with the same name closer than this are one place.
pub const SAME_PLACE_M: f64 = 75.0;

/// Two branches of the same chain closer than this are one branch. Sources
/// pin a chain's shop further apart than most shops, and a chain rarely has
/// two branches this close.
pub const SAME_BRANCH_M: f64 = 150.0;

/// Our chains, by the id of their file in `crates/openmacro-app/data/chains`:
/// the names a branch goes by (as [`normalise`]d, found as whole words in
/// the place's name) and the kind its branches show as.
pub const CHAINS: &[(&str, &[&str], &str)] = &[
    ("bettys-burgers", &["bettys burgers"], "Burgers"),
    ("boost-juice", &["boost juice"], "Juice & smoothies"),
    ("dominos", &["dominos"], "Pizza"),
    ("grilld", &["grilld"], "Burgers"),
    ("guzman-y-gomez", &["guzman y gomez", "gyg"], "Mexican"),
    ("hungry-jacks", &["hungry jacks"], "Burgers"),
    ("kfc", &["kfc", "kentucky fried chicken"], "Chicken"),
    ("mcdonalds", &["mcdonalds", "maccas"], "Burgers"),
    ("nandos", &["nandos"], "Chicken"),
    ("oporto", &["oporto"], "Chicken"),
    ("pizza-hut", &["pizza hut"], "Pizza"),
    ("red-rooster", &["red rooster"], "Chicken"),
    // "Rolld" as a whole word, so rolled ice cream doesn't match.
    ("rolld", &["rolld"], "Vietnamese"),
    ("schnitz", &["schnitz"], "Schnitzel"),
    ("soul-origin", &["soul origin"], "Café"),
    ("subway", &["subway"], "Sandwiches"),
    ("sushi-hub", &["sushi hub"], "Sushi"),
    // THISBOWL was called Fishbowl, and many listings still are.
    ("thisbowl", &["thisbowl", "fishbowl"], "Salads"),
    ("zambrero", &["zambrero"], "Mexican"),
];

/// Overture categories that get a kind other than their name in title case.
const KINDS: &[(&str, &str)] = &[
    ("cafe", "Café"),
    ("coffee_shop", "Café"),
    ("tea_room", "Café"),
    ("hong_kong_style_cafe", "Café"),
    ("breakfast_and_brunch_restaurant", "Café"),
    ("pancake_house", "Café"),
    ("cafeteria", "Café"),
    ("bakery", "Bakery"),
    ("pie_shop", "Bakery"),
    ("bagel_shop", "Bakery"),
    ("donut_shop", "Bakery"),
    ("cupcake_shop", "Bakery"),
    ("pizza_restaurant", "Pizza"),
    ("burger_restaurant", "Burgers"),
    ("diner", "Burgers"),
    ("american_restaurant", "Burgers"),
    ("hot_dog_restaurant", "Burgers"),
    ("chicken_restaurant", "Chicken"),
    ("fast_food_restaurant", "Fast food"),
    ("cantonese_restaurant", "Chinese"),
    ("dim_sum_restaurant", "Chinese"),
    ("dumpling_restaurant", "Chinese"),
    ("taiwanese_restaurant", "Taiwanese"),
    ("south_indian_restaurant", "Indian"),
    ("ramen_restaurant", "Japanese"),
    ("doner_kebab_restaurant", "Kebabs"),
    ("fish_and_chips_restaurant", "Fish & chips"),
    ("sandwich_shop", "Sandwiches"),
    ("delicatessen", "Sandwiches"),
    ("smoothie_juice_bar", "Juice & smoothies"),
    ("acai_bowls", "Açaí bowls"),
    ("bubble_tea_shop", "Bubble tea"),
    ("non_alcoholic_beverage_venue", "Drinks"),
    ("dessert_shop", "Desserts"),
    ("ice_cream_shop", "Desserts"),
    ("gelato_shop", "Desserts"),
    ("frozen_yogurt_shop", "Desserts"),
    ("salad_bar", "Salads"),
    ("poke_restaurant", "Poke & bowls"),
    ("health_food_restaurant", "Healthy"),
    ("live_and_raw_food_restaurant", "Healthy"),
    ("texmex_restaurant", "Mexican"),
    ("taco_restaurant", "Mexican"),
    ("steakhouse", "Steak & BBQ"),
    ("barbecue_restaurant", "Steak & BBQ"),
    ("bar_and_grill_restaurant", "Pub"),
    ("gastropub", "Pub"),
    ("pub", "Pub"),
    ("irish_pub", "Pub"),
    ("beer_garden", "Pub"),
    ("asian_fusion_restaurant", "Asian"),
    ("pan_asian_restaurant", "Asian"),
    ("food_truck_stand", "Food truck"),
    ("food_court", "Food court"),
    ("buffet_restaurant", "Buffet"),
    ("tapas_bar", "Tapas"),
    ("comfort_food_restaurant", "Comfort food"),
    ("gluten_free_restaurant", "Gluten-free"),
    ("cajun_and_creole_restaurant", "Cajun"),
    ("animal_cafe", "Café"),
    ("shaved_ice_shop", "Desserts"),
    ("macaron_shop", "Desserts"),
    ("waffle_restaurant", "Desserts"),
    ("chicken_wings_restaurant", "Chicken"),
    ("meat_restaurant", "Steak & BBQ"),
    ("international_fusion_restaurant", "Fusion"),
    ("molecular_gastronomy_restaurant", "Restaurant"),
    ("theme_restaurant", "Restaurant"),
    ("brasserie", "Bistro"),
    ("poutinerie_restaurant", "Fast food"),
    ("empanada_restaurant", "Latin American"),
    ("indo_chinese_restaurant", "Indo-Chinese"),
    ("soul_food_restaurant", "Soul food"),
    ("north_indian_restaurant", "Indian"),
    ("restaurant", "Restaurant"),
    ("casual_eatery", "Takeaway"),
    ("food_and_drink", "Takeaway"),
];

/// Drinks-only venues and sweet shops: not places to eat a meal.
const LEFT_OUT: &[&str] = &[
    "candy_store",
    "chocolatier",
    "internet_cafe",
    "coffee_roastery",
];

/// A place's kind from its Overture category, or `None` when it isn't a
/// place to eat.
pub fn kind(category: &str, hierarchy: &str) -> Option<String> {
    if let Some((_, kind)) = KINDS.iter().find(|(c, _)| *c == category) {
        return Some((*kind).to_string());
    }
    if LEFT_OUT.contains(&category) || hierarchy.contains("alcoholic_beverage_venue") {
        return None;
    }
    // "malaysian_restaurant" → "Malaysian".
    let cuisine = category.strip_suffix("_restaurant").unwrap_or(category);
    let words: Vec<String> = cuisine
        .split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default()
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Lower case, accents and apostrophes dropped, everything else not a letter or digit
/// turned into single spaces: "Domino's Pizza - Fitzroy" → "dominos pizza fitzroy".
pub fn normalise(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut space = false;
    for c in openmacro_core::places::without_accents(name).chars() {
        if matches!(c, '\'' | '’' | '‘' | '`' | '´') {
            continue;
        }
        if c.is_alphanumeric() {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.extend(c.to_lowercase());
        } else {
            space = true;
        }
    }
    out
}

/// Kinds of place that a name match doesn't make a branch: other
/// businesses called "Fishbowl" (THISBOWL's old name) are fish and chip
/// shops and restaurants.
pub const NOT_BRANCHES: &[(&str, &[&str])] =
    &[("thisbowl", &["Fish & chips", "Seafood", "Mediterranean"])];

/// Chains with branches named only by where they are ("Oran Park",
/// "Brisbane Airport"), matched by Overture's brand and the chain's website
/// together: either alone also turns up on other businesses.
pub const BRANDED: &[(&str, &str, &str)] = &[("soul-origin", "Soul Origin", "soulorigin.com.au")];

/// The chain a place is a branch of, given its name, its kind from its
/// Overture category, and Overture's brand and website for it.
pub fn branch(
    name: &str,
    kind: &str,
    brand: &str,
    website: &str,
) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    if let Some(found) = chain(name) {
        let other = NOT_BRANCHES
            .iter()
            .any(|(id, kinds)| *id == found.0 && kinds.contains(&kind));
        return (!other).then_some(found);
    }
    let website = website.to_lowercase();
    let (id, _, _) = BRANDED
        .iter()
        .find(|(_, b, site)| brand.trim().eq_ignore_ascii_case(b) && website.contains(site))?;
    CHAINS.iter().find(|c| c.0 == *id)
}

/// The chain a place is a branch of, if any. Only the place's own name
/// counts: Overture sometimes gives a place another business's brand.
pub fn chain(name: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static str)> {
    let name = format!(" {} ", normalise(name));
    CHAINS
        .iter()
        .find(|(_, aliases, _)| aliases.iter().any(|a| name.contains(&format!(" {a} "))))
}

/// "AU-NSW", "NSW" or "New South Wales" → "NSW".
pub fn state(region: &str) -> Option<String> {
    let r = region.trim().trim_start_matches("AU-").to_uppercase();
    let code = match r.as_str() {
        "NEW SOUTH WALES" => "NSW",
        "VICTORIA" => "VIC",
        "QUEENSLAND" => "QLD",
        "WESTERN AUSTRALIA" => "WA",
        "SOUTH AUSTRALIA" => "SA",
        "TASMANIA" => "TAS",
        "AUSTRALIAN CAPITAL TERRITORY" => "ACT",
        "NORTHERN TERRITORY" => "NT",
        other => other,
    };
    matches!(
        code,
        "NSW" | "VIC" | "QLD" | "WA" | "SA" | "TAS" | "ACT" | "NT"
    )
    .then(|| code.to_string())
}

/// A four-digit postcode, from "3000" or "03000"; anything else is dropped.
pub fn postcode(text: &str) -> Option<String> {
    let digits = text.trim().trim_start_matches('0');
    let padded = format!("{digits:0>4}");
    (padded.len() == 4 && padded.chars().all(|c| c.is_ascii_digit()) && padded != "0000")
        .then_some(padded)
}

/// A row read from the CSV, before duplicates are dropped.
struct Row {
    record: PlaceRecord,
    confidence: f64,
    key: String,
}

/// Reads the Overture CSV and returns the places to keep, with how many
/// rows were read.
pub fn read(csv_path: &Path) -> Result<(Vec<PlaceRecord>, usize)> {
    let mut reader = csv::Reader::from_path(csv_path)?;
    let headers = reader.headers()?.clone();
    let col = |name: &str| -> Result<usize> {
        headers
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("no {name} column in {}", csv_path.display()).into())
    };
    let [
        name_col,
        lat_col,
        lon_col,
        category_col,
        hierarchy_col,
        confidence_col,
        status_col,
        website_col,
        locality_col,
        postcode_col,
        region_col,
    ] = [
        "name",
        "lat",
        "lon",
        "category",
        "hierarchy",
        "confidence",
        "operating_status",
        "website",
        "locality",
        "postcode",
        "region",
    ]
    .map(col);
    let (name_col, lat_col, lon_col) = (name_col?, lat_col?, lon_col?);
    let (category_col, hierarchy_col) = (category_col?, hierarchy_col?);
    let (confidence_col, status_col, website_col) = (confidence_col?, status_col?, website_col?);
    let (locality_col, postcode_col, region_col) = (locality_col?, postcode_col?, region_col?);
    // Optional, so older extracts still read.
    let brand_col = col("brand_name").ok();

    let mut rows = Vec::new();
    let mut read = 0;
    for result in reader.records() {
        let r = result?;
        read += 1;
        let text = |i: usize| r.get(i).map(str::trim).unwrap_or_default();
        let optional = |i: usize| Some(text(i).to_string()).filter(|s| !s.is_empty());
        let conf: f64 = text(confidence_col).parse().unwrap_or(0.0);
        let open = matches!(text(status_col), "" | "open");
        let (Ok(lat), Ok(lon)) = (text(lat_col).parse::<f64>(), text(lon_col).parse::<f64>())
        else {
            continue;
        };
        if !open || conf < MIN_CONFIDENCE || text(name_col).is_empty() {
            continue;
        }
        let Some(kind) = kind(text(category_col), text(hierarchy_col)) else {
            continue;
        };
        let branch = branch(
            text(name_col),
            &kind,
            brand_col.map(text).unwrap_or_default(),
            text(website_col),
        );
        let chain = branch.map(|(id, _, _)| *id);
        let kind = branch.map_or(kind, |(_, _, kind)| (*kind).to_string());
        let key = chain.map_or_else(|| normalise(text(name_col)), |c| format!("chain:{c}"));
        rows.push(Row {
            record: PlaceRecord {
                place: Place {
                    id: 0,
                    // "Hungry Jack`s" → "Hungry Jack's".
                    name: text(name_col).replace(['`', '´', '’'], "'"),
                    lat,
                    lon,
                    kind,
                    chain: chain.map(str::to_string),
                    suburb: optional(locality_col),
                    website: optional(website_col),
                    hours: None,
                    vegetarian: false,
                },
                state: state(text(region_col)),
                postcode: postcode(text(postcode_col)),
            },
            confidence: conf,
            key,
        });
    }
    Ok((dedupe(rows), read))
}

/// Drops all but the most confident of each group of same-key places within
/// [`SAME_BRANCH_M`] (chains) or [`SAME_PLACE_M`] (others) of each other.
fn dedupe(mut rows: Vec<Row>) -> Vec<PlaceRecord> {
    rows.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    let mut kept: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let p = &row.record.place;
        let near = if p.chain.is_some() {
            SAME_BRANCH_M
        } else {
            SAME_PLACE_M
        };
        let seen = kept.entry(row.key).or_default();
        if seen
            .iter()
            .any(|&(lat, lon)| distance_m(lat, lon, p.lat, p.lon) < near)
        {
            continue;
        }
        seen.push((p.lat, p.lon));
        out.push(row.record);
    }
    out
}

/// Two places with matching names closer than this are the same place in
/// Overture and OpenStreetMap.
pub const OSM_MATCH_M: f64 = 150.0;

/// A place's opening hours and diet tags from OpenStreetMap, as
/// `scripts/places/extract-osm.py` writes them.
#[derive(Debug, Clone, PartialEq)]
pub struct OsmPlace {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub hours: Option<String>,
    pub vegetarian: bool,
}

/// Reads the OpenStreetMap CSV. Hours this app can't read are dropped, so
/// they show as unknown rather than wrong.
pub fn read_osm(csv_path: &Path) -> Result<Vec<OsmPlace>> {
    let mut reader = csv::Reader::from_path(csv_path)?;
    let headers = reader.headers()?.clone();
    let col = |name: &str| -> Result<usize> {
        headers
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("no {name} column in {}", csv_path.display()).into())
    };
    let (name, lat, lon) = (col("name")?, col("lat")?, col("lon")?);
    let (hours, vegetarian, vegan) = (
        col("opening_hours")?,
        col("diet_vegetarian")?,
        col("diet_vegan")?,
    );
    let mut out = Vec::new();
    for result in reader.records() {
        let r = result?;
        let text = |i: usize| r.get(i).map(str::trim).unwrap_or_default();
        let (Ok(lat), Ok(lon)) = (text(lat).parse(), text(lon).parse()) else {
            continue;
        };
        let hours = Some(text(hours).to_string())
            .filter(|h| openmacro_core::hours::Hours::parse(h).is_some());
        let diet = |i: usize| matches!(text(i), "yes" | "only");
        out.push(OsmPlace {
            name: text(name).to_string(),
            lat,
            lon,
            hours,
            vegetarian: diet(vegetarian) || diet(vegan),
        });
    }
    Ok(out)
}

/// Whether two names are the same place's: equal once normalised, or one is
/// the other with more words after it ("Grill'd Melbourne Central" and
/// "Grill'd").
fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (normalise(a), normalise(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let (short, long) = if a.len() <= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    long == short || long.starts_with(&format!("{short} "))
}

/// Gives each place the hours and diet tags of the nearest OpenStreetMap
/// place with a matching name within [`OSM_MATCH_M`]. Vegetarian and vegan
/// kinds count as vegetarian too. Returns how many places got hours.
pub fn join_osm(records: &mut [PlaceRecord], osm: &[OsmPlace]) -> usize {
    // A grid of about 550 m cells, so each place only looks at its own
    // cell and the ones around it.
    let cell = |lat: f64, lon: f64| ((lat * 200.0).floor() as i64, (lon * 200.0).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, o) in osm.iter().enumerate() {
        grid.entry(cell(o.lat, o.lon)).or_default().push(i);
    }
    let mut with_hours = 0;
    for record in records.iter_mut() {
        let p = &mut record.place;
        if matches!(p.kind.as_str(), "Vegetarian" | "Vegan") {
            p.vegetarian = true;
        }
        let (cy, cx) = cell(p.lat, p.lon);
        let nearest = (cy - 1..=cy + 1)
            .flat_map(|y| (cx - 1..=cx + 1).map(move |x| (y, x)))
            .filter_map(|c| grid.get(&c))
            .flatten()
            .map(|&i| (&osm[i], distance_m(p.lat, p.lon, osm[i].lat, osm[i].lon)))
            .filter(|(o, d)| *d <= OSM_MATCH_M && same_name(&p.name, &o.name))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((o, _)) = nearest {
            p.vegetarian |= o.vegetarian;
            if o.hours.is_some() {
                p.hours = o.hours.clone();
                with_hours += 1;
            }
        }
    }
    with_hours
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_from_categories() {
        assert_eq!(
            kind(
                "coffee_shop",
                "food_and_drink>non_alcoholic_beverage_venue>coffee_shop"
            )
            .as_deref(),
            Some("Café")
        );
        assert_eq!(
            kind(
                "malaysian_restaurant",
                "food_and_drink>restaurant>malaysian_restaurant"
            )
            .as_deref(),
            Some("Malaysian")
        );
        assert_eq!(
            kind("sri_lankan_restaurant", "").as_deref(),
            Some("Sri Lankan")
        );
        assert_eq!(
            kind("pub", "food_and_drink>alcoholic_beverage_venue>pub").as_deref(),
            Some("Pub")
        );
        assert_eq!(
            kind("winery", "food_and_drink>alcoholic_beverage_venue>winery"),
            None
        );
        assert_eq!(
            kind("chocolatier", "food_and_drink>casual_eatery>chocolatier"),
            None
        );
    }

    #[test]
    fn names_normalise() {
        assert_eq!(
            normalise("Domino's Pizza - Fitzroy"),
            "dominos pizza fitzroy"
        );
        assert_eq!(normalise("  McDonald’s  "), "mcdonalds");
        assert_eq!(normalise("Grill'd"), "grilld");
        assert_eq!(normalise("Café Vue"), normalise("Cafe Vue"));
    }

    #[test]
    fn chains_match_on_the_place_name() {
        let id = |name: &str| chain(name).map(|(id, _, _)| *id);
        assert_eq!(id("McDonald's"), Some("mcdonalds"));
        assert_eq!(id("Domino's Pizza Lonsdale St."), Some("dominos"));
        assert_eq!(id("Guzman y Gomez - Newtown"), Some("guzman-y-gomez"));
        assert_eq!(id("GYG Bondi"), Some("guzman-y-gomez"));
        assert_eq!(id("Oporto Café"), Some("oporto"));
        assert_eq!(id("Hungry Jack`s"), Some("hungry-jacks"));
        assert_eq!(id("Melbourne Central Grill'd"), Some("grilld"));
        assert_eq!(id("Roll'd Vietnamese Food"), Some("rolld"));
        assert_eq!(id("Betty's Burgers"), Some("bettys-burgers"));
        assert_eq!(id("FISHBOWL - The Darling Exchange"), Some("thisbowl"));
        assert_eq!(id("Soul Origin Westfield Woden"), Some("soul-origin"));
        assert_eq!(id("Sushi Hub Woy Woy"), Some("sushi-hub"));
        assert_eq!(id("Boost Juice Bar Innaloo"), Some("boost-juice"));
        // Other businesses called Fishbowl aren't THISBOWL's; Soul Origin
        // branches named by place are found by brand and website together.
        let of = |name: &str, kind: &str, brand: &str, site: &str| {
            branch(name, kind, brand, site).map(|(id, _, _)| *id)
        };
        assert_eq!(of("Fishbowl", "Salads", "", ""), Some("thisbowl"));
        assert_eq!(of("Fishbowl Takeaway", "Fish & chips", "", ""), None);
        assert_eq!(of("Grill'd", "Fish & chips", "", ""), Some("grilld"));
        assert_eq!(
            of(
                "Oran Park",
                "Fast food",
                "Soul Origin",
                "https://www.soulorigin.com.au/"
            ),
            Some("soul-origin")
        );
        assert_eq!(of("Oran Park", "Fast food", "Soul Origin", ""), None);
        assert_eq!(
            of("Soul of Asia", "Asian", "", "https://soulorigin.com.au"),
            None
        );
        // Whole words only, and never from a brand the name doesn't carry.
        assert_eq!(id("Rolled Ice Cream Co"), None);
        assert_eq!(id("Kebab Boost"), None);
        assert_eq!(id("Sushi Hubb"), None);
        assert_eq!(id("Subwayz Juice"), None);
        assert_eq!(id("Nando Glasgow"), None);
        assert_eq!(id("Pizza Wine & Love"), None);
        assert_eq!(chain("Domino's").map(|(_, _, kind)| *kind), Some("Pizza"));
    }

    fn record(name: &str, lat: f64, kind: &str) -> PlaceRecord {
        PlaceRecord {
            place: Place {
                id: 0,
                name: name.into(),
                lat,
                lon: 144.96,
                kind: kind.into(),
                chain: None,
                suburb: None,
                website: None,
                hours: None,
                vegetarian: false,
            },
            state: None,
            postcode: None,
        }
    }

    fn osm(name: &str, lat: f64, hours: &str, vegetarian: bool) -> OsmPlace {
        OsmPlace {
            name: name.into(),
            lat,
            lon: 144.96,
            hours: Some(hours.into()),
            vegetarian,
        }
    }

    #[test]
    fn osm_hours_join_by_name_and_distance() {
        let mut records = vec![
            record("Grill'd Melbourne Central", -37.8100, "Burgers"),
            record("Little Odessa", -37.8000, "Eastern European"),
            record("Gong De Lin", -37.8200, "Vegetarian"),
            record("Faraway Cafe", -37.7000, "Café"),
        ];
        let tags = [
            // About 33 m away, and the name is the start of the other.
            osm("Grill'd", -37.8103, "Mo-Su 11:00-22:00", false),
            // Same name, 1.1 km away: another branch, not this one.
            osm("Grill'd", -37.8200, "Mo-Su 10:00-21:00", false),
            osm("Little Odessa", -37.8001, "Tu-Su 17:00-23:00", true),
            // A different place at the same spot.
            osm("Faraway Bar", -37.7000, "Mo-Su 16:00-01:00", false),
        ];
        let with_hours = join_osm(&mut records, &tags);
        assert_eq!(with_hours, 2);
        assert_eq!(records[0].place.hours.as_deref(), Some("Mo-Su 11:00-22:00"));
        assert!(!records[0].place.vegetarian);
        assert!(records[1].place.vegetarian, "tagged diet:vegetarian");
        assert!(records[2].place.vegetarian, "a vegetarian restaurant");
        assert_eq!(records[2].place.hours, None);
        assert_eq!(records[3].place.hours, None);
        assert!(same_name("McDonald's", "McDonalds"));
        assert!(!same_name("Grill", "Grill'd"));
        assert!(!same_name("", "Grill'd"));
    }

    #[test]
    fn states_and_postcodes_tidy() {
        assert_eq!(state("AU-NSW").as_deref(), Some("NSW"));
        assert_eq!(state("Victoria").as_deref(), Some("VIC"));
        assert_eq!(state("vic").as_deref(), Some("VIC"));
        assert_eq!(state("Auckland"), None);
        assert_eq!(postcode("03045").as_deref(), Some("3045"));
        assert_eq!(postcode("800").as_deref(), Some("0800"));
        assert_eq!(postcode("3000").as_deref(), Some("3000"));
        assert_eq!(postcode("VIC 3000"), None);
        assert_eq!(postcode(""), None);
    }

    fn row(name: &str, chain: Option<&str>, lat: f64, confidence: f64) -> Row {
        Row {
            record: PlaceRecord {
                place: Place {
                    id: 0,
                    name: name.into(),
                    lat,
                    lon: 144.96,
                    kind: "Burgers".into(),
                    chain: chain.map(Into::into),
                    suburb: None,
                    website: None,
                    hours: None,
                    vegetarian: false,
                },
                state: None,
                postcode: None,
            },
            confidence,
            key: chain.map_or_else(|| normalise(name), |c| format!("chain:{c}")),
        }
    }

    #[test]
    fn duplicates_keep_the_most_confident() {
        let kept = dedupe(vec![
            row("McDonald's Carlton", Some("mcdonalds"), -37.8000, 0.6),
            // About 33 m away: the same restaurant from another source.
            row("McDonald's", Some("mcdonalds"), -37.8003, 0.9),
            // About 1.1 km away: another branch.
            row("McDonald's", Some("mcdonalds"), -37.8100, 0.7),
            // A different shop at the same spot stays.
            row("Harbour Poke", None, -37.8000, 0.8),
        ]);
        let names: Vec<(&str, f64)> = kept
            .iter()
            .map(|r| (r.place.name.as_str(), r.place.lat))
            .collect();
        assert_eq!(
            names,
            [
                ("McDonald's", -37.8003),
                ("Harbour Poke", -37.8000),
                ("McDonald's", -37.8100)
            ]
        );
    }
}
