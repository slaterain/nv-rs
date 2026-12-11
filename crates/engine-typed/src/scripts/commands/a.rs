//! The first batch of `tesscriptfunctions_p4`: `005c8450` to `005c9cf0` (the condition-function
//! twins, the map marker, target, HDR and debug axis commands) and `005ca4f0`.

use super::{
    cast_to_actor, console_print, one_argument_condition, parse_into, plain_condition,
    saved_acquire_object, ScriptArgs,
};
use crate::scripts::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `Script::GetDispositionConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, actor, 0, result`).
const GET_DISPOSITION_CONDITION: u32 = 0x0059_fdb0;
/// `Script::GetRandomPercentConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, 0, 0, result`).
const GET_RANDOM_PERCENT_CONDITION: u32 = 0x005a_0040;
/// `Script::GetLevelConditionFunction` (Xbox PDB), same arguments.
const GET_LEVEL_CONDITION: u32 = 0x005a_00c0;
/// `Script::GetArmorRatingConditionFunction` (Xbox PDB), same arguments.
const GET_ARMOR_RATING_CONDITION: u32 = 0x005a_0150;
/// `Script::GetDeadCountConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, form, 0, result`).
const GET_DEAD_COUNT_CONDITION: u32 = 0x005a_01f0;
/// `Script::GetAlertConditionFunction` (Xbox PDB), same arguments as
/// [`GET_RANDOM_PERCENT_CONDITION`].
const GET_ALERT_CONDITION: u32 = 0x005a_0260;
/// A condition function (`thisObj, 0, 0, result`) that stores a whole
/// number as a `double`.
const STORE_WHOLE_NUMBER: u32 = 0x005a_4340;

/// `Actor::SetAlert` (Xbox PDB), `thiscall` (`bool`).
const ACTOR_SET_ALERT: u32 = 0x008a_5e40;
/// `Actor::SetLookAtTarget` (Xbox PDB), `thiscall` (the three words of a
/// point passed by value).
const ACTOR_SET_LOOK_AT_TARGET: u32 = 0x008b_3cd0;
/// `Actor::ClearLookAtTarget` (Xbox PDB), `thiscall`.
const ACTOR_CLEAR_LOOK_AT_TARGET: u32 = 0x008b_3d30;
/// `this + 0x44`: the extra data list of a reference.
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
/// `ExtraDataList::SetItemDropper` (Xbox PDB), `thiscall` (`reference`).
const SET_ITEM_DROPPER: u32 = 0x0041_9dc0;
/// `TESObjectREFR::SetTargeted` (Xbox PDB), `thiscall` (`bool`).
const SET_TARGETED: u32 = 0x0056_4db0;
/// `TESObjectREFR::GetMapMarkerData` (Xbox PDB), `thiscall`.
const GET_MAP_MARKER_DATA: u32 = 0x0056_9060;
/// `MapMarkerData::GetVisible` (Xbox PDB), `thiscall`.
const MAP_MARKER_GET_VISIBLE: u32 = 0x0043_8ed0;
/// `MapMarkerData::GetTravelLoc` (Xbox PDB), `thiscall`.
const MAP_MARKER_GET_TRAVEL_LOC: u32 = 0x0043_8ef0;
/// `MapMarkerData::SetVisible` (Xbox PDB), `thiscall` (`bool`).
const MAP_MARKER_SET_VISIBLE: u32 = 0x0044_de40;
/// `MapMarkerData::SetTravelLoc` (Xbox PDB), `thiscall` (`bool`).
const MAP_MARKER_SET_TRAVEL_LOC: u32 = 0x0044_de80;
/// `*(this + 4)` of a string global: its text (`thiscall`).
const BS_STRING_TEXT: u32 = 0x0040_3df0;
/// Interface message with icon (`cdecl`: `text, 0, icon path, sound, float,
/// 0`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// `thiscall` on the object `005c9740` parsed (`1`); it walks a list at
/// `+8` of the object and updates each entry (unnamed, no unit).
const WALK_LIST_AND_UPDATE: u32 = 0x0060_c950;
/// `fabs` of a `float` argument, result in `ST0`.
const FLOAT_ABS: u32 = 0x0040_8840;
/// The image space manager singleton getter (loads the global `011f91ac`).
const GET_IMAGE_SPACE_MANAGER: u32 = 0x004e_3270;
/// `thiscall` on the image space manager (`index`): the effect with that
/// index; the HDR commands ask for index 1, the HDR effect.
const IMAGE_SPACE_GET_EFFECT: u32 = 0x004e_bbc0;
/// `operator new` (`size`), `cdecl`.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `Ni` allocator (`size`), `cdecl`.
const NI_ALLOC: u32 = 0x00aa_13e0;
/// `_vector_constructor_iterator_` (`array, element size, count,
/// constructor`), `stdcall`; the constructor is called on each element.
const VECTOR_CONSTRUCT_ITERATOR: u32 = 0x0040_1050;
/// The default `NiPoint3` constructor passed to the iterator (a function
/// returning `this`).
const NI_POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
/// The default `NiColorA` constructor passed to the iterator.
const NI_COLOR_A_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
/// `NiColorA::NiColorA(r, g, b, a)`, `thiscall`: returns `this`.
const NI_COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `NiLines::NiLines` (Xbox PDB), `thiscall` (`vertex count, vertices,
/// colors, texture coordinates, texture sets, NBT method, connections`):
/// returns `this`.
const NI_LINES_CONSTRUCT: u32 = 0x00a7_46e0;
/// Copies an `NiPoint3` into `this + 0x58` (the local translation of an
/// `NiAVObject`; `thiscall`, `RET 4`).
const SET_TRANSLATE: u32 = 0x0044_0460;
/// `TES::AddTempDebugObject` (Xbox PDB), `thiscall` on the `TES` singleton
/// (`object, seconds`).
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;

