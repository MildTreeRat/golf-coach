# Plan: M48 — Peely: the app's icon, its launch screen and its welcome

**Tier: TARGET.** This is a plan, not a record of what was built. Verify every claim in it against code
before acting on one. Phase findings are appended as phases close, and a finding that contradicts the plan
wins, except that a decision (D-number) moves only with the user's word.

**Planned**: 2026-11-14, on the Mac, from the user's ask: "m48. Peely is on the Desktop", where Peely is
`~/Desktop/peelosopher.jpeg`, a 360×360 JPEG of Fortnite's *Peelosopher Bananocrates* bust on white.
**Milestone**: [ROADMAP §M48](../../ROADMAP.md#m48-peely--the-apps-icon-its-launch-screen-and-its-welcome).
This file is the phase list, and where it and the ROADMAP disagree, **this file wins**.

**Level: L1 for the engine, local to the app shell.** No Rust changes, no `contracts` shape, no version
key (`ANALYSIS_VERSION`, `SCREEN_PARSER_VERSION`, `CAREER_VERSION` and `TAPE_READER_VERSION` all stay
where they are), and no vector. What it touches is `app/ios/` (the asset catalog, the launch storyboard and
two xcconfigs), one Dart screen, `app/pubspec.yaml`, `.gitignore` and two new files in `app/tool/`.

**How this runs.** Small phases, one gate each, each committing its own work.
- 🪟 **any desk**: docs.
- 🍎 **the Mac**: Flutter, Xcode and the Simulator. Every 🍎 phase starts with `. app/tool/env.sh`.
- 🧍 **attended**: something only the user can do.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan, the ROADMAP's M48 row and section, M40's distribution note, the doc map's count | ✅ Done *(2026-11-14)* |
| **P1** | 🍎 The manifest and the fetch tool: three pinned images, kept out of git | ✅ Done *(2026-11-14)* |
| **P2** | 🍎 The app icon: the user's Peelosopher, chosen by an optional xcconfig | ✅ Done *(2026-11-14)* |
| **P3** | 🍎 The launch screen: the Peelosopher full length on the app's dark surface | ✅ Done *(2026-11-14)* |
| **P4** | 🍎 The welcome: Peely waving on the setup screen | ✅ Done *(2026-11-15)* |
| **P5** | 🧍 On the iPhone: installed over the data, and the user looks | ✅ Done *(2026-11-15)* |
| **P6** | 🪟 Close: WORKLOG, ROADMAP and the close commit | ✅ Done *(2026-11-15)* |

---

## The ask, in one paragraph

The user put a picture of Peely, Fortnite's banana, in the *Peelosopher Bananocrates* outfit, on the Mac's
Desktop and raised M48 with it. The app on their iPhone still wears Flutter's default blue icon and a blank
white launch screen. In the interview they asked for three things: **that picture as the app icon**, as it
is; **a full-length Peelosopher on the launch screen**; and **Peely waving on the setup screen** ("Who is
swinging?"), the first thing a new golfer sees. The launch and welcome pictures were picked from a contact
sheet of variants found online (the Fortnite wiki), as the user asked: "try and see if you can find
different variations of him online for the launch and in-app mascot. The app icon should be the one I
found."

## Non-goals

Each was offered in the interview and not chosen. A later milestone may take any of them up.
- **No coach persona.** The Claude coaching text does not speak as "the Peelosopher". No prompt changes,
  and the coach eval does not move.
- **No other mascot spots**: not the empty History, Profile or Drills pages, not the drill block's sheet,
  not beside an import's progress bar.
- **No words**: the welcome is a picture only. No greeting line, no speech bubble.
- **No new display name**: the app stays "Golf Coach" (the M38 plan's C19).
- **No dark or tinted icon variants.** One icon image. iOS tints it itself if the user picks tinted icons.

---

## Decisions

- **D1 — Scope is three places**: the app icon, the launch screen, and the setup screen. Nothing else in the
  app changes (see Non-goals).
- **D2 — The icon is the user's own picture, as it is.** `~/Desktop/peelosopher.jpeg`, SHA-256
  `c4f8d5c064d1e10e7c2713da2512e3e4eb1ea86bb258bbeee7dfebc9b359c51b`, 360×360, RGB with no alpha, white
  background, cut off at the shoulders. It is upscaled once to the 1024×1024 master Xcode's single-size icon
  needs. That costs nothing on the phone, because the home screen draws a 60-point icon at 3x, 180 px,
  half the source. No recomposition, no cut-out, no new background. The output must have **no alpha
  channel**, because iOS fills an icon's transparent pixels with black.
- **D3 — The launch screen is #1, the full-length Peelosopher, on the app's dark surface.** It is the wiki's
  `File:Peelosopher Bananocrates (Featured) - Outfit - Fortnite.png`: 1024×1024 RGBA, transparent around
  the figure. It sits centred and aspect-fit, and the background is **the dark theme's
  `colorScheme.surface`**, the colour of the `Stage.loading` scaffold `app/lib/main.dart` paints first. The
  launch screen therefore hands over to the app with no flash. The colour is derived from
  `golfTheme(Brightness.dark)` (`app/lib/src/ui/theme.dart`) and pinned by a test. It is never retyped by
  eye. It stays dark even when the user's Appearance is Light, because a launch screen is static and dark
  is the app's default (`Appearance.dark`).
- **D4 — The welcome is #4, Peely waving, picture only.** It is the wiki's `File:Peely (Party Hub Icon) -
  Outfit - Fortnite.png`: 1600×1600, a palette PNG with transparency. It goes above "Who is swinging?" on
  `SetupScreen` (`app/lib/src/screens/setup_screen.dart`). That one screen is both the first run's setup
  and Settings → Add a golfer (its doc comment, P27), so Peely waves in both, as the user chose.
- **D5 — No Peely image ever enters git.** `github.com/MildTreeRat/golf-coach` is **public** (the GitHub
  API answered 200 unauthenticated on 2026-11-14), and Peely is Epic Games' art. A committed manifest pins
  each image by SHA-256, as `crates/ocr/models.json` pins the OCR weights. A fetch tool downloads the two
  wiki images, copies the user's icon from a path, checks every hash, and writes the derived files into
  git-ignored places. **Every phase's done criteria include that `git status --porcelain` shows no image
  under `app/`, and that `git check-ignore` names each output.**
- **D6 — A clone with no Peely still builds, and every test stays green.** With nothing fetched, the app
  shows Flutter's default icon, the launch screen shows the dark surface with no picture, and the setup
  screen shows no picture and leaves no gap. So:
  - **The icon** is chosen by build setting. `ASSETCATALOG_COMPILER_APPICON_NAME` leaves
    `project.pbxproj` for `app/ios/Flutter/Debug.xcconfig` and `Release.xcconfig`, as `AppIcon` (the
    tracked Flutter default). A git-ignored `Peely.xcconfig`, written by the fetch tool, overrides it with
    `PeelyIcon` through `#include? "Peely.xcconfig"`. This is the same optional-include pattern
    `Signing.xcconfig` already uses (the M38 plan's C19). The `PeelyIcon.appiconset` directory is
    git-ignored whole.
  - **The launch picture** is a named image, `PeelyLaunch`, in a git-ignored `PeelyLaunch.imageset`. P3
    proves that the storyboard builds without it. If it does not, P3 stops and asks (see P3).
  - **The welcome picture** is `Image.asset` with an `errorBuilder` that draws nothing, from an asset
    directory that a committed placeholder keeps present in every clone.
- **D7 — Personal use only, and the plan says so where it will be read.** Using Peely on the user's own
  phone under the free Personal Team signing is fine. **Any distribution** must replace the icon, the
  launch picture and the welcome picture first: TestFlight, the App Store, or an install on anyone else's
  phone. That is M26's work, now under M40. P0 writes that into ROADMAP §M40.
- **D8 — The last check is the user's eyes on their own iPhone (P5)**, with the release build installed
  **over** the app by `app/tool/device_restore.sh` (no argument), which keeps the app's container and every
  shot and strike in it. **Never `flutter test -d <phone>` or `flutter drive` on the phone**: both
  uninstall the app when they end, and that deletes its data (the M38 plan's P30 findings 6 and 10).
- **D9 — No new dependency** (the M38 plan's rule 10: the Flutter SDK and the bridge alone at run time).
  No `flutter_launcher_icons`, no image package. The fetch tool uses only what macOS ships: `curl`,
  `shasum`, `sips` (resize and format) and `plutil` (to read the JSON manifest). It is macOS-only, which
  costs nothing, because an iOS build is too. **No Python** (ADR-035 clause 1: Python stays only where it
  is required).
- **D10 — The wiki serves WebP unless asked for the original.** Found at planning: `static.wikia.nocookie.net`
  answers a plain request for a `.png` with a **WebP transcode** (108,848 bytes for #1), and answers the
  same URL with `&format=original` appended with the uploaded PNG (350,634 bytes). That PNG's SHA-1 equals
  the wiki's own recorded `sha1` for the file. So every manifest URL carries `format=original`, and the
  manifest keeps the wiki's SHA-1 beside our SHA-256 as a second witness. If a hash disagrees, the tool
  **refuses by name** and writes nothing for that image. It never falls back to whatever bytes arrived.

### What was measured at planning (P1 confirms each one, and does not trust it)

| Image | For | Source | Bytes | Size | SHA-256 | Wiki SHA-1 |
|---|---|---|---|---|---|---|
| `icon` | the app icon (D2) | the user's `~/Desktop/peelosopher.jpeg` | 16,626 | 360×360 JPEG | `c4f8d5c064d1e10e7c2713da2512e3e4eb1ea86bb258bbeee7dfebc9b359c51b` | — |
| `launch` | the launch screen (D3) | `https://static.wikia.nocookie.net/fortnite/images/a/a4/Peelosopher_Bananocrates_%28Featured%29_-_Outfit_-_Fortnite.png/revision/latest?cb=20240425035051&format=original` | 350,634 | 1024×1024 RGBA PNG | `24ca992a1de902c6e435a5ec255b6ca7033f276422747d221c7bee9040b629a2` | `fad73674fd6cc32b6cd24346df4ff2591b3f2ae8` |
| `welcome` | the setup screen (D4) | `https://static.wikia.nocookie.net/fortnite/images/3/36/Peely_%28Party_Hub_Icon%29_-_Outfit_-_Fortnite.png/revision/latest?cb=20230105222728&format=original` | 391,681 | 1600×1600 palette PNG | `c4a2f35359e8568300cd03536e7cef0f96560325270838f69cf9771025179eb7` | `5c0c596a40b733bb153592b12a166689dccd485d` |

The wiki's file pages, for a person: `https://fortnite.fandom.com/wiki/File:Peelosopher_Bananocrates_(Featured)_-_Outfit_-_Fortnite.png`
and `https://fortnite.fandom.com/wiki/File:Peely_(Party_Hub_Icon)_-_Outfit_-_Fortnite.png`. The wiki's
API (`https://fortnite.fandom.com/api.php?action=query&titles=File:<name>&prop=imageinfo&iiprop=url|sha1|size`)
answers without a key. The HTML wiki pages answered WebFetch with HTTP 402, but `curl` reads the API and
the CDN.

### Where every output lives (all git-ignored except the placeholder)

| Path | What | Written by |
|---|---|---|
| `app/tool/peely.json` | the manifest: each image's source, bytes, size, SHA-256, wiki SHA-1, and what it is for. **Committed** | P1, by hand |
| `app/tool/peely_fetch.sh` | the fetch tool. **Committed** | P1 |
| `app/.peely/` | the originals as fetched, byte for byte (the user's theme: keep every source) | the tool |
| `app/ios/Runner/Assets.xcassets/PeelyIcon.appiconset/` | `Contents.json` (a single universal 1024 entry) and the 1024×1024 PNG with no alpha | the tool |
| `app/ios/Runner/Assets.xcassets/PeelyLaunch.imageset/` | `Contents.json` and the launch PNG | the tool |
| `app/ios/Flutter/Peely.xcconfig` | `ASSETCATALOG_COMPILER_APPICON_NAME = PeelyIcon` | the tool |
| `app/assets/peely/welcome.png` | the welcome picture, downscaled from 1600 to a size P1 records | the tool |
| `app/assets/peely/.gitignore` | `*` then `!.gitignore`, so the directory exists in every clone and nothing else in it is tracked. **Committed** | P1 |

---

## Rules

1. **Stop after every phase. Every time.** Mark the phase ✅ in the checklist above, append its findings
   under `## Phase findings` as `### Pn (date)`, and address anything a later phase needs to it by number
   ("**For P4**: …").
2. **Each phase commits its own work**, and only its own. The message starts `M48 Pn:` and ends with the
   attribution lines the session's system reminder gives.
3. **No image in git** (D5). Before every commit, `git status --porcelain` must name no `.png`, `.jpg`,
   `.jpeg` or `.webp` under `app/` except files that were tracked before M48. P3 may delete the tracked
   `LaunchImage.imageset` (see P3), and that is the one tracked image change allowed.
4. **A clone with nothing fetched builds and passes** (D6). P2, P3 and P4 each prove it by running
   `app/tool/peely_fetch.sh --clean`, building and testing, then fetching again.
5. **Nothing runs on the phone that uninstalls the app** (D8). P5 installs with `device_restore.sh` alone.
6. **If something in this plan turns out wrong, stop and ask** rather than improvising, above all if a
   build refuses a missing image (D6).

## Verify commands

```bash
. app/tool/env.sh                                   # every 🍎 phase, first; Flutter is not on PATH otherwise
app/tool/peely_fetch.sh                             # fetch, check and write everything (P1 on)
app/tool/peely_fetch.sh --check                     # exit 0 only if every output is present and every hash holds
app/tool/peely_fetch.sh --clean                     # remove the derived outputs, keep app/.peely/ (D6's proof)
cd app && flutter analyze && flutter test           # the Dart gate
cd app && flutter build ios --simulator --debug     # no signing needed; the .app is build/ios/iphonesimulator/Runner.app
plutil -p app/build/ios/iphonesimulator/Runner.app/Info.plist | grep -A4 CFBundleIcons   # which icon set was compiled in
app/tool/sim_test.sh integration_test/setup_test.dart 2>&1 | tail -20                   # the setup flow through real Rust
git status --porcelain && git check-ignore -v <path>                                    # rule 3
.venv/bin/python -m pytest tests/test_docs_truth.py # P0 and P6: the doc map's count
```

---

## Phases

### P0 — 🪟 This plan, the ROADMAP's M48 row and section, M40's distribution note, the doc map's count

**Goal**: other sessions can see M48 and where it stands.
**Read**: nothing beyond the interview. This file is P0's output.
**Touch**: `docs/plans/m48-peely.md` (new), `ROADMAP.md` (the status row between M47 and M49, a §M48 section
between §M47 and §M49, one line in §M40 for D7, and *Last Updated*), `docs/README.md` (the count: one more
document in `plans/`, in `docs/`, and in the total).
**Done when**: the docs truth test is green with this file staged (`git add` first, because the count is
`git ls-files`), and the commit `M48 P0: …` is made.

### P1 — 🍎 The manifest and the fetch tool: three pinned images, kept out of git

**Goal**: one command puts every Peely file where P2–P4 need it, from pinned sources, and none of it is
tracked.
**Read**: D2, D3, D4, D5, D9, D10 and the two tables above; `crates/ocr/models.json`'s `_comment`, for the
manifest's style (each constant says where it came from); `app/tool/env.sh` and `app/tool/sim_test.sh`'s
header, for the house style of a tool script (a header that says why, `set -eu`, nothing that waits on
stdin); `.gitignore` near line 75 (`app/ios/Flutter/Signing.xcconfig`), where the new ignores go.
**Touch**: `app/tool/peely.json` (new), `app/tool/peely_fetch.sh` (new, executable),
`app/assets/peely/.gitignore` (new), `.gitignore`.
**The tool**:
- `peely_fetch.sh [--icon PATH] [--check | --clean]`. `--icon` defaults to `~/Desktop/peelosopher.jpeg`.
  When `app/.peely/` already holds the icon original with the pinned hash, no path is needed at all, so a
  later run never depends on the Desktop.
- Fetch (or copy) each original into `app/.peely/` under its manifest name. Skip an original already there
  whose hash holds. Check SHA-256, and for wiki images also SHA-1, against the manifest. On a mismatch,
  name the image, both hashes and the URL, and exit non-zero.
- Derive the outputs with `sips`:
  - **icon**: 1024×1024 PNG with **no alpha**. Check with `sips -g hasAlpha`. If sips keeps an alpha
    channel, flatten it, and record how in the findings.
  - **launch**: the original 1024 PNG, copied. Record whether a smaller copy is worth it.
  - **welcome**: downscaled so that its drawn size at 3x is covered. P4 sets the drawn size. Start at 600
    px, and P4 may change it.
- Write each `Contents.json` and `Peely.xcconfig`. Read the manifest with `plutil -extract … raw` and not
  with Python (D9).
- `--check` writes nothing and exits 0 only when every output is present and every original's hash holds.
  `--clean` removes the derived outputs and keeps `app/.peely/`.
**Done when**: from nothing (`rm -rf app/.peely` and `--clean`), one run writes every output in the table
above, a second run downloads nothing, and `--check` exits 0. A deliberately wrong hash (a temporary edit to a copy
of the manifest, or an env override if the tool has one) is refused by name and leaves no output for that
image. `git status --porcelain` shows only the four committed files, and `git check-ignore -v` names a
rule for each output and for `app/.peely/`. The icon PNG has `hasAlpha: no` and the welcome PNG keeps its
transparency. **For P2–P4**, record each output's path, size and bytes.

### P2 — 🍎 The app icon: the user's Peelosopher, chosen by an optional xcconfig

**Goal**: with Peely fetched, the app's home-screen icon is D2's picture. Without it, the icon is Flutter's
default, and both builds succeed (D6).
**Read**: P1's findings; D2, D6; `app/ios/Flutter/Debug.xcconfig` and `Release.xcconfig` (two lines each);
`app/ios/Runner.xcodeproj/project.pbxproj`. The Runner target's three configurations each hold
`ASSETCATALOG_COMPILER_APPICON_NAME = AppIcon;` (Profile near line 397, Debug near 578, Release near 600).
Find them by grep, not by line. Each has a `baseConfigurationReference` to one of the two xcconfigs, and
Profile's is `Release.xcconfig`.
**Touch**: `project.pbxproj` (three lines removed), `Debug.xcconfig`, `Release.xcconfig`.
**Do**: delete the three target-level settings, because a target's own setting beats its base xcconfig. Give
each xcconfig `ASSETCATALOG_COMPILER_APPICON_NAME = AppIcon` followed by `#include? "Peely.xcconfig"`, so
the include's later assignment wins when the file exists. Keep `#include? "Signing.xcconfig"` where it is.
Add a comment line in each xcconfig saying why, in the house style.
**Done when**: `flutter build ios --simulator --debug` with Peely fetched gives a `Runner.app` whose
`Info.plist` names `PeelyIcon` under `CFBundleIcons` (and `CFBundleIcons~ipad`, if present). After
`--clean`, the same build names `AppIcon`. Fetch again afterwards. Installed on a booted Simulator
(`xcrun simctl install booted …`), a home-screen screenshot (`xcrun simctl io booted screenshot`) shows
the Peelosopher. Send it to the user with SendUserFile, and keep it out of git (put it under `target/`).
`flutter test` stays green. Shut the Simulator down at the end. **For P5**, record what the Simulator
showed.

### P3 — 🍎 The launch screen: the Peelosopher full length on the app's dark surface

**Goal**: the launch screen is D3: the dark surface, with the Peelosopher centred on it.
**Read**: P1's findings; D3, D6; `app/ios/Runner/Base.lproj/LaunchScreen.storyboard` (about 40 lines: today
a white view and a centred `LaunchImage` image view); `app/lib/main.dart` around `Stage.loading`, to see
what paints the first frame; `app/lib/src/ui/theme.dart` (`golfTheme`, `seed`).
**Touch**: `LaunchScreen.storyboard`, a new Dart test (for example `app/test/launch_screen_test.dart`), and
possibly `app/ios/Runner/Assets.xcassets/LaunchImage.imageset/` (deleted: Flutter's template image, a
blank one, which nothing names once the storyboard names `PeelyLaunch`).
**Do**:
- Set the view's `backgroundColor` to the sRGB components of `golfTheme(Brightness.dark).colorScheme.surface`.
  Compute them in Dart, and do not guess them.
- Point the image view at `PeelyLaunch`, with `scaleAspectFit`, centred, and its width a fixed fraction of
  the view's. Start at 0.7 and square, because the source is square. Update the storyboard's `<resources>`
  entry to match.
- The test reads the storyboard as text and checks its background colour against
  `golfTheme(Brightness.dark).colorScheme.surface`, to the nearest 1/255. If the seed ever moves, the test
  fails rather than the launch screen flashing.
**The risk this phase owns (D6)**: whether Xcode builds a storyboard that names an image the catalog lacks.
Expect a warning at most, but **prove it**: `--clean`, build, and record what `xcodebuild` or `flutter
build` printed. If it is an **error**, stop and ask. The fallback to propose is the icon's pattern: a
tracked `LaunchScreen.storyboard` with no image, a second storyboard with Peely, and
`UILaunchStoryboardName` set from a build setting that `Peely.xcconfig` overrides.
**Done when**: the test passes and `flutter test` is green. Both builds succeed (with Peely fetched, and
after `--clean`), and what the build printed is recorded. On the Simulator, a screenshot taken during
launch shows the Peelosopher on the dark surface. Take it by launching with `xcrun simctl launch` and
capturing at once, or record a video with `xcrun simctl io booted recordVideo` and pull a frame. Send it to
the user. **Launch screens are cached**: erase or reinstall the Simulator app before the screenshot, and
record what it took. **For P5**, say what clears the cache on a device without deleting the app.

### P4 — 🍎 The welcome: Peely waving on the setup screen

**Goal**: `SetupScreen` shows D4's Peely above "Who is swinging?" when the picture is fetched, and nothing
at all, with no gap, when it is not.
**Read**: P1's findings; D4, D6; `app/lib/src/screens/setup_screen.dart` (118 lines); `app/test/setup_test.dart`
and `app/test/fakes.dart` (how screens are pumped with no Rust); `app/test/settings_test.dart` (Add a
golfer pushes the same screen); `app/pubspec.yaml`'s `flutter:` block; `app/integration_test/setup_test.dart`.
**Touch**: `setup_screen.dart`, `pubspec.yaml` (`assets: - assets/peely/`), `app/test/setup_test.dart` (or a
new test beside it).
**Do**:
- A `Center` holding `Image.asset('assets/peely/welcome.png', key: ValueKey('peely-welcome'), height: H,
  errorBuilder: (_, _, _) => const SizedBox.shrink())`, first in the `ListView`, followed by the existing
  spacing. Choose H so that the Name field and Continue stay visible above the keyboard, which comes up at
  once because the field has `autofocus`. Start at 160 and adjust on the Simulator's smallest iPhone that
  the repo tests use. Record H **for P1's welcome size** (3·H px covers 3x). If H changes P1's downscale,
  edit the manifest's derived size and re-run the tool in this phase.
- The picture is decorative: give it `excludeFromSemantics: true`.
**Tests**: wrap the screen in a `DefaultAssetBundle`, once over a bundle that has the image and once over one
that throws for it. Pin that the first draws `peely-welcome` at height H, and that the second draws no
image and leaves the question at the top as before (compare the question's offset with an unchanged
screen, or with no picture at all). These tests must pass whether or not the developer has fetched Peely,
so neither may read the real asset.
**Done when**: `flutter analyze` and `flutter test` are green. They are also green after `--clean`.
`flutter build ios --simulator --debug` succeeds both ways. List the built `flutter_assets/assets/peely/`
and confirm it holds `welcome.png`, and record whether the placeholder `.gitignore` was bundled too. A
hidden file should be skipped. If it is not, it is harmless, but say so. `sim_test.sh
integration_test/setup_test.dart` passes. A Simulator screenshot of setup with the keyboard up is sent to
the user. **For P5**, record H and the screenshot's path.

### P5 — 🧍 On the iPhone: installed over the data, and the user looks

**Goal**: the user sees all three on their own phone, and every shot and strike on it survives the install.
**Read**: D8; the findings of P2, P3 and P4; `app/tool/device_restore.sh`'s header (with no argument it
builds the release app and installs it over the app on the phone, keeping the container);
`app/ios/Flutter/Signing.xcconfig` exists (`git check-ignore` names it). The M38 plan's C20 and P30
findings are the history, if something fails.
**The session does**: `app/tool/peely_fetch.sh --check` first, which must exit 0. Then `xcrun devicectl
list devices` to find the phone, then `app/tool/device_restore.sh` with **no argument**. Record the
build's time and whether the phone kept its trust.
**The user does**, on the phone:
1. Look at the home screen: is the icon the Peelosopher?
2. Open the app: is the launch screen the Peelosopher on dark? If the old white screen shows, **restart the
   phone and open it again** before judging, because iOS caches launch screens. P3's finding says what
   else clears the cache.
3. Settings → **Add a golfer**: is Peely waving above "Who is swinging?", with the field and Continue
   visible over the keyboard? Then **go back without creating a golfer**.
4. Open History, Profile and Drills: are their shots and strikes all there?
**Done when**: the user answers yes to 1–4, or names what to change. A change to size or placement is made
in this phase if it is small: the launch fraction from P3, or H from P4. Re-install with
`device_restore.sh` and ask again. A change to which picture is used, or where it goes, is a decision: stop
and record it for the user. Record the device, the iOS version and the user's words.

### P6 — 🪟 Close: WORKLOG, ROADMAP and the close commit

**Goal**: M48 is recorded as done.
**Read**: every phase's findings; the top `WORKLOG.md` entry, for the form; ROADMAP's M48 row and section.
**Touch**: `WORKLOG.md` (a new top entry), `ROADMAP.md` (M48 ✅ with the date and the phase count, its
section's status, and *Last Updated*), this plan's checklist. Touch the memory only if something
non-obvious turned up that the repo does not record. The image-pinning pattern is in this plan and in the
manifest, so it needs no memory.
**Done when**: the docs truth test is green, `git status --porcelain` names no image (rule 3), and the
commit `M48 P6: …` is made.

---

## Exit

M48 is done when all of these hold:
1. With Peely fetched, the user's iPhone shows D2's picture as the app's icon, D3's Peelosopher on the
   dark surface at launch, and D4's Peely waving on the setup screen, in both its uses, and the user has
   said so (P5).
2. A clone with nothing fetched builds for the Simulator and passes `flutter analyze` and `flutter test`,
   showing Flutter's default icon, a dark launch screen and a setup screen with no picture and no gap (D6;
   P2–P4).
3. No Peely image is tracked by git, and `app/tool/peely.json` pins every one of them (D5).
4. ROADMAP §M40 says that any distribution replaces all three pictures first (D7).
5. No shot, strike or setting on the user's phone was lost (D8).

---

## Phase findings

### P0 (2026-11-14)

1. **The interview's answers are D1–D10.** The user chose the icon, the launch screen and an in-app
   mascot, and asked for variants found online for the last two. A contact sheet of twelve candidates
   from the Fortnite wiki was sent to them, and from it they chose #1 (the full-length Peelosopher) for
   launch and #4 (Peely waving) for the setup screen alone, out of four offered spots. They chose the dark
   surface for the launch background, keeping the images out of git with a fetch step, graceful absence,
   a picture with no words, Peely in both of setup's uses, and the iPhone as the last check.
2. **The repo is public** (D5), which is why no image is committed. The user knows Peely is Epic Games'
   art and chose personal use, with a note for distribution (D7).
3. **The wiki's CDN transcodes to WebP** unless `format=original` is asked for (D10). Without that flag the
   downloaded bytes match no hash the wiki publishes, so a pin taken from a plain download would hold
   only until the CDN changed its transcoder.
4. **The candidates were downloaded during planning** to the planning session's scratch directory, which
   is gone. Nothing from them is in the repo. P1 fetches again from the manifest.

### P1 (2026-11-14)

1. **Every planning measurement holds.** The user's `~/Desktop/peelosopher.jpeg` is 16,626 bytes, 360×360
   RGB JPEG with no alpha, at the pinned SHA-256. Both wiki downloads with `format=original` match the
   table's bytes, sizes and SHA-256, and the wiki API's `imageinfo` still records the same SHA-1 and size
   for each file. A plain request for #1 still answers `image/webp`, 108,848 bytes (D10).
2. **The tool is `app/tool/peely_fetch.sh`, POSIX `sh`** (this Mac's `/bin/sh` is bash 3.2), reading
   `app/tool/peely.json` with `plutil -extract … raw`. It checks the manifest for every key it needs before
   it fetches anything. It does this because a lookup that failed inside `$(...)` would read as an empty
   pin. A download or copy lands as `<name>.part` and is moved into `app/.peely/` only after both digests
   hold. So a refusal never overwrites a kept original. **A refused picture loses all of its outputs**,
   and for the icon that includes `Peely.xcconfig`. The outputs are derived afresh on every run, so a size
   changed in the manifest lands on the next run. **`PEELY_MANIFEST=<file>`** points the tool at another
   manifest, and that is how the refusal was tested.
3. **Proved**: from nothing (`rm -rf app/.peely`, `--clean`), one run fetched all three and wrote every
   output. A second run printed `kept in app/.peely/, not fetched again` three times. A third run used a
   `curl` shim that fails and `HOME` pointed away from the Desktop, and it still succeeded, so a later
   run needs neither the network nor the Desktop. `--check` exits 0. A copied manifest with launch's
   SHA-256 and welcome's wiki SHA-1 each off by one character refused both by name, with both digests and
   the URL, and exited 1. It left neither the `PeelyLaunch` set nor `welcome.png`, and the kept originals
   were untouched. `--icon` pointing at the wrong file, with no icon kept, refused it by name and removed
   the icon set and the xcconfig. A missing Desktop file is refused with "name it with --icon PATH".
4. **The outputs, for P2–P4** (sips on macOS 26.2 is deterministic here: two runs, same bytes):

   | Output | Size | Bytes | Alpha | SHA-256 (informational, not pinned) |
   |---|---|---|---|---|
   | `app/ios/Runner/Assets.xcassets/PeelyIcon.appiconset/icon.png` | 1024×1024 RGB | 757,996 | no | `21c1aecf…3c11` |
   | `app/ios/Runner/Assets.xcassets/PeelyLaunch.imageset/launch.png` | 1024×1024 RGBA | 350,634 | yes | the original's |
   | `app/assets/peely/welcome.png` | 600×600 RGBA | 350,436 | yes | `f83b09ab…b12b` |

   Beside them are each set's `Contents.json` and `app/ios/Flutter/Peely.xcconfig`. Derived digests are
   not pinned, because they belong to a sips version and not to the source.
5. **The icon needed no flattening.** `sips -s format png -z 1024 1024` writes the JPEG as RGB PNG,
   `hasAlpha: no`, and all four corners are opaque white. The tool re-measures `hasAlpha` after every write
   and in `--check`, against the manifest's `derived.alpha`. The welcome keeps its transparency: the
   palette PNG becomes 8-bit RGBA, with clear corners and 42.2% of pixels fully clear (42.5% in the
   original). The launch PNG is copied, because the manifest's size equals the original's width. **A
   smaller launch copy is not worth it**: at P3's 0.7 of the view's width, the widest iPhone (440 points
   at 3x) draws it at 924 px.
6. **`actool` compiles both sets cleanly** (run by hand into a scratch directory, `--app-icon PeelyIcon`,
   deployment target 16.0). It printed no warning, and its partial Info.plist names `PeelyIcon` under both
   `CFBundleIcons` and `CFBundleIcons~ipad`. **For P2**: that is what the Runner build should show once
   the xcconfigs include `Peely.xcconfig`. The comment the tool writes into that file already describes
   P2's `#include?`, and P2 makes it true. Until P2, the file is written and nothing reads it.
7. **For P3**: `PeelyLaunch.imageset/Contents.json` declares the one image as universal `"scale" : "3x"`.
   Its intrinsic size is therefore 341 points, close to its drawn size, should a constraint ever leave it
   to that. actool compiled it at scale 3.
8. **For P4**: `app/assets/peely/` exists with only `.gitignore` tracked (`*`, `!.gitignore`, under a
   two-line comment). `pubspec.yaml` does not name it yet. The manifest's `welcome.derived.size` is 600,
   which covers H up to 200. If 3·H passes 600, edit that number and re-run the tool. Its `from` note says
   the same.
9. **For P2–P4 (rule 4)**: `app/tool/peely_fetch.sh --clean` leaves only the two tracked sets in the
   catalog and an empty `app/assets/peely/` apart from its `.gitignore`. A plain re-run restores
   everything from `app/.peely/` with no download. `git check-ignore -v` names `.gitignore:82–85` for the
   originals, the two sets and the xcconfig, and `app/assets/peely/.gitignore:3` for `welcome.png`.
   `git status --porcelain` showed only the four new or changed files and this plan.

### P2 (2026-11-14)

1. **The icon is chosen by the xcconfigs now.** The Runner target's three `ASSETCATALOG_COMPILER_APPICON_NAME
   = AppIcon;` lines are gone from `project.pbxproj`, and `Debug.xcconfig` and `Release.xcconfig` each end
   with a comment, `ASSETCATALOG_COMPILER_APPICON_NAME = AppIcon` and `#include? "Peely.xcconfig"`, after the
   untouched `Signing.xcconfig` include. With Peely fetched, `xcodebuild -showBuildSettings` resolves
   `PeelyIcon` for Debug, Release and Profile (Profile through `Release.xcconfig`).
2. **The plan's build command fails, and not because of this phase.** `flutter build ios --simulator --debug`
   stops in the native-assets hook: `The rust-toolchain.toml does not include the target x86_64-apple-ios`.
   A generic Simulator build asks for both architectures, and `app/rust/rust-toolchain.toml` names only
   arm64 ones. This is the M38 plan's P17 finding 4, which already called a fourth target the user's
   decision. So, as M38 did, every build here was arm64-only, through `flutter run -d <iPhone 17 udid>
   --debug --no-resident </dev/null`. That writes the same `build/ios/iphonesimulator/Runner.app` the
   Verify line reads, installs it and launches it, and then exits. No tracked file changed to make it build.
   **For P3 and P4**: use that command (or `sim_test.sh`'s build) wherever the plan says `flutter build ios
   --simulator --debug`. Do not add `x86_64-apple-ios`, because that is the user's call.
3. **Proved both ways.** With Peely fetched, the built `Info.plist` names `PeelyIcon` under `CFBundleIcons` and
   `CFBundleIcons~ipad` (`PeelyIcon60x60`, `PeelyIcon76x76`), as P1 finding 6 predicted. After `--clean`
   (no `Peely.xcconfig`, no `PeelyIcon` set), the same build succeeds and names `AppIcon` in both. Peely was
   fetched again afterwards, `--check` exits 0, `flutter analyze` is clean and `flutter test` passes all 227.
   **The build tree is incremental**: after `--clean`, `Runner.app` still held the earlier
   `PeelyIcon60x60@2x.png` loose files beside the new `AppIcon` ones, because Xcode does not remove a stale
   product. The `Info.plist` decides which icon is shown, so this is harmless. It also means **a stale file in
   `Runner.app` proves nothing about what a fresh clone gets**. Read the `Info.plist`.
4. **For P5, what the Simulator showed** (iPhone 17, iOS 26.2): the home screen's "Golf Coach" icon was the
   Peelosopher's bust, filling the rounded square edge to edge with the white background visible, and
   sharp at the Simulator's 3x. The `--clean` build showed Flutter's default icon in the same place, under
   the same name. The screenshots are `target/m48/p2-home-peely.png` and `target/m48/p2-home-clean.png`,
   both git-ignored by `target/`. **SendUserFile was not among this runner's tools**, so the screenshots were
   not sent. The phase report names the paths instead. The Simulator was shut down at the end.
5. **Rule 3 holds**: `git status --porcelain` names only the two xcconfigs, `project.pbxproj` and this plan.
   `git check-ignore -v` names `.gitignore:82–85` for the originals, both sets and `Peely.xcconfig`,
   `app/assets/peely/.gitignore:3` for `welcome.png`, and `.gitignore:70` (`target/`) for the screenshots.

### P3 (2026-11-14)

1. **The launch screen is D3.** The storyboard's view is `#10140F` (sRGB 16, 20, 15 over 255). That is
   `golfTheme(Brightness.dark).colorScheme.surface` as Flutter 3.47.9 computes it, printed from Dart and
   not picked by eye, and it is also the dark theme's `scaffoldBackgroundColor`. The image view names
   `PeelyLaunch`, `scaleAspectFit`, centred, its width 0.7 of the view's and square by a 1:1 aspect
   constraint. `<resources>` names `PeelyLaunch` at 341.33 points square (1024 px at the set's 3x, P1
   finding 7). `Info.plist` allows portrait alone on iPhone and iPad, so a width fraction never runs past
   the height. An XML comment in the storyboard says where the colour comes from and what pins it.
2. **`app/test/launch_screen_test.dart` holds three tests.** The first checks the storyboard's one
   background colour against the surface to the nearest 1/255 (each component rounded to a byte), and
   checks that it is sRGB with alpha 1. The second checks that the dark theme's scaffold colour equals
   its surface, so that the first keeps meaning "no flash". The third checks that the storyboard names
   `PeelyLaunch`, aspect-fit, and no longer names `LaunchImage`. `flutter test` passes all 230 (227 and
   these 3), `flutter analyze` is clean, and the file is `dart format`ted.
3. **`LaunchImage.imageset` is deleted** with `git rm`: its `Contents.json` and a 1×1 clear PNG at three
   scales. Nothing else in `app/` named it. This is rule 3's one allowed tracked-image change.
4. **D6's risk: no error, and no warning either.** `ibtool` compiles the image view's image by name and
   does not resolve it against the catalog. The compiled view nib is 2,487 bytes and holds a
   `UIImageNibPlaceholder` naming `PeelyLaunch`, with no pixels. `flutter run -v` printed nothing under
   `CompileStoryboard` or `LinkStoryboards` with Peely fetched, nor after `--clean` with the storyboard
   touched so that `CompileStoryboard` ran again. Both builds exited 0. `assetutil --info` on the built
   `Assets.car` names `PeelyIcon` and `PeelyLaunch` when fetched, and `AppIcon` alone after `--clean`. The
   fallback (a second storyboard chosen by build setting) is not needed. The logs are
   `target/m48/p3-build-peely-final.log` and `target/m48/p3-build-clean-final.log`, git-ignored.
5. **On the Simulator** (iPhone 17, iOS 26.2, built by P2 finding 2's arm64 `flutter run`), a burst of
   `simctl io screenshot` straight after `simctl launch` caught the launch screen in its second or third
   frame. It showed the Peelosopher full length, centred, on the dark surface, then the loading scaffold,
   then setup. A pixel at (60, 1400) reads `10140f` on the launch frame and on every Flutter frame after
   it, so there is no flash. The pre-P3 storyboard, built once for comparison, launched white and passed
   through a `656865` crossfade frame. After `--clean`, with the cache cleared (finding 6), the launch
   frame is the dark surface with no picture. The screenshots are `target/m48/p3-launch-peely.png`,
   `p3-launch-clean.png` and `p3-launch-clean-stale.png` (finding 6). **SendUserFile was not among this
   runner's tools**, so they were not sent. The Simulator was shut down at the end.
6. **The launch-screen cache, measured.** The snapshot is a `.ktx` under the app data container's
   `Library/SplashBoard/Snapshots/`, and the first launch after an install is what writes it.
   - Before the first screenshot, P2's app was removed with `simctl uninstall`, and Peely showed.
   - Installing **over** the app, with no uninstall, from the pre-P3 storyboard to P3's refreshed it on
     the first launch. This is P5's case.
   - Installing over from `--clean` to fetched (the picture added, the storyboard unchanged) refreshed it.
   - **The stale case**: fetched to `--clean`, with `simctl uninstall` before the install. The launch
     screen still showed Peely, though the installed `Assets.car` held no `PeelyLaunch`, and a Simulator
     shutdown and boot did not clear it. Deleting `Library/SplashBoard` in the container (from the host,
     with the app terminated) did, and the next launch drew the surface alone.

   So **a launch-screen screenshot proves nothing about a build until the snapshot is known to be
   fresh**. Read the built `Assets.car` (`xcrun --sdk iphonesimulator assetutil --info
   …/Runner.app/Assets.car`), or delete `Library/SplashBoard` before launching.
7. **For P5**: the phone's app has the pre-P3 storyboard, so `device_restore.sh` installing over it is
   the case that refreshed on the Simulator with no uninstall. The script launches the app once
   installed, and that launch writes the new snapshot. Expect the dark surface and the Peelosopher. If the
   phone still shows the old white screen, the one measured cure is that `Library/SplashBoard` folder,
   which on a phone only the app's own code can delete, and that code is outside M48's scope. Restarting
   the phone is the usual advice, and it is untested here: a Simulator reboot did not clear the stale
   case. Deleting the app would clear it, and D8 rules that out. If the launch screen is stale, stop and
   ask rather than delete anything.
8. **For P4**: `flutter test` counts 230 now. A launch screen left stale by rule 4's `--clean` (finding 6)
   says nothing about the welcome, because the setup screen is drawn by Flutter and not cached.
9. **Rule 3 holds**: `git status --porcelain` names only the four deleted `LaunchImage.imageset` files, the
   storyboard, the new test and this plan. `git check-ignore -v` names `.gitignore:82–85` for the
   originals, both sets and `Peely.xcconfig`, `app/assets/peely/.gitignore:3` for `welcome.png`, and
   `.gitignore:70` (`target/`) for the screenshots and logs. Peely was fetched again at the end and
   `--check` exits 0.

### P4 (2026-11-15)

1. **The welcome is D4.** `PeelyWelcome` in `app/lib/src/screens/setup_screen.dart` is the list's first
   child: a `Center` holding `Image.asset('assets/peely/welcome.png', key: ValueKey('peely-welcome'))` at
   `PeelyWelcome.height`, with `excludeFromSemantics: true` and an `errorBuilder` that draws
   `SizedBox.shrink()`. `pubspec.yaml` names `assets/peely/` under `flutter: assets:`. Settings' Add a
   golfer pushes the same screen, so Peely waves there too, and `settings_test.dart` passes unchanged.
2. **One departure from the Do line, so that "no gap" holds.** A spacer box after the picture would
   outlive a failed load as a gap. So the space below Peely is the image's own `frameBuilder`, a bottom
   `Padding`, and a failed load never reaches it (Flutter's `_ImageState.build` returns the
   `errorBuilder`'s widget first). While the picture decodes, the frame builder already holds its
   height, so a fetched clone's question never jumps down. The space is **16, not the list's 24**,
   because every point of it is a point Peely cannot have (finding 3).
3. **H is 48, not 160, measured from Simulator screenshots** (iPhone 17, iOS 26.2, the device `sim_test.sh`
   runs and the smallest the repo tests on; the iPhone 16e is installed but no Simulator test runs on it). The software
   keyboard came up at once with no setting changed. Its top is at 540 of 874 points. The list starts
   at 118, and the distance from the question's top to Continue's bottom is 324, because the field, the
   hand and Continue each sit at the theme's 56-point `touchTarget`. With the list's 24 of padding, that
   leaves 74 for Peely and the gap. At 160, all of Continue sat under the keyboard. At 72 (gap 24), its
   lower 22 points did. At 48 (gap 16), Continue's bottom edge is at 530, ten points clear, and the
   field is at 262–318. **The manifest**: `welcome.derived.size` is now 144 (3·H), down from 600.
   The tool re-ran and wrote 144×144 RGBA, 28,118 bytes, and `--check` exits 0. A third test reads the
   committed manifest and pins `derived.size == 3 × PeelyWelcome.height`, so the two cannot drift.
4. **`app/test/setup_welcome_test.dart` holds three tests**, and none of them reads the real asset. Each
   widget test brings a `CachingAssetBundle` under `DefaultAssetBundle`. The bundle answers an empty
   `AssetManifest.bin`, and then either a 1×1 PNG for the welcome or Flutter's "Unable to load asset".
   The fetched test decodes the stand-in under `tester.runAsync` before pumping, because a codec never
   finishes on the fake clock. It pins a `RawImage` with an image, at H by H, and the question
   `listPadding + H + gap` below the list's top. The unfetched test pins no `RawImage`, the keyed `Image`
   at `Size.zero` (found with `skipOffstage: false`, since a zero-height list child counts as
   offstage), the question at the list's own padding (read from the `ListView`, not retyped), and no
   exception. `flutter test` passes all 233 (230 and these 3), both fetched and after `--clean`.
   `flutter analyze` is clean, and both files are `dart format`ted.
5. **The built `flutter_assets/assets/peely/` holds `welcome.png`** (the same SHA-256 as the tool's
   output) **and the placeholder `.gitignore`, 209 bytes, which `AssetManifest.bin` also names.** It was
   not skipped. This is harmless, since nothing loads it. Listing `welcome.png` by name instead would make
   a clone with nothing fetched fail to build, so the directory entry stays. **For P5 and D7**: the
   release bundle carries that one comment file beside the picture.
6. **Rule 4, proved.** After `--clean`, `app/assets/peely/` held only `.gitignore`. `flutter analyze`
   was clean and `flutter test` passed 233. The arm64 build (P2 finding 2's `flutter run -d <iPhone 17>
   --debug --no-resident`) exited 0, and its `flutter_assets/assets/peely/` held only `.gitignore`.
   Flutter's asset copy dropped the earlier `welcome.png`, unlike P2's stale icon files in `Runner.app`.
   The Simulator showed setup with no picture and nothing above the question but the list's padding.
   Fetched again, `--check` exits 0, the gate passes, and `app/tool/sim_test.sh
   integration_test/setup_test.dart` passes (1 test, real Rust). That script shut the Simulator down.
7. **For P5**: H is **48 points**. The screenshots with the keyboard up are
   `target/m48/p4-setup-peely.png` (fetched) and `target/m48/p4-setup-clean.png` (`--clean`), both
   git-ignored by `target/`. **SendUserFile was not among this runner's tools**, so they were not sent.
   On the user's iPhone 15 Pro Max, which is taller, Continue will have more room than on the iPhone 17,
   and Peely will still be 48 points tall. If the user wants him larger, that is a decision. Three
   options:
   - a larger H, which on an iPhone-17-sized screen puts Continue, and soon the hand toggle, under the
     keyboard (the keyboard's ✓ key still submits);
   - Peely beside the question rather than above it;
   - H chosen per screen height.

   **Reckoned, not measured**: a refusal shown under the field (`errorMaxLines: 3`) pushes Continue down
   by its height. Ten points of clearance will not cover one line, so after a refusal Continue's lower
   edge may sit under the keyboard. The list scrolls, and ✓ submits.
8. **Rule 3 holds**: `git status --porcelain` names only `setup_screen.dart`, `pubspec.yaml`,
   `app/tool/peely.json`, the new test and this plan. `pubspec.lock` did not move. `git check-ignore -v`
   names `app/assets/peely/.gitignore:3` for `welcome.png`, `.gitignore:82–85` for the originals, both
   sets and `Peely.xcconfig`, and `.gitignore:70` (`target/`) for the screenshots and logs.

### P5 (2026-11-15), the session's half: installed, waiting on the user's eyes

The phase is still 🔄. The session did its part, and steps 1–4 are the user's. The runner had no way to
reach the user, so **the session that resumes P5 starts at the user's answers** and does not reinstall
unless a change is asked for.
1. **The checks before installing.** `peely_fetch.sh --check` exited 0 (icon, launch and welcome hold).
   `xcrun devicectl list devices` named one phone, connected: **iPhone 15 Pro Max (iPhone16,2), iOS 26.6.2
   (23G90)**, `030C139C-71FF-59F5-8BD6-1946865359F6`. `Signing.xcconfig` is present and ignored by
   `.gitignore:75`.
2. **A pull before the install, which the plan did not ask for.** It is read-only on the phone. The app's
   `Documents/` was copied to `target/m48/device-before-20261115-001312/`: 83 files, 87 MB, all under
   `processed/`. That is a backup `device_restore.sh` can take as its argument if the data is ever lost.
3. **`device_restore.sh` with no argument**: the release build ran from 00:13:31 to 00:13:57, 24.7 MB, and
   was installed at **2026-11-15 00:13:57 -0600**. The script then **exited 3** and blamed trust. The phone
   was in fact **locked**: run by hand, `devicectl device process launch` answered
   `FBSOpenApplicationErrorDomain error 7`, "Unable to launch dev.golfcoach.lab because the device was
   not, or could not be, unlocked". So nothing has said whether trust was kept. Trust should hold, since
   the install was over the team's existing app, and that only goes wrong after an uninstall. Opening the
   app from the home screen will settle it. The script's message reports any refused launch as a trust
   problem. That is M38's script, outside M48's Touch, and it is noted here rather than changed. The log is
   `target/m48/p5-device-restore.log`.
4. **The container survived the install.** A second pull after it, `target/m48/device-after-20261115/`, is
   `diff -r` identical to the first (83 files). The app has not run since the install, so this proves that
   the install kept the data. It does not prove that History, Profile and Drills read it. That is the user's
   step 4.
5. **The installed bundle is the fetched one.** `Info.plist` names `PeelyIcon60x60` (and `PeelyIcon76x76` for
   iPad). `assetutil --info` on `Assets.car` names `PeelyIcon` and `PeelyLaunch`. The bundle's
   `flutter_assets/assets/peely/welcome.png` has the tool's SHA-256 (`0ae5605d…5470`), beside the 209-byte
   placeholder (P4 finding 5).
6. **The launch-screen snapshot has not been written yet.** P3 finding 7 expected the script's launch to
   write it, and the lock stopped that launch, so the user's first open from the home screen writes it. The
   install was over the pre-P3 storyboard, the case that refreshed on the Simulator. If the old white
   screen shows anyway, P3 finding 7 applies: restart the phone once, then stop and ask. Do not delete the
   app.
7. **Rule 3 holds**: `git status --porcelain` names only this plan. The pulls and the log are ignored by
   `.gitignore:70` (`target/`).

### P5 (2026-11-15), the user's half: the answer (resumed)

The phase was **resumed** from its 🔄 marker (00:12). The session's half above was done and left nothing
half-written: after the marker only this plan had changed in git's eyes, so nothing was reinstalled.
1. **The user's words.** The orchestrator put steps 1–4 to the user on 2026-11-15, and they answered **"Yes to
   all four"**, on the **iPhone 15 Pro Max (iPhone16,2), iOS 26.6.2 (23G90)**, with the release build
   installed at 2026-11-15 00:13:57 -0600. The icon is the Peelosopher, the launch screen is the Peelosopher
   on dark, and Peely waves above "Who is swinging?" with the field and Continue above the keyboard. The
   shots and strikes are all still in History, Profile and Drills. The answer did not say whether the
   phone needed the restart from step 2.
2. **No change was asked for.** H stays 48 (P4 finding 7) and the launch fraction stays 0.7 (P3). P4's
   three options for a larger Peely go unused.
3. **Trust held.** Item 3's open question is settled: the app opened from the home screen, which it
   could not have done without trust. So the script's exit 3 really was the lock. D8 holds, and so does
   Exit 5: the install was over the app, and the container came through `diff -r` identical.
4. **For P6**: `app/tool/device_restore.sh` reports any refused launch as a trust problem, and here the
   cause was a locked phone (`FBSOpenApplicationErrorDomain error 7`). That is M38's script, outside
   M48's Touch. It is worth one line in the WORKLOG's follow-ups, not a fix in M48. The two container
   pulls, `target/m48/device-before-20261115-001312/` and `device-after-20261115/`, are git-ignored and
   can go once M48 closes.

### P6 (2026-11-15)

1. **M48 is recorded as done.** `WORKLOG.md` has a new top entry, and its *Left open* list gathers every
   follow-up the phases named: the missing `x86_64-apple-ios` target (P2 finding 2), `device_restore.sh`
   calling a locked phone a trust problem (P5 finding 3), Continue after a refused name (P4 finding 7),
   the distribution rule (D7), and the git-ignored `target/m48/` pulls. `ROADMAP.md`'s M48 row and
   section read ✅ 7/7 with the user's answer and the two changes from the plan (H 48, arm64-only
   builds), and *Last Updated* is 2026-11-15. §M40's distribution note was P0's and needed no change.
2. **Noticed, not touched**: the ROADMAP's M47 row still reads 🔄 0/12, because M47 is still open (P9 on
   the phone, P11 not yet run) and its close owns that row. The WORKLOG entry says so.
3. **The memory is untouched.** Nothing non-obvious turned up that the repo does not already record:
   the pinning pattern is in this plan and the manifest, and the user's answer is in P5's findings.
