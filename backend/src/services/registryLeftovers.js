import { runPowerShellJson } from './powershell.js';
import { buildSearchPattern, nameTerms, psQuote } from './leftoverPattern.js';

/** Where a program's registry leftovers actually live.
 *
 * The original scan looked at the immediate children of HKCU:\Software and
 * HKLM:\Software and nothing else. That misses most of what
 * is actually left behind, and every miss is a key the user is never offered
 * and so never gets rid of:
 *
 *  - WOW6432Node. A 32-bit program on 64-bit Windows writes its settings
 *    under HKLM:\Software\WOW6432Node, which is a sibling of the vendor
 *    keys the old scan read, not one of them. Most installers on this
 *    machine are 32-bit, so this was the largest hole.
 *  - Vendor\Product. Software often nests: the vendor key named for the
 *    company, the product key beneath it. A scan one level deep only ever
 *    matched whichever of the two happened to be on top.
 *  - The Add/Remove Programs entry. This is the key that makes Windows
 *    list a program at all, and the reason a dead entry never leaves the
 *    list on its own. Its key name is a GUID for anything installed by
 *    MSI, so it has to be matched on its DisplayName instead.
 *  - App Paths. What Windows searches when you type a program's name into
 *    Run; a stale one points at a deleted executable.
 *  - Run and RunOnce. These are VALUES inside a key that every program
 *    shares, so they come out one value at a time -- deleting the key
 *    would take every other program's startup entry with it.
 *  - Classes. File associations and ProgIDs, per-user and machine-wide. */
const SOFTWARE_ROOTS = [
  'HKCU:\\Software',
  'HKLM:\\Software',
  'HKLM:\\Software\\WOW6432Node'
];

const CLASSES_ROOTS = ['HKCU:\\Software\\Classes', 'HKLM:\\Software\\Classes'];

const CLSID_ROOTS = [
  'HKCU:\\Software\\Classes\\CLSID',
  'HKLM:\\Software\\Classes\\CLSID',
  'HKLM:\\Software\\Classes\\WOW6432Node\\CLSID'
];

const REGISTERED_APPLICATIONS_ROOTS = [
  'HKCU:\\Software\\RegisteredApplications',
  'HKLM:\\Software\\RegisteredApplications',
  'HKLM:\\Software\\WOW6432Node\\RegisteredApplications'
];

const UNINSTALL_ROOTS = [
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall',
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall'
];

const APP_PATH_ROOTS = [
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\App Paths'
];

const RUN_ROOTS = [
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run',
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\RunOnce',
  // The startup list reads these too. The first two are the policy-
  // enforced Run list; RunServices(Once) are legacy keys that old installers
  // still write and nothing ever removes.
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\\Run',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\\Run',
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunServices',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunServices',
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunServicesOnce',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\RunServicesOnce'
];

/** SharedDLLs: a reference count per shared file, keyed by the file's full
 * path. An installer adds one for every shared DLL it drops and an
 * uninstaller is meant to take it away again; one that does not leaves a
 * count for a file that is gone. The leftover scan reads this list too. The entries are VALUES inside a key every program
 * shares, so they come out one value at a time, like Run. */
export const SHARED_DLL_ROOTS = [
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\SharedDLLs',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\SharedDLLs'
];

/** Three more places the leftover scan reads, all machine-wide.
 *
 *  - Firewall rules. Installing a networked program usually adds an allow
 *    rule; uninstalling it rarely removes it. Each rule is one VALUE in the
 *    FirewallRules key, whose data is a `|`-separated list that includes the
 *    `App=` executable path and the `Name=` the rule was given.
 *  - MSConfig's disabled-startup records. When a startup entry is switched
 *    off in msconfig the entry moves into one subkey here, and stays after
 *    the program is gone.
 *  - Event Log sources. A program that logs to the Application log registers
 *    a source key naming the file that holds its message text. */
export const FIREWALL_RULE_ROOTS = [
  'HKLM:\\System\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\FirewallRules'
];
export const MSCONFIG_STARTUP_ROOTS = [
  'HKLM:\\Software\\Microsoft\\Shared Tools\\MSConfig\\startupreg'
];
export const EVENT_LOG_ROOTS = [
  'HKLM:\\System\\CurrentControlSet\\Services\\EventLog\\Application'
];

