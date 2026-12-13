//! A short message at the bottom of the screen about something the app did
//! by itself, such as a second opinion updating a logged meal, with a way
//! to undo it.

use chrono::NaiveDate;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_core::log::LogEntry;

use crate::state::AppState;

/// How long a message stays, in milliseconds.
const UNDO_MS: u32 = 8000;
const NOTICE_MS: u32 = 2300;

/// What Undo puts back.
#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    /// Replace only the exact entries that were added. A later edit, sync
    /// or restore must not be erased by a stale Undo action.
    Entries {
        remove: Vec<LogEntry>,
        restore: Vec<LogEntry>,
    },
    /// Put the same rows back at their original date and hour.
    Move {
        moved: Vec<LogEntry>,
        date: NaiveDate,
        hour: u32,
    },
    Edit {
        before: Box<LogEntry>,
        after: Box<LogEntry>,
    },
    /// Original positions preserve the order of ingredients and recent foods.
    Deleted(Vec<(usize, LogEntry)>),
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

impl Undo {
    fn applies(&self, log: &[LogEntry]) -> bool {
        match self {
            Self::Entries { remove, .. } | Self::Move { moved: remove, .. } => {
                crate::second_opinion::untouched(log, remove)
            }
            Self::Edit { after, .. } => log.contains(after),
            Self::Deleted(rows) => {
                !rows.is_empty()
                    && rows
                        .iter()
                        .all(|(_, row)| !log.iter().any(|e| e.id == row.id))
            }
        }
    }
}

static TOAST: GlobalSignal<ToastState> = Signal::global(ToastState::default);

/// Pending Undo actions are tied to the data set that created them.
pub fn clear() {
    TOAST.write().current = None;
}

/// Shows `message`, replacing any message already showing.
pub fn show(message: String, undo: Option<Undo>) {
    let duration = if undo.is_some() { UNDO_MS } else { NOTICE_MS };
    let id = TOAST.write().show(message, undo);
    spawn_forever(async move {
        let wait = format!("await new Promise((r) => setTimeout(r, {duration})); return true;");
        let _ = document::eval(&wait).await;
        TOAST.write().dismiss(id);
    });
}

fn undo(state: AppState, undo: Undo) {
    if !undo.applies(&state.log.peek()) {
        show("The log changed. Your latest edits are safe.".into(), None);
        return;
    }
    match undo {
        Undo::Entries { remove, restore } => {
            let restore = restore
                .into_iter()
                .map(|e| LogEntry { id: 0, ..e })
                .collect();
            let ids: Vec<_> = remove.iter().map(|e| e.id).collect();
            state.replace_entries(&ids, restore);
            super::celebrate::clear();
        }
        Undo::Move { moved, date, hour } => {
            state.move_entries(&moved, date, hour);
        }
        Undo::Edit { before, after } => {
            if !state.save_edit(&after, &before) {
                show("Couldn't undo the edit.".into(), None);
                return;
            }
        }
        Undo::Deleted(rows) => {
            if !state.restore_deleted(rows) {
                show("Couldn't restore the deleted food.".into(), None);
                return;
            }
        }
    }
    crate::feedback::Feedback::Selection.play();
    show("Undone".into(), None);
    #[cfg(target_os = "android")]
    crate::health::sync(state);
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
            if toast.undo.is_some() {
                div { class:"toast-check",aria_hidden:"true", super::Icon {name:"check"} }
            }
            span { class: "toast-message", "{toast.message}" }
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
                button { class: "toast-dismiss", aria_label:"Dismiss confirmation",
                    onclick:move |_| { TOAST.write().dismiss(id); },
                    super::Icon {name:"close"}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_preserves_a_later_edit_and_cannot_remove_a_partial_group() {
        let mut data = crate::seed::demo(crate::state::today());
        let undo = Undo::Entries {
            remove: data.log[0..2].to_vec(),
            restore: vec![],
        };
        assert!(undo.applies(&data.log));
        data.log[0].amount = "Edited".to_string();
        assert!(!undo.applies(&data.log));
        data.log.remove(0);
        assert!(!undo.applies(&data.log));
    }

    #[test]
    fn undo_requires_the_exact_edit_or_the_entire_deletion() {
        let data = crate::seed::demo(crate::state::today());
        let before = data.log[0].clone();
        let mut after = before.clone();
        after.hour += 1;
        let edit = Undo::Edit {
            before: Box::new(before.clone()),
            after: Box::new(after.clone()),
        };
        assert!(edit.applies(std::slice::from_ref(&after)));
        assert!(!edit.applies(&data.log));
        assert!(!edit.applies(&[]));
        let delete = Undo::Deleted(vec![(0, before), (1, data.log[1].clone())]);
        assert!(delete.applies(&data.log[2..]));
        assert!(!delete.applies(&data.log[1..]));
        assert!(!delete.applies(&[after]));
        assert!(!Undo::Deleted(vec![]).applies(&[]));
    }

    #[test]
    fn undo_then_log_again_ignores_the_previous_timer_and_duplicate_taps() {
        let mut toast = ToastState::default();
        let data = crate::seed::demo(crate::state::today());
        let remove = |id: usize| Undo::Entries {
            remove: vec![data.log[id].clone()],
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
