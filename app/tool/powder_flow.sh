#!/bin/sh
# The whole low-point drill by foot powder on the Simulator over the P22 gate's synthetic drills, then
# its export held at the lab. [M44 P28]
#
#   app/tool/powder_flow.sh 2>&1 | tail -40
#
# Step 1 renders the photos. The gate (`crates/impact/tests/powder_synthetic.rs`) keeps every photo
# of its three drills under `target/m44/powder-scene/` when `POWDER_DRILL_DIR` names it, as
# `<drill> photo <k>.png`, and the test takes `up`'s and `top`'s. They are rendered rather than
# committed, as the tape's are (`drill_flow.sh`): 24 PNGs of 1.9 MB each, which the gate draws and
# reads in a few seconds in release, byte for byte, and the test holds `top photo 0` to P25's committed
# fixture. The gate passing here also says the reader still reads these photos as the test expects.
#
# Step 2 is `integration_test/powder_flow_test.dart` through `sim_test.sh`: one club's baseline and
# ladder block through the widgets, Swift's decode and real Rust, the progress view, and Settings'
# Export, with the zip the share was handed copied to `target/m44/powder-flow.zip`. Then four checks
# on this Mac, each holding the phone's export to what the lab makes of it (the plan's exit item 3):
#   - `golf-lab import-export` into empty scratch directories, never `data/` (the plan's rule 9);
#   - every strike id and every crop in the zip's drill tree is in the lab's, and its state is there;
#   - the line's reference (`last/`) and the kept originals ride the zip and are copied nowhere (C16);
#   - a second import of the same zip copies nothing and changes no byte.
# `set -e` carries each, so exit 0 means the drill ran and the lab kept it whole, twice.
#
# Every photo is synthetic, never a real divot, so this says the chain composes and nothing of the
# reader's real error.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

out="$repo_dir/target/m44"
scene="$out/powder-scene"
zip="$out/powder-flow.zip"
# The golfer the test sets up, whose drill tree the checks read.
tree=drills/aaron/low_point/foot_powder

cd "$repo_dir"
# Photos and a zip left by an earlier run must not pass for this one's, so both go first.
rm -rf "$scene"
rm -f "$zip"
mkdir -p "$scene"
echo "--- the P22 gate's drills, every photo kept, into $scene"
POWDER_DRILL_DIR="$scene" cargo test -q --release -p impact --test powder_synthetic \
    every_drill_is_read_end_to_end_with_no_wrong_reading </dev/null 2>&1 | tail -3

"$tool_dir/sim_test.sh" integration_test/powder_flow_test.dart
if [ ! -f "$zip" ]; then
    echo "powder_flow: the test passed and left no $zip" >&2
    exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/m44-powder-flow.XXXXXX")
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
    echo "powder_flow: the lab's strikes differ from the zip's:" >&2
    diff "$scratch/zip-ids" "$scratch/lab-ids" >&2 || true
    exit 1
fi
unzip -Z1 "$zip" | sed -n "s|^$tree/crops/||p" | sort >"$scratch/zip-crops"
ls "$held/crops" | sort >"$scratch/lab-crops"
if ! cmp -s "$scratch/zip-crops" "$scratch/lab-crops"; then
    echo "powder_flow: the lab's crops differ from the zip's:" >&2
    diff "$scratch/zip-crops" "$scratch/lab-crops" >&2 || true
    exit 1
fi
if [ ! -f "$held/state.json" ]; then
    echo "powder_flow: the lab holds no $tree/state.json" >&2
    exit 1
fi
echo "$(wc -l <"$scratch/lab-ids" | tr -d ' ') strikes and $(wc -l <"$scratch/lab-crops" | tr -d ' ') crops, as the zip holds them"

echo "--- the line's reference and the kept originals ride the zip and are copied nowhere"
references=$(unzip -Z1 "$zip" | grep -c "^$tree/last/" || true)
originals=$(unzip -Z1 "$zip" | grep -c '^\.app/powder_originals/' || true)
if [ "$references" -eq 0 ] || [ "$originals" -eq 0 ]; then
    echo "powder_flow: the zip holds $references reference(s) and $originals original(s)" >&2
    exit 1
fi
if [ -e "$held/last" ]; then
    echo "powder_flow: the lab imported the line's reference, $held/last" >&2
    exit 1
fi
copied=$(find "$lab" -name 'IMG_POWDER_*' | wc -l | tr -d ' ')
if [ "$copied" -ne 0 ]; then
    echo "powder_flow: the lab copied $copied original(s):" >&2
    find "$lab" -name 'IMG_POWDER_*' >&2
    exit 1
fi
echo "$references reference(s) and $originals original(s) in the zip, none in the lab"

echo "--- a second import of the same zip changes nothing"
snapshot() { (cd "$lab" && find . -type f -exec shasum -a 256 {} + | sort); }
snapshot >"$scratch/before"
import >"$scratch/second"
tail -1 "$scratch/second"
if ! grep -q '^0 file(s) copied;' "$scratch/second"; then
    echo "powder_flow: the second import copied something" >&2
    exit 1
fi
snapshot >"$scratch/after"
if ! cmp -s "$scratch/before" "$scratch/after"; then
    echo "powder_flow: the second import changed a byte:" >&2
    diff "$scratch/before" "$scratch/after" >&2 || true
    exit 1
fi

echo "powder_flow: held. The drill ran, and the lab kept it whole, twice."
