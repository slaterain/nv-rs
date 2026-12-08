//! The condition functions of `engine-fallout-script`'s `tesconditionfunctions_p2.rs`,
//! `005a4520` to `005a60f0`: the rest of the unit's second file (dialogue emotion values, water
//! objects, perks, faction relations, idles, teammates, crime counts, destruction stages, threat
//! ratios, alignment, equip types, aggro radius, concussions, radiation, map markers, weapon
//! health, greetings, combat targets, the VATS checks, experience, crime ignoring, gore, high
//! actors, hit reactions, reputations, objectives, tag skills, hardcore mode and challenges),
//! with their shared helpers. Typed as members of the scripts family.
//!
//! A body is `cdecl` with the exe's four stack words: the reference, a second parameter (or a
//! second reference), a number and the result `double*`. Every callee stays by address except the
//! family's own typed ones and the leaf helpers.
//!
//! **Threads and floats.** Conditions run where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`): the doubles are computed as the translation does and
//! rounded where it stores a float. Logic, comparisons and integers are exact.

use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---- Exe data, globals and virtual slots ------------------------------------------------

/// Offset in the TLS block of the byte that turns on the condition functions' debug lines.
const TLS_TRACE_FLAG: u32 = 0x268;
/// The debug print (varargs).
const DEBUG_PRINT: u32 = 0x0070_3c00;
/// `PlayerCharacter*` global.
const PLAYER: u32 = 0x011d_ea3c;

/// Virtual `IsActor` (vtable `+0x100`).
const VSLOT_IS_ACTOR: u32 = 0x100;
/// Virtual `IsMobileObject` (vtable `+0xfc`).
const VSLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
/// Virtual (vtable `+0x2d8`) on a reference, called and its answer dropped.
const VSLOT_EMOTION_VALUE: u32 = 0x2d8;
/// Virtual (vtable `+0x140`) on the used item: non-zero for a water object.
const VSLOT_ITEM_WATER_TEST: u32 = 0x140;
/// Virtual (vtable `+0x4a0`) on an actor: (perk, flag) -> rank byte.
const VSLOT_ACTOR_PERK_RANK: u32 = 0x4a0;
/// Virtual (vtable `+0x38c`) on the actor's process: the last idle played.
const VSLOT_PROCESS_LAST_IDLE: u32 = 0x38c;
/// Virtual (vtable `+0x20c`) on the actor's process: an object (or null).
const VSLOT_PROCESS_AGGRO_OBJECT: u32 = 0x20c;
/// Virtual (vtable `+0x148`) on the actor's process: the weapon `ItemChange` or null.
const VSLOT_PROCESS_WEAPON_ITEM: u32 = 0x148;
/// Virtual (vtable `+0x30c`) on the actor's process: a byte test.
const VSLOT_PROCESS_TEST_30C: u32 = 0x30c;
/// Virtuals (vtable `+0x764`, `+0x75c`, `+0x76c`) on the actor's process: three `float`s in ST0
/// that `GetRadiationLevel` adds.
const VSLOT_PROCESS_RADIATION_A: u32 = 0x764;
const VSLOT_PROCESS_RADIATION_B: u32 = 0x75c;
const VSLOT_PROCESS_RADIATION_C: u32 = 0x76c;
/// Virtual (vtable `+0x130`) on a form: its name.
const VSLOT_FORM_GET_NAME: u32 = 0x130;
/// Virtual (vtable `+0x320`) on an actor: a byte test (ignoring crime).
const VSLOT_ACTOR_TEST_320: u32 = 0x320;
/// Virtual (vtable `+0xc`) of the actor-value owner embedded at `+0xa4` of an actor: actor value
/// in, `float` in ST0 out.
const VSLOT_OWNER_GET_VALUE: u32 = 0xc;
/// Virtual (vtable `+0x08`) of the object at `player + 0xa4`, called with 0x18.
const VSLOT_PLAYER_PART_08: u32 = 0x08;

/// The callees of this file, by address.
const IDLE_MANAGER_GET_USED_ITEM: u32 = 0x0060_08f0;
const ACTOR_GET_FACTION_FIGHT_REACTION: u32 = 0x008b_87a0;
const MIDDLE_HIGH_GET_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
/// The CRT's float-to-long (the debug lines' `%d` of a double).
const FTOL: u32 = 0x00ec_62c0;
const EXTRA_LIST_GET_PLAYER_CRIME_LIST: u32 = 0x0041_cf00;
const ACTOR_GET_MINOR_CRIME_COUNT: u32 = 0x008b_7e20;
const ACTOR_GET_MAJOR_CRIME_COUNT: u32 = 0x008b_7f00;
const PLAYER_GET_VALUE_89F4E0: u32 = 0x0089_f4e0;
const GET_DESTRUCTION_STAGE: u32 = 0x0047_7430;
const ACTOR_CALCULATE_COMBAT_STRENGTH: u32 = 0x008a_cbe0;
const GET_ALIGNMENT_FOR_KARMA: u32 = 0x0047_e040;
const GET_EQUIP_TYPE: u32 = 0x0047_9430;
const AGGRO_GET_STATE: u32 = 0x0041_ca90;
const REF_GET_MAP_MARKER_DATA: u32 = 0x0056_9060;
const MAP_MARKER_GET_VISIBLE: u32 = 0x0043_8ed0;
const MAP_MARKER_GET_TRAVEL_LOC: u32 = 0x0043_8ef0;
const ITEM_CHANGE_GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
const REF_GET_PARENT_WORLD_SIMPLE: u32 = 0x004f_d380;
const ACTOR_IS_IN_COMBAT_WITH_ACTOR: u32 = 0x008b_c700;
const ACTOR_GET_VATS_AREA_FREE: u32 = 0x008b_d830;
const ACTOR_GET_VATS_TARGET_VISIBLE: u32 = 0x008b_dbd0;
const PLAYER_GET_LEVEL: u32 = 0x0087_f9f0;
const SETTING_GET_INT_ADDRESS: u32 = 0x0043_d4d0;
const GET_REQUIRED_EXPERIENCE_POINTS: u32 = 0x0064_8b50;
const GORE_GET_BYTE_PTR: u32 = 0x0040_8d60;
const FORM_PART_GET_NAME: u32 = 0x0040_8da0;
const FORM_QUERY_6155C0: u32 = 0x0061_55c0;
const FORM_QUERY_616A60: u32 = 0x0061_6a60;
const FORM_QUERY_616A90: u32 = 0x0061_6a90;
const QUEST_GET_OBJECTIVE: u32 = 0x0060_c8e0;
const TAG_SKILL_TEST: u32 = 0x0047_f060;
const PLAYER_GET_CLASS: u32 = 0x0088_4350;
const PLAYER_IS_HARDCORE: u32 = 0x004d_1360;
const CHALLENGE_GET_COMPLETED: u32 = 0x005a_6150;
const REF_GET_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const REF_GET_NAME: u32 = 0x0055_d520;

