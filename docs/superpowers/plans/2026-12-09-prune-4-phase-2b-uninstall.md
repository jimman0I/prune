# Prune 4.0 Phase 2b: Removing a Program — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every removal 3.3.0 offers from the Applications screen works in 4.0 exactly as it does in 3.3.0: run a program's own uninstaller (silently where 3.x can, answering its wizard where the setting allows), scan for leftovers at the chosen depth, review them by confidence, remove them to Quarantine, the Recycle Bin or for good, show the 3.3.0 summary, offer Undo; plus Force remove, batch uninstall, and removing Store apps, Chocolatey packages, Windows features and updates.

**Architecture:** All Windows logic goes in `prune-core` in three new module trees, one Rust module per 3.x service: `leftovers` (what to offer), `removal` (taking it away and putting it back: Quarantine, Recycle Bin, permanent, scheduled tasks, backups, limits) and `uninstall` (running uninstallers, wizard answering, restore points, elevation, Store/Chocolatey/feature/update removal), plus `history` and `stats`. Their data formats are 3.x's, byte for byte where 3.2 reads them back. `prune-app` gets a modal overlay and a toast host (none exist yet) and an `uninstall` module holding the dialogs as state machines driven by `update`, with every rule that is not drawing in pure functions ported with their 3.x tests. Long work (uninstallers, scans, removals) runs on worker threads and reaches the UI as messages, the way 2a's loader does.

**Tech Stack:** Rust 1.96, iced 0.14.0, windows 0.62.2 (new features listed in Task 1), serde_json. No new crates: matching is hand-written (Task 4), UI Automation, Task Scheduler, WMI, `IFileOperation` and WinRT `PackageManager` are in Windows already.

**Spec:** `docs/superpowers/specs/2026-11-20-prune-4-native-rust-design.md`. Roadmap: `docs/superpowers/plans/2026-11-20-prune-4-roadmap.md`. Phase 2a (what this builds on, and its "Carried into 2b and 2c" list, every item of which is a task here): `docs/superpowers/plans/2026-11-22-prune-4-phase-2a-program-list.md`.

**How to read the tasks.** 3.x is the specification. Each task names the 3.x files it ports and the 3.x test files whose cases become its Rust tests, one Rust test per 3.x case, same name in snake_case, same inputs and expected values. A 3.x test that only checks the text of a generated PowerShell script has no Rust counterpart; the task says which, and what replaces it. The plan fixes what 3.x leaves open in a port (module paths, types, which Windows API replaces which PowerShell call) and the tests 3.x never had.

## 3.x sources this phase ports

Backend `services/`: `uninstall.js`, `silentUninstall.js`, `uninstallerPath.js` (already in 4.0 as `programs::paths`), `wizardAutomation.js`, `preUninstall.js`, `restorePoint.js`, `backups.js`, `leftoverScan.js`, `leftoverWalk.js`, `leftoverMatch.js`, `leftoverPattern.js`, `leftoverModes.js`, `leftoverAnchors.js`, `leftoverExclusions.js`, `leftoverProtection.js` (the parts 2a deferred), `crashArtifacts.js`, `registryLeftovers.js`, `forcedUninstall.js`, `installTraces.js` (`loadTraceFindings` only), `leftoverRemoval.js`, `quarantine.js`, `quarantineLimits.js`, `quarantineRetention.js`, `quarantineSizeCap.js`, `recycleBin.js`, `scheduledTaskRemoval.js`, `pathTally.js`, `uninstallHistory.js`, `historyFields.js`, `stats.js` (`recordFreed` and the file shape), `windowsComponents.js` (removal half), `storeApps.js` (`removeStoreApp`, `getStorePackage`), `chocolateyApps.js` (`uninstallChocolateyPackage`), `lib/elevated.js`, `lib/shredFile.js` (overwrite before a permanent delete); `routes/uninstall.js`, `leftovers.js`, `quarantine.js` (`/remove`), `programs.js` (`/store/remove`, `/chocolatey/remove`, `/windows-features/disable`, `/windows-updates/uninstall`), `forcedUninstall.js`, `uninstallHistory.js`.

Frontend: `components/UninstallModal.jsx`, `LeftoverReview.jsx`, `RemovalResult.jsx`, `BatchUninstallModal.jsx`, `StoreRemoveDialog.jsx`, `SourceRemovalDialog.jsx`, `TaskRemovalNotice.jsx`, `WizardNote.jsx`, `ScanModePicker.jsx`, `ModalOverlay.jsx`, `ToastHost.jsx`, `FullPath.jsx`; `hooks/useQuarantineUndo.js`, `useSingleFlight.js`; `lib/searchTerm.js`, `leftoverScanMode.js`, `leftoverTiers.js`, `leftoverDestination.js`, `mergeLeftovers.js`, `undoQuarantine.js`, `historyRecord.js`, `removalCounts.js`, `toastQueue.js`; `App.jsx` (how the dialogs are opened and what refreshes after one closes).

**Not in 2b** (2c or Phase 5, as the roadmap says): the standalone Forced uninstall tool and the Not registered rows' Remove (2c), Hunter, install monitor, other accounts, extension Manage, "In Windows", the row menu; the Quarantine, Backups and History screens (Phase 5). 2b writes everything those screens read, and `removal::quarantine` exposes list, restore and delete because Undo needs them.

## Global Constraints

- **Exactly as 3.x.** Same steps, same wording, same defaults, same safety rules. A 3.x bug with an obvious fix is fixed and logged under "Deliberate differences"; anything else is matched.
- **3.2 must restore what 4.0 removes.** Quarantine batches, `registry-backups\` and `task-backups\` folders, `uninstall-history.jsonl` and `stats.json` are written in 3.x's exact formats and places. A batch 4.0 makes is restored by 3.x's own `restoreQuarantine` (Task 24 runs 3.x against it).
- **Locations** (3.x packaged): `%APPDATA%\Prune\quarantine`, `%APPDATA%\Prune\registry-backups`, `%APPDATA%\Prune\task-backups`, `%APPDATA%\Prune\stats.json` (beside `settings.json`), `%LOCALAPPDATA%\Prune\uninstall-history.jsonl`. Tests redirect them with 3.x's own variables: `UNREVO_QUARANTINE_ROOT`, `UNREVO_SETTINGS_PATH`, `UNREVO_HISTORY_FILE`.
- **Every destructive call goes through the protections first**, for every destination, Quarantine included: `permanent_deletion_refusal`, `os_component_refusal`, `footprint_refusal` for files; `is_protected_key` for whole registry keys; `task_refusal` for tasks. Paths are canonicalised (Task 2) before any of them decide.
- **Windows through the `windows` crate.** Programs Windows ships are started by full path (`prune_core::system`), never by bare name. Three Windows programs stay, each because nothing else writes or reads the same thing: `reg.exe` for `export` and `import` (3.2 imports these files with `reg import`; Windows has no API that writes `.reg` text), `wusa.exe` (3.x's update removal), `dism.exe` (the same operation as 3.x's `Disable-WindowsOptionalFeature`). `choco.exe` is Chocolatey's own. PowerShell is not used anywhere in 2b.
- **COM and shell work off the UI thread** (2a's carried rule): Task Scheduler, UI Automation, `IFileOperation`, WMI and `PackageManager` calls run on worker threads that hold `programs::loader::KeepMta`; shell type icons still go through `icons::file_type_icon` only.
- **Nothing before the first frame, no timer at idle.** Dialog work starts on a click; the only polls are the uninstall dialog's 30 s stall timer and the toast timers, and they exist only while their dialog or toast is shown.
- **i18n.** Every key a 2b view uses exists in all 40 `.ftl` languages with no `needs-review` entry; `uninstallModal.result.*` and `uninstallModal.summary.item` are ported by hand (2a's carried list), `result.values` and `summary.item` as Fluent selects, both added to `native/tools/check-plurals.mjs`. `uninstallModal.doneStats` and the pre-3.3.0 summary sentences are not ported.
- **The 3.3.0 polish holds:** no uppercase-tracked labels, real dashes, nothing said twice, a sizeless leftover row shows nothing on its right.
- **Paths in full.** The leftover review, the summary's failure list and anything else that shows a path shows all of it, wrapping after each separator, never cut (issue #13; 3.x `FullPath.jsx`).
- No AI attribution in commits. Never write the names of competing uninstaller or cleaner products anywhere. No emoji in the UI. No hover-only tooltips. Work on master; never push. Dependencies unchanged; `cargo deny check licenses` stays green.
- **Tests never touch the real machine's data.** Destructive tests use temp trees, a throwaway key `HKCU\Software\PruneTest-<16 hex>` (deleted in a drop guard), and redirected data folders. Live comparisons only read. The one end-to-end test (Task 24) creates its own fake program and removes only that.

## Deliberate differences from 3.x

1. **Restore point creation uses WMI's `SystemRestore.CreateRestorePoint`** (description, type 12 `APPLICATION_UNINSTALL`, event 100), which is what 3.x's `Checkpoint-Computer` calls. Windows' once-a-day limit applies to both the same way.
2. **Recycle Bin results come from `IFileOperation`'s own per-item callback** (`PostDeleteItem`), so every path is answered recycled or failed. 3.x's PowerShell left some paths in neither list and needed a third branch ("Windows did not say why"); the branch stays for safety and should never be reached.
3. **The leftover file walk shares 2a's `programs::walk` reader** (`FindFirstFileExW`, junctions not followed), so sizes match 3.x's `measureDirectory`, not PowerShell's `Measure-Object`, in the Moderate file scan as well. 3.x's Moderate scan summed with `Get-ChildItem -Recurse`, which follows junctions; the live comparison (Task 10) lists every folder whose size differs for that reason.

Add to this list as tasks find more; each entry says what 3.x did and why the fix is obvious.

## Review Focus

1. **Removing something that is not the program's.** A leftover list built some other way (a stale scan, a batch merging two programs' results, a value inside a shared key) must still be refused at removal for Windows, profile folders, other installed programs' folders and protected keys, whatever the destination. Task 15's `removal_refuses_what_the_scan_would_refuse` runs every refusal reason through `remove_leftovers` with all three destinations; Task 11's `quarantine_refuses_protected_key_even_if_asked` and `value_removal_leaves_other_values` pin the registry side.
2. **A partly failed removal reported as complete.** A locked file, a key that needs administrator rights, a task that is denied, a path the Recycle Bin skipped: each must appear in the result's failure lists and the summary must list it by name. Task 15's `locked_file_is_reported_not_counted`, Task 11's `denied_key_is_in_failed_registry_keys`, Task 14's `denied_task_goes_to_elevated_pass_then_failed`, Task 21's `failures_listed_under_the_summary`.
3. **3.2 cannot read what 4.0 wrote.** A manifest field renamed, a `.reg` file in another encoding, a batch folder named differently, a history line with a field 3.x drops. Task 11's `manifest_json_matches_3x_shape` and Task 24's `three_x_restores_a_4_0_batch` (3.x's own `restoreQuarantine` in Node against a 4.0 batch).
4. **A dialog that can be closed in the middle of something, or never closed.** Escape and the backdrop must not close the dialog while Prune itself is scanning or removing; after 30 s on the uninstaller alone it must let go; a closed dialog must not start the scan or removal when the uninstaller exits later. Task 20's `escape_ignored_while_busy`; Task 21's `stall_releases_after_30_s` and `closed_dialog_ignores_late_exit`.
5. **The scan offering a different list from 3.x.** A missed leftover is something the person never gets rid of; an extra one is something they may delete by pressing the obvious button. Task 10's live comparison runs every installed program through both scans in Safe and Moderate (and the ten largest in Advanced) and must show no difference in paths, value names, confidence or held-back counts.

## Shared types (defined in the tasks named; listed here so every task uses the same names)

```rust
// prune_core::leftovers::model (Task 3)
pub enum ScanMode { Safe, Moderate, Advanced }             // serde: "safe" | "moderate" | "advanced"
pub enum Confidence { Certain, Likely, Possible }           // serde: lower case
pub struct Anchors { pub install_location: Option<String>, pub registry_key: Option<String>,
                     pub display_icon: Option<String>, pub uninstall_string: Option<String> }
