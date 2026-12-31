# Plan: M56 — App tutorials

**Tier: TARGET.** A plan, not a record of what was built. Verify every claim against code before acting on it. A phase finding that contradicts the plan wins. A decision (D-number) moves only with the user's word.

**Planned**: 2026-12-27, on the Mac, by interview. **Milestone**: M56. The board card is `M56 - App tutorials`. This file is the phase list. Where it and the ROADMAP disagree, **this file wins**.

**Work tree.** This milestone does not run in `/Users/aaron/repo/golf-coach`. P0 clones that repo's HEAD to `/Users/aaron/repo/M56`, checks out branch `M56`, and writes this plan there. Later phases run in `/Users/aaron/repo/M56` on branch `M56`. golf-coach stays free for other work, including M54 and M55.

**Level: L2.** App shell, a tutorials registry, a player, generated clips, and Simulator UI recordings. `ANALYSIS_VERSION`, `CAREER_VERSION`, `SCREEN_PARSER_VERSION`, `TAPE_READER_VERSION`, `POWDER_READER_VERSION`, `TOWEL_READER_VERSION`, and `MESH_VERSION` do not move. A phase that cannot pass without moving one stops and asks.

**How this runs.** One phase, then stop. Every time. P0–P35 ran one gate each. From P36 on, the phase does the work and commits; the real gates wait for P41. If the work grows a second outcome that could go green on its own, stop and split it in the findings instead of finishing both.
- 🪟 **any desk**: the plan, the docs, the clone.
- 🍎 **the Mac**: Flutter, the Simulator, clip generation, UI recordings. Every 🍎 phase starts with `. app/tool/env.sh` in `/Users/aaron/repo/M56`.
- Each finished phase commits only the files that phase touched, on branch `M56`.

## Status checklist

**Stop after every phase. Every time.** A phase is one session. When it is done:
1. tick its row here, in the same change as the phase;
2. append what it *found* under "Phase findings", and address anything a later phase must know to that phase by number ("**For P12**: …");
3. commit that phase's files on branch `M56`;
4. stop, and tell the user to start a fresh chat **in `/Users/aaron/repo/M56`** and run `/next-phase`.

| Phase | What | State |
|---|---|---|
| **P0** | 🪟 Clone, branch `M56`, this plan, the board card | ✅ Done *(2026-12-27)* |
| **P1** | 🪟 The tutorial table in Rust | ✅ Done *(2026-12-27)* |
| **P2** | 🍎 `list_tutorials` on the facade | ✅ Done *(2026-12-27)* |
| **P3** | 🍎 The phone remembers getting-started was seen | ✅ Done *(2026-12-27)* |
| **P4** | 🍎 Add `video_player` | ✅ Done *(2026-12-27)* |
| **P5** | 🍎 The full-screen player | ✅ Done *(2026-12-27)* |
| **P6** | 🍎 The Tutorials page | ✅ Done *(2026-12-27)* |
| **P7** | 🍎 Five greens on the ball | ✅ Done *(2026-12-27)* |
| **P8** | 🍎 Tutorials on the shell | ✅ Done *(2026-12-27)* |
| **P9** | 🍎 Setup shows the ball | ✅ Done *(2026-12-27)* |
| **P10** | 🍎 Other tabs wait for setup | ✅ Done *(2026-12-27)* |
| **P11** | 🍎 Getting-started on first launch | ✅ Done *(2026-12-27)* |
| **P12** | 🍎 The question-mark control | ✅ Done *(2026-12-27)* |
| **P13** | 🍎 Marks on Record and Improve | ✅ Done *(2026-12-27)* |
| **P14** | 🍎 Marks on setup | ✅ Done *(2026-12-27)* |
| **P15** | 🍎 Marks on Profile | ✅ Done *(2026-12-27)* |
| **P16** | 🍎 Marks on Settings | ✅ Done *(2026-12-27)* |
| **P17** | 🍎 The camera overlay mark | ✅ Done *(2026-12-27)* |
| **P18** | 🍎 A tutorial pauses the walk and the camera | ✅ Done *(2026-12-27)* |
| **P19** | 🍎 Look-test: the impact-tape clip | ✅ Done *(2026-12-27)* |
| **P20** | 🍎 Getting-started clip | ✅ Done *(2026-12-27)* |
| **P21** | 🍎 Setup name-and-hand clip | ✅ Done *(2026-12-27)* |
| **P22** | 🍎 Bag-ticks clip | ✅ Done *(2026-12-27)* |
| **P23** | 🍎 Launch-monitor clip | ✅ Done *(2026-12-27)* |
| **P24** | 🍎 Foot-powder clip | ✅ Done *(2026-12-27)* |
| **P25** | 🍎 Towel clip | ✅ Done *(2026-12-31)* |
| **P26** | 🍎 Low-point method clip | ✅ Done *(2026-12-31)* |
| **P27** | 🍎 Record-session clip | ✅ Done *(2026-12-31)* |
| **P28** | 🍎 Tempo clip | ✅ Done *(2026-12-31)* |
| **P29** | 🍎 Improve-ladder clip | ✅ Done *(2026-12-31)* |
| **P30** | 🍎 Skip-and-library clip | ✅ Done *(2026-12-31)* |
| **P31** | 🍎 The fixture golfer | ✅ Done *(2026-12-31)* |
| **P32** | 🍎 Profile-scoreboard UI clip | ✅ Done *(2026-12-31)* |
| **P33** | 🍎 Club-grades UI clip | ✅ Done *(2026-12-31)* |
| **P34** | 🍎 Bag, ball, and gear UI clip | ✅ Done *(2026-12-31)* |
| **P35** | 🍎 Settings UI clip | ✅ Done *(2026-12-31)* |
| **P36** | 🍎 Review steps on the capture clips | ✅ Done *(2026-12-31)* |
| **P37** | 🍎 Caption timestamps | ✅ Done *(2026-12-31)* |
| **P38** | 🍎 VoiceOver names and captions | ✅ Done *(2026-12-31)* |
| **P39** | 🍎 Simulator walk | ✅ Done *(2026-12-31)* |
| **P40** | 🪟 Docs | ✅ Done *(2026-12-31)* |
| **P41** | 🍎 Run the deferred gates | ✅ Done *(2026-12-31)* |
| **P42** | 🪟 Open the pull request | ✅ Done *(2026-12-31)* |

---

## The ask, in one paragraph

The app teaches itself. On the first launch of this build, a getting-started clip plays full screen: setup, then who and which club, captures on, the photos the prompts ask for, and the numbers on Profile. Skip or Close marks it seen on this phone. Setup then runs with the golf ball already up: Record, Improve, Profile, Tutorials, Settings. Until a golfer exists, those other tabs say setup is unfinished. A Tutorials tab lists every clip, getting-started first, then Captures, Record and Improve, Profile, Setup and Settings. A question mark sits next to the control it explains, including on the camera. Tapping it opens that clip full screen, looping, with Close, Replay, and a scrubber. Captions are drawn by the app and change as the action changes. Figure clips are rough blue-pencil drawings on dark: a generic right-handed adult, skeletal volumes, no finished contour, the same style for the club, tape, towel, powder, and phone. Clips with no person are Simulator recordings of the real UI, appearance as the Simulator has it, with a blue-pencil hand or arrow. Review steps live inside the capture clip as real UI. Existing capture prompts stay. The work happens in a clone at `/Users/aaron/repo/M56` on branch `M56`, so golf-coach can keep moving.

## Non-goals

- **Scan and fit, towel continuous mode, past clubs, and Appearance.** Left out of M56.
- **Perform.** On-course play stays the later iteration M50 named.
- **A left-handed drawing, or a mirrored clip.** Right-handed only.
- **Voiceover, music, and UI clicks on the clips.** Silent. Captions carry the words.
- **Replacing the capture prompts.** The tutorial is extra.
- **Merging M56 into golf-coach during the build.** Close opens a PR. Landing it is a later ask.
- **Working in `/Users/aaron/repo/golf-coach` after P0.** That folder keeps M54, M55, and anything else.
- **A version-key bump.**
- **Copying golf-coach's dirty working tree, `target/`, or `data/` into the clone.** P0 is a git clone of committed HEAD. The user asked for that on 2026-12-27 after the full copy filled the disk.

## Decisions

- **D1 — M56, branch `M56`, folder `M56`.** Milestone M56. Branch name `M56`. Clone folder `/Users/aaron/repo/M56`, next to `golf-coach`.
- **D2 — Parallel work tree.** P0 clones golf-coach HEAD (`7167c42` at planning, or whatever HEAD is when P0 runs). Then `git checkout -b M56`. Remotes: `origin` is the same remote golf-coach uses. **Changed 2026-12-27:** the user asked to git clone only, not to copy the dirty working tree.
- **D3 — Snapshot stays dirty.** P0 does not commit the clone except that later phases commit their own files. The plan file itself stays untracked until the first commit that tracks it.
- **D4 — Sixteen clips.** `getting_started`, `setup_golfer`, `setup_bag`, `launch_monitor`, `impact_tape`, `foot_powder`, `towel`, `low_point_method`, `record_session`, `tempo`, `improve_ladder`, `skip_library`, `profile_scoreboard`, `club_grades`, `bag_ball_gear`, `settings_export_golfers`.
- **D5 — Getting-started.** Plays once on the first launch of this build, even if the phone already has a golfer. Full screen, before setup. Skip or Close marks it seen. Stored on the phone, not per golfer. Replay from the Tutorials tab.
- **D6 — Tutorials tab.** Fifth page. Ball order: Record, Improve, Profile, Tutorials, Settings. The grouped list is D4's order, getting-started first.
- **D7 — Question marks.** Next to the control: capture switches, capture prompts, setup name and hand, bag ticks, Profile rows the clips cover, Settings rows the clips cover, and the camera overlay. VoiceOver names the mark for its item.
- **D8 — Player.** Full screen. Loop until Close. Close, Replay, and a scrubber. Captions overlaid by the app from the Rust table. Reduce Motion still plays the clip. Silent.
- **D9 — Figure style.** Blue pencil on dark, even when the app is Light. Rough figure drawing, skeletal wireframe, major volumes, no finished contour. Same style for props. Generic adult, no likeness, right-handed. Agent generates moving video. P19 is the look test: the agent picks the look and continues. The user may reject it later.
- **D10 — No-person clips.** Real Simulator UI, fixture golfer, appearance as the Simulator is set, blue-pencil hand or arrow. Review steps inside capture clips use this, not a figure.
- **D11 — Getting-started mix.** Figure drawing for setup and bay actions. Real UI plus pencil hand for tapping through the app.
- **D12 — Setup with the ball.** After getting-started, setup shows the shell and all five tabs. Record, Improve, Profile, and Settings say setup is unfinished and offer a way back to setup.
- **D13 — Walk and camera.** A question mark during a walk opens the tutorial over it. Closing returns to the same ask. On the camera, including towel recording, the camera pauses or stops, the tutorial plays, then the same ask returns.
- **D14 — Words in Rust.** Titles, group names, and caption sentences live in Rust. Dart plays them. Caption start times are a Rust table matched to each video.
- **D15 — Assets in git.** Clips, fixture, and caption tables are committed. This project's own drawings.
- **D16 — Plugin.** `video_player`, version pinned exact, the same rule as the other two dependencies. This is a knowing exception to M38's no-plugin rule, by the user's word.
- **D17 — Prompts stay.** Capture prompt sentences do not change.
- **D18 — Close is a PR.** From the M56 clone, branch `M56`, to `origin`. No merge into golf-coach in this milestone.
- **D19 — Existing prompts, marks, and the Tutorials tab all ship.** Question marks and the page, both.

## Calls

- **C1 — Plan path.** `/Users/aaron/repo/M56/docs/plans/m56-app-tutorials.md`. golf-coach does not get a copy.
- **C2 — Seen file.** `.app/tutorials.json` under the data root. Absent means getting-started has not been seen.
- **C3 — Clip files.** `app/assets/tutorials/<id>.mp4`. H.264, silent.
- **C4 — Five greens.** `GolfNav` is measured for four. P7 fits five. It does not replace the ball.
- **C5 — Camera mark.** Swift overlay draws the mark and tells Dart to open the same clip id.
- **C6 — Fixture.** A golfer and bag made for the recordings, not Aaron's shots.
- **C7 — Generated bindings stay generated.** No hand edit under `app/lib/src/rust/`.
- **C8 — Dart holds layout and no golf.** Rust hands it titles, captions, and times.

## Rules