/// Pointer to the `TES` singleton.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// Global `float`: the sunlight dimmer HDR value (`fSunlightDimmer`).
const HDR_SUNLIGHT_DIMMER: u32 = 0x011f_9190;
/// Global `float`: the luminance ramp (`Lum Ramp`).
const HDR_LUM_RAMP: u32 = 0x011a_d87c;
/// Global `float`: `fGrassDimmer`.
const HDR_GRASS_DIMMER: u32 = 0x011f_9188;
/// Global `float`: `fTreeDimmer`.
const HDR_TREE_DIMMER: u32 = 0x011f_918c;
/// `float` the message commands pass as the sound volume.
const MESSAGE_VOLUME: u32 = 0x0101_62c0;
/// `10.0f`: the default half length of the debug axes.
const DEFAULT_AXIS_LENGTH: u32 = 0x0101_7b78;
/// `20.0f`: seconds a debug object stays.
const DEBUG_OBJECT_SECONDS: u32 = 0x0101_7868;
/// `0.5` (`double`).
const HALF: u32 = 0x0101_1588;
/// The string global whose text the map marker message shows.
const MAP_MARKER_MESSAGE: u32 = 0x011d_4768;

/// The map marker message's icon path (a text in the exe's data).
const ICON_MAP: u32 = 0x0103_b30c;
/// `"UIPopUpMapMarkerAdded"`
const SOUND_MAP_MARKER_ADDED: u32 = 0x0103_b340;
/// `"Current HDR Params:"`
const MSG_HDR_PARAMS: u32 = 0x0103_b464;
/// `"SISG:"`
const MSG_SISG: u32 = 0x0103_b45c;
/// `"    iNumBlurpasses: %d fBlurRadius: %f"`
const FORMAT_BLUR: u32 = 0x0103_b434;
/// `"    fBrightClamp: %f fBrightScale: %f"`
const FORMAT_BRIGHT: u32 = 0x0103_b40c;
/// `"SSP:"`
const MSG_SSP: u32 = 0x0103_b404;
/// `"    fSunlightDimmer: %f Lum Ramp: %f"`
const FORMAT_SUNLIGHT: u32 = 0x0103_b3dc;
/// `"SHP:"`
const MSG_SHP: u32 = 0x0103_b3d4;
/// `"    fEyeAdaptSpeed: %f fEmissiveHDRMult: %f"`
const FORMAT_EYE_ADAPT: u32 = 0x0103_b3a8;
/// `"    fTreeDimmer: %f fGrassDimmer: %f"`
const FORMAT_DIMMERS: u32 = 0x0103_b380;
/// `"    fUpperLUMClamp: %f fTargetLUM: %f"`
const FORMAT_LUM: u32 = 0x0103_b358;

/// Copies `words` 32-bit words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 005c8450
/// `Script::GetDisposition` (Xbox PDB): parses one actor argument and
/// returns `Script::GetDispositionConditionFunction(thisObj, actor, 0,
/// result)`.
pub fn script_get_disposition(e: &mut Engine, a: ScriptArgs) -> bool {
    one_argument_condition(e, a, GET_DISPOSITION_CONDITION)
}