/** Caches where Windows records a program's executable by its full path, and
 * keeps the record after the program is gone. Found comparing a real
 * Notepad++ uninstall: the UFH\SHC entry pairing its Start-menu shortcut with
 * notepad++.exe was the one leftover the scan missed.
 *
 * Every entry here is reported only when its path points into the program's
 * own folder: these caches name thousands of executables, and a name match
 * alone says nothing about which one belonged to this program. The two
 * exceptions are `tracing` and `radar`, keyed by executable NAME rather than
 * path, which only the Advanced scan matches by name.
 *
 *  - ufh: shortcut/executable pairs (REG_MULTI_SZ values).
 *  - muiCache: friendly names, value name "<exe>.FriendlyAppName".
 *  - appCompat: compatibility settings and the Program Compatibility
 *    Assistant's record, value name = the executable.
 *  - userAssist: launch history, value names ROT13-encoded and often written
 *    as a known-folder GUID followed by the rest of the path.
 *  - audioPolicy: per-app audio device choices, recorded with a device path
 *    (\Device\HarddiskVolumeN\...) instead of a drive letter.
 *  - installerFolders: folders Windows Installer tracks, value name = folder.
 *  - tracing: RAS tracing keys, "<exe name>_RASAPI32" and similar.
 *  - radar: heap-leak diagnostics, one key per executable file name. */
export const PATH_CACHE_ROOTS = {
  ufh: ['HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\UFH\\SHC'],
  muiCache: ['HKCU:\\Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\Shell\\MuiCache'],
  appCompat: [
    'HKCU:\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers',
    'HKLM:\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers',
    'HKCU:\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Compatibility Assistant\\Store'
  ],
  userAssist: ['HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\UserAssist'],
  audioPolicy: ['HKCU:\\Software\\Microsoft\\Internet Explorer\\LowRegistry\\Audio\\PolicyConfig\\PropertyStore'],
  installerFolders: ['HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Installer\\Folders'],
  tracing: ['HKLM:\\Software\\Microsoft\\Tracing', 'HKLM:\\Software\\WOW6432Node\\Microsoft\\Tracing'],
  radar: ['HKLM:\\Software\\Microsoft\\RADAR\\HeapLeakDetection\\DiagnosedApplications']
};

/** One comparable spelling for a registry path.
 *
 * The same key has several: PowerShell's providers say HKLM:\Software,
 * Get-ChildItem's own .Name property says HKEY_LOCAL_MACHINE\SOFTWARE, and
 * reg.exe accepts either. Case differs freely between them. Comparing raw
 * strings would let a protected key through under an alias, and would list
 * one leftover twice when two passes reached it by different names. */
export function canonicalKeyPath(path) {
  if (typeof path !== 'string') return '';
  const collapsed = path.trim().replace(/[\\/]+/g, '\\').replace(/\\+$/, '');
  return collapsed
    .replace(/^HKEY_LOCAL_MACHINE/i, 'HKLM')
    .replace(/^HKEY_CURRENT_USER/i, 'HKCU')
    .replace(/^HKEY_CLASSES_ROOT/i, 'HKCR')
    .replace(/^HKEY_USERS/i, 'HKU')
    .replace(/^HKEY_CURRENT_CONFIG/i, 'HKCC')
    .replace(/^(HKLM|HKCU|HKCR|HKU|HKCC):/i, '$1')
    .toUpperCase();
}

/** Keys that belong to Windows, or to every program at once.
 *
 * The scan matches key names against the program's name and its publisher,
 * and some publishers are short, common words. Anything published by
 * "Microsoft" matches HKLM:\Software\Microsoft exactly -- and that key is
 * most of what Windows knows about itself. Offering it with a checkbox
 * already ticked is a machine-destroying default, so no pass may ever emit
 * one of these as a whole-key deletion.
 *
 * Every container the scan reads is in here too, for the same reason from
 * the other direction: a match INSIDE one of them is a leftover, the
 * container itself never is. Values are exempt from the rule -- removing
 * one value out of the Run key is the entire point of reading it. */
const CORE_FILE_CLASSES = [
  '*', 'file', 'folder', 'directory', 'drive', 'AllFilesystemObjects', 'Unknown', 'Applications', 'SystemFileAssociations',
  'exefile', 'lnkfile', 'batfile', 'cmdfile', 'dllfile', 'inffile', 'inifile', 'txtfile', 'regfile', 'htmlfile'
];

