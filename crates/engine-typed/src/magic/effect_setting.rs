//! `EffectSetting` (Xbox PDB), the base effect form, native (the Xbox PDB unit
//! `fallout shared/magic/effectsetting`, translated in `effectsetting.rs`): its plugin record's save
//! and load with the `DATA` record's byte swap, the form ids turned into pointers after loading
//! (`InitItem`), the comparison of two effects, its flags, counter effects and full name, the
//! effect's and its associated item's load counters, the archetype's name, and the helpers the
//! compiler placed in this unit: the 16-bit byte swap, `BSStringT<char>::StrCmp` and the absolute
//! value of a float through the C runtime's `fabs`.
//!
//! Floats: `Load` stores the constant 1.0 as the speed; the comparison takes two getters' results in
//! `ST0`, one through a double on the stack, and compares them ordered and equal (exact on every
//! thread); the counters' absolute value goes from the integer through a float, exact up to 2^24 and
//! rounded to nearest past it as `FSTP dword` rounds; the float absolute value widens exactly and
//! stores `fabs`'s result back as a float ([`x87_store32`]).

use super::{effect_item_list, FAMILY};
use crate::scene;
use crate::{animation, crt, forms, game_update, image, multibound, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `EffectSetting` (Xbox PDB), 0xc0 bytes on the Xbox; `TESForm` is 0x10 bytes smaller on PC, so
    /// every field sits 0x10 lower.
    pub struct EffectSetting / EffectSettingImage: 0xb0 {
        /// The vtable.
        0x00 vtable: u32,
        /// `TESForm` and the base components (`TESModel` +0x18, `TESDescription` +0x30,
        /// `TESFullName` +0x38, `TESIcon` +0x44).
        0x04 form: [u8; 0x54],
        /// `data.iFlags` (Xbox PDB): `EffectSettingData`, the `DATA` record, starts here.
        0x58 iFlags: u32,
        0x5c data_5c: [u8; 4],
        /// `data.pAssociatedItem` (Xbox PDB): a `TESForm*`, or its form id between loading and
        /// `InitItem`.
        0x60 pAssociatedItem: u32,
        0x64 data_64: [u8; 8],
        /// `data.iNumCounterEffects` (Xbox PDB).
        0x6c iNumCounterEffects: i16,
        0x6e data_6e: [u8; 2],
        /// `data.pLight` (Xbox PDB): `TESObjectLIGH*`, or a form id.
        0x70 pLight: u32,
        /// `data.fSpeed` (Xbox PDB).
        0x74 fSpeed: f32,
        /// `data.pEffectShader` (Xbox PDB): `TESEffectShader*`, or a form id.
        0x78 pEffectShader: u32,
        /// `data.pEnchantEffect` (Xbox PDB): `TESEffectShader*`, or a form id.
        0x7c pEnchantEffect: u32,
        /// `data.pCastSound` (Xbox PDB): `TESSound*`, or a form id.
        0x80 pCastSound: u32,
        /// `data.pBoltSound` (Xbox PDB).
        0x84 pBoltSound: u32,
        /// `data.pHitSound` (Xbox PDB).
        0x88 pHitSound: u32,
        /// `data.pAreaSound` (Xbox PDB).
        0x8c pAreaSound: u32,
        0x90 data_90: [u8; 0x10],
        /// `counterEffects` (Xbox PDB): a `BSSimpleList<EffectSetting*>`, its first node inline.
        0xa0 counterEffects: [u8; 8],
        /// `iEffectLoadedCount` (Xbox PDB).
        0xa8 iEffectLoadedCount: i32,
        /// `iAssociatedItemLoadedCount` (Xbox PDB).
        0xac iAssociatedItemLoadedCount: i32,
    }
}

/// `EffectSetting::data` (+0x58, 0x48 bytes) and `counterEffects` (+0xa0).
const DATA: u32 = 0x58;
const DATA_SIZE: u32 = 0x48;
const COUNTER_EFFECTS: u32 = 0xa0;
/// The base components: `TESModel` +0x18, `TESDescription` +0x30, `TESFullName` +0x38, `TESIcon`
/// +0x44.
const MODEL: u32 = 0x18;
const DESCRIPTION: u32 = 0x30;
const FULL_NAME: u32 = 0x38;
const ICON: u32 = 0x44;

/// Record and chunk signatures (little-endian four-character codes).
const SIG_DATA: u32 = 0x4154_4144;
const SIG_ESCE: u32 = 0x4543_5345;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_DESC: u32 = 0x4353_4544;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_ICON: u32 = 0x4e4f_4349;
const SIG_MODL: u32 = 0x4c44_4f4d;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_MODT: u32 = 0x5444_4f4d;

/// The form type `Load` reads (`0x10`, an effect setting).
const FORM_TYPE: u32 = 0x10;
/// The `DATA` flag `Load` clears after the read.
const FLAG_CLEARED_ON_LOAD: u32 = 0x0020_0000;
/// The `data.iFlags` bits that drop the associated item (`0058cba0`'s mask).
const FLAGS_WITHOUT_ITEM: u32 = 0x0018_0000;
/// The effect flags of [`flag_pair`].
const FLAG_PAIR_HIGH: u32 = 0x0200_0000;
const FLAG_PAIR_LOW: u32 = 0x0400_0000;

