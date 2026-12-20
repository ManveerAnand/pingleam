# Windows PowerShell 5.1. Run .\release.ps1 0.1.1 "Release notes" -DryRun first.
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position=0)][string] $Version,
    [Parameter(Mandatory, Position=1)][string] $Notes,
    [switch] $Yes,
    [switch] $DryRun
)
$ErrorActionPreference = 'Stop'
$utf8 = [Text.UTF8Encoding]::new($false, $true)
. "$PSScriptRoot\packaging\msix\version.ps1"

function Invoke-ReleaseGit {
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        git --no-optional-locks @args
    } finally {
        $ErrorActionPreference = $previous
    }
    if ($LASTEXITCODE) { throw "git $($args[0]) failed (exit $LASTEXITCODE)" }
}

function Invoke-ReleaseCargo {
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        cargo @args
    } finally {
        $ErrorActionPreference = $previous
    }
    if ($LASTEXITCODE) { throw "cargo $($args[0]) failed (exit $LASTEXITCODE)" }
}

function Assert-ReleaseTree {
    if ((Invoke-ReleaseGit branch --show-current) -cne 'main') { throw 'Release from main only.' }
    if (Invoke-ReleaseGit status --porcelain --untracked-files=all) { throw 'Start with a clean working tree.' }
    if (Invoke-ReleaseGit tag --list $tag) { throw "$tag already exists locally." }
}

function Set-ReleaseField([string] $Text, [string] $Pattern, [string] $Old, [string] $New) {
    $hits = [regex]::Matches($Text, $Pattern)
    if ($hits.Count -ne 1 -or $hits[0].Groups[1].Value -cne $Old) {
        throw "Missing, ambiguous or inconsistent release field. Expected $Old."
    }
    $field = $hits[0].Groups[1]
    return $Text.Remove($field.Index, $field.Length).Insert($field.Index, $New)
}

$packageVersion = Get-MsixPackageVersion $Version
$tag = "v$Version"
$Notes = $Notes.Trim()
if (!$Notes) { throw 'Provide non-empty release notes.' }
Push-Location -LiteralPath $PSScriptRoot
try {
    Assert-ReleaseTree
    $head = Invoke-ReleaseGit rev-parse HEAD
    if (Invoke-ReleaseGit ls-remote --refs origin "refs/tags/$tag") { throw "$tag already exists on origin." }

    $files = @('src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/tauri.conf.json','CHANGELOG.md')
    $old = @{}
    $new = @{}
    foreach ($file in $files) {
        $old[$file] = [IO.File]::ReadAllText("$PSScriptRoot/$file", $utf8)
    }
    $current = ($old[$files[2]] | ConvertFrom-Json).version
    if ([version]$Version -le [version]$current) { throw "Choose a version newer than $current." }
    $new[$files[0]] = Set-ReleaseField $old[$files[0]] '(?m)^version = "([^"]+)"' $current $Version
    # Only change the workspace package. The locked checks below validate the graph.
    $new[$files[1]] = Set-ReleaseField $old[$files[1]] '(?m)^name = "pingleam"\r?\nversion = "([^"]+)"' $current $Version
    $new[$files[2]] = Set-ReleaseField $old[$files[2]] '(?m)^  "version": "([^"]+)"' $current $Version
    $log = $old[$files[3]]
    $nl = if ($log.Contains("`r`n")) { "`r`n" } else { "`n" }
    $date = Get-Date -Format 'yyyy-MM-dd'
    $heading = '## [Unreleased]'
    $url = 'https://github.com/ManveerAnand/pingleam'
    $link = "[Unreleased]: $url/compare/v${current}...HEAD"
    if (!$log.Contains($heading) -or !$log.Contains($link) -or $log.Contains("## [$Version]")) {
        throw 'Check the changelog headings and comparison link.'
    }
    $log = $log.Replace($link, "[Unreleased]: $url/compare/${tag}...HEAD$nl[$Version]: $url/releases/tag/$tag")
    $new[$files[3]] = $log.Replace($heading, "$heading$nl$nl## [$Version] - $date$nl$nl$Notes")

    Write-Host "PinGleam $current -> $Version  |  MSIX $packageVersion  |  $date"
    Write-Host "Notes: $Notes"
    Write-Host "Files: $($files -join ', ')"
    Write-Host "Run format, Clippy and locked tests, commit 'Release $tag', tag $tag and push main and $tag atomically to origin."
    if ($DryRun) { Write-Host 'Dry run. Nothing changed.'; return }
    if (!$Yes -and (Read-Host 'Proceed with this release and push? [y/N]') -notmatch '^(y|yes)$') {
        Write-Host 'Cancelled. Nothing changed.'
        return
    }
    Assert-ReleaseTree
    if ((Invoke-ReleaseGit rev-parse HEAD) -ne $head) { throw 'HEAD changed during confirmation.' }
    try {
        foreach ($file in $files) {
            [IO.File]::WriteAllText("$PSScriptRoot/$file", $new[$file], $utf8)
        }
        Push-Location -LiteralPath src-tauri
        try {
            Invoke-ReleaseCargo fmt --check
            Invoke-ReleaseCargo clippy --locked --all-targets '--' -D warnings  # quoted: PowerShell eats a bare -- when calling a function
            Invoke-ReleaseCargo test --locked
        } finally { Pop-Location }
        if ((Invoke-ReleaseGit rev-parse HEAD) -ne $head -or (Invoke-ReleaseGit branch --show-current) -cne 'main') {
            throw 'Branch or HEAD changed during checks.'
        }
        foreach ($file in $files) {
            if ([IO.File]::ReadAllText("$PSScriptRoot/$file", $utf8) -cne $new[$file]) { throw "$file changed during checks." }
        }
        Invoke-ReleaseGit commit --only -m "Release $tag" -- @files
    } catch {
        # Leave any concurrent edits alone. Never reset the user's index or branch.
        if ((Invoke-ReleaseGit rev-parse HEAD) -eq $head) {
            foreach ($file in $files) {
                $path = "$PSScriptRoot/$file"
                if ([IO.File]::Exists($path) -and [IO.File]::ReadAllText($path, $utf8) -ceq $new[$file]) {
                    [IO.File]::WriteAllText($path, $old[$file], $utf8)
                }
            }
        }
        throw
    }
    Invoke-ReleaseGit tag -a $tag -m "PinGleam $Version"
    Invoke-ReleaseGit push --atomic --no-follow-tags origin refs/heads/main "refs/tags/$tag"
} finally {
    Pop-Location
}
