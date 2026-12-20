# After 4.0: what comes next

Decided 2026-12-20 with the owner. Nothing here starts until 4.0 matches 3.x and the owner has used it for two weeks. Prune stays about storage: see it, find what uses it, remove software, reclaim junk. Anything that does not free space or protect the person's files is out.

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

## Small safety additions

- A "never touch" folder list: nothing inside is offered by any cleaner, duplicate finder or Disk Map action.
- A restore preview before Undo from Quarantine: what comes back, and a warning when something already exists at the old path.

## Decided against

- A general file organizer (sorting into folders frees no space and moves files the person did not pick).
- Moving a program or game to another drive (breaks launchers and registry paths).
- Tuning tools: memory, network, Windows tweaks (a different product).

Every item with new interface goes through the apple-design pass before it is built.
