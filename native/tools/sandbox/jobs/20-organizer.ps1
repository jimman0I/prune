. C:\in\lib.ps1
$d='C:\T\sort'; Remove-Item C:\T\sort -Recurse -Force -ErrorAction Ignore; New-Item $d -ItemType Directory -Force | Out-Null
$files='holiday.jpg','Screenshot 2026-01-02.png','clip.mp4','song.mp3','letter.docx','March invoice.pdf','old.zip','Some Setup.msi','no-type','notes.txt'
foreach($f in $files){ "data of $f" | Set-Content "$d\$f"; (Get-Item "$d\$f").LastWriteTime='2026-03-05' }
Open; Go 'Organizer'; $null=Press '^Choose folder'; $null=Dialog $d; Check 'it finds files' (Until '^Files to sort' 10); Say (Names); Shot 'found'
$null=Press '^Tick all$' 2 -quiet; $null=Press '^Move \('; Shot 'ask'; $null=Press '^Move \('; Check 'it says moved' (Until '^Moved: ' 10); Shot 'moved'
$left=@(Get-ChildItem $d -File | % Name); $in=@(Get-ChildItem $d -Recurse -File | % { $_.FullName.Substring($d.Length+1) }); Say $in
Check 'every file is still there' ($in.Count -eq $files.Count); Check 'pictures are in Pictures' (Test-Path "$d\Pictures\holiday.jpg"); Check 'the invoice is in Invoices' (Test-Path "$d\Invoices\March invoice.pdf"); Check 'installer in Installers' (Test-Path "$d\Installers\Some Setup.msi")
Check 'contents are unchanged' ((Get-Content "$d\Pictures\holiday.jpg") -eq 'data of holiday.jpg')
$null=Press '^Undo last run$'; Check 'it says put back' (Until '^Put back: ' 10); $now=@(Get-ChildItem $d -File | % Name); Check 'Undo puts every file back' ($now.Count -eq $files.Count) ($now -join ', '); Say "folders left: $((Get-ChildItem $d -Directory).Name -join ', ')"
$null=Press '^By month$'; Start-Sleep 1; $null=Press '^Tick all$' 2 -quiet; $null=Press '^Move \('; $null=Press '^Move \('; $null=Until '^Moved: ' 10; $in=@(Get-ChildItem $d -Recurse -File | % { $_.FullName.Substring($d.Length+1) }); Say $in; Check 'by month makes a month folder' (@($in | ? { $_ -match '2026' }).Count -gt 5); $null=Press '^Undo last run$'; Start-Sleep 2; Check 'and undoes it' (@(Get-ChildItem $d -File).Count -eq $files.Count)
$null=Press '^Choose folder'; $null=Dialog 'C:\Windows\System32'; Start-Sleep 1; Check 'it refuses a Windows folder' (Has 'does not sort Windows'); Shot 'refused'
Done
