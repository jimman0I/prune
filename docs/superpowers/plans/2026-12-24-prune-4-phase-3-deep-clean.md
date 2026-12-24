# Prune 4.0 Phase 3: Deep Clean — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Everything 3.x's Deep Clean screen does works in 4.0 exactly as it does in 3.x: the 129 cleaning rules with every action kind (delete, registry, JSON, cookies, browser history, SQLite, profile-wide deep scan, free-space wipe, a shell command), Quarantine / Recycle Bin / Delete-now removal with optional overwrite, Shred, the free-space wipe, Junk files, the user's own rules and imported cleaner files, the scheduled clean and its report, and a command line (`prune-cli list | preview | clean`) that runs the same engine without a window. A Preview must list exactly what a Clean would take, and a Clean through Quarantine must be restorable by 3.x.

**Architecture:** All Windows and file logic goes in `prune-core` in one new module tree, `clean`, with one Rust file per 3.x file it ports (rules, expansion and globbing, guards, one module per action kind, the engine, jobs, junk, user rules, schedule). It reuses what 2b built (`removal::{quarantine, recycle, permanent, shred, regexe}`, `programs::protection`, `programs::loader`, `stats`, `uninstall::elevate`) and adds only what is missing (a file-edit variant of Quarantine, the full path guard, a SQLite layer, a minimal regex engine for the five built-in deep-scan patterns). Scans and cleans run on native worker threads that report events (`start`, `rule`, `progress`, `done`, `error`, the same five 3.x streams over SSE) to the UI through the effects pattern 2c used (`modal::worker_or`, generation-tagged answers). The screen is `prune-app::deep_clean`, built from `SoftButton`, `breath::bar`, `measure::fit` and the `access` tree like the Applications screen. The rule data is 3.x's `backend/src/data/cleaners.json`, embedded unchanged with `include_str!`, so there is one source of truth until the Electron tree is removed in 4.1.

**Tech Stack:** Rust 1.96, iced 0.14.0, windows 0.62.2 (new features listed in Task 1), serde_json. **Two new crates, each earning its place:** `rusqlite` with `bundled` (3.x ships a `sqlite3.exe` and spawns it for every database edit; 4.0 would have to ship and trust that exe; an in-process SQLite has typed errors, no process spawn and nothing extra to sign), and `regex` with default features off (the five built-in deep-scan patterns are regular expressions stored as data in `cleaners.json`, and a hand-written subset would be a second regex engine to get wrong). Everything else is hand-written, as in 2b: the wildcard matcher, the XML subset parser, the schedule arithmetic. `cargo deny check licenses` must stay green with both added.

