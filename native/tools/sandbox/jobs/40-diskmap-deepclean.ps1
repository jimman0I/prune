. C:\in\lib.ps1
$old="$env:TEMP\prune-test-old.tmp"; [IO.File]::WriteAllBytes($old,(New-Object byte[] 4000000)); (Get-Item $old).LastWriteTime=(Get-Date).AddDays(-20)
function Pins { $s=New-Object -ComObject shell.application; @($s.Namespace('shell:::{679f85cb-0220-4080-b29b-5540cc05aab6}').Items() | ? { $_.ExtendedProperty('System.Home.IsPinned') } | % Name) }
$sh=New-Object -ComObject shell.application; New-Item C:\PinA -ItemType Directory -Force | Out-Null; if((Pins) -notcontains 'PinA'){ $sh.Namespace('C:\PinA').Self.InvokeVerb('pintohome'); Start-Sleep 2 }
Get-ChildItem "$env:APPDATA\Microsoft\Windows\Recent" -Recurse -Force -File | % { $_.LastWriteTime=(Get-Date).AddDays(-9) }
Open; Go 'Disk Map'; Say (Names); $null=Press '^Fast scan'; Check 'the fast scan reads the drive' (Until 'files and folders read' 60); Start-Sleep 1; Shot 'map'; $n=Names; Say ($n | select -First 70); Check 'it shows the big folders' (@($n | ? { $_ -match 'Windows' }).Count -gt 0)
$null=Press '^Open Users, '; Start-Sleep 1; Shot 'map-users'; $null=Press '^Files$'; Start-Sleep 1; Shot 'map-files'; $null=Press '^Tree$'
Go 'Deep Clean'; $null=Press '^(Preview|Rescan)$'; Check 'the preview finishes' (Until '^Rescan$' 90); Start-Sleep 1; Shot 'preview'; $null=Press '^Recommended$'; Start-Sleep 1; Check 'Recommended ticks something' (Has '[1-9]\d* selected'); Shot 'recommended'
$on=All | ? { $p=$null; $_.TryGetCurrentPattern($TP,[ref]$p) -and $p.Current.ToggleState -eq 'On' } | % { $_.Current.Name }; Say "ticked: $($on -join '; ')"; Check 'the jump lists are not among them' (@($on | ? { $_ -match 'Jump List' }).Count -eq 0)
$before=Pins; $null=Press '^Clean( |$)'; Start-Sleep 1; Shot 'ask'; Say (Names | select -Last 40); $null=Press '^(Move to Quarantine|Delete|Move to Recycle Bin)$'; Check 'the clean finishes' (Until 'Cleanup complete' 90); Start-Sleep 2; Shot 'cleaned'
Check 'the old temporary file is gone' (!(Test-Path $old)); $after=Pins; Check 'the Quick access pins are kept' (($before -join ',') -eq ($after -join ',') -and $after -contains 'PinA') ($after -join ', ')
Set-Content "$env:TEMP\prune-test-old2.tmp" ('y'*3000000); (Get-Item "$env:TEMP\prune-test-old2.tmp").LastWriteTime=(Get-Date).AddDays(-20); Open 'simple'; Go 'Free up space'; $null=Until '^Rescan$' 40; $null=Press '^Rescan$'; Check 'Simple mode finds something to clean' (Until '^Clean recommended' 60); Start-Sleep 1; Say (Names); Shot 'simple'; $null=Press '^Clean recommended'; Start-Sleep 2; Shot 'simple-ask'; Say (Names | select -Last 25)
$ui="$env:LOCALAPPDATA\Prune\deep-clean-ui.json"
function Aged($hours){
  Get-Process Prune -ErrorAction Ignore | Stop-Process -Force; Start-Sleep 1
  $was=[DateTimeOffset]::UtcNow.AddHours(-$hours).ToUnixTimeMilliseconds()
  [IO.File]::WriteAllText($ui,([IO.File]::ReadAllText($ui) -replace '"savedAt":\s*\d+',"`"savedAt`":$was"))
  $null=Open 'simple'; $null=Go 'Free up space'; Start-Sleep 25; Shot "aged-$hours"
  $null=[IO.File]::ReadAllText($ui) -match '"savedAt":\s*(\d+)'; [long]$Matches[1] -gt $was
}
$again=@(Aged 1)[-1]; Check 'a measurement from an hour ago is kept' (!$again) "measured again: $again"
$again=@(Aged 48)[-1]; Check 'one from two days ago is measured again by itself' $again "measured again: $again"
Done
