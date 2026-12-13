//! The second batch of `tesscriptfunctions_p4`: `005cad20` to `005cb8e0` (the controls commands
//! and condition twins, the idle commands and `ShowQuestTargets`), typed from the translation.

use super::{
    cast_form, console_print, one_argument_condition, parse_into, parse_text, saved_acquire_object,
    this_condition, ScriptArgs,
};
use crate::scripts::command_groups::c;
use crate::scripts::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `Script::GetHeadingAngleConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, target, 0, result`).
const GET_HEADING_ANGLE_CONDITION: u32 = 0x005a_0410;
/// `Script::GetPlayerControlsDisabledConditionFunction` (Xbox PDB), `cdecl`
/// (`0, flags, 0, result`).
const GET_PLAYER_CONTROLS_DISABLED_CONDITION: u32 = 0x005a_02f0;
/// `Script::IsWeaponOutConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, 0, 0, result`).
const IS_WEAPON_OUT_CONDITION: u32 = 0x005a_0550;
/// `Script::IsWeaponInListConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, list, 0, result`).
const IS_WEAPON_IN_LIST_CONDITION: u32 = 0x005a_05e0;
/// A condition function (`thisObj, 0, 0, result`) that stores 0.0 and
/// returns true.
const STORE_ZERO_AND_TRUE: u32 = 0x005a_2a50;
/// `Script::IsFacingUpConditionFunction` (Xbox PDB), same arguments.
const IS_FACING_UP_CONDITION: u32 = 0x005a_0710;
/// `Script::IsLeftUpConditionFunction` (Xbox PDB), same arguments.
const IS_LEFT_UP_CONDITION: u32 = 0x005a_0800;
/// `Script::GetKnockedStateConditionFunction` (Xbox PDB), same arguments.
const GET_KNOCKED_STATE_CONDITION: u32 = 0x005a_08c0;
/// `Script::GetWeaponAnimTypeConditionFunction` (Xbox PDB), same arguments.
const GET_WEAPON_ANIM_TYPE_CONDITION: u32 = 0x005a_09b0;
/// `Script::IsWeaponSkillTypeConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, skill, 0, result`).
const IS_WEAPON_SKILL_TYPE_CONDITION: u32 = 0x005a_0ab0;
/// `Script::GetCurrentAIPackageConditionFunction` (Xbox PDB), same
/// arguments as [`IS_WEAPON_OUT_CONDITION`].
const GET_CURRENT_AI_PACKAGE_CONDITION: u32 = 0x005a_0b60;
/// `Script::IsWaitingConditionFunction` (Xbox PDB), same arguments.
const IS_WAITING_CONDITION: u32 = 0x005a_0e80;
/// `Script::IsIdlePlayingConditionFunction` (Xbox PDB), same arguments.
const IS_IDLE_PLAYING_CONDITION: u32 = 0x005a_0f10;

