//! The script command bodies of `tesscriptfunctions_p6.rs` from `005d21e0` to `005d4af0`: the
//! commands, their echoes and the small helpers between them, typed as members of the scripts
//! family. The water shader commands are in [`super::water`].
//!
//! A body is `cdecl`: the eight stack words ([`ScriptArgs`]), the result in `AL`. The bodies hand
//! their arguments to `Script::ParseParameters` (`005accb0`, by address) and read the game's
//! globals at their addresses. Every callee stays by address except the family's own typed ones.
//!
//! **Threads and floats.** The commands run where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`): the doubles are computed as the translation does and
//! rounded where it stores a float.

use super::run::{list_is_empty, list_item, list_next};
use super::FAMILY;
use crate::crt;
use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---- The eight words of a script command body -------------------------------------------

/// The eight stack words of a script command body (`cdecl`, in the order the caller pushes them:
/// the first is the one at `[ebp+8]`), as the translation's own type describes them: `this_obj` is
/// the reference the command runs on, `script_obj` the running script and `result` the `double` a
/// function-style command writes its value to; the rest are passed on to `Script::ParseParameters`.
#[derive(Clone, Copy, Debug)]
pub struct ScriptArgs {
    /// `[ebp+0x08]`.
    pub param_info: u32,
    /// `[ebp+0x0c]`.
    pub script_data: u32,
    /// `[ebp+0x10]`.
    pub this_obj: Ptr,
    /// `[ebp+0x14]`.
    pub containing_obj: Ptr,
    /// `[ebp+0x18]`.
    pub script_obj: Ptr,
    /// `[ebp+0x1c]`.
    pub event_list: u32,
    /// `[ebp+0x20]`.
    pub result: Ptr,
    /// `[ebp+0x24]`.
    pub opcode_offset: u32,
}

impl Arg for ScriptArgs {
    const WORDS: usize = 8;
    fn take(words: &[u32], i: &mut usize) -> Self {
        ScriptArgs {
            param_info: u32::take(words, i),
            script_data: u32::take(words, i),
            this_obj: Ptr::take(words, i),
            containing_obj: Ptr::take(words, i),
            script_obj: Ptr::take(words, i),
            event_list: u32::take(words, i),
            result: Ptr::take(words, i),
            opcode_offset: u32::take(words, i),
        }
    }
    fn put(self, out: &mut Vec<u32>) {
        self.param_info.put(out);
        self.script_data.put(out);
        self.this_obj.put(out);
        self.containing_obj.put(out);
        self.script_obj.put(out);
        self.event_list.put(out);
        self.result.put(out);
        self.opcode_offset.put(out);
    }
}

// ---- Callees (by exe address) -----------------------------------------------------------

/// `Script::ParseParameters` (Xbox PDB), `cdecl`, varargs.
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
/// The console print: format address first, `double` arguments take two words (`cdecl`).
const CONSOLE_PRINT: u32 = 0x0070_3c00;
/// `__RTDynamicCast` (`object, 0, source type, target type, 0`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
const RTTI_ACTOR: u32 = 0x0118_46d4;
/// RTTI type descriptor of `TESObject` (`.?AVTESObject@@`).
const RTTI_TES_OBJECT: u32 = 0x0118_3128;
/// RTTI type descriptor of `TESValueForm` (`.?AVTESValueForm@@`).
const RTTI_TES_VALUE_FORM: u32 = 0x0118_6b6c;

/// `thiscall` on a reference: the name of the reference (the full name of its base form).
const GET_REFERENCE_NAME: u32 = 0x0055_d520;
/// `thiscall` on a reference: its base form, `*(this + 0x20)`.
const GET_BASE_FORM_OF_REFERENCE: u32 = 0x0041_81e0;
/// `Actor::UpdateAlpha` (Xbox PDB), `thiscall`.
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
/// `thiscall` on a component of a form (`form + 0x18`): the length of the string at `this + 4`.
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
/// `ProcessLists` method (`00974b80`): removes a visual effect from a reference.
const PROCESS_LISTS_REMOVE_VISUAL_EFFECT: u32 = 0x0097_4b80;
/// `thiscall` on a stack slot (`value`): stores the value in the slot and, when it is not null,
/// calls `0040f6e0` on it.
const MODEL_KEY_CONSTRUCT: u32 = 0x0063_3c90;
/// `thiscall` on that slot: when it holds a non-null value, calls `0040c130` on it.
const MODEL_KEY_DESTRUCT: u32 = 0x0040_c110;
/// `ModelLoader::FindModel` (Xbox PDB), `thiscall` on the model loader (`path, key slot`): `AL`.
const MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
/// `ModelLoader::QueueModel` (Xbox PDB), `thiscall` (`path, 5, 0, 0, 1, 0, 0`).
const MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_4040;
/// Method of the cell unit (`00546b10`, `thiscall`, `-1, 0`).
const CELL_UPDATE: u32 = 0x0054_6b10;

/// `float` minimum (`cdecl`, `a, b`), result in `ST0`.
const FLOAT_MIN: u32 = 0x0040_ebd0;
/// `float` maximum (`cdecl`, `a, b`), result in `ST0`.
const FLOAT_MAX: u32 = 0x0040_4010;
/// `cdecl`, no arguments, result in `ST0`: a game setting's float (`011c36d8`).
const SETTING_FLOAT_A: u32 = 0x0040_df50;
/// `cdecl`, no arguments, result in `ST0`: a game setting's float (`011c3664`).
const SETTING_FLOAT_B: u32 = 0x0040_df70;
/// `cdecl` (`p, q, r, s, v`), result in `ST0`: `((v - r) / (s - r)) * (q - p) + p`.
const LERP: u32 = 0x004b_3ab0;

