//! Profile, display, food database, connections, data and about: a short
//! grouped list, each row opening its own page.

mod colours;

use dioxus::prelude::*;
use openmacro_core::bmr::{self, ActivityLevel, BmrEquation, Sex};

#[cfg(not(target_arch = "wasm32"))]
use super::health::HealthConnect;
use super::{Icon, ListRow, SubPageHeader, hour_label};
use crate::Route;
use crate::export;
use crate::food_search::{self, Database, FoodRegion};
use crate::prefs::{EnergyUnit, FoodEntryTab, PREFS, Theme, WeightUnit};
use crate::state::{AppState, CoachSnapshot, Data, today};

fn page(section: &str) -> Route {
    Route::MoreSection {
        section: section.to_string(),
    }
}

#[component]
pub fn More() -> Element {
    let state = use_context::<AppState>();
    let profile = (state.profile)();
    let stats = profile.stats;
    let prior = bmr::initial_expenditure(&stats, profile.equation, profile.activity);
    let summary = format!(
        "{:.0} years · {:.0} cm · {}",
        stats.age_years,
        stats.height_cm,
        crate::prefs::weight_text(stats.weight_kg, 1)
    );
    let estimate = format!("Starting estimate {}/day", crate::prefs::energy_text(prior));
    let prefs = PREFS();
    let display = format!("{} · {}", prefs.theme.label(), prefs.energy.symbol());
    let region = (state.region)().label().to_string();
    let ai = if crate::ai::ready() { "On" } else { "Off" };

    rsx! {
        div { class: "more-view",
            header { class: "page-header",
                h1 { "More" }
            }
            super::PageLink { to: page("profile"), class: "card profile-card",
                span { class: "profile-avatar", Icon { name: "brand" } }
                span { class: "profile-text",
                    span { class: "profile-name", "Your profile" }
                    span { class: "muted small", "{summary}" }
                    span { class: "muted small", "{estimate}" }
                }
                span { class: "list-chevron", Icon { name: "right" } }
            }
            h3 { class: "list-heading", "App" }
            div { class: "list-group",
                ListRow {
                    to: page("display"),
                    icon: "display",
                    tone: "accent",
                    label: "Display",
                    value: display,
                }
                ListRow {
                    to: page("foods"),
                    icon: "database",
                    tone: "success",
                    label: "Food database",
                    value: region,
                }
                ListRow {
                    to: page("ai"),
                    icon: "ai",
                    tone: "trend",
                    label: "AI logging",
                    value: ai,
                }
            }
            // Apple Health isn't connected yet, so iOS has no Connections.
            if cfg!(not(any(target_arch = "wasm32", target_os = "ios"))) {
                h3 { class: "list-heading", "Connections" }
                div { class: "list-group",
                    ListRow {
                        to: page("health"),
                        icon: "heart",
                        tone: "protein",
                        label: "Health Connect",
                        value: health_value(),
                    }
                }
            }
            h3 { class: "list-heading", "Your data" }
            div { class: "list-group",
                ListRow {
                    to: page("data"),
                    icon: "backup",
                    tone: "water",
                    label: "Backup and export",
                }
                ListRow {
                    to: page("privacy"),
                    icon: "privacy",
                    label: "Privacy",
                }
                ListRow {
                    to: page("about"),
                    icon: "about",
                    label: "About",
                    value: crate::VERSION,
                }
            }
        }
    }
}

/// Whether Health Connect sharing is on, for its row.
#[cfg(not(target_arch = "wasm32"))]
fn health_value() -> String {
    if crate::health::SETTINGS.read().enabled {
        "On".into()
    } else {
        "Off".into()
    }
}

#[cfg(target_arch = "wasm32")]
fn health_value() -> String {
    String::new()
}

pub(super) fn parent(section: &str) -> Route {
    if section == "colours" && colours::PREVIEW {
        page("display")
    } else {
        Route::More {}
    }
}

