//! Eat out near me: where to look from, and the places to eat around it.
//!
//! Builds with the `bundled-places` feature search `places.db`, built from
//! Overture Maps by `build-places-db` (see docs/EAT_OUT_NEAR_ME.md). The web
//! preview and other builds search a few sample places in Melbourne's CBD.
//! The user's position is only used here, on the device: it isn't saved or
//! sent anywhere.

use dioxus::prelude::*;
use openmacro_core::places::{Nearby, Place, Suburb};
use serde_json::Value;

/// Where to look from: the device's position or a suburb's centre.
#[derive(Debug, Clone, PartialEq)]
pub struct Origin {
    pub lat: f64,
    pub lon: f64,
    /// "you", or a suburb's label: "Fitzroy VIC 3065".
    pub label: String,
}

/// The Near me view's state. It's kept for the session, outside the sheet,
/// so a menu opened from it comes back to it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NearMe {
    /// The Eat out tab shows places near you rather than the chain list.
    pub open: bool,
    pub origin: Option<Origin>,
    /// The place being looked at.
    pub place: Option<Nearby>,
    /// The filter chips that are on.
    pub filters: Vec<crate::near_filter::Filter>,
    /// What's typed in the search box.
    pub query: String,
}

pub static NEAR_ME: GlobalSignal<NearMe> = Signal::global(NearMe::default);

#[cfg(not(target_arch = "wasm32"))]
pub use openmacro_foods::places::PlacesDb as PlacesDatabase;

/// The web preview has no SQLite.
#[cfg(target_arch = "wasm32")]
pub struct PlacesDatabase;

#[cfg(all(not(target_arch = "wasm32"), feature = "bundled-places"))]
mod bundled {
    use dioxus::prelude::*;

    /// Built with `build-places-db`; see docs/EAT_OUT_NEAR_ME.md.
    pub static PLACES_DB: Asset = asset!("/assets/places.db");
}

/// iOS has a readable bundle path. Open the SQLite asset in place.
/// Android's asset manager needs a separate copy.
pub async fn open_bundled() -> Option<PlacesDatabase> {
    #[cfg(all(target_os = "ios", feature = "bundled-places"))]
    {
        use dioxus::logger::tracing::warn;

        let path = dioxus::asset_resolver::asset_path(bundled::PLACES_DB)
            .map_err(|e| warn!("could not find the places database: {e}"))
            .ok()?;
        let db = PlacesDatabase::open(&path)
            .map_err(|e| warn!("could not open the places database: {e}"))
            .ok()?;
        crate::ios_storage::remove_legacy_cache("places");
        return Some(db);
    }
    #[cfg(all(
        not(any(target_arch = "wasm32", target_os = "ios")),
        feature = "bundled-places"
    ))]
    {
        use std::hash::{Hash, Hasher};

        use dioxus::logger::tracing::warn;

        let dir = crate::persist::no_backup_dir()?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bundled::PLACES_DB.to_string().hash(&mut hasher);
        let path = dir.join(format!("places-{:016x}.db", hasher.finish()));
        if !path.exists() {
            let bytes = dioxus::asset_resolver::read_asset_bytes(&bundled::PLACES_DB)
                .await
                .map_err(|e| warn!("could not read the bundled places database: {e}"))
                .ok()?;
            std::fs::create_dir_all(&dir).ok()?;
            let partial = path.with_extension("partial");
            std::fs::write(&partial, &bytes)
                .and_then(|_| std::fs::rename(&partial, &path))
                .map_err(|e| warn!("could not install the places database: {e}"))
                .ok()?;
            // Remove copies from earlier builds.
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let file = entry.file_name().to_string_lossy().into_owned();
                if file.starts_with("places-") && entry.path() != path {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        return PlacesDatabase::open(&path)
            .map_err(|e| warn!("could not open the places database: {e}"))
            .ok();
    }
    #[allow(unreachable_code)]
    None
}

/// Places near the point, nearest first, and how far the search looked.
pub fn nearby(db: Option<&PlacesDatabase>, lat: f64, lon: f64) -> (f64, Vec<Nearby>) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(db) = db {
        return db.nearby(lat, lon).unwrap_or_default();
    }
    let _ = db;
    let samples = samples();
    openmacro_core::places::widening(|radius| {
        openmacro_core::places::within(&samples, lat, lon, radius)
    })
}

/// Suburbs whose name or postcode starts with `query`, the busiest first.
pub fn suburbs(db: Option<&PlacesDatabase>, query: &str, limit: usize) -> Vec<Suburb> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(db) = db {
        return db.suburbs(query, limit).unwrap_or_default();
    }
    let _ = db;
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    SAMPLE_SUBURBS
        .iter()
        .filter(|(name, _, postcode, ..)| {
            name.to_lowercase().starts_with(&query) || postcode.starts_with(&query)
        })
        .take(limit)
        .map(|&(name, state, postcode, lat, lon)| Suburb {
            name: name.into(),
            state: Some(state.into()),
            postcode: Some(postcode.into()),
            lat,
            lon,
        })
        .collect()
}

