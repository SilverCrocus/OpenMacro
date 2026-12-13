//! App state: the user's data as plain values, a reactive wrapper around it,
//! and the coaching numbers derived from it.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, Local, NaiveDate, Timelike, Weekday};
use dioxus::prelude::*;
use openmacro_core::bmr::{self, ActivityLevel, BmrEquation, BodyStats, Sex};
use openmacro_core::body::Measurement;
use openmacro_core::checkin::CheckIn;
use openmacro_core::expenditure::{
    self, DayRecord, DayStatus, EstimateStatus, ExpenditureConfig, ExpenditurePoint,
};
use openmacro_core::food::Food;
use openmacro_core::nutrients::{Nutrient, NutrientGoal, NutrientProfile};
use openmacro_core::recipe::{Ingredient, Recipe};
use openmacro_core::targets::{self, CalorieTarget, CoachedProgram, MacroTargets};
use openmacro_core::trend::{self, TrendPoint, TrendSmoothing, WeighIn};

pub use openmacro_core::log::{Goal, LogEntry, Profile, day_totals};

use crate::components::{ai_log, toast};
use crate::feedback::Feedback;
use crate::food_search::FoodRegion;
use crate::persist::Persistence;
use crate::prefs::FoodEntryTab;

fn local_day() -> NaiveDate {
    Local::now().date_naive()
}

static DISPLAY_DAY: GlobalSignal<NaiveDate> = Signal::global(local_day);

/// Date-dependent views and memos (including the coach) need a notification
/// even when no diary data changes. Actions outside a render read the clock
/// directly, including during startup before the first notification.
pub fn today() -> NaiveDate {
    if dioxus::core::ReactiveContext::current().is_some() {
        DISPLAY_DAY()
    } else {
        local_day()
    }
}

/// One timer for the app, stopped while hidden. Compute the next local
/// midnight afresh instead of assuming every day is 24 hours long.
pub fn use_day_change(mut state: AppState) {
    use_hook(move || {
        spawn(async move {
            let mut events = document::eval(
                r#"
                let timer;
                const refresh = () => {
                    clearTimeout(timer);
                    if (document.hidden) return;
                    dioxus.send(true);
                    const now = new Date();
                    const midnight = new Date(now);
                    midnight.setHours(24, 0, 0, 100);
                    timer = setTimeout(refresh, midnight - now);
                };
                document.addEventListener('visibilitychange', refresh);
                window.addEventListener('openmacro-resume', refresh);
                window.addEventListener('pageshow', refresh);
                window.addEventListener('focus', refresh);
                refresh();
                await new Promise(() => {});
                "#,
            );
            while events.recv::<bool>().await.is_ok() {
                let now = local_day();
                let previous = *DISPLAY_DAY.peek();
                if previous != now {
                    // Follow Today unless a diary edit or copy is underway.
                    // Plates keep their own date and hour.
                    if *state.selected_date.peek() == previous
                        && state.editing.peek().is_none()
                        && state.log_action.peek().is_none()
                    {
                        state.selected_date.set(now);
                    }
                    *DISPLAY_DAY.write() = now;
                }
            }
        });
    });
}

pub fn current_hour() -> u32 {
    Local::now().hour()
}

/// 0 = Monday.
pub fn weekday_index(date: NaiveDate) -> usize {
    date.weekday().num_days_from_monday() as usize
}

pub fn week_start(date: NaiveDate) -> NaiveDate {
    date - Duration::days(weekday_index(date) as i64)
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlateItem {
    pub name: String,
    pub amount: String,
    pub nutrients: NutrientProfile,
    /// Stable id of the food, so the log can offer it again later.
    pub food_id: Option<String>,
    /// Weight, when known (not for quick adds); used to weigh recipes.
    pub grams: Option<f64>,
}

impl From<Ingredient> for PlateItem {
    fn from(item: Ingredient) -> Self {
        Self {
            name: item.name,
            amount: item.amount,
            nutrients: item.nutrients,
            food_id: item.food_id,
            grams: item.grams,
        }
    }
}

/// Use the logged nutrients even if the food has since been edited or removed.
/// Quick adds and unweighed menu items have no grams to carry over.
fn logged_ingredient(entry: &LogEntry) -> Ingredient {
    Ingredient {
        name: entry.name.clone(),
        amount: entry.amount.clone(),
        nutrients: entry.nutrients.clone(),
        food_id: entry.food_id.clone(),
        grams: crate::food_search::grams_in(&entry.amount).filter(|g| g.is_finite()),
    }
}

fn meal_recipe(name: &str, entries: &[LogEntry]) -> Option<Recipe> {
    let name = name.trim();
    if name.is_empty() || entries.is_empty() {
        return None;
    }
    Some(Recipe {
        name: name.to_string(),
        servings: 1.0,
        cooked_grams: None,
        ingredients: entries.iter().map(logged_ingredient).collect(),
    })
}

/// Keep the original portions and named groups. Insertion assigns the new ids.
fn copies_for(entries: &[LogEntry], date: NaiveDate, hour: Option<u32>) -> Vec<LogEntry> {
    entries
        .iter()
        .map(|entry| LogEntry {
            id: 0,
            date,
            hour: hour.unwrap_or(entry.hour),
            ..entry.clone()
        })
        .collect()
}

/// A second opinion may have replaced the meal while the sheet was open.
/// Find every original before changing any of them, including on Undo.
fn move_in_log(
    log: &mut [LogEntry],
    entries: &[LogEntry],
    date: NaiveDate,
    hour: u32,
) -> Option<Vec<LogEntry>> {
    let first = entries.first()?;
    if hour >= 24 || (date, hour) == (first.date, first.hour) {
        return None;
    }
    let positions = entries
        .iter()
        .map(|entry| log.iter().position(|e| e == entry))
        .collect::<Option<Vec<_>>>()?;
    let mut moved = Vec::with_capacity(entries.len());
    for i in positions {
        log[i].date = date;
        log[i].hour = hour;
        moved.push(log[i].clone());
    }
    Some(moved)
}

/// The editable inputs that travel with a paused plate for this app session.
/// Preserve decimal text exactly, including a partially typed amount.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlateDraft {
    pub tab: FoodEntryTab,
    pub query: String,
    pub quick: [String; 6],
}

/// Foods staged for logging together at one date and hour.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    pub open: bool,
    /// One opening of the logger can go straight to a particular tool.
    pub start_tab: Option<FoodEntryTab>,
    pub paused: Option<PlateDraft>,
    /// An explicit hour tapped in Log while a different plate is waiting.
    pub requested: Option<(NaiveDate, u32)>,
    pub date: NaiveDate,
    pub hour: u32,
    pub items: Vec<PlateItem>,
    /// The meal's name when AI logging filled the plate; what's logged
    /// with it shows as one row.
    pub meal: Option<String>,
    /// Counts up each time a plate is logged or discarded, so AI logging
    /// started for one plate isn't carried over to the next.
    pub number: u32,
}

impl Plate {
    pub fn closed(date: NaiveDate) -> Self {
        Self {
            open: false,
            start_tab: None,
            paused: None,
            requested: None,
            date,
            hour: 8,
            items: Vec::new(),
            meal: None,
            number: 0,
        }
    }

