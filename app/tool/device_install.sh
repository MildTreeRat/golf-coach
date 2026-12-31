#!/bin/sh
# Builds the latest release app from this working tree and installs it on the iPhone connected via USB.
#
#   app/tool/device_install.sh [--device <id|udid|name>]
#
# Unlike app/tool/device_restore.sh (which picks the first paired device CoreDevice lists and can
# restore a Documents/ backup), this targets a USB-connected ("wired") physical iPhone so a nearby
# Wi-Fi-paired phone is ignored. It never uninstalls the app first, so if dev.golfcoach.lab is already
# installed under the same signing team, its container and Documents/ data are preserved.
#
# Why it runs xcodebuild instead of `flutter build ios --release` alone:
# `flutter build ios --release` builds for generic/platform=iOS without -allowProvisioningUpdates, so
# it cannot register a new phone's UDID into the provisioning profile. Targeting the connected phone
# with `-destination id=<udid> -allowProvisioningUpdates` lets Xcode add it automatically when signed
# in to the team in app/ios/Flutter/Signing.xcconfig.
#
# First-time setup on a phone that cannot be automated:
# - Unlock the phone and tap "Trust This Computer" when prompted.
# - Enable Developer Mode under Settings → Privacy & Security → Developer Mode (requires a reboot).
# - After install, trust the developer profile under Settings → General → VPN & Device Management.
# - With a free Personal Team (7-day expiry), Apple limits registered devices and active signed apps.

set -eu

target=""
while [ $# -gt 0 ]; do
    case "$1" in
        --device)
            if [ $# -lt 2 ]; then
                echo "usage: app/tool/device_install.sh [--device <id|udid|name>]" >&2
                exit 2
            fi
            target=$2
            shift 2
            ;;
        -h|--help)
            echo "usage: app/tool/device_install.sh [--device <id|udid|name>]"
            exit 0
            ;;
        *)
            echo "usage: app/tool/device_install.sh [--device <id|udid|name>]" >&2
            exit 2
            ;;
    esac
done

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
. "$tool_dir/env.sh"

bundle=dev.golfcoach.lab
signing_xcconfig="$app_dir/ios/Flutter/Signing.xcconfig"
if [ ! -f "$signing_xcconfig" ]; then
    echo "device_install: missing $signing_xcconfig (set DEVELOPMENT_TEAM and CODE_SIGN_STYLE=Automatic)" >&2
    exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/golf-device-install.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
trap 'exit 130' INT TERM

xcrun devicectl list devices --quiet --json-output "$scratch/devices.json" </dev/null >/dev/null

# Pick the target physical iPhone and output tab-separated:
# identifier \t udid \t name \t model \t dev_mode \t transport
device_line=$(python3 - "$scratch/devices.json" "$target" <<'PY'
import json
import sys

path, target = sys.argv[1], sys.argv[2]
with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)

devices = data.get("result", {}).get("devices", [])
iphones = []
for d in devices:
    hw = d.get("hardwareProperties", {})
    if hw.get("platform") != "iOS" or hw.get("reality") != "physical":
        continue
    if hw.get("deviceType") != "iPhone":
        continue
    conn = d.get("connectionProperties", {})
    props = d.get("deviceProperties", {})
    iphones.append({
        "id": d.get("identifier") or "",
        "udid": hw.get("udid") or "",
        "name": props.get("name") or "iPhone",
        "model": hw.get("marketingName") or hw.get("productType") or "iPhone",
        "dev_mode": props.get("developerModeStatus") or "unknown",
        "pairing": conn.get("pairingState") or "unknown",
        "transport": conn.get("transportType") or "none",
    })

def fmt(dev):
    return f"{dev['name']} ({dev['model']}, udid={dev['udid']}, transport={dev['transport']}, pairing={dev['pairing']})"

if target:
    matches = [d for d in iphones if target in (d["id"], d["udid"], d["name"])]
    if not matches:
        print(f"device_install: no physical iPhone matching '{target}'", file=sys.stderr)
        for d in iphones:
            print(f"  seen: {fmt(d)}", file=sys.stderr)
        sys.exit(1)
    if len(matches) > 1:
        print(f"device_install: multiple iPhones match '{target}':", file=sys.stderr)
        for d in matches:
            print(f"  {fmt(d)}", file=sys.stderr)
        sys.exit(1)
    chosen = matches[0]
