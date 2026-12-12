#!/usr/bin/env python3
"""Inspect the actual release bundle. Requires Google's bundletool JAR and Java."""
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
ANDROID = "{http://schemas.android.com/apk/res/android}"


def require(condition, message):
    if not condition:
        raise SystemExit(f"Play preflight failed. {message}")


def check_library(data, name):
    # ELF64 little-endian program headers. Check every loadable segment.
    require(data[:6] == b"\x7fELF\x02\x01", f"Expected ELF64 in {name}")
    offset = struct.unpack_from("<Q", data, 32)[0]
    size, count = struct.unpack_from("<HH", data, 54)
    loads = 0
    for i in range(count):
        pos = offset + i * size
        if struct.unpack_from("<I", data, pos)[0] == 1:
            loads += 1
            align = struct.unpack_from("<Q", data, pos + 48)[0]
            require(align >= 16384, f"{name} has a {align}-byte load alignment")
    require(loads, f"No loadable segments in {name}")
    for marker in (b"MANAGE_UNKNOWN_APP_SOURCES", b"api.github.com/repos/",
                   b"Check for updates", b"Supporter preview"):
        require(marker not in data, f"Unexpected {marker!r} in {name}")


def main(bundle):
    jar = os.environ.get("BUNDLETOOL_JAR")
    require(jar and Path(jar).is_file(), "Set BUNDLETOOL_JAR to the bundletool JAR.")
    require(bundle.is_file(), f"File missing at {bundle}")

    def bt(*args):
        return subprocess.check_output(
            ["java", "-jar", jar, *args, f"--bundle={bundle}"], text=True
        )

    bt("validate")
    root = ET.fromstring(bt("dump", "manifest"))
    config = json.loads(bt("dump", "config"))
    app = root.find("application")
    require(app is not None, "Missing application")
    version = re.search(r'^version = "([^"]+)"', (
        ROOT / "crates/openmacro-app/Cargo.toml").read_text(), re.M)[1]
    code = subprocess.check_output(
        [str(ROOT / "scripts/version-code.sh"), version], text=True
    ).strip()
    require(root.get("package") == "dev.openmacro.app", "Unexpected application ID")
    require(root.get(ANDROID + "versionName") == version and
            root.get(ANDROID + "versionCode") == code, "Version mismatch")
    sdk = int(root.find("uses-sdk").get(ANDROID + "targetSdkVersion"))
    require(sdk >= 36, "Update target SDK to 36 or higher")
    for flag in ("debuggable", "testOnly", "usesCleartextTraffic", "allowBackup"):
        default = "true" if flag in ("allowBackup", "usesCleartextTraffic") else "false"
        require(app.get(ANDROID + flag, default) == "false", f"Check {flag}")
    require(app.get(ANDROID + "networkSecurityConfig") == "@xml/network_security_config",
            "Dioxus requires the loopback network configuration")
    forbidden = {"REQUEST_INSTALL_PACKAGES", "INSTALL_PACKAGES", "QUERY_ALL_PACKAGES",
                 "READ_EXTERNAL_STORAGE", "MANAGE_EXTERNAL_STORAGE"}
    for permission in root:
        if permission.tag.startswith("uses-permission"):
            name = permission.get(ANDROID + "name", "").split(".")[-1]
            require(name not in forbidden, f"Unexpected permission {name}")
    native = config["optimizations"]["uncompressNativeLibraries"]
    require(native.get("alignment") == "PAGE_ALIGNMENT_16K", "16 KB alignment required")
    with ZipFile(bundle) as archive:
        files = archive.namelist()
        for database in ("foods", "places"):
            names = [f for f in files if f.startswith(f"base/assets/{database}-") and f.endswith(".db")]
            require(len(names) == 1 and archive.getinfo(names[0]).file_size > 0,
                    f"Expected one bundled {database} database")
        require("base/lib/arm64-v8a/libmain.so" in files, "Missing arm64 library")
        for name in files:
            if name.startswith("base/lib/") and name.endswith(".so"):
                check_library(archive.read(name), name)
    print(f"Play preflight passed for {version} ({code}) · API {sdk} · "
          f"{bundle.stat().st_size / 1048576:.1f} MiB · 16 KB alignment")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 scripts/check-play.py path/to/app.aab")
    main(Path(sys.argv[1]))
