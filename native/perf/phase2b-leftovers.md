# Phase 2b: the leftover scan against 3.x

Measured 2026-12-10 on the development PC: AMD Ryzen 7 5800X (8 cores, 16
threads), 32 GB, Micron 2300 NVMe, Windows 11 Pro (build 26300). 4.0 at
a188f3e, release build; 3.x is this repo's 3.3.0 backend (`backend/`, Node 24),
run from source on port 3199 with scratch settings. Both read the same
registry and disks the same day. The OS file cache was warm for both.

## What was compared

`native/perf/capture-3x.ps1 -Leftovers` asked 3.x's own `/api/leftovers/scan`
for every installed program, the request built the way 3.x's uninstall
dialog builds it (`deriveSearchTerm`, `anchorsFor`), and saved each request
beside its answer. `tests/leftovers_live.rs` replays every saved request
through 4.0's `scan_for_leftovers` and compares, per program and group:
whether it ran, every item (files by path, registry keys by canonical path
and value name, tasks by folder and name, services by name), each item's
confidence, and the held-back, excluded and truncated counts.

Safe (anchors only) and Moderate (the default) for all 139 programs,
Advanced for the 10 largest: 288 scans, 5,244 items compared, no
unexplained difference and one deliberate one (below).

## Time

3.x took 451 s for Safe, 1,017 s for Moderate and 180 s for Advanced:
1,648 s for the 288 scans. 4.0 replayed all 288 in 143 s, one run of the
test, about 11 times faster. 4.0 was not timed per mode.

## What the comparison found

1. **3.x cannot scan a program whose display name ends in a NUL.** Roblox's
   registry `DisplayName` is `Roblox Player for <user>` followed by a NUL
   character. 3.x's derived search name keeps it, and every group of the
   Moderate scan fails in about 1.5 s (`ok: false` for files, registry and
   tasks), every time. 4.0 scans it. For the comparison, 3.x was asked again
   with the NUL stripped from the saved request, and the saved request was
   patched to match. Fixed in 3.x since (302aa69): registry strings now end at their first NUL, as 4.0 reads them.
2. **3.x's registry scan can lose items to its 15 s PowerShell limit.** One
   re-capture of the Roblox scan returned 177 registry items, the next 181,
   with nothing on the machine changed; run directly in Node, 181. The 181
   answer is the one compared. 4.0 reads the registry in process, with no
   per-call limit to run into.
3. **Sizes.** 12 folder sizes differ. Both versions measure a leftover folder
   with the same bounds (200,000 entries, 8 s) and keep what they counted when
   a bound is reached. 3.x makes one `lstat` call per file and runs out of
   time on large folders; 4.0 takes sizes from the directory listing and
   finishes. Checked against a full `Get-ChildItem -Recurse` of each:

   | Folder | 3.x | 4.0 | Actual |
   |---|---|---|---|
   | Rainbow Six Siege | 12,541,133,471 | 64,661,318,349 | 64,661,318,349 |
   | `Programs\reroute` | 89,364,927 | 455,176,152 | 455,176,152 |
   | `Programs\triclaude` | 705,769,914 | 1,072,804,017 | 1,072,804,017 |

   The rest differ by a few kilobytes (Discord, Windhawk, NVIDIA, uv): live
   folders written between the two scans.

## The deliberate difference

Prune's own entry, Moderate: 4.0 holds back `%LOCALAPPDATA%\Prune`, which
3.x offers as a leftover. 4.0 protects both places Prune keeps a quarantine:
`%APPDATA%\Prune\quarantine` (the packaged app) and
`%LOCALAPPDATA%\Prune\quarantine` (a run from source, or the CLI). 3.x
protects only the one it is configured with, and offers the other folder,
quarantined backups and all. The test allows exactly this case and prints it.

The capture first ran 3.x without `UNREVO_QUARANTINE_ROOT`, so 3.x used its
from-source location and offered `%APPDATA%\Prune` instead. `capture-3x.ps1`
now sets it to the packaged app's location, and Prune's entry was
re-captured that way.

## How to repeat it

```powershell
.\native\perf\capture-3x.ps1 -Leftovers
```

then, from `native/`:

```powershell
$env:PRUNE_3X_DIR = "$env:TEMP\prune-3x"; cargo test --release -p prune-core --test leftovers_live -- --nocapture
```

The capture takes about 28 minutes. It only scans: nothing is removed. On
start, 3.x applies its quarantine limits, which do nothing with the scratch
settings (both limits off by default).
