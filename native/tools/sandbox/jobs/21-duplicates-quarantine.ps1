. C:\in\lib.ps1
$d='C:\T\dup'; Remove-Item $d -Recurse -Force -ErrorAction Ignore; New-Item "$d\sub" -ItemType Directory -Force | Out-Null
$b=New-Object byte[] 300000; (New-Object Random 5).NextBytes($b); $c=[byte[]]$b.Clone(); $c[299999]=$c[299999] -bxor 1
[IO.File]::WriteAllBytes("$d\a.bin",$b); [IO.File]::WriteAllBytes("$d\sub\a copy.bin",$b); [IO.File]::WriteAllBytes("$d\sub\a 3.bin",$b); [IO.File]::WriteAllBytes("$d\nearly.bin",$c); (Get-Item "$d\a.bin").LastWriteTime='2020-01-01'
Open; Go 'Duplicates'; $null=Enter-Text 'Folder to search' $d; $null=Press '^Find duplicates$'; Check 'it finds one set of three' (Until '3 identical copies' 15); Say (Names); Shot 'found'
Check 'a file that differs in its last byte is not listed' (!(Has 'nearly\.bin'))
$null=Press '^Keep oldest$'; $null=Press 'Move selected to quarantine|^Move .*uarantine'; Start-Sleep 1; Shot 'ask'; $null=Press '^Move to quarantine$'; Start-Sleep 3
Check 'the oldest stays and two go' ((Test-Path "$d\a.bin") -and !(Test-Path "$d\sub\a copy.bin") -and !(Test-Path "$d\sub\a 3.bin")); Say (Names)
Go 'Quarantine'; Start-Sleep 2; Say (Names); Shot 'quarantine'; $null=Press '^Restore$'; Start-Sleep 2; $null=Press '^Restore$'; Start-Sleep 2; Shot 'restored'
$same=(Test-Path "$d\sub\a 3.bin") -and (Get-FileHash "$d\sub\a 3.bin").Hash -eq (Get-FileHash "$d\a.bin").Hash; Check 'Restore brings both back, unchanged' ($same -and (Test-Path "$d\sub\a copy.bin"))
Go 'Duplicates'; $null=Enter-Text 'Folder to search' $d; $null=Press '^Find duplicates$'; $null=Until '3 identical copies' 15; $null=Press '^Keep newest$'; $null=Press 'Move selected to quarantine|^Move .*uarantine'; $null=Press '^Move to quarantine$'; Start-Sleep 3
Go 'Quarantine'; $null=Press '^Empty Quarantine$'; Shot 'empty-ask'; Say (Names); $null=Press '^Delete all \d+$'; Start-Sleep 3; Check 'Empty Quarantine empties it' (Has 'Nothing in quarantine'); Say "left: $((Get-ChildItem "$data\quarantine" -Recurse -File -ErrorAction Ignore).Count)"; Shot 'emptied'
Done
