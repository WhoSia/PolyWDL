<#
.SYNOPSIS
  PolyWDL worker helper for the laptop: one evaluation lease from a stockfish todo.
.DESCRIPTION
  Dry run by default: prints the resolved profile, paths and command, writes nothing.
  With -Run it checks that the engine is the pinned Stockfish 19 (windows sha256 in
  profiles/engine_pins.json), then runs scripts/run_stockfish_todo.py on the first
  pending rows of the todo JSONL. Results append to <work_root>\evals\<name>.jsonl, so
  a paused run resumes with the same command. Caps come from profiles/worker_profiles.json
  (-Profile server|laptop|both); -Threads and -Hash can only lower them.
  Example:  .\scripts\run_laptop_worker.ps1 -Profile laptop -Todo todo.jsonl
  Start:    .\scripts\run_laptop_worker.ps1 -Profile laptop -Todo todo.jsonl -Run
#>
[CmdletBinding()]
param(
    [ValidateSet('laptop', 'server', 'both')]
    [string]$Profile = 'laptop',
    [Parameter(Mandatory = $true)]
    [string]$Todo,
    [switch]$Run,
    [switch]$DryRun,
    [int]$Limit = 0,
    [int]$Threads = 0,
    [int]$Hash = 0,
    [string]$Name = '',
    [string]$Engine = $env:STOCKFISH_PATH,
    [string]$WorkRoot = '',
    [string]$Python = 'python'
)

$ErrorActionPreference = 'Stop'
if ($Run -and $DryRun) { throw '-Run and -DryRun cannot both be given' }
$repo = Split-Path -Parent $PSScriptRoot
$table = Get-Content (Join-Path $repo 'profiles\worker_profiles.json') -Raw | ConvertFrom-Json
$p = $table.profiles.$Profile
if (-not $p) { throw "unknown worker profile: $Profile" }
if (-not (Test-Path -LiteralPath $Todo -PathType Leaf)) { throw "todo not found: $Todo" }

# The profile is the ceiling; flags may only lower the caps.
$t = if ($Threads -gt 0) { [Math]::Min($Threads, $p.max_threads) } else { $p.max_threads }
$h = if ($Hash -gt 0) { $Hash } else { $p.hash_mb }
$n = if ($Limit -gt 0) { $Limit } else { $p.default_limit }

# work_root is "Documents/PolyWDL_DATA" under the user's home directory.
if (-not $WorkRoot) {
    $base = Split-Path -Parent ([Environment]::GetFolderPath('MyDocuments'))
    $WorkRoot = Join-Path $base ($p.work_root -replace '/', '\')
}
$outDir = Join-Path $WorkRoot 'evals'
if (-not $Name) { $Name = [IO.Path]::GetFileNameWithoutExtension($Todo) + '-evals' }
$out = Join-Path $outDir "$Name.jsonl"

$pin = (Get-Content (Join-Path $repo 'profiles\engine_pins.json') -Raw | ConvertFrom-Json).sha256.windows
$enginePath = if ($Engine) { $Engine } else { 'stockfish.exe' }
$cmd = Get-Command $enginePath -ErrorAction SilentlyContinue
if ($cmd) { $enginePath = $cmd.Source }
$sha = if (Test-Path -LiteralPath $enginePath -PathType Leaf) {
    (Get-FileHash -LiteralPath $enginePath -Algorithm SHA256).Hash.ToLowerInvariant()
} else { '' }

Write-Host "profile=$Profile threads=$t hash=${h}MB limit=$n resume_safe=$($p.resume_safe)"
Write-Host "todo=$Todo"
Write-Host "out=$out"
Write-Host "engine=$enginePath"
$verdict = if ($sha -eq $pin) { 'Stockfish 19 (windows pin match)' } elseif ($sha) { 'SHA-256 MISMATCH' } else { 'file not found' }
Write-Host "engine pin: $verdict"

$argv = @(
    (Join-Path $repo 'scripts\run_stockfish_todo.py'), $Todo, '-o', $out,
    '--engine', $enginePath, '--threads', "$t", '--hash', "$h", '--limit', "$n"
)
if (-not $Run) {
    Write-Host 'DRY RUN: nothing was started or written. Add -Run to start.'
    Write-Host ("  & $Python " + ($argv -join ' '))
    if ($Profile -eq 'both') {
        $s = $p.routes.server
        Write-Host "server route: -Profile server -Threads $($s.max_threads) -Hash $($s.hash_mb) -Limit $($s.default_limit)"
    }
    exit 0
}
if ($sha -ne $pin) { throw "engine is not the pinned Stockfish 19 (windows sha256 $pin): $enginePath" }
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
Push-Location $repo
try { & $Python @argv } finally { Pop-Location }
exit $LASTEXITCODE