/// One of More's pages, opened from its row.
#[component]
pub fn MoreSection(section: String) -> Element {
    let title = match section.as_str() {
        "profile" => "Profile",
        "display" => "Display",
        "colours" if colours::PREVIEW => "App colours",
        "foods" => "Food database",
        "ai" => "AI logging",
        "health" => "Health Connect",
        "data" => "Your data",
        "privacy" => "Privacy",
        "about" => "About",
        _ => "More",
    };
    rsx! {
        SubPageHeader { title }
        div { class: "subpage",
            match section.as_str() {
                "profile" => rsx! {
                    ProfileSettings {}
                },
                "display" => rsx! {
                    DisplaySettings {}
                },
                "colours" if colours::PREVIEW => rsx! { colours::Preview {} },
                "foods" => rsx! {
                    FoodDatabase {}
                },
                "ai" => rsx! {
                    super::ai_log::AiSettingsCard {}
                },
                "health" => rsx! {
                    HealthConnect {}
                },
                "data" => rsx! {
                    DataSettings {}
                },
                "privacy" => rsx! { Privacy {} },
                "about" => rsx! {
                    AboutApp {}
                },
                _ => rsx! {
                    p { "Page not found." }
                },
            }
        }
    }
}

/// Sex, age, height, weight, body fat, activity and BMR equation.
#[component]
fn ProfileSettings() -> Element {
    let mut state = use_context::<AppState>();
    let profile = (state.profile)();
    let stats = profile.stats;
    let prior = bmr::initial_expenditure(&stats, profile.equation, profile.activity);
    let body_fat_pct = stats
        .body_fat_fraction
        .map(|f| format!("{:.0}", f * 100.0))
        .unwrap_or_default();
    let prior_text = format!("{}/day", crate::prefs::energy_text(prior));
    let weight_label: &'static str = if crate::prefs::weight_symbol() == "lb" {
        "Weight (lb)"
    } else {
        "Weight (kg)"
    };

    rsx! {
        section { class: "card",
            h2 { "Profile" }
            p { class: "muted small", "Used for the starting expenditure estimate before you have logged enough data." }
            div { class: "field-grid",
                label { class: "field",
                    span { "Sex" }
                    select {
                        onchange: move |e| state.profile.write().stats.sex = if e.value() == "female" { Sex::Female } else { Sex::Male },
                        option { value: "male", selected: stats.sex == Sex::Male, "Male" }
                        option { value: "female", selected: stats.sex == Sex::Female, "Female" }
                    }
                }
                ProfileNumber {
                    label: "Age",
                    value: stats.age_years,
                    on_change: move |v| state.profile.write().stats.age_years = v,
                }
                ProfileNumber {
                    label: "Height (cm)",
                    value: stats.height_cm,
                    on_change: move |v| state.profile.write().stats.height_cm = v,
                }
                ProfileNumber {
                    label: weight_label,
                    value: (crate::prefs::weight_value(stats.weight_kg) * 10.0).round() / 10.0,
                    on_change: move |v| state.profile.write().stats.weight_kg = crate::prefs::kg_from_input(v),
                }
                label { class: "field",
                    span { "Body fat % (optional)" }
                    input {
                        r#type: "number",
                        step: "1",
                        value: "{body_fat_pct}",
                        onchange: move |e| {
                            state.profile.write().stats.body_fat_fraction = e
                                .value()
                                .parse::<f64>()
                                .ok()
                                .filter(|v| (2.0..70.0).contains(v))
                                .map(|v| v / 100.0);
                        },
                    }
                }
                label { class: "field",
                    span { "Activity" }
                    select {
                        onchange: move |e| {
                            state.profile.write().activity = match e.value().as_str() {
                                "sedentary" => ActivityLevel::Sedentary,
                                "light" => ActivityLevel::Light,
                                "very" => ActivityLevel::Very,
                                "extreme" => ActivityLevel::Extreme,
                                _ => ActivityLevel::Moderate,
                            };
                        },
                        for (value , text , level) in [
                            ("sedentary", "Sedentary", ActivityLevel::Sedentary),
                            ("light", "Light", ActivityLevel::Light),
                            ("moderate", "Moderate", ActivityLevel::Moderate),
                            ("very", "Very active", ActivityLevel::Very),
                            ("extreme", "Extremely active", ActivityLevel::Extreme),
                        ]
                        {
                            option { key: "{value}", value, selected: profile.activity == level, "{text}" }
                        }
                    }
                }
                label { class: "field",
                    span { "BMR equation" }
                    select {
                        onchange: move |e| {
                            state.profile.write().equation = match e.value().as_str() {
                                "katch" => BmrEquation::KatchMcArdle,
                                "cunningham" => BmrEquation::Cunningham,
                                _ => BmrEquation::MifflinStJeor,
                            };
                        },
                        for (value , text , eq) in [
                            ("mifflin", "Mifflin-St Jeor", BmrEquation::MifflinStJeor),
                            ("katch", "Katch-McArdle (needs body fat)", BmrEquation::KatchMcArdle),
                            ("cunningham", "Cunningham (needs body fat)", BmrEquation::Cunningham),
                        ]
                        {
                            option { key: "{value}", value, selected: profile.equation == eq, "{text}" }
                        }
                    }
                }
            }
            p { class: "muted pad", "Starting estimate: {prior_text}" }
        }
    }
}

