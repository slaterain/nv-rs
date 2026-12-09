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
//! scope, the package and health calls, the temporary change list) stay by address. The one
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
//!
//! The second part (batch ai-056, `006abe40` to `00974420`) adds the scrap array's reallocation,
//! the animation scenegraph update and its task, the `ProcessLists` constructor and destructor,
//! the reference add and remove, the temporary change list (the main thread's level changes), the
//! fast-travel advance, the actors close to the player (their removal and membership), the
//! calendar publication, the actor and faction searches, the crime lists and their helpers, the
//! alarm broadcasts, the combat target pass, the fatigue pass, the follower list, the notice
//! value, the furniture placement pass and the temporary effect lists. The same conventions
//! hold: list nodes are walked through the leaf accessors, embedded extra data lists are read at
//! their offset, and callees that are not native stay by address.

use super::low_process::{delete_list, list_empty, new_list, process_level};
use super::middle_low_process::{check_for_new_package, procedure, procedure_index_running};
use super::{mobile_object, movement, movement_step, FAMILY};
use crate::scene;
use crate::{cell_refs, dispatch, extra_data, process};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits, x87_store32};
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
/// By address: `Actor::GetPackageSetAsPcurrent` (`00881510`), `Calendar::GetHour` (`00867da0`),
/// the cell's test (`00450ff0`) and the lists' add (`00905820`, the item) and push (`005ae3d0`, its
/// address).
const PACKAGE_SET_AS_CURRENT: u32 = 0x0088_1510;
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
/// (`00552470`), the dialogue with the player (`00933840`), the ragdoll update (`00888970`); the
/// fade-in skip (`HighProcess::SkipFadeIn`, `008ff030`).
const RAGDOLL_CONTROLLER: u32 = 0xac;
const RAGDOLL_TEST: u32 = 0x0055_2490;
const NODE_TEST: u32 = 0x0055_2470;
const RAGDOLL_UPDATE: u32 = 0x0088_8970;
const SKIP_FADE_IN: u32 = 0x008f_f030;
/// The player's followers: `Actor::EndInterruptPackage` (`00881680`) and the float the kept ones
/// get (`01084838`).
const END_INTERRUPT_PACKAGE: u32 = 0x0088_1680;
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
/// `007014e0`), `RandomFloat` (`00476b70`), the detection level (`008a0d10`), `GetShouldAttackActor`
/// (`008b06d0`), `IsInCombatWithActor` (`008bc700`), the reaction test (`00705cf0`),
/// `ShouldSkipFallOutBehavior` (`008a78f0`), a setting's value address (`00403e20`) and the two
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
const SHOULD_ATTACK: u32 = 0x008b_06d0;
const IN_COMBAT_WITH: u32 = 0x008b_c700;
const REACTION_TEST: u32 = 0x0070_5cf0;
const SKIP_BEHAVIOR: u32 = 0x008a_78f0;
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
/// The magic pass's `Actor::UpdateMagic` (`008c3c40`); the temporary change list's leader
/// (`00881650`), `Actor::AddFollower` (`008bc790`) and the process's package (+0x27c) and +0xc8.
const LEADER: u32 = 0x0088_1650;
const ADD_FOLLOWER: u32 = 0x008b_c790;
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
                let current = e.call(PACKAGE_SET_AS_CURRENT, &args![follower]).u32();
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
/// (`00933840`), `00888970(actor, 1)`; otherwise the controller's byte +0x50 is set (`0096cc80`).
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
                e.call(RAGDOLL_UPDATE, &args![actor, 1u32]);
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
            let current = e.call(PACKAGE_SET_AS_CURRENT, &args![follower]).u32();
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
                e.call(END_INTERRUPT_PACKAGE, &args![follower, 0u32]);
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
        let mut hostile = e
            .call(SHOULD_ATTACK, &args![actor, player, 0u32, reaction, 0u32])
            .bool()
            || e.call(IN_COMBAT_WITH, &args![actor, player]).bool();
        if !hostile && matches!(e.mem.u32(reaction), 0 | 1) {
            let data = e.mem.u32(actor.wrapping_add(0x20)).wrapping_add(0x90);
            hostile = e.call(REACTION_TEST, &args![data]).bool()
                && !e.call(SKIP_BEHAVIOR, &args![actor, 6u32]).bool();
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
                let leader = e.call(LEADER, &args![object]).u32();
                let process = process_of(e, object);
                let package = e.vcall(process, SLOT_PACKAGE, &[]).u32();
                if package != 0 && procedure(e, package) == 2 {
                    let leader = e.call(LEADER, &args![object]).u32();
                    if leader != 0 && is_actor(e, leader) {
                        let process = process_of(e, object);
                        e.vcall(process, SLOT_C8, &args![object, package, 0u32]);
                    }
                } else if leader != 0 && is_actor(e, leader) && leader != e.mem.u32(PLAYER) {
                    e.call(ADD_FOLLOWER, &args![object, leader]);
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
/// (`011cde2c`, its +4: `0043d4d0` in place), the character controller (`009306d0`) and its
/// distance (`008a3b50`), `DistanceListCompareFn` (`00970ee0`) and the move of the array's tail
/// (`008661e0`, `memmove_s`).
const CLOSE_ACTORS: u32 = 0x88;
const CLOSE_COUNT: u32 = 0x150;
const CLOSE_LOCK: u32 = 0x10300;
const CLOSE_CAPACITY: i32 = 50;
const CLOSE_CAP_SETTING: u32 = 0x011c_de2c;
const CONTROLLER_DISTANCE: u32 = 0x008a_3b50;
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
        controller => Some(e.call(CONTROLLER_DISTANCE, &args![controller]).f32()),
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

// --- ProcessLists, second part (006abe40 .. 00974420, batch ai-056) -----------
//
// The same source unit's later functions: the scrap array's reallocation, the animation
// scenegraph update, the constructor and destructor, the reference add and remove, the
// temporary change list, the close-to-player helpers, the crime lists, the furniture pass,
// the followers and the temporary effects.

/// The scrap array's heap pointer (+0x10), the alignment it allocates with, the heap's
/// allocate and deallocate and `memcpy`.
const SCRAP_ARRAY_HEAP: u32 = 0x10;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_DEALLOCATE: u32 = 0x00aa_5610;
const MEMCPY: u32 = 0x0040_1460;
/// The animation step: the actor's animation slot (0x1e4), the queued scenegraph update,
/// `bUpdateLighting` (+0x14e), the shadow scene node (`00450b80`), the object lighting update
/// and the actor's notice.
const SLOT_ANIMATION: u32 = 0x1e4;
const QUEUED_SCENEGRAPH: u32 = 0x0049_3930;
const B_UPDATE_LIGHTING: u32 = 0x14e;
const SHADOW_SCENE_NODE: u32 = 0x0045_0b80;
const UPDATE_OBJECT_LIGHTING: u32 = 0x00b5_d9f0;
const NOTICE_LIGHTING: u32 = 0x0049_6960;
/// `AliveActorList` (+0x80).
const ALIVE_ACTOR_LIST: u32 = 0x80;
/// The animation task's element store (`006a7ad0`).
const SCRAP_ELEMENT: u32 = 0x006a_7ad0;
/// `bUpdateLighting`'s offset and the player flag (+0x66c) the followers pass sets.
const PLAYER_FLAG: u32 = 0x66c;

// Typed from 006abe40
/// `BSScrapArray<EffectTaskData, 1024>::_Reallocate` (Xbox PDB): allocates room for `count`
/// 12-byte elements from the scrap heap the array points at (+0x10), copies the array's current
/// elements (`iSize`, +0x08, times 12 bytes) into it, frees the old buffer and returns the new
/// one.
pub fn effect_task_array_reallocate(e: &mut Engine, this: Ptr, old_buffer: u32, count: u32) -> u32 {
    let heap = e.mem.u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP));
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let new_buffer = e
        .call(
            SCRAP_ALLOCATE,
            &args![heap, count.wrapping_mul(12), alignment],
        )
        .u32();
    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    e.call(
        MEMCPY,
        &args![new_buffer, old_buffer, size.wrapping_mul(12)],
    );
    e.call(SCRAP_DEALLOCATE, &args![heap, old_buffer]);
    new_buffer
}

// Typed from 008d0600
/// `ProcessLists::PrintLists` (Xbox PDB): does nothing (it takes two stack words it never
/// reads).
pub fn print_lists(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) {}

// Typed from 0096c860
/// `ProcessLists::UpdateAnimationScenegraph` (Xbox PDB): for every actor of the first two process
/// levels (level 0 head to level 1 tail) that is an actor and has an animation (slot 0x1e4),
/// updates the animation's queued scenegraph; if the actor wants its lighting updated
/// (`bUpdateLighting`) and the update reported a change, updates the object lighting of its 3D
/// node.
pub fn update_animation_scenegraph(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 1) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
            let mut updated = false;
            if animation != 0 {
                updated = e.call(QUEUED_SCENEGRAPH, &args![animation]).bool();
            }
            if typed_call!(FAMILY, 0x0096_c950, b_update_lighting(e, Ptr::new(actor))) != 0
                && updated
            {
                update_object_lighting(e, actor);
            }
        }
        index = index.wrapping_add(1);
    }
}

/// The lighting update both animation loops end with: the shadow scene node updates the
/// lighting of the actor's 3D node, then the actor is told.
fn update_object_lighting(e: &mut Engine, actor: u32) {
    let node = e.vcall(actor, SLOT_GET_NODE, &args![]).u32();
    let shadow_scene = e.call(SHADOW_SCENE_NODE, &args![0u32]).u32();
    e.call(UPDATE_OBJECT_LIGHTING, &args![shadow_scene, node, 0u32]);
    e.call(NOTICE_LIGHTING, &args![actor, 0u32]);
}

// Typed from 0096c950
/// `Actor::bUpdateLighting` (+0x14e) getter.
pub fn b_update_lighting(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(B_UPDATE_LIGHTING))
}

// Typed from 0096cb20
/// Task body of the parallel animation update: updates the queued scenegraph of the animation
/// stored at `index` of the scrap array.
pub fn animation_task(e: &mut Engine, scrap: u32, index: u32) {
    let element = e.call(SCRAP_ELEMENT, &args![scrap, index]).u32();
    let animation = e.mem.u32(element);
    e.call(QUEUED_SCENEGRAPH, &args![animation]);
}

// Typed from 0096e290
/// `&AliveActorList`.
pub fn alive_actor_list(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(ALIVE_ACTOR_LIST)
}

// Typed from 009707f0
/// Stores `value` in the dword at +0xfc of the object it is called on (the callers pass a
/// non-high mobile object, an `Actor`).
pub fn set_word_fc(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xfc), value);
}

// Typed from 00973a70
/// Stores `value` in the byte at +0x66c of the object it is called on (the callers pass the
/// player).
pub fn set_player_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(PLAYER_FLAG), value);
}

// Typed from 00973a90
/// The byte at +0x66c of the object it is called on (see [`set_player_flag`]).
pub fn player_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(PLAYER_FLAG))
}

/// The embedded members the constructor and destructor set up: the process array, the effect and
/// list members, the task manager, the lock, the lip manager and the movement semaphore.
const PROCESS_ARRAY_CONSTRUCT: u32 = 0x0096_a850;
const PROCESS_ARRAY_DESTRUCT: u32 = 0x0096_a950;
const ARRAY_ADD_ACTOR: u32 = 0x0096_a970;
const ARRAY_REMOVE_ACTOR: u32 = 0x0096_aaf0;
const EFFECT_LIST_CONSTRUCT: u32 = 0x004e_e810;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const EFFECT_LIST_DESTRUCT: u32 = 0x004e_e840;
const TASK_MANAGER_CONSTRUCT: u32 = 0x008c_9330;
const TASK_MANAGER_DESTRUCT: u32 = 0x008c_9430;
const LIP_MANAGER_CONSTRUCT: u32 = 0x0090_5e30;
const LIP_MANAGER_DESTRUCT: u32 = 0x0090_5e50;
const SEMAPHORE_CONSTRUCT: u32 = 0x0086_c6a0;
const SEMAPHORE_DESTRUCT: u32 = 0x0055_a2d0;
const MEMSET: u32 = 0x0040_3d30;
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
const PERFORMANCE_FREQUENCY: u32 = 0x011e_0e20;
const CRIME_DESTRUCT: u32 = 0x008f_25e0;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_DELETE: u32 = 0x0047_02f0;
/// `ProcessLists` members by offset (Xbox PDB names in the translation's layout).
const GLOBAL_TEMP_EFFECT_LIST: u32 = 0x58;
const MAGIC_EFFECT_LIST: u32 = 0x60;
const REFERENCE_MUZZLE_FLASH_LIST: u32 = 0x68;
const PROJECTILE_POST_PROCESS_LIST: u32 = 0x70;
const TEMP_SHOULD_MOVE_LIST: u32 = 0x78;
const TASK_MANAGER_AI: u32 = 0x160;
const UNNAMED_LIST_102E4: u32 = 0x102e4;
const ACTORS_CLOSE_TO_PLAYER_LOCK: u32 = 0x10300;
const LOCK_OFFSET: u32 = 0x10320;
const LIP_BACKGROUND_MANAGER: u32 = 0x10360;
const MOVEMENT_SYNC_SEMAPHORE: u32 = 0x103c0;
const ACTORS_CLOSE_TO_PLAYER: u32 = 0x88;
const ACTORS_CLOSE_TO_PLAYER_BYTES: u32 = 200;
/// The recursive lock's enter, leave and try enter, the game's `LOCK` and `GetCurrentThreadId`.
const LOCK_ENTER: u32 = 0x0040_fbf0;
const LOCK_LEAVE: u32 = 0x0040_fba0;
const LOCK_TRY_ENTER: u32 = 0x0078_d200;
const GAME_LOCK: u32 = 0x011f_11a0;
/// The constructor's switches and timers by offset.
const RUN_DETECTION: u32 = 0x103a1;
const RUN_SCHEDUALS: u32 = 0x103a0;
const PROCESS_HIGH: u32 = 0x103a8;
const PROCESS_LOW: u32 = 0x103a9;
const PROCESS_MHIGH: u32 = 0x103aa;
const PROCESS_MLOW: u32 = 0x103ab;
const PROCESS_SCHE: u32 = 0x103ac;
const SHOW_DETECTION_STATS: u32 = 0x103a2;
const PLAYER_IN_RADIATION_AREA: u32 = 0x15c;
const PLAYER_IN_RADIATED_WATER: u32 = 0x15d;
const STATDETECT: u32 = 0x103a4;
const PREV_MOB_LIST: u32 = 0x10340;
const MOB_LIST: u32 = 0x10344;
const SHOW_SUBTITLE: u32 = 0x103ad;
const UPDATING_LOW_LIST: u32 = 0x103ae;
const REMOVE_EXCESS_DEAD_TIMER: u32 = 0x103bc;
const NUMBER_HIGH_ACTORS: u32 = 0x103b0;
const PLAYER_ACTION_COMMENT_TIMER: u32 = 0x154;
const PLAYER_KNOCK_OBJECT_COMMENT_TIMER: u32 = 0x158;
const CRIME_NUMBER: u32 = 0x103b8;
const CRIME_UPDATE_TIMER: u32 = 0x103b4;
/// `GlobalCrimeListArray` (+0x44).
const GLOBAL_CRIME_LIST_ARRAY: u32 = 0x44;
/// The temporary actor the change list works on (`011e0e38`).
const TEMP_CHANGE_ACTOR: u32 = 0x011e_0e38;

/// A list node's item address (`006815c0`), its next node (`00726070`) and the value it holds.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}
fn list_is_empty(e: &mut Engine, list: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
}
fn node_value(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    e.mem.u32(item)
}
/// Pushes `value` on a list (the list function takes the address of a local holding it).
fn list_push_value(e: &mut Engine, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(LIST_PUSH, &args![list, slot.addr()]);
    });
}
/// Removes `value` from a list (same convention as [`list_push_value`]).
fn list_remove_value(e: &mut Engine, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(LIST_REMOVE, &args![list, slot.addr()]);
    });
}
/// Whether `list` holds `value` (same convention).
fn list_contains_value(e: &mut Engine, list: u32, value: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(LIST_CONTAINS, &args![list, slot.addr()]).bool()
    })
}
fn lock_enter(e: &mut Engine, lock: u32) {
    e.call(LOCK_ENTER, &args![lock, 0u32]);
}
fn lock_leave(e: &mut Engine, lock: u32) {
    e.call(LOCK_LEAVE, &args![lock]);
}

// Typed from 0096d020
/// `ProcessLists` constructor: constructs the process array, the embedded lists, the task
/// manager, the lip-sync background manager and the movement semaphore (initial count 0, maximum
/// 0x28), turns the update switches on, clears the timers and the close-to-player array (200
/// bytes), reads the starting value of `fRemoveExcessDeadTimer` from the setting at `011d1530`,
/// enters and leaves the close-to-player lock once and stores the performance counter frequency.
/// Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(PROCESS_ARRAY_CONSTRUCT, &args![base.wrapping_add(4)]);
    for list in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        e.call(EFFECT_LIST_CONSTRUCT, &args![base.wrapping_add(list)]);
    }
    for list in [
        REFERENCE_MUZZLE_FLASH_LIST,
        PROJECTILE_POST_PROCESS_LIST,
        TEMP_SHOULD_MOVE_LIST,
        ALIVE_ACTOR_LIST,
    ] {
        e.call(LIST_CONSTRUCT, &args![base.wrapping_add(list)]);
    }
    e.call(
        TASK_MANAGER_CONSTRUCT,
        &args![base.wrapping_add(TASK_MANAGER_AI)],
    );
    for list in [UNNAMED_LIST_102E4, ACTORS_CLOSE_TO_PLAYER_LOCK, LOCK_OFFSET] {
        e.call(LIST_CONSTRUCT, &args![base.wrapping_add(list)]);
    }
    e.call(
        LIP_MANAGER_CONSTRUCT,
        &args![base.wrapping_add(LIP_BACKGROUND_MANAGER)],
    );
    e.call(
        SEMAPHORE_CONSTRUCT,
        &args![base.wrapping_add(MOVEMENT_SYNC_SEMAPHORE), 0u32, 0x28u32],
    );
    for (at, value) in [
        (RUN_DETECTION, 1u8),
        (RUN_SCHEDUALS, 1),
        (PROCESS_HIGH, 1),
        (PROCESS_LOW, 1),
        (PROCESS_MHIGH, 1),
        (PROCESS_MLOW, 1),
        (PROCESS_SCHE, 1),
        (SHOW_DETECTION_STATS, 0),
        (PLAYER_IN_RADIATION_AREA, 0),
        (PLAYER_IN_RADIATED_WATER, 0),
        (SHOW_SUBTITLE, 0),
        (UPDATING_LOW_LIST, 0),
    ] {
        e.mem.set_u8(base.wrapping_add(at), value);
    }
    for at in [STATDETECT, PREV_MOB_LIST, MOB_LIST] {
        e.mem.set_u32(base.wrapping_add(at), 0);
    }
    e.call(
        MEMSET,
        &args![base.wrapping_add(GLOBAL_CRIME_LIST_ARRAY), 0u32, 4u32],
    );
    let setting = e.call(SETTING_ADDRESS, &args![0x011d_1530u32]).u32();
    let timer = e.mem.f32(setting);
    e.mem
        .set_u32(base.wrapping_add(REMOVE_EXCESS_DEAD_TIMER), timer.to_bits());
    e.mem.set_u32(base.wrapping_add(NUMBER_HIGH_ACTORS), 0);
    e.mem
        .set_u32(base.wrapping_add(PLAYER_ACTION_COMMENT_TIMER), 0);
    e.mem
        .set_u32(base.wrapping_add(PLAYER_KNOCK_OBJECT_COMMENT_TIMER), 0);
    e.mem.set_u32(base.wrapping_add(CRIME_NUMBER), 0);
    e.mem.set_u32(base.wrapping_add(CRIME_UPDATE_TIMER), 0);
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    e.call(
        MEMSET,
        &args![
            base.wrapping_add(ACTORS_CLOSE_TO_PLAYER),
            0u32,
            ACTORS_CLOSE_TO_PLAYER_BYTES
        ],
    );
    e.mem.set_u32(base.wrapping_add(CLOSE_COUNT), 0);
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    e.call(QUERY_PERFORMANCE_FREQUENCY, &args![PERFORMANCE_FREQUENCY]);
    this
}

// Typed from 0096d290
/// `ProcessLists` destructor: for each of the five crime lists (`GlobalCrimeListArray`)
/// destroys every crime in it and deletes the list, then destroys the embedded members in
/// reverse order of construction and finally the process array.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..5u32 {
        let list = e.mem.u32(
            base.wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        loop {
            if list == 0 || node_value(e, list) == 0 {
                break;
            }
            let crime = node_value(e, list);
            if crime != 0 {
                e.call(CRIME_DESTRUCT, &args![crime, 1u32]);
            }
            e.call(LIST_POP_FRONT, &args![list]);
        }
        list_delete(e, list);
    }
    e.call(
        LIST_CLEAR,
        &args![base.wrapping_add(PROJECTILE_POST_PROCESS_LIST)],
    );
    e.call(LIST_CLEAR, &args![base.wrapping_add(ALIVE_ACTOR_LIST)]);
    e.call(
        SEMAPHORE_DESTRUCT,
        &args![base.wrapping_add(MOVEMENT_SYNC_SEMAPHORE)],
    );
    e.call(
        LIP_MANAGER_DESTRUCT,
        &args![base.wrapping_add(LIP_BACKGROUND_MANAGER)],
    );
    e.call(LIST_DESTRUCT, &args![base.wrapping_add(UNNAMED_LIST_102E4)]);
    e.call(
        TASK_MANAGER_DESTRUCT,
        &args![base.wrapping_add(TASK_MANAGER_AI)],
    );
    e.call(LIST_DESTRUCT, &args![base.wrapping_add(ALIVE_ACTOR_LIST)]);
    e.call(
        LIST_DESTRUCT,
        &args![base.wrapping_add(TEMP_SHOULD_MOVE_LIST)],
    );
    e.call(
        LIST_DESTRUCT,
        &args![base.wrapping_add(PROJECTILE_POST_PROCESS_LIST)],
    );
    e.call(
        LIST_DESTRUCT,
        &args![base.wrapping_add(REFERENCE_MUZZLE_FLASH_LIST)],
    );
    for list in [MAGIC_EFFECT_LIST, GLOBAL_TEMP_EFFECT_LIST] {
        e.call(EFFECT_LIST_DESTRUCT, &args![base.wrapping_add(list)]);
    }
    e.call(PROCESS_ARRAY_DESTRUCT, &args![base.wrapping_add(4)]);
}

// Typed from 0096d450
/// `ProcessLists::AddReference` (Xbox PDB): `ProcessArray::AddActor(actor, level)` on the process
/// array. Takes three more stack words it never reads.
pub fn add_reference(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    level: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    e.call(
        ARRAY_ADD_ACTOR,
        &args![this.addr().wrapping_add(4), actor, level],
    );
}