/// Globals, exe data and the other constants this file reads.
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const BYTE_GLOBAL_5A50E0: u32 = 0x011d_be50;
const COMBAT_STRENGTH_ARGUMENT: u32 = 0x0101_2054;
const ALIGNMENT_NAMES: u32 = 0x0118_6cf4;
const EQUIP_TYPE_NAMES: u32 = 0x0118_69bc;
const VATS_ANGLE_RIGHT: u32 = 0x0101_ff38;
const VATS_ANGLE_LEFT: u32 = 0x0101_ff34;
const VATS_ANGLE_BACK: u32 = 0x0102_b3c8;
const DOUBLE_ONE_HUNDRED: u32 = 0x0101_7a40;
const ACTOR_PART_TEST_822CF0: u32 = 0x0082_2cf0;
const WEAPON_COMPARE_GLOBAL: u32 = 0x011c_a278;
const GAME_SETTING_MAX_LEVEL: u32 = 0x011d_0c60;
const GORE_OBJECT: u32 = 0x011d_f7f8;
const ACTORS_IN_HIGH_OBJECT: u32 = 0x011e_0e80;
const AGGRO_STATE_VIOLATED: u32 = 0x0e;
const ACTOR_VALUE_OWNER_OFFSET: u32 = 0xa4;
const ACTOR_VALUE_KARMA: u32 = 0x17;
const PLAYER_PART_OFFSET: u32 = 0xa4;
/// The `"false"` and `"true"` strings of the debug lines.
const TEXT_FALSE: u32 = 0x0102_fd24;
const TEXT_TRUE: u32 = 0x0102_fd2c;

// ---- Shared helpers --------------------------------------------------------------------

/// The byte at `TLS + 0x268`: whether the debug lines print.
fn trace_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_TRACE_FLAG) != 0
}

fn set_result(e: &mut Engine, result: Ptr, value: f64) {
    e.mem.set_f64(result.addr(), value);
}

fn set_minus_one(e: &mut Engine, result: Ptr) {
    let minus_one: f64 = e.global(DOUBLE_MINUS_ONE);
    set_result(e, result, minus_one);
}

/// With the debug lines on, the format the result selects (`zero` for a result equal to 0.0,
/// else `nonzero`); `None` with them off.
fn trace_choice(e: &mut Engine, result: Ptr, zero: u32, nonzero: u32) -> Option<u32> {
    if !trace_enabled(e) {
        return None;
    }
    Some(if e.mem.f64(result.addr()) == 0.0 {
        zero
    } else {
        nonzero
    })
}

/// The debug line `format(*result)`.
fn trace_result(e: &mut Engine, format: u32, result: Ptr) {
    let value = e.mem.f64(result.addr());
    e.call(DEBUG_PRINT, &args![format, value]);
}

/// The debug line `format(ftol(*result))`.
fn trace_result_as_int(e: &mut Engine, format: u32, result: Ptr) {
    let value = e.mem.f64(result.addr());
    let rounded = e.call(FTOL, &args![value]).u32();
    e.call(DEBUG_PRINT, &args![format, rounded]);
}

/// `"true"` when the result is above 0.0, else `"false"` (the debug lines).
fn trace_text(e: &mut Engine, result: Ptr) -> u32 {
    if e.mem.f64(result.addr()) > 0.0 {
        TEXT_TRUE
    } else {
        TEXT_FALSE
    }
}

/// The debug line of the three reputation functions (a copy in the exe): the name through
/// `FORM_PART_GET_NAME` of `form + 0x18`, and the result.
fn trace_form_value(e: &mut Engine, form: Ptr, result: Ptr) {
    if trace_enabled(e) {
        let value = e.mem.f64(result.addr());
        let name = e.call(FORM_PART_GET_NAME, &args![form.addr() + 0x18]).u32();
        // "GetReputation: %s >> %0.2f"
        e.call(DEBUG_PRINT, &args![0x0103_643cu32, name, value]);
    }
}

/// `ref` when it is non-null and virtual `IsActor` says so, else null.
fn actor_of(e: &mut Engine, reference: Ptr) -> Ptr {
    if !reference.is_null() && e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        reference
    } else {
        Ptr::NULL
    }
}

/// The VATS checks of this file share one shape: the value is the callee's ST0 for the actor
/// with `param1` and an angle, 0.0 for a non-actor. `call` is (callee, angle, debug format).
fn vats_check(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    result: Ptr,
    call: (u32, f32, u32),
) -> bool {
    let (callee, angle, format) = call;
    set_result(e, result, 0.0);
    if !reference.is_null() && e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        let value = e.call(callee, &args![reference, param1, angle]).f32();
        set_result(e, result, value as f64);
    }
    if trace_enabled(e) {
        trace_result(e, format, result);
    }
    true
}

