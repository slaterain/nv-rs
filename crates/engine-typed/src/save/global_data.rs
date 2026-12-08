//! `BGSSaveLoadGlobalData` (`fallout_misc/bgssaveloadglobaldata.rs`): the per-type save, load,
//! init, finish and revert dispatchers of the save's global data, the location data around the
//! player, the globals and effects maps, and the small `NiTMap<TESGlobal *, bool>` they use.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. The few float paths follow the translation's x87 helpers,
//! so they round as the exe does.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine, Ret};

/// `SaveGameWarning` (`00845cc0`, `cdecl`, format and arguments).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// "SAVELOAD: Unknown global data type %i in SaveGlobalData()".
const UNKNOWN_TYPE_WARNING: u32 = 0x0107_f5a4;
/// The `TES` singleton pointer.
const TES: u32 = 0x011d_ea10;
/// The player singleton pointer (`PlayerCharacter*`).
const PLAYER: u32 = 0x011d_ea3c;
/// The `TESDataHandler` singleton pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The `ProcessLists` object (passed by address).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The `CombatManager` singleton pointer.
const COMBAT_MANAGER: u32 = 0x011f_1958;
/// The `BGSSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

/// The data-type save handlers of `0084bcd0`.
const MISC_STATS_SAVE: u32 = 0x004d_5fa0;
const TES_SAVE_GAME: u32 = 0x0045_9490;
const PROCESS_LISTS_SAVE_GAME: u32 = 0x0097_5840;
const COMBAT_MANAGER_SAVE_GAME: u32 = 0x0099_32d0;
const INTERFACE_SAVE: u32 = 0x0070_66d0;
const SKY_GET_INSTANCE: u32 = 0x0046_dd00;
const SKY_SAVE_GAME: u32 = 0x0063_eb70;
const ACTOR_CAUSE_SAVE_LIST: u32 = 0x0066_e6d0;
const FALLOUT_RADIO_SAVE_GAME: u32 = 0x0083_66e0;
const FALLOUT_AUDIO_SAVE_GAME: u32 = 0x0082_ec40;
const PROCESS_LISTS_SAVE_REST: u32 = 0x0045_34f0;
/// `00865e50` (`thiscall` on the save buffer: data, size, a word passed as 0).
const BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
/// `BGSSaveGameBuffer::SaveFormID` (`00865df0`, `thiscall`: form, a word passed as 0).
const BUFFER_SAVE_FORM_ID: u32 = 0x0086_5df0;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (`00865f20`, `thiscall`).
const BUFFER_START_VARIABLE_SIZED: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue` (`00865ff0`, `thiscall`: value, position).
const BUFFER_SAVE_VARIABLE_SIZED: u32 = 0x0086_5ff0;
/// `TES::GetWorldSpace` (`004fd3e0`, `thiscall`).
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `0059bb30` (`thiscall`): the word at +0x24.
const TES_WORD_24: u32 = 0x0059_bb30;
/// `TESObjectREFR::GetWorldSpace` (`00575d70`, `thiscall`).
const REFR_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `008d6f30` (`thiscall`): the player's other form saved when it has no worldspace.
const PLAYER_SAVED_FORM: u32 = 0x008d_6f30;
/// `00436aa0` (`thiscall`): the address of three words to save.
const PLAYER_POSITION_WORDS: u32 = 0x0043_6aa0;
/// `0078d6b0` (`cdecl`, the buffer; loading-menu unit).
const LOADING_MENU_SAVE: u32 = 0x0078_d6b0;
/// `00461190` (`thiscall`): the data handler's global list (first node).
const DATA_HANDLER_GLOBALS: u32 = 0x0046_1190;
/// `00549580` (`thiscall`, a `bool` in AL): globals for which it answers true are skipped.
const GLOBAL_SKIP: u32 = 0x0054_9580;
/// `TESGlobal`'s value getter (`00526ac0`; result in ST0).
const GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
/// `0043b5d0` (`thiscall` on `TES`): a list (first node) of entries whose objects `0084cf30`
/// saves.
const TES_EFFECT_LIST: u32 = 0x0043_b5d0;
/// `00529990` (`cdecl`, no words): `FLD dword [011c96fc]`.
const GLOBAL_VALUE: u32 = 0x0052_9990;
/// `0047c860` (`thiscall`, result in ST0).
const FLOAT_GETTER: u32 = 0x0047_c860;
/// `00441110` (`thiscall`): a word saved as a form id.
const WORD_GETTER: u32 = 0x0044_1110;
/// `0084d030` (`thiscall`, `this` + 0xc as a `float` in ST0): not in this batch, called by
/// address from `0084cf30`.
const FLOAT_AT_0C: u32 = 0x0084_d030;

// ---- The load side's handlers ----------------------------------------------
const MISC_STATS_LOAD_GAME: u32 = 0x004d_6020;
const TES_LOAD_GAME: u32 = 0x0045_95e0;
const PROCESS_LISTS_LOAD_GAME: u32 = 0x0097_5930;
const COMBAT_MANAGER_LOAD_GAME: u32 = 0x0099_3440;
const INTERFACE_LOAD_GAME: u32 = 0x0070_6860;
const SKY_LOAD_GAME: u32 = 0x0063_ecb0;
const ACTOR_CAUSE_LOAD_LIST: u32 = 0x0066_e750;
const FALLOUT_RADIO_LOAD_GAME: u32 = 0x0083_68b0;
const FALLOUT_AUDIO_LOAD_GAME: u32 = 0x0082_ec60;
const UNKNOWN_LOAD_TYPE: u32 = 0x0107_f5e0;
const UNKNOWN_INIT_TYPE: u32 = 0x0107_f61c;
const UNKNOWN_FINISH_TYPE: u32 = 0x0107_f658;
const UNKNOWN_REVERT_TYPE: u32 = 0x0107_f698;
const PROCESS_LISTS_INIT: u32 = 0x0097_5af0;
const COMBAT_MANAGER_INIT_LOAD_GAME: u32 = 0x0099_3600;
const ACTOR_CAUSE_INIT_LOAD_LIST: u32 = 0x0066_e810;
const FALLOUT_RADIO_INIT_LOAD_GAME: u32 = 0x0083_6af0;
const TES_FINISH: u32 = 0x0045_9750;
const COMBAT_MANAGER_FINISH: u32 = 0x0099_3790;
const INTERFACE_FINISH_LOAD_GAME: u32 = 0x0070_6a90;
const FALLOUT_RADIO_FINISH_LOAD_GAME: u32 = 0x0083_6e20;
const MISC_STATS_REVERT: u32 = 0x004d_60c0;
const TES_REVERT: u32 = 0x0045_9840;
const PROCESS_LISTS_REVERT: u32 = 0x0097_5b60;
const COMBAT_MANAGER_REVERT: u32 = 0x0099_3800;
const INTERFACE_REVERT: u32 = 0x0070_6ae0;
const ACTOR_CAUSE_REVERT: u32 = 0x0066_e910;
const FALLOUT_RADIO_REVERT: u32 = 0x0083_6ef0;
const PROCESS_LISTS_REVERT_REST: u32 = 0x0097_5c50;
/// `BGSLoadGameBuffer` constructor and destructor on a 0x10-byte local.
const LOAD_BUFFER_CONSTRUCT: u32 = 0x0086_46b0;
const LOAD_BUFFER_DESTRUCT: u32 = 0x0086_46f0;
/// The load buffer's reads (`thiscall`): `LoadFormID`, `LoadData` (destination, byte count) and
/// `LoadVariableSizedValue`.
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;
const BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const BUFFER_LOAD_VARIABLE_SIZED: u32 = 0x0086_4a60;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`: object, offset, source type, target type, by
/// reference) and its type descriptors.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_GLOBAL_TYPE: u32 = 0x0118_3ad4;
const CAST_IMAGE_SPACE_MODIFIER_TYPE: u32 = 0x0118_62b8;
const CAST_WORLD_SPACE_TYPE: u32 = 0x0118_3fd0;
const CAST_REFERENCE_TYPE: u32 = 0x0118_41cc;
/// `004839c0` (`cdecl`, a form id): the loaded form with that id, or 0.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `BGSReconstructFormsInAllFilesMap::AddForm` (`00843630`, `thiscall`: form, word).
const RECONSTRUCT_ADD_FORM: u32 = 0x0084_3630;
/// The global map's removal (`00405430`), iteration (`004b9ba0` first position, `0096a400`
/// next: position, key and value addresses) and emptying (`00438af0`).
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const GLOBAL_MAP_NEXT: u32 = 0x0096_a400;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `0046dce0` (`thiscall` on a global, a `float`): sets its value.
const GLOBAL_SET_VALUE: u32 = 0x0046_dce0;
/// The `NiTMapBase<.., TESGlobal *, bool>` and `NiTMap<TESGlobal *, bool>` vtables.
const GLOBAL_MAP_BASE_VTABLE: u32 = 0x0107_f734;
const GLOBAL_MAP_VTABLE: u32 = 0x0107_f714;
/// The allocator (`00aa1070`), `memset` (`00403d30`) and the free (`00aa10f0`).
const ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x0040_3d30;
const FREE: u32 = 0x00aa_10f0;
/// `operator delete` (`00401030`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `ImageSpaceModifierInstanceForm::Trigger` (`005299a0`, `cdecl`: modifier, a `float`, 0),
/// `006694c0` (`thiscall` on the instance, a `float`) and the float it is given less
/// (`011c3c08`).
const IMAGE_SPACE_TRIGGER: u32 = 0x0052_99a0;
const INSTANCE_SET_TIME: u32 = 0x0066_94c0;
const EFFECT_TIME: u32 = 0x011c_3c08;
/// `RevertEffects`' callees.
const REVERT_FIRST: u32 = 0x004e_0870;
const REVERT_SECOND: u32 = 0x004d_efb0;
const SHARED_OBJECT: u32 = 0x0045_a190;
const REVERT_OBJECT: u32 = 0x00c5_0930;
const LIST_REMOVE: u32 = 0x0063_1620;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const EFFECT_SET_TIME: u32 = 0x0063_f790;
/// `vprintf`-like output (`00ecbe60`, `cdecl`: format, argument list).
const PRINT_FORMATTED: u32 = 0x00ec_be60;

