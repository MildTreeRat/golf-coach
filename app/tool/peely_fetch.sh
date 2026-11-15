#!/bin/sh
# Peely's three pictures, fetched from their pinned sources and written where the app reads them (M48).
#
#   app/tool/peely_fetch.sh [--icon PATH] [--check | --clean]
#
# Why a tool and not committed files: this repo is public and Peely is Epic Games' art (the M48
# plan's D5), so app/tool/peely.json pins each picture by digest and this puts the bytes on the one
# machine that builds the app. Nothing it writes is tracked. The originals go to app/.peely/, kept
# byte for byte, and what the app reads goes to git-ignored places: two sets in the asset catalog,
# app/ios/Flutter/Peely.xcconfig, and app/assets/peely/welcome.png. A clone that never runs this
# still builds, with Flutter's default icon and no picture (D6).
#
# With no mode it copies the user's icon from --icon (by default the manifest's path, on the
# Desktop), downloads the two wiki pictures, and refuses by name any original whose SHA-256, and for
# the wiki's also SHA-1, disagrees with the manifest. A refused picture leaves no output at all,
# because a derived file that outlived its pin would claim a source nobody checked. An original
# already in app/.peely/ whose digests hold is not fetched again, so a later run needs neither the
# network nor the Desktop. The outputs are derived afresh on every run, so a size changed in the
# manifest lands on the next one.
#
# --check writes nothing, and exits 0 only when every original's digests hold and every output is
# present at the manifest's size and alpha. --clean removes the outputs and keeps app/.peely/, which
# is how a phase proves the app builds and passes without Peely (the plan's rule 4).
#
# Only what macOS ships (D9): curl, shasum, sips and plutil, which reads the JSON manifest, so no
# Python and no image package. PEELY_MANIFEST names another manifest, which is how a refusal is
# tested without editing the committed one. Every command is held off stdin, because a phase runs
# this with no terminal, and a tool that stops to ask would hang until the call's timeout.
set -eu

usage() {
    echo "usage: app/tool/peely_fetch.sh [--icon PATH] [--check | --clean]" >&2
    exit 2
}

mode=fetch
icon_path=
while [ $# -gt 0 ]; do
    case $1 in
        --icon)
            [ $# -ge 2 ] || usage
            icon_path=$2
            shift 2
            ;;
        --check | --clean)
            [ "$mode" = fetch ] || usage
            mode=${1#--}
            shift
            ;;
        *) usage ;;
    esac
done
# A path given to a mode that copies nothing is a mistake worth naming rather than ignoring.
if [ -n "$icon_path" ] && [ "$mode" != fetch ]; then
    echo "peely: --icon has no meaning with --$mode" >&2
    exit 2
fi

tool_dir=$(cd "$(dirname "$0")" && pwd)
app_dir=$(dirname "$tool_dir")
manifest=${PEELY_MANIFEST:-$tool_dir/peely.json}
originals=$app_dir/.peely
catalog=$app_dir/ios/Runner/Assets.xcassets
icon_set=$catalog/PeelyIcon.appiconset
launch_set=$catalog/PeelyLaunch.imageset
xcconfig=$app_dir/ios/Flutter/Peely.xcconfig
welcome_dir=$app_dir/assets/peely

# The manifest's keys, in the order a refusal is reported. Where each one's outputs go is this
# tool's (`picture_of` and `remove_outputs`), and what they are made from and at what size is the
# manifest's.
images="icon launch welcome"

if [ ! -f "$manifest" ]; then
    echo "peely: no manifest at $manifest" >&2
    exit 1
fi

# One value from the manifest, or nothing when the key is absent. Every key an image must have is
# proved present below, before anything is fetched, because a lookup that failed inside a `$(...)`
# would read as an empty answer, and an empty pin must never read as one that holds.
field() {
    plutil -extract "images.$1.$2" raw -o - "$manifest" </dev/null 2>/dev/null || true
}

for name in $images; do
    for key in original sha256 width derived.size derived.alpha; do
        if [ -z "$(field "$name" "$key")" ]; then
            echo "peely: $manifest has no images.$name.$key" >&2
            exit 1
        fi
    done
    if [ -z "$(field "$name" url)$(field "$name" path)" ]; then
        echo "peely: $manifest gives images.$name neither a url nor a path" >&2
        exit 1
    fi