/// Component savers and loaders (`TESFullName`, `TESDescription`, `TESTexture`, `TESModel`).
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const DESCRIPTION_SAVE: u32 = 0x0048_2cb0;
const TEXTURE_SAVE: u32 = 0x0048_e370;
const MODEL_SAVE: u32 = 0x0048_91d0;
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const DESCRIPTION_LOAD: u32 = 0x0048_2d50;
const TEXTURE_LOAD: u32 = 0x0048_e3d0;
const MODEL_LOAD: u32 = 0x0048_92d0;
/// `TESFile`: the form's type (`GetTESForm`), the chunk's signature (`GetTESChunk`), four bytes of
/// chunk data (`GetChunkData`), sized chunk data (`GetChunkData_ov3`), the next chunk (bool), the
/// chunk's size and whether the file needs an endian swap.
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GET_CHUNK_DATA: u32 = 0x0047_27f0;
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// Whether saving needs an endian swap (no argument).
const SAVE_NEEDS_SWAP: u32 = 0x0040_1500;
/// The 32-bit swap in place, `cdecl(pointer, bool)`.
const SWAP_U32: u32 = 0x0040_1080;
/// The 16-bit swap of a value, `cdecl(value)`, the result in `AX`.
const SWAP_U16_VALUE: u32 = 0x00ec_3bda;
/// `__RTDynamicCast(object, vfdelta, source, target, isReference)` and the type descriptors of
/// `TESForm`, `EffectSetting`, `TESObjectLIGH`, `TESSound` and `TESEffectShader`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_EFFECT_SETTING: u32 = 0x0118_37c4;
const RTTI_LIGHT: u32 = 0x0118_3938;
const RTTI_SOUND: u32 = 0x0118_32fc;
const RTTI_EFFECT_SHADER: u32 = 0x0118_3918;
/// The formatted warning (`cdecl`, variadic; an extender may replace it).
const WARNING: u32 = 0x005b_5e40;
/// `BSSimpleList`: adding an item (by its address) and counting the items.
pub(super) const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_COUNT: u32 = 0x005a_e380;
/// `InitItem`'s first test (`thiscall`, bool: true skips it all).
const INIT_ITEM_SKIPPED: u32 = 0x0040_13e0;
/// Whether any bit of `mask` is set in `data.iFlags` (+0x58): `0058cba0(effect, mask)`.
pub(super) const TEST_DATA_FLAGS: u32 = 0x0058_cba0;
/// The full name copied into a string (`004046b0(form, out)`), the string's destructor, the string
/// setter, and the two comparisons `StrCmp` picks from (`cdecl(text, other)`).
const GET_FULL_NAME_COPY: u32 = 0x0040_46b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const SET_STRING: u32 = 0x0048_9100;
const COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const COMPARE_CASE_SENSITIVE: u32 = 0x0040_8b20;
/// The effect flag test `00403e60(effect, mask)` and the archetype getter.
const TEST_EFFECT_FLAGS: u32 = 0x0040_3e60;
const GET_ARCHETYPE: u32 = 0x0081_0fd0;
/// The archetypes' 16-byte entries, the name the first word of each.
const ARCHETYPE_NAMES: u32 = 0x0118_3320;
/// Warning formats: an unknown counter effect, the queue of a loaded item, and the references
/// `InitItem` cannot find.
const MSG_COUNTER_EFFECT: u32 = 0x0101_2970;
const MSG_QUEUED_LOADED: u32 = 0x0101_2c18;
const MSG_ASSOCIATED_ITEM: u32 = 0x0101_2bc8;
const MSG_LIGHT: u32 = 0x0101_2b88;
const MSG_CAST_SOUND: u32 = 0x0101_2b40;
const MSG_BOLT_SOUND: u32 = 0x0101_2af8;
const MSG_HIT_SOUND: u32 = 0x0101_2ab0;
const MSG_AREA_SOUND: u32 = 0x0101_2a68;
const MSG_EFFECT_SHADER: u32 = 0x0101_2a20;
const MSG_ENCHANT_SHADER: u32 = 0x0101_29d0;
/// The getters and setters of the references (`thiscall` on the effect); the hit sound's getter
/// (`004fd3e0`) is the multibound family's.
const GET_LIGHT: u32 = 0x004f_d380;
const SET_LIGHT: u32 = 0x0057_bd60;
const GET_CAST_SOUND: u32 = 0x004f_b070;
const SET_CAST_SOUND: u32 = 0x008a_c890;
const GET_BOLT_SOUND: u32 = 0x004f_d3c0;
const SET_BOLT_SOUND: u32 = 0x004f_b090;
const GET_HIT_SOUND: u32 = 0x004f_d3e0;
const SET_HIT_SOUND: u32 = 0x0085_7230;
const GET_AREA_SOUND: u32 = 0x008c_e390;
const SET_AREA_SOUND: u32 = 0x008c_c6d0;
const GET_EFFECT_SHADER: u32 = 0x0040_7820;
const SET_EFFECT_SHADER: u32 = 0x0044_2a80;
const GET_ENCHANT_SHADER: u32 = 0x0040_7840;
const SET_ENCHANT_SHADER: u32 = 0x004f_ebd0;
/// The comparison's other getters (`thiscall`, folded code of other classes): the words at +0x58
/// (the flags, `006286d0`), +0x9c (the actor value, `00586150`) and +0x60 (the associated item,
/// `005f5f80`), and the floats at +0x5c (the base cost, `00639b20`) and +0x74 (the speed,
/// `009b0bd0`) in `ST0`.
const GET_FLAGS: u32 = 0x0062_86d0;
const GET_BASE_COST: u32 = 0x0063_9b20;
const GET_ACTOR_VALUE: u32 = 0x0058_6150;
const GET_ASSOCIATED_ITEM: u32 = 0x005f_5f80;
const GET_SPEED: u32 = 0x009b_0bd0;
/// Virtual slots: the editor id setter, the object bounds' load and the name.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_NAME: u32 = 0x130;

/// `this + offset`, or null for a null `this` (the code's base-class conversion).
fn component(this: Ptr<EffectSetting>, offset: u32) -> Ptr {
    if this.is_null() {
        Ptr::NULL
    } else {
        this.byte_add(offset)
    }
}

/// The form id of `form` (`0084e3a0`).
pub(super) fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// The address of a list node's item (`006815c0`).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

/// A list node's next node (`00726070`).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The form `id` names (`004839c0`).
pub(super) fn form_by_id(e: &mut Engine, id: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    )
}

/// The form id at `id_at` made the loading file's (`00485d50`).
fn add_compile_index(e: &mut Engine, id_at: u32, file: u32) {
    typed_call!(
        forms::FAMILY,
        0x0048_5d50,
        forms::tesform::add_compile_index(e, id_at, file)
    );
}

/// The effect's file (`00484e60` with -1).
fn effect_file(e: &mut Engine, this: Ptr<EffectSetting>) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0048_4e60,
        forms::tesform::get_file(e, this.addr(), -1)
    )
}

/// `form` cast from `TESForm` to `target` (`__RTDynamicCast`).
fn cast_form(e: &mut Engine, form: u32, target: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, RTTI_TES_FORM, target, 0u32],
    )
    .u32()
}

/// A reference's getter; the hit sound's is the multibound family's (`004fd3e0`).
fn reference(e: &mut Engine, getter: u32, this: Ptr<EffectSetting>) -> u32 {
    if getter == GET_HIT_SOUND {
        typed_call!(
            multibound::FAMILY,
            0x004f_d3e0,
            multibound::getters::world_space(e, this.cast())
        )
    } else {
        e.call(getter, &args![this]).u32()
    }
}

