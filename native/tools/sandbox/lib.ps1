# Drives Prune by the names it gives screen readers, and checks what really happened on disk.
param()
$ErrorActionPreference='Continue'; $job=[IO.Path]::GetFileNameWithoutExtension($MyInvocation.PSCommandPath)
$o="C:\out\$job"; New-Item $o -ItemType Directory -Force | Out-Null; $log="C:\out\$job.txt"; "start $(Get-Date -f s)" | Set-Content $log -Encoding utf8
Add-Type -AssemblyName System.Windows.Forms,System.Drawing,UIAutomationClient,UIAutomationTypes; Add-Type -Path C:\in\win.cs
$A=[Windows.Automation.AutomationElement]; $Tree=[Windows.Automation.TreeScope]; $any=[Windows.Automation.Condition]::TrueCondition
$IP=[Windows.Automation.InvokePattern]::Pattern; $SP=[Windows.Automation.SelectionItemPattern]::Pattern; $TP=[Windows.Automation.TogglePattern]::Pattern; $VP=[Windows.Automation.ValuePattern]::Pattern
$data="$env:APPDATA\Prune"; $local="$env:LOCALAPPDATA\Prune"
function Say($t){ "$(Get-Date -f HH:mm:ss) $($t -join "`r`n     ")" | Add-Content $log -Encoding utf8 }
function Check($what,$ok,$why=''){ Say "$(if($ok){'PASS'}else{'FAIL'}) $what$(if($why -ne ''){" | $why"})"; if(!$ok){ $script:fails++; Shot "fail$($script:fails)" } }
# The copy skips pixels of exactly 13,11,12 (GDI+ marks its buffer with it), so the picture starts that colour.
function Shot($n){ $b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; $g=[Drawing.Graphics]::FromImage($i); $g.Clear([Drawing.Color]::FromArgb(13,11,12)); $g.CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); $i.Save("$o\$n.png"); $g.Dispose(); $i.Dispose() }
function Win { foreach($r in Get-Process Prune -ErrorAction Ignore){ $h=[W]::Top($r.Id,$false); if($h -ne 0){ return $A::FromHandle($h) } } }
function All { $w=Win; if($w){ $w.FindAll($Tree::Descendants,$any) } }
function Names { All | % { "[$($_.Current.ControlType.ProgrammaticName -replace 'ControlType.')$(if(!$_.Current.IsEnabled){' off'})] $($_.Current.Name)" } }
function Has($rx){ @(All | ? { $_.Current.Name -match $rx }).Count -gt 0 }
function Until($rx,$sec=20){ $e=(Get-Date).AddSeconds($sec); do{ if(Has $rx){ return $true }; Start-Sleep -Milliseconds 300 }while((Get-Date) -lt $e); $false }
function Press($rx,$sec=8,[switch]$quiet){ $e=(Get-Date).AddSeconds($sec); do{ foreach($x in All){ if($x.Current.Name -match $rx -and $x.Current.IsEnabled){ $p=$null; $n=$x.Current.Name
   if($x.TryGetCurrentPattern($IP,[ref]$p)){ $p.Invoke() } elseif($x.TryGetCurrentPattern($SP,[ref]$p)){ $p.Select() } elseif($x.TryGetCurrentPattern($TP,[ref]$p)){ $p.Toggle() } else { continue }
   Say "pressed '$n'"; Start-Sleep -Milliseconds 700; return $true } }; Start-Sleep -Milliseconds 300 }while((Get-Date) -lt $e); if(!$quiet){ Say "NO BUTTON for $rx"; Say (Names) }; $false }
function Enter-Text($rx,$text){ foreach($x in All){ $p=$null; if($x.Current.Name -match $rx -and $x.TryGetCurrentPattern($VP,[ref]$p) -and !$p.Current.IsReadOnly){ $p.SetValue($text); Say "typed '$text'"; Start-Sleep -Milliseconds 500; return $true } }; Say "NO FIELD for $rx"; $false }
# Windows' own open, folder and save dialogs
function Dialog($path,$sec=12){ $e=(Get-Date).AddSeconds($sec); do{ foreach($r in Get-Process Prune -ErrorAction Ignore){ $h=[W]::Top($r.Id,$true); if($h -ne 0){ Start-Sleep -Milliseconds 1200; $x=[W]::Fill($h,$path); Start-Sleep 2; $left=[W]::Top($r.Id,$true) -ne 0; Say "dialog '$([W]::Title($h))': $path, $x$(if($left){', STILL OPEN'})"; return ($x -eq 'ok' -and !$left) } }
   Start-Sleep -Milliseconds 400 }while((Get-Date) -lt $e); Say 'NO DIALOG'; $false }
$mods='Duplicates','Quarantine','BrokenShortcuts','Installer','Updates','Games','RestorePoints','Organizer','ScheduledClean','StorageWatch','StorageReport','SimilarPhotos','GameAnalyzer','FreshSetup'
function Open($mode='full',$more=@{}){ Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1; New-Item $data -ItemType Directory -Force | Out-Null
  $s=@{language='en';interfaceMode=$mode;interfaceModeOffer=$mode;updateCheck=$false;updatesAsked=$true;lastSeenVersion=(Get-Item C:\in\bin\Prune.exe).VersionInfo.ProductVersion;minimizeToTray=$false;restorePointBeforeUninstall=$false;theme='dark';themeSynced=$true}; foreach($m in $mods){ $s["module$m"]=$true }; foreach($k in $more.Keys){ $s[$k]=$more[$k] }
  [IO.File]::WriteAllText("$data\settings.json",($s | ConvertTo-Json -Depth 6)); Run }
function Run { New-Item C:\Prune -ItemType Directory -Force | Out-Null; foreach($f in 'Prune.exe','prune-cli.exe'){ $to="C:\Prune\$f"; if(!(Test-Path $to) -or (Get-Item $to).LastWriteTime -ne (Get-Item "C:\in\bin\$f").LastWriteTime){ Copy-Item "C:\in\bin\$f" $to -Force } }; Say "build $((Get-Item C:\Prune\Prune.exe).VersionInfo.ProductVersion)"; Start-Process C:\Prune\Prune.exe; $null=Until '^Applications$' 25; Start-Sleep 1; $null=Press '^(Got it|Not now|Skip)$' 1 -quiet }
function Go($n){ $null=Press "^$n$"; Start-Sleep 1 }
# A save window keeps the name Prune suggests, in the folder last used
function Saved($pattern){ Get-ChildItem C:\T -Recurse -File -Filter $pattern -ErrorAction Ignore | ? { $_.LastWriteTime -gt (Get-Date).AddSeconds(-20) } | select -First 1 }
function Set-Json { [IO.File]::ReadAllText("$data\settings.json") | ConvertFrom-Json }
function Done { Say "SUMMARY $job : $([int]$script:fails) failed"; Get-Process Prune -ErrorAction Ignore | ? { $_.HasExited -or !$_.Responding } | % { Say "NOT RESPONDING $($_.Id)" }; if(Test-Path "$local\crash.log"){ Say 'CRASH LOG:'; Say (Get-Content "$local\crash.log" -Tail 20); Move-Item "$local\crash.log" "$o\crash.log" -Force }; Say 'DONE' }
