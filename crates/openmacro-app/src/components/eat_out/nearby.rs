//! Meal discovery in the food logger. List, map and comparison share one
//! filtered set of portions and the logger owns the date, time and plate.

use dioxus::prelude::*;
use openmacro_core::places::{Nearby, distance_text, walk_minutes};

use super::compare::Compare;
use super::{Icon, LogDish, energy, fmt0, macro_tags, meal_art, place_art, portion};
use crate::back::use_back_handler;
use crate::components::near_map::{NearMap, Pin};
use crate::near_filter::{self, Filter};
use crate::nearby_meals::{self, Criteria, Dish, Row, Sort};
use crate::places::{self, NEAR_ME, Origin, PlacesDatabase};
use crate::prefs;
use crate::state::AppState;

#[derive(Clone, Copy, PartialEq)]
enum View {
    Meals,
    Map,
    Compare,
}

/// Owned by the logger so a trip into the keypad or a menu preserves
/// the user's selection. A fresh dashboard visit always opens Meals.
#[derive(Clone, Copy)]
pub(in crate::components) struct Session {
    view: Signal<View>,
    sort: Signal<Sort>,
    pair: Signal<Vec<i64>>,
    pub(in crate::components) changing_area: Signal<bool>,
}

pub(in crate::components) fn use_nearby_session() -> Session {
    let view = use_signal(|| View::Meals);
    let sort = use_signal(Sort::default);
    let pair = use_signal(Vec::new);
    let changing_area = use_signal(|| false);
    use_context_provider(|| Session {
        view,
        sort,
        pair,
        changing_area,
    })
}

impl Session {
    pub(super) fn set_origin(mut self, origin: Origin) {
        NEAR_ME.write().origin = Some(origin);
        self.pair.write().clear();
        self.changing_area.set(false);
    }

    fn clear(mut self) {
        let mut near = NEAR_ME.write();
        near.filters.clear();
        near.query.clear();
        self.pair.write().clear();
        self.sort.set(Sort::Fit);
    }
}

#[component]
pub(in crate::components) fn AreaButton(origin: Origin) -> Element {
    let mut session = use_context::<Session>();
    let label = if origin.label == "you" {
        "My location"
    } else {
        // Suburb names may contain spaces, and state and postcode are optional.
        let name = origin
            .label
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .trim_end();
        match name.rsplit_once(' ') {
            Some((area, "NSW" | "VIC" | "QLD" | "WA" | "SA" | "ACT" | "TAS" | "NT")) => area,
            _ => name,
        }
    };
    rsx! {
        button {
            class: "near-area",
            aria_label: "Change area, near {origin.label}",
            onclick: move |_| session.changing_area.set(true),
            Icon { name: "nearby" }
            span { "{label}" }
            Icon { name: "chevron-down" }
        }
    }
}

#[component]
pub(super) fn CancelArea() -> Element {
    let mut session = use_context::<Session>();
    use_back_handler(move |_| session.changing_area.set(false));
    rsx! {
        button { class: "link-btn", onclick: move |_| session.changing_area.set(false),
            Icon { name: "left" } "Keep current area"
        }
    }
}

