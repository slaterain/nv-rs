//! `ProcessLists` (its Xbox PDB source unit): the passes over the high-process (level 0) actors
//! each frame. AI thread 1: the level-0 update (`0096bcd0`: each actor's own update, a
//! character's package check when it is due, the rest while the player sleeps and the followers
//! kept or let go, then the excess dead, `00977130`), the animation step (`0096cca0`), the
//! slot-0x350 pass and its task (`0096cda0`, `0096cf60`), the ragdoll pass, `Actor::Update` for
//! the actors to process (`0096c7c0`), the magic pass and a visitor over one level (`0096bbc0`).
//! AI thread 2: the movement pass (`0096db30`) and the player's detection pass (`0096c330`).
//! Main: the temporary change list and its followers, the player's followers check and the
//! actors close to the player's insert, sort and rebuild.
//!
//! Each walks the process array with its level's start and end (the process family's), the
//! element store (the dispatch family's) and the leaf tests directly; the actors' and processes'
//! own slots stay virtual unless they hold a known body (the character test, slot 0x100, and the
//! excess dead's two process slots are answered in place), and the heavy callees (the profiling
//! scope, the health calls, the temporary change list) stay by address. The one
//! getter bodies are done in place: the process level (`00931850`), the extra data list
//! (`005d43c0`, +0x44), the parent cell (`008d6f30`, +0x40), the package's procedure
//! (`0041ca90`), the list's empty test (`008256d0`) and the frame time (`0084d030`).
//!
//! **Floats:** the hour less 1.0 (both exact floats, rounded to a float), the detection spread
//! (an integer count times the frame time, exact in a double, then stored as a float) and the
//! excess dead's timer less the time (one subtraction, stored as a float): each the same on either
//! thread's precision. The movement pass's time above level 0 is double maths stored as a float:
//! the AI threads' 53-bit result; no caller of the exe reaches it (`008c7bd0`, `008c7f50` and
//! `FastTravel` pass level 0). The rest are moved, compared, or loaded with `FLD` (which quiets a
//! signalling NaN).

use super::low_process::{delete_list, list_empty, new_list, process_level};
use super::middle_low_process::{check_for_new_package, procedure, procedure_index_running};
use super::{
    actor_ammo, actor_core_packages, actor_p2_frame, actor_p3, actor_p6b, actor_reactions,
    mobile_object, movement, movement_step, word_as, FAMILY,
};
use crate::{cell_refs, dispatch, extra_data, process, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The profiling scope's enter and leave and the name of the source file the exe passes.
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SOURCE_FILE: u32 = 0x0108_c11c;
/// The player and the byte that, when set, stops the per-actor updates.
const PLAYER: u32 = 0x011d_ea3c;
const UPDATES_DISABLED: u32 = 0x011e_0e34;
/// The characters counted by the level-0 update (`ProcessLists` +0x103b0).
const CHARACTER_COUNT: u32 = 0x103b0;
/// The frame timer (its float at +0xc: `0084d030`), the game calendar and the float the resting
/// characters regain (2.0, `010162c0`).
const FRAME_TIMER: u32 = 0x011f_6394;
const CALENDAR: u32 = 0x011d_e7b8;
const REST_AMOUNT: u32 = 0x0101_62c0;
/// An actor's extra data list (+0x44, `005d43c0`), its parent cell (+0x40, `008d6f30`) and
/// `bProcessMe` (+0xbc); a followers extra's list (+0xc).
const EXTRA_LIST: u32 = 0x44;
const PARENT_CELL: u32 = 0x40;
const PROCESS_ME: u32 = 0xbc;
const FOLLOWER_LIST: u32 = 0xc;
/// By address: `Calendar::GetHour` (`00867da0`), the cell's test (`00450ff0`) and the lists' add (`00905820`, the item) and push (`005ae3d0`, its
/// address).
const GET_HOUR: u32 = 0x0086_7da0;
const CELL_TEST: u32 = 0x0045_0ff0;
const LIST_ADD_ITEM: u32 = 0x0090_5820;
const LIST_PUSH: u32 = 0x005a_e3d0;
/// Actor slots: `IsActor` (+0x100), the 3D node (+0x1d0), the update with the time (+0x25c), the
/// animation step (+0x268) and `Actor::Update` (+0x2f8); the process's package check (+0x24).
const SLOT_IS_ACTOR: u32 = 0x100;
/// The two bodies slot 0x100 holds: `Actor`'s (`008d0360`, true) and the references' (`0047c850`,
/// false).
const IS_ACTOR_TRUE: u32 = 0x008d_0360;
const IS_ACTOR_FALSE: u32 = 0x0047_c850;
const SLOT_GET_NODE: u32 = 0x1d0;
const SLOT_UPDATE: u32 = 0x25c;
const SLOT_ANIMATION_STEP: u32 = 0x268;
const SLOT_ACTOR_UPDATE: u32 = 0x2f8;
/// The byte the level-0 update clears first (`008c8bd0`).
const LEVEL_0_BYTE: u32 = 0x011e_01dd;
/// The game's own process lists (`011e0e80`), which the movement pass walks.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The slot-0x350 pass: the bool setting's value address (`00408d60`) and the game's switch at
/// `011f126c`; the scrap array of actors (constructor, destructor, `AddUninitialized`); the task's
/// build (`0087cf10`), the parallel task manager (global `01202df4`), its run of a split task
/// (`00c44c90`) and the task body (`0096cf60`).
const SETTING_VALUE: u32 = 0x0040_8d60;
const TASKLET_SETTING: u32 = 0x011f_126c;
const SCRAP_CONSTRUCT: u32 = 0x0097_8ae0;
const SCRAP_DESTRUCT: u32 = 0x0097_8b60;
const SCRAP_PUSH: u32 = 0x007c_b2e0;
const TASK_BUILD: u32 = 0x0087_cf10;
const TASK_MANAGER: u32 = 0x0120_2df4;
const TASK_RUN: u32 = 0x00c4_4c90;
const SLOT_350_TASK: u32 = 0x0096_cf60;
/// The ragdoll pass: an actor's ragdoll controller (+0xac), its test (`00552490`), the node's test
/// (`00552470`), the dialogue with the player (`00933840`); the fade-in skip
/// (`HighProcess::SkipFadeIn`, `008ff030`).
const RAGDOLL_CONTROLLER: u32 = 0xac;
const RAGDOLL_TEST: u32 = 0x0055_2490;
const NODE_TEST: u32 = 0x0055_2470;
const SKIP_FADE_IN: u32 = 0x008f_f030;
/// The player's followers: the float the kept ones get (`01084838`).
const FOLLOWER_DELAY: u32 = 0x0108_4838;
/// The movement pass: the frame timer's milliseconds (`00825c00`), 1000.0 (a double), the process's
/// move (`008e51b0`) and the two other objects' moves (`009bec10`, `009ae580`).
const MILLISECONDS: u32 = 0x0082_5c00;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
const PROCESS_MOVE: u32 = 0x008e_51b0;
const MOVE_224: u32 = 0x009b_ec10;
const MOVE_220: u32 = 0x009a_e580;
/// The detection pass: the spread's upper end (5.0, a float), the call for an empty level or the
/// first index (`008c8bb0`), `TESObjectREFR::GetDistanceFromReference` (`005723b0`), the test
/// before a check (`00437bd0`), the fader manager and its alpha (`FaderManager::GetFaderAlpha`,
/// `007014e0`), `RandomFloat` (`00476b70`), the detection level (`008a0d10`), the reaction test
/// (`00705cf0`), a setting's value address (`00403e20`) and the two
/// settings, the report (`00966f20`) and
/// `PlayerCharacter::RemovePerceivedActor` (`00967350`).
const SPREAD_CAP: u32 = 0x0101_712c;
const EMPTY_LEVEL: u32 = 0x008c_8bb0;
const DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
const CHECK_TEST: u32 = 0x0043_7bd0;
const FADER_MANAGER: u32 = 0x011d_8804;
const FADER_ALPHA: u32 = 0x0070_14e0;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const DETECTION_LEVEL: u32 = 0x008a_0d10;
const REACTION_TEST: u32 = 0x0070_5cf0;
const SETTING_ADDRESS: u32 = 0x0040_3e20;
const CLOSE_SETTING: u32 = 0x011c_cf94;
const REPORT_SETTING: u32 = 0x011d_13c8;
const REPORT: u32 = 0x0096_6f20;
const REMOVE_PERCEIVED: u32 = 0x0096_7350;
/// The temporary change list (`TempShouldMoveList`, +0x78), its contains test (`005f65d0`) and
/// the desired process level (`009334b0`).
const TEMP_CHANGE_LIST: u32 = 0x78;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const DESIRED_LEVEL: u32 = 0x0093_34b0;
/// The package check's test: the frame count (`00524c90`), 0.8 (a float) and the node's test
/// against them (`00b4e030`).
const FRAME_COUNT: u32 = 0x0052_4c90;
const NODE_LIMIT: u32 = 0x0103_0ff0;
const NODE_TEST_LIMIT: u32 = 0x00b4_e030;
/// More actor slots: `SetNeedToChangeProcess` (+0xd8), +0x160, the walk's +0x220 (and +0x224,
/// `mobile_object::slot_224`; objects that are not actors), +0x22c, the check's +0x2b0, +0x2b4 (a
/// float) and +0x2b8, the move (+0x348), +0x350 and +0x434; the process's +0x70 (accepts a
/// detection), +0x22c, +0x280, +0x360, +0x5f8 and +0x5fc.
const SLOT_CHANGE_PROCESS: u32 = 0xd8;
const SLOT_160: u32 = 0x160;
const SLOT_220: u32 = 0x220;
const SLOT_22C: u32 = 0x22c;
const SLOT_2B0: u32 = 0x2b0;
const SLOT_2B4: u32 = 0x2b4;
const SLOT_2B8: u32 = 0x2b8;
const SLOT_MOVE: u32 = 0x348;
/// The actors' movement step (`00886cb0`, slot 0x348 of `Character` and `Creature`).
const MOVEMENT_STEP: u32 = 0x0088_6cb0;
const SLOT_350: u32 = 0x350;
const SLOT_434: u32 = 0x434;
const SLOT_ACCEPTS: u32 = 0x70;
const SLOT_360: u32 = 0x360;
const SLOT_5F8: u32 = 0x5f8;
const SLOT_5FC: u32 = 0x5fc;
/// The magic pass's `Actor::UpdateMagic` (`008c3c40`); the process's package (+0x27c) and +0xc8.
const SLOT_PACKAGE: u32 = 0x27c;
const SLOT_C8: u32 = 0xc8;

/// The process array (the lists' +4), a level's start and end and the object at an index.
fn array_at(this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(4))
}
fn level_start(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    typed_call!(
        process::FAMILY,
        0x005d_e0f0,
        process::array::level_head(e, array_at(this), level)
    )
}
fn level_end(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    typed_call!(
        process::FAMILY,
        0x005b_e5c0,
        process::array::level_tail(e, array_at(this), level)
    )
}
fn object_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0096_8670,
        dispatch::refs::array_item(e, array_at(this), index)
    )
}

