### Prune UI text. Generated from Prune 3.x by native/tools/convert-catalog.mjs,
### then kept by hand: 3.x's catalog is frozen and this file is the source now.

nav-reportBug = Report a bug
nav-dashboard = Dashboard
nav-diskMap = Disk Map
nav-applications = Applications
nav-quarantine = Quarantine
nav-settings = Settings
nav-startup = Startup
nav-duplicates = Duplicates
nav-deepClean = Deep Clean
nav-freeUpSpace = Free up space
modeChoice-title = How should Prune look?
modeChoice-intro = You can change this in Settings at any time.
modeChoice-simple = Simple
modeChoice-simpleAbout = Every screen, explained in plain words, with safe choices ready.
modeChoice-full = Full
modeChoice-fullAbout = Every screen and every detail, with help when you ask.
modeChoice-continue = Continue
nav-landmark = Main
settings-language-title = Language
settings-language-description = What Prune's own screens are shown in.
settings-tabs-general = General
settings-tabs-appearance = Appearance
settings-tabs-uninstall = Uninstall
settings-tabs-cleanup = Cleanup
settings-tabs-about = About
settings-title = Settings
settings-loading = Loading settings…
settings-loadError = Couldn't load settings: { $error }
settings-saveError = Couldn't save: { $error }
settings-appearance-title = Appearance
settings-appearance-description = Pick Light or Dark, or let System follow Windows.
settings-accent-title = Accent color
settings-accent-description = The color of buttons, marks and the glow behind the pages. Where words need it, Prune makes it lighter or darker.
settings-accent-teal = Teal
settings-accent-blue = Blue
settings-accent-purple = Purple
settings-accent-pink = Pink
settings-accent-grey = Grey
settings-accent-custom = Custom
settings-accent-field = Hex or RGB, such as #ff8800 or 255, 136, 0
settings-accent-bad = That isn't a color. Try #ff8800 or 255, 136, 0.
settings-accent-warns = This is close to the color Prune uses for warnings.
settings-accent-red = Red
settings-accent-green = Green
settings-accent-blue_channel = Blue
settings-appIcon-title = App icon
settings-appIcon-description = On the taskbar, in the tray, on Prune’s shortcuts and in the window. The file Prune.exe itself keeps the teal one.
settings-appIcon-today = Original
settings-appIcon-lines = Lines
settings-appIcon-solid = Solid
settings-appIcon-dark = Dark
settings-rows-title = Rows
settings-rows-description = How tall the rows in Prune’s lists are.
settings-rows-comfortable = Comfortable
settings-rows-compact = Compact
settings-sidebarLook-title = Side bar
settings-sidebarLook-description = Icons only, or names beside them when the window is wide enough.
settings-sidebarLook-icons = Icons
settings-sidebarLook-names = Icons and names
settings-sidebarSide-title = Side
settings-sidebarSide-description = Which edge of the window the side bar is on.
settings-sidebarSide-left = Left
settings-sidebarSide-right = Right
settings-sidebarTabs-title = Tabs
settings-sidebarTabs-description = Put them in your order, or switch off the ones you don’t use. Prune opens on the first one.
settings-sidebarTabs-up = Move up
settings-sidebarTabs-down = Move down
settings-sidebarTabs-hidden = Not in the side bar
settings-interfaceMode-title = Mode
settings-interfaceMode-description = Simple shows the everyday screens. Full shows every screen and tool.
settings-minimizeToTray-title = Minimize to tray
settings-minimizeToTray-description = Closing the window sends Prune to the system tray instead of quitting.
settings-lowPowerMode-title = Low power mode
settings-lowPowerMode-description = Pauses the background animation, flattens the glass panels, and shortens transitions to near-instant. Turned on automatically at install if this PC looks like it would benefit; change it here anytime.
settings-updateCheck-title = Check for updates
settings-updateCheck-description = Once a day, Prune asks api.github.com whether a newer release exists. It is the only request Prune makes to anywhere but this machine, and GitHub sees your IP address as any website would. When there is one, an update button appears at the bottom of the side bar, and nothing is downloaded or installed until you click it.
settings-autoInstallUpdates-title = Install updates automatically
settings-autoInstallUpdates-description = Downloads a new version in the background and installs it the next time Prune closes, instead of waiting for you to click the update button. Needs the update check above.
settings-updateStatus-checking = Checking…
settings-updateStatus-loadError = Couldn't check for updates: { $error }
settings-updateStatus-newerAvailable = Prune { $version } is available.
settings-updateStatus-openDownloadPage = Open the download page
settings-updateStatus-upToDate = You're on the latest version ({ $version }).
settings-updateStatus-openPageError = Couldn't open the page: { $error }
settings-showFreeSpace-title = Show free space on the Disk Map
settings-showFreeSpace-description = Draws the drive's free space as one more block when you scan a whole drive, so every folder reads as a share of the drive rather than of the space in use.
settings-deepCleanRemoval-title = When Deep Clean removes files
settings-deepCleanRemoval-quarantine-label = Move to Quarantine (you can put it back)
settings-deepCleanRemoval-quarantine-description = Nothing is deleted. Files go into Prune's Quarantine and the drive gets the space back when you empty it.
settings-deepCleanRemoval-delete-label = Delete now (frees the space, can't be undone)
settings-deepCleanRemoval-delete-description = Files are removed as soon as you confirm, so the space is free straight away. Rules that lose data still ask first.
settings-deepCleanRemoval-deleteWarning = With Delete now, Clean can't be undone. Scheduled cleans still move files to Quarantine.
settings-deepCleanRemoval-autoQuarantineNote = Not used while Deep Clean deletes files immediately.
settings-autoQuarantine-title = Auto-Quarantine
settings-autoQuarantine-description = Deep Clean moves what it takes into Prune's Quarantine, where you can put it back. Turn this off and it goes to the Windows Recycle Bin instead — still recoverable, just somewhere you already know how to empty.
settings-skipRecent-title = Leave recent files alone
settings-skipRecent-description = Skip anything modified in the last few hours. In a temp folder a file being written right now looks exactly like one abandoned two years ago — this is what stops a half-finished install being swept up. 0 turns it off.
settings-skipRecent-hoursUnit = hours
settings-skipRecent-ariaLabel = Hours to leave recent files alone
settings-restorePointCleanup-title = Restore point before removing leftovers
settings-restorePointCleanup-description = Taken before Prune removes the leftover files and registry keys you selected, including after Force remove. On by default; does nothing at all if System Protection is turned off.
settings-hideUnavailable-title = Hide cleaners that don't apply
settings-hideUnavailable-description = Most of the list is for software this machine doesn't have. Hiding those leaves only what is actually here.
settings-quarantineRetention-title = How long to keep Quarantine items
settings-quarantineRetention-description = Everything Prune removes goes to Quarantine first, and stays until you empty it. Set a number of days to drop backups older than that. Leave it blank to keep them forever.
settings-quarantineRetention-neverPlaceholder = Never
settings-quarantineRetention-daysUnit = days
settings-quarantineRetention-ariaLabel = Days to keep quarantine backups
settings-quarantineMaxSize-title = Quarantine size limit
settings-quarantineMaxSize-description = A cap on the whole Quarantine folder. Over it, the oldest backups go first — the most recent one is never dropped, so something big you just removed stays recoverable even if it is larger than the cap on its own. Leave it blank for no limit.
settings-quarantineMaxSize-noLimitPlaceholder = No limit
settings-quarantineMaxSize-gbUnit = GB
settings-quarantineMaxSize-ariaLabel = Maximum quarantine size in gigabytes
settings-exclusions-title = Exclusions
settings-exclusions-description = Folders and file types Prune will leave alone — skipped by Deep Clean and left out of the Disk Map — on top of the ones it already protects: System Volume Information, antivirus quarantines, the component store and a dozen others. Folders and registry keys listed here are also never offered as leftovers after an uninstall.
settings-exclusions-ariaLabel = Folder path, file type or registry key to exclude
settings-exclusions-add = Add
settings-exclusions-invalidFormat = Write a full folder path (D:\Games), a file type (*.iso) or a registry key (HKCU\Software\Vendor).
settings-exclusions-formatHint = A full folder path, a file type written as *.iso, or a registry key such as HKCU\Software\Vendor
settings-exclusions-none = Nothing excluded.
settings-exclusions-typeBadge = Type
settings-exclusions-folderBadge = Folder
settings-exclusions-registryBadge = Registry
settings-exclusions-removeAriaLabel = Stop excluding { $value }
settings-cookiesToPreserve-title = Cookies to preserve
settings-cookiesToPreserve-description = Everything else in a browser's cookie file is gone the moment you clean it. Scan to see what's actually there, and tick anything worth keeping.
settings-cookiesToPreserve-scanButton = Scan for cookies
settings-cookiesToPreserve-scanning = Scanning…
settings-cookiesToPreserve-filterPlaceholder = Filter domains…
settings-cookiesToPreserve-countSuffix =
    { $count ->
        [one] { $count } cookie
       *[other] { $count } cookies
    }
settings-cookiesToPreserve-none = No cookies found.
settings-cookiesToPreserve-staleBadge = Not seen this scan
settings-cookiesToPreserve-scanErrorPrefix = Couldn't scan for cookies: { $message }
settings-cookiesToPreserve-fileErrorsNote =
    { $count ->
        [one] { $count } file couldn't be read and was skipped.
       *[other] { $count } files couldn't be read and were skipped.
    }
settings-cookiesToPreserve-checkboxAriaLabel = Keep cookies from { $domain }
settings-sandboxTest-title = Sandbox test
settings-sandboxTest-description = Runs the real cleanup engine against a throwaway temp directory only — never your actual Temp, Windows Temp, or thumbnail cache — to prove scanning and deletion genuinely work before you trust them on real files.
settings-sandboxTest-run = Run sandbox test
settings-sandboxTest-running = Running…
settings-sandboxTest-allPassed = All checks passed
settings-sandboxTest-failed = Sandbox test failed
settings-warningConfirmations-title = Warning confirmations
settings-warningConfirmations-allAsk = Every cleaner that loses data asks before it runs.
settings-warningConfirmations-someSet =
    { $count ->
        [one] { $count } cleaner warning is set not to ask again.
       *[other] { $count } cleaner warnings are set not to ask again.
    }
settings-warningConfirmations-reset = Reset warning confirmations
settings-uninstallTab-beforeHeading = Before uninstalling
settings-uninstallTab-restorePointUninstall-title = Restore point before running an uninstaller
settings-uninstallTab-restorePointUninstall-description = Taken before the program's own uninstaller runs. It needs Prune to be running as administrator and Windows allows one a day, so when it can't be made the uninstall goes ahead and the dialog says so.
settings-uninstallTab-registryBackup-title = Back up the registry before uninstalling
settings-uninstallTab-registryBackup-description = Exports HKLM\SOFTWARE and HKCU\Software, typically several hundred MB, and keeps the newest 3. If the backup can't be made, the uninstall doesn't run.
settings-uninstallTab-deleteLockedFiles-title = Delete locked files on next restart
settings-uninstallTab-deleteLockedFiles-description = Files another program still has open are removed the next time you restart your computer, instead of only being reported as skipped. Needs administrator, or they're still just reported as skipped.
settings-uninstallTab-afterHeading = After uninstalling
settings-uninstallTab-scanLeftovers-title = Scan for leftovers after uninstalling
settings-uninstallTab-scanLeftovers-description = Looks for the files, registry keys and scheduled tasks the uninstaller left behind. Off, Prune runs the program's own uninstaller and stops there.
settings-uninstallTab-preselect-title = Tick every leftover by default
settings-uninstallTab-preselect-description = The review opens with everything it found ticked. Off, it opens with nothing ticked and you choose.
settings-uninstallTab-keepHistory-title = Keep an uninstall history
settings-uninstallTab-keepHistory-description = The dashboard's list of recent removals and the space they freed. Off, nothing new is recorded.
settings-uninstallTab-destinationHeading = Leftover files go to
settings-uninstallTab-leftoverOptions-quarantine-label = Quarantine
settings-uninstallTab-leftoverOptions-quarantine-description = Moved into Prune's own backup, and restorable from the Quarantine screen. The default.
settings-uninstallTab-leftoverOptions-recycle-label = The Recycle Bin
settings-uninstallTab-leftoverOptions-recycle-description = Restorable from Windows' own bin, and freed when you empty it.
settings-uninstallTab-leftoverOptions-permanent-label = Delete permanently
settings-uninstallTab-leftoverOptions-permanent-description = Deleted outright. Nothing to restore.
settings-uninstallTab-permanentWarning = Leftover files will be deleted outright and can't be restored, from Quarantine or anywhere else. Check the list before you confirm it.
settings-uninstallTab-registryNote = Registry keys are exported to Quarantine before they are removed, whichever you choose.
settings-about-reportTitle = Report a bug
settings-about-reportDescription = Opens a pre-filled issue on GitHub. Nothing is sent by Prune itself, and you see everything before it goes anywhere.
settings-about-reportButton = Report a bug
settings-about-description = A local, offline uninstaller and cleanup tool for Windows — forced removal with leftover-file scanning, safe quarantine-before-delete, disk mapping, and a cleaner that shows a preview before it removes anything.
settings-automation-title = Automation
settings-automation-description = Runs while Prune is open. It cannot wake a sleeping machine — a window that passes while the computer is off is reported as missed rather than silently skipped, and caught up the next time you open the app.
settings-automation-scheduled = Scheduled
settings-automation-off = Off
settings-automation-howOften = How often
settings-automation-day = Day
settings-automation-at = At
settings-automation-whatItDoes = What it does
settings-automation-everyDay = Every day
settings-automation-everyWeek = Every week
settings-automation-measureOnly = Measure only
settings-automation-clean = Clean
settings-automation-cleanWarning = This removes files with nobody watching. It cleans the rules Deep Clean recommends and that actually have something in them, and everything still goes to quarantine — so check the retention setting above before leaving this on.
settings-automation-nextRun = Next run:
settings-automation-lastRun = Last run:
settings-automation-weekdays-sunday = Sunday
settings-automation-weekdays-monday = Monday
settings-automation-weekdays-tuesday = Tuesday
settings-automation-weekdays-wednesday = Wednesday
settings-automation-weekdays-thursday = Thursday
settings-automation-weekdays-friday = Friday
settings-automation-weekdays-saturday = Saturday
dashboard-scheduleBadge-missed =
    { $count ->
        [one] { $count } scheduled run was missed while this PC was off
       *[other] { $count } scheduled runs were missed while this PC was off
    }
dashboard-scheduleBadge-due = A scheduled run is due
dashboard-systemHealth-driveDetailHeading = Drive detail
dashboard-driveHealth-title = Drive health
dashboard-driveHealth-error = Couldn't read drive health: { $message }
dashboard-driveHealth-loading = Reading drive health…
dashboard-driveHealth-unknownStatus = Unknown
dashboard-driveHealth-lifeRemaining = { $percent }% life remaining
dashboard-driveHealth-poweredOn = { $hours } h powered on
dashboard-driveHealth-reportsStatus = Windows reports this drive { $status }.
dashboard-driveHealth-statusUnknown = status unknown
dashboard-driveHealth-needsAdmin = Wear, temperature and power-on hours need administrator access — Prune won't show a made-up figure instead.
dashboard-driveHealth-readWear = Read drive wear (admin)
dashboard-driveHealth-waitingApproval = Waiting for approval…
dashboard-driveHealth-notApproved = Not approved — still showing what Windows reports.
dashboard-driveHealth-noWearData = This drive doesn't report wear data, even as administrator.
dashboard-driveHealth-uncorrectedErrors = { $read } uncorrected read · { $write } uncorrected write errors
dashboard-smart-header = Reported by the drive
dashboard-smart-powerOnHours = Power-on hours
dashboard-smart-powerCycles = Power cycles
dashboard-smart-dataWritten = Data written
dashboard-smart-dataRead = Data read
dashboard-smart-spareBlocks = Spare blocks
dashboard-smart-unsafeShutdowns = Unsafe shutdowns
dashboard-smart-mediaErrors = Media errors
dashboard-smart-errorLogEntries = Error log entries
dashboard-measuring = measuring…
dashboard-space-drive = Drive { $letter }:
dashboard-space-heading = Where is my space going?
dashboard-space-summary = { $used } used of { $total } · { $free } free
dashboard-space-loading = Reading drive space…
dashboard-space-barLabel = Drive space: installed programs { $programs }, everything else { $other }, free { $free }.
dashboard-space-barLabelMeasuring = Drive space: { $used } used, { $free } free. Installed programs are still being measured.
dashboard-space-legendPrograms = Installed programs
dashboard-space-legendOther = Everything else
dashboard-space-legendUsed = Used
dashboard-space-legendFree = Free
dashboard-space-unsized =
    { $count ->
        [one] { $count } program without a size
       *[other] { $count } programs without a size
    }
dashboard-space-exceedsUsed = Program sizes add up to more than is used on this drive.
dashboard-largest-heading = Largest programs
dashboard-largest-openApplications = Open Applications
dashboard-largest-installedCount = { $count } installed
dashboard-largest-measuring = Measuring program sizes…
dashboard-largest-none = No program has a measured size yet.
dashboard-largest-notInList = The other { $size } is not in the program list.
dashboard-largest-seeDiskMap = See it in Disk Map.
dashboard-quiet-scoreOf = { $score } of 100
dashboard-quiet-driveDetails = Drive details
dashboard-quiet-junkTitle = Junk files
dashboard-quiet-junkNotMeasured = Not measured
dashboard-quiet-junkMeasure = Measure
dashboard-quiet-junkProgress = Measuring… { $scanned } of { $total }
dashboard-quiet-junkMeasuring = Measuring…
dashboard-quiet-junkBasis =
    { $count ->
        [one] Across { $count } recommended cleaner
       *[other] Across { $count } recommended cleaners
    }
dashboard-quiet-junkError = Couldn't measure junk files: { $message }
dashboard-quiet-openDeepClean = Open Deep Clean
dashboard-quiet-leftTitle = Left behind
dashboard-quiet-leftCount =
    { $count ->
        [one] { $count } program
       *[other] { $count } programs
    }
dashboard-quiet-leftNone = Nothing left behind.
dashboard-quiet-leftReview = Review
dashboard-recentActivity-title = Recent activity
dashboard-recentActivity-empty = No uninstalls yet.
dashboard-recentActivity-freed = freed
diskMap-title = Disk Map
diskMap-unscannedLabel = Not scanned
diskMap-aggregateCell = { $count } smaller items
diskMap-subtitle = Disk usage: what is using the space on this drive, and where.
diskMap-fastIndexSummary = { $count } files and folders read from the drive's own index.
diskMap-browsingInstant = Browsing is instant from here.
diskMap-indexIncomplete = Part of the index couldn't be read, so totals are a lower bound.
diskMap-scanningDrive = Scanning drive…
diskMap-readingDrive = Reading the drive…
diskMap-rescanButton = Rescan drive (admin)
diskMap-fastScanButton = Fast scan (admin)
diskMap-loading-heading = Reading every folder under
diskMap-loading-note = One directory at a time, which is the only way to do it without administrator access. A whole drive can take a minute and may not finish.
diskMap-loading-indexButton = Read the drive index instead (admin)
diskMap-driveRootPrompt-heading = Read the whole drive
diskMap-driveRootPrompt-fastTitle = Fast scan
diskMap-driveRootPrompt-recommended = Recommended
diskMap-driveRootPrompt-fastExplain = Reads the drive's own file index: every file on { $path } in a few seconds.
diskMap-driveRootPrompt-fastNeeds = Needs administrator approval, so Windows shows a UAC prompt.
diskMap-driveRootPrompt-crawlTitle = Walk folders
diskMap-driveRootPrompt-crawlExplain = Opens folders one at a time. No permission needed.
diskMap-driveRootPrompt-crawlLimit = Right for a single folder. It cannot finish a whole drive, and most of it shows as unscanned.
diskMap-driveRootPrompt-crawlButton = Walk folders instead
diskMap-scanProgress-scanning = Scanning { $path }
diskMap-scanProgress-filesProcessed = { $files } files scanned · { $size } processed
diskMap-scanProgress-noTotalNote = No total is known for this scan, so there is no percentage — the counters show what has been read so far.
diskMap-scanProgress-indexNote = Windows reports no progress while the drive index is read, so there is no percentage — only the time so far.
diskMap-scanProgress-elapsed = Elapsed { $time }
diskMap-scanProgress-complete = Scan complete
diskMap-scanProgress-completeCounts = Scan complete — { $files } files, { $size }
diskMap-scanProgress-stoppedEarly = Scan stopped early
diskMap-scanProgress-stoppedEarlyCounts = Scan stopped early — { $files } files, { $size } so far
diskMap-scanProgress-upToLeft = Up to { $time } left
diskMap-scanProgress-aboutLeft = About { $time } left, based on your last scan
diskMap-scanProgress-takingLonger = Taking longer than your last scan
diskMap-scanProgress-indexNoteEstimate = Windows reports no progress while the drive index is read, so there is no percentage — this estimate is how long your last scan took.
diskMap-scanProgress-durationSeconds = { $n } s
diskMap-scanProgress-durationMinutes = { $m } min { $s } s
diskMap-scanProgress-stopping = Stopping…
diskMap-scanProgress-scanAgain = Scan again
diskMap-scanProgress-retry = Retry
diskMap-scanProgress-barLabel = Scan progress
diskMap-scanFailure = Couldn't scan "{ $path }": { $error }
diskMap-fastScanDeclined = Not approved — still using the folder-by-folder scan.
diskMap-truncated-withCoverage = This scan ran out of time: it measured { $measured } of the { $used } in use ({ $percent }%). What it measured is real; the rest is shown as unscanned, not as empty.
diskMap-truncated-withoutCoverage = This scan ran out of time before it finished the drive. Everything it did measure is real, but folders it never reached are shown as unscanned rather than as empty — don't read this as a full picture of what's using your space.
diskMap-truncated-stoppedWithCoverage = You stopped this scan: it measured { $a } of the { $b } in use ({ $c }%). What it measured is real; the rest is shown as unscanned, not as empty.
diskMap-truncated-stoppedWithoutCoverage = You stopped this scan early. What it measured is real; folders it never reached are shown as unscanned, not as empty — this is not a full picture of what's using your space.
diskMap-truncated-rescanLink = Run a fast scan instead
diskMap-view-tree = Tree
diskMap-view-files = Files
diskMap-folderTable-empty = Nothing to list inside this folder.
diskMap-folderTable-rowLabel = Open { $a }, { $b }
diskMap-folderTable-notScanned = Not scanned
diskMap-folderTable-columns-folder = Folder
diskMap-folderTable-columns-size = Size
diskMap-folderTable-columns-items = Items
diskMap-folderTable-columns-files = Files
diskMap-folderTable-columns-folders = Folders
diskMap-folderTable-columns-modified = Modified
diskMap-extensionPanel-header = By file type
diskMap-extensionPanel-typeCount = { $n } types
diskMap-extensionPanel-noType = no type
diskMap-extensionPanel-footer = { $bytes } across { $count } files
diskMap-extensionPanel-unopenedFolders = {" "}· { $bytes } in folders the scan did not open
diskMap-largestFiles-empty = The scan found no files to list.
diskMap-tooltip-notMeasured = { $bytes } not measured
diskMap-tooltip-aggregated = The smallest entries in this folder, grouped together.
diskMap-tooltip-unscanned = The scan stopped before reaching this. Its real size is unknown.
diskMap-rowActionsLabel = Actions for { $a }
diskMap-cellOpenLabel = Open { $name }
diskMap-contextMenu-openInExplorer = Open in Explorer
diskMap-contextMenu-copyPath = Copy path
diskMap-contextMenu-moveToQuarantineMenu = Move to quarantine…
diskMap-toasts-moved = Moved to quarantine: { $name }
diskMap-toasts-restoreHint = Restore it from the Quarantine screen.
diskMap-toasts-pathCopied = Path copied.
diskMap-toasts-copyFailed = Could not copy that path.
diskMap-toasts-moveFailed = That could not be moved.
diskMap-removeModal-label = Move to quarantine
diskMap-removeModal-heading = Move this to quarantine?
diskMap-removeModal-note = It is moved, not deleted — restore it from the Quarantine screen at any time.
diskMap-removeModal-folder = Folder
diskMap-removeModal-file = File
diskMap-removeModal-cancel = Cancel
applications-loading = Reading installed programs…
applications-loadError = Couldn't load programs: { $error }
applications-search-placeholder = Search applications…
applications-search-label = Search applications
applications-filters-all = All
applications-filters-unused = Unused
applications-filters-store = Store
applications-filters-extensions = Extensions
applications-filters-broken = Left behind
applications-filters-storeCount = Store ({ $n })
applications-filters-extensionsCount = Extensions ({ $n })
applications-filters-brokenCount = Left behind ({ $n })
applications-filters-chocolatey = Chocolatey
applications-filters-unregistered = Not registered
applications-filters-windows = Windows
applications-filters-chocolateyCount = Chocolatey ({ $n })
applications-filters-unregisteredCount = Not registered ({ $n })
applications-filters-windowsCount = Windows ({ $n })
applications-filters-unsigned = Unsigned
applications-filters-unsignedCount = Unsigned ({ $n })
applications-filters-otherUsers = Other accounts
applications-filters-otherUsersCount = Other accounts ({ $n })
applications-columns-application = Application
applications-columns-size = Size
applications-columns-version = Version
applications-columns-type = Type
applications-columns-installed = Installed
applications-columns-new = New
applications-columns-company = Company
applications-columns-website = Website
applications-badges-broken = Left behind
applications-badges-running = Running
applications-badges-store = Store
applications-badges-disabled = Disabled
applications-badges-unused = Unused
applications-selectRow = Select { $name }
applications-selectAll = Select all shown
applications-clearSelection = Clear selection
applications-retry = Retry
applications-reveal-button = Folder
applications-reveal-notFound = Not found
applications-reveal-ariaLabel = Open the folder for { $name }
applications-viaBrowser = via browser
applications-inWindows-button = In Windows
applications-inWindows-ariaLabel = Open Windows settings — Windows does not allow { $name } to be removed here
applications-uninstall = Uninstall
applications-forceRemove = Force remove
applications-openFolder = Open folder
applications-copyUninstallCommand = Copy uninstall command
applications-commandCopied = Uninstall command copied.
applications-unusedDefinition = Flagged as not used recently. Prune keeps no launch history of its own, so check before you remove anything on this list.
applications-copyFailed = Couldn't copy that.
applications-empty-plain = Nothing matches.
applications-empty-noPrograms = Couldn't find any installed programs. That's unusual on a real Windows install — try again.
applications-empty-withQuery = Nothing matches "{ $query }".
applications-empty-withFilter = Nothing matches in { $filterLabel }.
applications-empty-withQueryAndFilter = Nothing matches "{ $query }" in { $filterLabel }.
applications-empty-hiddenCount = { $count } entries are hidden by the current filter.
applications-empty-clear = Clear search and filters
applications-footer-selected = { $count } selected
applications-footer-unknownSizes = + { $count } of unknown size
applications-footer-clear = Clear
applications-footer-uninstallCount =
    { $count ->
        [one] Uninstall { $count } program
       *[other] Uninstall { $count } programs
    }
applications-footer-installations = Installations: { $count }
applications-footer-showingOf = Showing { $shown } of { $total }
applications-footer-newInDays = { $count } new in { $days } days
applications-footer-total = total
applications-batchReasons-orphaned = Its uninstaller is broken — use Force remove instead.
applications-batchReasons-extension = Browser extensions are removed from the browser itself.
applications-batchReasons-storeNoPackage = This Store app has no package name to remove.
applications-batchReasons-storeProtected = Windows marks this app as part of the system and does not allow it to be removed.
applications-batchReasons-storeUnknown = Windows has not said whether this app can be removed, so it is left out of the batch.
applications-batchReasons-noCommand = No uninstall command is registered for this program.
applications-batchReasons-chocolatey = Chocolatey packages are removed one at a time, through Chocolatey.
applications-batchReasons-unregistered = Programs that are not registered are removed one at a time, with Forced uninstall.
applications-batchReasons-windows = Windows features and updates are changed one at a time, each after a restore point.
applications-batchReasons-otherUser = Programs from another account are removed one at a time, with Forced uninstall.
applications-storeRemoveDialog-heading = Remove { $name }?
applications-storeRemoveDialog-body = This removes the app for your account, along with its settings and saved data. Unlike everything else Prune removes, it does not go to Quarantine and cannot be restored from here — getting it back means installing it again from the Microsoft Store.
applications-storeRemoveDialog-cancel = Cancel
applications-storeRemoveDialog-close = Close
applications-storeRemoveDialog-removeApp = Remove app
applications-storeRemoveDialog-removing = Removing…
quarantine-title = Quarantine
quarantine-loading = Loading quarantine…
quarantine-loadError = Couldn't load quarantine: { $error }
quarantine-summary-phrase =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } batch · at least { $total } held
           *[other] { $count } batches · at least { $total } held
        }
       *[false] { $count ->
            [one] { $count } batch · { $total } held
           *[other] { $count } batches · { $total } held
        }
    }