// Typed from 0084bcd0
/// `BGSSaveLoadGlobalData::SaveGlobalData` (Xbox PDB; `cdecl (type, buffer)`): saves one global
/// data type into the save buffer and answers true; an unknown type is reported and answers
/// false.
pub fn bgs_save_load_global_data_save_global_data(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        0 => {
            e.call(MISC_STATS_SAVE, &args![buffer]);
        }
        1 => bgs_save_load_global_data_save_location_data(e, buffer),
        2 => {
            let tes: u32 = e.global(TES);
            e.call(TES_SAVE_GAME, &args![tes, buffer]);
        }
        3 => bgs_save_load_global_data_save_globals(e, buffer),
        4 => {
            e.call(PROCESS_LISTS_SAVE_GAME, &args![PROCESS_LISTS, buffer]);
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            e.call(COMBAT_MANAGER_SAVE_GAME, &args![manager, buffer]);
        }
        6 => {
            e.call(INTERFACE_SAVE, &args![buffer]);
        }
        7 => fn_0084cf30(e, buffer),
        8 => {
            let sky = e.call(SKY_GET_INSTANCE, &args![]).u32();
            e.call(SKY_SAVE_GAME, &args![sky, buffer]);
        }
        9 => {
            e.call(ACTOR_CAUSE_SAVE_LIST, &args![buffer]);
        }
        10 => {
            e.call(FALLOUT_RADIO_SAVE_GAME, &args![buffer]);
        }
        11 => {
            e.call(FALLOUT_AUDIO_SAVE_GAME, &args![buffer]);
        }
        1000 => {
            e.call(PROCESS_LISTS_SAVE_REST, &args![PROCESS_LISTS, buffer]);
        }
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_TYPE_WARNING, kind]);
            return false;
        }
    }
    true
}

