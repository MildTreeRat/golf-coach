#!/bin/sh
# The whole gear flow on the Simulator, in two launches of the app with the lab between them: what
# the golfer picks, hits, opens, scans and asks on the phone, the export imported and the request
# answered at the lab, the answer pushed, and the answer on the phone. [M45 P38]
#
#   app/tool/gear_flow.sh 2>&1 | tail -40
#
# Step 1 makes the inputs: P13's renderer draws the iron label's drill under
# `target/m45/gear-flow/tape-scene/` (`drill_flow.sh`'s step, into a folder of this script's own),
# `scan_fixture.sh` makes the fixture scan (the plan's P36 finding 8), and `sips` copies the six
# captures as PNG under `target/m45/gear-flow/captures/`.
#
# Step 2 is `integration_test/gear_flow_test.dart` with `GEAR_FLOW_STAGE=before`, through the
# widgets from a data root nobody made: setup with a set, a bag and a ball picked; the six captures
# and their six copies, and the tape photos, hit with the 7 iron; the bag fanned out and the club
# opened, both drawers,
# the face toggle, a scan imported, fitted and put back, the ball's numbers, a request to the lab,
# and Settings' Export, copied to `target/m45/gear-flow.zip`. Its `--no-uninstall` leaves the app
# installed, so the push below has a container to land in.
#
# Step 3 is the lab, on this Mac, into scratch directories and never `data/` (the plan's rule 11):
#   - `golf-lab import-export` of the zip, and the request, its photo, the scan and the gear file
#     where the lab keeps them, as the phone's bytes; a second import copies nothing (C17);
#   - the answer: a scratch copy of the committed `gear/` with one finding added under the model the
#     request asked for (the committed 2025 Pro V1's sources under a name no maker sells, as
#     `gear_push.sh` makes its own, never committed), `gear-requests` listing the request open,
#     `gear-requests --answer` keeping it answered in the copy, and `gear-check` passing the copy;
#   - `gear-bundle` of the copy over a copy of the committed bundle, so one revision up, and
#     `golf-lab gear-push --simulator UDID` of it into the app's container.
#
# Step 4 is the relaunch, `GEAR_FLOW_STAGE=after`: the pushed database read, the request showing
# what answered it, and the answer opened from the request and played. `flutter test` installs
# over the first launch, which keeps the container, and uninstalls the app after it.
#
# **The test reads and writes the app's own data root**, as `gear_push.sh`'s does and for its
# reason, so this refuses a Simulator where the app holds one already, and on the way out the app
# is uninstalled before the Simulator is shut down. `set -e` carries every check, so exit 0 means
# the flow ran, the lab kept and answered what the phone sent, and the phone showed the answer.
# Every command is held off stdin, as in `sim_test.sh`.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

# `golf_lab::gear::APP_BUNDLE_ID`, which `crates/lab/tests/gear.rs` holds to the Xcode project.
bundle_id=dev.golfcoach.lab
work="$repo_dir/target/m45/gear-flow"
zip="$repo_dir/target/m45/gear-flow.zip"
handoff="$repo_dir/target/m45/gear-flow.json"
# What the golfer asks for, and the finding id its words fold to (`contracts::gear::finding_id`),
# which `gear_requests` on the phone finds the answer by (the plan's P35 finding 5).
base=ball-titleist-pro-v1-2025
model="Pro V1 P38"
id=ball-titleist-pro-v1-p38-2025

# The name and an opening bracket, so "iPhone 17 Pro" is not taken for it (`sim_test.sh`'s).
device="iPhone 17"
udid=$(xcrun simctl list devices available </dev/null |
    sed -n "s/^ *$device (\([0-9A-F-]*\)) .*/\1/p" | head -n 1)
if [ -z "$udid" ]; then
    echo "gear_flow: no available Simulator named \"$device\"" >&2
    exit 1
fi

installed() {
    xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null >/dev/null 2>&1
}

