//! Move or copy a food or meal, and copy an hour or a whole day.

use chrono::{Duration, NaiveDate};
use dioxus::prelude::*;
use openmacro_core::nutrients::Nutrient;

use super::{Icon, food_icon, hour_label};
use crate::back::use_back_handler;
use crate::prefs;
use crate::state::{AppState, LogAction, LogEntry, today};

/// A row is either one food (including a single ingredient) or a named meal.
pub(super) fn row_name(entries: &[LogEntry]) -> &str {
    match entries {
        [] => "",
        [entry] => &entry.name,
        [first, ..] => first.meal.as_deref().unwrap_or("Meal"),
    }
}

#[component]
fn HourPicker(hour: Signal<u32>) -> Element {
    rsx! {
        select {
            aria_label: "Time",
            onchange: move |e| {
                if let Ok(h) = e.value().parse() {
                    hour.set(h);
                }
            },
            for h in 0..24u32 {
                option { key: "{h}", value: "{h}", selected: h == hour(), {hour_label(h)} }
            }
        }
    }
}

/// Stays with the week strip while the user picks a different day.
#[component]
pub fn PasteBar(date: NaiveDate, name: String, source_hour: u32) -> Element {
    let mut state = use_context::<AppState>();
    let hour = use_signal(|| source_hour);
    rsx! {
        div { class: "paste-bar", role: "group", aria_label: "Copied food",
            div { class: "paste-name", aria_live: "polite",
                span { "Copied" }
                strong { "{name}" }
            }
            HourPicker { hour }
            button {
                class: "primary",
                onclick: move |_| state.paste(date, hour()),
                "Paste"
            }
            button {
                class: "icon-btn small",
                aria_label: "Clear copied food",
                onclick: move |_| state.clipboard.set(Vec::new()),
                Icon { name: "close" }
            }
        }
    }
}

#[component]
pub fn LogActionSheet(action: LogAction) -> Element {
    let mut state = use_context::<AppState>();
    let mut moving = use_signal(|| false);
    use_back_handler(move |_| state.log_action.set(None));
    let selected = matches!(action, LogAction::Selected(_));
    let whole_day = matches!(action, LogAction::CopyDay(_));
    let entries = match &action {
        LogAction::Selected(entries)
        | LogAction::CopyHour(entries)
        | LogAction::CopyDay(entries) => entries,
    };
    let Some(first) = entries.first() else {
        return rsx! {};
    };
    let source_date = first.date;
    let source_hour = first.hour;
    let kcal: f64 = entries
        .iter()
        .map(|e| e.nutrients.get_or_zero(Nutrient::Energy))
        .sum();
    let count = entries.len();
    let what = if whole_day {
        format!("All of {}", source_date.format("%A %-d %B"))
    } else {
        format!(
            "{} at {}",
            source_date.format("%a %-d %b"),
            hour_label(source_hour)
        )
    };
    let title = if selected {
        row_name(entries).to_string()
    } else if count == 1 {
        "Copy 1 item".into()
    } else {
        format!("Copy {count} items")
    };
    let names = entries
        .iter()
        .map(|e| e.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let choosing = selected && !moving();
    let label = if choosing {
        "Move or copy food"
    } else if selected {
        "Move food"
    } else {
        "Copy food"
    };

    rsx! {
        div { class: "sheet-backdrop",
            div { class: "sheet sheet-short log-action", role: "dialog", aria_modal: "true", aria_label: label,
                header { class: "sheet-header",
                    if selected { {food_icon(&title)} }
                    div { class: "log-action-title",
                        div { class: "checkin-title", "{title}" }
                        div { class: "muted small",
                            if selected {
                                if count == 1 { "{first.amount}" } else { "{count} items" }
                                " · {prefs::energy_text(kcal)}"
                                br {}
                                "{what}"
                            } else {
                                "{what} · {prefs::energy_text(kcal)}"
                            }
                        }
                    }
                    button {
                        class: "icon-btn",
                        aria_label: "Close",
                        onclick: move |_| state.log_action.set(None),
                        Icon { name: "close" }
                    }
                }
                div { class: "sheet-body",
                    if choosing {
                        div { class: "log-choices",
                            button {
                                aria_label: "Move",
                                onclick: move |_| moving.set(true),
                                Icon { name: "swap" }
                                span { "Move" small { "Change the day or time" } }
                                Icon { name: "right" }
                            }
                            button {
                                aria_label: "Copy",
                                onclick: move |_| {
                                    state.copy_selection();
                                    // The day picker scrolls offscreen on short displays.
                                    document::eval("if (matchMedia('(max-height: 620px)').matches) {
                                        document.documentElement.dataset.returnTop = '0';
                                    }");
                                },
                                Icon { name: "copy" }
                                span { "Copy" small { "Choose a day in the log, then tap Paste" } }
                            }
                        }
                    } else {
                        if !selected || count > 1 {
                            p { class: "muted small copy-names", "{names}" }
                        }
                        Destination { source_date, source_hour, whole_day, moving: selected }
                    }
                }
            }
        }
    }
}

#[component]
fn Destination(source_date: NaiveDate, source_hour: u32, whole_day: bool, moving: bool) -> Element {
    let state = use_context::<AppState>();
    // A move starts at the original time. Copying today usually means planning tomorrow.
    let suggested = if moving {
        source_date
    } else if source_date == today() {
        today() + Duration::days(1)
    } else {
        today()
    };
    let mut date = use_signal(|| suggested.to_string());
    let hour = use_signal(|| source_hour);
    let destination = date().parse::<NaiveDate>().ok();
    let unchanged = destination == Some(source_date) && hour() == source_hour;
    rsx! {
        div { class: "field-grid",
            label { class: "field",
                span { if moving { "Move to" } else { "Copy to" } }
                input {
                    r#type: "date",
                    value: "{date}",
                    oninput: move |e| date.set(e.value()),
                }
            }
            if !whole_day {
                label { class: "field",
                    span { "At" }
                    HourPicker { hour }
                }
            }
        }
        if whole_day {
            p { class: "muted small", "Each item keeps its time." }
        }
        div { class: "chip-row",
            for (label , offset) in [("Yesterday", -1), ("Today", 0), ("Tomorrow", 1)] {
                button {
                    key: "{label}",
                    class: if destination == Some(today() + Duration::days(offset)) { "chip active" } else { "chip" },
                    onclick: move |_| date.set((today() + Duration::days(offset)).to_string()),
                    "{label}"
                }
            }
        }
        button {
            class: "primary wide",
            disabled: destination.is_none() || (moving && unchanged),
            onclick: move |_| {
                if let Some(date) = destination {
                    state.apply_log_action(date, hour());
                }
            },
            if moving { "Move" } else { "Copy" }
        }
    }
}