/// `MiscStatManager::ModVal` (Xbox PDB), `cdecl` (`stat id, amount`).
const MISC_STAT_MOD_VAL: u32 = 0x004d_5e10;
/// `ImageSpaceModifierInstanceForm::Trigger` (Xbox PDB), `cdecl` (`modifier, strength, 0`).
const IMAGE_SPACE_MODIFIER_TRIGGER: u32 = 0x0052_99a0;
/// `thiscall` on an actor base data block (`flag mask`): whether any bit of the mask is set in
/// the flags word `this + 4`.
const FLAGS_TEST: u32 = 0x0046_1580;
/// `ExtraDataList` method (`thiscall`, no arguments).
const EXTRA_DATA_LIST_CLEAR: u32 = 0x0042_16b0;
/// `ExtraDataList` method (`thiscall`, `flag`).
const EXTRA_DATA_LIST_SET: u32 = 0x0042_1600;
/// `ExtraDataList::RemoveSavedAnimation` (Xbox PDB), `thiscall`.
const EXTRA_DATA_LIST_REMOVE_SAVED_ANIMATION: u32 = 0x0042_2aa0;
/// `ExtraDataList::RemoveSavedHavokData` (Xbox PDB), `thiscall`.
const EXTRA_DATA_LIST_REMOVE_SAVED_HAVOK_DATA: u32 = 0x0042_2c20;
/// `thiscall` on a reference, no arguments (`0055f970`): unloads its 3D.
const REFERENCE_UNLOAD_3D: u32 = 0x0055_f970;
/// `thiscall` on a game setting: the address of its integer value.
const GET_SETTING_INTEGER: u32 = 0x0043_d4d0;
/// `cdecl`, no arguments: the global at `011df1a8`.
const GET_QUEUE_OWNER: u32 = 0x0045_37b0;
/// `cdecl` (`owner, 0x1156, reference, double`).
const SEND_REFERENCE_EVENT: u32 = 0x0087_a8b0;
/// `cdecl` (`object, block, callback`), `00c68ec0`.
const FOR_EACH_ENTITY: u32 = 0x00c6_8ec0;
/// `fastcall` on an entity (`006fa820`): `*this`, the key the lookup takes.
const ENTITY_KEY: u32 = 0x006f_a820;
/// `cdecl` (`table, key`): the object registered for the key, or 0.
const LOOKUP_BY_KEY: u32 = 0x0065_3270;
/// `fastcall` (`004ae750`): the character proxy of an object, or 0.
const GET_PROXY: u32 = 0x004a_e750;
/// `thiscall` on a proxy (`float`): sets its value.
const PROXY_SET_VALUE: u32 = 0x00ca_88c0;
/// `thiscall` on a proxy: its object.
const PROXY_GET_OBJECT: u32 = 0x00ca_86c0;
/// `thiscall` on a form (`flag`): sets or clears the form flag `0x100000`.
const FORM_SET_FLAG: u32 = 0x0048_4990;
/// `TESValueForm` method (`thiscall`, `value`): sets the value.
const VALUE_FORM_SET_VALUE: u32 = 0x0048_e960;
/// `cdecl` (`flag`): refreshes the barter menu.
const REFRESH_MENU: u32 = 0x0073_0690;
/// `Script::SetProcessScripts` (Xbox PDB), `cdecl` (`flag`).
const SET_PROCESS_SCRIPTS: u32 = 0x005a_c730;
/// `Script::GetProcessScripts` (Xbox PDB), `cdecl`: the flag.
const GET_PROCESS_SCRIPTS: u32 = 0x005a_c740;
/// `fastcall` on the data handler: `this + 0x118`, the quest list.
const DATA_HANDLER_QUEST_LIST: u32 = 0x0045_5600;
/// `thiscall` on a quest (`flag`): sets or clears the enabled bit.
const QUEST_SET_ENABLED: u32 = 0x0060_c9c0;
/// `thiscall` (`object, flag`) on a quest stage.
const QUEST_STAGE_SET_DONE: u32 = 0x0060_f4a0;
/// `thiscall` (`state`) on a quest target.
const QUEST_TARGET_SET_STATE: u32 = 0x005e_c5d0;
/// `TES::RunCellTest` (Xbox PDB), `thiscall` on the TES singleton (one word).
const TES_RUN_CELL_TEST: u32 = 0x0045_9ae0;
/// `ProcessLists::FlushNonPersistentActors` (Xbox PDB), `thiscall` on the process lists (`RET 4`:
/// the parsed value).
const PROCESS_LISTS_FLUSH_NON_PERSISTENT_ACTORS: u32 = 0x0097_6030;
/// `cdecl`, no arguments (`007043d0`): `AL`, whether the fog of war is on.
const FOG_OF_WAR_IS_ENABLED: u32 = 0x0070_43d0;
/// `cdecl` (`flag`; `00704420`): switches the fog of war.
const FOG_OF_WAR_SET: u32 = 0x0070_4420;
/// `cdecl` (`1`; `0079ffb0`), a function of the map menu unit.
const MAP_MENU_UPDATE_LOCAL_MAP: u32 = 0x0079_ffb0;
/// `cdecl` (`float`; `004dc2d0`): the renderer's value set.
const RENDERER_SET_VALUE: u32 = 0x004d_c2d0;
/// `ImageSpaceEffectHDR::ClearAdaptedLight` (Xbox PDB), `cdecl`, no arguments.
const IMAGE_SPACE_HDR_CLEAR_ADAPTED_LIGHT: u32 = 0x00ba_d4a0;
/// Method of the actor unit (`008c0ec0`, `thiscall`, `RET 0xC`: `actor, form, -1`); its
/// `this` is the parsed value.
const ACTOR_CHARGE_CRIME_AND_ATTACK: u32 = 0x008c_0ec0;

// ---- Globals ----------------------------------------------------------------------------

/// The `PlayerCharacter` singleton pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The TES singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The process lists singleton.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The model loader pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The data handler pointer (the quest list is at `+0x118`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The game setting `005d3b90` reads.
const EVENT_SETTING: u32 = 0x011c_3ea4;
/// `float` `-1.0`.
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
/// `double` `0.0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `double` `100.0`.
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
/// `float` the refraction power is limited to (`10.0`).
const REFRACTION_LIMIT: u32 = 0x0101_7b78;
/// `float` the refraction power of the player is set to in the first branch of `005d3f10`.
const PLAYER_REFRACTION: u32 = 0x0107_a214;
/// Byte at `+0x268` of the TLS block: commands echo to the console when set.
const TLS_ECHO: u32 = 0x268;
/// The table the entity lookup searches.
const ENTITY_TABLE: u32 = 0x0126_81c0;
/// Callback `005d3c20` hands to `00c68ec0`.
const ENTITY_CALLBACK: u32 = 0x005d_3c70;
/// Event code `005d3b90` sends.
const EVENT_CODE_1156: u32 = 0x1156;
/// Pointer to the object whose field `+0x128` `005d45c0` clears and for which `005d45e0` calls
/// `0079ffb0`.
const MAP_MENU: u32 = 0x011d_a368;
/// Byte: set by `005d4580` while it runs.
const MAP_MENU_BUSY_FLAG: u32 = 0x0120_04fc;
/// `int`: the maximum anisotropy level `005d4660` sets.
const MAX_ANISOTROPY: u32 = 0x011a_9608;
/// Byte: `005d47c0` clears the adapted light when it is set.
const HDR_ACTIVE_FLAG: u32 = 0x011f_941e;
/// Bit mask of the shadow categories `005d4870` toggles.
const SHADOW_CATEGORY_MASK: u32 = 0x011a_d82c;
/// Byte: `005d49c0` stores whether its parsed value is non-zero.
const SWITCH_FLAG: u32 = 0x0126_82f8;
/// Byte: `005d4a30` stores its argument.
const SWITCH_FLAG_SAVED: u32 = 0x011d_ea2a;

// ---- Virtual slots ----------------------------------------------------------------------