/// The process object of an actor (`008d8520`, its word at +0x68).
fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// Whether an object is a character (its slot 0x100): in place when the slot holds `Actor`'s
/// `008d0360` (`MOV AL, 1`) or a reference's `0047c850` (`XOR AL, AL`), through the slot otherwise.
fn is_actor(e: &mut Engine, object: u32) -> bool {
    match crate::slot_target(e, object, SLOT_IS_ACTOR) {
        IS_ACTOR_TRUE => true,
        IS_ACTOR_FALSE => false,
        _ => e.vcall(object, SLOT_IS_ACTOR, &[]).bool(),
    }
}

/// A double stored as the float the exe stores (`FSTP dword`).
fn stored(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

// Typed from 0096bbc0
/// The visitor pass (`thiscall(lists, visitor)`, `RET 4`): for the level the visitor's word +4
/// names (asked twice: the end first, then the start), each actor that is not null and not
/// `00576d30` goes to the visitor's slot 0.
pub fn visit_level(e: &mut Engine, this: Ptr, visitor: u32) {
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, visitor));
    let end = level_end(e, this, level);
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, visitor));
    let mut index = level_start(e, this, level);
    while index < end {
        let actor = object_at(e, this, index);
        if actor != 0 && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor)) {
            e.vcall(visitor, 0, &args![actor]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096c7c0
/// `Actor::Update` for the actors to process (`thiscall(lists)`): every character of level 0 (the
/// end asked again each step) whose `bProcessMe` (+0xbc) is set gets its slot 0x2f8 with 0.0.
pub fn update_actors(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0 {
            e.vcall(actor, SLOT_ACTOR_UPDATE, &args![0.0f32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096cca0
/// The animation step (`thiscall(lists)`): every character of level 0 (the end asked again each
/// step) with a 3D node (slot 0x1d0, asked after its parent cell is read), neither form flag 0x20
/// nor 0x800, a parent cell that passes `00450ff0` and `bProcessMe` set gets its slot 0x268 with
/// 0.0.
pub fn animation_step(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
            let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
            if node != 0
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                && cell != 0
                && e.call(CELL_TEST, &args![cell]).bool()
                && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0
            {
                e.vcall(actor, SLOT_ANIMATION_STEP, &args![0.0f32]);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096bcd0
/// The level-0 update (no map name; `thiscall(lists, time, unused)`, `RET 8`), inside its
/// profiling scope (line 0x235): `008c8bd0` first and the character count cleared; then each
/// actor of level 0 (the end asked again each step) that is not null and not `00576d30`:
/// with neither form flag 0x20 nor 0x800, a process object of level 0 and updates not disabled, a
/// character is counted, and one that `008b0520` holds for goes to its process's package check
/// (slot 0x24 with 0) and `008c8fd0(process, 1)`, every other actor to its slot 0x25c with
/// `time`; a character regains 2.0 health and fatigue while the player sleeps or rests; then,
/// unless it went to the package check, its followers are kept or let go ([`level_0_followers`]).
/// An actor that fails the first tests with form flag 0x800 goes to the temporary change list.
/// Last `00977130` with the frame time.
pub fn update_high(e: &mut Engine, this: Ptr, time: f32, _unused: u32) {
    e.with_stack(8, |e, scope| {
        e.call(
            SCOPE_ENTER,
            &args![scope, 0x2au32, 1u32, SOURCE_FILE, 0x235u32],
        );
        // `008c8bd0`, in place.
        e.mem.set_u8(LEVEL_0_BYTE, 0);
        e.mem.set_u32(this.addr().wrapping_add(CHARACTER_COUNT), 0);
        let mut index = level_start(e, this, 0);
        while index < level_end(e, this, 0) {
            let actor = object_at(e, this, index);
            if actor != 0
                && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor))
            {
                level_0_actor(e, this, actor, time);
            }
            index = index.wrapping_add(1);
        }
        let step = x87_quiet_bits(e.mem.u32(FRAME_TIMER + 0xc));
        typed_call!(
            super::FAMILY,
            0x0097_7130,
            remove_excess_dead(e, this, f32::from_bits(step))
        );
        e.call(SCOPE_LEAVE, &args![scope]);
    });
}

/// One actor of [`update_high`]'s loop.
fn level_0_actor(e: &mut Engine, this: Ptr, actor: u32, time: f32) {
    let eligible = !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        && process_of(e, actor) != 0
        && process_level(e, actor) == 0
        && e.mem.u8(UPDATES_DISABLED) == 0;
    if !eligible {
        if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)) {
            typed_call!(
                super::FAMILY,
                0x0096_e870,
                add_to_temp_change_list(e, this, actor)
            );
        }
        return;
    }
    let character = is_actor(e, actor);
    if character {
        let at = this.addr().wrapping_add(CHARACTER_COUNT);
        let count = e.mem.u32(at);
        e.mem.set_u32(at, count.wrapping_add(1));
    }
    let checked = character
        && typed_call!(
            super::FAMILY,
            0x008b_0520,
            package_check_due(e, Ptr::new(actor))
        );
    if checked {
        let process = process_of(e, actor);
        check_for_new_package(e, process, actor, 0);
        let process = process_of(e, actor);
        // `008c8fd0(process, 1)`, in place.
        e.mem.set_u8(process.wrapping_add(0x2c7), 1);
    } else {
        e.vcall(actor, SLOT_UPDATE, &args![x87_quiet_bits(time.to_bits())]);
    }
    if character {
        let player = e.mem.u32(PLAYER);
        if movement::sleeping(e, player) {
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(REST_AMOUNT)));
            typed_call!(
                FAMILY,
                0x0088_b510,
                super::actor_update::restore_health(e, Ptr::new(actor), amount)
            );
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(REST_AMOUNT)));
            typed_call!(
                FAMILY,
                0x0088_b5a0,
                super::actor_update::restore_fatigue(e, Ptr::new(actor), amount)
            );
        }
    }
    if !checked {
        level_0_followers(e, actor);
    }
}