else:
    wired = [d for d in iphones if d["transport"] == "wired"]
    if not wired:
        print("device_install: no USB-connected (wired) iPhone found.", file=sys.stderr)
        if iphones:
            print("  Unlock the phone, plug it in via USB, and tap 'Trust This Computer'.", file=sys.stderr)
            for d in iphones:
                print(f"  seen: {fmt(d)}", file=sys.stderr)
        else:
            print("  Unlock the phone, plug it in via USB, and tap 'Trust This Computer'.", file=sys.stderr)
        sys.exit(1)
    if len(wired) > 1:
        print("device_install: multiple USB-connected iPhones found; re-run with --device <udid>:", file=sys.stderr)
        for d in wired:
            print(f"  {fmt(d)}", file=sys.stderr)
        sys.exit(1)
    chosen = wired[0]

if chosen["pairing"] != "paired":
    print(f"device_install: {fmt(chosen)} is not paired with this Mac.", file=sys.stderr)
    print("  Unlock the phone and tap 'Trust This Computer' (or pair it in Xcode → Window → Devices and Simulators).", file=sys.stderr)
    sys.exit(1)

if not chosen["id"] or not chosen["udid"]:
    print(f"device_install: missing identifier or UDID for {fmt(chosen)}", file=sys.stderr)
    sys.exit(1)

if chosen["dev_mode"] == "disabled":
    print(f"device_install: Developer Mode is disabled on {chosen['name']} ({chosen['model']}).", file=sys.stderr)
    print("  Turn it on under Settings → Privacy & Security → Developer Mode (requires a reboot), then re-run.", file=sys.stderr)
    sys.exit(1)

print("\t".join([
    chosen["id"],
    chosen["udid"],
    chosen["name"],
    chosen["model"],
    chosen["dev_mode"],
    chosen["transport"],
]))
PY
)

IFS='	' read -r device udid device_name device_model dev_mode transport <<EOF
$device_line
EOF

echo "device_install: target is $device_name ($device_model, udid=$udid, transport=$transport)"

if xcrun devicectl device info apps --device "$device" --bundle-id "$bundle" --quiet \
    --json-output "$scratch/apps.json" </dev/null >/dev/null 2>&1 &&
    plutil -extract result.apps.0.bundleIdentifier raw "$scratch/apps.json" >/dev/null 2>&1; then
    echo "device_install: $bundle is already installed — updating in place (app data will be kept)"
else
    echo "device_install: $bundle is not currently installed — performing a fresh install"
fi

echo "device_install: preparing Flutter config for Release..."
(cd "$app_dir" && flutter build ios --release --config-only </dev/null)

echo "device_install: building and signing Release for $udid..."
(
    cd "$app_dir/ios"
    xcodebuild \
        -workspace Runner.xcworkspace \
        -scheme Runner \
        -configuration Release \
        -destination "id=$udid" \
        -allowProvisioningUpdates \
        build </dev/null >"$scratch/xcodebuild.log" 2>&1 || {
        tail -n 60 "$scratch/xcodebuild.log" >&2
        echo "device_install: xcodebuild failed (see output above)" >&2
        exit 1
    }
    xcodebuild \
        -workspace Runner.xcworkspace \
        -scheme Runner \
        -configuration Release \
        -destination "id=$udid" \
        -showBuildSettings </dev/null >"$scratch/settings.txt" 2>/dev/null
)

app_path=$(python3 - "$scratch/settings.txt" <<'PY'
import sys

settings = {}
with open(sys.argv[1], "r", encoding="utf-8") as f:
    for line in f:
        if " = " in line:
            k, v = line.split(" = ", 1)
            settings[k.strip()] = v.strip()

built_dir = settings.get("TARGET_BUILD_DIR") or settings.get("BUILT_PRODUCTS_DIR")
wrapper = settings.get("WRAPPER_NAME")
if not built_dir or not wrapper:
    sys.exit(1)
print(f"{built_dir}/{wrapper}")
PY
)

if [ ! -d "$app_path" ]; then
    echo "device_install: built app not found at $app_path" >&2
    exit 1
fi

echo "device_install: installing $app_path..."
xcrun devicectl device install app --device "$device" "$app_path" --quiet </dev/null
echo "device_install: installed on $device_name, $(date '+%Y-%m-%d %H:%M:%S %z')"

if xcrun devicectl device process launch --device "$device" "$bundle" --quiet </dev/null >/dev/null 2>&1; then
    echo "device_install: the app launched on $device_name"
else
    echo "device_install: the app is installed on $device_name and the phone refused to launch it: trust the developer" \
        "profile under Settings → General → VPN & Device Management" >&2
    exit 3
fi