/// Virtual slot `0x14` of a model component (`form + 0x18`): the model path.
const MODEL_PATH_SLOT: u32 = 0x14;
/// Virtual slot `0x100` of a reference: whether it is an actor (`AL`).
const REFR_IS_ACTOR_SLOT: u32 = 0x100;
/// Virtual slot `0x48` (`flags`): marks the object changed.
const MARK_CHANGED_SLOT: u32 = 0x48;
/// Virtual slot `0x1d0` of a reference, no arguments: the object whose shader properties the
/// commands change.
const REFR_GET_TARGET_SLOT: u32 = 0x1d0;
/// Virtual slot `0x5b0` of the actor's process (`float`): sets the alpha.
const PROCESS_SET_ALPHA_SLOT: u32 = 0x5b0;
/// Virtual slot `0x5b8` of the actor's process (`float`): sets the refraction.
const PROCESS_SET_REFRACTION_SLOT: u32 = 0x5b8;
/// Virtual slot `0x384` of an `Actor` (`enable, power`).
const ACTOR_SET_REFRACTION_SLOT: u32 = 0x384;
/// Virtual slot `0x41c` of an `Actor` (`float`).
const ACTOR_SLOT_41C: u32 = 0x41c;
/// Virtual slot `0xc` of a character proxy's object (`float`).
const PROXY_OBJECT_SLOT_C: u32 = 0xc;
/// Virtual slot `0x10` of a reference (`1`): deletes it.
const REFR_DELETE_SLOT: u32 = 0x10;

// ---- String literals (addresses in the exe's data) --------------------------------------

/// `"Visual effect has been removed from reference"`
const MSG_EFFECT_REMOVED_UNNAMED: u32 = 0x0103_be28;
/// `"Visual effect has been removed from %s"`
const MSG_EFFECT_REMOVED: u32 = 0x0103_be58;
/// `"GetNoRumors >> %0.2f"`
const MSG_GET_NO_RUMORS: u32 = 0x0103_be80;
/// `"GetWhichSerivce >> %0.2f"`
const MSG_GET_WHICH_SERVICE: u32 = 0x0103_be98;
/// `"Is actor riding horse >> %0.2f"`
const MSG_IS_ACTOR_RIDING_HORSE: u32 = 0x0103_beb4;
/// `"Actor players last ridden horse >> %0.2f"`
const MSG_PLAYERS_LAST_RIDDEN_HORSE: u32 = 0x0103_bed4;
/// `"Actor is in lava >> %0.2f"`
const MSG_IN_LAVA: u32 = 0x0103_bf00;
/// `"All Quests Enabled."`
const MSG_ALL_QUESTS_ENABLED: u32 = 0x0103_c408;
/// `"All Quest Stages Completed."`
const MSG_ALL_STAGES_COMPLETED: u32 = 0x0103_c41c;
/// `"Deleted all non persistent actors in high process."`
const MSG_FLUSHED_ACTORS: u32 = 0x0103_c438;
/// `"No reference to flush"`
const MSG_NO_REFERENCE_TO_FLUSH: u32 = 0x0103_c46c;
/// `"Deleting reference %s"`
const MSG_DELETING_REFERENCE: u32 = 0x0103_c484;
/// `"Fog of war - %s."`
const MSG_FOG_OF_WAR: u32 = 0x0103_c49c;
/// `"ENABLED"`
const TEXT_ENABLED: u32 = 0x0103_c4b0;
/// `"DISABLED"`
const TEXT_DISABLED: u32 = 0x0103_c4b8;
/// `"Maxaniso set to %d"`
const MSG_MAX_ANISO: u32 = 0x0103_c4c4;
/// `"Shadows %s: %s"`
const MSG_SHADOWS: u32 = 0x0103_c4d8;
/// `"Shadow object type must be [0,6]"`
const MSG_SHADOW_TYPE_RANGE: u32 = 0x0103_c518;
/// The names of the shadow categories 0 to 6.
const SHADOW_CATEGORY_NAMES: [u32; 7] = [
    0x0103_c508,
    0x0103_c4f8,
    0x0102_94a4,
    0x0101_ec1c,
    0x0102_95c4,
    0x0103_c4f0,
    0x0103_c4e8,
];
/// `"Off"`
const TEXT_OFF: u32 = 0x0103_99b8;
/// `"On"`
const TEXT_ON: u32 = 0x0103_99bc;
/// `"%s"`
const FORMAT_STRING: u32 = 0x0101_9f08;
/// `"Actor counts friendly hits"`
const TEXT_COUNTS_FRIENDLY_HITS: u32 = 0x0103_c3ac;
/// `"Actor ignores friendly hits"`
const TEXT_IGNORES_FRIENDLY_HITS: u32 = 0x0103_c3c8;
/// `"%s has been set to a VALUE of %i"`
const MSG_SET_ITEM_VALUE: u32 = 0x0103_c3e4;
/// `"%s refraction has been set to %f"`
const MSG_REFRACTION_SET: u32 = 0x0103_9b40;
/// `"IsEssential >> %0.2f"`
const MSG_IS_ESSENTIAL: u32 = 0x0103_c53c;
/// `"IsActor >> %0.2f"`
const MSG_IS_ACTOR: u32 = 0x0103_c554;
/// `"Player is moving to new area >> %0.2f"`
const MSG_PLAYER_MOVING_TO_NEW_AREA: u32 = 0x0103_c568;

/// `Script::IsInInteriorConditionFunction` (Xbox PDB), `cdecl` (`thisObj, argument, 0, result`).
const IS_IN_INTERIOR_CONDITION: u32 = 0x005a_3270;
/// `Script::GetPCMiscStatConditionFunction` (Xbox PDB).
const GET_PC_MISC_STAT_CONDITION: u32 = 0x005a_3310;
/// `Script::IsActorEvilConditionFunction` (Xbox PDB).
const IS_ACTOR_EVIL_CONDITION: u32 = 0x005a_3390;
/// `Script::IsActorVictimConditionFunction` (Xbox PDB).
const IS_ACTOR_VICTIM_CONDITION: u32 = 0x005a_3460;
/// Condition function `005a3570`.
const PROCESS_TEST_60_CONDITION: u32 = 0x005a_3570;
/// Condition function `005a35f0` (`GetNoRumors`).
const GET_NO_RUMORS_CONDITION: u32 = 0x005a_35f0;
/// Condition function `005a3650` (`GetWhichService`).
const GET_WHICH_SERVICE_CONDITION: u32 = 0x005a_3650;
/// Condition function `005a3670` (`IsActorRidingHorse`).
const IS_ACTOR_RIDING_HORSE_CONDITION: u32 = 0x005a_3670;
/// Condition function `005a2a50` (the player's last ridden horse).
const IS_PLAYERS_LAST_RIDDEN_HORSE_CONDITION: u32 = 0x005a_2a50;
/// `Script::IsInDangerousWaterConditionFunction` (Xbox PDB).
const IS_IN_DANGEROUS_WATER_CONDITION: u32 = 0x005a_36b0;
/// Condition function `005a3760` (`GetIgnoreFriendlyHits`).
const GET_IGNORE_FRIENDLY_HITS_CONDITION: u32 = 0x005a_3760;
/// `Script::IsEssentialConditionFunction` (Xbox PDB).
const IS_ESSENTIAL_CONDITION: u32 = 0x005a_3980;
/// Condition function `005a39d0` (`IsActor`).
const IS_ACTOR_CONDITION: u32 = 0x005a_39d0;
/// Condition function `005a3a00` (`IsPlayerMovingIntoNewSpace`).
const IS_PLAYER_MOVING_INTO_NEW_SPACE_CONDITION: u32 = 0x005a_3a00;
/// The gate function `005b9b00` the refraction command tests.
const REFRACTION_ON: u32 = 0x005b_9b00;

