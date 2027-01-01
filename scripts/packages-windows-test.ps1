# Unpacks the Windows package and starts the program in it: its version line
# names the commit, and a window opens.
# usage: scripts/packages-windows-test.ps1 DIR COMMIT
param([Parameter(Mandatory)][string]$Dir, [Parameter(Mandatory)][string]$Commit)
$ErrorActionPreference = 'Stop'

$zip = Get-ChildItem (Join-Path $Dir 'refugium-wallet-*-windows-x86_64.zip')
if (@($zip).Count -ne 1) { throw "there is not exactly one zip in $Dir" }
$version = $zip.Name -replace '^refugium-wallet-', '' -replace '-windows-x86_64\.zip$', ''
$to = Join-Path ([IO.Path]::GetTempPath()) "packages-windows-test-$PID"
Expand-Archive $zip.FullName $to
$exe = Join-Path $to "$($zip.BaseName)/mr-gui.exe"

# A GUI program: PowerShell waits for its output only when it is piped.
$line = (& $exe --version | Out-String).Trim()
$want = "mr-gui $version ($($Commit.Substring(0, 8)))"
if ($line -ne $want) { throw "--version says '$line', not '$want'" }

$launcher = Start-Process $exe -ArgumentList '--network', 'signet', '--software-render' -PassThru
$window = $null
foreach ($i in 1..60) {
  $window = Get-Process mr-gui -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0
  if ($window) { break }
  if ($launcher.HasExited) { throw "it ended with exit code $($launcher.ExitCode) and no window" }
  Start-Sleep -Milliseconds 500
}
if (-not $window) { throw 'no window in 30 seconds' }
$title = @($window)[0].MainWindowTitle
Get-Process mr-gui -ErrorAction SilentlyContinue | Stop-Process -Force
# The message that the program could not start has the bare title.
if ($title -eq 'Refugium Wallet' -or $title -notlike 'Refugium*') { throw "the window is titled '$title'" }
Write-Output "packages-windows-test: passed ($line; window '$title')"