// Typed from 0084c490
/// `BGSSaveLoadGlobalData::SaveLocationData` (Xbox PDB; `cdecl (buffer)`): saves the data
/// handler's word at +0x208, the current worldspace as a form id, the `TES` words at +0x24 and
/// +0x28, the player's worldspace (or `008d6f30`'s form) as a form id and the three words at
/// `00436aa0`'s address, then runs `0078d6b0(buffer)`.
pub fn bgs_save_load_global_data_save_location_data(e: &mut Engine, buffer: u32) {
    e.with_stack(0x1c, |e, locals| {
        let base = locals.addr();
        let handler: u32 = e.global(DATA_HANDLER);
        let word = fn_0084c580(e, Ptr::new(handler));
        e.mem.set_u32(base + 8, word);
        e.call(BUFFER_SAVE_DATA, &args![buffer, base + 8, 4u32, 0u32]);
        let tes: u32 = e.global(TES);
        let world = e.call(TES_GET_WORLD_SPACE, &args![tes]).u32();
        e.call(BUFFER_SAVE_FORM_ID, &args![buffer, world, 0u32]);
        let tes: u32 = e.global(TES);
        let first = e.call(TES_WORD_24, &args![tes]).u32();
        e.mem.set_u32(base + 0xc, first);
        let tes: u32 = e.global(TES);
        let second = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tes));
        e.mem.set_u32(base + 4, second);
        e.call(BUFFER_SAVE_DATA, &args![buffer, base + 0xc, 4u32, 0u32]);
        e.call(BUFFER_SAVE_DATA, &args![buffer, base + 4, 4u32, 0u32]);
        let player: u32 = e.global(PLAYER);
        let mut world = e.call(REFR_GET_WORLD_SPACE, &args![player]).u32();
        if world == 0 {
            let player: u32 = e.global(PLAYER);
            world = e.call(PLAYER_SAVED_FORM, &args![player]).u32();
        }
        e.call(BUFFER_SAVE_FORM_ID, &args![buffer, world, 0u32]);
        let player: u32 = e.global(PLAYER);
        let source = e.call(PLAYER_POSITION_WORDS, &args![player]).u32();
        for i in 0..3 {
            let value = e.mem.u32(source.wrapping_add(4 * i));
            e.mem.set_u32(base + 0x10 + 4 * i, value);
        }
        e.call(BUFFER_SAVE_DATA, &args![buffer, base + 0x10, 0xcu32, 0u32]);
        e.call(LOADING_MENU_SAVE, &args![buffer]);
    });
}

// Typed from 0084c580
/// The word at +0x208 (`thiscall`; no Xbox PDB name; called on the data handler).
pub fn fn_0084c580(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x208))
}

// Typed from 0084cc90
/// `BGSSaveLoadGlobalData::SaveGlobals` (Xbox PDB; `cdecl (buffer)`): a variable-sized count
/// followed by, for each global of the data handler's list that `00549580` does not skip, its
/// form id and its value as a `float`.
pub fn bgs_save_load_global_data_save_globals(e: &mut Engine, buffer: u32) {
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = e.call(DATA_HANDLER_GLOBALS, &args![handler]).u32();
    let mut count = 0u32;
    let start = e.call(BUFFER_START_VARIABLE_SIZED, &args![buffer]).u32();
    e.with_stack(4, |e, value| {
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let global = e.mem.u32(slot);
            if global != 0 && !e.call(GLOBAL_SKIP, &args![global]).bool() {
                e.call(BUFFER_SAVE_FORM_ID, &args![buffer, global, 0u32]);
                let v = e.call(GLOBAL_GET_VALUE, &args![global]).f64();
                e.mem.set_u32(value.addr(), x87_store32(v));
                e.call(BUFFER_SAVE_DATA, &args![buffer, value, 4u32, 0u32]);
                count = count.wrapping_add(1);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    e.call(BUFFER_SAVE_VARIABLE_SIZED, &args![buffer, count, start]);
}

// Typed from 0084cf30
/// Saves global data type 7 (`cdecl (buffer)`; no Xbox PDB name): a variable-sized count followed
/// by, for each entry of `TES`'s `0043b5d0` list whose object exists, lacks bit 0 of +0x18 and has
/// a vtable +0x94 object, that object's `float` at +0xC, the `float` at `011c96fc` less
/// `0047c860` of it, and `00441110` of it as a form id.
pub fn fn_0084cf30(e: &mut Engine, buffer: u32) {
    let mut count = 0u32;
    let start = e.call(BUFFER_START_VARIABLE_SIZED, &args![buffer]).u32();
    let tes: u32 = e.global(TES);
    let mut node = e.call(TES_EFFECT_LIST, &args![tes]).u32();
    e.with_stack(8, |e, locals| {
        let base = locals.addr();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if object != 0 && !fn_0084d050(e, Ptr::new(object)) {
                let inner = e.vcall(object, 0x94, &args![]).u32();
                if inner != 0 {
                    let first = e.call(FLOAT_AT_0C, &args![inner]).f64();
                    e.mem.set_u32(base + 4, x87_store32(first));
                    e.call(BUFFER_SAVE_DATA, &args![buffer, base + 4, 4u32, 0u32]);
                    let now = e.call(GLOBAL_VALUE, &args![]).f64();
                    let then = e.call(FLOAT_GETTER, &args![inner]).f64();
                    e.mem.set_u32(base, x87_store32(x87_sub(now, then)));
                    e.call(BUFFER_SAVE_DATA, &args![buffer, base, 4u32, 0u32]);
                    let form = e.call(WORD_GETTER, &args![inner]).u32();
                    e.call(BUFFER_SAVE_FORM_ID, &args![buffer, form, 0u32]);
                    count = count.wrapping_add(1);
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    e.call(BUFFER_SAVE_VARIABLE_SIZED, &args![buffer, count, start]);
}

// Typed from 0084d050
/// Whether bit 0 of the word at +0x18 is set (`thiscall`; no Xbox PDB name).
pub fn fn_0084d050(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x18)) & 1 != 0
}

// Typed from 0084d310
/// A hash map's set (`thiscall (this; key, value byte)`; no Xbox PDB name; the map's vtable gives
/// +0x04 the bucket of a key, +0x08 whether two keys are equal, +0x0C node set-up, +0x14 a new
/// node; buckets at +8, count at +0xC; nodes hold the next node, the key at +4 and the byte at
/// +8): an existing key's byte is replaced, else a new node is put at the head of the key's
/// bucket and the count grows.
pub fn fn_0084d310(e: &mut Engine, this: Ptr, key: u32, value: u8) {
    let map = this.addr();
    let bucket = e.vcall(map, 4, &args![key]).u32();
    let buckets = e.mem.u32(map.wrapping_add(8));
    let mut node = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node.wrapping_add(4));
        if e.vcall(map, 8, &args![key, node_key]).bool() {
            e.mem.set_u8(node.wrapping_add(8), value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(map, 0x14, &args![]).u32();
    e.vcall(map, 0xc, &args![node, key, u32::from(value)]);
    let slot = e
        .mem
        .u32(map.wrapping_add(8))
        .wrapping_add(bucket.wrapping_mul(4));
    let head = e.mem.u32(slot);
    e.mem.set_u32(node, head);
    let slot = e
        .mem
        .u32(map.wrapping_add(8))
        .wrapping_add(bucket.wrapping_mul(4));
    e.mem.set_u32(slot, node);
    let count = e.mem.u32(map.wrapping_add(0xc));
    e.mem.set_u32(map.wrapping_add(0xc), count.wrapping_add(1));
}

// Typed from 0084c270
/// Unnamed in the engine map (`cdecl`, one word): reverts the global data types 0 to 0xB and
/// 0x3E8 (`0084c2a0(0, 0xC, flag)`, then `0084c2a0(1000, 1001, flag)`), the flag passed
/// zero-extended from its low byte.
pub fn fn_0084c270(e: &mut Engine, flag: u8) {
    e.call(0x0084_c2a0, &args![0u32, 0xcu32, u32::from(flag)]);
    e.call(0x0084_c2a0, &args![0x3e8u32, 0x3e9u32, u32::from(flag)]);
}

// Typed from 0084be40
/// `BGSSaveLoadGlobalData::LoadGlobalData` (Xbox PDB; `cdecl (type, buffer)`): loads one global
/// data type and answers true; an unknown type is reported and answers false.
pub fn bgs_save_load_global_data_load_global_data(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        0 => {
            e.call(MISC_STATS_LOAD_GAME, &args![buffer]);
        }
        1 => fn_0084c5a0(e, buffer),
        2 => {
            let tes: u32 = e.global(TES);
            e.call(TES_LOAD_GAME, &args![tes, buffer]);
        }
        3 => bgs_save_load_global_data_load_globals(e, buffer),
        4 => {
            e.call(PROCESS_LISTS_LOAD_GAME, &args![PROCESS_LISTS, buffer]);
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            e.call(COMBAT_MANAGER_LOAD_GAME, &args![manager, buffer]);
        }
        6 => {
            e.call(INTERFACE_LOAD_GAME, &args![buffer]);
        }
        7 => bgs_save_load_global_data_load_effects(e, buffer),
        8 => {
            let sky = e.call(SKY_GET_INSTANCE, &args![]).u32();
            e.call(SKY_LOAD_GAME, &args![sky, buffer]);
        }
        9 => {
            e.call(ACTOR_CAUSE_LOAD_LIST, &args![buffer]);
        }
        10 => {
            e.call(FALLOUT_RADIO_LOAD_GAME, &args![buffer]);
        }
        11 => {
            e.call(FALLOUT_AUDIO_LOAD_GAME, &args![buffer]);
        }
        1000 => {
            e.call(PROCESS_LISTS_SAVE_REST, &args![PROCESS_LISTS, buffer]);
        }
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_LOAD_TYPE, kind]);
            return false;
        }
    }
    true
}

/// Runs `per_type(type, &buffer)` for each type from `first` below `end` with a
/// `BGSLoadGameBuffer` local (`008646b0`, destroyed by `008646f0`).
fn for_each_type(e: &mut Engine, first: u32, end: u32, per_type: impl Fn(&mut Engine, u32, u32)) {
    e.with_stack(0x10, |e, buffer| {
        e.call(LOAD_BUFFER_CONSTRUCT, &args![buffer]);
        let mut kind = first;
        while kind < end {
            per_type(e, kind, buffer.addr());
            kind = kind.wrapping_add(1);
        }
        e.call(LOAD_BUFFER_DESTRUCT, &args![buffer]);
    });
}

// Typed from 0084bfb0
/// Initialises the global data types from `first` below `end` (unnamed in the engine map;
/// `cdecl`): `0084c030` on each with a `BGSLoadGameBuffer` local.
pub fn fn_0084bfb0(e: &mut Engine, first: u32, end: u32) {
    for_each_type(e, first, end, |e, kind, buffer| {
        fn_0084c030(e, kind, buffer);
    });
}

// Typed from 0084c030
/// Initialises one global data type before a load (`cdecl (type, buffer)`): 4, 5, 9 and 10 run
/// their handler and answer true; 0..=3, 6..=8, 11 and 1000 answer false; other types are
/// reported and answer false.
pub fn fn_0084c030(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        4 => {
            e.call(PROCESS_LISTS_INIT, &args![PROCESS_LISTS, buffer]);
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            e.call(COMBAT_MANAGER_INIT_LOAD_GAME, &args![manager, buffer]);
            true
        }
        9 => {
            e.call(ACTOR_CAUSE_INIT_LOAD_LIST, &args![buffer]);
            true
        }
        10 => {
            e.call(FALLOUT_RADIO_INIT_LOAD_GAME, &args![buffer]);
            true
        }
        0..=3 | 6..=8 | 11 | 1000 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_INIT_TYPE, kind]);
            false
        }
    }
}