/// The followers of a level-0 actor (with a followers extra): its follower list copied; each
/// follower other than the player with a process keeps following while its package
/// (`GetPackageSetAsPcurrent`, or the extra package when it has one) has procedure 1 or 7, and
/// then, unless its process level is 0, its process is told the hour less 1.0
/// (`ProcessSetHour`); the others are let go. Those let go are removed from the extra, both
/// lists emptied and deleted, and an emptied follower list removes the extra.
fn level_0_followers(e: &mut Engine, actor: u32) {
    let extra = actor.wrapping_add(EXTRA_LIST);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    )
    .addr();
    if followers == 0 {
        return;
    }
    let removed = new_list(e);
    let copy = new_list(e);
    let mut node = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        e.call(LIST_ADD_ITEM, &args![copy, node]);
        node = e.mem.u32(node.wrapping_add(4));
    }
    let player = e.mem.u32(PLAYER);
    e.with_stack(4, |e, local| {
        let mut node = copy;
        while node != 0 && e.mem.u32(node) != 0 {
            let follower = e.mem.u32(node);
            e.mem.set_u32(local.addr(), follower);
            if follower != 0 && follower != player && process_of(e, follower) != 0 {
                let current = typed_call!(
                    FAMILY,
                    0x0088_1510,
                    actor_core_packages::package_set_as_current(e, Ptr::new(follower))
                );
                let package = match typed_call!(
                    extra_data::FAMILY,
                    0x0041_cb10,
                    extra_data::packages::package(e, follower.wrapping_add(EXTRA_LIST))
                ) {
                    0 => current,
                    extra_package => extra_package,
                };
                if package == 0 || !matches!(procedure(e, package), 1 | 7) {
                    e.call(LIST_PUSH, &args![removed, local]);
                } else if process_level(e, follower) != 0 {
                    let hour = e.call(GET_HOUR, &args![CALENDAR]).f32();
                    let earlier = hour - 1.0;
                    let process = process_of(e, follower);
                    typed_call!(
                        dispatch::FAMILY,
                        0x0069_3d50,
                        dispatch::refs::set_hour(e, Ptr::new(process), earlier)
                    );
                }
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
    });
    let mut node = removed;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, follower)
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    delete_list(e, removed);
    delete_list(e, copy);
    let list = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    if list_empty(e, list) {
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}

/// Whether the slot-0x350 pass (`0096cda0`) takes an actor: a 3D node (slot 0x1d0), neither form
/// flag 0x20 nor 0x800, then a parent cell (+0x40, read after the node and the flags, as
/// `0096cda0` reads it: once here where the exe reads it for the test and again for `00450ff0`,
/// which nothing between writes) that passes `00450ff0`, and `bProcessMe` set.
fn processable(e: &mut Engine, actor: u32) -> bool {
    let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
    if node == 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
    {
        return false;
    }
    let cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
    cell != 0
        && e.call(CELL_TEST, &args![cell]).bool()
        && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0
}

// Typed from 0096cda0
/// The slot-0x350 pass (`thiscall(lists)`; AI thread 1, after the animation step): every
/// character of level 0 (its start and end asked once, before the switch) that the animation
/// step would take ([`processable`]) gets its slot 0x350; with the game's switch at `011f126c` on,
/// the actors go into a scrap array instead, which goes to the parallel task manager (`0096cf60`
/// on each) when it holds any. An empty level returns before the scrap array is made.
pub fn update_slot_350(e: &mut Engine, this: Ptr) {
    let first = level_start(e, this, 0);
    let last = level_end(e, this, 0);
    let setting = e.call(SETTING_VALUE, &args![TASKLET_SETTING]).u32();
    let tasklets = e.mem.u8(setting) != 0;
    if last == first {
        return;
    }
    e.with_stack(0x30, |e, frame| {
        let scrap = frame.addr();
        let slot = scrap.wrapping_add(0x14);
        let task = scrap.wrapping_add(0x20);
        e.call(SCRAP_CONSTRUCT, &args![scrap]);
        let mut index = first;
        while index < last {
            let actor = object_at(e, this, index);
            if actor != 0 && is_actor(e, actor) && processable(e, actor) {
                if tasklets {
                    e.mem.set_u32(slot, actor);
                    e.call(SCRAP_PUSH, &args![scrap, slot]);
                } else {
                    e.vcall(actor, SLOT_350, &[]);
                }
            }
            index = index.wrapping_add(1);
        }
        // The scrap array's count (+8, `0044ddc0`), read twice as the exe does.
        if e.mem.u32(scrap.wrapping_add(8)) != 0 {
            let queued = e.mem.u32(scrap.wrapping_add(8));
            e.call(TASK_BUILD, &args![task, SLOT_350_TASK, scrap, queued]);
            let manager = e.mem.u32(TASK_MANAGER);
            e.call(TASK_RUN, &args![manager, task]);
        }
        e.call(SCRAP_DESTRUCT, &args![scrap]);
    });
}

// Typed from 0096cf60
/// The task body of [`update_slot_350`] (`cdecl(scrap, index)`): slot 0x350 of the actor at
/// `index` of the scrap array (`006a7ad0`, its element block at +4, in place).
pub fn slot_350_task(e: &mut Engine, scrap: u32, index: u32) {
    let element = e
        .mem
        .u32(scrap.wrapping_add(4))
        .wrapping_add(index.wrapping_mul(4));
    let actor = e.mem.u32(element);
    e.vcall(actor, SLOT_350, &[]);
}

// Typed from 0096cb50
/// The ragdoll pass (`thiscall(lists)`; AI thread 2): for every character of level 0 (the end
/// asked again each step) whose ragdoll controller (+0xac) passes `00552490`: with a 3D node
/// (slot 0x1d0, asked again for the test) that fails `00552470` and no dialogue with the player
/// (`00933840`), the ragdoll and face step ([`actor_p2_frame::ragdoll_face_step`] with 1);
/// otherwise the controller's byte +0x50 is set (`0096cc80`).
/// The 3D node is asked even when the controller is missing or fails.
pub fn ragdoll_pass(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
            let ragdoll_ok = ragdoll != 0 && e.call(RAGDOLL_TEST, &args![ragdoll]).bool();
            let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
            let handled = node != 0 && ragdoll_ok && {
                let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
                !e.call(NODE_TEST, &args![node]).bool()
                    && !typed_call!(
                        FAMILY,
                        0x0093_3840,
                        mobile_object::in_dialogue_with_player(e, Ptr::new(actor))
                    )
            };
            if handled {
                typed_call!(
                    FAMILY,
                    0x0088_8970,
                    actor_p2_frame::ragdoll_face_step(e, Ptr::new(actor), 1)
                );
            } else if ragdoll_ok {
                set_ragdoll_byte(e, Ptr::new(ragdoll), 1);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096cc80
/// The ragdoll controller's byte +0x50 (`thiscall(controller, byte)`, `RET 4`).
pub fn set_ragdoll_byte(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x50), value);
}

// Typed from 0096cfa0
/// The skip of the fade-in (`thiscall(lists)`): for every character from index 0 to level 0's end
/// (asked again each step), `HighProcess::SkipFadeIn(process, actor)` (`008ff030`, by address)
/// with its process object (0 when it has none).
pub fn skip_fade_in(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let process = process_of(e, actor);
            e.call(SKIP_FADE_IN, &args![process, actor]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096d520
/// The player's followers check (no words; `ECX` not read; AI thread 1, after the level-0
/// update): with a followers extra on the player, its list is copied; each follower other than
/// the player with a process keeps following while its package (`GetPackageSetAsPcurrent`, or the
/// extra package when it has one) has procedure 1 or 7, and then, unless its process level is 0,
/// gets slot 0x434 with 0, `Actor::EndInterruptPackage(0)` and slot 0x25c with the float at
/// `01084838`; the others are let go: removed from the player's extra, both lists emptied and
/// deleted, and an emptied follower list removes the extra.
pub fn check_player_followers(e: &mut Engine) {
    let player = e.mem.u32(PLAYER);
    let extra = player.wrapping_add(EXTRA_LIST);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    )
    .addr();
    if followers == 0 {
        return;
    }
    let dropped = new_list(e);
    let all = new_list(e);
    let mut node = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        e.call(LIST_ADD_ITEM, &args![all, node]);
        node = e.mem.u32(node.wrapping_add(4));
    }
    let mut node = all;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        if follower != player && process_of(e, follower) != 0 {
            let current = typed_call!(
                FAMILY,
                0x0088_1510,
                actor_core_packages::package_set_as_current(e, Ptr::new(follower))
            );
            let package = match typed_call!(
                extra_data::FAMILY,
                0x0041_cb10,
                extra_data::packages::package(e, follower.wrapping_add(EXTRA_LIST))
            ) {
                0 => current,
                extra_package => extra_package,
            };
            if package == 0 || !matches!(procedure(e, package), 1 | 7) {
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), follower);
                    e.call(LIST_PUSH, &args![dropped, local]);
                });
            } else if process_level(e, follower) != 0 {
                e.vcall(follower, SLOT_434, &args![0u32]);
                typed_call!(
                    FAMILY,
                    0x0088_1680,
                    actor_core_packages::end_interrupt_package(e, Ptr::new(follower), false)
                );
                let delay = e.mem.u32(FOLLOWER_DELAY);
                e.vcall(follower, SLOT_UPDATE, &args![delay]);
            }
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    let mut node = dropped;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, follower)
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    delete_list(e, dropped);
    delete_list(e, all);
    let list = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    if list_empty(e, list) {
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}