/// The swap of the `DATA` record when saving needs one (`00401500`).
fn swap_data_for_save(e: &mut Engine, data: Ptr) {
    if e.call(SAVE_NEEDS_SWAP, &[]).bool() {
        typed_call!(FAMILY, 0x0040_78c0, swap_data(e, data));
    }
}

// Typed from 00407300
/// `EffectSetting::Save` (`thiscall(effect)`): the record started (`004855a0`), the full name,
/// description, icon and model components saved, then the eight form pointers (cast, bolt, hit and
/// area sounds, effect and enchant shaders, light, associated item) replaced by their form ids (0 for
/// null), the `DATA` chunk written (swapped before and after when saving needs it, `00401500` asked
/// each time), the pointers put back, one `ESCE` chunk per counter effect up to the first null item,
/// and the record closed (`00485680`).
pub fn save(e: &mut Engine, this: Ptr<EffectSetting>) {
    typed_call!(
        forms::FAMILY,
        0x0048_55a0,
        forms::tesform::start_form(e, this.addr())
    );
    e.call(FULL_NAME_SAVE, &args![this.byte_add(FULL_NAME)]);
    e.call(DESCRIPTION_SAVE, &args![this.byte_add(DESCRIPTION)]);
    e.call(TEXTURE_SAVE, &args![this.byte_add(ICON), SIG_ICON]);
    e.call(MODEL_SAVE, &args![this.byte_add(MODEL), SIG_MODL, SIG_MODT]);
    let fields = [
        EffectSetting::pCastSound,
        EffectSetting::pBoltSound,
        EffectSetting::pHitSound,
        EffectSetting::pAreaSound,
        EffectSetting::pEffectShader,
        EffectSetting::pEnchantEffect,
        EffectSetting::pLight,
        EffectSetting::pAssociatedItem,
    ];
    let mut saved = [0u32; 8];
    for (slot, field) in saved.iter_mut().zip(fields) {
        *slot = e.get(this, field);
        let id = if *slot == 0 { 0 } else { form_id(e, *slot) };
        e.set(this, field, id);
    }
    let data = this.byte_add(DATA);
    swap_data_for_save(e, data);
    typed_call!(
        forms::FAMILY,
        0x0048_5990,
        forms::tesform::add_chunk_data(e, SIG_DATA, data.addr(), DATA_SIZE)
    );
    swap_data_for_save(e, data);
    for (value, field) in saved.into_iter().zip(fields) {
        e.set(this, field, value);
    }
    let mut node = this.addr().wrapping_add(COUNTER_EFFECTS);
    while node != 0 {
        let at = node_item(e, node);
        let item = e.mem.u32(at);
        if item == 0 {
            break;
        }
        let id = form_id(e, item);
        typed_call!(
            forms::FAMILY,
            0x0048_5910,
            forms::tesform::add_chunk_word(e, SIG_ESCE, id)
        );
        node = node_next(e, node);
    }
    typed_call!(
        forms::FAMILY,
        0x0048_5680,
        forms::tesform::close_form(e, this.addr())
    );
}

/// The 32-bit swap of the word at `at` (`00401080` with false).
fn swap_word(e: &mut Engine, at: Ptr) {
    e.call(SWAP_U32, &args![at, false]);
}

// Typed from 004078c0
/// `EffectSetting::EffectSettingData::Endian` (`thiscall(data)`): every field's bytes swapped in
/// place in the code's order: the words at +0x00, +0x04, +0x44, +0x08, +0x0c and +0x10, the 16-bit
/// counter count at +0x14 ([`swap_half`]), then the words from +0x18 to +0x40.
pub fn swap_data(e: &mut Engine, this: Ptr) {
    for offset in [0x00u32, 0x04, 0x44, 0x08, 0x0c, 0x10] {
        swap_word(e, this.byte_add(offset));
    }
    typed_call!(FAMILY, 0x0040_7a90, swap_half(e, this.byte_add(0x14), 0));
    for offset in (0x18u32..=0x40).step_by(4) {
        swap_word(e, this.byte_add(offset));
    }
}

// Typed from 00407a90
/// The 16-bit byte swap in place (`cdecl(pointer, flag)`): the value through `00ec3bda`, its `AX`
/// stored back. The second word (a `bool`) is not read.
pub fn swap_half(e: &mut Engine, value: Ptr, _unused: u32) {
    let old = e.mem.u16(value.addr());
    let swapped = e.call(SWAP_U16_VALUE, &args![u32::from(old)]).u16();
    e.mem.set_u16(value.addr(), swapped);
}

/// `Load`'s `ESCE` case: the form id and the cast result are locals the code passes by address.
fn load_counter_effect(e: &mut Engine, this: Ptr<EffectSetting>, file: Ptr) {
    e.with_stack(8, |e, locals| {
        let id_at = locals;
        let effect_at = locals.byte_add(4);
        e.call(GET_CHUNK_DATA, &args![file, id_at]);
        if e.call(FILE_NEEDS_SWAP, &args![file]).bool() {
            swap_word(e, id_at);
        }
        add_compile_index(e, id_at.addr(), file.addr());
        let id = e.mem.u32(id_at.addr());
        let form = form_by_id(e, id);
        let effect = cast_form(e, form, RTTI_EFFECT_SETTING);
        e.mem.set_u32(effect_at.addr(), effect);
        if effect == 0 {
            let name = e.vcall(this.addr(), SLOT_NAME, &[]).u32();
            let id = e.mem.u32(id_at.addr());
            e.call(WARNING, &args![MSG_COUNTER_EFFECT, id, name]);
            return;
        }
        let list = this.byte_add(COUNTER_EFFECTS);
        e.call(LIST_ADD, &args![list, effect_at]);
        let count = e.call(LIST_COUNT, &args![list]).u16();
        e.set(
            this,
            EffectSetting::iNumCounterEffects,
            i16::from_ne_bytes(count.to_ne_bytes()),
        );
    });
}