// Typed from 0084c110
/// Finishes loading the global data types from `first` below `end` (unnamed in the engine map;
/// `cdecl`): `0084c190` on each with a `BGSLoadGameBuffer` local.
pub fn fn_0084c110(e: &mut Engine, first: u32, end: u32) {
    for_each_type(e, first, end, |e, kind, buffer| {
        fn_0084c190(e, kind, buffer);
    });
}

// Typed from 0084c190
/// Finishes loading one global data type (`cdecl (type, buffer)`): 2, 5, 6 and 10 run their
/// handler and answer true; 0, 1, 3, 4, 7..=9, 11 and 1000 answer false; other types are
/// reported and answer false.
pub fn fn_0084c190(e: &mut Engine, kind: u32, buffer: u32) -> bool {
    match kind {
        2 => {
            let tes: u32 = e.global(TES);
            e.call(TES_FINISH, &args![tes, buffer]);
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            e.call(COMBAT_MANAGER_FINISH, &args![manager, buffer]);
            true
        }
        6 => {
            e.call(INTERFACE_FINISH_LOAD_GAME, &args![buffer]);
            true
        }
        10 => {
            e.call(FALLOUT_RADIO_FINISH_LOAD_GAME, &args![buffer]);
            true
        }
        0 | 1 | 3 | 4 | 7..=9 | 11 | 1000 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_FINISH_TYPE, kind]);
            false
        }
    }
}

// Typed from 0084c2a0
/// Reverts the global data types from `first` below `end` (unnamed in the engine map; `cdecl`:
/// first, end, a flag byte): `0084c330` on each with a `BGSLoadGameBuffer` local and the flag
/// zero-extended.
pub fn fn_0084c2a0(e: &mut Engine, first: u32, end: u32, flag: u8) {
    for_each_type(e, first, end, |e, kind, buffer| {
        fn_0084c330(e, kind, buffer, flag);
    });
}