const PROTECTED_KEYS = new Set([
  ...SOFTWARE_ROOTS, ...CLASSES_ROOTS, ...UNINSTALL_ROOTS, ...APP_PATH_ROOTS, ...RUN_ROOTS, ...SHARED_DLL_ROOTS,
  ...FIREWALL_RULE_ROOTS, ...MSCONFIG_STARTUP_ROOTS, ...EVENT_LOG_ROOTS,
  'HKLM:\\System\\CurrentControlSet\\Services\\EventLog',
  'HKLM:\\System\\CurrentControlSet\\Services',
  ...CLSID_ROOTS, ...REGISTERED_APPLICATIONS_ROOTS,
  'HKLM:\\Software\\Classes\\Installer',
  'HKLM:\\Software\\Classes\\Interface',
  'HKLM:\\Software\\Classes\\TypeLib',
  'HKLM:\\Software\\Classes\\AppID',
  'HKLM:\\Software\\Classes\\WOW6432Node',
  'HKLM:\\Software\\Microsoft',
  'HKCU:\\Software\\Microsoft',
  'HKLM:\\Software\\WOW6432Node\\Microsoft',
  'HKLM:\\Software\\Policies',
  'HKCU:\\Software\\Policies',
  'HKLM:\\Software\\Microsoft\\Windows',
  'HKCU:\\Software\\Microsoft\\Windows',
  'HKLM:\\Software\\Microsoft\\Windows NT',
  'HKCU:\\Software\\Microsoft\\Windows NT',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows',
  'HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion',
  'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion',
  'HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion',
  'HKLM:\\Software\\Microsoft\\Windows NT\\CurrentVersion',
  // Windows' own file-type classes, in both hives. A whole-key delete of one
  // of these breaks how every file or folder on the machine opens, and a
  // program's name can only reach one of them by accident.
  ...CORE_FILE_CLASSES.flatMap((name) => [`HKLM:\\Software\\Classes\\${name}`, `HKCU:\\Software\\Classes\\${name}`])
].map(canonicalKeyPath));

/** Whether this key must never be offered for deletion on its own.
 *
 * Depth is half the rule: a path shorter than hive\Software\Something
 * cannot name one program's own key whatever it is called. */
export function isProtectedKey(path) {
  const canonical = canonicalKeyPath(path);
  if (canonical.split('\\').filter(Boolean).length < 3) return true;
  return PROTECTED_KEYS.has(canonical);
}

/** A PowerShell array literal of single-quoted paths. Several of these
 * contain a space ("App Paths"), so the quoting is not optional -- an
 * unquoted one is two array elements and a parse error, which is the exact
 * shape of the bug that silently took the file scan down for a week. */
function psArray(paths) {
  return `@(${paths.map((p) => `'${p}'`).join(',')})`;
}

/** The extra passes only the Advanced scan makes.
 *
 *  - A third level under each vendor key, for software that nests deeper
 *    than Vendor\Product. Microsoft and the policy hive are not entered:
 *    they hold every other program's keys and a name match inside them is
 *    far more likely to be Windows than a leftover.
 *  - COM registrations. A program's CLSIDs outlive it and are named by GUID,
 *    so they are matched on their label and on the path of the server they
 *    load, which is where the program's name actually appears.
 *  - RegisteredApplications, a list of values rather than keys. */
