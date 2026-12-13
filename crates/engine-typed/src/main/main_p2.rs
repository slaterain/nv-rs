//! The `fallout_misc/main` unit, part 2, native: the per-frame draw sequence of the main loop
//! (world, menu and 1st-person passes), its render-target and window helpers, the frame
//! housekeeping, the archive/start-cell/player-placement set-up, the teardown to the main menu,
//! the sky set-up, and the small `NiTArray`, message-queue and registry-setting helpers.
//!
//! Each function keeps the translation's body; a call of a function of this family goes through
//! `typed_call!` (or `e.call` for an overridable one), the rest by address with `e.call`.
//!
//! **Threads and floats.** The family is [`Threads::Both`](engine_core::typed::Threads): the draw
//! sequence runs on the main thread, but the family is switched on and off as a whole and some of
//! its helpers can be reached from the game's other threads. Float maths keeps the translation's
//! shape (f64 locals rounded once where the exe stores a float).

use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;

use crate::native::to_float;
use engine_core::stage_time::{self, Column, Point};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use crate::shader::layout::NiTArray;

use super::unit::FREE_OBJECT;
use super::FAMILY;

// ---------------------------------------------------------------------------------------------
// Callees and globals, by exe address (as the translation names them).
// ---------------------------------------------------------------------------------------------

/// Game-setting accessor (`0043d4d0`): the address of the setting's 4-byte value.
const SETTING_DWORD_PTR: u32 = 0x0043_d4d0;
/// Game-setting accessor (`00408d60`): the address of the setting's 1-byte value.
const SETTING_BYTE_PTR: u32 = 0x0040_8d60;

/// Returns the pointer in the global `0x011f4748` (the renderer).
const GET_RENDERER: u32 = 0x0043_c4b0;
/// Returns the pointer in the global `0x011f91ac`.
const GET_IMAGE_SPACE: u32 = 0x004e_3270;
/// Returns the pointer in the global `0x011f91a8` (the render-target factory).
const GET_RENDER_TARGET_MANAGER: u32 = 0x004a_0ea0;
/// Returns the pointer in the global `0x011d8a80`.
const GET_INTERFACE: u32 = 0x004b_7210;
/// Returns the pointer in the global `0x011df1a8`.
const GET_RENDER_QUEUE: u32 = 0x0045_37b0;
/// Returns the multithreaded-rendering system.
const GET_MT_SYSTEM: u32 = 0x004e_a970;
/// `MTRenderingSystem::SetThreadStage`: `this`, thread index, stage.
const MT_SET_THREAD_STAGE: u32 = 0x00ba_30f0;
/// The sibling of `00ba30f0`: `this`, thread index, stage.
const MT_ADVANCE_THREAD_STAGE: u32 = 0x00ba_3130;
/// Whole-system calls on the multithreaded-rendering system, each with only `this`.
const MT_BEGIN_FRAME: u32 = 0x00ba_2f30;
const MT_END_FRAME: u32 = 0x00ba_2fa0;
/// The pointer at index `i` of the global array at `0x011f91c8`.
const INDEXED_GLOBAL: u32 = 0x0045_0b80;
/// The object held by the `NiPointer` global `0x011deb7c`.
const GET_ROOT: u32 = 0x0045_c670;
/// The object held by the `NiPointer` at `this + 0xac`.
const GET_ROOT_CHILD: u32 = 0x0066_29f0;
/// `GET_ROOT` then `GET_ROOT_CHILD`.
const GET_ROOT_CHILD_OF_ROOT: u32 = 0x0052_4c90;
/// The address `this + 0x8c`.
const MEMBER_8C: u32 = 0x0045_bb80;
/// The address `this + 0x8c` (`0045bbe0`, a second body of the same shape).
const MEMBER_8C_B: u32 = 0x0045_bbe0;
/// Sets a flag byte of a node (`00450f90`).
const SET_NODE_FLAG: u32 = 0x0045_0f90;
/// The constant colour the draw routines hand to `00712e60`.
const CONSTANT_COLOR: u32 = 0x011a_d840;
/// `MTRenderingSystem::AddAccumTask`, on the multithreaded-rendering system, nine words.
const ADD_ACCUM_TASK: u32 = 0x00ba_3390;
/// The byte test of the actor (`008c51c0`).
const ACTOR_FLAG: u32 = 0x008c_51c0;
/// `NiPointer` copy constructor from a slot address (`00559a40`).
const NI_POINTER_COPY_CTOR: u32 = 0x0055_9a40;
/// `NiPointer` constructor from a pointer (`00633c90`).
const NI_POINTER_CTOR: u32 = 0x0063_3c90;
/// `NiPointer` destructor (`0045cec0`).
const NI_POINTER_DTOR: u32 = 0x0045_cec0;

/// `Interface::IsMenuIDVisible`, cdecl: menu id, flag.
const IS_MENU_ID_VISIBLE: u32 = 0x0070_2680;
/// `Interface::IsInMenuMode`.
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// `Interface::IsInPipboyMenu`.
const IS_IN_PIPBOY_MENU: u32 = 0x0070_5a00;
/// `Interface::IsInRenderedMenu`.
const IS_IN_RENDERED_MENU: u32 = 0x0070_79b0;
/// `Interface::GetCurrentRenderedMenu`.
const GET_CURRENT_RENDERED_MENU: u32 = 0x0070_7ad0;
/// `Interface::IsCurrentRenderedMenuTopmost`.
const IS_CURRENT_RENDERED_MENU_TOPMOST: u32 = 0x0070_7b30;
/// `Interface::LastMinuteUpdate`.
const LAST_MINUTE_UPDATE: u32 = 0x0070_58e0;
/// `Interface::IsTopMenuID`, cdecl: menu id.
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
/// `Interface::GetPipboy`.
const GET_PIPBOY: u32 = 0x0070_5990;
/// `FORenderedMenu::SetScreenTexture`.
const SET_SCREEN_TEXTURE: u32 = 0x007f_ae70;
/// `Tile::GetMenuByClass`, cdecl: menu id.
const GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// `Tile::Lock` / `Tile::Unlock`.
const TILE_LOCK: u32 = 0x00a0_44f0;
const TILE_UNLOCK: u32 = 0x00a0_4500;
/// Float helper (`0040ebd0`), cdecl: two floats, returns a float in ST0.
const FLOAT_HELPER_B: u32 = 0x0040_ebd0;

/// `BSTimer::Enable` / `BSTimer::Disable`.
const TIMER_ENABLE: u32 = 0x00aa_5040;
const TIMER_DISABLE: u32 = 0x00aa_50a0;
/// `Controls::GetInstance`, `Controls::ClearKeystrokes`, `Controls::Poll`,
/// `Controls::ClearUserActions`.
const CONTROLS_GET_INSTANCE: u32 = 0x007f_df30;
const CONTROLS_CLEAR_KEYSTROKES: u32 = 0x00a2_37b0;
const CONTROLS_POLL: u32 = 0x00a2_3010;
const CONTROLS_CLEAR_USER_ACTIONS: u32 = 0x00a2_53d0;

/// `GetActiveWindow` import slot.
const IMPORT_GET_ACTIVE_WINDOW: u32 = 0x00fd_f2fc;
/// `GetWindowLongA`, `AdjustWindowRectEx`, `SetWindowPos` import slots.
const IMPORT_GET_WINDOW_LONG: u32 = 0x00fd_f2e8;
const IMPORT_ADJUST_WINDOW_RECT_EX: u32 = 0x00fd_f2f8;
const IMPORT_SET_WINDOW_POS: u32 = 0x00fd_f2a4;
/// `DebugBreak` import slot.
const IMPORT_DEBUG_BREAK: u32 = 0x00fd_f0c8;

/// Constructor of a 16-byte value of four floats (`00414430`).
const COLOR_CTOR: u32 = 0x0041_4430;
/// Constructor of a 12-byte value of three words (`0043d410`).
const POINT3_CTOR: u32 = 0x0043_d410;
/// Method (`00712e60`) of the object that takes a pointer to a four-float value and stores it.
const SET_COLOR: u32 = 0x0071_2e60;
/// Profiler scope guard constructor (`00404eb0`): byte, flag, file name, line.
const PROFILE_SCOPE_CTOR: u32 = 0x0040_4eb0;
/// Profiler scope guard destructor (`00404ee0`).
const PROFILE_SCOPE_DTOR: u32 = 0x0040_4ee0;
/// The source file name the scope guards pass (`0x010829c4`).
const SOURCE_FILE_NAME: u32 = 0x0108_29c4;

/// The `Main` object and the world / cell grid owner.
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const WORLD_OBJECT: u32 = 0x011d_ea10;
/// The player-character pointer.
const PLAYER_OBJECT: u32 = 0x011d_ea3c;
/// The player's node for the argument (`00950bb0`).
const GET_PLAYER_NODE: u32 = 0x0095_0bb0;
/// The 3 floats at `0x011f426c` (a zero vector the code resets nodes to).
const ZERO_VECTOR: u32 = 0x011f_426c;
/// The scene object `008d80e0` returns for the root.
const GET_SCENE_TARGET: u32 = 0x008d_80e0;
/// Returns the pointer in the global `0x011f9508`.
const GET_RENDER_DEVICE: u32 = 0x004a_0e90;
/// `NiPointer<T>::operator=(T*)`: `this` is the pointer slot.
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Allocates a heap block (cdecl, size).
const ALLOCATE_OBJECT: u32 = 0x0040_1000;
/// Returns the text of a string-pool object (a member call, no argument).
const GET_POOLED_TEXT: u32 = 0x0040_3df0;
/// Reads a node's flag byte (`00456610`).
const GET_NODE_FLAG: u32 = 0x0045_6610;
/// The object a rendered menu keeps at `+4` (`007fa950`).
const GET_MENU_SCREEN: u32 = 0x007f_a950;
/// `BSSceneGraph::SetCameraFOV`: `this`, the field of view and three more words.
const SET_CAMERA_FOV: u32 = 0x00c5_2020;
/// The `NiPointer` global `0x011deb38`: the offscreen render target of the 1st-person pass.
const FIRST_PERSON_TARGET_POINTER: u32 = 0x011d_eb38;
/// The interface object (`00705910`).
const GET_INTERFACE_OBJECT: u32 = 0x0070_5910;
/// `BSShaderUtil::AccumulateScene`, cdecl: three words.
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
/// The `NiPointer` holding the root object (`0x011deb7c`).
const ROOT_POINTER: u32 = 0x011d_eb7c;
/// The global holding the registry-settings collection (`RegSettingCollection`).
const REG_SETTING_COLLECTION: u32 = 0x0120_4368;
const MAIN_GAME_ACTIVE: u32 = 0x03;
const MAIN_WINDOW: u32 = 0x08;
const MAIN_WORLD_ACCUM: u32 = 0x88;
const MAIN_FIRST_PERSON_ACCUM: u32 = 0x8c;
const MAIN_MENU_ACCUM: u32 = 0x98;
const MAIN_RENDERING_MENU: u32 = 0x9c;
/// Integer setting; above 1, the extra worker threads run.
const SETTING_THREADS: u32 = 0x011c_3ea4;
/// The `NiPointer` holding the menu-background render target.
const MENU_TARGET_POINTER: u32 = 0x011d_ed3c;
/// The `NiPointer` holding the offscreen-interface render target.
const OFFSCREEN_TARGET_POINTER: u32 = 0x011d_ec64;

// ---------------------------------------------------------------------------------------------
// Small helpers (the translation's, kept native).
// ---------------------------------------------------------------------------------------------

/// The object held by the `NiPointer` at `slot`.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The int value of a game setting.
fn setting_dword(e: &mut Engine, setting: u32) -> i32 {
    let value = e.call(SETTING_DWORD_PTR, &args![setting]).u32();
    e.mem.i32(value)
}

/// The byte value of a game setting.
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = e.call(SETTING_BYTE_PTR, &args![setting]).u32();
    e.mem.u8(value)
}

/// `MTRenderingSystem::SetThreadStage(thread, stage)` on the system object.
fn mt_set_stage(e: &mut Engine, thread: u32, stage: u32) {
    let system = e.call(GET_MT_SYSTEM, &args![]).u32();
    e.call(MT_SET_THREAD_STAGE, &args![system, thread, stage]);
}

/// The `00ba3130` call on the same system object.
fn mt_advance_stage(e: &mut Engine, thread: u32, stage: u32) {
    let system = e.call(GET_MT_SYSTEM, &args![]).u32();
    e.call(MT_ADVANCE_THREAD_STAGE, &args![system, thread, stage]);
}

/// Both calls, for thread 0 then thread 1, as the draw sequence does per stage.
fn mt_both_threads(e: &mut Engine, stage: u32) {
    mt_set_stage(e, 0, stage);
    mt_advance_stage(e, 1, stage);
}

fn is_menu_visible(e: &mut Engine, menu_id: u32) -> bool {
    e.call(IS_MENU_ID_VISIBLE, &args![menu_id, 0u32]).bool()
}

/// Runs `body` between a profiler scope guard's constructor and destructor.
fn with_profile_scope<R>(
    e: &mut Engine,
    kind: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(0x10, |e, guard| {
        e.call(
            PROFILE_SCOPE_CTOR,
            &args![guard, kind, 1u32, SOURCE_FILE_NAME, line],
        );
        let result = body(e);
        e.call(PROFILE_SCOPE_DTOR, &args![guard]);
        result
    })
}

/// `body` timed into the step `column` (`NV_STAGE_TIME`; off, one load).
fn timed<R>(column: Column, body: impl FnOnce() -> R) -> R {
    let _time = stage_time::scope(column);
    body()
}

/// Builds a four-float value at `at` with `00414430`.
fn color_ctor(e: &mut Engine, at: u32, a: f32, b: f32, c: f32, d: f32) {
    e.call(COLOR_CTOR, &args![at, a, b, c, d]);
}

// ---------------------------------------------------------------------------------------------
// The translated functions.
// ---------------------------------------------------------------------------------------------

// Typed from 008705c0
/// Reads the byte flag in the global `0x01189184`.
pub fn fn_008705c0(e: &mut Engine) -> u8 {
    e.global::<u8>(0x0118_9184)
}

// Typed from 008705d0
/// An idle-time step: `0086f640`, `Main::OnIdle_UpdateProcessLists` (`0086f890`), `00552570`
/// when the thread setting is above 1, then `0086f670`.
pub fn fn_008705d0(e: &mut Engine, this: Ptr) {
    e.call(0x0086_f640, &args![this]);
    e.call(0x0086_f890, &args![this]);
    if setting_dword(e, SETTING_THREADS) > 1 {
        e.call(0x0055_2570, &args![]);
    }
    e.call(0x0086_f670, &args![this]);
}

// Typed from 00870610
/// An idle-time step: delayed script actions (`005aa720`); with more than one thread, three
/// methods (`0087a710`, `0087a850`, `0087a6f0`) of the object in the global `0x011df1a8`;
/// `007094f0`; `00870680` on the object in `0x011d8a80`; `DebugText::Instance(1)` and its
/// `HandleQueuedPrints`.
pub fn fn_00870610(e: &mut Engine, _this: Ptr) {
    use stage_time::{tail_mark, TailMark};
    e.call(0x005a_a720, &args![]);
    tail_mark(TailMark::DelayedScripts);
    if setting_dword(e, SETTING_THREADS) > 1 {
        for (method, mark) in [
            (0x0087_a710, TailMark::QueueEndInput),
            (0x0087_a850, TailMark::QueueDrain),
            (0x0087_a6f0, TailMark::QueueBeginInput),
        ] {
            let object = e.call(GET_RENDER_QUEUE, &args![]).u32();
            e.call(method, &args![object]);
            tail_mark(mark);
        }
    }
    e.call(0x0070_94f0, &args![]);
    let interface = e.call(GET_INTERFACE, &args![]).u32();
    typed_call!(FAMILY, 0x0087_0680, fn_00870680(e, Ptr::new(interface)));
    let debug_text = e.call(0x00a0_d9e0, &args![1u32]).u32();
    e.call(0x00a0_e770, &args![debug_text]);
}

// Typed from 00870680
/// If the byte at `+0x4cc` is set, closes all support menus (`00706320`) and clears the byte.
pub fn fn_00870680(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0x4cc) != 0 {
        e.call(0x0070_6320, &args![0u32]);
        e.mem.set_u8(this.addr() + 0x4cc, 0);
    }
}

// Typed from 008706b0
/// Picks the frame's draw routine. First copies the three words at `+0x8c` of the root's child
/// into the `+0x1f0` triple of the indexed global 0 (`00870790`), after reading the byte `+0x131`
/// of that object (`00870770`). Then draws the menu-background frame (`008707c0`) when
/// `menu_background` is set and menu `0x3f5` is not visible, otherwise the frame `00870bd0`
/// (byte clear) or `00870a00` (byte set).
///
/// Overridable (`overridable.tsv`): callers reach it with `e.call`.
pub fn fn_008706b0(e: &mut Engine, this: Ptr, target: u32, menu_background: u8, flag: u8) {
    stage_time::point(Point::DrawIn);
    engine_core::draw_thread::finish_at(e, 0x0087_06b0);
    let first = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
    let byte_131 = typed_call!(FAMILY, 0x0087_0770, fn_00870770(e, Ptr::new(first)));
    let root = e.call(GET_ROOT, &args![]).u32();
    let child = e.call(GET_ROOT_CHILD, &args![root]).u32();
    let position = e.call(MEMBER_8C, &args![child]).u32();
    let words = [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ];
    let second = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
    typed_call!(
        FAMILY,
        0x0087_0790,
        fn_00870790(e, Ptr::new(second), words[0], words[1], words[2])
    );
    if menu_background != 0 && !is_menu_visible(e, 0x3f5) {
        typed_call!(FAMILY, 0x0087_07c0, fn_008707c0(e, this, target, byte_131));
    } else if byte_131 == 0 {
        e.call(0x0087_0bd0, &args![this, target, flag]);
    } else {
        typed_call!(FAMILY, 0x0087_0a00, fn_00870a00(e, this, target, flag));
    }
    stage_time::point(Point::DrawOut);
}

