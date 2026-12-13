//! The fixes preset: what runs differently from FalloutNV.exe 1.4.0.525 (docs/FIXES.md).
//!
//! A player who changes nothing gets the `fixes` set; `vanilla` is the original's behaviour, and every
//! comparison, gate and recording pins it (the maintainer, 2026-11-02). [`Choice`] is read once at
//! start-up and [`install`] binds it before the first frame: a fix that is on is registered over the
//! translation at its exe address, a fix that is off registers nothing, so the translation runs as
//! it is and no call tests a flag. The translations themselves are never edited for a fix.
//!
//! [`crate::Host::start`] installs nothing: tests and tools run the original. The viewer reads the
//! choice ([`Choice::read`]) and calls [`crate::Host::start_with`].

use engine::prelude::*;
use std::path::{Path, PathBuf};

/// One fix: a behaviour that differs from the exe, registered at exe addresses.
pub struct Fix {
    /// Its name in the start-up line and in docs/FIXES.md.
    pub name: &'static str,
    /// The environment variable that turns only this fix on (`1`) or off (`0`) whatever the preset
    /// says: for tests and gates. A player has the preset and [`Choice::frame_limit`].
    pub env: &'static str,
    /// The exe addresses it registers at. Every one is in `crates/engine-core/data/overridable.tsv`,
    /// so typed code keeps calling it by address (a test here checks).
    pub addresses: &'static [u32],
    /// One line: what it changes.
    pub summary: &'static str,
    /// Registers it, at [`Fix::addresses`] only.
    pub install: fn(&mut Engine),
}

/// The fixes, in the order they are installed.
pub static FIXES: &[Fix] = &[
    crate::uncap::FIX,
    crate::uncap::PHYSICS_FIX,
    crate::uncap::SLOW_MOTION_FIX,
    crate::uncap::MENU_FIX,
    crate::pause_backdrop_covers::FIX,
    crate::uncap::GRAB_FIX,
    crate::phys_blend::FIX,
    crate::mod_fit_worn::FIX,
    crate::fader_cover::FIX,
    crate::topic_index::FIX,
    KEEP_COSAVE_PLUGINS,
    JIP_INSTALLED,
    JIP_COSAVE_FIXES,
    JIP_VANILLA_COMMANDS,
    JIP_GAME_PATCHES,
    JG_EDITOR_IDS,
    JG_INSTALLED,
    SHOWOFF_INSTALLED,
    UIO,
    SCRIPT_ERROR_GUARD,
    IMOD_EVENT_FORM_CHECK,
    INVENTORY_REFERENCE_CHECKS,
    SCRIPT_SIZE_CAPS,
    SCRIPT_NULL_GUARD,
    SCRIPT_CYCLE_GUARD,
    SCRIPT_UI_SORT_PATHS,
    SCRIPT_LIST_GUARD,
    XNVSE_EXTRACT_ARGS,
    SHADER_WARM,
    IO_WAIT_ENDS_ON_COMPLETION,
    LOAD_STEPS,
    DEAD_LIGHTS,
    THREAD_HEAP,
    crate::half_loaded_move::FIX,
    crate::player_high_process::FIX,
    crate::grid_shift_wait::FIX,
    TEXTURE_READ_FIRST,
    crate::cell_entry_wait::FIX,
    SCRIPTS_AFTER_AI_TASKS,
    crate::cell_offsets::FIX,
    FACIAL_HAIR_BY_RACE_FOLDER,
    crate::patch_data::STRIP_LOD_WATER,
    crate::direct_files::FIX,
    crate::crash_fixes::FIX,
    crate::quit_audio_stop::FIX,
    DRAW_THREAD,
    HAVOK_REF_COUNTS,
    GRID_STEPS,
];

/// The IO manager's wait for queued loads (`00c3dfa0`: main at a cell border, a load, a save) sleeps
/// 50 ms a turn while the completed work is short of what is in flight; here the sleep ends as
/// soon as it is not (looked at after each 1 ms sleep; 50 ms by the clock or 50 looks at most), so
/// the wait for queued loads ends when they are done, not at its next 50 ms step. Vanilla keeps the
/// 50 ms steps.
pub const IO_WAIT_ENDS_ON_COMPLETION: Fix = Fix {
    name: "IO wait ends on completion",
    env: "NV_IO_WAIT",
    addresses: &[0x00c3_dfa0],
    summary: "the wait for queued loads (a cell border, a load, a save) ends when they are done, not at its next 50 ms step",
    install: install_io_wait,
};

fn install_io_wait(e: &mut Engine) {
    use engine::units::bsmain::iomanager::fn_00c3dfa0_waking_early;
    let (at, f) = engine::entry!(0x00c3_dfa0, fn_00c3dfa0_waking_early(Ptr, i32));
    e.register(at, f);
}

/// Scripts after the AI tasks: with real threads the main loop body (`0086e650`) kicks the two AI
/// linear task threads (`008c78c0` at `0086ec87`), renders, and runs every object and quest script
/// (`008705d0` -> `0086f670` -> `00455490`) before it waits for the threads (`008c7990` at
/// `0086ee4e`). On Windows their few milliseconds are done long before main's scripts; here they
/// overlap them, and the second thread's physics step (`008c7f50` -> `00453550` ->
/// `hkpWorld::stepDeltaTime`) and a script moving a node (360 Movement's `SetNifBlockRotation`:
/// `00c65b00` -> `bhkRigidBody::SetPosRot` `00c8d1d0` -> `00ca8700`) change the Havok world's
/// critical-operation count (`hkpWorld` +0x94) at once without a lock. A lost update leaves the
/// count held by nobody, and the world's pending operations then queue themselves again for good:
/// the guest stack fills in `00cf7c10`, or `00cb5570`'s merges loop forever. With the row,
/// `008705d0` waits before `0086f670` until each worker kicked this frame has released its done
/// semaphore, without taking it, so `008c7990` goes on as before
/// (`engine::units::fallout_misc::main_p2::fn_008705d0_scripts_after_ai_tasks`): the order the
/// game relies on. A frame that kicked none does not wait (`011dfa19` clear), and with stepped
/// threads, where the workers take turns, nothing changes. Between the kick and the scripts no
/// worker waits for main: the workers wait only on each other's stage events (`008c7a70`) and on
/// the semaphore at `011dfafc`, which main releases at the end of its drawing (`008c80e0(0)` in
/// `0086ff70`, before `008705d0`), and main holds no lock at the wait. Only the frame's object
/// and quest scripts wait: mod code main runs earlier in the frame, after the kick (JohnnyGuitar
/// NVSE's render events, `e.site(0x0087_0244)` in `0086ff70`), still runs beside the workers.
/// Vanilla runs the scripts while the workers run.
pub const SCRIPTS_AFTER_AI_TASKS: Fix = Fix {
    name: "scripts after the AI tasks",
    env: "NV_SCRIPTS_AFTER_AI_TASKS",
    addresses: &[0x0087_05d0],
    summary: "the frame's object and quest scripts wait for the AI threads' work of the frame, as they come after it on the original's hardware, so such a script moving an object can no longer meet the physics step and freeze or stop the game",
    install: install_scripts_after_ai_tasks,
};

fn install_scripts_after_ai_tasks(e: &mut Engine) {
    use engine::units::fallout_misc::main_p2::fn_008705d0_scripts_after_ai_tasks;
    let (at, f) = engine::entry!(0x0087_05d0, fn_008705d0_scripts_after_ai_tasks(Ptr));
    e.register(at, f);
}

/// Loads finished in small steps: in play the game finishes background loads on main once a frame
/// (`IOManager::UpdateQueue`, `00c3dbf0`): first the model loader's walk over its queued references
/// (`00448cc0`, which starts their loads front to back, up to 5 ms), then completed loads until
/// `iPostProcessMilliseconds` (5 ms) have passed, the clock looked at only after each one. The exe
/// starts that clock before the walk, so the walk runs inside the same budget. While the loaders
/// are busy (running across cell borders) the two use the whole 5 ms frame after frame. With the
/// row, in play (the IO manager's mode 6) and whatever the IO manager's count of loads says (it
/// reads 0 right after a cell border, when the new references wait for the walk and their finishes
/// wait in the queue: neither is in that count), the walk and the completed loads together get
/// [`LOAD_STEPS_MS`] on the game's clock (so while the walk has work a frame finishes one load),
/// and the backlog after a border drains over about 60 frames (up to about a second for objects at
/// the grid's edge). A backlog main is not getting through gets a catch-up: when 32 or more finishes
/// have waited for more than 60 frames in a row and their count has not come down by 32 from its
/// highest in the last 60 (`run_00c3dbf0::PLAY_CATCH_UP_AFTER`; reasoned for dense mods, a low frame
/// rate or very fast movement, not seen on the 12-01 routes), the completed loads get their own
/// clock, started after the model loader's drain and walk, of [`LOAD_STEPS_MS`] plus 1 ms for each
/// 32 waiting, at most 2 more, until fewer than 32 wait (the hitch log marks each such frame). The
/// game's own waits for loads and the loading screens keep the game's limits. A player's own
/// `iPostProcessMilliseconds` line in `Fallout.ini` or `FalloutPrefs.ini` wins for the completed
/// loads (the game's budget and clock, the walk's 1 ms inside it, no catch-up). The same work in
/// the same order, spread over more frames.
pub const LOAD_STEPS: Fix = Fix {
    name: "loads finished in small steps",
    env: "NV_LOAD_STEPS",
    addresses: &[0x00c3_dbf0, 0x0044_8cc0],
    summary: "while running across cell borders the game finishes its background loads in smaller steps each frame, so frame times jump less; objects at the grid's edge may take up to about a second to appear",
    install: install_load_steps,
};

/// Dead lights in a light list: a lighting property can keep a light after the light was destroyed
/// (its destructor `00b9f0c0` takes it out only of the properties of the geometries in its own list,
/// and `RemoveLight` `00b717a0` does nothing on a fenced property), and the original then reads
/// through the light's cleared `spLight` in `ResortLights` (`00b70390`), the active-light walks and
/// the pass staging: a stop seen in the staged fight with JIP's projectile lights (2026-11-22). JIP's
/// game patches guard one of those walkers only (G01, `0xB707E0`). With the row such an entry is
/// taken out and the object's passes rebuilt (at each lighting property's `GetRenderPasses`: the
/// typed `00b67be0` and, hooked here, the translated `00bb4740` and `00c058f0`), the walks skip it,
/// and the first few are printed (`engine_typed::lights::dead`, `engine::dead_lights`).
pub const DEAD_LIGHTS: Fix = Fix {
    name: "dead lights in a light list",
    env: "NV_DEAD_LIGHT_GUARD",
    addresses: &[0x00bb_4740, 0x00c0_58f0],
    summary: "a light destroyed while an object's light list still held it is taken out of the list instead of stopping the game (the original reads through it; seen in fights with JIP's projectile lights)",
    install: install_dead_lights,
};

fn install_dead_lights(e: &mut Engine) {
    engine::dead_lights::install(e);
}

/// The thread heap (`engine_core`'s `mem/pools.rs`): the blocks of the game's memory pools (8 to
/// 596 bytes, nearly every object, list node and string the game makes) come from runs of one
/// pool each through each thread's own cache, with no lock and no table lookup on the common path;
/// the same answers to the game (sizes, alignment, zero fill, a freed block reused only for its own
/// pool). It changes where blocks go, nothing the game computes. Lead's check on 2026-11-23 (play
/// build nov22e): the pause menu with mods opens in 45-54 ms (65-67 off), the staged fight runs 61.0
/// fps with 0 stutters (53.3 and 21 off). Vanilla keeps the heap's own path.
pub const THREAD_HEAP: Fix = Fix {
    name: "thread heap",
    env: "NV_THREAD_HEAP",
    addresses: &[],
    summary: "the game's small blocks (nearly every object and string) come from each thread's own cache, with no lock: pause menus with mods open faster and fights stutter less",
    install: install_thread_heap,
};

fn install_thread_heap(e: &mut Engine) {
    e.mem.enable_thread_heap();
}

/// The milliseconds a frame [`LOAD_STEPS`] gives the walk and the completed loads in play (the
/// completed loads' own budget in the catch-up, before the backlog's extra).
pub const LOAD_STEPS_MS: u32 = 1;

/// Whether an INI text sets `iPostProcessMilliseconds` in `[BackgroundLoad]`.
pub fn ini_sets_post_process_budget(text: &str) -> bool {
    crate::game_ini::value(text, "BackgroundLoad", "iPostProcessMilliseconds").is_some()
}

fn player_sets_post_process_budget() -> bool {
    let Some(ini) = crate::game_ini::path() else {
        return false;
    };
    let prefs = ini.with_file_name("FalloutPrefs.ini");
    [ini, prefs].iter().any(|p| {
        std::fs::read(p)
            .map(|b| ini_sets_post_process_budget(&String::from_utf8_lossy(&b)))
            .unwrap_or(false)
    })
}

fn install_load_steps(e: &mut Engine) {
    use engine::units::bsmain::run_00c3dbf0::{fn_00c3dbf0_play_budget, PLAY_BUDGET_MS};
    use engine::units::fallout_shared::modelloader_p3::{fn_00448cc0_limited, LOADER_WALK_MS};
    use std::sync::atomic::Ordering::Relaxed;
    LOADER_WALK_MS.store(LOAD_STEPS_MS, Relaxed);
    let (at, f) = engine::entry!(0x0044_8cc0, fn_00448cc0_limited(Ptr) -> bool);
    e.register(at, f);
    if !player_sets_post_process_budget() {
        PLAY_BUDGET_MS.store(LOAD_STEPS_MS, Relaxed);
        let (at, f) = engine::entry!(0x00c3_dbf0, fn_00c3dbf0_play_budget(Ptr) -> bool);
        e.register(at, f);
    }
}

/// The loading thread made a texture's renderer data (`00e6dc40`) under the renderer's source-data
/// lock (+0x180) and read and inflated the texture's file inside it, so main, binding another
/// texture, waited for that read (6-13 ms in border frames). With the row the file is read first,
/// with the same calls, and only the making stays under the lock, in the same order
/// (`engine::units::unplaced::run_00e673f0::read_first`). A texture the model loader's queued
/// texture makes with a file object of its own (`00a5fe30`, from `QueuedTexture::Run`) is read
/// first too: that call makes the texture's renderer data before it hands the texture out, so its
/// file is that making's alone. Vanilla reads both under the lock.
pub const TEXTURE_READ_FIRST: Fix = Fix {
    name: "texture files read before the renderer's lock",
    env: "NV_TEXTURE_READ_FIRST",
    addresses: &[0x00e6_dc40, 0x00a5_fe30],
    summary: "a texture file is read and unpacked before the renderer's lock is taken, so drawing does not wait for it",
    install: install_texture_read_first,
};

fn install_texture_read_first(e: &mut Engine) {
    use engine::units::unplaced::run_00e673f0::read_first::{
        fn_00a5fe30_reading_first, fn_00e6dc40_reading_first,
    };
    let (at, f) = engine::entry!(0x00e6_dc40, fn_00e6dc40_reading_first(Ptr, Ptr) -> bool);
    e.register(at, f);
    let (at, f) = engine::entry!(0x00a5_fe30, fn_00a5fe30_reading_first(u32, Ptr, Ptr, u8) -> Ptr);
    e.register(at, f);
}

/// The character menu's facial hair list offers every playable head part to every race
/// (`005e7a60` tests only the playable bit), so a plugin's own race cannot keep its refitted beards
/// to itself. With the row a race whose head model (for the chosen sex) lies in a directory of its
/// own with playable head parts under it is offered only those parts, and every other race all
/// parts but those (`engine::units::fallout_interface::racesexmenu::FacialHairFilter`): `_Create`
/// (`007acb60`) builds the list so, and a click that changes the race or sex (`007adce0`) builds it
/// again when the offered parts change, which the original never does. A worn playable part the
/// choice is not offered is taken off there and after a face preset's copy (`SliderRelease`,
/// `007b4b50`). For the game's own data nothing changes. Vanilla offers every part to every race.
pub const FACIAL_HAIR_BY_RACE_FOLDER: Fix = Fix {
    name: "facial hair by race folder",
    env: "NV_FACIAL_HAIR_RACE",
    addresses: &[0x007a_cb60, 0x007a_dce0, 0x007b_4b50],
    summary:
        "facial hair made for one race's head is offered only to that race in the character menu",
    install: install_facial_hair_by_race_folder,
};

fn install_facial_hair_by_race_folder(e: &mut Engine) {
    use engine::units::fallout_interface::racesexmenu::{
        race_sex_menu_create_contents_facial_hair_by_race,
        race_sex_menu_do_click_facial_hair_by_race,
        race_sex_menu_slider_release_facial_hair_by_race, RaceSexMenu,
    };
    let (at, f) = engine::entry!(
        0x007a_cb60,
        race_sex_menu_create_contents_facial_hair_by_race(Ptr<RaceSexMenu>, i32)
    );
    e.register(at, f);
    let (at, f) = engine::entry!(
        0x007a_dce0,
        race_sex_menu_do_click_facial_hair_by_race(Ptr<RaceSexMenu>, i32, u32)
    );
    e.register(at, f);
    let (at, f) = engine::entry!(
        0x007b_4b50,
        race_sex_menu_slider_release_facial_hair_by_race(Ptr<RaceSexMenu>)
    );
    e.register(at, f);
}

/// The built-in script extender's rows (docs/FIXES.md, "The script extender"): each sets a flag
/// `crates/nvse` reads, at no exe address of its own.
pub const KEEP_COSAVE_PLUGINS: Fix = Fix {
    name: "co-save keeps other plugins",
    env: "NV_COSAVE_KEEP",
    addresses: &[],
    summary:
        "a co-save's sections of plugins not built in (JohnnyGuitar NVSE's, ShowOff's, ...) are written back while the same files are loaded",
    install: install_keep_cosave_plugins,
};

fn install_keep_cosave_plugins(e: &mut Engine) {
    nvse::saveload::set_keep_other_plugins(e, true);
}

/// JIP LN NVSE answers "installed" (step 3.10's switch; on in the fixes preset with [`UIO`] and
/// [`KEEP_COSAVE_PLUGINS`], off in vanilla): its identity, its place in xNVSE's list of
/// plugins, its built commands' names and handlers, its hooks and its own always-on patches;
/// the JIP rows ([`JIP_VANILLA_COMMANDS`], [`JIP_GAME_PATCHES`], [`JIP_COSAVE_FIXES`]) then follow
/// their own switches. The row sets a flag; `jip::install` (after xNVSE, in
/// [`crate::install_rows_and_extenders`]) reads it. Off, JIP answers "not installed", as on main before the
/// row: the same records, the same registrations.
pub const JIP_INSTALLED: Fix = Fix {
    name: "JIP LN NVSE built in",
    env: "NV_JIP_INSTALLED",
    addresses: &[],
    summary: "JIP LN NVSE answers \"installed\" to mods (MCM, oHUD and others that need it), with all its commands, its hooks and the game patches built so far (the README gives the counts)",
    install: install_jip_installed,
};

fn install_jip_installed(e: &mut Engine) {
    jip::set_answers_installed(e, true);
}

/// JohnnyGuitar NVSE's corrections of JIP LN NVSE's co-save (`SerializationFixes`), a flag
/// `crates/jip` reads: JIP's extra data written with the right sizes as version 2, JIP's own
/// version 1 not read, an unloaded owner's script variables skipped whole.
pub const JIP_COSAVE_FIXES: Fix = Fix {
    name: "JIP co-save fixes",
    env: "NV_JIP_COSAVE_FIX",
    addresses: &[],
    summary:
        "JIP LN NVSE's co-save as JohnnyGuitar NVSE corrects it: extra data with the right sizes (version 2), the damaged version 1 not read",
    install: install_jip_cosave_fixes,
};

fn install_jip_cosave_fixes(e: &mut Engine) {
    jip::cosave::set_johnny_guitar_fixes(e, true);
}

/// JIP LN NVSE's versions of seven of the game's own commands (`InitCmdPatches`: `MenuMode`,
/// `GetItemCount`, `GetContainer`, `IsInList`, `GetHitLocation`, `HasPerk`, `GetNVSEVersionFull` at
/// `0x127D`), a flag `crates/jip` reads: they change vanilla commands, so they are a row (ADR-0016
/// §5). They take effect only once JIP answers "installed" (the row [`JIP_INSTALLED`], on in
/// the fixes preset).
pub const JIP_VANILLA_COMMANDS: Fix = Fix {
    name: "JIP vanilla commands",
    env: "NV_JIP_VANILLA_CMDS",
    addresses: &[],
    summary:
        "JIP LN NVSE's versions of seven of the game's commands (MenuMode, GetItemCount, IsInList, HasPerk for followers, ...), once JIP is built in",
    install: install_jip_vanilla_commands,
};