// Typed from 0084c330
/// Reverts one global data type (`cdecl`: type, buffer, a flag byte): the jump table's handlers
/// answer true; 1, 8 and type 3 without the flag answer false; other types are reported and
/// answer false.
pub fn fn_0084c330(e: &mut Engine, kind: u32, buffer: u32, flag: u8) -> bool {
    match kind {
        0 => {
            e.call(MISC_STATS_REVERT, &args![buffer]);
            true
        }
        2 => {
            let tes: u32 = e.global(TES);
            e.call(TES_REVERT, &args![tes, buffer]);
            true
        }
        3 => {
            if flag != 0 {
                fn_0084ced0(e);
                true
            } else {
                false
            }
        }
        4 => {
            e.call(PROCESS_LISTS_REVERT, &args![PROCESS_LISTS, buffer]);
            true
        }
        5 => {
            let manager: u32 = e.global(COMBAT_MANAGER);
            e.call(COMBAT_MANAGER_REVERT, &args![manager, buffer]);
            true
        }
        6 => {
            e.call(INTERFACE_REVERT, &args![buffer]);
            true
        }
        7 => {
            bgs_save_load_global_data_revert_effects(e);
            true
        }
        9 => {
            e.call(ACTOR_CAUSE_REVERT, &args![buffer]);
            true
        }
        10 => {
            e.call(FALLOUT_RADIO_REVERT, &args![buffer]);
            true
        }
        11 => {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words buffer);
            true
        }
        1000 => {
            e.call(PROCESS_LISTS_REVERT_REST, &args![PROCESS_LISTS, buffer]);
            true
        }
        1 | 8 => false,
        _ => {
            e.call(SAVE_GAME_WARNING, &args![UNKNOWN_REVERT_TYPE, kind]);
            false
        }
    }
}

/// `0084c5a0`'s remaining callees.
const LOADING_MENU_LOAD: u32 = 0x0078_d770;
const TES_SET_WORLD_SPACE: u32 = 0x0045_8200;
const TES_WORD_X: u32 = 0x0070_37c0;
const TES_WORD_Y: u32 = 0x0061_cc40;
const REFR_ROTATION: u32 = 0x0043_0830;
const POSITION_PLAYER: u32 = 0x0093_c200;
const POSITION_PLAYER_EXTERIOR: u32 = 0x0093_cce0;
const CENTER_ON_CELL: u32 = 0x0093_db60;
const WORLD_HAS_BORDER_REGION: u32 = 0x0058_6260;
const BORDER_OBJECT: u32 = 0x011e_08e0;
const BORDER_BYTE: u32 = 0x0040_8d60;
const WORLD_TEST_POSITION: u32 = 0x0058_8d10;
const TES_UPDATE_CURRENT_GRID_CELL: u32 = 0x0045_2580;
const TES_SET_GRID: u32 = 0x0045_7d70;
const HANDLER_CELL_AT: u32 = 0x0046_1c20;
const CELL_GET_3D: u32 = 0x0054_5cb0;
const CELL_REMOVE_REFERENCE: u32 = 0x0054_ca90;
const TES_CELL_POSITION: u32 = 0x0045_4450;
/// `00406d90` (`cdecl`, a `float`): the integer the cell coordinate is made from.
const FLOAT_TO_INT: u32 = 0x0040_6d90;
/// `00401170` (`thiscall` on a form): its type byte.
const FORM_TYPE: u32 = 0x0040_1170;
/// The fallback of `0084c5a0`: the data handler's quest list (`00455600`), the quest's member
/// at +0x30 read by `00408da0` (its text) and `0048cee0` (its length), `strstr` (`00ec7750`),
/// the debug texts, the player's word at +0xE4C, `0095f530` (on the player: 0, 0xFF), the text
/// of the setting at `011de25c` (`00403df0`), `strtol` (`00ec8d08`), the world space
/// `000da726` and its cells.
const HANDLER_QUESTS: u32 = 0x0045_5600;
const STRING_TEXT: u32 = 0x0040_8da0;
const STRING_LENGTH: u32 = 0x0048_cee0;
const STRSTR: u32 = 0x00ec_7750;
const QUEST_DEBUG_FORMAT: u32 = 0x0107_f6e4;
const PATCH_DEBUG_TEXT: u32 = 0x0107_f6d4;
const PLAYER_QUEST_WORD: u32 = 0xe4c;
const PLAYER_POSITION: u32 = 0x0095_f530;
const START_REFERENCE_SETTING: u32 = 0x011d_e25c;
const SETTING_TEXT: u32 = 0x0040_3df0;
const STRTOL: u32 = 0x00ec_8d08;
const DEFAULT_WORLD_SPACE_ID: u32 = 0x000d_a726;
const WORLD_CELL_AT: u32 = 0x0058_75a0;
const WORLD_LOAD_CELL: u32 = 0x0058_5b30;
const HANDLER_NEW_CELL: u32 = 0x0046_1330;
const TES_RESET: u32 = 0x0045_39a0;
const GARBAGE_CLEAR_ALL: u32 = 0x0086_8d70;
const FINISH_LOAD: u32 = 0x00c4_59d0;

/// `PlayerCharacter::PositionPlayer` (or `PositionPlayerExterior`) on the player with the three
/// position words at `position`, the three words at `00430830`'s address of `source`, the cell
/// or world space and `last`.
fn position_player_at(
    e: &mut Engine,
    function: u32,
    source: u32,
    position: [u32; 3],
    place: u32,
    last: u32,
) {
    let other = e.call(REFR_ROTATION, &args![source]).u32();
    let r = [
        e.mem.u32(other),
        e.mem.u32(other.wrapping_add(4)),
        e.mem.u32(other.wrapping_add(8)),
    ];
    let player: u32 = e.global(PLAYER);
    e.call(
        function,
        &args![
            player,
            position[0],
            position[1],
            position[2],
            r[0],
            r[1],
            r[2],
            place,
            last
        ],
    );
}

