//! Session-only previews. This is deliberately separate from saved settings,
//! backups and store ownership. There are no purchase actions in this build.
use dioxus::prelude::*;
use openmacro_core::nutrients::Nutrient;

use super::super::{Icon, dashboard, fmt0, grouped};
use super::Appearance;
use crate::Route;
use crate::feedback::Feedback;
use crate::prefs;
use crate::state::{AppState, CoachSnapshot, day_totals, today};

const NOTE: &str = "Free preview. Restart the app to return to Midnight Mint.";

pub(super) const PREVIEW: bool = cfg!(any(debug_assertions, target_arch = "wasm32"));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Palette {
    MidnightMint,
    SeaGlass,
    Citrus,
}

impl Palette {
    const ALL: [Self; 3] = [Self::MidnightMint, Self::SeaGlass, Self::Citrus];

    fn code(self) -> &'static str {
        match self {
            Self::MidnightMint => "midnight",
            Self::SeaGlass => "sea-glass",
            Self::Citrus => "citrus",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::MidnightMint => "Midnight Mint",
            Self::SeaGlass => "Sea Glass",
            Self::Citrus => "Citrus",
        }
    }

    fn preview(self) {
        if PREVIEW && *ACTIVE.peek() != self {
            *ACTIVE.write() = self;
            document::eval(&format!(
                "document.documentElement.dataset.palette = '{}';",
                self.code()
            ));
            Feedback::Selection.play();
        }
    }
}

static ACTIVE: GlobalSignal<Palette> = Signal::global(|| Palette::MidnightMint);

#[component]
pub(super) fn ColourLink() -> Element {
    let current = ACTIVE();
    rsx! {
        super::super::PageLink { to: super::page("colours"), class:"colour-link",
            span { class:"colour-dots", aria_hidden:"true", i {} i {} i {} }
            span { "App colours" }
            span { class:"colour-value", "{current.name()}" }
            Icon {name:"right"}
        }
    }
}

#[component]
pub(super) fn Preview() -> Element {
    let current = ACTIVE();
    rsx! {
        section { class:"palette-preview",
            Today {}
            Appearance {}
            div { class:"palette-list", role:"group", aria_label:"Choose a colour palette",
                for palette in Palette::ALL {
                    button { key:"{palette.code()}", class:"palette-row",
                        aria_pressed: current == palette,
                        onclick:move |_| palette.preview(),
                        span { class:"palette-tile", "data-swatch":palette.code(), aria_hidden:"true",
                            svg { "viewBox":"0 0 56 56", fill:"none", "stroke-width":"7", "stroke-linecap":"round",
                                path { d:"M34 7 A22 22 0 0 1 48 37", stroke:"var(--swatch-p)" }
                                path { d:"M40 46 A22 22 0 0 1 16 46", stroke:"var(--swatch-f)" }
                                path { d:"M8 37 A22 22 0 0 1 22 7", stroke:"var(--swatch-c)" }
                            }
                        }
                        span { class:"palette-name",
                            "{palette.name()}"
                            small { if palette == Palette::MidnightMint { "Included" } else { "Supporter preview" } }
                        }
                        span { class:"palette-check", aria_hidden:"true",
                            if current == palette { Icon {name:"check"} }
                        }
                    }
                }
            }
            p { class:"palette-note",
                "{NOTE}"
            }
        }
    }
}

#[component]
fn Today() -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let date = today();
    let target = coach.read().target_for(date);
    let totals = day_totals(&state.log.read(), date);
    let meters = dashboard::macros(&totals, target);
    let (left, over) = dashboard::remaining_text(
        prefs::energy_value(totals.get_or_zero(Nutrient::Energy)),
        prefs::energy_value(target.kcal),
    );
    let word = if over { "over" } else { "left" };
    let figure = grouped(left);
    rsx! {
        Link { class:"colour-day", to: Route::Dashboard {},
            div { class:"colour-heading", b { "Today" } span { "Dashboard" Icon {name:"right"} } }
            div { class:"colour-summary",
                div { class:"colour-dial",
                    dashboard::MacroDial { totals, target }
                    div {
                        strong { class:if figure.len()>5 { "long" }, "{figure}" }
                        span { "{prefs::energy_symbol()} {word}" }
                    }
                }
                div { class:"colour-macros",
                    for meter in meters {
                        div { class:"colour-meter {meter.tone}", key:"{meter.tone}",
                            span { "{meter.name}" }
                            b { {fmt0(meter.eaten)} " g" }
                            i { aria_hidden:"true", style:"--amount: {meter.fraction()*100.0}%;" }
                        }
                    }
                }
            }
        }
    }
}
