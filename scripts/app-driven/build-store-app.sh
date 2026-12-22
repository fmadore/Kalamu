#!/usr/bin/env bash
# Builds the app `npm run screenshots:store` drives on a Mac: the test build of this checkout, in
# the App Sandbox as the Mac App Store's build is, so it shows what that build shows
# (docs/store-listing.md, *Screenshots*).
#
#   scripts/app-driven/build-store-app.sh
#
# It is signed ad hoc under an identifier of its own (src-tauri/tauri.screenshots.conf.json), so
# its container is never the one of a Kalamu installed from the App Store or TestFlight. It leaves
# out container-migration.plist, with which macOS would move the disk image's data folder into
# that container. The signed copy is kept in target/store-screenshots, apart from the other debug builds.
set -euo pipefail

cd "$(dirname "$0")/../.."
target=aarch64-apple-darwin

# The programs the app runs, each fetched or built once (their versions are pinned).
[ -x "src-tauri/binaries/ffmpeg-$target" ] || node scripts/fetch-ffmpeg.mjs "$target"
[ -x "src-tauri/binaries/llama-server-$target" ] || node scripts/fetch-llama.mjs "$target"
[ -x "src-tauri/binaries/transcribe-helper-$target" ] || node scripts/build-transcribe-helper.mjs "$target"

npx tauri build --debug --ci --bundles app --features test-overrides \
	--config src-tauri/tauri.ffmpeg.conf.json \
	--config src-tauri/tauri.screenshots.conf.json

built=target/debug/bundle/macos/Kalamu.app
app=target/store-screenshots/Kalamu.app
[ ! -e "$built/Contents/Resources/container-migration.plist" ] ||
	{ echo "This build would move your data folder into its container: not signed." >&2; exit 1; }
rm -rf "$app"
mkdir -p "$(dirname "$app")"
ditto "$built" "$app"
scripts/sign-app-store.sh "$app" - src-tauri/appstore/Screenshots.plist > /dev/null
echo "Built $app: take the screenshots with npm run screenshots:store"
