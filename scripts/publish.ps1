# Uploads a built release to the public releases repo. Two steps, on purpose:
#
#   1) Draft (default): upload installer, update copy and latest.json as a DRAFT release.
#      Nobody sees a draft: the website, the download link and auto-update keep the old version.
#        powershell -ExecutionPolicy Bypass -File scripts\publish.ps1 -Version 1.1.1
#
#   2) Publish: only after the owner has tested the installer and said "publish".
#      Repeat the version in -ConfirmVersion so a typo or a stray command can't publish.
#        powershell -ExecutionPolicy Bypass -File scripts\publish.ps1 -Version 1.1.1 -Publish -ConfirmVersion 1.1.1
#
# From that moment every LacakNet install sees the update (banner on next start / within 6 hours).
# Needs: GitHub CLI (gh) logged in, files from scripts\release.ps1 in dist\release\v<version>.
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [switch]$Publish,
    [string]$ConfirmVersion = ""
)
$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$repo = "williamjohan/lacaknet"
$tag = "v$Version"
$dir = "$root\dist\release\$tag"
$files = @("LacakNet_${Version}_x64-setup.exe", "LacakNet_${Version}_x64-update.exe", "latest.json") | ForEach-Object { "$dir\$_" }

foreach ($f in $files) { if (-not (Test-Path $f)) { throw "File tidak ada: $f (jalankan scripts\release.ps1 dulu)" } }
$latest = Get-Content "$dir\latest.json" -Raw | ConvertFrom-Json
if ($latest.version -ne $Version) { throw "latest.json berisi versi $($latest.version), bukan $Version" }

# Release notes: the matching section of CHANGELOG.md in this repo, plus the installer hash.
$changelog = Join-Path $root "CHANGELOG.md"
$notes = ""
if (Test-Path $changelog) {
    $text = [IO.File]::ReadAllText($changelog)
    $m = [regex]::Match($text, "(?ms)^## $([regex]::Escape($tag))\s*\r?\n(.*?)(?=^## |\z)")
    if ($m.Success) { $notes = $m.Groups[1].Value.Trim() }
}
if (-not $notes) { Write-Warning "Bagian '## $tag' belum ada di CHANGELOG.md; catatan rilis kosong." }
$hash = (Get-FileHash $files[0] -Algorithm SHA256).Hash.ToLower()
$notesFile = [IO.Path]::GetTempFileName()
[IO.File]::WriteAllText($notesFile, "$notes`n`nSHA-256 ``LacakNet_${Version}_x64-setup.exe``: ``$hash```n", (New-Object System.Text.UTF8Encoding($false)))

# "release not found" arrives on stderr; PowerShell 5.1 would turn it into a terminating error.
$ErrorActionPreference = "Continue"
gh release view $tag --repo $repo --json isDraft 2>$null | Out-Null
$exists = ($LASTEXITCODE -eq 0)
$ErrorActionPreference = "Stop"

if (-not $Publish) {
    if ($exists) {
        gh release upload $tag @files --repo $repo --clobber
        gh release edit $tag --repo $repo --notes-file $notesFile
    } else {
        gh release create $tag @files --repo $repo --draft --title "LacakNet $tag" --notes-file $notesFile
    }
    if ($LASTEXITCODE -ne 0) { throw "Upload gagal" }
    Remove-Item $notesFile
    Write-Host ""
    Write-Host "DRAFT $tag siap (belum terlihat publik). SHA-256: $hash"
    Write-Host "Setelah diuji dan owner bilang publish:"
    Write-Host "  powershell -ExecutionPolicy Bypass -File scripts\publish.ps1 -Version $Version -Publish -ConfirmVersion $Version"
    exit 0
}

if ($ConfirmVersion -ne $Version) { throw "Publish dibatalkan: -ConfirmVersion harus sama dengan -Version ($Version)." }
if (-not $exists) { throw "Belum ada draft $tag. Jalankan dulu tanpa -Publish." }
gh release edit $tag --repo $repo --draft=false --latest --notes-file $notesFile
if ($LASTEXITCODE -ne 0) { throw "Publish gagal" }
Remove-Item $notesFile
Write-Host ""
Write-Host "$tag DIPUBLIKASIKAN. Pengguna menerima update saat LacakNet dibuka berikutnya."
Write-Host "Cek: https://github.com/$repo/releases/latest/download/latest.json"