quarantine-summary-withLimit =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } batch · at least { $total } held of { $max }
           *[other] { $count } batches · at least { $total } held of { $max }
        }
       *[false] { $count ->
            [one] { $count } batch · { $total } held of { $max }
           *[other] { $count } batches · { $total } held of { $max }
        }
    }
quarantine-summary-unmeasuredSuffix = {" "}· { $count } unmeasured
quarantine-overCapWarning = Over the { $max } limit. The most recent backup is never removed to make room, so this stays until you restore or delete it.
quarantine-emptyButton = Empty Quarantine
quarantine-confirmEmptyPrompt = Permanently delete every batch?
quarantine-cancel = Cancel
quarantine-confirm = Confirm
quarantine-emptying = Emptying…
quarantine-empty-heading = Nothing in quarantine.
quarantine-empty-bodyBoth = Anything an uninstall or a Deep Clean removes lands here first. It stays until you empty it, so a file taken by mistake is always recoverable.
quarantine-empty-bodyDeepCleanOnly = Anything a Deep Clean removes lands here first — it stays until you empty it. An uninstall's leftovers go straight to the Recycle Bin or are deleted for good; change that in Settings → Uninstall.
quarantine-empty-bodyUninstallOnly = Anything an uninstall's leftovers remove lands here first — it stays until you empty it. Deep Clean deletes files immediately or sends them to the Recycle Bin; change that in Settings → Cleanup.
quarantine-empty-bodyNeither = Nothing lands here right now. Deep Clean deletes immediately and an uninstall's leftovers go straight to the Recycle Bin or are deleted for good — set either of those back to Quarantine in Settings if you want a removal you can undo.
quarantine-deleteConfirmPrompt = Delete forever?
quarantine-restore = Restore
quarantine-restoring = Restoring…
quarantine-deletePermanently = Delete permanently
quarantine-deleteBatch = Delete batch
quarantine-deleteAll = Delete all { $n }
quarantine-restored = Restored { $name }.
quarantine-showAllFiles = Show all { $n } files
quarantine-showFewerFiles = Show fewer files
quarantine-deleting = Deleting…
startup-title = Startup
startup-subtitle = What runs when you sign in: the Run keys and Startup folders Windows reads, grouped by where they live — which is what decides who an entry affects and what it takes to remove it. An entry whose file is gone was left behind by a program that was removed carelessly, and Windows keeps trying to launch it every time.
startup-loading = Reading startup entries…
startup-loadError = Couldn't read the startup entries: { $error }
startup-empty-heading = Nothing runs at sign-in.
startup-empty-body = Prune checked the Run and RunOnce keys in both registry hives and both Startup folders. A program that adds itself later will appear here.
startup-counts-total =
    { $n ->
        [one] { $n } entry
       *[other] { $n } entries
    }
startup-counts-enabled = { $n } enabled
startup-counts-runningNow = { $n } running now
startup-counts-broken = { $n } pointing at a file that is gone
startup-columns-name = Startup name
startup-columns-command = Launch path
startup-columns-description = Description
startup-columns-publisher = Publisher
startup-columns-status = Status
startup-switchAriaLabel = Run { $name } at sign-in
startup-copyPath = Copy path
startup-pathCopied = Path copied.
startup-copyFailed = Couldn't copy that.
startup-status-invalid = Invalid
startup-status-running = Running
startup-status-notChecked = Not checked
startup-status-off = Off
startup-status-notRunning = Not running
startup-groups-Startup_20_folder_7c_machine = All users Startup folder
startup-groups-Startup_20_folder_7c_user = Current user Startup folder
startup-groups-Run_7c_user = Registry: HKCU Run
startup-groups-Run_7c_machine = Registry: HKLM Run
startup-groups-Run_20__28_32_2d_bit_29__7c_machine = Registry: HKLM Run (32-bit)
startup-groups-RunOnce_7c_user = Registry: HKCU RunOnce
startup-groups-RunOnce_7c_machine = Registry: HKLM RunOnce
startup-groups-RunOnce_20__28_32_2d_bit_29__7c_machine = Registry: HKLM RunOnce (32-bit)
startup-groups-Run_20__28_policy_29__7c_user = Registry: HKCU Policies\Explorer\Run
startup-groups-Run_20__28_policy_29__7c_machine = Registry: HKLM Policies\Explorer\Run
startup-groupEnabledOf = { $enabledCount } of { $total } enabled
startup-groupAdminNote = Changing these asks for administrator
startup-footerNote = Switching an entry off records the decision in StartupApproved, the same place Windows' own Startup Apps settings and Task Manager read and write. Nothing is deleted: the Run value or the shortcut stays where it is, so the change is reversible from here or from either of those.
startup-remove-button = Remove
startup-remove-removing = Removing…
startup-remove-toast = Removed { $name }.
startup-footerNoteSystem = A scheduled task is switched off on the task itself, and a service is set to start manually, so anything that needs it can still start it. Both switch back on the same way.
startup-removeInvalid-button = Remove { $n } invalid
startup-removeInvalid-removing = Removing…
startup-removeInvalid-toast =
    { $n ->
        [one] Removed { $n } invalid entry.
       *[other] Removed { $n } invalid entries.
    }
startup-removeInvalid-batchName = Invalid startup entries
startup-search-placeholder = Filter by name, path or publisher
startup-search-noMatches = No entries match “{ $query }”.
startup-menu-more = More actions for { $name }
startup-menu-run = Run now
startup-menu-end = End process
startup-menu-openLocation = Open location
startup-menu-openFolder = Open containing folder
startup-menu-copyPath = Copy launch path
startup-menu-remove = Remove
startup-menu-started = Started { $name }.
startup-menu-ended = Ended { $name }.
startup-menu-failed = That didn't work: { $error }
startup-add-button = Add entry…
startup-add-title = Add a startup entry
startup-add-name = Name
startup-add-command = Program
startup-add-commandHint = The program to start, with any arguments after it.
startup-add-browse = Browse…
startup-add-scope = Start for
startup-add-user = This user
startup-add-machine = All users
startup-add-machineNote = Adding for all users asks for administrator.
startup-add-kind = Starts
startup-add-run = Every sign-in
startup-add-runOnce = Next sign-in only
startup-add-folder = Shortcut in the Startup folder
startup-add-cancel = Cancel
startup-add-confirm = Add entry
startup-add-adding = Adding…
startup-add-added = Added { $name }.
startup-export-button = Export
startup-export-csv = CSV spreadsheet
startup-export-html = Web page
startup-export-txt = Plain text
startup-export-title = Startup entries
startup-export-location = Location
startup-removeDisabled-button = Remove { $n } disabled
startup-removeDisabled-removing = Removing…
startup-removeDisabled-toast =
    { $n ->
        [one] Removed { $n } disabled entry.
       *[other] Removed { $n } disabled entries.
    }
startup-removeDisabled-batchName = Disabled startup entries
duplicates-title = Duplicate files
duplicates-subtitle = Files that are byte-identical, not merely the same size. Point it at a folder you actually keep things in — reading a whole drive to compare it against itself takes far longer than it is worth, and finds mostly the machine's own copies of its own files.
duplicates-folderPlaceholder = Folder path, for example { $a }
duplicates-stoppedNote = Stopped — nothing was compared.
duplicates-recent-heading = Recent folders
duplicates-folderInputAriaLabel = Folder to search for duplicates
duplicates-stop = Stop
duplicates-findButton = Find duplicates
duplicates-compareNote = Compares sizes first, then a sample, then the whole file — so most files are never read.
duplicates-reading = Reading { $folder }
duplicates-readingNote = Sizes first, then a 64 KB sample of anything that shares one, then the full contents of whatever still matches.
duplicates-empty-heading = No duplicate files here.
duplicates-empty-scanned = { $count } files compared.
duplicates-empty-truncatedSuffix = {" "}The scan was cut short, so this is not the whole folder.
duplicates-summarySets =
    { $count ->
        [one] { $count } set
       *[other] { $count } sets
    }