const advancedRegistryPasses = ({ firewallRoots, eventLogRoots, softwareRoots, clsidRoots, registeredApplicationsRoots }) => `
# Advanced: Vendor\\Product\\Sub, still without entering Microsoft.
foreach ($root in ${psArray(softwareRoots)}) {
  foreach ($vendor in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if ($vendor.PSChildName -match '^(Classes|WOW6432Node|Microsoft|Policies)$') { continue }
    foreach ($product in (Get-ChildItem -Path $vendor.PSPath -ErrorAction SilentlyContinue)) {
      foreach ($key in (Get-ChildItem -Path $product.PSPath -ErrorAction SilentlyContinue)) {
        $child = $key.PSChildName
        if (($child -match $pattern -or $ownNames -contains "$($vendor.PSChildName) $child") -and (Test-Under $vendor.PSChildName $child)) { Add-Found $key.Name $null $false }
      }
    }
  }
}

# Advanced: COM registrations, on the label and on the server they load.
foreach ($root in ${psArray(clsidRoots)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $label = [string]$key.GetValue('')
    $hit = $label -match $ownPattern
    $how = 'name'
    $ofWindows = $false
    foreach ($server in 'InprocServer32','LocalServer32') {
      $sub = $key.OpenSubKey($server)
      if ($sub) {
        $command = [string]$sub.GetValue('')
        $sub.Close()
        if (Test-Anchored $command) { $hit = $true; $how = 'anchor'; break }
        if (-not $hit -and $command -match $ownPattern) { $hit = $true }
        # A sync client's folder in File Explorer's sidebar is its own, though
        # Windows serves every one of them.
        if ($hit -and $null -eq $key.GetValue('System.IsPinnedToNamespaceTree') -and (Test-ServedByWindows $command ([string]$key.OpenSubKey($server).GetValue('Assembly')))) { $ofWindows = $true }
      }
    }
    if ($hit) { Add-Found $key.Name $null $false $how $label $null ($ofWindows -and $how -ne 'anchor') }
  }
}

# Advanced: RegisteredApplications values.
foreach ($root in ${psArray(registeredApplicationsRoots)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      if ((Test-Named $valueName) -or (Test-Named $key.GetValue($valueName))) {
        Add-Found $key.Name $valueName $false 'name' $valueName
      }
    }
  }
}

# Advanced: a firewall rule that matches by the name it was given, but only when
# the program it points at is gone. A rule for an executable that still exists
# belongs to something installed, whatever it is called.
foreach ($root in ${psArray(firewallRoots)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      $data = [string]$key.GetValue($valueName)
      $name = [regex]::Match($data, '(?:^|\\|)Name=([^|]*)').Groups[1].Value
      $app = [regex]::Match($data, '(?:^|\\|)App=([^|]*)').Groups[1].Value
      if (-not (Test-Anchored $app) -and $app -and $name -match $pattern -and -not (Test-Path -LiteralPath ([Environment]::ExpandEnvironmentVariables($app)))) {
        Add-Found $key.Name $valueName $false 'name' ($name + ' ' + $app)
      }
    }
  }
}

# Advanced: Event Log sources. A source is the program's name for itself in the
# Application log. Anchored when the file holding its message text is in the
# program's own folder; otherwise matched by name only when that file is gone.
foreach ($root in ${psArray(eventLogRoots)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $message = [string]$key.GetValue('EventMessageFile')
    if (Test-Anchored $message) {
      Add-Found $key.Name $null $false 'anchor' $key.PSChildName
    } elseif ($key.PSChildName -match $pattern -and $message) {
      $first = [Environment]::ExpandEnvironmentVariables(($message -split ';')[0].Trim('"'))
      if ($first -and -not (Test-Path -LiteralPath $first)) { Add-Found $key.Name $null $false 'name' $key.PSChildName }
    }
  }
}
`;

/** The path-cache passes (see PATH_CACHE_ROOTS), anchored only. They run in
 * Moderate as well as Advanced: an entry naming a file inside the program's
 * own folder is no guess. */