- **Stop after every phase.** Update this checklist when the phase is done, and append a finding. Address anything a later phase must know to that phase by number.
- **Work in `/Users/aaron/repo/M56` after P0.** A phase that edits `/Users/aaron/repo/golf-coach` has left the milestone.
- **Python stays frozen.** No edit under `src/golf_coach/`.
- **The first commit that tracks this file** updates `docs/README.md`'s markdown count in that same commit. Until `git ls-files` lists this file, the count stays.
- **Capture prompts, tape stores, and powder stores stay.** A tutorials phase does not edit a reader.
- **This clone is committed HEAD.** A phase that needs M53 Profile or M54 towel reads golf-coach only to learn what landed, and stops if that work is not on this clone's branch.
- **P36–P40 do not run their old gates.** Each of those phases lands its files, ticks on the cheap Verify below, and leaves the real gate to P41. P36 still records on the Simulator, because that recording is the work. P39 writes the walk and does not run it.

## Verify

Rust gates name the package and the filter:

```bash
cargo test -p <crate> <filter>
```

Flutter gates run from `app/` in the M56 clone:

```bash
cd /Users/aaron/repo/M56/app && flutter test <files>
```

The camera gate:

```bash
cd /Users/aaron/repo/M56/app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build
```

A clip gate is a file that exists, is non-empty, and `ffprobe` reports a video stream and no audio stream.

**Deferred gates (user, 2026-12-31).** P36–P40 skip the commands above. Their Verify lines are cheap existence checks so the tick can land. P41 runs every deferred gate, on this Mac or on a cloud Mac. P42 does not open the pull request until P41 is ✅.

## Phases

### P0 — Clone, branch `M56`, this plan, the board card

**Goal**: `/Users/aaron/repo/M56` is a git clone of golf-coach HEAD, branch `M56` checked out, this plan written, and the board card in In progress.

**Read**: this plan. `.cursor/skills/next-phase/SKILL.md` *Obsidian board*. The card `App - Tutorials`.

**Files**: `/Users/aaron/repo/M56/` (clone). `docs/plans/m56-app-tutorials.md` inside it. The vault board and `cards/M56 - App tutorials.md`. golf-coach itself is not edited.

**Done when**:
- `/Users/aaron/repo/M56` exists and is a git clone.
- `git -C /Users/aaron/repo/M56 branch --show-current` prints `M56`.
- `origin` matches golf-coach's `origin`.
- The plan file is this plan, with the checklist above.
- The board has `[[M56 - App tutorials]]` under In progress, and `App - Tutorials` is gone from To-do.

**Verify**:
```bash
test "$(git -C /Users/aaron/repo/M56 branch --show-current)" = "M56" && test -f /Users/aaron/repo/M56/docs/plans/m56-app-tutorials.md && git -C /Users/aaron/repo/M56 remote get-url origin | grep -q 'golf-coach'
```

### P1 — The tutorial table in Rust

**Goal**: sixteen tutorial rows, ids, titles, groups, and clip file names, with no player yet.

**Read**: D4, D6, D14, C3. `crates/contracts/src/capture.rs` for the table style. P0 findings.

**Files**: `crates/contracts/src/tutorial.rs`, `crates/contracts/src/lib.rs`, `crates/contracts/tests/tutorial.rs`.

**Done when**: the table lists D4's sixteen ids in D6's order, each with a title, a group, and `<id>.mp4`. A test locks the ids and the order.

**Verify**: `cargo test -p contracts --test tutorial`

**User answer (2026-12-27):** The P1 verify named package `golf-contracts`, which cargo does not have. The crate is `contracts`. The user chose option 1: gate on `-p contracts`. Use `cargo test -p contracts --test tutorial`. The table was already in the tree when this was asked, and that command had passed (2 tests). The user then asked to correct later gates the same way: P2 uses `-p app`, P3 uses `-p storage`, and P37 uses `-p contracts`.

### P2 — `list_tutorials` on the facade

**Goal**: the phone can read the table.

**Read**: P1 findings. `crates/app/src/api/capture.rs` `list_captures`. C7.

**Files**: `crates/app/src/api/tutorial.rs`, `crates/app/src/api/mod.rs`, generated bindings, `app/lib/src/core/core_api.dart`.

**Done when**: `list_tutorials` returns the sixteen rows. Dart holds no second list of titles.

**Verify**: `cargo test -p app tutorial && cd /Users/aaron/repo/M56/app && flutter test test/tutorials_list_test.dart`

**User answer (2026-12-27):** Gate on the real crate name, the same way as P1. The crate is `app`, not `golf-app`.

### P3 — The phone remembers getting-started was seen

**Goal**: C2's file. Absent means unseen. A write marks seen. A relaunch stays seen.

**Read**: D5, C2. `crates/storage/src/low_point_pref.rs` for a phone-level preference.

**Files**: `crates/storage/src/tutorial_pref.rs`, storage tests, facade, bindings.

**Done when**: unseen, then seen, survives a second read. A missing file is unseen.

**Verify**: `cargo test -p storage --test tutorial_pref`

**User answer (2026-12-27):** Gate on the real crate name, the same way as P1. The crate is `storage`, not `golf-storage`.

### P4 — Add `video_player`

**Goal**: the plugin is a pinned dependency and the iOS build still succeeds.

**Read**: D16. `app/pubspec.yaml`.

**Files**: `app/pubspec.yaml`, `app/pubspec.lock`, iOS project files the plugin needs.

**Done when**: `video_player` is pinned exact. The Runner scheme builds.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter pub get && cd ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`

### P5 — The full-screen player

**Goal**: one clip, looping, Close, Replay, scrubber, caption overlay. Reduce Motion still plays.

**Read**: D8. P2, P4 findings.

**Files**: `app/lib/src/widgets/tutorial_player.dart`, `app/test/tutorial_player_test.dart`.

**Done when**: a widget test opens a fake clip, sees the caption, finds Close, Replay, and the scrubber. Captions come from the row, not from Dart literals about golf.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/tutorial_player_test.dart`

### P6 — The Tutorials page

**Goal**: grouped list, getting-started first, a tap opens the player.

**Read**: D6. P2, P5 findings.

**Files**: `app/lib/src/screens/tutorials_screen.dart`, `app/test/tutorials_screen_test.dart`.

**Done when**: the four groups and getting-started render from `list_tutorials`. A tap opens the player on that id.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/tutorials_screen_test.dart`

### P7 — Five greens on the ball

**Goal**: `GolfNav` lays out five named greens.

**Read**: C4. `app/lib/src/ui/golf_nav.dart` (the four-page measurement). `app/test` golf nav tests.

**Files**: `app/lib/src/ui/golf_nav.dart`, the nav test.

**Done when**: five labels fit, each green is tappable, VoiceOver still hears the page names. Four-page tests still pass or are updated for five.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/golf_nav_test.dart`

### P8 — Tutorials on the shell

**Goal**: the fifth tab is Tutorials, in D6's order.

**Read**: D6. `app/lib/src/ui/shell.dart`. P6, P7 findings.

**Files**: `app/lib/src/ui/shell.dart`, shell tests.

**Done when**: `ShellTab` includes Tutorials between Profile and Settings. The ball shows five names. Choosing Tutorials shows the page from P6.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/shell_test.dart`

### P9 — Setup shows the ball

**Goal**: after getting-started, setup is no longer a lone screen. The shell is up, Tutorials works.

**Read**: D12. `app/lib/main.dart` `Stage.golfer`. P8 findings.

**Files**: `app/lib/main.dart`, `app/lib/src/ui/shell.dart`, setup tests.

**Done when**: with no golfer, the ball is visible and Tutorials opens. Setup's name-and-hand screen is still reachable.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/setup_shell_test.dart`

### P10 — Other tabs wait for setup

**Goal**: Record, Improve, Profile, and Settings, with no golfer, say setup is unfinished and offer a way back.

**Read**: D12. P9 findings.

**Files**: shell or a small unfinished-setup pane, tests.

**Done when**: each of those four tabs shows the unfinished sentence and a control that returns to setup. Tutorials does not.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/setup_tabs_test.dart`

### P11 — Getting-started on first launch

**Goal**: unseen phone plays `getting_started` full screen. Skip or Close writes C2 and continues to setup. A later launch does not auto-play.

**Read**: D5, D11. P3, P5, P9 findings.

**Files**: `app/lib/main.dart` or the shell, `app/test/getting_started_test.dart`.

**Done when**: first launch shows the player. Skip writes seen. Second launch opens setup or the shell with no auto-play. The Tutorials tab can still play it.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/getting_started_test.dart`

### P12 — The question-mark control

**Goal**: one widget, 56-point target, opens the player for a tutorial id, VoiceOver label passed in.

**Read**: D7. `app/lib/src/ui/theme.dart` `touchTarget`.

**Files**: `app/lib/src/widgets/tutorial_mark.dart`, `app/test/tutorial_mark_test.dart`.

**Done when**: tap opens the player. The semantics label is the one the parent passed.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/tutorial_mark_test.dart`

### P13 — Marks on Record and Improve

**Goal**: marks on Launch monitor, Impact tape, Low point, the method control, tempo, and the capture prompt.

**Read**: D7, D17. `CaptureSwitches`. P12 findings. P0 findings: this clone may still say Foot powder, not Low point.

**Files**: `record_screen.dart`, `improve_screen.dart`, their tests.

**Done when**: each named control that exists on this clone has a mark keyed by tutorial id. Existing prompt sentences are unchanged. Switch toggles still work.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/record_test.dart test/improve_test.dart`

### P14 — Marks on setup

**Goal**: marks on who-is-swinging and bag ticks.

**Read**: D7. `setup_screen.dart`, `bag_screen.dart`. P12 findings.

**Files**: those screens and tests.

**Done when**: setup golfer and bag each have a mark. Creating a golfer still works.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/setup_test.dart`

### P15 — Marks on Profile

**Goal**: marks on the scoreboard, a club's grades, and bag/ball/gear.

**Read**: D7. `profile_screen.dart`. P12 findings. P0 findings: this clone may still be M52 Profile.

**Files**: Profile screens and tests.

**Done when**: those three marks open `profile_scoreboard`, `club_grades`, and `bag_ball_gear`. If the scoreboard is not on this clone, the phase stops and asks.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/profile_test.dart`

**User answer (2026-12-27):** M53 finished. Its plan in `/Users/aaron/repo/golf-coach/docs/plans/m53-profile-scoreboard.md` is fully ticked, P0–P14 on 2026-12-16, and the scoreboard is in that working tree. The work was never committed: golf-coach `HEAD` is still `7167c42` (*Close M49, M51, and M52.*), and this clone was made from that commit, so Profile here is still M52. The user chose option 1: bring golf-coach's uncommitted M53 Profile onto branch `M56`, then mark the scoreboard. Copy only M53's Profile work from `/Users/aaron/repo/golf-coach`. Do not copy golf-coach's whole dirty tree, and do not bring M54 towel work. Do not edit golf-coach. After the scoreboard is on this clone, put the three marks on it.

### P16 — Marks on Settings

**Goal**: marks on export and golfers.

**Read**: D7. `settings_screen.dart`. P12 findings.

**Files**: Settings and tests.

