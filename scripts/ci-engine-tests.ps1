<#
The engine's integration suites (crates/engine/tests, one test binary each) split over CI's parallel Windows
jobs (.github/workflows/ci.yml): together they took more than the 6 hours GitHub gives one job (main's runs were
cancelled from 2026-11-27 on). ci.yml's plan job works the split out once (-Plan) and hands each job its list:
the "engine tests" jobs take shards 1 and up, and the workspace job shard 0, a smaller share after its own work.
Nothing is left out: the suites come from cargo's own list of the engine's test targets, each one goes to
exactly one shard, and a suite the table below doesn't name (a new one) is given to a shard too, with a warning.
A shard runs its suites as the single job did: the same `test` profile (debug assertions and overflow checks on)
and `--workspace`, so the dependencies' features are the whole workspace's (xNVSE's and JIP's `test-support`,
which other crates' tests turn on, among them).

  ./scripts/ci-engine-tests.ps1 -Plan -Shards 4                # the split (and, on CI, the plan job's outputs)
  ./scripts/ci-engine-tests.ps1 -Suites 'typed_fade par_tasks'  # runs those suites as a shard does

How the suites are split: the longest first, each to the shard with the least time so far (the times below,
seconds on a windows-latest runner; a suite not listed counts as $Unknown seconds), ties in ordinal order of the
names. A fixed rule on fixed numbers: the same commit always gives the same shards. When a shard nears the
jobs' limit, update the times from a run's log (`Running tests\<suite>.rs` ... `finished in <s>s`) or add a
shard in ci.yml's plan job (the one place that number is written).
#>
param(
    [switch]$Plan,
    [int]$Shards = 0,
    [string]$Suites
)
$ErrorActionPreference = 'Stop'

if ($PSBoundParameters.ContainsKey('Suites')) {
    # A shard's run: the suites the plan gave it, with `--workspace` (see above).
    $mine = @($Suites.Split(' ', [StringSplitOptions]::RemoveEmptyEntries))
    if ($mine.Count -eq 0) {
        # `cargo test` with no --test would run every target: an empty shard runs nothing.
        Write-Output "no suites in this shard"
        exit 0
    }
    $cargoArgs = @('test', '--locked', '--no-fail-fast', '--workspace') + @($mine | ForEach-Object { '--test'; $_ })
    Write-Output "cargo $($cargoArgs -join ' ')"
    & cargo @cargoArgs
    exit $LASTEXITCODE
}
if (-not $Plan -or $Shards -lt 1) {
    throw "-Plan -Shards <engine tests jobs, 1 or more>, or -Suites '<names>'"
}

# Seconds each suite took in its shard on CI (run 47663586522 of slaterain/nv-rs, 2026-12-06: windows-latest,
# main after #1412: float-tolerant Diffs on the page cache, engines cheaper to build). A suite not listed (a new
# one) counts as $Unknown seconds.
$Seconds = @{
    typed_pathing = 792; typed_interface = 316; typed_shader = 230; typed_animation = 226; typed_cell_refs = 225
    typed_forms = 193; typed_ai_low_process = 118; typed_ai_process = 117; typed_anim_accum = 101
    typed_game_update = 98; typed_lights = 96; typed_dispatch = 82; typed_culling = 63; typed_ai_process_lists = 55
    typed_ai_move = 49; typed_geometry = 47; typed_draw = 39; typed_crt = 37; typed_ai_steps = 35; typed_havok = 32
    typed_setup = 31; typed_particles = 30; typed_facegen_colours = 29; typed_ai_movement = 27
    typed_ai_actor_frame = 26; typed_magic = 26; menu_tiles = 25; typed_ai_update = 25; typed_collision = 24
    typed_anim_values = 23; typed_process = 22; jip_call_arity = 20; typed_ai_middle_low_process = 20
    typed_save = 18; typed_ai_step = 16; typed_speedtree = 15; typed_anim_keys = 14; typed_hud_idle = 14
    typed_render = 14; typed_script_lines = 14; typed_facegen_coords = 13; typed_facegen_pass = 13; typed_hud = 13
    typed_facegen_matrix = 11; typed_lockfree = 11; typed_multibound = 11; typed_scripts = 10
    typed_speedtree_spline = 10; node_pool_publication = 9; typed_anim_group = 9; typed_facegen = 8; typed_fade = 6
    typed_script_params = 6; typed_script_run = 6; typed_speedtree_rt1 = 6; typed_speedtree_runs = 6
    typed_leaves = 5; typed_after_draw = 4; typed_ai_queries = 4; typed_facegen_head = 4; save_maps = 3
    typed_navmesh_edges = 3; typed_speedtree_00b23f10 = 3; typed_speedtree_rt2 = 3; par_render = 2
    capture_run_mode = 1; compact_culling = 1; havok_bodies = 1; jg_editor_ids_compile = 1; menu_mouse_move = 1
    par_bones = 1; par_manager = 1; par_tasks = 1; real_scda = 1; recursive_lock_publication = 1
    scrap_heap_publication = 1; typed_archives = 1; typed_facegen_sizes = 1; water_clip_plane = 1; xinput_pad = 1
    xnvse_inline_arguments = 1; xnvse_line_reader = 1
}
$Unknown = 300
# Shard 0 is the workspace job's share: it builds and tests every other crate and runs the lints first, about
# $WorkspaceOwn seconds more than an engine tests job spends before its first suite (run 47663586522: 29 minutes
# against 5.5), so it starts that far behind.
$WorkspaceOwn = 1400

# Cargo's own list of the workspace's test targets (tests/*.rs and any a Cargo.toml declares), by package.
$meta = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$owners = @{}
foreach ($package in $meta.packages) {
    foreach ($target in $package.targets) {
        if ($target.kind -contains 'test') {
            $owners[$target.name] = @(@($owners[$target.name]) + @($package.name) | Where-Object { $_ })
        }
    }
}
[string[]]$suites = @($owners.Keys | Where-Object { $owners[$_] -contains 'engine' })
if ($suites.Count -eq 0) { throw "the engine has no test targets" }
[Array]::Sort($suites, [StringComparer]::Ordinal)
# `--workspace --test <suite>` runs every package's target of that name: each suite must be the engine's alone.
$shared = @($suites | Where-Object { $owners[$_].Count -ne 1 })
if ($shared.Count -ne 0) {
    throw "test targets of the engine's that another package has too: $($shared -join ' ')"
}
foreach ($name in $Seconds.Keys) {
    if ($suites -cnotcontains $name) {
        Write-Output "::warning::ci-engine-tests.ps1 times a suite the engine no longer has: $name"
    }
}
foreach ($name in $suites) {
    if (-not $Seconds.ContainsKey($name)) {
        Write-Output "::warning::ci-engine-tests.ps1 has no time for the suite $($name): it counts as $Unknown s"
    }
}

# Longest first, ties in the names' ordinal order; each to the shard with the least time so far (ties: the lower
# shard); shard 0, the workspace job, starts $WorkspaceOwn seconds in.
$rank = @{}
for ($i = 0; $i -lt $suites.Count; $i++) { $rank[$suites[$i]] = $i }
$cost = { param($s) if ($Seconds.ContainsKey($s)) { $Seconds[$s] } else { $Unknown } }
$order = $suites | Sort-Object @{ Expression = { & $cost $_ }; Descending = $true }, @{ Expression = { $rank[$_] } }
$load = @(0) * ($Shards + 1)
$load[0] = $WorkspaceOwn
$of = @{}
foreach ($s in $order) {
    $best = 0
    for ($k = 1; $k -le $Shards; $k++) {
        if ($load[$k] -lt $load[$best]) { $best = $k }
    }
    $of[$s] = $best
    $load[$best] += & $cost $s
}

# Every suite in exactly one shard: the union of the shards is cargo's list, nothing twice.
$split = [ordered]@{}
$given = @()
for ($k = 0; $k -le $Shards; $k++) {
    $mine = @($suites | Where-Object { $of[$_] -eq $k })
    $who = if ($k -eq 0) { 'shard 0 (the workspace job)' } else { "shard $k of $Shards" }
    Write-Output ("{0}: {1} suites, about {2:n0} s: {3}" -f $who, $mine.Count, $load[$k], ($mine -join ' '))
    $split["$k"] = $mine -join ' '
    $given += $mine
}
$missing = @($suites | Where-Object { $given -cnotcontains $_ })
$twice = @($given | Group-Object | Where-Object { $_.Count -gt 1 } | ForEach-Object { $_.Name })
if ($given.Count -ne $suites.Count -or $missing.Count -ne 0 -or $twice.Count -ne 0) {
    throw "the shards hold $($given.Count) suites of $($suites.Count); missing: $($missing -join ' '); twice: $($twice -join ' ')"
}
Write-Output "all $($suites.Count) suites of the engine, each in one shard"

# On CI, the plan job's outputs: the number of engine tests jobs, their matrix and each shard's suites.
if ($env:GITHUB_OUTPUT) {
    $matrix = '[' + ((1..$Shards) -join ',') + ']'
    $json = $split | ConvertTo-Json -Compress
    $lines = "count=$Shards`nmatrix=$matrix`nsplit=$json`n"
    [System.IO.File]::AppendAllText($env:GITHUB_OUTPUT, $lines, [System.Text.UTF8Encoding]::new($false))
}