// ---- The condition functions -----------------------------------------------------------

// Typed from 005a4520
/// The byte at `+0x86` of the object.
pub fn fn_005a4520(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x86)
}

// Typed from 005a4540
/// `Script::GetDialogueEmotionValueConditionFunction`: always 0.0; when the reference's virtual
/// `+0xfc` answers yes it also calls virtual `+0x2d8` and ignores what it returns.
pub fn script_get_dialogue_emotion_value_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_MOBILE_OBJECT, &args![])
        .bool()
    {
        e.vcall(reference.addr(), VSLOT_EMOTION_VALUE, &args![]);
    }
    if trace_enabled(e) {
        // "GetEmotionValue >> %0.2f"
        trace_result(e, 0x0103_5ee4, result);
    }
    true
}

// Typed from 005a45c0
/// `Script::IsWaterObjectConditionFunction`: 1.0 when `TESIdleManager::GetUsedItem` returns an
/// item whose virtual `+0x140` is non-zero.
pub fn script_is_water_object_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let item = e.call(IDLE_MANAGER_GET_USED_ITEM, &args![]).u32();
    if item != 0 && e.vcall(item, VSLOT_ITEM_WATER_TEST, &args![]).u32() != 0 {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "IsWaterActivator >> %0.2f"
        trace_result(e, 0x0103_5f00, result);
    }
    true
}

// Typed from 005a4630
/// `Script::HasPerkConditionFunction`: for an actor, 1.0 when its virtual `+0x4a0` called with
/// (`param1`, `param2 != 0`) returns a non-zero rank byte.
pub fn script_has_perk_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let rank = e
            .vcall(
                actor.addr(),
                VSLOT_ACTOR_PERK_RANK,
                &args![param1, (param2 != 0) as u32],
            )
            .u32()
            & 0xff;
        if trace_enabled(e) {
            // "Perk Rank >> %d"
            e.call(DEBUG_PRINT, &args![0x0103_5f1cu32, rank]);
        }
        if rank != 0 {
            set_result(e, result, 1.0);
        }
    }
    true
}

// Typed from 005a46d0
/// `Script::GetFactionRelationConditionFunction`: for an actor, `Actor::GetFactionFightReaction`
/// of the actor towards the actor `param1`.
pub fn script_get_faction_relation_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let reaction = e.with_stack(1, |e, out| {
            e.mem.set_u8(out.addr(), 0);
            e.call(ACTOR_GET_FACTION_FIGHT_REACTION, &args![actor, param1, out])
                .i32()
        });
        set_result(e, result, reaction as f64);
        if trace_enabled(e) {
            // "Faction Relation  >> %d" (the result truncated toward zero)
            let truncated = engine_core::x87::fistp_chop(e.mem.f64(result.addr()));
            e.call(
                DEBUG_PRINT,
                &args![0x0103_5f2cu32, u32::from_le_bytes(truncated.to_le_bytes())],
            );
        }
    }
    true
}

// Typed from 005a4780
/// `Script::IsLastPlayedIdleConditionFunction`: for an actor, 1.0 when the process's virtual
/// `+0x38c` returns `param1`. The process is not checked for null.
pub fn script_is_last_played_idle_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let idle = e.vcall(process, VSLOT_PROCESS_LAST_IDLE, &args![]).u32();
        if idle == param1 {
            set_result(e, result, 1.0);
        }
        if trace_enabled(e) {
            // "The last idle played was  >> %d"
            trace_result(e, 0x0103_5f44, result);
        }
    }
    true
}

// Typed from 005a4820
/// `Script::GetPlayerTeammateConditionFunction`: for an actor, 1.0 when
/// `MiddleHighProcess::GetForceNextUpdate` answers yes.
pub fn script_get_player_teammate_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        if e.call(MIDDLE_HIGH_GET_FORCE_NEXT_UPDATE, &args![actor])
            .bool()
        {
            set_result(e, result, 1.0);
        }
        if trace_enabled(e) {
            // "Player teammate  >> %d"
            trace_result_as_int(e, 0x0103_5f64, result);
        }
    }
    true
}

// Typed from 005a48a0
/// `Script::GetPlayerTeammateCountConditionFunction`: the player's teammate count
/// (`fn_005a4910`, unsigned).
pub fn script_get_player_teammate_count_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    let count = typed_call!(super::FAMILY, 0x005a_4910, fn_005a4910(e, Ptr::new(player)));
    set_result(e, result, count as f64);
    if trace_enabled(e) {
        // "Player teammate count  >> %d"
        trace_result_as_int(e, 0x0103_5f7c, result);
    }
    true
}

// Typed from 005a4910
/// The word at `+0xd68` of the player (the teammate count).
pub fn fn_005a4910(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xd68)
}

// Typed from 005a4930
/// `Script::GetActorCrimePlayerEnemyConditionFunction`: for an actor whose extra data has a
/// player crime list: 1.0 when that list's node test `008256d0` answers no.
pub fn script_get_actor_crime_player_enemy_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let list = e.call(REF_GET_EXTRA_DATA_LIST, &args![actor]).u32();
        if e.call(EXTRA_LIST_GET_PLAYER_CRIME_LIST, &args![list]).u32() != 0 {
            let list = e.call(REF_GET_EXTRA_DATA_LIST, &args![actor]).u32();
            let crimes = e.call(EXTRA_LIST_GET_PLAYER_CRIME_LIST, &args![list]).u32();
            if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, crimes)) {
                set_result(e, result, 1.0);
            }
        }
        // "This actor is not an enemy of player because of crime" /
        // "This actor is an enemy of player because of crime"
        if let Some(format) = trace_choice(e, result, 0x0103_5f9c, 0x0103_5fd4) {
            e.call(DEBUG_PRINT, &args![format]);
        }
    }
    true
}

