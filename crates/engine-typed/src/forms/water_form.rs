//! `TESWaterForm`'s unit (its Xbox PDB source unit), each function as the exe does it: the
//! shader data's constructor, the form's constructor, start values and destructors, its record
//! load (`Load`), `InitItem`, save, copy and compare, its getters and setters (the shader data's
//! address, the spell, the material text, the dangerous flag, the noise texture's name, the
//! `NiPointer` at +0x17C, the alpha as a fraction), the shader data's byte swap, the placeable
//! waters made on first use (`GetPlaceableLODWater`, `GetPlaceableAutoWater`) and the placeable
//! water's flag setters of this unit.
//!
//! `TESWaterForm` (form type 0x4E, 0x194 bytes on the PC): the `TESFullName` base at +0x18, the
//! `TESAttackDamageForm` base at +0x24, the noise `TESTexture` at +0x64, alpha and flags bytes at
//! +0x70 and +0x71, the material `BSStringT` at +0x74, the sound at +0x7C, the `WaterShaderData`
//! (0xC4 bytes) at +0x84, the three weather-control water forms at +0x148, the spell at +0x178, an
//! `NiPointer` at +0x17C, the automatic and LOD placeable waters at +0x180 and +0x184, and the
//! radiation damage and health restoration at +0x188 and +0x18C (Xbox PDB names, PC offsets).
//!
//! **Native.** `TESForm`'s functions, this unit's own and the leaves are typed calls, and so are
//! the natives of other families this unit reaches (the animation family's `NiPointer` start, the
//! extra data family's colour, the scene family's `NiPointer` assignment and frame word,
//! dispatch's release, the AI family's `NiPointer` copy, the C runtime's allocator, RTTI cast,
//! `memcpy` and `memcmp`, the draw family's free). The one-line bodies `TESForm`'s functions do in
//! place are done in place here too: a file's chunk size (`00401660`, +0x25C) and byte-swap byte
//! (`00401680`, +0x299), the record writer's big-endian byte (`00401500`, `011c54ba`). What stays
//! a call by address, as the translation makes it: the files' chunk reads, the word swap
//! (`00401080`), form flag 0x8's test (`004013e0`), the components' constructors, destructors,
//! loads and saves, the attack damage's setter (`0047ff50`), the strings, the placeable water's
//! functions, the effect item's getters, the log (which YUP and xNVSE may replace) and the
//! one-byte component setter (`004f15a0`, which JIP LN may replace). Every virtual call is made
//! through its slot.
//!
//! Floats: the constructor's and `Load`'s defaults are moved as the exe moves them, through
//! `FLD`/`FSTP`, which quiets a signalling NaN (`Load`'s 1.0 is an `FLD1`); the alpha
//! fraction is the exe's x87 division under the running thread's control word, stored as the
//! `f32` the exe returns.

use super::{tesform, FAMILY};
use crate::{ai, animation, crt, dispatch, draw_f, extra_data, scene};
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

/// The casts' type descriptors: `TESForm`, `TESSound`, `SpellItem`, `TESWaterForm`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_TES_WATER_FORM: u32 = 0x0118_4118;

/// The vtables the constructor and destructor store: the form's, its `TESFullName`'s and its
/// `TESAttackDamageForm`'s.
const WATER_FORM_VTABLE: u32 = 0x0103_140c;
const FULL_NAME_VTABLE: u32 = 0x0103_13f4;
const ATTACK_DAMAGE_VTABLE: u32 = 0x0103_13dc;

// The form's members.
const FULL_NAME: u32 = 0x18;
const ATTACK_DAMAGE: u32 = 0x24;
const POINTER_30: u32 = 0x30;
const NOISE_TEXTURE: u32 = 0x64;
const ALPHA: u32 = 0x70;
const FLAGS: u32 = 0x71;
const MATERIAL: u32 = 0x74;
const SOUND: u32 = 0x7c;
const SHADER_DATA: u32 = 0x84;
/// `Data.fHeightUVScale0` .. `Data.fAmplitude2` (Xbox PDB): six floats in the shader data.
const HEIGHT_UV_SCALE: u32 = 0x130;
const WEATHER_CONTROL: u32 = 0x148;
const SPELL: u32 = 0x178;
const POINTER_17C: u32 = 0x17c;
const PLACEABLE_AUTO: u32 = 0x180;
const PLACEABLE_LOD: u32 = 0x184;
const RADIATION_DAMAGE: u32 = 0x188;
const HEALTH_RESTORATION: u32 = 0x18c;
/// The shader data's size.
const SHADER_DATA_SIZE: u32 = 0xc4;

// The component and member constructors and destructors.
const FULL_NAME_CONSTRUCT: u32 = 0x0040_2d00;
const ATTACK_DAMAGE_CONSTRUCT: u32 = 0x0047_fdc0;
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const SHADER_DATA_DEFAULTS: u32 = 0x0057_e9c0;
/// The one-byte component setter (`004f15a0`, which JIP LN may replace), given the form type.
const COMPONENT_BYTE_SET: u32 = 0x004f_15a0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const TEXTURE_DESTRUCT: u32 = 0x0048_e2e0;
const ATTACK_DAMAGE_DESTRUCT: u32 = 0x0047_fdf0;
const FULL_NAME_DESTRUCT: u32 = 0x0059_1300;