**Done when**: those marks open `settings_export_golfers`. Export still works.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/settings_test.dart`

### P17 — The camera overlay mark

**Goal**: the Swift camera overlay shows the mark and tells Dart to open the current capture's clip.

**Read**: C5, D7. `app/ios/Runner/PhotoSource.swift`. P12 findings.

**Files**: `PhotoSource.swift`, `PhoneChannel.swift`, Dart camera host, tests.

**Done when**: the overlay mark is present. A tap opens the same clip as the switch. The camera gate builds.

**Verify**: `cd /Users/aaron/repo/M56/app/ios && xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build`

### P18 — A tutorial pauses the walk and the camera

**Goal**: D13. Opening a tutorial during a walk or towel recording pauses, then returns to the same ask.

**Read**: D13. `capture_walk.dart`. P17 findings. P0 findings: towel recording may not exist on this clone.

**Files**: walk, camera host, tests.

**Done when**: a test opens a mark mid-walk, closes the player, and the same ask is still current. Camera pause is covered by the walk test or a channel fake. If towel recording is absent, pause the still-photo walk and leave towel pause for when that capture exists.

**Verify**: `cd /Users/aaron/repo/M56/app && flutter test test/tutorial_pause_test.dart`

### P19 — Look-test: the impact-tape clip

**Goal**: `impact_tape.mp4` exists in D9's style: figure places STRIKEPRO tape, then the club is photographed. Agent picks the look and continues.

**Read**: D9, D4. Impact tape prompt in `crates/contracts/src/capture.rs`.

**Files**: `app/assets/tutorials/impact_tape.mp4`, `app/pubspec.yaml` assets.

**Done when**: the file is committed, silent, blue pencil on dark, figure and club and tape readable as rough volumes. The player from P5 can open it.

**Verify**: `test -s /Users/aaron/repo/M56/app/assets/tutorials/impact_tape.mp4 && ffprobe -v error -select_streams v:0 -show_entries stream=codec_type -of csv=p=0 /Users/aaron/repo/M56/app/assets/tutorials/impact_tape.mp4 | grep -q video && ! ffprobe -v error -select_streams a:0 -show_entries stream=codec_type -of csv=p=0 /Users/aaron/repo/M56/app/assets/tutorials/impact_tape.mp4 | grep -q audio`

### P20 — Getting-started clip

**Goal**: `getting_started.mp4`, D11 mix, as long as the steps need.

**Read**: D5, D11. P19 findings for the look.

**Files**: `app/assets/tutorials/getting_started.mp4`.

**Done when**: the clip gate passes. The clip shows setup, then the session loop.

**Verify**: the clip gate on `getting_started.mp4`.

### P21 — Setup name-and-hand clip

**Goal**: `setup_golfer.mp4`.

**Read**: P19 findings. `setup_screen.dart`.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `setup_golfer.mp4`.

### P22 — Bag-ticks clip

**Goal**: `setup_bag.mp4`.

**Read**: P19 findings. Bag setup screen.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `setup_bag.mp4`.

### P23 — Launch-monitor clip

**Goal**: `launch_monitor.mp4`. Figure photographs the monitor, tiles filling the frame.

**Read**: P19 findings. Launch monitor prompt.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `launch_monitor.mp4`.

### P24 — Foot-powder clip

**Goal**: `foot_powder.mp4`. Line, ball, photo from address.

**Read**: P19 findings. Foot powder prompt.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `foot_powder.mp4`.

### P25 — Towel clip

**Goal**: `towel.mp4`. Towel behind the ball, phone on the toe side.

**Read**: P19 findings. P0 findings: towel may not be on this clone. If the towel capture is absent, stop and ask.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `towel.mp4`.

**User answer (2026-12-31):** Towel capture is still absent on this clone. Captures here are Launch monitor, Impact tape, and Foot powder. golf-coach has uncommitted M54 towel work; that plan is not fully ticked (P0–P21 done, P22 started, P23–P24 open). The user chose option 1: skip P25 until M54 is on this clone. Do not draw `towel.mp4`. Do not bring M54 onto branch `M56`. Do not edit golf-coach. P36 already allows tape and powder only if towel is absent. Record the skip in the findings so later phases know `towel.mp4` is not on this clone, then tick this row.

### P26 — Low-point method clip

**Goal**: `low_point_method.mp4`. Choosing foot powder or towel.

**Read**: P19 findings. Low point switch. P0 findings: the method control may not be on this clone. If it is absent, stop and ask.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `low_point_method.mp4`.

**User answer (2026-12-31):** The Low point method control is still absent on this clone. Captures here are Launch monitor, Impact tape, and Foot powder. golf-coach `HEAD` is now `9013ef8` (*Close the club list, M53, and M54*). This clone is still `7167c42` plus M56 and the copied M53 Profile. The user chose option 2: bring golf-coach's closed M54 onto branch `M56`, then draw the clip. Do not edit golf-coach. P25 was already skipped: `towel.mp4` was not drawn. This answer does not reopen P25.

### P27 — Record-session clip

**Goal**: `record_session.mp4`. Who, club, switches, shutter.

**Read**: P19 findings. Record screen.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `record_session.mp4`.

### P28 — Tempo clip

**Goal**: `tempo.mp4`.

**Read**: P19 findings. Record tempo bar.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `tempo.mp4`.

### P29 — Improve-ladder clip

**Goal**: `improve_ladder.mp4`.

**Read**: P19 findings. Improve screen.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `improve_ladder.mp4`.

### P30 — Skip-and-library clip

**Goal**: `skip_library.mp4`.

**Read**: P19 findings. Camera skip and library.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `skip_library.mp4`.

### P31 — The fixture golfer

**Goal**: C6 fixture on disk, committed, enough for the UI recordings.

**Read**: C6, D10, D15.

**Files**: fixture under `app/assets/tutorials/fixture/` or a test root the recorder uses.

**Done when**: a Simulator launch can show Profile and Settings for that fixture.

**Verify**: `test -d /Users/aaron/repo/M56/app/assets/tutorials/fixture`

### P32 — Profile-scoreboard UI clip

**Goal**: `profile_scoreboard.mp4`, real UI, blue pencil hand.

**Read**: D10. P31 findings. P0 findings: scoreboard may not be on this clone. If Profile is still M52, stop and ask.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `profile_scoreboard.mp4`.

### P33 — Club-grades UI clip

**Goal**: `club_grades.mp4`.

**Read**: D10. P31 findings.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `club_grades.mp4`.

### P34 — Bag, ball, and gear UI clip

**Goal**: `bag_ball_gear.mp4`.

**Read**: D10. P31 findings.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `bag_ball_gear.mp4`.

**User answer (2026-12-31):** P34 cannot show Profile’s 3D bag on iPhone 17 with C6’s four-club fixture. The four club lines, hand, ball, and bag row all fit, so `maxScrollExtent` stays 0 and `profile-bag-section` never mounts. The user chose option 1: use a scratch-only fuller bag for this recording so Profile scrolls. Keep committed C6 as-is. Do not change BagColumn. Do not reverse M53’s 2026-12-16 decision that the bag waits until the home scrolls.

### P35 — Settings UI clip

**Goal**: `settings_export_golfers.mp4`.

**Read**: D10. P31 findings.

**Files**: that mp4.

**Done when**: the clip gate passes.

**Verify**: the clip gate on `settings_export_golfers.mp4`.

### P36 — Review steps on the capture clips

**Goal**: tape, powder, and towel review UI steps appended to those capture clips, D10 style.

**Read**: D10. P19, P24, P25 findings.

**Files**: the three capture mp4s.

**Done when**: the review steps are appended to the capture clips. Each edited clip is longer than the P19/P24/P25 finding recorded. If towel is absent, do tape and powder only and record that. The clip gates wait for P41.

**Verify**: `test -s /Users/aaron/repo/M56/app/assets/tutorials/impact_tape.mp4 && test -s /Users/aaron/repo/M56/app/assets/tutorials/foot_powder.mp4`

### P37 — Caption timestamps

**Goal**: every clip has a Rust caption table whose start times fall inside that clip's duration.

**Read**: D8, D14. P19–P36 findings.

**Files**: `crates/contracts/src/tutorial.rs`, tests.

**Done when**: sixteen tables, each caption non-empty, times strictly increasing, last time less than duration. The player shows the caption for the current time. The cargo and Flutter gates wait for P41.

**Verify**: `test -f /Users/aaron/repo/M56/crates/contracts/src/tutorial.rs && test -f /Users/aaron/repo/M56/app/test/tutorial_player_test.dart`

**User answer (2026-12-27):** Gate on the real crate name, the same way as P1. The crate is `contracts`, not `golf-contracts`.

### P38 — VoiceOver names and captions

**Goal**: D7 and D8. Marks named, player reads the current caption.

**Read**: D7. P12, P5 findings.

**Files**: mark, player, tests.

**Done when**: the mark labels and the live caption semantics are in the widgets and their tests. The Flutter gate waits for P41.

**Verify**: `test -f /Users/aaron/repo/M56/app/test/tutorial_mark_test.dart && test -f /Users/aaron/repo/M56/app/test/tutorial_player_test.dart`

### P39 — Simulator walk

**Goal**: one walk opens Tutorials, plays a clip, opens a question mark, closes, and returns.

**Read**: D6, D7. P8, P13 findings. `app/tool/sim_test.sh`.

**Files**: `app/integration_test/tutorials_walk_test.dart`, a walk script if the others have one.

**Done when**: the walk test and any walk script are in the tree. Do not run the walk in this phase. The Simulator gate waits for P41.

**Verify**: `test -f /Users/aaron/repo/M56/app/integration_test/tutorials_walk_test.dart`

### P40 — Docs

**Goal**: ARCHITECTURE names the Tutorials tab, the marks, and the player. ROADMAP has an M56 row. The markdown count includes this plan.

**Read**: `docs/ARCHITECTURE.md` screens paragraph. `ROADMAP.md` status table. `docs/README.md` count. `tests/test_docs_truth.py`.

**Files**: those docs.

**Done when**: ARCHITECTURE, ROADMAP, and the markdown count are updated. The M56 row points at this plan. The docs-truth test waits for P41.

**Verify**: `test -f /Users/aaron/repo/M56/docs/ARCHITECTURE.md && test -f /Users/aaron/repo/M56/ROADMAP.md`

### P41 — Run the deferred gates

**Goal**: every gate P36–P40 skipped. Run them on this Mac, or on a cloud Mac if the user has moved the work there.

**Read**: the Verify section. P36–P40 findings. P25 finding: towel was skipped, so P36's towel clip gate is omitted.

**Files**: none, unless a gate fails and the fix belongs in the tree.

**Done when**: every command below exits 0. If towel is still absent, skip `towel.mp4`.

**Verify**:
```bash
# P36 clip gates
python3 - <<'PY'
import json, subprocess, sys
clips = [
    "impact_tape.mp4",
    "foot_powder.mp4",
]
for name in clips:
    path = f"/Users/aaron/repo/M56/app/assets/tutorials/{name}"
    out = subprocess.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", path])
    streams = json.loads(out)["streams"]
    kinds = {s.get("codec_type") for s in streams}
    if "video" not in kinds or "audio" in kinds:
        sys.exit(f"{name}: need video and no audio, got {kinds}")