pub struct FileItem { pub path: String, pub size_bytes: u64, pub confidence: Option<Confidence>,
                      #[serde(skip)] pub user_data: bool }   // set by the Advanced walk under a user-data root; read by `scan`, never serialised
pub struct RegistryItem { pub path: String, pub value_name: Option<String>, pub value_label: Option<String>,
                          pub is_uninstall_entry: bool, pub confidence: Option<Confidence> }
pub struct TaskItem { pub name: String, pub path: String, pub actions: String, pub confidence: Option<Confidence> }
pub struct ServiceItem { pub name: String, pub display_name: String, pub path_name: String, pub confidence: Option<Confidence> }
pub struct Group<T> { pub ok: bool, pub items: Vec<T>, pub protected: Option<usize>,
                      pub excluded: Option<usize>, pub truncated: bool }
pub struct ScanResult { pub files: Group<FileItem>, pub registry_keys: Group<RegistryItem>,
                        pub scheduled_tasks: Group<TaskItem>, pub services: Option<Group<ServiceItem>>, pub mode: ScanMode }
pub struct ScanRequest { pub name: String, pub publisher: String, pub mode: ScanMode, pub anchors: Anchors,
                         pub self_id: Option<String>, pub trace: Option<TraceFindings> }

// prune_core::removal::model (Task 11)
pub enum Destination { Quarantine, Recycle, Permanent }    // serde: "quarantine" | "recycle" | "permanent"
pub enum RegistryTarget { Key(String), Value { path: String, value_name: String } }  // serde: a bare string, or { path, valueName }
pub struct TaskRef { pub name: String, pub path: String }
pub struct MovedFile { pub original_path: String, pub quarantined_path: String, pub size_bytes: u64,
                       pub is_directory: bool, pub file_count: u64 }
pub struct FailedFile { pub path: String, pub reason: String }
pub struct Counts { pub folder_count: u64, pub file_count: u64, pub registry_key_count: u64, pub registry_value_count: u64 }
pub struct Manifest { /* 3.x's manifest.json, field for field: Task 11 */ }
pub struct RemovalRequest { pub program_name: String, pub files: Vec<String>, pub registry_keys: Vec<RegistryTarget>,
                            pub scheduled_tasks: Vec<TaskRef>, pub destination: Destination }
pub struct RemovalOutcome { /* the /quarantine/remove response: Task 13 */ }

// prune_core::uninstall::model (Task 16)
pub enum InstallerKind { Msi, Nsis, Squirrel, Inno, Burn, SevenZip, WinRar, Chromium, Unknown }
pub enum UninstallEvent { PreUninstall(PreStep), RestorePoint(RestorePointResult), RegistryBackup(BackupResult),
                          Running { command: String }, Wizard(WizardEvent), Exited { code: Option<i32>, stderr: Option<String> },
                          Done { code: Option<i32>, still_installed: Option<bool> }, Error(String) }
pub struct RestorePointResult { pub created: bool, pub reason: Option<String> }     // Task 13
pub enum PreStep { RestorePoint, RegistryBackup }                                  // Task 13; 3.x's preUninstall `step`
pub struct BackupResult { pub ok: bool, pub dir: Option<String>, pub reason: Option<String> }  // Task 13
pub struct WizardEvent { /* what 3.x's 'wizard' event carries: Task 17 */ }
```

---

### Task 1: Data locations, uninstall settings, `QuietUninstallString`

**Files:**
- Create: `native/crates/prune-core/src/data_dirs.rs`, `native/crates/prune-core/src/uninstall/mod.rs`, `native/crates/prune-core/src/uninstall/options.rs`
- Modify: `native/crates/prune-core/src/lib.rs`, `native/crates/prune-core/Cargo.toml` (add the `windows` feature `Win32_UI_Accessibility` for UI Automation now, and later tasks add any further `windows` feature the compiler names; never a new crate), `native/crates/prune-core/src/settings.rs`, `native/crates/prune-core/src/programs/model.rs`, `native/crates/prune-core/src/programs/registry.rs`
- Test: `native/crates/prune-core/tests/data_dirs.rs`, `native/crates/prune-core/tests/uninstall_options.rs`, `native/crates/prune-core/tests/programs_model.rs` (extend)

**Interfaces:**
- Produces: `data_dirs::{app_data, quarantine_root, registry_backup_root, task_backup_root, history_file, stats_file} -> PathBuf`; `uninstall::options::{UninstallOptions, from_settings(&Settings) -> UninstallOptions}`; `Settings::set_rest(&mut self, key: &str, value: Value)`; `Program::quiet_uninstall_string: Option<String>`, `RawEntry::quiet_uninstall_string`.

`UninstallOptions` fields and how each is read, all from `Settings::rest`, each with 3.x's normalisation (`services/settings.js`, `leftoverModes.normalizeScanMode`, `lib/leftoverDestination.js`): `scan_mode: ScanMode` (`leftoverScanMode`, unknown → Moderate), `destination: Destination` (`leftoverDestination`, unknown → Quarantine), `preselect: bool` (`preselectLeftovers === true`), `scan_after: bool` (`scanLeftoversAfterUninstall !== false`), `restore_point_before_uninstall: bool` (`=== true`), `registry_backup_before_uninstall: bool` (`=== true`), `answer_wizards: bool` (`=== true`), `restore_point_before_removal: bool` (`createRestorePoint !== false`), `delete_locked_on_restart: bool` (`=== true`), `overwrite_passes: u32` (0 unless `overwriteBeforeDelete === true`, then `lib/shredFile.normalizePasses(overwritePasses)`), `exclude_folders: Vec<String>`, `exclude_registry_keys: Vec<String>`, `retention_days: Option<u32>` and `max_bytes: Option<u64>` (`quarantineRetention.retentionDaysFrom`, `quarantineSizeCap.maxBytesFrom`).

- [ ] **Step 1: Write the failing tests.** `data_dirs`: with `UNREVO_QUARANTINE_ROOT=X`, `quarantine_root()==X`, `registry_backup_root()==parent(X)\registry-backups`, `task_backup_root()==parent(X)\task-backups`; unset, `quarantine_root()==%APPDATA%\Prune\quarantine`; `history_file()` honours `UNREVO_HISTORY_FILE`, else `%LOCALAPPDATA%\Prune\uninstall-history.jsonl`; `stats_file()==parent(settings_path())\stats.json`. `uninstall_options`: one test per field above with 3.x's defaults (`DEFAULT_SETTINGS`: moderate, quarantine, false, true, false, false, false, true, false, 0) and each normalisation 3.x tests in `settings.test.js` for these keys. `set_rest` keeps key order and the 3.x defaults on save. `programs_model`: a `RawEntry` with `QuietUninstallString` maps to `Program::quiet_uninstall_string`, an empty string to `None`.
- [ ] **Step 2: Run** `cargo test -p prune-core --test data_dirs --test uninstall_options --test programs_model`. Expected: FAIL (modules missing).
- [ ] **Step 3: Implement** the three files, the field, and the registry read of `QuietUninstallString` in `registry.rs` beside `UninstallString`.
- [ ] **Step 4: Run the same command.** Expected: PASS. Also `cargo test -p prune-core` (2a's tests unchanged).
- [ ] **Step 5: Commit** `feat(native): data folders, uninstall settings and the quiet uninstall string`

---

### Task 2: The protections 2a deferred

**Files:**
- Create: `native/crates/prune-core/src/leftovers/mod.rs`, `native/crates/prune-core/src/leftovers/crash.rs`
- Modify: `native/crates/prune-core/src/programs/protection.rs`
- Test: `native/crates/prune-core/tests/protection_2b.rs`

**Interfaces:**
- Produces: `protection::canonical(path: &str) -> String` (Windows: `GetFullPathNameW` then `GetLongPathNameW` when the path exists, separators `\`, no trailing separator or dot; elsewhere `norm`); `protection::other_programs(programs: &[Program], self_id: Option<&str>, self_registry_key: Option<&str>) -> Vec<Program>` (3.x `otherPrograms`); `leftovers::crash::{crash_artifact_exe(path: &str, env: &Env) -> Option<String>, scan_crash_artifacts(matches: &dyn Fn(&str) -> bool, env: &Env) -> Group<FileItem>}`; the crash-artifact exception inside `os_component_refusal` and `permanent_deletion_refusal`, as 3.x has it.
- Consumes: 2a's `protection::{Env, os_component_refusal, permanent_deletion_refusal, build_footprints, footprint_refusal}`.

- [ ] **Step 1: Write the failing tests.** Port `crashArtifacts.test.js` (9) and the `otherPrograms` cases of `leftoverProtection.test.js`. New: `canonical_expands_short_names` (create `%TEMP%\PruneTest-<hex>\Long Folder Name`, get its 8.3 name with `GetShortPathNameW`, `canonical(short) == canonical(long)`), `canonical_folds_slashes_dots_and_trailing_dots` (`C:/Program Files/./Foo/` and `C:\Program Files\Foo.` both give `c:\program files\foo` under `norm`), `refusals_see_through_short_names` (a short-name spelling of `%ProgramFiles%` is refused by `permanent_deletion_refusal(canonical(p))`), `prefetch_trace_for_program_is_allowed` (`C:\Windows\Prefetch\ACME.EXE-1A2B3C4D.pf` passes both refusals; `C:\Windows\Prefetch\` itself does not).
- [ ] **Step 2: Run** `cargo test -p prune-core --test protection_2b`. Expected: FAIL.
- [ ] **Step 3: Implement.** Every later task calls `canonical` on a path before any refusal, and compares canonical forms.
- [ ] **Step 4: Run it.** Expected: PASS, and 2a's `programs_*` tests unchanged.
- [ ] **Step 5: Commit** `feat(native): canonical paths and the crash-artifact exception for removals`

---

### Task 3: Leftover model, modes, anchors, exclusions

**Files:**
- Create: `native/crates/prune-core/src/leftovers/model.rs`, `modes.rs`, `anchors.rs`, `exclusions.rs`
- Test: `native/crates/prune-core/tests/leftovers_inputs.rs`

**Interfaces:**
- Produces: the `leftovers::model` types above, serialised with serde to **3.x's JSON field names and omission rules** (`sizeBytes`, `valueName`, `valueLabel`, `isUninstallEntry` only when true, `protected`/`excluded`/`truncated` only when present, `confidence` lower case); `modes::{normalize_scan_mode(&Value) -> ScanMode, advanced_file_roots(env: &Env) -> Vec<FileRoot>}` with `FileRoot { path: String, user_data: bool }`; `anchors::{anchor_directories(&Anchors, existing: bool) -> Vec<String>, virtual_store_mirrors(&[String], env: &Env) -> Vec<String>}`; `exclusions::{registry_exclusion_pattern, is_registry_path_excluded, without_excluded(ScanResult, &[String], &[String]) -> ScanResult}`.

- [ ] **Step 1: Write the failing tests.** Port `leftoverModes.test.js` (8), `leftoverAnchors.test.js` (14), `leftoverExclusions.test.js` (11). New: `scan_result_serialises_like_3x` (a fixed `ScanResult` serialises to the JSON 3.x's route returns for the same data, written in the test).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_inputs`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): leftover scan inputs: modes, anchors and exclusions`

---

### Task 4: Name matching without a regex engine

**Files:**
- Create: `native/crates/prune-core/src/leftovers/pattern.rs`
- Test: `native/crates/prune-core/tests/leftovers_pattern.rs`

**Interfaces:**
- Produces: `pattern::Pattern` with `Pattern::search(terms: &[&str]) -> Option<Pattern>` (3.x `buildSearchPattern`), `Pattern::tokens(tokens: &[String]) -> Option<Pattern>` (`buildTokenPattern`), `Pattern::either(a: Option<Pattern>, b: Option<Pattern>) -> Option<Pattern>` (the `${named}|${extra}` joins), `fn is_match(&self, text: &str) -> bool`; `Matchers { name, publisher, token: Option<Pattern> }` with `Matchers::new(name, publisher, tokens)`; `classify_label(label: &str, m: &Matchers) -> Confidence`. Reuses 2a's `unregistered::product_tokens`, which must equal 3.x `leftoverMatch.productTokens` (`STOP_WORDS`, `MIN_TOKEN_LENGTH = 4`, no leading digit).

The matching rule, which is all 3.x's regexes express: a term matches where it occurs case-insensitively, the character before it is not `[A-Za-z0-9]` (or it is at the start), and, for a term of 3 characters or fewer (`SHORT_TERM_LENGTH`) and for every token, the character after it is not `[A-Za-z0-9]` (or it is at the end). Terms are trimmed; empty terms are dropped; no usable term is `None`, never a pattern that matches everything. Case-insensitivity is per character (`char::to_lowercase` compared as sequences), as .NET's and JavaScript's ignore-case matching are.

- [ ] **Step 1: Write the failing tests.** Port `leftoverPattern.test.js` (11) and `leftoverMatch.test.js` (9), turning each regex assertion into `is_match` on the same strings (`steam` matches `steam`, `steamlink`, `Steamsteamglobal`, not `msteams`; `jim` does not match `jimmanol`; `Baldur's Gate 3` works; `AMD` matches `AMD`, not `amdx`). New: `pattern_never_matches_all` (`Pattern::search(&["", "  "])` is `None`), `token_is_closed_both_ends` (`steam` token does not match `steamlink`).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_pattern`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): leftover name matching`