/// The exe's float constants the defaults are moved from: 0.5, 2.0, 100.0 and 0.25 (the
/// constructor's at `01016248` and `010162c0`; `Load`'s at `01016410`, `01016248` and
/// `0101622c`); the alpha's divisor, a double (`01017a40`, 100.0).
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_TWO: u32 = 0x0101_62c0;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
const ALPHA_DIVISOR: u32 = 0x0101_7a40;

// The record reader's file calls.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// A file's current chunk size (`00401660`) and whether it swaps what it reads (`00401680`).
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const TEXTURE_LOAD_CHUNK: u32 = 0x0048_e3d0;
/// `004037f0` (`ECX` a `BSStringT`, the text, a word): sets the string.
const STRING_SET: u32 = 0x0040_37f0;
/// `004febd0` (`ECX` the form, a word): the `SNAM` word's store; `00407840` its getter.
const SNAM_STORE: u32 = 0x004f_ebd0;
const SNAM_GET: u32 = 0x0040_7840;
const RECORD_WATR: u32 = 0x4e;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_DATA: u32 = 0x4154_4144;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SIG_ANAM: u32 = 0x4d41_4e41;
const SIG_FNAM: u32 = 0x4d41_4e46;
const SIG_GNAM: u32 = 0x4d41_4e47;
const SIG_MNAM: u32 = 0x4d41_4e4d;
const SIG_NNAM: u32 = 0x4d41_4e4e;
const SIG_SNAM: u32 = 0x4d41_4e53;
const SIG_XNAM: u32 = 0x4d41_4e58;
/// The form's slots: the bound's load, the name, the editor id's set.
const SLOT_LOAD_BOUND: u32 = 0xe0;
const SLOT_NAME: u32 = 0x130;
const SLOT_SET_EDITOR_ID: u32 = 0x134;

// `InitItem`'s calls.
const FLAG_8_SET: u32 = 0x0040_13e0;
/// `005b5e40` (cdecl, format, ...): the log, which YUP and xNVSE may replace.
const PRINT: u32 = 0x005b_5e40;
const MISSING_SOUND: u32 = 0x0103_15d8;
const MISSING_SPELL: u32 = 0x0103_1590;
const MISSING_WATER_FORM: u32 = 0x0103_1548;
/// An effect item's effect code (`00403ea0`), its setting's flag test (`00403e60`) and its
/// magnitude (`EffectItem::GetMagnitude`, `00404390`).
const EFFECT_CODE: u32 = 0x0040_3ea0;
const SETTING_FLAG: u32 = 0x0040_3e60;
const EFFECT_MAGNITUDE: u32 = 0x0040_4390;

// The save's calls.
const FULL_NAME_SAVE: u32 = 0x0048_7010;
/// The noise texture's name length (`0048cee0`) and text, `""` when it has none (`00408da0`).
const TEXTURE_NAME_LENGTH: u32 = 0x0048_cee0;
const STRING_TEXT_OR_EMPTY: u32 = 0x0040_8da0;
/// `004048e0` (`ECX` a `BSStringT`): its length.
const STRING_LENGTH: u32 = 0x0040_48e0;
/// Whether the record writer swaps what it saves (`00401500`'s byte).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The word swap (`00401080`, cdecl: the word's address, a byte the body never reads).
const SWAP_WORD: u32 = 0x0040_1080;
/// The attack damage's setter (`0047ff50`, `ECX` the component, a `u16`).
const ATTACK_DAMAGE_SET: u32 = 0x0047_ff50;
/// `""` (`01011584`).
const EMPTY_TEXT: u32 = 0x0101_1584;

// The placeable waters' calls.
const PLACEABLE_SIZE: u32 = 0x50;
const PLACEABLE_CONSTRUCT: u32 = 0x004f_c1b0;
/// `004fc990` (`ECX` a `BGSPlaceableWater`, a flag mask, a byte): sets or clears the flag.
const PLACEABLE_SET_FLAG: u32 = 0x004f_c990;
const PLACEABLE_SET_C360: u32 = 0x004f_c360;
const PLACEABLE_SET_C380: u32 = 0x004f_c380;
const PLACEABLE_SET_C3A0: u32 = 0x004f_c3a0;
const PLACEABLE_SET_C3C0: u32 = 0x004f_c3c0;
const PLACEABLE_SET_C3E0: u32 = 0x004f_c3e0;
const PLACEABLE_SET_C450: u32 = 0x004f_c450;
const PLACEABLE_SET_WATER: u32 = 0x0058_9f50;
/// `strcpy_s` (cdecl: destination, size, source).
const STRING_COPY: u32 = 0x0040_6d00;
const PLACEABLE_LOD_NAME: u32 = 0x0103_1630;
const PLACEABLE_AUTO_NAME: u32 = 0x0103_161c;
const NAME_SIZE: u32 = 0x104;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The word swap (`00401080` with 0) on the word at `at`.
fn swap_word(e: &mut Engine, at: u32) {
    e.call(SWAP_WORD, &args![at, 0u32]);
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &mut Engine, file: u32) -> bool {
    e.mem.u8(at(file, FILE_SWAPPED_AT)) != 0
}