// ---- Helpers ---------------------------------------------------------------------------

/// `Script::ParseParameters` with the seven fixed words and the given output addresses: its `AL`.
pub(crate) fn parse(e: &mut Engine, a: ScriptArgs, outs: &[u32]) -> bool {
    let mut words = args![
        a.param_info,
        a.script_data,
        a.opcode_offset,
        a.this_obj,
        a.containing_obj,
        a.script_obj,
        a.event_list
    ];
    words.extend_from_slice(outs);
    e.call(PARSE_PARAMETERS, &words).bool()
}

/// [`parse`] with `N` word-sized locals (the stack slots the game passes by address) initialised
/// to `init`. `None` when the parameters do not parse, otherwise the values left in the locals.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn parse_params<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> Option<[u32; N]> {
    let block = e.mem.alloc(4 * N as u32);
    let mut outs = [0u32; N];
    for (i, value) in init.iter().enumerate() {
        outs[i] = block + 4 * i as u32;
        e.mem.set_u32(outs[i], *value);
    }
    let ok = parse(e, a, &outs);
    let mut values = init;
    for (i, value) in values.iter_mut().enumerate() {
        *value = e.mem.u32(outs[i]);
    }
    e.mem.free(block);
    ok.then_some(values)
}

pub(crate) fn console_print(e: &mut Engine, words: &[u32]) {
    e.call(CONSOLE_PRINT, words);
}

/// Whether the TLS echo flag (commands print their result) is set.
pub(crate) fn echo_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_ECHO) != 0
}

/// The player pointer.
fn player(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(PLAYER))
}

/// `__RTDynamicCast` of `object` from `TESObjectREFR` to `Actor`.
fn actor_of(e: &mut Engine, object: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![object, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
    )
    .u32()
}

/// Calls a condition function with the command's `thisObj`, `argument`, 0 and the result double:
/// its `AL`.
fn call_condition(e: &mut Engine, function: u32, a: ScriptArgs, argument: u32) -> bool {
    e.call(function, &args![a.this_obj, argument, 0u32, a.result])
        .bool()
}

/// [`call_condition`], echoing the result double with `format` when the TLS flag is set.
fn condition_with_echo(e: &mut Engine, a: ScriptArgs, function: u32, format: u32) -> bool {
    let verdict = call_condition(e, function, a, 0);
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![format, value]);
    }
    verdict
}

/// [`condition_with_echo`] for the commands that always answer true.
fn condition_echo_then_true(e: &mut Engine, a: ScriptArgs, function: u32, format: u32) -> bool {
    condition_with_echo(e, a, function, format);
    true
}

/// The CRT's `_ftol2` of a `float`, as the signed integer the exe compares it as.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    let long: u64 = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, f64::from(value))
    );
    long as u32 as i32
}

/// `FLOAT_MIN(upper, FLOAT_MAX(0.0, value))`.
fn limit_to(e: &mut Engine, value: f32, upper: f32) -> f32 {
    let floor = e.call(FLOAT_MAX, &args![0.0f32, value]).f32();
    e.call(FLOAT_MIN, &args![upper, floor]).f32()
}

// ---- The typed functions ---------------------------------------------------------------

// Typed from 005d21e0
/// `Script::StopMagicEffect` (Xbox PDB): parses a form and a `float` (which starts at -1.0 and is
/// not used). When the form's model component has a path, the process lists remove its visual
/// effect from `thisObj` (the player when none). With the TLS echo flag set, the console says the
/// visual effect has been removed from the reference's name, or from "reference" when it has none.
pub fn script_stop_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let minus_one = e.global::<u32>(FLOAT_MINUS_ONE);
    let Some([form, _unused_scale]) = parse_params(e, a, [0, minus_one]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    if form != 0 {
        // The model component of the form, `TESForm + 0x18`.
        let model = form + 0x18;
        if e.call(MODEL_PATH_LENGTH, &args![model]).u32() > 0 {
            let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
            e.call(
                PROCESS_LISTS_REMOVE_VISUAL_EFFECT,
                &args![PROCESS_LISTS, this_obj, path],
            );
        }
    }
    if echo_enabled(e) {
        if e.call(GET_REFERENCE_NAME, &args![this_obj]).u32() == 0 {
            console_print(e, &args![MSG_EFFECT_REMOVED_UNNAMED]);
        } else {
            let name = e.call(GET_REFERENCE_NAME, &args![this_obj]).u32();
            console_print(e, &args![MSG_EFFECT_REMOVED, name]);
        }
    }
    true
}

// Typed from 005d22d0
/// `Script::PreloadMagicEffect` (Xbox PDB): parses a form; when its model component has a path and
/// `ModelLoader::FindModel` does not already know it, queues the model
/// (`QueueModel(path, 5, 0, 0, 1, 0, 0)`). The key slot `FindModel` is given is a 4-byte stack
/// local.
pub fn script_preload_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = parse_params(e, a, [0]) else {
        return false;
    };
    if form == 0 {
        return true;
    }
    let model = form + 0x18;
    if e.call(MODEL_PATH_LENGTH, &args![model]).u32() == 0 {
        return true;
    }
    e.with_stack(4, |e, key| {
        e.call(MODEL_KEY_CONSTRUCT, &args![key, 0u32]);
        let loader = e.global::<u32>(MODEL_LOADER);
        let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
        if !e
            .call(MODEL_LOADER_FIND_MODEL, &args![loader, path, key])
            .bool()
        {
            let path = e.vcall(model, MODEL_PATH_SLOT, &args![]).u32();
            e.call(
                MODEL_LOADER_QUEUE_MODEL,
                &args![loader, path, 5u32, 0u32, 0u32, 1u32, 0u32, 0u32],
            );
        }
        e.call(MODEL_KEY_DESTRUCT, &args![key]);
    });
    true
}

// Typed from 005d23d0
/// An alpha command: parses a `float`, takes `thisObj` (the player when none) and, when it is an
/// actor with a process, limits the value to 0..1, hands it to slot `0x5b0` of the process and
/// calls `Actor::UpdateAlpha`. Always succeeds once the parameters parse.
pub fn fn_005d23d0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0.0f32.to_bits()]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    if !e
        .vcall(this_obj.addr(), REFR_IS_ACTOR_SLOT, &args![])
        .bool()
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj)) == 0
    {
        return true;
    }
    let value = limit_to(e, f32::from_bits(value), 1.0);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this_obj));
    e.vcall(process, PROCESS_SET_ALPHA_SLOT, &args![value]);
    e.call(ACTOR_UPDATE_ALPHA, &args![this_obj]);
    true
}

// Typed from 005d24a0
/// Parses an object; when it is not null calls `00546b10` with `-1, 0`.
pub fn fn_005d24a0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object]) = parse_params(e, a, [0]) else {
        return false;
    };
    if object != 0 {
        e.call(CELL_UPDATE, &args![object, 0xffff_ffffu32, 0u32]);
    }
    true
}

// Typed from 005d2500
/// Calls `IsInInteriorConditionFunction(thisObj, 0, 0, result)` and always succeeds.
pub fn fn_005d2500(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_IN_INTERIOR_CONDITION, a, 0);
    true
}

