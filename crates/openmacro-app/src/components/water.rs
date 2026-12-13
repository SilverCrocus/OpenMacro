//! Water shortcuts use the diary as their history, including after Undo or restore.

use chrono::NaiveDate;
use dioxus::prelude::*;
use openmacro_core::nutrients::Nutrient;

use super::{Icon, fmt0, grouped, hour_label};
use crate::back::use_back_handler;
use crate::state::{AppState, LogEntry, WATER_ID, current_hour};

const STANDARD: [u16; 2] = [250, 500];

/// Count drinks only. Foods can contain water too.
pub(super) fn logged_ml(log: &[LogEntry], date: NaiveDate) -> f64 {
    log.iter()
        .filter(|entry| entry.date == date && entry.food_id.as_deref() == Some(WATER_ID))
        .map(|entry| entry.nutrients.get_or_zero(Nutrient::Water))
        .sum()
}

fn parse_ml(input: &str) -> Option<u16> {
    let input = input.trim();
    if !input.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    input.parse().ok().filter(|n| (1..=9999).contains(n))
}

pub(super) fn sizes(log: &[LogEntry]) -> Vec<u16> {
    // The highest id is the latest addition, even for a backdated drink.
    // Keep the two standard shortcuts when a different size is used.
    let latest = log
        .iter()
        .filter(|entry| entry.food_id.as_deref() == Some(WATER_ID))
        .filter_map(|entry| {
            let ml = entry.nutrients.get_or_zero(Nutrient::Water);
            if !(1.0..=9999.0).contains(&ml) || ml.fract() != 0.0 || STANDARD.contains(&(ml as u16))
            {
                return None;
            }
            Some((entry.id, ml as u16))
        })
        .max();
    let mut sizes = STANDARD.to_vec();
    if let Some((_, ml)) = latest {
        sizes.push(ml);
    }
    sizes
}

#[component]
pub(super) fn WaterButton(date: NaiveDate, #[props(default)] compact: bool) -> Element {
    // An entry already in progress stays on its original day at midnight.
    let mut open = use_signal(|| None::<NaiveDate>);
    rsx! {
        button {
            class: if compact { "icon-btn diary-water" } else { "custom-water" },
            aria_label: if compact { "Log water" } else { "Log a custom amount of water" },
            aria_haspopup: "dialog",
            onclick: move |_| open.set(Some(date)),
            if compact { Icon { name: "drop" } } else { "Custom" }
        }
        if let Some(date) = open() {
            WaterDialog {
                date,
                on_close: move |_| {
                    document::eval("document.querySelector('dialog.water-dialog')?.close()");
                    open.set(None);
                }
            }
        }
    }
}

#[component]
fn WaterDialog(date: NaiveDate, on_close: EventHandler<()>) -> Element {
    let state = use_context::<AppState>();
    let mut hour = use_signal(current_hour);
    let mut text = use_signal(String::new);
    let mut revision = use_signal(|| 0u32);
    let mut submitted = use_signal(|| false);
    let ml = parse_ml(&text.read());
    let invalid = ml.is_none() && !text.read().trim().is_empty();
    let log = state.log.read();
    let total = grouped(fmt0(logged_ml(&log, date)));
    let date_text = date.format("%a %-d %b");
    use_back_handler(move |_| on_close.call(()));

    rsx! {
        dialog {
            class: "water-dialog",
            aria_labelledby: "water-title",
            onmounted: move |_| {
                document::eval("document.querySelector('dialog.water-dialog')?.showModal()");
            },
            oncancel: move |_| on_close.call(()),
            form {
                onsubmit: move |event| {
                    event.prevent_default();
                    if *submitted.peek() { return; }
                    if let Some(ml) = parse_ml(&text.peek()) {
                        submitted.set(true);
                        state.log_water(date, hour(), ml);
                        on_close.call(());
                    }
                },
                header {
                    span { class: "tile-icon tone-water", Icon { name: "drop" } }
                    h2 { id: "water-title", "Log water" }
                    button {
                        class: "icon-btn", r#type: "button", aria_label: "Cancel water entry",
                        onclick: move |_| on_close.call(()),
                        Icon { name: "close" }
                    }
                }
                div { class: "water-when",
                    div {
                        strong { "{date_text}" }
                        p { class: "muted small", "{total} ml logged" }
                    }
                    select {
                        class: "chip", aria_label: "Time",
                        onchange: move |e| {
                            if let Ok(value) = e.value().parse() { hour.set(value); }
                        },
                        for h in 0..24u32 {
                            option { key: "{h}", value: "{h}", selected: h == hour(), {hour_label(h)} }
                        }
                    }
                }
                label { class: "field",
                    span { "Amount (ml)" }
                    for key in [revision()] {
                        input {
                            key: "{key}", r#type: "text", inputmode: "numeric", "enterkeyhint": "done",
                            autocomplete: "off", placeholder: "e.g. 750", initial_value: "{text}",
                            aria_invalid: invalid,
                            oninput: move |e| text.set(e.value()),
                        }
                    }
                }
                if invalid {
                    p { class: "error small", role: "alert", "Enter a whole number from 1 to 9,999 ml." }
                }
                div { class: "water-buttons",
                    for amount in sizes(&log) {
                        button {
                            key: "{amount}", class: "chip", r#type: "button",
                            aria_pressed: ml == Some(amount),
                            onclick: move |_| {
                                text.set(amount.to_string());
                                revision += 1;
                            },
                            "{amount} ml"
                        }
                    }
                }
                button { class: "primary wide", r#type: "submit", disabled: ml.is_none(),
                    if let Some(amount) = ml { "Log {amount} ml" } else { "Log water" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmacro_core::nutrients::NutrientProfile;

    fn drink(id: i64, day: u32, ml: f64) -> LogEntry {
        LogEntry {
            id,
            date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            hour: 8,
            name: "Water".into(),
            amount: format!("{ml} ml"),
            nutrients: NutrientProfile::new().with(Nutrient::Water, ml),
            food_id: Some(WATER_ID.into()),
            meal: None,
        }
    }

    #[test]
    fn accepts_only_whole_drinks_in_range() {
        for (text, ml) in [("1", 1), (" 750 ", 750), ("0999", 999), ("9999", 9999)] {
            assert_eq!(parse_ml(text), Some(ml));
        }
        for invalid in [
            "", " ", "0", "-1", "1.5", "3,5", "+500", "1e3", "NaN", "∞", "10000", "65536", "500 ml",
        ] {
            assert_eq!(parse_ml(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn last_custom_size_follows_edits_undo_and_backdated_entries() {
        let mut log = vec![
            drink(1, 12, 600.0),
            drink(3, 13, 250.0),
            drink(2, 11, 750.0),
        ];
        assert_eq!(sizes(&log), [250, 500, 750]);
        log[2] = drink(2, 11, 400.0);
        assert_eq!(sizes(&log), [250, 500, 400]);
        log.pop();
        assert_eq!(sizes(&log), [250, 500, 600]);
        log.remove(0);
        assert_eq!(sizes(&log), [250, 500]);
    }

    #[test]
    fn ignores_water_in_foods_and_never_rounds_a_shortcut() {
        let mut food = drink(9, 14, 120.0);
        food.food_id = Some("soup".into());
        let log = [
            drink(1, 13, 500.0),
            drink(2, 14, 250.0),
            drink(3, 14, 450.5),
            food,
        ];
        assert_eq!(logged_ml(&log, log[1].date), 700.5);
        assert_eq!(sizes(&log), [250, 500]);
    }
}