/// `thiscall` on the player (unnamed; `set, mask`): adds the bits of `mask`
/// to the byte at `+0x680` of the player (when `set` is non-zero) or removes
/// them (when zero) and passes the result to
/// `PlayerCharacter::SetControlsDisabled` (Xbox PDB).
const PLAYER_CHANGE_CONTROL_BITS: u32 = 0x0095_f530;
/// `PlayerCharacter::GetCurrentTargetList` (Xbox PDB), `thiscall` on the
/// player: the head node of its current target list, or 0.
const PLAYER_GET_CURRENT_TARGET_LIST: u32 = 0x0095_2ba0;
/// `TESQuestTarget::GetReference` (Xbox PDB), `thiscall` (`which`, 0 or 1).
const QUEST_TARGET_GET_REFERENCE: u32 = 0x0061_01b0;
/// `VATS::GetCount` (the engine map's name; the body walks a node list and
/// counts the nodes whose data pointer is non-null).
const LIST_COUNT_NON_EMPTY: u32 = 0x005a_e380;
/// `TESIdleManager::GetIdleToPlay` (Xbox PDB), `thiscall` on the idle
/// manager (`actor, word`).
const GET_IDLE_TO_PLAY: u32 = 0x0060_0950;
/// `TESForm::GetFormByEditorID` (Xbox PDB), `cdecl` (`text`).
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
/// `Animation::SpecialIdleDonePlaying` (Xbox PDB), `thiscall`.
const SPECIAL_IDLE_DONE_PLAYING: u32 = 0x0049_85f0;
/// `thiscall` (unnamed): the object the pointer at `+0x18` of the argument
/// points to.
const OBJECT_AT_18: u32 = 0x0049_0e40;
/// `thiscall` (unnamed): the dword at `+0x2c`.
const WORD_AT_2C: u32 = 0x0055_b980;
/// `thiscall` (the engine map calls it `D3DTexture_LockRect`, a name
/// identical-code folding put on it): the dword at `+0x24`.
const WORD_AT_24: u32 = 0x0059_bb30;
/// `thiscall` (unnamed): the byte at `+4` of a form, its form type.
const FORM_GET_TYPE: u32 = 0x0040_1170;
/// `thiscall` on a string object (unnamed): constructs an empty string.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// `thiscall` on a string object (unnamed; `text, 0`): assigns the text.
const STRING_ASSIGN: u32 = 0x0040_37f0;
/// `thiscall` on a string object (unnamed): destroys it.
const STRING_DESTROY: u32 = 0x0040_37d0;
/// `cdecl` formatter (unnamed; `string, format, ...`): formats into the
/// string object.
const STRING_FORMAT: u32 = 0x0040_6f60;

/// RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const RTTI_TES_FORM: u32 = 0x0118_3028;
/// RTTI type descriptor of `TESIdleForm` (`.?AVTESIdleForm@@`).
const RTTI_TES_IDLE_FORM: u32 = 0x0118_6a18;
/// RTTI type descriptor of `BGSCameraPath` (`.?AVBGSCameraPath@@`).
const RTTI_BGS_CAMERA_PATH: u32 = 0x0118_c268;

/// Pointer to the idle manager (`TESIdleManager`).
const IDLE_MANAGER: u32 = 0x011c_b6a0;
/// Pointer to the player (`PlayerCharacter`).
const PLAYER: u32 = 0x011d_ea3c;
/// Pointer to the camera path `PlayVATSCameras` queues for the next VATS
/// playback.
const QUEUED_VATS_CAMERA_PATH: u32 = 0x011f_21c0;

/// Form type number the form a quest target's load door holds at `+0x20`
/// must have for the door to be described (the class is not confirmed).
const FORM_TYPE_LOAD_DOOR: u32 = 0x1c;
/// Offset in an animation of the pointer `start_idle` reads first.
const ANIMATION_POINTER_128: u32 = 0x128;
/// Offset in an animation of the pointer `start_idle` examines when a
/// special idle is playing.
const ANIMATION_POINTER_124: u32 = 0x124;

/// `"Picked Idle '%s' (%08X) file: %s"`
const FORMAT_PICKED_IDLE: u32 = 0x0103_b478;
/// `"PlayIdle found '%s' (%08X) file: %s"`
const FORMAT_PLAY_IDLE_FOUND: u32 = 0x0103_b49c;
/// `"PlayVATSCameras '%s' not found."`
const FORMAT_VATS_NOT_FOUND: u32 = 0x0103_b4c0;
/// `"PlayVATSCameras '%s' queued for next VATS playback."`
const FORMAT_VATS_QUEUED: u32 = 0x0103_b4e0;
/// `"No active quest"`
const MSG_NO_ACTIVE_QUEST: u32 = 0x0103_b514;
/// `"Target %d:  Reference: %s, load door: %s"`
const FORMAT_TARGET: u32 = 0x0103_b524;
/// `"%s (%08X) (carrying %s (%08X))"`
const FORMAT_CARRYING: u32 = 0x0103_b550;
/// `"%s (%08X)"`
const FORMAT_NAME_AND_ID: u32 = 0x0103_b570;
/// `"Same cell/exterior"`
const TEXT_SAME_CELL: u32 = 0x0103_b57c;
/// `"%d current targets"`
const FORMAT_CURRENT_TARGETS: u32 = 0x0103_b590;
/// `"No current targets"`
const MSG_NO_CURRENT_TARGETS: u32 = 0x0103_b5a4;
/// `"Active quest: %s"`
const FORMAT_ACTIVE_QUEST: u32 = 0x0103_b5b8;

