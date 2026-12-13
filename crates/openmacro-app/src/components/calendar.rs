//! Jump to a diary day or change the destination of a draft without leaving it.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, Months, NaiveDate};
use dioxus::prelude::*;

use super::Icon;
use crate::back::use_back_handler;
use crate::state::{AppState, today, week_start};

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Diary,
    Plate,
}

pub fn short_date(date: NaiveDate, now: NaiveDate) -> String {
    let format = if date.year() == now.year() {
        "%a %-d %b"
    } else {
        "%-d %b %Y"
    };
    date.format(format).to_string()
}

impl Target {
    fn title(self) -> &'static str {
        match self {
            Self::Diary => "Choose a log date",
            Self::Plate => "Change logging date",
        }
    }
}

#[component]
pub fn DateButton(target: Target, date: NaiveDate, label: String) -> Element {
    let mut picker = use_context::<Signal<Option<Target>>>();
    rsx! {
        button {
            class: "date-trigger",
            aria_haspopup: "dialog",
            aria_label: format!("{}, {}", target.title(), date.format("%A %-d %B %Y")),
            aria_expanded: picker() == Some(target),
            onclick: move |_| picker.set(Some(target)),
            "{label}" Icon { name: "chevron-down" }
        }
    }
}

/// Always draw six complete weeks. The month buttons stay put when a
/// February with four rows gives way to a month that needs six.
fn month_grid(date: NaiveDate) -> [NaiveDate; 42] {
    let first = week_start(date.with_day(1).unwrap());
    std::array::from_fn(|i| first + Duration::days(i as i64))
}

#[component]
pub fn Calendar(target: Target) -> Element {
    let mut picker = use_context::<Signal<Option<Target>>>();
    let mut state = use_context::<AppState>();
    let selected = match target {
        Target::Diary => (state.selected_date)(),
        Target::Plate => state.plate.read().date,
    };
    let now = today();
    let mut cursor = use_signal(|| selected);
    let focused = cursor();
    let entries = use_memo(move || {
        state
            .log
            .read()
            .iter()
            .map(|e| e.date)
            .chain(state.day_status.read().keys().copied())
            .collect::<BTreeSet<_>>()
    });
    let dates = entries.read();
    let choose = use_callback(move |date| {
        if picker.write().take() != Some(target) {
            return;
        }
        match target {
            Target::Diary => {
                state.selected_date.set(date);
                if date != selected {
                    document::eval("document.documentElement.dataset.returnTop = '0'");
                }
            }
            Target::Plate => state.plate.write().date = date,
        }
    });
    use_back_handler(move |_| picker.set(None));
    use_effect(move || {
        let _ = cursor();
        document::eval(
            "if (!document.activeElement?.closest('.month-nav')) {
                document.querySelector('.month-days [tabindex=\"0\"]')?.focus({preventScroll:true});
             }",
        );
    });
    use_drop(move || {
        document::eval(
            "requestAnimationFrame(() => (document.querySelector('.food-logger .date-trigger') || document.querySelector('.diary .date-trigger'))?.focus({preventScroll:true}))",
        );
    });

    rsx! {
        div { class: "sheet-backdrop date-overlay", onclick: move |_| picker.set(None),
            section { class: "sheet sheet-short date-picker",
                role: "dialog", aria_modal: "true", aria_label: target.title(),
                onclick: move |event| event.stop_propagation(),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        event.prevent_default();
                        picker.set(None);
                    }
                },
                header { class: "sheet-header",
                    h2 { "{target.title()}" }
                    button { class: "icon-btn", aria_label: "Close calendar",
                        onclick: move |_| picker.set(None), Icon { name: "close" }
                    }
                }
                div { class: "sheet-body",
                    div { class: "month-nav",
                        button { class: "icon-btn", aria_label: "Previous month",
                            onclick: move |_| cursor.set(focused - Months::new(1)), Icon { name: "left" }
                        }
                        strong { aria_live: "polite", {focused.format("%B %Y").to_string()} }
                        button { class: "icon-btn", aria_label: "Next month",
                            onclick: move |_| cursor.set(focused + Months::new(1)), Icon { name: "right" }
                        }
                    }
                    div { class: "month-days",
                        for day in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                            span { key: "{day}", aria_hidden: "true", "{day}" }
                        }
                        for date in month_grid(focused) {
                            {
                                let recorded = dates.contains(&date);
                                let status = if recorded { ", diary entry" } else { "" };
                                rsx! {
                                    button {
                                        key: "{date}",
                                        class: if date.month() != focused.month() { "adjacent" },
                                        aria_pressed: date == selected,
                                        aria_current: if date == now { "date" },
                                        aria_label: format!("{}{status}", date.format("%A %-d %B %Y")),
                                        tabindex: if date == focused { "0" } else { "-1" },
                                        onclick: move |_| choose.call(date),
                                        onkeydown: move |event| {
                                            let next = match event.key() {
                                                Key::ArrowLeft => date - Duration::days(1),
                                                Key::ArrowRight => date + Duration::days(1),
                                                Key::ArrowUp => date - Duration::days(7),
                                                Key::ArrowDown => date + Duration::days(7),
                                                _ => return,
                                            };
                                            event.prevent_default();
                                            cursor.set(next);
                                        },
                                        "{date.day()}"
                                        if recorded { i { aria_hidden: "true" } }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "month-key", i { aria_hidden: "true" } "Diary entry" }
                    div { class: "date-shortcuts",
                        for (label, offset) in [("Yesterday", -1), ("Today", 0), ("Tomorrow", 1)] {
                            button { key: "{label}", onclick: move |_| choose.call(now + Duration::days(offset)), "{label}" }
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
    use chrono::Weekday;

    #[test]
    fn the_header_shows_the_year_outside_the_current_year() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        assert_eq!(short_date(now, now), "Wed 30 Dec");
        assert_eq!(short_date(now + Duration::days(2), now), "1 Jan 2027");
    }

    #[test]
    fn every_date_has_one_cell_aligned_to_its_weekday() {
        for year in 2023..=2028 {
            for month in 1..=12 {
                let last = NaiveDate::from_ymd_opt(year, month, 1).unwrap() + Months::new(1)
                    - Duration::days(1);
                let cells = month_grid(last);
                assert_eq!(cells[0].weekday(), Weekday::Mon);
                assert!(
                    cells
                        .windows(2)
                        .all(|pair| pair[0].succ_opt() == Some(pair[1]))
                );
                assert_eq!(
                    cells.iter().filter(|d| d.month() == month).count(),
                    last.day() as usize
                );
            }
        }
    }

    #[test]
    fn a_six_row_month_includes_the_year_boundary() {
        let grid = month_grid(NaiveDate::from_ymd_opt(2023, 1, 31).unwrap());
        assert_eq!(grid[0].to_string(), "2022-12-26");
        assert_eq!(grid[36].to_string(), "2023-01-31");
        assert_eq!(grid[41].to_string(), "2023-02-05");
    }
}