// Typed from 005a49f0
/// `Script::GetActorFactionPlayerEnemyConditionFunction`: for an actor, 1.0 when
/// `Actor::GetFactionFightReaction` of the actor towards the player sets its out byte.
pub fn script_get_actor_faction_player_enemy_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let player = e.global::<u32>(PLAYER);
        let enemy = e.with_stack(1, |e, out| {
            e.mem.set_u8(out.addr(), 0);
            e.call(ACTOR_GET_FACTION_FIGHT_REACTION, &args![actor, player, out]);
            e.mem.u8(out.addr())
        });
        if enemy != 0 {
            set_result(e, result, 1.0);
        }
        // "This actor is not an enemy of player because of  a faction crime" /
        // "This actor's faction is an enemy of player because of crime"
        if let Some(format) = trace_choice(e, result, 0x0103_6008, 0x0103_604c) {
            e.call(DEBUG_PRINT, &args![format]);
        }
    }
    true
}

// Typed from 005a4aa0
/// `Script::GetMinorCrimeCountConditionFunction`: for an actor, the minor crime count:
/// `fn_005a4b40` for the player, `008b7e20` for any other actor.
pub fn script_get_minor_crime_count_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let count = if actor.addr() == e.global::<u32>(PLAYER) {
            typed_call!(super::FAMILY, 0x005a_4b40, fn_005a4b40(e, actor))
        } else {
            e.call(ACTOR_GET_MINOR_CRIME_COUNT, &args![actor]).i32()
        };
        set_result(e, result, count as f64);
        if trace_enabled(e) {
            // "The number of minor crimes is %.2f"
            trace_result(e, 0x0103_6088, result);
        }
    }
    true
}

// Typed from 005a4b40
/// The word at `+0x13c` of the player (its minor crime count).
pub fn fn_005a4b40(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.u32(this.addr() + 0x13c) as i32
}

// Typed from 005a4b60
/// `Script::GetMajorCrimeCountConditionFunction`: for an actor, the major crime count:
/// `fn_005a4c00` for the player, `008b7f00` for any other actor.
pub fn script_get_major_crime_count_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let count = if actor.addr() == e.global::<u32>(PLAYER) {
            typed_call!(super::FAMILY, 0x005a_4c00, fn_005a4c00(e, actor)) as i32
        } else {
            e.call(ACTOR_GET_MAJOR_CRIME_COUNT, &args![actor]).i32()
        };
        set_result(e, result, count as f64);
        if trace_enabled(e) {
            // "The number of major crimes is %.2f"
            trace_result(e, 0x0103_60ac, result);
        }
    }
    true
}

// Typed from 005a4c00
/// The word at `+0x140` of the player without its top two bits (its major crime count).
pub fn fn_005a4c00(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x140) & 0x3fff_ffff
}

// Typed from 005a4c20
/// Condition function without Xbox PDB name: 1.0 when `param1` is non-null and is what the player
/// getter `0089f4e0` returns.
pub fn fn_005a4c20(
    e: &mut Engine,
    _reference: u32,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if param1 != 0 {
        let player = e.global::<u32>(PLAYER);
        if e.call(PLAYER_GET_VALUE_89F4E0, &args![player]).u32() == param1 {
            set_result(e, result, 1.0);
        }
    }
    true
}

// Typed from 005a4c60
/// `Script::GetDestructionStageConditionFunction`: -1.0, or for a non-null reference the
/// destruction stage `00477430` (no actor test).
pub fn script_get_destruction_stage_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_minus_one(e, result);
    if !reference.is_null() {
        let stage = e.call(GET_DESTRUCTION_STAGE, &args![reference]).i32();
        set_result(e, result, stage as f64);
    }
    if trace_enabled(e) {
        // "GetDestructionStage >> %.2f"
        trace_result(e, 0x0103_60d0, result);
    }
    true
}

// Typed from 005a4cd0
/// `Script::GetThreatRatioConditionFunction`: for an actor and a non-null `param1` (another
/// reference): the ratio of `Actor::CalculateCombatStrength` of the reference to that of
/// `param1`, each called with the `float` -1.0. Otherwise 0.0, with a different debug line.
pub fn script_get_threat_ratio_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if reference.is_null()
        || !e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool()
        || param1.is_null()
    {
        if trace_enabled(e) {
            // The line printed when the ratio cannot be computed.
            e.call(DEBUG_PRINT, &args![0x0103_60ecu32]);
        }
        return true;
    }
    let argument: f32 = e.global(COMBAT_STRENGTH_ARGUMENT);
    let own = e
        .call(ACTOR_CALCULATE_COMBAT_STRENGTH, &args![reference, argument])
        .f64();
    let other = e
        .call(ACTOR_CALCULATE_COMBAT_STRENGTH, &args![param1, argument])
        .f64();
    set_result(e, result, own / other);
    if trace_enabled(e) {
        let value = e.mem.f64(result.addr());
        let other_name = e.vcall(param1.addr(), VSLOT_FORM_GET_NAME, &args![]).u32();
        let own_name = e
            .vcall(reference.addr(), VSLOT_FORM_GET_NAME, &args![])
            .u32();
        // "GetThreatRatio: '%s' to '%s' >> %.2f"
        e.call(
            DEBUG_PRINT,
            &args![0x0103_6108u32, own_name, other_name, value],
        );
    }
    true
}

