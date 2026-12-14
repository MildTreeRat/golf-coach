# Plan: Profile — you and your clubs

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-13, on the Mac, from the user's ask: Profile is you and your clubs.
**Milestone**: M52. The ROADMAP row is P11's. This file is the phase list. Where it and the ROADMAP disagree, **this file wins**.

**Level: L2.** The Profile home, the bag hosted on it, and the club screen's grades. No new sentence and no new grade. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION` and `POWDER_READER_VERSION` do not move. A phase that cannot pass without moving one stops and asks.

**How this runs.** One phase, one gate, then stop. Every time. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs.
- 🍎 **the Mac**: Flutter and the Simulator. Every 🍎 phase starts with `. app/tool/env.sh`. The simulator name is the `device=` line in `app/tool/sim_test.sh`. As of planning that is iPhone 17. A 🍎 phase whose verify is a simulator script stops when that simulator is not installed.

Widget phases do not run the simulator walks. `gear_flow.sh`, `whole_flow.sh` and `p46_walk.sh` stay red until the phase that names them.

---

## Status checklist

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 This plan | ✅ Done *(2026-12-13)* |
| **P1** | 🍎 The Profile home | ✅ Done *(2026-12-13)* |
| **P2** | 🍎 The session strip opens the club | ✅ Done *(2026-12-13)* |
| **P3** | 🍎 The bag column, still setup's | ✅ Done *(2026-12-13)* |
| **P4** | 🍎 The bag on the home | ✅ |
| **P5** | 🍎 Settings opens Profile | ✅ Done *(2026-12-13)* |
| **P6** | 🍎 The drawn club over its grades | ✅ Done *(2026-12-13)* |
| **P7** | 🍎 Profile against real Rust | ✅ Done *(2026-12-13)* |
| **P8** | 🍎 The whole flow's Profile | ✅ Done *(2026-12-14)* |
| **P9** | 🍎 The gear walk | ✅ Done *(2026-12-14)* |
| **P10** | 🍎 The named-gear walk | ✅ Done *(2026-12-14)* |
| **P11** | 🪟 The docs point here | ✅ Done *(2026-12-14)* |

---

## The ask, in one paragraph

Profile's home is the golfer, then the bag, then one card per club. The header is the name, Rust's shot sentence, and the blend mean when Rust sent one. A tap pushes the player grades. A card is the same three things for that club, and a tap opens the club: the drawn club, then the grades, numbers, established list, shot list, and tape and powder buttons Profile shows today. The bag scene, the shelf, the ball, the ticks, the loft, the hand control and the search sit on that home, under the header and above the cards. Settings' bag row selects this tab. Setup keeps the bag editor and gains no header and no cards.

## Non-goals

- **Perform.** On-course play stays the later iteration M50 named and did not build.
- **A new grade, a new sentence, or a version bump.** Every number and sentence on the home is already on `ProfileView`, `PlayerView`, `ClubView` or `BlendView`.
- **What the bag draws.** Meshes, the fan, the shelf, scan and fit stay as M45 left them.
- **Improve, and Record's captures.** The ladder is unchanged. The session strip changes only where it lands.
- **The ball's screen.** `BallStatsDrawer` stays. The club's stats drawer is the one that goes.
- **A new visual system.** The existing tiles, the blend card, and `GearView`.

## Decisions

