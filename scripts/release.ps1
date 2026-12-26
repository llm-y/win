# Publishes a GitHub release with a fresh Winy.exe.
#   release.ps1 v0.2.0 [-Notes "text"]
# Rebuilds everything (build-all.ps1), pushes pending changes, tags, uploads the exe.
# For the auto-updater (src/update) it also uploads manifest.txt and manifest.sig, signed with the
# private key in %USERPROFILE%\.winy\update-signing.key (tools/winy-sign). Without that key the release stops.
# Finally it points bucket/winy.json (Scoop) at the new release.
param([Parameter(Mandatory)][string]$Version, [string]$Notes)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
if ($Version -notmatch '^v\d+\.\d+\.\d+$') { throw 'version must look like v0.2.0' }
# the installer shows its own version (CARGO_PKG_VERSION) and compares it with the latest release
$toml = Get-Content "$root\Cargo.toml" -Raw
$toml = [regex]::Replace($toml, '(?m)^version = "[^"]*"', "version = `"$($Version.TrimStart('v'))`"", 1)
[IO.File]::WriteAllText("$root\Cargo.toml", $toml)
& "$PSScriptRoot\build-all.ps1"
cargo build --release -p winy-sign; if ($LASTEXITCODE) { throw 'winy-sign build failed' }
# signed before anything is pushed or tagged: a missing key must not leave a half-made release
$dir = Join-Path $env:TEMP "winy-release-$Version"
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
New-Item -ItemType Directory $dir | Out-Null
$exe = Join-Path $dir 'Winy.exe'
Copy-Item "$root\target\release\plugin-launcher.exe" $exe -Force
$sha = { param($p) (Get-FileHash $p -Algorithm SHA256).Hash.ToLower() }
# manifest names are the payload.txt names; the asset gets dots for spaces (GitHub would rename it that way anyway)
$lines = @('winy-manifest 1', "version $Version", "$(& $sha $exe) Winy.exe")
# only Winy.exe is attached (the plugins ride inside it); the manifest lists it alone, which the auto-updater accepts
$manifest = Join-Path $dir 'manifest.txt'
[IO.File]::WriteAllText($manifest, ($lines -join "`n") + "`n", (New-Object Text.UTF8Encoding $false))
& "$root\target\release\winy-sign.exe" sign $manifest (Join-Path $dir 'manifest.sig')
if ($LASTEXITCODE) { throw 'signing failed: is the key in %USERPROFILE%\.winy\update-signing.key?' }
$assets = @(Get-ChildItem $dir | ForEach-Object FullName)
& "$PSScriptRoot\publish.ps1" -Message "Release $Version"
# publish.ps1 fails without stopping this script (main moved while we built): never tag a commit main does not have
$remote = "$(git ls-remote origin refs/heads/main)".Split("`t")[0]
if ($remote -ne (git rev-parse HEAD)) { throw "main on GitHub is not this commit: merge origin/main and run the release again" }
git tag $Version
git push origin $Version
if ($Notes) {
    # through a file: Windows PowerShell mangles double quotes inside a multi-line argument to a native exe
    $nf = Join-Path $env:TEMP "winy-notes-$Version.md"
    [IO.File]::WriteAllText($nf, $Notes, (New-Object Text.UTF8Encoding $false))
    gh release create $Version @assets --repo n0z0/winy --title "Winy $Version" --notes-file $nf
    Remove-Item $nf
}
else { gh release create $Version @assets --repo n0z0/winy --title "Winy $Version" --generate-notes }
if ($LASTEXITCODE) { throw "gh release create failed (the tag $Version is already pushed: rerun only this step)" }
# Scoop bucket (bucket/winy.json): point it at the release that now exists
$bucket = "$root\bucket\winy.json"
$json = [IO.File]::ReadAllText($bucket)
$json = $json -replace '"version": "[^"]*"', "`"version`": `"$($Version.TrimStart('v'))`""
$json = $json -replace 'https://github\.com/[^/]+/[^/]+/releases/download/v[^/]+/', "https://github.com/n0z0/winy/releases/download/$Version/"
$json = $json -replace '"hash": "[^"]*"', "`"hash`": `"$(& $sha $exe)`""
[IO.File]::WriteAllText($bucket, $json)
& "$PSScriptRoot\publish.ps1" -Message "Scoop: $Version"