// Typed from 0096db30
/// The movement pass of one level (`thiscall(lists, time, flag, level)`, `RET 0xc`, `this` not
/// read; AI thread 2 runs it for level 0): over the process lists' array (`00717e50` on
/// `011e0e80`: its +4), every object that is not `00576d30`: a character gets slot 0x348 with a
/// time and `flag` (level 0: `time`; otherwise the frame timer's milliseconds (`00825c00`) over
/// 1000.0 less its process's last hour (`007df1f0`), in doubles stored as a float, and kept for
/// the next ones), then at level 0 `008e51b0(process, actor)`; any other object gets
/// `009bec10(object, 0.0)` when its slot 0x224 holds, else `009ae580(object, 0.0)` when its slot
/// 0x220 does.
pub fn movement_pass(e: &mut Engine, _this: Ptr, time: f32, flag: u8, level: u32) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut time = time;
    let mut index = level_start(e, lists, level);
    while index < level_end(e, lists, level) {
        let object = object_at(e, lists, index);
        let skip = object != 0
            && typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object));
        if !skip {
            if object != 0 && is_actor(e, object) {
                if level != 0 {
                    let milliseconds = e.call(MILLISECONDS, &args![FRAME_TIMER]).u32();
                    let now = f64::from(milliseconds)
                        / f64::from_bits(e.mem.u64(MILLISECONDS_PER_SECOND));
                    // `008d8520` in place here and below: the actor's word at +0x68.
                    let process = e.mem.u32(object.wrapping_add(0x68));
                    let last = typed_call!(
                        process::FAMILY,
                        0x007d_f1f0,
                        process::levels::hour_last_processed(e, Ptr::new(process))
                    );
                    time = stored(now - f64::from(last));
                }
                // `FLD`/`FSTP` of the time onto the stack (0096dc11): a signalling NaN quieted.
                // The actors' own step (`00886cb0`) as a typed call when the slot holds it.
                let quiet = f32::from_bits(x87_quiet_bits(time.to_bits()));
                if crate::slot_target(e, object, SLOT_MOVE) == MOVEMENT_STEP {
                    typed_call!(
                        FAMILY,
                        0x0088_6cb0,
                        movement_step::step(e, Ptr::new(object), quiet, u32::from(flag))
                    );
                } else {
                    e.vcall(object, SLOT_MOVE, &args![quiet, flag]);
                }
                if level == 0 {
                    let process = e.mem.u32(object.wrapping_add(0x68));
                    e.call(PROCESS_MOVE, &args![process, object]);
                }
            } else if mobile_object::slot_224(e, object) {
                // Slot 0x224 in place for its known bodies (`008d0360`, `005725b0`), as `Move` does.
                e.call(MOVE_224, &args![object, 0.0f32]);
            } else if e.vcall(object, SLOT_220, &[]).bool() {
                e.call(MOVE_220, &args![object, 0.0f32]);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096c330
/// The player's perception pass over level 0 (`thiscall(lists)`; AI thread 2): the spread, the
/// level's end times the frame time stored as a float, no more than the float at `0101712c`
/// (`0040ebd0`, in place); with no actor `008c8bb0(player, 0)`. Then each character (the end
/// asked again each step) goes to [`perceive`].
pub fn detection_pass(e: &mut Engine, this: Ptr) {
    let count = level_end(e, this, 0);
    let frame = f32::from_bits(x87_quiet_bits(e.mem.u32(FRAME_TIMER + 0xc)));
    let spread = stored(f64::from(frame) * f64::from(count));
    let cap = f32::from_bits(x87_quiet_bits(e.mem.u32(SPREAD_CAP)));
    let spread = if cap > spread { spread } else { cap };
    let spread = x87_quiet_bits(spread.to_bits());
    if count == 0 {
        let player = e.mem.u32(PLAYER);
        e.call(EMPTY_LEVEL, &args![player, 0u32]);
    }
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            perceive(e, actor, index, spread);
        }
        index = index.wrapping_add(1);
    }
}