/// Which region's foods and spellings to search, and where the data comes from.
#[component]
fn FoodDatabase() -> Element {
    let mut state = use_context::<AppState>();
    let foods = use_context::<Resource<Option<Database>>>();
    let (food_count, credits) = {
        let guard = foods.read();
        let db = guard.as_ref().and_then(Option::as_ref);
        (food_search::food_count(db), food_search::attribution(db))
    };
    let region = (state.region)();
    let places_db = use_context::<Resource<Option<crate::places::PlacesDatabase>>>();
    let places_credit = {
        let guard = places_db.read();
        crate::places::attribution(guard.as_ref().and_then(Option::as_ref))
    };

    rsx! {
        section { class: "card",
            h2 { "Food database" }
            label { class: "field",
                span { "Products and spellings from" }
                select {
                    onchange: move |e| {
                        if let Some(r) = FoodRegion::from_code(&e.value()) {
                            state.region.set(r);
                        }
                    },
                    for r in FoodRegion::ALL {
                        option { key: "{r.code()}", value: r.code(), selected: region == r, {r.label()} }
                    }
                }
            }
            p { class: "muted small", "{food_count} foods available to search." }
            if let Some(credits) = credits {
                p { class: "muted small", "{credits}" }
            } else {
                p { class: "muted small",
                    "Using built-in sample foods. Builds with the bundled database include USDA FoodData Central, the Australian Food Composition Database (FSANZ) and Open Food Facts."
                }
            }
            p { class: "muted small",
                match places_credit {
                    Some(credit) => rsx! { "Places to eat near you: {credit}." },
                    None => rsx! { "Places to eat near you: a sample from Overture Maps Foundation, overturemaps.org; opening hours © OpenStreetMap contributors (ODbL)." },
                }
            }
        }
    }
}

