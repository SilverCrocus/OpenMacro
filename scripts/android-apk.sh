#!/usr/bin/env bash
# Builds the Android APK for one Rust target with OpenMacro's launcher icon
# and a version code that goes up with each release.
#
# dx writes its default Dioxus icons and `versionCode = 1` into the Gradle
# project on every build, with no setting to change either, so this builds
# with dx, copies the icons from crates/openmacro-app/android/res over its
# own, sets the version code, and repackages.
#
# The version code comes from openmacro-app's version: major * 10000 +
# minor * 100 + patch, so 0.8.0 is 800 and 1.2.3 is 10203. Android only
# installs an update with the same or a higher code, and the Play Store
# needs it higher each time.
#
# Usage: scripts/android-apk.sh <rust target> [output.apk]
# e.g.   scripts/android-apk.sh aarch64-linux-android dist/unsigned-arm64-v8a.apk
# Needs ANDROID_HOME and ANDROID_NDK_HOME, like dx itself. Prints the APK path.
set -euo pipefail

target="${1:?usage: scripts/android-apk.sh <rust target> [output.apk]}"
out="${2:-}"
root="$(cd "$(dirname "$0")/.." && pwd)"
project="$root/target/dx/open-macro/release/android/app"

# dx reuses one Gradle project: clear the previous target's native library
# and APK (repackaging over an old APK leaves unused space in it).
rm -rf "$project/app/src/main/jniLibs" "$project/app/build/outputs/apk"

# The places database is optional: Eat out near me falls back to a sample.
features=(--features bundled-foods)
if [ -f "$root/crates/openmacro-app/assets/places.db" ]; then
    features+=(--features bundled-places)
fi

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/crates/openmacro-app/Cargo.toml" | head -1)"
version_code="$("$root/scripts/version-code.sh" "$version")"

(cd "$root" && dx build --release --package openmacro-app --platform android \
    --target "$target" "${features[@]}" >&2)

cp -r "$root/crates/openmacro-app/android/res/." "$project/app/src/main/res/"
gradle="$project/app/build.gradle.kts"
if ! grep -q '^ *versionCode = ' "$gradle"; then
    echo "error: no versionCode in $gradle to set" >&2
    exit 1
fi
sed -i.bak -E "s/^( *)versionCode = .*/\1versionCode = $version_code/" "$gradle" && rm "$gradle.bak"
(cd "$project" && ./gradlew --quiet assembleDebug >&2)

apk="$project/app/build/outputs/apk/debug/app-debug.apk"
python3 "$root/scripts/android_library.py" "$apk"
if [ -n "$out" ]; then
    mkdir -p "$(dirname "$out")"
    cp "$apk" "$out"
    apk="$out"
fi
echo "$apk"