// Typed from 005a4dd0
/// `Script::GetIsAlignmentConditionFunction`: for an actor, 1.0 when
/// `TESActorBaseData::GetAlignmentForKarma` of the Karma value (the owner at `+0xa4`, virtual
/// `+0xc` with actor value `0x17`) is `param1`. The debug line is printed for any reference,
/// with the name from the table at `0x01186cf4`.
pub fn script_get_is_alignment_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let karma = e
            .vcall(
                actor.addr() + ACTOR_VALUE_OWNER_OFFSET,
                VSLOT_OWNER_GET_VALUE,
                &args![ACTOR_VALUE_KARMA],
            )
            .f32();
        let alignment = e.call(GET_ALIGNMENT_FOR_KARMA, &args![karma]).u32();
        if alignment == param1 {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        let name = e.mem.u32(ALIGNMENT_NAMES + param1.wrapping_mul(4));
        let text = trace_text(e, result);
        // "GetIsAlignment '%s' >> %s"
        e.call(DEBUG_PRINT, &args![0x0103_6130u32, name, text]);
    }
    true
}

// Typed from 005a4ea0
/// `Script::GetIsUsedItemEquipTypeConditionFunction`: 1.0 when
/// `TESIdleManager::GetUsedItem` returns an item whose `BGSEquipType::GetEquipType` is `param1`.
/// The debug line uses the name table at `0x011869bc`.
pub fn script_get_is_used_item_equip_type_condition_function(
    e: &mut Engine,
    _reference: u32,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.call(IDLE_MANAGER_GET_USED_ITEM, &args![]).u32() != 0 {
        let item = e.call(IDLE_MANAGER_GET_USED_ITEM, &args![]).u32();
        if e.call(GET_EQUIP_TYPE, &args![item]).u32() == param1 {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        let name = e.mem.u32(EQUIP_TYPE_NAMES + param1.wrapping_mul(4));
        let text = trace_text(e, result);
        // "GetIsUsedItemEquipType '%s' >> %s"
        e.call(DEBUG_PRINT, &args![0x0103_614cu32, name, text]);
    }
    true
}

// Typed from 005a4f30
/// `Script::GetAggroRadiusViolatedConditionFunction`: for an actor with a process whose virtual
/// `+0x20c` returns an object, 1.0 when the same virtual of the process, called again, gives an
/// object whose `0041ca90` is 14.
pub fn script_get_aggro_radius_violated_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, VSLOT_PROCESS_AGGRO_OBJECT, &args![]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let object = e.vcall(process, VSLOT_PROCESS_AGGRO_OBJECT, &args![]).u32();
                if e.call(AGGRO_GET_STATE, &args![object]).u32() == AGGRO_STATE_VIOLATED {
                    set_result(e, result, 1.0);
                }
            }
        }
        if trace_enabled(e) {
            let name = e.call(REF_GET_NAME, &args![reference]).u32();
            // "%s does not have his aggro radius violated " /
            // "%s has his aggro radius violated "
            let format = if e.mem.f64(result.addr()) > 0.0 {
                0x0103_619cu32
            } else {
                0x0103_6170
            };
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 005a5020
/// `Script::GetConcussedConditionFunction`: for an actor, when `fn_005a50e0` is set, 1.0 if the
/// `0x21` test on the actor part says yes.
pub fn script_get_concussed_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && typed_call!(super::FAMILY, 0x005a_50e0, fn_005a50e0(e)) != 0 {
        if e.call(
            ACTOR_PART_TEST_822CF0,
            &args![actor.addr() + 0x94, 0x21u32, 0u32],
        )
        .bool()
        {
            set_result(e, result, 1.0);
        }
        // 005a50a1: above zero prints "%s is concussed" (010361d8), else "%s is not concussed "
        // (010361c0).
        if let Some(format) = trace_choice(e, result, 0x0103_61c0, 0x0103_61d8) {
            let name = e.call(REF_GET_NAME, &args![actor]).u32();
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 005a50e0
/// Condition helper without Xbox PDB name: the byte global at `011dbe50`.
pub fn fn_005a50e0(e: &mut Engine) -> u8 {
    e.global::<u8>(BYTE_GLOBAL_5A50E0)
}

// Typed from 005a50f0
/// `Script::GetRadiationLevelConditionFunction`: for an actor with a process, the sum of three
/// `float`s the process returns from its virtuals `+0x76c`, `+0x75c` and `+0x764`.
pub fn script_get_radiation_level_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if actor.is_null() {
        return true;
    }
    set_result(e, result, 0.0);
    if !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
        .into_ret()
        .ptr::<()>()
        .is_null()
    {
        let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let second = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let third = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let a = e.vcall(third, VSLOT_PROCESS_RADIATION_A, &args![]).f32() as f64;
        let b = e.vcall(second, VSLOT_PROCESS_RADIATION_B, &args![]).f32() as f64;
        let c = e.vcall(first, VSLOT_PROCESS_RADIATION_C, &args![]).f32() as f64;
        set_result(e, result, c + b + a);
    }
    if trace_enabled(e) {
        let value = e.mem.f64(result.addr());
        let name = e.call(REF_GET_NAME, &args![actor]).u32();
        // "%s radiation level is %.2f"
        e.call(DEBUG_PRINT, &args![0x0103_61e8u32, name, value]);
    }
    true
}

// Typed from 005a51e0
/// `Script::GetMapMarkerVisibleConditionFunction`: 0.0 without marker data, 1.0 when the marker
/// is visible, 2.0 when it also has a travel location. The debug line is printed for every call.
pub fn script_get_map_marker_visible_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let data = e.call(REF_GET_MAP_MARKER_DATA, &args![reference]).u32();
        if data != 0 && e.call(MAP_MARKER_GET_VISIBLE, &args![data]).bool() {
            set_result(e, result, 1.0);
            if e.call(MAP_MARKER_GET_TRAVEL_LOC, &args![data]).bool() {
                let two: f64 = e.global(DOUBLE_TWO);
                set_result(e, result, two);
            }
        }
    }
    if trace_enabled(e) {
        // "marker state = %.0f"
        trace_result(e, 0x0103_6204, result);
    }
    true
}