// Typed from 005c84b0
/// The `GetRandomPercent` command:
/// `Script::GetRandomPercentConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005c84b0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_RANDOM_PERCENT_CONDITION)
}

// Typed from 005c84d0
/// The `GetLevel` command: `Script::GetLevelConditionFunction(thisObj, 0, 0,
/// result)`.
pub fn fn_005c84d0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_LEVEL_CONDITION)
}

// Typed from 005c84f0
/// The `GetArmorRating` command:
/// `Script::GetArmorRatingConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005c84f0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_ARMOR_RATING_CONDITION)
}

// Typed from 005c8510
/// `Script::ModDisposition` (Xbox PDB): parses an actor argument and an
/// integer; when `thisObj` is an actor and the argument is given, calls
/// virtual slot `0x460` of the actor (`actor argument, (float) amount`) and
/// returns `Script::GetDispositionConditionFunction(thisObj, actor, 0,
/// result)`. False when the arguments do not parse or either is missing.
pub fn script_mod_disposition(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, amount]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 || target == 0 {
        return false;
    }
    e.vcall(actor, 0x460, &args![target, amount as i32 as f32]);
    e.call(
        GET_DISPOSITION_CONDITION,
        &args![a.this_obj, target, 0u32, a.result],
    )
    .bool()
}

// Typed from 005c85c0
/// `Script::GetDeadCount` (Xbox PDB): parses one form argument and returns
/// `Script::GetDeadCountConditionFunction(thisObj, form, 0, result)`.
pub fn script_get_dead_count(e: &mut Engine, a: ScriptArgs) -> bool {
    one_argument_condition(e, a, GET_DEAD_COUNT_CONDITION)
}

// Typed from 005c8620
/// `Script::ShowMap` (Xbox PDB): parses a map marker reference and a flag.
/// A reference that has map marker data is made visible (and marked
/// changed when it was not), its virtual slot `0x48` called with
/// `0x80000000`; with the flag set its travel location is enabled the same
/// way. When anything changed the "map marker added" message is shown with
/// its icon and sound. `*result` is 1.0.
pub fn script_show_map(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([marker, travel]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let mut changed = false;
    if marker != 0 && e.call(GET_MAP_MARKER_DATA, &args![marker]).u32() != 0 {
        let data = e.call(GET_MAP_MARKER_DATA, &args![marker]).u32();
        if !e.call(MAP_MARKER_GET_VISIBLE, &args![data]).bool() {
            changed = true;
        }
        let data = e.call(GET_MAP_MARKER_DATA, &args![marker]).u32();
        e.call(MAP_MARKER_SET_VISIBLE, &args![data, 1u32]);
        e.vcall(marker, 0x48, &args![0x8000_0000u32]);
        if travel != 0 {
            let data = e.call(GET_MAP_MARKER_DATA, &args![marker]).u32();
            if !e.call(MAP_MARKER_GET_TRAVEL_LOC, &args![data]).bool() {
                changed = true;
            }
            let data = e.call(GET_MAP_MARKER_DATA, &args![marker]).u32();
            e.call(MAP_MARKER_SET_TRAVEL_LOC, &args![data, 1u32]);
        }
    }
    if changed {
        let text = e.call(BS_STRING_TEXT, &args![MAP_MARKER_MESSAGE]).u32();
        let volume: f32 = e.global(MESSAGE_VOLUME);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, ICON_MAP, SOUND_MAP_MARKER_ADDED, volume, 0u32],
        );
    }
    e.mem.set_f64(a.result.addr(), 1.0);
    true
}

// Typed from 005c9670
/// `Script::SetAlertFunction` (Xbox PDB): parses an integer and, when
/// `thisObj` is an actor, sets its alert state to "the integer is positive"
/// (`Actor::SetAlert`).
pub fn script_set_alert_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([alert]) = parse_into(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = cast_to_actor(e, a.this_obj);
        if actor != 0 {
            e.call(ACTOR_SET_ALERT, &args![actor, (alert as i32) > 0]);
        }
    }
    true
}

// Typed from 005c9700
/// The `GetAlert` command: `Script::GetAlertConditionFunction(thisObj, 0, 0,
/// result)`.
pub fn fn_005c9700(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_ALERT_CONDITION)
}

