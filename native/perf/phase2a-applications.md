# Phase 2a: the Applications screen against 3.x

Measured 2026-12-06 on the development PC: AMD Ryzen 7 5800X (8 cores, 16
threads), 32 GB, Micron 2300 NVMe, Windows 11 Pro (build 26300). 4.0 at
76d2aa2, release build; 3.x is this repo's 3.2.2 backend (`backend/`, Node 24)
and frontend (`frontend/`, Vite dev server). Both read the same registry and
disks, minutes apart. The OS file cache was warm for both (each ran the full
set several times that hour); a first boot is slower for both.

## What was compared

`native/perf/capture-3x.ps1` captured 3.x's answer for every Applications
endpoint into a fresh scratch folder, and every live comparison test ran
against it (`PRUNE_3X_DIR`, `PRUNE_3X_PROGRAMS`, `--include-ignored`). All
passed, with no drift: no row new since the capture, no Store id changed.

| What | 3.x | 4.0 |
|---|---|---|
| Registry rows (field by field) | 134 | 134, equal |
| Store apps (with NonRemovable) | 84 | 84, equal |
| Package-only Chocolatey rows | 18 | 18, equal |
| Browser extensions | 33 | 33, equal |
| Not registered folders | 5 | 5, equal |
| Windows features + updates | 13 + 6 | 13 + 6, equal |
| Program icons + package icons | 91 + 111 | 91 + 111, the same rows |
| Signatures (status and signer) | 106 | 106, 0 differ |
| Versions / install dates | 6 / 73 | equal |
| Other accounts | 3 | 3, equal |
| Header ("N installed applications") | 236 | 236 |

The plural messages were checked separately by `native/tools/check-plurals.mjs`
(3.x's own i18n in Node against the Rust catalog): 0 differences.

## Timings

**4.0**: `prune-core`'s `applications_timing` example (release; the harness
these numbers came from, committed afterwards as that example), three runs each;
the median, with the range. "Alone" is each lookup by itself, one after
another. "Together" is the real `loader::load_all` as the screen starts it,
with `folder-sizes.json` absent ("cold") or one run old ("fresh").

**3.x**: `time-3x.ps1`, each endpoint alone on a freshly started backend (new scratch
settings folder each time, so no snapshot or size cache), one request, timed
from the request; two runs. The in-app row is 3.x's own first launch in a
browser at 1264 x 800: the dashboard and then Applications asking as the
frontend does, timed by the browser from the first request.

| What | 3.x alone | 4.0 alone | 4.0 together (cold) |
|---|---|---|---|
| Registry list | 1.75 to 1.87 s | 0.04 s | 0.04 s |
| Sizes (40 measured) | 11.7 to 15.9 s | 1.34 s cold (1.09 to 1.37); 0.01 s with a fresh `folder-sizes.json` | 1.88 s |
| Program icons (91) | 5.6 to 6.5 s | 0.07 s | 0.31 s |
| Store apps | 7.7 to 8.6 s | 0.48 s, NonRemovable 1.15 s (the one PowerShell call) | 1.07 s |
| Package icons (111) | 7.9 s (after its own Store read) | 0.11 s | 1.71 s (waits on Store and extensions) |
| Signatures (106) | 8.6 to 15.2 s | 5.9 s (4.0 to 9.1) | 5.0 s |
| Versions / install dates | 3.3 to 3.8 s / 2.6 s | 0.10 s / 0.004 s | 0.25 s / 0.05 s |
| Not registered | 4.7 to 11.7 s | 0.83 s | 1.04 s |
| Windows features + updates | 1.9 to 2.0 s + 2.1 to 2.2 s | 2.5 s together (WMI) | 3.1 s |
| Running programs | 10.5 to 11.5 s (cold; it lists programs and Steam first) | 0.03 s | 0.03 s (the poll) |
| **Applications ready** (every row has name, icon, size) | **25.5 s** in the app on a first launch, from its first request (each request: list 2.1 s, Store 10.9, sizes 25.5; icons 12.0 and package icons 11.7, both asked 7.6 s in) | | **1.9 s** cold (1.88 to 2.30); **1.4 s** with sizes fresh (1.23 to 1.56) |
| Everything in (signatures last) | about 25.5 s | | 5.0 s cold, 4.4 s fresh |

The spec's target, "at least 2x faster than 3.2", is met by a wide margin:
about 13x on a first launch (25.5 s against 1.9 s). On later launches 3.x
shows its saved Store list, icon maps and kept sizes at once (not measured
here); 4.0 keeps no snapshot but the sizes, and is ready in 1.4 s then.

Notes:

- The plan's figures (written 2026-11-22) had 4.0 at 5.3 s cold with the
  size walk losing to the other threads. On this run the walk finishes at
  1.9 s together against 1.3 s alone, so the reorder the plan held in reserve
  (start the size walk before signatures and Not registered) is not needed.
- Signatures vary most (4.0 to 9.1 s alone across three runs): the first
  `WinVerifyTrust` of a catalog-signed file pays for loading the catalog
  database. They are not part of "ready": the Unsigned chip and badges fill in
  after the rows.
- One 3.x package-icons run took 28.2 s: it overlapped 3.x's own start-up
  housekeeping, which warms the Store list and both icon maps 20 s after the
  backend starts. That run is left out above.
- 3.x's in-app first launch includes its deferred queries (Applications'
  slower lookups start 7.6 s after the first request, when the dashboard has
  settled); that is how 3.x behaves for a person, so it is the number compared.

## Memory and idle

Unchanged on the Dashboard: this phase adds no subscription and no work before
the first frame (`tests/applications.rs` asserts both). Applications' own
working set and idle CPU are measured on the real window by the owner:
`prune-measure` launches the app on the Dashboard, and a `--screen` option
for it belongs to Phase 6. The Applications budget is 100 MB. What the screen
holds is bounded by design: 64 x 64 RGBA icons (16 KB each; 202 icons here,
about 3.2 MB, held twice as decoded pixels and as iced image handles, so
about 6.5 MB), and only the rows near the viewport are built.

## How to repeat

1. From the repo root: `native\perf\capture-3x.ps1 -Out <empty scratch folder>`.
2. `set PRUNE_3X_DIR=<that folder>` and `set PRUNE_3X_PROGRAMS=<that folder>\programs.json`, then from `native`:
   `cargo test -p prune-core --test programs_registry_live --test programs_dates --test programs_store --test programs_sources --test programs_unregistered --test programs_windows_items --test programs_accounts --test programs_icons --test programs_signatures --test programs_loader --test programs_versions -- --include-ignored --nocapture`
   (`programs_loader` prints each stage's arrival time; it is a debug build).
3. 4.0's side of the timings, from `native`:
   `cargo run --release -p prune-core --example applications_timing -- 3`
   (each lookup alone, then `load_all` with no `folder-sizes.json` and with the
   one it wrote, per run; it writes only that file, in a temp folder it removes).
4. 3.x's side, from the repo root: `native\perf\time-3x.ps1 -Runs 2` (each
   endpoint alone on a freshly started backend, stopped by its PID; settings in
   temp folders). The in-app figure is the browser's resource timing for
   `/api/programs*` on a first launch of 3.x's frontend at 1264 x 800, against a
   backend started the same way (no script: see the Task 25 report for how the
   frontend was pointed at port 3199 without a source change).
5. COM stress: `cargo test -p prune-core --test programs_com_stress -- --ignored` (about 50 s; passed 5 of 5 runs on 2026-12-06).
