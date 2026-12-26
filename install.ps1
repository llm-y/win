# Installs Winy, or updates it when it is already installed. In PowerShell:
#
#   irm https://n0z0.if.co.id/winy/install.ps1 | iex
#
# With options:
#
#   & ([scriptblock]::Create((irm https://n0z0.if.co.id/winy/install.ps1))) -Check
#   & ([scriptblock]::Create((irm https://n0z0.if.co.id/winy/install.ps1))) -Components topbar,rust-search
#
#   -Check        look at the PC and the release, download and verify, but start nothing
#   -Restart      after an update, restart the Winy programs that are open without asking (unsaved text in them is lost)
#   -KeepTelemetry  leave the telemetry of Windows as it is
#   -Components   install these without the window ("all" = the default ones; names: README, "What gets installed")
#
# Privacy: the script also installs Winy's `debloat` component, which turns off the telemetry of Windows, Edge and Office,
# error reports, the advertising ID, Copilot, Recall, activity history and the cloud clipboard. Old values are saved first;
# `Winy.exe uninstall debloat` puts them back. Windows Update, Defender and SmartScreen stay on and still contact Microsoft.
#
# Nothing in Windows is loosened: the execution policy, SmartScreen, UAC and the antivirus stay as they are. Run this way
# the script needs no change of the execution policy. Windows asks for administrator rights when Winy itself starts.
# A first install is checked by SHA-256 against the release's manifest.txt. An update is done by the installed Winy.exe,
# which also checks the ed25519 signature. Programs may stay open: a running exe is renamed to .old and the new one takes
# its name, so an open window goes on with the old version until it is started again.
# Written for Windows PowerShell 5.1 and PowerShell 7. ASCII only.
param([switch]$Check, [switch]$Restart, [switch]$KeepTelemetry, [string[]]$Components = @())