// Typed from 005c9720
/// A command that is the condition function at `005a4340(thisObj, 0, 0,
/// result)`.
pub fn fn_005c9720(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, STORE_WHOLE_NUMBER)
}

// Typed from 005c9740
/// Parses one object argument and calls `0060c950(object, 1)` on it, without
/// a null check.
pub fn fn_005c9740(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object]) = parse_into(e, a, [0]) else {
        return false;
    };
    e.call(WALK_LIST_AND_UPDATE, &args![object, 1u32]);
    true
}

// Typed from 005c9790
/// Parses a target reference and a flag. When `thisObj` is an actor with a
/// process (`GetSavedAcquireObject`) and the target is given: with the flag
/// zero the process is told about the target (slot `0x62c`) and the actor's
/// extra data list records it as item dropper; otherwise the actor looks at
/// the target's position (virtual slot `0x1f4`, `Actor::SetLookAtTarget`),
/// the process is told (slot `0x7ac`) and the target is marked targeted.
/// Either way the actor's virtual slot `0x48` is then called with
/// `0x80000000`.
pub fn fn_005c9790(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, look]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() || target == 0 {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 || saved_acquire_object(e, actor) == 0 {
        return true;
    }
    if look == 0 {
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x62c, &args![target]);
        let extra_list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
        e.call(SET_ITEM_DROPPER, &args![extra_list, target]);
    } else {
        let position = e.vcall(target, 0x1f4, &args![]).u32();
        let (x, y, z) = (
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        );
        e.call(ACTOR_SET_LOOK_AT_TARGET, &args![actor, x, y, z]);
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x7ac, &args![target]);
        e.call(SET_TARGETED, &args![target, 1u32]);
    }
    e.vcall(actor, 0x48, &args![0x8000_0000u32]);
    true
}

// Typed from 005c98e0
/// Undoes [`fn_005c9790`] for `thisObj` when it is an actor: clears the item
/// dropper of its extra data list and, when it has a process, tells it
/// (slot `0x648` with 1), clears the look-at target and tells the process
/// again (slot `0x7ac` with 0).
pub fn fn_005c98e0(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    let extra_list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
    e.call(SET_ITEM_DROPPER, &args![extra_list, 0u32]);
    if saved_acquire_object(e, actor) != 0 {
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x648, &args![1u32]);
        e.call(ACTOR_CLEAR_LOOK_AT_TARGET, &args![actor]);
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x7ac, &args![0u32]);
    }
    true
}

