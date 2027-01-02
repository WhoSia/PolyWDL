# PolyWDL@home one-line worker for Windows. Dry run by default; -Run leases a shard and evaluates it.
#   .\scripts\run_worker.ps1 -Handle alice -Engine C:\sf19\stockfish-windows-x86-64-universal.exe -Run
# Steps: pin verdict, lease, todo, runner (threads 1), bundle. Run again to resume. No network, no install.
# POLYWDL_ROOT and POLYWDL_PINS override at_home and profiles\engine_pins.json (tests).
param(
    [Parameter(Mandatory = $true)][string]$Handle,
    [Parameter(Mandatory = $true)][string]$Engine,
    [string]$Shard = "",
    [ValidateRange(1, 4096)][int]$Hash = 64,
    [switch]$Run
)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
$Root = if ($env:POLYWDL_ROOT) { $env:POLYWDL_ROOT } else { "at_home" }
$Pins = if ($env:POLYWDL_PINS) { $env:POLYWDL_PINS } else { "profiles/engine_pins.json" }
$Py = if (Get-Command python3 -ErrorAction SilentlyContinue) { "python3" } else { "python" }
if (-not (Test-Path -LiteralPath $Engine -PathType Leaf)) { throw "engine not found: $Engine" }
$Sha = (Get-FileHash -LiteralPath $Engine -Algorithm SHA256).Hash.ToLower()
if (-not (Select-String -LiteralPath $Pins -SimpleMatch -Pattern $Sha -Quiet)) {
    throw "not a pinned Stockfish 19 binary (sha256 $Sha)"
}
if (-not (Test-Path -LiteralPath "$Root/tasks/shards/manifest.json")) { throw "no manifest in $Root yet" }
if (-not $Run) {
    Write-Output "dry run: pin ok ($Sha). Nothing written. Add -Run to evaluate one shard."
    exit 0
}
New-Item -ItemType Directory -Force -Path "$Root/grid/work" | Out-Null
$claimArgs = @("scripts/shard_claim.py", "--root", $Root, "claim", "--handle", $Handle)
if ($Shard) { $claimArgs += @("--shard", $Shard) }
$Sid = & $Py @claimArgs
if ($LASTEXITCODE -ne 0) { throw "no lease: exit $LASTEXITCODE" }
$Todo = "$Root/grid/work/$Sid.todo.jsonl"
$Out = "$Root/grid/work/$Sid.$Handle.jsonl"
& $Py scripts/shard_claim.py --root $Root todo --shard $Sid -o $Todo
if ($LASTEXITCODE -ne 0) { throw "todo failed: exit $LASTEXITCODE" }
& $Py scripts/run_stockfish_todo.py $Todo -o $Out --engine $Engine --threads 1 --hash $Hash --limit 0 --max-retries 3
if ($LASTEXITCODE -ne 0) { throw "runner exit $LASTEXITCODE" }
Write-Output "bundle for ${Sid}, commit these files only:"
& $Py scripts/shard_claim.py --root $Root bundle --shard $Sid --handle $Handle --evals $Out --engine $Engine --hash $Hash
if ($LASTEXITCODE -ne 0) { throw "bundle failed: exit $LASTEXITCODE" }
Write-Output "after the commit PR is merged, reveal the nonce with the submission:"
Write-Output "  $Py scripts/commit_submission.py reveal $Out --root $Root"
