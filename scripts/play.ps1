# Builds the client and starts the game: scripts\play.ps1 [-Release] [game options]
# If Windows refuses to run it: powershell -ExecutionPolicy Bypass -File scripts\play.ps1
param([switch]$Release, [Parameter(ValueFromRemainingArguments = $true)][object[]]$GameArgs)
$ErrorActionPreference = 'Stop'
# PowerShell reads `--at 40,50` as a list; the game wants it the way it was typed.
$GameArgs = @($GameArgs | Where-Object { $null -ne $_ } | ForEach-Object { $_ -join ',' })
$root = Split-Path -Parent $PSScriptRoot
$needed = '4.7.1'

function Stop-WithGodotHelp([string]$why) {
    Write-Host $why -ForegroundColor Red
    Write-Host "Dassie Bay needs Godot $needed, the standard build (not .NET)."
    Write-Host 'Get it from https://godotengine.org/download/windows and either put it on PATH as godot.exe,'
    Write-Host 'or point to it first: $env:GODOT = "C:\path\to\Godot.exe"'
    if ($GameArgs) { Write-Host "The game would have been given: $GameArgs" }
    exit 1
}

$godot = $env:GODOT
if (-not $godot) {
    $found = Get-Command godot, godot4 -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { $godot = $found.Source }
}
if (-not $godot) { Stop-WithGodotHelp 'Godot was not found.' }
if (-not (Get-Command $godot -ErrorAction SilentlyContinue)) { Stop-WithGodotHelp "GODOT=$godot is not a program." }
# Piping makes PowerShell wait for a windowed program and collect what it prints.
$version = (& $godot --version | Select-Object -Last 1)
if ($version -notmatch '^4\.([7-9]|[1-9]\d)\.') { Stop-WithGodotHelp "$godot is version '$version', which is too old or not Godot 4." }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'cargo is needed: install Rust from https://rustup.rs' }

$buildArgs = @('build', '-p', 'dassie-client')
$built = 'debug'
if ($Release) { $buildArgs += '--release'; $built = 'release' }
Push-Location $root
try { & cargo @buildArgs } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$bin = Join-Path $root 'game\bin\windows'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item (Join-Path $target "$built\dassie_client.dll") $bin -Force

$game = Join-Path $root 'game'
$stamp = Join-Path $game '.godot\imported-by-scripts'
$stale = -not (Test-Path $stamp)
if (-not $stale) {
    $when = (Get-Item $stamp).LastWriteTimeUtc
    $sources = @(Get-ChildItem $game -File | Where-Object { $_.Extension -notin '.import', '.uid' })
    $sources += @(Get-ChildItem (Join-Path $game 'assets') -File -Recurse | Where-Object { $_.Extension -ne '.import' })
    $stale = [bool]($sources | Where-Object { $_.LastWriteTimeUtc -gt $when } | Select-Object -First 1)
}
if ($stale) {
    Write-Host 'Importing assets (the first time takes a minute)'
    $started = Get-Date
    & $godot --headless --path $game --import | Out-Null
    # Godot now and then fails while closing after a first import that did finish, so try once more.
    if ($LASTEXITCODE -ne 0) { & $godot --headless --path $game --import | Out-Null }
    if ($LASTEXITCODE -ne 0) { throw 'The asset import failed.' }
    New-Item -ItemType Directory -Force (Split-Path $stamp) | Out-Null
    New-Item -ItemType File -Force $stamp | Out-Null
    (Get-Item $stamp).LastWriteTime = $started
}

Write-Host 'Starting Dassie Bay'
& $godot --path $game '--' @GameArgs
