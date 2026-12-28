. C:\in\lib.ps1
$d='C:\T\watch'; New-Item "$d\big" -ItemType Directory -Force | Out-Null; [IO.File]::WriteAllBytes("$d\big\one.bin",(New-Object byte[] 5000000))
Get-ChildItem C:\T -Recurse -File -Filter 'prune-*' -ErrorAction Ignore | Remove-Item -Force
Open; Go 'Storage report'; $null=Press '^Choose folder'; $null=Dialog $d; $null=Press '^Make report$'; Check 'a report is made' (Until '^Storage report .*20' 45); Say (Names); Shot 'report'
$null=Press '^Save as page'; $null=Dialog 'C:\T\report.html'; Start-Sleep 1; $h=Get-Content (Saved 'prune-storage-report*.html').FullName -Raw -ErrorAction Ignore; Check 'it is saved as a page' ($h -match '<html' -and $h -match 'big'); Check 'without the user name' ($h -and $h -notmatch [regex]::Escape($env:USERNAME)); $null=Press '^Copy as text$'; Start-Sleep 1; Check 'and copied' ("$(Get-Clipboard -Raw)" -match 'Drives')
Go 'Storage watch'; $null=Press '^Add folder'; $null=Dialog $d; $null=Press '^Check now$'; Check 'a check is noted' (Until '^Last checked: ' 40); Say (Names); Shot 'watch'; Say "files: $((Get-ChildItem $data,$local -File -ErrorAction Ignore).Name -join ', ')"
$null=Press '^Check once a day$'; $null=Press '^Tell me when a folder grows$'; [IO.File]::WriteAllBytes("$d\big\two.bin",(New-Object byte[] 9000000)); $null=Press '^Check now$'; Start-Sleep 6; Say (Names); Shot 'watch2'
$null=Press '^Stop watching: '; Start-Sleep 1; Check 'Stop watching removes the folder' (Has '^No folders yet'); $null=Press '^Clear history$'; $null=Press '^(Clear|Clear now|Delete)'; Start-Sleep 1; Check 'Clear history clears it' (Has 'Nothing noted yet'); Shot 'cleared'
Go 'Scheduled clean'; Say (Names); $null=Press '^Turn on$'; Start-Sleep 1; Check 'it turns on' (Has '^Turn off$'); $null=Press '^Thursday$'; Start-Sleep 1; Say (Names); Say ([IO.File]::ReadAllText("$data\settings.json")); Shot 'scheduled'; $null=Press '^Turn off$'; Start-Sleep 1; Check 'and off' (Has '^Turn on$')
Go 'Restore points'; $null=Press '^Show restore points$' 2 -quiet; Start-Sleep 5; Say (Names); Shot 'restore'; Check 'it says there are none, or lists them' (Has 'No restore points|^Restore points: |would not do it')
foreach($n in 'Installer','App updates','Games'){ Go $n; Start-Sleep 5; Say "== $n"; Say (Names); Shot ($n -replace ' ') }
Done
