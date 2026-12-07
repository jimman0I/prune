# native/perf/time-3x.ps1: run from the repo root. Times each of 3.x's Applications endpoints ALONE, on a
# freshly started 3.x backend (port 3199, a new empty scratch settings folder each time, so no snapshot or
# size cache), one request, timed from the request. Stops ONLY the processes it started, by PID.
# 3.x warms its Store list and icon maps 20 s after its backend starts, so a request still running then
# overlaps that warm-up and reads slow: discard such a run.
param([string]$Root = "$env:TEMP\prune-3x-timing", [int]$Runs = 2)
$endpoints = 'programs=', 'sizes=sizes', 'icons=icons', 'store=store', 'package-icons=package-icons', 'signatures=signatures',
  'versions=versions', 'install-dates=install-dates', 'unregistered=unregistered', 'windows-features=windows-features',
  'windows-updates=windows-updates', 'running=running'
$backend = Join-Path $PWD 'backend'
foreach ($run in 1..$Runs) {
  foreach ($e in $endpoints) {
    $name, $path = $e -split '=', 2
    if (Get-NetTCPConnection -State Listen -LocalPort 3199 -ErrorAction SilentlyContinue) { throw 'port 3199 is in use' }
    $dir = Join-Path $Root "$run-$name"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $env:UNREVO_SETTINGS_PATH = "$dir\settings.json"; $env:UNREVO_BACKEND_PORT = '3199'
    $proc = Start-Process node -ArgumentList 'src/index.js' -WorkingDirectory $backend -PassThru -WindowStyle Hidden
    Remove-Item Env:UNREVO_SETTINGS_PATH, Env:UNREVO_BACKEND_PORT
    try {
      Start-Sleep 6
      $sw = [Diagnostics.Stopwatch]::StartNew()
      Invoke-WebRequest "http://127.0.0.1:3199/api/programs/$path" -OutFile "$dir\out.json" -TimeoutSec 120 | Out-Null
      '{0} {1,-16} {2,6:n2} s' -f $run, $name, $sw.Elapsed.TotalSeconds
    } finally { Stop-Process -Id $proc.Id -Force; $proc.WaitForExit(5000) | Out-Null }
  }
}
