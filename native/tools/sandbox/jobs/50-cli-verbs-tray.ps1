. C:\in\lib.ps1
New-Item C:\Prune,C:\T\q -ItemType Directory -Force | Out-Null; Copy-Item C:\in\bin\Prune.exe,C:\in\bin\prune-cli.exe C:\Prune -Force -ErrorAction Ignore; $cli='C:\Prune\prune-cli.exe'
$l=& $cli list 2>&1; Check 'cli list' ($LASTEXITCODE -eq 0 -and @($l).Count -gt 80) "$(@($l).Count) lines"
$j=& $cli programs --json 2>&1 | Out-String; $k=$null; try{ $k=$j | ConvertFrom-Json }catch{}; Check 'cli programs --json is JSON' ($null -ne $k)
[IO.File]::WriteAllText('C:\T\s.json','{"skipRecentHours":0}')
$f="$env:TEMP\cli-test.tmp"; 'x'*4000 | Set-Content $f; $v=& $cli preview --rules user_temp --settings C:\T\s.json 2>&1; Check 'cli preview changes nothing' ((Test-Path $f) -and $LASTEXITCODE -eq 0) "$v"
$v=& $cli clean --rules user_temp --quarantine --quarantine-dir C:\T\q --settings C:\T\s.json 2>&1; Check 'cli clean moves to the quarantine folder' (!(Test-Path $f) -and @(Get-ChildItem C:\T\q -Recurse -File).Count -gt 1) "$v"
$v=& $cli clean 2>&1; Check 'cli clean without a choice is refused' ($LASTEXITCODE -eq 2)
'secret' | Set-Content C:\T\shred-me.txt; 'keep' | Set-Content C:\T\keep-me.txt
Open; Start-Process C:\Prune\Prune.exe '--shred C:\T\shred-me.txt'; Start-Sleep 4; Say (Names | select -Last 40); Shot 'shred'; Say "Prune processes: $(@(Get-Process Prune).Count)"
Open 'full' @{minimizeToTray=$true}; $w=Win; $c=$null; [void]$w.TryGetCurrentPattern([Windows.Automation.WindowPattern]::Pattern,[ref]$c); $c.Close(); Start-Sleep 3
Check 'closing with "Minimize to tray" keeps it running, without a window' (@(Get-Process Prune -ErrorAction Ignore).Count -eq 1 -and !(Win)); Start-Process C:\Prune\Prune.exe; Start-Sleep 4; Check 'starting it again shows the same one' (@(Get-Process Prune).Count -eq 1 -and (Win)); Shot 'back'
Open; $w=Win; $c=$null; [void]$w.TryGetCurrentPattern([Windows.Automation.WindowPattern]::Pattern,[ref]$c); $c.Close(); Start-Sleep 4; Check 'closing without it ends the program' (@(Get-Process Prune -ErrorAction Ignore).Count -eq 0)
Done
