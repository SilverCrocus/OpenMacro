//! Manual entry and camera scans both start with the on-device catalogue.

use dioxus::prelude::*;
use openmacro_core::food::Food;

use super::Icon;
use crate::barcode;
use crate::food_search::{self, Database};
use crate::state::AppState;

pub(super) fn local_product(
    foods: Resource<Option<Database>>,
    custom: Signal<Vec<Food>>,
    code: &str,
) -> Option<Food> {
    let guard = foods.read();
    food_search::by_barcode(
        guard.as_ref().and_then(Option::as_ref),
        &custom.read(),
        code,
    )
    .map(|found| found.food)
}

#[derive(Clone, PartialEq)]
enum Online {
    Ask,
    Checking,
    Missing,
    Failed,
}

/// A choice for one barcode only. Mount it with the code as its key so editing
/// a number or dismissing the card drops the pending UI task and its result.
#[component]
pub(super) fn UnknownBarcode(
    code: String,
    on_found: EventHandler<Food>,
    on_create: EventHandler<String>,
    #[props(default)] on_rescan: Option<EventHandler<()>>,
) -> Element {
    let mut status = use_signal(|| Online::Ask);
    let checking = status() == Online::Checking;
    let missing = status() == Online::Missing;
    let (title, action) = match status() {
        Online::Ask => ("No match on this device", "Check online"),
        Online::Checking => ("Checking Open Food Facts…", "Checking…"),
        Online::Missing => ("No usable product details", ""),
        Online::Failed => ("Couldn’t reach Open Food Facts", "Try again"),
    };
    let lookup_code = code.clone();
    rsx! {
        section { class: "barcode-choice", aria_label: "Barcode options",
            div { class: "barcode-heading",
                Icon { name: "barcode" }
                span { "{code}" }
                if let Some(rescan) = on_rescan {
                    button { class:"link-btn", onclick: move |_| rescan.call(()), "Scan again" }
                }
            }
            h3 { role: "status", "{title}" }
            if missing {
                p { "You can enter the nutrition information from the packet." }
            } else {
                p { "An online check sends the barcode to Open Food Facts. The camera image stays on your device." }
            }
            div { class: "barcode-actions",
                button { class: if missing { "primary" },
                    onclick: move |_| on_create.call(code.clone()), "Create food"
                }
                if !missing {
                    button { class: "primary", disabled: checking,
                        onclick: move |_| {
                            if matches!(*status.peek(), Online::Checking | Online::Missing) { return; }
                            status.set(Online::Checking);
                            let value = lookup_code.clone();
                            spawn(async move {
                                match barcode::lookup_online(&value).await {
                                    Ok(Some(food)) => on_found.call(food),
                                    Ok(None) => status.set(Online::Missing),
                                    Err(_) => status.set(Online::Failed),
                                }
                            });
                        },
                        "{action}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn ScanTab(on_found: EventHandler<Food>, on_create: EventHandler<String>) -> Element {
    let state = use_context::<AppState>();
    let foods = use_context::<Resource<Option<Database>>>();
    let mut unmatched = use_signal(|| None::<String>);
    let mut manual = use_signal(String::new);
    let mut field = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let camera = try_consume_context::<super::camera::CameraOpen>();
    let code = manual();
    let valid = barcode::valid_checksum(&code);

    rsx! {
        if let Some(camera) = camera {
            button {
                class: "cam-launch",
                onclick: move |_| {
                    unmatched.set(None);
                    camera.show(super::camera::Mode::Barcode);
                },
                span { class: "cam-launch-icon", Icon { name: "barcode" } }
                span { class: "cam-launch-text",
                    span { class: "cam-launch-title", "Scan a barcode" }
                    span { class: "muted small", "Point the camera at a packet's barcode" }
                }
            }
        }
        p { class: "muted small manual-barcode-label", "Or type it" }
        form { class: "amount-row manual-barcode",
            onsubmit: move |event| {
                event.prevent_default();
                let value = manual();
                if !barcode::valid_checksum(&value) { return; }
                if let Some(input) = field.peek().clone() {
                    spawn(async move { let _ = input.set_focus(false).await; });
                }
                if let Some(food) = local_product(foods, state.custom_foods, &value) {
                    unmatched.set(None);
                    on_found.call(food);
                } else {
                    unmatched.set(Some(value));
                }
            },
            input {
                r#type: "text",
                "inputmode": "numeric",
                "enterkeyhint": "search",
                placeholder: "Type a barcode",
                aria_label: "Barcode",
                onmounted: move |event| field.set(Some(event.data())),
                // Keep the native field uncontrolled so typing cannot drop keystrokes.
                oninput: move |e| {
                    unmatched.set(None);
                    manual.set(barcode::manual_code(&e.value()));
                },
            }
            button {
                r#type: "submit",
                class: "primary",
                disabled: !valid,
                Icon { name: "search" }
                "Look up"
            }
        }
        if !code.is_empty() && !valid {
            p { class: "muted small", "Use 8, 12, 13 or 14 digits with a valid check digit." }
        }
        if let Some(value) = unmatched() {
            UnknownBarcode { key: "{value}", code: value, on_found, on_create }
        }
    }
}
