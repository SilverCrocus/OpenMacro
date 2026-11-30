//! The map above Eat out near me's list: OpenFreeMap's vector tiles drawn
//! by MapLibre GL JS (bundled in `assets/maplibre`), with a pin for each
//! place in the list.
//!
//! The map itself lives in the web view. Rust sends it the pins, the place
//! looked from and the theme, and hears back which pin was tapped. Only the
//! map pictures come from the internet (tiles.openfreemap.org): the places
//! and the user's position aren't sent anywhere, though the tiles loaded
//! show OpenFreeMap the area on screen.

use dioxus::prelude::*;
use serde_json::{Value, json};

use super::Icon;

static MAPLIBRE: Asset = asset!("/assets/maplibre", AssetOptions::folder());

/// One place on the map. Places with a `label` (chain branches, with their
/// best pick's energy) show it on an accent-coloured pill when there's room;
/// the rest are dots.
#[derive(Debug, Clone, PartialEq)]
pub struct Pin {
    pub id: i64,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub label: Option<String>,
}

/// Why the map isn't showing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Problem {
    /// The library or WebGL wouldn't start.
    Unsupported,
    /// The map's style or tiles didn't load, most likely offline.
    Offline,
}

/// Runs in the web view for as long as the map is shown. It loads MapLibre,
/// makes the map on the first message, updates the pins on each one, and
/// sends back `{ pick: id }` when a pin is tapped. The pins are map layers,
/// so MapLibre hides labels that would overlap rather than piling them up.
const MAP_JS: &str = r#"
const base = new URL(BASE, location.href).href.replace(/\/$/, "");
if (!document.getElementById("maplibre-css")) {
    const link = document.createElement("link");
    link.id = "maplibre-css";
    link.rel = "stylesheet";
    link.href = base + "/maplibre-gl.css";
    document.head.appendChild(link);
}
let lib;
try {
    lib = await import(base + "/maplibre-gl.mjs");
    lib.setWorkerUrl(base + "/maplibre-gl-worker.mjs");
} catch (e) {
    dioxus.send({ error: "unsupported", detail: String(e) });
    return;
}
let el = null;
for (let i = 0; i < 120 && !(el = document.getElementById("near-map")); i++) {
    await new Promise((r) => requestAnimationFrame(r));
}
if (!el) return;

