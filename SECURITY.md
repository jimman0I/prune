# Security

Prune uninstalls programs, deletes files, writes to the registry and asks
Windows for administrator rights. A bug in it costs more than a bug in
most desktop apps, so this page says where to send one and what is worth
sending.

## Reporting a vulnerability

**Use GitHub's private reporting**, not a public issue:
[Report a vulnerability](https://github.com/jimman0I/prune/security/advisories/new).
That opens a private thread visible only to you and the maintainer, so
nothing is disclosed while it is still exploitable.

If private reporting is unavailable to you for any reason, open a public
issue saying only that you have found a security problem and asking for a
private channel. Do not include the details.

Please include, if you have them:

- What an attacker gains — read a file they could not read, delete one
  they could not delete, run code, get administrator.
- Whether it needs the attacker to already be running code on the machine
  as that user. If it does, say so; it changes the severity a great deal
  (see below).
- The steps, and the Prune version from Settings.

### What to expect

Prune is written by one person. There is no security team and no
on-call rotation, so an honest answer rather than a flattering one: expect
a first reply within about a week. If a report is valid and I can fix it,
a release follows as soon as it is ready and the advisory is published
with it. If I cannot fix it, or decide not to, I will say which and why
rather than leaving the thread to go quiet.

Credit in the advisory and the changelog if you want it, and not if you
do not.

## Supported versions

The latest release only. Prune is a single-developer project with no
long-term support branches; a fix ships in the next version, and older
ones are not patched.

## What is in scope

These are the parts where a bug does real damage. All of them are things
Prune does on purpose, so the vulnerability would be in the guard rather
than in the capability.

- **The updater.** It downloads an installer and runs it. The version comes
  from GitHub's API; the installer's name, which must be exactly Prune's own,
  and its SHA-512 come from the release's `latest.yml`, over HTTPS. The file
  is checked and started through one handle that keeps anyone else from
  changing it in between. Anything that gets another file run is in scope.
- **Path handling in the cleaner and the quarantine.** Deep Clean and the
  leftover sweep both delete by rule, and every deletion is guarded by an
  exclusion list that no rule may override (`clean/guards.rs` in `prune-core`). A path
  that escapes those guards, or a quarantine restore that writes outside
  the directory it was captured from, is in scope.
- **Command construction.** Uninstalling runs the program's own
  registered uninstall command — or the quiet variant the vendor published
  beside it — and several features shell out to `powershell.exe` and
  `reg.exe`. An injection that turns registry-derived or user-supplied text
  into an extra command is in scope.
- **Store app removal.** A package name is interpolated into a
  `Remove-AppxPackage` script after being checked against a strict
  character class, and packages Windows marks `NonRemovable` are refused
  before the command is built. Anything that gets a crafted name past that
  check, or removes a package Windows protects, is in scope.
- **Elevation.** Some operations raise a UAC prompt. Anything that gets
  more done under that elevation than the prompt described, or that
  elevates without one, is in scope.
- **Quarantine integrity.** Removed files are moved and registry keys
  exported so a bad match can be undone. Anything that makes a restore
  write the wrong thing, or to the wrong place, is in scope.

## What is out of scope

Not because these do not matter, but because they are known, deliberate,
or not something a report can change:

- **The unsigned installer and the SmartScreen warning.** Prune ships
  without a code-signing certificate, on purpose, and the README explains
  what that warning means and how to verify the download instead. This is
  a documented limitation, not a finding.
- **Anything that assumes the attacker already runs code as that user.**
  If they do, they can delete the same files Prune can, without Prune. A
  report needs to show a gain over what the attacker already has.
- **Antivirus flagging the binary.** Expected for an unsigned program that
  deletes files in bulk and spawns PowerShell. Tell me anyway — it is
  useful — but as an issue, not a vulnerability.
- **Dependency advisories with no path to exploitation here.** A CVE in a
  package is a starting point, not a finding. Say how it is reached
  through Prune.
- **Findings from automated scanners, pasted unread.** Anything that
  cannot say what an attacker gains will be closed.

## What Prune does not do

Stated because it removes a whole category of question, and because it is
verifiable rather than a promise: **nothing leaves the machine before you
have answered whether Prune may check for updates.** There is no telemetry, no
crash reporting and no analytics.

Prune listens on no port and has no service. The main exception to its silence
is **Settings → Check for updates**. The installer asks about it with the box
unticked, and Prune asks the first time it starts, with the switch for automatic
updates already on. When the check is on, Prune asks
`https://api.github.com/repos/jimman0I/prune/releases/latest` at most once
a day, sending a User-Agent and nothing else. The link it opens is built
from the checked version number, never taken from GitHub's reply.

Installing an update is a separate step, and it is the user's. When the
check has found a newer release, a button appears at the bottom of the side
bar; only clicking it — or having **Install updates automatically** on, which is
the switch in that first question — makes Prune download the installer from that GitHub
release, check it against the SHA-512 in the release's `latest.yml`, and run
it. Where the update comes from is fixed in the build, and any version other
than the one shown is refused.

What that trusts, plainly: the GitHub release. Prune is unsigned, so
nothing checks who built the new installer — the SHA-512 proves the file
matches `latest.yml`, and both come from the same release. That is the same
trust as downloading it from the release page by hand. Every file on a
release carries a build attestation you can check yourself; see the README.

Grep for it: `native/crates/prune-core/src/http.rs` is the only code that opens
a connection. Three files call it: `updates.rs` (the check) and
`update_install.rs` (the download), which do nothing while the update check is
off, and `local_model.rs`, which downloads the Organizer's optional model when
its download button is pressed. The Installer and App updates tabs run
Windows' own winget, which goes online itself.
