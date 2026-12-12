//! Second opinions: a slower, more accurate model is asked about the same
//! photo as the first, and its answer replaces the first one's when it
//! arrives, on the plate or, once the plate is logged, in the log.
//!
//! The rules (docs/AI_PHOTO_EVAL.md, "A quick answer, then a second
//! opinion"):
//! - The second answer replaces the first; the two aren't averaged.
//! - The person's own changes win: a plate or logged meal they changed is
//!   left alone, and a correction drops the second opinion.
//! - A logged meal is updated only within a day of the photo.
//! - One still on its way when the meal is logged is saved, with its photo,
//!   so it can be sent again if the app is closed; the file is kept out of
//!   backups and removed when nothing is left to do.

use chrono::Utc;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use openmacro_ai::{Estimate, ModelChoice, Provider};
use openmacro_core::log::LogEntry;
use openmacro_core::nutrients::Nutrient;

use crate::ai;
use crate::components::toast::{self, Undo};
use crate::state::{AppState, PlateItem, is_ai_food};

/// A logged meal is only updated this long after its photo.
const MAX_AGE_SECONDS: i64 = 24 * 60 * 60;

/// Requests sent for one second opinion before giving up.
const MAX_ATTEMPTS: u32 = 3;

/// A second opinion on its way.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Job {
    pub id: i64,
    /// When it was asked for, in seconds since 1970.
    pub asked_at: i64,
    pub provider: Provider,
    pub model: String,
    pub base_url: String,
    /// The photo, as a JPEG data URL.
    pub photo: String,
    /// What the person wrote with it.
    pub note: String,
    pub target: Target,
    /// Requests sent for it so far.
    pub attempts: u32,
}

/// What a second opinion updates.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Target {
    /// The plate with this number, for the AI tab's question with this
    /// count (see `ai_log`).
    Plate { plate: u32, asked: u64 },
    /// A logged meal: its AI foods' entries, as they were logged.
    Logged(Vec<LogEntry>),
}

impl Job {
    fn choice(&self) -> ModelChoice {
        ModelChoice::new(self.provider, &self.model, Some(&self.base_url))
    }
}

/// Second opinions on their way.
static JOBS: GlobalSignal<Vec<Job>> = Signal::global(Vec::new);
/// The ids of jobs whose request is being sent now.
static SENDING: GlobalSignal<Vec<i64>> = Signal::global(Vec::new);

fn now() -> i64 {
    Utc::now().timestamp()
}

/// Saves the jobs for logged meals; the rest end with the app anyway.
fn save(state: AppState) {
    let logged: Vec<Job> = JOBS
        .peek()
        .iter()
        .filter(|j| matches!(j.target, Target::Logged(_)))
        .cloned()
        .collect();
    state.persist.peek().save_second_opinions(&logged);
}

/// Asks `choice` about the photo for the AI tab's question number `asked`
/// on plate `plate`.
pub fn ask(
    state: AppState,
    choice: &ModelChoice,
    plate: u32,
    asked: u64,
    photo: String,
    note: String,
) {
    let mut id = Utc::now().timestamp_millis();
    while SENDING.peek().contains(&id) || JOBS.peek().iter().any(|j| j.id == id) {
        id += 1;
    }
    JOBS.write().push(Job {
        id,
        asked_at: now(),
        provider: choice.provider,
        model: choice.model.clone(),
        base_url: choice.base_url.clone().unwrap_or_default(),
        photo,
        note,
        target: Target::Plate { plate, asked },
        attempts: 0,
    });
    send(state, id);
}

/// Sends the job's request, unless one is being sent already.
fn send(state: AppState, id: i64) {
    let Some(job) = JOBS.peek().iter().find(|j| j.id == id).cloned() else {
        return;
    };
    if SENDING.peek().contains(&id) {
        return;
    }
    SENDING.write().push(id);
    if let Some(j) = JOBS.write().iter_mut().find(|j| j.id == id) {
        j.attempts += 1;
    }
    save(state);
    spawn_forever(async move {
        let photo = crate::components::ai_log::jpeg_bytes(&job.photo);
        let result = ai::estimate_with(&job.choice(), photo, job.note.clone()).await;
        SENDING.write().retain(|s| *s != id);
        arrived(state, id, result);
    });
}

