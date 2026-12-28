. C:\in\lib.ps1
$np="$env:ProgramFiles\Notepad++"; $p=Start-Process C:\in\bin\notepadpp-setup.exe /S -PassThru; $p.WaitForExit(60000) | Out-Null; Start-Process "$np\notepad++.exe"; Start-Sleep 4; Get-Process notepad++ -ErrorAction Ignore | % { [void]$_.CloseMainWindow() }; Start-Sleep 2
Say "installed: $(Test-Path "$np\notepad++.exe"); settings files: $((Get-ChildItem "$env:APPDATA\Notepad++" -Recurse -File -ErrorAction Ignore).Count)"
Open; Go 'Applications'; Check 'it lists Notepad++' (Until 'Notepad\+\+' 25); Start-Sleep 4; Say (Names | select -First 90); Shot 'apps'
$g=All | ? { $_.Current.ControlType.ProgrammaticName -match 'Group' -and $_.Current.Name -match 'Notepad\+\+' } | select -First 1; $done=$false
if($g){ foreach($x in $g.FindAll($Tree::Descendants,$any)){ $q=$null; if($x.Current.Name -match '^Uninstall' -and $x.TryGetCurrentPattern($IP,[ref]$q)){ $q.Invoke(); $done=$true; break } } }; Check 'its Uninstall button is there' $done; Start-Sleep 1; Say (Names | select -Last 30); Shot 'confirm'
$null=Press '^Start uninstalling$'; $null=Until 'leftover|Nothing left|left behind' 60; Start-Sleep 12; Check 'Notepad++ is uninstalled' (!(Test-Path "$np\notepad++.exe")); Say (Names | select -Last 60); Shot 'review'
Done