/// Size of the string objects the game keeps on its stack in
/// `ShowQuestTargets` (the eight bytes between the neighbouring locals).
const STRING_OBJECT_SIZE: u32 = 8;
/// Size of the stack buffer the editor ID commands parse their text into.
const TEXT_BUFFER_SIZE: u32 = 0x200;

/// The bit each of the seven flags of the player controls commands sets, in
/// the order the flags are parsed.
const CONTROL_BITS: [u32; 7] = [1, 4, 8, 0x10, 2, 0x20, 0x40];

/// Parses the seven flags of the player controls commands (initialised to
/// `init`) and combines the non-zero ones into the control mask; `None`
/// when the parameters do not parse.
fn parse_control_mask(e: &mut Engine, a: ScriptArgs, init: [u32; 7]) -> Option<u32> {
    let flags = parse_into(e, a, init)?;
    let mut mask = 0;
    for (flag, bit) in flags.iter().zip(CONTROL_BITS) {
        if *flag != 0 {
            mask |= bit;
        }
    }
    Some(mask)
}

/// What `PickIdle` and `PlayIdle` do once they hold an actor (with a saved
/// process) and the idle form: unless the actor's animation is busy with a
/// special idle (or already runs this idle), the process is told to play
/// the idle (slot `0x71c`, then slot `0x614` with `0x80`); with the echo
/// flag set `message` is printed with the idle's editor ID, form ID and
/// file.
fn start_idle(e: &mut Engine, actor: u32, idle: u32, message: u32) {
    // The actor's animation (virtual slot 0x1e4).
    let animation = e.vcall(actor, 0x1e4, &args![]).u32();
    if animation == 0 {
        return;
    }
    // Busy while a special idle is still playing ...
    let mut busy = !e.call(SPECIAL_IDLE_DONE_PLAYING, &args![animation]).bool();
    let pointer_128 = animation + ANIMATION_POINTER_128;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_128)) != 0 {
        let current = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_128));
        // ... and nothing happens when this idle is the one already held.
        if e.call(WORD_AT_2C, &args![current]).u32() == idle {
            return;
        }
    }
    let pointer_124 = animation + ANIMATION_POINTER_124;
    if busy && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_124)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_124));
        // Still busy only when the held object has the value 3 and the
        // object two steps behind it is absent or has a non-zero `+0x24`.
        busy = if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, held)) == 3 {
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_124));
            if e.call(OBJECT_AT_18, &args![held]).u32() == 0 {
                true
            } else {
                let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_124));
                let inner = e.call(OBJECT_AT_18, &args![held]).u32();
                e.call(WORD_AT_24, &args![inner]).u32() != 0
            }
        } else {
            false
        };
    }
    if busy {
        return;
    }
    if saved_acquire_object(e, actor) != 0 {
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x71c, &args![idle]);
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x614, &args![0x80u32]);
    }
    if super::echo_enabled(e) {
        // The sub-object at `+0x18` of the idle form answers slot 0x14 with
        // the file; the game asks for it before the form ID and editor ID.
        let file = e.vcall(idle + 0x18, 0x14, &args![]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle));
        let editor_id = e.vcall(idle, 0x130, &args![]).u32();
        console_print(e, &[message, editor_id, form_id, file]);
    }
}

