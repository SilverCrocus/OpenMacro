//! The Library tab: the user's own foods, and the form to create one.

use dioxus::prelude::*;
use openmacro_core::food::{Food, FoodSource};
use openmacro_core::nutrients::Nutrient;

use super::{Icon, food_icon, logger, macro_tags};
use crate::back::use_back_handler;
use crate::custom_food::{self, Basis, Input, LabelStyle};
use crate::food_search::FoodRegion;
use crate::foods::plate_item;
use crate::state::AppState;

#[component]
pub fn LibraryTab(
    on_select: EventHandler<Food>,
    new_barcode: Signal<Option<String>>,
    plate_busy: bool,
) -> Element {
    let state = use_context::<AppState>();
    let portions = use_context::<Memo<crate::portions::Portions>>();
    let mut creating = use_signal(|| false);
    let mut editing = use_signal(|| None::<Food>);
    let mut deleting = use_signal(|| None::<Food>);
    let mut new_barcode = new_barcode;
    let filter = use_signal(String::new);
    // Every word of the filter must appear in the name or brand.
    let words: Vec<String> = filter()
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    let matches = move |food: &Food| {
        let text = format!(
            "{} {}",
            food.name,
            food.brand.as_deref().unwrap_or_default()
        )
        .to_lowercase();
        words.iter().all(|w| text.contains(w.as_str()))
    };
    let all_foods = state.custom_foods.read().clone();
    let has_foods = !all_foods.is_empty();
    let foods: Vec<Food> = all_foods.into_iter().filter(|f| matches(f)).collect();
    let favorites: Vec<Food> = state
        .favorites
        .read()
        .iter()
        .filter(|f| matches(f))
        .cloned()
        .collect();

    if let Some(food) = editing() {
        return rsx! {
            CustomFoodForm { barcode: String::new(), existing: Some(food), on_done: move |_| editing.set(None) }
        };
    }
    if creating() || new_barcode().is_some() {
        return rsx! {
            CustomFoodForm {
                barcode: new_barcode().unwrap_or_default(),
                on_done: move |_| {
                    creating.set(false);
                    new_barcode.set(None);
                },
            }
        };
    }

    // Leave the filter visible if the last matching food is removed.
    let filtering = !filter.read().is_empty();
    if !has_foods && state.favorites.read().is_empty() && !filtering {
        return rsx! {
            section { class: "library-empty",
                h2 { "Your foods" }
                RecipeBook {}
                h3 { "Add your first food" }
                p { "Can’t find a local product or a homemade dish? Create it once and it’ll appear here and in search." }
                button { class: "primary", onclick: move |_| creating.set(true),
                    Icon { name: "plus" }
                    "New food"
                }
                div { class: "recipe-hint",
                    Icon { name: "book" }
                    div {
                        strong { "Saving a recipe?" }
                        p {
                            "Add at least two ingredients to your plate, then tap "
                            strong { "Save as recipe" }
                            "."
                        }
                    }
                }
            }
        };
    }

    rsx! {
        logger::SearchBox { query: filter, label: "Filter your foods" }
        if !favorites.is_empty() {
            logger::ResultSection { title: "Favorites", foods: favorites.into_iter()
                .map(|food| crate::food_search::FoundFood { food, source: "Favorite" }).collect(), on_select }
        }
        div { class: "library-head",
            h3 { class: "section-title", "Your foods" }
            button { class: "chip", onclick: move |_| creating.set(true),
                Icon { name: "plus" }
                "New food"
            }
        }
        if foods.is_empty() && filtering {
            p { class: "muted pad", "No custom foods match \"{filter}\"." }
        } else if foods.is_empty() {
            p { class: "muted pad",
                "Foods you create appear here and in search. To save a recipe, add at least two ingredients to your plate and tap Save as recipe."
            }
        }
        if plate_busy && foods.iter().any(|food| food.source == FoodSource::Recipe) {
            p { class: "recipe-busy", role: "status",
                if state.recipe_edit.read().is_some() {
                    "Add or remove ingredients above, then tap Update recipe."
                } else {
                    "Finish or discard your draft before editing a recipe."
                }
            }
        }
        ul { class: "results library-items",
            for food in foods {
                {
                    let summary = {
                        match logger::serving_for(state, &food, &portions.read()).0 {
                            Some(item) => rsx! {
                                if food.source == FoodSource::Recipe {
                                    "Recipe · "
                                }
                                {crate::prefs::energy_text(item.nutrients.get_or_zero(Nutrient::Energy))}
                                " · "
                                {macro_tags(&item.nutrients)}
                                " · {item.amount}"
                            },
                            _ => rsx! {},
                        }
                    };
                    let open = food.clone();
                    let change = food.clone();
                    rsx! {
                        li { key: "{food.id}", class: "result food-result",
                            button { class: "result-main", onclick: move |_| on_select.call(open.clone()),
                                {logger::result_art(state, &food)}
                                div { class: "result-info",
                                    div { class: "entry-name", "{food.name}" }
                                    div { class: "entry-sub", {summary} }
                                    if let Some(brand) = &food.brand {
                                        div { class: "entry-origin", "{brand}" }
                                    }
                                }
                            }
                            button {
                                class: "icon-btn small",
                                aria_label: "Edit {food.name}",
                                disabled: plate_busy && food.source == FoodSource::Recipe,
                                onclick: move |_| {
                                    if change.source == FoodSource::Recipe {
                                        state.edit_recipe(&change.id);
                                    } else {
                                        editing.set(Some(change.clone()));
                                    }
                                },
                                Icon { name: "edit" }
                            }
                            button {
                                class: "icon-btn small",
                                aria_label: "Delete {food.name}",
                                disabled: state.recipe_edit.read().as_ref() == Some(&food.id),
                                aria_haspopup: "dialog",
                                onclick: move |_| deleting.set(Some(food.clone())),
                                Icon { name: "trash" }
                            }
                        }
                    }
                }
            }
        }
        if let Some(food) = deleting() {
            ConfirmDelete {
                food,
                on_close: move |_| {
                    // Close before unmounting so the browser can restore focus.
                    document::eval("document.querySelector('dialog.library-delete')?.close()");
                    deleting.set(None);
                }
            }
        }
    }
}

