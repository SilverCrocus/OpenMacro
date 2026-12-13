//! The dashboard and the weekly check-in use the same scale and entry rules.

use chrono::NaiveDate;
use dioxus::prelude::*;
use openmacro_core::trend::WeighIn;

use super::Icon;
use crate::prefs::{self, WeightUnit};
use crate::state::{AppState, today};

fn latest(readings: &[WeighIn], date: NaiveDate) -> Option<WeighIn> {
    // Equal dates retain the last entry. The trend uses a daily average,
    // but here we want the actual reading the user just recorded.
    readings
        .iter()
        .filter(|w| w.date <= date)
        .max_by_key(|w| w.date)
        .copied()
}

pub(super) fn parse_weight(text: &str, unit: WeightUnit) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if !text.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let kg = unit.to_kg(text.parse().ok()?);
    (20.0..400.0).contains(&kg).then_some(kg)
}

/// Bounds and ruler positions are integer tenths of the *displayed* unit.
/// The upper bound of the stored weight range is exclusive.
fn bounds(unit: WeightUnit) -> (i32, i32) {
    (
        (unit.from_kg(20.0) * 10.0).ceil() as i32,
        (unit.from_kg(400.0) * 10.0).ceil() as i32 - 1,
    )
}

fn tenths(kg: f64, unit: WeightUnit) -> i32 {
    let (min, max) = bounds(unit);
    ((unit.from_kg(kg) * 10.0).round() as i32).clamp(min, max)
}

fn display(steps: i32) -> String {
    format!("{}.{}", steps / 10, steps % 10)
}

#[component]
pub(super) fn WeighInCard(on_next: Option<EventHandler<()>>) -> Element {
    let state = use_context::<AppState>();
    let date = today();
    let last = latest(&state.weigh_ins.read(), date);
    let mut another = use_signal(|| false);
    let mut just_saved = use_signal(|| false);
    let current = last.filter(|w| w.date == date);
    let unit = prefs::weight_symbol();
    rsx! {
        section { class: "card weigh-card", aria_label: "Weigh in",
            header { class: "weigh-heading",
                h2 {
                    Icon { name: "scale" }
                    if on_next.is_some() { "Today’s weight" } else { "Weigh in" }
                }
                if on_next.is_none() && last.is_some() {
                    super::PageLink { class: "weigh-history", to: super::insight::route("weight"),
                        "History" Icon { name: "right" }
                    }
                } else {
                    span { class: "muted", {date.format("%a %-d %b").to_string()} }
                }
            }
            if let Some(reading) = current.filter(|_| !another()) {
                div { class: "weigh-value",
                    strong { {prefs::weight(reading.kg, 1)} }
                    span { "{unit}" }
                }
                Ruler { position: tenths(reading.kg, prefs::PREFS.read().weight) }
                div { class: "weigh-saved", class: if just_saved() { "confirmed" },
                    span { role: "status", Icon { name: "check" } "Logged today" }
                    if on_next.is_none() {
                        button { onclick: move |_| { just_saved.set(false); another.set(true); },
                            Icon { name: "plus" } "Add another"
                        }
                    }
                }
            } else {
                WeightEditor {
                    key: "{date}-{unit}",
                    last,
                    another,
                    just_saved,
                    on_next,
                }
            }
        }
        if let Some(next) = on_next {
            if current.is_some() {
                button { class: "primary wide", onclick: move |_| next.call(()), "Continue" }
            }
        }
    }
}