/// One character of [`detection_pass`]: with `bProcessMe` and a 3D node, its distance to the
/// player is read (`GetDistanceFromReference(player, 0, 0)`, stored as a float); the player itself
/// is skipped (the base data's test `0047c850` answers false: no skip). Its slot 0x2b4 (stored as
/// a float) below 0.0, with neither `00437bd0` nor its slot 0x22c (with 0), starts a check when
/// the fader's alpha is not above 0.0 (a NaN is): slot 0x2b0 gets `RandomFloat(0.0, spread)`;
/// unless the slot 0x20 of its form's extra data (`004181e0`, +0x20, in place) +0x30 holds and
/// when its process's slot 0x70 accepts it, [`detect`]. Otherwise a negative one is removed from
/// the perceived actors and its slot 0x2b8 runs. The first index runs `008c8bb0(player, 0)` after
/// the slot is read.
fn perceive(e: &mut Engine, actor: u32, index: u32, spread: u32) {
    if e.mem.u8(actor.wrapping_add(PROCESS_ME)) == 0
        || e.vcall(actor, SLOT_GET_NODE, &[]).u32() == 0
    {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let distance = e
        .call(DISTANCE_FROM_REFERENCE, &args![actor, player, 0u32, 0u32])
        .f64();
    let distance = stored(distance);
    if actor == player {
        return;
    }
    let value = stored(e.vcall(actor, SLOT_2B4, &[]).f64());
    if index == 0 {
        e.call(EMPTY_LEVEL, &args![player, 0u32]);
    }
    let negative = value < 0.0;
    if negative
        && !e.call(CHECK_TEST, &args![actor]).bool()
        && !e.vcall(actor, SLOT_22C, &args![0u32]).bool()
    {
        let fader = e.mem.u32(FADER_MANAGER);
        let alpha = e.call(FADER_ALPHA, &args![fader, 1u32]).f64();
        if alpha > 0.0 || alpha.is_nan() {
            return;
        }
        let random = stored(e.call(RANDOM_FLOAT, &args![0.0f32, spread]).f64());
        e.vcall(actor, SLOT_2B0, &args![x87_quiet_bits(random.to_bits())]);
        let data = e.mem.u32(actor.wrapping_add(0x20)).wrapping_add(0x30);
        if e.vcall(data, 0x20, &[]).bool() {
            return;
        }
        let process = process_of(e, actor);
        if e.vcall(process, SLOT_ACCEPTS, &args![actor]).bool() {
            detect(e, actor, distance);
        }
        return;
    }
    if negative {
        e.call(REMOVE_PERCEIVED, &args![player, actor]);
    }
    e.vcall(actor, SLOT_2B8, &[]);
}

/// The detection of a character [`perceive`] checks: its detection level against the player
/// (`Actor::GetDetectionLevelAgainstActor`, `008a0d10`, with the crouch byte +0x104 and two stack
/// bytes it may set) and its hostility (`GetShouldAttackActor` with a reaction word it may set,
/// `IsInCombatWithActor`, or a reaction of 0 or 1 with `00705cf0` on its form's extra data +0x90
/// and not `ShouldSkipFallOutBehavior(6)`). Closer than the setting `011ccf94`: inserted near the
/// player (`0096e3c0`); a level above the setting `011d13c8` reports it (`00966f20(player, actor,
/// hostile, 0)`), else a noticed or unseen one (`.., 1`), else it is removed from the perceived
/// actors.
fn detect(e: &mut Engine, actor: u32, distance: f32) {
    e.with_stack(8, |e, locals| {
        let noticed = locals.addr();
        let unseen = noticed.wrapping_add(1);
        let reaction = noticed.wrapping_add(4);
        e.mem.set_u8(noticed, 0);
        let crouching = e.mem.u8(actor.wrapping_add(0x104));
        e.mem.set_u8(unseen, 0);
        let player = e.mem.u32(PLAYER);
        let level = e
            .call(
                DETECTION_LEVEL,
                &args![
                    player,
                    1u32,
                    actor,
                    noticed,
                    u32::from(crouching),
                    0u32,
                    0u32,
                    unseen
                ],
            )
            .i32();
        e.mem.set_u32(reaction, 0);
        let mut hostile = typed_call!(
            FAMILY,
            0x008b_06d0,
            actor_reactions::should_attack_actor(
                e,
                Ptr::new(actor),
                Ptr::new(player),
                false,
                Ptr::new(reaction),
                false
            )
        ) || typed_call!(
            FAMILY,
            0x008b_c700,
            actor_p6b::in_combat_with_actor(e, Ptr::new(actor), player)
        );
        if !hostile && matches!(e.mem.u32(reaction), 0 | 1) {
            let data = e.mem.u32(actor.wrapping_add(0x20)).wrapping_add(0x90);
            hostile = e.call(REACTION_TEST, &args![data]).bool()
                && !typed_call!(
                    FAMILY,
                    0x008a_78f0,
                    actor_ammo::should_skip_fall_out_behavior(e, Ptr::new(actor), 6u32)
                );
        }
        let close = e.call(SETTING_ADDRESS, &args![CLOSE_SETTING]).u32();
        if f32::from_bits(e.mem.u32(close)) > distance {
            typed_call!(
                super::FAMILY,
                0x0096_e3c0,
                insert_close_to_player(e, Ptr::new(PROCESS_LISTS), actor)
            );
        }
        let report = e.call(SETTING_ADDRESS, &args![REPORT_SETTING]).u32();
        let threshold = f32::from_bits(e.mem.u32(report));
        if f64::from(threshold) < f64::from(level) {
            e.call(REPORT, &args![player, actor, u32::from(hostile), 0u32]);
        } else if e.mem.u8(unseen) != 0 || e.mem.u8(noticed) != 0 {
            e.call(REPORT, &args![player, actor, u32::from(hostile), 1u32]);
        } else {
            e.call(REMOVE_PERCEIVED, &args![player, actor]);
        }
    });
}

// Typed from 0096e870
/// `ProcessLists::AddActorToTempChangeList` (Xbox PDB; `thiscall(lists, actor)`, `RET 4`): an
/// actor already on the list (`005f65d0`) stays as it is; anything else that is not a character
/// is told to change process (slot 0xd8 with 1) and pushed. A character with a process is too,
/// with its byte +0x82 set, when its slot 0x22c (with 0) holds, its process level (+0x28) is not
/// the desired one (`009334b0`), its process's slot 0x360 holds, form flag 0x20 is set or the
/// player sleeps or rests.
pub fn add_to_temp_change_list(e: &mut Engine, this: Ptr, actor: u32) {
    let list = this.addr().wrapping_add(TEMP_CHANGE_LIST);
    let present = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), actor);
        e.call(LIST_CONTAINS, &args![list, local]).bool()
    });
    if present {
        return;
    }
    let push = |e: &mut Engine| {
        e.vcall(actor, SLOT_CHANGE_PROCESS, &args![1u32]);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), actor);
            e.call(LIST_PUSH, &args![list, local]);
        });
    };
    if !is_actor(e, actor) {
        push(e);
        return;
    }
    let process = process_of(e, actor);
    if process == 0 {
        return;
    }
    let level = e.mem.u32(process.wrapping_add(0x28));
    let desired = e.call(DESIRED_LEVEL, &args![actor]).u32();
    let change = e.vcall(actor, SLOT_22C, &args![0u32]).bool()
        || level != desired
        || {
            let process = process_of(e, actor);
            e.vcall(process, SLOT_360, &[]).bool()
        }
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || {
            let player = e.mem.u32(PLAYER);
            movement::sleeping(e, player)
        };
    if change {
        push(e);
        e.mem.set_u8(actor.wrapping_add(0x82), 1);
    }
}