/// The file's current chunk size (`00401660`).
fn chunk_size(e: &mut Engine, file: u32) -> u32 {
    e.mem.u32(at(file, FILE_CHUNK_SIZE_AT))
}

/// `FLD dword [src]; FSTP dword [dst]`: a signalling NaN comes back quiet.
fn copy_float(e: &mut Engine, src: u32, dst: u32) {
    let bits = e.mem.u32(src);
    e.mem.set_u32(dst, x87_quiet_bits(bits));
}

/// `other` cast from `TESForm` to `target`, or 0.
fn cast(e: &mut Engine, other: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other, 0u32, TYPE_TES_FORM, target, 0u32)
    )
}

// Typed from 0057e9a0
/// `WaterShaderData`'s constructor: its defaults (`0057e9c0`); returns `this`.
pub fn shader_data_construct(e: &mut Engine, this: u32) -> u32 {
    e.call(SHADER_DATA_DEFAULTS, &args![this]);
    this
}

// Typed from 0057eba0
/// `TESWaterForm::TESWaterForm` (Xbox PDB): the `TESForm` base, the full name and attack damage
/// bases, the three vtables, the members' constructors (the `NiPointer` at +0x30, three colours of
/// zeros, the noise texture, the material string, the shader data, the `NiPointer` at +0x17C), the
/// form type 0x4E (`004f15a0`), the start values (`0057ef10`), then the remaining fields: the
/// words at +0x154..+0x164 (0, 0, 9, 9, 4), the floats at +0x168..+0x174 (`01016248`, `010162c0`,
/// `01016248`, `01016248`), no spell, the byte at +0x2C set and the one at +0x190 clear, no
/// placeable waters, no radiation damage or health restoration, the word at +0x80 zero. Returns
/// `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this));
    e.call(FULL_NAME_CONSTRUCT, &args![at(this, FULL_NAME)]);
    e.call(ATTACK_DAMAGE_CONSTRUCT, &args![at(this, ATTACK_DAMAGE)]);
    e.mem.set_u32(this, WATER_FORM_VTABLE);
    e.mem.set_u32(at(this, FULL_NAME), FULL_NAME_VTABLE);
    e.mem.set_u32(at(this, ATTACK_DAMAGE), ATTACK_DAMAGE_VTABLE);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(at(this, POINTER_30)), Ptr::new(0))
    );
    for colour in [0x34, 0x44, 0x54] {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, at(this, colour), 0.0, 0.0, 0.0, 0.0)
        );
    }
    e.call(TEXTURE_CONSTRUCT, &args![at(this, NOISE_TEXTURE)]);
    e.call(STRING_CONSTRUCT, &args![at(this, MATERIAL)]);
    typed_call!(
        FAMILY,
        0x0057_e9a0,
        shader_data_construct(e, at(this, SHADER_DATA))
    );
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(at(this, POINTER_17C)), Ptr::new(0))
    );
    e.call(COMPONENT_BYTE_SET, &args![this, RECORD_WATR]);
    typed_call!(FAMILY, 0x0057_ef10, init_values(e, this));
    for (offset, word) in [(0x154, 0), (0x158, 0), (0x15c, 9), (0x160, 9), (0x164, 4)] {
        e.mem.set_u32(at(this, offset), word);
    }
    for (offset, source) in [
        (0x168, FLOAT_HALF),
        (0x16c, FLOAT_TWO),
        (0x170, FLOAT_HALF),
        (0x174, FLOAT_HALF),
    ] {
        copy_float(e, source, at(this, offset));
    }
    e.mem.set_u32(at(this, SPELL), 0);
    e.mem.set_u8(at(this, 0x2c), 1);
    e.mem.set_u8(at(this, 0x190), 0);
    for offset in [
        PLACEABLE_AUTO,
        PLACEABLE_LOD,
        RADIATION_DAMAGE,
        HEALTH_RESTORATION,
        0x80,
    ] {
        e.mem.set_u32(at(this, offset), 0);
    }
    this
}

// Typed from 0057ede0
/// The scalar deleting destructor: the destructor body (`0057ee10`), then `this` freed when bit 0
/// of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0057_ee10, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 0057ee10
/// `TESWaterForm`'s destructor body: the three vtables, then the members last to first: the
/// `NiPointer` at +0x17C emptied and released, the material string, the noise texture, the
/// `NiPointer` at +0x30, the attack damage and full name bases, and the `TESForm` base.
pub fn destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, WATER_FORM_VTABLE);
    e.mem.set_u32(at(this, FULL_NAME), FULL_NAME_VTABLE);
    e.mem.set_u32(at(this, ATTACK_DAMAGE), ATTACK_DAMAGE_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at(this, POINTER_17C)), Ptr::new(0))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(at(this, POINTER_17C)))
    );
    e.call(STRING_DESTRUCT, &args![at(this, MATERIAL)]);
    e.call(TEXTURE_DESTRUCT, &args![at(this, NOISE_TEXTURE)]);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(at(this, POINTER_30)))
    );
    e.call(ATTACK_DAMAGE_DESTRUCT, &args![at(this, ATTACK_DAMAGE)]);
    e.call(FULL_NAME_DESTRUCT, &args![at(this, FULL_NAME)]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this));
}

