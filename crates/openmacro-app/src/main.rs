mod ai;
#[cfg(target_os = "android")]
mod android;
mod back;
#[cfg(not(target_arch = "wasm32"))]
mod backup;
mod barcode;
mod components;
mod cuisine_tips;
mod custom_food;
mod eat_out;
mod export;
mod feedback;
mod food_icon;
mod food_search;
mod foods;
#[cfg(not(target_arch = "wasm32"))]
mod health;
#[cfg(any(target_os = "ios", test))]
mod ios_storage;
mod keypad;
mod near_filter;
mod nearby_meals;
mod persist;
mod places;
mod portions;
mod prefs;
mod repeat_meals;
mod routes;
mod second_opinion;
mod seed;
mod state;
mod streak;
#[cfg(not(feature = "play-store"))]
mod updater;

use dioxus::prelude::*;

pub use routes::Route;
use state::{AppState, today};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const DASHBOARD_CSS: Asset = asset!("/assets/dashboard.css");
const DIARY_CSS: Asset = asset!("/assets/diary.css");
const EAT_OUT_CSS: Asset = asset!("/assets/eat-out.css");
const FAST_LOG_CSS: Asset = asset!("/assets/fast-log.css");
const NEAR_COMPARE_CSS: Asset = asset!("/assets/near-compare.css");
const PROGRESS_CSS: Asset = asset!("/assets/progress.css");
const START_CSS: Asset = asset!("/assets/start.css");
const FEEDBACK_CSS: Asset = asset!("/assets/feedback.css");
const SUPPORTER_CSS: Asset = asset!("/assets/supporter.css");
const ICONS_CSS: Asset = asset!("/assets/icons.css");
const ICON: Asset = asset!("/assets/icon-192.png");
const INTER: Asset = asset!("/assets/fonts/inter-variable.woff2");

/// Inter, bundled with the app (SIL Open Font License, see
/// assets/fonts/LICENSE-Inter.txt). Declared here rather than in main.css
/// because the font's bundled path is only known once it is built.
fn font_face() -> String {
    format!(
        "@font-face {{ font-family: 'Inter'; src: url('{INTER}') format('woff2'); font-weight: 100 900; font-style: normal; font-display: swap; }}"
    )
}

fn main() {
    #[cfg(target_os = "android")]
    android::wait_for_activity();
    #[cfg(feature = "mobile")]
    dioxus::LaunchBuilder::new()
        .with_cfg(first_paint())
        .launch(App);
    #[cfg(not(feature = "mobile"))]
    dioxus::launch(App);
}

/// Starts the page already styled, in the saved theme. Added by the app as
/// it renders, the stylesheet arrived just after the first paint, so the
/// app showed as an unstyled white page for a moment when it opened.
/// Until the page paints, the web view shows the theme's background rather
/// than white.
#[cfg(feature = "mobile")]
fn first_paint() -> dioxus::mobile::Config {
    let theme = persist::Persistence::open()
        .load_prefs()
        .unwrap_or_default()
        .theme;
    let background = match theme {
        prefs::Theme::Light => (0xf4, 0xf6, 0xfb, 0xff),
        // System could be either, so it's dark like the splash screen.
        prefs::Theme::Dark | prefs::Theme::System => (0x0b, 0x11, 0x20, 0xff),
    };
    dioxus::mobile::Config::new()
        .with_custom_head(format!(
            r#"<style>{}</style><link rel="stylesheet" href="{MAIN_CSS}"><link rel="stylesheet" href="{DASHBOARD_CSS}"><link rel="stylesheet" href="{DIARY_CSS}"><link rel="stylesheet" href="{EAT_OUT_CSS}"><link rel="stylesheet" href="{NEAR_COMPARE_CSS}"><link rel="stylesheet" href="{FAST_LOG_CSS}"><link rel="stylesheet" href="{PROGRESS_CSS}"><link rel="stylesheet" href="{START_CSS}"><link rel="stylesheet" href="{FEEDBACK_CSS}"><link rel="stylesheet" href="{SUPPORTER_CSS}"><link rel="stylesheet" href="{ICONS_CSS}"><script>document.documentElement.dataset.theme = "{}";</script>"#,
            font_face(),
            theme.code()
        ))
        .with_background_color(background)
}

