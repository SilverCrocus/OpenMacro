//! Logging with AI: the logging sheet's AI tab (a photo or a description),
//! and its settings card on the More screen.

use base64::Engine;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_ai::{Estimate, Item, Provider};
use openmacro_core::nutrients::Nutrient;
use serde_json::Value;

use super::Icon;
use crate::Route;
use crate::ai::{self, KEY, SETTINGS};
use crate::state::{AppState, PlateItem};

/// Runs in the web view: shows the camera in `#ai-video` and, when the
/// shutter is pressed, sends one photo as a JPEG data URL, at most 1024
/// pixels on its longer side, then stops the camera.
const CAMERA_JS: &str = r#"
const video = document.getElementById("ai-video");
let stream;
try {
    stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: "environment", width: { ideal: 1920 }, height: { ideal: 1080 } },
        audio: false,
    });
} catch (e) {
    dioxus.send({ error: (e && e.name) || String(e) });
    return;
}
const stop = () => stream.getTracks().forEach((t) => t.stop());
const watchdog = setInterval(() => {
    if (!document.body.contains(video)) { clearInterval(watchdog); stop(); }
}, 500);
video.srcObject = stream;
try { await video.play(); } catch (e) {}
dioxus.send({ ready: true });
await new Promise((resolve) => {
    document.getElementById("ai-shutter").addEventListener("click", resolve, { once: true });
});
const scale = Math.min(1, 1024 / Math.max(video.videoWidth, video.videoHeight));
const canvas = document.createElement("canvas");
canvas.width = Math.round(video.videoWidth * scale);
canvas.height = Math.round(video.videoHeight * scale);
canvas.getContext("2d").drawImage(video, 0, 0, canvas.width, canvas.height);
clearInterval(watchdog);
stop();
dioxus.send({ photo: canvas.toDataURL("image/jpeg", 0.85) });
"#;