// Typed from 0057eef0
/// The address of the form's `WaterShaderData` (+0x84).
pub fn shader_data(_e: &mut Engine, this: u32) -> u32 {
    at(this, SHADER_DATA)
}

// Typed from 0057ef10
/// The form's start values: alpha 0x4B, flags 0, no sound, an empty material string (`004037f0`
/// with 0, 0), the shader data's defaults (`0057e9c0` on `0057eef0`'s address) and no weather
/// forms.
pub fn init_values(e: &mut Engine, this: u32) {
    e.mem.set_u8(at(this, ALPHA), 0x4b);
    e.mem.set_u8(at(this, FLAGS), 0);
    e.mem.set_u32(at(this, SOUND), 0);
    e.call(STRING_SET, &args![at(this, MATERIAL), 0u32, 0u32]);
    let data = typed_call!(FAMILY, 0x0057_eef0, shader_data(e, this));
    e.call(SHADER_DATA_DEFAULTS, &args![data]);
    for i in 0..3 {
        e.mem.set_u32(at(this, WEATHER_CONTROL + 4 * i), 0);
    }
}

/// The shader data's byte swap when `file` must swap (`0057f3a0`).
fn swap_shader_data_for(e: &mut Engine, this: u32, file: u32) {
    if file_swaps(e, file) {
        typed_call!(
            FAMILY,
            0x0057_f3a0,
            shader_data_swap(e, at(this, SHADER_DATA))
        );
    }
}

/// A chunk read into a stack buffer of the current chunk's size, read with `limit` (0 for the
/// whole chunk), then `f` on the buffer.
fn with_chunk_buffer(e: &mut Engine, file: u32, limit: u32, f: impl FnOnce(&mut Engine, u32)) {
    let size = chunk_size(e, file);
    e.with_stack(size, |e, buffer| {
        e.call(FILE_GET_CHUNK_DATA_SIZED, &args![file, buffer, limit]);
        f(e, buffer.addr());
    });
}

/// A word read with `TESFile::GetChunkData` into a stack word.
fn chunk_word(e: &mut Engine, file: u32) -> u32 {
    e.with_stack(4, |e, word| {
        e.call(FILE_GET_CHUNK_DATA, &args![file, word]);
        e.mem.u32(word.addr())
    })
}