const styleUrl = (theme) => {
    const dark = theme === "dark"
        || (theme === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
    return "https://tiles.openfreemap.org/styles/" + (dark ? "dark" : "positron");
};
// The app's colours, read again after a theme change.
const colour = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();

// A rounded pill, stretched around each chain's label.
const pill = () => {
    // Corners of 8 px leave a stretchable middle in both directions.
    const r = 2, w = 40, h = 24, rad = 8 * r;
    const c = document.createElement("canvas");
    c.width = w * r; c.height = h * r;
    const g = c.getContext("2d");
    g.fillStyle = colour("--accent");
    g.beginPath();
    g.roundRect(0, 0, w * r, h * r, rad);
    g.fill();
    return {
        image: g.getImageData(0, 0, w * r, h * r),
        options: {
            pixelRatio: r,
            stretchX: [[rad, w * r - rad]],
            stretchY: [[rad, h * r - rad]],
            content: [rad, 4 * r, w * r - rad, h * r - 4 * r],
        },
    };
};

let map = null, style = null, last = null, fitted = null, loaded = false, you = null;

const data = () => ({
    type: "FeatureCollection",
    features: (last ? last.pins : []).map((p, rank) => ({
        type: "Feature",
        geometry: { type: "Point", coordinates: [p.lon, p.lat] },
        properties: { id: p.id, label: p.label || "", chain: !!p.label, rank },
    })),
});

// The pins, added again whenever the style is replaced (a theme change).
const addLayers = () => {
    const p = pill();
    if (map.hasImage("pin-pill")) map.removeImage("pin-pill");
    map.addImage("pin-pill", p.image, p.options);
    map.addSource("places", { type: "geojson", data: data() });
    map.addLayer({
        id: "place-dots",
        type: "circle",
        source: "places",
        paint: {
            "circle-radius": ["case", ["get", "chain"], 6, 5],
            "circle-color": ["case", ["get", "chain"], colour("--accent"), colour("--muted")],
            "circle-stroke-width": 2,
            "circle-stroke-color": colour("--surface"),
        },
    });
    // Labels that would overlap are hidden, nearest kept; zooming in shows them.
    map.addLayer({
        id: "place-labels",
        type: "symbol",
        source: "places",
        filter: ["get", "chain"],
        layout: {
            "text-field": ["get", "label"],
            "text-font": ["Noto Sans Bold"],
            "text-size": 12,
            "text-anchor": "bottom",
            "text-offset": [0, -0.9],
            "icon-image": "pin-pill",
            "icon-text-fit": "both",
            "icon-text-fit-padding": [3, 8, 3, 8],
            "icon-anchor": "bottom",
            "symbol-sort-key": ["get", "rank"],
        },
        paint: { "text-color": colour("--accent-ink") },
    });
};

const fit = (animate) => {
    if (!map || !last) return;
    const points = last.pins.map((p) => [p.lon, p.lat]).concat([[last.lon, last.lat]]);
    if (points.length < 2) {
        map.jumpTo({ center: [last.lon, last.lat], zoom: 15 });
        return;
    }
    const bounds = new lib.LngLatBounds(points[0], points[0]);
    points.forEach((p) => bounds.extend(p));
    map.fitBounds(bounds, { padding: 40, maxZoom: 16, duration: animate ? 400 : 0 });
};

const showYou = () => {
    if (you) { you.remove(); you = null; }
    if (last && last.you) {
        const dot = document.createElement("div");
        dot.className = "map-you";
        you = new lib.Marker({ element: dot }).setLngLat([last.lon, last.lat]).addTo(map);
    }
};

// A tap picks the nearest label within reach of a finger, or else the
// nearest dot. Before the style has loaded there's nothing to pick.
const pick = (e) => {
    if (!map.getLayer("place-dots")) return;
    const reach = 16;
    const box = [[e.point.x - reach, e.point.y - reach], [e.point.x + reach, e.point.y + reach]];
    const found = map.queryRenderedFeatures(box, { layers: ["place-labels", "place-dots"] });
    if (!found.length) return;
    const labels = found.filter((f) => f.layer.id === "place-labels");
    const nearest = (fs) => fs.reduce((best, f) => {
        const q = map.project(f.geometry.coordinates);
        const d = (q.x - e.point.x) ** 2 + (q.y - e.point.y) ** 2;
        return !best || d < best.d ? { f, d } : best;
    }, null).f;
    dioxus.send({ pick: nearest(labels.length ? labels : found).properties.id });
};

// With the System theme, follow the phone's light or dark setting.
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    if (!map || !last || last.theme !== "system") return;
    const url = styleUrl(last.theme);
    if (url !== style) {
        map.setStyle(url);
        style = url;
    }
});

while (true) {
    const msg = await dioxus.recv();
    if (msg.close) break;
    if (msg.fit) { fit(true); continue; }
    // Centre on the place looked from (the user), at street level or closer.
    if (msg.centre) {
        if (map && last) {
            map.easeTo({ center: [last.lon, last.lat], zoom: Math.max(map.getZoom(), 15), duration: 400 });
        }
        continue;
    }
    last = msg;
    const url = styleUrl(msg.theme);
    if (!map) {
        try {
            map = new lib.Map({
                container: el,
                style: url,
                center: [msg.lon, msg.lat],
                zoom: 15,
                attributionControl: { compact: true },
                dragRotate: false,
                pitchWithRotate: false,
                touchPitch: false,
            });
        } catch (e) {
            dioxus.send({ error: "unsupported", detail: String(e) });
            break;
        }
        map.touchZoomRotate.disableRotation();
        map.on("style.load", addLayers);
        // Loaded: clears a message from an error on the way, such as a
        // tile that failed before the rest arrived.
        map.on("load", () => { loaded = true; dioxus.send({ ok: true }); });
        // Errors before the first load mean no style or tiles (offline);
        // a missing tile later isn't worth a message.
        map.on("error", (e) => {
            if (!loaded) dioxus.send({ error: "offline", detail: String((e && e.error && e.error.message) || e) });
        });
        map.on("click", pick);
        // The credit shows when the map opens, then folds to its (i) button
        // after the first move or a few seconds, so it doesn't hide the map.
        const fold = () => el.querySelector(".maplibregl-ctrl-attrib")?.classList.remove("maplibregl-compact-show");
        map.once("movestart", fold);
        setTimeout(fold, 6000);
        style = url;
    } else if (url !== style) {
        map.setStyle(url);
        style = url;
    } else if (map.getSource("places")) {
        map.getSource("places").setData(data());
    }
    showYou();
    const key = msg.lat + "," + msg.lon;
    if (fitted !== key) {
        fit(false);
        fitted = key;
    }
}
if (you) you.remove();
if (map) map.remove();
"#;

