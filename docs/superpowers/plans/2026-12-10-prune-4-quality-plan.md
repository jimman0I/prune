# Prune 4.0: making the Rust app good

Written 2026-12-10, at the owner's request ("create a plan of how to make the app good on rust"; then "just dive in"). It sits above the phase roadmap (`2026-11-20-prune-4-roadmap.md`), which stays the order of features; this plan says what "good" means, how each part of it is checked, and where the work that is not a feature fits in.

**The call made here:** "good" means 4.0 does everything 3.3.0 does, looks like it, is clearly faster and lighter, never loses anything a 3.x user has, and has none of the rough edges 2a left. It does not mean new features: the spec's rule ("exactly as 3.x, no new features") stands. The owner can widen that later; every gate below still applies if they do.

## What "good" is, as checks

A release candidate is good when every line here passes. Each has an owner check or a test, never a feeling.

| # | Good means | Checked by |
|---|---|---|
| 1 | Every screen, dialog, setting, tray action, command-line command and Explorer verb 3.3.0 has | A parity list built from the README and CHANGELOG through 3.3.0, ticked per phase, each tick pointing at a test |
| 2 | Same answers as 3.x on the same PC | A live comparison per data-producing module, run against 3.x's own backend on this PC (2a: Applications; 2b: leftover scans; later: Deep Clean sizes, Disk Map totals, Duplicates, Startup, drive health) with 0 unexplained differences |
| 3 | Looks like 3.3.0 | Every screen and dialog state rendered to PNG (`--render-screens`) beside 3.3.0's capture of the same state, dark and light, five languages; a written list of every difference, each fixed or explained; the owner's screenshots of the real window |
| 4 | Faster and lighter | The spec's targets, measured on this PC by `native/perf`: first window under 300 ms; idle under 60 MB and 0 % CPU (Applications under 100 MB); installer under 25 MB; Applications ready at least 2x faster than 3.2 (2a: 1.9 s against 25.5 s); leftover and Deep Clean scans no slower than 3.2 |
| 5 | Nothing a 3.x user has is lost | Round-trip tests for every shared file: 4.0 reads what 3.x wrote, and 3.x reads (and restores) what 4.0 wrote: settings, Quarantine batches, registry and task backups, history, stats, traces, saved scans, folder sizes |
| 6 | Nothing is destroyed outside an undoable path | Every destructive call passes the same protections as 3.x, tested per destination; one end-to-end test per destructive feature on a fake program or fake files |
| 7 | It does not crash, and a failure says what failed | Worker threads catch panics and become an error state on screen (2a does this); a panic hook writes a crash log under `%LOCALAPPDATA%\Prune`; fuzz-style tests on every parser of a file 3.x or Windows writes |
| 8 | No rough edges | The fidelity gaps below are closed, or written up as accepted with the owner's agreement |
| 9 | Usable without a mouse | Keyboard parity with 3.x on every screen: Tab order, visible focus, Enter, Escape, arrow keys, shortcuts (checked by state tests and the owner) |
| 10 | Upgrades and rolls back cleanly | The 3.x to 4.0 update through 3.x's own updater, both install modes, and a rollback to 3.2, run in a clean Windows (Sandbox or VM) |

## Where it stands (2026-12-21)

| Phase | State |
|---|---|
| 1 Foundation (window, rail, tray, theme, i18n, render-to-PNG) | Done, CI green |
| 2a Applications list, read-only | Done: 134/84/18/33/5/13+6 rows equal to 3.x, 1.9 s against 25.5 s |
| 2b Removing a program | Done: the whole uninstall flow, checked end to end against a real program on this PC (same leftovers and same clean-up as another uninstaller) |
| 2c Hunter, install monitor, Forced uninstall tool, row menu, other accounts | Done 2026-12-21: also drag-a-file-to-find-its-program, restart as administrator, the right-click menu. Left for Phase 5 because they need that screen: Hunter's "disable startup" buttons |
| Rough-edge pass | Done 2026-12-21: measured text cuts, fading and sinking buttons, breathing skeleton; blur measured and closed (see the table below) |
| AccessKit spike | Built and checked through UI Automation 2026-12-24 (commit `fcea037`); waits for the owner's Narrator check and decision |
| 3 Deep Clean | Plan written 2026-12-24 (`2026-12-24-prune-4-phase-3-deep-clean.md`, 24 tasks); not started |
| 4 Disk Map + Duplicates, 5 the rest, 6 Ship | Not started |

## The rough edges, and how each is closed

Listed by 2a (its "fidelity gaps") and by Phase 1. Each fix lives in a shared widget, so every later screen gets it for free; that is why they come before Phase 3 (see the order below).

