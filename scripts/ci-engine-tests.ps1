<#
The engine's integration suites (crates/engine/tests, one test binary each) split over CI's parallel Windows
jobs (.github/workflows/ci.yml): together they took more than the 6 hours GitHub gives one job (main's runs were
cancelled from 2026-11-27 on). ci.yml's plan job works the split out once (-Plan) and hands each job its list:
the "engine tests" jobs take shards 1 and up, and the workspace job shard 0, a smaller share after its own work.
Nothing is left out: the suites come from cargo's own list of the engine's test targets, each one goes to
exactly one shard, and a suite the table below doesn't name (a new one) is given to a shard too. A shard runs
its suites as the single job did: the same `test` profile (debug assertions and overflow checks on) and
`--workspace`, so the dependencies' features are the whole workspace's (xNVSE's and JIP's `test-support`, which
other crates' tests turn on, among them).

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

# Seconds each suite took in its shard on CI (run 46432453855, 2026-11-30: windows-latest, the Diff sides' engines
# from the kept function table). A suite not listed (a new one) counts as $Unknown seconds.
$Seconds = @{
    typed_interface = 6406; typed_cell_refs = 3543; typed_shader = 2460; typed_ai_process = 1744
    typed_forms = 1615; typed_animation = 1464; typed_ai_process_lists = 1333; typed_setup = 1101
    typed_ai_low_process = 1030; typed_lights = 937; typed_draw = 667; typed_dispatch = 655; typed_geometry = 609
    typed_hud = 608; typed_facegen_pass = 590; typed_pathing = 546; typed_culling = 538; typed_navmesh_edges = 519
    typed_process = 474; typed_hud_idle = 455; typed_script_lines = 408; typed_facegen_colours = 395
    typed_save = 350; typed_facegen_coords = 349; typed_facegen = 313; typed_ai_actor_frame = 299
    menu_tiles = 255; typed_ai_middle_low_process = 212; typed_facegen_matrix = 200; typed_multibound = 161
    typed_crt = 144; typed_particles = 142; typed_collision = 138; typed_anim_keys = 128; typed_script_run = 110
    typed_scripts = 103; typed_lockfree = 68; typed_render = 68; typed_script_params = 67; typed_game_update = 64
    typed_facegen_head = 54; typed_fade = 38; typed_after_draw = 36; typed_ai_queries = 32; jip_call_arity = 28
    typed_leaves = 27; save_maps = 26; node_pool_publication = 11; typed_archives = 6; par_render = 2
    typed_facegen_sizes = 2; capture_run_mode = 1; compact_culling = 1; havok_bodies = 1
    jg_editor_ids_compile = 1; menu_mouse_move = 1; par_bones = 1; par_manager = 1; par_tasks = 1; real_scda = 1
    recursive_lock_publication = 1; scrap_heap_publication = 1; water_clip_plane = 1; xinput_pad = 1
    xnvse_inline_arguments = 1; xnvse_line_reader = 1
}
$Unknown = 300
# Shard 0 is the workspace job's share: it builds and tests every other crate and runs the lints first, about
# $WorkspaceOwn seconds more than an engine tests job spends before its suites (run 46432453855: 43 minutes
# against 4), so it starts that far behind.
$WorkspaceOwn = 2300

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