/// Who to credit for the places, or `None` for the built-in sample.
pub fn attribution(db: Option<&PlacesDatabase>) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(db) = db {
        return db.meta("attribution").ok().flatten();
    }
    let _ = db;
    None
}

/// A link that opens directions to the place in the phone's maps app:
/// Apple Maps on iPhone, Google Maps elsewhere.
pub fn directions_url(place: &Place) -> String {
    if cfg!(target_os = "ios") {
        format!(
            "https://maps.apple.com/?daddr={:.6},{:.6}&q={}",
            place.lat,
            place.lon,
            url_encode(&place.name)
        )
    } else {
        format!(
            "https://www.google.com/maps/dir/?api=1&destination={:.6},{:.6}",
            place.lat, place.lon
        )
    }
}

fn url_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Why the device's position couldn't be read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LocationError {
    /// The user said no, now or before.
    Denied,
    /// It was allowed, but no position came.
    Unavailable,
    /// The web view has no location at all.
    Unsupported,
}

impl LocationError {
    pub fn message(self) -> &'static str {
        match self {
            LocationError::Denied => {
                "OpenMacro isn't allowed to use your location. You can allow it in your phone's settings, or choose a suburb instead."
            }
            LocationError::Unavailable => {
                "Couldn't find where you are just now. Try again, or choose a suburb."
            }
            LocationError::Unsupported => {
                "Your location isn't available here. Choose a suburb instead."
            }
        }
    }
}

/// Reads the device's position once, asking the user the first time.
/// Approximate is plenty for places within walking distance, and a recent
/// position is fine.
///
/// iOS reads it with Core Location. The web view's location would ask
/// twice, the second time in the name of "index.html", and WebKit has no
/// public way to skip that. Elsewhere the web view reads it: on Android,
/// wry asks Android for the permission.
pub async fn current_position() -> Result<(f64, f64), LocationError> {
    #[cfg(target_os = "ios")]
    if let Some(found) = ios::current_position().await {
        return found;
    }
    // A low-accuracy request on Android only asks the network location
    // provider, which can have nothing (no Google location service, or an
    // emulator); then ask again with GPS. With approximate permission only,
    // Android still blurs the answer.
    const LOCATE_JS: &str = r#"
        if (!navigator.geolocation) return { error: 0 };
        const locate = (enableHighAccuracy, timeout) =>
            new Promise((resolve, reject) =>
                navigator.geolocation.getCurrentPosition(resolve, reject, {
                    enableHighAccuracy,
                    timeout,
                    maximumAge: 300000,
                }));
        try {
            let p;
            try {
                p = await locate(false, 8000);
            } catch (e) {
                if (e && e.code === 1) throw e;
                p = await locate(true, 20000);
            }
            return { lat: p.coords.latitude, lon: p.coords.longitude };
        } catch (e) {
            return { error: e && e.code ? e.code : 2 };
        }
    "#;
    let reply: Value = document::eval(LOCATE_JS)
        .await
        .map_err(|_| LocationError::Unsupported)?;
    match (reply["lat"].as_f64(), reply["lon"].as_f64()) {
        (Some(lat), Some(lon)) => Ok((lat, lon)),
        _ => Err(match reply["error"].as_u64() {
            Some(0) => LocationError::Unsupported,
            Some(1) => LocationError::Denied,
            _ => LocationError::Unavailable,
        }),
    }
}

/// The device's position from Core Location, on iOS.
#[cfg(target_os = "ios")]
mod ios {
    use std::cell::RefCell;

    use futures_channel::oneshot;
    use objc2::rc::Retained;
    use objc2::runtime::{NSObject, ProtocolObject};
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_core_location::{
        CLAuthorizationStatus, CLLocation, CLLocationManager, CLLocationManagerDelegate,
        kCLLocationAccuracyHundredMeters,
    };
    use objc2_foundation::{NSArray, NSError, NSObjectProtocol};

    use super::LocationError;

    type Reply = Result<(f64, f64), LocationError>;

    /// Core Location's "denied" error code (kCLErrorDenied).
    const ERROR_DENIED: isize = 1;

    struct Ivars {
        reply: RefCell<Option<oneshot::Sender<Reply>>>,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "OpenMacroLocationDelegate"]
        #[ivars = Ivars]
        struct LocationDelegate;

        unsafe impl NSObjectProtocol for LocationDelegate {}

