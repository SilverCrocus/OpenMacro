//! Screens and shared UI pieces.

pub mod ai_log;
mod camera;
pub mod celebrate;
mod chart;
mod checkin;
mod copy;
mod dashboard;
mod eat_out;
mod edit_entry;
mod food_log;
#[cfg(not(target_arch = "wasm32"))]
mod health;
mod insight;
mod library;
mod logger;
mod menu_snap;
mod more;
mod near_map;
mod plan;
mod recipe;
mod scan;
pub mod toast;
mod update;

pub use dashboard::Dashboard;
pub use food_log::FoodLog;
pub use insight::Insight;
pub use more::{More, MoreSection};
pub use plan::{Plan, PlanSection};
pub use update::check_for_update;

use dioxus::prelude::*;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};
use openmacro_core::targets::MacroTargets;

use crate::Route;
use crate::back::use_back_handler;
use crate::state::{AppState, current_hour};
use checkin::CheckInSheet;
use logger::Logger;

#[component]
pub fn Shell() -> Element {
    let state = use_context::<AppState>();
    let plate_open = state.plate.read().open;
    let check_in_open = (state.check_in_open)();
    let editing = (state.editing)();
    let copying = (state.copying)();

    // Each tab starts at the top instead of inheriting the previous tab's scroll position.
    let route = use_route::<Route>();
    use_effect(use_reactive((&route,), |_| {
        document::eval("window.scrollTo(0, 0)");
    }));
    #[cfg(target_os = "android")]
    crate::back::use_system_back(route != Route::Dashboard {});

    rsx! {
        div { class: "app",
            main { class: "content", Outlet::<Route> {} }
            NavBar {}
            if plate_open {
                Logger {}
            }
            if check_in_open {
                CheckInSheet {}
            }
            if let Some(entry) = editing {
                edit_entry::EditEntrySheet { key: "{entry.id}", entry }
            }
            if let Some(copying) = copying {
                copy::CopySheet { copying }
            }
            toast::ToastView {}
            celebrate::Celebrations {}
            RingDefs {}
        }
    }
}

#[component]
fn NavBar() -> Element {
    let state = use_context::<AppState>();
    let waiting = state.plate.read().items.len();
    // A tab stays marked on the pages it leads to, such as Plan's goal page.
    let route = use_route::<Route>();
    let tab = move |on: bool| if on { "tab active" } else { "tab" };
    let on_dashboard = matches!(route, Route::Dashboard {} | Route::Insight { .. });
    let on_log = matches!(route, Route::FoodLog {});
    let on_plan = matches!(route, Route::Plan {} | Route::PlanSection { .. });
    let on_more = matches!(route, Route::More {} | Route::MoreSection { .. });
    rsx! {
        nav { class: "tabbar",
            Link { to: Route::Dashboard {}, class: tab(on_dashboard),
                Icon { name: "dashboard" }
                span { "Dashboard" }
            }
            Link { to: Route::FoodLog {}, class: tab(on_log),
                Icon { name: "log" }
                span { "Log" }
            }
            button {
                class: "tab-add",
                aria_label: if waiting > 0 { "Log food ({waiting} on the plate)" } else { "Log food" },
                onclick: move |_| state.open_plate((state.selected_date)(), current_hour()),
                Icon { name: "plus" }
                // Keyed by the count, so the badge pops each time it changes.
                for count in (waiting > 0).then_some(waiting) {
                    span { key: "{count}", class: "tab-add-badge", "{count}" }
                }
            }
            Link { to: Route::Plan {}, class: tab(on_plan),
                Icon { name: "plan" }
                span { "Plan" }
            }
            Link { to: Route::More {}, class: tab(on_more),
                Icon { name: "more" }
                span { "More" }
            }
        }
    }
}

/// The title of a page that opens from another, with a way back to it. The
/// system Back button returns there too.
#[component]
pub fn SubPageHeader(title: String, back: Route) -> Element {
    let nav = navigator();
    let parent = back.clone();
    use_back_handler(move |_| {
        nav.push(parent.clone());
    });
    rsx! {
        header { class: "page-header insight-header",
            Link { to: back, class: "icon-btn", aria_label: "Back",
                Icon { name: "left" }
            }
            h1 { "{title}" }
        }
    }
}

