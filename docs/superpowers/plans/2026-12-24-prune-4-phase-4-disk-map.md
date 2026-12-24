# Prune 4.0 Phase 4: Disk Map and Duplicates

**Goal:** the Disk Map and Duplicates screens do in 4.0 what they do in 3.x, faster. 3.x is the specification; nothing is added.

**Shape:** everything that can be worked out without a window is in `prune-core::disk`, one file per job, each naming the 3.x file it ports. The two screens in `prune-app` (`disk_map/`, `duplicates/`) follow Deep Clean's layout: `state` decides, `mod` carries out, the rest draws.

## The engine (`prune-core::disk`)

| File | Job |
|---|---|
| `ntfs/` | boot sector, runlists, file records, the tree, a whole volume: reads through a trait, so tests run on made-up volumes |
| `fast` | the elevated copy: asks once for all drives, writes its answer to a folder only this run knows |
| `walk` | the folder walk: sizes, size on disk, hard links once, progress, Stop |
| `live` | the picture while a walk runs |
| `exclude`, `fold`, `paths` | exclusions, folding small files, paths and moving one item to Quarantine |
| `archive`, `saved`, `compare` | 3.x's saved-scan files, both ways; the two newest automatic scans per drive; what grew |
| `duplicates` | same size, then first part, then SHA-256 |
| `view`, `colors`, `treemap`, `search`, `export`, `memory` | what the screens show |

## Differences from 3.x, all on purpose

- One elevated copy of Prune scans; there is no PowerShell and no worker process.
- A scan's tree stays in memory as itself and is never sent as JSON through a window, so the 2-minute limit on a duplicate search and the stream size limits are gone. The limits on how many files a folder lists are kept: they bound memory.
- Hard links are not reported as duplicates: removing one frees nothing.
- Files kept only in the cloud are never opened, so looking for duplicates downloads nothing.
- What the screens remember is in `%LOCALAPPDATA%\Prune\disk-ui.json`; 3.x kept it in the window's browser storage, which 4.0 cannot read.

## Tasks

- [x] 1. The engine and its tests (`tests/disk_ntfs.rs`, `disk_walk.rs`, `disk_saved.rs`, `disk_view.rs`)
- [x] 2. Disk Map: choosing a drive, scanning, the table, the map, the files list
- [x] 3. Disk Map: search, export, menu, properties, Quarantine with Undo, saved scans, what grew
- [x] 4. Duplicates
- [x] 5. Keyboard, screen reader, reduced motion; renders in both themes compared with 3.x
- [x] 6. Translations reviewed, real folders measured against 3.x, the gate. Left for the test install: the fast scan of a whole drive as administrator
