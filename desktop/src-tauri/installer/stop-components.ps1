# Stops the Anticore service, processes and driver that run from $Dir, so the
# files there can be replaced or removed. Copies in other folders and other
# tools that use WinDivert keep running. Needs an elevated session.
# The app also embeds this file and passes its values through the environment.
param(
    [string]$Dir = $env:ANTICORE_STOP_DIR,
    [int]$KeepPid = $env:ANTICORE_KEEP_PID
)
$ErrorActionPreference = 'SilentlyContinue'
if (-not $Dir) { exit 2 }
$prefix = $Dir.TrimEnd('\') + '\'
$services = 'HKLM:\SYSTEM\CurrentControlSet\Services'

function Test-Inside([string]$Path) {
    $clean = $Path.TrimStart([char]34)
    if ($clean.StartsWith('\??\')) { $clean = $clean.Substring(4) }
    $clean.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase)
}

function Stop-OwnService([string]$Name) {
    $image = (Get-ItemProperty -LiteralPath "$services\$Name" -Name ImagePath).ImagePath
    if (-not $image -or -not (Test-Inside $image)) { return }
    sc.exe stop $Name | Out-Null
    for ($i = 0; $i -lt 50; $i++) {
        $state = sc.exe query $Name
        if ($LASTEXITCODE -ne 0 -or $state -match 'STOPPED') { return }
        Start-Sleep -Milliseconds 200
    }
}

Stop-OwnService 'AnticoreService'
# The MSI names the engine anticore.exe.
# Win32_Process also reports 64-bit paths to a 32-bit host such as the installer's.
Get-CimInstance Win32_Process |
    Where-Object { $_.ProcessId -ne $KeepPid -and $_.ExecutablePath -and (Test-Inside $_.ExecutablePath) } |
    Where-Object { $_.Name -in 'anticore-cli.exe', 'anticore.exe', 'anticore-desktop.exe' } |
    ForEach-Object {
        Stop-Process -Id $_.ProcessId -Force
        Wait-Process -Id $_.ProcessId -Timeout 5
    }
Stop-OwnService 'WinDivert'
exit 0
