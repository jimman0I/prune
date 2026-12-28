. C:\in\lib.ps1
$run='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'; $ok='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
New-Item C:\T -ItemType Directory -Force | Out-Null; Copy-Item C:\Windows\System32\where.exe C:\T\starter.exe -Force
if(!(Test-Path $run)){ New-Item $run -Force | Out-Null }; Set-ItemProperty $run TestStarter 'C:\T\starter.exe /x'; Set-ItemProperty $run GoneStarter 'C:\T\nothing-here.exe'
Get-ChildItem C:\T -Recurse -File -Filter 'prune-*' -ErrorAction Ignore | Remove-Item -Force
Remove-ItemProperty $run AddedByTest -ErrorAction Ignore; Remove-ItemProperty $ok AddedByTest,TestStarter -ErrorAction Ignore
Open; Go 'Startup'; Check 'it lists both entries' ((Until 'TestStarter' 15) -and (Has 'GoneStarter')); Say (Names); Shot 'list'
$null=Press '^Run TestStarter at sign-in$'; Start-Sleep 2; $v=(Get-ItemProperty $ok -ErrorAction Ignore).TestStarter; Check 'switching off is written the way Windows does it' ($v -and ($v[0] -band 1)) "$v"; Check 'the entry itself stays' ((Get-ItemProperty $run).TestStarter -eq 'C:\T\starter.exe /x')
$null=Press '^Run TestStarter at sign-in$'; Start-Sleep 2; $v=(Get-ItemProperty $ok -ErrorAction Ignore).TestStarter; Check 'and on again' (!$v -or !($v[0] -band 1)) "$v"
$null=Press '^Remove 1 invalid$'; Start-Sleep 1; $null=Press '^(Remove|Confirm)$' 2 -quiet; Start-Sleep 2; $r=Get-ItemProperty $run; Check 'Remove invalid takes only the broken one' (!$r.GoneStarter -and $r.TestStarter); Shot 'invalid'
$null=Press '^Add entry'; Start-Sleep 1; Say (Names); $null=Enter-Text '^Name$' 'AddedByTest'; $null=Enter-Text '^Program$' 'C:\T\starter.exe'; $null=Press '^Add entry$'; Start-Sleep 2; Check 'Add entry writes it' ((Get-ItemProperty $run).AddedByTest -match 'starter\.exe') "$((Get-ItemProperty $run).AddedByTest)"; Shot 'added'
$null=Press '^Export$'; Start-Sleep 1; $null=Press '^Plain text$'; $null=Dialog 'C:\T\startup.txt'; Start-Sleep 1; Check 'Export writes a file' ((Get-Content (Saved 'prune-startup*.txt').FullName -Raw -ErrorAction Ignore) -match 'TestStarter')
$adv='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; Set-ItemProperty $adv HideFileExt 1
Go 'Fresh PC setup'; Start-Sleep 3; Say (Names); Shot 'fresh'; $null=Press '^Show file name extensions'; $null=Press '^Review ticked: 1$'; Start-Sleep 1; Say (Names); Shot 'fresh-review'; $null=Press '^Apply'; Start-Sleep 12; $null=Press '^Apply without a restore point$' 3 -quiet; Start-Sleep 3
Check 'the setting is changed' ((Get-ItemProperty $adv).HideFileExt -eq 0); Say (Names); $null=Press '^(Back|Done)$' 1 -quiet; $null=Press '^Undo: Show file name extensions'; Start-Sleep 2; Check 'Undo sets it back' ((Get-ItemProperty $adv).HideFileExt -eq 1); Shot 'fresh-undone'
Go 'Game analyzer'; $null=Press '^Record the next minute$'; Start-Sleep 2; Say (Names); Shot 'counting'; $null=Press '^Cancel$'; Start-Sleep 1; Check 'Cancel stops the recording' (Has '^Record the next minute$')
Done