# A data root someone made (`gear_push.sh`'s guard, and its reason).
holds_data() {
    held=$(xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null 2>/dev/null) &&
        [ -d "$held/Documents/processed" ]
}

ours=no
scratch=
finish() {
    if [ "$ours" = yes ] && installed; then
        xcrun simctl uninstall "$udid" "$bundle_id" </dev/null >/dev/null 2>&1 || true
    fi
    xcrun simctl shutdown "$udid" </dev/null >/dev/null 2>&1 || true
    if [ -n "$scratch" ]; then
        rm -rf "$scratch"
    fi
}
trap finish EXIT
trap 'exit 130' INT TERM

xcrun simctl boot "$udid" </dev/null >/dev/null 2>&1 || true
xcrun simctl bootstatus "$udid" -b </dev/null >/dev/null
if holds_data; then
    echo "gear_flow: $bundle_id on $device ($udid) holds a data root already, and this flow reads" >&2
    echo "and writes the app's own data container, then has it uninstalled. Uninstall it first if" >&2
    echo "nothing in it is wanted: xcrun simctl uninstall $udid $bundle_id" >&2
    exit 1
fi
ours=yes

cd "$repo_dir"
# Inputs, a zip and a handoff left by an earlier run must not pass for this one's.
rm -rf "$work"
rm -f "$zip" "$handoff"
mkdir -p "$work/tape-scene"
echo "--- P13's renderer: the iron label's drill, into $work/tape-scene"
TAPE_SCENE_DIR="$work/tape-scene" cargo test -q --release -p impact --test tape_synthetic \
    the_iron_label </dev/null 2>&1 | tail -3
echo "--- the fixture scan"
"$tool_dir/scan_fixture.sh"
# The six captures again as PNG, the same pixels under other bytes, so the 7 iron holds twelve
# shots: a number's spread is shown from ten (`contracts::baseline::DEFAULT_MINIMUM_N`), and the
# club's numbers and the ball's right drawer wait for one shown (C9, the plan's P34 finding 8).
# The photos are keyed by their bytes, so each copy is a shot of its own.
echo "--- the six captures again, as PNG, into $work/captures"
mkdir -p "$work/captures"
for jpg in $(jq -r '.captures[].path' spikes/vision-ocr/photos.json); do
    sips -s format png "$jpg" --out "$work/captures/$(basename "$jpg" .jpg).png" \
        </dev/null >/dev/null
done
ls "$work/captures" | wc -l | sed 's/^ */PNG copies: /'

# Built once, before the first launch, so every later line is the verb's and not the compiler's.
cargo build -q -p golf-lab --bin golf-lab </dev/null
lab="$repo_dir/target/debug/golf-lab"

launch() {
    (cd "$app_dir" && flutter test integration_test/gear_flow_test.dart -d "$udid" "$@" \
        --dart-define=GOLF_REPO="$repo_dir" \
        --dart-define=GEAR_FLOW_MODEL="$model" \
        --dart-define=GEAR_FLOW_FINDING="$id" </dev/null)
}

echo "--- the first launch: the flow on the phone, the app left installed"
launch --no-uninstall --dart-define=GEAR_FLOW_STAGE=before
for made in "$zip" "$handoff"; do
    if [ ! -f "$made" ]; then
        echo "gear_flow: the first launch passed and left no $made" >&2
        exit 1
    fi
done
player=$(jq -r .player_id "$handoff")
request=$(jq -r .request_id "$handoff")
photo=$(jq -r .request_photo "$handoff")
scan=$(jq -r .scan_id "$handoff")

scratch=$(mktemp -d "${TMPDIR:-/tmp}/m45-gear-flow.XXXXXX")
held="$scratch/lab"
import() {
    "$lab" import-export "$zip" \
        --sessions-dir "$held/sessions" \
        --shots-dir "$held/shots" \
        --golfers-dir "$held/golfers" \
        --drills-dir "$held/drills" \
        --gear-dir "$held/gear" </dev/null
}