| Gap | Fix | Cost to watch | Check |
|---|---|---|---|
| Glass panels have no backdrop blur | **Measured and closed (2026-12-21): not built.** The only thing behind a panel is the aurora, a still, smooth field. A Gaussian as strong as 3.x's `blur(24px)` (and one half that) applied to the real rendered aurora changes no pixel by more than 2 of 255 (mean 0.25), which is the dither's own noise, so the blurred layer the plan proposed would be invisible. Panels keep their tint and border | None | The measurement itself: max channel difference 1 (12 px) and 2 (24 px) on a 900 x 550 patch |
| The nav rail glass is opaque | **Kept opaque on purpose.** Expanded, the rail floats over the table, so a true backdrop blur would be a blur of live text; iced 0.14 has no backdrop filter and the aurora-only layer above cannot supply one. An opaque rail is the readable stand-in for 3.x's blurred glass there, and it is where the two builds still differ. Revisit if iced gains a backdrop filter | None | Listed in the release notes' differences |
| Text is cut by an estimated width with "…" | **Done (2026-12-21).** `measure.rs` shapes the text with the renderer's own paragraph code and finds the longest start that still fits with its "…" by bisection; answers are cached by (text, size, font, width). Used by every table cell that 3.x `truncate`s | Measuring every row: cached; 9 tests against the real font engine | Applications screen rendered in English, Greek, Japanese, Thai, Arabic without a fault; the narrowest-window pass waits for the responsive pass |
| Buttons do not shrink when pressed | **Done for chips and ghost buttons (2026-12-21).** `soft.rs`: one button widget that owns hover/selected/press amounts, fades its fill, border and ink over 150 ms (3.x `transition-colors`), and sinks to 0.97 for 100 ms through the renderer's transformation. A frame is asked for only while a number moves; reduced motion lands every change at once. The other buttons move over to it screen by screen as they are rebuilt | A redraw only during a change: idle CPU measured 0.6 % of a core in the real window after clicking and hovering | 13 tests with real events and frames; rest pixels identical to before (0 differing) |
| Filter chips do not fade | **Done (2026-12-21)** by the same widget: the chosen chip's fill fades in and the old one's out | As above | A chosen chip is steady under the pointer and a press; the fade is tested |
| The loading skeleton is static (3.x breathes) | **Done (2026-12-21).** `breath.rs`: each bar breathes 0.55 to 1 over 1.8 s on 3.x's curve, rows staggered 45 ms (capped at the ninth), at 30 frames a second, and only while the skeleton is on screen; still under reduced motion | The bars ask for their own next frame, so nothing runs once the table arrives | Curve and cadence tested; the still frame is pixel-identical to before |
| Mono badge letter-spacing | Already gone: 3.3.0 dropped the tracked capitals and 4.0 took the same polish | None | A grep test that no tracked style is left |
| A clicked row hides its actions when the pointer leaves (2a difference 12) | Keep: the keyboard-focused row still shows them; written up as accepted | None | Listed in the release notes' differences |

## Screen readers: the one gap iced cannot close by itself

iced 0.14 exposes nothing to screen readers. The spec accepted that as a known regression, but it is the one place 4.0 would be worse than 3.x for some people, so it gets a real attempt before release rather than a footnote:

- **What to try:** AccessKit (MIT/Apache-2.0, the library other Rust toolkits use) has a Windows adapter that attaches to a window handle. Prune builds the accessibility tree from its own state (the program list, the dialog, the buttons), which it already holds in plain structs, rather than from iced's widgets. That is a parallel tree, kept in step on every `update`.
- **When:** a two-day spike on the Applications screen and the uninstall dialog after Phase 2c, with Narrator. If it works, every later screen adds its tree as it is built; if it cannot be made reliable, the regression is documented in the release notes and the README, and revisited when iced adds support.
- **Decision point:** the owner sees the spike with Narrator running and chooses.

### Spike result (2026-12-24)

**It works, and it is not a fragile hack.** AccessKit's Windows adapter attaches to Prune's window in the same `prepare` step that already runs before the window is first shown (the adapter requires that), and it coexists with Prune's own title-bar subclass. The tree is built from a plain snapshot of the app's state (`access.rs`), not from iced's widgets, so it does not depend on iced at all.

What a screen reader is given today: the window, the eight rail buttons (the open one marked selected), and on Applications the heading, summary line, search box with its text, the filter chips with on/off state, and the table (header row, then each program as a row of three cells, ticked rows marked selected, a row and column count). While the list loads it says so instead of showing an empty table.

What was checked, with Windows' own UI Automation client (the layer Narrator reads) against the real release build: the whole tree appears with no screen reader running; **Invoke on "Applications" opened the screen**; **Toggle on the "Chocolatey" chip filtered the list** and the tree followed (84 items = 20 programs x 4 + header, summary "20 of 239 shown"); a client connected and idle costs 0 % CPU; a complete walk of 983 elements costs 93 ms. Building the tree for 1,000 rows is a few milliseconds and runs after every update, which is fine; if profiling ever disagrees, build it only on updates that touched the screen.

