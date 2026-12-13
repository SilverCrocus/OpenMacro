//! The logging sheet: stage foods on a plate, then log them together.

mod draft;
mod shortcuts;

use crate::portions::{Portion, Portions};
use shortcuts::{Shelf, Shortcuts};
use std::rc::Rc;

use dioxus::prelude::*;
use openmacro_core::food::{Amount, Food};
use openmacro_core::nutrients::{
    KCAL_PER_G_CARBS, KCAL_PER_G_FAT, KCAL_PER_G_PROTEIN, Nutrient, NutrientProfile,
};
use openmacro_core::targets::MacroTargets;

use super::calendar::{DateButton, Target};
use super::{Icon, fmt0, fmt1, food_icon, hour_label, macro_tags};
use crate::back::use_back_handler;
use crate::food_search::{self, Database, FoundFood};
use crate::foods::plate_item;
use crate::keypad::{self, Key};
use crate::prefs::{self, FoodEntryTab as Tab};
use crate::state::{AppState, CoachSnapshot, LogEntry, PlateDraft, PlateItem, day_totals};

#[derive(Clone, Copy)]
struct Pause(Callback);

/// A shortcut that closes the sheet must not throw away another tab's
/// unfinished work. The diary's standalone portion editor has no Quick Add.
pub(super) fn can_log_plate(state: AppState) -> bool {
    state.recipe_edit.read().is_none()
        && !try_consume_context::<QuickFields>().is_some_and(QuickFields::started)
        && !super::ai_log::pending()
}

pub(super) fn can_log_now(state: AppState) -> bool {
    state.plate.read().items.is_empty() && can_log_plate(state)
}

/// Settings can be opened from the AI tab, meal camera or menu reader.
pub(super) fn set_up_ai() {
    consume_context::<Pause>().0.call(());
    navigator().push(crate::Route::MoreSection {
        section: "ai".into(),
    });
}