// Typed from 005a5270
/// `Script::GetWeaponHealthPercConditionFunction`: for an actor with a process, the health of its
/// weapon item, or 100.0 without one. Does not clear the result first.
pub fn script_get_weapon_health_perc_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>()
            .is_null()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let item = e.vcall(process, VSLOT_PROCESS_WEAPON_ITEM, &args![]).u32();
        let mut found = false;
        if item != 0 {
            let field = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            if field != e.global::<u32>(WEAPON_COMPARE_GLOBAL) {
                let health = e
                    .call(ITEM_CHANGE_GET_ITEM_HEALTH, &args![item, 1u32])
                    .f32();
                set_result(e, result, health as f64);
                found = true;
            }
        }
        if !found {
            let hundred: f64 = e.global(DOUBLE_ONE_HUNDRED);
            set_result(e, result, hundred);
        }
    }
    if trace_enabled(e) {
        // "GetWeaponHealthPerc >> %0.2f"
        trace_result(e, 0x0103_6218, result);
    }
    true
}

// Typed from 005a5330
/// `Script::IsGreetingPlayerConditionFunction`: 1.0 when the actor's process says (virtual
/// `+0x30c`) yes and the reference's parent world is the one in the player global (`011dea3c`).
pub fn script_is_greeting_player_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>()
            .is_null()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, VSLOT_PROCESS_TEST_30C, &args![]).bool() {
            let world = e.call(REF_GET_PARENT_WORLD_SIMPLE, &args![actor]).u32();
            if world == e.global::<u32>(PLAYER) {
                set_result(e, result, 1.0);
            }
        }
    }
    if trace_enabled(e) {
        // "IsGreeting the player >> %.2f"
        trace_result(e, 0x0103_6238, result);
    }
    true
}

// Typed from 005a53e0
/// `Script::IsCombatTargetConditionFunction`: 1.0 when the actor is in combat with the actor
/// `param1`.
pub fn script_is_combat_target_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && e.call(ACTOR_IS_IN_COMBAT_WITH_ACTOR, &args![actor, param1])
            .bool()
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "IsCombatTarget >> %.2f"
        trace_result(e, 0x0103_6258, result);
    }
    true
}

// Typed from 005a5460
/// `Script::GetVATSRightAreaFreeConditionFunction`: the area check to the right (angle pi / 2).
pub fn script_get_vats_right_area_free_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_RIGHT);
    let call = (ACTOR_GET_VATS_AREA_FREE, angle, 0x0103_6270);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a54f0
/// `Script::GetVATSLeftAreaFreeConditionFunction`: the area check to the left (angle 3 pi / 2).
pub fn script_get_vats_left_area_free_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_LEFT);
    let call = (ACTOR_GET_VATS_AREA_FREE, angle, 0x0103_628c);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a5580
/// `Script::GetVATSBackAreaFreeConditionFunction`: the area check behind (angle pi).
pub fn script_get_vats_back_area_free_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_BACK);
    let call = (ACTOR_GET_VATS_AREA_FREE, angle, 0x0103_62a8);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a5610
/// `Script::GetVATSFrontAreaFreeConditionFunction`: the area check in front (angle 0.0).
pub fn script_get_vats_front_area_free_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let call = (ACTOR_GET_VATS_AREA_FREE, 0.0, 0x0103_62c4);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a5690
/// `Script::GetVATSRightTargetVisibleConditionFunction`: the target-visible check to the right
/// (angle pi / 2).
pub fn script_get_vats_right_target_visible_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_RIGHT);
    let call = (ACTOR_GET_VATS_TARGET_VISIBLE, angle, 0x0103_62e0);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a5720
/// `Script::GetVATSLeftTargetVisibleConditionFunction`: the target-visible check to the left
/// (angle 3 pi / 2).
pub fn script_get_vats_left_target_visible_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_LEFT);
    let call = (ACTOR_GET_VATS_TARGET_VISIBLE, angle, 0x0103_6300);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a57b0
/// `Script::GetVATSBackTargetVisibleConditionFunction`: the target-visible check behind
/// (angle pi).
pub fn script_get_vats_back_target_visible_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let angle = e.global::<f32>(VATS_ANGLE_BACK);
    let call = (ACTOR_GET_VATS_TARGET_VISIBLE, angle, 0x0103_6320);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a5840
/// `Script::GetVATSFrontTargetVisibleConditionFunction`: the target-visible check in front
/// (angle 0.0).
pub fn script_get_vats_front_target_visible_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let call = (ACTOR_GET_VATS_TARGET_VISIBLE, 0.0, 0x0103_6340);
    vats_check(e, reference, param1, result, call)
}

// Typed from 005a58c0
/// `Script::GetXPForNextLevelConditionFunction`: the experience points still needed for the
/// player's next level; 0.0 (and a message) at the maximum level.
pub fn script_get_xp_for_next_level_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    let level = e.call(PLAYER_GET_LEVEL, &args![player]).u16() as i32;
    let max_ptr = e
        .call(SETTING_GET_INT_ADDRESS, &args![GAME_SETTING_MAX_LEVEL])
        .u32();
    let max_level = e.mem.u32(max_ptr) as i32;
    if level >= max_level {
        if trace_enabled(e) {
            // "Player already at maximum level."
            e.call(DEBUG_PRINT, &args![0x0103_637cu32]);
        }
        return true;
    }
    let player = e.global::<u32>(PLAYER);
    let current = e
        .vcall(
            player + PLAYER_PART_OFFSET,
            VSLOT_PLAYER_PART_08,
            &args![0x18u32],
        )
        .i32();
    let required = e
        .call(GET_REQUIRED_EXPERIENCE_POINTS, &args![(level + 1) as u32])
        .i32();
    set_result(e, result, required.wrapping_sub(current) as f64);
    if trace_enabled(e) {
        // "GetXPForNextLevel >> %.2f"
        trace_result(e, 0x0103_6360, result);
    }
    true
}

