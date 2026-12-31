# Plan: The club list under the bag

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-14, on the Mac, from the user's ask: the club list under the drawn bag is laggy on the iPhone, the drag on the bag and on an opened club feels wrong, and Profile lists each club twice.
**Milestone**: none. The board card is `Gear - Club view lag`. This file is the phase list.

**Level: L2.** Profile's club list, the shared drag, and a still of a head. No new sentence and no new grade. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move. `MESH_VERSION` does not move. A phase that cannot pass without moving one stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs.
- 🍎 **the Mac**: Flutter and the Simulator. Every 🍎 phase starts with `. app/tool/env.sh`. The simulator name is the `device=` line in `app/tool/sim_test.sh`. As of planning that is iPhone 17. A 🍎 phase whose verify is a simulator script stops when that simulator is not installed.

Widget phases do not run the simulator walks. `gear_flow.sh` and `p46_walk.sh` stay as they are until P6.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-12-14)* |
| **P1** | 🍎 The turntable drag | ✅ Done *(2026-12-14)* |
| **P2** | 🍎 One card per carried club | ✅ Done *(2026-12-14)* |
| **P3** | 🍎 No live view in Profile's scroll | ✅ Done *(2026-12-14)* |
| **P4** | 🍎 A cached still of the head | ✅ Done *(2026-12-14)* |
| **P5** | 🍎 The card shows the still | ✅ Done *(2026-12-14)* |
| **P6** | 🍎 The gear walks still open a club | ✅ Done *(2026-12-14)* |
| **P7** | 🧍 The docs match this | ✅ Done *(2026-12-15)* |

---

## The ask, in one paragraph

On the iPhone, flicking the club list under the pinned bag is slow. Flicking the grades under an opened club is not. A one-finger drag on the bag and on an opened club tumbles the picture, and that feels wrong. Profile shows each carried club twice: a row you tap to open, then a second list headed "Tick the clubs you carry". Those become one card per club you carry, with a still of that club's head. The tick list and the loft stay on Setup. The hand control, the bag, the ball and past clubs stay on Profile.

## Non-goals

- **The meshes.** Triangle budgets, groove density, the grip, and `MESH_VERSION` stay. A still is a picture of the mesh that already exists.
- **Where clubs live.** Profile hosts the bag. Settings does not gain the hand control, the bag, the ball or past clubs. Settings' bag row still selects Profile.
- **The opened club's grade list.** It is not the sticky scroll. Its body, its drawer and its face toggle stay.
- **Setup's editor.** Ticks, loft, in-bag rows, and the shelf's live view stay on `BagScreen`. A tap on that shelf view still opens the club.
- **A live view on every card.** A card holds a still. A second `GearView` inside Profile's scroll is what this plan takes out.
- **Perform, Improve, Record.** Unchanged.

## Decisions

