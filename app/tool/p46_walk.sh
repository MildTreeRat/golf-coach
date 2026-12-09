#!/bin/sh
# Aaron's named gear on the Simulator: Takomo 201 MKII irons, the retired T250 7 iron,
# and the TaylorMade R9 460 at 10.5°. [M45 P46]
#
#   app/tool/p46_walk.sh 2>&1 | tail -30
#
# Refuses a Simulator whose app already holds a data root, and uninstalls on the way out.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

bundle_id=dev.golfcoach.lab
device="iPhone 17"
udid=$(xcrun simctl list devices available </dev/null |
    sed -n "s/^ *$device (\([0-9A-F-]*\)) .*/\1/p" | head -n 1)
if [ -z "$udid" ]; then
    echo "p46_walk: no available Simulator named \"$device\"" >&2
    exit 1
fi

installed() {
    xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null >/dev/null 2>&1
}

holds_data() {
    held=$(xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null 2>/dev/null) &&
        [ -d "$held/Documents/processed" ]
}

ours=no
finish() {
    if [ "$ours" = yes ] && installed; then
        xcrun simctl uninstall "$udid" "$bundle_id" </dev/null >/dev/null 2>&1 || true
    fi
    xcrun simctl shutdown "$udid" </dev/null >/dev/null 2>&1 || true
}
trap finish EXIT
trap 'exit 130' INT TERM

xcrun simctl boot "$udid" </dev/null >/dev/null 2>&1 || true
xcrun simctl bootstatus "$udid" -b </dev/null >/dev/null
if holds_data; then
    echo "p46_walk: $bundle_id on $device ($udid) holds a data root already." >&2
    echo "Uninstall it first if nothing in it is wanted: xcrun simctl uninstall $udid $bundle_id" >&2
    exit 1
fi
ours=yes

cd "$app_dir"
flutter test integration_test/p46_walk_test.dart -d "$udid" \
    --dart-define=GOLF_REPO="$repo_dir" \
    --dart-define=P46_STAGE=before </dev/null