---

### Task 5: Leftover files: anchors, the Moderate search, the Advanced walk

**Files:**
- Create: `native/crates/prune-core/src/leftovers/files.rs`, `native/crates/prune-core/src/leftovers/walk.rs`
- Test: `native/crates/prune-core/tests/leftovers_files.rs`

**Interfaces:**
- Consumes: Tasks 2–4; 2a's `programs::walk::{read_dir, measure_directory}`.
- Produces: `files::{search_roots(env: &Env) -> Vec<String>, scan_anchor_files(dirs: &[String]) -> Group<FileItem>, scan_files(name: &str, publisher: &str, roots: &[String]) -> Group<FileItem>, scan_files_advanced(name, publisher, tokens: &[String], roots: &[FileRoot], limits: WalkLimits) -> Group<FileItem>, with_anchor_files(found: Group<FileItem>, dirs: &[String]) -> Group<FileItem>}`; `walk::{walk_for_leftovers(roots: &[FileRoot], is_match: &dyn Fn(&str, &str, bool) -> bool, skip_descent: &dyn Fn(&str) -> bool, limits: WalkLimits) -> WalkOutcome, WalkLimits}`. `FileItem`s from the Advanced walk carry an internal `user_data: bool` that `scan` reads and does not serialise.

Roots of the Moderate search, in 3.x's order (`SEARCH_ROOTS`): `%ProgramFiles%`, `%ProgramFiles(x86)%`, `%APPDATA%`, `%LOCALAPPDATA%`, `%LOCALAPPDATA%\Programs`, `%ProgramData%`, `%APPDATA%\Microsoft\Windows\Start Menu\Programs`; only those that exist; one level down; directories only; sized with `measure_directory` (`maxEntries` 200000, 8 s budget: `leftoverWalk.js`). Advanced: `NEVER_ENTER = windowsapps, windows nt, $recycle.bin, system volume information`; shortcuts matched without `.lnk`/`.url`; a file match sized with `maxEntries: 1`; crash artifacts added after (Task 2).