fn install_jip_vanilla_commands(e: &mut Engine) {
    jip::overrides::set_vanilla_commands(e, true);
}

/// JIP LN NVSE's game patches (its changes to the game's own code: `InitGamePatches`, the
/// `[GamePatches]` switches of the player's `jip_nvse.ini`, step 3.9), a flag `crates/jip` reads:
/// they change the game for every player, so they are a row (ADR-0016 §5). They take effect only
/// once JIP answers "installed" (the row [`JIP_INSTALLED`], on in the fixes preset); JIP's own
/// wraps then go over the rows installed here (the dialogue topic index at `0061a310`).
pub const JIP_GAME_PATCHES: Fix = Fix {
    name: "JIP game patches",
    env: "NV_JIP_GAME_PATCHES",
    addresses: &[],
    summary:
        "JIP LN NVSE's changes to the game's own code, on with JIP; some change play for every player (JIP's hit damage, the V.A.T.S. damage multiplier on the player, vendors' repair up to 100%, 2-second corner messages, Ctrl/Shift quantity keys)",
    install: install_jip_game_patches,
};

fn install_jip_game_patches(e: &mut Engine) {
    jip::game_patches::set_row(e, true);
}

/// The driver compiles a Direct3D 9 shader at its first draw: the first shot's frame took 25-46 ms
/// (7 shaders the game made at start-up, first drawn with at the shot), and the NVIDIA driver
/// compiles a pixel shader again for a multisampled target. With the row the real backend draws
/// once with each shader the game makes into a 1x1 target of its own, and once more into a 1x1
/// target of each multisample type the game's render targets use (the scene's 8x, the 4x of its
/// 1024x1024 targets), a few milliseconds after each `Present` (`engine_platform::d3d9backend`):
/// the compiles happen in the menus instead. No exe address; nothing the game draws changes.
pub const SHADER_WARM: Fix = Fix {
    name: "shaders compiled ahead of first use",
    env: "NV_SHADER_WARM",
    addresses: &[],
    summary:
        "the driver compiles each of the game's shaders in the menus, not at its first draw in play",
    install: install_shader_warm,
};

fn install_shader_warm(e: &mut Engine) {
    engine_platform::d3d9real::want_shader_warm(e, true);
}

pub const SCRIPT_ERROR_GUARD: Fix = Fix {
    name: "script error loop guard",
    env: "NV_NVSE_ERROR_GUARD",
    addresses: &[],
    summary: "an error inside a RuntimeScriptError handler is not sent to the handlers again; a JIP batch script or snippet running itself stops 64 deep",
    install: install_script_error_guard,
};

fn install_script_error_guard(e: &mut Engine) {
    nvse::events::set_error_guard(e, true);
}

pub const IMOD_EVENT_FORM_CHECK: Fix = Fix {
    name: "image-space event form check",
    env: "NV_NVSE_IMOD_CHECK",
    addresses: &[],
    summary:
        "OnRemoveIMOD only for a modifier form's instance that ran out (not depth of field or blur)",
    install: install_imod_event_form_check,
};

fn install_imod_event_form_check(e: &mut Engine) {
    nvse::call_sites::set_imod_form_check(e, true);
}

pub const INVENTORY_REFERENCE_CHECKS: Fix = Fix {
    name: "script reference checks",
    env: "NV_NVSE_INVREF_CHECK",
    addresses: &[],
    summary: "a reference handed to a script with parts missing no longer stops the game: an inventory reference with no base form or cell, or a door whose teleport or lock data or linked door is missing, answers 0 in the door, key and cell owner commands (GetLinkedDoor, GetDoorTeleportX..Rot, SetDoorTeleport, SetOpenKey, GetParentCellOwner, GetParentCellOwningFactionRequiredRank); and the inventory references' own slips: a removed stack leaves the container's entry before its data is freed, a sale ends with its event, a container entry without a form is passed over; HasOwnership and IsOwned on a reference with no cell or base form answer 0, the cell scans pass over a reference with no base form, and GetNextRef on a scan that ended in the console or was never built answers as its first call did (the error, 0); GetDoorSound on a door without that sound answers 0 (and on no form prints nothing in the console), GetLevCreatureRefs and GetLevCharacterRefs pass over a leveled entry without a form, GenericCheckForm passes over an empty node of the list, and IsRefInList finds nothing in a reference's missing base form",
    install: install_inventory_reference_checks,
};

fn install_inventory_reference_checks(e: &mut Engine) {
    nvse::invref::set_checks(e, true);
}

pub const SCRIPT_SIZE_CAPS: Fix = Fix {
    name: "script array and string size caps",
    env: "NV_NVSE_SIZE_CAPS",
    addresses: &[],
    summary:
        "arrays the script commands make or grow stop at 8,388,608 elements; an empty text replaced a given number of times stops at 64 MiB; a format string the C runtime refuses or has no memory for is made safely instead of ending the game",
    install: install_script_size_caps,
};

fn install_script_size_caps(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::SIZE_CAPS, true);
}

pub const SCRIPT_NULL_GUARD: Fix = Fix {
    name: "script missing array guard",
    env: "NV_NVSE_NULL_GUARD",
    addresses: &[],
    summary:
        "ar_Count and ar_GetNth on a missing array answer 0, and a format string's string outside the game's memory ends the text, instead of stopping the game",
    install: install_script_null_guard,
};

fn install_script_null_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::NULL_GUARD, true);
}

pub const SCRIPT_CYCLE_GUARD: Fix = Fix {
    name: "script array cycle guard",
    env: "NV_NVSE_CYCLE_GUARD",
    addresses: &[],
    summary:
        "a deep copy, deep compare or dump of an array that holds itself ends where it meets itself again, instead of running out of stack",
    install: install_script_cycle_guard,
};

fn install_script_cycle_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::CYCLE_GUARD, true);
}

pub const SCRIPT_LIST_GUARD: Fix = Fix {
    name: "script list and scan guard",
    env: "NV_NVSE_LIST_GUARD",
    addresses: &[],
    summary:
        "an inventory list or a form list the script commands walk that runs back into itself, GetPaired asking for the same stack again, or a cell scan (GetFirstRef, GetNumRefs, GetRefs and the rest) whose depth takes it past the cell grid's 8-bit positions ends the walk; a name xNVSE copies into a 256- or 512-byte buffer (GetAgeClass's race name, AddAnimation's and DelAnimation's name, the setting and file names GetNumericGameSetting, IsModLoaded and the rest take) is read whole when it is longer; the list SetHotkeyItem gives a stack gets the game's vtable; the token commands (GetTokenValue, SetTokenValue and the rest) answer for an item only in the base container (the Pip-Boy, for one); OutputLocalMapPicturesOverride draws the whole grid square; none of these stops or hangs the game",
    install: install_script_list_guard,
};

fn install_script_list_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::LIST_GUARD, true);
}

/// xNVSE's argument reader for the game's own commands where they carry an inline expression
/// (ADR-0016 §5's `xnvse.extract_args`; `nvse::args::set_game_inline`): a line of a game command
/// with `0xFFFF` (the new script language's arguments, a parenthesised argument compiled at run
/// time or by xNVSE's GECK) is read by xNVSE's reader, as xNVSE's entry jump reads every line;
/// a line without one is the exe's read. Off, the exe reads such a line as the game without
/// xNVSE does: a string argument's length read as -1, a copy of 4 GB, the game's own crash.
pub const XNVSE_EXTRACT_ARGS: Fix = Fix {
    name: "game commands read xNVSE's argument expressions",
    env: "NV_NVSE_EXTRACT_ARGS",
    addresses: &[],
    summary: "a game command's argument written as an xNVSE expression (in parentheses, or any argument in the new script language, and in mods compiled with xNVSE's GECK) is compiled and read as xNVSE reads it, inside set and if too; other lines are read by the game's own reader as before; off, such an argument is read by the game's reader, which can crash the game on a string, as without xNVSE",
    install: install_xnvse_extract_args,
};

fn install_xnvse_extract_args(e: &mut Engine) {
    nvse::args::set_game_inline(e, true);
}

pub const SCRIPT_UI_SORT_PATHS: Fix = Fix {
    name: "script UI list sort by nested paths",
    env: "NV_NVSE_UI_SORT_PATHS",
    addresses: &[],
    summary:
        "SortUIListBox with a key, destination or increment path through a child tile finds it on every item; xNVSE finds it only on the first and the list does not sort",
    install: install_script_ui_sort_paths,
};

fn install_script_ui_sort_paths(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::UI_SORT_PATHS, true);
}

/// The world's draw on a thread of its own (step 2; EXPERIMENTAL, off in every preset, [`OFF_IN_EVERY_PRESET`]):
/// the world pass posts the world draw (`00b6ba20` and `00b6b930`) to a drawing thread and joins it at the next
/// frame's start, before the controls are read, or earlier where the frame's tail reaches what the draw uses
/// (`engine::draw_thread`, [`crate::draw_thread`]). It needs real threads with the render thread; stepped threads
/// are its check form. `NV_DRAW_THREAD=poison` (the environment only, for checks) is on with the packet's
/// POISON check (stepped threads only). The draw family's packet hand-off is wired; with the geometry family on (since
/// 2026-11-16) a frame would be posted, and the first posted job still stops the run (`00b66570` on the helper), so the
/// row stays off in every preset and the host refuses it unless `NV_DRAW_THREAD_CHECK=1` names the drawing thread's own
/// check work (`crate::draw_thread::refusal`).
pub const DRAW_THREAD: Fix = Fix {
    name: "world drawn on a second thread (experimental)",
    env: "NV_DRAW_THREAD",
    addresses: &[],
    summary: "experimental, off in every preset: the world's draw on a thread of its own beside the end of the frame; refused for now (not working yet: the first posted frame stops the run), so the world is still drawn on main",
    install: install_nothing,
};

/// Havok reference counts without the global lock (OFF in every preset, [`OFF_IN_EVERY_PRESET`], until its in-game
/// check): every Havok object's reference count is guarded by one global critical section the game always has on
/// (`00c90830` sets the lock mode 1), and the physics step holds it whole (`hkpWorld::stepDeltaTime` takes the
/// world's lock, `00c91180`, which is `lockAll`), so a reference change on main while the physics thread steps waits
/// for the step (7.0 ms in the 2026-11-22 play log). With the row the six reference functions change the count in one
/// atomic operation and never take the section (`engine::units::havok_sdk::hkreferencedobject`, "Havok reference
/// counts without the global lock"); the world's lock and `lockAll` keep it. Same counts, same deletes.
pub const HAVOK_REF_COUNTS: Fix = Fix {
    name: "Havok reference counts without the global lock",
    env: "NV_HAVOK_REFS",
    addresses: &engine::units::havok_sdk::hkreferencedobject::LOCK_FREE_ADDRESSES,
    summary: "off in every preset until checked: a physics object's reference count changes in one atomic step instead of under Havok's one global lock, so the main thread no longer waits for the physics step to finish",
    install: install_havok_ref_counts,
};

fn install_havok_ref_counts(e: &mut Engine) {
    engine::units::havok_sdk::hkreferencedobject::lock_free_turn_on(e);
}

/// Cell borders in steps (OFF in every preset, [`OFF_IN_EVERY_PRESET`], until its in-game check): at a grid shift in
/// play, the outer ring's new cells have their references attached and their models queued (`0054bcf0`, with the
/// buffer entry and the 3D update: `TES::GridArrayLoad`'s second loop) over the next grid updates, two cells at the
/// start of each, in the exe's order, instead of all in the shift's frame (about 5 ms of it in the cellb runs). The
/// same calls with the same arguments. There is no grid update while a menu is up or time is frozen, so cells pending
/// when one opens wait until it closes; a straight border leaves up to `uGridsToLoad` cells and a diagonal one up to
/// twice that less one (9 on the default 5, 21 on 11). Meanwhile the cells are loaded but not attached (load state 5,
/// which the exe has only inside a grid load): their actors count as in the loaded area, and a reference added to one
/// gets its 3D at once. The next shift, a grid load, an area switch, a change of world space, any detach of a grid cell, a save and a load finish
/// them first, so none is detached before its attach (`engine::units::fallout_shared::tes`, "cell borders in steps").
pub const GRID_STEPS: Fix = Fix {
    name: "cell borders in steps",
    env: "NV_GRID_STEPS",
    addresses: &[],
    summary: "off in every preset until checked: at a cell border the new cells' objects are brought into the world over the next few grid updates, two cells each (none while a menu is up), so the border frame does less at once",
    install: install_grid_steps,
};

fn install_grid_steps(e: &mut Engine) {
    engine::units::fallout_shared::tes::grid_steps_turn_on(e);
}

/// UI Organizer built in (`crates/uio`, parts 1 and 2): its lists (`Data\uio\supported.txt` and
/// `Data\uio\public\*.txt`) put UI mods' additions into the menus, in memory, and every menu file
/// is read through UIO's reader and parsed by its own XML parser. It changes how every menu file
/// is read, so it is a row; on in `fixes` (with JIP, which UI mods need), off in vanilla. The row
/// sets a flag; `uio::install` (after JIP, in [`crate::Host::start_with`]) puts its seams in.
pub const UIO: Fix = Fix {
    name: "UI Organizer built in",
    env: "NV_UIO",
    addresses: &[],
    summary: "UI Organizer built in: UI mods' HUD and menu additions (their Data\\uio lists) are put into the menus, as with the UIO plugin",
    install: install_uio,
};

fn install_uio(e: &mut Engine) {
    uio::set_on(e, true);
}

/// JohnnyGuitar NVSE's editor-id restoration built in (`crates/johnnyguitar`), a flag the crate
/// reads at its install: every loaded form keeps the editor id its record gives it, so text
/// compiled while the game runs (the console, script runner files, `CompileScript`, lambdas from
/// text) finds `PlayerRef` or `Caps001` by name, as with JohnnyGuitar installed (VNV installs it).
/// Off (vanilla): the game's own few names, as without JohnnyGuitar.
pub const JG_EDITOR_IDS: Fix = Fix {
    name: "JohnnyGuitar's editor ids",
    env: "NV_JG_EDITOR_IDS",
    addresses: &[],
    summary: "JohnnyGuitar NVSE's editor ids built in: every form keeps its editor id, so the console, script runner files and scripts compiled from text find forms such as PlayerRef by name, as on a VNV setup",
    install: install_jg_editor_ids,
};

fn install_jg_editor_ids(e: &mut Engine) {
    johnnyguitar::set_on(e, true);
}

/// JohnnyGuitar NVSE answers "installed" (off in every preset, [`OFF_IN_EVERY_PRESET`], until mods that need
/// it are proven in the game): in xNVSE's list of plugins (version 5.28), its 375 command slots in the table
/// with the built commands named and answering, its version line at the start, the camera copy
/// `WorldToScreen` uses. Its editor ids come with it, as with the real plugin. The row sets a flag
/// `johnnyguitar::install` reads.
pub const JG_INSTALLED: Fix = Fix {
    name: "JohnnyGuitar NVSE built in (for testing)",
    env: "NV_JG_INSTALLED",
    addresses: &[],
    summary: "for testing, off in every preset: JohnnyGuitar NVSE answers \"installed\" to mods (ISControl and others that need it), with the commands built so far and its editor ids",
    install: install_jg_installed,
};

fn install_jg_installed(e: &mut Engine) {
    johnnyguitar::set_answers_installed(e, true);
}

/// ShowOff NVSE answers "installed" (off in every preset, [`OFF_IN_EVERY_PRESET`], until mods that
/// need it are proven in the game): in xNVSE's list of plugins (version 1.84), its 215 command slots
/// in the table with the built commands named and answering, its version line at the start. The
/// row sets a flag `showoff::install` reads.
pub const SHOWOFF_INSTALLED: Fix = Fix {
    name: "ShowOff NVSE built in (for testing)",
    env: "NV_SHOWOFF_INSTALLED",
    addresses: &[],
    summary: "for testing, off in every preset: ShowOff NVSE answers \"installed\" to mods that check for it, with the commands built so far",
    install: install_showoff_installed,
};

fn install_showoff_installed(e: &mut Engine) {
    showoff::set_answers_installed(e, true);
}

/// A row whose binding [`install`] makes itself, with the choice.
fn install_nothing(_: &mut Engine) {}

/// Rows that are off in every preset until the maintainer turns them on: only their own variable or `Fallout.ini`
/// line turns them on.
pub const OFF_IN_EVERY_PRESET: &[&str] = &[
    DRAW_THREAD.env,
    HAVOK_REF_COUNTS.env,
    GRID_STEPS.env,
    JG_INSTALLED.env,
    SHOWOFF_INSTALLED.env,
];

/// The rows that register nothing at an exe address: the menu limit paces the uncapped step;
/// the extender's rows set flags `crates/nvse` reads.
#[cfg(test)]
const NO_ADDRESS: &[&str] = &[
    crate::uncap::MENU_FIX.name,
    KEEP_COSAVE_PLUGINS.name,
    JIP_INSTALLED.name,
    JIP_COSAVE_FIXES.name,
    JIP_VANILLA_COMMANDS.name,
    JIP_GAME_PATCHES.name,
    JG_EDITOR_IDS.name,
    JG_INSTALLED.name,
    SHOWOFF_INSTALLED.name,
    UIO.name,
    SCRIPT_ERROR_GUARD.name,
    IMOD_EVENT_FORM_CHECK.name,
    INVENTORY_REFERENCE_CHECKS.name,
    SCRIPT_SIZE_CAPS.name,
    SCRIPT_NULL_GUARD.name,
    SCRIPT_CYCLE_GUARD.name,
    SCRIPT_UI_SORT_PATHS.name,
    SCRIPT_LIST_GUARD.name,
    XNVSE_EXTRACT_ARGS.name,
    SHADER_WARM.name,
    DEAD_LIGHTS.name,
    THREAD_HEAP.name,
    DRAW_THREAD.name,
    GRID_STEPS.name,
];

/// Menus' frames a second at most when nothing says otherwise (the maintainer, 2026-11-07).
pub const DEFAULT_MENU_FRAME_LIMIT: u32 = 120;

/// How the game's threads run in play when `NV_THREADS` names nothing ([`Choice::threads`]):
/// real, side by side on their own cores (`engine::real_threads`), since the evidence of
/// measure/real-threads (the maintainer's gate, 2026-11-08); `NV_THREADS=stepped` runs them one
/// at a time. A test never takes this: it runs stepped unless it names threads.
pub const PLAY_THREADS: &str = "real";

/// Whether the real Direct3D 9 calls run on a render thread of their own in play when
/// `NV_RENDER_THREAD` names nothing ([`Choice::render_thread`]): on, since the measurements of
/// measure/render-thread (town +14%, the crowded street +16%, the same calls in the same order;
/// #347); `NV_RENDER_THREAD=0` makes them on the game's threads, as the original does. A test never
/// takes this: it runs without the render thread unless it names it.
pub const PLAY_RENDER_THREAD: bool = true;

/// Whether the game's window has no frame and fills the screen in play when neither
/// `NV_BORDERLESS` nor `Fallout.ini`'s `bBorderless` says ([`Choice::borderless`]): on (the
/// maintainer, 2026-11-09: borderless is the default everywhere). The one source of that default:
/// `crates/host/data/game_ini.tsv`'s `bBorderless` row is held to it by a test
/// (`game_ini`'s), the generated sections are written from the table, and Play.exe reads the
/// table. Only a launcher's play run that is no test takes it ([`is_play_run`]): a scripted,
/// gated or measured run keeps the window as the game makes it, so it never covers the screen
/// of whoever works beside it and no recording or measurement changes when the play default
/// does.
pub const PLAY_BORDERLESS: bool = true;

/// Who draws the game in play when neither `NV_D3D9` nor `Fallout.ini`'s `sRenderer` says
/// ([`Choice::renderer`]): wgpu on Vulkan (the maintainer, 2026-11-11: "we are trying to focus solely
/// on wgpu and vulkan, as those brings the most improvements and compatability"). The one source of
/// that default, as [`PLAY_BORDERLESS`] is: `crates/host/data/game_ini.tsv`'s `sRenderer` row is held
/// to it by a test. Only a launcher's play run that is no test takes it ([`is_play_run`]).
pub const PLAY_RENDERER: Renderer = Renderer::Vulkan;

/// Whether the frame-rate counter (`d3d9_wgpu::frame_rate`, F11 in the game) shows from the start
/// when neither `NV_SHOW_FPS` nor `Fallout.ini`'s `bShowFrameRate` says ([`Choice::show_frame_rate`]):
/// off, in every preset. `crates/host/data/game_ini.tsv`'s `bShowFrameRate` row is held to it by a
/// test.
pub const PLAY_SHOW_FRAME_RATE: bool = false;

