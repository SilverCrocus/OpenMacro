//! Compare two menu portions against the same remaining daily targets.

use dioxus::prelude::*;
use openmacro_core::nutrients::Nutrient;
use openmacro_core::places::{Nearby, walk_minutes};

use super::{Icon, LogDish, meal_art, portion};
use crate::back::use_back_handler;
use crate::components::{dashboard::energy, fmt0, grouped};
use crate::nearby_meals::{Dish, Row};
use crate::prefs;

// Keep explicit picks that still match, then fill vacancies in ranking order.
fn selected_ids(current: &[i64], ranked: &[i64]) -> Vec<i64> {
    let mut ids = Vec::with_capacity(2);
    for &id in current
        .iter()
        .filter(|id| ranked.contains(id))
        .chain(ranked)
    {
        if !ids.contains(&id) {
            ids.push(id);
            if ids.len() == 2 {
                break;
            }
        }
    }
    ids
}

#[component]
pub(super) fn Compare(
    rows: Vec<Row>,
    mut pair: Signal<Vec<i64>>,
    kcal_left: f64,
    protein_left: f64,
    on_edit: EventHandler<Dish>,
    on_place: EventHandler<Nearby>,
) -> Element {
    let mut replacing = use_signal(|| None::<i64>);
    let choices: Vec<_> = rows
        .into_iter()
        .filter_map(|row| Some((row.near, row.dish?)))
        .collect();
    let ranked: Vec<_> = choices.iter().map(|(near, _)| near.place.id).collect();
    let ids = selected_ids(&pair.read(), &ranked);
    let meals: Vec<_> = ids
        .iter()
        .filter_map(|id| choices.iter().find(|(near, _)| near.place.id == *id))
        .collect();
    let can_swap = choices.len() > 2;
    let label = if prefs::energy_symbol() == "kcal" {
        "Calories"
    } else {
        "Energy"
    };
    let picker = replacing().and_then(|id| ids.iter().position(|&i| i == id));
    let single = meals.len() == 1;
    rsx! {
        div { class: "near-compare", class: if single { "pair-single" },
            div { class: "pair-grid",
                for (near, dish) in &meals {
                    div { key: "{near.place.id}", class: "pair-dish",
                        button {
                            class: "pair-view",
                            aria_label: "Adjust portion, {dish.food.name}, {portion(dish)}",
                            onclick: {
                                let dish = dish.clone();
                                move |_| on_edit.call(dish.clone())
                            },
                            {meal_art(dish)}
                            strong { "{dish.food.name}" }
                            span { {portion(dish)} }
                        }
                        button {
                            class: "pair-place",
                            aria_label: "View menu, {near.place.name}",
                            onclick: {
                                let near = near.clone();
                                move |_| on_place.call(near.clone())
                            },
                            span { {dish.food.brand.as_deref().unwrap_or(&near.place.name)} }
                            Icon { name: "right" }
                        }
                        if can_swap {
                            button {
                                class: "pair-swap",
                                aria_label: "Switch dish, {dish.food.name}",
                                onclick: {
                                    let id = near.place.id;
                                    move |_| replacing.set(Some(id))
                                },
                                Icon { name: "swap" }
                                "Switch dish"
                            }
                        }
                    }
                }
            }
            div { class: "pair-facts",
                {metric(&meals, "Walk", "", |n, _| rsx! { "{walk_minutes(n.metres)} min" })}
                {metric(&meals, label, "", |_, d| rsx! { "{energy(d.kcal())} {prefs::energy_symbol()}" })}
                {metric(&meals, "Protein", "pair-p", |_, d| rsx! { "{fmt0(d.protein())} g" })}
                {metric(&meals, "Fat", "pair-f", |_, d| rsx! { "{fmt0(d.nutrients.get_or_zero(Nutrient::Fat))} g" })}
                {metric(&meals, "Carbs", "pair-c", |_, d| rsx! { "{fmt0(d.nutrients.get_or_zero(Nutrient::Carbs))} g" })}
            }
            h3 { "After this meal" }
            div { class: "pair-after",
                {metric(&meals, label, "", |_, d| remaining(energy(kcal_left - d.kcal()), prefs::energy_symbol()))}
                {metric(&meals, "Protein", "pair-p", |_, d| remaining(grouped(fmt0(protein_left - d.protein())), "g"))}
            }
            div { class: "pair-grid pair-actions",
                for (near, dish) in &meals {
                    div { key: "{near.place.id}", role: "group", aria_label: "{dish.food.name}, {portion(dish)}",
                        LogDish { dish: dish.clone() }
                    }
                }
            }
        }
        if let Some(slot) = picker.filter(|_| can_swap) {
            DishPicker {
                choices: choices.iter().filter(|(near, _)| !ids.contains(&near.place.id)).cloned().collect(),
                on_close: move |_| replacing.set(None),
                on_choose: move |id| {
                    let mut updated = ids.clone();
                    updated[slot] = id;
                    pair.set(updated);
                    replacing.set(None);
                },
            }
        }
    }
}