/// Where data is saved, demo data, clearing, backups and exports.
#[component]
fn DataSettings() -> Element {
    let state = use_context::<AppState>();
    let mut confirm_clear = use_signal(|| false);
    let saved_at = state.persist.read().location();

    rsx! {
        article { class: "data-page",
            section { class: "card data-card",
                div { class: "data-header",
                    Icon { name: "backup" }
                    div {
                        h2 { "Your diary" }
                        p {
                            match &saved_at {
                                Some(_) if cfg!(target_os = "ios") => rsx! { "Saved on this iPhone" },
                                Some(_) if cfg!(target_os = "android") => rsx! { "Saved on this device" },
                                Some(path) => rsx! { "{path}" },
                                None if cfg!(target_arch = "wasm32") => rsx! { "Browser preview · clears on refresh" },
                                None => rsx! { "Storage unavailable. Changes won’t be saved." },
                            }
                        }
                    }
                }
                BackupData {}
            }
            section { class:"data-options", ExportData {} }
            section { class:"data-options",
                h3 { "Manage history" }
                if cfg!(target_arch = "wasm32") {
                    button { onclick: move |_| state.replace_data(crate::seed::demo(today())), "Replace with demo data" }
                }
                if confirm_clear() {
                    p { "This deletes your food log, weigh-ins, measurements and check-ins. Your foods, recipes, favorites and settings stay. Save a backup first if you might want them back." }
                    div { class: "button-row",
                        button { onclick:move |_| confirm_clear.set(false), "Cancel" }
                        button {
                            class: "danger",
                            onclick: move |_| {
                                state.replace_data(Data::empty((state.profile)()));
                                confirm_clear.set(false);
                            },
                            "Delete history"
                        }
                    }
                } else {
                    button { class:"clear-history", onclick: move |_| confirm_clear.set(true), "Clear history" }
                }
            }
        }
    }
}

/// Available even on a phone without internet access.
#[component]
fn Privacy() -> Element {
    let ai_on = crate::ai::ready();
    rsx! {
        article { class: "privacy-page",
            div { class:"privacy-intro",
                Icon { name:"privacy" }
                div {
                    h2 { "Your diary lives here" }
                    p { "OpenMacro has no accounts, ads or tracking. You choose when to connect another service." }
                }
            }
            section {
                h3 { "On this device" }
                p { "Your profile, goals, meals, measurements and check-ins stay on this device. OpenMacro uses them to calculate your targets and trends." }
                if cfg!(target_arch = "wasm32") {
                    p { "This browser preview keeps data in memory. Refreshing the page clears it." }
                }
            }
            section {
                h3 { "Barcodes" }
                p { "OpenMacro reads the barcode and searches your foods on this device. If there’s no match, you can create a food or choose Check online. Open Food Facts receives the barcode number and your IP address. The camera image stays on your device." }
            }
            section {
                h3 { "AI logging" }
                p { "If you allow AI, the service you choose receives your submitted meal and menu photos, descriptions, corrections and any API key needed for authentication. Its own privacy and billing terms apply." }
                p { "A second opinion can retry a photo for up to a day. Pending requests are kept outside backups. Turning AI off clears the queue. You can also remove the key." }
                super::PageLink { to:page("ai"), class:"privacy-action",
                    span { "Manage AI logging" }
                    if ai_on { "On" } else { "Off" }
                    Icon { name:"right" }
                }
            }
            section {
                h3 { "Location and maps" }
                p { "Search a suburb or allow location access. OpenMacro finds places on your device. Opening a map requests images for the visible area from OpenFreeMap, which receives your IP address. Directions open your maps app with the destination." }
            }
            if cfg!(target_os = "android") {
                section {
                    h3 { "Health Connect" }
                    p { "If connected, OpenMacro reads weight and body fat and writes meals, water, weight and body fat. Disconnect to stop syncing. Manage permissions and delete shared records in Health Connect." }
                    super::PageLink { to:page("health"), class:"privacy-action",
                        span { "Manage Health Connect" }
                        Icon { name:"right" }
                    }
                }
                if !cfg!(feature = "play-store") {
                    section {
                        h3 { "App updates" }
                        p { "This version checks GitHub for releases when you open it. GitHub receives the network request and your IP address." }
                    }
                }
            }
            section {
                h3 { "Backups and deletion" }
                if cfg!(target_os = "ios") {
                    p { "OpenMacro asks iOS to skip your diary and exports in automatic backups. Keep your own secure copy before changing phones or deleting the app." }
                }
                if cfg!(target_os = "android") {
                    p { "OpenMacro opts out of Android cloud backup. Save a private copy of your diary before changing phones or deleting the app." }
                }
                p { "Clear history removes your logs, measurements and check-ins. Your profile, foods and settings stay. To remove all local data, delete the app and its data. Delete any exported files separately. Contact a connected service directly to remove copies it holds." }
                super::PageLink { to:page("data"), class:"privacy-action",
                    span { "Backup and export" }
                    Icon { name:"right" }
                }
            }
            section {
                h3 { "About these estimates" }
                p { "OpenMacro is a nutrition tracker for adults. It is not a medical device. Estimates may be inaccurate. Consult a qualified health professional for medical advice." }
                a { href: "https://github.com/SilverCrocus/OpenMacro/issues", target:"_blank", class:"privacy-action",
                    span { "OpenMacro support" }
                    Icon { name:"right" }
                }
                p { "GitHub issues are public. Leave out health information, backups and keys." }
            }
        }
    }
}

