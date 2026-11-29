# Fetches the libmpv build pinned in third_party/libmpv.toml and unpacks it into
# third_party/mpv/windows-x86_64/{bin,include,lib}.
#
#   ./scripts/fetch-libmpv.ps1          # does nothing if that version is installed
#   ./scripts/fetch-libmpv.ps1 -Force   # download and reinstall anyway

param(
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is slow with the progress bar

$root = Split-Path $PSScriptRoot
$configPath = Join-Path $root 'third_party\libmpv.toml'
$section = 'windows-x86_64'
$target = Join-Path $root "third_party\mpv\$section"
$marker = Join-Path $target '.installed'

# Minimal reader for the flat `[section]` / `key = "value"` subset of TOML used
# by libmpv.toml.
function Read-FlatToml([string]$path) {
    $data = @{}
    $current = ''
    foreach ($raw in Get-Content -LiteralPath $path) {
        $line = $raw.Trim()
        if ($line -eq '' -or $line.StartsWith('#')) { continue }
        if ($line -match '^\[([^\]]+)\]$') {
            $current = $Matches[1].Trim()
            $data[$current] = @{}
        }
        elseif ($line -match '^([A-Za-z0-9_-]+)\s*=\s*"([^"]*)"\s*(#.*)?$') {
            if (-not $current) { throw "${path}: key '$($Matches[1])' outside a section" }
            $data[$current][$Matches[1]] = $Matches[2]
        }
        else {
            throw "${path}: unsupported line: $raw"
        }
    }
    return $data
}

$config = Read-FlatToml $configPath
if (-not $config.ContainsKey($section)) { throw "$configPath has no [$section] section" }
$cfg = $config[$section]
foreach ($key in 'repository', 'release', 'asset', 'sha256') {
    if (-not $cfg[$key]) { throw "${configPath}: [$section] is missing '$key'" }
}
$expectedHash = $cfg.sha256.ToLowerInvariant()
$wanted = "$($cfg.asset) sha256=$expectedHash"

if (-not $Force -and (Test-Path $marker) -and ((Get-Content -Raw $marker).Trim() -eq $wanted)) {
    Write-Host "libmpv $($cfg.release) ($($cfg.asset)) is already installed in $target"
    return
}

# Download and unpack in a fresh, empty temporary directory.
$work = Join-Path ([IO.Path]::GetTempPath()) ("kinoteka-libmpv-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $work | Out-Null
try {
    $url = "https://github.com/$($cfg.repository)/releases/download/$($cfg.release)/$($cfg.asset)"
    $archive = Join-Path $work $cfg.asset
    Write-Host "Downloading $url"
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $archive -Headers @{ 'User-Agent' = 'kinoteka-fetch-libmpv' }

    $actualHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash.ToLowerInvariant()
    if ($actualHash -ne $expectedHash) {
        throw "SHA-256 mismatch for $($cfg.asset): expected $expectedHash, got $actualHash"
    }

    # Windows' own tar (bsdtar) reads .7z; a tar earlier on PATH (e.g. Git's
    # GNU tar) may not.
    $extracted = Join-Path $work 'extracted'
    New-Item -ItemType Directory $extracted | Out-Null
    & (Join-Path $env:SystemRoot 'System32\tar.exe') -xf $archive -C $extracted
    if ($LASTEXITCODE -ne 0) { throw "Unpacking $($cfg.asset) failed (tar exit code $LASTEXITCODE)" }

    $dll = Join-Path $extracted 'libmpv-2.dll'
    $importLib = Join-Path $extracted 'libmpv.dll.a'
    $headers = Join-Path $extracted 'include\mpv'
    foreach ($p in $dll, $importLib, (Join-Path $headers 'client.h')) {
        if (-not (Test-Path -LiteralPath $p)) { throw "Unexpected archive layout: $(Split-Path -Leaf $p) not found" }
    }

    # Replace the previous install.
    if (Test-Path $target) { Remove-Item -Recurse -Force $target }
    New-Item -ItemType Directory -Force (Join-Path $target 'bin'), (Join-Path $target 'lib'), (Join-Path $target 'include') | Out-Null
    Copy-Item -LiteralPath $dll (Join-Path $target 'bin')
    Copy-Item -LiteralPath $importLib (Join-Path $target 'lib')
    Copy-Item -Recurse -LiteralPath $headers (Join-Path $target 'include')
    Set-Content -LiteralPath $marker -Value $wanted -Encoding utf8

    Write-Host "Installed libmpv $($cfg.release) ($($cfg.asset)) into $target"
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
