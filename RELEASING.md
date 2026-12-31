# Releasing

The build itself is [native/installer/build.mjs](native/installer/build.mjs).
This is the checklist around it — the steps that are easy to forget
because they happen once per release rather than once per build.

## Before the build

1. **Bump the version** in `native/Cargo.toml` (`[workspace.package]`), then
   run `cargo build` in `native/` so `Cargo.lock` follows. Everything reads
   it from there: both programs' version blocks, Settings, the update check,
   the installer's name and `latest.yml`. The workflow refuses a tag that says
   another version. `electron/package.json` and `backend/package.json` stay at
   the last 3.x.
2. **Write the CHANGELOG entry.** The release notes are assembled from
   it, so anything not in the changelog is not in the notes.
3. **Run the tests**: `cargo test --workspace` in `native/`.
4. **`cargo deny check licenses` and `cargo deny check advisories`** in
   `native/`: what is linked into the programs is what ships.
   Also `node native/tools/check-app-ids.mjs`: winget renames and removes
   the ids in the Installer's list.
5. **Go through [the feature checklist](docs/FEATURE-CHECKLIST.md)** in a clean
   Windows Sandbox, on the build that will ship. The code tests do not press
   the buttons.

## The build

GitHub Actions builds the release, not this machine. Pushing a version
tag runs [.github/workflows/build.yml](.github/workflows/build.yml): every
suite on a Windows runner, the same script a local build uses, a
re-check of `SHA256SUMS.txt` against the files it names, an attestation
for the installer, the zip and `latest.yml`, and a **draft** release with
all five files attached: the installer and its `.blockmap`, the zip,
`SHA256SUMS.txt`, and `latest.yml`, which is what the in-app updater
reads.

```bash
git tag -a v<version> -m "Prune <version>"
git push origin v<version>
```

The point of building there is the attestation. Prune ships unsigned,
and a checksum only proves a download arrived intact — not who built it
or from what. An attestation is a signed record that this workflow, in
this repository, produced that exact file from a named commit, and anyone
can check it without trusting the person who uploaded it.

A local build still works, and is still the way to try one before
tagging:

```bash
(cd electron && npm ci)     # once
node native/installer/build.mjs
```

It produces the same five files in `native/target/installer/dist/`, which is cleared
first so it holds only what this build made. Nothing built locally has an
attestation, so a local build should not be what ships.

## Publishing

1. **Wait for the run to go green.** The draft appears under Releases
   only if the tests, the build and the checksum re-check all passed.
2. **Replace the draft's notes** with the CHANGELOG entry, then publish.
   The draft carries a placeholder so an unedited one is obvious.
3. **Check the release has all five files**: `Prune-Setup-<version>.exe`,
   its `.blockmap`, `Prune-<version>-win.zip`, `SHA256SUMS.txt` and
   `latest.yml`. `latest.yml` is not decoration: it is what every installed
   copy's update button reads, and without it no one on 2.5.0 or later is
   offered this release. It names the installer by its exact file name, so
   the name must reach the release unchanged — which is why it has no
   spaces for GitHub to turn into dots.
4. **Verify what was published**, from a fresh download rather than the
   run's own copy:

   ```bash
   gh release download v<version> --repo jimman0I/prune --dir verify
   gh attestation verify "verify/Prune-Setup-<version>.exe" --repo jimman0I/prune
   gh attestation verify "verify/Prune-<version>-win.zip" --repo jimman0I/prune
   gh attestation verify "verify/latest.yml" --repo jimman0I/prune
   ```

   All three should report a verified attestation from `build.yml`. If any
   does not, the file on the release is not the one the workflow built —
   take the release down before anyone downloads it, and before any
   installed copy offers it.

## Weeks before going public, not at the moment of it

- **Submit the installer to Microsoft for analysis** at
  <https://www.microsoft.com/en-us/wdsi/filesubmission>, as a software
  developer requesting a review. Prune is unsigned, deletes files in
  bulk, writes to the registry and spawns PowerShell — the exact
  behavioural profile heuristic antivirus flags. SmartScreen's warning is
  documented and expected; Defender quarantining the installer is a
  louder failure.

  **Do this first, and wait for the verdict before publishing.** The form
  takes a file, not a repository, so nothing about it requires the source
  to be public — and the turnaround is days. Submitting at the same moment
  the repository opens means the earliest downloads are exactly the ones
  that get quarantined, which is the worst possible first impression and
  entirely avoidable. An earlier draft of this file listed it under the
  section below; that was wrong.

## Once, when the repository first goes public

These genuinely cannot be done on a private repository, and are easy to
miss at the moment they become possible.

- ~~**Enable private vulnerability reporting.**~~ Done, the moment the
  repository went public. [SECURITY.md](SECURITY.md) sends people through
  it, so that link was dead until this was switched on.
- **Check that the repository has a license.** Without one, default
  copyright applies and nobody may legally use or redistribute the
  binaries being published.
- **Re-read the README's screenshots for anything personal**, on every
  release that adds one. Since 4.0 they are drawn from example data, so there
  is nothing of anyone's in them:
  `Prune --render-screens <dir> --theme dark --lang en --scale 1.5`, then
  `dashboard-found-default`, `disk-map-scanned-default`, `applications`,
  `deep-clean-scanned-default` and `startup-listed-default`, and the first one
  again with `--theme light`.
- ~~**Swap the static badges for live ones.**~~ Done. The release and
  licence badges read from the repository, and the hand-typed test-count
  badge became a live build badge once GitHub Actions existed: it goes red
  when either suite or the build fails on `master`, instead of quoting a
  number someone had to remember to change. The platform and telemetry
  badges stay static — they are claims rather than metrics.

## What is deliberately not part of this

- **Code signing.** Prune ships unsigned by choice. The README explains
  what that costs the user and how to verify a download instead.
- **Updates without consent.** Since 2.5.0 Prune installs its own
  updates, but only from the side-bar button or with **Install updates
  automatically** on, and only with the update check on. The first start asks
  about both, with the switch already on. What follows for releases: the tag must be a plain
  `vX.Y.Z` (anything else reads as "not a release Prune could read"); a
  draft or pre-release is never offered; and a published release reaches
  every installed copy with the check on within a day. There is no staged
  rollout and no way to take one back from people who already installed
  it, which is why step 4 of Publishing is verification, not a formality.
