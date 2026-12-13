//! Diary and favorite shortcuts on an empty food search.

use dioxus::prelude::*;
use openmacro_core::food::Food;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};

use super::{
    AppState, FoundFood, Icon, ResultSection, food_icon, hour_label, macro_tags, prefs,
    use_back_handler,
};
use crate::repeat_meals::{self, Meal};

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Shelf {
    #[default]
    Recent,
    Favorites,
}

/// A review can be opened from the first card or from the full list.
#[derive(Default)]
pub(super) struct MealDialogs {
    list: bool,
    review: Option<Meal>,
}

fn can_log_now(state: AppState) -> bool {
    state.plate.read().items.is_empty()
        && state.recipe_edit.read().is_none()
        && !crate::components::ai_log::pending()
}

fn repeat_meal(state: AppState, meal: Meal, instant: bool) {
    if instant {
        state.repeat_meal(&meal.entries);
    } else {
        state.stage_meal(&meal.entries);
    }
}

fn suggestions(state: AppState) -> Vec<Meal> {
    let plate = state.plate.read();
    repeat_meals::recent(&state.log.read(), plate.date, plate.hour, 15)
}

#[component]
pub(super) fn Shortcuts(
    recent: Vec<FoundFood>,
    hint: String,
    mut shelf: Signal<Shelf>,
    on_search: EventHandler<String>,
    mut dialogs: Signal<MealDialogs>,
    on_select: EventHandler<Food>,
) -> Element {
    let state = use_context::<AppState>();
    let plate = state.plate.read();
    let instant = can_log_now(state);
    let favorites = state.favorites.read();
    let meals = suggestions(state);
    let count = favorites.len();
    let show_recent = shelf() == Shelf::Recent;
    let star = if show_recent {
        "favorite"
    } else {
        "favorite-fill"
    };
    rsx! {
        if show_recent && let Some(meal) = meals.first() {
            div { class: "repeat-heading",
                h3 { "Repeat a meal" }
                if meals.len() > 1 {
                    button { class: "link-btn", onclick: move |_| dialogs.write().list = true,
                        "View all" Icon { name: "right" }
                    }
                }
            }
            MealCard { meal: meal.clone(), instant,
                on_view: move |meal| dialogs.write().review = Some(meal),
                on_repeat: move |meal| repeat_meal(state, meal, instant),
            }
        }
        nav { class: "food-shelf", aria_label: "Food shortcuts",
            button { aria_pressed: "{show_recent}", onclick: move |_| shelf.set(Shelf::Recent),
                Icon { name: "repeat" } "Recent"
            }
            button { aria_pressed: "{!show_recent}", onclick: move |_| shelf.set(Shelf::Favorites),
                Icon { name: star } "Favorites"
                if count > 0 { span { aria_live: "polite", "{count}" } }
            }
        }
        if show_recent {
            if recent.is_empty() {
                if state.log.read().is_empty() {
                    section { class: "starter-search",
                        h3 { "Try a search" }
                        div {
                            for (term, art) in examples(plate.hour) {
                                button { key: "{term}", aria_label: "Search for {term}",
                                    onclick: move |_| on_search.call(term.to_string()),
                                    {food_icon(art)}
                                    "{term}"
                                }
                            }
                        }
                        p { "Foods you log will appear in Recent." }
                    }
                }
                p { class: "muted pad", "{hint}" }
            } else {
                ResultSection { title: "", foods: recent, on_select }
            }
        } else if favorites.is_empty() {
            div { class: "empty-favorites",
                Icon { name: "favorite" }
                h3 { "Save your go-to foods" }
                p { "Open a food and tap the star, or open a recent meal to save it here." }
            }
        } else {
            ResultSection { title: "", foods: favorites.iter().cloned().map(|food| FoundFood { food, source: "Favorite" }).collect(), on_select }
        }
    }
}

