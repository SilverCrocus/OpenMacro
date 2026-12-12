//! The same macro dial surrounds the dashboard total and the food diary.

use dioxus::prelude::*;
use openmacro_core::nutrients::NutrientProfile;
use openmacro_core::targets::MacroTargets;

use super::macros;

/// Radius and widths are in 320 × 320 artwork units. Leave room outside
/// each rounded cap so that even two complete arcs have a visible gap.
const RADIUS: f64 = 138.0;
const GAP: f64 = 14.8;

fn point(angle: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = angle.to_radians().sin_cos();
    (160.0 + radius * sin, 160.0 - radius * cos)
}

#[component]
pub fn MacroDial(totals: NutrientProfile, target: MacroTargets) -> Element {
    // Keep each nutrient in the same place even as a day's target changes.
    // Each arc fills independently against its own target in grams.
    let mut start = GAP / 2.0;
    let arcs = macros(&totals, target)
        .into_iter()
        .zip([0.4, 0.25, 0.35])
        .map(|(meter, share)| {
            let sweep = share * (360.0 - GAP * 3.0);
            let arc = segment(meter.tone, start, sweep, meter.fraction());
            start += sweep + GAP;
            arc
        });
    rsx! {
        svg { class: "macro-dial", "viewBox": "0 0 320 320", "aria-hidden": "true",
            {arcs}
        }
    }
}

fn segment(tone: &str, start: f64, sweep: f64, fraction: f64) -> Element {
    let (x, y) = point(start, RADIUS);
    let arc = |end| {
        let (x2, y2) = point(end, RADIUS);
        format!("M{x:.2} {y:.2} A{RADIUS} {RADIUS} 0 0 1 {x2:.2} {y2:.2}")
    };
    let progress = start + sweep * fraction;
    let (cx, cy) = point(progress, RADIUS);
    let fill = arc(progress);
    // Draw all the notches on the unfilled part with a single dashed path.
    let length = RADIUS * sweep.to_radians();
    let step = length / (length / 6.6).round();
    let dash = step - 2.0;
    let skip = if fraction == 0.0 { 0.0 } else { 16.0 };
    let ticks = ((length * (1.0 - fraction) - skip) / step).floor();
    let tick_angle = (ticks * step / RADIUS).to_degrees();
    rsx! {
        g { key: "{tone}", class: "dial-segment {tone}", fill: "none", stroke: "currentColor",
            path { class: "dial-track", d: arc(start + sweep), opacity: "0.24" }
            if ticks > 0.0 {
                path {
                    d: arc(start + tick_angle),
                    transform: "rotate({sweep - tick_angle} 160 160)",
                    "stroke-width": "16",
                    "stroke-dasharray": "2 {dash:.2}",
                    opacity: "0.48",
                }
            }
            if fraction > 0.0 {
                path { class: "dial-fill", d: "{fill}" }
                path { class: "dial-sheen", d: "{fill}", stroke: "url(#ring-sheen)" }
                circle { cx, cy, r: "4", stroke: "none", fill: "#000", opacity: "0.75" }
            }
        }
    }
}
