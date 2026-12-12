//! The logging sheet's Eat out tab: fast-food chains, each one's menu, and
//! what to order there to fit the rest of the day. *Near me* lists the
//! places to eat around the user, with chain branches opening their menu
//! (see docs/EAT_OUT_NEAR_ME.md).

use chrono::Datelike;
use dioxus::prelude::*;
use openmacro_core::eat_out::{Pick, Suggestions, suggest};
use openmacro_core::food::{Amount, Food};
use openmacro_core::hours::Status;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::places::{Nearby, distance_text, walk_minutes};

use super::dashboard::energy;
use super::logger::{ResultSection, amount_summary};
use super::menu_snap::SnapTheMenu;
use super::near_map::{NearMap, Pin};
use super::{Icon, fmt0, food_icon, macro_tags};
use crate::back::use_back_handler;
use crate::cuisine_tips;
use crate::eat_out::{self, Chain, MenuItem, Part};
use crate::food_search::{EAT_OUT_SOURCE, FoundFood};
use crate::foods::plate_item;
use crate::near_filter::{self, Facts, Filter};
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
    protein_left: f64,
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
                protein_left,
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
            NearMe { chain, kcal_left, kcal_target, protein_left, hour }
        } else {
            p { class: "muted pad",
                "Pick a chain to see its Australian menu, with suggestions that fit the rest of your day."
            }
            ul { class: "results chain-list",
                for c in eat_out::chains() {
                    li { key: "{c.id}", class: "result",
                        button {
                            class: "result-main",
                            onclick: move |_| {
                                // Not opened from a branch, so no branch header.
                                NEAR_ME.write().place = None;
                                chain.set(Some(c.id.clone()));
                            },
                            {chain_art(c)}
                            div { class: "result-info",
                                div { class: "entry-name", "{c.name}" }
                                div { class: "entry-sub", "{c.items.len()} items" }
                            }
                            Icon { name: "right" }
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

/// "Skip mayo to save 146 kcal", for the part that saves the most.
fn tip(item: &MenuItem) -> Option<String> {
    let part = item.parts.first().filter(|p| p.kcal() >= TIP_KCAL)?;
    Some(format!("Skip {} to save {}", part.name, saving(part)))
}

fn found(item: &MenuItem) -> FoundFood {
    FoundFood {
        food: item.food.clone(),
        source: EAT_OUT_SOURCE,
    }
}

// Use the chain's own menu as the source of its illustration.
fn chain_art(chain: &Chain) -> Element {
    let kind = chain
        .items
        .iter()
        .find(|item| item.is_main(12))
        .or_else(|| chain.items.first())
        .map_or("", |item| item.category.as_str());
    place_art(kind)
}

fn place_art(kind: &str) -> Element {
    food_icon(match kind {
        "Drinks" => "juice",
        "Café" => "coffee",
        "Vegetarian" => "salad",
        "Chicken" => "chicken breast",
        other => other,
    })
}

/// A chain's menu. `place` is the branch it was opened from, if any.
#[component]
fn Menu(
    id: String,
    kcal_left: f64,
    kcal_target: f64,
    protein_left: f64,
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
    let why = why_text(&suggestions, kcal_left);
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
        div { class: "chain-heading",
            {chain_art(chain)}
            h2 { class: "detail-title", "{chain.name}" }
            if let Some(near) = place {
                PlaceInfo { near }
            }
        }
        if !picks.is_empty() {
            Suggested { key: "suggested-{chain.id}", chain: chain.id.clone(), picks, kcal_left, kcal_target, protein_left, on_select }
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

/// Why these suggestions: they fit, or they're the lightest.
pub(super) fn why_text(suggestions: &Suggestions, kcal_left: f64) -> String {
    let left = prefs::energy_text(kcal_left.max(0.0));
    match suggestions {
        Suggestions::Fits(_) => format!(
            "Meal-sized picks that fit the {left} you have left, with the most protein for their calories."
        ),
        Suggestions::Lightest(_) if kcal_left > 0.0 => format!(
            "Nothing here is meal-sized for the {left} you have left, so these are the lightest."
        ),
        Suggestions::Lightest(_) => {
            "You've reached your target, so these are the lightest.".to_string()
        }
    }
}

/// The preview and action use the same amount, including a multi-slice meal.
fn pick_amount(pick: Pick) -> Amount {
    Amount::Servings {
        index: 0,
        count: f64::from(pick.count),
    }
}

#[component]
fn Suggested(
    chain: String,
    picks: Vec<Pick>,
    kcal_left: f64,
    kcal_target: f64,
    protein_left: f64,
    on_select: EventHandler<Food>,
) -> Element {
    let state = use_context::<AppState>();
    let mut selected = use_signal(|| None::<Pick>);
    let Some(chain) = eat_out::chain(&chain) else {
        return rsx! {};
    };
    // A change to the plate or hour can change both picks and counts.
    let Some(current) = selected()
        .filter(|p| picks.contains(p))
        .or_else(|| picks.first().copied())
    else {
        return rsx! {};
    };
    let food = &chain.items[current.index].food;
    let Some(serving) = plate_item(food, pick_amount(current)) else {
        return rsx! {};
    };
    let kcal = serving.nutrients.get_or_zero(Nutrient::Energy);
    let remaining = kcal_left - kcal;
    let protein = protein_left - serving.nutrients.get_or_zero(Nutrient::Protein);
    let before = (kcal_target - kcal_left).max(0.0);
    let scale = kcal_target.max(before + kcal).max(1.0);
    let eaten_width = 100.0 * before / scale;
    let dish_width = 100.0 * kcal / scale;
    let staged = !state.plate.read().items.is_empty();
    let instant = !staged && state.recipe_edit.read().is_none();
    let action = if instant { "Log" } else { "Add to plate" };
    let count = if current.count > 1 {
        format!("{} × ", current.count)
    } else {
        String::new()
    };
    rsx! {
        section { class: "order-preview",
            div { class: "meal-budget", aria_live: "polite", aria_atomic: "true",
                div { class: "meal-caption", "After {current.count} × {food.name}" }
                div { class: "meal-numbers",
                    span {
                        b { {energy(remaining.abs())} }
                        " " {prefs::energy_symbol()}
                        if remaining < 0.0 { " over" } else { " left" }
                    }
                    span {
                        b { class: "macro-tag protein", {fmt0(protein.abs())} " g" }
                        if protein < 0.0 { " protein over" } else { " protein left" }
                    }
                }
                div { class: "meal-meter", aria_hidden: "true",
                    span { width: "{eaten_width}%" }
                    span { width: "{dish_width}%" }
                }
                div { class: "meal-legend",
                    span { {energy(before)} if staged { " incl. plate" } else { " eaten" } }
                    span { "+" {prefs::energy_text(kcal)} }
                    span { {energy(kcal_target)} " target" }
                }
            }
            h3 { class: "section-title result-section", "Suggested for you" }
            p { class: "muted small",
                "Tap a dish to preview it. "
                if picks.iter().any(|p| p.count > 1) {
                    "Use + to start from one serving and adjust."
                } else {
                    "Use + to adjust portions."
                }
            }
            ul { class: "results order-list",
                for pick in picks {
                    {
                        let item = &chain.items[pick.index];
                        let food = &item.food;
                        let active = pick == current;
                        rsx! {
                            li { key: "{food.id}", class: "result",
                                button {
                                    class: "result-main",
                                    aria_pressed: "{active}",
                                    onclick: move |_| selected.set(Some(pick)),
                                    if item.category == "Sushi" || item.category == "Pizza" {
                                        {food_icon(&item.category)}
                                    } else {
                                        {food_icon(&food.name)}
                                    }
                                    div { class: "result-info",
                                        div { class: "entry-name",
                                            if pick.count > 1 { "{pick.count} × " }
                                            "{food.name}"
                                        }
                                        div { class: "entry-sub",
                                            if pick.count > 1 {
                                                if let Some(n) = food.nutrients_for(pick_amount(pick)) {
                                                    {prefs::energy_text(n.get_or_zero(Nutrient::Energy))} " · " {macro_tags(&n)}
                                                }
                                            } else {
                                                {amount_summary(food, pick_amount(pick))}
                                            }
                                        }
                                        if let Some(tip) = tip(item) {
                                            div { class: "entry-tip", "{tip}" }
                                        }
                                    }
                                }
                                button {
                                    class: "icon-btn add",
                                    aria_label: "Adjust portions for {food.name}, starting at one serving",
                                    onclick: move |_| on_select.call(food.clone()),
                                    Icon { name: "plus" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "meal-confirm",
                button {
                    class: "primary wide",
                    onclick: move |_| {
                        if instant { state.log_serving(serving.clone()); }
                        else { state.add_to_plate(serving.clone()); }
                    },
                    "{action} {count}{food.name} · " {prefs::energy_text(kcal)}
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
fn NearMe(
    chain: Signal<Option<String>>,
    kcal_left: f64,
    kcal_target: f64,
    protein_left: f64,
    hour: u32,
) -> Element {
    let near = NEAR_ME();
    // A chain branch is shown through its chain's menu (`EatOutTab`). The
    // sheet forgets the open menu when it closes, so a branch kept from
    // before falls back to the list rather than showing as a place with no
    // menu.
    if let Some(open) = near.place.filter(|n| n.place.chain.is_none()) {
        return rsx! {
            PlaceDetail { near: open, kcal_left, kcal_target, protein_left }
        };
    }
    match near.origin {
        None => rsx! {
            ChooseOrigin {}
        },
        Some(origin) => rsx! {
            PlaceList { origin, chain, kcal_left, kcal_target, protein_left, hour }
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
    let sample = matches!(db.read().as_ref(), Some(None));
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
        div { class: "find-food",
            if query.read().is_empty() {
                div { class: "area-art", aria_hidden: "true",
                    svg { "viewBox": "0 0 240 112", fill: "none",
                        path {
                            d: "M8 94 L40 23 L94 35 L145 13 L205 27 L232 93 L157 83 L95 103 Z",
                            fill: "var(--surface-2)",
                        }
                        path { d: "M12 93 L74 61 L100 71 L175 38 L217 54 M70 30 L102 99 M150 15 L159 81 M35 35 L70 52 L203 80", stroke: "var(--surface-3)", stroke_width: "5" }
                        path { d: "M44 69 C62 92 105 96 120 73 S161 43 197 49", stroke: "var(--accent)", stroke_width: "3", stroke_dasharray: "2 7", stroke_linecap: "round" }
                    }
                    {food_icon("Burger")}
                    Icon { name: "nearby" }
                    {food_icon("Salad")}
                }
                h2 { "Find food near you" }
                p { "See nearby places and preview how a meal fits your day at chains with nutrition data." }
            }
            if sample {
                div { class: "sample-area",
                    "This preview includes sample places in Melbourne."
                    button {
                        class: "link-btn",
                        onclick: move |_| {
                            if let Some(suburb) = places::suburbs(None, "Melbourne", 1).first() {
                                NEAR_ME.write().origin = Some(Origin {
                                    lat: suburb.lat, lon: suburb.lon, label: suburb.label(),
                                });
                            }
                        },
                        "Explore Melbourne" Icon { name: "right" }
                    }
                }
            }
            button { class: "primary wide", disabled: busy(), onclick: locate,
                if busy() { "Finding where you are…" } else { "Use my location" }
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
        if found.is_empty() && !query.read().trim().is_empty() {
            p { class: "muted small", "No matching suburb. Try another name." }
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
        p { class: "area-privacy muted small",
            "OpenMacro looks up places on this device. Map tiles load online for the area you view."
        }
    }
}

/// The order a chain's menu suggests for the rest of the day.
#[derive(Clone, PartialEq)]
struct BestPick {
    name: String,
    nutrients: NutrientProfile,
    /// It fits what's left; otherwise it's the lightest main.
    fits: bool,
}

impl BestPick {
    fn kcal(&self) -> f64 {
        self.nutrients.get_or_zero(Nutrient::Energy)
    }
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
        nutrients: item.food.nutrients_for(pick_amount(*pick))?,
        fits: matches!(suggestions, Suggestions::Fits(_)),
    })
}

/// A place's pin on the map: chain branches show the chain and their best
/// pick's energy, "Grill'd · 402 kcal".
fn pin(near: &Nearby, kcal_left: f64, kcal_target: f64, hour: u32) -> Pin {
    let label = near.place.chain.as_deref().and_then(|id| {
        let chain = eat_out::chain(id)?;
        Some(match best_pick(id, kcal_left, kcal_target, hour) {
            Some(pick) => format!("{} · {}", chain.name, prefs::energy_text(pick.kcal())),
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

/// A place in the list, with what it shows under its name.
#[derive(Clone, PartialEq)]
struct Row {
    near: Nearby,
    /// "Burgers · 450 m".
    sub: String,
    hours: Option<String>,
    /// What to order, or the dish a search found.
    tip: Option<BestPick>,
    open: bool,
}

/// Whether a place passes the chips and the search, and what its row says.
#[allow(clippy::too_many_arguments)]
fn row(
    near: Nearby,
    filters: &[Filter],
    words: &[String],
    now: chrono::NaiveDateTime,
    clock_24h: bool,
    kcal_left: f64,
    kcal_target: f64,
    hour: u32,
) -> Option<Row> {
    let place = &near.place;
    let chain = place.chain.as_deref().and_then(eat_out::chain);
    let pick = place
        .chain
        .as_deref()
        .and_then(|id| best_pick(id, kcal_left, kcal_target, hour));
    let status = near_filter::status(place, now);
    let facts = Facts {
        nutrition: chain.is_some(),
        protein_share: pick
            .as_ref()
            .filter(|p| p.kcal() > 0.0)
            .map(|p| p.nutrients.get_or_zero(Nutrient::Protein) * 4.0 / p.kcal()),
        chain_bowls: chain.is_some_and(|c| c.items.iter().any(|i| i.category == "Bowls & salads")),
        open: status.map(Status::is_open),
    };
    if !near_filter::passes(place, &facts, filters) {
        return None;
    }
    // A search finds a place by its name or kind, or a chain by a dish:
    // words not in the name or kind ("hotbird" in "grilld hotbird") must
    // all be in one of its dishes.
    let named = format!("{} {}", place.name, place.kind);
    let rest: Vec<String> = words
        .iter()
        .filter(|w| !near_filter::found_in(std::slice::from_ref(*w), &named))
        .cloned()
        .collect();
    let dish = if rest.is_empty() {
        None
    } else {
        let item = chain?
            .items
            .iter()
            .find(|i| near_filter::found_in(&rest, &i.food.name))?;
        Some(BestPick {
            name: item.food.name.clone(),
            nutrients: item.food.nutrients_for(item.food.default_amount())?,
            fits: item.kcal() <= kcal_left,
        })
    };
    let sub = format!("{} · {}", place.kind, distance_text(near.metres));
    let weekday = now.weekday().num_days_from_monday() as usize;
    Some(Row {
        near,
        sub,
        hours: status.map(|s| s.text(weekday, clock_24h)),
        tip: dish.or(pick),
        open: status.is_some_and(Status::is_open),
    })
}

/// The places near `origin`, nearest first.
#[component]
fn PlaceList(
    origin: Origin,
    chain: Signal<Option<String>>,
    kcal_left: f64,
    kcal_target: f64,
    protein_left: f64,
    hour: u32,
) -> Element {
    let mut locating = use_signal(|| None::<&'static str>);
    let db = use_context::<Resource<Option<PlacesDatabase>>>();
    let (radius, found) = {
        let guard = db.read();
        places::nearby(
            guard.as_ref().and_then(Option::as_ref),
            origin.lat,
            origin.lon,
        )
    };
    let state = NEAR_ME();
    let words = near_filter::words(&state.query);
    let now = chrono::Local::now().naive_local();
    let clock_24h = prefs::PREFS().clock_24h;
    // *Open now* only where enough of the places nearby have hours.
    let known = found
        .iter()
        .filter(|n| near_filter::status(&n.place, now).is_some())
        .count();
    let open_now = near_filter::open_now_useful(known, found.len());
    let filters: Vec<Filter> = state
        .filters
        .iter()
        .copied()
        .filter(|f| open_now || *f != Filter::OpenNow)
        .collect();
    let chips: Vec<Filter> = Filter::ALL
        .into_iter()
        .filter(|f| open_now || *f != Filter::OpenNow)
        .collect();
    let rows: Vec<Row> = found
        .into_iter()
        .filter_map(|n| {
            row(
                n,
                &filters,
                &words,
                now,
                clock_24h,
                kcal_left,
                kcal_target,
                hour,
            )
        })
        .take(NEAR_LIMIT)
        .collect();
    let km = radius / 1000.0;
    let pins: Vec<Pin> = rows
        .iter()
        .map(|r| pin(&r.near, kcal_left, kcal_target, hour))
        .collect();
    let on_map: Vec<Nearby> = rows.iter().map(|r| r.near.clone()).collect();
    let narrowed = !filters.is_empty() || !words.is_empty();
    // From your location, the map's button finds you again.
    let locate = (origin.label == "you").then_some(EventHandler::new(move |_| {
        locating.set(Some("Finding you…"));
        spawn(async move {
            match places::current_position().await {
                Ok((lat, lon)) => {
                    locating.set(None);
                    NEAR_ME.write().origin = Some(Origin {
                        lat,
                        lon,
                        label: "you".into(),
                    });
                }
                Err(e) => locating.set(Some(e.message())),
            }
        });
    }));
    rsx! {
        div { class: "near-head",
            div { class: "entry-name", "Near {origin.label}" }
            button {
                class: "link-btn",
                onclick: move |_| NEAR_ME.write().origin = None,
                "Change"
            }
        }
        p { class: "muted small near-left",
            if kcal_left > 0.0 {
                strong { {energy(kcal_left)} " " {prefs::energy_symbol()} }
                " and "
                strong { class: "macro-tag protein", {fmt0(protein_left.max(0.0))} " g protein" }
                " left"
            } else {
                "You've reached your target. Showing the lightest dishes."
            }
        }
        label { class: "near-search",
            span { class: "visually-hidden", "Search places or dishes" }
            Icon { name: "search" }
            input {
                r#type: "search",
                placeholder: "Search places or dishes",
                value: "{state.query}",
                oninput: move |e| NEAR_ME.write().query = e.value(),
            }
        }
        div { class: "chip-row near-chips",
            for filter in chips {
                {
                    let on = state.filters.contains(&filter);
                    rsx! {
                        button {
                            key: "{filter.label()}",
                            class: if on { "chip active" } else { "chip" },
                            aria_pressed: "{on}",
                            onclick: move |_| {
                                let mut near = NEAR_ME.write();
                                if let Some(i) = near.filters.iter().position(|f| *f == filter) {
                                    near.filters.remove(i);
                                } else {
                                    near.filters.push(filter);
                                }
                            },
                            "{filter.label()}"
                        }
                    }
                }
            }
        }
        if let Some(message) = locating() {
            p { class: "muted small", role: "status", "{message}" }
        }
        NearMap {
            lat: origin.lat,
            lon: origin.lon,
            you: origin.label == "you",
            pins,
            on_locate: locate,
            on_pick: move |id: i64| {
                if let Some(near) = on_map.iter().find(|n| n.place.id == id) {
                    open_place(near, chain);
                }
            },
        }
        if rows.is_empty() {
            p { class: "muted pad",
                if narrowed {
                    "Nothing within {km} km matches. Try fewer filters or another search."
                } else {
                    "No places to eat found within {km} km."
                }
            }
            if filters.contains(&Filter::OpenNow) {
                p { class: "muted small",
                    "Open now only shows places whose opening hours are known."
                }
            }
        }
        if !rows.is_empty() {
            h3 { class: "section-title result-section", "Places nearby" }
        }
        ul { class: "results nearby-list",
            for r in rows {
                li { key: "{r.near.place.id}", class: "result",
                    button {
                        class: "result-main",
                        onclick: {
                            let near = r.near.clone();
                            move |_| open_place(&near, chain)
                        },
                        {place_art(&r.near.place.kind)}
                        div { class: "result-info",
                            div { class: "entry-name", "{r.near.place.name}" }
                            div { class: "entry-sub",
                                "{r.sub}"
                                if let Some(hours) = r.hours {
                                    " · " span { class: if r.open { "place-open" }, "{hours}" }
                                }
                            }
                            if let Some(tip) = r.tip {
                                div { class: "near-dish",
                                    if !tip.fits && words.is_empty() { "Lightest · " }
                                    "{tip.name}"
                                }
                                div { class: "near-nutrients",
                                    b { {prefs::energy_text(tip.kcal())} }
                                    {macro_tags(&tip.nutrients)}
                                }
                            } else if r.near.place.chain.is_some() {
                                div { class: "entry-origin", "Nutrition published · See menu" }
                            } else {
                                div { class: "entry-origin", "No nutrition published. Snap the menu to get picks." }
                            }
                        }
                        Icon { name: "right" }
                    }
                }
            }
        }
        p { class: "muted small pad",
            "Places within {km} km, from Overture Maps; opening hours from OpenStreetMap where known. Your location isn't sent anywhere; the map loads pictures of the area shown."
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
    let now = chrono::Local::now().naive_local();
    let status = near_filter::status(place, now);
    let hours = status.map(|s| {
        s.text(
            now.weekday().num_days_from_monday() as usize,
            prefs::PREFS().clock_24h,
        )
    });
    rsx! {
        p { class: "place-meta", {line.join(" · ")} }
        if let Some(hours) = hours {
            p { class: "place-meta place-hours", class: if status.is_some_and(Status::is_open) { "place-open" }, "{hours}" }
        }
        div { class: "button-row place-actions",
            a {
                class: "button",
                href: places::directions_url(place),
                target: "_blank",
                Icon { name: "send" }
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
fn PlaceDetail(near: Nearby, kcal_left: f64, kcal_target: f64, protein_left: f64) -> Element {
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
        SnapTheMenu {
            place: near.place.clone(),
            kcal_left,
            kcal_target,
            protein_left,
        }
        if let Some(tips) = cuisine_tips::for_kind(&near.place.kind) {
            h3 { class: "section-title", "Ordering lighter" }
            ul { class: "order-tips",
                for tip in tips.tips.iter() {
                    li { key: "{tip}", "{tip}" }
                }
            }
            p { class: "muted small", "General tips for {tips.food}, not this place's menu." }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use openmacro_core::places::Place;

    use super::*;

    fn near(name: &str, kind: &str, chain: Option<&str>, hours: Option<&str>) -> Nearby {
        Nearby {
            place: Place {
                id: 1,
                name: name.into(),
                lat: -37.81,
                lon: 144.96,
                kind: kind.into(),
                chain: chain.map(Into::into),
                suburb: None,
                website: None,
                hours: hours.map(Into::into),
                vegetarian: false,
            },
            metres: 420.0,
        }
    }

    /// Runs `f` where the app's preferences (a global signal) can be read.
    fn with_prefs(f: impl FnOnce()) {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::ROOT, f);
    }

    #[test]
    fn multi_slice_preview_matches_the_logged_servings() {
        let chain = eat_out::chain("sushi-hub").unwrap();
        let choice = suggest(&chain.choices(12), 1_500.0, 2_000.0, 1);
        let pick = choice.picks()[0];
        let preview = best_pick("sushi-hub", 1_500.0, 2_000.0, 12).unwrap();
        assert!(pick.count > 1);
        assert!(preview.name.starts_with(&format!("{} × ", pick.count)));
        let dish = &chain.items[pick.index];
        let logged = plate_item(&dish.food, pick_amount(pick)).unwrap();
        assert_eq!(preview.nutrients, logged.nutrients);
        assert!((preview.kcal() - f64::from(pick.count) * dish.kcal()).abs() < 0.001);
    }

    #[test]
    fn rows_filter_search_and_show_hours() {
        with_prefs(|| {
            // Tuesday 1 December 2026, 12:30.
            let now = NaiveDate::from_ymd_opt(2026, 12, 1)
                .unwrap()
                .and_hms_opt(12, 30, 0)
                .unwrap();
            let row = |n: Nearby, filters: &[Filter], query: &str| {
                let words = near_filter::words(query);
                super::row(n, filters, &words, now, false, 1_500.0, 2_000.0, 12)
            };
            let cafe = near("Pause & Sip", "Café", None, Some("Mo-Fr 07:00-15:00"));
            let grilld = near("Grill'd Melbourne Central", "Burgers", Some("grilld"), None);

            let r = row(cafe.clone(), &[], "").unwrap();
            assert_eq!(r.sub, "Café · 420 m");
            assert_eq!(r.hours.as_deref(), Some("Open until 3 pm"));
            assert!(r.open);
            assert!(r.tip.is_none());
            assert!(row(cafe.clone(), &[Filter::OpenNow], "").is_some());
            assert!(row(cafe.clone(), &[Filter::Nutrition], "").is_none());
            assert!(row(cafe.clone(), &[], "sip").is_some());
            assert!(row(cafe, &[], "hotbird").is_none(), "no menu to search");

            let r = row(grilld.clone(), &[], "").unwrap();
            assert_eq!(r.sub, "Burgers · 420 m");
            let tip = r.tip.unwrap();
            assert!(tip.fits);
            assert!(tip.kcal() <= 1_500.0);
            assert!(tip.nutrients.get_or_zero(Nutrient::Protein) > 0.0);
            assert!(
                row(grilld.clone(), &[Filter::OpenNow], "").is_none(),
                "hours unknown"
            );
            // A dish on the menu: the row says which.
            let tip = row(grilld.clone(), &[], "hot bird").unwrap().tip.unwrap();
            assert!(tip.name.starts_with("HotBird"));
            // The chain's name and a dish together.
            let tip = row(grilld.clone(), &[], "grilld hotbird")
                .unwrap()
                .tip
                .unwrap();
            assert!(tip.name.starts_with("HotBird"));
            assert!(row(grilld.clone(), &[], "grilld sushi").is_none());
            assert!(row(grilld, &[Filter::Nutrition], "grilld").is_some());

            // A juice bar has nutrition but no meals to pick from.
            let boost = near(
                "Boost Juice",
                "Juice & smoothies",
                Some("boost-juice"),
                None,
            );
            let r = row(boost.clone(), &[Filter::Nutrition], "").unwrap();
            assert!(r.tip.is_none());
            assert!(r.near.place.chain.is_some());
            assert!(row(boost, &[Filter::HighProtein], "").is_none());
        });
    }
}