duplicates-recoverable = { $formatted } recoverable
duplicates-keepOldest = Keep oldest
duplicates-keepNewest = Keep newest
duplicates-clear = Clear
duplicates-truncatedWarning = The scan was cut short, so there may be more sets than these.
duplicates-tags-keep = Keep
duplicates-tags-toQuarantine = To quarantine
duplicates-group-identicalCopies = { $count } identical copies · { $size } each
duplicates-group-allTickedWarning = Every copy in this set is ticked — untick one to keep it.
duplicates-footer-selected = { $count } selected · { $formatted }
duplicates-footer-moving = Moving…
duplicates-footer-wouldLose =
    { $count ->
        [one] { $count } set would lose every copy
       *[other] { $count } sets would lose every copy
    }
duplicates-footer-moveButton = Move selected to quarantine
duplicates-modal-label = Move duplicates to quarantine
duplicates-modal-heading =
    { $count ->
        [one] Move { $count } copy to quarantine?
       *[other] Move { $count } copies to quarantine?
    }
duplicates-modal-body = Moving them frees { $a } once you empty Quarantine. Every set keeps at least one copy, and nothing is deleted — restore any of it from the Quarantine screen.
duplicates-modal-cancel = Cancel
duplicates-modal-confirmButton = Move to quarantine
duplicates-toasts-moved =
    { $count ->
        [one] Moved { $count } copy to quarantine.
       *[other] Moved { $count } copies to quarantine.
    }
duplicates-toasts-restoreHint = Restore them from the Quarantine screen.
duplicates-toasts-failed = { $count } could not be moved.
duplicates-toasts-failedDetail = They may be open or on another drive.
deepClean-title = Deep Clean
deepClean-subtitle = Every cache, log, dump and leftover Prune knows how to find, measured on this machine rather than estimated. Nothing is deleted outright — everything Clean takes goes to Quarantine first, where you can put it back.
deepClean-subtitleDelete = Every cache, log, dump and leftover Prune knows how to find, measured on this machine rather than estimated. Clean deletes what you tick immediately and frees the space. It can't be undone.
deepClean-scanLog-header = Scan output
deepClean-scanLog-scanningAnnounce = Scanning { $total } locations.
deepClean-scanLog-finishedAnnounce = Scan finished. { $scanned } of { $total } locations measured.
deepClean-scanLog-searching = Searching your profile… { $items } items checked
deepClean-scanLog-wiping = Writing zeros… { $written } of { $total }
deepClean-scanLog-starting = Starting…
deepClean-scanLog-idle = Press Preview to measure what can be cleaned.
deepClean-emptyState = Nothing scanned yet.
deepClean-scanErrorPrefix = Couldn't scan: { $error }
deepClean-cleanErrorPrefix = Couldn't clean: { $error }
deepClean-cleanupComplete = Cleanup complete.
deepClean-cleanupStopped = Cleanup stopped.
deepClean-resultFreed = Freed { $formatted }
deepClean-resultMoved = Moved { $formatted } to Quarantine. The space comes back when you empty it.
deepClean-resultRecycled = Moved { $formatted } to the Recycle Bin. The space comes back when you empty it.
deepClean-openQuarantine = Open Quarantine
deepClean-resultWiped = Wrote { $size } of zeros over the free space, then deleted it. No space was freed.
deepClean-resultWipeStopped = Stopped after writing { $size } of zeros over the free space. The filler was deleted.
deepClean-resultLockedSuffix =
    { $count ->
        [one] {" "}— skipped { $count } locked file
       *[other] {" "}— skipped { $count } locked files
    }
deepClean-needsAdminBanner =
    { $count ->
        [one] { $count } item needs administrator access to measure and clean.
       *[other] { $count } items need administrator access to measure and clean.
    }
deepClean-cleanAsAdmin = Clean as administrator
deepClean-before-body = Prune measures every category on disk for real rather than estimating, which takes about half a minute.
deepClean-before-scanning = Scanning…
deepClean-before-preview = Preview
deepClean-hiddenNote =
    { $count ->
        [one] { $count } cleaner hidden because the software isn't installed. Settings › Cleanup to show them.
       *[other] { $count } cleaners hidden because the software isn't installed. Settings › Cleanup to show them.
    }
deepClean-footer-totalLabel = Total space to free:
deepClean-footer-notMeasuredYet = not measured yet
deepClean-footer-previewFirst = Preview first to see what will be freed.
deepClean-footer-unmeasuredSuffix = {" "}· { $count } not measured
deepClean-footer-modeQuarantine = Moves to Quarantine.
deepClean-footer-modeRecycle = Moves to the Recycle Bin.
deepClean-footer-modeDelete = Deletes immediately.
deepClean-footer-selectEverything = Select everything
deepClean-footer-clear = Clear
deepClean-footer-selectedCount = { $count } selected
deepClean-confirm-prompt =
    { $sizeKnown ->
        [true] { $count ->
            [one] Move { $count } item ({ $formatted }) to Quarantine?
           *[other] Move { $count } items ({ $formatted }) to Quarantine?
        }
       *[false] { $count ->
            [one] Move { $count } item (size not measured) to Quarantine?
           *[other] Move { $count } items (size not measured) to Quarantine?
        }
    }
deepClean-confirm-cancel = Cancel
deepClean-confirm-confirmButton = Move to Quarantine
deepClean-confirm-promptDelete =
    { $sizeKnown ->
        [true] { $count ->
            [one] Delete { $count } item ({ $formatted })? This can't be undone.
           *[other] Delete { $count } items ({ $formatted })? This can't be undone.
        }
       *[false] { $count ->
            [one] Delete { $count } item (size not measured)? This can't be undone.
           *[other] Delete { $count } items (size not measured)? This can't be undone.
        }
    }
deepClean-confirm-deleteButton = Delete
deepClean-confirm-promptRecycle =
    { $sizeKnown ->
        [true] { $count ->
            [one] Move { $count } item ({ $formatted }) to the Recycle Bin?
           *[other] Move { $count } items ({ $formatted }) to the Recycle Bin?
        }
       *[false] { $count ->
            [one] Move { $count } item (size not measured) to the Recycle Bin?
           *[other] Move { $count } items (size not measured) to the Recycle Bin?
        }
    }
deepClean-confirm-recycleButton = Move to Recycle Bin
deepClean-confirm-wipeNote = Includes wiping free disk space, which can take hours.
deepClean-confirm-cleaning = Cleaning…
deepClean-wipe-title = Wipe free disk space
deepClean-wipe-body = This overwrites the free space on the drive with zeros, then deletes the filler, so files you deleted earlier can't be recovered. It frees no space.
deepClean-wipe-ssdWarning = On an SSD with TRIM this does nothing useful and adds write wear. Use it on a hard disk, or when you know you need it.
deepClean-wipe-driveLine = Drive: { $drive }
deepClean-wipe-writeLine = About { $size } will be written.
deepClean-wipe-timeLine = Roughly { $duration }, from a one-second write test at { $speed }. The drive slows as it fills, so it can take longer.
deepClean-wipe-duration =
    { $hours ->
        [0] { $minutes } min
       *[other] { $hours } h { $minutes } min
    }
deepClean-wipe-reserveLine = { $size } always stays free so Windows keeps working.
deepClean-wipe-stopNote = Stop ends it at once and deletes the filler.
deepClean-wipe-measuring = Measuring the drive…
deepClean-wipe-estimateFailed = Couldn't measure the drive: { $error }
deepClean-wipe-cancel = Cancel
deepClean-wipe-confirm = Add to this clean
deepClean-stop = Stop
deepClean-rescan = Rescan
deepClean-clean = Clean
deepClean-tree-selectCategoryAriaLabel = Select everything under { $category }
deepClean-tree-atLeast = at least { $size }
deepClean-tree-longRunning = Takes a long time
deepClean-tree-losesData = Loses data
deepClean-tree-needsAdmin = needs admin
deepClean-tree-notInstalled = not installed
deepClean-tree-filterPlaceholder = Filter cleaners…
deepClean-tree-filterNone = No cleaners match that filter.
deepClean-tree-selectedOfTotal = { $n } of { $total } selected
deepClean-warning-title = Enable { $label }
deepClean-warning-remember = Remember my choice for { $label }
deepClean-warning-fallbackBody = This option removes data you may want to keep.
deepClean-warning-cancel = Cancel
deepClean-warning-enableAnyway = Enable anyway
deepClean-log-scan-partial = { $size }, partial
deepClean-log-scan-nothingToMeasure = nothing to measure
deepClean-log-scan-needsAdmin = needs admin
deepClean-log-scan-notInstalled = not installed
deepClean-log-scan-empty = empty
deepClean-log-execute-delete = Delete { $name }
deepClean-log-execute-wipe = Wipe { $name }
deepClean-log-execute-wiped = { $size } written
deepClean-log-execute-wipeStopped = stopped after { $size }
deepClean-log-execute-quarantine = Quarantine { $name }
deepClean-log-execute-recycle = Recycle { $name }
deepClean-log-execute-clear = Clear { $name }
deepClean-log-execute-compact = Compact { $name }
deepClean-log-execute-trim = Trim { $name }
deepClean-log-execute-registryEntries =
    { $n ->
        [one] { $n } registry entry
       *[other] { $n } registry entries
    }
deepClean-log-execute-alreadyAbsent = already absent
deepClean-log-execute-skipped = { $n } skipped
deepClean-log-execute-alreadyEmpty = already empty
deepClean-log-execute-locked = { $n } locked
deepClean-log-execute-lockedAfterSize = { $size }, { $n } locked
deepClean-locked-message =
    { $count ->
        [one] Skipped { $count } locked file.
       *[other] Skipped { $count } locked files.
    }
deepClean-locked-detail = Close the apps using them and clean again.
leftoverReview-groups-files = Files & folders
leftoverReview-groups-registryKeys = Registry keys
leftoverReview-groups-scheduledTasks = Scheduled tasks
leftoverReview-notRemoved = found, not removed
leftoverReview-checkFailed = Couldn't check { $label }.
leftoverReview-itemNote-valueOnly = Only the value "{ $valueName }" — the key it sits in is shared and stays
leftoverReview-itemNote-uninstallEntry = Add/Remove Programs entry
leftoverReview-destinations-quarantine-text = Selected items go to Quarantine, where you can restore them.
leftoverReview-destinations-quarantine-button = Remove selected
leftoverReview-destinations-recycle-text = Selected files go to the Recycle Bin. Registry keys are backed up before they are removed.
leftoverReview-destinations-recycle-button = Remove selected
leftoverReview-destinations-permanent-text = Selected files will be deleted permanently and can't be restored. Registry keys are backed up before they are removed.
leftoverReview-destinations-permanent-button = Delete permanently
leftoverReview-clean = No leftovers found — clean uninstall.
leftoverReview-done = Done
leftoverReview-foundWarning =
    { $count ->
        [one] Found { $count } leftover item the native uninstaller missed. Review before removing.
       *[other] Found { $count } leftover items the native uninstaller missed. Review before removing.
    }
leftoverReview-excludedNote =
    { $count ->
        [one] { $count } folder left out because it's in your exclusions.
       *[other] { $count } folders left out because they're in your exclusions.
    }
leftoverReview-registryExcludedNote = Registry keys left out because they're in your exclusions: { $count }.
leftoverReview-itemsSelected = items selected
leftoverReview-reclaimable = reclaimable
leftoverReview-skip = Skip
leftoverReview-selectAll = Select all
leftoverReview-clearAll = Clear
leftoverReview-noneSelectedHint = Tick at least one item above, or Skip.
uninstallModal-titleForce = Force remove { $name }
uninstallModal-titleNormal = Uninstall { $name }
uninstallModal-close = Close
uninstallModal-stillWaiting = Still waiting for the uninstaller. You can close this window; the uninstaller keeps running, and Prune will not scan for leftovers.
uninstallModal-runningWarning = { $name } is running right now. Close it first — an uninstaller usually fails on a program that is open, and can leave files behind that the next launch recreates.
uninstallModal-orphanedWarning = { $reason } Windows will keep listing it until the entry is removed.
uninstallModal-stillInstalledWarning = Prune ran { $name }'s uninstaller, but it is still installed.
uninstallModal-doneStats-folders = folders
uninstallModal-doneStats-files = files
uninstallModal-doneStats-registryKeys = registry keys
uninstallModal-doneStats-registryValues = registry values
uninstallModal-brokenIntro = Prune will search for files and registry keys matching this name, including its Add/Remove Programs entry, and show you everything before removing anything.
uninstallModal-searchForLabel = Search for
uninstallModal-searchHint = Taken from "{ $name }" without its version — installers name folders after the product, not the release. Edit it if the results look wrong.
uninstallModal-scanFailed = Scan failed: { $error }
uninstallModal-searchButton = Search for leftovers
uninstallModal-normalIntro = This runs { $name }'s own uninstaller, then scans for anything it leaves behind.
uninstallModal-uninstallFailed = Uninstall failed: { $error }
uninstallModal-startButton = Start uninstalling
uninstallModal-noWorkingUninstaller = No working uninstaller — searching by name instead
uninstallModal-noUninstallCommand = No uninstall command registered
uninstallModal-progress-runningNative = Running native uninstaller
uninstallModal-progress-backingUpRegistry = Backing up the registry
uninstallModal-progress-creatingRestorePoint = Creating a restore point
uninstallModal-progress-searchingLeftovers = Searching for leftovers
uninstallModal-progress-scanningLeftovers = Scanning for leftovers
uninstallModal-progress-checkingCommand = Checking filesystem, registry & scheduled tasks…
uninstallModal-removing-quarantine-title = Moving to Quarantine
uninstallModal-removing-quarantine-command = Nothing is deleted — every item can be restored
uninstallModal-removing-recycle-title = Sending to the Recycle Bin
uninstallModal-removing-recycle-command = Restore them from the Recycle Bin if you need to
uninstallModal-removing-permanent-title = Deleting permanently
uninstallModal-removing-permanent-command = These cannot be restored
uninstallModal-noScan = { $name }'s uninstaller has finished. The leftover scan is turned off in Settings, so nothing else was looked for.
uninstallModal-readyToScan-body = If { $name }'s own uninstaller is still finishing up, let it close first. Once it's done, click Scan for leftovers to look for anything it left behind.
uninstallModal-readyToScan-scanButton = Scan for leftovers
uninstallModal-removalFailed = Removal failed: { $error }
uninstallModal-done = Done
uninstallModal-summary-item =
    { $n ->
        [one] { $n } item
       *[other] { $n } items
    }
uninstallModal-failedFilesHeading =
    { $n ->
        [one] { $n } item couldn't be removed:
       *[other] { $n } items couldn't be removed:
    }
uninstallModal-failedRegistryKeysHeading =
    { $n ->
        [one] { $n } registry key couldn't be removed
       *[other] { $n } registry keys couldn't be removed
    }
uninstallModal-failedRegistryKeysNote = these usually need Prune to be running as administrator:
uninstallModal-noRestorePoint = No system restore point was created ({ $reason }).
uninstallModal-quarantineStillWorks = The Quarantine restore still works.
uninstallModal-autoRemoveLeftovers = Automatically remove everything the scan finds, without reviewing it first
batchUninstallModal-title =
    { $n ->
        [one] Uninstall { $n } program
       *[other] Uninstall { $n } programs
    }
batchUninstallModal-historyLabel = Batch uninstall: { $n } programs
batchUninstallModal-close = Close
batchUninstallModal-cancel = Cancel
batchUninstallModal-stillWaiting =
    { $more ->
        [true] Still waiting on this uninstaller. Its own window may be behind Prune. Choose Stop after this one to skip the remaining programs once it finishes.
       *[false] Still waiting on this uninstaller. Its own window may be behind Prune.
    }
batchUninstallModal-stopAfterThis = Stop after this one
batchUninstallModal-stopping = Stopping after this one…
batchUninstallModal-statusSkipped = skipped
batchUninstallModal-stoppedNote = Stopped early. Not started: { $n }.
batchUninstallModal-registryOnlyIntro = Each app is removed through Windows in turn, and there is no leftover scan afterwards: Windows removes an app's own data along with it.
batchUninstallModal-mixedIntro =
    { $hasStore ->
        [true] Each program's own uninstaller runs in turn, then Prune scans for what they leave behind and shows you everything before removing any of it. Store apps are removed through Windows instead, with no leftover scan afterwards.
       *[false] Each program's own uninstaller runs in turn, then Prune scans for what they leave behind and shows you everything before removing any of it.
    }
batchUninstallModal-oneAtATime = One at a time, because Windows only allows one install or uninstall at once. Some uninstallers will show their own windows and ask you questions.
batchUninstallModal-storeWarning =
    { $count ->
        [one] The Store app in this batch cannot be restored from Quarantine: removing it takes the app and its saved data, and getting it back means reinstalling it from the Store.
       *[other] The { $count } Store apps in this batch cannot be restored from Quarantine: removing one takes the app and its saved data, and getting it back means reinstalling it from the Store.
    }
batchUninstallModal-runsBefore = runs before { $name }
batchUninstallModal-reported = { $bytes } reported
batchUninstallModal-unknownSizeSuffix = , { $n } of unknown size
batchUninstallModal-startButton = Start uninstalling
batchUninstallModal-status-waiting = waiting
batchUninstallModal-status-uninstalling = uninstalling…
batchUninstallModal-status-removed = uninstalled
batchUninstallModal-status-failed = failed
batchUninstallModal-removingLine-quarantine = Moving leftovers to Quarantine…
batchUninstallModal-removingLine-recycle = Sending leftovers to the Recycle Bin…
batchUninstallModal-removingLine-permanent = Deleting leftovers permanently…
batchUninstallModal-scanningLine = Scanning for leftovers…
batchUninstallModal-readyToScan-body =
    { $n ->
        [one] { $n } uninstaller finished running. Some — game launchers especially — keep removing files in the background after their own window closes. Give it a moment if you're not sure, then click Scan for leftovers to check for anything left behind.
       *[other] { $n } uninstallers finished running. Some — game launchers especially — keep removing files in the background after their own window closes. Give it a moment if you're not sure, then click Scan for leftovers to check for anything left behind.
    }
batchUninstallModal-readyToScan-scanButton = Scan for leftovers
batchUninstallModal-uninstalledOf = Uninstalled { $removed } of { $total }.
batchUninstallModal-failedHeading =
    { $n ->
        [one] { $n } couldn't be uninstalled and was left alone:
       *[other] { $n } couldn't be uninstalled and were left alone:
    }