    pub fn has_draft(&self) -> bool {
        !self.items.is_empty() || self.paused.is_some()
    }

    fn open_for(&mut self, date: NaiveDate, hour: u32, specific_hour: bool) {
        self.open = true;
        self.start_tab = None;
        self.requested = None;
        if !self.has_draft() {
            self.date = date;
            self.hour = hour;
        } else if specific_hour && (date, hour) != (self.date, self.hour) {
            self.requested = Some((date, hour));
        }
    }

    fn finish(&mut self) {
        self.open = false;
        self.paused = None;
        self.requested = None;
        self.number = self.number.wrapping_add(1);
    }

    pub fn totals(&self) -> NutrientProfile {
        self.items.iter().map(|i| &i.nutrients).sum()
    }

    fn append_meal(&mut self, entries: &[LogEntry], reserved_ids: &[String]) {
        if self.items.is_empty() {
            self.meal = entries.first().and_then(|e| e.meal.clone());
        }
        let start = self.items.len();
        self.items
            .extend(entries.iter().map(logged_ingredient).map(PlateItem::from));
        ai_log::own_ids(&mut self.items[start..], reserved_ids);
    }
}

/// Starting profile for a new account until the user edits it under More.
pub fn default_profile() -> Profile {
    Profile {
        stats: BodyStats {
            sex: Sex::Male,
            age_years: 30.0,
            height_cm: 175.0,
            weight_kg: 75.0,
            body_fat_fraction: None,
        },
        activity: ActivityLevel::Moderate,
        equation: BmrEquation::MifflinStJeor,
    }
}

/// Everything the user owns, as plain values.
#[derive(Debug, Clone, PartialEq)]
pub struct Data {
    pub log: Vec<LogEntry>,
    pub weigh_ins: Vec<WeighIn>,
    pub day_status: BTreeMap<NaiveDate, DayStatus>,
    pub profile: Profile,
    pub goal: Goal,
    pub program: CoachedProgram,
    /// Completed check-ins, oldest first.
    pub check_ins: Vec<CheckIn>,
    /// Targets the user set themselves (the manual program), used every
    /// day instead of the coached ones.
    pub manual_targets: Option<MacroTargets>,
    pub coach_settings: CoachSettings,
}

/// How the estimates behave.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
pub struct CoachSettings {
    /// How quickly the weight trend follows the scale.
    pub smoothing: TrendSmoothing,
    /// Plan with this expenditure instead of the adaptive estimate.
    pub fixed_expenditure_kcal: Option<f64>,
    /// Daily water goal in millilitres; `None` means the default.
    pub water_goal_ml: Option<f64>,
    /// The user's own nutrient goals, by nutrient key, replacing the
    /// standard ones.
    pub nutrient_goals: BTreeMap<String, NutrientGoal>,
}

impl Data {
    /// A fresh account: no history, default goal and program.
    pub fn empty(profile: Profile) -> Self {
        Self {
            log: Vec::new(),
            weigh_ins: Vec::new(),
            day_status: BTreeMap::new(),
            goal: Goal {
                goal_weight_kg: profile.stats.weight_kg,
                rate_pct_per_week: 0.0,
            },
            profile,
            program: CoachedProgram {
                diet: Default::default(),
                protein: Default::default(),
                floor: Default::default(),
                distribution: Default::default(),
            },
            check_ins: Vec::new(),
            manual_targets: None,
            coach_settings: CoachSettings::default(),
        }
    }
}

/// Expenditure, trend and targets derived from [`Data`].
///
/// A check-in locks the expenditure estimate and trend weight that targets
/// are based on, so targets don't drift day to day. Goal and program changes
/// still apply straight away, using those locked values.
#[derive(Debug, Clone, PartialEq)]
pub struct CoachSnapshot {
    pub prior_kcal: f64,
    pub expenditure: Vec<ExpenditurePoint>,
    pub trend: Vec<TrendPoint>,
    /// Active targets: from the last check-in's basis, or live before the first.
    pub average_target: CalorieTarget,
    /// Monday through Sunday.
    pub week: [MacroTargets; 7],
    /// What a check-in today would set.
    pub live_target: CalorieTarget,
    pub live_week: [MacroTargets; 7],
    pub last_check_in: Option<CheckIn>,
}

impl CoachSnapshot {
    pub fn compute(data: &Data, today: NaiveDate) -> Self {
        let profile = &data.profile;
        let prior_kcal =
            bmr::initial_expenditure(&profile.stats, profile.equation, profile.activity);
        let expenditure = expenditure::estimate(
            &day_records(data, today),
            prior_kcal,
            &ExpenditureConfig::default(),
        );
        let settings = &data.coach_settings;
        let trend = trend::ema_trend(&data.weigh_ins, settings.smoothing.alpha(), today);

        // A fixed expenditure replaces the estimate (and any check-in's) for targets.
        let fixed = settings.fixed_expenditure_kcal;
        let live_kcal = fixed.unwrap_or_else(|| expenditure.last().map_or(prior_kcal, |e| e.kcal));
        let live_weight = trend.last().map_or(profile.stats.weight_kg, |t| t.trend_kg);
        let last_check_in = data
            .check_ins
            .iter()
            .filter(|c| c.date <= today)
            .max_by_key(|c| c.date)
            .cloned();
        let (kcal, weight) = match &last_check_in {
            Some(c) => (
                fixed.unwrap_or(c.expenditure_kcal),
                c.trend_kg.unwrap_or(live_weight),
            ),
            None => (live_kcal, live_weight),
        };
        // Maintaining corrects towards the goal weight from outside its band.
        let rate = data.goal.effective_rate(weight);
        let live_rate = data.goal.effective_rate(live_weight);
        let floor = data.program.floor;
        let (average_target, week, live_target, live_week) = match data.manual_targets {
            // A manual program sets the same targets every day; check-ins
            // don't change them.
            Some(manual) => {
                let target = CalorieTarget {
                    kcal: manual.kcal,
                    limited_by_floor: false,
                };
                (target, [manual; 7], target, [manual; 7])
            }
            None => (
                targets::average_daily_target(kcal, weight, rate, floor),
                targets::weekly_plan(&data.program, kcal, weight, rate),
                targets::average_daily_target(live_kcal, live_weight, live_rate, floor),
                targets::weekly_plan(&data.program, live_kcal, live_weight, live_rate),
            ),
        };
        Self {
            prior_kcal,
            average_target,
            week,
            live_target,
            live_week,
            last_check_in,
            expenditure,
            trend,
        }
    }

    pub fn expenditure_kcal(&self) -> f64 {
        self.expenditure.last().map_or(self.prior_kcal, |e| e.kcal)
    }

    pub fn expenditure_status(&self) -> EstimateStatus {
        self.expenditure
            .last()
            .map_or(EstimateStatus::Initial, |e| e.status)
    }

    pub fn trend_kg(&self) -> Option<f64> {
        self.trend.last().map(|t| t.trend_kg)
    }

    pub fn target_for(&self, date: NaiveDate) -> MacroTargets {
        self.week[weekday_index(date)]
    }
}