// Typed from 00407ac0
/// `EffectSetting::Load` (`thiscall(effect, file)`): false unless the file's form is of type 0x10;
/// otherwise the form header (`00485110`) and every chunk until `004726f0` says there is none left:
/// `ESCE` a counter effect (its form id read, swapped if the file needs it, made the file's, looked up
/// and cast to an `EffectSetting`: added and counted into `iNumCounterEffects`, or the warning with
/// the id and the effect's name), `EDID` the editor id (read into a stack buffer of the chunk's size,
/// up to 0x200 bytes, then slot 0x134), `DATA` (cleared, the speed 1.0, read, swapped if the file
/// needs it, flag 0x200000 cleared), `DESC`, `OBND` (slot 0xe0), `ICON`, `MODL` or `MODT`, and
/// `FULL` (the components' loaders, each given the component or null). True.
pub fn load(e: &mut Engine, this: Ptr<EffectSetting>, file: Ptr) -> bool {
    if e.call(GET_TES_FORM, &args![file]).u32() != FORM_TYPE {
        return false;
    }
    typed_call!(
        forms::FAMILY,
        0x0048_5110,
        forms::tesform::load_form(e, this.addr(), file.addr())
    );
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            SIG_ESCE => load_counter_effect(e, this, file),
            SIG_EDID => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size, |e, buffer| {
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, buffer, 0x200u32]);
                    e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![buffer]);
                });
            }
            SIG_DATA => {
                let data = this.byte_add(DATA);
                typed_call!(
                    crt::FAMILY,
                    0x0040_3d30,
                    crt::mem::memset_wrapper(e, data, 0, DATA_SIZE)
                );
                e.set(this, EffectSetting::fSpeed, 1.0);
                e.call(GET_CHUNK_DATA_SIZED, &args![file, data, DATA_SIZE]);
                if e.call(FILE_NEEDS_SWAP, &args![file]).bool() {
                    typed_call!(FAMILY, 0x0040_78c0, swap_data(e, data));
                }
                typed_call!(
                    FAMILY,
                    0x0040_7e00,
                    set_flags(e, this, FLAG_CLEARED_ON_LOAD, false)
                );
            }
            SIG_DESC => {
                e.call(DESCRIPTION_LOAD, &args![component(this, DESCRIPTION), file]);
            }
            SIG_OBND => {
                e.vcall(this.addr(), SLOT_LOAD_BOUNDS, &args![file]);
            }
            SIG_ICON => {
                e.call(TEXTURE_LOAD, &args![component(this, ICON), file]);
            }
            SIG_MODL | SIG_MODT => {
                e.call(MODEL_LOAD, &args![component(this, MODEL), file]);
            }
            SIG_FULL => {
                e.call(FULL_NAME_LOAD, &args![component(this, FULL_NAME), file]);
            }
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 00407e00
/// Sets (`set`) or clears the bits `mask` of `data.iFlags` (`thiscall(effect, mask, set)`).
pub fn set_flags(e: &mut Engine, this: Ptr<EffectSetting>, mask: u32, set: bool) {
    let flags = e.get(this, EffectSetting::iFlags);
    let flags = if set { flags | mask } else { !mask & flags };
    e.set(this, EffectSetting::iFlags, flags);
}

/// The warning `InitItem` gives for a reference it cannot find: the form id it looked for, the
/// effect's name (slot 0x130) and the effect's form id, the last asked first.
fn warn_missing(e: &mut Engine, this: Ptr<EffectSetting>, message: u32, id_at: Ptr) {
    let own_id = form_id(e, this.addr());
    let name = e.vcall(this.addr(), SLOT_NAME, &[]).u32();
    let id = e.mem.u32(id_at.addr());
    e.call(WARNING, &args![message, id, name, own_id]);
}

/// One reference `InitItem` resolves: a nonzero form id from the getter made the effect's file's,
/// looked up, cast to `target` and given to the setter; the warning when the getter then answers
/// null.
fn resolve_reference(
    e: &mut Engine,
    this: Ptr<EffectSetting>,
    getter: u32,
    setter: u32,
    target: u32,
    message: u32,
) {
    let id = reference(e, getter, this);
    if id == 0 {
        return;
    }
    e.with_stack(4, |e, id_at| {
        e.mem.set_u32(id_at.addr(), id);
        let file = effect_file(e, this);
        add_compile_index(e, id_at.addr(), file);
        let id = e.mem.u32(id_at.addr());
        let form = form_by_id(e, id);
        let cast = cast_form(e, form, target);
        e.call(setter, &args![this, cast]);
        if reference(e, getter, this) == 0 {
            warn_missing(e, this, message, id_at);
        }
    });
}

// Typed from 00407e50
/// `EffectSetting::InitItem` (`thiscall(effect)`): nothing when `004013e0` says so; otherwise the
/// associated item is cleared unless `004064b0` holds and the data flags 0x180000 (`data.iFlags`) are clear, else
/// a nonzero form id is made the effect's file's and looked up (no cast; the warning when there is
/// none); then the light, the cast, bolt, hit and area sounds and the effect and enchant shaders
/// (each looked up, cast and set, with its warning); then `00484ab0(effect, true)`.
pub fn init_item(e: &mut Engine, this: Ptr<EffectSetting>) {
    if e.call(INIT_ITEM_SKIPPED, &args![this]).bool() {
        return;
    }
    if !typed_call!(
        FAMILY,
        0x0040_64b0,
        effect_item_list::archetype_flagged(e, this.cast())
    ) || e
        .call(TEST_DATA_FLAGS, &args![this, FLAGS_WITHOUT_ITEM])
        .bool()
    {
        e.set(this, EffectSetting::pAssociatedItem, 0);
    } else {
        let id = e.get(this, EffectSetting::pAssociatedItem);
        if id != 0 {
            e.with_stack(4, |e, id_at| {
                e.mem.set_u32(id_at.addr(), id);
                let file = effect_file(e, this);
                add_compile_index(e, id_at.addr(), file);
                let id = e.mem.u32(id_at.addr());
                let form = form_by_id(e, id);
                e.set(this, EffectSetting::pAssociatedItem, form);
                if e.get(this, EffectSetting::pAssociatedItem) == 0 {
                    warn_missing(e, this, MSG_ASSOCIATED_ITEM, id_at);
                }
            });
        }
    }
    for (getter, setter, target, message) in [
        (GET_LIGHT, SET_LIGHT, RTTI_LIGHT, MSG_LIGHT),
        (GET_CAST_SOUND, SET_CAST_SOUND, RTTI_SOUND, MSG_CAST_SOUND),
        (GET_BOLT_SOUND, SET_BOLT_SOUND, RTTI_SOUND, MSG_BOLT_SOUND),
        (GET_HIT_SOUND, SET_HIT_SOUND, RTTI_SOUND, MSG_HIT_SOUND),
        (GET_AREA_SOUND, SET_AREA_SOUND, RTTI_SOUND, MSG_AREA_SOUND),
        (
            GET_EFFECT_SHADER,
            SET_EFFECT_SHADER,
            RTTI_EFFECT_SHADER,
            MSG_EFFECT_SHADER,
        ),
        (
            GET_ENCHANT_SHADER,
            SET_ENCHANT_SHADER,
            RTTI_EFFECT_SHADER,
            MSG_ENCHANT_SHADER,
        ),
    ] {
        resolve_reference(e, this, getter, setter, target, message);
    }
    typed_call!(
        forms::FAMILY,
        0x0048_4ab0,
        forms::tesform::set_flag_8(e, this.addr(), true)
    );
}