/// The map, with a pin for each of `pins` and a dot where the user is when
/// `you` is set. Tapping a pin calls `on_pick` with its id. With
/// `on_locate`, a *Centre on me* button calls it to find the user again.
#[component]
pub fn NearMap(
    lat: f64,
    lon: f64,
    you: bool,
    pins: Vec<Pin>,
    on_pick: EventHandler<i64>,
    #[props(default)] on_locate: Option<EventHandler<()>>,
) -> Element {
    let mut problem = use_signal(|| None::<Problem>);
    let eval = use_hook(|| {
        let base = serde_json::to_string(&MAPLIBRE.to_string()).unwrap_or_default();
        document::eval(&MAP_JS.replacen("BASE", &base, 1))
    });
    use_future(move || async move {
        let mut eval = eval;
        while let Ok(msg) = eval.recv::<Value>().await {
            if let Some(id) = msg["pick"].as_i64() {
                on_pick.call(id);
            }
            if msg["ok"] == json!(true) {
                problem.set(None);
            }
            match msg["error"].as_str() {
                Some("unsupported") => problem.set(Some(Problem::Unsupported)),
                Some(_) => problem.set(Some(Problem::Offline)),
                None => {}
            }
        }
    });
    use_drop(move || {
        let _ = eval.send(json!({ "close": true }));
    });

    let theme = crate::prefs::PREFS().theme.code();
    // Nearest first: where labels would overlap, the nearest is kept.
    let update = json!({
        "lat": lat,
        "lon": lon,
        "you": you,
        "theme": theme,
        "pins": pins.iter().map(|p| json!({
            "id": p.id,
            "name": p.name,
            "lat": p.lat,
            "lon": p.lon,
            "label": p.label,
        })).collect::<Vec<_>>(),
    })
    .to_string();
    use_effect(use_reactive!(|(update)| {
        if let Ok(value) = serde_json::from_str::<Value>(&update) {
            let _ = eval.send(value);
        }
    }));

    rsx! {
        div { class: "near-map-wrap",
            div { id: "near-map", role: "region", aria_label: "Map of places nearby" }
            div { class: "near-map-buttons",
                if let Some(locate) = on_locate {
                    button {
                        class: "icon-btn",
                        aria_label: "Centre on me",
                        onclick: move |_| {
                            // Centre now, and look again: if the user has
                            // moved, the list and map follow.
                            let _ = eval.send(json!({ "centre": true }));
                            locate.call(());
                        },
                        Icon { name: "locate" }
                    }
                }
                button {
                    class: "icon-btn",
                    aria_label: "Show all places on the map",
                    onclick: move |_| {
                        let _ = eval.send(json!({ "fit": true }));
                    },
                    Icon { name: "fit" }
                }
            }
        }
        match problem() {
            Some(Problem::Offline) => rsx! {
                p { class: "muted small", "The map needs the internet. The list below still works." }
            },
            Some(Problem::Unsupported) => rsx! {
                p { class: "muted small", "The map can't show on this phone. The list below still works." }
            },
            None => rsx! {},
        }
    }
}