// Typed from 008b0520
/// The test before a level-0 character's package check (`thiscall(actor)`): false
/// when its slot 0x160 holds; when its process's slot 0x22c names an object, only one of
/// procedure 5 or 6 (`0041ca90`, in place) whose process's slot 0x280 answers goes on; a process
/// whose slot 0x5fc holds gets slot 0x5f8 with 0 and false; then true when the 3D node (slot
/// 0x1d0) answers its slot 0x10 and `00b4e030(node, 00524c90(), 0.8)` fails.
pub fn package_check_due(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.vcall(actor, SLOT_160, &[]).bool() {
        return false;
    }
    let process = process_of(e, actor);
    let object = e.vcall(process, SLOT_22C, &[]).u32();
    if object != 0 {
        let goes_on = matches!(procedure(e, object), 5 | 6) && {
            let process = process_of(e, actor);
            procedure_index_running(e, process) != 0
        };
        if !goes_on {
            return false;
        }
    }
    let process = process_of(e, actor);
    if e.vcall(process, SLOT_5FC, &[]).bool() {
        let process = process_of(e, actor);
        e.vcall(process, SLOT_5F8, &args![0u32]);
        return false;
    }
    let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
    if node != 0 && e.vcall(node, 0x10, &[]).u32() != 0 {
        let first = e.call(FRAME_COUNT, &[]).u32();
        let limit = e.mem.u32(NODE_LIMIT);
        if !e.call(NODE_TEST_LIMIT, &args![node, first, limit]).bool() {
            return true;
        }
    }
    false
}

// Typed from 008c8bd0
/// Clears the byte at `011e01dd` (no words; the AI task manager's), the level-0 update's start.
pub fn clear_level_0_byte(e: &mut Engine) {
    e.mem.set_u8(LEVEL_0_BYTE, 0);
}

// Typed from 008c8fd0
/// A process's byte +0x2c7 (`thiscall(process, byte)`, `RET 4`; the AI task manager's).
pub fn set_package_step(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x2c7), value);
}

