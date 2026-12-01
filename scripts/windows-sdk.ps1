# Finds Windows SDK tools for package-windows.ps1 (makeappx, makepri) and
# sign-msix-test.ps1 (signtool). Dot-source it:
#
#   . (Join-Path $PSScriptRoot 'windows-sdk.ps1')
#   $makeappx = Find-SdkTool 'makeappx'

# The tool on PATH (as in the MSVC environment), else the newest x64 one in
# the SDK's default install folder.
function Find-SdkTool([string]$Name) {
    $cmd = Get-Command "$Name.exe" -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $bin = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $found = Get-ChildItem -Directory $bin -Filter '10.*' -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\$Name.exe" } |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    if ($found) { return $found }
    throw "$Name.exe not found: install the Windows 10/11 SDK"
}
