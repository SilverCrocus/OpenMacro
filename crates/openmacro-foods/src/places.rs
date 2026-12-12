//! Places to eat in Australia, for Eat out near me: one SQLite file,
//! `places.db`, built from Overture Maps by `build-places-db` (see
//! docs/EAT_OUT_NEAR_ME.md).
//!
//! Everything is looked up on the device: the user's position never leaves
//! it. A search takes the box around the position from the indexed `lat` and
//! `lon` columns, then works out each place's exact distance.

use std::path::Path;

pub use openmacro_core::places::{
    EARTH_RADIUS_M, ENOUGH, Nearby, Place, RADII_M, Suburb, distance_m,
};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};

pub type Result<T> = rusqlite::Result<T>;

const SCHEMA: &str = "
CREATE TABLE place (
    id      INTEGER PRIMARY KEY,
    name    TEXT NOT NULL,
    lat     REAL NOT NULL,
    lon     REAL NOT NULL,
    kind    TEXT NOT NULL,
    chain   TEXT,
    suburb  TEXT,
    website TEXT,
    hours   TEXT,
    vegetarian INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE suburb (
    name     TEXT NOT NULL,
    state    TEXT,
    postcode TEXT,
    lat      REAL NOT NULL,
    lon      REAL NOT NULL,
    places   INTEGER NOT NULL
);
CREATE TABLE meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
";

/// The places database, opened read-only.
pub struct PlacesDb {
    conn: Connection,
}

impl PlacesDb {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        Ok(Self { conn })
    }

    pub fn from_connection(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT count(*) FROM place", [], |r| r.get(0))
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
            .optional()
    }

    /// Places within `radius_m` of the point, nearest first.
    pub fn within(&self, lat: f64, lon: f64, radius_m: f64) -> Result<Vec<Nearby>> {
        let dlat = (radius_m / EARTH_RADIUS_M).to_degrees();
        // Degrees of longitude shrink towards the poles.
        let dlon = dlat / lat.to_radians().cos().abs().max(0.01);
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, name, lat, lon, kind, chain, suburb, website, hours, vegetarian
             FROM place WHERE lat BETWEEN ?1 AND ?2 AND lon BETWEEN ?3 AND ?4",
        )?;
        let candidates: Vec<Place> = stmt
            .query_map(
                params![lat - dlat, lat + dlat, lon - dlon, lon + dlon],
                place,
            )?
            .collect::<Result<_>>()?;
        Ok(openmacro_core::places::within(
            &candidates,
            lat,
            lon,
            radius_m,
        ))
    }

    /// Places near the point, nearest first: within 2 km, or out to 5 or
    /// 10 km when fewer than [`ENOUGH`] are closer. Also says how far it
    /// looked.
    pub fn nearby(&self, lat: f64, lon: f64) -> Result<(f64, Vec<Nearby>)> {
        let mut error = None;
        let found = openmacro_core::places::widening(|radius| {
            self.within(lat, lon, radius).unwrap_or_else(|e| {
                error = Some(e);
                Vec::new()
            })
        });
        match error {
            Some(e) => Err(e),
            None => Ok(found),
        }
    }

    /// Prefix search by name or postcode, busiest first. Dedupe before
    /// applying the display limit, including for older bundled databases.
    pub fn suburbs(&self, query: &str, limit: usize) -> Result<Vec<Suburb>> {
        let query = query.trim();
        if query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let sql = if query.bytes().all(|c| c.is_ascii_digit()) {
            "SELECT name, state, postcode, lat, lon FROM suburb
             WHERE postcode LIKE ?1 ESCAPE '\\' ORDER BY places DESC, name, state, postcode"
        } else {
            "SELECT name, state, postcode, lat, lon FROM suburb
             WHERE name LIKE ?1 ESCAPE '\\' ORDER BY places DESC, name, state, postcode"
        };
        let mut stmt = self.conn.prepare_cached(sql)?;
        let pattern = format!(
            "{}%",
            query
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let mut rows = stmt.query([pattern])?;
        let mut results = Vec::new();
        let mut seen = std::collections::HashSet::new();
        while let Some(row) = rows.next()? {
            let address: String = row.get(0)?;
            let state: Option<String> = row.get(1)?;
            let postcode: Option<String> = row.get(2)?;
            let name = suburb_name(&address, state.as_deref());
            let key = (
                name.to_lowercase(),
                state.as_deref().map(str::to_uppercase),
                postcode.clone(),
            );
            if !name.is_empty() && seen.insert(key) {
                results.push(Suburb {
                    name,
                    state,
                    postcode,
                    lat: row.get(3)?,
                    lon: row.get(4)?,
                });
                if results.len() == limit {
                    break;
                }
            }
        }
        Ok(results)
    }
}