// Typed from 0096d470
/// `ProcessLists::RemoveReference` (Xbox PDB): `ProcessArray::RemoveActor(actor, level)` on the
/// process array.
pub fn remove_reference(e: &mut Engine, this: Ptr, actor: u32, level: u32) {
    e.call(
        ARRAY_REMOVE_ACTOR,
        &args![this.addr().wrapping_add(4), actor, level],
    );
}

/// The list delete on its own (`004702f0`), and the fast-travel advance's hour reads and
/// doubles: the process's last processed hour (`007df1f0`), the hours in a day, the small time,
/// the package type and the follow test (`008842c0`).
fn list_delete(e: &mut Engine, list: u32) {
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
}
const LAST_PROCESSED_HOUR: u32 = 0x007d_f1f0;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const SMALL_TIME: u32 = 0x0108_2cb0;
const PACKAGE_TYPE: u32 = 0x0041_ca90;
const HAS_FOLLOW_PACKAGE: u32 = 0x0088_42c0;
const SLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
const SLOT_0X22C: u32 = 0x22c;
const TEMP_ARRAY_REMOVE: u32 = 0x0093_1e80;
const MIN_2: u32 = 0x004a_8f20;

/// The fast travel advance of one actor: the elapsed hours since its process last ran (a day
/// added when the hour went back, 0 below the small time), then slot 0x25c with it unless its
/// package is a follow package targeting the player (or `008842c0` holds and it targets the
/// player).
fn advance_actor_for_fast_travel(e: &mut Engine, actor: u32) {
    let process = process_of(e, actor);
    let last = e.call(LAST_PROCESSED_HOUR, &args![process]).f32();
    let hour = e.call(GET_HOUR, &args![CALENDAR]).f32();
    let mut elapsed = stored(f64::from(hour) - f64::from(last));
    if last > hour {
        let day = f64::from_bits(e.mem.u64(HOURS_PER_DAY));
        elapsed = stored((f64::from(hour) + day) - f64::from(last));
    }
    let small = f64::from_bits(e.mem.u64(SMALL_TIME));
    let mut has_follow_package = false;
    if f64::from(elapsed) < small {
        elapsed = 0.0;
    }
    let process = process_of(e, actor);
    if process != 0 && e.vcall(process, SLOT_0X22C, &[]).u32() != 0 {
        let process = process_of(e, actor);
        let package = e.vcall(process, SLOT_0X22C, &[]).u32();
        if e.call(PACKAGE_TYPE, &args![package]).u32() == 2 {
            has_follow_package = true;
        }
    }
    let mut skip = false;
    if has_follow_package || e.call(HAS_FOLLOW_PACKAGE, &args![actor]).bool() {
        let process = process_of(e, actor);
        let target = e.vcall(process, 0x128, &[]).u32();
        skip = target == e.mem.u32(PLAYER);
    }
    if !skip {
        e.vcall(actor, SLOT_UPDATE, &args![elapsed]);
    }
}

// Typed from 0096dcb0
/// Builds a list of the items of the list at node `list` that answer true to vtable slot 0x100,
/// then for each of them that is not the player, has a process, passes the two model-loader
/// tests and `00493bb0`: advances it for fast travel. Each node is popped after its turn and
/// the list freed at the end. `this` is not read.
pub fn advance_fast_travel_actors(e: &mut Engine, _this: Ptr, list: u32) {
    let actors = new_list(e);
    let mut node = list;
    while node != 0 {
        if node_value(e, node) == 0 {
            break;
        }
        let object = node_value(e, node);
        if is_actor(e, object) {
            let item = node_item(e, node);
            e.call(LIST_PUSH, &args![actors, item]);
        }
        node = node_next(e, node);
    }
    loop {
        if actors == 0 || node_value(e, actors) == 0 {
            break;
        }
        let actor = node_value(e, actors);
        if actor != 0
            && actor != e.mem.u32(PLAYER)
            && process_of(e, actor) != 0
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            && !e.call(0x0049_3bb0, &args![actor]).bool()
        {
            advance_actor_for_fast_travel(e, actor);
        }
        e.call(LIST_POP_FRONT, &args![actors]);
    }
    e.call(LIST_CLEAR, &args![actors]);
    list_delete(e, actors);
}

// Typed from 0096df40
/// `ProcessLists::ProcessHighActorsForFastTravel` (Xbox PDB): for every object of process level 0
/// (from index 0) that is an actor, is not skipped by `00576d30`, has a cell (`008d6f30`) or a
/// world space (`00575d70`), is not the player, has a process, passes the model-loader tests and
/// `00493bb0`: advances it for fast travel.
pub fn process_high_actors_for_fast_travel(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0
            && is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
            && (e.call(PARENT_CELL_GETTER, &args![object]).u32() != 0
                || e.call(WORLD_SPACE_OF, &args![object]).u32() != 0)
            && object != e.mem.u32(PLAYER)
            && process_of(e, object) != 0
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object))
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, object))
            && !e.call(0x0049_3bb0, &args![object]).bool()
        {
            advance_actor_for_fast_travel(e, object);
        }
        index = index.wrapping_add(1);
    }
}
const PARENT_CELL_GETTER: u32 = 0x008d_6f30;
const WORLD_SPACE_OF: u32 = 0x0057_5d70;

// Typed from 0096e150
/// Walks the list at `list`. For each node whose item answers true to vtable slot 0xfc
/// (`IsMobileObject`): with `flag` false it adds the item to the temp change list; with `flag`
/// true it either (when `00440d80` or `00440da0` holds) removes it from the process array when
/// it has a process and the lock could be entered, or, if it is not the player, has a process
/// and slot 0x260 is false, starts the walk again at the first node.
pub fn release_or_remove_list(e: &mut Engine, this: Ptr, list: u32, flag: u8) {
    let first = list;
    let mut node = list;
    while node != 0 {
        if node_value(e, node) == 0 {
            break;
        }
        let mut found = 0u32;
        let object = node_value(e, node);
        if e.vcall(object, SLOT_IS_MOBILE_OBJECT, &[]).bool() {
            found = node_value(e, node);
        }
        node = node_next(e, node);
        if found == 0 {
            continue;
        }
        if flag == 0 {
            e.call(0x0096_e870, &args![this, found]);
            continue;
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, found))
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, found))
        {
            if process_of(e, found) != 0 && e.call(LOCK_TRY_ENTER, &args![GAME_LOCK]).bool() {
                let level = process_level(e, found) as u32;
                e.call(
                    ARRAY_REMOVE_ACTOR,
                    &args![this.addr().wrapping_add(4), found, level],
                );
                e.call(TEMP_ARRAY_REMOVE, &args![found]);
                lock_leave(e, GAME_LOCK);
            }
        } else if found != e.mem.u32(PLAYER)
            && process_of(e, found) != 0
            && !e.vcall(found, 0x260, &[]).bool()
        {
            node = first;
        }
    }
}

// Typed from 0096e2b0
/// Adds `actor` to the `AliveActorList` unless it is null or already in it.
pub fn add_alive_actor(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == 0 {
        return;
    }
    let list = this.addr().wrapping_add(ALIVE_ACTOR_LIST);
    if !list_contains_value(e, list, actor) {
        list_push_value(e, list, actor);
    }
}

// Typed from 0096e2f0
/// Removes `actor` from the `AliveActorList`.
pub fn remove_alive_actor(e: &mut Engine, this: Ptr, actor: u32) {
    list_remove_value(e, this.addr().wrapping_add(ALIVE_ACTOR_LIST), actor);
}

// Typed from 0096e310
/// Rebuilds the `AliveActorList`: clears it, then adds every actor of process level 0 for which
/// slot 0x22c (called with 0) is false.
pub fn rebuild_alive_actors(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(ALIVE_ACTOR_LIST);
    e.call(LIST_CLEAR, &args![list]);
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 0) {
        let object = object_at(e, lists, index);
        if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_0X22C, &args![0u32]).bool() {
            list_push_value(e, list, object);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096e6f0
/// `ProcessLists::RemoveActorCloseToPlayer` (Xbox PDB): under the lock, removes `actor` from the
/// array of actors close to the player (shifting the later ones down, clearing the last used
/// slot and decrementing the count).
pub fn remove_actor_close_to_player(e: &mut Engine, this: Ptr, actor: u32) {
    let base = this.addr();
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    let mut i = 0i32;
    while i < e.mem.i32(base.wrapping_add(CLOSE_COUNT)) {
        let slot = base
            .wrapping_add(ACTORS_CLOSE_TO_PLAYER)
            .wrapping_add(4 * i as u32);
        if e.mem.u32(slot) == actor {
            let moved = (50 - i - 1) as u32;
            e.call(
                MEMMOVE,
                &args![
                    slot,
                    ACTORS_CLOSE_TO_PLAYER_BYTES,
                    slot.wrapping_add(4),
                    moved * 4
                ],
            );
            let count = e.mem.i32(base.wrapping_add(CLOSE_COUNT));
            e.mem.set_u32(
                base.wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                    .wrapping_sub(4)
                    .wrapping_add(4 * count as u32),
                0,
            );
            e.mem
                .set_i32(base.wrapping_add(CLOSE_COUNT), count.wrapping_sub(1));
            break;
        }
        i += 1;
    }
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
}

// Typed from 0096e7d0
/// True when `actor` is null, the player, or among the first `max` entries of the actors close
/// to the player (`max` is clamped to the count).
pub fn is_actor_close_to_player(e: &mut Engine, this: Ptr, actor: u32, max: i32) -> bool {
    if actor == 0 || actor == e.mem.u32(PLAYER) {
        return true;
    }
    let base = this.addr();
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    let count = e.mem.i32(base.wrapping_add(CLOSE_COUNT));
    let limit = e.call(MIN_2, &args![max, count]).i32();
    let mut found = false;
    let mut i = 0i32;
    while i < limit {
        if e.mem.u32(
            base.wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                .wrapping_add(4 * i as u32),
        ) == actor
        {
            found = true;
            break;
        }
        i += 1;
    }
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    found
}

/// More of the array's helpers and the actors' getters: the whole array's count
/// (`0055b980`), the level of an actor (`004839c0`), the actor's form (`007af430`),
/// `LevCreaOriginalBase` of an extra list (`004216f0`), the base data (`004181e0`), a faction
/// rank (`0047d680`), the calendar's year, month and day (`00867c60`, `00867d20`, `00867d60`),
/// the action list setup (`005ac190`), the package locations' init (`00893340`) and the life
/// state (`008a1800`).
const ARRAY_COUNT: u32 = 0x0055_b980;
const LEVEL_OF_ACTOR: u32 = 0x0048_39c0;
const ORIGINAL_BASE: u32 = 0x0042_16f0;
const BASE_DATA: u32 = 0x0041_81e0;
const FACTION_RANK: u32 = 0x0047_d680;
const CALENDAR_YEAR: u32 = 0x0086_7c60;
const CALENDAR_MONTH: u32 = 0x0086_7d20;
const CALENDAR_DAY: u32 = 0x0086_7d60;
const ACTION_LIST_SETUP: u32 = 0x005a_c190;
const INIT_PACKAGE_LOCATIONS: u32 = 0x0089_3340;
const SET_LIFE_STATE: u32 = 0x008a_1800;
/// The published calendar words (`011e0358` hour, `011e035c` year, `011a39c4` month,
/// `011e0360` day).
const GAME_HOUR: u32 = 0x011e_0358;
const GAME_YEAR: u32 = 0x011e_035c;
const GAME_MONTH: u32 = 0x011a_39c4;
const GAME_DAY: u32 = 0x011e_0360;
/// The starting best distance of the faction picker (`01022958`).
const BEST_DISTANCE: u32 = 0x0102_2958;

// Typed from 0096f400
/// `ProcessLists::RemoveActorFromTempChangeList` (Xbox PDB): clears `TEMP_CHANGE_ACTOR` if it is
/// `actor`, removes `actor` from the `TempShouldMoveList` and clears its byte at +0x82.
pub fn remove_actor_from_temp_change_list(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == e.mem.u32(TEMP_CHANGE_ACTOR) {
        e.mem.set_u32(TEMP_CHANGE_ACTOR, 0);
    }
    list_remove_value(e, this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST), actor);
    if actor != 0 {
        e.mem.set_u8(actor.wrapping_add(0x82), 0);
    }
}

// Typed from 0096f450
/// For every object of process level 3 that is an actor with a process: tells the process slot
/// 0x480 with `a` and, when `004839c0(a)` is non-zero, slot 0x664 with that value; then, if the
/// actor's slot 0x2c8 answers an object whose `0084e3a0` equals `a` and the actor is not `b`,
/// collects the actor in a list (created on first use). Returns the list, or null.
pub fn collect_actors_for(e: &mut Engine, this: Ptr, a: u32, b: u32) -> u32 {
    let mut result = 0u32;
    let level = e.call(LEVEL_OF_ACTOR, &args![a]).u32();
    let mut index = 0u32;
    while index
        < e.call(ARRAY_COUNT, &args![this.addr().wrapping_add(4)])
            .u32()
    {
        let object = object_at(e, this, index);
        let mut high = 0u32;
        if object != 0 && is_actor(e, object) {
            high = object;
        }
        if high != 0 {
            let process = process_of(e, high);
            if process != 0 {
                e.vcall(process, 0x480, &args![a]);
                if level != 0 {
                    e.vcall(process, 0x664, &args![level]);
                }
            }
            if e.vcall(high, 0x2c8, &[]).u32() != 0 {
                let holder = e.vcall(high, 0x2c8, &[]).u32();
                if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, holder)) == a
                    && b != high
                {
                    if result == 0 {
                        result = new_list(e);
                    }
                    list_push_value(e, result, high);
                }
            }
        }
        index = index.wrapping_add(1);
    }
    result
}

// Typed from 00970a20
/// `ProcessLists::GetActorRefInHigh` (Xbox PDB): the last actor of the process array (from index
/// 0 to the tail of level 0) that is not skipped by `00576d30` and whose form (`007af430` on it,
/// when slot 0x218 says it has one) is `base`, or else whose extra data's `LevCreaOriginalBase`
/// (`004216f0`) is `base`. Once an actor is found the search no longer replaces it. The function
/// takes one more stack word it never reads.
pub fn get_actor_ref_in_high(e: &mut Engine, this: Ptr, base: u32, _unused_1: u32) -> u32 {
    let mut found = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0
            && found == 0
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            let mut actor = 0u32;
            if is_actor(e, object) {
                actor = object;
            }
            if actor != 0 {
                let mut form = 0u32;
                if e.vcall(actor, 0x218, &[]).bool() {
                    form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
                }
                if form != 0 && base == form {
                    found = actor;
                } else {
                    let extra = actor.wrapping_add(EXTRA_LIST);
                    if e.call(ORIGINAL_BASE, &args![extra]).u32() == base {
                        found = actor;
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 00970b30
/// Picks an actor of the process array (level 0) that does not answer slot 0x22c (with 0) or
/// `00437bd0` and whose rank in the faction `faction` is not negative. With `need_alert` the
/// actor's process must also answer slot 0x2d4 (`player, 0`) with a positive value. Without
/// `closest` the search goes to the end and the last such actor is the result; with `closest` it
/// ends at the first such actor, and the one nearer to the player than the best so far
/// (`005723b0`, starting at `01022958`) is the result. Actors whose slot 0x21c answers true are
/// remembered separately and are used only when no other actor was found.
pub fn pick_actor_in_faction(
    e: &mut Engine,
    this: Ptr,
    faction: u32,
    need_alert: u8,
    closest: u8,
) -> u32 {
    let mut result = 0u32;
    let mut nearest = 0u32;
    let mut best_distance: f32 = f32::from_bits(e.mem.u32(BEST_DISTANCE));
    let mut first_flagged = 0u32;
    let mut nearest_flagged = 0u32;
    let mut index = 0u32;
    loop {
        if (result != 0 && closest != 0) || index >= level_end(e, this, 0) {
            if result == 0 && first_flagged != 0 {
                result = first_flagged;
                if closest != 0 {
                    nearest = nearest_flagged;
                    result = nearest;
                }
            } else if closest != 0 && nearest != 0 {
                result = nearest;
            }
            return result;
        }
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0
            && !e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            && !e.call(0x0043_7bd0, &args![actor]).bool()
        {
            let is_player = u32::from(actor == e.mem.u32(PLAYER));
            let data = e.call(BASE_DATA, &args![actor]).u32();
            let rank = e
                .call(
                    FACTION_RANK,
                    &args![data.wrapping_add(0x30), faction, is_player],
                )
                .i32();
            let mut accepted = rank > -1;
            if accepted && need_alert != 0 {
                let process = process_of(e, actor);
                let player = e.mem.u32(PLAYER);
                accepted = e.vcall(process, 0x2d4, &args![player, 0u32]).i32() > 0;
            }
            if accepted {
                result = actor;
                if closest != 0 {
                    let player = e.mem.u32(PLAYER);
                    let distance = e.call(0x0057_23b0, &args![actor, player, 0u32, 0u32]).f32();
                    if best_distance > distance {
                        nearest = actor;
                        if e.vcall(nearest, 0x21c, &[]).bool() {
                            nearest_flagged = nearest;
                            nearest = 0;
                        }
                        best_distance = distance;
                    }
                }
                if e.vcall(actor, 0x21c, &[]).bool() {
                    first_flagged = result;
                    result = 0;
                }
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970d50
/// Publishes the calendar's hour, year, month and day in the globals the AI reads, then goes
/// through every actor of process level 3: sets up its action list. An actor that is not
/// `00440d80`, has a form and whose embedded object at +0xA4 answers slot 8 (argument 0x10) with
/// a positive value gets its package locations initialised (with 0). Otherwise an actor that is
/// not `00440d80`, has a form and the answer is not positive has its life state set (2), and an
/// actor that still has a process is removed from the array at level 3.
pub fn publish_calendar(e: &mut Engine, this: Ptr) {
    let hour = e.call(GET_HOUR, &args![CALENDAR]).f32();
    e.mem.set_u32(GAME_HOUR, hour.to_bits());
    let year = e.call(CALENDAR_YEAR, &args![CALENDAR]).i32();
    e.mem.set_u32(GAME_YEAR, year as u32);
    let month = e.call(CALENDAR_MONTH, &args![CALENDAR]).i32();
    e.mem.set_u32(GAME_MONTH, month as u32);
    let day = e.call(CALENDAR_DAY, &args![CALENDAR]).u8();
    e.mem.set_u8(GAME_DAY, day);
    let mut index = level_start(e, this, 3);
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 {
            let extra = actor.wrapping_add(EXTRA_LIST);
            e.call(ACTION_LIST_SETUP, &args![actor, extra]);
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) != 0
                && e.vcall(actor.wrapping_add(0xa4), 8, &args![0x10u32]).i32() > 0
            {
                e.call(INIT_PACKAGE_LOCATIONS, &args![actor, 0u32]);
            } else {
                if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                    && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) != 0
                    && e.vcall(actor.wrapping_add(0xa4), 8, &args![0x10u32]).i32() <= 0
                {
                    e.call(SET_LIFE_STATE, &args![actor, 2u32]);
                }
                if process_of(e, actor) != 0 {
                    e.call(
                        ARRAY_REMOVE_ACTOR,
                        &args![this.addr().wrapping_add(4), object, 3u32],
                    );
                }
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970ee0
/// `ProcessLists::DistanceListCompareFn` (Xbox PDB): compares the distances (`005723b0`
/// against the player) of two references for the sort of an actor list: -1 when `first` is
/// nearer, 1 when it is farther, else 0.
pub fn distance_list_compare_fn(e: &mut Engine, first: u32, second: u32) -> i32 {
    let player_ref = e.mem.u32(PLAYER);
    let first_distance = e
        .call(0x0057_23b0, &args![first, player_ref, 0u32, 0u32])
        .f32();
    let player_ref = e.mem.u32(PLAYER);
    let second_distance = e
        .call(0x0057_23b0, &args![second, player_ref, 0u32, 0u32])
        .f32();
    if second_distance > first_distance {
        -1
    } else if second_distance < first_distance {
        1
    } else {
        0
    }
}

/// The crime lists: the crime's kind (`00726070`, its word at +4), the list of actors that know
/// it (`009e32d0`), the error message printer (`005b5e40`) and the victim's extra data's
/// player-crime list (`0041cf00`).
fn crime_list(e: &Engine, this: Ptr, kind: i32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind as u32),
    )
}
fn crime_kind(e: &mut Engine, crime: u32) -> i32 {
    node_next(e, crime) as i32
}
fn crime_known_by(e: &mut Engine, crime: u32) -> u32 {
    e.call(CRIME_KNOWN_BY, &args![crime]).u32()
}
const CRIME_KNOWN_BY: u32 = 0x009e_32d0;
const ERROR_MESSAGE: u32 = 0x005b_5e40;
const PLAYER_CRIME_LIST: u32 = 0x0041_cf00;
const CRIME_TIME: u32 = 0x008b_cc60;
const ELAPSED_TIME: u32 = 0x0043_5e00;
const NOTIFY_ACTOR: u32 = 0x0047_eb90;

// Typed from 00971fd0
/// Takes out of the crime list `GlobalCrimeListArray[3]` (+0x50) every crime whose elapsed time
/// is not greater than `age` and returns them in a new list (0 when there are none). The crime's
/// age is `00435e00` on the time `008bcc60` reads from the crime; a crime for which
/// `age < elapsed` stays. For each crime that goes: every actor that knows it and for which
/// `009722e0` finds no other crime is told `0047eb90(0)`; the crime leaves the player crime list
/// of its victim (when it is an actor) and the list it was in, and goes on the result. The
/// result list is released at the end when it is empty.
pub fn take_old_crimes(e: &mut Engine, this: Ptr, age: f32) -> u32 {
    let head = this
        .addr()
        .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
        .wrapping_add(0xc);
    let mut node = e.mem.u32(head);
    let result = new_list(e);
    let mut previous = 0u32;
    while node != 0 && !list_is_empty(e, node) {
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        let elapsed = e.with_stack(4, |e, out| {
            e.call(CRIME_TIME, &args![crime, out.addr()]);
            e.call(ELAPSED_TIME, &args![out.addr()]).f32()
        });
        // 2099 FCOMPP, 209d TEST AH,1, 20a0 JNZ: C0 is also set when unordered, so NaN keeps it.
        if age < elapsed || age.is_nan() || elapsed.is_nan() {
            previous = node;
            node = node_next(e, node);
            continue;
        }
        let mut known = crime_known_by(e, crime);
        while known != 0 && !list_is_empty(e, known) {
            let item = node_item(e, known);
            let actor = e.mem.u32(item);
            if !e
                .call(0x0097_22e0, &args![PROCESS_LISTS, actor, crime])
                .bool()
            {
                e.call(NOTIFY_ACTOR, &args![actor, 0u32]);
            }
            known = node_next(e, known);
        }
        let victim = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime));
        if victim != 0 && is_actor(e, victim) {
            let extra = victim.wrapping_add(EXTRA_LIST);
            let player_crimes = e.call(PLAYER_CRIME_LIST, &args![extra]).u32();
            if player_crimes != 0 {
                list_remove_value(e, player_crimes, crime);
            }
        }
        list_remove_value(e, node, crime);
        node = previous;
        if node == 0 {
            node = e.mem.u32(head);
        }
        list_push_value(e, result, crime);
    }
    if list_is_empty(e, result) {
        list_delete(e, result);
        return 0;
    }
    result
}

// Typed from 009721f0
/// Files `crime` under its kind: when the kind is 0 to 4, creates the kind's list in
/// `GlobalCrimeListArray` if it is missing, and adds the crime to it unless it is in there
/// already (`005f65d0`).
pub fn file_crime(e: &mut Engine, this: Ptr, crime: u32) {
    if crime == 0 {
        return;
    }
    let kind = crime_kind(e, crime);
    if kind > -1 && crime_kind(e, crime) < 5 {
        let kind = crime_kind(e, crime);
        let mut list = crime_list(e, this, kind);
        if list == 0 {
            list = new_list(e);
        }
        if !list_contains_value(e, list, crime) {
            list_push_value(e, list, crime);
        }
        let kind = crime_kind(e, crime);
        e.mem.set_u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * kind as u32),
            list,
        );
    }
}

// Typed from 009722e0
/// Whether another crime than `crime` in the list `GlobalCrimeListArray[3]` (+0x50) is known by
/// the actor `actor` (its known-by list contains it). The list at +0x54 is searched the same way
/// afterwards, but its result is not used: the return value is the first answer only.
pub fn another_known_crime(e: &mut Engine, this: Ptr, actor: u32, crime: u32) -> bool {
    let known_by = |e: &mut Engine, node: u32| -> bool {
        let item = node_item(e, node);
        let other = e.mem.u32(item);
        if other == crime {
            return false;
        }
        let known = crime_known_by(e, other);
        if known == 0 {
            return false;
        }
        let known = crime_known_by(e, other);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), actor);
            e.call(LIST_CONTAINS, &args![known, slot.addr()]).bool()
        })
    };
    let mut node = e.mem.u32(this.addr().wrapping_add(0x50));
    let mut found = false;
    while node != 0 && !list_is_empty(e, node) && !found {
        if known_by(e, node) {
            found = true;
        }
        node = node_next(e, node);
    }
    if !found {
        let mut node = e.mem.u32(this.addr().wrapping_add(0x54));
        let mut second = false;
        while node != 0 && !list_is_empty(e, node) && !second {
            if known_by(e, node) {
                second = true;
            }
            node = node_next(e, node);
        }
    }
    found
}

