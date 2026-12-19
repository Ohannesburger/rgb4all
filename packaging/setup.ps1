<#
.SYNOPSIS
    rgb4all One-Click Installer / Uninstaller Helper (v0.3.0)
.DESCRIPTION
    Copies rgb4all.exe to %LOCALAPPDATA%\rgb4all (or %ProgramFiles%\rgb4all with -System),
    optionally creates the Windows logon Scheduled Task, checks PawnIO SMBus drivers,
    and optionally stops conflicting vendor RGB software (G HUB, iCUE, CAM, iGameCenter, Synapse, GG, MSI Center).
#>
param(
    [switch]$System,
    [switch]$Uninstall,
    [switch]$NoStartup,
    [switch]$FixConflicts
)

$ErrorActionPreference = "Stop"
$SourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ExePath = Join-Path $SourceDir "rgb4all.exe"
if (-not (Test-Path $ExePath)) {
    $ExePath = Join-Path (Split-Path -Parent $SourceDir) "rgb4all.exe"
}
if (-not (Test-Path $ExePath)) {
    Write-Error "rgb4all.exe not found next to setup.ps1"
}

if ($Uninstall) {
    $argsList = @("setup", "--uninstall")
    if ($System) { $argsList += "--system" }
    & $ExePath @argsList
    exit $LASTEXITCODE
}

$argsList = @("setup", "--install")
if ($System) { $argsList += "--system" }
if (-not $NoStartup) { $argsList += "--startup-on" }
if ($FixConflicts) { $argsList += "--fix-conflicts" }

& $ExePath @argsList
exit $LASTEXITCODE
