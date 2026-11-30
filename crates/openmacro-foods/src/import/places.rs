//! Reads the Overture places CSV that `scripts/places/extract-overture.py`
//! writes, and turns it into places for `places.db`.
//!
//! - **Kinds:** each place gets one of our own kinds ("Burgers", "Café",
//!   "Poke & bowls") from its Overture category.
//! - **Chains:** a place is a branch of one of our chains when its brand's
//!   Wikidata id or its brand or place name matches the chain. Most
//!   Australian branches have no Wikidata id in Overture, so names do most
//!   of the work.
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
/// the names a branch goes by (as [`normalise`]d, matched at the start of the
/// brand or place name) and the brand's Wikidata ids.
pub const CHAINS: &[(&str, &[&str], &[&str])] = &[
    ("dominos", &["dominos"], &["Q839466"]),
    ("grilld", &["grilld"], &["Q18165852"]),
    ("guzman-y-gomez", &["guzman y gomez", "gyg"], &["Q23019759"]),
    ("hungry-jacks", &["hungry jacks"], &["Q3036373"]),
    ("kfc", &["kfc", "kentucky fried chicken"], &["Q524757"]),
    ("mcdonalds", &["mcdonalds", "maccas"], &["Q38076"]),
    ("nandos", &["nandos"], &["Q3472954"]),
    ("oporto", &["oporto"], &["Q4412342"]),
    ("pizza-hut", &["pizza hut"], &["Q191615"]),
    ("red-rooster", &["red rooster"], &["Q376466"]),
    ("schnitz", &["schnitz"], &["Q48792277"]),
    ("subway", &["subway"], &["Q244457"]),
    ("zambrero", &["zambrero"], &["Q18636431"]),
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
    ("acai_bowls", "Juice & smoothies"),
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

/// Lower case, apostrophes dropped, everything else not a letter or digit
/// turned into single spaces: "Domino's Pizza - Fitzroy" → "dominos pizza fitzroy".
pub fn normalise(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut space = false;
    for c in name.chars() {
        if c == '\'' || c == '’' {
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

/// The chain a place is a branch of, if any.
pub fn chain(wikidata: &str, brand: &str, name: &str) -> Option<&'static str> {
    let names = [normalise(brand), normalise(name)];
    CHAINS
        .iter()
        .find(|(_, aliases, ids)| {
            (!wikidata.is_empty() && ids.contains(&wikidata))
                || names.iter().any(|n| {
                    aliases.iter().any(|a| {
                        n.strip_prefix(a)
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
                    })
                })
        })
        .map(|(id, _, _)| *id)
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
        name,
        lat,
        lon,
        category,
        hierarchy,
        wikidata,
        brand,
        confidence,
        status,
        website,
        locality,
        postcode,
        region,
    ] = [
        "name",
        "lat",
        "lon",
        "category",
        "hierarchy",
        "brand_wikidata",
        "brand_name",
        "confidence",
        "operating_status",
        "website",
        "locality",
        "postcode",
        "region",
    ]
    .map(col);
    let (name, lat, lon, category, hierarchy) = (name?, lat?, lon?, category?, hierarchy?);
    let (wikidata, brand, confidence, status) = (wikidata?, brand?, confidence?, status?);
    let (website, locality, postcode, region) = (website?, locality?, postcode?, region?);

    let mut rows = Vec::new();
    let mut read = 0;
    for result in reader.records() {
        let r = result?;
        read += 1;
        let text = |i: usize| r.get(i).map(str::trim).unwrap_or_default();
        let optional = |i: usize| Some(text(i).to_string()).filter(|s| !s.is_empty());
        let conf: f64 = text(confidence).parse().unwrap_or(0.0);
        let open = matches!(text(status), "" | "open");
        let (Ok(lat), Ok(lon)) = (text(lat).parse::<f64>(), text(lon).parse::<f64>()) else {
            continue;
        };
        if !open || conf < MIN_CONFIDENCE || text(name).is_empty() {
            continue;
        }
        let Some(kind) = kind(text(category), text(hierarchy)) else {
            continue;
        };
        let chain = chain(text(wikidata), text(brand), text(name));
        let key = chain.map_or_else(|| normalise(text(name)), |c| format!("chain:{c}"));
        rows.push(Row {
            record: PlaceRecord {
                place: Place {
                    id: 0,
                    name: text(name).to_string(),
                    lat,
                    lon,
                    kind,
                    chain: chain.map(str::to_string),
                    suburb: optional(locality),
                    website: optional(website),
                },
                state: optional(region),
                postcode: optional(postcode),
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
    }

    #[test]
    fn chains_match_on_ids_and_names() {
        assert_eq!(chain("Q38076", "", "Some Store"), Some("mcdonalds"));
        assert_eq!(chain("", "Domino's Pizza", ""), Some("dominos"));
        assert_eq!(
            chain("", "", "Guzman y Gomez - Newtown"),
            Some("guzman-y-gomez")
        );
        assert_eq!(chain("", "", "GYG Bondi"), Some("guzman-y-gomez"));
        assert_eq!(chain("", "Oporto Café", ""), Some("oporto"));
        // Whole words only.
        assert_eq!(chain("", "", "Subwayz Juice"), None);
        assert_eq!(chain("", "", "Nando Glasgow"), None);
        assert_eq!(chain("", "", "Harbour Poke"), None);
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