batchUninstallModal-removeLeftoversFailed = Couldn't remove leftovers: { $error }
batchUninstallModal-noScanSettingsOff = The leftover scan is turned off in Settings, so nothing was looked for.
batchUninstallModal-noScanStore = There is no leftover scan after a Store app: Windows removes an app's own data along with it.
batchUninstallModal-done = Done
batchUninstallModal-summary-recycle = Uninstalled { $programs } and sent { $items } to the Recycle Bin ({ $freed }).
batchUninstallModal-summary-permanent = Uninstalled { $programs } and deleted { $items } permanently, freeing { $freed }.
batchUninstallModal-summary-quarantine = Uninstalled { $programs } and moved { $items } to Quarantine ({ $freed }).
batchUninstallModal-summary-programs =
    { $n ->
        [one] { $n } program
       *[other] { $n } programs
    }
batchUninstallModal-summary-items =
    { $n ->
        [one] { $n } leftover item
       *[other] { $n } leftover items
    }
batchUninstallModal-noRestorePoint = No system restore point was created ({ $reason }).
batchUninstallModal-restorePointFallback = not available
batchUninstallModal-quarantineNote = Everything above is still in Quarantine and can be put back.
batchUninstallModal-failedRegistryKeys =
    { $n ->
        [one] { $n } registry key couldn't be removed — these usually need Prune to be running as administrator.
       *[other] { $n } registry keys couldn't be removed — these usually need Prune to be running as administrator.
    }
bugReport-title = Report a bug
bugReport-intro = Opens a pre-filled issue on GitHub. Nothing is sent by Prune itself, and you see everything before it goes anywhere.
bugReport-summaryLabel = Summary (optional)
bugReport-detailsLabel = What went wrong?
bugReport-detailsPlaceholder = What you did, what you expected, and what happened instead.
bugReport-includedHeading = What will be included
bugReport-includedText = The text you write here
bugReport-includedVersion = Prune version
bugReport-includedWindows = Windows version
bugReport-includedArch = Architecture
bugReport-includedProgramsFound = Installed programs found: { $count }
bugReport-includedNothingElse = Nothing else is collected: no file paths, no file names, no user name — just a count of installed programs, once it's known.
bugReport-publicNote = Reports on GitHub are public, so do not paste anything private. You need a free GitHub account to post one.
bugReport-cancel = Cancel
bugReport-open = Open on GitHub
bugReport-opening = Opening…
bugReport-opened = Your browser should now show the report on GitHub. Post the issue there to send it. If nothing opened, copy the report and paste it into a new issue instead.
bugReport-close = Close
bugReport-failed = Could not open the report
bugReport-copy = Copy report
bugReport-copied = Copied
bugReport-discardPrompt = Discard this report?
bugReport-keepWriting = Keep writing
bugReport-discard = Discard
shortcutsModal-title = Keyboard shortcuts
shortcutsModal-close = Close
shortcutsModal-or = or
shortcutsModal-footer = A chord is ignored while you are typing in a field, so Ctrl+F still reaches the search box you are already in.
shortcutsModal-actions-focusSearch = Focus the search box
shortcutsModal-actions-openSettings = Open Settings
shortcutsModal-actions-showThisList = Show this list
shortcutsModal-actions-closeDialog = Close a dialog
shortcutsModal-actions-moveBetweenControls = Move between controls; inside a dialog, focus stays in it
shortcutsModal-actions-zoomInOut = Make text larger or smaller
shortcutsModal-actions-zoomReset = Reset text size
shortcutsModal-actions-goToScreen = Go to a screen, in side bar order
themeToggle-optionSystem = System
themeToggle-optionLight = Light
themeToggle-optionDark = Dark
toastHost-dismiss = Dismiss notification
updateButton-restartToUpdate = Restart to update to Prune { $version }
updateButton-updateTo = Update to Prune { $version }
updateButton-downloadProgress = Download progress
updateButton-restarting = Restarting…
updateButton-restartToUpdateShort = Restart to update to { $version }
updateButton-updateToShort = Update to { $version }
updateButton-couldNotUpdate = Couldn't update to { $version }
updateButton-openDownloadPage = Open the download page
updateButton-tryAgain = Try again
updateScreen-youHave = You have { $version }
updateScreen-now = Update now
updateScreen-later = Later
updateScreen-closes = Prune closes and opens again by itself.
updateScreen-downloading = Downloading Prune { $version }
updateScreen-keepUsing = You can keep using Prune while it downloads.
app-installedApplications = Applications
app-applicationsSummary =
    { $count ->
        [one] { $count } installed application · { $size }
       *[other] { $count } installed applications · { $size }
    }
app-applicationsSummaryFiltered = { $shown } of { $total } shown · { $size }
app-removeStoreApp = Remove { $name }
diskMapV3-large-tooLarge = The drive has more files than Prune could hold in one scan. Use “{ $a }” to scan it a folder at a time, or exclude large folders in Settings.
diskMapV3-large-foldedNote = Each folder lists its { $a } largest files; the other { $b } files are summed into one row per folder. They still count toward every total and the file-type figures.
diskMapV3-large-foldedFloorNote = This drive has so many files that only files of { $b } or larger are listed individually; the other { $a } files are summed into one row per folder. They still count toward every total and the file-type figures.
diskMapV3-drives-label = Drives
diskMapV3-drives-system = System
diskMapV3-drives-removable = Removable
diskMapV3-drives-usage = { $a } of { $b } used
diskMapV3-drives-scanned = Scanned
diskMapV3-drives-alsoScan = Also scan these drives
diskMapV3-drives-alsoScanNote = Drives scanned together share one administrator prompt.
diskMapV3-drives-notNtfs = Only NTFS drives can be fast scanned.
diskMapV3-drives-failed = Could not scan { $a }: { $b }
diskMapV3-elevation-runningAsAdmin = Prune is running as administrator, so this scan starts without a prompt.
diskMapV3-elevation-why = Windows only lets administrators read a drive’s file index directly, which is what makes this scan fast.
diskMapV3-elevation-restartHint = Restart Prune as administrator once and later fast scans need no prompt.
diskMapV3-elevation-restartButton = Restart Prune as administrator
diskMapV3-elevation-restarting = Restarting…
diskMapV3-elevation-restartDeclined = Not approved — Prune is still running as before.
diskMapV3-elevation-restartFailed = Could not restart as administrator: { $a }
diskMapV3-columns-allocated = Allocated
diskMapV3-columns-name = Name
diskMapV3-totals-line = { $a } counted · { $b } on disk · { $c } in use on the volume
diskMapV3-totals-lineNoVolume = { $a } counted · { $b } on disk
diskMapV3-totals-hardLinkNote = { $a } files with several names are counted once.
diskMapV3-filesView-sortBy = Sort by
diskMapV3-search-label = Search names
diskMapV3-search-placeholder = Text, * ? or /regex/
diskMapV3-search-clear = Clear search
diskMapV3-search-invalid = That pattern is not valid.
diskMapV3-search-noMatches = Nothing here matches "{ $a }".
diskMapV3-export-csv = Export CSV
diskMapV3-export-png = Save map as PNG
diskMapV3-export-failed = Could not export: { $a }
diskMapV3-export-done = Exported { $a }
diskMapV3-menu-properties = Properties
diskMapV3-menu-exclude = Exclude this folder
diskMapV3-props-path = Path
diskMapV3-props-type = Type
diskMapV3-props-close = Close
diskMapV3-toasts-excluded = { $a } will be skipped by future scans.
diskMapV3-toasts-alreadyExcluded = { $a } is already excluded.
diskMapV3-toasts-excludeFailed = Could not save that exclusion.
diskMapV3-saved-title = Saved scans
diskMapV3-saved-nameField = Name for this scan
diskMapV3-saved-save = Save current scan
diskMapV3-saved-saving = Saving…
diskMapV3-saved-saved = Saved scan "{ $a }".
diskMapV3-saved-nothingToSave = Scan a drive first, then you can save it here.
diskMapV3-saved-empty = No saved scans yet.
diskMapV3-saved-load = Open
diskMapV3-saved-delete = Delete
diskMapV3-saved-deleteConfirm = Delete "{ $a }" for good?
diskMapV3-saved-selectForCompare = Select { $a } to compare
diskMapV3-saved-compare = Compare selected
diskMapV3-saved-pickTwo = Pick two scans to compare.
diskMapV3-saved-partial = Partial
diskMapV3-saved-viewing = Viewing the saved scan "{ $a }" from { $b }. This is not your drive as it is now.
diskMapV3-saved-closeView = Back to the live scan
diskMapV3-saved-failed = Saved scans: { $a }
diskMapV3-compare-title = From "{ $a }" to "{ $b }"
diskMapV3-compare-total = Total change: { $a }
diskMapV3-compare-grew = Grew the most
diskMapV3-compare-shrank = Shrank the most
diskMapV3-compare-added = New folders
diskMapV3-compare-removed = Removed folders
diskMapV3-compare-none = Nothing in this group.
diskMapV3-compare-back = Back to the list
diskMapV3-compare-loading = Comparing…
diskMapV3-crawl-note = Reads every folder, one at a time. A whole drive takes a while: results appear as they are found, and you can stop at any time and keep what was read.
diskMapV3-crawl-limit = Needs no permission. A whole drive takes much longer than the fast scan, but you see results as they arrive and can stop whenever you like.
diskMapV3-crawl-partialNote = Showing what has been read so far. Sizes keep growing until the scan finishes.
deepCleanV3-cache-lastMeasured = Last measured: { $a }
deepCleanV3-cache-usingLastScan = Showing the last scan. Rescan to measure again.
deepCleanV3-cache-confirmNote = Sizes are from the last scan. Each item is checked again as it is cleaned.
deepCleanV3-cache-filesNeedRescan = The list of largest files needs a fresh scan.
deepCleanV3-cache-cleanedRescan = Cleaned — rescan to measure
deepCleanV3-overwrite-title = Overwrite files before deleting
deepCleanV3-overwrite-description = When Prune deletes something for good (Delete now, or Delete permanently after an uninstall), it first writes over the file's contents. This is slower, and it is not reliable on SSDs, copy-on-write or journaling file systems, or in synced or backed-up folders. It does not apply to Quarantine or the Recycle Bin.
deepCleanV3-overwrite-passes = Overwrite passes
deepCleanV3-overwrite-pass1 = 1 pass (zeros)
deepCleanV3-overwrite-pass3 = 3 passes (random data)
deepCleanV3-shred-open = Shred files…
deepCleanV3-shred-title = Shred files and folders
deepCleanV3-shred-intro = Choose files or folders to overwrite and delete. Shredded items cannot be recovered, and they skip Quarantine and the Recycle Bin.
deepCleanV3-shred-chooseFiles = Choose files…
deepCleanV3-shred-chooseFolders = Choose folders…
deepCleanV3-shred-dropHint = Or drop files and folders here
deepCleanV3-shred-typeLabel = Paths, one per line
deepCleanV3-shred-add = Add to list
deepCleanV3-shred-remove = Remove { $a } from the list
deepCleanV3-shred-empty = Nothing chosen yet.
deepCleanV3-shred-continue = Continue
deepCleanV3-shred-ssdNote = Overwriting is not reliable on SSDs, copy-on-write or journaling file systems, or in synced or backed-up folders.
deepCleanV3-shred-confirmTitle = Shred these permanently?
deepCleanV3-shred-confirmBody = Files to shred: { $a } ({ $b }). Their contents cannot be recovered, and nothing goes to Quarantine or the Recycle Bin.
deepCleanV3-shred-truncated = There are so many files that the count stopped early. The real total is larger.
deepCleanV3-shred-refusedHeading = Left alone because they are protected: { $a }
deepCleanV3-shred-confirmButton = Shred permanently
deepCleanV3-shred-running = Shredding…
deepCleanV3-shred-progress = Files shredded: { $a } ({ $b })
deepCleanV3-shred-resultDone = Done. Files shredded: { $a } ({ $b }).
deepCleanV3-shred-resultStopped = Stopped. Files shredded: { $a } ({ $b }).
deepCleanV3-shred-failedHeading = Could not be shredded: { $a }
deepCleanV3-shred-done = Done
deepCleanV3-shred-error = Shredding failed: { $a }
deepCleanV3-wipe-body = This overwrites the free space on the drive you choose, then deletes the filler, so files you deleted earlier can't be recovered. It frees no space.
deepCleanV3-wipe-driveLabel = Drive to wipe
deepCleanV3-wipe-driveOption = { $a } · { $b } free of { $c }
deepCleanV3-wipe-progressPass = Pass { $a } of { $b }: writing random data… { $c } of { $d }
deepCleanV3-wipe-resultRandom = Wrote { $a } of random data over the free space in { $b } passes, then deleted it. No space was freed.
deepCleanV3-wipe-resultRandomStopped = Stopped after writing { $a } of random data over the free space. The filler was deleted.
deepCleanV3-locked-scheduled = Locked files to be deleted at the next restart: { $a }.
deepCleanV3-locked-needsAdmin = Some locked files could not be scheduled for deletion at restart, because that needs administrator rights.
deepCleanV3-protected-banner =
    { $a ->
        [one] { $a } item is protected by Windows and can't be measured or cleaned, even as administrator.
       *[other] { $a } items are protected by Windows and can't be measured or cleaned, even as administrator.
    }
