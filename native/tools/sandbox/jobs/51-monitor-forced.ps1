. C:\in\lib.ps1
$vlc="$env:ProgramFiles\VideoLAN\VLC"; New-Item C:\T -ItemType Directory -Force | Out-Null; Copy-Item C:\in\bin\vlc-setup.exe C:\T\vlc-setup.exe -Force
if(Test-Path "$vlc\uninstall.exe"){ Start-Process "$vlc\uninstall.exe" /S; foreach($i in 1..30){ Start-Sleep 1; if(!(Test-Path "$vlc\vlc.exe")){ break } }; Start-Sleep 3 }; Remove-Item "$data\install-traces" -Recurse -Force -ErrorAction Ignore
$fake="$env:LOCALAPPDATA\Programs\Zephyr Notes"; New-Item $fake,"$env:APPDATA\Zephyr Notes" -ItemType Directory -Force | Out-Null; 'x'*2000 | Set-Content "$fake\zephyr.exe"; 'cfg' | Set-Content "$env:APPDATA\Zephyr Notes\settings.ini"; New-Item 'HKCU:\Software\Zephyr Notes' -Force | Out-Null
Open; Go 'Applications'; $null=Until 'Installations' 25; $null=Press '^Install with monitoring'; Start-Sleep 1; Say (Names | select -Last 30); Shot 'monitor'
$null=Enter-Text '^Installer$' 'C:\T\vlc-setup.exe'; $null=Press '^Start monitoring$'; $ok=$false
foreach($n in 1..60){ Start-Sleep 1; $d=''; foreach($t in 'VLC','Installer Language'){ $d=[W]::Default($t); if($d){ Say "installer: $d"; break } }; if($d -match 'Finish|\u03A4\u03AD\u03BB\u03BF\u03C2'){ $ok=$true; break } }; Start-Sleep 4; Get-Process vlc -ErrorAction Ignore | Stop-Process -Force; $ok=$ok -and (Test-Path "$vlc\vlc.exe")
Check 'the installer ran' $ok; $null=Press '^Done installing$' 6 -quiet; Check 'the install is recorded' (Until 'Recorded the install of|^Recorded: ' 60); Say (Names | select -Last 30); Shot 'recorded'; $null=Press '^Close$' 3 -quiet
Start-Sleep 6; Check 'VLC carries the Monitored badge' (Has '^Delete install trace$'); Shot 'badge'
$null=Press '^Forced uninstall'; Start-Sleep 1; Say (Names | select -Last 25); $null=Enter-Text '^Program name$' 'Zephyr Notes'; $null=Enter-Text '^Install folder$' $fake; $null=Press '^Continue$'; Start-Sleep 2; Say (Names | select -Last 25); Shot 'forced'
$null=Press '^Search for leftovers$' 5; Start-Sleep 12; $n=(Names) -join ' '; Say (Names | select -Last 60); Shot 'forced-found'; Check 'it finds the folder, the settings and the key' ($n -match 'Programs.Zephyr Notes' -and $n -match 'Roaming.Zephyr Notes' -and $n -match 'Software.Zephyr Notes')
Done