#[component]
fn App() -> Element {
    let state = use_context_provider(AppState::load);
    state::use_day_change(state);
    let coach = use_memo(move || state::CoachSnapshot::compute(&state.data(), today()));
    use_context_provider(|| coach);

    // Only the GitHub APK checks for releases. Play updates its own app.
    #[cfg(not(feature = "play-store"))]
    {
        let update = use_context_provider(|| Signal::new(updater::UpdateState::Idle));
        use_hook(move || components::check_for_update(update));
    }

    // The AI service and key for logging from photos.
    ai::use_ai_settings(state);
    // Second opinions still to apply to logged meals.
    second_opinion::use_second_opinions(state);

    // Sharing with other health apps through Health Connect (Android only).
    #[cfg(not(target_arch = "wasm32"))]
    health::use_health_sync(state);

    // The full food database, opened from the app bundle.
    let foods = use_resource(food_search::open_bundled);
    use_context_provider(|| foods);

    // Places to eat near the user, opened from the app bundle.
    let places = use_resource(places::open_bundled);
    use_context_provider(|| places);

    // Display preferences: load once, then apply and save on every change.
    use_hook(move || {
        if let Some(saved) = state.persist.peek().load_prefs() {
            *prefs::PREFS.write() = saved;
        } else if !state.new_install {
            prefs::PREFS.write().setup = prefs::Setup::Finished;
        }
    });
    use_effect(move || {
        let current = prefs::PREFS();
        prefs::apply_theme(current.theme);
        state.persist.peek().save_prefs(&current);
    });

    // Save the estimate settings whenever they change.
    use_effect(move || {
        let settings = state.coach_settings.read().clone();
        state.persist.peek().save_coach_settings(&settings);
    });

    // Save the manual program's targets whenever they change.
    use_effect(move || {
        let targets = *state.manual_targets.read();
        state.persist.peek().save_manual_targets(targets);
    });

    // Save the check-in day whenever it changes.
    use_effect(move || {
        let day = state.check_in_day.read().to_string();
        state.persist.peek().save_check_in_day(&day);
    });

    // Save the food region whenever it changes.
    use_effect(move || {
        let code = state.region.read().code();
        state.persist.peek().save_region(code);
    });

    // Save profile, goal and program whenever any of them changes.
    use_effect(move || {
        let (profile, goal, program) = (
            *state.profile.read(),
            *state.goal.read(),
            state.program.read().clone(),
        );
        state
            .persist
            .peek()
            .save_settings(&profile, &goal, &program);
    });

    rsx! {
        document::Title { "OpenMacro" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, minimum-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover" }
        document::Meta { name: "theme-color", content: "#0b1120" }
        // On Android the stylesheet is in the page's own head (see first_paint).
        if cfg!(not(feature = "mobile")) {
            document::Style { {font_face()} }
            document::Stylesheet { href: MAIN_CSS }
            document::Stylesheet { href: DASHBOARD_CSS }
            document::Stylesheet { href: DIARY_CSS }
            document::Stylesheet { href: EAT_OUT_CSS }
            document::Stylesheet { href: NEAR_COMPARE_CSS }
            document::Stylesheet { href: FAST_LOG_CSS }
            document::Stylesheet { href: PROGRESS_CSS }
            document::Stylesheet { href: START_CSS }
            document::Stylesheet { href: FEEDBACK_CSS }
            document::Stylesheet { href: SUPPORTER_CSS }
            document::Stylesheet { href: ICONS_CSS }
        }
        document::Link { rel: "icon", href: ICON }
        Router::<Route> {}
    }
}
