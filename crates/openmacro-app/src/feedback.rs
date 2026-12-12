//! Native touch feedback for an explicit action. A redraw, restore, sync or
//! incoming estimate must never trigger a buzz. Visible feedback works on
//! every platform even when the device does not have a haptic engine.

use dioxus::prelude::ReadableExt;

#[derive(Clone, Copy)]
pub enum Feedback {
    Selection,
    Success,
}

impl Feedback {
    pub fn play(self) {
        if crate::prefs::PREFS.peek().haptics {
            play(self);
        }
    }
}

#[cfg(target_os = "android")]
fn play(kind: Feedback) {
    let confirm = matches!(kind, Feedback::Success);
    crate::android::with_activity(|env, activity| {
        env.call_method(
            activity,
            "openMacroFeedback",
            "(Z)V",
            &[jni::objects::JValue::Bool(u8::from(confirm))],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "ios")]
fn play(kind: Feedback) {
    use objc2::MainThreadMarker;
    use objc2_ui_kit::{
        UINotificationFeedbackGenerator, UINotificationFeedbackType, UISelectionFeedbackGenerator,
    };
    dispatch2::DispatchQueue::main().exec_async(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            match kind {
                Feedback::Selection => UISelectionFeedbackGenerator::new(mtm).selectionChanged(),
                Feedback::Success => UINotificationFeedbackGenerator::new(mtm)
                    .notificationOccurred(UINotificationFeedbackType::Success),
            }
        }
    });
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn play(_kind: Feedback) {}