/// Handles a job's answer. The job may have changed while it was asked,
/// such as its plate being logged, so it is looked up again.
fn arrived(state: AppState, id: i64, result: Result<Estimate, ai::Failed>) {
    let Some(job) = JOBS.peek().iter().find(|j| j.id == id).cloned() else {
        return;
    };
    match result {
        Ok(estimate) if !estimate.items.is_empty() => {
            JOBS.write().retain(|j| j.id != id);
            match &job.target {
                Target::Plate { plate, asked } => {
                    crate::components::ai_log::second_answer(state, *plate, *asked, estimate)
                }
                Target::Logged(entries) => update_logged(state, &job, entries, estimate),
            }
        }
        // The key was refused or the account is out of credit: asking
        // again won't help.
        Err(ai::Failed { refused: true, .. }) => {
            crate::components::clear_ai_drafts();
            JOBS.write().clear();
            if let Target::Plate { plate, asked } = job.target {
                crate::components::ai_log::second_failed(plate, asked);
            }
        }
        _ => match job.target {
            // The first answer stands.
            Target::Plate { plate, asked } => {
                JOBS.write().retain(|j| j.id != id);
                crate::components::ai_log::second_failed(plate, asked);
            }
            // Tried again when the app next opens or comes back.
            Target::Logged(_) => {
                if job.attempts >= MAX_ATTEMPTS {
                    JOBS.write().retain(|j| j.id != id);
                }
            }
        },
    }
    save(state);
}

/// The plate numbered `number` was just logged as `logged`. A second
/// opinion still on its way for it now updates the logged meal, if the
/// person left the first answer's foods as they were.
pub fn plate_logged(state: AppState, number: u32, logged: &[LogEntry]) {
    let Some(id) = JOBS
        .peek()
        .iter()
        .find(|j| matches!(j.target, Target::Plate { plate, .. } if plate == number))
        .map(|j| j.id)
    else {
        return;
    };
    let ai_entries: Vec<LogEntry> = logged
        .iter()
        .filter(|e| is_ai_food(e.food_id.as_deref()))
        .cloned()
        .collect();
    let answered = crate::components::ai_log::answer_items(number);
    let untouched = answered.is_some_and(|items| same_foods(&ai_entries, &items));
    if ai_entries.is_empty() || !untouched {
        JOBS.write().retain(|j| j.id != id);
    } else if let Some(job) = JOBS.write().iter_mut().find(|j| j.id == id) {
        job.target = Target::Logged(ai_entries);
    }
    save(state);
}

/// Whether the logged entries are the foods the answer put on the plate,
/// in order: the person changed none of them before logging.
pub fn same_foods(entries: &[LogEntry], items: &[PlateItem]) -> bool {
    entries.len() == items.len()
        && entries.iter().zip(items).all(|(e, i)| {
            e.name == i.name
                && e.amount == i.amount
                && e.nutrients == i.nutrients
                && e.food_id == i.food_id
        })
}

/// Whether every entry of a logged meal is still in the log exactly as it
/// was logged: none edited, moved or deleted.
pub fn untouched(log: &[LogEntry], entries: &[LogEntry]) -> bool {
    !entries.is_empty() && entries.iter().all(|logged| log.iter().any(|e| e == logged))
}

/// Whether a job is still worth sending at `now`: for a logged meal, within
/// a day of its photo, with tries left.
pub fn worth_sending(job: &Job, now: i64) -> bool {
    matches!(job.target, Target::Logged(_))
        && now - job.asked_at < MAX_AGE_SECONDS
        && job.attempts < MAX_ATTEMPTS
}

