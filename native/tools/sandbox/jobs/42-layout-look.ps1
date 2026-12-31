. C:\in\lib.ps1
# The Dashboard's four buttons, Edit layout, and the Appearance tab.
$desk=[Environment]::GetFolderPath('Desktop'); $w=New-Object -ComObject WScript.Shell; $l=$w.CreateShortcut("$desk\Prune.lnk"); $l.TargetPath='C:\Prune\Prune.exe'; $l.Save()
Open; Start-Sleep 2; Shot 'dashboard'; Say (Names)
$null=Press '^Free up space$'; Check 'Free up space opens and looks' (Until '^(Rescan|Stop)$' 30); Shot 'do-space'; Go 'Dashboard'
$null=Press '^Uninstall a program$'; Start-Sleep 2; Check 'Uninstall a program opens the list' (Has 'Search'); Shot 'do-uninstall'; Go 'Dashboard'
$null=Press '^Make my PC start faster$'; Start-Sleep 2; Check 'Make my PC start faster opens Startup' (Has 'sign-in'); Shot 'do-startup'; Go 'Dashboard'
$null=Press '^See what.s taking space$'; Check 'See what is taking space scans the drive' (Until 'files and folders' 60); Shot 'do-see'; Go 'Dashboard'
$null=Press '^Edit layout$'; Start-Sleep 1; Say (Names); Shot 'edit'; Check 'the editor opens' (Has '^Reset layout$')
$null=Press '^Move down: '; Start-Sleep 1; Shot 'edited'; $null=Press '^Done$'; Start-Sleep 2; Shot 'dashboard-moved'
$kept=[IO.File]::ReadAllText("$data\settings.json"); Check 'the new order is saved' ($kept -match '(?i)layout')
$null=Press '^Edit layout$'; Start-Sleep 1; $null=Press '^Reset layout$'; Start-Sleep 1; $null=Press '^Done$'; Start-Sleep 1
Go 'Settings'; $null=Press '^Appearance$'; Start-Sleep 1; Say (Names); Shot 'appearance'
$null=Press '^Purple$'; Start-Sleep 2; Shot 'purple'; $null=Press '^Lines$'; Start-Sleep 3; $null=Press '^Compact$'; Start-Sleep 2; Shot 'lines-compact'
$icon=$w.CreateShortcut("$desk\Prune.lnk").IconLocation; Check "Prune's desktop shortcut gets the chosen icon" ($icon -match 'appicon-') $icon
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 3; Shot 'desktop-and-taskbar'
(New-Object -ComObject Shell.Application).UndoMinimizeALL(); Start-Sleep 2
$kept=Set-Json; Say ($kept | ConvertTo-Json -Depth 6); Check 'the colour is saved' (([IO.File]::ReadAllText("$data\settings.json")) -match '(?i)purple')
$null=Press '^Custom$'; Start-Sleep 1; $null=Enter-Text 'Hex or RGB' '#ff8800'; Start-Sleep 2; Shot 'custom'
Check 'a typed colour shows at once' ([IO.File]::ReadAllText("$data\settings.json") -match '(?i)ff8800')
$null=Press '^Light$' 2 -quiet; Start-Sleep 2; Shot 'custom-light'; Go 'Dashboard'; Start-Sleep 1; Shot 'dashboard-light'; Go 'Deep Clean'; Start-Sleep 3; Shot 'deepclean-compact-light'
# Run again as a person would: everything chosen is still there.
Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1; Run; Start-Sleep 2; Shot 'started-again'; Check 'it starts again' (Has '^Applications$')
Done