deepCleanV3-protected-item = protected
deepCleanV3-files-show = Show files in { $a }
deepCleanV3-files-hide = Hide files in { $a }
deepCleanV3-files-heading = Largest files first: showing { $a } of { $b }
deepCleanV3-files-biggest = Largest: { $a }
deepCleanV3-custom-category = Custom
deepCleanV3-custom-ruleName = Custom locations
deepCleanV3-custom-ruleDescription = Files and folders you added yourself in Settings.
deepCleanV3-custom-description = Add files, folders or patterns, such as D:\Games\Cache\*.tmp, to Deep Clean. They appear as a rule of their own, never ticked by default, and still respect your exclusions, the recent-files guard and the protected places.
deepCleanV3-custom-ariaLabel = Location to add
deepCleanV3-custom-remove = Stop cleaning { $a }
deepCleanV3-custom-empty = No custom locations yet.
deepCleanV3-custom-error-empty = Type a path first.
deepCleanV3-custom-error-relative = Write a full path, such as D:\Games\Cache, or start with a variable like %LOCALAPPDATA%.
deepCleanV3-custom-error-climb = A path with .. in it is not allowed.
deepCleanV3-custom-error-protected = That is a protected place (Windows, Program Files, a whole drive or a user profile).
deepCleanV3-custom-error-wildcard = Put the * lower down, inside a folder (D:\Games\Cache\*), not at the top of a drive.
deepCleanV3-custom-error-long = That path is too long.
deepCleanV3-custom-error-failed = Couldn't save: { $a }
deepCleanV3-imported-title = Imported cleaners
deepCleanV3-imported-description = Import a cleaner file (.xml). Prune brings over its delete options and tells you exactly what it skipped. Imported rules are never ticked by default and stay out of protected places.
deepCleanV3-imported-button = Import cleaner…
deepCleanV3-imported-empty = No imported cleaners.
deepCleanV3-imported-meta = Options imported: { $a }
deepCleanV3-imported-remove = Remove { $a }
deepCleanV3-imported-badge = Imported
deepCleanV3-imported-reportDone = Imported { $a }. Options: { $b } imported, { $c } skipped. Actions: { $d } imported, { $e } skipped.
deepCleanV3-imported-reportNothing = Nothing was imported from { $a }. Options skipped: { $b }. Actions skipped: { $c }.
deepCleanV3-imported-skip-command = Unsupported command { $a }: { $b }
deepCleanV3-imported-skip-search = Unsupported search type { $a }: { $b }
deepCleanV3-imported-skip-filter = Actions with a regular-expression filter: { $b }
deepCleanV3-imported-skip-os = Meant for another system ({ $a }): { $b }
deepCleanV3-imported-skip-variable = Unknown variable { $a }: { $b }
deepCleanV3-imported-skip-path = Unusable or unsafe paths: { $b }
deepCleanV3-imported-error-tooLarge = That file is too large to be a cleaner.
deepCleanV3-imported-error-notXml = That is not valid XML.
deepCleanV3-imported-error-notCleaner = That is not a cleaner file.
deepCleanV3-imported-error-noId = That cleaner has no id.
deepCleanV3-imported-error-failed = Couldn't import: { $a }
uninstallerV3-scanMode-label = Leftover scan
uninstallerV3-scanMode-safe = Safe
uninstallerV3-scanMode-moderate = Moderate
uninstallerV3-scanMode-advanced = Advanced
uninstallerV3-scanMode-safeHint = Only this program's own install folder and registry key.
uninstallerV3-scanMode-moderateHint = The usual places, matched by name.
uninstallerV3-scanMode-advancedHint = Searches many more places, several folders deep. Finds more, but more of it needs a careful look. Slower.
uninstallerV3-review-services = Services
uninstallerV3-review-tier-certain = Certain
uninstallerV3-review-tier-likely = Likely
uninstallerV3-review-tier-possible = Possible
uninstallerV3-review-tier-certainHint = Inside the program's own folder, or named by its own entries.
uninstallerV3-review-tier-likelyHint = Named after the program.
uninstallerV3-review-tier-possibleHint = Matched only by the publisher's name or one word of the program's. Not ticked; check each one.
uninstallerV3-review-protectedNote = Left out because they belong to Windows or to other installed programs: { $n }.
uninstallerV3-review-truncatedNote = The search stopped early to stay quick, so there may be more.
uninstallerV3-tasks-removed = Scheduled tasks removed: { $n }. Their definitions are saved under Backups on the Quarantine screen, where they can be restored.
uninstallerV3-tasks-failedHeading = Scheduled tasks that could not be removed: { $n }
uninstallerV3-forced-button = Forced uninstall…
uninstallerV3-forced-title = Forced uninstall
uninstallerV3-forced-modalTitle = Forced uninstall of { $n }
uninstallerV3-forced-intro = For software that is not listed, or whose uninstaller is gone. Give its name, choose the folder it was installed in, or both, and Prune searches deeply for what it left behind. You review everything before anything is removed.
uninstallerV3-forced-nameLabel = Program name
uninstallerV3-forced-namePlaceholder = Optional if you choose a folder
uninstallerV3-forced-folderLabel = Install folder
uninstallerV3-forced-folderPlaceholder = Optional if you enter a name
uninstallerV3-forced-browse = Browse…
uninstallerV3-forced-continue = Continue
uninstallerV3-forced-needOne = Enter a name or choose a folder to continue.
uninstallerV3-forced-pickFailed = Couldn't open the folder dialog: { $m }
uninstallerV3-forced-scanIntro = Prune will search for files, registry entries and scheduled tasks that match this name and folder. Nothing is removed until you have reviewed it.
uninstallerV3-forced-folderLine = Folder: { $f }
uninstallerV3-monitor-button = Install with monitoring…
uninstallerV3-monitor-title = Install with monitoring
uninstallerV3-monitor-intro = Choose an installer. Prune records what is on this PC, runs the installer, then records again. Uninstalling that program later removes exactly what its installer added. Anything else changing on the PC meanwhile can end up in the record, so keep it quiet.
uninstallerV3-monitor-installerLabel = Installer
uninstallerV3-monitor-installerPlaceholder = A .exe or .msi file
uninstallerV3-monitor-start = Start monitoring
uninstallerV3-monitor-starting = Taking the "before" snapshot. This can take a minute.
uninstallerV3-monitor-installing = The installer is running. Install the program as you normally would; Prune is waiting for it.
uninstallerV3-monitor-exited = The installer has closed. If the program is still installing in the background, wait for it to finish, then press Done installing.
uninstallerV3-monitor-analyzing = Comparing this PC with the "before" snapshot…
uninstallerV3-monitor-doneInstalling = Done installing
uninstallerV3-monitor-cancel = Cancel monitoring
uninstallerV3-monitor-doneLinked = Recorded the install of { $n }. It now carries a Monitored badge in Applications.
uninstallerV3-monitor-doneUnlinked = The installer added no Add/Remove Programs entry, so this record is not linked to a program. You can delete it below.
uninstallerV3-monitor-doneCounts = Recorded: { $f } files and folders, { $k } registry entries, { $t } scheduled tasks, { $s } services.
uninstallerV3-monitor-partialNote = The snapshot stopped early to stay quick, so the record may be incomplete.
uninstallerV3-monitor-failed = Monitoring stopped: { $m }
uninstallerV3-monitor-tracesHeading = Recorded installs
uninstallerV3-monitor-traceCounts = { $f } files and folders, { $k } registry entries
uninstallerV3-monitor-deleteTrace = Delete
uninstallerV3-monitor-deleteTraceFor = Delete the record of { $n }
uninstallerV3-monitor-unlinked = Not linked to a program
uninstallerV3-monitor-badge = Monitored
uninstallerV3-monitor-menuDelete = Delete install trace
uninstallerV3-monitor-traceDeleted = Install trace deleted
uninstallerV3-monitor-traceDeleteFailed = Couldn't delete the install trace
uninstallerV3-monitor-pickFailed = Couldn't open the file dialog: { $m }
uninstallerV3-monitor-startFailed = Couldn't start monitoring: { $m }
uninstallerV3-monitor-traceFile-import = Import…
uninstallerV3-monitor-traceFile-exportAll = Export all
uninstallerV3-monitor-traceFile-export = Export
uninstallerV3-monitor-traceFile-exportFor = Export the record of { $n }
uninstallerV3-monitor-traceFile-hint = Export saves these records to a .prunetraces file. Import brings them back, on this PC or on another one with the same programs.
uninstallerV3-monitor-traceFile-empty = No installs recorded yet.
uninstallerV3-monitor-traceFile-notInstalled = Not installed here
uninstallerV3-monitor-traceFile-importedToast = Install traces imported: { $i }. Already here, skipped: { $s }. Rejected: { $r }.
uninstallerV3-monitor-traceFile-importFailed = Couldn't import the file: { $m }
uninstallerV3-monitor-traceFile-exportFailed = Couldn't export: { $m }
uninstallerV3-monitor-traceFile-error-tooLarge = That file is too large to be an install trace file (the limit is 16 MB).
uninstallerV3-monitor-traceFile-error-notJson = That file isn't an install trace file: it isn't readable JSON.
uninstallerV3-monitor-traceFile-error-notTraceFile = That file isn't an install trace file exported by Prune.
uninstallerV3-monitor-traceFile-error-newerVersion = That file was exported by a newer version of Prune. Update Prune to import it.
uninstallerV3-monitor-traceFile-error-tooMany = That file holds more than 1000 install traces, more than Prune imports at once.
uninstallerV3-hunter-button = Hunter
uninstallerV3-hunter-title = Hunter
uninstallerV3-hunter-intro = Prune minimizes and a small crosshair appears on top of your screen. Drag it onto any window and let go, and Prune tells you which program the window belongs to. Nothing in that window is clicked. Esc or the × on the crosshair cancels.
uninstallerV3-hunter-start = Start hunting
uninstallerV3-hunter-hunting = Drag the crosshair onto any window, then let go. Esc to cancel.
uninstallerV3-hunter-cancel = Cancel hunt
uninstallerV3-hunter-cancelled = Hunt cancelled.
uninstallerV3-hunter-noWindow = Couldn't tell which window that was.
uninstallerV3-hunter-nothing = Nothing to identify there. Drop the crosshair on a program's window, not on the desktop or the taskbar.
uninstallerV3-hunter-unreadable = Prune couldn't read the program behind that window. A window that runs as administrator can only be read when Prune runs as administrator too.
uninstallerV3-hunter-needsApp = Hunter works in the Prune desktop app, not in a web browser.
uninstallerV3-hunter-widgetHint = Drag onto a window
uninstallerV3-hunter-widgetCancel = Cancel
uninstallerV3-hunter-failed = The hunt couldn't run: { $m }
uninstallerV3-hunter-belongsTo = This window belongs to the installed program { $n }.
uninstallerV3-hunter-notInstalled = This window's program is not in your installed programs list. It may be portable, or its entry may be gone.
uninstallerV3-hunter-isPrune = That is Prune itself.
uninstallerV3-hunter-disableStartup = Stop { $n } starting with Windows
uninstallerV3-hunter-startupDisabled = { $n } will no longer start with Windows.
uninstallerV3-hunter-startupFailed = Couldn't change the startup entry: { $m }
uninstallerV3-hunter-endProcess = End process
uninstallerV3-hunter-endConfirm = Unsaved work in it will be lost.
uninstallerV3-hunter-endNow = End it now
uninstallerV3-hunter-keep = Keep it running
uninstallerV3-hunter-ended = { $n } was ended.
uninstallerV3-hunter-endFailed = Couldn't end the process: { $m }
uninstallerV3-hunter-again = Hunt again
uninstallerV3-backups-tab = Backups
uninstallerV3-backups-intro = What Prune saved before it changed something that has no Recycle Bin: full registry exports taken before an uninstall, and the definitions of scheduled tasks it removed. Quarantine holds the leftover files and keys.
uninstallerV3-backups-emptyHeading = No backups yet
uninstallerV3-backups-emptyBody = Turn on the registry backup before uninstalling in Settings, or remove a scheduled task, and the backup appears here.
uninstallerV3-backups-kindRegistry = Registry export
uninstallerV3-backups-kindTask = Scheduled tasks
uninstallerV3-backups-items = Items: { $n }
uninstallerV3-backups-restoring = Restoring…
uninstallerV3-backups-confirmRestoreRegistry = This imports the saved registry export back. It merges: what the backup holds is restored and nothing added since is removed. Machine-wide keys may ask for administrator approval. Large exports can take a minute.
uninstallerV3-backups-confirmRestoreTask = This registers the saved scheduled tasks again. A task that needs administrator rights will ask for approval.
uninstallerV3-backups-restoreNow = Restore now
uninstallerV3-backups-confirmDelete = Delete this backup for good? Nothing can restore it afterward.
uninstallerV3-backups-deleteNow = Delete backup
uninstallerV3-backups-restored = Items restored from the backup of { $n }: { $c }.
uninstallerV3-backups-failedHeading = Not restored: { $n }
uninstallerV3-backups-loadError = Couldn't load the backups: { $m }
uninstallerV3-history-tab = History
uninstallerV3-history-count = Uninstalls recorded: { $n }
uninstallerV3-history-emptyHeading = No uninstalls recorded yet
uninstallerV3-history-emptyBody = Each program you uninstall with Prune is listed here, with how its leftover scan went.
uninstallerV3-history-clear = Clear history
uninstallerV3-history-clearConfirm = Delete every entry? This cannot be undone.
uninstallerV3-history-clearNow = Delete all
uninstallerV3-history-selectPrompt = Select an entry to see its details.
uninstallerV3-history-details = Details
uninstallerV3-history-loadError = Couldn't load the history: { $m }
uninstallerV3-history-viewAll = View all history
uninstallerV3-history-kind-uninstall = Uninstall
uninstallerV3-history-kind-forced = Forced uninstall
uninstallerV3-history-kind-store = Store app
uninstallerV3-history-kind-batch = Batch uninstall
uninstallerV3-history-kind-chocolatey = Chocolatey package
uninstallerV3-history-kind-feature = Windows feature
uninstallerV3-history-kind-update = Windows update
uninstallerV3-history-outcome-uninstalled = Uninstalled
uninstallerV3-history-outcome-removed = Leftovers removed
uninstallerV3-history-outcome-partial = Partly removed
uninstallerV3-history-destination-quarantine = Quarantine
uninstallerV3-history-destination-recycle = Recycle Bin
uninstallerV3-history-destination-permanent = Deleted permanently
uninstallerV3-history-field-date = Date
uninstallerV3-history-field-kind = Type
uninstallerV3-history-field-outcome = Outcome
uninstallerV3-history-field-found = Leftovers found
uninstallerV3-history-field-removed = Leftovers removed
uninstallerV3-history-field-freed = Space freed
uninstallerV3-history-field-destination = Sent to
uninstallerV3-history-field-tasks = Scheduled tasks removed
uninstallerV3-history-field-restorePoint = Restore point
uninstallerV3-history-field-registryBackup = Registry backup
uninstallerV3-history-field-quarantineBatch = Quarantine batch
uninstallerV3-history-restoreCreated = Created
uninstallerV3-history-restoreNotCreated =
    { $r ->
        [none] Not created
       *[other] Not created ({ $r })
    }
