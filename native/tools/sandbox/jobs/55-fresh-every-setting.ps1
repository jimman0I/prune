. C:\in\lib.ps1
# Every setting of Fresh PC setup: applied through the screen, compared value by
# value with what the code says it writes, then undone one by one.
$values=@(
  @('extensions','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','HideFileExt','0'),
  @('hidden','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','Hidden','1'),
  @('thisPc','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','LaunchTo','1'),
  @('taskView','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','ShowTaskViewButton','0'),
  @('suggestions','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SystemPaneSuggestionsEnabled','0'),
  @('suggestions','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SubscribedContent-338388Enabled','0'),
  @('suggestions','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SubscribedContent-338389Enabled','0'),
  @('suggestions','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SubscribedContent-353694Enabled','0'),
  @('suggestions','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SubscribedContent-353696Enabled','0'),
  @('silentApps','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SilentInstalledAppsEnabled','0'),
  @('advertising','HKCU','Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo','Enabled','0'),
  @('lockTips','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','RotatingLockScreenOverlayEnabled','0'),
  @('lockTips','HKCU','Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager','SubscribedContent-338387Enabled','0'),
  @('activity','HKLM','SOFTWARE\Policies\Microsoft\Windows\System','EnableActivityFeed','0'),
  @('activity','HKLM','SOFTWARE\Policies\Microsoft\Windows\System','PublishUserActivities','0'),
  @('activity','HKLM','SOFTWARE\Policies\Microsoft\Windows\System','UploadUserActivities','0'),
  @('diagnostics','HKLM','SOFTWARE\Policies\Microsoft\Windows\DataCollection','AllowTelemetry','0'),
  @('diagnostics','HKCU','Software\Microsoft\Windows\CurrentVersion\Privacy','TailoredExperiencesWithDiagnosticDataEnabled','0'),
  @('delivery','HKLM','SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization','DODownloadMode','0'),
  @('webSearch','HKCU','Software\Microsoft\Windows\CurrentVersion\Search','BingSearchEnabled','0'),
  @('webSearch','HKCU','Software\Policies\Microsoft\Windows\Explorer','DisableSearchBoxSuggestions','1'),
  @('endTask','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings','TaskbarEndTask','1'),
  @('typing','HKCU','Software\Microsoft\InputPersonalization','RestrictImplicitInkCollection','1'),
  @('typing','HKCU','Software\Microsoft\InputPersonalization','RestrictImplicitTextCollection','1'),
  @('typing','HKCU','Software\Microsoft\InputPersonalization\TrainedDataStore','HarvestContacts','0'),
  @('typing','HKCU','Software\Microsoft\Input\TIPC','Enabled','0'),
  @('speech','HKCU','Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy','HasAccepted','0'),
  @('feedback','HKCU','Software\Microsoft\Siuf\Rules','NumberOfSIUFInPeriod','0'),
  @('launches','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','Start_TrackProgs','0'),
  @('location','HKLM','SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location','Value','Deny'),
  @('widgets','HKLM','SOFTWARE\Policies\Microsoft\Dsh','AllowNewsAndInterests','0'),
  @('searchBox','HKCU','Software\Microsoft\Windows\CurrentVersion\Search','SearchboxTaskbarMode','0'),
  @('taskbarLeft','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','TaskbarAl','0'),
  @('gallery','HKCU','Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}','System.IsPinnedToNameSpaceTree','0'),
  @('startTips','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','Start_IrisRecommendations','0'),
  @('effects','HKCU','Software\Microsoft\Windows\CurrentVersion\Themes\Personalize','EnableTransparency','0'),
  @('effects','HKCU','Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced','TaskbarAnimations','0'),
  @('effects','HKCU','Control Panel\Desktop\WindowMetrics','MinAnimate','0'),
  @('mouse','HKCU','Control Panel\Mouse','MouseSpeed','0'),
  @('mouse','HKCU','Control Panel\Mouse','MouseThreshold1','0'),
  @('mouse','HKCU','Control Panel\Mouse','MouseThreshold2','0'),
  @('stickyKeys','HKCU','Control Panel\Accessibility\StickyKeys','Flags','506'),
  @('gameCapture','HKCU','System\GameConfigStore','GameDVR_Enabled','0'),
  @('gameCapture','HKCU','Software\Microsoft\Windows\CurrentVersion\GameDVR','AppCaptureEnabled','0'),
  @('ipv6','HKLM','SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters','DisabledComponents','255'),
  @('searchIndex','HKLM','SYSTEM\CurrentControlSet\Services\WSearch','Start','4'),
  @('wpbt','HKLM','SYSTEM\CurrentControlSet\Control\Session Manager','DisableWpbtExecution','1')
)
$names=@('Stop Adobe usage statistics','Show file name extensions','Show hidden files','Open File Explorer to This PC','Hide the Task view button','Turn off suggestions in Windows','Stop Windows adding suggested apps','Turn off the advertising ID','Plain lock screen','Stop activity history','Send the least diagnostic data','Don''t share updates with other PCs','No web results in Start search','Add End task to the taskbar','Don''t learn from typing and handwriting','Turn off online speech recognition','Never ask for feedback','Don''t track which apps you open','Turn off location','Turn off Widgets','Hide the taskbar search box','Start button on the left','Remove Gallery from File Explorer','No recommendations in Start','Turn off transparency and animations','Turn off mouse acceleration','Turn off the Sticky Keys shortcut','Turn off game recording')
$deepNames=@('Turn off IPv6','Turn off Windows Search indexing','Block the maker''s startup program')
$hosts="$env:SystemRoot\System32\drivers\etc\hosts"
function Read-Value($v){ $p="$($v[1]):\$($v[2])"; $k=Get-Item -LiteralPath $p -ErrorAction Ignore; if(!$k -or $k.GetValueNames() -notcontains $v[3]){ return '(none)' }; "$($k.GetValue($v[3],$null,'DoNotExpandEnvironmentNames'))" }
$before=@{}; foreach($v in $values){ $before["$($v[1]) $($v[2]) $($v[3])"]=Read-Value $v }
$hostsBefore=[Convert]::ToBase64String([IO.File]::ReadAllBytes($hosts))
Open; Go 'Fresh PC setup'; Start-Sleep 4; Say (Names); Shot 'fresh'
Check 'nothing is ticked on arrival' (Has ([regex]::Escape('Review ticked: 0')))
$null=Press '^Recommended$'; Start-Sleep 1; Say (Names); Shot 'recommended'; Check 'Recommended shows the list before changing anything' ((Has '^Apply') -or (Has '^Review ticked: [1-9]'))
$null=Press '^Back$' 2 -quiet; Start-Sleep 1
$null=Press '^Show deep changes$'; Start-Sleep 1; Shot 'deep'
foreach($n in $names+$deepNames){ $rx='^(Careful: )?'+[regex]::Escape($n)
  $box=All | ? { $p=$null; $_.Current.Name -match $rx -and $_.TryGetCurrentPattern($TP,[ref]$p) } | select -First 1
  # A setting already as it would be left has no box.
  if(!$box){ if(Has $rx){ Say "already like this: $n" } else { Check "$n is listed" $false }; continue }
  $p=$box.GetCurrentPattern($TP); if($p.Current.ToggleState -ne 'On'){ if($box.Current.IsEnabled){ $p.Toggle(); Start-Sleep -Milliseconds 150 } else { Say "off and cannot be ticked: $n" } } }