// Typed from 005d2520
/// `Script::ModPCMiscStat` (Xbox PDB): parses a stat id and an amount and calls
/// `MiscStatManager::ModVal(stat, amount)`.
pub fn script_mod_pc_misc_stat(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([stat, amount]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    e.call(MISC_STAT_MOD_VAL, &args![stat, amount]);
    true
}

// Typed from 005d2590
/// `Script::GetPCMiscStat` (Xbox PDB): parses a stat id and calls
/// `GetPCMiscStatConditionFunction(thisObj, stat, 0, result)`.
pub fn script_get_pc_misc_stat(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([stat]) = parse_params(e, a, [0]) else {
        return false;
    };
    call_condition(e, GET_PC_MISC_STAT_CONDITION, a, stat);
    true
}

// Typed from 005d25f0
/// The `IsActorEvil` body: `IsActorEvilConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005d25f0(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_ACTOR_EVIL_CONDITION, a, 0)
}

// Typed from 005d2610
/// The `IsActorAVictim` body: `IsActorVictimConditionFunction(thisObj, 0, 0, result)`.
pub fn fn_005d2610(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, IS_ACTOR_VICTIM_CONDITION, a, 0)
}

// Typed from 005d2630
/// The condition function `005a3570(thisObj, 0, 0, result)`.
pub fn fn_005d2630(e: &mut Engine, a: ScriptArgs) -> bool {
    call_condition(e, PROCESS_TEST_60_CONDITION, a, 0)
}

// Typed from 005d2650
/// `Script::GetNoRumorsFunction` (Xbox PDB): the condition function `005a35f0(thisObj, 0, 0,
/// result)`, echoed as "GetNoRumors >> value".
pub fn script_get_no_rumors_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, GET_NO_RUMORS_CONDITION, MSG_GET_NO_RUMORS)
}

// Typed from 005d26b0
/// Parses a flag; when `thisObj` is an actor, compares the flag with the `0x2000` flag of the
/// actor's base data (`005d2780` on `base form + 0x30`): when they agree the list at `actor + 0x44`
/// is cleared, otherwise it is set to the flag. Then slot `0x48` of the actor is called with
/// `0x80000000`.
pub fn fn_005d26b0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag_value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if actor != 0 {
        let flag = (flag_value != 0) as u32;
        let base_form = e.call(GET_BASE_FORM_OF_REFERENCE, &args![actor]).u32();
        // The actor base data inside the base form, `+0x30` on PC.
        let current = typed_call!(
            FAMILY,
            0x005d_2780,
            fn_005d2780(e, Ptr::new(base_form + 0x30))
        ) as u32;
        if flag == current {
            let list = e.call(0x005d_43c0, &args![actor]).u32();
            e.call(EXTRA_DATA_LIST_CLEAR, &args![list]);
        } else {
            let list = e.call(0x005d_43c0, &args![actor]).u32();
            e.call(EXTRA_DATA_LIST_SET, &args![list, flag]);
        }
        e.vcall(actor, MARK_CHANGED_SLOT, &args![0x8000_0000u32]);
    }
    true
}

// Typed from 005d2780
/// Whether the flag `0x2000` is set in the flags word at `this + 4` (the base data block of an
/// actor).
pub fn fn_005d2780(e: &mut Engine, this: Ptr) -> u8 {
    e.call(FLAGS_TEST, &args![this, 0x2000u32]).u8()
}

// Typed from 005d27a0
/// `Script::GetWhichServiceFunction` (Xbox PDB): the condition function `005a3650(thisObj, 0, 0,
/// result)`, echoed as "GetWhichSerivce >> value".
pub fn script_get_which_service_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, GET_WHICH_SERVICE_CONDITION, MSG_GET_WHICH_SERVICE)
}

// Typed from 005d2800
/// `Script::TriggerHitShaderFunction` (Xbox PDB): parses a `float` (default 1.0) and triggers the
/// image space modifier `005d2860` returns with that strength (`Trigger(modifier, strength, 0)`).
pub fn script_trigger_hit_shader_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([strength]) = parse_params(e, a, [1.0f32.to_bits()]) else {
        return false;
    };
    // By address, as the exe calls it (`005d2845`): JIP LN NVSE replaces the function (G123).
    let modifier = e.call(0x005d_2860, &args![]).u32();
    e.call(
        IMAGE_SPACE_MODIFIER_TRIGGER,
        &args![modifier, f32::from_bits(strength), 0u32],
    );
    true
}

// Typed from 005d28b0
/// `Script::IsActorRidingHorseFunction` (Xbox PDB): the condition function `005a3670(thisObj, 0,
/// 0, result)`, echoed as "Is actor riding horse >> value".
pub fn script_is_actor_riding_horse_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(
        e,
        a,
        IS_ACTOR_RIDING_HORSE_CONDITION,
        MSG_IS_ACTOR_RIDING_HORSE,
    )
}

// Typed from 005d2910
/// `Script::IsPlayersLastRiddenHorseFunction` (Xbox PDB): the condition function
/// `005a2a50(thisObj, 0, 0, result)`, echoed as "Actor players last ridden horse >> value".
pub fn script_is_players_last_ridden_horse_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(
        e,
        a,
        IS_PLAYERS_LAST_RIDDEN_HORSE_CONDITION,
        MSG_PLAYERS_LAST_RIDDEN_HORSE,
    )
}

// Typed from 005d2970
/// `Script::IsInDangerousWaterFunction` (Xbox PDB): `IsInDangerousWaterConditionFunction(thisObj,
/// 0, 0, result)`, echoed as "Actor is in lava >> value".
pub fn script_is_in_dangerous_water_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_with_echo(e, a, IS_IN_DANGEROUS_WATER_CONDITION, MSG_IN_LAVA)
}

// Typed from 005d3ae0
/// `Script::Reset3DStateFunction` (Xbox PDB): for a `thisObj`, unloads its 3D and removes the
/// saved animation and the saved Havok data from its extra data list. Always succeeds.
pub fn script_reset_3d_state_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        e.call(REFERENCE_UNLOAD_3D, &args![a.this_obj]);
        let list = e.call(0x005d_43c0, &args![a.this_obj.addr()]).u32();
        e.call(EXTRA_DATA_LIST_REMOVE_SAVED_ANIMATION, &args![list]);
        let list = e.call(0x005d_43c0, &args![a.this_obj.addr()]).u32();
        e.call(EXTRA_DATA_LIST_REMOVE_SAVED_HAVOK_DATA, &args![list]);
    }
    true
}

// Typed from 005d3b90
/// Parses a `float`; fails without a `thisObj`. When the integer game setting `011c3ea4` is at
/// most 1 the value goes to [`fn_005d3c20`]; otherwise `0087a8b0(owner, 0x1156, thisObj, value as a
/// double)` is called, `owner` being what `004537b0` returns.
pub fn fn_005d3b90(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return false;
    }
    let value = f32::from_bits(value);
    let setting = e.call(GET_SETTING_INTEGER, &args![EVENT_SETTING]).u32();
    if e.mem.i32(setting) > 1 {
        let owner = e.call(GET_QUEUE_OWNER, &args![]).u32();
        e.call(
            SEND_REFERENCE_EVENT,
            &args![owner, EVENT_CODE_1156, a.this_obj, f64::from(value)],
        );
    } else {
        typed_call!(FAMILY, 0x005d_3c20, fn_005d3c20(e, a.this_obj, value));
    }
    true
}