PY
# P37
cd /Users/aaron/repo/M56 && cargo test -p contracts --test tutorial && cd /Users/aaron/repo/M56/app && flutter test test/tutorial_player_test.dart
# P38
cd /Users/aaron/repo/M56/app && flutter test test/tutorial_mark_test.dart test/tutorial_player_test.dart
# P39
cd /Users/aaron/repo/M56/app && flutter test integration_test/tutorials_walk_test.dart
# P40
cd /Users/aaron/repo/M56 && .venv/bin/python -m pytest tests/test_docs_truth.py -q
```

### P42 — Open the pull request

**Goal**: D18. Push branch `M56` and open a PR to origin.

**Read**: D18. The user rule on creating pull requests.

**Files**: none in the tree, unless the PR body needs a note.

**Done when**: `origin` has branch `M56`, and a PR from `M56` is open. The reply includes the PR URL.

**Verify**: `git -C /Users/aaron/repo/M56 status -sb | grep -q 'M56' && gh pr view --json url -q .url`

## Phase findings

### P0 (2026-12-27)

The git clone of `/Users/aaron/repo/golf-coach` into `/Users/aaron/repo/M56` finished in about 30 seconds. The long wait was a full working-tree copy: golf-coach is 54 GB, of which `target/` is 39 GB and `app/` is 14 GB. That copy filled the disk to 16 GB free. The user then asked to git clone only. The 54 GB tree was removed, a clean clone was made, branch `M56` was created, and `origin` was set to `git@github.com:MildTreeRat/golf-coach.git`. The clone is 197 MB. HEAD is `7167c42` (`Close M49, M51, and M52.`).

**For P1**: this clone does not contain golf-coach's uncommitted M53 Profile scoreboard or M54 towel work. `docs/plans/m54-towel-low-point.md` is absent. Capture labels on this HEAD are Launch monitor, Impact tape, Foot powder. Profile is M52. Later phases that name towel, Low point, or the scoreboard must check the clone first and stop if that surface is missing.

**For P13, P15, P18, P25, P26, P32, P36**: read this finding before editing those surfaces.

The board card `App - Tutorials` was replaced by `M56 - App tutorials` under In progress. The plan file is untracked. golf-coach was not edited.

### P1 (2026-12-27)

Resumed. The 12:37 attempt had already written the table; this session kept it. `contracts::tutorial::TUTORIALS` is D4's sixteen ids in D6's order, getting-started first. Each row is `Tutorial { id: TutorialId, title, group: TutorialGroup, clip }`. `TutorialId::as_str` is the stable id and the clip stem. `clip` is `<id>.mp4` (C3). Group headings, which Dart shows (D14): `Getting started`, `Captures`, `Record and Improve`, `Profile`, `Setup and Settings`. Titles: Getting started; Who is swinging; Your bag; Launch monitor; Impact tape; Foot powder; Towel; Low-point method; Record a session; Tempo; Improve ladder; Skip and library; Scoreboard; Club grades; Bag, ball, and gear; Export and golfers. No serde, no player, no captions. The three capture titles match this clone's labels (P0). `towel` and `low_point_method` are rows even though those surfaces are absent here. `cargo test -p contracts --test tutorial` passed (2 tests). The plan file stays untracked (D3).

**For P2**: return this slice in order. The wire id is `TutorialId::as_str`. The file name is `Tutorial.clip`. Titles and group headings come from the row, not from Dart (C8, D14). Gate on `-p app`.

**For P6**: `TUTORIALS` is D4's order, so `setup_golfer` and `setup_bag` sit before the captures, and `settings_export_golfers` sits after Profile. Walking consecutive same-group rows would split Setup and Settings. Group by `TutorialGroup`. Heading order: Getting started, Captures, Record and Improve, Profile, Setup and Settings.

**For P13**: capture titles on this clone are Launch monitor, Impact tape, Foot powder. `towel` and `low_point_method` are in the table; P0 still applies before editing those surfaces.

**For P15, P25, P26, P32**: the table already names `profile_scoreboard`, `towel`, and `low_point_method`. Read P0 before editing those surfaces.

**For P37**: caption sentences and start times are not on the row yet. They land in this module once each clip exists. Gate on `-p contracts`.

### P2 (2026-12-27)

`app::api::tutorial::list_tutorials` returns `TUTORIALS` in slice order as `TutorialView { id, title, group, clip }`. The wire id is `TutorialId::as_str`. `group` is `TutorialGroup::as_str`, the heading Dart shows. `clip` is `<id>.mp4`. Dart is `listTutorials()` in `app/lib/src/rust/third_party/app/api/tutorial.dart`, wrapped on `GolfCore` as `listTutorials`. `FakeCore` answers the same sixteen rows so later widget tests compile. No screen calls it yet. `cargo test -p app tutorial` passed (1 test). `codegen_check.sh` settled: 73 functions bound. `flutter test test/tutorials_list_test.dart` passed: sixteen rows through real Rust, and `lib/` outside the generated bindings holds no second list of the clip names or of the titles that are not already screen copy (`Who is swinging`, `Your bag`, `Launch monitor`, `Tempo`). The plan file stays untracked (D3).

**For P3**: P3's Files line names the facade and the bindings. A change to `crates/app/src/api/` regenerates with `app/tool/codegen_check.sh`. Gate on `-p storage`.

**For P5**: captions are not on `TutorialView` yet (P37). The player can take a row's `id`, `title`, and `clip`. Asset path is `assets/tutorials/` plus `clip` once P19 adds the files.

**For P6**: call `listTutorials`. Group by `TutorialView.group`, not by walking consecutive rows (P1). Heading strings are the five P1 named. Titles come from the row.

**For P11, P12**: the wire id a mark or the first-launch player opens is `TutorialView.id`.

### P3 (2026-12-27)

C2's file is `storage::tutorial_pref`: `<data root>/.app/tutorials.json`, one file for the phone, no player id (D5). Absent means unseen, and a read of nothing does not create the file. `getting_started_seen: true` is what Skip or Close writes; a second read of the same root stays seen. A file that names anything else, a player id among them, is `StoreError::Unreadable` and the bytes stay. This clone has no `low_point_pref.rs`; that module was read from golf-coach (M54 P5) for the phone-level `.app/` pattern, and golf-coach was not edited. The facade is `getting_started_seen(root)` and `mark_getting_started_seen(root)` on `app::api::tutorial`. Dart is `gettingStartedSeen` and `markGettingStartedSeen` on `GolfCore`. `FakeCore` starts unseen (`gettingStartedSeenStored = false`). `cargo test -p storage --test tutorial_pref` passed (4 tests). `cargo test -p app tutorial` passed (2 tests). `codegen_check.sh` settled: 75 functions bound. The plan file stays untracked (D3).

**For P11**: call `gettingStartedSeen` before auto-play. Unseen is `false`. Skip or Close calls `markGettingStartedSeen`. A later launch that reads `true` does not auto-play. A refused file is a `Refusal`, not unseen: do not guess, and do not rewrite until Skip or Close. `FakeCore.gettingStartedSeenStored` is the fake's memory.

**For P5, P6**: no player and no Tutorials page yet. The seen flag is independent of `listTutorials`.

### P4 (2026-12-27)

`video_player` is pinned exact at `2.14.1` in `app/pubspec.yaml`, the same rule as `flutter_rust_bridge` and `flutter_rust_bridge_hooks`. `pubspec.lock` records that version as a direct main dependency. Transitive packages that landed with it: `video_player_avfoundation` 2.12.6 (iOS), `video_player_android` 2.13.0, `video_player_web` 2.4.0, `video_player_platform_interface` 6.9.0, plus `plugin_platform_interface`, `html`, `csslib`, and `flutter_web_plugins`. This clone already builds iOS plugins through Swift Package Manager (`FlutterGeneratedPluginSwiftPackage` in `Runner.xcodeproj`); `flutter pub get` regenerated the git-ignored registrant and the ephemeral package, and no tracked file under `app/ios/` changed. `GeneratedPluginRegistrant` now registers `VideoPlayerPlugin` beside `IntegrationTestPlugin`. `AppDelegate` still registers that registrant on the implicit engine. The pubspec comment names D16 as the knowing exception to M38 rule 10. `flutter pub get` and `xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` both exited 0. The plan file stays untracked (D3).

**For P5**: import `package:video_player/video_player.dart`. The iOS implementation is `video_player_avfoundation` 2.12.6. Widget tests have no platform plugin: set `VideoPlayerPlatform.instance` to a fake, or the test fails looking for the channel. Asset path is still `assets/tutorials/` plus `clip` once P19 adds the files (P2). No player widget landed in this phase.

**For P17**: the registrant now lists `video_player` as well as `integration_test`. `AppDelegate.swift` still says `integration_test` is the only plugin; that comment is stale and was outside this phase's Files line. The camera gate is the same xcodebuild command this phase ran.

### P5 (2026-12-27)

`TutorialPlayer` in `app/lib/src/widgets/tutorial_player.dart` plays one row full screen: `VideoPlayerController.asset` of `assets/tutorials/` plus the row's `clip`, volume 0, looping, Close, Replay, and a scrubbable `VideoProgressIndicator`. Captions are a caller-passed `List<TutorialCaption>` (`start`, `text`); `captionAt` picks the last start at or before the playhead. `openTutorialPlayer` pushes the player as a fullscreen dialog and completes when Close pops it. Reduce Motion still plays: neither `disableAnimations` nor `reduceMotion` is read. A missing clip leaves Close on screen. `pubspec.yaml` still does not list `assets/tutorials/` (P19). Captions are not on `TutorialView` yet (P37). `flutter test test/tutorial_player_test.dart` passed (7 tests): a fake clip, the caption from the row, Close, Replay, the scrubber, Replay seeks and plays, Close pops, both Reduce Motion flags still play, and the player source holds no golf caption, title, or clip name. Widget tests set `VideoPlayerPlatform.instance` to a fake; `pumpAndSettle` waits forever on the plugin's 100 ms position timer, so the tests `pump`. The plan file stays untracked (D3).

**For P6**: call `openTutorialPlayer` with the tapped `TutorialView`. Pass captions when you have them; an empty list draws no overlay. Group the page by `TutorialView.group` (P1). Tests that pump the player need the fake platform from `tutorial_player_test.dart`.

**For P11**: getting-started opens with `openTutorialPlayer`. Close pops; this phase does not write C2. Skip or Close marking seen is P11's. Pass the getting-started row from `listTutorials`.

**For P12**: a mark opens the same `openTutorialPlayer` for its tutorial id's row.

**For P18**: Close pops the player. Pausing the walk or the camera, and returning to the same ask, is this later phase.

**For P19**: the player already opens `assets/tutorials/` plus `clip`. Add the directory to `pubspec.yaml` assets when the first mp4 lands. The clip is silent; the player sets volume 0 as well.

**For P37**: put caption sentences and start times on the Rust table, then pass them as `TutorialCaption`s. The player already shows the caption for the current time. Gate includes `flutter test test/tutorial_player_test.dart`.

**For P38**: the caption is keyed `tutorial-caption`. Live caption semantics land in that phase. The mark labels are P12.

### P6 (2026-12-27)

`TutorialsScreen` in `app/lib/src/screens/tutorials_screen.dart` lists `listTutorials` under five headings. `groupTutorials` buckets by `TutorialView.group`. The first heading is the first row's group. The rest follow the last index at which each group appears, which on this table is Captures, Record and Improve, Profile, Setup and Settings. First-seen would put Setup second (P1). Titles and headings are the rows'; the page title `Tutorials` is layout copy. A tap calls `openTutorialPlayer` with that row and no captions (P5, P37). The screen returns a `ListView` and needs a `Material` ancestor, the same as Settings. It is not on the shell yet (P8). `flutter test test/tutorials_screen_test.dart` passed (4 tests): the five headings and sixteen titles from the fake's rows, a tap opening the player on `impact_tape`, Setup and Settings holding `setup_golfer`, `setup_bag`, and `settings_export_golfers` together, and the page source holding no title, heading, or clip name. Tests wrap the page in a `Scaffold` and set `VideoPlayerPlatform.instance` to a fake. The plan file stays untracked (D3).

**For P7**: this phase did not touch `GolfNav`. Five greens are still yours.

**For P8**: put `TutorialsScreen(core: model.core)` on the shell. The page already lists and opens the player. `ShellTab` still has four values. The ball still has four greens until P7.

**For P11**: the Tutorials page can already replay getting-started. Auto-play on first launch is still yours. Close on the player does not write C2.

**For P37**: the page passes no captions. When they land on the row, pass them through `openTutorialPlayer`.

**For P39**: the list is keyed `tutorials-list`; a row is `tutorial-row-<id>`; a heading is `tutorial-heading-<group>`.

### P7 (2026-12-27)

`GolfNav` already spaced greens by `pages.length`, so five needed a measurement, not a new layout. At 320 pt the five share 62.4 pt, each green is 60.4 across (still a 56 pt target), and the outer cups sit 70.9 pt above the ball, clear of its target. A sixth green at that width would be 50 pt across, under the target. The ball is unchanged (C4). Four-page tests still pass. Five-page tests cover D6's names (`Record`, `Improve`, `Profile`, `Tutorials`, `Settings`): left to right, VoiceOver labels, a tap on each green, overflow and touch targets at 320, 375, and 430, and flags at twice the text size. `flutter test test/golf_nav_test.dart` passed (20 tests). The shell still has four tabs. The plan file stays untracked (D3).

**For P8**: pass five labels to `GolfNav` in D6's order. The widget already lays them out. `ShellTab` still has four values, and `app_test.dart` still expects four pages.

### P8 (2026-12-27)

`ShellTab` is D6's five: Record, Improve, Profile, Tutorials, Settings. `GolfNav` takes those labels from the enum, so the ball shows five names. Choosing Tutorials mounts P6's `TutorialsScreen(core: model.core)` in the `IndexedStack`. Settings is index 4; Profile is still 2, so the strip and Settings' bag row still select it. `test/shell_test.dart` is the gate this phase named; `app_test.dart` now expects five pages and Settings at 4. `flutter test test/shell_test.dart` passed (3 tests). `app_test.dart` and `golf_nav_test.dart` still pass. Setup is still a lone screen: `main.dart` mounts `Shell` only at `Stage.ready`. The plan file stays untracked (D3).

**For P9**: the shell already has five tabs and Tutorials opens. With no golfer, `Stage.golfer` still shows `SetupScreen` alone. Put the shell up there, and keep setup's name-and-hand reachable.

**For P10**: Tutorials is a real page on the shell. The unfinished-setup pane is for Record, Improve, Profile, and Settings, not Tutorials.

**For P11**: the Tutorials tab can replay getting-started once the shell is up. Auto-play on first launch is still yours. Close on the player does not write C2.

**For P39**: `goTo(tester, 'Tutorials')` is how a test reaches the page. The list is still keyed `tutorials-list` (P6).

### P9 (2026-12-27)

`Stage.golfer` and `Stage.bag` now mount `Shell`, the same as `Stage.ready`. With no golfer the ball is up, the five names are on it, and the name-and-hand screen is the page shown. Choosing a green hides that page so the tab can open; Tutorials is P6's list. Continue still opens the bag, and the bag still shows the ball; Done still opens the tabs on Record. After a green during setup there is no way back to setup yet: that control is P10's, on Record, Improve, Profile, and Settings. Those four tabs still mount their real screens if chosen with no golfer. `flutter test test/setup_shell_test.dart` passed (3 tests). `setup_test.dart` now expects the ball on a first launch with no golfer, and still passes. The plan file stays untracked (D3).

**For P10**: the shell is already up at `Stage.golfer` and `Stage.bag`. `_showingSetup` is true until a green is chosen. Put the unfinished sentence and the way back on Record, Improve, Profile, and Settings. Tutorials stays the real page. The way back should set `_showingSetup` again so name-and-hand (or the bag) returns.

**For P11**: first launch with no golfer now opens the shell with setup on it, not a lone `SetupScreen`. Auto-play getting-started before that, then continue to this shell. Close on the player still does not write C2.

**For P14**: setup's name-and-hand is `SetupScreen` on the shell, not a root route. Marks on who-is-swinging land on that screen.

**For P39**: with no golfer, `goTo(tester, 'Tutorials')` still reaches the list. Setup is `Who is swinging?` until a green is chosen.

### P10 (2026-12-27)

`UnfinishedSetup` in `app/lib/src/ui/unfinished_setup.dart` is the pane Record, Improve, Profile, and Settings show while setup is open (D12). The sentence is `Setup is unfinished.` The control is `Back to setup`, keyed `unfinished-setup-back`; the pane is keyed `unfinished-setup`. The shell's `_page` returns that pane for those four tabs at `Stage.golfer` and `Stage.bag`, and Tutorials still mounts P6's list. Back sets `_showingSetup` again, so name-and-hand or the bag returns. A ready shell still mounts the real screens. `flutter test test/setup_tabs_test.dart` passed (5 tests). `setup_shell_test.dart`, `setup_test.dart`, and `shell_test.dart` still pass. The plan file stays untracked (D3).

**For P11**: first launch with no golfer still opens the shell with setup on it. Auto-play getting-started before that, then continue to this shell. Close on the player still does not write C2. After Skip or Close, the four waiting tabs already show the unfinished pane.

**For P14**: name-and-hand is still `SetupScreen` on the shell. Back to setup from a waiting tab returns that screen (or the bag). Marks land on the setup screens, not on the unfinished pane.

**For P39**: with no golfer, `goTo(tester, 'Tutorials')` still reaches the list. `goTo` on Record, Improve, Profile, or Settings shows `Setup is unfinished.` and `Back to setup`. Setup is `Who is swinging?` until a green is chosen, and again after Back to setup.

### P11 (2026-12-27)

`_FirstLaunch` in `app/lib/main.dart` runs after `Stage.loading` for golfer, bag, and ready. It calls `gettingStartedSeen` before auto-play. Unseen opens `getting_started` with `openTutorialPlayer(..., offerSkip: true)`. Skip or Close writes C2, then the shell from P9/P10. A later launch that reads `true` does not auto-play. A refused file is a `Refusal`: no auto-play and no rewrite (P3). D5 still holds: an unseen phone with a golfer still plays. The Tutorials tab replay uses `openTutorialPlayer` without Skip. `FakeCore.gettingStartedSeenStored` now starts `true`, because P11 auto-plays on an unseen phone and the player's position timer never settles. A first-launch test sets it false. Real-Rust widget tests and the existing integration walks mark seen on a fresh root, or the clip covers the screen they pump. `flutter test test/getting_started_test.dart` passed (6 tests). The plan file stays untracked (D3).

**For P12**: a mark still opens `openTutorialPlayer` for its row. First launch is the only caller that passes `offerSkip: true`. Close on a mark does not write C2.

**For P18**: Close and Skip both pop the player. Pausing the walk or the camera is still yours.

**For P20**: first launch already opens `getting_started`. A missing clip still leaves Skip and Close on screen (P5).

**For P37**: first launch passes no captions. When they land on the row, pass them through `openTutorialPlayer`.

**For P39**: a Simulator walk on a fresh root auto-plays getting-started unless the walk marks seen first. Existing integration walks already mark seen. Skip is keyed `tutorial-skip`; Close is still `tutorial-close`. After Skip or Close with no golfer, setup is `Who is swinging?`. The Tutorials tab can still open `tutorial-row-getting_started`.

### P12 (2026-12-27)

`TutorialMark` in `app/lib/src/widgets/tutorial_mark.dart` is one question mark: `tutorialId`, a parent-passed `label`, and `core` to look the row up. Tap calls `listTutorials`, finds `TutorialView.id`, and opens `openTutorialPlayer` without Skip. Close does not write C2. The VoiceOver name is `label`; `excludeSemantics` so that string is the only one heard. The target is `touchTarget` (56). The inner button is keyed `tutorial-mark-<id>`. A missing id opens nothing. The widget is not on any screen yet (P13–P17). `flutter test test/tutorial_mark_test.dart` passed (4 tests). The plan file stays untracked (D3).

**For P13**: drop `TutorialMark(core:, tutorialId:, label:)` next to each named control. The id is `TutorialView.id`. The label is the parent's, named for the item (D7). Existing prompt sentences stay (D17). Tests that tap a mark need the fake video platform (P5).

**For P14, P15, P16**: same widget. P15 still reads P0 before Profile.

**For P17**: the Dart mark is this widget. The Swift overlay draws its own mark and tells Dart to open the same clip id (C5).

**For P18**: a mark opens `openTutorialPlayer`. Close pops. Pausing the walk is still yours.

**For P38**: the mark's semantics label is the `label` the parent passed. Widget tests find `find.byType(TutorialMark)` and `isSemantics(label: ...)`. Live caption semantics are still the player's.

**For P39**: once a later phase places a mark, it is `find.byKey(ValueKey('tutorial-mark-<id>'))`. Close is still `tutorial-close`.

### P13 (2026-12-27)

This clone still names the third capture Foot powder. There is no Low point switch, no towel switch, and no low-point method control (P0). Marks landed on the controls that exist: each capture switch (`launch_monitor`, `impact_tape`, `foot_powder`), Tempo on Record, and the capture prompt while a switch is on. The capture id is the tutorial id, so `CaptureSwitches` still names no capture. The VoiceOver label is the capture's label, or `Tempo`. Prompt sentences are unchanged (D17). A switch row stays `touchTarget` tall: the mark sits beside the tile, and `TutorialMark` uses shrink-wrap so the 56-point target does not grow the row. The prompt mark is keyed `tutorial-mark-<id>-prompt`, because the switch already holds `tutorial-mark-<id>`. `CaptureLayout` and `CaptureFrame` take an optional trailing widget for that mark. `flutter test test/record_test.dart test/improve_test.dart` passed. The plan file stays untracked (D3).

**For P14, P15, P16**: same `TutorialMark`. Keep the row at `touchTarget` if a 56-point mark would otherwise grow it.

**For P17**: the camera overlay mark is still yours. Capture prompts on Record and Improve already have a mark.

**For P18**: a mark on Record or Improve opens `openTutorialPlayer`. Close pops. Pausing the walk is still yours.

**For P26**: the method control is still absent on this clone. Read P0 before editing that surface.

**For P38**: switch and prompt marks use the capture label. The tempo mark uses `Tempo`.

**For P39**: a switch mark is `tutorial-mark-<id>`. The prompt mark for the capture being asked is `tutorial-mark-<id>-prompt`. Tempo is `tutorial-mark-tempo`.

### P14 (2026-12-27)

Marks landed on setup's two screens. `SetupScreen` puts `TutorialMark` beside Name (`setup_golfer`, VoiceOver `Who is swinging?`). The field is already a tap target tall, so the mark does not grow the body Peely measured for the keyboard. `BagScreen` passes a mark into `BagColumn.tickMark` (`setup_bag`, VoiceOver `Your bag`), beside `Tick the clubs you carry. A loft is optional.` The ticks live in `bag_column.dart`, which the Files line did not name; Profile hosts that column and leaves `tickMark` null. The tick row uses `explicitChildNodes` so the sentence does not merge into the mark's button. Settings' Add a golfer is the same two screens, so those marks appear there too. Creating a golfer and ticking a club still work. `flutter test test/setup_test.dart` passed (23 tests). The plan file stays untracked (D3).

**For P15**: Profile's `BagColumn` has no setup-bag mark. The bag/ball/gear mark is yours, and it is `bag_ball_gear`, not `setup_bag`. Read P0 before editing Profile.

**For P16**: Settings' Add a golfer already shows the setup golfer and bag marks, because it reuses `SetupScreen` and `BagScreen`. Export and golfers marks are still yours.

**For P21, P22**: name-and-hand and the bag ticks already have marks. The clips are still yours.

**For P38**: the setup golfer mark uses `Who is swinging?`. The bag mark uses `Your bag`.

**For P39**: setup's mark is `tutorial-mark-setup_golfer`. The bag ticks' mark is `tutorial-mark-setup_bag`.

### P15 (2026-12-27)

Resumed. The 13:54 attempt left the started marker and no edit. This clone was still M52 Profile (P0). The user had already chosen to bring golf-coach's uncommitted scoreboard onto branch `M56`. Copied that Profile home: `profile_screen.dart`, `bag_column.dart`, `profile_test.dart`, `profile_bag_test.dart`. The club lines need `HeadStillView` (`head_still.dart`, `HeadStill.swift`, `head_still_test.dart`), which is gear-club-list work already in golf-coach's tree and not M54. Past clubs left Profile for a Settings page (`past_clubs_screen.dart` and a `past-clubs` row), matching that tree, so the shelf is still reachable. M53 put-back, the Takomo finding, towel, and golf-coach's dirty crates were not copied. golf-coach was not edited. P14's `tickMark` was put back on Setup's tick row.

Marks: the scoreboard (`profile_scoreboard`, VoiceOver `Scoreboard`), each club line (`club_grades`, key `tutorial-mark-club_grades-<club>`, VoiceOver `Club grades`), and the bag row (`bag_ball_gear`, VoiceOver `Bag, ball, and gear`). Profile's `BagColumn` still leaves `tickMark` null. `flutter test test/profile_test.dart` passed (21 tests). `profile_bag_test.dart`, `profile_span_test.dart`, `setup_test.dart`, `bag_screen_test.dart`, `settings_test.dart`, and `head_still_test.dart` passed with it. The plan file stays untracked (D3).

**For P16**: Settings now has a Past clubs row. Export and golfers marks are still yours. Add a golfer still shows the setup marks (P14).

**For P32**: the scoreboard is on this clone. The home is the title, the scoreboard, one line per carried club, the hand, the ball, and the bag. Arrival builds no `GearView`.

**For P33**: a club line is the id, a 40-point still when the scene drew a head, and the blend mean. The grade sentence and the shot sentence are on the opened club.

**For P34**: bag, ball, and gear are the hand, the ball row, the bag's text row, and the 3D bag after the scroll reaches the end. Past clubs are Settings, not Profile.

**For P38**: the scoreboard mark uses `Scoreboard`. A club line uses `Club grades`. The bag mark uses `Bag, ball, and gear`.

**For P39**: the scoreboard mark is `tutorial-mark-profile_scoreboard`. A club line is `tutorial-mark-club_grades-<club>`. The bag mark is `tutorial-mark-bag_ball_gear`. `goTo(tester, 'Profile')` shows `profile-you` when Rust sent a player.

### P16 (2026-12-27)

Marks landed on Settings' Golfer and Export headings. Both open `settings_export_golfers`, the one clip that covers those rows (D4, D7). Distinct keys, because the two marks share that id: `tutorial-mark-settings_export_golfers-golfers` and `tutorial-mark-settings_export_golfers-export`. VoiceOver names them `Golfer` and `Export`. The heading row uses `explicitChildNodes` so the heading does not merge into the mark. Bag, Appearance, About, and Past clubs have no mark: no M56 clip covers them, and Appearance is a non-goal. Add a golfer still shows the setup marks (P14). Export still records. `flutter test test/settings_test.dart` passed (23 tests). The plan file stays untracked (D3).

**For P17**: the camera overlay mark is still yours. Settings' marks are on the Golfer and Export headings.

**For P35**: Settings now shows those two marks. The export button is still `export-button`. Past clubs is still a row on this tab.

**For P38**: the golfers mark uses `Golfer`. The export mark uses `Export`.

**For P39**: the golfers mark is `tutorial-mark-settings_export_golfers-golfers`. The export mark is `tutorial-mark-settings_export_golfers-export`. `goTo(tester, 'Settings')` shows the golfers mark; the export mark needs a scroll.

### P17 (2026-12-27)

The Swift camera overlay draws a `?` mark, 56 points, top trailing, when Dart passed a tutorial id (C5). The session camera is told the capture being asked: `openCamera` passes `current.id` and `current.capture.label`. Record's idle shutter and the drill cameras pass the overlay's capture id (`launch_monitor`, `impact_tape`, `foot_powder`) and no label. A tap answers cancel, dismisses the camera, then calls Dart `openTutorial` with that id. `ChannelPhone.listenForCameraTutorial` looks the row up and opens `openTutorialPlayer` without waiting for Close. Cancel keeps the same ask. The Flutter player cannot sit over the native camera, so the camera has to go first. `xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0. `flutter test test/camera_overlay_tutorial_test.dart` passed (4 tests): the channel carries the id and label, the session passes the capture being asked, a tap opens that clip, a missing id opens nothing. `phone_test.dart`, `session_test.dart`, `record_test.dart`, `improve_test.dart`, and `getting_started_test.dart` still pass. The plan file stays untracked (D3).

