# Signs an MSIX with a self-signed test certificate so it installs on this
# machine (AC-PKG-003.3). For local testing only: CI never runs it, and the
# Store signs the package it gets.
#
#   ./scripts/sign-msix-test.ps1 out\Kinoteka-0.1.0-x64.msix
#
# The first run makes a code-signing certificate whose subject is the
# manifest's Publisher, in Cert:\CurrentUser\My, and reuses it afterwards.
# Installing a package signed with it needs the certificate trusted once, from
# an administrator PowerShell (the script prints the command):
#
#   Import-Certificate -FilePath <cer> -CertStoreLocation Cert:\LocalMachine\TrustedPeople
#
# The private key stays in the certificate store; nothing is written into the
# repository (the public .cer goes to %TEMP%; .gitignore has *.pfx).

param(
    [Parameter(Mandatory)][string]$Msix
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot

$manifest = Join-Path $root 'packaging\windows\AppxManifest.xml'
$publisher = ([xml](Get-Content -Raw $manifest)).Package.Identity.Publisher
$friendly = 'Kinoteka MSIX test signing'

function Find-Signtool {
    $cmd = Get-Command 'signtool.exe' -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $bin = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $found = Get-ChildItem -Directory $bin -Filter '10.*' -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName 'x64\signtool.exe' } |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    if ($found) { return $found }
    throw 'signtool.exe not found: install the Windows 10/11 SDK'
}

$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object { $_.Subject -eq $publisher -and $_.FriendlyName -eq $friendly -and $_.NotAfter -gt (Get-Date) } |
    Sort-Object NotAfter -Descending | Select-Object -First 1
if (-not $cert) {
    # Basic constraints "not a CA" and the code-signing EKU, as MSIX needs.
    $cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -FriendlyName $friendly `
        -KeyUsage DigitalSignature -CertStoreLocation Cert:\CurrentUser\My `
        -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
    Write-Host "Made the test certificate $($cert.Thumbprint) in Cert:\CurrentUser\My"
}

$cer = Join-Path $env:TEMP 'kinoteka-msix-test.cer'
Export-Certificate -Cert $cert -FilePath $cer | Out-Null

$signtool = Find-Signtool
& $signtool sign /fd SHA256 /sha1 $cert.Thumbprint /s My $Msix
if ($LASTEXITCODE -ne 0) { throw 'signtool failed' }
Write-Host "Signed $Msix"

$trusted = Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Thumbprint -eq $cert.Thumbprint
if (-not $trusted) {
    Write-Host 'Trust the certificate once, from an administrator PowerShell:'
    Write-Host "  Import-Certificate -FilePath '$cer' -CertStoreLocation Cert:\LocalMachine\TrustedPeople"
}
Write-Host "Then install: Add-AppxPackage '$Msix' (or double-click it)"