// Keep fixed dialogs outside the clipped search viewport, including after scrolling.
#[component]
pub(super) fn MealOverlays(mut dialogs: Signal<MealDialogs>, mut shelf: Signal<Shelf>) -> Element {
    let state = use_context::<AppState>();
    let current = dialogs.read();
    let instant = can_log_now(state);
    rsx! {
        if current.list {
            MealList { meals: suggestions(state), instant,
                on_view: move |meal| dialogs.write().review = Some(meal),
                on_repeat: move |meal| {
                    repeat_meal(state, meal, instant);
                    dialogs.set(MealDialogs::default());
                },
                on_close: move |_| dialogs.write().list = false,
            }
        }
        if let Some(meal) = current.review.clone() {
            MealReview { meal, instant,
                on_close: move |_| dialogs.write().review = None,
                on_done: move |saved| {
                    dialogs.set(MealDialogs::default());
                    if saved { shelf.set(Shelf::Favorites); }
                },
            }
        }
    }
}

/// These open ordinary search results and never add a sample portion.
fn examples(hour: u32) -> [(&'static str, &'static str); 6] {
    if (4..11).contains(&hour) {
        [
            ("Oats", "Oats"),
            ("Egg", "Egg, whole"),
            ("Coffee", "Coffee"),
            ("Banana", "Banana"),
            ("Avocado", "Avocado"),
            ("Yogurt", "Yogurt"),
        ]
    } else {
        [
            ("Chicken", "Chicken breast"),
            ("Rice", "White rice"),
            ("Salmon", "Salmon"),
            ("Pasta", "Pasta"),
            ("Broccoli", "Broccoli"),
            ("Avocado", "Avocado"),
        ]
    }
}

pub(super) fn meal_art<'a>(names: impl Iterator<Item = &'a str>) -> Element {
    rsx! {
        span { class: "meal-art", aria_hidden: "true",
            for name in names.take(3) { {food_icon(name)} }
        }
    }
}

fn source_time(meal: &Meal) -> String {
    let day = match (crate::state::today() - meal.date).num_days() {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ => meal.date.format("%a %-d %b").to_string(),
    };
    format!(
        "{} · {} · {} items",
        day,
        hour_label(meal.hour),
        meal.entries.len()
    )
}

fn meal_summary(meal: &Meal) -> Element {
    let totals: NutrientProfile = meal.entries.iter().map(|e| &e.nutrients).sum();
    rsx! {
        div { class: "meal-summary",
            b { {prefs::energy_text(totals.get_or_zero(Nutrient::Energy))} }
            span { {macro_tags(&totals)} }
        }
    }
}

#[component]
fn MealCard(
    meal: Meal,
    instant: bool,
    on_view: EventHandler<Meal>,
    on_repeat: EventHandler<Meal>,
) -> Element {
    let view = meal.clone();
    let action = if instant { "Log" } else { "Add" };
    let time = source_time(&meal);
    rsx! {
        article { class: "repeat-card",
            button { class: "repeat-main", onclick: move |_| on_view.call(view.clone()),
                {meal_art(meal.entries.iter().map(|e| e.name.as_str()))}
                div { class: "repeat-info",
                    strong { "{meal.title}" }
                    span { class: "repeat-time", "{time}" }
                    {meal_summary(&meal)}
                }
            }
            button { class: "primary repeat-action", aria_label: "{action} {meal.title}, {time}",
                onclick: move |_| on_repeat.call(meal.clone()), "{action}"
            }
        }
    }
}

#[component]
fn MealList(
    meals: Vec<Meal>,
    instant: bool,
    on_view: EventHandler<Meal>,
    on_repeat: EventHandler<Meal>,
    on_close: EventHandler<()>,
) -> Element {
    use_back_handler(move |_| on_close.call(()));
    rsx! {
        div { class: "sheet-backdrop meal-overlay", onclick: move |_| on_close.call(()),
            section { class: "sheet sheet-short meal-list", role: "dialog", aria_modal: "true", aria_label: "Recent meals",
                onclick: move |e| e.stop_propagation(),
                onkeydown: move |e| if e.key() == Key::Escape { on_close.call(()); },
                header { class: "sheet-header",
                    h2 { "Recent meals" }
                    button { class: "icon-btn", aria_label: "Close recent meals", onclick: move |_| on_close.call(()), Icon { name: "close" } }
                }
                div { class: "sheet-body",
                    for meal in meals {
                        MealCard { meal, instant, on_view, on_repeat }
                    }
                }
            }
        }
    }
}