/// Asks for a photo from the gallery and returns it as a JPEG data URL, at
/// most 1024 pixels on its longer side, or null. The input lives outside
/// the Dioxus tree (see the backup picker in more.rs).
const PICK_PHOTO_JS: &str = r#"
const input = document.createElement("input");
input.type = "file";
input.accept = "image/*";
input.style.display = "none";
document.body.appendChild(input);
const file = await new Promise((resolve) => {
    input.addEventListener("change", () => resolve(input.files[0] || null), { once: true });
    input.addEventListener("cancel", () => resolve(null), { once: true });
    input.click();
});
input.remove();
if (!file) return null;
try {
    const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" });
    const scale = Math.min(1, 1024 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/jpeg", 0.85);
} catch (e) {
    return null;
}
"#;

/// Where the AI tab is up to.
#[derive(Debug, Clone, Default, PartialEq)]
enum Phase {
    #[default]
    Camera,
    /// A photo is taken or chosen. It isn't sent until the user says so,
    /// so they can first add what the camera can't see.
    Review,
    /// Waiting for the model.
    Asking,
    /// The model's foods are on the plate.
    Added,
    Failed(String),
}

/// A second opinion on the latest answer (see `second_opinion`).
#[derive(Debug, Clone, Default, PartialEq)]
enum Second {
    #[default]
    None,
    /// On its way.
    Asking,
    /// Arrived after the person changed the plate, so it's theirs to use.
    Ready(Estimate),
    /// Replaced what was on the plate, which Undo puts back.
    Applied(Before),
}

/// The AI's part of the plate before a second opinion replaced it.
#[derive(Debug, Clone, Default, PartialEq)]
struct Before {
    /// The foods, as the person last left them.
    plate: Vec<PlateItem>,
    /// The answer they came from, which a correction builds on.
    items: Vec<Item>,
    meal: Option<String>,
}

impl Before {
    fn energy(&self) -> f64 {
        self.plate
            .iter()
            .map(|i| i.nutrients.get_or_zero(Nutrient::Energy))
            .sum()
    }
}

/// One meal being logged with AI. Kept outside the tab, so it survives
/// switching tabs or re-measuring an item, and the answer can still be
/// corrected.
#[derive(Debug, Clone, Default, PartialEq)]
struct Round {
    phase: Phase,
    /// The photo as a JPEG data URL, if there is one.
    photo: Option<String>,
    /// The user's note or description.
    note: String,
    /// The model's latest answer.
    items: Vec<Item>,
    /// The ids of the foods that answer put on the plate.
    plate_ids: Vec<String>,
    /// The correction being sent, to try again after a failure.
    correction: Option<String>,
    /// The [`Plate::number`](crate::state::Plate) of the plate this meal is
    /// for. Once that plate is logged or discarded, the meal is finished.
    plate: u32,
    /// A correction being written. Kept here so the sheet's footer can
    /// offer to send it.
    draft: String,
    /// The latest question's number (see [`ASKED`]).
    asked: u64,
    /// What the latest answer put on the plate, to tell whether the person
    /// has changed it since.
    answer_items: Vec<PlateItem>,
    second: Second,
}

static ROUND: GlobalSignal<Round> = Signal::global(Round::default);

/// Numbers each question asked, across meals, so that an answer to an
/// earlier one, or its second opinion, is recognised as out of date even
/// after the tab starts a new meal.
static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The JPEG bytes in a data URL.
pub fn jpeg_bytes(data_url: &str) -> Option<Vec<u8>> {
    let data = data_url.split_once(",")?.1;
    base64::engine::general_purpose::STANDARD.decode(data).ok()
}

fn camera_problem(name: &str) -> String {
    match name {
        "NotAllowedError" | "SecurityError" => {
            "Camera access was denied. Allow it for OpenMacro in your phone's settings, or choose a photo or describe the meal instead.".into()
        }
        "NotFoundError" | "OverconstrainedError" => {
            "No camera found. Choose a photo or describe the meal instead.".into()
        }
        _ => format!("The camera couldn't start ({name}). Choose a photo or describe the meal instead."),
    }
}

/// Asks the model about the round's photo and note, or, with a correction,
/// asks again with its earlier answer. Its foods replace the ones its
/// earlier answer put on the plate.
fn ask(state: AppState, correction: Option<String>) {
    // One request at a time: a quick second tap doesn't send it again.
    if ROUND.peek().phase == Phase::Asking {
        return;
    }
    let (photo, note, previous, asked, plate) = {
        let mut round = ROUND.write();
        round.phase = Phase::Asking;
        round.correction = correction.clone();
        round.asked = ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        round.second = Second::None;
        (
            round.photo.clone(),
            round.note.clone(),
            round.items.clone(),
            round.asked,
            round.plate,
        )
    };
    // A second opinion is for a new photo, not a correction: the person's
    // own words win.
    let second = ai::second_choice()
        .filter(|_| correction.is_none())
        .and_then(|choice| Some((choice, photo.clone()?)));
    let big_only = SETTINGS.peek().second_big_only;
    let note = match &correction {
        Some(correction) => openmacro_ai::correction_note(Some(&note), &previous, correction),
        None => note,
    };
    if let Some((choice, photo)) = second.clone().filter(|_| !big_only) {
        ROUND.write().second = Second::Asking;
        crate::second_opinion::ask(state, &choice, plate, asked, photo, note.clone());
    }
    // Not tied to the tab: switching tabs while waiting still fills the plate.
    spawn_forever(async move {
        let bytes = photo.as_deref().and_then(jpeg_bytes);
        let result = ai::estimate(bytes, note.clone()).await;
        let mut round = ROUND.write();
        // The plate was logged or discarded while waiting: the answer is
        // for a meal that's finished, so it isn't added to the next one.
        let number = state.plate.peek().number;
        if round.plate != number {
            *round = Round {
                plate: number,
                ..Round::default()
            };
            return;
        }
        // A second opinion that arrived first is already the answer.
        if round.asked != asked || round.phase != Phase::Asking {
            return;
        }
        match result {
            Ok(estimate) if estimate.items.is_empty() => {
                round.phase =
                    Phase::Failed("No food found. Try another photo, or describe the meal.".into());
            }
            Ok(estimate) => {
                let big = energy(&estimate) > ai::BIG_MEAL_KCAL;
                put_on_plate(state, &mut round, estimate);
                if let Some((choice, photo)) = second.filter(|_| big_only && big) {
                    round.second = Second::Asking;
                    drop(round);
                    crate::second_opinion::ask(state, &choice, plate, asked, photo, note);
                }
            }
            Err(message) => round.phase = Phase::Failed(message),
        }
    });
}

/// An answer's energy.
fn energy(estimate: &Estimate) -> f64 {
    estimate.items.iter().map(|i| i.kcal.max(0.0)).sum()
}

/// Puts an answer's foods on the plate in place of the ones the previous
/// answer put there.
fn put_on_plate(state: AppState, round: &mut Round, estimate: Estimate) {
    let added = ai::plate_items(&estimate.items);
    let mut plate = state.plate;
    let mut plate = plate.write();
    plate.items.retain(|i| {
        !i.food_id
            .as_ref()
            .is_some_and(|id| round.plate_ids.contains(id))
    });
    round.plate_ids = added.iter().filter_map(|i| i.food_id.clone()).collect();
    round.answer_items = added.clone();
    plate.items.extend(added);
    plate.meal = Some(ai::meal_name(&estimate));
    round.items = estimate.items;
    round.correction = None;
    round.phase = Phase::Added;
}

/// The AI's part of the plate as it is now, to put back with Undo.
fn before(round: &Round, state: AppState) -> Before {
    let plate = state.plate.peek();
    Before {
        plate: plate
            .items
            .iter()
            .filter(|i| {
                i.food_id
                    .as_ref()
                    .is_some_and(|id| round.plate_ids.contains(id))
            })
            .cloned()
            .collect(),
        items: round.items.clone(),
        meal: plate.meal.clone(),
    }
}

/// Puts the AI's part of the plate back as it was before a second opinion.
fn restore(state: AppState, before: Before) {
    let mut round = ROUND.write();
    let mut plate = state.plate;
    let mut plate = plate.write();
    plate.items.retain(|i| {
        !i.food_id
            .as_ref()
            .is_some_and(|id| round.plate_ids.contains(id))
    });
    round.plate_ids = before
        .plate
        .iter()
        .filter_map(|i| i.food_id.clone())
        .collect();
    round.answer_items = before.plate.clone();
    plate.items.extend(before.plate);
    plate.meal = before.meal;
    round.items = before.items;
    round.second = Second::None;
}

/// Whether the answer's foods are on the plate as it put them there: the
/// person hasn't changed, removed or re-weighed any.
pub fn untouched_on_plate(
    plate: &[PlateItem],
    round_ids: &[String],
    answered: &[PlateItem],
) -> bool {
    let on_plate: Vec<&PlateItem> = plate
        .iter()
        .filter(|i| i.food_id.as_ref().is_some_and(|id| round_ids.contains(id)))
        .collect();
    on_plate.len() == answered.len() && on_plate.iter().zip(answered).all(|(a, b)| *a == b)
}

/// A second opinion arrived for question `asked` on plate `plate`. It
/// becomes the answer if the first hasn't come (or failed), replaces it if
/// the person left it as it was, and otherwise waits for them to use it.
pub fn second_answer(state: AppState, plate: u32, asked: u64, estimate: Estimate) {
    let mut round = ROUND.write();
    if round.plate != plate || round.asked != asked || state.plate.peek().number != plate {
        return;
    }
    match round.phase {
        Phase::Asking | Phase::Failed(_) => {
            put_on_plate(state, &mut round, estimate);
            round.second = Second::None;
        }
        Phase::Added => {
            let untouched = untouched_on_plate(
                &state.plate.peek().items,
                &round.plate_ids,
                &round.answer_items,
            );
            if untouched {
                let before = before(&round, state);
                put_on_plate(state, &mut round, estimate);
                round.second = Second::Applied(before);
            } else {
                round.second = Second::Ready(estimate);
            }
        }
        // The person has moved on to another photo.
        Phase::Camera | Phase::Review => {}
    }
}

/// The second opinion for question `asked` on plate `plate` didn't come:
/// the first answer stands.
pub fn second_failed(plate: u32, asked: u64) {
    let mut round = ROUND.write();
    if round.plate == plate && round.asked == asked && round.second == Second::Asking {
        round.second = Second::None;
    }
}

/// What the latest answer put on plate `number`, while its second opinion
/// is on its way.
pub fn answer_items(number: u32) -> Option<Vec<PlateItem>> {
    let round = ROUND.peek();
    (round.plate == number && round.second == Second::Asking).then(|| round.answer_items.clone())
}

/// Puts the second opinion on the plate when the person chooses to use it.
fn use_second(state: AppState, estimate: Estimate) {
    let mut round = ROUND.write();
    let before = before(&round, state);
    put_on_plate(state, &mut round, estimate);
    round.second = Second::Applied(before);
}

/// A model's short name, from its entry in the service's list.
fn model_label(provider: Provider, model: &str) -> String {
    provider
        .models()
        .iter()
        .find(|(id, _)| *id == model)
        .map(|(_, label)| {
            label
                .split(':')
                .next()
                .unwrap_or(label)
                .trim_end_matches(" (recommended)")
                .to_string()
        })
        .unwrap_or_else(|| model.to_string())
}

/// Starts a new meal: the camera, with nothing written yet.
fn start_over() {
    let mut round = ROUND.write();
    *round = Round {
        plate: round.plate,
        ..Round::default()
    };
}

/// Sends the correction being written.
fn send_correction(state: AppState) {
    let draft = std::mem::take(&mut ROUND.write().draft);
    let draft = draft.trim();
    if !draft.is_empty() {
        ask(state, Some(draft.to_string()));
    }
}

/// Whether the AI tab has something for the user to send (a photo to
/// analyse, or a correction) or is sending it. Its button then takes the
/// footer's main place from Log, so that what's just been written isn't
/// logged by mistake instead of sent. While sending, the button stays
/// (disabled), so a second tap doesn't land on Log.
pub fn pending() -> bool {
    if !ai::ready() {
        return false;
    }
    let round = ROUND.read();
    match round.phase {
        Phase::Review | Phase::Asking => true,
        Phase::Added => !round.draft.trim().is_empty(),
        _ => false,
    }
}

/// Whether the plate holds the AI's latest answer, so its foods can arrive
/// one after another rather than all at once. It peeks: the answer changes
/// the plate too, which redraws it, and typing a correction shouldn't.
pub fn answered() -> bool {
    ROUND.peek().phase == Phase::Added
}

/// The footer's button for what [`pending`] found.
#[component]
pub fn PendingAction() -> Element {
    let state = use_context::<AppState>();
    let (phase, correcting) = {
        let round = ROUND.read();
        (round.phase.clone(), round.correction.is_some())
    };
    match phase {
        Phase::Review => rsx! {
            button { class: "primary", onclick: move |_| ask(state, None), "Analyse photo" }
        },
        Phase::Added => rsx! {
            button { class: "primary", onclick: move |_| send_correction(state), "Update" }
        },
        Phase::Asking => rsx! {
            button { class: "primary", disabled: true,
                if correcting { "Updating…" } else { "Analysing…" }
            }
        },
        _ => rsx! {},
    }
}

/// Holds a new photo for the user to add details to before it's sent.
fn review(photo: String) {
    let mut round = ROUND.write();
    round.photo = Some(photo);
    round.phase = Phase::Review;
}

#[component]
pub fn AiTab() -> Element {
    let state = use_context::<AppState>();

    // A meal is finished once its plate has been logged or discarded, or
    // its foods taken off the plate. A photo or note left unsent goes too.
    use_hook(move || {
        let (number, on_plate) = {
            let plate = state.plate.read();
            let round = ROUND.peek();
            let on_plate = plate.items.iter().any(|i| {
                i.food_id
                    .as_ref()
                    .is_some_and(|id| round.plate_ids.contains(id))
            });
            (plate.number, on_plate)
        };
        let (phase, plate) = {
            let round = ROUND.peek();
            (round.phase.clone(), round.plate)
        };
        if phase == Phase::Asking {
            return;
        }
        if plate != number {
            *ROUND.write() = Round {
                plate: number,
                ..Round::default()
            };
        } else if phase == Phase::Added && !on_plate {
            start_over();
        }
    });

    if !ai::ready() {
        return rsx! {
            div { class: "pad ai-setup",
                p { "Log a meal from a photo, or by describing it in a few words." }
                p { class: "muted small",
                    "It uses an AI service with your own API key, such as Google Gemini (which has a free tier) or OpenRouter. Set one up first."
                }
                button {
                    class: "primary",
                    onclick: move |_| {
                        state.hide_plate();
                        navigator().push(Route::More {});
                    },
                    "Set up AI logging"
                }
            }
        };
    }

    let round = ROUND.read().clone();
    let described = !round.note.trim().is_empty();
    let (service, provider, second_model) = {
        let settings = SETTINGS.read();
        (
            settings.provider.label(),
            settings.provider,
            settings.second_model.clone(),
        )
    };
    let second_name = model_label(provider, second_model.trim());
    let count = round.plate_ids.len();
    let now_kcal: f64 = round
        .answer_items
        .iter()
        .map(|i| i.nutrients.get_or_zero(Nutrient::Energy))
        .sum();
    rsx! {
        match round.phase.clone() {
            Phase::Camera => rsx! {
                Camera { on_photo: review }
            },
            Phase::Review => rsx! {
                if let Some(photo) = &round.photo {
                    div { class: "ai-view",
                        img { src: "{photo}", alt: "Your photo" }
                    }
                }
                label { class: "field ai-note",
                    span { "Add details to help the AI (optional)" }
                    textarea {
                        rows: "2",
                        placeholder: "e.g. it's a peanut curry; about 200 g of rice; fried in butter",
                        value: "{round.note}",
                        oninput: move |e| ROUND.write().note = e.value(),
                    }
                }
                div { class: "button-row",
                    // "Analyse photo" is in the sheet's footer (see PendingAction).
                    button {
                        onclick: move |_| {
                            let mut round = ROUND.write();
                            round.photo = None;
                            round.phase = Phase::Camera;
                        },
                        "Retake"
                    }
                }
                p { class: "muted small",
                    "Sent to {service} to estimate the foods and amounts."
                }
            },
            Phase::Asking => {
                let (steps, announce) = if round.correction.is_some() {
                    (
                        ["Reading your correction", "Looking again", "Updating the amounts"],
                        format!("Updating your plate with {service}"),
                    )
                } else if round.photo.is_some() {
                    (
                        ["Looking at your photo", "Picking out each food", "Estimating the amounts"],
                        format!("Analysing your photo with {service}"),
                    )
                } else {
                    (
                        ["Reading your description", "Picking out each food", "Estimating the amounts"],
                        format!("Analysing your description with {service}"),
                    )
                };
                rsx! {
                    if let Some(photo) = &round.photo {
                        // A line of light sweeps the photo while the AI looks.
                        div { class: "ai-view scanning",
                            img { src: "{photo}", alt: "Your photo" }
                            div { class: "ai-scan", aria_hidden: "true" }
                        }
                    }
                    Analysing {
                        steps,
                        announce,
                        note: format!("Sent to {service}. This can take a few seconds."),
                    }
                }
            }
            Phase::Added => rsx! {
                div { class: "ai-found", aria_live: "polite",
                    span { class: "ai-found-badge", Icon { name: "check" } }
                    div {
                        p { class: "ai-found-title",
                            if count == 1 { "Added 1 item to your plate." } else { "Added {count} items to your plate." }
                        }
                        p { class: "muted small", "These are estimates: tap an item to change its amount." }
                    }
                }
                match round.second.clone() {
                    Second::Asking => rsx! {
                        p { class: "muted small pad ai-second", aria_live: "polite",
                            "Getting a second opinion from {second_name}. Your plate updates when it answers, even after you log it, unless you've changed it."
                        }
                    },
                    Second::Applied(before) => {
                        let from = crate::prefs::energy_text(before.energy());
                        let to = crate::prefs::energy_text(now_kcal);
                        rsx! {
                            div { class: "pad ai-second", aria_live: "polite",
                                p { class: "small", "Updated by a second opinion from {second_name}: {from} → {to}." }
                                button { onclick: move |_| restore(state, before.clone()), "Undo" }
                            }
                        }
                    }
                    Second::Ready(estimate) => {
                        let kcal = crate::prefs::energy_text(energy(&estimate));
                        rsx! {
                            div { class: "pad ai-second", aria_live: "polite",
                                p { class: "small",
                                    "{second_name} suggests {kcal} for this meal. It wasn't swapped in because you changed the plate."
                                }
                                button {
                                    onclick: move |_| use_second(state, estimate.clone()),
                                    "Use it"
                                }
                            }
                        }
                    }
                    Second::None => rsx! {},
                }
                label { class: "field ai-note",
                    span { "Something wrong? Tell the AI and it will look again" }
                    textarea {
                        rows: "2",
                        placeholder: "e.g. it was a peanut curry, not chickpea; no rice",
                        value: "{round.draft}",
                        oninput: move |e| ROUND.write().draft = e.value(),
                    }
                }
                div { class: "button-row",
                    // Once something's written, "Update" is in the sheet's
                    // footer (see PendingAction).
                    button { onclick: move |_| start_over(), "Another meal" }
                }
            },
            Phase::Failed(message) => rsx! {
                p { class: "error pad", role: "alert", "{message}" }
                div { class: "button-row pad",
                    button { class: "primary", onclick: move |_| ask(state, ROUND.peek().correction.clone()), "Try again" }
                    button {
                        onclick: move |_| {
                            // Back to where it was sent from, with what was
                            // written kept: the answer a correction was
                            // correcting, the photo's review, or the camera.
                            let mut round = ROUND.write();
                            let correction = round.correction.take();
                            round.phase = if let Some(correction) = correction.filter(|_| !round.items.is_empty()) {
                                // The correction goes back in its box, to change or send again.
                                round.draft = correction;
                                Phase::Added
                            } else if round.photo.is_some() {
                                Phase::Review
                            } else {
                                Phase::Camera
                            };
                        },
                        "Back"
                    }
                }
            },
        }
        if round.phase == Phase::Camera {
            label { class: "field ai-note",
                span { "Add details (optional), or describe the meal instead of a photo" }
                textarea {
                    rows: "2",
                    placeholder: "e.g. 2 eggs on toast with butter, or \"about 200 g of rice\"",
                    value: "{round.note}",
                    oninput: move |e| ROUND.write().note = e.value(),
                }
            }
            div { class: "button-row",
                button {
                    onclick: move |_| {
                        spawn(async move {
                            if let Ok(Value::String(photo)) = document::eval(PICK_PHOTO_JS).await {
                                review(photo);
                            }
                        });
                    },
                    "Choose a photo"
                }
                button {
                    disabled: !described,
                    onclick: move |_| {
                        ROUND.write().photo = None;
                        ask(state, None);
                    },
                    "Use the description only"
                }
            }
            p { class: "muted small",
                "Sent to {service} to estimate the foods and amounts."
            }
        }
    }
}

/// What shows while the AI works: what it's doing, one line after another,
/// over placeholder rows where its answer will go. The lines describe what
/// the model does in its one reply, not progress it reports, so the last
/// stays until the answer comes. Screen readers hear `announce` once.
#[component]
pub fn Analysing(steps: [&'static str; 3], announce: String, note: String) -> Element {
    rsx! {
        div { class: "ai-analysing", role: "status", aria_live: "polite",
            span { class: "visually-hidden", "{announce}" }
            div { class: "ai-status", aria_hidden: "true",
                span { class: "ai-status-icon", Icon { name: "sparkles" } }
                div { class: "ai-steps",
                    for step in steps {
                        span { key: "{step}", "{step}" }
                    }
                }
            }
            p { class: "muted small ai-status-note", "{note}" }
            div { class: "ai-skeleton", aria_hidden: "true",
                for i in 0..3 {
                    div { key: "{i}", class: "ai-skeleton-row",
                        div { class: "sk sk-name" }
                        div { class: "sk sk-sub" }
                        div { class: "sk sk-kcal" }
                    }
                }
            }
        }
    }
}

/// The live camera with a shutter button.
#[component]
fn Camera(on_photo: EventHandler<String>) -> Element {
    let mut problem = use_signal(|| None::<String>);
    let mut ready = use_signal(|| false);
    use_future(move || async move {
        let mut eval = document::eval(CAMERA_JS);
        while let Ok(msg) = eval.recv::<Value>().await {
            if let Some(name) = msg["error"].as_str() {
                problem.set(Some(camera_problem(name)));
                break;
            }
            if msg["ready"].as_bool() == Some(true) {
                ready.set(true);
            }
            if let Some(photo) = msg["photo"].as_str() {
                on_photo.call(photo.to_string());
                break;
            }
        }
    });
    rsx! {
        if let Some(problem) = problem() {
            p { class: "muted pad", "{problem}" }
        } else {
            div { class: "ai-view",
                video { id: "ai-video", "autoplay": "true", "playsinline": "true", "muted": "true" }
                // The camera script listens for this button's click itself.
                button {
                    id: "ai-shutter",
                    class: "ai-shutter",
                    disabled: !ready(),
                    aria_label: "Take photo",
                }
            }
        }
    }
}

/// The model list's entry for naming another model.
const OTHER_MODEL: &str = "other";

/// The More screen's AI logging settings.
#[component]
pub fn AiSettingsCard() -> Element {
    let state = use_context::<AppState>();
    let settings = SETTINGS.read().clone();
    let key = KEY.read().clone();
    let mut new_key = use_signal(String::new);
    // Naming a model that isn't in the list.
    let listed = settings
        .provider
        .models()
        .iter()
        .any(|(id, _)| *id == settings.model);
    let mut other_model = use_signal(|| !listed);
    // Naming a second-opinion model that isn't in the list.
    let second_listed = settings.second_model.is_empty()
        || settings
            .provider
            .models()
            .iter()
            .any(|(id, _)| *id == settings.second_model);
    let mut other_second = use_signal(|| !second_listed);
    let mut testing = use_signal(|| false);
    let mut test_result = use_signal(|| None::<Result<String, String>>);
    let custom = settings.provider == Provider::Custom;
    let recommended = settings.provider.default_model();
    let key_hint = key.as_ref().map(|k| {
        let tail: String = k
            .chars()
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("A key ending in {tail} is saved on this phone.")
    });

    rsx! {
        section { class: "card",
            h2 { "AI logging" }
            p { class: "muted small",
                "Log a meal from a photo or a description. OpenMacro sends it to the AI service you choose, using your own API key, only when you log this way. A photo typically costs well under a cent. The key stays on this phone and isn't included in backups."
            }
            label { class: "field",
                span { "Service" }
                select {
                    onchange: move |e| {
                        if let Some(provider) = Provider::from_code(&e.value()) {
                            let mut s = SETTINGS.write();
                            s.provider = provider;
                            s.model = provider.default_model().to_string();
                            // A second opinion is a model of the same service.
                            s.second_model = String::new();
                            other_model.set(false);
                            other_second.set(false);
                            test_result.set(None);
                        }
                    },
                    for p in Provider::ALL {
                        option { key: "{p.code()}", value: p.code(), selected: settings.provider == p, {p.label()} }
                    }
                }
            }
            if custom {
                label { class: "field",
                    span { "Address of its OpenAI-compatible API" }
                    input {
                        r#type: "url",
                        placeholder: "https://api.groq.com/openai/v1",
                        value: "{settings.base_url}",
                        onchange: move |e| SETTINGS.write().base_url = e.value().trim().to_string(),
                    }
                }
            }
            if !custom {
                label { class: "field",
                    span { "Model" }
                    select {
                        onchange: move |e| {
                            if e.value() == OTHER_MODEL {
                                other_model.set(true);
                            } else {
                                other_model.set(false);
                                SETTINGS.write().model = e.value();
                                test_result.set(None);
                            }
                        },
                        for (id , label) in settings.provider.models().iter().copied() {
                            option { key: "{id}", value: id, selected: !other_model() && settings.model == id, "{label}" }
                        }
                        option { value: OTHER_MODEL, selected: other_model(), "Other model…" }
                    }
                }
            }
            if custom || other_model() {
                label { class: "field",
                    span { if custom { "Model" } else { "Model name, as the service writes it" } }
                    input {
                        r#type: "text",
                        // Model names are exact: no capitals or corrections.
                        "autocapitalize": "off",
                        "autocorrect": "off",
                        "spellcheck": "false",
                        placeholder: if custom { "The service's model name" } else { recommended },
                        value: "{settings.model}",
                        onchange: move |e| {
                            SETTINGS.write().model = e.value().trim().to_string();
                            test_result.set(None);
                        },
                    }
                }
            }
            label { class: "field",
                span { "Second opinion" }
                select {
                    onchange: move |e| {
                        let value = e.value();
                        if value == OTHER_MODEL {
                            other_second.set(true);
                        } else {
                            other_second.set(false);
                            SETTINGS.write().second_model = value;
                        }
                    },
                    option { value: "", selected: !other_second() && settings.second_model.is_empty(), "Off" }
                    for (id , label) in settings.provider.models().iter().copied().filter(|(id, _)| *id != settings.model) {
                        option { key: "{id}", value: id, selected: !other_second() && settings.second_model == id, "{label}" }
                    }
                    option { value: OTHER_MODEL, selected: other_second(), "Other model…" }
                }
            }
            if other_second() {
                label { class: "field",
                    span { "Second opinion's model name, as the service writes it" }
                    input {
                        r#type: "text",
                        "autocapitalize": "off",
                        "autocorrect": "off",
                        "spellcheck": "false",
                        value: "{settings.second_model}",
                        onchange: move |e| SETTINGS.write().second_model = e.value().trim().to_string(),
                    }
                }
            }
            if !settings.second_model.is_empty() {
                label { class: "field",
                    span { "Ask for a second opinion on" }
                    select {
                        onchange: move |e| SETTINGS.write().second_big_only = e.value() == "big",
                        option { value: "all", selected: !settings.second_big_only, "Every photo" }
                        option { value: "big", selected: settings.second_big_only,
                            "Meals over {crate::prefs::energy_text(ai::BIG_MEAL_KCAL)} only"
                        }
                    }
                }
            }
            p { class: "muted small",
                "A second opinion asks a slower, more accurate model about each photo too. You see the first answer straight away; the second replaces it when it arrives (often 15 seconds or so), even after you've logged the meal, unless you've changed it. Each photo then costs both models' prices, and it's kept on this phone until the second answer arrives (at most a day)."
            }
            if let Some(hint) = key_hint {
                p { class: "small", "{hint}" }
                div { class: "button-row",
                    button { onclick: move |_| ai::set_key(state, None), "Remove key" }
                }
            } else {
                label { class: "field",
                    span {
                        if custom { "API key (if the service needs one)" } else { "API key" }
                    }
                    input {
                        r#type: "password",
                        "autocomplete": "off",
                        placeholder: "Paste your key",
                        value: "{new_key}",
                        oninput: move |e| new_key.set(e.value()),
                    }
                }
                div { class: "button-row",
                    button {
                        class: "primary",
                        disabled: new_key().trim().is_empty(),
                        onclick: move |_| {
                            ai::set_key(state, Some(new_key()));
                            new_key.set(String::new());
                            test_result.set(None);
                        },
                        "Save key"
                    }
                    if let Some(page) = settings.provider.key_page() {
                        a { href: page, target: "_blank", "Get a key" }
                    }
                }
            }
            if ai::ready() {
                div { class: "button-row",
                    button {
                        disabled: testing(),
                        onclick: move |_| {
                            testing.set(true);
                            test_result.set(None);
                            spawn_forever(async move {
                                let result = ai::estimate(None, "one medium banana".into())
                                    .await
                                    .and_then(|estimate| {
                                        estimate
                                            .items
                                            .first()
                                            .map(|i| format!("It works: {}, {:.0} g, {:.0} kcal.", i.name, i.grams, i.kcal))
                                            .ok_or_else(|| "The service answered, but found no food in \"one medium banana\".".to_string())
                                    });
                                test_result.set(Some(result));
                                testing.set(false);
                            });
                        },
                        if testing() { "Testing…" } else { "Test" }
                    }
                }
            }
            match test_result() {
                Some(Ok(text)) => rsx! { p { class: "small", "{text}" } },
                Some(Err(text)) => rsx! { p { class: "error", "{text}" } },
                None => rsx! {},
            }
            if custom {
                p { class: "muted small",
                    "Works with any OpenAI-compatible API that accepts images: Groq, Mistral, DeepSeek, Together, or Ollama or LM Studio on your own computer (use https://, or http://127.0.0.1 for one running on this phone)."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use openmacro_core::nutrients::NutrientProfile;

    use super::*;

    fn item(name: &str, grams: f64) -> PlateItem {
        PlateItem {
            name: name.into(),
            amount: format!("{grams} g"),
            nutrients: NutrientProfile::from_macros(grams, 0.0, 0.0, 0.0),
            food_id: Some(format!("ai:{}", name.to_lowercase())),
            grams: Some(grams),
        }
    }

    #[test]
    fn the_answer_is_untouched_until_the_person_changes_it() {
        let answered = vec![item("Rice", 150.0), item("Chicken", 120.0)];
        let ids: Vec<String> = answered.iter().filter_map(|i| i.food_id.clone()).collect();
        let mut plate = vec![item("Orange juice", 250.0)];
        plate[0].food_id = Some("usda:1".into());
        plate.extend(answered.clone());
        // Other foods on the plate don't count.
        assert!(untouched_on_plate(&plate, &ids, &answered));

        let mut reweighed = plate.clone();
        reweighed[1] = item("Rice", 200.0);
        assert!(!untouched_on_plate(&reweighed, &ids, &answered));

        let removed: Vec<PlateItem> = plate.iter().take(2).cloned().collect();
        assert!(!untouched_on_plate(&removed, &ids, &answered));
    }

    #[test]
    fn models_go_by_their_short_names() {
        assert_eq!(
            model_label(Provider::OpenRouter, "google/gemini-4-carbon"),
            "Gemini 4 Carbon"
        );
        assert_eq!(
            model_label(Provider::Anthropic, "claude-haiku-5-5"),
            "Claude Haiku 5.5"
        );
        assert_eq!(model_label(Provider::Custom, "llava"), "llava");
    }
}