// Typed from 009724e0
/// The first crime of the list `GlobalCrimeListArray[kind]` (kind 0 to 5; the sixth slot is the
/// list at +0x58) whose dword at +0x28 is `value`, or 0.
pub fn first_crime_with_word(e: &mut Engine, this: Ptr, kind: i32, value: u32) -> u32 {
    if !(0..=5).contains(&kind) {
        return 0;
    }
    let mut node = crime_list(e, this, kind);
    let mut found = 0u32;
    while node != 0 && found == 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, crime)) == value {
            found = crime;
        }
    }
    found
}

// Typed from 00972570
/// The first crime of the list `GlobalCrimeListArray[kind]` (kind 0 to 5) whose first actor
/// (`0084e3a0`) is `actor` and whose victim (`0044ddc0`) is `victim`, or 0.
pub fn first_crime_of_actor(e: &mut Engine, this: Ptr, actor: u32, victim: u32, kind: i32) -> u32 {
    if !(0..=5).contains(&kind) {
        return 0;
    }
    let mut node = crime_list(e, this, kind);
    let mut found = 0u32;
    while node != 0 && found == 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime)) == victim
        {
            found = crime;
        }
    }
    found
}

// Typed from 00972600
/// Whether the list `GlobalCrimeListArray[kind]` (kind 0 to 5) holds a crime of that `kind` (any
/// kind is accepted when it is -1, which the range check makes unreachable) whose first actor is
/// `actor`, whose victim is `victim` (or `victim` is 0), whose dword at +0x28 is `value` (or
/// `value` is -1) and for which `009eb9a0(crime, extra)` holds (or `extra` is 0). The word at
/// +0x18 of the arguments is not read.
#[allow(clippy::too_many_arguments)]
pub fn crime_matches(
    e: &mut Engine,
    this: Ptr,
    victim: u32,
    actor: u32,
    extra: u32,
    kind: i32,
    _unused_5: u32,
    value: i32,
) -> bool {
    if !(0..=5).contains(&kind) {
        return false;
    }
    let mut node = crime_list(e, this, kind);
    while node != 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if (crime_kind(e, crime) == kind || kind == -1)
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor
            && (typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime)) == victim
                || victim == 0)
            && (value == -1
                || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, crime)) as i32
                    == value)
            && (extra == 0 || e.call(0x009e_b9a0, &args![crime, extra]).bool())
        {
            return true;
        }
    }
    false
}

// Typed from 009726e0
/// Takes `crime` out of the list of its kind in `GlobalCrimeListArray` (kind 0 to 5), if there
/// is such a list.
pub fn remove_crime_from_kind_list(e: &mut Engine, this: Ptr, crime: u32) {
    if crime == 0 {
        return;
    }
    let kind = crime_kind(e, crime);
    if kind > -1 && crime_kind(e, crime) <= 5 {
        let kind = crime_kind(e, crime);
        let list = crime_list(e, this, kind);
        if list != 0 {
            list_remove_value(e, list, crime);
        }
    }
}

// Typed from 00972740
/// `ProcessLists::GetCrimeIndex` (Xbox PDB): the position of `crime` in the list
/// `GlobalCrimeListArray[kind]` (no range check). When it is not there, logs the message at
/// `0108c168` and returns 0.
pub fn get_crime_index(e: &mut Engine, this: Ptr, kind: u32, crime: u32) -> u16 {
    let mut index = 0u16;
    let mut node = e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind),
    );
    while node != 0 && !list_is_empty(e, node) {
        let item = node_item(e, node);
        if crime == e.mem.u32(item) {
            return index;
        }
        index = index.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(ERROR_MESSAGE, &args![0x0108_c168u32]);
    0
}

// Typed from 009727c0
/// `ProcessLists::GetCrimeByIndex` (Xbox PDB): the crime at position `index` of the list
/// `GlobalCrimeListArray[kind]` (no range check). When the list is shorter, logs the message at
/// `0108c1c0` and returns 0.
pub fn get_crime_by_index(e: &mut Engine, this: Ptr, kind: u32, index: u16) -> u32 {
    let mut position = 0u16;
    let mut node = e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind),
    );
    while node != 0 && !list_is_empty(e, node) {
        if position == index {
            let item = node_item(e, node);
            return e.mem.u32(item);
        }
        position = position.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(ERROR_MESSAGE, &args![0x0108_c1c0u32]);
    0
}

// Typed from 00972aa0
/// Takes every crime of `actor` (`0084e3a0`) out of the five crime lists: the actors that know
/// it, unless `009722e0` finds another crime for them, are told `0047eb90(0)` first.
pub fn remove_actor_crimes(e: &mut Engine, this: Ptr, actor: u32) {
    for kind in 0..5 {
        let head = crime_list(e, this, kind);
        let mut node = head;
        while node != 0 {
            let item = node_item(e, node);
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = node_item(e, node);
            let crime = e.mem.u32(item);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor {
                let mut known = crime_known_by(e, crime);
                while known != 0 && !list_is_empty(e, known) {
                    let item = node_item(e, known);
                    let knower = e.mem.u32(item);
                    if !e
                        .call(0x0097_22e0, &args![PROCESS_LISTS, knower, crime])
                        .bool()
                    {
                        e.call(NOTIFY_ACTOR, &args![knower, 0u32]);
                    }
                    known = node_next(e, known);
                }
                list_remove_value(e, head, crime);
                node = head;
            } else {
                node = node_next(e, node);
            }
        }
    }
}

/// The alarm distance setting (`011cdbec`), the two cell tests (`00425fd0`), the reference's
/// location (`00568e50`), the world space (`00575d70`), the list sort (`0083fd60`), the alarm
/// package's crime test and removal (`009ec810`, `009ec850`) and the package the actor runs
/// (`009344a0`).
const ALARM_DISTANCE_SETTING: u32 = 0x011c_dbec;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const LOCATION_OF: u32 = 0x0056_8e50;
const WORLD_SPACE: u32 = 0x0057_5d70;
const LIST_SORT: u32 = 0x0083_fd60;
const IS_CRIME_IN_LIST: u32 = 0x009e_c810;
const REMOVE_CRIME: u32 = 0x009e_c850;
const CURRENT_PACKAGE: u32 = 0x0093_44a0;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;

/// Whether `actor` is within the alarm distance of `reference`: `005723b0` (the distance
/// between two references) is not above the integer setting.
fn within_alarm_distance(e: &mut Engine, actor: u32, reference: u32) -> bool {
    let distance = e
        .call(0x0057_23b0, &args![actor, reference, 0u32, 0u32])
        .f32();
    let setting = e
        .call(SETTING_INT_VALUE, &args![ALARM_DISTANCE_SETTING])
        .u32();
    let limit = e.mem.u32(setting) as i32;
    f64::from(distance) <= f64::from(limit)
}

/// Whether an actor in `cell` and world space `space` hears an alarm raised in `target_cell`
/// and `target_space` without a go-between: the case where the tests of both alarm functions
/// route to the distance check. `strict` is the variant of `009715c0` (a shared cell counts only
/// when it also satisfies `00425fd0`) against that of `SendActorsYellAlarm` (any shared cell
/// counts).
fn hears_directly(
    e: &mut Engine,
    strict: bool,
    cell: u32,
    space: u32,
    target_cell: u32,
    target_space: u32,
) -> bool {
    let cell_is_interior =
        |e: &mut Engine, cell: u32| e.call(CELL_IS_INTERIOR, &args![cell]).bool();
    if strict {
        if cell != 0 && cell_is_interior(e, cell) && cell == target_cell {
            return true;
        }
    } else if cell != 0 && cell == target_cell {
        return true;
    }
    if target_space != space {
        return false;
    }
    if cell != 0 && !cell_is_interior(e, cell) {
        return true;
    }
    !(target_cell == 0 || cell_is_interior(e, target_cell))
}

/// The go-between search of both alarm functions: walks the nodes of the list `nodes` and
/// returns true at the first reference whose location is in the cell `cell`, or in no cell but
/// in the world space of `actor`, and within the alarm distance of `actor`.
fn go_between_hears(e: &mut Engine, nodes: u32, actor: u32, cell: u32) -> bool {
    let mut node = nodes;
    loop {
        if node == 0 {
            return false;
        }
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            return false;
        }
        let item = node_item(e, node);
        let reference = e.mem.u32(item);
        if reference != 0 {
            let holder = e.call(LOCATION_OF, &args![reference]).u32();
            if holder != 0 {
                let location = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let location_cell = e.call(CELL_GETTER, &args![location]).u32();
                let mut near = location_cell == cell;
                if !near && e.call(CELL_GETTER, &args![location]).u32() == 0 {
                    near = e.call(WORLD_SPACE, &args![location]).u32()
                        == e.call(WORLD_SPACE, &args![actor]).u32();
                }
                if near && within_alarm_distance(e, actor, location) {
                    return true;
                }
            }
        }
        node = node_next(e, node);
    }
}

// Typed from 009711e0
/// `ProcessLists::SendActorsYellAlarm` (Xbox PDB): builds the list of the level-3 actors that
/// hear the alarm of the actor behind `reference` (`0084e3a0`), sorted by distance to the player
/// (`DistanceListCompareFn`). `nodes` is a list of references that can carry the alarm. Returns
/// the (empty, allocated) list when there is no such actor, unsorted. The actors that answer
/// slot 0x22c (with 0), `00440da0` or `00440d80` are left out, as are those whose alarm package
/// (type 0x15 package of `009344a0`) already has the crime (`AlarmPackage::IsCrimeInList`,
/// `009ec810`). An actor that shares the cell of the target, or is in the same world space with
/// neither cell blocking, is added when it is within the alarm distance of the target; otherwise
/// the go-between list decides. First calls `00632d20` on `reference` with 1. The followers loop
/// that the compiled code has (a list node that starts as 0) never runs and is left out.
pub fn send_actors_yell_alarm(e: &mut Engine, this: Ptr, reference: u32, nodes: u32) -> u32 {
    let list = new_list(e);
    let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let target_cell = e.call(CELL_GETTER, &args![target]).u32();
    let target_space = e.call(WORLD_SPACE, &args![target]).u32();
    e.call(0x0063_2d20, &args![reference, 1u32]);
    if target == 0 {
        return list;
    }
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        index = index.wrapping_add(1);
        if actor == 0
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
        {
            continue;
        }
        let cell = e.call(CELL_GETTER, &args![actor]).u32();
        let space = e.call(WORLD_SPACE, &args![actor]).u32();
        let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
        let mut alarm = 0u32;
        if package != 0 && e.call(PACKAGE_TYPE, &args![package]).u32() == 0x15 {
            alarm = package;
        }
        if alarm != 0 && e.call(IS_CRIME_IN_LIST, &args![alarm, reference]).bool() {
            continue;
        }
        let direct = hears_directly(e, false, cell, space, target_cell, target_space);
        if direct {
            if within_alarm_distance(e, actor, target) {
                list_push_value(e, list, actor);
            }
        } else if go_between_hears(e, nodes, actor, cell) {
            list_push_value(e, list, actor);
        }
    }
    e.call(LIST_SORT, &args![list, 0x0097_0ee0u32]);
    list
}

// Typed from 009715c0
/// Like `SendActorsYellAlarm`, for the actors of level 3 that answer slot 0x304 and are not
/// `00493bb0`: lists those that hear `target` (a reference, not an actor to resolve) and tells
/// each one's process slot 0x33c with `actor, target, 0 (nine times), 1, 0`. Before that, the
/// player's process (slot 0x5c0) gives a count and the process is told slot 0x5c4 with
/// `1 - count`. The listener test is the same, with the cell of the listener needing
/// `00425fd0` for the shared-cell case. Returns the list (unsorted), which is empty when
/// `target` is 0.
pub fn send_actors_alarm(e: &mut Engine, this: Ptr, target: u32, nodes: u32) -> u32 {
    let list = new_list(e);
    let target_cell = e.call(CELL_GETTER, &args![target]).u32();
    let target_space = e.call(WORLD_SPACE, &args![target]).u32();
    if target == 0 {
        return list;
    }
    let player_ref = e.mem.u32(PLAYER);
    let process = process_of(e, player_ref);
    let count = e.vcall(process, 0x5c0, &[]).i32();
    let process = process_of(e, player_ref);
    e.vcall(process, 0x5c4, &args![count.wrapping_sub(1).wrapping_neg()]);
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let cell = e.call(CELL_GETTER, &args![actor]).u32();
        let space = e.call(WORLD_SPACE, &args![actor]).u32();
        if e.call(0x0049_3bb0, &args![actor]).bool() || !e.vcall(actor, 0x304, &[]).bool() {
            continue;
        }
        let hears = hears_directly(e, true, cell, space, target_cell, target_space);
        let hit = if hears {
            within_alarm_distance(e, actor, target)
        } else {
            go_between_hears(e, nodes, actor, cell)
        };
        if hit {
            let process = process_of(e, actor);
            e.vcall(
                process,
                0x33c,
                &args![
                    actor, target, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
            list_push_value(e, list, actor);
        }
    }
    list
}

// Typed from 009719e0
/// `ProcessLists::GetActorsProcessCrimeAlarm` (Xbox PDB): for each actor of level 3 whose
/// current package (`009344a0`) is an alarm package (type 0x15) that has the crime `crime` in
/// its list (`AlarmPackage::IsCrimeInList`, `009ec810`), pushes the actor on a list (created on
/// the first one), or, with `remove`, takes the crime out of the package
/// (`AlarmPackage::RemoveCrime`, `009ec850(package, crime, actor)`). With `remove` the list is
/// released afterwards (scalar deleting destructor `004702f0`) and 0 is returned.
pub fn get_actors_process_crime_alarm(e: &mut Engine, this: Ptr, crime: u32, remove: u8) -> u32 {
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
        let mut alarm = 0u32;
        if package != 0 && e.call(PACKAGE_TYPE, &args![package]).u32() == 0x15 {
            alarm = package;
        }
        if alarm != 0 && e.call(IS_CRIME_IN_LIST, &args![alarm, crime]).bool() {
            if list == 0 {
                list = new_list(e);
            }
            if remove != 0 {
                e.call(REMOVE_CRIME, &args![alarm, crime, actor]);
            } else {
                list_push_value(e, list, actor);
            }
        }
    }
    if remove != 0 {
        list_delete(e, list);
        list = 0;
    }
    list
}

// Typed from 00971ba0
/// `ProcessLists::TurnOffMovementinHigh` (Xbox PDB): for each object of level 0 tells slot
/// 0x204 with 1, then `Actor::PickAnimations(1.0, 1.0)` (`00895110`).
pub fn turn_off_movement_in_high(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 {
            e.vcall(object, 0x204, &args![1u32]);
            e.call(0x0089_5110, &args![object, 1.0f32, 1.0f32]);
        }
        index = index.wrapping_add(1);
    }
}

/// Puts `actor` on `list`, or, for an actor of the middle levels that is flagged (slot 0x21c) or
/// does not persist (`005653d0`), tells it slot 0x434 with 0 instead.
fn push_or_release(e: &mut Engine, list: u32, actor: u32, middle_level: bool) {
    if middle_level
        && (e.vcall(actor, 0x21c, &[]).bool() || !e.call(0x0056_53d0, &args![actor]).bool())
    {
        e.vcall(actor, 0x434, &args![0u32]);
    } else {
        list_push_value(e, list, actor);
    }
}

// Typed from 00971c30
/// Lists the level-3 actors (only those below the tail of level 0 with `high_only`) that work on
/// a package of type `kind` for `owner`. Actors that are `00493bb0` and a `kind` of 0x12
/// (combat) are judged by their combat package (`00881510`, type 0x12): with `high_only` by
/// `004030b0(package) == owner`, otherwise by `CombatController::IsActoraCombatTarget`
/// (`0097fa10(package, owner)`); in the middle level (between the head and tail of level 2) such
/// actors are not listed but told slot 0x434 (with 0) when they are flagged (slot 0x21c) or do
/// not persist (`005653d0`). All other actors are listed when their current package
/// (`009344a0`) has type `kind`, their process's slot 0x128 is `owner`, and they answer slot
/// 0x304 or `kind` is not 0x15. The list is created with the first hit and returned, 0 when
/// there is none.
pub fn list_actors_working_on(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    kind: u32,
    high_only: u8,
) -> u32 {
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let current = index;
        index = index.wrapping_add(1);
        if object == 0 || (high_only != 0 && current >= level_end(e, this, 0)) {
            continue;
        }
        let middle_level = current >= level_start(e, this, 2) && current < level_end(e, this, 2);
        if !is_actor(e, object) {
            continue;
        }
        let actor = object;
        if e.call(0x0049_3bb0, &args![actor]).bool() && kind == 0x12 {
            let package = e.call(PACKAGE_SET_AS_CURRENT, &args![actor]).u32();
            let mut combat = 0u32;
            if package != 0 && e.call(PACKAGE_TYPE, &args![package]).u32() == 0x12 {
                combat = package;
            }
            let listed = if high_only != 0 && combat != 0 {
                e.call(0x0040_30b0, &args![combat]).u32() == owner
            } else {
                combat != 0 && e.call(0x0097_fa10, &args![combat, owner]).bool()
            };
            if listed {
                if list == 0 {
                    list = new_list(e);
                }
                push_or_release(e, list, actor, middle_level);
            }
        } else {
            let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
            if package == 0 {
                continue;
            }
            if !e.vcall(actor, 0x304, &[]).bool() && kind == 0x15 {
                continue;
            }
            let process = process_of(e, actor);
            if e.vcall(process, 0x128, &[]).u32() != owner {
                continue;
            }
            if e.call(PACKAGE_TYPE, &args![package]).u32() != kind {
                continue;
            }
            if list == 0 {
                list = new_list(e);
            }
            list_push_value(e, list, actor);
        }
    }
    list
}

// Typed from 00972840
/// For every actor of process levels 0 to 3 (from the head of level 0 to the tail of level 3):
/// if it is in combat with `target` it is told slot 0x434 with `target`; otherwise, unless
/// `keep_package` is set, an alarmed actor whose package target is `target` (or `target` is 0)
/// ends its interrupt package and its process is told slot 0x644 with 1. When `target` is the
/// player, each actor also gets `008bcb40`, loses its player crime list extra (`0041cf30`) and,
/// if slot 0x21c is true, every faction-list entry found by `Actor::IntegrateFactionLists`
/// (`008b8ca0`, 128 slots) whose flags have bit 4 (`005a2270`) is told `0047eb90(0)`. `this` is
/// not read.
pub fn update_combat_targets(e: &mut Engine, _this: Ptr, target: u32, keep_package: u8) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 3) {
        let object = object_at(e, lists, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 {
            continue;
        }
        if e.call(0x008b_c700, &args![actor, target]).bool() {
            e.vcall(actor, 0x434, &args![target]);
        } else if keep_package == 0 && e.call(0x008a_61b0, &args![actor]).bool() {
            let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
            if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
                let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
                let holder = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let reference = e.call(0x0068_0020, &args![holder]).u32();
                if reference == target || target == 0 {
                    e.call(0x0088_1680, &args![actor, 0u32]);
                    let process = process_of(e, actor);
                    e.vcall(process, 0x644, &args![1u32]);
                }
            }
        }
        if target == e.mem.u32(PLAYER) {
            e.call(0x008b_cb40, &args![actor]);
            let extra = actor.wrapping_add(EXTRA_LIST);
            e.call(0x0041_cf30, &args![extra, actor]);
            if e.vcall(actor, 0x21c, &[]).bool() {
                let base = e.call(BASE_DATA, &args![actor]).u32();
                let factions = e.call(0x005d_8a70, &args![base.wrapping_add(0x30)]).u32();
                let extra = actor.wrapping_add(EXTRA_LIST);
                let record = e.call(0x0042_e800, &args![extra]).u32();
                let rank = if record == 0 {
                    0
                } else {
                    e.mem.u32(record.wrapping_add(0xc))
                };
                e.with_stack(0x200, |e, found| {
                    let count = e
                        .call(
                            0x008b_8ca0,
                            &args![actor, found.addr(), 0x80u32, factions, rank],
                        )
                        .u32();
                    for i in 0..count {
                        let entry = e.mem.u32(found.addr().wrapping_add(4 * i));
                        if entry != 0 && e.call(0x005a_2270, &args![entry]).bool() {
                            e.call(NOTIFY_ACTOR, &args![entry, 0u32]);
                        }
                    }
                });
            }
        }
    }
}

/// The exe's double 0.0 the fatigue pass compares with (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;

