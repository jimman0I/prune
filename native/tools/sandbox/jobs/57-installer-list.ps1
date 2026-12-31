. C:\in\lib.ps1
# The app list: groups fold, and typing narrows it.
Open; Go 'Installer'; Start-Sleep 3; Say (Names); Shot 'list'
Check 'the groups are there' ((Has '^Browsers') -and (Has '^Utilities'))
$null=Press '^Show all'; Start-Sleep 1; Shot 'unfolded'; Say (Names | select -First 60)
$null=Enter-Text 'Search' 'fire fox'; Start-Sleep 2; Say (Names); Shot 'filtered'; Check 'typing narrows the list' ((Has 'Firefox') -and !(Has '^7-Zip'))
$null=Enter-Text 'Search' 'zzzzqq'; Start-Sleep 2; Shot 'none'; Check 'it says when nothing is in the list' (Has '^Nothing was found')
Done
