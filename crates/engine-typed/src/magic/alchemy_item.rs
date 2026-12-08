//! `AlchemyItem` (Xbox PDB unit `fallout shared/magic/alchemyitem`, translated in
//! `alchemyitem.rs`): the `MagicItemObject` constructor, the item's save of its components and of
//! its 0x14-byte data, its `InitItem` (the addiction item and the consumption sound resolved from
//! their form ids), its chunk load, the comparison and copy of the data with another item, its
//! cost, the folded one-word accessors of the data (`+0xb8`, `+0xc0`, `+0xc8`), the file's form
//! version and `IsWater`.
//!
//! An `AlchemyItem` is `MagicItemObject`: the form at +0, the `MagicItem` subobject at +0x30 (its
//! effect list at +0x3c), the components, then the data block at +0xb8. The `MagicItem` virtual
//! functions get the subobject as `this`, the `EffectItemList` one (the cost) the list.
//!
//! **Native.** The unit's accessors are typed calls of each other, the `MagicItem` constructor
//! (`00402c90`) and the effect list's cost (`004063e0`) of the effect item list's; the form's save, load, file,
//! compile index and lookup are typed calls of the forms family, the stores at +0xc0 and +8 of the
//! setup and cell refs families' folded bodies, the form id of the leaves', `memcmp` and `memcpy`
//! of the runtime's. Everything else stays by address: the components' own save, init and load
//! functions, the casts, the byte-order helpers, the log line (an `overridable.tsv` row), the
//! editor id lookup (another) and the virtual slots. **Floats.** The cost is the override loaded
//! with `FILD` (exact) or the effect list's cost passed through `ST0`: no rounding here.

use super::{effect_item_list, FAMILY};
use crate::{cell_refs, crt, draw_f, forms, image, scripts, setup};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `AlchemyItem` (Xbox PDB) on PC, 0xd8 bytes: of its `AlchemyItemData` at +0xb8 the cost
    /// override, the addiction item (a `SpellItem *`) and the consumption sound (a `TESSound *`)
    /// are read here.
    pub struct AlchemyItem / AlchemyItemImage: 0xd8 {
        0x00 _pad00: [u8; 0xb8],
        0xb8 iCostOverride: i32,
        0xbc _padbc: [u8; 4],
        0xc0 pAddictionItem: u32,
        0xc4 _padc4: [u8; 4],
        0xc8 pConsumptionSound: u32,
        0xcc _padcc: [u8; 0xc],
    }

    /// The header of the record a file is reading (`FORM`, Xbox PDB), 0x18 bytes: its form version
    /// at +0x14.
    pub struct RecordHeader / RecordHeaderImage: 0x18 {
        0x00 _pad00: [u8; 0x14],
        0x14 sFormVersion: u16,
        0x16 _pad16: [u8; 2],
    }

    /// `TESFile` (Xbox PDB) on PC, 0x42c bytes: the current record's header at +0x240.
    pub struct TESFile / TESFileImage: 0x42c {
        0x000 _pad000: [u8; 0x240],
        0x240 m_currentform: Inline<RecordHeader> = RecordHeaderImage,
        0x258 _pad258: [u8; 0x1d4],
    }
}

/// Where the `MagicItem` subobject and its effect list sit in the object, and the data block in
/// the subobject (object + 0xb8).
pub(super) const MAGIC_ITEM: u32 = 0x30;
pub(super) const EFFECT_LIST: u32 = 0x3c;
const DATA_IN_MAGIC_ITEM: u32 = 0x88;
/// The data block's size.
const DATA_SIZE: u32 = 0x14;

/// The vtables the constructor stores: the object's, the `MagicItem` subobject's and its effect
/// list's.
const OBJECT_VTABLE: u32 = 0x0101_1b4c;
const MAGIC_ITEM_VTABLE: u32 = 0x0101_1b04;
const EFFECT_LIST_VTABLE: u32 = 0x0101_1aec;

