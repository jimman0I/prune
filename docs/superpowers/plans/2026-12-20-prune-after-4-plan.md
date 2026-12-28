# After the Rust port: what ships with 4.0, and what comes next

Decided 2026-12-20 with the owner, and revised the same day.

**Timing.** The Rust port comes first: every 3.x feature, exactly as 3.x (Phases 2c to 5 of the quality plan). Once 4.0 matches 3.x, the items below are built, and 4.0 is released with them. The owner's two weeks of daily use then covers the new parts too. Publishing is the owner's word.

**Release rule (the owner, 2026-12-25).** 4.0 is the whole of this plan: it is released when there is nothing left on it to do. No 4.0 tag or release before that.

**The cut (the owner, 2026-12-26; replaces the release rule above).** 4.0 ships sooner and the other modules come later, in ordinary app updates (4.1, 4.2 and on), each off until switched on. In 4.0: the Rust port, Simple mode and recommended settings, the safety nets (steps 1 to 4), the modules already built (Broken shortcuts, the Browser data gaps, Installer), a better-looking update button and panel, and the launch checks of step 7. After 4.0: the other modules of step 5 (Updates onwards, with the Game analyzer and Fresh PC setup) and step 6 (*mine:* to be confirmed). Publishing is still the owner's word.

**Shape.** Prune's core stays what it is: see your storage, find what uses it, remove software, reclaim junk. Everything new that is not core is an **optional module**: built in, off by default, switched on in Settings, which adds its tab to the rail. Nothing is downloaded by turning a module on, except a module that says plainly that it needs a download (the local model).

## The order of work (the owner's roadmap, 2026-12-21)

Each step starts when the one before it is done and tested. Publishing is the owner's word.

1. **The Rust port, with the look finished.** Every 3.x feature exactly as 3.x, and the icons and animations made simple, beautiful, satisfying and fast. Constraints: motion is for state changes only (no looping animation while idle, so the 0 % idle CPU target holds), short (about 200 ms or less), measured on the software renderer, and every animation honours reduced motion. "Addictive" means a satisfying, quick response (a freed-space counter that counts up, a press that feels pressed), never a pull to keep opening the app. Includes the rough-edge pass: backdrop blur, press-scale, chip fade, the loading skeleton, and the outside-only soft shadows that were removed for now.
2. **Simple mode and recommended settings, in both modes** (section below).
3. **Duplicates and Quarantine become optional modules.** Duplicate finder and the Quarantine screen are switched on in Settings like any module. Built (2026-12-25): a Modules tab in Settings (Full only). Both are on for someone updating and off on a new install. A switch only lists the screen in the side bar; the Applications screen's Quarantine button still opens it, and how files are removed does not change.
4. **Safety nets are a choice, with a rule.** Decided with the owner 2026-12-21 (the points marked *mine* are my additions for the owner to confirm).
   - **Uninstall.** A System Restore point is **pre-checked** in every uninstall, because it is what brings the *app* back (its files and registry entries); Quarantine brings back only the *files* Prune moved. The person can untick it, or turn it off for good in Settings: their choice. *Mine:* the restore point is never a promise of "back without any issues": it rolls back everything else changed since too (drivers, updates), needs a restart, and only exists if System Protection is on for that drive. If it is off, Prune says so and offers to turn it on; if Windows refuses another one today (about one per day is allowed), Prune says so and goes on with Quarantine. It never blocks the uninstall. Built (2026-12-25): the tick in the single and batch uninstall dialogs, on unless switched off in Settings, under a new setting key because 3.x wrote its own as "off" into every file. A point counts as made only when the newest one is under 10 minutes old, so the one-a-day limit cannot read as success; when none is made the dialog says so and goes on. A batch of only Store apps offers no tick (none is made for them). Owner decisions (2026-12-25): Free up space in Simple makes no restore point (cleaned files and registry entries are already kept); Simple follows the "Delete now" setting as Full does; the offer to turn System Protection on is a button; removed files are kept until Quarantine is emptied. The button shows after the uninstaller, once Windows says protection is off (error 1058, or a success that left no point): there is no documented way to ask beforehand. Unproven: no test made a real restore point or turned protection on.
   - **Deep Clean.** Quarantine is built into Deep Clean itself, not a separate category or tab: what a clean removes is moved aside, the result says "kept for N days, Undo", and past cleanups are listed inside Deep Clean. The same goes for the leftovers an uninstall removes: a "Recently removed" list in Applications. So the separate Quarantine tab is no longer needed (it may stay as an optional module for browsing everything in one place).
   - **Simple mode, Deep Clean.** *Mine:* Quarantine is automatic and never shown as a choice ("Everything is kept for N days so you can undo"). A restore point is added, pre-checked, only when the selection includes items that touch the registry or Windows itself. A restore point alone is wrong for Deep Clean because it does not bring back personal files or caches.
   - *Mine:* freed space must be reported honestly: files kept in Quarantine still use disk until the retention window ends or the person empties it, so the summary shows "freed X now, Y more when the undo window ends".
   - The Quarantine engine stays built in and on by default. "Delete permanently instead" is a setting with a clear warning. If nothing is keeping files aside (the screen module is off and the engine is off), removals use the Windows Recycle Bin, never a silent permanent delete.