#[component]
fn MealReview(
    meal: Meal,
    instant: bool,
    on_close: EventHandler<()>,
    on_done: EventHandler<bool>,
) -> Element {
    let state = use_context::<AppState>();
    let mut saving = use_signal(|| false);
    let mut name = use_signal(|| meal.title.clone());
    let mut close = move |_| {
        if saving() {
            saving.set(false)
        } else {
            on_close.call(())
        }
    };
    use_back_handler(close);
    let duplicate = state.meal_name_taken(&name.read());
    let plate = state.plate.read();
    let destination = format!(
        "{} · {}",
        plate.date.format("%a %-d %b"),
        hour_label(plate.hour)
    );
    let add = meal.entries.clone();
    let save = meal.entries.clone();
    rsx! {
        div { class: "sheet-backdrop meal-overlay", onclick: move |_| on_close.call(()),
            section { class: "sheet sheet-short meal-review", role: "dialog", aria_modal: "true", aria_label: "Review meal",
                onclick: move |e| e.stop_propagation(),
                onkeydown: move |e| if e.key() == Key::Escape { close(()); },
                header { class: "sheet-header",
                    button { class: "icon-btn", aria_label: "Back", onclick: move |_| close(()), Icon { name: "left" } }
                    h2 { if saving() { "Save meal" } else { "Review meal" } }
                    if !saving() {
                        button { class: "link-btn save-meal", onclick: move |_| saving.set(true),
                            Icon { name: "favorite" } "Save"
                        }
                    }
                }
                div { class: "sheet-body",
                    if saving() {
                        label { class: "meal-name", "Meal name"
                            input { initial_value: "{name}", oninput: move |e| name.set(e.value()) }
                        }
                        if duplicate {
                            p { class: "error", "Choose a different name. This one is already in your library." }
                        } else {
                            p { class: "muted", "Saves all {meal.entries.len()} items as one serving. Edit the recipe in Library." }
                        }
                    } else {
                        h3 { "{meal.title}" }
                        div { class: "repeat-time", {source_time(&meal)} }
                    }
                    {meal_summary(&meal)}
                    ul { class: "results",
                        for item in &meal.entries {
                            li { class: "result meal-ingredient", key: "{item.id}",
                                {food_icon(&item.name)}
                                div {
                                    strong { "{item.name}" }
                                    span { "{item.amount}" }
                                }
                                b { {prefs::energy_text(item.nutrients.get_or_zero(Nutrient::Energy))} }
                            }
                        }
                    }
                }
                footer { class: "sheet-footer",
                    if saving() {
                        button { class: "primary save-favorite", disabled: name.read().trim().is_empty() || duplicate,
                            onclick: move |_| {
                                if state.save_meal(&name.read(), &save).is_some() {
                                    on_done.call(true);
                                }
                            },
                            Icon { name: "favorite-fill" } "Save to favorites"
                        }
                    } else {
                        span { class: "muted", "{destination}" }
                        div {
                            button { class: "stage-meal",
                                onclick: move |_| { state.stage_meal(&add); on_done.call(false); },
                                "Add to plate"
                            }
                            if instant {
                                button { class: "primary log-meal",
                                    onclick: move |_| { state.repeat_meal(&meal.entries); on_done.call(false); },
                                    "Log meal"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_search_examples_have_art_and_web_results() {
        use crate::food_icon::{Picture, food_icon};
        for hour in [7, 13, 19] {
            for (term, art) in examples(hour) {
                assert!(matches!(food_icon(art), Picture::Art(_)), "{art}");
                assert!(
                    !crate::foods::search(&crate::foods::FOODS, term).is_empty(),
                    "{term}"
                );
            }
        }
    }
}
