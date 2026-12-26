# The one command that says whether a change is good: clippy (warnings are errors) and tests of both Cargo projects.
#   check.ps1              everything
#   check.ps1 -p topbar    only one workspace package
param([Alias('p')][string]$Package)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
# the installer embeds the plugin exes (build.rs), so it cannot compile with an empty payload\
if (-not $Package -and -not (Test-Path "$root\payload\*.exe")) { & "$PSScriptRoot\build-plugins.ps1"; if ($LASTEXITCODE) { exit 1 } }

# assigned in each branch: an `if` used as a value unrolls `, @(..)`, and -p then ran in a folder named after the first
# letter of the path ("Cannot find path '...\D'")
if ($Package) { $runs = , @($root, @('-p', $Package)) } else {
    $runs = @($root, @('--workspace')), @("$root\plugins\rust-search", @())
}
foreach ($r in $runs) {
    Push-Location $r[0]
    $sel = $r[1]
    cargo clippy --locked @sel --all-targets -- -D warnings; $c = $LASTEXITCODE
    if ($c) { $failed = @('clippy') } else {
        # all of them, not only up to the first package that fails; cmd joins the streams: a test program that crashes is named in
        # the second one, which PowerShell 5 would take for an error of its own
        cmd /c "cargo test --locked $sel --no-fail-fast 2>&1" | Tee-Object -Variable log; $c = $LASTEXITCODE
        $failed = @($log | Select-String '^test .* FAILED$|panicked at |^error|exit code: ' -Context 0, 3 | ForEach-Object { (@($_.Line) + $_.Context.PostContext) -join ' | ' })
    }
    # on GitHub the log is only for those who sign in, an annotation is for everyone
    if ($c -and $env:GITHUB_ACTIONS) { Write-Host "::error title=check::$(($failed | Select-Object -First 40) -replace '%', '%25' -join '%0A')" }
    Pop-Location
    if ($c) { Write-Host "check: FAILED in $($r[0])" -ForegroundColor Red; exit 1 }
}
Write-Host 'check: OK' -ForegroundColor Green