**For P18**: a mark tap already dismisses the camera as cancel, so the same ask is still current. Close on the player does not reopen the camera. Reopening that ask's camera after Close is yours. The handler does not wait for Close.

**For P30**: Skip and From library are still on the session overlay. The mark sits top trailing and does not move them.

**For P38**: the session overlay mark uses the capture label. The idle and drill cameras pass no label, and Swift names those marks `Tutorial`.

**For P39**: the overlay mark is native, so a widget test cannot tap it. A Simulator walk that opens the camera will see the `?`. Close is still `tutorial-close`.

### P18 (2026-12-27)

A question mark during a walk opens the player over it. Close leaves the same ask. On the camera, including Record's idle shutter and the drill cameras, the overlay mark stops the camera (the Flutter player cannot sit over it), the clip plays, and Close opens that same camera again (D13). Swift now answers `tutorial` for that tap, not `cancel`, so a user cancel still leaves the camera closed. `Phone.capture` and `Phone.takePhoto` stay open until the returning camera answers, so the walk stays busy on the same ask. Towel recording is still absent on this clone (P0); the still-photo walk is what paused. `flutter test test/tutorial_pause_test.dart` passed (3 tests): a prompt mark mid-walk, Close, the same prompt; an overlay tutorial then Close reopens the camera on the same ask; a plain cancel does not reopen. `camera_overlay_tutorial_test.dart`, `phone_test.dart`, `record_test.dart`, `improve_test.dart`, and `getting_started_test.dart` still pass. `xcodebuild -scheme Runner -destination 'platform=iOS Simulator,name=iPhone 17' -quiet build` exited 0. The plan file stays untracked (D3).

