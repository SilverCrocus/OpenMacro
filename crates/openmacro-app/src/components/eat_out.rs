//! The logging sheet's Eat out tab: fast-food chains, each one's menu, and
//! what to order there to fit the rest of the day. *Near me* lists the
//! places to eat around the user, with chain branches opening their menu
//! (see docs/EAT_OUT_NEAR_ME.md).

use chrono::Datelike;
use dioxus::prelude::*;
use openmacro_core::eat_out::{Pick, Suggestions, suggest};
use openmacro_core::food::{Amount, Food};
use openmacro_core::hours::Status;
use openmacro_core::nutrients::Nutrient;
use openmacro_core::places::{Nearby, distance_text, walk_minutes};
use openmacro_core::targets::MacroTargets;

use super::dashboard::{displayed_left, energy, energy_left};
use super::logger::{ResultSection, amount_summary};
use super::menu_snap::SnapTheMenu;
use super::{Icon, fmt0, food_icon, grouped, macro_tags};
use crate::back::use_back_handler;
use crate::cuisine_tips;
use crate::eat_out::{self, Chain, MenuItem, Part};
use crate::food_search::{EAT_OUT_SOURCE, FoundFood};
use crate::foods::plate_item;
use crate::near_filter;
use crate::nearby_meals::Dish;
use crate::places::{self, NEAR_ME, Origin, PlacesDatabase};
use crate::prefs;
use crate::state::AppState;

mod compare;
mod nearby;
pub(super) use nearby::{AreaButton, use_nearby_session};
use nearby::{PlaceList, Session};

/// Exact intake from the log and draft plate. Keep ranking in kcal and round
/// only the values the user will see after the selected serving is logged.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct MealBudget {
    pub(super) target: MacroTargets,
    pub(super) kcal: f64,
    pub(super) protein: f64,
}

impl MealBudget {
    pub(super) fn kcal_left(self) -> f64 {
        self.target.kcal - self.kcal
    }

    pub(super) fn energy_after(self, extra_kcal: f64) -> f64 {
        energy_left(self.kcal + extra_kcal, self.target.kcal)
    }

    pub(super) fn protein_after(self, extra_grams: f64) -> f64 {
        displayed_left(self.protein + extra_grams, self.target.protein_g)
    }

    fn energy_text(self) -> String {
        format!(
            "{} {}",
            grouped(fmt0(self.energy_after(0.0).max(0.0))),
            prefs::energy_symbol()
        )
    }
}

pub(super) fn amount_status(left: f64) -> (String, &'static str) {
    (
        grouped(fmt0(left.abs())),
        if left < 0.0 { "over" } else { "left" },
    )
}

fn meal_art(dish: &Dish) -> Element {
    let name = &dish.food.name;
    if matches!(dish.category, "Pizza" | "Sushi")
        || crate::food_icon::food_icon(name) == crate::food_icon::FALLBACK
    {
        place_art(dish.category)
    } else {
        food_icon(name)
    }
}

fn portion(dish: &Dish) -> String {
    crate::foods::amount_label(dish.food, dish.amount).unwrap_or_default()
}

/// All three views log the displayed portion. The existing plate flow
/// keeps drafts and recipes open, and offers undo for an instant log.
#[component]
fn LogDish(dish: Dish) -> Element {
    let state = use_context::<AppState>();
    let instant = state.plate.read().items.is_empty() && state.recipe_edit.read().is_none();
    let action = if instant { "Log" } else { "Add" };
    let Some(item) = plate_item(dish.food, dish.amount) else {
        return rsx! {};
    };
    rsx! {
        button {
            class: "near-log",
            aria_label: "{action} {dish.food.name}, {item.amount}",
            onclick: move |_| state.log_serving(item.clone()),
            "{action}"
        }
    }
}

/// Suggestions shown above a menu.
const SUGGESTED: usize = 3;

