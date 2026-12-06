# Native batches

<!-- Written by `cargo run -p nvinspect --bin native-batches -- write` (crates/nvinspect/src/native_batches.rs). A rerun keeps every batch's ID and files, the "Start here" list and the "Earlier claim" column, refreshes the counts and adds new batches at the end of a crate's table. Edit only the list and that column by hand (and a batch's files when `write` asks for it). -->

Every function of `FalloutNV.exe` is translated into Rust, and each is being rewritten as native
Rust ([Turning the game native](CONTRIBUTING.md#turning-the-game-native)). This file splits every
function that has no native version yet into numbered batches. A batch is what you claim and what
one pull request converts: 30 to 100 functions of one crate, as one file, a slice of a big file (its
first and last address), or several small files of one folder (running on into the next folders
when a folder ends with fewer than 30; a crate's last few can be fewer than 30).

- **Pick a batch.** [Start here](#start-here) lists the batches with the hottest functions still
  without a native version; the tables below hold every batch, crate by crate.
- **See its functions.** From the repository's top folder,
  `cargo run -p nvinspect --bin native-batches -- show <batch ID>` lists the functions of the batch
  still without a native version (address, file, function). The counts here are from the last
  refresh, so run it first: if it lists nothing, the batch was finished since. `summary` gives the
  counts per crate; `find <address>` names the batch that holds a function.
- **Claim it.** Search the issues for its ID. If no open issue claims it, open one titled
  `Native: <batch ID>` with `Claiming this` and your branch name. One open claim per person; the
  rules are in [Batches for native code](CONTRIBUTING.md#batches-for-native-code).
- **The columns.** *Files*: from the crate's `src` folder; a name alone is in the folder of the file
  before it, and a range is a slice's first and last address. *Left / at creation*: functions still
  without a native version, and how many the batch had when it was made (*done* when none is left).
  *Overridable*: functions left in it that a fix or a built-in extender may replace
  (`crates/engine-core/data/overridable.tsv`): call those with `e.call` and keep their extender
  checks ([How to convert a file](CONTRIBUTING.md#how-to-convert-a-file), step 3). *Earlier claim*:
  an open issue from before batches that claims one of its files; that claim still holds, so ask
  there first.
- **Refreshing.** `cargo run -p nvinspect --bin native-batches -- write` refreshes the counts; do it
  in a pull request of its own, not in a batch's (they would conflict). Batch IDs and files never
  change, and functions that no batch covers go into new batches at the end of their crate's table.
  If a batch has lost functions (a file renamed, split or moved), `write` writes nothing and names
  the batch and the file: change that batch's files here to where its functions are now, then run
  it again.

At the last refresh: 47,770 translated functions, 6,648 of them native, 41,122 left, in 628 batches (18 done).

| Crate | Translated | Native | Left | Batches | Done |
| --- | ---: | ---: | ---: | ---: | ---: |
| [`engine-bs`](#engine-bs) | 4,274 | 499 | 3,775 | 55 | 0 |
| [`engine-core`](#engine-core) | 840 | 62 | 778 | 13 | 0 |
| [`engine-fallout-ai`](#engine-fallout-ai) | 4,856 | 504 | 4,352 | 67 | 0 |
| [`engine-fallout-cell`](#engine-fallout-cell) | 4,173 | 1,099 | 3,074 | 50 | 0 |
| [`engine-fallout-env`](#engine-fallout-env) | 1,134 | 36 | 1,098 | 17 | 0 |
| [`engine-fallout-facegen`](#engine-fallout-facegen) | 949 | 38 | 911 | 15 | 0 |
| [`engine-fallout-forms`](#engine-fallout-forms) | 4,811 | 678 | 4,133 | 61 | 0 |
| [`engine-fallout-interface`](#engine-fallout-interface) | 2,718 | 744 | 1,974 | 34 | 0 |
| [`engine-fallout-magic`](#engine-fallout-magic) | 1,153 | 117 | 1,036 | 17 | 1 |
| [`engine-fallout-misc`](#engine-fallout-misc) | 1,275 | 81 | 1,194 | 18 | 0 |
| [`engine-fallout-pathfinding`](#engine-fallout-pathfinding) | 1,792 | 1,595 | 197 | 23 | 13 |
| [`engine-fallout-script`](#engine-fallout-script) | 1,553 | 77 | 1,476 | 24 | 0 |
| [`engine-fallout-unplaced-a`](#engine-fallout-unplaced-a) | 1,070 | 166 | 904 | 12 | 1 |
| [`engine-fallout-unplaced-b`](#engine-fallout-unplaced-b) | 2,269 | 56 | 2,213 | 34 | 0 |
| [`engine-gamebryo`](#engine-gamebryo) | 5,149 | 356 | 4,793 | 64 | 0 |
| [`engine-havok`](#engine-havok) | 9,022 | 122 | 8,900 | 116 | 0 |
| [`engine-speedtree`](#engine-speedtree) | 732 | 418 | 314 | 8 | 3 |
| All | 47,770 | 6,648 | 41,122 | 628 | 18 |

## Start here

<!-- start-here -->
These batches hold the functions still without a native version that the game called most often,
chosen from two measurements on the Goodsprings street. Every call to a function without a native
version goes through the slow call-by-address path, so these are where native code saves the most.
Calls a frame:

- **[A]** street just after loading in, play build of 2026-11-25 (main `a5e3eba87`): calls made by
  address on the main thread, into the function or from it.
- **[B]** street, profiling build of 2026-11-16 with every native family on: calls to and from the
  function that would become plain Rust calls if it were native, main and AI threads together.

None of these functions had a native version on main `ceda8be8c` (2026-12-04).

| Batch | Functions | File | Calls a frame | Runs on |
| --- | --- | --- | ---: | --- |
| pathfinding-006 | `006c3640` | `navmeshobstaclemanager.rs` | 20,849 [B] | AI threads |
| unplaced-a-010 | `006c62d0` | `unplaced/run_006c62d0.rs` | 10,031 [B] | main and AI threads |
| magic-013 | `00408860` | `effectsetting.rs` | 3,865 [B], 448 [A] | main and AI threads |
| env-004 | `006fa860`, `006fa6d0`, `006fa820` | `run_006fa6a0.rs` (distant terrain) | 1,522, 1,233, 653 [B] | main |
| cell-024 | `00455490` (overridable) | `tes.rs` | 1,996 [B], 1,004 [A] | main |
| pathfinding-013 | `006d9480` | `pathfind.rs` | 1,389 [B] | AI threads |
| pathfinding-003 | `00697810` | `navmesh_util.rs` | 1,155 [B] | main and AI threads |
| unplaced-a-002 | `00406d90` | `unplaced/run_00406cc0.rs` | 861 [A] | main |
| cell-041 | `0056d5b0` | `tesobjectrefr_p3.rs` | 649 [B] | main and AI threads |
| misc-017 | `0087b990` | `taskqueueinterface.rs` | 639 [B] | main |
| forms-028 | `0057d0a0` | `run_0057d090.rs` | 615 [A] | main |
| unplaced-a-003 | `0045cb90` | `unplaced/run_0045cb90.rs` | 568 [A] | main |
| forms-019 | `0047ebf0` | `run_0047ea30.rs` | 528 [B] | main and AI threads |
| env-003 | `006fea70` | `bgsterrainnode.rs` | 524 [B] | main |
| cell-043 | `005723b0` | `tesobjectrefr_p4.rs` | 522 [B] | main and AI threads |
| pathfinding-004 | `006b7f20` | `navmeshinfomap.rs` | 496 [B] | main and AI threads |
| ai-054 | `00967350` | `playercharacter_p3.rs` | 493 [B] | AI threads |
| env-001 | `006f5840` | `bgsdistantobjectblock.rs` | 493 [B] | main |
| cell-033 | `0054da20` | `tesobjectcell_p2.rs` | 485 [B] | main and AI threads |
| script-017 | `005d43c0` | `tesscriptfunctions_p6.rs` | 428 [A] | main |
| env-017 | `006694e0` | `bstreemodel.rs` | 413 [A] | main |

Loading the street also called the C runtime's string and locale helpers several hundred times a
frame [A] (core-001, core-002, core-012, core-013), and the archive, file and model readers
(bs-050, bs-052, cell-018, gamebryo-021, gamebryo-049).

Where a crowded street frame went (measured 2026-11-20 on a play build of that day; shares only):
the world draw about 30%, the render set-up (culling, shadow and light lists) about 25%, the game
update (player, scripts, scene graph, the Havok step) about 14%, the actors' AI on the main thread
about 13%, the per-actor tasks and animation about 12%, the rest about 5%.
<!-- /start-here -->

## engine-bs

Files are under `crates/engine-bs/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| bs-001 | `units/bsaudio/bsaudio.rs` | 62 / 62 | 0 |  |
| bs-002 | `units/bsaudio/bsaudiomanager.rs` 00ad9060-00adeff0 | 73 / 73 | 0 |  |
| bs-003 | `units/bsaudio/bsaudiomanager.rs` 00adf080-00ae9150 | 73 / 73 | 1 |  |
| bs-004 | `units/bsaudio/bssoundhandle.rs` | 34 / 34 | 2 |  |
| bs-005 | `units/bsaudio/bsgamesound.rs`, `bsxenonaudio.rs`, `bsxenonaudiolistener.rs`, `run_00ad8790.rs`, `run_00ae91f0.rs`, `run_00aea020.rs`, `run_00aea4d0.rs`, `run_00aea5c0.rs`, `run_00aea770.rs` | 61 / 61 | 0 |  |
| bs-006 | `units/bscore/abstractheap.rs`, `bsblockmemheap.rs`, `bscoremessage.rs`, `bsperformancetimer.rs`, `bsprecisiontimer.rs`, `bsrandom.rs`, `bsreadwritelock.rs`, `bsthread_xenon.rs`, `bstimer.rs`, `memorymanager.rs`, `memorypool.rs`, `oei_io_thread.rs`, `run_00aa43a0.rs`, `run_00aa45a0.rs` | 93 / 93 | 13 |  |
| bs-007 | `units/bscore/run_00aa4960.rs`, `run_00aa4d30.rs`, `run_00aa50f0.rs`, `run_00aa5fc0.rs`, `run_00aa6120.rs`, `run_00aa6590.rs`, `run_00aa6680.rs`, `run_00aa7030.rs`, `run_00aa7810.rs`, `run_00aa8ca0.rs`, `scrapheap.rs` | 92 / 92 | 10 |  |
| bs-008 | `units/bscore/zerooverheadheap.rs`, `units/bsdevices/xcontrols.rs`, `xgamerprofile.rs`, `units/bsmain/bsblastnode.rs`, `bsbound.rs`, `bscompoundfrustum.rs`, `bscullingprocess.rs`, `bsdamagestage1.rs`, `bsdebrisnode.rs`, `bsdecalpvextradata.rs` | 85 / 85 | 0 |  |
| bs-009 | `units/bsmain/bsfurnituremarker.rs`, `bsmasterparticlesystem.rs`, `bsmultibound.rs`, `bsmultiboundaabb.rs`, `bsmultiboundcapsule.rs` | 90 / 90 | 0 |  |
| bs-010 | `units/bsmain/bsmultiboundnode.rs`, `bsmultiboundobb.rs`, `bsmultiboundroom.rs`, `bsmultiboundshape.rs`, `bsmultiboundsphere.rs`, `bsninode.rs` | 100 / 100 | 0 |  |
| bs-011 | `units/bsmain/bspsysarrayemitter.rs` | 33 / 33 | 0 |  |
| bs-012 | `units/bsmain/bsocclusionplane.rs`, `bsocclusionquery.rs`, `bsparalleltaskmanager.rs`, `bsparentvelocitymodifier.rs`, `bsparticlesystemmanager.rs`, `bspolygon.rs`, `bsportal.rs`, `bsportalgraph.rs` | 94 / 94 | 0 |  |
| bs-013 | `units/bsmain/bspsysmultitargetemitterctlr.rs`, `bspsyssimplecolormodifier.rs`, `bspsysstripupdatemodifier.rs`, `bsrangenode.rs`, `bsreference.rs`, `bsscenegraph.rs`, `bsscissortrishape.rs` | 84 / 84 | 0 |  |
| bs-014 | `units/bsmain/bsstream.rs`, `bstaskmanager_xenon.rs`, `bstestobjects.rs`, `bstexturedata.rs`, `bsutilities.rs`, `bsvaluenode.rs`, `bswarray.rs`, `bswindmodifier.rs` | 96 / 96 | 0 |  |
| bs-015 | `units/bsmain/iomanager.rs` | 64 / 64 | 1 |  |
| bs-016 | `units/bsmain/nibsbonelodcontroller.rs` | 32 / 32 | 0 |  |
| bs-017 | `units/bsmain/queuedfiles.rs` | 32 / 32 | 2 |  |
| bs-018 | `units/bsmain/bsxflags.rs`, `messagehandler.rs`, `niobjectgarbage.rs`, `run_00c3a180.rs`, `run_00c3a250.rs`, `run_00c3a3f0.rs`, `run_00c3bb80.rs`, `run_00c3c230.rs`, `run_00c3c280.rs`, `run_00c3da50.rs`, `run_00c3dbf0.rs`, `run_00c3f160.rs`, `run_00c41f40.rs`, `run_00c42180.rs`, `run_00c42960.rs`, `run_00c42f00.rs`, `run_00c44e20.rs` | 91 / 91 | 1 |  |
| bs-019 | `units/bsmain/run_00c457e0.rs`, `run_00c46530.rs`, `run_00c4b220.rs`, `run_00c4c2d0.rs`, `run_00c4edf0.rs`, `run_00c54030.rs`, `run_00c54dc0.rs`, `run_00c55360.rs`, `run_00c5a9d0.rs`, `run_00c5ae70.rs`, `run_00c5bb10.rs`, `run_00c5bda0.rs`, `run_00c5bfb0.rs`, `run_00c5ced0.rs`, `run_00c5d2b0.rs`, `run_00c5da70.rs`, `run_00c5dcb0.rs`, `run_00c5edc0.rs`, `run_00c5fc70.rs`, `run_00c60100.rs`, `run_00c612b0.rs` | 96 / 97 | 0 |  |
| bs-020 | `units/bsmain/run_00c61610.rs`, `run_00c633b0.rs`, `run_00c63ab0.rs`, `run_00c63c10.rs`, `run_00c64640.rs`, `setting.rs`, `xinisetting.rs`, `xinisetting_xenon.rs`, `xregsetting.rs` | 33 / 33 | 2 |  |
| bs-021 | `units/bsmenu/debugtext.rs` | 43 / 43 | 0 |  |
| bs-022 | `units/bsmenu/font.rs` | 71 / 71 | 0 |  |
| bs-023 | `units/bsmenu/menu.rs` | 50 / 50 | 0 |  |
| bs-024 | `units/bsmenu/tile.rs` 009ff340-00a0ae70 | 69 / 69 | 2 |  |
| bs-025 | `units/bsmenu/tile.rs` 00a0af10-00a0d990 | 68 / 68 | 0 |  |
| bs-026 | `units/bsmenu/radialtile.rs`, `run_00a1c340.rs`, `run_00a1eeb0.rs`, `tile3d.rs`, `tileimage.rs`, `tilemenu.rs`, `tilerect.rs`, `tiletext.rs`, `xuserinterface.rs` | 39 / 39 | 0 |  |
| bs-027 | `units/bsmovie/movieplayer.rs`, `movieplayer_xenon.rs`, `run_00ec1fd0.rs`, `run_00ec2200.rs`, `run_00ec2aa0.rs`, `run_00ec2f00.rs` | 63 / 63 | 0 |  |
| bs-028 | `units/bsshader/bsshaderaccumulator.rs` | 37 / 37 | 0 |  |
| bs-029 | `units/bsshader/boltshader.rs`, `bsbatchrenderer.rs`, `bscubemapcamera.rs`, `bsdistanttreeshader.rs`, `bsdistanttreeshaderproperty.rs`, `bsfadenode.rs`, `bsfogproperty.rs`, `bsorderednode.rs`, `bsrenderedtexture.rs`, `bsshader.rs` | 93 / 94 | 2 |  |
| bs-030 | `units/bsshader/bsshadermanager.rs` | 39 / 39 | 1 |  |
| bs-031 | `units/bsshader/bsshaderpplightingproperty.rs` | 39 / 39 | 0 |  |
| bs-032 | `units/bsshader/bsshaderproperty.rs` | 37 / 37 | 0 |  |
| bs-033 | `units/bsshader/bsshaderbloodsplatter.rs`, `bsshaderbloodsplatterproperty.rs`, `bsshaderdata.rs`, `bsshaderlightingproperty.rs`, `bsshadernolighting.rs`, `bsshadernolightingproperty.rs`, `bsshaderpplightingproperty_passes_1x.rs`, `bsshaderpplightingproperty_passes_2x.rs`, `bsshadersdm.rs` | 97 / 97 | 1 |  |
| bs-034 | `units/bsshader/imagespacemanager.rs` 00b8ad00-00b8e450 | 88 / 88 | 0 |  |
| bs-035 | `units/bsshader/imagespacemanager.rs` 00b8e460-00b903a0 | 88 / 88 | 0 |  |
| bs-036 | `units/bsshader/imagespacemanager.rs` 00b904e0-00b925b0 | 88 / 88 | 0 |  |
| bs-037 | `units/bsshader/imagespacemanager.rs` 00b92690-00b977d0 | 88 / 88 | 0 |  |
| bs-038 | `units/bsshader/bsshadertextureset.rs`, `bsshaderutil.rs`, `bstexturemanager.rs`, `debugshader.rs`, `distantlodshader.rs`, `distantlodshaderproperty.rs`, `geometrydecalshader.rs`, `geometrydecalshaderproperty.rs`, `hairshaderproperty.rs`, `imagespaceeffect.rs`, `imagespaceeffecthdr.rs`, `imagespaceeffectmenubg.rs`, `imagespaceeffectrefraction.rs`, `imagespaceeffectwaterdisplacement.rs`, `imagespaceeffectwaterfft.rs`, `imagespaceshader.rs`, `imagespaceshadermenuunpack.rs`, `imagespaceshaderparam.rs` | 91 / 92 | 0 |  |
| bs-039 | `units/bsshader/imagespacetexture.rs`, `lighting30shader.rs`, `mtrenderingsystem.rs`, `particleshader.rs`, `particleshaderproperty.rs`, `run_00b57e70.rs` | 83 / 87 | 0 |  |
| bs-040 | `units/bsshader/run_00b595b0.rs`, `run_00b5aa00.rs`, `run_00b5fd60.rs`, `run_00b60a50.rs`, `run_00b64d60.rs`, `run_00b664f0.rs`, `run_00b66780.rs`, `run_00b668b0.rs`, `run_00b69e10.rs` | 98 / 98 | 0 |  |
| bs-041 | `units/bsshader/run_00b6adb0.rs`, `run_00b6b330.rs`, `run_00b6c0d0.rs`, `run_00b6dd00.rs`, `run_00b6f8d0.rs`, `run_00b70260.rs`, `run_00b71920.rs`, `run_00b71b40.rs`, `run_00b7fa40.rs`, `run_00b81130.rs`, `run_00b815e0.rs`, `run_00b8a480.rs`, `run_00b97900.rs`, `run_00b984f0.rs`, `run_00b9b380.rs`, `run_00ba02b0.rs`, `run_00ba11e0.rs` | 97 / 97 | 0 |  |
| bs-042 | `units/bsshader/run_00ba3e30.rs` | 34 / 34 | 0 |  |
| bs-043 | `units/bsshader/run_00bb2fc0.rs` | 57 / 57 | 0 |  |
| bs-044 | `units/bsshader/run_00ba2d40.rs`, `run_00ba3750.rs`, `run_00ba3aa0.rs`, `run_00ba58b0.rs`, `run_00ba6cf0.rs`, `run_00ba8a00.rs`, `run_00baa0e0.rs`, `run_00baa660.rs`, `run_00bae560.rs`, `run_00bae980.rs`, `run_00bb04b0.rs`, `run_00bb4520.rs`, `run_00bb7160.rs`, `run_00bb7210.rs` | 99 / 99 | 1 |  |
| bs-045 | `units/bsshader/run_00bb79d0.rs`, `run_00bb7d70.rs`, `run_00bb8250.rs`, `run_00bc0360.rs`, `run_00bc1ba0.rs`, `run_00bc2960.rs`, `run_00bc2bd0.rs`, `run_00bc2cb0.rs`, `run_00bc4340.rs`, `run_00bc5510.rs` | 98 / 98 | 0 |  |
| bs-046 | `units/bsshader/run_00bcc570.rs` | 37 / 37 | 0 |  |
| bs-047 | `units/bsshader/run_00bca070.rs`, `run_00bcb180.rs`, `run_00bcb460.rs`, `run_00bd2b60.rs`, `run_00bd3f80.rs`, `run_00bd4d00.rs`, `run_00bd5d70.rs`, `run_00bd8480.rs`, `run_00bd93d0.rs`, `run_00bd9840.rs`, `run_00bd9bc0.rs` | 88 / 88 | 0 |  |
| bs-048 | `units/bsshader/run_00be2290.rs`, `run_00c02ce0.rs`, `run_00c04030.rs`, `shadowlightshader.rs`, `shadowscenenode.rs`, `skyshader.rs`, `skyshaderproperty.rs`, `speedtreefrondshader.rs`, `speedtreeleafshader.rs`, `speedtreeshader.rs` | 98 / 98 | 0 |  |
| bs-049 | `units/bsshader/tallgrassshader.rs`, `tallgrassshaderproperty.rs`, `tileshader.rs`, `tileshaderproperty.rs`, `volumetricfogshader.rs`, `watershader.rs`, `watershaderproperty.rs` | 33 / 33 | 0 |  |
| bs-050 | `units/bssystem/archive.rs` 00af4170-00afa6e0 | 56 / 56 | 1 |  |
| bs-051 | `units/bssystem/archive.rs` 00afa750-00afd8b0 | 56 / 56 | 6 |  |
| bs-052 | `units/bssystem/archive_xenon.rs`, `bsfile.rs`, `bsfile_xenon.rs`, `bsfilecache.rs`, `bssearchpath.rs`, `bssystemfile_xenon.rs`, `bstaskletmanager.rs`, `bstaskletmanager_xenon.rs`, `bsxenontaskletgroupdata.rs`, `bsxenontaskletmanager.rs`, `filefinder.rs`, `run_00afcde0.rs`, `run_00afcfe0.rs`, `run_00afd230.rs`, `run_00afd920.rs`, `run_00afdc60.rs`, `run_00aff0d0.rs`, `run_00affd80.rs`, `run_00afff50.rs` | 87 / 87 | 2 |  |
| bs-053 | `units/bssystem/run_00b01510.rs` | 40 / 40 | 0 |  |
| bs-054 | `units/bssystem/run_00b006b0.rs`, `run_00b00ec0.rs`, `run_00b027c0.rs` | 33 / 33 | 0 |  |
| bs-055 | `units/bssystemutilities/bsawardssystemutility_xenon.rs`, `bscachedrivesystemutility.rs`, `bsdiscbootsystemutility.rs`, `bsdlcsystemutility_xenon.rs`, `bsgamedatasystemutility.rs`, `bsmsgdialogsystemutility.rs`, `bssavedatasystemutility.rs`, `bssysinfosystemutility.rs`, `bssystemutilitiesstrings.rs`, `bssystemutility.rs`, `run_00af25b0.rs`, `run_00af2d20.rs`, `run_00af2d60.rs`, `run_00af2f80.rs`, `run_00af3020.rs`, `run_00af33f0.rs`, `run_00af3470.rs`, `run_00af37d0.rs`, `run_00af3980.rs`, `run_00af3a40.rs`, `run_00af3b20.rs` | 75 / 75 | 0 |  |

## engine-core

Files are under `crates/engine-core/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| core-001 | `units/crt.rs` 00401000-00ed1153 | 58 / 58 | 2 |  |
| core-002 | `units/crt.rs` 00ed115c-00ee3908, `platform.rs` | 70 / 70 | 0 |  |
| core-003 | `units/crt/fdiv.rs` | 64 / 64 | 0 |  |
| core-004 | `units/crt/glue.rs` | 34 / 34 | 1 |  |
| core-005 | `units/crt/math.rs` | 93 / 93 | 0 |  |
| core-006 | `units/crt/misc2.rs` | 42 / 42 | 0 |  |
| core-007 | `units/crt/misc4.rs` | 30 / 30 | 0 |  |
| core-008 | `units/crt/misc5.rs` | 31 / 31 | 1 |  |
| core-009 | `units/crt/cvt.rs`, `cxxframe.rs`, `files.rs`, `fpinit.rs`, `io2.rs`, `lcmap.rs`, `locale2.rs`, `locale3.rs`, `lowio.rs`, `mbs.rs`, `mbstowcs.rs`, `misc3.rs` | 100 / 100 | 0 |  |
| core-010 | `units/crt/scanf.rs` | 32 / 32 | 1 |  |
| core-011 | `units/crt/seh.rs` | 35 / 35 | 0 |  |
| core-012 | `units/crt/misc6.rs`, `misc7.rs`, `misc8.rs`, `misc9.rs`, `num2.rs`, `printf.rs`, `qualified.rs`, `rtti.rs`, `runtime.rs`, `sbh.rs`, `sort.rs`, `startup.rs` | 96 / 96 | 2 |  |
| core-013 | `units/crt/stat.rs`, `stdio.rs`, `str2.rs`, `string.rs`, `time.rs`, `trig.rs`, `wide.rs` | 93 / 93 | 0 |  |

## engine-fallout-ai

Files are under `crates/engine-fallout-ai/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| ai-001 | `units/fallout_ai/actor.rs` 00575610-0087fad0 | 48 / 53 | 0 |  |
| ai-002 | `units/fallout_ai/actor.rs` 0087fb40-00884970 | 50 / 53 | 4 |  |
| ai-003 | `units/fallout_ai/actor_magic.rs` | 49 / 51 | 1 |  |
| ai-004 | `units/fallout_ai/actor_p2.rs` | 87 / 95 | 0 |  |
| ai-005 | `units/fallout_ai/actor_p3.rs` 00891d70-0089d6d0 | 56 / 59 | 0 |  |
| ai-006 | `units/fallout_ai/actor_p3.rs` 0089d6f0-008a4af0 | 58 / 58 | 1 |  |
| ai-007 | `units/fallout_ai/actor_p4.rs` 008a50d0-008a8dd0 | 55 / 57 | 1 |  |
| ai-008 | `units/fallout_ai/actor_p4.rs` 008a8e30-008aff80 | 56 / 56 | 0 |  |
| ai-009 | `units/fallout_ai/actor_p5.rs` 008b00c0-008b3bf0 | 55 / 56 | 1 |  |
| ai-010 | `units/fallout_ai/actor_p5.rs` 008b3c10-008b8e20 | 55 / 56 | 0 |  |
| ai-011 | `units/fallout_ai/actor_p6.rs` 008b8f20-008bc560 | 56 / 57 | 0 |  |
| ai-012 | `units/fallout_ai/actor_p6.rs` 008bc590-008bec20 | 56 / 57 | 1 |  |
| ai-013 | `units/fallout_ai/actor_p7.rs` | 41 / 42 | 0 |  |
| ai-014 | `units/fallout_ai/actormover.rs` | 68 / 68 | 0 |  |
| ai-015 | `units/fallout_ai/aitaskmanager.rs` | 90 / 90 | 0 |  |
| ai-016 | `units/fallout_ai/character.rs` | 39 / 39 | 0 |  |
| ai-017 | `units/fallout_ai/combatactions.rs` | 79 / 79 | 0 |  |
| ai-018 | `units/fallout_ai/combatcontroller.rs` 0097d3a0-00980360 | 51 / 51 | 2 |  |
| ai-019 | `units/fallout_ai/combatcontroller.rs` 00980400-009825e0 | 50 / 50 | 1 |  |
| ai-020 | `units/fallout_ai/actorpackagedata.rs`, `actorpathhandler.rs`, `actorvaluecache.rs`, `ailineartaskthread.rs`, `ailineartaskthreadmanager.rs`, `alarmpackage.rs`, `arrowprojectile.rs`, `backuppackage.rs`, `baseprocess.rs`, `beamprojectile.rs`, `bsplayerdistancecheckcontroller.rs`, `camerashake.rs`, `combataction.rs` | 74 / 74 | 0 |  |
| ai-021 | `units/fallout_ai/combatgroup.rs` 0069cfe0-0098a580 | 81 / 81 | 1 |  |
| ai-022 | `units/fallout_ai/combatgroup.rs` 0098ad70-00990500 | 80 / 80 | 0 |  |
| ai-023 | `units/fallout_ai/combatgroupstrategy.rs` | 34 / 34 | 0 |  |
| ai-024 | `units/fallout_ai/combatmanager.rs` | 49 / 49 | 0 |  |
| ai-025 | `units/fallout_ai/combatplanner.rs` | 53 / 53 | 0 |  |
| ai-026 | `units/fallout_ai/combatprocedureattackmelee.rs` | 54 / 54 | 0 |  |
| ai-027 | `units/fallout_ai/combatcovermap.rs`, `combatdialoguemanager.rs`, `combatgoal.rs`, `combatplan.rs`, `combatprocedure.rs`, `combatprocedureactivateobject.rs`, `combatprocedureattackgrenade.rs`, `combatprocedureattacklow.rs` | 95 / 95 | 0 |  |
| ai-028 | `units/fallout_ai/combatprocedureattackranged.rs`, `combatprocedurebeincover.rs`, `combatprocedureengagetarget.rs`, `combatprocedureevade.rs`, `combatprocedurehidefromtarget.rs`, `combatproceduremove.rs`, `combatproceduresearch.rs`, `combatprocedureswitchweapon.rs` | 98 / 98 | 1 |  |
| ai-029 | `units/fallout_ai/combatstate.rs` 006f2290-0099ebe0 | 73 / 73 | 0 |  |
| ai-030 | `units/fallout_ai/combatstate.rs` 0099f480-009d7c20 | 73 / 73 | 0 |  |
| ai-031 | `units/fallout_ai/combatthreatmap.rs` | 36 / 36 | 0 |  |
| ai-032 | `units/fallout_ai/combatutilities.rs` | 55 / 55 | 0 |  |
| ai-033 | `units/fallout_ai/detailedactorpathhandler.rs` | 75 / 75 | 0 |  |
| ai-034 | `units/fallout_ai/explosion.rs` | 82 / 82 | 1 |  |
| ai-035 | `units/fallout_ai/combatprocedureusecombatitem.rs`, `combattargetmap.rs`, `combattimer.rs`, `combatworldstate.rs`, `continuousbeamprojectile.rs`, `creature.rs`, `dialoguepackage.rs`, `escortpackage.rs`, `falloutcharacterprogression.rs`, `flameprojectile.rs` | 92 / 92 | 0 |  |
| ai-036 | `units/fallout_ai/highprocess.rs` | 98 / 100 | 0 |  |
| ai-037 | `units/fallout_ai/highprocess_p2.rs` 008d8720-008d8fd0 | 53 / 53 | 0 |  |
| ai-038 | `units/fallout_ai/highprocess_p2.rs` 008d8ff0-008d9760 | 53 / 53 | 1 |  |
| ai-039 | `units/fallout_ai/highprocess_p3.rs` 008d9780-008e30e0 | 58 / 59 | 0 |  |
| ai-040 | `units/fallout_ai/highprocess_p3.rs` 008e3100-008f3940 | 58 / 58 | 0 |  |
| ai-041 | `units/fallout_ai/highprocess_p4.rs` 008f3fe0-009001c0 | 57 / 57 | 0 |  |
| ai-042 | `units/fallout_ai/highprocess_p4.rs` 009002f0-00902c80 | 56 / 56 | 0 |  |
| ai-043 | `units/fallout_ai/highprocess_p5.rs` | 63 / 63 | 1 |  |
| ai-044 | `units/fallout_ai/middlehighprocess.rs` 00460ff0-0091d3c0 | 57 / 57 | 0 |  |
| ai-045 | `units/fallout_ai/middlehighprocess.rs` 0091d790-00924560 | 57 / 57 | 0 |  |
| ai-046 | `units/fallout_ai/middlehighprocess_p2.rs` | 71 / 72 | 0 |  |
| ai-047 | `units/fallout_ai/mobileobject.rs` | 79 / 79 | 3 |  |
| ai-048 | `units/fallout_ai/fleepackage.rs`, `followerbarks.rs`, `guardpackage.rs`, `gunwobble.rs`, `highactorculler.rs`, `hitdata.rs`, `lipsyncbackgroundmanager.rs`, `lowprocess.rs`, `missileprojectile.rs` | 92 / 92 | 1 |  |
| ai-049 | `units/fallout_ai/playercharacter.rs` 004a9950-0093c200 | 55 / 56 | 0 |  |
| ai-050 | `units/fallout_ai/playercharacter.rs` 0093ccd0-0094c460 | 55 / 55 | 0 |  |
| ai-051 | `units/fallout_ai/playercharacter_p2.rs` 0094c490-00951900 | 54 / 54 | 0 |  |
| ai-052 | `units/fallout_ai/playercharacter_p2.rs` 00951910-0095c9c0 | 51 / 53 | 0 |  |
| ai-053 | `units/fallout_ai/playercharacter_p3.rs` 0095d090-009627a0 | 55 / 55 | 4 |  |
| ai-054 | `units/fallout_ai/playercharacter_p3.rs` 009627f0-00967730 | 54 / 54 | 0 |  |
| ai-055 | `units/fallout_ai/playercharacter_p4.rs` | 58 / 59 | 0 |  |
| ai-056 | `units/fallout_ai/processlists.rs` 006abe40-00974420 | 60 / 60 | 0 |  |
| ai-057 | `units/fallout_ai/processlists.rs` 009746c0-00978ea0 | 59 / 59 | 0 |  |
| ai-058 | `units/fallout_ai/projectile.rs` | 91 / 91 | 0 |  |
| ai-059 | `units/fallout_ai/modifierlist.rs`, `muzzleflash.rs`, `patrolpackage.rs`, `playermover.rs`, `procedure.rs`, `processarray.rs`, `run_006f23d0.rs`, `run_008443f0.rs`, `run_0087d5e0.rs`, `run_0087d7f0.rs`, `run_0087d880.rs`, `run_008c1cb0.rs`, `run_008c1d20.rs` | 95 / 95 | 0 |  |
| ai-060 | `units/fallout_ai/run_008c51f0.rs`, `run_008c6e90.rs`, `run_008c7790.rs`, `run_008caa70.rs`, `run_008ce180.rs`, `run_008cfbc0.rs`, `run_008d05c0.rs`, `run_008d10e0.rs`, `run_008d1b30.rs`, `run_008d40e0.rs` | 99 / 99 | 0 |  |
| ai-061 | `units/fallout_ai/run_008d4cc0.rs`, `run_008d53f0.rs`, `run_008d5830.rs`, `run_008d6af0.rs`, `run_008d6f10.rs`, `run_008dd860.rs`, `run_008e26a0.rs`, `run_00905b00.rs`, `run_009062e0.rs`, `run_009066d0.rs`, `run_0092c950.rs`, `run_00936ef0.rs`, `run_00937d50.rs`, `run_00937fd0.rs`, `run_009380e0.rs`, `run_0096a700.rs`, `run_0096a850.rs`, `run_0096ad00.rs`, `run_00978ed0.rs`, `run_00979510.rs`, `run_0097ad10.rs`, `run_0097ee60.rs`, `run_00982610.rs` | 98 / 98 | 1 |  |
| ai-062 | `units/fallout_ai/run_00982b20.rs`, `run_00982f10.rs`, `run_00983080.rs`, `run_00983910.rs`, `run_00984230.rs`, `run_00984290.rs`, `run_00984a50.rs`, `run_00984ba0.rs`, `run_00984f60.rs`, `run_0098f840.rs`, `run_0098fb40.rs`, `run_0098fc70.rs`, `run_0098fda0.rs`, `run_00990f20.rs`, `run_00993d60.rs`, `run_009942d0.rs`, `run_009948f0.rs`, `run_009a3910.rs`, `run_009a3a80.rs`, `run_009a3c50.rs`, `run_009a3e90.rs`, `run_009a4480.rs`, `run_009a4690.rs`, `run_009a4960.rs`, `run_009a6050.rs`, `run_009aa120.rs`, `run_009aae10.rs` | 96 / 96 | 0 |  |
| ai-063 | `units/fallout_ai/run_009ab9c0.rs`, `run_009b30b0.rs`, `run_009b36f0.rs`, `run_009b7a20.rs`, `run_009b88e0.rs`, `run_009ba550.rs`, `run_009baee0.rs`, `run_009bb940.rs`, `run_009c6380.rs`, `run_009c6490.rs`, `run_009ca4a0.rs`, `run_009cbad0.rs`, `run_009cc0c0.rs`, `run_009d0890.rs`, `run_009d2520.rs` | 100 / 100 | 0 |  |
| ai-064 | `units/fallout_ai/sandboxpackage.rs` | 39 / 39 | 0 |  |
| ai-065 | `units/fallout_ai/spectatorpackage.rs` | 43 / 43 | 0 |  |
| ai-066 | `units/fallout_ai/vats.rs` | 40 / 40 | 0 |  |
| ai-067 | `units/fallout_ai/run_009d5ad0.rs`, `run_009d69f0.rs`, `run_009d7c60.rs`, `run_009dfd70.rs`, `run_009dfe40.rs`, `run_009e9a50.rs`, `run_009e9bb0.rs`, `run_009eb420.rs`, `run_009ed010.rs`, `run_009ed330.rs`, `run_009ed5f0.rs`, `run_009edf40.rs`, `run_009f0740.rs`, `run_009f25f0.rs`, `run_009f2970.rs`, `run_009f3900.rs`, `run_009f6460.rs`, `run_009f6680.rs`, `run_009f6c90.rs`, `run_009f7050.rs`, `run_009f8de0.rs`, `run_009f8fa0.rs`, `run_009f9180.rs`, `searchpackage.rs`, `trespasspackage.rs`, `virtualactorpathhandler.rs`, `units/unplaced/run_008a81e0.rs`, `run_00988750.rs` | 95 / 95 | 0 |  |

## engine-fallout-cell

Files are under `crates/engine-fallout-cell/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| cell-001 | `units/fallout_shared/animation.rs` 0048ee70-00496440 | 80 / 81 | 0 |  |
| cell-002 | `units/fallout_shared/animation.rs` 00496470-00f39c20 | 80 / 80 | 0 |  |
| cell-003 | `units/fallout_shared/bgsautowater.rs` | 36 / 36 | 0 |  |
| cell-004 | `units/fallout_shared/bgsdecalmanager.rs` | 58 / 60 | 2 |  |
| cell-005 | `units/fallout_shared/bgsprimitive.rs` | 58 / 58 | 0 |  |
| cell-006 | `units/fallout_shared/bipedanim.rs` | 89 / 89 | 1 |  |
| cell-007 | `units/fallout_shared/audiomarkerdata.rs`, `bgsdecalnode.rs`, `bgsloadedreferencecollection.rs`, `bsanimgroupsequence.rs`, `bsanimnotereceiver.rs`, `bsbipnode.rs`, `bsclonepool.rs`, `containeritemextra.rs`, `decaldata.rs` | 94 / 94 | 1 |  |
| cell-008 | `units/fallout_shared/exteriorcellloader.rs` | 32 / 32 | 1 |  |
| cell-009 | `units/fallout_shared/extradataobjects_p2.rs` 004353f0-00436660 | 59 / 59 | 0 |  |
| cell-010 | `units/fallout_shared/extradataobjects_p2.rs` 004366f0-00438280 | 59 / 59 | 0 |  |
| cell-011 | `units/fallout_shared/imagespacemodifierinstance.rs` | 31 / 31 | 0 |  |
| cell-012 | `units/fallout_shared/doorlock.rs`, `extradatacell.rs`, `extradatalist.rs`, `extradataobjects_p3.rs`, `gridarray.rs`, `gridcell.rs` | 95 / 95 | 1 |  |
| cell-013 | `units/fallout_shared/modelloader.rs` 0043aaf0-0043d490 | 90 / 90 | 1 |  |
| cell-014 | `units/fallout_shared/modelloader.rs` 0043d4b0-0043fe40 | 90 / 90 | 0 |  |
| cell-015 | `units/fallout_shared/modelloader_p2.rs` 0043fed0-00441e10 | 54 / 54 | 0 |  |
| cell-016 | `units/fallout_shared/modelloader_p2.rs` 00441e40-00445750 | 53 / 53 | 0 |  |
| cell-017 | `units/fallout_shared/modelloader_p3.rs` 004457d0-00448a90 | 60 / 60 | 1 |  |
| cell-018 | `units/fallout_shared/modelloader_p3.rs` 00448bf0-00449bd0 | 59 / 59 | 1 |  |
| cell-019 | `units/fallout_shared/modelloader_p4.rs` | 71 / 71 | 0 |  |
| cell-020 | `units/fallout_shared/renderer.rs` | 77 / 78 | 2 |  |
| cell-021 | `units/fallout_shared/run_004a3c20.rs` | 36 / 36 | 0 |  |
| cell-022 | `units/fallout_shared/lipsynchanim.rs`, `mapmarkerdata.rs`, `multiboundmarkerdata.rs`, `niformarray.rs`, `ragdolldata.rs`, `run_0049fc80.rs`, `run_004ba280.rs`, `run_004d50e0.rs`, `run_004d5930.rs`, `screencustomsplatter.rs`, `screensplatter.rs` | 84 / 84 | 0 |  |
| cell-023 | `units/fallout_shared/tes.rs` 0044fb20-004523c0 | 71 / 72 | 1 |  |
| cell-024 | `units/fallout_shared/tes.rs` 004523e0-00457910 | 71 / 72 | 1 |  |
| cell-025 | `units/fallout_shared/tes_p2.rs` 00457a00-00459100 | 51 / 52 | 0 |  |
| cell-026 | `units/fallout_shared/tes_p2.rs` 00459230-0045cac0 | 51 / 51 | 0 |  |
| cell-027 | `units/fallout_shared/tesanimgroup.rs` | 2 / 44 | 1 |  |
| cell-028 | `units/fallout_shared/tesland.rs` 00533120-00539500 | 76 / 76 | 0 |  |
| cell-029 | `units/fallout_shared/tesland.rs` 00539960-00540bc0 | 75 / 75 | 0 |  |
| cell-030 | `units/fallout_shared/tesobjectcell.rs` 005415b0-00544ce0 | 57 / 57 | 0 |  |
| cell-031 | `units/fallout_shared/tesobjectcell.rs` 00544f60-00547610 | 56 / 56 | 0 |  |
| cell-032 | `units/fallout_shared/tesobjectcell_p2.rs` 00547650-0054cfd0 | 57 / 58 | 0 |  |
| cell-033 | `units/fallout_shared/tesobjectcell_p2.rs` 0054d090-00552390 | 57 / 58 | 0 |  |
| cell-034 | `units/fallout_shared/tesobjectcell_p3.rs` 00552470-00554fd0 | 51 / 52 | 0 |  |
| cell-035 | `units/fallout_shared/tesobjectcell_p3.rs` 00555570-00558df0 | 48 / 51 | 0 |  |
| cell-036 | `units/fallout_shared/tesobjectcell_p4.rs` | 54 / 54 | 0 |  |
| cell-037 | `units/fallout_shared/tesobjectrefr.rs` 00426720-00560350 | 53 / 53 | 0 |  |
| cell-038 | `units/fallout_shared/tesobjectrefr.rs` 005604b0-00563890 | 53 / 53 | 0 |  |
| cell-039 | `units/fallout_shared/tesobjectrefr_p2.rs` 00563d80-00567f40 | 57 / 59 | 0 |  |
| cell-040 | `units/fallout_shared/tesobjectrefr_p2.rs` 00567f80-0056a4a0 | 57 / 58 | 0 |  |
| cell-041 | `units/fallout_shared/tesobjectrefr_p3.rs` 0056a860-0056d5c0 | 60 / 60 | 0 |  |
| cell-042 | `units/fallout_shared/tesobjectrefr_p3.rs` 0056d5f0-0056ea00 | 59 / 59 | 0 |  |
| cell-043 | `units/fallout_shared/tesobjectrefr_p4.rs` 0056ea40-00572c80 | 54 / 57 | 1 |  |
| cell-044 | `units/fallout_shared/tesobjectrefr_p4.rs` 00572d10-00576830 | 57 / 57 | 0 |  |
| cell-045 | `units/fallout_shared/tesobjectrefr_p5.rs` 00576870-0057a870 | 59 / 60 | 0 |  |
| cell-046 | `units/fallout_shared/tesobjectrefr_p5.rs` 0057a8a0-0057ca90 | 59 / 59 | 0 |  |
| cell-047 | `units/fallout_shared/teswater.rs` 004e21b0-004e7ff0 | 79 / 79 | 0 |  |
| cell-048 | `units/fallout_shared/teswater.rs` 004e8000-004edd80 | 78 / 78 | 0 |  |
| cell-049 | `units/fallout_shared/tesworldspace.rs` 004fd380-00587520 | 49 / 51 | 2 |  |
| cell-050 | `units/fallout_shared/teleportdata.rs`, `tes_p3.rs`, `tesobjectrefr_p6.rs`, `testerrainlodmanager.rs`, `tesworldspace.rs` 00587550-00589420 | 78 / 78 | 0 |  |

## engine-fallout-env

Files are under `crates/engine-fallout-env/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| env-001 | `units/fallout_shared_distant_terrain_system/bgsdistantobjectblock.rs` | 35 / 35 | 0 |  |
| env-002 | `units/fallout_shared_distant_terrain_system/bgsdistanttreeblock.rs` | 66 / 66 | 0 |  |
| env-003 | `units/fallout_shared_distant_terrain_system/bgsterrainnode.rs` | 35 / 35 | 0 |  |
| env-004 | `units/fallout_shared_distant_terrain_system/bgsterrainchunk.rs`, `bgsterrainmanager.rs`, `run_006fa160.rs`, `run_006fa210.rs`, `run_006fa6a0.rs`, `run_006faa30.rs`, `run_006fc490.rs`, `run_006fd010.rs` | 67 / 67 | 0 |  |
| env-005 | `units/fallout_shared_havok/havokstream.rs` | 54 / 54 | 0 |  |
| env-006 | `units/fallout_shared_havok/loadedareabound.rs` | 32 / 32 | 0 |  |
| env-007 | `units/fallout_shared_havok/bgsacousticspacelistener.rs`, `bgszonetargetlistener.rs`, `cameracaster.rs`, `cellmopp.rs`, `decalcaster.rs`, `focollisionlistener.rs`, `foislandactivationlistener.rs`, `hitcaster.rs`, `run_0061fba0.rs` | 100 / 100 | 1 |  |
| env-008 | `units/fallout_shared_havok/run_00620180.rs`, `run_00620230.rs`, `run_00621370.rs`, `run_00621a90.rs`, `run_00621b60.rs`, `run_00621c40.rs`, `run_00622470.rs`, `run_006227e0.rs`, `run_00623290.rs`, `run_00623370.rs`, `run_00624020.rs`, `run_00624070.rs`, `run_00624150.rs`, `run_00626560.rs`, `run_006266f0.rs`, `run_00626790.rs`, `run_00626da0.rs`, `run_0062a0b0.rs`, `run_0062a3b0.rs` | 95 / 95 | 0 |  |
| env-009 | `units/fallout_shared_havok/testraplistener.rs` | 70 / 70 | 0 |  |
| env-010 | `units/fallout_shared_havok/teswaterlistener.rs` | 54 / 54 | 0 |  |
| env-011 | `units/fallout_shared_havok/run_0062ab60.rs`, `run_0062e230.rs`, `run_0062e290.rs`, `run_0062e350.rs`, `run_0062e630.rs`, `run_0062e860.rs`, `run_0062e940.rs`, `run_006319e0.rs`, `specificitemcollector.rs`, `tesarrowtargetlistener.rs`, `teshavokutilities.rs`, `teswindlistener.rs`, `viewcaster.rs`, `xblendsettings.rs` | 66 / 66 | 0 |  |
| env-012 | `units/fallout_shared_region_system/run_004f15a0.rs`, `run_004f1ed0.rs`, `run_004f2480.rs`, `run_004f32e0.rs`, `run_004f3610.rs`, `run_004f4280.rs`, `run_004f5040.rs`, `run_004f5d90.rs`, `run_004f5e80.rs`, `run_004f6de0.rs`, `run_004f7030.rs`, `tesregion.rs`, `tesregiondata.rs`, `tesregiondatagrass.rs`, `tesregiondataimposter.rs`, `tesregiondatalandscape.rs`, `tesregiondatalist.rs` | 92 / 92 | 0 |  |
| env-013 | `units/fallout_shared_region_system/tesregiondatamanager.rs`, `tesregiondatamap.rs`, `tesregiondatasound.rs`, `tesregiondataweather.rs`, `tesregiongrassobject.rs`, `tesregiongrassobjectlist.rs`, `tesregionlist.rs`, `tesregionpoint.rs`, `tesregionpointlist.rs` | 65 / 65 | 1 |  |
| env-014 | `units/fallout_shared_sky/sky.rs` | 63 / 63 | 0 |  |
| env-015 | `units/fallout_shared_sky/atmosphere.rs`, `clouds.rs`, `moon.rs`, `precipitation.rs`, `run_00633b40.rs`, `run_006366b0.rs`, `run_006368f0.rs`, `run_00639ce0.rs`, `run_0063f790.rs`, `run_0063fb70.rs`, `run_006404b0.rs`, `skyobject.rs`, `skytexturemanager.rs`, `stars.rs`, `sun.rs` | 98 / 98 | 0 |  |
| env-016 | `units/fallout_shared_speedtree/bstreenode.rs` | 42 / 42 | 0 |  |
| env-017 | `units/fallout_shared_speedtree/bstreemanager.rs`, `bstreemodel.rs`, `run_006662a0.rs`, `run_0066b0b0.rs`, `units/unplaced/run_006271b0.rs`, `run_00664440.rs` | 64 / 64 | 0 |  |

## engine-fallout-facegen

Files are under `crates/engine-fallout-facegen/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| facegen-001 | `units/facegen/algs.rs` 00ac79e0-00acd5b0 | 70 / 70 | 0 |  |
| facegen-002 | `units/facegen/algs.rs` 00acd760-00ad2640 | 70 / 70 | 0 |  |
| facegen-003 | `units/facegen/algs.rs` 00ad26f0-00ad6b60 | 69 / 69 | 0 |  |
| facegen-004 | `units/facegen/fancontrols.rs` | 36 / 36 | 0 |  |
| facegen-005 | `units/facegen/run_00aba3c0.rs` 00aba3c0-00ac1580 | 60 / 60 | 0 |  |
| facegen-006 | `units/facegen/run_00aba3c0.rs` 00ac1600-00ac3fe0, `run_00ac68e0.rs`, `trifileio.rs` | 80 / 80 | 0 |  |
| facegen-007 | `units/facegen/assert.rs`, `binaryfile.rs`, `egmfileio.rs`, `egtfileio_sdk.rs`, `fanctlfile.rs`, `lasterror.rs`, `run_00aaf9a0.rs`, `run_00aafa80.rs`, `run_00aafbe0.rs`, `run_00ab0a80.rs`, `run_00ab0d50.rs`, `run_00ab2e70.rs`, `run_00ab3370.rs`, `run_00ab46f0.rs`, `run_00ab9bc0.rs`, `run_00ab9eb0.rs`, `run_00ac6220.rs` | 88 / 88 | 0 |  |
| facegen-008 | `units/fallout_shared_facegen/bsfacegenmanager.rs` 00486b50-00653520 | 67 / 67 | 0 |  |
| facegen-009 | `units/fallout_shared_facegen/bsfacegenmanager.rs` 00653620-00659ae0 | 67 / 67 | 0 |  |
| facegen-010 | `units/fallout_shared_facegen/bsfacegenmodel.rs` | 35 / 35 | 0 |  |
| facegen-011 | `units/fallout_shared_facegen/bsfacegenninode.rs` | 31 / 31 | 0 |  |
| facegen-012 | `units/fallout_shared_facegen/run_0064dc30.rs` | 35 / 35 | 0 |  |
| facegen-013 | `units/fallout_shared_facegen/run_0065f2b0.rs` | 61 / 61 | 0 |  |
| facegen-014 | `units/fallout_shared_facegen/bsfacegenimage.rs`, `bsfacegenkeyframe.rs`, `bsfacegenmorph.rs`, `bsfacegenmorphdata.rs`, `run_0064d880.rs`, `run_0064dbd0.rs`, `run_0064fcd0.rs`, `run_00658f30.rs`, `run_00659230.rs`, `run_006592c0.rs`, `run_006599d0.rs`, `run_00659ab0.rs`, `run_00662760.rs`, `run_00662890.rs` | 99 / 99 | 0 |  |
| facegen-015 | `units/unplaced/run_00649ba0.rs` | 43 / 43 | 0 |  |

## engine-fallout-forms

Files are under `crates/engine-fallout-forms/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| forms-001 | `units/fallout_shared/actorvalue.rs` | 34 / 34 | 0 |  |
| forms-002 | `units/fallout_shared/actionpoints.rs`, `actorcause.rs`, `aiformulas.rs`, `bgsacousticspace.rs`, `bgsaddonnode.rs`, `bgsammoform.rs`, `bgsbipedmodellist.rs`, `bgsbodypart.rs`, `bgsbodypartdata.rs`, `bgscamerapath.rs`, `bgscamerapathmanager.rs` | 98 / 98 | 1 |  |
| forms-003 | `units/fallout_shared/bgsdestructibleobjectform.rs` | 63 / 64 | 0 |  |
| forms-004 | `units/fallout_shared/bgsentrypointfunction.rs` | 42 / 42 | 0 |  |
| forms-005 | `units/fallout_shared/bgscamerashot.rs`, `bgscliproundsform.rs`, `bgsconstructibleobject.rs`, `bgsdebris.rs`, `bgsdefaultobjectmanager.rs`, `bgsencounterzone.rs`, `bgsentrypoint.rs`, `bgsequiptype.rs`, `bgsexplosion.rs`, `bgsheadpart.rs`, `bgsidlecollection.rs`, `bgsidlemarker.rs` | 100 / 100 | 0 |  |
| forms-006 | `units/fallout_shared/bgsperk.rs` | 59 / 59 | 0 |  |
| forms-007 | `units/fallout_shared/bgsimpactdata.rs`, `bgsimpactdataset.rs`, `bgslistform.rs`, `bgsmenuicon.rs`, `bgsmessage.rs`, `bgsmessageicon.rs`, `bgsmovablestatic.rs`, `bgsnote.rs`, `bgsopencloseform.rs` | 93 / 96 | 1 |  |
| forms-008 | `units/fallout_shared/bgssceneinfo.rs` | 59 / 59 | 0 |  |
| forms-009 | `units/fallout_shared/bgspickupputdownsounds.rs`, `bgsplaceablewater.rs`, `bgsprojectile.rs`, `bgsquestobjective.rs`, `bgsradiation.rs`, `bgsragdoll.rs`, `bgsrepairitemlist.rs`, `bgsstaticcollection.rs` | 86 / 86 | 0 |  |
| forms-010 | `units/fallout_shared/bgsterminal.rs` | 31 / 31 | 0 |  |
| forms-011 | `units/fallout_shared/combatformulas.rs` | 57 / 57 | 3 |  |
| forms-012 | `units/fallout_shared/globalfunc.rs` 004b13c0-004b5b00 | 51 / 51 | 0 |  |
| forms-013 | `units/fallout_shared/globalfunc.rs` 004b5b20-004b9de0 | 51 / 51 | 0 |  |
| forms-014 | `units/fallout_shared/inventorychanges.rs` 004bc550-004c0bd0 | 75 / 75 | 4 |  |
| forms-015 | `units/fallout_shared/inventorychanges.rs` 004c0bf0-0076b630 | 74 / 74 | 2 |  |
| forms-016 | `units/fallout_shared/bgstalkingactivator.rs`, `bgstextureset.rs`, `bgstextureusemap.rs`, `bgstouchspellform.rs`, `bgsvoicetype.rs`, `bgsworldlocation.rs`, `creaturesounds.rs`, `experiencepoints.rs`, `form_map_support.rs`, `form_support.rs`, `formcomponentcollection.rs`, `gameplayformulas.rs`, `medialocationcontroller.rs`, `mediaset.rs` | 95 / 95 | 1 |  |
| forms-017 | `units/fallout_shared/miscstats.rs`, `packagedataambush.rs`, `packagedatadialogue.rs`, `packagedataeat.rs`, `packagedataescort.rs`, `packagedatafollow.rs`, `packagedatapatrol.rs`, `packagedatauseitem.rs`, `packagedatauseweapon.rs`, `packageeventaction.rs` | 90 / 90 | 0 |  |
| forms-018 | `units/fallout_shared/packagelocation.rs`, `run_0040e920.rs`, `run_0040ea20.rs`, `run_0040fbf0.rs`, `run_00430000.rs`, `run_00438af0.rs`, `run_00438f30.rs`, `run_00449c50.rs`, `run_00449d60.rs`, `run_00449ec0.rs`, `run_0044f950.rs`, `run_00474820.rs`, `run_004748f0.rs`, `run_00474cb0.rs`, `run_004750b0.rs`, `run_00475220.rs`, `run_00477ba0.rs`, `run_00479320.rs`, `run_00479790.rs`, `run_0047a110.rs`, `run_0047a380.rs`, `run_0047b470.rs`, `run_0047b850.rs`, `run_0047ba80.rs`, `run_0047bdd0.rs` | 98 / 98 | 1 |  |
| forms-019 | `units/fallout_shared/run_0047c560.rs`, `run_0047ea30.rs`, `run_0047fdc0.rs`, `run_0047ff50.rs`, `run_00481230.rs`, `run_00482b00.rs`, `run_004830a0.rs`, `run_00486a60.rs`, `run_00486ee0.rs`, `run_00487050.rs`, `run_00487400.rs`, `run_00487620.rs`, `run_00488f10.rs`, `run_004899f0.rs`, `run_0048a010.rs`, `run_0048a3d0.rs`, `run_0048b560.rs`, `run_0048b800.rs`, `run_0048ba00.rs`, `run_0048cb40.rs`, `run_0048ce80.rs`, `run_0048cfe0.rs`, `run_0048e270.rs`, `run_0048e660.rs`, `run_0048ea40.rs`, `run_0048ee50.rs`, `run_0048ef40.rs` | 97 / 97 | 0 |  |
| forms-020 | `units/fallout_shared/run_00493770.rs`, `run_00493830.rs`, `run_00493880.rs`, `run_0049c5d0.rs`, `run_0049f8b0.rs`, `run_0049faf0.rs`, `run_004a4460.rs`, `run_004a4810.rs`, `run_004a4ba0.rs`, `run_004a7c40.rs`, `run_004a8b00.rs`, `run_004aa340.rs`, `run_004aabb0.rs`, `run_004aff00.rs`, `run_004b0000.rs`, `run_004b0100.rs`, `run_004b0160.rs`, `run_004b07b0.rs`, `run_004b0aa0.rs`, `run_004b0cf0.rs`, `run_004b9e00.rs`, `run_004baf10.rs` | 90 / 93 | 0 |  |
| forms-021 | `units/fallout_shared/run_004d61b0.rs` | 45 / 45 | 0 |  |
| forms-022 | `units/fallout_shared/run_004bc3d0.rs`, `run_004d60c0.rs`, `run_004da3f0.rs`, `run_004de420.rs`, `run_004e0540.rs`, `run_004eddb0.rs`, `run_004ee920.rs`, `run_004f90a0.rs`, `run_004f9b80.rs`, `run_004fa1a0.rs` | 96 / 96 | 0 |  |
| forms-023 | `units/fallout_shared/run_004fb970.rs`, `run_004fbfe0.rs`, `run_004fc860.rs`, `run_004fcc20.rs`, `run_004fd360.rs`, `run_004fd3a0.rs`, `run_004fd400.rs`, `run_004fe1d0.rs`, `run_004fe520.rs`, `run_004ff7e0.rs`, `run_004ffa60.rs`, `run_00501b40.rs`, `run_00503bb0.rs`, `run_00504cc0.rs` | 92 / 92 | 0 |  |
| forms-024 | `units/fallout_shared/run_005099c0.rs` | 42 / 42 | 0 |  |
| forms-025 | `units/fallout_shared/run_0050ad90.rs` | 32 / 32 | 0 |  |
| forms-026 | `units/fallout_shared/run_00507d80.rs`, `run_00508d70.rs`, `run_0050c630.rs`, `run_0050dd20.rs`, `run_0050de20.rs`, `run_0050fe50.rs`, `run_005110e0.rs`, `run_00511b20.rs` | 93 / 93 | 1 |  |
| forms-027 | `units/fallout_shared/run_005128e0.rs`, `run_00513fa0.rs`, `run_00515220.rs`, `run_00515fb0.rs`, `run_005173d0.rs`, `run_00518f80.rs`, `run_005194d0.rs`, `run_00519b20.rs`, `run_00519cb0.rs`, `run_0051a4c0.rs`, `run_0051af50.rs` | 92 / 92 | 0 |  |
| forms-028 | `units/fallout_shared/run_0051b5f0.rs`, `run_0051d740.rs`, `run_00525a90.rs`, `run_00525c00.rs`, `run_00528cb0.rs`, `run_00528e10.rs`, `run_0052a980.rs`, `run_0052b6a0.rs`, `run_00531720.rs`, `run_00540b70.rs`, `run_00540c20.rs`, `run_00541570.rs`, `run_00555be0.rs`, `run_0055a240.rs`, `run_00564e00.rs`, `run_00565090.rs`, `run_0057cb20.rs`, `run_0057cbe0.rs`, `run_0057d090.rs`, `run_0057e9c0.rs` | 96 / 97 | 1 |  |
| forms-029 | `units/fallout_shared/run_00590d00.rs` | 36 / 36 | 0 |  |
| forms-030 | `units/fallout_shared/run_005805c0.rs`, `run_005822a0.rs`, `run_00582be0.rs`, `run_00589450.rs`, `run_005898c0.rs`, `run_00589d30.rs`, `run_0058b3f0.rs`, `run_0058b770.rs`, `run_0058bb50.rs`, `run_0058cba0.rs`, `run_0058d670.rs`, `run_0058db40.rs`, `run_0058e790.rs`, `run_0058ffd0.rs`, `run_005904a0.rs`, `run_00593210.rs`, `run_00593370.rs`, `run_00594d60.rs` | 98 / 98 | 0 |  |
| forms-031 | `units/fallout_shared/run_00595310.rs`, `run_005963d0.rs`, `run_00599550.rs`, `run_0059a370.rs`, `run_0059bd50.rs`, `run_005a6150.rs`, `run_005a7110.rs`, `run_005a7400.rs` | 99 / 99 | 1 |  |
| forms-032 | `units/fallout_shared/run_005ec4d0.rs` | 36 / 36 | 0 |  |
| forms-033 | `units/fallout_shared/run_005e0830.rs`, `run_005e0a30.rs`, `run_005e0ad0.rs`, `run_005e28b0.rs`, `run_005e3630.rs`, `run_005e3d20.rs`, `run_005e4970.rs`, `run_005e58e0.rs`, `run_005e72c0.rs`, `run_005e78f0.rs`, `run_005e7f00.rs`, `run_005e9480.rs`, `run_005e9560.rs`, `run_005ec040.rs`, `run_005ef650.rs`, `run_005efbc0.rs`, `run_005efdd0.rs`, `run_005f0040.rs`, `run_005f0640.rs`, `run_005f4d60.rs` | 100 / 100 | 1 |  |
| forms-034 | `units/fallout_shared/run_005f5630.rs`, `run_005f6ed0.rs`, `run_005fbf70.rs`, `run_005fc220.rs`, `run_005fda00.rs`, `run_005fde80.rs` | 93 / 93 | 0 |  |
| forms-035 | `units/fallout_shared/run_005ff2e0.rs`, `run_00600f70.rs`, `run_0060d720.rs`, `run_006151d0.rs`, `run_006167d0.rs`, `run_00616ce0.rs`, `run_00617da0.rs`, `run_00618390.rs`, `run_0061c120.rs`, `run_0061c330.rs`, `run_00644400.rs` | 90 / 90 | 1 |  |
| forms-036 | `units/fallout_shared/run_00647960.rs`, `run_0066de80.rs`, `run_0066e010.rs`, `run_0066e910.rs`, `run_00670430.rs`, `run_00670700.rs`, `run_00670880.rs`, `run_00670a50.rs`, `run_00670b60.rs`, `tesammo.rs`, `tesammoeffect.rs`, `tesanimation.rs`, `tesattackdamageform.rs`, `tesbipedmodelform.rs`, `tescaravan.rs` | 92 / 92 | 0 |  |
| forms-037 | `units/fallout_shared/tescontainer.rs` | 30 / 30 | 1 |  |
| forms-038 | `units/fallout_shared/tescreature.rs` | 50 / 50 | 0 |  |
| forms-039 | `units/fallout_shared/tesdatahandler.rs` 0045d270-00462ec0 | 77 / 78 | 1 |  |
| forms-040 | `units/fallout_shared/tesdatahandler.rs` 00462ee0-0046feb0 | 77 / 78 | 0 |  |
| forms-041 | `units/fallout_shared/teseffectshader.rs` | 33 / 33 | 0 |  |
| forms-042 | `units/fallout_shared/tesfile.rs` 00470650-00473110 | 53 / 53 | 0 |  |
| forms-043 | `units/fallout_shared/tesfile.rs` 00473180-00474880 | 52 / 52 | 0 |  |
| forms-044 | `units/fallout_shared/tescasinochips.rs`, `teschallenge.rs`, `tesclass.rs`, `tesclimate.rs`, `tesdescription.rs`, `tesenchantableform.rs`, `teseyes.rs`, `tesfaction.rs`, `tesflora.rs`, `tesform.rs`, `tesfullname.rs` | 86 / 86 | 1 |  |
| forms-045 | `units/fallout_shared/tesidlemanager.rs` | 38 / 38 | 0 |  |
| forms-046 | `units/fallout_shared/tesimagespacemodifier.rs` | 32 / 32 | 0 |  |
| forms-047 | `units/fallout_shared/tesfurniture.rs`, `teshair.rs`, `teshealthform.rs`, `tesidleform.rs`, `tesimagespace.rs`, `tesimagespacemodifiableform.rs`, `teslandtexture.rs`, `teslevcreature.rs`, `tesleveledlist.rs`, `teslight.rs`, `tesloadscreen.rs`, `tesloadscreentype.rs` | 96 / 96 | 0 |  |
| forms-048 | `units/fallout_shared/tesnpc.rs` 00601170-00607850 | 58 / 58 | 1 |  |
| forms-049 | `units/fallout_shared/tesnpc.rs` 006078e0-0060bed0 | 57 / 57 | 0 |  |
| forms-050 | `units/fallout_shared/tesmodel.rs`, `tesmodellist.rs`, `tesmodeltextureswap.rs`, `tesobject.rs`, `tesobjectacti.rs`, `tesobjectanio.rs`, `tesobjectarma.rs`, `tesobjectarmo.rs`, `tesobjectbook.rs`, `tesobjectclot.rs` | 87 / 87 | 1 |  |
| forms-051 | `units/fallout_shared/tesobjectweap.rs` | 44 / 44 | 2 |  |
| forms-052 | `units/fallout_shared/tesrace.rs` | 41 / 41 | 0 |  |
| forms-053 | `units/fallout_shared/tesobjectcont.rs`, `tesobjectdoor.rs`, `tesobjectimod.rs`, `tesobjectmisc.rs`, `tesobjectstat.rs`, `tesobjecttree.rs`, `tesparameters.rs`, `tesproduceform.rs`, `tesraceform.rs` | 88 / 88 | 1 |  |
| forms-054 | `units/fallout_shared/tessaveloadgame.rs` 00486a90-00858600 | 60 / 60 | 0 |  |
| forms-055 | `units/fallout_shared/tessaveloadgame.rs` 008586a0-00861640 | 59 / 59 | 0 |  |
| forms-056 | `units/fallout_shared/tessaveloadgame_p2.rs` | 71 / 71 | 0 |  |
| forms-057 | `units/fallout_shared/tesreactionform.rs`, `tesrecipe.rs`, `tesreputation.rs`, `tesresponse.rs`, `tesscriptableform.rs`, `tesskill.rs`, `tessound.rs`, `tessoundfile.rs`, `tesspelllist.rs`, `testexture.rs` | 90 / 90 | 0 |  |
| forms-058 | `units/fallout_shared/testopicinfo.rs` | 44 / 44 | 0 |  |
| forms-059 | `units/fallout_shared/teswaterform.rs` | 31 / 31 | 0 |  |
| forms-060 | `units/fallout_shared/testopic.rs`, `tesvalueform.rs`, `tesweather.rs`, `tesweatherlist.rs`, `tesweightform.rs` | 62 / 62 | 3 |  |
| forms-061 | `units/unplaced/run_004012a0.rs`, `run_00471400.rs`, `run_004726f0.rs`, `run_0059b270.rs`, `run_00601750.rs`, `run_00854ea0.rs`, `run_00856380.rs` | 42 / 42 | 1 |  |

## engine-fallout-interface

Files are under `crates/engine-fallout-interface/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| interface-001 | `units/fallout_dialogue/menutopic.rs` | 30 / 30 | 0 |  |
| interface-002 | `units/fallout_dialogue/conversation.rs`, `dialogueitem.rs`, `dialogueresponse.rs`, `run_0083d130.rs` | 44 / 44 | 0 |  |
| interface-003 | `units/fallout_interface/bartermenu.rs` | 45 / 45 | 3 |  |
| interface-004 | `units/fallout_interface/blackjackmenu.rs` | 38 / 38 | 0 |  |
| interface-005 | `units/fallout_interface/caravanmenu.rs` | 81 / 81 | 0 |  |
| interface-006 | `units/fallout_interface/companionwheelmenu.rs` | 30 / 30 | 1 |  |
| interface-007 | `units/fallout_interface/computersmenu.rs` | 53 / 53 | 0 |  |
| interface-008 | `units/fallout_interface/containermenu.rs` | 37 / 37 | 2 |  |
| interface-009 | `units/fallout_interface/dialogmenu.rs` | 41 / 41 | 0 |  |
| interface-010 | `units/fallout_interface/animatingtext.rs`, `bgsmenupacker.rs`, `bookmenu.rs`, `chargenmenu.rs`, `creditsmenu.rs`, `fadermanager.rs`, `fohudeffectmanager.rs` | 85 / 85 | 1 |  |
| interface-011 | `units/fallout_interface/hackingmenu.rs` | 57 / 57 | 0 |  |
| interface-012 | `units/fallout_interface/fopipboymanager.rs`, `forenderedmenu.rs`, `forenderedmenuracesex.rs`, `forenderedterminal.rs`, `fovatseffectmanager.rs` | 92 / 92 | 0 |  |
| interface-013 | `units/fallout_interface/hudmainmenu.rs` | 89 / 89 | 2 |  |
| interface-014 | `units/fallout_interface/interfacemanager.rs` 00709fd0-00713e20 | 52 / 54 | 0 |  |
| interface-015 | `units/fallout_interface/interfacemanager.rs` 00713ee0-007170a0 | 53 / 53 | 0 |  |
| interface-016 | `units/fallout_interface/interfacemanager_p2.rs` | 67 / 67 | 0 |  |
| interface-017 | `units/fallout_interface/inventorymenu.rs` | 31 / 31 | 4 |  |
| interface-018 | `units/fallout_interface/levelupmenu.rs` | 56 / 56 | 0 |  |
| interface-019 | `units/fallout_interface/loadingmenu.rs` | 80 / 80 | 1 |  |
| interface-020 | `units/fallout_interface/lovetestermenu.rs` | 36 / 36 | 0 |  |
| interface-021 | `units/fallout_interface/messagemenu.rs` | 37 / 37 | 0 |  |
| interface-022 | `units/fallout_interface/racesexmenu.rs` | 83 / 83 | 3 |  |
| interface-023 | `units/fallout_interface/recipemenu.rs` | 67 / 67 | 1 |  |
| interface-024 | `units/fallout_interface/hotkeyswheel.rs`, `interface.rs`, `itemmodmenu.rs`, `lockpickmenu.rs`, `mapmenu.rs`, `menuconsole.rs`, `playernameentrymenu.rs`, `quantitymenu.rs`, `repairmenu.rs` | 98 / 98 | 2 |  |
| interface-025 | `units/fallout_interface/repairservicesmenu.rs`, `roulettemenu.rs`, `run_007001f0.rs`, `run_00700480.rs`, `run_00701500.rs`, `run_007021b0.rs`, `run_00704370.rs`, `run_007043c0.rs`, `run_00705fc0.rs`, `run_00706060.rs`, `run_00709f00.rs`, `run_0072ce90.rs`, `run_007315e0.rs`, `run_0073ac90.rs`, `run_0073b6e0.rs`, `run_00753230.rs`, `run_00754b40.rs`, `run_00759eb0.rs`, `run_0075f070.rs`, `run_00761630.rs`, `run_007617a0.rs`, `run_007653f0.rs`, `run_007832a0.rs`, `run_00784a40.rs`, `run_00788390.rs`, `run_00788440.rs`, `run_0078d900.rs`, `run_007a8790.rs`, `run_007a8a10.rs`, `run_007ab670.rs` | 99 / 99 | 0 |  |
| interface-026 | `units/fallout_interface/specialbookmenu.rs` | 32 / 32 | 0 |  |
| interface-027 | `units/fallout_interface/startmenu.rs` 00723030-007d0bd0 | 60 / 60 | 1 |  |
| interface-028 | `units/fallout_interface/startmenu.rs` 007d0bf0-007d3a30 | 60 / 60 | 0 |  |
| interface-029 | `units/fallout_interface/startmenu_p2.rs` 007d3aa0-007d6d70 | 54 / 55 | 0 |  |
| interface-030 | `units/fallout_interface/startmenu_p2.rs` 007d6eb0-007da040 | 54 / 54 | 0 |  |
| interface-031 | `units/fallout_interface/surgerymenu.rs` | 32 / 32 | 0 |  |
| interface-032 | `units/fallout_interface/run_007ab810.rs`, `run_007b8d30.rs`, `run_007c06f0.rs`, `run_007c58f0.rs`, `run_007da070.rs`, `run_007e6320.rs`, `run_007e7a80.rs`, `run_007e8840.rs`, `run_007e9130.rs`, `run_007f7380.rs`, `run_007f7770.rs`, `run_007fa8d0.rs`, `run_007fe9c0.rs`, `sleepwaitmenu.rs`, `slotmachinemenu.rs` | 87 / 87 | 0 |  |
| interface-033 | `units/fallout_interface/vatsmenu.rs` | 66 / 66 | 0 |  |
| interface-034 | `units/fallout_interface/traitmenu.rs`, `traitselectmenu.rs`, `tutorialmenu.rs` | 48 / 48 | 0 |  |

## engine-fallout-magic

Files are under `crates/engine-fallout-magic/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| magic-001 | `units/fallout_magic/activeeffect.rs` | 42 / 42 | 0 |  |
| magic-002 | `units/fallout_magic/absorbeffect.rs`, `associateditemeffect.rs`, `bhkcharacterlistenerspell.rs`, `bhktelekinesislistener.rs`, `bounditemeffect.rs`, `calmeffect.rs`, `chameleoneffect.rs`, `commandcreatureeffect.rs`, `commandeffect.rs`, `commandhumanoideffect.rs`, `concussioneffect.rs`, `cureeffect.rs`, `darknesseffect.rs`, `demoralizeeffect.rs`, `detectlifeeffect.rs` | 98 / 98 | 0 |  |
| magic-003 | `units/fallout_magic/magicballprojectile.rs` | 31 / 31 | 0 |  |
| magic-004 | `units/fallout_magic/magiccaster.rs` | 35 / 35 | 0 |  |
| magic-005 | `units/fallout_magic/disintegratearmoreffect.rs`, `disintegrateweaponeffect.rs`, `dispeleffect.rs`, `frenzyeffect.rs`, `invisibilityeffect.rs`, `lighteffect.rs`, `limbconditioneffect.rs`, `lockeffect.rs`, `magicboltprojectile.rs`, `magicfogprojectile.rs` | 86 / 86 | 0 |  |
| magic-006 | `units/fallout_magic/magicshaderhiteffect.rs` | 50 / 51 | 0 |  |
| magic-007 | `units/fallout_magic/magictarget.rs` | 34 / 34 | 0 |  |
| magic-008 | `units/fallout_magic/magichiteffect.rs`, `magiclight.rs`, `magicmodelhiteffect.rs`, `magicprojectile.rs`, `magicsprayprojectile.rs`, `nighteyeeffect.rs`, `nonactormagiccaster.rs`, `nonactormagictarget.rs`, `openeffect.rs`, `paralysiseffect.rs`, `reanimateeffect.rs` | 97 / 97 | 0 |  |
| magic-009 | `units/fallout_magic/run_00803d30.rs`, `run_00806c20.rs`, `run_00806eb0.rs`, `run_008070d0.rs`, `run_00807bf0.rs`, `run_0080a900.rs`, `run_0080ac70.rs`, `run_0080b370.rs`, `run_0080b4e0.rs`, `run_0080ba90.rs`, `run_0080bbf0.rs`, `run_0080bff0.rs`, `run_0080c260.rs`, `run_0080c490.rs`, `run_0080c890.rs`, `run_0080cc70.rs`, `run_0080cec0.rs`, `run_0080d120.rs`, `run_0080d430.rs`, `run_0080d6b0.rs`, `run_0080d880.rs`, `run_0080db30.rs`, `run_0080f2b0.rs`, `run_0080f390.rs`, `run_0080f660.rs`, `run_008117d0.rs`, `run_00819250.rs`, `run_0081a920.rs`, `run_0081b650.rs`, `run_0081c530.rs`, `run_0081db60.rs`, `run_0081f000.rs`, `run_00822780.rs`, `run_008229d0.rs`, `run_008255a0.rs`, `run_00825740.rs` | 99 / 99 | 0 |  |
| magic-010 | `units/fallout_magic/run_00825a10.rs`, `run_008260b0.rs`, `run_00826260.rs`, `run_0082ba60.rs`, `scripteffect.rs`, `shieldeffect.rs`, `summoncreatureeffect.rs`, `sundamageeffect.rs`, `telekinesiseffect.rs`, `turnundeadeffect.rs` | 99 / 100 | 0 |  |
| magic-011 | `units/fallout_magic/valueandconditionseffect.rs`, `valuemodifiereffect.rs`, `vampirismeffect.rs` | 30 / 30 | 0 |  |
| magic-012 | `units/fallout_shared_magic/effectitem.rs`, `run_0040dee0.rs`, `spellitem.rs` | 91 / 91 | 0 |  |
| magic-013 | `units/fallout_shared_magic/alchemyitem.rs`, `effectarchetype.rs`, `effectitemlist.rs`, `effectsetting.rs`, `effectsettingcollection.rs`, `enchantmentitem.rs`, `ingredientitem.rs` | done (0 / 99) | 0 |  |
| magic-014 | `units/fallout_shared_magic/magicformulas.rs`, `magicitem.rs`, `magicitemobject.rs`, `magicsystem.rs`, `run_00402bc0.rs`, `run_00402d00.rs`, `run_00403720.rs`, `run_00403b30.rs`, `run_00406f60.rs`, `run_00408b20.rs`, `run_00409060.rs`, `run_004098d0.rs`, `run_00409da0.rs`, `run_0040c0e0.rs`, `run_0040ca10.rs` | 97 / 97 | 0 |  |
| magic-015 | `units/fallout_shared_tempeffects/bstempeffectgeometrydecal.rs` | 32 / 32 | 0 |  |
| magic-016 | `units/fallout_shared_tempeffects/bstempeffectsimpledecal.rs` | 31 / 31 | 0 |  |
| magic-017 | `units/fallout_shared_tempeffects/bstecreatetask.rs`, `bstempeffect.rs`, `bstempeffectdebris.rs`, `bstempeffectparticle.rs`, `run_00682510.rs`, `run_0068a8d0.rs`, `run_0068ab60.rs` | 84 / 84 | 0 |  |

## engine-fallout-misc

Files are under `crates/engine-fallout-misc/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| misc-001 | `units/fallout_audio/falloutaudiomedia.rs` | 34 / 34 | 0 |  |
| misc-002 | `units/fallout_audio/falloutradio.rs` | 73 / 73 | 0 |  |
| misc-003 | `units/d3dx9/d3dxmath.rs`, `units/fallout_audio/falloutaudio.rs`, `impactmixer.rs`, `run_0082f140.rs`, `run_0082f760.rs`, `run_00831e00.rs`, `run_00831eb0.rs`, `run_008373f0.rs`, `run_008374e0.rs` | 85 / 85 | 0 |  |
| misc-004 | `units/fallout_misc/bgsreconstructformsinallfilesmap.rs` | 98 / 98 | 0 |  |
| misc-005 | `units/fallout_debug/bssenddebugpage.rs`, `debugtextmanager.rs`, `debugtextscriptprofiler.rs`, `debugtexttexture.rs`, `units/fallout_misc/appmemory.rs`, `appmemory_xenon.rs`, `bgschangeflags.rs`, `bgsloadformbuffer.rs`, `bgsloadgamebuffer.rs`, `bgsloadgamesubbuffer.rs`, `bgsmovieplayer.rs`, `bgssaveformbuffer.rs` | 93 / 93 | 3 |  |
| misc-006 | `units/fallout_misc/bgssaveloadgame.rs` | 90 / 92 | 1 |  |
| misc-007 | `units/fallout_misc/bgssavegamebuffer.rs`, `bgssaveloadchangesmap.rs`, `bgssaveloaddefines.rs`, `bgssaveloadfile.rs`, `bgssaveloadformidmap.rs`, `bgssaveloadglobaldata.rs` | 97 / 98 | 0 |  |
| misc-008 | `units/fallout_misc/bgssaveloadmanager.rs` | 58 / 58 | 0 |  |
| misc-009 | `units/fallout_misc/bgssaveloadreferencesmap.rs` | 30 / 30 | 0 |  |
| misc-010 | `units/fallout_misc/bgssaveloadstructs.rs` | 32 / 32 | 0 |  |
| misc-011 | `units/fallout_misc/garbagecollector.rs` | 31 / 31 | 0 |  |
| misc-012 | `units/fallout_misc/main.rs` 0086a480-0086c790 | 55 / 55 | 3 |  |
| misc-013 | `units/fallout_misc/main.rs` 0086c850-0086ff70 | 54 / 54 | 2 |  |
| misc-014 | `units/fallout_misc/main_p2.rs` | 74 / 74 | 1 |  |
| misc-015 | `units/fallout_misc/bgssaveloadheader.rs`, `bgssaveloadhistory.rs`, `bgssaveloadinitialdata.rs`, `bgsunloadedformbuffer.rs`, `calendar.rs`, `memorylevelmanager.rs`, `memorymanagerfile.rs`, `run_00840f70.rs`, `run_00841120.rs`, `run_00845230.rs`, `run_008467b0.rs`, `run_00846b60.rs`, `run_00846de0.rs`, `run_00847d00.rs`, `run_00847db0.rs`, `run_0084bb50.rs`, `run_0084e320.rs`, `run_00865980.rs`, `run_008660b0.rs`, `run_008661e0.rs`, `run_00866690.rs`, `run_00867510.rs` | 98 / 99 | 1 |  |
| misc-016 | `units/fallout_misc/run_00869600.rs` | 36 / 36 | 0 |  |
| misc-017 | `units/fallout_misc/taskqueueinterface.rs` | 68 / 70 | 0 |  |
| misc-018 | `units/fallout_misc/run_00867de0.rs`, `run_008693c0.rs`, `run_00877fc0.rs`, `run_008782b0.rs`, `run_00878860.rs`, `run_008798e0.rs`, `run_0087a6b0.rs`, `run_0087a8b0.rs`, `scenegraph.rs`, `screenshot.rs`, `seendata.rs`, `units/fallout_shared_settings/xgamesetting.rs`, `units/remotelog/socket.rs`, `units/unplaced/run_0070bbe0.rs`, `units/xapilib/closehandle.rs`, `getfilesizeex.rs`, `xcontent.rs` | 88 / 88 | 0 |  |

## engine-fallout-pathfinding

Files are under `crates/engine-fallout-pathfinding/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| pathfinding-001 | `units/fallout_shared_pathfinding/navmesh.rs` | done (0 / 70) | 0 |  |
| pathfinding-002 | `units/fallout_shared_pathfinding/navmesh_loadsave.rs` | done (0 / 40) | 0 |  |
| pathfinding-003 | `units/fallout_shared_pathfinding/navmesh_util.rs` | done (0 / 83) | 0 |  |
| pathfinding-004 | `units/fallout_shared_pathfinding/navmeshinfomap.rs` | done (0 / 40) | 0 |  |
| pathfinding-005 | `units/fallout_shared_pathfinding/navmeshobstaclecutter.rs` | done (0 / 42) | 0 |  |
| pathfinding-006 | `units/fallout_shared_pathfinding/navmeshobstaclemanager.rs` 00559120-006c5b20 | done (0 / 53) | 0 |  |
| pathfinding-007 | `units/fallout_shared_pathfinding/navmeshobstaclemanager.rs` 006c5c50-006c77a0 | done (0 / 53) | 0 |  |
| pathfinding-008 | `units/fallout_shared_pathfinding/navmeshpovsearch.rs` | done (0 / 66) | 0 |  |
| pathfinding-009 | `units/fallout_shared_pathfinding/navmeshrender.rs` | 35 / 35 | 0 |  |
| pathfinding-010 | `units/fallout_shared_pathfinding/navmeshsearch.rs` | 38 / 38 | 0 |  |
| pathfinding-011 | `units/fallout_shared_pathfinding/pathbuilder.rs` | 10 / 73 | 0 |  |
| pathfinding-012 | `units/fallout_shared_pathfinding/pathfind.rs` 0049f210-006d74c0 | 3 / 64 | 0 |  |
| pathfinding-013 | `units/fallout_shared_pathfinding/pathfind.rs` 006d7a20-006dc070 | done (0 / 64) | 0 |  |
| pathfinding-014 | `units/fallout_shared_pathfinding/navmeshbounds.rs`, `navmeshgrid.rs`, `navmeshinfo.rs`, `navmeshinfosearch.rs`, `navmeshmath.rs`, `navmeshobstacletask.rs`, `navmeshportal.rs`, `navmeshsearchclosepoint.rs`, `navmeshsearchflee.rs`, `navmeshsearchhide.rs`, `navmeshsearchlos.rs`, `navmeshsearchmaxcost.rs`, `navmeshsearchmultiplegoals.rs`, `navmeshsearchslpoint.rs`, `pathingdebuggeometry.rs` | 29 / 84 | 0 | #1161, #1142, #1154 |
| pathfinding-015 | `units/fallout_shared_pathfinding/pathinglosgridmap.rs` | done (0 / 37) | 0 | #1158 |
| pathfinding-016 | `units/fallout_shared_pathfinding/pathingrequest.rs` | done (0 / 34) | 0 |  |
| pathfinding-017 | `units/fallout_shared_pathfinding/pathinglocation.rs`, `pathinglosmap.rs`, `pathingrequestclosepoint.rs`, `pathingrequestcover.rs`, `pathingrequestcoveredmove.rs`, `pathingrequestflee.rs`, `pathingrequesthide.rs`, `pathingrequestoptimallocation.rs` | 26 / 89 | 0 | #1156, #1152 |
| pathfinding-018 | `units/fallout_shared_pathfinding/pathingsolution.rs` | done (0 / 52) | 0 |  |
| pathfinding-019 | `units/fallout_shared_pathfinding/pathmanager.rs` | 35 / 40 | 0 | #1229 |
| pathfinding-020 | `units/fallout_shared_pathfinding/pathsmootherpov.rs` | done (0 / 63) | 0 |  |
| pathfinding-021 | `units/fallout_shared_pathfinding/pathingsearchraycast.rs`, `pathsmoother.rs`, `run_00692290.rs`, `run_006927d0.rs`, `run_0069d0f0.rs`, `run_0069dd50.rs`, `run_0069e090.rs`, `run_006a68b0.rs`, `run_006a8a30.rs`, `run_006ac010.rs`, `run_006ad180.rs`, `run_006b4850.rs`, `run_006b5560.rs`, `run_006b5cd0.rs`, `run_006b9790.rs` | 14 / 96 | 0 |  |
| pathfinding-022 | `units/fallout_shared_pathfinding/run_006bab00.rs`, `run_006bc870.rs`, `run_006bfd40.rs`, `run_006c00d0.rs`, `run_006c75c0.rs`, `run_006c7850.rs`, `run_006c8a90.rs`, `run_006c8d00.rs`, `run_006cfe30.rs`, `run_006d03a0.rs`, `run_006dbde0.rs`, `run_006dc100.rs`, `run_006dc890.rs`, `run_006dc9f0.rs`, `run_006df200.rs`, `run_006e1280.rs`, `run_006e2210.rs`, `run_006e3c90.rs`, `run_006e3e70.rs` | 6 / 100 | 0 |  |
| pathfinding-023 | `units/fallout_shared_pathfinding/run_006e6da0.rs`, `run_006e6f90.rs`, `run_006e7620.rs`, `run_006f31f0.rs`, `teleportdoorsearch.rs`, `teleportpath.rs`, `virtualpathingnode.rs`, `units/unplaced/run_006f50b0.rs` | 1 / 58 | 0 |  |

## engine-fallout-script

Files are under `crates/engine-fallout-script/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| script-001 | `units/fallout_shared/run_0060bef0.rs` | 31 / 31 | 0 |  |
| script-002 | `units/fallout_shared/tesconditionfunctions.rs` 0059bfa0-0059f450 | 78 / 78 | 0 |  |
| script-003 | `units/fallout_shared/tesconditionfunctions.rs` 0059f540-005a29d0 | 77 / 77 | 0 |  |
| script-004 | `units/fallout_shared/tesconditionfunctions_p2.rs` 005a2a50-005a4480 | 58 / 58 | 0 |  |
| script-005 | `units/fallout_shared/tesconditionfunctions_p2.rs` 005a4520-005a60f0 | 58 / 58 | 1 |  |
| script-006 | `units/fallout_shared/tesscript.rs` | 61 / 61 | 0 |  |
| script-007 | `units/fallout_shared/tesscriptcompiler.rs` | 34 / 34 | 1 |  |
| script-008 | `units/fallout_shared/tesscriptfunctions.rs` 005b4b20-005b9540 | 81 / 81 | 2 |  |
| script-009 | `units/fallout_shared/tesscriptfunctions.rs` 005b9640-005df5d0 | 80 / 80 | 0 |  |
| script-010 | `units/fallout_shared/tesscriptfunctions_p2.rs` 005bc430-005bfbb0 | 60 / 60 | 0 |  |
| script-011 | `units/fallout_shared/tesscriptfunctions_p2.rs` 005bfbd0-005c4210 | 59 / 59 | 0 |  |
| script-012 | `units/fallout_shared/tesscriptfunctions_p3.rs` 005c42d0-005c6f50 | 58 / 58 | 1 |  |
| script-013 | `units/fallout_shared/tesscriptfunctions_p3.rs` 005c6fb0-005c83f0 | 57 / 57 | 0 |  |
| script-014 | `units/fallout_shared/tesscriptfunctions_p4.rs` | 90 / 90 | 0 |  |
| script-015 | `units/fallout_shared/tesscriptfunctions_p5.rs` 005cd990-005cf860 | 60 / 60 | 0 |  |
| script-016 | `units/fallout_shared/tesscriptfunctions_p5.rs` 005cfc50-005d2130 | 60 / 60 | 0 |  |
| script-017 | `units/fallout_shared/tesscriptfunctions_p6.rs` 005d21e0-005d4af0 | 60 / 60 | 1 |  |
| script-018 | `units/fallout_shared/tesscriptfunctions_p6.rs` 005d4b40-005d7c20 | 60 / 60 | 0 |  |
| script-019 | `units/fallout_shared/tesscriptfunctions_p7.rs` 005d7d30-005d97b0 | 59 / 59 | 0 |  |
| script-020 | `units/fallout_shared/tesscriptfunctions_p7.rs` 005d9810-005db7b0 | 60 / 60 | 0 |  |
| script-021 | `units/fallout_shared/tesscriptfunctions_p8.rs` 005db810-005de080 | 59 / 59 | 0 |  |
| script-022 | `units/fallout_shared/tesscriptfunctions_p8.rs` 005de0a0-005e02e0 | 58 / 58 | 0 |  |
| script-023 | `units/fallout_shared/tesscriptfunctions_p9.rs` | 32 / 32 | 0 |  |
| script-024 | `units/fallout_shared/foscriptfunctions.rs`, `run_005b4550.rs`, `run_0060f240.rs`, `run_0060f3a0.rs`, `run_0060f4a0.rs`, `run_0060f5f0.rs`, `run_0060ff70.rs`, `run_00610210.rs`, `run_00681220.rs`, `run_00681600.rs`, `tescondition.rs`, `tesconditionitem.rs`, `tesquest.rs`, `tesqueststage.rs`, `tesquesttarget.rs`, `tesscriptrunmanager.rs`, `tesscriptvariable.rs`, `units/unplaced/run_005c8a50.rs` | 86 / 86 | 0 |  |

## engine-fallout-unplaced-a

Files are under `crates/engine-fallout-unplaced-a/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| unplaced-a-001 | `units/unplaced/run_004019b0.rs` | 35 / 35 | 0 |  |
| unplaced-a-002 | `units/unplaced/run_00401000.rs`, `run_00402b10.rs`, `run_00405570.rs`, `run_004056d0.rs`, `run_00406cc0.rs`, `run_00407600.rs`, `run_00407820.rs`, `run_00408c30.rs`, `run_0040e600.rs`, `run_00418d20.rs`, `run_00418e30.rs`, `run_00426020.rs`, `run_00439680.rs`, `run_004410d0.rs`, `run_004424c0.rs`, `run_00442600.rs`, `run_0044bd60.rs`, `run_0044c000.rs`, `run_0044c8e0.rs`, `run_0044ccd0.rs`, `run_0044d510.rs`, `run_0044dec0.rs`, `run_0044edd0.rs` | 97 / 98 | 0 |  |
| unplaced-a-003 | `units/unplaced/run_00453850.rs`, `run_004538e0.rs`, `run_004564f0.rs`, `run_00456540.rs`, `run_00456a20.rs`, `run_00456a60.rs`, `run_0045cb90.rs`, `run_00460fb0.rs`, `run_00461070.rs`, `run_004610d0.rs`, `run_00461190.rs`, `run_004612b0.rs`, `run_0046ffb0.rs`, `run_00470040.rs`, `run_00486ab0.rs`, `run_00486b80.rs`, `run_00486c80.rs`, `run_004887a0.rs`, `run_0049f1c0.rs`, `run_004a9850.rs`, `run_004a99d0.rs`, `run_004ae6a0.rs`, `run_004b0260.rs` | 99 / 99 | 0 |  |
| unplaced-a-004 | `units/unplaced/run_004b0530.rs`, `run_004b4a10.rs`, `run_004b5510.rs`, `run_004b5570.rs`, `run_004b61d0.rs`, `run_004deb30.rs`, `run_004e0050.rs`, `run_004ed8c0.rs`, `run_004ed9d0.rs`, `run_004edad0.rs`, `run_004edbd0.rs`, `run_004edcc0.rs`, `run_004f05a0.rs`, `run_004f10d0.rs`, `run_004f12b0.rs`, `run_004f7ca0.rs`, `run_004f8a30.rs`, `run_004f8a90.rs`, `run_00502180.rs`, `run_00502cd0.rs`, `run_00505cf0.rs`, `run_00505dd0.rs`, `run_00507610.rs`, `run_005076c0.rs`, `run_00507700.rs` | 98 / 100 | 0 |  |
| unplaced-a-005 | `units/unplaced/run_00507780.rs`, `run_0051f4d0.rs`, `run_0051f570.rs`, `run_0051f5f0.rs`, `run_00521480.rs`, `run_005215a0.rs`, `run_00522020.rs`, `run_005224c0.rs`, `run_00526410.rs`, `run_00526ae0.rs`, `run_00537d60.rs`, `run_005380d0.rs`, `run_00558f80.rs`, `run_00559080.rs`, `run_00559230.rs`, `run_00559490.rs`, `run_005594e0.rs`, `run_0056e690.rs`, `run_00574900.rs`, `run_0059bb30.rs`, `run_005a8080.rs`, `run_005ae270.rs`, `run_005ae3d0.rs`, `run_005c8740.rs`, `run_005eeb70.rs`, `run_005eefc0.rs`, `run_005f2b60.rs`, `run_005f3710.rs`, `run_005f7460.rs`, `run_005f75b0.rs`, `run_005f8bb0.rs`, `run_005f8bf0.rs` | 95 / 95 | 0 |  |
| unplaced-a-006 | `units/unplaced/run_005f9820.rs`, `run_005f9b70.rs`, `run_00600ab0.rs`, `run_00600b90.rs`, `run_00601370.rs`, `run_00602170.rs`, `run_00619a70.rs`, `run_00619b60.rs`, `run_00619f20.rs`, `run_0061b9d0.rs`, `run_0061ba10.rs`, `run_0061bf50.rs`, `run_0061c090.rs`, `run_0061f220.rs`, `run_00621480.rs`, `run_006214d0.rs`, `run_00624210.rs`, `run_00624bb0.rs`, `run_006286f0.rs`, `run_00631180.rs`, `run_00632f90.rs`, `run_0063fa10.rs`, `run_00642660.rs` | 98 / 98 | 0 |  |
| unplaced-a-007 | `units/unplaced/run_0065cfb0.rs` 0065cfb0-0065e170 | 63 / 63 | 0 |  |
| unplaced-a-008 | `units/unplaced/run_0065cfb0.rs` 0065e1a0-0065f0c0 | 63 / 63 | 0 |  |
| unplaced-a-009 | `units/unplaced/run_006426a0.rs`, `run_00642860.rs`, `run_00645380.rs`, `run_00645c60.rs`, `run_00649530.rs`, `run_006502f0.rs`, `run_006505d0.rs`, `run_00650780.rs`, `run_00650910.rs`, `run_00653e50.rs`, `run_006546e0.rs`, `run_006586c0.rs`, `run_00658aa0.rs`, `run_0065bee0.rs`, `run_0065c2c0.rs`, `run_0065cc30.rs`, `run_00665cb0.rs` | 100 / 100 | 0 |  |
| unplaced-a-010 | `units/unplaced/run_00666020.rs`, `run_00666080.rs`, `run_0066d9e0.rs`, `run_0066dab0.rs`, `run_006730a0.rs`, `run_00673420.rs`, `run_00682320.rs`, `run_0069b920.rs`, `run_0069d050.rs`, `run_006abdc0.rs`, `run_006be0c0.rs`, `run_006be630.rs`, `run_006bebd0.rs`, `run_006bec40.rs`, `run_006bf2d0.rs`, `run_006bf3c0.rs`, `run_006bf730.rs`, `run_006bf870.rs`, `run_006bfab0.rs`, `run_006bfb30.rs`, `run_006c61b0.rs`, `run_006c62d0.rs`, `run_006c63b0.rs`, `run_006cf340.rs`, `run_006cf4c0.rs`, `run_006cf610.rs`, `run_006cf700.rs`, `run_006cf820.rs`, `run_006cf8a0.rs`, `run_006cfaa0.rs`, `run_006db330.rs`, `run_006db680.rs`, `run_006db840.rs`, `run_006db930.rs`, `run_006dba30.rs`, `run_006ebf30.rs`, `run_006ec1c0.rs`, `run_006ec410.rs` | done (0 / 96) | 0 |  |
| unplaced-a-011 | `units/unplaced/run_006ed510.rs`, `run_0076b6a0.rs`, `run_0076baa0.rs`, `run_007acb30.rs`, `run_007b52a0.rs`, `run_007b5370.rs`, `run_007cb330.rs`, `run_007d6e60.rs`, `run_007d6e90.rs` | 60 / 60 | 0 |  |
| unplaced-a-012 | `units/unplaced/run_006ecd60.rs`, `run_006f28a0.rs`, `run_006f7540.rs`, `run_006ff380.rs`, `run_006ff4c0.rs`, `run_006ffe10.rs`, `run_0070b790.rs`, `run_0070ec00.rs`, `run_0070ec70.rs`, `run_0070ecb0.rs`, `run_0070ecf0.rs`, `run_0070ed80.rs`, `run_0070ede0.rs`, `run_00711d60.rs`, `run_007123a0.rs`, `run_00717e30.rs`, `run_0071dd50.rs`, `run_00759330.rs` | 96 / 96 | 0 |  |

## engine-fallout-unplaced-b

Files are under `crates/engine-fallout-unplaced-b/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| unplaced-b-001 | `units/unplaced/atexit_irregular.rs` 00fc9090-00fdb4c0 | 77 / 77 | 0 |  |
| unplaced-b-002 | `units/unplaced/atexit_irregular.rs` 00fdb540-00fdcda0 | 76 / 76 | 0 |  |
| unplaced-b-003 | `units/unplaced/atexit_irregular.rs` 00fdcdd0-00fde4d0 | 76 / 76 | 0 |  |
| unplaced-b-004 | `units/unplaced/atexit_irregular_b.rs`, `atexit_irregular_c.rs`, `run_008001b0.rs`, `run_00801450.rs`, `run_008041c0.rs`, `run_008126e0.rs`, `run_00814d40.rs`, `run_00824060.rs`, `run_00824110.rs`, `run_0082d150.rs`, `run_0083b770.rs`, `run_0083d8b0.rs`, `run_0083fd60.rs`, `run_00844840.rs`, `run_00844940.rs`, `run_00844a40.rs`, `run_00844c90.rs`, `run_00844e80.rs`, `run_00844fa0.rs`, `run_0084b630.rs`, `run_0084b720.rs`, `run_0084fbe0.rs`, `run_00850030.rs` | 100 / 100 | 0 |  |
| unplaced-b-005 | `units/unplaced/run_009f98e0.rs` 009f98e0-009faba0 | 72 / 72 | 1 |  |
| unplaced-b-006 | `units/unplaced/run_009f98e0.rs` 009fabb0-009fd180 | 72 / 72 | 0 |  |
| unplaced-b-007 | `units/unplaced/run_009f98e0.rs` 009fd1a0-009febd8 | 71 / 71 | 0 |  |
| unplaced-b-008 | `units/unplaced/run_00a257c0.rs` | 52 / 52 | 0 |  |
| unplaced-b-009 | `units/unplaced/run_00852700.rs`, `run_008528d0.rs`, `run_00864050.rs`, `run_00864100.rs`, `run_00864240.rs`, `run_00867090.rs`, `run_0086d580.rs`, `run_0087d480.rs`, `run_0088b0a0.rs`, `run_0088b0f0.rs`, `run_008a8150.rs`, `run_008c71d0.rs`, `run_008eea60.rs`, `run_0097ce90.rs`, `run_0097e490.rs`, `run_00987820.rs`, `run_009a0260.rs`, `run_009d9ec0.rs`, `run_009d9f00.rs`, `run_00a11e10.rs`, `run_00a22640.rs`, `run_00a232d0.rs`, `run_00a237f0.rs`, `run_00a29470.rs`, `run_00a29580.rs`, `run_00a2f8a0.rs`, `run_00a2f8c0.rs`, `run_00a30370.rs`, `run_00a30540.rs`, `run_00a305e0.rs`, `run_00a31240.rs`, `run_00a316a0.rs`, `run_00a362f0.rs`, `run_00a3da20.rs`, `run_00a3fa30.rs`, `run_00a411c0.rs`, `run_00a471d0.rs`, `run_00a537f0.rs`, `run_00a540d0.rs`, `run_00a54370.rs`, `run_00a54410.rs`, `run_00a57620.rs`, `run_00a57640.rs`, `run_00a57750.rs` | 99 / 100 | 2 |  |
| unplaced-b-010 | `units/unplaced/run_00a57790.rs`, `run_00a5b270.rs`, `run_00a5d7a0.rs`, `run_00a5f1e0.rs`, `run_00a5f4d0.rs`, `run_00a5f7b0.rs`, `run_00a5f860.rs`, `run_00a62030.rs`, `run_00a642a0.rs`, `run_00a64470.rs`, `run_00a6e960.rs`, `run_00a6ea00.rs`, `run_00a72330.rs`, `run_00a724e0.rs`, `run_00a75ec0.rs`, `run_00a7b790.rs`, `run_00a813c0.rs`, `run_00a81760.rs`, `run_00a84810.rs`, `run_00a84ca0.rs`, `run_00a854c0.rs`, `run_00a85580.rs`, `run_00a88970.rs`, `run_00a8f440.rs`, `run_00a92340.rs`, `run_00a950e0.rs`, `run_00a96800.rs`, `run_00a981d0.rs`, `run_00a99950.rs`, `run_00a99a10.rs`, `run_00a99a90.rs`, `run_00a99c40.rs`, `run_00a99cd0.rs`, `run_00a9aea0.rs`, `run_00a9be80.rs`, `run_00aa0250.rs`, `run_00aa0390.rs`, `run_00aa0ab0.rs`, `run_00aa0ad0.rs`, `run_00aa0ff0.rs`, `run_00aa1010.rs`, `run_00aa1a70.rs`, `run_00aa1d10.rs`, `run_00aa1d30.rs`, `run_00aa1d40.rs`, `run_00aa1d60.rs`, `run_00aa2ea0.rs`, `run_00aa34b0.rs`, `run_00aa35a0.rs`, `run_00aa3880.rs`, `run_00aa9760.rs` | 92 / 92 | 3 |  |
| unplaced-b-011 | `units/unplaced/run_00aeabf0.rs` | 39 / 39 | 2 |  |
| unplaced-b-012 | `units/unplaced/run_00b45c00.rs` | 34 / 34 | 0 |  |
| unplaced-b-013 | `units/unplaced/run_00b49e20.rs` | 31 / 31 | 0 |  |
| unplaced-b-014 | `units/unplaced/run_00bc3080.rs` | 35 / 35 | 0 |  |
| unplaced-b-015 | `units/unplaced/run_00c048b0.rs` | 67 / 67 | 1 |  |
| unplaced-b-016 | `units/unplaced/run_00aa9d00.rs`, `run_00aaa730.rs`, `run_00ad5a80.rs`, `run_00ad5e20.rs`, `run_00ad61e0.rs`, `run_00ad6bb0.rs`, `run_00ae8010.rs`, `run_00af3bd0.rs`, `run_00afe590.rs`, `run_00afe7b0.rs`, `run_00aff060.rs`, `run_00b01340.rs`, `run_00b029f0.rs`, `run_00b03b30.rs`, `run_00b43db0.rs`, `run_00b4f510.rs`, `run_00b57ea0.rs`, `run_00b601a0.rs`, `run_00b631d0.rs`, `run_00b71410.rs`, `run_00b79930.rs`, `run_00b79de0.rs`, `run_00ba3aa0.rs`, `run_00ba8630.rs`, `run_00bc3040.rs`, `run_00bc5a80.rs`, `run_00be0870.rs` | 98 / 99 | 0 |  |
| unplaced-b-017 | `units/unplaced/run_00c1a660.rs`, `run_00c312a0.rs`, `run_00c32fb0.rs`, `run_00c64c30.rs`, `run_00c7f060.rs`, `run_00c7f900.rs`, `run_00c852c0.rs`, `run_00c90350.rs`, `run_00c98210.rs`, `run_00c9a620.rs`, `run_00c9a6c0.rs`, `run_00c9d8b0.rs`, `run_00ca9580.rs`, `run_00ca9840.rs`, `run_00cabf30.rs`, `run_00cac860.rs`, `run_00cac900.rs`, `run_00cafea0.rs`, `run_00cb75d0.rs`, `run_00cbb150.rs`, `run_00cbc460.rs`, `run_00cbc550.rs`, `run_00cbf3c0.rs`, `run_00cc1190.rs`, `run_00cc19e0.rs`, `run_00cd7f50.rs`, `run_00cf08c0.rs`, `run_00cf4190.rs`, `run_00cf4bc0.rs`, `run_00d213d0.rs`, `run_00d2c7e0.rs`, `run_00d4ded0.rs`, `run_00d4dfc0.rs`, `run_00d53060.rs` | 100 / 100 | 0 |  |
| unplaced-b-018 | `units/unplaced/run_00ec3020.rs` | 32 / 32 | 0 |  |
| unplaced-b-019 | `units/unplaced/run_00ec36a6.rs` | 31 / 31 | 0 |  |
| unplaced-b-020 | `units/unplaced/run_00d54960.rs`, `run_00d59f40.rs`, `run_00d86680.rs`, `run_00d87910.rs`, `run_00d87940.rs`, `run_00dcb0b0.rs`, `run_00e673f0.rs`, `run_00e74c00.rs`, `run_00e74dc0.rs`, `run_00e7df90.rs`, `run_00e7ec60.rs`, `run_00e80390.rs`, `run_00e80570.rs`, `run_00e91790.rs`, `run_00e91fd0.rs`, `run_00e98aa0.rs`, `run_00e98cb0.rs`, `run_00e98e10.rs`, `run_00ebf7d0.rs`, `run_00ec0280.rs`, `run_00ec1a00.rs`, `run_00ec6da0.rs`, `run_00ec7750.rs`, `run_00ec7ad2.rs`, `run_00ec7ce3.rs` | 99 / 99 | 0 |  |
| unplaced-b-021 | `units/unplaced/run_00ee6236.rs` | 37 / 37 | 0 |  |
| unplaced-b-022 | `units/unplaced/static_init_irregular.rs` 00f35420-00f50b70 | 84 / 84 | 0 |  |
| unplaced-b-023 | `units/unplaced/static_init_irregular.rs` 00f50dd0-00f8f920 | 84 / 84 | 0 |  |
| unplaced-b-024 | `units/unplaced/static_init_irregular.rs` 00f8fa80-00f9adc0 | 84 / 84 | 0 |  |
| unplaced-b-025 | `units/unplaced/static_init_irregular_b.rs` 00f9b040-00fa9fd0 | 86 / 86 | 0 |  |
| unplaced-b-026 | `units/unplaced/static_init_irregular_b.rs` 00faa230-00fb4340 | 85 / 85 | 0 |  |
| unplaced-b-027 | `units/unplaced/static_init_irregular_b.rs` 00fb4390-00fc7810 | 85 / 85 | 0 |  |
| unplaced-b-028 | `units/unplaced/static_init_irregular_d.rs` | 35 / 35 | 0 |  |
| unplaced-b-029 | `units/unplaced/static_init_irregular_e.rs` | 37 / 37 | 0 |  |
| unplaced-b-030 | `units/unplaced/static_init_irregular_f.rs` | 68 / 68 | 0 |  |
| unplaced-b-031 | `units/unplaced/static_init_irregular_g.rs` | 33 / 33 | 0 |  |
| unplaced-b-032 | `units/unplaced/static_init_irregular_h.rs` | 34 / 34 | 0 |  |
| unplaced-b-033 | `units/unplaced/static_init_irregular_j.rs` | 31 / 31 | 0 |  |
| unplaced-b-034 | `units/unplaced/run_00ec811d.rs`, `run_00ecbf60.rs`, `run_00ee6e10.rs`, `run_00ee6e34.rs`, `run_00ee6e46.rs`, `run_00eea520.rs`, `run_00eea550.rs`, `run_00eea650.rs`, `run_00fb56c0.rs`, `run_00fd9bf0.rs`, `static_init_irregular_c.rs`, `static_init_irregular_i.rs` | 77 / 77 | 1 |  |

## engine-gamebryo

Files are under `crates/engine-gamebryo/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| gamebryo-001 | `units/nianimation/bsanimnote.rs`, `bsblendtreadtransfinterpolator.rs`, `bsfrustumfovcontroller.rs`, `bsgrabiknote.rs`, `bslookiknote.rs`, `bsmultitargettreadtransfcontroller.rs`, `bsrotaccumtransfinterpolator.rs` | 95 / 95 | 0 |  |
| gamebryo-002 | `units/nianimation/bstreadtransfinterpolator.rs`, `nialphacontroller.rs`, `nianimationkey.rs`, `niblendaccumtransforminterpolator.rs`, `niblendboolinterpolator.rs`, `niblendcolorinterpolator.rs`, `niblendfloatinterpolator.rs`, `niblendinterpolator.rs` | 92 / 92 | 0 |  |
| gamebryo-003 | `units/nianimation/niblendpoint3interpolator.rs`, `niblendquaternioninterpolator.rs`, `niblendtransforminterpolator.rs`, `nibonelodcontroller.rs`, `nibooldata.rs`, `niboolinterpcontroller.rs`, `niboolinterpolator.rs`, `nibooltimelineinterpolator.rs`, `nibsplinebasisdata.rs` | 97 / 97 | 0 |  |
| gamebryo-004 | `units/nianimation/nibsplinecolorinterpolator.rs`, `nibsplinecompcolorinterpolator.rs`, `nibsplinecompfloatinterpolator.rs`, `nibsplinecomppoint3interpolator.rs`, `nibsplinecomptransforminterpolator.rs`, `nibsplinedata.rs`, `nibsplinefloatinterpolator.rs`, `nibsplineinterpolator.rs`, `nibsplinepoint3interpolator.rs` | 93 / 93 | 0 |  |
| gamebryo-005 | `units/nianimation/nicontrollermanager.rs` | 46 / 46 | 2 |  |
| gamebryo-006 | `units/nianimation/nicontrollersequence.rs` | 51 / 51 | 4 |  |
| gamebryo-007 | `units/nianimation/nibsplinetransforminterpolator.rs`, `nicolordata.rs`, `nicolorextradatacontroller.rs`, `nicolorinterpolator.rs`, `nicolorkey.rs`, `niextradatacontroller.rs`, `niflipcontroller.rs` | 91 / 91 | 0 |  |
| gamebryo-008 | `units/nianimation/nigeommorphercontroller.rs` | 30 / 30 | 0 |  |
| gamebryo-009 | `units/nianimation/nifloatcontroller.rs`, `nifloatdata.rs`, `nifloatextradatacontroller.rs`, `nifloatinterpcontroller.rs`, `nifloatinterpolator.rs`, `nifloatsextradatacontroller.rs`, `nifloatsextradatapoint3controller.rs`, `nigeommorpherupdatetask.rs`, `niinterpcontroller.rs`, `niinterpolator.rs` | 92 / 92 | 0 |  |
| gamebryo-010 | `units/nianimation/nikeybasedinterpolator.rs`, `nikeyframemanager.rs`, `nikfmtool.rs`, `nilightcolorcontroller.rs`, `nilightdimmercontroller.rs`, `nilookatcontroller.rs`, `nilookatinterpolator.rs`, `nimaterialcolorcontroller.rs` | 89 / 89 | 0 |  |
| gamebryo-011 | `units/nianimation/nimorphdata.rs`, `nimultitargettransformcontroller.rs`, `nioldanimationconverter.rs`, `nipathcontroller.rs`, `nipathinterpolator.rs`, `nipoint3interpcontroller.rs` | 91 / 91 | 0 |  |
| gamebryo-012 | `units/nianimation/nipoint3interpolator.rs`, `niposdata.rs`, `niquaternioninterpolator.rs`, `niquattransform.rs`, `nirollcontroller.rs`, `nirotdata.rs`, `nisequence.rs`, `nisequencestreamhelper.rs`, `nisingleinterpcontroller.rs` | 95 / 95 | 0 |  |
| gamebryo-013 | `units/nianimation/nistringpalette.rs`, `nitextkey.rs`, `nitextkeyextradata.rs`, `nitexturetransformcontroller.rs`, `nitransformcontroller.rs`, `nitransformdata.rs`, `nitransforminterpolator.rs` | 92 / 92 | 0 |  |
| gamebryo-014 | `units/nianimation/run_00a298f0.rs` | 54 / 54 | 0 |  |
| gamebryo-015 | `units/nianimation/run_00a2bde0.rs` | 58 / 58 | 1 |  |
| gamebryo-016 | `units/nianimation/niuvcontroller.rs`, `niuvdata.rs`, `niviscontroller.rs`, `run_00a26d70.rs`, `run_00a276a0.rs`, `run_00a289b0.rs`, `run_00a35860.rs`, `run_00a36070.rs`, `run_00a36890.rs`, `run_00a38de0.rs`, `run_00a3c340.rs`, `run_00a3c570.rs`, `run_00a3d520.rs`, `run_00a3d5d0.rs`, `run_00a40980.rs` | 96 / 96 | 0 |  |
| gamebryo-017 | `units/nianimation/run_00a413d0.rs`, `run_00a42050.rs`, `run_00a42b70.rs`, `run_00a42f60.rs`, `run_00a44f90.rs`, `run_00a473b0.rs`, `run_00a47540.rs`, `run_00a47ce0.rs`, `run_00a48990.rs`, `run_00a48d70.rs`, `run_00a4eaa0.rs`, `run_00a506c0.rs`, `run_00a509f0.rs`, `run_00a50aa0.rs`, `run_00a51e10.rs`, `run_00a53c30.rs`, `run_00a55a10.rs`, `run_00a56f90.rs`, `run_00a574b0.rs`, `run_00a57580.rs`, `run_00a57870.rs`, `run_00a57930.rs`, `run_00a62150.rs` | 59 / 59 | 0 |  |
| gamebryo-018 | `units/nicollision/niboundingvolume.rs`, `nibox.rs`, `niboxbv.rs`, `niboxcapsuleintersector.rs`, `niboxsphereintersector.rs`, `nicapsule.rs`, `nicapsulebv.rs`, `nicapsulecapsuleintersector.rs`, `nicapsulesphereintersector.rs`, `nicapsuletriintersector.rs`, `nicollision.rs`, `nicollisiondata.rs`, `nidistpntseg.rs`, `nidistpnttri.rs`, `nidistsegseg.rs`, `nidistsegtri.rs` | 87 / 87 | 0 |  |
| gamebryo-019 | `units/nicollision/nihalfspacebv.rs`, `niintersector.rs`, `niobbleaf.rs`, `niobbnode.rs`, `niobbox.rs`, `niobbroot.rs`, `nipick.rs`, `nisegment.rs`, `nisphere.rs`, `nispherebv.rs`, `nispheretriintersector.rs`, `nitrigon.rs` | 83 / 83 | 0 |  |
| gamebryo-020 | `units/nicollision/niunionbv.rs`, `run_00e99300.rs`, `run_00e9c8c0.rs`, `run_00eab9d0.rs`, `run_00eada70.rs`, `run_00eae6d0.rs`, `run_00eae9e0.rs`, `run_00eaedc0.rs`, `run_00eaff20.rs`, `run_00eb3230.rs`, `run_00eb3750.rs`, `run_00eb3890.rs`, `run_00eb3c40.rs`, `run_00eb42e0.rs`, `run_00eb5e30.rs`, `run_00eb6150.rs`, `run_00eb8dc0.rs`, `run_00eb9fa0.rs` | 63 / 63 | 0 |  |
| gamebryo-021 | `units/nimain/bsdismemberskininstance.rs`, `bspackedadditionalgeometrydata.rs`, `bsresizabletrishape.rs`, `bssegmentedtrishape.rs`, `bstexturepalette.rs`, `ni2dbuffer.rs`, `niaccumulator.rs` | 81 / 81 | 0 |  |
| gamebryo-022 | `units/nimain/niadditionalgeometrydata.rs`, `nialphaaccumulator.rs`, `nialphaproperty.rs`, `niambientlight.rs`, `niavobject.rs`, `niavobjectpalette.rs`, `nibacktofrontaccumulator.rs`, `nibillboardnode.rs`, `nibinaryextradata.rs` | 99 / 99 | 0 |  |
| gamebryo-023 | `units/nimain/nidevimageconverter.rs` | 55 / 55 | 0 |  |
| gamebryo-024 | `units/nimain/nibooleanextradata.rs`, `nibound.rs`, `nibspnode.rs`, `nicamera.rs`, `nicollisionobject.rs`, `nicolor.rs`, `nicolorextradata.rs`, `nicullingproperty.rs`, `niddsreader.rs`, `nidefaultavobjectpalette.rs`, `nidepthstencilbuffer.rs` | 97 / 97 | 0 |  |
| gamebryo-025 | `units/nimain/nidirectionallight.rs`, `niditherproperty.rs`, `nidynamiceffect.rs`, `niextradata.rs`, `nifloatextradata.rs`, `nifloatsextradata.rs`, `nifogproperty.rs`, `nifrustum.rs`, `nigeometry.rs` | 86 / 86 | 0 |  |
| gamebryo-026 | `units/nimain/nigpuprogramcache.rs` | 33 / 33 | 0 |  |
| gamebryo-027 | `units/nimain/nigeometrydata.rs`, `nigeometrygroupmanager.rs`, `niimageconverter.rs`, `niintegerextradata.rs`, `niintegersextradata.rs`, `nilight.rs`, `nilines.rs`, `nilinesdata.rs`, `niloddata.rs`, `nilodnode.rs`, `nimainsdm.rs` | 99 / 99 | 0 |  |
| gamebryo-028 | `units/nimain/nioldscreenspace.rs` | 51 / 51 | 0 |  |
| gamebryo-029 | `units/nimain/nimaterial.rs`, `nimateriallibrary.rs`, `nimaterialproperty.rs`, `nimaterialresource.rs`, `nimath.rs`, `nimatrix3.rs`, `ninifimagereader.rs`, `ninode.rs`, `niobject.rs`, `niobjectnet.rs` | 99 / 99 | 0 |  |
| gamebryo-030 | `units/nimain/nipalette.rs`, `niparticlemeshes.rs`, `niparticlemeshesdata.rs`, `niparticles.rs`, `niparticlesdata.rs`, `nipersistentsrctexturerendererdata.rs`, `nipixeldata.rs`, `nipixeldata_xenon.rs`, `nipixelformat.rs`, `niplane.rs`, `nipoint3.rs`, `nipoint3_xenon.rs`, `nipointlight.rs`, `niproperty.rs`, `niquaternion.rs` | 100 / 100 | 0 |  |
| gamebryo-031 | `units/nimain/nirangeloddata.rs`, `nirenderedcubemap.rs`, `nirenderedtexture.rs`, `nirenderer.rs`, `nirendertargetgroup.rs`, `nirtti.rs`, `niscmextradata.rs`, `niscreenelements.rs`, `niscreenelementsdata.rs`, `niscreenloddata.rs` | 90 / 90 | 0 |  |
| gamebryo-032 | `units/nimain/niskinpartition.rs` | 39 / 39 | 0 |  |
| gamebryo-033 | `units/nimain/niscreentexture.rs`, `nishadeproperty.rs`, `nishader.rs`, `nishaderconstantmap.rs`, `nishaderdeclaration.rs`, `nishaderfactory.rs`, `nishaderlibrary.rs`, `nishaderlibrarydesc.rs`, `nisingleshadermaterial.rs`, `nisingleshadermateriallibrary.rs`, `niskindata.rs`, `niskininstance.rs`, `nisortadjustnode.rs` | 99 / 99 | 0 |  |
| gamebryo-034 | `units/nimain/nistream.rs` | 86 / 86 | 0 |  |
| gamebryo-035 | `units/nimain/nisourcecubemap.rs`, `nisourcetexture.rs`, `nispecularproperty.rs`, `nispotlight.rs`, `nistencilproperty.rs`, `nistring.rs`, `nistringextradata.rs`, `nistringsextradata.rs` | 90 / 90 | 1 |  |
| gamebryo-036 | `units/nimain/nitexturingproperty.rs` | 42 / 42 | 0 |  |
| gamebryo-037 | `units/nimain/niswitchnode.rs`, `niswitchstringextradata.rs`, `nitexture.rs`, `nitexturecodec.rs`, `nitextureeffect.rs`, `nitexturetransform.rs`, `nitimecontroller.rs`, `nitransform.rs`, `nitribasedgeom.rs`, `nitribasedgeomdata.rs`, `nitrishape.rs` | 98 / 98 | 0 |  |
| gamebryo-038 | `units/nimain/nitrishapedata.rs`, `nitrishapedata_xenon.rs`, `nitrishapedynamicdata.rs`, `nitristrips.rs`, `nitristripsdata.rs`, `nitristripsdata_xenon.rs`, `nitristripsdynamicdata.rs`, `nivectorextradata.rs`, `nivertexcolorproperty.rs`, `nivertweightsextradata.rs`, `niviewerstrings.rs`, `nizbufferproperty.rs`, `run_00a59b50.rs`, `run_00a59c60.rs`, `run_00a5f030.rs`, `run_00a62ae0.rs`, `run_00a632b0.rs`, `run_00a68c80.rs`, `run_00a693e0.rs`, `run_00a69690.rs` | 99 / 100 | 0 |  |
| gamebryo-039 | `units/nimain/run_00a6db50.rs`, `run_00a6f000.rs`, `run_00a6fae0.rs`, `run_00a71ce0.rs`, `run_00a71ec0.rs`, `run_00a744a0.rs`, `run_00a74880.rs`, `run_00a755d0.rs`, `run_00a75dc0.rs`, `run_00a7c9f0.rs`, `run_00a7ced0.rs`, `run_00a7d670.rs`, `run_00a7e930.rs`, `run_00a7f810.rs`, `run_00a80fa0.rs`, `run_00a81520.rs`, `run_00a819e0.rs`, `run_00a86cd0.rs`, `run_00a877a0.rs`, `run_00a88ac0.rs`, `run_00a88c60.rs`, `run_00a89740.rs`, `run_00a8a200.rs`, `run_00a8a920.rs`, `run_00a8a990.rs`, `run_00a8b4b0.rs`, `run_00a8bab0.rs`, `run_00a8d670.rs`, `run_00a8f060.rs`, `run_00a8f730.rs`, `run_00a8f810.rs`, `run_00a8fa50.rs`, `run_00a8fd80.rs`, `run_00a8ff30.rs`, `run_00a91fe0.rs`, `run_00a92660.rs`, `run_00a93c00.rs` | 100 / 100 | 0 |  |
| gamebryo-040 | `units/nimain/run_00a95160.rs`, `run_00a963f0.rs`, `run_00a99800.rs`, `run_00a99e00.rs`, `run_00a9b120.rs`, `run_00a9b150.rs`, `run_00a9b330.rs`, `run_00a9b480.rs`, `run_00a9b8b0.rs`, `run_00a9fda0.rs`, `run_00a9fe90.rs`, `run_00aa09a0.rs`, `run_00ee8850.rs`, `run_00ee8910.rs`, `run_00ee89f0.rs`, `run_00eea4e0.rs` | 35 / 35 | 0 |  |
| gamebryo-041 | `units/niparticle/bsstripparticlesystem.rs`, `bsstrippsysdata.rs`, `nimeshparticlesystem.rs`, `nimeshpsysdata.rs`, `niparticleinfo.rs`, `niparticlesystem.rs`, `nipsysagedeathmodifier.rs` | 98 / 98 | 0 |  |
| gamebryo-042 | `units/niparticle/nipsysairfieldairfrictionctlr.rs`, `nipsysairfieldinheritvelocityctlr.rs`, `nipsysairfieldmodifier.rs`, `nipsysairfieldspreadctlr.rs`, `nipsysbombmodifier.rs`, `nipsysboundupdatemodifier.rs`, `nipsysboxemitter.rs`, `nipsyscollider.rs`, `nipsyscollidermanager.rs` | 94 / 94 | 0 |  |
| gamebryo-043 | `units/niparticle/nipsysemitterctlr.rs` | 31 / 31 | 0 |  |
| gamebryo-044 | `units/niparticle/nipsyscolormodifier.rs`, `nipsyscylinderemitter.rs`, `nipsysdata.rs`, `nipsysdragfieldmodifier.rs`, `nipsysdragmodifier.rs`, `nipsysemitter.rs`, `nipsysemitterctlrdata.rs`, `nipsysemitterdeclinationctlr.rs`, `nipsysemitterdeclinationvarctlr.rs`, `nipsysemitterinitialradiusctlr.rs`, `nipsysemitterlifespanctlr.rs`, `nipsysemitterplanaranglectlr.rs`, `nipsysemitterplanaranglevarctlr.rs` | 99 / 99 | 0 |  |
| gamebryo-045 | `units/niparticle/nipsysemitterspeedctlr.rs`, `nipsysfieldattenuationctlr.rs`, `nipsysfieldmagnitudectlr.rs`, `nipsysfieldmaxdistancectlr.rs`, `nipsysfieldmodifier.rs`, `nipsysgravityfieldmodifier.rs`, `nipsysgravitymodifier.rs`, `nipsysgravitystrengthctlr.rs`, `nipsysgrowfademodifier.rs`, `nipsysinitialrotanglectlr.rs`, `nipsysinitialrotanglevarctlr.rs`, `nipsysinitialrotspeedctlr.rs`, `nipsysinitialrotspeedvarctlr.rs`, `nipsysmeshemitter.rs` | 96 / 96 | 0 |  |
| gamebryo-046 | `units/niparticle/nipsysmeshupdatemodifier.rs`, `nipsysmodifier.rs`, `nipsysmodifieractivectlr.rs`, `nipsysmodifierboolctlr.rs`, `nipsysmodifierctlr.rs`, `nipsysmodifierfloatctlr.rs`, `nipsysplanarcollider.rs`, `nipsyspositionmodifier.rs`, `nipsysradialfieldmodifier.rs` | 99 / 99 | 0 |  |
| gamebryo-047 | `units/niparticle/nipsysresetonloopctlr.rs`, `nipsysrotationmodifier.rs`, `nipsysspawnmodifier.rs`, `nipsyssphereemitter.rs`, `nipsyssphericalcollider.rs`, `nipsysturbulencefieldmodifier.rs`, `nipsysupdatectlr.rs`, `nipsysupdatetask.rs`, `nipsysvolumeemitter.rs`, `nipsysvortexfieldmodifier.rs`, `run_00c21910.rs`, `run_00c21f00.rs`, `run_00c23b20.rs`, `run_00c24c90.rs`, `run_00c25850.rs`, `run_00c25c40.rs`, `run_00c26790.rs`, `run_00c270f0.rs` | 100 / 100 | 0 |  |
| gamebryo-048 | `units/niparticle/run_00c27350.rs`, `run_00c283b0.rs`, `run_00c28570.rs`, `run_00c28b20.rs`, `run_00c29d00.rs`, `run_00c29e50.rs`, `run_00c29f50.rs`, `run_00c2a050.rs`, `run_00c2a090.rs`, `run_00c2a160.rs`, `run_00c2a2b0.rs`, `run_00c2a870.rs`, `run_00c2b010.rs`, `run_00c2b110.rs`, `run_00c2b200.rs`, `run_00c2b330.rs`, `run_00c2b420.rs`, `run_00c2b520.rs`, `run_00c2b620.rs`, `run_00c2b720.rs`, `run_00c2b870.rs`, `run_00c2b970.rs`, `run_00c2ba60.rs`, `run_00c2c7b0.rs`, `run_00c2d690.rs`, `run_00c2e4c0.rs`, `run_00c2ef20.rs`, `run_00c2f3a0.rs`, `run_00c30600.rs`, `run_00c30790.rs`, `run_00c31260.rs`, `run_00c31640.rs`, `run_00c31af0.rs`, `run_00c31e50.rs`, `run_00c31ff0.rs`, `run_00c32b60.rs`, `run_00c32d80.rs`, `run_00c32de0.rs` | 40 / 40 | 0 |  |
| gamebryo-049 | `units/nisystem/allocator_support.rs`, `bsniallocator.rs`, `nibinarystream.rs`, `nifile.rs`, `nifilename.rs`, `nimemstream.rs`, `nipath.rs`, `nipath_xenon.rs`, `nisearchpath.rs`, `nistandardallocator.rs`, `nisystem.rs`, `nithread_xenon.rs`, `run_00aa1380.rs`, `run_00aa1de0.rs`, `run_00aa24a0.rs`, `run_00aa2710.rs`, `run_00aa2820.rs`, `run_00aa2ff0.rs` | 98 / 98 | 3 |  |
| gamebryo-050 | `units/nixenonrenderer/nid3dshaderconstantmap.rs` | 43 / 43 | 0 |  |
| gamebryo-051 | `units/nixenonrenderer/nid3ddefaultshader.rs`, `nid3dgeometrygroupmanager.rs`, `nid3dgpuprogramcache.rs`, `nid3dhlslpixelshader.rs`, `nid3dhlslvertexshader.rs`, `nid3dpass.rs`, `nid3dpixelshader.rs`, `nid3drenderstategroup.rs`, `nid3dshader.rs`, `nid3dshaderconstantmanager.rs` | 95 / 95 | 0 |  |
| gamebryo-052 | `units/nixenonrenderer/nid3dshaderfactory.rs` | 47 / 47 | 0 |  |
| gamebryo-053 | `units/nixenonrenderer/nid3dshaderprogramcreatorhlsl.rs` | 44 / 44 | 0 |  |
| gamebryo-054 | `units/nixenonrenderer/nid3dshaderprogramfactory.rs` | 43 / 43 | 0 |  |
| gamebryo-055 | `units/nixenonrenderer/nid3dshaderdeclaration.rs`, `nid3dshaderinterface.rs`, `nid3dshaderprogram.rs`, `nid3dshaderprogramcreator_xenon.rs`, `nid3dshaderprogramcreatorasm.rs`, `nid3dshaderprogramcreatorasm_xenon.rs`, `nid3dshaderprogramcreatorobj.rs`, `nid3dtexturestage.rs`, `nid3dutility.rs`, `nid3dvertexshader.rs`, `nidynamicgeometrygroup.rs`, `nigeometrybufferdata.rs`, `nigeometrygroup.rs` | 87 / 87 | 0 |  |
| gamebryo-056 | `units/nixenonrenderer/nixenonrenderer.rs` 00a5f200-00e6df80 | 58 / 58 | 1 |  |
| gamebryo-057 | `units/nixenonrenderer/nixenonrenderer.rs` 00e6dfa0-00e7bc90 | 58 / 58 | 0 |  |
| gamebryo-058 | `units/nixenonrenderer/nistaticgeometrygroup.rs`, `niunsharedgeometrygroup.rs`, `nivbset.rs`, `nixenondirect3dtexture.rs`, `nixenonerror.rs`, `nixenonerrorshader.rs`, `nixenonfragmentshader.rs`, `nixenonpersistentsrctexturerendererdata.rs`, `nixenonrenderersdm.rs`, `nixenonrenderstate.rs`, `nixenonshaderdeclaration.rs`, `nixenontexturedata.rs`, `run_00aa1ad0.rs`, `run_00aa1b60.rs`, `run_00b799c0.rs`, `run_00e6d310.rs`, `run_00e6d760.rs`, `run_00e6dfc0.rs`, `run_00e6e730.rs` | 97 / 97 | 0 |  |
| gamebryo-059 | `units/nixenonrenderer/run_00e7cd50.rs` | 35 / 35 | 0 |  |
| gamebryo-060 | `units/nixenonrenderer/run_00e87980.rs` | 40 / 40 | 0 |  |
| gamebryo-061 | `units/nixenonrenderer/run_00e6e8a0.rs`, `run_00e6fbb0.rs`, `run_00e715a0.rs`, `run_00e754a0.rs`, `run_00e75a70.rs`, `run_00e76660.rs`, `run_00e76c30.rs`, `run_00e78560.rs`, `run_00e7a640.rs`, `run_00e7acb0.rs`, `run_00e7af60.rs`, `run_00e7b200.rs`, `run_00e7bcd0.rs`, `run_00e7ca20.rs`, `run_00e7cc50.rs`, `run_00e7eea0.rs`, `run_00e7ef80.rs`, `run_00e81170.rs` | 99 / 99 | 0 |  |
| gamebryo-062 | `units/nixenonrenderer/run_00e89ed0.rs` | 31 / 31 | 0 |  |
| gamebryo-063 | `units/nixenonrenderer/run_00e8f190.rs` | 60 / 60 | 1 |  |
| gamebryo-064 | `units/nixenonrenderer/run_00e88fc0.rs`, `run_00e8c0d0.rs`, `run_00e8c570.rs`, `run_00e8d890.rs`, `run_00e91ae0.rs`, `run_00e91d50.rs`, `run_00e93f50.rs`, `run_00e941a0.rs`, `run_00e94390.rs`, `run_00e944f0.rs`, `run_00e94810.rs`, `run_00e94d70.rs`, `run_00e95b60.rs`, `run_00e971d0.rs`, `run_00e97790.rs`, `run_00e983f0.rs`, `run_00e984d0.rs`, `run_00e987c0.rs`, `run_00e98910.rs` | 69 / 69 | 0 |  |

## engine-havok

Files are under `crates/engine-havok/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| havok-001 | `units/bshavok/bhkaabbphantom.rs`, `bhkacousticspacephantomcallbackshape.rs`, `bhkaction.rs`, `bhkangulardashpotaction.rs`, `bhkavoidbox.rs`, `bhkballandsocketconstraint.rs`, `bhkballsocketconstraintchain.rs`, `bhkbinaryaction.rs`, `bhkblendcollisionobject.rs` | 96 / 96 | 0 |  |
| havok-002 | `units/bshavok/bhkblendcollisionobjectaddrotation.rs`, `bhkblendcontroller.rs`, `bhkboxshape.rs`, `bhkbreakableconstraint.rs`, `bhkbvtreeshape.rs`, `bhkcachingshapephantom.rs` | 86 / 86 | 0 |  |
| havok-003 | `units/bshavok/bhkcharactercontroller.rs` | 95 / 95 | 1 |  |
| havok-004 | `units/bshavok/bhkconstraint.rs` | 31 / 31 | 0 |  |
| havok-005 | `units/bshavok/bhkcapsuleshape.rs`, `bhkcharacterlistener.rs`, `bhkcharacterpointcollector.rs`, `bhkcharacterproxy.rs`, `bhkcharacterstateclimbing.rs`, `bhkcharacterstateinair.rs`, `bhkcharacterstatejumping.rs`, `bhkcharacterstateonground.rs`, `bhkcharacterstateprojectile.rs`, `bhkcharacterstateswimming.rs`, `bhkcharcontrollershape.rs`, `bhkcollisionbox.rs`, `bhkcollisionfilter.rs`, `bhkcollisionobject.rs`, `bhkconstraintchain.rs`, `bhkconstraintmanager.rs` | 98 / 98 | 2 |  |
| havok-006 | `units/bshavok/bhkconvexlistshape.rs`, `bhkconvexshape.rs`, `bhkconvexsweepshape.rs`, `bhkconvextransformshape.rs`, `bhkconvexverticesshape.rs`, `bhkcylindershape.rs` | 97 / 97 | 0 |  |
| havok-007 | `units/bshavok/bhkdashpotaction.rs`, `bhkentity.rs`, `bhkentitylistener.rs`, `bhkextendedmeshshape.rs`, `bhkextradata.rs`, `bhkfixedconstraint.rs`, `bhkforcecontroller.rs`, `bhkgenericconstraint.rs`, `bhkgeometryutil.rs`, `bhkheightfieldshape.rs` | 97 / 97 | 0 |  |
| havok-008 | `units/bshavok/bhkhingeconstraint.rs`, `bhkhingelimitsconstraint.rs`, `bhklimitedhingeconstraint.rs`, `bhkliquidaction.rs`, `bhklistshape.rs`, `bhkmalleableconstraint.rs` | 85 / 85 | 0 |  |
| havok-009 | `units/bshavok/bhkmoppbvtreeshape.rs`, `bhkmotoraction.rs`, `bhkmousespringaction.rs`, `bhkmultisphereshape.rs`, `bhkmultithreadedsystem.rs`, `bhknicollisionobject.rs` | 85 / 85 | 0 |  |
| havok-010 | `units/bshavok/bhknitristripsshape.rs`, `bhkorienthingedbodyaction.rs`, `bhkpackednitristripsshape.rs`, `bhkpcollisionobject.rs`, `bhkphantom.rs`, `bhkphantomoverlaplistener.rs`, `bhkplaneshape.rs`, `bhkpointtopathconstraint.rs`, `bhkposearray.rs`, `bhkpositionconstraintmotor.rs` | 89 / 89 | 0 |  |
| havok-011 | `units/bshavok/bhkragdollcontroller.rs` 00c747b0-00c79d60 | 54 / 54 | 0 |  |
| havok-012 | `units/bshavok/bhkragdollcontroller.rs` 00c79e20-00c7e9a0 | 54 / 54 | 0 |  |
| havok-013 | `units/bshavok/bhkragdolltemplate.rs` | 40 / 40 | 0 |  |
| havok-014 | `units/bshavok/bhkrigidbody.rs` | 48 / 48 | 0 |  |
| havok-015 | `units/bshavok/bhkprismaticconstraint.rs`, `bhkragdollconstraint.rs`, `bhkragdolllimitsconstraint.rs`, `bhkragdollpenetrationutil.rs`, `bhkrefobject.rs`, `bhkrigidbodyt.rs`, `bhkserializable.rs` | 88 / 88 | 0 |  |
| havok-016 | `units/bshavok/bhkshape.rs`, `bhkshapecollection.rs`, `bhkshapephantom.rs`, `bhksimpleshapephantom.rs`, `bhkspcollisionobject.rs`, `bhksphererepshape.rs`, `bhksphereshape.rs`, `bhkspringaction.rs`, `bhkspringdamperconstraintmotor.rs`, `bhkstiffspringconstraint.rs`, `bhkstream.rs` | 85 / 85 | 0 |  |
| havok-017 | `units/bshavok/bhkutilfunctions.rs` | 36 / 36 | 0 |  |
| havok-018 | `units/bshavok/bhkworld.rs` 00c66170-00c67f20 | 62 / 62 | 0 |  |
| havok-019 | `units/bshavok/bhkworld.rs` 00c67fc0-00c6b3c0 | 61 / 61 | 0 |  |
| havok-020 | `units/bshavok/bhktransformshape.rs`, `bhktriangleshape.rs`, `bhktrisampledheightfieldbvtreeshape.rs`, `bhkunaryaction.rs`, `bhkvelocityconstraintmotor.rs`, `bhkwaterphantomcallbackshape.rs`, `bhkwheelconstraint.rs`, `bhkwindlistener.rs`, `bhkworldm.rs`, `bhkworldobject.rs` | 100 / 100 | 0 |  |
| havok-021 | `units/bshavok/hkliquidaction.rs`, `hknitristripsshape.rs`, `hknormaltriangleshape.rs`, `hkorienthingedbodyaction.rs`, `hkpackednitristripsshape.rs`, `run_00c6b540.rs`, `run_00c6c720.rs`, `run_00c741e0.rs`, `run_00c747d0.rs`, `run_00c74990.rs`, `run_00c81550.rs`, `run_00c87c30.rs`, `run_00c87fc0.rs`, `run_00c8a800.rs`, `run_00c9a420.rs`, `run_00c9f320.rs`, `run_00ca0c40.rs`, `run_00ca2ad0.rs`, `run_00ca4120.rs`, `run_00ca4510.rs`, `run_00ca45b0.rs`, `run_00ca4d20.rs`, `run_00cafef0.rs`, `run_00cb9810.rs`, `run_00cb9cc0.rs`, `run_00cbd700.rs`, `run_00cc2a00.rs`, `run_00ccbb50.rs`, `run_00ccc2f0.rs`, `run_00cd3f90.rs`, `run_00cd4260.rs`, `run_00cd44c0.rs`, `run_00cd47e0.rs`, `run_00cf43b0.rs`, `run_00cf45d0.rs`, `weaponobject.rs` | 96 / 96 | 0 |  |
| havok-022 | `units/havok_sdk/hkaabbtree.rs` | 33 / 33 | 0 |  |
| havok-023 | `units/havok_sdk/hkaabb.rs`, `hkaabbtreequeryutils.rs`, `hkaabbutil.rs`, `hkaanimation.rs`, `hkaanimationbindingclass.rs`, `hkaanimationcontainerclass.rs`, `hkaanimationpreviewcolorclass.rs`, `hkablockdecode.rs`, `hkaboneattachmentclass.rs`, `hkadefaultanimatedreferenceframe.rs`, `hkadefaultanimatedreferenceframeclass.rs`, `hkadelta.rs`, `hkadeltacompressedanimation.rs`, `hkadeltacompressedanimationclass.rs`, `hkadetectragdollpenetration.rs`, `hkaexpandreal.rs`, `hkafootplacementiksolver.rs`, `hkafootstepanalysisinfo.rs`, `hkafootstepanalysisinfoclass.rs`, `hkainterleaveduncompressedanimation.rs`, `hkainterleaveduncompressedanimationclass.rs`, `hkakeyframehierarchyutility.rs`, `hkalignscenetonodeoptions.rs`, `hkalookatiksolver.rs`, `hkameshbinding.rs` | 99 / 99 | 0 |  |
| havok-024 | `units/havok_sdk/hkapose.rs`, `hkaposematchingutility.rs`, `hkaprocessflyingcolors.rs`, `hkaquantizereal.rs`, `hkaragdollinstance.rs`, `hkaragdollrigidbodycontroller.rs`, `hkaragdollutils.rs`, `hkarraystreamwriter.rs`, `hkarrayutil.rs`, `hkaskeletonmapper.rs`, `hkaskeletonmapperutils.rs` | 94 / 94 | 0 |  |
| havok-025 | `units/havok_sdk/hkaskeletonutils.rs`, `hkasplinecompressedanimation.rs`, `hkasplinecompressedanimationclass.rs`, `hkasplinecompressedanimationctor.rs`, `hkatrackanalysis.rs`, `hkatwojointsiksolver.rs`, `hkawaveletcompressedanimation.rs`, `hkawaveletcompressedanimationclass.rs` | 97 / 97 | 0 |  |
| havok-026 | `units/havok_sdk/hkbasesystem.rs`, `hkbasetypes.rs`, `hkbinarypackfilewriter.rs`, `hkbinarytagfilereader.rs`, `hkbinarytagfilewriter.rs`, `hkbsdsocket.rs` | 88 / 88 | 0 |  |
| havok-027 | `units/havok_sdk/hkclass.rs` | 33 / 33 | 0 |  |
| havok-028 | `units/havok_sdk/hkbufferedstreamreader.rs`, `hkbufferedstreamwriter.rs`, `hkbuiltintyperegistry.rs`, `hkclassenum.rs`, `hkclassmember.rs`, `hkclassmemberaccessor.rs`, `hkclassupdate.rs` | 99 / 99 | 0 |  |
| havok-029 | `units/havok_sdk/hkdataobject.rs` | 67 / 67 | 0 |  |
| havok-030 | `units/havok_sdk/hkdataobjectdict.rs` 00dc6fc0-00dc9d70 | 99 / 99 | 0 |  |
| havok-031 | `units/havok_sdk/hkdataobjectdict.rs` 00dc9db0-00dcc100 | 98 / 98 | 0 |  |
| havok-032 | `units/havok_sdk/hkdataobjectnative.rs` | 57 / 57 | 0 |  |
| havok-033 | `units/havok_sdk/hkdataobjectutil.rs` | 37 / 37 | 0 |  |
| havok-034 | `units/havok_sdk/hkdebugdisplay.rs` | 35 / 35 | 0 |  |
| havok-035 | `units/havok_sdk/hkcolor.rs`, `hkcommandrouter.rs`, `hkcpujobthreadpool.rs`, `hkcrc32streamwriter.rs`, `hkdebugdisplayprocess.rs`, `hkdeepcopier.rs`, `hkdefaulterror.rs`, `hkdisplayaabb.rs`, `hkdisplaybox.rs`, `hkdisplaycapsule.rs`, `hkdisplaycone.rs`, `hkdisplayconvex.rs`, `hkdisplaycylinder.rs`, `hkdisplaygeometry.rs`, `hkdisplayplane.rs`, `hkdisplaysemicircle.rs`, `hkdisplayserializeistream.rs`, `hkdisplayserializeostream.rs`, `hkdisplaysphere.rs`, `hkfreelist.rs` | 97 / 97 | 0 |  |
| havok-036 | `units/havok_sdk/hkgpconvexhull.rs` 00d74c70-00d78b90 | 60 / 60 | 0 |  |
| havok-037 | `units/havok_sdk/hkgpconvexhull.rs` 00d78ca0-00d83f30 | 60 / 60 | 0 |  |
| havok-038 | `units/havok_sdk/hkgpmesh.rs` 00d1ba90-00e1f360 | 90 / 90 | 0 |  |
| havok-039 | `units/havok_sdk/hkgpmesh.rs` 00e1f4e0-00e27ea0 | 89 / 89 | 0 |  |
| havok-040 | `units/havok_sdk/hkfreelistallocator.rs`, `hkfreelistmemorysystem.rs`, `hkgeometryprocessing.rs`, `hkgeometryutility.rs`, `hkgeometryutils.rs`, `hkgsk.rs`, `hkiarchive.rs` | 96 / 96 | 0 |  |
| havok-041 | `units/havok_sdk/hkjobqueue.rs` | 34 / 34 | 0 |  |
| havok-042 | `units/havok_sdk/hkinspectprocess.rs`, `hkistream.rs`, `hkkdtree.rs`, `hkkdtreebuilder.rs`, `hkkdtreebuildingutils.rs`, `hklargeblockallocator.rs`, `hkleakdetectallocator.rs`, `hklinesegmentutil.rs`, `hklocalframe.rs` | 97 / 97 | 0 |  |
| havok-043 | `units/havok_sdk/hklocalframeclass.rs`, `hkmap.rs`, `hkmathtypes.rs`, `hkmathutil.rs`, `hkmatrix3.rs`, `hkmemoryallocator.rs`, `hkmemoryexceptiontestingutil.rs`, `hkmemorymeshshape.rs`, `hkmemorymeshshapeclass.rs`, `hkmemoryrouter.rs`, `hkmemorystreamreader.rs` | 97 / 97 | 0 |  |
| havok-044 | `units/havok_sdk/hkmonitorstreamanalyzer.rs` | 49 / 49 | 0 |  |
| havok-045 | `units/havok_sdk/hkmemorysystem.rs`, `hkmemutil.rs`, `hkmeshprimitiveutil.rs`, `hkmonitorstream.rs`, `hkmonitorstreamanalyzerclass.rs`, `hknativepackfileutils.rs`, `hkoarchive.rs`, `hkobjectcopier.rs`, `hkobjectresource.rs`, `hkobjectserialize.rs`, `hkoffsetonlystreamwriter.rs` | 86 / 86 | 0 |  |
| havok-046 | `units/havok_sdk/hkp3axissweep.rs` | 59 / 59 | 0 |  |
| havok-047 | `units/havok_sdk/hkpaabbtreeworldmanager.rs` | 33 / 33 | 0 |  |
| havok-048 | `units/havok_sdk/hkostream.rs`, `hkp1dbilateralconstraintbuildjacobian.rs`, `hkpaabbphantom.rs`, `hkpackfiledata.rs`, `hkpackfilewriter.rs`, `hkpactivecontactpointviewer.rs`, `hkpagent1nmachine.rs`, `hkpagent1nmachineprocess.rs` | 98 / 98 | 0 |  |
| havok-049 | `units/havok_sdk/hkpagentmachineutil.rs`, `hkpagentnnmachine.rs`, `hkpagentregisterutil.rs`, `hkpallcdbodypaircollector.rs`, `hkpallcdpointcollector.rs`, `hkpallrayhitcollector.rs`, `hkpangulardashpotaction.rs`, `hkpballandsocketconstraintdata.rs`, `hkpballgun.rs`, `hkpballsocketchaindata.rs`, `hkpballsocketdrawer.rs`, `hkpbinaryaction.rs`, `hkpboxboxagent.rs`, `hkpboxboxagent3.rs`, `hkpboxboxcollisiondetection.rs`, `hkpboxboxmanifold.rs`, `hkpboxmotion.rs` | 98 / 98 | 0 |  |
| havok-050 | `units/havok_sdk/hkpboxshape.rs`, `hkpbreakableconstraintdata.rs`, `hkpbroadphase.rs`, `hkpbroadphaseborder.rs`, `hkpbroadphaseviewer.rs`, `hkpbuildjacobianfromatoms.rs`, `hkpbvagent.rs` | 96 / 96 | 0 |  |
| havok-051 | `units/havok_sdk/hkpbvtreestreamagent.rs` | 32 / 32 | 0 |  |
| havok-052 | `units/havok_sdk/hkpbvshape.rs`, `hkpbvtreeagent.rs`, `hkpbvtreeagent3.rs`, `hkpcachingshapephantom.rs`, `hkpcallbackconstraintmotor.rs`, `hkpcapsulecapsuleagent.rs`, `hkpcapsuleshape.rs`, `hkpcapsuletriangleagent.rs`, `hkpcapsuletriangleagent3.rs`, `hkpchainbuildjacobian.rs`, `hkpcharactercontext.rs` | 100 / 100 | 2 |  |
| havok-053 | `units/havok_sdk/hkpcharacterproxy.rs` | 32 / 32 | 2 |  |
| havok-054 | `units/havok_sdk/hkpcharactermotion.rs`, `hkpcharactermovementutil.rs`, `hkpcharacterstate.rs`, `hkpcharacterstatemanager.rs`, `hkpclosestcdpointcollector.rs`, `hkpcollectioncollectionagent3.rs`, `hkpcollidable.rs`, `hkpcollidablemediator.rs`, `hkpcollidecapsuleutil.rs`, `hkpcollidetriangleutil.rs`, `hkpcollisionagent.rs`, `hkpcollisioncallbackutil.rs`, `hkpcollisiondispatcher.rs`, `hkpcollisionfilter.rs`, `hkpcompressedmeshshape.rs`, `hkpcompressedsampledheightfieldshape.rs`, `hkpcompressedsampledheightfieldshapeclass.rs`, `hkpconstrainedsystemfilter.rs`, `hkpconstrainedsystemfilterclass.rs`, `hkpconstraintatom.rs`, `hkpconstraintatomutil.rs`, `hkpconstraintcallbackutil.rs`, `hkpconstraintchaindrawer.rs` | 96 / 96 | 0 |  |
| havok-055 | `units/havok_sdk/hkpcontinuoussimulation.rs` | 44 / 44 | 0 |  |
| havok-056 | `units/havok_sdk/hkpconvexlistagent.rs` | 36 / 36 | 0 |  |
| havok-057 | `units/havok_sdk/hkpconstraintchaininstance.rs`, `hkpconstraintchaininstanceaction.rs`, `hkpconstraintchainutil.rs`, `hkpconstraintcollisionfilter.rs`, `hkpconstraintconstructionkit.rs`, `hkpconstraintdata.rs`, `hkpconstraintdatacloningutil.rs`, `hkpconstraintdrawer.rs`, `hkpconstraintinstance.rs`, `hkpconstraintsolversetup.rs`, `hkpconstraintutils.rs`, `hkpconstraintviewer.rs`, `hkpcontactpointviewer.rs`, `hkpcontinuousgsk.rs` | 99 / 99 | 0 |  |
| havok-058 | `units/havok_sdk/hkpconvexlistagent3.rs`, `hkpconvexlistshape.rs`, `hkpconvexpenetrationutil.rs`, `hkpconvexpiecemeshshape.rs`, `hkpconvexpiecestreamdataclass.rs`, `hkpconvexradiusbuilder.rs`, `hkpconvexradiusviewer.rs`, `hkpconvexshape.rs`, `hkpconvextransformshape.rs`, `hkpconvextranslateshape.rs`, `hkpconvexverticesconnectivity.rs`, `hkpconvexverticesconnectivityclass.rs`, `hkpconvexverticesshape.rs` | 99 / 99 | 0 |  |
| havok-059 | `units/havok_sdk/hkpentity.rs` | 32 / 32 | 0 |  |
| havok-060 | `units/havok_sdk/hkpcpuagentsectorjob.rs`, `hkpcpubroadphasejob.rs`, `hkpcpubuildaccumulatorsjob.rs`, `hkpcpubuildjacobiansjob.rs`, `hkpcpufirejacobiansetupcallbackjob.rs`, `hkpcpuintegratejob.rs`, `hkpcpuintegratemotionjob.rs`, `hkpcpukdtreebuildjob.rs`, `hkpcpukdtreeraycastjob.rs`, `hkpcpumoppaabbjob.rs`, `hkpcpupostcollidejob.rs`, `hkpcpushaperaycastjob.rs`, `hkpcpusolveconstraintsjobs.rs`, `hkpcpusplitsimulationislandjob.rs`, `hkpcpuworldgetclosestpointsjob.rs`, `hkpcpuworldlinearcastjob.rs`, `hkpcpuworldraycastjob.rs`, `hkpcylindershape.rs`, `hkpdashpotaction.rs`, `hkpdefaultconvexlistfilter.rs`, `hkpdefaulttoiresourcemgr.rs`, `hkpdefaultworldmaintenancemgr.rs`, `hkpdefaultworldmemorywatchdog.rs`, `hkpdisableentitycollisionfilter.rs`, `hkpdisableentitycollisionfilterclass.rs`, `hkpdisplaybindingdataclass.rs`, `hkpdynamicsjobqueueutils.rs`, `hkpendofstepcallbackutil.rs`, `hkpentityaabbutil.rs` | 96 / 96 | 0 |  |
| havok-061 | `units/havok_sdk/hkpentitycallbackutil.rs`, `hkpentityentitybroadphaselistener.rs`, `hkpextendedmeshshape.rs`, `hkpfirstpersongun.rs`, `hkpfixedrigidmotion.rs`, `hkpflagcdbodypaircollector.rs`, `hkpgenericconstraintdata.rs`, `hkpgravitygun.rs` | 91 / 91 | 0 |  |
| havok-062 | `units/havok_sdk/hkpinertiatensorcomputer.rs` | 33 / 33 | 0 |  |
| havok-063 | `units/havok_sdk/hkpgsk.rs`, `hkpgskagentutil.rs`, `hkpgskbaseagent.rs`, `hkpgskcache.rs`, `hkpgskfagent.rs`, `hkpgskmanifoldutil.rs`, `hkphavoksnapshot.rs`, `hkpheightfieldagent.rs`, `hkphingeconstraintdata.rs`, `hkphingelimitsdata.rs`, `hkpinactivecontactpointviewer.rs`, `hkpiterativelinearcastagent.rs`, `hkpkdtreecollidableraycaster.rs` | 99 / 99 | 0 |  |
| havok-064 | `units/havok_sdk/hkpkdtreeworldlinearcaster.rs`, `hkpkdtreeworldmanager.rs`, `hkpkeyframedrigidmotion.rs`, `hkplaneequationutil.rs`, `hkplatformobjectwriter.rs`, `hkplimitedhingeconstraintdata.rs`, `hkplinearparametriccurve.rs`, `hkplinearparametriccurveclass.rs`, `hkplinkedcollidable.rs` | 86 / 86 | 0 |  |
| havok-065 | `units/havok_sdk/hkplistagent.rs`, `hkplistagent3.rs`, `hkplistshape.rs`, `hkpmalleableconstraintdata.rs`, `hkpmeshshape.rs`, `hkpmeshweldingutility.rs`, `hkpmidphaseviewer.rs`, `hkpmoppaabbcastvirtualmachine.rs`, `hkpmoppagent.rs`, `hkpmoppbvtreeshape.rs`, `hkpmoppbvtreestreamagent.rs`, `hkpmoppcachedshapemediator.rs` | 95 / 95 | 0 |  |
| havok-066 | `units/havok_sdk/hkpmoppdefaultassembler.rs` | 50 / 50 | 0 |  |
| havok-067 | `units/havok_sdk/hkpmoppcodegenerator.rs`, `hkpmoppcompiler.rs`, `hkpmoppdefaultsplitter.rs`, `hkpmoppearlyexitobbvirtualmachine.rs`, `hkpmoppkdopgeometriesvirtualmachine.rs`, `hkpmopplongrayvirtualmachine.rs`, `hkpmoppmodifyvirtualmachine.rs`, `hkpmoppobbvirtualmachine.rs`, `hkpmoppraybundlevirtualmachine.rs`, `hkpmoppshapemediator.rs`, `hkpmoppspherevirtualmachine.rs`, `hkpmotion.rs`, `hkpmotoraction.rs`, `hkpmotorbuildjacobian.rs`, `hkpmountedballgun.rs`, `hkpmousepickingviewer.rs`, `hkpmousespringaction.rs` | 97 / 97 | 0 |  |
| havok-068 | `units/havok_sdk/hkpmultirayconvexagent.rs`, `hkpmultirayshape.rs`, `hkpmultirayshapeclass.rs`, `hkpmultisphereagent.rs`, `hkpmultisphereshape.rs`, `hkpmultispheretriangleagent.rs`, `hkpmultithreadedsimulation.rs`, `hkpnullagent.rs`, `hkppaircollisionfilter.rs` | 97 / 97 | 0 |  |
| havok-069 | `units/havok_sdk/hkpphantom.rs`, `hkpphantomagent.rs`, `hkpphantomcallbackshape.rs`, `hkpphantomdisplayviewer.rs`, `hkpphysicscontext.rs`, `hkpphysicsdata.rs`, `hkpphysicsdataclass.rs`, `hkpphysicssystem.rs`, `hkpphysicssystemwithcontacts.rs`, `hkpplaneshape.rs` | 90 / 90 | 0 |  |
| havok-070 | `units/havok_sdk/hkppointtopathconstraintdata.rs`, `hkppointtopathdrawer.rs`, `hkppointtoplaneconstraintdata.rs`, `hkppositionconstraintmotor.rs`, `hkppoweredchaindata.rs`, `hkppoweredchainmapperclass.rs`, `hkppredgskagent3.rs`, `hkppredgskcylinderagent3.rs`, `hkppredgskfagent.rs`, `hkpprimitivedrawer.rs`, `hkpprismaticconstraintdata.rs`, `hkpprojectilegun.rs`, `hkppulleyconstraintdata.rs` | 85 / 85 | 0 |  |
| havok-071 | `units/havok_sdk/hkpragdollconstraintdata.rs`, `hkpragdolllimitsdata.rs`, `hkpraycastqueryjobutils.rs`, `hkprejectchassislistener.rs`, `hkpremoveterminalsmoppmodifierclass.rs`, `hkpreorientaction.rs`, `hkpreportcontactmgr.rs`, `hkpresponsemodifier.rs`, `hkprigidbody.rs`, `hkprigidbodycentreofmassviewer.rs`, `hkprigidbodycinfo.rs`, `hkprigidbodyinertiaviewer.rs` | 100 / 100 | 0 |  |
| havok-072 | `units/havok_sdk/hkprigidmotionutil.rs`, `hkprocessfactory.rs`, `hkprocessregisterutil.rs`, `hkprotationalconstraintdata.rs`, `hkpsampledheightfieldshape.rs`, `hkpsavecontactpointsendianutil.rs`, `hkpsavecontactpointsutil.rs`, `hkpserializeddisplaymarkerlistclass.rs`, `hkpserializeddisplayrbtransformsclass.rs`, `hkpshape.rs`, `hkpshapecollection.rs`, `hkpshapecollectionagent.rs`, `hkpshapecontainer.rs`, `hkpshapedisplaybuilder.rs`, `hkpshapedisplayviewer.rs`, `hkpshapeinfoclass.rs` | 95 / 95 | 0 |  |
| havok-073 | `units/havok_sdk/hkpshapephantom.rs`, `hkpshapetype.rs`, `hkpsimpleclosestcontactcollector.rs`, `hkpsimplecollisionresponse.rs`, `hkpsimpleconstraintcontactmgr.rs`, `hkpsimpleconstraintutil.rs`, `hkpsimplecontactconstraintdata.rs`, `hkpsimplecontactconstraintinfo.rs`, `hkpsimplemeshshape.rs`, `hkpsimpleshapephantom.rs`, `hkpsimpleworldraycaster.rs`, `hkpsimulation.rs` | 100 / 100 | 2 |  |
| havok-074 | `units/havok_sdk/hkpsimulationisland.rs`, `hkpsimulationislandviewer.rs`, `hkpsolver.rs`, `hkpsolvercheck.rs`, `hkpsolverexport.rs`, `hkpsolvergettoivelocities.rs`, `hkpsphereboxagent.rs`, `hkpspherecapsuleagent.rs`, `hkpspheremotion.rs`, `hkpsphereshape.rs`, `hkpspheresphereagent.rs` | 95 / 95 | 0 |  |
| havok-075 | `units/havok_sdk/hkpspheretriangleagent.rs`, `hkpspringaction.rs`, `hkpspringdamperconstraintmotor.rs`, `hkpstiffspringchaindata.rs`, `hkpstiffspringconstraintdata.rs`, `hkpstiffspringdrawer.rs`, `hkpstorageextendedmeshshape.rs`, `hkpstoragemeshshape.rs`, `hkpstoragesampledheightfieldshape.rs`, `hkpstoragesampledheightfieldshapeclass.rs`, `hkpswepttransformdisplayviewer.rs`, `hkpsymmetricagentlinearcast.rs`, `hkptoicontactpointviewer.rs`, `hkptoicountviewer.rs` | 92 / 92 | 0 |  |
| havok-076 | `units/havok_sdk/hkptransformagent.rs`, `hkptransformcollapseutil.rs`, `hkptransformshape.rs`, `hkptriangleshape.rs`, `hkptriangleutil.rs`, `hkptrisampledheightfieldbvtreeshape.rs`, `hkptrisampledheightfieldcollection.rs`, `hkptypedbroadphasedispatcher.rs`, `hkptyremarksinfo.rs`, `hkptyremarksinfoclass.rs`, `hkpunaryaction.rs`, `hkpvehiclecastbatchingmanager.rs`, `hkpvehicledata.rs`, `hkpvehicledataclass.rs`, `hkpvehicledefaultaerodynamics.rs` | 96 / 96 | 0 |  |
| havok-077 | `units/havok_sdk/hkpvehicleinstance.rs` | 39 / 39 | 0 |  |
| havok-078 | `units/havok_sdk/hkpvehicledefaultanalogdriverinput.rs`, `hkpvehicledefaultbrake.rs`, `hkpvehicledefaultbrakeclass.rs`, `hkpvehicledefaultengine.rs`, `hkpvehicledefaultsteering.rs`, `hkpvehicledefaultsteeringclass.rs`, `hkpvehicledefaultsuspension.rs`, `hkpvehicledefaultsuspensionclass.rs`, `hkpvehicledefaulttransmission.rs`, `hkpvehicledefaulttransmissionclass.rs`, `hkpvehicledefaultvelocitydamper.rs`, `hkpvehiclefrictionsolver.rs`, `hkpvehicleinstanceclass.rs`, `hkpvehiclelinearcastbatchingmanager.rs`, `hkpvehiclelinearcastwheelcollide.rs`, `hkpvehiclelinearcastwheelcollideclass.rs`, `hkpvehiclemanager.rs`, `hkpvehicleraycastbatchingmanager.rs`, `hkpvehicleraycastbatchingmanagerclass.rs`, `hkpvehicleraycastwheelcollide.rs`, `hkpvehicleraycastwheelcollideclass.rs`, `hkpvehicleviewer.rs`, `hkpvelocityconstraintmotor.rs`, `hkpweldingviewer.rs` | 94 / 94 | 0 |  |
| havok-079 | `units/havok_sdk/hkpworld.rs` 00c90e40-00c92950 | 58 / 58 | 0 |  |
| havok-080 | `units/havok_sdk/hkpworld.rs` 00c929e0-00c983b0 | 58 / 58 | 0 |  |
| havok-081 | `units/havok_sdk/hkpworldcallbackutil.rs` | 33 / 33 | 0 |  |
| havok-082 | `units/havok_sdk/hkpworldoperationutil.rs` | 39 / 39 | 0 |  |
| havok-083 | `units/havok_sdk/hkresourcehandle.rs` | 33 / 33 | 0 |  |
| havok-084 | `units/havok_sdk/hkpwheelconstraintdata.rs`, `hkpworldagentutil.rs`, `hkpworldconstraintutil.rs`, `hkpworldlinearcaster.rs`, `hkpworldmemoryutil.rs`, `hkpworldmemoryviewer.rs`, `hkpworldobject.rs`, `hkpworldraycaster.rs`, `hkpworldsnapshotviewer.rs`, `hkpworldviewerbase.rs`, `hkqstransform.rs`, `hkquaternion.rs`, `hkradixsort.rs`, `hkreferencedobject.rs`, `hkrefvariant.rs`, `hkrelocationinfo.rs`, `hkrootlevelcontainer.rs`, `hkrotation.rs`, `hkserializedeprecated.rs` | 89 / 89 | 5 |  |
| havok-085 | `units/havok_sdk/hkserializeutil.rs`, `hkserverdebugdisplayhandler.rs`, `hkserverprocesshandler.rs`, `hksingleton.rs`, `hksocket.rs`, `hksolverallocator.rs`, `hkstacktracer.rs`, `hkstaticclassnameregistry.rs`, `hkstatisticscollector.rs`, `hkstatisticscollectorutil.rs`, `hkstatisticsprocess.rs` | 96 / 96 | 0 |  |
| havok-086 | `units/havok_sdk/hkstdiostreamreader.rs`, `hkstdiostreamwriter.rs`, `hkstopwatch.rs`, `hkstreamreader.rs`, `hkstreamstatisticscollector.rs`, `hkstreamwriter.rs`, `hkstring.rs`, `hkstringbuf.rs` | 88 / 88 | 0 |  |
| havok-087 | `units/havok_sdk/hkversionpatchmanager.rs` | 33 / 33 | 0 |  |
| havok-088 | `units/havok_sdk/hkstringmap.rs`, `hkstringptr.rs`, `hkstructurelayout.rs`, `hkswepttransform.rs`, `hkswepttransformutil.rs`, `hksystemclock.rs`, `hksystemmemoryblockserver.rs`, `hktagfilereader.rs`, `hkthreadmemory.rs`, `hktransform.rs`, `hktreebundleraycastutil.rs`, `hkunionfind.rs`, `hkvector4.rs`, `hkversionreporter.rs` | 93 / 93 | 0 |  |
| havok-089 | `units/havok_sdk/hkversionutil.rs`, `hkvisualdebugger.rs`, `hkwin32criticalsection.rs`, `hkwin32semaphore.rs`, `hkwin32thread.rs`, `hkxanimatedmatrixclass.rs`, `hkxattribute.rs`, `hkxattributegroup.rs`, `hkxattributeholder.rs`, `hkxenvironment.rs`, `hkxindexbufferclass.rs`, `hkxmaterial.rs`, `hkxmaterialclass.rs`, `hkxmaterialeffectclass.rs`, `hkxmaterialshaderclass.rs`, `hkxmaterialshaderset.rs`, `hkxmesh.rs`, `hkxmeshclass.rs`, `hkxmeshsection.rs`, `hkxmeshsectionclass.rs`, `hkxnode.rs`, `hkxnodeclass.rs`, `hkxnodeselectionsetclass.rs`, `hkxscene.rs`, `hkxsceneclass.rs`, `hkxskinbindingclass.rs`, `hkxsparselyanimatedboolclass.rs`, `hkxsparselyanimatedenumclass.rs`, `hkxsparselyanimatedstringclass.rs`, `hkxtexturefileclass.rs`, `hkxtextureinplaceclass.rs`, `hkxvertexbuffer.rs`, `hkxvertexdescription.rs` | 100 / 100 | 0 |  |
| havok-090 | `units/havok_sdk/hkxvertexvectordatachannelclass.rs`, `run_00c855f0.rs`, `run_00c90740.rs`, `run_00c90b80.rs`, `run_00c983e0.rs`, `run_00c9e0f0.rs`, `run_00cb1600.rs`, `run_00cb2050.rs`, `run_00cbf1a0.rs`, `run_00cbfba0.rs`, `run_00cc00b0.rs`, `run_00cc0820.rs`, `run_00cd2890.rs`, `run_00cd7160.rs`, `run_00cd87f0.rs`, `run_00cd8a50.rs`, `run_00cd9fe0.rs`, `run_00cdb2f0.rs`, `run_00cdd2d0.rs`, `run_00cde880.rs`, `run_00cdf560.rs`, `run_00cdf850.rs`, `run_00ce00f0.rs`, `run_00ce0c40.rs`, `run_00ce14b0.rs`, `run_00ce4e20.rs`, `run_00ce51f0.rs`, `run_00ce54c0.rs`, `run_00ce9840.rs`, `run_00ceb6f0.rs`, `run_00cf2180.rs`, `run_00cf2410.rs`, `run_00cf4f00.rs`, `run_00cf5070.rs`, `run_00cf56f0.rs`, `run_00cf5f80.rs`, `run_00cf69b0.rs` | 96 / 96 | 1 |  |
| havok-091 | `units/havok_sdk/run_00cf6b50.rs`, `run_00cf6de0.rs`, `run_00cf7540.rs`, `run_00cfa7a0.rs`, `run_00cfb050.rs`, `run_00cfb1e0.rs`, `run_00cfc580.rs`, `run_00cfcb80.rs`, `run_00d01b40.rs`, `run_00d043c0.rs`, `run_00d05db0.rs`, `run_00d06c30.rs`, `run_00d07070.rs`, `run_00d08370.rs`, `run_00d08420.rs`, `run_00d0a1a0.rs`, `run_00d0ad80.rs`, `run_00d0b040.rs`, `run_00d0b520.rs`, `run_00d0bb20.rs`, `run_00d10760.rs` | 100 / 100 | 0 |  |
| havok-092 | `units/havok_sdk/run_00d107b0.rs`, `run_00d10890.rs`, `run_00d1a300.rs`, `run_00d1b1d0.rs`, `run_00d1bad0.rs`, `run_00d1dbb0.rs`, `run_00d1f1a0.rs`, `run_00d1fa10.rs`, `run_00d217d0.rs`, `run_00d21cc0.rs`, `run_00d22160.rs`, `run_00d22d60.rs`, `run_00d231b0.rs`, `run_00d26390.rs`, `run_00d26760.rs`, `run_00d27200.rs`, `run_00d27ec0.rs`, `run_00d27f70.rs`, `run_00d284f0.rs`, `run_00d2b330.rs`, `run_00d2cca0.rs`, `run_00d2d3e0.rs`, `run_00d2daf0.rs`, `run_00d2dc70.rs`, `run_00d2f460.rs`, `run_00d31730.rs`, `run_00d33600.rs`, `run_00d36520.rs`, `run_00d37da0.rs`, `run_00d390e0.rs`, `run_00d39840.rs`, `run_00d3b380.rs`, `run_00d3c380.rs`, `run_00d3d1a0.rs`, `run_00d3e270.rs`, `run_00d3f620.rs`, `run_00d3fce0.rs` | 99 / 99 | 0 |  |
| havok-093 | `units/havok_sdk/run_00d400f0.rs`, `run_00d408e0.rs`, `run_00d41710.rs`, `run_00d41ec0.rs`, `run_00d42790.rs`, `run_00d440f0.rs`, `run_00d46410.rs`, `run_00d47750.rs`, `run_00d47f90.rs`, `run_00d48360.rs`, `run_00d49530.rs`, `run_00d49c40.rs`, `run_00d4b1a0.rs`, `run_00d4bd60.rs`, `run_00d4d950.rs`, `run_00d4e480.rs`, `run_00d4f3d0.rs` | 87 / 87 | 0 |  |
| havok-094 | `units/havok_sdk/run_00d51760.rs`, `run_00d554a0.rs`, `run_00d56e00.rs`, `run_00d57110.rs`, `run_00d584f0.rs`, `run_00d5d660.rs`, `run_00d5e0c0.rs`, `run_00d5e600.rs`, `run_00d5ed80.rs`, `run_00d5f480.rs`, `run_00d5f640.rs`, `run_00d60530.rs`, `run_00d60b40.rs`, `run_00d61210.rs`, `run_00d61470.rs`, `run_00d61f30.rs`, `run_00d62650.rs`, `run_00d62780.rs`, `run_00d62ef0.rs`, `run_00d63210.rs` | 98 / 98 | 0 |  |
| havok-095 | `units/havok_sdk/run_00d63420.rs`, `run_00d634e0.rs`, `run_00d63dc0.rs`, `run_00d64650.rs`, `run_00d652a0.rs`, `run_00d65f70.rs`, `run_00d661d0.rs`, `run_00d66af0.rs`, `run_00d66ed0.rs`, `run_00d678e0.rs`, `run_00d67e30.rs`, `run_00d68730.rs` | 100 / 100 | 0 |  |
| havok-096 | `units/havok_sdk/run_00d68820.rs`, `run_00d688f0.rs`, `run_00d68e60.rs`, `run_00d6a1a0.rs`, `run_00d6a8e0.rs`, `run_00d6ae10.rs`, `run_00d6bf60.rs`, `run_00d72030.rs`, `run_00d73380.rs`, `run_00d74a20.rs`, `run_00d74b70.rs`, `run_00d84ca0.rs`, `run_00d85fa0.rs`, `run_00d86220.rs`, `run_00d86bc0.rs`, `run_00d873f0.rs`, `run_00d87bd0.rs`, `run_00d87c20.rs`, `run_00d88030.rs`, `run_00d881d0.rs`, `run_00d92300.rs`, `run_00d942f0.rs`, `run_00d949a0.rs`, `run_00d94ec0.rs` | 98 / 98 | 0 |  |
| havok-097 | `units/havok_sdk/run_00d965b0.rs`, `run_00d97440.rs`, `run_00d98390.rs`, `run_00d984b0.rs`, `run_00d9af30.rs`, `run_00d9b450.rs`, `run_00d9e250.rs`, `run_00d9e3f0.rs`, `run_00d9e860.rs`, `run_00d9ec10.rs`, `run_00d9f6e0.rs`, `run_00d9fb30.rs`, `run_00d9fc70.rs`, `run_00da0010.rs`, `run_00da0910.rs`, `run_00da0ba0.rs`, `run_00da25a0.rs`, `run_00da2d70.rs`, `run_00da3400.rs`, `run_00da4900.rs`, `run_00da6dc0.rs` | 97 / 97 | 0 |  |
| havok-098 | `units/havok_sdk/run_00da6e60.rs`, `run_00da82e0.rs`, `run_00dacf10.rs`, `run_00dae3a0.rs`, `run_00db0060.rs`, `run_00db47a0.rs`, `run_00db78a0.rs`, `run_00db7ab0.rs`, `run_00db7c40.rs`, `run_00db7cf0.rs`, `run_00dba610.rs`, `run_00dc1bb0.rs`, `run_00dc9e60.rs`, `run_00dcc130.rs`, `run_00dccb70.rs`, `run_00dcd1b0.rs`, `run_00dced70.rs`, `run_00dcfec0.rs`, `run_00dd0420.rs`, `run_00dd0ff0.rs`, `run_00dd3020.rs`, `run_00dd31b0.rs`, `run_00dd4b00.rs`, `run_00dd4bf0.rs`, `run_00dd50f0.rs`, `run_00dd51d0.rs`, `run_00dd55a0.rs` | 88 / 88 | 0 |  |
| havok-099 | `units/havok_sdk/run_00dd62e0.rs`, `run_00dd7b40.rs`, `run_00dd8fa0.rs`, `run_00dd9130.rs`, `run_00dd95b0.rs`, `run_00dd97e0.rs`, `run_00dda7c0.rs`, `run_00ddb2f0.rs`, `run_00ddbeb0.rs`, `run_00ddc8e0.rs`, `run_00ddcbe0.rs`, `run_00ddcd50.rs`, `run_00ddce80.rs`, `run_00ddd2c0.rs`, `run_00ddd620.rs`, `run_00dddc40.rs` | 98 / 98 | 0 |  |
| havok-100 | `units/havok_sdk/run_00de87c0.rs` | 80 / 80 | 0 |  |
| havok-101 | `units/havok_sdk/run_00dde4c0.rs`, `run_00de0fe0.rs`, `run_00de1150.rs`, `run_00de2950.rs`, `run_00de2fa0.rs`, `run_00de4470.rs`, `run_00de48a0.rs`, `run_00de4de0.rs`, `run_00de5300.rs`, `run_00de59f0.rs`, `run_00de6550.rs`, `run_00de71d0.rs`, `run_00de7730.rs`, `run_00dee6f0.rs`, `run_00deefd0.rs`, `run_00def4c0.rs`, `run_00df06a0.rs`, `run_00df2510.rs`, `run_00df6380.rs`, `run_00df6a30.rs` | 98 / 98 | 0 |  |
| havok-102 | `units/havok_sdk/run_00df6db0.rs`, `run_00df7190.rs`, `run_00df7760.rs`, `run_00df8910.rs`, `run_00df9470.rs`, `run_00df9840.rs`, `run_00dfaf80.rs`, `run_00dfb2b0.rs`, `run_00dfb8d0.rs`, `run_00dfba10.rs` | 92 / 92 | 0 |  |
| havok-103 | `units/havok_sdk/run_00dfc630.rs` 00dfc570-00dfcaf0 | 52 / 52 | 0 |  |
| havok-104 | `units/havok_sdk/run_00dfc630.rs` 00dfcb00-00dfd120 | 52 / 52 | 0 |  |
| havok-105 | `units/havok_sdk/run_00dfd200.rs` | 37 / 37 | 0 |  |
| havok-106 | `units/havok_sdk/run_00dfbd30.rs`, `run_00dfbdf0.rs`, `run_00dfbf60.rs`, `run_00dfc070.rs`, `run_00dfc140.rs`, `run_00dfc290.rs`, `run_00dfc400.rs`, `run_00dfc530.rs`, `run_00dfd9b0.rs`, `run_00dfda80.rs`, `run_00dfde50.rs` | 98 / 98 | 0 |  |
| havok-107 | `units/havok_sdk/run_00dff0e0.rs` | 43 / 43 | 0 |  |
| havok-108 | `units/havok_sdk/run_00dfe280.rs`, `run_00dfe440.rs`, `run_00dfe510.rs`, `run_00dfe5b0.rs`, `run_00dfe6a0.rs`, `run_00dfe710.rs`, `run_00dfe9b0.rs`, `run_00dfeb00.rs`, `run_00dfeb70.rs`, `run_00dfebe0.rs`, `run_00dfee10.rs`, `run_00dfeeb0.rs`, `run_00dff8b0.rs`, `run_00dff990.rs` | 100 / 100 | 0 |  |
| havok-109 | `units/havok_sdk/run_00e000e0.rs` | 52 / 52 | 0 |  |
| havok-110 | `units/havok_sdk/run_00e00970.rs` | 34 / 34 | 0 |  |
| havok-111 | `units/havok_sdk/run_00dffb60.rs`, `run_00dffdb0.rs`, `run_00e00ed0.rs`, `run_00e01230.rs`, `run_00e01540.rs`, `run_00e017f0.rs`, `run_00e018f0.rs` | 97 / 97 | 0 |  |
| havok-112 | `units/havok_sdk/run_00e01a00.rs`, `run_00e01b20.rs`, `run_00e01c30.rs`, `run_00e01d10.rs`, `run_00e01e50.rs`, `run_00e01f60.rs`, `run_00e020f0.rs`, `run_00e022a0.rs`, `run_00e02370.rs`, `run_00e02490.rs`, `run_00e02640.rs`, `run_00e026f0.rs`, `run_00e02f30.rs`, `run_00e04a60.rs`, `run_00e04d90.rs`, `run_00e05100.rs`, `run_00e05c20.rs`, `run_00e0ab60.rs`, `run_00e10740.rs`, `run_00e10a00.rs`, `run_00e29250.rs` | 89 / 89 | 0 |  |
| havok-113 | `units/havok_sdk/run_00e2b070.rs`, `run_00e30f50.rs`, `run_00e31510.rs`, `run_00e31740.rs`, `run_00e31ad0.rs`, `run_00e347c0.rs`, `run_00e360e0.rs`, `run_00e36100.rs`, `run_00e39300.rs`, `run_00e39e50.rs`, `run_00e3a1e0.rs`, `run_00e3b630.rs`, `run_00e3c240.rs`, `run_00e3c9c0.rs`, `run_00e3dae0.rs`, `run_00e3ec00.rs`, `run_00e3eec0.rs`, `run_00e3f900.rs`, `run_00e401d0.rs`, `run_00e41e20.rs`, `run_00e42650.rs`, `run_00e45120.rs`, `run_00e45530.rs`, `run_00e467b0.rs`, `run_00e46820.rs`, `run_00e46b30.rs` | 99 / 99 | 0 |  |
| havok-114 | `units/havok_sdk/run_00e53090.rs` | 85 / 85 | 0 |  |
| havok-115 | `units/havok_sdk/run_00e5cee0.rs`, `run_00e63ec0.rs`, `run_00e64f00.rs`, `run_00e65d90.rs`, `signedquaternion.rs` | 53 / 53 | 0 |  |
| havok-116 | `units/havok_sdk/run_00e46df0.rs`, `run_00e484a0.rs`, `run_00e48df0.rs`, `run_00e499d0.rs`, `run_00e4a540.rs`, `run_00e4aaa0.rs`, `run_00e4ae00.rs`, `run_00e4ae80.rs`, `run_00e4af60.rs`, `run_00e4b570.rs`, `run_00e4e3f0.rs`, `run_00e4f910.rs`, `run_00e520b0.rs`, `run_00e59340.rs`, `run_00e59700.rs`, `run_00e5b3a0.rs`, `run_00e5b8f0.rs`, `run_00e5c650.rs`, `run_00e5ca80.rs`, `run_00e60e40.rs`, `run_00e61720.rs` | 100 / 100 | 0 |  |

## engine-speedtree

Files are under `crates/engine-speedtree/src/`.

| Batch | Files | Left / at creation | Overridable | Earlier claim |
| --- | --- | --- | ---: | --- |
| speedtree-001 | `units/speedtree/frondengine.rs` | 55 / 55 | 0 | #1330 |
| speedtree-002 | `units/speedtree/billboardleaf.rs`, `branchinfo.rs`, `camera.rs`, `fileaccess.rs`, `leafinfo.rs`, `leaflod.rs`, `lightingengine.rs`, `projectedshadow.rs`, `run_00b0d5d0.rs`, `run_00b0d7a0.rs`, `run_00b0dae0.rs`, `run_00b0dce0.rs`, `run_00b0e1a0.rs`, `run_00b156b0.rs`, `run_00b169c0.rs`, `run_00b1e3e0.rs`, `run_00b1e750.rs`, `run_00b1e970.rs`, `run_00b1eb00.rs`, `run_00b1f590.rs` | 96 / 96 | 0 | #1333, #1334, #1331 |
| speedtree-003 | `units/speedtree/run_00b1ff50.rs` | 30 / 30 | 0 | #1331 |
| speedtree-004 | `units/speedtree/run_00b23f10.rs` | done (0 / 65) | 0 | #1329 |
| speedtree-005 | `units/speedtree/run_00b1fab0.rs`, `run_00b2ab50.rs`, `run_00b2daf0.rs`, `run_00b2df90.rs`, `run_00b2e250.rs`, `run_00b30c80.rs`, `run_00b31070.rs`, `run_00b37590.rs`, `run_00b3c3b0.rs`, `run_00b3c5a0.rs`, `run_00b3c910.rs`, `run_00b3d800.rs`, `run_00b3db50.rs`, `run_00b3efe0.rs`, `run_00b3f0a0.rs`, `run_00b40070.rs`, `run_00b40850.rs`, `run_00b40a60.rs` | 92 / 92 | 0 | #1334, #1333, #1332 |
| speedtree-006 | `units/speedtree/speedtreert.rs` 00b036d0-00b09270 | done (0 / 53) | 0 | #1328 |
| speedtree-007 | `units/speedtree/speedtreert.rs` 00b092a0-00b0ec20 | done (0 / 53) | 0 | #1328 |
| speedtree-008 | `units/speedtree/run_00b42a60.rs`, `treeengine.rs`, `windengine.rs`, `windinfo.rs` | 41 / 41 | 0 | #1332, #1334 |