// Typed from 005d3c20
/// Builds a 16-byte stack block (a zero word, a byte 1, the word `0x12`, the `float`) and calls
/// `00c68ec0(object, block, callback)` with `object` the result of slot `0x1d0` of `reference` and
/// the callback [`fn_005d3c70`].
pub fn fn_005d3c20(e: &mut Engine, reference: Ptr, value: f32) {
    e.with_stack(16, |e, block| {
        e.mem.set_u32(block.addr(), 0);
        // Only the low byte of this word is written by the code.
        e.mem.set_u8(block.addr() + 4, 1);
        e.mem.set_u32(block.addr() + 8, 0x12);
        e.mem.set_f32(block.addr() + 12, value);
        let object = e
            .vcall(reference.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        e.call(FOR_EACH_ENTITY, &args![object, block, ENTITY_CALLBACK]);
    });
}

// Typed from 005d3c70
/// The callback of [`fn_005d3c20`] (`cdecl`, `entity, block`): finds the object registered for the
/// entity's key; when there is one, hands it the `float` at `block + 0xc` ([`fn_005d3ce0`]) and
/// passes the same `float` to slot `0xc` of the object [`fn_005d3d10`] returns, if any.
pub fn fn_005d3c70(e: &mut Engine, entity: u32, block: Ptr) {
    let key = e.call(ENTITY_KEY, &args![entity]).u32();
    let registered = e.call(LOOKUP_BY_KEY, &args![ENTITY_TABLE, key]).u32();
    if registered != 0 {
        let value = e.mem.f32(block.addr() + 0xc);
        typed_call!(FAMILY, 0x005d_3ce0, fn_005d3ce0(e, registered, value));
        let object = typed_call!(FAMILY, 0x005d_3d10, fn_005d3d10(e, registered));
        if object != 0 {
            let value = e.mem.f32(block.addr() + 0xc);
            e.vcall(object, PROXY_OBJECT_SLOT_C, &args![value]);
        }
    }
}

// Typed from 005d3ce0
/// `thiscall` (`float`): when `004ae750(this)` gives a character proxy, calls `00ca88c0(proxy,
/// value)` on it.
pub fn fn_005d3ce0(e: &mut Engine, this: u32, value: f32) {
    let proxy = e.call(GET_PROXY, &args![this]).u32();
    if proxy != 0 {
        e.call(PROXY_SET_VALUE, &args![proxy, value]);
    }
}

// Typed from 005d3d10
/// `thiscall`: `00ca86c0(proxy)` for the character proxy `004ae750(this)` gives, or 0 when there
/// is none.
pub fn fn_005d3d10(e: &mut Engine, this: u32) -> u32 {
    let proxy = e.call(GET_PROXY, &args![this]).u32();
    if proxy != 0 {
        e.call(PROXY_GET_OBJECT, &args![proxy]).u32()
    } else {
        0
    }
}

// Typed from 005d3d50
/// Parses an integer (default -1); unless it is -1 sets or clears the form flag `0x100000` of
/// `thisObj` and calls its virtual slot `0x48` with 1. Always succeeds once the parameters parse.
pub fn fn_005d3d50(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0xffff_ffff]) else {
        return false;
    };
    if value as i32 != -1 {
        e.call(FORM_SET_FLAG, &args![a.this_obj, (value != 0) as u32]);
        e.vcall(a.this_obj.addr(), MARK_CHANGED_SLOT, &args![1u32]);
    }
    true
}

// Typed from 005d3dc0
/// `Script::GetIgnoreFriendlyHitsFunction` (Xbox PDB): the condition function `005a3760(thisObj,
/// 0, 0, result)`; with the TLS echo flag set the console says "Actor counts friendly hits" when
/// the result is 0.0 and "Actor ignores friendly hits" otherwise. Returns the condition's `AL`.
pub fn script_get_ignore_friendly_hits_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let verdict = call_condition(e, GET_IGNORE_FRIENDLY_HITS_CONDITION, a, 0);
    if echo_enabled(e) {
        let text = if e.mem.f64(a.result.addr()) == 0.0 {
            TEXT_COUNTS_FRIENDLY_HITS
        } else {
            TEXT_IGNORES_FRIENDLY_HITS
        };
        console_print(e, &args![FORMAT_STRING, text]);
    }
    verdict
}

// Typed from 005d3e30
/// `Script::SetItemValueFunction` (Xbox PDB): parses an integer; when `thisObj`'s base form casts
/// from `TESObject` to `TESValueForm`, sets its value, echoes "<name> has been set to a VALUE of
/// <value>" and calls `00730690(0)`. Always succeeds once the parameters parse.
pub fn script_set_item_value_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        if base_form != 0 {
            let value_form = e
                .call(
                    DYNAMIC_CAST,
                    &args![base_form, 0u32, RTTI_TES_OBJECT, RTTI_TES_VALUE_FORM, 0u32],
                )
                .u32();
            if value_form != 0 {
                e.call(VALUE_FORM_SET_VALUE, &args![value_form, value]);
                if echo_enabled(e) {
                    let name = e.call(GET_REFERENCE_NAME, &args![a.this_obj]).u32();
                    console_print(e, &args![MSG_SET_ITEM_VALUE, name, value]);
                }
                e.call(REFRESH_MENU, &args![0u32]);
            }
        }
    }
    true
}

// Typed from 005d3f10
/// Sets the refraction of an actor: parses a `float`, takes `thisObj` (the player when none),
/// limits the value to `0..` the `float` at `01017b78` and, for an actor with a process, hands it
/// to slot `0x5b8` of the process. When `005b9b00` allows, the actor's refraction (slot `0x384`)
/// is set: a positive value as `(1, value)`, otherwise `(0, 0.0)` and `Actor::UpdateAlpha`. With
/// the TLS echo flag set the console says "<name> refraction has been set to <value>". Always
/// succeeds once the parameters parse.
#[allow(clippy::cast_possible_truncation)]
pub fn fn_005d3f10(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0.0f32.to_bits()]) else {
        return false;
    };
    let mut this_obj = a.this_obj;
    if this_obj.is_null() {
        this_obj = player(e);
    }
    let limit = e.global::<f32>(REFRACTION_LIMIT);
    let smaller = e
        .call(FLOAT_MIN, &args![f32::from_bits(value), limit])
        .f32();
    let value = e.call(FLOAT_MAX, &args![smaller, 0.0f32]).f32();
    let actor = actor_of(e, this_obj.addr());
    if actor == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return true;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, PROCESS_SET_REFRACTION_SLOT, &args![value]);
    if e.call(REFRACTION_ON, &args![]).bool() {
        // The two locals of the code; neither is written again.
        let first_local = 0.0f32;
        let second_local = limit_to(e, 0.0, 1.0);
        let zero = e.global::<f64>(DOUBLE_ZERO);
        if f64::from(first_local) > zero && actor == player(e).addr() {
            e.vcall(actor, ACTOR_SLOT_41C, &args![1.0f32]);
            let power = e.global::<f32>(PLAYER_REFRACTION);
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, power]);
        } else if f64::from(second_local) > zero {
            e.vcall(actor, ACTOR_SLOT_41C, &args![1.0f32]);
            let hundred = e.global::<f64>(DOUBLE_HUNDRED);
            let blend = (1.0 - f64::from(second_local) / hundred) as f32;
            let first = e.call(SETTING_FLOAT_A, &args![]).f32();
            let second = e.call(SETTING_FLOAT_B, &args![]).f32();
            let power = e
                .call(LERP, &args![second, first, 0.0f32, 1.0f32, blend])
                .f32();
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, power]);
        } else if f64::from(value) > zero {
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![1u32, value]);
        } else {
            e.vcall(actor, ACTOR_SET_REFRACTION_SLOT, &args![0u32, 0.0f32]);
            e.call(ACTOR_UPDATE_ALPHA, &args![actor]);
        }
    }
    if echo_enabled(e) {
        let name = e.call(GET_REFERENCE_NAME, &args![this_obj]).u32();
        console_print(e, &args![MSG_REFRACTION_SET, name, f64::from(value)]);
    }
    true
}

