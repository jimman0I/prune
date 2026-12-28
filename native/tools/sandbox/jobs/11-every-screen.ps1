. C:\in\lib.ps1
Open
foreach($s in 'Dashboard','Disk Map','Applications','Quarantine','Startup','Duplicates','Deep Clean','Broken shortcuts','Installer','App updates','Games','Restore points','Organizer','Scheduled clean','Storage watch','Storage report','Similar photos','Game analyzer','Fresh PC setup','More features','Settings'){
  $ok=($s -eq 'Dashboard') -or (Press "^$s$" 5); Start-Sleep 2; $n=@(Names); Shot ($s -replace '\W'); $p=Get-Process Prune -ErrorAction Ignore
  Check "$s opens" ($ok -and $n.Count -gt 25 -and $p.Responding) "$($n.Count) items, $([math]::Round($p.WorkingSet64/1MB)) MB"
  "==== $s","$($n -join "`r`n")" | Add-Content "$o\names.txt" -Encoding utf8 }
Done
