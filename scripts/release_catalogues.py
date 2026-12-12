"""Verify the offline data in a mobile package against this checkout's inputs."""

from contextlib import closing
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
from tempfile import TemporaryDirectory
from zipfile import BadZipFile, ZipFile

APP = Path(__file__).resolve().parents[1] / "crates/openmacro-app"


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def check_foods(db, meta):
    require(meta.get("schema_version") == "1", "unexpected food schema")
    require(meta.get("built_at"), "missing food build date")
    foods, codes = db.execute("SELECT count(*), count(nullif(barcode, '')) FROM food").fetchone()
    require(foods and codes, "no foods or barcodes")
    require(db.execute("SELECT 1 FROM serving WHERE grams > 0 LIMIT 1").fetchone(),
            "no serving sizes")
    # FTS5 with external content can report the right row count with an empty
    # index. Rank 1 compares the tokens to the underlying food table as well.
    db.execute("INSERT INTO food_fts(food_fts, rank) VALUES ('integrity-check', 1)")
    return f"{meta['built_at']} · {foods:,} foods · {codes:,} barcodes"


def check_places(db, meta, menus):
    require(meta.get("built") and meta.get("overture_release"), "missing place build or release")
    places = db.execute("SELECT count(*) FROM place").fetchone()[0]
    suburbs, postcodes = db.execute(
        "SELECT count(*), count(nullif(postcode, '')) FROM suburb"
    ).fetchone()
    require(places and suburbs and postcodes, "no places, suburbs or postcodes")
    links = {row[0] for row in db.execute("SELECT DISTINCT chain FROM place WHERE chain IS NOT NULL")}
    require(links, "no links from restaurants to chain menus")
    available = set()
    for path in menus.glob("*.json"):
        menu = json.loads(path.read_text(encoding="utf-8"))
        require(isinstance(menu, dict) and isinstance(menu.get("id"), str),
                f"invalid menu ID in {path.name}")
        if isinstance(menu.get("items"), list) and menu["items"]:
            available.add(menu["id"])
    missing = links - available
    require(not missing, f"missing chain menus for {sorted(missing)}")
    return (f"{meta['built']} · Overture {meta['overture_release']} · {places:,} places · "
            f"{suburbs:,} suburbs · {len(links)} menus")


def bundled_stream(package, name):
    if isinstance(package, ZipFile):
        # Play bundles put assets inside the base module. The APK installer
        # reads only assets at the root, so never fall back to the other path.
        root = "assets" if "AndroidManifest.xml" in package.namelist() else "base/assets"
        prefix = f"{root}/{name}-"
        matches = [path for path in package.namelist()
                   if path.startswith(prefix) and path.endswith(".db")
                   and path.count("/") == prefix.count("/")]
        require(len(matches) == 1, f"expected one {name} database")
        return package.open(matches[0])
    matches = list((package / "assets").glob(f"{name}-*.db"))
    require(len(matches) == 1 and matches[0].is_file(), f"expected one {name} database")
    return matches[0].open("rb")


def copy_matching(package, source, scratch):
    """Stream the exact bytes. Never change the package or the build inputs."""
    digest = sha256()
    with source.open("rb") as original, bundled_stream(package, source.stem) as bundled:
        with scratch.open("wb") as copy:
            for block in iter(lambda: original.read(1024 * 1024), b""):
                require(block == bundled.read(len(block)),
                        f"bundle differs from {source.name}, check the inputs and rebuild")
                digest.update(block)
                copy.write(block)
            require(not bundled.read(1), f"bundle has extra data in {source.name}")
    return digest.hexdigest()


def inspect_one(package, app, name):
    # The FTS5 integrity command needs a writable database. Only open a
    # temporary, byte-matched copy, including for a signed iPhone app.
    with TemporaryDirectory() as folder:
        scratch = Path(folder) / f"{name}.db"
        digest = copy_matching(package, app / "assets" / scratch.name, scratch)
        with closing(sqlite3.connect(scratch)) as db:
            require(db.execute("PRAGMA quick_check").fetchall() == [("ok",)], "failed quick_check")
            meta = dict(db.execute("SELECT key, value FROM meta"))
            require(meta.get("attribution", "").strip(), "missing attribution")
            if name == "foods":
                info = check_foods(db, meta)
            else:
                info = check_places(db, meta, app / "data/chains")
            return f"{name}.db · {info}\nSHA-256 {digest}\n{meta['attribution']}"


def check_catalogues(package, app=APP):
    """Accept an iPhone app directory or an open APK or App Bundle ZipFile."""
    for name in ("foods", "places"):
        try:
            print(inspect_one(package, app, name))
        except (OSError, ValueError, sqlite3.Error, BadZipFile) as exc:
            raise SystemExit(f"Could not verify {name}.db in this build. {exc}") from exc
