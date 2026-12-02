# BrowserCraft - Windows test on a real Windows machine (CI runner):
#  1. the program's self-test: its interface and a page load in WebView2;
#  2. updating a (fake) Suppa Browser 0.14 installation the way Suppa's own
#     updater does (SuppaSetup.exe /S /D=<old folder>): the program, your own
#     filter rules, the data folder, the Apps entry, the Start-menu shortcut
#     and the browser registration move over to BrowserCraft;
#  3. uninstalling.
# Run from the project folder after building (cargo build --release, and in
# installer\ cargo build --release):   pwsh tests/windows/setup-test.ps1
# Changes this Windows account (installs BrowserCraft): meant for test machines.
param(
    [string]$Exe = "target/release/BrowserCraft.exe",
    [string]$Setup = "installer/target/release/BrowserCraftSetup.exe"
)
$ErrorActionPreference = "Stop"
$failed = 0
function Check([bool]$ok, [string]$what) {
    if ($ok) { Write-Host "ok   $what" } else { Write-Host "FAIL $what"; $script:failed++ }
}
function Run([string]$file, [string[]]$arguments, [int]$seconds = 180) {
    # Waits for this process only (the setup starts BrowserCraft afterwards).
    $p = Start-Process -FilePath $file -ArgumentList $arguments -PassThru
    if (-not $p.WaitForExit($seconds * 1000)) { $p.Kill(); throw "$file did not finish in $seconds s" }
    return $p.ExitCode
}
$Exe = (Resolve-Path $Exe).Path
$Setup = (Resolve-Path $Setup).Path
$la = $env:LOCALAPPDATA
$tmp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { $env:TEMP }
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value

# ---- 1. self-test -----------------------------------------------------------------------
$result = Join-Path $tmp "browsercraft-selftest.txt"
$env:BROWSERCRAFT_DATA_DIR = Join-Path $tmp "bc-selftest-profile"
$code = Run $Exe @("--self-test", "`"$result`"") 120
Remove-Item Env:BROWSERCRAFT_DATA_DIR
$text = if (Test-Path $result) { Get-Content $result -Raw } else { "(no result file)" }
Write-Host $text
Check ($code -eq 0 -and $text -match "^ok") "self-test: the interface and a page load in WebView2"

# ---- 2. a Suppa Browser 0.14 installation, updated by its own updater -----------------------
$old = Join-Path $la "Programs\Suppa"
$new = Join-Path $la "Programs\BrowserCraft"
$oldData = Join-Path $la "SuppaBrowser"
$newData = Join-Path $la "BrowserCraft"
$startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
New-Item -ItemType Directory -Force (Join-Path $old "scripts\filters") | Out-Null
Copy-Item $Exe (Join-Path $old "Suppa.exe")
Set-Content (Join-Path $old "scripts\filters\my-own-rule.txt") "||ads.example.com^"
New-Item -ItemType Directory -Force $oldData | Out-Null
Set-Content (Join-Path $oldData "settings.ini") "theme=light`naccent=#e5484d"
Set-Content (Join-Path $startMenu "Suppa.lnk") "old shortcut"
$oldKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\SuppaBrowser"
New-Item -Force $oldKey | Out-Null
Set-ItemProperty $oldKey InstallLocation $old
Set-ItemProperty $oldKey DisplayVersion "0.14.0"
New-Item -Force "HKCU:\Software\Clients\StartMenuInternet\Suppa\Capabilities" | Out-Null
New-ItemProperty -Force "HKCU:\Software\RegisteredApplications" -Name "Suppa" -Value "Software\Clients\StartMenuInternet\Suppa\Capabilities" | Out-Null

# The updater of Suppa 0.14 downloads SuppaSetup.exe (the same file) and runs:
$code = Run $Setup @("/S", "/D=$old")
Check ($code -eq 0) "setup /S /D=<Suppa's folder> finished"
Start-Sleep -Seconds 12   # BrowserCraft starts after the update and moves its registration
Get-Process BrowserCraft -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

Check (Test-Path (Join-Path $new "BrowserCraft.exe")) "BrowserCraft.exe is in Programs\BrowserCraft"
Check (-not (Test-Path (Join-Path $old "Suppa.exe"))) "Suppa.exe is gone"
Check (Test-Path (Join-Path $new "scripts\filters\my-own-rule.txt")) "your own filter rule came along"
Check (-not (Test-Path $oldKey)) "Suppa's Apps entry is gone"
$newKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\BrowserCraft"
Check ((Get-ItemProperty $newKey -ErrorAction SilentlyContinue).DisplayVersion -eq $version) "BrowserCraft's Apps entry ($version)"
Check ((Get-Content (Join-Path $newData "settings.ini") -Raw -ErrorAction SilentlyContinue) -match "theme=light") "settings moved to %LOCALAPPDATA%\BrowserCraft"
Check ((Get-Item $oldData -Force -ErrorAction SilentlyContinue).LinkType -eq "Junction") "the old data folder name is a link to the new one"
Check (-not (Test-Path (Join-Path $startMenu "Suppa.lnk"))) "Suppa's Start-menu shortcut is gone"
Check (Test-Path (Join-Path $startMenu "BrowserCraft.lnk")) "BrowserCraft's Start-menu shortcut"
Check (Test-Path "HKCU:\Software\Clients\StartMenuInternet\BrowserCraft\Capabilities") "registered as a browser (Default apps, Open with)"
Check (-not (Test-Path "HKCU:\Software\Clients\StartMenuInternet\Suppa")) "Suppa's browser registration is gone"
$apps = Get-ItemProperty "HKCU:\Software\RegisteredApplications"
Check ($null -ne $apps.BrowserCraft -and $null -eq $apps.Suppa) "RegisteredApplications: BrowserCraft, not Suppa"

# ---- 3. uninstall --------------------------------------------------------------------------
$code = Run (Join-Path $new "BrowserCraftSetup.exe") @("--uninstall", "/S")
Start-Sleep -Seconds 3
Check (-not (Test-Path (Join-Path $new "BrowserCraft.exe"))) "uninstall removes BrowserCraft.exe"
Check (-not (Test-Path $newKey)) "uninstall removes the Apps entry"
Check (-not (Test-Path "HKCU:\Software\Clients\StartMenuInternet\BrowserCraft")) "uninstall removes the browser registration"
Check (Test-Path (Join-Path $newData "settings.ini")) "a silent uninstall keeps your data"

if ($failed) { Write-Host "`n$failed check(s) failed"; exit 1 }
Write-Host "`nall Windows checks passed"