// Typed from 009784c0
/// The magic pass (`thiscall(lists)`; AI thread 1, before the level-0 update): `Actor::UpdateMagic`
/// (`008c3c40`, by address, two zero words) for every character of level 0 (the end asked again
/// each step).
pub fn update_magic(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            typed_call!(
                FAMILY,
                0x008c_3c40,
                super::actor_update::update_magic(e, Ptr::new(actor), false, false)
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096e9b0
/// The temporary change list's followers (`thiscall(lists)`; the main loop runs it): for each
/// character on the list (+0x78) that is not `00576d30`, with a process whose slot 0x27c names a
/// package: a package of procedure 2 (`0041ca90`, in place) whose leader (`00881650`, asked again)
/// is a character tells the process slot 0xc8 (`actor, package, 0`); any other package with a
/// leader that is a character other than the player makes it follow (`Actor::AddFollower`,
/// `008bc790`).
pub fn temp_list_followers(e: &mut Engine, this: Ptr) {
    let mut node = this.addr().wrapping_add(TEMP_CHANGE_LIST);
    while node != 0 && e.mem.u32(node) != 0 {
        let object = e.mem.u32(node);
        if is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            let process = process_of(e, object);
            if process != 0 && e.vcall(process, SLOT_PACKAGE, &[]).u32() != 0 {
                let leader = typed_call!(
                    FAMILY,
                    0x0088_1650,
                    actor_core_packages::current_package_target(e, Ptr::new(object))
                );
                let process = process_of(e, object);
                let package = e.vcall(process, SLOT_PACKAGE, &[]).u32();
                if package != 0 && procedure(e, package) == 2 {
                    let leader = typed_call!(
                        FAMILY,
                        0x0088_1650,
                        actor_core_packages::current_package_target(e, Ptr::new(object))
                    );
                    if leader != 0 && is_actor(e, leader) {
                        let process = process_of(e, object);
                        e.vcall(process, SLOT_C8, &args![object, package, 0u32]);
                    }
                } else if leader != 0 && is_actor(e, leader) && leader != e.mem.u32(PLAYER) {
                    typed_call!(
                        FAMILY,
                        0x008b_c790,
                        actor_p6b::add_follower(e, Ptr::new(object), leader)
                    );
                }
            }
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
}

/// The level-0 update's end: `fRemoveExcessDeadTimer` (+0x103bc), the byte `00525420` answers
/// (in place), the settings' value addresses (a float's `00403e20` by address, an integer's
/// `0043d4d0`: its +4, in place) and the settings, the largest float (`01016970`), the
/// death test (`00577de0`), `IsDead` (`005722c0`), the actor's list `0056ac90`, the fade of a dead
/// actor (`008feb60`), the stack list's destructor (`0046ffb0`) and the list's clear (`00470470`)
/// and construct (`0096a2d0`).
const DEAD_TIMER: u32 = 0x103bc;
const PROCESSING_PAUSED: u32 = 0x011d_ea2a;
const DEAD_TIMER_SETTINGS: [u32; 2] = [0x011d_0a84, 0x011d_1530];
const COLLECTED_SETTINGS: [u32; 2] = [0x011d_0cd8, 0x011d_0964];
const SEEN_SETTINGS: [u32; 2] = [0x011d_09a0, 0x011d_08f8];
const LARGEST_FLOAT: u32 = 0x0101_6970;
const DEATH_TEST: u32 = 0x0057_7de0;
const IS_DEAD: u32 = 0x0057_22c0;
const FADE_DEAD: u32 = 0x008f_eb60;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const SLOT_610: u32 = 0x610;
const SLOT_4B0: u32 = 0x4b0;
/// The bodies `HighProcess` holds in those two slots.
const DEAD_TIME: u32 = 0x008d_8f90;
const SLOT_610_BODY: u32 = 0x008d_9610;

// Typed from 00977130
/// The excess dead (`thiscall(lists, time)`, `RET 4`; the level-0 update's end): the timer at
/// +0x103bc counts down by `time` (in doubles, stored as a float); when it is no longer positive
/// (a NaN is), every character of level 0 (from index 0; the end asked again each step) that is
/// not `00576d30` is seen, and collected on a stack list when its +0x108 is 2, its process is at
/// level 0 with neither slot 0x610 nor its own slot 0x160, neither `00577de0` nor `IsDead(0)`
/// holds, its process's slot 0x4b0 (a float) is below 0.0 and its list `0056ac90` is missing or
/// empty. Processing not held back with 25 or more seen picks the settings `011d1530` (the
/// timer), `011d0964` (the collected minimum) and `011d08f8` (the seen minimum), otherwise
/// `011d0a84`, `011d0cd8` and `011d09a0`. With both minimums met: held back or not, the first
/// collected are faded (`008feb60(process, actor)`) while more than the minimum remain in the
/// first case; in the other only the one whose slot 0x4b0 is smallest.
pub fn remove_excess_dead(e: &mut Engine, this: Ptr, time: f32) {
    let timer_at = this.addr().wrapping_add(DEAD_TIMER);
    let timer = stored(f64::from(f32::from_bits(e.mem.u32(timer_at))) - f64::from(time));
    e.mem.set_u32(timer_at, timer.to_bits());
    if timer.is_nan() || timer > 0.0 {
        return;
    }
    e.with_stack(8, |e, list| {
        let list = list.addr();
        e.call(LIST_CONSTRUCT, &args![list]);
        let mut collected = 0u32;
        let mut seen = 0u32;
        let mut index = 0u32;
        while index < level_end(e, this, 0) {
            let actor = object_at(e, this, index);
            if actor != 0
                && is_actor(e, actor)
                && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor))
            {
                seen = seen.wrapping_add(1);
                if excess_dead(e, actor) {
                    collected = collected.wrapping_add(1);
                    e.with_stack(4, |e, local| {
                        e.mem.set_u32(local.addr(), actor);
                        e.call(LIST_ADD_ITEM, &args![list, local]);
                    });
                }
            }
            index = index.wrapping_add(1);
        }
        let quiet = e.mem.u8(PROCESSING_PAUSED) != 0 && seen >= 0x19;
        let pick = usize::from(quiet);
        let reload = e
            .call(SETTING_ADDRESS, &args![DEAD_TIMER_SETTINGS[pick]])
            .u32();
        let reload = e.mem.u32(reload);
        // `FLD`/`FSTP` twice (0097733b, 00977354): a signalling NaN quieted.
        e.mem.set_u32(timer_at, x87_quiet_bits(reload));
        let minimum_collected = e.mem.u32(COLLECTED_SETTINGS[pick].wrapping_add(4));
        let minimum_seen = e.mem.u32(SEEN_SETTINGS[pick].wrapping_add(4));
        if collected >= minimum_collected && seen >= minimum_seen {
            if quiet {
                let mut node = list;
                while node != 0 && !list_empty(e, node) && collected >= minimum_collected {
                    let actor = e.mem.u32(node);
                    if actor != 0 {
                        let process = process_of(e, actor);
                        e.call(FADE_DEAD, &args![process, actor]);
                        collected = collected.wrapping_sub(1);
                    }
                    node = e.mem.u32(node.wrapping_add(4));
                }
            } else {
                let mut best = 0u32;
                let mut best_value = f32::from_bits(e.mem.u32(LARGEST_FLOAT));
                let mut node = list;
                while node != 0 && !list_empty(e, node) {
                    let actor = e.mem.u32(node);
                    if actor != 0 {
                        let better = best == 0 || {
                            let process = process_of(e, actor);
                            best_value > dead_time(e, process)
                        };
                        if better {
                            best = actor;
                            let process = process_of(e, actor);
                            best_value = dead_time(e, process);
                        }
                    }
                    node = e.mem.u32(node.wrapping_add(4));
                }
                if best != 0 {
                    let process = process_of(e, best);
                    e.call(FADE_DEAD, &args![process, best]);
                }
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, Ptr::new(list))
        );
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, Ptr::new(list))
        );
    });
}

/// The process's slot 0x4b0 (a float): `HighProcess`' `008d8f90` in place (`FLD` of its float at
/// +0x330) when the slot holds it.
fn dead_time(e: &mut Engine, process: u32) -> f32 {
    if crate::slot_target(e, process, SLOT_4B0) == DEAD_TIME {
        f32::from_bits(x87_quiet_bits(e.mem.u32(process.wrapping_add(0x330))))
    } else {
        e.vcall(process, SLOT_4B0, &[]).f32()
    }
}

/// The process's slot 0x610: `HighProcess`' `008d9610` in place (its word at +0x3e8) when the slot
/// holds it.
fn slot_610(e: &mut Engine, process: u32) -> u32 {
    if crate::slot_target(e, process, SLOT_610) == SLOT_610_BODY {
        e.mem.u32(process.wrapping_add(0x3e8))
    } else {
        e.vcall(process, SLOT_610, &[]).u32()
    }
}

/// Whether [`remove_excess_dead`] collects a character it has seen.
fn excess_dead(e: &mut Engine, actor: u32) -> bool {
    if e.mem.u32(actor.wrapping_add(0x108)) != 2 {
        return false;
    }
    let process = process_of(e, actor);
    let collect = process != 0
        && e.mem.u32(process.wrapping_add(0x28)) == 0
        && slot_610(e, process) == 0
        && !e.vcall(actor, SLOT_160, &[]).bool()
        && !e.call(DEATH_TEST, &args![actor]).bool()
        && !e.call(IS_DEAD, &args![actor, 0u32]).bool()
        && dead_time(e, process) < 0.0;
    collect
        && match typed_call!(
            cell_refs::FAMILY,
            0x0056_ac90,
            cell_refs::refr_members::enable_children(e, actor)
        ) {
            0 => true,
            _ => {
                let inner = typed_call!(
                    cell_refs::FAMILY,
                    0x0056_ac90,
                    cell_refs::refr_members::enable_children(e, actor)
                );
                list_empty(e, inner)
            }
        }
}

