. C:\in\lib.ps1
New-Item C:\T\sc -ItemType Directory -Force | Out-Null; $w=New-Object -ComObject WScript.Shell; $desk=[Environment]::GetFolderPath('Desktop')
foreach($n in 'Gone One','Gone Two','Gone Three','Works'){ Copy-Item C:\Windows\System32\where.exe "C:\T\sc\$n.exe"; $l=$w.CreateShortcut("$desk\$n.lnk"); $l.TargetPath="C:\T\sc\$n.exe"; $l.Save() }; Remove-Item C:\T\sc\Gone*.exe
Open; Go 'Broken shortcuts'; Start-Sleep 3; Say (Names); Shot 'broken'; Check 'it lists the three broken ones' ((Has 'Gone One') -and (Has 'Gone Two') -and (Has 'Gone Three')); Check 'and not the working one' (!(Has '\bWorks\b'))
$null=Press '^Ignore.*Gone One|^Ignore: Gone One|^Ignore$'; Start-Sleep 1; Check 'Ignore hides one' (Has '^Ignored: 1'); $null=Press '^Remove all$'; Start-Sleep 1; Say (Names); $null=Press '^(Remove|Remove all|Confirm)$' 2 -quiet; Start-Sleep 2; Shot 'removed'
$left=@(Get-ChildItem $desk -Filter *.lnk | % BaseName); Check 'Remove all takes the two broken ones only' (($left -contains 'Works') -and @($left | ? { $_ -like 'Gone*' }).Count -eq 1) ($left -join ', ')
Go 'Quarantine'; Start-Sleep 1; Say (Names)
$d='C:\T\pics'; New-Item $d -ItemType Directory -Force | Out-Null
function Pic($path,$seed,$w,$h){ $i=New-Object Drawing.Bitmap 800,600; $g=[Drawing.Graphics]::FromImage($i); $r=New-Object Random $seed; foreach($k in 1..40){ $br=New-Object Drawing.SolidBrush ([Drawing.Color]::FromArgb($r.Next(256),$r.Next(256),$r.Next(256))); $g.FillEllipse($br,$r.Next(700),$r.Next(500),$r.Next(50,400),$r.Next(50,300)) }; $j=New-Object Drawing.Bitmap $i,$w,$h; $j.Save($path,[Drawing.Imaging.ImageFormat]::Jpeg); $g.Dispose(); $i.Dispose(); $j.Dispose() }
Pic "$d\beach.jpg" 1 800 600; Pic "$d\beach small.jpg" 1 400 300; Pic "$d\other.jpg" 2 800 600; Pic "$d\third.jpg" 3 800 600; 'not a picture' | Set-Content "$d\broken.jpg"
Go 'Similar photos'; $null=Press '^Choose folder'; $null=Dialog $d; $null=Press '^Find similar photos$'; Check 'it finds the resized copy' (Until '% alike' 20); Start-Sleep 1; Say (Names); Shot 'similar'
Check 'only that pair' (@(All | ? { $_.Current.Name -match '% alike' }).Count -eq 1); $null=Press '^Move this one: beach small'; $null=Press '^Move to Quarantine \(1\)$'; $null=Press '^Move$'; Start-Sleep 2; Check 'the ticked picture is moved, the other stays' (!(Test-Path "$d\beach small.jpg") -and (Test-Path "$d\beach.jpg")); Shot 'moved'
Go 'Quarantine'; Start-Sleep 1; $null=Press '^Restore$'; Start-Sleep 2; Say (Names); Check 'and Restore brings it back' (Test-Path "$d\beach small.jpg")
Done