const pathCachePasses = (roots) => `
# Path caches. Without the program's folder nothing here can be anchored.
if ($anchors.Count -gt 0) {
# The anchors with their drive removed, for the audio policy
# store, which records \\Device\\HarddiskVolumeN\\... instead of a drive letter.
$unrooted = @($anchors | ForEach-Object { $_ -replace '^[a-z]:', '' })
function Test-AnchoredUnrooted($value) {
  if (-not $value) { return $false }
  $lower = ([string]$value).ToLowerInvariant()
  foreach ($anchor in $unrooted) { if ($lower.Contains($anchor)) { return $true } }
  return $false
}
# UserAssist writes a path under a known folder as that folder's GUID.
$knownFolders = @{
  '{6D809377-6AF0-444B-8957-A3773F02200E}' = $env:ProgramW6432
  '{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}' = \${env:ProgramFiles(x86)}
  '{905E63B6-C1BF-494E-B29C-65B732D3D21A}' = $env:ProgramFiles
  '{F38BF404-1D43-42F2-9305-67DE0B28FC23}' = $env:windir
  '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}' = [Environment]::GetFolderPath('System')
  '{D65231B0-B2F1-4857-A4CE-A8E7C6EA7D27}' = [Environment]::GetFolderPath('SystemX86')
  '{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}' = $env:LOCALAPPDATA
  '{3EB685DB-65F9-4CF6-A03A-E3EF65729F3D}' = $env:APPDATA
  '{62AB5D82-FDC1-4DC3-A9DD-070D1D495D97}' = $env:ProgramData
  '{5CD7AEE2-2219-4A67-B85D-6C9CE15660CB}' = (Join-Path $env:LOCALAPPDATA 'Programs')
  '{B4BFCC3A-DB2C-424C-B029-7FE99A87C641}' = [Environment]::GetFolderPath('Desktop')
  '{0139D44E-6AFE-49F2-8690-3DAFCAE6FFB8}' = [Environment]::GetFolderPath('CommonPrograms')
  '{A77F5D77-2E2B-44C3-A6A2-ABA601054A51}' = [Environment]::GetFolderPath('Programs')
}
function ConvertFrom-Rot13([string]$text) {
  $chars = $text.ToCharArray()
  for ($i = 0; $i -lt $chars.Length; $i++) {
    $c = [int]$chars[$i]
    if ($c -ge 65 -and $c -le 90) { $chars[$i] = [char]((($c - 65 + 13) % 26) + 65) }
    elseif ($c -ge 97 -and $c -le 122) { $chars[$i] = [char]((($c - 97 + 13) % 26) + 97) }
  }
  return -join $chars
}

foreach ($root in ${psArray(roots.ufh)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      $data = (@($key.GetValue($valueName)) -join '|')
      if (Test-Anchored $data) { Add-Found $key.Name $valueName $false 'anchor' $data }
    }
  }
}

# One regex over every value name at once: Installer\\Folders alone holds
# thousands, and testing them one by one in a loop cost a second per scan.
$anchorRx = '(?i)' + (($anchors | ForEach-Object { [regex]::Escape($_.TrimEnd('\\')) + '(\\\\|$)' }) -join '|')
foreach ($root in ${psArray([...roots.muiCache, ...roots.appCompat, ...roots.installerFolders])}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in @($key.GetValueNames() -match $anchorRx)) {
      Add-Found $key.Name $valueName $false 'anchor' $valueName
    }
  }
}

# ROT13 is its own inverse, so the few anchors are encoded once -- both as
# plain paths and as the known-folder-GUID form -- and compared against the
# raw value names. Decoding every one of several hundred value names in a
# PowerShell loop instead added seconds to every scan.
$encodedAnchors = New-Object System.Collections.ArrayList
foreach ($anchor in $anchors) {
  [void]$encodedAnchors.Add((ConvertFrom-Rot13 $anchor))
  foreach ($guid in $knownFolders.Keys) {
    $folder = [string]$knownFolders[$guid]
    if (-not $folder) { continue }
    $prefix = $folder.ToLowerInvariant().TrimEnd('\\') + '\\'
    if ($anchor.StartsWith($prefix)) {
      [void]$encodedAnchors.Add((ConvertFrom-Rot13 ($guid.ToLowerInvariant() + '\\' + $anchor.Substring($prefix.Length))))
    }
  }
}
foreach ($root in ${psArray(roots.userAssist)}) {
  foreach ($guidKey in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $count = $guidKey.OpenSubKey('Count')
    if (-not $count) { continue }
    foreach ($valueName in $count.GetValueNames()) {
      $lower = $valueName.ToLowerInvariant()
      foreach ($encoded in $encodedAnchors) {
        if ($lower.Contains($encoded)) {
          $decoded = ConvertFrom-Rot13 $valueName
          if ($decoded -match '^(\{[0-9A-Fa-f-]{36}\})(.*)$' -and $knownFolders[$Matches[1].ToUpperInvariant()]) {
            $decoded = $knownFolders[$Matches[1].ToUpperInvariant()] + $Matches[2]
          }
          Add-Found $count.Name $valueName $false 'anchor' $decoded $decoded
          break
        }
      }
    }
    $count.Close()
  }
}

foreach ($root in ${psArray(roots.audioPolicy)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $data = [string]$key.GetValue('')
    if (Test-AnchoredUnrooted $data) { Add-Found $key.Name $null $false 'anchor' $data }
  }
}
}
`;

/** The by-name half of the path caches, for the Advanced scan only: keys
 * named for an executable, which no longer records where it lived. */
const pathCacheNamePasses = (roots) => `
foreach ($root in ${psArray(roots.tracing)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $cut = $key.PSChildName.LastIndexOf('_')
    if ($cut -gt 0 -and $key.PSChildName.Substring(0, $cut) -match $pattern) { Add-Found $key.Name $null $false 'name' $key.PSChildName }
  }
}
foreach ($root in ${psArray(roots.radar)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if (($key.PSChildName -replace '\\.exe$', '') -match $pattern) { Add-Found $key.Name $null $false 'name' $key.PSChildName }
  }
}
`;

/** The whole registry sweep as one script.
 *
 * One call rather than six: each pass is cheap, and six trips through
 * powershell.exe would spend more time starting processes than searching.
 * Exported so a test can run it against real PowerShell -- a mocked test
 * cannot see a script that does not parse. */
