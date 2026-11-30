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
pub const MENU_PROMPT: &str = r#"These photos show a restaurant or café menu. List each dish on it.

- Give each dish's name as printed, and its description if the menu has one (else an empty string).
- Give its course: "main" for a meal in itself (including breakfasts, bowls, burgers, pasta, curries and large salads), "side", "starter", "dessert" or "drink".
- Estimate its energy (kcal), protein, fat and carbohydrate (grams) for one serve as a typical restaurant serves it, including its usual sauces, dressings and sides as described. Restaurant serves are often bigger than home serves.
- Where the menu gives sizes or choices of protein, list the regular size with its first protein.
- Leave out drinks, and add-ons and extras on their own.

Reply with only JSON in this form:
{"dishes": [{"name": "Classic salmon poke", "description": "salmon, rice, edamame, avocado, spicy mayo", "course": "main", "kcal": 640, "protein_g": 34, "fat_g": 22, "carbs_g": 74}]}
If the photos don't show a menu, reply {"dishes": []}."#;

/// Most photos of one menu sent together.
pub const MAX_PHOTOS: usize = 3;

/// The longest answer asked for, in tokens: a whole menu is long, and
/// models that think spend part of the limit thinking. (Gemini 3.8 Flash ran
/// out at 8,000 on a 40-dish menu in the accuracy check.)
pub const MAX_ANSWER_TOKENS: u32 = 16_000;

/// The dishes read from a menu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Menu {
    pub dishes: Vec<Dish>,
    /// The answer hit the model's length limit, so dishes further down the
    /// menu may be missing. The dishes before the cut are kept.
    pub cut_short: bool,
}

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
            MENU_PROMPT
                .replacen("These photos show", "This is", 1)
                .replacen("If the photos don't show a menu", "If it isn't a menu", 1)
        ),
        None => MENU_PROMPT.to_string(),
    };
    let photos = &photos[..photos.len().min(MAX_PHOTOS)];
    // Low thinking effort unless one was chosen: in the accuracy check it
    // was as accurate or more so, and Gemini 3.8 Flash otherwise thought
    // until it ran out of room. Only where a model that can't think won't
    // refuse the setting: OpenRouter, and Gemini 3 models.
    let thinks = match choice.provider {
        Provider::OpenRouter => true,
        Provider::Gemini => choice.model.starts_with("gemini-3"),
        _ => false,
    };
    let choice = ModelChoice {
        effort: choice
            .effort
            .clone()
            .or_else(|| thinks.then(|| "low".to_string())),
        ..choice.clone()
    };
    let mut request = request_for(&choice, api_key, photos, &prompt, &menu_schema(), "menu");
    for limit in ["max_tokens", "max_completion_tokens"] {
        if request.body.get(limit).is_some() {
            request.body[limit] = json!(MAX_ANSWER_TOKENS);
        }
    }
    request
}

/// The dishes in the model's JSON text, which may be wrapped in a code fence
/// or a sentence. Each dish is read on its own, so one the model got wrong
/// (a missing or null figure) is dropped rather than failing the menu, and
/// the dishes before an answer that was cut off are kept. Dishes without a
/// name or with impossible figures are dropped.
pub fn parse_dishes(text: &str) -> Result<Vec<Dish>, String> {
    let start = text.find('{').ok_or("The answer had no JSON in it.")?;
    let objects = dish_objects(&text[start..]).ok_or("The answer wasn't in the expected form.")?;
    Ok(objects
        .into_iter()
        .filter_map(|o| serde_json::from_str::<Value>(o).ok())
        .filter_map(|v| dish(&v))
        .collect())
}

/// The text of each complete object in the `dishes` array of `json`, which
/// may be cut off part-way. `None` if there's no `dishes` array.
fn dish_objects(json: &str) -> Option<Vec<&str>> {
    let key = json.find("\"dishes\"")?;
    let open = key + json[key..].find('[')?;
    let mut objects = Vec::new();
    let (mut depth, mut begin) = (0usize, 0usize);
    let (mut in_string, mut escaped) = (false, false);
    for (i, c) in json[open + 1..].char_indices() {
        let i = open + 1 + i;
        if in_string {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => {
                if depth == 0 {
                    begin = i;
                }
                depth += 1;
            }
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    objects.push(&json[begin..=i]);
                }
            }
            ']' if depth == 0 => break,
            _ => {}
        }
    }
    Some(objects)
}