// Typed from 00972bb0
/// For every actor of level 0: an actor that answers slot 0x22c (with 0) and has positive health
/// (`005f0b00` of its base data) and does not answer slot 0x9c has its process told slot 0x4d8
/// with the actor. Any other actor whose fatigue percentage (`00893530`) is not above 0, whose
/// base data's embedded object at +0x30 answers slot 0x60 with a non-zero word, and that has a
/// process, has the process told slot 0x418 with the actor and the three words of the vector
/// slot 0x1f4 returns, then 0.0.
pub fn fatigue_pass(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 && e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            let base = e.call(BASE_DATA, &args![actor]).u32();
            if e.call(0x005f_0b00, &args![base]).i32() > 0 && !e.vcall(actor, 0x9c, &[]).bool() {
                let process = process_of(e, actor);
                e.vcall(process, 0x4d8, &args![actor]);
            }
        } else if actor != 0 {
            let fatigue = e.call(0x0089_3530, &args![actor]).f64();
            let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
            if fatigue <= zero {
                let base = e.call(BASE_DATA, &args![actor]).u32();
                let embedded = base.wrapping_add(0x30);
                if e.vcall(embedded, 0x60, &[]).u16() != 0 {
                    let process = process_of(e, actor);
                    if process != 0 {
                        let vector = e.vcall(actor, 0x1f4, &args![]).u32();
                        let (x, y, z) = (
                            e.mem.u32(vector),
                            e.mem.u32(vector.wrapping_add(4)),
                            e.mem.u32(vector.wrapping_add(8)),
                        );
                        e.vcall(process, 0x418, &args![actor, x, y, z, 0.0f32]);
                    }
                }
            }
        }
    }
}

// Typed from 00973460
/// Whether some actor of level 0 (the tail index is checked before each step, and the walk stops
/// at the first hit) is a mobile object whose slot 0x218 is true and for which
/// `008a81e0(actor, reference)` is 3, unless it is `00493bb0` with a package target (slot 0x428)
/// that is `reference` and for which `009818b0` holds.
pub fn actor_wants_reference(e: &mut Engine, this: Ptr, reference: u32) -> bool {
    let mut found = false;
    let mut actor = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) && !found {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0
            && e.vcall(actor, 0x218, &[]).bool()
            && e.call(0x008a_81e0, &args![actor, reference]).u32() == 3
        {
            let mut excused = false;
            if e.call(0x0049_3bb0, &args![actor]).bool() && e.vcall(actor, 0x428, &[]).u32() != 0 {
                let package = e.vcall(actor, 0x428, &[]).u32();
                if e.call(0x0040_30b0, &args![package]).u32() == reference {
                    let package = e.vcall(actor, 0x428, &[]).u32();
                    excused = e.call(0x0098_18b0, &args![package]).bool();
                }
            }
            if !excused {
                found = true;
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 00973590
/// `ProcessLists::BuildFollowerListRecursive` (Xbox PDB): adds to `list` the followers of
/// `reference` (the list at +0xC of its extra data's follower record, `00422700`) and the
/// level-0 actors whose package (type 2 or 7) targets it (`00881650`), each one not yet in the
/// list, and recurses on each one added.
pub fn build_follower_list_recursive(e: &mut Engine, this: Ptr, reference: u32, list: u32) {
    walk_followers(e, this, reference, list);
}

fn walk_followers(e: &mut Engine, this: Ptr, reference: u32, list: u32) {
    let extra = reference.wrapping_add(EXTRA_LIST);
    let record = e.call(0x0042_2700, &args![extra]).u32();
    if record != 0 {
        let mut node = e.mem.u32(record.wrapping_add(0xc));
        while node != 0 && !list_is_empty(e, node) {
            let follower = node_value(e, node);
            if !list_contains_value(e, list, follower) {
                list_push_value(e, list, follower);
                typed_call!(
                    FAMILY,
                    0x0097_3590,
                    build_follower_list_recursive(e, this, follower, list)
                );
            }
            node = node_next(e, node);
        }
    }
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
        if package == 0 {
            continue;
        }
        let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
        let mut kind = e.call(PACKAGE_TYPE, &args![package]).u32();
        if kind != 2 {
            let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
            kind = e.call(PACKAGE_TYPE, &args![package]).u32();
            if kind != 7 {
                continue;
            }
        }
        if e.call(0x0088_1650, &args![actor]).u32() == reference
            && !list_contains_value(e, list, actor)
        {
            list_push_value(e, list, actor);
            typed_call!(
                FAMILY,
                0x0097_3590,
                build_follower_list_recursive(e, this, actor, list)
            );
        }
    }
}

// Typed from 00973ab0
/// The first actor of level 0 that owns `reference` (`TESObjectREFR::IsAnOwner`,
/// `005785e0(actor, 1)`) and whose base data's `SellBuysItem` (`0047f600` on
/// `004181e0(actor) + 0x90`, with the form `007af430(reference)`) holds, or 0.
pub fn owner_actor_of(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    let mut result = 0u32;
    let mut index = 0u32;
    while result == 0 && index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 && e.call(0x0057_85e0, &args![reference, actor, 1u32]).bool() {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let base = e.call(BASE_DATA, &args![actor]).u32();
            if e.call(0x0047_f600, &args![base.wrapping_add(0x90), form])
                .bool()
            {
                result = actor;
            }
        }
    }
    result
}

// Typed from 00973cb0
/// Tells the process (`008d8520`) of every actor of level 0 slot 0x2c4 with `reference, 3`.
pub fn tell_processes_reference(e: &mut Engine, this: Ptr, reference: u32) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object != 0 && is_actor(e, object) {
            let process = process_of(e, object);
            e.vcall(process, 0x2c4, &args![reference, 3u32]);
        }
    }
}

// Typed from 00973d50
/// Whether some object of level 0 for which `00574900` holds has a base form (`007af430`)
/// whose `00516bf0` is `value`.
pub fn object_with_base_value(e: &mut Engine, this: Ptr, value: u32) -> bool {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object != 0 && e.call(IN_DIALOG, &args![object]).bool() {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
            if e.call(0x0051_6bf0, &args![form]).u32() == value {
                return true;
            }
        }
    }
    false
}

// Typed from 00973de0
/// Goes through the objects of the array (`0055b980` gives their number) and ends the interrupt
/// package (`00881680` with 0) of every actor that does not answer slot 0x22c (with 0) and is
/// either far from the player (the player's `009549a0(actor)` holds and the distance,
/// `005723b0`, is above 350.0) or has `GetForceNextUpdate` (`00566950`); then calls
/// `008ad910(actor, player, 0, 0)`.
pub fn end_interrupt_far_actors(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index
        < e.call(ARRAY_COUNT, &args![this.addr().wrapping_add(4)])
            .u32()
    {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            continue;
        }
        let player_ref = e.mem.u32(PLAYER);
        let mut ends = false;
        let mut decided = false;
        if e.call(0x0095_49a0, &args![player_ref, actor]).bool() {
            let distance = e
                .call(0x0057_23b0, &args![player_ref, actor, 0u32, 0u32])
                .f64();
            let far = f64::from_bits(e.mem.u64(0x0102_c188));
            if distance > far {
                ends = true;
                decided = true;
            }
        }
        if !decided {
            ends = e.call(0x0056_6950, &args![actor]).bool();
        }
        if ends {
            e.call(0x0088_1680, &args![actor, 0u32]);
            let player_ref = e.mem.u32(PLAYER);
            e.call(0x008a_d910, &args![actor, player_ref, 0u32, 0u32]);
        }
    }
}

// Typed from 00973ee0
/// Like `fn_00973de0` for the given `reference` (nothing happens when it is 0): every actor
/// that does not answer slot 0x22c (with 0) and for which the player's `00954a70(actor, 0)` or
/// its own `00566950` holds ends its interrupt package and gets
/// `008ad910(actor, reference, 0, 0)`.
pub fn end_interrupt_for_reference(e: &mut Engine, this: Ptr, reference: u32) {
    if reference == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < e.call(ARRAY_COUNT, &args![this.addr().wrapping_add(4)])
            .u32()
    {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            continue;
        }
        let player_ref = e.mem.u32(PLAYER);
        if e.call(0x0095_4a70, &args![player_ref, actor, 0u32]).bool()
            || e.call(0x0056_6950, &args![actor]).bool()
        {
            e.call(0x0088_1680, &args![actor, 0u32]);
            e.call(0x008a_d910, &args![actor, reference, 0u32, 0u32]);
        }
    }
}

/// The temp change list's callees: the player's sleep test (`0094df60`), the deleting
/// destructor slot (0x10), the model file lookup (`00484e60`), the dialogue tests
/// (`00574900`, `00705190`), the released reference (`0092f160`), the cell's loaded test
/// (`004511e0`), the death tests (`0087f3d0`, `0087f4a0`), the tick count and calendar time
/// (`00526100`, `00867e30`), the actor's zone (`00567d20`) and its test (`00526320`), the menu
/// mode (`00702640`), the dropped item list (`0041df90`, `0041de40`, `0041dfd0`) and the
/// delete (`00572270`).
const SLEEPING_TEST: u32 = 0x0094_df60;
const DELETING_DESTRUCTOR_SLOT: u32 = 0x10;
const FILE_LOOKUP: u32 = 0x0048_4e60;
const IN_DIALOG: u32 = 0x0057_4900;
const DIALOG_ACTOR: u32 = 0x0070_5190;
const RELEASE_REFERENCE: u32 = 0x0092_f160;
const CELL_GETTER: u32 = 0x008d_6f30;
const TES: u32 = 0x011d_ea10;
const CELL_LOADED: u32 = 0x0045_11e0;
const CASE2_TEST_A: u32 = 0x0087_f3d0;
const CASE2_TEST_B: u32 = 0x0087_f4a0;
const TICK_COUNT: u32 = 0x0052_6100;
const CALENDAR_TIME: u32 = 0x0086_7e30;
const ZONE_OF: u32 = 0x0056_7d20;
const ZONE_TEST: u32 = 0x0052_6320;
const MENU_MODE: u32 = 0x0070_2640;
const DROPPED_ITEMS: u32 = 0x0041_df90;
const EXTRA_ADD_DROPPED: u32 = 0x0041_de40;
const EXTRA_REMOVE_DROPPED: u32 = 0x0041_dfd0;
const MARK_DELETED: u32 = 0x0057_2270;

/// What the temp change list does after handling one entry.
enum TempStep {
    /// Go on with the next node.
    Next,
    /// Start again at the head of the list.
    Restart,
}

/// The actor the list is working on (`TEMP_CHANGE_ACTOR`, re-read at every use).
fn temp_actor(e: &Engine) -> u32 {
    e.mem.u32(TEMP_CHANGE_ACTOR)
}

/// Removes `actor` from the temp change list and clears its byte at +0x82.
fn remove_from_temp_list(e: &mut Engine, head: u32, actor: u32) {
    list_remove_value(e, head, actor);
    if actor != 0 {
        e.mem.set_u8(actor.wrapping_add(0x82), 0);
    }
}

/// The same for the current actor (read from the global again).
fn remove_temp_actor_from_list(e: &mut Engine, head: u32) {
    let actor = temp_actor(e);
    remove_from_temp_list(e, head, actor);
}

/// `ProcessArray::RemoveActor(current, level)` when the current actor has a process.
fn remove_temp_actor_from_array(e: &mut Engine, array: u32) {
    let actor = temp_actor(e);
    if process_of(e, actor) != 0 {
        let level = process_level(e, actor) as u32;
        e.call(ARRAY_REMOVE_ACTOR, &args![array, actor, level]);
    }
}

/// Deletes the current actor under the game lock (`~TESForm`, flags 1).
fn delete_temp_actor_under_lock(e: &mut Engine) {
    lock_enter(e, GAME_LOCK);
    let actor = temp_actor(e);
    if actor != 0 {
        e.vcall(actor, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
    }
    lock_leave(e, GAME_LOCK);
}

/// A reference without a file the engine could reload it from: the model loader test
/// `00440d80` holds and the file lookup `00484e60(actor, -1)` finds none.
fn temp_actor_has_no_file(e: &mut Engine) -> bool {
    let actor = temp_actor(e);
    typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && e.call(FILE_LOOKUP, &args![actor, 0xffff_ffffu32]).u32() == 0
}

/// When one of the model-loader tests (`00440d80`, `00440da0`) holds for the current actor: if
/// it has a process and the lock can be entered, removes it from the process array, runs
/// `00931e80` on it and leaves the lock. Returns whether the model-loader test held.
fn release_loaded_model_actor(e: &mut Engine, array: u32) -> bool {
    let actor = temp_actor(e);
    if !(typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)))
    {
        return false;
    }
    let actor = temp_actor(e);
    if process_of(e, actor) != 0 && e.call(LOCK_TRY_ENTER, &args![GAME_LOCK]).bool() {
        let actor = temp_actor(e);
        let level = process_level(e, actor) as u32;
        e.call(ARRAY_REMOVE_ACTOR, &args![array, actor, level]);
        e.call(TEMP_ARRAY_REMOVE, &args![actor]);
        lock_leave(e, GAME_LOCK);
    }
    true
}

// Typed from 0096eb40
/// `ProcessLists::ChangeProcessLevelTempList` (Xbox PDB): works through the
/// `TempShouldMoveList` changing the process level of each mobile object (`TEMP_CHANGE_ACTOR`
/// is the one being handled; the global is re-read at every use). It returns at once while the
/// player is sleeping or resting. For each entry that answers true to slot 0xfc
/// (`IsMobileObject`) and is not skipped by `00576d30`, [`handle_temp_change_actor`] decides what
/// happens and whether the walk restarts at the head of the list; when the list is exhausted
/// every remaining item is flagged with `SetNeedToChangeProcess(true)`.
///
/// An entry for which slot 0xfc is false is retried without advancing (the game relies on the
/// slot being true for everything in the list).
pub fn change_process_level_temp_list(e: &mut Engine, this: Ptr) {
    let player = e.mem.u32(PLAYER);
    if e.call(SLEEPING_TEST, &args![player]).bool() {
        return;
    }
    let head = this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST);
    let mut node = head;
    while node != 0 && node_value(e, node) != 0 {
        e.mem.set_u32(TEMP_CHANGE_ACTOR, 0);
        let first = node_value(e, node);
        if e.vcall(first, SLOT_IS_MOBILE_OBJECT, &[]).bool() {
            let value = node_value(e, node);
            e.mem.set_u32(TEMP_CHANGE_ACTOR, value);
        }
        if temp_actor(e) == 0 {
            continue;
        }
        let mut high = 0u32;
        let current = temp_actor(e);
        if is_actor(e, current) {
            high = temp_actor(e);
        }
        node = node_next(e, node);
        let current = temp_actor(e);
        if typed_call!(
            leaf::FAMILY,
            0x0057_6d30,
            leaf::form_flag_200000(e, current)
        ) {
            continue;
        }
        if let TempStep::Restart = handle_temp_change_actor(e, this, high) {
            node = head;
        }
    }
    // Everything left is flagged to be looked at again.
    let mut node = head;
    while node != 0 && node_value(e, node) != 0 {
        let object = node_value(e, node);
        e.vcall(object, SLOT_CHANGE_PROCESS, &args![1u32]);
        node = node_next(e, node);
    }
}

/// Handles the current actor (`TEMP_CHANGE_ACTOR`; `high` is it when it is an actor). Four
/// cases, tried in this order:
///
/// 1. it is an actor without a process, or the player is talking to somebody else about a
///    reference (`00574900`, `Interface::InDialogWith`): it leaves the process array (and is
///    deleted, `AddReference`d or released as the flags say) and the list;
/// 2. a dead, non-essential high actor whose death time has passed and whose cell is not
///    loaded is removed with its dropped items;
/// 3. a loaded-model actor is released at once if the lock is free;
/// 4. otherwise, depending on the menu mode and `iFormFlags`, the actor is taken out of the
///    list and put on the process level it asks for.
fn handle_temp_change_actor(e: &mut Engine, this: Ptr, high: u32) -> TempStep {
    let array = this.addr().wrapping_add(4);
    let head = this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST);

    // Case 1: the negation of `(!actor || process != 0) && (!574900 || dialog == current)`.
    let current = temp_actor(e);
    let mut case_one = false;
    if is_actor(e, current) {
        let current = temp_actor(e);
        case_one = process_of(e, current) == 0;
    }
    if !case_one {
        let current = temp_actor(e);
        if e.call(IN_DIALOG, &args![current]).bool() {
            let talking_to = e.call(DIALOG_ACTOR, &[]).u32();
            case_one = talking_to != temp_actor(e);
        }
    }
    if case_one {
        let current = temp_actor(e);
        if e.call(IN_DIALOG, &args![current]).bool()
            && e.call(RELEASE_REFERENCE, &args![current]).bool()
        {
            typed_call!(
                FAMILY,
                0x0096_d450,
                add_reference(e, Ptr::new(PROCESS_LISTS), current, 0, 0, 0, 0)
            );
        } else if temp_actor_has_no_file(e)
            || (e.call(IN_DIALOG, &args![temp_actor(e)]).bool()
                && !e.call(RELEASE_REFERENCE, &args![temp_actor(e)]).bool())
        {
            remove_temp_actor_from_array(e, array);
            delete_temp_actor_under_lock(e);
        } else {
            release_loaded_model_actor(e, array);
        }
        remove_temp_actor_from_list(e, head);
        return TempStep::Restart;
    }

    // Case 2.
    if high != 0
        && e.vcall(high, SLOT_0X22C, &args![0u32]).bool()
        && !e.call(CASE2_TEST_A, &args![high]).bool()
        && e.call(CASE2_TEST_B, &args![high]).bool()
    {
        let cell = e.call(CELL_GETTER, &args![high]).u32();
        let tes = e.mem.u32(TES);
        if !e.call(CELL_LOADED, &args![tes, cell, 0u32]).bool() {
            let process = process_of(e, high);
            let death_time = e.vcall(process, 0x69c, &[]).f32();
            if death_time != 0.0 {
                let process = process_of(e, high);
                let death_time = e.vcall(process, 0x69c, &[]).f32();
                let ticks = e.call(TICK_COUNT, &[]).u32();
                let deadline = f64::from(ticks) + f64::from(death_time);
                let now = e.call(CALENDAR_TIME, &args![CALENDAR]).u32();
                if f64::from(now) > deadline {
                    let zone = e.call(ZONE_OF, &args![high]).u32();
                    if zone != 0 && e.call(ZONE_TEST, &args![zone]).bool() {
                        return TempStep::Next;
                    }
                    delete_dead_actor(e, head, high);
                    return TempStep::Restart;
                }
            }
        }
    }

    // Case 3.
    let current = temp_actor(e);
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, current))
        && e.call(LOCK_TRY_ENTER, &args![GAME_LOCK]).bool()
    {
        remove_temp_actor_from_array(e, array);
        let current = temp_actor(e);
        e.call(TEMP_ARRAY_REMOVE, &args![current]);
        remove_temp_actor_from_list(e, head);
        lock_leave(e, GAME_LOCK);
        return TempStep::Restart;
    }

    // Case 4.
    let current = temp_actor(e);
    let talking = e.call(IN_DIALOG, &args![current]).bool();
    let menu_other = talking && e.call(MENU_MODE, &[]).u32() != 0x3f1;
    if !menu_other {
        let current = temp_actor(e);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current)) & 0x2_0000 == 0 {
            return TempStep::Next;
        }
        let current = temp_actor(e);
        if e.call(IN_DIALOG, &args![current]).bool() {
            return TempStep::Next;
        }
    }
    let current = temp_actor(e);
    e.vcall(current, SLOT_CHANGE_PROCESS, &args![0u32]);
    remove_temp_actor_from_list(e, head);
    // Slot 0x224 is called; the game keeps its result in a local it never reads.
    let current = temp_actor(e);
    e.vcall(current, 0x224, &[]);
    if temp_actor_has_no_file(e) {
        remove_temp_actor_from_array(e, array);
        delete_temp_actor_under_lock(e);
        return TempStep::Restart;
    }
    if release_loaded_model_actor(e, array) {
        return TempStep::Restart;
    }
    let current = temp_actor(e);
    let process = process_of(e, current);
    if process != 0 && e.vcall(process, 0x360, &[]).bool() {
        let process = process_of(e, current);
        let package = e.vcall(process, SLOT_0X22C, &[]).u32();
        if package == 0
            || (e.call(PACKAGE_TYPE, &args![package]).u32() != 1
                && e.call(PACKAGE_TYPE, &args![package]).u32() != 2)
        {
            let process = process_of(e, current);
            e.vcall(process, 0x364, &args![0u32]);
            let process = process_of(e, current);
            let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
            e.call(ARRAY_ADD_ACTOR, &args![array, current, level]);
        }
    } else {
        e.vcall(current, 0x260, &[]);
        let current = temp_actor(e);
        if current != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current)) & 0x2_0000 != 0
        {
            e.vcall(current, SLOT_CHANGE_PROCESS, &args![0u32]);
        }
    }
    TempStep::Restart
}

/// A dead high actor is gone for good: slot 0x324 (1, 0, 0), then every item in its dropped-item
/// list is taken out, marked as deleted unless slot 0x160 says it should stay, the list is
/// removed, and the actor leaves the temp list.
fn delete_dead_actor(e: &mut Engine, head: u32, high: u32) {
    e.vcall(high, 0x324, &args![1u32, 0u32, 0u32]);
    let extra = high.wrapping_add(EXTRA_LIST);
    let dropped = e.call(DROPPED_ITEMS, &args![extra]).u32();
    if dropped != 0 {
        while !list_is_empty(e, dropped) {
            let item = node_value(e, dropped);
            let extra = item.wrapping_add(EXTRA_LIST);
            e.call(EXTRA_ADD_DROPPED, &args![extra, 0u32]);
            if !e.vcall(item, 0x160, &[]).bool() {
                e.call(MARK_DELETED, &args![item]);
            }
            e.call(LIST_POP_FRONT, &args![dropped]);
        }
        let extra = high.wrapping_add(EXTRA_LIST);
        e.call(EXTRA_REMOVE_DROPPED, &args![extra]);
    }
    remove_temp_actor_from_list(e, head);
}

/// The package target pass's callees: the extra package (`0041cb10`), the package extra setter
/// (`0041c930`), the global whose object is checked (`011ddf38`), its test (`0042ce10`) and the
/// list count (`005ae380`).
const EXTRA_PACKAGE: u32 = 0x0041_cb10;
const SET_PACKAGE_EXTRA: u32 = 0x0041_c930;
const GLOBAL_OBJECT: u32 = 0x011d_df38;
const GLOBAL_OBJECT_TEST: u32 = 0x0042_ce10;
const LIST_COUNT: u32 = 0x005a_e380;