/// The `ShowQuestTargets` description of one quest target, built in the two
/// string objects of the game's stack frame (`reference_text`,
/// `door_text`): the reference text (editor ID and form ID of what
/// `GetReference(1)` returns, with "carrying" what `GetReference(0)`
/// returns when they differ) and the load door text, printed with the
/// target's number.
fn show_quest_target(e: &mut Engine, item: u32, number: u32, reference_text: Ptr, door_text: Ptr) {
    e.call(STRING_CONSTRUCT, &args![reference_text]);
    e.call(STRING_CONSTRUCT, &args![door_text]);
    e.call(STRING_ASSIGN, &args![door_text, TEXT_SAME_CELL, 0u32]);
    let reference_a = e.call(QUEST_TARGET_GET_REFERENCE, &args![item, 0u32]).u32();
    let reference_b = e.call(QUEST_TARGET_GET_REFERENCE, &args![item, 1u32]).u32();
    if reference_b != 0 && reference_a != 0 {
        if reference_b == reference_a {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference_a));
            let editor_id = e.vcall(reference_a, 0x130, &args![]).u32();
            e.call(
                STRING_FORMAT,
                &args![reference_text, FORMAT_NAME_AND_ID, editor_id, form_id],
            );
        } else {
            let id_a = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference_a));
            let name_a = e.vcall(reference_a, 0x130, &args![]).u32();
            let id_b = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference_b));
            let name_b = e.vcall(reference_b, 0x130, &args![]).u32();
            e.call(
                STRING_FORMAT,
                &args![reference_text, FORMAT_CARRYING, name_b, id_b, name_a, id_a],
            );
        }
    }
    let door = typed_call!(FAMILY, 0x005c_bb70, c::fn_005cbb70(e, Ptr::new(item)));
    if door != 0 {
        let door_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
        if e.call(FORM_GET_TYPE, &args![door_form]).u32() == FORM_TYPE_LOAD_DOOR {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, door));
            let editor_id = e.vcall(door, 0x130, &args![]).u32();
            e.call(
                STRING_FORMAT,
                &args![door_text, FORMAT_NAME_AND_ID, editor_id, form_id],
            );
        }
    }
    let door_words = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, door_text));
    let reference_words = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, reference_text)
    );
    console_print(e, &[FORMAT_TARGET, number, reference_words, door_words]);
    e.call(STRING_DESTROY, &args![door_text]);
    e.call(STRING_DESTROY, &args![reference_text]);
}

// Typed from 005cad20
/// Parses seven flags (all preset to 1) and combines the non-zero ones into
/// a control mask (see [`CONTROL_BITS`]); calls
/// [`PLAYER_CHANGE_CONTROL_BITS`]`(player, 0, mask)`.
pub fn fn_005cad20(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(mask) = parse_control_mask(e, a, [1; 7]) else {
        return false;
    };
    let player = e.mem.u32(PLAYER);
    e.call(PLAYER_CHANGE_CONTROL_BITS, &args![player, 0u32, mask]);
    true
}

// Typed from 005cae30
/// Like [`fn_005cad20`] but only the first three flags are preset to 1 (the
/// other four to 0), and the call passes 1 as the first argument:
/// [`PLAYER_CHANGE_CONTROL_BITS`]`(player, 1, mask)`.
pub fn fn_005cae30(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(mask) = parse_control_mask(e, a, [1, 1, 1, 0, 0, 0, 0]) else {
        return false;
    };
    let player = e.mem.u32(PLAYER);
    e.call(PLAYER_CHANGE_CONTROL_BITS, &args![player, 1u32, mask]);
    true
}

// Typed from 005caf40
/// `Script::GetPlayerControlsDisabledFunction` (Xbox PDB): parses the seven
/// flags (all preset to 1), combines them into the control mask and returns
/// true after `Script::GetPlayerControlsDisabledConditionFunction(0, mask,
/// 0, result)`.
pub fn script_get_player_controls_disabled_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some(mask) = parse_control_mask(e, a, [1; 7]) else {
        return false;
    };
    e.call(
        GET_PLAYER_CONTROLS_DISABLED_CONDITION,
        &args![0u32, mask, 0u32, a.result],
    );
    true
}