/// A dish from the model's JSON for it, if it has a name and sensible
/// figures. Numbers written as text are read too.
fn dish(v: &Value) -> Option<Dish> {
    let text = |key: &str| v[key].as_str().unwrap_or_default().trim().to_string();
    let number = |key: &str| {
        let n = &v[key];
        n.as_f64()
            .or_else(|| n.as_str().and_then(|s| s.trim().parse().ok()))
    };
    let dish = Dish {
        name: text("name"),
        description: text("description"),
        course: text("course"),
        kcal: number("kcal")?,
        protein_g: number("protein_g")?,
        fat_g: number("fat_g").unwrap_or(0.0),
        carbs_g: number("carbs_g").unwrap_or(0.0),
    };
    let figures = [dish.kcal, dish.protein_g, dish.fat_g, dish.carbs_g];
    (!dish.name.is_empty()
        && figures.iter().all(|v| v.is_finite() && *v >= 0.0)
        && dish.kcal > 0.0
        && dish.kcal < 5000.0)
        .then_some(dish)
}

/// Whether `provider`'s reply stopped at the length limit.
fn hit_length_limit(provider: Provider, reply: &Value) -> bool {
    match provider {
        Provider::Gemini => reply["candidates"][0]["finishReason"] == "MAX_TOKENS",
        Provider::Anthropic => reply["stop_reason"] == "max_tokens",
        Provider::OpenAi | Provider::OpenRouter | Provider::Custom => {
            reply["choices"][0]["finish_reason"] == "length"
        }
    }
}

/// Reads a successful reply from `provider` to a [`menu_request`].
pub fn parse_menu(provider: Provider, reply: &Value) -> Result<Menu, String> {
    if let Some(message) = error_message(reply) {
        return Err(message);
    }
    let cut_short = hit_length_limit(provider, reply);
    let text = reply_text(provider, reply)?.text;
    match parse_dishes(&text) {
        Ok(dishes) if cut_short && dishes.is_empty() => Err(TOO_LONG.into()),
        Ok(dishes) => Ok(Menu { dishes, cut_short }),
        Err(_) if cut_short => Err(TOO_LONG.into()),
        Err(e) => Err(e),
    }
}

const TOO_LONG: &str =
    "The menu was too long to read in one go. Try a photo of part of it at a time.";

/// Kinds of place that already name a place, so aren't followed by
/// "restaurant": "a café", not "a café restaurant".
const PLACE_KINDS: [&str; 11] = [
    "restaurant",
    "café",
    "cafe",
    "pub",
    "bakery",
    "bistro",
    "diner",
    "buffet",
    "takeaway",
    "food truck",
    "food court",
];