fn metric(
    meals: &[&(Nearby, Dish)],
    label: &str,
    tone: &str,
    value: impl Fn(&Nearby, &Dish) -> Element,
) -> Element {
    rsx! {
        div { class: "pair-row {tone}",
            span { aria_hidden: "true", "{label}" }
            for (near, dish) in meals {
                b { key: "{near.place.id}",
                    span { class: "pair-sr", "{dish.food.name}, {label} " }
                    {value(near, dish)}
                }
            }
        }
    }
}

// Check the sign after unit conversion and rounding so zero is always “0 left”.
fn remaining(display: String, unit: &str) -> Element {
    let over = display.starts_with('-');
    let amount = display.trim_start_matches('-');
    let status = if over { "over" } else { "left" };
    rsx! {
        span { class: if over && unit != "g" { "pair-over" },
            "{amount} {unit} " small { "{status}" }
        }
    }
}

#[component]
fn DishPicker(
    choices: Vec<(Nearby, Dish)>,
    on_choose: EventHandler<i64>,
    on_close: EventHandler<()>,
) -> Element {
    use_back_handler(move |_| on_close.call(()));
    rsx! {
        div { class: "sheet-backdrop", onclick: move |_| on_close.call(()),
            div {
                class: "sheet sheet-short pair-picker",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Switch dish",
                onclick: move |event| event.stop_propagation(),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        on_close.call(());
                    }
                },
                header { class: "sheet-header",
                    button {
                        class: "icon-btn",
                        aria_label: "Cancel",
                        autofocus: true,
                        onclick: move |_| on_close.call(()),
                        Icon { name: "close" }
                    }
                    h3 { "Switch dish" }
                }
                div { class: "sheet-body",
                    for (near, dish) in choices {
                        button {
                            key: "{near.place.id}", class: "pair-option",
                            onclick: move |_| on_choose.call(near.place.id),
                            {meal_art(&dish)}
                            span {
                                strong { "{dish.food.name}" }
                                span { "{near.place.name} · {walk_minutes(near.metres)} min" }
                                span { "{energy(dish.kcal())} {prefs::energy_symbol()} · {fmt0(dish.protein())} g protein" }
                            }
                            Icon { name: "right" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::selected_ids;

    #[test]
    fn compares_in_rank_order_until_the_user_picks() {
        assert_eq!(selected_ids(&[], &[7, 2, 4]), [7, 2]);
        assert_eq!(selected_ids(&[4], &[7, 2, 4]), [4, 7]);
        assert_eq!(selected_ids(&[4, 2], &[7, 2, 4]), [4, 2]);
        assert_eq!(selected_ids(&[7, 4], &[7, 2, 4]), [7, 4]);
    }

    #[test]
    fn drops_filtered_or_duplicate_picks_and_handles_one_match() {
        assert_eq!(selected_ids(&[8, 2], &[7, 2]), [2, 7]);
        assert_eq!(selected_ids(&[2, 2], &[7, 2]), [2, 7]);
        assert_eq!(selected_ids(&[8, 7], &[7]), [7]);
        assert!(selected_ids(&[8, 7], &[]).is_empty());
    }
}