5. **The other optional modules**, offered on the Modules page. Each has a **preview**: its screen shown with sample data, clearly labelled, never reading the real disk, so a person can see it before switching it on. A module that needs a download (the local model) shows its size and downloads only on request. The modules and their order are in "Optional modules" below.
6. **Quality-of-life.** Things that save time or space or remove a click, and make usage seamless and customizable. Rule to keep it from growing without limit: each item must be measurable (a click saved, a second saved, a gigabyte found), searchable in Settings, and tested in both modes and both themes.
7. **Trust and launch** (chosen by me): the hardening items (junction guard, where the elevated copy lives), code signing so Windows does not warn "unknown publisher", the installer and an updater people can trust, screen-reader support, a local crash log (**built 2026-12-26**: `%LOCALAPPDATA%\Prune\crash.log`, never sent), then the launch pages (how-to pages for the most-uninstalled programs, a demo video) and listings on winget, Scoop and Chocolatey. Last, because it is what makes the rest reachable, and nothing here is useful unsigned.

## Research while porting (Craft Anything)

Added 2026-12-21, approved by the owner. During the port, other Windows cleaners and uninstallers the owner has installed are studied with Craft Anything in its outside-only (clean-room) mode: what a person can see and do, what it offers, how it words things, how long it takes. The aim is a list of ideas and test cases for Prune, in Prune's own words.

**Rules**
- Observe only. No decompiling, no extracting strings, images or data files, no bypassing a licence, no copying text, layouts or code. What it scans on Windows is a fact about Windows and fair to learn from; how it looks and how it is written is not ours to take.
- No product names in the repository: documents, code comments, commit messages and release notes say "another uninstaller". The study notes stay outside the repo.
- Nothing is run for real on the owner's own programs. Removals are compared on a throwaway program, ideally inside Windows Sandbox (not enabled on this PC yet; turning it on needs administrator rights and a restart, the owner's call), otherwise on a small throwaway app.
- Findings are a backlog, not port work. The port stays exactly as 3.x. The exceptions are bugs: if another tool finds leftovers that Prune misses for the same program, that is a Prune bug and is fixed in the port.

**First study done 2026-12-21 (another uninstaller, observed only).** Backlog, in Prune's own words; none of it is port work.
- **Already ours or better:** the program list with batch selection, forced removal, install monitoring and trace import, the window-drop finder (Hunter), Store apps, hiding programs, history, a junk and startup cleaner, a Windows-tools launcher (planned). Its browser-extension list showed only old browser helpers on this PC, where Prune lists Chromium and Gecko extensions.
- **Worth adopting:**
  1. A one-paragraph plain description at the bottom of each screen saying what it does. It fits Simple mode directly.
  2. **Change or Repair**: run the program's own modify or repair command from the row, for people who want to fix a program, not remove it. Low risk, because the vendor's own command runs.
  3. Row menu extras: Run, open the program's About, Help or Update link, open its registry key, and a personal note per program.
  4. In the Windows-tools launcher, show the exact command each tool runs, and let the person add their own.
  5. A selective restore: choose which items of a removed batch come back.
  6. Export the program list in more than one format (joins "Export my apps").
