# After the Rust port: what ships with 4.0, and what comes next

Decided 2026-12-20 with the owner, and revised the same day.

**Timing.** The Rust port comes first: every 3.x feature, exactly as 3.x (Phases 2c to 5 of the quality plan). Once 4.0 matches 3.x, the items below are built, and 4.0 is released with them. The owner's two weeks of daily use then covers the new parts too. Publishing is the owner's word.

**Shape.** Prune's core stays what it is: see your storage, find what uses it, remove software, reclaim junk. Everything new that is not core is an **optional module**: built in, off by default, switched on in Settings, which adds its tab to the rail. Nothing is downloaded by turning a module on, except a module that says plainly that it needs a download (the local model).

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

## First: hardening and trust (not features)

1. **Junction hardening for the elevated copy.** Turn on Windows' redirection-trust process policy at the start of the `--elevated` run, so it never follows a folder link made without admin rights. Closes the "junction ancestors" item in `native/perf/phase2b-review.md`. It cannot be undone within a process, so a leftover behind such a link fails with an error instead of being followed. Needs a UAC test run by the owner.
2. **Where the elevated exe lives.** Decide in Phase 6: install to Program Files so the elevated exe is not a per-user file, or keep the accepted limit and say so.
3. **Screen-reader support** (AccessKit), after the spike and the owner's decision.
4. **An updater people can trust** (Phase 6).

## Then: reclaim space, in this order

1. **What grew.** Compare Disk Map with the last snapshot and attribute growth to a program or folder. Reuses the scanner; no new risk.
2. **Developer and big-cache cleaners.** Stale build folders and package caches, WSL and Docker virtual disks that can be compacted, Windows.old and the component store, the hibernation file, shadow-copy size. First check which of these 3.x Deep Clean already covers. All go through Quarantine and Undo where a file is removed.
3. **Reclaim suggestions** inside Deep Clean and Disk Map: installers in Downloads for programs already installed, old large downloads, exact duplicates (Phase 4). Reviewed by the person, never started selected.
4. **Cloud-file awareness.** Mark placeholder files (OneDrive and similar) that take no space on disk, and never offer to delete what would only remove a synced copy. Required before any new deleter.
5. **Drive health over time.** Free-space trend and a quiet tray alert when a drive crosses a threshold (builds on Phase 5 drive health).

## Smarter existing screens

Added 2026-12-20, approved by the owner. These make Applications smarter instead of adding a screen.

1. **Unused programs.** Flag programs not opened in months ("Unused for 8 months, 2.1 GB") with a path into the normal uninstall review. Windows keeps last-run traces, so no new permissions.
2. **Size with data.** A column for a program's real footprint: install folder plus its data in AppData and ProgramData. Reuses the folder-size scanner.
3. **Export my apps.** Save the installed list as a winget or Chocolatey script, to bring the apps back after a reinstall. Read-only.
4. **Portable mode.** A marker file next to the exe keeps settings, history and Quarantine beside it instead of in AppData.

## Make it yours

Added 2026-12-20, approved by the owner. Settings that change colors, what is shown and the order of things, never how a screen is built. Each is saved in settings and tested in every theme and at the small and default window sizes.

1. **Accent color.** A short fixed list (the teal stays the default) on top of Dark, Light and follow-Windows.
2. **Hide and reorder the rail tabs.** Dashboard and Settings cannot be hidden. The Ctrl+number shortcuts follow the order chosen.
3. **Start screen.** Open on any screen, not only Dashboard.
4. **Density.** Compact or Comfortable row height in the tables.

Open question for the owner: a few presets for how the bars look (rail always expanded or collapsed until hovered, rail on the left or right), chosen from a short list and tested as a set, not free-form.

## Optional modules

Added 2026-12-20, approved by the owner. A module is its own code unit with its own tests, a declared list of what it touches (files, registry, services, network) and a risk label. Anything that changes the machine goes through Quarantine and Undo, or an explicit review of every item first. Each module gets the core's quality: 40 languages, tests, and the apple-design pass.

**The platform (built first, once).** A Modules page in Settings with one switch per module; turning one on adds its tab to the rail and turning it off removes the tab and stops its background work. It shares the machinery of hide/reorder tabs and the start screen.

**The modules, in the order they are built:**

1. **Broken shortcuts.** Find shortcuts whose target is gone; fix, remove or ignore each after review. Storage-adjacent tidying. The shortcut reader already exists (`programs/find.rs`).
2. **Browser data.** Caches and cookies per browser, with review and Undo. Prune never starts a browser.
3. **Installer (winget).** Reinstall the apps from "Export my apps", or pick from winget. Prune never downloads or runs an installer itself: it calls winget, shows publisher, version and source for every item, and the person ticks what to install.
4. **Updates.** Show which installed programs have a newer version (read-only winget upgrade list), and update the ticked ones through winget. Pairs with the installer.
5. **Games shelf.** Every game from Steam and the other launchers in one list: size, last played, and an Uninstall button that opens the normal review. Read-only until the person acts. Prune already reads the Steam library.
6. **Restore points and shadow copies.** Show how much space System Restore and shadow copies take, list the points, and delete the ones the person chooses.
7. **Organizer, rules first.** Sort a chosen folder (Downloads by default) by extension, date and name patterns. Every move is previewed; protected, cloud-synced and system folders are excluded; nothing is overwritten or deleted. Every move is written to a journal, so one click puts the whole batch back (a new journal, not Quarantine).
8. **Organizer, local model.** An optional local model for the files the rules cannot place, such as `invoice_final2.pdf`. The model reads file names, extensions, dates and the folder only, never contents. It can only answer "put file X in folder Y" from a folder list the person approved; the code checks each line and drops anything else, so it cannot delete, rename, overwrite or leave the chosen root. The model is the one download: shown with its size, a free-disk check before it starts, and removed when the module is turned off. This module may ship after 4.0 if it would hold the release back.
9. **Scheduled safe clean.** A weekly run of only the always-safe set (temporary files), with a notification that says what it cleared. Off by default; never runs anything that needs a review.
10. **Storage report.** A shareable summary page of the disk: biggest folders, what grew, what could be reclaimed. Read-only.
11. **Similar photos.** Group near-identical pictures (resized, bursts) for review and Quarantine. Exact duplicates stay in the core.

**Kept out, even as modules:** speed boosters, registry cleaners and Windows tweaks (they do not make a PC faster and are what antivirus flags), anything that ends processes or edits services without a review, a downloader of our own, and moving a program to another drive.

**Honest costs.** Each module is roughly one to a few working days on top of the port (the platform about three; the shortcut, browser, update and report modules one to three each; the installer about four; the rules organizer about five; the local model a week or more because of the inference library, build size and testing). They are estimates. The release waits for the port and the modules chosen for 4.0; the owner decides where the cut line falls.

## Small safety additions

- A "never touch" folder list: nothing inside is offered by any cleaner, duplicate finder or Disk Map action.
- A restore preview before Undo from Quarantine: what comes back, and a warning when something already exists at the old path.

## Decided against

- A general file organizer **in the core** (sorting frees no space and moves files the person did not pick). It exists only as an optional module with a preview and a journal, above.
- Moving a program or game to another drive (breaks launchers and registry paths).
- Tuning tools: memory, network, Windows tweaks (a different product).

Every item with new interface goes through the apple-design pass before it is built.