/// Keep the filtered list mounted underneath the native modal. Cancelling
/// should return to the same food without losing the search or scroll.
#[component]
fn ConfirmDelete(food: Food, on_close: EventHandler<()>) -> Element {
    let state = use_context::<AppState>();
    let kind = if food.source == FoodSource::Recipe {
        "recipe"
    } else {
        "food"
    };
    let favorite = state.is_favorite(&food.id);
    use_back_handler(move |_| on_close.call(()));
    rsx! {
        dialog {
            class: "library-delete",
            aria_labelledby: "library-delete-title",
            aria_describedby: "library-delete-info",
            onmounted: move |_| {
                document::eval("document.querySelector('dialog.library-delete')?.showModal()");
            },
            oncancel: move |_| on_close.call(()),
            h2 { id: "library-delete-title", "Delete “{food.name}”?" }
            p { class: "muted", id: "library-delete-info",
                if favorite {
                    "This removes the {kind} from Library and Favorites. "
                } else {
                    "This removes the {kind} from Library. "
                }
                "Your diary entries will stay."
            }
            div { class: "button-row",
                button { onclick: move |_| on_close.call(()), "Cancel" }
                button {
                    class: "delete-confirm",
                    onclick: move |_| {
                        state.delete_custom_food(&food.id);
                        on_close.call(());
                    },
                    "Delete {kind}"
                }
            }
        }
    }
}