- **D1 — The lag.** It is Profile's club list moving under the pinned bag, on the iPhone. The grades under an opened club are not it.
- **D2 — The meshes stay.** No budget change and no version key moves, `MESH_VERSION` included.
- **D3 — The drag is a turntable**, on every `GearView`: the bag, an opened club, the ball and the scan. A sideways drag spins about the vertical and the picture turns with the finger, at today's rate (`degreesPerWidth` 180). An up or down drag tilts at a third of that rate and stops at 30° from level, in Dart and in Swift. Pinch, two-finger pan and double-tap stay.
- **D4 — One card per club you carry.** A graded club you do not carry has no card. A carried club with no grade is still a card, the name and the picture when the scene drew one.
- **D5 — Ticks and loft stay on Setup only.** They are not on Profile and not on Settings.
- **D6 — Hand, bag, ball and past clubs stay on Profile.** Settings' bag row still only selects that tab.
- **D7 — A card shows** a still of the head when the scene drew one, the club id, the scene title when the scene has that club, the shot sentence, and the blend mean. Dates and the draw note stay on the opened club.
- **D8 — Where the cards sit.** Under the hand control, above the bag, the ball and past clubs. Profile's in-bag rows go. Setup keeps its in-bag rows.
- **D9 — Profile's scroll holds no live view.** The pinned bag is Profile's only `GearView`. Setup keeps the shelf's live view, and a tap on it. Past-club rows stay on both. On Profile those rows show the same still.
- **D10 — The still** is rendered from that head's `.gmesh`, cached by that file's path, and shown when the file is ready. The list does not wait on the render. A left-handed player already has the mirrored mesh in that file, so the still is not mirrored again. A club with no head node has no picture.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding. Address anything a later phase must know to that phase by number.
- **Dart decides no value** (the app's rule 8). A missing shot sentence, blend, title or picture is omitted. It is not replaced with a sentence written here.
- **Setup's keys stay**, so `bag_screen_test.dart` still finds them: `('in-bag', club)`, `club-$club`, the tick prompt, the shelf's `GearView`.
- **The card keys stay**: `profile-card-<club>` and `profile-card-<club>-blend`.
- **Python stays frozen.** No edit under `src/golf_coach/`. No edit under `crates/` unless a phase cannot make the still from the `.gmesh` Swift already reads, and then it stops and asks.
- **The phone is never uninstalled.** Never `flutter install`, `flutter test` or `flutter drive` against it. A release install, when a phase needs one, is `app/tool/device_restore.sh` with no backup argument.
- **Widget phases do not run the walks.** P6 is the first phase that runs `gear_flow.sh` and `p46_walk.sh`.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays. P7 is that commit's doc phase.

## Verify

Widget gates run from `app/`:

```bash
cd app && flutter test test/<file>.dart
```

The still's simulator gate:

```bash
app/tool/sim_test.sh integration_test/head_still_test.dart
```

The walks, only in P6:

```bash
app/tool/gear_flow.sh && app/tool/p46_walk.sh
```

Docs:

```bash
.venv/bin/python -m pytest tests/test_docs_truth.py -q
```

---

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above, and the existing card on the board.

**Read**: *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`.

**Files**: `docs/plans/gear-club-list.md`. The board and the card live in the vault, not the repo. The card is `Gear - Club view lag`.

**Done when**: the file is this plan, the checklist is the table above, and the board has `[[Gear - Club view lag]]` under In progress. The card note is left as it was.

**Verify**: `grep -q '^## Status checklist' docs/plans/gear-club-list.md && grep -q '^## Phases' docs/plans/gear-club-list.md && grep -q '^## Phase findings' docs/plans/gear-club-list.md`

### P1 — 🍎 The turntable drag

**Goal**: a one-finger drag spins instead of tumbling, on the bag and on an opened club, and on the ball and the scan because they share the drag.

**Read**: D3. `GearCamera.turnedBy`, `degreesPerWidth` and `maxPitchDeg` in `app/lib/src/widgets/gear_view.dart`. The pitch clamp in `GearView.Camera` (`app/ios/Runner/GearView.swift`). The drag test and the test that sends a pitch of 120 in `app/test/gear_view_test.dart`.

**Files**: `app/lib/src/widgets/gear_view.dart`, `app/ios/Runner/GearView.swift`, `app/test/gear_view_test.dart`.

**Done when**: yaw is unchanged, a finger moving right still turns the face to the right, and half a turn is still one width of the view. Pitch moves at a third of that rate and both Dart and Swift stop it at ±30°. A drag past that stop builds up nothing the finger must undo. Pinch, two-finger pan and double-tap are unchanged. The tests that pinned 89° pin 30°, and a 100-pixel vertical drag on the test's 800-wide view is 7.5°.

**Verify**: `cd app && flutter test test/gear_view_test.dart`

### P2 — 🍎 One card per carried club

**Goal**: Profile shows one card per club you carry, and Setup still edits the bag.

**Read**: D4, D5, D6, D7, D8, the key rules. `BagColumn.build` in `app/lib/src/screens/bag_column.dart` (the in-bag rows, the tick prompt, `_ClubRow`). `_ClubCard` and `_rows` in `app/lib/src/screens/profile_screen.dart`. `app/test/profile_bag_test.dart`, `app/test/profile_test.dart`, `app/test/bag_screen_test.dart`.

**Files**: `app/lib/src/screens/bag_column.dart`, `app/lib/src/screens/profile_screen.dart`, `app/test/profile_bag_test.dart`, `app/test/profile_test.dart`. `bag_screen_test.dart` is the regression, and it should not need an edit. If it does, stop and say which key moved.

**Done when**: Profile has no "Tick the clubs you carry", no `club-$club` tick, and no `('in-bag', club)` row. It has one `profile-card-<club>` per carried club, under the hand control and above the bag, the ball and past clubs, and nothing after the shelf that repeats those cards. The card shows the club id, the scene title when the scene has that club, the shot sentence, and the blend mean. It does not show dates or the draw note. A graded club that is not carried has no card. A carried club with no grade still has a card, the name only. A tap still opens the grade route. Setup still has its in-bag rows, its ticks, its loft, and its shelf view. The shelf view is still inside Profile's scroll: P3 takes it out.

**Verify**: `cd app && flutter test test/profile_bag_test.dart test/profile_test.dart test/bag_screen_test.dart`

### P3 — 🍎 No live view in Profile's scroll

**Goal**: Profile's scrolling list contains no `GearView`. Setup's shelf view stays.

**Read**: P2's finding. D9. The shelf `GearView` in `BagColumn` (`app/lib/src/screens/bag_column.dart`). The test in `profile_bag_test.dart` whose reason is that the shelf scrolls with the list, and the tests that open a past club from a tap on that view. `bag_screen_test.dart`'s shelf view, which must keep answering a tap.

**Files**: `app/lib/src/screens/bag_column.dart`, `app/test/profile_bag_test.dart`.

**Done when**: on Profile, the pinned bag is the only `GearView`, and it is not inside the scroll. Past-club rows stay, and a tap on a row still opens that club. A tap on a shelf mesh is Setup's, and `bag_screen_test.dart` still finds the shelf view and still opens from it. Profile's past-club rows do not yet show a still: P5 adds it.

**Verify**: `cd app && flutter test test/profile_bag_test.dart test/bag_screen_test.dart`

### P4 — 🍎 A cached still of the head

**Goal**: one head `.gmesh` becomes a cached PNG, and Dart can ask for that path.

**Read**: D2, D10. How `GearView` reads a `.gmesh` (`app/ios/Runner/GearView.swift`, `Gmesh.read`). The scene node already carries that path (`GearViewNode`). `app/integration_test/gear_view_test.dart` for how a simulator test draws one mesh. `app/tool/sim_test.sh`.

**Files**: a Swift render beside `GearView.swift`, the Dart call the cards will use, a fake the widget tests can set, and `app/integration_test/head_still_test.dart`. No edit under `crates/`.

**Done when**: asking for a head's `.gmesh` returns a PNG path. The second ask returns the same file and does not render again. The cache key is that file's path, so a new mesh is a new still, and `MESH_VERSION` does not move. The simulator test renders one real head and the PNG is not a flat field. A missing file, or a node with no mesh, answers no path. The widget suite does not need the simulator: it uses the fake.

**Verify**: `app/tool/sim_test.sh integration_test/head_still_test.dart`

### P5 — 🍎 The card shows the still

**Goal**: the carried-club card and Profile's past-club rows show the head still.

**Read**: P2's finding, P4's finding. D7, D9, D10. `_ClubCard` in `app/lib/src/screens/profile_screen.dart`. The past-club row in `BagColumn`.

**Files**: `app/lib/src/screens/profile_screen.dart`, `app/lib/src/screens/bag_column.dart`, `app/test/profile_test.dart`, `app/test/profile_bag_test.dart`.

**Done when**: a carried club the scene draws shows the still P4's fake returns, on the card and on its past-club row when it is shelved. A club with no head node shows no picture and still shows its words. The picture arrives after the card is on screen, and the list was built without waiting for it. Setup's rows do not gain a still. No card builds a `GearView`.

**Verify**: `cd app && flutter test test/profile_test.dart test/profile_bag_test.dart`

### P6 — 🍎 The gear walks still open a club

**Goal**: the two gear walks still open a club after Profile no longer has in-bag rows.

**Read**: P2's finding. `app/integration_test/gear_flow_test.dart` and `app/integration_test/p46_walk_test.dart`, each place that taps `('in-bag', club)`. Setup's taps stay on `('in-bag', club)`. A tap that was on Profile's in-bag row becomes `profile-card-<club>`.

**Files**: those two tests, and only if a walk cannot find a club.

**Done when**: both walks exit 0. A club opened from Setup still goes through `('in-bag', club)`. A club opened from Profile goes through its card.

**Verify**: `app/tool/gear_flow.sh && app/tool/p46_walk.sh`

### P7 — 🧍 The docs match this

**Precondition**: on the iPhone, a release build that includes P3. If the phone does not have one, install with `app/tool/device_restore.sh` and no backup. Then flick the club cards under the bag. If that list still sticks, stop. Do not edit the docs to say the scroll is smooth, and do not put a live view back in the list.

**Goal**: `docs/ARCHITECTURE.md` describes this Profile: one card per carried club, ticks only on Setup, one live view on Profile, the turntable drag, the head still.

**Read**: the paragraph in `docs/ARCHITECTURE.md` that starts "Screens, widgets, native" and names Profile, `BagColumn`, the ticks and the cards. `docs/README.md`'s markdown count, and only if `git ls-files` lists this plan. P2, P3 and P5 findings.

**Files**: `docs/ARCHITECTURE.md`. `docs/README.md` only for the count, in the commit that first tracks this file.

**Done when**: `tests/test_docs_truth.py` passes. The architecture paragraph names the card, the still, the turntable, and that Setup keeps the ticks and the shelf view. It does not say Profile's scroll contains the shelf view or the tick list.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

---

## Phase findings

### P0 (2026-12-14)

The plan file is this one. The board card `Gear - Club view lag` moved from To-do to In progress. The card note was already there, so it was not rewritten. This file is not tracked yet, so `docs/README.md`'s markdown count stays until the commit that tracks it. That commit is P7's.

**For P2**: `profile_bag_test.dart` currently expects the shelf `GearView` inside the scroll, and expects ticks above the cards. P2 moves the cards and drops the ticks. Leave the shelf expectation for P3.

**For P3**: `bag_screen_test.dart` builds two `GearView`s and opens a past club from a tap on the second. That is Setup. Profile's flag defaults so Setup stays on that path.

### P1 (2026-12-14)

A one-finger drag is a turntable on every `GearView`. Yaw is unchanged: `degreesPerWidth` is 180, a finger moving right turns the face to the right, and half a turn is one width of the view. Pitch tilts at a third of that rate and stops at ±30°, in `GearCamera.turnedBy` (`maxPitchDeg`) and in `GearView.Camera`. The clamp is applied on each step, so a drag past the stop builds up nothing the finger must undo. Pinch, two-finger pan and double-tap were left as they were. `flutter test test/gear_view_test.dart` passed. The tests that pinned 89° pin 30°, and a 100-pixel vertical drag on the test's 800-wide view is 7.5°.

`app/integration_test/gear_view_test.dart` pinned 89° in the same two places, so those now pin 30° as well. This phase did not run that file. The driver look still asks for pitch 35° and −70°, which Swift draws at the stop.

**For P4**: the clamp assertions in that simulator file expect 30°. How it shows one mesh is unchanged.

**For P7**: the drag to describe is this turntable. Yaw stays at `degreesPerWidth` 180. Pitch tilts at a third of that rate and stops 30° from level, in Dart and in Swift.

### P2 (2026-12-14)

Profile shows one card per club in the bag, under the hand control and above the bag, the ball and past clubs. A graded club the bag does not hold has no card. A carried club with no grade is still a card: the id, and the scene title when `scene.clubs` has that club. The shot sentence and the blend mean show when Rust graded it. Dates and the draw note are not on the card. The title comes from the in-bag scene only (`_carriedTitle`); a past spell of the same id is not that title. Ticks, loft and `('in-bag', club)` stay on Setup (`BagColumn.editing`, default true). Profile passes `editing: false` and builds the cards in `BagColumn.carried`. The shelf `GearView` is still inside Profile's scroll. `bag_screen_test.dart` needed no edit. `flutter test test/profile_bag_test.dart test/profile_test.dart test/bag_screen_test.dart` passed.

**For P3**: the shelf `GearView` is still the one `GearView` inside `columnScroll()`. The order test in `profile_bag_test.dart` still expects that, with the reason "the shelf scrolls with the list". Past-club rows stay, keyed `('shelf', club, recordedAt)`, and a tap on one still opens the grade route. The pinned bag is outside the scroll. The cards are above the shelf.

**For P5**: `_ClubCard` is the card. It shows the id, the title, the shot sentence and the blend mean, and no picture. `BagColumn.carried` is where Profile builds them, from `_rows`, which is the bag only. Past-club rows are still `_SceneClubRow` and do not show a still. Setup's rows were not given one.

**For P6**: Profile no longer builds `('in-bag', club)`. Open a Profile club with `profile-card-<club>`. In `p46_walk_test.dart` the driver tap after `goTo` Profile (`byKey(('in-bag', 'driver'))`, then `_tapInList`) is the one that moves. The earlier `('in-bag', '7i')` taps in that file open `ClubScreen` from `BagScreen` and stay. `gear_flow_test.dart`'s `('in-bag', club)` taps are on `BagScreen` and stay.

**For P7**: one card per carried club, under the hand control and above the bag, the ball and past clubs. Ticks and the in-bag rows are Setup only. The shelf view is still in Profile's scroll until P3.

### P3 (2026-12-14)

Profile's scroll holds no `GearView`. The pinned bag is the only one, and it stays outside the scroll. Past-club rows stay, keyed `('shelf', club, recordedAt)`, and a tap on one still opens the grade route. They show no still. The shelf `GearView` is built only while `BagColumn.editing`, which Setup leaves true, so a tap on that mesh stays Setup's. `bag_screen_test.dart` still finds the shelf view and still opens a past club from it, and it needed no edit. `flutter test test/profile_bag_test.dart test/bag_screen_test.dart` passed.

**For P5**: `_ClubCard` and Profile's past-club rows still show no picture. The past-club row is `_SceneClubRow`. Put the still on the card and on that row when Profile is the host, and not on Setup's rows. `editing` false is what keeps the shelf view out of Profile's scroll, so the still is not a `GearView`.

**For P7**: the pinned bag is Profile's only live view. Setup keeps the shelf view and a tap on it. Profile's scroll contains neither the shelf view nor the tick list. The still on a card and on Profile's past-club rows is P5, and it is not in yet.

### P4 (2026-12-14)

Asking for a head's `.gmesh` returns a PNG beside that file (`<path>.png`). The second ask returns the same file and does not draw again: `rendered` is false and the file's modification time is unchanged. The cache key is the path, so a copy of the mesh is a new still, and `MESH_VERSION` was not moved. A missing file, a file that is not a mesh, or a null or empty path (a node with no mesh) answers no path. The Simulator rendered one 7-iron head; the PNG's lightness ran a range of 220, so it is not one colour. `app/tool/sim_test.sh integration_test/head_still_test.dart` passed. `flutter test test/head_still_test.dart` passed on the fake, with no Simulator.

The still is the head in `GearLook`'s default materials, at the iron test's three-quarter (yaw −35°, pitch 15°), framed as `GearView` frames at zoom 1. It is not mirrored again. The view is drawn behind Flutter's own for eight frames and then removed.

**For P5**: call `HeadStills.of` (`app/lib/src/widgets/head_still.dart`) with the head node's `gmesh`. A club with no head node is `of(null)`, which is no picture and does not ask the fake. `HeadStill.path` is the PNG. The call is a future: build the list without waiting, and show the picture when it arrives. Set `HeadStills.fake` in the widget tests and clear it after; null and `''` never call it. A fake that returns null is no picture. Setup does not call `of`. No card builds a `GearView`.

**For P7**: the still is a PNG of the head's `.gmesh`, cached by that file's path. Profile's scroll still holds no live view. The card and the past-club row do not show it until P5.

### P5 (2026-12-14)

The carried-club card and Profile's past-club rows show the head still. `HeadStillView` (`app/lib/src/widgets/head_still.dart`) calls `HeadStills.of` after the row is built, so the list does not wait, and the png is shown when that future completes. The card's mesh is `carriedHeadGmesh`, the in-bag spell only. Profile's past-club row is `_SceneClubRow` with `showStill`, and the mesh is that shelf club's own `headGmesh`, so a past spell does not reuse the club now in the bag. A club with no head node is `of(null)`: no picture, the fake is not asked, and the words stay. A fake that returns null is no picture. Setup leaves `showStill` false and does not call `of`. No card builds a `GearView`. The picture is a 96-square `Image.file`. `flutter test test/profile_test.dart test/profile_bag_test.dart` passed.

**For P6**: the keys did not move. A club opened from Profile is still `profile-card-<club>`. A club opened from Setup is still `('in-bag', club)`. The still sits inside the card and inside Profile's shelf row, and a tap on either still opens the grade route.

**For P7**: one card per carried club shows the head still when the scene drew that head, and Profile's past-club rows show that club's own head still. P4's note that they do not show it yet is done. A club with no head has no picture. Setup keeps the ticks, the in-bag rows and the shelf's live view, and its rows do not show the still. Profile's scroll holds no live view. The drag is still P1's turntable.

### P6 (2026-12-14)

Both walks exit 0. The driver opened from Profile goes through `profile-card-driver`, the tap after `goTo` Profile in `p46_walk_test.dart`. The card's title still shows R9 460 and 10.5, and the opened club still shows 10.5° and 45.75 in. Setup's taps stay on `('in-bag', club)`: both 7-iron taps in that file, and every `('in-bag', club)` in `gear_flow_test.dart`. That walk opens the 7 iron from a tap on the pinned bag's mesh, so the file needed no edit. `app/tool/gear_flow.sh && app/tool/p46_walk.sh` passed.

**For P7**: Profile opens a carried club from its card. Setup opens one from `('in-bag', club)`. The pinned bag is still the live view the gear flow taps, and Profile's scroll still holds no live view.

### P7 (2026-12-15)

Resumed from the 2026-12-14 start, which had stopped on the phone. The release build installed at 20:05 was flicked on the club cards under the bag, and the list moves freely. `docs/ARCHITECTURE.md`'s "Screens, widgets, native" paragraph now names one card per club the bag carries, the head still, the turntable, and that Setup keeps the ticks and the shelf view. The pinned bag, outside the scroll, is Profile's only live view. The paragraph does not call the scroll smooth. This plan is still untracked, so `docs/README.md`'s markdown count stays until the commit that first tracks it. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` passed.
