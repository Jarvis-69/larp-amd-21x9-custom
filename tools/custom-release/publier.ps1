<#
.SYNOPSIS
Publie une version du fork sans passer par le site de GitHub.

.DESCRIPTION
1. Vérifie le dépôt : branche main pour une test, stable pour une stable, portwatch pour une
   version du PortWatch Lab (le code de la stable avec les réglages du Lab) ; rien en attente de
   commit ; notes de la version dans tools/custom-release/notes/.
2. Prend l'étiquette suivante : amd-<base>-test.N (les custom.N comptent comme des tests),
   amd-<base>-stable.N ou amd-<base>-portwatch.N.
3. Pose l'étiquette, puis pousse la branche et l'étiquette sur origin.
4. Attend que GitHub Actions (workflow Release) compile et publie la release, puis donne son
   adresse et son ZIP.
Le push passe par le gestionnaire d'identifiants de Git (Git Credential Manager). Sans -Interactif,
rien n'est demandé : sans identifiants enregistrés, le push échoue tout de suite. Avec -Interactif,
Git Credential Manager peut ouvrir sa fenêtre de connexion à GitHub (une fois par PC).

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\custom-release\publier.ps1 -Canal test
#>
param(
    [Parameter(Mandatory = $true)] [ValidateSet('test', 'stable', 'portwatch')] [string]$Canal,
    # La version de larp-amd sous le fork.
    [string]$Base = 'amd-4.6.1',
    # Numéro imposé ; par défaut, le suivant.
    [int]$Numero = 0,
    [switch]$Interactif,
    [switch]$SansAttente,
    [int]$AttenteMinutes = 120
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path

$git = (Get-Command git -ErrorAction SilentlyContinue).Source
if (-not $git) {
    $git = Get-ChildItem "$env:LOCALAPPDATA\GitHubDesktop\app-*\resources\app\git\cmd\git.exe" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (-not $git) { throw 'git introuvable' }

# git écrit sa progression sur stderr : sous Windows PowerShell, ces lignes ne doivent pas arrêter le script.
function Invoke-Git {
    $old = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { $result = & $git -C $root @args } finally { $ErrorActionPreference = $old }
    if ($LASTEXITCODE -ne 0) { throw "git $($args -join ' ') : code $LASTEXITCODE" }
    $result
}

function Get-GitHub([string]$Path) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $sep = if ($Path.Contains('?')) { '&' } else { '?' }
    $uri = "https://api.github.com/repos/$script:owner/$script:repo$Path${sep}t=$([DateTime]::UtcNow.Ticks)"
    $headers = @{ 'User-Agent' = 'larp-fork-release'; 'Accept' = 'application/vnd.github+json' }
    $response = Invoke-WebRequest -UseBasicParsing -Headers $headers -Uri $uri
    [Text.Encoding]::UTF8.GetString($response.RawContentStream.ToArray()) | ConvertFrom-Json
}

# 1. Le dépôt.
$branch = switch ($Canal) { 'test' { 'main' } 'stable' { 'stable' } 'portwatch' { 'portwatch' } }
$current = "$(Invoke-Git rev-parse --abbrev-ref HEAD)".Trim()
if ($current -ne $branch) { throw "Une version $Canal se publie depuis $branch ; le dépôt est sur $current." }
if (Invoke-Git status --porcelain) { throw 'Des changements ne sont pas commités.' }
$url = "$(Invoke-Git remote get-url origin)".Trim()
if ($url -notmatch 'github\.com[:/]([^/]+)/([^/]+?)(\.git)?/?$') { throw "origin n'est pas un dépôt GitHub : $url" }
$script:owner = $Matches[1]
$script:repo = $Matches[2]

# 2. L'étiquette.
$remoteTags = @(Invoke-Git ls-remote --tags origin | ForEach-Object { (($_ -split "`t")[1] -replace '^refs/tags/', '') -replace '\^\{\}$', '' })
$localTags = @(Invoke-Git tag -l "$Base-*")
$kinds = switch ($Canal) { 'test' { '(test|custom)' } default { $Canal } }
$pattern = '^' + [regex]::Escape($Base) + "-$kinds\.(?<n>[0-9]+)$"
$numbers = @($remoteTags + $localTags | ForEach-Object { if ($_ -match $pattern) { [int]$Matches['n'] } })
$n = if ($Numero -gt 0) { $Numero } else { [int]($numbers | Measure-Object -Maximum).Maximum + 1 }
$tag = "$Base-$Canal.$n"
if ($remoteTags -contains $tag) { throw "L'étiquette $tag est déjà sur GitHub." }

$notesFile = Join-Path $PSScriptRoot "notes\$tag.md"
if (-not (Test-Path $notesFile)) { throw "Notes manquantes : écrivez et commitez tools/custom-release/notes/$tag.md" }
$title = ([IO.File]::ReadAllLines($notesFile, [Text.Encoding]::UTF8)[0] -replace '^#\s*', '').Trim()
"Version : $tag ($title)"

# 3. L'étiquette et le push.
$head = "$(Invoke-Git rev-parse HEAD)".Trim()
if ($localTags -contains $tag) {
    $at = "$(Invoke-Git rev-parse "$tag^{commit}")".Trim()
    if ($at -ne $head) { throw "L'étiquette locale $tag n'est pas sur HEAD : supprimez-la (git tag -d $tag)." }
} else {
    $message = Join-Path $env:TEMP "larp-tag-$tag.txt"
    [IO.File]::WriteAllText($message, "$title`n", (New-Object Text.UTF8Encoding $false))
    Invoke-Git tag -a $tag -F $message | Out-Null
    Remove-Item $message
}
if ($Interactif) {
    # Rouvre la connexion même si l'environnement hérité la coupait.
    foreach ($v in 'GCM_INTERACTIVE', 'GCM_GUI_PROMPT', 'GIT_TERMINAL_PROMPT') {
        if (Test-Path "Env:$v") { Remove-Item "Env:$v" }
    }
} else {
    $env:GCM_INTERACTIVE = 'never'
    $env:GIT_TERMINAL_PROMPT = '0'
}
$old = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
try { & $git -C $root push --porcelain origin $branch "refs/tags/$tag" } finally { $ErrorActionPreference = $old }
if ($LASTEXITCODE -ne 0) {
    Invoke-Git tag -d $tag | Out-Null
    throw 'Le push a échoué. Si Git n''a pas encore d''identifiants pour GitHub sur ce PC, relancez avec -Interactif : Git Credential Manager ouvre alors sa fenêtre de connexion.'
}
"Poussé : $branch et $tag"
if ($SansAttente) { return }

# 4. Le build sur GitHub, puis la release.
$deadline = (Get-Date).AddMinutes($AttenteMinutes)
$noRunUntil = (Get-Date).AddMinutes(6)
$run = $null
while (-not $run) {
    Start-Sleep -Seconds 30
    try {
        $runs = Get-GitHub '/actions/runs?event=push&per_page=20'
        $run = @($runs.workflow_runs | Where-Object { $_.head_branch -eq $tag }) | Select-Object -First 1
    } catch { Write-Warning "API GitHub : $($_.Exception.Message)" }
    if (-not $run -and (Get-Date) -gt $noRunUntil) {
        throw "Aucun build lancé pour $tag au bout de 6 minutes. Les Actions sont-elles activées ? https://github.com/$owner/$repo/actions"
    }
}
"Build : $($run.html_url)"
while ($run.status -ne 'completed') {
    if ((Get-Date) -gt $deadline) { throw "Build toujours en cours après $AttenteMinutes minutes : $($run.html_url)" }
    Start-Sleep -Seconds 120
    try { $run = Get-GitHub "/actions/runs/$($run.id)" } catch { Write-Warning "API GitHub : $($_.Exception.Message)" }
}
if ($run.conclusion -ne 'success') { throw "Build en échec ($($run.conclusion)) : $($run.html_url)" }
$release = Get-GitHub "/releases/tags/$tag"
"Release : $($release.html_url)"
foreach ($asset in $release.assets) {
    '{0} : {1:N1} Mo, {2}' -f $asset.name, ($asset.size / 1MB), $asset.digest
}