/// Reuse the food illustrations that appear in the search results.
#[component]
fn RecipeBook() -> Element {
    rsx! {
        div { class: "recipe-book", aria_hidden: "true",
            svg { "viewBox": "0 0 300 226", fill: "none",
                ellipse { cx: "150", cy: "194", rx: "90", ry: "8", fill: "var(--surface)" }
                for (x, y, size, colour) in [
                    (55, 82, 0.7, "var(--fat)"),
                    (209, 40, 0.45, "var(--accent)"),
                    (173, 25, 0.85, "var(--accent)"),
                    (253, 120, 0.8, "var(--protein)"),
                    (46, 134, 0.5, "var(--accent)"),
                ] {
                    path {
                        key: "{x}",
                        transform: "translate({x} {y}) scale({size})",
                        d: "M0 -11Q1 -1 10 0Q1 1 0 11Q-1 1 -10 0Q-1 -1 0 -11",
                        fill: colour,
                    }
                }
                path { d: "M60 109Q110 99 150 119Q188 99 240 109V181Q240 185 236 185Q187 178 150 196Q110 178 64 185Q60 185 60 181Z", fill: "#4f66cc" }
                path { d: "M59 102Q108 92 150 112Q192 92 241 102V179Q191 170 150 190Q109 170 59 179Z", fill: "#819cfc" }
                path { d: "M65 100Q110 92 150 111Q190 92 235 100V174Q190 167 150 186Q110 167 65 174Z", fill: "#b5c5f4" }
                path { d: "M69 94Q109 89 150 108Q191 89 231 94V169Q191 165 150 183Q109 165 69 169Z", fill: "#d6e2ff" }
                path { d: "M74 88Q115 84 150 108V182Q116 160 74 164Z", fill: "#f7f8ff" }
                path { d: "M226 88Q185 84 150 108V182Q184 160 226 164Z", fill: "#eef2ff" }
                path { d: "M150 108L163 101Q158 144 162 175L150 182L139 176Q145 146 139 101Z", fill: "#899ddf", opacity: ".16" }
                path { d: "M176 96Q182 92 191 91V121L183 117L176 126Z", fill: "#ef739b" }
                path {
                    d: "M85 145Q103 144 129 153M85 152Q105 152 118 157M169 139Q194 128 214 130M169 148Q194 137 214 139M169 157Q188 148 202 148",
                    stroke: "#a1b0e0", stroke_width: "3.2", stroke_linecap: "round",
                }
            }
            span { class: "book-banana", {food_icon("Banana")} }
            span { class: "book-peanut", {food_icon("Peanut butter")} }
            span { class: "book-avocado", {food_icon("Avocado")} }
            span { class: "book-oats", {food_icon("Rolled oats")} }
        }
    }
}

/// A text field that reports edits without writing its value back, so fast
/// typing never loses characters.
#[component]
pub(super) fn Field(
    label: String,
    initial: String,
    numeric: bool,
    on_input: EventHandler<String>,
) -> Element {
    rsx! {
        label { class: "field",
            span { "{label}" }
            input {
                r#type: "text",
                "inputmode": if numeric { "decimal" } else { "text" },
                initial_value: "{initial}",
                oninput: move |e| on_input.call(e.value()),
            }
        }
    }
}