#[component]
pub(super) fn PlaceList(
    origin: Origin,
    chain: Signal<Option<String>>,
    compact: bool,
    kcal_left: f64,
    kcal_target: f64,
    protein_left: f64,
    protein_target: f64,
    hour: u32,
    on_edit: EventHandler<Dish>,
) -> Element {
    let mut session = use_context::<Session>();
    let mut app = use_context::<AppState>();
    let view = (session.view)();
    let mut editing_filters = use_signal(|| false);
    let db = use_context::<Resource<Option<PlacesDatabase>>>();
    let (radius, found) = places::nearby(
        db.read().as_ref().and_then(Option::as_ref),
        origin.lat,
        origin.lon,
    );
    let state = NEAR_ME();
    let now = chrono::Local::now().naive_local();
    let known = found
        .iter()
        .filter(|n| near_filter::status(&n.place, now).is_some())
        .count();
    let hours = near_filter::open_now_useful(known, found.len());
    let filters: Vec<_> = state
        .filters
        .into_iter()
        .filter(|f| hours || *f != Filter::OpenNow)
        .collect();
    let narrowed = !filters.is_empty() || !state.query.is_empty();
    let sort = (session.sort)();
    let rows = nearby_meals::results(
        found,
        Criteria {
            filters: &filters,
            query: &state.query,
            sort,
            now,
            clock_24h: prefs::PREFS().clock_24h,
            kcal_left,
            kcal_target,
            protein_left,
            hour,
        },
    );
    let km = radius / 1000.0;
    let on_place = use_callback(move |near: Nearby| {
        let id = near.place.chain.clone();
        NEAR_ME.write().place = Some(near);
        chain.set(id);
    });
    let mut meals: Vec<_> = rows
        .iter()
        .filter(|row| row.dish.is_some())
        .cloned()
        .collect();
    // Promote the user's pick from the map or the first comparison column.
    if let Some(id) = session.pair.read().first()
        && let Some(i) = meals.iter().position(|r| r.near.place.id == *id)
    {
        meals[..=i].rotate_right(1);
    }
    let venues: Vec<_> = rows.iter().filter(|row| row.dish.is_none()).collect();
    let all_over = !meals.is_empty()
        && meals
            .iter()
            .all(|r| r.dish.as_ref().is_some_and(|d| d.kcal() > kcal_left));
    let active_count = filters.len()
        + usize::from(!state.query.trim().is_empty())
        + usize::from(sort != Sort::Fit);
    let heading = match view {
        View::Meals if meals.is_empty() => "Places nearby",
        View::Meals => "Meals nearby",
        View::Compare => "Compare",
        View::Map => "Nearby map",
    };
    rsx! {
        div { class: "near-hub",
            if !compact {
                div { class: "near-head", h2 { "Near me" } AreaButton { origin: origin.clone() } }
            }
            div { class: "near-budget",
                {dial(kcal_left, kcal_target, false)}
                {dial(protein_left, protein_target, true)}
            }
            if view != View::Compare {
                Controls { hours, filters: filters.clone(), query: state.query.clone(), sort }
            }
            div { class: "near-nav", class: if view == View::Compare { "pair-nav" },
                h2 { "{heading}" }
                if view == View::Compare {
                    button { class:"pair-filter",
                        aria_label: if editing_filters() { "Done editing search and filters" } else { "Search and filters, {active_count} applied" },
                        aria_expanded:"{editing_filters()}",
                        onclick:move |_| editing_filters.toggle(),
                        if editing_filters() {
                            Icon { name:"close" } "Done"
                        } else {
                            Icon { name:"sliders" }
                            "Filters"
                            if active_count > 0 { b { "{active_count}" } }
                        }
                    }
                }
                if view != View::Meals {
                    BackToMeals {}
                    button { onclick: move |_| session.view.set(View::Meals), Icon { name: "list" } "List" }
                }
                if view != View::Compare && !meals.is_empty() {
                    button { onclick: move |_| {
                        editing_filters.set(false);
                        session.view.set(View::Compare);
                    }, Icon { name: "swap" } "Compare" }
                }
                if view != View::Map && !rows.is_empty() {
                    button { onclick: move |_| session.view.set(View::Map), Icon { name: "map" } "Map" }
                }
            }
            if view == View::Compare && editing_filters() {
                Controls { hours, filters: filters.clone(), query: state.query, sort }
            }
            if all_over {
                p { class: "near-summary muted small", "These portions exceed your remaining energy. Tap a dish to adjust its portion." }
            }
            if rows.is_empty() {
                div { class: "near-empty", role: "status",
                    if narrowed {
                        p { "No matches within {km} km. Try another dish or remove a filter." }
                        button { onclick: move |_| session.clear(), "Clear search and filters" }
                    } else {
                        p { "No places found within {km} km." }
                        button { onclick: move |_| session.changing_area.set(true), "Change area" }
                    }
                }
            } else if view == View::Map {
                MealMap { origin, rows: rows.clone(), kcal_left, protein_left, on_edit, on_place }
            } else if view == View::Compare {
                if meals.is_empty() {
                    p { class: "muted small", "No meals with nutrition to compare. Check the list for places nearby." }
                    button { onclick: move |_| session.view.set(View::Meals), "Show places" }
                } else {
                    if meals.len() == 1 {
                        p { class: "muted small", "One meal matches. Widen your search to compare two." }
                    }
                    Compare { rows: meals, pair: session.pair, kcal_left, protein_left, on_edit, on_place }
                }
            } else {
                if filters.contains(&Filter::Vegetarian) {
                    p { class: "muted small", "These places offer vegetarian options. Check the menu for individual dishes." }
                }
                for (i, row) in meals.iter().enumerate() {
                    if let Some(dish) = row.dish.clone() {
                        MealCard {
                            key: "{row.near.place.id}", row: row.clone(), dish,
                            lead: i == 0, map: false, kcal_left, protein_left, on_edit, on_place,
                        }
                    }
                }
                if !venues.is_empty() && !meals.is_empty() {
                    h2 { class: "near-more", "More places" }
                }
                for row in venues {
                    Venue { key: "{row.near.place.id}", row: row.clone(), on_place }
                }
            }
            if compact {
                div { class: "near-links",
                    button { onclick: move |_| {
                        app.plate.write().start_tab = None;
                        NEAR_ME.write().open = false;
                    }, "Browse chains" }
                    button { onclick: move |_| app.plate.write().start_tab = None, "All logging tools" }
                }
            }
            p { class: "near-credit muted small",
                "Within {km} km · Walk times are estimates from straight-line distance. Places from Overture Maps, hours from OpenStreetMap where known. The map loads tiles online for the area shown."
            }
        }
    }
}

