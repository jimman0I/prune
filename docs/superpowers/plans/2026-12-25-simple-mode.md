# Step 2: Simple mode and recommended settings

The design is "Simple mode and recommended settings" in [the after-4 plan](2026-12-20-prune-after-4-plan.md). This is how it gets built in `native/`.

## Settled with the owner (2026-12-25)

- Everyone is asked "Simple or Full?" once. People updating have Full already selected, so nothing disappears unless they choose it.
- In Simple, the "biggest folders" list is part of **Free up space**. There is no Disk Map tab.

## Calls made while planning (change any)

- A new install has Simple already selected.
- Quarantine stays reachable in Simple from a **Recently removed** link on Free up space, because Undo must work the same in both modes. Step 4 later builds this into Deep Clean.
- Startup is not in the Simple side bar, so its recommendations show as a card on the Dashboard. In Full mode they are a **Recommended** button on Startup.
- Switching modes is one setting, under Settings > General.

## Already there

- 66 of the 129 cleaner rules are marked `recommended`, and `deep_clean::state::DeepClean::plan` already works out what "Clean recommended" would free: only rules that lose nothing and are never asked about.
- Every rule has a translated description, which serves as the plain reason.
- The first-launch dialog can follow the "What's new" one (`app/notices.rs`): it waits while the window is hidden or another dialog is up.

## Tasks

Each one starts with a failing test and ends with a commit.

1. **The mode setting.** `prune-core`: `interfaceMode` (`simple` | `full`, absent until answered). `settings::begin` records that a first start is offered Simple; a file from an earlier version is offered Full. An unknown value reads as Full.
2. **The side bar.** One function says which screens a mode shows: Dashboard, Applications, Free up space (the Deep Clean screen, renamed in Simple) and Settings. The rail, its moving mark, `Ctrl+1`..`8`, the shortcuts dialog and the screen-reader tree all read it. A hidden screen can still be opened by a link, with no mark.
3. **The question and the setting.** A dialog with two choices, one line each on what they show, the suggested one selected. Closing it keeps the suggested one. A row in Settings > General changes it later.
4. **Free up space, simple.** One main action. Scan, then the total, then "Clean recommended" through the same review and confirmation as Full. The list under it shows each rule with its size and reason, and each can be unticked. "Review everything" opens the full tree. "Recently removed" opens Quarantine.
5. **Biggest folders.** A button under that list scans the system drive with the Disk Map's scanner and lists the ten largest folders, each with "Open folder". Nothing is deleted from this list. The scan runs only when asked. Built (2026-12-25): the button and its list sit above the rules, not under them, where forty lines would hide it. Folders that only hold other folders (Users, Program Files, AppData and the like) are opened. A full walk of the owner's 869 GB drive took 5 minutes, so Prune reads the drive's file index instead when it already has administrator rights, and never asks for them for this.
6. **Which startup programs are safe.** `prune-core/src/startup/recommended.rs` with a short curated list (chat apps and game launchers first), matched on file name and publisher. Never suggested: anything Windows' own, security software, drivers, updaters that bring security fixes, and anything not on the list. Tests hold each of those.
7. **Recommended on Startup.** The button and the Dashboard card open one list with reasons. The person confirms; turning off goes through the existing switch, so each can be turned back on.
8. **Words.** New strings in all 40 locales, checked by the existing catalog tests.
9. **Look and gate.** Screens drawn in Light and Dark, checked against the Apple guidelines, then the full gate.

## Not in this step

Optional modules stay hidden by construction, since none exist yet. The mode never changes what is reviewed, quarantined or confirmed.

Built (2026-12-25), tasks 6 and 7: the list is Discord, Telegram, Viber, Slack, Steam, Epic, Riot, Ubisoft, EA, GOG, Battle.net, Roblox and Spotify. A button appears on Startup only when one of them is on. A machine-wide entry turned off without administrator rights asks for them once per entry, as the single switch does.