- **Not adopting:** a vendor-hosted database of install logs (privacy, trust and size), and cleaners for old browsers.
- **A bug to avoid:** cancelling its window-drop finder left the main window hidden. Prune's finder must always bring its window back, with a test.
- **Test cases for a later leftover comparison on a throwaway program:** an MSI app, an Inno or NSIS app, a per-user Electron app, a Store app, a game-launcher client, an app with a service and a scheduled task, and an app with a browser extension.

**Second study done 2026-12-21: one real removal in another uninstaller** (a small MSI program, reinstalled and verified afterwards). What it taught, as backlog:
- Its first dialog shows the program and the exact command it will run, with three options: a restore point, a full registry backup, and "delete leftovers automatically". The owner had switched the first two off before the test (they are on by default in that tool), so the dialog showed them unticked; the third was unticked too and its default was not checked. Prune has two restore-point settings: one before it runs the program's own uninstaller (off by default; to be pre-ticked, the owner's decision, which then matches that tool's default) and one before it deletes leftovers (on unless turned off: Prune made one, "forced removal of ...", when the leftovers were deleted).
- It runs the program's own registered uninstall command, then scans in the mode chosen (Safe, Moderate or Advanced), and lists registry items and files separately, nothing ticked, with a Yes/No confirmation (No is the default button) before each deletion.
- **A gotcha Prune must not copy:** its window said "press Scan when the program's uninstaller has finished" and enabled Scan while the program's own "Are you sure?" prompt was still unanswered. Prune's flow must enable the scan only after the uninstaller has actually exited (it does, by the exit code and the registry wait).
- It offered the program's own downloaded installer in Temp as a leftover. Prune should never offer a person's installer file as a leftover; a test for that is added to the backlog.
- Its scan of all accounts found shortcut-history entries under three other accounts, which Prune's other-accounts scan should be able to match.
- **Usage records: a correction.** Windows' usage records for the program (UserAssist, shortcut history, the name cache, compatibility entries and the network-tracing keys) survived both the program's own uninstaller and the other tool's scan. Prune 3.x already scans all of those; it missed them only because of the name-matching bug below (now fixed). What Prune does not read yet, and could, as a small addition after the port: the Background Activity Moderator record of a program's last run (under `HKLM\SYSTEM\CurrentControlSet\Services\bam`, needs administrator rights) and Explorer's `FeatureUsage` counters.
- Its backup list was empty after the run only because the owner had switched its backups off. How its backup and restore screen looks with them on has not been observed yet.
- To repeat on Prune: the same throwaway program, with the same before and after snapshots, so the two leftover lists can be compared item by item.

**Same program removed with Prune 4.0, compared (2026-12-21).** The other tool's Advanced scan found the program's real leftovers: 2 registry keys, 26 registry values, 4 files, 2 folders (the per-user settings folder, a Prefetch file, tracing keys, usage records). Prune 4.0's Advanced scan found **none of them** and listed **185 unrelated items** instead, all "possible" and unticked. **Fixed 2026-12-21 in 3.x (`5f90dc1`) and in 4.0 (`fda3efd`), with tests in both.** This was a bug in the 3.x rule that 4.0 reproduced, not a 4.0 regression. Two causes, both in the name matching (`leftoverMatch.js` and `leftoverPattern.js`, mirrored in `leftovers/pattern.rs`):
- **Misses:** the name term is `File Converter` with a space, and the words are whole words, so the real folder `FileConverter` and keys such as `FileConverter_RASAPI32` never match. Programs very often name their folders and keys without the space.
- **False matches:** the four-letter word `file` is not on the stop-word list, so it is searched as a "distinctive word" and matches other software's folders (`File System`, `File Explorer`) and 176 registry classes (`Python.File`, `chm.file`, even `Classes\file`).
- **The fix, as made (3.x first, then the port):**
  1. Add a **compact name** (the name with spaces and punctuation removed) as an extra name term, open at the end like the full name.
  2. Add generic words to the stop list (`file`, `manager`, `editor`, `viewer`, `reader`, `converter`, `cleaner`, `downloader` and similar), and never accept a lone generic word in the Registry classes area.
  3. Never list the operating system's own file-type classes (`Classes\file`, `*.file` ProgIDs of Windows or of other installed programs) as candidates.
  4. A real-world test: a program whose folder name lacks the space, with the expected leftovers named. Checked on a real PC after the fix: 3.x and 4.0 both find the program's 6 registry items and its per-user folder, and no file-type classes (before: none of those, and 185 unrelated items).