/// The actors close to the player: their array (+0x88, 50 words), their count (+0x150), the lock
/// (+0x10300, the dispatch family's enter and leave), the integer setting that caps them
/// (`011cde2c`, its +4: `0043d4d0` in place), the character controller (`009306d0`),
/// `DistanceListCompareFn` (`00970ee0`) and the move of the array's tail
/// (`008661e0`, `memmove_s`).
const CLOSE_ACTORS: u32 = 0x88;
const CLOSE_COUNT: u32 = 0x150;
const CLOSE_LOCK: u32 = 0x10300;
const CLOSE_CAPACITY: i32 = 50;
const CLOSE_CAP_SETTING: u32 = 0x011c_de2c;
const DISTANCE_COMPARE: u32 = 0x0097_0ee0;
const MEMMOVE: u32 = 0x0086_61e0;

fn close_lock(e: &mut Engine, this: Ptr) {
    let lock = Ptr::new(this.addr().wrapping_add(CLOSE_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, 0u32)
    );
}

fn close_unlock(e: &mut Engine, this: Ptr) {
    let lock = Ptr::new(this.addr().wrapping_add(CLOSE_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
}

/// The slot of the close actor `i`.
fn close_slot(this: Ptr, i: i32) -> u32 {
    this.addr()
        .wrapping_add(CLOSE_ACTORS)
        .wrapping_add((i as u32).wrapping_mul(4))
}

fn close_count(e: &Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr().wrapping_add(CLOSE_COUNT))
}

fn close_cap(e: &Engine) -> i32 {
    e.mem.i32(CLOSE_CAP_SETTING.wrapping_add(4))
}

/// An actor's distance key: its character controller's distance, none without a controller.
fn distance_key(e: &mut Engine, actor: u32) -> Option<f32> {
    match typed_call!(
        FAMILY,
        0x0093_06d0,
        mobile_object::char_controller(e, Ptr::new(actor))
    ) {
        0 => None,
        controller => Some(typed_call!(
            FAMILY,
            0x008a_3b50,
            actor_p3::fn_008a3b50(e, word_as(controller))
        )),
    }
}

// Typed from 0096e3c0
/// `ProcessLists::InsertActorCloseToPlayer` (Xbox PDB; `thiscall(lists, actor)`, `RET 4`): an
/// actor with a character controller goes into the distance-sorted array under the lock, unless
/// it is there already: before the first entry with a controller whose distance is above its own
/// (a NaN on either side goes on), when that index is below 50 and the cap (`011cde2c`); the rest
/// moves up one (`memmove_s`), and the count grows while below both.
pub fn insert_close_to_player(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == 0 {
        return;
    }
    let Some(distance) = distance_key(e, actor) else {
        return;
    };
    close_lock(e, this);
    let count = close_count(e, this);
    let present = (0..count).any(|i| e.mem.u32(close_slot(this, i)) == actor);
    if !present {
        let mut i = 0i32;
        while i < close_count(e, this) {
            let other = e.mem.u32(close_slot(this, i));
            if let Some(other_distance) = distance_key(e, other) {
                if distance < other_distance {
                    break;
                }
            }
            i += 1;
        }
        if i < CLOSE_CAPACITY && i < close_cap(e) {
            let moved = (CLOSE_CAPACITY - 1 - i) as u32;
            let slot = close_slot(this, i);
            e.call(
                MEMMOVE,
                &args![slot.wrapping_add(4), 200u32, slot, moved * 4],
            );
            e.mem.set_u32(slot, actor);
            let count = close_count(e, this);
            if count < close_cap(e) && count < CLOSE_CAPACITY {
                e.mem
                    .set_u32(this.addr().wrapping_add(CLOSE_COUNT), (count + 1) as u32);
            }
        }
    }
    close_unlock(e, this);
}

// Typed from 0096e570
/// `ProcessLists::SortActorsCloseToPlayer` (Xbox PDB; `thiscall(lists)`; the player's update runs
/// it): a shell sort (gaps 1, 4, 13, ...) of the actors close to the player with
/// `DistanceListCompareFn` under the lock, then the last entries cleared while the count is above
/// the cap (`011cde2c`).
pub fn sort_close_to_player(e: &mut Engine, this: Ptr) {
    close_lock(e, this);
    let high = close_count(e, this) - 1;
    let mut gap = 1i32;
    while gap <= high / 9 {
        gap = gap * 3 + 1;
    }
    while gap > 0 {
        let mut i = gap;
        while i <= high {
            let item = e.mem.u32(close_slot(this, i));
            let mut j = i;
            while j >= gap {
                let before = e.mem.u32(close_slot(this, j - gap));
                if e.call(DISTANCE_COMPARE, &args![item, before]).i32() >= 0 {
                    break;
                }
                e.mem.set_u32(close_slot(this, j), before);
                j -= gap;
            }
            e.mem.set_u32(close_slot(this, j), item);
            i += 1;
        }
        gap /= 3;
    }
    while close_count(e, this) > close_cap(e) {
        let count = close_count(e, this);
        e.mem.set_u32(close_slot(this, count).wrapping_sub(4), 0);
        e.mem
            .set_u32(this.addr().wrapping_add(CLOSE_COUNT), (count - 1) as u32);
    }
    close_unlock(e, this);
}

// Typed from 00977660
/// `ProcessLists::RebuildActorsCloseToPlayer` (Xbox PDB; `thiscall(lists)`): the array of the
/// actors close to the player emptied under its lock (the count and the 200 bytes, `memset` in
/// place); then every level-0 object from index 0 (the end asked again each step; an object that
/// is not a character keeps the last character seen) whose distance to the player is below the
/// setting `011ccf94` is inserted into the game's lists (`011e0e80`), which are sorted last.
pub fn rebuild_close_to_player(e: &mut Engine, this: Ptr) {
    close_lock(e, this);
    e.mem.set_u32(this.addr().wrapping_add(CLOSE_COUNT), 0);
    for i in 0..CLOSE_CAPACITY {
        e.mem.set_u32(close_slot(this, i), 0);
    }
    close_unlock(e, this);
    let lists = Ptr::new(PROCESS_LISTS);
    let mut actor = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 {
            let player = e.mem.u32(PLAYER);
            let distance = e
                .call(DISTANCE_FROM_REFERENCE, &args![actor, player, 0u32, 0u32])
                .f32();
            let close = e.call(SETTING_ADDRESS, &args![CLOSE_SETTING]).u32();
            if distance < f32::from_bits(e.mem.u32(close)) {
                typed_call!(
                    super::FAMILY,
                    0x0096_e3c0,
                    insert_close_to_player(e, lists, actor)
                );
            }
        }
        index = index.wrapping_add(1);
    }
    typed_call!(super::FAMILY, 0x0096_e570, sort_close_to_player(e, lists));
}
