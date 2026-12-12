"""Run with python3 -m unittest discover -s scripts. No production data required."""

from contextlib import closing, redirect_stdout
from hashlib import sha256
from io import BytesIO, StringIO
from pathlib import Path
from shutil import copyfile
import sqlite3
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZIP_DEFLATED, ZipFile

from release_catalogues import check_catalogues


class CatalogueChecks(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.app = Path(tmp.name)
        self.package = self.app / "Example.app"
        self.assets = self.package / "assets"
        self.assets.mkdir(parents=True)
        self.foods = self.app / "assets/foods.db"
        self.foods.parent.mkdir()
        self.places = self.foods.with_name("places.db")
        self.menu = self.app / "data/chains/test.json"
        self.menu.parent.mkdir(parents=True)
        self.menu.write_text('{"id":"test","items":[{"id":"milk"}]}')
        for path in (self.foods, self.places):
            self.update(path, """
                CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
                INSERT INTO meta VALUES ('attribution', 'Test data');
            """)
        self.update(self.foods, """
            INSERT INTO meta VALUES ('built_at','2026-01-01'), ('schema_version','1');
            CREATE TABLE food(id INTEGER PRIMARY KEY, name TEXT, barcode TEXT);
            CREATE TABLE serving(grams REAL);
            CREATE VIRTUAL TABLE food_fts USING fts5(name,content='food',content_rowid='id');
            INSERT INTO food VALUES (1, 'Milk', '00012345');
            INSERT INTO serving VALUES (220);
            INSERT INTO food_fts(food_fts) VALUES ('rebuild');
        """)
        self.update(self.places, """
            INSERT INTO meta VALUES ('built','2026-01-01'), ('overture_release','example');
            CREATE TABLE place(chain TEXT);
            CREATE TABLE suburb(postcode TEXT);
            INSERT INTO place VALUES ('test'), (NULL);
            INSERT INTO suburb VALUES ('0800');
        """)

    def update(self, path, sql):
        with closing(sqlite3.connect(path)) as db:
            db.executescript(sql)
        copyfile(path, self.assets / f"{path.stem}-dxh123.db")

    def bundle(self, apk=False):
        stream = BytesIO()
        with ZipFile(stream, "w", ZIP_DEFLATED) as out:
            root = "assets/" if apk else "base/assets/"
            if apk:
                out.writestr("AndroidManifest.xml", b"test")
            for path in self.assets.iterdir():
                out.write(path, root + path.name)
            out.writestr("base/lib/arm64-v8a/libmain.so", b"other checks")
        return ZipFile(stream)

    def inspect(self, package):
        with redirect_stdout(StringIO()) as out:
            check_catalogues(package, self.app)
        return out.getvalue()

    def test_exact_hashes_for_files_and_bundle(self):
        before = {f: f.read_bytes() for f in self.assets.iterdir()}
        report = self.inspect(self.package)
        for contents in before.values():
            self.assertIn(sha256(contents).hexdigest(), report)
        with self.bundle() as bundle:
            self.assertEqual(report, self.inspect(bundle))
            self.assertEqual(bundle.read("base/lib/arm64-v8a/libmain.so"), b"other checks")
        self.assertEqual(before, {f: f.read_bytes() for f in self.assets.iterdir()})

    def reject(self, reason):
        with self.bundle() as bundle, self.bundle(apk=True) as apk:
            for package in (self.package, bundle, apk):
                with self.subTest(package=type(package).__name__):
                    with self.assertRaisesRegex(SystemExit, reason):
                        self.inspect(package)

    def test_github_apk_reads_only_root_assets(self):
        with self.bundle(apk=True) as apk:
            self.assertEqual(self.inspect(apk), self.inspect(self.package))
        with self.bundle() as bundle:
            stream = BytesIO()
            with ZipFile(stream, "w") as out:
                out.writestr("AndroidManifest.xml", b"test")
                for name in bundle.namelist():
                    out.writestr(name, bundle.read(name))
            with ZipFile(stream) as wrong:
                with self.assertRaisesRegex(SystemExit, "one foods database"):
                    self.inspect(wrong)

    def test_missing_or_duplicate_database(self):
        (self.assets / "places-second.db").touch()
        self.reject("one places database")
        for path in self.assets.glob("places-*.db"):
            path.unlink()
        self.reject("one places database")

    def test_wrong_version_truncation_or_trailing_bytes(self):
        data = self.foods.read_bytes()
        for bad in (b"x" + data[1:], data[:-1], data + b"x"):
            (self.assets / "foods-dxh123.db").write_bytes(bad)
            self.reject("differs|extra data")

    def test_corrupt_source_and_package(self):
        self.places.write_bytes(b"bad file")
        copyfile(self.places, self.assets / "places-dxh123.db")
        self.reject("verify places.db")

    def test_empty_search_index(self):
        self.update(self.foods, "INSERT INTO food_fts(food_fts) VALUES ('delete-all')")
        self.reject("verify foods.db")

    def test_missing_credits(self):
        self.update(self.places, "UPDATE meta SET value='' WHERE key='attribution'")
        self.reject("missing attribution")

    def test_no_postcodes(self):
        self.update(self.places, "UPDATE suburb SET postcode=NULL")
        self.reject("postcodes")

    def test_missing_or_empty_chain_menu(self):
        self.menu.write_text('{"id":"test","items":[]}')
        self.reject("missing chain menus")
        self.menu.unlink()
        self.reject("missing chain menus")


if __name__ == "__main__":
    unittest.main()