- [ ] **Step 1: Write the failing tests.** Port `leftoverWalk.test.js` (11) and the file cases of `leftoverScan.modes.test.js` (those using `fileRoots`), against temp trees. `leftoverScan.roots.test.js` checked that the PowerShell roots array parses; its Rust counterpart is `search_roots_are_3x_roots_in_order` (with a fake `Env`). New: `junction_is_not_followed` (a junction inside a matched folder adds 0 bytes), `match_inside_anchor_is_dropped` (`with_anchor_files`).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_files`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): leftover file search`

---

### Task 6: Leftover registry search

**Files:**
- Create: `native/crates/prune-core/src/leftovers/registry.rs`, `native/crates/prune-core/src/leftovers/registry_roots.rs`
- Modify: `native/crates/prune-core/src/winreg.rs` (value data as text, `REG_MULTI_SZ`, an `enum_values` that yields name, type and data)
- Test: `native/crates/prune-core/tests/leftovers_registry.rs`

**Interfaces:**
- Consumes: Task 4 (`Pattern`), 2a's `chocolatey::canonical_key_path` (moved to `leftovers::registry::canonical_key_path` and re-exported from `chocolatey`; it must equal 3.x `canonicalKeyPath`).
- Produces: `registry::{scan_registry_leftovers(name: &str, publisher: &str, opts: RegistryScanOptions) -> Group<RegistryItem>, scan_registry_anchor(registry_key: Option<&str>) -> Group<RegistryItem>, canonical_key_path(&str) -> String, is_protected_key(&str) -> bool, normalize_registry_items(raw: Vec<RawRegistryHit>) -> Vec<RegistryItem>}`; `RegistryScanOptions { advanced: bool, extra: Option<Pattern>, anchor_dirs: Vec<String>, roots: RegistryRoots }`; `RegistryRoots` holds every root list of `registryLeftovers.js` (`SOFTWARE_ROOTS`, `CLASSES_ROOTS`, `CLSID_ROOTS`, `REGISTERED_APPLICATIONS_ROOTS`, `UNINSTALL_ROOTS`, `APP_PATH_ROOTS`, `RUN_ROOTS`, `SHARED_DLL_ROOTS`, `FIREWALL_RULE_ROOTS`, `MSCONFIG_STARTUP_ROOTS`, `EVENT_LOG_ROOTS`, `PATH_CACHE_ROOTS`) as data, `RegistryRoots::system()` being 3.x's exactly and tests building one under `HKCU\Software\PruneTest-<hex>`. `RawRegistryHit { path, value_name, is_uninstall_entry, how: Anchor | Name, text, label }`.

Each pass of `buildRegistryScript` (and `advancedRegistryPasses`, `pathCachePasses`, `pathCacheNamePasses`) becomes one function over the same roots with the same rule: which subkeys are read at what depth, what text is matched (key name, `DisplayName`, value name, value data, the `App=`/`Name=` fields of a firewall rule, ROT13-decoded UserAssist names with the known-folder GUID prefix expanded), what counts as anchored (a value naming one of `anchor_dirs`, `Test-Anchored` / `Test-AnchoredUnrooted`, the audio-policy `\Device\HarddiskVolumeN\` form mapped through `QueryDosDeviceW`), and which passes only Advanced runs. Hit paths are spelled as PowerShell's `.Name` gives them (`HKEY_LOCAL_MACHINE\SOFTWARE\Vendor`, the key's own case). `normalize_registry_items` then orders anchored first and de-duplicates by `(canonical path, value name upper-cased)`, dropping protected whole keys.

- [ ] **Step 1: Write the failing tests.** Port `registryLeftovers.test.js` (21), `.machine` (6), `.modes` (10), `.shared` (7), `.pathCaches` (2) against a `RegistryRoots` built under the throwaway key (each test writes the keys and values its 3.x case describes). `registryLeftovers.script.test.js` (4) checks script text; replace it with `every_root_list_is_3x` (each list in `RegistryRoots::system()` equals 3.x's, written out in the test).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_registry`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS; the throwaway key is gone afterwards (`reg query HKCU\Software /f PruneTest- /k` finds nothing).
- [ ] **Step 5: Commit** `feat(native): leftover registry search`

---

### Task 7: Scheduled tasks and services

**Files:**
- Create: `native/crates/prune-core/src/leftovers/tasks.rs`, `native/crates/prune-core/src/leftovers/services.rs`
- Test: `native/crates/prune-core/tests/leftovers_tasks_services.rs`

**Interfaces:**
- Produces: `tasks::{list_tasks() -> Vec<TaskRecord>, scan_scheduled_tasks(name: &str, anchor_dirs: &[String], all: &[TaskRecord]) -> Group<TaskItem>}`; `services::{list_services() -> Vec<ServiceRecord>, scan_services(name, publisher, tokens, anchor_dirs, all: &[ServiceRecord], windows_dir: &str) -> Group<ServiceItem>}`. `TaskRecord { name, path, actions }` where `actions` is each action's `Execute + " " + Arguments`, trimmed, joined with `" | "` (Task Scheduler COM: `ITaskService::GetFolder`, `GetTasks(TASK_ENUM_HIDDEN)`, `IExecAction`, recursing, as 2a's `unregistered::read_machine_use` does). `ServiceRecord { name, display_name, path_name }` from `HKLM\SYSTEM\CurrentControlSet\Services\*` (`ImagePath`, `DisplayName` resolved with `SHLoadIndirectString` when it starts with `@`), services only (`Type & 0x30 != 0`), as `Win32_Service` lists them.

Rules (3.x `scanScheduledTasks`, `scanServices`): a task is anchored when its actions, lower-cased with a trailing `\`, contain an anchor folder plus `\`; named when its name or path matches `Pattern::search(&[name])`; services skip anything whose path, unquoted, starts with the Windows folder; the service pattern is name, publisher and, in Advanced, tokens.

- [ ] **Step 1: Write the failing tests** on records built in the test (no live tasks needed): anchored beats named; `\Microsoft\Windows\` tasks are found here and dropped later by `scan`; a service under `C:\Windows` is never returned; a quoted `PathName` is unquoted before the anchor test. Plus `list_tasks_reads_real_scheduler` (non-empty on Windows, every path starts with `\`).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_tasks_services`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): leftover scheduled tasks and services`

---

### Task 8: The scan: tiers, held-back counts, traces, Force remove

**Files:**
- Create: `native/crates/prune-core/src/leftovers/scan.rs`, `native/crates/prune-core/src/leftovers/traces.rs`, `native/crates/prune-core/src/leftovers/forced.rs`
- Test: `native/crates/prune-core/tests/leftovers_scan.rs`

**Interfaces:**
- Consumes: Tasks 2–7; 2a's `accounts::TraceSummary` and the `install-traces\<id>.json` reader.
- Produces: `scan::scan_for_leftovers(req: &ScanRequest, installed: &[Program], env: &Env) -> ScanResult` (3.x `scanForLeftovers` with `finishFiles`, `finishRegistry`, `finishTasks`, `finishServices`, `addTrace*`; the four groups run on four threads, as 3.x's `Promise.all`); `traces::{TraceFindings, load_trace_findings(trace_file: &Path) -> Option<TraceFindings>}` (3.x `loadTraceFindings`: what a trace recorded that is still on the machine, `imported` from the file); `forced::scan_forced_uninstall(name: &str, publisher: &str, registry_key: Option<&str>, mode: ScanMode, anchors: &Anchors, installed: &[Program], env: &Env) -> Result<ScanResult, String>` (3.x `scanForcedUninstall`, including its "A program name or folder is required…" error); `scan::run(req, opts: &UninstallOptions) -> ScanResult`, which reads the installed list fresh (`registry::list_installed_programs`, a failed read is an empty list), runs the scan and applies `without_excluded` (the route's job in 3.x).

- [ ] **Step 1: Write the failing tests.** Port `leftoverScan.test.js` (3), `.tiers` (16), `.modes` (the cases not already in Task 5), `.trace` (9), and the forced-uninstall tests in `routes/forcedUninstall.test.js` and `services/forcedUninstall` cases, with temp file roots and the throwaway registry roots. New: `possible_uninstall_entry_is_withheld`, `other_programs_own_entry_is_withheld`, `self_is_not_another_program` (`self_id` and the anchor key leave the program out of the footprints, 2a's carried item).
- [ ] **Step 2: Run** `cargo test -p prune-core --test leftovers_scan`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): the leftover scan`

---

### Task 9: Tally, counts, stats

**Files:**
- Create: `native/crates/prune-core/src/removal/mod.rs`, `native/crates/prune-core/src/removal/tally.rs`, `native/crates/prune-core/src/stats.rs`
- Test: `native/crates/prune-core/tests/removal_tally.rs`, `native/crates/prune-core/tests/stats.rs`

**Interfaces:**
- Produces: `tally::{tally_path(path: &str) -> io::Result<Tally>, removal_counts(files: &[MovedFile], registry: &[RegistryTarget]) -> Counts}` with `Tally { bytes, files, is_directory }` (3.x `pathTally.js`: `lstat`; a link counts 0; a folder is the sum inside; unreadable children count 0); `stats::{record_freed(bytes: u64), read() -> Value}` reading and writing `stats.json` exactly as 3.x's `stats.js` does (`recordFreed` and the reader it shares; the file's fields are whatever `stats.js` and `stats.test.js` define, kept verbatim, unknown fields preserved).

