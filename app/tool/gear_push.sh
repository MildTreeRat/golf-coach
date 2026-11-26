#!/bin/sh
# `golf-lab gear-push --simulator` between two launches of the app on the Simulator: a bundle with
# one finding more than the build carries is pushed into the app's own container, and the relaunch
# finds it. [M45 P35]
#
#   app/tool/gear_push.sh 2>&1 | tail -30
#
# Step 1 makes the bundle, at `target/m45/gear-push/` (git-ignored): the committed `gear/` copied,
# one finding added to the copy (the 2025 Pro V1 under a model name no maker sells, so no real
# bundle can hold it), and `golf-lab gear-bundle` run on it over a copy of the committed bundle, so
# its revision is the committed one's plus one, which is what a lab answering a request makes. The
# finding is never committed: it is the committed one's sources under another name.
#
# Step 2 is `integration_test/gear_push_test.dart` twice, with the push between, on a Simulator
# booted here and shut down on every way out, as `sim_test.sh` does. It cannot be `sim_test.sh`:
# the Simulator has to stay up across both launches, and the first launch must leave the app
# installed (`flutter test --no-uninstall`) for the push to have a container to land in. The second
# launch is the relaunch, installed over the first, which keeps the container, and `flutter test`
# uninstalls the app after it as it does after every run.
#   - the first launch reads the database built into the app, and finds no such finding;
#   - `golf-lab gear-push --simulator UDID` lands the bundle's bytes at `<container>/Documents/
#     processed/gear/findings.json`, a second push writes nothing, and the committed bundle, older,
#     is refused over it;
#   - the relaunch reads the pushed copy at its revision, and the picker finds the finding and
#     opens it.
#
# **The test reads and writes the app's own data root**, so this refuses a Simulator where the app
# holds one already (`Documents/processed/` in its container): a data root someone else made is not
# this run's to read, to write a golfer into, or to have uninstalled. On the way out the app is
# uninstalled before the Simulator is shut down, and waited for, so the next run finds no app
# listed whose container is gone. Every command is held off stdin, as in `sim_test.sh`.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

# `golf_lab::gear::APP_BUNDLE_ID`, which `crates/lab/tests/gear.rs` holds to the Xcode project.
bundle_id=dev.golfcoach.lab
work="$repo_dir/target/m45/gear-push"
base=ball-titleist-pro-v1-2025
model="Pro V1 P35"
id=ball-titleist-pro-v1-p35-2025

# The name and an opening bracket, so "iPhone 17 Pro" is not taken for it (`sim_test.sh`'s).
device="iPhone 17"
udid=$(xcrun simctl list devices available </dev/null |
    sed -n "s/^ *$device (\([0-9A-F-]*\)) .*/\1/p" | head -n 1)
if [ -z "$udid" ]; then
    echo "gear_push: no available Simulator named \"$device\"" >&2
    exit 1
fi

installed() {
    xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null >/dev/null 2>&1
}

# A data root someone made: the app's container on disk with `Documents/processed/` in it. `simctl`
# can name a container that is not there: the Simulator on this Mac still listed the app on
# 2026-11-25 with its bundle and container gone, after `sim_test.sh`'s shutdown met the
# uninstall `flutter test` had just begun (the plan's P35 finding).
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
    echo "gear_push: $bundle_id on $device ($udid) holds a data root already, and this check reads" >&2
    echo "and writes the app's own data container, then has it uninstalled. Uninstall it first if" >&2
    echo "nothing in it is wanted: xcrun simctl uninstall $udid $bundle_id" >&2
    exit 1
fi
ours=yes

cd "$repo_dir"
echo "--- the bundle: the committed tree and one finding more, into $work"
rm -rf "$work"
mkdir -p "$work"
cp -R gear "$work/tree"
jq --arg model "$model" --arg id "$id" \
    '.model = $model | .finding_id = $id | .raw_dir = "raw/" + $id' \
    "$work/tree/findings/ball/$base.json" >"$work/tree/findings/ball/$id.json"
cp -R "$work/tree/raw/$base" "$work/tree/raw/$id"
cp crates/app/gear_db.json "$work/bundle.json"
cargo build -q -p golf-lab --bin golf-lab </dev/null
lab="$repo_dir/target/debug/golf-lab"
"$lab" gear-bundle "$work/tree" --out "$work/bundle.json" </dev/null
revision=$(jq .revision "$work/bundle.json")

launch() {
    (cd "$app_dir" && flutter test integration_test/gear_push_test.dart -d "$udid" "$@" \
        --dart-define=GEAR_PUSH_FINDING="$id" \
        --dart-define=GEAR_PUSH_MODEL="$model" \
        --dart-define=GEAR_PUSH_REVISION="$revision" </dev/null)
}

echo "--- the first launch, the app left installed"
launch --no-uninstall --dart-define=GEAR_PUSH_STAGE=before

echo "--- golf-lab gear-push --simulator $udid"
"$lab" gear-push --simulator "$udid" --bundle "$work/bundle.json" </dev/null
container=$(xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null)
pushed="$container/Documents/processed/gear/findings.json"
if ! cmp -s "$work/bundle.json" "$pushed"; then
    echo "gear_push: $pushed is not the bundle's bytes" >&2
    exit 1
fi
"$lab" gear-push --simulator "$udid" --bundle "$work/bundle.json" </dev/null
if "$lab" gear-push --simulator "$udid" </dev/null 2>"$work/older.txt"; then
    echo "gear_push: the committed bundle, older than the pushed one, was pushed over it" >&2
    exit 1
fi
cat "$work/older.txt"
if ! cmp -s "$work/bundle.json" "$pushed"; then
    echo "gear_push: the refused push changed $pushed" >&2
    exit 1
fi

echo "--- the relaunch, which finds the pushed finding"
launch --dart-define=GEAR_PUSH_STAGE=after

echo "gear_push: held. Revision $revision was pushed, read on the relaunch, and $id found in it."
