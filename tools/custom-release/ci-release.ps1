<#
.SYNOPSIS
Fait le ZIP et publie la release d'une étiquette du fork. Lancé par .github/workflows/release.yml.

.DESCRIPTION
À lancer après `cargo build --release -p larp`, compilé avec LARP_RELEASE_VERSION = l'étiquette :
1. le ZIP, par make-zip.ps1, dans target\custom-release\ ;
2. les notes : tools/custom-release/notes/<étiquette>.md, dont la première ligne (« # Titre ») donne
   le titre de la release, puis la section des réglages visuels du README (entre
   <!-- reglages:debut --> et <!-- reglages:fin -->), puis l'empreinte SHA-256 du ZIP ;
3. la release, par gh : en pré-version pour une test (amd-...-test.N) ou une version du PortWatch Lab
   (amd-...-portwatch.N), comme dernière version pour une stable (amd-...-stable.N). Si elle existe
   déjà, son ZIP, son titre et ses notes sont remplacés.
Avec -DryRun, le ZIP et les notes (notes.md) sont faits, rien n'est publié.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\custom-release\ci-release.ps1 -Tag amd-4.6.1-test.2 -DryRun
#>
param(
    [Parameter(Mandatory = $true)] [string]$Tag,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
# Un code de sortie non nul de gh est lu dans $LASTEXITCODE, il n'arrête pas le script.
$PSNativeCommandUseErrorActionPreference = $false
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$utf8 = New-Object Text.UTF8Encoding $false

if ($Tag -notmatch '^amd-([0-9][0-9.]*)-(test|custom|stable|portwatch)\.[0-9]+$') {
    throw "Étiquette inattendue : $Tag (attendu : amd-<version>-test.N, amd-<version>-stable.N ou amd-<version>-portwatch.N)"
}
$base = $Matches[1]
$kind = $Matches[2]
$stable = $kind -eq 'stable'
$out = Join-Path $root 'target\custom-release'

# 1. Le ZIP. make-zip.ps1 refuse un larp.exe qui ne porte pas l'étiquette.
& (Join-Path $PSScriptRoot 'make-zip.ps1') -Version $Tag -Out $out
$zip = Join-Path $out "larp-amd-rx6000-21x9-custom-$Tag.zip"
if (-not (Test-Path $zip)) { throw "ZIP introuvable : $zip" }
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()

# 2. Les notes.
$notesFile = Join-Path $PSScriptRoot "notes\$Tag.md"
if (-not (Test-Path $notesFile)) { throw "Notes introuvables : tools/custom-release/notes/$Tag.md" }
$lines = [IO.File]::ReadAllLines($notesFile, [Text.Encoding]::UTF8)
if ($lines.Count -lt 2 -or $lines[0] -notmatch '^#\s+(\S.*)$') {
    throw "La première ligne de $notesFile doit être le titre de la release : # Titre"
}
$title = $Matches[1].Trim()
$body = (($lines | Select-Object -Skip 1) -join "`n").Trim()

$readme = [IO.File]::ReadAllText((Join-Path $root 'README.md'), [Text.Encoding]::UTF8) -replace "`r`n", "`n"
$section = [regex]::Match($readme, '(?s)<!-- reglages:debut -->\s*(.*?)\s*<!-- reglages:fin -->')
if (-not $section.Success) { throw 'README.md : section des réglages visuels introuvable (<!-- reglages:debut --> ... <!-- reglages:fin -->)' }

if ($env:GITHUB_SHA) {
    $origin = "$env:GITHUB_SERVER_URL/$env:GITHUB_REPOSITORY"
    $built = "Built by [GitHub Actions]($origin/actions/runs/$env:GITHUB_RUN_ID) from commit [$($env:GITHUB_SHA.Substring(0, 7))]($origin/commit/$env:GITHUB_SHA)."
} else {
    $built = 'Built on a PC, outside GitHub Actions.'
}
$notes = @(
    $body
    ''
    "### Visual settings: differences from larp-amd $base"
    ''
    $section.Groups[1].Value.Trim()
    ''
    '---'
    ''
    "``$(Split-Path $zip -Leaf)``: SHA-256 ``$hash``. $built"
) -join "`n"
if ($notes.Length -gt 120000) { throw "Notes trop longues pour GitHub : $($notes.Length) caractères" }
$notesOut = Join-Path $out 'notes.md'
[IO.File]::WriteAllText($notesOut, $notes + "`n", $utf8)
"Titre : $title"
"Notes : $notesOut ($($notes.Length) caractères)"
'Type : ' + $(if ($stable) { 'stable, publiée comme dernière version' } else { "$kind, publiée en pré-version" })
if ($DryRun) {
    'DryRun : rien de publié.'
    return
}

# 3. La release.
$latest = if ($stable) { '--latest' } else { '--latest=false' }
$pre = if ($stable) { '--prerelease=false' } else { '--prerelease' }
gh release view $Tag --json tagName *> $null
if ($LASTEXITCODE -ne 0) {
    gh release create $Tag $zip --verify-tag --title $title --notes-file $notesOut $pre $latest
    if ($LASTEXITCODE -ne 0) { throw "gh release create : code $LASTEXITCODE" }
} else {
    gh release upload $Tag $zip --clobber
    if ($LASTEXITCODE -ne 0) { throw "gh release upload : code $LASTEXITCODE" }
    gh release edit $Tag --title $title --notes-file $notesOut $pre $latest
    if ($LASTEXITCODE -ne 0) { throw "gh release edit : code $LASTEXITCODE" }
}
gh release view $Tag --json url --jq .url