// Typed from 005cb050
/// `Script::GetHeadingAngleFunction` (Xbox PDB): parses one reference
/// argument; without `thisObj` or without the argument the command
/// succeeds doing nothing, otherwise it returns
/// `Script::GetHeadingAngleConditionFunction(thisObj, argument, 0, result)`.
pub fn script_get_heading_angle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || target == 0 {
        return true;
    }
    e.call(
        GET_HEADING_ANGLE_CONDITION,
        &args![a.this_obj, target, 0u32, a.result],
    )
    .bool()
}

// Typed from 005cb0c0
/// `Script::PickIdleFunction` (Xbox PDB): when `thisObj` is an actor with a
/// saved process, asks the idle manager which idle to play
/// (`TESIdleManager::GetIdleToPlay(actor, process slot 0x128)`) and, when
/// there is one, starts it (see [`start_idle`]) with the "Picked Idle"
/// message. Always true.
pub fn script_pick_idle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = super::cast_to_actor(e, a.this_obj);
    if actor == 0 || saved_acquire_object(e, actor) == 0 {
        return true;
    }
    let process = saved_acquire_object(e, actor);
    let word = e.vcall(process, 0x128, &args![]).u32();
    let manager = e.mem.u32(IDLE_MANAGER);
    let idle = e.call(GET_IDLE_TO_PLAY, &args![manager, actor, word]).u32();
    if idle == 0 {
        return true;
    }
    start_idle(e, actor, idle, FORMAT_PICKED_IDLE);
    true
}

// Typed from 005cb2d0
/// `Script::PlayIdleFunction` (Xbox PDB): parses an editor ID (a stack
/// buffer of 512 bytes); when `thisObj` is an actor with a saved process and
/// the editor ID names an idle form (`TESIdleForm`), starts the idle (see
/// [`start_idle`]) with the "PlayIdle found" message. False only when the
/// text does not parse. The stack protector cookie is not translated.
pub fn script_play_idle_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = super::cast_to_actor(e, a.this_obj);
    e.with_stack(TEXT_BUFFER_SIZE, |e, buffer| {
        if !parse_text(e, a, buffer) {
            return false;
        }
        if actor == 0 || saved_acquire_object(e, actor) == 0 {
            return true;
        }
        let form = e.call(GET_FORM_BY_EDITOR_ID, &args![buffer]).u32();
        let idle = cast_form(e, form, RTTI_TES_FORM, RTTI_TES_IDLE_FORM);
        if idle != 0 {
            start_idle(e, actor, idle, FORMAT_PLAY_IDLE_FOUND);
        }
        true
    })
}

// Typed from 005cb580
/// `Script::PlayVATSCamerasFunction` (Xbox PDB): parses an editor ID (512
/// byte stack buffer) and stores the `BGSCameraPath` it names (or 0) in the
/// global camera path for the next VATS playback; with the echo flag it
/// says whether the path was found. False only when the text does not
/// parse. The stack protector cookie is not translated.
pub fn script_play_vats_cameras_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(TEXT_BUFFER_SIZE, |e, buffer| {
        if !parse_text(e, a, buffer) {
            return false;
        }
        let form = e.call(GET_FORM_BY_EDITOR_ID, &args![buffer]).u32();
        let path = cast_form(e, form, RTTI_TES_FORM, RTTI_BGS_CAMERA_PATH);
        e.mem.set_u32(QUEUED_VATS_CAMERA_PATH, path);
        if super::echo_enabled(e) {
            let format = if path == 0 {
                FORMAT_VATS_NOT_FOUND
            } else {
                FORMAT_VATS_QUEUED
            };
            console_print(e, &[format, buffer.addr()]);
        }
        true
    })
}

// Typed from 005cb660
/// The command that is `Script::IsWeaponOutConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb660(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_WEAPON_OUT_CONDITION)
}

// Typed from 005cb690
/// `Script::IsWeaponInListFunction` (Xbox PDB): parses one list argument
/// and returns `Script::IsWeaponInListConditionFunction(thisObj, list, 0,
/// result)` (no null check of `thisObj`).
pub fn script_is_weapon_in_list_function(e: &mut Engine, a: ScriptArgs) -> bool {
    one_argument_condition(e, a, IS_WEAPON_IN_LIST_CONDITION)
}

