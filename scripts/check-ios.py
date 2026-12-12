#!/usr/bin/env python3
"""Inspect a built OpenMacro.app before signing. Requires Xcode, no credentials."""
import argparse
import json
from pathlib import Path
import plistlib
import re
import sqlite3
import subprocess


ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "crates/openmacro-app"


def require(condition, message):
    if not condition:
        raise SystemExit(f"iPhone preflight failed. {message}")


def read_plist(file):
    require(file.is_file(), f"Missing {file.name}")
    return plistlib.loads(file.read_bytes())


def command(*args):
    result = subprocess.run(args, capture_output=True, text=True)
    require(result.returncode == 0, result.stderr.strip() or f"{args[0]} failed")
    return result.stdout.strip()


def check_databases(app):
    for name in ("foods", "places"):
        files = list((app / "assets").glob(f"{name}-*.db"))
        require(len(files) == 1, f"Expected one bundled {name} database")
        require(files[0].stat().st_size > 0, f"Empty {name} database")
        db = sqlite3.connect(f"{files[0].resolve().as_uri()}?immutable=1", uri=True)
        try:
            require(db.execute("PRAGMA quick_check").fetchall() == [("ok",)],
                    f"Check the {name} database")
            require(db.execute("SELECT 1 FROM sqlite_master WHERE type='table'").fetchone(),
                    f"No tables in {name} database")
        finally:
            db.close()


def check_privacy(app):
    manifest = read_plist(app / "PrivacyInfo.xcprivacy")
    require(manifest == read_plist(APP / "ios/PrivacyInfo.xcprivacy"),
            "Privacy manifest differs from source")
    require(manifest.get("NSPrivacyTracking") is False, "Review tracking declaration")
    reasons = {entry["NSPrivacyAccessedAPIType"]: entry["NSPrivacyAccessedAPITypeReasons"]
               for entry in manifest["NSPrivacyAccessedAPITypes"]}
    for category, reason in (("FileTimestamp", "C617.1"), ("DiskSpace", "E174.1")):
        require(reason in reasons.get(f"NSPrivacyAccessedAPICategory{category}", []),
                f"Review {category} reason")


def main(app, simulator):
    info = read_plist(app / "Info.plist")
    executable = app / info["CFBundleExecutable"]
    require(executable.is_file(), "Missing app executable")
    expected = {
        "CFBundlePackageType": "APPL",
        "CFBundleIdentifier": "dev.openmacro.app",
        "CFBundleDisplayName": "OpenMacro",
        "CFBundleSupportedPlatforms": ["iPhoneSimulator" if simulator else "iPhoneOS"],
        "DTPlatformName": "iphonesimulator" if simulator else "iphoneos",
        "UIDeviceFamily": [1],
        "UISupportedInterfaceOrientations": ["UIInterfaceOrientationPortrait"],
        "UILaunchScreen": {"UIColorName": "LaunchBackground"},
        "MinimumOSVersion": "15.0",
        "LSRequiresIPhoneOS": True,
        "UIFileSharingEnabled": True,
    }
    for key, value in expected.items():
        require(info.get(key) == value, f"Expected {key} = {value}")
    for key in ("NSCameraUsageDescription", "NSLocationWhenInUseUsageDescription"):
        require(info.get(key, "").strip(), f"Missing {key}")
    version = re.search(r'^version = "([^"]+)"', (APP / "Cargo.toml").read_text(), re.M)[1]
    require(info.get("CFBundleShortVersionString") == version, "Unexpected app version")
    build = info.get("CFBundleVersion")
    require(isinstance(build, str) and re.fullmatch(r"[1-9][0-9]*", build),
            "Use a numeric store build number")
    require(command("xcrun", "lipo", "-archs", executable) == "arm64", "Expected arm64")
    binary = command("xcrun", "vtool", "-show-build", executable)
    platform = "IOSSIMULATOR" if simulator else "IOS"
    require(re.search(rf"platform {platform}$", binary, re.M), f"Expected {platform} binary")
    require("minos 15.0" in binary, "Deployment target differs from Info.plist")
    sdk = re.search(r"\bsdk (\d+\.\d+)", binary)
    require(sdk and int(sdk[1].split(".")[0]) >= 26, "Build with an iOS 26 or newer SDK")
    require(info.get("DTSDKName") == info["DTPlatformName"] + sdk[1], "SDK mismatch")
    data = executable.read_bytes()
    for marker in (b"Supporter preview", b"api.github.com/repos/", b"Check for updates"):
        require(marker not in data, f"Unexpected {marker!r} in release")
    icons = info.get("CFBundleIcons", {}).get("CFBundlePrimaryIcon", {})
    require(icons.get("CFBundleIconName") == "AppIcon", "App icon missing")
    catalog = json.loads(command("xcrun", "assetutil", "--info", app / "Assets.car"))
    require(any(r.get("Name") == "LaunchBackground" for r in catalog), "Launch colour missing")
    require(any(r.get("Name") == "AppIcon" and r.get("PixelWidth") == 1024
                and r.get("PixelHeight") == 1024 and r.get("Opaque") for r in catalog),
            "Expected an opaque 1024 px AppIcon")
    check_privacy(app)
    check_databases(app)
    if simulator:
        command("codesign", "--verify", "--strict", app)
    print(f"iPhone preflight passed for {version} ({build}) · {platform} arm64 · "
          f"SDK {sdk[1]} · both databases · icon and privacy manifest")
    if not simulator:
        print("Signing, distribution rights, privacy disclosures and store validation are separate.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path, help="path to the release OpenMacro.app")
    parser.add_argument("--simulator", action="store_true", help="check the arm64 simulator build")
    args = parser.parse_args()
    main(args.app, args.simulator)
