//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the commands on the calling reference built
//! here: its primitive (`RemovePrimitive`, `GetPrimitiveType`), an actor's life state
//! (`GetLifeState`), its furniture (`GetCurrentFurnitureRef`), its activation prompt
//! (`GetRefActivationPromptOverride`, `SetRefActivationPromptOverride`), its encounter zone
//! (`SetRefEncounterZone`, `GetRefEncounterZone`), a radio's station (`IsRadioRefPlaying`,
//! `TuneRadioRef`, `GetTalkingActivatorActor`), the hotkey of an inventory item
//! (`GetHotkeySlot`) and a placed mine (`GetMineArmedEx`).

use super::super::{console_echo, Handlers};
use super::{heap_free, is_type, REFR_BASE};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::invref;
use nvse::vtable::IS_ACTOR;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (REMOVE_PRIMITIVE, remove_primitive, None),
    (GET_PRIMITIVE_TYPE, get_primitive_type, None),
    (GET_LIFE_STATE, get_life_state, None),
    (GET_TALKING_ACTIVATOR_ACTOR, get_talking_activator_actor, None),
    (GET_REF_ACTIVATION_PROMPT_OVERRIDE, get_ref_activation_prompt_override, None),
    (SET_REF_ACTIVATION_PROMPT_OVERRIDE, set_ref_activation_prompt_override, None),
    (SET_REF_ENCOUNTER_ZONE, set_ref_encounter_zone, None),
    (GET_REF_ENCOUNTER_ZONE, get_ref_encounter_zone, None),
    (IS_RADIO_REF_PLAYING, is_radio_ref_playing, None),
    (TUNE_RADIO_REF, tune_radio_ref, None),
    (GET_CURRENT_FURNITURE_REF, get_current_furniture_ref, None),
    (GET_HOTKEY_SLOT, get_hotkey_slot, None),
    (GET_MINE_ARMED_EX, get_mine_armed_ex, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const REMOVE_PRIMITIVE: u32 = 0x3133;
pub(crate) const GET_PRIMITIVE_TYPE: u32 = 0x3134;
pub(crate) const GET_LIFE_STATE: u32 = 0x3147;
pub(crate) const GET_TALKING_ACTIVATOR_ACTOR: u32 = 0x319b;
pub(crate) const GET_REF_ACTIVATION_PROMPT_OVERRIDE: u32 = 0x31b7;
pub(crate) const SET_REF_ACTIVATION_PROMPT_OVERRIDE: u32 = 0x31b8;
pub(crate) const SET_REF_ENCOUNTER_ZONE: u32 = 0x31c6;
pub(crate) const GET_REF_ENCOUNTER_ZONE: u32 = 0x31c7;
pub(crate) const IS_RADIO_REF_PLAYING: u32 = 0x31f8;
pub(crate) const TUNE_RADIO_REF: u32 = 0x31f9;
pub(crate) const GET_CURRENT_FURNITURE_REF: u32 = 0x3200;
pub(crate) const GET_HOTKEY_SLOT: u32 = 0x3241;
pub(crate) const GET_MINE_ARMED_EX: u32 = 0x324e;

// ---- the forms and the reference ----

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares with (`kVtbl_*`, `nvse/GameForms.h`
/// (JohnnyGuitar NVSE)): `TESObjectACTI`, `BGSTalkingActivator`, `BGSEncounterZone`.
const VTBL_ACTIVATOR: u32 = 0x0102_9d5c;
const VTBL_TALKING_ACTIVATOR: u32 = 0x0102_5594;
const VTBL_ENCOUNTER_ZONE: u32 = 0x0102_cbbc;

/// `TESForm::eFormType` (+4, what JohnnyGuitar's `IS_ID` and `GetFormType` read) and the types
/// compared (`FORM_TYPE`, `Bethesda/BSEnums.hpp` (JohnnyGuitar NVSE)): `TESObjectARMO`,
/// `TESObjectWEAP`, `AlchemyItem`, `GrenadeProjectile`.
const FORM_TYPE: u32 = 4;
const TYPE_ARMOR: u8 = 0x18;
const TYPE_WEAPON: u8 = 0x28;
const TYPE_ALCHEMY_ITEM: u8 = 0x2f;
const TYPE_GRENADE_PROJECTILE: u8 = 0x3e;

/// `TESObjectREFR::extraDataList` (+0x44) and `baseProcess` (`Actor`, +0x68); a reference's base
/// is [`REFR_BASE`] (+0x20).
const REFR_EXTRA: u32 = invref::REFR_EXTRA;
const ACTOR_BASE_PROCESS: u32 = 0x68;
/// `Actor::lifeState` (+0x108).
const ACTOR_LIFE_STATE: u32 = 0x108;

/// `BaseProcess::GetCurrentFurnitureRef` (virtual function 0x132, +0x4C8); the actor test is
/// `TESForm::IsActor` (`nvse::vtable::IS_ACTOR`).
const PROCESS_CURRENT_FURNITURE_REF: u32 = 0x4c8;

/// The extra data types (`kExtraData_*`, `BSEnums.hpp`): `ExtraHotkey` (its `ucIndex` byte at
/// +0xC), `ExtraActivateRef`, `ExtraPrimitive` (its `pPrimitive` at +0xC), `ExtraEncounterZone`
/// (its `pZone` at +0xC); [`EXTRA_FIELD`] is where each keeps its first field after
/// `BSExtraData`'s three words.
const EXTRA_HOTKEY: u32 = 0x4a;
const EXTRA_ACTIVATE_REF: u32 = 0x53;
const EXTRA_PRIMITIVE: u32 = 0x6b;
const EXTRA_ENCOUNTER_ZONE: u32 = 0x74;
const EXTRA_FIELD: u32 = 0xc;

/// `BaseExtraList::RemoveExtra(extra, free)` (`00410020`, `thiscall` on the list).
const EXTRA_REMOVE: u32 = 0x0041_0020;

// ---- the primitive ----

/// `BGSPrimitive::type` (+4).
const PRIMITIVE_TYPE: u32 = 4;

/// xNVSE's `Update3D` command (opcode 0x152D), whose `execute` JohnnyGuitar keeps at the post
/// post-load message from the command table and `TESObjectREFR::Update3D` calls with the
/// reference as the calling reference and nothing else.
const UPDATE_3D: u32 = 0x152d;

/// `TESObjectREFR::Update3D`: the `Update3D` command run on the reference. JohnnyGuitar passes no
/// result; a scratch one is passed here, since the translated commands write theirs. Nothing
/// without the command's record (JohnnyGuitar's pointer is null then).
pub(super) fn update_3d(e: &mut Engine, reference: u32) {
    let record = nvse::table::record_of(e, UPDATE_3D);
    let execute = if record != 0 {
        e.mem.u32(record + 0x18)
    } else {
        0
    };
    if execute != 0 {
        e.with_stack(8, |e, scratch| {
            e.call(execute, &[0, 0, reference, 0, 0, 0, scratch.addr(), 0]);
        });
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_RemovePrimitive_Execute.
/// The calling reference's `ExtraPrimitive` removed and freed (`RemoveExtra(extra, true)`), its 3D
/// updated; the result 1. Without one: the result 0. No calling reference: the result 0 (5.28
/// reads its extra data list unchecked).
fn remove_primitive(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj == 0 {
        return handled(true);
    }
    let list = a.this_obj + REFR_EXTRA;
    if invref::has_type(e, list, EXTRA_PRIMITIVE) {
        let primitive = invref::get_by_type(e, list, EXTRA_PRIMITIVE);
        e.call(EXTRA_REMOVE, &args![list, primitive, 1u32]);
        update_3d(e, a.this_obj);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetPrimitiveType_Execute.
/// The type of the calling reference's primitive (`ExtraPrimitive::pPrimitive`), 0 without an
/// extra, a primitive or (5.28 reads its extra data list unchecked) a calling reference.
fn get_primitive_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let mut kind = 0;
    if a.this_obj != 0 {
        let extra = invref::get_by_type(e, a.this_obj + REFR_EXTRA, EXTRA_PRIMITIVE);
        if extra != 0 {
            let primitive = e.mem.u32(extra + EXTRA_FIELD);
            if primitive != 0 {
                kind = e.mem.u32(primitive + PRIMITIVE_TYPE);
            }
        }
    }
    a.set_result(e, f64::from(kind));
    handled(true)
}

// ---- actors ----

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetLifeState_Execute.
/// The calling actor's `lifeState` (0 alive, 1 dying, 2 dead, 3 unconscious, 5 restrained, 6
/// essential unconscious), echoed `GetLifeState >> %.f`; -1 without an actor.
fn get_life_state(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let actor = a.this_obj;
    if actor != 0 && e.vcall(actor, IS_ACTOR, &args![]).bool() {
        let state = f64::from(e.mem.u32(actor + ACTOR_LIFE_STATE));
        a.set_result(e, state);
        console_echo(e, "GetLifeState >> %.f", &args![state]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCurrentFurnitureRef_Execute.
/// The id of the furniture the calling actor uses (its process's `GetCurrentFurnitureRef`) in the
/// result's low word, 0 for none, a process without one or a reference that is no actor. No
/// calling reference: the result is left as it was.
fn get_current_furniture_ref(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    if a.this_obj == 0 {
        return handled(true);
    }
    a.set_result(e, 0.0);
    if e.vcall(a.this_obj, IS_ACTOR, &args![]).bool() {
        let process = e.mem.u32(a.this_obj + ACTOR_BASE_PROCESS);
        if process != 0 {
            let furniture = e
                .vcall(process, PROCESS_CURRENT_FURNITURE_REF, &args![])
                .u32();
            if furniture != 0 {
                let id = crate::systems::form_id(e, furniture);
                a.set_form_result(e, id);
            }
        }
    }
    handled(true)
}

// ---- the activation prompt ----

/// `ExtraActivateRef`'s size and constructor (`004338B0`, `thiscall`), and its
/// `strActivationPrompt` (a `BSString`: the text +0, its length +4 and room +6, as shorts).
const ACTIVATE_REF_SIZE: u32 = 0x20;
const ACTIVATE_REF_INIT: u32 = 0x0043_38b0;
const ACTIVATE_REF_PROMPT: u32 = 0x18;
const STRING_LENGTH: u32 = 4;
const STRING_MAX_LENGTH: u32 = 6;
/// The game's empty text (`01011584`), standing in for the `""` of `BSString::c_str`.
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `MemoryManager::Allocate` (`00AA3E40`, `thiscall` on the manager): `BSMemory::malloc`.
const HEAP_ALLOCATE: u32 = 0x00aa_3e40;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), Bethesda/BSStringT.inl: BSStringT::Set.
/// The text copied into the string: into its block when that has room, else into a new one (the
/// old one freed); empty text frees the block. Lengths and room are kept as shorts, at most 65535.
fn set_string(e: &mut Engine, string: u32, text: &[u8]) {
    let length = text.len() as u32;
    let room = u32::from(e.mem.u16(string + STRING_MAX_LENGTH));
    let held = e.mem.u32(string);
    if length > room {
        let block = e
            .call(
                HEAP_ALLOCATE,
                &args![engine_core::units::platform::MEMORY_MANAGER, length + 1],
            )
            .u32();
        e.mem.write(block, text);
        e.mem.set_u8(block + length, 0);
        e.mem.set_u32(string, block);
        if held != 0 {
            heap_free(e, held);
        }
        e.mem
            .set_u16(string + STRING_MAX_LENGTH, length.min(0xffff) as u16);
    } else if length != 0 {
        e.mem.write(held, text);
        e.mem.set_u8(held + length, 0);
    } else {
        if held != 0 {
            heap_free(e, held);
        }
        e.mem.set_u32(string, 0);
        e.mem.set_u16(string + STRING_MAX_LENGTH, 0);
    }
    e.mem
        .set_u16(string + STRING_LENGTH, length.min(0xffff) as u16);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetRefActivationPromptOverride_Execute.
/// The prompt set as the calling reference's `ExtraActivateRef` prompt: the extra it has, else a
/// new one (constructed, then added to the reference's list); the result 1. A failed read of the
/// text: the result 0, nothing set. No calling reference: the result 0 (5.28 reads its extra data
/// list unchecked).
fn set_ref_activation_prompt_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let prompt = nvse::commands::arg_in_buffer(e, &read, 0, 260, "SetRefActivationPromptOverride");
    if !read.ok || a.this_obj == 0 {
        return handled(true);
    }
    let list = a.this_obj + REFR_EXTRA;
    let held = invref::get_by_type(e, list, EXTRA_ACTIVATE_REF);
    if held != 0 {
        set_string(e, held + ACTIVATE_REF_PROMPT, &prompt);
    } else {
        let made = e
            .call(
                HEAP_ALLOCATE,
                &args![
                    engine_core::units::platform::MEMORY_MANAGER,
                    ACTIVATE_REF_SIZE
                ],
            )
            .u32();
        e.call(ACTIVATE_REF_INIT, &args![made]);
        set_string(e, made + ACTIVATE_REF_PROMPT, &prompt);
        invref::extra_add(e, list, made);
    }
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRefActivationPromptOverride_Execute.
/// The calling reference's `ExtraActivateRef` prompt as the string result (`BSString::c_str`: ""
/// for a string without text), echoed `GetRefActivationPromptOverride >> %s`. Without the extra:
/// the result 0. No calling reference: the result 0 (5.28 reads its extra data list unchecked).
fn get_ref_activation_prompt_override(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj == 0 {
        return handled(true);
    }
    let extra = invref::get_by_type(e, a.this_obj + REFR_EXTRA, EXTRA_ACTIVATE_REF);
    if extra != 0 {
        let string = extra + ACTIVATE_REF_PROMPT;
        let held = e.mem.u32(string);
        let (at, text) = if held != 0 && e.mem.u16(string + STRING_LENGTH) != 0 {
            (held, e.mem.cstr(held))
        } else {
            (EMPTY_TEXT, Vec::new())
        };
        nvse::commands::string::assign_to_string_var(e, &a, &text);
        console_echo(e, "GetRefActivationPromptOverride >> %s", &[at]);
    }
    handled(true)
}

// ---- the encounter zone ----

/// `ExtraDataList::SetEncounterZone` (`00421C60`, `thiscall` on the list: the zone, or none).
const SET_ENCOUNTER_ZONE: u32 = 0x0042_1c60;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_SetRefEncounterZone_Execute.
/// The calling reference's encounter zone set (the game's `SetEncounterZone` on its extra data
/// list) to the zone, or cleared without one; the result 1. A form that is no encounter zone: the
/// result 0, nothing set. The read's answer is not looked at, as in 5.28. No calling reference:
/// the result 0 (5.28 passes its extra data list on unchecked).
fn set_ref_encounter_zone(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let zone = read.form(0);
    if a.this_obj != 0 && (zone == 0 || is_type(e, zone, VTBL_ENCOUNTER_ZONE)) {
        e.call(SET_ENCOUNTER_ZONE, &args![a.this_obj + REFR_EXTRA, zone]);
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRefEncounterZone_Execute.
/// The id of the calling reference's `ExtraEncounterZone` zone in the result's low word; 0 without
/// the extra or a zone. No calling reference: the result 0 (5.28 reads its extra data list
/// unchecked).
fn get_ref_encounter_zone(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj != 0 {
        let extra = invref::get_by_type(e, a.this_obj + REFR_EXTRA, EXTRA_ENCOUNTER_ZONE);
        if extra != 0 {
            let zone = e.mem.u32(extra + EXTRA_FIELD);
            if zone != 0 {
                let id = crate::systems::form_id(e, zone);
                a.set_form_result(e, id);
            }
        }
    }
    handled(true)
}

// ---- radios ----

/// `TESObjectACTI::radioStation` (+0x84) and `BGSTalkingActivator::talkingActor` (+0x90).
const ACTIVATOR_RADIO_STATION: u32 = 0x84;
const TALKING_ACTIVATOR_ACTOR: u32 = 0x90;
/// The game functions JohnnyGuitar calls on a radio reference by address (`cdecl`): the first
/// answers non-null while the reference's radio plays, the second its activate state (1 and 2 are
/// the states in which the game tunes a radio), the third (the reference, then 0 or 1) turns its
/// radio off or on.
const RADIO_PLAYING: u32 = 0x0083_2930;
const ACTIVATE_STATE: u32 = 0x0047_b250;
const RADIO_SWITCH: u32 = 0x0083_25b0;

/// The calling reference's base when it is an activator (`IS_TYPE(baseForm, TESObjectACTI)`).
fn activator_base(e: &Engine, reference: u32) -> Option<u32> {
    if reference == 0 {
        return None;
    }
    let base = e.mem.u32(reference + REFR_BASE);
    (base != 0 && is_type(e, base, VTBL_ACTIVATOR)).then_some(base)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_IsRadioRefPlaying_Execute.
/// 1 when the calling reference's base is an activator with a radio station and its radio is
/// playing, else 0.
fn is_radio_ref_playing(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if let Some(base) = activator_base(e, a.this_obj) {
        if e.mem.u32(base + ACTIVATOR_RADIO_STATION) != 0 {
            let playing = e.call(RADIO_PLAYING, &args![a.this_obj]).u32() != 0;
            a.set_result(e, f64::from(u8::from(playing)));
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_TuneRadioRef_Execute.
/// The calling reference's radio (an activator's base) tuned to the station (the base's own
/// without one): when the radio plays or the reference's activate state is 1 or 2, the radio is
/// turned off, the base's station set to the new one, the radio turned on and the base's
/// station put back. The result is left as it was. Nothing is done for a station that is no
/// talking activator, nor with no station at all: 5.28 reads the vtable of the missing station
/// when both the argument and the base's station are null.
fn tune_radio_ref(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let mut station = read.form(0);
    if !read.ok {
        return handled(true);
    }
    let Some(base) = activator_base(e, a.this_obj) else {
        return handled(true);
    };
    let original = e.mem.u32(base + ACTIVATOR_RADIO_STATION);
    if station == 0 {
        station = original;
    }
    if station == 0 || !is_type(e, station, VTBL_TALKING_ACTIVATOR) {
        return handled(true);
    }
    let state = e.call(ACTIVATE_STATE, &args![a.this_obj]).u32();
    let playing = e.call(RADIO_PLAYING, &args![a.this_obj]).u32() != 0;
    if playing || state == 1 || state == 2 {
        e.call(RADIO_SWITCH, &args![a.this_obj, 0u32]);
        e.mem.set_u32(base + ACTIVATOR_RADIO_STATION, station);
        e.call(RADIO_SWITCH, &args![a.this_obj, 1u32]);
        e.mem.set_u32(base + ACTIVATOR_RADIO_STATION, original);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetTalkingActivatorActor_Execute.
/// The id of the talking activator's actor in the result's low word, 0 for none; echoed
/// `GetTalkingActivatorActor >> 0x%X` (the result's double, as 5.28 passes it). Not a talking
/// activator: the result 0, no echo.
fn get_talking_activator_actor(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let activator = read.form(0);
    if read.ok && activator != 0 && is_type(e, activator, VTBL_TALKING_ACTIVATOR) {
        let actor = e.mem.u32(activator + TALKING_ACTIVATOR_ACTOR);
        if actor != 0 {
            let id = crate::systems::form_id(e, actor);
            a.set_form_result(e, id);
        }
        let result = e.mem.f64(a.result);
        console_echo(e, "GetTalkingActivatorActor >> 0x%X", &args![result]);
    }
    handled(true)
}

// ---- hotkeys and mines ----

/// `PlayerCharacter::GetSingleton()`'s pointer (`011DEA3C`).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetHotkeySlot_Execute.
/// The hotkey slot (1 to 8: the `ExtraHotkey` index and 1) of the item the calling inventory
/// reference stands for: an armor, a weapon or a chem in the player's inventory with extra data
/// that has the hotkey; else 0 (not an inventory reference, another container, another kind of
/// item, no extra data or no hotkey). No calling reference: 0 (5.28 reads its id unchecked).
fn get_hotkey_slot(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj == 0 {
        return handled(true);
    }
    let id = crate::systems::form_id(e, a.this_obj);
    if !invref::for_ref_id(e, id) {
        return handled(true);
    }
    let Some((container, item, xdata)) =
        invref::get(e, id).map(|r| (r.container, r.data.item, r.data.xdata))
    else {
        return handled(true);
    };
    if container != e.global::<u32>(PLAYER_SINGLETON) || item == 0 {
        return handled(true);
    }
    if !matches!(
        e.mem.u8(item + FORM_TYPE),
        TYPE_ARMOR | TYPE_WEAPON | TYPE_ALCHEMY_ITEM
    ) || xdata == 0
    {
        return handled(true);
    }
    let hotkey = invref::get_by_type(e, xdata, EXTRA_HOTKEY);
    if hotkey != 0 {
        let slot = f64::from(e.mem.u8(hotkey + EXTRA_FIELD)) + 1.0;
        a.set_result(e, slot);
    }
    handled(true)
}

/// `Projectile::projFlags` (+0xC8, bit 0x200 set once the mine is triggered) and
/// `BGSProjectile::projFlags` (+0x60, a short).
const PROJECTILE_FLAGS: u32 = 0xc8;
const PROJECTILE_BASE_FLAGS: u32 = 0x60;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetMineArmedEx_Execute.
/// The result 1 for a grenade projectile (a placed mine) that is not yet triggered (`0x200`
/// clear in its flags) and whose base projectile has the explosion (`0x2`), alt trigger (`0x4`)
/// and can-be-disabled (`0x20`) flags and not the detonates one (`0x400`). In every other case
/// the result is left as it was, as 5.28 leaves it, also with no calling reference or a base
/// form that is missing (5.28 reads both unchecked).
fn get_mine_armed_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let mine = a.this_obj;
    if mine != 0
        && e.mem.u8(mine + FORM_TYPE) == TYPE_GRENADE_PROJECTILE
        && e.mem.u32(mine + PROJECTILE_FLAGS) & 0x200 == 0
    {
        let base = e.mem.u32(mine + REFR_BASE);
        if base != 0 && e.mem.u16(base + PROJECTILE_BASE_FLAGS) & 0x426 == 0x26 {
            a.set_result(e, 1.0);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "references_tests.rs"]
mod tests;