/// Remove a repeated state or country at the end of an address, keeping
/// distinct names such as "Melbourne CBD" and "Melbourne Airport".
fn suburb_name(address: &str, state: Option<&str>) -> String {
    let mut parts: Vec<_> = address
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() > 1
        && parts
            .last()
            .is_some_and(|s| s.eq_ignore_ascii_case("Australia"))
    {
        parts.pop();
    }
    if parts.len() > 1
        && parts
            .last()
            .is_some_and(|s| state.is_some_and(|v| s.eq_ignore_ascii_case(v)))
    {
        parts.pop();
    }
    parts.join(", ")
}

fn place(r: &Row) -> Result<Place> {
    Ok(Place {
        id: r.get(0)?,
        name: r.get(1)?,
        lat: r.get(2)?,
        lon: r.get(3)?,
        kind: r.get(4)?,
        chain: r.get(5)?,
        suburb: r.get(6)?,
        website: r.get(7)?,
        hours: r.get(8)?,
        vegetarian: r.get::<_, i64>(9)? != 0,
    })
}

/// A place as `build-places-db` writes it, with the state and postcode its
/// suburb is grouped by. The place's `id` is given when it's written.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceRecord {
    pub place: Place,
    pub state: Option<String>,
    pub postcode: Option<String>,
}

/// Writes a new places database.
pub struct PlacesDbWriter {
    conn: Connection,
}

