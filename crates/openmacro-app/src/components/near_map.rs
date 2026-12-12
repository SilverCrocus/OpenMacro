//! The map in Eat out near me: OpenFreeMap's vector tiles drawn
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

/// The label holds the best dish's energy including its unit. Places without
/// dish data still get a tappable dot.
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
const MAP_JS: &str = r##"
let el = null;
for (let i = 0; i < 120 && !(el = document.getElementById("near-map")); i++) {
    await new Promise((r) => requestAnimationFrame(r));
}
if (!el) return;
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
if (!el.isConnected) return;

const scheme = matchMedia("(prefers-color-scheme: dark)");
const styleUrl = (theme) => {
    const dark = theme === "dark" || (theme === "system" && scheme.matches);
    return "https://tiles.openfreemap.org/styles/" + (dark ? "dark" : "positron");
};
// The app's colours, read again after a theme change.
const colour = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();

// A rounded pill, stretched around each chain's label.
const pill = (selected) => {
    const r = 2, w = 44, h = 28, rad = 12 * r;
    const c = document.createElement("canvas");
    c.width = w * r; c.height = h * r;
    const g = c.getContext("2d");
    g.fillStyle = colour(selected ? "--brand" : "--bg");
    g.strokeStyle = colour(selected ? "--brand" : "--muted");
    g.lineWidth = r;
    g.beginPath();
    g.roundRect(r / 2, r / 2, (w - 1) * r, (h - 1) * r, rad);
    g.fill();
    g.stroke();
    return {
        image: g.getImageData(0, 0, w * r, h * r),
        options: {
            pixelRatio: r,
            stretchX: [[rad, w * r - rad]],
            stretchY: [[rad, h * r - rad]],
            content: [0, 0, w * r, h * r],
        },
    };
};

let map = null, style = null, last = null, fitted = null, loaded = false, you = null, foldTimer;

const data = () => ({
    type: "FeatureCollection",
    features: last.pins.map((p, rank) => {
        const selected = p.id === last.selected;
        const label = p.label || "";
        return {
            type: "Feature",
            geometry: { type: "Point", coordinates: [p.lon, p.lat] },
            properties: {
                id: p.id, selected, chain: !!label,
                image: selected ? "pin-selected" : "pin-pill",
                label: selected ? label : label.split(" ")[0],
                rank: selected ? -1 : rank,
            },
        };
    }),
});