/// The entries replacing a logged meal's: the second opinion's foods at the
/// same date and hour, under the same meal name.
pub fn replacement(entries: &[LogEntry], items: &[PlateItem]) -> Vec<LogEntry> {
    let Some(first) = entries.first() else {
        return Vec::new();
    };
    items
        .iter()
        .map(|item| LogEntry {
            id: 0,
            date: first.date,
            hour: first.hour,
            name: item.name.clone(),
            amount: item.amount.clone(),
            nutrients: item.nutrients.clone(),
            food_id: item.food_id.clone(),
            meal: first.meal.clone(),
        })
        .collect()
}

fn energy(entries: &[LogEntry]) -> f64 {
    entries
        .iter()
        .map(|e| e.nutrients.get_or_zero(Nutrient::Energy))
        .sum()
}

/// Puts the second opinion's foods in place of a logged meal's, if it is
/// recent and unchanged, and offers to undo it.
fn update_logged(state: AppState, job: &Job, entries: &[LogEntry], estimate: Estimate) {
    if now() - job.asked_at >= MAX_AGE_SECONDS || !untouched(&state.log.peek(), entries) {
        return;
    }
    let items = ai::plate_items(&estimate.items);
    let added = state.replace_entries(
        &entries.iter().map(|e| e.id).collect::<Vec<_>>(),
        replacement(entries, &items),
    );
    let meal = entries
        .first()
        .and_then(|e| e.meal.clone())
        .unwrap_or_else(|| "Your meal".into());
    toast::show(
        format!(
            "{meal} updated by a second opinion: {} → {}.",
            crate::prefs::energy_text(energy(entries)),
            crate::prefs::energy_text(energy(&added)),
        ),
        Some(Undo::Entries {
            remove: added,
            restore: entries.to_vec(),
        }),
    );
    #[cfg(target_os = "android")]
    crate::health::sync(state);
}

/// An old photo must not go to a new service, survive a restore or
/// replace an entry after the user disconnects.
pub(crate) fn clear(state: AppState) {
    crate::components::clear_ai_drafts();
    JOBS.write().clear();
    save(state);
}

/// Sends the saved second opinions for logged meals again, and drops the
/// ones too old, out of tries, or for a setting that's been turned off.
fn resume(state: AppState) {
    let choice = ai::second_choice();
    let now = now();
    JOBS.write().retain(|j| {
        !matches!(j.target, Target::Logged(_))
            || (choice.as_ref() == Some(&j.choice()) && worth_sending(j, now))
    });
    save(state);
    let ids: Vec<i64> = JOBS
        .peek()
        .iter()
        .filter(|j| matches!(j.target, Target::Logged(_)))
        .map(|j| j.id)
        .collect();
    for id in ids {
        send(state, id);
    }
}

/// Loads the second opinions saved when the app was last open and sends
/// them again, now and each time the app comes back to the screen.
pub fn use_second_opinions(state: AppState) {
    use_hook(move || {
        *JOBS.write() = state.persist.peek().load_second_opinions();
        resume(state);
    });
    #[cfg(any(target_os = "android", target_os = "ios"))]
    use_hook(move || {
        spawn(async move {
            let mut shown = document::eval(&format!("{SHOWN} await new Promise(() => {{}});"));
            while shown.recv::<bool>().await.is_ok() {
                resume(state);
            }
        });
    });
}

/// Script that sends `true` each time the app comes back to the screen.
/// MainActivity sends `openmacro-resume` when the app resumes.
#[cfg(target_os = "android")]
const SHOWN: &str = "window.addEventListener('openmacro-resume', () => dioxus.send(true));";

