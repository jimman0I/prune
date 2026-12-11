# Phase 2b: the dialogs, as 4.0 draws them

`Prune.exe --render-screens <dir> [--theme dark|light] [--lang <code>]` now
draws, besides the eight screens, twenty dialog states over the Applications
screen. Each state is reached through the dialog's own `update` with made-up
answers (a scan result, a removal outcome), never by running anything:

uninstall confirm (normal, broken program, program running), uninstalling
with a wizard note, stalled with a handed-back wizard, still installed, ready
to scan, scanning, review (three tiers, a long path, a check that failed,
excluded and held-back notes), removing, done (Quarantine; Recycle Bin;
permanent with failures listed), batch (confirm, running, review, done), Store
removal, a feature's no-restore-point question, and the Undo toast.

Rendered 2026-12-11 for dark English, Greek, Arabic, Japanese and Thai, and
light English and Greek.

## What the first renders showed, and what was done

| Seen | Result |
|---|---|
| The review's scrollbar drew over the size column ("91.6 ME") | Fixed: the list has a lane of its own |
| Sentences ran past the panel instead of wrapping, in every language with long text | Fixed: the dialogs' text wraps (at a word, or between characters in Japanese); the table's labels still stay on one line |
| "Digitally signed by Valve Corp.." (two full stops) | The sample's signer name ended in a full stop; the sample changed. The catalog line is 3.x's |

## Known differences from 3.3.0, and why

1. **No backdrop blur behind the dialog panel or the scrim.** iced has none; 3.x
   blurs 2 px. The panel is drawn opaque over the page colour, as the rail
   already is (Phase 1's gap).
2. **Right-to-left languages do not mirror the dialogs.** In Arabic the page and
   its table are mirrored; a dialog's title, Close button and text blocks keep
   the left-to-right layout. 3.x mirrors the whole dialog. Needs the same
   direction handling the screens got in Phase 1: the rough-edge pass.
3. **The progress bar is a fixed bar** where 3.x animates one.
4. **The review's action bar sits under the scrolled list**, not over it. 3.x
   keeps it sticky above the rows with the panel colour behind it; here a long
   list ends at the bar instead of passing under it.
5. **The scan-depth pills do not move with the arrow keys**, and Tab does not
   reach a dialog's controls or a toast's buttons: the app's focus ring is still
   the rail's. Mouse use is complete. Keyboard-only use of the dialogs is the
   rough-edge pass.
6. **No slide-in on toasts** (iced has no layout animation).
7. **The Undo toast is offered only for a removal that went to Quarantine.** 3.x
   also said "moved to Quarantine" after a Recycle Bin or permanent removal,
   which was untrue. Deliberate.
8. **The batch review lists a registry value, and a task, as its own row.** 3.x
   folded every value of one key into one row, and every task of one folder
   (fixed in 3.x too, 1997bc4).

## Not done in this task

The plan also asks for each state beside a 3.3.0 screenshot of the same state,
taken with Playwright against 3.x's frontend on the same fixture data, as in
Phase 2a. Those pairs are **not made**, by decision (2026-12-12): the markup
and string comparison already found the gaps above, and the owner's own
side-by-side against 3.3.0 running is enough. What the method cannot see is a
purely visual difference: pixel spacing, colour, type weight inside a dialog.
Those are unchecked for the dialogs (the screens had pairs in 2a).

## The owner's check

Still to do: uninstall one real program with 4.0, and send a screenshot of the
summary. Windows Sandbox is not enabled on this PC, so the choice is a program
the owner is happy to lose, removed to Quarantine so Undo brings it back. The
engine itself has already run the whole path against a fake program on this
machine (`tests/uninstall_end_to_end.rs`).
