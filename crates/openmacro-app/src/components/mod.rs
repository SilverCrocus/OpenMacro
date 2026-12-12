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
mod icons;
mod insight;
mod library;
mod logger;
mod menu_snap;
mod more;
mod near_map;
mod plan;
mod recipe;
mod scan;
mod start;
pub mod toast;
#[cfg(not(feature = "play-store"))]
mod update;
mod weigh_in;

pub(crate) fn clear_ai_drafts() {
    ai_log::start_over();
    menu_snap::clear();
}

pub use dashboard::Dashboard;
pub use food_log::FoodLog;
pub use icons::Icon;
pub use insight::Insight;
pub use more::{More, MoreSection};
pub use plan::{Plan, PlanSection};
#[cfg(not(feature = "play-store"))]
pub use update::check_for_update;

use dioxus::prelude::*;
use openmacro_core::nutrients::{Nutrient, NutrientProfile};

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

    let covered = plate_open || check_in_open || editing.is_some() || copying.is_some();
    let route = use_route::<Route>();
    // A deep link always wins over first-run setup.
    let deep_link = !matches!(route, Route::Dashboard {});
    use_hook(move || {
        if deep_link && crate::prefs::PREFS.peek().setup == crate::prefs::Setup::Pending {
            crate::prefs::PREFS.write().setup = crate::prefs::Setup::Skipped;
        }
    });
    let setup = !deep_link
        && crate::prefs::PREFS.read().setup == crate::prefs::Setup::Pending
        && state.can_start_setup()
        && !plate_open
        && !check_in_open;
    // WebKit can move the underlying page when a keyboard opens inside a
    // fixed sheet. Remember the caller's position until the last sheet closes.
    // Navigation (including to settings from the logger) starts a new page.
    use_effect(use_reactive((&route, &setup), |_| {
        document::eval("delete document.documentElement.dataset.returnTop; window.scrollTo(0, 0)");
    }));
    use_effect(use_reactive((&covered,), |(open,)| {
        if open {
            document::eval("document.documentElement.dataset.returnTop = window.scrollY");
        } else {
            document::eval(
                "const {dataset} = document.documentElement;
                 const saved = dataset.returnTop;
                 delete dataset.returnTop;
                 if (saved !== undefined) window.scrollTo(0, Number(saved));",
            );
        }
    }));
    #[cfg(target_os = "android")]
    crate::back::use_system_back(route != Route::Dashboard {});

    rsx! {
        div { class: "app", class: if setup { "first-run" },
            class: if crate::prefs::PREFS.read().reduce_motion { "reduced-motion" },
            class: if covered { "sheet-open" },
            if setup {
                start::Start {}
            } else {
                main { class: if matches!(route, Route::Dashboard {}) { "content dashboard" } else { "content" }, Outlet::<Route> {} }
                NavBar {}
            }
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
                onclick: move |_| {
                    // Returning to a draft must not move its food to another day or meal.
                    let (date, hour) = {
                        let plate = state.plate.peek();
                        if plate.items.is_empty() {
                            let date = if on_log { (state.selected_date)() } else { crate::state::today() };
                            (date, current_hour())
                        } else {
                            (plate.date, plate.hour)
                        }
                    };
                    state.open_plate(date, hour);
                },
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

/// Group whole numbers for display, including energy in kcal or kJ.
pub fn grouped(mut digits: String) -> String {
    let sign = usize::from(digits.starts_with('-'));
    let mut i = digits.len();
    while i > sign + 3 {
        i -= 3;
        digits.insert(i, ',');
    }
    digits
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

// Separate SVG documents keep the gradient IDs local to each food, even
// when several servings of the same food appear in one list.
static FOOD_ART: Asset = asset!("/assets/icons/foods", AssetOptions::folder());

/// The name is always present in the row, so the illustration is decorative.
pub fn food_icon(name: &str) -> Element {
    use crate::food_icon::Picture;
    rsx! {
        span { class: "food-icon", aria_hidden: "true",
            match crate::food_icon::food_icon(name) {
                Picture::Art(file) => rsx! { img { src: "{FOOD_ART}/{file}.svg", alt: "" } },
                Picture::Emoji(glyph) => rsx! { "{glyph}" },
            }
        }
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
