"""Preflight a GitHub release APK against the build inputs and Android CLI tools."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from android_library import check_library
from release_catalogues import APP, check_catalogues

ANDROID = "{http://schemas.android.com/apk/res/android}"
# ELF e_machine for arm64 and x86_64. An updater selects its asset by filename.
MACHINE = {"arm64-v8a": 183, "x86_64": 62}


def require(value, message):
    if not value:
        raise SystemExit(f"GitHub APK preflight failed. {message}")


def check_manifest(root, version, code):
    require(root.get("package") == "dev.openmacro.app", "Unexpected application ID")
    require(root.get(ANDROID + "versionName") == version and
            root.get(ANDROID + "versionCode") == code, "Version mismatch")
    sdk = root.find("uses-sdk")
    require(sdk is not None and sdk.get(ANDROID + "minSdkVersion") == "26",
            "Expected minimum API 26")
    app = root.find("application")
    require(app is not None, "Missing application")
    for flag in ("debuggable", "testOnly", "allowBackup"):
        default = "true" if flag == "allowBackup" else "false"
        require(app.get(ANDROID + flag, default) == "false", f"Check {flag}")
    permissions = {node.get(ANDROID + "name") for node in root
                   if node.tag.startswith("uses-permission")}
    require("android.permission.REQUEST_INSTALL_PACKAGES" in permissions,
            "Missing GitHub installer permission")
    for permission in ("MANAGE_EXTERNAL_STORAGE", "READ_EXTERNAL_STORAGE", "WRITE_EXTERNAL_STORAGE"):
        require(f"android.permission.{permission}" not in permissions, f"Unexpected {permission}")


def check_native(apk, abi):
    names = [n for n in apk.namelist() if n.startswith("lib/") and n.endswith(".so")]
    main = f"lib/{abi}/libmain.so"
    require(names.count(main) == 1, f"Expected one {main}")
    for name in names:
        require(name.startswith(f"lib/{abi}/"), f"Unexpected library {name}")
        data = apk.read(name)
        check_library(data, name)
        require(int.from_bytes(data[18:20], "little") == MACHINE[abi], f"Wrong CPU in {name}")
        if name == main:
            require(b"MANAGE_UNKNOWN_APP_SOURCES" in data and b"Check for updates" in data,
                    "Missing GitHub updater")
            require(b"Supporter preview" not in data, "Found development theme preview")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("apk", type=Path)
    parser.add_argument("abi", choices=MACHINE)
    args = parser.parse_args()
    require(args.apk.is_file(), f"File missing at {args.apk}")
    analyzer = shutil.which("apkanalyzer")
    if not analyzer:
        analyzer = Path(os.environ["ANDROID_HOME"]) / "cmdline-tools/latest/bin/apkanalyzer"
    manifest = subprocess.check_output([analyzer, "manifest", "print", args.apk])
    version = re.search(r'^version = "([^"]+)"', (APP / "Cargo.toml").read_text(), re.M)[1]
    code = subprocess.check_output(
        [Path(__file__).with_name("version-code.sh"), version], text=True
    ).strip()
    check_manifest(ET.fromstring(manifest), version, code)
    with ZipFile(args.apk) as apk:
        check_native(apk, args.abi)
        check_catalogues(apk)
    print(f"GitHub APK verified · {version} ({code}) · {args.abi} · "
          f"{args.apk.stat().st_size / 1048576:.1f} MiB")


if __name__ == "__main__":
    main()
