//! `IngredientItem` (Xbox PDB unit `fallout shared/magic/ingredientitem`, translated in
//! `ingredientitem.rs`): its `InitItem`, its save of its components and the save of its 8-byte
//! data as a chunk.
//!
//! An `IngredientItem` is `MagicItemObject` (the form at +0, the `MagicItem` subobject at +0x30)
//! plus its components; the save functions are `MagicItem` virtual functions and get the
//! subobject as `this`.
//!
//! **Native.** The form's `SaveData` and `__AddChunkData` are typed calls of the forms family;
//! the components' functions, `MagicItemObject::InitItem`, the byte-order helpers and the chunk
//! tag's virtual slot stay by address. No floats.

use crate::forms;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Where the `MagicItem` subobject sits in the object.
const MAGIC_ITEM: u32 = 0x30;
/// The form's flag 8 (`004013e0`, thiscall): `InitItem` does nothing when it is set.
const FORM_FLAG_8: u32 = 0x0040_13e0;
/// The components' `InitItem`s (thiscall on the component, the form): script, destructible data,
/// model texture swap; and `MagicItemObject::InitItem` (thiscall).
const SCRIPT_INIT: u32 = 0x0048_cd90;
const DESTRUCTIBLE_INIT: u32 = 0x0047_8be0;
const MODEL_INIT: u32 = 0x0048_aa80;
const MAGIC_ITEM_OBJECT_INIT: u32 = 0x0040_c9d0;
/// The components' saves (thiscall on the component): `TESModelTextureSwap::Save` (three tags,
/// `RET 0xc`), `TESTexture::Save` (a tag), `TESScriptableForm::Save`,
/// `BGSDestructibleObjectForm::Save`, `BGSEquipType::Save`.
const MODEL_SAVE: u32 = 0x0048_a520;
const TEXTURE_SAVE: u32 = 0x0048_e370;
const SCRIPT_SAVE: u32 = 0x0048_cca0;
const DESTRUCTIBLE_SAVE: u32 = 0x0047_7f20;
const EQUIP_TYPE_SAVE: u32 = 0x0047_9350;
/// The chunk tags `MODL`, `MODT`, `MODS` and `ICON`.
const TAG_MODL: u32 = 0x4c44_4f4d;
const TAG_MODT: u32 = 0x5444_4f4d;
const TAG_MODS: u32 = 0x5344_4f4d;
const TAG_ICON: u32 = 0x4e4f_4349;
/// Whether saved data is byte-swapped (`00401500`, the byte at `011c54ba`), and the swap of one
/// word in place (`00503210`, thiscall).
const SAVE_SWAPS_BYTES: u32 = 0x0040_1500;
const SWAP_WORD: u32 = 0x0050_3210;
/// The `MagicItem` slot of the chunk tag (`GetChunkID`).
const SLOT_CHUNK_ID: u32 = 0x24;
/// The data in the subobject (object + 0x9c) and its size.
const DATA_IN_MAGIC_ITEM: u32 = 0x6c;
const DATA_SIZE: u32 = 8;

// Typed from 00409c70
/// `IngredientItem::SaveMagicItemComponents` (the `MagicItem` slot 0x38, `this` the subobject):
/// the model texture swap (+0x1c, tags `MODL`, `MODT`, `MODS`), the icon (+0x3c, `ICON`), the
/// script (+0x48), the destructible data (+0x64), the equip type (+0x5c), then the form's
/// `SaveData` on the object.
pub fn save_components(e: &mut Engine, this: u32) {
    e.call(
        MODEL_SAVE,
        &args![this.wrapping_add(0x1c), TAG_MODL, TAG_MODT, TAG_MODS],
    );
    e.call(TEXTURE_SAVE, &args![this.wrapping_add(0x3c), TAG_ICON]);
    e.call(SCRIPT_SAVE, &args![this.wrapping_add(0x48)]);
    e.call(DESTRUCTIBLE_SAVE, &args![this.wrapping_add(0x64)]);
    e.call(EQUIP_TYPE_SAVE, &args![this.wrapping_add(0x5c)]);
    typed_call!(
        forms::FAMILY,
        0x0048_5e00,
        forms::tesform::save_data(e, this.wrapping_sub(MAGIC_ITEM))
    );
}

// Typed from 00409ce0
/// The `MagicItem` slot 0x3c (`SaveMagicItemData`, `this` the subobject): the 8 bytes at +0x6c as
/// a chunk tagged with the subobject's slot 0x24; when saved data is byte-swapped (`00401500`,
/// asked before and after) the first word is swapped (`00503210`) before the write and back after.
pub fn save_data(e: &mut Engine, this: u32) {
    let data = this.wrapping_add(DATA_IN_MAGIC_ITEM);
    if e.call(SAVE_SWAPS_BYTES, &[]).bool() {
        e.call(SWAP_WORD, &args![data]);
    }
    let tag = e.vcall(this, SLOT_CHUNK_ID, &[]).u32();
    typed_call!(
        forms::FAMILY,
        0x0048_5990,
        forms::tesform::add_chunk_data(e, tag, data, DATA_SIZE)
    );
    if e.call(SAVE_SWAPS_BYTES, &[]).bool() {
        e.call(SWAP_WORD, &args![data]);
    }
}

// Typed from 00409d40
/// `IngredientItem::InitItem` (Xbox PDB): nothing when the form's flag 8 is set (`004013e0`);
/// otherwise the script's (+0x78), the destructible data's (+0x94) and the model texture swap's
/// (+0x4c) `InitItem`, each given the form, then `MagicItemObject::InitItem`.
pub fn init_item(e: &mut Engine, this: u32) {
    if e.call(FORM_FLAG_8, &args![this]).bool() {
        return;
    }
    e.call(SCRIPT_INIT, &args![this.wrapping_add(0x78), this]);
    e.call(DESTRUCTIBLE_INIT, &args![this.wrapping_add(0x94), this]);
    e.call(MODEL_INIT, &args![this.wrapping_add(0x4c), this]);
    e.call(MAGIC_ITEM_OBJECT_INIT, &args![this]);
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_9c70, save_components(u32)),
        entry!(0x0040_9ce0, save_data(u32)),
        entry!(0x0040_9d40, init_item(u32)),
    ]
}