// Typed from 00870770
/// The byte at `+0x131`.
pub fn fn_00870770(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x131)
}

// Typed from 00870790
/// Stores three words (a position) at `+0x1f0`, `+0x1f4`, `+0x1f8`.
pub fn fn_00870790(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0x1f0, first);
    e.mem.set_u32(this.addr() + 0x1f4, second);
    e.mem.set_u32(this.addr() + 0x1f8, third);
}

// Typed from 008707c0
/// The draw sequence of a frame with a menu background: resets the render stages `1` to `0x10`,
/// builds the frame (`00872f50`), draws the menu pass (`00874b90`), then, depending on the pipboy
/// menu, either hands the conversation target (`008d80e0`) the first-person accumulator and the
/// root child's sky object and draws the world (`00875110`), or only advances stage `0x16`; then
/// the overlays and `00876850`.
pub fn fn_008707c0(e: &mut Engine, this: Ptr, target: u32, flag: u8) {
    let global_91ac = e.call(GET_IMAGE_SPACE, &args![]).u32();
    let renderer = e.call(GET_RENDERER, &args![]).u32();
    let byte_flag = e.call(0x004d_c310, &args![]).u8();
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    let rendered = if menu != 0 {
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        e.call(0x007f_a950, &args![menu]).u32()
    } else {
        0
    };
    e.call(0x0087_2ad0, &args![this]);
    for stage in 1..0x11u32 {
        mt_both_threads(e, stage);
    }
    e.call(0x0087_1290, &args![this]);
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, flag, byte_flag])
        .u32();
    e.call(
        0x0087_4b90,
        &args![this, global_91ac, renderer, byte_flag, target],
    );
    if setting_dword(e, SETTING_THREADS) > 1 {
        e.call(0x008c_80e0, &args![0u32]);
    }
    mt_both_threads(e, 0x15);
    if !e.call(IS_IN_PIPBOY_MENU, &args![]).bool() {
        mt_both_threads(e, 0x16);
    } else {
        let sky = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
        let root = e.call(GET_ROOT, &args![]).u32();
        let conversation_target = e.call(0x008d_80e0, &args![root]).u32();
        let accumulator = pointer_get(e, this.addr() + MAIN_FIRST_PERSON_ACCUM);
        e.call(0x004a_0fd0, &args![conversation_target, accumulator]);
        e.call(0x0041_fd00, &args![conversation_target, sky]);
        let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
        e.call(0x00b5_e870, &args![indexed, conversation_target]);
        timed(Column::FirstPersonSetup, || {
            e.call(0x0087_4c10, &args![this])
        });
        timed(Column::DrawRest, || {
            e.call(0x0087_5110, &args![this, renderer, rendered, 0u32, frame])
        });
    }
    timed(Column::MenuPass, || e.call(0x0087_5bf0, &args![this]));
    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 && flag == 0 {
        timed(Column::Interface, || {
            e.call(
                0x0087_5fd0,
                &args![this, byte_flag, frame, renderer, target],
            )
        });
        if rendered != 0 {
            e.call(0x0087_61e0, &args![this, rendered, renderer]);
        }
    } else if target != 0 {
        timed(Column::InterfaceTarget, || {
            e.call(0x0087_6830, &args![this, byte_flag, target])
        });
    }
    timed(Column::WindDown, || {
        e.call(
            0x0087_6850,
            &args![this, frame, global_91ac, renderer, 0u32],
        )
    });
}

// Typed from 008709f0
/// Reads the byte flag in the global `0x011f91a4`.
pub fn fn_008709f0(e: &mut Engine) -> u8 {
    e.global::<u8>(0x011f_91a4)
}

/// The test `00870a00` and `00870bd0` make before drawing the world: false when `forced_off` or
/// `other` is set, when `005585e0` of the object from `00705910` is non-zero, or when `00705100`
/// is set.
fn world_draw_enabled(e: &mut Engine, forced_off: bool, other: u8) -> bool {
    if forced_off || other != 0 {
        return false;
    }
    let interface = e.call(0x0070_5910, &args![]).u32();
    if e.call(0x0055_85e0, &args![interface]).u32() != 0 {
        return false;
    }
    e.call(0x0070_5100, &args![]).u8() == 0
}

// Typed from 00870a00
/// The draw sequence of a frame (variant with the byte `+0x131` set): builds the frame
/// (`00872f50`), draws the world through `00873200`, `00874c10`, `00874b50` and `00875110` when
/// `world_draw_enabled` allows it (otherwise only advances stage `0x16`), the overlays, and
/// finishes with `00876850`.
pub fn fn_00870a00(e: &mut Engine, this: Ptr, target: u32, skip_world: u8) {
    let renderer = e.call(GET_RENDERER, &args![]).u32();
    let global_91ac = e.call(GET_IMAGE_SPACE, &args![]).u32();
    let player = e.mem.u32(PLAYER_OBJECT);
    let player_child = e.call(0x0095_0bb0, &args![player, 1u32]).u32();
    let flag_a = e.call(0x0045_6610, &args![player_child]).u8();
    let byte_flag = e.call(0x004d_c310, &args![]).u8();
    e.call(0x00b9_8480, &args![1u32, 1u32]);
    e.call(0x0087_2ad0, &args![this]);
    let accumulator = e.call(0x0087_2b00, &args![this]).u32();
    e.call(0x0087_27d0, &args![this]);
    let accumulator_flag = e.call(0x0087_49b0, &args![this]).u8();
    e.call(0x0087_1290, &args![this]);
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, 0u8, byte_flag])
        .u32();
    let draw_world = world_draw_enabled(e, flag_a != 0, skip_world);
    e.call(
        0x0087_3200,
        &args![this, accumulator, draw_world as u32, 1u32, accumulator_flag],
    );
    // Port-added: the world is drawn (`engine_core::world_drawn`; after the world pass's call at
    // 00870ae8).
    engine_core::world_drawn::world_drawn(e);
    if draw_world {
        timed(Column::FirstPersonSetup, || {
            e.call(0x0087_4c10, &args![this])
        });
        timed(Column::Targets, || {
            e.call(0x0087_4b50, &args![this, frame, byte_flag, 0u32])
        });
        timed(Column::DrawRest, || {
            e.call(
                0x0087_5110,
                &args![this, renderer, 0u32, accumulator, frame],
            )
        });
    } else {
        mt_both_threads(e, 0x16);
    }
    if target != 0 {
        timed(Column::InterfaceTarget, || {
            e.call(0x0087_6830, &args![this, byte_flag, target])
        });
    }
    timed(Column::LightUpdate, || e.call(0x0071_4c20, &args![1u32]));
    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 {
        timed(Column::Interface, || {
            e.call(
                0x0087_5fd0,
                &args![this, byte_flag, frame, renderer, target],
            )
        });
    } else if target != 0 {
        timed(Column::InterfaceTarget, || {
            e.call(0x0087_6830, &args![this, byte_flag, target])
        });
    }
    timed(Column::WindDown, || {
        e.call(
            0x0087_6850,
            &args![this, frame, global_91ac, renderer, 0u32],
        )
    });
}

// Typed from 00871a10
/// The byte value of the game setting at `0x011c74d4`.
pub fn fn_00871a10(e: &mut Engine) -> u8 {
    setting_byte(e, 0x011c_74d4)
}

// Typed from 00871a30
/// The address of the member at `+0x88`.
pub fn fn_00871a30(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + 0x88)
}

/// Builds the four-float value `(0, width_ratio, height_ratio, 0)` and hands it to `00712e60` on
/// the root's child.
fn set_ratio_color(e: &mut Engine, width_ratio: f32, height_ratio: f32) {
    e.with_stack(0x10, |e, color| {
        let at = color.addr();
        color_ctor(e, at, 0.0, width_ratio, height_ratio, 0.0);
        let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
        e.call(SET_COLOR, &args![child, at]);
    });
}

// Typed from 00871a50
/// `Main::UpdateOffscreenInterface`: when in menu mode, one of the byte settings `0x011db2cc` /
/// `0x011d8ba0` is set and a rendered menu is up: creates the offscreen target (`00b6e110`) if it
/// does not exist, unless in the pipboy sets the pipboy's screen texture to 0, and, when the
/// rendered menu is topmost or one of the menus `0x3e9`, `0x3f8`, `0x423` exists, calls slot
/// `0x0c` of the rendered menu with the target. Otherwise runs `Interface::LastMinuteUpdate` when
/// in menu mode.
pub fn main_update_offscreen_interface(e: &mut Engine, _this: Ptr) {
    let enabled = e.call(IS_IN_MENU_MODE, &args![]).bool()
        && (setting_byte(e, 0x011d_b2cc) != 0 || setting_byte(e, 0x011d_8ba0) != 0)
        && e.call(IS_IN_RENDERED_MENU, &args![]).bool();
    if !enabled {
        if e.call(IS_IN_MENU_MODE, &args![]).bool() {
            e.call(LAST_MINUTE_UPDATE, &args![]);
        }
        return;
    }
    with_profile_scope(e, 0xd, 0x1ade, |e| {
        let in_pipboy = e.call(IS_IN_PIPBOY_MENU, &args![]).bool();
        if e.call(IS_IN_MENU_MODE, &args![]).bool() {
            e.call(LAST_MINUTE_UPDATE, &args![]);
        }
        if pointer_get(e, OFFSCREEN_TARGET_POINTER) == 0 {
            let renderer = e.call(GET_RENDERER, &args![]).u32();
            let factory = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
            let target = e
                .call(
                    0x00b6_e110,
                    &args![factory, renderer, 0x2du32, 0u32, 0u32, 0u32],
                )
                .u32();
            e.call(0x0066_b0d0, &args![OFFSCREEN_TARGET_POINTER, target]);
        }
        if !in_pipboy {
            let pipboy = e.call(GET_PIPBOY, &args![]).u32();
            e.call(SET_SCREEN_TEXTURE, &args![pipboy, 0u32]);
        }
        let wanted = e.call(IS_CURRENT_RENDERED_MENU_TOPMOST, &args![]).bool()
            || e.call(GET_MENU_BY_CLASS, &args![0x3e9u32]).u32() != 0
            || e.call(GET_MENU_BY_CLASS, &args![0x3f8u32]).u32() != 0
            || e.call(GET_MENU_BY_CLASS, &args![0x423u32]).u32() != 0;
        if e.call(IS_IN_RENDERED_MENU, &args![]).bool() && wanted {
            let marked = in_pipboy && is_menu_visible(e, 0x3e9);
            let mut reference = 0u32;
            let mut reference_flag = 0u8;
            if marked {
                let menu = e.call(GET_MENU_BY_CLASS, &args![0x3e9u32]).u32();
                reference = e.call(0x0056_c7f0, &args![menu]).u32();
                reference_flag = e.call(0x0045_6610, &args![reference]).u8();
                e.call(0x0045_0f90, &args![reference, 1u32]);
            }
            let rendered_menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
            let target = pointer_get(e, OFFSCREEN_TARGET_POINTER);
            e.vcall(rendered_menu, 0x0c, &args![target, 1u32, 0u32]);
            if marked {
                e.call(0x0045_0f90, &args![reference, reference_flag as u32]);
            }
        }
    });
}

// Typed from 00871c90
/// `Main::SetActive`: with the byte setting `0x011deed8` set, `active` becomes 1. When the
/// controls object exists, clears keystrokes, polls and clears the user actions; enables
/// (active) or disables the timer at `0x011f6394`; stores `active` at `+0x03`.
pub fn main_set_active(e: &mut Engine, this: Ptr, active: u8) {
    let mut active = active;
    if setting_byte(e, 0x011d_eed8) != 0 {
        active = 1;
    }
    if e.call(CONTROLS_GET_INSTANCE, &args![]).u32() != 0 {
        for method in [
            CONTROLS_CLEAR_KEYSTROKES,
            CONTROLS_POLL,
            CONTROLS_CLEAR_USER_ACTIONS,
        ] {
            let controls = e.call(CONTROLS_GET_INSTANCE, &args![]).u32();
            e.call(method, &args![controls]);
        }
    }
    if active != 0 {
        e.call(TIMER_ENABLE, &args![0x011f_6394u32]);
    } else {
        e.call(TIMER_DISABLE, &args![0x011f_6394u32]);
    }
    e.mem.set_u8(this.addr() + MAIN_GAME_ACTIVE, active);
}

// Typed from 00871d10
/// False unless `GetActiveWindow()` is the window at `+0x08`, the game is in menu mode and
/// `00711e00` of the controls object is non-zero. Then, unless menu `0x41e` is on top, calls
/// `00703080` with the two ints divided by the display's width / height as floats; with menu
/// `0x41e` on top calls `00706230(x, y)`. Returns true.
pub fn fn_00871d10(e: &mut Engine, this: Ptr, x: i32, y: i32) -> bool {
    let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &args![]).u32();
    if window != e.mem.u32(this.addr() + MAIN_WINDOW) {
        return false;
    }
    if !e.call(IS_IN_MENU_MODE, &args![]).bool() {
        return false;
    }
    let controls = e.call(CONTROLS_GET_INSTANCE, &args![]).u32();
    if e.call(0x0071_1e00, &args![controls]).u32() == 0 {
        return false;
    }
    if !e.call(IS_TOP_MENU_ID, &args![0x41eu32]).bool() {
        let height = e.call(0x004d_c200, &args![]).i32();
        let fraction_y = to_float(f64::from(y) / f64::from(height));
        let width = e.call(0x004d_c1f0, &args![]).i32();
        let fraction_x = to_float(f64::from(x) / f64::from(width));
        e.call(0x0070_3080, &args![fraction_x, fraction_y]);
    } else {
        e.call(0x0070_6230, &args![x, y]);
    }
    true
}

// Typed from 00871dc0
/// `Main::RenderMenuBackground`: needs the player object (`0x011dea3c`) to pass `008d6f30` and
/// to return a non-zero from its vtable slot `0x1d0`. Marks the `Main` object as rendering the
/// menu, re-creates the menu-background target (`00b6e110`), and when its width or height differs
/// from the renderer group's sets the root child's value to the (clamped) size ratios; draws the
/// frame through `008706b0`; while menu `0x40c` is visible and `004a4040` holds, accumulates the
/// rendered menu's scene (`00b6bee0`, `00b6c0d0`); and restores the state.
pub fn main_render_menu_background(e: &mut Engine, this: Ptr) {
    engine_core::draw_thread::finish_at(e, 0x0087_1dc0);
    with_profile_scope(e, 0xd, 0x1c19, |e| {
        let player = e.mem.u32(PLAYER_OBJECT);
        if e.call(0x008d_6f30, &args![player]).u32() == 0
            || e.vcall(player, 0x1d0, &args![]).u32() == 0
        {
            return;
        }
        let saved_flag = e.global::<u8>(0x011a_d884);
        e.set_global(0x011a_d884, 1u8);
        e.mem.set_u8(this.addr() + MAIN_RENDERING_MENU, 1);
        let renderer = e.call(GET_RENDERER, &args![]).u32();
        e.call(0x004a_0370, &args![renderer]);
        e.call(TILE_LOCK, &args![]);
        let system = e.call(GET_MT_SYSTEM, &args![]).u32();
        e.call(MT_BEGIN_FRAME, &args![system]);

        if pointer_get(e, MENU_TARGET_POINTER) != 0 {
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let factory = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
            e.call(0x00b6_da10, &args![factory, target]);
        }
        let renderer = e.call(GET_RENDERER, &args![]).u32();
        let factory = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
        let new_target = e
            .call(
                0x00b6_e110,
                &args![factory, renderer, 6u32, 0u32, 0u32, 0u32],
            )
            .u32();
        e.call(0x0066_b0d0, &args![MENU_TARGET_POINTER, new_target]);

        let renderer = e.call(GET_RENDERER, &args![]).u32();
        let group = e.vcall(renderer, 0xc8, &args![]).u32();
        let target = pointer_get(e, MENU_TARGET_POINTER);
        let target_width = typed_call!(FAMILY, 0x0087_2370, fn_00872370(e, Ptr::new(target), 0));
        let group_width = e.vcall(group, 0x8c, &args![0u32]).u32();
        let mut changed = group_width != target_width;
        if !changed {
            let renderer = e.call(GET_RENDERER, &args![]).u32();
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_height =
                typed_call!(FAMILY, 0x0087_23d0, fn_008723d0(e, Ptr::new(target), 0));
            let group_height = e.vcall(group, 0x90, &args![0u32]).u32();
            changed = group_height != target_height;
        }
        if changed {
            let renderer = e.call(GET_RENDERER, &args![]).u32();
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_width =
                typed_call!(FAMILY, 0x0087_2370, fn_00872370(e, Ptr::new(target), 0));
            let group_width = e.vcall(group, 0x8c, &args![0u32]).u32();
            let ratio = to_float(f64::from(group_width) / f64::from(target_width));
            let width_ratio = e.call(FLOAT_HELPER_B, &args![ratio, 1.0f32]).f32();
            let renderer = e.call(GET_RENDERER, &args![]).u32();
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_height =
                typed_call!(FAMILY, 0x0087_23d0, fn_008723d0(e, Ptr::new(target), 0));
            let group_height = e.vcall(group, 0x90, &args![0u32]).u32();
            let ratio = to_float(f64::from(group_height) / f64::from(target_height));
            let height_ratio = e.call(FLOAT_HELPER_B, &args![ratio, 1.0f32]).f32();
            set_ratio_color(e, width_ratio, height_ratio);
        } else if e.global::<u8>(0x011f_9426) != 0 {
            let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
            e.call(SET_COLOR, &args![child, 0x011a_d840u32]);
        }

        let interface = e.call(GET_INTERFACE, &args![]).u32();
        let image_space = e.call(0x0071_8ab0, &args![interface]).u32();
        let modifier = e.call(0x005d_2860, &args![]).u32();
        e.call(0x0052_9c90, &args![modifier]);
        if image_space != 0 {
            e.call(0x0052_99a0, &args![image_space, 1.0f32, 0u32]);
            e.call(0x0086_fd90, &args![this, 0u32]);
        }
        let mut in_pipboy = e.call(IS_IN_PIPBOY_MENU, &args![]).u8();
        if is_menu_visible(e, 0x3f5) {
            in_pipboy = 0;
        }
        let target = pointer_get(e, MENU_TARGET_POINTER);
        e.call(0x0087_06b0, &args![this, target, 0u32, in_pipboy as u32]);

        if is_menu_visible(e, 0x40c) && e.call(0x004a_4040, &args![]).bool() {
            // 004a0eb0 builds a 0xc8-byte object (its base 00a69400 fills 0x90 bytes, then
            // +0x90, +0xbc, +0xc0 and the pointer at +0xc4); the exe keeps it at EBP-0xec
            // (`EBP + 0xffffff14`) of 00871dc0.
            e.with_stack(0xc8, |e, guard| {
                let at = guard.addr();
                e.call(0x004a_0eb0, &args![at, 0u32]);
                let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
                let scene = e.call(0x008b_6200, &args![menu]).u32();
                e.call(0x0041_fd00, &args![at, scene]);
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                e.call(0x004a_0fd0, &args![at, accumulator]);
                let indexed = e.call(INDEXED_GLOBAL, &args![1u32]).u32();
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                e.call(0x004a_1020, &args![accumulator, indexed]);
                let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
                let cell = e.call(0x0055_85e0, &args![menu]).u32();
                e.call(0x00b6_bee0, &args![scene, cell, at]);
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                e.call(0x00b6_c0d0, &args![scene, accumulator, 0u32]);
                e.call(0x004a_0fd0, &args![at, 0u32]);
                e.call(0x004a_0f60, &args![at]);
            });
        }
        if image_space != 0 {
            e.call(0x0052_9c90, &args![image_space]);
            e.call(0x0086_fd90, &args![this, 0u32]);
        }
        mt_both_threads(e, 0x17);
        let system = e.call(GET_MT_SYSTEM, &args![]).u32();
        e.call(MT_END_FRAME, &args![system]);
        e.set_global(0x011d_ea29, 1u8);
        e.with_stack(0x10, |e, color| {
            let at = color.addr();
            color_ctor(e, at, 0.0, 1.0, 1.0, 0.0);
            let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
            e.call(SET_COLOR, &args![child, at]);
        });
        e.call(TILE_UNLOCK, &args![]);
        let renderer = e.call(GET_RENDERER, &args![]).u32();
        e.call(0x004a_03c0, &args![renderer]);
        e.mem.set_u8(this.addr() + MAIN_RENDERING_MENU, 0);
        e.set_global(0x011a_d884, saved_flag);
    });
}