/// Updates, what the app is, and its source.
#[component]
fn AboutApp() -> Element {
    #[cfg(not(feature = "play-store"))]
    let updates = rsx! { super::update::UpdateCheck {} };
    #[cfg(feature = "play-store")]
    let updates = rsx! {};
    rsx! {
        section { class: "card",
            h2 { "About" }
            p { "OpenMacro {crate::VERSION}" }
            {updates}
            p { class: "muted small",
                "An independent nutrition tracker with public source code. Estimates are for general information. Consult a qualified professional for medical advice."
            }
            super::PageLink { to:page("privacy"), class:"privacy-action", span { "Privacy" } Icon { name:"right" } }
            a { href: "https://github.com/SilverCrocus/OpenMacro", target: "_blank", "github.com/SilverCrocus/OpenMacro" }
        }
    }
}

/// Asks for a file and returns its text, or null if none was picked. The
/// input lives outside the Dioxus tree: Dioxus intercepts clicks on its own
/// file inputs to open a desktop dialog, which Android doesn't have, while
/// a plain input gets the WebView's file chooser.
#[cfg(not(target_arch = "wasm32"))]
const PICK_BACKUP_JS: &str = "
    const input = document.createElement('input');
    input.type = 'file';
    if (!allowGeneric) input.accept = '.json,application/json';
    input.style.display = 'none';
    document.body.appendChild(input);
    const text = await new Promise((resolve) => {
        input.addEventListener('change', async () => {
            const file = input.files[0];
            if (!file) return resolve(null);
            try {
                // Legacy Downloads may name a second backup diary.json (1).
                // Avoid reading a large binary selection into the WebView.
                // The full format and version are checked in BackupFile::parse.
                if (allowGeneric && !(await file.slice(0, 1024).text()).trimStart().startsWith('{')) {
                    return resolve(false);
                }
                resolve(await file.text());
            } catch { resolve(false) }
        }, { once: true });
        input.addEventListener('cancel', () => resolve(null), { once: true });
        input.click();
    });
    input.remove();
    return text;
";