**Spec:** `docs/superpowers/specs/2026-11-20-prune-4-native-rust-design.md`. Roadmap row 3: `docs/superpowers/plans/2026-11-20-prune-4-roadmap.md`. What this builds on: `2026-12-09-prune-4-phase-2b-uninstall.md` (its Quarantine, protections, elevation) and `2026-12-10-prune-4-quality-plan.md` (the finished look: measured text, `SoftButton`, breathing skeleton, accessibility tree). What comes after it: `2026-12-20-prune-after-4-plan.md` (Simple mode's Deep Clean "recommended" set and the Quarantine-inside-Deep-Clean rule are written against this engine; nothing here blocks them).

**How to read the tasks.** 3.x is the specification. Each task names the 3.x files it ports and the 3.x test files whose cases become its Rust tests, one Rust test per 3.x case, same name in snake_case, same inputs and expected values (case counts were taken from the 3.x tree on 2026-12-24). Where a task adds cases, they are listed. A 3.x behavior that looks wrong is matched and logged under "Deliberate differences" only if the fix is obvious.

## 3.x sources this phase ports

Backend `lib/`: `cleanerRules.js` (engine, 674 lines), `cleanGuards.js`, `exclusionInput.js`, `expandPath.js`, `cleanJobs.js`, `cleanJobRunner.js`, `cleanWorker.js`, `cleanWorkerHost.js`, `elevatedCleanWorker.js`, `junkPatterns.js`, `userRules.js`, `customLocations.js`, the cleaner-file importer (the `lib/` file whose name carries another product's name, deliberately not repeated here), `xmlParse.js`, `schedule.js`, `shredFile.js`, `topFiles.js`, `foldFiles.js`. `lib/cleanerActions/`: `delete.js`, `shell.js`, `winreg.js`, `json.js`, `jsonAddress.js`, `sqliteVacuum.js`, `sqliteExec.js`, `sqliteInspect.js`, `cookie.js`, `cookieSql.js`, `cookieDomains.js`, `chromeAutofill.js`, `chromeKeywords.js`, `chromeHistory.js`, `mozillaUrlHistory.js`, `mozillaFavicons.js`, `deepscan.js`, `wipeFreeSpace.js`. `services/`: `pathGuard.js`, `junkScan.js`, `leftoverProtection.js` (already `programs::protection::os_component_refusal`), `elevatedClean.js`, `scheduleRunner.js`, `scheduledCleanTask.js`, `scheduledCleanReport.js`, `localDrives.js`, `pendingReboot.js` (already `removal::quarantine::schedule_delete_on_reboot`), `stats.js` (already `stats`). `routes/`: `deepClean.js`, `junkFiles.js`, `shred.js`, `customCleaners.js`, `scheduledClean.js`, `automation.js`. `cli.js` (the `list`, `preview` and `clean` commands). Data: `data/cleaners.json` (129 rules, 44 categories), `data/cleanerIcons.json`.

Frontend: `components/DeepClean.jsx`, `DeepCleanTree.jsx`, `JunkFilesDialog.jsx`, `ShredDialog.jsx`, `WipeFreeSpaceDialog.jsx`, `CleanWarningDialog.jsx`, `lib/deepCleanScanCache.js`, `lib/deepCleanExpansion.js`, `lib/deepCleanSync.js`, and the Deep Clean text in `i18n/extras/deepClean.js` (the catalog keys already exist in all 40 `.ftl` files from Phase 1; Task 24 checks them).

3.x tests whose cases become Rust tests (counts from the tree): rules engine 184 (`cleanerRules*.test.js` x8 and `deepClean.guards.regression.test.js`), guards 29 (`cleanGuards` 24, `exclusionInput` 5), delete 31, SQLite 16, registry and JSON 40 (`winreg` 17, `json` 13, `jsonAddress` 10), cookies 25, Chrome and Firefox history 27, deep scan 28, free-space wipe 31, Shred 33, Junk files 63, user rules and import 91 (the importer's tests 33, `xmlParse` 22, `customCleaners` 14, `customLocations` 12, `userRules` 10), jobs, worker and route tests (`cleanWorker*`, `cleanJobs`, `deepClean*.test.js`, `elevatedNode`, `elevatedClean`) counted case by case in Task 14, schedule 43. The frontend's Deep Clean render tests (`DeepClean*` 249; the three dialogs 58: Junk files 17, Shred 28, free-space wipe 13) become the screen's state-machine and rendering tests in Part D, ported where the behavior is the screen's, dropped where it only tested React.

## Not in Phase 3 (each hand-off is named, so none is forgotten)

- **Dashboard "Clean recommended" card, the tray's Quick Clean, the Dashboard "last auto clean" line** (Phase 5): they call Task 13's `execute_rules` and Task 17's report reader, defined here.
- **The Settings panels** that edit what this phase reads (exclusions, recent-files guard, Delete-now, overwrite and wipe settings, Junk patterns, Custom locations, imported cleaner files, the cookie keep list, Automation, "also run when Prune is closed") are Phase 5's Settings screens. Their stores, validators and engines are built here, with the same normalizers 3.x uses, so Phase 5 only draws them. The Deep Clean screen itself shows the removal mode (Quarantine or Delete now for this run) and everything else it shows in 3.x.
- **The CLI's `programs` command** (Phase 5). `list`, `preview` and `clean` are built here: they are the engine's headless consumer, the scheduled task runs them, and they are the best live test harness the phase has.
- **Disk Map's delete** (Phase 4) reuses Task 3's `protection_reason`.

## Global Constraints

- **Exactly as 3.x.** Same rules, same wording, same defaults, same safety. One thing is judged strictly: *what Preview lists must be exactly what Clean takes.* The guards, the glob resolver and the file walker are one code path used by both, as in 3.x's `resolveActionFiles`; a task that adds a second path to the same files is rejected.
- **Reversible unless told otherwise.** Quarantine is the default; "Delete now" comes only from the saved setting or the confirm bar's explicit choice for one run; anything else (a missing key, a stray value, a value from a future version) is Quarantine. A removal override can only make a run safer, never more destructive (`cleanGuardsFrom` semantics). Overwrite passes apply only where a file is destroyed, never to what Quarantine or the Recycle Bin keep.
- **3.2 must restore what 4.0 quarantines**, and 4.0 must restore what 3.x quarantined. Batches written by a Deep Clean are `Deep Clean: <rule name>` manifests in 2b's exact format; a browser-data edit is the 3.x `quarantineFileEdit` shape (Task 5). Task 18 proves both directions.
- **`freedBytes` and `movedBytes` stay apart.** Freed is space that is back on the drive (deleted, or a database vacuumed in place); moved is what left its folder but still exists in Quarantine or the Recycle Bin. Never one summed "freed" figure (the 15.7 GB lie 3.x's comment records).
- **Held back is reported, never dropped.** Every file the guards refuse carries its reason ("in an excluded folder", "an excluded file type", "modified in the last N hours", "protected: ..."), the scan reports `heldCount`, and the summary says "and N files left alone".
- **Locked is not failed.** A locked file is skipped with a reason; with "delete locked files at restart" on it is handed to Windows (`scheduledForRestart`), which needs administrator and says so once, not per file.
- **Elevation only from a button the person pressed**, naming the rules it covers (those a scan marked `accessible: false`), through 2b's `uninstall::elevate` copy and its request hash; the elevated run uses the same guards the unelevated run would, passed in the request, never a second copy of the decision.
- **Windows through the `windows` crate**; programs Windows ships by full path (`prune_core::system`). Two programs stay, each because nothing else does the job: `reg.exe` for export/import of `.reg` backups (2b's `removal::regexe`), and `schtasks`-free Task Scheduler registration goes through the COM API. No PowerShell for anything this phase does (3.x used it for the Recycle Bin and a few queries; 2b already replaced them).
- **Nothing before the first frame, no timer at idle.** Deep Clean's work starts on a click or when the screen opens; the scheduler is the one timer, and it exists only while a schedule is switched on (Task 17); the dialogs have none.
- **Tests never touch the real machine's data.** Destructive tests use temp trees, a throwaway key `HKCU\Software\PruneTest-<16 hex>` (deleted in a drop guard), temp SQLite files, redirected data folders (`UNREVO_SETTINGS_PATH`, `UNREVO_CLEANERS_PATH`, the quarantine directory), **registry tests serialised on one lock held for the whole test** (run in parallel, `reg.exe` tests fail about one run in twenty, each time a different one, and never when run one at a time: found and fixed in Task 5, 0 of 120 after), and never raise UAC, write the real `RunOnce` key, or fill a real drive. The free-space wipe's tests use a tiny RAM-sized fixture volume or the injectable fill function, never a drive. Live comparisons only read.
- **i18n.** Every key a Phase 3 view uses exists in all 40 `.ftl` languages with no `needs-review` entry; `deepClean.*`, `deepCleanV3.*`, `deepCleanRunRemovalV1.*`, `junkFiles.*` and the Shred and Wipe keys are checked in Task 24.
- **The look is the finished look.** No uppercase-tracked labels, real dashes, nothing said twice, paths shown in full wherever one is shown (issue #13), no emoji, no hover-only text, buttons are `SoftButton`, text cuts through `measure::fit`, the tree has an `access` snapshot and no screen is done until Narrator can use it (quality plan, "Spike result").
- No AI attribution in commits. Never write the names of competing cleaner or uninstaller products anywhere, including comments and test names; the 3.x files name a standard cleaner-file format and its rule source in a few comments: ports say "the standard cleaner file format" and "the standard deep-scan definitions". Work on master; never push. Dependencies as listed above, nothing else.

## Deliberate differences from 3.x

1. **SQLite runs in process (`rusqlite`, bundled) where 3.x spawns `sqlite3.exe`.** The statements are the same (`DELETE ... ; VACUUM`, the same table-detection query, the same keep predicates), and a database another program holds open fails the same way, as a lock reported in `skipped`. No `sqlite3.exe` is shipped; `UNREVO_SQLITE3_PATH` has no meaning in 4.0.
2. **A registry key's presence is read through the registry API**, not by spawning `reg query` (3.x spent about 45 ms a call on it and a 5 s timeout). Same answers (a key that cannot be opened for any reason, access denied included, reads as absent, as `reg query` gave 3.x); removal still exports a `.reg` backup first through `reg.exe` (2b).
3. **A scan can be stopped inside a rule.** 3.x's synchronous per-rule scans could not be interrupted ("per-rule granularity is the honest limit"); native worker threads check a cancel flag per directory entry, so Stop is prompt on a 33 GB shader cache. A clean still finishes the rule it is in (a batch half-moved into Quarantine is worse than a finished one); there is no 30 s forced end, because a native thread cannot be killed safely. Stop on a clean shows "Stopping after this rule" and keeps the window usable.
4. **The remembered scan is a file, not browser storage.** 3.x keeps the last complete scan, the tree's expanded categories and the "pinned" log in the renderer's localStorage (`deepCleanScanCache.js`, `deepCleanExpansion.js`). 4.0 keeps the same content, with the same fingerprint rule (exclusions, rule set, app version), in `%LOCALAPPDATA%\Prune\deep-clean-ui.json` (beside the settings when `UNREVO_SETTINGS_PATH` moves the profile, as the browser storage moved with it); 3.x does not read it and 4.0 does not read 3.x's, so each build starts with no remembered scan once.
5. **The rule file is embedded**, with `UNREVO_CLEANERS_PATH` still swapping in another whole rule set (how the CLI's tests and Task 18 run a real clean against a temp folder).
6. **Recycle Bin results are per item** (2b's `IFileOperation` callback), where 3.x's PowerShell left some paths in neither list.
7. **A rule path with no drive letter matches nothing.** 3.x takes the first segment as a drive without checking, so `\x` (what `%USERPROFILE%\x` becomes when that variable is not set, which 3.x's own comment says should "match nothing") was read against the process's working folder. UNC paths match nothing for the same reason. A matched path that is itself a junction is still entered, as in 3.x (it is what makes a redirected Temp folder cleanable); only links met *inside* a walk are skipped.
8. **In a path segment only `*` is a wildcard.** 3.x builds a regular expression from the segment with `*` turned into `.*` but leaves `?` alone, so a `?` next to a `*` would silently mean "the previous character is optional". No rule does that; `?` is an ordinary character here.
9. **A file Quarantine could not move is reported.** 3.x's delete action takes `freedBytes` and the batch from the manifest and ignores the manifest's failed list, so a file that could not be moved appears in neither the skipped list nor the totals. 4.0 adds each failed file to `skipped` with Quarantine's own reason (Review Focus 2: a partly failed removal must never read as complete).
10. **Freed and moved are separate fields from the start** (`ActionResult.freed_bytes` and `moved_bytes`), where 3.x has one `freedBytes` and a flag (`quarantineBatch` or `recycled`) that the engine's tally reads afterwards. Same numbers, but the two can no longer be summed by mistake.
11. **A value in a key that is itself removed whole is dropped from the registry list.** 3.x drops targets *below* a whole-key target (their export would run after the parent was gone and be misreported as "protected or could not be removed") but not a value in that very key, which fails the same way. 4.0 drops it too.
12. **A shell command is a program Windows ships, started by full path.** 3.x gives the first word to the operating system's lookup (working folder, then PATH). 4.0 starts `<name>.exe` from System32 and refuses a first word that names a path.
13. **The JSON action keeps numbers exact and reads only real keys.** 3.x parses and re-serialises through JavaScript, whose numbers are doubles, so any integer past 2^53 (browsers store timestamps that large) is silently changed by the rewrite; it also reads inherited names (`constructor`, `toString`) off an object as present keys, and walks arrays. 4.0 keeps every number as written (and the key order), looks only at an object's own keys, and walks objects only (an address is plain keys, never an index).
14. **The cookie keep list is a temporary table, not one long condition.** 3.x chains every domain into one `OR` expression of hand-escaped literals; SQLite refuses that past a few hundred terms ("expression tree is too large") and the rule then silently does nothing. 4.0 binds the domains into a temporary in-memory table (never written to the cookie file) and matches the same way.
15. **A browser database edit is one transaction.** 3.x's command-line tool carries on past a statement that fails and can leave a half-edited file; in 4.0 the deletes all happen or none do.
16. **A database is checked and settled before it is copied aside.** It must be writable now (a running browser's file is skipped with no copy made), and anything still in its write-ahead log is folded into the main file first, which is all Quarantine copies. A whole cookie file being removed is settled the same way.
17. **A `Bookmarks` file that does not say what is bookmarked is unreadable.** Valid JSON without a `roots` object reads in 3.x as "nothing bookmarked" and all history goes; 4.0 leaves the history alone.
18. **The wipe's filler reaches the disk before it is deleted.** Each filler file is flushed. 3.x flushes only the estimate's sample, and data still in Windows's cache when a file is deleted is thrown away, so the end of each pass may overwrite nothing.
19. **One wipe at a time means across processes.** A lock file beside the settings holds it, so a scheduled or elevated clean and the app cannot wipe at once, and the start-up sweep leaves a running wipe's filler alone.
20. **A wipe folder that is a junction or link is refused**, so filler is never written, and nothing deleted, somewhere else.
21. **The estimate's speed sample never writes more than the wipe would.** 3.x writes for a full second however little is free, past the reserve on a nearly full drive.
22. **A saved wipe drive is checked against the fixed disks when the wipe runs**, not only when it is estimated.
23. **Overlapping folders are counted once in a preview.** A custom location and a folder inside it are named twice; 3.x counts the shared files twice and then cleans them once.
24. **A wipe or a file edit that cannot run is reported on its own rule** and the clean goes on. In 3.x the error ends the whole run.
25. **The elevated clean is waited on for 30 minutes**, not 2: giving up does not stop the elevated copy, it only reports a failure while it carries on.
26. **The elevated copy refuses the whole request when it does not know an id**, and takes only ids and guards, never paths or commands.
27. **Junk patterns are matched without a regular expression**, by a `*`/`?` matcher that cannot be made to backtrack badly.
28. **A path sent to removal is judged even if the scan never showed it**, as in 3.x; the 200-row cap on the returned skipped list is left to the screen.
29. **The elevated copy cleans Prune's own rules only.** A custom location or an imported cleaner is left out of an administrator clean (`jobs::elevatable`): those files can be changed without administrator rights, so nothing that runs as administrator reads them.
30. **A stored imported cleaner larger than 8 MB is skipped when read**, so a planted file cannot make every load slow.
31. **The Windows task is registered straight from the definition** through Task Scheduler's own interface; 3.x writes it to a temporary file and runs `schtasks`. Nothing is left on disk that could be changed between writing and reading.
32. **The scheduled runner reads the settings again before it records a run**, so a setting changed while a clean was running is not written over (3.x saves the copy it read before the run).
33. **A file this account may not even look at makes its rule say "needs administrator".** Node asks Windows for such a file's size by name, which newer Windows answers, so 3.x lists a Defender log it can neither open nor move. Seen on two rules, `defender_history` and `defender_logs`, in a run without administrator rights.
34. **Where a line has no room, a rule's size goes under its name and its description is left out.** That is the narrow list a clean shows beside its log. 3.x squeezes the description to a word a line there.
35. **A stopped clean's banner says "Cleanup stopped." and is amber.** 3.x says it only on the toast, and the banner that stays reads as a finished clean.
36. **Stop on a clean reads "Stopping after this one…" until the rule it is on is finished.** 3.x's Stop looks as if nothing was pressed.
37. **"Last measured" uses 3.x's own wording from a table** (`locales/relative-time.json`, written by `native/tools/relative-time.mjs`): Windows has no such text of its own.
38. **Shred judges a path by where it really leads.** A link or a short 8.3 name that ends in a protected place is refused like the place itself; 3.x reads only the text of the path.
39. **After Stop, Shred still lists what could not be shredded and what was left alone.** 3.x shows only the count.
40. **Nothing can join Shred's list while it is being counted.** In 3.x a file dropped on the dialog in that moment is shredded without having been in the count the person agreed to.
41. **The wipe uses the drive chosen in its dialog even if the settings file cannot be written.** The choice is set in memory before the rule is ticked, so 3.x's "could not save" state is not needed.
42. **Junk files keeps Scan and Stop in view.** In 3.x they are the last line of a part that scrolls, and with a folder or two added Stop is cut off at the bottom.
43. **An open Junk files question is dropped when the last file is unticked.** Its number would be 0.
44. **Shred's drop area has a plain line around it, not a dashed one.** The renderer draws no dashes.
45. **An Undo after a new junk scan does not add its files to that scan's list.** They came from another scan, possibly of other places; 3.x mixes them in.
46. **There is no "nothing scanned yet" panel.** 3.x shows it until the rules arrive over HTTP; here they are read from Prune's own files in a few milliseconds, and the place is empty for that moment.
47. **The schedule is checked for only while one is on.** 3.x's timer always runs and finds nothing to do. Turning a schedule on or off starts or ends the check at once.
48. **A screen reader hears the result and the question in the bar.** In 3.x neither the banner nor the bar on this page is marked to be read out when it appears.

Add to this list as tasks find more; each entry says what 3.x did and why the fix is obvious.

## Review Focus

1. **A rule that takes too much.** A glob that matches a parent (`**`), a user rule or imported cleaner that names a protected place, a deep scan matching inside Windows or another program's folder, a junk pattern that matches a program. Every one must be refused by the same guards at scan *and* at removal, on the paths the window sends back, because a removal route can be handed a list the scan never produced.
2. **Freed versus moved.** Any summary, banner, history line or the lifetime "freed" total that counts Quarantine's contents as space back. `stats::record_freed` receives only `freedBytes`.
3. **Corrupting a browser's data.** An edit made while the browser is running, a keep list that matches nothing, a bookmark file that cannot be read (history must then not be cleared, not cleared without the bookmarks), a half-written edit. The original is in Quarantine before the edit, the edit swaps in atomically, a locked file is skipped.
4. **A preview that promises what the clean does not do** (the drift the shared resolver exists to prevent), or a clean that touches a file the preview did not list. Task 18's live comparison and the property test in Task 13 check this directly.
5. **The free-space wipe leaving the drive full.** A Stop, a crash, a kill; the reserve (the larger of 2 GB and 2 % of the drive) kept the whole time; leftovers removed at the next start; only one wipe at a time; never on a drive the list of fixed drives does not contain.
6. **An elevated run that is not the run the person saw.** The rule ids, the guards and the removal mode in the request are hashed (2b's mechanism); the elevated copy refuses a request whose hash does not match; it never runs a rule id it does not know.
7. **3.2 cannot read what 4.0 wrote** (or the reverse): a manifest field renamed, a `.reg` file in another encoding, a report with a field 3.x drops. Task 18 restores both ways.
8. **A screen that can be left in the middle of something.** Closing or leaving Deep Clean while a clean runs must not lose its result or its Quarantine batch ids; leaving during a scan leaves it running, as in 3.x (which keeps the screen mounted), and coming back shows it where it got to; a result banner survives a rescan only as 3.x's does.

## Shared types (defined in the tasks named; listed here so every task uses the same names)

```rust
// prune_core::clean::rules (Task 1)
pub struct Rule { pub id: String, pub category: String, pub name: String, pub description: String,
                  pub is_safe: bool, pub recommended: bool, pub risky: bool, pub confirm_every_time: bool,
                  pub requires_program: Option<String>, pub actions: Vec<Action>,
                  pub user_defined: bool, pub imported: bool }      // serde: 3.x's camelCase field names
pub enum Action {                                                   // serde: `{"type": "...", ...}`
    Shell { command: String },
    Delete { paths: Vec<String>, exclude_names: Vec<String>, files_only: bool, user_defined: bool },
    SqliteVacuum { path: String },                                  // "sqlite.vacuum"
    Winreg { key: String, value: Option<String> },
    Json { path: String, address: String },
    Cookie { path: String },
    ChromeAutofill { path: String }, ChromeKeywords { path: String }, ChromeHistory { path: String },  // "chrome.*"
    MozillaUrlHistory { path: String }, MozillaFavicons { path: String },                               // "mozilla.*"
    Deepscan { root: String, patterns: Vec<String> },
    WipeFreespace,                                                  // "wipe.freespace"
}

// prune_core::clean::guards (Task 3)
pub struct CleanGuards { pub exclude_folders: Vec<String>, pub exclude_extensions: Vec<String>,
                         pub cookie_keep_list: Vec<String>, pub skip_recent_hours: f64,
                         pub auto_quarantine: bool,            // false = Recycle Bin
                         pub removal: Removal,                 // Quarantine | Delete
                         pub overwrite_passes: u32,            // 0, 1 or 3
                         pub wipe_drive: Option<String>, pub wipe_passes: u32,
                         pub delete_locked_on_restart: bool,
                         pub installed_program_names: HashSet<String> /* lower case, not saved */ }
pub struct Held { pub path: String, pub reason: String }           // 3.x { path, reason }

// prune_core::clean::engine (Tasks 4, 13)
pub struct TopFile { pub path: String, pub size_bytes: u64 }       // the 200 biggest, topFiles.js FILE_LIST_LIMIT
pub struct RuleScan { pub id: String, pub size_bytes: Option<u64>, pub file_count: Option<u64>,
                      pub held_count: u64, pub present: bool, pub accessible: bool,
                      pub files: Option<Vec<TopFile>>, pub files_listed: bool, pub incomplete: Option<String> }
pub struct RuleResult { pub id: String, pub freed_bytes: u64, pub moved_bytes: u64, pub skipped: Vec<Held>,
                        pub registry_keys_removed: Option<u64>, pub vacuumed: bool, pub edited: bool,
                        pub wiped: bool, pub scheduled_for_restart: Option<u64>, pub recycled: bool,
                        pub quarantine_batch: Option<String>, pub ran_command: bool, pub error: Option<String> }
pub struct Progress { pub id: String, /* + what 3.x's deepscan and wipe report: entries, matches, bytes, pass */ }
pub enum Event { Start { total: usize }, Rule(RuleItem), Progress(Progress), Done(Summary), Error(String) }
pub struct Cancel(Arc<AtomicBool>);                                // cloneable; checked per entry in walks

// prune_core::clean::junk (Task 15)
pub struct JunkPattern { pub pattern: String, pub enabled: bool }
pub struct JunkFile { pub path: String, pub size_bytes: u64, pub modified_ms: u64, pub pattern: String, pub tick: bool }

// prune_core::clean::schedule (Task 17)
pub struct Schedule { pub enabled: bool, pub frequency: Frequency, pub weekday: u8, pub hour: u8, pub minute: u8,
                      pub task: ScheduledTask /* scan | clean */, pub last_run_at: Option<i64>, pub last_result: Option<Value> }
```

---

### Task 1: Dependencies, data locations, the rule model and the data

**Files:**
- Modify: `native/crates/prune-core/Cargo.toml` (`rusqlite = { version = "0.44", features = ["bundled"] }`, `regex = { version = "1", default-features = false, features = ["std", "unicode-case"] }`, and the windows features the later tasks name, added where first used), `native/crates/prune-core/src/lib.rs`, `native/crates/prune-core/src/data_dirs.rs` (`deep_clean_ui_file()`, `imported_cleaners_dir()`, `wipe_dir()`, `scheduled_clean_report_dir()`, each 3.x's name and place: beside `settings.json`, or under `%LOCALAPPDATA%\Prune` where 3.x's `scheduledCleanReport.js` writes)
- Create: `native/crates/prune-core/src/clean/mod.rs`, `native/crates/prune-core/src/clean/rules.rs`
- Test: `native/crates/prune-core/tests/clean_rules.rs`

**Interfaces:**
- Produces: `rules::{Rule, Action, load_builtin() -> Result<Vec<Rule>, RuleError>, load_all(user: &[Rule]) -> Result<Vec<Rule>, RuleError>, normalize(rule: &Rule) -> Result<Rule, RuleError>}`. `load_builtin` reads `UNREVO_CLEANERS_PATH` when set (that file is the whole set, no user rules added, as in 3.x `loadCleanerRules`), else the embedded `include_str!("../../../../../backend/src/data/cleaners.json")`. `normalize` is `normalizeRule`: a rule with `actions` is returned as is; `command` becomes one `Shell`; `paths` becomes one `Delete` carrying `excludeNames`; none of the three is an error that names the rule id.

- [ ] **Step 1: Write the failing tests.** Port `cleanerRules.test.js`'s normalization cases (the legacy `paths` and `command` forms, a rule with `actions`, the malformed rule naming itself). New: `embedded_rules_match_3x_data` (129 rules, 44 categories, ids unique, the counts by action after normalization: delete 104 = 8 + 96 legacy, winreg 40, cookie 7, deepscan 5, `chrome.history` 3, `chrome.autofill` 3, `chrome.keywords` 3, shell 1, `wipe.freespace` 1; 36 risky; 8 with `requiresProgram`; the one `confirmEveryTime` rule is `system_empty_space`), `every_rule_has_name_category_description`, `unknown_action_type_names_the_rule` (a data error, never a silent skip), `serde_round_trip_keeps_3x_field_names`, `override_file_replaces_the_whole_set` (writes a temp rules file, sets the variable in a guarded test, checks no built-in rule leaks in). The shipped data has no `sqlite.vacuum`, `json` or `mozilla.*` rules (the engine supports all of them, and tests cover them); the live comparison in Task 18 therefore covers the shipped subset, and the other kinds are covered by their own tasks' tests.
- [ ] **Step 2: Run** `cargo test -p prune-core --test clean_rules`. Expected: FAIL.
- [ ] **Step 3: Implement.** `cargo deny check licenses` must pass with the two new crates.
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): Deep Clean rule model and the embedded rule set`

---

### Task 2: Path expansion, globbing and the file walk

**Files:**
- Create: `native/crates/prune-core/src/clean/expand.rs`, `native/crates/prune-core/src/clean/glob.rs`, `native/crates/prune-core/src/clean/top_files.rs`
- Test: `native/crates/prune-core/tests/clean_glob.rs`

**Interfaces:**
- Produces: `expand::expand_path(raw: &str) -> String` (`expandPath.js`: `%APPDATA%`, `%LOCALAPPDATA%`, `%SYSTEMROOT%`, `%WINDIR%`, `%PROGRAMDATA%`, `%SYSTEMDRIVE%`, `%PROGRAMFILES(X86)%`, `%PROGRAMFILES%`, `%USERPROFILE%`, `%TEMP%`, `%COMMONAPPDATA%`, `%LOCALAPPDATALOW%`, `%WINDOWSSYSTEM%`, case-insensitive; an unset variable expands to nothing, so the path matches nothing; a leading `~` is the profile), `glob::{path_to_segments, resolve_glob(base: &str, segments: &[&str]) -> Vec<String>, collect_files(target: &str, sink: &mut dyn FnMut(FoundFile), denied: &mut Vec<String>, exclude_names: Option<&HashSet<String>>, files_only: bool)}`, `top_files::TopFiles::new(limit)` (`createTopFiles`, limit 200) and `merge_top_files`. `FoundFile { path, size_bytes, mtime_ms }`.
- Reuses: `programs::walk` (2a's `FindFirstFileExW` reader, junctions and symlinks not followed) for every directory read, so sizes match `measureDirectory` as the uninstall scan's do.

Semantics to match: a `*` inside one segment is a case-insensitive wildcard for that segment (`thumbcache_*.db`, Firefox's random profile folder); a segment that is exactly `**` is zero or more directory levels, only real directories descended (a link never is), `**\**` collapses, a trailing `**` is just the base; a path with no `*` resolves to itself without listing anything; a directory that refuses to be listed goes in `denied` (EPERM/EACCES), a missing one is nothing (a missing wildcard parent is zero matches, not an error), and a denied directory is **not** an empty one; an entry named in `exclude_names` is skipped by basename before it is even stat'ed; `files_only` takes only files and does not walk a matching folder; results are de-duplicated case-insensitively.

- [ ] **Step 1: Write the failing tests.** Port the glob and `collectFiles` cases from `delete.scanFiles.test.js`, `cleanerRules.files.test.js` and `cleanerRules.expand.test.js`, and `topFiles` (keeps the 200 biggest, merges lists, ties stable). New: `a_junction_is_never_descended` (a real junction in a temp tree, created with the API 2b's tests use), `denied_directory_is_not_empty` (a directory with a deny ACE for the test user, removed in a drop guard), `double_star_reaches_each_file_once`, `unset_variable_matches_nothing`, `wildcard_is_case_insensitive`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean path expansion, globbing and the file walk`

---

### Task 3: The guards, the path guard and the settings translation

**Files:**
- Create: `native/crates/prune-core/src/clean/guards.rs`, `native/crates/prune-core/src/clean/path_guard.rs`
- Modify: `native/crates/prune-core/src/settings.rs` (typed readers for the clean settings, normalized wherever settings are read or written, as `normalizedChoices` does)
- Test: `native/crates/prune-core/tests/clean_guards.rs`

**Interfaces:**
- Produces: `guards::{DEFAULT_EXCLUDED, normalize_path, to_exclude_pattern, is_excluded, matches_extension, is_too_recent, hold_reason, partition, CleanGuards, CleanGuards::from_settings(&Settings, Option<&str> /* removal override */)}`, `path_guard::{protection_reason(path: &str, env: &Env, overrides: &Overrides) -> Option<String>, is_protected_path}`.
- **`permanent_deletion_refusal` is not this function.** 2b's is the *uninstall* variant (it drops the Program Files rule and allows a program's own Prefetch trace). Deep Clean's guard is 3.x's `protectionReason`: a path that is empty, relative or climbing (`..`) is refused; a whole drive; Windows itself; Program Files and (x86) ("installed programs are removed by uninstalling them"); `C:\Users` and every immediate child (a whole profile); Prune's own Quarantine and anything containing it, in 3.x's order, because the reason is shown. `deleteRefusal` calls it with the Windows and Program Files roots blanked (Windows' Temp, Prefetch and logs and program caches are ordinary targets and sit under those), so the Rust port takes `Overrides { system_root, program_files, program_files_x86, users_root, quarantine_root }`. Disk Map's delete (Phase 4) calls the same function with no overrides.
- `DEFAULT_EXCLUDED` is 3.x's sixteen lower-case path fragments (`/system volume information/`, `/$recycle.bin/`, `/_restore/`, `/config.msi/`, `/windows/security/`, `/windows/system32/catroot/`, `catroot2`, `usmt`, `/windows/servicing/`, `/windows/winsxs/`, `/windows/twain_32/`, `/uninstall information/`, `/quarantine/`, `/virusdefs/`, `/sendto/`, `/i386/`), compared against a lower-cased, forward-slashed, separator-wrapped path by substring; the user's folders are added, never replace them; a user entry `C:\Games` must not exclude `C:\GamesBackup`. `skip_recent_hours` 0 disables the recency guard. `hold_reason` returns, in 3.x's order and wording: "an excluded file type" / "in an excluded folder", "modified in the last N hours", "protected: <reason>" (only for `user_defined` rules).
- `from_settings` is `cleanGuardsFrom`: `autoQuarantine` is false only when explicitly false; `removal` is `delete` only for exactly that string from the override or the saved `deepCleanRemoval`; `overwritePasses` is 0 unless `overwriteBeforeDelete` is exactly true, then 1 or 3; `wipeDrive` is `D:` or nothing; `deleteLockedOnRestart` only for exactly true. A hand-edited settings file cannot smuggle a destructive value past a switch.

- [ ] **Step 1: Write the failing tests.** Port `cleanGuards.test.js` (24), `exclusionInput.test.js` (5) and `pathGuard.test.js`; 3.x has no direct tests for `cleanGuardsFrom` (only the regression file touches it), so its cases are written from its semantics. `deepClean.guards.regression.test.js` exercises Custom locations, imported cleaners, Shred and the wipe together, so it is ported in Task 13 (the engine) and Task 18. New: `override_can_only_make_a_run_safer` (an override of `delete` on a Recycle Bin setting is still the Recycle Bin; a stray string is the saved setting), `a_protected_place_is_refused_even_with_empty_overrides` (a whole drive, `C:\Users\x`, the Quarantine), `the_reason_is_the_most_specific_one` (`C:\Users` says "every user account", not "holds Prune's quarantine").
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean guards, the path guard and the clean settings`

---

### Task 4: The delete action

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/mod.rs`, `native/crates/prune-core/src/clean/actions/delete.rs`
- Test: `native/crates/prune-core/tests/clean_delete.rs`

**Interfaces:**
- Produces: `delete::{resolve_action_files(expanded_paths, guards, exclude_names, opts) -> ResolvedFiles { files, denied, held }, scan(action, guards) -> DeleteScan, execute(action, rule_name, guards, store: &Store) -> ActionResult, execute_files(candidates, held, rule_name, guards, store) -> ActionResult}`. `execute_files` is the removal half shared by `delete`, `deepscan` and Junk files: a locked-file check (open for read and write; the codes `EBUSY` and `EPERM` mean another program has it), then, per `guards`: **permanent** (`removal == Delete`: refused by `protection_reason` with the blanked-root overrides, then `removal::permanent::remove_permanently` with the overwrite passes), **Recycle Bin** (`auto_quarantine == false`: `removal::recycle::send_to_recycle_bin`; freed is summed from what actually went), else **Quarantine** (`Store::quarantine_and_delete` with the program name `Deep Clean: <rule name>` and no registry keys). The scan judges file by file as it walks and keeps only the totals and the 200 biggest, never the whole list (a rule can match millions of files); the walk shares `resolve_action_files`'s checks so the numbers agree.
- Locked files: pre-filtered out of the batch so one locked file cannot abort a Quarantine move; with `delete_locked_on_restart` and a locked code, `schedule_delete_on_reboot` (2b), the first failure that reads as missing administrator stops further attempts and the rest are skipped with the same honest reason ("locked, and could not be scheduled for deletion at restart (needs administrator)").

- [ ] **Step 1: Write the failing tests.** Port `delete.test.js` (5), `delete.locked.test.js` (7), `delete.overwrite.test.js` (3), `delete.scanFiles.test.js` (6), `delete.userDefined.test.js` (10), against temp trees and a throwaway Quarantine root. New: `scan_and_execute_agree_on_the_files` (a property test: for random trees, rules and guard sets, the set Preview counts equals the set Clean takes), `overwrite_never_touches_what_quarantine_keeps` (the quarantined copy is byte-identical to the original), `a_locked_file_does_not_abort_the_batch` (a file held open with a share-deny handle), `recycle_freed_is_what_went`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean delete action`

---

### Task 5: Quarantine for edits

**Files:**
- Modify: `native/crates/prune-core/src/removal/quarantine.rs`
- Test: `native/crates/prune-core/tests/removal_quarantine_edit.rs`

**Interfaces:**
- Produces: `Store::quarantine_file_edit(program_name: &str, file_path: &Path, edit: Edit) -> io::Result<Manifest>` with `Edit::NewContent(Vec<u8>)` (write to a temp file in the **same directory**, then swap in with a same-volume rename: an atomic replace, never a half-written original) or `Edit::Run(&mut dyn FnMut(&Path) -> io::Result<()>)` (the original is copied into the batch first, then the callback mutates the real file, as the cookie and browser-history actions do). The manifest is built **before** the edit and written in a `finally`-equivalent (a drop-safe path) on success *and* on failure, so a failed edit still leaves a listable, restorable batch; the original error propagates after. The batch is the 3.x shape, so `Store::restore` and 3.2 restore it.

- [ ] **Step 1: Write the failing tests.** Port `quarantine.test.js`'s `quarantineFileEdit` cases from both 3.x files. New: `a_failed_edit_still_leaves_a_restorable_batch`, `new_content_swaps_atomically` (kill-point test: the file is either the old content or the new, never empty), `restore_puts_the_original_back_over_the_edit`, `manifest_json_matches_3x_shape_for_an_edit`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): Quarantine for in-place edits`

---

### Task 6: The shell and registry actions

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/shell.rs`, `native/crates/prune-core/src/clean/actions/winreg.rs`
- Test: `native/crates/prune-core/tests/clean_winreg.rs`

**Interfaces:**
- Produces: `shell::execute(action) -> ShellResult` (runs the one command by full path with an argument list, never a shell string; a failure is `error` on the result, not a throw; `ranCommand: true` either way), `winreg::{scan_present(key, value) -> bool, execute_all(targets: &[RegistryTarget], rule_name, store) -> ActionResult}`. `scan_present` uses the registry API (Deliberate difference 2), reading "access denied" as present. `execute_all` sends **all of a rule's registry targets through one Quarantine batch** (one entry per rule, no two same-millisecond batches sharing a directory name), after dropping duplicates (case-insensitive key and value) and anything at or below a whole-key target in the same list, whatever the order (a parent's `.reg` export already holds its children, and once the parent is gone the child's export would fail and be misreported as protected); a dropped target is not counted as removed. `registryKeysRemoved` is what the batch recorded. The key guard is 2b's `is_protected_key`, applied before export.

- [ ] **Step 1: Write the failing tests.** Port `winreg.test.js` (17) with a throwaway `HKCU\Software\PruneTest-<hex>` key and drop guard, plus the shell action's two behaviors. New: `a_value_target_under_a_key_target_is_unaffected_unless_the_key_is_whole`, `protected_key_is_refused_even_if_a_rule_names_it` (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion`).
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean shell and registry actions`

---

### Task 7: The JSON action

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/json.rs`, `native/crates/prune-core/src/clean/actions/json_address.rs`
- Test: `native/crates/prune-core/tests/clean_json.rs`

**Interfaces:**
- Produces: `json_address::resolve(value: &Value, address: &str) -> Option<...>` and `remove(value: &mut Value, address: &str) -> bool` (`jsonAddress.js`: a slash-separated address into parsed JSON; a missing key or a type mismatch along the way is `None`, never a panic), `json::{scan(path, address) -> JsonScan, execute(path, address, rule_name, guards, store) -> ActionResult}`. A missing `address` is an error naming the file at both scan and execute (a malformed rule, not "not present"). `execute` deletes **one key** from the parsed file and rewrites it in place through `quarantine_file_edit` with `Edit::NewContent` (the rest of the file must survive; never a whole-file delete), after the same two guards the SQLite actions use (excluded by settings: "excluded by your own settings"; recent: "modified too recently"), and `edited: true`. A path with `*` resolves to every concrete match (`resolve_bespoke_action_paths`), results merged.

- [ ] **Step 1-2:** port `json.test.js` (13) and `jsonAddress.test.js` (10); new `invalid_json_is_not_present_and_not_touched`, `key_order_and_the_rest_of_the_file_survive`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean JSON action`

---

### Task 8: SQLite: vacuum, exec and inspect

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/sqlite.rs`
- Test: `native/crates/prune-core/tests/clean_sqlite.rs`

**Interfaces:**
- Produces: `sqlite::{vacuum_scan(path) -> VacuumScan, vacuum_execute(path, guards) -> ActionResult, exec(db: &Path, sql: &str) -> Result<(), SqliteError>, table_exists(db: &Path, table: &str) -> bool, SqliteError::{Locked, NotADatabase, Other(String)}}`. (3.x only ever asks whether a table exists, so that is the whole inspect surface; the name is a bound value, never spliced into SQL; a database is opened read-write without the create flag, so a missing or too-small file can never produce a stray new database, as `sqlite3.exe` does.) The scan reports the file's current size as an **upper bound** on what a vacuum could reclaim (SQLite's free-page figure is only knowable by running it, and a scan never mutates); a file the guards would hold back still reports present and its size, only `execute` skips it. `vacuum_execute` rewrites in place (freed = size before minus size after, nothing to quarantine), `vacuumed: true`. Every open sets a short busy timeout and maps `SQLITE_BUSY` and `SQLITE_LOCKED` to `Locked`, which the callers report as a skipped file, never a failure of the rule.

- [ ] **Step 1-2:** port `sqliteVacuum.test.js` (9), `sqliteExec.test.js` (2), `sqliteInspect.test.js` (5) over temp databases. New: `a_database_another_connection_holds_is_skipped_not_failed`, `a_file_that_is_not_a_database_is_present_but_untouched`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean SQLite actions on rusqlite`

---

### Task 9: Cookies

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/cookie.rs`, `cookie_sql.rs`, `cookie_domains.rs`
- Test: `native/crates/prune-core/tests/clean_cookie.rs`

**Interfaces:**
- Produces: `cookie_sql::{SQLITE_TABLES, TABLE_DETECT_SQL, build_keep_predicate(keep: &[String], host_column) -> Option<String>}` (`cookieSql.js`, `cookies` and `moz_cookies` with their host columns), `cookie::{detect_table(db) -> Option<CookieTable>, scan(path) -> CookieScan, execute(path, rule_name, guards, store) -> ActionResult}`, `cookie_domains::list_domains() -> Vec<DomainCount>` (for Phase 5's keep-list picker; reads the same databases read-only; a file that cannot be read goes into the errors, as in 3.x).
- `execute` has two outcomes chosen by whether a non-empty `cookie_keep_list` matches **anything in this file**: none (no keep list, or one that matches no row here) removes the whole database file through Quarantine like a `delete`; a match does a surgical `DELETE` of the non-kept rows plus `VACUUM`, quarantining the original first (`quarantine_file_edit` with `Edit::Run`). A file with neither table is not a cookie database: the action leaves it alone and says so. A host is kept when it is a kept domain or ends with `.` and it, as `cookieSql.js` matches it, with one leading dot stripped from each kept domain; the domains are bound into an in-memory temporary table (Deliberate difference 14).

- [ ] **Step 1-2:** port `cookie.test.js` (11), `cookieSql.test.js` (8), `cookieDomains.test.js` (6); new `keep_list_matching_nothing_removes_the_whole_file`, `kept_rows_survive_a_surgical_delete`, `a_locked_cookie_file_is_skipped`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean cookie action`

---

### Task 10: Browser history actions (Chrome family and Firefox family)

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/browser.rs` (`chrome_autofill`, `chrome_keywords`, `chrome_history`, `mozilla_url_history`, `mozilla_favicons`)
- Test: `native/crates/prune-core/tests/clean_browser.rs`

**Interfaces:** each exposes `scan(path)` and `execute(path, rule_name, guards, store)`, all through `quarantine_file_edit` (original first) then in-place SQL and `VACUUM`:
- `chrome.autofill`: clears the `autofill` table of a Chrome or Chromium `Web Data` file.
- `chrome.keywords`: deletes only **user-added** search engines from `keywords` (and `keywords_backup` when present).
- `chrome.history`: clears the `History` file **while preserving bookmarked URLs' own rows**, read from the sibling `Bookmarks` JSON file. If the bookmarks file cannot be read or parsed, the history is **not** cleared (never cleared without its bookmarks) and the rule says why.
- `mozilla.url.history`: clears a Firefox-family `places.sqlite`'s history while preserving bookmarked places.
- `mozilla.favicons`: clears `favicons.sqlite`'s unbookmarked-page icons, cross-referencing the sibling `places.sqlite` read-only (never quarantined), quarantining the favicons file first.
- A path with `*` (every Chrome profile folder) runs for each concrete match.

- [ ] **Step 1-2:** port `chromeAutofill` (6), `chromeKeywords` (6), `chromeHistory` (7), `mozillaUrlHistory` (4), `mozillaFavicons` (4) over temp databases built to the real schemas. New: `history_is_untouched_when_bookmarks_are_unreadable`, `a_browser_that_is_running_leaves_the_file_alone` (a held connection), `a_profile_without_the_table_is_present_but_untouched`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean browser history actions`

---

### Task 11: The deep scan

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/deepscan.rs`
- Test: `native/crates/prune-core/tests/clean_deepscan.rs`

**Interfaces:**
- Produces: `deepscan::{BACKUP, DS_STORE, THUMBS_DB, TMP, VIM_SWAP_USER, DEFAULT_LIMITS, Limits { max_entries: 3_000_000, max_matches: 100_000, max_depth: 64, max_ms: 180_000 }, DeepTarget::new(root, patterns) (compiles once; limits, skip_dirs, progress_every are fields), own_folders(), Watch { skip_dir, on_match, on_progress } (() watches nothing; Junk files uses all three), find_files(target, exclude_folders, cancel, watch) -> FindResult, scan(target, guards, cancel, watch) -> DeepScan, execute(target, rule_name, guards, hooks, cancel, watch) -> ActionResult}`. The five pattern sets are data in `cleaners.json` (regexes matched against the **file name**, case-insensitively, no other condition; compiled once per scan with the `regex` crate, ASCII case-insensitive, so no Unicode tables are linked in); the walk descends into every folder except links and reparse points and the user's exclusions (it does **not** skip `node_modules` or `.git`, as 3.x does not), and adds only refusals: Prune's own Quarantine and data folder (which holds the wipe filler), the shared guards, `DEFAULT_EXCLUDED`. Hitting a limit returns `incomplete: Some(reason)` and the figure is never presented as a total. Cancel is checked per directory entry (Deliberate difference 3); a cancelled scan returns nothing, never a partial figure shown as measured. `execute` takes the files through `execute_files` (the same road every file takes).

- [ ] **Step 1-2:** port `deepscan.test.js` (28) over temp trees. New: `a_cancelled_walk_returns_no_figure`, `limits_report_incomplete_not_total`, `never_enters_the_quarantine_or_the_data_folder`, `patterns_match_the_name_only` (a folder named `x.bak` is not a file match).
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean profile-wide scan`

---

### Task 12: The free-space wipe

**Files:**
- Create: `native/crates/prune-core/src/clean/actions/wipe.rs`
- Modify: `native/crates/prune-core/src/clean/local_drives.rs` (new: `list_fixed_drives()`, `profile_drive()`, 3.x `localDrives.js`)
- Test: `native/crates/prune-core/tests/clean_wipe.rs`

**Interfaces:**
- Produces: `wipe::{FILLER_PREFIX = "prune-wipe-", DRIVE_WIPE_FOLDER = "Prune-wipe", wipe_dir(), normalize_drive(&str) -> Result<Option<String>>, estimate(drive, passes) -> WipeEstimate { drive, bytes, seconds }, execute(action, rule_name, guards, cancel, on_progress) -> WipeResult, wipe_in_progress() -> bool, cleanup_leftovers(), cleanup_all_leftovers()}`. It writes filler files onto the chosen drive until only a **reserve** (the larger of 2 GB and 2 % of the drive) is left, then deletes them: one pass of zeros, or three passes each a fresh stream of random data (`BCryptGenRandom`). It re-reads the real free space as it goes (others keep writing), cleans up in a `finally`-equivalent (a Stop, a thrown error, a panic all end with the filler deleted), runs **one wipe at a time** (a second would count the first's filler as used space and delete it from under it), and is available only on a drive in the fixed-drives list (`normalize_drive` accepts a bare letter, never a path someone typed, because the value ends up in a path that is created and filled). On the profile's drive the filler lives in a folder beside the settings; on another drive in a `Prune-wipe` folder at its root (a folder of its own, so cleanup deletes only files Prune named itself). If the process is killed, the next start removes what was left. It frees nothing (`wiped`, `sizeBytes` stays `None`), is independent of the removal mode (it never touches a user's file), and says in its confirm dialog that it does nothing useful on an SSD with TRIM and adds write wear.
- The fill and the free-space read are injectable so tests never fill a drive.

- [ ] **Step 1-2:** port `wipeFreeSpace.test.js` (18) and `wipeFreeSpace.passes.test.js` (13) with the injected fill. New: `the_reserve_is_kept_the_whole_time`, `a_second_wipe_is_refused_while_one_runs`, `cleanup_after_a_simulated_kill_removes_only_prune_named_files`, `an_unlisted_drive_is_refused`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean free-space wipe`

---

### Task 13: The rule engine

**Files:**
- Create: `native/crates/prune-core/src/clean/engine.rs`, `native/crates/prune-core/src/clean/top_files.rs` (finish)
- Test: `native/crates/prune-core/tests/clean_engine.rs`

**Interfaces:**
- Produces: `engine::{scan_rule(rule, guards, cancel, on_event) -> Result<Option<RuleScan>, ScanError> (None = stopped), rule_paths_exist(rule, guards) -> bool, execute_rule(rule, guards, hooks, cancel, on_event) -> RuleResult, scan_rules_progressively(rules, guards, cancel, on_event) -> Result<ScanSummary, ScanError>, execute_rules_progressively(rules, ids, guards, hooks, cancel, on_event) -> ExecSummary, execute_rules(rules, ids, guards, hooks) -> (freed, moved, results)}`, plus `Event`, `RuleProgress`, `RuleScan`, `RuleResult` (`wiped: Option<Wiped>`). The caller loads the rules; `Hooks` carries the Quarantine store and the wipe. Behavior, all from `cleanerRules.js`:
  - **Dispatch** each normalized action to its module; a rule mixing kinds runs every action and sums; `size_bytes` and `file_count` are summed, `held_count` summed, `accessible` is ANDed (it speaks only for the file-listing actions: a mixed delete-plus-registry rule says nothing about the registry half), `present` is true if any action reports something there. A rule with only a shell action keeps size and count at `None` (0 would claim "nothing to free"; `None` says "nothing to preview"). `deepscan` and `wipe.freespace` are present and unmeasured in the synchronous path and measured by the asynchronous one.
  - **`requires_program` gate:** a rule that names a program not in `installed_program_names` (case-insensitive on both sides) scans as not present before anything else runs, so a launcher's placeholder folder is never mistaken for an install.
  - **`rule_paths_exist`:** a command rule is always applicable; shell, registry, deep scan and wipe count as present; a path counts as present if it exists **or is denied** (Windows only says "access denied" for something that exists; Defender's scan-history folders stat as denied to an unelevated process and must not read as "not installed"); a malformed rule is "nothing there" here, though it throws at scan or execute.
  - **Execute** tallies freed versus moved (Quarantine or Recycle Bin results are moved; everything else is freed), concatenates `skipped`, includes `registryKeysRemoved`, `vacuumed`, `edited`, `wiped`, `scheduledForRestart`, `recycled`, `quarantineBatch`, `ranCommand`, `error` **only when an action of that kind produced one**. A rule's registry actions all run through one batch after the others. An unknown rule id is an `error` entry, never a throw.
  - **Progressive** scan and execute hand each result to `on_event` as soon as it is known, and yield between rules so the UI can flush. A cancel stops before the next rule starts; a rule in flight finishes (for a clean) or returns nothing (for a scan).
  - `Event`s are the five 3.x streams: `start { total }`, `rule`, `progress`, `done`, `error`.
- Reuses: `stats::record_freed` is called by the caller (the jobs layer, Task 14) with `freed_bytes` only.

- [ ] **Step 1: Write the failing tests.** Port the 184 engine cases (`cleanerRules.test.js`, `.expand`, `.files`, `.locked`, `.presence`, `.userRules`, `.wipe` tests) against temp trees and a mock action table. New: the property test `preview_equals_clean_across_random_rule_sets` (Review Focus 4), `freed_and_moved_never_mix`, `a_cancelled_scan_emits_no_partial_rule`, `a_cancelled_clean_finishes_the_rule_in_flight`, `a_denied_folder_reads_present_not_empty`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean rule engine`

---

### Task 14: Jobs on worker threads, the event stream, elevated clean

**Files:**
- Create: `native/crates/prune-core/src/clean/jobs.rs`
- Modify: `native/crates/prune-core/src/uninstall/elevate.rs` (`ElevatedRequest::Clean { rule_ids, guards, removal }` and its handler)
- Test: `native/crates/prune-core/tests/clean_jobs.rs`

**Interfaces:**
- Produces: `jobs::{Env, start_scan(guards, sink) -> JobHandle, start_clean(ids, guards, sink) -> JobHandle, start_scan_in / start_clean_in (with an `Env`), JobHandle::{stop(), is_finished(), join()}, clean_elevated(ids, guards) -> ElevatedClean, run_elevated_request(..)}`. The junk-file jobs are added with Task 15. Each job runs on its own native thread holding `programs::loader::KeepMta` where COM is used, relays `Event`s in the order they happened, and ends with exactly one `done` or `error`. `stop()` sets the shared `Cancel`; the job then ends as Task 13 describes. A panic in a job becomes an `error` event, never a hung screen (the `worker_or` pattern). A wipe in flight is visible to the thread that serves the wipe estimate (`wipe_in_progress`). The installed-programs set is fetched **once per scan request** (not per rule) from the 2a loader and passed in `guards`. `stats::record_freed(freed_bytes)` is called before the stream's `done` is delivered, so the Dashboard's total is right the moment the screen sees the end, **and also when a clean fails or is stopped part-way** (the earlier rules did delete what they say).
- `ElevatedRequest::Clean`: the same hashed-request mechanism 2b built; the elevated copy rebuilds the rules, **refuses an id it does not know**, runs `execute_rules` with the guards in the request, and returns `{ ok, data: { freedBytes, movedBytes, results } }`, `{ ok: false, cancelled: true }` when UAC is declined (an ordinary outcome, not an error), or `{ ok: false, error }`. The caller records `freedBytes` (the elevated process does not know where this app keeps its data).

- [ ] **Step 1: Write the failing tests.** Port `cleanWorkerHost.test.js`, `cleanWorker.integration.test.js`, `cleanJobs` cases, `deepClean.worker.test.js` (relay order, one terminal event, stop semantics, a throw in a callback ends the job), `elevatedNode.test.js`, `elevatedClean.test.js`, and `deepClean.stats.test.js` (freed counted on failure and on stop, moved not counted). New: `a_panic_in_a_job_is_an_error_event`, `elevated_clean_refuses_an_unknown_rule_id`, `elevated_clean_request_hash_mismatch_is_refused`, `declined_uac_is_cancelled_not_error`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): Deep Clean jobs, the event stream and elevated clean`

---

### Task 15: Junk files

**Files:**
- Create: `native/crates/prune-core/src/clean/junk.rs`, `native/crates/prune-core/src/clean/junk_patterns.rs`
- Test: `native/crates/prune-core/tests/clean_junk.rs`

**Interfaces:**
- Produces: `junk_patterns::{JunkPattern, DEFAULT_JUNK_PATTERNS, compile, match_name, matches_glob, validate_pattern, check_list, normalize_patterns, file_name_refusal, is_preselected}`, `junk::{Context, prepare_roots, scan(roots, patterns, ctx, limits, cancel, on_files, on_progress) -> JunkScan, remove(paths, patterns, ctx, guards, hooks) -> JunkRemoval}`, `jobs::{start_junk_scan, start_junk_remove, JunkEvent}`. Patterns are Windows wildcards matched against the file **name** only, case-insensitively (`*` any run including none, `?` exactly one, a trailing `.*` also matches a name with no extension, nothing else special, `[` is a character); the defaults are 3.x's with their stated reasons and the two that are listed but off. A pattern that would match everything, or programs, or the file that gives a folder its icon is refused with a reason before it can be saved, and `file_name_refusal` refuses those names again at scan whatever the pattern said. The scan reuses the deep-scan walker, never enters Windows, Program Files, Prune's own data, `DEFAULT_EXCLUDED`, the folders an earlier Windows or a reset keeps for rolling back, anything `os_component_refusal` names, or another installed program's own folder (`footprint_refusal`); never a program, library, driver or `desktop.ini`; honors the user's excluded folders and types and the recent-files guard; **counts every refusal by kind** ("and 214 files left alone"); and **runs every check again at removal on the paths the window sends back**. `*.chk` is special-cased: only `FILE0000.CHK`-style names directly inside a `FOUND.000`-style folder at a drive root. Matches are capped well below the deep scan's because each becomes a row. Removal goes through `execute_files`, so Quarantine, Recycle Bin or Delete now as Settings says, and a removal that has started finishes (no cancel on it).

- [ ] **Step 1-2:** port `junkPatterns.test.js` (26), `junkScan.test.js` (21), `junkScan.worker.test.js` (3), `junkFiles.test.js` (13 route cases, as removal and pattern-store cases). New: `removal_refuses_a_path_the_scan_never_produced`, `a_pattern_matching_a_program_is_refused_at_save_and_at_scan`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): the Junk files scan and removal`

---

### Task 16: The user's own rules and imported cleaner files

**Files:**
- Create: `native/crates/prune-core/src/clean/user_rules.rs`, `native/crates/prune-core/src/clean/custom_locations.rs`, `native/crates/prune-core/src/clean/cleaner_import.rs`, `native/crates/prune-core/src/clean/xml.rs`
- Test: `native/crates/prune-core/tests/clean_user_rules.rs`

**Interfaces:**
- Produces: `custom_locations::{validate(&str) -> Result<String, LocationRefusal>, tidy, normalize(Option<&Value>) -> Vec<String>, rule(&[String]) -> Option<Rule>, CUSTOM_RULE_ID}` (the one "Custom locations" rule), `user_rules::{imported_dir(), save_imported_in(dir, &Imported, source, now_ms), remove_imported_in(dir, id) -> io::Result<bool>, list_imported_in(dir) -> Vec<ImportedEntry>, user_rules(locations, dir), load_user_rules() -> Vec<Rule>}`, `cleaner_import::{import(&str) -> Result<Imported, ImportError>, import_file(&Path), Imported{id,label,description,rules,report}, Report, MAX_XML_BYTES = 512 KiB}`, `xml::{parse, XmlError}`, `jobs::elevatable`.
- **The folder is not trusted when read**, even though Prune wrote it: whatever is on disk, a loaded rule has only `delete` actions, every one `user_defined` (kept out of the protected places by `hold_reason`), is never ticked by default, and has an `imp_` id that cannot shadow a built-in rule; an id must match `^[a-z0-9_]{1,40}$` and never names a path. **Import is a subset, on purpose:** `<cleaner>`, `<var>`, `<option>` and `<action command="delete">` with search `file`, `glob`, `walk.files` or `walk.all`; everything else is skipped, never guessed at, and counted by what it was so the person is told what they did not get. Two cases look importable and are skipped on purpose: an action with a regular-expression filter (`regex`, `nregex`, `wholeregex`, `nwholeregex`; importing it without the filter would delete far more than the cleaner meant) and `walk.top` / `deep`. Limits: 200 options, 5,000 actions, 64 paths per action, variable depth 8. Nothing in the file is ever executed or fetched. `xml::parse` is the hand-written hardened subset 3.x uses (no entity expansion, no DTD, depth and size caps); porting it by hand is deliberate, a general XML crate is a bigger surface than this needs.

- [ ] **Step 1-2:** port the importer's test file (33, named `cleaner_import` in Rust), `xmlParse.test.js` (22), `userRules.test.js` (10), `customLocations.test.js` (12), `customCleaners.test.js` (14, as store cases). New: `a_hand_edited_imported_file_cannot_gain_an_action_or_shadow_a_built_in`, `an_imported_rule_that_names_windows_is_refused_at_scan_and_removal`.
- [ ] **Step 3-4:** implement, run.
- [ ] **Step 5: Commit** `feat(native): custom locations and imported cleaner files`

---

### Task 17: The scheduled clean, its report, and the command line

**Files:**
- Create: `native/crates/prune-core/src/clean/schedule.rs`, `native/crates/prune-core/src/clean/scheduler.rs`, `native/crates/prune-core/src/clean/report.rs`, `native/crates/prune-core/src/clean/scheduled_task.rs`
- Modify: `native/crates/prune-cli/src/main.rs` (and a `lib.rs` if the commands want unit tests), `native/crates/prune-cli/Cargo.toml`
- Test: `native/crates/prune-core/tests/clean_schedule.rs`, `native/crates/prune-cli/tests/cli.rs`

**Interfaces:**
- Produces: `schedule::{schedule_of(automation) -> Option<Schedule>, next_run(schedule, from, zone), due_run(schedule, last_run, now, zone) -> Due { due, missed, next_run }, Zone, LocalZone}` (times are milliseconds since 1970; pure, local time through the platform's local-time API so a clock change is handled by Windows, not a day-length constant; a daily or weekly schedule, a window already passed today, a weekly schedule with no valid weekday is **invalid** rather than silently running on Sundays, a machine off four days reports missed runs capped at 99), `scheduler::{Scheduler::system(delegates), check(now), status(now), start(scheduler, told)}` (the in-app runner: it checks on start and every minute after; a window that passed while the machine was off is reported as missed rather than skipped; it **stands down while Windows' Task Scheduler owns the schedule**; the `scan` task measures and reports, the `clean` task scans first and then cleans **only the rules a clean would tick by default and only those with something in them** (`recommended`, present, size above zero) and still goes to Quarantine), `report::{build_run, write_run(run), latest_run() -> Option<Run>, ingest(now_ms)}` (the unattended run's short report beside the settings: time, rules, moved and freed bytes, errors; ingesting adds each unattended run's freed bytes to the lifetime total **once each**), `scheduled_task::ScheduledTask::system()` with `{status(schedule), enable(schedule, today), disable(schedule), reconcile(schedule, today), delegates()}` (the one `\Prune\Scheduled clean` task through the Task Scheduler COM API: current user, "run only when logged on" with an interactive token (no password asked or stored), **limited run level, no elevation ever**; it runs one thing, `prune-cli clean --preset recommended --report` from the folder of the running executable, the path taken from `current_exe` and from nothing else; the definition is XML Prune builds in memory and hands to Task Scheduler, every inserted value escaped; its real state is read back for the switch and nothing is remembered in settings; a debug build or a missing `prune-cli.exe` is refused before anything is created; the installer's uninstaller deletes the task too (Phase 6)).
- The CLI (`prune-cli`, a console exe: the GUI exe cannot print to a console): `list [--json]`, `preview [--rules a,b | --preset recommended] [--except x,y] [--json]`, `clean (--rules a,b | --preset recommended) [--except x,y] [--delete-now | --quarantine] [--json] [--report]`, plus `--settings <file>`, `--quarantine-dir <dir>`, `--cleaners <file>`; exit codes 0 ok, 1 a rule failed, 2 bad usage, set as the process exit code. **It will not guess:** `clean` with no selection is an error, a rule that is asked about each time in the app (the free-space wipe) cannot run headless, and the `recommended` preset leaves out rules that lose data (history, cookies, ...), which run only when named with `--rules`. It runs the same engine, guards, settings, Quarantine and Delete-now setting the app does. `programs` is Phase 5.

- [ ] **Step 1: Write the failing tests.** Port `schedule.test.js` (18), `scheduledClean.test.js` (15), `scheduledCleanReport.test.js`, `scheduledCleanTask.test.js` (no test creates a real task; the COM call is behind a trait the test replaces), `scheduleRunner.*.test.js`, `automation.test.js`, `settings.scheduledClean.test.js`, and `cli.test.js`'s `list`, `preview`, `clean` cases through the real argument parser and a temp rule file. New: `a_weekly_schedule_without_a_weekday_is_invalid`, `the_scheduled_clean_never_runs_a_rule_the_scan_proved_empty`, `report_ingest_counts_each_run_once`, `the_task_command_comes_only_from_current_exe`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the scheduled clean, its report and prune-cli clean`

---

### Task 18: The live comparison, and 3.2 restoring 4.0's batch

**Files:**
- Create: `native/tools/measure/src/deep_clean_compare.rs` (the read-only comparison, added to the measuring tool 1 built: `prune-measure deep-clean-compare --cli <prune-cli.exe>`), `native/crates/prune-cli/tests/clean_end_to_end.rs` (beside the command line, so it runs the real program), `native/perf/quarantine-with-3x.mjs` (3.x's restore)
- Test: both

The 3.x CLI already prints `--json`, so the comparison needs no 3.x change. **Read-only comparison:** run `node backend/src/cli.js preview --json` and `prune-cli preview --json` back to back on this PC (with `--settings` pointing at one shared copy of the real settings so both read the same exclusions), then compare per rule: `present` and `accessible` must be equal for all 129; `sizeBytes`, `fileCount` and `heldCount` must be equal for rules whose folders are static and **within one run's own churn** for the rest, where the churn bound is measured, not guessed, by running 3.x twice and taking the difference between its own two runs. A rule that stays "not measured" (`wipe.freespace`) must be `null` in both; the deep scans are measured by both command lines. Any other difference is a bug in 4.0 or an entry for "Deliberate differences", decided before the phase is done (Task 10 of 2b did the same for leftovers).

**End to end on a throwaway tree**, never the real machine: a temp tree and a temp rule file (`UNREVO_CLEANERS_PATH`) carrying one rule per action kind that can run against files (delete, deep scan, a cookie database, a Chrome history with a Bookmarks file, a JSON key, a SQLite vacuum, a registry key under a `PruneTest-<hex>` key), a temp Quarantine root; run `prune-cli clean` and check the files moved, the numbers (freed versus moved), the batches' manifests, and then **restore every batch with 3.x's own code** (`restoreQuarantine` run on the folder by `node`) and compare the tree byte for byte with what it was; and the other way, a batch 3.x's CLI wrote restored by `Store::restore`. A Stop in the middle of a multi-rule clean leaves every finished rule's batch restorable and the in-flight rule finished.

- [ ] **Step 1: Write the tests and the comparison.** Expected first run: FAIL somewhere real; that is the point.
- [ ] **Step 2: Fix what it finds**, logging deliberate differences.
- [ ] **Step 3: Run** `cargo test -p prune-cli --test clean_end_to_end` and the comparison. Expected: PASS and "129 rules compared, differences: none beyond the listed".
- [ ] **Step 4: Commit** `test(native): Deep Clean against 3.x on this PC, and 3.2 restoring 4.0's batches`

---

## Part D: the screen and its dialogs

3.x's screen is one page (`DeepClean.jsx`, 1,135 lines) over a tree (`DeepCleanTree.jsx`, 565) with three dialogs. 4.0 builds it the way the Applications screen was built: a state machine in `prune-app::deep_clean` whose `update()` returns effects, views that are pure functions of the state, the engine's events arriving as generation-tagged messages.

### Task 19: The screen's state, the scan cache and the effects

**Files:**
- Create: `native/crates/prune-app/src/deep_clean/mod.rs`, `native/crates/prune-app/src/deep_clean/state.rs`, `native/crates/prune-app/src/deep_clean/words.rs`, `native/crates/prune-core/src/clean/ui_memory.rs`
- Modify: `native/crates/prune-app/src/app.rs`, `native/crates/prune-app/src/modal.rs`
- Test: `native/crates/prune-app/tests/deep_clean_state.rs`, `native/crates/prune-core/tests/clean_ui_memory.rs`

**Interfaces:** `DeepClean { categories: Option<Vec<Category>>, selected: HashSet<String>, scan: ScanPhase, clean: CleanPhase, log: Vec<LogLine>, filter: String, expanded: HashSet<String>, hide_not_installed, removal_override: Option<Removal>, result: Option<CleanResult>, elevated: ElevatedPhase, generation: u64 }`, `Msg`, `Effect::{StartScan, StopScan, StartClean{ids, removal}, StopClean, ElevatedClean{ids}, OpenQuarantine, OpenJunk, OpenShred, OpenWipe, Save}`. `ui_memory` is the remembered scan (Deliberate difference 4): it stores **measurements, not rules** (a rule's size, file count and presence; names and paths come from the live rule list because they are translated and change with an update; the per-file lists are never stored), thrown away the moment it could be wrong (a fingerprint of the exclusion settings, the rule set and the app version), and can never break the screen it speeds up (an unreadable or oversized file reads as "nothing stored"); plus the expanded categories. Behavior ported from `DeepClean.jsx`: the tree is on screen at once from the rule list (sizes `None`, rendered as a dash: "not measured" is not "measured and empty"), then filled as `rule` events arrive; the first selection is the `recommended` rules that are present; a remembered scan counts as measured and its rows are marked from-cache until a scan replaces them; Clean is allowed only when something ticked has a measured size, or the wipe is ticked (it is never "measured"); a wipe tick asks for confirmation every time; "Select everything" never includes a rule with `confirm_every_time`; the removal mode for this run defaults to the saved setting and the confirm bar can override it for the run only; leaving the screen stops neither a scan nor a clean (corrected while writing it: 3.x keeps a visited screen mounted, and a scan takes minutes). The state is a pure `update(Msg, &Env) -> Vec<Effect>`; `app.rs` carries the effects out, and the screen itself is opened from the rail in Task 23, once it has something to draw.

- [ ] **Step 1: Write the failing tests.** Port the behavior cases of `DeepClean.render.test.jsx`, `.cache`, `.stopClean`, `.removal`, `.undo`, `.openRequest`, `.filterHeading`, `.protected`, `.locked` as `update()` sequences (no rendering). New: `the_tree_is_on_screen_before_any_scan`, `a_remembered_scan_for_another_app_version_is_ignored`, `leaving_and_coming_back_stops_nothing_and_starts_nothing_twice`, `a_late_event_from_an_earlier_scan_is_dropped`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean screen's state, effects and remembered scan`

---

### Task 20: The tree and the category icons

**Files:**
- Create: `native/crates/prune-app/src/deep_clean/tree.rs`, `.../sections.rs` (headings that stay in sight while their rows scroll), `.../motion.rs` (a result arriving; the wash over the row being read), `native/crates/prune-core/src/clean/category_icons.rs`
- Modify: `measure.rs` (`clamp`: text cut at two lines), `render.rs` (`draw_view`: any view, after given events)
- Test: `native/crates/prune-app/tests/deep_clean_tree.rs`, `native/crates/prune-core/tests/clean_category_icons.rs`

**Interfaces:** `tree::view(state, ctx) -> Element<Msg>`: category rows (a tri-state checkbox that ticks every present rule in the category, a category icon or a lettered tile, the name, "N of M selected", the size, an expand control) and, expanded, rule rows (checkbox, name, description, size or a dash, "at least" when a figure is incomplete, "not installed" dimmed, "needs administrator" when a scan said `accessible: false`, "long running" for the deep scans, "loses data" for risky rules, an "imported" badge, "locked" and "protected" notes, and for a scanned rule the **biggest files it would take** as a short list with full paths). The filter box matches rule and category names; "hide cleaners that don't apply" hides not-installed rules and shows "N hidden". The active row shows the sweep 3.x draws while a rule is being read (through the breathing pattern's frame request, only while a scan or clean runs). `icons`: the category icons come from the programs' own executables (3.x `cleanerCategoryIcons.js` with `cleanerIcons.json`), fetched once off the UI thread after the tree is on screen with 2a's icon code; a category whose program is not installed keeps its lettered tile.

- [ ] **Step 1: Write the failing tests.** Port `DeepCleanTree.render.test.jsx`, `.interaction`, `.files`, `.receipt` as state and draw-extent assertions (rows are the right height; nothing overflows at the narrowest window; the checkbox column aligns with the header, as `deepclean-tree-checkbox-alignment` did in 3.x), plus `cleanerCategoryIcons.test.js`. New: a Greek, Arabic, Japanese and Thai render at the narrowest window with no clipped row.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean tree and category icons`

---

### Task 21: The log, the confirm bar, the result, administrator and Stop

**Files:**
- Create: `native/crates/prune-app/src/deep_clean/footer.rs`, `.../log.rs`, `.../banners.rs`, `.../warning.rs` (the question before a risky tick; its overlay is Task 23's), `.../ends.rs` (two groups at the two ends of a line), `native/crates/prune-core/src/relative_time.rs`, `native/crates/prune-core/locales/relative-time.json`, `native/tools/relative-time.mjs`
- Modify: `native/tools/fix-plurals.mjs`, `check-plurals.mjs` (true/false choices); the locales (13 messages' plurals)
- Test: `native/crates/prune-app/tests/deep_clean_footer.rs`

**Interfaces:** the scan log (a quiet running line: "Searching ...", progress for the deep scans and the wipe pass, announced to the accessibility tree when a scan starts and finishes, pinned to the bottom unless the person scrolled); the footer with the selected count, the total (with "unmeasured" and "preview first" wording), **Clear**, **Select everything**, **Preview** (rescan) and **Clean**; the **confirm bar** (what will move, the removal mode with the per-run choice between Quarantine and Delete now, a warning from `CleanWarningDialog` when a ticked rule loses data, the wipe note, a note when a number comes from an earlier scan); the result banner (cleaned N, moved versus freed in separate words, "and N left alone", "locked" and "restart" suffixes, **Open Quarantine**, an error banner, a stopped banner); the **needs-administrator banner** listing the rules a scan marked inaccessible, whose button raises one UAC prompt through `Effect::ElevatedClean` (a declined prompt is a quiet outcome, never an error); **Stop** on a scan (immediate) and on a clean ("Stopping after this rule").

- [ ] **Step 1: Write the failing tests.** Port `DeepClean.render.test.jsx`'s footer and banner cases, `CleanWarningDialog` cases, `.stopClean`, `.locked`, `.protected` as `update()` and string assertions through the catalog. New: `moved_and_freed_are_never_one_number`, `a_declined_uac_leaves_the_screen_as_it_was`, `clean_stays_disabled_until_something_ticked_is_measured`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean log, confirm bar, result and administrator banner`

---

### Task 22: The Junk files, Shred and free-space wipe dialogs

**Files:**
- Create: `native/crates/prune-app/src/deep_clean/junk_dialog.rs`, `shred_dialog.rs`, `wipe_dialog.rs`
- Modify: `native/crates/prune-app/src/modal.rs`
- Test: `native/crates/prune-app/tests/deep_clean_dialogs.rs`

**Interfaces (each a `Modal` variant with the effects pattern, Escape closes a non-busy one):**
- **Junk files** (`JunkFilesDialog.jsx`): choose the drives and folders to look in (a fixed-drive list and a folder picker through 2c's file-dialog helper), **Scan**, rows streamed in batches as the walk finds them (Stop is immediate, the batches already shown stay true), each row ticked or not (never pre-ticked for the patterns 3.x leaves unticked), counts of what was left alone by kind, **Remove** with the confirm bar's removal-mode note; a removal that has started finishes.
- **Shred** (`ShredDialog.jsx` over `removal::shred::shred_paths`): pick files or folders (including by drag-and-drop onto the dialog, using 2c's drop overlay), a **preview** of exactly what would be overwritten and removed (never a protected path), the passes choice (1 or 3), an explicit warning that this cannot be undone and is not for an SSD in the way the wipe says, per-file stage progress, a per-item result (shredded, failed with a reason), and the lifetime stats note. It opens pre-filled when something else asks it to (a path from the row menu or a drop on the screen).
- **Free-space wipe** (`WipeFreeSpaceDialog.jsx`): the drive picker from the fixed-drive list, passes, the estimate (how much it would write and a rough time from a real write test of about a second, read-only apart from that one throwaway file), the SSD and TRIM warning, "it can take hours", per-pass progress, Stop, and a refusal if one is already running.

- [ ] **Step 1: Write the failing tests.** Port `JunkFilesDialog.render.test.jsx` (17), `ShredDialog.render.test.jsx` (19), `ShredDialog.openRequest` (9), `WipeFreeSpaceDialog.render.test.jsx` (13), `DeepClean.shred`, `.wipe`, `.junkFiles`, `.deepscan` as state-machine cases. New: `a_stale_answer_from_a_closed_dialog_is_dropped`, `escape_closes_a_running_scan_and_stops_it_but_never_a_removal` (as 3.x does: nobody is waiting for that scan any more), `shred_never_previews_a_protected_path`.
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Junk files, Shred and free-space wipe dialogs`

---

### Task 23: Wiring the screen, the accessibility tree, the rendered screens

**Files:**
- Modify: `native/crates/prune-app/src/app.rs`, `native/crates/prune-app/src/screen.rs` (the Deep Clean screen replaces the empty one), `native/crates/prune-app/src/access.rs` with `access/page.rs` (any page or dialog as a list of plain items), `native/crates/prune-app/src/render.rs`, `native/crates/prune-core/src/settings.rs` (one writer at a time) and `clean/scheduler.rs`
- Create: `native/crates/prune-app/src/deep_clean/{page,access,fixture}.rs`, `native/crates/prune-app/src/schedule.rs`
- Test: `native/crates/prune-app/tests/deep_clean_screen.rs`

- **Wiring:** Ctrl+7 and the rail open it; its first visit starts nothing heavier than reading the rule list and the remembered scan (the scan itself starts as 3.x's screen starts it: from a **Preview** press, or on opening when the remembered scan is missing or stale, per `DeepClean.jsx`); the subscription count test from 2a keeps `RESIDENT_SUBSCRIPTIONS` and nothing more at rest with the screen open and loaded; the scheduler is started at launch only when a schedule is on.
- **Accessibility (Narrator):** the screen's tree is part of this task, not a later one: the page heading, the filter box, each category as a group with its tri-state checkbox as a toggle button (`Toggled::Mixed` when partly ticked), each rule row with its name, description, size and ticked state, the footer buttons, the result banner announced when it appears, and the dialogs' titles and controls. A press on a checkbox or the **Preview** and **Clean** buttons through UI Automation is a normal message (written as `Command::Press(id)` for everything on a page, looked up in what is on the screen at that moment, so that a late press on something gone does nothing; an open dialog is the whole tree until it closes); the tree holds one node per visible row only, not the whole 129.
- **Rendered screens:** PNGs for the empty tree (rules only), a scan in progress, a finished scan with a mix of sizes, dashes and "not installed", the confirm bar, a result banner for a Quarantine run and for a Delete now run, the needs-administrator banner, the three dialogs, dark and light, English plus Greek, Arabic, Japanese and Thai at the narrowest window. The fixture uses Prune's own rules with made-up sizes, never this machine's. (Compared with 3.x's source while writing it, not picture beside picture: that is the owner's check in Task 24.)

- **The schedule (from Task 17):** the runner writes `automation.lastRunAt` and `lastResult` to the settings file, so after a run the app reads `automation` again before its next save; saving a schedule change calls `ScheduledTask::reconcile`; the launch calls `report::ingest`.

- [ ] **Step 1: Write the failing tests** (`update()` sequences from Task 19-22 end to end through `App`, the idle subscription count, the access tree for each state, a draw-extent test for each PNG state).
- [ ] **Step 2-4:** run, implement, run.
- [ ] **Step 5: Commit** `feat(native): the Deep Clean screen wired in, with its screen-reader tree`

---

### Task 24: End to end, the catalog, and the owner's check

**Files:**
- Test: `native/crates/prune-app/tests/deep_clean_end_to_end.rs`; docs: `docs/superpowers/plans/2026-12-24-prune-4-phase-3-deep-clean.md` (record deliberate differences and results)

- [ ] **Step 1: Catalog check.** Every key the Phase 3 views use exists in all 40 `.ftl` files with no `needs-review`; `deepClean.*`, `deepCleanV3.*`, `deepCleanRunRemovalV1.*`, `junkFiles.*`, the Shred and Wipe keys. Any missing key is ported from `i18n/extras/deepClean.js` by hand.
- [ ] **Step 2: The whole gate.** `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` green; `cargo deny check licenses` green with the two new crates.
- [ ] **Step 3: The live checks, all read-only except where named.** (a) Task 18's per-rule comparison on this PC; (b) open the real window from a one-shot task and drive it through UI Automation (never injected keys): open Deep Clean, Preview, check the tree against `prune-cli preview` for the same instant, tick one rule that is safe on this PC (a throwaway folder the check creates under `%TEMP%` and a custom rule pointing at it, so no real data is at risk), Clean, confirm the Quarantine batch, restore it from 3.2, and check idle CPU with the screen open and a UI Automation client attached; (c) the scheduled-clean task **is not created** on this PC by the check (its COM call is exercised only against the replaceable trait).
- [ ] **Step 4: The owner's check**, listed for the owner, not run by the agent: open Deep Clean, press Preview, compare the tree and sizes with 3.3's screen side by side; run a real Quarantine clean of one cache they are happy to lose and restore it from the Quarantine screen in 3.x; try Junk files on a small folder, Shred on a throwaway file, and read the free-space wipe's warning (do not run it on an SSD); run Narrator on the tree.
- [ ] **Step 5: Commit** `docs(native): Phase 3 results, differences and the owner's check list`

---

## Results (2026-12-24)

**Every task is done.** The commits are local; nothing is pushed.

| Check | Result |
|---|---|
| Whole gate | 118 suites, 1,986 passed, 0 failed, 9 ignored; `cargo fmt --check` and `clippy -D warnings` clean |
| Catalog | No Phase 3 key is marked for review in any language (`phase3_namespaces_have_no_needs_review`); every language has every key |
| Licences | `cargo deny check licenses`: ok |
| 129 rules against 3.x on this PC (Task 18's report, judged again) | None beyond the listed difference 33. The engine, actions, guards and rules have not changed since it was recorded |
| End to end in the app (`deep_clean_end_to_end.rs`) | The app's own tasks measure, move and bring back real files in a temp folder; a run set to delete leaves nothing to undo; the next launch remembers |
| The real window, a throwaway folder | Opened, read, filtered, asked, cancelled and cleaned through UI Automation patterns only. One Quarantine batch, nothing else touched, and 3.x's own code restored it |
| The real window, the real rules, scan only | 249 s beside `prune-cli preview` doing the same work. Of 129 rules 124 read the same as the command line; the other 5 are absent rules with no size, where the window draws a dash, as 3.x's does |
| Idle, the screen open and a UI Automation client attached | 0 ms of CPU in 10 s, both times |

Step 3 was run from the agent's own shell, not a one-shot task: everything the window could write was redirected, so that shell's private copy of the profile did not matter. No Windows task was created; the check for one refuses a build in `target`.

**Found by these checks and fixed:** the remembered scan was always written to the real `%LOCALAPPDATA%\Prune`, even when the rest of the profile was moved. The end-to-end test had passed without noticing; it now looks for the file in its own folder, and the gate was followed by a search of the real folders for anything newer: none.

**Not checked by the agent:** the screen beside 3.x's as pictures (only against its source), Narrator speaking, and the elevated clean's UAC prompt. The owner's list covers them.

### The owner's check

1. Open Deep Clean and let it scan. Put 3.x's screen beside it: the same categories, rules and sizes.
2. Clean one cache you are happy to lose, to Quarantine. Bring it back from the Quarantine screen in 3.x.
3. Press Clean as administrator and answer No to Windows: nothing may change. **Answer Yes only if you are happy to lose all of it:** it cleans every rule marked "needs admin", ticked or not (see the question below).
4. Try Junk files on a small folder, and Shred on a throwaway file.
5. Read the free-space wipe's warning. Do not run it on an SSD.
6. Turn on Narrator and read the tree with its own keys (Caps Lock and the arrows; Caps Lock and Enter to press). Tab only moves along the rail so far.

### A question for the owner (answered 2026-12-24: leave it as it is)

**Clean as administrator takes every rule Windows refused, ticked or not, and asks no question of its own.** 4.0 matches 3.x here. On this PC that is ten rules, among them the Recycle Bin and what Windows Defender holds in quarantine, which the tree itself warns about when they are ticked. The proposal: only the ticked ones, with the same warnings. It would be a change from 3.x, so it waits for a yes.

### Fixed after the owner used it (2026-12-24, in 3.x and 4.0 alike)

- **Ticking "Recycle Bin" never emptied it.** The rule deleted `$Recycle.Bin\*`, and the built-in exclusions hold back every file in that folder, so it took nothing and said nothing. It is now its own action (`recyclebin.empty`): Windows empties this account's bin on every local drive, whatever the removal setting, before any other rule runs, and what is really gone is measured afterwards. Because an account can always read its own bin, the rule no longer needs an administrator, so "Clean as administrator" does not include it. Checked in a throwaway Windows with two drives: the old code left all 6 items, both new ones left 0, and another account's bin was not touched.
- **A file only marked read-only was reported as locked and never cleaned**, administrator or not. It is now cleaned like any other.
- Still true: the Windows Defender quarantine rule is held back whole by the same exclusions. A test names it as the one known case.

## Order, dependencies and size

Tasks 1 to 3 first (everything depends on them); then 4 and 5 (every file-removing action depends on them); then 6 to 12 in any order (each is its own module and test file, so they parallelize cleanly); then 13 (needs all actions), 14, 15, 16, 17 (needs 13 and 14); then 18 (needs 17's CLI); Part D starts after 14 (it needs the event stream) and can overlap with 15 to 18: 19, 20, 21, 22, 23, then 24. Rough size, counted in the units the owner already uses for modules: the engine, actions and jobs (Tasks 1 to 14) about as large as 2b's removal half; Junk, user rules and the schedule (15 to 17) about two modules' worth; the screen and dialogs (19 to 23) about as large as 2a's screen plus 2b's dialogs. The risky tasks are 4, 9, 10 and 12 (they edit or destroy data that is not Prune's), and they get the most tests and the first live checks.

## Self-review (against the roadmap's Phase 3 row and the 3.x sources)

- *cleaners.json engine and every action kind:* Tasks 1, 4 and 6 to 13 (delete 4, registry 6, JSON 7, SQLite 8, cookies 9, browser history 10, deep scan 11, wipe 12, engine 13, shell in 6).
- *Removal modes:* Task 3 (`Removal`, override semantics) and Task 4 (Quarantine, Recycle Bin, permanent).
- *Overwrite, Shred, free-space wipe:* overwrite in Task 4, Shred's core is 2b's `removal::shred` and its dialog is Task 22, the wipe is Tasks 12 and 22.
- *Junk files:* Tasks 15 and 22.
- *Custom rules and import:* Task 16 (engine and stores), Phase 5 (Settings panels, named above).
- *Scheduled clean plus report:* Task 17 (schedule, scheduler, report, the Task Scheduler task and the CLI it runs), Phase 5 (the switch's Settings panel and the Dashboard's last-run line).
- *Nothing in the 3.x list unassigned:* `foldFiles.js` is Disk Map's (Phase 4) and was listed only because the file walk shares its folding rule; `cleanerCategoryIcons.js` is Task 20; `localDrives.js` is Task 12; `deepCleanSync.js` (the Dashboard card keeping the screen in step) is Phase 5 with the card.
- *Types:* `CleanGuards`, `RuleScan`, `RuleResult`, `Event`, `Cancel`, `Held` are defined once in the shared-types block and used by name in every task; `execute_files` is the single removal road (Tasks 4, 11, 15); `quarantine_file_edit` is Task 5 and used by 7, 9 and 10.
