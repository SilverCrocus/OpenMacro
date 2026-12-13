//! The day's food as a timeline of clock hours.

use chrono::{Datelike, Duration, NaiveDate};
use dioxus::core::Task;
use dioxus::html::{geometry::ClientPoint, input_data::MouseButton};
use dioxus::prelude::*;
use openmacro_core::expenditure::DayStatus;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::targets::MacroTargets;

use super::calendar::{DateButton, Target};
use super::copy::{PasteBar, row_name};
use super::dashboard::{MacroDial, energy, energy_left, macros, remaining_text};
use super::{Icon, fmt0, food_icon, hour_label, macro_tags};
use crate::prefs;
use crate::state::{
    AppState, CoachSnapshot, LogAction, LogEntry, current_hour, day_totals, today, week_start,
};

#[component]
pub fn FoodLog() -> Element {
    let mut state = use_context::<AppState>();
    let return_to = match super::navigation::use_parent() {
        Some(crate::Route::Dashboard {}) => Some("Dashboard"),
        Some(crate::Route::Insight { metric }) => super::insight::title(&metric),
        _ => None,
    };
    let coach = use_context::<Memo<CoachSnapshot>>();
    let coach = coach.read();
    let selected = (state.selected_date)();
    let start = week_start(selected);
    let log = state.log.read().clone();
    let status = state
        .day_status
        .read()
        .get(&selected)
        .copied()
        .unwrap_or_default();

    let now = today();
    let week: Vec<(NaiveDate, f64, &'static str)> = (0..7)
        .map(|i| {
            let date = start + Duration::days(i);
            let eaten = day_totals(&log, date).get_or_zero(Nutrient::Energy);
            let fraction = eaten / coach.target_for(date).kcal.max(1.0);
            (date, fraction, day_tone(date, now, fraction))
        })
        .collect();
    let totals = day_totals(&log, selected);
    let target = coach.target_for(selected);

    let mut entries: Vec<LogEntry> = log.into_iter().filter(|e| e.date == selected).collect();
    entries.sort_by_key(|e| (e.hour, e.id));
    let prefs = crate::prefs::PREFS();
    // The chosen range, stretched to include any entries outside it.
    let first_hour = entries
        .first()
        .map_or(prefs.log_first_hour, |e| e.hour.min(prefs.log_first_hour));
    let last_hour = entries
        .last()
        .map_or(prefs.log_last_hour, |e| e.hour.max(prefs.log_last_hour))
        .max(first_hour);
    let title = day_title(selected);
    let copied = state.clipboard.read();

    rsx! {
        div { class: "diary",
            div { class: "sticky-head",
                if let Some(label) = return_to {
                    super::BackLink { caption: label.to_string() }
                }
                header { class: "page-header",
                    h1 { DateButton { target: Target::Diary, date: selected, label: title } }
                    div { class: "header-actions",
                        button {
                            class: "icon-btn",
                            aria_label: "Previous week",
                            onclick: move |_| state.selected_date.set(selected - Duration::days(7)),
                            Icon { name: "left" }
                        }
                        button { class: "chip", onclick: move |_| state.selected_date.set(today()), "Today" }
                        button {
                            class: "icon-btn",
                            aria_label: "Next week",
                            onclick: move |_| state.selected_date.set(selected + Duration::days(7)),
                            Icon { name: "right" }
                        }
                    }
                }
                div { class: "week-strip",
                    for (date , fraction , tone) in week {
                        button {
                            key: "{date}",
                            class: if date == selected { "day-pill selected" } else { "day-pill" },
                            aria_label: format!("{}, {:.0}% of energy target", date.format("%A %-d %B"), fraction * 100.0),
                            aria_pressed: date == selected,
                            onclick: move |_| state.selected_date.set(date),
                            span { class: "dow", {date.format("%a").to_string()} }
                            span { class: "dom", "{date.day()}" }
                            span { class: "day-track {tone}", aria_hidden: "true",
                                span { style: "width: {fraction.clamp(0.0, 1.0) * 100.0}%" }
                            }
                        }
                    }
                }
                DaySummary { totals, target }
                if let Some(first) = copied.first() {
                    PasteBar {
                        key: "{first.id}-{first.hour}",
                        date: selected,
                        name: row_name(&copied).to_string(),
                        source_hour: first.hour,
                    }
                }
            }
            div { class: "day-status",
                // One control: how fully the day was logged, which decides how
                // the expenditure estimate counts it.
                div {
                    class: "segmented day-status-options",
                    role: "group",
                    aria_label: "How this day was logged",
                    for (value , label) in [
                        (DayStatus::Normal, "Fully logged"),
                        (DayStatus::Partial, "Partly logged"),
                        (DayStatus::Fasted, "Fasted"),
                    ]
                    {
                        button {
                            key: "{label}",
                            class: if status == value { "active" },
                            aria_pressed: status == value,
                            onclick: move |_| state.set_day_status(selected, value),
                            "{label}"
                        }
                    }
                }
                super::water::WaterButton { date: selected, compact: true }
                if !entries.is_empty() {
                    {
                        let day = entries.clone();
                        rsx! {
                            button {
                                class: "icon-btn copy-day",
                                aria_label: "Copy day",
                                onclick: move |_| state.log_action.set(Some(LogAction::CopyDay(day.clone()))),
                                Icon { name: "copy" }
                            }
                        }
                    }
                }
            }
            div { class: "timeline",
                for slot in slots(&entries, first_hour, last_hour) {
                    match slot {
                        Slot::Hour(hour, entries) => rsx! {
                            HourRow { key: "{hour}", date: selected, hour, entries }
                        },
                        Slot::Gap(start, end) => rsx! {
                            GapRow { key: "gap-{start}", date: selected, start, end }
                        },
                    }
                }
            }
        }
    }
}

fn remaining_grams(eaten: f64, target: f64) -> Element {
    let (amount, over) = remaining_text(eaten, target);
    rsx! {
        b { "{amount}" }
        if over { " g over" } else { " g left" }
    }
}

/// The dial tracks intake even when the user switches the figures to remaining.
#[component]
fn DaySummary(totals: NutrientProfile, target: MacroTargets) -> Element {
    let mut remaining = use_signal(|| false);
    let left = remaining();
    let kcal = totals.get_or_zero(Nutrient::Energy);
    let balance = energy_left(kcal, target.kcal);
    let figure = if left {
        super::grouped(fmt0(balance.abs()))
    } else {
        energy(kcal)
    };
    let nutrients = macros(&totals, target);
    rsx! {
        button {
            class: "day-summary",
            title: if left { "Show eaten" } else { "Show remaining" },
            aria_pressed: left,
            onclick: move |_| remaining.set(!left),
            span { class: "day-dial",
                MacroDial { totals, target }
                span { class: "day-figure",
                    b { class: if figure.len() > 4 { "wide" }, "{figure}" }
                    if !left { "/ {energy(target.kcal)}" br {} }
                    "{prefs::energy_symbol()}"
                    if left { if balance < 0.0 { " over" } else { " left" } }
                }
            }
            span { class: "day-macros",
                for meter in nutrients {
                    span { key: "{meter.tone}", class: "day-macro tone-{meter.tone}",
                        span { class: "day-macro-label", "{meter.name}" }
                        span { class: "day-meter", aria_hidden: "true",
                            span { class: if meter.over() { "over" }, style: "width: {meter.fraction() * 100.0}%" }
                        }
                        span { class: "day-grams",
                            if left {
                                {remaining_grams(meter.eaten, meter.goal)}
                            } else {
                                b { "{fmt0(meter.eaten)}" }
                                " / {fmt0(meter.goal)} g"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A stretch of the day's timeline: an hour with food in it, or a run of
/// empty hours shown as one row.
#[derive(Debug, PartialEq)]
enum Slot {
    Hour(u32, Vec<LogEntry>),
    Gap(u32, u32),
}

/// The hours from `first` to `last`, with each run of empty hours folded
/// into one gap. `entries` are sorted by hour.
fn slots(entries: &[LogEntry], first: u32, last: u32) -> Vec<Slot> {
    let mut slots = Vec::new();
    let mut gap_start = None;
    for hour in first..=last {
        let here: Vec<LogEntry> = entries.iter().filter(|e| e.hour == hour).cloned().collect();
        if here.is_empty() {
            gap_start.get_or_insert(hour);
            continue;
        }
        if let Some(start) = gap_start.take() {
            slots.push(Slot::Gap(start, hour - 1));
        }
        slots.push(Slot::Hour(hour, here));
    }
    if let Some(start) = gap_start {
        slots.push(Slot::Gap(start, last));
    }
    slots
}

/// Empty hours as one row: tapping it adds food at the current hour when
/// it falls inside, otherwise at the first.
#[component]
fn GapRow(date: NaiveDate, start: u32, end: u32) -> Element {
    let state = use_context::<AppState>();
    let text = if start == end {
        hour_label(start)
    } else {
        format!("{} – {}", hour_label(start), hour_label(end))
    };
    rsx! {
        div { class: "hour-row gap",
            button {
                class: "gap-add",
                aria_label: "Add food, {text}",
                onclick: move |_| {
                    let now = current_hour();
                    let hour = if date == today() && (start..=end).contains(&now) { now } else { start };
                    state.open_hour(date, hour);
                },
                Icon { name: "plus" }
                span { "{text}" }
            }
        }
    }
}

fn day_title(date: NaiveDate) -> String {
    let today = today();
    if date == today {
        "Food log".into()
    } else if date == today - Duration::days(1) {
        "Yesterday".into()
    } else if date == today + Duration::days(1) {
        "Tomorrow".into()
    } else {
        super::calendar::short_date(date, today)
    }
}

#[component]
fn HourRow(date: NaiveDate, hour: u32, entries: Vec<LogEntry>) -> Element {
    let mut state = use_context::<AppState>();
    let meal = entries.clone();
    let hour_kcal: f64 = entries
        .iter()
        .map(|e| e.nutrients.get_or_zero(Nutrient::Energy))
        .sum();
    let show_total = crate::prefs::PREFS.read().hour_totals && !entries.is_empty();
    let label = hour_label(hour);
    let class = if entries.is_empty() {
        "hour-row"
    } else {
        "hour-row filled"
    };
    rsx! {
        div { class,
            div { class: "hour-head",
                span { class: "hour-label", "{label}" }
                if show_total {
                    span { class: "hour-total", {crate::prefs::energy_text(hour_kcal)} }
                }
                if !meal.is_empty() {
                    button {
                        class: "hour-add hour-copy",
                        aria_label: "Copy food at {label}",
                        onclick: move |_| state.log_action.set(Some(LogAction::CopyHour(meal.clone()))),
                        Icon { name: "copy" }
                    }
                }
                button {
                    class: "hour-add",
                    aria_label: "Add food at {label}",
                    onclick: move |_| state.open_hour(date, hour),
                    Icon { name: "plus" }
                }
            }
            if class != "hour-row" {
                div { class: "hour-entries",
                    for row in rows(entries) {
                        match row {
                            Row::Entry(entry) => rsx! {
                                EntryRow { key: "{entry.id}", entry }
                            },
                            Row::Meal(name, entries) => rsx! {
                                MealRow { key: "meal-{entries[0].id}", name, entries }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// One row of an hour: an entry, or a meal of several entries logged
/// together (an AI-logged plate).
#[derive(Debug, Clone, PartialEq)]
enum Row {
    Entry(LogEntry),
    Meal(String, Vec<LogEntry>),
}

/// An hour's entries as rows, in order, each meal where its first entry is.
fn rows(entries: Vec<LogEntry>) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for entry in &entries {
        let Some(meal) = &entry.meal else {
            out.push(Row::Entry(entry.clone()));
            continue;
        };
        if out
            .iter()
            .any(|r| matches!(r, Row::Meal(name, _) if name == meal))
        {
            continue;
        }
        let members: Vec<LogEntry> = entries
            .iter()
            .filter(|e| e.meal.as_ref() == Some(meal))
            .cloned()
            .collect();
        if members.len() > 1 {
            out.push(Row::Meal(meal.clone(), members));
        } else {
            out.push(Row::Entry(entry.clone()));
        }
    }
    out
}

/// A meal as one row; tapping it shows its foods, each editable.
#[component]
fn MealRow(name: String, entries: Vec<LogEntry>) -> Element {
    let state = use_context::<AppState>();
    let mut open = use_signal(|| false);
    let mut confirm_delete = use_signal(|| false);
    let count = entries.len();
    let meal = entries.clone();
    rsx! {
        div { class: if open() { "meal open" } else { "meal" },
            div { class: "entry meal-head",
                EntryTarget {
                    entries: entries.clone(),
                    expanded: open(),
                    on_tap: move |_| open.set(!open()),
                }
                button {
                    class: "icon-btn small",
                    aria_label: "Delete {name}",
                    onclick: move |_| confirm_delete.set(true),
                    Icon { name: "close" }
                }
            }
            if confirm_delete() {
                div { class: "discard-confirm", role: "alert",
                    span {
                        if count == 1 { "Delete this item?" } else { "Delete all {count} items?" }
                    }
                    button { onclick: move |_| confirm_delete.set(false), "Keep" }
                    button {
                        class: "danger",
                        onclick: move |_| {
                            confirm_delete.set(false);
                            state.delete_entries(&meal);
                        },
                        "Delete"
                    }
                }
            }
            if open() {
                div { class: "meal-items",
                    for entry in entries {
                        EntryRow { key: "{entry.id}", entry }
                    }
                }
            }
        }
    }
}

/// A day's progress in the week strip is `hit` within 90% to 105% of
/// its target, `under` a past day short of it, `empty` with nothing logged,
/// or `future`.
fn day_tone(date: NaiveDate, today: NaiveDate, fraction: f64) -> &'static str {
    if fraction <= 0.0 {
        if date > today { "future" } else { "empty" }
    } else if (0.9..=1.05).contains(&fraction) {
        "hit"
    } else if fraction > 1.05 {
        "over"
    } else if fraction < 0.9 && date < today {
        "under"
    } else {
        ""
    }
}

#[component]
fn EntryRow(entry: LogEntry) -> Element {
    let mut state = use_context::<AppState>();
    let open = entry.clone();
    rsx! {
        div { class: "entry",
            EntryTarget {
                entries: vec![entry.clone()],
                on_tap: move |_| state.editing.set(Some(open.clone())),
            }
            button {
                class: "icon-btn small",
                aria_label: "Delete {entry.name}",
                onclick: move |_| state.delete_entries(std::slice::from_ref(&entry)),
                Icon { name: "close" }
            }
        }
    }
}

/// The press target deliberately excludes Delete. The picture is also a
/// normal button so the same actions are available without a timed gesture.
#[component]
fn EntryTarget(
    entries: Vec<LogEntry>,
    expanded: Option<bool>,
    on_tap: EventHandler<()>,
) -> Element {
    let mut state = use_context::<AppState>();
    let mut press = use_signal(|| None::<(i32, ClientPoint, Task)>);
    let mut cancel = move || {
        if let Some((_, _, timer)) = press.write().take() {
            timer.cancel();
        }
    };
    let name = row_name(&entries).to_string();
    let amount = if entries.len() == 1 {
        entries[0].amount.clone()
    } else {
        format!("{} items", entries.len())
    };
    let totals: NutrientProfile = entries.iter().map(|e| &e.nutrients).sum();
    let kcal = crate::prefs::energy(totals.get_or_zero(Nutrient::Energy));
    let label = match expanded {
        Some(true) => format!("Hide the foods in {name}"),
        Some(false) => format!("Show the foods in {name}"),
        None => format!("Edit {name}"),
    };
    let show_actions = use_callback(move |()| {
        if state.log_action.peek().is_none() {
            crate::feedback::Feedback::Selection.play();
            state
                .log_action
                .set(Some(LogAction::Selected(entries.clone())));
        }
    });

    rsx! {
        div {
            class: "entry-target",
            onpointerdown: move |e| {
                cancel();
                if !e.is_primary() || e.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                let timer = spawn(async move {
                    let wait = document::eval("await new Promise(r => setTimeout(r, 475)); return true;");
                    if wait.await.is_ok() {
                        press.set(None);
                        show_actions.call(());
                    }
                });
                press.set(Some((e.pointer_id(), e.client_coordinates(), timer)));
            },
            onpointermove: move |e| {
                let pending = *press.peek();
                if let Some((id, start, _)) = pending {
                    if e.pointer_id() == id && (e.client_coordinates() - start).length() > 10.0 {
                        cancel();
                    }
                }
            },
            onpointerup: move |_| cancel(),
            onpointerleave: move |_| cancel(),
            onpointercancel: move |_| cancel(),
            // A touch release can synthesize a click on the new sheet directly
            // under the finger. Only suppress it when the hold opened the sheet.
            ontouchend: move |e| {
                if state.log_action.peek().is_some() {
                    e.prevent_default();
                }
            },
            oncontextmenu: move |e| {
                e.prevent_default();
                cancel();
                show_actions.call(());
            },
            button {
                class: "entry-actions",
                aria_label: "Move or copy {name}",
                title: "Move or copy",
                onclick: move |_| show_actions.call(()),
                {food_icon(&name)}
            }
            button {
                class: "entry-main entry-open",
                aria_expanded: expanded,
                aria_label: label,
                title: "Hold to move or copy",
                onclick: move |_| {
                    // Some WebViews send a click on release after the hold fired.
                    if state.log_action.peek().is_none() {
                        on_tap.call(());
                    }
                },
                span { class: "entry-main",
                    span { class: "entry-name", "{name}" }
                    span { class: "entry-sub", "{amount} · " {macro_tags(&totals)} }
                }
                span { class: "entry-kcal", "{kcal}" }
                if expanded.is_some() {
                    span { class: "meal-chevron", Icon { name: "right" } }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use openmacro_core::nutrients::NutrientProfile;

    use super::*;

    fn entry(id: i64, meal: Option<&str>) -> LogEntry {
        LogEntry {
            id,
            date: today(),
            hour: 12,
            name: format!("Food {id}"),
            amount: "100 g".into(),
            nutrients: NutrientProfile::new(),
            food_id: None,
            meal: meal.map(str::to_string),
        }
    }

    #[test]
    fn meals_group_where_their_first_entry_is() {
        let rows = rows(vec![
            entry(1, None),
            entry(2, Some("Curry")),
            entry(3, None),
            entry(4, Some("Curry")),
            entry(5, Some("Toast")),
        ]);
        let shape: Vec<String> = rows
            .iter()
            .map(|r| match r {
                Row::Entry(e) => e.id.to_string(),
                Row::Meal(name, entries) => format!(
                    "{name}{:?}",
                    entries.iter().map(|e| e.id).collect::<Vec<_>>()
                ),
            })
            .collect();
        // A meal of one shows as a plain entry.
        assert_eq!(shape, ["1", "Curry[2, 4]", "3", "5"]);
    }

    fn at(id: i64, hour: u32) -> LogEntry {
        LogEntry {
            hour,
            ..entry(id, None)
        }
    }

    /// Hours and gaps as "7[1,2]" and "8-11".
    fn shape(slots: &[Slot]) -> Vec<String> {
        slots
            .iter()
            .map(|s| match s {
                Slot::Hour(h, entries) => {
                    format!("{h}{:?}", entries.iter().map(|e| e.id).collect::<Vec<_>>())
                }
                Slot::Gap(a, b) => format!("{a}-{b}"),
            })
            .collect()
    }

    #[test]
    fn empty_hours_fold_into_gaps() {
        let entries = [at(1, 7), at(2, 7), at(3, 12), at(4, 13)];
        assert_eq!(
            shape(&slots(&entries, 6, 23)),
            ["6-6", "7[1, 2]", "8-11", "12[3]", "13[4]", "14-23"]
        );
    }

    #[test]
    fn an_empty_day_is_one_gap() {
        assert_eq!(shape(&slots(&[], 6, 23)), ["6-23"]);
    }

    #[test]
    fn no_gaps_at_the_edges_when_the_ends_have_food() {
        let entries = [at(1, 6), at(2, 23)];
        assert_eq!(shape(&slots(&entries, 6, 23)), ["6[1]", "7-22", "23[2]"]);
    }

    #[test]
    fn day_bars_show_how_each_day_went() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let past = today - Duration::days(1);
        let next = today + Duration::days(1);
        assert_eq!(day_tone(past, today, 0.0), "empty");
        assert_eq!(day_tone(today, today, 0.0), "empty");
        assert_eq!(day_tone(next, today, 0.0), "future");
        assert_eq!(day_tone(past, today, 0.5), "under");
        // Today isn't over yet, so it's not short of its target.
        assert_eq!(day_tone(today, today, 0.5), "");
        assert_eq!(day_tone(past, today, 0.9), "hit");
        assert_eq!(day_tone(today, today, 1.05), "hit");
        assert_eq!(day_tone(past, today, 1.2), "over");
        // Food logged ahead of time shows like any other day.
        assert_eq!(day_tone(next, today, 0.4), "");
    }
}