// Typed from 00970810
/// For every object of process level 3 (from the head of level 0 to the tail of level 3) that is
/// an actor and not skipped by `00576d30`: if the actor's process has a package (slot 0x27c)
/// other than its current one (slot 0x22c) and the process level is 0 or 1, and the package is
/// `target`, tells the process slot 0x214; if its current package (slot 0x22c) is `target`,
/// tells slot 0x234 and (unless `0042ce10` of the global at `011ddf38` holds) slot 0x24 with
/// `actor, 1`; and if the actor's package extra (`0041cb10`) is `target`, calls
/// `ExtraDataList::SetPackageExtra` with zeros. `this` is not read.
pub fn update_package_targets(e: &mut Engine, _this: Ptr, target: u32) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 3) {
        let object = object_at(e, lists, index);
        let mut actor = 0u32;
        if object != 0
            && is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            actor = object;
        }
        if actor != 0 {
            let mut package = 0u32;
            if process_of(e, actor) != 0 {
                let process = process_of(e, actor);
                package = e.vcall(process, 0x27c, &[]).u32();
            }
            if process_of(e, actor) != 0 && {
                let process = process_of(e, actor);
                package != e.vcall(process, SLOT_0X22C, &[]).u32()
            } {
                let mut level_zero_or_one = 0u32;
                if process_of(e, actor) != 0 {
                    let process = process_of(e, actor);
                    let level =
                        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                    if (0..=1).contains(&level) {
                        level_zero_or_one = process_of(e, actor);
                    }
                }
                if package == target && level_zero_or_one != 0 {
                    e.vcall(level_zero_or_one, 0x214, &[]);
                }
            }
            if process_of(e, actor) != 0 && {
                let process = process_of(e, actor);
                e.vcall(process, SLOT_0X22C, &[]).u32() == target
            } {
                let process = process_of(e, actor);
                e.vcall(process, 0x234, &[]);
                let object = e.mem.u32(GLOBAL_OBJECT);
                if !e.call(GLOBAL_OBJECT_TEST, &args![object]).bool() {
                    let process = process_of(e, actor);
                    e.vcall(process, 0x24, &args![actor, 1u32]);
                }
            }
            let extra = actor.wrapping_add(EXTRA_LIST);
            if e.call(EXTRA_PACKAGE, &args![extra]).u32() == target {
                let extra = actor.wrapping_add(EXTRA_LIST);
                e.call(
                    SET_PACKAGE_EXTRA,
                    &args![extra, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32],
                );
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970f60
/// Builds the list of the level-0 actors that can detect the actor behind `reference`
/// (`0084e3a0`), sorted by distance to the player. Returns 0 when that actor is `00440da0`,
/// `00440d80` or answers slot 0x22c (with 1). First, when the actor's process (slot 0x5c0)
/// reports a positive count, the count is replaced by the number of entries of the list
/// `00971c30(actor, 0x15, 0)` (0 when there is none) and handed to the process (slot 0x348).
/// Then every level-0 actor that is not `00437bd0`, does not answer slot 0x234, is not the
/// target, does not answer slot 0x22c (with 0) and is not `00440da0`, and for which
/// `Actor::GetDetectionLevelAgainstActor(target)` (`008a0d10`) is positive, is pushed on the
/// list, which is created on the first hit. The list is sorted with `0083fd60` and
/// `DistanceListCompareFn`.
pub fn actors_detecting_reference(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    let actor = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    if actor != 0
        && (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            || e.vcall(actor, SLOT_0X22C, &args![1u32]).bool())
    {
        return 0;
    }
    let mut count = 0i32;
    if actor != 0 {
        let process = process_of(e, actor);
        count = e.vcall(process, 0x5c0, &[]).i32();
    }
    if count > 0 {
        let source = e
            .call(0x0097_1c30, &args![this, actor, 0x15u32, 0u32])
            .u32();
        count = if source != 0 {
            e.call(LIST_COUNT, &args![source]).i32()
        } else {
            0
        };
        let process = process_of(e, actor);
        e.vcall(process, 0x348, &args![count]);
    }
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let mut candidate = 0u32;
        if object != 0 && is_actor(e, object) {
            candidate = object;
        }
        if candidate != 0
            && !e.call(0x0043_7bd0, &args![candidate]).bool()
            && !e.vcall(candidate, 0x234, &[]).bool()
            && candidate != actor
            && !e.vcall(candidate, SLOT_0X22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, candidate))
        {
            let level = e.with_stack(4, |e, flag| {
                e.call(
                    0x008a_0d10,
                    &args![candidate, 0u32, actor, flag.addr(), 0u32, 0u32, 0u32, 0u32],
                )
                .i32()
            });
            if level > 0 {
                if list == 0 {
                    list = new_list(e);
                }
                list_push_value(e, list, candidate);
            }
        }
        index = index.wrapping_add(1);
    }
    if list != 0 {
        e.call(LIST_SORT, &args![list, 0x0097_0ee0u32]);
    }
    list
}

// Typed from 00973710
/// The highest "how much `reference` is noticed" value of the actors of level 0 (-100 to 100; 0
/// when there is no actor), 100 at once for an actor in combat with it. First clears the flag at
/// +0x66C of the player. Unless `skip_followers` is set, actors that are followers of
/// `reference` (`BuildFollowerListRecursive`), or when `reference` is the player and `00566950`
/// holds, are not looked at. For the others (slot 0x22c with 0, `00440da0` and `00437bd0` all
/// false): when `reference` is the player and the flag is not set, an actor within the distance
/// of the integer setting `011cd850` sets it; an actor in combat (`00493bb0`) that targets
/// `reference` (slot 0x428, `004030b0`) without `009818b0`, or an alarmed one (`008a61b0`) whose
/// package target (`00881650`) is the player, gives 100; otherwise the actor's process (slot
/// 0x2d4, `reference, 0`) gives the value (0x7fffffff meaning 0), clamped to -100..=100, and a
/// positive value of an actor that should attack the player (`008b06d0`) sets
/// `008c8bb0(player, 1)`. The value of the last actor looked at carries over to the actors
/// skipped afterwards.
pub fn highest_notice_value(e: &mut Engine, this: Ptr, reference: u32, skip_followers: u8) -> i32 {
    let mut value: i32 = -100;
    let mut highest: i32 = 0x7fff_ffff;
    let player_ref = e.mem.u32(PLAYER);
    typed_call!(
        FAMILY,
        0x0097_3a70,
        set_player_flag(e, Ptr::new(player_ref), 0)
    );
    let mut index = 0u32;
    loop {
        if index >= level_end(e, this, 0) {
            if highest == 0x7fff_ffff {
                highest = 0;
            }
            return highest;
        }
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        let mut skip = false;
        if skip_followers == 0 && actor != 0 {
            e.with_stack(8, |e, list| {
                e.call(LIST_CONSTRUCT, &args![list.addr()]);
                typed_call!(
                    FAMILY,
                    0x0097_3590,
                    build_follower_list_recursive(e, this, reference, list.addr())
                );
                if list_contains_value(e, list.addr(), actor)
                    || (reference == e.mem.u32(PLAYER) && e.call(0x0056_6950, &args![actor]).bool())
                {
                    skip = true;
                }
                e.call(LIST_DESTRUCT, &args![list.addr()]);
            });
        }
        if !skip
            && actor != 0
            && !e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            && !e.call(0x0043_7bd0, &args![actor]).bool()
        {
            let player_ref = e.mem.u32(PLAYER);
            if reference == player_ref
                && typed_call!(FAMILY, 0x0097_3a90, player_flag(e, Ptr::new(player_ref))) == 0
            {
                let distance = e
                    .call(0x0057_23b0, &args![reference, actor, 0u32, 0u32])
                    .f32();
                let setting = e.call(SETTING_INT_VALUE, &args![0x011c_d850u32]).u32();
                let limit = e.mem.u32(setting) as i32;
                if f64::from(distance) <= f64::from(limit) {
                    typed_call!(
                        FAMILY,
                        0x0097_3a70,
                        set_player_flag(e, Ptr::new(player_ref), 1)
                    );
                }
            }
            if e.call(0x0049_3bb0, &args![actor]).bool()
                || e.call(0x008a_61b0, &args![actor]).bool()
            {
                if e.call(0x0049_3bb0, &args![actor]).bool()
                    && e.vcall(actor, 0x428, &[]).u32() != 0
                {
                    let package = e.vcall(actor, 0x428, &[]).u32();
                    if e.call(0x0040_30b0, &args![package]).u32() == reference {
                        let package = e.vcall(actor, 0x428, &[]).u32();
                        if !e.call(0x0098_18b0, &args![package]).bool() {
                            return 100;
                        }
                    }
                }
                if e.call(0x008a_61b0, &args![actor]).bool()
                    && e.call(0x0088_1650, &args![actor]).u32() == e.mem.u32(PLAYER)
                {
                    return 100;
                }
            }
            let process = process_of(e, actor);
            value = e.vcall(process, 0x2d4, &args![reference, 0u32]).i32();
            if value == 0x7fff_ffff {
                value = 0;
            }
            value = value.clamp(-100, 100);
            if value > 0 {
                let player_ref = e.mem.u32(PLAYER);
                let attack = e.with_stack(4, |e, out| {
                    e.call(
                        0x008b_06d0,
                        &args![actor, player_ref, 0u32, out.addr(), 0u32],
                    )
                    .bool()
                });
                if attack {
                    e.call(0x008c_8bb0, &args![player_ref, 1u32]);
                }
            }
        }
        if highest == 0x7fff_ffff || highest < value {
            highest = value;
        }
        index = index.wrapping_add(1);
    }
}

/// The furniture pass's callees: the TES furniture list (`0055ac00`), the magic update
/// (`008c3c40`), the actor's space (`00575ca0`), a location's reference and type
/// (`0067f390`, `00678ca0`), the reference of a door's or cell's location (`00569b80`), the
/// furniture test (`00568680`), the bed and chair tests (`00509420`, `005093f0`), the
/// placement (`0088d2f0`), the navmesh point (`006d6f80`), the position set (`00575830`), the
/// after-placement call (`00562020`), the manager global and call (`01202d98`, `00c3dfa0`)
/// and the TES finish (`00450b60`).
const FURNITURE_LIST: u32 = 0x0055_ac00;
const UPDATE_MAGIC: u32 = 0x008c_3c40;
const SPACE_OF: u32 = 0x0057_5ca0;
const LOCATION_REFERENCE: u32 = 0x0067_f390;
const LOCATION_TYPE: u32 = 0x0067_8ca0;
const DOOR_OR_CELL_REFERENCE: u32 = 0x0056_9b80;
const IS_FURNITURE: u32 = 0x0056_8680;
const CAN_SLEEP_ON: u32 = 0x0050_9420;
const CAN_SIT_ON: u32 = 0x0050_93f0;
const PUT_ACTOR_IN: u32 = 0x0088_d2f0;
const NAVMESH_POINT: u32 = 0x006d_6f80;
const SET_POSITION: u32 = 0x0057_5830;
const AFTER_PLACEMENT: u32 = 0x0056_2020;
const PLACEMENT_MANAGER: u32 = 0x0120_2d98;
const MANAGER_CALL: u32 = 0x00c3_dfa0;
const TES_FINISH: u32 = 0x0045_0b60;
const PACKAGE_TARGET: u32 = 0x0088_1650;

/// `TESObjectREFR::GetFirstFreeMarkerIndex(1)` (Xbox PDB, `005682c0`) of a piece of furniture;
/// -1 when none is free.
fn first_free_marker(e: &mut Engine, furniture: u32) -> i32 {
    e.call(0x0056_82c0, &args![furniture, 1u32]).i32()
}

/// `TESObjectREFR::GetMarkerAtIndex(index, data)` (Xbox PDB, `00568500`): whether the marker can
/// be used with the process's marker data.
fn marker_usable(e: &mut Engine, furniture: u32, index: i32, data: u32) -> bool {
    e.call(0x0056_8500, &args![furniture, index, data]).bool()
}

/// Whether `furniture` can be used by `actor`: it has no owner (`TESObjectREFR::GetOwner`,
/// `00567790`) or the actor is an owner (`TESObjectREFR::IsAnOwner`, `005785e0(actor, 1)`).
fn furniture_allowed(e: &mut Engine, furniture: u32, actor: u32) -> bool {
    e.call(0x0056_7790, &args![furniture]).u32() == 0
        || e.call(0x0057_85e0, &args![furniture, actor, 1u32]).bool()
}

// Typed from 00972d30
/// `ProcessLists::PlaceActorsinBedsOrChairs` (Xbox PDB): for every actor of level 0 that is not
/// skipped (slot 0x22c with 0 false, slot 0x218 true, not `004938e0`, not `008a3b30`, slot 0x214
/// zero, and the level of its process, `0045cd60`, zero) updates its magic (`008c3c40(0, 0)`)
/// and finds a piece of furniture for it: the furniture its package targets (`00881650`, or the
/// current reference of a patrol package, type 0xd, `009f3390`), else the furniture of its
/// package location (`00886080`: `0067f390` its reference, `00569b80` for a location of type 6,
/// else the process's slot 0x514), if it is furniture (`00568680`) in the actor's space
/// (`00575ca0`). Without one: with a sleep package (type 4) whose slot 0x13c holds, the first
/// bed (`CanSleepOn`, `00509420`) of the furniture list `0055ac00(TES)` the actor may use and
/// that has a free marker (`005682c0`, `00568500`); with an eat package (type 3) whose slot
/// 0x13c holds and that has a best food item (`00891d30`), the first chair (`CanSitOn`,
/// `005093f0`) likewise. Furniture without a usable marker is removed from the list the search
/// walks. When furniture was found and the actor has a 3D node (slot 0x1d0),
/// `Actor::PutActorInChairBedQuick` (`0088d2f0(furniture, marker data, marker index, sleep)`)
/// places it; when the package's furniture had no usable marker, the actor is moved to the
/// closest navmesh point (`006d6f80`) of its position instead. If an actor was placed (the
/// result of the last placing), `00c3dfa0` is called on the global at `01202d98`; finally
/// `00450b60` on `TES`.
pub fn place_actors_in_beds_or_chairs(e: &mut Engine, this: Ptr) {
    let tes = e.mem.u32(TES);
    let mut node = e.call(FURNITURE_LIST, &args![tes]).u32();
    let mut placed = false;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            || !e.vcall(actor, 0x218, &[]).bool()
            || e.call(0x0049_38e0, &args![actor]).bool()
            || e.call(0x008a_3b30, &args![actor]).bool()
            || e.vcall(actor, 0x214, &[]).u32() != 0
        {
            continue;
        }
        let process = process_of(e, actor);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
            continue;
        }
        e.call(UPDATE_MAGIC, &args![actor, 0u32, 0u32]);
        let space = e.call(SPACE_OF, &args![actor]).u32();
        let mut chosen = 0u32;
        let mut sleep = 0u8;
        let mut no_marker = false;
        let location = e.call(0x0088_6080, &args![actor]).u32();
        let mut target = e.call(PACKAGE_TARGET, &args![actor]).u32();
        let package = e.call(CURRENT_PACKAGE, &args![actor]).u32();
        if package != 0 && e.call(PACKAGE_TYPE, &args![package]).u32() == 0xd {
            let process = process_of(e, actor);
            let patrol = e.vcall(process, 0x274, &[]).u32();
            if patrol != 0 && e.vcall(patrol, 8, &[]).u32() == 0xd {
                target = e.call(0x009f_3390, &args![patrol]).u32();
            }
        }
        let mut location_reference = 0u32;
        if location != 0 {
            location_reference = e.call(LOCATION_REFERENCE, &args![location]).u32();
        }
        if location != 0 && e.call(LOCATION_TYPE, &args![location]).u32() == 6 {
            location_reference = e.call(DOOR_OR_CELL_REFERENCE, &args![actor]).u32();
        }
        if location_reference == 0 {
            location_reference = if process_of(e, actor) == 0 {
                0
            } else {
                let process = process_of(e, actor);
                e.vcall(process, 0x514, &[]).u32()
            };
        }
        let process = process_of(e, actor);
        let marker_data = e.vcall(process, 0x4d4, &[]).u32();
        let mut marker_index: i32 = -1;

        let target_usable = target != 0
            && e.call(IS_FURNITURE, &args![target]).bool()
            && e.call(SPACE_OF, &args![target]).u32() == space;
        let location_usable = !target_usable
            && location_reference != 0
            && e.call(IS_FURNITURE, &args![location_reference]).bool()
            && e.call(SPACE_OF, &args![location_reference]).u32() == space;
        if target_usable || location_usable {
            chosen = if target_usable {
                target
            } else {
                location_reference
            };
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, chosen));
            if e.call(CAN_SLEEP_ON, &args![base]).bool() {
                sleep = 1;
            }
            marker_index = first_free_marker(e, chosen);
            if marker_index == -1 || !marker_usable(e, chosen, marker_index, marker_data) {
                chosen = 0;
                no_marker = true;
            }
        } else if package != 0
            && e.call(PACKAGE_TYPE, &args![package]).u32() == 4
            && e.vcall(package, 0x13c, &args![actor, 0u32, -1.0f32, 0u32])
                .bool()
        {
            if !e.call(0x0057_9670, &args![actor]).bool() {
                let process = process_of(e, actor);
                e.vcall(process, 0x284, &args![1u32]);
            }
            while node != 0 && !list_is_empty(e, node) && chosen == 0 {
                let item = node_item(e, node);
                let furniture = e.mem.u32(item);
                let mut removed = false;
                if e.call(SPACE_OF, &args![furniture]).u32() == space
                    && furniture_allowed(e, furniture, actor)
                {
                    let base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                    if e.call(CAN_SLEEP_ON, &args![base]).bool() {
                        marker_index = first_free_marker(e, furniture);
                        if marker_index == -1
                            || !marker_usable(e, furniture, marker_index, marker_data)
                        {
                            list_remove_value(e, node, furniture);
                            node = e.call(FURNITURE_LIST, &args![tes]).u32();
                            removed = true;
                        } else {
                            chosen = furniture;
                            sleep = 1;
                        }
                    }
                }
                if !removed {
                    node = node_next(e, node);
                }
            }
        } else if package != 0
            && e.call(PACKAGE_TYPE, &args![package]).u32() == 3
            && e.vcall(package, 0x13c, &args![actor, 0u32, -1.0f32, 0u32])
                .bool()
            && e.call(0x0089_1d30, &args![actor]).u32() != 0
        {
            if !e.call(0x008a_7870, &args![actor]).bool() {
                let process = process_of(e, actor);
                e.vcall(process, 0x288, &args![actor, 1u32]);
                e.vcall(actor, 0x200, &args![1u32]);
            }
            while node != 0 && !list_is_empty(e, node) && chosen == 0 {
                let item = node_item(e, node);
                let furniture = e.mem.u32(item);
                let mut removed = false;
                if e.call(SPACE_OF, &args![furniture]).u32() == space
                    && furniture != 0
                    && furniture_allowed(e, furniture, actor)
                {
                    let base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                    if e.call(CAN_SIT_ON, &args![base]).bool() {
                        marker_index = first_free_marker(e, furniture);
                        if marker_index == -1
                            || !marker_usable(e, furniture, marker_index, marker_data)
                        {
                            list_remove_value(e, node, furniture);
                            node = e.call(FURNITURE_LIST, &args![tes]).u32();
                            removed = true;
                        } else {
                            chosen = furniture;
                            sleep = 0;
                        }
                    }
                }
                if !removed {
                    node = node_next(e, node);
                }
            }
        }

        if chosen != 0 && e.vcall(actor, SLOT_GET_NODE, &[]).u32() != 0 {
            placed = e
                .call(
                    PUT_ACTOR_IN,
                    &args![actor, chosen, marker_data, marker_index, u32::from(sleep)],
                )
                .bool();
        } else if no_marker {
            let vector = e.vcall(actor, 0x1f4, &[]).u32();
            let words = [
                e.mem.u32(vector),
                e.mem.u32(vector.wrapping_add(4)),
                e.mem.u32(vector.wrapping_add(8)),
            ];
            e.with_stack(12, |e, position| {
                for (i, word) in (0u32..).zip(words.iter()) {
                    e.mem.set_u32(position.addr().wrapping_add(4 * i), *word);
                }
                let cell = e.call(CELL_GETTER, &args![actor]).u32();
                let world_space = e.call(WORLD_SPACE, &args![actor]).u32();
                e.call(
                    NAVMESH_POINT,
                    &args![world_space, cell, vector, position.addr()],
                );
                e.call(SET_POSITION, &args![actor, position.addr()]);
            });
            e.call(AFTER_PLACEMENT, &args![actor]);
        }
    }
    if placed {
        let manager = e.mem.u32(PLACEMENT_MANAGER);
        e.call(MANAGER_CALL, &args![manager, 0u32]);
    }
    e.call(TES_FINISH, &args![tes]);
}

/// The temporary effect lists hold `NiPointer<BSTempEffect>`s: the `NiPointer` temporary's
/// construct and release (`00633c90`, `0045cec0`), the list's remove by value (`00631620`),
/// push (`0052a9b0`), head empty test (`004a4460`) and remove head (`004ee8a0`), the garbage
/// collector's add (`00868490`) and the spell clear (`0041fd00`).
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const NI_POINTER_LIST_REMOVE: u32 = 0x0063_1620;
const NI_POINTER_LIST_PUSH: u32 = 0x0052_a9b0;
const NI_POINTER_LIST_IS_EMPTY: u32 = 0x004a_4460;
const NI_POINTER_LIST_REMOVE_HEAD: u32 = 0x004e_e8a0;
const GARBAGE_COLLECTOR_ADD: u32 = 0x0086_8490;
const SET_CURRENT_SPELL: u32 = 0x0041_fd00;

/// The effect held by a node of a temporary effect list: `00559450` on the node's item address.
fn effect_of_node(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item))
}

/// Removes `effect` from the list headed by `list` through a `NiPointer` temporary.
fn remove_effect_from_list(e: &mut Engine, list: u32, effect: u32) {
    e.with_stack(4, |e, pointer| {
        e.call(NI_POINTER_CONSTRUCT, &args![pointer.addr(), effect]);
        e.call(NI_POINTER_LIST_REMOVE, &args![list, pointer.addr()]);
        e.call(NI_POINTER_RELEASE, &args![pointer.addr()]);
    });
}

/// The removal tail of the temporary effect sweeps: with a previous node, the effect is removed
/// by value from the list (starting at `previous`) and the walk goes on at the node after
/// `previous`; without one the head node is replaced by its successor (`RemoveHead`) and the
/// walk stays on `node`.
fn drop_effect_node(e: &mut Engine, node: u32, previous: u32, effect: u32) -> u32 {
    if previous != 0 {
        remove_effect_from_list(e, previous, effect);
        node_next(e, previous)
    } else {
        e.call(NI_POINTER_LIST_REMOVE_HEAD, &args![node]);
        node
    }
}

// Typed from 00973fd0
/// `ProcessLists::AddTempEffect` (Xbox PDB): adds `effect` (a `BSTempEffect`) to the
/// `MagicEffectList` (+0x60) when its slot 0x9c answers 4 to 6, else to the
/// `GlobalTempEffectList` (+0x58). Nothing happens for a null effect.
pub fn add_temp_effect(e: &mut Engine, this: Ptr, effect: u32) {
    if effect == 0 {
        return;
    }
    let kind = e.vcall(effect, 0x9c, &[]).i32();
    let list = if (4..=6).contains(&kind) {
        this.addr().wrapping_add(MAGIC_EFFECT_LIST)
    } else {
        this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST)
    };
    e.with_stack(4, |e, pointer| {
        e.call(NI_POINTER_CONSTRUCT, &args![pointer.addr(), effect]);
        e.call(NI_POINTER_LIST_PUSH, &args![list, pointer.addr()]);
        e.call(NI_POINTER_RELEASE, &args![pointer.addr()]);
    });
}