// Typed from 00872370
/// Slot `0x94` of the object held by the `NiPointer` at `this + 0x30 + 4 * index` (the width the
/// callers compare with the display's), 0 when the pointer is empty.
pub fn fn_00872370(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let object = pointer_get(e, this.addr() + 0x30 + 4 * index);
    if object != 0 {
        e.vcall(object, 0x94, &args![]).u32()
    } else {
        0
    }
}

// Typed from 008723d0
/// Slot `0x98` of the object held by the `NiPointer` at `this + 0x30 + 4 * index` (the height the
/// callers compare with the display's), 0 when the pointer is empty.
pub fn fn_008723d0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let object = pointer_get(e, this.addr() + 0x30 + 4 * index);
    if object != 0 {
        e.vcall(object, 0x98, &args![]).u32()
    } else {
        0
    }
}

// Typed from 00872430
/// Reads the text file named by two strings (`directory` then `name`, joined into a 260-byte
/// buffer, opened with the mode string at `0x01082cb8`) line by line, up to 512 bytes a line. A
/// line that does not start with `#` and is longer than one character loses a trailing newline
/// and is looked up (`00462f40`) in the object in the global `0x011c3f2c`; a hit is passed to
/// `00471d00` with 1. Returns 1 if any line hit.
pub fn fn_00872430(e: &mut Engine, _this: Ptr, directory: u32, name: u32) -> u8 {
    let mut found = 0u8;
    e.with_stack(0x104, |e, path| {
        let path = path.addr();
        e.call(0x0040_6d30, &args![path, 0x104u32, directory]);
        e.call(0x0040_6d50, &args![path, 0x104u32, name]);
        let file = e.call(0x00ec_9a47, &args![path, 0x0108_2cb8u32]).u32();
        if file == 0 {
            return;
        }
        e.with_stack(0x200, |e, line| {
            let line = line.addr();
            while e.call(0x00ec_c104, &args![line, 0x200u32, file]).u32() != 0 {
                let length = e.call(0x0044_a670, &args![line]).u32();
                if e.mem.i8(line) as i32 != 0x23 && length > 1 {
                    if e.mem.i8(line + length - 1) as i32 == 0xa {
                        e.mem.set_u8(line + length - 1, 0);
                    }
                    let list = e.mem.u32(0x011c_3f2c);
                    let entry = e.call(0x0046_2f40, &args![list, line]).u32();
                    if entry != 0 {
                        e.call(0x0047_1d00, &args![entry, 1u32]);
                        found = 1;
                    }
                }
            }
        });
        e.call(0x00ec_9907, &args![file]);
    });
    found
}

/// The window resize of `00872570`: a rectangle `(0, 0, width, height)` (`0x0118947c`,
/// `0x01189480`) is grown for the window style and the window set to it.
fn resize_window_to_display(e: &mut Engine) {
    e.with_stack(0x10, |e, rect| {
        let rect = rect.addr();
        e.mem.set_i32(rect, 0);
        e.mem.set_i32(rect + 4, 0);
        let width = e.call(0x004d_c1f0, &args![]).u32();
        e.mem.set_u32(rect + 8, width);
        let height = e.call(0x004d_c200, &args![]).u32();
        e.mem.set_u32(rect + 12, height);
        let main_object = e.mem.u32(MAIN_OBJECT);
        let window = e.mem.u32(main_object + MAIN_WINDOW);
        let style = e
            .call(IMPORT_GET_WINDOW_LONG, &args![window, -0x10i32])
            .u32();
        e.call(
            IMPORT_ADJUST_WINDOW_RECT_EX,
            &args![rect, style, 0u32, 0u32],
        );
        let left = e.mem.i32(rect);
        let top = e.mem.i32(rect + 4);
        let right = e.mem.i32(rect + 8);
        let bottom = e.mem.i32(rect + 12);
        let main_object = e.mem.u32(MAIN_OBJECT);
        let window = e.mem.u32(main_object + MAIN_WINDOW);
        // As compiled: X = left, Y = bottom, cx = right - left, cy = top - bottom.
        e.call(
            IMPORT_SET_WINDOW_POS,
            &args![
                window,
                0u32,
                left,
                bottom,
                right.wrapping_sub(left),
                top.wrapping_sub(bottom),
                0u32
            ],
        );
    });
}

// Typed from 00872570
/// Frame housekeeping, cdecl; always returns 1. With `release` set: waits until `0086bdf0` is
/// true (sleeping `0040fca0(5)` between checks), stops the movie player and clears the cell
/// slots' out values, calls `Main::KillMenuBGTexture` (`00877430`), and resizes the window when
/// `00446e10`. Without it: `00bad4a0` when the byte `0x011f941e` is set, and the water system
/// calls when `005d2a40`.
pub fn fn_00872570(e: &mut Engine, release: u8) -> u8 {
    if release != 0 {
        while !e.call(0x0086_bdf0, &args![]).bool() {
            e.call(0x0040_fca0, &args![5u32]);
        }
        let movie_player = e.mem.u32(0x0126_fac4);
        if e.call(0x00ec_17c0, &args![movie_player]).bool() {
            e.call(0x00ec_29b0, &args![movie_player]);
            e.call(0x00ec_1800, &args![movie_player]);
        }
        let movie_player = e.mem.u32(0x0126_fac4);
        if typed_call!(FAMILY, 0x0087_2780, fn_00872780(e, Ptr::new(movie_player))) != 0 {
            e.call(0x00ec_25e0, &args![movie_player]);
        }
        let accumulator = e.call(0x00b4_f5c0, &args![]).u32();
        if accumulator != 0 {
            e.call(0x00b6_31d0, &args![accumulator]);
        }
        let world = e.mem.u32(WORLD_OBJECT);
        let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
        let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid))
            .into_ret()
            .i32();
        for x in 0..size {
            for y in 0..size {
                let world = e.mem.u32(WORLD_OBJECT);
                let slot = e.call(0x0045_7050, &args![world, x, y]).u32();
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    let (first, second) = e.with_stack(8, |e, out| {
                        let at = out.addr();
                        e.call(0x0054_77f0, &args![cell, at, at + 4]);
                        (e.mem.u32(at), e.mem.u32(at + 4))
                    });
                    if first != 0 && second != 0 && e.mem.u32(second + 4) != 0 {
                        e.mem.set_u32(second + 4, 0);
                    }
                }
            }
        }
        let main_object = e.mem.u32(MAIN_OBJECT);
        e.call(0x0087_7430, &args![main_object]);
        if e.call(0x0044_6e10, &args![]).bool() {
            resize_window_to_display(e);
        }
    } else {
        if e.global::<u8>(0x011f_941e) != 0 {
            e.call(0x00ba_d4a0, &args![]);
        }
        let world = e.mem.u32(WORLD_OBJECT);
        if e.call(0x0070_ec90, &args![world]).u32() != 0 && e.call(0x005d_2a40, &args![]).bool() {
            let world = e.mem.u32(WORLD_OBJECT);
            let water = e.call(0x0070_ec90, &args![world]).u32();
            e.call(0x004e_6620, &args![water, 1u32, 0u32]);
            let world = e.mem.u32(WORLD_OBJECT);
            let water = e.call(0x0070_ec90, &args![world]).u32();
            e.call(0x004e_65d0, &args![water]);
        }
    }
    1
}

// Typed from 00872780
/// True when the object at `+0x0c` exists and `008727b0` holds for it.
pub fn fn_00872780(e: &mut Engine, this: Ptr) -> u8 {
    let inner = e.mem.u32(this.addr() + 0x0c);
    if inner != 0 {
        typed_call!(FAMILY, 0x0087_27b0, fn_008727b0(e, Ptr::new(inner)))
    } else {
        0
    }
}

// Typed from 008727b0
/// True when the word at `+0x20` is non-zero.
pub fn fn_008727b0(e: &mut Engine, this: Ptr) -> u8 {
    (e.mem.u32(this.addr() + 0x20) != 0) as u8
}

// Typed from 00872930
/// Stores the byte in the global `0x011c7a59` (cdecl).
pub fn fn_00872930(e: &mut Engine, value: u8) {
    e.set_global(0x011c_7a59, value);
}

// Typed from 00872940
/// The draw sequence of a frame that only needs the interface: builds the frame (`00872f50`),
/// draws the menu pass (`00874b90`), calls the update routine of each visible menu (`0x41e` to
/// `00709ae0`, `0x3f6` to `00709af0`, `0x438` to `00709b00`, `0x439` to `00709b10`, `0x43a` to
/// `00709b20`, `0x43b` to `00709b30`, `0x432` to `007948d0`), finishes with `00876850`, and calls
/// `007c9ca0` when menu `0x424` is visible.
pub fn fn_00872940(e: &mut Engine, this: Ptr, target: u32) {
    let renderer = e.call(GET_RENDERER, &args![]).u32();
    let global_91ac = e.call(GET_IMAGE_SPACE, &args![]).u32();
    let byte_flag = e.call(0x004d_c310, &args![]).u8();
    e.call(0x0087_2ad0, &args![this]);
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, 0u8, byte_flag])
        .u32();
    e.call(
        0x0087_4b90,
        &args![this, global_91ac, renderer, byte_flag, target],
    );
    for (menu, update) in [
        (0x41eu32, 0x0070_9ae0u32),
        (0x3f6, 0x0070_9af0),
        (0x438, 0x0070_9b00),
        (0x439, 0x0070_9b10),
        (0x43a, 0x0070_9b20),
        (0x43b, 0x0070_9b30),
        (0x432, 0x0079_48d0),
    ] {
        if is_menu_visible(e, menu) {
            e.call(update, &args![]);
        }
    }
    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 {
        e.call(
            0x0087_5fd0,
            &args![this, byte_flag, frame, renderer, target],
        );
    } else if target != 0 {
        e.call(0x0087_6830, &args![this, byte_flag, target]);
    }
    e.call(
        0x0087_6850,
        &args![this, frame, global_91ac, renderer, 0u32],
    );
    if is_menu_visible(e, 0x424) {
        e.call(0x007c_9ca0, &args![]);
    }
}

// Typed from 00872e00
/// Constructor of `HighActorCuller` (RTTI `.?AVHighActorCuller@@`, vtable `0x01082cc0`): the
/// base constructor `005d8b10`, the vtable, the embedded `BSFadeNodeCuller` at `+0x08`
/// (`00872ea0`) and three members at `+0x98`, `+0x9c`, `+0xa0` (`00633c90` with 0). Returns
/// `this`.
pub fn fn_00872e00(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x005d_8b10, &args![this]);
    e.mem.set_u32(this.addr(), 0x0108_2cc0);
    typed_call!(
        FAMILY,
        0x0087_2ea0,
        fn_00872ea0(e, Ptr::new(this.addr() + 0x08), 0)
    );
    for offset in [0x98, 0x9c, 0xa0] {
        e.call(0x0063_3c90, &args![this.addr() + offset, 0u32]);
    }
    this
}

// Typed from 00872ea0
/// Constructor of `BSFadeNodeCuller` (RTTI `.?AVBSFadeNodeCuller@@`, vtable `0x01082ccc`): the
/// base constructor `00a69400` with `size`, then the vtable. Returns `this`.
pub fn fn_00872ea0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.call(0x00a6_9400, &args![this, size]);
    e.mem.set_u32(this.addr(), 0x0108_2ccc);
    this
}

// Typed from 00872ed0
/// `NiCullingProcess::AppendVirtual`: the body is a single `DebugBreak()`; the one stack
/// argument is not read.
pub fn ni_culling_process_append_virtual(e: &mut Engine, _this: Ptr, _unused_0: u32) {
    e.call(IMPORT_DEBUG_BREAK, &args![]);
}

// Typed from 00872ef0
/// `BSFadeNodeCuller::GetRTTI`: the address `0x01201f7c`.
pub fn bs_fade_node_culler_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_1f7c
}

// Typed from 00872f00
/// `BSFadeNodeCuller::_scalar_deleting_destructor_`: runs the destructor body (`00872f30`) and,
/// with bit 0 of `flags` set, frees the object (`00401030`, cdecl). Returns `this`.
pub fn bs_fade_node_culler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0087_2f30, fn_00872f30(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00872f30
/// Destructor body of `BSFadeNodeCuller` (inferred from its caller): the base destructor
/// `00a693e0`.
pub fn fn_00872f30(e: &mut Engine, this: Ptr) {
    e.call(0x00a6_93e0, &args![this]);
}

// Typed from 008731a0
/// Cdecl float helper: the smaller of `value` and `limit` (`limit` when they are equal or
/// unordered), returned as a double in `ST0`.
pub fn fn_008731a0(_e: &mut Engine, value: f64, limit: f32) -> f64 {
    if f64::from(limit) > value {
        value
    } else {
        f64::from(limit)
    }
}

// Typed from 008731d0
/// If the `NiPointer` at `+0x20` holds an object, passes it to `006e5cc0` on the member at
/// `+0x08`.
pub fn fn_008731d0(e: &mut Engine, this: Ptr) {
    if pointer_get(e, this.addr() + 0x20) != 0 {
        e.call(0x006e_5cc0, &args![this.addr() + 0x08, this.addr() + 0x20]);
    }
}

// Typed from 00874b90
/// If the `NiPointer` global `0x011ded3c` holds a target: draws it into the image-space pass
/// (`00b97550` on the first stack word, with `0x22`, the second word, the target, `mask` unless
/// `skip_mask` is set, 0 and 1). `this` is not read.
pub fn fn_00874b90(e: &mut Engine, _this: Ptr, first: u32, second: u32, skip_mask: u8, mask: u32) {
    if pointer_get(e, MENU_TARGET_POINTER) != 0 {
        e.call(0x00b9_8380, &args![7u32, 1u32]);
        e.call(0x00b9_7fa0, &args![0u32, 1u32]);
        let mask = if skip_mask != 0 { 0 } else { mask };
        let target = pointer_get(e, MENU_TARGET_POINTER);
        e.call(
            0x00b9_7550,
            &args![first, 0x22u32, second, target, mask, 0u32, 1u32],
        );
        e.call(0x0071_4ae0, &args![1u32]);
        e.call(0x004e_ced0, &args![1u32]);
    }
}

// Typed from 008750e0
/// Stores three words (a position) at `+0x1e4`, `+0x1e8`, `+0x1ec`.
pub fn fn_008750e0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0x1e4, first);
    e.mem.set_u32(this.addr() + 0x1e8, second);
    e.mem.set_u32(this.addr() + 0x1ec, third);
}

// Typed from 00875bd0
/// The object held by the `NiPointer` at `this + 0xf4 + index * 4`.
pub fn fn_00875bd0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    pointer_get(e, this.addr() + 0xf4 + index * 4)
}

// Typed from 00876810
/// `00456630(this, 0x800)`: a flag query on the node with the mask `0x800`.
pub fn fn_00876810(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x800u32)
    )
    .into_ret()
    .u8()
}

