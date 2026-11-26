#!/bin/sh
# The Simulator's fixture scan, made at test time from a P14 head (the M45 plan's P36), so the repo
# holds no binary scan.
#
#   app/tool/scan_fixture.sh && app/tool/sim_test.sh integration_test/scan_test.dart 2>&1 | tail -20
#
# Three steps, each a tool that already does its part: `crates/gear`'s `scan_fixture_obj` example
# writes a typed 7 iron's head as an OBJ in metres, ModelIO (`scan_fixture.swift`, run on this Mac)
# writes that as a USD layer, and Apple's `usdzip` packs the layer into a USDZ, stored and aligned as
# the format asks. The result is `app/integration_test/fixtures/scan-7i.usdz`, gitignored with the
# folder, which a Simulator app reads as the host path it is, and which the import test hands the app
# as the document picker would (a native picker cannot be driven from a test, as `PhotoSource`'s
# cannot). Made afresh on every run, in a few seconds, so it is always the head the crate draws now.
# No stdin is read.
set -eu

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
repo_dir=$(dirname "$app_dir")
. "$tool_dir/env.sh"

fixtures="$app_dir/integration_test/fixtures"
work="$repo_dir/target/m45/scan-fixture"
mkdir -p "$fixtures" "$work"

(cd "$repo_dir" && cargo run -q -p gear --example scan_fixture_obj -- "$work/head-7i.obj" </dev/null)
xcrun --sdk macosx swift "$tool_dir/scan_fixture.swift" "$work/head-7i.obj" "$work/head-7i.usdc" </dev/null

# `usdzip` names each entry by the path it is given, so it runs where the layer is, and the
# package's first entry is `head-7i.usdc` with no folder before it.
rm -f "$fixtures/scan-7i.usdz"
(cd "$work" && usdzip "$fixtures/scan-7i.usdz" head-7i.usdc </dev/null)
echo "scan_fixture: $fixtures/scan-7i.usdz, $(wc -c <"$fixtures/scan-7i.usdz" | tr -d ' ') bytes"