- [ ] **Step 1: Write the failing tests.** Port `pathTally.test.js` (7, the junction case with a real junction made by `mklink /J` through `cmd.exe` by full path) and the `recordFreed` cases of `stats.test.js`, with `UNREVO_SETTINGS_PATH` pointing at a temp folder. New: `stats_written_by_4_0_reads_in_3x_shape` (the file's JSON equals what 3.x's test expects after the same calls).
- [ ] **Step 2: Run** `cargo test -p prune-core --test removal_tally --test stats`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): removal tally, counts and the freed-space record`

---

### Task 10: The live comparison of leftover scans

**Files:**
- Create: `native/perf/capture-3x-leftovers.mjs`, `native/crates/prune-core/tests/leftovers_live.rs`
- Modify: `native/perf/capture-3x.ps1` (runs the new script after the Applications capture, against the same backend on port 3199)

**Interfaces:**
- Consumes: Task 8's `scan::scan_for_leftovers`; 3.x `frontend/src/lib/searchTerm.js` (`deriveSearchTerm`) and `leftoverScanMode.js` (`anchorsFor`), imported by the capture script so both sides scan with the same request.

The capture script (Node, run from the repo root) reads `programs.json` from the capture folder and, for every registry program, POSTs `{ name: deriveSearchTerm(name), publisher, mode, anchors: anchorsFor(program), programId: id }` to `/api/leftovers/scan` for `safe` and `moderate`, and for `advanced` for the ten largest programs, saving `leftovers-<mode>.json` as `{ [programId]: result }`. It only scans; nothing is removed. The settings file is the scratch one, so exclusions are empty on both sides.

The test (skipped unless `PRUNE_3X_DIR` is set) runs `scan_for_leftovers` for the same programs with the same requests and compares, per program and group: `ok`; the set of `(canonical path, value name)` pairs; each item's confidence; `protected`, `excluded`, `truncated`. Sizes are compared too, and a difference is allowed only for a folder listed in deliberate difference 3 (its tree holds a junction) or one whose size changed between two 3.x captures; the test prints every difference with the program name.

- [ ] **Step 1: Write the capture script and the test.**
- [ ] **Step 2: Capture** with `native/perf/capture-3x.ps1` and run `PRUNE_3X_DIR=<folder> cargo test -p prune-core --test leftovers_live -- --nocapture`. Expected at first: differences.
- [ ] **Step 3: Fix the Rust side until there are none,** or record each remaining one under "Deliberate differences" with its reason. Never change 3.x.
- [ ] **Step 4: Run it again.** Expected: PASS, with the number of programs and items compared printed (record it in `native/perf/phase2b-leftovers.md`).
- [ ] **Step 5: Commit** `test(native): every installed program's leftover scan matches 3.x`

---

### Task 11: Quarantine

**Files:**
- Create: `native/crates/prune-core/src/removal/model.rs`, `native/crates/prune-core/src/removal/regexe.rs`, `native/crates/prune-core/src/removal/quarantine.rs`
- Test: `native/crates/prune-core/tests/removal_quarantine.rs`

**Interfaces:**
- Produces: `regexe::{export_key(key: &str, file: &Path) -> io::Result<()>, import_file(file: &Path) -> io::Result<()>, delete_key(key: &str) -> io::Result<()>, delete_value(key: &str, value: &str) -> io::Result<()>, to_reg_exe_path(&str) -> String}` (`reg.exe export <key> <file> /y` and `reg.exe import <file>` by full path; delete with `RegDeleteTreeW` + `RegDeleteKeyW`, or `RegDeleteKeyValueW`, on the 64-bit view, exactly what `reg delete /f` does); `quarantine::{quarantine_and_delete(program_name: &str, files: &[String], keys: &[RegistryTarget], delete_locked_on_restart: bool) -> Manifest, list_batches() -> Vec<Manifest>, restore(batch_dir: &Path) -> io::Result<Manifest>, delete_permanently(batch_dir: &Path) -> DeleteResult, empty() -> EmptyResult, resolve_batch_dir(raw: &str) -> PathBuf}`.

`Manifest` serialises to 3.x's `manifest.json` exactly: `programName`, `createdAt` (ms), `batchDir` (absolute), `files` (`originalPath`, `quarantinedPath`, `sizeBytes`, `isDirectory`, `fileCount`), `failedFiles` (`path`, `reason`), `scheduledForReboot`, `registryKeys` (a bare string or `{ path, valueName }`, as given), `failedRegistryKeys`, `regFiles`, `totalSizeBytes`, then `folderCount`, `fileCount`, `registryKeyCount`, `registryValueCount`; pretty-printed with two spaces, UTF-8. Batch folder `<Date.now()>-<safeSegment(programName)>` (`[^a-zA-Z0-9._-]+` → `_`, at most 60, `unknown` when empty); files moved with `MoveFileExW` (no copy) to `file-<n>-<basename>`; keys exported to `registry-<n>.reg` before deletion; a whole protected key never touched; a locked file, when `delete_locked_on_restart`, scheduled with `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`; sizes measured after the move with `tally_path`. `delete_permanently` calls `stats::record_freed(totalSizeBytes)`.

- [ ] **Step 1: Write the failing tests.** Port `quarantine.test.js` (both files: 29 and 19), `quarantine.stats.test.js` (7). New: `manifest_json_matches_3x_shape` (field names and order against a manifest written in the test), `quarantine_refuses_protected_key_even_if_asked` (`HKLM\SOFTWARE\Microsoft` lands in `failedRegistryKeys`, untouched), `value_removal_leaves_other_values` (two values under one throwaway key; removing one leaves the other; restore brings it back), `reg_file_is_reg_exe_format` (the file starts with `Windows Registry Editor Version 5.00` in UTF-16LE with a BOM), `denied_key_is_in_failed_registry_keys` (a key with a deny ACE for the current user).
- [ ] **Step 2: Run** `cargo test -p prune-core --test removal_quarantine`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): Quarantine in 3.x's format`

---

### Task 12: Quarantine limits

**Files:**
- Create: `native/crates/prune-core/src/removal/limits.rs`
- Test: `native/crates/prune-core/tests/removal_limits.rs`

**Interfaces:**
- Produces: `limits::{expired_batches(batches: &[Manifest], now_ms: u64, retention_days: Option<u32>) -> Vec<PathBuf>, quarantine_totals(&[Manifest]) -> Totals, batches_over_cap(&[Manifest], max_bytes: Option<u64>) -> Vec<PathBuf>, enforce(opts: &UninstallOptions) -> LimitsOutcome}` (3.x `quarantineRetention`, `quarantineSizeCap`, `quarantineLimits`; `GIB = 1024^3`).

- [ ] **Step 1: Write the failing tests.** Port `quarantineRetention.test.js` (8), `.live` (4), `quarantineSizeCap.test.js` (15), `.purge` (9), `quarantineLimits.test.js` (7), on temp roots.
- [ ] **Step 2: Run** `cargo test -p prune-core --test removal_limits`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): Quarantine retention and size cap`

---

### Task 13: Elevation, restore points, registry backups

**Files:**
- Create: `native/crates/prune-core/src/uninstall/elevate.rs`, `native/crates/prune-core/src/uninstall/restore_point.rs`, `native/crates/prune-core/src/removal/backups.rs`, `native/crates/prune-core/src/uninstall/pre.rs`
- Modify: `native/crates/prune-app/src/main.rs` (the `--elevated` mode, before the single-instance check)
- Test: `native/crates/prune-core/tests/uninstall_pre.rs`, `native/crates/prune-core/tests/removal_backups.rs`

**Interfaces:**
- Produces: `elevate::{is_elevated() -> bool, ElevatedRequest, ElevatedResponse, run(request: &ElevatedRequest) -> Result<ElevatedResponse, Cancelled>}`. When Prune is elevated, `run` handles the request in process. Otherwise it writes the request as JSON to a temp file and starts `Prune.exe --elevated <request.json> <response.json>` with `ShellExecuteExW` (`runas`, `SEE_MASK_NOCLOSEPROCESS`, hidden), waits, and reads the response; a refused UAC prompt (`ERROR_CANCELLED`) is `Cancelled`, which callers report as 3.x reports `cancelled: true`. `ElevatedRequest` is an enum over everything 3.x runs elevated: `DisableFeature { name, allow_without_restore_point }`, `UninstallUpdate { kb, allow_without_restore_point }`, `ChocolateyUninstall { id }`, `RemoveTasks { items }`, `RestoreTasks { items }`, `RestoreRegistry { files }`. `elevate::serve(request: &Path, response: &Path) -> i32` runs one request file and writes its response; `main.rs` calls it for `--elevated` and exits with its code, before the single-instance check or any window. `restore_point::try_create(description: &str) -> RestorePointResult` (deliberate difference 1; never fails, a WMI error is `created: false` with its text). `backups::{create_registry_backup(program_name: &str) -> BackupResult, list() -> Vec<Backup>, restore(id: &str) -> Result<RestoreResult, String>, delete(id: &str)}` (3.x `preUninstall.createRegistryBackup`: `HKLM\SOFTWARE` and `HKCU\Software` exported into `<ts>-<safe name>\`, `backup.json` beside them, `KEEP_BACKUPS = 3`; `backups.js` for the rest: ids `registry:<folder>`, `task:<folder>`, folder pattern `^\d+-[A-Za-z0-9._-]*$`). `pre::run_pre_uninstall(program_name: &str, opts: &UninstallOptions, on_event: &dyn Fn(UninstallEvent)) -> PreOutcome { proceed: bool, reason: Option<String> }` (3.x `runPreUninstall`, its events and its "stop" rules).

- [ ] **Step 1: Write the failing tests.** Port `preUninstall.test.js` (12), `restorePoint.test.js` (3, as result-mapping cases), `backups.test.js` (both: 4 and 14). New: `elevated_request_round_trips_as_json` (each variant), `serve_answers_a_request_file` (`serve` on a `RestoreRegistry { files: [] }` request, which changes nothing, writes a response that parses and returns 0).
- [ ] **Step 2: Run** `cargo test -p prune-core --test uninstall_pre --test removal_backups`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): elevation, restore points and registry backups`