// Typed from 00876850
/// The wind-down of the frame: gives `object` (if set) to `00642890`, finishes the root's child
/// (`00ba9420`), returns `render_target` (if set) to the object `004a0ea0` returns
/// (`00b6da10`), resets the accumulators (`+0x88` with `00b65660`, `+0x94` with `00b630c0`) and
/// the shader state (`00b540b0`, `00b4f510`), returns the rendered texture borrowed from `water`
/// (`004ebbc0` with 4, `00876a00`), calls the stdcall slots `0x1a0` and `0x190` of the object
/// `004dc020` returns for the one of `004a0e90` and, when the `NiPointer` global `0x011fa008`
/// holds a value, builds a `0x30`-byte object with it and drops the pointer. The third stack
/// word is not read.
pub fn fn_00876850(
    e: &mut Engine,
    this: Ptr,
    render_target: u32,
    water: u32,
    _unused_2: u32,
    object: u32,
) {
    engine_core::draw_thread::finish_at(e, 0x0087_6850);
    let this_addr = this.addr();
    let root = e.call(GET_ROOT, &args![]).u32();
    e.call(GET_SCENE_TARGET, &args![root]);
    if object != 0 {
        e.call(0x0064_2890, &args![object]);
    }
    let child = e.call(GET_ROOT_CHILD, &args![root]).u32();
    e.call(0x00ba_9420, &args![child]);
    if render_target != 0 {
        let factory = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
        e.call(0x00b6_da10, &args![factory, render_target]);
    }
    let accumulator = pointer_get(e, this_addr + MAIN_WORLD_ACCUM);
    e.call(0x00b6_5660, &args![accumulator]);
    let accumulator = pointer_get(e, this_addr + 0x94);
    e.call(0x00b6_30c0, &args![accumulator]);
    e.call(0x00b5_40b0, &args![]);
    e.call(0x00b4_f510, &args![]);
    let borrowed = e.call(0x004e_bbc0, &args![water, 4u32]).u32();
    e.call(0x0087_6a00, &args![borrowed]);
    if e.global::<u8>(0x011f_9440) != 0 {
        e.call(0x00ba_d4a0, &args![]);
    }
    let decal = e.call(GET_RENDER_DEVICE, &args![]).u32();
    let device = e.call(0x004d_c020, &args![decal]).u32();
    e.vcall(device, 0x1a0, &args![0u32]);
    e.vcall(device, 0x190, &args![0u32, 0u32, 0u32, 0u32]);
    if e.call(0x0068_3a60, &args![]).u32() != 0 {
        e.call(0x0071_4900, &args![]);
    }
    if pointer_get(e, 0x011f_a008) != 0 {
        let memory = e.call(ALLOCATE_OBJECT, &args![0x30u32]).u32();
        if memory != 0 {
            let held = pointer_get(e, 0x011f_a008);
            let first_value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this_addr));
            let second_value =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_addr));
            e.call(
                0x004d_61b0,
                &args![
                    memory,
                    second_value,
                    first_value,
                    held,
                    0x0108_2d28u32,
                    0x8000_0000u32,
                    0x8000_0000u32,
                    0x320u32,
                    0x258u32
                ],
            );
        }
        e.call(NI_POINTER_ASSIGN, &args![0x011f_a008u32, 0u32]);
    }
    e.call(0x00b9_88e0, &args![]);
}

// Typed from 00876a70
/// Cdecl. Reads the "Installed Path" value (name at `0x01082d38`) of the game's machine
/// registry key (`0x01082d48`): `RegOpenKeyExA` (import slot `0x00fdf00c`, key
/// `0x80000002`, access 1), `RegQueryValueExA` (`0x00fdf008`, into `buffer` with `size` as
/// the in/out size) and `RegCloseKey` (`0x00fdf004`). The key handle is closed even when the
/// open failed.
pub fn fn_00876a70(e: &mut Engine, buffer: u32, size: u32) {
    e.with_stack(0x10, |e, cells| {
        let cells = cells.addr();
        let handle = cells;
        let size_cell = cells + 4;
        e.mem.set_u32(size_cell, size);
        let status = e
            .call(
                0x00fd_f00c,
                &args![0x8000_0002u32, 0x0108_2d48u32, 0u32, 1u32, handle],
            )
            .u32();
        if status == 0 {
            let key = e.mem.u32(handle);
            e.call(
                0x00fd_f008,
                &args![key, 0x0108_2d38u32, 0u32, 0u32, buffer, size_cell],
            );
        }
        let key = e.mem.u32(handle);
        e.call(0x00fd_f004, &args![key]);
    });
}

// Typed from 00876d20
/// `Main_InitArchive`: initialises the archive manager from the game settings: `00af43a0` (a
/// byte setting, two strings, `0x200000`), `00af4460` (a byte setting), `00af4470` (three integer
/// settings), `00af4490` (a byte setting and a string), then
/// `ArchiveManager::OpenMasterArchives` (`00af4550`).
pub fn main_init_archive(e: &mut Engine) {
    let first = e.call(GET_POOLED_TEXT, &args![0x011d_eb94u32]).u32();
    let second = e.call(GET_POOLED_TEXT, &args![0x011c_4030u32]).u32();
    let flag = setting_byte(e, 0x011d_ee3c);
    e.call(0x00af_43a0, &args![flag, second, first, 0x20_0000u32]);
    let flag = setting_byte(e, 0x011d_ebdc);
    e.call(0x00af_4460, &args![flag]);
    let a = setting_dword(e, 0x011d_ec40) as u32;
    let b = setting_dword(e, 0x011d_eaa0) as u32;
    let c = setting_dword(e, 0x011d_eb24) as u32;
    e.call(0x00af_4470, &args![c, b, a]);
    let text = e.call(GET_POOLED_TEXT, &args![0x011d_ec68u32]).u32();
    let flag = setting_byte(e, 0x011d_ec4c);
    e.call(0x00af_4490, &args![flag, text]);
    e.call(0x00af_4550, &args![]);
}

/// The data handler global `0x011c3f2c`.
fn data_handler(e: &Engine) -> u32 {
    e.global(0x011c_3f2c)
}

/// The string `00403df0` returns for the setting at `setting`.
fn pooled_text(e: &mut Engine, setting: u32) -> u32 {
    e.call(GET_POOLED_TEXT, &args![setting]).u32()
}

/// Whether the string at `text` is not empty (its first byte, signed).
fn text_not_empty(e: &Engine, text: u32) -> bool {
    e.mem.i8(text) != 0
}

/// Stores the position `(x << 12) + d, (y << 12) + d, 0` (with `d` the double at `0x01016968`)
/// as floats at `position`.
fn place_at_cell_coordinates(e: &mut Engine, position: u32, x: i32, y: i32) {
    let bias: f64 = e.global(0x0101_6968);
    e.mem.set_f32(position, to_float(f64::from(x << 12) + bias));
    e.mem
        .set_f32(position + 4, to_float(f64::from(y << 12) + bias));
    e.mem.set_f32(position + 8, 0.0);
}

/// The log message of `main_init_start_cell` when no start cell was found.
fn report_missing_start_cell(e: &mut Engine) {
    let cell_text = pooled_text(e, 0x011d_ed5c);
    if cell_text != 0 && {
        let text = pooled_text(e, 0x011d_ed5c);
        text_not_empty(e, text)
    } {
        let text = pooled_text(e, 0x011d_ed5c);
        e.call(0x005b_5e40, &args![0x0108_2e94u32, text]);
        return;
    }
    let space_text = pooled_text(e, 0x011d_ee8c);
    let usable = space_text != 0
        && pooled_text(e, 0x011d_ebc4) != 0
        && {
            let text = pooled_text(e, 0x011d_ee8c);
            text_not_empty(e, text)
        }
        && {
            let text = pooled_text(e, 0x011d_ebc4);
            text_not_empty(e, text)
        };
    if !usable {
        e.call(0x005b_5e40, &args![0x0108_2dccu32]);
        return;
    }
    let name_text = pooled_text(e, 0x011d_eb48);
    if name_text != 0 && {
        let text = pooled_text(e, 0x011d_eb48);
        text_not_empty(e, text)
    } {
        let name = pooled_text(e, 0x011d_eb48);
        let coords = pooled_text(e, 0x011d_ebc4);
        let space = pooled_text(e, 0x011d_ee8c);
        e.call(0x005b_5e40, &args![0x0108_2e50u32, space, coords, name]);
    } else {
        let coords = pooled_text(e, 0x011d_ebc4);
        let space = pooled_text(e, 0x011d_ee8c);
        e.call(0x005b_5e40, &args![0x0108_2e00u32, space, coords]);
    }
}

// Typed from 00876dd0
/// `Main_InitStartCell`: finds the cell the game starts in and puts the player there. Cdecl:
/// `cell_name` (an editor id string or 0) and `position` (three floats it fills in).
pub fn main_init_start_cell(e: &mut Engine, cell_name: u32, position: u32) {
    let mut cell = 0u32;
    let mut message_wanted = true;
    let mut run = true;
    let named = cell_name != 0 && e.call(0x0044_a670, &args![cell_name]).u32() != 0;
    let by_setting = named || {
        let text = pooled_text(e, 0x011d_ed5c);
        e.call(0x00ec_6130, &args![text]).u32() != 0
    };
    if by_setting {
        let named_again = cell_name != 0 && e.call(0x0044_a670, &args![cell_name]).u32() != 0;
        if named_again {
            let handler = data_handler(e);
            cell = e.call(0x0046_1ae0, &args![handler, cell_name]).u32();
        } else {
            let text = pooled_text(e, 0x011d_ed5c);
            let parsed = e.call(0x0046_4f30, &args![text, 0u32]).u32();
            let handler = data_handler(e);
            cell = e.call(0x0046_1ae0, &args![handler, parsed]).u32();
        }
        if cell == 0 {
            e.with_stack(0x10, |e, outputs| {
                let out_x = outputs.addr();
                let out_y = outputs.addr() + 4;
                e.mem.set_u32(out_x, 0);
                e.mem.set_u32(out_y, 0);
                let text = pooled_text(e, 0x011d_ed5c);
                let parsed = e.call(0x0046_4f30, &args![text, 0u32]).u32();
                let handler = data_handler(e);
                let space = e
                    .call(0x0046_1cf0, &args![handler, parsed, out_x, out_y])
                    .u32();
                if space != 0 {
                    let world = e.mem.u32(WORLD_OBJECT);
                    e.call(0x0045_8200, &args![world, space]);
                    let x = e.mem.i32(out_x);
                    let y = e.mem.i32(out_y);
                    place_at_cell_coordinates(e, position, x, y);
                    let world = e.mem.u32(WORLD_OBJECT);
                    e.call(0x0045_4450, &args![world, position]);
                    let handler = data_handler(e);
                    let x = e.mem.u32(out_x);
                    let y = e.mem.u32(out_y);
                    cell = e
                        .call(0x0046_1c20, &args![handler, x, y, space, 0u32])
                        .u32();
                    run = false;
                }
            });
        }
    } else {
        let space_text = pooled_text(e, 0x011d_ee8c);
        if e.call(0x00ec_6130, &args![space_text]).u32() != 0 && {
            let coords_text = pooled_text(e, 0x011d_ebc4);
            e.call(0x00ec_6130, &args![coords_text]).u32() != 0
        } {
            let text = pooled_text(e, 0x011d_ee8c);
            let parsed = e.call(0x0046_4f30, &args![text, 0u32]).u32();
            let x = e.call(0x00ec_a6d3, &args![parsed]).u32();
            let text = pooled_text(e, 0x011d_ebc4);
            let parsed = e.call(0x0046_4f30, &args![text, 0u32]).u32();
            let y = e.call(0x00ec_a6d3, &args![parsed]).u32();
            let handler = data_handler(e);
            let list = e.call(0x0046_0140, &args![handler]).u32();
            let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let mut world_space = e.mem.u32(link);
            let handler = data_handler(e);
            let mut current = e.call(0x0046_0140, &args![handler]).u32();
            while current != 0 {
                if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, current))
                    .into_ret()
                    .u8()
                    != 0
                {
                    break;
                }
                let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                let candidate = e.mem.u32(link);
                let wanted = pooled_text(e, 0x011d_eb48);
                let name = e.vcall(candidate, 0x130, &args![]).u32();
                if e.call(0x0040_4dc0, &args![name, wanted]).u32() == 0 {
                    world_space = candidate;
                    break;
                }
                current = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current));
            }
            if world_space != 0 {
                cell = e.call(0x0058_5b30, &args![world_space, x, y]).u32();
                if cell == 0 {
                    let handler = data_handler(e);
                    cell = e
                        .call(0x0046_1c20, &args![handler, x, y, world_space, 1u32])
                        .u32();
                }
            }
        } else {
            message_wanted = false;
            run = false;
        }
    }
    if !run {
        return;
    }
    if cell != 0 {
        if e.call(0x0042_5fd0, &args![cell]).u8() != 0 {
            let world = e.mem.u32(WORLD_OBJECT);
            e.call(0x0045_3dc0, &args![world, cell, position]);
        } else {
            let space = e.call(0x0054_ddd0, &args![cell]).u32();
            let world = e.mem.u32(WORLD_OBJECT);
            e.call(0x0045_8200, &args![world, space]);
            let x = e.call(0x0054_4c30, &args![cell]).i32();
            let y = e.call(0x0054_4c60, &args![cell]).i32();
            place_at_cell_coordinates(e, position, x, y);
            let world = e.mem.u32(WORLD_OBJECT);
            e.call(0x0045_4450, &args![world, position]);
        }
        run = false;
    } else if message_wanted {
        report_missing_start_cell(e);
    }
    let handler = data_handler(e);
    e.call(0x0046_50a0, &args![handler, u32::MAX]);
    if run {
        let world = e.mem.u32(WORLD_OBJECT);
        e.call(0x0045_15a0, &args![world, position, 1u32]);
        let world = e.mem.u32(WORLD_OBJECT);
        let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
        e.call(0x004b_a7d0, &args![grid]);
    }
}

// Typed from 00877260
/// Cdecl, taking a position by value (three words). Moves the player to the position.
pub fn fn_00877260(e: &mut Engine, x: u32, y: u32, z: u32) {
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let position = frame;
        let rotation = frame + 0x10;
        let orientation = frame + 0x20;
        let point = frame + 0x30;
        let guard = frame + 0x40;
        e.mem.set_u32(position, x);
        e.mem.set_u32(position + 4, y);
        e.mem.set_u32(position + 8, z);
        for k in 0..3 {
            let word = e.global::<u32>(ZERO_VECTOR + 4 * k);
            e.mem.set_u32(rotation + 4 * k, word);
        }
        let world = e.mem.u32(WORLD_OBJECT);
        let mut cell = e.call(0x005f_36f0, &args![world]).u32();
        if cell == 0 {
            let first = setting_dword(e, 0x011c_63cc) as u32 >> 1;
            let second = setting_dword(e, 0x011c_63cc) as u32 >> 1;
            let world = e.mem.u32(WORLD_OBJECT);
            let slot = e.call(0x0045_7050, &args![world, second, first]).u32();
            cell = e.mem.u32(slot);
        }
        if cell != 0 {
            e.call(0x0054_cfd0, &args![cell, position, rotation]);
        }
        let player_value = player(e);
        let height = e.mem.f32(rotation + 8);
        e.vcall(player_value, 0x2c4, &args![height]);
        let player_value = player(e);
        e.vcall(player_value, 0x2a8, &args![position]);
        if cell != 0 {
            let player_value = player(e);
            e.call(0x0054_8230, &args![cell, player_value, 0u32]);
            let loader: u32 = e.global(0x0120_2d98);
            e.call(0x0045_6520, &args![loader]);
            e.call(
                PROFILE_SCOPE_CTOR,
                &args![guard, 0x34u32, 1u32, SOURCE_FILE_NAME, 0x2612u32],
            );
            let node = player_node(e, 0);
            e.call(0x00a5_a040, &args![node]);
            let node = player_node(e, 0);
            let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
            e.call(0x00b5_cbd0, &args![indexed, node]);
            e.call(PROFILE_SCOPE_DTOR, &args![guard]);
        }
        let player_value = player(e);
        e.call(0x0056_5730, &args![player_value]);
        let root = e.call(GET_ROOT, &args![]).u32();
        let child = e.call(0x0055_8310, &args![root]).u32();
        e.call(0x0044_0460, &args![child, position]);
        let player_value = player(e);
        let current = e.call(0x0056_fa00, &args![player_value, orientation]).u32();
        let root = e.call(GET_ROOT, &args![]).u32();
        let child = e.call(0x0055_8310, &args![root]).u32();
        e.call(0x0043_fa80, &args![child, current]);
        e.call(POINT3_CTOR, &args![point, 0u32, 0u32, 0u32]);
        let root = e.call(GET_ROOT, &args![]).u32();
        let child = e.call(0x0055_8310, &args![root]).u32();
        e.call(0x00a5_9c60, &args![child, point]);
    });
}

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER_OBJECT)
}

/// `00950bb0(player, n)`.
fn player_node(e: &mut Engine, n: u32) -> u32 {
    let player = player(e);
    e.call(GET_PLAYER_NODE, &args![player, n]).u32()
}

// Typed from 00877430
/// `Main::KillMenuBGTexture`. If the `NiPointer` global `0x011ded3c` (the menu-background render
/// target) holds a texture, returns it to the texture manager (`00b6da10` on the object of
/// `004a0ea0`), clears the pointer (`0066b0d0`) and calls `007123f0` (a float, 0) and `007123a0`
/// (a word, 0) on the object `004e3270` returns. Always clears the byte at `0x011dea29`.
pub fn main_kill_menu_bg_texture(e: &mut Engine, _this: Ptr) {
    let texture = pointer_get(e, MENU_TARGET_POINTER);
    if texture != 0 {
        let manager = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
        e.call(0x00b6_da10, &args![manager, texture]);
        e.call(NI_POINTER_ASSIGN, &args![MENU_TARGET_POINTER, 0u32]);
        let object = e.call(GET_IMAGE_SPACE, &args![]).u32();
        e.call(0x0071_23f0, &args![object, 0.0f32]);
        let object = e.call(GET_IMAGE_SPACE, &args![]).u32();
        e.call(0x0071_23a0, &args![object, 0u32]);
    }
    e.mem.set_u8(0x011d_ea29, 0);
}

// Typed from 008776e0
/// Clears the bytes at `+2` and `+5` of the `Main` object.
pub fn fn_008776e0(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 2, 0);
    e.mem.set_u8(this.addr() + 5, 0);
}

// Typed from 00877700
/// Fades out and releases the sound handle at `this + 0x77c` over 1000 milliseconds
/// (`BSSoundHandle::FadeOutAndRelease`, `00ad8da0`).
pub fn fn_00877700(e: &mut Engine, this: Ptr) {
    e.call(0x00ad_8da0, &args![this.addr() + 0x77c, 0x3e8u32]);
}