**For P19**: the player still opens `assets/tutorials/` plus `clip`. Add the directory to `pubspec.yaml` assets when the first mp4 lands.

**For P25**: towel recording is still absent. Pause for that capture waits until it exists.

**For P30**: Skip and From library still dismiss the session camera. A tutorial stop is the overlay mark alone.

**For P39**: after Close on a mark opened mid-walk, the same prompt is still showing. Close is still `tutorial-close`. The overlay mark is still native.

### P19 (2026-12-27)

Look chosen (D9): rough blue-pencil figure on dark charcoal, light blue skeletal wireframe, major volumes, no finished contour, generic adult, no likeness. Props use the same pencil. The tape is a white iron label with a faint grid, a red circle and a red cross, no brand lettering. `impact_tape.mp4` is that look: the figure places the tape, presses it onto the iron face, holds the taped head up, then photographs it so the phone screen shows the club head filling the frame. Portrait 720×1280, 24 fps, H.264, silent, **10.04 s**. The generator wrote an AAC track; that track was stripped, and the attached JPEG too. `app/pubspec.yaml` lists `assets/tutorials/`. The player already opens `assets/tutorials/` plus `clip` (P5). This Mac has `~/.local/share/golf-coach/ffmpeg-7.1` and no `ffprobe` on PATH; the clip gate was run with a shim that answers the two `codec_type` queries. The gate exited 0. The plan file stays untracked (D3). The user may reject the look later (D9).

**For P20–P30**: match this look. Same figure, same blue pencil, same dark ground, same 9:16. Figure clips stay silent. Do not put brand names or other words in the drawing; captions are the app's (D8, P37). Getting-started mixes this figure with real UI (D11).

**For P23**: the launch-monitor photo prompt is still `Fill the frame with the tiles`.

**For P24**: the foot-powder prompt is still the line, the new divot, and the next ball in frame.

**For P32–P35**: those clips are Simulator UI plus a blue-pencil hand or arrow (D10), not this figure. The pencil colour and the dark ground still match.

**For P36**: `impact_tape.mp4` is 10.04 s. After review steps are appended, the clip must be longer than that, and the clip gate must still pass. Towel is still absent on this clone (P0).

**For P37**: caption start times for this clip must fall inside 10.04 s. Beats: place the tape near the start, press it on around 3 s, present the taped head around 6.5 s, photograph from about 8 s.

### P20 (2026-12-27)

`getting_started.mp4` is the D11 mix: P19's blue-pencil figure on dark for setup and the bay photos, and real Simulator UI plus a blue-pencil hand for tapping through the app. Order: figure in the bay with phone and bag (8 s); setup name and hand, then bag ticks (9 s); Record with who, club, and the three captures on (12 s); figure photographs the monitor tiles, then the taped club (P19's `impact_tape.mp4`, 10 s), then the powder line, divot, and next ball; Profile showing `6 tracked shot photos across the bag`. Portrait 720×1280, 24 fps, H.264, silent, **59.04 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed; `simctl recordVideo` needs SIGINT on the `simctl` pid, not the shell. The DEBUG ribbon from that test was covered. The golfer in the recording is `Sam`, a scratch root, not C6's fixture (P31). Towel is still absent (P0). The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P21, P22**: getting-started already shows who-is-swinging and the bag ticks. Those dedicated clips are still yours.

**For P23, P24**: getting-started already shows the monitor tiles filling the frame, and the powder line, divot, and next ball. Dedicated clips are still yours. Match P19's look.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours, and later UI clips should use it.

**For P32–P35**: Simulator UI plus a blue-pencil hand is the D10 method this phase used. Cover the DEBUG ribbon if the walk is an integration test. `simctl io booted recordVideo` writes a playable movie only after SIGINT to the `simctl` process.

**For P37**: caption start times for this clip must fall inside 59.04 s. Beats: figure setup 0–8 s, UI setup 8–17 s, Record who/club/captures 17–29 s, monitor photo 29–37 s, tape 37–47 s, powder 47–55 s, Profile numbers 55–59 s.

### P21 (2026-12-27)

`setup_golfer.mp4` is D10: real Simulator UI of `SetupScreen` plus P20's blue-pencil hand. The walk is who-is-swinging: empty Name, `Sam` typed, Left-handed then Right-handed, Continue. The clip ends on Continue; the bag is P22. Portrait 720×1280, 24 fps, H.264, silent, **16.92 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. A tap on the name field raised iOS Scan Text, so the walk left the autofocused field alone. The DEBUG ribbon was covered. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark setup. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P22**: bag ticks are still yours. This clip stops at Continue and does not tick a club. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 16.92 s. Beats: empty name 0–5 s, Sam typed 5–10 s, Left-handed 10–13.3 s, Right-handed 13.3–16.1 s, Continue 16.1–16.92 s.

### P22 (2026-12-27)

Resumed. The 15:04 attempt had already recorded the Simulator walk; this session kept that movie and finished the clip. `setup_bag.mp4` is D10: real Simulator UI of `BagScreen` plus P20's blue-pencil hand. The walk is bag ticks: empty bag with `Tick the clubs you carry. A loft is optional.`, driver ticked, 7i ticked, putter ticked, then the hand on Done. The clip ends on Done; Record is P27. Portrait 720×1280, 24 fps, H.264, silent, **14.96 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. Ticking a club inserts the in-bag row and can hide the checkbox, so the walk scrolled that row back into view. Flutter's live-test pointer drew a crosshair on tap frames; those frames were replaced with the previous clean frame. The DEBUG ribbon was covered. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark bag. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P23**: launch-monitor is still yours. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 14.96 s. Beats: empty bag 0–3.2 s, driver ticked 3.2–6.2 s, 7i 7.0–10.4 s, putter 11.2–14.4 s, Done 14.4–14.96 s.

### P23 (2026-12-27)

`launch_monitor.mp4` is P19's look: rough blue-pencil figure on dark charcoal, light blue skeletal wireframe, generic right-handed adult, no likeness. The figure holds an iron, raises a phone, and photographs a launch-monitor screen of empty white tiles until those tiles fill the phone frame. The capture prompt is still `Fill the frame with the tiles`. P22's D10 note does not apply: this phase's goal is a figure clip, the same family as `impact_tape.mp4`. Portrait 720×1280, 24 fps, H.264, silent, **10.04 s**. The generator wrote an AAC track; that track was stripped, and the attached JPEG too. No brand names or other words in the drawing (D8, P37). The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P24**: foot-powder is still yours. Match P19's look. It is a figure clip, the same family as this one and `impact_tape.mp4`, not a D10 Simulator recording. The prompt is still the line, the new divot, and the next ball in frame.

**For P36**: `launch_monitor.mp4` is 10.04 s. After review steps are appended, the clip must be longer than that, and the clip gate must still pass.

**For P37**: caption start times for this clip must fall inside 10.04 s. Beats: figure and monitor near the start, phone raised around 3 s, photographing around 6.5 s, tiles filling the phone frame from about 8 s.

### P24 (2026-12-27)

`foot_powder.mp4` is P19's look: rough blue-pencil figure on dark charcoal, light blue skeletal wireframe, generic right-handed adult, no likeness. The figure stands at address beside a white powder line and a golf ball, lowers a phone, and photographs from address until the line, the new divot, and the next ball fill the phone frame. The capture prompt is still `Stand where you address the ball, phone top away from you. Keep the line, the new divot and your next ball in frame.` P22's D10 note does not apply: this phase's goal is a figure clip, the same family as `impact_tape.mp4` and `launch_monitor.mp4`. Portrait 720×1280, 24 fps, H.264, silent, **10.04 s**. The generator wrote an AAC track; that track was stripped, and the attached JPEG too. No brand names or other words in the drawing (D8, P37). The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P25**: towel is still yours. Match P19's look. Check this clone first (P0): towel work may still be absent. If the surface is missing, stop.

**For P36**: `foot_powder.mp4` is 10.04 s. After review steps are appended, the clip must be longer than that, and the clip gate must still pass. Towel is still absent on this clone unless P25 found otherwise.

**For P37**: caption start times for this clip must fall inside 10.04 s. Beats: figure at address with line and ball near the start, phone lowered around 3 s, photographing around 6.5 s, line, divot, and next ball filling the phone frame from about 8 s.

### P25 (2026-12-31)

Resumed. The 2026-12-27 15:19 attempt was cut off with the row still 🔄; this session found no `towel.mp4` and no other P25 files. Towel capture is still absent on this clone (P0): `CAPTURES` is Launch monitor, Impact tape, Foot powder. The user chose on 2026-12-31 to skip P25 until M54 is on this clone. `towel.mp4` was not drawn. M54 was not brought onto branch `M56`. golf-coach was not edited. The clip gate was not run. The plan file stays untracked (D3).

**For P26**: the low-point method control is still absent on this clone (P0, P13). Read P0 before editing that surface. If it is still missing, stop and ask.

**For P36**: `towel.mp4` is not on this clone. Do tape and powder only and record that. Towel review steps wait until the capture and the clip exist.

**For P37**: there is no `towel.mp4` duration. Do not invent caption start times for a clip that is not on this clone. The `towel` row stays in the table (P1).

**For P39**: Tutorials still lists Towel (P1). There is no clip to play for that id on this clone.

### P26 (2026-12-31)

Resumed. The 00:40 attempt was cut off with the row still 🔄; this session kept the in-progress merge of golf-coach `9013ef8` and finished the clip. The user chose on 2026-12-31 to bring closed M54 onto branch `M56`. golf-coach was not edited. P25 was not reopened: `towel.mp4` was not drawn. After the merge, Record's Low point switch carries `_MethodMenu` (`low-point-method`): Foot powder or Towel. Tutorial marks stayed: the Low point mark opens `low_point_method`. Generated FRB bindings were regenerated, not hand-edited (C7). `low_point_method.mp4` is D10: real Simulator UI of Record plus P20's blue-pencil hand. The walk is Foot powder, open the menu, Towel, open the menu, Foot powder. Portrait 720×1280, 24 fps, H.264, silent, **13.00 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on two tap frames; those frames were replaced with the previous clean frame. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark Record. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P27**: Record now has the Low point switch and the method menu. This clip stops on Foot powder and does not start a session. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P36**: towel capture is now on this clone, and `towel.mp4` is still absent (P25 skipped). Do tape and powder only and record that. Towel review steps wait until the clip exists. `low_point_method.mp4` is 13.00 s; review steps are for the capture clips, not this one.