export function buildRegistryScript(pattern, {
  advanced = false, anchors = [], sharedDllRoots = SHARED_DLL_ROOTS,
  firewallRoots = FIREWALL_RULE_ROOTS, msconfigRoots = MSCONFIG_STARTUP_ROOTS, eventLogRoots = EVENT_LOG_ROOTS,
  pathCacheRoots = PATH_CACHE_ROOTS, classesPattern = pattern,
  softwareRoots = SOFTWARE_ROOTS, clsidRoots = CLSID_ROOTS, registeredApplicationsRoots = REGISTERED_APPLICATIONS_ROOTS,
  runRoots = RUN_ROOTS, appPathRoots = APP_PATH_ROOTS, ownPattern = pattern, ownNames = []
} = {}) {
  return `
$ErrorActionPreference = 'SilentlyContinue'
$pattern = '${psQuote(pattern)}'
# The Classes hive holds the file-type registrations of every program on the
# machine, so a single shared word ("file") would match hundreds of them. It
# is searched by the program's name and publisher only, never by the single
# words the Advanced scan adds.
$classesPattern = '${psQuote(classesPattern)}'
# The program's own folders, lower-cased with a trailing separator, so that a
# command line merely CONTAINING one is anchored and "...\\foo\\" never matches
# "...\\foobar\\".
$anchors = ${anchors.length > 0 ? `@(${anchors.map((a) => `'${psQuote(String(a).toLowerCase().replace(/[\\/]+$/, ''))}\\'`).join(',')})` : '@()'}
# The program's own name and nothing looser, for the lists that are mostly
# Windows' and for keys inside somebody else's.
$ownPattern = '${psQuote(ownPattern)}'
$ownNames = @(${ownNames.map((n) => `'${psQuote(n)}'`).join(',')})
function Test-Named($text) { return ([string]$text) -match $ownPattern }
# A key inside a vendor's own. One word is enough only where the vendor is this
# program's. The vendor's name is often left off (Microsoft\\Edge); then the rest
# must be the whole name, or Edge would take EdgeWebView.
function Test-Under($vendor, $child) {
  if ($vendor -notmatch '^(Microsoft|ODBC|Clients|Policies)$' -and $vendor -match $pattern) { return $child -match $pattern }
  return (Test-Named $child) -or ($ownNames -contains "$vendor $child")
}
# Whether the file that serves a COM class or an App Paths name is one of
# Windows'. A bare file name is looked up in System32. mscoree.dll serves every
# .NET class, so there the assembly it names decides.
$windowsDir = ([string]$env:SystemRoot).ToLowerInvariant().TrimEnd('\\') + '\\'
function Test-ServedByWindows($command, $assembly) {
  $path = [Environment]::ExpandEnvironmentVariables(([string]$command).Trim()).TrimStart('"')
  if (-not $path) { return $false }
  $file = ($path -split '"')[0].ToLowerInvariant()
  if (($file -split '[\\\\/]')[-1] -eq 'mscoree.dll') { return ([string]$assembly) -match 'b77a5c561934e089|b03f5f7f11d50a3a|31bf3856ad364e35' }
  return ($file -notmatch '[\\\\/]') -or $file.StartsWith($windowsDir)
}
$found = New-Object System.Collections.ArrayList
function Add-Found($path, $valueName, $isUninstall, $how, $text, $label, $ofWindows) {
  [void]$found.Add([pscustomobject]@{ path = $path; valueName = $valueName; isUninstallEntry = $isUninstall; how = $how; text = $text; label = $label; ofWindows = [bool]$ofWindows })
}
function Test-Anchored($value) {
  if (-not $value) { return $false }
  # A trailing separator is added so that a value naming the folder itself
  # ("C:\\Apps\\Foo") is anchored by "c:\\apps\\foo\\" too.
  $lower = ([string]$value).ToLowerInvariant().TrimEnd('\\') + '\\'
  foreach ($anchor in $anchors) { if ($lower.Contains($anchor)) { return $true } }
  return $false
}

# Vendor and product keys named for the program, one level down.
foreach ($root in ${psArray(softwareRoots)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if ($key.PSChildName -match $pattern) { Add-Found $key.Name $null $false }
  }
}
foreach ($root in ${psArray(CLASSES_ROOTS)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if ($key.PSChildName -match $classesPattern) { Add-Found $key.Name $null $false }
  }
}

# And two levels down, for software that nests its product under its
# vendor. WOW6432Node and Classes are skipped here only because they are
# already roots in their own right above.
foreach ($root in ${psArray(softwareRoots)}) {
  foreach ($vendor in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if ($vendor.PSChildName -match '^(Classes|WOW6432Node)$') { continue }
    foreach ($key in (Get-ChildItem -Path $vendor.PSPath -ErrorAction SilentlyContinue)) {
      $child = $key.PSChildName
      if (($child -match $pattern -or $ownNames -contains "$($vendor.PSChildName) $child") -and (Test-Under $vendor.PSChildName $child)) { Add-Found $key.Name $null $false }
    }
  }
}
${pathCachePasses(pathCacheRoots)}
${advanced ? advancedRegistryPasses({ firewallRoots, eventLogRoots, softwareRoots, clsidRoots, registeredApplicationsRoots }) + pathCacheNamePasses(pathCacheRoots) : ''}
# The Add/Remove Programs entry. GetValue on the key object rather than
# Get-ItemProperty: this runs for every one of several hundred entries, and
# the cmdlet costs far more per call than the method it wraps.
foreach ($root in ${psArray(UNINSTALL_ROOTS)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $display = [string]$key.GetValue('DisplayName')
    if ((Test-Anchored $key.GetValue('InstallLocation')) -or (Test-Anchored $key.GetValue('UninstallString')) -or (Test-Anchored $key.GetValue('DisplayIcon'))) {
      Add-Found $key.Name $null $true 'anchor' $display
    } elseif ($key.PSChildName -match $pattern -or $display -match $pattern) {
      Add-Found $key.Name $null $true 'name' $display
    }
  }
}

foreach ($root in ${psArray(appPathRoots)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    if (Test-Anchored $key.GetValue('')) { Add-Found $key.Name $null $false 'anchor' $null }
    elseif ($key.PSChildName -match $pattern) { Add-Found $key.Name $null $false 'name' $null $null (Test-ServedByWindows $key.GetValue('') '') }
  }
}

# Startup entries, which are values rather than keys. Matched on the
# command line as well as the value name: roughly half are named for the
# vendor and half for the executable they launch.
foreach ($root in ${psArray(runRoots)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      $data = [string]$key.GetValue($valueName)
      if (Test-Anchored $data) {
        Add-Found $key.Name $valueName $false 'anchor' ($valueName + ' ' + $data)
      } elseif ($valueName -match $pattern -or (Test-Named $data)) {
        # One word is not enough in a command: "process" is in --processStart.
        Add-Found $key.Name $valueName $false 'name' ($valueName + ' ' + $data)
      }
    }
  }
}

# Firewall rules whose program lives in the program's own folder. The rule is a
# value; its data carries the executable as App=<path>.
foreach ($root in ${psArray(firewallRoots)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      $data = [string]$key.GetValue($valueName)
      $app = [regex]::Match($data, '(?:^|\\|)App=([^|]*)').Groups[1].Value
      if ($app -and (Test-Anchored ([Environment]::ExpandEnvironmentVariables($app)))) {
        $name = [regex]::Match($data, '(?:^|\\|)Name=([^|]*)').Groups[1].Value
        Add-Found $key.Name $valueName $false 'anchor' ($name + ' ' + $app)
      }
    }
  }
}

# Records msconfig keeps for startup entries it switched off. One subkey per
# entry, so the whole subkey goes; matched on its name or on a command that
# points into the program's own folder.
foreach ($root in ${psArray(msconfigRoots)}) {
  foreach ($key in (Get-ChildItem -Path $root -ErrorAction SilentlyContinue)) {
    $command = [string]$key.GetValue('command')
    if (Test-Anchored $command) { Add-Found $key.Name $null $false 'anchor' ($key.PSChildName + ' ' + $command) }
    elseif ($key.PSChildName -match $pattern -or $command -match $pattern) { Add-Found $key.Name $null $false 'name' ($key.PSChildName + ' ' + $command) }
  }
}

# Shared-file reference counts. The value NAME is the file's full path. One in
# the program's own folder is anchored; one that only matches by name must also
# be a file that no longer exists, because a shared DLL that is still on disk
# may well be in use by something else.
foreach ($root in ${psArray(sharedDllRoots)}) {
  $key = Get-Item -Path $root -ErrorAction SilentlyContinue
  if ($key) {
    foreach ($valueName in $key.GetValueNames()) {
      if (Test-Anchored $valueName) {
        Add-Found $key.Name $valueName $false 'anchor' $valueName
      } elseif ($valueName -match $pattern -and -not (Test-Path -LiteralPath $valueName)) {
        Add-Found $key.Name $valueName $false 'name' $valueName
      }
    }
  }
}

$found | ConvertTo-Json -Compress
`;
}