// The pins, added again whenever the style is replaced (a theme change).
const addLayers = () => {
    // Give the monochrome dark basemap the same contrast as the sheet.
    // Only adjust known OpenFreeMap layers, leaving the data and credits intact.
    if (styleUrl(last.theme).endsWith("/dark")) {
        for (const { id, type } of map.getStyle().layers) {
            if (type === "background") map.setPaintProperty(id, "background-color", "#1d2b43");
            if (type === "fill") {
                if (id === "building") map.setPaintProperty(id, "fill-color", "#152238");
                if (id === "water") map.setPaintProperty(id, "fill-color", "#224d74");
                if (id === "landuse_park") map.setPaintProperty(id, "fill-color", "#184341");
            }
            if (type === "line" && id.startsWith("highway_")) {
                const road = id.includes("casing") ? "#273955" : "#425473";
                map.setPaintProperty(id, "line-color", road);
            }
            if (type === "symbol" && id.startsWith("highway_name")) {
                map.setPaintProperty(id, "text-color", "#aabbd3");
                map.setPaintProperty(id, "text-halo-color", "#1d2b43");
            }
        }
    }
    for (const name of ["pin-pill", "pin-selected"]) {
        const p = pill(name === "pin-selected");
        map.addImage(name, p.image, p.options);
    }
    map.addSource("places", { type: "geojson", data: data() });
    map.addLayer({
        id: "place-dots",
        type: "circle",
        source: "places",
        layout: { "circle-sort-key": ["case", ["get", "selected"], 1, 0] },
        paint: {
            "circle-radius": ["case", ["get", "selected"], 7, 5],
            "circle-color": ["case", ["get", "selected"], colour("--brand"), colour("--muted")],
            "circle-stroke-width": 2,
            "circle-stroke-color": colour("--surface"),
        },
    });
    // Keep the selection first in collision order, then follow the list's ranking.
    map.addLayer({
        id: "place-labels",
        type: "symbol",
        source: "places",
        filter: ["get", "chain"],
        layout: {
            "text-field": ["get", "label"],
            "text-font": ["Noto Sans Bold"],
            "text-size": 13,
            "text-anchor": "bottom",
            "text-offset": [0, -0.9],
            "icon-image": ["get", "image"],
            "icon-text-fit": "both",
            "icon-text-fit-padding": [7, 11, 7, 11],
            "icon-anchor": "bottom",
            "symbol-sort-key": ["get", "rank"],
        },
        paint: {
            "text-color": ["case", ["get", "selected"], colour("--accent-ink"), colour("--text")],
        },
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
    map.fitBounds(bounds, { padding: 46, maxZoom: 16, duration: animate ? 400 : 0 });
};

const showYou = () => {
    if (!last.you) {
        you?.remove();
        you = null;
    } else if (you) {
        you.setLngLat([last.lon, last.lat]);
    } else {
        const dot = document.createElement("div");
        dot.className = "map-you";
        dot.style.pointerEvents = "none";
        you = new lib.Marker({ element: dot }).setLngLat([last.lon, last.lat]).addTo(map);
    }
};

// Prefer an exact hit on a visible pill or dot. For a near miss, measure
// from the centre of the symbol, which is above the dot for energy labels.
const pick = (e) => {
    if (!map.getLayer("place-dots")) return;
    const layers = ["place-labels", "place-dots"];
    const direct = map.queryRenderedFeatures(e.point, { layers });
    if (direct.length) {
        dioxus.send({ pick: direct[0].properties.id });
        return;
    }
    const reach = 16;
    const box = [[e.point.x - reach, e.point.y - reach], [e.point.x + reach, e.point.y + reach]];
    const found = map.queryRenderedFeatures(box, { layers });
    if (!found.length) return;
    const nearest = found.reduce((best, f) => {
        const q = map.project(f.geometry.coordinates);
        const offset = f.layer.id === "place-labels" ? 19 : 0;
        const d = (q.x - e.point.x) ** 2 + (q.y - offset - e.point.y) ** 2;
        return !best || d < best.d ? { f, d } : best;
    }, null).f;
    dioxus.send({ pick: nearest.properties.id });
};

// With the System theme, follow the phone's light or dark setting.
const updateStyle = () => {
    if (!map || !last) return;
    const url = styleUrl(last.theme);
    if (url !== style) {
        map.setStyle(url, { diff: false });
        style = url;
    }
};

const update = (msg) => {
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
                crossSourceCollisions: false,
                dragRotate: false,
                pitchWithRotate: false,
                touchPitch: false,
            });
        } catch (e) {
            dioxus.send({ error: "unsupported", detail: String(e) });
            return false;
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
        foldTimer = setTimeout(fold, 6000);
        style = url;
    } else if (url !== style) {
        updateStyle();
    } else if (map.getSource("places")) {
        map.getSource("places").setData(data());
    }
    showYou();
    // Preserve pan and zoom when changing the selected dish or filtering.
    const key = msg.lat + "," + msg.lon;
    if (fitted !== key) {
        fit(false);
        fitted = key;
    }
    return true;
};

scheme.addEventListener("change", updateStyle);
try {
    while (el.isConnected) {
        const msg = await dioxus.recv();
        if (!msg || msg.close || !el.isConnected) break;
        if (msg.fit) {
            fit(true);
        } else if (msg.centre) {
            if (map && last) {
                map.easeTo({ center: [last.lon, last.lat], zoom: Math.max(map.getZoom(), 15), duration: 400 });
            }
        } else if (!update(msg)) break;
    }
} finally {
    scheme.removeEventListener("change", updateStyle);
    clearTimeout(foldTimer);
    you?.remove();
    map?.remove();
}
"##;

/// The map highlights the `selected` pin and marks the user's location when
/// `you` is set. Tapping a pin calls `on_pick` with its id. With
/// `on_locate`, a *Centre on me* button calls it to find the user again.
#[component]
pub fn NearMap(
    lat: f64,
    lon: f64,
    you: bool,
    pins: Vec<Pin>,
    #[props(default)] selected: Option<i64>,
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
    let update = json!({
        "lat": lat,
        "lon": lon,
        "you": you,
        "theme": theme,
        "selected": selected,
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
                p { class: "muted small", role: "status", "The map needs the internet. Switch to List to browse nearby places." }
            },
            Some(Problem::Unsupported) => rsx! {
                p { class: "muted small", role: "status", "This device can't show the map. Switch to List to browse nearby places." }
            },
            None => rsx! {},
        }
    }
}