/// The chunk tags, as the little-endian words of their four characters.
const TAG_MODL: u32 = 0x4c44_4f4d;
const TAG_MODT: u32 = 0x5444_4f4d;
const TAG_MODS: u32 = 0x5344_4f4d;
const TAG_MODD: u32 = 0x4444_4f4d;
const TAG_MOSD: u32 = 0x4453_4f4d;
const TAG_ICON: u32 = 0x4e4f_4349;
const TAG_MICO: u32 = 0x4f43_494d;
const TAG_SCRI: u32 = 0x4952_4353;
const TAG_DEST: u32 = 0x5453_4544;
const TAG_DSTD: u32 = 0x4454_5344;
const TAG_ETYP: u32 = 0x5059_5445;
const TAG_YNAM: u32 = 0x4d41_4e59;
const TAG_ZNAM: u32 = 0x4d41_4e5a;
const TAG_DATA: u32 = 0x4154_4144;

/// The components' saves (thiscall on the component): `TESModelTextureSwap::Save` (three tags,
/// `RET 0xc`), `TESTexture::Save` (a tag), `BGSMessageIcon::Save` (a tag),
/// `TESScriptableForm::Save`, `BGSDestructibleObjectForm::Save`, `BGSPickupPutdownSounds::Save`,
/// `BGSEquipType::Save`.
const MODEL_SAVE: u32 = 0x0048_a520;
const TEXTURE_SAVE: u32 = 0x0048_e370;
const MESSAGE_ICON_SAVE: u32 = 0x0047_a240;
const SCRIPT_SAVE: u32 = 0x0048_cca0;
const DESTRUCTIBLE_SAVE: u32 = 0x0047_7f20;
const SOUNDS_SAVE: u32 = 0x0047_b560;
const EQUIP_TYPE_SAVE: u32 = 0x0047_9350;
/// The consumption sound's getter (`009acce0`, the word at +0xc8, thiscall).
const CONSUMPTION_SOUND: u32 = 0x009a_cce0;
/// Whether saved data is byte-swapped (`00401500`, the byte at `011c54ba`), and the data block's
/// swap (`00403720`, thiscall: its four words).
const SAVE_SWAPS_BYTES: u32 = 0x0040_1500;
const SWAP_DATA: u32 = 0x0040_3720;
/// The `MagicItem` slot of the chunk tag (`GetChunkID`) and of the data block (`GetData`).
const SLOT_CHUNK_ID: u32 = 0x24;
const SLOT_DATA: u32 = 0x28;
/// The form's slot of its editor id.
const SLOT_EDITOR_ID: u32 = 0x130;
/// The form's flag 8 (`004013e0`, thiscall): `InitItem` does nothing when it is set.
const FORM_FLAG_8: u32 = 0x0040_13e0;
/// The components' `InitItem`s (thiscall on the component, the form): script, destructible data,
/// model texture swap, pickup and putdown sounds; and `MagicItemObject::InitItem` (thiscall).
const SCRIPT_INIT: u32 = 0x0048_cd90;
const DESTRUCTIBLE_INIT: u32 = 0x0047_8be0;
const MODEL_INIT: u32 = 0x0048_aa80;
const MAGIC_ITEM_OBJECT_INIT: u32 = 0x0040_c9d0;
const SOUNDS_INIT: u32 = 0x0047_b6a0;
/// `__RTDynamicCast` (cdecl: object, offset, from, to, is a reference) and the type descriptors it
/// is given: `TESForm`, `SpellItem`, `TESSound`, `MagicItem`, `AlchemyItem`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_SOUND: u32 = 0x0118_32fc;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
pub(super) const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
/// The log line (cdecl, `printf`-style; an `overridable.tsv` row) and its two formats, for an
/// addiction item and a consumption sound that do not resolve.
const LOG: u32 = 0x005b_5e40;
const MISSING_ADDICTION_ITEM: u32 = 0x0101_1dd0;
const MISSING_CONSUMPTION_SOUND: u32 = 0x0101_1d80;
/// The file's chunk readers: its size (`00401660`, the word at +0x25c), the chunk into a buffer
/// (`00472890`, thiscall: buffer, size) and the chunk's one word (`004727f0`, thiscall: its
/// address).
const CHUNK_SIZE: u32 = 0x0040_1660;
const READ_CHUNK: u32 = 0x0047_2890;
const READ_CHUNK_WORD: u32 = 0x0047_27f0;
/// The components' chunk loads (cdecl: component, file): model, texture, message icon,
/// destructible data; the texture swap list's unpack (thiscall: buffer, size, form version); a
/// component's store of a form id (`006ecd40`, thiscall).
const MODEL_LOAD: u32 = 0x0048_92d0;
const TEXTURE_LOAD: u32 = 0x0048_e3d0;
const MESSAGE_ICON_LOAD: u32 = 0x0047_a290;
const DESTRUCTIBLE_LOAD: u32 = 0x0047_81e0;
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
const STORE_FORM_ID: u32 = 0x006e_cd40;
/// The components' offsets from the `MagicItem` subobject: model, icon, message icon, script,
/// equip type, destructible data, pickup and putdown sounds.
const MODEL: u32 = 0x1c;
const ICON: u32 = 0x3c;
const MESSAGE_ICON: u32 = 0x48;
const SCRIPT: u32 = 0x58;
const EQUIP_TYPE: u32 = 0x6c;
const DESTRUCTIBLE: u32 = 0x74;
const SOUNDS: u32 = 0x7c;
/// Whether the data's flags byte has a bit of the mask (`004029d0`, thiscall on the object).
const HAS_FLAG: u32 = 0x0040_29d0;
/// `TESForm::GetFormByEditorID` (cdecl; an `overridable.tsv` row), `"WaterLIST"`, and the form
/// list's `contains` (`005f65d0`, thiscall: the address of a word holding the form).
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const WATER_LIST: u32 = 0x0101_1e20;
const LIST_CONTAINS: u32 = 0x005f_65d0;