// Typed from 005a59a0
/// `Script::GetIgnoreCrimeConditionFunction`: 1.0 when the actor answers its virtual `+0x320`
/// test with yes.
pub fn script_get_ignore_crime_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && e.vcall(actor.addr(), VSLOT_ACTOR_TEST_320, &args![]).bool() {
        set_result(e, result, 1.0);
    }
    // 005a5a0b: above zero prints "%s is ignoring crime" (010363bc), else
    // "%s is not ignoring crime" (010363a0).
    if let Some(format) = trace_choice(e, result, 0x0103_63a0, 0x0103_63bc) {
        let name = e.call(REF_GET_NAME, &args![reference]).u32();
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a5a50
/// `Script::IsGoreDisabledConditionFunction`: 1.0 when the byte the object at `011df7f8` hands
/// out is exactly 1.
pub fn script_is_gore_disabled_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let byte_ptr = e.call(GORE_GET_BYTE_PTR, &args![GORE_OBJECT]).u32();
    if e.mem.u8(byte_ptr) == 1 {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "IsGoreDisabled >> %0.2f"
        trace_result(e, 0x0103_63d4, result);
    }
    true
}

// Typed from 005a5ab0
/// `Script::GetActorsInHighConditionFunction`: the `int` that `fn_005a5b10` reads from the
/// object at `011e0e80`.
pub fn script_get_actors_in_high_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let count = typed_call!(
        super::FAMILY,
        0x005a_5b10,
        fn_005a5b10(e, Ptr::new(ACTORS_IN_HIGH_OBJECT))
    ) as i32;
    set_result(e, result, count as f64);
    if trace_enabled(e) {
        // "GetActorsInHigh >> %0.2f"
        trace_result(e, 0x0103_63ec, result);
    }
    true
}

// Typed from 005a5b10
/// Getter without Xbox PDB name: the word at `this + 0x103b0`.
pub fn fn_005a5b10(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x103b0)
}

// Typed from 005a5b30
/// `Script::GetForceHitReactionConditionFunction`: the byte at actor `+0x1b1`. Does not clear the
/// result first.
pub fn script_get_force_hit_reaction_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = typed_call!(super::FAMILY, 0x005a_5bb0, fn_005a5bb0(e, actor));
        set_result(e, result, value as f64);
        if trace_enabled(e) {
            let value = e.mem.f64(result.addr());
            let name = e.call(REF_GET_NAME, &args![actor]).u32();
            // "GetForceHitReactionConditionFunction: %s >> %0.2f"
            e.call(DEBUG_PRINT, &args![0x0103_6408u32, name, value]);
        }
    }
    true
}

// Typed from 005a5bb0
/// Getter without Xbox PDB name: the byte at `this + 0x1b1`.
pub fn fn_005a5bb0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x1b1)
}

// Typed from 005a5bd0
/// Condition function without Xbox PDB name (debug line "GetReputation"): for a non-null form
/// `param1`, the ST0 value of `006155c0(param1, param2)`. Leaves the result alone for a null
/// `param1`.
pub fn fn_005a5bd0(e: &mut Engine, _reference: u32, form: Ptr, param2: u32, result: Ptr) -> bool {
    if !form.is_null() {
        let value = e.call(FORM_QUERY_6155C0, &args![form, param2]).f64();
        set_result(e, result, value);
        trace_form_value(e, form, result);
    }
    true
}

// Typed from 005a5c40
/// Condition function without Xbox PDB name (debug line "GetReputation"): like `fn_005a5bd0`
/// with `00616a60`.
pub fn fn_005a5c40(e: &mut Engine, _reference: u32, form: Ptr, param2: u32, result: Ptr) -> bool {
    if !form.is_null() {
        let value = e.call(FORM_QUERY_616A60, &args![form, param2]).f64();
        set_result(e, result, value);
        trace_form_value(e, form, result);
    }
    true
}

// Typed from 005a5cb0
/// Condition function without Xbox PDB name (debug line "GetReputation"): for a non-null form
/// `param1`, the signed byte `00616a90(param1, low byte of param2)` returns.
pub fn fn_005a5cb0(e: &mut Engine, _reference: u32, form: Ptr, param2: u32, result: Ptr) -> bool {
    if !form.is_null() {
        let value = e.call(FORM_QUERY_616A90, &args![form, param2 & 0xff]).u8() as i8;
        set_result(e, result, value as f64);
        trace_form_value(e, form, result);
    }
    true
}

// Typed from 005a5d30
/// Condition function without Xbox PDB name (debug line "GetObjectiveCompleted"): 1.0 when the
/// objective `param2` of the quest `param1` exists and `fn_005a5dc0` says so, else 0.0. Leaves
/// the result alone when there is no quest or objective.
pub fn fn_005a5d30(e: &mut Engine, _reference: u32, quest: Ptr, param2: u32, result: Ptr) -> bool {
    if !quest.is_null() {
        let objective = e.call(QUEST_GET_OBJECTIVE, &args![quest, param2]).u32();
        if objective != 0 {
            let done = typed_call!(
                super::FAMILY,
                0x005a_5dc0,
                fn_005a5dc0(e, Ptr::new(objective))
            );
            set_result(e, result, if done { 1.0 } else { 0.0 });
            if trace_enabled(e) {
                // "GetObjectiveCompleted >> %0.2f"
                trace_result(e, 0x0103_6458, result);
            }
        }
    }
    true
}

