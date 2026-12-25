# Startup, memory and idle CPU

`prune-measure` (in `native/tools/measure`) takes the same three numbers
from any Prune build, so 3.x and 4.0 are compared by one method.

```
prune-measure --exe <path> [--runs 5] [--settle 30] [--cpu-window 10]
              [--env KEY=VALUE]... [--kill-existing [--restore]] [--out file.json]
```

## Method

Per run, after one discarded warm-up run:

1. Launch the exe inside a new job object and start a clock. It is
   started suspended, put in the job and then resumed, so it and everything
   it starts (Electron's renderer, GPU and utility processes) are in the
   job from their first instruction; the time it is held suspended (a
   thread snapshot to find its thread, about 85 ms) is not counted. The
   job is the process tree: membership is kept by the kernel, so a reused
   process id can never pull in, or get killed as, an unrelated process,
   as a tree built from parent process ids could.
2. `first_window_ms`: the time until the first top-level window of the job
   a person can see: visible, not cloaked, and not a tool window
   (`EnumWindows`, polled every 5 ms). winit's message window is a
   visible, transparent 16x16 tool window that exists from the first
   moments of startup; before this rule it was the window timed, which is
   why earlier 4.0 numbers had the first window well before the first
   frame.
3. Wait `--settle` seconds after that window (default 30).
4. `working_set_mb` / `private_mb`: `GetProcessMemoryInfo` summed over the
   job's processes. Working set counts shared pages once per process, so it
   over-states a multi-process app; `private_mb` is the honest companion.
5. `cpu_pct`: kernel + user time of the job (its accounting counts
   processes that exited too) across a 10 s window, as a share of the whole machine (Task Manager's
   convention: 100 is every logical core busy). `cpu_ms` is the same in
   milliseconds, `cpu_since_launch_ms` the CPU used since launch (it shows
   the counter reads, and what starting up costs).
6. Kill the job and wait until nothing of it is left. The job is also set
   to kill its processes when the tool lets go of it, so a crashed or
   stopped tool never leaves the app running.

The median of the runs is written as `median`. For 4.0 the tool also sets
`PRUNE_TRACE_STARTUP=1` and reads `first-frame-ms=` from stderr; that is
`first_frame_ms` (the first rendered frame after the window is shown, from
process start). 3.x has no such line, so it has no `first_frame_ms`.

A run that did not measure the process asked for is reported under
`invalid_runs` and never averaged in: the exe's manifest needs
administrator rights (`elevation_required`), the launched process exited and
another instance of the same exe appeared outside its tree, which is what
an "always run as administrator" relaunch looks like
(`relaunched_elevated`), or it exited on its own (`exited_early`). The
tool stops at the first elevation problem and exits 1.

`--restore` runs on every way out once the running instance was closed
(a failed result write, a failed close, a panic), through a drop guard.

The tool will not launch into a running instance (it would hand off and
exit). It refuses unless `--kill-existing` is given, which closes processes
whose image is that exact path and nothing else (3.x's helper processes
are the same exe; the path is read from the handle that terminates), and `--restore` starts one again at the end.

## Measuring 3.x

`run-baseline.cmd` registers a one-shot Interactive / Limited scheduled
task for the current user (so it runs in the real desktop session, not in a
sandboxed shell with a virtualized view of the system), runs
`prune-measure --exe %LOCALAPPDATA%\Programs\Prune\Prune.exe --runs 5
--settle 30 --kill-existing --restore --out native\perf\baseline-3.2.0.json`,
waits until the task has really started and then ended (a task that is
still queued is not treated as finished; if the script is stopped the task
is stopped too), prints the progress log, and unregisters the task. The
result is written to a temporary file and moved over `baseline-3.2.0.json`
only when the run was clean; otherwise it is kept as
`baseline-3.2.0.partial.json` and any earlier baseline is left alone. Build the tool
first (`cargo build --release -p prune-measure` in `native`).

It closes the running Prune and launches then kills it 6 times (about 45 s
each, about 5 minutes), then starts Prune again if one was running. When
Prune is set to always run as administrator, run `run-baseline.cmd elevated`:
it asks for administrator rights once and registers the task at the highest
run level, so the launches inherit the rights instead of each needing a prompt.
`OUT` picks a different result file.

## Phase 1 numbers

Measured on the development machine (16 logical processors), release
build, `UNREVO_SETTINGS_PATH` pointing at a scratch profile, with the
job-object method above and the system font scan moved off the UI thread
(the earlier numbers, 224.6 ms first window and 363.6 ms first frame,
timed winit's invisible message window and had the scan on the UI thread).

| | 3.2.1 (Electron) | 4.0 (native) | 4.0 against 3.2.1 |
|---|---|---|---|
| first window | 540.9 ms | 324.9 ms | 40 % sooner |
| first frame | n/a | 334.4 ms | |
| working set | 454.0 MB (private 326.1 MB) | 42.0 MB (private 13.1 MB) | about 11x less (25x private) |
| idle CPU | 3.583 % (5.75 s CPU in 10 s; 49 s CPU spent in its first 30 s) | 0.000 % (about 359 ms CPU spent starting up) | |
| processes | 6 | 1 | |

3.2.1 was measured on 2026-11-22 as installed on the development machine
(`baseline-3.2.1.json`, 5 of 5 runs valid; runs 521 to 597 ms), elevated,
because that copy is set to **Always run as administrator** and a limited
session cannot start it (`run-baseline.cmd elevated`, one UAC prompt). 3.2.1
carries the same Electron and app code as 3.2.0 for startup; the version in
the plan's file name was simply the one installed when the plan was written.
4.0 was measured not elevated. Idle CPU uses the same 10 s window for both;
3.x is still busy 30 s after its window appears (the backend's first scans),
which a person feels too, so it is counted as is.

### Against the 4.0 targets

- **First frame: misses the 300 ms target.** 334.4 ms median (range 301 to
  426 ms), about 34 ms over. The window a person can see appears about
  10 ms before its first frame. Moving the font scan to a thread took
  about 70 ms off (A/B, 5 runs each, twice: 449 and 439 ms before, 370
  and 377 ms after, on a busier machine than this run). The largest cost
  left is inside iced's `run` before the app's boot is called (about
  190 ms: winit's event loop and the executor); `PRUNE_TRACE_STARTUP=1`
  prints `font-scan-start`, `font-scan-done`, `daemon`, `boot`,
  `window-created`, `window-shown` and `first-frame-ms`.
- **Idle memory: meets the 60 MB target** on the working-set basis (the
  spec says working set, and it is the larger, stricter number): 42.0 MB.
  Private bytes are 13.1 MB, so it passes on either basis.
- **Idle CPU: meets 0 %** (0.000 % over 10 s; the timer ticks about every
  15 ms, so read it with `cpu_ms`).

### The background washes (2026-11-22)

3.x's teal washes behind every screen were added after these numbers
(`crates/prune-app/src/aurora.rs`). A/B against the same build without them,
5 runs each, rounds interleaved on one scratch profile, settle 15 s: first
frame 254 ms with, 256 ms without (the machine's own speed moved more than
that between rounds: the same exes gave 177 to 192 ms in a quiet round), and
private bytes up 1.5 to 2.2 MB (13.9 to 15.4-16.1 MB) for the pixels. Idle
CPU stays 0 %.

4.0 runs: `phase1-4.0.json`. 3.x runs: `baseline-3.2.1.json`.

## The release build (2026-12-25)

The program the installer packs (`native/target/installer/app/Prune.exe`), not
elevated, on a scratch profile.

| | 3.2.1 (Electron) | 4.0.0 (native) |
|---|---|---|
| first window | 540.9 ms | 279.7 ms (10 runs, 256 to 324) |
| first frame | n/a | 373.7 ms |
| working set | 454.0 MB (private 326.1 MB) | 49.9 MB (private 20.4 MB) |
| idle CPU | 3.583 % | 0.000 % |
| processes | 6 | 1 |
| installer | 120 MB (3.2.2) | 10.6 MB |
| installed | 385 MB (3.2.2) | 39 MB |

The first window is under the 300 ms target, idle memory under 60 MB, the
installer under 25 MB. The first frame, the stricter reading of "opens", is not
under 300 ms here: a game was running during these runs and the processor was
about 70 % busy. A quiet run of an earlier 4.0 build had the window at 180.9 ms
and the frame at 243 ms, so take the times above as the slow end.

Memory and idle CPU: `phase6-4.0.json` (5 runs, settle 30 s). Its first-window
median, 302 ms, was taken with other work going on beside it and is not used.
Startup: `phase6-startup-4.0.json` (10 runs, settle 3 s, 1 warm-up).