/// The `MagicItem` subobject's object.
fn object_of(this: u32) -> Ptr<AlchemyItem> {
    Ptr::new(this.wrapping_sub(MAGIC_ITEM))
}

/// The addiction item ([`addiction_item`]).
pub(super) fn addiction(e: &mut Engine, object: Ptr<AlchemyItem>) -> u32 {
    typed_call!(FAMILY, 0x0040_30b0, addiction_item(e, object))
}

/// The store of the addiction item (`00874460`, the folded store at +0xc0).
fn set_addiction(e: &mut Engine, object: Ptr<AlchemyItem>, value: u32) {
    typed_call!(
        setup::FAMILY,
        0x0087_4460,
        setup::pass::set_operations(e, object.cast(), value)
    );
}

/// The consumption sound (`009acce0`).
fn consumption_sound(e: &mut Engine, object: Ptr<AlchemyItem>) -> u32 {
    e.call(CONSUMPTION_SOUND, &args![object]).u32()
}

/// A form's id (`0084e3a0`, the word at +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// Whether saved data is byte-swapped (`00401500`).
fn save_swaps_bytes(e: &mut Engine) -> bool {
    e.call(SAVE_SWAPS_BYTES, &[]).bool()
}

/// What `__RTDynamicCast` makes of `object` from `from` to `to`.
fn cast_to(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, 0u32, from, to, 0u32])
        .u32()
}

/// The component at `offset` of the subobject `this`, 0 when the object's address is 0.
fn component(this: u32, offset: u32) -> u32 {
    if this.wrapping_sub(MAGIC_ITEM) == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

// Typed from 00402b40
/// `MagicItemObject::MagicItemObject` (Xbox PDB): `TESBoundObject`'s constructor (`0050e820`), the
/// `MagicItem` parts' (`00402c90` on the +0x30 subobject), then the three vtables (the object's,
/// +0x30 and +0x3c). Answers `this`. The exe's exception frame around the second constructor only
/// matters to an unwind, which nothing here raises.
pub fn new(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0050_e820,
        forms::object::bound_object_construct(e, this)
    );
    typed_call!(
        FAMILY,
        0x0040_2c90,
        effect_item_list::magic_item_new(e, Ptr::new(this.wrapping_add(MAGIC_ITEM)))
    );
    e.mem.set_u32(this, OBJECT_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(MAGIC_ITEM), MAGIC_ITEM_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(EFFECT_LIST), EFFECT_LIST_VTABLE);
    this
}