        unsafe impl CLLocationManagerDelegate for LocationDelegate {
            /// Called when the manager is made and when the user answers.
            #[unsafe(method(locationManagerDidChangeAuthorization:))]
            fn did_change_authorization(&self, manager: &CLLocationManager) {
                self.next_step(manager);
            }

            #[unsafe(method(locationManager:didUpdateLocations:))]
            fn did_update_locations(
                &self,
                _manager: &CLLocationManager,
                locations: &NSArray<CLLocation>,
            ) {
                if let Some(location) = locations.lastObject() {
                    // SAFETY: a CLLocation from Core Location always has a coordinate.
                    let c = unsafe { location.coordinate() };
                    self.send(Ok((c.latitude, c.longitude)));
                }
            }

            #[unsafe(method(locationManager:didFailWithError:))]
            fn did_fail(&self, _manager: &CLLocationManager, error: &NSError) {
                self.send(Err(if error.code() == ERROR_DENIED {
                    LocationError::Denied
                } else {
                    LocationError::Unavailable
                }));
            }
        }
    );

    impl LocationDelegate {
        fn new(mtm: MainThreadMarker, reply: oneshot::Sender<Reply>) -> Retained<Self> {
            let this = mtm.alloc::<Self>().set_ivars(Ivars {
                reply: RefCell::new(Some(reply)),
            });
            // SAFETY: NSObject's init, on a freshly allocated object.
            unsafe { msg_send![super(this), init] }
        }

        /// Asks the user if they haven't been asked, then asks for one
        /// position once allowed.
        fn next_step(&self, manager: &CLLocationManager) {
            // SAFETY: plain Core Location calls on the main thread, where the
            // manager was made.
            unsafe {
                match manager.authorizationStatus() {
                    CLAuthorizationStatus::NotDetermined => manager.requestWhenInUseAuthorization(),
                    CLAuthorizationStatus::AuthorizedWhenInUse
                    | CLAuthorizationStatus::AuthorizedAlways => manager.requestLocation(),
                    _ => self.send(Err(LocationError::Denied)),
                }
            }
        }

        /// Answers once; later calls are ignored.
        fn send(&self, reply: Reply) {
            if let Some(tx) = self.ivars().reply.borrow_mut().take() {
                let _ = tx.send(reply);
            }
        }
    }

    /// `None` off the main thread, where Core Location can't be used from
    /// here; the web view is asked instead.
    pub async fn current_position() -> Option<Reply> {
        let mtm = MainThreadMarker::new()?;
        let (tx, rx) = oneshot::channel();
        let delegate = LocationDelegate::new(mtm, tx);
        // SAFETY: Core Location calls on the main thread. The manager only
        // holds the delegate weakly, so both live until the answer comes.
        let manager = unsafe {
            let manager = CLLocationManager::new();
            manager.setDesiredAccuracy(kCLLocationAccuracyHundredMeters);
            manager.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            manager
        };
        delegate.next_step(&manager);
        let reply = rx.await.unwrap_or(Err(LocationError::Unavailable));
        // SAFETY: as above.
        unsafe { manager.setDelegate(None) };
        drop(delegate);
        Some(reply)
    }
}

/// Sample places around Melbourne Central, from Overture Maps (release
/// 2026-11-18.0), for the web preview and builds without places.db.
const SAMPLES: &[(&str, f64, f64, &str, Option<&str>)] = &[
    (
        "Grill'd Melbourne Central",
        -37.810113,
        144.962914,
        "Burgers",
        Some("grilld"),
    ),
    (
        "Schnitz Melbourne Central",
        -37.809896,
        144.962938,
        "Schnitzel",
        Some("schnitz"),
    ),
    (
        "Oporto Melbourne Central",
        -37.81058,
        144.962593,
        "Chicken",
        Some("oporto"),
    ),
    (
        "Nando's Swanston Walk",
        -37.810291,
        144.964085,
        "Chicken",
        Some("nandos"),
    ),
    (
        "Hungry Jack's",
        -37.81012,
        144.961483,
        "Burgers",
        Some("hungry-jacks"),
    ),
    ("KFC", -37.80899, 144.963359, "Chicken", Some("kfc")),
    (
        "Guzman y Gomez - Swanston St.",
        -37.811168,
        144.964248,
        "Mexican",
        Some("guzman-y-gomez"),
    ),
    (
        "Domino's Pizza Lonsdale St.",
        -37.811694,
        144.964065,
        "Pizza",
        Some("dominos"),
    ),
    (
        "McDonald's",
        -37.811784,
        144.964656,
        "Burgers",
        Some("mcdonalds"),
    ),
    (
        "Subway",
        -37.808048,
        144.960092,
        "Sandwiches",
        Some("subway"),
    ),
    (
        "Zambrero",
        -37.815908,
        144.963538,
        "Mexican",
        Some("zambrero"),
    ),
    ("Nosh", -37.810797, 144.963175, "Poke & bowls", None),
    (
        "Fishbowl",
        -37.810797,
        144.964825,
        "Salads",
        Some("thisbowl"),
    ),
    (
        "Soul Origin",
        -37.80953,
        144.963741,
        "Café",
        Some("soul-origin"),
    ),
    (
        "Sushi Hub",
        -37.807794,
        144.959972,
        "Sushi",
        Some("sushi-hub"),
    ),
    (
        "Boost Juice",
        -37.810327,
        144.96332,
        "Juice & smoothies",
        Some("boost-juice"),
    ),
    (
        "Betty's Burgers",
        -37.815883,
        144.963773,
        "Burgers",
        Some("bettys-burgers"),
    ),
    ("Pause & Sip", -37.810295, 144.963002, "Café", None),
    (
        "Shujinko Melbourne Central",
        -37.81023,
        144.962799,
        "Japanese",
        None,
    ),
    ("HB Village", -37.811296, 144.960837, "Vietnamese", None),
    ("Makoto", -37.810343, 144.962808, "Sushi", None),
    ("Bowls Baby", -37.813217, 144.970352, "Healthy", None),
    ("Thailander", -37.810172, 144.962307, "Thai", None),
    (
        "Top Juice Melbourne Central",
        -37.810382,
        144.962763,
        "Juice & smoothies",
        None,
    ),
    ("Gong De Lin", -37.811842, 144.965037, "Vegetarian", None),
];

