//! *Ordering lighter* tips for places that don't publish their nutrition,
//! by kind of place (docs/EAT_OUT_NEAR_ME.md, "Cuisine tips"). They're
//! general advice written for OpenMacro, and never give a number.

use std::sync::OnceLock;

use serde_json::Value;

/// Tips for some kinds of place.
#[derive(Debug)]
pub struct Tips {
    /// The kinds they're for, as `places.db` names them ("Thai", "Café").
    /// The general tips, for any other kind, have none.
    kinds: Vec<String>,
    /// What they're about: "Japanese food".
    pub food: String,
    pub tips: Vec<String>,
}

fn groups() -> &'static [Tips] {
    static GROUPS: OnceLock<Vec<Tips>> = OnceLock::new();
    GROUPS.get_or_init(|| {
        let file: Value =
            serde_json::from_str(include_str!("../data/cuisine-tips.json")).unwrap_or_default();
        let texts = |v: &Value| -> Vec<String> {
            v.as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t.as_str().map(str::to_string))
                .collect()
        };
        file["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| Tips {
                kinds: texts(&g["kinds"]),
                food: g["food"].as_str().unwrap_or_default().to_string(),
                tips: texts(&g["tips"]),
            })
            .collect()
    })
}

/// The tips for a kind of place, or the general ones.
pub fn for_kind(kind: &str) -> Option<&'static Tips> {
    let groups = groups();
    groups
        .iter()
        .find(|g| g.kinds.iter().any(|k| k == kind))
        .or_else(|| groups.iter().find(|g| g.kinds.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tips_file_reads_and_never_gives_a_number() {
        let groups = groups();
        assert!(groups.len() > 10);
        assert_eq!(groups.iter().filter(|g| g.kinds.is_empty()).count(), 1);
        let mut seen = std::collections::HashSet::new();
        for g in groups {
            assert!((2..=4).contains(&g.tips.len()), "{}", g.food);
            for k in &g.kinds {
                assert!(seen.insert(k), "{k} is in two groups");
            }
            for tip in &g.tips {
                assert!(!tip.chars().any(|c| c.is_ascii_digit()), "{tip}");
                assert!(tip.ends_with('.'), "{tip}");
            }
        }
    }

    #[test]
    fn kinds_find_their_tips() {
        assert_eq!(for_kind("Sushi").unwrap().food, "Japanese food");
        assert_eq!(for_kind("Poke & bowls").unwrap().food, "bowls and salads");
        assert_eq!(for_kind("Restaurant").unwrap().food, "any meal out");
        assert_eq!(for_kind("Açaí bowls").unwrap().food, "drinks and treats");
        assert_eq!(for_kind("").unwrap().food, "any meal out");
    }
}
