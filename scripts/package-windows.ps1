# Builds the Windows packages (REQ-PKG-002, REQ-PKG-003): a release build of
# Kinoteka, the self-contained folder dist\kinoteka and, from it, the NSIS
# installer and, with -Msix, the unsigned MSIX package.
#
#   ./scripts/package-windows.ps1 -Version 0.1.0 -Out out [-Msix]
#
# -Version  the version the packages carry (the release build passes the
#           tag's, which it has checked against Cargo.toml)
# -Out      folder for Kinoteka-<Version>-x64-setup.exe and, with -Msix,
#           Kinoteka-<Version>-x64.msix (created if missing)
# -Msix     also pack the MSIX from packaging\windows\AppxManifest.xml, whose
#           Version must be <Version>.0
#
# Needs the build environment of README.md (dev-env.ps1 loads it unless it is
# already loaded, as in CI), NSIS 3 (makensis on PATH or in its default
# install folder) and, with -Msix, the Windows SDK's makeappx and makepri (on
# PATH in the MSVC environment, or in the SDK's default install folder).

param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Out,
    [switch]$Msix
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'dev-env.ps1')
. (Join-Path $PSScriptRoot 'windows-sdk.ps1')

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
    $manifest = Join-Path $root 'packaging\windows\AppxManifest.xml'
    if ($Msix) {
        $makeappx = Find-SdkTool 'makeappx'
        $makepri = Find-SdkTool 'makepri'
        # The manifest is committed with the version (a version carrier);
        # check it rather than rewrite it.
        $manifestVersion = ([xml](Get-Content -Raw $manifest)).Package.Identity.Version
        if ($manifestVersion -ne "$Version.0") {
            throw "AppxManifest.xml has Version $manifestVersion, expected $Version.0"
        }
    }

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

    if ($Msix) {
        # The package's root: the installed files, the manifest and the logos.
        $layout = Join-Path $root 'dist\msix'
        if (Test-Path $layout) { Remove-Item -Recurse -Force $layout }
        Copy-Item -Recurse $dist $layout
        Copy-Item $manifest (Join-Path $layout 'AppxManifest.xml')
        $assets = Join-Path $layout 'Assets'
        New-Item -ItemType Directory -Force $assets | Out-Null
        $icons = Join-Path $root 'packaging\icons'
        Copy-Item (Join-Path $icons 'kinoteka-50.png') (Join-Path $assets 'StoreLogo.png')
        Copy-Item (Join-Path $icons 'kinoteka-44.png') (Join-Path $assets 'Square44x44Logo.png')
        Copy-Item (Join-Path $icons 'kinoteka-150.png') (Join-Path $assets 'Square150x150Logo.png')
        # The app icon at the taskbar's, Start's and Open with's sizes, without
        # the accent-colour plate (altform-unplated). Windows picks them through
        # resources.pri; without them it scales the 44px logo onto a plate.
        foreach ($size in 16, 32, 48, 256) {
            $png = Join-Path $icons "kinoteka-$size.png"
            Copy-Item $png (Join-Path $assets "Square44x44Logo.targetsize-$size.png")
            Copy-Item $png (Join-Path $assets "Square44x44Logo.targetsize-${size}_altform-unplated.png")
        }

        # resources.pri indexes only Assets: a folder with just them and the
        # manifest, so Qt's files don't become resources.
        $priRoot = Join-Path $root 'dist\msix-pri'
        if (Test-Path $priRoot) { Remove-Item -Recurse -Force $priRoot }
        New-Item -ItemType Directory -Force $priRoot | Out-Null
        Copy-Item -Recurse $assets (Join-Path $priRoot 'Assets')
        Copy-Item $manifest (Join-Path $priRoot 'AppxManifest.xml')
        $priConfig = Join-Path $root 'dist\priconfig.xml'
        & $makepri createconfig /cf $priConfig /dq en-US /pv 10.0.0 /o
        if ($LASTEXITCODE -ne 0) { throw 'makepri createconfig failed' }
        & $makepri new /pr $priRoot /cf $priConfig /mn (Join-Path $priRoot 'AppxManifest.xml') /of (Join-Path $layout 'resources.pri') /o
        if ($LASTEXITCODE -ne 0) { throw 'makepri new failed' }

        $msixFile = Join-Path (Resolve-Path $Out).Path "Kinoteka-$Version-x64.msix"
        & $makeappx pack /d $layout /p $msixFile /o
        if ($LASTEXITCODE -ne 0) { throw 'makeappx failed' }
        Write-Host "Built $msixFile (unsigned)"
    }
}
finally {
    Pop-Location
}