/// A row in a grouped list that opens another page: a tinted symbol, a
/// name, its current value and a chevron.
#[component]
pub fn ListRow(
    to: Route,
    icon: &'static str,
    #[props(default)] tone: &'static str,
    label: String,
    #[props(default)] value: String,
) -> Element {
    rsx! {
        Link { to, class: "list-row tone-{tone}",
            span { class: "tile-icon", Icon { name: icon } }
            span { class: "list-label", "{label}" }
            span { class: "list-value", "{value}" }
            span { class: "list-chevron", Icon { name: "right" } }
        }
    }
}

/// Simple stroked line icons.
#[component]
pub fn Icon(name: &'static str) -> Element {
    let body = match name {
        "dashboard" => rsx! {
            rect { x: "3", y: "3", width: "7", height: "9", rx: "1.5" }
            rect { x: "14", y: "3", width: "7", height: "5", rx: "1.5" }
            rect { x: "14", y: "12", width: "7", height: "9", rx: "1.5" }
            rect { x: "3", y: "16", width: "7", height: "5", rx: "1.5" }
        },
        "log" => rsx! {
            line { x1: "9", y1: "6", x2: "20", y2: "6" }
            line { x1: "9", y1: "12", x2: "20", y2: "12" }
            line { x1: "9", y1: "18", x2: "20", y2: "18" }
            circle { cx: "4.5", cy: "6", r: "1" }
            circle { cx: "4.5", cy: "12", r: "1" }
            circle { cx: "4.5", cy: "18", r: "1" }
        },
        "plus" => rsx! {
            line { x1: "12", y1: "5", x2: "12", y2: "19" }
            line { x1: "5", y1: "12", x2: "19", y2: "12" }
        },
        "plan" => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            circle { cx: "12", cy: "12", r: "5" }
            circle { cx: "12", cy: "12", r: "1" }
        },
        "more" => rsx! {
            circle { cx: "5", cy: "12", r: "1.5" }
            circle { cx: "12", cy: "12", r: "1.5" }
            circle { cx: "19", cy: "12", r: "1.5" }
        },
        "close" => rsx! {
            line { x1: "6", y1: "6", x2: "18", y2: "18" }
            line { x1: "18", y1: "6", x2: "6", y2: "18" }
        },
        "left" => rsx! {
            polyline { points: "15 18 9 12 15 6" }
        },
        "right" => rsx! {
            polyline { points: "9 18 15 12 9 6" }
        },
        "copy" => rsx! {
            rect { x: "8", y: "8", width: "12", height: "12", rx: "2" }
            path { d: "M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" }
        },
        "edit" => rsx! {
            path { d: "M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16v4z" }
            line { x1: "13.5", y1: "6.5", x2: "17.5", y2: "10.5" }
        },
        "fit" => rsx! {
            path { d: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" }
        },
        "locate" => rsx! {
            circle { cx: "12", cy: "12", r: "7" }
            circle { cx: "12", cy: "12", r: "2.5" }
            path { d: "M12 2v3M12 19v3M2 12h3M19 12h3" }
        },
        "search" => rsx! {
            circle { cx: "11", cy: "11", r: "7" }
            line { x1: "20", y1: "20", x2: "16", y2: "16" }
        },
        "flame" => rsx! {
            path { d: "M12 3c1 3 5 5.5 5 10a5 5 0 0 1-10 0c0-2.5 1.5-4 2.5-5 .3 1.6 1 2.6 2 3 .5-2.5-.5-5.5.5-8z" }
        },
        "scale" => rsx! {
            rect { x: "3", y: "4", width: "18", height: "16", rx: "4" }
            path { d: "M8.5 10a3.5 3.5 0 0 1 7 0" }
            line { x1: "12", y1: "10", x2: "13.3", y2: "8.2" }
        },
        "balance" => rsx! {
            path { d: "M7 20V4" }
            polyline { points: "4 7 7 4 10 7" }
            path { d: "M17 4v16" }
            polyline { points: "14 17 17 20 20 17" }
        },
        "pie" => rsx! {
            path { d: "M11 4a8 8 0 1 0 9 9h-9z" }
            path { d: "M14 3.3A8 8 0 0 1 20.7 10H14z" }
        },
        "flag" => rsx! {
            path { d: "M5 21V4" }
            path { d: "M5 4h12l-2.5 4.5L17 13H5" }
        },
        "leaf" => rsx! {
            path { d: "M5 19c0-8 5-14 14-14 0 9-6 14-14 14z" }
            line { x1: "5", y1: "19", x2: "13", y2: "11" }
        },
        "ruler" => rsx! {
            rect { x: "3", y: "8", width: "18", height: "8", rx: "2" }
            path { d: "M7 8v3M11 8v4M15 8v3" }
        },
        "drop" => rsx! {
            path { d: "M12 3c3 4 6 7.2 6 10.5a6 6 0 0 1-12 0C6 10.2 9 7 12 3z" }
        },
        "calendar-check" => rsx! {
            rect { x: "3", y: "5", width: "18", height: "16", rx: "3" }
            path { d: "M8 3v4M16 3v4M3 10h18" }
            polyline { points: "9 15 11 17 15 13" }
        },
        "barcode" => rsx! {
            path { d: "M3 7V5a2 2 0 0 1 2-2h2M17 3h2a2 2 0 0 1 2 2v2M21 17v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2" }
            path { d: "M8 8v8M12 8v8M16 8v8" }
        },
        "sparkles" => rsx! {
            path { d: "M11 3l1.8 5.2L18 10l-5.2 1.8L11 17l-1.8-5.2L4 10l5.2-1.8z" }
            path { d: "M18.5 14.5l.7 1.8 1.8.7-1.8.7-.7 1.8-.7-1.8-1.8-.7 1.8-.7z" }
        },
        "utensils" => rsx! {
            path { d: "M6 3v6a2 2 0 0 0 2 2v10M10 3v6a2 2 0 0 1-2 2M8 3v5" }
            path { d: "M18 21V3c-2.2 1.5-3.5 4-3.5 7.5 0 1.6 1.2 2.5 3.5 2.5" }
        },
        "bolt" => rsx! {
            path { d: "M13 3L5 14h6l-1 7 8-11h-6z" }
        },
        "user" => rsx! {
            circle { cx: "12", cy: "8", r: "4" }
            path { d: "M4.5 21a7.5 7.5 0 0 1 15 0" }
        },
        "palette" => rsx! {
            path { d: "M12 3a9 9 0 1 0 0 18c1.1 0 1.8-.9 1.5-1.9-.3-1 .4-2.1 1.5-2.1H17a4 4 0 0 0 4-4c0-5.5-4-10-9-10z" }
            circle { cx: "7.5", cy: "11", r: "1" }
            circle { cx: "10.5", cy: "7", r: "1" }
            circle { cx: "15", cy: "8", r: "1" }
        },
        "database" => rsx! {
            ellipse { cx: "12", cy: "6", rx: "7", ry: "3" }
            path { d: "M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3" }
        },
        "heart" => rsx! {
            path { d: "M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 12 7.3a4.3 4.3 0 0 1 7.5 2.5C19.5 15.4 12 20 12 20z" }
        },
        "cloud" => rsx! {
            path { d: "M7 18a4.5 4.5 0 0 1-.6-9A6 6 0 0 1 18 9.5a4.3 4.3 0 0 1-.5 8.5H7z" }
            path { d: "M12 16v-5M9.5 13.5 12 11l2.5 2.5" }
        },
        "info" => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 11v5M12 8h.01" }
        },
        "sliders" => rsx! {
            path { d: "M4 7h10M18 7h2M4 17h4M12 17h8" }
            circle { cx: "16", cy: "7", r: "2" }
            circle { cx: "10", cy: "17", r: "2" }
        },
        "book" => rsx! {
            path { d: "M5 5.5A2.5 2.5 0 0 1 7.5 3H19v14H7.5A2.5 2.5 0 0 0 5 19.5z" }
            path { d: "M5 19.5A2.5 2.5 0 0 0 7.5 22H19v-5" }
        },
        "check" => rsx! {
            polyline { points: "20 6 9 17 4 12" }
        },
        "camera" => rsx! {
            path { d: "M4 8a2 2 0 0 1 2-2h1.6l1.4-2h6l1.4 2H18a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z" }
            circle { cx: "12", cy: "13", r: "3.6" }
        },
        "image" => rsx! {
            rect { x: "3", y: "4", width: "18", height: "16", rx: "3" }
            circle { cx: "9", cy: "9.5", r: "1.6" }
            path { d: "M21 15.5l-5-5L6 20" }
        },
        // Typing words instead of taking a photo.
        "type" => rsx! {
            path { d: "M5 7V5h14v2M12 5v14M9 19h6" }
        },
        "retake" => rsx! {
            path { d: "M3.5 12a8.5 8.5 0 1 0 2.6-6.1L3.5 8.5" }
            path { d: "M3.5 3.5v5h5" }
        },
        "arrow-up" => rsx! {
            path { d: "M12 19V5M5.5 11.5 12 5l6.5 6.5" }
        },
        "chevron-down" => rsx! {
            polyline { points: "6 9 12 15 18 9" }
        },
        // Protein.
        "drumstick" => rsx! {
            path {
                d: "M9.6 14.4C8.4 10.6 10.4 4.4 15.2 3.6c3.9-.6 6.6 2.7 5.2 6.4-1.3 3.6-7.2 5.6-10.8 4.4z",
                fill: "currentColor",
                "fill-opacity": "0.25",
            }
            line { x1: "9.6", y1: "14.4", x2: "6.4", y2: "17.6" }
            circle { cx: "4.9", cy: "17.1", r: "1.5" }
            circle { cx: "6.9", cy: "19.1", r: "1.5" }
        },
        // Carbs.
        "wheat" => rsx! {
            line { x1: "12", y1: "21", x2: "12", y2: "8" }
            ellipse { cx: "12", cy: "4.6", rx: "1.5", ry: "2.4" }
            ellipse { cx: "9.4", cy: "9.6", rx: "1.5", ry: "2.6", transform: "rotate(-40 9.4 9.6)" }
            ellipse { cx: "14.6", cy: "9.6", rx: "1.5", ry: "2.6", transform: "rotate(40 14.6 9.6)" }
            ellipse { cx: "9.4", cy: "14.8", rx: "1.5", ry: "2.6", transform: "rotate(-40 9.4 14.8)" }
            ellipse { cx: "14.6", cy: "14.8", rx: "1.5", ry: "2.6", transform: "rotate(40 14.6 14.8)" }
        },
        _ => rsx! {},
    };
    rsx! {
        svg {
            class: "icon",
            "viewBox": "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            {body}
        }
    }
}

