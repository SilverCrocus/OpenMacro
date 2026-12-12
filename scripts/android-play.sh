#!/usr/bin/env bash
# Build a Google Play App Bundle. No upload key, store login or publish step.
# Usage: scripts/android-play.sh [output.aab]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
app="$root/crates/openmacro-app"
out="${1:-$root/target/openmacro-play.aab}"
if [[ "$out" != *.aab ]]; then
    echo "Usage: scripts/android-play.sh [output.aab]" >&2
    exit 2
fi
ndk_tools=("${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/"*/bin)
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$app/Cargo.toml" | head -1)"
code="$("$root/scripts/version-code.sh" "$version")"
for db in foods places; do
    if [[ ! -s "$app/assets/$db.db" ]]; then
        echo "Missing $db.db. See docs/DEVELOPMENT.md before building for Play." >&2
        exit 1
    fi
done

# dx generates an assembleDebug project. Stage the release from scratch to
# keep old ABIs, assets, debug signing and Play settings out of the other APK.
gen="$root/target/dx/open-macro/release/android/app"
rm -rf "$gen/app/src/main/jniLibs" "$gen/app/src/main/assets"
(cd "$root" && dx build --release --package openmacro-app --platform android \
    --target aarch64-linux-android --features bundled-foods,bundled-places,play-store >&2)

stage="$(mktemp -d "$root/target/play.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/app"
cp -R "$gen"/{build.gradle.kts,gradle,gradle.properties,gradlew,settings.gradle} "$stage/"
cp -R "$gen"/app/{build.gradle.kts,proguard-rules.pro,src} "$stage/app/"
# Strip the copy only. Keep symbols in the dx project for crash diagnosis.
lib="$stage/app/src/main/jniLibs/arm64-v8a/libmain.so"
"${ndk_tools[0]}/llvm-strip" --strip-unneeded "$lib"
cp -R "$app/android/res/." "$stage/app/src/main/res/"
cp "$app/android/play-network.xml" "$stage/app/src/main/res/xml/network_security_config.xml"
cat "$app/android/play.pro" >>"$stage/app/proguard-rules.pro"

# The Dioxus 0.7 template targets API 34. Fail if its format changes.
python3 - "$stage" "$code" <<'PY'
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

stage = Path(sys.argv[1])
def replace(path, pattern, replacement):
    path = stage / path
    data, count = re.subn(pattern, replacement, path.read_text(), flags=re.M)
    if count != 1:
        raise SystemExit(f"Unexpected dx template in {path.name} for {pattern}")
    path.write_text(data)

replace("build.gradle.kts", r'com.android.tools.build:gradle:[0-9.]+',
        'com.android.tools.build:gradle:8.13.0')
for key, value in (("compileSdk", 36), ("targetSdk", 36), ("versionCode", sys.argv[2])):
    replace("app/build.gradle.kts", rf"^( +){key} = [0-9]+$", rf"\g<1>{key} = {value}")

ns = 'http://schemas.android.com/apk/res/android'
ET.register_namespace('android', ns)
a = '{' + ns + '}'
manifest = stage / "app/src/main/AndroidManifest.xml"
tree = ET.parse(manifest)
root = tree.getroot()
for perm in root.findall('uses-permission'):
    if perm.get(a+'name') == 'android.permission.REQUEST_INSTALL_PACKAGES':
        root.remove(perm)
app = root.find('application')
app.set(a+'allowBackup', 'false')
app.set(a+'usesCleartextTraffic', 'false')
app.set(a+'networkSecurityConfig', '@xml/network_security_config')
app.attrib.pop(a+'extractNativeLibs', None)
for activity in app.findall('activity'):
    activity.set(a+'windowSoftInputMode', 'adjustResize')
tree.write(manifest, encoding="utf-8", xml_declaration=True)
PY

(cd "$stage" && ./gradlew --quiet :app:bundleRelease >&2)
bundle="$stage/app/build/outputs/bundle/release/app-release.aab"
if [[ -n "${BUNDLETOOL_JAR:-}" ]]; then
    python3 "$root/scripts/check-play.py" "$bundle" >&2
fi
mkdir -p "$(dirname "$out")"
cp "$bundle" "$out"
echo "$out"
