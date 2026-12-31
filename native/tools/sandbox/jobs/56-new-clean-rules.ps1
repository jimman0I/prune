. C:\in\lib.ps1
# The nine rules added in 4.1: made-up files where each one looks, and others
# beside them that must stay.
$l=$env:LOCALAPPDATA; $r=$env:APPDATA
$goes="C:\AMD\RyzenMaster\setup.bin","$l\AMD\DxCache\a.bin","$l\AMD\GLCache\b.bin","$l\AMD\VkCache\c.bin","$r\NVIDIA\ComputeCache\d.bin",
  "$r\riot-client-ux\Cache\e","$r\riot-client-ux\Code Cache\f","$r\riot-client-ux\GPUCache\g","$r\riot-client-ux\DawnCache\h",
  "$l\Discord\packages\Discord-1.0.1-full.nupkg","$l\obsidian-updater\installer.exe","$l\Roblox\Downloads\i","$l\Roblox\logs\j.log",
  "$l\FortniteGame\Saved\Crashes\k","$l\FortniteGame\Saved\Logs\m.log","$l\FortniteGame\Saved\webcache_4430\Cache\n","$l\FortniteGame\Saved\webcache_4430\Default\GPUCache\o"
$stays="$r\riot-client-ux\Cookies","$r\riot-client-ux\Local Storage\keep","$l\Discord\packages\RELEASES","$l\AMD\keep.ini",
  "$l\FortniteGame\Saved\webcache_4430\Cookies","$l\FortniteGame\Saved\webcache_4430\Default\Login Data","$l\FortniteGame\Saved\webcache_4430\Default\Local Storage\keep",
  "$l\FortniteGame\Saved\Config\keep.ini","$l\FortniteGame\Saved\Demos\final.replay"
foreach($f in $goes+$stays){ New-Item (Split-Path $f) -ItemType Directory -Force | Out-Null; [IO.File]::WriteAllBytes($f,(New-Object byte[] 1500000)); (Get-Item $f).LastWriteTime=(Get-Date).AddDays(-20) }
# Riot writes its name with a space after it.
$u='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Riot Game riot_client.'; New-Item $u -Force | Out-Null; Set-ItemProperty $u DisplayName 'Riot Client '; Set-ItemProperty $u UninstallString 'C:\Riot\gone.exe'
Open; Go 'Deep Clean'; $null=Press '^(Preview|Rescan)$'; Check 'the preview finishes' (Until '^Rescan$' 90); Start-Sleep 1; Say (Names); Shot 'preview'
foreach($c in 'AMD','Riot Client','Discord','Obsidian','Roblox','Fortnite'){ Check "$c is listed" (Has ('^'+[regex]::Escape($c))) }
$null=Press '^Recommended$'; Start-Sleep 1; Shot 'recommended'
$null=Press '^Clean( |$)'; Start-Sleep 1; Shot 'ask'; $null=Press '^(Delete|Move to Recycle Bin)$' 2 -quiet; $null=Press '^Move to Quarantine$' 3 -quiet; Check 'the clean finishes' (Until 'Cleanup complete' 120); Start-Sleep 2; Say (Names); Shot 'cleaned'
$left=@($goes | ? { Test-Path -LiteralPath $_ }); Check 'what the new rules name is gone' ($left.Count -eq 0) ($left -join ', ')
$lost=@($stays | ? { !(Test-Path -LiteralPath $_) }); Check 'sign-ins, settings and replays stay' ($lost.Count -eq 0) ($lost -join ', ')
Remove-Item $u -Recurse -Force
Done