- Other differences seen: Prune runs the program's uninstaller silently (`/qn /norestart`), so there is no "Are you sure?" window, and the restore point before the uninstaller runs is a setting that is off by default (to be pre-ticked, per the owner's decision); the one before leftovers are deleted is on.

**End-to-end check of the fix, in the real window (2026-12-21).** Same program, Prune 4.0 with the fix: the Advanced scan reported exactly 4 leftovers, all rated likely ("named after the program"): the per-user folder, the Prefetch file and the two tracing keys; nothing unrelated. Deleting them left only what the other tool also leaves, the Windows usage records (2 UserAssist values and 1 Background Activity Moderator record). Prune made its restore point before deleting, backed the registry keys up to Quarantine first, and reported "14 items deleted, 121.2 KB freed". The program reinstalled with identical files, registry keys and settings.

**Two more bugs found by dropping real files on Applications (2026-12-21), both fixed in 3.x and 4.0 with tests.**
- Dropping `steam.exe` offered to uninstall Warframe. The matching rule (shared with Hunter) lets a program claim the folders of its icon and uninstaller, and every Steam game's uninstall command is `steam.exe steam://uninstall/<id>`, while Steam itself registers no InstallLocation: a tie, and the first game in the list won. Ties now go to the program that registers the folder as its location, then to the one named for the folder or the file (Steam, in the Steam folder). Checked live: the drop now opens "Uninstall Steam".
- A long toast did not wrap and ran off the window's edge (found with the drop refusal message). Fixed in 4.0.
- Not fixed, noted: a drop of a program that registers no folder at all (a plain MSI app) is reported as "not in your list", because matching needs a folder to compare. That is the 3.x rule and Hunter behaves the same.

**What to compare, for a few programs of different kinds:** leftovers found after a removal (files, registry, tasks, services), how clearly the review explains each item, the safety nets offered, the install-monitoring flow, speed of the first list and of a scan, and features Prune does not have. Each finding is classed as already in 3.x, a bug to fix now, a candidate module, or not for Prune.

Studied the same way: the file cleaner and the tweak app the owner pointed out earlier (their notes are in the memory files, not here).

## Simple mode and recommended settings (first, right after the port)

Added 2026-12-21, approved by the owner. Built before the modules, so every module can use it from its first day. It is a presentation layer over the same screens, not a second app.

**Rules that never bend**
- The mode changes what is shown, the wording and the defaults. It never changes safety: review, Quarantine and Undo work the same in both modes.
- Every "Recommended" is explainable: each item carries a short plain reason ("temporary files, Windows recreates them"), so a preset is never magic.
- Nothing is changed without the person confirming a list first.

**Simple mode**
1. A one-time question on first launch: Simple or Full. It can be changed in Settings at any time.
2. In Simple, the rail shows only Dashboard, Applications, Free up space and Settings; the rest is one switch away, and optional modules stay hidden.
3. Plain wording, no jargon, a one-line "what this does" under each choice, and one main action per screen.
4. Disk Map shows a plain "biggest folders" list instead of the treemap.

