//! A short message at the bottom of the screen about something the app did
//! by itself, such as a second opinion updating a logged meal, with a way
//! to undo it.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_core::log::LogEntry;

use crate::state::AppState;

/// How long a message stays, in milliseconds.
const SHOWN_FOR_MS: u32 = 8000;

/// What Undo puts back.
#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    /// Takes the entries with these ids out of the log and logs these again.
    Entries {
        remove: Vec<i64>,
        restore: Vec<LogEntry>,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct Toast {
    id: u64,
    message: String,
    undo: Option<Undo>,
}

static TOAST: GlobalSignal<Option<Toast>> = Signal::global(|| None);

/// Shows `message`, replacing any message already showing.
pub fn show(message: String, undo: Option<Undo>) {
    let id = TOAST.peek().as_ref().map_or(1, |t| t.id + 1);
    *TOAST.write() = Some(Toast { id, message, undo });
    spawn_forever(async move {
        let wait = format!("await new Promise((r) => setTimeout(r, {SHOWN_FOR_MS})); return true;");
        let _ = document::eval(&wait).await;
        let mut toast = TOAST.write();
        if toast.as_ref().is_some_and(|t| t.id == id) {
            *toast = None;
        }
    });
}

fn undo(state: AppState, undo: Undo) {
    match undo {
        Undo::Entries { remove, restore } => {
            let restore = restore
                .into_iter()
                .map(|e| LogEntry { id: 0, ..e })
                .collect();
            state.replace_entries(&remove, restore);
            #[cfg(target_os = "android")]
            crate::health::sync(state);
        }
    }
}

#[component]
pub fn ToastView() -> Element {
    let state = use_context::<AppState>();
    let Some(toast) = TOAST.read().clone() else {
        return rsx! {};
    };
    rsx! {
        div { key: "{toast.id}", class: "toast", role: "status", aria_live: "polite",
            span { "{toast.message}" }
            if let Some(action) = toast.undo.clone() {
                button {
                    onclick: move |_| {
                        *TOAST.write() = None;
                        undo(state, action.clone());
                    },
                    "Undo"
                }
            }
        }
    }
}