impl PlacesDbWriter {
    pub fn create(path: &Path) -> Result<Self> {
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        Self::init(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(SCHEMA)?;
        conn.execute_batch("BEGIN")?;
        // The suburbs are grouped from this, then it's dropped.
        conn.execute_batch(
            "CREATE TEMP TABLE place_area (suburb TEXT, state TEXT, postcode TEXT, lat REAL, lon REAL)",
        )?;
        Ok(Self { conn })
    }

    pub fn insert(&mut self, record: &PlaceRecord) -> Result<()> {
        let p = &record.place;
        self.conn
            .prepare_cached(
                "INSERT INTO place (name, lat, lon, kind, chain, suburb, website, hours, vegetarian)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?
            .execute(params![
                p.name,
                p.lat,
                p.lon,
                p.kind,
                p.chain,
                p.suburb,
                p.website,
                p.hours,
                i64::from(p.vegetarian)
            ])?;
        if p.suburb.is_some() {
            self.conn
                .prepare_cached("INSERT INTO place_area VALUES (?1, ?2, ?3, ?4, ?5)")?
                .execute(params![
                    p.suburb,
                    record.state,
                    record.postcode,
                    p.lat,
                    p.lon
                ])?;
        }
        Ok(())
    }

    /// Groups the suburbs, adds the indexes and `meta`, and compacts the file.
    pub fn finish(self, meta: &[(&str, &str)]) -> Result<Connection> {
        let conn = self.conn;
        // One row per suburb name and state, at the postcode with the most
        // places: sources often give a city's name ("Melbourne") to places
        // in its suburbs, under their own postcodes. The centre is the
        // average of that postcode's places; `places` counts them all. A
        // suburb without a state goes when one with the name has a state.
        conn.execute_batch(
            "INSERT INTO suburb (name, state, postcode, lat, lon, places)
             SELECT suburb, state, postcode, lat, lon, total FROM (
                 SELECT suburb, state, postcode, avg(lat) AS lat, avg(lon) AS lon,
                        sum(count(*)) OVER (PARTITION BY suburb, state) AS total,
                        row_number() OVER (PARTITION BY suburb, state ORDER BY count(*) DESC) AS n
                 FROM place_area GROUP BY suburb, state, postcode)
             WHERE n = 1;
             DELETE FROM suburb WHERE state IS NULL
                 AND name IN (SELECT name FROM suburb WHERE state IS NOT NULL);
             DROP TABLE place_area;
             CREATE INDEX place_lat_lon ON place (lat, lon);
             CREATE INDEX suburb_name ON suburb (name COLLATE NOCASE);",
        )?;
        {
            let mut stmt =
                conn.prepare("INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)")?;
            for (k, v) in meta {
                stmt.execute([k, v])?;
            }
        }
        conn.execute_batch("COMMIT; ANALYZE; VACUUM;")?;
        Ok(conn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, lat: f64, lon: f64, chain: Option<&str>, suburb: &str) -> PlaceRecord {
        PlaceRecord {
            place: Place {
                id: 0,
                name: name.into(),
                lat,
                lon,
                kind: "Burgers".into(),
                chain: chain.map(Into::into),
                suburb: Some(suburb.into()),
                website: None,
                hours: Some("Mo-Fr 07:00-15:00".into()),
                vegetarian: chain.is_none(),
            },
            state: Some("VIC".into()),
            postcode: Some("3000".into()),
        }
    }

    fn db(records: &[PlaceRecord]) -> PlacesDb {
        let mut w = PlacesDbWriter::in_memory().unwrap();
        for r in records {
            w.insert(r).unwrap();
        }
        PlacesDb::from_connection(w.finish(&[("source", "test")]).unwrap())
    }

    #[test]
    fn nearby_sorts_by_distance_and_widens() {
        // About 1.1 km, 3.3 km and 8.9 km north of the origin.
        let db = db(&[
            record("Far", -37.72, 144.96, None, "Coburg"),
            record("Near", -37.79, 144.96, Some("grilld"), "Carlton"),
            record("Mid", -37.77, 144.96, None, "Brunswick"),
        ]);
        let (radius, found) = db.nearby(-37.80, 144.96).unwrap();
        // Fewer than ENOUGH places anywhere, so it looks the whole way out.
        assert_eq!(radius, 10_000.0);
        let names: Vec<&str> = found.iter().map(|n| n.place.name.as_str()).collect();
        assert_eq!(names, ["Near", "Mid", "Far"]);
        assert_eq!(found[0].place.chain.as_deref(), Some("grilld"));
        assert_eq!(found[0].place.hours.as_deref(), Some("Mo-Fr 07:00-15:00"));
        assert!(!found[0].place.vegetarian);
        assert!(found[1].place.vegetarian);
        assert!(found[0].place.id > 0);
        assert!((found[0].metres - 1_112.0).abs() < 20.0);
        assert_eq!(db.within(-37.80, 144.96, 2_000.0).unwrap().len(), 1);
    }

    #[test]
    fn variants_do_not_hide_distinct_locations_or_change_the_busiest_centre() {
        let db = db(&[]);
        db.conn
            .execute_batch(
                "INSERT INTO suburb VALUES
             ('Richmond','VIC','3121',-37.819,145.000,81),
             ('RICHMOND','VIC','3121',-37.825,144.994,4),
             ('Richmond, VIC, Australia','VIC','3121',-37.84,145.1,3),
             ('Richmond','NSW','2753',-33.598,150.753,2),
             ('Richmond Hill','NSW','2480',-28.787,153.342,1),
             ('Richmond','VIC','3000',-37.8,145.1,1)",
            )
            .unwrap();
        let found = db.suburbs(" rich ", 2).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].label(), "Richmond VIC 3121");
        assert_eq!(found[0].lat, -37.819);
        assert_eq!(found[1].label(), "Richmond NSW 2753");
        assert_eq!(db.suburbs("Rich", 6).unwrap().len(), 4);
        assert_eq!(db.suburbs("3121", 6).unwrap().len(), 1);
        assert!(db.suburbs("Rich", 0).unwrap().is_empty());
    }

    #[test]
    fn postcode_keeps_leading_zeroes_and_distinct_suburbs() {
        let db = db(&[]);
        db.conn
            .execute_batch(
                "INSERT INTO suburb VALUES
             ('Darwin City,','NT','0800',-12.46,130.84,5),
             ('Darwin Waterfront','NT','0800',-12.47,130.85,1)",
            )
            .unwrap();
        let found = db.suburbs(" 080 ", 6).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].label(), "Darwin City NT 0800");
        assert_eq!(found[1].name, "Darwin Waterfront");
        assert!(db.suburbs("08%", 6).unwrap().is_empty());
        assert!(db.suburbs("D_r", 6).unwrap().is_empty());
        assert_eq!(
            suburb_name("Melbourne,Beaumaris", Some("VIC")),
            "Melbourne, Beaumaris"
        );
        assert_eq!(suburb_name("Melbourne CBD", Some("VIC")), "Melbourne CBD");
    }

    #[test]
    fn suburbs_by_prefix_with_their_centre() {
        let db = db(&[
            record("One", -37.80, 144.97, None, "Fitzroy"),
            record("Two", -37.82, 144.99, None, "Fitzroy"),
            record("Three", -37.78, 144.95, None, "Fitzroy North"),
        ]);
        let found = db.suburbs("fitz", 5).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "Fitzroy");
        assert!((found[0].lat + 37.81).abs() < 1e-9);
        assert_eq!(found[0].label(), "Fitzroy VIC 3000");
        assert!(db.suburbs("%", 5).unwrap().is_empty());
        assert_eq!(db.meta("source").unwrap().as_deref(), Some("test"));
        assert_eq!(db.count().unwrap(), 3);
    }
}