/// Suburbs for the sample: name, state, postcode and centre.
const SAMPLE_SUBURBS: &[(&str, &str, &str, f64, f64)] = &[
    ("Melbourne", "VIC", "3000", -37.8136, 144.9642),
    ("Carlton", "VIC", "3053", -37.7998, 144.9673),
    ("Fitzroy", "VIC", "3065", -37.7992, 144.9791),
];

fn samples() -> Vec<Place> {
    SAMPLES
        .iter()
        .enumerate()
        .map(|(i, &(name, lat, lon, kind, chain))| Place {
            id: i as i64 + 1,
            name: name.into(),
            lat,
            lon,
            kind: kind.into(),
            chain: chain.map(Into::into),
            suburb: Some("Melbourne".into()),
            website: None,
            hours: SAMPLE_HOURS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, h)| h.to_string()),
            vegetarian: kind == "Vegetarian" || name == "Zambrero",
        })
        .collect()
}

/// The samples' opening hours, as OpenStreetMap had them in December 2026.
const SAMPLE_HOURS: &[(&str, &str)] = &[
    (
        "Schnitz Melbourne Central",
        "Mo-Th 10:00-20:00; Fr 10:00-19:00; Sa 10:00-20:00; Su 10:00-19:00",
    ),
    ("Hungry Jack's", "24/7"),
    ("Subway", "Mo-Su 08:00-22:00"),
    ("Zambrero", "Su-Th 11:00-22:00; Fr,Sa 11:00-23:00"),
    ("Bowls Baby", "Mo-Fr 09:00-15:00; Sa-Su closed; PH closed"),
    (
        "Betty's Burgers",
        "Mo-We,Su 10:30-22:00; Th 10:30-22:30; Fr-Sa 10:30-23:30; PH off",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_search_like_the_database() {
        let (radius, found) = nearby(None, -37.8102, 144.9628);
        assert_eq!(radius, 2_000.0);
        assert_eq!(found.len(), SAMPLES.len());
        assert_eq!(found[0].place.name, "Shujinko Melbourne Central");
        // Every sample chain has a menu.
        for n in &found {
            if let Some(id) = &n.place.chain {
                assert!(crate::eat_out::chain(id).is_some(), "{id}");
            }
        }
        assert_eq!(suburbs(None, "fitz", 5)[0].label(), "Fitzroy VIC 3065");
        assert!(suburbs(None, " ", 5).is_empty());
        assert_eq!(suburbs(None, "30", 2).len(), 2);
        assert_eq!(suburbs(None, " 3065 ", 6)[0].label(), "Fitzroy VIC 3065");
        // Every sample's hours can be read.
        for (name, hours) in SAMPLE_HOURS {
            assert!(SAMPLES.iter().any(|s| s.0 == *name), "{name}");
            assert!(
                openmacro_core::hours::Hours::parse(hours).is_some(),
                "{hours}"
            );
        }
    }

    #[test]
    fn directions_open_the_maps_app() {
        let place = &samples()[0];
        let url = directions_url(place);
        if cfg!(target_os = "ios") {
            assert!(
                url.starts_with("https://maps.apple.com/?daddr=-37.810113,144.962914&q=Grill%27d")
            );
        } else {
            assert_eq!(
                url,
                "https://www.google.com/maps/dir/?api=1&destination=-37.810113,144.962914"
            );
        }
    }
}
