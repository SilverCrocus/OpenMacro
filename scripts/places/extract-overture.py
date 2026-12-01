#!/usr/bin/env python3
"""Extracts Australia's food and drink places from Overture Maps.

Reads the Places theme of one Overture release straight from Overture's
public S3 bucket (no account needed) and writes the places in Australia
whose taxonomy is food_and_drink to a CSV file for build-places-db. DuckDB
reads only the parts of the GeoParquet files whose bounding boxes overlap
Australia, so it downloads a fraction of the theme.

Usage: python3 scripts/places/extract-overture.py <release> [out.csv]
e.g.   python3 scripts/places/extract-overture.py 2026-11-18.0
Releases are listed at https://docs.overturemaps.org/release/latest/.
Needs DuckDB's Python package (`pip install duckdb`).
"""

from __future__ import annotations

import sys
from pathlib import Path

import duckdb

ROOT = Path(__file__).resolve().parent.parent.parent
# Australia, its islands and Tasmania; the country check below drops the
# bits of Papua New Guinea, Indonesia and New Zealand inside the box.
WEST, EAST, SOUTH, NORTH = 112.9, 153.7, -43.7, -10.6


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    release = sys.argv[1]
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "data/raw/places/overture-au.csv"
    out.parent.mkdir(parents=True, exist_ok=True)

    con = duckdb.connect()
    con.execute("INSTALL httpfs; LOAD httpfs; INSTALL spatial; LOAD spatial; SET s3_region = 'us-west-2';")
    source = f"s3://overturemaps-us-west-2/release/{release}/theme=places/type=place/*"
    con.execute(
        f"""
        COPY (
            SELECT
                id,
                names."primary" AS name,
                round(ST_Y(geometry), 6) AS lat,
                round(ST_X(geometry), 6) AS lon,
                basic_category,
                taxonomy."primary" AS category,
                array_to_string(taxonomy.hierarchy, '>') AS hierarchy,
                brand.wikidata AS brand_wikidata,
                brand.names."primary" AS brand_name,
                round(confidence, 3) AS confidence,
                operating_status,
                websites[1] AS website,
                phones[1] AS phone,
                addresses[1].locality AS locality,
                addresses[1].postcode AS postcode,
                addresses[1].region AS region
            FROM read_parquet('{source}')
            WHERE bbox.xmin BETWEEN {WEST} AND {EAST}
              AND bbox.ymin BETWEEN {SOUTH} AND {NORTH}
              AND addresses[1].country = 'AU'
              AND taxonomy.hierarchy[1] = 'food_and_drink'
            ORDER BY id
        ) TO '{out}' (FORMAT csv, HEADER)
        """
    )
    count = con.execute(f"SELECT count(*) FROM read_csv('{out}')").fetchone()[0]
    print(f"{count} places written to {out}")


if __name__ == "__main__":
    main()
