//! Reading a restaurant's menu from photos, for Eat out near me's "Snap the
//! menu" (docs/EAT_OUT_NEAR_ME.md).
//!
//! The model lists each dish with its description, its course and its
//! estimated energy and macros for a restaurant serve. It isn't told the
//! user's targets, so its estimates don't bend towards them; the app ranks
//! the dishes itself. The estimates are only for choosing: a dish put on the
//! plate is estimated again from its description, matched to real foods.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{ModelChoice, Photo, Provider, Request, error_message, reply_text, request_for};

/// What the model is asked about the menu photos.
pub const MENU_PROMPT: &str = r#"These photos show a restaurant or café menu. List each dish and drink on it.

- Give each dish's name as printed, and its description if the menu has one (else an empty string).
- Give its course: "main" for a meal in itself (including breakfasts, bowls, burgers, pasta, curries and large salads), "side", "starter", "dessert" or "drink".
- Estimate its energy (kcal), protein, fat and carbohydrate (grams) for one serve as a typical restaurant serves it, including its usual sauces, dressings and sides as described. Restaurant serves are often bigger than home serves.
- Where the menu gives sizes or choices of protein, list the regular size with its first protein.
- Leave out add-ons and extras on their own.

Reply with only JSON in this form:
{"dishes": [{"name": "Classic salmon poke", "description": "salmon, rice, edamame, avocado, spicy mayo", "course": "main", "kcal": 640, "protein_g": 34, "fat_g": 22, "carbs_g": 74}]}
If the photos don't show a menu, reply {"dishes": []}."#;

/// Most photos of one menu sent together.
pub const MAX_PHOTOS: usize = 3;

/// A dish read from a menu, with the model's estimates for one serve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dish {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// "main", "side", "starter", "dessert" or "drink".
    #[serde(default)]
    pub course: String,
    pub kcal: f64,
    pub protein_g: f64,
    #[serde(default)]
    pub fat_g: f64,
    #[serde(default)]
    pub carbs_g: f64,
}

impl Dish {
    /// A meal in itself, worth suggesting.
    pub fn is_main(&self) -> bool {
        self.course.trim().eq_ignore_ascii_case("main")
    }
}

fn menu_schema() -> Value {
    let number = json!({ "type": "number" });
    let text = json!({ "type": "string" });
    json!({
        "type": "object",
        "properties": {
            "dishes": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "name": text,
                        "description": text,
                        "course": { "type": "string", "enum": ["main", "side", "starter", "dessert", "drink"] },
                        "kcal": number,
                        "protein_g": number,
                        "fat_g": number,
                        "carbs_g": number,
                    },
                    "required": ["name", "description", "course", "kcal", "protein_g", "fat_g", "carbs_g"],
                    "additionalProperties": false,
                },
            },
        },
        "required": ["dishes"],
        "additionalProperties": false,
    })
}

/// The request asking `choice`'s model to read a menu from `photos` (at
/// most [`MAX_PHOTOS`] are sent). `text` replaces the photos with a menu
/// typed out, for the accuracy check.
pub fn menu_request(
    choice: &ModelChoice,
    api_key: &str,
    photos: &[Photo],
    text: Option<&str>,
) -> Request {
    let prompt = match text {
        Some(menu) => format!(
            "{}\n\nThe menu, typed out instead of photographed:\n{menu}",
            MENU_PROMPT.replacen("These photos show", "This is", 1)
        ),
        None => MENU_PROMPT.to_string(),
    };
    let photos = &photos[..photos.len().min(MAX_PHOTOS)];
    request_for(choice, api_key, photos, &prompt, &menu_schema(), "menu")
}

/// The dishes in the model's JSON text, which may be wrapped in a code fence
/// or a sentence. Dishes without a name or sensible figures are dropped.
pub fn parse_dishes(text: &str) -> Result<Vec<Dish>, String> {
    let start = text.find('{').ok_or("The answer had no JSON in it.")?;
    let end = text.rfind('}').ok_or("The answer had no JSON in it.")?;
    #[derive(Deserialize)]
    struct Reply {
        dishes: Vec<Dish>,
    }
    let reply: Reply = serde_json::from_str(&text[start..=end])
        .map_err(|e| format!("The answer wasn't in the expected form: {e}"))?;
    Ok(reply
        .dishes
        .into_iter()
        .filter(|d| {
            !d.name.trim().is_empty()
                && [d.kcal, d.protein_g, d.fat_g, d.carbs_g]
                    .iter()
                    .all(|v| v.is_finite() && *v >= 0.0)
                && d.kcal > 0.0
                && d.kcal < 5000.0
        })
        .map(|mut d| {
            d.name = d.name.trim().to_string();
            d.description = d.description.trim().to_string();
            d
        })
        .collect())
}

