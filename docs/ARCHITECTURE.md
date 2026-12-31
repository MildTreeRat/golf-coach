# Architecture — the system AS BUILT

> **Tier: AS-BUILT.** This document describes what actually exists and runs, reviewed
> **2026-11-11** (§1, §2, §4 and §5, for M43's call log and evals; before that 2026-11-02, for
> M42's Full Swing). Everything here has been executed. For the *target* design — the full
> component/deployment picture, the build order, and the parts not yet written — see
> [FLOW.md](FLOW.md).
>
> Keeping the two apart is deliberate: this file changes every working session, FLOW.md
> changes every few months. A previous single-file version drifted five months out of date
> because a status banner and a diagram disagreed about which one they described.

---

## 1. What runs today

Two pipelines, a swing's and a shot's, joined since M7 Phase 4 and run by Rust since M29: the lab's
verbs are `golf-lab`'s, and the scripts they replaced are deleted (ADR-035 §5). Python is on the path
twice, each where ADR-035 §1 requires it: MediaPipe, as the worker `crates/pose` spawns, and the
LLM, as the coaching entry `golf-lab analyze` spawns.

```mermaid
flowchart LR
    BUN["swing bundle<br/>2 clips + shot photo"] --> AN["golf-lab analyze"]
    AN --> POSE["golf_lab::pose<br/>crates/pose pool"]
    POSE --> MP["pose.worker<br/>MediaPipe (Python)"]
    MP --> KP[("role.keypoints.json<br/>cached by clip sha256")]

    AN --> AUD["golf_lab::audio<br/>ffmpeg decode, crates/trigger"]
    AUD --> STR[("role.audio.json<br/>strike frames, own numbering")]

    IMG["launch-monitor SHOT DATA<br/>screen photo"] --> OCR["crates/ocr<br/>decode, rectify, det/cls/rec on ort"]
    OCR --> SCR["crates/screen<br/>parse, validate"]
    SCR --> SD[("parsed shot store<br/>data/processed/shots")]
    AN --> SH["golf_lab::shot<br/>lookup by photo sha256"]
    SD --> SH

    KP --> SEL["golf_core::auto_windows<br/>which descent is the swing"]
    STR --> SEL
    SEL --> RUN["golf_core::run_bundle<br/>face-on scored, DTL anchors only,<br/>ranked tips"]
    STR --> RUN
    SH --> RUN
    RUN --> CK["6 checkpoints<br/>tempo, head_sway, finish_balance<br/>hip_sway, hip_shift_at_top<br/>head_stays_back"]
    CK --> BR[("ranges.json<br/>golfdb_v1.json")]
    RUN --> CO["coach.py's JSON entry<br/>over golf-mcp (Python, the LLM)"]
    RUN --> JSON["analysis.json<br/>SwingBundleResult"]
    CO --> JSON

    KP --> AK["golf-lab analyze-keypoints<br/>one file, no bundle"]

    classDef built fill:#d4edda,stroke:#28a745,color:#155724;
    classDef py fill:#fff3cd,stroke:#ffc107,color:#856404;
    class BUN,AN,POSE,KP,AUD,STR,IMG,OCR,SCR,SD,SH,SEL,RUN,CK,BR,JSON,AK built;
    class MP,CO py;
```

**Reading it:** `golf-lab analyze` is the entry point that runs the lot offline: pose per view
through `crates/pose`'s pool, the shot through `crates/ocr` and `crates/screen` (only if the photo
is not already in the store, or an older parser read it), the strikes through ffmpeg and
`crates/trigger`, the swing selection, the engine and ranked tips through `golf_core::run_bundle`,
and a coaching paragraph from `coach.py`'s JSON entry, which reads the swing through `golf-mcp`.
It writes `analysis.json` beside the clips, and Rust is its only writer. **It renders nothing**: no
`aligned.mp4` and no skeleton overlay (the M29 plan's C4); an existing render is left standing.
`golf-lab reanalyze` re-runs every stored bundle whose analysis is stale or outdated, and every
photo entry through `run-shot`'s code. Each verb keeps its deleted script's flags and report, and
the M29 plan's findings declare each difference. M29 P29 re-read the 13 stored shots and re-ran the
15 stored bundles this way, after a backup (the M29 plan's D8).

**Analysis no longer runs on upload** (M29 P32, the M29 plan's D11). The frozen FastAPI server's
upload route, and every route that wrote under `sessions/` or `shots/`, answers 410 naming the
Rust verb that does the job now (the routes table below), and a phone's data reaches the lab as
an export, through `golf-lab import-export`. The server's background worker still starts, and at
startup re-runs an orphaned run in today's session through frozen Python: the one path left on
which it writes a swing (the M29 plan's P32 finding 12).

**Both phones hear the ball** (M11, ADR-025), and that is the newest edge in the diagram. Each
clip's audio is decoded once, the ball strike is found in it, and the result reaches the analysis
core as **frame indices in that clip's own numbering** — never a waveform. Turning a sample index
into a frame index is arithmetic with one trap in it, and `audio_for` measures its way out: a
container can present its video later than its audio, so the same call that decodes the clip also
probes the presentation time of its first video frame and records it as
`AudioClipMetadata.video_start_s` (M11 P10). Four of the 30 clips on disk need it, at 105-125 ms. Those indices do three
things: they overrule the duration band when `select_swing` picks which descent is the swing, they
pin each view's impact anchor to a heard event so the pair reports `AlignmentQuality.SYNCHRONIZED`,
and — because two impacts pinned to one sound make the two downswings measurements of one interval
in real time — they make a disagreement about the *top* decidable. A `tempo` timed from a top the
other view contradicts is withdrawn rather than shipped (`unscored.CROSS_VIEW_CONTRADICTED`). A
bundle whose clips carry no usable audio, or where only one did, behaves exactly as it did before.

One deliberate boundary remains: the shot is **attached and displayed, never scored** — outcome
checkpoints need per-club benchmark bands `ranges.json` does not have (ADR-009). SQLite is not
in the running path at all, and `detection/`, the YOLOv8 stub, was deleted at M29 P34.

**The player's gear (M45, ADR-039) is not a shot.** Nothing in it writes `sessions/`, `shots/`,
`drills/`, the corpus or the profile. The findings database is the committed `gear/` tree
(`gear/README.md`), bundled as `crates/app/gear_db.json` by `golf-lab gear-bundle` and pushed to
`gear/findings.json` under the phone's data root (`storage::findings::PUSHED_FILE`); the phone
reads whichever revision is newer. The player's choices live in `golfers/<player_id>.gear.json`
beside the bag. Which club hit which shot is derived by `analysis::gear` from the bag entry whose
dates hold it, and `SlotLink.continues` joins two entries that are one physical club
(`GearStore::set_continues`). An empty slot filled again returns the shelved entry under its own
`recorded_at` (`storage::bag_store::BagStore::put_back`, called by `set_bag_slot`). A loft edit
and a swap do not: both still go through `set_entry`. `bag_slots` rewrites one already-split
club, the 6-iron that came back into an empty slot (§2). The meshes are `crates/gear` (§2).
**On the Simulator (P46)**, Aaron,
right-handed, chose the Takomo 201 MKII in the 4, 5, 7, 8, 9 and pitching wedge, and no 6 iron.
The 7 iron that left the bag is the seeded Titleist T250. The driver is the TaylorMade R9 460
(2009) at the 10.5° variant, the finding `club-set-taylormade-r9-460-2009`. No bag and no ball
were named, so neither was chosen. The phone's stored bag is still the blank import; that pass
did not write it.

### The commands, precisely

```bash
# Since M29 P34 the lab's commands are Rust, and the scripts they replace are deleted (ADR-035
# §5). Python stays as the MediaPipe worker the pose verbs spawn in .venv (the `vision` extra),
# and as the LLM behind coaching. golf-lab's verbs, flags and exit codes are its binary's doc
# (crates/lab/src/bin/golf_lab.rs); each resolves --sessions-dir, --shots-dir and --golfers-dir
# from GOLF_SESSIONS_DIR, GOLF_SHOTS_DIR and GOLF_GOLFERS_DIR, else data/processed/'s

# Pose: one clip through crates/pose's pool (M23, ADR-033), which is what replaced
# scripts/run_pose.py (the M31.5 inventory's R34). It renders no skeleton overlay
cargo run --release --bin golf-pose -- run <clip> --out <dir> [--camera-id ID] [--variant V]
                                       [--python PATH] [--force]

# Analysis of one keypoints file, either shape, with no bundle (scripts/analyze_swing.py's
# report; --overlay is refused, because golf-lab renders nothing — the M29 plan's C4)
cargo run --release --bin golf-lab -- analyze-keypoints <keypoints.json>

# Shot ingestion through crates/ocr's ONNX reader (scripts/import_shot_screens.py's flags); the
# second form also files each photo as a photo entry and analyses it as run-shot --session does
cargo run --release --bin golf-lab -- import-photos [PATHS...] [--session S] [--out DIR]
                     [--device D] [--min-confidence X] [--force] [--dry-run] [--models DIR]
cargo run --release --bin golf-lab -- import-photos [PATHS...] --into-session S --player P
                     --club C [--sessions-dir D] [--golfers-dir D] [--out DIR] [--device D]
                     [--min-confidence X] [--force] [--dry-run] [--models DIR]
#   the models are data/models/ocr/'s, refused by name if one is missing or its sha256
#   disagrees with crates/ocr/models.json. A photo entry it files is analysed by
#   golf_core::session's code, as run-shot --session analyses one. --device is the caller's
#   choice and nothing detects it: hd_golf by default (GOLF_LAUNCH_MONITOR_PROFILE), or
#   full_swing, Full Swing's grid screen (M42). A still gives no impact offset

# A Live Photo's clip as a shot of its own, the second import method (M42 P14b, no script twin).
# Each CLIP, or each .mov one level inside a directory, gives a shot holding the grid's numbers
# off its sharpest frame, read by the reader above, and the impact offset or its named refusal
# off the replay. It keeps import-photos' flags and exit codes, with no default directory
cargo run --release --bin golf-lab -- import-video CLIP... --device full_swing [--session S]
                     [--out DIR] [--min-confidence X] [--force] [--dry-run] [--models DIR]
cargo run --release --bin golf-lab -- import-video CLIP... --device full_swing --into-session S
                     --player P --club C [--sessions-dir D] [--golfers-dir D] [--out DIR]
                     [--min-confidence X] [--force] [--dry-run] [--models DIR]
#   a device declaring nothing from the replay exits 2 before anything is read, and hd_golf, the
#   default, is one. No ffmpeg fails each clip, not the verb. A still named here is warned about
#   and skipped. A refused replay moves neither needs_review nor the exit code: a line under the
#   row says what it gave and the last line counts the shots with no offset. A store-only shot's
#   image_path names the clip, its PNG being scratch; an entry's storage is §4's. Re-reading an
#   offset after crates/impact is tuned takes --force, because the reader has no version key. A
#   Live Photo imported by both verbs is two shots of one swing (ADR-034's M42 addendum)

# The impact reader alone, on Live Photo clips, nothing stored (M42 P13, no script twin)
cargo run --release --bin golf-lab -- read-impact CLIP... [--json] [--review DIR]
#   one line a clip: `<name>: impact offset +1.2 mm (toe), contact frame 19 of 36, ball 20.5 px`,
#   with the side toe (+), heel (-) or middle, or `<name>: not read - <sentence>`; --json one
#   object a line. --review DIR writes PNGs under DIR/<stem>/: a reading's contact frame and two
#   either side, a refusal's every fifth frame, the ball ringed in magenta (on a refusal whatever
#   find_ball chose) and the heel-to-toe segment in green on the contact frame; a previous run's
#   frame-NNN.png files go first. exit 0 every clip read · 1 any refused or not decoded, or no
#   ffmpeg · 2 usage, a still among the clips included. Frames come from golf_lab::ffmpeg's
#   decode_frames at 960 wide, with -fps_mode passthrough and -enc_time_base demux so two clips
#   claiming 600 fps decode to their own frame count, with no duplicates and a clean stderr

# The STRIKEPRO tape reader, on photos of the label on the club, nothing stored (M46 P8, M47, M49)
cargo run --release --bin golf-lab -- read-tape PHOTO... --label T --hand right|left [--sequence] [--review DIR]
#   one JSON line a photo: the label found (its corners and crop), then read (each new mark's
#   offset_h_mm, + toe, and offset_v_mm, + high), needs_pick, or not_read with reason, sentence and
#   retake_helps. --label is strikepro_driver, strikepro_iron or strikepro_hybrid; --hand says which
#   end is the toe, since M47 orients a label by the golfer's hand alone (the label is found by its red
#   circle and cross and turned by its logo's target, any way up). Since M49 the diff of two found
#   labels places a visible new patch on old ink, and a photo with no new ink stays an ask
#   (`TAPE_READER_VERSION` 6). The label finder is M47's. --sequence reads each photo against
#   the crop of the last whose new marks were accounted for (a read, a pick, mark_clipped, or since
#   M47 no_new_mark, which the app asks of the golfer). --review DIR writes DIR/<stem>/photo.png and
#   crop.png. exit 0 every photo read · 1 any not · 2 usage. The real-photo gate is
#   crates/lab/tests/strike_tape.rs (CONFORMANCE §2)

# The foot-powder reader, on photos of a powder line on grass and its divots, nothing stored (M44)
cargo run --release --bin golf-lab -- read-powder PHOTO|FOLDER... [--toward PHOTO=up|down|left|right]...
                     [--sequence] [--review DIR]
#   one JSON line a photo: the line, found at any turn (its ends, width and turn_deg, the turn
#   that stands it up the photo), the scale ball (centre, radius, px_per_in), the target's side
#   (toward, and from: divot, given or carried) and the strip, then read (new_line, and each new
#   divot's start_in and end_in from the line, + after it), needs_pick, or not_read with reason,
#   sentence and retake_helps. There is no --hand: the side is the photo's, off the side the
#   line's first divot runs further onto (the M44 plan's D21), and --toward gives a photo's side
#   by hand where it cannot, as the phone's "Which direction were you hitting in?" does. A FOLDER
#   is read in the order its captured.jsonl says its photos were taken, never by name.
#   --sequence reads each photo against the line's reference, the whole strip of the last photo
#   read or picked: a photo that registers to it takes its side (carried) and has only its new
#   soil read, and one that does not is a new line's. --review DIR writes DIR/<stem>/photo.png,
#   turned.png (the photo turned so the line runs up it) and strip.png, and DIR/contact.png, the
#   sheet the user flags a wrong reading on. exit 0 every photo read · 1 any needing a pick or
#   not read · 2 usage, a path not there, or no photo. A phone's HEIC decodes through ffmpeg
#   only; without it, convert with `sips -s format jpeg` first. The real-photo gate is
#   crates/lab/tests/powder_real.rs (CONFORMANCE §2)

# The towel reader has no desk verb. impact::towel::read_towel takes RGB frames; the crate
# decodes no video. The drawn-frame gate is crates/impact/tests/towel_synthetic.rs. The real
# clips sit under gitignored data/raw/towel/clips/, cut from the Downloads files
# golf-towel.MOV and golf-towel-2.MOV; the committed list is crates/lab/tests/towel_manifest.json.
# The real-clip gate is crates/lab/tests/towel_real.rs. TOWEL_READER_VERSION is 2. Do not
# commit the video unless the user asks.

# One photo through the same reader, nothing stored: the shot, or null (M29 P7)
cargo run --release --bin golf-ocr -- read <photo> [--json | --boxes] [--device D] [--session S]
                     [--min-confidence X] [--models DIR]
#   exit 0 a read, null included · 1 an undecodable photo, a bad model, an unknown device
#   --boxes (M42 P2) prints what the parser would be given instead of what it made, {device,
#   boxes, notes} in a screen vector's input shape, each box with its glyph colour, rgb. It
#   cannot be combined with --json. The device still decides the rotation vote's labels

# The phone's export merged into the stores, no script twin (M29 P31): a zip or a directory of
# sessions/, shots/ and golfers/ exactly as crates/storage writes them (the M29 plan's D16), and
# since M46 drills/
cargo run --release --bin golf-lab -- import-export EXPORT [--sessions-dir D] [--shots-dir D]
                     [--golfers-dir D] [--drills-dir D] [--gear-dir D] [--dry-run]
#   new files copied, identical ones skipped, a shot or photo entry whose photo is stored left
#   as stored; one file that differs refuses the whole import, naming each (the plan's C11).
#   A drill it knows, the tape's, since M44 foot powder's, and since M54 the towel's, is merged
#   rather than copied: strikes by strike_id, the state the newer by updated_at, a crop kept if
#   absent, and last/, the phone's reference for its next photo, never imported. A towel clip
#   the store lacks is copied to clips/<strike_id>.mp4, and one it holds stays. A towel has no
#   last/. Every .app/ entry is ignored and counted, the drill photos' kept originals and
#   .app/low_point.json among them
#   exit 0 imported (or importable) · 1 refused on a conflict · 2 not a stored layout this
#   reads, or a write failed part way. Since M45, --gear-dir (else GOLF_GEAR_DIR, else
#   data/processed/gear) is where requests/ and scans/ from the export are merged

# The findings database (M45, ADR-039; no script). gear-check holds a finding file or a tree
# (the folder holding findings/; the committed one is gear/) to the contract, its place and its
# raw folder, and a tree's sweep.json to the sweep's rules. gear-bundle writes the phone's copy
# (crates/app/gear_db.json by default), raw folders left out, revision raised only when the
# findings changed. gear-lookup --method api is the prod method, a paid call and the user's;
# the dev method is .claude/skills/gear-lookup/SKILL.md. gear-requests lists what golfers asked
# (the lab's copy, where import-export merged them) and --answer records a finding that already
# passed gear-check. gear-push copies the bundle to gear/findings.json in the app container
# (--simulator or --device) or under --root; --device is built and has not been run
cargo run --release --bin golf-lab -- gear-check PATH...
cargo run --release --bin golf-lab -- gear-bundle [TREE] [--out FILE] [--dry-run]
cargo run --release --bin golf-lab -- gear-lookup --method api (--request ID | --item ID | --kind K --make M --model X [--year Y] [--notes TEXT]) [--tree DIR] [--requests-dir DIR] [--llm-model M] [--two-pass] [--dry-run]
cargo run --release --bin golf-lab -- gear-requests [--all] [--requests-dir DIR] [--tree DIR]
cargo run --release --bin golf-lab -- gear-requests --answer REQUEST_ID FINDING_ID [--requests-dir DIR] [--tree DIR]
cargo run --release --bin golf-lab -- gear-push (--simulator [UDID] | --device ID | --root DIR) [--bundle FILE] [--dry-run]
#   gear-check: 0 every file passed · 1 any refused · 2 usage or not a file and not a tree
#   gear-bundle: 0 written or already the tree · 1 refused · 2 usage or no such tree
#   gear-lookup: 0 a finding written, or a dry run · 1 no finding · 2 usage. --dry-run sends nothing
#   gear-requests: 0 listed or answered · 1 an answer refused · 2 usage
#   gear-push: 0 pushed, already there, or a dry run · 1 refused · 2 usage or --root not a folder.
#   Flags, the request directory and what a sweep line is held to are crates/lab/src/bin/golf_lab.rs

# The whole use case, offline (scripts/analyze_bundle.py's flags): pose per view, the shot, the
# ball strike heard through ffmpeg (GOLF_FFMPEG, else PATH), selection, the engine, coaching
cargo run --release --bin golf-lab -- analyze <SESSION/SWING | swing-dir> [--list-swings]
                     [--no-auto-window] [--window-face-on S:E] [--window-dtl S:E] [--no-video]
                     [--no-coaching] [--force-pose] [--force-ocr] [--skip-ocr] [--club C]
                     [--min-confidence X] [--models DIR]
#   exit 0 clean · 1 result produced but something is flagged · 2 no result
#   no aligned.mp4 is rendered: --no-video is accepted and changes nothing, --tau is refused.
#   The two-view render (scripts/align_swings.py) went with the scripts and has no twin

# Career mode in Rust (M36): the five reports the scripts printed, through crates/storage and the
# career half of crates/analysis. Each takes the script's flags plus --sessions-dir and
# --golfers-dir. scripts/backfill_golfer.py, a one-off attribution that had run, has no twin
cargo run --bin golf-core -- career-corpus [--name NAME | --player-id ID] [--verbose] [--json]
#   the honest n: distinct swings after deduping re-uploads, and the sample size per metric
cargo run --bin golf-core -- career-baseline [--name NAME | --player-id ID] [--verbose] [--json]
#   what that n buys: per-metric center / spread / trend, each withheld below its own floor
cargo run --bin golf-core -- career-dispersion [--name NAME | --player-id ID] [--verbose] [--json]
#   what the numbers are evidence for: a repeatable miss (look before the swing) against a
#   scattered one (look at timing). Both findings withheld until the baseline's floors clear
cargo run --bin golf-core -- club-profile [--name NAME | --player-id ID] [--club CLUB] [--verbose] [--json]
#   the same question narrowed to one club: how far this golfer hits it, and where the
#   history refuses to say. --club takes a name a human would type ('7i', 'seven iron')
cargo run --bin golf-core -- flag-mishit <SESSION/SWING> (--confirm | --clear | --auto)
cargo run --bin golf-core -- flag-mishit --list [--name NAME]
#   the golfer's override of the automatic "carried below half this club's median" rule
#   (M16, ADR-028): one shot at a time, or --list for every club's mishit tally. A mishit
#   is held out of the carry and total-distance averages only; --clear puts it back
#   each prints what its script printed: byte for byte over data/ in M36 P16's parity run, and
#   character for character on every recorded report in crates/core/tests/reports.rs. --json
#   prints, per golfer, the aggregate the report was rendered from instead: the corpus; the
#   baseline and standing; the dispersion; the whole bag profile (--club narrows the text only).
#   flag-mishit writes one manifest and takes no --json. Exit codes are the scripts': 0 for an
#   answer, an empty registry included, and 2 for a refused flag, a --name that slugs to nothing,
#   or a flag-mishit reference or --list golfer that is malformed or not there.
#   Two rules differ from the scripts on purpose. A swing is excluded as outdated only when it
#   is older than COMPARABLE_FROM, not older than the installed engine (ADR-024's M36 addendum).
#   And since M35 the corpus admits a photo entry (a shot photo with no face-on clip), dedupes it
#   by photo with the copy that has video winning, and leaves a drill out, named `untracked`
#   (ADR-024's M35 addendum). Over data/ the two still pool the same swings, because nothing on
#   disk sits between the two versions, and data/ holds no photo entry and records no intent

# The graded profile in Rust (M37): a sixth career verb with no script twin, beside the five
cargo run --bin golf-core -- profile [--name NAME | --player-id ID] [--club CLUB] [--json]
                                     [--sessions-dir D] [--golfers-dir D]
#   each club's strike profile (the impact grid and heel/toe lean, ball-speed and strike spreads),
#   its topic grades (strike location, consistency, low point, fade, draw, straight: each a share
#   of good shots with a Wilson interval, withheld below 10 judged shots, and absent where the
#   device prints no input or the shape was never declared), its blend and its strengths and
#   weaknesses; then the player's, every tracked shot judged by its own club's criterion. A shape's
#   landing is printed where the device prints one, else projected and named as projected.
#   Mechanics enters none of it. It reads only, and finds a golfer as the career verbs do: an
#   unregistered id prints "(not registered)" with nothing to grade and exits 0, and only a --name
#   with no usable characters is refused (2). --club narrows the text, not the JSON, and text that
#   is not a club exits 2. --verbose is refused, because the report already prints everything the
#   profile carries. --json prints {display_name, profile} per golfer, the whole GradedProfile. A
#   profile that fails its own check is a builder bug, named on stderr, exit 1. Over data/ (HD
#   Golf, no intent recorded) strike location, low point and every shape are absent, and only the
#   player's consistency reaches the floor (the M37 plan's P10 finding 5). Since M50 a stored
#   powder position joins the low-point grade through stored_powder_positions, and since M54 a
#   stored towel position joins it through stored_towel_positions. graded, graded_for_span and
#   graded_for_window, this verb, and get_strike_profile all read both. The vector profile does not. Low point's
#   room is n_shots + powder_strikes + towel_strikes; towel_strikes is omitted when zero

# Shot-first sessions in Rust (M35): two more verbs that write into a session, beside flag-mishit.
# Neither has a script twin, both take --sessions-dir as the career verbs do, and neither has been
# run on data/ — the frozen server still writes there, and drops the intent set-intent records
cargo run --bin golf-core -- run-shot --session S [--swing N] [--sessions-dir D] [--golfers-dir D]
                                      [--shots-dir D]
#   each photo entry in the session, or the one named, analysed with no clip and written as
#   shot_analysis.json beside its manifest: the shot from the shot store by the photo's sha256,
#   the handedness from the manifest's golfer, the loft from the bag (loft_for_club), the intent
#   off the manifest. --shots-dir defaults to GOLF_SHOTS_DIR, else data/processed/shots. A swing
#   with a face-on clip is skipped (its shot is analysed with it, into analysis.json), and so is a
#   photo entry the corpus counts as a duplicate, and one whose photo nothing has parsed yet:
#   golf-core holds no OCR, so that line names the golf-lab import-photos call that would.
#   exit 0 analysed or skipped by name · 1 an analysis refused or a write failed · 2 no such
#   session, or a --swing that is not a photo entry
cargo run --bin golf-core -- set-intent --session S (--swing N | --default)
                                        (--mode M [--shape SHAPE] | --clear) [--sessions-dir D]
#   what a shot was practised as: --swing records it on one manifest, --default points the
#   session.json cursor at it, stamped at its next upload onto each swing that records none, and
#   --clear takes either off. --shape only
#   with --mode shot_shaping, and shot_shaping only with a --shape. A drill is stored and analysed
#   and counts toward no club or player stat. Frozen Python drops `intent` on its next rewrite of
#   that manifest or session.json, so the verb is safe only on a session the frozen server no
#   longer writes to. exit 0 written · 2 refused flags, or no such swing or session · 1 unwritable
cargo run --bin golf-core -- run-shot < spec/vectors/shot/stamped-tiles.json
#   the same analysis as a seam: a shot vector, or its input, on stdin; the ShotResult on stdout.
#   It reads no session and writes nothing. An undeclared device exits 1

# The frozen server's three repairs, in Rust since its routes closed (M29 P32)
cargo run --bin golf-core -- set-golfer --session S --swing W --name N [--handedness right|left]
cargo run --bin golf-core -- set-club --session S --swing W --club C
cargo run --bin golf-core -- delete-swing --session S --swing W
#   re-attribute a swing (registering a new golfer, which needs --handedness), retag it with any
#   spelling parse_club takes (a retag over a stored analysis says to run golf-lab reanalyze),
#   or remove it and its directory unless queued or running. --sessions-dir, and set-golfer's
#   --golfers-dir, as the career verbs take them. exit 0 written · 2 no such swing, a new golfer
#   with no handedness, a club parse_club refuses, flags it cannot read · 1 unwritable

# The MCP server (ADR-006; Rust on rmcp since M29 P9): stdio, launched by its client per
# connection, read-only. Registered with Claude Code as the release binary (README's MCP section)
cargo build --release -p golf-mcp
target/release/golf-mcp [--sessions-dir D] [--shots-dir D] [--golfers-dir D | --no-registry]
#   the flags were run_mcp_server.py's (the M29 plan's C10): the flag, else GOLF_SESSIONS_DIR,
#   GOLF_SHOTS_DIR or GOLF_GOLFERS_DIR, else data/processed/'s. A missing directory is a
#   warning, not a failure. `golf-mcp answer-case < CASE.json` is the mcp family's runner, for
#   the recorder (docs/CONFORMANCE.md §4)

# Follow-up questions about a swing (needs the `llm` extra and a key — ADR-020)
python scripts/ask_swing.py <SESSION/SWING> "<question>" [--golf-mcp PATH]
python scripts/ask_swing.py --resume <CONVERSATION-ID> "<question>" [--golf-mcp PATH]
python scripts/ask_swing.py [--list | --show <CONVERSATION-ID>]
#   seeds from golf-mcp's get_swing, rendered as the coaching entry below renders it (since
#   M29 P17), then looks anything else up through golf-mcp's tools over stdio, with its
#   briefing and caveat (since M29 P16). golf-mcp is --golf-mcp, else GOLF_MCP, else
#   target/release; not built is exit 2, naming the cargo build.
#   The frozen results page's chat panel still calls frozen Python's tools in process
#   exit 0 answered · 1 answered with something flagged · 2 no answer

# One stored swing's coaching paragraph, as one JSON object (the `llm` extra and a key — M29 P17)
python -m golf_coach.feedback.coach --session <S> --swing <W> [--golf-mcp PATH]
                                    [--sessions-dir D] [--shots-dir D] [--model M]
#   reads the swing and the two caveat blocks through golf-mcp, with no registry, and writes the
#   paragraph api/pipeline.py's coaching call writes. ASCII JSON on stdout: {text, provenance},
#   provenance as analysis.json stores it, or {note}. The entry golf-lab analyze spawns (the M29
#   plan's D15); whether to coach at all is the caller's switch
#   exit 0 written · 2 a note: no key or extra, golf-mcp not built, no such or unanalyzed swing

# What each Claude request cost and did: the call log's summary (M43, ADR-036 §2–§4)
python -m golf_coach.llm_log summary [--since DATE] [--origin app|eval|all]
#   reads data/processed/llm_calls.jsonl, which the four Claude routes append to, one line per
#   API request, at the one place each makes it (clubs/lookup.py::_look_up,
#   feedback/coach.py::_write, feedback/conversation.py::_mirror, and since M45
#   clubs/lookup.py's find_gear as route gear_lookup): metadata only, priced from
#   measured usage with llm_prices.json. Per origin, route and requested model, and `app` unless
#   asked, so an eval never bills real use. What each number counts is llm_log's module
#   docstring. The coach eval's judge writes no line: its spend is on the eval's rows
#   (meta.judge_cost_usd), so `--origin eval` leaves it out. Needs no extra
#   exit 0, and a log not written yet says so

# The evals (M43, ADR-036 §5–§9; the `llm` extra, and a credential the SDK resolves or
# GOLF_ANTHROPIC_API_KEY). Every case is a paid call: a run is a command the user approves,
# never a test, and --approve-harness is the user's flag, never an agent's
python -m golf_coach.evals.runner --flow club_spec|coach_feedback --model M
                                  [--variant baseline|v<N>] [--reps N] [--limit K]
                                  [--concurrency N] [--timeout-s S] [--runs-dir DIR]
                                  [--approve-harness]
#   one flow's cases (evals/<flow>/) on one model through the real route's client= seam, graded,
#   into .claude/hillclimb/<flow>/<variant>/: results.jsonl, traces/ and errors.jsonl, resumed at
#   the (case, rep) key. A v<N> needs its change.md. The row and error shapes, the failure
#   classes, the backoff, the ceiling, the harness gate and the zeros that stop a run are the
#   module's docstring, and ADR-036's 2026-11-11 addendum where they are more exact than §5. The
#   coach flow reads each case through golf-mcp, so build it first
#   exit 0 every attempt scored · 1 an attempt failed · 2 refused before any request (the
#   harness gate among the reasons) · 3 stopped on a zero
python -m golf_coach.evals.runner --flow club_spec --findings DIR [--limit K]
#   grades that tree's finding files with no request (M45), club_spec only, in place of --model.
#   Exit 0 the tree graded · 1 a case the tree did not grade · 2 the flow grades no findings,
#   or DIR is not a tree
python -m golf_coach.evals.judge_sanity [--reps N] [--dry-run] [--golf-mcp PATH]
#   the coach judge's three must-fail paragraphs (empty, "I don't know", another swing's
#   coaching), into .claude/hillclimb/coach_feedback/_judge_sanity/. Rerun it after any change
#   to the judge (golf_coach.evals.coach_judge) and before the judge grades anything again
#   exit 0 every probe failed · 1 the judge passed one · 2 a row missing, or refused
python -m golf_coach.evals.coach_cases [--golf-mcp PATH]
#   rewrites evals/coach_feedback/sessions/ and cases.md from cases.json, through golf-mcp: a
#   recorder of the frozen engine (ADR-036 §1), byte-stable on a rerun. A brief that changes
#   stops every coach attempt until the user approves cases.md again
node "<claude-api skill base>/shared/evals/report/build-report-lite.mjs" .claude/hillclimb/<flow>/
#   report.html and trajectory/scores.tsv over every variant, which is a directory named
#   baseline or v<N> and nothing else (so _judge_sanity/ is not one).
#   It ships with the claude-api skill, not this repo, and the skill prints its base path per
#   session. It draws the headline metric alone, which on the coach is all_checks as graded, so
#   ADR-036's results addendum is what to read beside it

# Bring stored analyses up to the current engine (scripts/reanalyze.py's flags, M29 P27)
cargo run --release --bin golf-lab -- reanalyze [SESSION/SWING ...] [--all] [--player P]
                     [--dry-run] [--coaching] [--verbose] [--models DIR]
#   default targets: never analyzed, inputs re-uploaded since, or analysis_version < current,
#   or a shot an older screen parser read; photo entries re-run as run-shot --session does
#   pose and shots are cached, so an unchanged bundle re-runs in seconds. --video is refused

# Ball flight, typed or read off disk (scripts/simulate_flight.py's flags — M15 P7 and P10,
# ADR-027; in Rust since M29 P28, with --shots-dir, --sessions-dir and --golfers-dir of its own)
cargo run --release --bin golf-lab -- flight --ball-speed MPH --launch-angle DEG --spin RPM
                     [--launch-direction DEG] [--spin-axis DEG] [--altitude M] [--step S]
                     [--points N] [--verbose]
cargo run --release --bin golf-lab -- flight --gate [--altitude M] [--verbose]
cargo run --release --bin golf-lab -- flight --shots [--altitude M] [--step S]
cargo run --release --bin golf-lab -- flight --shot SHOT-ID [--points N] [--altitude M]
#   four modes, one at a time: a what-if you type, the validation gate, the whole shot store, one
#   stored shot in full
#   --shots joins each parsed shot to the swing it arrived with — that is where the club is — and
#   flies what it can; the refusals are the output, each with its reason and the case behind it
#   every carry prints with its clamp and with the gate's inverted ordering beside it
#   exit 0 a ball flew · 2 none did (a launch angle at the horizontal rolls; roll is out of scope)
#   over stored shots a refusal is a finding, so --shots exits 0; only an unknown --shot id is 2

# The frozen half of the oracle (base install — M19; frozen since M32, when the oracle moved to
# Rust and `golf-core rerecord` became what records the vectors — ADR-035 §3)
python scripts/conformance.py check [--id VECTOR-ID ...] [--max-diffs N] [-v]
#   the freeze: frozen Python against every engine vector, with each Rust re-record's declared
#   paths taken out of both sides. A pass says frozen Python still reproduces every value it
#   recorded — not that the vectors are right, which is `cargo test`'s to say now
python scripts/conformance.py run < vector.json    # vector in, serialized result out
python scripts/conformance.py list
python scripts/conformance.py regenerate --schemas-only | --format-only
#   the Python-owned schema roots, or the format table from CPython. The engine and stage
#   families are refused, exit 2: a rebuild from frozen Python would overwrite Rust's record
python scripts/conformance.py regenerate --screen-once
#   recorded the screen family from frozen Python and PaddleOCR, once (M34 P4: the `ocr` extra
#   and data/). It refuses with exit 2 whenever any screen vector exists, naming the Rust verb
python scripts/conformance.py regenerate --storage-once | --career-once
#   recorded the many-shot layer's two families from frozen Python, once each (M36 P2, P3). Each
#   refuses the same way whenever any of its family exists

# The Rust half — fourteen crates, and only one of them has a Python caller. `crates/trigger` is
# ball-strike detection and the clip-cutting rules around it (M20), and it is the one:
# `audio/trigger.py` pipes PCM to `golf-trigger`, for the frozen server; `golf-lab` calls it in
# process. `crates/capture` is the camera edge (M21).
# `crates/{contracts,analysis,feedback,core}` are the engine port (M22) — a second
# implementation of everything `analyze_swing_bundle` does. Its callers are `golf-core` and,
# since M29, `golf-lab` and `golf-mcp`; the phone app (M38) is next, and the frozen server's
# `api/pipeline.py` still calls `analysis/engine.py` until M40.
# Since M32 `golf-core` is also the recorder of `spec/vectors/` (`rerecord`, below), and
# `crates/contracts` holds the one module with no Python twin, the device capability model. `crates/pose` is the sidecar boundary
# (M23, ADR-033) and runs the other way round: it *spawns* Python, one warm
# `golf_coach.pose.worker` per pool slot, and speaks NDJSON to it. Its first caller is
# `golf_lab::pose` (M29 P22), whose cache rule and notes are `api/pipeline.py`'s; the frozen
# server still poses in-process. `crates/screen` (M34) is the launch-monitor screen
# reader: OCR boxes in, a stamped `ShotData` out, through the tie rule and a forked
# `profiles.json` that has the `Impact Position V` tile. It does no OCR; the phone brings Vision's
# boxes (M38), and the lab brings `ort`'s through `crates/ocr` (M29), which re-read and stamped
# the 13 stored shots at M29 P29, the two label-fix shots among them. `screen::golfer_warnings` is what a Rust surface shows a
# golfer: the warnings without `no tile found for`, which is about the layout, not the photo.
# `crates/pyfmt` (M34) is CPython's formatting, rounding, `repr`, `//`, Unicode and `sum`,
# solved once below `contracts`, `analysis`, `feedback`, `screen` and `storage`.
# `crates/storage` (M36) is the flat-file stores and the corpus reader: the manifest, the
# bundle, bag, golfer and shot stores, `read_corpus`, and `api/state.py`'s tolerant readers. With
# it came the career half of `crates/analysis` (baseline, dispersion, comparison, bag profile)
# and `golf-core`'s five career verbs above. Since M29 `golf-lab` and `golf-mcp` read and write
# through it too, and it gained `audio_io` (the strike cache) and `keypoints_io` (the keypoints
# file); only the frozen server still reads through Python's `storage/`. M37 added the graded profile across four crates,
# none of it with a Python twin: `contracts::strike` (the shapes and constants), `analysis::strike`
# (the per-shot judgments, and the builders that count them into grades and blends),
# `feedback::profile_rules` (`rank_profile` and `rank_player`, the strengths and weaknesses list)
# and `golf_core::profile` (`run_profile`, which joins the two because only `core` holds both),
# with `golf-core profile` above. M35 added the shot-first half across five crates:
# `contracts::shot_result` (`ShotResult`, no Python twin, written as `shot_analysis.json`),
# `analysis::engine::analyze_shot` (a shot measured and flown with no clip),
# `screen::tile_refusals` (a printed tile with no value, as `printed_blank` or `misread`),
# `storage`'s `session_meta` (the session cursors, an `intent` one beside player and club) and
# `flight_inputs` (`loft_for_club`), and `golf_core::run_shot`, which joins the screen's refusals
# to the engine because only `core` holds both. `cargo test` runs every vector family
# `conformance.py check` defers: audio against `trigger`, the format table against `pyfmt`,
# `contracts` and `screen`, all seven stages against `analysis`, the screen family against
# `screen`, the storage family against `storage`, the career family and its report text against
# `analysis` and `core`, the shot family against `core`'s `run_shot`, the profile family against
# `core`'s `run_profile`, the selection family against `core`'s `run_selection`, the mcp family
# against `golf-mcp`, every vector's shapes against `contracts`, and all 21 engine vectors
# **end to end** against `core`.
# M29 added three crates. `crates/ocr` is the lab's screen reader: a photo decoded
# (PNG through `image`, JPEG through a hand port of libjpeg-turbo, HEIC through ffmpeg), the
# screen found and rectified by hand ports of OpenCV's steps, and three of PaddleOCR's models
# (detection, textline orientation, recognition) run through `ort`, ONNX Runtime, into
# `screen::read`; it is the only crate that may reach `ort`. `crates/mcp` is `golf-mcp`, the MCP
# server on `rmcp`, with the standing caveats it serves to the Python LLM side as a resource
# (`golf_mcp::caveats`). `crates/lab` is `golf-lab`, the lab's verbs over `ocr`, `pose`,
# `trigger`, `storage` and `golf-core`'s seams: `ffmpeg` and `audio` (strikes), `pose`, `shot`,
# `pipeline` (the bundle up to the engine), `analyze`, `coach` and `report`, `reanalyze`,
# `analyze_keypoints`, `flight`, `import`, `build_vectors` and `import_export`, each module
# naming its twin. `mcp` and `lab` are shells like `core`, and nothing depends on either.
# `golf-core` gained `auto_windows` (the selection the lab runs), `run_bundle`, `serialize`,
# `textwrap` and `pyrepr` for them, and `analysis` gained the flight's validation gate, its
# `sample` and the flight model's altitude (`AtmosphereProfile`, `at_altitude`) for `golf-lab
# flight`. Each crate's `src/lib.rs` is the map of its modules, every one naming its twin, and
# `crates/lab/src/lib.rs` is the lab's.
# M42 added the fourteenth, `crates/impact`: where on the face the ball was struck, heel to toe,
# read off Full Swing's overhead impact replay in a Live Photo's clip, std only with no Python
# twin. `sharpest_frame` picks the frame a clip's grid is read from. `golf-lab` gained
# `read_impact` and `import-video` over it. `crates/screen` gained the `full_swing` profile and
# four opt-in parser rules (ADR-014's M42 addendum), and `contracts` `FieldSource` and two
# `ShotData` keys written only when set, `backspin` and `sidespin`, which no analysis reads.
# No MediaPipe in any of it: `crates/pose`'s tests drive a stub worker, and the real one is
# behind `GOLF_POSE_REAL_WORKER`.
cargo build --release          # api/pipeline.py needs this before it can detect a strike
cargo test
cargo run --bin golf-core -- run < vector.json   # the port's answer to one vector, on stdout —
#   the cross-language seam, diffed against `conformance.py run` at zero differences on all 21
#   until M32; since then the two differ by exactly the paths each vector's ledger declares
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/v17.json [--dry-run]
#   re-record the engine and stage families from the Rust core (M32, ADR-035 §3), and since M35
#   the shot family with them, because a shot case's numbers are the engine's. Rust's answer
#   is compared with each committed vector, and the whole run is refused on any difference the
#   declaration does not name; what is written is the committed file with only the declared
#   paths replaced, plus a `provenance.rerecords` entry saying which. A second run writes
#   nothing. --dry-run prints the report, which is what gets reviewed, never `git diff`
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/screen-v1.json [--dry-run]
#   the same verb on the screen family (M34): the declaration's `screen_parser_version` picks it,
#   and a screen declaration may also name the keys it removes
cargo run --release --bin golf-core -- rerecord --declare spec/declarations/career-v3.json [--dry-run]
#   the same verb on the storage and career families together (M36), and since M37 the profile
#   family after them, picked by `career_version`. v3 is M37's (every corpus entry carries its
#   shot); career-v1.json and career-v2.json are refused now, at the older versions
cargo run --bin golf-core -- parse-screen < spec/vectors/screen/corpus/2026-08-23-2.json
#   the screen reader's seam: a screen vector, or its `input`, in; the `ShotData` out, or `null`
#   for a failed read (exit 0). An unknown device exits 1. No Python end to diff it against
cargo run --release --bin golf-lab -- build-vectors [--sessions-dir D] [--golfers-dir D]
                     [--out DIR] [--dry-run]
#   new corpus and stage vectors per stored swing, and the real storage corpus, cut from data/
#   and recorded by Rust (oracle "rust"), every one verified before anything is written; a
#   vector is written only where no file is, and a committed one is refused by name, because
#   rerecord is the only re-writer (M29 P30, the M29 plan's D19). exit 0 every vector written
#   (or writable) · 1 some refused and the rest written · 2 nothing written
cargo test -p ocr -- --include-ignored
#   the OCR gate (M29 P7): the 13 stored bay photos read by crates/ocr, each shot held to the
#   screen vector parsed from PaddleOCR's boxes. This box only: data/, ffmpeg and the models.
#   The same command runs M42's Full Swing photo gate (crates/ocr/tests/full_swing.rs): the
#   six grid stills held to what each prints, read by eye, with no wrong value
cargo test --release -p golf-lab --test full_swing_clips -- --include-ignored
#   the Full Swing clip gate (M42 P14): the five grid clips' numbers, read off each one's
#   sharpest frame and held to the same table. CONFORMANCE §2 has both gates
python archive/trigger_replay.py [--sweep] [--concat] [--id SESSION/SWING]
golf-capture list [--formats]  # the cameras this host can see, with their identities
#   `no cameras` is a successful answer and exits 0 — it is also the only one this repo has
#   ever gotten back, because the build machine is a desktop with nothing plugged in
golf-pose run <clip> --out <dir> [--camera-id ID] [--variant V] [--python PATH] [--force]
#   one clip through the pool, written as `{camera_id}.keypoints.json`. `--out` is required and
#   replacing a file needs `--force`: a clip lives beside the keypoints file the Python
#   pipeline wrote, which is M23's only oracle, so the convenient default would overwrite it
golf-pose sweep <clip>... [--workers N] [--variant V] [--python PATH]
#   several clips through ONE pool of N workers, printing the rate and a digest per reply and
#   writing nothing — how `DEFAULT_POOL_SIZE` was measured (M23 P8)
python archive/pose_replay.py [--id SESSION/SWING] [--role ROLE] [--out DIR] [--shortest N]
                              [--sweep N,N,...] [--python PATH] [--variant V]
#   the stored corpus re-posed through `golf-pose` and diffed against the keypoints files on
#   disk — ~70 minutes for all 30, reporting a census (clips, frames, values, values
#   differing, worst delta) rather than a verdict. `--sweep` measures pool width instead
#   check, run and rerecord need `spec/` and nothing else — that is what committing the vectors
#   buys, and none of them reads data/
#   run is the cross-language seam: stdin to stdout, no Python in the loop but the reference
#   check exits 0 the freeze held · 1 a value frozen Python recorded moved, or a vector is stale
#   (below frozen v16, or above it without a ledger entry per version) · 2 no such vector.
#   Rules and coverage: docs/CONFORMANCE.md
```

One long-running service: the FastAPI upload server (`scripts/run_server.py`, M7 Phase 5), frozen
since M32, which serves the library, results, career and flight pages over what the Rust lab
writes. **Since M29 it writes nothing under `sessions/` or `shots/`** except by its worker's
startup recovery (above): the eight routes that did answer 410, naming the verb that replaced
each. The MCP server (M3; `golf-mcp` since M29) is not a service in the same sense — it speaks
stdio, so the MCP client launches it per connection and there is no port to bind. Its tools are
`crates/mcp/src/tools.rs`' table: the frozen server's, whose descriptions
(`contracts/tool_descriptions.py`) it carries word for word but one declared sentence, and M37's
`get_strike_profile`. Some are offered on any server and the rest only once a golfer registry is
configured; `simulate_flight` (M15 P17) is in the first group,
because a shot whose screen printed its own spin borrows nothing from a bag. No React UI
(M5); the static pages under `api/static/` — upload, library, results, career, flight — are what
stands in for it. The last is the only one that *draws*: `flight.html` projects the simulated
polyline onto a canvas in three views — a perspective tracer from behind the ball looking down the
target line, then a side elevation and a plan view — with the plan view's offline axis stretched by
a printed factor and the part of the path that read a held coefficient row dashed rather than
solid (M15 P15, P19). Only the two orthographic panels may be read off; the tracer's caption says
so, and it is the only animated thing anywhere in `api/static/`. What the launch monitor printed is drawn beside it — a hollow ring for the carry
it measured, a rule for where that carry falls in the plan view — and every simulated number the
screen printed a counterpart for carries the sentence saying whether the gap between them is an
error at all (M15 P16).

### The routes, precisely

The upload server's whole surface, from `api/app.py`. Every one is gated by the same shared-secret
dependency except the static mount, which is deliberately open because the page has to load before
anyone can type the secret into it. `tests/test_docs_truth.py` asserts this table names every route
the module declares, so a new endpoint fails the suite until it is listed here.

| Method | Route | What it is for |
|---|---|---|
| `POST` | `/api/uploads` | **Closed since M29 P32**: 410, naming `golf-lab import-export` and `golf-lab import-photos --into-session`. Was the only write a phone makes: one file with its role, slotted into a swing server-side. Refuses a 409 when the session cursor names no club (M9 P6). `?swing_id=` aims it at one swing instead, which is what makes a bad file *replaceable* rather than the start of a new swing |
| `GET` | `/api/sessions/current` | Which session today's uploads land in |
| `GET` | `/api/golfers` | Every known golfer — what lets the page tell a returning name from a new one |
| `GET` | `/api/clubs` | The club vocabulary and its categories, so the picker renders in one round trip (M9 P7) |
| `POST` | `/api/clubs/lookup` | What a named club *is* — catalogue first, a model on a miss, one call for a whole set. **Writes nothing**: saving is the bag route below, and the golfer confirming is what turns a proposal into a declaration (M12 P5, ADR-026 §5) |
| `GET` `POST` | `/api/sessions/current/golfer` | The golfer cursor: who the *next* swing belongs to. **`POST` closed since M29 P32**: 410, naming `import-photos --player` and `golf-core set-golfer` |
| `GET` `POST` | `/api/sessions/current/club` | The club cursor: what the *next* swing was hit with (M9 P4). **`POST` closed since M29 P32**: 410, naming `import-photos --club` and `golf-core set-club` |
| `GET` | `/api/golfers/{player_id}/career` | One golfer against their own history, plus their tempo and the metronome fitted to it — the route both the career page and the swing page read, so the two cannot disagree |
| `GET` | `/api/golfers/{player_id}/bag` | Every club this golfer has hit or declared, with what each one's history says or refuses (M9 P19) |
| `POST` `DELETE` | `/api/golfers/{player_id}/bag/{club}` | Declare or edit one slot, carrying the whole `ClubSpec`; removing retires it to the append-only shelf rather than deleting it. Confirming here is also what teaches the club catalogue (M9 P19, M12 P5, ADR-024, ADR-026) |
| `GET` | `/api/sessions` | Every session that holds a swing, newest first, with each swing's row. The library page's one round trip, and the only route that *enumerates* — before it, a swing outside today's session was reachable only by typing its results URL by hand |
| `GET` | `/api/sessions/{session_id}` | A session's swings and their analysis state — the 5 s status poll |
| `GET` | `/api/sessions/{session_id}/swings/{swing_id}` | One swing's stored result, plus the tempo plan derived at read time |
| `GET` | `/api/sessions/{session_id}/swings/{swing_id}/flight` | The simulated ball flight for that swing's shot — the path, the six `flight_*` numbers, what the launch monitor printed beside them, and the caveats none of it may be read without. **Flown at read time**, because `analysis.json` stores the numbers and not the path, and because the bag is editable: declaring a 3 wood's loft turns a refusal into a flight with no re-analysis. A shot the model cannot fly is a 200 carrying its reason — ten of the thirteen on disk are — and only a swing with no shot screen, or one never parsed, is a 404 (M15 P14) |
| `DELETE` | `/api/sessions/{session_id}/swings/{swing_id}` | **Closed since M29 P32**: 410, naming `golf-core delete-swing`. Removed one swing and its directory. The undo for a *phantom* — a corrective re-upload cannot replace a role a swing already has, so it opens a new swing, and a phantom missing both clips then swallows the next real shot's footage. Refused with 409 while a run is queued or in flight |
| `POST` | `/api/sessions/{session_id}/swings/{swing_id}/golfer` | **Closed since M29 P32**: 410, naming `golf-core set-golfer`. Re-attributed one swing; the repair path for a misfiled golfer |
| `POST` | `/api/sessions/{session_id}/swings/{swing_id}/club` | **Closed since M29 P32**: 410, naming `golf-core set-club`, which is now the club's **only** repair path. Retagged one swing, and deliberately per-swing — a session holds many clubs, so there is no bulk backfill (M9 P6, ADR-024 §5) |
| `POST` | `/api/sessions/{session_id}/swings/{swing_id}/mishit` | **Closed since M29 P32**: 410, naming `golf-core flag-mishit`. Confirmed, cleared, or reset (`null`) the mishit verdict on one swing's shot — the golfer's override of the automatic "carried far below this club's median" rule. Per-swing, no bulk backfill, `set_swing_club`'s shape. 409 when the swing has no shot screen (M16 P5, ADR-028) |
| `POST` | `/api/sessions/{session_id}/swings/{swing_id}/analyze` | **Closed since M29 P32**: 410, naming `golf-lab analyze`. Was the "Analyze anyway" override, for a bundle that will never be complete |
| `POST` | `/api/sessions/{session_id}/swings/{swing_id}/ask` | A follow-up question, continuing a conversation if one is given (ADR-020) |
| `GET` | `/api/sessions/{session_id}/swings/{swing_id}/conversation` | That swing's most recent conversation, rendered for display |
| `GET` | `/api/conversations/{conversation_id}` | One conversation by id, rendered for display |
| `GET` | `/api/sessions/{session_id}/swings/{swing_id}/video/{name}` | The aligned render, or one raw view when there was no second angle to align to |

Offline reference-data tooling (`archive/golfdb/`, archived at M29 by ADR-035 §5) is a separate
concern from the runtime: `fetch` → `ingest_labels` → `extract_pose` → `derive_pose_metrics`
→ `derive_reference`, plus the `bakeoff` / `tune_*` / `spot_check` harnesses. It produces the
committed benchmark aggregates and never runs in production. See [data/README.md](../data/README.md).

---

## 2. Module dependency — the seam, as built

The rule that keeps modules independent: **everything depends on `contracts/`, and modules
never import each other** (ADR-008).

```mermaid
flowchart TD
    C["contracts/ — shared Pydantic shapes"]

    CAP["capture/<br/>FileVideoSource"] --> C
    POSE["pose/<br/>estimator + overlay,<br/>sidecar worker (M23)"] --> C
    AUD["audio/<br/>decode port, Rust detector over a pipe"] --> C
    LMM["launch_monitor/<br/>mock, screen, composite"] --> C
    ANA["analysis/<br/>smoothing, phases, alignment,<br/>checkpoints, scoring, benchmarks"] --> C
    FB["feedback/<br/>rules"] --> C
    STO["storage/<br/>bundle, golfer + bag stores,<br/>career corpus reader,<br/>shot-to-swing flight-input join"] --> C
    CLB["clubs/<br/>committed catalogue,<br/>LLM specification lookup"] --> C

    API["api/ — upload server,<br/>pipeline, analysis worker"] --> C
    MCP["mcp/ — query, career, club + flight tools"] --> C

    API --> CAP
    API --> POSE
    API --> AUD
    API --> ANA
    API --> FB
    API --> LMM
    API --> STO
    API --> CLB

    MCP --> ANA
    MCP --> STO
    MCP --> LMM

    STO -. "load_analysis / load_state" .-> API
    MCP -. "load_analysis / load_state" .-> API

    CLI["scripts/ — run_server.py, ask_swing.py<br/>and the frozen conformance tooling"] --> API
    CLI --> CAP
    CLI --> POSE
    CLI --> AUD
    CLI --> ANA
    CLI --> FB
    CLI --> LMM
    CLI --> STO

    classDef built fill:#d4edda,stroke:#28a745,color:#155724;
    classDef stub fill:#f8d7da,stroke:#dc3545,color:#721c24;
    classDef shell fill:#cce5ff,stroke:#004085,color:#004085;
    class C,CAP,POSE,AUD,LMM,ANA,FB,CLI,STO,CLB built;
    class API,MCP shell;
```

This is the **Python** graph, frozen since M32 and what the frozen FastAPI server imports until M40.
Since M29 the lab's own entry points are Rust (the crates' paragraphs below), and `scripts/` keeps
only the server's launcher, the LLM's `ask_swing.py` and the frozen conformance tooling. Read it as
three layers: `contracts/` at the bottom, the modules depending on it and on nothing
else, and **two imperative shells** — `api/` and `mcp/` — reaching down across them. The earlier
version of this diagram drew every module with a single edge to `contracts/` and omitted `mcp/`
altogether, which made the shells invisible and the one rule-breaking edge below unfindable.

`storage/` and `api/` were stubs when this diagram was first drawn and are not any more —
M7 Phases 3 and 5 built the bundle store, the upload server and the background worker. `detection/`,
the last real stub, gated on M1.5, was deleted at M29 P34 with nothing to port.

**`audio/` is half-ported, and the split is the interesting part** (M20). Python still *decodes*
— `audio/ffmpeg.py` holds the container edit lists, the two `soun` tracks the face-on clips carry
and the `video_start_seconds` probe, and reaches ffmpeg through the `imageio-ffmpeg` wheel rather
than a system install. Rust *detects*: `audio/trigger.py` pipes raw PCM to `golf-trigger` and
parses an `AudioFile` back. The numpy detector that used to live here is **deleted**, per ADR-030's
2026-09-22 addendum — Python keeps only what does not translate, and a spectral flux detector is
portable arithmetic plus one FFT. A missing binary degrades exactly the way a missing extra does:
an older stored detection is kept and noted, never a silent fall back to the pose impact.
**Since M29 the lab decodes in Rust too**: `golf_lab::ffmpeg` runs a system ffmpeg as a
subprocess (`GOLF_FFMPEG`, else `PATH`; the M29 plan's D17), and `golf_lab::audio::audio_for`
keeps the cache rule and its notes. So `audio/ffmpeg.py` and the `imageio-ffmpeg` wheel serve only
the frozen server, until M40.

**Six of these modules now have a Rust counterpart, and the seam above is why the diagram does
not change** (M22). `crates/{contracts,analysis,feedback,core}` mirror `contracts/`, `analysis/`,
`feedback/rules.py` and the two calls `api/pipeline.py` makes between them — and the mirroring is
the point: ADR-008's rule is **compile-time** on the Rust side, because `crates/analysis` does not
list `crates/feedback` in its `Cargo.toml` and therefore cannot reach it, which is exactly the edge
`analysis/` may not have. That is what forced a fourth crate: something has to make both calls, and
`crates/core` is the counterpart of `api/pipeline.py`. Nothing in Python imports any of them. The
port conforms on all 21 committed vectors, and since M29 its callers are `golf-lab` and `golf-mcp`,
with the phone (M38) next. Both implementations stand until M40, and ADR-032 §7 says why the Python
is not deleted the way M20's detector was.

**`storage/` gained one in M36, and the cargo edges say what the diagram says.** `crates/storage`
mirrors the stores and the corpus reader, and depends on `crates/contracts` and `crates/pyfmt`
alone. It never reaches `crates/analysis`, and `analysis` never reaches it: the career half of
`crates/analysis` reads `contracts`' corpus shapes and nothing else. So the one crate holding the
stores, the aggregates and the report text together is `crates/core`, which depends on `storage`,
`analysis`, `feedback`, `screen`, `contracts` and `pyfmt`, and that is where the career verbs
live, `profile` among them since M37. Two edges below the diagram moved with it. `crates/contracts` now depends on `crates/pyfmt`
(for `str.lower()` and Python's `repr` in its validators' messages), which ADR-032's sixteenth
addendum records against §1, and `pyfmt` depends on nothing of ours. And **the dotted edge upward
has no Rust twin**: `api/state.py`'s tolerant readers are a module of `crates/storage` (`state`),
beside the corpus reader that calls them.

**M37's graded profile added modules, not crates, and the same edge decided where each went.** The
grades are `crates/analysis/src/strike.rs`: per-shot judgments that read a shot through
`capability`'s analysed view, and the builders that count them into each club's strike profile,
topic grades and blend, then pool them for the player. The strengths and weaknesses list is
`crates/feedback/src/profile_rules.rs`, which reads the career layer's dispersion and never
`analysis`, so `feedback` still depends on `contracts` and `pyfmt` alone (a test reads every
workspace manifest to hold that). Their shapes are `crates/contracts/src/strike.rs`. The grades and
the list do not feed each other (ADR-034 §5.7), and neither crate may reach the other, so
`crates/core/src/profile.rs::run_profile` joins them, as `build_feedback` sits beside
`analyze_swing_bundle`. None of the four has a Python twin, and each says so in its first lines.
`analysis::strike` reads no pose measurement, which a test pins (Decision 12 of the program plan:
mechanics is a separate panel). Since M50 a stored powder position joins the low-point grade, and
since M54 a stored towel position joins it beside that: `build_grades_with_towel` takes the towel
slice, and `stored_towel_positions` builds each with `TowelPosition::from_flag`. A clear with no
inches counts as ahead. A contact with no inches counts as behind. Unclear is not a miss.
`graded`, `graded_for_span` and `graded_for_window`, `golf-core profile`, and `get_strike_profile` all read
`stored_powder_positions` and `stored_towel_positions`. `run_profile` and
`run_profile_and_bag_profile_for_span` still pass empty slices: that is the profile the vectors
record. Low point's room is `n_shots + powder_strikes + towel_strikes`. `towel_strikes` is omitted
when zero.

**M29 added three crates, and the cargo edges say what each may reach.** `crates/ocr`, the lab's
screen reader, depends on `screen`, `contracts` and `pyfmt`, and is the **only crate that may
reach `ort`**: `crates/ocr/tests/ort_reach.rs` walks every manifest and fails if `contracts`,
`pyfmt`, `analysis`, `feedback`, `screen`, `storage` or `core` can, which keeps ONNX Runtime off
M38's `crates/app`. `crates/mcp` (`golf-mcp`) depends on `golf-core`, `storage`, `screen`,
`analysis`, `contracts` and `pyfmt`, with `rmcp` and `tokio`. `crates/lab` (`golf-lab`) depends on
`ocr`, `pose`, `trigger`, `storage`, `golf-core`, `analysis`, `feedback`, `screen`, `contracts`
and `pyfmt`, with `zip` for the phone's export. **Both are shells like `core`, and nothing depends
on either**, so a recorder that needs `golf-mcp`'s answers runs its binary (`golf-mcp answer-case`)
rather than linking it. Over the `golf-lab → golf-core` edge come the seams the lab must share with
the gates rather than copy: `VectorInput`, `run_bundle`, `auto_windows` (the swing selection the
selection family gates), `session`'s `analyse_entry` for photo entries, and `textwrap` and `pyrepr`
for the reports.

**M42 added a fourteenth crate, with one edge.** `crates/impact` depends on nothing, std only, and
decodes no video: frames arrive as RGB bytes, from `golf_lab::ffmpeg` on this box and from the
phone's own decoder once M38's `crates/app` calls it. **`golf-lab → impact` was its one edge**, and
since M46 `crates/app → impact` is the second, for the drill readers (below). `crates/ocr/tests/ort_reach.rs`
guards it, although it has no dependency to guard, because of that phone-side caller. `crates/lab` also took `image` (PNG only, already
in the lock through `ocr`) for a clip's grid frame and `read-impact`'s review images. The edge M42
did not add is as deliberate: **`is_lit` lives in `screen`**, where both hosts' boxes reach it, and
`crates/ocr` only measures the `TextBox.rgb` it reads. What a device reads from its replay rather
than its screen is a declaration in `contracts` (`capability::FieldSource`), and `screen::tile_refusals`
names such a field `misread` without looking for a tile, so `screen` holds no reference to `impact`.

**The drills are modules, not crates, and the edges decided where each piece went** (M46 and M47 for
the impact drill by STRIKEPRO tape, ADR-037; M44 for the low-point drill by foot powder, ADR-038; M54
for the towel method on that same low-point question). M44
generalized what the tape drill had into a core both drills share, with the tape's behaviour and stored
bytes unchanged. Each drill is split the way the graded profile is:
- **the shapes** are in `contracts`. `face_impact` and `low_point` are each question's one shape, with
  each method declaring what it sees, and each reader's version key, `TAPE_READER_VERSION`,
  `POWDER_READER_VERSION` and, since M54, `TOWEL_READER_VERSION` (2). `drill` holds the tape's strike and state and, since M44, the core: the
  `DrillRecord` and `DrillStateDoc` traits, the ladder's rhythm constants and the ids' spelling. `powder`
  holds the second drill's strike, its line, its state and the window table. `towel` holds the towel
  method's strike, its state and `TOWEL_WINDOWS_IN`;
- **the store** is `storage::drill_store`, `DrillStore<R, S>` over a drill's record and state, the tape's
  store its default, `PowderStore` the second, and `TowelStore` the third. The towel directory is
  `drills/<player_id>/low_point/towel/`. Powder stays `low_point/foot_powder/`;
- **the judgments** are in `analysis`. `drill` holds the tape's ladder, pattern and suggestions and,
  since M44, the ladder's rhythm both drills step by. `powder` derives inside a window, ball first and
  the estimated low point from a strike, and stores none of them. `towel` derives inside: a clear is
  inside every window, a contact farther behind than the window or with no inches is outside, and
  unclear is outside;
- **the words** are `feedback`'s `drill_rules`, `powder_rules` and `towel_rules`;
- **the readers** are `crates/impact`'s `tape`, `powder` and `towel`, std only. `powder` finds the line at any
  turn and turns the photo so it runs up it, scales by the next ball on it, takes the target's side off
  the line's first divot, and cuts a strip of a fixed size. On a line's later photo it reads the newest
  divot by registering the photo to the line's last strip (the whole line since P23b) on the turf with
  the soil left out (since P28b). That registration carries the side along the line, and a photo that
  does not register is a new line's. `towel::read_towel` takes RGB frames and answers contacted,
  cleared, or unclear. The crate still decodes no video. The drawn-frame gate is
  `crates/impact/tests/towel_synthetic.rs`; the real-clip gate is `crates/lab/tests/towel_real.rs`.

`crates/app` joins them on the phone, each drill a facade under `api/` (`drill`, `powder`, `towel`) with its
logic outside it. `api::powder` is the M44 plan's C15: a photo recorded, the pick's two taps and "No
divot", the clubs the drill runs on, a club's drill opened or given a fresh baseline, and the club's and
its category's progress views, each with the strip diagram in normalised coordinates and every word
Rust's. `app::powder::read_photo` is the phone's powder reader over `impact::powder`, and
`PowderIn.toward` carries the golfer's tap when asked which direction they were hitting in.
`store_towel_clip` fills the flag from `read_towel` when a frames pack sits beside the clip: magic
`TOWELFRM`, then width, height and count, then each RGB frame. The phone writes that pack at width
960. `count_towel_strike` is the call that moves the towel ladder; `store_towel_clip` leaves it.
Only Improve's prompted walk counts. Continuous and Record store. A multi-onset or silent clip is
left for the golfer (D9). `golf-lab`
joins them at the lab, with `read-tape` and `read-powder` (§1) and `import-export`'s merge, written once
over the three traits, including the towel's `clips/`. None of it has a Python twin or a vector family. Every strike carries the version
its reader was at, and the readers' gates are real photos or clips judged by eye (§5). **A drill is untracked**
(ADR-034 §3): nothing in either reaches the corpus or the baselines, and no divot
is written into `ShotData.low_point`. A powder position and a towel position join the low-point
grade.

**Low point is one switch** (M54). The switch id is `low_point` and the label is `Low point`. The
method is foot powder or towel, remembered in `.app/low_point.json` with the continuous setting.
Absent means foot powder and continuous off. The method sits on the switch and in Settings. With
towel selected, that ball asks for the towel clip, then the launch monitor, then the impact tape.
With foot powder selected, the order is unchanged. Rust builds the ask list. Dart renders it.

**Stored views over time are named windows** (M55). `golf_core::window::span_for_window`
turns All time, This day, Last week (today and the six local days before it) or Last month
(today and the twenty-nine), plus `now` and a local offset in minutes east of UTC, into
`Option<ProfileSpan>`. All time is `None`. A stamp at either end is inside. The phone's
default lives in `.app/time_window.json`; absent is All time. Profile, the club page's
shot list, tape progress and powder progress open at that default and may pick another
window for the visit; a visit pick does not write the file. `graded_profile`,
`list_sessions`, `drill_progress`, `category_progress`, `powder_progress` and
`powder_category_progress` stay the all-time reads. Compare takes any two windows,
including the same window twice, and withholds below 10 judged items, naming the short
side. Tape compares pattern spread; powder compares low-point spread; Profile compares
blend, topic grades, and a club's carry and offline dispersion. Record's strip is
**Today's performance**: this club's This day grades, shown whenever the club has anything
stored today, and a tap opens Profile on This day. The session clock no longer gates it.
`graded_profile_for_span` remains for callers that already use it. The ladder still scores
a baseline of 10, and Improve still shows that count. `golf-core profile` stays all time.
No version key moved.

**Record's tempo is `analysis::tempo`, and it is not a drill and not the trainer** (M51). The phone plays one cycle while Record is the page shown: a beep at the start, one at the top, one at contact, then the pause the schedule returns, then the same three again. Generic reads the `all/all/all` `p50` of `backswing_ms` and `downswing_ms` through `load_distribution`. Yours takes this golfer's `downswing_ms` samples — not stale, not outdated, inside `phases::POSSIBLE_DOWNSWING_S` — and the floor is `minimum_n("tempo_ratio", Center)`, read on the call. Below it the downswing is the latest measurement; at the floor and above it, the mean; the backswing is that downswing times the tour ratio. Pace is `PACE_PER_STEP` raised to the session's tap count, and a step that would leave the downswing window is refused rather than clamped. A missing distribution is no schedule (ADR-010 §2). Nothing is stored and no version key moves. `crates/app::tempo::pattern` reads that golfer's corpus, and `api::tempo::tempo_pattern` is the one call Dart makes: `TempoPattern` carries the four times, or none, and whether Yours exists. `TempoClock` (`app/lib/src/state/tempo_clock.dart`) schedules those numbers and does not format a duration. The toggle is `_TempoBar` on `app/lib/src/screens/record_screen.dart`, fixed between the scrolling cap and the capture frame and outside that frame: Tempo, and while it is on Generic, Yours when the schedule says it exists, and Slower and Faster. The shell passes `active` for whether Record is the page shown; leaving the tab pauses the cycle and leaves the toggle on, and opening the camera does not. Each beep is `Phone.playClick`, one buffer replayed by `TempoClick` in `PhoneChannel.swift`, and `Phone.setTempoPlayback` holds the audio session at playback while the toggle is on. `analysis/tempo_trainer.py` is a different module: it fits a plan to a swing that already happened, and the phone does not call it.

**M45 added `crates/gear`, and no new edge reaches `ort` or `golf-mcp`** (ADR-039). The workspace
holds sixteen crates: `crates/app` was the fifteenth and `gear` is the sixteenth. `crates/gear`
depends on `contracts`, `serde` and `serde_json` only, and only `crates/app` depends on it.
`MESH_VERSION` is the cache directory `<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh` and
not a sixth version key. There is no Python twin and no vector family. The crate doc
(`crates/gear/src/lib.rs`) is the list of shapes; what a reader of this section needs named:

- **The address frame** (`shaft::address_frame`): millimetres, `+y` up, the ground at `y = 0`, the
  shaft rising at the lie from the origin toward `+x`, the face along `+z`. For a right-handed
  club `+x` runs toe to heel. A left-handed player gets that mesh mirrored (`mirror_left_handed`:
  `z` to `-z`, winding reversed). `x` and the UVs stay, so a strike toward the toe still paints
  on the toe. The hand is the player's (`PlayerGear.handedness`, default right).
- **The face frame** (`head::FaceFrame`): origin at the face's centre, heel to toe and low to
  high, millimetres. `FaceFrame::strike` is where a strike's offsets land. `Lettering` is a named
  group, a UV rectangle and a size; Swift draws the words.
- **Heads and the rest of the mesh.** `shaft::ShaftAssembly` (shaft, ferrule, grip) from length,
  lie, material and the head's `Hosel` (`Hosel::PUTTER` on a putter, `Hosel::WOOD` the driver's
  top). `iron::IronHead` / `IronShape` (blade, cavity, players cavity, game improvement).
  `head::DrawnHead` is the mesh with its face frame and lettering. `wedge::WedgeHead` is an iron's
  blade at a wedge's proportions; `GRINDS` is recalled from makers' names rather than read off a
  page, and an unknown grind draws the standard sole. `putter::PutterHead` is a blade or a mallet.
  `wood::WoodHead` / `WoodShape` (`WoodShape::hosel`); a wood's volume comes from the finding's
  raw folder or the shape's typical figure. `bag::GolfBag` / `DrawnBag`: four shapes, whose
  definitions are `BagType`'s doc; `GolfBag::mouth_slots` is where each club stands;
  `DrawnBag::rest` is upright or leant onto the stand's legs. `ball::GolfBall` / `DrawnBall`,
  `BALL_DIAMETER_MM`, `DIMPLE_RANGE`, `TYPICAL_DIMPLES`. The print is `LetteringRole::Print`, a
  group of the cover's own triangles, and the ball view says when the dimple count is the typical
  one. A bag's typical opening counts are not said that way.
- **One club, the scene, the shelf, a scan.** `club::ClubDrawing` picks the finding's head shape
  or the slot's, and loft, lie and length from the spec or from `typical.json`
  (`typical::typical_table`, each value with its source). `scene::Scene` places the clubs in the
  bag and fanned out, and names a part the shapes refuse in `undrawn`. `Transform::matrix` is the
  placement that crosses the bridge. `shelf::Shelf` is the past clubs and balls, in its own frame,
  each named by the instant that names it. `fit::automatic_fit`, `nudged`, `fit_matrix`, `Nudge`
  and `ScanBox` fit a scanned head onto the drawn one. `budget.rs` holds the triangle budgets.
  `scan_fixture_obj` is the crate's first example mesh, the fixture a Simulator imports.

**Stints are `analysis::gear`, not the mesh crate.** `blocks_of` cuts a slot's history into the
blocks a drawer section is complete or absent on. A shot belongs to the bag entry, current or
retired, whose dates hold it; `CareerCorpus::retained` is that shelf. `SlotLink.continues` joins
two entries that are one physical club, and the shelf leaves the earlier one out.
`storage::gear_store::GearStore::set_continues` writes the link. An empty slot filled again at
the shelved loft returns that shelved entry under its own `recorded_at`
(`storage::bag_store::BagStore::put_back`, called by `set_bag_slot` before `set_entry`). The
stint leaves the shelf, and the re-tick is not what gets stored. `restore_entry` still copies
through `set_entry` and stamps a fresh `recorded_at`. A loft edit while the club is in the bag,
and `choose_club`'s swap into a full slot, still go through `set_entry`. The one already-split
club `bag_slots` rewrites is the 6-iron, and only when it came back into an empty slot. A
hand-typed return is dropped and `put_back` restores the shelved entry. A return chosen from a
finding keeps both entries, and `set_continues` names the shelved `recorded_at`. A second read
writes nothing. `storage::findings::PUSHED_FILE`
is `gear/findings.json`, the copy `gear-push` writes and the phone prefers when its revision is
newer. `contracts::gear::Finding::sources_for` is the per-field provenance the left drawer shows,
and a field with no source is absent.

**The phone's gear is `crates/app`, and Dart holds no golf.** `app` depends on `gear`. The facade
is `api::gear`; the bodies are `gear` (search and choose), `bag_scene` (the scene, and the mesh
cache above), `club_specs` (`club_view_specs`, `Finding::sources_for`, and `ball_sections`),
`club_stats` (`club_view_stats`, `impact_of`), `face_map` and `ball_view`. `request_gear` and
`gear_requests` are the ask and the lab's list. The drills' `stint_progress` and `stint_placed`
filter a drill to the club's stint. Scanning is `crate::scan` with four facade calls, and fitting
is four more, `crate::scan`'s fit among them. The kept database read is the pushed file beside
the bundle. A metric the Profile tab lists twice, a bias and its scatter, is keyed
`weakness-<metric>-2` on the second entry, so the first keeps the key it had.

**Screens, widgets, native.** Profile (`screens/profile_screen.dart`) is a fixed title and one
scroll (M53). The title row is the profile picture, the golfer's name and the search button, and
it stays put. A tap on the picture replaces it; the file is `<data root>/golfers/<player id>.photo.jpg`.
The scroll is the scoreboard, one line per club the bag carries (the head still, the club id and the blend
mean), the hand control, the ball, the bag's text row, and the 3D bag only after the
scroll reaches the end. Past clubs are not on this scroll. Settings opens them. That section is appended after the bag's text row, and the view is not
running while the section is off screen. `BagColumn` (`screens/bag_column.dart`) is that column.
Profile passes `editing` false, so it builds no pinned bag. The scene title and the shot sentence
stay on the opened club. The sentence that explains a grade, `ProfileView.preamble`, is the first
child of the player grades page. A past-club row, on the Settings page, shows that club's own head still. The
still is a PNG of the head's `.gmesh`, cached by that file's path (`widgets/head_still.dart`,
drawn by `HeadStill.swift`), and the picture is shown when the file is ready. A club with no head
node is the words alone, and a line with no mean omits it. Setup is the remaining `BagScreen`
(`screens/bag_screen.dart`): the same column, with Done, and `editing` left true, so Setup keeps
the ticks, the in-bag rows, the pinned bag and the shelf's live view, and a tap on that view
still opens the club. The club opened from Profile is the drawn
club (`ClubDrawing` in `screens/club_screen.dart`) over the grade body, with one drawer, the specs
drawer, and the Actual / Impact toggle. Setup's `ClubScreen` is that drawing filling the screen,
the same drawer. Profile, the club page, tape progress and powder progress each open at
the saved time window (M55, above); Settings holds that default. `screens/gear_pick_screen.dart` is `GearPickScreen`, `GearFindingScreen` and
`AskLabScreen`. `screens/ball_screen.dart` is the ball, opened from the bag's ball row.
`screens/scan_screen.dart` is the scan, opened from the club view's prompt, and
`screens/scan_fit_screen.dart` is opened from a kept scan's row. `widgets/gear_view.dart` is
`GearView`. A one-finger drag is a turntable: sideways spin at `degreesPerWidth` 180, and an up
or down drag tilts at a third of that rate and stops 30° from level. Dart holds the gesture
(`GearCamera.turnedBy`); Swift's `GearView.Camera` applies the same stop. Pinch, two-finger pan,
double-tap reset, and the tap that picks (`GearPick`) stay.
`GearViewController.place`, `paint` and `frame`, and `GearViewNode.hidden`, are what the bag and
the club send. `widgets/club_drawers.dart` holds `ClubSpecsDrawer`, `ClubStatsDrawer`,
`BallSpecsDrawer`, `BallStatsDrawer`, `GearDrawerBar` and `gearDrawerWidth`. The club screen opens
the specs drawer. The ball's stats drawer stays.
`widgets/number_tile.dart` is the number row, moved out of `profile_screen.dart`. `GolfCore`'s
gear calls are the search and the writes `AppModel` keeps (five writes), the three club-view
calls, `ballView`, the four scan calls and the four fit calls. The phone channel's `pickPhotos`
takes a `limit`, and `Phone.pickPhoto` is the one-photo path.

**Swift draws and does not decide.** `GearView.swift` is the `gear-view` platform view, channel
`golf/gear-view/<id>`. Its methods are `hit` (the tap's node), `place` (a node's `hidden` included),
`paint` and `frame` (the report's `painted`, `framed` and `paintErrors`), and `measure` and `fit`
(a node's `scan`). `GearLook.swift` beside it is materials, lettering and light, and `Overlay` /
`overlaid` for the strike paint. `ScanSource.swift` and `PhoneChannel`'s `scanSupport`,
`captureScan` and `pickScan` are the LiDAR check, the capture and the USDZ import. `app/tool/`
holds `gear_flow.sh` beside `gear_push.sh`, and `scan_fixture.sh` with `scan_fixture.swift`.
`app/integration_test/gear_flow_test.dart` is the scripted flow, in two stages.

**`pose/` gained a fourth entry point, and it is a shell rather than a module** (M23, ADR-033).
`pose/worker.py` is what `crates/pose` spawns — `python -m golf_coach.pose.worker`, a handshake
then one job line per clip — and it *orchestrates*: `capture.file.FileVideoSource` decodes,
`pose.estimator.estimate_pose` poses, `contracts.keypoints` is the shape it replies in. That import
of `capture` is the one **runtime** edge out of `pose/` into another module, taken lazily inside
`_open_clip` so an absent `vision` extra is reported as a handshake failure rather than as an
ImportError mid-job. Read it the way ADR-008's addendum reads `api` and `mcp` — a shell depending
downward, with the graph still acyclic and `analysis/` untouched — rather than as a module reaching
sideways; the type-only `capture.source.Frame` edge that addendum already records is unchanged, and
`tests/api/test_pipeline_imports.py` pins that all four `pose` modules still import without numpy,
cv2 or MediaPipe. Nothing in Python calls the worker: the frozen `api/pipeline.py` keeps calling
`estimate_pose` in-process, deliberately, because nothing here should route through Rust to reach a
Python function. Its first caller is Rust's, `golf_lab::pose` (M29 P22), which writes the
`{role}.keypoints.json` the worker refuses to through `storage::keypoints_io`.

**`audio/` is otherwise deliberately shaped exactly like `pose/`** (M11,
ADR-025): an I/O-edge adapter behind an extra (`audio`, on `imageio-ffmpeg`), producing a contract
shape, imported by the shells and by nothing in `analysis/`. The core receives **frame indices**
and never a waveform, which is what keeps it stdlib-only and keeps a base install passing every
analysis test. `tests/api/test_pipeline_imports.py` now holds `imageio_ffmpeg` alongside `fastapi`
and `anthropic` for exactly that reason.

**`clubs/` is newer still (M12, ADR-026), and it is the first module that answers a question about
the *equipment* rather than the swing.** Two modules and they are a cache and its miss path:
`catalogue.py` reads `club_catalogue.json`, a committed dictionary of specifications with
provenance per row — ADR-022's shape, the same one `ranges.json` and `golfdb_v1.json` take — and
`lookup.py` asks `claude-opus-5` what a named club is when the catalogue misses. It is the second
consumer of the `llm` extra after `feedback/coach.py` and deliberately mirrors its structure
without importing it: `anthropic` is imported inside a function, a `client=` seam lets tests assert
request and parse shape with no network, and an expected failure returns a note rather than
raising. ADR-008 forbids the shared copy, so what is duplicated is prose and the cost of drift is a
differently-worded sentence rather than a wrong number. `tests/api/test_pipeline_imports.py` holds
a pin for it beside the others.

**Nothing in `clubs/` writes the catalogue.** A lookup returns a proposal; `api/app.py` composes it with
`BagStore`, the golfer confirms it, and *that* is the write — which is also what teaches the
catalogue, so the second lookup of a confirmed club is a dictionary read and not an API call
(ADR-026 §5, §7). Since M45, `find_gear` in the same file is the prod gear lookup (route
`gear_lookup`). It writes no catalogue row. `golf-lab gear-lookup` writes the finding, and only
after `gear-check`. `look_up_club` and `look_up_set` are unchanged.

**`llm_log` and `evals/` are M43's, and they sit inside ADR-035 §1's LLM exception** (ADR-036, named
in clause 1 by ADR-035's M43 addendum). `llm_log.py` is the call log the three Claude routes write
(`clubs/lookup.py`, `feedback/coach.py`, `feedback/conversation.py`, and since M45 `find_gear` as
route `gear_lookup`), one line per API request at the
one place each route makes it. It imports `config.py` and the standard library and nothing from
`anthropic`, because `feedback/coach.py` imports it at module scope and must still import clean
without the `llm` extra (`tests/api/test_pipeline_imports.py`). A failed write is one line on
stderr and never changes what a route returns (ADR-036 §4). `golf_coach.evals` is the eval runner,
its two flows (`club_spec`, `coach_feedback`) and the coach judge. They call the real route
functions through their existing `client=` seams and import nothing in `golf_coach` beyond
`config.py`, `llm_log` and the LLM survivors, so they add nothing to what M40 cuts. The one
exception is `golf_coach.evals.coach_cases`, a recorder in ADR-035 §4's sense: it runs the frozen
engine once to write the committed coach cases, and nothing on the run path imports it.

**The dotted edges upward break the rule, knowingly:** `storage/corpus.py` and `mcp/query.py` both
import `api.state` for `load_analysis` / `load_state`, the tolerant readers for the two artifacts
an analysis run leaves behind. The alternative was a second copy of a tolerant reader, and a second
copy is one that drifts; the clean fix is moving those two functions down into
`storage/analysis_io.py`. Recorded in ADR-008's addenda, and in `docs/REFACTOR_LEDGER.md` so it is
not re-raised. The Rust port took the clean fix by construction (M36): the two readers sit inside
`crates/storage`, so the edge is not carried over.

Not drawn, because they are not runtime edges: `pose/` (and `detection/`, until M29 deleted it) annotate with
`capture.source.Frame` under `if TYPE_CHECKING:`. `Frame` holds a numpy image and so cannot live
in `contracts/`; keeping the import type-only is what lets those modules be imported without the
ML stack, pinned by `tests/api/test_pipeline_imports.py`.

**The load-bearing consequence:** because consumers depend on the contract rather than the
producer, the entire analysis core installs and tests with **no ML dependencies at all**. It
is pure-Python/stdlib by rule (ADR-008), which is why the test suite runs on
`pip install -e '.[dev]'`. It is also what let a shot source nobody planned for — OCR of a
simulator screen (ADR-014) — arrive as one new adapter rather than a rewrite.

`api/` was the orchestrator it was meant to be: the bundle pipeline lives in `api/pipeline.py`,
and until M29 `scripts/analyze_bundle.py` was a presentation layer over it (M7 Phase 5), so the
worker and the CLI ran the *same* code. **Since M29 the lab's pipeline is `golf-lab`'s** (§1), and
`api/pipeline.py` serves only the frozen server's worker until M40. `pipeline.py` still imports no
web framework, pinned by `tests/api/test_pipeline_imports.py`: the pin stands, though the offline
CLI it protected is Rust now.

### Interface contracts (key data shapes)

| Interface | From → To | Data Shape | Built? |
|-----------|-----------|------------|--------|
| Keypoints | Pose → Analysis | `List[FrameKeypoints]` — 33 landmarks per frame with x, y, z, visibility | ✅ |
| Detections | Detection → Analysis | `List[FrameDetections]` — bounding boxes + class (club_head, ball) per frame | contract only; its producer, `detection/`, was deleted at M29 P34 |
| Ball strikes | Audio → Analysis | `list[int]` — the frames a strike was heard on, in each clip's **own** numbering, decoded from `AudioFile` and passed to `analyze_swing_bundle` as `face_on_strikes` / `down_the_line_strikes`. Indices rather than a waveform is the whole seam: `analysis/` stays stdlib-only (ADR-025). The sample→frame conversion happens in `api/pipeline.py` and subtracts the clip's `video_start_s`, because a sample index is a time on the container's presentation clock and a frame index is not | ✅ |
| Shot Data | Launch monitor → Analysis | `ShotData` — club_speed, ball_speed, launch_angle, spin_rate, club_face_angle, club_path, smash_factor, distances, plus `provenance` (confidence + audit trail) for sources that *infer* metrics rather than receive them (ADR-014) | ✅ produced, not consumed |
| Swing Result | Analysis → Feedback | `SwingResult` — phases, checkpoint scores with tour percentiles, mechanics/outcome/overall scores, `unscored` entries carrying a reason, judged `intent` | ✅ (`outcome_score` always `None`) |
| Feedback | Feedback → UI | `FeedbackPayload` — overall score, ranked tips with severity, headline | ✅ produced and rendered by `api/static/results.html` |
| Reference | Benchmarks → Analysis | `ranges.json` bands + `golfdb_v1.json` distributions, both with provenance | ✅ |
| Shot result | Analysis → Storage (Rust only) | `ShotResult` — one shot analysed with no clip: the shot as stored, its shot and flight `measurements`, its `unscored` entries (the screen's `printed_blank` and `misread`, then the flight's), the `intent` it was analysed under, and the photo it was computed from (M35, `crates/contracts/src/shot_result.rs`). Never carried in a `SwingResult`, because frozen Python reads `analysis.json` with a closed `UnscoredReason` | ✅ produced by `golf-core run-shot` as `shot_analysis.json`, read by Rust's `read_corpus`; no Python twin |
| Career corpus | Storage → Analysis | `CareerCorpus` — one golfer's distinct swings with their `Measurement`s, the honest per-metric `n`, and every excluded swing with its reason. In Rust since M37 each entry also carries its artifact's `shot` and the shot side of its `unscored` (`CorpusSwing.shot`, `.shot_unscored`, written only when set; `CAREER_VERSION` 3), so a topic grade can ask what the device printed per shot | ✅ produced, not yet consumed (career mode step 4) |
| Graded profile | Analysis + Feedback → UI (Rust only) | `GradedProfile` — per club a `GradedClub { grades, list }` (the `StrikeProfile`, each topic's `TopicGrade` with its Wilson `Share` or the count it falls short by, the blend with what it averaged and excluded) and the same for the player, from `golf_core::profile::run_profile` (M37, `crates/contracts/src/strike.rs`). No schema: it is computed, never opened off disk | ✅ produced by `golf-core profile`, and read by `golf-mcp`'s `get_strike_profile` since M29 P15 (M38's phone next); no Python twin |
| Bag profile | Storage → Analysis → UI/MCP | `BagProfile` / `ClubProfile` — the same corpus narrowed to one club, with `n_swings` and `n_shots` deliberately kept apart, because a clip filmed without a screen photo is history that carries no distance (M9 P14) | ✅ built and read by three surfaces: `golf-core club-profile`, the bag page and two MCP tools |
| Club specification | Clubs → Storage → UI/MCP | `ClubSpec` — one slot of one manufacturer's model, as published: loft, lie, length, head, shaft and grip, keyed `(make, model, model_year, club)`. `BagEntry` **inherits** it, so a bag entry *is* a specification rather than five fields beside one (M12 P2). Every field is optional and a refusal stays `None` — blank renders blank and never zero, which is ADR-010 §2 at the lookup boundary (ADR-026 §6) | ✅ produced by `clubs/`, stored by `storage/bag_store.py`, rendered by the bag page |

---

## 3. Analysis internals — one `analyze_swing` call

The part with the most engineering in it. Pure functions on contracts, no I/O. Since M35 the Rust
engine has a second entry beside this one, `analyze_shot`, for a shot with no clip; it is the last
subsection below.

```mermaid
sequenceDiagram
    actor Caller as golf-lab analyze-keypoints
    participant Eng as engine.analyze_swing
    participant Sm as smoothing
    participant Ph as phases.segment_phases
    participant Chk as checkpoints.mechanics
    participant Bench as benchmarks
    participant FB as feedback.build_feedback

    Caller->>Eng: analyze_swing(keypoints, intent)
    Eng->>Sm: smooth_keypoints(window=5)
    Sm-->>Eng: denoised timeline
    Eng->>Ph: segment_phases(smoothed)
    Ph->>Ph: _top_and_impact() — median 2 / 1 frames error
    Ph->>Ph: _motion_start() — quiet run = 0.25 x downswing
    Note over Ph: fails on ~14% of clips -><br/>bounded estimate, detected=False
    Ph-->>Eng: 6 PhaseSegments (ADDRESS carries `detected`)

    Eng->>Chk: evaluate_tempo / head_sway / finish_balance
    Chk->>Bench: resolve_range(checkpoint, club, profile)
    alt band found
        Bench-->>Chk: ResolvedRange(low, high, source)
        Chk->>Bench: percentile_of(...) — informational only
        Chk-->>Eng: CheckpointScore + percentile
    else no band, or boundary was estimated
        Chk-->>Eng: CheckpointOutcome(reason) — named *and explained* in `unscored`
    end
    Eng-->>Caller: SwingResult
    Caller->>FB: build_feedback(result)
    FB->>FB: rank failures by score, passes by percentile tail
    FB-->>Caller: FeedbackPayload(headline, ranked tips)
```

**Two rules worth knowing before changing anything here:**

1. **A missing benchmark yields no score, never a wrong one** (ADR-010 §2). Checkpoints drop
   out and are named in `SwingResult.unscored`; `overall_score` is a mean over survivors and
   is deliberately *not* penalised. Each entry carries **why** it dropped
   (`contracts/unscored.py`), which is what lets `feedback` tell a golfer whose clip was
   unreadable to shoot it again and a golfer whose swing measured fine to pick a golfer instead
   — read `refilming_helps`, never the checkpoint name (ADR-010 addendum, 2026-08-19).
2. **Percentiles never touch the scoring path** (ADR-010 addendum, 2026-08-04). They are
   informational, drawn from the same stratum the band was cut from. A test blinds the
   evaluators to the distributions and asserts `score`/`passed` do not move.
3. **One finding reaches back into a score after `analyze_swing` has returned, and only one**
   (M11 P8, ADR-025). The sequence above is a single clip and nothing in it can see a wrong phase
   instant — `phases.py` reports a late top as detected and is not wrong to. `analyze_swing_bundle`
   can, once *both* clips are anchored on a ball strike they both heard: the two downswings then
   measure one interval in real time, the shorter one is the late top, and the checkpoints timed
   from it (`contracts.checkpoints.CONTRADICTED_BY_A_LATE_TOP`, currently `tempo` alone) are
   **withdrawn** into `unscored` with reason `CROSS_VIEW_CONTRADICTED`. Withdrawn, not restated:
   the alignment knows what the ratio reads on the corrected top, but a score whose number came
   from the warp and whose band came from the engine is the wrong-score rule 1 refuses. This is
   the *only* path by which the second camera reaches `overall_score`, and it does so by removing
   a number rather than contributing one.

### What is measured, and what the numbers mean

Six checkpoints, all from a single face-on camera, all with bands derived from GolfDB tour
swings rather than eyeballed. Which ones ship is declared in
`src/golf_coach/contracts/checkpoints.py` (`CHECKPOINT_REGISTRY`) — the engine walks it, and
`contracts/caveats.py` builds the text it hands a model out of the same tuple. Current band values
live in `src/golf_coach/analysis/benchmarks/ranges.json` — **read them there, not from a doc**,
since they have been re-derived three times and each `source` string carries full provenance.

| Checkpoint | What it measures | Band | Band source |
|---|---|---|---|
| `tempo` | backswing : downswing duration ratio | two-sided | p10–p90 of 1,399 tour swings, 246 golfers |
| `head_sway` | lateral head travel to impact, shoulder-width normalized | one-sided | p90 of 458 face-on tour swings, 122 golfers |
| `finish_balance` | post-impact settle, shoulder-width normalized | one-sided | p90 of 458 face-on tour swings, 122 golfers |
| `hip_sway` | lateral hip travel to impact, shoulder-width normalized | **two-sided** | p10–p90 of 458 face-on tour swings, 122 golfers |
| `hip_shift_at_top` | lateral hip travel to the top, shoulder-width normalized | one-sided | p90 of 458 face-on tour swings, 122 golfers |
| `head_stays_back` | head-behind-hips separation gained, address to impact | **two-sided**, signed | p10–p90 of 458 face-on tour swings, 122 golfers |

**Three of the six are two-sided, and that is a measured choice rather than a default.** `hip_sway`
is not "less is better": the tour p10 is 0.14, so 90% of tour swings move the hips *further* than
that, and too little lateral movement fails just as too much does. `hip_shift_at_top` is one-sided
for a different reason again — not because less is better, but because its p10 (0.015) sits below
the pipeline's own measurement error (0.053), so a lower edge would split golfers this instrument
cannot tell apart. The rule is in the ADR-010 addendum of 2026-08-12: assert a band edge only where
it clears the instrument. Consumers must read `one_sided` before calling a low number good.

`head_stays_back` is the odd one: its band is **negative** on both edges, because the quantity is
signed in a right-handed camera frame. It is also the only checkpoint that needs to know *who*
swung — a face-on camera sees a left-handed swing mirrored — so a swing with no golfer attributed
carries it in `unscored` with reason `NO_HANDEDNESS` rather than scored on a guess.

Phase-instant accuracy against 461 hand-annotated clips: **top 2 frames, impact 1 frame,
address 7 frames** (median). Address is the known weak instant — see
[M4_ADDRESS_DETECTION.md](M4_ADDRESS_DETECTION.md).

### Where the swing sits in the tour population — recorded, spoken, never scored

Alongside the checkpoints, the engine records **population placements**: how unusual the six
metrics are *as a combination*, and how far the motion sits from the tour shape both inside the
fitted subspace and off it. Which ones ship is declared in
`src/golf_coach/contracts/placements.py` (`POPULATION_PLACEMENT_REGISTRY`) — `analysis/engine.py`
takes each name and unit from it, `contracts/caveats.py` builds its warning prose from the same
tuple, and `benchmarks/trajectory.py` keys its two committed artifacts on its view strings. Do not
write the list or its size into a sentence; derive it.

They ride on `SwingResult.measurements`, never on `checkpoint_scores`, so **no placement can move
`overall_score`** — the same firewall §3's rule 2 puts around percentiles, for a stronger reason:
the corpus behind them is entirely tour professionals, so they know the shape of swings that work
and nothing about swings that do not. *Unusual is not bad.*

What is new as of 2026-08-17 is not the numbers but the **policy for saying them**, which
[ADR-022's third addendum](decisions/022-learned-artifacts-as-committed-data.md) states in full: a
placement is context and never a headline, it earns a clause only when it sharpens a finding
already being named, and an uncalibrated one is labelled on the line that carries it. Two of them
are residuals whose exceedance rate was never validated — `PlacementSpec.calibrated` is the field
that says which, and `tests/test_docs_truth.py` fails if the prose and the flag disagree.

Both consumers of that prose get it from one place: `feedback/coach.py` renders the placements into
the coaching brief, and `mcp/query.py` ships them as `SwingView.population` — one of the two parts
of `measurements` that keep their `detail` string, because for a placement that string is not
provenance but meaning.

The other is `SwingView.simulated`, and it is the same split made for the opposite reason (M15
P17). A `model:`-sourced measurement — ADR-027's ball flight is the only family today — loses more
than meaning when it is flattened to a float: it loses the fact that **nothing measured it**, and
lands in a payload whose field description opens *"quantities measured off this swing"*. Membership
is decided by `Measurement.source` through `contracts.career.MODEL_SOURCE_PREFIX` rather than by a
name prefix, so a second model's numbers are split out the day they exist rather than the day
someone notices.

Deferred by physics, not by schedule: spine tilt and forward bend foreshorten to ≈0 face-on;
hip rotation, X-factor and kinematic sequence need 3D; swing plane and club path need
detection (M2); face angle and ball flight need the launch monitor. See ADR-011 and
[FLOW.md](FLOW.md).

### The tempo trainer — the one output that asks for a swing back

Everything above judges a swing that already happened. `analysis/tempo_trainer.py` is the
exception: `build_tempo_plan(phases)` turns the tour's own durations into a beat sequence a
golfer swings *to*, because "Tempo too quick" is the one verdict on the panel with no next move
attached to it ([ADR-023](decisions/023-tempo-training-and-absolute-swing-durations.md)). The phone does not play this plan. Record's cycle is `analysis::tempo` (M51, §2), and this trainer stays as it is.

It is **derived at read time, not stored**. `api/state.py::resolve_tempo_plan` builds it from the
stored `phases` and `api/app.py::swing_detail` sends it beside the result — so it works on swings
analyzed before it existed, and `SwingResult` did not change shape. The results page decides
whether to show it, because the page holds the verdict; the server decides what the beats are,
because a page recomputing them would print a tempo nobody is hearing.

**Two scopes, one builder, and no anchor guard.** `build_career_tempo(corpus)` fits the same
trainer to a whole golfer rather than one swing, and rides on the career route (ADR-023's second
addendum). It layers what it knows by what the layer is allowed to assert: the per-swing readings
are measurements and print at any `n`; the typical values are `PersonalBaseline`'s guarded means
and are `None` until `CENTER` lifts; the target is a `TempoPlan` whose `anchor` degrades career
mean → latest swing → tour median, and both rungs now select on the same `downswing_ms` the builder
fits to. Both scopes go through `build_tempo_plan_for`, so there is exactly one place an anchor is
chosen and a pace is fitted.

**Nothing stands between a measured downswing and the target built on it.** The p10–p90 check that
used to hand back the tour median for an out-of-range anchor is *deleted*, not swapped onto the
other half (M13 P2): under this anchor the downswing is the given and never the fault, so refusing
one would mean prescribing a stranger's swing. What replaced it is a statement and an offer —
`downswing_in_tour_range` says the anchor sits outside the reference range, `in_range_pace` carries
the nearest edge as a pace, and the golfer opts in or does not. The anchor is still read back off
the built plan rather than decided beside it; that read-back can no longer fire, and stays because
it is what stops a second copy of the anchor rule appearing one layer up.

On the client, the metronome itself is `api/static/tempo.js`, one `<script src>` shared by the
results and career pages; each page keeps its own framing prose, since the two are answering
different questions.

**Two beat patterns ship and neither is a rendering of the other.** No single pulse marks both the
top and impact — the intervals differ by ~3.4x — so `GRID` snaps the backswing to a whole number of
downswing-length ticks (steady and loopable, ratio rounded) and `CUES` plays three tones at the
exact medians (true ratio, silent through the backswing). They carry different durations and
different ratios, which is why those sit on `BeatPattern` rather than on `TempoPlan`.

**The target follows the golfer, via their own downswing.** Swing speed does change swing duration
— LPGA against PGA, driver only, the backswing runs 1001 ms against 834 and the downswing 267
against 234 — so a single tour-median target would hand a slower golfer a faster golfer's swing.
Club is *not* that axis (between-club sd 6.9 ms): a longer club lengthens the lever rather than
speeding the rotation. Anchoring to a measured half captures the effect with no club-head speed
involved, which is necessary as well as convenient — every stored shot reads a smash factor below
1.0, so no usable speed exists. **Which half was reversed on 2026-09-02** (M13, ADR-023's third
addendum, reversing its 2026-08-20 one): the downswing is what a golfer *feels* — it is how hard
they swung — and the backswing is what they can deliberately change, so `anchor_downswing_ms` is
read off the swing and `anchor_backswing_ms` is prescribed from it at the tour ratio. The ratio
always stays the tour's; only the anchor's length moves. `TempoPlan.anchored` says whether a
measurement or the tour median was used.

**The tempo verdict prescribes the same backswing, and derives it separately.** `evaluate_tempo`
prints *"your downswing was 384 ms; at the tour ratio that wants a 1044-1808 ms backswing, and
yours was 868"* — both edges are the resolved band times the observed downswing, so the printed
backswing sits inside the printed range exactly when the ratio passes. It does not read a
`TempoPlan`: `checkpoints/` may not, the plan is built at read time and the verdict is stored, and
the two would then have to agree about a swing analysed months apart. They agree anyway because
both multiply the golfer's own downswing by a tour ratio — the plan by the median of the two
duration rows, the verdict by the `tempo_ratio` band's two edges, which today bracket it.

**The fit rides on `TempoPlan.pace`, not on the beats.** `pace` is `anchor_downswing_ms` over the
tour median downswing; patterns are always the tour reference and a renderer multiplies by it — one
place applies it, and the page's pace slider opens at that value rather than a neutral 100%, so the
control shows the fitted decision and dragging it overrides cleanly. Its range is
`phases.POSSIBLE_DOWNSWING_S` over that median, rounded outward: every downswing the segmenter
admits on its own can be opened on, so a fitted pace is shown rather than clamped. The constant is
public for exactly that pin, and `wire()` still clamps as a backstop, because the matching route
admits a descent outside the band when the other view vouches for it (M13 P3). See ADR-023's
addenda.

The targets come from two distribution rows added to `golfdb_v1.json` — `backswing_ms` and
`downswing_ms`, the halves `tempo_ratio` was always built from and then divided away. Both are also
recorded on `SwingResult.measurements` and **judged by nothing**: no band, no checkpoint, no
placement, because tempo is scored once already. Read the numbers from the artifact, not from here.
Those two rows carry their own `Distribution.provenance`, because their inclusion rule is not the
one the file's `dataset` block describes.

### What the launch monitor contributes — measured, and judged by no band

The other half of `measurements` comes off the shot rather than the pose.
`analysis/shot_measure.py`'s `SHOT_MEASUREMENTS` is the registry — read the membership there, not
from here — and M9 more than tripled it, because the tag it needed finally exists.

**A distance is only poolable once a swing says which club hit it.** A carry averaged over a driver
and a sand wedge is not a noisy estimate of something real, it is the mean of two different
questions, which is why `carry_distance_yds` sat unregistered through M6.5 despite being the most
obviously useful number the HD Golf screen prints. `SwingManifest.club` (M9 P4) is what unblocked
it, and the distances, the two launch conditions and the start-line projection followed in P8–P10.

**None of them is scored.** No band exists for how far a golfer *should* hit a club, and
[ADR-010](decisions/010-benchmark-ranges.md) has gated per-club bands twice and cut none — so every
one of these rides on `measurements` and reaches no `checkpoint_scores` entry. `overall_score` is
byte-identical on every stored swing across all four bumps that added them (`7 -> 8` through
`9 -> 10`; the reasoning is on `ANALYSIS_VERSION` in `contracts/swing.py`).

**A dispersion target is not a band, and the distinction is the whole point.** Career mode's
`METRIC_TARGETS` (`contracts/dispersion.py`) gives the two lateral degrees and
`start_line_offline_yds` a target of `0.0` — straight is straight **by geometry**, not by a
population — so a repeatable miss can be told from a scattered one. The distances get no target at
all, and that absence is deliberate: it is the one thing here no measurement can supply.

**A topped shot is held out of the two distance averages, and only those** (M16, ADR-028).
`MISHIT_EXCLUDED_METRICS` in `contracts/mishit.py` is the frozenset — `carry_distance_yds` and
`total_distance_yds`. A carry below half its club's own median is flagged automatically by
`storage/corpus.py::_flag_auto_mishits`, which runs in `read_corpus` after the swings are grouped
by club and **before** `count_metrics`, so the flag is set when the sample count is taken; the
golfer confirms or clears any shot through `POST …/mishit` and the manual verdict wins. The
exclusion itself is one clause in `CorpusSwing.artifact_key` — it returns `None` for those two
metrics on a mishit, the same shape as the flagged-parse skip beside it, so the printed `n` and the
pooled `n` cannot disagree. Ball speed, launch, offline and every pose checkpoint still count the
shot; the swing was real and only its distance is meaningless. Every held-out shot is counted on
`ClubProfile.mishits`, named in `mishit_refs`, and caveated in the golfer's own briefing. No
`ANALYSIS_VERSION` bump — the aggregates are computed live from the corpus and nothing in
`analysis.json` changes.

### What a model contributes — simulated, and named apart from everything measured

A third family joined `measurements` in M15 P11: the ball's simulated flight.
`analysis/flight_measure.py`'s `FLIGHT_MEASUREMENTS` is the registry — read the membership there —
and it is the first entry in `measurements` that is not a reading of anything. Its
`Measurement.source` says so: `model:flight_v1`, versioned with the coefficient artifact it
evaluates, beside `pose:face_on`, `launch_monitor:*` and `population:golfdb`.

**Every name is prefixed `flight_`, and that prefix is load-bearing.** `analysis/baseline.py`'s
`pooled_samples` groups by name, so a simulated carry sharing `carry_distance_yds` would build a
personal mean over a mixture of a measurement and a model output — the hazard
[ADR-027](decisions/027-ball-flight-simulation.md) §Decision 6 exists to prevent, and the same one
ADR-022 met when the down-the-line trajectory model needed its own names.

**A flight dedupes on the shot photo, not on the swing.** `contracts/career.py`'s
`KNOWN_SOURCE_PREFIXES` is where a provenance is registered and `CorpusSwing.artifact_key` is the
single definition of the rule; M15 P12 mapped `model:` onto the **shot photo's** identity, because
the integrator is fed that tile's launch conditions and nothing the body did — so two swings
sharing one photo are one flight, and a parse flagged under ADR-014 takes the flight down with it.
`population:golfdb` is still unregistered, by decision rather than by omission: see the note beside
that tuple, and ADR-022's fourth addendum.

**On the corpus as it stands that key is unobservable, and a reader should know it before trusting
it.** M15 P13 put every stored swing on `ANALYSIS_VERSION` 15, and no two *distinct* swings in it
share a shot photo — the only repeated photo sits under three directories `read_corpus` already
collapses as re-uploads of one clip — so `model:{photo}` and the `swing:{ref}` fallback partition
this corpus identically and the honest `n` would be the same either way. What the registration buys
today is the other half: `artifact_key` returns `None` for a parse flagged under ADR-014, and the
fallback has no such rule. `golf-core career-corpus` prints the per-metric `n` this all feeds.

**Two of the six record conditionally, and both conditions are the same rule.** One provenance per
name: `flight_landing_offline_yds` is withheld unless the spin axis resolved, because a flight drawn
in the vertical plane lands at `carry × sin(start line)` and that is `start_line_offline_yds`
already; and `flight_spin_rpm` records only a *solved* spin, because a printed one is the launch
monitor's reading rather than the model's output. The flight is simulated either way.

**Which printed number a simulated one may be set beside is decided once**, in
`analysis/flight_measure.py`'s `compare_to_printed` — the flight route serves it as `comparison`
and `golf-lab flight --shot` prints the same rows, so the page derives no pairing of its
own. There are two pairs and neither is a validation: the carry is a check only where the screen
printed the *spin* (elsewhere the printed carry is the spin solve's own input and the flight
reproduces it by construction), and the two offlines are where the ball started against where it
finished. The other four simulated numbers have no printed counterpart at all. Each row carries
`comparable` and a `reading` that says which kind of non-check it is, because two numbers side by
side without that sentence read as a validation (M15 P16, ADR-027's 2026-09-06e addendum).

**A refused flight is reported and never coached.** `SwingResult.unscored` carries it — one entry
for the flight, a second for a refused axis — with a reason from
`contracts/unscored.py`'s `INFERENCE_REASONS`, none of which `refilming_helps`. Nothing here is a
checkpoint: no band, no `ranges.json` row, no `CHECKPOINT_REGISTRY` entry, no `METRIC_TARGETS` row,
and no effect on `overall_score`. `feedback/rules.py` therefore skips these entries when building
tips, because "not included in the score" is false for a quantity that was never in it.

**The loft it needs comes from the shell, like handedness.** `api/pipeline.py::_loft_for` reads the
golfer's bag through `storage/flight_inputs.py::loft_for_club` and passes a number into
`analyze_swing`; `analysis` never opens a bag file (ADR-008). Loft picks the branch of the spin
solve and nothing else — it is not an input to ball flight.

**Which means a stored flight can disagree with a live one, and both are honest.** Those two inputs
live in artifacts a golfer edits — the bag and the golfer registry — while `analysis.json` records
what they said when the engine ran. `GET .../flight` re-resolves them per request (`api/flight_view.py`),
so declaring a club's loft makes the page draw a flight the corpus still counts as `no_club_loft`
until someone re-analyses. Nothing on disk can see the gap: `is_outdated` compares engine versions
and `AnalysisState.inputs` hashes the uploads, neither of which moved. The stored answer is what
every count reads; the live one is what the viewer draws. M15 P14 and ADR-027's 2026-09-06c
addendum.

### One `analyze_shot` call — a shot with no clip (M35, Rust only)

ADR-034 makes the shot the unit and video optional, so a screen photo with no face-on clip has to
be analysed on its own. **That entry exists in Rust alone**:
`crates/analysis/src/engine.rs::analyze_shot`, beside `analyze_swing`. Frozen Python analyses a
shot only inside a swing and has no twin (ADR-035 clause 4). Its caller is
`golf_core::run_shot`, because the screen's half of the answer is `crates/screen`'s and `analysis`
may not depend on `screen` (ADR-008 as a cargo edge):

1. **`screen::tile_refusals`** reads the stored shot's parse record. A tile the device printed,
   which analysis may use and which holds no value, is refused as `printed_blank` (a `---`, or
   nothing under the label) or `misread` (a tile the tie rule withheld, or text that gave no
   value). Only `misread` says a retake helps. An unstamped shot, which is every shot in `data/`,
   and a direct feed name no refusal.
2. **`analyze_shot`** measures and flies the **analysed view**: a copy of the shot with every reading
   outside `capability::analysed_on` (printed on this device, and declared `analysed` in
   `devices.json`) set to `None`. So a stat the screen does not print produces nothing, and a
   shown-only one (HD Golf's club speed and smash) stays on the result for display and reaches no
   row, both by construction. Then it makes the three calls `analyze_swing` makes for the shot,
   `shot_measurements`, `fly_shot` and `flight_measurements`, in the same order. **Adding or
   removing video cannot move a shot number**, and `crates/analysis/tests/shot.rs` holds that
   against every committed corpus vector.
3. **`unscored`** is the screen's refusals in the device's declared tile order, then the flight's,
   which is `analyze_swing`'s order, checkpoints then flight. **`notes`** is ADR-014's needs-review
   sentence, then the shell's gap notes: no handedness and no loft, worded for a shot, and appended
   only when the engine reported that input missing. A shot needs a handedness only when its screen
   printed a spin axis, so the handedness note is gated where the swing's is not.

It returns a `ShotResult` rather than panicking, because the device and the refusals are the
shell's: an undeclared device is refused, and the result is validated before it is returned.

**The intent it records is filled, not stored.** A recorded goal (on the manifest, or the session
cursor) holds the mode and, for `SHOT_SHAPING`, the shape. `run_shot` fills the goal's club
category from the manifest's club when it analyses. So a `ShotResult` for a tagged shot says, say,
`mid_iron`, where every `analysis.json` frozen Python wrote says `all`: the pipeline builds
`PracticeGoal(club=options.club)` from a CLI flag that defaults to `ALL`, not from the manifest. No
number depends on it.

**Every mode reaches the Rust engine.** `scoring::policy_for` answers the one
mechanics-only blend for every `PracticeMode` (M35 P2), so a `DRILL` or `SHOT_SHAPING` swing is
scored as `FUNDAMENTALS` scores it, with its own mode recorded in `SwingResult.intent`. The mode
decides which stats a shot feeds, which is the corpus's job (§4), and never how it is scored
([ADR-009](decisions/009-swing-scoring-model.md)'s M35 addendum). Frozen Python's `policy_for` still
raises for every other mode, and its pipeline never asks it.


---

## 4. Storage — what is actually persisted

**No database exists.** `storage/` is flat files and nothing else; `data/golf_trainer.db` is
gitignored and never created. Everything persists as files:

| What | Where | Status |
|---|---|---|
| Raw video | `data/raw/` | ✅ manual drop |
| Keypoints | beside the clip, as `<role>.keypoints.json` in a swing bundle | ✅ written by `golf-lab analyze` through `golf_lab::pose` (M29), or by `golf-pose run --out` for one clip |
| ↳ *its format* | `{"clip": {fps, width, height, frame_count, source_sha256}, "frames": [...]}` | ✅ read/written via `storage::keypoints_io` (M29 P22) and its Python twin `storage/keypoints_io.py`, both accepting the bare-array shape everything written before M7 Phase 1 uses |
| Overlays | `data/processed/<clip>.overlay.mp4`, `.analysis.mp4` | retired: nothing writes one since M29, which deleted the render (ADR-035 §2); old files are left standing |
| Parsed shots | `data/processed/shots/` (content-addressed) | ✅ written by `golf-lab import-photos`, `golf-lab import-video` (M42) and `golf-lab analyze` (M29; a stored shot an older parser read is re-read and stamped), and by `golf-lab import-export` with the phone's own bytes. Read, never written, by `golf-core run-shot --session` (M35), which finds the directory through `--shots-dir`, else `GOLF_SHOTS_DIR`, else this path |
| Swing bundles | `data/processed/sessions/<session>/<swing>/` + `manifest.json` | ✅ written by the upload route until M29 closed it (M7 Phase 3/5); since then by `golf-lab import-export` (a phone's export, file by file) and `golf-lab import-photos --into-session` and `import-video --into-session` (a photo entry) |
| ↳ *who swung it, and with what* | `player_id` and `club` on `SwingManifest`, both stamped from the session cursor at swing creation | ✅ `player_id` is **write-once** (career mode step 1); `club` is required — an upload against a cursor naming no club is refused with a 409 (M9 P4–P6). Neither is sent by the uploading phone: two phones would have to type matching names, and a free-text club turns a typo into a tag |
| ↳ *and whether it was topped* | `mishit: MishitVerdict \| None` on `SwingManifest` (M16 P1, ADR-028) | ✅ `None` by default and tolerantly loaded, the `club` field's pattern exactly. Set only by `golf-core flag-mishit` (the route and the script that also did were closed and deleted at M29) — `confirmed` / `cleared`, or `null` to reset to automatic — with **no bulk backfill**, because only the golfer who hit the swing knows they topped it. The automatic flag is *not* stored: `storage/corpus.py` recomputes it from the club's median on every `read_corpus`, so the 0.50 constant can move without a migration |
| ↳ *and what it was practised as* | `intent: PracticeGoal \| None` on `SwingManifest` (M35, Rust only) | ✅ written by Rust alone, and only when set: stamped from the session's `intent` cursor onto a new swing that has none, as `club` is, and repaired per shot by `golf-core set-intent`. Absent reads as `fundamentals`, which is every swing on disk. Whether a shot is **tracked** is derived from the mode and never stored: a `drill` is stored and analysed and reaches no aggregate. **Frozen Python reads the key and drops it on any rewrite** (another role uploaded into the swing, `set_player`, `set_club`, `set_mishit`, `attribute_unlabeled`), and the drill silently becomes a tracked shot (ADR-024's M35 addendum) |
| ↳ *a photo entry's analysis* | `shot_analysis.json` in the same directory (M35, Rust only) | ✅ written by `golf-core run-shot --session`, and since M29 by `golf-lab import-photos --into-session` and `golf-lab reanalyze`, for a **photo entry** alone: a manifest with a shot photo and no face-on clip. A `ShotResult`, naming the photo it was computed from (`photo_sha256`, its staleness check, so Rust writes no `analysis.state.json`) and the engine version it was computed at. Rust's `read_corpus` reads it for a photo entry and never for a swing, and reads a swing's `analysis.json` never for a photo entry: one artifact per kind. The frozen lab never reads it, which is why `printed_blank` and `misread` may be written here and never into `analysis.json` |
| ↳ *a photo entry imported from a clip* | `shot_screen.<digest12>.png` and `shot_screen.<digest12>.mov` in the same directory (M42, Rust only) | ✅ written by `golf-lab import-video --into-session`. **The clip's grid frame is the entry's photo**: its sharpest frame as a PNG, with the digest taken as for any photo, so a clip imported twice lands on one entry, and with the clip's mtime, which is the shot's timestamp. The manifest calls it a photo like any other (`original_filename: IMG_2889.png`, `content_type: image/png`), and from there it is a photo entry as above. **The clip is copied beside it with its mtime and is not in the manifest**, because a new `Role` would make frozen Python refuse the manifest (ADR-035 clause 4). Nothing enumerates a swing directory's files, and `delete_swing` removes the directory, so a deleted entry takes the clip with it. It is copied once the shot is read, so a read of nothing leaves no clip to clean up; a failed copy is said on stderr and the shot stands, and `--force` copies it again. A store-only import has no entry, so its PNG is scratch and goes with the run |
| ↳ *analysis artifacts* | `analysis.json`, `aligned.mp4`, `<role>.keypoints.json`, `<role>.audio.json` in the same directory | ✅ written by `golf-lab analyze` and `reanalyze` since M29, through `storage::state::save_analysis` and `storage::audio_io`, and before that by `api/pipeline.py`; no `aligned.mp4` since M29. `analysis.json` is a `SwingBundleResult` with the heavy streams excluded (the keypoints sit beside it). The two caches are keyed on the clip's sha256; `<role>.audio.json` also carries `detector_version` and is re-detected when `AUDIO_DETECTOR_VERSION` moves, because a changed detector is invisible to a content hash |
| ↳ *analysis state* | `analysis.state.json` in the same directory | ✅ `AnalysisState` — queued/running/done/failed, the role→sha256 map the result was computed from (so a re-upload invalidates it), and a denormalised score/headline so the 5 s status poll never parses `analysis.json`. The terminal status is written by `pipeline.record_state` as part of writing `analysis.json`, because a denormalised copy must be written by whatever writes the original; the worker owns only `queued`/`running`/crash |
| ↳ *session cursor* | `session.json` in the **session** directory | ✅ `storage/session_meta.py` — **two** cursors, `player_id` and `club` (M9 P4): who the *next* swing belongs to and what it will be hit with. Both are pointers, never records — what actually happened lives on each manifest, so a buddy taking a few swings mid-session rewrites nobody's history and changing clubs mid-bucket rewrites no swing's tag. The club moves far more often, which is why the upload page keeps its picker open and the per-swing repair collapses behind a control. **M35 added a third, `intent`, in Rust alone** (`crates/storage::session_meta`, written only when set, by `golf-core set-intent --default`): what each swing created after it was practised as. Frozen Python drops it on its next cursor update |
| Golfer registry | `data/processed/golfers/<player_id>.golfer.json` | ✅ `storage/golfer_store.py` — one file per golfer, name + handedness. Beside `sessions/`, not inside: a golfer outlives any one session, and that outliving is the point |
| ↳ *their bag* | `data/processed/golfers/<player_id>.bag.json` | ✅ `storage/bag_store.py` (M9 P3, ADR-024) — the declared bag: which physical club fills each slot, carrying the whole `ClubSpec` since M12 P2 — loft, lie, length, head, shaft and grip, not the five free-text fields M9 shipped. Shares the directory with the golfer record and is kept apart by the suffix, since `list_all` globs `*.golfer.json`. Declared rather than derived, because "clubs used" is derivable from shot history and "clubs owned" is not. **Nothing deletes a club**: a replaced or removed one moves to the `retired` shelf, so a loft measured once is never measured twice. Frozen Python's shelf stays append-only, because `restore_entry` copies and stamps a fresh `recorded_at`. Since M53, Rust's `BagStore::put_back` takes that stint off the shelf and returns it to an empty slot under its own `recorded_at`. A loft edit and a swap do not: both still go through `set_entry`. Since M45 a shot is credited to the entry whose dates hold it, derived by `analysis::gear` and never stored on the shot (ADR-039 clause 5) |
| ↳ *their gear* | `data/processed/golfers/<player_id>.gear.json` | ✅ `storage::gear_store` (M45, ADR-039 clause 4) — what `ClubSpec` has no field for: the chosen finding, appearance, the ball timeline, slot links (`SlotLink.continues`) and scans. Beside the bag, kept apart by the suffix. Choosing a finding still writes the typed `ClubSpec` through `BagStore`. The phone's copy rides the export under `golfers/`, which `import-export` already walks |
| Gear findings | `gear/` at the repo root (`findings/`, `raw/`, `sweep.json`, `requests/`, `README.md`), and the phone's bundle `crates/app/gear_db.json` | ✅ committed (M45, ADR-039 clause 3). `golf-lab gear-bundle` writes the bundle from the tree, raw folders left out, and a test pins that the bundle is that tree. The phone also reads `gear/findings.json` under its data root (`storage::findings::PUSHED_FILE`) when that copy's revision is newer. Not under `data/` |
| Gear requests and scans, at the lab | `data/processed/gear/requests/` and `data/processed/gear/scans/` | ✅ gitignored. `golf-lab import-export` merges a phone's `gear/requests/` and `gear/scans/` here (`--gear-dir`, else `GOLF_GEAR_DIR`, else this directory). An answered request is copied back into `gear/requests/` to be committed with its finding. A scan's images stay under the phone's `.app/scans/` and ride the export as the drill originals do |
| Mesh cache | `<data root>/.app/meshes/<MESH_VERSION>/<hash>.gmesh` | ✅ written on the phone by `bag_scene` (M45, ADR-039's C18). `MESH_VERSION` is the directory, not a stored fact. Tests use a scratch root |
| Default time window | `<data root>/.app/time_window.json` | ✅ written on the phone by `crate::time_window` (M55). `{"window":"<name>"}`. Absent means All time. One file for the phone. The export walks `.app/` by name and leaves it home |
| Low-point preference | `<data root>/.app/low_point.json` | ✅ `storage::low_point_pref` (M54). The phone's method (`foot_powder` or `towel`) and continuous setting. Absent means foot powder and continuous off. One file for the phone, not one per golfer. An export does not carry it |
| Drill history | `data/processed/drills/<player_id>/<topic>/<method>/`: the impact drill's `impact/strike_tape/` with `strikes.jsonl` (one `TapeStrike` a line, every strike kept, read or not), `state.json` (each club's stage, level and history), `crops/<strike_id>.jpg` and `last/<club>.rgb` (the club's reference crop) | ✅ written on the phone by `crates/app::drill` (M46, ADR-037), and at the lab by `golf-lab import-export`, which merges an export by `strike_id`. **Untracked**: no drill strike reaches the corpus or the baselines (ADR-034 §3). A powder position and a towel position join the low-point grade. Each strike carries `reader_version`, `TAPE_READER_VERSION` when it was read (6 since M49, the comparison of two found labels; the label is still found by its print, as at 2 in M47). **Beside it since M44, the low-point drill's `low_point/foot_powder/`** (ADR-038 clause 9): `strikes.jsonl` (one `PowderStrike` a line, read, picked, declared "No divot" or not read, each with its divot's start and end in inches from the line and never a verdict, which is derived), `state.json` (the strike and line counters, the current line, and each club's stage, level, block and history), `crops/<strike_id>.jpg` (the 24 in strip the golfer sees and picks on, for every strike whose photo cut one) and `last/line.rgb`, **one per drill and not per club**, since every club is hit off one line: the last photo's whole line as raw RGB, the reference the next photo registers to, stamped by `POWDER_READER_VERSION` (3 since P28b). Both drills are written through one store, `storage::drill_store`. On the phone every drill photo's original is kept under `.app/`, in `tape_originals/`, `powder_originals/` and `powder_collect/` (collect mode's), which ride the export and which the lab counts ignored and copies nowhere; a strike waiting for the golfer, in `powder_pending/` as in the tape's, stays home. **Beside it since M54, the towel method's `low_point/towel/`** (ADR-038's M54 addendum, D17): `strikes.jsonl` (one `TowelStrike` a line: the flag `contacted`, `cleared` or `unclear`, optional `low_point_in`, the source `reader` or `golfer`, and `reader_version`, `TOWEL_READER_VERSION` when it was stored, 2 since P22), `state.json` (the strike counter, and each club's stage, level, block and history), and `clips/<strike_id>.mp4`. A towel has no crop and no `last/`. `store_towel_clip` writes the strike and the clip; `count_towel_strike` writes the club entry when Improve counts. The real-clip sources are the Downloads files `golf-towel.MOV` and `golf-towel-2.MOV`; the cut clips sit under gitignored `data/raw/towel/clips/`, and the committed list is `crates/lab/tests/towel_manifest.json`. Do not commit the video unless the user asks |
| Conversations | `data/processed/conversations/<conversation-id>.json` | ✅ `storage/transcript_store.py` (ADR-020) — one follow-up conversation per file, holding the model's own content blocks **verbatim**, thinking blocks included. Not a rendering: they are replayed to the API on the next turn, and thinking blocks are only legal replayed unchanged and only into the model that produced them, which is why `model` is recorded beside them. Beside `sessions/` for `golfers/`'s reason — a conversation seeded from one swing is asking about another by its second turn |
| LLM call log | `data/processed/llm_calls.jsonl` (from `settings.processed_dir`) | ✅ appended by `llm_log.record` (M43, ADR-036 §2), one JSON line per Claude API request from the club lookup, the coach and the follow-up conversation, at the one place each route makes its request. **Metadata only**: the models requested and served, `usage`, `cost_usd`, `latency_s`, the stop reason, the outcome (`ok` or the route's note kind) and the ids, and never a prompt, a response's text or a key. Priced from measured `usage` by `src/golf_coach/llm_prices.json` (committed, with its source and the date it was checked); a model the table lacks is `cost_usd: null`, never a zero. Each line's `origin` is `app` or `eval:<flow>/<variant>`. Gitignored because it records the user's own use, and read back by `llm_log summary`. The coach eval's judge writes no line: its spend is on the eval's rows |
| Eval inputs | `evals/club_spec/` (`cases.json`, `cases.md`) and `evals/coach_feedback/` (`cases.json`, `cases.md`, `sessions/`) | ✅ committed whole (M43, ADR-036 §7, §9). The club-spec answer key comes from manufacturer spec pages, each value with its URL and the date it was read, and the user verified every set; `club_catalogue.json` is never its source, because that file is Claude's own past lookups. The coach cases are synthetic swings, laid out as stored swings so `golf-mcp` serves them, and written by `golf_coach.evals.coach_cases` from `cases.json`; `cases.md` is each brief as served, which the user approved and the coach flow refuses to run without |
| Eval runs | `.claude/hillclimb/<flow>/` — `_state.json`, `baseline/` and `v<N>/`, each with `results.jsonl`, `traces/` and any `errors.jsonl`, plus the report builder's `report.html` and `trajectory/` | ✅ written by `golf_coach.evals.runner` (M43, ADR-036 §9), in the `claude-api` skill's build-eval.md layout; `_state.json` holds the approved harness sha and the metrics the report draws. **Committed, by the user's choice at M43's close**: each flow's `_state.json` (which the eval tests read), every variant's `results.jsonl`, `change.md` and any `errors.jsonl`, and the judge's sanity rows. `.gitignore` keeps `**/traces/` (the full messages with thinking) on the machine that ran them, and `report.html` and `trajectory/` too, because the lite builder regenerates both from `results.jsonl` |
| Reference corpus | `data/reference/golfdb/` | ✅ gitignored for licensing (ADR-012) |
| Benchmark aggregates | `src/golf_coach/analysis/benchmarks/*.json` | ✅ committed |
| OCR models | `data/models/ocr/<model>/` — `model.onnx` and `inference.yml` for each of PP-OCRv6 medium detection and recognition and PP-LCNet textline orientation, and the recognizer's `dict.txt` | ✅ gitignored (`.gitignore`'s `data/models/ocr/`, M29 P1). Converted once from PaddleX's models, and verified, never trusted: `crates/ocr/models.json` is committed and pins each file's sha256, its source and its preprocessing constants, and `crates/ocr` refuses a missing file or a digest that disagrees, by name. The manifest's `conversion` block is the toolchain that made them (ADR-035's M29 addendum) |
| Club catalogue | `src/golf_coach/clubs/club_catalogue.json` | ✅ committed (M12 P3, ADR-026 §7) — every specification a golfer has confirmed, keyed so "T150", "T-150" and "t 150" are one club, with provenance per row. Package data rather than `data/`, for `ranges.json`'s reason: it is the same fact for every golfer. Written by the bag save route, never seeded; a miss costs an API call and never a wrong answer |
| Swing results, sessions, trends | SQLite `swings` / `shots` tables | ❌ never built — M7 Phase 3 shipped **trimmed**, as flat files, and nothing has needed a database since |

The `swings.jsonl` Tier-2 shape in the reference pipeline was deliberately built as the shape
the future SQLite `swings` table will take, so that migration is a load rather than a design.

**Swing identity is assigned server-side** by `storage/bundle_store.py` (M7 Phase 3): each upload
declares only its *role*, and the store slots it into the newest swing in the session lacking that
role. Two people holding two phones cannot be trusted to type matching swing numbers. Content
addressing makes a retried or double-tapped upload a no-op rather than a phantom swing.
The filename-stem identity of the deleted `scripts/analyze_swing.py` is gone with it: its twin,
`golf-lab analyze-keypoints`, reads one keypoints file and stores nothing.

### One golfer across sessions — the career corpus

`storage/corpus.py` is a **derived** view, persisted nowhere: `read_corpus(sessions_dir,
player_id)` re-reads the manifests and `analysis.json` files on every call. Cheap at this scale,
and it means the corpus can never disagree with the files it describes.

Its job is the honest `n`. Four swing directories currently hold **two** swings — the same three
files were re-uploaded three times while the upload path was being tested — so swings are deduped
on the face-on clip's sha256 and launch-monitor metrics on the shot photo's, giving a per-metric
sample count rather than a directory count. Both hashes are already on the manifest, so nothing is
re-read to compute them. Counting directories instead would repeat one swing's numbers three times,
which drives the variance toward zero — and per-golfer *variance* is the entire reason career mode
exists (a tight spread points at a static cause, a wide one at timing).

Every swing that contributes no sample is named with a reason (`ExclusionReason`: unattributed,
no face-on clip, duplicate, not analyzed, stale, outdated). Read it with `golf-core
career-corpus`. A **mishit** is a narrower exclusion that sits alongside these rather
than among them: `_flag_auto_mishits` runs at the end of `read_corpus`, groups the swings by club,
and stamps `CorpusSwing.auto_mishit` on any shot carrying below half that club's own median — which
drops it from the carry and total-distance averages *only*, with every other metric on the same
shot still counting (M16, ADR-028). `CareerCorpus.mishit_shots` / `mishit_refs` /
`mishit_shots_unconfirmed` count and name them.

Three pure consumers sit on top of it, all in `analysis/` and none doing any I/O.
`analysis/baseline.py` turns the corpus into a `PersonalBaseline`: per-metric center, spread and
trend, each **withheld below its own floor** — and withheld means the field is `None`, not
populated-beside-a-flag, so there is no number a forgetful consumer can render.
`analysis/dispersion.py` reads that guarded shape and answers what the numbers are *evidence for*:
a **bias** (the center is further from the target than measurement error explains) and a
**scatter** (the spread is larger than it explains), which together separate a cause that is fixed
before the swing from one that happens during it. `analysis/comparison.py` answers the third
question — where that center sits in the tour population — read off the mean's 95% CI rather than
the mean, so a center near an edge reports `straddles` instead of a placement that flips on the
next swing. All three consume the guarded baseline rather than the raw values, precisely so that a
sealed statistic is absent from their input instead of merely unused, and they share one guard
(`analysis.baseline.refuse`) rather than copies of the same floors.

**Only `comparison.py` imports `benchmarks`, and that is the whole reason it is a separate module.**
Comparing a golfer to the tour population is real and is what step 6 built, but keeping it out of
`baseline.py` and `dispersion.py` is what stops a personal statistic quietly becoming a change to
how a swing is scored (ADR-010 §2). The boundary moved out by one layer rather than dissolving, and
a test parses those two files' source to keep it there — a runtime `sys.modules` check cannot see
the property, because `analysis/__init__.py` imports `engine`, which reads the bands.

**Most of the metrics in `METRIC_TARGETS` are refused the tour join outright, for three different
reasons** — the count is deliberately not written here, because membership is derived and a
sentence stating it goes stale the next time a metric is added. The **launch-monitor** metrics have
no population at all: every distribution here comes from GolfDB, which is pose estimated from
broadcast video and holds no ball flight, so a reference would have to be *acquired* rather than
derived (`NO_LAUNCH_MONITOR_POPULATION`, keyed on `Measurement.source` so a metric added tomorrow
inherits the right sentence instead of the generic one). M14's **hand** metrics are a different
absence and say so in different words: they are measured, over the same GolfDB corpus, and simply
have no distribution cut yet — a row that could exist rather than a corpus that does not
(`NO_POPULATION`). `head_hip_offset_impact_norm` is the interesting one — it *has* a stored
distribution and may not be placed in it, because its sign is camera-relative and that population
mixes both handednesses (`TOUR_COMPARISON_BLOCKED`, which is why it refuses by a different route
and before `load_distribution` is even consulted). A personal corpus is single-handed by
construction, which is why the one metric a personal baseline can interpret is the one metric the
tour band cannot. The spread is never compared to the tour spread either: `Distribution.sd` is
between-player variation and a personal `sd` is within-player repeatability, so the comparison
would flatter every golfer alive.

**Career mode has three surfaces and one route under two of them.** `mcp/career.py` flattens all of
it for `get_golfer_profile` / `get_shot_trends` / `compare_sessions`, because a model reads a flat
payload better. `GET /api/golfers/{id}/career` serves the contracts unflattened, and both the career
page (`static/career.html`) and the swing page's "Against your own history" block read that one
route — so the number rendered in one place cannot disagree with the number rendered in the other.
`storage.corpus.narrow_to` is what makes a window or a two-session comparison honest: it recomputes
`metric_counts` alongside the filtered swings, so the printed `n` always describes the values under
it, and the per-session mean then faces the same CENTER floor the pooled mean faces.

**M9 added one clause to that filter and got a milestone out of it.** `narrow_to(club=...)` (M9
P13) narrows the same corpus to one club, and because it recomputes the counts like every other
narrowing, the whole career pipeline — baseline, dispersion, tour comparison — produces per-club
answers with nothing new having learned the rules. `analysis/club_profile.py` builds `BagProfile` /
`ClubProfile` on top of it, and **three surfaces read that one builder**: `golf-core club-profile` (the script's twin since
M36), the bag section of `static/career.html` over `GET /api/golfers/{id}/bag`, and `golf-mcp`'s two club
tools (`mcp/club.py`'s, in Rust since M29). Same discipline as the career route: one builder, so no two surfaces can print different
numbers for one club.

**"No numbers" has five spellings and they need five different answers** (M9 P18): no club tagged
at all, a club whose figures are withheld for sample size, a club never hit and not in the bag, a
club declared today, and swings that carried no measurement. Only the second sends a golfer to the
bay; the first sends them to the retag control and the rest mean nothing is wrong. `mcp/club.py`
names one constant per silence rather than reusing the refusal sentence, which is the same failure
mode `unscored`'s `refilming_helps` exists to prevent one layer down.

**`stale` and `outdated` are two different axes and both are load-bearing.** `stale` means the
*bytes* moved — a clip was re-uploaded, so `AnalysisState.matches` fails. `outdated` means the
*code* moved: `SwingBundleResult.analysis_version` is below `contracts.swing.ANALYSIS_VERSION`, so
the numbers were produced by an engine that has since changed what they mean. Nothing could see
the second axis before the stamp existed, because a re-analysis does not change the inputs — and
mixing two engine generations in a per-golfer spread manufactures variance out of a code change,
which is the duplicate-counting error in reverse. `golf-lab reanalyze` repairs both.

**The Rust port's corpus asks a narrower question about the code** (M36, ADR-024's M36 addendum).
`crates/storage`'s `read_corpus` excludes a swing as outdated only when its version is older than
`COMPARABLE_FROM`, the oldest engine generation whose numbers today's engine still agrees with. A
bump that only adds measurements, or only changes a shape, no longer empties the corpus. Its
`is_outdated`, the question `golf-lab reanalyze` asks, still compares with the installed version,
as Python's does, and since M29 that verb asks a fourth question beside it: whether an older
screen parser read the shot. Frozen Python's corpus keeps the installed-version rule until M40, so the two part
on an artifact between the two versions, and none exists on disk.

**And since M35 the Rust corpus has two kinds of entry, and a drill counts nothing** (ADR-024's M35
addendum, `CAREER_VERSION` 2). A *swing* has a face-on clip and is read exactly as above. A *photo
entry* has a shot photo and no face-on clip (a down-the-line clip beside it does not make it a
swing, because nothing is scored from that clip alone); it is grouped on the photo's sha256 and
read from `shot_analysis.json` alone, with the same three repairs: `not_analyzed`, `stale` (the
result names another photo, or none) and `outdated`. A manifest with neither is `no_face_on`. Two
dedupes, in order: photo entries collapse on their photo, the earliest arrival kept, and a
surviving photo entry whose photo a surviving swing also holds is that swing's `duplicate`, because
it is one ball flight and the copy with video counts. Then a survivor whose manifest records a
`drill` is excluded as **`untracked`**, before any artifact is read, and is in no swing list, so no
count, aggregate, mishit median or report but the corpus's own exclusion list sees it.
`crates/storage/src/corpus.rs`' module doc gives the order `excluded` lists them in. Frozen
Python admits no photo entry and has no drill rule, so it pools fewer shots than Rust once a photo
entry exists, and it pools a Rust-recorded drill that has a face-on clip. Neither exists on disk
today.

**And since M37 each Rust corpus entry carries its shot** (ADR-024's M37 addendum, `CAREER_VERSION`
3). `read_corpus` lifts the survivor's artifact's `ShotData` onto `CorpusSwing.shot`, off
`analysis.json` for a swing and `shot_analysis.json` for a photo entry, and the artifact's
`unscored` entries that are not mechanics checkpoints (the flight's refusals, and the screen's
`printed_blank` and `misread`) onto `CorpusSwing.shot_unscored`. Both are written only when set, a
duplicate's are never read, and a swing's shot that the contract refuses stays flagged and is not
carried. This is what lets the graded profile ask, per shot, what the device printed and why a
reading is missing, without a new field per topic. Nothing pooled moved: over `data/` the corpus
still holds the same 13 swings and 34 metrics. Frozen Python's `CareerCorpus` has no field for either
key, so it reads a Rust-written corpus and cannot write the two back.

The version field defaults to **0**, not to the current version, which is the whole reason it
works on artifacts written before it existed: a default of "current" would make every legacy file
claim to be up to date, and that wrong answer is indistinguishable from a right one.

---

## 5. Verification posture — how this project knows it works

Worth stating explicitly, because it is unusual and it is the main reason the pose-only work
is trustworthy without hardware.

- **Base-install test suite** — OCR integration tests run here because `paddleocr` is installed
  in this venv; they skip on a base install. The count deliberately isn't written down: it moves
  every session and no reader can act on the digits. `WORKLOG.md`'s top entry has it.
- **Ground truth from a public corpus** — phase instants and benchmark bands are validated
  against 461 hand-annotated GolfDB face-on clips, which found and fixed a systematic
  top-detection defect no amount of self-consistency checking would have caught (ADR-012).
- **Annotated overlays as the human check** — `--overlay` stamps detected instants on the
  video so a person can see whether they landed on the right moments. This located the
  motion-start error that unit tests passed straight through.
- **Rejected alternatives stay runnable** — `archive/golfdb/tune_*.py` keep every losing
  candidate rule as a named row, including deliberate no-pose baselines that any future
  candidate must beat.
- **A specification a second implementation can be checked against** — M19's `spec/` holds
  schemas exported from `contracts/` and golden vectors pairing an input with the output this
  engine produces, and `python scripts/conformance.py check` diffed any implementation against
  Python in one command until M32 moved the oracle to Rust (below). It is the only assertion
  here that survives the code being rewritten in another language, which is why ADR-030 §8 gates
  M22 on it rather than on review. The rules and
  what they deliberately do not cover are [CONFORMANCE.md](CONFORMANCE.md).
- **And it has now survived its first deletion.** M20 ported ball-strike detection to Rust and
  *removed* the Python that had done it, which is only defensible because the vectors outlive the
  code: `spec/vectors/audio/` was recorded by the reference implementation and verified against
  the thirty stored artifacts before that implementation was deleted. `cargo test` is the second
  runner now — `conformance.py check` defers that family to it and says so rather than skipping
  quietly. The corollary is written into `conformance_vectors._audio`, which **refuses** to
  rebuild them: an oracle regenerated by the implementation it judges is a self-portrait.
- **And the specification has now been used, which is a different claim from having one.**
  M22 ported the whole engine to Rust against those vectors — stage by stage, each phase gated by
  a committed answer rather than by review — and all 21 conform through `cargo test`, with
  `golf-core run` and `conformance.py run` agreeing at zero differences through Python's *own*
  comparator. The load-bearing part is what it cost to find out: **a green gate licenses less than
  it looks like**, and every phase measured the gap by mutation rather than asserting there wasn't
  one. **211 deliberate divergences** were introduced across six phases and run against both gates;
  the ones that survive every vector in `spec/` — a couple of dozen, listed phase by phase in
  ADR-032's addenda — are caught only by the Rust unit tests standing where the corpus cannot
  reach: a left-handed mirror the one left-handed swing cannot exercise, three of five sync tiers
  that never reach a committed answer, twenty-odd refusal branches no committed swing takes. `CONFORMANCE.md`
  §2 and ADR-032's eleventh addendum carry the list. **No vector moved and `ANALYSIS_VERSION` did
  not bump**, which means the port found no defect in this engine that changed an answer — and is
  silent about the two it could not see, both of which turned out to be overstated docstrings.
- **And the oracle has now moved, under a gate rather than a reviewer** (M32, ADR-035 §3). The
  first `ANALYSIS_VERSION` bump after the port was Rust's alone, and `golf-core rerecord` recorded
  it: Rust's answer compared with every committed vector, the run refused on any difference a
  committed declaration (`spec/declarations/`) does not name, and only the declared paths written
  back. On M32's run that was ten added shot keys and the version, on all 42 engine and stage
  vectors; a second-language check then found every other value bit-identical to what Python had
  recorded. Each vector's `provenance.rerecords` says which of its values are Rust's, and
  `conformance.py check` now takes those out and certifies only that the frozen Python still
  reproduces the rest — the freeze, checked, rather than the vectors.
- **And the lab itself was ported against answers recorded before any of it moved** (M29). The MCP
  server's every answer and the swing selection were recorded once from frozen Python before their
  Rust ports existed (`spec/vectors/mcp/`, `spec/vectors/selection/`), and the ONNX screen reader
  was held to the shot PaddleOCR's boxes parse to, on the 13 bay photos. Where the lab's work lives
  in gitignored `data/` (the strike decoder over 30 clips, pose over 30 views, the engine input of
  15 bundles), the gates are ignored tests run on this box before `data/` was rewritten, and each
  verb's report was compared with its deleted script's output. [CONFORMANCE.md](CONFORMANCE.md) §2
  has the families and the OCR gate, and the M29 plan's findings every measurement.
- **And where a vector family could not exist, the gate is a binary and a corpus diff** (M23).
  The pose sidecar's true input is a 4K `.MOV` that cannot be committed and a keypoints-only
  family would be 239 MB before gzip, so ADR-033 declined one and `golf-pose` plus
  `archive/pose_replay.py` stand in its place: all 30 stored clips re-posed and diffed against the
  keypoints files the Python pipeline left on disk — **42,648 frames, 5,757,660 values, 0
  differing, worst absolute delta 0.0**, with the key *sets* compared too so an absent key cannot
  pass for a null. The census is printed instead of a verdict for the same reason M22's flight gate
  prints one. What it does *not* reach is one list in ADR-033's fourth addendum, and the two
  headline gaps are no left-handed clip and no pool running beside a live capture.
- **And the model's answers are measured, not only handled** (M43, ADR-036). Every test of the
  three Claude routes runs on a canned response through the route's `client=` seam, which proves
  the code handles what the model sends and says nothing about whether the answer is right. Two
  opt-in evals measure that, on the real routes, as commands the user approves and never as tests:
  the club-spec lookup against an answer key read from manufacturer pages and verified by the user
  value by value, and the coaching paragraph against code checks (the primary metric) and a blind
  LLM judge (the secondary one). Both graders were signed off by the user before any full run, and
  both have a baseline and three model variants on disk. What they found, and their limits, are
  ADR-036's results addendum: on the coach, most failing code-check verdicts were the grader's own
  errors, found by reading each one; the judge has passed its must-fail checks but has no human
  calibration; and both case sets are small enough that only large gaps between models resolve.
- **And where the truth is a person's eye, one wrong reading fails the gate** (M47, M44). The two
  drill readers have no oracle a vector could hold. No ruler measured the user's ink and divots, so
  each gate is real photos with a table of what each shows, read by eye: the tape's thirty range
  photos (`crates/lab/tests/strike_tape.rs`), and the powder's twelve divot photos, whose contact sheet
  the user flagged nothing on (`crates/lab/tests/powder_real.rs`). A pick or a refusal is never
  wrong, a floor (`READ_AT_LEAST`) shows a reader that starts withholding, and the powder gate also
  holds every outcome exactly, so a reader change is seen and bumps its version. Both are ignored by
  default and fail without their photos, and each has a synthetic gate on drawn scenes that plain
  `cargo test` runs. [CONFORMANCE.md](CONFORMANCE.md) §2 has both. The towel reader's real-clip gate
  is `crates/lab/tests/towel_real.rs`: a sure label the reader disagrees with fails, and an unsure
  label does not. Its drawn-frame gate is `crates/impact/tests/towel_synthetic.rs`. The clips stay
  under gitignored `data/raw/towel/clips/`.
- **Not measured:** end-to-end wall-clock latency. The target is <15s swing-to-feedback
  (charter), but nothing has been benchmarked, and there is no UI to measure to. Any timing
  table you find in [FLOW.md](FLOW.md) is an estimate, not a measurement. The largest known term
  in it *is* now measured, and it is bigger than the charter: pose runs at **9.5–10.7 fps** on this
  corpus's 4K portrait footage, so a two-view swing is about **two minutes** of posing on one
  worker and about **70 seconds** on the two M23 measured as the right default.
