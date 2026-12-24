# Prune 4.0, Phase 5: the rest

**Goal:** every screen, setting and entry point of 3.x that Phases 1 to 4 did not cover, in Rust.

**Architecture:** as before. `prune-core` reads and changes Windows and has no opinions about pixels;
`prune-app` has one folder per screen (`state.rs` decides, `effects.rs` does, `page.rs` draws, `access.rs`
speaks, `fixture.rs` is what the pictures and tests show). 3.x is the specification. Work that needs an
administrator is a typed request to a second, elevated Prune, never a script.

**Rules:** no new features; no new network traffic; formats 3.2+ can still read; no test touches the real
registry outside a throwaway key, a real service, a real task, or raises a Windows prompt.

| Task | 3.x | 4.0 |
|---|---|---|
| 1 Startup engine | `startupItems/Actions/Toggle/SystemToggle/Approved/Details/Icons.js` | `prune-core/src/startup/` |
| 2 Startup screen | `StartupItems.jsx`, `AddStartupDialog.jsx`, `startupListTools.js` | `prune-app/src/startup/` |
| 3 Drives and Windows tools | `diskHealth.js`, `nvmeSmart.js`, `windowsTools.js`, `lowDisk*.js` | `prune-core/src/{health,windows_tools,low_disk}` |
| 4 Dashboard | `Dashboard.jsx` and its cards, dialogs | `prune-app/src/dashboard/` |
| 5 Quarantine and backups | `QuarantineManager.jsx`, `BackupManager.jsx`, `HistoryView.jsx` | `prune-app/src/quarantine/` |
| 6 Settings | `SettingsPage.jsx` and its panels | `prune-app/src/settings/` |
| 7 What's new, Report a bug | `WhatsNewDialog.jsx`, `BugReportModal.jsx`, `bugReport.js` | dialogs |
| 8 Windows entry points | `explorerMenu.js`, `startWithWindows.js`, `runAsAdmin.js`, `openRequests.js` | `prune-core/src/integration/` |
| 9 Command line | `backend/cli` | `prune-cli` |

- [x] 1. Startup engine
- [x] 2. Startup screen
- [x] 3. Drives, Windows tools, low disk
- [x] 4. Dashboard
- [x] 5. Quarantine, backups, history
- [x] 6. Settings
- [x] 7. What's new, Report a bug
- [x] 8. Windows entry points
- [ ] 9. Command line
- [ ] 10. Every message reviewed in 40 languages; pictures against 3.x; the gate