---

### Task 14: Scheduled task removal and restore

**Files:**
- Create: `native/crates/prune-core/src/removal/tasks.rs`
- Test: `native/crates/prune-core/tests/removal_tasks.rs`

**Interfaces:**
- Produces: `tasks::{task_refusal(&TaskRef) -> Option<&'static str>, remove_scheduled_tasks(program_name: &str, tasks: &[TaskRef]) -> TaskRemoval { removed, failed, backup_dir, elevated }, restore_scheduled_task(dir: &Path) -> Result<..>}` (3.x `scheduledTaskRemoval.js`: refusal rules; backup folder `<ts>-<safe name>` under `task_backup_root()`; each task exported with `IRegisteredTask::get_Xml` to `task-<n>.xml` in UTF-16LE (3.x writes `[Text.Encoding]::Unicode`), a file under 20 bytes is a failed export, then `ITaskFolder::DeleteTask`; access denied goes to one elevated pass (`ElevatedRequest::RemoveTasks`) for all denied tasks; restore with `ITaskFolder::RegisterTask(TASK_CREATE_OR_UPDATE)` from the XML).

- [ ] **Step 1: Write the failing tests.** Port `scheduledTaskRemoval.test.js` (21) with a task created in the test under `\PruneTest-<hex>` and removed by the test's drop guard. New: `denied_task_goes_to_elevated_pass_then_failed` (with the elevated runner replaced by one that answers denied: the task is in `failed` with 3.x's reason).
- [ ] **Step 2: Run** `cargo test -p prune-core --test removal_tasks`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): scheduled task removal with a backup`

---

### Task 15: The three destinations

**Files:**
- Create: `native/crates/prune-core/src/removal/recycle.rs`, `native/crates/prune-core/src/removal/permanent.rs`, `native/crates/prune-core/src/removal/shred.rs`, `native/crates/prune-core/src/removal/leftovers.rs`
- Test: `native/crates/prune-core/tests/removal_destinations.rs`

**Interfaces:**
- Consumes: Tasks 2, 9, 11, 12, 13 (`restore_point::try_create`), 14 (`remove_scheduled_tasks`).
- Produces: `recycle::send_to_recycle_bin(paths: &[String]) -> RecycleOutcome { recycled, failed, error }` (`IFileOperation` with `FOFX_RECYCLEONDELETE | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI`, results from `IFileOperationProgressSink::PostDeleteItem`; deliberate difference 2); `permanent::remove_permanently(candidates: &[Candidate], overwrite_passes: u32) -> (Vec<MovedFile>, Vec<FailedFile>)`; `shred::shred_paths(paths, passes)` (3.x `lib/shredFile.js`, including its SSD caveat in the doc comment); `leftovers::remove_leftovers(req: &RemovalRequest, opts: &UninstallOptions, installed: &[Program]) -> RemovalOutcome` (3.x `removeLeftovers` + `removeFilesAndKeys` + the `/quarantine/remove` route: restore point first unless `restore_point_before_removal` is false (`{ created: false, reason: "turned off in Settings" }`), then the guards, the destination, the registry part always through Quarantine, tasks through Task 14, `stats::record_freed` for the permanent destination only, then `limits::enforce`). `RemovalOutcome` serialises to 3.x's route response: the manifest fields (or the recycle/permanent object), `destination`, `restorePoint`, `limits`, `scheduledTasks` when tasks were sent.

- [ ] **Step 1: Write the failing tests.** Port `leftoverRemoval.test.js` (20), `.stats` (5), `.shred` (8), `quarantine.destination.test.js` (10), `recycleBin.test.js` (11, the parsing cases become `RecycleOutcome` cases; one live case recycles a temp file and finds it gone from disk). New: `removal_refuses_what_the_scan_would_refuse` (for each destination, a list holding `C:\Windows`, `%USERPROFILE%\Documents`, another installed program's folder, `%ProgramFiles%` and a short-name spelling of it: all in `failedFiles` with 3.x's reasons, nothing moved), `locked_file_is_reported_not_counted` (a file held open with no sharing: in `failedFiles`, not in `files`, not in the counts).
- [ ] **Step 2: Run** `cargo test -p prune-core --test removal_destinations`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): leftovers to Quarantine, the Recycle Bin or for good`

---

### Task 16: Running an uninstaller

**Files:**
- Create: `native/crates/prune-core/src/uninstall/model.rs`, `native/crates/prune-core/src/uninstall/silent.rs`, `native/crates/prune-core/src/uninstall/foreground.rs`, `native/crates/prune-core/src/uninstall/run.rs`
- Test: `native/crates/prune-core/tests/uninstall_silent.rs`, `native/crates/prune-core/tests/uninstall_run.rs`

**Interfaces:**
- Consumes: 2a's `programs::paths::parse_uninstaller_path`, `programs::running`, `registry::list_installed_programs`; Task 13's `pre`; Task 17's `wizard::observe::start` when `answer_wizards` applies (Task 16 lands first with the foreground path only, and Task 17 switches the call on).
- Produces: `silent::{detect_installer_kind(uninstall_string: &str) -> InstallerKind, silent_uninstall_command(uninstall: &str, quiet: Option<&str>, kind: InstallerKind, running: Option<bool>) -> String, resolve_silent_command(&Program, running: Option<bool>) -> String, chromium_application_folder(&str) -> Option<String>}` (3.x `silentUninstall.js`, its flag tables and evidence rules verbatim); `foreground::bring_to_front(root_pid: u32, timeout: Duration)` (3.x's PowerShell loop, now `CreateToolhelp32Snapshot` for the process tree, `EnumWindows`, `IsWindowVisible`, `GetWindowTextLengthW`, `GetWindowThreadProcessId`, `AllowSetForegroundWindow(ASFW_ANY)`, `ShowWindow(SW_RESTORE)`, `SetForegroundWindow`; every 400 ms for 10 s or until the tree is gone); `run::uninstall_program(program_id: &str, opts: &UninstallOptions, on_event: &(dyn Fn(UninstallEvent) + Sync)) -> Result<(), String>` (3.x's `/uninstall` route plus `runUninstaller`: fresh registry lookup by id, the 404 and "no registered uninstall command" errors, the Chromium running check, pre-uninstall steps, `cmd.exe /d /s /c "<command>"` by full path with `CommandExt::raw_arg` and `CREATE_NO_WINDOW`, foreground or wizard automation, exit, then a fresh lookup by `registry_key` for `still_installed`).

- [ ] **Step 1: Write the failing tests.** Port `silentUninstall.test.js` (27), `silentUninstall.chromium.test.js` (12), `uninstall.test.js` (both: 12 and 10), `uninstall.chromium.test.js` (6), `uninstall.preUninstall.test.js` (3), `uninstall.spawn.test.js` (3). Spawn tests run a real `cmd.exe /c exit 3` and a quoted path with a space (`"%TEMP%\PruneTest <hex>\u.cmd"`) and check the exit code arrives.
- [ ] **Step 2: Run** `cargo test -p prune-core --test uninstall_silent --test uninstall_run`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): running a program's own uninstaller`

---

### Task 17: Answering uninstall wizards

**Files:**
- Create: `native/crates/prune-core/src/uninstall/wizard/mod.rs`, `decide.rs`, `observe.rs`
- Test: `native/crates/prune-core/tests/uninstall_wizard.rs`

