<#
.SYNOPSIS
Fait le ZIP d'une release du fork larp-amd-rx6000-21x9-custom.

.DESCRIPTION
Le ZIP se copie par-dessus un dossier larp-amd 4.6.1. Il contient :
- bin/larp.exe et bin/shader-replace/, la sortie de `cargo build --release -p larp` ;
- bin/launch.ps1, options.ini et data/7952987A/settings.ini, les fichiers de réglages du dépôt ;
- README-rx6000-21x9-custom.txt, fait à partir du modèle du même nom dans tools/custom-release/
  ({VERSION} remplacé). Le README.txt de larp-amd, à la racine du dossier, n'est pas écrasé.

Compilez d'abord avec le nom de la release, pour que le panneau F9 et zip-logs le donnent :
    $env:LARP_RELEASE_VERSION = 'amd-4.6.1-custom.2'
    cargo build --release -p larp
Le script refuse un larp.exe qui ne porte pas ce nom.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\custom-release\make-zip.ps1 -Version amd-4.6.1-custom.2
#>
param(
    [Parameter(Mandatory = $true)] [string]$Version,
    # Dossier du ZIP ; target\custom-release du dépôt par défaut.
    [string]$Out
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem

$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
if (-not $Out) { $Out = Join-Path $root 'target\custom-release' }
New-Item -ItemType Directory -Force $Out | Out-Null

$exe = Join-Path $root 'target\release\larp.exe'
$shaders = Join-Path $root 'target\shader-replace'
foreach ($p in $exe, $shaders) {
    if (-not (Test-Path $p)) { throw "Introuvable : $p. Compilez d'abord : cargo build --release -p larp" }
}
$exeText = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
if (-not $exeText.Contains($Version)) {
    throw "larp.exe ne porte pas la version $Version : recompilez avec LARP_RELEASE_VERSION=$Version"
}

# Nom dans le ZIP (barres obliques, comme le veut le format) -> fichier sur le disque.
$files = [ordered]@{
    'bin/larp.exe'               = $exe
    'bin/launch.ps1'             = Join-Path $root 'bin\launch.ps1'
    'options.ini'                = Join-Path $root 'options.ini'
    'data/7952987A/settings.ini' = Join-Path $root 'data\7952987A\settings.ini'
}
Get-ChildItem $shaders -File | Sort-Object Name | ForEach-Object {
    $files["bin/shader-replace/$($_.Name)"] = $_.FullName
}
$readmeName = 'README-rx6000-21x9-custom.txt'
$readme = [IO.File]::ReadAllText((Join-Path $PSScriptRoot $readmeName), [Text.Encoding]::UTF8)
$readme = ($readme -replace '\{VERSION\}', $Version) -replace "`r?`n", "`r`n"

$zipPath = Join-Path $Out "larp-amd-rx6000-21x9-custom-$Version.zip"
if (Test-Path $zipPath) { Remove-Item $zipPath -Confirm:$false }
$zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    $entry = $zip.CreateEntry($readmeName, [System.IO.Compression.CompressionLevel]::Optimal)
    $writer = New-Object IO.StreamWriter($entry.Open(), (New-Object Text.UTF8Encoding $false))
    try { $writer.Write($readme) } finally { $writer.Dispose() }
    foreach ($f in $files.GetEnumerator()) {
        if (-not (Test-Path $f.Value)) { throw "Introuvable : $($f.Value)" }
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $f.Value, $f.Key, [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally {
    $zip.Dispose()
}

$count = $files.Count + 1
$shaderCount = @($files.Keys | Where-Object { $_ -like 'bin/shader-replace/*' }).Count
$hash = (Get-FileHash $zipPath -Algorithm SHA256).Hash
"ZIP : $zipPath"
"{0} fichiers dont {1} shaders, {2:N1} Mo, SHA-256 {3}" -f $count, $shaderCount, ((Get-Item $zipPath).Length / 1MB), $hash