// Typed from 0084c5a0
/// Loads global data type 1, the location (`cdecl (buffer)`): reads the saved location words and
/// either positions the player in a cell or world space, or falls back to the start reference or
/// a default cell; the save-load flag bits 0x20 and 0x40 mark those paths.
pub fn fn_0084c5a0(e: &mut Engine, buffer: u32) {
    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let first_word = ebp - 0x18;
        let x_at = ebp - 0x14;
        let y_at = ebp - 0x1c;
        let position = ebp - 0xc;
        let point = ebp - 0x44;
        e.call(BUFFER_LOAD_DATA, &args![buffer, first_word, 4u32]);
        let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let world = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, CAST_SOURCE_TYPE, CAST_WORLD_SPACE_TYPE, 0u32],
            )
            .u32();
        e.call(BUFFER_LOAD_DATA, &args![buffer, x_at, 4u32]);
        e.call(BUFFER_LOAD_DATA, &args![buffer, y_at, 4u32]);
        let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
        let location = e.call(LOOKUP_FORM, &args![id]).u32();
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        e.call(BUFFER_LOAD_DATA, &args![buffer, position, 0xcu32]);
        e.call(LOADING_MENU_LOAD, &args![buffer]);
        let saved_position = |e: &Engine| {
            [
                e.mem.u32(position),
                e.mem.u32(position.wrapping_add(4)),
                e.mem.u32(position.wrapping_add(8)),
            ]
        };
        let mut placed = true;
        if location == 0 {
            placed = false;
        } else if e.call(FORM_TYPE, &args![location]).u32() == 0x39 {
            let player: u32 = e.global(PLAYER);
            if e.call(PLAYER_SAVED_FORM, &args![player]).u32() != location {
                let player: u32 = e.global(PLAYER);
                let p = saved_position(e);
                position_player_at(e, POSITION_PLAYER, player, p, location, 0);
            }
            if world != 0 {
                let tes: u32 = e.global(TES);
                e.call(TES_SET_WORLD_SPACE, &args![tes, world]);
            }
            let tes: u32 = e.global(TES);
            let x = e.mem.u32(x_at);
            e.call(TES_WORD_X, &args![tes, x]);
            let tes: u32 = e.global(TES);
            let y = e.mem.u32(y_at);
            e.call(TES_WORD_Y, &args![tes, y]);
        } else if e.call(FORM_TYPE, &args![location]).u32() == 0x41 {
            if world != 0 {
                let tes: u32 = e.global(TES);
                e.call(TES_SET_WORLD_SPACE, &args![tes, world]);
            }
            let space = location;
            if e.call(WORLD_HAS_BORDER_REGION, &args![space]).bool() {
                let byte_at = e.call(BORDER_BYTE, &args![BORDER_OBJECT]).u32();
                if e.mem.u8(byte_at) != 0
                    && !e.call(WORLD_TEST_POSITION, &args![space, position]).bool()
                {
                    placed = false;
                }
            }
            if placed {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                let x = (e.mem.u32(x_at) << 12) as i32;
                e.mem.set_u32(point, x87_store32(f64::from(x)));
                let y = (e.mem.u32(y_at) << 12) as i32;
                e.mem
                    .set_u32(point.wrapping_add(4), x87_store32(f64::from(y)));
                e.mem.set_u32(point.wrapping_add(8), 0);
                let tes: u32 = e.global(TES);
                e.call(TES_UPDATE_CURRENT_GRID_CELL, &args![tes, point, 0u32]);
                let tes: u32 = e.global(TES);
                e.call(TES_SET_GRID, &args![tes, 1u32, location, 0u32]);
                let x_bits = x87_quiet_bits(e.mem.u32(position));
                let cell_x = (e.call(FLOAT_TO_INT, &args![x_bits]).i32() >> 12).cast_unsigned();
                let y_bits = x87_quiet_bits(e.mem.u32(position.wrapping_add(4)));
                let cell_y = (e.call(FLOAT_TO_INT, &args![y_bits]).i32() >> 12).cast_unsigned();
                let handler: u32 = e.global(DATA_HANDLER);
                let mut cell = e
                    .call(
                        HANDLER_CELL_AT,
                        &args![handler, cell_x, cell_y, space, 0u32],
                    )
                    .u32();
                if cell == 0 || e.call(CELL_GET_3D, &args![cell]).u32() == 0 {
                    let player: u32 = e.global(PLAYER);
                    if e.call(PLAYER_SAVED_FORM, &args![player]).u32() != 0 {
                        let player: u32 = e.global(PLAYER);
                        let parent = e.call(PLAYER_SAVED_FORM, &args![player]).u32();
                        e.call(CELL_REMOVE_REFERENCE, &args![parent, player]);
                    }
                    let tes: u32 = e.global(TES);
                    e.call(TES_CELL_POSITION, &args![tes, point]);
                    let handler: u32 = e.global(DATA_HANDLER);
                    cell = e
                        .call(
                            HANDLER_CELL_AT,
                            &args![handler, cell_x, cell_y, space, 1u32],
                        )
                        .u32();
                }
                if cell != 0 {
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    fn_0084cbf0(e, Ptr::new(save_load), 1);
                    let player: u32 = e.global(PLAYER);
                    let p = saved_position(e);
                    position_player_at(e, POSITION_PLAYER, player, p, cell, 0);
                    let save_load: u32 = e.global(SAVE_LOAD_GAME);
                    fn_0084cbf0(e, Ptr::new(save_load), 0);
                } else {
                    placed = false;
                }
            }
        } else {
            placed = false;
        }
        if !placed {
            let save_load: u32 = e.global(SAVE_LOAD_GAME);
            fn_0084cc40(e, Ptr::new(save_load), 1);
            let handler: u32 = e.global(DATA_HANDLER);
            let mut node = e.call(HANDLER_QUESTS, &args![handler]).u32();
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let id = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, e.mem.u32(slot))
                );
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let text = e
                    .call(STRING_TEXT, &args![e.mem.u32(slot).wrapping_add(0x30)])
                    .u32();
                fn_0084cbd0(e, QUEST_DEBUG_FORMAT, &[text, id]);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.call(STRING_LENGTH, &args![e.mem.u32(slot).wrapping_add(0x30)])
                    .u32()
                    > 8
                {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let text = e
                        .call(STRING_TEXT, &args![e.mem.u32(slot).wrapping_add(0x30)])
                        .u32();
                    if e.call(STRSTR, &args![text, PATCH_DEBUG_TEXT]).u32() != 0 {
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let player: u32 = e.global(PLAYER);
                        let quest = e.mem.u32(slot);
                        e.mem.set_u32(player.wrapping_add(PLAYER_QUEST_WORD), quest);
                        break;
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            let player: u32 = e.global(PLAYER);
            e.call(PLAYER_POSITION, &args![player, 0u32, 0xffu32]);
            let text = e.call(SETTING_TEXT, &args![START_REFERENCE_SETTING]).u32();
            let id = e.call(STRTOL, &args![text, 0u32, 0x10u32]).u32();
            let form = e.call(LOOKUP_FORM, &args![id]).u32();
            let reference = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, CAST_SOURCE_TYPE, CAST_REFERENCE_TYPE, 0u32],
                )
                .u32();
            if reference != 0 {
                let source = e.vcall(reference, 0x1f4, &args![]).u32();
                let p = [
                    e.mem.u32(source),
                    e.mem.u32(source.wrapping_add(4)),
                    e.mem.u32(source.wrapping_add(8)),
                ];
                let other = e.call(REFR_ROTATION, &args![reference]).u32();
                let r = [
                    e.mem.u32(other),
                    e.mem.u32(other.wrapping_add(4)),
                    e.mem.u32(other.wrapping_add(8)),
                ];
                let cell = e.call(PLAYER_SAVED_FORM, &args![reference]).u32();
                let space = e.call(REFR_GET_WORLD_SPACE, &args![reference]).u32();
                placed = true;
                if space != 0 {
                    let player: u32 = e.global(PLAYER);
                    e.call(
                        POSITION_PLAYER_EXTERIOR,
                        &args![player, p[0], p[1], p[2], r[0], r[1], r[2], space, 1u32],
                    );
                } else if cell != 0 {
                    let player: u32 = e.global(PLAYER);
                    e.call(
                        POSITION_PLAYER,
                        &args![player, p[0], p[1], p[2], r[0], r[1], r[2], cell, 1u32],
                    );
                } else {
                    placed = false;
                }
            }
            if !placed {
                let form = e.call(LOOKUP_FORM, &args![DEFAULT_WORLD_SPACE_ID]).u32();
                let space = e
                    .call(
                        DYNAMIC_CAST,
                        &args![form, 0u32, CAST_SOURCE_TYPE, CAST_WORLD_SPACE_TYPE, 0u32],
                    )
                    .u32();
                if space != 0 {
                    let minus_18 = (-0x12i32) as u32;
                    let mut cell = e.call(WORLD_CELL_AT, &args![space, minus_18, 0u32]).u32();
                    if cell == 0 {
                        cell = e.call(WORLD_LOAD_CELL, &args![space, minus_18, 0u32]).u32();
                    }
                    if cell == 0 {
                        cell = e.call(WORLD_CELL_AT, &args![space, 0u32, 0u32]).u32();
                    }
                    if cell == 0 {
                        cell = e.call(WORLD_LOAD_CELL, &args![space, 0u32, 0u32]).u32();
                    }
                    if cell == 0 {
                        let handler: u32 = e.global(DATA_HANDLER);
                        cell = e
                            .call(HANDLER_NEW_CELL, &args![handler, 0u32, 0u32, 0u32, space])
                            .u32();
                    }
                    if cell != 0 {
                        let player: u32 = e.global(PLAYER);
                        e.call(CENTER_ON_CELL, &args![player, 0u32, cell]);
                    }
                }
            }
        }
        let tes: u32 = e.global(TES);
        e.call(TES_RESET, &args![tes, 1u32, 0u32]);
        e.call(GARBAGE_CLEAR_ALL, &args![0u32]);
        e.call(FINISH_LOAD, &args![0u32]);
    });
}

