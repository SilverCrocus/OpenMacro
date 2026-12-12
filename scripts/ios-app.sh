#!/usr/bin/env bash
# Builds the iOS app with OpenMacro's icon and launch screen.
#
# dx builds OpenMacro.app, but it can't add an app icon and its Info.plist
# names a launch storyboard it doesn't include. So this builds with dx, then:
# - compiles crates/openmacro-app/ios/Assets.xcassets (the icon and the
#   launch screen's colour) into the app with Xcode's actool;
# - sets the launch screen to the app's background colour, iPhone only,
#   portrait only, and iOS 15 or later (the web view's camera needs 14.3).
#
# Usage: scripts/ios-app.sh [sim|device] [--release]
#   sim     the iOS Simulator on an Apple silicon Mac (the default)
#   device  an iPhone; sign the app afterwards (see docs/APP_STORE.md)
# Set OPENMACRO_BUILD_NUMBER to override the numeric build for an upload.
# Needs Xcode, from /Applications/Xcode.app unless DEVELOPER_DIR is set.
# Bundles the food and places databases when crates/openmacro-app/assets/
# foods.db and places.db exist (see docs/FOOD_DATA.md and
# docs/EAT_OUT_NEAR_ME.md). Prints the app's path.
set -euo pipefail

kind="${1:-sim}"
profile=debug
release=()
if [ "${2:-}" = "--release" ]; then
    profile=release
    release=(--release)
fi
case "$kind" in
    sim) target=aarch64-apple-ios-sim sdk=iphonesimulator platform=iPhoneSimulator ;;
    device) target=aarch64-apple-ios sdk=iphoneos platform=iPhoneOS ;;
    *) echo "usage: scripts/ios-app.sh [sim|device] [--release]" >&2; exit 2 ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"
min_ios=15.0
export IPHONEOS_DEPLOYMENT_TARGET="$min_ios"

features=()
for db in foods places; do
    if [ -f "$root/crates/openmacro-app/assets/$db.db" ]; then
        features+=(--features "bundled-$db")
    fi
done

(cd "$root" && dx build --platform ios --package openmacro-app --target "$target" \
    ${release[@]+"${release[@]}"} ${features[@]+"${features[@]}"} >&2)

app="$root/target/dx/open-macro/$profile/ios/OpenMacro.app"
plist="$app/Info.plist"
pb() { /usr/libexec/PlistBuddy -c "$1" "$plist"; }
set_array() { # key, values...
    local key="$1" i=0
    shift
    pb "Delete :$key" 2>/dev/null || true
    pb "Add :$key array"
    for value in "$@"; do
        pb "Add :$key:$i $value"
        i=$((i + 1))
    done
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
partial="$work/assets.plist"
xcrun actool "$root/crates/openmacro-app/ios/Assets.xcassets" \
    --compile "$app" --platform "$sdk" --target-device iphone \
    --minimum-deployment-target "$min_ios" --app-icon AppIcon \
    --output-partial-info-plist "$partial" \
    --errors --warnings --output-format human-readable-text >&2
pb "Merge $partial"

pb "Delete :UILaunchStoryboardName" 2>/dev/null || true
pb "Delete :UILaunchScreen" 2>/dev/null || true
pb "Add :UILaunchScreen dict"
pb "Add :UILaunchScreen:UIColorName string LaunchBackground"
set_array UIDeviceFamily "integer 1"
set_array UISupportedInterfaceOrientations "string UIInterfaceOrientationPortrait"
pb "Delete :UISupportedInterfaceOrientations~ipad" 2>/dev/null || true
pb "Delete :MinimumOSVersion" 2>/dev/null || true
pb "Add :MinimumOSVersion string $min_ios"

set_array CFBundleSupportedPlatforms "string $platform"
pb "Delete :CFBundleIcons~ipad" 2>/dev/null || true
# Keep the marketing version and build number independent for TestFlight.
version="$(pb 'Print :CFBundleShortVersionString')"
build="${OPENMACRO_BUILD_NUMBER:-$("$root/scripts/version-code.sh" "$version")}"
if ! [[ "$build" =~ ^[1-9][0-9]*$ ]]; then
    echo "OPENMACRO_BUILD_NUMBER must be a positive integer" >&2
    exit 2
fi
set_string() {
    plutil -replace "$1" -string "$2" "$plist"
}
set_string CFBundleVersion "$build"
set_string CFBundlePackageType APPL
set_string CFBundleInfoDictionaryVersion 6.0
set_string DTPlatformName "$sdk"
set_string DTPlatformVersion "$(xcrun --sdk "$sdk" --show-sdk-platform-version)"
set_string DTSDKName "$sdk$(xcrun --sdk "$sdk" --show-sdk-version)"
set_string DTSDKBuild "$(xcrun --sdk "$sdk" --show-sdk-build-version)"
set_string DTXcodeBuild "$(xcodebuild -version | awk '/^Build version / {print $3}')"
set_string DTXcode "$(xcodebuild -version | awk '/^Xcode / {split($2, v, "."); printf "%02d%d%d", v[1], v[2], v[3]}')"
set_string BuildMachineOSBuild "$(sw_vers -buildVersion)"

cp "$root/crates/openmacro-app/ios/PrivacyInfo.xcprivacy" "$app/"
plutil -lint "$plist" "$app/PrivacyInfo.xcprivacy" >&2

# The Simulator needs the app signed, even if only ad hoc. A device build is
# signed with the developer's certificate and profile instead.
if [ "$kind" = sim ]; then
    codesign --force --sign - "$app" >&2
fi

# dx writes Simulator and device builds to the same place, so keep a copy of
# each.
out="$root/target/ios/$kind-$profile/OpenMacro.app"
rm -rf "$out"
mkdir -p "$(dirname "$out")"
ditto "$app" "$out"
echo "$out"
