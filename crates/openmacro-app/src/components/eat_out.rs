//! The logging sheet's Eat out tab: fast-food chains, each one's menu, and
//! what to order there to fit the rest of the day. *Near me* lists the
//! places to eat around the user, with chain branches opening their menu
//! (see docs/EAT_OUT_NEAR_ME.md).

use dioxus::prelude::*;
use openmacro_core::eat_out::{Pick, Suggestions, suggest};
use openmacro_core::food::{Amount, Food};
use openmacro_core::places::{Nearby, distance_text, walk_minutes};

use super::Icon;
use super::logger::{ResultSection, amount_summary};
use super::near_map::{NearMap, Pin};
use crate::back::use_back_handler;
use crate::eat_out::{self, Chain, MenuItem, Part};
use crate::food_search::{EAT_OUT_SOURCE, FoundFood};
use crate::foods::plate_item;
use crate::places::{self, NEAR_ME, Origin, PlacesDatabase};
use crate::prefs;
use crate::state::AppState;

/// Suggestions shown above a menu.
const SUGGESTED: usize = 3;

/// `chain` is the open chain's id, kept by the sheet so a menu stays open
/// while one of its items is looked at.
#[component]
pub fn EatOutTab(
    chain: Signal<Option<String>>,
    kcal_left: f64,
    kcal_target: f64,
    hour: u32,
    on_select: EventHandler<Food>,
) -> Element {
    let mut chain = chain;
    let near = NEAR_ME();
    // A chain's menu, from the chain list or a branch near you.
    if let Some(open) = chain().as_deref().and_then(eat_out::chain) {
        let place = near
            .place
            .filter(|n| n.place.chain.as_deref() == Some(open.id.as_str()));
        return rsx! {
            Menu {
                id: open.id.clone(),
                kcal_left,
                kcal_target,
                hour,
                place,
                on_back: move |_| {
                    chain.set(None);
                    NEAR_ME.write().place = None;
                },
                on_select,
            }
        };
    }
    rsx! {
        div { class: "segmented even eat-out-mode",
            button {
                class: if !near.open { "active" },
                onclick: move |_| NEAR_ME.write().open = false,
                "Chains"
            }
            button {
                class: if near.open { "active" },
                onclick: move |_| NEAR_ME.write().open = true,
                "Near me"
            }
        }
        if near.open {
            NearMe { chain, kcal_left, kcal_target, hour }
        } else {
            p { class: "muted pad",
                "Pick a chain to see its Australian menu, with suggestions that fit the rest of your day."
            }
            ul { class: "results",
                for c in eat_out::chains() {
                    li { key: "{c.id}", class: "result",
                        button {
                            class: "result-main",
                            onclick: move |_| {
                                // Not opened from a branch, so no branch header.
                                NEAR_ME.write().place = None;
                                chain.set(Some(c.id.clone()));
                            },
                            div { class: "entry-name", "{c.name}" }
                            div { class: "entry-sub", "{c.items.len()} items" }
                        }
                    }
                }
            }
        }
    }
}

/// The energy leaving `part` off saves: "146 kcal", or "about 90 kcal" when
/// it's estimated rather than the chain's own figure.
pub fn saving(part: &Part) -> String {
    if part.published {
        prefs::energy_text(part.kcal())
    } else {
        format!(
            "about {}",
            prefs::energy_text((part.kcal() / 10.0).round() * 10.0)
        )
    }
}

/// Leaving off less than this isn't worth a tip.
const TIP_KCAL: f64 = 40.0;

/// "Ask for no mayo to save 146 kcal", for the part that saves the most.
fn tip(item: &MenuItem) -> Option<String> {
    let part = item.parts.first().filter(|p| p.kcal() >= TIP_KCAL)?;
    Some(format!("Ask for no {} to save {}", part.name, saving(part)))
}

fn found(item: &MenuItem) -> FoundFood {
    FoundFood {
        food: item.food.clone(),
        source: EAT_OUT_SOURCE,
    }
}

