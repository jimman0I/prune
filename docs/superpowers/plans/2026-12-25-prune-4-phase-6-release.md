# Prune 4.0, Phase 6: ready to upload

Goal: an installer that replaces an installed 3.x in place, is built the same way by GitHub Actions, and has been installed, updated and removed for real. Pushing, tagging and publishing are the owner's.

- [x] 1. The programs carry an icon, a version block and a manifest (`tools/resource.rs`), and need no C++ runtime installed (`.cargo/config.toml`).
- [x] 2. `native/installer/build.mjs`: the folder, 3.x's installer around it, the notices of what is built in, `latest.yml`, the blockmap, `SHA256SUMS.txt`; under 25 MB.
- [x] 3. The upgrade, for real: 3.x installed, then 4.0 over it. The Electron files go, the settings, Quarantine and scheduled clean stay, the uninstall entry says 4.0.0, `--updated /S --force-run` works, uninstalling 4.0 leaves nothing but `%APPDATA%\Prune`.
- [x] 4. A PC without the C++ runtime starts it (Windows Sandbox is one).
- [x] 5. What only an installed copy shows: a notification, the tray, the File Explorer menu, the fast disk scan as administrator.
- [x] 6. The performance gate: first window under 300 ms, under 60 MB idle on the Dashboard, 0 % processor idle, against `baseline-3.2.1.json`.
- [x] 7. GitHub Actions builds 4.0; README, PRIVACY, SECURITY, CONTRIBUTING, RELEASING, CHANGELOG and the screenshots say what is true of 4.0.
- [x] 8. The outgoing commits: every author and committer is the owner, no trailer, no competitor named.

## How it was checked (2026-12-25)

In Windows Sandbox (Windows 11, no C++ runtime, no network), with the installer as built:

- 4.0 by itself: installs, opens, removes itself.
- 3.2.2 in use (settings, a Quarantine batch, a scheduled clean, the File Explorer entries, starting with Windows), then 4.0 over it with `--updated /S --force-run` while 3.x ran: the Electron files went, `settings.json` was the same byte for byte, the batch was put back from 4.0, the scheduled task ran and ended with 0, and removing 4.0 left no entry, key, task or shortcut.
- 3.2.2 for all users in a folder of its own, then 4.0 over it: same folder, same scope. The same install by hand kept the language and the update check picked in it.
- The fast scan as administrator, both File Explorer entries, the tray (tooltip, all three commands, a click), the low-disk notification and a click on it.

Found that way and fixed: the first notification ever was refused, because Windows answers "Element not found" for a program that has never shown one; the tray tooltip kept its first reading; an install for everyone neither closed a running Prune when removed nor kept the language and update choice.

Not checked: a download and update from GitHub by 4.0 itself, which needs a published release; drive wear on real hardware as administrator; Narrator, by ear.
