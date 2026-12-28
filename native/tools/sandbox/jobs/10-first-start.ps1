. C:\in\lib.ps1
Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Remove-Item $data -Recurse -Force -ErrorAction Ignore
New-Item C:\Prune -ItemType Directory -Force | Out-Null; Copy-Item C:\in\bin\Prune.exe,C:\in\bin\prune-cli.exe C:\Prune -Force
Start-Process C:\Prune\Prune.exe; Check 'a window opens' (Until '.' 25); Start-Sleep 3; Shot 'first'; Say (Names)
$r=@(All | ? { $_.Current.ControlType.ProgrammaticName -match 'RadioButton' }); Check 'it asks Simple or Full' ($r.Count -eq 2) ($r.Current.Name -join ', ')
$p=$null; if($r.Count -eq 2 -and $r[1].TryGetCurrentPattern($SP,[ref]$p)){ $p.Select() }; Start-Sleep 1; $b=All | ? { $_.Current.ControlType.ProgrammaticName -match 'ControlType.Button' } | select -Last 1; $b.GetCurrentPattern($IP).Invoke(); Start-Sleep 2; Say (Names); Shot 'answered'; Check 'answering opens the app' (@(Names).Count -gt 25); Check 'the answer is saved' ((Set-Json).interfaceMode -eq 'full')
Done