/// One of the comparison's getters.
#[derive(Clone, Copy)]
enum Getter {
    /// A word, by address.
    Word(u32),
    /// A float in `ST0`, by address.
    Float(u32),
    /// The word at +0x64 (`0070ec90`, the multibound family's).
    Word64,
    /// The word at +0x68 (`008d8520`, a leaf).
    Word68,
    /// The hit sound (`004fd3e0`).
    HitSound,
    /// The counter effects' count ([`counter_effect_count`]).
    Counters,
}

/// The comparison's getters, in the code's order.
const GETTERS: [Getter; 16] = [
    Getter::Word(GET_FLAGS),
    Getter::Float(GET_BASE_COST),
    Getter::Word(GET_ACTOR_VALUE),
    Getter::Word(GET_ASSOCIATED_ITEM),
    Getter::Word64,
    Getter::Word68,
    Getter::Word(GET_LIGHT),
    Getter::Word(GET_EFFECT_SHADER),
    Getter::Word(GET_ENCHANT_SHADER),
    Getter::Float(GET_SPEED),
    Getter::Word(GET_CAST_SOUND),
    Getter::Word(GET_BOLT_SOUND),
    Getter::HitSound,
    Getter::Word(GET_AREA_SOUND),
    Getter::Counters,
    Getter::Word(GET_ARCHETYPE),
];

/// A word getter's answer for `effect`.
fn word_of(e: &mut Engine, getter: Getter, effect: Ptr<EffectSetting>) -> u32 {
    match getter {
        Getter::Word(addr) => e.call(addr, &args![effect]).u32(),
        Getter::Word64 => typed_call!(
            multibound::FAMILY,
            0x0070_ec90,
            multibound::getters::word_at_64(e, effect.cast())
        ),
        Getter::Word68 => typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, effect)),
        Getter::HitSound => reference(e, GET_HIT_SOUND, effect),
        Getter::Counters => {
            let count = typed_call!(FAMILY, 0x0040_8550, counter_effect_count(e, effect));
            u32::from_ne_bytes(count.to_ne_bytes())
        }
        Getter::Float(_) => unreachable!("a float getter is no word"),
    }
}

// Typed from 004082f0
/// Whether `other` differs from this effect (`thiscall(effect, other)`): true unless it casts to an
/// `EffectSetting`, its components compare equal (`00485270` false, given `other` as it is) and the
/// sixteen getters answer the same for both (two of them floats in `ST0`, equal only when ordered
/// and equal, so a NaN differs), and then its counter effects match this one's item for item until
/// either list ends.
pub fn differs(e: &mut Engine, this: Ptr<EffectSetting>, other: Ptr) -> bool {
    let effect: Ptr<EffectSetting> = Ptr::new(cast_form(e, other.addr(), RTTI_EFFECT_SETTING));
    if effect.is_null() {
        return true;
    }
    let components_differ = typed_call!(
        forms::FAMILY,
        0x0048_5270,
        forms::tesform::compare_all_components(e, this.addr(), other.addr())
    );
    if components_differ != 0 {
        return true;
    }
    for getter in GETTERS {
        let same = match getter {
            Getter::Float(addr) => {
                let mine = e.call(addr, &args![this]).f64();
                let theirs = e.call(addr, &args![effect]).f64();
                mine == theirs
            }
            _ => {
                let mine = word_of(e, getter, this);
                mine == word_of(e, getter, effect)
            }
        };
        if !same {
            return true;
        }
    }
    let mut mine = this.addr().wrapping_add(COUNTER_EFFECTS);
    let mut theirs = effect.addr().wrapping_add(COUNTER_EFFECTS);
    while mine != 0 && theirs != 0 {
        let at = node_item(e, mine);
        let my_item = e.mem.u32(at);
        let at = node_item(e, theirs);
        let their_item = e.mem.u32(at);
        if my_item != their_item {
            return true;
        }
        mine = node_next(e, mine);
        theirs = node_next(e, theirs);
    }
    false
}

// Typed from 00408550
/// `data.iNumCounterEffects` sign-extended (`thiscall(effect)`).
pub fn counter_effect_count(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    i32::from(e.get(this, EffectSetting::iNumCounterEffects))
}

// Typed from 00408570
/// Sets the full name (`thiscall(effect, name)`): a copy of the current one into a stack string
/// (`004046b0`), `StrCmp` of it against `name` with the flag set ([`str_cmp`]), the copy destroyed
/// (`004037d0`), and when they differ the name set on the `TESFullName` component (`00489100`).
pub fn set_full_name(e: &mut Engine, this: Ptr<EffectSetting>, name: Ptr) {
    let differs = e.with_stack(8, |e, copy| {
        let returned = Ptr::new(e.call(GET_FULL_NAME_COPY, &args![this, copy]).u32());
        let result = typed_call!(FAMILY, 0x0040_8a80, str_cmp(e, returned, name, true));
        e.call(STRING_DESTROY, &args![copy]);
        result
    });
    if differs != 0 {
        e.call(SET_STRING, &args![this.byte_add(FULL_NAME), name]);
    }
}

// Typed from 00408600
/// Replaces the counter effects (`thiscall(effect, node)`): the list emptied (`00470470`), the count
/// zeroed, then each item of the list from `node` on, up to the first null one, added (by the address
/// of a stack copy) and counted (a 16-bit increment).
pub fn set_counter_effects(e: &mut Engine, this: Ptr<EffectSetting>, node: Ptr) {
    let list = this.byte_add(COUNTER_EFFECTS);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, list)
    );
    e.set(this, EffectSetting::iNumCounterEffects, 0);
    let mut node = node.addr();
    while node != 0 {
        let at = node_item(e, node);
        let item = e.mem.u32(at);
        if item == 0 {
            break;
        }
        e.with_stack(4, |e, item_at| {
            e.mem.set_u32(item_at.addr(), item);
            e.call(LIST_ADD, &args![list, item_at]);
        });
        let count = e.get(this, EffectSetting::iNumCounterEffects);
        e.set(
            this,
            EffectSetting::iNumCounterEffects,
            count.wrapping_add(1),
        );
        node = node_next(e, node);
    }
}

