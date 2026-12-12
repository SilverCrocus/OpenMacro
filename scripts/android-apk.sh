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
# Usage: scripts/android-apk.sh [--release] <rust target> [output.apk]
# e.g.   scripts/android-apk.sh --release aarch64-linux-android dist/unsigned-arm64-v8a.apk
# Needs ANDROID_HOME and ANDROID_NDK_HOME, like dx itself. Prints the APK path.
set -euo pipefail

# Keep a locally installable APK by default. Public builds use Gradle's
# release variant and are signed separately in GitHub Actions.
release=false
if [ "${1:-}" = --release ]; then
    release=true
    shift
fi
target="${1:?usage: scripts/android-apk.sh [--release] <rust target> [output.apk]}"
out="${2:-}"
root="$(cd "$(dirname "$0")/.." && pwd)"
project="$root/target/dx/open-macro/release/android/app"

# dx reuses one Gradle project: clear the previous target's native library
# and APK (repackaging over an old APK leaves unused space in it).
rm -rf "$project/app/src/main/jniLibs" "$project/app/src/main/assets" "$project/app/build/outputs/apk"

# The places database is optional: Eat out near me falls back to a sample.
features=(--features bundled-foods)
if [ -f "$root/crates/openmacro-app/assets/places.db" ]; then
    features+=(--features bundled-places)
elif [ "$release" = true ]; then
    echo "Missing places.db for the GitHub release. See docs/FOOD_DATA.md." >&2
    exit 1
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
if [ "$release" = true ]; then
    # Dioxus only packages assembleDebug even with Rust's --release.
    # Reuse the JNI keep rules and loopback policy of the Play build.
    cp "$root/crates/openmacro-app/android/release-network.xml" "$project/app/src/main/res/xml/network_security_config.xml"
    cp "$root/crates/openmacro-app/android/release.pro" "$project/app/proguard-rules.pro"
    # Compressing the two SQLite assets alongside R8 can exhaust the default heap.
    (cd "$project" && ./gradlew --quiet --max-workers=2 -Dorg.gradle.jvmargs=-Xmx4g :app:assembleRelease >&2)
    apk="$project/app/build/outputs/apk/release/app-release-unsigned.apk"
else
    (cd "$project" && ./gradlew --quiet :app:assembleDebug >&2)
    apk="$project/app/build/outputs/apk/debug/app-debug.apk"
fi
python3 "$root/scripts/android_library.py" "$apk"
if [ -n "$out" ]; then
    mkdir -p "$(dirname "$out")"
    cp "$apk" "$out"
    apk="$out"
fi
echo "$apk"
