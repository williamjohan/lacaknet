# Builds a signed release and the files to upload to the public releases repo.
#   powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Version 1.0.1 -Notes "Apa yang baru"
# -Version bumps tauri.conf.json, Cargo.toml and package.json together
# (leave it out to rebuild the current version).
# Output: dist\release\v<versi>\  (installer, update copy, latest.json, SHA256.txt)
# The updater downloads a separate *_update.exe (same bytes, same signature) so the
# installer's download count on GitHub only counts real downloads, not auto-updates.
param([string]$Version = "", [string]$Notes = "")
$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$utf8 = New-Object System.Text.UTF8Encoding($false)

if ($Version) {
    if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Versi harus berformat X.Y.Z, mis. 1.0.1" }
    $edits = @(
        @{ File = "$root\src-tauri\tauri.conf.json"; Pattern = '("version"\s*:\s*")[^"]+(")' },
        @{ File = "$root\package.json";              Pattern = '("version"\s*:\s*")[^"]+(")' },
        @{ File = "$root\src-tauri\Cargo.toml";      Pattern = '(?m)(^version\s*=\s*")[^"]+(")' }
    )
    foreach ($e in $edits) {
        $text = [IO.File]::ReadAllText($e.File)
        $re = New-Object System.Text.RegularExpressions.Regex($e.Pattern)
        [IO.File]::WriteAllText($e.File, $re.Replace($text, ('${1}' + $Version + '${2}'), 1), $utf8)
    }
    Write-Host "Versi dinaikkan ke $Version (tauri.conf.json, Cargo.toml, package.json)"
}

$keyPath = Join-Path $env:USERPROFILE ".tauri\lacaknet.key"
if (-not (Test-Path $keyPath)) { throw "Kunci tanda tangan update tidak ditemukan: $keyPath" }
$env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $keyPath -Raw).Trim()
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""

$ver = (Get-Content "$root\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$repo = "williamjohan/lacaknet"
$name = "LacakNet_${ver}_x64-setup.exe"
$updateName = "LacakNet_${ver}_x64-update.exe"

Push-Location $root
try {
    npx tauri build --config src-tauri/tauri.release.json
    if ($LASTEXITCODE -ne 0) { throw "Build gagal" }
} finally {
    Pop-Location
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
}

$bundle = "$root\src-tauri\target\release\bundle\nsis"
$out = "$root\dist\release\v$ver"
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$bundle\$name" $out -Force
Copy-Item "$bundle\$name" "$out\$updateName" -Force
$sig = (Get-Content "$bundle\$name.sig" -Raw).Trim()

$latest = [ordered]@{
    version   = $ver
    notes     = $Notes
    pub_date  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    platforms = [ordered]@{
        "windows-x86_64" = [ordered]@{
            signature = $sig
            url       = "https://github.com/$repo/releases/download/v$ver/$updateName"
        }
    }
}
[IO.File]::WriteAllText("$out\latest.json", ($latest | ConvertTo-Json -Depth 5), $utf8)
$hash = (Get-FileHash "$out\$name" -Algorithm SHA256).Hash.ToLower()
[IO.File]::WriteAllText("$out\SHA256.txt", "$hash  $name`n", $utf8)

Write-Host ""
Write-Host "Rilis v$ver siap di $out"
Write-Host "SHA-256: $hash"
Write-Host "Upload $name, $updateName, dan latest.json ke rilis tag v$ver di github.com/$repo"
if ($Version) { Write-Host "Jangan lupa commit kenaikan versi: git commit -am `"Release v$ver`"" }