// Typed from 005a5dc0
/// Objective test without Xbox PDB name: the `int` at `this + 0x20` is greater than 1.
pub fn fn_005a5dc0(e: &mut Engine, this: Ptr) -> bool {
    (e.mem.u32(this.addr() + 0x20) as i32) > 1
}

// Typed from 005a5de0
/// Condition function without Xbox PDB name (debug line "GetObjectiveDisplayed"): like
/// `fn_005a5d30` with `fn_005a5e70`.
pub fn fn_005a5de0(e: &mut Engine, _reference: u32, quest: Ptr, param2: u32, result: Ptr) -> bool {
    if !quest.is_null() {
        let objective = e.call(QUEST_GET_OBJECTIVE, &args![quest, param2]).u32();
        if objective != 0 {
            let shown = e.call(0x005a_5e70, &args![objective]).u8() != 0;
            set_result(e, result, if shown { 1.0 } else { 0.0 });
            if trace_enabled(e) {
                // "GetObjectiveDisplayed >> %0.2f"
                trace_result(e, 0x0103_6478, result);
            }
        }
    }
    true
}

// Typed from 005a5e70
/// Objective bit test without Xbox PDB name: bit 0 of the word at `this + 0x20`.
pub fn fn_005a5e70(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x20) & 1
}

// Typed from 005a5e90
/// Condition function without Xbox PDB name (debug line "IsPlayerTagSkill"): for an actor, 1.0
/// when `param1` passes the test at `0047f060` and equals one of the four words at
/// `+0x44..+0x50` of the record `00884350` returns for the player (`fn_005a5f40`).
pub fn fn_005a5e90(e: &mut Engine, reference: Ptr, param1: u32, _param2: u32, result: Ptr) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && e.call(TAG_SKILL_TEST, &args![param1]).bool() {
        let player = e.global::<u32>(PLAYER);
        let class = e.call(PLAYER_GET_CLASS, &args![player]).u32();
        if typed_call!(
            super::FAMILY,
            0x005a_5f40,
            fn_005a5f40(e, Ptr::new(class), param1)
        ) {
            set_result(e, result, 1.0);
        }
    }
    if trace_enabled(e) {
        // "IsPlayerTagSkill >> %.0f"
        trace_result(e, 0x0103_6498, result);
    }
    true
}

// Typed from 005a5f40
/// Test without Xbox PDB name (`this` a record, one word): whether the word equals one of the
/// four at `this + 0x44`, `0x48`, `0x4c` and `0x50`.
pub fn fn_005a5f40(e: &mut Engine, this: Ptr, value: u32) -> bool {
    [0x44u32, 0x48, 0x4c, 0x50]
        .iter()
        .any(|offset| e.mem.u32(this.addr() + offset) == value)
}

// Typed from 005a5f90
/// `Script::IsHardcoreConditionalFunction`: the byte `004d1360` returns for the player, when the
/// player exists. Leaves the result alone otherwise.
pub fn script_is_hardcore_conditional_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        let value = e.call(PLAYER_IS_HARDCORE, &args![player]).u8();
        set_result(e, result, value as f64);
    }
    if trace_enabled(e) {
        // "IsHardcore? >> %f"
        trace_result(e, 0x0103_64b4, result);
    }
    true
}

// Typed from 005a5ff0
/// `Script::IsAlwaysHardcoreConditionalFunction`: the byte at `+0xe38` of the player
/// (`fn_005a6050`), when the player exists.
pub fn script_is_always_hardcore_conditional_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        let value = typed_call!(super::FAMILY, 0x005a_6050, fn_005a6050(e, Ptr::new(player)));
        set_result(e, result, value as f64);
    }
    if trace_enabled(e) {
        // "GetAlwaysHardcore? >> %f"
        trace_result(e, 0x0103_64c8, result);
    }
    true
}

// Typed from 005a6050
/// Getter without Xbox PDB name: the byte at `this + 0xe38`.
pub fn fn_005a6050(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xe38)
}

// Typed from 005a6070
/// `Script::ChallengeLockedConditionFunction`: bit 0 of the word at `param1 + 0x70`
/// (`fn_005a60d0`), for a non-null `param1`.
pub fn script_challenge_locked_condition_function(
    e: &mut Engine,
    _reference: u32,
    param1: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !param1.is_null() {
        let value = typed_call!(super::FAMILY, 0x005a_60d0, fn_005a60d0(e, param1));
        set_result(e, result, value as i32 as f64);
    }
    if trace_enabled(e) {
        // "ChallengeLocked? >> %f"
        trace_result(e, 0x0103_64e4, result);
    }
    true
}

// Typed from 005a60d0
/// Getter without Xbox PDB name: bit 0 of the word at `this + 0x70`.
pub fn fn_005a60d0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x70) & 1
}

// Typed from 005a60f0
/// `Script::GetChallengeCompletedConditionFunction`: the `int` `005a6150` returns for a
/// non-null `param1`.
pub fn script_get_challenge_completed_condition_function(
    e: &mut Engine,
    _reference: u32,
    param1: Ptr,
    _param2: u32,
    result: Ptr,
) -> bool {
    if !param1.is_null() {
        let value = e.call(CHALLENGE_GET_COMPLETED, &args![param1]).i32();
        set_result(e, result, value as f64);
    }
    if trace_enabled(e) {
        // "ChallengeComplete? >> %f"
        trace_result(e, 0x0103_64fc, result);
    }
    true
}