// Typed from 00402f10
/// `AlchemyItem::SaveMagicItemComponents` (Xbox PDB; the `MagicItem` slot 0x38, `this` the
/// subobject): the model with its tags `MODL`, `MODT`, `MODS`, the icon (`ICON`), the message icon
/// (`MICO`), the script, the destructible data, the pickup and putdown sounds, the equip type, then
/// the form's `SaveData` on the object.
pub fn save_components(e: &mut Engine, this: u32) {
    e.call(
        MODEL_SAVE,
        &args![this.wrapping_add(MODEL), TAG_MODL, TAG_MODT, TAG_MODS],
    );
    e.call(TEXTURE_SAVE, &args![this.wrapping_add(ICON), TAG_ICON]);
    e.call(
        MESSAGE_ICON_SAVE,
        &args![this.wrapping_add(MESSAGE_ICON), TAG_MICO],
    );
    e.call(SCRIPT_SAVE, &args![this.wrapping_add(SCRIPT)]);
    e.call(DESTRUCTIBLE_SAVE, &args![this.wrapping_add(DESTRUCTIBLE)]);
    e.call(SOUNDS_SAVE, &args![this.wrapping_add(SOUNDS)]);
    e.call(EQUIP_TYPE_SAVE, &args![this.wrapping_add(EQUIP_TYPE)]);
    typed_call!(
        forms::FAMILY,
        0x0048_5e00,
        forms::tesform::save_data(e, this.wrapping_sub(MAGIC_ITEM))
    );
}

// Typed from 00402f90
/// The `MagicItem` slot 0x3c (`SaveMagicItemData`, Xbox PDB; `this` the subobject): the 0x14-byte
/// data block (object + 0xb8) as a chunk tagged with the subobject's slot 0x24. For the write the
/// addiction item and the consumption sound are replaced by their form ids (0 for none; each
/// getter asked again for the test and for the id), and the block is swapped (`00403720`) before
/// and after when saved data is byte-swapped; then the two pointers are put back.
pub fn save_data(e: &mut Engine, this: u32) {
    let object = object_of(this);
    let data = this.wrapping_add(DATA_IN_MAGIC_ITEM);
    let addiction_item = addiction(e, object);
    let addiction_id = if addiction(e, object) == 0 {
        0
    } else {
        let item = addiction(e, object);
        form_id(e, item)
    };
    set_addiction(e, object, addiction_id);
    let sound = consumption_sound(e, object);
    let sound_id = if consumption_sound(e, object) == 0 {
        0
    } else {
        let sound = consumption_sound(e, object);
        form_id(e, sound)
    };
    typed_call!(
        FAMILY,
        0x0040_30d0,
        set_consumption_sound(e, object, sound_id)
    );
    if save_swaps_bytes(e) {
        e.call(SWAP_DATA, &args![data]);
    }
    let tag = e.vcall(this, SLOT_CHUNK_ID, &[]).u32();
    typed_call!(
        forms::FAMILY,
        0x0048_5990,
        forms::tesform::add_chunk_data(e, tag, data, DATA_SIZE)
    );
    if save_swaps_bytes(e) {
        e.call(SWAP_DATA, &args![data]);
    }
    set_addiction(e, object, addiction_item);
    typed_call!(FAMILY, 0x0040_30d0, set_consumption_sound(e, object, sound));
}

// Typed from 004030b0
/// The word at +0xc0 (`AlchemyItem`'s addiction item, Xbox PDB). The exe folds every class's
/// getter of its word at +0xc0 into this body.
pub fn addiction_item(e: &mut Engine, this: Ptr<AlchemyItem>) -> u32 {
    e.get(this, AlchemyItem::pAddictionItem)
}

// Typed from 004030d0
/// Stores `value` at +0xc8 (`AlchemyItem`'s consumption sound, Xbox PDB; folded like
/// [`addiction_item`]). `RET 4`.
pub fn set_consumption_sound(e: &mut Engine, this: Ptr<AlchemyItem>, value: u32) {
    e.set(this, AlchemyItem::pConsumptionSound, value);
}

