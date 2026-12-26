# The update screen

Asked for by the owner 2026-12-26 ("make the download update button better ... like a part of the app"); the sketched full screen was approved the same day. Part of 4.0.

## What it is

Pressing the side bar's update button opens a screen inside Prune instead of starting the download at once. The row stays; it is the way in.

- Title "Prune x.y.z", and the version installed.
- "What's new": the release notes GitHub already sends with the update check, shown as plain text (headings and bullets; no links followed, no HTML). English, as written.
- One main button: **Update now**; **Restart to update** once downloaded; **Try again** after a failure; **Open the download page** for a copy no installer put there.
- **Later** goes back to the screen the person was on.
- While downloading: a progress bar, and Prune stays usable. The installer runs silently and Prune opens again by itself.
- A failure is said on this screen, with Try again and Open the download page. The small box beside the side bar is gone.

## Approaches

- A full screen (chosen): room for notes and progress, like the rest of Prune.
- A card on the Dashboard: seen without pressing, but only on that screen, and it pushes the drive summary down.
- Restyling the row and the box: least work, but the thing the owner disliked stays.

## Unchanged

What is downloaded, how it is checked against its digest, and how the installer is started. "Install updates automatically" still downloads by itself and installs when Prune closes. No new network request.