**Not checked: Narrator itself.** I read what UI Automation hands out and pressed buttons through it; I did not listen to Narrator, so how it sounds (order, wording, table navigation) is the owner's check.

**Costs of the real thing.** Bounding rectangles for every node (so Narrator's highlight, Magnifier and touch exploration land on the right place; iced does not expose layout to the app, so each screen reports its rectangles from its own layout, the largest single piece); keyboard focus reported as it moves (the focused row and control); the rest of the actions (open a row's menu, tick a row, type into the search box, sort a column); dialogs (a dialog's title, its controls, and focus kept inside it); and every other screen, each added as it is built (Phase 3 onward), about half a day each once the pattern is there. Localization comes free: the tree uses the same catalog words as the screen.

**Recommendation: adopt it.** Keep the snapshot approach, make each new screen add its tree and its rectangles as it is built, and make "Narrator can use this screen" part of each screen's done list. The owner's check: run Narrator on a build and try the rail and the Applications table.


## Speed and lightness, kept, not recovered later

- Every phase ends with its own `native/perf` measurement against 3.2 on this PC, recorded in `native/perf/phase<N>-*.md`, as 2a did. A screen that is slower than 3.2 at anything a person times does not pass its phase.
- Idle cost is guarded by tests, not by care: the subscription count at rest, no timer without a visible reason, no work before the first frame (2a's tests already do this for Applications; each screen adds its own).
- Installer size is checked in CI from Phase 6's first build, against the 25 MB target.

## Never losing anything

- Every file 4.0 shares with 3.x gets a round-trip test the first time 4.0 writes it (2b: Quarantine is restored by 3.x's own code in Task 24). The list grows per phase: settings (done), folder sizes (done), Quarantine, backups, history, stats (2b), traces (2c), Deep Clean state and report (3), saved scans (4).
- Every write is atomic (temp file and rename), as 3.x's are.
- Destructive features each get an end-to-end test on things the test made itself: a fake program (2b), fake junk (3), fake duplicates (4).

## Reliability

- A panic hook (Phase 5, with Report a bug) writes `%LOCALAPPDATA%\Prune\crash-<time>.log` with the message, location and version, and Report a bug offers to attach the newest one, as 3.x's bug report carries its logs.
- Parsers of anything Windows or 3.x writes (`.reg` exports, manifests, traces, the registry's multi-strings, NTFS records in Phase 4) get tests with truncated and garbage input: an error, never a crash.

## Order

1. **Finish 2b** (Tasks 9 to 25), then **2c**. Same plan process as now: a written plan per phase, tests first, the live comparison, the owner's check.
2. **The rough-edge pass** (the table above, minus screen readers), one short phase. It comes here because every fix is in a shared widget: doing it now means Phases 3 to 5 are built on the finished widgets instead of being retrofitted. Its gate: the PNG pairs for Applications and every 2b dialog show no gap left.
3. **The screen reader spike**, and the owner's decision.
4. **Phase 3** Deep Clean, **Phase 4** Disk Map and Duplicates, **Phase 5** the rest (Startup, drive health, Windows tools, Dashboard, Quarantine, Backups and History screens, Settings, command line, Explorer verbs, crash log). Each with its live comparison, PNG pairs, perf record and owner check.
5. **Phase 6 Ship:** installer and upgrade path, own updater, CI release. Then the release candidate runs the table at the top in full, including the upgrade and rollback in a clean Windows.
6. **Owner's daily use** of the release candidate for two weeks on this PC before it is published, with anything found fixed and re-checked. Publishing stays the owner's word, as for every release.

## What only the owner can give

- **Windows Sandbox (or a VM)** for the upgrade, rollback and clean-machine checks (row 10). It is off on this PC; turning it on needs an administrator and a restart.
- **The screen reader decision** after the spike.
- **Screenshots of the real window** at each phase's end, since the window itself cannot be seen from here.
- **Two weeks of real use** before publishing.
- **Whether to widen the rule.** If the owner later wants 4.0 to be better than 3.x somewhere specific, that becomes its own short design after the phase it touches, never mixed into a parity phase.

## Risks

- **iced is pre-1.0.** Pinned at 0.14.0; anything relying on internals (the blur layer, the press transform, AccessKit) sits behind one module each, so an upgrade touches one file.
- **Rewrite size.** About 60,000 lines of 3.x. The per-phase plans with 3.x's tests as the reference are what keep it honest; the live comparisons catch what the tests miss.
- **The tests run in a sandboxed shell.** Registry writes from this session's shell land in a virtual copy (seen before); destructive and registry tests must also be run once in the owner's real session before each phase is called done.
