. C:\in\lib.ps1
# Ticking in two folders of the Disk Map, moving the lot, and one Undo.
function Big($path,$mb){ New-Item (Split-Path $path) -ItemType Directory -Force | Out-Null; $bytes=New-Object byte[] (1MB); (New-Object Random 7).NextBytes($bytes); $f=[IO.File]::Create($path); foreach($i in 1..$mb){ $f.Write($bytes,0,$bytes.Length) }; $f.Close() }
Remove-Item C:\TickMe,C:\TickAlso -Recurse -Force -ErrorAction Ignore
Big 'C:\TickMe\one.bin' 600; Big 'C:\TickAlso\two.bin' 500; Big 'C:\TickAlso\stays.bin' 100
$h1=(Get-FileHash C:\TickMe\one.bin).Hash; $h2=(Get-FileHash C:\TickAlso\two.bin).Hash
Open; Go 'Disk Map'; $null=Press '^Fast scan'; Check 'the fast scan reads the drive' (Until 'files and folders read' 60); Start-Sleep 2; Say (Names); Shot 'map'
$null=Press '^Tick TickMe$'; $null=Press '^Open TickAlso, '; Start-Sleep 2; $null=Press '^Tick two\.bin$'; Start-Sleep 1; Say (Names); Shot 'ticked'
Check 'the bar counts both folders' (Has '^Ticked: 2 ')
$null=Press '^Review$'; Start-Sleep 1; Say (Names); Shot 'review'; $null=Press '^Move to quarantine$'; Start-Sleep 4; Say (Names); Shot 'moved'
Check 'both are moved' (!(Test-Path C:\TickMe\one.bin) -and !(Test-Path C:\TickAlso\two.bin)); Check 'the unticked file stays' (Test-Path C:\TickAlso\stays.bin)
$null=Press '^Undo$' 6; Start-Sleep 4; Shot 'undone'
Check 'one Undo brings both back unchanged' (((Get-FileHash C:\TickMe\one.bin -ErrorAction Ignore).Hash -eq $h1) -and ((Get-FileHash C:\TickAlso\two.bin -ErrorAction Ignore).Hash -eq $h2))
$null=Press '^Edit layout$'; Start-Sleep 1; Say (Names); Shot 'edit'; $null=Press '^Done$'
Done