/// Reads a successful reply from `provider` to a [`menu_request`].
pub fn parse_menu(provider: Provider, reply: &Value) -> Result<Vec<Dish>, String> {
    if let Some(message) = error_message(reply) {
        return Err(message);
    }
    parse_dishes(&reply_text(provider, reply)?.text)
}

/// What to ask AI logging when a dish is put on the plate: its name and
/// description, from a kind of place, as a meal description.
pub fn plate_note(dish: &Dish, place_kind: &str) -> String {
    let mut note = format!(
        "{} from a {} restaurant",
        dish.name,
        place_kind.to_lowercase()
    );
    if !dish.description.is_empty() {
        note.push_str(&format!(": {}", dish.description));
    }
    note.push_str(". A typical restaurant serve.");
    note
}

/// A dish's name simplified for matching: lower-case letters and digits,
/// with single spaces between words.
pub fn simple_name(name: &str) -> String {
    name.to_lowercase()
        .replace(['\'', '’', '‘', '`'], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// For each published name, the dish the model gave for it, if any: one
/// with the same simple name, or else the one sharing the most words, if
/// they're at least two thirds of the published name's words and half the
/// dish's. Each dish is used once.
/// For the accuracy check, which hides a chain's figures and asks for them.
pub fn match_dishes(names: &[&str], dishes: &[Dish]) -> Vec<Option<usize>> {
    let words =
        |n: &str| -> Vec<String> { simple_name(n).split(' ').map(str::to_string).collect() };
    let dish_names: Vec<String> = dishes.iter().map(|d| simple_name(&d.name)).collect();
    let mut used = vec![false; dishes.len()];
    let mut found: Vec<Option<usize>> = names
        .iter()
        .map(|n| {
            let n = simple_name(n);
            let i = (0..dishes.len()).find(|&i| !used[i] && dish_names[i] == n)?;
            used[i] = true;
            Some(i)
        })
        .collect();
    for (k, name) in names.iter().enumerate() {
        if found[k].is_some() {
            continue;
        }
        let ours = words(name);
        let best = (0..dishes.len())
            .filter(|&i| !used[i])
            .map(|i| {
                let theirs = words(&dishes[i].name);
                let shared = ours.iter().filter(|w| theirs.contains(w)).count() as f64;
                (i, shared / ours.len() as f64, shared / theirs.len() as f64)
            })
            .filter(|&(_, of_ours, of_theirs)| of_ours >= 2.0 / 3.0 && of_theirs >= 0.5)
            .max_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2)));
        if let Some((i, _, _)) = best {
            used[i] = true;
            found[k] = Some(i);
        }
    }
    found
}

