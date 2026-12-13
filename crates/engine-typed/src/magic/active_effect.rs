//! `ActiveEffect` (the Xbox PDB unit `fallout shared/magic/activeeffect`, translated in
//! `activeeffect.rs`), native: the effect a magic item puts on a target, as the exe's
//! the unit has it: its insertion into the effect list, copy, finalize, dispel and
//! per-frame update, its effectiveness and its sound, its save and load in the save-game and the
//! save-buffer forms, and the list save and load around them.
//!
//! **Native.** Calls into this family go through `typed_call!`; the translation's save/load
//! helpers (the save buffer's bytes, position and version, the block markers) are written again
//! here over the same addresses.
//!
//! **Floats.** The per-frame update and the effectiveness compare and scale at the running
//! thread's precision (engine-core's x87 helpers), each step stored as a float where the exe stores
//! one; the condition of the effect compares ordered and equal through a double on the stack. No
//! integer comes from a float but through `x87_store32` and the like.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `ActiveEffect` (Xbox PDB), 0x48 bytes on PC: the offsets `CopyData` (`00804090`) and
    /// `SaveGame` (`00806230`) use.
    pub struct ActiveEffect / ActiveEffectImage: 0x48 {
        0x00 vtable: u32,
        /// `fElapsedSeconds`.
        0x04 fElapsedSeconds: f32,
        /// `pSpell`: `MagicItem*`.
        0x08 pSpell: u32,
        /// `pEffect`: `EffectItem*`.
        0x0c pEffect: u32,
        /// `bActive`.
        0x10 bActive: u8,
        /// `bStarted`.
        0x11 bStarted: u8,
        /// `bFinished`.
        0x12 bFinished: u8,
        /// `bDone`.
        0x13 bDone: u8,
        /// `bWornEnchantment`.
        0x14 bWornEnchantment: u8,
        0x15 padding_15: [u8; 3],
        /// `iFlags`.
        0x18 iFlags: u32,
        /// `fMagnitude`.
        0x1c fMagnitude: f32,
        /// `fDuration`.
        0x20 fDuration: f32,
        /// `pTarget`: `MagicTarget*`.
        0x24 pTarget: u32,
        /// `pCaster`: `MagicCaster*`.
        0x28 pCaster: u32,
        /// `eSpellType`.
        0x2c eSpellType: u32,
        /// `PersistentSound` (a `BSSoundHandle`).
        0x30 persistent_sound: [u8; 0xc],
        /// `pSource`: `TESBoundObject*`.
        0x3c pSource: u32,
        /// `pHitEffects`: `BSSimpleList<MagicHitEffect*>*`.
        0x40 pHitEffects: u32,
        /// `pDisplacementSpell`: `MagicItem*`.
        0x44 pDisplacementSpell: u32,
    }
}

