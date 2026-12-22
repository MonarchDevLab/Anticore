# Verifies that the packet engine never leaves the machine offline or misconfigured.
#
#   ./scripts/test-lifecycle.ps1                      kill, stop and service checks (elevated shell)
#   ./scripts/test-lifecycle.ps1 -DownloadUrl <url>   also toggles the engine during a download
#   ./scripts/test-lifecycle.ps1 -Action Snapshot -SnapshotPath before.json
#   ./scripts/test-lifecycle.ps1 -Action Compare  -SnapshotPath before.json
#
# Snapshot/Compare need no elevation. Use them around an action in the app
# (DNS apply and reset, factory reset, update) to prove settings are restored.
# Build the engine first: cargo build --release --manifest-path engine/Cargo.toml
# The panel engine is covered by: cargo test --lib live_panic -- --ignored
[CmdletBinding()]
param(
    [ValidateSet('Run', 'Snapshot', 'Compare')][string]$Action = 'Run',
    [string]$SnapshotPath,
    [string]$Motor,
    [string]$ControlUrl = 'https://example.com/',
    [string]$TargetUrl = 'https://discord.com/',
    [string]$DownloadUrl,
    [ValidateRange(1, 100)][int]$Toggles = 20,
    [string]$OutputPath = (Join-Path ([IO.Path]::GetTempPath()) 'anticore-lifecycle.json')
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Motor) { $Motor = Join-Path $root 'engine\target\release\anticore.exe' }
$recoverySeconds = 3

function Get-NetworkState {
    $state = [ordered]@{}
    # The raw NameServer value is empty for DHCP, unlike Get-DnsClientServerAddress,
    # which reports the effective servers and hides the difference. Windows may pad
    # the stored value with NUL characters.
    foreach ($family in 'Tcpip', 'Tcpip6') {
        $base = "HKLM:\SYSTEM\CurrentControlSet\Services\$family\Parameters\Interfaces"
        foreach ($key in Get-ChildItem -LiteralPath $base | Sort-Object PSChildName) {
            $state["$family/$($key.PSChildName)/NameServer"] = ([string]$key.GetValue('NameServer', '')).Trim([char]0)
        }
    }
    $doh = Get-Item -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Services\Dnscache\Parameters'
    foreach ($name in 'EnableAutoDoh', 'AutoDohTemplate') {
        $state["Dnscache/$name"] = [string]$doh.GetValue($name, '')
    }
    $state['AnticoreService'] = [string](Get-Service AnticoreService -ErrorAction SilentlyContinue).Status
    $state
}

function Compare-NetworkState($Before, $After) {
    foreach ($name in @($Before.Keys) + @($After.Keys) | Sort-Object -Unique) {
        if ([string]$Before[$name] -cne [string]$After[$name]) {
            [ordered]@{ setting = $name; before = [string]$Before[$name]; after = [string]$After[$name] }
        }
    }
}

if ($Action -ne 'Run') {
    if (-not $SnapshotPath) { throw '-SnapshotPath is required' }
    if ($Action -eq 'Snapshot') {
        if (Test-Path -LiteralPath $SnapshotPath) { throw "Refusing to overwrite $SnapshotPath" }
        Get-NetworkState | ConvertTo-Json | Set-Content -LiteralPath $SnapshotPath
        "Saved $SnapshotPath"
        exit 0
    }
    $before = Get-Content -LiteralPath $SnapshotPath -Raw | ConvertFrom-Json -AsHashtable
    $changes = @(Compare-NetworkState $before (Get-NetworkState))
    if ($changes.Count -eq 0) { 'PASS: network settings unchanged'; exit 0 }
    'FAIL: network settings changed'
    $changes | ConvertTo-Json
    exit 1
}

$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Administrator required' }
if (-not (Test-Path -LiteralPath $Motor)) { throw "Engine not found: $Motor" }
# The engine loads the driver from its own folder; a plain cargo build has none.
foreach ($name in 'WinDivert.dll', 'WinDivert64.sys') {
    $beside = Join-Path (Split-Path -Parent $Motor) $name
    if (-not (Test-Path -LiteralPath $beside)) { Copy-Item -LiteralPath (Join-Path $root "engine\vendor\windivert\$name") -Destination $beside }
}
if (Get-Service AnticoreService -ErrorAction SilentlyContinue) { throw 'Existing service present; refusing to replace it' }
if (Get-Process anticore, anticore-cli, anticore-desktop -ErrorAction SilentlyContinue) { throw 'Close Anticore first' }

$data = Join-Path ([IO.Path]::GetTempPath()) "anticore-lifecycle-$PID"
$checks = [Collections.Generic.List[object]]::new()
$engine = $null
$download = $null
$serviceCreated = $false

function Add-Check([string]$Name, [bool]$Passed, [string]$Detail = '') {
    $checks.Add([ordered]@{ name = $Name; passed = $Passed; detail = $Detail })
    '{0}: {1} {2}' -f $(if ($Passed) { 'PASS' } else { 'FAIL' }), $Name, $Detail | Out-Host
}

function Test-Https([string]$Url) {
    & curl.exe -s -o NUL --max-time $recoverySeconds $Url
    $LASTEXITCODE -eq 0
}