/// A dish as a menu would print it, for typing out a chain's menu: its name
/// and serve, unless the serve gives away figures ("382 g", "2010 kJ").
pub fn menu_line(name: &str, serving: Option<&str>) -> String {
    let shows_figures = |s: &str| {
        let s = s.to_lowercase();
        let b = s.as_bytes();
        (0..b.len()).any(|i| {
            b[i].is_ascii_digit() && {
                let rest = s[i + 1..].trim_start();
                ["g", "kg", "kj", "cal", "kcal", "ml"].iter().any(|unit| {
                    rest.strip_prefix(unit)
                        .is_some_and(|after| !after.starts_with(|c: char| c.is_alphabetic()))
                })
            }
        })
    };
    match serving
        .map(str::trim)
        .filter(|s| !s.is_empty() && !shows_figures(s))
    {
        Some(serving) => format!("- {name} ({serving})"),
        None => format!("- {name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dish(name: &str) -> Dish {
        Dish {
            name: name.into(),
            description: String::new(),
            course: "main".into(),
            kcal: 500.0,
            protein_g: 30.0,
            fat_g: 20.0,
            carbs_g: 40.0,
        }
    }

    #[test]
    fn published_names_match_the_models_dishes() {
        let dishes = [
            dish("Big Mac®"),
            dish("McChicken burger"),
            dish("Fries (medium)"),
            dish("Grilled chicken wrap"),
        ];
        let found = match_dishes(
            &[
                "McChicken",
                "Big Mac",
                "Medium Fries",
                "Grill'd Chicken Wrap",
                "Cheeseburger",
            ],
            &dishes,
        );
        assert_eq!(found, [Some(1), Some(0), Some(2), Some(3), None]);
        assert_eq!(
            simple_name("  Grill'd  Chicken-Wrap "),
            "grilld chicken wrap"
        );
    }

    #[test]
    fn typed_menus_hide_the_figures() {
        assert_eq!(
            menu_line("Protein Pro", Some("1 burger (default Panini bun)")),
            "- Protein Pro (1 burger (default Panini bun))"
        );
        assert_eq!(menu_line("Chips", Some("Regular, 150 g")), "- Chips");
        assert_eq!(menu_line("Shake", Some("450ml")), "- Shake");
        assert_eq!(menu_line("Pie", Some("2010 kJ")), "- Pie");
        assert_eq!(
            menu_line("Nuggets", Some("6 pieces")),
            "- Nuggets (6 pieces)"
        );
        assert_eq!(
            menu_line("Wings", Some("3 garlic wings")),
            "- Wings (3 garlic wings)"
        );
        assert_eq!(menu_line("Toast", None), "- Toast");
    }

    #[test]
    fn dishes_are_read_and_checked() {
        let text = r#"Here you go:
        ```json
        {"dishes": [
          {"name": " Tuna & edamame bowl ", "description": "tuna, rice, edamame", "course": "main",
           "kcal": 520, "protein_g": 38, "fat_g": 14, "carbs_g": 60},
          {"name": "Miso soup", "description": "", "course": "side", "kcal": 40, "protein_g": 3, "fat_g": 1, "carbs_g": 5},
          {"name": "", "course": "main", "kcal": 500, "protein_g": 20},
          {"name": "Broken", "course": "main", "kcal": -1, "protein_g": 20},
          {"name": "Huge", "course": "main", "kcal": 99999, "protein_g": 20}
        ]}
        ```"#;
        let dishes = parse_dishes(text).unwrap();
        assert_eq!(dishes.len(), 2);
        assert_eq!(dishes[0].name, "Tuna & edamame bowl");
        assert!(dishes[0].is_main());
        assert!(!dishes[1].is_main());
        assert!(parse_dishes("no json").is_err());
        assert_eq!(parse_dishes(r#"{"dishes": []}"#).unwrap(), vec![]);
    }

    #[test]
    fn the_request_carries_the_photos_and_the_menu_schema() {
        let choice = ModelChoice::parse("gemini:gemini-3.1-flash-lite").unwrap();
        let photo = Photo {
            bytes: b"jpeg",
            mime: "image/jpeg",
        };
        let request = menu_request(&choice, "k", &[photo; 5], None);
        let parts = request.body["contents"][0]["parts"].as_array().unwrap();
        // Three photos and the prompt.
        assert_eq!(parts.len(), MAX_PHOTOS + 1);
        assert!(
            parts[3]["text"]
                .as_str()
                .unwrap()
                .starts_with("These photos show")
        );
        let schema = &request.body["generationConfig"]["responseSchema"];
        assert!(schema["properties"]["dishes"].is_object());

        let typed = menu_request(&choice, "k", &[], Some("Pho, beef, $18"));
        let parts = typed.body["contents"][0]["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 1);
        let prompt = parts[0]["text"].as_str().unwrap();
        assert!(prompt.starts_with("This is"));
        assert!(prompt.ends_with("Pho, beef, $18"));

        let openai = ModelChoice::parse("openai:gpt-5-mini").unwrap();
        let request = menu_request(&openai, "k", &[photo], None);
        assert_eq!(
            request.body["response_format"]["json_schema"]["name"],
            "menu"
        );
    }

    #[test]
    fn a_plate_note_describes_the_dish() {
        let dish = Dish {
            name: "Classic salmon poke".into(),
            description: "salmon, rice, avocado".into(),
            course: "main".into(),
            kcal: 600.0,
            protein_g: 34.0,
            fat_g: 20.0,
            carbs_g: 70.0,
        };
        assert_eq!(
            plate_note(&dish, "Poke & bowls"),
            "Classic salmon poke from a poke & bowls restaurant: salmon, rice, avocado. A typical restaurant serve."
        );
    }
}