// Typed from 0057ef80
/// `TESWaterForm::Load` (Xbox PDB): false unless the record is a `WATR`. Otherwise
/// `TESForm::LoadForm`, form flag 0x8 cleared, and every chunk read until the file has none left:
/// `EDID` (into a stack buffer of the chunk's size, at most 0x200 bytes, given to slot 0x134),
/// `OBND` (slot 0xE0), `FULL` (the `TESFullName`, null for a null form), `DATA` (with the size the
/// components take, `LoadData` with no destination; otherwise the shader data's 0xC4 bytes, the six
/// height and amplitude floats at their defaults and the attack damage 0; the shader data swapped
/// when the file swaps), `DNAM` (the shader data, swapped likewise), `ANAM` and `FNAM` (the alpha
/// and flags bytes), `GNAM` (the three weather forms, each word swapped when the file swaps),
/// `MNAM` (the material string, read whole into a stack buffer), `NNAM` (the noise texture),
/// `SNAM` (`004febd0`'s word) and `XNAM` (the spell). Returns true.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    let record = e.call(FILE_GET_FORM_TYPE, &args![file]).u8();
    if u32::from(record) != RECORD_WATR {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            SIG_EDID => with_chunk_buffer(e, file, 0x200, |e, buffer| {
                e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
            }),
            SIG_OBND => {
                e.vcall(this, SLOT_LOAD_BOUND, &args![file]);
            }
            SIG_FULL => {
                let full_name = if this == 0 { 0 } else { at(this, FULL_NAME) };
                e.call(FULL_NAME_LOAD, &args![full_name, file]);
            }
            SIG_DATA => {
                let size = chunk_size(e, file);
                let expected =
                    typed_call!(FAMILY, 0x0048_6620, tesform::components_data_size(e, this));
                if size == expected {
                    typed_call!(FAMILY, 0x0048_61f0, tesform::load_data(e, this, file, 0, 0));
                    swap_shader_data_for(e, this, file);
                } else {
                    typed_call!(
                        FAMILY,
                        0x0048_61f0,
                        tesform::load_data(e, this, file, at(this, SHADER_DATA), 0xc4)
                    );
                    swap_shader_data_for(e, this, file);
                    let scale = at(this, HEIGHT_UV_SCALE);
                    copy_float(e, FLOAT_HUNDRED, scale);
                    copy_float(e, FLOAT_HUNDRED, at(scale, 4));
                    copy_float(e, FLOAT_HUNDRED, at(scale, 8));
                    e.mem.set_u32(at(scale, 0xc), 1.0f32.to_bits());
                    copy_float(e, FLOAT_HALF, at(scale, 0x10));
                    copy_float(e, FLOAT_QUARTER, at(scale, 0x14));
                    e.call(ATTACK_DAMAGE_SET, &args![at(this, ATTACK_DAMAGE), 0u32]);
                }
            }
            SIG_DNAM => {
                e.call(
                    FILE_GET_CHUNK_DATA_SIZED,
                    &args![file, at(this, SHADER_DATA), SHADER_DATA_SIZE],
                );
                swap_shader_data_for(e, this, file);
            }
            SIG_ANAM => {
                e.call(
                    FILE_GET_CHUNK_DATA_SIZED,
                    &args![file, at(this, ALPHA), 1u32],
                );
            }
            SIG_FNAM => {
                e.call(
                    FILE_GET_CHUNK_DATA_SIZED,
                    &args![file, at(this, FLAGS), 1u32],
                );
            }
            SIG_GNAM => {
                e.call(
                    FILE_GET_CHUNK_DATA_SIZED,
                    &args![file, at(this, WEATHER_CONTROL), 0xcu32],
                );
                if file_swaps(e, file) {
                    for i in 0..3 {
                        swap_word(e, at(this, WEATHER_CONTROL + 4 * i));
                    }
                }
            }
            SIG_MNAM => with_chunk_buffer(e, file, 0, |e, buffer| {
                e.call(STRING_SET, &args![at(this, MATERIAL), buffer, 0u32]);
            }),
            SIG_NNAM => {
                e.call(TEXTURE_LOAD_CHUNK, &args![at(this, NOISE_TEXTURE), file]);
            }
            SIG_SNAM => {
                let word = chunk_word(e, file);
                e.call(SNAM_STORE, &args![this, word]);
            }
            SIG_XNAM => {
                let word = chunk_word(e, file);
                typed_call!(FAMILY, 0x0057_f890, set_spell(e, this, word));
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 0057f3a0
/// The `WaterShaderData` byte swap: each word from +0x00 to +0xC0 but +0x34 swapped (`00401080`),
/// in address order.
pub fn shader_data_swap(e: &mut Engine, data: u32) {
    for offset in (0..=0xc0).step_by(4) {
        if offset != 0x34 {
            swap_word(e, at(data, offset));
        }
    }
}

// Typed from 0057f890
/// Stores `spell` as the form's spell (+0x178).
pub fn set_spell(e: &mut Engine, this: u32, spell: u32) {
    e.mem.set_u32(at(this, SPELL), spell);
}

/// One form id of `InitItem` at `field`: the compile index of the form's last file applied to a
/// stack copy of it, the form with that id looked up and cast to `target`, the cast stored back
/// at `field`, and `message` logged (with that id, the form's name and its own id) when it is 0.
fn resolve_form(e: &mut Engine, this: u32, field: u32, target: u32, message: u32) {
    e.with_stack(4, |e, id_at| {
        let id_at = id_at.addr();
        let id = e.mem.u32(field);
        e.mem.set_u32(id_at, id);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this, -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, id_at, file)
        );
        let id = e.mem.u32(id_at);
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        let found = cast(e, form, target);
        e.mem.set_u32(field, found);
        if e.mem.u32(field) == 0 {
            let own_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(this, SLOT_NAME, &[]).u32();
            let id = e.mem.u32(id_at);
            e.call(PRINT, &args![message, id, name, own_id]);
        }
    });
}

// Typed from 0057f8b0
/// `TESWaterForm::InitItem` (Xbox PDB): unless form flag 0x8 is set, the form ids `Load` left
/// resolved (the sound to a `TESSound`, the spell to a `SpellItem`, each weather form to a
/// `TESWaterForm`, each only when set). With a spell whose effect list is not empty, its effects
/// walked until both values are set: each effect of code 0x36 whose setting has flag 4 stores its
/// magnitude as the radiation damage (later ones overwrite), and each of code 0x10 without it the
/// health restoration. Then form flag 0x8 set.
pub fn init_item(e: &mut Engine, this: u32) {
    if e.call(FLAG_8_SET, &args![this]).bool() {
        return;
    }
    if e.mem.u32(at(this, SOUND)) != 0 {
        resolve_form(e, this, at(this, SOUND), TYPE_TES_SOUND, MISSING_SOUND);
    }
    if e.mem.u32(at(this, SPELL)) != 0 {
        resolve_form(e, this, at(this, SPELL), TYPE_SPELL_ITEM, MISSING_SPELL);
        let spell = e.mem.u32(at(this, SPELL));
        if spell != 0
            && !typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, spell.wrapping_add(0x28))
            )
        {
            walk_effects(e, this, spell);
        }
    }
    for i in 0..3 {
        let field = at(this, WEATHER_CONTROL + 4 * i);
        if e.mem.u32(field) != 0 {
            resolve_form(e, this, field, TYPE_TES_WATER_FORM, MISSING_WATER_FORM);
        }
    }
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, true));
}