uninstallerV3-extensions-manage = Copy page address
uninstallerV3-extensions-manageAria = Copy page address for { $n }
uninstallerV3-extensions-copied = Copied the extension's page address. Paste it into { $b }'s address bar. Prune can't remove an extension itself; remove it there.
uninstallerV3-extensions-failed = Couldn't copy the page address
runAsAdminV3-title = Always run as administrator
runAsAdminV3-description = Starts Prune with administrator rights every time, using Windows' own “Run this program as administrator” setting for this copy of Prune. The fast Disk Map scan, machine-wide leftovers and scheduled tasks then need no extra prompts. You can turn it off here at any time.
runAsAdminV3-costsHeading = What it costs
runAsAdminV3-costUac = Windows asks for your approval every time Prune starts.
runAsAdminV3-costDragDrop = A program running as administrator can't receive files dragged from a normal Explorer window, so dragging files or folders into Prune stops working. Use the file chooser buttons instead.
runAsAdminV3-costStartup = It can't start silently when you sign in, because Windows asks for approval first.
runAsAdminV3-costRights = Everything Prune does runs with full rights, so a mistake can reach protected files.
runAsAdminV3-nextStart = Takes effect the next time Prune starts.
runAsAdminV3-running = Prune is running as administrator now.
runAsAdminV3-unsupported = Available in the installed Prune app. This copy can't set it.
runAsAdminV3-startupConflict = Prune is set to start with Windows, and Windows won't start a program that runs as administrator silently at sign-in: it asks for approval every time, or doesn't start. Turn that off in “Startup” if you'd rather not.
runAsAdminV3-saveFailed = Couldn't change this setting: { $m }
runAsAdminV3-loadFailed = Couldn't read this setting: { $m }
dashboardQolV3-clean-title = Clean recommended
dashboardQolV3-clean-intro = Cleans only what Prune marks as recommended, never anything that loses data. You see the total and where it goes before anything is removed.
dashboardQolV3-clean-measureFirst = Nothing has been measured yet. Prune measures first, then asks before it cleans.
dashboardQolV3-clean-measure = Measure and review
dashboardQolV3-clean-found = Can be cleaned: { $a }
dashboardQolV3-clean-nothing = Nothing recommended needs cleaning right now.
dashboardQolV3-clean-review = Review and clean
dashboardQolV3-clean-confirmQuarantine = Move { $a } to Quarantine?
dashboardQolV3-clean-confirmRecycle = Move { $a } to the Recycle Bin?
dashboardQolV3-clean-confirmDelete = Delete { $a } now? This can't be undone.
dashboardQolV3-clean-progress = Cleaning… { $a } of { $b }
dashboardQolV3-clean-done = Done
dashboardQolV3-stats-freed = Prune has freed { $a } since { $b }.
dashboardQolV3-stats-freedNoDate = Prune has freed { $a }.
dashboardQolV3-stats-note = Files moved to Quarantine count once you empty it.
dashboardQolV3-lowDisk-banner = Drive { $a } is running low on space: { $b } free ({ $c }%).
dashboardQolV3-lowDisk-openDiskMap = Open Disk Map
dashboardQolV3-lowDisk-setting-title = Low disk space warning
dashboardQolV3-lowDisk-setting-description = Warns on the Dashboard when a local drive has less free space than this share of its size, and with one notification a day while Prune sits in the tray. Drives with more than 100 GB free are never flagged.
dashboardQolV3-undo-action = Undo
dashboardQolV3-undo-done = Restored from Quarantine.
dashboardQolV3-undo-partial = Put back { $a } of { $b }. The rest are no longer in Quarantine.
dashboardQolV3-undo-gone = This is no longer in Quarantine, so it can't be restored.
dashboardQolV3-undo-failed = Couldn't restore: { $a }
dashboardQolV3-undo-movedLeftovers = Leftovers of { $a } moved to Quarantine.
diskMapQolV3-lastScan-title = Last scan of { $a }
diskMapQolV3-lastScan-scanned = Scanned { $a }
diskMapQolV3-lastScan-note = This is how the drive looked then, not now. Moving files to Quarantine is off until you scan again.
diskMapQolV3-growth-title = What grew since the last scan
diskMapQolV3-growth-comparedWith = Compared with the scan from { $a }
diskMapQolV3-growth-newFolder = New
diskMapQolV3-growth-nothing = No folder grew by 1 MB or more.
diskMapQolV3-growth-partial = One of the two scans was partial, so these changes may be incomplete.
diskMapQolV3-growth-differentSize = The drive changed size between the two scans, so compare with care.
diskMapQolV3-growth-differentMethod = One scan was a fast scan and the other walked the folders, so small differences may come from the method.
diskMapQolV3-growth-foldedNote = Compares folder totals. Small files grouped as smaller items count in their folder's total but are not compared one by one.
diskMapQolV3-setting-title = Remember the last Disk Map scan of each drive
diskMapQolV3-setting-description = Saves the latest two Disk Map scans of every drive on this PC, so the Disk Map opens on the last one at once and can show what grew. Each is a compressed folder tree with the biggest files and takes a few MB, up to about 25 MB on a drive with a million folders. It stays on this PC. Turn it off to stop saving.
diskMapQolV3-setting-usage = Automatic scans saved: { $a } ({ $b })
diskMapQolV3-setting-deleteQuestion = Delete the automatic scans that are already saved?
diskMapQolV3-setting-deleteNow = Delete them
diskMapQolV3-setting-keep = Keep them
diskMapQolV3-setting-deleted = Automatic scans deleted.
diskMapQolV3-setting-deleteFailed = Couldn't delete them: { $a }
diskMapQolV3-auto-label = Automatic scan of { $a }
diskMapQolV3-auto-badge = Automatic
backgroundV3-task-title = Also run when Prune is closed
backgroundV3-task-description = Adds a task to Windows Task Scheduler, for your account only, so this schedule runs even when Prune isn't open. It needs no administrator rights and stores no password.
backgroundV3-task-detail = The task runs Prune's command line (prune-cli clean --preset recommended): only the rules Prune ticks by default, never the ones that lose data, and always with your exclusions, protected paths and Quarantine setting. Turning this off, or uninstalling Prune, deletes the task.
backgroundV3-task-nextRun = Next automatic run: { $a }
backgroundV3-task-needsClean = Set what the schedule does to cleaning first. The task only cleans.
backgroundV3-task-unsupported = Available in the installed Prune app on Windows. This copy can't set it.
backgroundV3-task-cliMissing = prune-cli.cmd is missing from Prune's folder, so the task can't be set up. Reinstall Prune to restore it.
backgroundV3-task-outOfSync = The task in Windows doesn't match the schedule above yet. Turn this off and on again to update it.
backgroundV3-task-taskFailed = Windows reported error { $a } the last time the task started.
backgroundV3-task-saveFailed = Couldn't change this setting: { $a }
backgroundV3-task-loadFailed = Couldn't read the task's state: { $a }
backgroundV3-last-clean = Last automatic clean: { $a } — moved { $b }, freed { $c }
backgroundV3-last-errors = Last automatic clean: { $a } — some rules failed; moved { $b }, freed { $c }
backgroundV3-startup-title = Start Prune when I sign in to Windows
backgroundV3-startup-description = Adds Prune to the programs Windows starts when you sign in, for your account only and with no administrator rights. You can turn it off here at any time.
backgroundV3-startup-minimizedTitle = Start minimized to the tray
backgroundV3-startup-minimizedNote = Goes to the system tray when Minimize to tray is on, and to the taskbar when it is off.
backgroundV3-startup-unsupported = Available in the installed Prune app. This copy can't set it.
backgroundV3-startup-disabledByWindows = Windows has Prune's startup entry switched off (in Task Manager's Startup apps). Turn this on to switch it back on.
backgroundV3-startup-foreign = A different entry named Prune is already in your sign-in list. Turning this on replaces it.
backgroundV3-startup-adminConflict = Prune is also set to always run as administrator, and Windows won't start such a program silently when you sign in: it asks for approval every time, or doesn't start it. Turn one of the two off if you'd rather not.
backgroundV3-startup-saveFailed = Couldn't change this setting: { $a }
backgroundV3-startup-loadFailed = Couldn't read this setting: { $a }
explorerV3-menu-title = Add Prune to the right-click menu
explorerV3-menu-description = Adds "{ $a }" to files and folders, and "{ $b }" to programs and shortcuts, in File Explorer's right-click menu. It's for your account only and needs no administrator rights. Turning this off removes every entry.
explorerV3-menu-showMore = On Windows 11, the entries are under "Show more options".
explorerV3-menu-unsupported = Available in the installed Prune app. This copy can't set it.
explorerV3-menu-unsafePath = Prune's folder name has a character that can't be used in a menu entry, so this is unavailable.
explorerV3-menu-incomplete = Some of Prune's menu entries are missing. Turn this off and on again to restore them.
explorerV3-menu-foreign = A menu entry that isn't Prune's already has one of these names. Turning this on replaces it.
explorerV3-menu-saveFailed = Couldn't change this setting: { $a }
explorerV3-menu-loadFailed = Couldn't read this setting: { $a }
explorerV3-find-title = Find in Prune
explorerV3-find-looking = Looking for the program…
explorerV3-find-unmatched = { $a } isn't in your list of installed programs.
explorerV3-find-unmatchedHint = It may be portable, or its uninstaller may already be gone. Forced uninstall can look for what it left behind.
explorerV3-find-windows = That file is part of Windows, so Prune won't offer to uninstall it.
explorerV3-find-missing = That file isn't there any more.
explorerV3-find-noTarget = Prune couldn't tell which program this shortcut opens.
explorerV3-find-failed = Prune couldn't look that up: { $a }
explorerV3-drop-overlay = Drop a program or shortcut to find it
explorerV3-drop-overlayHint = Prune looks for the installed program it belongs to.
explorerV3-drop-notProgram = Only a program (.exe) or a shortcut (.lnk) can be dropped here.
explorerV3-drop-unreadable = Prune couldn't read where that file is.
explorerV3-shred-fromExplorer = Added from File Explorer. Nothing is shredded until you confirm on the next step.
whatsNewV3-ui-title = What's new in Prune { $a }
whatsNewV3-ui-intro = A few things worth knowing about, and where to find them.
whatsNewV3-ui-gotIt = Got it
whatsNewV3-ui-showMe = Show me
whatsNewV3-ui-backgroundNote = The background options in Settings are all off until you turn them on.
whatsNewV3-ui-about-title = What's new
whatsNewV3-ui-about-description = See what changed in this version and where to find it.
whatsNewV3-ui-about-button = What's new in this version
whatsNewV3-cards-rail-title = A sidebar that opens on hover
whatsNewV3-cards-rail-description = Point at the icons on the left to see their names. It folds away again when you move off it.
whatsNewV3-cards-diskMap-title = Disk Map
whatsNewV3-cards-diskMap-description = Scan any drive, pick up where you left off, and search or export what you find.
whatsNewV3-cards-deepClean-title = Deep Clean
whatsNewV3-cards-deepClean-description = It scans once and remembers, shreds files, has a command line and takes your own locations.
whatsNewV3-cards-uninstaller-title = Uninstaller
whatsNewV3-cards-uninstaller-description = Aim Hunter at a program, use Forced uninstall on stubborn ones, watch installs, and find Backups and History in Quarantine.
whatsNewV3-cards-dashboard-title = Dashboard
whatsNewV3-cards-dashboard-description = Clean recommended in one click, see what you've freed, get a low-disk warning, and Undo a clean.
whatsNewV3-cards-settings-title = More in Settings
whatsNewV3-cards-settings-description = Scheduled clean while Prune is closed, start with Windows, a right-click menu and always run as administrator.
diskMapCountingV1-counting = Counting folders…
diskMapCountingV1-countingTypes = Counting file types…
diskMapCountingV1-failed = Couldn't count this folder: { $a }
diskMapCountingV1-retry = Try again
deepCleanRunRemovalV1-label = For this clean
deepCleanRunRemovalV1-quarantine = Quarantine
deepCleanRunRemovalV1-recycle = Recycle Bin
deepCleanRunRemovalV1-deleteNow = Delete now
deepCleanRunRemovalV1-hint = This run only — your Settings default is unchanged.
sourcesV4-badges-chocolatey = Chocolatey
sourcesV4-badges-unregistered = Not registered
sourcesV4-badges-feature = Feature
sourcesV4-badges-update = Update
sourcesV4-actions-remove = Remove…
sourcesV4-actions-turnOff = Turn off
sourcesV4-actions-required = Required
sourcesV4-actions-requiredAria = { $name }: Windows needs this feature, so Prune does not turn it off.
sourcesV4-actions-chocoUninstall = Uninstall with Chocolatey
sourcesV4-summaryNoSize = { $shown } of { $total } shown
sourcesV4-unregisteredDefinition = Program folders that no installed program, service, driver or task claims. Some are portable tools you put there on purpose; others are what an uninstaller left behind. Remove opens Forced uninstall, which shows everything it finds before anything is deleted.
sourcesV4-windowsDefinition = Windows features that are turned on, and the updates installed. Turning one off or removing it changes Windows itself, so Prune makes a restore point first.
sourcesV4-dialog-chocoHeading = Uninstall { $name } with Chocolatey?
sourcesV4-dialog-chocoBody = Chocolatey runs the package's own uninstall and updates its records, so it no longer counts the package as installed.
sourcesV4-dialog-featureHeading = Turn off { $name }?
sourcesV4-dialog-featureBody = This changes Windows itself. Prune makes a restore point first, then turns the feature off. You can turn it back on later from Windows features in Control Panel.
sourcesV4-dialog-updateHeading = Uninstall { $name }?
sourcesV4-dialog-updateBody = This changes Windows itself. Prune makes a restore point first, then Windows' own update installer removes the update and asks you to confirm. Windows Update may offer it again later.
sourcesV4-dialog-adminNote = Windows asks for administrator permission.
sourcesV4-dialog-noRestorePoint = Prune couldn't make a restore point: { $reason }
sourcesV4-dialog-noRestorePointAsk = Go ahead without one? If something goes wrong, there will be no restore point to go back to.
sourcesV4-dialog-continueWithout = Continue without a restore point
sourcesV4-dialog-cancelledByUser = Nothing changed: administrator permission was not given.
sourcesV4-dialog-done = Done.
sourcesV4-dialog-doneRestart = Done. Restart Windows to finish.
sourcesV4-dialog-working = Working…
sourcesV4-dialog-cancel = Cancel
sourcesV4-dialog-close = Close
sourcesV4-dialog-confirmChoco = Uninstall
sourcesV4-dialog-confirmFeature = Turn off
sourcesV4-dialog-confirmUpdate = Uninstall update
wizardV5-setting-heading = While uninstalling
wizardV5-setting-title = Answer uninstall wizards for me
wizardV5-setting-description = When an uninstaller has no silent mode, Prune presses Next, Uninstall and Finish in its wizard for you, picks "restart later" and unticks offers to open a website. It hands the wizard back for anything that's yours to answer: your settings or data, something to type, or a button it doesn't recognise. Uninstallers that run as administrator can only be answered while Prune runs as administrator too.
wizardV5-answered-pressed = Answering the uninstaller: pressed “{ $label }”
wizardV5-answered-unticked = Answering the uninstaller: unticked “{ $label }”
wizardV5-answered-chose = Answering the uninstaller: chose “{ $label }”
wizardV5-handover-personal = The uninstaller is asking about your own settings or data, so that's yours to answer. Its window is in front now.
wizardV5-handover-typing = The uninstaller wants something typed in. Its window is in front now.
wizardV5-handover-unknownButton = The uninstaller is showing a button Prune doesn't recognise, so it stopped answering. Its window is in front now.
wizardV5-handover-unknownChoice = The uninstaller is asking something Prune won't guess at. Its window is in front now.
wizardV5-handover-loop = The same question kept coming back, so Prune stopped answering. The uninstaller's window is in front now.
wizardV5-handover-elevated = This uninstaller runs as administrator, so Prune can only answer it while Prune runs as administrator too. Its window is in front now.
wizardV5-handover-tooMany = The uninstaller kept asking, so Prune stopped answering. Its window is in front now.
sigV6-badges-unsigned = Unsigned
sigV6-badges-broken = Signature broken
sigV6-definition = Programs whose own files carry no valid digital signature. Unsigned is common for free and open-source tools and isn't proof of harm. A broken signature is different: the file changed after its publisher signed it.
sigV6-dialog-signedBy = Digitally signed by { $name }.
sigV6-dialog-unsigned = Its files aren't digitally signed.
sigV6-dialog-broken = Its digital signature doesn't match the file: the file changed after it was signed.
sigV6-groups-sources = Where programs come from
sigV6-groups-checks = What needs a look
otherV7-button = Other accounts…
otherV7-title = Other accounts
otherV7-intro = Programs someone installed just for their own account are kept in their part of the registry, so they don't show in this list. Prune can read them, which needs administrator permission. Nothing is changed.
otherV7-accounts = Accounts on this PC: { $names }
otherV7-scan = Read their programs
otherV7-scanning = Reading…
otherV7-cancelled = Nothing was read: administrator permission wasn't given.
otherV7-found = Programs: { $n }
otherV7-unreadable = Couldn't be read
otherV7-whereToFind = They're under Other accounts in the list now.
otherV7-nothingFound = None of these accounts has programs of its own.
otherV7-definition = Programs installed just for another account on this PC. Prune can't run another account's uninstaller for them: it would act on your account, not theirs. Remove opens Forced uninstall, which finds what the program left and has you review it first.
otherV7-cancel = Cancel
otherV7-close = Close
otherV7-readAgain = Read again
whatsNewV31-ui-title = What's new in Prune { $a }
whatsNewV31-ui-intro = A few things worth knowing about, and where to find them.
whatsNewV31-ui-gotIt = Got it
whatsNewV31-ui-showMe = Show me
whatsNewV31-ui-backgroundNote = Answering uninstall wizards is off until you turn it on.
whatsNewV31-cards-sources-title = More programs in Applications
whatsNewV31-cards-sources-description = Chocolatey packages, folders nothing installed claims, and Windows' own features and updates, each in a list of its own.
whatsNewV31-cards-otherAccounts-title = Other accounts' programs
whatsNewV31-cards-otherAccounts-description = See what the other people on this PC installed just for themselves, with one administrator prompt.
whatsNewV31-cards-signatures-title = Digital signatures
whatsNewV31-cards-signatures-description = Windows checks every program's files. Use the Unsigned filter to see what isn't signed, or was changed after signing.
whatsNewV31-cards-wizards-title = Answer uninstall wizards for me
whatsNewV31-cards-wizards-description = Prune can press Next, Uninstall and Finish for you, and hands the wizard back when a question is yours.
whatsNewV31-cards-startup-title = Startup, fully managed
whatsNewV31-cards-startup-description = Switch tasks and services on and off, run or end an entry, add one, and remove every invalid entry at once.
whatsNewV31-cards-leftovers-title = Leftover scans find more
whatsNewV31-cards-leftovers-description = Windows' caches for a removed program, crash reports, Prefetch traces, and settings left in Documents.
hiddenProgramsV1-hide = Hide from list
hiddenProgramsV1-unhide = Unhide
hiddenProgramsV1-badge = Hidden
hiddenProgramsV1-showHidden = Show hidden ({ $n })
hiddenProgramsV1-hiddenToast = { $name } is hidden from the list.
hiddenProgramsV1-unhiddenToast = { $name } is back in the list.
hiddenProgramsV1-saveFailed = Couldn't save which programs are hidden.
hiddenProgramsV1-allHidden = Everything here is hidden from the list.
propertiesV1-button = Properties
propertiesV1-opening = Opening…
propertiesV1-failed = Couldn't open Properties: { $reason }
sizeUnitsV1-setting-title = Size units
sizeUnitsV1-setting-description = How Prune writes sizes, on every screen and in the tray and notifications. File Explorer counts 1024 bytes to a kilobyte; drive makers count 1000, which is why a 1 TB drive shows as 931 GB in Windows.
sizeUnitsV1-options-windows = Like File Explorer (KB, MB · 1024)
sizeUnitsV1-options-binary = Binary (KiB, MiB · 1024)
sizeUnitsV1-options-decimal = Decimal (KB, MB · 1000)
sizeUnitsV1-gibUnit = GiB
windowsToolsV1-button = Windows tools
windowsToolsV1-title = Windows tools
windowsToolsV1-intro = Windows' own tools, one click away. Each opens just as it does from the Start menu; Prune only starts it.
windowsToolsV1-loading = Finding the tools on this PC…
windowsToolsV1-loadError = Couldn't list the tools: { $reason }
windowsToolsV1-groups-repair = Repair
windowsToolsV1-groups-diagnose = Diagnose
windowsToolsV1-groups-manage = Manage
windowsToolsV1-groups-programs = Programs
windowsToolsV1-groups-network = Network
windowsToolsV1-groups-access = Security and accessibility
windowsToolsV1-admin = Asks for administrator
windowsToolsV1-console = Runs in a Command Prompt that stays open
windowsToolsV1-open = Open
windowsToolsV1-run = Run
windowsToolsV1-opening = Opening…
windowsToolsV1-cancelled = Windows was not given permission, so nothing was started.
windowsToolsV1-failed = Couldn't start it: { $reason }
windowsToolsV1-flushed = DNS cache flushed.
windowsToolsV1-close = Close
windowsToolsV1-tools-systemRestore-name = System Restore
windowsToolsV1-tools-systemRestore-description = Return Windows to an earlier restore point.
windowsToolsV1-tools-sfc-name = System File Checker
windowsToolsV1-tools-sfc-description = Finds and repairs damaged Windows files.
windowsToolsV1-tools-dism-name = Repair the Windows image
windowsToolsV1-tools-dism-description = Repairs the Windows image that System File Checker restores from.
windowsToolsV1-tools-chkdsk-name = Check disk
windowsToolsV1-tools-chkdsk-description = Looks for file system errors on the Windows drive, changing nothing.
windowsToolsV1-tools-diskCleanup-name = Disk Cleanup
windowsToolsV1-tools-diskCleanup-description = Windows' own cleaner for temporary and system files.
windowsToolsV1-tools-systemInformation-name = System Information
windowsToolsV1-tools-systemInformation-description = Hardware, drivers and Windows details in one report.
windowsToolsV1-tools-eventViewer-name = Event Viewer
windowsToolsV1-tools-eventViewer-description = Windows' logs of errors, warnings and events.
windowsToolsV1-tools-resourceMonitor-name = Resource Monitor
windowsToolsV1-tools-resourceMonitor-description = Live processor, memory, disk and network use per program.
windowsToolsV1-tools-directxDiagnostics-name = DirectX diagnostics
windowsToolsV1-tools-directxDiagnostics-description = Graphics and sound details, with a report you can save.
windowsToolsV1-tools-systemProperties-name = System Properties
windowsToolsV1-tools-systemProperties-description = Performance, virtual memory, environment variables and recovery.
windowsToolsV1-tools-services-name = Services
windowsToolsV1-tools-services-description = Start, stop and choose how Windows services start.
windowsToolsV1-tools-taskScheduler-name = Task Scheduler
windowsToolsV1-tools-taskScheduler-description = Everything set to run on a schedule or at an event.
windowsToolsV1-tools-deviceManager-name = Device Manager
windowsToolsV1-tools-deviceManager-description = Hardware and drivers: update, roll back or disable.
windowsToolsV1-tools-diskManagement-name = Disk Management
windowsToolsV1-tools-diskManagement-description = Partitions, volumes and drive letters.
windowsToolsV1-tools-sharedFolders-name = Shared folders
windowsToolsV1-tools-sharedFolders-description = What this PC shares on the network, and who has it open.
windowsToolsV1-tools-groupPolicy-name = Group Policy
windowsToolsV1-tools-groupPolicy-description = Local policy settings, on Pro and Enterprise editions.
windowsToolsV1-tools-programsAndFeatures-name = Programs and Features
windowsToolsV1-tools-programsAndFeatures-description = The Control Panel list of installed programs.
windowsToolsV1-tools-optionalFeatures-name = Windows features
windowsToolsV1-tools-optionalFeatures-description = Turn optional parts of Windows on or off.
windowsToolsV1-tools-networkConnections-name = Network connections
windowsToolsV1-tools-networkConnections-description = Network adapters and their settings.
windowsToolsV1-tools-flushDns-name = Flush DNS
windowsToolsV1-tools-flushDns-description = Clears remembered website addresses, which can fix a site that won't load.
windowsToolsV1-tools-windowsSecurity-name = Windows Security
windowsToolsV1-tools-windowsSecurity-description = Virus protection, firewall and device security.
windowsToolsV1-tools-onScreenKeyboard-name = On-screen keyboard
windowsToolsV1-tools-onScreenKeyboard-description = A keyboard on the screen, used with the mouse or touch.
junkFiles-open = Junk files
junkFiles-title = Junk files
junkFiles-intro = Finds leftover temporary files, caches and backups by name on the drives and folders you choose, using the patterns in Settings › Cleanup. Nothing is removed until you tick it and confirm.
junkFiles-where = Where to look
junkFiles-folderPlaceholder = Add a folder, e.g. D:\Downloads
junkFiles-folderAria = Folder to search
junkFiles-addFolder = Add
junkFiles-foldersLabel = Folders to search
junkFiles-removeFolder = Remove { $path }
junkFiles-lookingFor = Looking for
junkFiles-editPatterns = Edit patterns
junkFiles-scan = Scan
junkFiles-scanAgain = Scan again
junkFiles-noPlaces = Pick a drive or add a folder.
junkFiles-progress =
    { $entries ->
        [one] Searched { $entries } item · { $found } found
       *[other] Searched { $entries } items · { $found } found
    }
junkFiles-idle = Scanning removes nothing. Files appear here as they are found.
junkFiles-empty = No junk files found there.
junkFiles-stoppedEmpty = Stopped before anything was found.
junkFiles-found =
    { $count ->
        [one] { $count } file · { $size }
       *[other] { $count } files · { $size }
    }
junkFiles-stopped = Stopped: these were found before that.
junkFiles-skipped-lead =
    { $n ->
        [one] { $n } more matching file was left alone:
       *[other] { $n } more matching files were left alone:
    }
junkFiles-skipped-recent = { $n } changed in the last { $hours } hours
junkFiles-skipped-protected = { $n } in protected places
junkFiles-skipped-excluded = { $n } excluded in Settings
junkFiles-skipped-executable =
    { $n ->
        [one] { $n } program or system file
       *[other] { $n } programs or system files
    }
junkFiles-skipped-folders =
    { $n ->
        [one] { $n } protected or excluded folder was not searched: Windows, Program Files, installed programs' own folders and your exclusions.
       *[other] { $n } protected or excluded folders were not searched: Windows, Program Files, installed programs' own folders and your exclusions.
    }
junkFiles-truncated = The scan reached its limit before it finished. What it found is real; there may be more.
junkFiles-truncatedMatches = Only the first 20,000 matches are listed. Scan a smaller folder to see the rest.
junkFiles-unreadable = Windows would not let Prune look inside { $path }.
junkFiles-refusedRoot-missing = { $p } is not a folder that exists, so it was skipped.
junkFiles-refusedRoot-relative = { $p } is not a full path, so it was skipped.
junkFiles-refusedRoot-climb = { $p } uses "..", so it was skipped.
junkFiles-refusedRoot-protected = { $p } is a protected place and is never searched.
junkFiles-group-tickAll = Tick every { $pattern } file
junkFiles-group-showAll = Show all { $n }
junkFiles-group-showFewer = Show fewer
junkFiles-describe-tmp = Temporary files
junkFiles-describe-temp = Temporary files
junkFiles-describe-tilde = Office owner files and other ~ files
junkFiles-describe-tildeExt = Editor backup copies
junkFiles-describe-chk = chkdsk fragments in FOUND folders
junkFiles-describe-old = Old versions set aside
junkFiles-describe-gid = Windows help index caches
junkFiles-describe-dmp = Crash dumps
junkFiles-describe-thumbs = Old thumbnail caches
junkFiles-describe-bak = Backups, often kept on purpose
junkFiles-describe-log = Log files
junkFiles-openFolder = Open the folder holding { $name }
junkFiles-selected = { $n } selected · { $size }
junkFiles-removeButton-quarantine = Move to Quarantine
junkFiles-removeButton-recycle = Move to Recycle Bin
junkFiles-removeButton-delete = Delete
junkFiles-confirm-quarantine =
    { $n ->
        [one] Move { $n } file ({ $size }) to Quarantine? You can put it back from Quarantine.
       *[other] Move { $n } files ({ $size }) to Quarantine? You can put them back from Quarantine.
    }