**For P37**: caption start times for this clip must fall inside 13.00 s. Beats: Foot powder 0–3.4 s, menu open and Towel 3.4–6.1 s, Towel chosen 6.1–8.6 s, menu open and Foot powder 8.6–10.6 s, Foot powder again 10.6–13.00 s.

**For P39**: Record's Low point mark is `tutorial-mark-low_point` and opens `low_point_method`. The method control is `low-point-method`. Settings' method control is `settings-low-point-method`.

### P27 (2026-12-31)

`record_session.mp4` is D10: real Simulator UI of Record plus P20's blue-pencil hand. The walk is who, club, switches, shutter: Record with `Sam · No club · Fundamentals`, Change, Sam, 7i, Done, Launch monitor on, Impact tape on, Low point on, then the hand on the shutter. The shutter is shown and not tapped, so the camera prompt does not open. Portrait 720×1280, 24 fps, H.264, silent, **17.17 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on eight tap frames; those frames were replaced with the previous clean frame. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark Record. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P28**: Tempo is still yours. Record already shows the Tempo bar. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 17.17 s. Beats: Record with no club 0–2.75 s, Change sheet and Sam 2.90–5.10 s, 7i chosen 5.10–6.95 s, Done 6.95–7.20 s, Record with 7i 7.30–8.80 s, Launch monitor on 8.83–10.80 s, Impact tape on 10.88–12.45 s, Low point on and the shutter 12.50–17.17 s.

**For P39**: Record's Change control is `change`. The club pick is `pick-club-7i`. The shutter is `shutter`.

### P28 (2026-12-31)

`tempo.mp4` is D10: real Simulator UI of Record plus P20's blue-pencil hand. The walk is the Tempo bar: Record with `Sam · 7i · Fundamentals`, Tempo off, Tempo on so Slower, Faster, and Generic appear, Slower, Faster, then Tempo off. Yours is not offered: this scratch golfer has no swings. Portrait 720×1280, 24 fps, H.264, silent, **12.67 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on three tap frames; those frames were replaced with the previous clean frame. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark Record. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P29**: Improve ladder is still yours. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 12.67 s. Beats: Tempo off 0–2.75 s, Tempo on with Slower, Faster, and Generic 2.92–5.40 s, Slower 5.50–7.60 s, Faster 7.70–9.85 s, Tempo off 10.05–12.67 s.

**For P39**: Tempo is `tempo`. Slower is `tempo-slower`. Faster is `tempo-faster`. Generic is `tempo-generic`. The Tempo mark is still `tutorial-mark-tempo`.

### P29 (2026-12-31)

Resumed. The 01:08 attempt was cut off with the row still 🔄; this session kept the Simulator recording and finished the clip. `improve_ladder.mp4` is D10: real Simulator UI of Improve plus P20's blue-pencil hand. The walk is the ladder: Improve with switches off, Impact tape on so `7i`, `Baseline · No level yet: the baseline sets it`, `Baseline: 0 of 10`, progress, and the stage menu appear, open the stage menu, Ladder, then Keep the block so the club stays on Baseline. Portrait 720×1280, 24 fps, H.264, silent, **11.92 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on four tap frames; those frames were replaced with the previous clean frame. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark Improve. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P30**: Skip and library is still yours. The same D10 method applies: Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 11.92 s. Beats: Impact tape off 0–2.55 s, ladder on Baseline 2.90–5.55 s, stage menu and Ladder 5.95–8.30 s, Keep the block 8.75–10.75 s, Baseline again 11.10–11.92 s.

**For P39**: Improve's Impact tape switch is `capture-switch-impact_tape`. The block line is `drill-block`. The stage menu is `drill-stage-menu`. Ladder is `stage-ladder`. Keep the block is `stage-keep`. The Impact tape mark is `tutorial-mark-impact_tape`.

### P30 (2026-12-31)

Resumed. The 01:16 attempt was cut off with the row still 🔄; this session kept the Simulator recording and finished the clip. `skip_library.mp4` is D10: real Simulator UI of the session camera plus P20's blue-pencil hand. The walk is Skip and From library: Record with Launch monitor and Impact tape on, shutter, camera with `Fill the frame with the tiles`, Skip, From library, Cancel, and `?`, Skip so the next ask is the club head, shutter again, From library, the photo picker, then the picker's close so Record returns on the club-head ask. Portrait 720×1280, 24 fps, H.264, silent, **13.54 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. Native timed presses drove Skip, From library, and the picker close, because a Dart tap stalls while UIKit owns the camera. The DEBUG ribbon was covered. The golfer is `Sam`, a scratch root, not C6's fixture (P31). Simulator appearance was Light; the app drew its own dark Record. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P31**: this recording used a scratch golfer named Sam. The fixture is still yours.

**For P37**: caption start times for this clip must fall inside 13.54 s. Beats: Record with the tiles prompt 0–1.92 s, camera with Skip, From library, Cancel, and `?` 1.92–4.50 s, club-head prompt 4.50–7.08 s, camera again 7.08–9.71 s, photo picker 9.71–12.13 s, club-head prompt after the picker close 12.13–13.54 s.

**For P39**: Tutorials lists Skip and library as `tutorial-row-skip_library`. Record's shutter is `shutter`. Launch monitor and Impact tape switches are `capture-switch-launch_monitor` and `capture-switch-impact_tape`. Prompt marks are `tutorial-mark-launch_monitor-prompt` and `tutorial-mark-impact_tape-prompt`. Skip, From library, Cancel, and the overlay `?` are native. Close is still `tutorial-close`.

### P31 (2026-12-31)

C6's fixture is `app/assets/tutorials/fixture/`, a data root the recorder copies to `Documents/processed/`. Golfer `Sam` (`sam`), right-handed, not Aaron's shots. Bag: driver 10.5°, Titleist T250 7i, pw 46°, putter. Gear: Titleist Players 4 bag, Titleist Pro V1 white in play. Six Full Swing stills from `spikes/vision-ocr/captures/`, recorded through `record_photo` with the committed C0 boxes: five tagged 7i (IMG_2889, IMG_2891–IMG_2894) and one tagged driver (`2026-10-07-1`, 279 yd). Session `2026-11-05-phone-a1b2`. `.app/state.json` has `player_id` `sam` and club `7i`. `.app/tutorials.json` marks getting-started seen, so a launch opens the shell. `pubspec.yaml` lists `assets/tutorials/` and does not recurse, so the fixture is not bundled into the app. A Simulator launch on iPhone 17 copied the fixture in, showed `Sam's profile` with `profile-you` and `profile-card-7i`, then Settings with `golfer-sam`. The walk ran through a temporary integration test that was not committed. `test -d /Users/aaron/repo/M56/app/assets/tutorials/fixture` exited 0. The plan file stays untracked (D3).

**For P32**: copy this fixture to the Simulator's `Documents/processed/` before recording. The scoreboard reads `6 tracked shot photos across the bag`. There is no blend mean: 7i has 5 shots and driver 1, both below the ten-shot floor. Getting-started is already seen.

**For P33**: Profile lists driver, 7i, pw, and putter. The 7i line can draw the T250 still. Grades stay withheld below 10 judged shots. Open `profile-card-7i` for the grade body.

**For P34**: the bag row is Titleist Players 4. The ball in play is Titleist Pro V1, white. The hand is right.

**For P35**: Settings lists Sam (`golfer-sam`). Export has six shots on the phone and no last export. The export button is still `export-button` and needs a scroll (P16).

**For P39**: the fixture root is `app/assets/tutorials/fixture/`. After the copy, Record shows `Sam · 7i · Fundamentals`. Profile's title is `Sam's profile`. Settings' golfer row is `golfer-sam`.

### P32 (2026-12-31)

The scoreboard is on this clone (P15). `profile_scoreboard.mp4` is D10: real Simulator UI of Profile plus P20's blue-pencil hand. C6's fixture was copied to a scratch `Documents/processed/` (P31). The walk is Profile with `Sam's profile` and `6 tracked shot photos across the bag`, a tap on that scoreboard so the Player grades open (`withheld, within 10% of its club's typical carry and line: 6 of the 10 shots a share needs`, `nothing is established either way yet`), then Back so the home returns. There is no blend mean (P31). Portrait 720×1280, 24 fps, H.264, silent, **7.96 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The first recording captured the home screen: `simctl io recordVideo` needs Simulator.app open, or the framebuffer stays on the last drawn home. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on three tap frames; those frames were replaced with the previous clean frame. Simulator appearance was Light; the app drew its own dark Profile. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P33**: club grades is still yours. Open `profile-card-7i` for the grade body. Grades stay withheld below 10 judged shots. The same D10 method applies: copy the fixture, Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Open Simulator.app before `recordVideo`. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip.

**For P34, P35**: same D10 method, same fixture, Simulator.app open before recording.

**For P37**: caption start times for this clip must fall inside 7.96 s. Beats: scoreboard on the home 0–1.50 s, tap and Player grades slide 1.50–2.08 s, Player grades 2.08–4.90 s, Back 4.90–5.40 s, scoreboard again 5.40–7.96 s.

**For P39**: the scoreboard mark is still `tutorial-mark-profile_scoreboard`. `profile-you` opens the Player grades. `profile-you-shots` is the sentence `6 tracked shot photos across the bag`. Back is the route's `BackButton`.

### P33 (2026-12-31)

Resumed. The 01:54 attempt had already recorded the Simulator walk; this session kept that movie and finished the clip. `club_grades.mp4` is D10: real Simulator UI of Profile plus P20's blue-pencil hand. C6's fixture was copied to a scratch `Documents/processed/` (P31). The walk is Profile with `Sam's profile`, driver, 7i, pw, and putter, a tap on `profile-card-7i` so the 7i grade body opens (`Titleist T250 (2025)`, `5 tracked shot photos`, the Numbers rows), a scroll to the withheld consistency sentence (`withheld, within 10% of its club's typical carry and line: 5 of the 10 shots a share needs`) and `nothing is established either way yet`, then Back so the home returns. There is no blend mean (P31). Grades stay withheld below 10 judged shots. Portrait 720×1280, 24 fps, H.264, silent, **8.83 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The first recording overscrolled past Grades; the second used `scrollUntilVisible` on `topic-consistency`. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on the 7i tap, the scroll, and Back; those frames were replaced with the nearest clean frame. Simulator appearance was Light; the app drew its own dark Profile. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P34**: bag, ball, and gear is still yours. The same D10 method applies: copy the fixture, Simulator UI, pencil hand, cover the DEBUG ribbon, SIGINT the `simctl` pid. Open Simulator.app before `recordVideo`. Flutter live-test taps paint a pointer crosshair; replace those frames or keep them off the clip. A drag paints one too.

**For P35**: Settings is still yours. Same D10 method, same fixture, Simulator.app open before recording.

**For P37**: caption start times for this clip must fall inside 8.83 s. Beats: 7i on the home 0–1.50 s, tap and 7i grades slide 1.50–2.08 s, grade body 2.08–4.04 s, scroll 4.04–4.42 s, withheld grades and shots 4.42–6.42 s, Back 6.42–7.00 s, 7i on the home again 7.00–8.83 s.

**For P39**: a club line uses `Club grades`. Open `profile-card-7i` for the grade body. `profile-heading` is `7i`. `profile-shots` is the sentence `5 tracked shot photos`. Back is the route's `BackButton`.

### P34 (2026-12-31)

Resumed. The 12:01 attempt recorded a fuller-bag walk after the user chose a scratch-only bag so Profile scrolls. A later 14.71 s compose still left Flutter pointer marks on two drag frames. This resume kept the 12:04 movie and recomposed. `bag_ball_gear.mp4` is D10: real Simulator UI of Profile plus P20's blue-pencil hand. C6's fixture was copied to a scratch `Documents/processed/` (P31), then that scratch bag gained 3w, 5w, 4i, 5i, 6i, 8i, 9i, gw, sw, and lw so `maxScrollExtent > 0`. Committed C6 stays four clubs. BagColumn was not changed. The walk is Profile with `Sam's profile`, `Clubs drawn right-handed` and Right selected, the ball row `Titleist Pro V1 (2025), White`, the bag row `Titleist Players 4 (2023)`, a tap on the ball so Ball opens with the 3D Pro V1, Back so the home returns, then a scroll to the end so the 3D bag mounts (`profile-bag-section`, `bag-fan`, `GearView`). The clip ends on the home with the hand, the ball row, the bag row, and the 3D bag together. Portrait 720×1280, 24 fps, H.264, silent, **11.17 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on the ball tap, Back, and the later drags; those frames were replaced with the nearest clean frame. Simulator appearance was Light; the app drew its own dark Profile. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P35**: Settings is still yours. Same D10 method, same fixture, Simulator.app open before recording.

