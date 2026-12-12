//! The camera: full screen, for logging a meal from a photo (AI) or a
//! packet from its barcode. The logging sheet's AI and Scan tabs open it.
//!
//! In meal mode the viewfinder starts as the day's macro dial, including
//! the plate so far. While the AI looks, a light runs round it;
//! and its answer fills it with the meal's protein, fat and carbs, after
//! what was already eaten (dim). The AI's round itself lives in ai_log.rs.

use base64::Engine;
use dioxus::document::Eval;
use dioxus::prelude::*;
use openmacro_core::food::Food;
use openmacro_core::nutrients::{
    KCAL_PER_G_CARBS, KCAL_PER_G_FAT, KCAL_PER_G_PROTEIN, Nutrient, NutrientProfile,
};
use serde_json::Value;

use super::ai_log::{self, Phase, ROUND, Second};
use super::dashboard::{MacroDial, energy};
use super::{Icon, fmt0, hour_label};
use crate::Route;
use crate::back::use_back_handler;
use crate::food_search::Database;
use crate::state::{AppState, CoachSnapshot, PlateItem, day_totals};
use crate::{ai, barcode, prefs};

/// What the camera is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A photo of a meal, for the AI.
    Meal,
    /// A packet's barcode.
    Barcode,
}

/// Whether the camera is open, and in which mode. The logging sheet
/// provides it.
#[derive(Clone, Copy)]
pub struct CameraOpen(pub Signal<Option<Mode>>);

impl CameraOpen {
    pub fn show(self, mode: Mode) {
        let mut open = self.0;
        open.set(Some(mode));
    }

    pub fn close(self) {
        let mut open = self.0;
        open.set(None);
    }
}

/// Runs in the web view: shows the camera in `#cam-video` and answers the
/// app's requests one at a time: "frame" sends a downscaled grayscale frame
/// for the barcode reader, "shoot" a photo as a JPEG data URL (at most 1024
/// pixels on its longer side), and "torch-on" or "torch-off" turns the
/// torch. The camera stops when the view goes away.
const CAMERA_JS: &str = r#"
const video = document.getElementById("cam-video");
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
const track = stream.getVideoTracks()[0];
const stop = () => stream.getTracks().forEach((t) => t.stop());
const watchdog = setInterval(() => {
    if (!document.body.contains(video)) { clearInterval(watchdog); stop(); }
}, 500);
video.srcObject = stream;
try { await video.play(); } catch (e) {}
const canTorch = !!(track.getCapabilities && track.getCapabilities().torch);
dioxus.send({ ready: true, torch: canTorch });

const canvas = document.createElement("canvas");
const ctx = canvas.getContext("2d", { willReadFrequently: true });
let lastFrame = 0;
const shown = async () => {
    while (!(video.readyState >= 2 && video.videoWidth)) {
        await new Promise((r) => setTimeout(r, 100));
    }
};
while (document.body.contains(video)) {
    const msg = await dioxus.recv();
    if (msg === "stop" || !document.body.contains(video)) break;
    if (msg === "torch-on" || msg === "torch-off") {
        try { await track.applyConstraints({ advanced: [{ torch: msg === "torch-on" }] }); } catch (e) {}
    } else if (msg === "frame") {
        // A few frames a second is plenty, and leaves the phone (and the
        // page) time for everything else.
        const wait = lastFrame + 150 - performance.now();
        if (wait > 0) await new Promise((r) => setTimeout(r, wait));
        lastFrame = performance.now();
        await shown();
        const scale = Math.min(1, 720 / video.videoWidth);
        const w = Math.round(video.videoWidth * scale);
        const h = Math.round(video.videoHeight * scale);
        canvas.width = w;
        canvas.height = h;
        ctx.drawImage(video, 0, 0, w, h);
        const rgba = ctx.getImageData(0, 0, w, h).data;
        const luma = new Uint8Array(w * h);
        for (let i = 0, j = 0; j < luma.length; i += 4, j++) {
            luma[j] = (rgba[i] * 77 + rgba[i + 1] * 150 + rgba[i + 2] * 29) >> 8;
        }
        let binary = "";
        for (let i = 0; i < luma.length; i += 0x8000) {
            binary += String.fromCharCode.apply(null, luma.subarray(i, i + 0x8000));
        }
        dioxus.send({ w, h, data: btoa(binary) });
    } else if (msg === "shoot") {
        await shown();
        const scale = Math.min(1, 1024 / Math.max(video.videoWidth, video.videoHeight));
        const shot = document.createElement("canvas");
        shot.width = Math.round(video.videoWidth * scale);
        shot.height = Math.round(video.videoHeight * scale);
        shot.getContext("2d").drawImage(video, 0, 0, shot.width, shot.height);
        dioxus.send({ photo: shot.toDataURL("image/jpeg", 0.85) });
    }
}
clearInterval(watchdog);
stop();
"#;