/// The targets in force on `date`: from the check-in active then, or the
/// current targets from the latest check-in onwards. None before the first.
pub fn target_on(
    date: NaiveDate,
    check_ins: &[CheckIn],
    coach: &CoachSnapshot,
) -> Option<MacroTargets> {
    let active = check_ins
        .iter()
        .filter(|c| c.date <= date)
        .max_by_key(|c| c.date)?;
    if coach.last_check_in.as_ref() == Some(active) {
        Some(coach.target_for(date))
    } else {
        active.week.get(weekday_index(date)).copied()
    }
}

/// One record per day through today. Today's intake is left out because the
/// day is still in progress, but today's weigh-in counts.
fn day_records(data: &Data, today: NaiveDate) -> Vec<DayRecord> {
    let mut intake: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for e in &data.log {
        *intake.entry(e.date).or_default() += e.nutrients.get_or_zero(Nutrient::Energy);
    }
    let weights = trend::daily_weights(&data.weigh_ins);
    let Some(first) = intake.keys().chain(weights.keys()).min().copied() else {
        return Vec::new();
    };
    first
        .iter_days()
        .take_while(|d| *d <= today)
        .map(|date| DayRecord {
            date,
            // Days with no energy logged (nothing, or only water) count as
            // unlogged; a real fast is marked with the Fasted status.
            intake_kcal: if date == today {
                None
            } else {
                intake.get(&date).copied().filter(|kcal| *kcal > 0.0)
            },
            status: data.day_status.get(&date).copied().unwrap_or_default(),
            weight_kg: weights.get(&date).copied(),
        })
        .collect()
}

/// Whether a food id is one AI logging made up from a model's estimate.
pub fn is_ai_food(food_id: Option<&str>) -> bool {
    food_id.is_some_and(|id| id.starts_with("ai:"))
}

/// The food id of water logged from the water tile.
pub const WATER_ID: &str = "water";
/// The daily water goal when the user hasn't set one.
pub const DEFAULT_WATER_GOAL_ML: f64 = 2000.0;

/// A single row (one food or a named meal), or an existing bulk copy shortcut.
#[derive(Debug, Clone, PartialEq)]
pub enum LogAction {
    Selected(Vec<LogEntry>),
    CopyHour(Vec<LogEntry>),
    CopyDay(Vec<LogEntry>),
}

/// Everything saved on the device, read in one go.
struct Saved {
    data: Data,
    new_install: bool,
    region: FoodRegion,
    custom_foods: Vec<Food>,
    favorites: Vec<Food>,
    check_in_day: Weekday,
    recipes: BTreeMap<String, Recipe>,
    measurements: Vec<Measurement>,
}

impl Saved {
    fn read(persist: &Persistence) -> Self {
        let existing = persist.load();
        Self {
            new_install: existing.is_none()
                && (cfg!(target_arch = "wasm32") || persist.location().is_some()),
            data: existing.unwrap_or_else(|| Data::empty(default_profile())),
            region: persist
                .load_region()
                .and_then(|code| FoodRegion::from_code(&code))
                .unwrap_or_default(),
            custom_foods: persist.custom_foods(),
            favorites: persist.favorites(),
            check_in_day: persist
                .load_check_in_day()
                .and_then(|day| day.parse().ok())
                .unwrap_or(Weekday::Mon),
            recipes: persist.recipes().into_iter().collect(),
            measurements: persist.measurements(),
        }
    }
}

/// Reactive handles to the user's data, shared through context. Changes to
/// the log, weigh-ins and day status are written through to the device
/// immediately; profile, goal and program are saved by an effect in `App`.
#[derive(Clone, Copy)]
pub struct AppState {
    pub new_install: bool,
    pub log: Signal<Vec<LogEntry>>,
    pub weigh_ins: Signal<Vec<WeighIn>>,
    pub day_status: Signal<BTreeMap<NaiveDate, DayStatus>>,
    pub profile: Signal<Profile>,
    pub goal: Signal<Goal>,
    pub program: Signal<CoachedProgram>,
    pub plate: Signal<Plate>,
    pub selected_date: Signal<NaiveDate>,
    pub persist: Signal<Persistence>,
    /// Which country's products and spellings search prefers.
    pub region: Signal<FoodRegion>,
    /// Foods the user created, newest first.
    pub custom_foods: Signal<Vec<Food>>,
    /// Starred foods, most recent first.
    pub favorites: Signal<Vec<Food>>,
    pub check_ins: Signal<Vec<CheckIn>>,
    /// Set when the user runs a manual program.
    pub manual_targets: Signal<Option<MacroTargets>>,
    pub coach_settings: Signal<CoachSettings>,
    /// Weekday the weekly check-in falls on.
    pub check_in_day: Signal<Weekday>,
    /// Whether the check-in flow is showing.
    pub check_in_open: Signal<bool>,
    /// The logged entry being edited, if any.
    pub editing: Signal<Option<LogEntry>>,
    /// Body measurements, oldest first.
    pub measurements: Signal<Vec<Measurement>>,
    pub log_action: Signal<Option<LogAction>>,
    /// A snapshot for a single paste, kept only in this diary session.
    pub clipboard: Signal<Vec<LogEntry>>,
    /// Recipes' ingredients, by food id.
    pub recipes: Signal<BTreeMap<String, Recipe>>,
    /// The recipe whose ingredients are on the plate for editing, if any.
    pub recipe_edit: Signal<Option<String>>,
    /// Ids for entries when nothing is saved (web preview).
    next_id: Signal<i64>,
}

fn next_id_after(log: &[LogEntry]) -> i64 {
    log.iter().map(|e| e.id).max().unwrap_or(0) + 1
}

impl AppState {
    /// Opens the device database and loads saved data; a first launch starts empty.
    pub fn load() -> Self {
        let persist = Persistence::open();
        let Saved {
            data,
            new_install,
            region,
            custom_foods,
            favorites,
            check_in_day,
            recipes,
            measurements,
        } = Saved::read(&persist);
        // Initial values only. Subscribing the app root here would also
        // re-render static document metadata at every date change.
        let date = local_day();
        Self {
            new_install,
            region: Signal::new(region),
            custom_foods: Signal::new(custom_foods),
            favorites: Signal::new(favorites),
            check_ins: Signal::new(data.check_ins.clone()),
            manual_targets: Signal::new(data.manual_targets),
            coach_settings: Signal::new(data.coach_settings),
            check_in_day: Signal::new(check_in_day),
            check_in_open: Signal::new(false),
            editing: Signal::new(None),
            log_action: Signal::new(None),
            clipboard: Signal::new(Vec::new()),
            measurements: Signal::new(measurements),
            recipes: Signal::new(recipes),
            recipe_edit: Signal::new(None),
            next_id: Signal::new(next_id_after(&data.log)),
            log: Signal::new(data.log),
            weigh_ins: Signal::new(data.weigh_ins),
            day_status: Signal::new(data.day_status),
            profile: Signal::new(data.profile),
            goal: Signal::new(data.goal),
            program: Signal::new(data.program),
            plate: Signal::new(Plate::closed(date)),
            selected_date: Signal::new(date),
            persist: Signal::new(persist),
        }
    }

