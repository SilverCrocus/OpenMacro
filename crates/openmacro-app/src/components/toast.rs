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

struct Toast {
    message: String,
    undo: Option<Undo>,
}

#[derive(Default)]
struct ToastState {
    // A dismissed toast's timer can still fire while the next one is showing.
    id: u64,
    current: Option<Toast>,
}

impl ToastState {
    fn show(&mut self, message: String, undo: Option<Undo>) -> u64 {
        self.id = self.id.wrapping_add(1);
        self.current = Some(Toast { message, undo });
        self.id
    }

    fn dismiss(&mut self, id: u64) -> Option<Undo> {
        if self.id != id {
            return None;
        }
        self.current.take()?.undo
    }
}

static TOAST: GlobalSignal<ToastState> = Signal::global(ToastState::default);

/// Shows `message`, replacing any message already showing.
pub fn show(message: String, undo: Option<Undo>) {
    let id = TOAST.write().show(message, undo);
    spawn_forever(async move {
        let wait = format!("await new Promise((r) => setTimeout(r, {SHOWN_FOR_MS})); return true;");
        let _ = document::eval(&wait).await;
        TOAST.write().dismiss(id);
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
    let showing = TOAST.read();
    let id = showing.id;
    let Some(toast) = &showing.current else {
        return rsx! {};
    };
    rsx! {
        div { key: "{id}", class: "toast", role: "status", aria_live: "polite",
            span { "{toast.message}" }
            if toast.undo.is_some() {
                button {
                    onclick: move |_| {
                        let action = TOAST.write().dismiss(id);
                        if let Some(action) = action {
                            undo(state, action);
                        }
                    },
                    "Undo"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_then_log_again_ignores_the_previous_timer_and_duplicate_taps() {
        let mut toast = ToastState::default();
        let remove = |id| Undo::Entries {
            remove: vec![id],
            restore: vec![],
        };
        let first = toast.show("First".into(), Some(remove(1)));
        assert_eq!(toast.dismiss(first), Some(remove(1)));
        let second = toast.show("Second".into(), Some(remove(2)));
        assert_eq!(toast.dismiss(first), None);
        assert_eq!(toast.dismiss(second), Some(remove(2)));
        assert_eq!(toast.dismiss(second), None);
    }
}
