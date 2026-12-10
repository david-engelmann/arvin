<#
.SYNOPSIS
Install a prebuilt arvin Windows release binary with SHA-256 verification.

.DESCRIPTION
Downloads the Windows release zip and SHA256SUMS.txt from GitHub Releases,
verifies the archive SHA-256 digest before extraction, and installs
arvin.exe into the destination directory.

.PARAMETER Version
Release tag to install, as vX.Y.Z or X.Y.Z. Defaults to v0.4.1.

.PARAMETER BinDir
Destination directory. Defaults to $env:CARGO_HOME\bin or $HOME\.cargo\bin.

.PARAMETER BaseUrl
Release download base URL. Accepts file:// URLs or local directories for offline verification.
#>

[CmdletBinding()]
param(
    [string]$Version = "v0.4.1",
    [string]$BinDir = "",
    [string]$BaseUrl = ""
)

$ErrorActionPreference = 'Stop'

function Fail([string]$Message) {
    [Console]::Error.WriteLine("error: $Message")
    if ($PSCommandPath) { exit 1 }
    throw "error: $Message"
}

if ([string]::IsNullOrWhiteSpace($Version)) {
    Fail "-Version must not be empty"
}
if (-not $Version.StartsWith('v')) {
    $Version = "v$Version"
}

if ([string]::IsNullOrWhiteSpace($BinDir)) {
    if (-not [string]::IsNullOrWhiteSpace($env:CARGO_HOME)) {
        $BinDir = Join-Path $env:CARGO_HOME 'bin'
    } elseif (-not [string]::IsNullOrWhiteSpace($HOME)) {
        $BinDir = Join-Path $HOME '.cargo\bin'
    } else {
        Fail "pass -BinDir DIR or set HOME or CARGO_HOME"
    }
}

$arch = $env:PROCESSOR_ARCHITECTURE
if ($arch -eq 'x86' -and $env:PROCESSOR_ARCHITEW6432) {
    $arch = $env:PROCESSOR_ARCHITEW6432
}
if ($arch -ne 'AMD64') {
    Fail "prebuilt Windows archives target x86_64-pc-windows-msvc; build from source with cargo install arvin"
}
$target = 'x86_64-pc-windows-msvc'

if ([string]::IsNullOrWhiteSpace($BaseUrl)) {
    $BaseUrl = "https://github.com/david-engelmann/arvin/releases/download/$Version"
}
$trimmedBase = $BaseUrl.TrimEnd('/')

function Fetch-File([string]$Source, [string]$Dest) {
    if ($Source.StartsWith('file://')) {
        $localPath = ([Uri]$Source).LocalPath
        if (-not (Test-Path -LiteralPath $localPath -PathType Leaf)) {
            return $false
        }
        Copy-Item -LiteralPath $localPath -Destination $Dest
        return $true
    }
    if (Test-Path -LiteralPath $Source -PathType Leaf) {
        Copy-Item -LiteralPath $Source -Destination $Dest
        return $true
    }
    try {
        Invoke-WebRequest -Uri $Source -OutFile $Dest -UseBasicParsing
        return $true
    } catch {
        return $false
    }
}

$archive = "arvin-$Version-$target.zip"
$tmpDir = Join-Path ([IO.Path]::GetTempPath()) ("arvin-install-" + [Guid]::NewGuid().ToString('N'))

try {
    New-Item -ItemType Directory -Path $tmpDir | Out-Null
    $archivePath = Join-Path $tmpDir $archive
    $sumsPath = Join-Path $tmpDir 'SHA256SUMS.txt'
    $singleSumPath = Join-Path $tmpDir "$archive.sha256"

    if (-not (Fetch-File "$trimmedBase/$archive" $archivePath)) {
        Fail "failed to download $trimmedBase/$archive"
    }

    $expectedSha = $null
    if (Fetch-File "$trimmedBase/SHA256SUMS.txt" $sumsPath) {
        foreach ($line in Get-Content -LiteralPath $sumsPath) {
            $trimmed = $line.Trim()
            if ([string]::IsNullOrEmpty($trimmed)) { continue }
            $parts = $trimmed -split '\s+'
            if ($parts.Count -ge 2) {
                $name = $parts[1]
                if ($name.StartsWith('*')) { $name = $name.Substring(1) }
                if ($name -ceq $archive) {
                    $expectedSha = $parts[0].ToLower()
                    break
                }
            }
        }
    }
    if ([string]::IsNullOrEmpty($expectedSha)) {
        if (-not (Fetch-File "$trimmedBase/$archive.sha256" $singleSumPath)) {
            Fail "failed to download SHA256SUMS.txt or $archive.sha256"
        }
        $first = (Get-Content -LiteralPath $singleSumPath | Select-Object -First 1).Trim()
        $expectedSha = ($first -split '\s+')[0].ToLower()
    }

    if ($expectedSha -notmatch '^[0-9a-f]{64}$') {
        Fail "invalid expected SHA-256 digest for $archive"
    }

    $actualSha = (Get-FileHash -LiteralPath $archivePath -Algorithm SHA256).Hash.ToLower()
    if ($actualSha -ne $expectedSha) {
        Fail "SHA-256 mismatch for $archive (expected $expectedSha, got $actualSha)"
    }

    $extractDir = Join-Path $tmpDir 'extract'
    Expand-Archive -LiteralPath $archivePath -DestinationPath $extractDir -Force
    $extractedBin = Join-Path $extractDir 'arvin.exe'
    if (-not (Test-Path -LiteralPath $extractedBin -PathType Leaf)) {
        Fail "archive $archive did not contain arvin.exe"
    }

    if (-not (Test-Path -LiteralPath $BinDir -PathType Container)) {
        New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    }
    $destBin = Join-Path $BinDir 'arvin.exe'
    Copy-Item -LiteralPath $extractedBin -Destination $destBin -Force
    Write-Output "installed arvin ($Version) to $destBin"
} finally {
    if (Test-Path -LiteralPath $tmpDir -PathType Container) {
        Remove-Item -LiteralPath $tmpDir -Recurse -Force
    }
}