#[component]
pub fn Logger() -> Element {
    let mut state = use_context::<AppState>();
    let picker = use_context::<Signal<Option<Target>>>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let mut confirm_discard = use_signal(|| false);
    // A plate item being re-measured: its index, food and current amount.
    let mut item_edit = use_signal(|| None::<(usize, Food, LogEntry)>);
    let foods_db = use_context::<Resource<Option<Database>>>();
    // A food being copied into a new custom food.
    let mut copying_food = use_signal(|| None::<Food>);
    let paused = use_hook(|| state.plate.peek().paused.clone());
    let mut tab = use_signal(|| {
        if state.recipe_edit.peek().is_some() {
            Tab::Search
        } else {
            state
                .plate
                .peek()
                .start_tab
                .or_else(|| paused.as_ref().map(|draft| draft.tab))
                .unwrap_or(prefs::PREFS.peek().default_food_tab)
        }
    });
    let mut detail = use_signal(|| None::<(Food, Option<Amount>)>);
    let near_session = super::eat_out::use_nearby_session();
    // Set when a scanned barcode isn't found, to prefill a new custom food.
    let mut new_barcode = use_signal(|| None::<String>);
    let mut query = use_signal(|| paused.as_ref().map(|d| d.query.clone()).unwrap_or_default());
    let mut creating_food = use_signal(|| None::<String>);
    let quick = use_context_provider(|| QuickFields::new(paused.unwrap_or_default().quick));
    let started = use_memo(move || quick.started());
    let pause = use_callback(move |_| {
        let keep =
            !state.plate.peek().items.is_empty() || quick.started() || super::ai_log::pending();
        state.hide_plate(keep.then(|| PlateDraft {
            tab: tab(),
            query: query(),
            quick: quick.all().map(|field| field()),
        }));
    });
    use_context_provider(|| Pause(pause));
    use_back_handler(move |_| {
        if state.recipe_edit.peek().is_some() {
            state.close_plate();
        } else {
            pause.call(());
        }
    });
    let mut from_search = use_signal(|| false);
    let shelf = use_signal(Shelf::default);
    let meal_dialogs = use_signal(shortcuts::MealDialogs::default);
    // Only rebuild the diary index when the destination or log changes.
    let destination = use_memo(move || {
        let plate = state.plate.read();
        (plate.date, plate.hour)
    });
    let portions = use_memo(move || {
        let (date, hour) = destination();
        Portions::from_log(&state.log.read(), date, hour)
    });
    use_context_provider(|| portions);
    // The Eat out tab's open chain.
    let eat_out_chain = use_signal(|| None::<String>);
    let mut saving_recipe = use_signal(|| false);
    // A memo, so typing a correction only re-renders the sheet when this flips.
    super::ai_log::use_plate_round(state);
    let ai_has_pending = use_memo(super::ai_log::pending);
    // The full-screen camera, over the sheet (see camera.rs).
    let mut camera = use_signal(|| None::<super::camera::Mode>);
    let camera_open = use_context_provider(|| super::camera::CameraOpen(camera));

    let plate = state.plate.read().clone();
    let on_plate = plate.totals();
    let day = day_totals(&state.log.read(), plate.date);
    let plate_kcal = on_plate.get_or_zero(Nutrient::Energy);
    let day_kcal = day.get_or_zero(Nutrient::Energy);
    let targets = coach.read().target_for(plate.date);
    let target_kcal = targets.kcal;
    let day_fraction = (day_kcal + plate_kcal) / target_kcal.max(1.0);
    let total_text = format!(
        "{} / {} {}",
        super::dashboard::energy(day_kcal + plate_kcal),
        super::dashboard::energy(target_kcal),
        prefs::energy_symbol()
    );
    let now = crate::state::today();
    let date_text = if plate.date == now {
        "Today".to_string()
    } else {
        super::calendar::short_date(plate.date, now)
    };
    let count = plate.items.len();
    // Set while a recipe's ingredients are on the plate for editing.
    let recipe_edit = (state.recipe_edit)();
    // Both adding a food and changing a staged portion use the same keypad.
    // Its Save / Add actions take the place of the plate controls.
    let editing_item = item_edit.read().is_some();
    let form_open =
        saving_recipe() || copying_food.read().is_some() || creating_food.read().is_some();
    let portion_open = !form_open && (editing_item || detail.read().is_some());
    let browsing = !form_open && !portion_open;
    // The dashboard opens a dedicated nearby browser. The same meals
    // inside the regular logger keep its tabs and plate controls.
    let nearby_browser = browsing
        && tab() == Tab::EatOut
        && eat_out_chain.read().is_none()
        && crate::places::NEAR_ME.read().open
        && crate::places::NEAR_ME.read().place.is_none();
    let nearby = nearby_browser && plate.start_tab == Some(Tab::EatOut);
    // The logging sheet shares one scroll container. Opening a dish or
    // restaurant deep in the list should reveal its title and Back button.
    let browsing_nearby = nearby_browser
        && crate::places::NEAR_ME.read().origin.is_some()
        && !(near_session.changing_area)();
    let browsing_foods = browsing && matches!(tab(), Tab::Search | Tab::Library);
    let searching = browsing_foods && tab() == Tab::Search;
    let mut food_offset = use_signal(|| 0.0);
    let mut nearby_offset = use_signal(|| 0.0);
    let mut body = use_signal(|| None::<Rc<MountedData>>);
    // AI and Scan have no saved list offset, but their editor must also start at the top.
    use_effect(use_reactive(
        (&browsing_nearby, &browsing_foods, &portion_open),
        move |_| {
            if let Some(element) = body.peek().clone() {
                let offset = if browsing_nearby {
                    *nearby_offset.peek()
                } else if browsing_foods {
                    *food_offset.peek()
                } else {
                    0.0
                };
                spawn(async move {
                    let _ = element
                        .scroll([0.0, offset].into(), ScrollBehavior::Instant)
                        .await;
                });
            }
        },
    ));
    let quick_add_open = browsing && tab() == Tab::QuickAdd;
    let ai_pending = browsing && tab() == Tab::Ai && ai_has_pending();
    let can_pause = recipe_edit.is_none() && (count > 0 || started() || ai_has_pending());
    let choosing = confirm_discard() || plate.requested.is_some();

    rsx! {
        div { class: "sheet-backdrop", inert: (picker().is_some() || camera().is_some()).then_some(""),
            div { class: "sheet food-logger", class: if portion_open { "portion-open" },
                role: "dialog", aria_modal: "true", aria_label: if recipe_edit.is_some() { "Edit recipe" } else { "Log food" },
                "inert": choosing.then_some(""),
                header { class: "sheet-header", class: if nearby { "near-header" },
                    button {
                        class: "icon-btn",
                        aria_label: if editing_item { "Cancel portion edit" }
                            else if recipe_edit.is_some() { "Cancel recipe edit" }
                            else if can_pause { "Close or keep draft" }
                            else { "Close food logger" },
                        onclick: move |_| {
                            if editing_item {
                                item_edit.set(None);
                            } else if can_pause {
                                confirm_discard.set(true);
                            } else {
                                state.close_plate();
                            }
                        },
                        Icon { name: "close" }
                    }
                    if let Some(id) = &recipe_edit {
                        div { class: "recipe-heading",
                            span { class: "muted", "Edit recipe" }
                            if let Some(recipe) = state.recipes.read().get(id) {
                                strong { "{recipe.name}" }
                            }
                        }
                    } else {
                        div { class: "sheet-when",
                            if nearby && plate.date == now {
                                h1 { "Near me" }
                            } else {
                                DateButton { target: Target::Plate, date: plate.date, label: date_text }
                            }
                            select {
                                class: "chip",
                                aria_label: "Time",
                                onchange: move |e| {
                                    if let Ok(hour) = e.value().parse() {
                                        state.plate.write().hour = hour;
                                    }
                                },
                                for h in 0..24u32 {
                                    option { key: "{h}", value: "{h}", selected: h == plate.hour, {hour_label(h)} }
                                }
                            }
                        }
                    }
                    if nearby {
                        if let Some(origin) = crate::places::NEAR_ME().origin.filter(|_| !(near_session.changing_area)()) {
                            super::eat_out::AreaButton { origin }
                        } else {
                            button { class: "link-btn near-tools", onclick: move |_| state.plate.write().start_tab = None, "All tools" }
                        }
                    } else if recipe_edit.is_none() {
                        // Keyed by the total, so it flashes when food is added.
                        for text in std::iter::once(total_text.clone()) {
                            div { key: "{text}", class: "sheet-total",
                                super::Ring { fraction: day_fraction, size: 22 }
                                span { "{text}" }
                            }
                        }
                    }
                }
                if count > 0 {
                    PlateView {
                        items: plate.items.clone(),
                        meal: plate.meal.clone(),
                        on_edit: move |index: usize| {
                            let plate = state.plate.read();
                            let Some(item) = plate.items.get(index) else { return };
                            // Foods made up on the spot (AI estimates) are rebuilt
                            // from the item itself.
                            let found = item.food_id.as_deref().and_then(|id| {
                                let guard = foods_db.read();
                                let db = guard.as_ref().and_then(Option::as_ref);
                                food_search::resolve(db, &state.custom_foods.read(), id)
                                    .or_else(|| food_search::rebuild(id, &item.name, &item.amount, &item.nutrients))
                            });
                            if let Some(found) = found {
                                let entry = LogEntry {
                                    id: 0,
                                    date: plate.date,
                                    hour: plate.hour,
                                    name: item.name.clone(),
                                    amount: item.amount.clone(),
                                    nutrients: item.nutrients.clone(),
                                    food_id: item.food_id.clone(),
                                    meal: None,
                                };
                                confirm_discard.set(false);
                                item_edit.set(Some((index, found.food, entry)));
                            }
                        },
                    }
                }
                if browsing && !nearby {
                    nav { class: "sheet-tabs",
                        for value in Tab::ALL {
                            button {
                                key: "{value.label()}",
                                class: if tab() == value && detail().is_none() { "active" },
                                onclick: move |_| {
                                    detail.set(None);
                                    if value != tab() { food_offset.set(0.0); }
                                    from_search.set(false);
                                    tab.set(value);
                                    // The AI and Scan tabs go straight to the camera.
                                    match value {
                                        Tab::Ai if crate::ai::ready() => camera_open.show(super::camera::Mode::Meal),
                                        Tab::Scan => camera_open.show(super::camera::Mode::Barcode),
                                        _ => {}
                                    }
                                },
                                Icon { name: tab_icon(value) }
                                "{value.label()}"
                            }
                        }
                    }
                }
                div { class: if quick_add_open { "quick-add-panel" } else { "sheet-body" },
                    class: if searching { "food-search" },
                    class: if portion_open { "with-keypad" },
                    onmounted: move |event| body.set(Some(event.data())),
                    onscroll: move |event| {
                        if browsing_nearby { nearby_offset.set(event.scroll_top()); }
                        if browsing_foods { food_offset.set(event.scroll_top()); }
                    },
                    if saving_recipe() {
                        super::recipe::RecipeForm {
                            items: plate.items.clone(),
                            existing: recipe_edit.clone(),
                            on_done: move |_| saving_recipe.set(false),
                        }
                    } else if let Some(name) = creating_food() {
                        super::library::CustomFoodForm {
                            barcode: String::new(),
                            search_name: Some(name),
                            on_created: move |name| query.set(name),
                            on_done: move |_| creating_food.set(None),
                        }
                    } else {
                        if let Some(food) = copying_food() {
                            super::library::CustomFoodForm {
                                barcode: String::new(),
                                template: Some(food),
                                on_done: move |_| {
                                    copying_food.set(None);
                                    detail.set(None);
                                    tab.set(Tab::Library);
                                },
                            }
                        } else {
                        match (item_edit(), detail(), tab()) {
                            (Some((index, food, entry)), _, _) => rsx! {
                                FoodDetail {
                                    key: "plate-{index}",
                                    food,
                                    editing: Some(LogEntry { date: plate.date, ..entry }),
                                    on_back: move |_| item_edit.set(None),
                                    on_save: move |item| {
                                        state.replace_plate_item(index, item);
                                        item_edit.set(None);
                                    },
                                }
                            },
                            (None, Some((food, initial_amount)), _) => rsx! {
                                FoodDetail {
                                    previous: if initial_amount.is_none() { previous_portion(state, &food, &portions.read()) } else { None },
                                    initial_amount,
                                    food,
                                    on_back: move |_| detail.set(None),
                                    on_copy: move |food| copying_food.set(Some(food)),
                                }
                            },
                            (None, None, Tab::Search) => rsx! {
                                SearchTab {
                                    query, shelf, meal_dialogs, quick,
                                    on_select: move |food| detail.set(Some((food, None))),
                                    on_create: move |name| creating_food.set(Some(name)),
                                    on_quick: move |_| {
                                        from_search.set(true);
                                        tab.set(Tab::QuickAdd);
                                    }
                                }
                            },
                            (None, None, Tab::Scan) => rsx! {
                                super::scan::ScanTab {
                                    on_found: move |food| detail.set(Some((food, None))),
                                    on_create: move |code| {
                                        new_barcode.set(Some(code));
                                        tab.set(Tab::Library);
                                    },
                                }
                            },
                            (None, None, Tab::Library) => rsx! {
                                super::library::LibraryTab {
                                    on_select: move |food| detail.set(Some((food, None))),
                                    new_barcode,
                                    plate_busy: can_pause || recipe_edit.is_some(),
                                }
                            },
                            (None, None, Tab::EatOut) => rsx! {
                                super::eat_out::EatOutTab {
                                    chain: eat_out_chain,
                                    compact: nearby,
                                    on_adjust: move |(food, amount)| detail.set(Some((food, Some(amount)))),
                                    budget: super::eat_out::MealBudget {
                                        target: targets,
                                        kcal: day_kcal + plate_kcal,
                                        protein: day.get_or_zero(Nutrient::Protein) + on_plate.get_or_zero(Nutrient::Protein),
                                    },
                                    hour: plate.hour,
                                    on_select: move |food| detail.set(Some((food, None))),
                                }
                            },
                            (None, None, Tab::Ai) => rsx! {
                                super::ai_log::AiTab {}
                            },
                            (None, None, Tab::QuickAdd) => rsx! {
                                QuickAdd {
                                    count, fields: quick, editing_recipe: recipe_edit.is_some(),
                                    on_recipe: move |_| saving_recipe.set(true),
                                    from_search: from_search(),
                                    on_search: move |_| {
                                        from_search.set(false);
                                        tab.set(Tab::Search);
                                    }
                                }
                            },
                        }
                        }
                    }
                }
                if browsing && !quick_add_open && started() {
                    footer { class: "sheet-footer plate-actions",
                        div { class: "plate-buttons",
                            button {
                                class: "review-quick", class: if !ai_pending { "primary" },
                                onclick: move |_| tab.set(Tab::QuickAdd),
                                "Review Quick Add"
                            }
                            if ai_pending {
                                super::ai_log::PendingAction {}
                            }
                        }
                    }
                } else if browsing && !quick_add_open && (count > 0 || recipe_edit.is_some() || ai_pending) {
                    PlateActions { count, editing_recipe: recipe_edit.is_some(), on_recipe: move |_| saving_recipe.set(true), ai_pending,
                        if count > 1 && recipe_edit.is_none() && !ai_pending {
                            button { onclick: move |_| saving_recipe.set(true), "Save as recipe" }
                        }
                    }
                }
                if searching {
                    shortcuts::MealOverlays { dialogs: meal_dialogs, shelf }
                }
            }
        }
        if choosing {
            draft::DraftChoice {
                on_keep: move |_| pause.call(()),
                on_cancel: move |_| {
                    if state.plate.peek().requested.is_some() {
                        pause.call(());
                    } else {
                        confirm_discard.set(false);
                        document::eval("requestAnimationFrame(() => document.querySelector('.food-logger .sheet-header button')?.focus({preventScroll:true}))");
                    }
                }
            }
        }
        if camera().is_some() {
            super::camera::CameraScreen {
                on_type: move |_| {
                    camera.set(None);
                    tab.set(Tab::Scan);
                },
                on_detail: move |food| {
                    camera.set(None);
                    tab.set(Tab::Scan);
                    detail.set(Some((food, None)));
                },
                on_create: move |code| {
                    camera.set(None);
                    new_barcode.set(Some(code));
                    tab.set(Tab::Library);
                },
            }
        }
    }
}