/// `InitItem`'s walk of the spell's effect list: from the spell + 0x24, the item of a node the
/// word at `006815c0(node + 4)`, the next node `00726070(node + 4) - 4` (none for 0).
fn walk_effects(e: &mut Engine, this: u32, spell: u32) {
    let mut node = spell.wrapping_add(0x24);
    let mut radiation = 0u32;
    let mut health = 0u32;
    while node != 0 && (radiation == 0 || health == 0) {
        let item_at = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, node.wrapping_add(4))
        );
        let effect = e.mem.u32(item_at);
        let mut matched = false;
        if e.call(EFFECT_CODE, &args![effect]).u32() == 0x36 {
            let setting = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(effect))
            );
            if e.call(SETTING_FLAG, &args![setting, 4u32]).bool() {
                radiation = effect;
                let magnitude = e.call(EFFECT_MAGNITUDE, &args![radiation]).u32();
                e.mem.set_u32(at(this, RADIATION_DAMAGE), magnitude);
                matched = true;
            }
        }
        if !matched && e.call(EFFECT_CODE, &args![effect]).u32() == 0x10 {
            let setting = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(effect))
            );
            if !e.call(SETTING_FLAG, &args![setting, 4u32]).bool() {
                health = effect;
                let magnitude = e.call(EFFECT_MAGNITUDE, &args![health]).u32();
                e.mem.set_u32(at(this, HEALTH_RESTORATION), magnitude);
            }
        }
        let next = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, node.wrapping_add(4))
        );
        node = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
}

/// Whether the record writer swaps what it saves (`00401500`).
fn saves_big_endian(e: &mut Engine) -> bool {
    e.mem.u8(BIG_ENDIAN) != 0
}

// Typed from 0057fbf0
/// `TESWaterForm`'s record save: `TESForm::StartForm`, the full name, `NNAM` (the noise texture's
/// name and its terminator), `ANAM` and `FNAM` (the alpha and flags bytes), `MNAM` (the material
/// text and its terminator), `SNAM` and `XNAM` (the sound's and the spell's ids, when set),
/// `TESForm::SaveData`, `DNAM` (the shader data, swapped before and after when the writer is
/// big-endian), `GNAM` (the three weather forms' ids from a stack array, 0 for none) and
/// `TESForm::CloseForm`.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    e.call(FULL_NAME_SAVE, &args![at(this, FULL_NAME)]);
    let length = e
        .call(TEXTURE_NAME_LENGTH, &args![at(this, NOISE_TEXTURE)])
        .u32()
        .wrapping_add(1);
    let text = e
        .call(STRING_TEXT_OR_EMPTY, &args![at(this, NOISE_TEXTURE)])
        .u32();
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, SIG_NNAM, text, length)
    );
    let alpha = u32::from(e.mem.u8(at(this, ALPHA)));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, SIG_ANAM, alpha)
    );
    let flags = u32::from(e.mem.u8(at(this, FLAGS)));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, SIG_FNAM, flags)
    );
    let length = e
        .call(STRING_LENGTH, &args![at(this, MATERIAL)])
        .u32()
        .wrapping_add(1);
    let text = typed_call!(FAMILY, 0x0057_fda0, material_text(e, this));
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, SIG_MNAM, text, length)
    );
    for (field, tag) in [(SOUND, SIG_SNAM), (SPELL, SIG_XNAM)] {
        let form = e.mem.u32(at(this, field));
        if form != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, tag, id));
        }
    }
    typed_call!(FAMILY, 0x0048_5e00, tesform::save_data(e, this));
    let data = at(this, SHADER_DATA);
    if saves_big_endian(e) {
        typed_call!(FAMILY, 0x0057_f3a0, shader_data_swap(e, data));
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, SIG_DNAM, data, SHADER_DATA_SIZE)
    );
    if saves_big_endian(e) {
        typed_call!(FAMILY, 0x0057_f3a0, shader_data_swap(e, data));
    }
    e.with_stack(0xc, |e, ids| {
        let ids = ids.addr();
        for i in 0..3 {
            let form = e.mem.u32(at(this, WEATHER_CONTROL + 4 * i));
            let id = if form == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
            };
            e.mem.set_u32(at(ids, 4 * i), id);
        }
        typed_call!(
            FAMILY,
            0x0048_5710,
            tesform::add_chunk_array_words(e, SIG_GNAM, ids, 3)
        );
    });
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

// Typed from 0057fda0
/// The material string's text (its word at +0x74, read twice through `00559450`), `""` when it
/// has none.
pub fn material_text(e: &mut Engine, this: u32) -> u32 {
    let string = at(this, MATERIAL);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string)) == 0 {
        return EMPTY_TEXT;
    }
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string))
}

/// `memcpy(to, from, n)`, the game's wrapper (`00401460`).
fn copy_memory(e: &mut Engine, to: u32, from: u32, n: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), n)
    );
}

/// `_memcmp(a, b, n)` (`00ec4835`): whether the bytes differ.
fn bytes_differ(e: &mut Engine, a: u32, b: u32, n: u32) -> bool {
    typed_call!(crt::FAMILY, 0x00ec_4835, crt::mem::memcmp(e, a, b, n)) != 0
}

