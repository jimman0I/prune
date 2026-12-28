"up $(Get-Date -f s)" | Set-Content C:\out\runner.txt
while($true){
  foreach($j in Get-ChildItem C:\in\jobs\*.ps1 | Sort-Object Name){
    $d="C:\out\$($j.BaseName)"; if(Test-Path "$d.started"){ continue }
    "x" | Set-Content "$d.started"
    $p=Start-Process powershell.exe "-NoProfile -ExecutionPolicy Bypass -File $($j.FullName)" -PassThru -WindowStyle Hidden -RedirectStandardError "$d.err" -RedirectStandardOutput "$d.std"
    $p.WaitForExit(900000) | Out-Null; "exit $($p.ExitCode)" | Set-Content "$d.done"
  }
  Start-Sleep 1
}