#[component]
fn PlateActions(
    count: usize,
    editing_recipe: bool,
    on_recipe: EventHandler<()>,
    // The AI tab has a photo or a correction to send. Its button comes
    // last as the main one, and Log steps back.
    #[props(default)] ai_pending: bool,
    #[props(default)] quick_item: Option<PlateItem>,
    #[props(default)] unfinished: bool,
    children: Element,
) -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    // What logging the plate would do to its day (not for a recipe's
    // ingredients, which aren't being eaten).
    let impact = (count > 0 && !editing_recipe).then(|| {
        let plate = state.plate.read();
        (
            day_totals(&state.log.read(), plate.date),
            match &quick_item {
                Some(item) => plate.totals() + &item.nutrients,
                None => plate.totals(),
            },
            coach.read().target_for(plate.date),
        )
    });
    rsx! {
        footer { class: "sheet-footer plate-actions",
            if unfinished {
                p { class: "quick-incomplete", role: "status",
                    "Finish Quick Add or clear the form to continue."
                }
            } else if let Some((day, adds, target)) = impact {
                PlateImpact { day, adds, target }
            }
            div { class: "plate-buttons",
            {children}
            if editing_recipe {
                button { onclick: move |_| state.close_plate(), "Cancel" }
                button {
                    class: if !ai_pending { "primary" },
                    disabled: count == 0 || unfinished || quick_item.is_some(),
                    onclick: move |_| on_recipe.call(()),
                    "Update recipe"
                }
            } else if count > 0 || !ai_pending {
                button {
                    class: if !ai_pending { "primary" },
                    disabled: count == 0 || unfinished,
                    onclick: move |_| {
                        if !state.plate.peek().open { return; }
                        if let Some(item) = quick_item.clone() {
                            state.add_to_plate(item);
                        }
                        state.log_plate();
                    },
                    if quick_item.is_some() { "Log all {count + 1} items" }
                    else if count == 1 { "Log 1 item" } else { "Log {count} items" }
                }
            }
            if ai_pending {
                super::ai_log::PendingAction {}
            }
            }
        }
    }
}