// Typed from 005d4190
/// `Script::RunCellTest` (Xbox PDB): parses an integer and calls `TES::RunCellTest` on the TES
/// singleton with it.
pub fn script_run_cell_test(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = parse_params(e, a, [0]) else {
        return false;
    };
    let tes = e.global::<u32>(TES_SINGLETON);
    e.call(TES_RUN_CELL_TEST, &args![tes, argument]);
    true
}

// Typed from 005d41f0
/// `Script::StartAllQuests` (Xbox PDB): walks the data handler's quest list (the nodes, up to the
/// first empty node) and calls `0060c9c0(quest, 1)` on every quest; with the TLS echo flag set
/// prints "All Quests Enabled." with the result double. Always succeeds.
pub fn script_start_all_quests(e: &mut Engine, a: ScriptArgs) -> bool {
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut node = e.call(DATA_HANDLER_QUEST_LIST, &args![handler]).u32();
    while node != 0 {
        if list_is_empty(e, node) {
            break;
        }
        let quest = list_item(e, node);
        e.call(QUEST_SET_ENABLED, &args![quest, 1u32]);
        node = list_next(e, node);
    }
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_ALL_QUESTS_ENABLED, value]);
    }
    true
}

// Typed from 005d4280
/// `Script::CompleteAllQuestStages` (Xbox PDB): with script processing switched off for the
/// duration, walks the data handler's quest list; for every quest walks the list at `quest + 0x44`
/// calling `0060f4a0(stage, quest, 1)` and the list at `quest + 0x4c` calling `005ec5d0(target, 1)`
/// and `005ec5d0(target, 3)`. With the TLS echo flag set prints "All Quest Stages Completed." with
/// the result double. Always succeeds.
pub fn script_complete_all_quest_stages(e: &mut Engine, a: ScriptArgs) -> bool {
    let processing = e.call(GET_PROCESS_SCRIPTS, &args![]).u8();
    e.call(SET_PROCESS_SCRIPTS, &args![0u32]);
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut quest_node = e.call(DATA_HANDLER_QUEST_LIST, &args![handler]).u32();
    while quest_node != 0 {
        if list_is_empty(e, quest_node) {
            break;
        }
        let quest = list_item(e, quest_node);
        let mut stage_node = e.call(0x005d_43c0, &args![quest]).u32();
        while stage_node != 0 {
            if list_is_empty(e, stage_node) {
                break;
            }
            let stage = list_item(e, stage_node);
            e.call(QUEST_STAGE_SET_DONE, &args![stage, quest, 1u32]);
            stage_node = list_next(e, stage_node);
        }
        let mut target_node = typed_call!(FAMILY, 0x005d_43e0, fn_005d43e0(e, quest));
        while target_node != 0 {
            if list_is_empty(e, target_node) {
                break;
            }
            let target = list_item(e, target_node);
            e.call(QUEST_TARGET_SET_STATE, &args![target, 1u32]);
            e.call(QUEST_TARGET_SET_STATE, &args![target, 3u32]);
            target_node = list_next(e, target_node);
        }
        quest_node = list_next(e, quest_node);
    }
    e.call(SET_PROCESS_SCRIPTS, &args![processing as u32]);
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_ALL_STAGES_COMPLETED, value]);
    }
    true
}

// Typed from 005d43e0
/// `fastcall` (`this`): `this + 0x4c`. On a quest this is the node of its second list (the
/// targets).
pub fn fn_005d43e0(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x4c)
}

// Typed from 005d4400
/// `Script::FlushPersistantActors` (Xbox PDB): parses an integer and calls
/// `ProcessLists::FlushNonPersistentActors` on the process lists with it; with the TLS echo flag
/// set prints that all non persistent actors in the high process were deleted. Fails when the
/// parameters do not parse.
pub fn script_flush_persistant_actors(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = parse_params(e, a, [0]) else {
        return false;
    };
    e.call(
        PROCESS_LISTS_FLUSH_NON_PERSISTENT_ACTORS,
        &args![PROCESS_LISTS, argument],
    );
    if echo_enabled(e) {
        console_print(e, &args![MSG_FLUSHED_ACTORS]);
    }
    true
}

// Typed from 005d4480
/// `Script::DeleteReference` (Xbox PDB): with the TLS echo flag set prints "No reference to
/// flush" or "Deleting reference <name>". With a `thisObj` calls its virtual slot `0x10` with 1
/// and returns false; without one returns true.
pub fn script_delete_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    let reference = a.this_obj;
    if echo_enabled(e) {
        if reference.is_null() {
            console_print(e, &args![MSG_NO_REFERENCE_TO_FLUSH]);
        } else {
            let name = e.call(GET_REFERENCE_NAME, &args![reference]).u32();
            console_print(e, &args![MSG_DELETING_REFERENCE, name]);
        }
    }
    if reference.is_null() {
        return true;
    }
    e.vcall(reference.addr(), REFR_DELETE_SLOT, &args![1u32]);
    false
}

// Typed from 005d4510
/// `Script::ToggleFogOfWar` (Xbox PDB): reads whether the fog of war is on and sets the opposite;
/// with the TLS echo flag set prints "Fog of war - ENABLED." or "DISABLED." according to a second
/// read. Always succeeds.
pub fn script_toggle_fog_of_war(e: &mut Engine, _args: ScriptArgs) -> bool {
    let enabled = e.call(FOG_OF_WAR_IS_ENABLED, &args![]).bool();
    e.call(FOG_OF_WAR_SET, &args![!enabled]);
    if echo_enabled(e) {
        let enabled = e.call(FOG_OF_WAR_IS_ENABLED, &args![]).bool();
        let text = if enabled { TEXT_ENABLED } else { TEXT_DISABLED };
        console_print(e, &args![MSG_FOG_OF_WAR, text]);
    }
    true
}

