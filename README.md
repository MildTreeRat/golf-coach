# AI Golf Swing Trainer

A home-lab golf trainer that is becoming **shot-first and phone-first**
([ADR-034](docs/decisions/034-shot-first-phone-first.md)): you photograph the launch-monitor
screen shot after shot, and a standalone iPhone app grades each club, and the player, from those
numbers, with swing video an optional aid. None of that is built yet, and
[ROADMAP.md's M31–M40 group](ROADMAP.md#shot-first-phone-first-m31m40) is the plan.

What runs today is what it grew out of: an AI-powered golf swing analysis system that
captures your swing via camera, integrates launch monitor data, analyzes mechanics, and delivers
coaching feedback.

## Project Status

> **⭐ NEXT ACTION** lives in one place: under the status table in
> [ROADMAP.md](ROADMAP.md#status-at-a-glance). This file used to carry its own copy, and the copy
> went stale.

**Working today, no hardware required:** drop a face-on swing clip in `data/raw/`, and the
pipeline extracts pose, segments the swing, scores six checkpoints against tour-derived
benchmark bands, and prints ranked coaching tips with an annotated verification overlay.
Shot data is read off photographs of the HD Golf simulator screen by local OCR. Point
`golf-lab analyze` at a swing uploaded from two phones and it does the lot in one command,
leaving a JSON result beside the clips (the lab CLI is Rust since M29, and renders no video).

**From a phone, the upload route is closed since M29** (ADR-035's M29 addendum): the frozen
server's routes that wrote a swing answer 410, each naming the Rust verb that does the job now. A
phone's sessions reach the lab as an export, merged in by `golf-lab import-export`, and the server
still serves the library, results, career and flight pages over what the Rust lab writes.

Where each milestone stands is [ROADMAP.md's *Status at a glance*](ROADMAP.md#status-at-a-glance),
and nowhere else. This file kept a second copy of that table, and by the time it was removed it
stopped at M9 and still called M6 unfinished.

See **[docs/README.md](docs/README.md)** for the documentation map,
[ROADMAP.md](ROADMAP.md) for milestone detail, and [WORKLOG.md](WORKLOG.md) for
session-by-session notes (the best "pick up where I left off" document).

## Getting Started

```bash
python -m venv .venv && source .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -e '.[dev]'          # base + dev tools — the whole analysis core runs on this
pytest                           # analysis, contracts, feedback and launch-monitor suites
```

The working CLIs are Rust since M29 (ADR-035): `golf-lab` for a swing and its shot, `golf-core`
for one golfer across every session, `golf-pose` for one clip's pose. Python stays for MediaPipe
pose, which `golf-lab` and `golf-pose` spawn in `.venv`, and for the LLM. Build them once; each
finds `data/processed/` under the repository unless a `--*-dir` flag or a `GOLF_*_DIR` says
otherwise. `docs/ARCHITECTURE.md` §1 has every verb with its flags and exit codes.

```bash
cargo build --release          # target/release/golf-lab, golf-core, golf-mcp, golf-pose, golf-ocr
export PATH="$PWD/target/release:$PATH"   # or call each by that path
pip install -e '.[vision,dev]' # MediaPipe, for the pose worker the Rust side spawns

# 1. Pose: one clip -> keypoints JSON
golf-pose run data/raw/my_swing.mov --out data/processed --camera-id face_on
#    -> data/processed/my_swing.keypoints.json   (+ fps/size/hash, and which camera)
#    --camera-id is optional; it matters once two angles of one swing are in play (ADR-011)

# 2. Analysis: keypoints -> scores, ranked tips, detected instants
golf-lab analyze-keypoints data/processed/my_swing.keypoints.json

# 3. Shot data: photos of the simulator SHOT DATA screen -> parsed shots
golf-lab import-photos data/raw/shot_screens --dry-run
#    the ONNX models under data/models/ocr/ are converted once and sha-pinned in
#    crates/ocr/models.json; HEIC photos decode through ffmpeg (GOLF_FFMPEG, else PATH)

# 4. The whole thing: an assembled swing bundle -> the complete result
golf-lab analyze 2026-08-07/1        # SESSION/SWING, or a swing directory
#    -> analysis.json   score, checkpoints, ranked tips, the HD Golf numbers, alignment quality
#    -> <role>.keypoints.json   pose per view, cached by the clip's hash so a re-run is free
#    picks the real swing out of a clip full of practice swings by downswing duration;
#    --list-swings to see the candidates, --window-face-on / --window-dtl to override.
#    It renders no aligned.mp4 (an existing one is left standing)
golf-lab reanalyze --dry-run        # which stored results are out of date
#    a swing is out of date when it was never analyzed, when a clip was re-uploaded since, when
#    it was analyzed by an older engine (`analysis_version`), or when an older screen parser read
#    its shot. Drop --dry-run to repair; pose and shots are cached, so an unchanged bundle
#    re-runs in seconds

# 5. One golfer across every session: the honest sample size
golf-core career-corpus --name Aaron
#    -> distinct swings after collapsing re-uploads, and n per metric
#    swings are deduped on the face-on clip's hash, launch-monitor metrics on the shot
#    photo's, so a clip uploaded three times counts once — see "Career mode" in ROADMAP.md

# 6. What that sample size buys — which today is nothing, on purpose
golf-core career-baseline --name Aaron
#    -> per metric: center, spread, trend, and where the center sits against the tour band
golf-core career-dispersion --name Aaron
#    -> is the miss repeatable (look at what is fixed before the swing) or scattered (timing)?
#    Both refuse every claim at n = 2, and each refusal names what it waits for — so the output
#    doubles as a worklist. A baseline printed over two swings is the failure this exists to
#    avoid. Same data over MCP as get_golfer_profile / get_shot_trends / compare_sessions.
golf-core club-profile --name Aaron   # the same, per club
golf-core profile --name Aaron        # each club's strike profile, grades and blend (M37)
```

The two-view render (`align_swings.py`) and the one-off golfer backfill (`backfill_golfer.py`)
were deleted at M29 with no Rust twin: the render is retired (ADR-035 §2) and the backfill had
already run.

Reading the parsed shots back needs no extras at all — `ScreenShotDataSource` serves them
from the store on the base install.

### Installing the iPhone app via USB

To build the latest release app from this repo and install it on whichever iPhone is plugged in via
USB (preserving existing app data if `dev.golfcoach.lab` is already installed under the same signing
team):

```sh
app/tool/device_install.sh
```

- Pass `--device <id|udid|name>` if more than one USB iPhone is connected.
- Unlike `app/tool/device_restore.sh` (which picks the first paired device and can restore a
  `Documents/` backup), this ignores Wi-Fi-paired phones and runs `xcodebuild -allowProvisioningUpdates`
  so a newly plugged-in phone gets added to the provisioning profile in
  `app/ios/Flutter/Signing.xcconfig`.
- First time on a phone: tap **Trust This Computer**, turn on **Settings → Privacy & Security →
  Developer Mode** (reboots), and after install trust the profile under **Settings → General →
  VPN & Device Management**.

### Uploading swings from a phone

**Closed since M29.** `POST /api/uploads` and every other route that wrote under `sessions/` or
`shots/` answers 410, naming `golf-lab import-export`, `golf-lab import-photos --into-session`,
`golf-lab analyze` or one of `golf-core`'s repairs (`set-golfer`, `set-club`, `delete-swing`,
`flag-mishit`). What follows is how the route worked, kept because the server, its token and its
Tailscale reach still serve the read pages.

The upload server always binds `127.0.0.1`. Phones reach it through Tailscale, which
terminates TLS and proxies inward — the bind never widens (ADR-016).

```bash
pip install -e '.[api]'
echo "GOLF_UPLOAD_TOKEN=$(python -c 'import secrets; print(secrets.token_urlsafe(24))')" >> .env
python scripts/run_server.py          # http://127.0.0.1:3000/
```

Then, on the desktop, put Tailscale in front of it:

```bash
tailscale serve  --bg 3000    # your own devices, over the tailnet — direct, unmetered
tailscale funnel --bg 3000    # anyone with the link (a helper's phone) — relayed
tailscale funnel --bg off     # turn guest access back off when the session ends
```

Both publish `https://<machine>.<tailnet>.ts.net`. Open **`https://<machine>.<tailnet>.ts.net/?t=<token>`**
once per phone: the page stores the token and the role, strips the token from the URL, and every
upload after that is two taps. Verify it properly with WiFi *off* — on cellular is the real test.

**Taking this to an actual sim bay?** [docs/BAY_SESSION_RUNBOOK.md](docs/BAY_SESSION_RUNBOOK.md)
is the preflight checklist, the phone camera settings (1080p60, not 4K, and why), the measured
timings, and what to check when it doesn't work.

**The third file started the analysis, until M29 closed the route.** When a swing had all three roles, a background worker
runs frozen Python's pipeline, the one `golf-lab analyze` ports — pose per view, the shot screen, scoring,
alignment — and the swing gets a **View results** link on the upload page. Nothing auto-runs on
a partial bundle: no timeout guesses right about whether the second phone is still walking back
from the bay. Shot the swing from one angle on purpose? **Analyze anyway** on that swing runs it
without the missing pieces, after warning you the result will be thinner. A face-on clip is the
one hard requirement — every checkpoint is measured from it.

Uploads never wait on analysis: the pipeline runs in a thread, so you can be uploading the next
swing while the last one is still being posed (~30 s for a 30 fps pair, minutes at 4K60).

The results page shows the score, each checkpoint against its tour band and percentile, the
ranked tips, Claude's written verdict if a key is configured, the HD Golf numbers, and the two
views side by side. Run the server with `python scripts/run_server.py` and watch the terminal —
the worker narrates every step.

> **OpenH264 warnings on every render are expected and harmless.** OpenCV's bundled FFmpeg ships
> no libx264, only libopenh264, and dlopen's a DLL that isn't included — so it prints
> `Failed to load OpenH264 library` and gives up. OpenCV then falls back to Media Foundation,
> which encodes genuine H.264, which is what makes `aligned.mp4` playable in the phone browser.
> Dropping [openh264-1.8.0-win64.dll](https://github.com/cisco/openh264/releases) on the DLL
> search path silences the noise; nothing else changes. If both paths ever fail the renderer
> falls back to `mp4v`, records that it did, and the results page says the clip needs VLC.

Notes: Funnel needs a `funnel` node attribute in the tailnet policy file, only listens on
443/8443/10000, and is relayed with undisclosed bandwidth limits — prefer Serve for your own
phones. Without `GOLF_UPLOAD_TOKEN` set, `/api/` is unauthenticated, which is only acceptable
tailnet-only; `run_server.py` refuses a non-loopback `--host` in that state.

The default port is 3000 rather than 8080 because Windows reserves 8069–8168 (and 7969–8068,
8169–8268) on this machine, so 8080/8000/8443 fail to bind with `WinError 10013`. Check with
`netsh interface ipv4 show excludedportrange protocol=tcp`.

### Claude coaching (M6)

With an Anthropic API key configured, every analyzed swing also gets a short written verdict —
the paragraph a coach gives walking back from the bay, written from the same numbers the page
shows and nothing else.

```bash
pip install -e '.[llm]'
cp .env.example .env          # skip if you already have one
```

Then put `GOLF_ANTHROPIC_API_KEY=sk-ant-...` into `.env` **with an editor**, not with
`echo "..." >> .env`. On Windows, PSReadLine records every command you type into a plaintext
history file that survives reboots, so `echo` leaves a copy of the key somewhere you will never
think to clear. The key itself is held as a `SecretStr` and masked everywhere but the one call
that needs it (ADR-019).

That is the whole setup. With no key the call is skipped, the swing still scores, and the results
page says why in its notes — coaching is the last thing that happens to a result and is never
allowed to cost you one. `--no-coaching` turns it off for a run even with a key set.

The prose is always attributed to the model that wrote it, on the page and in `analysis.json`
(`feedback.coaching`). That is not decoration: everything else on that page is measured, and a
reader has to be able to tell which is which. The prompt carries the same standing caveats the
MCP server shows a client — they live in one place, `contracts/caveats.py`, because two copies
of load-bearing prose is one copy going stale.

### Asking Claude about your swings (MCP)

`golf-mcp` is the server, in Rust since M29 (`crates/mcp`, on the `rmcp` SDK). It speaks stdio,
which is what Claude Desktop and Claude Code both use, and reads `data/processed/` under the
repository unless `--sessions-dir`, `--shots-dir` or `--golfers-dir` (or their `GOLF_*_DIR`
variables) say otherwise. Build it, register the binary once, and you can ask about sessions in
plain language.

```bash
# Claude Code, from the repo root
cargo build --release -p golf-mcp
claude mcp add golf-coach -- "$(pwd)/target/release/golf-mcp.exe"
claude mcp list                  # golf-coach: …/golf-mcp.exe - ✔ Connected
```

For **Claude Desktop**, add this to `%APPDATA%\Claude\claude_desktop_config.json` (an absolute
path, doubled backslashes) and restart it:

```json
{ "mcpServers": { "golf-coach": {
    "command": "C:\\path\\to\\golf-coach\\target\\release\\golf-mcp.exe" } } }
```

Windows will not let `cargo build --release` replace `golf-mcp.exe` while a client is running it,
so close the client (or end its session) before rebuilding the server.

Then ask *"how did my swing on 2026-08-10 go?"* — the tools cover sessions, one swing's full
analysis, a session summary, recent shots, one golfer's history and bag, a simulated ball flight,
and the graded strike profile. The connect-time briefing carries the caveats every answer is to be
read with.

The offline research tooling for the reference corpus is archived in `archive/` (ADR-035 §5) and
needs pandas, numpy and scikit-learn installed by hand: [archive/README.md](archive/README.md)
says what is there, and [data/README.md](data/README.md) how to rebuild the corpus with it.

## Architecture

The Python packages under `src/golf_coach/` (frozen since M32, and ported to `crates/` piece by
piece — ADR-035), with a shared `contracts/` package as the seam every
module depends on — modules never import each other.

- **contracts** — shared Pydantic data shapes; the decoupling seam (ADR-008)
- **capture** — `VideoSource` port; `FileVideoSource` adapter over OpenCV
- **pose** — MediaPipe Tasks API → `FrameKeypoints` (33 landmarks/frame), plus overlay and
  side-by-side rendering
- **launch_monitor** — `ShotDataSource` port with mock / screen-OCR / composite adapters
- **analysis** — pure functional core, with **measuring split from judging** (M6.5): `measure.py`
  and `shot_measure.py` produce numbers with no band in sight, `checkpoints/` turns three of them
  into verdicts. The split is what lets a new metric be measured across the reference corpus
  *before* a band for it exists — bands are derived from those measurements, so the fused version
  could never let a new metric acquire one. Also: smooth → phases → checkpoints → score, plus
  two-view alignment on a normalized swing-time axis (ADR-015) and whole-bundle analysis
  (`analyze_swing_bundle`: face-on scored, down-the-line for anchors, shot attached)
- **feedback** — rule-based ranked tips (`rules.py`), plus the Claude coaching paragraph
  (`coach.py`, M6) written from those tips and the measured numbers, and stamped with the model
  that wrote it so prose is never mistaken for a measurement
- **storage** — flat-file, content-addressed swing-bundle store *(M7 Phase 3, trimmed)*;
  analysis artifacts land in the same swing directory. Beside it: the golfer registry, the
  declared bag (M9, ADR-024) and the career corpus reader, which is derived on every call and
  persisted nowhere
- **api** — FastAPI phone-upload server, the bundle pipeline, and the background worker that
  runs it when a swing completes *(M7 Phase 5)*

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) documents the system **as built**;
[docs/FLOW.md](docs/FLOW.md) documents the **target** design and build order.

## Tech Stack

| Layer | Technology | Status |
|-------|-----------|--------|
| Language | Python 3.11+ (backend/ML), JavaScript/React (UI) | Python in use |
| Pose estimation | MediaPipe Pose Landmarker, **lite** variant (Tasks API) | In use |
| Video processing | OpenCV | In use |
| Reference data | GolfDB — 1,399 hand-annotated tour swings (ADR-012) | In use, aggregates only |
| Shot data OCR | PaddleOCR, reading the HD Golf screen (ADR-014) | In use |
| Backend API | FastAPI | In use — phone upload server, loopback + Tailscale (ADR-016) |
| MCP server | Rust (`rmcp`), `golf-mcp` | In use — swings, shots, career and bag over stdio (M29) |
| Database | SQLite | Reserved, unused — storage is flat-file (see `storage/`) |
| LLM | Claude API (Anthropic), `claude-opus-5` | In use — per-swing coaching (M6) |

Heavy dependencies are optional extras, so the analysis core installs and tests with none of
them: `vision`, `api`, `llm`, `ocr`, `audio`, `dev`, and `all`. See
`pyproject.toml`.

## Project Structure

The layout and the reasoning behind it are documented in [ADR-008](docs/decisions/008-project-structure.md).
The core idea: a shared `contracts/` package is the seam every module depends on (modules
never import each other), I/O boundaries use swappable real/mock adapters, and the analysis
engine is a pure functional core. This is what lets sections be built independently and run
on simulated data before any hardware exists.

```
golf-coach/
├── README.md  ROADMAP.md  WORKLOG.md
├── pyproject.toml           # deps (base + optional extras) + tooling
├── Cargo.toml               # the Rust workspace: crates/
├── docs/
│   ├── README.md            # ⭐ documentation map — start here
│   ├── ARCHITECTURE.md      # the system as built
│   ├── FLOW.md              # the target design + build order
│   ├── PROJECT_CHARTER.md
│   ├── decisions/           # the ADRs, indexed in docs/README.md
│   └── archive/             # superseded milestone docs, kept as record
├── src/
│   └── golf_coach/
│       ├── contracts/       # ⭐ shared data shapes (Pydantic) — the decoupling seam
│       ├── capture/         # VideoSource port + file adapter
│       ├── pose/            # MediaPipe → FrameKeypoints + overlays
│       ├── launch_monitor/  # ShotDataSource port + mock/screen/composite adapters
│       ├── analysis/        # ⭐ pure functional core: smooth→phases→checkpoints→score,
│       │                    #   plus career mode: baseline → dispersion → tour comparison
│       ├── feedback/        # ranked rule-based tips (+ Claude coaching later)
│       ├── storage/         # flat-file stores: swing bundles (content-addressed),
│       │                    #   golfer registry, declared bag, career corpus reader
│       ├── api/             # upload server + bundle pipeline + background analysis worker
│       ├── mcp/             # MCP tools over swings, shots, one golfer's career and
│       │                    #   their bag (ADR-006)
│       └── config.py        # settings (the only env reader)
├── crates/                  # the Rust: the engine port, the stores, golf-lab, golf-mcp, the OCR
├── tests/                   # mirrors the package; the core suite runs on the base install
├── spikes/                  # throwaway exploration (e.g. the M1.5 detectability spike)
├── scripts/                 # what Python CLIs remain: ask_swing.py, run_server.py, conformance
├── archive/                 # the research record: reference-data tooling, replay harnesses
└── data/                    # gitignored: raw/ processed/ (incl. sessions/) models/ reference/
```

## Decision Log

All architectural and technology decisions are documented as ADRs in `docs/decisions/`, several
carrying dated addenda where reality corrected the original call.
[docs/README.md](docs/README.md) indexes them with statuses; see
[000-template.md](docs/decisions/000-template.md) for the format.