// Typed from 009740a0
/// Removes from both temporary effect lists (`GlobalTempEffectList`, +0x58, and
/// `MagicEffectList`, +0x60) every effect whose reference (`0084e3a0`) is `reference`: the
/// effect's spell is cleared (`0041fd00(effect, 0)`), it is handed to the garbage collector and
/// taken out of the list.
pub fn remove_effects_of_reference(e: &mut Engine, this: Ptr, reference: u32) {
    for list_offset in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        let list = this.addr().wrapping_add(list_offset);
        if e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
            continue;
        }
        let mut node = list;
        let mut previous = 0u32;
        while node != 0 && !e.call(NI_POINTER_LIST_IS_EMPTY, &args![node]).bool() {
            let effect = effect_of_node(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect)) == reference {
                e.call(SET_CURRENT_SPELL, &args![effect, 0u32]);
                e.call(GARBAGE_COLLECTOR_ADD, &args![effect]);
                node = drop_effect_node(e, node, previous, effect);
            } else {
                previous = node;
                node = node_next(e, node);
            }
        }
    }
}

// Typed from 00974290
/// Removes from the `GlobalTempEffectList` (+0x58) the effects whose slot 0x9c answers 2 and
/// that are a magic caster effect (`__RTDynamicCast` between the two type descriptors at
/// `0119c08c` and `0119c1e8`) whose `00700300` is `owner`: the effect's `00490e40` (when it has
/// one) gets `00450f90(1)`, the spell is cleared and the effect is handed to the garbage
/// collector and removed. Nothing happens for a null `owner`.
pub fn remove_caster_effects(e: &mut Engine, this: Ptr, owner: u32) {
    if owner == 0 {
        return;
    }
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    if e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        return;
    }
    let mut node = list;
    let mut previous = 0u32;
    while node != 0 && !e.call(NI_POINTER_LIST_IS_EMPTY, &args![node]).bool() {
        let effect = effect_of_node(e, node);
        let mut matched = false;
        if e.vcall(effect, 0x9c, &[]).i32() == 2 {
            let caster = e
                .call(
                    0x00ec_43fb,
                    &args![effect, 0u32, 0x0119_c08cu32, 0x0119_c1e8u32, 0u32],
                )
                .u32();
            if caster != 0 && e.call(0x0070_0300, &args![caster]).u32() == owner {
                matched = true;
                let helper = e.call(0x0049_0e40, &args![caster]).u32();
                if helper != 0 {
                    e.call(0x0045_0f90, &args![helper, 1u32]);
                }
                e.call(SET_CURRENT_SPELL, &args![caster, 0u32]);
                e.call(GARBAGE_COLLECTOR_ADD, &args![effect]);
                node = drop_effect_node(e, node, previous, effect);
            }
        }
        if !matched {
            previous = node;
            node = node_next(e, node);
        }
    }
}

/// One walk of [`update_temp_effects`] over a temporary effect list: updates every effect (slot
/// 0x94 with the time `delta`) and removes those whose update returns false, which (for
/// `release_first`, the `GlobalTempEffectList`) first get slot 0x90.
fn update_effect_list(e: &mut Engine, list: u32, delta: f32, release_first: bool) {
    if e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        return;
    }
    let mut node = list;
    let mut first = true;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if !first {
            node = node_next(e, node);
        }
        if effect == 0 || e.vcall(effect, 0x94, &args![delta]).bool() {
            if first {
                node = node_next(e, node);
                first = false;
            }
        } else {
            if release_first {
                e.vcall(effect, 0x90, &[]);
            }
            e.call(GARBAGE_COLLECTOR_ADD, &args![effect]);
            remove_effect_from_list(e, list, effect);
        }
    }
}

// Typed from 00974420
/// Per-frame update of the temporary effects, one after the other. First tells the process
/// (`008d8520`) of every object of level 0 that is an actor and answers slot 0x57c with true
/// slot 0x584 with the actor. Then updates the `GlobalTempEffectList` and the `MagicEffectList`
/// with the time `delta` (slot 0x94 of each effect; an effect whose update returns false is
/// released, slot 0x90 for the first list, handed to the garbage collector and taken out of the
/// list).
pub fn update_temp_effects(e: &mut Engine, this: Ptr, delta: f32) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let process = if object != 0 {
            process_of(e, object)
        } else {
            0
        };
        if is_actor(e, object) && process != 0 && e.vcall(process, 0x57c, &[]).bool() {
            e.vcall(process, 0x584, &args![object]);
        }
        index = index.wrapping_add(1);
    }
    update_effect_list(
        e,
        this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST),
        delta,
        true,
    );
    update_effect_list(e, this.addr().wrapping_add(MAGIC_EFFECT_LIST), delta, false);
}

// --- 009746c0 .. 00974e90: temporary effects, shader hit effects -----------------------------

/// The effect class test (`0043b300(type, effect)`) and the effect's worldspace (`00441110`).
const EFFECT_IS_OF_TYPE: u32 = 0x0043_b300;
const EFFECT_WORLDSPACE: u32 = 0x0044_1110;
/// Setters of an effect's bytes at +0x24 and +0x28.
const EFFECT_SET_FLAG_0X24: u32 = 0x0046_1310;
const EFFECT_SET_FLAG_0X28: u32 = 0x0092_9260;
/// The effect classes the sweeps test.
const EFFECT_CLASS_SHADER_HIT_SWEEP: u32 = 0x011d_c6b4;
const EFFECT_CLASS_MAGIC_SHADER: u32 = 0x011d_c804;
const EFFECT_CLASS_NAME_SWEEP: u32 = 0x011d_c724;
const EFFECT_CLASS_TEMP_EFFECT_SWEEP: u32 = 0x011d_6b04;
/// `__RTDynamicCast` and the type descriptors of the process array's objects and the targets.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const OBJECT_TYPE_SOURCE: u32 = 0x0118_4920;
const TYPE_PROJECTILE: u32 = 0x0118_9dbc;
const TYPE_KILL_TARGET_LIGHT: u32 = 0x011a_0e88;
const TYPE_KILL_TARGET_HEAVY: u32 = 0x011a_28e0;
/// The save-game stream (a global pointer), its append and its position.
const SAVE_STREAM: u32 = 0x011d_e45c;
const STREAM_WRITE: u32 = 0x0085_79b0;
const STREAM_POSITION: u32 = 0x0082_5c00;
/// The per-frame clock the save writes, and `MobileObject::IsinDialogue`.
const SYSTEM_TIME_CLOCK: u32 = 0x011e_0e2c;
const IS_IN_DIALOGUE: u32 = 0x0093_36c0;
/// `operator new`.
const OPERATOR_NEW: u32 = 0x0040_1000;

/// The extra data list of a reference (embedded at +0x44; `005d43c0` in place, as the common
/// ignore list expects).
fn extra_list(_e: &mut Engine, object: u32) -> u32 {
    object.wrapping_add(EXTRA_LIST)
}

/// The player pointer the game keeps in a global.
fn player(e: &Engine) -> u32 {
    e.global(PLAYER)
}

/// Visits every non-null effect of the `NiPointer` list at `list` of class `effect_type`, in
/// order (the walk begins with the list's own emptiness test, as the game's loops do).
fn for_each_effect_of_type(
    e: &mut Engine,
    list: u32,
    effect_type: u32,
    mut visit: impl FnMut(&mut Engine, u32),
) {
    if e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        return;
    }
    let mut node = list;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if effect != 0
            && e.call(EFFECT_IS_OF_TYPE, &args![effect_type, effect])
                .bool()
        {
            visit(e, effect);
        }
        node = node_next(e, node);
    }
}

/// The worldspace of an effect (`PathingLocation::GetWorldspace`).
fn effect_worldspace(e: &mut Engine, effect: u32) -> u32 {
    e.call(EFFECT_WORLDSPACE, &args![effect]).u32()
}

// Typed from 009746c0
/// `ProcessLists::UpdateTempEffects`: without the byte setting at `011f127c`, the per-frame
/// temporary effect update runs. With it, the effects of the two temporary effect lists are
/// copied to a stack scrap array (`effect`, `delta`, "in the first list", "expired" at +8/+9),
/// the task manager runs `fn_00974960` over them, and the expired effects go to the garbage
/// collector and are removed from their list.
pub fn fn_009746c0(e: &mut Engine, this: Ptr, delta: f32) {
    let setting = e.call(SETTING_VALUE, &args![0x011f_127cu32]).u32();
    if e.mem.u8(setting) == 0 {
        typed_call!(FAMILY, 0x0097_4420, update_temp_effects(e, this, delta));
        return;
    }
    let first_list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    let second_list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let first_count = typed_call!(FAMILY, 0x0097_8990, fn_00978990(e, Ptr::new(first_list)));
    let second_count = typed_call!(FAMILY, 0x0097_8990, fn_00978990(e, Ptr::new(second_list)));
    if first_count.wrapping_add(second_count) == 0 {
        return;
    }
    e.with_stack(0x14, |e, array| {
        typed_call!(FAMILY, 0x0097_8c50, fn_00978c50(e, Ptr::new(array.addr())));
        for (list, in_first) in [(first_list, 1u8), (second_list, 0u8)] {
            let mut node = list;
            while node != 0 {
                let effect = effect_of_node(e, node);
                if effect != 0 {
                    let slot =
                        typed_call!(FAMILY, 0x0097_8bc0, fn_00978bc0(e, Ptr::new(array.addr())));
                    let record = e.call(0x006a_1440, &args![array.addr(), slot]).u32();
                    e.mem.set_u32(record, effect);
                    let record = e.call(0x006a_1440, &args![array.addr(), slot]).u32();
                    e.mem.set_u32(record.wrapping_add(4), delta.to_bits());
                    let record = e.call(0x006a_1440, &args![array.addr(), slot]).u32();
                    e.mem.set_u8(record.wrapping_add(8), in_first);
                    let record = e.call(0x006a_1440, &args![array.addr(), slot]).u32();
                    e.mem.set_u8(record.wrapping_add(9), 0);
                }
                node = node_next(e, node);
            }
        }
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr())) != 0 {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr()));
            e.with_stack(0x20, |e, task| {
                e.call(
                    TASK_BUILD,
                    &args![task.addr(), 0x0097_4960u32, array.addr(), count],
                );
                let manager: u32 = e.global(TASK_MANAGER);
                e.call(TASK_RUN, &args![manager, task.addr()]);
            });
            let mut position = 0u32;
            while position
                < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr()))
            {
                let record = e.call(0x006a_7af0, &args![array.addr(), position]).u32();
                if e.mem.u8(record.wrapping_add(9)) != 0 {
                    let effect = e.mem.u32(record);
                    e.call(GARBAGE_COLLECTOR_ADD, &args![effect]);
                    let list = if e.mem.u8(record.wrapping_add(8)) != 0 {
                        first_list
                    } else {
                        second_list
                    };
                    remove_effect_from_list(e, list, effect);
                }
                position = position.wrapping_add(1);
            }
        }
        typed_call!(FAMILY, 0x0097_8cf0, fn_00978cf0(e, Ptr::new(array.addr())));
    });
}

// Typed from 00974960
/// The task `fn_009746c0` hands to the task manager for the record at `index` of `array`
/// (`006a7af0`): updates the record's effect with the time stored in it (slot 0x94) and marks the
/// record expired (byte at +9) when the update returns false.
pub fn fn_00974960(e: &mut Engine, array: u32, index: u32) {
    let record = e.call(0x006a_7af0, &args![array, index]).u32();
    let delta = f32::from_bits(e.mem.u32(record.wrapping_add(4)));
    let effect = e.mem.u32(record);
    if !e.vcall(effect, 0x94, &args![delta]).bool() {
        e.mem.set_u8(record.wrapping_add(9), 1);
    }
}

// Typed from 009749b0
/// For every effect of the `MagicEffectList` (+0x60) of class `011dc6b4` whose worldspace is
/// `worldspace`: calls its slot 0xc8 and sets its byte at +0x24 (`00461310`).
pub fn fn_009749b0(e: &mut Engine, this: Ptr, worldspace: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_SHADER_HIT_SWEEP, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            e.vcall(effect, 0xc8, &[]);
            e.call(EFFECT_SET_FLAG_0X24, &args![effect, 1u32]);
        }
    });
}

// Typed from 00974a50
/// `ProcessLists::FinishMagicShaderHitEffect` (Xbox PDB): for every effect of the
/// `MagicEffectList` of class `011dc804` in `worldspace` whose `00671d10` is `shader`, sets the
/// byte at +0x24 (`00461310`).
pub fn processlists_finish_magic_shader_hit_effect(
    e: &mut Engine,
    this: Ptr,
    worldspace: u32,
    shader: u32,
) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace
            && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader
        {
            e.call(EFFECT_SET_FLAG_0X24, &args![effect, 1u32]);
        }
    });
}

// Typed from 00974af0
/// Like `FinishMagicShaderHitEffect` without the worldspace test: sets the byte at +0x24 of every
/// `MagicEffectList` effect of class `011dc804` whose `00671d10` is `shader`.
pub fn fn_00974af0(e: &mut Engine, this: Ptr, shader: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader {
            e.call(EFFECT_SET_FLAG_0X24, &args![effect, 1u32]);
        }
    });
}

// Typed from 00974b80
/// Sets the byte at +0x24 of every `MagicEffectList` effect of class `011dc724` in `worldspace`
/// for which `00408b20(effect->0055b980(), name)` is zero (the effect's field at +0x2c against
/// `name`).
pub fn fn_00974b80(e: &mut Engine, this: Ptr, worldspace: u32, name: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_NAME_SWEEP, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            let effect_name = e.call(0x0055_b980, &args![effect]).u32();
            if e.call(0x0040_8b20, &args![effect_name, name]).u32() == 0 {
                e.call(EFFECT_SET_FLAG_0X24, &args![effect, 1u32]);
            }
        }
    });
}

// Typed from 00974c30
/// Sets the byte at +0x28 (`00929260`) of every effect of the `GlobalTempEffectList` (+0x58) of
/// class `011d6b04`.
pub fn fn_00974c30(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_TEMP_EFFECT_SWEEP, |e, effect| {
        e.call(EFFECT_SET_FLAG_0X28, &args![effect, 1u32]);
    });
}

// Typed from 00974cb0
/// The effect of the `MagicEffectList` of class `011dc804` in `worldspace` with the smallest value
/// at +0x10 (`00621b00`, a `float`, starting from `FLT_MAX`) among those whose byte at +0x28 is
/// clear; null when none.
pub fn fn_00974cb0(e: &mut Engine, this: Ptr, worldspace: u32) -> u32 {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let mut best = 0u32;
    let mut best_value: f32 = e.global(LARGEST_FLOAT);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            let value = e.call(0x0062_1b00, &args![effect]).f32();
            if value < best_value
                && typed_call!(
                    FAMILY,
                    0x0097_4d90,
                    movement::byte_at_28(e, Ptr::new(effect))
                ) == 0
            {
                best = effect;
                best_value = e.call(0x0062_1b00, &args![effect]).f32();
            }
        }
    });
    best
}

// Typed from 00974db0
/// `ProcessLists::FindAndCleanupWeaponShaderHitEffect` (Xbox PDB): among the `MagicEffectList`
/// effects of class `011dc804` in `worldspace` whose byte at +0x28 is set and for which
/// `00543c30` is false, keeps the first one whose `00671d10` is `shader` and returns it; every
/// other such effect gets its byte at +0x24 set (`00461310`).
pub fn processlists_find_and_cleanup_weapon_shader_hit_effect(
    e: &mut Engine,
    this: Ptr,
    worldspace: u32,
    shader: u32,
) -> u32 {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let mut found = 0u32;
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace
            && typed_call!(
                FAMILY,
                0x0097_4d90,
                movement::byte_at_28(e, Ptr::new(effect))
            ) != 0
            && !e.call(0x0054_3c30, &args![effect]).bool()
        {
            if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader
                && found == 0
            {
                found = effect;
            } else {
                e.call(EFFECT_SET_FLAG_0X24, &args![effect, 1u32]);
            }
        }
    });
    found
}

// Typed from 00974e90
/// Among the `MagicEffectList` effects whose slot 0x9c answers 6 and that have an owner
/// (`009611e0`), takes the one with the smallest value at +0x10 (`00621b00`, a `float`, starting
/// from `FLT_MAX`) whose owner's `0059bb30` object answers `kind` in its slot 4 and for which
/// `007043c0(test)` holds. That effect gets slot 0xc4 and `008216c0`; true is returned; false
/// when the list is empty or nothing qualifies.
pub fn fn_00974e90(e: &mut Engine, this: Ptr, kind: u32, test: u32) -> bool {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    if e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        return false;
    }
    let mut best = 0u32;
    let mut best_value: f32 = e.global(LARGEST_FLOAT);
    let mut node = list;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if effect != 0 && e.vcall(effect, 0x9c, &[]).i32() == 6 {
            let owner = typed_call!(
                FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, Ptr::new(effect))
            );
            if owner != 0 && e.call(0x0062_1b00, &args![effect]).f32() < best_value {
                let texture = e.call(0x0059_bb30, &args![owner]).u32();
                if texture != 0 {
                    let texture = e.call(0x0059_bb30, &args![owner]).u32();
                    if e.vcall(texture, 4, &[]).u32() == kind
                        && e.call(0x0070_43c0, &args![test]).bool()
                    {
                        best = effect;
                        best_value = e.call(0x0062_1b00, &args![effect]).f32();
                    }
                }
            }
        }
        node = node_next(e, node);
    }
    if best == 0 {
        return false;
    }
    e.vcall(best, 0xc4, &[]);
    e.call(0x0082_16c0, &args![best]);
    true
}

// --- 00974fc0 .. 00975c50: projectiles, crimes, save and load --------------------------------

/// `BGSSaveGameBuffer` calls: `SaveData(buffer, address, size, 0)`, `StartVariableSizedValue`
/// and `SaveVariableSizedValue_ov2(buffer, count, start)`; `BGSLoadGameBuffer`'s load of bytes
/// and of a variable sized value.
const BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
const BUFFER_START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const BUFFER_SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
const BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const BUFFER_LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// Crime save, load, constructor and the load's second pass.
const CRIME_SAVE_GAME: u32 = 0x009e_bfe0;
const CRIME_LOAD_GAME: u32 = 0x009e_c1a0;
const CRIME_CONSTRUCT: u32 = 0x009e_b420;
const CRIME_LOAD_FIXUP: u32 = 0x009e_c400;
/// `TES::IsCellLoaded(cell, flag)` and `TESObjectCELL::AddReference(cell, reference, flag)`.
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
/// The cell an actor stands in (`008d6f30`).
const ACTOR_CELL: u32 = 0x008d_6f30;