/// A progress ring; `fraction` of 1.0 is a full circle. `tone` colours it
/// (`protein`, `fat`, `carbs`) or styles it (`glow`, and the day states in
/// the food log); without one it uses the accent.
#[component]
pub fn Ring(fraction: f64, size: u32, #[props(default)] tone: &'static str) -> Element {
    let pct = fraction.clamp(0.0, 1.0) * 100.0;
    let class = if fraction > 1.05 {
        "ring-fill over"
    } else {
        "ring-fill"
    };
    rsx! {
        svg { class: "ring {tone}", width: "{size}", height: "{size}", "viewBox": "0 0 36 36",
            circle { class: "ring-track", cx: "18", cy: "18", r: "15.9155", fill: "none", "stroke-width": "3.5" }
            if pct >= 0.5 {
                {arc(class, pct)}
                {arc("ring-sheen", pct)}
            }
        }
    }
}

/// A ring's arc from the top, `pct` of the way round.
fn arc(class: &'static str, pct: f64) -> Element {
    rsx! {
        circle {
            class,
            cx: "18",
            cy: "18",
            r: "15.9155",
            fill: "none",
            "stroke-width": "3.5",
            "stroke-dasharray": "{pct} 100",
            "stroke-linecap": "round",
            transform: "rotate(-90 18 18)",
        }
    }
}