// Typed from 005c9980
/// Parses two floats and stores their absolute values in the HDR globals
/// `fSunlightDimmer` (`011f9190`) and the luminance ramp (`011ad87c`).
pub fn fn_005c9980(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([sunlight, ramp]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let value = e.call(FLOAT_ABS, &args![f32::from_bits(sunlight)]).f32();
    e.set_global(HDR_SUNLIGHT_DIMMER, value);
    let value = e.call(FLOAT_ABS, &args![f32::from_bits(ramp)]).f32();
    e.set_global(HDR_LUM_RAMP, value);
    true
}

// Typed from 005c9a00
/// `Script::PrintHDRParamFunction` (Xbox PDB): prints the current HDR
/// parameters to the console, one line per group, reading the effect's
/// values through the accessors below and the four globals.
///
/// The blur line is printed with one `double` for a format that has `%d`
/// and `%f` (the game's own quirk); it is passed on unchanged.
pub fn script_print_hdr_param_function(e: &mut Engine) -> bool {
    let manager = e.call(GET_IMAGE_SPACE_MANAGER, &args![]).ptr::<()>();
    console_print(e, &args![MSG_HDR_PARAMS]);
    console_print(e, &args![MSG_SISG]);
    let blur_radius = typed_call!(FAMILY, 0x005c_9b70, fn_005c9b70(e, manager));
    console_print(e, &args![FORMAT_BLUR, f64::from(blur_radius)]);
    let bright_scale = typed_call!(FAMILY, 0x005c_9bf0, fn_005c9bf0(e, manager));
    let bright_clamp = typed_call!(FAMILY, 0x005c_9bb0, fn_005c9bb0(e, manager));
    console_print(
        e,
        &args![
            FORMAT_BRIGHT,
            f64::from(bright_clamp),
            f64::from(bright_scale)
        ],
    );
    console_print(e, &args![MSG_SSP]);
    let sunlight_dimmer: f32 = e.global(HDR_SUNLIGHT_DIMMER);
    let lum_ramp: f32 = e.global(HDR_LUM_RAMP);
    console_print(
        e,
        &args![
            FORMAT_SUNLIGHT,
            f64::from(sunlight_dimmer),
            f64::from(lum_ramp)
        ],
    );
    console_print(e, &args![MSG_SHP]);
    let emissive_mult = typed_call!(FAMILY, 0x005c_9b30, fn_005c9b30(e, manager));
    let eye_adapt_speed = typed_call!(FAMILY, 0x005c_9c30, fn_005c9c30(e, manager));
    console_print(
        e,
        &args![
            FORMAT_EYE_ADAPT,
            f64::from(eye_adapt_speed),
            f64::from(emissive_mult)
        ],
    );
    let grass_dimmer: f32 = e.global(HDR_GRASS_DIMMER);
    let tree_dimmer: f32 = e.global(HDR_TREE_DIMMER);
    console_print(
        e,
        &args![
            FORMAT_DIMMERS,
            f64::from(tree_dimmer),
            f64::from(grass_dimmer)
        ],
    );
    let target_lum = typed_call!(FAMILY, 0x005c_9c70, fn_005c9c70(e, manager));
    let upper_lum_clamp = typed_call!(FAMILY, 0x005c_9cb0, fn_005c9cb0(e, manager));
    console_print(
        e,
        &args![
            FORMAT_LUM,
            f64::from(upper_lum_clamp),
            f64::from(target_lum)
        ],
    );
    true
}

/// The HDR effect of the image space manager (`005c9b30`'s and its
/// siblings' first step).
fn hdr_effect(e: &mut Engine, manager: Ptr) -> Ptr {
    e.call(IMAGE_SPACE_GET_EFFECT, &args![manager, 1u32]).ptr()
}

/// `ImageSpaceEffectHDR::pfData[index]` (`pfData` at +0x6c, Xbox PDB).
fn hdr_data(e: &mut Engine, effect: Ptr, index: u32) -> f32 {
    let data = e.mem.u32(effect.addr() + 0x6c);
    e.mem.f32(data + 4 * index)
}

// Typed from 005c9b30
/// The emissive HDR multiplier (`HDR_EMISSIVE_MULT`) of the manager's HDR
/// effect.
pub fn fn_005c9b30(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9b50, fn_005c9b50(e, effect))
}

// Typed from 005c9b50
/// `ImageSpaceEffectHDR::pfData[HDR_EMISSIVE_MULT]` (index 3).
pub fn fn_005c9b50(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 3)
}

// Typed from 005c9b70
/// The HDR blur radius (`HDR_BLUR_RADIUS`) of the manager's HDR effect.
pub fn fn_005c9b70(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9b90, fn_005c9b90(e, effect))
}

// Typed from 005c9b90
/// `ImageSpaceEffectHDR::pfData[HDR_BLUR_RADIUS]` (index 1).
pub fn fn_005c9b90(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 1)
}

// Typed from 005c9bb0
/// The HDR bright clamp (`HDR_BRIGHT_CLAMP`) of the manager's HDR effect.
pub fn fn_005c9bb0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9bd0, fn_005c9bd0(e, effect))
}

// Typed from 005c9bd0
/// `ImageSpaceEffectHDR::pfData[HDR_BRIGHT_CLAMP]` (index 7).
pub fn fn_005c9bd0(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 7)
}

// Typed from 005c9bf0
/// The HDR bright scale (`HDR_BRIGHT_SCALE`) of the manager's HDR effect.
pub fn fn_005c9bf0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c10, fn_005c9c10(e, effect))
}

// Typed from 005c9c10
/// `ImageSpaceEffectHDR::pfData[HDR_BRIGHT_SCALE]` (index 6).
pub fn fn_005c9c10(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 6)
}

// Typed from 005c9c30
/// The HDR eye adapt speed (`HDR_EYE_ADAPT_SPEED`) of the manager's HDR
/// effect.
pub fn fn_005c9c30(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c50, fn_005c9c50(e, effect))
}

// Typed from 005c9c50
/// `ImageSpaceEffectHDR::pfData[HDR_EYE_ADAPT_SPEED]` (index 0).
pub fn fn_005c9c50(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 0)
}

// Typed from 005c9c70
/// The HDR target luminance (`HDR_TARGET_LUM`) of the manager's HDR
/// effect.
pub fn fn_005c9c70(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c90, fn_005c9c90(e, effect))
}

// Typed from 005c9c90
/// `ImageSpaceEffectHDR::pfData[HDR_TARGET_LUM]` (index 4).
pub fn fn_005c9c90(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 4)
}