    /// Re-reads everything from the device, e.g. after restoring a backup.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn reload(mut self) {
        crate::components::toast::clear();
        crate::second_opinion::clear(self);
        let saved = Saved::read(&self.persist.peek());
        self.next_id.set(next_id_after(&saved.data.log));
        self.log.set(saved.data.log);
        self.weigh_ins.set(saved.data.weigh_ins);
        self.day_status.set(saved.data.day_status);
        self.profile.set(saved.data.profile);
        self.goal.set(saved.data.goal);
        self.program.set(saved.data.program);
        self.check_ins.set(saved.data.check_ins);
        self.manual_targets.set(saved.data.manual_targets);
        self.coach_settings.set(saved.data.coach_settings);
        self.region.set(saved.region);
        self.custom_foods.set(saved.custom_foods);
        self.favorites.set(saved.favorites);
        self.check_in_day.set(saved.check_in_day);
        self.recipes.set(saved.recipes);
        self.measurements.set(saved.measurements);
        if let Some(prefs) = self.persist.peek().load_prefs() {
            *crate::prefs::PREFS.write() = prefs;
        }
        // Never put a restored account back into first-run setup.
        crate::prefs::PREFS.write().setup = crate::prefs::Setup::Finished;
        // Whether Health Connect is on stays as it was on this phone; the
        // restored days are written to it again.
        crate::health::SETTINGS.write().written.clear();
        self.recipe_edit.set(None);
        self.check_in_open.set(false);
        self.editing.set(None);
        self.log_action.set(None);
        self.clipboard.set(Vec::new());
        self.plate.set(Plate::closed(today()));
        self.selected_date.set(today());
    }

    pub fn data(&self) -> Data {
        Data {
            log: self.log.read().clone(),
            weigh_ins: self.weigh_ins.read().clone(),
            day_status: self.day_status.read().clone(),
            profile: *self.profile.read(),
            goal: *self.goal.read(),
            program: self.program.read().clone(),
            check_ins: self.check_ins.read().clone(),
            manual_targets: *self.manual_targets.read(),
            coach_settings: self.coach_settings.read().clone(),
        }
    }

    /// True when the account has no history at all.
    pub fn is_empty(&self) -> bool {
        self.log.read().is_empty() && self.weigh_ins.read().is_empty()
    }

    /// Setup can replace only an untouched starting profile. In particular,
    /// a manual plan can exist long before the first food or weight log.
    pub fn can_start_setup(&self) -> bool {
        let defaults = Data::empty(default_profile());
        self.is_empty()
            && self.day_status.read().is_empty()
            && self.measurements.read().is_empty()
            && self.check_ins.read().is_empty()
            && self.manual_targets.read().is_none()
            && self.profile.read().eq(&defaults.profile)
            && self.goal.read().eq(&defaults.goal)
            && self.program.read().eq(&defaults.program)
            && self.coach_settings.read().eq(&defaults.coach_settings)
            && self.custom_foods.read().is_empty()
            && self.recipes.read().is_empty()
            && self.favorites.read().is_empty()
            && self.plate.read().items.is_empty()
    }

    /// Replaces everything, e.g. to load demo data or clear the account.
    pub fn replace_data(mut self, mut data: Data) {
        crate::components::toast::clear();
        crate::second_opinion::clear(self);
        self.log_action.set(None);
        self.clipboard.set(Vec::new());
        if let Some(saved) = self.persist.write().replace_history(&data) {
            data.log = saved;
        }
        self.next_id.set(next_id_after(&data.log));
        self.log.set(data.log);
        self.weigh_ins.set(data.weigh_ins);
        self.day_status.set(data.day_status);
        self.profile.set(data.profile);
        self.goal.set(data.goal);
        self.program.set(data.program);
        self.check_ins.set(data.check_ins);
        // Measurements are history too.
        self.measurements.set(Vec::new());
        self.plate.set(Plate::closed(today()));
        self.selected_date.set(today());
    }

    pub fn open_plate(mut self, date: NaiveDate, hour: u32) {
        self.plate.write().open_for(date, hour, false);
    }

    pub fn open_hour(mut self, date: NaiveDate, hour: u32) {
        self.plate.write().open_for(date, hour, true);
    }

    /// The dashboard shortcut reuses the saved area and filters. Keep the
    /// original date and time if the sheet already holds an unfinished meal.
    pub fn open_nearby(mut self, date: NaiveDate, hour: u32) {
        let mut plate = self.plate.write();
        plate.open_for(date, hour, false);
        plate.start_tab = Some(FoodEntryTab::EatOut);
        let mut near = crate::places::NEAR_ME.write();
        near.open = true;
        near.place = None;
    }

    /// Hides the logging sheet but keeps what's on the plate for later.
    pub fn hide_plate(mut self, draft: Option<PlateDraft>) {
        let mut plate = self.plate.write();
        plate.open = false;
        plate.requested = None;
        plate.paused = draft;
    }

    pub fn close_plate(mut self) {
        let mut plate = self.plate.write();
        plate.finish();
        plate.items.clear();
        plate.meal = None;
        self.recipe_edit.set(None);
    }

    pub fn add_to_plate(mut self, mut item: PlateItem) {
        if is_ai_food(item.food_id.as_deref()) {
            let reserved = ai_log::reserved_ids(self.plate.peek().number);
            ai_log::own_ids(std::slice::from_mut(&mut item), &reserved);
        }
        self.plate.write().items.push(item);
    }

    pub fn replace_plate_item(mut self, index: usize, item: PlateItem) {
        if let Some(slot) = self.plate.write().items.get_mut(index) {
            *slot = item;
        }
    }

    pub fn remove_from_plate(mut self, index: usize) {
        let mut plate = self.plate.write();
        if index < plate.items.len() {
            plate.items.remove(index);
        }
    }

    /// Moves everything on the plate into the log at the plate's date and hour.
    pub fn log_plate(self) {
        let logged = self.commit_plate();
        if !logged.is_empty() {
            let name = if logged.len() == 1 {
                logged[0].name.clone()
            } else {
                format!("{} foods", logged.len())
            };
            Self::show_logged(&name, logged);
        }
    }

    /// A one-tap serving can be undone without affecting an earlier entry.
    /// A plate with other food on it always stays in the review flow.
    pub fn log_serving(self, item: PlateItem) {
        // A second tap can arrive before the sheet disappears.
        if !self.plate.peek().open {
            return;
        }
        if !self.plate.peek().items.is_empty() || self.recipe_edit.peek().is_some() {
            self.add_to_plate(item);
            return;
        }
        let name = item.name.clone();
        self.add_to_plate(item);
        Self::show_logged(&name, self.commit_plate());
    }

    /// Append an earlier meal for review without replacing a draft or its name.
    pub fn stage_meal(mut self, entries: &[LogEntry]) {
        if entries.is_empty() || !self.plate.peek().open {
            return;
        }
        let reserved = ai_log::reserved_ids(self.plate.peek().number);
        self.plate.write().append_meal(entries, &reserved);
    }

    /// Repeat the original entries at the selected time as one undoable action.
    /// Existing plates and recipe edits always stay in the review flow.
    pub fn repeat_meal(mut self, entries: &[LogEntry]) {
        if entries.is_empty() || !self.plate.peek().open {
            return;
        }
        if !self.plate.peek().items.is_empty() || self.recipe_edit.peek().is_some() {
            self.stage_meal(entries);
            return;
        }
        let (date, hour) = {
            let plate = self.plate.peek();
            (plate.date, plate.hour)
        };
        let logged = self.insert_entries(copies_for(entries, date, Some(hour)));
        self.close_plate();
        self.selected_date.set(date);
        crate::components::celebrate::plate_logged();
        Self::show_logged("meal", logged);
    }

    pub fn meal_name_taken(&self, name: &str) -> bool {
        let name = name.trim();
        self.custom_foods
            .read()
            .iter()
            .any(|food| food.name.trim().eq_ignore_ascii_case(name))
    }

    /// Save a complete meal as one serving without touching the current plate.
    pub fn save_meal(self, name: &str, entries: &[LogEntry]) -> Option<Food> {
        // Recheck at the point of saving in case two taps preceded the redraw.
        if self.meal_name_taken(name) {
            return None;
        }
        let recipe = meal_recipe(name, entries)?;
        let food = self.add_recipe(&recipe);
        self.set_favorite(&food, true);
        Feedback::Success.play();
        Some(food)
    }

    fn show_logged(name: &str, logged: Vec<LogEntry>) {
        Self::show_change(format!("Logged {name}"), logged);
    }

    fn show_change(action: String, logged: Vec<LogEntry>) {
        let Some(first) = logged.first() else { return };
        let date = first.date.format("%a %-d %b");
        Feedback::Success.play();
        crate::components::toast::show(
            format!("{action} · {date}"),
            Some(crate::components::toast::Undo::Entries {
                remove: logged,
                restore: Vec::new(),
            }),
        );
    }

    fn commit_plate(mut self) -> Vec<LogEntry> {
        // A delayed camera or shortcut action must never log recipe ingredients.
        if self.recipe_edit.peek().is_some() {
            return Vec::new();
        }
        let (number, date, hour, items, meal) = {
            let mut plate = self.plate.write();
            if !plate.open || plate.items.is_empty() {
                return Vec::new();
            }
            let number = plate.number;
            plate.finish();
            let meal = plate.meal.take();
            (
                number,
                plate.date,
                plate.hour,
                std::mem::take(&mut plate.items),
                meal,
            )
        };
        // A meal named by AI logging, if any of its foods are still there.
        let meal = meal.filter(|_| items.iter().any(|i| is_ai_food(i.food_id.as_deref())));
        let entries = items
            .into_iter()
            .map(|item| LogEntry {
                id: 0,
                date,
                hour,
                name: item.name,
                amount: item.amount,
                nutrients: item.nutrients,
                food_id: item.food_id,
                meal: meal.clone(),
            })
            .collect();
        let logged = self.insert_entries(entries);
        crate::components::celebrate::plate_logged();
        self.selected_date.set(date);
        // A second opinion still on its way now updates the logged meal.
        crate::second_opinion::plate_logged(self, number, &logged);
        logged
    }

    /// Replaces the logged entries with ids in `remove` by `add`, such as a
    /// meal's foods by a second opinion's, and returns the new entries.
    pub fn replace_entries(mut self, remove: &[i64], add: Vec<LogEntry>) -> Vec<LogEntry> {
        for id in remove {
            self.persist.read().delete_entry(*id);
        }
        self.log.write().retain(|e| !remove.contains(&e.id));
        self.insert_entries(add)
    }

    /// Consume the selection once, even if two taps arrive before the redraw.
    pub fn copy_selection(mut self) {
        if let Some(LogAction::Selected(entries)) = self.log_action.write().take() {
            self.clipboard.set(entries);
            Feedback::Selection.play();
        }
    }

    pub fn paste(mut self, date: NaiveDate, hour: u32) {
        let entries = std::mem::take(&mut *self.clipboard.write());
        self.copy_entries(&entries, date, Some(hour), "Pasted");
    }

    fn copy_entries(
        mut self,
        entries: &[LogEntry],
        date: NaiveDate,
        hour: Option<u32>,
        action: &str,
    ) {
        if entries.is_empty() {
            return;
        }
        let copied = self.insert_entries(copies_for(entries, date, hour));
        let count = copied.len();
        let noun = if count == 1 { "item" } else { "items" };
        Self::show_change(format!("{action} {count} {noun}"), copied);
        self.selected_date.set(date);
    }

    pub fn apply_log_action(mut self, date: NaiveDate, hour: u32) {
        let action = self.log_action.write().take();
        match action {
            Some(LogAction::CopyDay(entries)) => self.copy_entries(&entries, date, None, "Copied"),
            Some(LogAction::CopyHour(entries)) => {
                self.copy_entries(&entries, date, Some(hour), "Copied")
            }
            Some(LogAction::Selected(entries)) => {
                let Some(source) = entries.first() else {
                    return;
                };
                let Some(moved) = self.move_entries(&entries, date, hour) else {
                    crate::components::toast::show(
                        "The log changed. Nothing was moved.".into(),
                        None,
                    );
                    return;
                };
                Feedback::Success.play();
                crate::components::toast::show(
                    format!(
                        "Moved to {} · {}",
                        date.format("%a %-d %b"),
                        crate::components::hour_label(hour)
                    ),
                    Some(crate::components::toast::Undo::Move {
                        moved,
                        date: source.date,
                        hour: source.hour,
                    }),
                );
            }
            None => {}
        }
    }

    /// Move in place so the original IDs, servings and nutrient snapshots survive.
    pub fn move_entries(
        mut self,
        entries: &[LogEntry],
        date: NaiveDate,
        hour: u32,
    ) -> Option<Vec<LogEntry>> {
        let moved = move_in_log(&mut self.log.write(), entries, date, hour)?;
        for entry in &moved {
            self.persist.read().update_entry(entry);
        }
        self.selected_date.set(date);
        Some(moved)
    }

    /// Saves new entries, giving each its id, and adds them to the log.
    /// Returns them with their ids.
    fn insert_entries(mut self, mut entries: Vec<LogEntry>) -> Vec<LogEntry> {
        for entry in &mut entries {
            entry.id = match self.persist.read().insert_entry(entry) {
                Some(id) => id,
                None => {
                    let id = *self.next_id.peek();
                    self.next_id.set(id + 1);
                    id
                }
            };
        }
        self.log.write().extend(entries.iter().cloned());
        entries
    }

    /// Saves a food the user created and returns it with its id.
    pub fn add_custom_food(mut self, mut food: Food) -> Food {
        food.id = self
            .persist
            .read()
            .insert_custom_food(&food)
            .unwrap_or_else(|| {
                let n = *self.next_id.peek();
                self.next_id.set(n + 1);
                format!("custom:{n}")
            });
        self.custom_foods.write().insert(0, food.clone());
        food
    }

    /// Logs a drink of water at the chosen hour, as a zero-energy entry with the Water nutrient.
    pub fn log_water(self, date: NaiveDate, hour: u32, ml: u16) {
        let entry = LogEntry {
            id: 0,
            date,
            hour,
            name: "Water".into(),
            amount: format!("{ml} ml"),
            nutrients: NutrientProfile::new()
                .with(Nutrient::Energy, 0.0)
                .with(Nutrient::Water, f64::from(ml)),
            food_id: Some(WATER_ID.into()),
            meal: None,
        };
        let logged = self.insert_entries(vec![entry]);
        Self::show_logged(&format!("{ml} ml water"), logged);
    }

    /// Saves a recipe; it becomes a food in the Library and search.
    pub fn add_recipe(mut self, recipe: &Recipe) -> Food {
        let id = self
            .persist
            .read()
            .insert_recipe(recipe)
            .unwrap_or_else(|| {
                let n = *self.next_id.peek();
                self.next_id.set(n + 1);
                format!("custom:{n}")
            });
        let food = recipe.to_food(id.clone());
        self.recipes.write().insert(id, recipe.clone());
        self.custom_foods.write().insert(0, food.clone());
        food
    }

    /// Saves changes to a custom food (its id says which).
    pub fn update_custom_food(self, food: Food) {
        self.persist.read().update_custom_food(&food);
        self.replace_food(food);
    }

    /// Saves changes to a recipe and returns the food made from it.
    pub fn update_recipe(mut self, id: &str, recipe: &Recipe) -> Food {
        self.persist.read().update_recipe(id, recipe);
        self.recipes.write().insert(id.to_string(), recipe.clone());
        let food = recipe.to_food(id);
        self.replace_food(food.clone());
        food
    }

    /// Swaps an edited food into the Library and favorites.
    fn replace_food(mut self, food: Food) {
        if let Some(slot) = self
            .custom_foods
            .write()
            .iter_mut()
            .find(|f| f.id == food.id)
        {
            *slot = food.clone();
        }
        if self.is_favorite(&food.id) {
            self.persist.read().set_favorite(&food, true);
            if let Some(slot) = self.favorites.write().iter_mut().find(|f| f.id == food.id) {
                *slot = food;
            }
        }
    }

    /// Puts a recipe's ingredients on the plate to change them.
    pub fn edit_recipe(mut self, id: &str) {
        if !self.plate.peek().items.is_empty() || self.recipe_edit.peek().is_some() {
            return;
        }
        let Some(recipe) = self.recipes.read().get(id).cloned() else {
            return;
        };
        let items = recipe
            .ingredients
            .into_iter()
            .map(PlateItem::from)
            .collect();
        self.set_plate_items(items);
        self.recipe_edit.set(Some(id.to_string()));
    }

    /// Replaces everything on the plate with one item.
    pub fn set_plate_items(mut self, items: Vec<PlateItem>) {
        self.plate.write().items = items;
    }

    /// Records a completed check-in; its targets become the active ones.
    /// Saves a check-in. The check-in sheet stays open to show that it's done.
    pub fn add_check_in(mut self, check_in: CheckIn) {
        self.persist.read().insert_check_in(&check_in);
        self.check_ins.write().push(check_in);
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.read().iter().any(|f| f.id == id)
    }

    /// Stars or unstars a food.
    pub fn toggle_favorite(self, food: &Food) {
        self.set_favorite(food, !self.is_favorite(&food.id));
        Feedback::Selection.play();
    }

    fn set_favorite(mut self, food: &Food, starred: bool) {
        self.persist.read().set_favorite(food, starred);
        let mut favorites = self.favorites.write();
        favorites.retain(|f| f.id != food.id);
        if starred {
            favorites.insert(0, food.clone());
        }
    }

    pub fn delete_custom_food(mut self, id: &str) {
        let favorite = self.favorites.peek().iter().find(|f| f.id == id).cloned();
        if let Some(food) = favorite {
            self.set_favorite(&food, false);
        }
        self.persist.read().delete_custom_food(id);
        self.recipes.write().remove(id);
        self.custom_foods.write().retain(|f| f.id != id);
    }

    /// Replaces a logged entry's amount, nutrients and hour.
    pub fn update_entry(mut self, id: i64, hour: u32, item: PlateItem) {
        let Some(before) = self.editing.peek().clone().filter(|e| e.id == id) else {
            return;
        };
        self.editing.set(None);
        let after = LogEntry {
            hour,
            name: item.name,
            amount: item.amount,
            nutrients: item.nutrients,
            food_id: item.food_id,
            ..before.clone()
        };
        if before == after {
            return;
        }
        if !self.save_edit(&before, &after) {
            toast::show(
                "Couldn't save the edit. Check the log and try again.".into(),
                None,
            );
            return;
        }
        Feedback::Success.play();
        toast::show(
            format!("Updated {}", after.name),
            Some(toast::Undo::Edit {
                before: Box::new(before),
                after: Box::new(after),
            }),
        );
    }

    /// A second opinion can arrive while the editor or the Undo message is open.
    pub fn save_edit(mut self, before: &LogEntry, after: &LogEntry) -> bool {
        let mut log = self.log.write();
        let Some(slot) = log.iter_mut().find(|e| *e == before) else {
            return false;
        };
        if after.id != before.id || !self.persist.read().update_entry(after) {
            return false;
        }
        *slot = after.clone();
        true
    }

    pub fn delete_entries(mut self, entries: &[LogEntry]) {
        if !crate::second_opinion::untouched(&self.log.peek(), entries) {
            return;
        }
        let ids: Vec<_> = entries.iter().map(|e| e.id).collect();
        if !self.persist.write().set_entries_deleted(&ids, true) {
            toast::show("Couldn't delete. Nothing was removed.".into(), None);
            return;
        }
        let mut deleted = Vec::with_capacity(entries.len());
        let mut position = 0;
        self.log.write().retain(|entry| {
            let remove = ids.contains(&entry.id);
            if remove {
                deleted.push((position, entry.clone()));
            }
            position += 1;
            !remove
        });
        let message = if entries.len() == 1 {
            format!("Deleted {}", entries[0].name)
        } else {
            format!("Deleted {} items", entries.len())
        };
        Feedback::Selection.play();
        toast::show(message, Some(toast::Undo::Deleted(deleted)));
    }

    pub fn restore_deleted(mut self, deleted: Vec<(usize, LogEntry)>) -> bool {
        let ids: Vec<_> = deleted.iter().map(|(_, e)| e.id).collect();
        if !self.persist.write().set_entries_deleted(&ids, false) {
            return false;
        }
        let mut log = self.log.write();
        for (position, entry) in deleted {
            let index = position.min(log.len());
            log.insert(index, entry);
        }
        true
    }

    pub fn add_weigh_in(mut self, date: NaiveDate, kg: f64) {
        let weigh_in = WeighIn { date, kg };
        self.persist.read().insert_weigh_in(&weigh_in);
        self.weigh_ins.write().push(weigh_in);
    }

    pub fn add_measurement(mut self, m: Measurement) {
        self.persist.read().insert_measurement(&m);
        let mut list = self.measurements.write();
        list.push(m);
        list.sort_by_key(|m| m.date);
    }

    /// Adds weigh-ins and measurements other apps saved to Health Connect.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn import_readings(mut self, weigh_ins: Vec<WeighIn>, measurements: Vec<Measurement>) {
        let persist = self.persist.read();
        for w in &weigh_ins {
            persist.insert_weigh_in(w);
        }
        for m in &measurements {
            persist.insert_measurement(m);
        }
        drop(persist);
        if !weigh_ins.is_empty() {
            let mut list = self.weigh_ins.write();
            list.extend(weigh_ins);
            list.sort_by_key(|w| w.date);
        }
        if !measurements.is_empty() {
            let mut list = self.measurements.write();
            list.extend(measurements);
            list.sort_by_key(|m| m.date);
        }
    }

    pub fn delete_measurement(mut self, m: Measurement) {
        self.persist.read().delete_measurement(&m);
        let mut list = self.measurements.write();
        if let Some(i) = list.iter().rposition(|x| *x == m) {
            list.remove(i);
        }
    }

    pub fn delete_weigh_in(mut self, weigh_in: WeighIn) {
        self.persist.read().delete_weigh_in(&weigh_in);
        let mut list = self.weigh_ins.write();
        if let Some(i) = list.iter().rposition(|w| *w == weigh_in) {
            list.remove(i);
        }
    }

    pub fn set_day_status(mut self, date: NaiveDate, status: DayStatus) {
        self.persist.read().set_day_status(date, status);
        let mut map = self.day_status.write();
        if status == DayStatus::Normal {
            map.remove(&date);
        } else {
            map.insert(date, status);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, 15).unwrap()
    }

    fn meal_entries() -> Vec<LogEntry> {
        let rice = LogEntry {
            id: 14,
            date: date(),
            hour: 11,
            name: "Rice".into(),
            amount: "1.5 cups (240 g)".into(),
            nutrients: NutrientProfile::from_macros(310.0, 6.0, 0.0, 70.0),
            food_id: Some("ai:rice".into()),
            meal: Some("Rice bowl".into()),
        };
        let sauce = LogEntry {
            id: 15,
            name: "Sauce".into(),
            amount: "1 serve".into(),
            nutrients: NutrientProfile::from_macros(75.0, 0.0, 7.0, 3.0),
            food_id: None,
            ..rice.clone()
        };
        vec![rice, sauce]
    }

    #[test]
    fn opening_a_different_hour_requires_a_choice_without_moving_the_food() {
        let mut plate = Plate::closed(date());
        plate.open_for(date(), 13, true);
        plate.append_meal(&meal_entries(), &[]);
        plate.open = false;
        let snapshot = plate.clone();
        let next = date() + Duration::days(1);
        plate.open_for(next, 17, true);
        assert_eq!(plate.requested, Some((next, 17)));
        assert_eq!((plate.date, plate.hour), (date(), 13));
        assert_eq!(plate.items, snapshot.items);
        assert_eq!(plate.meal, snapshot.meal);
        plate.open_for(next, 17, false);
        assert_eq!(plate.requested, None);
        assert_eq!((plate.date, plate.hour), (date(), 13));
        plate.open_for(date(), 13, true);
        assert_eq!(plate.requested, None);
    }

    #[test]
    fn a_paused_form_counts_as_a_draft_until_logged_or_discarded() {
        let mut plate = Plate::closed(date());
        let mut draft = PlateDraft {
            tab: FoodEntryTab::QuickAdd,
            ..PlateDraft::default()
        };
        draft.quick[1] = "12.".into();
        plate.paused = Some(draft.clone());
        let next = date() + Duration::days(1);
        plate.open_for(next, 18, true);
        assert_eq!(plate.requested, Some((next, 18)));
        assert_eq!(plate.paused, Some(draft));
        let before = plate.number;
        plate.finish();
        assert!(!plate.open && !plate.has_draft() && plate.requested.is_none());
        assert_ne!(plate.number, before);
        plate.open_for(next, 18, true);
        assert_eq!((plate.date, plate.hour), (next, 18));
        assert_eq!(plate.requested, None);
    }

    #[test]
    fn repeat_changes_only_the_ids_and_target_time() {
        let entries = meal_entries();
        let tomorrow = date() + Duration::days(1);
        let repeated = copies_for(&entries, tomorrow, Some(19));
        assert_eq!(repeated.len(), entries.len());
        for (copy, original) in repeated.iter().zip(&entries) {
            assert_eq!(
                *copy,
                LogEntry {
                    id: 0,
                    date: tomorrow,
                    hour: 19,
                    ..original.clone()
                }
            );
        }
        assert_eq!(copies_for(&entries, tomorrow, None)[0].hour, 11);
        assert!(copies_for(&[], tomorrow, Some(19)).is_empty());
    }

    #[test]
    fn copying_one_food_keeps_the_original_meal() {
        let entries = meal_entries();
        let tomorrow = date() + Duration::days(1);
        let mut log = entries.clone();
        log.extend(copies_for(&entries[..1], tomorrow, Some(8)));
        assert_eq!(log[..2], entries);
        assert_eq!(log.len(), 3);
        assert_eq!(
            log[2],
            LogEntry {
                id: 0,
                date: tomorrow,
                hour: 8,
                ..entries[0].clone()
            }
        );
    }

    #[test]
    fn moving_one_food_changes_only_its_day_and_hour() {
        let entries = meal_entries();
        let tomorrow = date() + Duration::days(1);
        let mut log = entries.clone();
        let moved = move_in_log(&mut log, &entries[..1], tomorrow, 0).unwrap();
        assert_eq!(moved, log[..1]);
        assert_eq!(
            log[0],
            LogEntry {
                date: tomorrow,
                hour: 0,
                ..entries[0].clone()
            }
        );
        assert_eq!(log[1], entries[1]);
        assert_eq!(day_totals(&log, date()), entries[1].nutrients);
        assert_eq!(day_totals(&log, tomorrow), entries[0].nutrients);
    }

    #[test]
    fn a_meal_can_change_hours_once_and_move_back_intact() {
        let entries = meal_entries();
        let mut log = entries.clone();
        assert!(move_in_log(&mut log, &entries, date(), 11).is_none());
        assert!(move_in_log(&mut log, &entries, date(), 24).is_none());
        let moved = move_in_log(&mut log, &entries, date(), 23).unwrap();
        assert_eq!(log, moved);
        assert!(log.iter().all(|e| e.hour == 23));
        assert!(move_in_log(&mut log, &entries, date(), 23).is_none());
        assert_eq!(move_in_log(&mut log, &moved, date(), 11).unwrap(), entries);
        assert_eq!(log, entries);
    }

    #[test]
    fn a_changed_or_missing_member_prevents_a_partial_move() {
        let entries = meal_entries();
        let mut log = entries.clone();
        log[1].amount = "2 serves".into();
        let edited = log.clone();
        assert!(move_in_log(&mut log, &entries, date(), 8).is_none());
        assert_eq!(log, edited);
        log.truncate(1);
        assert!(move_in_log(&mut log, &entries, date(), 8).is_none());
        assert_eq!(log, entries[..1]);
    }

    #[test]
    fn staged_meal_keeps_its_name_and_survives_photo_corrections() {
        let mut plate = Plate::closed(date());
        let entries = meal_entries();
        plate.append_meal(&entries, &[]);
        assert_eq!(plate.meal, entries[0].meal);

        let reserved = vec!["ai:rice".to_string(), "ai:rice#2".into()];
        plate.append_meal(&entries, &reserved);
        assert_eq!(plate.items[2].food_id.as_deref(), Some("ai:rice#3"));
        plate.items.retain(|item| {
            !item
                .food_id
                .as_ref()
                .is_some_and(|id| reserved.contains(id))
        });
        assert_eq!(plate.items.len(), 3);
        assert_eq!(plate.items[1].amount, entries[0].amount);
    }

    #[test]
    fn meal_snapshots_append_without_changing_the_draft() {
        let entries = meal_entries();
        let mut plate = Plate::closed(date());
        plate.open = true;
        plate.meal = Some("Lunch".into());
        plate
            .items
            .push(PlateItem::from(logged_ingredient(&entries[1])));
        let before = plate.clone();
        plate.append_meal(&entries, &[]);
        assert_eq!(plate.items.len(), 3);
        assert_eq!(plate.items[1].grams, Some(240.0));
        assert_eq!(plate.items[2].grams, None);
        assert_eq!(plate.items[2].food_id, None);
        plate.items.truncate(1);
        assert_eq!(plate, before);
    }

    #[test]
    fn saved_meal_is_one_complete_serving_without_a_guessed_weight() {
        let entries = meal_entries();
        assert!(meal_recipe(" ", &entries).is_none());
        assert!(meal_recipe("Lunch", &[]).is_none());
        let recipe = meal_recipe("  Lunch  ", &entries).unwrap();
        assert_eq!(recipe.name, "Lunch");
        assert_eq!(recipe.servings, 1.0);
        assert_eq!(recipe.ingredients[0].amount, entries[0].amount);
        assert_eq!(recipe.ingredients[0].food_id, entries[0].food_id);
        assert_eq!(recipe.weight(), None);
        assert_eq!(recipe.total(), day_totals(&entries, date()));
    }

    #[test]
    fn saved_meal_counts_only_valid_logged_weights() {
        let mut entries = meal_entries();
        entries[1].amount = "60 g".into();
        assert_eq!(meal_recipe("Rice", &entries).unwrap().weight(), Some(300.0));
        for label in ["1 entry", "0 g", "inf g", "1 serve (NaN g)"] {
            entries[1].amount = label.into();
            assert_eq!(meal_recipe("Rice", &entries).unwrap().weight(), None);
        }
    }

    #[test]
    fn demo_expenditure_adapts_from_prior() {
        let data = crate::seed::demo(date());
        let snapshot = CoachSnapshot::compute(&data, date());
        // The demo person's true expenditure is 2250 kcal; the equation guesses higher.
        assert!(snapshot.prior_kcal > 2500.0);
        assert_eq!(snapshot.expenditure_status(), EstimateStatus::Updated);
        let kcal = snapshot.expenditure_kcal();
        assert!((2150.0..2400.0).contains(&kcal), "expenditure {kcal}");
        assert!(snapshot.average_target.kcal < kcal);
    }

    #[test]
    fn empty_account_uses_prior() {
        let profile = crate::seed::demo(date()).profile;
        let snapshot = CoachSnapshot::compute(&Data::empty(profile), date());
        assert_eq!(snapshot.expenditure_kcal(), snapshot.prior_kcal);
        assert_eq!(snapshot.expenditure_status(), EstimateStatus::Initial);
        assert_eq!(snapshot.average_target.kcal, snapshot.prior_kcal);
    }

    #[test]
    fn check_in_locks_the_basis() {
        let mut data = crate::seed::demo(date());
        let live = CoachSnapshot::compute(&data, date());
        // Before any check-in, targets follow the live estimate.
        assert_eq!(live.week, live.live_week);

        data.check_ins.push(CheckIn {
            date: date() - chrono::Duration::days(3),
            expenditure_kcal: 2000.0,
            trend_kg: Some(72.0),
            week: Vec::new(),
            goal: None,
        });
        let locked = CoachSnapshot::compute(&data, date());
        let expected =
            targets::weekly_plan(&data.program, 2000.0, 72.0, data.goal.rate_pct_per_week);
        assert_eq!(locked.week, expected);
        assert_eq!(locked.live_week, live.live_week);

        // A goal change applies straight away, still from the locked basis.
        // Maintaining at the locked trend weight eats at expenditure...
        data.goal = Goal {
            goal_weight_kg: 72.0,
            rate_pct_per_week: 0.0,
        };
        let maintain = CoachSnapshot::compute(&data, date());
        assert_eq!(maintain.average_target.kcal, 2000.0);
        // ...and well above the goal weight, corrects gently downwards.
        data.goal.goal_weight_kg = 68.0;
        let correcting = CoachSnapshot::compute(&data, date());
        assert!(correcting.average_target.kcal < 2000.0);
    }

    #[test]
    fn manual_targets_replace_coached_ones() {
        let mut data = crate::seed::demo(date());
        let manual = MacroTargets {
            kcal: 2000.0,
            protein_g: 150.0,
            fat_g: 70.0,
            carbs_g: 195.0,
        };
        data.manual_targets = Some(manual);
        let snapshot = CoachSnapshot::compute(&data, date());
        assert_eq!(snapshot.week, [manual; 7]);
        assert_eq!(snapshot.live_week, [manual; 7]);
        assert_eq!(snapshot.average_target.kcal, 2000.0);
        // Expenditure is still estimated from the data.
        assert_eq!(snapshot.expenditure_status(), EstimateStatus::Updated);
    }

    #[test]
    fn fixed_expenditure_and_smoothing() {
        let mut data = crate::seed::demo(date());
        let adaptive = CoachSnapshot::compute(&data, date());

        data.coach_settings.fixed_expenditure_kcal = Some(2500.0);
        let fixed = CoachSnapshot::compute(&data, date());
        // Targets follow the fixed value; the estimate itself is unchanged.
        assert!(fixed.average_target.kcal > adaptive.average_target.kcal);
        assert_eq!(fixed.expenditure_kcal(), adaptive.expenditure_kcal());

        data.coach_settings = CoachSettings {
            smoothing: TrendSmoothing::Faster,
            ..Default::default()
        };
        let faster = CoachSnapshot::compute(&data, date());
        // The demo person is losing, so a faster trend sits lower.
        assert!(faster.trend_kg().unwrap() < adaptive.trend_kg().unwrap());
    }

    #[test]
    fn water_only_days_count_as_unlogged() {
        let mut data = crate::seed::demo(date());
        let yesterday = date() - Duration::days(1);
        data.log.retain(|e| e.date != yesterday);
        data.log.push(LogEntry {
            id: 9999,
            date: yesterday,
            hour: 9,
            name: "Water".into(),
            amount: "500 ml".into(),
            nutrients: NutrientProfile::new()
                .with(Nutrient::Energy, 0.0)
                .with(Nutrient::Water, 500.0),
            food_id: Some(WATER_ID.into()),
            meal: None,
        });
        let records = day_records(&data, date());
        let day = records.iter().find(|r| r.date == yesterday).unwrap();
        assert_eq!(day.intake_kcal, None);
    }

    #[test]
    fn todays_intake_is_excluded() {
        let data = crate::seed::demo(date());
        let records = day_records(&data, date());
        let last = records.last().unwrap();
        assert_eq!(last.date, date());
        assert_eq!(last.intake_kcal, None);
        assert!(last.weight_kg.is_some());
    }

    #[test]
    fn week_start_is_monday() {
        assert_eq!(week_start(date()).weekday(), chrono::Weekday::Mon);
    }
}
