# native/perf/capture-3x.ps1: run from the repo root. Starts 3.x's backend on port 3199 against a scratch
# settings folder, saves what every Applications endpoint returned, and stops ONLY the process it started.
# -Leftovers also captures 3.x's leftover scan of every program (Phase 2b; slow: tens of minutes).
param([string]$Out = "$env:TEMP\prune-3x", [switch]$Leftovers)
New-Item -ItemType Directory -Force $Out | Out-Null
$env:UNREVO_SETTINGS_PATH = "$Out\settings.json"
$env:UNREVO_BACKEND_PORT = '3199'
# Where the packaged app keeps it, so 3.x protects the same folders 4.0 does (run from source it would use %LOCALAPPDATA%).
$env:UNREVO_QUARANTINE_ROOT = "$env:APPDATA\Prune\quarantine"
$proc = Start-Process node -ArgumentList 'src/index.js' -WorkingDirectory "$PWD\backend" -PassThru -WindowStyle Hidden
try {
  Start-Sleep 6
  $base = 'http://127.0.0.1:3199/api/programs'
  foreach ($e in 'programs=', 'sizes=sizes', 'versions=versions', 'install-dates=install-dates', 'store=store', 'extensions=extensions',
                 'chocolatey=chocolatey', 'unregistered=unregistered', 'signatures=signatures', 'windows-features=windows-features',
                 'windows-updates=windows-updates', 'other-accounts=other-accounts', 'icons=icons', 'package-icons=package-icons', 'running=running') {
    $name, $path = $e -split '=', 2
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Invoke-WebRequest "$base/$path" -OutFile "$Out\$name.json" -TimeoutSec 120
    '{0,-18} {1,6:n1} s' -f $name, $sw.Elapsed.TotalSeconds
  }
  if ($Leftovers) { node native/perf/capture-3x-leftovers.mjs $Out 3199 }
} finally { Stop-Process -Id $proc.Id -Force }
