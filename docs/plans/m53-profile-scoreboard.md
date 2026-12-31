# Plan: Profile as a scoreboard

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-16, on the Mac, from the user's ask: Profile should be redesigned, and the session settled the screen by choosing among plain descriptions of it.
**Milestone**: M53. The board card is `M53 - Profile scoreboard`. The two gear cards on this plan are `Gear - Stats kept on re-add` and `Gear - Takomo bag`.

**Level: L2.** Profile's home, the player grades page's first sentence, and the shared bag column's Profile path. No new sentence and no new grade. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move. `MESH_VERSION` does not move. A phase that cannot pass without moving one stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs.
- 🍎 **the Mac**: Flutter and the Simulator. Every 🍎 phase starts with `. app/tool/env.sh`. The simulator name is the `device=` line in `app/tool/sim_test.sh`. As of planning that is iPhone 17. A 🍎 phase whose verify is a simulator script stops when that simulator is not installed.

Widget phases do not run the simulator walks. `gear_flow.sh`, `p46_walk.sh`, `whole_flow.sh` and `sim_test.sh` stay as they are until the phase whose verify names that script.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-12-16)* |
| **P1** | 🍎 The grade sentence moves to the player page | ✅ Done *(2026-12-16)* |
| **P2** | 🍎 One line per club | ✅ Done *(2026-12-16)* |
| **P3** | 🍎 The home is one scroll, and the name is once | ✅ Done *(2026-12-16)* |
| **P4** | 🍎 The bag appears at the end | ✅ Done *(2026-12-16)* |
| **P5** | 🍎 The profile walk matches the home | ✅ Done *(2026-12-16)* |
| **P6** | 🍎 The gear walk scrolls to the bag | ✅ Done *(2026-12-16)* |
| **P7** | 🍎 The down-the-line walk scrolls to the bag | ✅ Done *(2026-12-16)* |
| **P8** | 🍎 The whole walk reads the title | ✅ Done *(2026-12-16)* |
| **P9** | 🪟 The docs match this | ✅ Done *(2026-12-16)* |
| **P10** | 🍎 A club put back is its own entry | ✅ Done *(2026-12-16)* |
| **P11** | 🍎 The app keeps that entry's stats | ✅ Done *(2026-12-16)* |
| **P12** | 🍎 The 6-iron already put back | ✅ Done *(2026-12-16)* |
| **P13** | 🔎 The Takomo Stand Bag 02 | ✅ Done *(2026-12-16)* |
| **P14** | 🪟 The put-back rule in the docs | ✅ Done *(2026-12-16)* |

---

## The ask, in one paragraph

Profile opens as a scoreboard. The title is the golfer's name and the search button, and it stays put. Under it, one scroll: the shot line and the big number, then one line per club you carry (a small picture, the club, and that club's number), then the hand control, the ball, past clubs, and the bag's text row. The number scrolls away with that list. The 3D bag is not on screen when Profile opens. Reaching the end of the scroll adds it, and the page gets longer. There is no blank gap waiting for it. Once it has appeared, scrolling back up takes it off screen and it stops running, and the space it took stays so the list does not jump. Scrolling down again shows the bag already built for this visit: the scene is not read again. The sentence that explains a grade leaves the home and shows on the grades page the number opens. Setup is unchanged.

Taking a club out and putting the same club back keeps that club's entry, so its shot numbers and both drills are still there. The 6-iron that already came back is repaired the same way. A loft edit while a club is in the bag, and a different club swapped into a full slot, stay as they are. The Takomo Stand Bag 02 (2026) is looked up into the findings. The phase does not choose it into a bag.

## Non-goals

- **The meshes.** Triangle budgets, groove density, the grip, and `MESH_VERSION` stay. `bag_scene` still builds every mesh in memory on each call. This plan does not add a cache that skips that build across launches. The mesh files already on disk stay the cache they are.
- **Setup.** Ticks, loft, in-bag rows, the pinned bag, and the shelf's live view stay on `BagScreen`. A tap on that shelf view still opens the club. Setup's name row stays.
- **The opened club.** Its grade body, its drawer, its face toggle, and the drawn club pinned over that body stay. The model name, the shot sentence, the dates and the draw note stay there.
- **Perform, Improve, Record.** Unchanged.
- **A live view inside the club list.** `BagColumn`'s list uses `cacheExtent: 8000`, which builds children long before they are on screen. Profile's `GearView` is not a child that cache builds. The flag that mounts it comes from the scroll position.
- **A loft edit, and a swap.** Changing a loft while the club is in the bag still shelves the old entry and starts another, as `set_bag_slot` does now. A different club swapped into a full slot still asks. This plan joins only an empty slot being filled again.
- **Choosing the Takomo bag on the phone.** P13 adds the finding. It does not write a golfer's bag.

## Decisions