// ---------------------------------------------------------------------------------------------
// Draw helpers.
// ---------------------------------------------------------------------------------------------

/// Reads a node's flag byte (`00456610`).
fn node_flag(e: &mut Engine, node: u32) -> u8 {
    e.call(GET_NODE_FLAG, &args![node]).u8()
}

/// `007fa950` on the rendered menu `00707ad0` returns.
fn rendered_menu_screen(e: &mut Engine) -> u32 {
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    e.call(GET_MENU_SCREEN, &args![menu]).u32()
}

/// Whether the renderer test of the draw routines holds: the global `0x011f9426` is set and the
/// renderer's vtable slot `0xcc` answers 0 or the same as its slot `0xc8`.
fn renderer_color_applies(e: &mut Engine) -> bool {
    if e.global::<u8>(0x011f_9426) == 0 {
        return false;
    }
    let renderer = e.call(GET_RENDERER, &args![]).u32();
    if e.vcall(renderer, 0xcc, &args![]).u32() == 0 {
        return true;
    }
    let first = e.call(GET_RENDERER, &args![]).u32();
    let second = e.call(GET_RENDERER, &args![]).u32();
    let wanted = e.vcall(second, 0xc8, &args![]).u32();
    e.vcall(first, 0xcc, &args![]).u32() == wanted
}

/// The field of view the draw routines pass to `SetCameraFOV`.
fn camera_fov(e: &mut Engine) -> f32 {
    let player = player(e);
    e.call(0x0087_4900, &args![player]).f32()
}

/// `SetCameraFOV(root, fov, 0, 0, 0)` then `00b54000(fov)`.
fn set_camera_fov(e: &mut Engine, root: u32) {
    let fov = camera_fov(e);
    e.call(SET_CAMERA_FOV, &args![root, fov, 0u32, 0u32, 0u32]);
    let fov = camera_fov(e);
    e.call(0x00b5_4000, &args![fov]);
}

/// The family's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0087_05c0, fn_008705c0() -> u8),
        entry!(0x0087_05d0, fn_008705d0(Ptr)),
        entry!(0x0087_0610, fn_00870610(Ptr)),
        entry!(0x0087_0680, fn_00870680(Ptr)),
        entry!(0x0087_06b0, fn_008706b0(Ptr, u32, u8, u8)),
        entry!(0x0087_0770, fn_00870770(Ptr) -> u8),
        entry!(0x0087_0790, fn_00870790(Ptr, u32, u32, u32)),
        entry!(0x0087_07c0, fn_008707c0(Ptr, u32, u8)),
        entry!(0x0087_09f0, fn_008709f0() -> u8),
        entry!(0x0087_0a00, fn_00870a00(Ptr, u32, u8)),
        entry!(0x0087_1a10, fn_00871a10() -> u8),
        entry!(0x0087_1a30, fn_00871a30(Ptr) -> Ptr),
        entry!(0x0087_1a50, main_update_offscreen_interface(Ptr)),
        entry!(0x0087_1c90, main_set_active(Ptr, u8)),
        entry!(0x0087_1d10, fn_00871d10(Ptr, i32, i32) -> bool),
        entry!(0x0087_1dc0, main_render_menu_background(Ptr)),
        entry!(0x0087_2370, fn_00872370(Ptr, u32) -> u32),
        entry!(0x0087_23d0, fn_008723d0(Ptr, u32) -> u32),
        entry!(0x0087_2430, fn_00872430(Ptr, u32, u32) -> u8),
        entry!(0x0087_2570, fn_00872570(u8) -> u8),
        entry!(0x0087_2780, fn_00872780(Ptr) -> u8),
        entry!(0x0087_27b0, fn_008727b0(Ptr) -> u8),
        entry!(0x0087_2930, fn_00872930(u8)),
        entry!(0x0087_2940, fn_00872940(Ptr, u32)),
        entry!(0x0087_2e00, fn_00872e00(Ptr) -> Ptr),
        entry!(0x0087_2ea0, fn_00872ea0(Ptr, u32) -> Ptr),
        entry!(0x0087_2ed0, ni_culling_process_append_virtual(Ptr, u32)),
        entry!(0x0087_2ef0, bs_fade_node_culler_get_rtti(Ptr) -> u32),
        entry!(
            0x0087_2f00,
            bs_fade_node_culler_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0087_2f30, fn_00872f30(Ptr)),
        entry!(0x0087_31a0, fn_008731a0(f64, f32) -> f64),
        entry!(0x0087_31d0, fn_008731d0(Ptr)),
        entry!(0x0087_4b90, fn_00874b90(Ptr, u32, u32, u8, u32)),
        entry!(0x0087_50e0, fn_008750e0(Ptr, u32, u32, u32)),
        entry!(0x0087_5bd0, fn_00875bd0(Ptr, u32) -> u32),
        entry!(0x0087_6810, fn_00876810(Ptr) -> u8),
        entry!(0x0087_6850, fn_00876850(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_6a70, fn_00876a70(u32, u32)),
        entry!(0x0087_6ad0, fn_00876ad0(u32)),
        entry!(0x0087_6d20, main_init_archive()),
        entry!(0x0087_6dd0, main_init_start_cell(u32, u32)),
        entry!(0x0087_7260, fn_00877260(u32, u32, u32)),
        entry!(0x0087_7430, main_kill_menu_bg_texture(Ptr)),
        entry!(0x0087_76e0, fn_008776e0(Ptr)),
        entry!(0x0087_7700, fn_00877700(Ptr)),
        entry!(0x0087_4c10, main_draw_world_mt_setup_1st_person(Ptr)),
        entry!(0x0087_5110, fn_00875110(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_5bf0, fn_00875bf0(Ptr)),
        entry!(0x0087_5fd0, fn_00875fd0(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_61e0, fn_008761e0(Ptr, u32, u32)),
        entry!(0x0087_74a0, fn_008774a0(Ptr, u8)),
        entry!(0x0087_7730, main_init_sky()),
        entry!(0x0087_7950, fn_00877950() -> u32),
        entry!(0x0087_7960, fn_00877960()),
        entry!(0x0087_79f0, fn_008779f0(Ptr) -> Ptr),
        entry!(0x0087_7a10, fn_00877a10(Ptr) -> u32),
        entry!(0x0087_7a50, fn_00877a50(Ptr<NiTArray>, u32) -> u32),
        entry!(0x0087_7a80, fn_00877a80(Ptr, u32) -> Ptr),
        entry!(0x0087_7ac0, fn_00877ac0(Ptr)),
        entry!(0x0087_7b40, fn_00877b40(Ptr)),
        entry!(0x0087_7b60, fn_00877b60(Ptr)),
        entry!(0x0087_7b80, fn_00877b80(Ptr, u32) -> Ptr),
        entry!(0x0087_7bb0, fn_00877bb0(Ptr, u32) -> Ptr),
        entry!(0x0087_7be0, fn_00877be0(Ptr, u32) -> bool),
        entry!(0x0087_7cc0, fn_00877cc0(Ptr, u32) -> bool),
        entry!(0x0087_7d30, fn_00877d30(Ptr)),
        entry!(0x0087_7d50, fn_00877d50(Ptr, u32) -> Ptr),
        entry!(0x0087_7d80, fn_00877d80(Ptr) -> Ptr),
        entry!(0x0087_7db0, fn_00877db0(Ptr) -> Ptr),
        entry!(0x0087_7df0, fn_00877df0(Ptr) -> Ptr),
        entry!(0x0087_7e10, fn_00877e10(Ptr<NiTArray>, u32, u32) -> u32),
        entry!(0x0087_7e50, fn_00877e50(Ptr<NiTArray>, u32, u32)),
        entry!(0x0087_7f10, fn_00877f10(Ptr, u32, u32) -> Ptr),
        entry!(0x0087_7f90, fn_00877f90(Ptr, u32) -> Ptr),
    ]
}

// ---------------------------------------------------------------------------------------------
// The draw passes, native. Their long helper bodies are the translation's, with every call of
// this family's functions through `typed_call!`.
// ---------------------------------------------------------------------------------------------

/// Calls this family's `00870790` (a plain call would skip the native version).
fn store_draw_position(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    typed_call!(
        FAMILY,
        0x0087_0790,
        fn_00870790(e, this, first, second, third)
    );
}

/// Calls this family's `008750e0`.
fn store_first_person_position(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    typed_call!(
        FAMILY,
        0x0087_50e0,
        fn_008750e0(e, this, first, second, third)
    );
}

/// Calls this family's `00875bd0`.
fn pipboy_array_object(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(FAMILY, 0x0087_5bd0, fn_00875bd0(e, this, index))
}

/// Calls this family's `00876810`.
fn node_flags_800(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(FAMILY, 0x0087_6810, fn_00876810(e, this))
}

fn draw_rest_in(
    e: &mut Engine,
    this: Ptr,
    interface_arg: u32,
    menu_node: u32,
    overlay_node: u32,
    target_texture: u32,
) {
    let this_addr = this.addr();
    let root = e.call(GET_ROOT, &args![]).u32();
    let target = e.call(GET_SCENE_TARGET, &args![root]).u32();
    let node = player_node(e, 1);
    e.call(SET_NODE_FLAG, &args![node, 0u32]);
    let root_child = e.call(GET_ROOT_CHILD, &args![root]).u32();
    mt_advance_stage(e, 1, 0x16);
    let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
    e.mem.set_u8(accumulator + 0x3a, 0);
    e.with_stack(0x200, |e, frame| {
        let frame = frame.addr();
        let guard = frame;
        let color = frame + 0x10;
        let pointer_a = frame + 0x20;
        let pointer_b = frame + 0x24;
        let pointer_c = frame + 0x28;
        let guard_b = frame + 0x30;
        let zero = frame + 0x50;
        let vector = frame + 0x60;
        let out_a = frame + 0x70;
        let out_b = frame + 0x80;
        let temp = frame + 0x90;
        e.call(
            PROFILE_SCOPE_CTOR,
            &args![guard, 0x34u32, 1u32, SOURCE_FILE_NAME, 0x221fu32],
        );
        // The depth clear (0x8751C6). JIP's `ToggleDepthClear` (G128) puts its hook on this call
        // whenever JIP is in: the seam's answer skips it. Port-added: a skipped clear still marks
        // the world as drawn for the platform (`engine_core::world_drawn::depth_clear_skipped`;
        // the clear is where the new lighting and the sun shadows take that mark).
        let skip_clear = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0087_51c6, &[]).is_some();
        if skip_clear {
            engine_core::world_drawn::depth_clear_skipped(e);
        } else {
            e.call(0x0071_48c0, &args![interface_arg, 0u32, 4u32]);
        }
        if renderer_color_applies(e) {
            let camera = pointer_get(e, this_addr + 0xa0);
            e.call(SET_COLOR, &args![camera, CONSTANT_COLOR]);
        } else {
            color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
            let camera = pointer_get(e, this_addr + 0xa0);
            e.call(SET_COLOR, &args![camera, color]);
        }
        set_camera_fov(e, root);
        let frustum = e.call(MEMBER_8C_B, &args![root_child]).u32();
        let camera = pointer_get(e, this_addr + 0xa0);
        e.call(0x00a6_faf0, &args![camera, frustum]);

        if menu_node != 0 {
            let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
            e.call(SET_SCREEN_TEXTURE, &args![menu, 0u32]);
            e.call(SET_NODE_FLAG, &args![menu_node, 0u32]);
            if e.call(IS_IN_RENDERED_MENU, &args![]).u8() != 0 {
                if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0 {
                    let player_value = player(e);
                    if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0 {
                        let screen = rendered_menu_screen(e);
                        e.call(SET_NODE_FLAG, &args![screen, 1u32]);
                    }
                }
                let memory = e.call(0x00aa_13e0, &args![0x280u32]).u32();
                let accumulator = if memory != 0 {
                    e.call(0x00b6_60d0, &args![memory, 0x63u32, 1u32, 0x2f7u32])
                        .u32()
                } else {
                    0
                };
                e.call(NI_POINTER_CTOR, &args![pointer_a, accumulator]);
                e.call(0x00c4_f270, &args![target, 1u32]);
                let property = {
                    let zero_arg = e.call(0x0040_df90, &args![]).u32();
                    let screen = rendered_menu_screen(e);
                    e.call(0x00a5_9d30, &args![screen, zero_arg]).u32()
                };
                if property != 0 {
                    e.call(0x0049_ed90, &args![property, 0u32]);
                }
                let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
                e.call(SET_SCREEN_TEXTURE, &args![menu, 0u32]);
                let held = pointer_get(e, pointer_a);
                e.call(0x004a_0fd0, &args![target, held]);
                if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0 {
                    let player_value = player(e);
                    if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0 {
                        for index in 0..3u32 {
                            let pipboy = e.call(GET_PIPBOY, &args![]).u32();
                            let element = pipboy_array_object(e, Ptr::new(pipboy), index);
                            let camera = pointer_get(e, this_addr + 0xa0);
                            e.call(ACCUMULATE_SCENE, &args![camera, element, target]);
                        }
                    }
                }
                let screen = rendered_menu_screen(e);
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(ACCUMULATE_SCENE, &args![camera, screen, target]);
                let held = pointer_get(e, pointer_a);
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(0x00b6_c0d0, &args![camera, held, 0u32]);
                e.call(0x004a_0fd0, &args![target, 0u32]);
                e.call(NI_POINTER_ASSIGN, &args![pointer_a, 0u32]);
                e.call(0x00c4_f2d0, &args![target]);
                if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0 {
                    let player_value = player(e);
                    if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0 {
                        let screen = rendered_menu_screen(e);
                        e.call(SET_NODE_FLAG, &args![screen, 0u32]);
                    }
                }
                e.call(NI_POINTER_DTOR, &args![pointer_a]);
            }
        }

        // The pass for the 1st-person node, unless another rendered menu
        // than the pipboy is current.
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        let other_menu = menu != 0 && {
            let again = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
            let pipboy = e.call(GET_PIPBOY, &args![]).u32();
            again != pipboy
        };
        let skipped = other_menu || {
            e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0 && {
                let player_value = player(e);
                e.call(ACTOR_FLAG, &args![player_value]).u8() != 0
            }
        };
        if !skipped {
            e.call(0x00b9_8380, &args![0xfu32, 1u32]);
            mt_advance_stage(e, 1, 0x16);
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            let camera = pointer_get(e, this_addr + 0xa0);
            e.call(0x00b6_c0d0, &args![camera, accumulator, 0u32]);
            e.call(0x004e_ced0, &args![1u32]);
            let group = e.call(0x0043_c490, &args![0x011e_0e80u32]).u32();
            if group != 0 && e.call(0x004a_4460, &args![group]).u8() == 0 {
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, zero, 0u32, 0u32, 0u32)
                );
                let player_value = player(e);
                if e.call(0x0077_21a0, &args![player_value]).u32() != 0 {
                    let player_value = player(e);
                    if e.call(0x008a_8870, &args![player_value]).u8() == 0
                        && e.call(0x0052_5430, &args![0x011f_2250u32]).u8() == 0
                    {
                        let other = e.mem.u32(0x011e_07d0);
                        let other_member = e.call(MEMBER_8C, &args![other]).u32();
                        let player_value = player(e);
                        let held = e.call(0x0077_21a0, &args![player_value]).u32();
                        let held_member = e.call(MEMBER_8C, &args![held]).u32();
                        let result = e
                            .call(0x0043_9ef0, &args![held_member, out_a, other_member])
                            .u32();
                        for k in 0..3 {
                            let word = e.mem.u32(result + 4 * k);
                            e.mem.set_u32(zero + 4 * k, word);
                        }
                    }
                }
                let root_b = e.call(GET_ROOT, &args![]).u32();
                let child_b = e.call(GET_ROOT_CHILD, &args![root_b]).u32();
                let target_b = e.call(GET_SCENE_TARGET, &args![root_b]).u32();
                e.call(NI_POINTER_COPY_CTOR, &args![pointer_b, this_addr + 0x88]);
                let member = e.call(MEMBER_8C, &args![child_b]).u32();
                for k in 0..3 {
                    let word = e.mem.u32(member + 4 * k);
                    e.mem.set_u32(vector + 4 * k, word);
                }
                let sum = e.call(0x0043_9e90, &args![vector, out_b, zero]).u32();
                e.call(0x004f_00e0, &args![child_b, sum]);
                let held = pointer_get(e, pointer_b);
                e.call(0x004a_0fd0, &args![target_b, held]);
                let held = pointer_get(e, pointer_b);
                e.call(0x0093_6aa0, &args![held, 1u32]);
                let mut flagged = false;
                let mut current = group;
                while current != 0 {
                    let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                    let entry = pointer_get(e, link);
                    current = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current));
                    if entry != 0 && e.vcall(entry, 0xc0, &args![]).u8() != 0 {
                        flagged = true;
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        e.call(SET_NODE_FLAG, &args![screen, 0u32]);
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        e.call(ACCUMULATE_SCENE, &args![child_b, screen, target_b]);
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        e.call(SET_NODE_FLAG, &args![screen, 1u32]);
                    }
                }
                if flagged {
                    let held = pointer_get(e, pointer_b);
                    e.call(0x00b6_c0d0, &args![child_b, held, 0u32]);
                }
                e.call(0x004a_0fd0, &args![target_b, 0u32]);
                let held = pointer_get(e, pointer_b);
                e.call(0x0093_6aa0, &args![held, 0u32]);
                e.call(NI_POINTER_ASSIGN, &args![pointer_b, 0u32]);
                e.call(0x004f_00e0, &args![child_b, vector]);
                e.call(NI_POINTER_DTOR, &args![pointer_b]);
            }
        }

        if e.call(0x005b_9b00, &args![]).u8() != 0 {
            e.call(
                PROFILE_SCOPE_CTOR,
                &args![guard_b, 0x27u32, 1u32, SOURCE_FILE_NAME, 0x22b5u32],
            );
            if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0
                && e.call(0x005b_9b00, &args![]).u8() != 0
            {
                let player_value = player(e);
                if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0 {
                    e.call(0x00b6_b790, &args![]);
                    let held = e.mem.u32(0x011f_9438);
                    e.call(0x00a2_9680, &args![held]);
                    let group = e.call(0x00b6_b260, &args![target_texture]).u32();
                    e.call(0x00b6_b8d0, &args![6u32, group]);
                    if e.global::<u8>(0x011f_9426) != 0 {
                        let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
                        e.call(SET_COLOR, &args![child, CONSTANT_COLOR]);
                    }
                }
            }
            e.call(GET_ROOT, &args![]);
            let camera = pointer_get(e, this_addr + 0xa0);
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            e.call(0x00b6_4570, &args![accumulator, camera, target_texture]);
            e.call(0x0087_4b50, &args![this, target_texture, 0u32, 0u32]);
            e.call(PROFILE_SCOPE_DTOR, &args![guard_b]);
        }

        if e.global::<u8>(0x011d_e9d1) != 0 {
            e.call(POINT3_CTOR, &args![temp, 0u32, 0u32, 0u32]);
            e.call(0x00a5_9c60, &args![node, temp]);
            e.call(0x0054_6780, &args![node, 0u32]);
            let owner = e.call(0x0096_11e0, &args![root_child]).u32();
            let position = e.call(0x0043_c490, &args![owner]).u32();
            let words = [
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            ];
            let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
            store_draw_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
            let words = [
                e.global::<u32>(ZERO_VECTOR),
                e.global::<u32>(ZERO_VECTOR + 4),
                e.global::<u32>(ZERO_VECTOR + 8),
            ];
            let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }

        if typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, 0x011f_2250u32)
        ) != 4
        {
            let player_value = player(e);
            let fov = e.call(0x0071_0ab0, &args![player_value]).f32();
            let root_now = e.call(GET_ROOT, &args![]).u32();
            e.call(SET_CAMERA_FOV, &args![root_now, fov, 0u32, 0u32, 0u32]);
        }
        let player_value = player(e);
        let fov = e.call(0x0071_0ab0, &args![player_value]).f32();
        e.call(0x00b5_4000, &args![fov]);

        if overlay_node != 0 {
            let holder = e.call(0x0043_b230, &args![overlay_node]).u32();
            if node_flag(e, holder) == 0 {
                let holder = e.call(0x0043_b230, &args![overlay_node]).u32();
                let saved_flag = node_flag(e, holder);
                let holder = e.call(0x0043_b230, &args![overlay_node]).u32();
                e.call(SET_NODE_FLAG, &args![holder, 0u32]);
                let root_c = e.call(GET_ROOT, &args![]).u32();
                let child_c = e.call(GET_ROOT_CHILD, &args![root_c]).u32();
                let target_c = e.call(GET_SCENE_TARGET, &args![root_c]).u32();
                e.call(NI_POINTER_COPY_CTOR, &args![pointer_c, this_addr + 0x88]);
                let held = pointer_get(e, pointer_c);
                e.call(0x004a_0fd0, &args![target_c, held]);
                let held = pointer_get(e, pointer_c);
                e.call(0x0093_6aa0, &args![held, 1u32]);
                let holder = e.call(0x0043_b230, &args![overlay_node]).u32();
                e.call(ACCUMULATE_SCENE, &args![child_c, holder, target_c]);
                let held = pointer_get(e, pointer_c);
                e.call(0x00b6_c0d0, &args![child_c, held, 0u32]);
                e.call(0x004a_0fd0, &args![target_c, 0u32]);
                let held = pointer_get(e, pointer_c);
                e.call(0x0093_6aa0, &args![held, 0u32]);
                e.call(NI_POINTER_ASSIGN, &args![pointer_c, 0u32]);
                let holder = e.call(0x0043_b230, &args![overlay_node]).u32();
                e.call(SET_NODE_FLAG, &args![holder, saved_flag as u32]);
                e.call(NI_POINTER_DTOR, &args![pointer_c]);
            }
        }
        if overlay_node != 0 {
            let root_pointer = pointer_get(e, ROOT_POINTER);
            let child = e.call(GET_ROOT_CHILD, &args![root_pointer]).u32();
            let accumulator = pointer_get(e, this_addr + MAIN_WORLD_ACCUM);
            e.call(0x0064_26a0, &args![overlay_node, 2u32, accumulator, child]);
        }
        set_camera_fov(e, root);
        e.call(PROFILE_SCOPE_DTOR, &args![guard]);
    });
}