/// What logging the plate does to its day: for energy and each macro, what
/// the plate adds, over a bar of what's already eaten (dim) and the plate
/// (bright) against the day's target. Past the target the plate's part
/// turns red.
#[component]
fn PlateImpact(day: NutrientProfile, adds: NutrientProfile, target: MacroTargets) -> Element {
    let cells = [
        ("flame", "kcal", Nutrient::Energy, target.kcal),
        ("drumstick", "protein", Nutrient::Protein, target.protein_g),
        ("drop", "fat", Nutrient::Fat, target.fat_g),
        ("wheat", "carbs", Nutrient::Carbs, target.carbs_g),
    ];
    let kcal_after = day.get_or_zero(Nutrient::Energy) + adds.get_or_zero(Nutrient::Energy);
    let summary = format!(
        "Logging this adds {}, {} g protein, {} g fat and {} g carbs. Your day would be {} of {}.",
        prefs::energy_text(adds.get_or_zero(Nutrient::Energy)),
        fmt0(adds.get_or_zero(Nutrient::Protein)),
        fmt0(adds.get_or_zero(Nutrient::Fat)),
        fmt0(adds.get_or_zero(Nutrient::Carbs)),
        prefs::energy(kcal_after),
        prefs::energy_text(target.kcal),
    );
    rsx! {
        div { class: "plate-impact", role: "img", aria_label: "{summary}",
            for (icon , tone , nutrient , goal) in cells {
                {
                    let before = day.get_or_zero(nutrient);
                    let added = adds.get_or_zero(nutrient);
                    let goal = goal.max(1.0);
                    let before_pct = (before / goal * 100.0).clamp(0.0, 100.0);
                    let after_pct = ((before + added) / goal * 100.0).clamp(0.0, 100.0);
                    let over = before + added > goal * 1.05;
                    let shown = if nutrient == Nutrient::Energy {
                        prefs::energy(added)
                    } else {
                        format!("{}g", fmt0(added))
                    };
                    rsx! {
                        div { key: "{tone}", class: if over { "impact-cell {tone} over" } else { "impact-cell {tone}" },
                            div { class: "impact-text",
                                span { class: "macro-icon", Icon { name: icon } }
                                span { class: "num", "+{shown}" }
                            }
                            div { class: "impact-track",
                                div { class: "impact-day", style: "width: {before_pct:.1}%" }
                                div {
                                    class: "impact-plate",
                                    style: "left: {before_pct:.1}%; width: {after_pct - before_pct:.1}%",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PlateView(items: Vec<PlateItem>, meal: Option<String>, on_edit: EventHandler<usize>) -> Element {
    let state = use_context::<AppState>();
    let totals: NutrientProfile = items.iter().map(|i| &i.nutrients).sum();
    let energy = prefs::energy_text(totals.get_or_zero(Nutrient::Energy));
    rsx! {
        section { class: if super::ai_log::answered() { "plate staggered" } else { "plate" },
            div { class: "plate-head",
                h3 { class: "plate-title",
                    if (state.recipe_edit)().is_some() {
                        "Ingredients"
                    } else if let Some(meal) = &meal {
                        "{meal}"
                    } else {
                        "Plate"
                    }
                }
                span { class: "muted", "{energy} · " {macro_tags(&totals)} }
            }
            for (index , item) in items.into_iter().enumerate() {
                div { key: "{index}", class: "plate-item", style: "--i: {index}",
                    {food_icon(&item.name)}
                    button {
                        class: "entry-main entry-open",
                        aria_label: "Change the amount of {item.name}",
                        disabled: item.food_id.is_none(),
                        onclick: move |_| on_edit.call(index),
                        div { class: "entry-name", "{item.name}" }
                        div { class: "entry-sub", "{item.amount} · " {macro_tags(&item.nutrients)} }
                    }
                    div { class: "entry-kcal", {prefs::energy(item.nutrients.get_or_zero(Nutrient::Energy))} }
                    button {
                        class: "icon-btn small",
                        aria_label: "Remove {item.name}",
                        onclick: move |_| state.remove_from_plate(index),
                        Icon { name: "close" }
                    }
                }
            }
        }
    }
}

/// Android can deliver another keystroke while Rust is rendering the
/// previous search. Keep the editable value in the WebView and only
/// replace the field when an example search is requested explicitly.
#[component]
pub(super) fn SearchBox(
    mut query: Signal<String>,
    label: &'static str,
    #[props(default)] example: u32,
) -> Element {
    rsx! {
        div { class: "search-box food-filter",
            Icon { name: "search" }
            for version in [example] {
                input {
                    key: "{version}",
                    r#type: "search",
                    "enterkeyhint": "search",
                    aria_label: label,
                    placeholder: label,
                    initial_value: "{query}",
                    oninput: move |e| query.set(e.value()),
                    onkeydown: move |event| {
                        if event.key() == dioxus::prelude::Key::Enter {
                            document::eval("document.querySelector('.food-filter input:focus')?.blur()");
                        }
                    },
                }
            }
            if !query.read().is_empty() {
                button {
                    class: "icon-btn filter-clear",
                    aria_label: "Clear search",
                    onmousedown: move |e| e.prevent_default(),
                    onclick: move |_| {
                        query.set(String::new());
                        document::eval("const field = document.querySelector('.food-filter input');
                            if (field) { field.value = ''; field.focus({ preventScroll: true }); }");
                    },
                    Icon { name: "close" }
                }
            }
        }
    }
}

#[component]
fn SearchTab(
    query: Signal<String>,
    shelf: Signal<Shelf>,
    meal_dialogs: Signal<shortcuts::MealDialogs>,
    on_select: EventHandler<Food>,
    quick: QuickFields,
    on_create: EventHandler<String>,
    on_quick: EventHandler<()>,
) -> Element {
    let state = use_context::<AppState>();
    let foods = use_context::<Resource<Option<Database>>>();
    let mut example = use_signal(|| 0u32);
    let mut query = query;
    let q = query();
    let region = (state.region)();
    let guard = foods.read();
    let db = guard.as_ref().and_then(Option::as_ref);
    let has_db = db.is_some();
    let mut results = food_search::Results::default();
    let mut favorites = Vec::new();
    let mut recent = Vec::new();
    if q.trim().is_empty() {
        let plate = state.plate.read();
        recent = food_search::recent_foods(
            db,
            &state.custom_foods.read(),
            &state.log.read(),
            plate.date,
            plate.hour,
            15,
        );
    } else {
        let history = food_search::history_counts(&state.log.read());
        results = food_search::search(db, &state.custom_foods.read(), &history, &q, region);
        favorites = food_search::matched_favorites(&mut results, &state.favorites.read(), &q);
    }
    let hint = if has_db {
        format!(
            "Search {} foods from USDA, AFCD and Open Food Facts.",
            super::grouped(food_search::food_count(db).to_string())
        )
    } else {
        "Search the built-in sample foods.".to_string()
    };
    drop(guard);

    rsx! {
        SearchBox { query, label: "Search foods", example: example() }
        if q.trim().is_empty() {
            Shortcuts {
                recent, hint, shelf, on_select, dialogs: meal_dialogs,
                on_search: move |term| {
                    query.set(term);
                    example += 1;
                }
            }
        } else if !favorites.is_empty() {
            ResultSection { key: "Favorites-{q}", title: "Favorites", foods: favorites, on_select }
        } else if results.is_empty() {
            section { class: "search-miss",
                h3 { "No matches" }
                p { "Try a different spelling or enter the food yourself." }
                button {
                    class: "miss-quick",
                    onclick: move |_| {
                        quick.suggest_name(query.peek().trim());
                        on_quick.call(());
                    },
                    Icon { name: "bolt" }
                    span {
                        if quick.started() {
                            "Resume Quick Add"
                            small { "Keep the details you already entered" }
                        } else {
                            "Quick Add"
                            small { "Enter energy or macros just this once" }
                        }
                    }
                    Icon { name: "right" }
                }
                button {
                    class: "miss-create",
                    onclick: move |_| on_create.call(query.peek().trim().to_string()),
                    Icon { name: "book" }
                    span { "Create food" small { "Save it in Library to use again" } }
                    Icon { name: "right" }
                }
            }
        }
        if !results.yours.is_empty() {
            ResultSection { key: "Your foods-{q}", title: "Your foods", foods: results.yours, on_select }
        }
        if !results.common.is_empty() {
            ResultSection { key: "Common-{q}", title: "Common", foods: results.common, on_select }
        }
        if !results.eat_out.is_empty() {
            ResultSection { key: "Fast food-{q}", title: "Fast food", foods: results.eat_out, on_select }
        }
        if !results.branded.is_empty() {
            ResultSection { key: "Branded-{q}", title: "Branded", foods: results.branded, on_select }
        }
    }
}

// A recipe with unweighed ingredients uses a nominal serving internally.
// That weight is neither a measurement nor a valid unit for the keypad.
fn serving_only(state: AppState, food: &Food) -> bool {
    state
        .recipes
        .read()
        .get(&food.id)
        .is_some_and(|r| r.weight().is_none())
}

fn previous_portion(state: AppState, food: &Food, portions: &Portions) -> Option<Portion> {
    if state.recipe_edit.read().is_some() {
        return None;
    }
    portions
        .previous(food)
        .filter(|p| matches!(p.unit, keypad::Unit::Serving(_)) || !serving_only(state, food))
}

pub(super) fn display_item(mut item: PlateItem, servings_only: bool) -> PlateItem {
    if servings_only {
        item.grams = None;
        if let Some((label, _)) = item.amount.rsplit_once(" (") {
            item.amount = label.to_string();
        }
    }
    item
}

pub(super) fn serving_for(
    state: AppState,
    food: &Food,
    portions: &Portions,
) -> (Option<PlateItem>, bool) {
    let previous = previous_portion(state, food, portions);
    let item = suggested_item(food, previous.as_ref())
        .map(|item| display_item(item, serving_only(state, food)));
    let changed = previous.is_some_and(|p| {
        if food.servings.is_empty() {
            p.qty != "100" || p.unit != keypad::Unit::Grams
        } else {
            p.qty != "1" || p.unit != keypad::Unit::Serving(0)
        }
    });
    (item, changed)
}

/// A packet's usual amount, or the last amount used for that product.
pub(super) fn suggested_item(food: &Food, previous: Option<&Portion>) -> Option<PlateItem> {
    previous
        .and_then(|p| p.item(food))
        .or_else(|| plate_item(food, food.default_amount()))
}

pub(super) fn result_art(state: AppState, food: &Food) -> Element {
    if let Some(recipe) = state.recipes.read().get(&food.id) {
        return shortcuts::meal_art(recipe.ingredients.iter().map(|item| item.name.as_str()));
    }
    food_icon(&food.name)
}

#[component]
pub(super) fn ResultSection(
    title: &'static str,
    foods: Vec<FoundFood>,
    on_select: EventHandler<Food>,
) -> Element {
    /// Results shown before "See more".
    const SHOWN: usize = 8;
    let state = use_context::<AppState>();
    let portions = use_context::<Memo<Portions>>();
    let mut expanded = use_signal(|| false);
    let instant = can_log_now(state);
    let total = foods.len();
    let hidden = if expanded() {
        0
    } else {
        total.saturating_sub(SHOWN)
    };
    rsx! {
        if !title.is_empty() { h3 { class: "section-title result-section", "{title}" } }
        ul { class: "results",
            for (i , found) in foods.into_iter().take(total - hidden).enumerate() {
                {
                    let food = found.food;
                    let (serving, remembered) = serving_for(state, &food, &portions.read());
                    let source = if remembered { "Last portion" }
                        else if title.is_empty() || title == "Favorites" { "" }
                        else { found.source };
                    let origin = match &food.brand {
                        Some(brand) if source.is_empty() => brand.clone(),
                        Some(brand) => format!("{brand} · {source}"),
                        None => source.to_string(),
                    };
                    let amount = serving.as_ref().map_or("", |i| i.amount.as_str()).to_string();
                    let art = result_art(state, &food);
                    let label = if instant { "Log" } else { "Add" };
                    let name = food.name.clone();
                    rsx! {
                        li { key: "{title}{i}", class: "result food-result",
                            button { class: "result-main", onclick: move |_| on_select.call(food.clone()),
                                {art}
                                div { class: "result-info",
                                    div { class: "entry-name", "{name}" }
                                    if let Some(item) = &serving {
                                        div { class: "entry-sub",
                                            "{item.amount} · "
                                            {macro_tags(&item.nutrients)}
                                        }
                                    }
                                    if !origin.is_empty() { div { class: "entry-origin", "{origin}" } }
                                }
                                if let Some(item) = &serving {
                                    span { class: "result-energy",
                                        b { {prefs::energy(item.nutrients.get_or_zero(Nutrient::Energy))} }
                                        small { {prefs::energy_symbol()} }
                                    }
                                }
                            }
                            button {
                                class: "serve-action",
                                disabled: serving.is_none(),
                                aria_label: "{label} {amount} of {name}",
                                onclick: move |_| {
                                    if let Some(item) = serving.clone() {
                                        if instant { state.log_serving(item); } else { state.add_to_plate(item); }
                                    }
                                },
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
        if hidden > 0 {
            button { class: "link-btn see-more", onclick: move |_| expanded.set(true), "See {hidden} more" }
        }
    }
}

/// Display the energy, macros and portion together on a menu row.
pub(super) fn amount_summary(food: &Food, amount: Amount) -> Element {
    match (
        food.nutrients_for(amount),
        crate::foods::amount_label(food, amount),
    ) {
        (Some(n), Some(label)) => rsx! {
            {prefs::energy_text(n.get_or_zero(Nutrient::Energy))}
            " · "
            {macro_tags(&n)}
            " · {label}"
        },
        _ => rsx! {},
    }
}

#[component]
pub(super) fn FoodDetail(
    food: Food,
    on_back: EventHandler<()>,
    /// A suggested portion can contain several servings, e.g. pizza slices.
    #[props(default)]
    initial_amount: Option<Amount>,
    #[props(default)] previous: Option<Portion>,
    /// A logged entry of this food to edit: the keypad starts at its amount
    /// and `on_save` replaces Log and Add.
    #[props(default)]
    editing: Option<LogEntry>,
    #[props(default)] on_save: Option<EventHandler<PlateItem>>,
    /// Offers "Copy to my foods", to make an editable copy.
    #[props(default)]
    on_copy: Option<EventHandler<Food>>,
) -> Element {
    let state = use_context::<AppState>();
    use_back_handler(move |_| on_back.call(()));
    let coach = use_context::<Memo<CoachSnapshot>>();
    // A menu item can have parts left off, such as its mayo. What's shown
    // and logged is then the item without them.
    let menu_item = crate::eat_out::item(&food.id).filter(|i| !i.parts.is_empty());
    let mut left_off = use_signal(|| crate::eat_out::left_off(&food.id));
    let food = Rc::new(match menu_item {
        Some(item) => item.without(&left_off()),
        None => food,
    });
    let servings_only = serving_only(state, &food);
    let mut units = keypad::units(&food);
    if servings_only {
        units.retain(|unit| matches!(unit, keypad::Unit::Serving(_)));
    }
    let start = editing
        .as_ref()
        .and_then(|e| Portion::from_label(&food, &e.amount))
        .map(|p| (p.qty, p.unit))
        .or_else(|| {
            initial_amount.map(|amount| match amount {
                Amount::Servings { index, count } => {
                    (crate::foods::fmt_qty(count), keypad::Unit::Serving(index))
                }
                Amount::Grams(g) => (crate::foods::fmt_qty(g), keypad::Unit::Grams),
            })
        })
        .or_else(|| previous.as_ref().map(|p| (p.qty.clone(), p.unit)))
        .filter(|(_, u)| units.contains(u));
    // Foods without named servings start at 100 g rather than 1 g.
    let default_qty = if food.servings.is_empty() { "100" } else { "1" };
    let mut qty = use_signal(|| {
        start
            .as_ref()
            .map_or_else(|| default_qty.to_string(), |(q, _)| q.clone())
    });
    let mut fresh = use_signal(|| true);
    let mut unit = use_signal(|| start.as_ref().map_or(units[0], |(_, u)| *u));

    let item = keypad::item_for(&food, &qty(), unit()).map(|i| display_item(i, servings_only));
    let last = previous
        .as_ref()
        .is_some_and(|p| p.qty == qty() && p.unit == unit());
    let date = editing
        .as_ref()
        .map_or_else(|| state.plate.read().date, |e| e.date);
    let target = coach.read().target_for(date);

    let per = item
        .as_ref()
        .map(|i| i.nutrients.clone())
        .unwrap_or_default();
    let kcal = per.get_or_zero(Nutrient::Energy);
    // Share of the energy coming from each macro. Carbs use net carbs: fibre
    // contributes little energy, and including it pushes the total past 100%.
    let protein_kcal = per.get_or_zero(Nutrient::Protein) * KCAL_PER_G_PROTEIN;
    let fat_kcal = per.get_or_zero(Nutrient::Fat) * KCAL_PER_G_FAT;
    let carbs_kcal = per.net_carbs().unwrap_or(0.0) * KCAL_PER_G_CARBS;
    let macro_total = protein_kcal + fat_kcal + carbs_kcal;
    let share = |part: f64| {
        if macro_total > 0.0 {
            part / macro_total * 100.0
        } else {
            0.0
        }
    };
    let headline = [
        (
            "Protein",
            per.get_or_zero(Nutrient::Protein),
            share(protein_kcal),
            "protein",
        ),
        (
            "Fat",
            per.get_or_zero(Nutrient::Fat),
            share(fat_kcal),
            "fat",
        ),
        (
            "Carbs",
            per.get_or_zero(Nutrient::Carbs),
            share(carbs_kcal),
            "carbs",
        ),
    ];
    let impact = [
        ("Energy", kcal / target.kcal.max(1.0)),
        (
            "Protein",
            per.get_or_zero(Nutrient::Protein) / target.protein_g.max(1.0),
        ),
        (
            "Fat",
            per.get_or_zero(Nutrient::Fat) / target.fat_g.max(1.0),
        ),
        (
            "Carbs",
            per.get_or_zero(Nutrient::Carbs) / target.carbs_g.max(1.0),
        ),
    ];
    let nutrient_rows: Vec<(String, String)> = per
        .iter()
        .map(|(n, v)| {
            (
                n.name().to_string(),
                if n == Nutrient::Energy {
                    format!(
                        "{} {}",
                        fmt1(prefs::energy_value(v)),
                        prefs::energy_symbol()
                    )
                } else {
                    format!("{} {}", fmt1(v), n.unit().symbol())
                },
            )
        })
        .collect();

    let shown_qty = if qty().is_empty() {
        "0".to_string()
    } else {
        qty()
    };
    let amount_detail = match &item {
        Some(i) => i.amount.clone(),
        None => "Enter an amount like 1, 1.5 or 1 1/2".to_string(),
    };
    let mut press = move |key: Key| {
        qty.set(keypad::apply_key(&qty(), key, fresh()));
        fresh.set(false);
    };
    let keys: [(&str, &str, Key); 12] = [
        ("1", "1", Key::Digit(1)),
        ("2", "2", Key::Digit(2)),
        ("3", "3", Key::Digit(3)),
        ("/", "Fraction", Key::Slash),
        ("4", "4", Key::Digit(4)),
        ("5", "5", Key::Digit(5)),
        ("6", "6", Key::Digit(6)),
        ("␣", "Space", Key::Space),
        ("7", "7", Key::Digit(7)),
        ("8", "8", Key::Digit(8)),
        ("9", "9", Key::Digit(9)),
        ("⌫", "Delete", Key::Backspace),
    ];
    let add = item.clone();
    let log_now = item.clone();
    let save = item.clone();
    let can_log = can_log_plate(state);
    let has_plate = !state.plate.read().items.is_empty();

    rsx! {
        button { class: "link-btn", onclick: move |_| on_back.call(()),
            Icon { name: "left" }
            if editing.is_some() { "Cancel" } else { "Results" }
        }
        div { class: "detail-title-row",
            h2 { class: "detail-title", "{food.name}" }
            if !food.id.is_empty() {
                {
                    let starred = state.is_favorite(&food.id);
                    let star = if starred { "favorite-fill" } else { "favorite" };
                    let star_food = food.clone();
                    rsx! {
                        button {
                            class: if starred { "icon-btn star active" } else { "icon-btn star" },
                            aria_label: if starred { "Remove from favorites" } else { "Add to favorites" },
                            aria_pressed: "{starred}",
                            onclick: move |_| state.toggle_favorite(&star_food),
                            Icon { name: star }
                        }
                    }
                }
            }
        }
        if let Some(brand) = &food.brand {
            p { class: "muted detail-brand", "{brand}" }
        }
        if let Some(item) = menu_item {
            div { class: "leave-off",
                span { class: "muted small", "Leave off" }
                div { class: "chip-row",
                    for part in &item.parts {
                        {
                            let key = part.key.clone();
                            let on = left_off.read().contains(&key);
                            rsx! {
                                button {
                                    key: "{key}",
                                    class: if on { "chip active" } else { "chip" },
                                    aria_pressed: "{on}",
                                    onclick: move |_| {
                                        let mut keys = left_off.write();
                                        if on {
                                            keys.retain(|k| k != &key);
                                        } else {
                                            keys.push(key.clone());
                                        }
                                    },
                                    "{part.name} "
                                    span { class: "chip-note", "−{super::eat_out::saving(part)}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(on_copy) = on_copy {
            {
                let copy = (*food).clone();
                rsx! {
                    button {
                        class: "link-btn copy-food",
                        onclick: move |_| on_copy.call(copy.clone()),
                        Icon { name: "copy" }
                        "Copy to my foods"
                    }
                }
            }
        }
        div { class: "detail-headline",
            div { class: "big-kcal",
                span { class: "num", {prefs::energy(kcal)} }
                span { class: "muted", {prefs::energy_symbol()} }
            }
            for (label , grams , pct , class) in headline {
                div { key: "{label}", class: "headline-macro {class}",
                    span { class: "num", {fmt1(grams)} }
                    span { class: "muted", "{label} · {pct:.0}%" }
                }
            }
        }
        if state.recipe_edit.read().is_none() {
            h3 { class: "section-title", "Share of daily targets" }
            div { class: "impact",
                for (label , fraction) in impact {
                    div { key: "{label}", class: "impact-item",
                        super::Ring { fraction, size: 48, tone: impact_tone(label) }
                        span { class: "impact-pct", "{fraction * 100.0:.0}%" }
                        span { class: "muted", "{label}" }
                    }
                }
            }
        }
        h3 { class: "section-title", "Nutrients" }
        table { class: "nutrients",
            tbody {
                for (name , value) in nutrient_rows {
                    tr { key: "{name}",
                        td { "{name}" }
                        td { class: "num", "{value}" }
                    }
                }
            }
        }
        div { class: "keypad-dock",
            div { class: "amount-display", "aria-live": "polite",
                span { class: if fresh() { "qty-text fresh" } else { "qty-text" }, "{shown_qty}" }
                if last && (qty() != default_qty || unit() != units[0]) {
                    {
                        let default_unit = units[0];
                        rsx! {
                            button { class: "portion-reset", aria_label: "Reset last portion to default",
                                onclick: move |_| {
                                    qty.set(default_qty.into());
                                    unit.set(default_unit);
                                    fresh.set(true);
                                },
                                "Reset"
                            }
                        }
                    }
                }
                span { class: if item.is_some() { "amount-detail" } else { "amount-detail error" }, "{amount_detail}" }
            }
            div { class: "unit-chips", role: "radiogroup", aria_label: "Unit",
                for u in units {
                    {
                        let chip_food = food.clone();
                        let label = keypad::unit_label(&food, u);
                        rsx! {
                            button {
                                key: "{u:?}",
                                role: "radio",
                                aria_checked: "{unit() == u}",
                                class: if unit() == u { "chip active" } else { "chip" },
                                onclick: move |_| {
                                    let from = unit();
                                    if from != u {
                                        if let Some(converted) = keypad::convert(&chip_food, &qty(), from, u) {
                                            qty.set(converted);
                                        }
                                        unit.set(u);
                                        fresh.set(true);
                                    }
                                },
                                "{label}"
                            }
                        }
                    }
                }
            }
            div { class: "keypad",
                for (text , label , key) in keys {
                    button { key: "{label}", aria_label: "{label}", onclick: move |_| press(key), "{text}" }
                }
                button { aria_label: "Decimal point", onclick: move |_| press(Key::Dot), "." }
                button { aria_label: "0", onclick: move |_| press(Key::Digit(0)), "0" }
                if let Some(on_save) = on_save {
                    button {
                        class: "key-add key-save",
                        disabled: save.is_none(),
                        onclick: move |_| {
                            if let Some(item) = save.clone() {
                                on_save.call(item);
                            }
                        },
                        "Save"
                    }
                } else {
                    if can_log {
                        button {
                            class: "key-log",
                            disabled: log_now.is_none(),
                            onclick: move |_| {
                                if let Some(item) = log_now.clone() {
                                    if has_plate {
                                        state.add_to_plate(item);
                                        state.log_plate();
                                    } else {
                                        state.log_serving(item);
                                    }
                                }
                            },
                            if has_plate { "Log all" } else { "Log" }
                        }
                    }
                    button {
                        class: if can_log { "key-add" } else { "key-add key-save" },
                        disabled: add.is_none(),
                        onclick: move |_| {
                            if let Some(item) = add.clone() {
                                state.add_to_plate(item);
                                on_back.call(());
                            }
                        },
                        "Add"
                    }
                }
            }
        }
    }
}

fn parse_number(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

/// Keep unfinished fields in this logger session when switching tools.
#[derive(Clone, Copy, PartialEq)]
struct QuickFields {
    name: Signal<String>,
    kcal: Signal<String>,
    protein: Signal<String>,
    fat: Signal<String>,
    carbs: Signal<String>,
    alcohol: Signal<String>,
}

impl QuickFields {
    fn new(inputs: [String; 6]) -> Self {
        let [name, kcal, protein, fat, carbs, alcohol] = inputs.map(Signal::new);
        Self {
            name,
            kcal,
            protein,
            fat,
            carbs,
            alcohol,
        }
    }

    fn all(self) -> [Signal<String>; 6] {
        [
            self.name,
            self.kcal,
            self.protein,
            self.fat,
            self.carbs,
            self.alcohol,
        ]
    }

    fn started(self) -> bool {
        self.all().iter().any(|s| !s.read().trim().is_empty())
    }

    fn suggest_name(mut self, name: &str) {
        if !self.started() {
            self.name.set(name.to_string());
        }
    }

    fn clear(self) {
        for mut field in self.all() {
            field.set(String::new());
        }
    }
}

#[component]
fn BackToSearch(on_back: EventHandler<()>) -> Element {
    use_back_handler(move |_| on_back.call(()));
    rsx! {
        button { class: "link-btn", onclick: move |_| on_back.call(()),
            Icon { name: "left" } "Search"
        }
    }
}

#[component]
fn QuickAdd(
    fields: QuickFields,
    count: usize,
    editing_recipe: bool,
    on_recipe: EventHandler<()>,
    from_search: bool,
    on_search: EventHandler<()>,
) -> Element {
    let state = use_context::<AppState>();
    let QuickFields {
        mut name,
        kcal,
        protein,
        fat,
        carbs,
        alcohol,
    } = fields;
    let started = fields.started();

    let parsed = [protein(), fat(), carbs(), alcohol()].map(|value| {
        if value.trim().is_empty() {
            Some(0.0)
        } else {
            parse_number(&value)
        }
    });
    let [p, f, c, a] = parsed.map(|v| v.unwrap_or_default());
    let contributions = [
        ("protein", p * KCAL_PER_G_PROTEIN),
        ("fat", f * KCAL_PER_G_FAT),
        ("carbs", c * KCAL_PER_G_CARBS),
        ("kcal", a * openmacro_core::nutrients::KCAL_PER_G_ALCOHOL),
    ];
    let macro_kcal: f64 = contributions.iter().map(|(_, amount)| amount).sum();
    let manual = parse_number(&kcal()).map(prefs::kcal_from_input);
    let invalid = parsed.contains(&None)
        || (!kcal.read().trim().is_empty() && manual.is_none())
        || !macro_kcal.is_finite();
    let energy = manual.or((macro_kcal > 0.0).then_some(macro_kcal));
    let draft = energy.filter(|_| !invalid).map(|energy| {
        let label = name();
        let nutrients = NutrientProfile::from_macros(energy, p, f, c);
        PlateItem {
            food_id: None,
            name: if label.trim().is_empty() {
                "Quick add".into()
            } else {
                label.trim().to_string()
            },
            amount: "1 entry".into(),
            nutrients: if a > 0.0 {
                nutrients.with(Nutrient::Alcohol, a)
            } else {
                nutrients
            },
            grams: None,
        }
    });
    // Remount the form only when clearing or staging an item. Writing a
    // previous value back on each edit can overwrite faster native input.
    let mut revision = use_signal(|| 0u32);
    let clear = use_callback(move |_| {
        fields.clear();
        revision += 1;
    });
    let to_add = draft.clone();
    let add_button = rsx! {
        button {
            disabled: to_add.is_none(),
            onclick: move |_| {
                if let Some(item) = to_add.clone() {
                    state.add_to_plate(item);
                    clear.call(());
                }
            },
            "Add to plate"
        }
    };

    rsx! {
        for version in [revision()] {
            div { key: "{version}", class: "sheet-body quick-form",
                div { class: "quick-tools",
                    if from_search {
                        BackToSearch { on_back: on_search }
                    } else {
                        strong { "Quick Add" }
                    }
                    button { class: "link-btn", disabled: !started, onclick: move |_| clear.call(()), "Clear form" }
                }
                label { class: "field",
                    span { "Name " span { class: "muted", "(optional)" } }
                    input {
                        r#type: "text",
                        placeholder: "Quick add",
                        initial_value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                NumberField { label: "Energy", unit: prefs::energy_symbol(), value: kcal }
                div { class: "field-grid",
                    NumberField { label: "Protein", unit: "g", value: protein }
                    NumberField { label: "Fat", unit: "g", value: fat }
                    NumberField { label: "Carbs", unit: "g", value: carbs }
                    NumberField { label: "Alcohol", unit: "g", value: alcohol }
                }
                div { class: "quick-compare", aria_live: "polite",
                    if invalid {
                        p { class: "error", "Use positive numbers or zero. Leave unknown values blank." }
                    } else {
                        div { class: "quick-sum", "Energy from macros" b { {prefs::energy_text(macro_kcal)} } }
                        div { class: "quick-ticks", aria_hidden: "true",
                            for (tone, amount) in contributions {
                                i { key: "{tone}", class: "{tone}", flex_grow: "{amount}" }
                            }
                        }
                        if let Some(entered) = manual {
                            if macro_kcal > 0.0 && prefs::energy(entered) != prefs::energy(macro_kcal) {
                                p { "Using the entered value of " {prefs::energy_text(entered)} " for this entry." }
                            }
                        } else {
                            p { "Leave energy blank to calculate it from your macros." }
                        }
                    }
                }
                if count > 1 && !editing_recipe && !started {
                    button { onclick: move |_| on_recipe.call(()), "Save as recipe" }
                }
            }
        }
        if count == 0 && !editing_recipe {
            footer { class: "sheet-footer plate-actions",
                div { class: "plate-buttons",
                    {add_button}
                    button {
                        class: "primary",
                        disabled: draft.is_none(),
                        onclick: move |_| {
                            if let Some(item) = draft.clone() {
                                state.log_serving(item);
                            }
                        },
                        "Log now"
                    }
                }
            }
        } else {
            PlateActions {
                count, editing_recipe, on_recipe,
                unfinished: started && draft.is_none(),
                quick_item: draft,
                {add_button}
            }
        }
    }
}

#[component]
pub(super) fn NumberField(
    label: &'static str,
    unit: &'static str,
    value: Signal<String>,
) -> Element {
    let mut value = value;
    rsx! {
        label { class: "field",
            span { "{label}" }
            div { class: "field-input",
                input {
                    r#type: "text",
                    "inputmode": "decimal",
                    aria_label: "{label} ({unit})",
                    initial_value: "{value}",
                    oninput: move |e| value.set(e.value()),
                }
                span { class: "unit", "{unit}" }
            }
        }
    }
}

/// The symbol beside each way of adding food.
fn tab_icon(tab: Tab) -> &'static str {
    match tab {
        Tab::Search => "search",
        Tab::Scan => "barcode",
        Tab::Ai => "sparkles",
        Tab::EatOut => "utensils",
        Tab::QuickAdd => "bolt",
        Tab::Library => "book",
    }
}

/// The colour of a macro's impact ring; calories use the accent.
fn impact_tone(label: &str) -> &'static str {
    match label {
        "Protein" => "protein",
        "Fat" => "fat",
        "Carbs" => "carbs",
        _ => "",
    }
}
