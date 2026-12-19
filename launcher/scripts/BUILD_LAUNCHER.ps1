<#
.SYNOPSIS
  Builds the launcher's release program in a neutral folder and checks that it carries no personal path.

.DESCRIPTION
  Exports the committed tree (git archive: nothing uncommitted is built) to <Work>\src-<Version>, builds
  `cargo build --release --locked` there with --remap-path-prefix for the source, Cargo and rustup folders,
  then looks in the program (ASCII and UTF-16) for the user's folders, the user name and e-mail shapes.
  It writes <Out>\VIctory-Bogdy-Launcher.exe and <Out>\SHA256.txt (the one-line sidecar the launcher's
  self-update reads: "<64 hex>  VIctory-Bogdy-Launcher.exe"). Nothing is uploaded or published.

  Refuses to run while victory-amd.exe is open.

  SIGNING (not done by default; the launcher is NOT signed today):
    -Sign runs signtool on the finished program with the certificate named by -CertThumbprint (a code
    signing certificate in the user's or machine's store: OV or EV; or a hardware token), with an RFC 3161
    timestamp, verifies it and only then writes SHA256.txt (the hash of the SIGNED file). Azure Trusted
    Signing is the other route: replace the signtool call below with `signtool sign /dlib
    Azure.CodeSigning.Dlib.dll /dmdf metadata.json ...`. No certificate, key or password is kept in this
    repository or read from a file here.

.EXAMPLE
  .\BUILD_LAUNCHER.ps1                                      # unsigned, to C:\vbuild
  .\BUILD_LAUNCHER.ps1 -Sign -CertThumbprint <40 hex>       # signed
#>
param(
    [string]$Work = 'C:\vbuild',
    [string]$Out,
    [switch]$Sign,
    [string]$CertThumbprint,
    [string]$TimestampUrl = 'http://timestamp.digicert.com'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if (Get-Process -Name 'victory-amd' -ErrorAction SilentlyContinue) { throw 'victory-amd.exe is open: close the game before compiling.' }
$root = (& git -C $PSScriptRoot rev-parse --show-toplevel).Trim()
if ($LASTEXITCODE -ne 0) { throw 'Not inside the git repository.' }
if (& git -C $root status --porcelain -- launcher) { throw 'The launcher folder has uncommitted changes: commit first (the build is of the commit).' }
$commit = (& git -C $root rev-parse HEAD).Trim()
$version = ((Get-Content -Raw (Join-Path $root 'launcher/src-tauri/Cargo.toml')) | Select-String '(?m)^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
if (-not $Out) { $Out = Join-Path $Work "out-$version" }
$src = Join-Path $Work "src-$version"
if (Test-Path $src) { Remove-Item -Recurse -Force $src }
New-Item -ItemType Directory -Force $src, $Out | Out-Null

$zip = Join-Path $Work "src-$version.zip"
& git -C $root archive --format=zip -o $zip $commit
Expand-Archive -LiteralPath $zip -DestinationPath $src
Remove-Item $zip

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path ([Environment]::GetFolderPath('UserProfile')) '.cargo' }
$rustHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path ([Environment]::GetFolderPath('UserProfile')) '.rustup' }
$flags = @("--remap-path-prefix=$src=/source/victory-bogdy", "--remap-path-prefix=$cargoHome=/cargo", "--remap-path-prefix=$rustHome=/rustup")
$prev = @($env:CARGO_TARGET_DIR, $env:CARGO_ENCODED_RUSTFLAGS, $env:RUSTFLAGS)
Push-Location (Join-Path $src 'launcher/src-tauri')
try {
    $env:CARGO_TARGET_DIR = Join-Path $Work "target-$version"
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
    $env:RUSTFLAGS = $null
    & cargo build --release --locked 2>&1 | Tee-Object -FilePath (Join-Path $Out 'build.log')
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed; see build.log.' }
    $exe = Join-Path $Out 'VIctory-Bogdy-Launcher.exe'
    Copy-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR 'release/victory-bogdy-launcher.exe') -Destination $exe -Force
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR, $env:CARGO_ENCODED_RUSTFLAGS, $env:RUSTFLAGS = $prev
}

# No personal path or name in the program (ASCII and UTF-16), before and after signing.
function Test-NoPersonalData([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes($Path)
    $ascii = [Text.Encoding]::ASCII.GetString($bytes)
    $utf16 = [Text.Encoding]::Unicode.GetString($bytes)
    $profile = [Environment]::GetFolderPath('UserProfile')
    # The user and machine names are looked for as path parts only: a bare "admin" is inside "Administrator", which libraries print.
    $needles = @('C:\Users', 'C:\GTA 6', $profile) + @([Environment]::UserName, [Environment]::MachineName | Where-Object { $_ } | ForEach-Object { "\$_\", "/$_/" })
    $bad = @()
    foreach ($n in $needles | Where-Object { $_ -and $_.Length -ge 4 }) {
        if ($ascii.IndexOf($n, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or $utf16.IndexOf($n, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $bad += $n }
    }
    if ($bad) { throw "The program holds personal data: $($bad -join ', ')" }
}
Test-NoPersonalData $exe

if ($Sign) {
    if (-not $CertThumbprint) { throw '-Sign needs -CertThumbprint (a code-signing certificate in the Windows store).' }
    $signtool = (Get-Command signtool.exe -ErrorAction SilentlyContinue).Source
    if (-not $signtool) { throw 'signtool.exe (Windows SDK) not found.' }
    & $signtool sign /fd SHA256 /sha1 $CertThumbprint /tr $TimestampUrl /td SHA256 /d 'VIctory Bogdy Launcher' $exe
    if ($LASTEXITCODE -ne 0) { throw 'signtool sign failed.' }
    & $signtool verify /pa /v $exe
    if ($LASTEXITCODE -ne 0) { throw 'signtool verify failed.' }
    Test-NoPersonalData $exe
} else {
    Write-Warning 'Unsigned build: Chrome and SmartScreen may flag a new download. See LAUNCHER-20.md (signing).'
}

$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $Out 'SHA256.txt'), "$hash  VIctory-Bogdy-Launcher.exe`n", [Text.UTF8Encoding]::new($false))
$size = (Get-Item $exe).Length
Write-Host "Launcher $version from commit $commit"
Write-Host "  $exe"
Write-Host "  SHA-256 $hash, $size bytes, signed: $([bool]$Sign)"