// Typed from 00974fc0
/// `ProcessLists::StopAllActorsInDialog` (Xbox PDB): for every actor of level 0 that is in
/// dialogue (`MobileObject::IsinDialogue`) and whose slot 0x2c8 is not the player, calls its slot
/// 0x288.
pub fn processlists_stop_all_actors_in_dialog(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) && e.call(IS_IN_DIALOGUE, &args![object]).bool() {
            let partner = e.vcall(object, 0x2c8, &[]).u32();
            if partner != player(e) {
                e.vcall(object, 0x288, &[]);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00975080
/// Walks the list at +0x70 (`ProjectilePostProcessList`) and removes every entry that is a
/// projectile (`__RTDynamicCast` to `01189dbc`) whose `009bec50(0.0)` answers true.
pub fn fn_00975080(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(PROJECTILE_POST_PROCESS_LIST);
    if list_is_empty(e, list) {
        return;
    }
    let mut previous = list;
    let mut node = list;
    while node != 0 && !list_is_empty(e, node) {
        let item = node_value(e, node);
        let mut remove = false;
        let projectile = cast_object(e, item, TYPE_PROJECTILE);
        if projectile != 0 {
            remove = e.call(0x009b_ec50, &args![projectile, 0.0f32]).bool();
        }
        if remove {
            list_remove_value(e, list, item);
            if node != previous {
                node = node_next(e, previous);
            }
        } else {
            previous = node;
            node = node_next(e, node);
        }
    }
}

/// `__RTDynamicCast(object, 0, OBJECT_TYPE_SOURCE, target, 0)`.
fn cast_object(e: &mut Engine, object: u32, target: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![object, 0u32, OBJECT_TYPE_SOURCE, target, 0u32],
    )
    .u32()
}

// Typed from 00975160
/// `ProcessLists::KillAllProjectiles` (Xbox PDB): for every object of level 0, slot 0xc4(1) on a
/// `011a0e88` or else `011a28e0` object; for a projectile (`01189dbc`) whose `004181e0` is null,
/// or whose `004181e0` answers neither `00975300` nor `005de080`, `009bc8f0`. Then slot 0xc4(1)
/// on every `011a28e0` object of level 1.
pub fn processlists_kill_all_projectiles(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let first = cast_object(e, object, TYPE_KILL_TARGET_LIGHT);
        if first != 0 {
            e.vcall(first, 0xc4, &args![1u32]);
        } else {
            let second = cast_object(e, object, TYPE_KILL_TARGET_HEAVY);
            if second != 0 {
                e.vcall(second, 0xc4, &args![1u32]);
            } else {
                let projectile = cast_object(e, object, TYPE_PROJECTILE);
                if projectile != 0 {
                    let mut kill = true;
                    if e.call(0x0041_81e0, &args![projectile]).u32() != 0 {
                        let inner = e.call(0x0041_81e0, &args![projectile]).u32();
                        if typed_call!(FAMILY, 0x0097_5300, fn_00975300(e, inner)) {
                            kill = false;
                        } else {
                            let inner = e.call(0x0041_81e0, &args![projectile]).u32();
                            if e.call(0x005d_e080, &args![inner]).bool() {
                                kill = false;
                            }
                        }
                    }
                    if kill {
                        e.call(0x009b_c8f0, &args![projectile]);
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    let mut index = level_start(e, this, 1);
    while index < level_end(e, this, 1) {
        let object = object_at(e, this, index);
        let target = cast_object(e, object, TYPE_KILL_TARGET_HEAVY);
        if target != 0 {
            e.vcall(target, 0xc4, &args![1u32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00975300
/// `004fd420(this, 4)`: the test `KillAllProjectiles` applies to a projectile's `004181e0`
/// object.
pub fn fn_00975300(e: &mut Engine, this: u32) -> bool {
    e.call(0x004f_d420, &args![this, 4u32]).bool()
}

// Typed from 00975320
/// For each of the five lists of `GlobalCrimeListArray` (+0x44): every entry whose `0084e3a0` or
/// `0044ddc0` is `reference` is removed (the first node is popped, `0063f7b0`) and destroyed
/// (`008f25e0(entry, 1)`); for any other entry, when `reference` is an actor (slot 0x100),
/// `009eba00(entry, reference)`.
pub fn fn_00975320(e: &mut Engine, this: Ptr, reference: u32) {
    for i in 0..5u32 {
        let list: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        let mut node = list;
        let mut previous = 0u32;
        while node != 0 && !list_is_empty(e, node) {
            let item = node_value(e, node);
            let mut removed = false;
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == reference
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == reference
            {
                if previous != 0 {
                    list_remove_value(e, previous, item);
                    node = node_next(e, previous);
                } else {
                    e.call(LIST_POP_FRONT, &args![node]);
                }
                if item != 0 {
                    e.call(CRIME_DESTRUCT, &args![item, 1u32]);
                }
                removed = true;
            } else if is_actor(e, reference) {
                e.call(0x009e_ba00, &args![item, reference]);
            }
            if !removed {
                previous = node;
                node = node_next(e, node);
            }
        }
    }
}

// Typed from 00975450
/// Size in bytes of the crime lists in a save: 4, plus 2 per list and the `009ebb80` size of each
/// entry (16-bit arithmetic).
pub fn fn_00975450(e: &mut Engine, this: Ptr) -> u16 {
    let mut size: u16 = 4;
    for i in 0..5u32 {
        let list: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        size = size.wrapping_add(2);
        let mut node = list;
        while node != 0 && !list_is_empty(e, node) {
            let item = node_value(e, node);
            size = size.wrapping_add(e.call(0x009e_bb80, &args![item]).u16());
            node = node_next(e, node);
        }
    }
    size
}

// Typed from 009754f0
/// `ProcessLists::SaveGame` (Xbox PDB): writes the system time clock (4 bytes), then for each of
/// the five crime lists a 16-bit entry count (written first as 0 and patched at the end) and each
/// entry through `009ebca0`.
pub fn processlists_save_game(e: &mut Engine, this: Ptr) {
    let stream: u32 = e.global(SAVE_STREAM);
    e.call(STREAM_WRITE, &args![stream, SYSTEM_TIME_CLOCK, 4u32]);
    e.with_stack(4, |e, count_slot| {
        for i in 0..5u32 {
            let mut count: u16 = 0;
            e.mem.set_u16(count_slot.addr(), count);
            let position = e.call(STREAM_POSITION, &args![stream]).u32();
            e.call(STREAM_WRITE, &args![stream, count_slot.addr(), 2u32]);
            let mut node: u32 = e.mem.u32(
                this.addr()
                    .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                    .wrapping_add(4 * i),
            );
            while node != 0 && !list_is_empty(e, node) {
                let item = node_value(e, node);
                e.call(0x009e_bca0, &args![item]);
                count = count.wrapping_add(1);
                node = node_next(e, node);
            }
            e.mem.set_u16(position, count);
        }
    });
}

/// Calls `visit(effect)` for every effect of the `GlobalTempEffectList` (+0x58), then of the
/// `MagicEffectList` (+0x60): each walk stops at the list's first empty node.
fn for_each_saved_effect_list(e: &mut Engine, this: Ptr, mut visit: impl FnMut(&mut Engine, u32)) {
    for offset in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        let mut node = this.addr().wrapping_add(offset);
        while node != 0 && !e.call(NI_POINTER_LIST_IS_EMPTY, &args![node]).bool() {
            let effect = effect_of_node(e, node);
            visit(e, effect);
            node = node_next(e, node);
        }
    }
}

// Typed from 009755b0
/// Size in bytes of the temporary effects in a save: 2, plus, for each effect of the two lists
/// whose slot 0xa0 answers true, 1 plus its slot 0xa4 (a 16-bit size).
pub fn fn_009755b0(e: &mut Engine, this: Ptr) -> u32 {
    let mut size = 2u32;
    for_each_saved_effect_list(e, this, |e, effect| {
        if e.vcall(effect, 0xa0, &[]).bool() {
            size = size.wrapping_add(1);
            let own = u32::from(e.vcall(effect, 0xa4, &[]).u16());
            size = size.wrapping_add(own);
        }
    });
    size
}

// Typed from 009756c0
/// `ProcessLists::SaveTempEffectsList` (Xbox PDB): writes a 16-bit count (patched at the end)
/// and, for every effect of the two lists whose slot 0xa0 answers true, its kind (slot 0x9c, one
/// byte) followed by its own data (slot 0xac).
pub fn processlists_save_temp_effects_list(e: &mut Engine, this: Ptr) {
    let stream: u32 = e.global(SAVE_STREAM);
    e.with_stack(4, |e, slot| {
        let mut count: u16 = 0;
        e.mem.set_u16(slot.addr(), count);
        let position = e.call(STREAM_POSITION, &args![stream]).u32();
        e.call(STREAM_WRITE, &args![stream, slot.addr(), 2u32]);
        for_each_saved_effect_list(e, this, |e, effect| {
            if e.vcall(effect, 0xa0, &[]).bool() {
                let kind = e.vcall(effect, 0x9c, &[]).u8();
                e.mem.set_u8(slot.addr().wrapping_add(2), kind);
                e.call(
                    STREAM_WRITE,
                    &args![stream, slot.addr().wrapping_add(2), 1u32],
                );
                e.vcall(effect, 0xac, &[]);
                count = count.wrapping_add(1);
            }
        });
        e.mem.set_u16(position, count);
    });
}

// Typed from 00975840
/// `ProcessLists::SaveGame_ov2` (Xbox PDB): writes into `buffer` the four words at +0x154,
/// +0x158, +0x103b4 and +0x103b8 (4 bytes each), then for each of the five crime lists a variable
/// sized value holding the entries (`Crime::SaveGame`) and their count; null entries are
/// skipped.
pub fn processlists_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    for offset in [0x154u32, 0x158, 0x103b4, 0x103b8] {
        e.call(
            BUFFER_SAVE_DATA,
            &args![buffer, this.addr().wrapping_add(offset), 4u32, 0u32],
        );
    }
    for i in 0..5u32 {
        let mut count = 0u32;
        let start = e
            .call(BUFFER_START_VARIABLE_SIZED_VALUE, &args![buffer])
            .u32();
        let mut node: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        while node != 0 {
            let crime = node_value(e, node);
            if crime != 0 {
                e.call(CRIME_SAVE_GAME, &args![crime, buffer]);
                count = count.wrapping_add(1);
            }
            node = node_next(e, node);
        }
        e.call(
            BUFFER_SAVE_VARIABLE_SIZED_VALUE,
            &args![buffer, count, start],
        );
    }
}

// Typed from 00975930
/// `ProcessLists::LoadGame` (Xbox PDB): reads +0x154 (and +0x158 when the buffer's slot 0 answers
/// 0x12 or more), +0x103b4 and +0x103b8 (4 bytes each); then for each of the five crime lists
/// reads the variable sized value (the count), clears the list (or creates it when there is
/// none) and pushes that many crimes, each constructed and loaded from the buffer.
pub fn processlists_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(
        BUFFER_LOAD_DATA,
        &args![buffer, this.addr().wrapping_add(0x154), 4u32],
    );
    if e.vcall(buffer, 0, &[]).u8() >= 0x12 {
        e.call(
            BUFFER_LOAD_DATA,
            &args![buffer, this.addr().wrapping_add(0x158), 4u32],
        );
    }
    e.call(
        BUFFER_LOAD_DATA,
        &args![buffer, this.addr().wrapping_add(0x103b4), 4u32],
    );
    e.call(
        BUFFER_LOAD_DATA,
        &args![buffer, this.addr().wrapping_add(0x103b8), 4u32],
    );
    for i in 0..5u32 {
        let count = e
            .call(BUFFER_LOAD_VARIABLE_SIZED_VALUE, &args![buffer])
            .u32();
        if count == 0 {
            continue;
        }
        let slot = this
            .addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * i);
        if e.mem.u32(slot) == 0 {
            let list = new_list(e);
            e.mem.set_u32(slot, list);
        } else {
            let list = e.mem.u32(slot);
            e.call(LIST_CLEAR, &args![list]);
        }
        for _ in 0..count {
            let memory = e.call(OPERATOR_NEW, &args![0x3cu32]).u32();
            let crime = if memory == 0 {
                0
            } else {
                e.call(CRIME_CONSTRUCT, &args![memory]).u32()
            };
            e.call(CRIME_LOAD_GAME, &args![crime, buffer]);
            let list = e.mem.u32(slot);
            list_push_value(e, list, crime);
        }
    }
}

// Typed from 00975af0
/// Second pass of the load: calls `009ec400(crime, buffer)` on every non-null crime of the five
/// crime lists, then `fn_0096e310`.
pub fn fn_00975af0(e: &mut Engine, this: Ptr, buffer: u32) {
    for i in 0..5u32 {
        let mut node: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        while node != 0 {
            let crime = node_value(e, node);
            if crime != 0 {
                e.call(CRIME_LOAD_FIXUP, &args![crime, buffer]);
            }
            node = node_next(e, node);
        }
    }
    typed_call!(FAMILY, 0x0096_e310, rebuild_alive_actors(e, this));
}

// Typed from 00975b60
/// Clears the crime state: zeroes +0x154, +0x158 and +0x103b8, and for each of the five crime
/// lists destroys every entry (`008f25e0(crime, 1)`, popping the first node each time), deletes
/// the list itself and clears its pointer. It takes one stack word it never reads.
pub fn fn_00975b60(e: &mut Engine, this: Ptr, _unused_0: u32) {
    e.mem.set_f32(this.addr().wrapping_add(0x154), 0.0);
    e.mem.set_f32(this.addr().wrapping_add(0x158), 0.0);
    e.mem.set_u32(this.addr().wrapping_add(0x103b8), 0);
    for i in 0..5u32 {
        let slot = this
            .addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * i);
        let list = e.mem.u32(slot);
        while list != 0 && node_value(e, list) != 0 {
            let crime = node_value(e, list);
            if crime != 0 {
                e.call(CRIME_DESTRUCT, &args![crime, 1u32]);
            }
            e.call(LIST_POP_FRONT, &args![list]);
        }
        list_delete(e, list);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00975c50
/// Shuts the temporary effects down: every effect of the `GlobalTempEffectList` (+0x58) gets slot
/// 0x90 and its node is removed from the head; the `MagicEffectList` (+0x60) is emptied the same
/// way without the slot call; then `fn_00975cf0`, `004ee7d0`, `0049fef0` and `004a42a0` run. It
/// takes one stack word it never reads.
pub fn fn_00975c50(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    while !e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        let effect = effect_of_node(e, list);
        if effect != 0 {
            e.vcall(effect, 0x90, &[]);
        }
        e.call(NI_POINTER_LIST_REMOVE_HEAD, &args![list]);
    }
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    while !e.call(NI_POINTER_LIST_IS_EMPTY, &args![list]).bool() {
        e.call(NI_POINTER_LIST_REMOVE_HEAD, &args![list]);
    }
    typed_call!(FAMILY, 0x0097_5cf0, fn_00975cf0(e));
    e.call(0x004e_e7d0, &[]);
    e.call(0x0049_fef0, &[]);
    e.call(0x004a_42a0, &[]);
}

// Typed from 00975cf0
/// Runs `004ee920` on the object at `011d6a30` and clears the word at `011d6a20`.
pub fn fn_00975cf0(e: &mut Engine) {
    e.call(0x004e_e920, &args![0x011d_6a30u32]);
    e.set_global(0x011d_6a20, 0u32);
}

// --- 00975d10 .. 009764a0: resting, flushing, close-to-player --------------------------------

// Typed from 00975d10
/// `ProcessLists::Update3DAfterResting` (Xbox PDB): unless the byte at `011d8909` is set, walks
/// the whole process array. For each actor: when it has a 3D node (slot 0x1d0) but its cell
/// (`008d6f30`) is missing or not loaded (`004511e0(cell, 0)`), slot 0x1cc(0, 0) is called and
/// nothing else. Otherwise, when it still has no 3D node and neither `00445750(actor)` (on the
/// object at `011c3b3c`), `00440da0` nor `00440d80` hold, and its cell is loaded
/// (`004511e0(cell, 1)`), the actor is added to its cell (`00548230(cell, actor, 0)`) and the walk
/// restarts at index 1. Afterwards the furniture list is rebuilt (`00459870(TES)`) and the actors
/// are placed in beds and chairs.
pub fn processlists_update_3d_after_resting(e: &mut Engine, this: Ptr) {
    if e.global::<u8>(0x011d_8909) != 0 {
        return;
    }
    let array = array_at(this).addr();
    let tes: u32 = e.global(TES);
    let mut index = 0u32;
    while index < e.call(0x0055_b980, &args![array]).u32() {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            let actor = object;
            if e.vcall(actor, SLOT_GET_NODE, &[]).u32() != 0 {
                let cell = e.call(ACTOR_CELL, &args![actor]).u32();
                if cell == 0 || !e.call(TES_IS_CELL_LOADED, &args![tes, cell, 0u32]).bool() {
                    e.vcall(actor, 0x1cc, &args![0u32, 0u32]);
                    index = index.wrapping_add(1);
                    continue;
                }
            }
            let navigator: u32 = e.global(0x011c_3b3c);
            if e.vcall(actor, SLOT_GET_NODE, &[]).u32() == 0
                && !e.call(0x0044_5750, &args![navigator, actor]).bool()
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && e.call(ACTOR_CELL, &args![actor]).u32() != 0
            {
                let cell = e.call(ACTOR_CELL, &args![actor]).u32();
                if e.call(TES_IS_CELL_LOADED, &args![tes, cell, 1u32]).bool() {
                    let cell = e.call(ACTOR_CELL, &args![actor]).u32();
                    e.call(CELL_ADD_REFERENCE, &args![cell, actor, 0u32]);
                    index = 0;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    e.call(0x0045_9870, &args![tes]);
    typed_call!(FAMILY, 0x0097_2d30, place_actors_in_beds_or_chairs(e, this));
}

// Typed from 00975ea0
/// For every actor of process level 3 and then of level 2 whose slot 0x22c(0) is false, calls
/// slot 0x208(1).
pub fn fn_00975ea0(e: &mut Engine, this: Ptr) {
    for level in [3u32, 2] {
        let mut index = level_start(e, this, level);
        while index < level_end(e, this, level) {
            let object = object_at(e, this, index);
            if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_22C, &args![0u32]).bool()
            {
                e.vcall(object, 0x208, &args![1u32]);
            }
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00975f90
/// For every actor of level 0 whose slot 0x22c(0) is false, runs `00483710`.
pub fn fn_00975f90(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_22C, &args![0u32]).bool() {
            e.call(0x0048_3710, &args![object]);
        }
        index = index.wrapping_add(1);
    }
}

/// Destroys `object` (scalar deleting destructor, slot 0x10) inside the process lists lock, as
/// `FlushNonPersistentActors` does for each actor it drops.
fn destroy_under_lock(e: &mut Engine, object: u32) {
    lock_enter(e, GAME_LOCK);
    if object != 0 {
        e.vcall(object, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
    }
    lock_leave(e, GAME_LOCK);
}

// Typed from 00976030
/// `ProcessLists::FlushNonPersistentActors` (Xbox PDB): `mode` 0, 1 or 2. Goes through the
/// level-0 actors for which `00565450` is false. In mode 2 each one is destroyed under the lock
/// and the walk restarts at index 1. In the other modes the actor goes to a list of the near ones
/// (distance from the player, `005723b0`, at most 3000.0) or to a list of the far ones. Mode 0
/// then destroys the actors of the far list; mode 1 walks the far list (or, when it is empty, the
/// near list): for each actor whose slot 0x21c is true (and only while walking the far list), it
/// drops from the near list the actors whose models (`005715d0`) match according to `00404dc0`
/// is zero, destroying them, and finally destroys the actor itself. Both lists are cleared at
/// the end; the far list is deleted (the near one is not, as in the game).
pub fn processlists_flush_non_persistent_actors(e: &mut Engine, this: Ptr, mode: u32) {
    let near_list = new_list(e);
    let far_list = new_list(e);
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let actor = if object != 0 && is_actor(e, object) {
            object
        } else {
            0
        };
        if actor != 0 && !e.call(0x0056_5450, &args![actor]).bool() {
            if mode == 2 {
                destroy_under_lock(e, actor);
                index = 0;
            } else {
                let player = player(e);
                let distance = e
                    .call(DISTANCE_FROM_REFERENCE, &args![actor, player, 0u32, 0u32])
                    .f64();
                let limit: f64 = e.global(0x0102_ed48);
                if distance.is_nan() || distance <= limit {
                    list_push_value(e, near_list, actor);
                } else {
                    list_push_value(e, far_list, actor);
                }
            }
        }
        index = index.wrapping_add(1);
    }
    if mode == 1 {
        let near_only = list_is_empty(e, far_list);
        let current = if near_only { near_list } else { far_list };
        while current != 0 && node_value(e, current) != 0 {
            let actor = node_value(e, current);
            if e.vcall(actor, 0x21c, &[]).bool() && !near_only {
                let mut inner = near_list;
                while inner != 0 && node_value(e, inner) != 0 {
                    let other = node_value(e, inner);
                    let model_actor = e.call(0x0057_15d0, &args![actor]).u32();
                    let model_other = e.call(0x0057_15d0, &args![other]).u32();
                    if e.call(0x0040_4dc0, &args![model_other, model_actor]).u32() == 0 {
                        list_remove_value(e, near_list, other);
                        list_remove_value(e, inner, other);
                        inner = near_list;
                        destroy_under_lock(e, other);
                    } else {
                        inner = node_next(e, inner);
                    }
                }
            }
            e.call(LIST_POP_FRONT, &args![current]);
            destroy_under_lock(e, actor);
        }
    } else if mode == 0 {
        while far_list != 0 && node_value(e, far_list) != 0 {
            let actor = node_value(e, far_list);
            e.call(LIST_POP_FRONT, &args![far_list]);
            destroy_under_lock(e, actor);
        }
    }
    e.call(LIST_CLEAR, &args![far_list]);
    list_delete(e, far_list);
    e.call(LIST_CLEAR, &args![near_list]);
}

// Typed from 009764a0
/// Whether some level-0 actor other than the player (with slot 0x22c(0) false and `00440da0`
/// false), replaced by its process's saved acquire object (slot 0x52c of the process) when it has
/// one, is within the distance setting (`011d0bb4`, or `011d04b4` when `flag` is set) of the
/// player and is in combat with the player (`008bc700`) or would attack them (`008b06d0`).
pub fn fn_009764a0(e: &mut Engine, this: Ptr, flag: u8) -> bool {
    let setting = if flag != 0 {
        0x011d_04b4u32
    } else {
        0x011d_0bb4
    };
    let address = e.call(SETTING_ADDRESS, &args![setting]).u32();
    let limit = e.mem.f32(address);
    let mut found = false;
    let mut index = 0u32;
    while !found && index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let mut actor = if object != 0 && is_actor(e, object) {
            object
        } else {
            0
        };
        let player = player(e);
        if actor != 0
            && actor != player
            && !e.vcall(actor, SLOT_22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        {
            if process_of(e, actor) != 0 {
                let process = process_of(e, actor);
                if e.vcall(process, 0x52c, &[]).u32() != 0 {
                    let process = process_of(e, actor);
                    actor = e.vcall(process, 0x52c, &[]).u32();
                }
            }
            let distance = e
                .call(DISTANCE_FROM_REFERENCE, &args![player, actor, 0u32, 0u32])
                .f32();
            if distance <= limit {
                e.vcall(actor, 0x344, &args![player, 0u32]);
                if e.call(0x008b_c700, &args![actor, player]).bool() {
                    found = true;
                } else {
                    let attack = e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), 0);
                        e.call(0x008b_06d0, &args![actor, player, 0u32, slot.addr(), 0u32])
                            .bool()
                    });
                    if attack {
                        found = true;
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// --- 00977540 .. 00978740: radiation, greetings, per-frame update, muzzle flashes ------------

/// The player pointer, radiated sources and the iterator over them.
const RADIATION_SOURCES: u32 = 0x011c_95c8;

// Typed from 00977540
/// Runs `008c30a0` on every actor of levels 0 and 1 (level 1 from its head index) and then on the
/// player when there is one.
pub fn fn_00977540(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            e.call(0x008c_30a0, &args![object]);
        }
        index = index.wrapping_add(1);
    }
    let mut index = level_start(e, this, 1);
    while index < level_end(e, this, 1) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            e.call(0x008c_30a0, &args![object]);
        }
        index = index.wrapping_add(1);
    }
    let player = player(e);
    if player != 0 {
        e.call(0x008c_30a0, &args![player]);
    }
}

// Typed from 00977770
/// Does nothing (two stack words it never reads).
pub fn fn_00977770(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) {}

// Typed from 00977c70
/// The `float` at +0x43c of a process (returned in ST0).
pub fn fn_00977c70(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x43c))
}

// Typed from 00977c90
/// Stores a `float` into the process field at +0x440.
pub fn fn_00977c90(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0x440), x87_quiet(value));
}

// Typed from 009777a0
/// Per-frame update of the radiation the actors receive from the radiation sources. The sources
/// come from an iterator (`009c1a50` on the object at `011c95c8`, first element `004b9ba0`,
/// advanced by `006b7f20`) whose extra data (`005d43c0`) gives a radius (`00422320`) and an inner
/// radius (`00422450`). For every level-0 actor whose process's value at +0x43c (`00977c70`)
/// exceeds the setting `011d0db0`, the radiation it gets from the source (`00648e50(inner,
/// radius, distance)` times the actor's `008c4330` resistance) is, when it exceeds the setting
/// `011cd874` and the process's current level (`00904430`), either turned into an avoid pathing
/// area (`009042a0`), an avoid package (`008982c0`) or a move mode request (`008b39f0(0x200)`),
/// depending on the actor and process, and stored in the process (`00977c90`); the level is then
/// pushed back to the process (slot 0x768). The player gets the same treatment, and
/// `bPlayerInRadiationArea` (+0x15c) is set when any amount was positive. When the iterator has
/// just run out, the byte at `011f12d8` is cleared and every actor's and the player's level is
/// reset (slot 0x768 with 0.0).
pub fn fn_009777a0(e: &mut Engine, this: Ptr) {
    let mut finished = false;
    let mut maximum: f32 = 0.0;
    let source: u32 = e.global(RADIATION_SOURCES);
    let iterator = e.call(0x009c_1a50, &args![source]).u32();
    if iterator != 0 {
        e.with_stack(12, |e, frame| {
            let cursor_slot = frame.addr();
            let skipped_slot = frame.addr().wrapping_add(4);
            let reference_slot = frame.addr().wrapping_add(8);
            let first = e.call(0x004b_9ba0, &args![iterator]).u32();
            e.mem.set_u32(cursor_slot, first);
            if first != 0 {
                e.set_global(0x011f_12d8, 1u8);
            } else if e.global::<u8>(0x011f_12d8) != 0 {
                e.set_global(0x011f_12d8, 0u8);
                finished = true;
            }
            while e.mem.u32(cursor_slot) != 0 {
                e.mem.set_u32(skipped_slot, 0);
                e.mem.set_u32(reference_slot, 0);
                e.call(
                    0x006b_7f20,
                    &args![iterator, cursor_slot, skipped_slot, reference_slot],
                );
                let reference = e.mem.u32(reference_slot);
                let extra = if reference != 0 {
                    extra_list(e, reference)
                } else {
                    0
                };
                if extra == 0 {
                    continue;
                }
                let radius = e.call(0x0042_2320, &args![extra]).f32();
                let inner = e.call(0x0042_2450, &args![extra]).f32();
                let mut index = 0u32;
                while index < level_end(e, this, 0) {
                    let object = object_at(e, this, index);
                    index = index.wrapping_add(1);
                    if object == 0 || !is_actor(e, object) {
                        continue;
                    }
                    let actor = object;
                    let process = process_of(e, actor);
                    let exposure = fn_00977c70(e, Ptr::new(process));
                    let address = e.call(SETTING_ADDRESS, &args![0x011d_0db0u32]).u32();
                    let exposed = f64::from(e.mem.f32(address)) < f64::from(exposure);
                    if !exposed {
                        continue;
                    }
                    let distance = e
                        .call(
                            DISTANCE_FROM_REFERENCE,
                            &args![actor, reference, 0u32, 1u32],
                        )
                        .f32();
                    let amount = e.call(0x0064_8e50, &args![inner, radius, distance]).f32();
                    let resistance = e.call(0x008c_4330, &args![actor]).f32();
                    let amount = stored(f64::from(amount) * f64::from(resistance));
                    let address = e.call(SETTING_ADDRESS, &args![0x011c_d874u32]).u32();
                    if f64::from(e.mem.f32(address)) < f64::from(amount) {
                        let level = e.call(0x0090_4430, &args![process]).f32();
                        if level < amount {
                            if e.call(0x008b_cc80, &args![actor]).bool() {
                                if !e.vcall(process, 0x258, &args![reference]).bool() {
                                    let position = e.vcall(reference, 0x1f4, &[]).u32();
                                    let (x, y, z) = (
                                        e.mem.u32(position),
                                        e.mem.u32(position.wrapping_add(4)),
                                        e.mem.u32(position.wrapping_add(8)),
                                    );
                                    let float_max: u32 = e.global(LARGEST_FLOAT);
                                    e.call(
                                        0x0090_42a0,
                                        &args![
                                            process, actor, x, y, z, radius, float_max, amount,
                                            reference, 0u32
                                        ],
                                    );
                                } else if !e.call(0x008b_3bb0, &args![actor]).bool() {
                                    e.call(0x008b_39f0, &args![actor, 0x200u32]);
                                } else {
                                    e.call(0x0089_82c0, &args![actor, reference, 0.0f32]);
                                }
                            }
                            typed_call!(
                                FAMILY,
                                0x0097_7c90,
                                fn_00977c90(e, Ptr::new(process), amount)
                            );
                        }
                    }
                    let level = e.call(0x0090_4430, &args![process]).f32();
                    e.vcall(process, 0x768, &args![level]);
                }
                let player = player(e);
                let process = process_of(e, player);
                let distance = e
                    .call(
                        DISTANCE_FROM_REFERENCE,
                        &args![player, reference, 0u32, 1u32],
                    )
                    .f32();
                let mut amount = e.call(0x0064_8e50, &args![inner, radius, distance]).f32();
                if amount > 0.0 {
                    let resistance = e.call(0x008c_4330, &args![player]).f32();
                    amount = stored(f64::from(amount) * f64::from(resistance));
                }
                if player != 0
                    && amount > 0.0
                    && e.call(0x0090_4430, &args![process]).f32() < amount
                {
                    typed_call!(
                        FAMILY,
                        0x0097_7c90,
                        fn_00977c90(e, Ptr::new(process), amount)
                    );
                }
                if amount > maximum {
                    maximum = amount;
                }
                let level = e.call(0x0090_4430, &args![process]).f32();
                e.vcall(process, 0x768, &args![level]);
            }
        });
    }
    e.mem
        .set_u8(this.addr().wrapping_add(0x15c), u8::from(maximum > 0.0));
    if finished {
        let mut index = 0u32;
        while index < level_end(e, this, 0) {
            let object = object_at(e, this, index);
            index = index.wrapping_add(1);
            if object == 0 || !is_actor(e, object) {
                continue;
            }
            let process = process_of(e, object);
            if process != 0 {
                e.vcall(process, 0x768, &args![0.0f32]);
            }
        }
        let player = player(e);
        let process = process_of(e, player);
        if process != 0 {
            e.vcall(process, 0x768, &args![0.0f32]);
        }
    }
}

// Typed from 00977cb0
/// Picks an actor to greet the player for the situation `kind` (1 to 12; nothing happens for 0)
/// and makes it do so. Needs the greeting timer (+0x154) to be due or `force` to be set. For kind
/// 9 the speaker is the player's slot 0x42c actor; for the other kinds the first of the actors
/// close to the player (array at +0x88, searched in widening rings of 350, 550, 750 and 950 units
/// under the lock at +0x10300) that is awake, can speak, is not talking, has a detection level
/// above zero against the player, and so on; for kinds 5 and 7 the reference `owned` must be
/// owned by that actor and the +0x158 timer is reloaded from the setting `011d000c`. Then the
/// kind picks the topic (`0061a2d0`) the speaker starts to greet with (`008bc3d0`), cancelled for
/// kinds 1 to 3 while the player is in combat (`00493bb0`) and, for kind 3, when the speaker has
/// `00566950`; the +0x154 timer is reloaded from `011d0174`.
pub fn fn_00977cb0(e: &mut Engine, this: Ptr, kind: u32, owned: u32, force: u8) {
    if kind == 0 {
        return;
    }
    let timer = e.mem.f32(this.addr().wrapping_add(0x154));
    let due = timer <= 0.0 || force != 0;
    if !due {
        return;
    }
    let player = player(e);
    let mut topic = 0u32;
    let mut speaker = 0u32;
    let mut maximum: i32 = 0x15e;
    e.with_stack(4, |e, detected| {
        e.mem.set_u8(detected.addr(), 0);
        if kind == 9 {
            topic = 8;
            speaker = e.vcall(player, 0x42c, &[]).u32();
            if speaker != 0 {
                let rejected = e.vcall(speaker, 0x214, &[]).u32() == 9
                    || !e.call(0x0088_4480, &args![speaker]).bool()
                    || e.vcall(speaker, SLOT_22C, &args![0u32]).bool()
                    || e.call(0x0049_3bb0, &args![speaker]).bool()
                    || (e.call(0x008a_78f0, &args![speaker, 4u32]).bool()
                        && !e.call(0x0056_6950, &args![speaker]).bool())
                    || f64::from(maximum)
                        < e.call(DISTANCE_FROM_REFERENCE, &args![speaker, player, 0u32, 0u32])
                            .f64();
                if rejected {
                    speaker = 0;
                } else if e.call(0x008a_67f0, &args![speaker]).bool() {
                    let process = process_of(e, speaker);
                    if e.vcall(process, 0x30c, &[]).bool() {
                        let level = e.call(
                            0x008a_0d10,
                            &args![
                                speaker,
                                0u32,
                                player,
                                detected.addr(),
                                0u32,
                                0u32,
                                0u32,
                                0u32
                            ],
                        );
                        if level.i32() <= 0 {
                            speaker = 0;
                        }
                    }
                }
            }
        } else {
            lock_enter(e, this.addr().wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
            let mut i = 0i32;
            while i < e.mem.u32(this.addr().wrapping_add(0x150)) as i32 && speaker == 0 {
                let candidate = e.mem.u32(
                    this.addr()
                        .wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                        .wrapping_add(4 * i as u32),
                );
                let mut eligible = true;
                let forced = candidate != 0 && e.call(0x0056_6950, &args![candidate]).bool();
                if candidate != 0
                    && process_of(e, candidate) != 0
                    && e.vcall(candidate, 0x214, &[]).u32() != 9
                    && e.call(0x0088_4480, &args![candidate]).bool()
                    && !e.call(0x008a_67f0, &args![candidate]).bool()
                {
                    let process = process_of(e, candidate);
                    if !e.vcall(process, 0x30c, &[]).bool()
                        && e.call(
                            0x008a_0d10,
                            &args![
                                candidate,
                                0u32,
                                player,
                                detected.addr(),
                                0u32,
                                0u32,
                                0u32,
                                0u32
                            ],
                        )
                        .i32()
                            > 0
                        && (!e.call(0x008a_78f0, &args![candidate, 4u32]).bool() || forced)
                        && (e
                            .call(
                                DISTANCE_FROM_REFERENCE,
                                &args![candidate, player, 0u32, 0u32],
                            )
                            .f64()
                            < f64::from(maximum))
                        && !e.vcall(candidate, SLOT_22C, &args![0u32]).bool()
                        && !e.call(0x0049_3bb0, &args![candidate]).bool()
                    {
                        if kind == 7 || kind == 5 {
                            let owner_timer = e.mem.f32(this.addr().wrapping_add(0x158));
                            if owned != 0
                                && e.call(0x0057_85e0, &args![owned, candidate, 1u32]).bool()
                                && (owner_timer.is_nan() || owner_timer <= 0.0)
                            {
                                let address = e.call(SETTING_ADDRESS, &args![0x011d_000cu32]).u32();
                                let reload = e.mem.f32(address);
                                e.mem.set_f32(this.addr().wrapping_add(0x158), reload);
                            } else {
                                eligible = false;
                            }
                        }
                        if eligible {
                            speaker = candidate;
                        }
                    }
                }
                i += 1;
                if i >= e.mem.u32(this.addr().wrapping_add(0x150)) as i32
                    && maximum < 1000
                    && speaker == 0
                {
                    i = 0;
                    maximum += 200;
                }
            }
            lock_leave(e, this.addr().wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
        }
    });
    match kind {
        1 | 2 => {
            topic = kind;
            if e.call(0x0049_3bb0, &args![player]).bool() {
                speaker = 0;
            }
        }
        3 => {
            topic = 3;
            if e.call(0x0049_3bb0, &args![player]).bool()
                || (speaker != 0 && e.call(0x0056_6950, &args![speaker]).bool())
            {
                speaker = 0;
            }
        }
        4..=7 => topic = kind,
        8 => topic = 10,
        10 => topic = 9,
        11 => topic = 0xd,
        12 => topic = 0xe,
        _ => {}
    }
    if speaker != 0 {
        let form = e.call(0x0061_a2d0, &args![0u32, topic]).u32();
        e.call(0x008b_c3d0, &args![speaker, form]);
        let address = e.call(SETTING_ADDRESS, &args![0x011d_0174u32]).u32();
        let reload = e.mem.f32(address);
        e.mem.set_f32(this.addr().wrapping_add(0x154), reload);
    }
}

// Typed from 009781a0
/// Lowers the greeting timer (+0x154) by 0.5 (the double at `01011598`).
pub fn fn_009781a0(e: &mut Engine, this: Ptr) {
    let step: f64 = e.global(0x0101_1598);
    let timer = e.mem.f32(this.addr().wrapping_add(0x154));
    e.mem.set_f32(
        this.addr().wrapping_add(0x154),
        stored(f64::from(timer) + step),
    );
}

// Typed from 00978420
/// Calls the actor vtable slot 0x268 with `delta` on every actor of process level 0. The second
/// stack word is never read. The delta goes out through `FLD`/`FSTP` (a signalling NaN arrives
/// quieted).
pub fn fn_00978420(e: &mut Engine, this: Ptr, delta: f32, _unused_0: u32) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            e.vcall(object, SLOT_ANIMATION_STEP, &args![x87_quiet(delta)]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009785d0
/// Calls slot 0x100 of the process of every actor of process level 0.
pub fn fn_009785d0(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            let process = process_of(e, object);
            e.vcall(process, 0x100, &[]);
        }
        index = index.wrapping_add(1);
    }
}

/// Muzzle flash accessors: the reference form id (`00441110`, +0x1c) and the word at +0x14
/// (`00825c00`); the constructor, update, flag getter, start and destructor of a muzzle flash.
const MUZZLE_FLASH_REFERENCE: u32 = 0x0044_1110;
const MUZZLE_FLASH_KEY_A: u32 = 0x0082_5c00;
const MUZZLE_FLASH_CONSTRUCT: u32 = 0x009b_acb0;
const MUZZLE_FLASH_START: u32 = 0x009b_b690;
const MUZZLE_FLASH_DELETE: u32 = 0x008d_9f70;

// Typed from 00978660
/// Removes from the reference muzzle flash list (+0x68) every muzzle flash whose reference
/// (`00441110`, +0x1c) is `reference`, and deletes it. The walk stays on the head node after a
/// removal (the list moves the next node into the head) and steps on otherwise, as the game does.
pub fn fn_00978660(e: &mut Engine, this: Ptr, reference: u32) {
    let list = this.addr().wrapping_add(REFERENCE_MUZZLE_FLASH_LIST);
    if list_is_empty(e, list) {
        return;
    }
    let mut node = list;
    let mut first = true;
    while node != 0 {
        let item = node_value(e, node);
        if !first {
            node = node_next(e, node);
        }
        let mut removed = false;
        if item != 0 && e.call(MUZZLE_FLASH_REFERENCE, &args![item]).u32() == reference {
            list_remove_value(e, list, item);
            e.call(MUZZLE_FLASH_DELETE, &args![item, 1u32]);
            removed = true;
        }
        if !removed && first {
            node = node_next(e, node);
            first = false;
        }
    }
}

// Typed from 00978740
/// Finds the muzzle flash of the reference muzzle flash list whose key words match
/// `description` (`00825c00` against `004181e0`, `009611e0` against `00476c90`) and whose
/// reference is `reference`; makes one (`operator new` of 0x20 bytes, `009bacb0`,
/// `SetTargeted(reference, true)` and a push on the list) when there is none; then starts it
/// (`009bb690`). Does nothing when either argument is null.
pub fn fn_00978740(e: &mut Engine, this: Ptr, description: u32, reference: u32) {
    if reference == 0 || description == 0 {
        return;
    }
    let list = this.addr().wrapping_add(REFERENCE_MUZZLE_FLASH_LIST);
    let mut found = 0u32;
    let mut node = list;
    while found == 0 && node != 0 && !list_is_empty(e, node) {
        let item = node_value(e, node);
        if item != 0 {
            let key_a = e.call(MUZZLE_FLASH_KEY_A, &args![item]).u32();
            let wanted_a = e.call(0x0041_81e0, &args![description]).u32();
            if key_a == wanted_a {
                let key_b = e.call(0x0096_11e0, &args![item]).u32();
                let wanted_b = e.call(0x0047_6c90, &args![description]).u32();
                if key_b == wanted_b
                    && e.call(MUZZLE_FLASH_REFERENCE, &args![item]).u32() == reference
                {
                    found = item;
                }
            }
        }
        node = node_next(e, node);
    }
    if found == 0 {
        let memory = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
        found = if memory != 0 {
            e.call(
                MUZZLE_FLASH_CONSTRUCT,
                &args![memory, description, reference],
            )
            .u32()
        } else {
            0
        };
        e.call(0x0056_4db0, &args![reference, 1u32]);
        list_push_value(e, list, found);
    }
    if found != 0 {
        e.call(MUZZLE_FLASH_START, &args![found]);
    }
}

// --- 009789e0 .. 00978ea0: the scrap arrays and their destructors ----------------------------

/// `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The memory manager getter and `MemoryManager::GetThreadScrapHeap`.
const MEMORY_MANAGER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// `ScrapHeap::Allocate(size, alignment)`.
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
/// Array initialisers of the `Animation *`/`Actor *` arrays and of the `EffectTaskData` array.
const ARRAY_INITIALISE: u32 = 0x006b_3eb0;
const EFFECT_ARRAY_INITIALISE: u32 = 0x006b_3f40;
/// Array buffer release `008454f0(this, 1)` that every array destructor runs.
const ARRAY_RELEASE: u32 = 0x0084_54f0;
/// Vtables of the arrays of this file.
const ANIMATION_ARRAY_VTABLE: u32 = 0x0108_c23c;
const ANIMATION_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c228;
const ACTOR_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c250;
const EFFECT_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c264;
const EFFECT_ARRAY_VTABLE: u32 = 0x0108_c278;
/// Constructor and destructor body of the `BSSimpleArray<Actor *>` the actor scrap array derives
/// from.
const ACTOR_ARRAY_CONSTRUCT: u32 = 0x008c_1c00;
const ACTOR_ARRAY_DESTRUCT: u32 = 0x008c_1cb0;

// Typed from 00978990
/// Counts the nodes of the `BSSimpleList` `this` (walked to its end) whose item, given by address
/// to `00559450` (it reads the word there), is not zero.
pub fn fn_00978990(e: &mut Engine, this: Ptr) -> u32 {
    let mut count = 0u32;
    let mut node = this.addr();
    while node != 0 {
        let item = node_item(e, node);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) != 0 {
            count = count.wrapping_add(1);
        }
        node = node_next(e, node);
    }
    count
}

// Typed from 009789e0
/// `BSScrapArray<Animation_P_1024>::BSScrapArray<Animation_P_1024>` (Xbox PDB): runs the base
/// constructor (`00978e70`), installs its own vtable, takes the thread's scrap heap into +0x10 and
/// initialises the array again with `006b3eb0(0, 0)`. Returns `this`.
pub fn bs_scrap_array_animation_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0097_8e70, fn_00978e70(e, this));
    e.mem.set_u32(this.addr(), ANIMATION_SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    e.call(ARRAY_INITIALISE, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00978a60
/// Destructor body of `BSSimpleArray<Animation *, 1024>`: installs the vtable and releases the
/// buffer (`008454f0(1)`).
pub fn fn_00978a60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ANIMATION_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 00978a80
/// Destructor of `BSScrapArray<Animation *, 1024>`: installs its vtable, releases the buffer, then
/// runs the base destructor body `00978a60`.
pub fn fn_00978a80(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ANIMATION_SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    typed_call!(FAMILY, 0x0097_8a60, fn_00978a60(e, this));
}

// Typed from 00978ae0
/// Constructor of `BSScrapArray<Actor *, 1024>`: runs the `BSSimpleArray<Actor *>` constructor
/// (`008c1c00`), installs its vtable, takes the thread's scrap heap into +0x10 and initialises the
/// array with `006b3eb0(0, 0)`. Returns `this`.
pub fn fn_00978ae0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(ACTOR_ARRAY_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), ACTOR_SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    e.call(ARRAY_INITIALISE, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00978b60
/// Destructor of `BSScrapArray<Actor *, 1024>`: installs its vtable, releases the buffer, then
/// runs the destructor body of `BSSimpleArray<Actor *>` (`008c1cb0`).
pub fn fn_00978b60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ACTOR_SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    e.call(ACTOR_ARRAY_DESTRUCT, &args![this]);
}

// Typed from 00978bc0
/// Reserves the next slot of a `BSSimpleArray` and returns its index. When the array is full
/// (`00438b90`: size equals capacity) it grows: with no capacity yet, to 4 elements through
/// vtable slot 4 (the allocator, called with the count; its result becomes the buffer);
/// otherwise to the capacity `009a3910` computes (doubled up to 1024, then plus 1024), moving the
/// elements with `006dc590(capacity, size)`. Then the size is incremented.
pub fn fn_00978bc0(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(0x0043_8b90, &args![this]).bool() {
        if e.mem.u32(this.addr().wrapping_add(0xc)) == 0 {
            let capacity = 4u32;
            let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
            e.mem.set_u32(this.addr().wrapping_add(4), buffer);
            e.mem.set_u32(this.addr().wrapping_add(0xc), capacity);
        } else {
            let capacity = e.call(0x009a_3910, &args![this]).u32();
            let size = e.mem.u32(this.addr().wrapping_add(8));
            e.call(0x006d_c590, &args![this, capacity, size]);
            e.mem.set_u32(this.addr().wrapping_add(0xc), capacity);
        }
    }
    let size = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(this.addr().wrapping_add(8), size);
    size.wrapping_sub(1)
}

// Typed from 00978c50
/// Constructor of `BSScrapArray<EffectTaskData, 1024>`: runs the `BSSimpleArray<EffectTaskData>`
/// constructor (`00978ea0`), installs its vtable, takes the thread's scrap heap into +0x10 and
/// initialises the array with `006b3f40(0, 0)`. Returns `this`.
pub fn fn_00978c50(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0097_8ea0, fn_00978ea0(e, this));
    e.mem.set_u32(this.addr(), EFFECT_SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    e.call(EFFECT_ARRAY_INITIALISE, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00978cd0
/// Destructor body of `BSSimpleArray<EffectTaskData, 1024>`: installs the vtable and releases the
/// buffer (`008454f0(1)`).
pub fn fn_00978cd0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EFFECT_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 00978cf0
/// Destructor of `BSScrapArray<EffectTaskData, 1024>`: installs its vtable, releases the buffer,
/// then runs the base destructor body `00978cd0`.
pub fn fn_00978cf0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EFFECT_SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    typed_call!(FAMILY, 0x0097_8cd0, fn_00978cd0(e, this));
}

// Typed from 00978d50
/// `BSScrapArray<EffectTaskData_1024>::_Allocate` (Xbox PDB): allocates room for `count` 12-byte
/// elements from the array's scrap heap (+0x10).
pub fn bs_scrap_array_effect_task_data_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let heap = e.mem.u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP));
    let alignment: u32 = e.global(SCRAP_ALIGNMENT);
    e.call(
        SCRAP_HEAP_ALLOCATE,
        &args![heap, count.wrapping_mul(12), alignment],
    )
    .u32()
}

// Typed from 00978d80
/// `BSSimpleArray<Animation_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body `00978a60`, then frees the block when bit 0 of `flags` is set. Returns
/// `this`.
pub fn bs_simple_array_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8a60, fn_00978a60(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00978db0
/// `BSScrapArray<Animation_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `00978a80`, then frees the block when bit 0 of `flags` is set. Returns `this`.
pub fn bs_scrap_array_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8a80, fn_00978a80(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00978de0
/// `BSScrapArray<Actor_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `00978b60`, then frees the block when bit 0 of `flags` is set. Returns `this`.
pub fn bs_scrap_array_actor_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8b60, fn_00978b60(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00978e10
/// `BSSimpleArray<EffectTaskData_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body `00978cd0`, then frees the block when bit 0 of `flags` is set. Returns
/// `this`.
pub fn bs_simple_array_effect_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8cd0, fn_00978cd0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00978e40
/// `BSScrapArray<EffectTaskData_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `00978cf0`, then frees the block when bit 0 of `flags` is set. Returns `this`.
pub fn bs_scrap_array_effect_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8cf0, fn_00978cf0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00978e70
/// Constructor of `BSSimpleArray<Animation *, 1024>`: installs the vtable and initialises the
/// array with `006b3eb0(0, 0)`. Returns `this`.
pub fn fn_00978e70(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ANIMATION_ARRAY_VTABLE);
    e.call(ARRAY_INITIALISE, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00978ea0
/// Constructor of `BSSimpleArray<EffectTaskData, 1024>`: installs the vtable and initialises the
/// array with `006b3f40(0, 0)`. Returns `this`.
pub fn fn_00978ea0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), EFFECT_ARRAY_VTABLE);
    e.call(EFFECT_ARRAY_INITIALISE, &args![this, 0u32, 0u32]);
    this
}