**Interfaces:**
- Produces: `wizard::decide::{normalize_label, display_label, classify_button, decide(snapshot: &Snapshot, state: State) -> (Action, State), HANDOVER}` (3.x's pure decider: `GO`, `STOP`, `NEUTRAL`, `GO_IDS`, `STOP_IDS`, `PERSONAL`, `RESTART`, `RESTART_LATER`, `SIDE_EFFECT`, `REMOVE_OPTION`, `MAX_PRESSES = 30`, `MAX_REPEATS = 3`, verbatim; the regexes become word-list checks with the same word boundaries); `wizard::observe::start(root_pid: u32, on_event: Box<dyn Fn(WizardEvent) + Send>)`: UI Automation (`IUIAutomation`, `ElementFromHandle` on each visible top-level window of the process tree, the buttons, checkboxes, radios and text under it, `IUIAutomationInvokePattern`, `TogglePattern`, `SelectionItemPattern`), building the same `Snapshot` 3.x's observer prints, acting on `decide`'s answer, reporting UIPI refusals the way 3.x does, and bringing the window forward on a handover.

- [ ] **Step 1: Write the failing tests.** Port `wizardAutomation.test.js` (18). New: `observer_presses_next_on_a_test_dialog` (a classic `#32770` dialog created by the test thread with `DialogBoxIndirectParamW`, buttons IDOK "Next >" and IDCANCEL; the observer presses IDOK).
- [ ] **Step 2: Run** `cargo test -p prune-core --test uninstall_wizard`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): answering uninstall wizards`

---

### Task 18: Store apps, Chocolatey, Windows features and updates

**Files:**
- Create: `native/crates/prune-core/src/uninstall/sources.rs`
- Modify: `native/crates/prune-core/src/programs/windows_items.rs`, `native/crates/prune-core/src/programs/model.rs` (`Program::feature_name`, `Program::kb`: 2a's carried item, set by `feature_rows` and `update_rows`)
- Test: `native/crates/prune-core/tests/uninstall_sources.rs`

**Interfaces:**
- Produces: `sources::{remove_store_app(package_full_name: &str) -> SourceOutcome, uninstall_chocolatey(id: &str) -> SourceOutcome, disable_feature(name: &str, allow_without_restore_point: bool) -> SourceOutcome, uninstall_update(kb: &str, allow_without_restore_point: bool) -> SourceOutcome, wusa_outcome(code: i64) -> SourceOutcome}`. `SourceOutcome { ok, name, error, cancelled, needs_consent, consent_reason, restart_needed }`, 3.x's `sendRemoval` answer. Store: a fresh `PackageManager::FindPackageForUser("", full_name)`, refused when Windows marks it NonRemovable (2a's `read_non_removable` answer), removed with `RemovePackageAsync(full_name, RemovalOptions::None)`; 3.x's "That app is no longer installed." when gone. Chocolatey: id checked against a fresh `chocolatey::read_packages`, then `ElevatedRequest::ChocolateyUninstall` runs `choco.exe uninstall <id> -y` (3.x `uninstallChocolateyPackage`, its arguments). Features: elevated, a restore point first, `needs_consent` and nothing changed when none could be made and consent was not given; `dism.exe /Online /Disable-Feature /FeatureName:<name> /NoRestart /Quiet`, exit 3010 is success with `restart_needed`. Updates: the same consent rule, `wusa.exe /uninstall /kb:<n> /norestart`, the exit code through `wusa_outcome` (3010 and 1641 restart; `0x00240007`, `0x80240017` not installed; 1223 and `0x800704C7` cancelled).

- [ ] **Step 1: Write the failing tests.** Port `windowsComponents.test.js` (the removal cases), the remove cases of `storeApps.test.js` and `chocolateyApps.test.js`, with the elevated runner and the package manager behind traits the tests replace. No test removes a real package, feature or update.
- [ ] **Step 2: Run** `cargo test -p prune-core --test uninstall_sources`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): removing Store apps, Chocolatey packages, features and updates`

---

### Task 19: History, and the dialogs' pure rules

**Files:**
- Create: `native/crates/prune-core/src/history.rs`, `native/crates/prune-app/src/uninstall/mod.rs`, `native/crates/prune-app/src/uninstall/flow.rs`
- Test: `native/crates/prune-core/tests/history.rs`, `native/crates/prune-app/tests/uninstall_flow.rs`

**Interfaces:**
- Produces: `history::{append(fields: Value) -> Value, update(id: &str, fields: Value), all() -> Vec<Value>, clean_entry_fields(&Value) -> Map}` (3.x `uninstallHistory.js`, `historyFields.js`: the field lists, `MAX_TEXT = 500`, ids of 12 hex digits, `timestamp` in ms, one JSON line each); `flow::{derive_search_term(&str) -> String, anchors_for(&Program) -> Anchors, selection_to_removal(&ScanResult, &BTreeSet<String>) -> (Vec<String>, Vec<RegistryTarget>, Vec<TaskRef>), tier_of(confidence: Option<Confidence>) -> Option<Confidence>, preselect_keys(&ScanResult) -> BTreeSet<String>, merge_leftovers(results: &[ScanResult]) -> ScanResult, removal_counts_of(&RemovalOutcome) -> SummaryCounts, removal_fields(&RemovalOutcome, &ScanResult) -> Value, batch_dir_of(&RemovalOutcome) -> Option<PathBuf>, split_size(text: &str) -> (String, String), destination_of(&RemovalOutcome) -> Destination, item_total(&SummaryCounts) -> u64, STALL: Duration = 30 s}` with `SummaryCounts { folder_count, file_count, registry_key_count, registry_value_count, task_count, bytes }` (3.x `removalCountsOf`, including its fallback for manifests without counts). Selection keys are 3.x's `"<group>:<index>"` strings.

- [ ] **Step 1: Write the failing tests.** Port `uninstallHistory.test.js` (both: 9 and 12), `searchTerm.test.js` (8), `leftoverScanMode.test.js` (6), `leftoverTiers.test.js` (10), `mergeLeftovers.test.js` (5), `undoQuarantine.test.js` (14), `historyRecord.test.js` (8), `UninstallModal.test.js` (8, `selectionToRemoval`), `RemovalResult.render.test.jsx`'s pure cases (`splitSize`, `destinationOf`, `itemTotal`), `removalCounts` cases.
- [ ] **Step 2: Run** `cargo test -p prune-core --test history` and `cargo test -p prune-app --test uninstall_flow`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): uninstall history and the dialogs' rules`

---

### Task 20: Dialogs and toasts

**Files:**
- Create: `native/crates/prune-app/src/dialog.rs`, `native/crates/prune-app/src/toast.rs`
- Modify: `native/crates/prune-app/src/app.rs` (one `stack!` layer above the page for the dialog, one for toasts; `Message::Toast(toast::Msg)`; Escape routed to the open dialog first)
- Test: `native/crates/prune-app/tests/dialog.rs`, `native/crates/prune-app/tests/toast.rs`

**Interfaces:**
- Produces: `dialog::{overlay<'a, M>(content: Element<'a, M>, opts: Overlay<M>) -> Element<'a, M>, Overlay { label: String, on_close: Option<M>, dismissible: bool, close_on_backdrop: bool }}` (3.x `ModalOverlay.jsx`: the scrim colour token, centred panel, Escape and backdrop close only when `dismissible`, focus kept inside, the opening animation off under reduced motion); `toast::{Toasts, Toast { text, action: Option<(String, ToastAction)>, kind }, Msg, view}` (3.x `toastQueue.js` and `ToastHost.jsx`: 330 px wide, 88 px above the bottom and 24 px from the right, newest at the bottom, `ARM_MS = 350` before an action button responds, the timings and queue limits of `toastQueue.js`, a timer subscription only while a toast is shown).

- [ ] **Step 1: Write the failing tests.** Port `ModalOverlay.render.test.jsx` (16) and `toastQueue.test.js` (25) as state tests, and the behaviour cases of `ToastHost.render.test.jsx` (34; the ones about animation classes become reduced-motion state checks). New: `escape_ignored_while_busy` (a non-dismissible overlay ignores Escape and backdrop), `no_subscription_without_toasts`.
- [ ] **Step 2: Run** `cargo test -p prune-app --test dialog --test toast`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS; `cargo test -p prune-app --test shell` unchanged.
- [ ] **Step 5: Commit** `feat(native): dialogs and toasts`

---

### Task 21: The uninstall dialog, the review and the summary

**Files:**
- Create: `native/crates/prune-app/src/uninstall/dialog.rs`, `review.rs`, `result.rs`, `progress.rs`, `view.rs`
- Modify: `native/crates/prune-core/locales/*/prune.ftl` (all 40), `native/tools/check-plurals.mjs`
- Test: `native/crates/prune-app/tests/uninstall_dialog.rs`, `native/crates/prune-app/tests/uninstall_keys.rs`

**Interfaces:**
- Consumes: Tasks 8, 13 (`pre` events), 15 (`remove_leftovers`), 16, 17, 19, 20.
- Produces: `uninstall::dialog::{Uninstall, Msg, Step}` where `Step` is 3.x's `confirm | uninstalling | stillInstalled | noScan | readyToScan | scanning | review | removing | done`, plus the broken-program path (`broken` from `program.is_orphaned()`: an editable search term and a forced scan straight from `confirm`); `Uninstall::new(program: Program, running: bool, opts: UninstallOptions, trace: Option<PathBuf>) -> Self`, `update(&mut self, Msg) -> Task<Msg>`, `busy(&self) -> bool`, `view(&self, ctx) -> Element<Msg>`; `Outcome` events the screen reads: `Finished { removed: bool }`, `Undo(PathBuf)`, `SaveScanMode(ScanMode)`, `History(Value)`. Worker results arrive as `Msg::Event(UninstallEvent)`, `Msg::Scanned(Result<ScanResult, String>)`, `Msg::Removed(Result<RemovalOutcome, String>)`. A `generation` counter drops results that arrive after the dialog closed or restarted (3.x `alive`), and single-flight flags stop a second start, scan or removal (3.x `useSingleFlight`). `review::view` draws `LeftoverReview.jsx` (tiers, per-tier Select all / Clear except Possible, `notRemoved`, item notes, excluded notes, check failures, selected count and size, destination text and button) with every path through a wrapping full-path text; `result::view` draws `RemovalResult.jsx` (3.3.0: headline by destination, the size as a 44 px display figure with its unit, the three tiles with "and N values", the recovery line, failures listed by name below).