/// A print (unnamed in the engine map; variadic `cdecl`: a format and its values):
/// `00ecbe60(format, the values' list)`, whose `EAX` it passes on.
pub fn fn_0084cbd0(e: &mut Engine, format: u32, values: &[u32]) -> u32 {
    let size = (4 * values.len() as u32).max(4);
    e.with_stack(size, |e, list| {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u32(list.addr() + 4 * i as u32, *value);
        }
        e.call(PRINT_FORMATTED, &args![format, list]).u32()
    })
}

// Typed from 0084cbd0
/// [`fn_0084cbd0`] in the uniform form: the format, then any number of values.
pub fn print_entry(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(!words.is_empty(), "0084cbd0 needs its format word");
    Ret {
        eax: fn_0084cbd0(e, words[0], &words[1..]),
        ..Ret::default()
    }
}

// Typed from 0084cbf0
/// Sets (`set` non-zero) or clears bit 0x20 of the word at +0x244 (called on the
/// `BGSSaveLoadGame` singleton; `RET 4`).
pub fn fn_0084cbf0(e: &mut Engine, this: Ptr, set: u8) {
    let flags = e.mem.u32(this.addr().wrapping_add(0x244));
    let flags = if set != 0 {
        flags | 0x20
    } else {
        flags & 0xffff_ffdf
    };
    e.mem.set_u32(this.addr().wrapping_add(0x244), flags);
}

// Typed from 0084cc40
/// Sets (`set` non-zero) or clears bit 0x40 of the word at +0x244 (called on the
/// `BGSSaveLoadGame` singleton; `RET 4`).
pub fn fn_0084cc40(e: &mut Engine, this: Ptr, set: u8) {
    let flags = e.mem.u32(this.addr().wrapping_add(0x244));
    let flags = if set != 0 {
        flags | 0x40
    } else {
        flags & 0xffff_ffbf
    };
    e.mem.set_u32(this.addr().wrapping_add(0x244), flags);
}

// Typed from 0084cd40
/// `BGSSaveLoadGlobalData::LoadGlobals` (Xbox PDB; `cdecl (buffer)`): every global of the data
/// handler's list goes into a local map; then for each saved global (a form id, a `float`) the
/// value is set unless `00549580` answers true, and the global leaves the map; the globals left
/// that are not skipped are added to the reconstruct map; the map is destroyed.
pub fn bgs_save_load_global_data_load_globals(e: &mut Engine, buffer: u32) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let reconstruct = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, save_load));
    e.with_stack(0x48, |e, frame| {
        let ebp = frame.addr() + 0x48;
        let map = ebp - 0x20;
        let value_at = ebp - 0x38;
        let position_at = ebp - 0x10;
        let key_at = ebp - 0x44;
        let byte_at = ebp - 0x3d;
        fn_0084d240(e, Ptr::new(map), 0x25);
        let handler: u32 = e.global(DATA_HANDLER);
        let mut node = e.call(DATA_HANDLER_GLOBALS, &args![handler]).u32();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let global = e.mem.u32(slot);
            if global != 0 {
                fn_0084d310(e, Ptr::new(map), global, 1);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let count = e.call(BUFFER_LOAD_VARIABLE_SIZED, &args![buffer]).u32();
        let mut index = 0u32;
        while index < count {
            let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
            let form = e.call(LOOKUP_FORM, &args![id]).u32();
            let global = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, CAST_SOURCE_TYPE, CAST_GLOBAL_TYPE, 0u32],
                )
                .u32();
            e.mem.set_u32(value_at, 0);
            e.call(BUFFER_LOAD_DATA, &args![buffer, value_at, 4u32]);
            if global != 0 {
                if !e.call(GLOBAL_SKIP, &args![global]).bool() {
                    let value = x87_quiet_bits(e.mem.u32(value_at));
                    e.call(GLOBAL_SET_VALUE, &args![global, value]);
                }
                e.call(MAP_REMOVE_AT, &args![map, global]);
            }
            index = index.wrapping_add(1);
        }
        let position = e.call(MAP_FIRST_POSITION, &args![map]).u32();
        e.mem.set_u32(position_at, position);
        while e.mem.u32(position_at) != 0 {
            e.mem.set_u32(key_at, 0);
            e.mem.set_u8(byte_at, 0);
            e.call(GLOBAL_MAP_NEXT, &args![map, position_at, key_at, byte_at]);
            let global = e.mem.u32(key_at);
            if !e.call(GLOBAL_SKIP, &args![global]).bool() {
                let global = e.mem.u32(key_at);
                e.call(RECONSTRUCT_ADD_FORM, &args![reconstruct, global, 0u32]);
            }
        }
        fn_0084d3f0(e, Ptr::new(map));
    });
}