/// Saving everything to one backup file, and restoring from one.
#[cfg(not(target_arch = "wasm32"))]
#[component]
pub(super) fn BackupData(#[props(default)] restore_only: bool) -> Element {
    use crate::backup::BackupFile;

    let mut state = use_context::<AppState>();
    let mut busy = use_signal(|| false);
    let mut outcome = use_signal(|| None::<Result<String, String>>);
    let mut pending = use_signal(|| None::<BackupFile>);
    let pending_summary = pending.read().as_ref().map(BackupFile::summary);
    let choose_location = export::uses_document_picker();

    #[cfg(target_os = "ios")]
    let mut recent = use_signal(crate::ios_storage::latest_backup);
    #[cfg(target_os = "ios")]
    let local = rsx! {
        if let Some(date) = recent() {
            if !restore_only && pending_summary.is_none() {
                button { class:"recent-backup",
                    disabled:busy(),
                    onclick:move |_| {
                        outcome.set(None);
                        match crate::ios_storage::read_backup(date) {
                            Ok(backup) => pending.set(Some(backup)),
                            Err(message) => {
                                outcome.set(Some(Err(message)));
                                recent.set(crate::ios_storage::latest_backup());
                            }
                        }
                    },
                    span { "Review last backup" }
                    {date.format("%-d %b %Y").to_string()}
                    Icon { name:"right" }
                }
            }
        }
    };
    #[cfg(not(target_os = "ios"))]
    let local = rsx! {};

    rsx! {
        if !restore_only {
            p { class: "muted small",
                "Back up your history, foods, recipes and settings in one file. Keep a secure copy on another device before reinstalling or switching phones."
            }
            p { class: "muted small",
                if cfg!(target_os = "ios") {
                    "OpenMacro asks iOS to skip automatic backups. Your AI connection stays on this iPhone."
                } else if choose_location {
                    "Choose a private location for your .json file. AI and Health Connect settings stay on this device."
                } else {
                    "Backups contain private health data. AI and Health Connect settings stay on this device."
                }
            }
        }
        div { class: "button-row",
            if !restore_only {
                button {
                    class:"primary",
                    disabled: busy() || pending_summary.is_some(),
                    onclick: move |_| {
                        busy.set(true);
                        outcome.set(None);
                        let snapshot = state.persist.read().snapshot();
                        spawn(async move {
                            let result = match snapshot {
                                Some(data) => {
                                    let file = BackupFile::new(data, chrono::Utc::now());
                                    export::save(vec![export::ExportFile {
                                        name: file.file_name(),
                                        mime: "application/json",
                                        contents: file.to_json(),
                                    }])
                                    .await
                                }
                                None => Err("Couldn't read your data.".into()),
                            };
                            #[cfg(target_os = "ios")]
                            if result.is_ok() {
                                recent.set(crate::ios_storage::latest_backup());
                            }
                            outcome.set(Some(result));
                            busy.set(false);
                        });
                    },
                    "Save backup"
                }
            }
            button {
                disabled: busy() || pending_summary.is_some(),
                onclick: move |_| {
                    outcome.set(None);
                    spawn(async move {
                        let script = format!("const allowGeneric = {choose_location};{PICK_BACKUP_JS}");
                        match document::eval(&script).await {
                            Ok(serde_json::Value::String(text)) => match BackupFile::parse(&text) {
                                Ok(backup) => pending.set(Some(backup)),
                                Err(message) => outcome.set(Some(Err(message))),
                            },
                            Ok(serde_json::Value::Null) => (),
                            _ => outcome.set(Some(Err("Couldn’t open that file. Choose an OpenMacro .json backup.".into()))),
                        }
                    });
                },
                if restore_only { "Restore a backup" } else { "Restore from file" }
            }
        }
        {local}
        if let Some(ref summary) = pending_summary {
            div { class: "restore-confirm", role: "group", tabindex: "-1",
                aria_label: "Review backup", aria_describedby: "backup-summary backup-warning",
                onmounted: move |_| {
                    // The picker can return below the fold. Focus the warning,
                    // never the destructive action, and reveal both choices.
                    document::eval(
                        "const review = document.querySelector('.restore-confirm');
                         review?.focus({preventScroll:true});
                         review?.scrollIntoView({block:'nearest', behavior:'instant'});",
                    );
                },
                p { id: "backup-summary", "{summary}" }
                p { id: "backup-warning", class: "error", "This replaces your current history, foods and preferences. You can’t undo it." }
                div { class: "button-row",
                    button { onclick: move |_| pending.set(None), "Cancel" }
                    button {
                        class: "danger",
                        onclick: move |_| {
                            let Some(backup) = pending.take() else { return };
                            let result = state.persist.write().restore(&backup.data);
                            if result.is_ok() {
                                state.reload();
                                if restore_only { super::toast::show("Backup restored.".into(),None); }
                            }
                            outcome.set(Some(result.map(|_| "Backup restored.".to_string())));
                        },
                        "Replace my data"
                    }
                }
            }
        }
        if let Some(result) = outcome() {
            FileOutcome { id: "backup-result", result }
        }
    }
}

