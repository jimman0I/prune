<div align="center">

<img src="frontend/public/logo.png" alt="" width="64" height="64" />

# Prune

**Find out where your disk space went, and get it back.**<br/>
An uninstaller, disk map, cleaner and drive-health check for Windows 10 and 11. Free, open source, nothing sent anywhere.

[![Latest release](https://img.shields.io/github/v/release/jimman0I/prune?color=0ea5e9&label=release)](https://github.com/jimman0I/prune/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jimman0I/prune/total?color=22c55e)](https://github.com/jimman0I/prune/releases)
[![Join the Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/tFr63z6Ccy)
[![Build](https://github.com/jimman0I/prune/actions/workflows/build.yml/badge.svg?branch=master)](https://github.com/jimman0I/prune/actions/workflows/build.yml)
[![License](https://img.shields.io/badge/license-MIT-eab308)](LICENSE)
[![Buy me a coffee](https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?logo=buymeacoffee&logoColor=000000)](https://buymeacoffee.com/Jimmanol)

[Download](https://github.com/jimman0I/prune/releases/latest) · [Quick start](#quick-start) · [Report a bug](https://github.com/jimman0I/prune/issues/new)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/dashboard-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/dashboard-light.png" />
  <img src="docs/screenshots/dashboard-dark.png" alt="Prune's dashboard: a bar splitting the drive into installed programs, everything else and free space, the five largest programs, and a row for drive health, junk files and programs left behind" width="880" />
</picture>

</div>

## What it does

Prune puts the jobs you'd otherwise need several tools for in one window:

- **Applications.** Every installed program, including Store apps, Chocolatey packages, browser extensions and folders nothing registered claims. Runs the program's own uninstaller, then scans for the files, registry keys and scheduled tasks it left behind.
- **Disk Map.** A treemap of a whole drive, read straight from the NTFS file table, with the largest files, size on disk, search, export, and saved scans to compare later.
- **Deep Clean.** 142 cleaner rules in 48 categories (browsers, Windows caches, apps), each showing the space it would really free on your PC. Rules for software you don't have are hidden.
- **Drive health.** Real SMART data from the drive: wear, power-on hours and errors.
- **Startup, Duplicates, Quarantine.** Turn off what runs at sign-in, find duplicate files, and undo removals.

- **More when you want it.** Twelve optional tabs stay out of the way until you switch them on under **More features**: an Organizer that sorts loose files (Dropbox folders too), an app installer and app updates through winget, Fresh PC setup, restore points, scheduled cleaning, a storage report, similar photos and more.
- **Make it yours.** Pick the accent colour and the app icon, reorder or switch off tabs, and edit the layout of the Dashboard and the Disk Map.

It's in 40 languages.

<a id="what-sets-prune-apart"></a>

## What's different about it

- **Install with monitoring.** Install a program through Prune and it records what the installer changed, so a later uninstall removes exactly that.
- **One undo for a whole uninstall.** Leftover files, registry keys and scheduled tasks go to Quarantine together and come back together. Nothing is deleted outright unless you choose that in Settings.
- **Careful by default.** Leftovers start unticked, results are graded *certain / likely / possible*, and Windows, Microsoft components and other programs' folders are never offered.
- **Honest numbers.** Sizes are measured on your disk, not estimated. When Prune can't measure something it says why instead of showing `0 B`.
- **Batch uninstalls without clicking through wizards.** It uses the vendor's silent option where one exists; otherwise it can answer the wizard for you, and hands it back when a question is really yours.

<a id="before-and-after"></a>

## Before and after: uninstalling Firefox

Firefox 162.0 in a clean Windows Sandbox: installed, opened on one web page for less than a minute, then uninstalled with Prune 4.0.1.

| | Files | Size | Registry keys |
|---|---:|---:|---:|
| Installed and used | 543 | 891.3 MB | 90 |
| After Firefox's own uninstaller | 367 | 154.3 MB | 14 |
| After Prune removed the leftovers | 0 | 0 MB | 0 |
| After pressing Restore in Quarantine | 367 | 154.3 MB | 14 |

<img src="docs/screenshots/firefox-leftovers-dark.png" alt="Prune's summary after uninstalling Firefox: 372 items quarantined, 154.3 MB freed, 367 files, 4 registry keys and 1 value" width="880" />

- **How it was counted.** A separate script, not Prune, listed every file and registry key with Mozilla or Firefox in its path at each step. System Restore is off in the Sandbox, so the summary says no restore point was created.
- **What was ticked.** All nine leftovers Prune found. Most of the space is the Firefox profile, with its bookmarks, saved passwords and cache, so Prune grades it *possible* and leaves it unticked. Keep it if you plan to reinstall Firefox.
- **Not every program leaves this much.** In the same test Notepad++ 8.9.9.1 left no files and three registry keys, and Prune removed one of them. VLC 3.0.24 left two small settings files and five registry keys. Prune removed the files and missed the keys.

## Screens

Drawn by Prune itself, with example programs and files.

<table>
<tr>
<td colspan="2"><img src="docs/screenshots/disk-map-dark.png" alt="The Disk Map on drive C: with Size, Allocated and Modified columns, a search box, export buttons, and a breakdown by file type under the folder list" /></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/applications-dark.png" alt="The Applications screen: installed programs with measured sizes, types, install dates and publishers, with Hunter, Install with monitoring, Forced uninstall and Quarantine buttons above the list" /></td>
<td width="50%"><img src="docs/screenshots/deep-clean-dark.png" alt="Deep Clean after a scan: measured sizes per rule, and a Loses data badge on rules that sign you out or clear history" /></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/startup-dark.png" alt="The Startup screen: sign-in entries grouped by where they live, showing which are enabled and which are running" /></td>
<td width="50%"><img src="docs/screenshots/dashboard-light.png" alt="The dashboard in the light theme" /></td>
</tr>
</table>

<a id="quick-start"></a>

## Quick start

1. Download `Prune-Setup-<version>.exe` from the [latest release](https://github.com/jimman0I/prune/releases/latest).
2. Run it. Windows will show a SmartScreen warning because Prune isn't code-signed: click **More info**, then **Run anyway**. (Why, and how to check the file, is below.)
3. Open Prune and pick a program under **Applications**, or start with **Disk Map**.

The `-win.zip` on the same page is the same app without an installer. The first time Prune starts it asks whether to update itself. The switch in that window is already on, so turn it off there if you don't want that. You can change it later in Settings.

Prune has no telemetry, so I only know how it's used if you say. [Tell me what you use it for](https://github.com/jimman0I/prune/discussions/17), or what made you stop. One line is enough.

<details>
<summary><b>Checking the download</b></summary>

<br/>

Every release lists the SHA-256 of its files in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\Prune-Setup-*.exe -Algorithm SHA256
```

`Get-FileHash` prints uppercase and the file lowercase; it's the same hash.

A checksum only proves the file arrived intact. To check who built it: releases are built by GitHub Actions, and each file carries an attestation saying which commit and workflow produced it. With the [GitHub CLI](https://cli.github.com/):

```powershell
gh attestation verify .\Prune-Setup-<version>.exe --repo jimman0I/prune
```

It isn't a code signature, so SmartScreen still warns, but it shows the file came from this repository's public source. Releases before 2.4.1 have no attestation. If you'd rather not run an unsigned binary, [build it yourself](#build-it-yourself).

</details>

## Privacy

No telemetry, crash reports or analytics. Prune is one program on your PC: it runs no service and listens on no port.

Prune goes online for two things, and only if you ask. The first is the update check. Prune asks about it the first time it starts, with the switch already on, and nothing is sent before you answer. While the check is on, Prune asks `api.github.com` once a day whether there's a newer release, sending nothing but a User-Agent. The installer comes from the GitHub release, when you click the update button or by itself if you left automatic updates on. The second is the Organizer's optional local model, downloaded from huggingface.co when you press its download button; it then runs on your PC and nothing about your files is sent. The only code that reaches the internet is [`updates.rs`](native/crates/prune-core/src/updates.rs), [`update_install.rs`](native/crates/prune-core/src/update_install.rs) and [`local_model.rs`](native/crates/prune-core/src/local_model.rs), through [`http.rs`](native/crates/prune-core/src/http.rs). The optional Installer and App updates tabs run Windows' own winget, which goes online itself. [PRIVACY.md](PRIVACY.md) lists what Prune keeps on your PC and where.

## How it's built

A native Windows app in Rust, in [`native/`](native/): one crate for the engine, one for the window (drawn with [iced](https://iced.rs), no browser engine) and one for the command line. Over 2,700 automated tests run on every push. Prune is built with heavy use of AI coding tools; the tests, the undo-first design and the attested public builds are how you can check it rather than trust it. [native/perf](native/perf/README.md) has the startup, memory and idle measurements and how they are taken.

`backend/`, `frontend/` and `electron/` are Prune 3, which 4.0 was written from. Two parts of it are still in use: the cleaner rules (`backend/src/data/cleaners.json`) and the installer's pages and languages (`electron/`).

<a id="build-it-yourself"></a>

## Build it yourself

Needs [Rust](https://rustup.rs) (the version in `native/rust-toolchain.toml`, fetched by itself) and the Visual Studio C++ build tools.

```bash
cd native
cargo run --release -p prune-app     # the app
cargo test --workspace               # the tests
```

The installer also needs Node.js 24, for the tool that packs it: `cd electron && npm ci`, then `node native/installer/build.mjs` from the repository's root. It writes the installer, the zip and `SHA256SUMS.txt` to `native/target/installer/dist/`. [RELEASING.md](RELEASING.md) has the release checklist.

## Known limitations

- Windows only.
- Removing a Store app can't be undone from Quarantine; reinstalling from the Store is the way back. Prune says so before you confirm.
- Leftover scanning matches by name and publisher. For an exact list, install the program with monitoring.
- Programs whose installer Prune can't identify run their own uninstall wizard. A wrong silent flag is worse than a visible dialog. Game launchers always show their own.
- Overwriting files before deleting them isn't reliable on SSDs. Prune says so where you turn it on.
- **Delete permanently**, if you choose it in Settings, can't be undone. It's off by default, and Windows, drive roots, Program Files and your profile's own folders are refused regardless.
- Prune isn't code-signed, so SmartScreen warns the first time you run it (see below).

## Code signing policy

Releases aren't code-signed for now. The free program for open source projects, [SignPath Foundation](https://signpath.org), asks for a better-known project first, so Prune will apply again later. Until then you can [check the download](#quick-start) yourself: every file has a SHA-256 and a record of the commit it was built from.

- Committers and reviewers: [contributors](https://github.com/jimman0I/prune/graphs/contributors)
- Approvers: [jimman0I](https://github.com/jimman0I)
- Privacy: see [PRIVACY.md](PRIVACY.md). Prune does not transfer information to other networked systems unless the user or the person installing or operating it specifically asks it to.

## More

- [CHANGELOG.md](CHANGELOG.md): what changed in each release
- [CONTRIBUTING.md](CONTRIBUTING.md): working on the code, especially the parts that delete things
- [SECURITY.md](SECURITY.md): reporting a vulnerability privately
- Found a bug? Use **Report a bug** in Prune or [open an issue](https://github.com/jimman0I/prune/issues/new). New cleaner rules live in `backend/src/data/cleaners.json`.

## Support

Prune is free and stays free. If it saved you some space or some time, you can [buy me a coffee](https://buymeacoffee.com/Jimmanol).

## License

MIT, see [LICENSE](LICENSE). It comes with no warranty, which matters for a program whose job is deleting things.