// Typed from 005c9cb0
/// The HDR upper luminance clamp (`HDR_UPPER_LUM_CLAMP`) of the manager's
/// HDR effect.
pub fn fn_005c9cb0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9cd0, fn_005c9cd0(e, effect))
}

// Typed from 005c9cd0
/// `ImageSpaceEffectHDR::pfData[HDR_UPPER_LUM_CLAMP]` (index 5).
pub fn fn_005c9cd0(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 5)
}

// Typed from 005c9cf0
/// Debug command: draws three yellow axis lines (an `NiLines` of six
/// vertices, +-length along each axis, with the connection flags
/// `1 0 1 0 1 0`) at the position of `thisObj` (virtual slot `0x1f4`) for
/// 20 seconds (`TES::AddTempDebugObject`). The half length is 10.0, or half
/// the radius of the world bound of the reference's 3D (virtual slot
/// `0x1d0`) when that is smaller. Does nothing without a reference.
pub fn fn_005c9cf0(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    let mut length: f32 = e.global(DEFAULT_AXIS_LENGTH);
    if e.vcall(this, 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(this, 0x1d0, &args![]).u32();
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        let radius = typed_call!(
            FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, Ptr::new(bound))
        );
        let half: f64 = e.global(HALF);
        #[allow(clippy::cast_possible_truncation)] // The product stored as a float.
        let half_radius = (radius * half) as f32;
        // `FCOMPP`/`TEST AH,0x41`/`JNZ`: the default is kept unless it is greater;
        // an unordered comparison keeps it too (005c9d73).
        if length > half_radius {
            length = half_radius;
        }
    }

    // Six `NiPoint3` vertices, six `NiColorA` colors and six connection
    // bytes.
    let vertices = e.call(OPERATOR_NEW, &args![0x48u32]).u32();
    if vertices != 0 {
        e.call(
            VECTOR_CONSTRUCT_ITERATOR,
            &args![vertices, 0xcu32, 6u32, NI_POINT3_DEFAULT_CONSTRUCT],
        );
    }
    let colors = e.call(OPERATOR_NEW, &args![0x60u32]).u32();
    if colors != 0 {
        e.call(
            VECTOR_CONSTRUCT_ITERATOR,
            &args![colors, 0x10u32, 6u32, NI_COLOR_A_DEFAULT_CONSTRUCT],
        );
    }
    let connections = e.call(OPERATOR_NEW, &args![6u32]).u32();
    for (i, flag) in [1u8, 0, 1, 0, 1, 0].into_iter().enumerate() {
        e.mem.set_u8(connections + super::index(i), flag);
    }

    for i in 0..6 {
        e.with_stack(0x10, |e, temp| {
            let color = e
                .call(
                    NI_COLOR_A_CONSTRUCT,
                    &args![temp, 1.0f32, 1.0f32, 0.0f32, 1.0f32],
                )
                .u32();
            copy_words(e, colors + 0x10 * i, color, 4);
        });
    }

    let points = [
        (-length, 0.0f32, 0.0f32),
        (length, 0.0, 0.0),
        (0.0, -length, 0.0),
        (0.0, length, 0.0),
        (0.0, 0.0, -length),
        (0.0, 0.0, length),
    ];
    for (i, (x, y, z)) in points.into_iter().enumerate() {
        e.with_stack(0xc, |e, temp| {
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, temp, x, y, z)
            );
            copy_words(e, vertices + 0xc * super::index(i), point, 3);
        });
    }

    let storage = e.call(NI_ALLOC, &args![0xc4u32]).u32();
    let lines = if storage == 0 {
        0
    } else {
        e.call(
            NI_LINES_CONSTRUCT,
            &args![
                storage,
                6u32,
                vertices,
                colors,
                0u32,
                1u32,
                0u32,
                connections
            ],
        )
        .u32()
    };
    let position = e.vcall(this, 0x1f4, &args![]).u32();
    e.call(SET_TRANSLATE, &args![lines, position]);
    let seconds: f32 = e.global(DEBUG_OBJECT_SECONDS);
    let tes = e.global::<u32>(TES_SINGLETON);
    e.call(ADD_TEMP_DEBUG_OBJECT, &args![tes, lines, seconds]);
    true
}

// Typed from 005ca4f0
/// Whether the pointer stored at `this` is non-null.
pub fn fn_005ca4f0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) != 0
}
