$ErrorActionPreference = "Stop"
$projectRoot = Split-Path -Parent $PSScriptRoot
$safeDirectory = $projectRoot.Replace('\', '/')

function Invoke-RepoGit {
    & git -c "safe.directory=$safeDirectory" -C $projectRoot @args
    if ($LASTEXITCODE -ne 0) {
        throw "Git command '$($args[0])' failed (exit $LASTEXITCODE)."
    }
}

$branch = Invoke-RepoGit branch --show-current
if ($branch -ne "main") {
    throw "Run publish.cmd from the main branch. Current branch: '$branch'."
}

Invoke-RepoGit fetch origin refs/heads/main
$remoteHead = Invoke-RepoGit rev-parse FETCH_HEAD
& git -c "safe.directory=$safeDirectory" -C $projectRoot merge-base --is-ancestor $remoteHead HEAD
if ($LASTEXITCODE -eq 1) {
    throw "origin/main has changes missing locally. Sync main before publishing."
}
if ($LASTEXITCODE -ne 0) {
    throw "Could not check the relationship between local and remote main."
}

$trackedChanges = @(Invoke-RepoGit status --porcelain --untracked-files=no)
$newFiles = @(Invoke-RepoGit ls-files --others --exclude-standard)
if ($newFiles.Count -gt 0) {
    Write-Host "Untracked files are excluded unless you stage them with git add:"
    $newFiles | ForEach-Object { Write-Host "  $_" }
}
if ($trackedChanges.Count -gt 0) {
    Invoke-RepoGit status --short --untracked-files=no
    $message = (Read-Host "Commit message (blank cancels)").Trim()
    if (-not $message) {
        Write-Host "Publishing cancelled."
        exit 0
    }
    Invoke-RepoGit add -u -- .
    Invoke-RepoGit diff --cached --check
    Invoke-RepoGit commit -m $message
}

if ((Invoke-RepoGit rev-parse HEAD) -eq $remoteHead) {
    Write-Host "No commits to publish."
    exit 0
}
Invoke-RepoGit push origin HEAD:refs/heads/main
Write-Host "Pushed to main. GitHub Actions will publish the demo."