// Typed from 0057fde0
/// `TESWaterForm`'s copy from `source`: when it casts to a `TESWaterForm`, the components
/// (`TESForm::CopyAllComponents`), the flags and alpha bytes, the shader data, the `SNAM` word,
/// the spell, the three weather forms, the noise texture (its slot 2 with the source's) and the
/// material text.
pub fn copy(e: &mut Engine, this: u32, source: u32) {
    let other = cast(e, source, TYPE_TES_WATER_FORM);
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this, other)
    );
    let flags = e.mem.u8(at(other, FLAGS));
    e.mem.set_u8(at(this, FLAGS), flags);
    let alpha = e.mem.u8(at(other, ALPHA));
    e.mem.set_u8(at(this, ALPHA), alpha);
    let from = typed_call!(FAMILY, 0x0057_eef0, shader_data(e, other));
    let to = typed_call!(FAMILY, 0x0057_eef0, shader_data(e, this));
    copy_memory(e, to, from, SHADER_DATA_SIZE);
    let word = e.call(SNAM_GET, &args![other]).u32();
    e.call(SNAM_STORE, &args![this, word]);
    let spell = typed_call!(FAMILY, 0x0057_fed0, spell(e, other));
    typed_call!(FAMILY, 0x0057_f890, set_spell(e, this, spell));
    copy_memory(
        e,
        at(this, WEATHER_CONTROL),
        at(other, WEATHER_CONTROL),
        0xc,
    );
    e.vcall(at(this, NOISE_TEXTURE), 8, &args![at(other, NOISE_TEXTURE)]);
    let text = typed_call!(FAMILY, 0x0057_fda0, material_text(e, other));
    typed_call!(FAMILY, 0x0057_fef0, set_material(e, this, text));
}

// Typed from 0057fed0
/// The form's spell (+0x178).
pub fn spell(e: &mut Engine, this: u32) -> u32 {
    e.mem.u32(at(this, SPELL))
}

// Typed from 0057fef0
/// Sets the material string to `text` (`004037f0` with 0); answers what that call leaves in `EAX`.
pub fn set_material(e: &mut Engine, this: u32, text: u32) -> u32 {
    e.call(STRING_SET, &args![at(this, MATERIAL), text, 0u32])
        .u32()
}

// Typed from 0057ff10
/// `TESWaterForm`'s compare with `other`: true (they differ) unless it casts to a `TESWaterForm`
/// and `TESForm::CompareAllComponents` finds nothing, and the flags and alpha bytes, the shader
/// data, the noise texture (its slot 3), the `SNAM` words, the material texts (as pointers), the
/// spells and the three weather forms all match, compared in that order.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let other = cast(e, other, TYPE_TES_WATER_FORM);
    if other == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this, other)
    ) != 0
    {
        return true;
    }
    if e.mem.u8(at(this, FLAGS)) != e.mem.u8(at(other, FLAGS)) {
        return true;
    }
    if e.mem.u8(at(this, ALPHA)) != e.mem.u8(at(other, ALPHA)) {
        return true;
    }
    let theirs = typed_call!(FAMILY, 0x0057_eef0, shader_data(e, other));
    let own = typed_call!(FAMILY, 0x0057_eef0, shader_data(e, this));
    if bytes_differ(e, own, theirs, SHADER_DATA_SIZE) {
        return true;
    }
    if e.vcall(
        at(this, NOISE_TEXTURE),
        0xc,
        &args![at(other, NOISE_TEXTURE)],
    )
    .bool()
    {
        return true;
    }
    let own = e.call(SNAM_GET, &args![this]).u32();
    if own != e.call(SNAM_GET, &args![other]).u32() {
        return true;
    }
    let own = typed_call!(FAMILY, 0x0057_fda0, material_text(e, this));
    if own != typed_call!(FAMILY, 0x0057_fda0, material_text(e, other)) {
        return true;
    }
    let own = typed_call!(FAMILY, 0x0057_fed0, spell(e, this));
    if own != typed_call!(FAMILY, 0x0057_fed0, spell(e, other)) {
        return true;
    }
    bytes_differ(
        e,
        at(this, WEATHER_CONTROL),
        at(other, WEATHER_CONTROL),
        0xc,
    )
}

// Typed from 00580060
/// `TESWaterForm::GetDangerous` (Xbox PDB): bit 0 of the flags byte.
pub fn dangerous(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(at(this, FLAGS)) & 1 != 0
}

// Typed from 00580080
/// The noise texture's name length (`0048cee0`), as that call leaves it in `EAX`.
pub fn noise_name_length(e: &mut Engine, this: u32) -> u32 {
    e.call(TEXTURE_NAME_LENGTH, &args![at(this, NOISE_TEXTURE)])
        .u32()
}

// Typed from 005800a0
/// The noise texture's name text, `""` for none (`00408da0`), as that call leaves it in `EAX`.
pub fn noise_name(e: &mut Engine, this: u32) -> u32 {
    e.call(STRING_TEXT_OR_EMPTY, &args![at(this, NOISE_TEXTURE)])
        .u32()
}

// Typed from 005800c0
/// `object` assigned to the `NiPointer` at +0x17C (`0066b0d0`); answers what that call answers.
pub fn set_pointer_17c(e: &mut Engine, this: u32, object: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at(this, POINTER_17C)), Ptr::new(object))
    )
    .addr()
}

// Typed from 005800e0
/// The `NiPointer` at +0x17C assigned to the one at `target` (`006e5cc0`); answers what that call
/// answers.
pub fn copy_pointer_17c(e: &mut Engine, this: u32, target: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(target), Ptr::new(at(this, POINTER_17C)))
    )
}

// Typed from 00580100
/// The alpha as a fraction: the alpha byte divided by the double at `01017a40` (x87, under the
/// running thread's control word), rounded to the `f32` returned.
pub fn alpha_fraction(e: &mut Engine, this: u32) -> f32 {
    let alpha = f64::from(e.mem.u8(at(this, ALPHA)));
    let divisor = e.mem.f64(ALPHA_DIVISOR);
    f32::from_bits(x87_store32(x87_div(alpha, divisor)))
}