**For P37**: caption start times for this clip must fall inside 11.17 s. Beats: hand, ball, and bag on the home 0–1.50 s, tap and Ball slide 1.50–1.75 s, 3D ball 1.75–4.46 s, Back 4.46–4.63 s, hand, ball, and bag on the home again 4.63–6.38 s, scroll 6.38–8.50 s, 3D bag with the hand, ball, and bag 8.50–11.17 s.

**For P39**: the bag mark is `tutorial-mark-bag_ball_gear`. The hand control is `('gear', 'hand')`. The ball row is `('gear', 'ball')`. The bag row is `('gear', 'bag')`. Committed C6 still fits iPhone 17, so `profile-bag-section` and `bag-fan` stay off that fixture's home. The clip's 3D bag used a scratch-only fuller bag.

### P35 (2026-12-31)

`settings_export_golfers.mp4` is D10: real Simulator UI of Settings plus P20's blue-pencil hand. C6's fixture was copied to a scratch `Documents/processed/` (P31). The walk is Settings with `Golfer`, `Sam`, `right-handed`, and the golfers mark, then a scroll to Export: `Nothing has been exported from this phone yet.`, `6 shots on this phone.`, the export mark, and `Export and share`. The export button is shown and not tapped, so the share sheet does not open. Portrait 720×1280, 24 fps, H.264, silent, **6.42 s**. The UI walk ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on one scroll frame; that frame was replaced with the previous clean frame. Simulator appearance was Light; the app drew its own dark Settings. The clip gate exited 0, with the same `ffprobe` shim as P19. The plan file stays untracked (D3).

**For P36**: Settings is not a capture clip. Tape, powder, and towel review steps are still yours.

**For P37**: caption start times for this clip must fall inside 6.42 s. Beats: Golfer and Sam 0–2.83 s, scroll 2.83–3.50 s, Export with six shots and no last export 3.50–6.42 s.

**For P39**: `goTo(tester, 'Settings')` shows `golfer-sam` and `tutorial-mark-settings_export_golfers-golfers`. The export mark and `export-button` need a scroll. Export status reads `Nothing has been exported from this phone yet.` and `6 shots on this phone.`

### P36 (2026-12-31)

Resumed. The 12:23 attempt recorded the tape walk and left powder unplayable; this session kept `/tmp/tape_review_ui.mov`, rewrote the powder walk so `No divot` is scrolled into view, and re-recorded powder. `towel.mp4` is still absent (P25), so tape and powder only. Towel review steps wait until that clip exists. `launch_monitor.mp4` is still 10.04 s; this phase's Goal, Files, and Done when are the tape, powder, and towel capture clips. Review steps are D10: the P19/P24 figure stays, then real Simulator UI of Record plus P20's blue-pencil hand. C6's fixture was copied to a scratch `Documents/processed/` (P31). The Simulator cannot photograph a club or a powder line, so a fake camera handed P13 and P22 synthetic photos. Tape review: Impact tape on, Missed the tape, then Tap the new mark on a clipped mark. Powder review: Low point on, No new divot, scroll, No divot, then two strip taps. `impact_tape.mp4` is **21.96 s**. `foot_powder.mp4` is **25.29 s**. Both stay portrait 720×1280, 24 fps, H.264, silent. The UI walks ran on iPhone 17 through a temporary integration test that was not committed. The DEBUG ribbon was covered. Flutter's live-test pointer drew a crosshair on tap frames; those frames were replaced with a clean neighbour. Simulator appearance was Light; the app drew its own dark Record. The cheap Verify exited 0. The clip gates wait for P41. The plan file stays untracked (D3).

**For P37**: caption start times for `impact_tape.mp4` must fall inside 21.96 s. Beats: figure 0–10.04 s, tape prompt 10.04–12.71 s, Missed the tape 12.71–15.62 s, prompt 15.62–17.92 s, Tap the new mark 17.92–20.42 s, prompt 20.42–21.96 s. Caption start times for `foot_powder.mp4` must fall inside 25.29 s. Beats: figure 0–10.04 s, powder prompt 10.04–12.96 s, No new divot and No divot 12.96–18.08 s, prompt 18.08–20.04 s, two strip taps 20.04–24.08 s, prompt 24.08–25.29 s. `towel.mp4` is still absent. `launch_monitor.mp4` is still 10.04 s. `getting_started.mp4` is still 59.04 s and still holds the old 10 s tape figure.

**For P39**: tape review uses `tape-card`, `missed-tape`, and `tap-prompt` (`Tap the new mark`). Powder review uses `powder-card`, `no-divot`, and `powder-strip`. `No divot` sits below the fold until the card scrolls. The Simulator camera cannot take the review photos. Towel review is still absent with `towel.mp4`.

**For P41**: P36's clip gates are `impact_tape.mp4` and `foot_powder.mp4`. Skip `towel.mp4`. Both edited clips are longer than 10.04 s.

### P37 (2026-12-31)

Each committed clip now has a caption table on `contracts::tutorial::TUTORIALS`: sentences and `start_ms`, plus `duration_ms` matching the file. Starts are strictly increasing and the last start is inside that duration. Fifteen tables; `towel` stays a row with an empty table and duration 0, because `towel.mp4` is still absent (P25) and inventing times would match nothing. `impact_tape` and `foot_powder` follow P36's longer clips (21.96 s and 25.29 s). `getting_started` still follows the 59.04 s mix with the old 10 s tape figure. `list_tutorials` returns the captions on `TutorialView`. `openTutorialPlayer` maps them through `captionsOf` when the caller passes none, so the Tutorials page, a mark, first launch, and the camera overlay all show the row's caption for the current time. Dart holds no golf caption sentence (C8). `FakeCore` rows carry a stand-in caption so widget tests compile. `cargo test -p contracts --test tutorial` passed (3 tests). `cargo test -p app tutorial` passed (2 tests). `codegen_check.sh` settled: 83 functions bound. `flutter test test/tutorial_player_test.dart` passed, including the caption for the current time from the row. The cheap Verify exited 0. The cargo and Flutter gates wait for P41. The plan file stays untracked (D3).

**For P38**: the live caption is still keyed `tutorial-caption`. The sentence on screen is the row's. VoiceOver names and live caption semantics are still yours.

**For P39**: opening a clip from Tutorials, a mark, or first launch now draws captions. Towel still has no clip and no captions.

**For P41**: P37's gates are `cargo test -p contracts --test tutorial` and `flutter test test/tutorial_player_test.dart`. The towel table is empty on purpose.

### P38 (2026-12-31)

Marks already named their item (P12–P17): `TutorialMark` takes the parent's `label` as the VoiceOver name, with `excludeSemantics` so that string is the only one heard. Switch and prompt marks use the capture label; Tempo uses `Tempo`; setup uses `Who is swinging?` and `Your bag`; Profile uses `Scoreboard`, `Club grades`, and `Bag, ball, and gear`; Settings uses `Golfer` and `Export`. The session overlay uses the capture label; idle and drill cameras pass no label, and Swift names those marks `Tutorial`. This phase left those labels as they were. The player caption, still keyed `tutorial-caption`, is now a live region: VoiceOver reads the sentence that is current, and the next one when the playhead moves it. The sentence is still the row's (C8). `flutter test test/tutorial_mark_test.dart test/tutorial_player_test.dart` passed (12 tests), including the mark's parent label and the live caption at the current time. The cheap Verify exited 0. The Flutter gate waits for P41. The plan file stays untracked (D3).

**For P39**: a mark is still found by `tutorial-mark-<id>` (and the prompt, club, golfers, and export keys P13–P16 named). VoiceOver hears the parent label. The player caption is still `tutorial-caption`; it is a live region. Close is still `tutorial-close`. Towel still has no clip.

**For P41**: P38's gate is `flutter test test/tutorial_mark_test.dart test/tutorial_player_test.dart`.

### P39 (2026-12-31)

`app/integration_test/tutorials_walk_test.dart` is the walk. A scratch root gets a golfer and a 7i, getting-started is marked seen, and the app opens on Record. `goTo(tester, 'Tutorials')` opens the list; a tap on `tutorial-row-getting_started` plays that clip and draws `tutorial-caption`; Close returns to `tutorials-list`. Then Record's `tutorial-mark-tempo` opens the Tempo clip, and Close returns to the same mark. Skip is not offered on either replay. The walk does not play Towel: that row is listed and still has no clip (P25). The player's position timer never settles (P11), so the walk pumps until a finder and does not `pumpAndSettle` while a clip is up. Other integration walks run through `app/tool/sim_test.sh`; this one has no host-side check of its own, so it has no script beside that. This phase did not run the walk. `dart analyze` on the file reported no issues. The cheap Verify exited 0. The Simulator gate waits for P41. The plan file stays untracked (D3).

**For P40**: ARCHITECTURE's screens paragraph can name the Tutorials tab, the marks, and the player. The walk is `app/integration_test/tutorials_walk_test.dart`.

**For P41**: P39's gate is the walk on the Simulator. Other integration tests run through `app/tool/sim_test.sh integration_test/<file>.dart`, which boots iPhone 17 and passes `GOLF_REPO`. This walk does not read a host path, so it does not require `GOLF_REPO`, but it still needs that Simulator and the real `video_player` plugin. Towel is listed and not played.

### P40 (2026-12-31)

ARCHITECTURE's screens paragraph now names the Tutorials tab, the marks, and the player (P39). The ball is Record, Improve, Profile, Tutorials, Settings. Words and caption times are `contracts::tutorial::TUTORIALS`. `openTutorialPlayer` is the full-screen player. `TutorialMark` is the question mark; the camera overlay tells Dart `openTutorial`. First launch writes `.app/tutorials.json`. Fifteen clips are committed; `towel` stays a listed row with no clip. §4 records that seen file beside `.app/low_point.json`. ROADMAP has an M56 row and a short §M56, both pointing at this plan, in progress at 41/43. This is the first commit that tracks the plan, so `docs/README.md` now counts 113 markdown documents, 29 in `plans/`. The cheap Verify exited 0. The docs-truth test waits for P41.

**For P41**: P40's gate is `.venv/bin/python -m pytest tests/test_docs_truth.py -q`. The markdown count is 113 once this plan is tracked. Towel is still absent.

### P41 (2026-12-31)

Every deferred gate exited 0. `towel.mp4` is still absent, so P36 gated `impact_tape.mp4` and `foot_powder.mp4` only: both have a video stream and no audio, 21.96 s and 25.29 s. This Mac still has `~/.local/share/golf-coach/ffmpeg-7.1` and no `ffprobe` on PATH (P19); the clip gate ran with a shim that answers `-show_streams -of json`. `cargo test -p contracts --test tutorial` passed (3 tests). `flutter test test/tutorial_player_test.dart` passed (8 tests). `flutter test test/tutorial_mark_test.dart test/tutorial_player_test.dart` passed (12 tests). The walk passed on iPhone 17: Tutorials played getting-started, Close returned to the list, Record's Tempo mark opened that clip, Close returned to the same mark. Towel was listed and not played. The clone had no `.venv`; one was made here (gitignored) so P40's command could run. `.venv/bin/python -m pytest tests/test_docs_truth.py -q` passed. No tree file changed except this plan.

**For P42**: P41 is ✅. Towel is still absent. Open the PR from branch `M56`.

### P42 (2026-12-31)

`M56` was pushed to `origin` (`git@github.com:MildTreeRat/golf-coach.git`) and tracks `origin/M56`. PR: https://github.com/MildTreeRat/golf-coach/pull/2 — open against `main`, not merged. Towel is still absent. Verify exited 0. `main` has since taken M55, so GitHub reports the PR as conflicting in `ROADMAP.md`, the generated bindings, `app/lib/src/ui/shell.dart`, `app/test/profile_span_test.dart`, and `app/test/profile_test.dart`. D18 leaves landing for a later ask; this phase did not merge `main` into `M56`.