#[component]
fn WeightEditor(
    last: Option<WeighIn>,
    mut another: Signal<bool>,
    mut just_saved: Signal<bool>,
    on_next: Option<EventHandler<()>>,
) -> Element {
    let state = use_context::<AppState>();
    let unit = prefs::PREFS.read().weight;
    let symbol = unit.symbol();
    let (min, max) = bounds(unit);
    let base = tenths(
        last.map_or_else(|| state.profile.read().stats.weight_kg, |w| w.kg),
        unit,
    );
    // Never offer to save the default profile weight as a first reading.
    let mut input = use_signal(|| last.map_or_else(String::new, |_| display(base)));
    let kg = parse_weight(&input.read(), unit);
    let position = kg.map_or(base, |kg| tenths(kg, unit));
    let invalid = !input.read().trim().is_empty() && kg.is_none();
    // Only the ruler and step buttons should replace text in the field.
    let mut revision = use_signal(|| 0u32);
    let adjust = use_callback(move |v| {
        input.set(display(v));
        revision += 1;
    });
    let step = move |by: i32| adjust.call((position + by).clamp(min, max));
    let mut submitted = use_signal(|| false);
    let hint = display(base);
    let width = if input.read().is_empty() {
        hint.len()
    } else {
        input.read().chars().count().clamp(3, 6)
    };
    rsx! {
        form {
            class: "weigh-form",
            onsubmit: move |event| {
                event.prevent_default();
                if *submitted.peek() { return; }
                if let Some(kg) = parse_weight(&input.peek(), unit) {
                    submitted.set(true);
                    state.add_weigh_in(today(), kg);
                    crate::feedback::Feedback::Success.play();
                    just_saved.set(true);
                    another.set(false);
                    if let Some(next) = on_next { next.call(()); }
                }
            },
            div { class: "weigh-controls",
                button {
                    class: "weigh-step",
                    r#type: "button",
                    aria_label: "Decrease by 0.1 {symbol}",
                    disabled: position <= min,
                    onclick: move |_| step(-1),
                    Icon { name: "minus" }
                }
                label { class: "weigh-value",
                    for version in [revision()] {
                        input { key: "{version}",
                            r#type: "text",
                            "inputmode": "decimal",
                            "enterkeyhint": "done",
                            autocomplete: "off",
                            aria_label: "Weight in {symbol}",
                            aria_invalid: invalid,
                            placeholder: "{hint}",
                            style: "--digits: {width}",
                            initial_value: "{input}",
                            onfocus: move |_| {
                                document::eval("requestAnimationFrame(() => document.querySelector('.weigh-value input:focus')?.select())");
                            },
                            oninput: move |e| input.set(e.value()),
                        }
                    }
                    span { "{symbol}" }
                }
                button {
                    class: "weigh-step",
                    r#type: "button",
                    aria_label: "Increase by 0.1 {symbol}",
                    disabled: position >= max,
                    onclick: move |_| step(1),
                    Icon { name: "plus" }
                }
            }
            Ruler { position, on_change: adjust }
            p { class: if invalid { "weigh-note error" } else { "weigh-note muted" }, aria_live: "polite",
                if invalid {
                    "Enter a weight from {display(min)} to {display(max)} {symbol}."
                } else if let Some(last) = last {
                    "Last " {prefs::weight_text(last.kg, 1)} " · " {last.date.format("%a %-d %b").to_string()}
                } else {
                    "Type your weight or slide the scale"
                }
            }
            div { class: "weigh-actions",
                if let Some(next) = on_next {
                    button { r#type: "button", onclick: move |_| next.call(()), "Skip" }
                } else if another() {
                    button { r#type: "button", onclick: move |_| another.set(false), "Cancel" }
                }
                button {
                    class: "primary", r#type: "submit", disabled: kg.is_none() || submitted(),
                    if on_next.is_some() { "Save and continue" }
                    else if another() { "Save another" }
                    else { "Save weight" }
                }
            }
        }
    }
}

const TICK_PX: i32 = 10;

#[component]
fn Ruler(position: i32, on_change: Option<EventHandler<i32>>) -> Element {
    let mut drag = use_signal(|| None::<(i32, f64, i32)>);
    let (min, max) = bounds(prefs::PREFS.read().weight);
    let finish = move |_| drag.set(None);
    // A drag slides the ticks under the fixed centre line. The decimal
    // field and step buttons give keyboard and screen reader access too.
    rsx! {
        div {
            class: if on_change.is_some() { "weigh-ruler adjustable" } else { "weigh-ruler" },
            aria_hidden: "true",
            onpointerdown: move |e| {
                if on_change.is_some() && e.is_primary() {
                    drag.set(Some((e.pointer_id(), e.client_coordinates().x, position)));
                }
            },
            onpointermove: move |e| {
                if let (Some(change), Some((id, start, initial))) = (on_change, *drag.peek()) {
                    if e.pointer_id() == id {
                        let delta = (start - e.client_coordinates().x) / f64::from(TICK_PX);
                        let next = (initial + delta.round() as i32).clamp(min, max);
                        if next != position { change.call(next); }
                    }
                }
            },
            onpointerup: finish,
            onpointerleave: finish,
            onpointercancel: finish,
            for tick in (position - 24).max(min)..=(position + 24).min(max) {
                span {
                    key: "{tick}",
                    class: if tick % 10 == 0 { "major" } else if tick % 5 == 0 { "half" },
                    style: "margin-left: {(tick - position) * TICK_PX}px",
                    if tick % 10 == 0 && (tick - position).abs() <= 12 {
                        b { "{tick / 10}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WeightUnit::{Kilograms, Pounds};

    #[test]
    fn typed_weights_keep_precision_and_use_display_units() {
        assert_eq!(parse_weight(" 70,25 ", Kilograms), Some(70.25));
        assert_eq!(parse_weight("154.3", Pounds), Some(Pounds.to_kg(154.3)));
        for input in ["", "1e2", "70..2", "77kg", "-70", "NaN", "19.9", "400"] {
            assert_eq!(parse_weight(input, Kilograms), None, "{input}");
        }
    }

    #[test]
    fn ruler_stops_at_valid_tenths_in_each_unit() {
        for unit in [Kilograms, Pounds] {
            let (min, max) = bounds(unit);
            assert_eq!(tenths(0.0, unit), min);
            assert_eq!(tenths(400.0, unit), max);
            assert!(parse_weight(&display(min - 1), unit).is_none());
            assert!(parse_weight(&display(max + 1), unit).is_none());
            for pos in [min, min + 1, max - 1, max] {
                let kg = parse_weight(&display(pos), unit).unwrap();
                assert_eq!(tenths(kg, unit), pos);
            }
        }
    }

    #[test]
    fn latest_reading_is_the_last_one_for_today_even_with_imports() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let entries = [
            WeighIn { date, kg: 70.0 },
            WeighIn {
                date: date.succ_opt().unwrap(),
                kg: 71.0,
            },
            WeighIn { date, kg: 69.8 },
            WeighIn {
                date: date.pred_opt().unwrap(),
                kg: 69.9,
            },
        ];
        assert_eq!(latest(&entries, date), Some(entries[2]));
        assert_eq!(latest(&entries[3..], date), Some(entries[3]));
        assert_eq!(latest(&[], date), None);
    }
}