function Test-Recovery([string]$Name) {
    # A filtered target may be unreachable without the engine, so the reference
    # is the state measured before the engine first started.
    foreach ($probe in @(@($ControlUrl, $true), @($TargetUrl, $targetBaseline))) {
        if (-not $probe[1]) { continue }
        $clock = [Diagnostics.Stopwatch]::StartNew()
        do { $ok = Test-Https $probe[0] } until ($ok -or $clock.Elapsed.TotalSeconds -ge $recoverySeconds)
        $seconds = [math]::Round($clock.Elapsed.TotalSeconds, 2)
        Add-Check "$Name $($probe[0])" ($ok -and $seconds -le $recoverySeconds) "$seconds s"
    }
}

function Start-Engine {
    $out = Join-Path $data 'stdout.log'
    $script:engine = Start-Process -FilePath $Motor -WindowStyle Hidden -PassThru `
        -ArgumentList @('run', '--profile', 'universal', '--data-dir', "`"$data`"") `
        -RedirectStandardOutput $out -RedirectStandardError (Join-Path $data 'stderr.log')
    for ($i = 0; $i -lt 100; $i++) {
        Start-Sleep -Milliseconds 50
        if ($engine.HasExited) { throw "Engine exited: $(Get-Content (Join-Path $data 'stderr.log') -Raw)" }
        if ((Get-Content -LiteralPath $out -Raw) -match '\[\+\] aktif\.') { return }
    }
    throw 'Engine readiness timeout'
}

function Stop-Engine {
    if ($script:engine -and -not $script:engine.HasExited) {
        Stop-Process -Id $script:engine.Id -Force
        $script:engine.WaitForExit()
    }
    $script:engine = $null
}

$before = Get-NetworkState
try {
    New-Item -ItemType Directory -Path $data | Out-Null
    # Match the desktop defaults, including both kernel drop filters.
    '{"pasif_savunma":true,"quic_engelle":true,"all_sites":true}' | Set-Content -LiteralPath (Join-Path $data 'config.json')

    if (-not (Test-Https $ControlUrl)) { throw "No baseline connectivity to $ControlUrl" }
    $targetBaseline = Test-Https $TargetUrl
    "Target reachable without engine: $targetBaseline" | Out-Host

    Start-Engine
    Add-Check 'running control' (Test-Https $ControlUrl)
    Add-Check 'running target' (Test-Https $TargetUrl)
    Stop-Engine
    Test-Recovery 'after kill'

    Start-Engine
    New-Item -ItemType File -Path (Join-Path $data 'detached.stop') | Out-Null
    $stopped = $engine.WaitForExit($recoverySeconds * 1000)
    Add-Check 'engine stops on request' $stopped
    Stop-Engine
    Test-Recovery 'after requested stop'

    if ($DownloadUrl) {
        $reference = Join-Path $data 'reference.bin'
        $sample = Join-Path $data 'sample.bin'
        & curl.exe -sf -o $reference --max-time 300 $DownloadUrl
        if ($LASTEXITCODE -ne 0) { throw "Reference download failed: $LASTEXITCODE" }
        $download = Start-Process curl.exe -WindowStyle Hidden -PassThru -ArgumentList @('-sf', '--max-time', '300', '-o', "`"$sample`"", "`"$DownloadUrl`"")
        $null = $download.Handle # keeps ExitCode readable after exit
        $done = 0
        while ($done -lt $Toggles -and -not $download.HasExited) { Start-Engine; Stop-Engine; $done++ }
        $download.WaitForExit()
        $same = $download.ExitCode -eq 0 -and (Get-FileHash $reference).Hash -eq (Get-FileHash $sample).Hash
        Add-Check 'download survives toggles' ($same -and $done -eq $Toggles) "$done/$Toggles toggles, curl exit $($download.ExitCode)"
    }

    $result = & sc.exe create AnticoreService binPath= "`"$Motor`" service-run --profile universal --data-dir `"$data`"" start= demand
    if ($LASTEXITCODE -ne 0) { throw "Service create failed: $result" }
    $serviceCreated = $true
    Start-Service AnticoreService
    Start-Sleep -Seconds 2
    Add-Check 'service running control' ((Get-Service AnticoreService).Status -eq 'Running' -and (Test-Https $ControlUrl))
    Stop-Service AnticoreService
    Test-Recovery 'after service stop'
    Start-Service AnticoreService
    Start-Sleep -Seconds 2
    $servicePid = (Get-CimInstance Win32_Service -Filter "Name='AnticoreService'").ProcessId
    if (-not $servicePid) { throw 'Service process not found' }
    Stop-Process -Id $servicePid -Force
    Test-Recovery 'after service kill'
} catch {
    Add-Check 'script completed' $false "$_"
} finally {
    Stop-Engine
    if ($download -and -not $download.HasExited) { Stop-Process -Id $download.Id -Force }
    if ($serviceCreated) {
        Stop-Service AnticoreService -ErrorAction SilentlyContinue
        & sc.exe delete AnticoreService | Out-Null
        Start-Sleep -Milliseconds 500
    }
    if (Test-Path -LiteralPath $data) { Remove-Item -LiteralPath $data -Recurse -Force -ErrorAction SilentlyContinue }
}

$changes = @(Compare-NetworkState $before (Get-NetworkState))
Add-Check 'network settings unchanged' ($changes.Count -eq 0) ($changes | ConvertTo-Json -Compress)
$failed = @($checks | Where-Object { -not $_.passed }).Count
[ordered]@{ timestamp = [DateTime]::UtcNow.ToString('o'); failed = $failed; checks = $checks } |
    ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $OutputPath
"Report: $OutputPath"
exit [int]($failed -gt 0)