done

digest() {
    shasum -a "$1" "$2" </dev/null 2>/dev/null | cut -d ' ' -f 1
}

# Prints how file $2 disagrees with image $1's pins, both digests named, or nothing when both hold.
disagreement() {
    want=$(field "$1" sha256)
    got=$(digest 256 "$2")
    if [ "$got" != "$want" ]; then
        echo "its SHA-256 is ${got:-unreadable}, and the manifest pins $want"
        return 0
    fi
    want=$(field "$1" wiki_sha1)
    if [ -n "$want" ]; then
        got=$(digest 1 "$2")
        if [ "$got" != "$want" ]; then
            echo "its SHA-1 is ${got:-unreadable}, and the wiki records $want"
        fi
    fi
}

original_of() {
    echo "$originals/$(field "$1" original)"
}

# The derived picture of image $1, the file --check measures.
picture_of() {
    case $1 in
        icon) echo "$icon_set/icon.png" ;;
        launch) echo "$launch_set/launch.png" ;;
        welcome) echo "$welcome_dir/welcome.png" ;;
    esac
}

# The asset-catalog set image $1's picture sits in, or nothing for the welcome, a Flutter asset.
set_of() {
    case $1 in
        icon) echo "$icon_set" ;;
        launch) echo "$launch_set" ;;
    esac
}

# Every output of image $1 goes, picture or not. The xcconfig is the icon's, because naming a set
# that is absent fails the build, which is the one thing a missing Peely must never do (D6).
remove_outputs() {
    case $1 in
        icon) rm -rf "$xcconfig" "$icon_set" ;;
        launch) rm -rf "$launch_set" ;;
        welcome) rm -f "$welcome_dir/welcome.png" ;;
    esac
}

refuse() {
    echo "peely: refused $1 from $2: $3" >&2
}

# Puts image $1's original in app/.peely/, unless the one there already holds. A download or copy
# lands beside it as .part and is moved in only once both digests hold, so a refused fetch never
# overwrites a kept original, and never leaves a half-written one where a later run would trust it.
fetch_original() {
    kept=$(original_of "$1")
    if [ -f "$kept" ] && [ -z "$(disagreement "$1" "$kept")" ]; then
        echo "peely: $1: kept in app/.peely/, not fetched again"
        return 0
    fi
    part=$kept.part
    rm -f "$part"
    url=$(field "$1" url)
    if [ -n "$url" ]; then
        from=$url
        if ! curl -fsSL --retry 2 -o "$part" "$url" </dev/null; then
            rm -f "$part"
            refuse "$1" "$from" "the download failed"
            return 1
        fi
    else
        from=${icon_path:-$(field "$1" path)}
        case $from in
            "~/"*) from=$HOME/${from#"~/"} ;;
        esac
        if [ ! -f "$from" ]; then
            refuse "$1" "$from" "no such file, and none kept in app/.peely/; name it with --icon PATH"
            return 1
        fi
        if ! cp "$from" "$part"; then
            rm -f "$part"
            refuse "$1" "$from" "the copy failed"
            return 1
        fi
    fi
    reason=$(disagreement "$1" "$part")
    if [ -n "$reason" ]; then
        rm -f "$part"
        refuse "$1" "$from" "$reason"
        return 1
    fi
    mv "$part" "$kept" || return 1
    echo "peely: $1: fetched from $from"
}

# What sips measures of file $2, as one word: its pixel width, height or alpha (yes or no).
measure() {
    sips -g "$1" "$2" </dev/null 2>/dev/null | sed -n "s/^ *$1: //p"
}

# Prints how image $1's derived picture disagrees with the manifest, or nothing when it agrees.
misfit() {
    picture=$(picture_of "$1")
    if [ ! -f "$picture" ]; then
        echo "no $picture"
        return 0
    fi
    size=$(field "$1" derived.size)
    width=$(measure pixelWidth "$picture")
    height=$(measure pixelHeight "$picture")
    if [ "$width" != "$size" ] || [ "$height" != "$size" ]; then
        echo "$picture is ${width}x$height, and the manifest says ${size}x$size"
        return 0
    fi
    case $(field "$1" derived.alpha) in
        true) want=yes ;;
        *) want=no ;;
    esac
    alpha=$(measure hasAlpha "$picture")
    if [ "$alpha" != "$want" ]; then
        echo "$picture has alpha '$alpha', and the manifest wants '$want'"
    fi
}