Start-Sleep 1; $null=Press '^Review ticked: \d+$'; Start-Sleep 2; Say (Names); Shot 'review'
$null=Press '^Apply$'; Start-Sleep 20; $null=Press '^Apply without a restore point$' 3 -quiet; Start-Sleep 20; Say (Names); Shot 'applied'
$wrong=@(); foreach($v in $values){ $now=Read-Value $v; if($now -ne $v[4]){ $wrong+="$($v[0]): $($v[3]) is $now, not $($v[4])" } }
Check 'every setting holds what it should' ($wrong.Count -eq 0) ($wrong -join '; ')
Check 'the Adobe lines are in the hosts file' ((Get-Content $hosts -Raw) -match '0\.0\.0\.0 sstats\.adobe\.com')
Check 'and a copy was kept' (Test-Path ($hosts+'.prune-backup'))
$null=Press '^(Back|Done)$' 2 -quiet; Start-Sleep 2; $null=Press '^Show deep changes$' 1 -quiet; Say (Names); Shot 'after'
foreach($n in $names+$deepNames+@('Stop Adobe usage statistics')){ $rx='^Undo: '+[regex]::Escape($n); $null=Press $rx 3 -quiet }
Start-Sleep 3; Shot 'undone'; Say (Names)
$wrong=@(); foreach($v in $values){ $now=Read-Value $v; $was=$before["$($v[1]) $($v[2]) $($v[3])"]; if($now -ne $was){ $wrong+="$($v[0]): $($v[3]) is $now, was $was" } }
Check 'Undo puts every value back as it was' ($wrong.Count -eq 0) ($wrong -join '; ')
Check 'the hosts file is as it was, byte for byte' ([Convert]::ToBase64String([IO.File]::ReadAllBytes($hosts)) -eq $hostsBefore)
Done