i18n: port `uninstallModal.result.*` (headline by destination, `freed`, `files`, `registryKeys`, `tasks`, `values`, where-lines) and `uninstallModal.summary.item` into every `.ftl` by hand from `frontend/src/i18n/catalog.js`, `values` and `item` as Fluent selects reproducing 3.x's rules, and add both to `check-plurals.mjs`. Check every other key the views use for `needs-review` entries and clear them.

- [ ] **Step 1: Write the failing tests.** Port as `update`/state tests: `UninstallModal.render.test.jsx` (23), `.scanMode` (9), `.history` (4), `.undo` (5), `.signature` (4), `LeftoverReview.render.test.jsx` (9), `.selectAll` (10), `.tiers` (7), `LeftoverReview.test.js` (5), `TaskRemovalNotice` (3), `WizardNote` (4), `useSingleFlight.test.js` (7). Ported from `UninstallModal.language.render.test.jsx` (26) into `uninstall_keys.rs`: every key the dialog's source uses exists in all 40 languages and Greek renders Greek. New: `stall_releases_after_30_s` (after `STALL` the dialog is not busy and can close), `closed_dialog_ignores_late_exit` (an `Exited` with an old generation changes nothing and starts no scan), `failures_listed_under_the_summary`, `auto_remove_only_for_quarantine` (3.x's decision 4), `possible_never_preselected`.
- [ ] **Step 2: Run** `cargo test -p prune-app --test uninstall_dialog --test uninstall_keys` and `node native/tools/check-plurals.mjs`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS; `check-plurals.mjs` reports 0 differences.
- [ ] **Step 5: Commit** `feat(native): the uninstall dialog, leftover review and summary`

---

### Task 22: Batch uninstall, Store and source removal dialogs

**Files:**
- Create: `native/crates/prune-app/src/uninstall/batch.rs`, `native/crates/prune-app/src/uninstall/source.rs`
- Test: `native/crates/prune-app/tests/uninstall_batch.rs`, `native/crates/prune-app/tests/uninstall_source.rs`

**Interfaces:**
- Consumes: Tasks 16–21; 2a's `programs::view::{can_batch, batch_summary}` (the selection functions, not copies: 2a's carried item).
- Produces: `batch::{Batch, Msg, Phase}` (3.x `BatchUninstallModal.jsx`: `confirm | running | readyToScan | scanning | review | removing | done`, programs in 3.x's order, Store apps removed through `remove_store_app`, per-program status, Stop between programs, one merged review via `merge_leftovers`, one removal, one Undo, history per program); `source::{StoreRemove, SourceRemove, Msg}` (3.x `StoreRemoveDialog.jsx`; `SourceRemovalDialog.jsx` for Chocolatey, features and updates: `asking`, the consent step on `needs_consent`, restart note, history entry).

- [ ] **Step 1: Write the failing tests.** Port `BatchUninstallModal.render` (5), `.order` (2), `.settings` (5), `.store` (15), `.undo.render` (2), the key checks of `.language.render` (25) into the keys test; `StoreRemoveDialog.render` (6) and `.language` (5); `SourceRemovalDialog.render` (4).
- [ ] **Step 2: Run** `cargo test -p prune-app --test uninstall_batch --test uninstall_source`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: Commit** `feat(native): batch uninstall and the source removal dialogs`

---

### Task 23: Wiring the Applications screen

**Files:**
- Modify: `native/crates/prune-app/src/applications/mod.rs`, `native/crates/prune-app/src/applications/view.rs`, `native/crates/prune-app/src/app.rs`
- Test: `native/crates/prune-app/tests/applications.rs` (extend)

**Interfaces:**
- Consumes: Tasks 19–22.
- Produces: `applications::Msg::{Uninstall(String), ForceRemove(String), BatchUninstall, RemoveStore(String), RemoveSource(String), Dialog(uninstall::dialog::Msg), Batch(uninstall::batch::Msg), Source(uninstall::source::Msg)}` replacing the `Msg::Noop` of the registry rows' Uninstall and Force remove, Store's Uninstall, Chocolatey's and updates' Uninstall, features' Turn off and the batch bar's Uninstall. Manage, In Windows, other accounts' Remove and Not registered's Remove stay inert (2c). After a dialog closes the list is read again the way 3.x's `App.jsx` refreshes it (`load_refresh`, sizes kept), the selection drops removed rows, and Undo restores the batch (`removal::quarantine::restore`) and reads the list again. `SaveScanMode` writes `leftoverScanMode` through `Settings::set_rest` and Phase 1's `settings::save`; `History` goes to `history::append` / `history::update` on a worker thread.

- [ ] **Step 1: Write the failing tests:** each live button opens its dialog for that row's program; the inert ones still send `Inert`/`Noop`; `Finished { removed: true }` starts a refresh; Undo restores a temp batch (with `UNREVO_QUARANTINE_ROOT` set) and refreshes; the running warning shows for a row with a `Running` entry; the batch bar opens the batch dialog with `selected_rows` only.
- [ ] **Step 2: Run** `cargo test -p prune-app --test applications`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run it.** Expected: PASS, and `subscription().units() == 0` still holds with no dialog or toast open.
- [ ] **Step 5: Commit** `feat(native): Uninstall, Force remove and the batch bar go live`

---

### Task 24: End to end, and 3.2 restoring 4.0's batch

**Files:**
- Create: `native/crates/prune-core/tests/uninstall_end_to_end.rs`, `native/perf/restore-with-3x.mjs`

The test makes a fake program, `PruneTest-<hex>`: a folder in `%TEMP%` holding `app.exe` (a copy of `cmd.exe`) and `uninstall.cmd`, which deletes that folder and the program's Uninstall key; an Uninstall key under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\PruneTest-<hex>` (`DisplayName`, `Publisher` `PruneTest Labs`, `InstallLocation`, `UninstallString`); and leftovers the uninstaller does not remove: `%APPDATA%\PruneTest-<hex>\settings.ini`, `%LOCALAPPDATA%\PruneTest-<hex>\cache\a.bin` (1 MiB), `HKCU\Software\PruneTest-<hex>` with two values, a `HKCU\...\Run` value `PruneTest-<hex>` pointing at `app.exe`, and a task `\PruneTest-<hex>` running `app.exe`. Everything is under `UNREVO_*` redirects, and a drop guard removes whatever is left.

- [ ] **Step 1: Write the test** `fake_program_round_trip`: `uninstall_program` (Moderate, defaults) reports `Running`, `Exited { code: Some(0) }`, `Done { still_installed: Some(false) }`; `scan::run` finds both folders (Likely, as 3.x grades a name match), the key, the Run value (as a value, not the shared key) and the task; `remove_leftovers` to Quarantine moves them all and reports the counts (2 folders, 2 files, 1 key, 1 value, 1 task); the disk and registry no longer have them; `quarantine::restore` brings files and keys back; tasks come back through `restore_scheduled_task`. Then `three_x_restores_a_4_0_batch`: a second removal, then `node native/perf/restore-with-3x.mjs <batchDir>` (imports 3.x's `backend/src/services/quarantine.js` with `UNREVO_QUARANTINE_ROOT` set and calls `restoreQuarantine`), and everything is back. Both skip when not on Windows; the second skips when Node or 3.x's `node_modules` are missing.
- [ ] **Step 2: Run** `cargo test -p prune-core --test uninstall_end_to_end -- --nocapture`. Expected: PASS (all earlier tasks are in).
- [ ] **Step 3: Commit** `test(native): a fake program removed end to end, and 3.x restores 4.0's batch`

---

### Task 25: Rendered screens, and the owner's check

**Files:**
- Modify: `native/crates/prune-app/src/render.rs` (fixtures for every dialog step), `native/crates/prune-app/src/applications/fixture.rs`
- Create: `native/perf/phase2b-dialogs.md`

- [ ] **Step 1: Add render fixtures** for: confirm (normal, broken, running warning), uninstalling (with a wizard note), stalled, still installed, ready to scan, scanning, review (tiers; long paths; check failure; excluded notes), removing, done (quarantine, recycle, permanent; with failures), batch (confirm, running, review, done), Store remove, feature consent, the Undo toast; dark and light; English, Greek, Arabic, Japanese, Thai.
- [ ] **Step 2: Render** with `Prune.exe --render-screens <dir>` and put each beside 3.3.0's screenshot of the same state (3.x's frontend against the same fixture data, captured with Playwright as in 2a's Task 24). List every visible difference in `native/perf/phase2b-dialogs.md`: fixed, or a known fidelity gap with its reason.
- [ ] **Step 3: Show the owner** the pairs and the list, and ask them to uninstall one real program of their choice with 4.0 and send a screenshot of the summary.
- [ ] **Step 4: Commit** `docs(native): Phase 2b dialogs against 3.3.0`

---

**Phase 2b is done when:**
- All tasks are committed; `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --all -- --check` and `cargo deny check licenses` are green locally and in CI.
- The live leftover comparison (Task 10) passes on this PC with no unexplained difference, and its numbers are in `native/perf/phase2b-leftovers.md`.
- The end-to-end test and 3.x's restore of a 4.0 batch pass (Task 24).
- No key a 2b view uses has a `needs-review` entry; every one exists in all 40 languages; `check-plurals.mjs` reports 0 differences.
- The owner has seen the dialog PNGs beside 3.3.0's and has uninstalled one real program with 4.0.

Then write the Phase 2c plan against what 2b produced.