fn menu_pass_in(e: &mut Engine, this: Ptr) {
    let this_addr = this.addr();
    let root = e.call(GET_ROOT, &args![]).u32();
    let target = e.call(GET_SCENE_TARGET, &args![root]).u32();
    e.call(0x00c4_f270, &args![target, 1u32]);
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    let menu_node = if e.call(0x008b_6200, &args![menu]).u32() != 0 {
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        e.call(0x008b_6200, &args![menu]).u32()
    } else {
        e.call(GET_ROOT_CHILD, &args![root]).u32()
    };
    e.call(0x0041_fd00, &args![target, menu_node]);
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    e.call(0x004a_0fd0, &args![target, accumulator]);
    let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    e.call(0x004a_1020, &args![accumulator, indexed]);
    if renderer_color_applies(e) {
        e.call(SET_COLOR, &args![menu_node, CONSTANT_COLOR]);
    } else {
        e.with_stack(0x10, |e, color| {
            let color = color.addr();
            color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
            e.call(SET_COLOR, &args![menu_node, color]);
        });
    }
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    // The pushed target is the third word of the cdecl `00b6bee0` (`ADD ESP,0xc` after it, at
    // 00875d72 and 00875df5); the menu's +8 takes none (00875d6b, 00875dee).
    let scene = e.vcall(menu, 0x8, &args![]).u32();
    e.call(ACCUMULATE_SCENE, &args![menu_node, scene, target]);
    e.call(0x00b4_f450, &args![0xfu32]);
    e.call(0x00b9_7e30, &args![0u32, 1u32]);
    e.call(0x00b9_8380, &args![8u32, 1u32]);
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    e.call(0x00b6_c0d0, &args![menu_node, accumulator, 0u32]);
    e.call(0x00b4_f450, &args![0u32]);
    e.call(0x004e_ced0, &args![1u32]);
    e.call(0x0071_4a60, &args![1u32]);
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    // The pushed target is the third word of the cdecl `00b6bee0` (`ADD ESP,0xc` after it, at
    // 00875d72 and 00875df5); the menu's +8 takes none (00875d6b, 00875dee).
    let scene = e.vcall(menu, 0x8, &args![]).u32();
    e.call(ACCUMULATE_SCENE, &args![menu_node, scene, target]);
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    e.call(0x00b6_c0d0, &args![menu_node, accumulator, 0u32]);
    e.call(0x004a_0fd0, &args![target, 0u32]);
    e.call(0x00c4_f2d0, &args![target]);
}

fn rendered_menu_pass_in(e: &mut Engine, this: Ptr, interface_arg: u32) {
    let this_addr = this.addr();
    e.with_stack(0x1a0, |e, frame| {
        let frame = frame.addr();
        let saved_transform = frame;
        let transform = frame + 0x34;
        let point = frame + 0x68;
        let color = frame + 0x78;
        let out_a = frame + 0x88;
        let controls = frame + 0x98;
        let root = e.call(GET_ROOT, &args![]).u32();
        let target = e.call(GET_SCENE_TARGET, &args![root]).u32();
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        let menu_scene = e.call(0x008b_6200, &args![menu]).u32();
        e.call(0x0071_48c0, &args![interface_arg, 0u32, 4u32]);
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        let menu_screen = e.call(0x0055_85e0, &args![menu]).u32();
        e.call(0x004f_b0b0, &args![target, 1u32]);
        e.call(POINT3_CTOR, &args![point, 0u32, 0u32, 0u32]);
        e.call(0x0047_6a80, &args![transform]);
        let flag = node_flags_800(e, Ptr::new(menu_screen));
        let scene_node = if menu_scene != 0 {
            menu_scene
        } else {
            e.call(GET_ROOT_CHILD, &args![root]).u32()
        };
        let player_value = player(e);
        if e.call(0x0096_7ae0, &args![player_value]).u8() != 0 {
            let source = e.call(0x006a_9540, &args![menu_screen]).u32();
            for k in 0..13 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(saved_transform + 4 * k, word);
            }
            e.call(0x0044_0460, &args![menu_screen, ZERO_VECTOR]);
            e.call(0x00a5_9c60, &args![menu_screen, point]);
            // The translation of the saved copy (offset 0x24 of the transform).
            e.call(0x0044_0460, &args![menu_screen, saved_transform + 0x24]);
            e.call(0x00a8_6bf0, &args![transform]);
            if scene_node != 0 {
                let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                if owner != 0 {
                    let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                    let source = e.call(0x006a_9540, &args![owner]).u32();
                    for k in 0..13 {
                        let word = e.mem.u32(source + 4 * k);
                        e.mem.set_u32(transform + 4 * k, word);
                    }
                    let other = e.mem.u32(0x011e_07d0);
                    let member = e.call(MEMBER_8C, &args![other]).u32();
                    let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                    e.call(0x0044_0460, &args![owner, member]);
                    let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                    e.call(0x00a5_9c60, &args![owner, point]);
                }
            }
            // Still inside the Pip-Boy test (00876295 jumps past it to 00876376): the menu
            // screen's position becomes the scene node's offset only while the Pip-Boy is up.
            let member = e.call(MEMBER_8C, &args![menu_screen]).u32();
            let result = e.call(0x004a_0bd0, &args![member, out_a]).u32();
            let words = [
                e.mem.u32(result),
                e.mem.u32(result + 4),
                e.mem.u32(result + 8),
            ];
            let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }
        if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0 {
            let positions = controls;
            e.mem.set_u32(positions + 8, 0);
            let object = e.call(0x0087_7720, &args![this_addr]).u32();
            let first = e.call(0x00a2_3a50, &args![object, 0u32, 2u32]).i32() > 0;
            let object = e.call(0x0087_7720, &args![this_addr]).u32();
            let second = e.call(0x00a2_3a50, &args![object, 0u32, 1u32]).i32() > 0;
            let pipboy = e.call(GET_PIPBOY, &args![]).u32();
            let result = e
                .call(
                    0x007f_8720,
                    &args![
                        pipboy,
                        second as u32,
                        first as u32,
                        positions,
                        positions + 4,
                        positions + 8
                    ],
                )
                .u8();
            let x = e.mem.f32(positions);
            let y = e.mem.f32(positions + 4);
            let z = e.mem.u32(positions + 8);
            e.call(0x0070_9b50, &args![result, x, y, z]);
        }
        let scene = if menu_scene != 0 {
            menu_scene
        } else {
            e.call(GET_ROOT_CHILD, &args![root]).u32()
        };
        let mut scene = scene;
        if scene == 0 {
            scene = pointer_get(e, this_addr + 0xa0);
        }
        let color_source = e.call(0x004a_0d10, &args![scene]).u32();
        for k in 0..4 {
            let word = e.mem.u32(color_source + 4 * k);
            e.mem.set_u32(color + 4 * k, word);
        }
        if e.global::<u8>(0x011f_9426) != 0 {
            let first = e.call(GET_RENDERER, &args![]).u32();
            let second = e.call(GET_RENDERER, &args![]).u32();
            let wanted = e.vcall(second, 0xc8, &args![]).u32();
            if e.vcall(first, 0xcc, &args![]).u32() == wanted {
                e.call(SET_COLOR, &args![scene, CONSTANT_COLOR]);
            }
        }
        e.call(0x00b9_8380, &args![0u32, 1u32]);
        e.call(0x0041_fd00, &args![target, scene]);
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        e.call(0x004a_0fd0, &args![target, accumulator]);
        let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        e.call(0x004a_1020, &args![accumulator, indexed]);
        e.call(ACCUMULATE_SCENE, &args![scene, menu_screen, target]);
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        e.call(0x00b6_c0d0, &args![scene, accumulator, 0u32]);
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        e.call(0x00b6_3b90, &args![accumulator, 6u32]);
        e.call(0x004a_0fd0, &args![target, 0u32]);
        e.call(0x004e_ced0, &args![1u32]);
        let zero_arg = e.call(0x0040_df90, &args![]).u32();
        let screen = rendered_menu_screen(e);
        let property = e.call(0x00a5_9d30, &args![screen, zero_arg]).u32();
        if property != 0 {
            e.call(0x0049_ed90, &args![property, 1u32]);
            e.call(0x0043_9340, &args![property, 6u32]);
            e.call(0x0043_9390, &args![property, 0u32]);
            let screen = rendered_menu_screen(e);
            e.call(0x00a5_a040, &args![screen]);
        }
        let render_target = pointer_get(e, OFFSCREEN_TARGET_POINTER);
        let texture = e.call(0x004b_c320, &args![render_target, 0u32]).u32();
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        e.call(SET_SCREEN_TEXTURE, &args![menu, texture]);
        e.call(0x0041_fd00, &args![target, scene]);
        let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
        e.call(0x004a_0fd0, &args![target, accumulator]);
        e.call(0x00b9_7e30, &args![0u32, 1u32]);
        let player_value = player(e);
        if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0
            && e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0
        {
            for index in 0..3u32 {
                let pipboy = e.call(GET_PIPBOY, &args![]).u32();
                let element = pipboy_array_object(e, Ptr::new(pipboy), index);
                e.call(ACCUMULATE_SCENE, &args![scene, element, target]);
            }
            e.call(0x00b9_7de0, &args![0u32, 1u32]);
        }
        let screen = rendered_menu_screen(e);
        e.call(ACCUMULATE_SCENE, &args![scene, screen, target]);
        let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
        e.call(0x00b6_c0d0, &args![scene, accumulator, 0u32]);
        e.call(0x0071_4a60, &args![1u32]);
        let player_value = player(e);
        if e.call(ACTOR_FLAG, &args![player_value]).u8() != 0
            && e.call(IS_IN_PIPBOY_MENU, &args![]).u8() != 0
        {
            e.call(0x0071_4a40, &args![1u32]);
        }
        e.call(0x004a_0fd0, &args![target, 0u32]);
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        e.call(SET_SCREEN_TEXTURE, &args![menu, 0u32]);
        if property != 0 {
            e.call(0x0049_ed90, &args![property, 0u32]);
        }
        e.call(SET_COLOR, &args![scene, color]);
        let player_value = player(e);
        if e.call(0x0096_7ae0, &args![player_value]).u8() != 0 {
            e.call(0x00a5_9c60, &args![menu_screen, point]);
            e.call(0x0054_6780, &args![menu_screen, flag as u32]);
            if scene_node != 0 {
                let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                if owner != 0 {
                    let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                    // The translation of the identity-reset transform.
                    e.call(0x0044_0460, &args![owner, transform + 0x24]);
                    let owner = e.call(0x0096_11e0, &args![scene_node]).u32();
                    e.call(0x00a5_9c60, &args![owner, point]);
                }
            }
            let words = [
                e.global::<u32>(ZERO_VECTOR),
                e.global::<u32>(ZERO_VECTOR + 4),
                e.global::<u32>(ZERO_VECTOR + 8),
            ];
            let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }
        e.call(0x004f_b0b0, &args![target, 0u32]);
    });
}

// Typed from 00875110
/// The second half of the per-frame draw. Stack words: `interface_arg`
/// (for `007148c0`), `menu_node` (a node the rendered-menu pass clears the
/// flag of), `overlay_node` (an object whose holder, `0043b230`, is drawn
/// last) and `target_texture`. Under a profiler scope (kind `0x34`, line
/// `0x221f`) it sets the camera colour (the fixed colour when the
/// renderer test holds, else a built one), the field of view and the
/// frustum, then:
///
/// - with `menu_node` and a rendered menu on screen (`007079b0`): draws the
///   menu's scene into a new `BSShaderAccumulator` (`0x280` bytes,
///   constructed with `0x63, 1, 0x2f7`), with the three pipboy arrays
///   when the pipboy menu is up and `008c51c0` holds;
/// - unless a rendered menu other than the pipboy is current (or the
///   pipboy with `008c51c0`): the 1st-person block (`00b98380(0xf, 1)`,
///   stage `0x16` on thread 1, a walk of the list `0043c490` gives for the object at `0x011e0e80`,
///   whose entries that answer true at vtable slot `0xc0` have their
///   screen (slot `0x98`) accumulated);
/// - with `005b9b00` set, a nested scope (kind `0x27`, line `0x22b5`)
///   accumulates `target_texture` into the 1st-person accumulator;
/// - with the byte `0x011de9d1` set, resets the player node and records
///   the zero vector (`00870790`, `008750e0`);
/// - the mode field of view, the holder of `overlay_node` (when its flag
///   is clear), `006426a0` for it, and the field of view again.
///
/// Port-added: everything after the drawing thread's join is one native section of the first
/// person when the run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`): the
/// depth-only clear (or JIP's skipped point), the scenes drawn here and the overlay.
pub fn fn_00875110(
    e: &mut Engine,
    this: Ptr,
    interface_arg: u32,
    menu_node: u32,
    overlay_node: u32,
    target_texture: u32,
) {
    // The drawing thread's job may still walk the world accumulator (+0x88): the screens' and the overlay's blocks
    // below accumulate into it. No earlier join covers every frame: the sun query's (`006426a0`) needs a sky, the
    // water pass's (`008746d0`, `00875e40`) water, and the refraction normals' (`00b63a90`, `00874920`) `005b9b00`
    // (`measure/draw-thread/PLAN-C.md`, "Latent race in #551"). Off, or with nothing posted, one load.
    engine_core::draw_thread::finish_at(e, 0x0087_5110);
    // The rest as the first person's pass, after the join (no pass opens a section with the drawing thread on).
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::FirstPerson, |e| {
        draw_rest_in(
            e,
            this,
            interface_arg,
            menu_node,
            overlay_node,
            target_texture,
        );
    });
}

