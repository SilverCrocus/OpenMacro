//! Snap the menu: at a place that doesn't publish its nutrition, AI reads
//! the menu from photos and the app suggests what to order (see "Snap the
//! menu" in docs/EAT_OUT_NEAR_ME.md).
//!
//! The model estimates each dish without knowing the user's targets; the
//! ranking is the same as a chain's suggestions. A dish put on the plate is
//! estimated again from its description by AI logging, so the menu's
//! figures are only for choosing.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_ai::menu::{Dish, MAX_PHOTOS, Menu, plate_note};
use openmacro_core::eat_out::{MenuChoice, Pick, Suggestions, suggest};
use openmacro_core::places::Place;

use super::ai_log::jpeg_bytes;
use super::eat_out::amount_status;
use crate::Route;
use crate::ai;
use crate::prefs;
use crate::state::AppState;

/// Asks for a photo of a menu (the system's picker: on iPhone it also
/// offers the camera) and returns it as a JPEG data URL, at most 1600
/// pixels on its longer side so small print stays readable, with a
/// 240-pixel copy to show, or null. Like AI logging's picker, the input
/// lives outside the Dioxus tree.
const PICK_MENU_JS: &str = r#"
const input = document.createElement("input");
input.type = "file";
input.accept = "image/*";
input.style.display = "none";
document.body.appendChild(input);
const file = await new Promise((resolve) => {
    input.addEventListener("change", () => resolve(input.files[0] || null), { once: true });
    input.addEventListener("cancel", () => resolve(null), { once: true });
    input.click();
});
input.remove();
if (!file) return null;
try {
    const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" });
    const scale = Math.min(1, 1600 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    // A small copy to show with the dishes once the photo itself is let go.
    const small = Math.min(1, 240 / Math.max(bitmap.width, bitmap.height));
    const thumb = document.createElement("canvas");
    thumb.width = Math.round(bitmap.width * small);
    thumb.height = Math.round(bitmap.height * small);
    thumb.getContext("2d").drawImage(bitmap, 0, 0, thumb.width, thumb.height);
    return { photo: canvas.toDataURL("image/jpeg", 0.85), thumb: thumb.toDataURL("image/jpeg", 0.7) };
} catch (e) {
    return null;
}
"#;

/// Most dishes suggested.
const SUGGESTED: usize = 3;

#[derive(Debug, Clone, PartialEq)]
enum Phase {
    /// Choosing photos.
    Photos,
    Reading,
    Read(Menu),
    Failed(String),
}

/// A menu being read, for one place. Kept outside the page, so going back
/// to the list and returning keeps it.
#[derive(Debug, Clone, PartialEq)]
struct MenuRead {
    /// The [`Place::id`] it's for.
    place: i64,
    /// Which menu this is. Each new one, or *Start again*, gets a new
    /// number, so an answer that arrives for an earlier one is ignored.
    generation: u64,
    /// JPEG data URLs. Let go once the menu is read.
    photos: Vec<String>,
    /// Small copies of the photos, to show.
    thumbs: Vec<String>,
    phase: Phase,
    /// The dish being put on the plate, by its index in the dishes read.
    adding: Option<usize>,
    /// Dishes put on the plate.
    added: Vec<usize>,
    /// Why the last dish couldn't be put on the plate.
    add_error: Option<String>,
}

/// The next [`MenuRead::generation`].
static GENERATION: AtomicU64 = AtomicU64::new(1);

impl MenuRead {
    fn new(place: i64) -> Self {
        MenuRead {
            place,
            generation: GENERATION.fetch_add(1, Ordering::Relaxed),
            photos: Vec::new(),
            thumbs: Vec::new(),
            phase: Phase::Photos,
            adding: None,
            added: Vec::new(),
            add_error: None,
        }
    }
}

static MENU: GlobalSignal<Option<MenuRead>> = Signal::global(|| None);

pub(super) fn clear() {
    *MENU.write() = None;
}

/// Runs `change` on the menu being read for `place`, starting one if the
/// one kept is for another place.
fn update(place: i64, change: impl FnOnce(&mut MenuRead)) {
    let mut menu = MENU.write();
    if menu.as_ref().is_none_or(|m| m.place != place) {
        *menu = Some(MenuRead::new(place));
    }
    if let Some(m) = menu.as_mut() {
        change(m);
    }
}

/// "1 dish", "3 dishes".
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "about 640 kcal": the user's energy unit, rounded to 10.
fn about_energy(kcal: f64) -> String {
    let value = (prefs::energy_value(kcal) / 10.0).round() * 10.0;
    format!("about {value:.0} {}", prefs::energy_symbol())
}

/// The dishes as the suggestions see them.
fn choices(dishes: &[Dish]) -> Vec<MenuChoice> {
    dishes
        .iter()
        .map(|d| MenuChoice {
            kcal: d.kcal,
            protein_g: d.protein_g,
            main: d.is_main(),
            by_the_slice: false,
        })
        .collect()
}

/// The suggested dishes, and the indices of the rest in menu order.
fn ranked(dishes: &[Dish], kcal_left: f64, kcal_target: f64) -> (Suggestions, Vec<usize>) {
    let suggestions = suggest(&choices(dishes), kcal_left, kcal_target, SUGGESTED);
    let picked: Vec<usize> = suggestions.picks().iter().map(|p| p.index).collect();
    let rest = (0..dishes.len()).filter(|i| !picked.contains(i)).collect();
    (suggestions, rest)
}

/// Reads the photos chosen for `place`.
fn read(place: i64) {
    let (generation, photos) = {
        let mut menu = MENU.write();
        let Some(m) = menu.as_mut().filter(|m| m.place == place) else {
            return;
        };
        if m.phase == Phase::Reading || m.photos.is_empty() {
            return;
        }
        m.phase = Phase::Reading;
        (m.generation, m.photos.clone())
    };
    // Not tied to the page: going back to the list while waiting still
    // shows the answer on return.
    let service = ai::first_choice();
    spawn_forever(async move {
        let bytes = photos.iter().filter_map(|p| jpeg_bytes(p)).collect();
        let result = ai::read_menu(service, bytes).await;
        let mut menu = MENU.write();
        // Started again, or another place's menu since: not this answer's.
        let Some(m) = menu.as_mut().filter(|m| m.generation == generation) else {
            return;
        };
        m.phase = match result {
            Ok(read) if read.dishes.is_empty() => {
                Phase::Failed("No dishes found. Try a clearer photo of the menu, closer up.".into())
            }
            Ok(read) => {
                m.photos = Vec::new();
                Phase::Read(read)
            }
            Err(message) => Phase::Failed(message),
        };
    });
}

/// Asks AI logging to estimate `dish` from its description, and puts its
/// foods on the plate.
fn put_on_plate(state: AppState, place: Place, index: usize, dish: Dish) {
    let generation = {
        let mut menu = MENU.write();
        let Some(m) = menu
            .as_mut()
            .filter(|m| m.place == place.id && m.adding.is_none())
        else {
            return;
        };
        m.adding = Some(index);
        m.add_error = None;
        m.generation
    };
    // As in AI logging: once this plate is logged or discarded, the answer
    // is for a meal that's finished, so it isn't added to the next one.
    let plate_number = state.plate.peek().number;
    let service = ai::first_choice();
    spawn_forever(async move {
        let result = ai::estimate(&service, None, plate_note(&dish, &place.kind)).await;
        if MENU
            .peek()
            .as_ref()
            .is_none_or(|m| m.generation != generation)
        {
            return;
        }
        let (mut added, mut error) = (false, None);
        match result {
            Ok(estimate) if !estimate.items.is_empty() => {
                let mut plate = state.plate;
                let mut plate = plate.write();
                if plate.number == plate_number {
                    plate.items.extend(ai::plate_items(&estimate.items));
                    plate.meal.get_or_insert_with(|| dish.name.clone());
                    added = true;
                }
            }
            Ok(_) => {
                error = Some(format!(
                    "AI found no foods in {}. Try Search or Quick Add.",
                    dish.name
                ))
            }
            Err(message) => error = Some(message),
        }
        let mut menu = MENU.write();
        if let Some(m) = menu.as_mut().filter(|m| m.generation == generation) {
            m.adding = None;
            m.add_error = error;
            if added {
                m.added.push(index);
            }
        }
    });
}

/// The Snap the menu panel on a place's page.
#[component]
pub(super) fn SnapTheMenu(place: Place, budget: super::eat_out::MealBudget) -> Element {
    let state = use_context::<AppState>();
    let id = place.id;
    let pick_photo = move |_| {
        spawn(async move {
            let Ok(picked) = document::eval(PICK_MENU_JS).await else {
                return;
            };
            if let (Some(photo), Some(thumb)) = (picked["photo"].as_str(), picked["thumb"].as_str())
            {
                let (photo, thumb) = (photo.to_string(), thumb.to_string());
                update(id, |m| {
                    if m.photos.len() < MAX_PHOTOS {
                        m.photos.push(photo);
                        m.thumbs.push(thumb);
                    }
                    m.phase = Phase::Photos;
                });
            }
        });
    };
    let intro = rsx! {
        h3 { class: "section-title", "Snap the menu" }
        p { class: "muted small",
            "Small places don't have to publish kilojoules. Photograph the menu, or screenshot it online, and AI suggests what fits your day."
        }
    };
    if !ai::ready() {
        return rsx! {
            div { class: "menu-snap",
                {intro}
                button {
                    class: "primary",
                    onclick: move |_| {
                        state.hide_plate();
                        navigator().push(Route::MoreSection { section: "ai".into() });
                    },
                    "Set up AI to read menus"
                }
            }
        };
    }
    let menu = MENU.read().clone().filter(|m| m.place == id);
    let Some(menu) = menu.filter(|m| m.phase != Phase::Photos || !m.photos.is_empty()) else {
        return rsx! {
            div { class: "menu-snap",
                {intro}
                button { class: "primary", onclick: pick_photo, "Snap the menu" }
            }
        };
    };
    let count = menu.thumbs.len();
    let photos = rsx! {
        div { class: "menu-photos",
            for (i , thumb) in menu.thumbs.iter().enumerate() {
                img { key: "{i}", src: "{thumb}", alt: "Menu photo {i + 1}" }
            }
        }
    };
    let start_over = move |_| *MENU.write() = Some(MenuRead::new(id));
    match menu.phase {
        Phase::Photos => rsx! {
            div { class: "menu-snap",
                h3 { class: "section-title", "Snap the menu" }
                {photos}
                p { class: "muted small",
                    if count < MAX_PHOTOS {
                        "Add another photo if the menu goes on, then read it. Only your AI service sees the photos."
                    } else {
                        "Only your AI service sees the photos."
                    }
                }
                div { class: "button-row",
                    button { class: "primary", onclick: move |_| read(id), "Read the menu" }
                    if count < MAX_PHOTOS {
                        button { onclick: pick_photo, "Add a photo" }
                    }
                    button { class: "link-btn", onclick: start_over, "Start again" }
                }
            }
        },
        Phase::Reading => rsx! {
            div { class: "menu-snap",
                h3 { class: "section-title", "Snap the menu" }
                {photos}
                super::ai_log::Analysing {
                    steps: ["Reading the menu", "Picking out each dish", "Estimating each dish"],
                    announce: "Reading the menu",
                    note: "This can take a few seconds.",
                }
            }
        },
        Phase::Failed(message) => rsx! {
            div { class: "menu-snap",
                h3 { class: "section-title", "Snap the menu" }
                {photos}
                p { class: "error", role: "alert", "{message}" }
                div { class: "button-row",
                    button { class: "primary", onclick: move |_| read(id), "Try again" }
                    button { class: "link-btn", onclick: start_over, "Start again" }
                }
            }
        },
        Phase::Read(Menu { dishes, cut_short }) => {
            let (suggestions, rest) = ranked(&dishes, budget.kcal_left(), budget.target.kcal);
            let (energy, energy_status) = amount_status(budget.energy_after(0.0));
            let (protein, protein_status) = amount_status(budget.protein_after(0.0));
            let why = super::eat_out::why_text(&suggestions, budget);
            let picks: Vec<Pick> = suggestions.picks().to_vec();
            rsx! {
                div { class: "menu-snap",
                    {photos}
                    h3 { class: "section-title", "Best for your day" }
                    p { class: "muted small",
                        {plural(dishes.len(), "dish", "dishes")}
                        " read from "
                        {plural(count, "photo", "photos")}
                        ". {energy} {prefs::energy_symbol()} {energy_status} · {protein} g protein {protein_status}."
                    }
                    if cut_short {
                        p { class: "muted small",
                            "The answer was cut short, so dishes further down the menu may be missing. Try a photo of that part on its own."
                        }
                    }
                    if picks.is_empty() {
                        p { class: "muted small",
                            "None of them is a meal. The dishes read are below."
                        }
                    } else {
                        ul { class: "results",
                            for pick in picks {
                                DishRow {
                                    key: "{pick.index}",
                                    place: place.clone(),
                                    index: pick.index,
                                    dish: dishes[pick.index].clone(),
                                    adding: menu.adding,
                                    added: menu.added.contains(&pick.index),
                                }
                            }
                        }
                        p { class: "muted small", "{why}" }
                    }
                    if let Some(error) = &menu.add_error {
                        p { class: "error", role: "alert", "{error}" }
                    }
                    if !rest.is_empty() {
                        details { class: "menu-rest",
                            summary { {plural(rest.len(), "more dish", "more dishes")} }
                            ul { class: "results",
                                for i in rest {
                                    DishRow {
                                        key: "{i}",
                                        place: place.clone(),
                                        index: i,
                                        dish: dishes[i].clone(),
                                        adding: menu.adding,
                                        added: menu.added.contains(&i),
                                    }
                                }
                            }
                        }
                    }
                    p { class: "muted small",
                        "These are AI estimates from the menu's words, not the restaurant's figures, and restaurant meals often come out bigger than they sound. Put on plate estimates the dish again, so you can check it before logging."
                    }
                    button {
                        class: "link-btn",
                        disabled: menu.adding.is_some(),
                        onclick: start_over,
                        "Snap another menu"
                    }
                }
            }
        }
    }
}

/// A dish read from the menu, with its estimates and Put on plate.
#[component]
fn DishRow(place: Place, index: usize, dish: Dish, adding: Option<usize>, added: bool) -> Element {
    let state = use_context::<AppState>();
    let figures = format!(
        "{} · about {:.0} g protein",
        about_energy(dish.kcal),
        dish.protein_g
    );
    let name = dish.name.clone();
    let (label, spoken) = if adding == Some(index) {
        ("Adding…", format!("Adding {name} to the plate"))
    } else if added {
        ("On plate", format!("{name} is on the plate"))
    } else {
        ("Put on plate", format!("Put {name} on the plate"))
    };
    rsx! {
        li { class: "result menu-dish",
            div { class: "result-main",
                div { class: "entry-name", "{dish.name}" }
                div { class: "entry-sub", "{figures}" }
                if !dish.description.is_empty() {
                    div { class: "entry-origin menu-dish-desc", "{dish.description}" }
                }
            }
            button {
                class: "chip",
                disabled: adding.is_some() || added,
                aria_label: "{spoken}",
                onclick: move |_| put_on_plate(state, place.clone(), index, dish.clone()),
                "{label}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dish(name: &str, course: &str, kcal: f64, protein_g: f64) -> Dish {
        Dish {
            name: name.into(),
            description: String::new(),
            course: course.into(),
            kcal,
            protein_g,
            fat_g: 0.0,
            carbs_g: 0.0,
        }
    }

    #[test]
    fn dishes_are_ranked_like_a_chain_menu() {
        let dishes = [
            dish("Edamame", "side", 160.0, 14.0),
            dish("Chicken poke bowl", "main", 560.0, 42.0),
            dish("Green curry", "main", 830.0, 24.0),
            dish("Salmon don", "main", 720.0, 36.0),
            dish("Soft serve", "dessert", 260.0, 6.0),
        ];
        let (suggestions, rest) = ranked(&dishes, 1_500.0, 2_000.0);
        assert!(matches!(suggestions, Suggestions::Fits(_)));
        // Mains that fit an 800 kcal meal, most protein per calorie first;
        // the curry is over it.
        let picked: Vec<usize> = suggestions.picks().iter().map(|p| p.index).collect();
        assert_eq!(picked, [1, 3]);
        assert_eq!(rest, [0, 2, 4]);
        // Nothing left today: the lightest mains.
        let (suggestions, _) = ranked(&dishes, 0.0, 2_000.0);
        assert!(matches!(suggestions, Suggestions::Lightest(_)));
        assert_eq!(suggestions.picks()[0].index, 1);
        // No mains at all: nothing suggested, everything in the rest.
        let (suggestions, rest) = ranked(&dishes[4..], 1_500.0, 2_000.0);
        assert!(suggestions.picks().is_empty());
        assert_eq!(rest, [0]);
    }

    #[test]
    fn a_new_place_starts_a_new_menu() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::ROOT, || {
            update(1, |m| m.thumbs.push("data:image/jpeg;base64,AAAA".into()));
            update(1, |m| m.thumbs.push("data:image/jpeg;base64,BBBB".into()));
            assert_eq!(MENU.peek().as_ref().unwrap().thumbs.len(), 2);
            update(2, |_| {});
            let menu = MENU.peek().clone().unwrap();
            assert_eq!((menu.place, menu.thumbs.len()), (2, 0));
            assert_eq!(about_energy(644.0), "about 640 kcal");
            // Starting again gives the menu a new generation, so an answer
            // for the old one is ignored.
            let old = MENU.peek().as_ref().unwrap().generation;
            update(2, |m| *m = MenuRead::new(2));
            assert_ne!(MENU.peek().as_ref().unwrap().generation, old);
            assert_eq!(plural(1, "dish", "dishes"), "1 dish");
            assert_eq!(plural(4, "more dish", "more dishes"), "4 more dishes");
        });
    }
}