**Recommended presets**
1. **Deep Clean.** "Recommended" selects only the lowest-risk categories (temporary files and caches that rebuild), with the total space it would free. Everything else stays under "Review each".
2. **Startup.** "Recommended" means "these are the ones I am confident are safe to turn off, and why", never "turned off for you". It works only from a curated list of known programs; anything Prune cannot identify stays on; security software, drivers and Windows entries are never suggested. The person confirms the list. Start with a small, confident list and grow it.
3. Other screens get a preset only where there is a clear safe choice.

**Costs.** New text for every recommendation and description, translated into the 40 languages and reviewed like the rest; research and upkeep for the Startup list. The apple-design pass covers the first-run question and the Simple rail.

### Redesigned with the owner, 2026-12-26 (replaces the four-tab Simple above; not built yet)

- Simple and Full show the same tabs. They differ in help, not in features.
- Every screen has **Explain** (plain words) and **Recommended** (safe choices for this PC, each with a reason). Both are rule-based text, no AI, nothing sent.
- Simple: Explain open on a screen's first visit, Recommended already ticked, advanced controls folded under **More options**. Full: both on request, everything shown.
- Ticked is only chosen; the action button and its confirmation stay. What Prune does not recognise is left unticked.
- Optional modules are available in both modes.

## First: hardening and trust (not features)

1. **Junction hardening for the elevated copy.** (**Built 2026-12-26**, checked against a link made without admin rights.) Turn on Windows' redirection-trust process policy at the start of the `--elevated` run, so it never follows a folder link made without admin rights. Closes the "junction ancestors" item in `native/perf/phase2b-review.md`. It cannot be undone within a process, so a leftover behind such a link fails with an error instead of being followed. Needs a UAC test run by the owner.
2. **Where the elevated exe lives.** Decide in Phase 6: install to Program Files so the elevated exe is not a per-user file, or keep the accepted limit and say so.
3. **Screen-reader support** (AccessKit), after the spike and the owner's decision.
4. **An updater people can trust** (Phase 6).
5. **Install for the current user, no administrator prompt** where possible (the elevated actions already ask when needed), so the installer itself is not a UAC wall; decide together with item 2.

## Then: reclaim space, in this order

1. **What grew.** Compare Disk Map with the last snapshot and attribute growth to a program or folder. Reuses the scanner; no new risk.
2. **Developer and big-cache cleaners.** Stale build folders and package caches, WSL and Docker virtual disks that can be compacted, Windows.old and the component store, the hibernation file, shadow-copy size. First check which of these 3.x Deep Clean already covers. All go through Quarantine and Undo where a file is removed.
3. **Reclaim suggestions** inside Deep Clean and Disk Map: installers in Downloads for programs already installed, old large downloads, exact duplicates (Phase 4). Reviewed by the person, never started selected.
4. **Cloud-file awareness.** Mark placeholder files (OneDrive and similar) that take no space on disk, and never offer to delete what would only remove a synced copy. Required before any new deleter.
5. **Drive health over time.** Free-space trend and a quiet tray alert when a drive crosses a threshold (builds on Phase 5 drive health). Shares its history with Storage watch (module 12).
6. **Where did the space go?** (Disk Map.) Reconcile what Windows says is used against what the scan found, so "my drive is fuller than the scan" has an answer. Show logical size against space actually allocated (compression, sparse files), count hard links once, and list the system holders separately and without subtracting them from the gap, because they overlap: Recycle Bin, pagefile and hibernation file, shadow-copy storage and count, restore-point count, offline (cloud) files. Each row says why when it cannot be read; the administrator-only readings (shadow copies, restore points) are asked for by one button, never by default. It must say plainly that the gap is not the amount that can be reclaimed. 3.x already folds hard links and reads allocated sizes inside its NTFS scan, but no screen explains the gap. Also feeds the honest freed-space report below (Quarantine and restore points take real space).

