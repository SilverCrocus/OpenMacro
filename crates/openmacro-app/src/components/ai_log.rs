//! Logging with AI: the logging sheet's AI tab (a photo or a description),
//! and its settings card on the More screen.

use base64::Engine;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_ai::{Estimate, Item, Provider};
use openmacro_core::nutrients::Nutrient;
use serde_json::Value;

use super::Icon;
use crate::ai::{self, SETTINGS};
use crate::state::{AppState, PlateItem};

/// Asks for a photo from the gallery and returns it as a JPEG data URL, at
/// most 1024 pixels on its longer side, or null. The input lives outside
/// the Dioxus tree (see the backup picker in more.rs).
pub(crate) const PICK_PHOTO_JS: &str = r#"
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
pub(crate) enum Phase {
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
pub(crate) enum Second {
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
pub(crate) struct Before {
    /// The foods, as the person last left them.
    plate: Vec<PlateItem>,
    /// The answer they came from, which a correction builds on.
    items: Vec<Item>,
    meal: Option<String>,
}

impl Before {
    pub(crate) fn energy(&self) -> f64 {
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
pub(crate) struct Round {
    pub(crate) phase: Phase,
    /// The photo as a JPEG data URL, if there is one.
    pub(crate) photo: Option<String>,
    /// The user's note or description.
    pub(crate) note: String,
    /// The model's latest answer.
    pub(crate) items: Vec<Item>,
    /// The ids of the foods that answer put on the plate.
    pub(crate) plate_ids: Vec<String>,
    /// The correction being sent, to try again after a failure.
    pub(crate) correction: Option<String>,
    /// The [`Plate::number`](crate::state::Plate) of the plate this meal is
    /// for. Once that plate is logged or discarded, the meal is finished.
    pub(crate) plate: u32,
    /// A correction being written. Kept here so the sheet's footer can
    /// offer to send it.
    pub(crate) draft: String,
    /// The latest question's number (see [`ASKED`]).
    pub(crate) asked: u64,
    /// What the latest answer put on the plate, to tell whether the person
    /// has changed it since.
    pub(crate) answer_items: Vec<PlateItem>,
    pub(crate) second: Second,
}

pub(crate) static ROUND: GlobalSignal<Round> = Signal::global(Round::default);

impl Round {
    /// Keep the last answer on the plate until a replacement succeeds.
    /// In particular, put_on_plate needs its IDs to remove only these foods.
    pub(crate) fn retake(&mut self) {
        self.phase = Phase::Camera;
        self.asked = 0; // Ignore a late second opinion for the previous photo.
        self.second = Second::None;
        self.correction = None;
        if self.plate_ids.is_empty() {
            self.photo = None;
        }
    }

    pub(crate) fn cancel_retake(&mut self) {
        if self.phase == Phase::Camera && !self.plate_ids.is_empty() {
            self.phase = Phase::Added;
        }
    }
}

/// Numbers each question asked, across meals, so that an answer to an
/// earlier one, or its second opinion, is recognised as out of date even
/// after the tab starts a new meal.
static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The JPEG bytes in a data URL.
pub fn jpeg_bytes(data_url: &str) -> Option<Vec<u8>> {
    let data = data_url.split_once(",")?.1;
    base64::engine::general_purpose::STANDARD.decode(data).ok()
}

/// Asks the model about the round's photo and note, or, with a correction,
/// asks again with its earlier answer. Its foods replace the ones its
/// earlier answer put on the plate.
pub(crate) fn ask(state: AppState, correction: Option<String>) {
    // One request at a time: a quick second tap doesn't send it again.
    if ROUND.peek().phase == Phase::Asking {
        return;
    }
    let service = ai::first_choice();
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
        let result = ai::estimate(&service, bytes, note.clone()).await;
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
pub(crate) fn energy(estimate: &Estimate) -> f64 {
    estimate.items.iter().map(|i| i.kcal.max(0.0)).sum()
}

/// Puts an answer's foods on the plate in place of the ones the previous
/// answer put there.
fn put_on_plate(state: AppState, round: &mut Round, estimate: Estimate) {
    let mut added = ai::plate_items(&estimate.items);
    let mut plate = state.plate;
    let mut plate = plate.write();
    plate.items.retain(|i| {
        !i.food_id
            .as_ref()
            .is_some_and(|id| round.plate_ids.contains(id))
    });
    let taken: Vec<String> = plate
        .items
        .iter()
        .filter_map(|i| i.food_id.clone())
        .collect();
    own_ids(&mut added, &taken);
    round.plate_ids = added.iter().filter_map(|i| i.food_id.clone()).collect();
    round.answer_items = added.clone();
    plate.items.extend(added);
    plate.meal = Some(ai::meal_name(&estimate));
    round.items = estimate.items;
    round.correction = None;
    round.phase = Phase::Added;
}

/// Manual additions may also come from an earlier AI estimate. Reserve
/// IDs even when the user removed an item, as Undo may put it back.
pub(crate) fn reserved_ids(number: u32) -> Vec<String> {
    let round = ROUND.peek();
    if round.plate != number {
        return Vec::new();
    }
    let mut ids = round.plate_ids.clone();
    if let Second::Applied(before) = &round.second {
        ids.extend(before.plate.iter().filter_map(|i| i.food_id.clone()));
    }
    ids
}

/// Gives the answer's foods ids of their own where the plate already holds
/// the same food from an earlier photo ("ai:rice" becomes "ai:rice#2"), so
/// a correction or second opinion replaces only this answer's foods. Foods
/// named alike within one answer keep sharing an id.
pub(crate) fn own_ids(added: &mut [PlateItem], taken: &[String]) {
    let mut renamed: Vec<(String, String)> = Vec::new();
    for item in added.iter_mut() {
        let Some(id) = item.food_id.clone() else {
            continue;
        };
        if !taken.contains(&id) {
            continue;
        }
        let own = match renamed.iter().find(|(from, _)| *from == id) {
            Some((_, to)) => to.clone(),
            None => {
                let own = (2..)
                    .map(|n| format!("{id}#{n}"))
                    .find(|candidate| !taken.contains(candidate))
                    .unwrap_or_default();
                renamed.push((id, own.clone()));
                own
            }
        };
        item.food_id = Some(own);
    }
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
pub(crate) fn restore(state: AppState, before: Before) {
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
pub(crate) fn use_second(state: AppState, estimate: Estimate) {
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
pub(crate) fn start_over() {
    let mut round = ROUND.write();
    *round = Round {
        plate: round.plate,
        ..Round::default()
    };
}

/// Sends the correction being written.
pub(crate) fn send_correction(state: AppState) {
    let draft = std::mem::take(&mut ROUND.write().draft);
    let draft = draft.trim();
    if !draft.is_empty() {
        ask(state, Some(draft.to_string()));
    }
}

/// Release the read before ask writes to the same round.
pub(crate) fn retry(state: AppState) {
    let correction = ROUND.peek().correction.clone();
    ask(state, correction);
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

/// Sends a photo straight away, with any note already written: the
/// camera's shutter and its Photos button.
pub(crate) fn send_photo(state: AppState, photo: String) {
    ROUND.write().photo = Some(photo);
    ask(state, None);
}

/// The second-opinion model's short name.
pub(crate) fn second_label() -> String {
    let settings = SETTINGS.read();
    model_label(settings.provider, settings.second_model.trim())
}

/// The AI service's name, for "Sent to …".
pub(crate) fn service_label() -> &'static str {
    SETTINGS.read().provider.label()
}

/// The camera can switch from Barcode to Meal without opening the AI tab.
/// Initialise both entry points against the plate that's actually open.
pub(super) fn use_plate_round(state: AppState) {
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
        if plate != number {
            *ROUND.write() = Round {
                plate: number,
                ..Round::default()
            };
        } else if phase == Phase::Added && !on_plate {
            start_over();
        }
    });
}

#[component]
pub fn AiTab() -> Element {
    let state = use_context::<AppState>();
    use_plate_round(state);

    if !ai::ready() {
        return rsx! {
            div { class: "pad ai-setup",
                Icon { name: "ai" }
                h2 { "Log a meal with AI" }
                p { "Take a photo or describe a meal, then check the foods and portions before logging." }
                p { class: "muted small",
                    "Connect your own API key. Your chosen AI service receives the photos and descriptions you submit."
                }
                button {
                    class: "primary",
                    onclick: move |_| {
                        super::logger::set_up_ai();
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
                // The camera itself is full screen (see camera.rs).
                button {
                    class: "cam-launch",
                    onclick: move |_| {
                        if let Some(open) = try_consume_context::<super::camera::CameraOpen>() {
                            open.show(super::camera::Mode::Meal);
                        }
                    },
                    span { class: "cam-launch-icon", Icon { name: "camera" } }
                    span { class: "cam-launch-text",
                        span { class: "cam-launch-title", "Take a photo" }
                        span { class: "muted small", "Snap your plate and the AI picks out each food" }
                    }
                }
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
                        initial_value: "{round.note}",
                        oninput: move |e| ROUND.write().note = e.value(),
                    }
                }
                div { class: "button-row",
                    // "Analyse photo" is in the sheet's footer (see PendingAction).
                    button { onclick: move |_| ROUND.write().retake(), "Retake" }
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
                        initial_value: "{round.draft}",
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
                    button { class: "primary", onclick: move |_| retry(state), "Try again" }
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
                    initial_value: "{round.note}",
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
/// The model list's entry for naming another model.
const OTHER_MODEL: &str = "other";

/// The More screen's AI logging settings.
#[component]
pub fn AiSettingsCard() -> Element {
    let state = use_context::<AppState>();
    let settings = SETTINGS.read().clone();
    let ready = ai::ready();
    let has_key = ai::has_key();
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
    let key_hint = ai::key_hint(&settings);
    let reuse = key_hint.is_some();
    let destination = settings.destination();
    let can_allow = !settings.model.trim().is_empty()
        && destination.is_some()
        && (reuse || custom || !new_key().trim().is_empty());

    rsx! {
        section { class: "card ai-config",
            h2 { "AI logging" }
            div { class: "ai-config-header",
                Icon { name:"ai" }
                div {
                    h3 { if ready { "AI logging is on" } else { "Connect your own AI" } }
                    p { "Food search, barcodes and manual entry work without AI." }
                }
            }
            label { class: "field",
                span { "Service" }
                select {
                    onchange: move |e| {
                        if let Some(provider) = Provider::from_code(&e.value()) {
                            if let Err(error) = ai::disconnect(state, false) {
                                test_result.set(Some(Err(error)));
                                return;
                            }
                            new_key.set(String::new());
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
                        oninput: move |e| {
                            if let Err(error) = ai::disconnect(state, false) {
                                test_result.set(Some(Err(error)));
                                return;
                            }
                            new_key.set(String::new());
                            test_result.set(None);
                            SETTINGS.write().base_url = e.value().trim().to_string();
                        },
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
                        oninput: move |e| {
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
            if !settings.second_model.is_empty() {
                p { class:"muted small",
                    "A second estimate can update a logged meal for up to a day. You can undo the change."
                }
            }
            if !reuse {
                label { class: "field",
                    span { class: "ai-key-label",
                        if custom { "API key (optional)" } else { "API key" }
                        if let Some(page) = settings.provider.key_page() {
                            a { class:"ai-key-page", href: page, target:"_blank", "Get a key" }
                        }
                    }
                    input {
                        r#type: "password", autocomplete: "off",
                        placeholder: "Paste your key", value: "{new_key}",
                        oninput: move |e| new_key.set(e.value()),
                    }
                }
                if has_key {
                    p { class:"muted small", "Your previous key stays disconnected. Allowing a new service replaces it." }
                }
            }
            if let Some(hint) = key_hint {
                p { class: "small", "{hint}" }
            }
            if let Some(destination) = destination {
                div { class: "ai-permission",
                    h3 { "Sharing with {destination}" }
                    p { "This service receives the photos, text and corrections you submit. It uses your key to sign you in and may charge you or keep a copy of your submissions." }
                    p { "Second opinions can resend photos. Backups exclude API keys." }
                    if settings.provider == Provider::OpenRouter {
                        p { "OpenRouter forwards requests to the model provider." }
                    }
                    if ready {
                        p { "Test sends a sample banana description. Turning AI off cancels pending retries." }
                    }
                }
            } else if custom && !settings.base_url.is_empty() {
                p { class:"error small", "Use an HTTPS address or http://127.0.0.1. Leave out passwords, query strings and fragments." }
            }
            div { class: "button-row",
                if ready {
                    button {
                        onclick: move |_| {
                            test_result.set(ai::disconnect(state, false).err().map(Err));
                        },
                        "Turn off AI"
                    }
                    button {
                        disabled: testing(),
                        onclick: move |_| {
                            let service = ai::first_choice();
                            testing.set(true);
                            test_result.set(None);
                            spawn(async move {
                                let result = ai::estimate(&service, None, "one medium banana".into())
                                    .await
                                    .and_then(|estimate| {
                                        estimate.items.first()
                                            .map(|i| format!("Test complete. {}, {:.0} g, {:.0} kcal.", i.name, i.grams, i.kcal))
                                            .ok_or_else(|| "The service answered but found no food in the example.".to_string())
                                    });
                                if ai::ready() && service == ai::first_choice() {
                                    test_result.set(Some(result));
                                }
                                testing.set(false);
                            });
                        },
                        if testing() { "Testing…" } else { "Test" }
                    }
                } else {
                    button {
                        class: "primary",
                        disabled: !can_allow,
                        onclick: move |_| {
                            match ai::allow(state, &new_key()) {
                                Ok(()) => {
                                    new_key.set(String::new());
                                    test_result.set(None);
                                    crate::feedback::Feedback::Selection.play();
                                }
                                Err(message) => test_result.set(Some(Err(message))),
                            }
                        },
                        "Allow AI logging"
                    }
                }
                if has_key {
                    button { class:"danger",
                        onclick: move |_| test_result.set(ai::disconnect(state, true).err().map(Err)),
                        "Remove key"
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
    fn retaking_preserves_the_last_answer_but_retires_pending_requests() {
        let mut round = Round {
            phase: Phase::Added,
            photo: Some("original".into()),
            note: "with milk".into(),
            asked: 7,
            second: Second::Asking,
            plate_ids: vec!["ai:rice#2".into()],
            ..Round::default()
        };
        round.retake();
        assert_eq!(round.phase, Phase::Camera);
        assert_eq!(round.asked, 0);
        assert_eq!(round.second, Second::None);
        assert_eq!(round.plate_ids, ["ai:rice#2"]);
        round.cancel_retake();
        assert_eq!(round.phase, Phase::Added);
        assert_eq!(round.photo.as_deref(), Some("original"));
        assert_eq!(round.note, "with milk");
        // No existing estimate to return to on a first attempt.
        round.plate_ids.clear();
        round.retake();
        round.cancel_retake();
        assert_eq!(round.phase, Phase::Camera);
        assert!(round.photo.is_none());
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
    fn a_second_photo_of_the_same_foods_gets_its_own_ids() {
        let first = [item("Rice", 150.0), item("Chicken", 120.0)];
        let taken: Vec<String> = first.iter().filter_map(|i| i.food_id.clone()).collect();
        let mut again = vec![item("Rice", 200.0), item("Salad", 80.0), item("Rice", 50.0)];
        own_ids(&mut again, &taken);
        let ids: Vec<_> = again.iter().map(|i| i.food_id.clone().unwrap()).collect();
        // Rice is already on the plate; salad isn't. Both rices stay one food.
        assert_eq!(ids[0], format!("{}#2", taken[0]));
        assert_eq!(ids[2], ids[0]);
        assert!(!taken.contains(&ids[1]) && !ids[1].contains('#'));

        // A third photo skips the ids already used.
        let mut taken = taken;
        taken.push(ids[0].clone());
        let mut third = vec![item("Rice", 100.0)];
        own_ids(&mut third, &taken);
        assert_eq!(third[0].food_id.clone().unwrap(), format!("{}#3", taken[0]));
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
