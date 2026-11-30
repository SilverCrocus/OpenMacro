//! Builds places.db, the places to eat in Australia for Eat out near me.
//!
//! ```text
//! build-places-db <overture-au.csv> <out.db> --release <overture release>
//!     [--osm <osm-au.csv>] [--chains <dir>]
//! ```
//!
//! The CSV comes from `scripts/places/extract-overture.py`. `--osm` adds
//! opening hours and vegetarian tags from `scripts/places/extract-osm.py`'s
//! CSV. `--chains` is the
//! folder of chain menus (default `crates/openmacro-app/data/chains`), checked
//! so every chain a branch can match has a menu. See docs/EAT_OUT_NEAR_ME.md.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use openmacro_foods::import::{self, places};
use openmacro_foods::places::PlacesDbWriter;

fn main() -> import::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let positional: Vec<&String> = args
        .iter()
        .enumerate()
        .filter(|(i, a)| !a.starts_with("--") && (*i == 0 || !args[i - 1].starts_with("--")))
        .map(|(_, a)| a)
        .collect();
    let (Some(csv), Some(out), Some(release)) =
        (positional.first(), positional.get(1), flag("--release"))
    else {
        return Err("usage: build-places-db <overture-au.csv> <out.db> --release <overture release> [--osm <osm-au.csv>] [--chains <dir>]".into());
    };
    let chains = PathBuf::from(
        flag("--chains").unwrap_or_else(|| "crates/openmacro-app/data/chains".into()),
    );
    for (id, _, _) in places::CHAINS {
        if !chains.join(format!("{id}.json")).exists() {
            return Err(format!("no menu for chain {id} in {}", chains.display()).into());
        }
    }

    let start = Instant::now();
    let (mut records, read) = places::read(Path::new(csv.as_str()))?;
    let osm = match flag("--osm") {
        Some(path) => Some(places::read_osm(Path::new(&path))?),
        None => None,
    };
    if let Some(osm) = &osm {
        let with_hours = places::join_osm(&mut records, osm);
        println!(
            "Opening hours for {with_hours} places from {} OpenStreetMap places",
            osm.len()
        );
    } else {
        places::join_osm(&mut records, &[]);
    }
    let mut writer = PlacesDbWriter::create(Path::new(out.as_str()))?;
    let mut by_chain: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &records {
        writer.insert(r)?;
        *by_kind.entry(r.place.kind.as_str()).or_default() += 1;
        if let Some(c) = &r.place.chain {
            *by_chain.entry(c.as_str()).or_default() += 1;
        }
    }
    let built = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let attribution = if osm.is_some() {
        format!(
            "Overture Maps Foundation, overturemaps.org (release {release}); opening hours © OpenStreetMap contributors (ODbL)"
        )
    } else {
        format!("Overture Maps Foundation, overturemaps.org (release {release})")
    };
    writer.finish(&[
        ("overture_release", release.as_str()),
        ("built", built.as_str()),
        ("attribution", attribution.as_str()),
    ])?;

    let size = std::fs::metadata(out.as_str())?.len();
    println!(
        "{} places from {read} rows, {:.1} MB, in {:.1}s",
        records.len(),
        size as f64 / 1_048_576.0,
        start.elapsed().as_secs_f64()
    );
    println!("Chain branches: {by_chain:?}");
    let mut kinds: Vec<_> = by_kind.into_iter().collect();
    kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
    println!("Kinds: {kinds:?}");
    Ok(())
}
