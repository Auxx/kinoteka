# Builds Kinoteka, deploys Qt next to the binary and runs it.
#
#   ./scripts/run.ps1 [-Screen 1] [-FsControls qt|osc] [-File <video>] [-MpvDll <path>] [-Release]
#
# -Screen      index of the monitor to open on (default 1, the secondary monitor)
# -FsControls  full-screen controls: qt (hot-strip overlay, default) or osc (mpv's OSC)
# -File        video to open on start
# -MpvDll      use another libmpv-2.dll (e.g. C:\soft\mpv.net\libmpv-2.dll) for comparison
# -Release     build and run the release profile

param(
    [int]$Screen = 1,
    [ValidateSet('qt', 'osc')][string]$FsControls = 'qt',
    [string]$File,
    [string]$MpvDll,
    [switch]$Release
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'dev-env.ps1')

Push-Location $root
try {
    $profileDir = if ($Release) { 'release' } else { 'debug' }
    $cargoArgs = @('build') + $(if ($Release) { @('--release') } else { @() })
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    $outDir = Join-Path $root "target\$profileDir"
    $exe = Join-Path $outDir 'kinoteka.exe'

    # Deploy Qt runtime once, and again whenever the exe is newer than the stamp.
    $stamp = Join-Path $outDir '.windeployqt.stamp'
    if (-not (Test-Path $stamp) -or (Get-Item $exe).LastWriteTime -gt (Get-Item $stamp).LastWriteTime) {
        $windeployqt = Join-Path (Split-Path $env:QMAKE) 'windeployqt.exe'
        # cxx-qt links the release Qt libraries even in debug builds.
        & $windeployqt --release --no-translations --qmldir (Join-Path $root 'qml') $exe | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'windeployqt failed' }
        New-Item -ItemType File -Force $stamp | Out-Null
    }

    # Pick the libmpv build to run with.
    $dll = if ($MpvDll) { $MpvDll } else { Join-Path $root 'third_party\mpv\windows-x86_64\bin\libmpv-2.dll' }
    Copy-Item -Force $dll (Join-Path $outDir 'libmpv-2.dll')
    Write-Host "libmpv: $dll"

    $appArgs = @("--screen=$Screen", "--fs-controls=$FsControls")
    if ($File) { $appArgs += (Resolve-Path $File).Path }
    & $exe @appArgs
}
finally {
    Pop-Location
}
