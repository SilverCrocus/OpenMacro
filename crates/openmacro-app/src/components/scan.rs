//! The Scan tab: opens the camera to scan a barcode (see camera.rs), with
//! typing the barcode as a fallback.

use dioxus::prelude::*;
use openmacro_core::food::Food;

use super::Icon;
use crate::barcode;
use crate::food_search::{self, Database};
use crate::state::AppState;

#[derive(Debug, Clone, PartialEq)]
enum Status {
    Idle,
    LookingUp(String),
    NotFound(String),
    Problem(String),
}

/// Finds a product for `code` in the user's foods and the database, then on
/// Open Food Facts.
pub(crate) async fn lookup(
    foods: Resource<Option<Database>>,
    custom: Signal<Vec<Food>>,
    code: String,
) -> Result<Option<Food>, String> {
    let local = {
        let guard = foods.read();
        food_search::by_barcode(
            guard.as_ref().and_then(Option::as_ref),
            &custom.read(),
            &code,
        )
    };
    if let Some(found) = local {
        return Ok(Some(found.food));
    }
    for variant in barcode::lookup_variants(&code) {
        if let Some(food) = barcode::fetch_off(&variant).await? {
            return Ok(Some(food));
        }
    }
    Ok(None)
}

#[component]
pub fn ScanTab(on_found: EventHandler<Food>, on_create: EventHandler<String>) -> Element {
    let state = use_context::<AppState>();
    let foods = use_context::<Resource<Option<Database>>>();
    let mut status = use_signal(|| Status::Idle);
    let mut manual = use_signal(String::new);
    let camera = try_consume_context::<super::camera::CameraOpen>();

    let mut handle_code = move |code: String| {
        status.set(Status::LookingUp(code.clone()));
        spawn(async move {
            match lookup(foods, state.custom_foods, code.clone()).await {
                Ok(Some(food)) => on_found.call(food),
                Ok(None) => status.set(Status::NotFound(code)),
                Err(message) => status.set(Status::Problem(message)),
            }
        });
    };

    let code = manual();
    let valid = barcode::valid_checksum(code.trim());
    let message = match status() {
        Status::Idle => None,
        Status::LookingUp(code) => Some(format!("Looking up {code}…")),
        Status::NotFound(code) => Some(format!(
            "No product found for {code}. Create it as your own food below, or use Quick Add."
        )),
        Status::Problem(message) => Some(message),
    };

    rsx! {
        if let Some(camera) = camera {
            button {
                class: "cam-launch",
                onclick: move |_| camera.show(super::camera::Mode::Barcode),
                span { class: "cam-launch-icon", Icon { name: "barcode" } }
                span { class: "cam-launch-text",
                    span { class: "cam-launch-title", "Scan a barcode" }
                    span { class: "muted small", "Point the camera at a packet's barcode" }
                }
            }
        }
        if let Some(message) = message {
            p { class: "muted pad scan-message", aria_live: "polite", "{message}" }
        }
        if let Status::NotFound(code) = status() {
            button { class: "primary wide", onclick: move |_| on_create.call(code.clone()), "Create a food with this barcode" }
        }
        p { class: "muted small manual-barcode-label", "Or type it" }
        div { class: "amount-row manual-barcode",
            input {
                r#type: "text",
                "inputmode": "numeric",
                placeholder: "Type a barcode",
                aria_label: "Barcode",
                // Uncontrolled: writing the value back while typing can drop keystrokes.
                oninput: move |e| manual.set(e.value().chars().filter(char::is_ascii_digit).collect()),
            }
            button {
                class: "primary",
                disabled: !valid,
                onclick: move |_| handle_code(manual().trim().to_string()),
                Icon { name: "search" }
                "Look up"
            }
        }
        if !code.is_empty() && !valid {
            p { class: "muted small", "Barcodes have 8, 12 or 13 digits with a valid check digit." }
        }
    }
}