#[component]
fn BackToMeals() -> Element {
    let mut session = use_context::<Session>();
    use_back_handler(move |_| session.view.set(View::Meals));
    rsx! {}
}

fn dial(left: f64, target: f64, protein: bool) -> Element {
    let fraction = (1.0 - left / target.max(1.0)).clamp(0.0, 1.0);
    let angle = fraction * 360.0;
    let value = if protein { fmt0(left) } else { energy(left) };
    let (n, status) = amount_status(&value);
    let unit = if protein {
        "g protein"
    } else {
        prefs::energy_symbol()
    };
    rsx! {
        div { class: "near-dial", class: if protein { "near-protein" },
            svg { view_box: "0 0 44 44", "aria-hidden": "true", fill: "none",
                circle { cx: "22", cy: "22", r: "17", stroke: "currentColor", stroke_width: "5",
                    stroke_dasharray: "1.55 1.79", opacity: ".4" }
                if fraction > 0.0 {
                    circle { cx: "22", cy: "22", r: "17", stroke: "currentColor", stroke_width: "6",
                        stroke_linecap: "round", transform: "rotate(-90 22 22)",
                        stroke_dasharray: "{fraction * 106.814} 108" }
                    circle { cx: "22", cy: "5", r: "1.2", fill: "var(--ink)", transform: "rotate({angle} 22 22)" }
                }
            }
            div { strong { "{n}" } span { "{unit} {status}" } }
        }
    }
}

fn amount_status(value: &str) -> (&str, &'static str) {
    match value.strip_prefix('-') {
        Some(over) => (over, "over"),
        None => (value, "left"),
    }
}

