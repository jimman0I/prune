. C:\in\lib.ps1
Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1; Remove-Item $data -Recurse -Force -ErrorAction Ignore
# a brand new install, answered Full, closed and opened again
Start-Process C:\Prune\Prune.exe; $null=Until '.' 25; Start-Sleep 2; $r=@(All | ? { $_.Current.ControlType.ProgrammaticName -match 'RadioButton' }); $p=$null; if($r.Count -eq 2 -and $r[1].TryGetCurrentPattern($SP,[ref]$p)){ $p.Select() }; Start-Sleep 1
$b=All | ? { $_.Current.ControlType.ProgrammaticName -match 'ControlType.Button' } | select -Last 1; $b.GetCurrentPattern($IP).Invoke(); Start-Sleep 2; $j=Set-Json; Check 'a new install saves leftovers as unticked' ($j.preselectLeftovers -eq $false) "$($j.preselectLeftovers)"; Check 'and modules off' ($j.moduleDuplicates -eq $false)
# English from here; every other setting as a new install has it
Get-Process Prune | Stop-Process -Force; Start-Sleep 1; $t=[IO.File]::ReadAllText("$data\settings.json"); [IO.File]::WriteAllText("$data\settings.json",($t -replace '"language":\s*"[^"]+"','"language": "en"'))
$np="$env:ProgramFiles\Notepad++"; $q=Start-Process C:\in\bin\notepadpp-setup.exe /S -PassThru; $q.WaitForExit(60000) | Out-Null; Start-Process "$np\notepad++.exe"; Start-Sleep 4; Get-Process notepad++ -ErrorAction Ignore | % { [void]$_.CloseMainWindow() }; Start-Sleep 2
New-Item "$env:LOCALAPPDATA\Notepad++" -ItemType Directory -Force | Out-Null; 'leftover' | Set-Content "$env:LOCALAPPDATA\Notepad++\cache.dat"
Run; Go 'Applications'; $null=Until 'Notepad\+\+' 25; Start-Sleep 4
$g=All | ? { $_.Current.ControlType.ProgrammaticName -match 'Group' -and $_.Current.Name -match 'Notepad\+\+ \(' } | select -First 1
if($g){ foreach($x in $g.FindAll($Tree::Descendants,$any)){ $q=$null; if($x.Current.Name -match '^Uninstall' -and $x.TryGetCurrentPattern($IP,[ref]$q)){ $q.Invoke(); break } } }; Start-Sleep 1; $null=Press '^Start uninstalling$'; $null=Until '^Found \d+ leftover' 60; Start-Sleep 1; Say (Names); Shot 'review'
function Boxes($on){ @(All | ? { $z=$null; $_.TryGetCurrentPattern($TP,[ref]$z) -and ($z.Current.ToggleState -eq 'On') -eq $on }) }
Check 'leftovers are listed and none is ticked' ((Boxes $true).Count -eq 0 -and (Boxes $false).Count -gt 0) "$((Boxes $true).Count) ticked of $((Boxes $false).Count + (Boxes $true).Count)"
foreach($x in Boxes $false){ $z=$null; [void]$x.TryGetCurrentPattern($TP,[ref]$z); $z.Toggle(); Start-Sleep -Milliseconds 300 }; $keys=@('HKLM:\Software\WOW6432Node\Notepad++','HKCU:\Software\Notepad++') | ? { Test-Path $_ }; Say "keys before: $($keys -join ', ')"; $file=Test-Path "$env:LOCALAPPDATA\Notepad++\cache.dat"
$null=Press '^Remove selected$'; Start-Sleep 6; Say (Names); Shot 'removed'; Check 'the ticked leftovers are gone' (!(Test-Path "$env:LOCALAPPDATA\Notepad++\cache.dat") -and !@($keys | ? { Test-Path $_ }).Count) "file was there: $file"
$null=Press '^(Done|Finish|Close)$'; $null=Press '^Recently removed$'; Start-Sleep 2; Say (Names); foreach($n in 1..4){ if(!(Press '^Restore$' 2 -quiet)){ break }; Start-Sleep 3 }; Say (Names); Shot 'restored'
Check 'Restore brings the file and the keys back' ((Test-Path "$env:LOCALAPPDATA\Notepad++\cache.dat") -and !@($keys | ? { !(Test-Path $_) }).Count); Done
