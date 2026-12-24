# Prune 4.0, Phase 6: ready to upload

Goal: an installer that replaces an installed 3.x in place, is built the same way by GitHub Actions, and has been installed, updated and removed for real. Pushing, tagging and publishing are the owner's.

- [ ] 1. The programs carry an icon, a version block and a manifest (`tools/resource.rs`), and need no C++ runtime installed (`.cargo/config.toml`).
- [ ] 2. `native/installer/build.mjs`: the folder, 3.x's installer around it, the notices of what is built in, `latest.yml`, the blockmap, `SHA256SUMS.txt`; under 25 MB.
- [ ] 3. The upgrade, for real: 3.x installed, then 4.0 over it. The Electron files go, the settings, Quarantine and scheduled clean stay, the uninstall entry says 4.0.0, `--updated /S --force-run` works, uninstalling 4.0 leaves nothing but `%APPDATA%\Prune`.
- [ ] 4. A PC without the C++ runtime starts it (Windows Sandbox is one).
- [ ] 5. What only an installed copy shows: a notification, the tray, the File Explorer menu, the fast disk scan as administrator.
- [ ] 6. The performance gate: first window under 300 ms, under 60 MB idle on the Dashboard, 0 % processor idle, against `baseline-3.2.1.json`.
- [ ] 7. GitHub Actions builds 4.0; README, PRIVACY, SECURITY, CONTRIBUTING, RELEASING, CHANGELOG and the screenshots say what is true of 4.0.
- [ ] 8. The outgoing commits: every author and committer is the owner, no trailer, no competitor named.
