#!/bin/sh
# The whole impact drill on the Simulator over P13's synthetic photos, then its export held at the
# lab. [M46 P28]
#
#   app/tool/drill_flow.sh 2>&1 | tail -40
#
# Step 1 renders the photos. P13's renderer writes the iron label's four drills under
# `target/m46/tape-scene/` (`TAPE_SCENE_DIR`, the M46 plan's P13 finding 11), and the test takes one
# of them. They are rendered rather than committed: ten PNGs of 1.4 MB each, which the renderer makes
# in about a second, byte for byte, and the test holds photo 0 to P23's committed fixture.
#
# Step 2 is `integration_test/drill_flow_test.dart` through `sim_test.sh`: one club's baseline and
# ladder block through the widgets, Swift's decode and real Rust, the progress view, and Settings'
# Export, with the zip the share was handed copied to `target/m46/drill-flow.zip`. Then three checks
# on this Mac, each holding the phone's export to what the lab makes of it:
#   - `golf-lab import-export` into empty scratch directories, never `data/` (the plan's rule 9);
#   - every strike id and every crop in the zip's drill tree is in the lab's, and its state is there;
#   - a second import of the same zip copies nothing and changes no byte (C17, exit item 3).
# `set -e` carries each, so exit 0 means the drill ran and the lab kept it whole, twice.
#
# Every photo is synthetic, never a real strike (P3 finding 10), so this says the chain composes and
# nothing of the reader's real error.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

out="$repo_dir/target/m46"
scene="$out/tape-scene"
zip="$out/drill-flow.zip"
# The golfer the test sets up, whose drill tree the checks read.
tree=drills/aaron/impact/strike_tape

cd "$repo_dir"
# Photos and a zip left by an earlier run must not pass for this one's, so both go first.
rm -rf "$scene"
rm -f "$zip"
mkdir -p "$scene"
echo "--- P13's renderer: the iron label's drills, into $scene"
TAPE_SCENE_DIR="$scene" cargo test -q --release -p impact --test tape_synthetic the_iron_label \
    </dev/null 2>&1 | tail -3

"$tool_dir/sim_test.sh" integration_test/drill_flow_test.dart
if [ ! -f "$zip" ]; then
    echo "drill_flow: the test passed and left no $zip" >&2
    exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/m46-drill-flow.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
trap 'exit 130' INT TERM
lab="$scratch/lab"

# Built once, before the first import, so the output is the verb's and not the compiler's.
cargo build -q -p golf-lab --bin golf-lab
import() {
    cargo run -q -p golf-lab --bin golf-lab -- import-export "$zip" \
        --sessions-dir "$lab/sessions" \
        --shots-dir "$lab/shots" \
        --golfers-dir "$lab/golfers" \
        --drills-dir "$lab/drills" </dev/null
}
# The lab's drill tree, below `drills/`.
held="$lab/drills/${tree#drills/}"

echo "--- golf-lab import-export, into empty scratch directories"
import | tail -8

echo "--- every strike and every crop in the zip is in the lab's tree"
ids() { grep -o '"strike_id":"[^"]*"' | sort; }
unzip -p "$zip" "$tree/strikes.jsonl" | ids >"$scratch/zip-ids"
ids <"$held/strikes.jsonl" >"$scratch/lab-ids"
if ! cmp -s "$scratch/zip-ids" "$scratch/lab-ids"; then
    echo "drill_flow: the lab's strikes differ from the zip's:" >&2
    diff "$scratch/zip-ids" "$scratch/lab-ids" >&2 || true
    exit 1
fi
unzip -Z1 "$zip" | sed -n "s|^$tree/crops/||p" | sort >"$scratch/zip-crops"
ls "$held/crops" | sort >"$scratch/lab-crops"
if ! cmp -s "$scratch/zip-crops" "$scratch/lab-crops"; then
    echo "drill_flow: the lab's crops differ from the zip's:" >&2
    diff "$scratch/zip-crops" "$scratch/lab-crops" >&2 || true
    exit 1
fi
if [ ! -f "$held/state.json" ]; then
    echo "drill_flow: the lab holds no $tree/state.json" >&2
    exit 1
fi
echo "$(wc -l <"$scratch/lab-ids" | tr -d ' ') strikes and $(wc -l <"$scratch/lab-crops" | tr -d ' ') crops, as the zip holds them"

echo "--- a second import of the same zip changes nothing"
snapshot() { (cd "$lab" && find . -type f -exec shasum -a 256 {} + | sort); }
snapshot >"$scratch/before"
import >"$scratch/second"
tail -1 "$scratch/second"
if ! grep -q '^0 file(s) copied;' "$scratch/second"; then
    echo "drill_flow: the second import copied something" >&2
    exit 1
fi
snapshot >"$scratch/after"
if ! cmp -s "$scratch/before" "$scratch/after"; then
    echo "drill_flow: the second import changed a byte:" >&2
    diff "$scratch/before" "$scratch/after" >&2 || true
    exit 1
fi

echo "drill_flow: held. The drill ran, and the lab kept it whole, twice."