// Typed from 00408680
/// Whether every bit of `mask` is set in `data.iFlags` (`thiscall(effect, mask)`).
pub fn has_flags(e: &mut Engine, this: Ptr<EffectSetting>, mask: u32) -> bool {
    e.get(this, EffectSetting::iFlags) & mask == mask
}

// Typed from 004086a0
/// 2 when the effect flag 0x2000000 is set, plus 1 when 0x4000000 is (`thiscall(effect)`, both asked
/// of `00403e60`, in that order).
pub fn flag_pair(e: &mut Engine, this: Ptr<EffectSetting>) -> u32 {
    let high = e
        .call(TEST_EFFECT_FLAGS, &args![this, FLAG_PAIR_HIGH])
        .bool();
    let low = e
        .call(TEST_EFFECT_FLAGS, &args![this, FLAG_PAIR_LOW])
        .bool();
    u32::from(low) + if high { 2 } else { 0 }
}

/// The count one further from zero (down when negative), stored and answered.
fn count_away_from_zero(
    e: &mut Engine,
    this: Ptr<EffectSetting>,
    field: engine_core::ptr::Field<EffectSetting, i32>,
) -> i32 {
    let count = e.get(this, field);
    let count = if count < 0 {
        count.wrapping_sub(1)
    } else {
        count.wrapping_add(1)
    };
    e.set(this, field, count);
    e.get(this, field)
}

/// The count one nearer zero (none for zero), stored and answered.
fn count_toward_zero(
    e: &mut Engine,
    this: Ptr<EffectSetting>,
    field: engine_core::ptr::Field<EffectSetting, i32>,
) -> i32 {
    let count = e.get(this, field);
    if count < 0 {
        e.set(this, field, count.wrapping_add(1));
    } else if count > 0 {
        e.set(this, field, count.wrapping_sub(1));
    }
    e.get(this, field)
}

/// The count queued (one down) unless it is loaded (above zero: the warning instead), answered.
fn count_queue(
    e: &mut Engine,
    this: Ptr<EffectSetting>,
    field: engine_core::ptr::Field<EffectSetting, i32>,
) -> i32 {
    let count = e.get(this, field);
    if count > 0 {
        e.call(WARNING, &args![MSG_QUEUED_LOADED]);
    } else {
        e.set(this, field, count.wrapping_sub(1));
    }
    e.get(this, field)
}

/// The count made its absolute value: `FILD`, `FSTP dword` (rounded to a float), the float's
/// absolute value (`00408820`, the animation family's), truncated by `_ftol2_sse` (the crt family's);
/// stored and answered.
fn count_abs(
    e: &mut Engine,
    this: Ptr<EffectSetting>,
    field: engine_core::ptr::Field<EffectSetting, i32>,
) -> i32 {
    let count = e.get(this, field);
    let float = f32::from_bits(x87_store32(f64::from(count)));
    let value = typed_call!(
        animation::FAMILY,
        0x0040_8820,
        animation::bone::abs_of(e, float)
    );
    let whole = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, x87_load32(value.to_bits()))
    );
    let whole = crt::low_word(whole);
    e.set(this, field, i32::from_ne_bytes(whole.to_ne_bytes()));
    e.get(this, field)
}

// Typed from 004086e0
/// Moves `iAssociatedItemLoadedCount` one away from zero (a queued, negative count down, any other
/// up) and answers it (`thiscall(effect)`).
pub fn add_associated_item_load(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_away_from_zero(e, this, EffectSetting::iAssociatedItemLoadedCount)
}

// Typed from 00408730
/// Moves `iAssociatedItemLoadedCount` one toward zero and answers it (`thiscall(effect)`).
pub fn remove_associated_item_load(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_toward_zero(e, this, EffectSetting::iAssociatedItemLoadedCount)
}

// Typed from 00408790
/// Queues the associated item (`thiscall(effect)`): `iAssociatedItemLoadedCount` one down unless it
/// is above zero, where the warning "already loaded" is given instead; answers the count.
pub fn queue_associated_item(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_queue(e, this, EffectSetting::iAssociatedItemLoadedCount)
}

// Typed from 004087e0
/// Makes `iAssociatedItemLoadedCount` its absolute value through a float and `_ftol2_sse`, and
/// answers it (`thiscall(effect)`).
pub fn settle_associated_item_count(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_abs(e, this, EffectSetting::iAssociatedItemLoadedCount)
}

// Typed from 00408860
/// The absolute value of a float (`cdecl(value)`): the value widened (`FLD dword`, `FSTP qword`),
/// the C runtime's `fabs` of it (the crt family's), stored as a float and loaded back into `ST0`.
pub fn float_abs(e: &mut Engine, value: f32) -> f32 {
    let wide = x87_load32(value.to_bits());
    let result = typed_call!(crt::FAMILY, 0x00ec_6cde, crt::math::fabs(e, wide));
    f32::from_bits(x87_quiet_bits(x87_store32(result)))
}

// Typed from 00408880
/// `EffectSetting::IsAssociatedItemLoaded` (`thiscall(effect)`): the count is above zero.
pub fn is_associated_item_loaded(e: &mut Engine, this: Ptr<EffectSetting>) -> bool {
    e.get(this, EffectSetting::iAssociatedItemLoadedCount) > 0
}

// Typed from 004088a0
/// `EffectSetting::IsAssociatedItemQueued` (`thiscall(effect)`): the count is below zero.
pub fn is_associated_item_queued(e: &mut Engine, this: Ptr<EffectSetting>) -> bool {
    e.get(this, EffectSetting::iAssociatedItemLoadedCount) < 0
}

// Typed from 004088c0
/// Moves `iEffectLoadedCount` one away from zero and answers it (`thiscall(effect)`).
pub fn add_effect_load(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_away_from_zero(e, this, EffectSetting::iEffectLoadedCount)
}

// Typed from 00408910
/// Moves `iEffectLoadedCount` one toward zero and answers it (`thiscall(effect)`).
pub fn remove_effect_load(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_toward_zero(e, this, EffectSetting::iEffectLoadedCount)
}

// Typed from 00408970
/// Queues the effect (`thiscall(effect)`): `iEffectLoadedCount` one down unless it is above zero,
/// where the same "already loaded" warning is given; answers the count.
pub fn queue_effect(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_queue(e, this, EffectSetting::iEffectLoadedCount)
}