/// Whether the new lighting (ambient occlusion, port-added:
/// `d3d9_wgpu::scene_light`, Vulkan only) is on when neither `NV_AO` nor `Fallout.ini`'s
/// `bAmbientOcclusion` says ([`Choice::ambient_occlusion`]): off, in every preset (a new look, not
/// a fix). `crates/host/data/game_ini.tsv`'s `bAmbientOcclusion` row is held to it by a test.
pub const PLAY_AMBIENT_OCCLUSION: bool = false;

/// Whether the sun shadows (port-added: `d3d9_wgpu::sun_shadow`, Vulkan only) are on when neither
/// `NV_SUN_SHADOWS` nor `Fallout.ini`'s `bSunShadows` says ([`Choice::sun_shadows`]): off, in every
/// preset (a new look, not a fix). `crates/host/data/game_ini.tsv`'s `bSunShadows` row is held to it
/// by a test.
pub const PLAY_SUN_SHADOWS: bool = false;
/// How the world's still lit objects are drawn (port-added: `engine_core::draw_items`, kept records drawn as the
/// stream's items) when neither `NV_DRAW_ITEMS` nor `Fallout.ini`'s `sDrawItems` says ([`Choice::draw_items`]): as
/// the original draws them, in every preset, until the picture proof and the speed check pass.
/// `crates/host/data/game_ini.tsv`'s `sDrawItems` row is held to it by a test.
pub const PLAY_DRAW_ITEMS: engine_core::draw_items::Mode = engine_core::draw_items::Mode::Off;
/// Whether, with the sun shadows on, the sun light comes from the sun disc by day and the moon disc by
/// night (port-added: `engine_fallout_env`'s `sun::LightFromSky`) when neither `NV_SUN_LIGHT_FROM_SKY`
/// nor `Fallout.ini`'s `bSunLightFromSky` says ([`Choice::sun_light_from_sky`]): on, so the shadows,
/// the lit sides and the sky agree; it changes nothing while the sun shadows are off.
/// `crates/host/data/game_ini.tsv`'s `bSunLightFromSky` row is held to it by a test.
pub const PLAY_SUN_LIGHT_FROM_SKY: bool = true;
/// Whether, with the sun shadows on, characters (the player, NPCs, creatures, bodies: skinned
/// draws) cast into the sun shadows, the game's own projected actor shadows then left out so each
/// casts one shadow (port-added: `d3d9_wgpu::sun_shadow::enable_characters`), when neither
/// `NV_SUN_SHADOWS_CHARACTERS` nor `Fallout.ini`'s `bSunShadowsCharacters` says
/// ([`Choice::sun_shadow_characters`]): on; it changes nothing while the sun shadows are off.
/// `crates/host/data/game_ini.tsv`'s `bSunShadowsCharacters` row is held to it by a test.
pub const PLAY_SUN_SHADOW_CHARACTERS: bool = true;
/// How strong the new lighting's shade is when neither `NV_AO_STRENGTH` nor `Fallout.ini`'s
/// `fAmbientOcclusionStrength` says ([`Choice::ambient_occlusion_strength`]): the step's own
/// default (`d3d9_wgpu::scene_light::STRENGTH`). `crates/host/data/game_ini.tsv`'s
/// `fAmbientOcclusionStrength` row is held to it by a test.
pub const PLAY_AMBIENT_OCCLUSION_STRENGTH: f32 = d3d9_wgpu::scene_light::STRENGTH;
/// Whether Windows is told the game is not background work (`qos`: execution-speed throttling off,
/// timer requests honoured, for the process and each thread the port starts) when neither
/// `NV_NOT_BACKGROUND` nor `Fallout.ini`'s `[nv-rs Threads] bNotBackground` says
/// ([`Choice::not_background`]): on, in every run and every preset, the original-behaviour one too
/// (the maintainer, 2026-11-17: "on by default, no background slowdown"). A platform matter, not a
/// game fix: it changes nothing the game sees, only how Windows schedules the program when its
/// window is not the active one (measured 2026-11-17: a hidden run without it once ran about a
/// third slower, every part of the frame alike). `crates/host/data/game_ini.tsv`'s `bNotBackground`
/// row is held to it by a test.
pub const PLAY_NOT_BACKGROUND: bool = true;

/// Who draws the game ([`Choice::renderer`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Renderer {
    /// wgpu on Vulkan (`crates/d3d9-wgpu`): Direct3D 12 on a graphics card without a Vulkan
    /// driver, and the real Direct3D 9 on one with neither or when wgpu cannot make the game's
    /// device (`engine_platform::d3d9real`). `NV_D3D9=wgpu`.
    Vulkan,
    /// The real Direct3D 9, as the original draws (the fallback). `NV_D3D9=real`.
    D3d9,
}

impl Renderer {
    /// The renderer a word names (`vulkan`, `d3d9`), compared without case.
    pub(crate) fn parse(word: &str) -> Option<Renderer> {
        match word.trim().to_ascii_lowercase().as_str() {
            "vulkan" => Some(Renderer::Vulkan),
            "d3d9" => Some(Renderer::D3d9),
            _ => None,
        }
    }

    /// Its name in `Fallout.ini` and logs.
    pub fn name(self) -> &'static str {
        match self {
            Renderer::Vulkan => "vulkan",
            Renderer::D3d9 => "d3d9",
        }
    }
}

/// The player's one line: the fixes set, or the original's behaviour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    /// The default (the maintainer, 2026-11-02).
    Fixes,
    /// FalloutNV.exe 1.4.0.525's behaviour: nothing registered.
    Vanilla,
}

impl Preset {
    /// The preset a word names, compared without case.
    pub(crate) fn parse(word: &str) -> Option<Preset> {
        match word.trim().to_ascii_lowercase().as_str() {
            "fixes" => Some(Preset::Fixes),
            "vanilla" => Some(Preset::Vanilla),
            _ => None,
        }
    }

    /// Its name in settings and logs.
    pub fn name(self) -> &'static str {
        match self {
            Preset::Fixes => "fixes",
            Preset::Vanilla => "vanilla",
        }
    }
}

/// What this run does, bound before the first frame ([`install`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub preset: Preset,
    /// Frames a second at most, 0 for no limit. Only the uncapped step reads it: the original's
    /// own limit is its sleep, which vanilla keeps.
    pub frame_limit: u32,
    /// Frames a second at most in a menu, 0 for no limit of its own: read by the menu frame limit
    /// ([`crate::uncap::MENU_FIX`]), which rides on the uncapped step.
    pub menu_frame_limit: u32,
    /// Fixes one environment variable turned on or off, by [`Fix::env`].
    overrides: Vec<(&'static str, bool)>,
    /// How the game's threads run, in `NV_THREADS`'s words
    /// (`engine::thread_host::Scheme::from_name`): `NV_THREADS` when it names any; else
    /// `stepped` for a test (whatever pins vanilla pins this too, so a comparison, recording or
    /// measurement never changes when the play default does); else [`PLAY_THREADS`].
    pub threads: String,
    /// Whether the real Direct3D 9 calls run on a render thread of their own
    /// (`engine_platform::d3d9real::want_render_thread`): `NV_RENDER_THREAD=1` or `0` when set;
    /// else off for a test (as its threads are stepped); else [`PLAY_RENDER_THREAD`].
    pub render_thread: bool,
    /// Whether the game's window has no frame and fills the screen
    /// (`engine_platform::d3d9real::want_borderless`): `NV_BORDERLESS` when set (`1` on, else
    /// off); else, in a launcher's play run that is no test ([`is_play_run`]), `Fallout.ini`'s
    /// `[nv-rs Display] bBorderless`, and [`PLAY_BORDERLESS`] when the file doesn't say. `None`
    /// in every other run without the variable (a test, a script, a start no launcher made): the
    /// window is as the game makes it, whatever the play default is.
    pub borderless: Option<bool>,
    /// Who draws the game when `NV_D3D9` names no backend (`engine_platform::d3d9real::want_backend`;
    /// `NV_D3D9`, which every script sets, always wins there): in a launcher's play run that is no
    /// test ([`is_play_run`]), `Fallout.ini`'s `[nv-rs Display] sRenderer`, and [`PLAY_RENDERER`] when
    /// the file doesn't say. `None` in every other run: a test or script without `NV_D3D9` draws
    /// nothing, whatever the play default is.
    pub renderer: Option<Renderer>,
    /// Whether the frame-rate counter shows from the start (`d3d9_wgpu::frame_rate`; F11 in the
    /// game shows or hides it whatever this says): `NV_SHOW_FPS` when set (`1` on, else off);
    /// else, in a launcher's play run, `Fallout.ini`'s `[nv-rs Display] bShowFrameRate`; else
    /// [`PLAY_SHOW_FRAME_RATE`], off. Not part of any preset.
    pub show_frame_rate: bool,
    /// Whether the new lighting is on (ambient occlusion,
    /// `d3d9_wgpu::scene_light`, Vulkan only): `NV_AO` when set (`1` on, else off); else, in a
    /// launcher's play run, `Fallout.ini`'s `[nv-rs Display] bAmbientOcclusion`; else
    /// [`PLAY_AMBIENT_OCCLUSION`], off. Not part of any preset. On Vulkan the start: Shift+F11 in the
    /// game switches it and the sun shadows while playing (`d3d9_wgpu::scene_light::Parts`).
    pub ambient_occlusion: bool,
    /// Whether the sun shadows are on (`d3d9_wgpu::sun_shadow`, Vulkan only): `NV_SUN_SHADOWS` when
    /// set (`1` or `debug` on, else off: `1` puts the shadows in the game's own lighting, `debug`
    /// shows an engineers' overlay instead); else, in a launcher's play run, `Fallout.ini`'s `[nv-rs Display] bSunShadows`;
    /// else [`PLAY_SUN_SHADOWS`], off. Not part of any preset. On Vulkan the start: Shift+F11 in the
    /// game switches them and the ambient occlusion while playing.
    pub sun_shadows: bool,
    /// Whether the sun light comes from the sky's discs (`engine_fallout_env` `sun::LightFromSky`)
    /// while the sun shadows are on: `NV_SUN_LIGHT_FROM_SKY` when set (`1` on, else off); else, in a
    /// launcher's play run, `Fallout.ini`'s `[nv-rs Display] bSunLightFromSky`; else
    /// [`PLAY_SUN_LIGHT_FROM_SKY`], on. Used only with [`Choice::sun_shadows`] ([`Choice::light_from_sky`]).
    /// Not part of any preset.
    pub sun_light_from_sky: bool,
    /// Whether characters cast into the sun shadows (the game's own actor shadows then left out):
    /// `NV_SUN_SHADOWS_CHARACTERS` when set (`1` on, else off); else, in a launcher's play run,
    /// `Fallout.ini`'s `[nv-rs Display] bSunShadowsCharacters`; else
    /// [`PLAY_SUN_SHADOW_CHARACTERS`], on. Used only with [`Choice::sun_shadows`]. Not part of any
    /// preset.
    pub sun_shadow_characters: bool,
    /// How the world's still lit objects are drawn (`engine_core::draw_items`): `NV_DRAW_ITEMS` when set (`1`,
    /// `check`, else off); else, in a launcher's play run, `Fallout.ini`'s `[nv-rs Display] sDrawItems`; else
    /// [`PLAY_DRAW_ITEMS`], as the original. Not part of any preset.
    pub draw_items: engine_core::draw_items::Mode,
    /// How strong its shade is, from 0.1 (faint) to 1 (all of it): `NV_AO_STRENGTH` when it is a
    /// number; else, in a launcher's play run, `Fallout.ini`'s `[nv-rs Display]
    /// fAmbientOcclusionStrength`; else [`PLAY_AMBIENT_OCCLUSION_STRENGTH`]. Clamped to that range
    /// (`d3d9_wgpu::scene_light::clamp_strength`). Not part of any preset.
    pub ambient_occlusion_strength: f32,
    /// Whether Windows is told the game is not background work (`qos::apply_at_start`):
    /// `NV_NOT_BACKGROUND` when set (`1` on, else off); else, in a launcher's play run,
    /// `Fallout.ini`'s `[nv-rs Threads] bNotBackground`; else [`PLAY_NOT_BACKGROUND`], on. Not part
    /// of any preset: vanilla keeps it too.
    pub not_background: bool,
    /// Who decided [`Choice::not_background`] (for its start-up line): `None` the default, else the
    /// variable or the file's key.
    pub not_background_by: Option<&'static str>,
    /// Whether `NV_DRAW_THREAD` is `poison` (the environment only: the drawing thread with the packet's POISON check,
    /// for stepped threads; `crate::draw_thread::install` decides the draw family's capture mode from it).
    pub draw_poison: bool,
    /// Whether `NV_DRAW_THREAD_CHECK=1` names the drawing thread's own check work (the environment only, a test's
    /// variable): only then is the drawing-thread row not refused as "not working yet" (`crate::draw_thread::refusal`).
    pub draw_check: bool,
    /// The one log line naming `Fallout.ini` values that could not be used
    /// ([`crate::game_ini::Keys::bad_line`]): the default stood for each.
    pub ini_note: Option<String>,
}

impl Choice {
    /// Whether a game starts with the sun light from the sky's discs: the sun shadows on from the
    /// start and [`Choice::sun_light_from_sky`] (on by default). It does not decide the install
    /// (tests read it): on wgpu the light is installed with the key on whatever the start
    /// (`crate::light_from_sky_wanted`) and turns only while the sun shadows draw, as the player
    /// switches them; anywhere else the game's light is the exe's.
    pub fn light_from_sky(&self) -> bool {
        self.sun_shadows && self.sun_light_from_sky
    }

    /// The original's behaviour, whatever the environment and the settings file say: what
    /// [`crate::Host::start`] runs (stepped threads, no render thread too).
    pub fn vanilla() -> Choice {
        Choice {
            preset: Preset::Vanilla,
            frame_limit: 0,
            menu_frame_limit: DEFAULT_MENU_FRAME_LIMIT,
            overrides: Vec::new(),
            threads: "stepped".to_string(),
            render_thread: false,
            borderless: None,
            renderer: None,
            show_frame_rate: PLAY_SHOW_FRAME_RATE,
            ambient_occlusion: PLAY_AMBIENT_OCCLUSION,
            sun_shadows: PLAY_SUN_SHADOWS,
            sun_light_from_sky: PLAY_SUN_LIGHT_FROM_SKY,
            sun_shadow_characters: PLAY_SUN_SHADOW_CHARACTERS,
            draw_items: PLAY_DRAW_ITEMS,
            ambient_occlusion_strength: PLAY_AMBIENT_OCCLUSION_STRENGTH,
            not_background: PLAY_NOT_BACKGROUND,
            not_background_by: None,
            ini_note: None,
            draw_poison: false,
            draw_check: false,
        }
    }

    /// The choice from the run's `Fallout.ini` ([`crate::game_ini::path`], its `[nv-rs ...]`
    /// sections), the settings file ([`settings_file`], the fallback until it is migrated) and the
    /// environment, which wins: `NV_PRESET=vanilla|fixes`, `NV_FRAME_LIMIT=n`,
    /// `NV_MENU_FRAME_LIMIT=n`, `NV_THREADS`, `NV_RENDER_THREAD`, `NV_BORDERLESS` and each
    /// [`Fix::env`]. A settings file or variable it can't read stops the start with a message, so
    /// a misspelt pin never runs the wrong game; a `Fallout.ini` value it can't use leaves the
    /// default and is named in one log line ([`Choice::ini_note`]). Only a launcher's play run
    /// reads `Fallout.ini` ([`is_play_run`]).
    pub fn read() -> Result<Choice, String> {
        Choice::read_with(false)
    }

    /// [`Choice::read`] for a run its command line marks as a test (`command_line_test`: the
    /// viewer's `--movement-missing` and `--movement-probe`, which record or go on past
    /// untranslated functions on the main thread's engine only) or not. A marked run never reads
    /// `Fallout.ini`'s keys, and its threads run stepped unless `NV_THREADS` names them
    /// ([`Choice::pin_test_threads`]).
    pub fn read_with(command_line_test: bool) -> Result<Choice, String> {
        let env = |name: &str| std::env::var(name).ok();
        let game_ini = if command_line_test {
            None
        } else {
            crate::game_ini::path()
        };
        let mut choice = Choice::load(
            settings_file().as_deref(),
            game_ini.as_deref(),
            env,
            command_line_test,
        )?;
        if command_line_test {
            choice.pin_test_threads(env);
        }
        Ok(choice)
    }