function Install-Winy {
    param([switch]$Check, [switch]$Restart, [switch]$KeepTelemetry, [string[]]$Components)
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # the progress bar makes downloads in 5.1 many times slower
    $releases = 'https://github.com/n0z0/winy/releases'
    $indonesian = (Get-UICulture).TwoLetterISOLanguageName -eq 'id'
    function T($id, $en) { if ($indonesian) { $id } else { $en } }
    function Say($text) { Write-Host "[Winy] $text" }
    function Ver($text) { if ("$text".Trim() -match '^v?(\d+\.\d+\.\d+)$') { [version]$Matches[1] } }
    function Text($file) { if (Test-Path -LiteralPath $file) { [IO.File]::ReadAllText($file).Trim() } }
    function Get-File($url, $out) {
        for ($try = 1; ; $try++) {
            try { Invoke-WebRequest -Uri $url -OutFile $out -UseBasicParsing; return }
            catch {
                if ($try -ge 3) { throw (T "Gagal mengunduh $url : $($_.Exception.Message)" "Could not download $url : $($_.Exception.Message)") }
                Start-Sleep -Seconds 2
            }
        }
    }
    # starts Winy.exe with administrator rights (its manifest asks for them) and returns the exit code
    function Start-Winy($exe, [string[]]$arguments, [switch]$Admin) {
        $start = @{ FilePath = $exe; PassThru = $true }
        if ($Admin) { $start.Verb = 'RunAs' } # an exe whose manifest does not ask by itself
        if ($arguments) { $start.ArgumentList = $arguments; $start.Wait = $true; $start.WindowStyle = 'Hidden' }
        try { $process = Start-Process @start }
        catch { throw (T "Winy tidak dijalankan: $($_.Exception.Message)" "Winy was not started: $($_.Exception.Message)") }
        if ($arguments) { $process.ExitCode }
    }

    # the open programs still run the version they were started with: only those are ended and started again
    function Restart-Programs($exe) {
        if (-not $Restart) {
            Say (T 'Program Winy yang sedang terbuka masih memakai versi lama sampai dijalankan ulang.' 'Winy programs that are open keep the old version until they are started again.')
            Say (T 'Restart menutup jendelanya: simpan dulu teks di Notepad dan tunggu penyalinan file selesai.' 'A restart closes their windows: save your text in Notepad and let file copies finish first.')
            $answer = try { Read-Host (T '[Winy] Restart sekarang? [y/N]' '[Winy] Restart them now? [y/N]') } catch { '' }
            if ("$answer".Trim() -notmatch '^(y|ya|yes)$') {
                Say (T 'Tidak direstart. Versi baru dipakai setelah Anda masuk lagi ke Windows.' 'Not restarted. The new version is used after you sign in to Windows again.')
                return
            }
        }
        $code = Start-Winy $exe @('autoupdate', 'restart', 'all')
        if ($code -eq 0) { Say (T 'Program Winy sudah memakai versi baru.' 'The Winy programs now run the new version.') }
        else { Say (T 'Sebagian program belum bisa direstart. Keluar lalu masuk lagi ke Windows.' 'Some programs could not be restarted. Sign out of Windows and in again.') }
    }

    # -All: also the settings that came after v0.8.12
    function Test-Privacy([switch]$All) {
        $policy = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -ErrorAction SilentlyContinue
        $service = Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Services\DiagTrack' -ErrorAction SilentlyContinue
        $policy -and $policy.AllowTelemetry -eq 0 -and (-not $All -or $policy.LimitDumpCollection -eq 1) -and (-not $service -or $service.Start -eq 4)
    }

    # a failure here is reported and does not stop the installation
    function Protect-Privacy($exe) {
        if ($KeepTelemetry) { return }
        if (Test-Privacy -All) { Say (T 'Telemetri Windows sudah mati.' 'Windows telemetry is already off.'); return }
        Say (T 'Mematikan telemetri Windows, Edge, dan Office, laporan error, ID iklan, Copilot, dan Recall. Pilih Yes saat Windows meminta izin.' 'Turning off the telemetry of Windows, Edge and Office, error reports, the advertising ID, Copilot and Recall. Choose Yes when Windows asks.')
        $debloat = Join-Path $programs 'debloat\debloat.exe'
        try {
            # already installed: `install` would skip it, --apply adds what is missing and notes the old values as well
            $code = if (Test-Path -LiteralPath $debloat) { Start-Winy $debloat @('--apply') -Admin } else { Start-Winy $exe @('install', 'debloat', '--yes') }
        } catch { $code = $_.Exception.Message }
        if (Test-Privacy) {
            Say (T 'Telemetri mati. Berlaku penuh setelah restart PC. Windows Update dan Defender tetap menyala.' 'Telemetry is off, fully after a restart of the PC. Windows Update and Defender stay on.')
            Say (T "Untuk mengembalikan, di terminal administrator: & '$installed' uninstall debloat" "To put it back, in an administrator terminal: & '$installed' uninstall debloat")
        } else {
            Say (T "Telemetri BELUM mati ($code). Catatannya di $env:ProgramData\plugin-launcher\install.log" "Telemetry is NOT off ($code). The log is $env:ProgramData\plugin-launcher\install.log")
        }
    }

    # ---------- the PC ----------
    if ([Environment]::OSVersion.Platform -ne 'Win32NT' -or [Environment]::OSVersion.Version.Major -lt 10) {
        throw (T 'Winy butuh Windows 10 atau 11.' 'Winy needs Windows 10 or 11.')
    }
    # a 32-bit PowerShell sees x86 in the first variable and the real processor in the second
    $cpu = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    if ($cpu -ne 'AMD64') { throw (T "Winy hanya dirilis untuk x64, PC ini $cpu." "Winy is released for x64 only, this PC is $cpu.") }
    foreach ($name in $Components) {
        if ($name -notmatch '^[a-z0-9-]+$') { throw (T "Nama komponen tidak dikenal: $name" "Not a component name: $name") }
    }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    # the project's older releases, under another name, change the same parts of Windows: both at once would break each other
    $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
    $older = @(Get-ItemProperty -Path $keys -ErrorAction SilentlyContinue |
        Where-Object { $_.PSChildName -ne 'Winy' -and "$($_.UninstallString)" -like '*.exe" rollback --yes' })
    if ($older) {
        $what = $older[0].DisplayName
        throw (T "Versi lama ($what) masih terpasang. Hapus dulu lewat Pengaturan > Aplikasi > Aplikasi terinstal, lalu ulangi." "The older version ($what) is still installed. Remove it in Settings > Apps > Installed apps, then try again.")
    }

    # ---------- the release ----------
    $work = Join-Path ([IO.Path]::GetTempPath()) ('Winy-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $work | Out-Null
    $keep = $false
    try {
        Say (T 'Memeriksa rilis terbaru...' 'Checking the latest release...')
        $manifest = Join-Path $work 'manifest.txt'
        Get-File "$releases/latest/download/manifest.txt" $manifest
        $lines = @([IO.File]::ReadAllLines($manifest))
        if ($lines[0].Trim() -ne 'winy-manifest 1') { throw (T 'Rilis terbaru bukan rilis Winy.' 'The latest release is not a Winy release.') }
        $latest = $null; $hash = $null
        foreach ($line in $lines) {
            if ($line -match '^version (v\d+\.\d+\.\d+)\s*$') { $latest = $Matches[1] }
            if ($line -match '^([0-9a-fA-F]{64})\s+Winy\.exe\s*$') { $hash = $Matches[1] }
        }
        if (-not $latest -or -not $hash) { throw (T 'Manifest rilis tidak lengkap.' 'The release manifest is incomplete.') }

        # ---------- already installed: update ----------
        $programs = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
        $folder = Join-Path $programs 'Winy'
        $installed = Join-Path $folder 'Winy.exe'
        if (Test-Path -LiteralPath $installed) {
            # plugins.txt stays behind version.txt when an update was cut off half way
            $have = { @((Ver (Text (Join-Path $folder 'version.txt'))), (Ver (Text (Join-Path $folder 'plugins.txt')))) | Where-Object { $_ } | Sort-Object | Select-Object -First 1 }
            $now = & $have
            $shown = if ($now) { "v$now" } else { '?' }
            if ($now -and $now -ge (Ver $latest)) {
                Say (T "Winy sudah versi terbaru ($shown)." "Winy is up to date ($shown).")
                if ($Restart -and -not $Check) { Restart-Programs $installed }
            }
            elseif ($Check) { Say (T "Update tersedia: $shown -> $latest. Tidak ada yang diubah." "Update available: $shown -> $latest. Nothing was changed.") }
            else {
                Say (T "Update $shown -> $latest. Pilih Yes saat Windows meminta izin administrator." "Updating $shown -> $latest. Choose Yes when Windows asks for administrator rights.")
                $code = Start-Winy $installed @('autoupdate', 'approved', $latest)
                $now = & $have
                if ($code -ne 0 -or -not $now -or $now -lt (Ver $latest)) {
                    throw (T "Update belum selesai (kode $code). Coba lagi sebentar lagi; catatannya di $env:ProgramData\plugin-launcher\install.log" "The update did not finish (code $code). Try again in a moment; the log is $env:ProgramData\plugin-launcher\install.log")
                }
                Say (T "Selesai: Winy $latest terpasang." "Done: Winy $latest is installed.")
                Restart-Programs $installed
            }
            if (-not $Check) { Protect-Privacy $installed }
            if (-not $Components) {
                Say (T "Untuk menambah atau menghapus komponen, buka: $installed" "To add or remove components, open: $installed")
                return
            }
            if ($Check) { return }
            $exe = $installed
        } else {
            # ---------- first install ----------
            Say (T "Mengunduh Winy $latest..." "Downloading Winy $latest...")
            $exe = Join-Path $work 'Winy.exe'
            Get-File "$releases/download/$latest/Winy.exe" $exe # this version, also if a newer one appears meanwhile
            if (-not (Test-Path -LiteralPath $exe)) { throw (T 'Winy.exe hilang setelah diunduh, mungkin dikarantina antivirus.' 'Winy.exe disappeared after the download, the antivirus may have quarantined it.') }
            if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $hash) { throw (T 'SHA-256 Winy.exe tidak cocok dengan manifest. File dihapus.' 'The SHA-256 of Winy.exe does not match the manifest. The file was deleted.') }
            Say (T 'SHA-256 cocok.' 'SHA-256 matches.')
            if ($Check) { Say (T 'Siap dipasang. Tidak ada yang diubah.' 'Ready to install. Nothing was changed.'); return }
        }

        # ---------- start ----------
        if ($exe -ne $installed) { Protect-Privacy $exe }
        if ($Components) {
            Say (T "Memasang: $($Components -join ', '). Pilih Yes saat Windows meminta izin administrator." "Installing: $($Components -join ', '). Choose Yes when Windows asks for administrator rights.")
            $code = Start-Winy $exe (@('install') + $Components + '--yes')
            if ($code -ne 0) { throw (T "Ada komponen yang gagal (kode $code). Catatannya di $env:ProgramData\plugin-launcher\install.log" "A component failed (code $code). The log is $env:ProgramData\plugin-launcher\install.log") }
            Say (T 'Selesai.' 'Done.')
        } else {
            Say (T 'Panduan memilih komponen (jangan pilih semuanya sekaligus):' 'Which components to pick (not all of them at once):')
            Say (T '  Mulai dengan    : Disk analysis, Photo viewer, Settings. Ketiganya sudah terpilih.' '  Start with       : Disk analysis, Photo viewer, Settings. They are already picked.')
            if (-not $KeepTelemetry) { Say (T '  Biarkan aktif   : Turn off the junk. Ini yang mematikan telemetri.' '  Leave on         : Turn off the junk. It is what keeps telemetry off.') }
            Say (T '  Nanti, bila mau : Taskbar, Task Manager, File search. Mengganti bagian Windows, bisa dikembalikan.' '  Later, if wanted : Taskbar, Task Manager, File search. They replace parts of Windows and can be undone.')
            Say (T '  Pengguna mahir  : Explorer replacement; Notepad, Calculator & co.' '  Advanced         : Explorer replacement; Notepad, Calculator & co.')
            Say (T '  Hindari         : Remove apps. Menghapus aplikasi bawaan secara PERMANEN.' '  Avoid            : Remove apps. It removes the bundled apps FOR GOOD.')
            Say (T 'Membuka Winy. Pilih Yes saat Windows meminta izin administrator, lalu pilih komponen dan tekan Install.' 'Opening Winy. Choose Yes when Windows asks for administrator rights, then pick components and press Install.')
            Start-Winy $exe
            $keep = $true # the window runs from there
        }
    } finally {
        if (-not $keep) { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
    }
}

# no `exit`: through `iex` it would close the person's window
try { Install-Winy -Check:$Check -Restart:$Restart -KeepTelemetry:$KeepTelemetry -Components $Components }
catch { Write-Host "[Winy] $($_.Exception.Message)" -ForegroundColor Red }
