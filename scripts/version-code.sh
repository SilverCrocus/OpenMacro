#!/usr/bin/env bash
# Prints the Android version code for an app version: major * 10000 +
# minor * 100 + patch, so 0.8.0 is 800 and 1.2.3 is 10203. Minor and patch
# must stay under 100 for the codes to keep going up.
#
# Usage: scripts/version-code.sh 0.8.0
set -euo pipefail

version="${1:?usage: scripts/version-code.sh <major.minor.patch>}"
if ! [[ "$version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
    echo "error: $version isn't major.minor.patch" >&2
    exit 1
fi
major=$((10#${BASH_REMATCH[1]}))
minor=$((10#${BASH_REMATCH[2]}))
patch=$((10#${BASH_REMATCH[3]}))
if [ "$minor" -ge 100 ] || [ "$patch" -ge 100 ]; then
    echo "error: minor and patch must be under 100 for version codes to keep going up ($version)" >&2
    exit 1
fi
echo $((major * 10000 + minor * 100 + patch))
