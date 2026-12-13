//! Keep a short path through linked screens. Tabs and external links start
//! their own navigation. No page positions or selections go into the diary.
use dioxus::prelude::*;
use dioxus::router::Navigator;

use super::Icon;
use crate::Route;

struct Step {
    from: Route,
    to: Route,
    scroll_y: f64,
}

#[derive(Default)]
struct Trail(Vec<Step>);

impl Trail {
    fn parent(&self, route: &Route) -> Option<&Route> {
        self.0
            .iter()
            .rev()
            .find(|step| &step.to == route)
            .map(|step| &step.from)
    }

    /// The Android WebView needs a history entry for every step back.
    /// A page replaces its caller in the DOM, so count the links here,
    /// independently of mount/unmount events for individual headers.
    #[cfg(any(target_os = "android", test))]
    fn depth(&self, route: &Route) -> usize {
        let (mut depth, mut page) = match self.0.iter().position(|step| &step.to == route) {
            Some(index) => (index + 1, self.0[0].from.clone()),
            None => (0, route.clone()),
        };
        while page != (Route::Dashboard {}) {
            page = section(&page);
            depth += 1;
        }
        depth
    }

    /// Existing parents restore their saved position. A different tab,
    /// fresh setup or a direct URL must never inherit a stale return path.
    fn arrive(&mut self, route: &Route) -> Option<f64> {
        if self.0.last().is_some_and(|step| &step.to == route) {
            return None;
        }
        let level = self.0.iter().rposition(|step| &step.from == route);
        let top = level.map(|index| self.0[index].scroll_y);
        self.0.truncate(level.unwrap_or_default());
        top
    }
}

/// Parent of a direct URL, or a page reached without an in-app link.
fn section(route: &Route) -> Route {
    match route {
        Route::PlanSection { .. } => Route::Plan {},
        Route::MoreSection { section } => super::more::parent(section),
        _ => Route::Dashboard {},
    }
}

fn go_back(nav: Navigator, trail: Signal<Trail>, route: &Route) {
    if trail.peek().parent(route).is_some() {
        nav.go_back();
    } else {
        nav.replace(section(route));
    }
}

pub(super) fn use_navigation(route: &Route, setup: bool) {
    let mut trail = use_context_provider(|| Signal::new(Trail::default()));
    #[cfg(target_os = "android")]
    {
        let nav = navigator();
        let current = route.clone();
        let back = use_callback(move |_| go_back(nav, trail, &current));
        crate::back::use_system_back(trail.read().depth(route), back);
    }
    use_effect(use_reactive((route, &setup), move |(route, setup)| {
        if setup {
            trail.write().0.clear();
        }
        let top = trail.write().arrive(&route).unwrap_or_default();
        document::eval(&format!(
            "delete document.documentElement.dataset.returnTop;
             window.scrollTo(0, {top});"
        ));
    }));
}

/// WebView can run a scrollY query after a shorter page has already mounted.
/// The click carries both coordinates from the same instant on the old page.
pub(super) fn use_open_page() -> Callback<(Route, MouseEvent)> {
    let nav = navigator();
    let from = use_route::<Route>();
    let mut trail = use_context::<Signal<Trail>>();
    use_callback(move |(to, event): (Route, MouseEvent)| {
        // A second tap may arrive before the caller unmounts.
        if trail.peek().0.last().is_some_and(|step| step.to != from) {
            return;
        }
        trail.write().0.push(Step {
            from: from.clone(),
            to: to.clone(),
            scroll_y: event.page_coordinates().y - event.client_coordinates().y,
        });
        nav.push(to);
    })
}

#[component]
pub(super) fn PageLink(
    to: Route,
    #[props(default)] class: String,
    #[props(default)] aria_label: Option<String>,
    children: Element,
) -> Element {
    let open = use_open_page();
    rsx! {
        Link {
            to: to.clone(), class, aria_label, onclick_only: true,
            onclick: move |event| open.call((to.clone(), event)),
            {children}
        }
    }
}

pub(super) fn use_parent() -> Option<Route> {
    let route = use_route::<Route>();
    let trail = use_context::<Signal<Trail>>();
    trail.read().parent(&route).cloned()
}

/// The header arrow and Android Back both pop a real link. Deep links
/// have no in-app caller, so use their normal section as the fallback.
#[component]
pub(super) fn BackLink(#[props(default)] caption: Option<String>) -> Element {
    let nav = navigator();
    let trail = use_context::<Signal<Trail>>();
    let route = use_route::<Route>();
    let to = trail
        .read()
        .parent(&route)
        .cloned()
        .unwrap_or_else(|| section(&route));
    let label = match &to {
        Route::Dashboard {} => "Back to dashboard".to_string(),
        Route::Plan {} => "Back to plan".to_string(),
        Route::More {} => "Back to More".to_string(),
        Route::Insight { metric } => match super::insight::title(metric) {
            Some(title) => format!("Back to {title}"),
            None => "Back".to_string(),
        },
        _ => "Back".to_string(),
    };
    rsx! {
        Link {
            to, class: if caption.is_some() { "diary-return" } else { "icon-btn" },
            aria_label: label, onclick_only: true, onclick: move |_| go_back(nav, trail, &route),
            Icon { name: "left" }
            if let Some(caption) = caption { "{caption}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(from: Route, to: Route, scroll_y: f64) -> Step {
        Step { from, to, scroll_y }
    }

    #[test]
    fn linked_pages_return_to_their_actual_parent() {
        let review = super::super::insight::route("week");
        let weight = super::super::insight::route("weight");
        let mut trail = Trail(vec![
            step(Route::Dashboard {}, review.clone(), 680.5),
            step(review.clone(), weight.clone(), 140.0),
        ]);
        assert_eq!(trail.arrive(&weight), None);
        assert_eq!(trail.parent(&weight), Some(&review));
        assert_eq!(trail.arrive(&review), Some(140.0));
        assert_eq!(trail.parent(&review), Some(&Route::Dashboard {}));
        assert_eq!(trail.arrive(&Route::Dashboard {}), Some(680.5));
        assert!(trail.0.is_empty());
    }

    #[test]
    fn android_counts_nested_pages_independently_of_their_headers() {
        let review = super::super::insight::route("week");
        let mut trail = Trail(vec![
            step(Route::Dashboard {}, review.clone(), 350.0),
            step(review.clone(), Route::FoodLog {}, 120.0),
        ]);
        assert_eq!(trail.depth(&Route::FoodLog {}), 2);
        assert_eq!(trail.depth(&review), 1);
        assert_eq!(trail.depth(&Route::Dashboard {}), 0);
        trail.arrive(&Route::Plan {});
        let weight = super::super::insight::route("weight");
        trail.0.push(step(Route::Plan {}, weight.clone(), 120.0));
        assert_eq!(trail.depth(&weight), 2);
        assert_eq!(trail.depth(&Route::Plan {}), 1);
        assert_eq!(trail.depth(&Route::FoodLog {}), 1);
    }

    #[test]
    fn switching_to_an_unrelated_tab_forgets_the_caller() {
        let mut trail = Trail(vec![step(
            super::super::insight::route("week"),
            Route::FoodLog {},
            430.0,
        )]);
        assert_eq!(trail.arrive(&Route::More {}), None);
        assert_eq!(trail.parent(&Route::FoodLog {}), None);
        assert_eq!(trail.arrive(&Route::FoodLog {}), None);
    }
}