/// `chain` is the open chain's id, kept by the sheet so a menu stays open
/// while one of its items is looked at.
#[component]
pub fn EatOutTab(
    compact: bool,
    chain: Signal<Option<String>>,
    budget: MealBudget,
    hour: u32,
    on_select: EventHandler<Food>,
    on_adjust: EventHandler<(Food, Amount)>,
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
                budget,
                hour,
                place,
                on_back: move |_| {
                    chain.set(None);
                    NEAR_ME.write().place = None;
                },
                on_select,
                on_adjust,
            }
        };
    }
    rsx! {
        if !compact {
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
        }
        if near.open {
            NearMe { chain, compact, budget, hour,
                on_edit: move |dish: Dish| on_adjust.call((dish.food.clone(), dish.amount)),
            }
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
    budget: MealBudget,
    hour: u32,
    place: Option<Nearby>,
    on_back: EventHandler<()>,
    on_select: EventHandler<Food>,
    on_adjust: EventHandler<(Food, Amount)>,
) -> Element {
    // Back goes to the chain list (or the places near you) rather than
    // closing the sheet.
    use_back_handler(move |_| on_back.call(()));
    let Some(chain) = eat_out::chain(&id) else {
        return rsx! {};
    };
    let suggestions = suggest(
        &chain.choices(hour),
        budget.kcal_left(),
        budget.target.kcal,
        SUGGESTED,
    );
    let why = why_text(&suggestions, budget);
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
            Suggested { key: "suggested-{chain.id}", chain: chain.id.clone(), picks, budget, on_adjust }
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
pub(super) fn why_text(suggestions: &Suggestions, budget: MealBudget) -> String {
    let left = budget.energy_text();
    match suggestions {
        Suggestions::Fits(_) => format!(
            "Meal-sized picks that fit the {left} you have left, with the most protein for their calories."
        ),
        Suggestions::Lightest(_) if budget.energy_after(0.0) > 0.0 => format!(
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
    budget: MealBudget,
    on_adjust: EventHandler<(Food, Amount)>,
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
    let (remaining, status) = amount_status(budget.energy_after(kcal));
    let (protein, protein_status) =
        amount_status(budget.protein_after(serving.nutrients.get_or_zero(Nutrient::Protein)));
    let kcal_target = budget.target.kcal;
    let before = budget.kcal.max(0.0);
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
                        b { "{remaining}" }
                        " {prefs::energy_symbol()} {status}"
                    }
                    span {
                        b { class: "macro-tag protein", "{protein} g" }
                        " protein {protein_status}"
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
                "Tap a dish to preview it. Use + to adjust its portion."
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
                                    aria_label: "Adjust portions for {food.name}",
                                    onclick: move |_| on_adjust.call((food.clone(), pick_amount(pick))),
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

/// Places to eat near the user: where to look from first, then the list,
/// or a place without a menu that was opened from it.
#[component]
fn NearMe(
    compact: bool,
    on_edit: EventHandler<Dish>,
    chain: Signal<Option<String>>,
    budget: MealBudget,
    hour: u32,
) -> Element {
    let near = NEAR_ME();
    let session = use_context::<Session>();
    // A chain branch is shown through its chain's menu (`EatOutTab`). The
    // sheet forgets the open menu when it closes, so a branch kept from
    // before falls back to the list rather than showing as a place with no
    // menu.
    if let Some(open) = near.place.filter(|n| n.place.chain.is_none()) {
        return rsx! {
            PlaceDetail { near: open, budget }
        };
    }
    match near.origin.filter(|_| !(session.changing_area)()) {
        None => rsx! {
            ChooseOrigin {}
        },
        Some(origin) => rsx! {
            PlaceList { origin, chain, compact, budget, hour, on_edit }
        },
    }
}

/// Asks where to look from: the device's location, or a suburb.
#[component]
fn ChooseOrigin() -> Element {
    let session = use_context::<Session>();
    let db = use_context::<Resource<Option<PlacesDatabase>>>();
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut query = use_signal(String::new);
    let mut search = use_signal(|| None::<std::rc::Rc<MountedData>>);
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
                    session.set_origin(Origin {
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
        if (session.changing_area)() {
            nearby::CancelArea {}
        }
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
                p { "Find meals that fit your day, compare dishes or explore the map." }
            }
            if sample {
                div { class: "sample-area",
                    "This preview includes sample places in Melbourne."
                    button {
                        class: "link-btn",
                        onclick: move |_| {
                            if let Some(suburb) = places::suburbs(None, "Melbourne", 1).first() {
                                session.set_origin(Origin {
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
        div { class: "field near-suburb",
            label { r#for: "area-input", "Or search by suburb or postcode" }
            div { class: "area-field",
                input {
                    id: "area-input",
                    r#type: "search",
                    placeholder: "Melbourne or 3000",
                    "autocorrect": "off",
                    "spellcheck": "false",
                    value: query(),
                    onmounted: move |e| search.set(Some(e.data())),
                    oninput: move |e| query.set(e.value()),
                }
                if !query.read().is_empty() {
                    button {
                        class: "icon-btn area-clear",
                        aria_label: "Clear area search",
                        onmousedown: move |e| e.prevent_default(),
                        onclick: move |_| {
                            query.set(String::new());
                            if let Some(input) = search.peek().clone() {
                                spawn(async move { let _ = input.set_focus(true).await; });
                            }
                        },
                        Icon { name: "close" }
                    }
                }
            }
        }
        if found.is_empty() && !query.read().trim().is_empty() {
            p { class: "muted small", "No matching area. Try a nearby suburb or postcode." }
        }
        ul { class: "results",
            for suburb in found {
                li { key: "{suburb.label()}", class: "result",
                    button {
                        class: "result-main",
                        onclick: {
                            let suburb = suburb.clone();
                            move |_| {
                                session.set_origin(Origin {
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
    if let Some(chain) = place.chain.as_deref().and_then(eat_out::chain)
        && chain.name != place.name
    {
        line.insert(0, place.name.clone());
    }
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
fn PlaceDetail(near: Nearby, budget: MealBudget) -> Element {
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
            budget,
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
    use super::*;
    use crate::prefs::{EnergyUnit, PREFS};

    fn example() -> MealBudget {
        MealBudget {
            kcal: 345.9,
            protein: 26.6,
            target: MacroTargets {
                kcal: 1894.4,
                protein_g: 120.0,
                fat_g: 63.0,
                carbs_g: 212.0,
            },
        }
    }

    #[test]
    fn projected_balance_matches_the_saved_dial_in_both_units() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::ROOT, || {
            let budget = example();
            for unit in [EnergyUnit::Kilocalories, EnergyUnit::Kilojoules] {
                PREFS.write().energy = unit;
                // Ranking must not depend on which display unit the user selected.
                assert_eq!(budget.kcal_left(), 1548.5);
                let target = prefs::energy(budget.target.kcal).parse::<i32>().unwrap();
                for dish in [0.0, 592.8, 714.9, 1548.7, 1600.0] {
                    let eaten = prefs::energy(budget.kcal + dish).parse::<i32>().unwrap();
                    assert_eq!(budget.energy_after(dish), f64::from(target - eaten));
                }
            }
            PREFS.write().energy = EnergyUnit::Kilocalories;
            assert_eq!(budget.energy_text(), "1,548 kcal");
            assert_eq!(budget.energy_after(592.8), 955.0);
            assert_eq!(
                amount_status(budget.energy_after(1548.5)),
                ("0".into(), "left")
            );
            assert_eq!(
                amount_status(budget.energy_after(1600.0)),
                ("52".into(), "over")
            );
        });
    }

    #[test]
    fn draft_and_dish_count_together_before_rounding_protein() {
        let budget = example();
        assert_eq!(budget.protein_after(0.0), 93.0);
        assert_eq!(budget.protein_after(83.8), 10.0);
        let staged = MealBudget {
            protein: budget.protein + 10.0,
            ..budget
        };
        assert_eq!(
            amount_status(staged.protein_after(83.8)),
            ("0".into(), "left")
        );
        assert_eq!(
            amount_status(staged.protein_after(85.0)),
            ("2".into(), "over")
        );
    }
}