    /// [`Choice::read`] on a given settings file (none: no file) and environment, with no
    /// `Fallout.ini`.
    pub fn from_file(
        file: Option<&Path>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Choice, String> {
        Choice::load(file, None, env, false)
    }

    /// [`Choice::read`] on a given settings file, `Fallout.ini` (none: no file) and environment.
    pub fn from_files(
        file: Option<&Path>,
        game_ini: Option<&Path>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Choice, String> {
        Choice::load(file, game_ini, env, false)
    }

    /// The files' texts, then [`Choice::build`]. A settings file that exists and can't be read
    /// stops the start, since its `Preset=vanilla` would be lost; an explicit `NV_PRESET` makes
    /// the file moot, so then it doesn't matter. A `Fallout.ini` that can't be read is passed
    /// over, as the game passes over a missing key.
    fn load(
        file: Option<&Path>,
        game_ini: Option<&Path>,
        env: impl Fn(&str) -> Option<String>,
        command_line_test: bool,
    ) -> Result<Choice, String> {
        let ini = game_ini
            .and_then(|p| std::fs::read(p).ok())
            .map(|bytes| decode_settings(&bytes));
        let text = match file.map(|p| (p, std::fs::read(p))) {
            None => None,
            Some((_, Ok(bytes))) => Some(decode_settings(&bytes)),
            Some((_, Err(e))) if e.kind() == std::io::ErrorKind::NotFound => None,
            Some((_, Err(_))) if env("NV_PRESET").is_some() => None,
            Some((path, Err(e))) => {
                return Err(format!(
                    "Can't read the settings file {}: {e}. Fix it or remove it (its Preset line \
                     would be lost), or set NV_PRESET.",
                    path.display()
                ))
            }
        };
        Choice::build(text.as_deref(), ini.as_deref(), env, command_line_test)
    }

    /// [`Choice::read`] on given settings text and environment, with no `Fallout.ini`.
    pub fn from_parts(
        settings: Option<&str>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Choice, String> {
        Choice::build(settings, None, env, false)
    }

    /// [`Choice::read`] on given settings text, `Fallout.ini` text and environment.
    pub fn from_texts(
        settings: Option<&str>,
        game_ini: Option<&str>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Choice, String> {
        Choice::build(settings, game_ini, env, false)
    }

    /// The choice. Lowest to highest: the built-in default, the preset, `Fallout.ini`'s
    /// `[nv-rs ...]` keys, then the environment. settings.ini, the fallback until it is migrated,
    /// sits under `Fallout.ini`: a line of it that `Fallout.ini` or the environment overrides
    /// isn't even read. `Fallout.ini` counts only in a launcher's play run ([`is_play_run`]) that
    /// is no test, by its variables or by its command line (`command_line_test`).
    fn build(
        settings: Option<&str>,
        game_ini: Option<&str>,
        env: impl Fn(&str) -> Option<String>,
        command_line_test: bool,
    ) -> Result<Choice, String> {
        let mut overrides = Vec::new();
        for fix in FIXES {
            match env(fix.env).as_deref().map(str::trim) {
                None => {}
                Some("1") => overrides.push((fix.env, true)),
                // The drawing thread with the packet's POISON check: a spelling of the variable only, for checks.
                Some("poison") if fix.env == DRAW_THREAD.env => overrides.push((fix.env, true)),
                Some("0") => overrides.push((fix.env, false)),
                Some(other) => return Err(format!("{}={other}: use 0 or 1", fix.env)),
            }
        }
        // A part of the crash and leak fixes has a variable of its own, a fix's in all but name.
        for part in crate::crash_fixes::PARTS {
            match env(part.env).as_deref().map(str::trim) {
                None => {}
                Some("1") => overrides.push((part.env, true)),
                Some("0") => overrides.push((part.env, false)),
                Some(other) => return Err(format!("{}={other}: use 0 or 1", part.env)),
            }
        }
        // A recording, a scripted run, a measurement or a single fix's switch is a test: with no
        // NV_PRESET of its own it runs on vanilla, so a script that was never told about the preset
        // still measures the original. Only a plain start (or the launcher, whose NV_SAVE_OUT is a
        // real player's) gets the fixes. A test runs the game's threads stepped the same way,
        // unless its NV_THREADS names them, and without the render thread unless its
        // NV_RENDER_THREAD names it.
        let test = TEST_VARIABLES.iter().any(|name| env(name).is_some()) || !overrides.is_empty();
        // Only a launcher's play run reads the player's `[nv-rs ...]` keys: every scripted, gated
        // or measured run has pinned defaults and the environment only, so a player's file can
        // never change its result (measure/ini/DESIGN.md).
        let play = is_play_run(&env) && !test && !command_line_test;
        let ini = match game_ini {
            Some(text) if play => crate::game_ini::Keys::read(text),
            _ => crate::game_ini::Keys::default(),
        };
        let mut choice = Choice {
            preset: Preset::Fixes,
            frame_limit: 0,
            menu_frame_limit: DEFAULT_MENU_FRAME_LIMIT,
            overrides: Vec::new(),
            threads: PLAY_THREADS.to_string(),
            render_thread: PLAY_RENDER_THREAD,
            // The same run takes play's borderless window, with or without a file; any other
            // keeps the window it has (`None`), so a play default never reaches it.
            borderless: ini.borderless.or(play.then_some(PLAY_BORDERLESS)),
            // The same: play's renderer, the file's choice over it; none for any other run.
            renderer: ini.renderer.or(play.then_some(PLAY_RENDERER)),
            show_frame_rate: ini.show_frame_rate.unwrap_or(PLAY_SHOW_FRAME_RATE),
            ambient_occlusion: ini.ambient_occlusion.unwrap_or(PLAY_AMBIENT_OCCLUSION),
            sun_shadows: ini.sun_shadows.unwrap_or(PLAY_SUN_SHADOWS),
            sun_light_from_sky: ini.sun_light_from_sky.unwrap_or(PLAY_SUN_LIGHT_FROM_SKY),
            sun_shadow_characters: ini
                .sun_shadow_characters
                .unwrap_or(PLAY_SUN_SHADOW_CHARACTERS),
            draw_items: ini.draw_items.unwrap_or(PLAY_DRAW_ITEMS),
            ambient_occlusion_strength: ini.ambient_occlusion_strength.map_or(
                PLAY_AMBIENT_OCCLUSION_STRENGTH,
                d3d9_wgpu::scene_light::clamp_strength,
            ),
            not_background: ini.not_background.unwrap_or(PLAY_NOT_BACKGROUND),
            not_background_by: ini
                .not_background
                .map(|_| "Fallout.ini's [nv-rs Threads] bNotBackground"),
            ini_note: ini.bad_line(),
            draw_poison: env(DRAW_THREAD.env).as_deref().map(str::trim) == Some("poison"),
            draw_check: env(DRAW_THREAD_CHECK).as_deref().map(str::trim) == Some("1"),
        };
        for line in settings.unwrap_or("").lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if key.starts_with(['#', ';']) {
                continue;
            }
            // The environment and Fallout.ini win, so a line they override isn't even read (a
            // test's pin beats a settings file above the program, whatever that holds).
            if key.eq_ignore_ascii_case("Preset") {
                if env("NV_PRESET").is_none() && ini.preset.is_none() {
                    choice.preset = parse_preset(value, "settings.ini's Preset")?;
                }
            } else if key.eq_ignore_ascii_case("FrameLimit") {
                if env("NV_FRAME_LIMIT").is_some() || ini.frame_limit.is_some() {
                    continue;
                }
                choice.frame_limit = parse_limit(value, "settings.ini's FrameLimit")?;
            } else if key.eq_ignore_ascii_case("MenuFrameLimit") {
                // An empty line is the default, as the launcher reads it.
                if env("NV_MENU_FRAME_LIMIT").is_some()
                    || ini.menu_frame_limit.is_some()
                    || value.trim().is_empty()
                {
                    continue;
                }
                choice.menu_frame_limit = parse_limit(value, "settings.ini's MenuFrameLimit")?;
            }
        }
        if let Some(preset) = ini.preset {
            choice.preset = preset;
        }
        if let Some(limit) = ini.frame_limit {
            choice.frame_limit = limit;
        }
        if let Some(limit) = ini.menu_frame_limit {
            choice.menu_frame_limit = limit;
        }
        if let Some(stepped) = ini.stepped_threads {
            choice.threads = if stepped { "stepped" } else { PLAY_THREADS }.to_string();
        }
        if let Some(on) = ini.render_thread {
            choice.render_thread = on;
        }
        if let Some(value) = env("NV_FRAME_LIMIT") {
            choice.frame_limit = parse_limit(&value, "NV_FRAME_LIMIT")?;
        }
        if let Some(value) = env("NV_MENU_FRAME_LIMIT") {
            choice.menu_frame_limit = parse_limit(&value, "NV_MENU_FRAME_LIMIT")?;
        }
        // A fix's variable first, so it wins over the file's line for the same fix (`is_on`
        // takes the first); a fix neither names follows the preset.
        choice.overrides = overrides;
        choice.overrides.extend(ini.fixes);
        if let Some(value) = env("NV_BORDERLESS").filter(|v| !v.trim().is_empty()) {
            choice.borderless = Some(value.trim() == "1");
        }
        if let Some(value) = env("NV_SHOW_FPS").filter(|v| !v.trim().is_empty()) {
            choice.show_frame_rate = value.trim() == "1";
        }
        if let Some(value) = env("NV_AO").filter(|v| !v.trim().is_empty()) {
            choice.ambient_occlusion = value.trim() == "1";
        }
        if let Some(value) = env("NV_SUN_SHADOWS").filter(|v| !v.trim().is_empty()) {
            choice.sun_shadows = matches!(value.trim(), "1" | "debug");
        }
        if let Some(value) = env("NV_SUN_LIGHT_FROM_SKY").filter(|v| !v.trim().is_empty()) {
            choice.sun_light_from_sky = value.trim() == "1";
        }
        if let Some(value) = env("NV_SUN_SHADOWS_CHARACTERS").filter(|v| !v.trim().is_empty()) {
            choice.sun_shadow_characters = value.trim() == "1";
        }
        if let Some(value) = env("NV_DRAW_ITEMS").filter(|v| !v.trim().is_empty()) {
            choice.draw_items = engine_core::draw_items::parse(Some(&value));
        }
        // A number, clamped; anything else leaves the strength as it is.
        if let Some(value) = env("NV_AO_STRENGTH")
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite())
        {
            choice.ambient_occlusion_strength = d3d9_wgpu::scene_light::clamp_strength(value);
        }
        if let Some(value) = env("NV_NOT_BACKGROUND").filter(|v| !v.trim().is_empty()) {
            choice.not_background = value.trim() == "1";
            choice.not_background_by = Some("NV_NOT_BACKGROUND");
        }
        if test {
            choice.preset = Preset::Vanilla;
            choice.threads = "stepped".to_string();
            choice.render_thread = false;
        }
        if let Some(value) = env("NV_PRESET") {
            choice.preset = parse_preset(&value, "NV_PRESET")?;
        }
        if let Some(value) = env("NV_THREADS").filter(|v| !v.trim().is_empty()) {
            choice.threads = value;
        }
        match env("NV_RENDER_THREAD").as_deref().map(str::trim) {
            None | Some("") => {}
            Some("1") => choice.render_thread = true,
            Some("0") => choice.render_thread = false,
            Some(other) => return Err(format!("NV_RENDER_THREAD={other}: use 0 or 1")),
        }
        Ok(choice)
    }

    /// A run its command line marks as a test (the viewer's `--movement-missing` and
    /// `--movement-probe`, which record or go on past untranslated functions on the main
    /// thread's engine only): its threads run stepped, as a test's do, unless `NV_THREADS` (in
    /// `env`) names them.
    pub fn pin_test_threads(&mut self, env: impl Fn(&str) -> Option<String>) {
        if env("NV_THREADS").map_or(true, |v| v.trim().is_empty()) {
            self.threads = "stepped".to_string();
        }
    }

    /// The menu frame limit the uncapped step gets: `None` when [`crate::uncap::MENU_FIX`] is off.
    pub fn bound_menu_frame_limit(&self) -> Option<u32> {
        self.is_on(&crate::uncap::MENU_FIX)
            .then_some(self.menu_frame_limit)
    }

    /// Whether this fix runs: its environment variable if set, else its `Fallout.ini` line
    /// (`[nv-rs Fixes]`, not commented out), else the preset.
    pub fn is_on(&self, fix: &Fix) -> bool {
        self.overrides
            .iter()
            .find(|(env, _)| *env == fix.env)
            .map_or(
                self.preset == Preset::Fixes && !OFF_IN_EVERY_PRESET.contains(&fix.env),
                |(_, on)| *on,
            )
    }

    /// Whether this part of the crash and leak fixes runs: its own variable if set, else its
    /// `Fallout.ini` line, else what the family row does ([`Choice::is_on`]).
    pub fn is_part_on(&self, part: &crate::crash_fixes::Part) -> bool {
        self.overrides
            .iter()
            .find(|(env, _)| *env == part.env)
            .map_or(self.is_on(&crate::crash_fixes::FIX), |(_, on)| *on)
    }

    /// The crash and leak fixes in the start-up line: the row with the parts it runs without, or
    /// the parts on alone with the row off.
    fn describe_crash_fixes(&self) -> Option<String> {
        let parts = crate::crash_fixes::PARTS;
        let row = crate::crash_fixes::FIX.name;
        if self.is_on(&crate::crash_fixes::FIX) {
            let without: Vec<&str> = parts
                .iter()
                .filter(|p| !self.is_part_on(p))
                .map(|p| p.name)
                .collect();
            Some(if without.is_empty() {
                row.to_string()
            } else {
                format!("{row} (without {})", without.join(", "))
            })
        } else {
            let on: Vec<&str> = parts
                .iter()
                .filter(|p| self.is_part_on(p))
                .map(|p| p.name)
                .collect();
            (!on.is_empty()).then(|| format!("{row}: only {}", on.join(", ")))
        }
    }

    /// The start-up line: what this run is, so a log (and an F12 report) says which game it
    /// measured: the preset, the fixes on, the limits and the threads asked for ([`Choice::threads`];
    /// the host's own `threads:` line says how they ran).
    pub fn describe(&self) -> String {
        let draw_refused = crate::draw_thread::refusal(self)
            .map(|why| format!("{} (refused: {why})", DRAW_THREAD.name));
        let crash_fixes = self.describe_crash_fixes();
        let on: Vec<&str> = FIXES
            .iter()
            .filter_map(|f| match (&draw_refused, f.env) {
                (_, env) if env == crate::crash_fixes::FIX.env => crash_fixes.as_deref(),
                _ if !self.is_on(f) => None,
                (Some(refused), env) if env == DRAW_THREAD.env => Some(refused.as_str()),
                _ => Some(f.name),
            })
            .collect();
        let uncapped = on.contains(&crate::uncap::FIX.name);
        let menu = match self.bound_menu_frame_limit() {
            Some(0) if uncapped => ", menus no limit of their own".to_string(),
            Some(n) if uncapped => format!(", menu limit {n}"),
            _ => String::new(),
        };
        let limit = if self.frame_limit == 0 || !uncapped {
            menu
        } else {
            format!("{menu}, frame limit {}", self.frame_limit)
        };
        format!(
            "Preset {}: {}{limit}; threads {}",
            self.preset.name(),
            if on.is_empty() {
                "no fix on".to_string()
            } else {
                on.join(", ")
            },
            self.threads.trim()
        )
    }
}

/// Environment variables that mean a test, a measurement or a scripted run: the host's input
/// scripts, recordings, probes and logs. Without an `NV_PRESET` they run vanilla. (`NV_SAVE_OUT`,
/// which the preview launcher sets for real play, and `NV_SOUND`, `NV_THREADS` and the like, which
/// are run settings, are not here.)
const TEST_VARIABLES: &[&str] = &[
    "NV_TRACE_LIST",
    "NV_MOVE_KEYS",
    "NV_MOVE_MOUSE",
    "NV_MOVE_REAL_INPUT",
    "NV_MOVE_TRACE",
    "NV_MOVE_PROBE",
    "NV_MOVE_TSV",
    "NV_MOVE_WATCH",
    "NV_MOVE_CALL_PROFILE",
    "NV_MOVE_CALL_BUDGET",
    "NV_MOVE_BUDGET_FROM",
    "NV_SOUND_RECORD",
    "NV_REPEATABLE",
    "NV_SHOT",
    "NV_FRAME_LOG",
    "NV_LOCK_STATS",
    "NV_STAGE_TIME",
    "NV_REAL_DUMP",
    "NV_PHYS_BLEND_LOG",
    "NV_BENCH_CALLS",
    "NV_BENCH_CALL_COUNTS",
    "NV_PROFILE",
    "NV_WATCH",
    "NV_WORD_CHECK",
    "NV_SKIN_CHECK",
    "NV_QUEUE_CHECK",
    "NV_FACE_CHECK",
    "NV_SPEECH_CHECK",
    "NV_LIGHT_CHECK",
    "NV_HKMEM_CHECK",
    "NV_HEAD_CHECK",
    "NV_BLOCK_CHECK",
    "NV_CENSUS",
    "NV_TOUCH",
    "NV_PROFILE_THREAD_CALLS",
    "NV_AUDIO_CHECK",
    "NV_PASS_CHECK",
    "NV_TOPIC_INDEX_CHECK",
    "NV_NVSE_EVENT_LOG",
    "NV_NATIVE_DRAW_CHECK",
    "NV_NATIVE_DRAW_STATS",
    DRAW_THREAD_CHECK,
];

/// `NV_DRAW_THREAD_CHECK=1`: the drawing thread's own check work, the only run that may turn the drawing-thread row on
/// while its first posted frame still stops the run (`crate::draw_thread::refusal`). A test's variable.
pub const DRAW_THREAD_CHECK: &str = "NV_DRAW_THREAD_CHECK";

/// Whether a launcher started this run for play: `NV_SETTINGS` set (Play.exe, and the play
/// folder's Play.cmd through apply-settings.sh). No scripted, gated or measured run sets it
/// (`NV_SAVE_OUT` is not a sign: scripts that make saves set it too). Only such a run reads
/// `Fallout.ini`'s `[nv-rs ...]` keys and takes play's borderless window ([`PLAY_BORDERLESS`]),
/// and then only when it is no test ([`TEST_VARIABLES`], a fix's own variable, a test's command
/// line).
pub fn is_play_run(env: impl Fn(&str) -> Option<String>) -> bool {
    env("NV_SETTINGS").is_some()
}

/// A start-up line when a launcher's play run ([`is_play_run`]) runs as a test because the
/// environment names a test's variable ([`TEST_VARIABLES`]) or a fix's own: `Fallout.ini`'s
/// `[nv-rs ...]` keys are then not read, and play's defaults are not taken. What the run got
/// instead is read from `choice`, the run's own choice: the variables a launcher may pass on
/// (`NV_PRESET`, `NV_THREADS`, `NV_RENDER_THREAD`, `NV_BORDERLESS`: Play.exe does, for a test)
/// still decide, and the game's own `bFull Screen=1` still gives the borderless window
/// (`crate::full_screen`). A fix's variable is set for play by its `[nv-rs Fixes]` line instead; a
/// test's variable has no line and is unset for play. `None` for any other run, and for a run only
/// its command line marks as a test (the viewer's `--movement-missing` and `--movement-probe`),
/// which is no play. (2026-11-16: `NV_UIO=1` handed over from the play folder's settings.ini did
/// this, and the framed window, sized in scaled pixels, spilled onto the next monitor.)
pub fn play_run_taken_as_test(
    choice: &Choice,
    env: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    if !is_play_run(&env) {
        return None;
    }
    let tests: Vec<&str> = TEST_VARIABLES
        .iter()
        .copied()
        .filter(|name| env(name).is_some())
        .collect();
    let fixes: Vec<&str> = FIXES
        .iter()
        .map(|f| f.env)
        .chain(crate::crash_fixes::PARTS.iter().map(|p| p.env))
        .filter(|name| env(name).is_some())
        .collect();
    if tests.is_empty() && fixes.is_empty() {
        return None;
    }
    let names: Vec<&str> = tests.iter().chain(&fixes).copied().collect();
    let window = match choice.borderless {
        Some(true) => "the borderless window",
        Some(false) => {
            "the window as the game makes it (NV_BORDERLESS=0; borderless still if the game asks for full screen)"
        }
        None => {
            "the window as the game makes it (borderless only if the game asks for full screen)"
        }
    };
    // `NV_REPEATABLE` steps the threads whatever `NV_THREADS` says (`Host::start_with`).
    let threads = if tests.contains(&"NV_REPEATABLE") {
        "stepped (NV_REPEATABLE)"
    } else {
        choice.threads.trim()
    };
    let mut note = format!(
        "A launcher's play run that runs as a test because of {}: Fallout.ini's [nv-rs ...] keys are not read. \
         This run: preset {}, threads {threads}, render thread {}, {window}.",
        names.join(", "),
        choice.preset.name(),
        if choice.render_thread { "on" } else { "off" },
    );
    if !fixes.is_empty() {
        let rows = crate::game_ini::rows();
        let lines: Vec<String> = fixes
            .iter()
            .map(|name| {
                let on = env(name).as_deref().map(str::trim) != Some("0");
                match rows.iter().find(|r| r.switch == *name) {
                    Some(row) => format!("{}={}", row.key, u8::from(on)),
                    None => format!("{name}'s line"),
                }
            })
            .collect();
        note.push_str(&format!(
            " For play, set {} in Fallout.ini's [nv-rs Fixes] instead of the variable.",
            lines.join(", ")
        ));
    }
    if !tests.is_empty() {
        note.push_str(&format!(" For play, unset {}.", tests.join(", ")));
    }
    Some(note)
}

/// The settings file's text: a UTF-8 byte order mark is dropped and UTF-16 (what PowerShell 5.1's
/// `>` writes) is decoded; anything else is read as UTF-8, bad bytes replaced.
fn decode_settings(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], big: bool| {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| {
                if big {
                    u16::from_be_bytes([c[0], c[1]])
                } else {
                    u16::from_le_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => utf16(rest, false),
        [0xfe, 0xff, rest @ ..] => utf16(rest, true),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn parse_preset(value: &str, source: &str) -> Result<Preset, String> {
    Preset::parse(value).ok_or_else(|| format!("{source}={}: use fixes or vanilla", value.trim()))
}

fn parse_limit(value: &str, source: &str) -> Result<u32, String> {
    value.trim().parse().map_err(|_| {
        format!(
            "{source}={}: use a number of frames a second, 0 for no limit",
            value.trim()
        )
    })
}

/// Registers each fix of the choice over its translation: run after every registration and
/// before the game's first frame (EXTENDER-HOOKS R1). Each exe address has one implementation
/// for the whole run.
pub fn install(e: &mut Engine, choice: &Choice) {
    crate::uncap::set_frame_limit(choice.frame_limit);
    crate::uncap::set_menu_frame_limit(choice.bound_menu_frame_limit());
    // The crash and leak fixes install part by part, each by its own switch.
    for fix in FIXES
        .iter()
        .filter(|f| choice.is_on(f) && f.env != crate::crash_fixes::FIX.env)
    {
        (fix.install)(e);
    }
    crate::crash_fixes::install(e, choice);
    install_loader_walk_limit(e, std::env::var("NV_LOADER_WALK_MS").ok().as_deref());
    if choice.is_on(&DRAW_THREAD) {
        crate::draw_thread::install(e, choice);
    }
    // Two rows replace `TESWorldSpace::Load` (00583560), each over the translation: with both on,
    // one function does both, or the later row's would drop the cell offsets' tables.
    if choice.is_on(&crate::cell_offsets::FIX) && choice.is_on(&crate::patch_data::STRIP_LOD_WATER)
    {
        e.register(
            crate::patch_data::WORLD_SPACE_LOAD,
            crate::patch_data::strip_load_with_cell_offsets,
        );
    }
}

/// `NV_LOADER_WALK_MS=n` (a measuring switch, off unless set, in every preset, vanilla included):
/// the model loader's walk over its queued references, run every frame inside the IO manager's
/// budget (the exe starts its clock before the walk), gives up after `n` ms in play instead of the
/// exe's 5 ([`fn_00448cc0_limited`]), whatever the IO manager's count says (there is no give-back
/// to the exe's 5 ms while the count reads 0). Set, it wins over the loads-in-small-steps row's
/// 1 ms. Unset, 0 or not a number: nothing registered.
///
/// [`fn_00448cc0_limited`]: engine::units::fallout_shared::modelloader_p3::fn_00448cc0_limited
pub fn install_loader_walk_limit(e: &mut Engine, value: Option<&str>) -> Option<u32> {
    use engine::units::fallout_shared::modelloader_p3::{fn_00448cc0_limited, LOADER_WALK_MS};
    let ms = value?.trim().parse::<u32>().ok().filter(|&ms| ms > 0)?;
    LOADER_WALK_MS.store(ms, std::sync::atomic::Ordering::Relaxed);
    let (at, f) = engine::entry!(0x0044_8cc0, fn_00448cc0_limited(Ptr) -> bool);
    e.register(at, f);
    eprintln!("NV_LOADER_WALK_MS: the model loader's walk gives up after {ms} ms a frame in play");
    Some(ms)
}

/// The settings file: `NV_SETTINGS` when set; else `settings.ini` beside the program or in the
/// folder above it (a package has `app\nv-viewer.exe` under the folder with `Play.cmd`). The same
/// file the launcher's Settings screen writes (and older previews' Settings.cmd wrote).
pub fn settings_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("NV_SETTINGS") {
        return Some(PathBuf::from(path));
    }
    let exe = std::env::current_exe().ok()?;
    let beside = exe.parent()?;
    candidates(beside).into_iter().find(|p| p.is_file())
}

fn candidates(beside: &Path) -> Vec<PathBuf> {
    let mut paths = vec![beside.join("settings.ini")];
    if let Some(above) = beside.parent() {
        paths.push(above.join("settings.ini"));
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_env(_: &str) -> Option<String> {
        None
    }

    /// The load-steps row is on in the fixes preset, off in vanilla, and sees a player's own
    /// post-process budget line.
    #[test]
    fn load_steps_is_a_fixes_row_and_reads_the_player_s_budget_line() {
        assert!(Choice::from_parts(None, no_env).unwrap().is_on(&LOAD_STEPS));
        assert!(!Choice::vanilla().is_on(&LOAD_STEPS));
        assert!(ini_sets_post_process_budget(
            "[BackgroundLoad]\niPostProcessMilliseconds=3\n"
        ));
        assert!(!ini_sets_post_process_budget(
            "[BackgroundLoad]\niPostProcessMillisecondsLoadingQueuedPriority=4\n"
        ));
        assert!(!ini_sets_post_process_budget(
            "[General]\niPostProcessMilliseconds=3\n"
        ));
        assert_eq!(LOAD_STEPS_MS, 1);
    }

    fn env_of(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_string())
        }
    }

    /// Two rows replacing the same exe address would each drop the other's change when both are
    /// on: the only address two rows share is `TESWorldSpace::Load`, which `install` gives one
    /// function doing both (`patch_data::strip_load_with_cell_offsets`). A new shared address
    /// needs the same.
    #[test]
    fn rows_share_an_address_only_where_install_joins_them() {
        let mut seen = std::collections::HashMap::new();
        let mut shared = Vec::new();
        for fix in FIXES {
            for &address in fix.addresses {
                if let Some(other) = seen.insert(address, fix.name) {
                    shared.push((address, other, fix.name));
                }
            }
        }
        assert_eq!(
            shared,
            vec![(
                crate::patch_data::WORLD_SPACE_LOAD,
                crate::cell_offsets::FIX.name,
                crate::patch_data::STRIP_LOD_WATER.name
            )]
        );
    }

    #[test]
    fn nothing_set_is_the_fixes_preset() {
        let choice = Choice::from_parts(None, no_env).unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
        assert_eq!(choice.frame_limit, 0);
        assert!(FIXES
            .iter()
            .all(|f| choice.is_on(f) != OFF_IN_EVERY_PRESET.contains(&f.env)));
    }

    #[test]
    fn the_settings_file_picks_vanilla_and_the_environment_wins() {
        let text = "# written by the launcher\nBorderless=1\nPreset=Vanilla\nFrameLimit=120\n";
        let choice = Choice::from_parts(Some(text), no_env).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        assert_eq!(choice.frame_limit, 120);
        assert!(FIXES.iter().all(|f| !choice.is_on(f)));

        let choice = Choice::from_parts(Some(text), env_of(&[("NV_PRESET", "fixes")])).unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
        let choice = Choice::from_parts(
            Some("Preset=fixes"),
            env_of(&[("NV_PRESET", "vanilla"), ("NV_FRAME_LIMIT", "60")]),
        )
        .unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        assert_eq!(choice.frame_limit, 60);
    }

    /// `#` and `;` lines don't count, and neither does anything else the settings file holds.
    #[test]
    fn comments_and_other_keys_are_left_alone() {
        let text = "#Preset=vanilla\n; Preset = vanilla\nVSync=Off\nResolution=2560x1440\n";
        let choice = Choice::from_parts(Some(text), no_env).unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
    }

    /// A pin that can't be read must not run the wrong game.
    #[test]
    fn a_misspelt_setting_stops_the_start() {
        assert!(Choice::from_parts(None, env_of(&[("NV_PRESET", "vanila")])).is_err());
        assert!(Choice::from_parts(Some("Preset=none"), no_env).is_err());
        assert!(Choice::from_parts(Some("FrameLimit=fast"), no_env).is_err());
        assert!(Choice::from_parts(None, env_of(&[("NV_FRAME_LIMIT", "-1")])).is_err());
        assert!(Choice::from_parts(None, env_of(&[("NV_UNCAP", "yes")])).is_err());
    }

    /// The speed gates run the old `NV_UNCAP=1` on vanilla: only that fix, whatever else.
    #[test]
    fn one_fix_can_be_switched_alone() {
        let choice =
            Choice::from_parts(None, env_of(&[("NV_PRESET", "vanilla"), ("NV_UNCAP", "1")]))
                .unwrap();
        assert!(choice.is_on(&crate::uncap::FIX));
        assert!(!choice.is_on(&crate::uncap::PHYSICS_FIX));
        let choice = Choice::from_parts(None, env_of(&[("NV_UNCAP", "1")])).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        assert!(choice.is_on(&crate::uncap::FIX));
        assert!(!choice.is_on(&crate::uncap::PHYSICS_FIX));
        let choice =
            Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes"), ("NV_UNCAP", "0")])).unwrap();
        assert!(!choice.is_on(&crate::uncap::FIX));
        assert!(choice.is_on(&crate::uncap::PHYSICS_FIX));
    }

    /// The drawing thread is off in both presets; its variable turns it on (`poison` too, the variable's own
    /// spelling for checks); the Fallout.ini line takes 0 or 1 only.
    #[test]
    fn the_drawing_thread_is_off_in_every_preset() {
        let presets: [&'static [(&str, &str)]; 2] =
            [&[("NV_PRESET", "fixes")], &[("NV_PRESET", "vanilla")]];
        for preset in presets {
            let choice = Choice::from_parts(None, env_of(preset)).unwrap();
            assert!(!choice.is_on(&DRAW_THREAD), "{preset:?}");
        }
        assert!(!Choice::from_parts(None, no_env)
            .unwrap()
            .is_on(&DRAW_THREAD));
        let ons: [&'static [(&str, &str)]; 2] =
            [&[("NV_DRAW_THREAD", "1")], &[("NV_DRAW_THREAD", "poison")]];
        for on in ons {
            let choice = Choice::from_parts(None, env_of(on)).unwrap();
            assert!(choice.is_on(&DRAW_THREAD), "{on:?}");
        }
        let off = Choice::from_parts(None, env_of(&[("NV_DRAW_THREAD", "0")])).unwrap();
        assert!(!off.is_on(&DRAW_THREAD));
        assert!(Choice::from_parts(None, env_of(&[("NV_DRAW_THREAD", "on")])).is_err());
        assert!(Choice::from_parts(None, env_of(&[("NV_UNCAP", "poison")])).is_err());
        let line = with_ini(None, "[nv-rs Fixes]\nbWorldDrawThread=1\n", &[]);
        assert!(line.is_on(&DRAW_THREAD));
        let poison = with_ini(None, "[nv-rs Fixes]\nbWorldDrawThread=poison\n", &[]);
        assert!(!poison.is_on(&DRAW_THREAD), "the line takes 0 or 1");
        assert!(poison.ini_note.is_some());
    }

    /// With the drawing thread's own check named (`NV_DRAW_THREAD_CHECK=1`), it needs the render thread with real
    /// threads; stepped threads are its check form.
    #[test]
    fn the_drawing_thread_needs_the_render_thread_with_real_threads() {
        let with = |pairs: &'static [(&'static str, &'static str)]| {
            Choice::from_parts(None, env_of(pairs)).unwrap()
        };
        let real_no_render = with(&[
            ("NV_DRAW_THREAD", "1"),
            ("NV_DRAW_THREAD_CHECK", "1"),
            ("NV_THREADS", "real"),
            ("NV_RENDER_THREAD", "0"),
        ]);
        assert_eq!(
            crate::draw_thread::refusal(&real_no_render),
            Some("it needs the render thread with real threads (bRenderThread=1)")
        );
        assert!(
            real_no_render.describe().contains("(refused: "),
            "{}",
            real_no_render.describe()
        );
        let real_render = with(&[
            ("NV_DRAW_THREAD", "1"),
            ("NV_DRAW_THREAD_CHECK", "1"),
            ("NV_THREADS", "real"),
            ("NV_RENDER_THREAD", "1"),
        ]);
        assert_eq!(crate::draw_thread::refusal(&real_render), None);
        let stepped = with(&[("NV_DRAW_THREAD", "1"), ("NV_DRAW_THREAD_CHECK", "1")]);
        assert_eq!(stepped.threads, "stepped");
        assert_eq!(crate::draw_thread::refusal(&stepped), None);
    }

    /// While its first posted frame stops the run, the row is refused in play and in any run that does not name the
    /// drawing thread's own check (`NV_DRAW_THREAD_CHECK=1`): a `Fallout.ini` `bWorldDrawThread=1`, the variable alone,
    /// `poison`, real threads with the render thread. So the world is drawn on main as before.
    #[test]
    fn the_drawing_thread_is_refused_until_its_first_post_works() {
        use crate::draw_thread::{refusal, NOT_WORKING_YET};
        let play = with_ini(None, "[nv-rs Fixes]\nbWorldDrawThread=1\n", &[]);
        assert!(play.is_on(&DRAW_THREAD));
        assert!(!play.draw_check);
        assert_eq!(refusal(&play), Some(NOT_WORKING_YET));
        assert!(
            play.describe().contains("(refused: "),
            "{}",
            play.describe()
        );
        for pairs in [
            &[("NV_DRAW_THREAD", "1")][..],
            &[("NV_DRAW_THREAD", "poison")],
            &[
                ("NV_DRAW_THREAD", "1"),
                ("NV_THREADS", "real"),
                ("NV_RENDER_THREAD", "1"),
            ],
            &[("NV_DRAW_THREAD", "1"), ("NV_DRAW_THREAD_CHECK", "0")],
        ] {
            let choice = Choice::from_parts(None, env_of(pairs)).unwrap();
            assert_eq!(refusal(&choice), Some(NOT_WORKING_YET), "{pairs:?}");
        }
        // The check variable is a test's: a play run that names it runs as a test.
        assert!(TEST_VARIABLES.contains(&DRAW_THREAD_CHECK));
    }

    /// A script that records and was never told about the preset still measures the original; to
    /// record the fixes it says so.
    #[test]
    fn a_recording_pins_vanilla_unless_it_names_a_preset() {
        let choice =
            Choice::from_parts(Some("Preset=fixes"), env_of(&[("NV_TRACE_LIST", "x")])).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        let choice = Choice::from_parts(
            None,
            env_of(&[("NV_TRACE_LIST", "x"), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
    }

    /// Scripted input and measurement variables make a test; the preview launcher's save folder
    /// doesn't.
    #[test]
    fn scripted_and_measured_runs_pin_vanilla() {
        for name in TEST_VARIABLES {
            let pairs: &'static [(&str, &str)] = Box::leak(Box::new([(*name, "x")]));
            let choice = Choice::from_parts(Some("Preset=fixes"), env_of(pairs)).unwrap();
            assert_eq!(choice.preset, Preset::Vanilla, "{name}");
            let both: &'static [(&str, &str)] =
                Box::leak(Box::new([(*name, "x"), ("NV_PRESET", "fixes")]));
            let choice = Choice::from_parts(None, env_of(both)).unwrap();
            assert_eq!(choice.preset, Preset::Fixes, "{name}");
        }
        for name in [
            "NV_MOVE_KEYS",
            "NV_MOVE_MOUSE",
            "NV_SOUND_RECORD",
            "NV_SHOT",
        ] {
            assert!(TEST_VARIABLES.contains(&name), "{name}");
        }
        let choice = Choice::from_parts(None, env_of(&[("NV_SAVE_OUT", "x")])).unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
    }

    /// A test runs the game's threads stepped unless its `NV_THREADS` names them, so no comparison,
    /// recording or measurement changes when the play default does; naming a preset doesn't
    /// unpin them. A plain start (and the launcher's) gets the play default.
    /// A run the viewer's command line marks as a test (`--movement-missing`, `--movement-probe`)
    /// runs stepped threads, unless `NV_THREADS` names them.
    #[test]
    fn a_test_by_its_command_line_pins_stepped_threads() {
        let mut choice = Choice::from_parts(None, no_env).unwrap();
        assert_eq!(choice.threads, PLAY_THREADS);
        choice.pin_test_threads(no_env);
        assert_eq!(choice.threads, "stepped");
        let named = env_of(&[("NV_THREADS", "real")]);
        let mut choice = Choice::from_parts(None, &named).unwrap();
        choice.pin_test_threads(&named);
        assert_eq!(choice.threads, "real");
    }

    #[test]
    fn scripted_and_measured_runs_pin_stepped_threads() {
        for name in TEST_VARIABLES {
            let pairs: &'static [(&str, &str)] = Box::leak(Box::new([(*name, "x")]));
            let choice = Choice::from_parts(None, env_of(pairs)).unwrap();
            assert_eq!(choice.threads, "stepped", "{name}");
            let fixes: &'static [(&str, &str)] =
                Box::leak(Box::new([(*name, "x"), ("NV_PRESET", "fixes")]));
            let choice = Choice::from_parts(None, env_of(fixes)).unwrap();
            assert_eq!(choice.threads, "stepped", "{name}");
            let real: &'static [(&str, &str)] =
                Box::leak(Box::new([(*name, "x"), ("NV_THREADS", "real")]));
            let choice = Choice::from_parts(None, env_of(real)).unwrap();
            assert_eq!(choice.threads, "real", "{name}");
        }
        let one_fix = Choice::from_parts(None, env_of(&[("NV_UNCAP", "1")])).unwrap();
        assert_eq!(one_fix.threads, "stepped");
        let plain = Choice::from_parts(Some("Preset=fixes"), no_env).unwrap();
        assert_eq!(plain.threads, PLAY_THREADS);
        let launcher = Choice::from_parts(
            None,
            env_of(&[("NV_SAVE_OUT", "x"), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert_eq!(launcher.threads, PLAY_THREADS);
        let empty = Choice::from_parts(None, env_of(&[("NV_THREADS", " ")])).unwrap();
        assert_eq!(empty.threads, PLAY_THREADS);
        assert_eq!(Choice::vanilla().threads, "stepped");
        for words in [PLAY_THREADS, "stepped"] {
            assert!(engine::thread_host::Scheme::from_name(Some(words)).is_ok());
        }
    }

    /// The render thread is play's default; settings.ini's `NV_RENDER_THREAD=0` line (which the
    /// launcher hands over as the variable) turns it off. A test runs without it unless its
    /// `NV_RENDER_THREAD` names it, so no comparison, recording or measurement changes when the
    /// play default does; naming a preset doesn't turn it on.
    #[test]
    fn the_render_thread_is_plays_and_a_test_names_it() {
        let plain = Choice::from_parts(Some("Preset=fixes"), no_env).unwrap();
        assert_eq!(plain.render_thread, PLAY_RENDER_THREAD);
        let vanilla = Choice::from_parts(Some("Preset=vanilla"), no_env).unwrap();
        assert_eq!(vanilla.render_thread, PLAY_RENDER_THREAD);
        let launcher = Choice::from_parts(
            None,
            env_of(&[("NV_SAVE_OUT", "x"), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert_eq!(launcher.render_thread, PLAY_RENDER_THREAD);
        let off = Choice::from_parts(None, env_of(&[("NV_RENDER_THREAD", "0")])).unwrap();
        assert!(!off.render_thread);
        assert_eq!(off.preset, Preset::Fixes, "a run setting, not a test");
        let on = Choice::from_parts(None, env_of(&[("NV_RENDER_THREAD", " 1 ")])).unwrap();
        assert!(on.render_thread);
        let empty = Choice::from_parts(None, env_of(&[("NV_RENDER_THREAD", "")])).unwrap();
        assert_eq!(empty.render_thread, PLAY_RENDER_THREAD);
        let wrong = Choice::from_parts(None, env_of(&[("NV_RENDER_THREAD", "yes")]));
        assert!(wrong.unwrap_err().contains("NV_RENDER_THREAD=yes"));
        for name in TEST_VARIABLES {
            let pairs: &'static [(&str, &str)] = Box::leak(Box::new([(*name, "x")]));
            let choice = Choice::from_parts(None, env_of(pairs)).unwrap();
            assert!(!choice.render_thread, "{name}");
            let fixes: &'static [(&str, &str)] =
                Box::leak(Box::new([(*name, "x"), ("NV_PRESET", "fixes")]));
            let choice = Choice::from_parts(None, env_of(fixes)).unwrap();
            assert!(!choice.render_thread, "{name}");
            let named: &'static [(&str, &str)] =
                Box::leak(Box::new([(*name, "x"), ("NV_RENDER_THREAD", "1")]));
            let choice = Choice::from_parts(None, env_of(named)).unwrap();
            assert!(choice.render_thread, "{name}");
        }
        let one_fix = Choice::from_parts(None, env_of(&[("NV_UNCAP", "1")])).unwrap();
        assert!(!one_fix.render_thread);
        assert!(!Choice::vanilla().render_thread);
    }

    #[test]
    fn a_byte_order_mark_or_utf16_doesnt_hide_the_preset() {
        let text = "Borderless=1\r\nPreset=vanilla\r\n";
        let mut bom = vec![0xef, 0xbb, 0xbf];
        bom.extend_from_slice(text.as_bytes());
        let mut utf16le = vec![0xff, 0xfe];
        utf16le.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        let mut utf16be = vec![0xfe, 0xff];
        utf16be.extend(text.encode_utf16().flat_map(u16::to_be_bytes));
        for bytes in [text.as_bytes().to_vec(), bom, utf16le, utf16be] {
            let decoded = decode_settings(&bytes);
            let choice = Choice::from_parts(Some(&decoded), no_env).unwrap();
            assert_eq!(choice.preset, Preset::Vanilla, "{bytes:02x?}");
        }
        // The very first line, where a mark would hide its key.
        let mut bom = vec![0xef, 0xbb, 0xbf];
        bom.extend_from_slice(b"Preset=vanilla\n");
        let choice = Choice::from_parts(Some(&decode_settings(&bom)), no_env).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
    }

    #[test]
    fn a_settings_file_that_cant_be_read_stops_the_start() {
        let dir = std::env::temp_dir().join(format!("nv-fixes-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A folder where the file should be: it exists, and reading it fails.
        let err = Choice::from_file(Some(&dir), no_env).unwrap_err();
        assert!(err.contains("settings file"), "{err}");
        // An explicit preset makes the file moot.
        let choice = Choice::from_file(Some(&dir), env_of(&[("NV_PRESET", "vanilla")])).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        // No such file: the defaults. A real one is read, UTF-16 included.
        let missing = dir.join("missing.ini");
        assert_eq!(
            Choice::from_file(Some(&missing), no_env).unwrap().preset,
            Preset::Fixes
        );
        let file = dir.join("settings.ini");
        let mut bytes = vec![0xff, 0xfe];
        bytes.extend(
            "Preset=vanilla\r\n"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        std::fs::write(&file, bytes).unwrap();
        assert_eq!(
            Choice::from_file(Some(&file), no_env).unwrap().preset,
            Preset::Vanilla
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A test sets NV_PRESET and gets that, whatever a settings file in a folder above the program
    /// says, even one that doesn't parse.
    #[test]
    fn an_explicit_preset_beats_a_settings_file() {
        let choice = Choice::from_parts(
            Some("Preset=banana\nFrameLimit=fast\n"),
            env_of(&[("NV_PRESET", "vanilla"), ("NV_FRAME_LIMIT", "90")]),
        )
        .unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        assert_eq!(choice.frame_limit, 90);
        let choice =
            Choice::from_parts(Some("Preset=vanilla"), env_of(&[("NV_PRESET", "fixes")])).unwrap();
        assert_eq!(choice.preset, Preset::Fixes);
    }

    /// Menus at 120 unless the file or the environment says otherwise; its own switch turns it off,
    /// and vanilla binds nothing.
    #[test]
    fn the_menu_frame_limit_and_its_switch() {
        let limit = |text: Option<&str>, pairs: &'static [(&'static str, &'static str)]| {
            Choice::from_parts(text, env_of(pairs))
                .unwrap()
                .bound_menu_frame_limit()
        };
        assert_eq!(limit(None, &[]), Some(DEFAULT_MENU_FRAME_LIMIT));
        assert_eq!(limit(Some("MenuFrameLimit=60\n"), &[]), Some(60));
        assert_eq!(limit(Some("menuframelimit = 0\n"), &[]), Some(0));
        assert_eq!(limit(Some("MenuFrameLimit=\n"), &[]), Some(120));
        assert_eq!(
            limit(Some("MenuFrameLimit=60\n"), &[("NV_MENU_FRAME_LIMIT", "0")]),
            Some(0)
        );
        assert_eq!(
            limit(
                Some("MenuFrameLimit=fast\n"),
                &[("NV_MENU_FRAME_LIMIT", "90")]
            ),
            Some(90)
        );
        assert!(Choice::from_parts(Some("MenuFrameLimit=fast\n"), no_env).is_err());
        assert!(Choice::from_parts(None, env_of(&[("NV_MENU_FRAME_LIMIT", "-1")])).is_err());
        // Vanilla and the row's own switch: nothing bound, and the uncapped step stays.
        assert_eq!(Choice::vanilla().bound_menu_frame_limit(), None);
        assert_eq!(
            limit(Some("Preset=vanilla\nMenuFrameLimit=60\n"), &[]),
            None
        );
        let choice = Choice::from_parts(
            None,
            env_of(&[("NV_PRESET", "fixes"), ("NV_MENU_CAP", "0")]),
        )
        .unwrap();
        assert_eq!(choice.bound_menu_frame_limit(), None);
        assert!(choice.is_on(&crate::uncap::FIX));
        assert!(!choice.describe().contains("menu"), "{}", choice.describe());
        // The start-up line says it, and says nothing when the uncapped step is off.
        let line = Choice::from_parts(None, no_env).unwrap().describe();
        assert!(
            line.ends_with(&format!(", menu limit 120; threads {PLAY_THREADS}")),
            "{line}"
        );
        let line = Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes"), ("NV_UNCAP", "0")]))
            .unwrap()
            .describe();
        assert!(!line.contains("menu limit"), "{line}");
    }

    /// The fixes preset turns the dragged-body row on; vanilla and its own switch leave it off.
    #[test]
    fn the_grab_row_follows_the_preset_and_its_switch() {
        let fixes = Choice::from_parts(None, no_env).unwrap();
        assert!(fixes.is_on(&crate::uncap::GRAB_FIX));
        assert!(!Choice::vanilla().is_on(&crate::uncap::GRAB_FIX));
        let off = Choice::from_parts(
            None,
            env_of(&[("NV_PRESET", "fixes"), ("NV_GRAB_PUSH", "0")]),
        )
        .unwrap();
        assert!(!off.is_on(&crate::uncap::GRAB_FIX));
        assert!(off.is_on(&crate::uncap::FIX));
    }

    #[test]
    fn vanilla_and_a_log_line() {
        assert_eq!(
            Choice::vanilla().describe(),
            "Preset vanilla: no fix on; threads stepped"
        );
        assert!(FIXES.iter().all(|f| !Choice::vanilla().is_on(f)));
        let choice = Choice::from_parts(Some("FrameLimit=90"), no_env).unwrap();
        let line = choice.describe();
        assert!(line.starts_with("Preset fixes: "), "{line}");
        assert!(
            line.ends_with(&format!(", frame limit 90; threads {PLAY_THREADS}")),
            "{line}"
        );
    }

    /// The row `xnvse.extract_args` sets the flag `crates/nvse` reads (off until it runs).
    #[test]
    fn the_extract_args_row_turns_on_xnvses_reader_for_game_lines() {
        let mut e = Engine::new();
        assert!(!nvse::args::game_inline(&mut e));
        (XNVSE_EXTRACT_ARGS.install)(&mut e);
        assert!(nvse::args::game_inline(&mut e));
    }

    /// EXTENDER-HOOKS R2 and docs/ENGINE_CRATE.md, "Typed code": what a fix overrides is listed, so
    /// typed code keeps calling it by address.
    #[test]
    fn every_fix_address_is_listed_as_overridable() {
        let table = include_str!("../../engine-core/data/overridable.tsv");
        for fix in FIXES {
            assert!(
                !fix.addresses.is_empty() || NO_ADDRESS.contains(&fix.name),
                "{}",
                fix.name
            );
            for address in fix.addresses {
                let hex = format!("{address:08x}\t");
                assert!(
                    table.lines().any(|line| line.starts_with(&hex)),
                    "{} registers at {address:08x}, which overridable.tsv doesn't list",
                    fix.name
                );
            }
        }
    }

    /// Vanilla binds nothing and the original's sleep stays; the fixes preset's step doesn't sleep.
    #[test]
    fn the_timer_step_in_both_modes() {
        use engine::units::bscore::bstimer::BSTimer;
        const SLEEP: u32 = 0x00fd_f104;
        let run = |choice: &Choice| {
            let mut e = Engine::new();
            e.map(0x0101_2060, 8);
            e.map(0x0101_6978, 8);
            e.mem.set_u64(0x0101_6978, 0.001f64.to_bits());
            e.map(0x011a_c3a0, 4);
            e.mem.set_f32(0x011a_c3a0, 1.0);
            let slept = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let log = slept.clone();
            e.register_double(SLEEP, move |e, a| {
                log.borrow_mut().push(a[0]);
                e.advance_clock_us(u64::from(a[0]) * 1000);
                Ret::default()
            });
            install(&mut e, choice);
            let timer = e.new_object::<BSTimer>();
            e.clock_ms = 1000;
            e.set(timer, BSTimer::iLastTime, 1000);
            e.advance_clock_us(4000);
            e.call(0x00aa_4ee0, &[timer.addr(), e.clock_ms]);
            let delta = e.get(timer, BSTimer::fDelta);
            let slept = slept.borrow().clone();
            (slept, delta)
        };
        assert_eq!(run(&Choice::vanilla()), (vec![6], 0.01));
        let fixes = Choice::from_parts(None, no_env).unwrap();
        // The first step answers as the original (10 ms); no real sleep, a pass for the other threads.
        assert_eq!(run(&fixes), (vec![0], 0.01));
    }

    const PLAYER_INI: &str = "[General]\nsLanguage=ENGLISH\n\
        [nv-rs General]\nsPreset=vanilla\n\
        [nv-rs Display]\nbBorderless=1\niFrameLimit=90\niMenuFrameLimit=60\n\
        [nv-rs Threads]\nbSteppedThreads=1\nbRenderThread=0\n";

    /// A launcher's play run (its `NV_SETTINGS`) with these variables too.
    fn with_ini(
        settings: Option<&str>,
        ini: &str,
        pairs: &'static [(&'static str, &'static str)],
    ) -> Choice {
        let env = env_of(pairs);
        let play = move |name: &str| {
            (name == "NV_SETTINGS")
                .then(|| "x".to_string())
                .or(env(name))
        };
        Choice::from_texts(settings, Some(ini), play).unwrap()
    }

    /// Only a launcher's play run reads the file: a run with only a run setting, a preset, the
    /// renderer or a save folder (a script making saves) named, or one its command line marks as
    /// a test, never does.
    #[test]
    fn only_a_launchers_play_run_reads_fallout_ini() {
        let reads = |pairs: &'static [(&'static str, &'static str)], command_line_test: bool| {
            Choice::build(None, Some(PLAYER_INI), env_of(pairs), command_line_test)
                .unwrap()
                .borderless
                == Some(true)
        };
        assert!(!reads(&[("NV_SAVE_OUT", "x")], false));
        assert!(reads(&[("NV_SETTINGS", "x")], false));
        assert!(reads(&[("NV_SETTINGS", "x"), ("NV_SAVE_OUT", "x")], false));
        assert!(reads(
            &[("NV_SETTINGS", "x"), ("NV_PRESET", "fixes")],
            false
        ));
        assert!(!reads(&[], false));
        assert!(!reads(&[("NV_PRESET", "fixes")], false));
        assert!(!reads(&[("NV_FRAME_LIMIT", "60")], false));
        assert!(!reads(&[("NV_THREADS", "real")], false));
        assert!(!reads(&[("NV_RENDER_THREAD", "1")], false));
        assert!(!reads(&[("NV_D3D9", "real"), ("NV_SOUND", "out")], false));
        // The viewer's --movement-missing and --movement-probe, even in a play run.
        assert!(!reads(&[("NV_SETTINGS", "x")], true));
        let marked = Choice::build(
            None,
            Some(PLAYER_INI),
            env_of(&[("NV_SETTINGS", "x")]),
            true,
        )
        .unwrap();
        assert_eq!(marked, Choice::from_parts(None, no_env).unwrap());
        assert!(is_play_run(env_of(&[("NV_SETTINGS", "")])));
        assert!(!is_play_run(env_of(&[("NV_SAVE_OUT", "x")])));
        assert!(!is_play_run(env_of(&[("NV_D3D9", "real")])));
    }

    /// A launcher's play run that a test's or a fix's variable makes a test says so at start-up
    /// (2026-11-16: `NV_UIO=1` from the play folder took play's preset, threads and borderless
    /// window away, and that line would have named it), saying what this run got, from its own
    /// choice: Play.exe passes the file's choices on as variables for a test, and those still
    /// decide. A fix's variable is pointed at its `[nv-rs Fixes]` line, a test's at being unset.
    /// The line is there exactly when the run did not read `Fallout.ini` (`PLAYER_INI`'s frame
    /// limit 90 not taken), for every fix's and every test's variable. A play run without one,
    /// and any run no launcher started, says nothing.
    #[test]
    fn a_play_run_made_a_test_says_so() {
        let run = |pairs: &'static [(&'static str, &'static str)]| {
            let choice = Choice::from_texts(None, Some(PLAYER_INI), env_of(pairs)).unwrap();
            (play_run_taken_as_test(&choice, env_of(pairs)), choice)
        };
        let note = |pairs: &'static [(&'static str, &'static str)]| run(pairs).0;
        // Tonight's run: the play folder's script, NV_UIO=1 and nothing else.
        let uio = note(&[("NV_SETTINGS", "x"), ("NV_UIO", "1")]).unwrap();
        assert_eq!(
            uio,
            "A launcher's play run that runs as a test because of NV_UIO: Fallout.ini's [nv-rs ...] keys are not read. \
             This run: preset vanilla, threads stepped, render thread off, the window as the game makes it \
             (borderless only if the game asks for full screen). For play, set bUIO=1 in Fallout.ini's \
             [nv-rs Fixes] instead of the variable."
        );
        // Play.exe's test run: the file's choices passed on as variables decide, and the line says so.
        let passed = note(&[
            ("NV_SETTINGS", "x"),
            ("NV_UIO", "1"),
            ("NV_BORDERLESS", "1"),
            ("NV_THREADS", "real"),
            ("NV_RENDER_THREAD", "1"),
            ("NV_PRESET", "fixes"),
        ])
        .unwrap();
        assert!(
            passed.contains(
                "This run: preset fixes, threads real, render thread on, the borderless window."
            ),
            "{passed}"
        );
        assert!(!passed.contains("stepped") && !passed.contains("as the game makes it"));
        let off = note(&[
            ("NV_SETTINGS", "x"),
            ("NV_UIO", "1"),
            ("NV_BORDERLESS", "0"),
        ])
        .unwrap();
        assert!(
            off.contains(
                "the window as the game makes it (NV_BORDERLESS=0; borderless still if the game asks for full screen)."
            ),
            "{off}"
        );
        // NV_REPEATABLE steps the threads whatever NV_THREADS says, and the line says so.
        let repeatable = note(&[
            ("NV_SETTINGS", "x"),
            ("NV_REPEATABLE", "600"),
            ("NV_THREADS", "real"),
        ])
        .unwrap();
        assert!(
            repeatable.contains("threads stepped (NV_REPEATABLE), render thread"),
            "{repeatable}"
        );
        // A test's variable is unset for play; a fix's line takes the variable's value.
        let two = note(&[("NV_SETTINGS", "x"), ("NV_PROFILE", "x"), ("NV_UNCAP", "0")]).unwrap();
        assert!(two.contains("because of NV_PROFILE, NV_UNCAP:"), "{two}");
        assert!(
            two.contains("set bUncap=0 in Fallout.ini's [nv-rs Fixes]"),
            "{two}"
        );
        assert!(two.ends_with(" For play, unset NV_PROFILE."), "{two}");
        let test_only = note(&[("NV_SETTINGS", "x"), ("NV_PROFILE", "x")]).unwrap();
        assert!(!test_only.contains("[nv-rs Fixes]"), "{test_only}");
        // Every fix's and test's variable: the line exactly when Fallout.ini went unread.
        for name in FIXES
            .iter()
            .map(|f| f.env)
            .chain(TEST_VARIABLES.iter().copied())
        {
            let pairs: &'static [(&str, &str)] =
                Box::leak(vec![("NV_SETTINGS", "x"), (name, "1")].into_boxed_slice());
            let (line, choice) = run(pairs);
            assert!(line.is_some(), "{name}");
            assert_eq!(line.is_some(), choice.frame_limit != 90, "{name}");
            if FIXES.iter().any(|f| f.env == name) {
                assert!(line.unwrap().contains("[nv-rs Fixes]"), "{name}");
            }
        }
        let (line, choice) = run(&[("NV_SETTINGS", "x")]);
        assert_eq!((line, choice.frame_limit), (None, 90));
        assert_eq!(note(&[("NV_SETTINGS", "x")]), None);
        assert_eq!(
            note(&[
                ("NV_SETTINGS", "x"),
                ("NV_SAVE_OUT", "x"),
                ("NV_D3D9", "wgpu")
            ]),
            None
        );
        assert_eq!(note(&[("NV_UIO", "1")]), None);
        assert_eq!(note(&[]), None);
    }

    /// Play.exe takes the player options' variables out in play and passes the file's choices on
    /// in a test (`switches` in crates/game-profile/src/game_ini.rs, which Play.exe uses). It takes the six names from this
    /// crate's table itself; what makes a test it keeps as a list, which must be this one. (A
    /// fix's own variable makes a test too: Play.exe reads those from the table.)
    #[test]
    fn the_launcher_knows_what_makes_a_test() {
        let launcher = include_str!("../../game-profile/src/game_ini.rs");
        let list = launcher
            .split("pub const TEST_SWITCHES")
            .nth(1)
            .and_then(|rest| rest.split("];").next())
            .expect("TEST_SWITCHES in game-profile's game_ini.rs");
        let mut names: Vec<&str> = list
            .split('"')
            .skip(1)
            .step_by(2)
            .filter(|w| w.starts_with("NV_"))
            .collect();
        let mut host: Vec<&str> = TEST_VARIABLES.to_vec();
        names.sort_unstable();
        host.sort_unstable();
        assert_eq!(names, host);
    }

    /// Fallout.ini's keys over the built-in defaults; nothing in the file is the defaults.
    #[test]
    fn fallout_ini_sets_the_player_options() {
        let choice = with_ini(None, PLAYER_INI, &[]);
        assert_eq!(choice.preset, Preset::Vanilla);
        assert_eq!(choice.borderless, Some(true));
        assert_eq!(choice.frame_limit, 90);
        assert_eq!(choice.menu_frame_limit, 60);
        assert_eq!(choice.threads, "stepped");
        assert!(!choice.render_thread);
        assert_eq!(choice.ini_note, None);
        // No key of ours: the defaults, which for a play run include the borderless window.
        let plain = with_ini(None, "[General]\nbUseThreadedAI=1\n", &[]);
        assert_eq!(plain.borderless, Some(PLAY_BORDERLESS));
        assert_eq!(plain.renderer, Some(PLAY_RENDERER));
        assert_eq!(
            Choice {
                borderless: None,
                renderer: None,
                ..plain
            },
            Choice::from_parts(None, no_env).unwrap()
        );
        let real = with_ini(None, "[nv-rs Threads]\nbSteppedThreads=0\n", &[]);
        assert_eq!(real.threads, PLAY_THREADS);
    }

    /// The frame-rate counter is off from the start in every run and preset unless asked for:
    /// `bShowFrameRate=1` in a launcher's play run, or `NV_SHOW_FPS=1` anywhere, which wins.
    #[test]
    fn the_frame_rate_counter_is_off_unless_asked_for() {
        assert!(!Choice::vanilla().show_frame_rate);
        for preset in ["fixes", "vanilla"] {
            let file = format!("[nv-rs General]\nsPreset={preset}\n");
            assert!(!with_ini(None, &file, &[]).show_frame_rate, "{preset}");
        }
        assert!(!Choice::from_parts(None, no_env).unwrap().show_frame_rate);
        let on = "[nv-rs Display]\nbShowFrameRate=1\n";
        assert!(with_ini(None, on, &[]).show_frame_rate);
        assert!(!with_ini(None, "[nv-rs Display]\nbShowFrameRate=0\n", &[]).show_frame_rate);
        let bad = with_ini(None, "[nv-rs Display]\nbShowFrameRate=yes\n", &[]);
        assert!(!bad.show_frame_rate);
        assert!(bad.ini_note.unwrap().ends_with("bShowFrameRate=yes"));
        // A test never reads the file; the variable decides there and over the file.
        assert!(!with_ini(None, on, &[("NV_SHOT", "x")]).show_frame_rate);
        assert!(!with_ini(None, on, &[("NV_SHOW_FPS", "0")]).show_frame_rate);
        let asked = Choice::from_parts(None, env_of(&[("NV_SHOW_FPS", "1")])).unwrap();
        assert!(asked.show_frame_rate);
    }

    /// The world is drawn as the original draws it in every run and preset unless asked for: `sDrawItems=1` (or
    /// `check`) in a launcher's play run, or `NV_DRAW_ITEMS` anywhere, which wins; another word can't be used.
    #[test]
    fn the_kept_records_are_off_unless_asked_for() {
        use engine_core::draw_items::Mode;
        assert_eq!(Choice::vanilla().draw_items, Mode::Off);
        for preset in ["fixes", "vanilla"] {
            let file = format!("[nv-rs General]\nsPreset={preset}\n");
            assert_eq!(with_ini(None, &file, &[]).draw_items, Mode::Off, "{preset}");
        }
        assert_eq!(
            Choice::from_parts(None, no_env).unwrap().draw_items,
            Mode::Off
        );
        let on = "[nv-rs Display]\nsDrawItems=1\n";
        assert_eq!(with_ini(None, on, &[]).draw_items, Mode::On);
        let check = "[nv-rs Display]\nsDrawItems=check\n";
        assert_eq!(with_ini(None, check, &[]).draw_items, Mode::Check);
        let bad = with_ini(None, "[nv-rs Display]\nsDrawItems=yes\n", &[]);
        assert_eq!(bad.draw_items, Mode::Off);
        assert!(bad.ini_note.unwrap().ends_with("sDrawItems=yes"));
        assert_eq!(
            with_ini(None, on, &[("NV_SHOT", "x")]).draw_items,
            Mode::Off
        );
        assert_eq!(
            with_ini(None, on, &[("NV_DRAW_ITEMS", "0")]).draw_items,
            Mode::Off
        );
        let asked = Choice::from_parts(None, env_of(&[("NV_DRAW_ITEMS", "check")])).unwrap();
        assert_eq!(asked.draw_items, Mode::Check);
    }

    /// The new lighting is off in every run and preset unless asked for: `bAmbientOcclusion=1` in
    /// a launcher's play run, or `NV_AO=1` anywhere, which wins.
    #[test]
    fn the_new_lighting_is_off_unless_asked_for() {
        assert!(!Choice::vanilla().ambient_occlusion);
        for preset in ["fixes", "vanilla"] {
            let file = format!("[nv-rs General]\nsPreset={preset}\n");
            assert!(!with_ini(None, &file, &[]).ambient_occlusion, "{preset}");
        }
        assert!(!Choice::from_parts(None, no_env).unwrap().ambient_occlusion);
        let on = "[nv-rs Display]\nbAmbientOcclusion=1\n";
        assert!(with_ini(None, on, &[]).ambient_occlusion);
        assert!(!with_ini(None, "[nv-rs Display]\nbAmbientOcclusion=0\n", &[]).ambient_occlusion);
        let bad = with_ini(None, "[nv-rs Display]\nbAmbientOcclusion=yes\n", &[]);
        assert!(!bad.ambient_occlusion);
        assert!(bad.ini_note.unwrap().ends_with("bAmbientOcclusion=yes"));
        // A test never reads the file; the variable decides there and over the file.
        assert!(!with_ini(None, on, &[("NV_SHOT", "x")]).ambient_occlusion);
        assert!(!with_ini(None, on, &[("NV_AO", "0")]).ambient_occlusion);
        let asked = Choice::from_parts(None, env_of(&[("NV_AO", "1")])).unwrap();
        assert!(asked.ambient_occlusion);
    }

    /// The sun shadows are off in every run and preset unless asked for: `bSunShadows=1` in a
    /// launcher's play run, or `NV_SUN_SHADOWS=1` (or `debug`) anywhere, which wins.
    #[test]
    fn the_sun_shadows_are_off_unless_asked_for() {
        assert!(!Choice::vanilla().sun_shadows);
        for preset in ["fixes", "vanilla"] {
            let file = format!(
                "[nv-rs General]
sPreset={preset}
"
            );
            assert!(!with_ini(None, &file, &[]).sun_shadows, "{preset}");
        }
        assert!(!Choice::from_parts(None, no_env).unwrap().sun_shadows);
        let on = "[nv-rs Display]
bSunShadows=1
";
        assert!(with_ini(None, on, &[]).sun_shadows);
        assert!(!with_ini(None, on, &[]).ambient_occlusion);
        assert!(
            !with_ini(
                None,
                "[nv-rs Display]
bSunShadows=0
",
                &[]
            )
            .sun_shadows
        );
        let bad = with_ini(
            None,
            "[nv-rs Display]
bSunShadows=yes
",
            &[],
        );
        assert!(!bad.sun_shadows);
        assert!(bad.ini_note.unwrap().ends_with("bSunShadows=yes"));
        assert!(!with_ini(None, on, &[("NV_SHOT", "x")]).sun_shadows);
        assert!(!with_ini(None, on, &[("NV_SUN_SHADOWS", "0")]).sun_shadows);
        let one = Choice::from_parts(None, env_of(&[("NV_SUN_SHADOWS", "1")])).unwrap();
        assert!(one.sun_shadows && !one.ambient_occlusion);
        let debug = Choice::from_parts(None, env_of(&[("NV_SUN_SHADOWS", "debug")])).unwrap();
        assert!(debug.sun_shadows && !debug.ambient_occlusion);
        let other = Choice::from_parts(None, env_of(&[("NV_SUN_SHADOWS", "yes")])).unwrap();
        assert!(!other.sun_shadows);
    }

    /// The sun light from the sky: on whenever the sun shadows are (the key's default), never
    /// without them; `bSunLightFromSky=0` in a launcher's play run or `NV_SUN_LIGHT_FROM_SKY=0`
    /// anywhere keeps the game's own light under the shadows.
    #[test]
    fn the_light_comes_from_the_sky_only_with_the_sun_shadows() {
        assert!(!Choice::vanilla().light_from_sky());
        assert!(!Choice::from_parts(None, no_env).unwrap().light_from_sky());
        let shadows = "[nv-rs Display]
bSunShadows=1
";
        assert!(with_ini(None, shadows, &[]).light_from_sky());
        let kept = "[nv-rs Display]
bSunShadows=1
bSunLightFromSky=0
";
        let kept = with_ini(None, kept, &[]);
        assert!(kept.sun_shadows && !kept.light_from_sky());
        // The key alone changes nothing.
        let alone = "[nv-rs Display]
bSunLightFromSky=1
";
        assert!(!with_ini(None, alone, &[]).light_from_sky());
        assert!(!with_ini(None, shadows, &[("NV_SUN_LIGHT_FROM_SKY", "0")]).light_from_sky());
        let both = Choice::from_parts(
            None,
            env_of(&[("NV_SUN_SHADOWS", "1"), ("NV_SUN_LIGHT_FROM_SKY", "1")]),
        )
        .unwrap();
        assert!(both.light_from_sky());
        let one = Choice::from_parts(None, env_of(&[("NV_SUN_SHADOWS", "1")])).unwrap();
        assert!(one.light_from_sky());
        let not = Choice::from_parts(
            None,
            env_of(&[("NV_SUN_SHADOWS", "1"), ("NV_SUN_LIGHT_FROM_SKY", "0")]),
        )
        .unwrap();
        assert!(!not.light_from_sky());
        let without = Choice::from_parts(None, env_of(&[("NV_SUN_LIGHT_FROM_SKY", "1")])).unwrap();
        assert!(!without.light_from_sky());
    }

    /// Characters cast into the sun shadows by default; `bSunShadowsCharacters=0` in a launcher's
    /// play run or `NV_SUN_SHADOWS_CHARACTERS` (which wins) turns them off.
    #[test]
    fn characters_cast_unless_switched_off() {
        assert!(Choice::vanilla().sun_shadow_characters);
        assert!(
            Choice::from_parts(None, no_env)
                .unwrap()
                .sun_shadow_characters
        );
        let off = "[nv-rs Display]
bSunShadows=1
bSunShadowsCharacters=0
";
        assert!(!with_ini(None, off, &[]).sun_shadow_characters);
        assert!(with_ini(None, off, &[("NV_SUN_SHADOWS_CHARACTERS", "1")]).sun_shadow_characters);
        let env = Choice::from_parts(None, env_of(&[("NV_SUN_SHADOWS_CHARACTERS", "0")])).unwrap();
        assert!(!env.sun_shadow_characters);
    }

    /// The new lighting's strength: the step's default in every run unless asked for;
    /// `fAmbientOcclusionStrength` in a launcher's play run, `NV_AO_STRENGTH` anywhere (which wins);
    /// both clamped to 0.1..1; a value that is no number is the default (and named in the note).
    #[test]
    fn the_new_lightings_strength_is_the_default_unless_asked_for() {
        let default = d3d9_wgpu::scene_light::STRENGTH;
        assert_eq!(PLAY_AMBIENT_OCCLUSION_STRENGTH, default);
        assert_eq!(Choice::vanilla().ambient_occlusion_strength, default);
        assert_eq!(
            Choice::from_parts(None, no_env)
                .unwrap()
                .ambient_occlusion_strength,
            default
        );
        let strength = |ini: &str, pairs: &'static [(&'static str, &'static str)]| {
            with_ini(None, ini, pairs).ambient_occlusion_strength
        };
        assert_eq!(strength("[General]\nbUseThreadedAI=1\n", &[]), default);
        let file = "[nv-rs Display]\nfAmbientOcclusionStrength=0.9\n";
        assert_eq!(strength(file, &[]), 0.9);
        // Clamped at both ends.
        assert_eq!(
            strength("[nv-rs Display]\nfAmbientOcclusionStrength=3\n", &[]),
            1.0
        );
        assert_eq!(
            strength("[nv-rs Display]\nfAmbientOcclusionStrength=0\n", &[]),
            0.1
        );
        let bad = with_ini(
            None,
            "[nv-rs Display]\nfAmbientOcclusionStrength=strong\n",
            &[],
        );
        assert_eq!(bad.ambient_occlusion_strength, default);
        assert!(bad
            .ini_note
            .unwrap()
            .ends_with("fAmbientOcclusionStrength=strong"));
        // A test never reads the file; the variable decides there and over the file.
        assert_eq!(strength(file, &[("NV_SHOT", "x")]), default);
        assert_eq!(strength(file, &[("NV_AO_STRENGTH", "0.6")]), 0.6);
        assert_eq!(strength(file, &[("NV_AO_STRENGTH", "-2")]), 0.1);
        assert_eq!(strength(file, &[("NV_AO_STRENGTH", "x")]), 0.9);
        let asked = Choice::from_parts(None, env_of(&[("NV_AO_STRENGTH", "0.8")])).unwrap();
        assert_eq!(asked.ambient_occlusion_strength, 0.8);
    }

    /// Windows is told the game is not background work in every run and preset (vanilla, a test
    /// and a play run alike) unless turned off: `bNotBackground=0` in a launcher's play run, or
    /// `NV_NOT_BACKGROUND=0` anywhere, which wins. Its variable makes no run a test.
    #[test]
    fn not_background_is_on_unless_turned_off() {
        assert!(Choice::vanilla().not_background);
        for preset in ["fixes", "vanilla"] {
            let file = format!("[nv-rs General]\nsPreset={preset}\n");
            let choice = with_ini(None, &file, &[]);
            assert!(choice.not_background, "{preset}");
            assert_eq!(choice.not_background_by, None, "{preset}");
        }
        let plain = Choice::from_parts(None, no_env).unwrap();
        assert!(plain.not_background && plain.not_background_by.is_none());
        assert!(
            with_ini(
                None,
                "[nv-rs General]\nsPreset=fixes\n",
                &[("NV_SHOT", "x")]
            )
            .not_background
        );
        let off = "[nv-rs Threads]\nbNotBackground=0\n";
        let by_file = with_ini(None, off, &[]);
        assert!(!by_file.not_background);
        assert_eq!(
            by_file.not_background_by,
            Some("Fallout.ini's [nv-rs Threads] bNotBackground")
        );
        assert!(with_ini(None, "[nv-rs Threads]\nbNotBackground=1\n", &[]).not_background);
        let bad = with_ini(None, "[nv-rs Threads]\nbNotBackground=yes\n", &[]);
        assert!(bad.not_background);
        assert!(bad.ini_note.unwrap().ends_with("bNotBackground=yes"));
        // A test never reads the file (on); the variable decides there and over the file.
        assert!(with_ini(None, off, &[("NV_SHOT", "x")]).not_background);
        for value in ["0", "no", "2"] {
            let pairs: &'static [(&'static str, &'static str)] = match value {
                "0" => &[("NV_NOT_BACKGROUND", "0")],
                "no" => &[("NV_NOT_BACKGROUND", "no")],
                _ => &[("NV_NOT_BACKGROUND", "2")],
            };
            let choice = Choice::from_parts(None, env_of(pairs)).unwrap();
            assert!(!choice.not_background, "{value}");
            assert_eq!(choice.not_background_by, Some("NV_NOT_BACKGROUND"));
        }
        let over_file = with_ini(
            None,
            "[nv-rs Threads]\nbNotBackground=1\n",
            &[("NV_NOT_BACKGROUND", "0")],
        );
        assert!(!over_file.not_background);
        let empty = Choice::from_parts(None, env_of(&[("NV_NOT_BACKGROUND", "")])).unwrap();
        assert!(empty.not_background && empty.not_background_by.is_none());
        // The variable alone is no test: a launcher's play run with it keeps play's preset and
        // threads and says nothing about being a test.
        let play = with_ini(None, "[General]\nx=1\n", &[("NV_NOT_BACKGROUND", "0")]);
        assert_eq!(play.preset, Preset::Fixes);
        assert_eq!(play.threads, PLAY_THREADS);
        let env = |name: &str| match name {
            "NV_SETTINGS" => Some("x".to_string()),
            "NV_NOT_BACKGROUND" => Some("0".to_string()),
            _ => None,
        };
        assert_eq!(play_run_taken_as_test(&play, env), None);
    }

    /// Lowest to highest: default, preset, settings.ini (the fallback), Fallout.ini, environment.
    #[test]
    fn the_environment_beats_fallout_ini_which_beats_settings_ini() {
        let settings = "Preset=fixes\nFrameLimit=30\nMenuFrameLimit=45\n";
        let choice = with_ini(Some(settings), PLAYER_INI, &[]);
        assert_eq!(choice.preset, Preset::Vanilla);
        assert_eq!((choice.frame_limit, choice.menu_frame_limit), (90, 60));
        // settings.ini still decides what Fallout.ini doesn't say.
        let choice = with_ini(Some(settings), "[nv-rs Display]\niFrameLimit=90\n", &[]);
        assert_eq!(choice.preset, Preset::Fixes);
        assert_eq!((choice.frame_limit, choice.menu_frame_limit), (90, 45));
        // A settings.ini line Fallout.ini overrides isn't read, so it can't stop the start.
        let choice = with_ini(Some("Preset=banana\nFrameLimit=fast\n"), PLAYER_INI, &[]);
        assert_eq!(choice.preset, Preset::Vanilla);
        // The environment over the file, key by key.
        let choice = with_ini(
            None,
            PLAYER_INI,
            &[
                ("NV_PRESET", "fixes"),
                ("NV_FRAME_LIMIT", "144"),
                ("NV_MENU_FRAME_LIMIT", "0"),
                ("NV_THREADS", "real"),
                ("NV_RENDER_THREAD", "1"),
                ("NV_BORDERLESS", "0"),
            ],
        );
        assert_eq!(choice.preset, Preset::Fixes);
        assert_eq!((choice.frame_limit, choice.menu_frame_limit), (144, 0));
        assert_eq!(choice.threads, "real");
        assert!(choice.render_thread);
        assert_eq!(choice.borderless, Some(false));
        // An empty variable says nothing; the file decides.
        let choice = with_ini(None, PLAYER_INI, &[("NV_BORDERLESS", "")]);
        assert_eq!(choice.borderless, Some(true));
        let choice = Choice::from_parts(None, env_of(&[("NV_BORDERLESS", "1")])).unwrap();
        assert_eq!(choice.borderless, Some(true));
    }

    /// Linux's and macOS's play.sh, read here (`distribution/unix/play.sh`).
    const PLAY_SH: &str = include_str!("../../../distribution/unix/play.sh");

    /// What play.sh exports, in one pass over its lines: each name of an `export` line with its
    /// value, the one on that line (`export A=x`) or else the last `A=x` line before it (`export
    /// A B`), as written. A name exported with no value given is an error, not a guess.
    fn play_sh_exports(script: &str) -> Result<Vec<(&str, &str)>, String> {
        let shell_name = |n: &str| {
            !n.is_empty()
                && n.bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        };
        let mut given: Vec<(&str, &str)> = Vec::new();
        let mut exported = Vec::new();
        for line in script.lines().map(str::trim) {
            if line.starts_with('#') {
                continue;
            }
            if let Some(names) = line.strip_prefix("export ") {
                for word in names.split_whitespace() {
                    let pair = match word.split_once('=') {
                        Some(pair) => pair,
                        None => given
                            .iter()
                            .rev()
                            .find(|(n, _)| *n == word)
                            .map(|&(_, v)| (word, v))
                            .ok_or_else(|| format!("play.sh exports {word} with no value"))?,
                    };
                    exported.push(pair);
                }
            } else if let Some((name, value)) = line.split_once('=') {
                if shell_name(name) {
                    given.push((name, value));
                }
            }
        }
        Ok(exported)
    }

    /// What Linux's and macOS's play.sh exports makes the same play run as Play.exe's plain one
    /// (only `NV_SETTINGS`: Vulkan, play's threads and render thread; review of #687: without
    /// NV_SETTINGS nothing drew), the whole choice alike, in each profile (`--mod-manager`'s too,
    /// which adds `NV_RS_MANAGER_APPDATA`, #1122). The variables are read
    /// from play.sh itself with the values it gives them, and must be exactly the ones listed here,
    /// so an export added later is looked at in this test: none may be a test's or a fix's
    /// variable (#763: play.sh exported `NV_PROFILE`, the profiler's switch, and every start ran as
    /// a test: the player's Fallout.ini unread, the vanilla preset, no renderer chosen). The profile
    /// goes under the name the program reads (`engine-platform` machine_table::PROFILE_VARIABLE).
    #[test]
    fn play_sh_variables_make_a_play_run_on_vulkan() {
        use engine_platform::machine_table::{
            profile_from, MANAGER_APPDATA_VARIABLE, PROFILE_VARIABLE,
        };
        let exported = play_sh_exports(PLAY_SH).unwrap();
        let mut names: Vec<&str> = exported.iter().map(|&(n, _)| n).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "NV_D3DX_CACHE",
                "NV_PREFS_OUT",
                "NV_REPORT_DIR",
                "NV_REPORT_LOG",
                MANAGER_APPDATA_VARIABLE,
                PROFILE_VARIABLE,
                "NV_SAVE_OUT",
                "NV_SETTINGS",
                "NV_SOUND",
                "NV_WGPU_CACHE"
            ],
            "play.sh's exports changed: check the new one here first"
        );
        for name in &names {
            assert!(!TEST_VARIABLES.contains(name), "{name}: a test's variable");
            assert!(FIXES.iter().all(|f| f.env != *name), "{name}: a fix's own");
        }
        let plain =
            Choice::from_texts(None, None, |n: &str| (n == "NV_SETTINGS").then(String::new))
                .unwrap();
        assert_eq!(plain.renderer, Some(Renderer::Vulkan));
        assert_eq!(plain.threads, PLAY_THREADS);
        assert_eq!(plain.render_thread, PLAY_RENDER_THREAD);
        for profile in ["game", "mods", "manager"] {
            let env = |name: &str| {
                exported
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|&(n, v)| (if n == PROFILE_VARIABLE { profile } else { v }).to_string())
            };
            assert!(is_play_run(env), "{profile}");
            let choice = Choice::from_texts(None, None, env).unwrap();
            assert_eq!(choice, plain, "{profile}");
            assert_eq!(play_run_taken_as_test(&choice, env), None, "{profile}");
            assert_eq!(profile_from(env(PROFILE_VARIABLE).as_deref()), profile);
        }
        assert!(exported.contains(&("NV_SOUND", "out")));
        // The reader: an export's value from its own line or the last one before; a name with
        // none is an error; comments and lower-case assignments are not values.
        assert_eq!(
            play_sh_exports("X=1\nX=2\n  export A=3 X\n# export C\nlower=4\nexport D=\n"),
            Ok(vec![("A", "3"), ("X", "2"), ("D", "")])
        );
        assert!(play_sh_exports("export Y\n").is_err());
        assert!(play_sh_exports("lower=1\nexport lower\n").is_err());
    }

    /// Vulkan is play's renderer (the maintainer, 2026-11-11): a launcher's play run with no usable
    /// `sRenderer` line, or no file at all, draws on it, and one whose file says `d3d9` on the real
    /// Direct3D 9. Every other run makes no choice: its `NV_D3D9` names the backend, or nothing
    /// draws.
    #[test]
    fn vulkan_is_plays_renderer_and_a_test_makes_no_choice() {
        let launcher: &'static [(&str, &str)] = &[("NV_SETTINGS", "x")];
        assert_eq!(PLAY_RENDERER, Renderer::Vulkan);
        let no_file = Choice::from_texts(None, None, env_of(launcher)).unwrap();
        assert_eq!(no_file.renderer, Some(Renderer::Vulkan));
        for ini in [
            "",
            "[nv-rs Display]\nbBorderless=1\n",
            "[nv-rs Display]\n;sRenderer=d3d9\n",
            "[nv-rs Display]\nsRenderer=\n",
            "[Display]\nsRenderer=d3d9\n",
        ] {
            let choice = with_ini(None, ini, &[]);
            assert_eq!(choice.renderer, Some(Renderer::Vulkan), "{ini:?}");
        }
        let d3d9 = with_ini(None, "[nv-rs Display]\nsRenderer=D3D9\n", &[]);
        assert_eq!(d3d9.renderer, Some(Renderer::D3d9));
        let vulkan = with_ini(None, "[nv-rs Display]\nsRenderer=vulkan\n", &[]);
        assert_eq!(vulkan.renderer, Some(Renderer::Vulkan));
        let unusable = with_ini(None, "[nv-rs Display]\nsRenderer=opengl\n", &[]);
        assert_eq!(unusable.renderer, Some(Renderer::Vulkan));
        assert!(unusable.ini_note.unwrap().ends_with("sRenderer=opengl"));
        // No launcher started it, a test, the viewer's test command line: no choice.
        let file = "[nv-rs Display]\nsRenderer=d3d9\n";
        let scripted =
            Choice::from_texts(None, Some(file), env_of(&[("NV_D3D9", "wgpu")])).unwrap();
        assert_eq!(scripted.renderer, None);
        for name in TEST_VARIABLES {
            let pairs: &'static [(&str, &str)] = Box::leak(vec![(*name, "x")].into_boxed_slice());
            assert_eq!(with_ini(None, file, pairs).renderer, None, "{name}");
        }
        let marked = Choice::build(None, Some(file), env_of(launcher), true).unwrap();
        assert_eq!(marked.renderer, None);
        assert_eq!(Choice::vanilla().renderer, None);
    }

    /// Borderless is play's default (the maintainer, 2026-11-09): a launcher's play run with no
    /// `bBorderless` line, or no file at all, is borderless, and a file that says 0 is not. A
    /// scripted, gated or measured run keeps the window as the game makes it whatever the default
    /// and the file say: one with a starred variable, a fix's own variable or a test's command
    /// line, and any run no launcher started (no `NV_SETTINGS`). `NV_BORDERLESS` decides in
    /// every one of them.
    #[test]
    fn borderless_is_plays_default_and_a_test_keeps_its_window() {
        let launcher: &'static [(&str, &str)] = &[("NV_SETTINGS", "x")];
        // In play: no file, a file without the key, the key commented out, empty or unusable.
        let no_file = Choice::from_texts(None, None, env_of(launcher)).unwrap();
        assert_eq!(no_file.borderless, Some(true));
        for ini in [
            "",
            "[General]\nsLanguage=ENGLISH\n",
            "[nv-rs Display]\niFrameLimit=60\n",
            "[nv-rs Display]\n;bBorderless=0\n",
            "[nv-rs Display]\nbBorderless=\n",
            "[Display]\nbBorderless=0\n",
        ] {
            assert_eq!(with_ini(None, ini, &[]).borderless, Some(true), "{ini:?}");
        }
        let unusable = with_ini(None, "[nv-rs Display]\nbBorderless=yes\n", &[]);
        assert_eq!(unusable.borderless, Some(true));
        assert!(unusable.ini_note.unwrap().ends_with("bBorderless=yes"));
        // The player's line decides.
        let off = with_ini(None, "[nv-rs Display]\nbBorderless=0\n", &[]);
        assert_eq!(off.borderless, Some(false));
        let on = with_ini(None, "[nv-rs Display]\nbBorderless=1\n", &[]);
        assert_eq!(on.borderless, Some(true));
        // The launcher's own variables make no test.
        let own = with_ini(
            None,
            "",
            &[
                ("NV_SAVE_OUT", "x"),
                ("NV_D3D9", "real"),
                ("NV_SOUND", "out"),
            ],
        );
        assert_eq!(own.borderless, Some(true));

        // No launcher started it: the window it has, whatever else it names and a file says.
        let scripted: [&'static [(&str, &str)]; 5] = [
            &[],
            &[("NV_SAVE_OUT", "x")],
            &[("NV_D3D9", "real"), ("NV_SOUND", "out")],
            &[("NV_PRESET", "fixes"), ("NV_FRAME_LIMIT", "60")],
            &[("NV_THREADS", "real"), ("NV_RENDER_THREAD", "1")],
        ];
        for pairs in scripted {
            let choice = Choice::from_texts(None, Some(PLAYER_INI), env_of(pairs)).unwrap();
            assert_eq!(choice.borderless, None, "{pairs:?}");
            let choice = Choice::from_texts(None, None, env_of(pairs)).unwrap();
            assert_eq!(choice.borderless, None, "{pairs:?}");
        }
        // A test, even when a launcher started it: each starred variable, a preset named or not.
        for name in TEST_VARIABLES {
            for pairs in [
                vec![(*name, "x")],
                vec![(*name, "x"), ("NV_PRESET", "fixes")],
            ] {
                let pairs: &'static [(&str, &str)] = Box::leak(pairs.into_boxed_slice());
                assert_eq!(with_ini(None, "", pairs).borderless, None, "{name}");
                assert_eq!(with_ini(None, PLAYER_INI, pairs).borderless, None, "{name}");
                let alone = Choice::from_parts(None, env_of(pairs)).unwrap();
                assert_eq!(alone.borderless, None, "{name}");
            }
        }
        // A fix's own variable, and the viewer's test command line.
        let one_fix = with_ini(None, PLAYER_INI, &[("NV_UNCAP", "1")]);
        assert_eq!(one_fix.borderless, None);
        let marked = Choice::build(None, None, env_of(launcher), true).unwrap();
        assert_eq!(marked.borderless, None);
        assert_eq!(Choice::vanilla().borderless, None);

        // NV_BORDERLESS wins: over play's default, over the file, in a test and with no launcher.
        let over_default = with_ini(None, "", &[("NV_BORDERLESS", "0")]);
        assert_eq!(over_default.borderless, Some(false));
        let over_file = with_ini(
            None,
            "[nv-rs Display]\nbBorderless=0\n",
            &[("NV_BORDERLESS", "1")],
        );
        assert_eq!(over_file.borderless, Some(true));
        let in_a_test: [(&'static [(&str, &str)], bool); 2] = [
            (&[("NV_SHOT", "x"), ("NV_BORDERLESS", "1")], true),
            (&[("NV_SHOT", "x"), ("NV_BORDERLESS", "0")], false),
        ];
        for (pairs, want) in in_a_test {
            assert_eq!(with_ini(None, PLAYER_INI, pairs).borderless, Some(want));
            let alone = Choice::from_parts(None, env_of(pairs)).unwrap();
            assert_eq!(alone.borderless, Some(want));
        }
        let on = Choice::from_parts(None, env_of(&[("NV_BORDERLESS", "1")])).unwrap();
        assert_eq!(on.borderless, Some(true));
        let off = Choice::from_parts(None, env_of(&[("NV_BORDERLESS", "0")])).unwrap();
        assert_eq!(off.borderless, Some(false));
        // An empty variable says nothing: the run's own rule stands.
        let empty = with_ini(None, "", &[("NV_BORDERLESS", "")]);
        assert_eq!(empty.borderless, Some(true));
        let empty = Choice::from_parts(None, env_of(&[("NV_BORDERLESS", " ")])).unwrap();
        assert_eq!(empty.borderless, None);
    }

    /// A commented fix line leaves the preset deciding; an uncommented one overrides that fix
    /// alone, under either preset; the fix's variable beats the line.
    #[test]
    fn a_fix_line_overrides_its_row_only_when_uncommented() {
        let commented = "[nv-rs Fixes]\n;bGrabPush=0\n;bUncap=1\n";
        let choice = with_ini(None, commented, &[]);
        assert!(FIXES
            .iter()
            .all(|f| choice.is_on(f) != OFF_IN_EVERY_PRESET.contains(&f.env)));
        let vanilla = format!("[nv-rs General]\nsPreset=vanilla\n{commented}");
        let choice = with_ini(None, &vanilla, &[]);
        assert!(FIXES.iter().all(|f| !choice.is_on(f)));

        let off = with_ini(None, "[nv-rs Fixes]\nbGrabPush=0\n", &[]);
        assert!(!off.is_on(&crate::uncap::GRAB_FIX));
        assert!(off.is_on(&crate::uncap::FIX));
        assert_eq!(off.preset, Preset::Fixes, "a player's line is not a test");
        assert_eq!(off.threads, PLAY_THREADS);
        let on = with_ini(
            None,
            "[nv-rs General]\nsPreset=vanilla\n[nv-rs Fixes]\nbUncap=1\n",
            &[],
        );
        assert!(on.is_on(&crate::uncap::FIX));
        assert!(!on.is_on(&crate::uncap::PHYSICS_FIX));
        // The variable wins over the line (it also makes the run a test, which then names its
        // preset).
        let pinned = with_ini(
            None,
            "[nv-rs Fixes]\nbGrabPush=0\n",
            &[("NV_PRESET", "fixes"), ("NV_GRAB_PUSH", "1")],
        );
        assert!(pinned.is_on(&crate::uncap::GRAB_FIX));
        // A value it can't use: the preset decides and the one log line names it.
        let bad = with_ini(None, "[nv-rs Fixes]\nbGrabPush=off\n", &[]);
        assert!(bad.is_on(&crate::uncap::GRAB_FIX));
        assert_eq!(
            bad.ini_note.as_deref(),
            Some("Fallout.ini's nv-rs settings: not used, the default instead: bGrabPush=off")
        );
    }

    /// A scripted or measured run never reads the player's [nv-rs ...] keys: the same choice as
    /// with no file at all, whatever the file says (a fix line included).
    #[test]
    fn a_test_run_ignores_the_players_fallout_ini() {
        let ini = format!("{PLAYER_INI}[nv-rs Fixes]\nbUncap=1\nbGrabPush=1\n");
        for name in TEST_VARIABLES {
            for pairs in [
                vec![(*name, "x")],
                vec![(*name, "x"), ("NV_PRESET", "fixes")],
            ] {
                let pairs: &'static [(&str, &str)] = Box::leak(pairs.into_boxed_slice());
                let with = with_ini(None, &ini, pairs);
                let without = Choice::from_parts(None, env_of(pairs)).unwrap();
                assert_eq!(with, without, "{name}");
                assert_eq!(with.borderless, None, "{name}");
            }
        }
        // A single fix's variable makes a test too.
        let with = with_ini(None, &ini, &[("NV_UNCAP", "1")]);
        assert_eq!(with.preset, Preset::Vanilla);
        assert!(!with.is_on(&crate::uncap::GRAB_FIX));
        assert_eq!(with.frame_limit, 0);
        assert_eq!(with.threads, "stepped");
        // The launcher's own variables don't.
        let play = with_ini(None, &ini, &[("NV_SAVE_OUT", "x"), ("NV_D3D9", "real")]);
        assert_eq!(play.preset, Preset::Vanilla);
        assert_eq!(play.frame_limit, 90);
        assert!(play.is_on(&crate::uncap::FIX));
    }

    /// The file is read where the run's Documents are; a missing or unreadable one is passed
    /// over, never a stop.
    #[test]
    fn fallout_ini_from_disk() {
        let dir = std::env::temp_dir().join(format!("nv-fixes-game-ini-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Fallout.ini");
        let mut bytes = vec![0xef, 0xbb, 0xbf];
        bytes.extend_from_slice(b"[nv-rs General]\r\nsPreset=vanilla\r\n");
        std::fs::write(&file, bytes).unwrap();
        let play = env_of(&[("NV_SETTINGS", "x")]);
        let choice = Choice::from_files(None, Some(&file), &play).unwrap();
        assert_eq!(choice.preset, Preset::Vanilla);
        let missing = Choice::from_files(None, Some(&dir.join("missing.ini")), &play).unwrap();
        assert_eq!(missing.preset, Preset::Fixes);
        // A folder where the file should be: it can't be read, and the start goes on.
        let folder = Choice::from_files(None, Some(&dir), &play).unwrap();
        assert_eq!(folder.preset, Preset::Fixes);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Step 3.10's switch (JIP LN NVSE answering "installed") follows the preset with UI Organizer
    /// and the co-save keep row: on in `fixes`, off in vanilla, however the preset is
    /// chosen: the default, the settings file, `NV_PRESET`, Fallout.ini's `sPreset`.
    #[test]
    fn jip_and_uio_follow_the_preset() {
        assert_eq!(JIP_INSTALLED.env, "NV_JIP_INSTALLED");
        for row in [&JIP_INSTALLED, &UIO, &KEEP_COSAVE_PLUGINS] {
            assert!(!OFF_IN_EVERY_PRESET.contains(&row.env), "{}", row.name);
        }
        let choices = [
            Choice::vanilla(),
            Choice::from_parts(None, no_env).unwrap(),
            Choice::from_parts(Some("Preset=fixes\n"), no_env).unwrap(),
            Choice::from_parts(Some("Preset=vanilla\n"), no_env).unwrap(),
            Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes")])).unwrap(),
            Choice::from_parts(None, env_of(&[("NV_PRESET", "vanilla")])).unwrap(),
            with_ini(None, "[nv-rs General]\nsPreset=fixes\n", &[]),
            with_ini(None, "[nv-rs General]\nsPreset=vanilla\n", &[]),
        ];
        for choice in &choices {
            let fixes = choice.preset == Preset::Fixes;
            for row in [&JIP_INSTALLED, &UIO, &KEEP_COSAVE_PLUGINS] {
                assert_eq!(choice.is_on(row), fixes, "{} {choice:?}", row.name);
            }
        }
        assert_eq!(
            choices
                .iter()
                .map(|c| c.preset == Preset::Fixes)
                .collect::<Vec<_>>(),
            [false, true, true, false, true, false, true, false]
        );
        // The other JIP rows still follow the preset.
        assert!(choices[1].is_on(&JIP_GAME_PATCHES));
        assert!(!choices[0].is_on(&JIP_GAME_PATCHES));
    }

    /// The thread heap: on in the fixes preset, off in vanilla, `bThreadHeap` or `NV_THREAD_HEAP` over
    /// both; on, the install turns the memory's thread heap on.
    #[test]
    fn the_thread_heap_follows_the_preset() {
        assert!(!Choice::vanilla().is_on(&THREAD_HEAP));
        let fixes = Choice::from_parts(None, no_env).unwrap();
        assert!(fixes.is_on(&THREAD_HEAP));
        let off = with_ini(
            None,
            "[nv-rs Fixes]
bThreadHeap=0
",
            &[],
        );
        assert!(!off.is_on(&THREAD_HEAP));
        let env_off = Choice::from_parts(None, env_of(&[("NV_THREAD_HEAP", "0")])).unwrap();
        assert!(!env_off.is_on(&THREAD_HEAP));
        let on = Choice::from_parts(
            None,
            env_of(&[("NV_THREAD_HEAP", "1"), ("NV_PRESET", "vanilla")]),
        )
        .unwrap();
        assert!(on.is_on(&THREAD_HEAP));
        for choice in [fixes, off, env_off, Choice::vanilla(), on] {
            let mut e = Engine::new();
            install(&mut e, &choice);
            assert_eq!(e.mem.thread_heap_on(), choice.is_on(&THREAD_HEAP));
        }
    }

    /// JohnnyGuitar's editor ids: on in the fixes preset, off in vanilla, its own key or variable over
    /// both; installed, the built-in is on exactly when the row is.
    #[test]
    fn jg_editor_ids_follow_the_preset() {
        assert!(!Choice::vanilla().is_on(&JG_EDITOR_IDS));
        assert!(Choice::from_parts(None, no_env)
            .unwrap()
            .is_on(&JG_EDITOR_IDS));
        let off = with_ini(
            None,
            "[nv-rs Fixes]
bJGEditorIDs=0
",
            &[],
        );
        assert!(!off.is_on(&JG_EDITOR_IDS));
        let on = Choice::from_parts(
            None,
            env_of(&[("NV_JG_EDITOR_IDS", "1"), ("NV_PRESET", "vanilla")]),
        )
        .unwrap();
        assert!(on.is_on(&JG_EDITOR_IDS));
        for choice in [
            Choice::from_parts(None, no_env).unwrap(),
            off,
            Choice::vanilla(),
        ] {
            let mut e = Engine::new();
            install(&mut e, &choice);
            johnnyguitar::install(&mut e);
            assert_eq!(johnnyguitar::on(&e), choice.is_on(&JG_EDITOR_IDS));
        }
    }

    /// JohnnyGuitar answering "installed": off in every preset, on only by its own variable (or
    /// `Fallout.ini` line), and then its editor ids are on too.
    #[test]
    fn jg_installed_is_off_in_every_preset() {
        assert!(OFF_IN_EVERY_PRESET.contains(&JG_INSTALLED.env));
        assert!(!Choice::vanilla().is_on(&JG_INSTALLED));
        let fixes = Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes")])).unwrap();
        assert!(!fixes.is_on(&JG_INSTALLED));
        let on = Choice::from_parts(None, env_of(&[("NV_JG_INSTALLED", "1")])).unwrap();
        assert!(on.is_on(&JG_INSTALLED));
    }

    /// ShowOff answering "installed": off in every preset, on only by its own variable or
    /// `Fallout.ini` line; the row sets the flag ShowOff's install reads, exactly when it is on.
    #[test]
    fn showoff_installed_is_off_in_every_preset() {
        assert!(OFF_IN_EVERY_PRESET.contains(&SHOWOFF_INSTALLED.env));
        assert!(!Choice::vanilla().is_on(&SHOWOFF_INSTALLED));
        let fixes = Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes")])).unwrap();
        assert!(!fixes.is_on(&SHOWOFF_INSTALLED));
        let on = Choice::from_parts(None, env_of(&[("NV_SHOWOFF_INSTALLED", "1")])).unwrap();
        assert!(on.is_on(&SHOWOFF_INSTALLED));
        let ini = with_ini(
            None,
            "[nv-rs Fixes]
bShowOffInstalled=1
",
            &[],
        );
        assert!(ini.is_on(&SHOWOFF_INSTALLED));
        for choice in [fixes, Choice::vanilla(), on] {
            let mut e = Engine::new();
            install(&mut e, &choice);
            assert_eq!(
                e.ext::<showoff::ShowOff>().row_installed,
                choice.is_on(&SHOWOFF_INSTALLED)
            );
        }
    }

    /// The switch from its variable: `1` on, `0` off, anything else a stop. Alone it makes the run
    /// a test (vanilla, so the other JIP rows are off); with `NV_PRESET=fixes` the fixes preset's
    /// JIP rows are on with it, and the threads stepped, as a test's are.
    #[test]
    fn jip_installed_from_its_variable() {
        let alone = Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "1")])).unwrap();
        assert!(alone.is_on(&JIP_INSTALLED));
        assert_eq!(alone.preset, Preset::Vanilla);
        assert!(!alone.is_on(&JIP_GAME_PATCHES));
        let fixes = Choice::from_parts(
            None,
            env_of(&[("NV_JIP_INSTALLED", " 1 "), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert!(fixes.is_on(&JIP_INSTALLED));
        assert!(fixes.is_on(&JIP_GAME_PATCHES));
        assert!(fixes.is_on(&JIP_VANILLA_COMMANDS));
        assert!(fixes.is_on(&JIP_COSAVE_FIXES));
        assert!(fixes.is_on(&UIO), "UIO with the fixes preset");
        assert_eq!(fixes.threads, "stepped");
        assert!(fixes.describe().contains(JIP_INSTALLED.name));
        let off = Choice::from_parts(
            None,
            env_of(&[("NV_JIP_INSTALLED", "0"), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert!(!off.is_on(&JIP_INSTALLED));
        assert!(!off.describe().contains(JIP_INSTALLED.name));
        assert!(Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "yes")])).is_err());
    }

    /// The switch from Fallout.ini (a launcher's play run): `[nv-rs Fixes] bJIPInstalled=0` off;
    /// `1`, commented out or misspelt on (the fixes preset decides); the run stays a play run (fixes
    /// preset, its threads); the variable makes a test run instead.
    #[test]
    fn jip_installed_from_fallout_ini() {
        let on = with_ini(None, "[nv-rs Fixes]\nbJIPInstalled=1\n", &[]);
        assert!(on.is_on(&JIP_INSTALLED));
        assert_eq!(on.preset, Preset::Fixes, "a player's line is not a test");
        assert!(on.is_on(&JIP_GAME_PATCHES));
        let off = with_ini(None, "[nv-rs Fixes]\nbJIPInstalled=0\n", &[]);
        assert!(!off.is_on(&JIP_INSTALLED));
        assert_eq!(off.preset, Preset::Fixes);
        assert!(off.is_on(&UIO), "its own switch");
        // UI Organizer turns off by its own key; JIP and the preset stay.
        let c = with_ini(None, "[nv-rs Fixes]\nbUIO=0\n", &[]);
        assert!(!c.is_on(&UIO));
        assert!(c.is_on(&JIP_INSTALLED));
        assert_eq!(c.preset, Preset::Fixes);
        for text in [
            "[nv-rs Fixes]\n;bJIPInstalled=0\n",
            "[nv-rs Fixes]\nbJIPInstall=1\n",
            "[nv-rs Fixes]\nbJIP=1\n",
            "[nv-rs Display]\nbJIPInstalled=1\n",
        ] {
            assert!(with_ini(None, text, &[]).is_on(&JIP_INSTALLED), "{text}");
        }
        // A play run keeps its threads: real unless the file asks for stepped ones.
        assert_eq!(on.threads, PLAY_THREADS);
        let stepped = with_ini(
            None,
            "[nv-rs Fixes]\nbJIPInstalled=1\n[nv-rs Threads]\nbSteppedThreads=1\n",
            &[],
        );
        assert!(stepped.is_on(&JIP_INSTALLED));
        assert_eq!(stepped.threads, "stepped");
        // The variable in a launcher's run makes it a test, which never reads the file: on, in
        // vanilla, with stepped threads, whatever the file says.
        let variable = with_ini(
            None,
            "[nv-rs Fixes]\nbJIPInstalled=0\n",
            &[("NV_JIP_INSTALLED", "1")],
        );
        assert!(variable.is_on(&JIP_INSTALLED));
        assert_eq!(variable.preset, Preset::Vanilla);
        assert_eq!(variable.threads, "stepped");
        assert!(!variable.is_on(&KEEP_COSAVE_PLUGINS));
        let row = crate::game_ini::rows()
            .into_iter()
            .find(|r| r.switch == JIP_INSTALLED.env)
            .expect("the row's Fallout.ini key");
        assert_eq!((row.key, row.default), ("bJIPInstalled", "1"));
    }

    /// The row reaches JIP before it installs: off in vanilla, on in the fixes preset and with its
    /// variable.
    #[test]
    fn the_row_switches_jip_before_it_installs() {
        let row_on = |choice: &Choice| {
            let mut e = Engine::new();
            install(&mut e, choice);
            e.ext::<jip::Jip>().row_on
        };
        assert!(!row_on(&Choice::vanilla()));
        assert!(row_on(&Choice::from_parts(None, no_env).unwrap()));
        assert!(!row_on(
            &Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "0")])).unwrap()
        ));
        assert!(row_on(
            &Choice::from_parts(
                None,
                env_of(&[("NV_JIP_INSTALLED", "1"), ("NV_PRESET", "fixes")])
            )
            .unwrap()
        ));
        assert!(row_on(
            &Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "1")])).unwrap()
        ));
    }

    #[test]
    fn candidates_are_beside_the_program_and_above_it() {
        let paths = candidates(Path::new("game/app"));
        assert_eq!(paths[0], Path::new("game/app/settings.ini"));
        assert_eq!(paths[1], Path::new("game/settings.ini"));
    }
}