// Typed from 0084ced0
/// Reverting global data type 3 (`cdecl`, no words): every global of the data handler's list is
/// added to the reconstruct map (`007af430` of `*011ddf38`) with
/// `BGSReconstructFormsInAllFilesMap::AddForm(global, 0)`.
pub fn fn_0084ced0(e: &mut Engine) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let reconstruct = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, save_load));
    let handler: u32 = e.global(DATA_HANDLER);
    let mut node = e.call(DATA_HANDLER_GLOBALS, &args![handler]).u32();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let global = e.mem.u32(slot);
        e.call(RECONSTRUCT_ADD_FORM, &args![reconstruct, global, 0u32]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0084d070
/// `BGSSaveLoadGlobalData::LoadEffects` (Xbox PDB; `cdecl (buffer)`): for each saved effect, a
/// `float` (0 first), a second `float` (0 unless the buffer's version is at least 14), and a form
/// id cast to a modifier; a found modifier is triggered and a new instance gets
/// `006694c0(*011c3c08 - second)`.
pub fn bgs_save_load_global_data_load_effects(e: &mut Engine, buffer: u32) {
    let count = e.call(BUFFER_LOAD_VARIABLE_SIZED, &args![buffer]).u32();
    e.with_stack(0x1c, |e, frame| {
        let ebp = frame.addr() + 0x1c;
        let first_at = ebp - 0xc;
        let second_at = ebp - 0x14;
        let mut index = 0u32;
        while index < count {
            e.mem.set_u32(first_at, 0);
            e.call(BUFFER_LOAD_DATA, &args![buffer, first_at, 4u32]);
            e.mem.set_u32(second_at, 0);
            let version = e.vcall(buffer, 0, &args![]).u8();
            if version >= 0xe {
                e.call(BUFFER_LOAD_DATA, &args![buffer, second_at, 4u32]);
            }
            let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
            let form = e.call(LOOKUP_FORM, &args![id]).u32();
            let modifier = e
                .call(
                    DYNAMIC_CAST,
                    &args![
                        form,
                        0u32,
                        CAST_SOURCE_TYPE,
                        CAST_IMAGE_SPACE_MODIFIER_TYPE,
                        0u32
                    ],
                )
                .u32();
            if modifier != 0 {
                let first = x87_quiet_bits(e.mem.u32(first_at));
                let instance = e
                    .call(IMAGE_SPACE_TRIGGER, &args![modifier, first, 0u32])
                    .u32();
                if instance != 0 {
                    let now = x87_load32(e.global::<u32>(EFFECT_TIME));
                    let age = x87_store32(x87_sub(now, x87_m32(e.mem.u32(second_at))));
                    e.call(INSTANCE_SET_TIME, &args![instance, x87_quiet_bits(age)]);
                }
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 0084d160
/// `BGSSaveLoadGlobalData::RevertEffects` (Xbox PDB; `cdecl`, no words): the two reverts and the
/// object's; then over `TES`'s list, an entry whose object lacks bit 0 of +0x18 is removed (with a
/// smart pointer) and the walk goes on at the same node, else it gets `0063f790(0.0)` and the
/// walk steps to the next node.
pub fn bgs_save_load_global_data_revert_effects(e: &mut Engine) {
    e.call(REVERT_FIRST, &args![]);
    e.call(REVERT_SECOND, &args![]);
    let object = e.call(SHARED_OBJECT, &args![]).u32();
    e.call(REVERT_OBJECT, &args![object]);
    let tes: u32 = e.global(TES);
    let mut node = e.call(TES_EFFECT_LIST, &args![tes]).u32();
    e.with_stack(4, |e, pointer| {
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if object != 0 && !fn_0084d050(e, Ptr::new(object)) {
                e.call(POINTER_CONSTRUCT, &args![pointer, object]);
                e.call(LIST_REMOVE, &args![node, pointer]);
                e.call(POINTER_DESTRUCT, &args![pointer]);
                continue;
            }
            if object != 0 {
                e.call(EFFECT_SET_TIME, &args![object, 0u32]);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 0084d240
/// The `NiTMap<TESGlobal *, bool>` constructor (`RET 4`): `0084d2a0(count)`, then the vtable.
/// Answers `this`.
pub fn fn_0084d240(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    fn_0084d2a0(e, this, bucket_count);
    e.mem.set_u32(this.addr(), GLOBAL_MAP_VTABLE);
    this
}

// Typed from 0084d270
/// `NiTMap<TESGlobal *,bool>::_scalar_deleting_destructor_` (Xbox PDB): `0084d3f0`, then frees
/// `this` (`00401030`) with bit 0 of `flags`. Answers `this`.
pub fn ni_t_map_global_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    fn_0084d3f0(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0084d2a0
/// The `NiTMapBase<.., TESGlobal *, bool>` constructor (`RET 4`): the vtable, the bucket count at
/// +4, 0 at +0xC, a bucket table of `4 * count` bytes (`00aa1070`) at +8, zeroed (`00403d30`).
/// Answers `this`.
pub fn fn_0084d2a0(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, GLOBAL_MAP_BASE_VTABLE);
    e.mem.set_u32(t.wrapping_add(4), bucket_count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.call(ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.mem.u32(t.wrapping_add(8));
    e.call(MEMSET, &args![table, 0u32, bytes]);
    this
}

// Typed from 0084d3f0
/// The `NiTMap<TESGlobal *, bool>` destructor: its vtable, the map emptied (`00438af0`), then
/// the base destructor `0084d450`.
pub fn fn_0084d3f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GLOBAL_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    fn_0084d450(e, this);
}

// Typed from 0084d450
/// The `NiTMapBase<.., TESGlobal *, bool>` destructor: its vtable, the map emptied (`00438af0`),
/// the bucket table (+8) freed (`00aa10f0`).
pub fn fn_0084d450(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GLOBAL_MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FREE, &args![table]);
}

// Typed from 0084d480
/// `NiTMapBase<..TESGlobal *,bool>::_scalar_deleting_destructor_` (Xbox PDB): `0084d450`, then
/// frees `this` (`00401030`) with bit 0 of `flags`. Answers `this`.
pub fn ni_t_map_base_global_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    fn_0084d450(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