// Typed from 004089c0
/// Makes `iEffectLoadedCount` its absolute value through a float and `_ftol2_sse`, and answers it
/// (`thiscall(effect)`).
pub fn settle_effect_count(e: &mut Engine, this: Ptr<EffectSetting>) -> i32 {
    count_abs(e, this, EffectSetting::iEffectLoadedCount)
}

// Typed from 00408a00
/// `EffectSetting::IsEffectLoaded` (`thiscall(effect)`): the count is above zero.
pub fn is_effect_loaded(e: &mut Engine, this: Ptr<EffectSetting>) -> bool {
    e.get(this, EffectSetting::iEffectLoadedCount) > 0
}

// Typed from 00408a20
/// `EffectSetting::IsEffectQueued` (`thiscall(effect)`): the count is below zero.
pub fn is_effect_queued(e: &mut Engine, this: Ptr<EffectSetting>) -> bool {
    e.get(this, EffectSetting::iEffectLoadedCount) < 0
}

// Typed from 00408a40
/// The name of the effect's archetype (`thiscall(effect)`): the archetype (`00810fd0`), then
/// [`archetype_name_of`].
pub fn archetype_name(e: &mut Engine, this: Ptr<EffectSetting>) -> Ptr {
    let archetype = e.call(GET_ARCHETYPE, &args![this]).u32();
    typed_call!(FAMILY, 0x0040_8a60, archetype_name_of(e, archetype))
}

// Typed from 00408a60
/// The name of archetype `index` (`cdecl(index)`): the first word of its 16-byte entry in the table
/// at `01183320` (the index shifted left by 4, unchecked).
pub fn archetype_name_of(e: &mut Engine, index: u32) -> Ptr {
    Ptr::new(e.mem.u32(ARCHETYPE_NAMES.wrapping_add(index << 4)))
}

/// The string's text (`00559450`).
fn c_str(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this))
}

// Typed from 00408a80
/// `BSStringT<char>::StrCmp` (`thiscall(string, other, flag)`): with `other` and a text, the
/// case-insensitive compare `00404dc0` when `flag` is set, else `00408b20` (the text asked again for
/// the call); otherwise 0 when both are null (the text asked only when `other` is null), 1 when only
/// `other` is, -1 when only the text is.
pub fn str_cmp(e: &mut Engine, this: Ptr, other: Ptr, flag: bool) -> i32 {
    if !other.is_null() && c_str(e, this) != 0 {
        let text = c_str(e, this);
        let compare = if flag {
            COMPARE_NO_CASE
        } else {
            COMPARE_CASE_SENSITIVE
        };
        return e.call(compare, &args![text, other]).i32();
    }
    if other.is_null() && c_str(e, this) == 0 {
        return 0;
    }
    if other.is_null() {
        1
    } else {
        -1
    }
}

/// `__RTDynamicCast`'s type descriptors `.?AVTESForm@@` and `.?AVEffectSetting@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_EFFECT_SETTING: u32 = 0x0118_37c4;
/// The `TESDataHandler` singleton's pointer and `TESDataHandler::GetNextID` (Xbox PDB, `thiscall`,
/// no stack word).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const GET_NEXT_ID: u32 = 0x0046_9800;
/// The form's vtable slot that takes the new id and a flag (`thiscall(id, flag)`), and the flag.
const SLOT_SET_ID: u32 = 0x128;
const SET_ID_FLAG: u32 = 1;
/// The fields of `data_90`: two floats and a word.
const FLOAT_90: u32 = 0x90;
const FLOAT_94: u32 = 0x94;
const WORD_98: u32 = 0x98;

/// `thiscall` getter on `source` (its word in `EAX`) handed to the setter on `this`, both by
/// address.
fn copy_word(e: &mut Engine, this: Ptr<EffectSetting>, source: u32, getter: u32, setter: u32) {
    let word = e.call(getter, &args![source]).u32();
    e.call(setter, &args![this, word]);
}

/// `thiscall` getter on `source` (its float in `ST0`), stored as a float stack word (`FSTP dword
/// [ESP]`), as its bits.
fn float_of(e: &mut Engine, source: u32, getter: u32) -> u32 {
    let value = e.call(getter, &args![source]).f64();
    x87_store32(value)
}

// Typed from 00407600
/// `EffectSetting`'s `Copy` slot (+0x108 of its vtable `01012834`; `thiscall`, `RET 4`): when
/// `source` casts from `TESForm` to `EffectSetting`, `TESForm::CopyAllComponents` from `source`,
/// then each field through a getter on the cast source and a setter on `this`, in the exe's order;
/// last, when `this` is not temporary (`004077c0`) and its id (`0084e3a0`) is 0, a new id from the
/// data handler through `this`'s slot +0x128 with the flag 1.
pub fn copy_from(e: &mut Engine, this: Ptr<EffectSetting>, source: Ptr) {
    let setting = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, source.addr(), 0, TYPE_TES_FORM, TYPE_EFFECT_SETTING, 0)
    );
    if setting == 0 {
        return;
    }
    typed_call!(
        forms::FAMILY,
        0x0048_51b0,
        forms::tesform::copy_all_components(e, this.addr(), source.addr())
    );
    copy_word(e, this, setting, 0x0062_86d0, 0x005a_8060);
    let value = float_of(e, setting, 0x0063_9b20);
    e.call(0x004e_e4b0, &args![this, value]);
    copy_word(e, this, setting, 0x0058_6150, 0x0081_0570);
    let word = typed_call!(
        multibound::FAMILY,
        0x0070_ec90,
        multibound::getters::word_at_64(e, Ptr::new(setting))
    );
    e.call(0x008d_8500, &args![this, word]);
    let word = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, setting));
    e.call(0x0040_7800, &args![this, word]);
    let heading = typed_call!(
        pathing::FAMILY,
        0x006c_a4e0,
        pathing::builder_accessors::initial_heading(e, setting)
    );
    let value = f32::from_bits(x87_store32(f64::from(heading)));
    typed_call!(FAMILY, 0x0040_7860, set_float_90(e, this, value));
    let value = f32::from_bits(float_of(e, setting, 0x0064_4930));
    typed_call!(FAMILY, 0x0040_7880, set_float_94(e, this, value));
    let value = f32::from_bits(float_of(e, setting, 0x009b_0bd0));
    typed_call!(
        pathing::FAMILY,
        0x006d_3b00,
        pathing::pathfind_request_fields::set_target_radius(e, Ptr::new(this.addr()), value)
    );
    let word = e.call(0x0081_0fd0, &args![setting]).u32();
    typed_call!(FAMILY, 0x0040_78a0, set_word_98(e, this, word));
    copy_word(e, this, setting, 0x005f_5f80, 0x009e_3360);
    copy_word(e, this, setting, 0x004f_d380, 0x0057_bd60);
    let word = typed_call!(FAMILY, 0x0040_7820, effect_shader(e, Ptr::new(setting)));
    e.call(0x0044_2a80, &args![this, word]);
    let word = typed_call!(FAMILY, 0x0040_7840, enchant_effect(e, Ptr::new(setting)));
    e.call(0x004f_ebd0, &args![this, word]);
    copy_word(e, this, setting, 0x004f_b070, 0x008a_c890);
    copy_word(e, this, setting, 0x004f_d3c0, 0x004f_b090);
    let word = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(setting))
    );
    e.call(0x0085_7230, &args![this, word]);
    copy_word(e, this, setting, 0x008c_e390, 0x008c_c6d0);
    let counter_effects = typed_call!(
        FAMILY,
        0x0040_77e0,
        counter_effects_of(e, Ptr::new(setting))
    );
    typed_call!(
        FAMILY,
        0x0040_8600,
        set_counter_effects(e, this, counter_effects)
    );
    if typed_call!(
        game_update::FAMILY,
        0x0040_77c0,
        game_update::changes::form_temporary(e, this.addr())
    ) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this.addr())) != 0 {
        return;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let id = e.call(GET_NEXT_ID, &args![handler]).u32();
    e.vcall(this.addr(), SLOT_SET_ID, &args![id, SET_ID_FLAG]);
}