junkFiles-confirm-recycle =
    { $n ->
        [one] Move { $n } file ({ $size }) to the Recycle Bin? You can put it back from there.
       *[other] Move { $n } files ({ $size }) to the Recycle Bin? You can put them back from there.
    }
junkFiles-confirm-delete =
    { $n ->
        [one] Delete { $n } file ({ $size }) for good? This cannot be undone.
       *[other] Delete { $n } files ({ $size }) for good? This cannot be undone.
    }
junkFiles-removing = Removing…
junkFiles-close = Close
junkFiles-toast-removed =
    { $n ->
        [one] Removed { $n } junk file.
       *[other] Removed { $n } junk files.
    }
junkFiles-toast-kept =
    { $n ->
        [one] { $n } file was left where it is.
       *[other] { $n } files were left where they are.
    }
junkFiles-toast-keptDetail = They were in use, changed since the scan, or no longer count as junk under your settings.
junkFiles-errors-noRoots = Pick a drive or add a folder.
junkFiles-errors-noPatterns = No patterns are turned on. Turn some on in Settings › Cleanup.
junkFiles-errors-noUsableRoots = None of those places can be searched.
junkFiles-errors-failed = The scan failed: { $m }
junkFiles-errors-removeFailed = Nothing was removed: { $m }
junkFiles-settings-title = Junk file patterns
junkFiles-settings-description = What Deep Clean's Junk files scan looks for. Results of patterns marked Ticked by default start ticked, because those files are only scratch or rebuild themselves; everything else you tick yourself. Programs, libraries and desktop.ini are never offered, whatever the pattern.
junkFiles-settings-ariaLabel = New junk file pattern
junkFiles-settings-formatHint = A file name with * for any characters and ? for one, such as *.tmp. Letter case does not matter.
junkFiles-settings-empty = No patterns. Add one, or reset to the defaults.
junkFiles-settings-lookFor = Look for { $p }
junkFiles-settings-preselected = Ticked by default
junkFiles-settings-remove = Remove { $p }
junkFiles-settings-reset = Reset to defaults
junkFiles-settings-resetConfirm = Replace your list with the defaults? Patterns you added are removed.
junkFiles-settings-error-empty = Type a pattern first.
junkFiles-settings-error-long = That pattern is too long.
junkFiles-settings-error-separator = A pattern is a file name, not a folder or a path.
junkFiles-settings-error-invalid = That contains a character no file name can have.
junkFiles-settings-error-everything = That would match every file.
junkFiles-settings-error-executable = Programs, libraries, drivers and installers are never junk.
junkFiles-settings-error-desktopIni = That would match desktop.ini, which gives a folder its icon and name.
junkFiles-settings-error-duplicate = That pattern is already in the list.
junkFiles-settings-error-tooMany = The list is full.
junkFiles-settings-error-failed = The change was not saved: { $m }
whatsNewV32-ui-title = What's new in Prune { $a }
whatsNewV32-ui-intro = A few things worth knowing about, and where to find them.
whatsNewV32-ui-gotIt = Got it
whatsNewV32-ui-showMe = Show me
whatsNewV32-ui-backgroundNote = Junk files leaves backups and logs alone until you turn those patterns on.
whatsNewV32-cards-junkFiles-title = Junk files
whatsNewV32-cards-junkFiles-description = Find temporary files, caches and crash dumps by name on the drives and folders you pick, with a pattern list you can edit.
whatsNewV32-cards-windowsTools-title = Windows tools in one place
whatsNewV32-cards-windowsTools-description = System Restore, System File Checker, Event Viewer, Device Manager and more of Windows' own tools, each with a line on what it is for.
whatsNewV32-cards-hidePrograms-title = Hide programs from the list
whatsNewV32-cards-hidePrograms-description = Hide from list takes a program out of the rows and the totals without changing it. Show hidden brings it back.
whatsNewV32-cards-properties-title = Properties from the program list
whatsNewV32-cards-properties-description = A row's menu opens Windows' own Properties sheet for the program's executable: version, company, signatures and compatibility.
whatsNewV32-cards-installTraces-title = Take install traces with you
whatsNewV32-cards-installTraces-description = In Install with monitoring, export one recorded install or all of them to a file, then import it here or on another PC.
whatsNewV32-cards-sizeUnits-title = Choose how sizes are written
whatsNewV32-cards-sizeUnits-description = 1024-based like File Explorer, the same with KiB and MiB, or 1000-based like a drive maker, so a 1 TB drive reads 1 TB.
whatsNewV32-cards-startupDisabled-title = Remove every disabled entry
whatsNewV32-cards-startupDisabled-description = One click removes every Run entry and Startup-folder shortcut you switched off, as one batch with one Undo.
uninstallModal-result-headline-quarantine = Quarantined { $items }
uninstallModal-result-headline-recycle = Sent { $items } to the Recycle Bin
uninstallModal-result-headline-permanent = Deleted { $items } permanently
uninstallModal-result-freed = freed
uninstallModal-result-files = Files
uninstallModal-result-registryKeys = Registry keys
uninstallModal-result-tasks = Scheduled tasks
uninstallModal-result-values =
    { $n ->
        [one] and { $n } value
       *[other] and { $n } values
    }