/// A chain's menu. `place` is the branch it was opened from, if any.
#[component]
fn Menu(
    id: String,
    kcal_left: f64,
    kcal_target: f64,
    hour: u32,
    place: Option<Nearby>,
    on_back: EventHandler<()>,
    on_select: EventHandler<Food>,
) -> Element {
    // Back goes to the chain list (or the places near you) rather than
    // closing the sheet.
    use_back_handler(move |_| on_back.call(()));
    let Some(chain) = eat_out::chain(&id) else {
        return rsx! {};
    };
    let suggestions = suggest(&chain.choices(hour), kcal_left, kcal_target, SUGGESTED);
    let left = prefs::energy_text(kcal_left.max(0.0));
    let why = match &suggestions {
        Suggestions::Fits(_) => {
            format!(
                "Meal-sized picks that fit the {left} you have left today, with the most protein for their calories."
            )
        }
        Suggestions::Lightest(_) if kcal_left > 0.0 => {
            format!(
                "Nothing here is meal-sized for the {left} you have left today, so these are the lightest."
            )
        }
        Suggestions::Lightest(_) => {
            "You've reached today's target, so these are the lightest.".to_string()
        }
    };
    let picks = suggestions.picks().to_vec();
    rsx! {
        button { class: "link-btn", onclick: move |_| on_back.call(()),
            Icon { name: "left" }
            if place.is_some() {
                "Places nearby"
            } else {
                "All chains"
            }
        }
        h2 { class: "detail-title", "{chain.name}" }
        if let Some(near) = place {
            PlaceInfo { near }
        }
        if !picks.is_empty() {
            Suggested { key: "suggested-{chain.id}", chain: chain.id.clone(), picks, on_select }
            p { class: "muted small", "{why}" }
        }
        for (category , items) in chain.sections() {
            ResultSection {
                key: "{chain.id}-{category}",
                title: category,
                foods: items.into_iter().map(found).collect::<Vec<_>>(),
                on_select,
            }
        }
        p { class: "muted small pad",
            "Nutrition from "
            a { href: "{chain.source.url}", target: "_blank", {chain.source_line()} }
            ". Recipes change, so treat it as a guide."
        }
    }
}