// Typed from 005cb6f0
/// The command that is `005a2a50(thisObj, 0, 0, result)`; true without a
/// call when there is no `thisObj`.
pub fn fn_005cb6f0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, STORE_ZERO_AND_TRUE)
}

// Typed from 005cb720
/// The command that is `Script::IsFacingUpConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb720(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_FACING_UP_CONDITION)
}

// Typed from 005cb750
/// The command that is `Script::IsLeftUpConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb750(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_LEFT_UP_CONDITION)
}

// Typed from 005cb780
/// The command that is `Script::GetKnockedStateConditionFunction(thisObj,
/// 0, 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb780(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, GET_KNOCKED_STATE_CONDITION)
}

// Typed from 005cb7b0
/// The command that is `Script::GetWeaponAnimTypeConditionFunction(thisObj,
/// 0, 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb7b0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, GET_WEAPON_ANIM_TYPE_CONDITION)
}

// Typed from 005cb7e0
/// `Script::IsWeaponSkillTypeFunction` (Xbox PDB): parses one argument;
/// without `thisObj` the command succeeds doing nothing, otherwise it
/// returns `Script::IsWeaponSkillTypeConditionFunction(thisObj, argument,
/// 0, result)`.
pub fn script_is_weapon_skill_type_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([skill]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    e.call(
        IS_WEAPON_SKILL_TYPE_CONDITION,
        &args![a.this_obj, skill, 0u32, a.result],
    )
    .bool()
}

// Typed from 005cb850
/// The command that is
/// `Script::GetCurrentAIPackageConditionFunction(thisObj, 0, 0, result)`;
/// true without a call when there is no `thisObj`.
pub fn fn_005cb850(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, GET_CURRENT_AI_PACKAGE_CONDITION)
}

// Typed from 005cb880
/// The command that is `Script::IsWaitingConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb880(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_WAITING_CONDITION)
}

// Typed from 005cb8b0
/// The command that is `Script::IsIdlePlayingConditionFunction(thisObj, 0,
/// 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cb8b0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_IDLE_PLAYING_CONDITION)
}

// Typed from 005cb8e0
/// `Script::ShowQuestTargetsFunction` (Xbox PDB): prints the player's
/// active quest ("Active quest: %s" with the quest's virtual slot `0x138`
/// text, or "No active quest"), then the number of current targets and, for
/// each target of the current target list, "Target %d:  Reference: %s, load
/// door: %s" (see [`show_quest_target`]). Always true. The compiler's
/// exception-unwinding frame is not translated; the command reads no
/// argument.
pub fn script_show_quest_targets_function(e: &mut Engine, _a: ScriptArgs) -> bool {
    let player = e.mem.u32(PLAYER);
    if typed_call!(FAMILY, 0x005c_bb50, c::fn_005cbb50(e, Ptr::new(player))) == 0 {
        console_print(e, &[MSG_NO_ACTIVE_QUEST]);
        return true;
    }
    let quest = typed_call!(FAMILY, 0x005c_bb50, c::fn_005cbb50(e, Ptr::new(player)));
    let quest_name = e.vcall(quest, 0x138, &args![]).u32();
    console_print(e, &[FORMAT_ACTIVE_QUEST, quest_name]);
    let mut list = e.call(PLAYER_GET_CURRENT_TARGET_LIST, &args![player]).u32();
    if list == 0 {
        console_print(e, &[MSG_NO_CURRENT_TARGETS]);
    } else {
        let count = e.call(LIST_COUNT_NON_EMPTY, &args![list]).u32();
        console_print(e, &[FORMAT_CURRENT_TARGETS, count]);
    }
    let mut number = 1;
    while list != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(slot);
        list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
        e.with_stack(STRING_OBJECT_SIZE, |e, reference_text| {
            e.with_stack(STRING_OBJECT_SIZE, |e, door_text| {
                show_quest_target(e, item, number, reference_text, door_text);
            });
        });
        number += 1;
    }
    true
}
