# The desktop window launched on Windows as a person launches it (#412),
# from a signed-in desktop session: a program started over ssh has no
# desktop, so its window cannot open there. Windows PowerShell 5.1 or
# pwsh; Standard library alone. Every program it starts is in a seeded
# mock world under %TEMP% (C88): no daemon, no keyring, nobody's store.
#
#   powershell -ExecutionPolicy Bypass -File windows-launch.ps1 [-AutoClose] [-Browser <path>]
#
# Before it: `cargo build --release -p acquisition-desktop` and
# `cargo build -p acquisition-verbs --example seeded-world` in the clone.
#
# It starts `acq-desktop --account Alice#1234 --league Standard` with no
# `--browser` (unless -Browser names one), so the browser is the first of
# `known_browsers` found, and checks:
#   1. the program prints its address, and the address answers;
#   2. a browser window opens, started for this launch;
#   3. the window closes (by the person, or by -AutoClose as its close
#      button would, a WM_CLOSE to the window), and the program ends with
#      status 0 within ten seconds;
#   4. five seconds on, no browser process of this launch is left;
#   5. the program's browser profile, %TEMP%\acq-desktop-<pid>, is gone.
# Each check prints `ok` or `FAIL`; the result is one JSON line appended
# to %TEMP%\acq-win-launch.jsonl, which a run keeps. Exit 0 when every check holds.

param([switch]$AutoClose, [string]$Browser = "", [string]$Repo = "$HOME\src\acquisition")

$work = Join-Path $env:TEMP "acq-win-launch"
$store = Join-Path $work "store"
$program = Join-Path $Repo "target\release\acq-desktop.exe"
$seeder = Join-Path $Repo "target\debug\examples\seeded-world.exe"
$checks = New-Object System.Collections.ArrayList
function Check($ok, $words) {
    [void]$checks.Add([ordered]@{ ok = [bool]$ok; check = $words })
    if ($ok) { Write-Host "ok    $words" } else { Write-Host "FAIL  $words" }
}
function BrowserPids {
    $me = (Get-Process -Id $PID).SessionId
    @(Get-Process -Name chrome, msedge, brave -ErrorAction SilentlyContinue |
        Where-Object { $_.SessionId -eq $me } | ForEach-Object { $_.Id })
}

foreach ($need in $program, $seeder) {
    if (-not (Test-Path $need)) { Write-Host "missing ${need}: build it first"; exit 2 }
}
if (Test-Path $work) { Remove-Item -Recurse -Force $work }
New-Item -ItemType Directory -Path $work | Out-Null
cmd /c "`"$seeder`" `"$store`" 2>&1" | Out-Null
if ($LASTEXITCODE -ne 0) { Write-Host "the seeded world was not written ($LASTEXITCODE)"; exit 2 }

$before = BrowserPids
$info = New-Object System.Diagnostics.ProcessStartInfo
$info.FileName = $program
$info.Arguments = "--account Alice#1234 --league Standard"
if ($Browser) { $info.Arguments += " --browser `"$Browser`"" }
$info.UseShellExecute = $false
$info.RedirectStandardOutput = $true
$info.RedirectStandardError = $true
$info.EnvironmentVariables["ACQ_PROVIDER"] = "mock"
$info.EnvironmentVariables["ACQ_NO_SPAWN"] = "1"
$info.EnvironmentVariables["ACQ_NO_KEYRING"] = "1"
$info.EnvironmentVariables["ACQ_STORE_DIR"] = $store
$proc = [System.Diagnostics.Process]::Start($info)
$errTask = $proc.StandardError.ReadToEndAsync()
$browserProfile = Join-Path $env:TEMP ("acq-desktop-" + $proc.Id)
$result = [ordered]@{ launched = (Get-Date).ToString("o"); windows = [Environment]::OSVersion.VersionString;
                      program = $program; program_sha256 = (Get-FileHash $program).Hash.ToLower() }

try {
    $url = $proc.StandardOutput.ReadLine()
    $answered = $null
    try { $answered = (Invoke-WebRequest -UseBasicParsing -TimeoutSec 10 -Uri $url.Split("#")[0]).StatusCode } catch { }
    Check ($url -like "http://127.0.0.1:*" -and $answered -eq 200) "the program printed its address and it answers ($answered)"

    # the window: a browser process of this launch with a main window
    $window = $null
    $until = (Get-Date).AddSeconds(30)
    while (-not $window -and (Get-Date) -lt $until) {
        Start-Sleep -Milliseconds 250
        $new = @(BrowserPids | Where-Object { $before -notcontains $_ })
        if ($new.Count -eq 0) { continue }
        $window = Get-Process -Id $new -ErrorAction SilentlyContinue |
            Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle } | Select-Object -First 1
    }
    $result.browser = if ($window) { $window.Path } else { $null }
    $result.title = if ($window) { $window.MainWindowTitle } else { $null }
    Check $window "a window opened: '$($result.title)' in $($result.browser)"
    Check (Test-Path $browserProfile) "the program's browser profile is $browserProfile"
    $launched = @(BrowserPids | Where-Object { $before -notcontains $_ })
    $result.browser_processes = $launched.Count

    if ($window) {
        if ($AutoClose) {
            Start-Sleep -Seconds 5
            [void]$window.CloseMainWindow()
        } else {
            Write-Host "Close the window now, by its close button."
        }
        while (-not $window.HasExited) {
            $window.Refresh()
            if ($window.MainWindowHandle -eq 0) { break }
            Start-Sleep -Milliseconds 100
        }
        $closed = Get-Date
        $ended = $proc.WaitForExit(10000)
        $took = ((Get-Date) - $closed).TotalSeconds
        Check ($ended -and $proc.ExitCode -eq 0) ("the window closed, the program ended with status " +
            $(if ($ended) { $proc.ExitCode } else { "none" }) + (" in {0:N2} s" -f $took))
        Start-Sleep -Seconds 5
        $left = @(if ($launched.Count) { Get-Process -Id $launched -ErrorAction SilentlyContinue | ForEach-Object { $_.Id } })
        Check ($left.Count -eq 0) ("no browser process of this launch is left" +
            $(if ($left.Count) { ": " + ($left -join " ") } else { "" }))
        Check (-not (Test-Path $browserProfile)) "its profile is removed"
    }
} catch {
    Check $false "the launch broke: $_"
} finally {
    if (-not $proc.HasExited) { $proc.Kill() }
    $result.stderr = $errTask.Result
}
$result.checks = $checks
$result.ok = -not ($checks | Where-Object { -not $_.ok })
Add-Content -Path (Join-Path $env:TEMP "acq-win-launch.jsonl") -Value ($result | ConvertTo-Json -Compress -Depth 5)
if ($result.ok) { Write-Host "the launch holds"; exit 0 } else { Write-Host "the launch FAILS"; exit 1 }