/// One reference's resolution in `InitItem`: the file (`TESForm::GetFile(-1)`), the id in a stack
/// word given the file's compile index (`AddCompileIndex`), the form of that id cast from
/// `TESForm` to `target`. Answers the compiled id and the cast.
fn resolve(e: &mut Engine, this: Ptr<AlchemyItem>, id: u32, target: u32) -> (u32, u32) {
    let file = typed_call!(
        forms::FAMILY,
        0x0048_4e60,
        forms::tesform::get_file(e, this.addr(), -1)
    );
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), id);
        typed_call!(
            forms::FAMILY,
            0x0048_5d50,
            forms::tesform::add_compile_index(e, local.addr(), file)
        );
        let compiled = e.mem.u32(local.addr());
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, compiled)
        );
        (compiled, cast_to(e, form, TYPE_FORM, target))
    })
}

/// The log line for a reference that did not resolve: the format, the id, the form's editor id
/// (slot 0x130) and its form id, the form id read first.
fn log_missing(e: &mut Engine, this: Ptr<AlchemyItem>, format: u32, id: u32) {
    let own_id = form_id(e, this.addr());
    let name = e.vcall(this.addr(), SLOT_EDITOR_ID, &[]).u32();
    e.call(LOG, &args![format, id, name, own_id]);
}

// Typed from 004030f0
/// `AlchemyItem::InitItem` (Xbox PDB): nothing when the form's flag 8 is set (`004013e0`).
/// Otherwise the script's, the destructible data's, the model's, `MagicItemObject`'s and the
/// pickup and putdown sounds' `InitItem`, then each reference that is set, the addiction item (to
/// a `SpellItem`) and then the consumption sound (to a `TESSound`), resolved from its form id and
/// stored back; one that stays null afterwards writes the "MASTERFILE: Failed to find" log line.
pub fn init_item(e: &mut Engine, this: Ptr<AlchemyItem>) {
    if e.call(FORM_FLAG_8, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    let at = |offset: u32| base.wrapping_add(MAGIC_ITEM).wrapping_add(offset);
    e.call(SCRIPT_INIT, &args![at(SCRIPT), this]);
    e.call(DESTRUCTIBLE_INIT, &args![at(DESTRUCTIBLE), this]);
    e.call(MODEL_INIT, &args![at(MODEL), this]);
    e.call(MAGIC_ITEM_OBJECT_INIT, &args![this]);
    e.call(SOUNDS_INIT, &args![at(SOUNDS), this]);
    let item = addiction(e, this);
    if item != 0 {
        let (id, cast) = resolve(e, this, item, TYPE_SPELL_ITEM);
        set_addiction(e, this, cast);
        if addiction(e, this) == 0 {
            log_missing(e, this, MISSING_ADDICTION_ITEM, id);
        }
    }
    let sound = consumption_sound(e, this);
    if sound != 0 {
        let (id, cast) = resolve(e, this, sound, TYPE_SOUND);
        typed_call!(FAMILY, 0x0040_30d0, set_consumption_sound(e, this, cast));
        if consumption_sound(e, this) == 0 {
            log_missing(e, this, MISSING_CONSUMPTION_SOUND, id);
        }
    }
}

/// The chunk's one word, read into a stack word that starts as 0 (`004727f0`).
fn chunk_word(e: &mut Engine, file: u32) -> u32 {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        e.call(READ_CHUNK_WORD, &args![file, local]);
        e.mem.u32(local.addr())
    })
}