echo "--- golf-lab import-export, into empty scratch directories"
import >"$scratch/first"
tail -8 "$scratch/first"
# Each as the phone sent it: the lab's copy is the zip's bytes.
for kept in "golfers/$player.gear.json:golfers/$player.gear.json" \
    "gear/requests/$request.json:gear/requests/$request.json" \
    "gear/requests/$photo:gear/requests/$photo" \
    "gear/scans/$scan.usdz:gear/scans/$scan.usdz"; do
    entry=${kept%%:*}
    at="$held/${kept#*:}"
    if [ ! -f "$at" ]; then
        echo "gear_flow: the lab holds no $at" >&2
        exit 1
    fi
    if ! unzip -p "$zip" "$entry" | cmp -s - "$at"; then
        echo "gear_flow: the lab's $at is not the zip's $entry" >&2
        exit 1
    fi
done
echo "the gear file, the request $request with its photo, and the scan $scan, as the zip holds them"

echo "--- a second import of the same zip changes nothing"
snapshot() { (cd "$held" && find . -type f -exec shasum -a 256 {} + | sort); }
snapshot >"$scratch/before"
import >"$scratch/second"
tail -1 "$scratch/second"
if ! grep -q '^0 file(s) copied;' "$scratch/second"; then
    echo "gear_flow: the second import copied something" >&2
    exit 1
fi
snapshot >"$scratch/after"
if ! cmp -s "$scratch/before" "$scratch/after"; then
    echo "gear_flow: the second import changed a byte:" >&2
    diff "$scratch/before" "$scratch/after" >&2 || true
    exit 1
fi

echo "--- the answer: a finding for the request, in a scratch copy of gear/"
cp -R gear "$work/tree"
jq --arg model "$model" --arg id "$id" \
    '.model = $model | .finding_id = $id | .raw_dir = "raw/" + $id' \
    "$work/tree/findings/ball/$base.json" >"$work/tree/findings/ball/$id.json"
cp -R "$work/tree/raw/$base" "$work/tree/raw/$id"
requests="$held/gear/requests"
"$lab" gear-requests --requests-dir "$requests" --tree "$work/tree" </dev/null >"$scratch/open"
cat "$scratch/open"
if ! grep -q "$request" "$scratch/open"; then
    echo "gear_flow: gear-requests does not list $request as open" >&2
    exit 1
fi
"$lab" gear-requests --answer "$request" "$id" --requests-dir "$requests" --tree "$work/tree" \
    </dev/null
for answered in "$requests/$request.json" "$work/tree/requests/$request.json"; do
    if [ "$(jq -r .answered_by "$answered")" != "$id" ]; then
        echo "gear_flow: $answered is not answered by $id" >&2
        exit 1
    fi
done
"$lab" gear-check "$work/tree" </dev/null >"$scratch/check"
tail -3 "$scratch/check"

echo "--- the bundle, one revision up, pushed into the app's container"
cp crates/app/gear_db.json "$work/bundle.json"
"$lab" gear-bundle "$work/tree" --out "$work/bundle.json" </dev/null
revision=$(jq .revision "$work/bundle.json")
"$lab" gear-push --simulator "$udid" --bundle "$work/bundle.json" </dev/null
container=$(xcrun simctl get_app_container "$udid" "$bundle_id" data </dev/null)
if ! cmp -s "$work/bundle.json" "$container/Documents/processed/gear/findings.json"; then
    echo "gear_flow: the pushed copy is not the bundle's bytes" >&2
    exit 1
fi

echo "--- the relaunch: the answer on the phone"
launch --dart-define=GEAR_FLOW_STAGE=after --dart-define=GEAR_FLOW_REVISION="$revision"

echo "gear_flow: held. The flow ran, the lab kept and answered request $request, revision" \
    "$revision was pushed, and the phone showed $id and played it."
