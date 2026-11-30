#!/usr/bin/env python3
"""Extracts opening hours and vegetarian tags for Australia's places to eat
from OpenStreetMap.

Reads Geofabrik's Australia extract and writes the food places that have
`opening_hours`, `diet:vegetarian` or `diet:vegan` to a CSV for
build-places-db, which matches them to Overture's places by name and
distance. Places mapped as buildings (ways) are placed at the average of
their nodes.

Usage: python3 scripts/places/extract-osm.py <australia-latest.osm.pbf> [out.csv]
Download the extract from
https://download.geofabrik.de/australia-oceania/australia-latest.osm.pbf.
Needs DuckDB's Python package (`pip install duckdb`). OpenStreetMap data is
ODbL; see docs/FOOD_DATA.md.
"""

from __future__ import annotations

import sys
from pathlib import Path

import duckdb

ROOT = Path(__file__).resolve().parent.parent.parent
AMENITIES = ("restaurant", "cafe", "fast_food", "food_court", "pub", "ice_cream", "bar", "biergarten")


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    pbf = Path(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "data/raw/places/osm-au.csv"
    out.parent.mkdir(parents=True, exist_ok=True)

    con = duckdb.connect()
    con.execute("INSTALL spatial; LOAD spatial;")
    amenities = ", ".join(f"'{a}'" for a in AMENITIES)
    con.execute(
        f"""
        CREATE TEMP TABLE food AS
        SELECT kind, id, lat, lon, refs,
               tags['name'] AS name,
               tags['opening_hours'] AS opening_hours,
               tags['diet:vegetarian'] AS diet_vegetarian,
               tags['diet:vegan'] AS diet_vegan
        FROM ST_ReadOSM('{pbf}')
        WHERE kind IN ('node', 'way')
          AND tags['amenity'] IN ({amenities})
          AND tags['name'] IS NOT NULL
          AND (tags['opening_hours'] IS NOT NULL
               OR tags['diet:vegetarian'] IS NOT NULL
               OR tags['diet:vegan'] IS NOT NULL)
        """
    )
    # Ways have no position of their own: average their nodes.
    con.execute(
        f"""
        CREATE TEMP TABLE way_nodes AS
        SELECT id, lat, lon FROM ST_ReadOSM('{pbf}')
        WHERE kind = 'node'
          AND id IN (SELECT unnest(refs) FROM food WHERE kind = 'way')
        """
    )
    con.execute(
        f"""
        COPY (
            SELECT name, round(lat, 6) AS lat, round(lon, 6) AS lon,
                   opening_hours, diet_vegetarian, diet_vegan
            FROM food WHERE kind = 'node'
            UNION ALL
            SELECT f.name, round(avg(n.lat), 6), round(avg(n.lon), 6),
                   any_value(f.opening_hours), any_value(f.diet_vegetarian), any_value(f.diet_vegan)
            FROM food f, unnest(f.refs) AS r(ref) JOIN way_nodes n ON n.id = r.ref
            WHERE f.kind = 'way'
            GROUP BY f.id, f.name
            ORDER BY 1
        ) TO '{out}' (FORMAT csv, HEADER)
        """
    )
    count = con.execute(f"SELECT count(*) FROM read_csv('{out}')").fetchone()[0]
    print(f"{count} places written to {out}")


if __name__ == "__main__":
    main()