uninstallModal-result-where-quarantine = Restore them any time from the Quarantine screen. The space comes back when you empty it.
uninstallModal-result-where-recycle = The files are in the Recycle Bin. Registry keys were backed up in Quarantine first. The space comes back when you empty the Recycle Bin.
uninstallModal-result-where-permanent = The files cannot be restored. Registry keys were backed up in Quarantine first.
whatsNewV40-cards-native-title = A native Windows app
whatsNewV40-cards-native-description = Prune was rewritten from the ground up. It uses far less memory, and the download is much smaller.
whatsNewV40-cards-kept-title = Everything is where you left it
whatsNewV40-cards-kept-description = Your settings, Quarantine, backups and history are carried over from the version before.
freeUp-recentlyRemoved = Recently removed
startup-recommended-button = Recommended
startup-recommended-title = Turn off what can wait
startup-recommended-intro = These start with your PC, but work just as well when you open them yourself. You can turn each one back on.
startup-recommended-chat = A chat app. Messages arrive once you open it.
startup-recommended-games = A game launcher. It starts when you play.
startup-recommended-music = A music app. It opens when you want music.
startup-recommended-turnOff = Turn off
startup-recommended-card = Startup programs that can wait: { $n }
startup-recommended-review = Review
startup-careful-security = Part of your PC's protection. Without it you may miss a warning.
startup-careful-driver = Came with a driver. Sound or another device may lose some of its functions.
startup-careful-input = Windows uses it for typing and languages.
startup-careful-title = Turn off { $name }?
startup-careful-undo = You can turn it back on here at any time.
modules-duplicates = Find files that are exact copies of each other.
modules-quarantine = See what Prune set aside, and put it back. Removing the tab does not change how files are removed.
uninstallModal-restorePointFirst = Make a restore point first
uninstallModal-restorePointToday = Windows allows one restore point a day, and there is already one from the last 24 hours.
uninstallModal-protectionOff = No restore point was made: System Protection seems to be off for the Windows drive. Turning it on lets Windows use some disk space for restore points.
uninstallModal-protectionTurnOn = Turn on System Protection
uninstallModal-protectionOn = System Protection is on. The next uninstall can get a restore point.
uninstallModal-protectionFailed = Windows could not turn it on: { $reason }
nav-brokenShortcuts = Broken shortcuts
nav-installer = Installer
modules-brokenShortcuts = Find shortcuts whose program is gone, then repair or remove them.
modules-installer = Find apps in winget, or put back the ones you saved, and tick what to install.
brokenShortcuts-subtitle = Shortcuts on your desktop, Start menu and taskbar that point at a file that is no longer there.
brokenShortcuts-loading = Looking through your shortcuts…
brokenShortcuts-none = No broken shortcuts.
brokenShortcuts-found = Broken shortcuts: { $count }
brokenShortcuts-refresh = Check again
brokenShortcuts-removeAll = Remove all
brokenShortcuts-change = Change target
brokenShortcuts-ignore = Ignore
brokenShortcuts-showIgnored = Ignored: { $count }
brokenShortcuts-stopIgnoring = Stop ignoring
brokenShortcuts-desktop = Desktop
brokenShortcuts-startMenu = Start menu
brokenShortcuts-taskbar = Taskbar
brokenShortcuts-removed = Removed: { $count }
brokenShortcuts-changed = { $name } now opens the file you chose.
brokenShortcuts-error = Your shortcuts could not be read: { $error }
brokenShortcuts-failed = That did not work: { $error }
installer-subtitle = Search winget or open a saved list, tick the apps you want and winget installs them. Prune never downloads an installer itself.
installer-search = Search winget
installer-find = Search
installer-open = Open a saved list
installer-save = Save my apps
installer-searching = Searching…
installer-none = Nothing was found.
installer-found = Apps: {$count}
installer-noWinget = winget is not on this PC. It comes with App Installer from the Microsoft Store.
installer-checking = Checking the publisher…
installer-noPublisher = Publisher unknown
installer-tickAll = Tick all
installer-install = Install ({$count})
installer-ask = Install the ticked apps ({$count})? This accepts their license terms.
installer-cancel = Cancel
installer-stop = Stop after this one
installer-waiting = Waiting
installer-installing = Installing…
installer-installed = Installed
installer-already = Already installed
installer-failed = Failed: {$error}
installer-saved = Apps saved to {$name}: {$count}. Programs winget doesn't know are not in it.
installer-done = Installed: {$installed}. Failed: {$failed}.
installer-error = That did not work: {$error}
layout-button = Edit layout
layout-done = Done
layout-reset = Reset layout
layout-cards = Cards
layout-columns = Columns
layout-groups = Groups
layout-half = Half width
layout-checks = Drive health and checks
layout-table = Folder list
layout-map = Map
layout-small = Small
layout-medium = Medium
layout-large = Large
dashboard-do-space = Free up space
dashboard-do-uninstall = Uninstall a program
dashboard-do-startup = Make my PC start faster
dashboard-do-see = See what’s taking space
layout-actions = Quick actions
diskMap-ticks-tick = Tick { $a }
diskMap-ticks-bar = Ticked: { $count } · { $size }
diskMap-ticks-review = Review
diskMap-ticks-clear = Clear
diskMap-ticks-title = What is ticked
diskMap-ticks-untick = Untick
diskMap-ticks-note = The space comes back when Quarantine is emptied.
diskMap-ticks-moved = Moved to Quarantine: { $count }
guide-explain = Explain
guide-more = More options
guide-less = Fewer options
guide-about-dashboard = This is your PC at a glance: how full the drive is, how healthy it is, and what takes the most room. Nothing changes from here.
guide-about-diskmap = This shows which folders take up your drive. Looking changes nothing, and anything you remove is asked about first.
guide-about-applications = These are the programs on this PC. Uninstalling one runs its own uninstaller, then looks for what it left behind for you to check.
guide-about-startup = These open by themselves when you sign in. Turning one off does not remove it, and you can turn it back on.
guide-about-deepclean = This finds files your PC no longer needs. Nothing is removed until you press Clean and confirm.
guide-about-duplicates = This finds files that are exact copies of each other. One of each is always kept.
guide-about-quarantine = What Prune removed waits here. Restore puts it back; deleting it here is for good.
guide-about-brokenshortcuts = These shortcuts point to something that is gone. Removing one does not remove any program.
guide-about-installer = This finds apps and installs them with Windows' own package manager. You choose every one.
guide-about-settings = How Prune looks and behaves. Nothing here touches your files.
guide-recommended = Recommended
startup-foldedNote = Services and scheduled tasks under More options: { $n }
nav-features = More features
features-lead = Optional tabs. Adding one is instant, and removing one deletes nothing.
features-coming = More features are coming.
features-add = Add
features-remove = Remove
features-back = Back
features-sample = Sample data. Nothing here touches your PC.
guide-about-features = Extra tabs you can add if you want them. Preview shows what one looks like first.
nav-updates = App updates
modules-updates = See which of your apps have a newer version, and update the ones you tick.
guide-about-updates = This asks Windows' own package manager which apps have a newer version. Nothing is updated until you tick it.
updates-subtitle = Apps on this PC that winget has a newer version of. Tick the ones to update; winget does the work.
updates-check = Check again
updates-checking = Checking for updates…
updates-none = Everything winget knows is up to date.
updates-found = Updates: {$count}
updates-update = Update ({$count})
updates-ask = Update the ticked apps ({$count})? This accepts their license terms. Close them first.
updates-updating = Updating…
updates-updated = Updated
updates-current = Already up to date
updates-done = Updated: {$updated}. Failed: {$failed}.
nav-games = Games
modules-games = Every game your launchers installed: its size, how long you played it, and Uninstall.
guide-about-games = The games on this PC, biggest first. Uninstall opens the same review as Applications.
games-subtitle = Every game on this PC from Steam and the other launchers. Only Steam keeps a total of the time played.
games-loading = Reading your launchers…
games-none = No games found from Steam, Epic Games, GOG, Ubisoft, Riot, Battle.net or EA.
games-count = Games: { $count }
games-error = Couldn't read your games: { $error }
games-sortSize = Size
games-sortLeft = Longest not played
games-sortPlayed = Most played
games-hours = { $hours } h played
games-lastPlayed = last played { $date }
games-removeIn = Remove it from { $launcher }
nav-restorePoints = Restore points
modules-restorePoints = See the space restore points take, and delete the ones you choose.
guide-about-restorepoints = Restore points let Windows go back after a bad install. This shows them and the space they take.
restore-subtitle = Windows keeps these to go back after a bad install or update. Deleting one cannot be undone.
restore-show = Show restore points
restore-needsAdmin = Windows shows and deletes these only to an administrator, so it will ask you.
restore-reading = Waiting for Windows…
restore-declined = You said no to the Windows prompt. Nothing changed.
restore-failed = Windows would not do it: { $error }
restore-none = No restore points. System Protection may be turned off.
restore-count = Restore points: { $count }
restore-space = { $drive } { $used } used, of { $max } set aside for them
restore-spaceNoLimit = { $drive } { $used } used
restore-delete = Delete ({ $count })
restore-ask = Delete the ticked restore points ({ $count })? This cannot be undone: Windows cannot go back to those dates afterwards.
restore-deleted = Deleted: { $count }
restore-kept = Windows would not delete: { $count }
nav-organizer = Organizer
modules-organizer = Sort a messy folder into folders, and put it all back with one press.
guide-about-organizer = Sorts the files in a folder into folders inside it. You see each move first, and can undo the whole lot.
organizer-subtitle = Sorts the files in one folder into folders inside it. You see every move first. Nothing is deleted or replaced.
organizer-choose = Choose folder…
organizer-byType = By type
organizer-byMonth = By month
organizer-working = Working…
organizer-notAFolder = Choose a folder that exists.
organizer-system = Prune does not sort Windows, program or app data folders, or folders that hold them.
organizer-cloud = Prune does not sort folders that sync to the cloud here: a move there happens everywhere.
organizer-project = This looks like a program project. Moving its files could break it.
organizer-failed = Windows would not do it: { $error }
organizer-nothing = No files here that it knows how to sort.
organizer-count = Files to sort: { $count }
organizer-first = The first { $count } are shown. Run it again for the rest.
organizer-moved = Moved: { $count }
organizer-restored = Put back: { $count }
organizer-stayed = Stayed where they were: { $count }
organizer-tryCopy = First time? Copy 20 to 50 files into a new folder and choose it, to see what this does.
organizer-move = Move ({ $count })
organizer-ask = Move the ticked files ({ $count }) into their folders? Nothing is deleted or replaced, and Undo puts them back.
organizer-undo = Undo last run
organizer-change = Change folder
organizer-learned = Folders you chose before
organizer-forget = Forget
organizer-checkButton = Check my folders
organizer-checkAbout = Looks through Desktop, Downloads, Documents, Pictures, Videos and Music, and says what it would put where. Nothing moves until you say so.
organizer-checking = Looking through your folders…
organizer-checkHeadline = Loose files that can be sorted: { $count }
organizer-checkClean = Nothing to sort. Your folders are in order.
organizer-checkSort = Sort them ({ $count })
organizer-checkAsk = Move these files ({ $count }) into folders inside the folder each one is in? Nothing is deleted or replaced, and Undo puts them all back.
organizer-checkFolder = { $name }: { $loose } loose, { $total } in all
organizer-checkTypes = By type: { $list }
organizer-checkNumber = { $count }
organizer-checkOther = Other
organizer-checkCopies = Duplicates: { $sets }, { $size } in extra copies
organizer-checkNoCopies = No duplicates found.
organizer-checkComparing = Looking for duplicates: { $done } of { $total }
organizer-checkCloudOnly = Files only in the cloud were not compared: { $count }
organizer-checkInstallers = Installers older than a month: { $count } ({ $size })
organizer-checkPartial = Not everything was looked at, so these numbers are low.
organizer-checkFirst = Only the first { $count } loose files of a folder are sorted at a time.
organizer-oneFolder = Sort one folder
organizer-cloudButton = Cloud folders
organizer-cloudWarning = These files will move on all your devices, and for everyone the folder is shared with.
organizer-cloudLater = Your other devices get these moves later: its app is not running.
organizer-cloudUnchecked = Prune has not been tried with this service yet, so it leaves its folders alone.
organizer-cloudNot = No cloud service keeps that folder in step. Use Sort one folder for it.
organizer-folder-pictures = Pictures
organizer-folder-screenshots = Screenshots
organizer-folder-videos = Videos
organizer-folder-music = Music
organizer-folder-documents = Documents
organizer-folder-invoices = Invoices
organizer-folder-archives = Archives
organizer-folder-installers = Installers
nav-scheduledClean = Scheduled clean
modules-scheduledClean = Clear temporary files once a week, without having to remember.
guide-about-scheduledClean = Clears temporary files once a week and tells you what it cleared.
scheduledClean-subtitle = Once a week, clears temporary files and tells you how much. It runs while Prune is open or in the tray; a missed week is done at the next start.
scheduledClean-what = Only the temp folders of Windows, Defender and WinRAR, and leftover installers there. Everything goes to quarantine first.
scheduledClean-turnOn = Turn on
scheduledClean-turnOff = Turn off
scheduledClean-other = Settings already has a schedule. Turning this on replaces it.
scheduledClean-toastTitle = Temporary files cleared
scheduledClean-toastBody = Prune cleared { $size }. It is in quarantine if you need something back.
settings-automation-safe = Temporary files only
nav-storageWatch = Storage watch
modules-storageWatch = See which folders grow and when a drive will be full.
guide-about-storageWatch = Notes how big your drives and folders are each day, and says what grew.
storageWatch-subtitle = Notes the size of your drives and chosen folders, and shows what grew. It only reads. The history stays on this PC and includes folder names.
storageWatch-daily = Check once a day
storageWatch-dailyHint = Only while Prune is open or in the tray, and the PC is idle and plugged in.
storageWatch-alerts = Tell me when a folder grows
storageWatch-checkNow = Check now
storageWatch-checking = Measuring…
storageWatch-never = Nothing noted yet. Press Check now.
storageWatch-checked = Last checked: { $date }
storageWatch-failed = Could not save: { $error }
storageWatch-drives = Drives
storageWatch-free = { $drive } — { $size } free
storageWatch-fullIn = Estimate: full in about { $days } days.
storageWatch-notFull = Estimate: not full within a year.
storageWatch-ahead = Estimate of free space in { $days } days: { $size }
storageWatch-needDays = An estimate appears after checks on four different days.
storageWatch-folders = Watched folders
storageWatch-none = No folders yet. Add one, such as Downloads.
storageWatch-add = Add folder…
storageWatch-grew = Grew { $size } since { $date }
storageWatch-limit = Tell me at
storageWatch-remove = Stop watching
storageWatch-compare = Compare two days
storageWatch-from = From
storageWatch-to = To
storageWatch-clear = Clear history
storageWatch-clearAsk = Delete every noted day? This cannot be undone.
storageWatch-toastTitle = A folder grew
storageWatch-toast = { $folder } grew { $size } since { $date }.
nav-storageReport = Storage report
modules-storageReport = One page about your disk: space, big folders, what grew.
guide-about-storageReport = Sums up your disk on one page you can save or send.
storageReport-subtitle = One page about your disk: what is free, the biggest folders, what grew and what could be cleared. It only reads.
storageReport-look = Look at
storageReport-choose = Choose folder…
storageReport-make = Make report
storageReport-reading = Reading… this can take a few minutes.
storageReport-failed = Could not finish: { $error }
storageReport-hide = Hide my user name
storageReport-hideHint = Folder names are still listed. Read it before you share it.
storageReport-save = Save as page…
storageReport-copy = Copy as text
storageReport-copied = Copied.
storageReport-saved = Saved to { $path }
storageReport-show = Show file
storageReport-openDeepClean = Open Deep Clean
storageReport-title = Storage report — { $date }
storageReport-drives = Drives
storageReport-drive = { $drive } — { $free } free of { $total }
storageReport-biggest = Biggest folders in { $folder }
storageReport-nothing = Nothing found.
storageReport-grew = What grew since { $date }
storageReport-grewTitle = What grew
storageReport-nothingGrew = Nothing grew.
storageReport-noHistory = Turn on Storage watch to see what grew.
storageReport-clear = Safe to clear
storageReport-clearable = { $size } in { $count } places, found by Deep Clean.
storageReport-nothingToClear = Nothing to clear.
nav-similarPhotos = Similar photos
modules-similarPhotos = Pictures that look alike, side by side.
guide-about-similarPhotos = Compares pictures that look alike, so you can choose.
similarPhotos-subtitle = Finds pictures that look alike even when resized or saved again. You compare them and choose. It reads until you move something.
similarPhotos-noFolder = No folder chosen.
similarPhotos-find = Find similar photos
similarPhotos-reading = Reading { $done } of { $total }…
similarPhotos-looked = Looked at { $count } pictures.
similarPhotos-none = No similar pictures found.
similarPhotos-skipped = { $count } were too large or could not be read.
similarPhotos-capped = Some were left out. Try a smaller folder to see everything.
similarPhotos-hint = The score is a hint. The larger file can be the worse edit, so look at both.
similarPhotos-alike = { $percent }% alike
similarPhotos-pick = Move this one
similarPhotos-move = Move to Quarantine ({ $count })
similarPhotos-ask = Move { $count } to Quarantine? You can put them back.
similarPhotos-moveNow = Move
similarPhotos-previous = Previous
similarPhotos-next = Next
similarPhotos-page = Page { $n } of { $total }
nav-gameAnalyzer = Game analyzer
modules-gameAnalyzer = A minute of a game’s frames, and what limits it.
guide-about-gameAnalyzer = Records how smoothly a game runs, says what limits it, and lets you try tweaks you can undo.
gameAnalyzer-subtitle = Records a minute of frames while you play and says what was limiting the game. It reads what Windows reports and never touches the game.
gameAnalyzer-needsAdmin = Recording frame times needs administrator rights.
gameAnalyzer-record = Record the next minute
gameAnalyzer-waiting = Switch to your game now. Recording starts in { $count } s.
gameAnalyzer-recording = Recording: { $count } s left.
gameAnalyzer-noFrames = No frames were seen. Keep the game in front while it records. Only DirectX games can be read.
gameAnalyzer-average = Average: { $count } fps
gameAnalyzer-low = Slowest 1%: { $count } fps
gameAnalyzer-worst = Longest frame: { $count } ms
gameAnalyzer-stutters = Stutters: { $count }
gameAnalyzer-gpu = Graphics card: { $count }% busy
gameAnalyzer-core = Busiest processor core: { $count }%
gameAnalyzer-memory = Memory free: { $count }%
gameAnalyzer-limitGpu = The graphics card is the limit. Lower the game’s graphics settings or resolution for more frames.
gameAnalyzer-limitCpu = The processor is the limit. Lower graphics settings will not help much. Close programs running behind the game.
gameAnalyzer-limitMemory = Memory is nearly full. Close programs before you play.
gameAnalyzer-limitCapped = Held at { $count } fps by a frame cap or vertical sync.
gameAnalyzer-limitUnclear = Nothing stands out as the limit.
gameAnalyzer-tweaks = Things you can try
gameAnalyzer-recordingName = Turn off background recording
gameAnalyzer-recordingWhat = Windows stops keeping a recording of your play ready. You lose “record the last moments”.
gameAnalyzer-gameModeName = Turn on Game Mode
gameAnalyzer-gameModeWhat = Windows holds back its own background work while you play.
gameAnalyzer-gpuName = Use the fast graphics card
gameAnalyzer-gpuWhat = Tells Windows to run this game on the high-performance card.
gameAnalyzer-fullscreenName = Turn off fullscreen optimizations
gameAnalyzer-fullscreenWhat = Runs this game in classic fullscreen. Some older games run smoother; some do not.
gameAnalyzer-apply = Apply
gameAnalyzer-undo = Undo
gameAnalyzer-on = On
gameAnalyzer-again = Restart the game, then record again to measure it.
gameAnalyzer-same = { $before } fps before, { $after } fps after: no measurable difference.
gameAnalyzer-better = { $before } fps before, { $after } fps after: { $percent }% higher.
gameAnalyzer-worse = { $before } fps before, { $after } fps after: { $percent }% lower. Undo is worth it.
offer-analyzerTitle = Add Game analyzer too?
offer-analyzerAbout = It records how smoothly a game runs and says what limits it.
offer-gamesTitle = Add the Games shelf too?
offer-gamesAbout = It lists the games on this PC, biggest first.
offer-add = Add
offer-no = No thanks
nav-freshSetup = Fresh PC setup
modules-freshSetup = Windows settings and preinstalled apps, ticked by hand.
guide-about-freshSetup = Ticks what you want changed on a new PC, shows it to you first, and can take the settings back.
freshSetup-subtitle = Tick what you want changed. Nothing is ticked for you.
freshSetup-later = A Windows update can turn some of these back on. Some show after you sign in again.
freshSetup-apps = Preinstalled apps
freshSetup-looking = Looking for preinstalled apps…
freshSetup-noApps = None of the usual preinstalled apps are here.
freshSetup-installer = To put your own apps on this PC, add the Installer.
freshSetup-review = Review ticked: { $count }
freshSetup-check = This will happen
freshSetup-remove = Remove { $name }
freshSetup-appsNote = Removed apps can be had again from the Microsoft Store. A restore point does not bring them back.
freshSetup-pointFirst = A restore point is made first.
freshSetup-needsAdmin = A restore point needs administrator rights. Without one, settings can still be undone here.
freshSetup-noPoint = No restore point could be made.
freshSetup-working = Working…
freshSetup-apply = Apply
freshSetup-applyAnyway = Apply without a restore point
freshSetup-back = Back
freshSetup-applied = Applied by Prune
freshSetup-already = Already like this
freshSetup-undo = Undo
freshSetup-tweak-extensions = Show file name extensions
freshSetup-about-extensions = Files read as photo.jpg instead of photo.
freshSetup-tweak-hidden = Show hidden files
freshSetup-about-hidden = File Explorer also lists hidden files and folders.
freshSetup-tweak-thisPc = Open File Explorer to This PC
freshSetup-about-thisPc = Instead of Home or Quick access.
freshSetup-tweak-taskView = Hide the Task view button
freshSetup-about-taskView = Win+Tab still works.
freshSetup-tweak-suggestions = Turn off suggestions in Windows
freshSetup-about-suggestions = No tips or suggested apps in Start and Settings.
freshSetup-tweak-silentApps = Stop Windows adding suggested apps
freshSetup-about-silentApps = Windows stops installing promoted apps by itself.
freshSetup-tweak-advertising = Turn off the advertising ID
freshSetup-about-advertising = Apps can no longer use it to aim ads at you.
freshSetup-tweak-lockTips = Plain lock screen
freshSetup-about-lockTips = No tips or adverts over the lock screen picture.
freshSetup-group-privacy = Privacy
freshSetup-group-explorer = Explorer and taskbar
freshSetup-group-start = Start and search
freshSetup-group-speed = Speed and input
freshSetup-group-deep = Deep changes
freshSetup-deepNote = Each of these stops something from working. None is recommended, and nothing ticks them for you.
freshSetup-showDeep = Show deep changes
freshSetup-hideDeep = Hide deep changes
freshSetup-careful = Careful
freshSetup-filter = Filter settings and apps…
freshSetup-simple = Recommended turns off adverts, suggestions and usage reporting, shows file name extensions and removes a few preinstalled apps that hold nothing of yours. You see the list before anything changes.
freshSetup-simpleDone = This PC already has what Recommended would do.
freshSetup-adminSome = Some of these need administrator rights. Restart Prune as administrator, then tick them again.
freshSetup-undoAdmin = Undo needs Prune to run as administrator.
freshSetup-tweak-activity = Stop activity history
freshSetup-about-activity = Windows keeps no record of what you opened, and sends none.
freshSetup-tweak-diagnostics = Send the least diagnostic data
freshSetup-about-diagnostics = The lowest level your edition of Windows allows, and no tips based on it.
freshSetup-tweak-delivery = Don't share updates with other PCs
freshSetup-about-delivery = Updates are downloaded for this PC only and not passed on.
freshSetup-tweak-webSearch = No web results in Start search
freshSetup-about-webSearch = Searching from Start shows what is on this PC.
freshSetup-tweak-endTask = Add End task to the taskbar
freshSetup-about-endTask = Right-click an app on the taskbar to close it when it hangs.
freshSetup-tweak-typing = Don't learn from typing and handwriting
freshSetup-about-typing = Windows stops collecting what you type and write. Suggestions get less personal.
freshSetup-tweak-speech = Turn off online speech recognition
freshSetup-about-speech = Voice typing that needs the internet stops working.
freshSetup-tweak-feedback = Never ask for feedback
freshSetup-about-feedback = Windows stops asking how you like it.
freshSetup-tweak-launches = Don't track which apps you open
freshSetup-about-launches = Start no longer sorts by what you use most.
freshSetup-tweak-location = Turn off location
freshSetup-about-location = Apps, weather and maps can't tell where you are.
freshSetup-tweak-adobeStats = Stop Adobe usage statistics
freshSetup-about-adobeStats = Answers Adobe's statistics servers with nothing, in the hosts file. Some antivirus programs warn about hosts file changes.
freshSetup-tweak-widgets = Turn off Widgets
freshSetup-about-widgets = Removes the weather and news panel from the taskbar.
freshSetup-tweak-searchBox = Hide the taskbar search box
freshSetup-about-searchBox = Press Start and type to search.
freshSetup-tweak-taskbarLeft = Start button on the left
freshSetup-about-taskbarLeft = The taskbar icons line up from the left.
freshSetup-tweak-gallery = Remove Gallery from File Explorer
freshSetup-about-gallery = Your photos stay in Pictures.
freshSetup-tweak-startTips = No recommendations in Start
freshSetup-about-startTips = Start stops suggesting tips, shortcuts and new apps.
freshSetup-tweak-effects = Turn off transparency and animations
freshSetup-about-effects = Windows minimise and maximise at once, and the taskbar is solid.
freshSetup-tweak-mouse = Turn off mouse acceleration
freshSetup-about-mouse = The pointer moves as far as your hand does. After you sign in again.
freshSetup-tweak-stickyKeys = Turn off the Sticky Keys shortcut
freshSetup-about-stickyKeys = Pressing Shift five times no longer asks about Sticky Keys.
freshSetup-tweak-gameCapture = Turn off game recording
freshSetup-about-gameCapture = The Game Bar can no longer record games or save clips.
freshSetup-tweak-ipv6 = Turn off IPv6
freshSetup-about-ipv6 = Some networks, games and VPNs stop connecting. After a restart.
freshSetup-tweak-searchIndex = Turn off Windows Search indexing
freshSetup-about-searchIndex = Searching files gets much slower, and mail search can stop. After a restart.
freshSetup-tweak-wpbt = Block the maker's startup program
freshSetup-about-wpbt = Programs the PC's maker loads from firmware no longer run, including some drivers and anti-theft tools.
organizer-modelTitle = Ask a local model
organizer-modelAbout = For files the rules can’t place. It reads names and dates, never what is inside, and only suggests.
organizer-modelChecking = Checking this PC…
organizer-modelNoMemory = This PC does not have the memory to run the model. It needs 6 GB or more.
organizer-modelNoDisk = There is not enough free space on this PC for the model.
organizer-modelSmall = Download the small model ({ $size })
organizer-modelLarge = Download the larger model ({ $size })
organizer-modelFrom = It runs on the processor. The one download is from huggingface.co and nothing about your files is sent.
organizer-modelDownloading = Downloading… { $percent }%
organizer-modelFolders = Folders it may suggest
organizer-modelSuggest = Suggest folders
organizer-modelThinking = Looking at file { $done } of { $total }…
organizer-modelFound = Suggestions: { $count }. Nothing moves until you tick it and press Move.
organizer-modelRemove = Remove the model ({ $size })
organizer-modelMonth = Suggestions work when sorting by type.
organizer-modelSuggested = Suggested by the model
organizer-modelFailed = The model could not do it: { $error }
games-totalTime = Total play time
games-duration = { $hours } h { $minutes } min
games-otherGames = Other games
games-statLeft = Not played in 6 months
installer-browsers = Browsers
installer-chat = Chat
installer-media = Media
installer-games = Games
installer-tools = Tools
installer-documents = Documents
installer-development = Development
installer-utilities = Utilities
installer-advanced = Advanced tools
installer-microsoft = Microsoft tools
installer-server = Run your own server
deepClean-progress-done = { $percent }% done
deepClean-progress-left = { $percent }% done · about { $time } left
games-details = Details
games-share = Of all your play time
games-recent = Last two weeks
games-lastLabel = Last played
games-folder = Folder
games-noTime = { $launcher } keeps no record of play time on this PC.
games-hoursBefore = Hours from before Prune
games-hoursExplain = Riot keeps no total on this PC. Type the hours a stats website shows you, once, and Prune adds the games you play from then on.
games-hoursField = Whole hours
games-hoursSave = Save
games-hoursTyped = You typed { $hours } hours on { $date }.
games-hoursCounted = Games counted by Prune: { $count }, { $time }.
modeChoice-updates = Update Prune automatically
modeChoice-updatesAbout = Once a day Prune asks GitHub for a newer version, and installs it the next time Prune closes. GitHub sees your IP address.
whatsNewV40-cards-simple-title = Simple or Full
whatsNewV40-cards-simple-description = Choose how much Prune explains. Both have the same tabs, and Settings changes it at any time.
whatsNewV40-cards-more-title = More features
whatsNewV40-cards-more-description = Tabs you add only if you want them: an installer, games, a file organizer, similar photos and more.
whatsNewV40-cards-drives-title = Every drive on the Dashboard
whatsNewV40-cards-drives-description = Pick C:, D: or another drive to see where its space goes, its largest programs and its health.
whatsNewV40-cards-restore-title = A restore point before you uninstall
whatsNewV40-cards-restore-description = Prune asks Windows for one first, unless you turn that off in Settings.
dashboard-largest-noneHere = No installed program is on this drive.
dashboard-driveHealth-needsAdminDisk = Temperature and power-on hours need administrator access.
dashboard-driveHealth-readTemperature = Read temperature (admin)
dashboard-driveHealth-noTemperature = This drive doesn’t report its temperature, even as administrator.
whatsNewV41-cards-look-title = Make it yours
whatsNewV41-cards-look-description = Pick your color and icon under Appearance, and arrange pages with Edit layout.
whatsNewV41-cards-dashboard-title = Four buttons on the Dashboard
whatsNewV41-cards-dashboard-description = Free up space, uninstall a program, make your PC start faster, or see what’s taking space.
whatsNewV41-cards-diskmap-title = Tick and remove in the Disk Map
whatsNewV41-cards-diskmap-description = Tick things in different folders and move them all to Quarantine at once. One Undo brings them back.
whatsNewV41-cards-check-title = Check my folders
whatsNewV41-cards-check-description = The Organizer shows where your loose files would go. Nothing moves until you press the button.
whatsNewV41-cards-clean-title = More to clean
whatsNewV41-cards-clean-description = New cleaners for AMD, NVIDIA, Riot, Discord, Obsidian, Roblox and Fortnite leftovers.
whatsNewV41-cards-fresh-title = Fresh PC setup and Installer
whatsNewV41-cards-fresh-description = Many more Windows settings, each with Undo, and many more apps to install.
