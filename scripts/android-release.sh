#!/usr/bin/env bash
# Describes the Android app for installed copies that look for updates: scripts/android-release.sh <apk> <version> <repo>
# Prints android.json. The version code is worked out the same way in apps/android/app/build.gradle.kts.
set -euo pipefail
IFS=. read -r major minor patch <<<"$2"
jq -n --arg version "$2" --argjson code $((major * 1000000 + minor * 1000 + patch)) --argjson bytes "$(wc -c <"$1")" \
  --arg sha256 "$(sha256sum "$1" | cut -d' ' -f1)" --arg url "https://github.com/$3/releases/download/v$2/Yapadoo-Android.apk" \
  '{version: $version, code: $code, android: 26, url: $url, bytes: $bytes, sha256: $sha256}'