/// Keep the result above the floating navigation, even after a picker
/// closes on a small screen. Leave focus on the action that was pressed.
#[component]
fn FileOutcome(id: &'static str, result: Result<String, String>) -> Element {
    let (style, message) = match result {
        Ok(message) => ("muted small", message),
        Err(message) => ("error", message),
    };
    rsx! {
        p {
            class: "file-outcome {style}",
            role: "status",
            id,
            onmounted: move |_| {
                document::eval(&format!(
                    "document.getElementById('{id}')?.scrollIntoView({{block:'nearest', behavior:'instant'}});"
                ));
            },
            "{message}"
        }
    }
}

/// Health Connect is Android-only.
#[cfg(target_arch = "wasm32")]
#[component]
fn HealthConnect() -> Element {
    rsx! {}
}

#[cfg(target_arch = "wasm32")]
#[component]
fn BackupData() -> Element {
    rsx! {
        p { class: "muted small", "Save and restore backups in the iOS and Android apps." }
    }
}

/// Exports the user's history as CSV files.
#[component]
fn ExportData() -> Element {
    let state = use_context::<AppState>();
    let coach = use_context::<Memo<CoachSnapshot>>();
    let mut busy = use_signal(|| false);
    let mut outcome = use_signal(|| None::<Result<String, String>>);
    let empty = state.is_empty();

    rsx! {
        h3 { "Export for spreadsheets" }
        p { class: "muted small",
            if export::uses_document_picker() {
                "Save one ZIP with three CSV files for your food log, weigh-ins and daily summary."
            } else {
                "Get three CSV files with your food log, weigh-ins and daily totals, trends and targets."
            }
        }
        button {
            disabled: busy() || empty,
            onclick: move |_| {
                busy.set(true);
                outcome.set(None);
                let files = export::files(&state.data(), &coach.read(), today());
                spawn(async move {
                    outcome.set(Some(export::save(files).await));
                    busy.set(false);
                });
            },
            if busy() { "Exporting…" } else { "Export CSV files" }
        }
        if let Some(result) = outcome() {
            FileOutcome { id: "export-result", result }
        }
    }
}

#[component]
fn Appearance() -> Element {
    let current = PREFS.read().theme;
    rsx! {
        div { class: "choice",
            span { class: "choice-label", "Appearance" }
            div { class: "segmented", role: "group", aria_label: "Appearance",
                for theme in Theme::ALL {
                    button {
                        key: "{theme.label()}",
                        class: if current == theme { "active" },
                        aria_pressed: current == theme,
                        onclick: move |_| PREFS.write().theme = theme,
                        "{theme.label()}"
                    }
                }
            }
        }
    }
}