contents_json() {
    cat <<EOF
{
  "images" : [
    $1
  ],
  "info" : {
    "author" : "xcode",
    "version" : 1
  }
}
EOF
}

# Writes image $1's outputs from its kept original. The icon's xcconfig is written last, so that it
# never names a set that is not yet whole.
derive() {
    kept=$(original_of "$1")
    picture=$(picture_of "$1")
    size=$(field "$1" derived.size)
    remove_outputs "$1"
    mkdir -p "$(dirname "$picture")" || return 1
    case $1 in
        icon)
            # The original is a JPEG and the catalog wants a PNG, so the icon is never a copy.
            sips -s format png -z "$size" "$size" "$kept" --out "$picture" </dev/null >/dev/null ||
                return 1
            ;;
        *)
            if [ "$size" = "$(field "$1" width)" ]; then
                cp "$kept" "$picture" || return 1
            else
                sips -z "$size" "$size" "$kept" --out "$picture" </dev/null >/dev/null || return 1
            fi
            ;;
    esac
    reason=$(misfit "$1")
    if [ -n "$reason" ]; then
        refuse "$1" "$kept" "sips wrote a picture the manifest does not describe: $reason"
        return 1
    fi
    case $1 in
        icon)
            # A single universal 1024 entry, Xcode 14's single-size icon, from which actool makes
            # every size the device asks for.
            contents_json "{
      \"filename\" : \"icon.png\",
      \"idiom\" : \"universal\",
      \"platform\" : \"ios\",
      \"size\" : \"${size}x$size\"
    }" >"$icon_set/Contents.json" || return 1
            cat >"$xcconfig" <<EOF || return 1
// Written by app/tool/peely_fetch.sh and git-ignored (the M48 plan's D5 and D6). Debug.xcconfig and
// Release.xcconfig name the tracked AppIcon and then include this with \`#include?\`, so this later
// assignment wins only on a machine that has fetched Peely. \`peely_fetch.sh --clean\` removes it.
ASSETCATALOG_COMPILER_APPICON_NAME = PeelyIcon
EOF
            ;;
        launch)
            # Declared at 3x, so its own size is about the size it is drawn at, 341 points, should a
            # constraint ever leave it to its intrinsic size.
            contents_json "{
      \"filename\" : \"launch.png\",
      \"idiom\" : \"universal\",
      \"scale\" : \"3x\"
    }" >"$launch_set/Contents.json" || return 1
            ;;
    esac
    echo "peely: $1: wrote $picture, ${size}x$size, $(wc -c <"$picture" | tr -d ' ') bytes"
}

# Prints what is wrong with image $1 as it stands, or nothing.
fault() {
    kept=$(original_of "$1")
    if [ ! -f "$kept" ]; then
        echo "no original at $kept"
        return 0
    fi
    reason=$(disagreement "$1" "$kept")
    if [ -n "$reason" ]; then
        echo "the original at $kept: $reason"
        return 0
    fi
    set_dir=$(set_of "$1")
    if [ -n "$set_dir" ] && [ ! -f "$set_dir/Contents.json" ]; then
        echo "no $set_dir/Contents.json"
        return 0
    fi
    if [ "$1" = icon ] && [ ! -f "$xcconfig" ]; then
        echo "no $xcconfig"
        return 0
    fi
    misfit "$1"
}

failed=
case $mode in
    clean)
        for name in $images; do
            remove_outputs "$name"
        done
        echo "peely: outputs removed; the originals in app/.peely/ are kept"
        ;;
    check)
        for name in $images; do
            reason=$(fault "$name")
            if [ -n "$reason" ]; then
                echo "peely: $name: $reason" >&2
                failed="$failed $name"
            else
                echo "peely: $name: holds"
            fi
        done
        ;;
    fetch)
        mkdir -p "$originals"
        for name in $images; do
            if fetch_original "$name" && derive "$name"; then
                :
            else
                remove_outputs "$name"
                failed="$failed $name"
            fi
        done
        ;;
esac

if [ -n "$failed" ]; then
    echo "peely: failed:$failed" >&2
    exit 1
fi
