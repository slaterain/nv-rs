# Handover

On 4 December 2026 the maintainer stopped day-to-day work on nv-rs. This page says where each
part of the work stands and what comes next, so that anyone can pick up an area. The rules are in
[CONTRIBUTING.md](CONTRIBUTING.md); the list of native work is
[NATIVE-BATCHES.md](NATIVE-BATCHES.md).

## 1. Where the project stands

The whole game runs on its translated code: all 47,770 functions of `FalloutNV.exe` 1.4.0.525 are
translated into Rust, and 9,518 of them also have a native Rust rewrite (38,252 left, in 628
batches, 52 of them finished; `cargo run -p nvinspect --bin native-batches -- summary` with
#1461's C runtime, #1457's magic targets, #1469's cell-041 and #1463's Gamebryo animation in).
Releases for Windows, Linux and macOS are on the
[Releases page](https://github.com/slaterain/nv-rs/releases). Bug fixes are on by
default (the "fixes" preset); the "vanilla" preset is the original. The game draws with wgpu
(Vulkan, Direct3D 12 or Metal) through a modelled Direct3D 9 device; native drawing, which skips
that device, is built but off by default (section 4). xNVSE, JIP LN NVSE and UI Organizer are
built in.

## 2. Build, test and run

- Build, run and the machine tables Windows needs: [Build and run](CONTRIBUTING.md#build-and-run).
  Players: [Play it](README.md#play-it).
- Checks before a push: [Checks](CONTRIBUTING.md#checks). Native work: step 8 of
  [How to convert a file](CONTRIBUTING.md#how-to-convert-a-file), which includes the seven
  family guards in `typed_interface`. Run them on every native batch: they check the native
  families as a whole (each address in one family, every family on at start, and no native code
  in the place of an address that an extender wraps, patches or overrides, or a fix replaces).
- Native work and reviews need a disassembler (Ghidra was used) with your own `FalloutNV.exe`
  1.4.0.525.

What those pages don't say yet:

- **Finding which part broke something.** Turn parts off one at a time: `NV_TYPED=off` (no native
  code: the translation runs everywhere), `NV_TYPED=<family>:off` (one native family) and
  `NV_PRESET=vanilla` (no fixes). If you turned native drawing on (section 4), leave
  `NV_NATIVE_DRAW` unset again. If the bug goes away, it is in that part.

## 3. Native code

Start with the [Start here](NATIVE-BATCHES.md#start-here) list of NATIVE-BATCHES.md: it names the
batches holding the functions the game calls most often, and how a crowded frame's time was shared
out (measured 2026-11-20 on an older build). Its call counts come from older builds and `write`
keeps that list as it is, so run `native-batches -- show <batch ID>` before claiming; a pull
request of its own running `native-batches -- write` brings the batches' counts up to date.

Four areas were being worked on, one batch at a time, hottest first. Here is where each stopped and
what it would have done next. `native-batches -- find <address>` names a function's batch and says
whether it has gone native since.

**AI** (the actors' per-frame AI; family `ai` in `crates/engine-typed/src/ai/`, tests
`typed_ai_*.rs`). Stopped after #1370 (the actor update's per-frame steps, 35 functions). Next:

- `Actor::Update` `00888b50` itself (`actor_update` in engine-fallout-ai `actor_p2.rs`, about 1,200
  lines; batch ai-004), split along the translation's own parts: animation speed, head target,
  face and life state, weapon sound, movement mode, position, water and sounds (swimming,
  drowning, creature sounds, splashes) and animation block flags. Fold in #1370's two leftover
  x87 steps (section 6).
- Its callees left out of #1370, because other AI test files stand in for them (rework those tests
  first): `0087f390` (ai-001), `008be940` and `008be7a0` (ai-012), `008adcb0` (ai-008), `00884f80`
  (ai-004), `0088b0a0` (unplaced-b-009), `0088b0c0` (cell-050).
- `008b39f0` is overridable: keep calling it with `e.call`.

**Animation and physics** (families `animation`, `anim_keys` and `havok`; tests `typed_anim_*.rs`,
`typed_animation.rs`, `typed_havok.rs`). Stopped after #1369 (the animation group record, 42
functions). Next:

- `Animation::Update` `00491180` and the rest of engine-fallout-cell's `animation.rs` (batches
  cell-001 and cell-002, 160 functions left). The game update work had the same function at the
  top of its list: one batch, for whoever claims it.
- `PlaySounds` `004eef00` (cell-007).
- Havok: `00d72190` (havok-073), `00db4180` (havok-063), `00da4aa0` (havok-048). These are not the
  functions of the open Havok pull request #1361.
- The animation group's note parser `005f3a20` (cell-027) runs only while loading: it comes
  later.

**Game update** (stage U of the frame: scripts, the player, quests, the loaded cells' per-frame
update; family `game_update` in `crates/engine-typed/src/game_update/`, test
`typed_game_update.rs`). Stopped after #1367 (the cells' per-frame 3D update, the animation step
and change marking, 31 functions). Next, by how often a recording of the street called them (call
counts, not timings):

- the distant terrain's per-frame walk `006fa6a0`, `006fa6d0`, `006fa820`, `006fa860` (env-004);
- the task queue's push and run, `006c61b0` (unplaced-a-010) and `0087b990` (misc-017);
- `00629ab0` (env-006), `00822780` (magic-009), `00561440` (cell-038), `0056d5b0` (cell-041);
- the cell's world space getter `0054ddd0` (cell-033) and `005497a0` (cell-032), once the other
  families' test worlds stop standing in for them.

**Scene** (the render set-up, culling and the scene graph update; family `scene` in
`crates/engine-typed/src/scene/`, tests `typed_dispatch.rs` and
`crates/engine/tests/typed_dispatch/`). Stopped after #1373 (batch 11, 27 functions in
`scene/frame.rs`: list steps, getters, counted pointer stores, the culling processes' destructors,
the renderer's size, the camera's viewport, the image space textures). The alpha grouping pair
`00b63500` and `00b63090` (bs-028) stays by address: the parallel culling walk takes it over, and
its test failed when the pair joined the family. Next, by calls a frame estimated from the street's
2026-11-16 profile:

- the form type getter `00401170` (unplaced-a-002), about 1,500 calls a frame;
- the empty debug print `00a29680` (gamebryo-049), about 280;
- 20 calls by address to batch 11's functions are left in other families (process lists, compass,
  HUD idle, reflection target, draw packing, shader tasks, zero vector, the tile walk; among them
  `007d6bb0`, `00891170`, compass's `0057cbe0` and the float array destructor `006db720`), and 92
  to batch 10's (game_update 21, interface 15, pathing 12, ai 11, extra data 7, draw 7, facegen 6,
  then smaller groups). Most name the address through a constant, so search for the addresses in
  the entry rows of `scene/mod.rs`. They behave the same, since the calls are routed to the scene
  code; switch them to direct calls when you touch those files;
- `UpdateBSTreeNode` `0066c160` (env-016);
- the angle helpers `004b13c0`, `004b1480`, `004b15e0` (forms-012).

**What the batches taught.** Take every call address from the executable's CALL at that site, and
check it is a function start. A test world needs the executable's real shapes: a stand-in for a
function that removes, inserts or advances must do it (one that did not made a test loop forever),
a getter's stand-in answers an object or 0, and every constant the code multiplies by must be in
memory (a missing one read as 0 turned every matrix into the identity and hid a fault). Add a
"reach" test showing every branch is taken. For x87 floats, a value the executable loads with
`FLD` is read with `x87_load32` (which quiets a signalling NaN), a memory operand with `x87_m32`.
When a planted fault survives, find out why before calling the tests good, and never commit while
a fault is planted.

**Contributors' native pull requests.** Pathfinding is native. #1359, which gathers 18 earlier
pull requests (#1271, #1306 to #1317, #1324, #1326, #1327, #1346 and #1352), went in on top of
#1388 (95 unplaced functions, 78 of them in pathfinding). Thirteen of its natives wait for tests
that reach their main paths (section 6). Havok and the C runtime (#1361) is still open. #1361's
second review found it not ready: making `operator new` (`00401000`)
native trips the one-side-only guard in suites that put their own stand-in there (three tests of
`typed_ai_low_process` fail), seven callers still call converted functions directly, and its
fixtures leave four of the game's paths uncompared (`updateCollisionFilterOnEntity`'s kept pair,
`getClosestPoints`' broad-phase loop, which runs once, `addConstraint` adding an action not yet
in a world, and the SSE2 `log10` core, which runs on zeroed tables). SpeedTreeRT is native: its
first half in #1368, its second half (`speedtree-007`) in #1380, and the rest of SpeedTree
(`speedtree-001`, `-002`, `-003`, `-005` and `-008`, 314 functions) with #1424, so all 732 of its
functions are native. #1391 made the tests cheaper to
run: on its author's fork a full CI run went from 12.6 to 3.6 Windows runner-hours.

## 4. Renderer: taking Direct3D 9 out

The game's drawing code still calls a modelled Direct3D 9 device, which turns each call into wgpu
work on the render side. Stage by stage, those calls are replaced by "native" ones that go straight
to the renderer. Native drawing is off by default: it was on from #1336 until the final release,
which turned it off because the stutter question below was never settled. With `NV_NATIVE_DRAW=1`
it takes effect whenever wgpu alone draws, the drawing stream isn't being recorded
(`NV_D3D9_RECORD`) and the experimental world-draw thread (`NV_DRAW_THREAD`, `bWorldDrawThread`,
off in every preset) is off. The launcher's "Drawing thread" row (`bRenderThread`) is another
thread and doesn't affect it. `NV_NATIVE_DRAW_CHECK=1` stops a run at any use of the old
interface, which is how each stage was checked in play.

Done: stage 0, one executor for every draw (#1245, #1259); stage 1, the world draw (#1264, #1267,
#1268, #1272, #1273, #1276); stage 2, shadows, water, first person and the extra scenes (#1278,
#1282, #1286); stage 3, image space, 3D menus, the interface, loading screens and movies (#1290,
#1297); stage 4's shaders and vertex declarations (#1303), vertex and index buffers (#1319) and
textures (#1371; made natively only with both `NV_NATIVE_DRAW=1` and `NV_NATIVE_TEXTURES=1`,
off by default until the stutter question below is settled). Comments in the drawing code cite
sections of a design note ("DESIGN F", "B.10") that was never added to the repository; the
descriptions of the pull requests above hold what each stage built.

What is left, in order, one small pull request each:

1. **Native drawing and textures on by default**: settle the stutter question below with a quiet
   A/B and stepped picture runs, then turn native drawing back on, and textures after it, each in a
   small pull request.
2. **Render targets and depth surfaces** (PR 4.4): rendered textures, `CreateRenderTarget`,
   `CreateDepthStencilSurface`, `StretchRect`, `ColorFill`, `UpdateTexture`,
   `GetRenderTargetData`, and the read-backs (save-game screenshots, the local map, JIP's minimap).
   Name every caller in the executable first. #1371's texture creation in engine-core's
   `native_draw` refuses render targets and depth textures: that is where this starts. The
   read-backs then copy from the renderer. Also left from 4.3: `00e8fe10`'s texture stays on the
   device, because its one caller, `00e8ff60`, queries and releases it through the old interface.
3. **Queries** (PR 4.5): the sun glare's occlusion query and the decals' event query.
4. **Start-up** (PR 5.1): the renderer made natively. Open choice: the same fixed graphics-card
   answers on every machine (today Windows uses captured ones), which would retire the adapter
   capture tool. #1344 shows why they matter: a software driver's name turns off one of the
   game's shaders.
5. **Present, reset, alt-tab, gamma, device lost** (PR 5.2). Open choice: removing the real
   `d3d9.dll` backend (and the `real,wgpu` tee) means cards with neither Vulkan nor Direct3D 12 no
   longer run the game.
6. **Removal** (PR 6.1): delete the device model, `d3d9-stream` and the Direct3D 9 side of
   `d3d9-wgpu`. Then (PR 6.2) packet recording and replay replace `NV_D3D9_RECORD` and
   `record_compare`.

Stage 4's pull requests follow one pattern: name the callers in the executable, make the object
through the platform layer's model, give the old object a table that traps every call, and test
three things per kind (the native object answers as the device's own; the old interface traps;
without the check the run goes on).

**The open stutter question.** In an A/B on a busy machine, both runs with everything native
(textures included) stuttered more in Doc Mitchell's house than both runs with native drawing off
(83 and 141 hitches against 9 and 1), although typical frames matched. The hitch lines named no
texture creation, lock wait or shader compile; whole stages ran long. Texture creations are not
timed, so they are not ruled out. To settle it:

- time texture creations in the hitch log;
- on an otherwise idle machine, load the same save in Doc Mitchell's house and walk the same path
  out to the Goodsprings street, three runs each with `NV_NATIVE_DRAW=1`, with `NV_NATIVE_DRAW=1`
  and `NV_NATIVE_TEXTURES=1`, and with neither (the default), interleaved. Compare the `hitch:`
  lines in the game log (or `hitches.txt` in an F12 report) for the time in Doc's house, by the
  cause each names, and check that each textures-on run printed its `NV_NATIVE_TEXTURES (on)` line;
- compare pictures too: load the save and leave the controls alone, so every run shows the same
  view at the same frame numbers. Use stepped threads (`bSteppedThreads=1`) with `NV_SHOT=<folder>`
  and the same `NV_SHOT_LIST` frame numbers in each run, off against on, with an off-against-off
  control.
  `NV_NATIVE_DRAW_CHECK`'s "0 differed" count covers draws, not texture contents.

If native drawing stutters no more than the old way, turn it on by default in a small pull request
(engine-core `native_draw::wanted`: `parse_wanted` instead of `parse`; update engine-platform's
`native_drawing_is_off_by_default_and_follows_its_switch`), then textures the same way
(`native_draw::textures_wanted`).

## 5. Fixes and crashes

**The crash and leak fixes row** (#1039): `NV_CRASH_FIXES`, `[nv-rs Fixes] bCrashFixes`, on in
the fixes preset, off in vanilla. It is made of parts, one per fix, each with its own key
(`bCrashFix...`) and variable (`NV_CRASH_FIX_...`) that win over the row; the launcher's "Fixes
one by one" list shows them after the row. The code is in `crates/host/src/crash_fixes/`
(`menus.rs` holds the first seven: inventory, containers, repair, companion wheel). Fixes for other
systems were planned as their own pull requests on this row; none is open yet. A new part:

- traces its cause in the executable at named addresses, and is written from the executable only
  (see [What can and can't be accepted](CONTRIBUTING.md#what-can-and-cant-be-accepted));
- registers nothing when it is off, so the game runs as the original;
- registers its own functions at its addresses only, each listed in
  `crates/engine-core/data/overridable.tsv`; where the function is native, it turns on a guard in
  the native code instead (a function registered over a native one sends its whole family through
  calls by address);
- makes translations that called the function directly call it by address;
- adds its key to `crates/host/data/game_ini.tsv` and regenerates `distribution/nv-rs-sections.ini`
  with `scripts/game-ini-sections.sh`;
- has tests for three cases: unfixed, the game stops where the executable does; fixed, it does the
  specified thing and nothing else; cases that must not change give the same answers either way.

**Open crash reports** (public issues):

- #1344: loading a save stops on machines with no graphics card, where the Direct3D 9 driver is
  Microsoft's software renderer. The game turns one shader off for driver names it doesn't know,
  then uses it. Draft fix: #1351.
- #1283: Quit hangs on Linux. Not reproduced on main (Linux under WSL, software Vulkan, with and
  without sound); the reporter's scripted runs fit the game's confirmation boxes. Their first case
  (the pause menu's Quit after several minutes outdoors, Tale of Two Wastelands, NVIDIA under
  Wayland, release 1.0.1) is untested. The reply on the issue asks the reporter to try it with the
  next release (now 1.1); what would help most is that run's log and a backtrace of the stopped
  process (`gdb -p <pid> -batch -ex 'thread apply all bt 40'`). While looking into it, the Credits
  screen once crashed in a race, fixed by #1366, and once hung inside the software Vulkan driver
  itself (lavapipe), with no lock of nv-rs's involved; that hang was not chased.
- #1115: the game doesn't start for one player since 1.0 (the pre-release works for them). Their
  logs are attached and not yet answered; one shows wgpu drawing with Microsoft Basic Render
  Driver (no graphics card driver in use).
- Not crashes: #376 (GOG's older build 12010 is refused; the current GOG build works since #764),
  #402 (frame rate drops after alt-tab), #318 (OBS Game Capture glitches in borderless
  fullscreen).

## 6. Known gaps from reviews

Lows and nits that reviews of merged pull requests found, and that no one has fixed yet. Each is
small; none changes what a player sees.

- #1367, `crates/engine-typed/src/game_update/cells.rs`: no test reaches the in-place answer for
  slot 0x1e0 holding `00567050`.
- #1367, `crates/engine/tests/typed_game_update.rs`: `00451010` and `00552380`, read in place, are
  missing from `CF_IN_PLACE`, so the wrap guards don't check them.
- #1367, engine-fallout-cell `tesobjectcell_p2.rs` and `tesobjectrefr_p2.rs`: the translation fixes
  in `fn_00551890` and `fn_00567050` have no regression tests of their own.
- #1367, `crates/engine-typed/src/game_update/cell_frame.rs`: four floats the executable loads with
  `FLD` are read with `x87_m32` instead of `x87_load32`.
- #1367, the same file: the doc paragraph on the reference's fields and slots lands on `FORM_FLAGS`.
- #1367, the same file: only a source search checks the xNVSE seam `005518a5`'s argument and
  position (`on_site_for_test` in `cf_world` would let the Diffs compare it).
- #1370, engine-fallout-ai `actor_p2.rs`: `fn_00885560` works the water depth out in doubles where
  the executable rounds the subtraction to 24 bits, and no test separates them (water 0.001, z -100,
  height 137 does).
- #1370, `crates/engine/tests/typed_ai_steps.rs`: `0088b070`'s zero-flag branch (clearing +0x6c)
  never runs in its Diff.
- #1370, `crates/engine/tests/typed_ai_process_lists.rs`: not run on #1370's branch, though it runs
  two translations #1370 changed.
- #1370, engine-fallout-ai `highprocess_p3.rs` and `actor_p2.rs`: two x87 steps left in
  translations (`008dafd0`'s distance limit product; the z pushed raw to `00885560`).
- #1369, `crates/engine/tests/typed_anim_group.rs`: the test world's category 11 has no names (its
  column overlaps the next row's first), so a cap in `set_type` widened from five to six would
  still pass.
- #1369, engine-fallout-cell `tesanimgroup.rs`: `sounds` locals in `005f4bd0` and `005f4c00` hold
  the items; no unit test pins the note parser's call of `005f38d0`.
- #1369, `crates/engine-core/src/typed/diff.rs`: under `allow_nan_payloads`, words such as
  0x7fffffff (`i32::MAX`) still read as NaNs and hide the word below, in memory and call arguments
  as well as behind a stack word.
- #1385, the same file: under `allow_nan_payloads`, words from 0xffb70000 up that differ only in
  bits 19 and 22 compare alike, so -1 reads like 0xffbfffff, 0xfff7ffff and 0xffb7ffff. The
  option's doc says small negative integers are kept, and the tests show the merge only as a NaN
  quieted into one (0xffbf1234 against 0xffff1234), not as an integer meeting a NaN-like word;
  `canonical_nans`' note that it follows `reads_as_float` no longer holds for those words.
- #1380, `crates/engine/tests/typed_speedtree_rt1.rs`: the `construct_instance` fixture gives only
  +0x1C a signalling NaN, so a plain word copy of +0x20 to +0x28 would pass.
  `typed_dispatch/scene_trees.rs` lost its leaf and billboard alpha rows that cross a byte.
- #1384, `startmenu/pause_backdrop.rs`: the tests cover only the size arithmetic. Nothing runs the
  mesh rebuild, checks that the original arrays stay untouched or that a second opening changes
  nothing, and there is no row on and off test as `fader_cover.rs` has. The code sits in the
  StartMenu translation unit (marked as a fixes-preset row) instead of `crates/host`.
- #1381, `crates/engine-platform/src/dinput.rs`: a buffered mouse gets button events but no motion
  events. The game buffers only the keyboard, so nothing reads them today.
- #1039, `crates/host/src/crash_fixes/mod.rs`: says each part is reached "on every path", but four
  direct calls remain, on paths that don't need their part.
- #1039, `crates/nv-launcher/src/settings.rs`: `pending_line`'s comment says a row with no line
  follows the preset; a crash fix part follows its row.
- #1364, `crates/host/src/half_loaded_move.rs`: "only the scratch then holds" the new form (any
  form whose saved data names the same id gets it too); the module docs give the character
  controller data to middle-high processes too, and leave out the branch for a creature named Lily.
- #1366, `crates/engine-platform/src/d3d9real.rs`: the host's every-frame Present count now takes
  the device lock and can wait for another thread's device call (rare, not measured).
- #1366, `crates/host/src/hitch_log.rs`: no test runs the host's per-frame logs with real threads,
  and release builds don't check the device lock.
- #1365, `NATIVE-BATCHES.md`: the Overridable column of ai-003, interface-003, -006, -008 and -017
  trails `overridable.tsv` since #1039 (a refresh fixes it).
- #1365, `crates/nvinspect/src/native_batches.rs`: `show` and `summary` present a batch whose files
  moved as finished; the refusal's remedy (point the batch at its new files) can't work when
  functions move to another crate or a translation is deleted.
- #1365, `CONTRIBUTING.md`: two lines of the "Where to help" paragraph run to 115 and 161
  characters (the rest wraps at 100).
- #1371, engine-core `native_draw.rs` and engine-platform `d3d9resource.rs`: no picture comparison
  of native textures against the old way yet, and the off path costs a little more than the "one
  load" that `native_draw.rs`'s comments (`texture_call`'s among them) say.
- #1388, `crates/engine/tests/typed_pathing.rs`: no navmesh bounds test puts a point exactly on a
  bound, so `contains` and `offset` in `navmesh_bounds.rs` would pass with `<=` changed to `<`.
- #1388, `crates/engine-typed/src/forms/package_record.rs`: swaps the duration word's bytes itself,
  where `navmesh_bounds.rs` calls `00401080` by address for the same thing.
- #1391, `crates/engine-core/src/typed/diff.rs`: the page-hash cache is bounded by pages, not
  bytes. At worst it holds 4,096 pages with 4 contents each, 64 MiB per test thread.
- #1391, `crates/engine/tests/typed_interface/arena.rs`:
  `seeded_bytes_are_the_words_written_one_by_one` checks the four blocks' bytes but not where the
  world writes them, so swapping the two 1 MB blocks would pass.
- #1359, `crates/engine-typed/src/pathing/`: thirteen natives stay unregistered until tests reach
  their main paths. Ten are the detailed path build (`006ca0e0`, `006ca500`, `006ca850`,
  `006caa40`, `006cac90`, `006cb050`, `006cb950`, `006cc5e0`, `006cde50`, `006ce2d0`), which its
  `pb26` tests don't reach; the others are `006d3b40`, `006d4120` and `006d4570`. Also unregistered:
  13 natives in `obstacle.rs` and 26 in `location.rs` that no test reaches, and about 100 older
  copies superseded when #1352's layout was kept. Give them tests or delete them.
- #1359, `crates/engine/tests/typed_pathing.rs`: fixtures that leave paths uncompared.
  `slos_is_goal_node` never runs the request-points loop or the closest-node update.
  `mc_get_node_connections` runs only with a maximum distance of 0, `pov29_walk_arc_fits` only with
  direction 0 (and only on the other threads' word), and `manager_update` with no tasks queued.
- #1359, the same family: `smoother_pov.rs` calls seven natives by Rust path instead of through
  `typed_call!`. Some float chains (`smoother_pov.rs`, `search_flee.rs`, `los.rs`) are worked out
  in doubles and narrowed once. That equals the x87 on the pathing threads' 53-bit word, but on the
  main thread a stored float can differ by one unit in the last place, and the tests allow that.
- #1359, engine-fallout-pathfinding: about 310 translation sites in 17 files still call registered
  natives by Rust path, so the callee's translation runs where its native should (the same
  behaviour). About 290 of them are inside translations of registered natives, so they run only
  with the family off (the most in `pathingsolution.rs`, `pathsmootherpov.rs`,
  `teleportdoorsearch.rs`, `pathinglosgridmap.rs`, `navmeshpovsearch.rs` and `navmesh_util.rs`).
  Most of the about 20 that run in play are in `navmeshsearch.rs`, inside the translations of
  `006a6b70`, `006a6ef0` and `006a6fa0`, which have no native registered.
  Two `navmesh_util.rs` callees, `0069b6d0` and `006967c0`, are listed as plain callees in the
  tests instead. Others are `pathfind.rs` (`006d5320`) and `pathbuilder.rs` (`006cdb40`,
  twice). `006cdb40` takes a location by value, so its call by address needs the 0x28-byte copy
  on the stack. In `navmeshrender.rs`, two calls to `006a5ec0` name the translation directly.
  `pathsmootherpov.rs` passes `fn_006b3180` and `fn_006b31a0` as values.
- Three `typed_pathing` tests take about an hour or more each in a debug build: `pov29_run`,
  `b28_draw_arc` and `b28_run_pov_search`. They pass. The time goes to the Diff harness: under a
  float tolerance (`float_ulps`) it walks all mapped memory at every logged call, without the
  page-hash cache the exact comparison uses. In `b28_run_pov_search` a run takes about 60 ms under
  the other threads' word and about 8 s under the main thread's word, the half that has the
  tolerance. CI doesn't run engine's integration tests. Caching that walk by page would make all
  three quick.
- `typed_pathing`'s `reregister_moved` never reaches `006c4d30`'s delay check: every position its
  word input gives reads as a float too small to count as moved. Only
  `reregister_moved_delay_at_thread_precision` compares the path where an obstacle is due.
- In the `b28_` tests of `typed_pathing`, the vertex-handle lists (vtable `0106b460`) get their
  buffer from the shared allocate stand-in, 4 bytes per element where an element is 8. Both sides
  share the buffer, so it can't fail a test falsely, but a third handle would land past it. An
  allocate slot of 8 bytes per element for that vtable would fix it.

## 7. How changes get reviewed and merged

`main` changes only through pull requests, squash-merged after an independent review.
[Reviewing pull requests](CONTRIBUTING.md#reviewing-pull-requests) is the checklist every review
used; [Pull requests](CONTRIBUTING.md#pull-requests) and
[Batches for native code](CONTRIBUTING.md#batches-for-native-code) say what a pull request must
bring. Lows and nits a review leaves at merge go into the author's next pull request; section 6
lists the ones no one has picked up yet.

Open pull requests at the time of writing, besides the native ones in section 3: draft
fixes #1341, #1342 and #1351, and script extender work #910, #911, #951, #1005, #1008, #1009,
#1015 and #1019.