// Typed from 005d4580
/// A command without parameters: sets the byte `012004fc`, calls [`fn_005d45c0`], calls
/// [`fn_005d45e0`] 25 times, clears the byte and succeeds.
pub fn fn_005d4580(e: &mut Engine, _args: ScriptArgs) -> bool {
    e.mem.set_u8(MAP_MENU_BUSY_FLAG, 1);
    typed_call!(FAMILY, 0x005d_45c0, fn_005d45c0(e));
    for _ in 0..0x19 {
        typed_call!(FAMILY, 0x005d_45e0, fn_005d45e0(e));
    }
    e.mem.set_u8(MAP_MENU_BUSY_FLAG, 0);
    true
}

// Typed from 005d45c0
/// When the object at `011da368` exists, clears its word at `+0x128`.
pub fn fn_005d45c0(e: &mut Engine) {
    let object = e.global::<u32>(MAP_MENU);
    if object != 0 {
        e.mem.set_u32(object + 0x128, 0);
    }
}

// Typed from 005d45e0
/// When the object at `011da368` exists, calls `0079ffb0(1)`.
pub fn fn_005d45e0(e: &mut Engine) {
    if e.global::<u32>(MAP_MENU) != 0 {
        e.call(MAP_MENU_UPDATE_LOCAL_MAP, &args![1u32]);
    }
}

// Typed from 005d4600
/// Parses a `float` (default 0.0) and hands it to `004dc2d0`. Fails when the parameters do not
/// parse.
pub fn fn_005d4600(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    e.call(RENDERER_SET_VALUE, &args![value]);
    true
}

// Typed from 005d4660
/// The engine map names it `Script::SetDepthOfField`, but the body sets the maximum anisotropy:
/// parses a `float`, truncates it and maps it to a level (below 2: 1, below 4: 2, below 8: 4, below
/// 12: 8, below 16: 12, otherwise 16). With the TLS echo flag set prints "Maxaniso set to %d". The
/// level goes to the integer at `011a9608`.
pub fn fn_005d4660(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let requested = float_to_int(e, f32::from_bits(value));
    let level: u32 = if requested < 2 {
        1
    } else if requested < 4 {
        2
    } else if requested < 8 {
        4
    } else if requested < 12 {
        8
    } else if requested < 16 {
        12
    } else {
        16
    };
    if echo_enabled(e) {
        console_print(e, &args![MSG_MAX_ANISO, level]);
    }
    e.mem.set_u32(MAX_ANISOTROPY, level);
    true
}

// Typed from 005d4740
/// Parses a `float` (default 0.0) and does nothing with it: the code's conversion only reaches
/// locals that are never read. Fails when the parameters do not parse.
pub fn fn_005d4740(e: &mut Engine, a: ScriptArgs) -> bool {
    parse_params(e, a, [0]).is_some()
}

// Typed from 005d47c0
/// A command without parameters: when the byte `011f941e` is set calls
/// `ImageSpaceEffectHDR::ClearAdaptedLight`. Always succeeds.
pub fn fn_005d47c0(e: &mut Engine, _args: ScriptArgs) -> bool {
    if e.mem.u8(HDR_ACTIVE_FLAG) != 0 {
        e.call(IMAGE_SPACE_HDR_CLEAR_ADAPTED_LIGHT, &args![]);
    }
    true
}

// Typed from 005d47e0
/// Parses one value; when it is not zero and `thisObj` is an actor calls `008c0ec0` on the parsed
/// value with the actor, the actor's base form and -1. Succeeds whenever the parameters parse.
pub fn fn_005d47e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if target != 0 && actor != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        e.call(
            ACTOR_CHARGE_CRIME_AND_ATTACK,
            &args![target, actor, form, 0xffff_ffffu32],
        );
    }
    true
}

// Typed from 005d4870
/// `Script::ToggleCastShadows` (Xbox PDB): parses a shadow object type; outside 0 to 6 prints
/// (with the TLS echo flag) that it must be in [0,6]. Otherwise flips that bit of the mask at
/// `011ad82c` and, with the echo flag set, prints "Shadows <category>: On/Off". Succeeds whenever
/// the parameters parse.
pub fn script_toggle_cast_shadows(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([category]) = parse_params(e, a, [0]) else {
        return false;
    };
    let category = category as i32;
    if !(0..=6).contains(&category) {
        if echo_enabled(e) {
            console_print(e, &args![MSG_SHADOW_TYPE_RANGE]);
        }
        return true;
    }
    let bit = 1u32 << category;
    let mask = e.mem.u32(SHADOW_CATEGORY_MASK);
    let toggled = if mask & bit != 0 {
        mask & !bit
    } else {
        mask | bit
    };
    e.mem.set_u32(SHADOW_CATEGORY_MASK, toggled);
    if echo_enabled(e) {
        let name = SHADOW_CATEGORY_NAMES[category as usize];
        let state = if e.mem.u32(SHADOW_CATEGORY_MASK) & bit != 0 {
            TEXT_ON
        } else {
            TEXT_OFF
        };
        console_print(e, &args![MSG_SHADOWS, name, state]);
    }
    true
}

// Typed from 005d49c0
/// Parses an integer; [`fn_005d4a30`] gets whether it is non-zero and so does the byte
/// `012682f8`. Fails when the parameters do not parse.
pub fn fn_005d49c0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let flag = (value != 0) as u8;
    typed_call!(FAMILY, 0x005d_4a30, fn_005d4a30(e, flag));
    e.mem.set_u8(SWITCH_FLAG, flag);
    true
}

// Typed from 005d4a30
/// `cdecl` (`byte`): stores the byte at `011dea2a`.
pub fn fn_005d4a30(e: &mut Engine, value: u8) {
    e.mem.set_u8(SWITCH_FLAG_SAVED, value);
}

// Typed from 005d4a40
/// Returns 1 in `AL`.
pub fn fn_005d4a40(_e: &mut Engine) -> u8 {
    1
}

// Typed from 005d4a50
/// `Script::IsEssentialFunction` (Xbox PDB): calls the `IsEssential` condition function on
/// `thisObj`, echoes the result double with the TLS echo flag ("IsEssential >> %0.2f") and always
/// succeeds.
pub fn script_is_essential_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(e, a, IS_ESSENTIAL_CONDITION, MSG_IS_ESSENTIAL)
}

// Typed from 005d4aa0
/// `Script::IsActorFunction` (Xbox PDB): like [`script_is_essential_function`] with the `IsActor`
/// condition function ("IsActor >> %0.2f").
pub fn script_is_actor_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(e, a, IS_ACTOR_CONDITION, MSG_IS_ACTOR)
}

// Typed from 005d4af0
/// `Script::IsPlayerMovingIntoNewSpaceFunction` (Xbox PDB): like
/// [`script_is_essential_function`] with its condition function ("Player is moving to new area
/// >> %0.2f").
pub fn script_is_player_moving_into_new_space_function(e: &mut Engine, a: ScriptArgs) -> bool {
    condition_echo_then_true(
        e,
        a,
        IS_PLAYER_MOVING_INTO_NEW_SPACE_CONDITION,
        MSG_PLAYER_MOVING_TO_NEW_AREA,
    )
}
