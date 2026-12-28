# Puts the release build and the scripts in a new folder and opens a Windows Sandbox on them.
# Usage, after `cargo build --release --workspace` in native/:
#   powershell -ExecutionPolicy Bypass -File native\tools\sandbox\start.ps1 -Installers C:\path\to\installers
param([string]$Work="$env:TEMP\prune-sandbox", [Parameter(Mandatory)][string]$Installers)
$ErrorActionPreference='Stop'
if(Get-Process WindowsSandboxRemoteSession,WindowsSandboxClient,vmmemWindowsSandbox -ErrorAction Ignore){ throw 'A Windows Sandbox is already open. Close it first.' }
if(Test-Path "$Work\out"){ throw "$Work\out has the results of an earlier run. Move them away, or pass another -Work." }
$in="$Work\in"; $release=(Resolve-Path "$PSScriptRoot\..\..\target\release").Path
New-Item "$in\bin","$in\jobs","$Work\out" -ItemType Directory -Force | Out-Null
Copy-Item "$PSScriptRoot\*.ps1","$PSScriptRoot\win.cs" $in -Force; Copy-Item "$PSScriptRoot\jobs\*.ps1" "$in\jobs" -Force
Copy-Item "$release\Prune.exe","$release\prune-cli.exe" "$in\bin" -Force
foreach($name in 'npp.*.Installer.x64.exe','vlc-*-win64.exe'){
  $file=Get-ChildItem $Installers -Filter $name | Select-Object -First 1
  if(!$file){ throw "$name is not in $Installers" }
  Copy-Item $file.FullName "$in\bin\$(if($name -like 'npp*'){'notepadpp-setup.exe'}else{'vlc-setup.exe'})" -Force
}
$map={ param($from,$to,$readOnly) "<MappedFolder><HostFolder>$from</HostFolder><SandboxFolder>$to</SandboxFolder><ReadOnly>$readOnly</ReadOnly></MappedFolder>" }
@"
<Configuration><ClipboardRedirection>Disable</ClipboardRedirection><AudioInput>Disable</AudioInput><MemoryInMB>6144</MemoryInMB>
<MappedFolders>$(& $map $in 'C:\in' 'true')$(& $map "$Work\out" 'C:\out' 'false')</MappedFolders>
<LogonCommand><Command>powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\in\runner.ps1</Command></LogonCommand></Configuration>
"@ | Set-Content "$Work\prune.wsb" -Encoding utf8
Start-Process "$Work\prune.wsb"; "Results: $Work\out"