- **D1 — The home.** You, then one card per club. The chip selector is gone. Player is no longer a chip.
- **D2 — Gear lives on Profile**, with the grades.
- **D3 — You.** The golfer's display name, `PlayerView.shots`, and `BlendView.mean` when a blend exists. A tap pushes today's player body: basis, blend card, grades, established list.
- **D4 — A card.** The club's id, `ClubView.shots`, and `BlendView.mean` when a blend exists. The full blend card stays on the player body and the club body.
- **D5 — The strip.** It pushes that club's detail. The grades on the detail are `graded_profile_for_span` from the session clock through now. Closing it shows the all-time home. The home never reads the span.
- **D6 — An empty club.** A bag club with no `ClubView` is still a card, the name only. The app invents no sentence for it. A graded club the bag does not hold is a card after the bag's clubs, in the order Rust gave.
- **D7 — The club body keeps today's tail.** Shot list, tape button, powder button. The span narrows the grades and not those three. A row still opens the same shot detail.
- **D8 — The bag block.** Scene, shelf, ball, ticks, loft, hand control and search sit under the header and above the cards. A club in the scene or on the shelf opens the same detail as its card. Settings' bag row selects the Profile tab. Setup's second step stays `BagScreen`: the scene and the ticks, and the shelf, ball, hand and search that editor already has. No you header and no cards. Its Done stays.
- **D9 — The opened club.** When the scene has that club, in the bag or on the shelf, the detail is the drawn club, then today's grade body. The specs drawer and the Actual / Impact toggle stay. The stats drawer goes. Its impact and low-point sections are not drawn on the body. The tape and powder buttons open those screens. A club the scene does not hold opens the grade body alone.
- **D10 — No player.** With no `PlayerView`, the header is the display name only, and it does not push.
- **D11 — The preamble** stays at the head of the tab, above the header. It is Rust's, for the head of the tab.
- **D12 — The blend's mean** is `BlendView.mean`. The header and the cards do not show `BlendView.text`.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding. Address anything a later phase must know to that phase by number.
- **Dart decides no value** (the app's rule 8). A missing shot sentence, blend, or grade body is omitted. It is not replaced with a sentence written here.
- **The bag view is pinned** under the header, out of the scroll. A drag on it orbits the bag. The shelf, the ball, the hand control, the ticks and the cards scroll beneath it. The club view is pinned the same way over its grade body. Take the bag's `viewShare` for both.
- **One `GearView` at a time.** The bag view is built only while Profile is the visible tab and no route covers it. The club view is let go while a route covers the club. This is the bag screen's covered-view rule, kept.
- **Setup is the only `BagScreen`.** Its keys stay, so `bag_screen_test.dart` still finds them. Profile uses the same column.
- **The grade body is today's club section**, keys included: `profile-heading`, `profile-shots`, the blend card, the numbers, the grades, the established list, `profile-shot-list`, the tape button and the powder button. An empty `ClubView` draws no body.
- **The player body keeps** `profile-heading` (Player), `profile-shots`, `profile-basis` and the blend card.
- **The home's keys are new.** `profile-you`, `profile-you-shots`, `profile-you-blend`, `profile-card-<club>`, `profile-card-<club>-blend`. The `pick-club-` chips and `pick-player` are gone.
- **Search sits on the title row.** Profile has no scaffold app bar. The control pushes `GearPickScreen` the way the bag screen's bar does.
- **The shell pushes** the player body and the club detail the way it already pushes a shot. Profile is inside the `IndexedStack`.
- **Python stays frozen.** No edit under `src/golf_coach/`. No edit under `crates/` unless a phase finds the screen cannot be built from the facade it has, and then it stops.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays. P11 is that commit's doc phase.

## Verify

Widget gates run from `app/`:

```bash
cd app && flutter test test/<file>.dart
```

Simulator gates:

```bash
app/tool/sim_test.sh integration_test/profile_test.dart
app/tool/whole_flow.sh
app/tool/gear_flow.sh
app/tool/p46_walk.sh
```

Docs:

```bash
.venv/bin/python -m pytest tests/test_docs_truth.py -q
```

---

## Phases

### P0 — This plan

**Goal**: this file, with the checklist above, and the M52 card on the board.

**Read**: *Obsidian board* in `.cursor/skills/next-phase/SKILL.md`.

**Files**: `docs/plans/m52-you-and-your-clubs.md`. The board and the card live in the vault, not the repo. The card is `M52 - You and your clubs`.

**Done when**: the file is this plan, the checklist is the table above, and the board has `[[M52 - You and your clubs]]` under In progress.

**Verify**: `grep -q '^## Status checklist' docs/plans/m52-you-and-your-clubs.md && grep -q '^## Phases' docs/plans/m52-you-and-your-clubs.md && grep -q '^## Phase findings' docs/plans/m52-you-and-your-clubs.md`

### P1 — The Profile home

**Goal**: the chip selector is gone. The home is the preamble, the you header, and the cards. Each tap pushes the body Profile shows today.

**Read**: D1, D3, D4, D6, D10, D11, D12, the key rule. `app/lib/src/screens/profile_screen.dart`. `app/test/profile_test.dart`.

**Files**: `app/lib/src/screens/profile_screen.dart`, the player route and the grade route beside it, `app/test/profile_test.dart`.

**Done when**: the home shows the header and one card per bag club, then each graded club the bag does not hold. A header with a `PlayerView` pushes the player body. A header without one does not. A card pushes that club's grade body, empty when there is no `ClubView`. The home does not read `span`. The strip still only selects the Profile tab. No bag scene yet.

**Verify**: `cd app && flutter test test/profile_test.dart`

### P2 — The session strip opens the club

**Goal**: the strip pushes that club's grade route for the session span, and the home underneath is all-time.

**Read**: P1's finding. D5, D7. `app/lib/src/ui/shell.dart` (`_openSpan`, `_select`). `app/lib/src/screens/record_screen.dart` (`onOpenProfile`).

**Files**: `app/lib/src/ui/shell.dart`, the grade route from P1, `app/test/profile_span_test.dart`.

**Done when**: the strip opens that club's grades from the session clock through now. The shot list, the tape button and the powder button are the all-time ones. Closing the route shows the all-time home. Choosing Profile from the ball does not carry a span. The home's cards do not change for the span.

**Verify**: `cd app && flutter test test/profile_span_test.dart`

### P3 — The bag column, still setup's

**Goal**: the bag screen's column is a widget `BagScreen` still hosts. Setup looks the same.

**Read**: D8, the setup rule. `app/lib/src/screens/bag_screen.dart`. `app/test/bag_screen_test.dart`.

**Files**: the extracted column, `app/lib/src/screens/bag_screen.dart`. Profile is not a caller yet.

**Done when**: setup still shows the pinned scene, the fan, the shelf, the ball, the ticks, the loft, the hand control and the search, and Done once the bag holds a club. A club still opens `ClubScreen`. The keys `bag_screen_test.dart` uses still resolve. Profile has no scene.

**Verify**: `cd app && flutter test test/bag_screen_test.dart`

### P4 — The bag on the home

**Goal**: Profile hosts that column under the header and above the cards.

**Read**: P3's finding. D2, D8, the pinned-view rule and the one-view rule. `app/lib/src/ui/shell.dart` (Profile stays mounted in the `IndexedStack`).

**Files**: `app/lib/src/screens/profile_screen.dart`, `app/test/profile_bag_test.dart`.

**Done when**: the scene is pinned under the header. The shelf, the ball, the hand control and the ticks scroll above the cards. Search is on the title row and pushes `GearPickScreen`. A club in the scene or on the shelf opens the same grade route as its card. The view is absent when Profile is not the visible tab, and absent while a route covers it. Setup's `BagScreen` is unchanged.

**Verify**: `cd app && flutter test test/profile_bag_test.dart`

### P5 — Settings opens Profile

**Goal**: the bag row selects the Profile tab.

**Read**: P4's finding. D8. `app/lib/src/screens/settings_screen.dart` (`bag-row`). `app/lib/src/ui/shell.dart`. `app/test/settings_test.dart` (the test that taps `bag-row` and expects `BagScreen`).

**Files**: `app/lib/src/screens/settings_screen.dart`, `app/lib/src/ui/shell.dart`, `app/test/settings_test.dart`.

**Done when**: the row selects Profile. It does not push `BagScreen`. A tick on that home shows on the row after switching back to Settings. Setup still pushes `BagScreen` and still has Done.

**Verify**: `cd app && flutter test test/settings_test.dart`

### P6 — The drawn club over its grades

**Goal**: a club the scene holds opens as the drawn club, then its grade body. The stats drawer is gone.

**Read**: P1, P2 and P4 findings. D7, D9, the one-view rule. `app/lib/src/screens/club_screen.dart`. `app/lib/src/widgets/club_drawers.dart` (`ClubStatsDrawer`). `app/lib/src/screens/ball_screen.dart` (its drawer stays).

**Files**: `app/lib/src/screens/club_screen.dart`, the opener P4 calls, `app/test/club_screen_test.dart`.

**Done when**: the drawn club is pinned and the grade body scrolls under it, span included when the strip opened it. The specs drawer and the face toggle stay. There is no stats drawer and no inline impact or low-point section. The tape and powder buttons stay. A club the scene does not hold is the grade body with no `GearView`. The ball's drawer is unchanged. The club view is let go while a route covers it.

**Verify**: `cd app && flutter test test/club_screen_test.dart`

### P7 — Profile against real Rust

**Goal**: the simulator profile walk matches the home.

**Read**: P6's finding. `app/integration_test/profile_test.dart`. It currently expects `profile-heading` to be Player on the tab. Six shots of one club, most grades withheld, no blend.

**Files**: `app/integration_test/profile_test.dart`.

**Done when**: the tab shows the header and that club's card. The header has no blend mean. Opening the card shows the grade body. The walk reads real Rust, as it does today.

**Verify**: `app/tool/sim_test.sh integration_test/profile_test.dart`

### P8 — The whole flow's Profile

**Goal**: `whole_flow.sh` gets through Profile.

**Decided (2026-12-14)**: Import the six shots through the launch-monitor camera's From library. Turn the launch-monitor switch on and return the six photos from the test phone's capture. Leave the library button off Record.

**Read**: P6's finding. The P8 finding below. `app/integration_test/whole_flow_test.dart`. Setup's `BagScreen` (the Continue after the name) stays. The assertion that `profile-heading` is Player moves to the pushed player body.

**Files**: `app/integration_test/whole_flow_test.dart`.

**Done when**: setup still finishes on `BagScreen`, and the Profile step reads the home, then the player body.

**Verify**: `app/tool/whole_flow.sh`

### P9 — The gear walk

**Goal**: `gear_flow.sh` walks the bag on Profile.

**Read**: P5 and P6 findings. `app/integration_test/gear_flow_test.dart`. The `bag-row` tap currently expects `BagScreen`. The club walk opens both drawers.

**Files**: `app/integration_test/gear_flow_test.dart`.

**Done when**: Settings' bag row lands on Profile's bag. Setup still uses `BagScreen`. The club opens with the specs drawer and the grade body, and with no stats drawer. The face toggle, the scan and the ball still run.

**Verify**: `app/tool/gear_flow.sh`

### P10 — The named-gear walk

**Goal**: `p46_walk.sh` returns to Profile after a pick.

**Read**: P4's finding. `app/integration_test/p46_walk_test.dart` (`_putInBag` waits for `BagScreen`).

**Files**: `app/integration_test/p46_walk_test.dart`.

**Done when**: a pick made from Profile's search returns to Profile's bag. A pick made from setup still returns to `BagScreen`.

**Verify**: `app/tool/p46_walk.sh`

### P11 — The docs point here

**Goal**: the map names this home.

**Read**: the count rule. `docs/ARCHITECTURE.md`'s screen paragraph (bag screen, club screen, ball screen). `ROADMAP.md`'s status table, and the M51 section as the shape of a short section. `tests/test_docs_truth.py`.

**Files**: `docs/ARCHITECTURE.md`, `ROADMAP.md`, `docs/README.md` if this plan is already tracked.

**Done when**: ARCHITECTURE says Profile hosts the bag and the cards, setup is the remaining `BagScreen`, and the club screen is the drawn club over the grade body with one drawer. ROADMAP has an M52 row, done only if every checklist row above is ✅. The markdown count moves in the change that first tracks this plan. Until this file is tracked, the count stays.

**Verify**: `.venv/bin/python -m pytest tests/test_docs_truth.py -q`

## Phase findings

### P0 (2026-12-13)

This file is the plan. The board's To-do line `Profile - You and your clubs` is now `[[M52 - You and your clubs]]` under In progress. The old note points at the new card.

**For P7**, **P8**, **P9** and **P10**: the simulator name in `app/tool/sim_test.sh` is `iPhone 17`. If that device is gone, stop.

### P1 (2026-12-13)

The chip selector is gone. The home is the preamble, then `profile-you` (the display name, `PlayerView.shots`, and `BlendView.mean` only), then one `profile-card-<club>` per bag club and then each graded club the bag does not hold. A header with a player pushes `PlayerGradeScreen`. A header without one does not. A card pushes `ClubGradeScreen`, and a bag club with no `ClubView` pushes that route with an empty body. The home calls `gradedProfile` only. `ProfileScreen.span` is still on the widget, and unread.

**For P2**: `showClubGrades` and `ClubGradeScreen` in `app/lib/src/screens/profile_screen.dart` draw a `ClubGradeLook` the home supplies from its last all-time read, and rebuild when the home bumps the `ValueNotifier<int>` it passes. They do not call `gradedProfileForSpan`. The shell's `_openSpan` still only selects the Profile tab. `app/test/session_strip_test.dart` now expects that: opening the tab reads `gradedProfile` once, and `spanStarts` stays the strip's own read. A strip tap should push this route for the session window, with the home underneath left all-time. Grades from the span; the shot list, the tape button and the powder button from the all-time lists. The body's scroll key is `profile-grade-list`. The home's list stays `profile-list`. Do not add a `listSessions` call on the card-open path: `history_test.dart`'s `HeldCore` holds every one, and a third never completes.

**For P4**: the title row is still only `profile-title`. `profile-list` holds the preamble, `profile-no-clubs`, the header, then the cards.

**For P6**: `ClubGradeScreen` is today's club section, tape and powder buttons included. No drawn club and no stats drawer. A club the profile does not grade is that route with an empty list.

**For P7**: the tab no longer shows `profile-heading` as Player. The home shows `profile-you` and `profile-card-<club>`. `profile-heading` is on the pushed body.

### P2 (2026-12-13)

A new `ProfileSpanOpen.id` pushes `ClubGradeScreen` after the frame. Grades are `gradedProfileForSpan` from the session clock through `model.now()`, asked once when the route opens. The shot list, the tape button and the powder button are the home's all-time lists. A window with no row for the club draws an empty body: no all-time grades and no tail. Closing the route shows the all-time home; the span stays set and the home still does not read it. The ball clears the span and pushes no route. A span present when the home first mounts is left unread, which is the construction `profile_test` uses. The shell's tap is a later id. The card path still calls neither `gradedProfileForSpan` nor another `listSessions`.

**For P4**: this route covers the home the way a shot does, so the bag view stays absent while it is up.

**For P6**: the strip's opener is `showClubGrades` with `spanGrades`. `ClubGradeLook.view` is unused on that path; `shots`, `tape` and `powder` are the tail. Pin the drawn club over this body, and keep the span grades when `spanGrades` is set. A window with no row is the empty list and no `GearView`. The body's scroll key is still `profile-grade-list`.

### P3 (2026-12-13)

The bag screen's column is `BagColumn` in `app/lib/src/screens/bag_column.dart`. `BagScreen` still hosts it: the app bar (title `Your bag`, search `('gear', 'find')`), the safe area, and Done once the bag holds a club. A club still opens `ClubScreen`. Profile does not build it, and has no scene. `LoftDialog` is still exported from `bag_screen.dart`. `bagCamera`, `fanCamera`, `fanTime`, `viewShare` and `shelfHeight` live on `BagColumn`; `BagScreen` forwards them, so the tests keep naming `BagScreen.fanCamera`.

**For P4**: host `BagColumn` under the you header, in a bounded height (an `Expanded`). `viewShare` is a fraction of that height, which setup makes the body under the app bar. The bag view and the fan bar are pinned, out of the scroll. The scroll is the golfer tile (display name and the hand sentence), the hand control `('gear', 'hand')`, the in-bag rows `('in-bag', club)`, the tick prompt, the ticks `club-$club`, the bag row, the ball row, the shelf, then `below`. Pass the cards as `below`. The you header is not in the column, so the golfer tile repeats the name.

`openClub` returns the page a club in the scene, an in-bag row, or the shelf opens. Null is `ClubScreen`. The column pushes that page and lets both views go while the route has slid in. Return `ClubGradeScreen` from it. Do not also push, or the club opens twice. The ball's view, and a club opened from the ball's drawer, still push `BallScreen` and `ClubScreen`.

`shown: false` builds no `GearView` (the pin's box stays). Pass it false when Profile is not the visible tab. A route the column pushes already drops the views. A route Profile pushes itself, the player body, does not, so pass `shown: false` while that covers the home too.

Search stays off the column. The title row's control calls `BagColumnController.find` and should keep the key `('gear', 'find')`. Do not give the column an app bar. `bag_screen_test.dart` now also expects one `BagColumn`.

**For P5**: setup's `BagScreen` is unchanged: `Your bag`, Done, and the search key. Settings still pushes that screen until this phase.

**For P6**: `openClub` does not change the ball drawer's `ClubScreen`. The column pushes the page `openClub` returns and drops its own views while that route covers it. The drawn club belongs on that page. A club the scene does not hold is not opened from this column.

### P4 (2026-12-13)

Profile hosts `BagColumn` under `profile-you`, in an `Expanded`. The preamble, `profile-no-clubs` and the header stay put, above the column. The scene is pinned at `viewShare` of the column. The shelf, the ball, the hand control `('gear', 'hand')` and the ticks scroll above the cards, which are one `Column` passed as `below`. The golfer tile inside the column repeats the name. Search is the title-row button `('gear', 'find')`, calling `BagColumnController.find`; the column has no app bar. `openClub` returns `ClubGradeScreen` for that club's all-time `_look` (no `spanGrades`); the column pushes it. The ball and a club from the ball's drawer still open `BallScreen` and `ClubScreen`. `shown` is `active && !_homeCovered`. The column drops its own views for routes it pushes. Profile passes `onStatus` into the player, card and span pushes, and `_homeCovered` is true once that route's animation is `completed`. Setup's `BagScreen` is unchanged. While the profile is unread or there is no golfer, `profile-list` is still the reading/empty `ListView` and the column is not mounted. The bag list's `cacheExtent` is 8000, so the card block is built with the shelf; on a phone it is still below the viewport.

**For P5**: Settings still pushes `BagScreen`, and `settings_test.dart` still expects that. The search key is on Profile's title row and on `BagScreen`'s app bar. The `IndexedStack` keeps Profile mounted on other tabs, so a finder that does not skip offstage can see Profile's button while Settings is showing. Setup still has `Your bag`, Done, and its own search.

**For P6**: the scene, an in-bag row and the shelf already open `ClubGradeScreen` with the all-time look and no drawn club. Pin the drawn club on that page. The strip still uses `showClubGrades` with `spanGrades`; keep those grades when the strip opened it. The ball drawer's `ClubScreen` is unchanged. A club the scene does not hold is not opened from the column.

**For P7** and **P8**: once a profile is shown, `profile-list` is the `Column` (preamble, no-clubs, header, column), not a scrollable. Scroll the bag's `ListView` to reach `profile-card-<club>`. `profile-you` does not move, and the home still does not read the span. `profile-heading` is on the pushed body. Setup still finishes on `BagScreen`.

**For P10**: Profile's search is that title button. Popping `GearPickScreen` returns to Profile's bag. A pick from setup still returns to `BagScreen`.

### P5 (2026-12-13)

The bag row selects the Profile tab. `SettingsScreen.onSelectProfile` is wired to the shell's `_select` for that tab, which clears a span the strip left, so the row opens the all-time home and does not push `BagScreen`. A tick on `club-<id>` there is on the bag row after the ball returns to Settings. Add a golfer still replaces onto `BagScreen` with no Done, so a new golfer can tick clubs before coming back. Setup's `BagScreen` with Done is unchanged.

**For P9**: `gear_flow_test.dart`'s "The bag, from Settings" still taps `bag-row` and waits for `BagScreen`. That tap now lands on Profile. Wait for `BagColumn` and the home's `GearView` under `profile-you`. There is no `Your bag`. The fan camera is `BagColumn.fanCamera`, which `BagScreen.fanCamera` still forwards. Search on that home is `('gear', 'find')`. The file's other `BagScreen` waits are setup, a pick that started on the bag screen, or a direct `BagScreen` pump.

**For P10**: a walk that opened the bag from the settings row is now on Profile, and a pick from its search returns to Profile's bag. `_putInBag` still waits for `BagScreen`, which holds for a pick that started on that screen: setup, or Add a golfer.

### P6 (2026-12-13)

A club the scene holds opens as `ClubDrawing` pinned at `BagColumn.viewShare`, with the grade list `profile-grade-list` scrolling under it. The specs drawer and the Actual / Impact toggle stay. There is no stats drawer and no impact or low-point section: nothing reads `clubViewStats`. The tape and powder buttons stay in the list. A club the scene does not hold is that list alone, with no `GearView` and no specs button. The strip keeps `spanGrades` under the drawing when the window has a row; a window with no row is the empty list and no `GearView`. The drawing is let go while a route covers the grade page, and drawn again when that route goes. The ball's drawer is unchanged, and it still opens `ClubScreen`. Setup's club is that same `ClubScreen`, which also has no stats drawer. `ClubGradeScreen` is still the page the column, a card and the strip push; it is not a `ClubScreen`.

**For P7**: the card of the one club opens this page. `profile-heading` is the club id, the first text in `profile-grade-list`, under the pinned drawing when the scene holds the club. The home is still `profile-you` and `profile-card-<club>`, with no blend mean. There is no `('club', 'open-stats')`.

**For P8**: Player's `profile-heading` is still only on the pushed player body. A club from the home is the pinned drawing over `profile-grade-list`. Setup still finishes on `BagScreen`.

**For P9**: `('club', 'open-stats')` and `('club', 'stats-drawer')` are gone on the profile club and on setup's `ClubScreen`. The specs button is `('club', 'open-specs')`, the face toggle is `('club', 'face-toggle')`, and the scan prompt is still at the foot of the specs drawer. The ball's `('ball', 'open-stats')` is unchanged. The grade body is `profile-grade-list`.

### P7 (2026-12-13)

The simulator walk reads the home. `profile-you` is Aaron and `profile-you-shots`, with no `profile-you-blend` on these six shots. The chips are gone. The bag list, the `Scrollable` inside `BagColumn`, is what reaches `profile-card-7i` and `profile-card-pw`; `profile-list` is the column above that list and does not scroll. The scene's `('gear', 'hand')` is up before that scroll, so the pin has taken its share. A card that has only just entered sits under the nav ball: the walk drags it clear of the bottom 160px, then taps. The card opens `profile-grade-list` with `profile-heading` `7i`, the numbers and the withheld grades, `('club', 'open-specs')`, and no `('club', 'open-stats')`. Tapping `profile-you` pushes the player body, where `profile-heading` is Player. `app/tool/sim_test.sh integration_test/profile_test.dart` exited 0.

**For P8**: `whole_flow_test.dart` visits Profile twice, and both still wait on `profile-heading` and scroll `profile-list`. The shot-correction visit (`rowFor('1')`) has to open `profile-card-7i` first: the shot row is in `profile-grade-list`, not on the home. The grades visit reads the home (`profile-you`, no blend mean, `profile-card-7i`), then the carry number on that same grade list, then Player by tapping `profile-you`. `pick-player` is gone. Scroll `BagColumn`'s list, and lift a card clear of the ball before tapping it. Setup still finishes on `BagScreen`.

### P8 (2026-12-14)

Resumed. The first attempt had already moved the Profile steps onto the home, the 7-iron card and the player body, and stopped because `whole_flow.sh` died on `ValueKey('library')`. That button stays off Record. `WholeFlowPhone` reports a camera, and `capture` answers `CameraLibrary` with the six copies `picks` already queued. The walk turns `capture-switch-launch_monitor` on and taps the shutter. The shutter stays disabled until the six are in; a review, if one opens, is saved first because it covers the tab. The last shot is `landed-<session>-6`, not a card on the record page. The reads are still `source: library`. Setup still finishes on `BagScreen`. The home is `profile-you` with no blend mean, the card opens `profile-grade-list`, and Player's `profile-heading` is on the body `profile-you` pushes, which is popped before Settings. `app/tool/whole_flow.sh` exited 0.

**For P9**: `gear_flow_test.dart` still taps `library`, then waits on `batch` and `libraryReady`, before the bag row. That button is gone, and `GearFlowPhone.cameraAvailable` is false, so the shutter is hidden. The six captures have to come in the same way: a camera, `capture-switch-launch_monitor` on, and `capture` returning `CameraLibrary` of `library`. `takePhoto` stays the tape camera. There is no `batch` key; the shutter's `onPressed` is the idle signal, and the shot on the record page is `landed-<session>-<swing>`.

### P9 (2026-12-14)

`gear_flow.sh` exited 0. Settings' bag row lands on Profile: `BagColumn` and its `GearView` under `profile-you`, no `Your bag`. Setup's picks still return to `BagScreen`, and the relaunch still pumps `BagScreen` directly. The club is `ClubGradeScreen`: specs drawer, `profile-grade-list` (heading `7i`, numbers, grades), no `('club', 'open-stats')`. The face toggle, the scan and the ball's stats drawer still run. The twelve captures come through the launch-monitor shutter (`CameraLibrary` of `library`); the tape prompt is still `takePhoto`. The shell has one capture session, so the monitor switch is turned off before the tape or the next shutter asks it again.

**For P10**: a pick from Profile's `('gear', 'find')` returns to Profile, and the column is findable while that route is still sliding off. Wait until `GearPickScreen` is gone before treating the bag as showing: during the pop a covering screen's `GearView` is still up. Scroll `BagColumn`'s list; the shell keeps every tab's list mounted. A pick that started on setup still returns to `BagScreen`.

### P10 (2026-12-14)

`app/tool/p46_walk.sh` exited 0. The two iron picks still start on setup and return to `BagScreen`, and those clubs still open `ClubScreen`. Done then opens the shell. The R9 is chosen from Profile's `('gear', 'find')`. The pick waits until `GearPickScreen` is gone, then Profile's bag: `BagColumn`, `profile-you`, the column's `GearView`, and no `Your bag`. The driver row opens `ClubGradeScreen`, specs drawer included.

**For P11**: setup is still the `BagScreen` this walk finishes on. Profile hosts the bag the driver comes back to, and that club is the drawn club over the grade body. The markdown count is unchanged: this phase did not track the plan.

### P11 (2026-12-14)

`tests/test_docs_truth.py` exited 0. ARCHITECTURE's screen paragraph says Profile hosts the bag and the cards, setup is the remaining `BagScreen`, and the club opened from Profile is the drawn club over the grade body with the specs drawer. Setup's `ClubScreen` is that drawing filling the screen, the same drawer. ROADMAP has an M52 row, done, 12/12, and a short section after M51. The board's `[[M52 - You and your clubs]]` is under Done.

The plan file is still untracked, so the markdown count stays at 107. The commit that first tracks this file moves `docs/README.md` in that same commit: 108 markdown documents, 89 in `docs/`, 24 in `plans/`.