// Typed from 00403280
/// The `MagicItem` slot 0x40 (`LoadMagicItemChunk`, Xbox PDB; `this` the subobject, `RET 8`): the
/// chunk `chunk` of `file` to the part it belongs to. `MODL`, `MODT`, `MODD`, `MOSD` to the model,
/// `ICON` to the icon, `MICO` to the message icon, `DEST` and `DSTD` to the destructible data (each
/// component's address 0 when the object's is); `MODS` read whole into a stack buffer and unpacked
/// into the model with the file's form version; `SCRI` stored in the script, which is then
/// initialized; `ETYP` and `YNAM` stored in the equip type and the pickup sound, `ZNAM` at +8 of
/// the sounds (the putdown sound); `DATA` to the form's `LoadData`. Any other tag is ignored.
pub fn load_chunk(e: &mut Engine, this: u32, file: Ptr<TESFile>, chunk: u32) {
    let object = this.wrapping_sub(MAGIC_ITEM);
    match chunk {
        TAG_MODD | TAG_MOSD | TAG_MODL | TAG_MODT => {
            e.call(MODEL_LOAD, &args![component(this, MODEL), file]);
        }
        TAG_MODS => {
            let size = e.call(CHUNK_SIZE, &args![file]).u32();
            e.with_stack(size.wrapping_add(15) & !15, |e, buffer| {
                e.call(READ_CHUNK, &args![file, buffer, size]);
                let version = typed_call!(FAMILY, 0x0040_3570, form_version(e, file));
                e.call(
                    UNPACK_TEXTURE_SWAP,
                    &args![this.wrapping_add(MODEL), buffer, size, u32::from(version)],
                );
            });
        }
        TAG_ICON => {
            e.call(TEXTURE_LOAD, &args![component(this, ICON), file]);
        }
        TAG_MICO => {
            e.call(
                MESSAGE_ICON_LOAD,
                &args![component(this, MESSAGE_ICON), file],
            );
        }
        TAG_SCRI => {
            let id = chunk_word(e, file.addr());
            e.call(STORE_FORM_ID, &args![this.wrapping_add(SCRIPT), id]);
            e.call(SCRIPT_INIT, &args![this.wrapping_add(SCRIPT), object]);
        }
        TAG_DEST | TAG_DSTD => {
            e.call(
                DESTRUCTIBLE_LOAD,
                &args![component(this, DESTRUCTIBLE), file],
            );
        }
        TAG_ETYP => {
            let id = chunk_word(e, file.addr());
            e.call(STORE_FORM_ID, &args![this.wrapping_add(EQUIP_TYPE), id]);
        }
        TAG_YNAM => {
            let id = chunk_word(e, file.addr());
            e.call(STORE_FORM_ID, &args![this.wrapping_add(SOUNDS), id]);
        }
        TAG_ZNAM => {
            let id = chunk_word(e, file.addr());
            typed_call!(
                cell_refs::FAMILY,
                0x0040_3550,
                cell_refs::extra_list::set_next(e, this.wrapping_add(SOUNDS), id)
            );
        }
        TAG_DATA => {
            typed_call!(
                forms::FAMILY,
                0x0048_61f0,
                forms::tesform::load_data(e, object, file.addr(), 0, 0)
            );
        }
        _ => {}
    }
}

// Typed from 00403570
/// The form version of the record `this` (a `TESFile`) is reading: the `u16` at +0x254.
pub fn form_version(e: &mut Engine, this: Ptr<TESFile>) -> u16 {
    e.get(this.at(TESFile::m_currentform), RecordHeader::sFormVersion)
}

// Typed from 00403590
/// The `MagicItem` slot 0x30 (`CompareMagicItemData`, Xbox PDB; `this` the subobject, `RET 4`):
/// true when `other` does not cast from `MagicItem` to `AlchemyItem` or when its data block (its
/// subobject's slot 0x28) differs from this one's (`memcmp` of 0x14 bytes); false when they are
/// equal.
pub fn compare_data(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_to(e, other, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
    if cast == 0 {
        return true;
    }
    let theirs = e.vcall(cast.wrapping_add(MAGIC_ITEM), SLOT_DATA, &[]).u32();
    let ours = this.wrapping_add(DATA_IN_MAGIC_ITEM);
    let difference = typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, ours, theirs, DATA_SIZE)
    );
    difference != 0
}

