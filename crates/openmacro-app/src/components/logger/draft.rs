//! Closing a plate and choosing a different diary hour are explicit actions.
use super::{AppState, Icon, hour_label, use_back_handler};
use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;

fn when(date: NaiveDate, hour: u32) -> String {
    let format = if date.year() == crate::state::today().year() {
        "%a %-d %b"
    } else {
        "%-d %b %Y"
    };
    format!("{} · {}", date.format(format), hour_label(hour))
}

#[component]
pub(super) fn DraftChoice(on_keep: EventHandler<()>, on_cancel: EventHandler<()>) -> Element {
    let mut state = use_context::<AppState>();
    let plate = state.plate.read();
    let original = when(plate.date, plate.hour);
    let request = plate.requested;
    let title = if request.is_some() {
        "Move your draft?"
    } else {
        "Keep for later?"
    };
    let count = plate.items.len();
    use_back_handler(move |_| on_cancel.call(()));
    use_effect(|| {
        document::eval("document.querySelector('.draft-choice')?.focus({preventScroll:true})");
    });
    rsx! {
        div { class: "sheet-backdrop draft-shade", onclick: move |_| on_cancel.call(()),
            section { class: "sheet sheet-short draft-choice", tabindex: "-1",
                role: "dialog", aria_modal: "true", aria_label: title,
                onclick: move |event| event.stop_propagation(),
                onkeydown: move |event| if event.key() == Key::Escape { on_cancel.call(()); },
                header { class: "sheet-header",
                    h2 { "{title}" }
                    button { class: "icon-btn", aria_label: "Cancel", onclick: move |_| on_cancel.call(()),
                        Icon { name: "close" }
                    }
                }
                div { class: "sheet-body",
                    if let Some((date, hour)) = request {
                        p { "You already have a draft for {original}. Choose where to continue." }
                        button {
                            class: "primary draft-original",
                            onclick: move |_| state.plate.write().requested = None,
                            "Keep original time"
                        }
                        button {
                            class: "draft-move",
                            onclick: move |_| {
                                let mut plate = state.plate.write();
                                if let Some((day, time)) = plate.requested.take() {
                                    plate.date = day;
                                    plate.hour = time;
                                }
                            },
                            "Move to " {when(date, hour)}
                        }
                    } else {
                        div { class: "draft-summary",
                            Icon { name: "log" }
                            strong {
                                if count == 0 { "Food entry" }
                                else if count == 1 { "1 item" }
                                else { "{count} items" }
                            }
                            "{original}"
                        }
                        p { "Tap + to pick up where you left off while the app stays open. Nothing goes into your log yet." }
                        button { class: "primary draft-keep", onclick: move |_| on_keep.call(()),
                            "Keep for later"
                        }
                        button { class: "draft-discard", onclick: move |_| state.close_plate(),
                            "Discard draft"
                        }
                        button { class: "draft-edit", onclick: move |_| on_cancel.call(()),
                            "Keep editing"
                        }
                    }
                }
            }
        }
    }
}