// Typed from 00875bf0
/// The pass that draws the current rendered menu into the menu
/// accumulator (`+0x98`). Does nothing when the pointer global
/// `0x011deb38` holds an object, when no rendered menu is current or when
/// it is the pipboy. Otherwise accumulates the menu's scene twice (the
/// vtable slot `0x08` of the menu gives the scene), with the render state
/// of the pipboy overlay between the two.
///
/// Port-added: the draw after the three tests (both scenes and the states between them) is one
/// native section of a 3D menu when the run asks for them (`NV_NATIVE_DRAW`;
/// `engine_core::native_draw::pass`).
pub fn fn_00875bf0(e: &mut Engine, this: Ptr) {
    if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
        return;
    }
    let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    if menu == 0 {
        return;
    }
    let again = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
    let pipboy = e.call(GET_PIPBOY, &args![]).u32();
    if again == pipboy {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        menu_pass_in(e, this)
    });
}

// Typed from 008761e0
/// The pass that draws the pipboy-style rendered menu (`00707ad0`): its
/// node's transform is reset to the identity while the pipboy is active, the
/// scene is accumulated into the menu accumulators (`+0x8c`, `+0x98`) and
/// the transform is put back. `interface_arg` goes to `007148c0`. The
/// first stack word is not read.
///
/// Port-added: the whole draw (the clear, both scenes) is one native section of a 3D menu when the
/// run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`).
pub fn fn_008761e0(e: &mut Engine, this: Ptr, _unused_0: u32, interface_arg: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        rendered_menu_pass_in(e, this, interface_arg)
    });
}

// Typed from 00875fd0
/// The pass that draws the main scene (`00b55ac0`) under a profiler scope
/// (kind `0x27`, line `0x2362`): prepares the render state (`00b6b790`
/// unless `004e9510`, `00702870` when no menu is showing), draws the
/// target of the global `0x011deb38` (`00801a60`), sets the scene globals
/// for a rendered menu, runs `00b55ac0(scene_a, texture, scene_b)`,
/// releases the target and resets the colour. The first stack word is not
/// read.
pub fn fn_00875fd0(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    texture: u32,
    scene_a: u32,
    scene_b: u32,
) {
    let this_addr = this.addr();
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let guard = frame;
        let color = frame + 0x20;
        e.call(
            PROFILE_SCOPE_CTOR,
            &args![guard, 0x27u32, 1u32, SOURCE_FILE_NAME, 0x2362u32],
        );
        if e.call(0x004e_9510, &args![]).u8() == 0 {
            e.call(0x00b6_b790, &args![]);
        }
        if e.call(IS_IN_PIPBOY_MENU, &args![]).u8() == 0
            && e.call(IS_IN_MENU_MODE, &args![]).u8() == 0
            && e.call(0x0070_5e80, &args![]).u8() == 0
        {
            let camera_owner = e.mem.u32(0x011d_df38);
            if e.call(0x0042_ce10, &args![camera_owner]).u8() == 0 {
                let camera_owner = e.mem.u32(0x011d_df38);
                if e.call(0x0056_21d0, &args![camera_owner]).u8() == 0
                    && e.mem.u8(this_addr + MAIN_RENDERING_MENU) == 0
                {
                    e.call(0x0070_2870, &args![]);
                }
            }
        }
        if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
            let held = pointer_get(e, FIRST_PERSON_TARGET_POINTER);
            let interface = e.call(GET_INTERFACE_OBJECT, &args![]).u32();
            e.call(0x0080_1a60, &args![interface, texture, held, 0u32, 0u32]);
        }
        let rendering_menu = e.call(IS_IN_RENDERED_MENU, &args![]).u8() != 0
            && e.mem.u8(this_addr + MAIN_RENDERING_MENU) == 0
            && e.global::<u8>(0x011d_ea29) != 0;
        if rendering_menu {
            e.set_global(0x0120_05a2, 1u8);
            let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
            let value = e.vcall(menu, 0x2c, &args![]).f32();
            e.set_global(0x011a_dd08, value);
        }
        let root = e.call(GET_ROOT, &args![]).u32();
        let child = e.call(GET_ROOT_CHILD, &args![root]).u32();
        e.set_global(0x011f_917c, child);
        e.call(0x00b5_5ac0, &args![scene_a, texture, scene_b]);
        if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
            let interface = e.call(GET_INTERFACE_OBJECT, &args![]).u32();
            e.call(0x0080_19d0, &args![interface]);
            let held = pointer_get(e, FIRST_PERSON_TARGET_POINTER);
            let factory = e.call(GET_RENDER_TARGET_MANAGER, &args![]).u32();
            e.call(0x00b6_da10, &args![factory, held]);
            e.call(NI_POINTER_ASSIGN, &args![FIRST_PERSON_TARGET_POINTER, 0u32]);
        }
        if rendering_menu {
            e.set_global(0x0120_05a2, 0u8);
            e.set_global(0x011a_dd08, 1.0f32);
        }
        color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
        let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
        e.call(SET_COLOR, &args![child, color]);
        e.call(PROFILE_SCOPE_DTOR, &args![guard]);
    });
}

// Typed from 00874c10
/// `Main::DrawWorld_MTSetup1stPerson` (Xbox PDB): the 1st-person pass of
/// the multithreaded draw. Under a profiler scope (kind `0x34`, line
/// `0x21b1`): prepares the player's node (flag cleared, colour), and when
/// exactly one of the node's two flags is set (and `005bb4d0` on the
/// `Main` object is clear) moves the camera by the node's position
/// (`004a0bd0`, `004f00e0`, `00688430`...), records the position through
/// `00870790` and `008750e0`, sets `0x011de9d1`; otherwise clears
/// `0x011de9d1`. Finally queues the accumulation task (`00ba3390`) unless
/// a rendered menu other than the pipboy is current, and sets the thread
/// stage 0 to `0x16`.
pub fn main_draw_world_mt_setup_1st_person(e: &mut Engine, this: Ptr) {
    let this_addr = this.addr();
    with_profile_scope(e, 0x34, 0x21b1, |e| {
        let root = e.call(GET_ROOT, &args![]).u32();
        let root_child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
        let node = player_node(e, 1);
        e.call(SET_NODE_FLAG, &args![node, 0u32]);
        if renderer_color_applies(e) {
            let child = e.call(GET_ROOT_CHILD_OF_ROOT, &args![]).u32();
            e.call(SET_COLOR, &args![child, CONSTANT_COLOR]);
        }
        let fov = camera_fov(e);
        e.call(SET_CAMERA_FOV, &args![root, fov, 0u32, 0u32, 0u32]);
        let first = {
            let n = player_node(e, 0);
            node_flag(e, n)
        };
        let enter = if first == 0 && {
            let n = player_node(e, 1);
            node_flag(e, n) != 0
        } {
            true
        } else {
            let y = {
                let n = player_node(e, 0);
                node_flag(e, n)
            };
            if y == 0 {
                false
            } else {
                let n = player_node(e, 1);
                node_flag(e, n) == 0
            }
        };
        let main_object = e.mem.u32(MAIN_OBJECT);
        if enter && e.call(0x005b_b4d0, &args![main_object]).u8() == 0 {
            e.with_stack(0x100, |e, frame| {
                let frame = frame.addr();
                let out_a = frame;
                let point = frame + 0x10;
                let block = frame + 0x20;
                let sum_a = frame + 0x60;
                let sum_b = frame + 0x70;
                let sum_c = frame + 0x80;
                let saved = frame + 0x90;
                let member = e.call(MEMBER_8C, &args![node]).u32();
                e.call(0x004a_0bd0, &args![member, out_a]);
                e.call(POINT3_CTOR, &args![point, 0u32, 0u32, 0u32]);
                e.set_global(0x011d_e9d1, 1u8);
                let value = e.call(0x0064_47f0, &args![root_child]).f32();
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(0x0050_7700, &args![camera, value]);
                let frustum = e.call(MEMBER_8C_B, &args![root_child]).u32();
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(0x00a6_faf0, &args![camera, frustum]);
                let color = e.call(0x004a_0d10, &args![root_child]).u32();
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(SET_COLOR, &args![camera, color]);
                let source = e.call(0x0046_1130, &args![root_child]).u32();
                for k in 0..13 {
                    let word = e.mem.u32(source + 4 * k);
                    e.mem.set_u32(block + 4 * k, word);
                }
                let other = e.mem.u32(0x011e_07d0);
                let member = e.call(MEMBER_8C, &args![other]).u32();
                let sum = e.call(0x0043_9e90, &args![member, sum_a, out_a]).u32();
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(0x004f_00e0, &args![camera, sum]);
                let camera = pointer_get(e, this_addr + 0xa0);
                e.call(0x0068_8430, &args![camera, block]);
                let player_value = player(e);
                if e.call(0x0077_21a0, &args![player_value]).u32() != 0 {
                    let player_value = player(e);
                    if e.call(0x008a_8870, &args![player_value]).u8() == 0
                        && e.call(0x0052_5430, &args![0x011f_2250u32]).u8() == 0
                    {
                        let player_value = player(e);
                        let held = e.call(0x0077_21a0, &args![player_value]).u32();
                        let member = e.call(MEMBER_8C, &args![held]).u32();
                        let sum = e.call(0x0043_9e90, &args![member, sum_b, out_a]).u32();
                        let camera = pointer_get(e, this_addr + 0xa0);
                        e.call(0x004f_00e0, &args![camera, sum]);
                    }
                }
                let position = e.call(0x0043_c490, &args![node]).u32();
                for k in 0..3 {
                    let word = e.mem.u32(position + 4 * k);
                    e.mem.set_u32(saved + 4 * k, word);
                }
                e.call(0x0044_0460, &args![node, ZERO_VECTOR]);
                e.call(0x00a5_9c60, &args![node, point]);
                e.call(0x0044_0460, &args![node, saved]);
                let player_value = player(e);
                let pipboy_node = if e.call(0x0096_7ae0, &args![player_value]).u8() != 0 {
                    let pipboy = e.call(GET_PIPBOY, &args![]).u32();
                    e.call(0x0068_38b0, &args![pipboy]).u32()
                } else {
                    0
                };
                e.call(0x0054_6780, &args![node, 1u32]);
                if pipboy_node != 0 {
                    let member = e.call(MEMBER_8C, &args![pipboy_node]).u32();
                    let difference = e.call(0x0043_9ef0, &args![member, sum_c, out_a]).u32();
                    e.call(0x004f_00e0, &args![pipboy_node, difference]);
                }
                let camera = pointer_get(e, this_addr + 0xa0);
                let words = e.call(MEMBER_8C, &args![camera]).u32();
                let words = [e.mem.u32(words), e.mem.u32(words + 4), e.mem.u32(words + 8)];
                let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
                store_draw_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
                let words = [e.mem.u32(out_a), e.mem.u32(out_a + 4), e.mem.u32(out_a + 8)];
                let indexed = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
                store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
            });
        } else {
            e.set_global(0x011d_e9d1, 0u8);
        }
        let menu = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
        let queue = if menu == 0 {
            true
        } else {
            let again = e.call(GET_CURRENT_RENDERED_MENU, &args![]).u32();
            let pipboy = e.call(GET_PIPBOY, &args![]).u32();
            again == pipboy
        };
        if queue {
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            let camera = pointer_get(e, this_addr + 0xa0);
            let system = e.call(GET_MT_SYSTEM, &args![]).u32();
            e.call(
                ADD_ACCUM_TASK,
                &args![
                    system,
                    camera,
                    0u32,
                    node,
                    0u32,
                    0u32,
                    accumulator,
                    0u32,
                    0x16u32,
                    0u32
                ],
            );
        }
        mt_set_stage(e, 0, 0x16);
    });
}
// Typed from 008774a0
/// Tears the running game down to the main menu. `this` is an object whose
/// byte at `+4` is read (`004f1540`) and written back at the end
/// (`004f15a0`); `call_interface_step` (one stack word, read as a byte)
/// decides whether `007053f0` runs near the end. In order: saves that byte
/// and clears it; fades out the player's sound (`00877700`); calls
/// `007d6bd0` with 0 on the object of the global `0x011ddf38` (remembering
/// its byte result); ends all sounds of type -1 (`00ad8780` on the object
/// `00453a70` returns); disables the Pipboy radio (`008324e0`); removes the
/// player from his cell (`008d6f30` gives the cell, `0054ca90`); lets the
/// player's two nodes (`00950bb0` with 1 and 0) tell their owner (vtable
/// slot `0xc`, then slot `0xe8` of the owner's `009611e0` object); resets
/// the world object (`004539a0`, `007037c0` and `0061cc40` with
/// `0x7fffffff`), the obstacle manager (`006c0720`, `006c09f0`), the
/// garbage collector (`00868d70`), `00c459d0`, the player (vtable slot
/// `0x1cc`), the `0x011ddf38` object (`0084a840`), the process lists
/// (`00970d50`), the data handler (`004614e0`), the shader manager
/// (`00b4f5c0`, `00b631d0`), `Error`, the support menus (`00706320`) and
/// the world (`0045ac80`); then calls `007d6bd0` again with the remembered
/// result, resets the `Main` object (`008776e0`) and writes the saved
/// byte back.
pub fn fn_008774a0(e: &mut Engine, this: Ptr, call_interface_step: u8) {
    let saved_byte = e.call(0x004f_1540, &args![this]).u32() & 0xff;
    e.call(0x004f_15a0, &args![this, 0u32]);
    let player = e.mem.u32(PLAYER_OBJECT);
    typed_call!(FAMILY, 0x0087_7700, fn_00877700(e, Ptr::new(player)));
    let object: u32 = e.global(0x011d_df38);
    let remembered = e.call(0x007d_6bd0, &args![object, 0u32]).u32() & 0xff;
    let audio = e.call(0x0045_3a70, &args![]).u32();
    e.call(0x00ad_8780, &args![audio, 0xffff_ffffu32]);
    e.call(0x0083_24e0, &args![0u32]);
    let player = e.mem.u32(PLAYER_OBJECT);
    if e.call(0x008d_6f30, &args![player]).u32() != 0 {
        let player = e.mem.u32(PLAYER_OBJECT);
        let cell = e.call(0x008d_6f30, &args![player]).u32();
        e.call(0x0054_ca90, &args![cell, player]);
    }
    for flag in [1u32, 0] {
        let player = e.mem.u32(PLAYER_OBJECT);
        let node = e.call(GET_PLAYER_NODE, &args![player, flag]).u32();
        let owner = if node != 0 {
            e.vcall(node, 0xc, &args![]).u32()
        } else {
            0
        };
        if owner != 0 && e.call(0x0096_11e0, &args![owner]).u32() != 0 {
            let target = e.call(0x0096_11e0, &args![owner]).u32();
            e.vcall(target, 0xe8, &args![node]);
        }
    }
    let world = e.mem.u32(WORLD_OBJECT);
    e.call(0x0045_39a0, &args![world, 0u32, 0u32]);
    e.call(0x0070_37c0, &args![world, 0x7fff_ffffu32]);
    e.call(0x0061_cc40, &args![world, 0x7fff_ffffu32]);
    let manager = e.call(0x006c_0720, &args![]).u32();
    e.call(0x006c_09f0, &args![manager]);
    e.call(0x0086_8d70, &args![0u32]);
    e.call(0x00c4_59d0, &args![0u32]);
    let player = e.mem.u32(PLAYER_OBJECT);
    e.vcall(player, 0x1cc, &args![0u32, 0u32]);
    let object: u32 = e.global(0x011d_df38);
    e.call(0x0084_a840, &args![object]);
    e.call(0x0097_0d50, &args![0x011e_0e80u32]);
    let data_handler: u32 = e.global(0x011c_3f2c);
    e.call(0x0046_14e0, &args![data_handler]);
    let shader_manager = e.call(0x00b4_f5c0, &args![]).u32();
    e.call(0x00b6_31d0, &args![shader_manager]);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    e.call(0x0070_6320, &args![0u32]);
    let world = e.mem.u32(WORLD_OBJECT);
    e.call(0x0045_ac80, &args![world]);
    if call_interface_step != 0 {
        e.call(0x0070_53f0, &args![]);
    }
    let object: u32 = e.global(0x011d_df38);
    e.call(0x007d_6bd0, &args![object, remembered]);
    let main_object = e.mem.u32(MAIN_OBJECT);
    typed_call!(FAMILY, 0x0087_76e0, fn_008776e0(e, Ptr::new(main_object)));
    let main_object = e.mem.u32(MAIN_OBJECT);
    e.call(0x004f_15a0, &args![main_object, saved_byte]);
}