#[component]
fn Controls(hours: bool, filters: Vec<Filter>, query: String, sort: Sort) -> Element {
    let mut expanded = use_signal(|| false);
    let mut session = use_context::<Session>();
    let sort_label = |order: Sort| {
        if order == Sort::Calories && prefs::energy_symbol() == "kJ" {
            "Least energy"
        } else {
            order.label()
        }
    };
    let label = sort_label(sort);
    rsx! {
        div { class: "near-search-row",
            label { class: "near-search",
                span { class: "visually-hidden", "Search places or dishes" }
                Icon { name: "search" }
                input {
                    r#type: "search", placeholder: "Search places or dishes", value: "{query}",
                    oninput: move |e| {
                        NEAR_ME.write().query = e.value();
                        session.pair.write().clear();
                    },
                }
            }
            button { class: "near-filters", aria_label: "All filters", aria_expanded: "{expanded()}",
                onclick: move |_| expanded.toggle(),
                Icon { name: "sliders" }
                if !filters.is_empty() { span { "{filters.len()}" } }
            }
        }
        div { class: "near-chips", class: if expanded() { "expanded" },
            label { class: "near-sort",
                "{label}" Icon { name: "chevron-down" }
                select { aria_label: "Sort meals",
                    onchange: move |e| {
                        if let Some(value) = Sort::ALL.into_iter().find(|v| v.label() == e.value()) {
                            session.sort.set(value);
                            session.pair.write().clear();
                        }
                    },
                    for value in Sort::ALL {
                        option { value: value.label(), selected: value == sort,
                            "{sort_label(value)}"
                        }
                    }
                }
            }
            for filter in Filter::ALL.into_iter().filter(|f| hours || *f != Filter::OpenNow) {
                button { key: "{filter.label()}", class: "chip", aria_label: filter.label(), aria_pressed: "{filters.contains(&filter)}",
                    onclick: move |_| {
                        let mut near = NEAR_ME.write();
                        if near.filters.contains(&filter) {
                            near.filters.retain(|f| *f != filter);
                        } else {
                            near.filters.push(filter);
                        }
                        session.pair.write().clear();
                    },
                    if filter == Filter::ShortWalk { "≤ 5 min" } else { "{filter.label()}" }
                }
            }
        }
        if expanded() {
            div { class: "near-explain",
                p { class: "muted small", "Best fit looks at your remaining energy, protein and walk. High protein means at least 25% of the meal’s energy comes from protein." }
                button { class: "link-btn", onclick: move |_| session.clear(), "Reset all" }
            }
        }
    }
}

/// The food and the restaurant are separate targets. The former starts at
/// the exact portion shown, while the latter opens the whole branch menu.
#[component]
fn MealCard(
    row: Row,
    dish: Dish,
    lead: bool,
    map: bool,
    kcal_left: f64,
    protein_left: f64,
    on_edit: EventHandler<Dish>,
    on_place: EventHandler<Nearby>,
) -> Element {
    let near = row.near;
    let walk = walk_minutes(near.metres);
    let kcal = energy(kcal_left - dish.kcal());
    let protein = fmt0(protein_left - dish.protein());
    let (remaining, status) = amount_status(&kcal);
    let (grams, protein_status) = amount_status(&protein);
    let brand = dish.food.brand.as_deref().unwrap_or(&near.place.name);
    let edit_dish = dish.clone();
    let action = move |_: MouseEvent| on_edit.call(edit_dish.clone());
    rsx! {
        article { class: "near-meal", class: if lead { "lead" }, class: if map { "mapped" },
            div { class: "near-main",
                button { class: "near-art", tabindex: "-1", aria_label: "Adjust portion of {dish.food.name}",
                    onclick: action.clone(), {meal_art(&dish)}
                }
                div { class: "near-copy",
                    button { class: "near-name", aria_label: "Adjust portion, {dish.food.name}, {portion(&dish)}",
                        onclick: action.clone(), "{dish.food.name}"
                    }
                    button { class: "near-venue", aria_label: "View menu, {near.place.name}",
                        onclick: {
                            let venue = near.clone();
                            move |_| on_place.call(venue.clone())
                        },
                        span {
                            if map { "{near.place.name}" } else { "{brand}" }
                            " · {walk} min walk"
                        }
                        Icon { name: "right" }
                    }
                    if let Some(hours) = row.hours {
                        span { class: "near-hours", class: if row.open { "place-open" }, "{hours}" }
                    }
                    button { class: "near-portion", onclick: action, {portion(&dish)} }
                    div { class: "near-values",
                        b { "{energy(dish.kcal())} {prefs::energy_symbol()}" }
                        {macro_tags(&dish.nutrients)}
                    }
                }
                if !lead { LogDish { dish: dish.clone() } }
            }
            if lead {
                div { class: "near-after",
                    div {
                        span { class: "near-caption", "After this meal" }
                        div { class: "near-balance",
                            span { b { "{remaining}" } " {prefs::energy_symbol()} {status}" }
                            span { b { "{grams}" } " g protein {protein_status}" }
                        }
                    }
                    if !map { LogDish { dish: dish.clone() } }
                }
                if map {
                    div { class: "near-route",
                        a { class: "button", href: places::directions_url(&near.place), target: "_blank",
                            Icon { name: "nearby" } "Directions"
                        }
                        LogDish { dish: dish.clone() }
                    }
                }
            }
        }
    }
}

