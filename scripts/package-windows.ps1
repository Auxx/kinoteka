# Builds the Windows packages (REQ-PKG-002): a release build of Kinoteka, the
# self-contained folder dist\kinoteka and, from it, the NSIS installer.
#
#   ./scripts/package-windows.ps1 -Version 0.1.0 -Out out
#
# -Version  the version the installer carries (the release build passes the
#           tag's, which it has checked against Cargo.toml)
# -Out      folder for Kinoteka-<Version>-x64-setup.exe (created if missing)
#
# Needs the build environment of README.md (dev-env.ps1 loads it unless it is
# already loaded, as in CI) and NSIS 3 (makensis on PATH or in its default
# install folder).

param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Out
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'dev-env.ps1')

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must be X.Y.Z, got '$Version'" }

function Find-Makensis {
    $cmd = Get-Command makensis -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $default = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'
    if (Test-Path $default) { return $default }
    throw 'makensis not found: install NSIS 3 (https://nsis.sourceforge.io)'
}

# The MSVC runtime DLLs, app-local so no redistributable installer runs
# (AC-PKG-002.2): every DLL of the toolset's x64 CRT redist folder.
function Find-CrtDir {
    if (-not $env:VCToolsRedistDir) { throw 'VCToolsRedistDir is not set: load the MSVC environment (dev-env.ps1)' }
    $dirs = @(Get-ChildItem -Directory (Join-Path $env:VCToolsRedistDir 'x64') -Filter 'Microsoft.VC14*.CRT')
    if ($dirs.Count -ne 1) { throw "Expected one Microsoft.VC14*.CRT folder in $env:VCToolsRedistDir\x64, found $($dirs.Count)" }
    return $dirs[0].FullName
}

Push-Location $root
try {
    $makensis = Find-Makensis
    $crt = Find-CrtDir

    & (Join-Path $PSScriptRoot 'fetch-libmpv.ps1')

    & cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    # The installer installs everything in this folder; start it empty.
    $dist = Join-Path $root 'dist\kinoteka'
    if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
    New-Item -ItemType Directory -Force $dist | Out-Null

    $exe = Join-Path $dist 'kinoteka.exe'
    Copy-Item (Join-Path $root 'target\release\kinoteka.exe') $exe
    $windeployqt = Join-Path (Split-Path $env:QMAKE) 'windeployqt.exe'
    # --no-compiler-runtime: the CRT DLLs are copied below instead of
    # windeployqt's vc_redist installer.
    & $windeployqt --release --no-translations --no-compiler-runtime --qmldir (Join-Path $root 'qml') $exe
    if ($LASTEXITCODE -ne 0) { throw 'windeployqt failed' }
    Copy-Item (Join-Path $root 'third_party\mpv\windows-x86_64\bin\libmpv-2.dll') $dist
    Copy-Item (Join-Path $crt '*.dll') $dist
    foreach ($dll in 'vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll') {
        if (-not (Test-Path (Join-Path $dist $dll))) { throw "$dll is missing from $crt" }
    }
    Write-Host "Assembled $dist (MSVC runtime from $crt)"

    New-Item -ItemType Directory -Force $Out | Out-Null
    $outFile = Join-Path (Resolve-Path $Out).Path "Kinoteka-$Version-x64-setup.exe"
    $nsi = Join-Path $root 'packaging\windows\kinoteka.nsi'
    & $makensis /V2 "/DVERSION=$Version" "/DSRC=$dist" "/DOUTFILE=$outFile" $nsi
    if ($LASTEXITCODE -ne 0) { throw 'makensis failed' }
    Write-Host "Built $outFile"
}
finally {
    Pop-Location
}
