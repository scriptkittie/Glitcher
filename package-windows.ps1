param(
    [string]$OutputDirectory = "dist"
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$nativeManifest = Join-Path $repoRoot "native\Cargo.toml"
$outputPath = Join-Path $repoRoot $OutputDirectory

& cargo build --locked --release --manifest-path $nativeManifest
if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed with exit code $LASTEXITCODE" }
$metadataJson = & cargo metadata --no-deps --format-version 1 --manifest-path $nativeManifest
if ($LASTEXITCODE -ne 0) { throw "Cargo metadata failed with exit code $LASTEXITCODE" }
$metadata = $metadataJson | ConvertFrom-Json
$binary = Join-Path $metadata.target_directory "release\glitcher.exe"
if (-not (Test-Path -LiteralPath $binary)) {
    throw "Release executable not found: $binary"
}

New-Item -ItemType Directory -Force -Path $outputPath | Out-Null
$archive = Join-Path $outputPath "Glitcher-windows-x64.zip"
$readme = Join-Path $repoRoot "README.MD"
$license = Join-Path $repoRoot "LICENSE"
Compress-Archive -Path $binary, $readme, $license -DestinationPath $archive -Force
Write-Output "Packaged executable: $archive"