/// A new `BGSPlaceableWater`: a block of 0x50 bytes constructed (`004fc1b0`), or 0 when the
/// allocation fails.
fn new_placeable(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, PLACEABLE_SIZE)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    e.call(PLACEABLE_CONSTRUCT, &args![block]).u32()
}

/// The placeable water's name: `text` copied into a stack buffer of `size` bytes (0x104 of them
/// passed on), given to its slot 0x134. The placeable is read again from `slot` for the call.
fn name_placeable(e: &mut Engine, slot: u32, size: u32, text: u32) {
    e.with_stack(size, |e, name| {
        e.call(STRING_COPY, &args![name, NAME_SIZE, text]);
        let placeable = e.mem.u32(slot);
        e.vcall(placeable, SLOT_SET_EDITOR_ID, &args![name]);
    });
}

// Typed from 00580130
/// `TESWaterForm::GetPlaceableAutoWater` (Xbox PDB): the automatic `BGSPlaceableWater` (+0x180),
/// made on the first call: allocated and constructed, made temporary, its flags set (`004fc450`
/// on, 0x400 on, `004fc3a0` on, 0x10 and 0x20 on), named "PlaceableAutoWater" (a 0x10C-byte
/// buffer) and given this water form (`00589f50`). Each step reads the member again.
pub fn placeable_auto_water(e: &mut Engine, this: u32) -> u32 {
    let slot = at(this, PLACEABLE_AUTO);
    if e.mem.u32(slot) == 0 {
        let water = new_placeable(e);
        e.mem.set_u32(slot, water);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, p));
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C450, &args![p, 1u32]);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_0310, placeable_flag_400(e, p, 1));
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C3A0, &args![p, 1u32]);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_02d0, placeable_flag_10(e, p, 1));
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_02f0, placeable_flag_20(e, p, 1));
        name_placeable(e, slot, 0x10c, PLACEABLE_AUTO_NAME);
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_WATER, &args![p, this]);
    }
    e.mem.u32(slot)
}

// Typed from 005802d0
/// The placeable water's flag 0x10 set or cleared (`004fc990`).
pub fn placeable_flag_10(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x10u32, on]);
}

// Typed from 005802f0
/// The placeable water's flag 0x20 set or cleared (`004fc990`).
pub fn placeable_flag_20(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x20u32, on]);
}

// Typed from 00580310
/// The placeable water's flag 0x400 set or cleared (`004fc990`); answers what that call leaves in
/// `EAX`.
pub fn placeable_flag_400(e: &mut Engine, this: u32, on: u8) -> u32 {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x400u32, on]).u32()
}

// Typed from 00580330
/// `TESWaterForm::GetPlaceableLODWater` (Xbox PDB): the LOD `BGSPlaceableWater` (+0x184), made on
/// the first call: allocated and constructed, made temporary, its flags set (0x8000000 on,
/// `004fc360` on, `004fc3e0` off, 0x2 off, `004fc380` off, `004fc3a0` on, 0x10 on, 0x20 off,
/// `004fc3c0` on, 0x80 off, 0x100 off), named "PlaceableLODWater" (a 0x104-byte buffer) and given
/// this water form (`00589f50`). Each step reads the member again.
pub fn placeable_lod_water(e: &mut Engine, this: u32) -> u32 {
    let slot = at(this, PLACEABLE_LOD);
    if e.mem.u32(slot) == 0 {
        let water = new_placeable(e);
        e.mem.set_u32(slot, water);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, p));
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_05a0, placeable_flag_8000000(e, p, 1));
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C360, &args![p, true]);
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C3E0, &args![p, false]);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_0540, placeable_flag_2(e, p, 0));
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C380, &args![p, false]);
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C3A0, &args![p, true]);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_02d0, placeable_flag_10(e, p, 1));
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_02f0, placeable_flag_20(e, p, 0));
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_C3C0, &args![p, true]);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_0560, placeable_flag_80(e, p, 0));
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0058_0580, placeable_flag_100(e, p, 0));
        name_placeable(e, slot, NAME_SIZE, PLACEABLE_LOD_NAME);
        let p = e.mem.u32(slot);
        e.call(PLACEABLE_SET_WATER, &args![p, this]);
    }
    e.mem.u32(slot)
}

// Typed from 00580540
/// The placeable water's flag 0x2 set or cleared (`004fc990`).
pub fn placeable_flag_2(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x2u32, on]);
}

// Typed from 00580560
/// The placeable water's flag 0x80 set or cleared (`004fc990`).
pub fn placeable_flag_80(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x80u32, on]);
}

// Typed from 00580580
/// The placeable water's flag 0x100 set or cleared (`004fc990`).
pub fn placeable_flag_100(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x100u32, on]);
}

// Typed from 005805a0
/// The placeable water's flag 0x8000000 set or cleared (`004fc990`).
pub fn placeable_flag_8000000(e: &mut Engine, this: u32, on: u8) {
    e.call(PLACEABLE_SET_FLAG, &args![this, 0x0800_0000u32, on]);
}