- **D1 — A scoreboard.** You and the number first. Clubs are a short list. The 3D bag is last.
- **D2 — One line per club.** A small picture on the left, the club id, and `BlendView.mean` when Rust sent one. The scene title and the shot sentence are not on the line. They stay on the opened club. A missing picture or a missing mean is omitted. A graded club the bag does not hold has no line. A carried club with no grade is still a line: the id, and the picture when the scene drew a head.
- **D3 — The picture's size.** The row's still is `HeadStillView.rowSide` (40). The past-club still stays `HeadStillView.side` (96). The row's tap target stays at least `touchTarget` (56).
- **D4 — Order.** The title row stays fixed: `ProfileScreen.title` (`Name's profile`) and the search button. The scroll is the scoreboard block, the club lines, the hand control, the ball, past clubs, the bag's text row, and then the 3D bag once D6 has revealed it. The bag's text row stays: it is the bag's title and dates, which the 3D view does not show.
- **D5 — The number scrolls away.** It is the first child of the scroll. It is not pinned.
- **D6 — The 3D bag waits at the end.** `bag_scene` still runs when Profile opens, so the line pictures are there. No `GearView` until the scroll position reaches the end. Reaching it appends the bag section and the page gets longer. There is no reserved gap before that. The section's picture is `BagColumn.viewShare` of the viewport tall, with the fan bar under it, after the bag's text row. Do not animate the scroll to chase the new end.
- **D7 — It stops running off screen, and it stays built.** After the section exists, scrolling it off screen removes the `GearView` and leaves the section's height, so the list does not jump and the end does not flap. Scrolling back mounts a new `GearView` from the scene already held. That remount does not call `bag_scene`. Setup still mounts its view on the first frame and still pins it.
- **D8 — The name once.** The title is the only place the display name is shown on the home. The scoreboard block does not repeat it, and Profile does not show BagColumn's name tile. The key `profile-you` stays on the scoreboard block. When Rust sent no player, that block is absent: there is no name-only header, and nothing pushes. The title still names the golfer.
- **D9 — Search stays** on the title row, key `('gear', 'find')`.
- **D10 — The grade sentence.** `ProfileView.preamble` leaves the home. It is the first child of the player grades page, still keyed `profile-preamble`, above the player heading. A home with no player does not push that page, so the sentence is not shown there.
- **D11 — Setup is not this screen.** `BagColumn.editing` stays the fork. Profile keeps passing false. The new order, the missing name tile, and the deferred view are Profile's path. Setup's order and its pinned view stay.
- **D12 — Putting a club back.** `set_bag_slot` into an empty slot whose shelf holds that club returns the shelved entry to the bag under its own `recorded_at`, with its spec and its gear link. It does not write a blank club and does not mint a new stretch. `BagStore::set_entry` still stamps `now` for every other install. `restore_entry` still copies through `set_entry` and is not this path.
- **D13 — The 6-iron already split.** `bag_slots` repairs a live 6-iron that has a shelved predecessor and no `continues`. A hand-typed live entry is dropped and the shelved entry becomes the live one again, under its own `recorded_at`. A live entry that has a finding link gets `continues` pointing at that shelved entry. A second read writes nothing. No other club is rewritten.
- **D14 — What comes back.** The club view's numbers, the impact drill and the low-point drill, which already read the stint. The Profile home grades every shot of that club id, and this plan does not change that grader.
- **D15 — The Takomo bag.** Stand Bag 02, 2026, one finding, by the dev lookup (`.claude/skills/gear-lookup/SKILL.md`). Not Stand Bag 01, and not the Pikku.
- **D16 — No version key moves** for the put-back. If a storage vector's result changes, the phase stops and asks. It does not bump `CAREER_VERSION` on its own.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding. Address anything a later phase must know to that phase by number.
- **Dart decides no value** (the app's rule 8). A missing picture, mean, shot line or title is omitted. It is not replaced with a sentence written here.
- **The card keys stay**: `profile-card-<club>` and `profile-card-<club>-blend`. `profile-you`, `profile-you-shots` and `profile-you-blend` stay on the scoreboard block. `profile-title` stays on the title.
- **Profile's `GearView` is not built by the list cache.** The mount flag is the scroll position reaching the end, set from a scroll notification, not from a footer having been built. Setting that flag does not call `setState` during build.
- **Python stays frozen.** No edit under `src/golf_coach/`. No edit under `crates/`.
- **The phone is never uninstalled.** Never `flutter install`, `flutter test` or `flutter drive` against it. A release install, when a phase needs one, is `app/tool/device_restore.sh` with no backup argument.
- **Widget phases do not run the walks.** P5 is the first phase that runs a simulator script.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays. P9 does not bump the count while the file is untracked.

## Verify

Widget gates run from `app/`:

```bash
cd app && flutter test test/<file>.dart
```

The profile walk:

```bash
app/tool/sim_test.sh integration_test/profile_test.dart
```

The other walks:

```bash
app/tool/gear_flow.sh
app/tool/p46_walk.sh
app/tool/whole_flow.sh
```

Docs:

```bash
.venv/bin/python -m pytest tests/test_docs_truth.py -q
```

The put-back, from the repo root:

```bash
cargo test -p storage --lib a_club_put_back_is_its_own_entry
cargo test -p app --test gear_stats
```

The bag finding, after the lookup has copied it into `gear/`:

```bash
. app/tool/env.sh && target/debug/golf-lab gear-check gear/ | tail -5 \
  && cargo run -q --bin golf-lab -- gear-bundle 2>&1 | tail -3 \
  && cargo test -q -p app --test gear_bundle 2>&1 | tail -3
```

---

## Phases

### P1 — The grade sentence moves to the player page

**Goal**: The home does not show `ProfileView.preamble`. The player grades page shows it first, keyed `profile-preamble`.

**Read**: D10. `app/lib/src/screens/profile_screen.dart` (`_loaded`, `_openYou`, `showPlayerGrades`, `PlayerGradeScreen`, `_playerBody`). `app/test/profile_test.dart` (the preamble's text and its place above `profile-you`). `app/integration_test/profile_test.dart` (the home expects `profile-preamble`, and the tap on `profile-you` around the player route).

**Files**: `app/lib/src/screens/profile_screen.dart`, `app/test/profile_test.dart`, `app/integration_test/profile_test.dart`.

**Done when**: The home has no `profile-preamble`. Tapping `profile-you` shows that sentence on the player page, above `profile-heading`. A profile with no player still does not push, and the sentence is not on the home. The integration file expects the sentence on the player route, not on the home. This phase does not run the integration file.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P2 — One line per club

**Goal**: A carried club is one row: a 40-point still, the club id, and the blend mean when Rust sent one.

**Read**: D2, D3. P1's finding. `_ClubCard` and `HeadStillView` (`app/lib/src/widgets/head_still.dart`). The card-content expectations in `app/test/profile_bag_test.dart` (the scene title and the shot sentence on the card). The card's shot sentence in `app/integration_test/profile_test.dart`.

**Files**: `app/lib/src/screens/profile_screen.dart`, `app/lib/src/widgets/head_still.dart`, `app/test/profile_bag_test.dart`, `app/test/head_still_test.dart` if the default still's size is what that file pins, `app/integration_test/profile_test.dart`.

**Done when**: The row shows the id and, when Rust sent one, the mean. It does not show the scene title or the shot sentence. Those still show on the opened club. The row's still is 40 points. A past-club still is still 96. A club with no head, and a club with no mean, omit that part and keep the rest. The keys `profile-card-<club>` and `profile-card-<club>-blend` stay. The integration file no longer expects the shot sentence on the card. This phase does not run the integration file.

**Verify**: `cd app && flutter test test/profile_bag_test.dart test/head_still_test.dart`

### P3 — The home is one scroll, and the name is once

**Goal**: Profile's home is the fixed title and one scroll in D4's order, with no `GearView` yet. The display name is the title only.

**Read**: D4, D5, D8, D11. P2's finding. `_loaded` and `BagColumn.build` (`app/lib/src/screens/bag_column.dart`), including the name tile, the hand row, and the pinned view. The order test and the drag test in `app/test/profile_bag_test.dart`. The `profile-you` text assertions in `app/test/profile_test.dart`, including the no-player case. `app/test/bag_screen_test.dart` only to see the finds Setup must keep.

**Files**: `app/lib/src/screens/profile_screen.dart`, `app/lib/src/screens/bag_column.dart`, `app/test/profile_bag_test.dart`, `app/test/profile_test.dart`, `app/integration_test/profile_test.dart`, `app/integration_test/whole_flow_test.dart` (the `profile-you` text is the golfer's name; point that assertion at `profile-title`). Do not edit `bag_screen_test.dart` unless a shared default forces it.

**Done when**: The title stays fixed and reads `ProfileScreen.title`. Search stays. The scoreboard block is inside the scroll and moves when the list is dragged. It shows the shot line and the mean, and it does not show the display name. With no player, the block is absent and nothing pushes. The scroll order is the scoreboard (when present), the club lines, the hand control, the ball, past clubs, then the bag's text row. Profile shows no name tile and no `GearView`. Setup still pins its bag, still shows its name tile, and `bag_screen_test.dart` still finds the shelf view. The two integration files are edited to match and are not run.

**Verify**: `cd app && flutter test test/profile_bag_test.dart test/profile_test.dart test/bag_screen_test.dart`

### P4 — The bag appears at the end

**Goal**: Profile's `GearView` mounts when the scroll reaches the end, stops running when that section leaves the screen, and comes back without another `bag_scene` call.

**Read**: D6, D7, and the rule about the list cache. P3's finding. `BagColumn._read`, `_live`, and the pinned `SizedBox`. `profileCore` in `app/test/profile_test.dart`, for how a test sees a `bag_scene` call.

**Files**: `app/lib/src/screens/bag_column.dart`, `app/test/profile_bag_test.dart`. `app/test/bag_screen_test.dart` only if Setup's first frame loses its view.

**Done when**: Opening Profile finds no `GearView` and no empty bag-sized gap. Scrolling to the end appends the fan bar and one `GearView`, after the bag's text row, and the page is longer. Scrolling that section off screen finds no `GearView`, and the section's height is unchanged. Scrolling back finds the view again, and `bag_scene` was not called for that return. The club lines still show their pictures. Setup's first frame still has its pinned `GearView`. The mount flag is not implied by the list having built a footer.

**Verify**: `cd app && flutter test test/profile_bag_test.dart test/bag_screen_test.dart`

### P5 — The profile walk matches the home

**Goal**: `integration_test/profile_test.dart` passes on the simulator against the home P1–P4 built.

**Read**: P1, P2 and P3's findings. The expectations that phase already edited in `app/integration_test/profile_test.dart`. `app/tool/sim_test.sh` for the device line.

**Files**: `app/integration_test/profile_test.dart`, and only a home widget if the walk shows the home is wrong.

**Done when**: The script exits 0. The home shows the title, the scoreboard, and the club line without the shot sentence. The grade sentence is on the player page. The opened club still shows the shot sentence.

**Verify**: `app/tool/sim_test.sh integration_test/profile_test.dart`

**Precondition**: the Simulator named in `app/tool/sim_test.sh` is installed. If it is not, stop and report `BLOCKED`.

### P6 — The gear walk scrolls to the bag

**User decision (2026-12-16):** Option 1, amended. Keep D6: the 3D bag mounts only when the scroll reaches the end. Do not show it on a home that already fits, and do not replace the mesh tap with `profile-card-7i`.

This walk's bag is `7i`, `8i` and `9i`. On an iPhone 17 those rows end above the bottom of the column, so `maxScrollExtent` stays 0 and the bag never mounts. Carry every club `allClubs()` returns (`ClubId::ALL`, bag order), not those three. The home then scrolls. Scroll to the end to reach the bag. The walk's existing tap on that bag still opens the club. Later assertions of this walk's bag list those clubs, in that order. P7 keeps its own bag and only copies the scroll steps.

**Goal**: `profileBag` in `app/integration_test/gear_flow_test.dart` reaches Profile's `GearView` by scrolling to the end, then the walk's tap on that bag still opens the club. The bag holds every club, so the list can scroll.

**Read**: D6, D7. P4's finding. The user decision above. `profileBag` and each call of it. The gear-club-list finding that this walk opens the 7-iron from a tap on the bag's mesh. `allClubs()` for the list.

**Files**: `app/integration_test/gear_flow_test.dart`.

**Done when**: The script exits 0. The bag holds every club `allClubs()` returns, in that order. The walk no longer treats a `GearView` as present on arrival. It scrolls the bag list to the end, then finds the view, then does the tap it already did.

**Verify**: `app/tool/gear_flow.sh`

**Precondition**: the Simulator named in `app/tool/sim_test.sh` is installed. If it is not, stop and report `BLOCKED`.

### P7 — The down-the-line walk scrolls to the bag

**Goal**: `_profileBag` in `app/integration_test/p46_walk_test.dart` reaches Profile's `GearView` the same way, and the walk's card tap still uses `profile-card-driver`.

**Read**: P6's finding. `_profileBag` and the driver-card tap.

**Files**: `app/integration_test/p46_walk_test.dart`.

**Done when**: The script exits 0. Arrival does not require a `GearView`. The end of the scroll does. The driver still opens from `profile-card-driver`.

**Verify**: `app/tool/p46_walk.sh`

**Precondition**: the Simulator named in `app/tool/sim_test.sh` is installed. If it is not, stop and report `BLOCKED`.

### P8 — The whole walk reads the title

**Goal**: `app/integration_test/whole_flow_test.dart` reads the golfer's name from `profile-title`, and its club tap still uses `profile-card-7i`.

**Read**: D8. P3's finding, which points the name assertion at the title. The `profile-you` text check and the `profile-card-7i` scroll in `whole_flow_test.dart`.

**Files**: `app/integration_test/whole_flow_test.dart`, if P3's edit is not enough for the script to pass.

**Done when**: The script exits 0. The name is read from the title. The 7-iron still opens from its line.

**Verify**: `app/tool/whole_flow.sh`

**Precondition**: the Simulator named in `app/tool/sim_test.sh` is installed. If it is not, stop and report `BLOCKED`.

### P9 — The docs match this

**Goal**: `docs/ARCHITECTURE.md`'s screens paragraph describes this Profile, and the doc-truth test passes.

**Read**: P4's finding, and P5–P8 if one of them changed what the paragraph would say. The screens paragraph in `docs/ARCHITECTURE.md` (it now says the pinned bag is Profile's only `GearView`, and that a card shows the title and the shot sentence). `tests/test_docs_truth.py` only as far as a failure names a doc.

**Files**: `docs/ARCHITECTURE.md`, and any other doc the truth test names. Not `docs/README.md`'s count, while `git ls-files` does not list this plan.

**Done when**: The paragraph says the home is the title and one scroll: the scoreboard, one line per carried club (still, id, mean), the hand control, the ball, past clubs, the bag's text row, and the 3D bag only after the scroll reaches the end. The grade sentence is on the player page. Setup's pinned bag and shelf view stay in the paragraph. The truth test exits 0.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

### P10 — A club put back is its own entry

**Goal**: `BagStore` can return a shelved club to the bag under that entry's own `recorded_at`.

**Read**: D12, D16. `BagStore::remove_entry`, `set_entry` and `restore_entry` in `crates/storage/src/bag_store.rs`. The module comment that a club which goes out and comes back is two stints. `SlotLink` in `crates/contracts/src/gear.rs`: a hand-typed entry has no link, so `set_continues` cannot name it.

**Files**: `crates/storage/src/bag_store.rs`, `crates/storage/tests` or the store's unit tests, wherever `remove_entry` is pinned.

**Done when**: A shelved club returned this way is the live entry, with the `recorded_at` it had, and it is no longer on the shelf. Its gear link, if it had one, still names that key. `set_entry` and `restore_entry` are unchanged. No version key moves. A storage vector that changes is a stop, not a bump.

**Verify**: `cargo test -p storage --lib a_club_put_back_is_its_own_entry`

### P11 — The app keeps that entry's stats

**Goal**: `set_bag_slot` into an empty slot uses P10's return, so the club view's numbers and both drills are the ones from before it left.

**Read**: D12, D14. P10's finding. `set_bag_slot` and `remove_bag_slot` in `crates/app/src/api/setup.rs`. `a_yes_keeps_the_earlier_entrys_strikes_with_the_club` in `crates/app/tests/gear_stats.rs`, for how a joined stint is asserted. `GearStore::set_continues`, which refuses a hand-typed entry.

**Files**: `crates/app/src/api/setup.rs`, `crates/app/tests/gear_stats.rs`.

**Done when**: Remove a club and declare it again with `set_bag_slot`. The live entry is the one P10 returns. Its impact, its low point and its number rows match the club from before the removal. A loft change while the club is in the bag still starts a new entry. A swap into a full slot still asks and still writes nothing until the answer. This phase does not repair a bag that is already split.

**Verify**: `cargo test -p app --test gear_stats`

### P12 — The 6-iron already put back

**Goal**: `bag_slots` repairs a live 6-iron that already came back as a new entry.

**Read**: D13, D14. P11's finding. `bag_slots` in `crates/app/src/api/setup.rs`.

**Files**: `crates/app/src/api/setup.rs`, `crates/app/tests/gear_stats.rs`.

**Done when**: A bag whose live 6-iron is a hand-typed entry, with a shelved 6-iron and no `continues`, reads back as the shelved entry live under its own `recorded_at`, and the hand-typed entry is gone. A live 6-iron that has a finding link and no `continues` reads back with `continues` pointing at the shelved entry. The numbers and both drills are that stint's. A second read writes nothing. A split 7-iron is left split. No version key moves.

**Verify**: `cargo test -p app --test gear_stats`

### P13 — The Takomo Stand Bag 02

**Goal**: The findings hold the Takomo Stand Bag 02 (2026), checked and in the bundle.

**Read**: D15. `.claude/skills/gear-lookup/SKILL.md`, one item: `bag Takomo Stand Bag 02 2026`. `gear/README.md` for where a finding is moved in. P10–P12 do not apply.

**Files**: `gear/findings/bag/<id>.json`, `gear/raw/<id>/`, and the bundle files the skill's close step names. No golfer bag.

**Done when**: The skill's close command exits 0. The finding is a bag, Takomo, Stand Bag 02, 2026. The phase has not written a player's bag.

**Verify**: `. app/tool/env.sh && target/debug/golf-lab gear-check gear/ | tail -5 && cargo run -q --bin golf-lab -- gear-bundle 2>&1 | tail -3 && cargo test -q -p app --test gear_bundle 2>&1 | tail -3`

**Precondition**: the lookup can reach the web. If it cannot, stop and report `BLOCKED`.

### P14 — The put-back rule in the docs

**Goal**: `docs/ARCHITECTURE.md` says a club put back into an empty slot is that same entry, and the doc-truth test passes.

**Read**: D12, D13. P11 and P12's findings. The gear sentences in `docs/ARCHITECTURE.md` that mention `SlotLink.continues` and the shelf (around the bag paragraph and §2). `tests/test_docs_truth.py` only as far as a failure names a doc.

**Files**: `docs/ARCHITECTURE.md`, and any other doc the truth test names.

**Done when**: The paragraph says an empty slot filled again returns the shelved entry under its own `recorded_at`, and a loft edit and a swap do not. The 6-iron repair is named as the one already-split club `bag_slots` rewrites. The truth test exits 0.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

---

## Phase findings

### P0 (2026-12-16)

The screen was settled in conversation before this file existed. D1–D11 are that settlement. P1 is the first code phase, and it does not move the bag. The plan was named M53 on 2026-12-16, after M52, and the file is `docs/plans/m53-profile-scoreboard.md`.

**For P10**: D12–D16 were added after P0. A club put back into an empty slot returns the shelved entry. It does not use `set_continues`, because a hand-typed re-tick has no finding link to hold one. The 6-iron repair is P12, and the Takomo bag is P13.

### P1 (2026-12-16)

`ProfileView.preamble` left the home. `showPlayerGrades` takes `preamble: () => _shown?.preamble`, and `PlayerGradeScreen` paints `_Preamble` (key `profile-preamble`, the same bodySmall styling) as the first child of `profile-grade-list`, above `_playerBody`. A null callback result is omitted. A home with no player still does not push, so the sentence is not on that home. `flutter test test/profile_test.dart` exited 0. The integration file was edited and not run.

**For P2**: The sentence is not in `_loaded` and not on a club card. Under a problem notice the column is `profile-no-clubs` when set, then `_YouHeader`. Leave `profile-preamble` on the player page.

**For P5**: `integration_test/profile_test.dart` expects `profile-preamble` absent on the home. After the `profile-you` tap it expects `view.preamble`, above `profile-heading`.

### P2 (2026-12-16)

A carried club is one row: a `HeadStillView` at `rowSide` (40) when the scene drew a head, the id, and `BlendView.mean` when Rust sent one. The scene title and `ClubView.shots` are not on the row. The opened club still shows the title (`ClubDrawing._title`) and the shot sentence (`profile-shots`). A past-club still stays `side` (96), the default `size`. The field is `size` because a field cannot be named `side` beside `static const side`. Keys `profile-card-<club>` and `profile-card-<club>-blend` stay. `flutter test test/profile_bag_test.dart test/head_still_test.dart` exited 0, and `test/profile_test.dart` with them. The integration file was edited and not run.

**For P3**: `profile_test.dart` was not on this phase's Files line. Its card assertions pinned the title and the shot sentence, and P3's verify runs that file, so they were updated here. Do not put either back on the line. The row is inside the existing card, under the hand control, in the bag's order.

**For P5**: `integration_test/profile_test.dart` expects `club.shots` absent on `profile-card-7i`, the id present, and `profile-shots` equal to `club.shots` after the card opens.

### P3 (2026-12-16)

Profile's home is the fixed title and one scroll. The title stays `ProfileScreen.title`, with search on `('gear', 'find')`. The scroll is `BagColumn.leading` (the notice, `profile-no-clubs`, and the scoreboard when Rust sent a player), the club lines, the hand control, the ball, past clubs, then the bag's text row. The scoreboard is keyed `profile-you` and shows the shot line and the mean. It does not show the display name. With no player the block is absent and nothing pushes. Profile builds no name tile and no `GearView`. Setup still pins its scene, still shows its name tile, and `bag_screen_test.dart` still finds the shelf view. `flutter test test/profile_bag_test.dart test/profile_test.dart test/bag_screen_test.dart` exited 0. The two integration files were edited and not run.

**For P4**: The pin is `widget.editing && drawn.isNotEmpty` in `BagColumn.build`. Profile's list ends at the bag row. There is no reserved gap. `bag_scene` still runs from `initState`, so the line stills have a scene. `tapView` was removed from `profile_bag_test.dart`. The test that opened a club from the bag view now opens it from the card and the shelf. Opening a club still shows that club's `GearView`, and `BagColumn` has none.

**For P5**: `integration_test/profile_test.dart` expects `profile-title` to read `Aaron's profile`. `profile-you-shots` is the shot line. The home builds no `GearView`. The hand is in the scroll.

**For P8**: `whole_flow_test.dart` expects `textOf(profile-title)` to be `"$name's profile"`. The `profile-you` tap stays: that walk has a player.

### P4 (2026-12-16)

Profile's `GearView` is appended when the column's scroll position reaches the end, and mounted only while that section intersects the viewport. The list cache still builds the bag row (`cacheExtent: 8000`); that is not the mount. A list with `maxScrollExtent == 0` never appends it, so opening Profile finds no view and no gap. Reaching a real end appends `profile-bag-section` (`BagColumn.viewShare` of the column) and the fan bar (`bag-fan`) after the bag's text row. The scroll is not moved, so the section starts just below the old end and the view mounts on the next scroll onto it. Scrolling the section off drops the view and leaves the section's height. Scrolling back builds a new `GearView` from the scene already held; `scenesRead` does not grow. The flag is applied after the frame, from the scrollable's position: a notification's metrics are a copy, and the notification can arrive during layout. Setup's pin is unchanged. `flutter test test/profile_bag_test.dart test/bag_screen_test.dart` exited 0.

**For P5**: Arrival still has no `GearView`. Do not look for one unless the walk scrolls the column to the end and then onto the new section. The home's title, scoreboard and club line are unchanged.

**For P6**: The view is not present on arrival. Scroll `BagColumn`'s `Scrollable` to its current end and pump, which appends the section below that end, then scroll until `bag-fan` is visible and pump, which mounts the one `GearView`. The tap on that view is the one the walk already does. A remount does not call `bag_scene`. The same two steps are what P7 needs.

**For P7**: Same as P6. Arrival does not require a `GearView`. The end of the scroll does, once `bag-fan` is on screen. `profile-card-driver` is unchanged.

**For P9**: The home's 3D bag is that appended section, after the bag's text row, and it is not running while the section is off screen. Setup's pinned bag and shelf view stay. The grade sentence stays on the player page.

### P5 (2026-12-16)

`app/tool/sim_test.sh integration_test/profile_test.dart` exited 0 on the iPhone 17 simulator. The expectations P1–P3 wrote already matched the home, so this phase edited no file. The home shows `Aaron's profile` on `profile-title`, the shot line on `profile-you-shots`, and `7i` on the club line with `club.shots` absent. The opened club shows that sentence on `profile-shots`. The player page shows `view.preamble` above `profile-heading`. Arrival builds no `GearView`.

**For P6**: This walk never looks for the bag view. `gear_flow_test.dart` is unchanged, and P4's two scroll steps still apply.

**For P7**: `p46_walk_test.dart` is unchanged.

**For P8**: `whole_flow_test.dart` is unchanged. This script did not run it.

**For P9**: This phase changed no screen. Write the paragraph P4 described.

### P6 (2026-12-16)

Resumed. The earlier attempt left the started marker and no edit. `app/tool/gear_flow.sh` exited 0 on the iPhone 17 simulator.

The walk's bag is every club `allClubs()` returns, in that order. The typed 7 iron is still joined to the T150, and 8i and 9i still come from that set; the other clubs are ticked on setup's list. A tick inserts an in-bag row above the tick, so the loop waits on `model.bag` rather than on "Add loft" staying on screen. Three irons fit on this phone, so `maxScrollExtent` stayed 0 and the section never appended.

`profileBag` no longer treats a `GearView` as present on arrival. It moves `BagColumn`'s scroll position to `maxScrollExtent` and pumps, which appends the section below that end, then `scrollUntilVisible` on `bag-fan` (delta 200) and the one view is there. The walk's tap on that view still opens the 7 iron. A return visit is still scrolled to the bag, so `profile-you` is waited on with `skipOffstage: false`. The ball row is above that end and under the platform view, so the list goes back to the top before the scroll down to it. The relaunch's `('in-bag', 7i)` is the fifteenth row, built and off screen; the wait allows that.

**For P7**: Copy those two steps, and wait for `profile-you` off screen the same way. A drag from the list's centre lands on the platform view once the section is up, which is why the position is moved rather than dragged. This walk's own bag stays. Six irons may still fit on the iPhone 17. If `maxScrollExtent` is 0, the section never appends and the copied steps cannot find `bag-fan`. That is a stop, not a change to the bag.

### P7 (2026-12-16)

`app/tool/p46_walk.sh` exited 0 on the iPhone 17 simulator. The bag is unchanged: the six irons, then the driver. Six irons do scroll on this phone, so the section appends.

`_profileBag` does not require a `GearView` on arrival. It moves the list to `maxScrollExtent` and pumps, then `scrollUntilVisible` on `bag-fan` (delta 200), and the view is there. This walk records no shot, so Rust sends no player and `profile-you` is absent. Waiting for it timed out. The loaded home is `profile-card-7i`, with `skipOffstage: false`, because a return visit is still at the bag. The driver still opens from that card's key. The list is put back at the top first: a drag from the end lands on the platform view. The line is the club id. `R9 460` and `10.5` are read on the opened club, and the specs still show `10.5°` and `45.75 in`.

**For P8**: `whole_flow_test.dart` is unchanged. It already reads `profile-title` and taps `profile-card-7i`. It has a player, so `profile-you` is there. It does not look for a `GearView` on arrival. This script did not run it.

**For P9**: This phase changed no screen. Write the paragraph P4 described.

### P8 (2026-12-16)

`app/tool/whole_flow.sh` exited 0 on the iPhone 17 simulator. This phase edited no file. P3 already reads the golfer's name from `profile-title` (`Aaron's profile`) and opens the 7-iron from `profile-card-7i`. The walk has a player, so `profile-you` is there and still opens the player page. Arrival does not look for a `GearView`. Truth held (0 wrong), the corpora were equal, and the script's last line was `whole_flow: held`.

**For P9**: This phase changed no screen. Write the paragraph P4 described.

### P9 (2026-12-16)

`docs/ARCHITECTURE.md`'s screens paragraph now describes this Profile. The home is a fixed title, the golfer's name and the search button, and one scroll: the scoreboard, one line per carried club (the head still, the club id and the blend mean), the hand control, the ball, past clubs, the bag's text row, and the 3D bag only after the scroll reaches the end. That section is appended after the bag's text row, and the view is not running while the section is off screen. `ProfileView.preamble` is the first child of the player grades page. Setup keeps the ticks, the in-bag rows, the pinned bag and the shelf's live view. P5–P8 changed no screen, so this is the paragraph P4 described. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` exited 0. This plan is still untracked, so `docs/README.md`'s markdown count was not bumped.

**For P14**: The screens paragraph is the home. The put-back is not in it. Write that rule into the gear sentences this phase names, around `SlotLink.continues` and the shelf.

### P10 (2026-12-16)

`BagStore::put_back` returns a shelved club to an empty slot as that same entry. It matches the slot and the loft, takes the latest such stint off the shelf, and keeps its `recorded_at`, its spec and its provenance. `updated_at` is `now`. A blank re-tick is not what gets stored. The gear file is not written, so a `SlotLink` for `(club, recorded_at)` still names the entry, and this path does not use `set_continues`. `None`, and nothing written, when there is no bag, the slot is occupied, or the shelf has no entry of that slot at that loft. `set_entry` and `restore_entry` are unchanged: a restore still copies and stamps a fresh `recorded_at`. No version key moved. The storage runner does not call `put_back`, so no vector changed. `cargo test -p storage --lib a_club_put_back_is_its_own_entry` exited 0, and the bag store's other eleven tests with it.

**For P11**: Call `put_back` with the entry `set_bag_slot` already builds, before `set_entry`. `Some` is the bag: do not also call `set_entry`. `None` falls through to `set_entry`, which still shelves a loft change of a club that is in the bag and still installs a loft the shelf does not hold. An occupied slot never takes the put-back path.

**For P14**: `Bag.retired` is still described as append-only in `crates/contracts/src/bag.rs`, `src/golf_coach/contracts/bag.py` and `spec/schemas/bag.schema.json`, because `restore_entry` copies. `put_back` removes the returned stint. `crates/contracts/src/gear.rs` still says a club put back from the shelf returns under a fresh `recorded_at`. That sentence is `restore_entry`. `put_back` keeps the old instant.

### P11 (2026-12-16)

`set_bag_slot` calls `BagStore::put_back` with the entry it already builds, before `set_entry`. `Some` is the bag and `set_entry` is not called. `None` falls through, so a loft change while the club is in the bag still shelves the old entry and starts another, and a loft the shelf does not hold is still a new install. An occupied slot gets `None` from `put_back`. `choose_club` still calls `set_entry` itself, so a swap into a full slot still asks and writes no join until the yes.

Remove a 7-iron and declare it again at the same loft. The live entry is the shelved one, under its own `recorded_at`, and it has left the shelf. The re-tick's instant is not an entry. The club view's impact, low point and number rows match the club from before the removal. `cargo test -p app --test gear_stats` exited 0. No version key moved. The store's answers are unchanged, so no storage vector was re-recorded. `bag_slots` was not changed.

**For P12**: `put_back` returns `None` while the slot is occupied, so `set_bag_slot` will not repair a 6-iron that is already live. The repair stays in `bag_slots`. The hand-typed live entry has to leave before `put_back` can return the shelved one. A live 6-iron that has a finding link is the other case: `continues`, not `put_back`. A second read writes nothing, and a split 7-iron stays split.

**For P14**: The phone's caller is `set_bag_slot`. An empty slot at the shelved loft returns that entry under its own `recorded_at`. A loft change of a club still in the bag, and `choose_club`'s swap, still go through `set_entry`. `crates/analysis/src/gear.rs`'s module comment still says a club put back from the shelf returns under a fresh `recorded_at`. That sentence is `restore_entry` and `set_entry`. `put_back` keeps the old instant.

### P12 (2026-12-16)

`bag_slots` repairs one live 6-iron that came back into an empty slot: its `recorded_at` is after the shelved predecessor's `retired_at`. The predecessor is `retired_for`'s last, the club held immediately before. A loft edit and a swap stamp the new entry at the instant the old one retired, so they are not this shape and stay split. A different loft declared into the empty slot stays a new install.

A hand-typed return has no finding link. The live entry is dropped, not shelved, and `BagStore::put_back` returns the shelved entry under its own `recorded_at`. It leaves the shelf. The hand-typed instant is not an entry. The club view's impact, low point and number rows are that stint's. A return chosen from a finding keeps the live entry and `GearStore::set_continues` names the shelved `recorded_at`. Either key then opens that stint. A link that already continues is left, and a second read of either repair writes nothing. A 7-iron split the same way is not rewritten. The read is handed no clock: a hand-typed return keeps the bag's `updated_at`, and a linked one stamps the later of the bag and the gear file. No version key moved. `bag_slots` is not in the storage runner, so no vector was re-recorded. `cargo test -p app --test gear_stats` exited 0.

**For P14**: The one already-split club `bag_slots` rewrites is the 6-iron, and only when it came back into an empty slot. An empty slot filled again at the shelved loft, through `set_bag_slot`, is still P11's `put_back`. A loft edit and a swap are not rewritten, on this read or on that one. The hand-typed repair drops the later entry. The chosen repair sets `continues` and leaves both entries in the bag.

### P13 (2026-12-16)

The findings hold `bag-takomo-stand-bag-02-2026`: a bag, Takomo, Stand Bag 02, 2026. The maker's product page prints a golf stand bag, a full-length 6-way divider, 3.3 kg beside 7.3 lbs, 2 padded carrying straps, and legs that spring out. The stored weight is the printed 3.3 kg. Colourways are Black and Off-White. Pockets are blank: the features list names them and prints no total. Panel colours are blank: the page prints no colour value. The year is the product data's `published_at`, 2026-05-06. No golfer's bag was written. The item is not on the sweep, so `sweep.json` was not edited. `golf-lab gear-check gear/` exited 0 (283 ok, 0 refused). `gear-bundle` wrote revision 62, 282 findings. `cargo test -p app --test gear_bundle` exited 0, and the finding file matches the bundle's form.

### P14 (2026-12-16)

`docs/ARCHITECTURE.md` now says an empty slot filled again returns the shelved entry under its own `recorded_at`. The rule is in §1's gear paragraph, in full in §2's stints paragraph, and on §4's bag row. `set_bag_slot` calls `BagStore::put_back` before `set_entry`. The stint leaves the shelf. `restore_entry` still copies through `set_entry` and stamps a fresh `recorded_at`. A loft edit while the club is in the bag, and `choose_club`'s swap, still go through `set_entry`. The one already-split club `bag_slots` rewrites is the 6-iron, and only when it came back into an empty slot: a hand-typed return is dropped and `put_back` restores the shelved entry; a return chosen from a finding keeps both entries and `set_continues` names the shelved `recorded_at`. A second read writes nothing. The screens paragraph was left as P9 wrote it. The frozen server's bag route still says the shelf is append-only, which is still that route. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` exited 0.

The sentences P10 and P11 named were left, because this phase does not edit `crates/` or `src/golf_coach/`. `Bag.retired` is still described as append-only in `crates/contracts/src/bag.rs`, `src/golf_coach/contracts/bag.py` and `spec/schemas/bag.schema.json`. `crates/contracts/src/gear.rs` and `crates/analysis/src/gear.rs` still say a club put back from the shelf returns under a fresh `recorded_at`. Those sentences are `restore_entry` and `set_entry`. ADR-039's stint bullet and `docs/README.md`'s ADR-024 row still say the same. `put_back` keeps the old instant.

