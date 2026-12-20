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

## The real-PC check (2026-12-12): 7-Zip 22.01

4.0 uninstalled 7-Zip 22.01 (the old 32-bit copy, beside the 25.01 that stays)
on the real PC; the program's files and its Add/Remove entry went, and 25.01
was untouched. Two defects showed, both fixed. That first summary screenshot
shows one of them (the empty brackets) and is **not** evidence of the fixed
behaviour; it is not kept. The proof of the fix is a second run, 2026-12-12,
of a throwaway demo program (files, registry keys, a Run value, a scheduled
task) through the same 4.0 window, rebuilt with the fixes: no false "still
installed", and the restore-point line reads "(Windows would not let Prune make
one; it needs Prune to run as administrator)". The demo and everything it
touched were removed afterwards; that run's quarantine and history were
redirected to a temp folder, so the real ones are untouched.

**What this says about the method.** One real run found two defects that 196
rendered states did not. Rendering and reading 3.x's markup finds layout and
wording gaps; it cannot find what only happens when the real program runs
(a hand-off uninstaller, a Windows error with no message). Any future dialog
work needs a real run through the window as well, not renders alone.

1. **"Prune ran the uninstaller, but it is still installed" was wrong.** 7-Zip's
   uninstaller copies itself to a temp folder and exits at once; the entry goes
   seconds later. 4.0 asked the registry once, instantly. It now keeps asking
   for up to 15 s (`Settle`) before saying so, but only after an exit code of 0:
   a failure or a cancelled wizard leaves the entry for good, and waiting would
   hold the dialog (and each program of a batch) for 15 s for nothing. The wait
   is shared by the single and the batch uninstall. 3.x asks once as well, so it
   shows the same false alarm; it is not changed.
2. **"No system restore point was created ()"** with nothing in the brackets:
   WMI's access-denied has no system message, so the reason came back empty.
   It now says why, and any empty reason gets words.

The leftover scan listed `HKCU\Software\7-Zip` and `HKLM\Software\7-Zip` under
"Likely". Both hold the 25.01's install path, so they were left unticked and only
the one "Certain" item was removed, by hand: with the default setting nothing is
pre-ticked. With "preselect leftovers" on, Certain and Likely are both ticked
(3.x identical), which would take a shared vendor key like these; Quarantine
makes that undoable. (The first version of this note said the pre-ticked set was
right; the whole-branch review showed it was not: `phase2b-review.md`.)

## Still to do Windows Sandbox is not enabled on this PC, so the choice is a program
the owner is happy to lose, removed to Quarantine so Undo brings it back. The
engine itself has already run the whole path against a fake program on this
machine (`tests/uninstall_end_to_end.rs`).
