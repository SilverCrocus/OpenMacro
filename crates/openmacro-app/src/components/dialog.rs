//! A small modal with a fallback for web views without HTMLDialogElement.

use dioxus::prelude::*;

use crate::back::use_back_handler;

/// Sheets can open another sheet (for example, the date picker on a plate).
/// Keep one key handler for the stack and restore the original button once
/// the last sheet has closed. Native dialogs manage their own focus.
pub(super) fn use_sheet_focus(covered: bool) {
    const LEAVE: &str = "window.__openmacroLeaveSheet?.()";
    use_effect(use_reactive((&covered,), |(open,)| {
        if open {
            let mut keys = document::eval(SHEET_FOCUS);
            spawn(async move {
                while let Ok(true) = keys.recv::<bool>().await {
                    crate::back::close_layer();
                }
            });
        } else {
            document::eval(LEAVE);
        }
    }));
    use_drop(|| {
        document::eval(LEAVE);
    });
}

const SHEET_FOCUS: &str = r#"
const app = document.querySelector('.sheet-open');
if (!app) return;
const opener = document.activeElement;
const stack = [];
const top = () => stack[stack.length - 1]?.sheet;
const sync = () => {
    const layers = app.querySelectorAll('[role="dialog"]:not(dialog)');
    const sheet = layers[layers.length - 1];
    if (!sheet || sheet === top()) return;
    let previous;
    while (stack.length && !top().isConnected) previous = stack.pop().caller;
    if (sheet !== top()) {
        stack.push({ sheet, caller: document.activeElement });
    } else if (sheet.contains(previous)) {
        previous.focus({ preventScroll: true });
    }
    if (!sheet.contains(document.activeElement)) {
        sheet.querySelector('button:enabled')?.focus({ preventScroll: true });
    }
};
const wrap = event => {
    if (event.key !== 'Tab' && event.key !== 'Escape') return;
    if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return;
    const sheet = top();
    if (!sheet || event.target.closest('dialog')) return;
    if (event.key === 'Escape') {
        // In a search field the first Escape clears the text.
        if (event.target.type === 'search' && event.target.value) return;
        event.preventDefault();
        if (!event.repeat) dioxus.send(true);
        return;
    }
    const controls = Array.from(sheet.querySelectorAll('button, a[href], input, textarea, select, [tabindex]'))
        .filter(el => el.tabIndex >= 0 && !el.disabled && !el.closest('[inert]') && el.getClientRects().length);
    const first = controls[0], last = controls[controls.length - 1];
    if (!controls.includes(event.target) || event.target === (event.shiftKey ? first : last)) {
        event.preventDefault();
        (event.shiftKey ? last : first)?.focus();
    }
};
// Only watch for inserted and removed sheets while a sheet is open.
const observer = new MutationObserver(sync);
observer.observe(app, { childList: true, subtree: true });
document.addEventListener('keydown', wrap, true);
sync();
await new Promise(done => {
    window.__openmacroLeaveSheet = () => {
        observer.disconnect();
        document.removeEventListener('keydown', wrap, true);
        delete window.__openmacroLeaveSheet;
        if (opener?.isConnected) opener.focus({ preventScroll: true });
        dioxus.send(false);
        done();
    };
});
"#;

#[component]
pub(super) fn Dialog(
    class: &'static str,
    title_id: &'static str,
    description_id: Option<&'static str>,
    on_cancel: EventHandler<()>,
    children: Element,
) -> Element {
    use_back_handler(move |_| on_cancel.call(()));
    use_drop(|| {
        document::eval("document.documentElement.classList.remove('dialog-fallback')");
    });
    rsx! {
        div { class: "dialog-host",
            dialog {
                class: "app-dialog {class}",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: title_id,
                aria_describedby: description_id,
                onmounted: move |_| { document::eval(OPEN); },
                oncancel: move |_| on_cancel.call(()),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        event.prevent_default();
                        on_cancel.call(());
                    }
                },
                {children}
            }
        }
    }
}

/// Close before unmounting so focus returns to the button that opened it.
pub(super) fn close() {
    document::eval(
        "const dialog = document.querySelector('.app-dialog[open]');
         if (dialog?.previousFocus) {
             dialog.removeAttribute('open');
             dialog.previousFocus.focus({ preventScroll: true });
         } else {
             dialog?.close?.();
         }",
    );
}

const OPEN: &str = r#"
const dialog = document.querySelector('.app-dialog');
if (!dialog) return;
if (typeof dialog.showModal === 'function') {
    dialog.showModal();
    return;
}
dialog.previousFocus = document.activeElement;
document.documentElement.classList.add('dialog-fallback');
dialog.parentElement.classList.add('dialog-backdrop');
dialog.setAttribute('open', '');
dialog.querySelector('button').focus({ preventScroll: true });
dialog.addEventListener('keydown', event => {
    if (event.key !== 'Tab') return;
    const controls = dialog.querySelectorAll('button:enabled, input:enabled, select:enabled');
    const first = controls[0], last = controls[controls.length - 1];
    if (event.target === (event.shiftKey ? first : last)) {
        event.preventDefault();
        (event.shiftKey ? last : first).focus();
    }
});
"#;
