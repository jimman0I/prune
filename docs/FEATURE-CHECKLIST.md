# Feature checklist

What each feature must do before a release goes out. The scripts in
[native/tools/sandbox](../native/tools/sandbox) press the real buttons in a clean
Windows Sandbox, then look at the disk and the registry, not only at what the
screen says. Steps marked *by hand* need a person.

A release needs every line to pass on the build that will ship. Look at the
screenshots too: a check can pass on a screen that looks wrong.

## Start and settings

| Feature | It works when | Script |
|---|---|---|
| First start | It asks Simple or Full in Windows' own language, saves the answer and does not ask again | 10 |
| Every screen | Each one opens, answers and shows its content | 11 |
| Simple mode | Its seven screens open and Clean recommended asks before it cleans | 40, 52 |
| Settings | Every tab opens, an exclusion is saved, and the built-in sandbox test passes | 52 |
| Languages and themes | Greek, German, Japanese and Arabic draw without boxes or cut text, in light and dark | 52, by eye |
| Appearance | The colour, rows and icon change and are kept after a restart, and Prune's shortcuts get the icon | 42, tray by eye |
| Dashboard and Edit layout | Each of the four buttons opens its screen and does the first step. A moved card stays moved, and Reset brings it back | 42 |
| What's new after updating from 4.0.2 | It comes once with six cards, and each Show me lands on its screen | 58 |
| Tray | Closing keeps Prune running only when that is switched on, and a second start shows the same window | 50 |
| Update | An older version offers the new one, installs it and starts again with the settings kept | by hand |

## Uninstalling

| Feature | It works when | Script |
|---|---|---|
| Uninstall | The program's own uninstaller runs, and the leftovers are listed | 41, 53 |
| Leftovers | On a new install nothing is ticked. What is ticked goes, and Restore brings back files and registry keys | 53 |
| Several at once | Each program is removed, and one that fails does not stop the rest | 54 |
| Forced uninstall | It finds the folder, settings and registry key of a program that is not listed | 51 |
| Install with monitoring | The install is recorded and the program carries the Monitored badge without a restart | 51 |
| Hunter | Dropping it on a window finds that window's program | by hand |

## Space

| Feature | It works when | Script |
|---|---|---|
| Disk Map | The fast scan reads the drive, folders open, and Tree and Files both show content | 40 |
| Disk Map ticks | Things ticked in two folders move together, and one Undo brings both back unchanged | 43 |
| Deep Clean | Preview changes nothing. Recommended ticks only the safe rules. An old temporary file goes | 40 |
| 4.1 cleaning rules | Each removes what it names; sign-ins, settings and replays beside them stay | 56 |
| Quick access pins | They are still there after a clean, and after the jump list cleaner | 40, 54 |
| Quarantine | Restore brings a file back unchanged, and Empty Quarantine leaves nothing | 21 |
| Duplicates | It finds identical files, leaves out one that differs in its last byte, and always keeps one | 21 |
| Similar photos | It finds a resized copy and nothing else, and moves only what was ticked | 22 |
| Organizer | Files go to the right folders with their contents unchanged, Undo puts all of them back, and Windows folders are refused | 20 |
| Check my folders | Loose files are counted, nothing moves before the press, and one Undo puts all of them back | 23 |
| Storage report | It is made and saved, without the user name in it | 31 |
| Storage watch | A check is noted, and Stop watching and Clear history do that | 31 |
| Scheduled clean | It turns on for the chosen day and off again | 31 |

## Windows

| Feature | It works when | Script |
|---|---|---|
| Startup | Off and on are written the way Windows does it, Remove invalid takes only broken entries, and add and export work | 30 |
| Broken shortcuts | Only broken ones are listed, Ignore keeps one, and working ones stay | 22 |
| Recommended (shortcuts) | It ticks only the shortcuts whose program folder is gone too | 23 |
| Restore points | It lists them, or says that there are none | 31 |
| Fresh PC setup | A setting is changed, and Undo sets it back | 30 |
| Every setting | Each value is what the code says after Apply and what it was after Undo, and the hosts file is byte for byte as before | 55 |
| Installer, App updates | Search, install and update a small program | 57 for the list; by hand: needs winget |
| Games | It finds an installed game and its size | by hand: needs a store |
| Game analyzer | It records while a game runs, and Cancel stops it | 30, and by hand with a game |

## Command line and File Explorer

| Feature | It works when | Script |
|---|---|---|
| prune-cli | `list` and `programs` answer, `preview` changes nothing, `clean` quarantines, and `clean` without a choice is refused | 50 |
| Shred from the right-click menu | It asks first, and only the chosen file goes | 50, 54 |