/// The suggested orders, each at its count: a pizza as several slices.
#[component]
fn Suggested(chain: String, picks: Vec<Pick>, on_select: EventHandler<Food>) -> Element {
    let state = use_context::<AppState>();
    let Some(chain): Option<&Chain> = eat_out::chain(&chain) else {
        return rsx! {};
    };
    rsx! {
        h3 { class: "section-title result-section", "Suggested for you" }
        ul { class: "results",
            for pick in picks {
                {
                    let item = &chain.items[pick.index];
                    let food = item.food.clone();
                    let amount = Amount::Servings {
                        index: 0,
                        count: f64::from(pick.count),
                    };
                    let (open, add) = (food.clone(), food.clone());
                    let tip = tip(item);
                    rsx! {
                        li { key: "{food.id}", class: "result",
                            button { class: "result-main", onclick: move |_| on_select.call(open.clone()),
                                div { class: "entry-name", "{food.name}" }
                                div { class: "entry-sub", {amount_summary(&food, amount)} }
                                if let Some(tip) = tip {
                                    div { class: "entry-tip", "{tip}" }
                                }
                                div { class: "entry-origin", "{chain.name} · {EAT_OUT_SOURCE}" }
                            }
                            button {
                                class: "icon-btn add",
                                aria_label: "Add {food.name} to plate",
                                onclick: move |_| {
                                    if let Some(item) = plate_item(&add, amount) {
                                        state.add_to_plate(item);
                                    }
                                },
                                Icon { name: "plus" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Most places shown in the Near me list.
const NEAR_LIMIT: usize = 60;

/// Places to eat near the user: where to look from first, then the list,
/// or a place without a menu that was opened from it.
#[component]
fn NearMe(chain: Signal<Option<String>>, kcal_left: f64, kcal_target: f64, hour: u32) -> Element {
    let near = NEAR_ME();
    // A chain branch is shown through its chain's menu (`EatOutTab`). The
    // sheet forgets the open menu when it closes, so a branch kept from
    // before falls back to the list rather than showing as a place with no
    // menu.
    if let Some(open) = near.place.filter(|n| n.place.chain.is_none()) {
        return rsx! {
            PlaceDetail { near: open }
        };
    }
    match near.origin {
        None => rsx! {
            ChooseOrigin {}
        },
        Some(origin) => rsx! {
            PlaceList { origin, chain, kcal_left, kcal_target, hour }
        },
    }
}

/// Asks where to look from: the device's location, or a suburb.
#[component]
fn ChooseOrigin() -> Element {
    let db = use_context::<Resource<Option<PlacesDatabase>>>();
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut query = use_signal(String::new);
    let found = {
        let guard = db.read();
        places::suburbs(guard.as_ref().and_then(Option::as_ref), &query(), 6)
    };
    let locate = move |_| {
        busy.set(true);
        problem.set(None);
        spawn(async move {
            match places::current_position().await {
                Ok((lat, lon)) => {
                    NEAR_ME.write().origin = Some(Origin {
                        lat,
                        lon,
                        label: "you".into(),
                    });
                }
                Err(e) => problem.set(Some(e.message())),
            }
            busy.set(false);
        });
    };
    rsx! {
        h3 { class: "section-title", "Find food near you" }
        p { class: "muted small",
            "See places to eat nearby, and what to order at the chains whose nutrition OpenMacro has."
        }
        p { class: "muted small",
            "Your location stays on this phone: places are looked up in a file that comes with the app. Only the map's pictures load from the internet."
        }
        button { class: "primary wide", disabled: busy(), onclick: locate,
            if busy() {
                "Finding where you are…"
            } else {
                "Use my location"
            }
        }
        if let Some(problem) = problem() {
            p { class: "muted small", "{problem}" }
        }
        label { class: "field near-suburb",
            span { "Or choose a suburb" }
            input {
                r#type: "search",
                placeholder: "Suburb",
                value: query(),
                oninput: move |e| query.set(e.value()),
            }
        }
        ul { class: "results",
            for suburb in found {
                li { key: "{suburb.label()}", class: "result",
                    button {
                        class: "result-main",
                        onclick: {
                            let suburb = suburb.clone();
                            move |_| {
                                NEAR_ME.write().origin = Some(Origin {
                                    lat: suburb.lat,
                                    lon: suburb.lon,
                                    label: suburb.label(),
                                });
                            }
                        },
                        div { class: "entry-name", "{suburb.name}" }
                        div { class: "entry-sub", {[suburb.state.clone(), suburb.postcode.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ")} }
                    }
                }
            }
        }
    }
}

/// The order a chain's menu suggests for the rest of the day.
struct BestPick {
    name: String,
    kcal: f64,
    /// It fits what's left; otherwise it's the lightest main.
    fits: bool,
}

fn best_pick(chain_id: &str, kcal_left: f64, kcal_target: f64, hour: u32) -> Option<BestPick> {
    let chain = eat_out::chain(chain_id)?;
    let suggestions = suggest(&chain.choices(hour), kcal_left, kcal_target, 1);
    let pick = suggestions.picks().first()?;
    let item = chain.items.get(pick.index)?;
    Some(BestPick {
        name: if pick.count > 1 {
            format!("{} × {}", pick.count, item.food.name)
        } else {
            item.food.name.clone()
        },
        kcal: item.kcal() * f64::from(pick.count),
        fits: matches!(suggestions, Suggestions::Fits(_)),
    })
}

/// "Fits your day: HotBird, 402 kcal", or the lightest main when nothing fits.
fn best_fit(chain_id: &str, kcal_left: f64, kcal_target: f64, hour: u32) -> Option<String> {
    let pick = best_pick(chain_id, kcal_left, kcal_target, hour)?;
    let kcal = prefs::energy_text(pick.kcal);
    Some(if pick.fits {
        format!("Fits your day: {}, {kcal}", pick.name)
    } else {
        format!("Lightest: {}, {kcal}", pick.name)
    })
}

/// A place's pin on the map: chain branches show the chain and their best
/// pick's energy, "Grill'd · 402".
fn pin(near: &Nearby, kcal_left: f64, kcal_target: f64, hour: u32) -> Pin {
    let label = near.place.chain.as_deref().and_then(|id| {
        let chain = eat_out::chain(id)?;
        Some(match best_pick(id, kcal_left, kcal_target, hour) {
            Some(pick) => format!("{} · {}", chain.name, prefs::energy(pick.kcal)),
            None => chain.name.clone(),
        })
    });
    Pin {
        id: near.place.id,
        name: near.place.name.clone(),
        lat: near.place.lat,
        lon: near.place.lon,
        label,
    }
}

/// Opens a place from the list or the map: a chain branch opens its chain's
/// menu, other places their details.
fn open_place(near: &Nearby, mut chain: Signal<Option<String>>) {
    let id = near.place.chain.clone();
    NEAR_ME.write().place = Some(near.clone());
    if id.is_some() {
        chain.set(id);
    }
}

/// The places near `origin`, nearest first.
#[component]
fn PlaceList(
    origin: Origin,
    chain: Signal<Option<String>>,
    kcal_left: f64,
    kcal_target: f64,
    hour: u32,
) -> Element {
    let db = use_context::<Resource<Option<PlacesDatabase>>>();
    let (radius, found) = {
        let guard = db.read();
        places::nearby(
            guard.as_ref().and_then(Option::as_ref),
            origin.lat,
            origin.lon,
        )
    };
    let only = NEAR_ME().only_nutrition;
    let shown: Vec<Nearby> = found
        .into_iter()
        .filter(|n| !only || n.place.chain.is_some())
        .take(NEAR_LIMIT)
        .collect();
    let km = radius / 1000.0;
    let pins: Vec<Pin> = shown
        .iter()
        .map(|n| pin(n, kcal_left, kcal_target, hour))
        .collect();
    let on_map = shown.clone();
    rsx! {
        div { class: "near-head",
            div { class: "entry-name", "Near {origin.label}" }
            button {
                class: "link-btn",
                onclick: move |_| NEAR_ME.write().origin = None,
                "Change"
            }
        }
        div { class: "chip-row",
            button {
                class: if only { "chip active" } else { "chip" },
                aria_pressed: "{only}",
                onclick: move |_| {
                    let mut near = NEAR_ME.write();
                    near.only_nutrition = !near.only_nutrition;
                },
                "Has nutrition"
            }
        }
        NearMap {
            lat: origin.lat,
            lon: origin.lon,
            you: origin.label == "you",
            pins,
            on_pick: move |id: i64| {
                if let Some(near) = on_map.iter().find(|n| n.place.id == id) {
                    open_place(near, chain);
                }
            },
        }
        if shown.is_empty() {
            p { class: "muted pad",
                if only {
                    "No chains with nutrition within {km} km."
                } else {
                    "No places to eat found within {km} km."
                }
            }
        }
        ul { class: "results",
            for near in shown {
                {
                    let tip = near
                        .place
                        .chain
                        .as_deref()
                        .and_then(|c| best_fit(c, kcal_left, kcal_target, hour));
                    let sub = format!("{} · {}", near.place.kind, distance_text(near.metres));
                    rsx! {
                        li { key: "{near.place.id}", class: "result",
                            button {
                                class: "result-main",
                                onclick: {
                                    let near = near.clone();
                                    move |_| open_place(&near, chain)
                                },
                                div { class: "entry-name", "{near.place.name}" }
                                div { class: "entry-sub", "{sub}" }
                                if let Some(tip) = tip {
                                    div { class: "entry-tip", "{tip}" }
                                } else {
                                    div { class: "entry-origin", "No nutrition published" }
                                }
                            }
                        }
                    }
                }
            }
        }
        p { class: "muted small pad",
            "Places within {km} km, from Overture Maps. Your location stays on this phone."
        }
    }
}

/// Where a place is, and buttons for directions and its website.
#[component]
fn PlaceInfo(near: Nearby) -> Element {
    let place = &near.place;
    let mut line = vec![
        place.kind.clone(),
        format!(
            "{}, about {} min walk",
            distance_text(near.metres),
            walk_minutes(near.metres)
        ),
    ];
    if let Some(suburb) = &place.suburb {
        line.push(suburb.clone());
    }
    rsx! {
        p { class: "place-meta", {line.join(" · ")} }
        div { class: "button-row place-actions",
            a {
                class: "button",
                href: places::directions_url(place),
                target: "_blank",
                "Directions"
            }
            if let Some(site) = place.website.clone() {
                a { class: "button", href: "{site}", target: "_blank", "Website" }
            }
        }
    }
}

/// A place whose menu OpenMacro doesn't have.
#[component]
fn PlaceDetail(near: Nearby) -> Element {
    let back = move || NEAR_ME.write().place = None;
    use_back_handler(move |_| back());
    rsx! {
        button { class: "link-btn", onclick: move |_| back(),
            Icon { name: "left" }
            "Places nearby"
        }
        h2 { class: "detail-title", "{near.place.name}" }
        PlaceInfo { near: near.clone() }
        p { class: "muted small",
            "This place doesn't publish its nutrition, so OpenMacro has no menu for it. You can still log what you eat there with Search, Quick Add or AI."
        }
    }
}