/// What to ask AI logging when a dish is put on the plate: its name and
/// description, from a kind of place, as a meal description.
pub fn plate_note(dish: &Dish, place_kind: &str) -> String {
    let kind = place_kind.trim();
    let place = if kind.is_empty() {
        "restaurant".to_string()
    } else if PLACE_KINDS.contains(&kind.to_lowercase().as_str()) {
        kind.to_lowercase()
    } else {
        format!("{kind} restaurant")
    };
    let article = if place.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    let mut note = format!("{} from {article} {place}", dish.name);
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
/// with the same simple name, or else one sharing enough words (at least two
/// thirds of the published name's and half the dish's), closest pairs
/// first. Each dish is used once. For the accuracy check, which hides a
/// chain's figures and asks for them.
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
    // The rest: every close enough pair, best first.
    let mut pairs = Vec::new();
    for (k, name) in names
        .iter()
        .enumerate()
        .filter(|(k, _)| found[*k].is_none())
    {
        let ours = words(name);
        for i in (0..dishes.len()).filter(|&i| !used[i]) {
            let theirs = words(&dishes[i].name);
            let shared = ours.iter().filter(|w| theirs.contains(w)).count() as f64;
            let (of_ours, of_theirs) = (shared / ours.len() as f64, shared / theirs.len() as f64);
            if of_ours >= 2.0 / 3.0 && of_theirs >= 0.5 {
                pairs.push((of_ours + of_theirs, k, i));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, k, i) in pairs {
        if found[k].is_none() && !used[i] {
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
        // The closest pairs are matched first, whatever the order.
        let dishes = [
            dish("Spicy chicken burger deluxe"),
            dish("Chicken burger with cheese"),
        ];
        assert_eq!(
            match_dishes(&["Chicken burger", "Spicy chicken burger"], &dishes),
            [Some(1), Some(0)]
        );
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
          {"name": "Huge", "course": "main", "kcal": 99999, "protein_g": 20},
          {"name": "No protein", "description": null, "course": "main", "kcal": 400, "protein_g": null},
          {"name": "Text figures", "description": null, "course": "main", "kcal": "450", "protein_g": "30"}
        ]}
        ```"#;
        let dishes = parse_dishes(text).unwrap();
        assert_eq!(dishes.len(), 3);
        assert_eq!(dishes[2].name, "Text figures");
        assert_eq!(
            (dishes[2].kcal, dishes[2].description.as_str()),
            (450.0, "")
        );
        assert_eq!(dishes[0].name, "Tuna & edamame bowl");
        assert!(dishes[0].is_main());
        assert!(!dishes[1].is_main());
        assert!(parse_dishes("no json").is_err());
        assert_eq!(parse_dishes(r#"{"dishes": []}"#).unwrap(), vec![]);
        assert!(parse_dishes(r#"{"menu": []}"#).is_err());
    }

    #[test]
    fn an_answer_cut_off_keeps_the_dishes_before_the_cut() {
        let text = r#"{"dishes": [{"name": "Pho {large}", "course": "main", "kcal": 600, "protein_g": 35},
            {"name": "Banh mi", "course": "main", "kcal": 55"#;
        let dishes = parse_dishes(text).unwrap();
        assert_eq!(dishes.len(), 1);
        assert_eq!(dishes[0].name, "Pho {large}");

        let reply = |finish: &str, content: &str| json!({"choices": [{"message": {"content": content}, "finish_reason": finish}]});
        let menu = parse_menu(Provider::OpenAi, &reply("length", text)).unwrap();
        assert!(menu.cut_short);
        assert_eq!(menu.dishes.len(), 1);
        let cut_early = reply("length", r#"{"dishes": [{"name": "Ph"#);
        assert_eq!(
            parse_menu(Provider::OpenAi, &cut_early),
            Err(TOO_LONG.into())
        );
        let whole = parse_menu(Provider::OpenAi, &reply("stop", r#"{"dishes": []}"#)).unwrap();
        assert_eq!(whole, Menu::default());
        let gemini = json!({"candidates": [{"content": {"parts": [{"text": text}]}, "finishReason": "MAX_TOKENS"}]});
        assert!(parse_menu(Provider::Gemini, &gemini).unwrap().cut_short);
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
        // Low thinking effort unless one was chosen.
        let thinking = &request.body["generationConfig"]["thinkingConfig"];
        assert_eq!(thinking["thinkingLevel"], "low");
        let high = ModelChoice::parse("openrouter:google/gemini-3.8-flash@high").unwrap();
        let body = menu_request(&high, "k", &[photo], None).body;
        assert_eq!(body["reasoning"]["effort"], "high");
        let router = ModelChoice::parse("openrouter:google/gemini-3.8-flash").unwrap();
        let body = menu_request(&router, "k", &[photo], None).body;
        assert_eq!(body["reasoning"]["effort"], "low");

        let typed = menu_request(&choice, "k", &[], Some("Pho, beef, $18"));
        let parts = typed.body["contents"][0]["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 1);
        let prompt = parts[0]["text"].as_str().unwrap();
        assert!(prompt.starts_with("This is"));
        assert!(prompt.contains("If it isn't a menu"));
        assert!(prompt.ends_with("Pho, beef, $18"));

        let openai = ModelChoice::parse("openai:gpt-5-mini").unwrap();
        let request = menu_request(&openai, "k", &[photo], None);
        assert!(request.body.get("reasoning_effort").is_none());
        assert_eq!(request.body["max_completion_tokens"], MAX_ANSWER_TOKENS);
        let claude = ModelChoice::parse("anthropic:claude-haiku-5-5").unwrap();
        let body = menu_request(&claude, "k", &[photo], None).body;
        assert_eq!(body["max_tokens"], MAX_ANSWER_TOKENS);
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
            "Classic salmon poke from a Poke & bowls restaurant: salmon, rice, avocado. A typical restaurant serve."
        );
        let plain = Dish {
            description: String::new(),
            ..dish
        };
        let starts =
            |kind: &str| plate_note(&plain, kind).replace(". A typical restaurant serve.", "");
        assert_eq!(starts("Café"), "Classic salmon poke from a café");
        assert_eq!(
            starts("Restaurant"),
            "Classic salmon poke from a restaurant"
        );
        assert_eq!(
            starts("Indian"),
            "Classic salmon poke from an Indian restaurant"
        );
        assert_eq!(starts(""), "Classic salmon poke from a restaurant");
    }
}
