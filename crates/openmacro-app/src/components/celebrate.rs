//! A moment of celebration after logging: a card at the top of the screen
//! with a burst of confetti in the macros' colours, for a logging streak's
//! milestone or reaching the day's protein target.
//!
//! Only logging a plate sets one off (see [`plate_logged`]), so opening the
//! app, loading demo data or restoring a backup never does.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_core::nutrients::Nutrient;

use super::{Icon, fmt0};
use crate::state::{AppState, CoachSnapshot, day_totals, today};
use crate::streak;

/// How long a celebration stays, in milliseconds.
const SHOWN_FOR_MS: u32 = 4500;

#[derive(Debug, Clone, PartialEq)]
enum Celebration {
    /// A logging streak reached a milestone of this many days.
    Streak(u32),
    /// Today's protein reached its target: eaten and target, in grams.
    Protein(f64, f64),
}

/// The celebration showing, numbered so a newer one replaces it.
static SHOWING: GlobalSignal<Option<(u64, Celebration)>> = Signal::global(|| None);

/// Counts plates logged, so [`Celebrations`] knows a change to the log came
/// from logging one.
static PLATES_LOGGED: GlobalSignal<u64> = Signal::global(|| 0);

/// Called once a plate has been logged.
pub fn plate_logged() {
    *PLATES_LOGGED.write() += 1;
}

pub(super) fn clear() {
    *SHOWING.write() = None;
}

fn show(celebration: Celebration) {
    // The counter survives a manual dismissal so the old timer cannot hide
    // a second milestone.
    let id = *PLATES_LOGGED.peek();
    *SHOWING.write() = Some((id, celebration));
    spawn_forever(async move {
        let wait = format!("await new Promise((r) => setTimeout(r, {SHOWN_FOR_MS})); return true;");
        let _ = document::eval(&wait).await;
        let mut showing = SHOWING.write();
        if showing.as_ref().is_some_and(|(shown, _)| *shown == id) {
            *showing = None;
        }
    });
}

/// What the last look at the log found.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    plates: u64,
    day: chrono::NaiveDate,
    streak: u32,
    protein_reached: bool,
}

/// Watches the log and celebrates what logging a plate just achieved, then
/// shows the celebration.
#[component]
pub fn Celebrations() -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let mut seen = use_signal(|| None::<Seen>);
    use_effect(move || {
        let plates = PLATES_LOGGED();
        let day = today();
        let log = state.log.read();
        let streak = streak::logging_streak(&log, &state.day_status.read(), day);
        let protein = day_totals(&log, day).get_or_zero(Nutrient::Protein);
        let target = coach.read().target_for(day).protein_g;
        let now = Seen {
            plates,
            day,
            streak,
            protein_reached: target > 0.0 && protein >= target,
        };
        let before = *seen.peek();
        seen.set(Some(now));
        // Only a plate just logged today, on a day already being watched.
        let Some(before) = before.filter(|b| b.plates != plates && b.day == day) else {
            return;
        };
        if streak == before.streak + 1 && streak::is_milestone(streak) {
            show(Celebration::Streak(streak));
        } else if now.protein_reached && !before.protein_reached {
            show(Celebration::Protein(protein, target));
        }
    });

    let Some((id, celebration)) = SHOWING.read().clone() else {
        return rsx! {};
    };
    let (icon, tone, title, detail) = match celebration {
        Celebration::Streak(days) => (
            "flame",
            "streak",
            format!("{days} days in a row"),
            "You logged food on each of those days.".to_string(),
        ),
        Celebration::Protein(eaten, target) => (
            "drumstick",
            "protein",
            "Protein target reached".to_string(),
            format!("{} of {} g today.", fmt0(eaten), fmt0(target)),
        ),
    };
    rsx! {
        div {
            key: "{id}",
            class: "celebration {tone}",
            role: "status",
            aria_live: "polite",
            onclick: move |_| clear(),
            span { class: "celebration-badge",
                Icon { name: icon }
                // Confetti bursting from the badge, in the macros' colours.
                span { class: "confetti", aria_hidden: "true",
                    for i in 0..16u32 {
                        span {
                            key: "{i}",
                            class: "confetti-bit",
                            style: "--angle: {i * 360 / 16 + 7 * (i % 3)}deg; --distance: {46 + 14 * (i % 4)}px; --spin: {90 + 70 * (i % 5)}deg; --bit: var(--{CONFETTI[i as usize % 4]}); animation-delay: {150 + 20 * (i % 4)}ms",
                        }
                    }
                }
            }
            div { class: "celebration-text",
                p { class: "celebration-title", "{title}" }
                p { class: "muted small", "{detail}" }
            }
        }
    }
}

/// The confetti's colours, by name of their CSS variable.
const CONFETTI: [&str; 4] = ["accent", "protein", "fat", "carbs"];