/** Turns what PowerShell reported into the list the UI and the remover
 * take: no duplicates, no protected keys, and no fields that say nothing.
 *
 * A key and a value inside that key are different targets and both
 * survive: the pair (path, valueName) is what makes an entry unique, not
 * the path on its own. */
export function normalizeRegistryItems(raw) {
  const seen = new Set();
  const items = [];

  // An entry the program's own folder vouches for comes first, so when the
  // same key was also reached by name it is the anchored one that survives.
  const ordered = [...(raw || [])].sort((a, b) => (b?.how === 'anchor') - (a?.how === 'anchor'));
  for (const entry of ordered) {
    const path = typeof entry?.path === 'string' ? entry.path.trim() : '';
    if (!path) continue;
    const valueName = typeof entry?.valueName === 'string' && entry.valueName !== '' ? entry.valueName : null;
    if (valueName === null && isProtectedKey(path)) continue;

    const identity = `${canonicalKeyPath(path)}||${valueName === null ? '' : valueName.toUpperCase()}`;
    if (seen.has(identity)) continue;
    seen.add(identity);

    const item = { path };
    if (valueName !== null) item.valueName = valueName;
    if (entry.isUninstallEntry === true) item.isUninstallEntry = true;
    // What the scan matched on, for the confidence tier. `anchored` means the
    // program's own folder is named in it; `text` is the label or command
    // that matched. Both are consumed by leftoverScan and not shown.
    if (entry.how === 'anchor') item.anchored = true;
    // A file of Windows answers for it; the scan holds it back.
    else if (entry.ofWindows === true) item.ofWindows = true;
    if (typeof entry.text === 'string' && entry.text.trim() !== '') item.text = entry.text.slice(0, 300);
    // A readable form of a value name stored encoded (UserAssist's ROT13).
    // Shown in the review; removal still uses the raw valueName.
    if (valueName !== null && typeof entry.label === 'string' && entry.label !== '' && entry.label !== valueName) item.valueLabel = entry.label;
    items.push(item);
  }

  return items;
}