/// Theme, units and clock.
#[component]
fn DisplaySettings() -> Element {
    let prefs = PREFS();
    rsx! {
        section { class: "card",
            h2 { "Display" }
            Appearance {}
            if colours::PREVIEW {
                colours::ColourLink {}
            }
            div { class: "choice",
                span { class: "choice-label", "Energy" }
                div { class: "segmented",
                    for unit in [EnergyUnit::Kilocalories, EnergyUnit::Kilojoules] {
                        button {
                            key: "{unit.symbol()}",
                            class: if prefs.energy == unit { "active" },
                            onclick: move |_| PREFS.write().energy = unit,
                            "{unit.symbol()}"
                        }
                    }
                }
            }
            div { class: "choice",
                span { class: "choice-label", "Weight" }
                div { class: "segmented",
                    for unit in [WeightUnit::Kilograms, WeightUnit::Pounds] {
                        button {
                            key: "{unit.symbol()}",
                            class: if prefs.weight == unit { "active" },
                            onclick: move |_| PREFS.write().weight = unit,
                            "{unit.symbol()}"
                        }
                    }
                }
            }
            div { class: "choice feedback-choice",
                span { class: "choice-label", "Reduce motion" }
                button { class: "preference-toggle", role: "switch", aria_label:"Reduce motion",
                    aria_checked: "{prefs.reduce_motion}",
                    onclick: move |_| PREFS.write().reduce_motion = !prefs.reduce_motion,
                }
            }
            if cfg!(any(target_os = "android",target_os = "ios")) {
                div { class: "choice feedback-choice",
                    span { class: "choice-label", "Haptic feedback" }
                    button { class: "preference-toggle", role: "switch", aria_label:"Haptic feedback",
                        aria_checked: "{prefs.haptics}",
                        onclick: move |_| {
                            PREFS.write().haptics = !prefs.haptics;
                            if !prefs.haptics { crate::feedback::Feedback::Selection.play(); }
                        },
                    }
                }
            }
            div { class: "choice",
                span { class: "choice-label", "Default food entry tab" }
                // Six tabs don't fit one row on a phone: two rows of three.
                div { class: "segmented even two-rows",
                    for tab in FoodEntryTab::ALL {
                        button {
                            key: "{tab.label()}",
                            class: if prefs.default_food_tab == tab { "active" },
                            aria_pressed: prefs.default_food_tab == tab,
                            onclick: move |_| PREFS.write().default_food_tab = tab,
                            "{tab.label()}"
                        }
                    }
                }
            }
            div { class: "field-grid",
                label { class: "field",
                    span { "Food log starts at" }
                    select {
                        onchange: move |e| {
                            if let Ok(h) = e.value().parse::<u32>() {
                                let mut p = PREFS.write();
                                p.log_first_hour = h;
                                p.log_last_hour = p.log_last_hour.max(h);
                            }
                        },
                        for h in 0..24u32 {
                            option { key: "{h}", value: "{h}", selected: h == prefs.log_first_hour, {hour_label(h)} }
                        }
                    }
                }
                label { class: "field",
                    span { "and ends at" }
                    select {
                        onchange: move |e| {
                            if let Ok(h) = e.value().parse::<u32>() {
                                let mut p = PREFS.write();
                                p.log_last_hour = h;
                                p.log_first_hour = p.log_first_hour.min(h);
                            }
                        },
                        for h in 0..24u32 {
                            option { key: "{h}", value: "{h}", selected: h == prefs.log_last_hour, {hour_label(h)} }
                        }
                    }
                }
            }
            div { class: "choice",
                span { class: "choice-label", "Calories beside each hour" }
                div { class: "segmented",
                    button {
                        class: if !prefs.hour_totals { "active" },
                        onclick: move |_| PREFS.write().hour_totals = false,
                        "Hide"
                    }
                    button {
                        class: if prefs.hour_totals { "active" },
                        onclick: move |_| PREFS.write().hour_totals = true,
                        "Show"
                    }
                }
            }
            div { class: "choice",
                span { class: "choice-label", "Clock" }
                div { class: "segmented",
                    button {
                        class: if !prefs.clock_24h { "active" },
                        onclick: move |_| PREFS.write().clock_24h = false,
                        "12-hour"
                    }
                    button {
                        class: if prefs.clock_24h { "active" },
                        onclick: move |_| PREFS.write().clock_24h = true,
                        "24-hour"
                    }
                }
            }
        }
    }
}

#[component]
fn ProfileNumber(label: &'static str, value: f64, on_change: EventHandler<f64>) -> Element {
    rsx! {
        label { class: "field",
            span { "{label}" }
            input {
                r#type: "number",
                step: "any",
                value: "{value}",
                onchange: move |e| {
                    if let Ok(v) = e.value().parse::<f64>() {
                        if v > 0.0 {
                            on_change.call(v);
                        }
                    }
                },
            }
        }
    }
}