**For 4.1: collect first, then act once** (Disk Map; the owner, 2026-12-28). Today Disk Map acts on one item at a time. Let the person tick files and folders while going through different places; the ticks stay when they open another folder. A bar at the bottom keeps count ("7 items, 42 GB") and opens one review of the whole list, where items can be taken off, and then everything moves to Quarantine together with one Undo. Proposed details, not decided by the owner: nothing starts ticked; a ticked folder counts what is inside it once, even if a file in it is ticked too; protected and unscanned rows cannot be ticked; a new scan clears the ticks or drops what is gone; if some items cannot be moved, the result names them and the rest still go. The total must not promise free space that Quarantine still holds: say how much comes back once Quarantine is emptied. Works from the keyboard and with screen readers like the rest of the page. Not built.

### Added on a voice call, 2026-12-26

The owner agreed these two on the call. Not decided: whether 4.0 waits for them.

- **Game analyzer** (after the Games shelf; its own optional module). Records real frame times while a game runs, says what is limiting it, and offers optional tweaks that fit, each with a preview and undo and with its measured before and after ("no measurable difference" included). Never a predicted frame rate. Games shelf and Game analyzer each offer the other once, when first switched on, and never again, whatever the answer; no "don't ask again" box.
- **Fresh PC setup** (optional module). Debloating and Windows tweaks as tick boxes, nothing ticked for the person, each with a preview and undo, and a restore point made automatically before applying. Say plainly where a tweak cannot be fully undone or may need applying again after a Windows update. No "turn off all updates". Apps come from the Installer. This lifts, for this module only, the earlier "no Windows tweaks" line.

Talked about and left out: driver debloating (the owner ended on "leave it"), a file manager and a task manager ("too much"), a laptop power check and a driver version row (not decided).

## Smarter existing screens

Added 2026-12-20, approved by the owner. These make Applications smarter instead of adding a screen.

1. **Unused programs.** Flag programs not opened in months ("Unused for 8 months, 2.1 GB") with a path into the normal uninstall review. Windows keeps last-run traces, so no new permissions.
2. **Size with data.** A column for a program's real footprint: install folder plus its data in AppData and ProgramData. Reuses the folder-size scanner.
3. **Export my apps.** Save the installed list as a winget or Chocolatey script, to bring the apps back after a reinstall. Read-only.
4. **Portable mode.** A marker file next to the exe keeps settings, history and Quarantine beside it instead of in AppData.

## Make it yours

**4.1 (the owner, 2026-12-26).** Tabs in any order and hideable, the first one being what Prune opens on; an **Edit layout** button per screen (move, hide and resize cards and panels, choose columns, group order) with **Reset layout**. Limits: buttons keep their look and place, warnings and confirmations cannot be hidden, nothing is rotated or freely placed, Settings cannot be hidden. This widens item 2 below, where Dashboard could not be hidden.

Added 2026-12-20, approved by the owner. Settings that change colors, what is shown and the order of things, never how a screen is built. Each is saved in settings and tested in every theme and at the small and default window sizes.

1. **Accent color.** A short fixed list (the teal stays the default) on top of Dark, Light and follow-Windows.
2. **Hide and reorder the rail tabs.** Dashboard and Settings cannot be hidden. The Ctrl+number shortcuts follow the order chosen.
3. **Start screen.** Open on any screen, not only Dashboard.
4. **Density.** Compact or Comfortable row height in the tables.

Open question for the owner: a few presets for how the bars look (rail always expanded or collapsed until hovered, rail on the left or right), chosen from a short list and tested as a set, not free-form.

## Optional modules

**Back in 4.0 (the owner, 2026-12-26, later the same day).** The modules ship with 4.0; this replaces "ship 4.0 sooner and add modules later". City view stays a maybe (my reading). Customizing layouts stays in 4.1.

Added 2026-12-20, approved by the owner. A module is its own code unit with its own tests, a declared list of what it touches (files, registry, services, network) and a risk label. Anything that changes the machine goes through Quarantine and Undo, or an explicit review of every item first. Each module gets the core's quality: 40 languages, tests, and the apple-design pass.

**The platform (built first, once).** A Modules page in Settings with one switch per module; turning one on adds its tab to the rail and turning it off removes the tab and stops its background work. It shares the machinery of hide/reorder tabs and the start screen.

