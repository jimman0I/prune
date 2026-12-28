. C:\in\lib.ps1
Open; Go 'Settings'; Start-Sleep 1; Say (Names); Shot 'general'
foreach($t in 'Uninstall','Cleanup','About'){ $x=All | ? { $_.Current.Name -eq $t -and $_.Current.ControlType.ProgrammaticName -match 'Radio|Tab' } | select -First 1; if($x){ $p=$null; if($x.TryGetCurrentPattern($SP,[ref]$p)){ $p.Select() }elseif($x.TryGetCurrentPattern($IP,[ref]$p)){ $p.Invoke() } }; Start-Sleep 1; Check "Settings has $t" ($null -ne $x); Say "== $t"; Say (Names); Shot "tab-$t"
  if($t -eq 'Cleanup'){ $null=Enter-Text 'Folder path, file type or registry key' '*.iso'; $null=Press '^Add$'; Start-Sleep 1; Check 'an exclusion is kept' (Has 'Stop excluding \*?\.iso'); Say ([IO.File]::ReadAllText("$data\settings.json")); $null=Press '^Run sandbox test$' 3 -quiet; Check 'the built-in check passes' (Until 'All checks passed' 20) } }
$list=@{}; foreach($lang in 'el','de','ja','ar'){ Open 'full' @{language=$lang}; Start-Sleep 2; Shot "lang-$lang"; $n=@(Names); Check "it opens in $lang" ($n.Count -gt 25); Say ($n | select -First 12) }
Open 'full' @{theme='light'}; Shot 'light'; Go 'Deep Clean'; Start-Sleep 1; Shot 'light-clean'
Open 'simple'; Start-Sleep 2; Shot 'simple-Dashboard'; Check 'Simple: Dashboard opens' (@(Names).Count -gt 15); foreach($s in 'Disk Map','Applications','Startup','Free up space','Duplicates','Settings'){ Go $s; Start-Sleep 2; Shot "simple-$($s -replace ' ')"; Check "Simple: $s opens" (@(Names).Count -gt 15) }
Done