/// The sheen gradient and glow filter that every [`Ring`] uses, drawn once
/// so their ids are unique on the page.
#[component]
fn RingDefs() -> Element {
    rsx! {
        svg { class: "ring-defs", width: "0", height: "0", "aria-hidden": "true",
            defs {
                // Lighter at the top of the ring. The arcs are turned a
                // quarter anticlockwise, so right to left here is top to
                // bottom on screen.
                linearGradient { id: "ring-sheen", x1: "1", y1: "0", x2: "0", y2: "0",
                    stop { offset: "0", "stop-color": "#fff", "stop-opacity": "0.4" }
                    stop { offset: "0.6", "stop-color": "#fff", "stop-opacity": "0" }
                }
                // A soft glow in the arc's own colour.
                filter { id: "ring-glow", x: "-50%", y: "-50%", width: "200%", height: "200%",
                    feGaussianBlur { "in": "SourceGraphic", "stdDeviation": "1.2", result: "blur" }
                    feComponentTransfer { "in": "blur", result: "glow",
                        feFuncA { r#type: "linear", slope: "0.7" }
                    }
                    feMerge {
                        feMergeNode { "in": "glow" }
                        feMergeNode { "in": "SourceGraphic" }
                    }
                }
            }
        }
    }
}

/// A whole number that glides to each new value rather than jumping. With
/// `from`, it also counts from there when it first appears, alongside a
/// ring drawing in. See `.count` in main.css.
#[component]
pub fn Count(value: i64, from: Option<i64>) -> Element {
    let style = match from {
        Some(from) => format!("--num: {value}; --from: {from}"),
        None => format!("--num: {value}"),
    };
    // The figure on screen is CSS generated content, hidden from screen
    // readers, so they read this copy instead.
    rsx! {
        span { class: if from.is_some() { "count from" } else { "count" }, style,
            span { class: "visually-hidden", "{value}" }
        }
    }
}

/// A line through `values`, scaled to fill its box.
#[component]
pub fn Sparkline(values: Vec<f64>, class: &'static str) -> Element {
    if values.len() < 2 {
        return rsx! {
            svg { class: "spark {class}" }
        };
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(1e-9);
    let step = 100.0 / (values.len() - 1) as f64;
    let points = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            format!(
                "{:.2},{:.2}",
                i as f64 * step,
                28.0 - (v - min) / span * 26.0
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    // The area under the line, fading out towards the bottom.
    let area = format!("0,30 {points} 100,30");
    let fade = format!("spark-fade-{class}");
    rsx! {
        svg { class: "spark {class}", "viewBox": "0 0 100 30", "preserveAspectRatio": "none",
            defs {
                linearGradient { id: "{fade}", x1: "0", y1: "0", x2: "0", y2: "1",
                    stop { offset: "0", "stop-color": "currentColor", "stop-opacity": "0.28" }
                    stop { offset: "1", "stop-color": "currentColor", "stop-opacity": "0" }
                }
            }
            polygon { points: area, fill: "url(#{fade})", stroke: "none" }
            polyline {
                points,
                fill: "none",
                stroke: "currentColor",
                "stroke-width": "2",
                "vector-effect": "non-scaling-stroke",
            }
        }
    }
}

/// One compact row of calories and macros against targets. Tapping it switches
/// between what has been eaten and what remains.
#[component]
pub fn MacroStrip(totals: NutrientProfile, target: MacroTargets) -> Element {
    let mut remaining = use_signal(|| false);
    // Each cell's symbol matches the dashboard's macro cards.
    let cells = [
        ("flame", Nutrient::Energy, target.kcal, "kcal"),
        ("drumstick", Nutrient::Protein, target.protein_g, "protein"),
        ("drop", Nutrient::Fat, target.fat_g, "fat"),
        ("wheat", Nutrient::Carbs, target.carbs_g, "carbs"),
    ];
    let mode = if remaining() { "Remaining" } else { "Eaten" };
    rsx! {
        button {
            class: "macro-strip",
            aria_label: "{mode}. Tap to switch between eaten and remaining.",
            onclick: move |_| remaining.set(!remaining()),
            for (icon , nutrient , goal , class) in cells {
                {
                    let value = totals.get_or_zero(nutrient);
                    let shown = if remaining() { (goal - value).max(0.0) } else { value };
                    let width = (value / goal.max(1.0) * 100.0).clamp(0.0, 100.0);
                    let over = value > goal * 1.05;
                    let num = move |v: f64| {
                        if nutrient == Nutrient::Energy { crate::prefs::energy(v) } else { fmt0(v) }
                    };
                    rsx! {
                        div { key: "{class}", class: if over { "macro-cell {class} over" } else { "macro-cell {class}" },
                            div { class: "macro-cell-text",
                                span { class: "macro-icon", Icon { name: icon } }
                                span { class: "num", {num(shown)} }
                                if remaining() {
                                    span { class: "muted", "left" }
                                } else {
                                    span { class: "muted", "/{num(goal)}" }
                                }
                            }
                            div { class: "bar-track",
                                div { class: "bar-fill", style: "width: {width}%" }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn fmt0(v: f64) -> String {
    unsigned_zero(format!("{:.0}", v))
}

pub fn fmt1(v: f64) -> String {
    unsigned_zero(format!("{:.1}", v))
}

/// "-0" and "-0.0" (from rounding tiny negatives, or summing nothing,
/// which gives -0.0) read as zero.
pub fn unsigned_zero(text: String) -> String {
    match text.strip_prefix('-') {
        Some(rest) if rest.chars().all(|c| c == '0' || c == '.') => rest.to_string(),
        _ => text,
    }
}

/// An hour in the user's clock format.
pub fn hour_label(hour: u32) -> String {
    hour_text(hour, crate::prefs::PREFS.read().clock_24h)
}

fn hour_text(hour: u32, clock_24h: bool) -> String {
    if clock_24h {
        return format!("{hour:02}:00");
    }
    match hour {
        0 => "12 AM".into(),
        1..=11 => format!("{hour} AM"),
        12 => "12 PM".into(),
        _ => format!("{} PM", hour - 12),
    }
}

/// "12P 4F 30C"
pub fn macro_line(n: &NutrientProfile) -> String {
    format!(
        "{}P {}F {}C",
        fmt0(n.get_or_zero(Nutrient::Protein)),
        fmt0(n.get_or_zero(Nutrient::Fat)),
        fmt0(n.get_or_zero(Nutrient::Carbs))
    )
}

/// A food's picture at the start of its row in a list (see `food_icon`).
pub fn food_icon(name: &str) -> Element {
    rsx! {
        span { class: "food-icon", aria_hidden: "true", {crate::food_icon::food_icon(name)} }
    }
}

/// [`macro_line`] with each macro in its own colour, for lists of foods.
pub fn macro_tags(n: &NutrientProfile) -> Element {
    rsx! {
        span { class: "macro-tag protein", {fmt0(n.get_or_zero(Nutrient::Protein))} "P" }
        " "
        span { class: "macro-tag fat", {fmt0(n.get_or_zero(Nutrient::Fat))} "F" }
        " "
        span { class: "macro-tag carbs", {fmt0(n.get_or_zero(Nutrient::Carbs))} "C" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_negative_zero() {
        assert_eq!(fmt0(-0.0), "0");
        assert_eq!(fmt0(-0.3), "0");
        assert_eq!(fmt1(-0.04), "0.0");
        assert_eq!(fmt0(-12.0), "-12");
        assert_eq!(fmt0([0.0f64; 0].iter().sum::<f64>()), "0");
    }

    #[test]
    fn hour_labels() {
        assert_eq!(hour_text(0, false), "12 AM");
        assert_eq!(hour_text(9, false), "9 AM");
        assert_eq!(hour_text(12, false), "12 PM");
        assert_eq!(hour_text(23, false), "11 PM");
        assert_eq!(hour_text(0, true), "00:00");
        assert_eq!(hour_text(9, true), "09:00");
        assert_eq!(hour_text(23, true), "23:00");
    }
}