**The modules, in the order they are built:**

1. **Broken shortcuts.** Find shortcuts whose target is gone; fix, remove or ignore each after review. Storage-adjacent tidying. The shortcut reader already exists (`programs/find.rs`). **Built 2026-12-26** (`native/`): desktops, Start menu and taskbar pins; off until switched on, with a preview. Unproven: the screen has not been used on a real PC (the scan was run read-only once and its five findings were checked by hand).
2. **Browser data.** Caches and cookies per browser, with review and Undo. Prune never starts a browser. **Settled 2026-12-26** (the owner): no separate tab; the missing cookie cleaning was added to Deep Clean.
3. **Installer (winget).** Reinstall the apps from "Export my apps", or pick from winget. Prune never downloads or runs an installer itself: it calls winget, shows publisher, version and source for every item, and the person ticks what to install. **Built 2026-12-26.**
4. **Updates.** Show which installed programs have a newer version (read-only winget upgrade list), and update the ticked ones through winget. Pairs with the installer.
5. **Games shelf.** Every game from Steam and the other launchers in one list: size, last played, and an Uninstall button that opens the normal review. Read-only until the person acts. Prune already reads the Steam library. **All-time hours** (owner asked 2026-12-26): Steam keeps each game's total and last-played date on the PC (`userdata/<account>/config/localconfig.vdf`; 82 games had a total on the owner's PC), so show those. Other launchers show nothing unless they prove to keep a total. No background tracker.
6. **Restore points and shadow copies.** Show how much space System Restore and shadow copies take, list the points, and delete the ones the person chooses.
7. **Organizer, rules first.** Sort a chosen folder (Downloads by default) by extension, date and name patterns. Every move is previewed; protected, cloud-synced and system folders are excluded; nothing is overwritten or deleted. Every move is written to a journal, so one click puts the whole batch back (a new journal, not Quarantine). Add: **Undo last run** from the journal; a first-run suggestion to try it on a copy of 20 to 50 files; and it learns from the person's corrections (a destination they changed is offered next time, listed and removable).
8. **Organizer, local model.** An optional local model for the files the rules cannot place, such as `invoice_final2.pdf`. The model reads file names, extensions, dates and the folder only, never contents. It can only answer "put file X in folder Y" from a folder list the person approved; the code checks each line and drops anything else, so it cannot delete, rename, overwrite or leave the chosen root. The model is the one download: shown with its size, a free-disk check before it starts, and removed when the module is turned off. This module may ship after 4.0 if it would hold the release back. Add: before offering the model, check the PC (memory, graphics, free disk) and say plainly which size it can run or that it cannot, so nobody downloads a model that will not work; and the model's suggestions are always a preview the person edits, never applied by themselves.
9. **Scheduled safe clean.** A weekly run of only the always-safe set (temporary files), with a notification that says what it cleared. Off by default; never runs anything that needs a review.
10. **Storage report.** A shareable summary page of the disk: biggest folders, what grew, what could be reclaimed. Read-only.
11. **Similar photos.** Group near-identical pictures (resized, bursts) for review and Quarantine. Exact duplicates stay in the core. Spec (from outside study): compare a difference hash of the picture's edges, its colours and its aspect ratio, so resized and re-encoded copies match; show a score as a hint only, with both previews side by side, since the larger file can be the worse edit; JPEG, PNG, GIF (first frame), WebP, BMP, TIFF; consider at most 50,000 candidates and show at most 500 pairs; skip files over 64 MiB or 48 megapixels; limit comparisons inside large groups of near-uniform images; previews live in memory only.
12. **Storage watch.** Opt-in and quiet. Track chosen folders and drives: a growth alert when a folder grows past a limit the person sets ("Downloads grew 6 GB since Monday"), and a forecast of when a drive will be full (7, 30 or 90 days ahead, shown only after scans on at least four different days, and labelled an estimate). Scheduled scans run only when idle and plugged in, use one worker, never ask for administrator access, and are off by default; alerts and notifications are off until switched on. History stays local and says it holds paths. Builds on "What grew" and "Drive health over time"; the compare-two-dates view lives here. Read-only.
13. **City view** (maybe, last; the owner decides when the rest is done). An optional 3D view of Disk Map where a folder's size is a building's height, and a live mode that watches a folder grow while something downloads and replays it afterwards. Tried and liked by the owner in another disk tool (2026-12-24). It would be a separate component that is downloaded, never part of the core, because it needs a GPU renderer and the core is deliberately software-drawn (fast start, small memory, 0 % idle CPU); the treemap and the simple-mode list stay the defaults, and it is weaker for screen readers, so it is never the only way to see the same numbers. Roughly weeks, not days (unscoped). Most of its value without 3D (live growth, what changed) is already in Storage watch.

