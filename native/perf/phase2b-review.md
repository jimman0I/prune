# Phase 2b: the whole-branch review

Three reviewers read `f0ee751..HEAD` (about 24,700 added lines) in parallel, each
against 3.x as the specification: **removal and leftover safety**, **the uninstall
engine and Windows calls**, **the dialogs and translations**. They were read-only
and ran nothing that creates or removes anything. This is every finding and what
became of it. "Inherited" means 3.x behaves the same.

## Fixed

| Finding | Where it was | Fix |
|---|---|---|
| Quarantine wrote its manifest last, ignoring a failed write: a run cut short left moved files no list could find | `removal/quarantine.rs` | The manifest is written before the first move and after every step (temp file, then rename); if it cannot be written nothing moves. A registry backup is in it before the delete and stays if the delete half-worked. Backups have their own numbering, so none is overwritten |
| 3.x Disk Map / Duplicates manifests (`"sizeBytes": null`) did not parse: the batch was hidden and Undo impossible | `removal/model.rs` | `null` reads as 0 |
| `delete_key` deleted a re-cased, re-slashed copy of the key it had exported | `removal/regexe.rs` | Only the hive's spelling is normalised; the rest is as written |
| "Delete locked files on restart" scheduled a boot-time delete for any failed move, including across volumes: no copy kept | `removal/quarantine.rs` | Only access-denied / sharing / lock violations wait for a restart |
| Restore put items back in manifest order (an item inside an earlier-moved folder could never go back); the batch folder was deleted manifest-first, so a half-failed purge orphaned it | `removal/quarantine.rs` | Reverse order; the manifest is removed last |
| A task named by a full path (`Microsoft\Windows\...`) under the path `\` passed the Windows-task guard; the elevated copy did not re-check | `removal/tasks.rs`, `uninstall/elevate.rs` | A name is one leaf; the elevated copy applies the same refusal |
| Excluding `D:\Keep\Saves` did not stop the scan offering `D:\Keep` (same for registry keys) | `leftovers/exclusions.rs` | A parent of an excluded item is held back too (a deliberate step past 3.x: removing the parent removes the excluded folder) |
| A failed file delete reported "directory name is invalid" instead of the lock | `removal/permanent.rs` | The first error is kept |
| **Another program running as the same user could rewrite the elevation request while the Windows prompt was open, and have its work done as an administrator** (inherited, with a worse payload in 3.x) | `uninstall/elevate.rs` | The request's SHA-256 is on the launch command line, which no other program can change; the elevated copy refuses a file that does not hash to it (exit 3, nothing written). The answer is created with `create_new` and never through a junction. Chocolatey runs as an administrator only from `%ProgramData%` / `%ProgramFiles%`. The wait is bounded as 3.x bounded it (15 min feature, 30 min update, 120 s otherwise) |
| Escape never reached the app: no dialog could be closed from the keyboard; the tests built the key by hand | `app.rs` | `Named::Escape` is mapped; a test goes through a real iced key event |
| Permanent destination: Remove was live with nothing ticked and closed the dialog with an empty request; its sentence was not in the danger colour | `uninstall/review.rs` | Disabled at zero selected; the danger colour (3.x `copy.danger`) |
| A forced removal did not refresh the Applications list when its summary closed | `uninstall/dialog.rs` | Closing after any removal refreshes |
| A panic in a worker left its dialog in Scanning / Removing for good (busy, so not even closable) | `modal.rs` | Every worker answers its own dialog with an error |
| Seven plural messages had lost 3.x's grammar (es, fr, he, lt, ps, ro, sr), and the key test skipped the batch, source and toast keys that held them | `locales/*`, `tests/uninstall_keys.rs` | Written as selects and checked against 3.x for 145,000 cases (Lithuanian and Romanian spelled out with `MOD`, as the bundle's plural rules differ from 3.x's); the test now scans those keys and the files that build them |

## Not fixed, and why

**Needs a decision or a new translated string**
- The batch ignores `Done { still_installed: Some(true) }`: a program that exited 0 and is still listed shows "Removed" and is written to history as uninstalled (inherited). Showing it as failed needs a new message in 40 languages.
- The batch summary counts files only, so a registry-only removal reads "0 leftover items" (inherited).
- Closing the dialog during the 30 s stall release drops the history line when the uninstaller later finishes (3.x records it anyway). Needs the history record to move out of the dialog.

**Inherited from 3.x, real, larger than this pass**
- The restore point for an uninstall (type 1) is judged by the call's return value; Windows' once-a-day limit makes it "succeed" without making one. `guard()` already does it right for features and updates.
- The wizard observer never counts toggles/selects against its repeat limit, has no overall deadline, reports any failed press as "elevated", and does not match the personal-data list against button captions.
- The guards are lexical: a junction among a path's parents (`...\Programs\Lnk\System32\x`, `Lnk` a junction to `C:\Windows`) passes; footprints are stored as written and not canonicalised.
- Recycle Bin: an item too large for the bin is deleted outright while reported as recycled (`FOF_NOCONFIRMATION`). Needs a progress sink.
- Registry targets are not re-checked against other programs at removal time (files are).
- A registry or WMI read that fails is answered as "all fine": `still_installed: Some(false)`, "that feature is already off".

**Limits accepted, written down**
- The elevated copy is `Prune.exe` itself, in a per-user install folder a same-user program could replace before the person presses an elevating button. 3.x elevated `powershell.exe` from System32. Worth a signature check when releases are signed.
- `ShellExecuteExW` runs without COM initialised or an owner window.
- The uninstaller exe is read whole into memory (up to three times) to classify it.
- `uninstall_end_to_end.rs` creates real HKCU keys and a scheduled task under `PruneTest-<hex>`; a killed run can leave them. Not `#[ignore]`d.
- A few tests (`removal_destinations.rs`) pass real `C:\Windows`, `Documents` and `Program Files` through the removal to prove they are refused: safe while the guard works.
- Panics on odd input in a few registry path slices (`key[..5]`), contained by the thread joins; deep trees can overflow the shred walk's stack.
- Small: two removals of the same program name in one millisecond share a batch folder; a purge deletes by the manifest's own `batch_dir`; the thousands separator is a comma in every language; `save_scan_mode` writes the startup snapshot of settings; a stale 30 s timer can release a retry early; `convert-catalog --only` would revert a key already made a select.

**Not run live**: the new elevation path needs a real Windows prompt, which cannot be driven here. Its checks (hash vectors, a swapped request, a junction, a file already there) run as tests.

## A claim in the first dialogs report was wrong

`phase2b-dialogs.md` said the real-PC run's "pre-ticked set was right". It was not:
with the default setting nothing is pre-ticked and the one item removed was ticked by hand. With "preselect leftovers"
on, Certain **and Likely** items are ticked (3.x identical), which includes a shared vendor key such as
`HKCU\Software\7-Zip` that the kept 25.01 uses. Corrected there.
