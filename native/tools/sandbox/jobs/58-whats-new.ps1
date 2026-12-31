. C:\in\lib.ps1
# What someone updating from 4.0.2 is met with, and where each Show me leads.
$cards='Make it yours','Four buttons on the Dashboard','Tick and remove in the Disk Map','Check my folders','More to clean','Fresh PC setup and Installer'
function Updated($more=@{},$wait='^Tick and remove in the Disk Map$'){ Open 'full' $more; Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1
  $s=Set-Json; $s.lastSeenVersion='4.0.2'; [IO.File]::WriteAllText("$data\settings.json",($s | ConvertTo-Json -Depth 6)); Start-Process C:\Prune\Prune.exe; $null=Until $wait 25; Start-Sleep 2 }
function ShowMe($n){ $b=@(All | ? { $_.Current.Name -eq 'Show me' }); if($b.Count -le $n){ return $false }; $p=$null; if($b[$n].TryGetCurrentPattern($IP,[ref]$p)){ $p.Invoke(); Say "pressed Show me $n"; Start-Sleep 2; return $true }; $false }
Updated; Shot 'whats-new'; Say (Names)
foreach($c in $cards){ Check "the card '$c' is there" (Has "^$([regex]::Escape($c))$") }
Check 'there is a Show me for each card' (@(All | ? { $_.Current.Name -eq 'Show me' }).Count -eq 6)
$leads=@('^Purple$','^Make my PC start faster$','Disk Map','^Check my folders$','^Select everything$','^Recommended')
foreach($n in 0..5){ if($n){ Updated }; Check "Show me on '$($cards[$n])' can be pressed" (ShowMe $n); Start-Sleep 1; Shot "show-$n"; Check "'$($cards[$n])': the window closes and the screen is there" (!(Has '^Got it$') -and (Has $leads[$n])); Say (Names | select -First 14) }
Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1; Start-Process C:\Prune\Prune.exe; $null=Until '^Applications$' 25; Start-Sleep 3
Check 'it does not come a second time' (!(Has '^Tick and remove in the Disk Map$'))
Updated @{language='el'} '^Purple$|.{30}'; Shot 'whats-new-el'
Done