// Typed from 00877730
/// `Main::InitSky` (Xbox PDB). Inside a profiler scope (kind `0x21`, line
/// `0x26bd`): logs the message at `0x01082ec0` (`Error`), initialises the
/// sky object of the global `0x011dea20` (`Sky::Initialize`, `0063a630`,
/// Xbox PDB) with the `NiPointer`s `0x011deb34` and `0x011deb00`, sets the
/// sun light (vtable slot `0xdc` of the `0x011deda4` object, then
/// `ShadowSceneNode::SetSunLight`, `00b5aac0`), updates the properties of
/// the `0x011deb34` node and hands `00b8b200` the byte setting
/// `0x011deadc`; when that setting is non-zero builds a 0x24-byte property
/// object (`0049ec80`, then `0049ed90` with 1, `0049ede0` with 2,
/// `0050f9a0` with `0xff`) and attaches it to the `0x011deb34` node
/// (`NiAVObject::AttachProperty`, `00439410`). Finally gives both nodes a
/// zero position (`00a59c60`), updates the sun node's properties and
/// prepares both objects (`BSShaderManager::PrepareObject`, `00b57e30`).
/// (The exception frame is left out.)
/// No arguments (`main` calls it after `0046dd00` with nothing pushed; `ECX` is not read).
pub fn main_init_sky(e: &mut Engine) {
    with_profile_scope(e, 0x21, 0x26bd, |e| {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2ec0u32);
        let node_a = pointer_get(e, 0x011d_eb00);
        let node_b = pointer_get(e, 0x011d_eb34);
        let sky: u32 = e.global(0x011d_ea20);
        e.call(0x0063_a630, &args![sky, node_b, node_a]);
        let sun = pointer_get(e, 0x011d_eda4);
        let sky: u32 = e.global(0x011d_ea20);
        let sky_part = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let light = e.call(0x0043_b230, &args![sky_part]).u32();
        e.vcall(sun, 0xdc, &args![light, 1u32]);
        let sky: u32 = e.global(0x011d_ea20);
        let sun_light = e.call(0x0045_05a0, &args![sky]).u32();
        let scene = e.call(INDEXED_GLOBAL, &args![0u32]).u32();
        e.call(0x00b5_aac0, &args![scene, sun_light]);
        let node_b = pointer_get(e, 0x011d_eb34);
        e.call(0x00a5_a040, &args![node_b]);
        let setting = setting_byte(e, 0x011d_eadc);
        let target = e.call(GET_IMAGE_SPACE, &args![]).u32();
        e.call(0x00b8_b200, &args![target, setting as u32]);
        if setting_byte(e, 0x011d_eadc) != 0 {
            let block = e.call(0x00aa_13e0, &args![0x24u32]).u32();
            let property = if block != 0 {
                e.call(0x0049_ec80, &args![block]).u32()
            } else {
                0
            };
            e.call(0x0049_ed90, &args![property, 1u32]);
            e.call(0x0049_ede0, &args![property, 2u32]);
            e.call(0x0050_f9a0, &args![property, 0xffu32]);
            let node_b = pointer_get(e, 0x011d_eb34);
            e.call(0x0043_9410, &args![node_b, property]);
        }
        e.with_stack(0x20, |e, frame| {
            let first = frame.addr();
            let second = frame.addr() + 0x10;
            e.call(POINT3_CTOR, &args![first, 0.0f32, 0u32, 0u32]);
            let node_b = pointer_get(e, 0x011d_eb34);
            e.call(0x00a5_9c60, &args![node_b, first]);
            let sun = pointer_get(e, 0x011d_eda4);
            e.call(0x00a5_a040, &args![sun]);
            e.call(POINT3_CTOR, &args![second, 0.0f32, 0u32, 0u32]);
            let sun = pointer_get(e, 0x011d_eda4);
            e.call(0x00a5_9c60, &args![sun, second]);
        });
        let node_b = pointer_get(e, 0x011d_eb34);
        e.call(0x00b5_7e30, &args![node_b, 0u32, 0u32]);
        let sky: u32 = e.global(0x011d_ea20);
        let sky_part = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let light = e.call(0x0043_b230, &args![sky_part]).u32();
        e.call(0x00b5_7e30, &args![light, 0u32, 0u32]);
    });
}

// Typed from 00877950
/// Creates the registry-settings collection if needed (`00877960`) and
/// returns the global `0x01204368` that holds it.
pub fn fn_00877950(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x0087_7960, fn_00877960(e));
    e.global(REG_SETTING_COLLECTION)
}

// Typed from 00877960
/// If the global `0x01204368` is empty, allocates a 0x114-byte
/// `RegSettingCollection`, constructs it (`008779f0`) and stores it there
/// (the exception-handling frame of the compiled function is left out).
pub fn fn_00877960(e: &mut Engine) {
    if e.global::<u32>(REG_SETTING_COLLECTION) == 0 {
        let block = e.call(ALLOCATE_OBJECT, &args![0x114u32]).u32();
        let collection = if block != 0 {
            typed_call!(FAMILY, 0x0087_79f0, fn_008779f0(e, Ptr::new(block))).addr()
        } else {
            0
        };
        e.set_global(REG_SETTING_COLLECTION, collection);
    }
}

// Typed from 008779f0
/// `RegSettingCollection` constructor: the base constructor (`0044f700`),
/// then the vtable `0x01082ed8`. Returns `this`.
pub fn fn_008779f0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0044_f700, &args![this]);
    e.mem.set_u32(this.addr(), 0x0108_2ed8);
    this
}

// Typed from 00877a10
/// Calls `0044f650` on `this` (the base-class destructor body of the
/// `RegSettingCollection`) and returns its result.
pub fn fn_00877a10(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0044_f650, &args![this]).u32()
}

// Typed from 00877a50
/// `NiTArray<T *>::Add`: stores the value (a pointer to the word) at the
/// array's end (`m_usSize`) with `00877e10` and returns the index used.
pub fn fn_00877a50(e: &mut Engine, this: Ptr<NiTArray>, value_slot: u32) -> u32 {
    let end = e.get(this, NiTArray::m_usSize) as u32;
    typed_call!(FAMILY, 0x0087_7e10, fn_00877e10(e, this, end, value_slot))
}

// Typed from 00877a80
/// `BSTCommonScrapHeapMessageQueue<BSPackedTask>` constructor: the base
/// constructor (`00877d80`), the vtable `0x01082f04`, the scrap heap in
/// `+8`, an empty head at `+0xc` and the tail `+0x10` pointing at the head
/// slot. Returns `this`.
pub fn fn_00877a80(e: &mut Engine, this: Ptr, scrap_heap: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7d80, fn_00877d80(e, this));
    let at = this.addr();
    e.mem.set_u32(at, 0x0108_2f04);
    e.mem.set_u32(at + 8, scrap_heap);
    e.mem.set_u32(at + 0xc, 0);
    e.mem.set_u32(at + 0x10, at + 0xc);
    this
}

// Typed from 00877ac0
/// Destructor body of `BSTCommonScrapHeapMessageQueue<BSPackedTask>`: sets
/// its vtable (`0x01082f04`), pops every queued task (`006ec390`, the
/// identical `TryPop` body, into a 0x20-byte local) until it fails, then
/// runs the base destructor body (`00877b40`). (The stack-cookie check and
/// the exception frame are left out.)
pub fn fn_00877ac0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f04);
    e.with_stack(0x20, |e, task| {
        while e.call(0x006e_c390, &args![this, task]).u32() & 0xff != 0 {}
    });
    typed_call!(FAMILY, 0x0087_7b40, fn_00877b40(e, this));
}

// Typed from 00877b40
/// Destructor body of `BSTCommonMessageQueue<BSPackedTask>`: sets the
/// vtable `0x01082f24`, then runs `00877b60`.
pub fn fn_00877b40(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f24);
    typed_call!(FAMILY, 0x0087_7b60, fn_00877b60(e, this));
}

// Typed from 00877b60
/// Destructor body of `BSTMessageQueue<BSPackedTask>`: sets the vtable
/// `0x01082f44`.
pub fn fn_00877b60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f44);
}

// Typed from 00877b80
/// `BSTCommonMessageQueue<BSPackedTask>` scalar deleting destructor: the
/// body (`00877b40`), then frees `this` when bit 0 of `flags` is set.
/// Returns `this`.
pub fn fn_00877b80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7b40, fn_00877b40(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877bb0
/// `BSTMessageQueue<BSPackedTask>::_scalar_deleting_destructor_` (Xbox
/// PDB): the body (`00877b60`), then frees `this` when bit 0 of `flags`
/// is set. Returns `this`.
pub fn fn_00877bb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7b60, fn_00877b60(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877be0
/// `BSTCommonScrapHeapMessageQueue<BSPackedTask>::DoTryPush` (Xbox PDB):
/// takes a 0x24-byte node from the scrap heap at `+8` (`ScrapHeap::Allocate`,
/// `00aa54a0`, size `0x24`, the alignment word of `0x010a2720`), constructs
/// it in place (`006e6da0`, `00877db0`), copies the 32-byte task into the
/// node at `+4` and appends the node to the list (head `+0xc`, tail
/// `+0x10`). Always returns true. (The exception frame is left out.)
pub fn fn_00877be0(e: &mut Engine, this: Ptr, task: u32) -> bool {
    let at = this.addr();
    let heap = e.mem.u32(at + 8);
    let alignment: u32 = e.global(0x010a_2720);
    let node = e.call(0x00aa_54a0, &args![heap, 0x24u32, alignment]).u32();
    let placed = e.call(0x006e_6da0, &args![0x24u32, node]).u32();
    if placed != 0 {
        typed_call!(FAMILY, 0x0087_7db0, fn_00877db0(e, Ptr::new(placed)));
    }
    for word in 0..8 {
        let value = e.mem.u32(task + word * 4);
        e.mem.set_u32(node + 4 + word * 4, value);
    }
    if e.mem.u32(at + 0xc) == 0 {
        e.mem.set_u32(at + 0x10, at + 0xc);
    }
    let tail = e.mem.u32(at + 0x10);
    e.mem.set_u32(tail, node);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(at + 0x10, node);
    true
}

// Typed from 00877cc0
/// `BSTCommonScrapHeapMessageQueue<BSPackedTask>::DoTryPop` (Xbox PDB):
/// with an empty list returns false; otherwise copies the head node's
/// 32-byte task to `out`, unlinks the head, destroys it (`007b3fa0` with 0),
/// gives it back to the scrap heap (`ScrapHeap::Deallocate`, `00aa5610`) and
/// returns true.
pub fn fn_00877cc0(e: &mut Engine, this: Ptr, out: u32) -> bool {
    let at = this.addr();
    let head = e.mem.u32(at + 0xc);
    if head == 0 {
        return false;
    }
    for word in 0..8 {
        let value = e.mem.u32(head + 4 + word * 4);
        e.mem.set_u32(out + word * 4, value);
    }
    let next = e.mem.u32(head);
    e.mem.set_u32(at + 0xc, next);
    e.call(0x007b_3fa0, &args![head, 0u32]);
    let heap = e.mem.u32(at + 8);
    e.call(0x00aa_5610, &args![heap, head]);
    true
}

// Typed from 00877d30
/// Sets the byte at `+0x40` to 1.
pub fn fn_00877d30(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x40, 1);
}

// Typed from 00877d50
/// `BSTCommonScrapHeapMessageQueue<BSPackedTask>::_scalar_deleting_destructor_`
/// (Xbox PDB): the destructor body (`00877ac0`), then frees `this` when bit
/// 0 of `flags` is set. Returns `this`.
pub fn fn_00877d50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7ac0, fn_00877ac0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877d80
/// `BSTCommonMessageQueue<BSPackedTask>` constructor: the base constructor
/// (`00877df0`), the vtable `0x01082f24` and a zero word at `+4`. Returns
/// `this`.
pub fn fn_00877d80(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0087_7df0, fn_00877df0(e, this));
    e.mem.set_u32(this.addr(), 0x0108_2f24);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 00877db0
/// Constructor of a queue node: the next pointer (`+0`) and the 32-byte
/// task (`+4`) are zeroed. Returns `this`.
pub fn fn_00877db0(e: &mut Engine, this: Ptr) -> Ptr {
    for word in 0..9 {
        e.mem.set_u32(this.addr() + word * 4, 0);
    }
    this
}

// Typed from 00877df0
/// `BSTMessageQueue<BSPackedTask>` constructor: the vtable `0x01082f44`.
/// Returns `this`.
pub fn fn_00877df0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0108_2f44);
    this
}

// Typed from 00877e10
/// `NiTArray<T *>` store with growth: when `index` is at or past the
/// capacity (`m_usMaxSize`), resizes to `m_usGrowBy + index` (`0096ad30`);
/// then stores the word at `value_slot` at `index` (`00877e50`). Returns
/// `index`.
pub fn fn_00877e10(e: &mut Engine, this: Ptr<NiTArray>, index: u32, value_slot: u32) -> u32 {
    let capacity = e.get(this, NiTArray::m_usMaxSize) as u32;
    if index >= capacity {
        let grow_by = e.get(this, NiTArray::m_usGrowBy) as u32;
        e.call(0x0096_ad30, &args![this, grow_by.wrapping_add(index)]);
    }
    typed_call!(FAMILY, 0x0087_7e50, fn_00877e50(e, this, index, value_slot));
    index
}

// Typed from 00877e50
/// `NiTArray<T *>::SetAt` body: stores the word at `value_slot` at `index`,
/// keeping `m_usSize` (one past the highest index) and `m_usESize` (the
/// number of elements different from the null word at `0x01011d78`) right.
#[allow(clippy::cast_possible_truncation)] // The 16-bit size store, as the exe's.
pub fn fn_00877e50(e: &mut Engine, this: Ptr<NiTArray>, index: u32, value_slot: u32) {
    let null: u32 = e.global(0x0101_1d78);
    let value = e.mem.u32(value_slot);
    let size = e.get(this, NiTArray::m_usSize) as u32;
    let base = e.get(this, NiTArray::m_pBase);
    let element = base.wrapping_add(index.wrapping_mul(4));
    let count = e.get(this, NiTArray::m_usESize);
    if index >= size {
        e.set(this, NiTArray::m_usSize, index.wrapping_add(1) as u16);
        if value != null {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if value != null {
        if e.mem.u32(element) == null {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if e.mem.u32(element) != null {
        e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
    }
    e.mem.set_u32(element, value);
}

// Typed from 00877f10
/// `SettingT<RegSettingCollection>` constructor: the base constructor
/// (`00404920`, with the two stack words), the vtable `0x010839ac`, then
/// registers `this` with the collection (vtable slot `4` of what `00877950`
/// returns). Returns `this`. (The exception frame is left out.)
pub fn fn_00877f10(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(0x0040_4920, &args![this, first, second]);
    e.mem.set_u32(this.addr(), 0x0108_39ac);
    let collection = typed_call!(FAMILY, 0x0087_7950, fn_00877950(e));
    e.vcall(collection, 4, &args![this]);
    this
}

// Typed from 00877f90
/// `SettingT<RegSettingCollection>::_scalar_deleting_destructor_` (Xbox
/// PDB): the destructor body (`00877fc0`, outside this range), then frees
/// `this` when bit 0 of `flags` is set. Returns `this`.
pub fn fn_00877f90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0087_7fc0, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}
// Typed from 00876ad0
/// Cdecl. Builds the INI file name into `buffer` (`0x104` bytes) and
/// prepares the folders around it. Formats `".\%s"` twice (`00406d00`,
/// a `_snprintf`-style call, with the strings in `0x011a2ff4` and
/// `0x011a2ff0`) and reads `GetPrivateProfileIntA("General",
/// "bUseMyGamesDirectory", 1, buffer)` (import slot `0x00fdf0c4`) after
/// each. When both answer nonzero it makes the per-user folders
/// (`SHGetFolderPathA`, slot `0x00fdf274`, with the folder ids `0x1c` and
/// `5`; `00406d50` appends `"\FalloutNV\"`, `"\My Games\"`,
/// `"FalloutNV\"`; `CreateDirectoryA`, slot `0x00fdf0b8`) and copies the
/// paths with `00406d30` into the buffers `0086d480` and `004dc110`
/// return; otherwise both buffers get `".\"`. The result is the buffer of
/// `004dc110` followed by the string in `0x011a2ff0`. The three file names
/// of `00c3bb80`, `00c3bbd0` and `00c3bc20` are deleted (`DeleteFileA`,
/// slot `0x00fdf0d4`); when the INI file does not exist (`_access`,
/// `00ecbf05`) `"Fallout_default.ini"` is copied to it (`CopyFileA`, slot
/// `0x00fdf1b8`).
///
/// The `/GS` cookie check at the end is not translated.
pub fn fn_00876ad0(e: &mut Engine, buffer: u32) {
    e.with_stack(0x300, |e, frame| {
        let frame = frame.addr();
        let folder = frame;
        let default_file = frame + 0x110;
        let mut ok = true;
        let first: u32 = e.global(0x011a_2ff4);
        e.call(0x0040_6d00, &args![buffer, 0x104u32, 0x0108_2dc4u32, first]);
        if e.call(
            0x00fd_f0c4,
            &args![0x0105_d548u32, 0x0108_2dacu32, 1u32, buffer],
        )
        .u32()
            == 0
        {
            ok = false;
        }
        let second: u32 = e.global(0x011a_2ff0);
        e.call(
            0x0040_6d00,
            &args![buffer, 0x104u32, 0x0108_2dc4u32, second],
        );
        if ok
            && e.call(
                0x00fd_f0c4,
                &args![0x0105_d548u32, 0x0108_2dacu32, 1u32, buffer],
            )
            .u32()
                == 0
        {
            ok = false;
        }
        if ok {
            e.mem.set_u8(buffer, 0);
            e.call(0x00fd_f274, &args![0u32, 0x1cu32, 0u32, 0u32, folder]);
            e.call(0x0040_6d50, &args![folder, 0x104u32, 0x0108_2da0u32]);
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            let target = e.call(0x0086_d480, &args![]).u32();
            e.call(0x0040_6d30, &args![target, 0x104u32, folder]);
            e.call(0x00fd_f274, &args![0u32, 5u32, 0u32, 0u32, folder]);
            e.call(0x0040_6d50, &args![folder, 0x104u32, 0x0108_2d94u32]);
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            e.call(0x0040_6d50, &args![folder, 0x104u32, 0x0108_2d88u32]);
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            let target = e.call(0x004d_c110, &args![]).u32();
            e.call(0x0040_6d30, &args![target, 0x104u32, folder]);
        } else {
            let target = e.call(0x0086_d480, &args![]).u32();
            e.call(0x0040_6d30, &args![target, 0x104u32, 0x0108_2d84u32]);
            let target = e.call(0x004d_c110, &args![]).u32();
            e.call(0x0040_6d30, &args![target, 0x104u32, 0x0108_2d84u32]);
        }
        let source = e.call(0x004d_c110, &args![]).u32();
        e.call(0x0040_6d30, &args![buffer, 0x104u32, source]);
        let name: u32 = e.global(0x011a_2ff0);
        e.call(0x0040_6d50, &args![buffer, 0x104u32, name]);
        for handle in [0x00c3_bb80u32, 0x00c3_bbd0, 0x00c3_bc20] {
            let value = e.call(handle, &args![]).u32();
            e.call(0x00fd_f0d4, &args![value]);
        }
        if e.call(0x00ec_bf05, &args![buffer, 0u32]).i32() == -1 {
            e.call(0x0040_6d30, &args![default_file, 0x104u32, 0x0108_2d70u32]);
            e.call(0x00fd_f1b8, &args![default_file, buffer, 1u32]);
        }
    });
}