/// Script that sends `true` each time the app comes back to the screen:
/// the web view's page is hidden while the app is in the background.
#[cfg(target_os = "ios")]
const SHOWN: &str = "document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') dioxus.send(true);
});";

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use openmacro_core::nutrients::NutrientProfile;

    use super::*;

    fn entry(id: i64, name: &str, kcal: f64) -> LogEntry {
        LogEntry {
            id,
            date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            hour: 12,
            name: name.into(),
            amount: "100 g".into(),
            nutrients: NutrientProfile::from_macros(kcal, 0.0, 0.0, 0.0),
            food_id: Some(format!("ai:{}", name.to_lowercase())),
            meal: Some("Chicken and rice".into()),
        }
    }

    fn item(name: &str, kcal: f64) -> PlateItem {
        PlateItem {
            name: name.into(),
            amount: "100 g".into(),
            nutrients: NutrientProfile::from_macros(kcal, 0.0, 0.0, 0.0),
            food_id: Some(format!("ai:{}", name.to_lowercase())),
            grams: Some(100.0),
        }
    }

    fn job(target: Target, asked_at: i64, attempts: u32) -> Job {
        Job {
            id: 1,
            asked_at,
            provider: Provider::OpenRouter,
            model: "google/gemini-4-carbon".into(),
            base_url: String::new(),
            photo: "data:image/jpeg;base64,AQID".into(),
            note: String::new(),
            target,
            attempts,
        }
    }

    #[test]
    fn a_meal_logged_as_answered_is_the_same_foods() {
        let items = vec![item("Rice", 200.0), item("Chicken", 250.0)];
        let logged = vec![entry(7, "Rice", 200.0), entry(8, "Chicken", 250.0)];
        assert!(same_foods(&logged, &items));
        // A weight changed before logging.
        let changed = vec![entry(7, "Rice", 150.0), entry(8, "Chicken", 250.0)];
        assert!(!same_foods(&changed, &items));
        // A food taken off.
        assert!(!same_foods(&logged[..1], &items));
    }

    #[test]
    fn only_an_unchanged_logged_meal_is_updated() {
        let logged = vec![entry(7, "Rice", 200.0), entry(8, "Chicken", 250.0)];
        let mut log = vec![entry(3, "Toast", 90.0)];
        log.extend(logged.clone());
        assert!(untouched(&log, &logged));

        let mut edited = log.clone();
        edited[1].amount = "150 g".into();
        assert!(!untouched(&edited, &logged));

        let mut moved = log.clone();
        moved[2].hour = 13;
        assert!(!untouched(&moved, &logged));

        let deleted: Vec<LogEntry> = log.iter().filter(|e| e.id != 8).cloned().collect();
        assert!(!untouched(&deleted, &logged));

        assert!(!untouched(&log, &[]));
    }

    #[test]
    fn saved_second_opinions_expire_and_run_out_of_tries() {
        let logged = Target::Logged(vec![entry(7, "Rice", 200.0)]);
        let asked = 1_000_000;
        assert!(worth_sending(&job(logged.clone(), asked, 1), asked + 60));
        assert!(!worth_sending(
            &job(logged.clone(), asked, 1),
            asked + MAX_AGE_SECONDS
        ));
        assert!(!worth_sending(
            &job(logged, asked, MAX_ATTEMPTS),
            asked + 60
        ));
        // An open plate doesn't outlive the app.
        let plate = Target::Plate { plate: 2, asked: 1 };
        assert!(!worth_sending(&job(plate, asked, 0), asked + 60));
    }

    #[test]
    fn the_update_keeps_the_meals_time_and_name() {
        let logged = vec![entry(7, "Rice", 200.0), entry(8, "Chicken", 250.0)];
        let new = replacement(&logged, &[item("Brown rice", 230.0)]);
        assert_eq!(new.len(), 1);
        assert_eq!(new[0].id, 0);
        assert_eq!((new[0].date, new[0].hour), (logged[0].date, logged[0].hour));
        assert_eq!(new[0].meal.as_deref(), Some("Chicken and rice"));
        assert_eq!(new[0].name, "Brown rice");
        assert!(replacement(&[], &[item("Rice", 1.0)]).is_empty());
        assert_eq!(energy(&logged), 450.0);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn jobs_round_trip_through_json() {
        let saved = vec![job(Target::Logged(vec![entry(7, "Rice", 200.0)]), 5, 1)];
        let text = serde_json::to_string(&saved).unwrap();
        let back: Vec<Job> = serde_json::from_str(&text).unwrap();
        assert_eq!(back, saved);
    }
}