#[component]
pub(super) fn CustomFoodForm(
    barcode: String,
    on_done: EventHandler<()>,
    /// A search miss can start a new food and show the saved result in Search.
    #[props(default)]
    search_name: Option<String>,
    #[props(default)] on_created: Option<EventHandler<String>>,
    /// A saved food to edit instead of creating a new one.
    #[props(default)]
    existing: Option<Food>,
    /// A food to start a new one from, e.g. to adjust a database food.
    #[props(default)]
    template: Option<Food>,
) -> Element {
    let state = use_context::<AppState>();
    use_back_handler(move |_| on_done.call(()));
    let region = (state.region)();
    // The id being edited; a signal so `save` stays `Copy`.
    let editing = use_signal(|| existing.as_ref().map(|f| f.id.clone()));
    let mut form = use_signal(|| match existing.as_ref().or(template.as_ref()) {
        Some(food) => Input::from_food(food),
        None => Input {
            name: search_name.clone().unwrap_or_default(),
            barcode: barcode.clone(),
            serving_label: "serving".into(),
            label: if region == FoodRegion::Australia {
                LabelStyle::Australian
            } else {
                LabelStyle::UnitedStates
            },
            energy_in_kj: region == FoodRegion::Australia,
            ..Input::default()
        },
    });
    // What the fields start with; they aren't bound to `form` afterwards.
    let initial = use_hook(|| form.peek().clone());
    let mut error = use_signal(|| None::<String>);
    let current = form();

    let mut save = move |add: bool| match custom_food::build(&form()) {
        Ok(mut food) => {
            if let Some(id) = editing() {
                food.id = id;
                state.update_custom_food(food);
            } else {
                let saved = state.add_custom_food(food);
                if add {
                    if let Some(item) = plate_item(&saved, saved.default_amount()) {
                        state.add_to_plate(item);
                    }
                }
                if let Some(on_created) = on_created {
                    on_created.call(saved.name);
                }
            }
            on_done.call(());
        }
        Err(message) => error.set(Some(message)),
    };

    let per = match current.basis {
        Basis::Serving => "per serving",
        Basis::Per100g => "per 100 g",
        Basis::Per100ml => "per 100 ml",
    };
    let carbs_label = match current.label {
        LabelStyle::Australian => format!("Carbohydrate (g, {per})"),
        LabelStyle::UnitedStates => format!("Total carbohydrate (g, {per})"),
    };

    rsx! {
        button { class: "link-btn", onclick: move |_| on_done.call(()),
            Icon { name: "left" }
            if search_name.is_some() { "Search" } else { "Library" }
        }
        h2 { class: "detail-title",
            if existing.is_some() { "Edit food" } else { "New food" }
        }

        Field { label: "Name", initial: initial.name.clone(), numeric: false, on_input: move |v| form.write().name = v }
        Field { label: "Brand (optional)", initial: initial.brand.clone(), numeric: false, on_input: move |v| form.write().brand = v }
        Field {
            label: "Barcode (optional)",
            initial: initial.barcode.clone(),
            numeric: true,
            on_input: move |v| form.write().barcode = v,
        }

        div { class: "choice",
            span { class: "choice-label", "Nutrition is entered" }
            div { class: "segmented",
                for (value , text) in [(Basis::Serving, "Per serving"), (Basis::Per100g, "Per 100 g"), (Basis::Per100ml, "Per 100 ml")] {
                    button {
                        key: "{text}",
                        class: if current.basis == value { "active" },
                        onclick: move |_| form.write().basis = value,
                        "{text}"
                    }
                }
            }
        }
        div { class: "field-grid",
            Field {
                label: "Serving name",
                initial: initial.serving_label.clone(),
                numeric: false,
                on_input: move |v| form.write().serving_label = v,
            }
            Field {
                label: if current.basis == Basis::Serving { "Serving weight (g)" } else { "Serving weight (g, optional)" },
                initial: initial.serving_grams.clone(),
                numeric: true,
                on_input: move |v| form.write().serving_grams = v,
            }
        }

        div { class: "choice",
            span { class: "choice-label", "Label style" }
            div { class: "segmented",
                for (value , text) in [(LabelStyle::Australian, "Australian / NZ"), (LabelStyle::UnitedStates, "US")] {
                    button {
                        key: "{text}",
                        class: if current.label == value { "active" },
                        onclick: move |_| form.write().label = value,
                        "{text}"
                    }
                }
            }
        }

        div { class: "energy-row",
            Field {
                label: format!("Energy ({per})"),
                initial: initial.energy.clone(),
                numeric: true,
                on_input: move |v| form.write().energy = v,
            }
            div { class: "segmented small-units",
                button { class: if !current.energy_in_kj { "active" }, onclick: move |_| form.write().energy_in_kj = false, "kcal" }
                button { class: if current.energy_in_kj { "active" }, onclick: move |_| form.write().energy_in_kj = true, "kJ" }
            }
        }
        div { class: "field-grid",
            Field { label: format!("Protein (g, {per})"), initial: initial.protein.clone(), numeric: true, on_input: move |v| form.write().protein = v }
            Field { label: format!("Fat (g, {per})"), initial: initial.fat.clone(), numeric: true, on_input: move |v| form.write().fat = v }
            Field { label: "– saturated (g)", initial: initial.saturated.clone(), numeric: true, on_input: move |v| form.write().saturated = v }
            Field { label: carbs_label, initial: initial.carbs.clone(), numeric: true, on_input: move |v| form.write().carbs = v }
            Field { label: "– sugars (g)", initial: initial.sugars.clone(), numeric: true, on_input: move |v| form.write().sugars = v }
            Field { label: "Fibre (g)", initial: initial.fiber.clone(), numeric: true, on_input: move |v| form.write().fiber = v }
        }
        div { class: "energy-row",
            Field {
                label: if current.salt { "Salt (g)" } else { "Sodium (mg)" },
                initial: initial.sodium.clone(),
                numeric: true,
                on_input: move |v| form.write().sodium = v,
            }
            div { class: "segmented small-units",
                button { class: if !current.salt { "active" }, onclick: move |_| form.write().salt = false, "Sodium" }
                button { class: if current.salt { "active" }, onclick: move |_| form.write().salt = true, "Salt" }
            }
        }

        if let Some(message) = error() {
            p { class: "error", "{message}" }
        }
        div { class: "button-row form-actions",
            if existing.is_some() {
                button { onclick: move |_| on_done.call(()), "Cancel" }
                button { class: "primary", onclick: move |_| save(false), "Save" }
            } else {
                button { onclick: move |_| save(false), "Create" }
                button { class: "primary", onclick: move |_| save(true), "Create & add" }
            }
        }
    }
}