// Typed from 004077e0
/// `thiscall`: the address of the counter effects' list (+0xa0).
pub fn counter_effects_of(_e: &mut Engine, this: Ptr<EffectSetting>) -> Ptr {
    Ptr::new(this.addr().wrapping_add(COUNTER_EFFECTS))
}

// Typed from 00407820
/// `thiscall`: the effect shader's word (+0x78).
pub fn effect_shader(e: &mut Engine, this: Ptr<EffectSetting>) -> u32 {
    e.get(this, EffectSetting::pEffectShader)
}

// Typed from 00407840
/// `thiscall`: the enchant effect's word (+0x7c).
pub fn enchant_effect(e: &mut Engine, this: Ptr<EffectSetting>) -> u32 {
    e.get(this, EffectSetting::pEnchantEffect)
}

// Typed from 00407860
/// `thiscall(value)`: the float at +0x90, copied through the x87 stack (a signalling NaN is stored
/// quiet).
pub fn set_float_90(e: &mut Engine, this: Ptr<EffectSetting>, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(FLOAT_90),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00407880
/// `thiscall(value)`: the float at +0x94, copied through the x87 stack.
pub fn set_float_94(e: &mut Engine, this: Ptr<EffectSetting>, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(FLOAT_94),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 004078a0
/// `thiscall(word)`: the word at +0x98.
pub fn set_word_98(e: &mut Engine, this: Ptr<EffectSetting>, word: u32) {
    e.mem.set_u32(this.addr().wrapping_add(WORD_98), word);
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_7300, save(Ptr<EffectSetting>)),
        entry!(0x0040_7600, copy_from(Ptr<EffectSetting>, Ptr)),
        entry!(0x0040_77e0, counter_effects_of(Ptr<EffectSetting>) -> Ptr),
        entry!(0x0040_7820, effect_shader(Ptr<EffectSetting>) -> u32),
        entry!(0x0040_7840, enchant_effect(Ptr<EffectSetting>) -> u32),
        entry!(0x0040_7860, set_float_90(Ptr<EffectSetting>, f32)),
        entry!(0x0040_7880, set_float_94(Ptr<EffectSetting>, f32)),
        entry!(0x0040_78a0, set_word_98(Ptr<EffectSetting>, u32)),
        entry!(0x0040_78c0, swap_data(Ptr)),
        entry!(0x0040_7a90, swap_half(Ptr, u32)),
        entry!(0x0040_7ac0, load(Ptr<EffectSetting>, Ptr) -> bool),
        entry!(0x0040_7e00, set_flags(Ptr<EffectSetting>, u32, bool)),
        entry!(0x0040_7e50, init_item(Ptr<EffectSetting>)),
        entry!(0x0040_82f0, differs(Ptr<EffectSetting>, Ptr) -> bool),
        entry!(0x0040_8550, counter_effect_count(Ptr<EffectSetting>) -> i32),
        entry!(0x0040_8570, set_full_name(Ptr<EffectSetting>, Ptr)),
        entry!(0x0040_8600, set_counter_effects(Ptr<EffectSetting>, Ptr)),
        entry!(0x0040_8680, has_flags(Ptr<EffectSetting>, u32) -> bool),
        entry!(0x0040_86a0, flag_pair(Ptr<EffectSetting>) -> u32),
        entry!(
            0x0040_86e0,
            add_associated_item_load(Ptr<EffectSetting>) -> i32
        ),
        entry!(
            0x0040_8730,
            remove_associated_item_load(Ptr<EffectSetting>) -> i32
        ),
        entry!(
            0x0040_8790,
            queue_associated_item(Ptr<EffectSetting>) -> i32
        ),
        entry!(
            0x0040_87e0,
            settle_associated_item_count(Ptr<EffectSetting>) -> i32
        ),
        entry!(0x0040_8860, float_abs(f32) -> f32),
        entry!(
            0x0040_8880,
            is_associated_item_loaded(Ptr<EffectSetting>) -> bool
        ),
        entry!(
            0x0040_88a0,
            is_associated_item_queued(Ptr<EffectSetting>) -> bool
        ),
        entry!(0x0040_88c0, add_effect_load(Ptr<EffectSetting>) -> i32),
        entry!(0x0040_8910, remove_effect_load(Ptr<EffectSetting>) -> i32),
        entry!(0x0040_8970, queue_effect(Ptr<EffectSetting>) -> i32),
        entry!(0x0040_89c0, settle_effect_count(Ptr<EffectSetting>) -> i32),
        entry!(0x0040_8a00, is_effect_loaded(Ptr<EffectSetting>) -> bool),
        entry!(0x0040_8a20, is_effect_queued(Ptr<EffectSetting>) -> bool),
        entry!(0x0040_8a40, archetype_name(Ptr<EffectSetting>) -> Ptr),
        entry!(0x0040_8a60, archetype_name_of(u32) -> Ptr),
        entry!(0x0040_8a80, str_cmp(Ptr, Ptr, bool) -> i32),
    ]
}
