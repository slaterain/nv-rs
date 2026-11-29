//! `ProcessLists` (its Xbox PDB source unit): the passes AI thread 1 makes over the high-process
//! (level 0) actors each frame: the level-0 update (`0096bcd0`: each actor's own update, a
//! character's package check when it is due, the rest while the player sleeps and the followers
//! kept or let go), the animation step (`0096cca0`), `Actor::Update` for the actors to process
//! (`0096c7c0`) and a visitor over one level (`0096bbc0`).
//!
//! Each walks the process array with its level's start and end (the process family's), the
//! element store (the dispatch family's) and the leaf tests directly; the actors' and processes'
//! own slots stay virtual, and the heavy callees (the profiling scope, the package and health
//! calls, the temporary change list) stay by address. The one getter bodies are done in place: the
//! process level (`00931850`), the extra data list (`005d43c0`, +0x44), the parent cell
//! (`008d6f30`, +0x40), the package's procedure (`0041ca90`), the list's empty test (`008256d0`)
//! and the frame time (`0084d030`).
//!
//! **Floats:** one subtraction (the hour less 1.0, both exact floats, rounded to a float: the same
//! on either thread's precision); the rest are moved.

use super::low_process::{delete_list, list_empty, new_list, process_level};
use super::middle_low_process::{check_for_new_package, procedure};
use crate::{dispatch, extra_data, process};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The profiling scope's enter and leave and the source file the exe names (`ProcessLists.cpp`).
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
/// By address: the start of the level-0 update (`008c8bd0`), its end (`00977130`), the character
/// test before the package check (`008b0520`), the process's package step (`008c8fd0`),
/// `ProcessLists::AddActorToTempChangeList` (`0096e870`), `PlayerCharacter::IsSleepingorResting`
/// (`0094df60`), `Actor::RestoreHealth` and `RestoreFatigue` (`0088b510`, `0088b5a0`),
/// `Actor::GetPackageSetAsPcurrent` (`00881510`), `Calendar::GetHour` (`00867da0`), the cell's
/// test (`00450ff0`) and the lists' add (`00905820`, the item) and push (`005ae3d0`, its address).
const LEVEL_0_START: u32 = 0x008c_8bd0;
const LEVEL_0_END: u32 = 0x0097_7130;
const CHARACTER_TEST: u32 = 0x008b_0520;
const PACKAGE_STEP: u32 = 0x008c_8fd0;
const ADD_TO_TEMP_CHANGE_LIST: u32 = 0x0096_e870;
const PLAYER_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const RESTORE_HEALTH: u32 = 0x0088_b510;
const RESTORE_FATIGUE: u32 = 0x0088_b5a0;
const PACKAGE_SET_AS_CURRENT: u32 = 0x0088_1510;
const GET_HOUR: u32 = 0x0086_7da0;
const CELL_TEST: u32 = 0x0045_0ff0;
const LIST_ADD_ITEM: u32 = 0x0090_5820;
const LIST_PUSH: u32 = 0x005a_e3d0;
/// Actor slots: `IsActor` (+0x100), the 3D node (+0x1d0), the update with the time (+0x25c), the
/// animation step (+0x268) and `Actor::Update` (+0x2f8); the process's package check (+0x24).
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_GET_NODE: u32 = 0x1d0;
const SLOT_UPDATE: u32 = 0x25c;
const SLOT_ANIMATION_STEP: u32 = 0x268;
const SLOT_ACTOR_UPDATE: u32 = 0x2f8;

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

fn is_actor(e: &mut Engine, object: u32) -> bool {
    e.vcall(object, SLOT_IS_ACTOR, &[]).bool()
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
        e.call(LEVEL_0_START, &[]);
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
        e.call(LEVEL_0_END, &args![this, step]);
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
            e.call(ADD_TO_TEMP_CHANGE_LIST, &args![this, actor]);
        }
        return;
    }
    let character = is_actor(e, actor);
    if character {
        let at = this.addr().wrapping_add(CHARACTER_COUNT);
        let count = e.mem.u32(at);
        e.mem.set_u32(at, count.wrapping_add(1));
    }
    let checked = character && e.call(CHARACTER_TEST, &args![actor]).bool();
    if checked {
        let process = process_of(e, actor);
        check_for_new_package(e, process, actor, 0);
        let process = process_of(e, actor);
        e.call(PACKAGE_STEP, &args![process, 1u32]);
    } else {
        e.vcall(actor, SLOT_UPDATE, &args![x87_quiet_bits(time.to_bits())]);
    }
    if character {
        let player = e.mem.u32(PLAYER);
        if e.call(PLAYER_SLEEPING_OR_RESTING, &args![player]).bool() {
            let amount = x87_quiet_bits(e.mem.u32(REST_AMOUNT));
            e.call(RESTORE_HEALTH, &args![actor, amount]);
            let amount = x87_quiet_bits(e.mem.u32(REST_AMOUNT));
            e.call(RESTORE_FATIGUE, &args![actor, amount]);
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