fn camera_problem(name: &str, mode: Mode) -> String {
    let instead = match mode {
        Mode::Meal => "Choose a photo or describe the meal instead.",
        Mode::Barcode => "Type the barcode instead.",
    };
    match name {
        "NotAllowedError" | "SecurityError" => format!(
            "Camera access was denied. Allow it for OpenMacro in your phone's settings, or {}",
            instead.to_lowercase()
        ),
        "NotFoundError" | "OverconstrainedError" => format!("No camera found. {instead}"),
        _ => format!("The camera couldn't start ({name}). {instead}"),
    }
}

/// The live camera's state, shared by the view that runs it and the
/// controls around it.
#[derive(Clone, Copy, PartialEq)]
struct Live {
    /// The camera script, to send it requests.
    eval: Signal<Option<Eval>>,
    ready: Signal<bool>,
    torch_ok: Signal<bool>,
    problem: Signal<Option<String>>,
    /// Whether the barcode reader wants frames.
    wants_frames: Signal<bool>,
    torch: Signal<bool>,
}

impl Live {
    fn send(&self, message: &str) {
        if let Some(eval) = *self.eval.peek() {
            let _ = eval.send(message);
        }
    }
}

/// The camera's picture, and the script behind it.
#[component]
fn LiveVideo(
    live: Live,
    mode: Mode,
    on_photo: EventHandler<String>,
    on_code: EventHandler<String>,
) -> Element {
    let mut live = live;
    // A frame has been asked for and not yet come back.
    let mut frame_out = use_signal(|| false);
    use_future(move || async move {
        let mut eval = document::eval(CAMERA_JS);
        live.eval.set(Some(eval));
        while let Ok(msg) = eval.recv::<Value>().await {
            if let Some(name) = msg["error"].as_str() {
                live.problem.set(Some(camera_problem(name, mode)));
                break;
            }
            if msg["ready"].as_bool() == Some(true) {
                live.torch_ok.set(msg["torch"].as_bool().unwrap_or(false));
                live.ready.set(true);
                continue;
            }
            if let Some(photo) = msg["photo"].as_str() {
                on_photo.call(photo.to_string());
                continue;
            }
            let (Some(w), Some(h), Some(data)) =
                (msg["w"].as_u64(), msg["h"].as_u64(), msg["data"].as_str())
            else {
                continue;
            };
            frame_out.set(false);
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(data)
                .ok()
                .and_then(|luma| barcode::decode_luma(luma, w as u32, h as u32));
            if let Some(code) = decoded {
                on_code.call(code);
            }
            // Keep reading until a code is taken up (the reader then stops
            // wanting frames) or the mode changes.
            if *live.wants_frames.peek() {
                frame_out.set(true);
                let _ = eval.send("frame");
            }
        }
    });
    // Starts the reader when it's wanted and the camera is ready.
    use_effect(move || {
        if (live.wants_frames)() && (live.ready)() && !*frame_out.peek() {
            frame_out.set(true);
            live.send("frame");
        }
    });
    use_drop(move || {
        if let Ok(mut eval) = live.eval.try_write() {
            *eval = None;
        }
        if let Ok(mut ready) = live.ready.try_write() {
            *ready = false;
        }
        if let Ok(mut torch) = live.torch.try_write() {
            *torch = false;
        }
    });
    rsx! {
        video {
            id: "cam-video",
            class: "cam-media",
            "autoplay": "true",
            "playsinline": "true",
            "muted": "true",
        }
    }
}

/// A barcode's progress, from reading it to its product.
#[derive(Debug, Clone, PartialEq)]
enum Scan {
    Scanning,
    LookingUp(String),
    Found {
        code: String,
        food: Box<Food>,
        item: Box<PlateItem>,
    },
    NotFound(String),
    Problem(String),
}

/// One arc of the ring, in percent of the way round.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Arc {
    pub from: f64,
    pub len: f64,
    /// Its colour's class: "earlier", "protein", "fat", "carbs" or "kcal".
    pub tone: &'static str,
}

/// The ring after the AI's answer: what was `earlier` eaten (including the
/// plate's other foods), then the meal split by where its energy comes
/// from. Past the goal the ring is full and the parts keep their shares.
/// Returns the arcs and whether the day goes over.
pub(crate) fn meal_arcs(earlier: f64, meal: &NutrientProfile, goal: f64) -> (Vec<Arc>, bool) {
    let goal = goal.max(1.0);
    let earlier = earlier.max(0.0);
    let meal_kcal = meal.get_or_zero(Nutrient::Energy).max(0.0);
    let total = earlier + meal_kcal;
    let over = total > goal;
    let scale = 100.0 / if over { total } else { goal };
    let mut arcs = vec![Arc {
        from: 0.0,
        len: earlier * scale,
        tone: "earlier",
    }];
    let parts = [
        (
            "protein",
            meal.get_or_zero(Nutrient::Protein) * KCAL_PER_G_PROTEIN,
        ),
        ("fat", meal.get_or_zero(Nutrient::Fat) * KCAL_PER_G_FAT),
        (
            "carbs",
            meal.net_carbs().unwrap_or(0.0).max(0.0) * KCAL_PER_G_CARBS,
        ),
    ];
    let from_parts: f64 = parts.iter().map(|(_, kcal)| kcal.max(0.0)).sum();
    let mut at = earlier * scale;
    let meal_len = meal_kcal * scale;
    if from_parts > 0.0 {
        for (tone, kcal) in parts {
            let len = meal_len * kcal.max(0.0) / from_parts;
            if len > 0.0 {
                arcs.push(Arc {
                    from: at,
                    len,
                    tone,
                });
                at += len;
            }
        }
    } else if meal_len > 0.0 {
        arcs.push(Arc {
            from: at,
            len: meal_len,
            tone: "kcal",
        });
    }
    (arcs, over)
}

