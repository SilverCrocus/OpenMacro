//! A small modal with a fallback for web views without HTMLDialogElement.

use dioxus::prelude::*;

use crate::back::use_back_handler;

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