#[component]
fn Venue(row: Row, on_place: EventHandler<Nearby>) -> Element {
    let near = row.near;
    let walk = walk_minutes(near.metres);
    let venue = near.clone();
    rsx! {
        button { class: "near-place", onclick: move |_| on_place.call(venue.clone()),
            {place_art(&near.place.kind)}
            span {
                strong { "{near.place.name}" }
                span { "{near.place.kind} · {walk} min walk" }
                if let Some(hours) = row.hours {
                    span { class: if row.open { "place-open" }, "{hours}" }
                }
                if near.place.chain.is_some() {
                    span { class: "near-menu-link", "View menu" }
                } else {
                    span { class: "near-menu-link", Icon { name: "ai" } "Snap the menu · AI estimate" }
                }
            }
            Icon { name: "right" }
        }
    }
}

#[component]
fn MealMap(
    origin: Origin,
    rows: Vec<Row>,
    kcal_left: f64,
    protein_left: f64,
    on_edit: EventHandler<Dish>,
    on_place: EventHandler<Nearby>,
) -> Element {
    let mut session = use_context::<Session>();
    let mut locating = use_signal(|| None::<&'static str>);
    let selected = session.pair.read().first().copied();
    let Some(current) = rows
        .iter()
        .find(|r| Some(r.near.place.id) == selected)
        .or_else(|| rows.first())
    else {
        return rsx! {};
    };
    let id = current.near.place.id;
    let pins = rows
        .iter()
        .map(|r| Pin {
            id: r.near.place.id,
            name: r.near.place.name.clone(),
            lat: r.near.place.lat,
            lon: r.near.place.lon,
            label: r.dish.as_ref().map(|d| prefs::energy_text(d.kcal())),
        })
        .collect::<Vec<_>>();
    let you = origin.label == "you";
    let locate = use_callback(move |_| {
        locating.set(Some("Finding you…"));
        spawn(async move {
            match places::current_position().await {
                Ok((lat, lon)) => {
                    locating.set(None);
                    session.set_origin(Origin {
                        lat,
                        lon,
                        label: "you".into(),
                    });
                }
                Err(e) => locating.set(Some(e.message())),
            }
        });
    });
    let locate = you.then_some(locate);
    let mut select = move |id| {
        let mut pair = session.pair.write();
        pair.retain(|i| *i != id);
        pair.insert(0, id);
        pair.truncate(2);
    };
    rsx! {
        if let Some(message) = locating() {
            p { class: "muted small", role: "status", "{message}" }
        }
        NearMap { lat: origin.lat, lon: origin.lon, you, pins, selected: Some(id), on_locate: locate, on_pick: select }
        div { class: "near-drawer", aria_live: "polite",
            if let Some(dish) = current.dish.clone() {
                MealCard { row: current.clone(), dish, lead: true, map: true, kcal_left, protein_left, on_edit, on_place }
            } else {
                Venue { row: current.clone(), on_place }
                div { class: "near-route",
                    a { class: "button", href: places::directions_url(&current.near.place), target: "_blank",
                        Icon { name: "nearby" } "Directions"
                    }
                }
            }
        }
        label { class: "near-map-choices",
            "Place"
            select {
                onchange: move |e| {
                    if let Ok(id) = e.value().parse() { select(id); }
                },
                for row in &rows {
                    option { key: "{row.near.place.id}", selected: row.near.place.id == id, value: "{row.near.place.id}",
                        "{row.near.place.name} · {distance_text(row.near.metres)}"
                    }
                }
            }
        }
    }
}
