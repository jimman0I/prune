. C:\in\lib.ps1
# Check my folders on made-up loose files, then Recommended in Broken shortcuts.
$desk=[Environment]::GetFolderPath('Desktop'); $dl="$env:USERPROFILE\Downloads"; $docs=[Environment]::GetFolderPath('MyDocuments')
$files="$desk\holiday.jpg","$desk\March invoice.pdf","$dl\clip.mp4","$dl\Old Setup.msi","$dl\old.zip","$docs\letter.docx","$docs\song.mp3"
foreach($f in $files){ "data of $(Split-Path $f -Leaf)" | Set-Content $f; (Get-Item $f).LastWriteTime='2026-03-05' }
Set-Content "$dl\copy of letter.docx" 'data of letter.docx'
$was=@{}; foreach($f in $files){ $was[$f]=(Get-FileHash $f).Hash }
Open; Go 'Organizer'; Say (Names); Shot 'organizer'; $null=Press '^Check my folders$'; Check 'the check finishes' (Until '^(Sort them|Loose files|Nothing to sort)' 40); Start-Sleep 6; Say (Names); Shot 'checked'
Check 'it counts the loose files' (Has '^Loose files that can be sorted: [1-9]'); Check 'nothing moves by itself' (@($files | ? { !(Test-Path -LiteralPath $_) }).Count -eq 0)
$null=Press '^Recommended$' 2 -quiet; $null=Press '^Sort them \('; Start-Sleep 1; Say (Names); Shot 'ask'; $null=Press '^Move \('; Start-Sleep 5; Say (Names); Shot 'sorted'
$gone=@($files | ? { !(Test-Path -LiteralPath $_) }); Check 'the loose files are moved' ($gone.Count -ge 5) "$($gone.Count) of $($files.Count)"
$null=Press '^Undo last run$'; Start-Sleep 5; Shot 'undone'
$bad=@($files | ? { (Get-FileHash -LiteralPath $_ -ErrorAction Ignore).Hash -ne $was[$_] }); Check 'one Undo puts every file back' ($bad.Count -eq 0) ($bad -join ', ')
$null=Press '^Sort one folder$'; Start-Sleep 1; Say (Names); Check 'sorting one folder is still there' (Has '^Choose folder')
Open 'simple'; Go 'Organizer'; Start-Sleep 1; Say (Names); Shot 'simple'; Check 'Simple mode leads with the check' (Has '^Check my folders$')
# Recommended ticks only the shortcuts whose program folder is gone too.
Get-ChildItem $desk -Filter *.lnk | Remove-Item -Force
$w=New-Object -ComObject WScript.Shell
foreach($n in 'Folder gone','File gone'){ New-Item "C:\T\$n" -ItemType Directory -Force | Out-Null; Copy-Item C:\Windows\System32\where.exe "C:\T\$n\app.exe"; $l=$w.CreateShortcut("$desk\$n.lnk"); $l.TargetPath="C:\T\$n\app.exe"; $l.Save() }
Remove-Item 'C:\T\Folder gone' -Recurse -Force; Remove-Item 'C:\T\File gone\app.exe' -Force
Open; Go 'Broken shortcuts'; Start-Sleep 3; Say (Names); Shot 'broken'; $null=Press '^Recommended$'; Start-Sleep 1; Shot 'broken-ticked'; Say (Names)
Check 'it ticks one' (Has '^Remove \(1\)$'); $null=Press '^Remove \(1\)$'; Start-Sleep 3; Shot 'broken-removed'
Check 'the one whose folder is gone is removed, the other stays' (!(Test-Path "$desk\Folder gone.lnk") -and (Test-Path "$desk\File gone.lnk"))
Done