/// `PersistentSound` (Xbox PDB): the effect's `BSSoundHandle` at +0x30.
const PERSISTENT_SOUND: u32 = 0x30;

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `005ae3d0` (thiscall on the list, one word: the address of the item): the list's insert in
/// front of the head node.
const LIST_INSERT_FRONT: u32 = 0x005a_e3d0;
/// `00470440` (thiscall on a new 8-byte node, one word: the address of the item): the node
/// constructor.
const LIST_NODE_INIT: u32 = 0x0047_0440;
/// `007df210` (thiscall, returns `AL`).
const EFFECT_TEST: u32 = 0x007d_f210;
/// `008041a0` (thiscall, returns a word).
const EFFECT_VALUE: u32 = 0x0080_41a0;
/// `00803e80` (thiscall, one flag word).
const EFFECT_FLAG: u32 = 0x0080_3e80;
/// `0059bb30` (thiscall, returns a pointer): the effect's magic target object.
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `00833c20` (thiscall on an item, returns `AL`).
const ITEM_TEST: u32 = 0x0083_3c20;
/// `__RTDynamicCast` (cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `MagicItem`'s RTTI type descriptor (`.?AVMagicItem@@`).
const MAGIC_ITEM_TYPE: u32 = 0x0118_3140;
/// `SpellItem`'s RTTI type descriptor (`.?AVSpellItem@@`).
const SPELL_ITEM_TYPE: u32 = 0x0118_3060;
/// `AlchemyItem`'s RTTI type descriptor (`.?AVAlchemyItem@@`).
const ALCHEMY_ITEM_TYPE: u32 = 0x0118_30cc;
/// `004030b0` (thiscall on the `AlchemyItem`, returns a word).
const ALCHEMY_VALUE: u32 = 0x0040_30b0;
/// `00403e20` (thiscall, returns the address of a `float`).
const SCALE_ADDRESS: u32 = 0x0040_3e20;
/// The object `fn_008043f0` asks `00403e20` for its `float`.
const SCALE_OWNER: u32 = 0x011d_17dc;
/// `006b9130` (thiscall, returns a `float` in `ST0`).
const EFFECT_ELAPSED: u32 = 0x006b_9130;
/// `00406cc0` (cdecl, one `float`, returns `ST0`).
const FLOOR: u32 = 0x0040_6cc0;
/// `00409140` (thiscall, returns a pointer).
const CONDITION_GETTER: u32 = 0x0040_9140;
/// `TESCondition::IsTrue` (`00680c30`, thiscall: two words).
const TES_CONDITION_IS_TRUE: u32 = 0x0068_0c30;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `Interface::IsInMenuMode` (`00702360`, no arguments).
const INTERFACE_IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// `007df1d0` (thiscall, returns a pointer).
const EFFECT_SETTING: u32 = 0x007d_f1d0;
/// `00403e60` (thiscall, one flag word, returns `AL`).
const SETTING_FLAG: u32 = 0x0040_3e60;
/// `0040df90` (cdecl, one word).
const SETTING_WORD: u32 = 0x0040_df90;
/// `00495460` (thiscall, returns a `float` in `ST0`).
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `00470470` (thiscall on the hit-effect list).
const HIT_LIST_CLEAR: u32 = 0x0047_0470;
/// `004702f0` (thiscall on the hit-effect list, one word).
const HIT_LIST_FREE: u32 = 0x0047_02f0;
/// `008c7aa0` (no arguments, returns `AL`).
const HAS_TASK_QUEUE: u32 = 0x008c_7aa0;
/// `004537b0` (no arguments, returns a pointer).
const TASK_QUEUE: u32 = 0x0045_37b0;
/// `0087aec0` (thiscall, one word).
const QUEUE_TASK: u32 = 0x0087_aec0;
/// `MagicHitEffect::InstantiateHitEffects` (`0081b8e0`, cdecl: the effect).
const MAGIC_HIT_EFFECT_INSTANTIATE: u32 = 0x0081_b8e0;
/// `007df1f0` (thiscall, returns a `float` in `ST0`).
const EFFECT_DURATION: u32 = 0x007d_f1f0;
/// `00825c00` (thiscall, returns a pointer).
const WORD_AT_14: u32 = 0x0082_5c00;
/// `BSSoundHandle::IsValid` (`00ad8ce0`).
const BS_SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
/// `BSSoundHandle::Stop` (`00ad88f0`).
const BS_SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
/// `BSSoundHandle::Release` (`00ad8d10`).
const BS_SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
/// `BSSoundHandle::SetPosition` (`00ad8b60`, three `float`s).
const BS_SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
/// `BSSoundHandle::Play` (`00ad8830`, one word).
const BS_SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// `BSAudio::QInstance` (`00453a70`).
const BS_AUDIO_Q_INSTANCE: u32 = 0x0045_3a70;
/// `BSAudio::GetSoundHandleByNumericID` (`00ad73b0`, thiscall: handle, id, flags).
const BS_AUDIO_GET_SOUND_HANDLE_BY_NUMERIC_ID: u32 = 0x00ad_73b0;
/// `00408680` (thiscall, one flag word, returns `AL`).
const SETTING_FLAGS: u32 = 0x0040_8680;
/// `00404040` (cdecl, one `float`, returns `ST0`).
const ROUND: u32 = 0x0040_4040;
/// `00693d50` (thiscall, one `float`).
const SET_DURATION: u32 = 0x0069_3d50;
/// `004fd3e0` (thiscall, returns a pointer).
const HIT_SOUND: u32 = 0x004f_d3e0;
/// `0041a250` (thiscall: constructs a sound handle).
const SOUND_HANDLE_INIT: u32 = 0x0041_a250;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `004e75d0` (thiscall, one word: a 0x24-byte buffer; returns a pointer).
const FILL_BUFFER: u32 = 0x004e_75d0;
/// `005e39b0` (cdecl, one word).
const SOUND_NAME_WORD: u32 = 0x005e_39b0;
/// `00933150` (thiscall on the actor, five words).
const ACTOR_SOUND: u32 = 0x0093_3150;
/// `00418900` (thiscall, one word: assigns a sound handle).
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
/// `00483710` (thiscall: the sound handle's destructor here).
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// `00865e50` (thiscall on the save buffer: data, size, word).
const SAVE_DATA: u32 = 0x0086_5e50;
/// `BGSSaveGameBuffer::SaveFormID` (`00865db0`: id, word).
const SAVE_FORM_ID: u32 = 0x0086_5db0;
/// `BGSSaveGameBuffer::SaveFormID_ov2` (`00865df0`: form, word).
const SAVE_FORM_ID_OV2: u32 = 0x0086_5df0;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (`00865f20`).
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue` (`00865f60`: value).
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f60;
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (`00865ff0`: value, handle).
const SAVE_VARIABLE_SIZED_VALUE_OV2: u32 = 0x0086_5ff0;
/// `MagicCaster::GetMagicCasterFormID` (`00818be0`).
const MAGIC_CASTER_GET_FORM_ID: u32 = 0x0081_8be0;
/// `MagicTarget::GetMagicTargetFormID` (`008254c0`).
const MAGIC_TARGET_GET_FORM_ID: u32 = 0x0082_54c0;
/// `MagicItem::GetMagicItemFormID` (`0040a1e0`).
const MAGIC_ITEM_GET_FORM_ID: u32 = 0x0040_a1e0;
/// `EffectItemList::GetEffectItemIndex` (`00406e70`, thiscall: the effect item).
const EFFECT_ITEM_LIST_GET_INDEX: u32 = 0x0040_6e70;
/// `00810fd0` (thiscall, returns a word).
const SETTING_ARCHETYPE: u32 = 0x0081_0fd0;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `100.0` (`double`).
const HUNDRED: u32 = 0x0101_7a40;

/// The `TESSaveLoadGame` pointer (`011de45c`).
const SAVE_LOAD_GAME_POINTER: u32 = 0x011d_e45c;
/// `008579b0` (thiscall on the save-load game: address, size): writes bytes.
const SAVE_BYTES: u32 = 0x0085_79b0;
/// `008579e0` (thiscall on the save-load game: address, size): reads bytes.
const LOAD_BYTES: u32 = 0x0085_79e0;
/// `TESSaveLoadGame::SaveNumericID` (`00857a10`, address, size).
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
/// `TESSaveLoadGame::LoadNumericID` (`00857aa0`, address, size).
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
/// `00857bd0` (thiscall on the save-load game, one word).
const SKIP_BYTES: u32 = 0x0085_7bd0;
/// `008df040` (thiscall): the byte at +0x80 of the save-load game (a format version).
const SAVE_VERSION: u32 = 0x008d_f040;
/// `TESSaveLoadGame::UseSaveGameBlocks` (`00862110`, returns `AL`).
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
/// `004fd3c0` (thiscall): the word at +0x84 of the save-load game (a record).
const LOADING_RECORD: u32 = 0x004f_d3c0;
/// `00408d60` (thiscall on a setting): the address of its value (+4).
const SETTING_VALUE_ADDRESS: u32 = 0x0040_8d60;
/// The setting whose value byte enables the size reports.
const SAVE_LOG_SETTING: u32 = 0x011d_e4e8;
/// `004839c0` (cdecl, one word: a form id; returns the form).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `005b5e40` (cdecl, variable arguments, a format first).
const WARNING: u32 = 0x005b_5e40;
/// `SaveGameWarning` (`00845cc0`, cdecl, variable arguments).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// The block marker the save writes and the load expects (`0x424c4f4b`).
const BLOCK_MARKER: u32 = 0x424c_4f4b;
/// `00803d30` (thiscall on a new 0x48-byte block: caster, spell, effect item): an
/// `ActiveEffect` constructor (stores the vtable `0107935c`).
const ACTIVE_EFFECT_CONSTRUCTOR: u32 = 0x0080_3d30;
/// `MagicCaster::GetMagicCasterByNumericID` (`00818c60`, cdecl: id).
const MAGIC_CASTER_BY_NUMERIC_ID: u32 = 0x0081_8c60;
/// `MagicTarget::GetMagicTargetByNumericID` (`00825550`, cdecl: id).
const MAGIC_TARGET_BY_NUMERIC_ID: u32 = 0x0082_5550;
/// `MagicItem::GetMagicItemByNumericID` (`0040a250`, cdecl: id).
const MAGIC_ITEM_BY_NUMERIC_ID: u32 = 0x0040_a250;
/// `EffectItemList::GetEffectItemByIndex` (`00406ee0`, thiscall: index).
const EFFECT_ITEM_BY_INDEX: u32 = 0x0040_6ee0;
/// `EffectArchetypes::Activate` (`00403ab0`, cdecl: four words): makes the active effect of an
/// effect item.
const EFFECT_ARCHETYPES_ACTIVATE: u32 = 0x0040_3ab0;
/// `ProcessLists::AddTempEffect` (`00973fd0`, thiscall: the effect).
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
/// The `ProcessLists` object `00973fd0` is called on.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `TESBoundObject`'s RTTI type descriptor (`.?AVTESBoundObject@@`).
const TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
/// `TESForm`'s RTTI type descriptor (`.?AVTESForm@@`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
/// `ActiveEffect`'s RTTI type descriptor (`.?AVActiveEffect@@`).
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
/// `VampirismEffect`'s RTTI type descriptor (`.?AVVampirismEffect@@`).
const VAMPIRISM_EFFECT_TYPE: u32 = 0x011a_0d3c;
/// The compare function the loads insert effects with (`00825270`).
const EFFECT_COMPARE: u32 = 0x0082_5270;
/// The allocator `00aa13e0` (cdecl: size).
const ALLOCATE: u32 = 0x00aa_13e0;
/// `0081c530` (thiscall on a 0x3c-byte block): the hit effect of kind 5.
const HIT_EFFECT_KIND_5_CONSTRUCTOR: u32 = 0x0081_c530;
/// `0081f220` (thiscall on a 0x6c-byte block): the hit effect of kind 6.
const HIT_EFFECT_KIND_6_CONSTRUCTOR: u32 = 0x0081_f220;
/// `BGSLoadGameBuffer::LoadFormID` (`008648a0`, thiscall, no stack words).
const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// `BGSLoadGameBuffer::LoadFormID_ov2` (`008648e0`, thiscall: address).
const LOAD_FORM_ID_OV2: u32 = 0x0086_48e0;
/// `00864980` (thiscall on the load buffer: address, size): reads bytes.
const LOAD_DATA: u32 = 0x0086_4980;
/// `BGSLoadGameBuffer::LoadVariableSizedValue` (`00864a60`).
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// `0049bb50` (thiscall on the load buffer, one word).
const SKIP_VALUE: u32 = 0x0049_bb50;
/// `00984f60` (thiscall on a hit effect: the active effect).
const HIT_EFFECT_SET_EFFECT: u32 = 0x0098_4f60;

/// The save-load game object (`*011de45c`).
fn save_load_game(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME_POINTER)
}

/// The save-load game's version byte (`008df040`).
pub(super) fn save_version(e: &mut Engine) -> u8 {
    let game = save_load_game(e);
    e.call(SAVE_VERSION, &args![game]).u8()
}

/// `008579b0` on the save-load game: writes `size` bytes at `address`.
pub(super) fn save_bytes(e: &mut Engine, address: u32, size: u32) {
    let game = save_load_game(e);
    e.call(SAVE_BYTES, &args![game, address, size]);
}

/// `008579e0` on the save-load game: reads `size` bytes to `address`.
pub(super) fn load_bytes(e: &mut Engine, address: u32, size: u32) {
    let game = save_load_game(e);
    e.call(LOAD_BYTES, &args![game, address, size]);
}

/// `00825c00` on the save-load game (its word at +0x14).
pub(super) fn save_position(e: &mut Engine) -> u32 {
    let game = save_load_game(e);
    e.call(WORD_AT_14, &args![game]).u32()
}

/// `UseSaveGameBlocks` on the save-load game.
pub(super) fn use_save_game_blocks(e: &mut Engine) -> bool {
    let game = save_load_game(e);
    e.call(USE_SAVE_GAME_BLOCKS, &args![game]).bool()
}

/// Whether the value byte of the setting at `011de4e8` is set.
pub(super) fn size_reports_enabled(e: &mut Engine) -> bool {
    let value = e
        .call(SETTING_VALUE_ADDRESS, &args![SAVE_LOG_SETTING])
        .u32();
    e.mem.u8(value) != 0
}

/// Walks a `BSSimpleList` from `node`: it stops at a null node or at one `008256d0` reports
/// empty, and hands `body` each node's item (`*006815c0(node)`).
fn for_each_until_empty(e: &mut Engine, mut node: u32, mut body: impl FnMut(&mut Engine, u32)) {
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        body(e, item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Walks a `BSSimpleList` from `node` to its end and hands `body` each non-null item.
fn for_each_item(e: &mut Engine, mut node: u32, mut body: impl FnMut(&mut Engine, u32)) {
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            body(e, item);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Adds the hit effect at `item_slot` (a stack word) to the effect's hit-effect list: a new
/// 8-byte node (`operator new`, `00470440`) for an empty list, the list's front insert
/// (`005ae3d0`) otherwise.
fn add_hit_effect(e: &mut Engine, this: Ptr<ActiveEffect>, item_slot: u32) {
    if e.get(this, ActiveEffect::pHitEffects) == 0 {
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let node = if block == 0 {
            0
        } else {
            e.call(LIST_NODE_INIT, &args![block, item_slot]).u32()
        };
        e.set(this, ActiveEffect::pHitEffects, node);
    } else {
        let list = e.get(this, ActiveEffect::pHitEffects);
        e.call(LIST_INSERT_FRONT, &args![list, item_slot]);
    }
}

/// Makes a hit effect of `kind`: kind 5 a 0x3c-byte `0081c530`, kind 6 a 0x6c-byte `0081f220`
/// (null when the allocation fails); any other kind is reported through `005b5e40` with
/// `format` and gives null.
fn new_hit_effect(e: &mut Engine, kind: u8, format: u32) -> u32 {
    match kind {
        5 => {
            let block = e.call(ALLOCATE, &args![0x3cu32]).u32();
            if block == 0 {
                0
            } else {
                e.call(HIT_EFFECT_KIND_5_CONSTRUCTOR, &args![block]).u32()
            }
        }
        6 => {
            let block = e.call(ALLOCATE, &args![0x6cu32]).u32();
            if block == 0 {
                0
            } else {
                e.call(HIT_EFFECT_KIND_6_CONSTRUCTOR, &args![block]).u32()
            }
        }
        _ => {
            e.call(WARNING, &args![format, u32::from(kind)]);
            0
        }
    }
}

/// The source-file string these reports pass (the magic folder's `ActiveEffect` source,
/// `01079438`).
const ACTIVE_EFFECT_FILE: u32 = 0x0107_9438;
/// The formats the size reports of a save function use (with and without a record).
pub(super) const COUNTED_SIZE_FORMATS: [u32; 2] = [0x0101_2cb0, 0x0101_2c78];
/// The formats the size reports after a save block is written use.
pub(super) const WRITTEN_SIZE_FORMATS: [u32; 2] = [0x0101_53a0, 0x0101_536c];

/// `Error` with a size a save function counted or wrote: with the record of `004fd3e0`
/// (`formats[0]`) its id, the name slot +0x130 of the form of that id (`004839c0`) and its word
/// at +5 too; `file` and `line` name the caller's source.
pub(super) fn report_save_size(e: &mut Engine, formats: [u32; 2], size: u32, file: u32, line: u32) {
    let game = save_load_game(e);
    let record = e.call(HIT_SOUND, &args![game]).u32();
    if record != 0 {
        let id = e.mem.u32(record);
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let word = e.mem.u32(record + 5);
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats[0], size, id, name, word, line, file);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats[1], size, line, file);
    }
}

/// The start of a save block with save-game blocks on: the block marker (written from the
/// stack word `marker_slot`) and the 2-byte size at `size_slot` to fill in later; returns the
/// position of that size (`00825c00` between the two writes).
pub(super) fn save_block_start(e: &mut Engine, marker_slot: u32, size_slot: u32) -> u32 {
    e.mem.set_u32(marker_slot, BLOCK_MARKER);
    save_bytes(e, marker_slot, 4);
    let size_at = save_position(e);
    save_bytes(e, size_slot, 2);
    size_at
}

/// The end of a save block: a size over 0xffff is reported through `005b5e40` (with `file` and
/// `line`), and the 16 bits of the size are stored at `size_at`.
#[allow(clippy::cast_possible_truncation)] // A 16-bit store, as the exe's.
pub(super) fn save_block_finish(e: &mut Engine, size_at: u32, file: u32, line: u32) {
    let now = save_position(e);
    if now > size_at.wrapping_add(0xffff) {
        e.call(WARNING, &args![0x0101_5318u32, file, line]);
    }
    e.mem.set_u16(size_at, now.wrapping_sub(size_at) as u16);
}

/// The start of a save block when loading with save-game blocks on: reads the marker into the
/// stack word `marker_slot` and reports a wrong one through `005b5e40` (with the record of
/// `004fd3c0`, or the save version), then reads the 2-byte size into `size_slot`; returns the
/// position before the size (`00825c00`).
pub(super) fn load_block_start(
    e: &mut Engine,
    marker_slot: u32,
    size_slot: u32,
    file: u32,
    line: u32,
) -> u32 {
    load_bytes(e, marker_slot, 4);
    if e.mem.u32(marker_slot) != BLOCK_MARKER {
        let game = save_load_game(e);
        let record = e.call(LOADING_RECORD, &args![game]).u32();
        if record != 0 {
            let id = e.mem.u32(record);
            let form = e.call(LOOKUP_FORM, &args![id]).u32();
            let word = e.mem.u32(record + 5);
            let byte = u32::from(e.mem.u8(record + 9));
            let name = e.vcall(form, 0x130, &[]).u32();
            let id = e.mem.u32(record);
            e.call(
                WARNING,
                &args![0x0101_5718u32, file, line, id, name, byte, word],
            );
        } else {
            let version = u32::from(save_version(e));
            e.call(WARNING, &args![0x0101_56a8u32, file, line, version]);
        }
    }
    let start = save_position(e);
    load_bytes(e, size_slot, 2);
    start
}

/// The end of a loaded save block: the position (`00825c00`) is compared with the block's
/// start plus its 16-bit size (re-read from `size_slot`); a position past or short of it is
/// reported through `005b5e40` with the difference, `file` and `line`, and with the record of
/// `004fd3c0` (its id, name, byte +9 and word +5) or the save version.
pub(super) fn load_block_check(e: &mut Engine, start: u32, size_slot: u32, file: u32, line: u32) {
    let now = save_position(e);
    let game = save_load_game(e);
    let record = e.call(LOADING_RECORD, &args![game]).u32();
    let expected = |e: &Engine| u32::from(e.mem.u16(size_slot)).wrapping_add(start);
    if record != 0 {
        let id = e.mem.u32(record);
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let report = |e: &mut Engine, format: u32, difference: u32| {
            let word = e.mem.u32(record + 5);
            let byte = u32::from(e.mem.u8(record + 9));
            let name = e.vcall(form, 0x130, &[]).u32();
            let id = e.mem.u32(record);
            e.call(
                WARNING,
                &args![format, difference, file, line, id, name, byte, word],
            );
        };
        if now > expected(e) {
            let difference = now.wrapping_sub(expected(e));
            report(e, 0x0101_5588, difference);
        } else if now < expected(e) {
            let difference = expected(e).wrapping_sub(now);
            report(e, 0x0101_5500, difference);
        }
    } else if now > expected(e) {
        let version = u32::from(save_version(e));
        let difference = now.wrapping_sub(expected(e));
        e.call(
            WARNING,
            &args![0x0101_54a0u32, difference, file, line, version],
        );
    } else if now < expected(e) {
        let version = u32::from(save_version(e));
        let difference = expected(e).wrapping_sub(now);
        e.call(
            WARNING,
            &args![0x0101_5440u32, difference, file, line, version],
        );
    }
}

// Typed from 007a7eb0
/// `BSSimpleList<ActiveEffect *>::Insert` (Xbox PDB): inserts `item` (nothing when null) into
/// the list whose head node is `this`, before the first node whose item `compare` (cdecl: new
/// item, node item) does not put it after (result `<= 0`), or at the end. An empty head node
/// takes the item itself. A new node is 8 bytes (`operator new`, then `00470440` with the
/// address of the item); a null allocation links a null node. Insertion before the head goes
/// through `005ae3d0`.
pub fn bs_simple_list_active_effect_insert(e: &mut Engine, this: Ptr, item: u32, compare: u32) {
    if item == 0 {
        return;
    }
    let list = this.addr();
    e.with_stack(4, |e, item_slot| {
        e.mem.set_u32(item_slot.addr(), item);
        let mut previous = 0u32;
        let mut done = false;
        let mut node = list;
        while node != 0 && !done {
            if e.mem.u32(node) == 0 {
                e.mem.set_u32(node, item);
                done = true;
            } else {
                let current = e.mem.u32(node);
                if e.call(compare, &args![item, current]).i32() <= 0 {
                    if previous == 0 {
                        e.call(LIST_INSERT_FRONT, &args![list, item_slot]);
                    } else {
                        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
                        let new_node = if block == 0 {
                            0
                        } else {
                            e.call(LIST_NODE_INIT, &args![block, item_slot]).u32()
                        };
                        e.mem.set_u32(previous + 4, new_node);
                        e.mem.set_u32(new_node.wrapping_add(4), node);
                    }
                    done = true;
                } else if e.mem.u32(node + 4) == 0 {
                    let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
                    let new_node = if block == 0 {
                        0
                    } else {
                        e.call(LIST_NODE_INIT, &args![block, item_slot]).u32()
                    };
                    e.mem.set_u32(node + 4, new_node);
                    done = true;
                }
            }
            previous = node;
            node = e.mem.u32(node + 4);
        }
    });
}

// Typed from 00803fe0
/// `ActiveEffect::Copy` (Xbox PDB): a new 0x48-byte `ActiveEffect` (`operator new`, then
/// `00803d30` with the caster, spell and effect item; null when the allocation fails), given
/// this effect's data through `CopyData` (slot +0x44); returns it.
pub fn active_effect_copy(e: &mut Engine, this: Ptr<ActiveEffect>) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x48u32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let item = e.get(this, ActiveEffect::pEffect);
        let spell = e.get(this, ActiveEffect::pSpell);
        let caster = e.get(this, ActiveEffect::pCaster);
        e.call(
            ACTIVE_EFFECT_CONSTRUCTOR,
            &args![block, caster, spell, item],
        )
        .u32()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 00804090
/// `ActiveEffect::CopyData` (Xbox PDB): copies the effect's state into `target`: the elapsed
/// seconds, spell, effect item, the five state bytes, magnitude, duration, target, caster,
/// spell type, source, flags and displacement spell. The three floats go through `FLD`/`FSTP`
/// (a signalling NaN arrives quiet).
pub fn active_effect_copy_data(e: &mut Engine, this: Ptr<ActiveEffect>, target: Ptr<ActiveEffect>) {
    let from = this.addr();
    let to = target.addr();
    let quiet = |e: &mut Engine, offset: u32| {
        let bits = x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(to + offset, bits);
    };
    let word = |e: &mut Engine, offset: u32| {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    };
    let byte = |e: &mut Engine, offset: u32| {
        let value = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, value);
    };
    quiet(e, 0x04);
    word(e, 0x08);
    word(e, 0x0c);
    for offset in 0x10..=0x14 {
        byte(e, offset);
    }
    quiet(e, 0x1c);
    quiet(e, 0x20);
    word(e, 0x24);
    word(e, 0x28);
    word(e, 0x2c);
    word(e, 0x3c);
    word(e, 0x18);
    word(e, 0x44);
}

// Typed from 00804160
/// `ActiveEffect::Finalize` (Xbox PDB): when `007df210` is true or `008041a0` is non-zero,
/// re-evaluates the effect's conditions at once (`008043f0` with 0 seconds and `force` set).
pub fn active_effect_finalize(e: &mut Engine, this: Ptr<ActiveEffect>) {
    if e.call(EFFECT_TEST, &args![this]).bool() || e.call(EFFECT_VALUE, &args![this]).u32() != 0 {
        typed_call!(FAMILY, 0x0080_43f0, fn_008043f0(e, this, 0.0, true));
    }
}

// Typed from 00804210
/// `ActiveEffect::Dispel` (Xbox PDB): sets `bDone`, calls `00803e80` with 0x200 and, when
/// `now` is set, runs the update (`00804560`) with 0 seconds.
pub fn active_effect_dispel(e: &mut Engine, this: Ptr<ActiveEffect>, now: bool) {
    e.set(this, ActiveEffect::bDone, 1);
    e.call(EFFECT_FLAG, &args![this, 0x200u32]);
    if now {
        typed_call!(FAMILY, 0x0080_4560, fn_00804560(e, this, 0.0));
    }
}

// Typed from 00804250
/// Whether one of the target's own effects blocks this one: an effect (`00833c20` true) whose
/// spell is this effect's displacement spell, or whose spell is an `AlchemyItem` (type 7 from
/// its slot +0x18) whose `004030b0` word is this effect's spell as a `SpellItem`
/// (`__RTDynamicCast`). Only looked at when the displacement spell is set. The answer is false
/// anyway when the target is an actor (target slot +0xc true, the actor at `target - 0x94`)
/// whose slot +8 of the object at +0xa4 returns more than 0 for 0x48.
pub fn fn_00804250(e: &mut Engine, this: Ptr<ActiveEffect>) -> bool {
    let mut found = false;
    let mut excluded = false;
    let target = e.get(this, ActiveEffect::pTarget);
    if e.vcall(target, 0xc, &[]).bool() {
        let actor = if target == 0 {
            0
        } else {
            target.wrapping_sub(0x94)
        };
        if actor != 0 && e.vcall(actor + 0xa4, 8, &args![0x48u32]).i32() > 0 {
            excluded = true;
        }
    }
    let spell = e.get(this, ActiveEffect::pSpell);
    let as_spell = e
        .call(
            RT_DYNAMIC_CAST,
            &args![spell, 0u32, MAGIC_ITEM_TYPE, SPELL_ITEM_TYPE, 0u32],
        )
        .u32();
    if e.get(this, ActiveEffect::pDisplacementSpell) != 0
        && e.call(EFFECT_TARGET, &args![this]).u32() != 0
    {
        let target_object = e.call(EFFECT_TARGET, &args![this]).u32();
        let mut node = e.vcall(target_object, 8, &[]).u32();
        while node != 0 && !found {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            if item != 0 && e.call(ITEM_TEST, &args![item]).bool() {
                let item_spell = e.mem.u32(item + 8);
                if item_spell == e.get(this, ActiveEffect::pDisplacementSpell) {
                    found = true;
                } else if e.vcall(item_spell, 0x18, &[]).u32() == 7 {
                    let alchemy = e
                        .call(
                            RT_DYNAMIC_CAST,
                            &args![item_spell, 0u32, MAGIC_ITEM_TYPE, ALCHEMY_ITEM_TYPE, 0u32],
                        )
                        .u32();
                    if alchemy != 0 && e.call(ALCHEMY_VALUE, &args![alchemy]).u32() == as_spell {
                        found = true;
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    if found && excluded {
        found = false;
    }
    found
}

// Typed from 008043f0
/// Re-evaluates whether the effect is active. Only when `007df210` is true or `008041a0` is
/// non-zero, the target object (`0059bb30`) is set and its slot +4 returns non-zero. Unless
/// `force` is set, it does so only when the step crosses a boundary: `00406cc0` of
/// `006b9130 / s` and of `(006b9130 + seconds) / s` differ (`s` the `float` `00403e20` gives
/// for `011d17dc`). Then the effect is active when its condition (`TESCondition::IsTrue` on
/// `00409140(0084e3a0(this))` with the target object's slot +4 result and 0) holds and
/// `00804250` does not block it; an effect that becomes active again after it finished (and is
/// not done) clears `bStarted` and `bFinished`.
pub fn fn_008043f0(e: &mut Engine, this: Ptr<ActiveEffect>, seconds: f32, force: bool) {
    if !(e.call(EFFECT_TEST, &args![this]).bool() || e.call(EFFECT_VALUE, &args![this]).u32() != 0)
    {
        return;
    }
    let target_object = e.call(EFFECT_TARGET, &args![this]).u32();
    if target_object == 0 || e.vcall(target_object, 4, &[]).u32() == 0 {
        return;
    }
    let scale_address = e.call(SCALE_ADDRESS, &args![SCALE_OWNER]).u32();
    let scale = x87_quiet_bits(e.mem.u32(scale_address));
    let changed = if force {
        true
    } else {
        let now = e.call(EFFECT_ELAPSED, &args![this]).f64();
        let quotient = x87_store32(x87_div(now, x87_m32(scale)));
        let first = e.call(FLOOR, &args![x87_quiet_bits(quotient)]).f64();
        let now = e.call(EFFECT_ELAPSED, &args![this]).f64();
        let later = x87_add(now, x87_m32(seconds.to_bits()));
        let quotient = x87_store32(x87_div(later, x87_m32(scale)));
        let second = e.call(FLOOR, &args![x87_quiet_bits(quotient)]).f64();
        // FSTP/FLD double, then FUCOMPP: equal only when ordered and equal.
        let first = x87_load64(first.to_bits());
        !(first == second)
    };
    if !changed {
        return;
    }
    let value = e.vcall(target_object, 4, &[]).u32();
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let condition = e.call(CONDITION_GETTER, &args![owner]).u32();
    let holds = e
        .call(TES_CONDITION_IS_TRUE, &args![condition, value, 0u32])
        .u8();
    let blocked = typed_call!(FAMILY, 0x0080_4250, fn_00804250(e, this));
    let active = holds & u8::from(!blocked);
    if active != 0
        && e.get(this, ActiveEffect::bActive) == 0
        && e.get(this, ActiveEffect::bFinished) != 0
        && e.get(this, ActiveEffect::bDone) == 0
    {
        e.set(this, ActiveEffect::bStarted, 0);
        e.set(this, ActiveEffect::bFinished, 0);
    }
    e.set(this, ActiveEffect::bActive, active);
}

/// Releases the effect's hit-effect list (`00470470`, then `004702f0` with 1) and clears the
/// pointer, as `fn_00804560` does twice.
fn release_hit_effects(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let list = e.get(this, ActiveEffect::pHitEffects);
    if list != 0 {
        e.call(HIT_LIST_CLEAR, &args![list]);
        let list = e.get(this, ActiveEffect::pHitEffects);
        if list != 0 {
            e.call(HIT_LIST_FREE, &args![list, 1u32]);
        }
        e.set(this, ActiveEffect::pHitEffects, 0);
    }
}

/// Whether the effect's target reference is the player and the interface is in menu mode, as
/// `fn_00804560` tests it.
fn player_in_menu_mode(e: &mut Engine, target_reference: u32) -> bool {
    target_reference == e.global::<u32>(PLAYER_POINTER)
        && e.call(INTERFACE_IS_IN_MENU_MODE, &[]).bool()
}

// Typed from 00804560
/// The effect's per-frame update: advances the effect by `seconds`. It first re-evaluates the
/// conditions (`008043f0`, when `007df210` or `008041a0` allow). With `seconds > 0` and the
/// effect not done: an active effect that has neither started nor finished starts (sound
/// through `00804cd0`, or flag 0x20 for the player in menu mode; `Start`, slot +0x50; then,
/// unless flag 1 or the effect setting's flag 0x8000000 says otherwise, flag 4 for spell type
/// 4, the hit effects (flag 0x40 for the player in menu mode), all as the exe tests them) and
/// is marked started. The elapsed time grows by `seconds`, clamped to the duration for an
/// effect with a duration (`00804b30` false and flag 0x100 clear). An active effect runs the
/// delayed hit effects and sound (flags 0x40 and 0x20) outside menu mode and its `Update`
/// (slot +0xc). It is done when the effect setting has flag 0x80 or the elapsed time reached
/// the duration, or when the target actor's slot +0x22c is true and the setting lacks flag
/// 0x10000000. A started effect that is done or inactive and not finished then finishes
/// (`Finish`, slot +0x58) and stops its persistent sound.
#[allow(clippy::cast_possible_wrap)] // The spell type is read as the exe's signed word.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn fn_00804560(e: &mut Engine, this: Ptr<ActiveEffect>, seconds: f32) {
    let base = this.addr();
    if e.call(EFFECT_TEST, &args![this]).bool() || e.call(EFFECT_VALUE, &args![this]).u32() != 0 {
        typed_call!(FAMILY, 0x0080_43f0, fn_008043f0(e, this, seconds, false));
    }
    'update: {
        let zero: f64 = e.global(ZERO);
        // FCOMP; TEST AH,0x41: skipped when below, equal or unordered.
        if !(x87_load32(seconds.to_bits()) > zero) || e.get(this, ActiveEffect::bDone) != 0 {
            break 'update;
        }
        let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        let target_object = e.call(EFFECT_TARGET, &args![this]).u32();
        let target_reference = e.vcall(target_object, 4, &[]).u32();
        let spell_type = e.get(this, ActiveEffect::eSpellType) as i32;
        let no_duration = typed_call!(FAMILY, 0x0080_4b30, fn_00804b30(e, spell_type));
        if e.get(this, ActiveEffect::bStarted) == 0
            && e.get(this, ActiveEffect::bFinished) == 0
            && e.get(this, ActiveEffect::bActive) != 0
        {
            if player_in_menu_mode(e, target_reference) {
                e.call(EFFECT_FLAG, &args![this, 0x20u32]);
            } else {
                typed_call!(FAMILY, 0x0080_4cd0, fn_00804cd0(e, this));
            }
            e.vcall(base, 0x50, &[]);
            if e.get(this, ActiveEffect::bDone) == 0 && e.get(this, ActiveEffect::bFinished) == 0 {
                'start: {
                    if typed_call!(FAMILY, 0x0080_4b80, fn_00804b80(e, this, 1)) {
                        break 'start;
                    }
                    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
                    if e.call(SETTING_FLAG, &args![setting, 0x0800_0000u32]).bool() {
                        break 'start;
                    }
                    if e.get(this, ActiveEffect::eSpellType) == 4 {
                        let setting = e.call(EFFECT_SETTING, &args![this]).u32();
                        if e.call(SETTING_WORD, &args![setting]).u32() == 0 {
                            break 'start;
                        }
                        let value = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
                        let hundred: f64 = e.global(HUNDRED);
                        // FCOMP; TEST AH,5; JP: skipped unless below.
                        if !(value < hundred) {
                            break 'start;
                        }
                    }
                    if e.get(this, ActiveEffect::eSpellType) == 4 {
                        e.call(EFFECT_FLAG, &args![this, 4u32]);
                    }
                    let first = if e.vcall(owner, 0x18, &[]).u32() == 8 {
                        if owner == 0 {
                            0
                        } else {
                            owner.wrapping_sub(0x30)
                        }
                    } else {
                        0
                    };
                    let second = if e.vcall(owner, 0x18, &[]).u32() == 7 {
                        if owner == 0 {
                            0
                        } else {
                            owner.wrapping_sub(0x30)
                        }
                    } else {
                        0
                    };
                    let skip = if first != 0 {
                        e.vcall(first + 0x3c, 4, &[]).u8()
                    } else if second != 0 {
                        e.vcall(second + 0x3c, 4, &[]).u8()
                    } else {
                        0
                    };
                    if skip != 0 {
                        break 'start;
                    }
                    if player_in_menu_mode(e, target_reference) {
                        e.call(EFFECT_FLAG, &args![this, 0x40u32]);
                        break 'start;
                    }
                    release_hit_effects(e, this);
                    if e.call(HAS_TASK_QUEUE, &[]).bool() {
                        let queue = e.call(TASK_QUEUE, &[]).u32();
                        e.call(QUEUE_TASK, &args![queue, this]);
                    } else {
                        let hit_effects = e.call(MAGIC_HIT_EFFECT_INSTANTIATE, &args![this]).u32();
                        e.set(this, ActiveEffect::pHitEffects, hit_effects);
                    }
                }
                e.set(this, ActiveEffect::bStarted, 1);
            }
        }
        if e.get(this, ActiveEffect::bDone) != 0 {
            break 'update;
        }
        let mut step = x87_quiet_bits(seconds.to_bits());
        let mut clamped = false;
        if !no_duration && !typed_call!(FAMILY, 0x0080_4b60, fn_00804b60(e, this)) {
            let now = e.call(EFFECT_ELAPSED, &args![this]).f64();
            let later = x87_add(now, x87_m32(step));
            let duration = e.call(EFFECT_DURATION, &args![this]).f64();
            // FCOMP; TEST AH,5; JP: clamped only when the duration is below.
            if duration < later {
                let duration = e.call(EFFECT_DURATION, &args![this]).f64();
                let now = e.call(EFFECT_ELAPSED, &args![this]).f64();
                step = x87_store32(x87_sub(duration, now));
                let duration = e.call(EFFECT_DURATION, &args![this]).f64();
                e.mem.set_u32(base + 4, x87_store32(duration));
                clamped = true;
            }
        }
        if !clamped {
            let elapsed = x87_load32(e.mem.u32(base + 4));
            let elapsed = x87_add(elapsed, x87_m32(seconds.to_bits()));
            e.mem.set_u32(base + 4, x87_store32(elapsed));
        }
        if e.get(this, ActiveEffect::bActive) != 0 {
            let hit_effects_due = typed_call!(FAMILY, 0x0080_4b80, fn_00804b80(e, this, 0x40));
            let sound_due = typed_call!(FAMILY, 0x0080_4b80, fn_00804b80(e, this, 0x20));
            if (hit_effects_due || sound_due)
                && target_reference == e.global::<u32>(PLAYER_POINTER)
                && !e.call(INTERFACE_IS_IN_MENU_MODE, &[]).bool()
            {
                if hit_effects_due {
                    release_hit_effects(e, this);
                    let hit_effects = e.call(MAGIC_HIT_EFFECT_INSTANTIATE, &args![this]).u32();
                    e.set(this, ActiveEffect::pHitEffects, hit_effects);
                    typed_call!(FAMILY, 0x0080_4ba0, fn_00804ba0(e, this, 0x40));
                }
                if sound_due {
                    typed_call!(FAMILY, 0x0080_4cd0, fn_00804cd0(e, this));
                    typed_call!(FAMILY, 0x0080_4ba0, fn_00804ba0(e, this, 0x20));
                }
            }
            e.vcall(base, 0xc, &args![x87_quiet_bits(step)]);
        }
        if !no_duration && !typed_call!(FAMILY, 0x0080_4b60, fn_00804b60(e, this)) {
            let effect = e.get(this, ActiveEffect::pEffect);
            let setting = e.call(WORD_AT_14, &args![effect]).u32();
            if e.call(SETTING_FLAG, &args![setting, 0x80u32]).bool() {
                e.set(this, ActiveEffect::bDone, 1);
            } else {
                let duration = e.call(EFFECT_DURATION, &args![this]).f64();
                let elapsed = x87_load32(e.mem.u32(base + 4));
                // FCOMPP; TEST AH,1: done unless below or unordered.
                if !(elapsed < duration || elapsed.is_nan() || duration.is_nan()) {
                    e.set(this, ActiveEffect::bDone, 1);
                }
            }
        }
        let target = e.get(this, ActiveEffect::pTarget);
        if e.vcall(target, 0xc, &[]).bool() {
            let target = e.get(this, ActiveEffect::pTarget);
            let actor = if target == 0 {
                0
            } else {
                target.wrapping_sub(0x94)
            };
            if actor != 0 && e.vcall(actor, 0x22c, &args![1u32]).bool() {
                let setting = e.call(EFFECT_SETTING, &args![this]).u32();
                if !e.call(SETTING_FLAG, &args![setting, 0x1000_0000u32]).bool() {
                    e.set(this, ActiveEffect::bDone, 1);
                }
            }
        }
    }
    if e.get(this, ActiveEffect::bStarted) != 0
        && (e.get(this, ActiveEffect::bDone) != 0 || e.get(this, ActiveEffect::bActive) == 0)
        && e.get(this, ActiveEffect::bFinished) == 0
    {
        e.vcall(base, 0x58, &[]);
        e.set(this, ActiveEffect::bFinished, 1);
        if e.call(BS_SOUND_HANDLE_IS_VALID, &args![base + PERSISTENT_SOUND])
            .bool()
        {
            e.call(BS_SOUND_HANDLE_STOP, &args![base + PERSISTENT_SOUND]);
        }
    }
}

// Typed from 00804b30
/// `1`, `4` or `10` are true; anything else false.
pub fn fn_00804b30(_e: &mut Engine, value: i32) -> bool {
    value == 1 || value == 4 || value == 10
}

// Typed from 00804b60
/// Whether flag 0x100 of `iFlags` is set.
pub fn fn_00804b60(e: &mut Engine, this: Ptr<ActiveEffect>) -> bool {
    e.get(this, ActiveEffect::iFlags) & 0x100 != 0
}

// Typed from 00804b80
/// Whether any of `mask` is set in `iFlags`.
pub fn fn_00804b80(e: &mut Engine, this: Ptr<ActiveEffect>, mask: u32) -> bool {
    e.get(this, ActiveEffect::iFlags) & mask != 0
}

// Typed from 00804ba0
/// Clears `mask` in `iFlags`.
pub fn fn_00804ba0(e: &mut Engine, this: Ptr<ActiveEffect>, mask: u32) {
    let flags = e.get(this, ActiveEffect::iFlags);
    e.set(this, ActiveEffect::iFlags, !mask & flags);
}

// Typed from 00804bc0
/// `ActiveEffect::AdjustEffectiveness` (Xbox PDB): scales the effect by `factor` unless the
/// effect setting (`00825c00(0084e3a0(this))`) has flag 0x180 by `00408680`, or `factor` is
/// one. With the setting's flag 0x100 (`00403e60`) it passes `007df1f0 * factor` to
/// `00693d50`; otherwise the magnitude becomes `00404040(00495460 * factor)`, at least 1.
pub fn active_effect_adjust_effectiveness(e: &mut Engine, this: Ptr<ActiveEffect>, factor: f32) {
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let setting = e.call(WORD_AT_14, &args![owner]).u32();
    if e.call(SETTING_FLAGS, &args![setting, 0x180u32]).bool() {
        return;
    }
    let one: f64 = e.global(ONE);
    // FCOMP; TEST AH,0x44; JP: returns only when equal.
    if x87_load32(factor.to_bits()) == one {
        return;
    }
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let setting = e.call(WORD_AT_14, &args![owner]).u32();
    if e.call(SETTING_FLAG, &args![setting, 0x100u32]).bool() {
        let value = e.call(EFFECT_DURATION, &args![this]).f64();
        let scaled = x87_store32(x87_mul(value, x87_m32(factor.to_bits())));
        e.call(SET_DURATION, &args![this, x87_quiet_bits(scaled)]);
        return;
    }
    let value = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
    let scaled = x87_store32(x87_mul(value, x87_m32(factor.to_bits())));
    let result = e.call(ROUND, &args![x87_quiet_bits(scaled)]).f64();
    // FCOMP; TEST AH,5; JP: 1.0 only when below.
    let magnitude = if result < one {
        x87_store32(1.0)
    } else {
        let value = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
        let scaled = x87_store32(x87_mul(value, x87_m32(factor.to_bits())));
        let result = e.call(ROUND, &args![x87_quiet_bits(scaled)]).f64();
        x87_store32(result)
    };
    typed_call!(
        FAMILY,
        0x0080_4cb0,
        fn_00804cb0(e, this, f32::from_bits(x87_quiet_bits(magnitude)))
    );
}

// Typed from 00804cb0
/// Stores `magnitude` in `fMagnitude` (`FLD`/`FSTP`: a signalling NaN arrives quiet).
pub fn fn_00804cb0(e: &mut Engine, this: Ptr<ActiveEffect>, magnitude: f32) {
    e.mem
        .set_u32(this.addr() + 0x1c, x87_quiet_bits(magnitude.to_bits()));
}

// Typed from 00804cd0
/// Starts the effect's sound. The sound id is `0084e3a0(004fd3e0(007df1d0(this)))` (none when
/// `004fd3e0` returns null); nothing happens without it, without a target object, or when the
/// effect's owner (`0044ddc0`) is of type 4 (slot +0x18). It is looping when the setting has
/// flag 0x400 (`00403e60`), or, when `004fd3e0` is set, when `005e39b0` of the word at +4 of
/// the result of `004e75d0` is non-zero. An actor target plays it through `00933150` (flags
/// 0x112 looping, 0x102 not); another target through `BSAudio`, at the position its
/// reference's slot +0x1f4 gives. A looping sound replaces the effect's persistent sound.
pub fn fn_00804cd0(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let base = this.addr();
    // The frame below `EBP` (0x80 bytes): `local(n)` is `EBP - n`.
    e.with_stack(0x80, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x80 - offset;
        let pointer = e.call(EFFECT_SETTING, &args![this]).u32();
        let sound_id = if e.call(HIT_SOUND, &args![pointer]).u32() == 0 {
            0
        } else {
            let pointer = e.call(EFFECT_SETTING, &args![this]).u32();
            let object = e.call(HIT_SOUND, &args![pointer]).u32();
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object))
        };
        if sound_id == 0 || e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
            return;
        }
        let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        if e.vcall(owner, 0x18, &[]).u32() == 4 {
            return;
        }
        let sound = local(0x24);
        e.call(SOUND_HANDLE_INIT, &args![sound]);
        let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
            0
        } else {
            let target_object = e.call(EFFECT_TARGET, &args![this]).u32();
            e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target_object])
                .u32()
        };
        let setting = e.call(EFFECT_SETTING, &args![this]).u32();
        let mut looping = e.call(SETTING_FLAG, &args![setting, 0x400u32]).u8();
        let pointer = e.call(EFFECT_SETTING, &args![this]).u32();
        if e.call(HIT_SOUND, &args![pointer]).u32() != 0 {
            let buffer = local(0x68);
            let pointer = e.call(EFFECT_SETTING, &args![this]).u32();
            let object = e.call(HIT_SOUND, &args![pointer]).u32();
            let result = e.call(FILL_BUFFER, &args![object, buffer]).u32();
            let word = e.mem.u32(result + 4);
            looping = u8::from(e.call(SOUND_NAME_WORD, &args![word]).u32() != 0);
        }
        if actor != 0 {
            let flags: u32 = if looping != 0 { 0x112 } else { 0x102 };
            let handle = local(0x74);
            let result = e
                .call(
                    ACTOR_SOUND,
                    &args![actor, handle, sound_id, u32::from(looping), flags, 0u32],
                )
                .u32();
            e.call(SOUND_HANDLE_ASSIGN, &args![sound, result]);
            e.call(SOUND_HANDLE_DESTROY, &args![handle]);
        } else {
            let target_object = e.call(EFFECT_TARGET, &args![this]).u32();
            let reference = e.vcall(target_object, 4, &[]).u32();
            if reference != 0 {
                let handle = local(0x44);
                let audio = e.call(BS_AUDIO_Q_INSTANCE, &[]).u32();
                e.call(
                    BS_AUDIO_GET_SOUND_HANDLE_BY_NUMERIC_ID,
                    &args![audio, handle, sound_id, 0x102u32],
                );
                let position = e.vcall(reference, 0x1f4, &[]).u32();
                let x = e.mem.u32(position);
                let y = e.mem.u32(position + 4);
                let z = e.mem.u32(position + 8);
                e.call(
                    BS_SOUND_HANDLE_SET_POSITION,
                    &args![
                        handle,
                        x87_quiet_bits(x),
                        x87_quiet_bits(y),
                        x87_quiet_bits(z)
                    ],
                );
                e.call(BS_SOUND_HANDLE_PLAY, &args![handle, u32::from(looping)]);
                e.call(SOUND_HANDLE_DESTROY, &args![handle]);
            }
        }
        if looping != 0 {
            let persistent = base + PERSISTENT_SOUND;
            if e.call(BS_SOUND_HANDLE_IS_VALID, &args![persistent]).bool() {
                e.call(BS_SOUND_HANDLE_STOP, &args![persistent]);
                e.call(BS_SOUND_HANDLE_RELEASE, &args![persistent]);
            }
            e.call(SOUND_HANDLE_ASSIGN, &args![persistent, sound]);
        }
        e.call(SOUND_HANDLE_DESTROY, &args![sound]);
    });
}

// Typed from 00804f80
/// `ActiveEffect::GetSaveSize` (Xbox PDB): 0x1c bytes, plus (save version 0x2a or later) one
/// count byte and, per hit effect until an empty node, one type byte and its own size (slot
/// +0xd0 with `this` and `argument`), plus 4 (version 0x48 or later) or 1 (0x41 or later).
/// Returns `AX` (16-bit sums).
pub fn active_effect_get_save_size(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) -> u16 {
    let mut size: u16 = 4 + 1 + 1 + 1 + 1 + 4 + 4 + 4 + 4 + 4;
    if save_version(e) >= 0x2a {
        size += 1;
        let list = e.get(this, ActiveEffect::pHitEffects);
        for_each_until_empty(e, list, |e, item| {
            size = size.wrapping_add(1);
            let own = e.vcall(item, 0xd0, &args![this, argument]).u16();
            size = size.wrapping_add(own);
        });
    }
    if save_version(e) >= 0x48 {
        size = size.wrapping_add(4);
    } else if save_version(e) >= 0x41 {
        size = size.wrapping_add(1);
    }
    size
}

// Typed from 008050d0
/// `ActiveEffect::SaveGame` (Xbox PDB): writes the elapsed seconds, the five state bytes,
/// magnitude and duration (`008579b0`), the caster's and target's form ids and the source's
/// `0084e3a0` word (0 when unset; `SaveNumericID`); from save version 0x2a a count byte
/// (stored afterwards where `00825c00` pointed before it was written) and per hit effect
/// until an empty node its type (slot +0x9c) and its own save (slot +0xd4 with `this` and
/// `argument`); then the flags (version 0x48 or later) or flag 1 as a byte (0x41 or later).
pub fn active_effect_save_game(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    let base = this.addr();
    e.with_stack(0x24, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x24 - offset;
        for (offset, size) in [
            (0x04u32, 4u32),
            (0x10, 1),
            (0x11, 1),
            (0x12, 1),
            (0x13, 1),
            (0x14, 1),
            (0x1c, 4),
            (0x20, 4),
        ] {
            save_bytes(e, base + offset, size);
        }
        let caster = e.get(this, ActiveEffect::pCaster);
        let id = if caster == 0 {
            0
        } else {
            e.call(MAGIC_CASTER_GET_FORM_ID, &args![caster]).u32()
        };
        e.mem.set_u32(local(8), id);
        let game = save_load_game(e);
        e.call(SAVE_NUMERIC_ID, &args![game, local(8), 4u32]);
        let target = e.get(this, ActiveEffect::pTarget);
        let id = if target == 0 {
            0
        } else {
            e.call(MAGIC_TARGET_GET_FORM_ID, &args![target]).u32()
        };
        e.mem.set_u32(local(4), id);
        let game = save_load_game(e);
        e.call(SAVE_NUMERIC_ID, &args![game, local(4), 4u32]);
        let source = e.get(this, ActiveEffect::pSource);
        let id = if source == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, source))
        };
        e.mem.set_u32(local(0xc), id);
        let game = save_load_game(e);
        e.call(SAVE_NUMERIC_ID, &args![game, local(0xc), 4u32]);
        if save_version(e) >= 0x2a {
            e.mem.set_u8(local(0xd), 0);
            let count_at = save_position(e);
            save_bytes(e, local(0xd), 1);
            let list = e.get(this, ActiveEffect::pHitEffects);
            for_each_until_empty(e, list, |e, item| {
                let kind = e.vcall(item, 0x9c, &[]).u8();
                e.mem.set_u8(local(0x1d), kind);
                save_bytes(e, local(0x1d), 1);
                e.vcall(item, 0xd4, &args![this, argument]);
                let count = e.mem.u8(local(0xd)).wrapping_add(1);
                e.mem.set_u8(local(0xd), count);
            });
            let count = e.mem.u8(local(0xd));
            e.mem.set_u8(count_at, count);
        }
        if save_version(e) >= 0x48 {
            save_bytes(e, base + 0x18, 4);
        } else if save_version(e) >= 0x41 {
            let flag = typed_call!(FAMILY, 0x0080_4b80, fn_00804b80(e, this, 1));
            e.mem.set_u8(local(0x1e), u8::from(flag));
            save_bytes(e, local(0x1e), 1);
        }
    });
}

// Typed from 00805330
/// `ActiveEffect::LoadGame` (Xbox PDB): reads what `SaveGame` wrote: the elapsed seconds,
/// state bytes, magnitude and duration (`008579e0`), then the caster, target and source ids
/// into +0x28, +0x24 and +0x3c (`LoadNumericID`); from save version 0x2a a count and that
/// many hit effects (a type byte: 5 or 6 make one, another is reported through `005b5e40`
/// and leaves null, whose slot +0xd8 the exe then calls), each loaded (slot +0xd8 with
/// `this` and `argument`) and added to the list; then the flags (version 0x48 or later) or a
/// byte that, when set, runs `00805650` (0x41 or later).
pub fn active_effect_load_game(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    let base = this.addr();
    e.with_stack(0x58, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x58 - offset;
        for (offset, size) in [
            (0x04u32, 4u32),
            (0x10, 1),
            (0x11, 1),
            (0x12, 1),
            (0x13, 1),
            (0x14, 1),
            (0x1c, 4),
            (0x20, 4),
        ] {
            load_bytes(e, base + offset, size);
        }
        for (slot, field) in [(0x14u32, 0x28u32), (0x10, 0x24), (0x18, 0x3c)] {
            let game = save_load_game(e);
            e.call(LOAD_NUMERIC_ID, &args![game, local(slot), 4u32]);
            let id = e.mem.u32(local(slot));
            e.mem.set_u32(base + field, id);
        }
        if save_version(e) >= 0x2a {
            load_bytes(e, local(0x19), 1);
            let mut index = 0u32;
            while index < u32::from(e.mem.u8(local(0x19))) {
                load_bytes(e, local(0x25), 1);
                let kind = e.mem.u8(local(0x25));
                let hit_effect = new_hit_effect(e, kind, 0x0107_93b8);
                e.mem.set_u32(local(0x24), hit_effect);
                e.vcall(hit_effect, 0xd8, &args![this, argument]);
                add_hit_effect(e, this, local(0x24));
                index += 1;
            }
        }
        if save_version(e) >= 0x48 {
            load_bytes(e, base + 0x18, 4);
        } else if save_version(e) >= 0x41 {
            load_bytes(e, local(0x26), 1);
            if e.mem.u8(local(0x26)) != 0 {
                typed_call!(FAMILY, 0x0080_5650, fn_00805650(e, this));
            }
        }
    });
}

// Typed from 00805650
/// Sets flags 2 and 4 of the effect (`00803e80` twice).
pub fn fn_00805650(e: &mut Engine, this: Ptr<ActiveEffect>) {
    e.call(EFFECT_FLAG, &args![this, 2u32]);
    e.call(EFFECT_FLAG, &args![this, 4u32]);
}

// Typed from 00805670
/// `ActiveEffect::InitLoadGame` (Xbox PDB): turns the loaded ids into objects: the caster
/// (`GetMagicCasterByNumericID`) and target (`GetMagicTargetByNumericID`) when set; the
/// source, only when the target id was set, becomes the form of its id (`004839c0`) cast
/// through `__RTDynamicCast` (`01183028` to `01183108`). From save version 0x2a each hit
/// effect until an empty node runs its slot +0xdc with `this` and `argument`.
pub fn active_effect_init_load_game(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    let caster = e.get(this, ActiveEffect::pCaster);
    if caster != 0 {
        let object = e.call(MAGIC_CASTER_BY_NUMERIC_ID, &args![caster]).u32();
        e.set(this, ActiveEffect::pCaster, object);
    }
    let target = e.get(this, ActiveEffect::pTarget);
    if target != 0 {
        let object = e.call(MAGIC_TARGET_BY_NUMERIC_ID, &args![target]).u32();
        e.set(this, ActiveEffect::pTarget, object);
    }
    let source = e.get(this, ActiveEffect::pSource);
    if target != 0 {
        let form = e.call(LOOKUP_FORM, &args![source]).u32();
        let cast = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TES_FORM_TYPE, TES_BOUND_OBJECT_TYPE, 0u32],
            )
            .u32();
        e.set(this, ActiveEffect::pSource, cast);
    }
    if save_version(e) >= 0x2a {
        let list = e.get(this, ActiveEffect::pHitEffects);
        for_each_until_empty(e, list, |e, item| {
            e.vcall(item, 0xdc, &args![this, argument]);
        });
    }
}

// Typed from 00805760
/// `ActiveEffect::FinishInitLoadGame` (Xbox PDB): from save version 0x2a each hit effect
/// until an empty node runs its slot +0xe0 (`this`, `argument`, 0) and is handed to
/// `ProcessLists::AddTempEffect`; then the sound restarts (`00804cd0`) when the effect
/// setting has flag 0x400.
pub fn active_effect_finish_init_load_game(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    if save_version(e) >= 0x2a {
        let list = e.get(this, ActiveEffect::pHitEffects);
        for_each_until_empty(e, list, |e, item| {
            e.vcall(item, 0xe0, &args![this, argument, 0u32]);
            e.call(PROCESS_LISTS_ADD_TEMP_EFFECT, &args![PROCESS_LISTS, item]);
        });
    }
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    if e.call(SETTING_FLAG, &args![setting, 0x400u32]).bool() {
        typed_call!(FAMILY, 0x0080_4cd0, fn_00804cd0(e, this));
    }
}

// Typed from 00805810
/// The bytes `SaveActiveEffect` writes for one effect: 2 more from save version 0x2a, 4 + 1,
/// and the effect's own size (slot +0x10 with `argument`). Returns `AX`.
pub fn fn_00805810(e: &mut Engine, effect: Ptr<ActiveEffect>, argument: u32) -> u16 {
    let mut size = 0u16;
    if save_version(e) >= 0x2a {
        size += 2;
    }
    size += 4;
    size += 1;
    let own = e.vcall(effect.addr(), 0x10, &args![argument]).u16();
    size.wrapping_add(own)
}

// Typed from 00805880
/// `ActiveEffect::SaveActiveEffect` (Xbox PDB, cdecl: effect, argument): from save version
/// 0x2a its size (slot +0x10) as 2 bytes; its spell's form id (`SaveNumericID`); the effect
/// item's index in the spell's list as a byte; then its own save (slot +0x18).
pub fn active_effect_save_active_effect(e: &mut Engine, effect: Ptr<ActiveEffect>, argument: u32) {
    e.with_stack(0xc, |e, frame| {
        let local = |offset: u32| frame.addr() + 0xc - offset;
        if save_version(e) >= 0x2a {
            let size = e.vcall(effect.addr(), 0x10, &args![argument]).u16();
            e.mem.set_u16(local(0xc), size);
            save_bytes(e, local(0xc), 2);
        }
        let spell = e.get(effect, ActiveEffect::pSpell);
        let id = e.call(MAGIC_ITEM_GET_FORM_ID, &args![spell]).u32();
        e.mem.set_u32(local(4), id);
        let game = save_load_game(e);
        e.call(SAVE_NUMERIC_ID, &args![game, local(4), 4u32]);
        let item = e.get(effect, ActiveEffect::pEffect);
        let spell = e.get(effect, ActiveEffect::pSpell);
        let index = e
            .call(
                EFFECT_ITEM_LIST_GET_INDEX,
                &args![spell.wrapping_add(0xc), item],
            )
            .u8();
        e.mem.set_u8(local(5), index);
        save_bytes(e, local(5), 1);
        e.vcall(effect.addr(), 0x18, &args![argument]);
    });
}

// Typed from 00805920
/// `ActiveEffect::LoadActiveEffect` (Xbox PDB, cdecl: argument): reads what
/// `SaveActiveEffect` wrote (the size, 0x1c before save version 0x2a; the spell id; the
/// effect item's index). With the spell (`GetMagicItemByNumericID`) and its effect item
/// (`GetEffectItemByIndex`) it makes the effect (`00403ab0` with 0, spell, item, 0), loads it
/// (slot +0x20) and returns it; otherwise it passes the size to `00857bd0`, reports the id
/// and index through `005b5e40` and returns null.
pub fn active_effect_load_active_effect(e: &mut Engine, argument: u32) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x18 - offset;
        e.mem.set_u16(local(0xc), 0x1c);
        if save_version(e) >= 0x2a {
            load_bytes(e, local(0xc), 2);
        }
        let game = save_load_game(e);
        e.call(LOAD_NUMERIC_ID, &args![game, local(8), 4u32]);
        load_bytes(e, local(0xd), 1);
        let id = e.mem.u32(local(8));
        let spell = e.call(MAGIC_ITEM_BY_NUMERIC_ID, &args![id]).u32();
        if spell != 0 {
            let index = u32::from(e.mem.u8(local(0xd)));
            let item = e
                .call(EFFECT_ITEM_BY_INDEX, &args![spell.wrapping_add(0xc), index])
                .u32();
            if item != 0 {
                let effect = e
                    .call(EFFECT_ARCHETYPES_ACTIVATE, &args![0u32, spell, item, 0u32])
                    .u32();
                e.vcall(effect, 0x20, &args![argument]);
                return effect;
            }
        }
        let size = u32::from(e.mem.u16(local(0xc)));
        let game = save_load_game(e);
        e.call(SKIP_BYTES, &args![game, size]);
        let index = u32::from(e.mem.u8(local(0xd)));
        let id = e.mem.u32(local(8));
        e.call(WARNING, &args![0x0107_93e0u32, id, index]);
        0
    })
}

// Typed from 00805a00
/// The bytes a list of effects takes in the save: 6 more with save-game blocks, 2, and
/// `00805810` per effect until an empty node. With the setting at `011de4e8` set it reports
/// the size through `Error`. Returns `AX`.
pub fn fn_00805a00(e: &mut Engine, list: u32, argument: u32) -> u16 {
    let mut size = 0u16;
    let start = size;
    if use_save_game_blocks(e) {
        size += 4;
        size += 2;
    }
    size += 2;
    for_each_until_empty(e, list, |e, effect| {
        let own = typed_call!(
            FAMILY,
            0x0080_5810,
            fn_00805810(e, Ptr::new(effect), argument)
        );
        size = size.wrapping_add(own);
    });
    if size_reports_enabled(e) {
        let counted = u32::from(size).wrapping_sub(u32::from(start));
        report_save_size(e, COUNTED_SIZE_FORMATS, counted, ACTIVE_EFFECT_FILE, 0x3c8);
    }
    size
}

// Typed from 00805b40
/// Writes a list of effects. With save-game blocks it writes the block marker and a 2-byte
/// size to fill in; then a 2-byte count, each effect until an empty node
/// (`SaveActiveEffect`), and the count where it was. With the setting at `011de4e8` set it
/// reports the bytes written through `Error`; with blocks it reports a size over 0xffff
/// through `005b5e40` and stores the size (16 bits) after the marker.
pub fn fn_00805b40(e: &mut Engine, list: u32, argument: u32) {
    e.with_stack(0x2c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x2c - offset;
        e.mem.set_u16(local(0xc), 0);
        let mut size_at = 0u32;
        let mut start = save_position(e);
        if size_reports_enabled(e) {
            start = save_position(e);
        }
        if use_save_game_blocks(e) {
            size_at = save_block_start(e, local(0x18), local(0xc));
        }
        e.mem.set_u16(local(0x14), 0);
        let count_at = save_position(e);
        save_bytes(e, local(0x14), 2);
        for_each_until_empty(e, list, |e, effect| {
            typed_call!(
                FAMILY,
                0x0080_5880,
                active_effect_save_active_effect(e, Ptr::new(effect), argument)
            );
            let count = e.mem.u16(local(0x14)).wrapping_add(1);
            e.mem.set_u16(local(0x14), count);
        });
        let count = e.mem.u16(local(0x14));
        e.mem.set_u16(count_at, count);
        if size_reports_enabled(e) {
            let end = save_position(e);
            let written = end.wrapping_sub(start);
            report_save_size(e, WRITTEN_SIZE_FORMATS, written, ACTIVE_EFFECT_FILE, 0x3e0);
        }
        if use_save_game_blocks(e) {
            save_block_finish(e, size_at, ACTIVE_EFFECT_FILE, 0x3e0);
        }
    });
}

// Typed from 00805d40
/// Reads a list of effects written by `00805b40`. With save-game blocks it checks the block
/// marker (reporting a wrong one through `005b5e40`) and reads the block's size. The list's
/// effects (until an empty node) are destroyed (slot 0 with 1; `00495460` runs first for
/// `VampirismEffect`s) and the list cleared (`00470470`); then each of the count effects
/// (`LoadActiveEffect`) is inserted with `00825270` (and, for a `VampirismEffect`,
/// `008d8520` runs on `argument` when set). With blocks the position is then checked against
/// the block's size.
pub fn fn_00805d40(e: &mut Engine, list: u32, argument: u32) {
    e.with_stack(0x4c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x4c - offset;
        e.mem.set_u16(local(0xc), 0);
        let mut start = 0u32;
        if use_save_game_blocks(e) {
            start = load_block_start(e, local(0x1c), local(0xc), ACTIVE_EFFECT_FILE, 0x3e8);
        }
        for_each_until_empty(e, list, |e, item| {
            let cast = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![item, 0u32, ACTIVE_EFFECT_TYPE, VAMPIRISM_EFFECT_TYPE, 0u32],
                )
                .u32();
            if cast != 0 {
                // The result goes to a local nothing reads (FSTP).
                e.call(EFFECT_MAGNITUDE, &args![item]);
            }
            if item != 0 {
                e.vcall(item, 0, &args![1u32]);
            }
        });
        e.call(HIT_LIST_CLEAR, &args![list]);
        load_bytes(e, local(0x14), 2);
        let mut index = 0i32;
        while index < i32::from(e.mem.u16(local(0x14))) {
            let effect = typed_call!(
                FAMILY,
                0x0080_5920,
                active_effect_load_active_effect(e, argument)
            );
            let cast = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![
                        effect,
                        0u32,
                        ACTIVE_EFFECT_TYPE,
                        VAMPIRISM_EFFECT_TYPE,
                        0u32
                    ],
                )
                .u32();
            if cast != 0 && argument != 0 {
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, argument));
            }
            if effect != 0 {
                typed_call!(
                    FAMILY,
                    0x007a_7eb0,
                    bs_simple_list_active_effect_insert(e, Ptr::new(list), effect, EFFECT_COMPARE,)
                );
            }
            index += 1;
        }
        if use_save_game_blocks(e) {
            load_block_check(e, start, local(0xc), ACTIVE_EFFECT_FILE, 0x40f);
        }
    });
}

// Typed from 008060e0
/// Each effect until an empty node runs its slot +0x28 with `argument`.
pub fn fn_008060e0(e: &mut Engine, list: u32, argument: u32) {
    for_each_until_empty(e, list, |e, effect| {
        e.vcall(effect, 0x28, &args![argument]);
    });
}

// Typed from 00806130
/// Each effect until an empty node runs its slot +0x2c with `actor`; then, with an actor
/// whose `008d8520` word is set, that object's slot +0x580 runs with 1, 1, 1.
pub fn fn_00806130(e: &mut Engine, list: u32, actor: u32) {
    for_each_until_empty(e, list, |e, effect| {
        e.vcall(effect, 0x2c, &args![actor]);
    });
    if actor != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x580, &args![1u32, 1u32, 1u32]);
    }
}

// Typed from 008061b0
/// Each effect until an empty node runs its slot +0x34 with `argument`.
pub fn fn_008061b0(e: &mut Engine, list: u32, argument: u32) {
    for_each_until_empty(e, list, |e, effect| {
        e.vcall(effect, 0x34, &args![argument]);
    });
}

// Typed from 00806200
/// `ActiveEffect::CheckDeletedCaster` (Xbox PDB): when `caster` is the effect's caster,
/// clears it and returns `true`.
pub fn active_effect_check_deleted_caster(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    caster: u32,
) -> bool {
    if caster == e.get(this, ActiveEffect::pCaster) {
        e.set(this, ActiveEffect::pCaster, 0);
        true
    } else {
        false
    }
}

// Typed from 00806230
/// `ActiveEffect::SaveGame_ov2` (Xbox PDB): writes the effect to the save buffer: the elapsed
/// seconds, the five state bytes, magnitude, duration and flags (`00865e50`), the caster's,
/// target's and displacement spell's form ids (0 when unset), the source form, and the hit
/// effects as a variable-sized value: for each, its type byte (slot +0x9c) and its own save
/// (slot +0xa8 with the buffer); the count closes the value.
pub fn active_effect_save_game_ov2(e: &mut Engine, this: Ptr<ActiveEffect>, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [
        (0x04u32, 4u32),
        (0x10, 1),
        (0x11, 1),
        (0x12, 1),
        (0x13, 1),
        (0x14, 1),
        (0x1c, 4),
        (0x20, 4),
        (0x18, 4),
    ] {
        e.call(SAVE_DATA, &args![buffer, base + offset, size, 0u32]);
    }
    let caster = e.get(this, ActiveEffect::pCaster);
    let id = if caster == 0 {
        0
    } else {
        e.call(MAGIC_CASTER_GET_FORM_ID, &args![caster]).u32()
    };
    e.call(SAVE_FORM_ID, &args![buffer, id, 0u32]);
    let target = e.get(this, ActiveEffect::pTarget);
    let id = if target == 0 {
        0
    } else {
        e.call(MAGIC_TARGET_GET_FORM_ID, &args![target]).u32()
    };
    e.call(SAVE_FORM_ID, &args![buffer, id, 0u32]);
    let displacement = e.get(this, ActiveEffect::pDisplacementSpell);
    let id = if displacement == 0 {
        0
    } else {
        e.call(MAGIC_ITEM_GET_FORM_ID, &args![displacement]).u32()
    };
    e.call(SAVE_FORM_ID, &args![buffer, id, 0u32]);
    let source = e.get(this, ActiveEffect::pSource);
    e.call(SAVE_FORM_ID_OV2, &args![buffer, source, 0u32]);
    let mut count = 0u32;
    let handle = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = e.get(this, ActiveEffect::pHitEffects);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let hit_effect = e.mem.u32(slot);
        if hit_effect != 0 {
            let kind = e.vcall(hit_effect, 0x9c, &[]).u8();
            e.with_stack(4, |e, byte| {
                e.mem.set_u8(byte.addr(), kind);
                e.call(SAVE_DATA, &args![buffer, byte, 1u32, 0u32]);
            });
            e.vcall(hit_effect, 0xa8, &args![buffer]);
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SAVE_VARIABLE_SIZED_VALUE_OV2, &args![buffer, count, handle]);
}

// Typed from 00806420
/// `ActiveEffect::LoadGame_ov2` (Xbox PDB): reads what `SaveGame_ov2` wrote from the load
/// buffer: the elapsed seconds, state bytes, magnitude, duration and flags (`00864980`),
/// the caster, target and displacement spell ids (`LoadFormID_ov2`), the source (the form of
/// `LoadFormID`'s id cast from `TESForm` to `TESBoundObject`), then the hit effects (a
/// variable-sized count; each a type byte, 5 or 6 making one, another reported through
/// `005b5e40` and leaving null; then `00984f60` with `this`, its load (slot +0xb0) and the
/// list).
pub fn active_effect_load_game_ov2(e: &mut Engine, this: Ptr<ActiveEffect>, buffer: u32) {
    let base = this.addr();
    e.with_stack(0x4c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x4c - offset;
        for (offset, size) in [
            (0x04u32, 4u32),
            (0x10, 1),
            (0x11, 1),
            (0x12, 1),
            (0x13, 1),
            (0x14, 1),
            (0x1c, 4),
            (0x20, 4),
            (0x18, 4),
        ] {
            e.call(LOAD_DATA, &args![buffer, base + offset, size]);
        }
        for offset in [0x28u32, 0x24, 0x44] {
            e.call(LOAD_FORM_ID_OV2, &args![buffer, base + offset]);
        }
        let id = e.call(LOAD_FORM_ID, &args![buffer]).u32();
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let source = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TES_FORM_TYPE, TES_BOUND_OBJECT_TYPE, 0u32],
            )
            .u32();
        e.set(this, ActiveEffect::pSource, source);
        let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
        for _ in 0..count {
            e.mem.set_u8(local(0x19), 0);
            e.call(LOAD_DATA, &args![buffer, local(0x19), 1u32]);
            let kind = e.mem.u8(local(0x19));
            let hit_effect = new_hit_effect(e, kind, 0x0107_947c);
            e.mem.set_u32(local(0x18), hit_effect);
            e.call(HIT_EFFECT_SET_EFFECT, &args![hit_effect, this]);
            e.vcall(hit_effect, 0xb0, &args![buffer]);
            add_hit_effect(e, this, local(0x18));
        }
    });
}

// Typed from 008066d0
/// `ActiveEffect::InitLoadGame_ov2` (Xbox PDB): the caster, target and displacement spell
/// ids become their objects (`GetMagicCasterByNumericID`, `GetMagicTargetByNumericID`,
/// `GetMagicItemByNumericID`; 0 stays 0), and each hit effect runs its slot +0xb8 with
/// `argument`.
pub fn active_effect_init_load_game_ov2(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    let caster = e.get(this, ActiveEffect::pCaster);
    let caster = if caster == 0 {
        0
    } else {
        e.call(MAGIC_CASTER_BY_NUMERIC_ID, &args![caster]).u32()
    };
    e.set(this, ActiveEffect::pCaster, caster);
    let target = e.get(this, ActiveEffect::pTarget);
    let target = if target == 0 {
        0
    } else {
        e.call(MAGIC_TARGET_BY_NUMERIC_ID, &args![target]).u32()
    };
    e.set(this, ActiveEffect::pTarget, target);
    let spell = e.get(this, ActiveEffect::pDisplacementSpell);
    let spell = if spell == 0 {
        0
    } else {
        e.call(MAGIC_ITEM_BY_NUMERIC_ID, &args![spell]).u32()
    };
    e.set(this, ActiveEffect::pDisplacementSpell, spell);
    let list = e.get(this, ActiveEffect::pHitEffects);
    for_each_item(e, list, |e, hit_effect| {
        e.vcall(hit_effect, 0xb8, &args![argument]);
    });
}

// Typed from 008067b0
/// `ActiveEffect::FinishLoadGame` (Xbox PDB): restarts the sound (`00804cd0`) when the
/// effect setting has flag 0x400; each hit effect runs its slot +0xbc with `argument` and is
/// handed to `ProcessLists::AddTempEffect`.
pub fn active_effect_finish_load_game(e: &mut Engine, this: Ptr<ActiveEffect>, argument: u32) {
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    if e.call(SETTING_FLAG, &args![setting, 0x400u32]).bool() {
        typed_call!(FAMILY, 0x0080_4cd0, fn_00804cd0(e, this));
    }
    let list = e.get(this, ActiveEffect::pHitEffects);
    for_each_item(e, list, |e, hit_effect| {
        e.vcall(hit_effect, 0xbc, &args![argument]);
        e.call(
            PROCESS_LISTS_ADD_TEMP_EFFECT,
            &args![PROCESS_LISTS, hit_effect],
        );
    });
}

// Typed from 00806840
/// Writes one active effect of a list: its spell's form id (0 when unset), the effect item's
/// index in the spell's list (`+0xc`), the word `00810fd0` gives for its effect setting,
/// then the effect's own save (slot +0x14) as a variable-sized value closed with the number
/// of bytes it wrote (`0084e3a0` before and after).
pub fn fn_00806840(e: &mut Engine, buffer: u32, effect: Ptr<ActiveEffect>) {
    let spell = e.get(effect, ActiveEffect::pSpell);
    let id = if spell == 0 {
        0
    } else {
        e.call(MAGIC_ITEM_GET_FORM_ID, &args![spell]).u32()
    };
    e.call(SAVE_FORM_ID, &args![buffer, id, 0u32]);
    let item = e.get(effect, ActiveEffect::pEffect);
    let spell = e.get(effect, ActiveEffect::pSpell);
    let index = e
        .call(
            EFFECT_ITEM_LIST_GET_INDEX,
            &args![spell.wrapping_add(0xc), item],
        )
        .u8();
    e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), index);
        e.call(SAVE_DATA, &args![buffer, byte, 1u32, 0u32]);
    });
    let item = e.get(effect, ActiveEffect::pEffect);
    let setting = e.call(WORD_AT_14, &args![item]).u32();
    let value = e.call(SETTING_ARCHETYPE, &args![setting]).u32();
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, value]);
    let handle = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let start = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
    e.vcall(effect.addr(), 0x14, &args![buffer]);
    let end = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
    e.call(
        SAVE_VARIABLE_SIZED_VALUE_OV2,
        &args![buffer, end.wrapping_sub(start), handle],
    );
}

// Typed from 00806910
/// `ActiveEffect::LoadActiveEffect_ov2` (Xbox PDB, cdecl: load buffer): reads what
/// `00806840` wrote: the spell (`LoadFormID_ov2`, `GetMagicItemByNumericID`), the effect
/// item's index byte and the setting's word. When the spell has that effect item and its
/// setting's `00810fd0` word matches, it reads the size, makes the effect (`00403ab0` with
/// 0, spell, item, 0), loads it (slot +0x1c) and returns it; otherwise it passes the size to
/// `0049bb50`, warns (`SaveGameWarning`) and returns null.
pub fn active_effect_load_active_effect_ov2(e: &mut Engine, buffer: u32) -> u32 {
    e.with_stack(0x1c, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x1c - offset;
        e.mem.set_u32(local(0xc), 0);
        e.call(LOAD_FORM_ID_OV2, &args![buffer, local(0xc)]);
        let id = e.mem.u32(local(0xc));
        let spell = if id == 0 {
            0
        } else {
            e.call(MAGIC_ITEM_BY_NUMERIC_ID, &args![id]).u32()
        };
        e.mem.set_u8(local(5), 0);
        e.call(LOAD_DATA, &args![buffer, local(5), 1u32]);
        let value = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
        let index = u32::from(e.mem.u8(local(5)));
        if spell != 0 {
            let item = e
                .call(EFFECT_ITEM_BY_INDEX, &args![spell.wrapping_add(0xc), index])
                .u32();
            if item != 0 {
                let setting = e.call(WORD_AT_14, &args![item]).u32();
                if e.call(SETTING_ARCHETYPE, &args![setting]).u32() == value {
                    e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]);
                    let effect = e
                        .call(EFFECT_ARCHETYPES_ACTIVATE, &args![0u32, spell, item, 0u32])
                        .u32();
                    e.vcall(effect, 0x1c, &args![buffer]);
                    return effect;
                }
            }
        }
        let size = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
        e.call(SKIP_VALUE, &args![buffer, size]);
        e.call(SAVE_GAME_WARNING, &args![0x0107_94a8u32, id, index, value]);
        0
    })
}

// Typed from 00806a10
/// `ActiveEffect::SaveActiveEffectList` (Xbox PDB, cdecl: save buffer, list): writes each
/// effect of the list with `00806840` as one variable-sized value closed with their count.
pub fn active_effect_save_active_effect_list(e: &mut Engine, buffer: u32, list: u32) {
    let mut count = 0u32;
    let handle = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        if effect != 0 {
            typed_call!(
                FAMILY,
                0x0080_6840,
                fn_00806840(e, buffer, Ptr::new(effect))
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SAVE_VARIABLE_SIZED_VALUE_OV2, &args![buffer, count, handle]);
}

// Typed from 00806a90
/// `ActiveEffect::LoadActiveEffectList` (Xbox PDB, cdecl: load buffer, list): reverts the
/// list (`RevertActiveEffectList`), then inserts each of the count effects
/// (`LoadActiveEffect_ov2`, nulls skipped) with `00825270`.
pub fn active_effect_load_active_effect_list(e: &mut Engine, buffer: u32, list: u32) {
    typed_call!(
        FAMILY,
        0x0080_6ba0,
        active_effect_revert_active_effect_list(e, buffer, list)
    );
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    for _ in 0..count {
        let effect = typed_call!(
            FAMILY,
            0x0080_6910,
            active_effect_load_active_effect_ov2(e, buffer)
        );
        if effect != 0 {
            typed_call!(
                FAMILY,
                0x007a_7eb0,
                bs_simple_list_active_effect_insert(e, Ptr::new(list), effect, EFFECT_COMPARE,)
            );
        }
    }
}

// Typed from 00806b00
/// Each effect of the list runs its slot +0x24 with `argument`.
pub fn fn_00806b00(e: &mut Engine, argument: u32, list: u32) {
    for_each_item(e, list, |e, effect| {
        e.vcall(effect, 0x24, &args![argument]);
    });
}

// Typed from 00806b50
/// `ActiveEffect::FinishLoadActiveEffectList` (Xbox PDB, cdecl: argument, list): each effect
/// of the list runs its slot +0x40 with `argument`.
pub fn active_effect_finish_load_active_effect_list(e: &mut Engine, argument: u32, list: u32) {
    for_each_item(e, list, |e, effect| {
        e.vcall(effect, 0x40, &args![argument]);
    });
}

// Typed from 00806ba0
/// `ActiveEffect::RevertActiveEffectList` (Xbox PDB, cdecl: argument, list): each effect of
/// the list runs its slot +0x30 with `argument` and is destroyed (slot 0 with 1); then the
/// list is cleared (`00470470`).
pub fn active_effect_revert_active_effect_list(e: &mut Engine, argument: u32, list: u32) {
    for_each_item(e, list, |e, effect| {
        e.vcall(effect, 0x30, &args![argument]);
        e.vcall(effect, 0, &args![1u32]);
    });
    e.call(HIT_LIST_CLEAR, &args![list]);
}

/// This unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x007a_7eb0,
            bs_simple_list_active_effect_insert(Ptr, u32, u32)
        ),
        entry!(0x0080_3fe0, active_effect_copy(Ptr<ActiveEffect>) -> u32),
        entry!(
            0x0080_4090,
            active_effect_copy_data(Ptr<ActiveEffect>, Ptr<ActiveEffect>)
        ),
        entry!(0x0080_4160, active_effect_finalize(Ptr<ActiveEffect>)),
        entry!(0x0080_4210, active_effect_dispel(Ptr<ActiveEffect>, bool)),
        entry!(0x0080_4250, fn_00804250(Ptr<ActiveEffect>) -> bool),
        entry!(0x0080_43f0, fn_008043f0(Ptr<ActiveEffect>, f32, bool)),
        entry!(0x0080_4560, fn_00804560(Ptr<ActiveEffect>, f32)),
        entry!(0x0080_4b30, fn_00804b30(i32) -> bool),
        entry!(0x0080_4b60, fn_00804b60(Ptr<ActiveEffect>) -> bool),
        entry!(0x0080_4b80, fn_00804b80(Ptr<ActiveEffect>, u32) -> bool),
        entry!(0x0080_4ba0, fn_00804ba0(Ptr<ActiveEffect>, u32)),
        entry!(
            0x0080_4bc0,
            active_effect_adjust_effectiveness(Ptr<ActiveEffect>, f32)
        ),
        entry!(0x0080_4cb0, fn_00804cb0(Ptr<ActiveEffect>, f32)),
        entry!(0x0080_4cd0, fn_00804cd0(Ptr<ActiveEffect>)),
        entry!(
            0x0080_4f80,
            active_effect_get_save_size(Ptr<ActiveEffect>, u32) -> u16
        ),
        entry!(0x0080_50d0, active_effect_save_game(Ptr<ActiveEffect>, u32)),
        entry!(0x0080_5330, active_effect_load_game(Ptr<ActiveEffect>, u32)),
        entry!(0x0080_5650, fn_00805650(Ptr<ActiveEffect>)),
        entry!(
            0x0080_5670,
            active_effect_init_load_game(Ptr<ActiveEffect>, u32)
        ),
        entry!(
            0x0080_5760,
            active_effect_finish_init_load_game(Ptr<ActiveEffect>, u32)
        ),
        entry!(0x0080_5810, fn_00805810(Ptr<ActiveEffect>, u32) -> u16),
        entry!(
            0x0080_5880,
            active_effect_save_active_effect(Ptr<ActiveEffect>, u32)
        ),
        entry!(0x0080_5920, active_effect_load_active_effect(u32) -> u32),
        entry!(0x0080_5a00, fn_00805a00(u32, u32) -> u16),
        entry!(0x0080_5b40, fn_00805b40(u32, u32)),
        entry!(0x0080_5d40, fn_00805d40(u32, u32)),
        entry!(0x0080_60e0, fn_008060e0(u32, u32)),
        entry!(0x0080_6130, fn_00806130(u32, u32)),
        entry!(0x0080_61b0, fn_008061b0(u32, u32)),
        entry!(
            0x0080_6200,
            active_effect_check_deleted_caster(Ptr<ActiveEffect>, u32) -> bool
        ),
        entry!(
            0x0080_6230,
            active_effect_save_game_ov2(Ptr<ActiveEffect>, u32)
        ),
        entry!(
            0x0080_6420,
            active_effect_load_game_ov2(Ptr<ActiveEffect>, u32)
        ),
        entry!(
            0x0080_66d0,
            active_effect_init_load_game_ov2(Ptr<ActiveEffect>, u32)
        ),
        entry!(
            0x0080_67b0,
            active_effect_finish_load_game(Ptr<ActiveEffect>, u32)
        ),
        entry!(0x0080_6840, fn_00806840(u32, Ptr<ActiveEffect>)),
        entry!(0x0080_6910, active_effect_load_active_effect_ov2(u32) -> u32),
        entry!(0x0080_6a10, active_effect_save_active_effect_list(u32, u32)),
        entry!(0x0080_6a90, active_effect_load_active_effect_list(u32, u32)),
        entry!(0x0080_6b00, fn_00806b00(u32, u32)),
        entry!(
            0x0080_6b50,
            active_effect_finish_load_active_effect_list(u32, u32)
        ),
        entry!(
            0x0080_6ba0,
            active_effect_revert_active_effect_list(u32, u32)
        ),
    ]
}