/// The ring's radius in its 100-unit box, and its length.
const RING_R: f64 = 46.0;
const RING_LEN: f64 = 2.0 * std::f64::consts::PI * RING_R;

/// The calorie ring as the viewfinder.
#[component]
fn Ring(arcs: Vec<Arc>, class: &'static str) -> Element {
    rsx! {
        svg { class: "cam-ring-svg {class}", "viewBox": "0 0 100 100", "aria-hidden": "true",
            circle { class: "cam-ring-track", cx: "50", cy: "50", r: "{RING_R}" }
            // An empty arc would still draw its round ends as a dot.
            for (index , arc) in arcs.into_iter().enumerate().filter(|(_, arc)| arc.len >= 0.5) {
                {
                    // A hair of space between the meal's parts.
                    let gap = if index > 0 && arc.len > 1.4 { 0.7 } else { 0.0 };
                    let len = (arc.len - gap).max(0.0) / 100.0 * RING_LEN;
                    let from = arc.from / 100.0 * RING_LEN;
                    rsx! {
                        circle {
                            key: "{index}",
                            class: "cam-arc {arc.tone}",
                            style: "--i: {index}; --len: {len:.2}",
                            cx: "50",
                            cy: "50",
                            r: "{RING_R}",
                            "stroke-dasharray": "{len:.2} {RING_LEN:.2}",
                            "stroke-dashoffset": "{-from:.2}",
                            transform: "rotate(-90 50 50)",
                        }
                    }
                }
            }
        }
    }
}

/// A food's name without its description: "Salmon" for "Salmon, raw".
fn short_name(name: &str) -> String {
    let short = name.split([',', '(']).next().unwrap_or(name).trim();
    if short.chars().count() > 16 {
        let cut: String = short.chars().take(15).collect();
        format!("{}…", cut.trim_end())
    } else {
        short.to_string()
    }
}