// Typed from 00403600
/// The `MagicItem` slot 0x34 (`CopyMagicItemData`, Xbox PDB; `this` the subobject, `RET 4`): when
/// `other` casts from `MagicItem` to `AlchemyItem`, its data block (its subobject's slot 0x28,
/// asked first) copied over this one's (this subobject's slot 0x28), 0x14 bytes.
pub fn copy_data(e: &mut Engine, this: u32, other: u32) {
    let cast = cast_to(e, other, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
    if cast == 0 {
        return;
    }
    let source = e.vcall(cast.wrapping_add(MAGIC_ITEM), SLOT_DATA, &[]).u32();
    let destination = e.vcall(this, SLOT_DATA, &[]).u32();
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(destination), Ptr::new(source), DATA_SIZE)
    );
}

// Typed from 00403660
/// The `EffectItemList` slot 8 (`GetCost`, Xbox PDB; `this` the list at +0x3c, `RET 4`, the
/// argument never read): with the data's flag 1 (`004029d0`) the cost override ([`cost_override`])
/// as `FILD` loads it, else the list's own cost (`004063e0`, asked for actor 0). In `ST0`.
pub fn cost(e: &mut Engine, this: u32, _actor: u32) -> f64 {
    let object = Ptr::<AlchemyItem>::new(this.wrapping_sub(EFFECT_LIST));
    if e.call(HAS_FLAG, &args![object, 1u32]).bool() {
        f64::from(typed_call!(FAMILY, 0x0040_36b0, cost_override(e, object)))
    } else {
        f64::from(typed_call!(
            FAMILY,
            0x0040_63e0,
            effect_item_list::cost(e, Ptr::new(this), 0)
        ))
    }
}

// Typed from 004036b0
/// The word at +0xb8 (`AlchemyItem`'s cost override, Xbox PDB). The exe folds every class's getter
/// of its word at +0xb8 into this body.
pub fn cost_override(e: &mut Engine, this: Ptr<AlchemyItem>) -> i32 {
    e.get(this, AlchemyItem::iCostOverride)
}

// Typed from 004036d0
/// `AlchemyItem::IsWater` (Xbox PDB): whether the form list with editor id `"WaterLIST"` holds the
/// item; false without that list. The list's items are at its +0x18 (`00500940`), asked with the
/// address of a stack word holding `this` (`005f65d0`).
pub fn is_water(e: &mut Engine, this: Ptr<AlchemyItem>) -> bool {
    let list = e.call(FORM_BY_EDITOR_ID, &args![WATER_LIST]).u32();
    if list == 0 {
        return false;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), this.addr());
        let items = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, Ptr::new(list))
        );
        e.call(LIST_CONTAINS, &args![items, local]).bool()
    })
}

/// The destructor [`scalar_delete`] runs (`thiscall`) and the bit of its flags that frees.
const DESTRUCT: u32 = 0x0040_2d50;
const DELETE_FLAG: u32 = 1;

// Typed from 00402b10
/// The scalar deleting destructor before `AlchemyItem`'s constructor (`thiscall`, `RET 4`): the
/// destructor `00402d50`, then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCT, &args![this]);
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this.addr()))
        );
    }
    this
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_2b10, scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x0040_2b40, new(u32) -> u32),
        entry!(0x0040_2f10, save_components(u32)),
        entry!(0x0040_2f90, save_data(u32)),
        entry!(0x0040_30b0, addiction_item(Ptr<AlchemyItem>) -> u32),
        entry!(0x0040_30d0, set_consumption_sound(Ptr<AlchemyItem>, u32)),
        entry!(0x0040_30f0, init_item(Ptr<AlchemyItem>)),
        entry!(0x0040_3280, load_chunk(u32, Ptr<TESFile>, u32)),
        entry!(0x0040_3570, form_version(Ptr<TESFile>) -> u16),
        entry!(0x0040_3590, compare_data(u32, u32) -> bool),
        entry!(0x0040_3600, copy_data(u32, u32)),
        entry!(0x0040_3660, cost(u32, u32) -> f64),
        entry!(0x0040_36b0, cost_override(Ptr<AlchemyItem>) -> i32),
        entry!(0x0040_36d0, is_water(Ptr<AlchemyItem>) -> bool),
    ]
}