**More module candidates (for step 5), ranked by how many people would use them.** Chosen for real use; each reclaims space or removes a chore, and is reversible.
- **App caches.** A curated list of cache folders for popular apps (Discord, Spotify, Steam shader and download caches, Teams, Adobe, game launchers) with sizes and tick boxes. Caches rebuild, and removals go through the safety net.
- **Compress games and big folders** with Windows' built-in compression: typically 20 to 50 percent saved, nothing deleted, undoable; careful with folders in use.
- **OneDrive "free up space".** Make synced files online-only; reversible, since the files stay in the cloud.
- **Windows space hogs.** Hibernation file, pagefile, reserved storage, restore points, shadow copies, Windows.old: what each is in plain words, and a safe action where one exists. Merges with the restore-points module.
- **Uninstall watcher.** Opt-in and tray-based: when a program is removed by Windows or another tool, say "leftovers from X, 400 MB, review?".
- **Secure wipe before selling a drive:** shred files (core) plus wiping a drive's free space.
- **Duplicate photos and videos** with thumbnails and a "keep the best" suggestion.
- **"Free up space now" on the Dashboard** is core, not a module: one click runs the always-safe set and shows what it freed.

Demand check before building any of these: ask in a few storage and gaming communities, or put a "what would you want?" question on the 4.0 page.

**Kept out, even as modules:** speed boosters, registry cleaners and Windows tweaks (they do not make a PC faster and are what antivirus flags; the Fresh PC setup module of 2026-12-26 is the one exception), anything that ends processes or edits services without a review, a downloader of our own, and moving a program to another drive.

**Honest costs.** Each module is roughly one to a few working days on top of the port (the platform about three; the shortcut, browser, update and report modules one to three each; the installer about four; the rules organizer about five; the local model a week or more because of the inference library, build size and testing). They are estimates. The release waits for the port and the modules chosen for 4.0; the owner decides where the cut line falls.

## Small safety additions

- A "never touch" folder list: nothing inside is offered by any cleaner, duplicate finder or Disk Map action.
- A restore preview before Undo from Quarantine: what comes back, and a warning when something already exists at the old path.
- **Audit Quarantine against a known-good checklist** before it ships (do it as part of making Quarantine optional): files are copied and verified (a SHA-256 or equal check) before the original is removed, and the removal stops if the check or the free space fails; an interrupted write is found on the next start and either completed or cleaned up, never left half-way; a restore never overwrites something already at the old path; Quarantine still works and finds its files if the drive letter changes; a size limit the person can set, with expired items reclaimed only on a confirmed review; the space it uses is shown, and on the same drive the net gain of a clean can be zero or negative and the summary says so (extends the honest freed-space note above); and the plain statement that kept copies are not encrypted.
- **Reports and the crash log leave out identifying details** (computer name, user name, addresses, volume labels, and usernames inside paths), and say that app names and settings can still identify a PC, so the person reads before sharing.

## Decided against

- A general file organizer **in the core** (sorting frees no space and moves files the person did not pick). It exists only as an optional module with a preview and a journal, above.
- Moving a program or game to another drive (breaks launchers and registry paths).
- Tuning tools: memory, network, Windows tweaks (a different product).

Every item with new interface goes through the apple-design pass before it is built.