#[component]
pub fn CameraScreen(
    /// Switch to manual entry, even when this camera was opened from AI.
    on_type: EventHandler<()>,
    /// A scanned product's amount is to be chosen in the sheet.
    on_detail: EventHandler<Food>,
    /// A barcode that wasn't found is to become a custom food.
    on_create: EventHandler<String>,
) -> Element {
    let open = use_context::<CameraOpen>();
    let portions = use_context::<Memo<crate::portions::Portions>>();
    let mut state = use_context::<AppState>();
    ai_log::use_plate_round(state);
    let coach = use_context::<Memo<CoachSnapshot>>();
    let foods = use_context::<Resource<Option<Database>>>();
    use_back_handler(move |_| open.close());

    let mut live = Live {
        eval: use_signal(|| None),
        ready: use_signal(|| false),
        torch_ok: use_signal(|| false),
        problem: use_signal(|| None),
        wants_frames: use_signal(|| false),
        torch: use_signal(|| false),
    };
    let mut describing = use_signal(|| false);
    let mut scan = use_signal(|| Scan::Scanning);
    // The barcode last put on the plate, and when it was last seen: the
    // same packet isn't read again until it has been out of view a moment.
    let mut just_added = use_signal(|| None::<(String, i64)>);

    let mode = (open.0)().unwrap_or(Mode::Meal);
    let round = ROUND.read().clone();
    let ai_ready = ai::ready();

    // The reader wants frames while it's looking for a barcode.
    use_effect(move || {
        let wants = (open.0)() == Some(Mode::Barcode) && matches!(scan(), Scan::Scanning);
        if *live.wants_frames.peek() != wants {
            live.wants_frames.set(wants);
        }
    });

    let on_code = move |code: String| {
        if !matches!(*scan.peek(), Scan::Scanning) {
            return;
        }
        let now = chrono::Utc::now().timestamp_millis();
        let repeat = just_added
            .peek()
            .as_ref()
            .is_some_and(|(last, seen)| *last == code && now - seen < 1500);
        if repeat {
            just_added.set(Some((code, now)));
            return;
        }
        scan.set(Scan::LookingUp(code.clone()));
        spawn(async move {
            match super::scan::lookup(foods, state.custom_foods, code.clone()).await {
                Ok(Some(food)) => {
                    match super::logger::serving_for(state, &food, &portions.read()).0 {
                        Some(item) => scan.set(Scan::Found {
                            code,
                            food: Box::new(food),
                            item: Box::new(item),
                        }),
                        None => on_detail.call(food),
                    }
                }
                Ok(None) => scan.set(Scan::NotFound(code)),
                Err(message) => scan.set(Scan::Problem(message)),
            }
        });
    };
    let on_photo = move |photo: String| ai_log::send_photo(state, photo);

    // The live picture runs while there's something to point it at.
    let live_needed = match mode {
        Mode::Meal => ai_ready && round.phase == Phase::Camera,
        Mode::Barcode => true,
    };
    let problem = (live.problem)();

    // The day so far, and the AI's foods on the plate.
    let plate = state.plate.read().clone();
    let target = coach.read().target_for(plate.date);
    let goal = target.kcal;
    let totals = day_totals(&state.log.read(), plate.date) + &plate.totals();
    let eaten = totals.get_or_zero(Nutrient::Energy);
    let meal_items: Vec<PlateItem> = plate
        .items
        .iter()
        .filter(|i| {
            i.food_id
                .as_ref()
                .is_some_and(|id| round.plate_ids.contains(id))
        })
        .cloned()
        .collect();
    let meal: NutrientProfile = meal_items.iter().map(|i| &i.nutrients).sum();
    let meal_kcal = meal.get_or_zero(Nutrient::Energy);
    let left = goal - eaten;
    let day_label = plate.date.format("%a %-d %b").to_string();
    let when = if plate.date == chrono::Local::now().date_naive() {
        " today"
    } else {
        ""
    };

    let close = move |_: Event<MouseData>| open.close();
    let pick_photo = move |_: Event<MouseData>| {
        spawn(async move {
            if let Ok(Value::String(photo)) = document::eval(ai_log::PICK_PHOTO_JS).await {
                ai_log::send_photo(state, photo);
            }
        });
    };
    let mut set_mode = move |to: Mode| {
        describing.set(false);
        if to == Mode::Barcode {
            scan.set(Scan::Scanning);
        }
        open.show(to);
    };

    // What the top bar's middle and right show.
    let showing_answer = mode == Mode::Meal && round.phase == Phase::Added;
    let photo_shown = match mode {
        Mode::Meal => !live_needed && round.phase != Phase::Camera,
        Mode::Barcode => false,
    };
    let stage_class = match (mode, &round.phase) {
        (Mode::Barcode, _) => "cam-stage barcode",
        (Mode::Meal, Phase::Asking) => "cam-stage asking",
        (Mode::Meal, Phase::Added) => "cam-stage answered",
        _ => "cam-stage",
    };

    // What the ring shows in meal mode.
    let meal_stage = match round.phase.clone() {
        Phase::Asking => rsx! {
            Ring { arcs: Vec::new(), class: "dim" }
            svg { class: "cam-ring-svg cam-comet", "viewBox": "0 0 100 100", "aria-hidden": "true",
                circle { class: "cam-comet-tail far", cx: "50", cy: "50", r: "{RING_R}" }
                circle { class: "cam-comet-tail", cx: "50", cy: "50", r: "{RING_R}" }
                circle { class: "cam-comet-head", cx: "50", cy: "50", r: "{RING_R}" }
            }
        },
        Phase::Added => {
            let earlier = eaten - meal_kcal;
            let (arcs, over) = meal_arcs(earlier, &meal, goal);
            let after = goal - eaten;
            let mut chips = meal_items.clone();
            chips.sort_by(|a, b| {
                b.nutrients
                    .get_or_zero(Nutrient::Energy)
                    .total_cmp(&a.nutrients.get_or_zero(Nutrient::Energy))
            });
            chips.truncate(4);
            let corners = ["tl", "tr", "bl", "br"];
            let summary = format!(
                "This meal: {}, {} g protein, {} g fat, {} g carbs. Your day would be {} of {}.",
                prefs::energy_text(meal_kcal),
                fmt0(meal.get_or_zero(Nutrient::Protein)),
                fmt0(meal.get_or_zero(Nutrient::Fat)),
                fmt0(meal.get_or_zero(Nutrient::Carbs)),
                prefs::energy(eaten),
                prefs::energy_text(goal),
            );
            rsx! {
                div { class: "cam-ring-veil" }
                Ring { arcs, class: "answer" }
                div { class: "cam-centre", role: "img", aria_label: "{summary}",
                    span { class: "cam-kcal num", {energy(meal_kcal)} }
                    span { class: "cam-unit", {prefs::energy_symbol()} }
                    if over {
                        span { class: "cam-after over num", "{energy(-after)} over" }
                    } else {
                        span { class: "cam-after num", "{energy(after)} left after" }
                    }
                }
                for (index , (item , corner)) in chips.into_iter().zip(corners).enumerate() {
                    span {
                        key: "{index}-{item.name}",
                        class: "cam-chip {corner}",
                        style: "--i: {index}",
                        span { class: "cam-chip-name", {short_name(&item.name)} }
                        span { class: "cam-chip-kcal num", {prefs::energy(item.nutrients.get_or_zero(Nutrient::Energy))} }
                    }
                }
            }
        }
        Phase::Failed(_) => rsx! {
            Ring { arcs: Vec::new(), class: "dim" }
        },
        _ => rsx! {
            MacroDial { totals, target }
            span { class: if left < 0.0 { "cam-left over" } else { "cam-left" },
                span { class: "num", {energy(left.abs())} }
                " {prefs::energy_symbol()}"
                if left < 0.0 { " over{when}" } else { " left{when}" }
            }
        },
    };

    rsx! {
        div { class: if mode == Mode::Barcode { "cam cam-barcode" } else { "cam" },
            role: "dialog", aria_label: "Camera", aria_modal: "true",
            // The picture: the live camera, or the photo being analysed.
            if live_needed && problem.is_none() {
                LiveVideo { live, mode, on_photo, on_code }
            }
            if photo_shown {
                if let Some(photo) = &round.photo {
                    img { class: "cam-media", src: "{photo}", alt: "" }
                }
            }
            // Top bar.
            div { class: "cam-top",
                button { class: "cam-round", aria_label: "Close camera", onclick: close,
                    Icon { name: "close" }
                }
                if showing_answer {
                    span { class: "cam-pill cam-title",
                        Icon { name: "sparkles" }
                        span { {plate.meal.clone().unwrap_or_else(|| "Your meal".into())} }
                    }
                } else if mode == Mode::Barcode || round.phase == Phase::Camera {
                    label { class: "cam-pill cam-when",
                        span { "{day_label} ·" }
                        select {
                            aria_label: "Time",
                            onchange: move |e| {
                                if let Ok(hour) = e.value().parse() {
                                    state.plate.write().hour = hour;
                                }
                            },
                            for h in 0..24u32 {
                                option { key: "{h}", value: "{h}", selected: h == plate.hour, {hour_label(h)} }
                            }
                        }
                        Icon { name: "chevron-down" }
                    }
                } else {
                    span {}
                }
                if mode == Mode::Meal && matches!(round.phase, Phase::Added | Phase::Failed(_) | Phase::Review) {
                    button {
                        class: "cam-round",
                        aria_label: "Retake",
                        onclick: move |_| ai_log::start_over(),
                        Icon { name: "retake" }
                    }
                } else if live_needed && (live.torch_ok)() {
                    button {
                        class: if (live.torch)() { "cam-round on" } else { "cam-round" },
                        aria_label: if (live.torch)() { "Turn torch off" } else { "Turn torch on" },
                        aria_pressed: "{(live.torch)()}",
                        onclick: move |_| {
                            let on = !(live.torch)();
                            live.torch.set(on);
                            live.send(if on { "torch-on" } else { "torch-off" });
                        },
                        Icon { name: "bolt" }
                    }
                } else {
                    span { class: "cam-round-space" }
                }
            }

            // The viewfinder.
            div { class: "{stage_class}",
                match mode {
                    Mode::Barcode if problem.is_some() => rsx! {
                        div { class: "cam-unavailable", aria_hidden: "true", Icon { name: "barcode" } }
                    },
                    Mode::Barcode => rsx! {
                        div { class: if matches!(scan(), Scan::Found { .. }) { "cam-frame found" } else { "cam-frame" },
                            match scan() {
                                Scan::LookingUp(code) => rsx! {
                                    span { class: "cam-pill cam-frame-note", aria_live: "polite", "Looking up {code}…" }
                                },
                                Scan::Found { .. } => rsx! {
                                    span { class: "cam-pill cam-frame-note found", role: "status",
                                        span { class: "cam-tick", Icon { name: "check" } }
                                        "Found it"
                                    }
                                },
                                _ => rsx! {
                                    div { class: "cam-laser", aria_hidden: "true" }
                                },
                            }
                        }
                    },
                    Mode::Meal if !ai_ready => rsx! {},
                    Mode::Meal => rsx! {
                        div { class: "cam-hole" }
                        {meal_stage}
                    },
                }
            }

            // Below the viewfinder.
            div { class: "cam-bottom",
                if let Some(problem) = problem.clone().filter(|_| live_needed) {
                    div { class: "cam-card", role: "alert",
                        p { "{problem}" }
                        div { class: "cam-buttons",
                            match mode {
                                Mode::Meal => rsx! {
                                    button { onclick: pick_photo, "Choose a photo" }
                                    button { class: "primary", onclick: move |_| describing.set(true), "Describe it" }
                                },
                                Mode::Barcode => rsx! {
                                    button { class: "primary", onclick: move |_| on_type.call(()), "Type the barcode" }
                                },
                            }
                        }
                    }
                } else {
                    match mode {
                        Mode::Barcode => rsx! {
                            if !matches!(scan(), Scan::Scanning | Scan::LookingUp(_)) {
                                Modes { mode, on_pick: set_mode }
                            }
                            match scan() {
                                Scan::Found { code, food, item } => {
                                    let skip_code = code.clone();
                                    let instant = plate.items.is_empty() && state.recipe_edit.read().is_none() && !ai_log::pending();
                                    let serving = (*item).clone();
                                    let kcal = item.nutrients.get_or_zero(Nutrient::Energy);
                                    let name = food.name.clone();
                                    let amount = item.amount.clone();
                                    let protein = fmt0(item.nutrients.get_or_zero(Nutrient::Protein));
                                    let fat = fmt0(item.nutrients.get_or_zero(Nutrient::Fat));
                                    let carbs = fmt0(item.nutrients.get_or_zero(Nutrient::Carbs));
                                    rsx! {
                                        section { class: "cam-card cam-product", aria_label: "Product found",
                                            div { class: "cam-product-head",
                                                {super::food_icon(&name)}
                                                div { class: "cam-product-name",
                                                    span { class: "cam-product-title", "{name}" }
                                                    span { class: "muted small", "{amount}" }
                                                }
                                                button {
                                                    class: "icon-btn small cam-dismiss",
                                                    aria_label: "Scan something else",
                                                    onclick: move |_| {
                                                        // Not this one: keep scanning, past this packet.
                                                        just_added.set(Some((skip_code.clone(), chrono::Utc::now().timestamp_millis())));
                                                        scan.set(Scan::Scanning);
                                                    },
                                                    Icon { name: "close" }
                                                }
                                            }
                                            div { class: "cam-product-numbers num",
                                                span {
                                                    span { class: "cam-product-kcal", {energy(kcal)} }
                                                    span { class: "muted", " {prefs::energy_symbol()}" }
                                                }
                                                span { class: "cam-macros",
                                                    span { class: "protein", "{protein}P" }
                                                    span { class: "fat", "{fat}F" }
                                                    span { class: "carbs", "{carbs}C" }
                                                }
                                            }
                                            div { class: "cam-buttons",
                                                button { onclick: move |_| on_detail.call((*food).clone()), "Amount" }
                                                button {
                                                    class: if !instant { "primary" },
                                                    onclick: move |_| {
                                                        state.add_to_plate((*item).clone());
                                                        just_added.set(Some((code.clone(), chrono::Utc::now().timestamp_millis())));
                                                        scan.set(Scan::Scanning);
                                                    },
                                                    "Add to plate"
                                                }
                                                if instant {
                                                    button {
                                                        class: "primary",
                                                        onclick: move |_| {
                                                            open.close();
                                                            state.log_serving(serving.clone());
                                                        },
                                                        "Log now"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                Scan::NotFound(code) => rsx! {
                                    div { class: "cam-card", role: "alert",
                                        p { "No product found for {code}. Create it as your own food, or try again." }
                                        div { class: "cam-buttons",
                                            button { onclick: move |_| scan.set(Scan::Scanning), "Scan again" }
                                            button { class: "primary", onclick: move |_| on_create.call(code.clone()), "Create food" }
                                        }
                                    }
                                },
                                Scan::Problem(message) => rsx! {
                                    div { class: "cam-card", role: "alert",
                                        p { "{message}" }
                                        div { class: "cam-buttons",
                                            button { class: "primary", onclick: move |_| scan.set(Scan::Scanning), "Scan again" }
                                        }
                                    }
                                },
                                _ => rsx! {
                                    p { class: "cam-hint", "Line the barcode up in the frame" }
                                    Modes { mode, on_pick: set_mode }
                                    div { class: "cam-row",
                                        span { class: "cam-side" }
                                        span { class: "cam-scanning", aria_hidden: "true", Icon { name: "barcode" } }
                                        div { class: "cam-side",
                                            button { class: "cam-round big", aria_label: "Type the barcode", onclick: move |_| on_type.call(()),
                                                Icon { name: "type" }
                                            }
                                            span { "Type it" }
                                        }
                                    }
                                },
                            }
                        },
                        Mode::Meal if !ai_ready => rsx! {
                            div { class: "cam-card",
                                p { "To log a meal from a photo, connect an AI service first." }
                                div { class: "cam-buttons",
                                    button { onclick: move |_| set_mode(Mode::Barcode), "Scan a barcode" }
                                    button {
                                        class: "primary",
                                        onclick: move |_| {
                                            open.close();
                                            state.hide_plate();
                                            navigator().push(Route::MoreSection { section: "ai".into() });
                                        },
                                        "Set up AI logging"
                                    }
                                }
                            }
                        },
                        Mode::Meal => match round.phase.clone() {
                            Phase::Camera => rsx! {
                                if round.note.trim().is_empty() {
                                    p { class: "cam-hint", "Fit the plate inside the ring" }
                                } else {
                                    button { class: "cam-note", onclick: move |_| describing.set(true),
                                        Icon { name: "edit" }
                                        span { "{round.note.trim()}" }
                                    }
                                }
                                Modes { mode, on_pick: set_mode }
                                div { class: "cam-row",
                                    div { class: "cam-side",
                                        button { class: "cam-round big", aria_label: "Choose from your photos", onclick: pick_photo,
                                            Icon { name: "image" }
                                        }
                                        span { "Photos" }
                                    }
                                    button {
                                        class: "cam-shutter",
                                        aria_label: "Take photo",
                                        disabled: !(live.ready)(),
                                        onclick: move |_| live.send("shoot"),
                                    }
                                    div { class: "cam-side",
                                        button { class: "cam-round big", aria_label: "Describe the meal", onclick: move |_| describing.set(true),
                                            Icon { name: "type" }
                                        }
                                        span { "Describe" }
                                    }
                                }
                            },
                            Phase::Review => rsx! {
                                div { class: "cam-buttons wide",
                                    button { onclick: move |_| ai_log::start_over(), "Retake" }
                                    button { class: "primary", onclick: move |_| ai_log::ask(state, None), "Analyse photo" }
                                }
                            },
                            Phase::Asking => {
                                let (title, steps) = if round.correction.is_some() {
                                    ("Looking again", ["Your note", "Foods", "Amounts"])
                                } else if round.photo.is_some() {
                                    ("Picking out each food", ["Photo", "Foods", "Amounts"])
                                } else {
                                    ("Reading your description", ["Words", "Foods", "Amounts"])
                                };
                                rsx! {
                                    div { class: "cam-asking", role: "status", aria_live: "polite",
                                        p { class: "cam-asking-title",
                                            Icon { name: "sparkles" }
                                            "{title}"
                                        }
                                        div { class: "cam-steps", aria_hidden: "true",
                                            for (index , step) in steps.into_iter().enumerate() {
                                                span { key: "{step}", class: "cam-step", style: "--i: {index}", "{step}" }
                                            }
                                        }
                                        p { class: "cam-hint", "Sent to {ai_log::service_label()}. Your plate fills in even if you close the camera." }
                                    }
                                    div { class: "cam-buttons wide",
                                        button { onclick: close, "Finish in background" }
                                    }
                                }
                            }
                            Phase::Added => {
                                let count = plate.items.len();
                                let earlier = eaten - meal_kcal;
                                rsx! {
                                    div { class: "cam-legend num",
                                        // Nothing eaten before this meal: no "Earlier 0".
                                        if earlier >= 0.5 {
                                            span { class: "earlier", "Earlier {prefs::energy(earlier)}" }
                                        }
                                        span { class: "protein", "{fmt0(meal.get_or_zero(Nutrient::Protein))} g P" }
                                        span { class: "fat", "{fmt0(meal.get_or_zero(Nutrient::Fat))} g F" }
                                        span { class: "carbs", "{fmt0(meal.get_or_zero(Nutrient::Carbs))} g C" }
                                    }
                                    SecondNote {}
                                    form {
                                        class: "cam-fix",
                                        onsubmit: move |e| {
                                            e.prevent_default();
                                            ai_log::send_correction(state);
                                        },
                                        label { class: "visually-hidden", r#for: "cam-fix-input", "Correct the estimate" }
                                        input {
                                            id: "cam-fix-input",
                                            r#type: "text",
                                            placeholder: "Something off? Tell the AI",
                                            // Uncontrolled: writing the value back while typing can drop keystrokes.
                                            initial_value: "{round.draft}",
                                            oninput: move |e| ROUND.write().draft = e.value(),
                                        }
                                        button {
                                            class: "cam-send",
                                            r#type: "submit",
                                            aria_label: "Send correction",
                                            disabled: round.draft.trim().is_empty(),
                                            Icon { name: "arrow-up" }
                                        }
                                    }
                                    div { class: "cam-buttons even",
                                        button { class: "cam-round big solid", aria_label: "Add another food", onclick: move |_| ai_log::start_over(),
                                            Icon { name: "plus" }
                                        }
                                        button { onclick: close,
                                            if count == 1 { "Review 1 item" } else { "Review {count} items" }
                                        }
                                        button {
                                            class: "primary",
                                            onclick: move |_| {
                                                open.close();
                                                state.log_plate();
                                            },
                                            "Log meal"
                                        }
                                    }
                                }
                            }
                            Phase::Failed(message) => rsx! {
                                div { class: "cam-card", role: "alert",
                                    p { "{message}" }
                                    div { class: "cam-buttons",
                                        button { onclick: move |_| ai_log::start_over(), "Retake" }
                                        button { class: "primary", onclick: move |_| ai_log::ask(state, ROUND.peek().correction.clone()), "Try again" }
                                    }
                                }
                            },
                        },
                    }
                }
            }

            if describing() && mode == Mode::Meal {
                Describe { on_close: move |_| describing.set(false) }
            }
        }
    }
}

/// The two modes, as words under the viewfinder.
#[component]
fn Modes(mode: Mode, on_pick: EventHandler<Mode>) -> Element {
    rsx! {
        div { class: "cam-modes", role: "group", aria_label: "Camera mode",
            for (value , label) in [(Mode::Meal, "Meal"), (Mode::Barcode, "Barcode")] {
                button {
                    key: "{label}",
                    class: if mode == value { "active" },
                    aria_pressed: "{mode == value}",
                    onclick: move |_| on_pick.call(value),
                    "{label}"
                }
            }
        }
    }
}

/// A second opinion on the answer: on its way, applied (with Undo), or
/// ready to use.
#[component]
fn SecondNote() -> Element {
    let state = use_context::<AppState>();
    let second = ROUND.read().second.clone();
    let name = ai_log::second_label();
    match second {
        Second::Asking => rsx! {
            p { class: "cam-second", aria_live: "polite", "Getting a second opinion from {name}…" }
        },
        Second::Applied(before) => {
            let now: f64 = ROUND
                .read()
                .answer_items
                .iter()
                .map(|i| i.nutrients.get_or_zero(Nutrient::Energy))
                .sum();
            let from = prefs::energy(before.energy());
            let to = prefs::energy_text(now);
            rsx! {
                p { class: "cam-second", aria_live: "polite",
                    span { "{name} updated it: {from} → {to}" }
                    button { class: "link-btn", onclick: move |_| ai_log::restore(state, before.clone()), "Undo" }
                }
            }
        }
        Second::Ready(estimate) => {
            let kcal = prefs::energy_text(ai_log::energy(&estimate));
            rsx! {
                p { class: "cam-second", aria_live: "polite",
                    span { "{name} suggests {kcal}" }
                    button { class: "link-btn", onclick: move |_| ai_log::use_second(state, estimate.clone()), "Use it" }
                }
            }
        }
        Second::None => rsx! {},
    }
}

/// Words about the meal: sent with the next photo, or on their own.
#[component]
fn Describe(on_close: EventHandler<()>) -> Element {
    let state = use_context::<AppState>();
    let note = ROUND.read().note.clone();
    let written = !note.trim().is_empty();
    rsx! {
        div { class: "cam-sheet", role: "dialog", aria_label: "Describe the meal",
            label { class: "field",
                span { class: "cam-sheet-title", "Describe the meal" }
                textarea {
                    rows: "3",
                    placeholder: "e.g. 2 eggs on toast with butter, or \"about 200 g of rice\"",
                    // Uncontrolled: writing the value back while typing can drop keystrokes.
                    initial_value: "{note}",
                    oninput: move |e| ROUND.write().note = e.value(),
                }
            }
            p { class: "muted small", "Sent with your photo to help the AI, or on its own." }
            div { class: "cam-buttons",
                button { onclick: move |_| on_close.call(()), if written { "Add a photo" } else { "Back" } }
                button {
                    class: "primary",
                    disabled: !written,
                    onclick: move |_| {
                        on_close.call(());
                        ROUND.write().photo = None;
                        ai_log::ask(state, None);
                    },
                    "Log from words"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meal(kcal: f64, protein: f64, fat: f64, carbs: f64) -> NutrientProfile {
        let mut meal = NutrientProfile::default();
        meal.set(Nutrient::Energy, kcal);
        meal.set(Nutrient::Protein, protein);
        meal.set(Nutrient::Fat, fat);
        meal.set(Nutrient::Carbs, carbs);
        meal
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn scanned_serving_uses_the_label_or_a_hundred_grams() {
        let mut oats = crate::foods::food_by_id("oats").unwrap().clone();
        let serving = crate::components::logger::suggested_item(&oats, None).unwrap();
        assert_eq!(serving.amount, "1 cup (80 g)");
        assert!(close(
            serving.nutrients.get_or_zero(Nutrient::Energy),
            303.2
        ));

        let half = crate::portions::Portion::from_label(&oats, "0.5 cup (40 g)").unwrap();
        let previous = crate::components::logger::suggested_item(&oats, Some(&half)).unwrap();
        assert_eq!(previous.amount, "0.5 cup (40 g)");
        assert!(close(
            previous.nutrients.get_or_zero(Nutrient::Energy),
            151.6
        ));

        oats.servings.clear();
        let fallback = crate::components::logger::suggested_item(&oats, None).unwrap();
        assert_eq!(fallback.amount, "100 g");
        assert_eq!(fallback.nutrients, oats.per_100g);
    }

    #[test]
    fn meal_follows_what_was_eaten_split_by_energy() {
        let (arcs, over) = meal_arcs(988.0, &meal(642.0, 34.0, 29.0, 62.0), 1894.0);
        assert!(!over);
        let tones: Vec<_> = arcs.iter().map(|a| a.tone).collect();
        assert_eq!(tones, ["earlier", "protein", "fat", "carbs"]);
        assert!(close(arcs[0].len, 988.0 / 1894.0 * 100.0));
        // Each part starts where the one before ends.
        for pair in arcs.windows(2) {
            assert!(close(pair[0].from + pair[0].len, pair[1].from));
        }
        let meal_len: f64 = arcs[1..].iter().map(|a| a.len).sum();
        assert!(close(meal_len, 642.0 / 1894.0 * 100.0));
        // Fat (29 g × 9) is the biggest share.
        assert!(arcs[2].len > arcs[3].len && arcs[3].len > arcs[1].len);
    }

    #[test]
    fn past_the_goal_the_ring_is_full() {
        let (arcs, over) = meal_arcs(1800.0, &meal(600.0, 30.0, 20.0, 60.0), 1894.0);
        assert!(over);
        let end = arcs.last().map(|a| a.from + a.len).unwrap();
        assert!(close(end, 100.0));
    }

    #[test]
    fn a_meal_without_macros_is_one_arc() {
        let (arcs, _) = meal_arcs(0.0, &meal(300.0, 0.0, 0.0, 0.0), 2000.0);
        assert_eq!(arcs.len(), 2);
        assert_eq!(arcs[1].tone, "kcal");
        assert!(close(arcs[1].len, 15.0));
    }

    #[test]
    fn short_names() {
        assert_eq!(short_name("Salmon, raw"), "Salmon");
        assert_eq!(short_name("Sushi rice, cooked"), "Sushi rice");
        assert_eq!(short_name("Chicken (grilled)"), "Chicken");
        assert_eq!(
            short_name("Extraordinarily long dish name"),
            "Extraordinarily…"
        );
    }
}
