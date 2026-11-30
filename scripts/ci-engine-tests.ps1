<#
The engine's integration suites (crates/engine/tests, one test binary each) split over CI's parallel Windows
jobs (.github/workflows/ci.yml, "engine tests"): together they took more than the 6 hours GitHub gives one job
(main's runs were cancelled from 2026-11-27 on). Nothing is left out: the suites come from cargo's own list of
the engine's test targets, each one goes to exactly one shard, and a suite the table below doesn't name (a new
one) is given to a shard too. Each shard runs its suites as the single job did: the same `test` profile (debug
assertions and overflow checks on) and `--workspace`, so the dependencies' features are the whole workspace's
(xNVSE's and JIP's `test-support`, which other crates' tests turn on, among them), not the engine's alone.

  ./scripts/ci-engine-tests.ps1 -Shard 2 -Shards 4    # runs shard 2's suites
  ./scripts/ci-engine-tests.ps1 -Shards 4 -List       # prints every shard's suites, runs nothing

How the suites are split: the longest first, each to the shard with the least time so far (the times below,
seconds on a windows-latest runner; a suite not listed counts as $Unknown seconds). A fixed rule on fixed
numbers: the same commit always gives the same shards. When a shard nears the jobs' limit, update the times
from a run's log (`Running tests\<suite>.rs` ... `finished in <s>s`) or add a shard in ci.yml.
#>
param(
    [int]$Shard = 0,
    [Parameter(Mandatory)][int]$Shards,
    [switch]$List
)
$ErrorActionPreference = 'Stop'

# Seconds each suite took on CI before the split (run 46274180911, 2026-11-29; the suites past typed_interface
# from run 45645818129, 2026-11-25, scaled by how many tests each has gained since): to be replaced by the
# sharded runs' own times.
$Seconds = @{
    typed_interface = 4228; typed_shader = 3033; typed_cell_refs = 2510; typed_forms = 2079; typed_pathing = 1425
    typed_animation = 1360; typed_ai_process = 1258; typed_ai_process_lists = 969; typed_ai_low_process = 714
    typed_geometry = 673; typed_dispatch = 596; typed_draw = 524; typed_process = 513; typed_script_lines = 466
    typed_culling = 463; typed_facegen_pass = 441; typed_navmesh_edges = 392; typed_lights = 378; menu_tiles = 337
    typed_setup = 332; typed_hud = 318; typed_save = 278; typed_facegen_colours = 268; typed_crt = 246
    typed_hud_idle = 235; typed_facegen_coords = 215; typed_anim_keys = 212; typed_particles = 204; typed_facegen = 200
    typed_ai_middle_low_process = 150; typed_script_run = 147; typed_lockfree = 143; typed_multibound = 136
    typed_scripts = 133; typed_render = 126; typed_collision = 122; typed_facegen_matrix = 113; typed_script_params = 96
    typed_fade = 78; typed_game_update = 64; typed_leaves = 62; typed_facegen_head = 53; save_maps = 50
    typed_after_draw = 45; typed_ai_queries = 44; jip_call_arity = 26
}
$Unknown = 60

if ($Shards -lt 1 -or (-not $List -and ($Shard -lt 1 -or $Shard -gt $Shards))) {
    throw "shard $Shard of $Shards"
}

# Cargo's own list of the workspace's test targets (tests/*.rs and any a Cargo.toml declares), by package.
$meta = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$owners = @{}
foreach ($package in $meta.packages) {
    foreach ($target in $package.targets) {
        if ($target.kind -contains 'test') {
            $owners[$target.name] = @($owners[$target.name]) + @($package.name) | Where-Object { $_ }
        }
    }
}
$suites = @($owners.Keys | Where-Object { $owners[$_] -contains 'engine' } | Sort-Object)
if ($suites.Count -eq 0) { throw "the engine has no test targets" }
# `--workspace --test <suite>` runs every package's target of that name: each suite must be the engine's alone.
$shared = @($suites | Where-Object { @($owners[$_]).Count -ne 1 })
if ($shared.Count -ne 0) {
    throw "test targets of the engine's that another package has too: $($shared -join ' ')"
}
foreach ($name in $Seconds.Keys) {
    if ($suites -notcontains $name) {
        Write-Output "::warning::ci-engine-tests.ps1 times a suite the engine no longer has: $name"
    }
}

# Longest first (ties by name), each to the shard with the least time so far (ties: the lower shard).
$cost = { param($s) if ($Seconds.ContainsKey($s)) { $Seconds[$s] } else { $Unknown } }
$order = $suites | Sort-Object @{ Expression = { & $cost $_ }; Descending = $true }, @{ Expression = { $_ } }
$load = @(0) * ($Shards + 1)
$of = @{}
foreach ($s in $order) {
    $best = 1
    for ($k = 2; $k -le $Shards; $k++) {
        if ($load[$k] -lt $load[$best]) { $best = $k }
    }
    $of[$s] = $best
    $load[$best] += & $cost $s
}

# Every suite in exactly one shard: the union of the shards is cargo's list, nothing twice.
$given = @()
for ($k = 1; $k -le $Shards; $k++) {
    $mine = @($suites | Where-Object { $of[$_] -eq $k })
    Write-Output ("shard {0} of {1}: {2} suites, about {3:n0} s: {4}" -f $k, $Shards, $mine.Count, $load[$k], ($mine -join ' '))
    $given += $mine
}
$missing = @($suites | Where-Object { $given -notcontains $_ })
if ($given.Count -ne $suites.Count -or $missing.Count -ne 0) {
    throw "the shards hold $($given.Count) suites of $($suites.Count); missing: $($missing -join ' ')"
}
Write-Output "all $($suites.Count) suites of the engine, each in one shard"
if ($List) { exit 0 }

$mine = @($suites | Where-Object { $of[$_] -eq $Shard })
if ($mine.Count -eq 0) {
    # `cargo test` with no --test would run every target: an empty shard runs nothing.
    Write-Output "shard $Shard has no suites"
    exit 0
}
$cargoArgs = @('test', '--locked', '--no-fail-fast', '--workspace') + @($mine | ForEach-Object { '--test'; $_ })
Write-Output "cargo $($cargoArgs -join ' ')"
& cargo @cargoArgs
exit $LASTEXITCODE