/** Searches the registry for one program's leftovers.
 *
 * Same contract as the other leftover scans: { ok, items }, and a failure
 * is the caller's to downgrade rather than this function's to hide. */
export async function scanRegistryLeftovers(name, publisher, { advanced = false, extraPattern = null, anchorDirs = [] } = {}) {
  const base = buildSearchPattern(...nameTerms(name), publisher);
  // An empty pattern matches every key on the machine. With nothing to match
  // on by name the sweep can still run on the program's folders alone, with a
  // pattern that matches nothing.
  if (base === null && anchorDirs.length === 0) return { ok: true, items: [] };
  const named = base ?? '(?!)';
  const pattern = advanced && extraPattern ? `${named}|${extraPattern}` : named;

  // The Advanced sweep reads thousands of COM keys; the default 15 seconds
  // and a retry would time it out and then do the whole thing over again.
  const options = advanced ? { timeoutMs: 120000, retries: 0 } : undefined;
  const own = buildSearchPattern(...nameTerms(name)) ?? '(?!)';
  const script = buildRegistryScript(pattern, {
    advanced, anchors: anchorDirs, classesPattern: named, ownPattern: own, ownNames: nameTerms(name).filter(Boolean)
  });
  const raw = await runPowerShellJson(script, options);
  const list = raw ? (Array.isArray(raw) ? raw : [raw]) : [];
  return { ok: true, items: normalizeRegistryItems(list) };
}

/** Whether a key path is one this module may hand to PowerShell: a PowerShell
 * drive path in one of the two hives a user program registers itself in. The
 * path becomes a single-quoted literal, so the only character that needs
 * care is the quote; control characters never occur in a real key path. */
function isScannableKeyPath(path) {
  return typeof path === 'string' && /^HK(LM|CU):\\[^\u0000-\u001f]+$/i.test(path);
}

/** The Safe scan's registry half: the program's own key and nothing else,
 * reported only if it is still there. A working uninstaller removes its own
 * key, so on a clean uninstall this is usually empty -- which is the
 * correct, honest answer for a scan that guesses nothing. */
export async function scanRegistryAnchor(registryKey) {
  if (!isScannableKeyPath(registryKey)) return { ok: true, items: [] };
  const literal = registryKey.replace(/'/g, "''");
  const raw = await runPowerShellJson(`
$key = Get-Item -LiteralPath '${literal}' -ErrorAction SilentlyContinue
if ($key) { [pscustomobject]@{ path = $key.Name; valueName = $null; isUninstallEntry = $true } | ConvertTo-Json -Compress }
`);
  const list = raw ? (Array.isArray(raw) ? raw : [raw]) : [];
  return { ok: true, items: normalizeRegistryItems(list) };
}
