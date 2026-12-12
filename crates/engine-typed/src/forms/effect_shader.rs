//! `TESEffectShader`'s unit (`00505c40` to `00507c90`): the form's constructor, start values,
//! `Load`, save, copy and compare, its shader data's constructor, defaults and byte swap, its
//! textures and flag test, the particle shader's set-up, start and stop, the texture effect data it
//! makes, the texture shader's start and stop over a scene graph, and the particle shader
//! property's setters that the unit holds.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`, the setters the particle shader set-up shares with other
//! classes too (the same bodies at the same addresses, `006e4ef0` among them). The one-line bodies
//! `TESForm`'s functions do in place are done in place here too: the file's chunk size and
//! byte-swap byte, the record writer's big-endian byte. Called by address: what has no native body
//! and `004f15a0` (JIP LN may replace it). Virtual calls stay virtual. A word the exe reads twice
//! with nothing between that could change it is read once.
//!
//! Floats: moved words go through `FLD`/`FSTP` as in the exe, which quiets a signalling NaN; the
//! colours over 255, `Load`'s scale and the radius are the exe's x87 arithmetic, each stored as the
//! `f32` the exe stores; the counts become floats through `FILD`; the texture effect data's +0x70
//! is the exe's truncating `FISTP`.

use super::{tesform, FAMILY};
use crate::{ai, cell_refs, crt, dispatch, extra_data, pathing, scene, scripts};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    X87Ext,
};
use engine_core::{args, typed_call, Engine, Ptr};

// ---- the form ----
/// `TESEffectShader`'s vtable and form type.
const VTABLE: u32 = 0x0102_685c;
const FORM_TYPE: u8 = 0x4f;
/// The shader data (+0x18, 0x134 bytes) and its form (+0x10c, saved as its id).
const DATA: u32 = 0x18;
const DATA_SIZE: u32 = 0x134;
const DATA_FORM: u32 = 0x10c;
/// The three textures: fill (`ICON`), particle (`ICO2`) and holes (`NAM7`).
const FILL_TEXTURE: u32 = 0x14c;
const PARTICLE_TEXTURE: u32 = 0x158;
const HOLES_TEXTURE: u32 = 0x164;
/// The form's slots: +0x18 (`00483710` in this class's vtable), the bound's load, the editor id's
/// set.
const SLOT_18: u32 = 0x18;
const SLOT_LOAD_BOUND: u32 = 0xe0;
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// A texture's slots: its copy from another, its compare with another.
const SLOT_TEXTURE_COPY: u32 = 8;
const SLOT_TEXTURE_COMPARE: u32 = 0xc;
/// `TESTexture`'s constructor (`ECX`).
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
/// The form type's setter (`ECX` = the form: the type; JIP LN may replace it).
const SET_FORM_TYPE: u32 = 0x004f_15a0;

// ---- `Load` ----
/// The file: the record's form type, the chunk's tag, the next chunk, chunk data of at most a size.
/// Done in place, as `TESForm`'s functions do them: the chunk's size (`00401660`, +0x25c) and
/// whether its data needs swapping (`00401680`, the byte at +0x299).
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
/// `TESTexture::LoadTextureChunk` (cdecl: the texture, the file).
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
/// The editor id's buffer reads at most this many bytes.
const EDITOR_ID_MAX: u32 = 0x200;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_ICON: u32 = 0x4e4f_4349;
const SIG_ICO2: u32 = 0x324f_4349;
const SIG_NAM7: u32 = 0x374d_414e;
const SIG_DATA: u32 = 0x4154_4144;
/// The two scales `Load` checks (data +0x7c and +0x80), the doubles 1.0 and 0.0 they are compared
/// with, and the count (`00ba52d0`) one in (0, 1] is multiplied by.
const SCALES: [u32; 2] = [0x94, 0x98];
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const SCALE_COUNT: u32 = 0x00ba_52d0;

// ---- the save ----
/// A texture's name length and text (`""` when it has none), and `TESTexture::Save` (a chunk tag).
const TEXTURE_NAME_LENGTH: u32 = 0x0048_cee0;
const STRING_TEXT_OR_EMPTY: u32 = 0x0040_8da0;
const TEXTURE_SAVE: u32 = 0x0048_e370;
/// Whether the record writer swaps what it saves (`00401500`'s byte, done in place).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The word swap (cdecl: the word's address, a byte the body never reads).
const SWAP_WORD: u32 = 0x0040_1080;
/// The data's word the swap leaves alone: the form, which the save writes as an id.
const NOT_SWAPPED: u32 = 0xf4;

// ---- the copy and compare ----
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_EFFECT_SHADER: u32 = 0x0118_3918;

// ---- the particle shader ----
/// The particle shader property's float setters with no native body (`thiscall`, one float), named
/// by the offset each stores at.
const SET_7C: u32 = 0x0058_4150;
const SET_84: u32 = 0x0051_b8c0;
const SET_8C: u32 = 0x0081_0550;
const SET_A8: u32 = 0x0050_75f0;
const SET_B0: u32 = 0x0050_7610;
const SET_134: u32 = 0x0050_7780;
const SET_138: u32 = 0x005f_9b10;
const SET_148: u32 = 0x0050_77a0;
const SET_C0: u32 = 0x0050_76c0;
const SET_F8: u32 = 0x0073_3fd0;
const SET_FC: u32 = 0x0050_7700;
/// The form's setter of its data form (`00505e50`).
const SET_DATA_FORM: u32 = 0x0050_5e50;
/// `ParticleShader::Start` and `Stop` (cdecl, two words) and
/// `ParticleShaderProperty::InitParticleData` (`thiscall`, a float).
const PARTICLE_SHADER_START: u32 = 0x00ba_68d0;
const PARTICLE_SHADER_STOP: u32 = 0x00ba_6290;
const PARTICLE_INIT_DATA: u32 = 0x00ba_6e00;
/// 255.0 (`float`), the colour bytes' divisor.
const FLOAT_255: u32 = 0x0102_3cd8;

// ---- the texture effect data ----
/// The block's size and constructor.
const EFFECT_DATA_SIZE: u32 = 0x74;
const EFFECT_DATA_CONSTRUCT: u32 = 0x00b6_68b0;
/// The shader's getters by address: the second colour word (`0068a830`, +0x50) and the words at
/// +0x74 (`004fd3a0`) and +0x24 (`0059bb30`).
const SECOND_COLOR: u32 = 0x0068_a830;
const WORD_AT_74: u32 = 0x004f_d3a0;
const WORD_AT_24: u32 = 0x0059_bb30;
/// -1.0 (`double`), added to the second colour's red, green and blue under flag 0x10.
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;

// ---- the texture shader ----
/// A node's slots: whether it is a geometry, its children.
const SLOT_GEOMETRY: u32 = 0x18;
const SLOT_CHILDREN: u32 = 0xc;
/// The property kinds asked for: the texturing property and the shader property.
const TEXTURING_PROPERTY: i32 = 2;
const SHADER_PROPERTY: i32 = 3;
/// The lighting shader kinds (signed, 8 to 12).
const LIGHTING_FIRST: i32 = 8;
const LIGHTING_LAST: i32 = 0xc;
/// A string's text (`0043b1b0`), the text compare (cdecl), `"skin"`.
const STRING_TEXT: u32 = 0x0043_b1b0;
const TEXT_COMPARE: u32 = 0x0040_8b20;
const TEXT_SKIN: u32 = 0x0102_0490;
/// `BSShaderPPLightingProperty::SetTextureEffectData` (one word) and its getter.
const SET_TEXTURE_EFFECT_DATA: u32 = 0x00b6_75c0;
const TEXTURE_EFFECT_DATA: u32 = 0x0050_7d80;

/// The shader data's start values, in the exe's order.
enum Store {
    Byte(u32, u8),
    Word(u32, u32),
    /// `FLD1`/`FSTP`.
    One(u32),
    /// `FLDZ`/`FSTP`.
    Zero(u32),
    /// `FLD`/`FSTP` of the float at an address: a signalling NaN comes out quiet.
    Global(u32, u32),
    /// The three words of a point made on the stack (`00416870`) from three zeros.
    Point(u32),
}

const DEFAULTS: [Store; 72] = [
    Store::Byte(0x0, 0),
    Store::Word(0x4, 5),
    Store::Word(0x8, 1),
    Store::Word(0xc, 3),
    Store::Word(0x10, 0),
    Store::Zero(0x14),
    Store::Zero(0x18),
    Store::Zero(0x1c),
    Store::Zero(0x20),
    Store::Zero(0x24),
    Store::One(0x28),
    Store::Zero(0x2c),
    Store::Zero(0x30),
    Store::One(0x34),
    Store::Word(0x38, 0),
    Store::Zero(0x3c),
    Store::Zero(0x40),
    Store::Zero(0x44),
    Store::Zero(0x48),
    Store::Zero(0x4c),
    Store::One(0x50),
    Store::Word(0x5c, 6),
    Store::One(0x54),
    Store::One(0x58),
    Store::Word(0x60, 5),
    Store::Word(0x6c, 6),
    Store::Word(0x64, 1),
    Store::Word(0x68, 4),
    Store::Zero(0x70),
    Store::Zero(0x74),
    Store::Zero(0x78),
    Store::One(0x7c),
    Store::One(0x80),
    Store::One(0x84),
    Store::Zero(0x88),
    Store::Zero(0x8c),
    Store::Zero(0x90),
    Store::Point(0x94),
    Store::Point(0xa0),
    Store::One(0xac),
    Store::One(0xb0),
    Store::Zero(0xb4),
    Store::One(0xb8),
    Store::Word(0xbc, 0x00ff_ffff),
    Store::Word(0xc0, 0x00ff_ffff),
    Store::Word(0xc4, 0x00ff_ffff),
    Store::One(0xc8),
    Store::One(0xcc),
    Store::One(0xd0),
    Store::Zero(0xd4),
    Store::Global(0xd8, 0x0101_6248),
    Store::One(0xdc),
    Store::Zero(0xe0),
    Store::Zero(0xe4),
    Store::Zero(0xe8),
    Store::Zero(0xec),
    Store::Zero(0xf0),
    Store::Zero(0xf8),
    Store::Global(0xfc, 0x0101_7b78),
    Store::Global(0x100, FLOAT_255),
    Store::Zero(0x104),
    Store::Zero(0x108),
    Store::Word(0x10c, 0x00ff_ffff),
    Store::Zero(0x110),
    Store::Word(0x114, 1),
    Store::Word(0x118, 1),
    Store::One(0x11c),
    Store::One(0x120),
    Store::One(0x124),
    Store::One(0x128),
    Store::One(0x12c),
    Store::One(0x130),
];

/// The float word at `at` as `FLD`/`FSTP` move it: a signalling NaN comes out quiet.
fn float_word(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// The same, as the `float` a native setter takes.
fn float_at(e: &Engine, at: u32) -> f32 {
    f32::from_bits(float_word(e, at))
}

/// The shader data of a form (`00500940`: +0x18).
fn data_of(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(form))
    )
}

/// `__RTDynamicCast(form, 0, TESForm, TESEffectShader, 0)`.
fn cast(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, TYPE_TES_FORM, TYPE_TES_EFFECT_SHADER, 0u32)
    )
}

/// The `NiPointer` at `at` set to `object` (`0066b0d0`).
fn pointer_assign(e: &mut Engine, at: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::new(object))
    );
}

/// The four words at `at`.
fn four_words(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 0xc].map(|offset| e.mem.u32(at.wrapping_add(offset)))
}

/// `words` stored at `at`.
fn store_words(e: &mut Engine, at: u32, words: &[u32]) {
    for (offset, word) in (0u32..).step_by(4).zip(words) {
        e.mem.set_u32(at.wrapping_add(offset), *word);
    }
}

// Typed from 00505c40
/// `TESEffectShader::TESEffectShader` (Xbox PDB, `thiscall`): `TESForm`'s constructor, the vtable,
/// the shader data's constructor, the three textures', the form type 0x4f and the start values
/// (`00505db0`). Answers `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this));
    e.mem.set_u32(this, VTABLE);
    typed_call!(
        FAMILY,
        0x0050_64d0,
        data_construct(e, this.wrapping_add(DATA))
    );
    for texture in [FILL_TEXTURE, PARTICLE_TEXTURE, HOLES_TEXTURE] {
        e.call(TEXTURE_CONSTRUCT, &args![this.wrapping_add(texture)]);
    }
    e.call(SET_FORM_TYPE, &args![this, u32::from(FORM_TYPE)]);
    typed_call!(FAMILY, 0x0050_5db0, init_values(e, this));
    this
}

// Typed from 00505db0
/// The form's `InitializeData` (vtable slot +0x14, `thiscall`): the shader data's defaults.
pub fn init_values(e: &mut Engine, this: u32) {
    let data = data_of(e, this);
    typed_call!(FAMILY, 0x0050_6510, data_defaults(e, data));
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &Engine, file: u32) -> bool {
    e.mem.u8(file.wrapping_add(FILE_SWAPPED_AT)) != 0
}

/// A scale at `at`: in (0, 1] (`FCOMP` with the doubles, a NaN failing both) it becomes the count
/// (`FILD qword` of the zero-extended word) times itself, stored as a `float`.
fn scale_by_count(e: &mut Engine, at: u32) {
    let at_most_one = x87_m32(e.mem.u32(at)) <= e.mem.f64(DOUBLE_ONE);
    if !at_most_one || x87_m32(e.mem.u32(at)) <= e.mem.f64(DOUBLE_ZERO) {
        return;
    }
    let count = e.call(SCALE_COUNT, &args![]).u32();
    let product = x87_mul(f64::from(count), x87_m32(e.mem.u32(at)));
    e.mem.set_u32(at, x87_store32(product));
}

// Typed from 00505e70
/// `TESEffectShader::Load` (Xbox PDB, `thiscall`, the file): false for a record that is not an
/// effect shader. Else the form's slot +0x18, `TESForm::LoadForm`, flag 8 cleared, then each
/// chunk until the tag is 0 or the next chunk fails: `EDID` (a stack buffer of the chunk's size,
/// read with at most 0x200 bytes, to slot +0x134), `OBND` (slot +0xe0), `ICON`, `ICO2` and `NAM7`
/// (the textures), `DATA` (the shader data through `TESForm::LoadData`, swapped before and after
/// when the file needs it). Then the two scales, and true.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if e.call(GET_TES_FORM, &args![file]).u8() != FORM_TYPE {
        return false;
    }
    e.vcall(this, SLOT_18, &args![]);
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            SIG_EDID => {
                let size = e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE_AT));
                e.with_stack(size, |e, name| {
                    e.call(GET_CHUNK_DATA, &args![file, name, EDITOR_ID_MAX]);
                    e.vcall(this, SLOT_SET_EDITOR_ID, &args![name]);
                });
            }
            SIG_OBND => {
                e.vcall(this, SLOT_LOAD_BOUND, &args![file]);
            }
            SIG_ICON | SIG_ICO2 | SIG_NAM7 => {
                let texture = match chunk {
                    SIG_ICON => FILL_TEXTURE,
                    SIG_ICO2 => PARTICLE_TEXTURE,
                    _ => HOLES_TEXTURE,
                };
                e.call(LOAD_TEXTURE_CHUNK, &args![this.wrapping_add(texture), file]);
            }
            SIG_DATA => {
                let data = this.wrapping_add(DATA);
                if file_swaps(e, file) {
                    typed_call!(FAMILY, 0x0050_6850, data_swap(e, data));
                }
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, this, file, data, 0x134)
                );
                if file_swaps(e, file) {
                    typed_call!(FAMILY, 0x0050_6850, data_swap(e, data));
                }
            }
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    for scale in SCALES {
        scale_by_count(e, this.wrapping_add(scale));
    }
    true
}

// Typed from 005060f0
/// The form's save (`thiscall`): `StartForm`; each texture's chunk (its text and terminating zero
/// through `AddChunkArray` when its name is empty, else `TESTexture::Save`); the data form
/// replaced by its id (0 for none) while the shader data is saved (swapped before and after when
/// the record writer swaps), then put back; `CloseForm`.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    for (offset, tag) in [
        (FILL_TEXTURE, SIG_ICON),
        (PARTICLE_TEXTURE, SIG_ICO2),
        (HOLES_TEXTURE, SIG_NAM7),
    ] {
        let texture = this.wrapping_add(offset);
        if e.call(TEXTURE_NAME_LENGTH, &args![texture]).u32() == 0 {
            let size = e
                .call(TEXTURE_NAME_LENGTH, &args![texture])
                .u32()
                .wrapping_add(1);
            let text = e.call(STRING_TEXT_OR_EMPTY, &args![texture]).u32();
            typed_call!(
                FAMILY,
                0x0048_56f0,
                tesform::add_chunk_array(e, tag, text, size)
            );
        } else {
            e.call(TEXTURE_SAVE, &args![texture, tag]);
        }
    }
    let at = this.wrapping_add(DATA_FORM);
    let form = e.mem.u32(at);
    let id = if form == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    };
    e.mem.set_u32(at, id);
    let data = this.wrapping_add(DATA);
    if e.mem.u8(BIG_ENDIAN) != 0 {
        typed_call!(FAMILY, 0x0050_6850, data_swap(e, data));
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, this, data, DATA_SIZE)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        typed_call!(FAMILY, 0x0050_6850, data_swap(e, data));
    }
    e.mem.set_u32(at, form);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

/// The other shader's texture at `at` (`00506370`, `00506390`, `005063b0`).
fn texture_of(e: &mut Engine, source: u32, at: u32) -> u32 {
    match at {
        FILL_TEXTURE => typed_call!(FAMILY, 0x0050_6370, fill_texture(e, source)),
        PARTICLE_TEXTURE => typed_call!(FAMILY, 0x0050_6390, particle_texture(e, source)),
        _ => typed_call!(FAMILY, 0x0050_63b0, holes_texture(e, source)),
    }
}

// Typed from 005062a0
/// The form's copy (`thiscall`, the other form): nothing unless the other is an effect shader;
/// else its components, its shader data (0x134 bytes, `00401460`) and each texture (the texture's
/// slot +8 with the other's).
pub fn copy(e: &mut Engine, this: u32, other: u32) {
    let source = cast(e, other);
    if source == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this, source)
    );
    let from = data_of(e, source);
    let to = data_of(e, this);
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), DATA_SIZE)
    );
    for at in [FILL_TEXTURE, PARTICLE_TEXTURE, HOLES_TEXTURE] {
        let texture = texture_of(e, source, at);
        e.vcall(this.wrapping_add(at), SLOT_TEXTURE_COPY, &args![texture]);
    }
}

// Typed from 00506370
/// The fill texture (+0x14c, `thiscall`).
pub fn fill_texture(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(FILL_TEXTURE)
}

// Typed from 00506390
/// The particle texture (+0x158, `thiscall`).
pub fn particle_texture(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(PARTICLE_TEXTURE)
}

// Typed from 005063b0
/// The holes texture (+0x164, `thiscall`).
pub fn holes_texture(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(HOLES_TEXTURE)
}

// Typed from 005063d0
/// The form's compare (`thiscall`, the other form): true (they differ) when the other is not an
/// effect shader, when `CompareAllComponents` says so, when a texture's slot +0xc with the other's
/// does, else when the shader data's 0x134 bytes differ (`memcmp`).
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let source = cast(e, other);
    if source == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this, source)
    ) != 0
    {
        return true;
    }
    for at in [FILL_TEXTURE, PARTICLE_TEXTURE, HOLES_TEXTURE] {
        let texture = texture_of(e, source, at);
        if e.vcall(this.wrapping_add(at), SLOT_TEXTURE_COMPARE, &args![texture])
            .bool()
        {
            return true;
        }
    }
    let theirs = data_of(e, source);
    typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, this.wrapping_add(DATA), theirs, DATA_SIZE)
    ) != 0
}

// Typed from 005064d0
/// The shader data's constructor (`thiscall`): the two points' empty constructors (`006815c0` at
/// +0x94 and +0xa0), then the defaults. Answers `this`.
pub fn data_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.wrapping_add(0x94))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.wrapping_add(0xa0))
    );
    typed_call!(FAMILY, 0x0050_6510, data_defaults(e, this));
    this
}

// Typed from 00506510
/// The shader data's defaults (`thiscall`), in the exe's order: the flag byte cleared, the modes,
/// the floats (0.0, 1.0 or a copy of a float global), the two points (zeros, through a point made
/// on the stack), the white colour words and the counts. The word at +0xf4 is left as it is.
pub fn data_defaults(e: &mut Engine, this: u32) {
    for store in &DEFAULTS {
        match *store {
            Store::Byte(offset, value) => e.mem.set_u8(this.wrapping_add(offset), value),
            Store::Word(offset, value) => e.mem.set_u32(this.wrapping_add(offset), value),
            Store::One(offset) => e.mem.set_u32(this.wrapping_add(offset), x87_store32(1.0)),
            Store::Zero(offset) => e.mem.set_u32(this.wrapping_add(offset), x87_store32(0.0)),
            Store::Global(offset, global) => {
                let bits = float_word(e, global);
                e.mem.set_u32(this.wrapping_add(offset), bits);
            }
            Store::Point(offset) => {
                let zero = x87_store32(0.0);
                e.with_stack(0xc, |e, point| {
                    let made = typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, point, zero, zero, zero)
                    );
                    let words = [0, 4, 8].map(|word| e.mem.u32(made.wrapping_add(word)));
                    store_words(e, this.wrapping_add(offset), &words);
                });
            }
        }
    }
}

// Typed from 00506850
/// The shader data's byte swap (`thiscall`): each word from +4 to +0x130 (`00401080`), but the
/// data form's at +0xf4.
pub fn data_swap(e: &mut Engine, this: u32) {
    for offset in (4..=0x130).step_by(4) {
        if offset != NOT_SWAPPED {
            e.call(SWAP_WORD, &args![this.wrapping_add(offset), 0u32]);
        }
    }
}

// Typed from 00507040
/// Whether the shader data's flag byte has a bit of `mask` (`thiscall`).
pub fn has_flag(e: &mut Engine, this: u32, mask: u32) -> bool {
    let data = data_of(e, this);
    u32::from(e.mem.u8(data)) & mask != 0
}

/// A colour word's low, second and third bytes made into a colour on the stack at `scratch`
/// (`NiColorA`'s constructor, alpha 0.0), each divided by 255 into `out` (`005074e0`). Answers
/// `out`.
fn color_from_bytes(e: &mut Engine, color: u32, scratch: u32, out: u32) -> u32 {
    let divisor = float_at(e, FLOAT_255);
    let [red, green, blue, _] = color.to_le_bytes();
    let made = typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(
            e,
            scratch,
            f32::from(red),
            f32::from(green),
            f32::from(blue),
            0.0
        )
    );
    typed_call!(FAMILY, 0x0050_74e0, color_divide(e, made, out, divisor))
}

// Typed from 00507060
/// `TESEffectShader::SetupParticleShader` (Xbox PDB, `thiscall`, the particle shader property and
/// a word): hands it the shader's settings, in the exe's order: the word (+0x118); the floats at
/// +0x9c, +0xa0, +0xa4, +0xa8, +0xf8; the triples at +0xac and +0xb8; the floats at +0xfc to +0x108;
/// the words at +0x12c and +0x130 as floats; the float at +0x128; three colours from the colour
/// words at +0xd4, +0xd8 and +0xdc (bytes over 255) with the alphas at +0xe0, +0xe4 and +0xe8; the
/// floats at +0xec, +0xf0, +0xf4 and +0xc4 to +0xd0; the words at +0x78, +0x84, +0x7c and +0x80.
pub fn setup_particle_shader(e: &mut Engine, this: u32, target: u32, word: u32) {
    typed_call!(FAMILY, 0x0050_7550, set_pointer_118(e, target, word));
    let value = float_word(e, this.wrapping_add(0x9c));
    e.call(SET_7C, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0xa0));
    typed_call!(FAMILY, 0x0050_7570, set_float_80(e, target, value));
    let value = float_word(e, this.wrapping_add(0xa4));
    e.call(SET_84, &args![target, value]);
    let value = float_word(e, this.wrapping_add(0xa8));
    e.call(SET_8C, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0xf8));
    typed_call!(
        pathing::FAMILY,
        0x006e_29d0,
        pathing::requests::set_smoothing_randomness(e, Ptr::new(target), value)
    );
    let [x, y, z, _] = four_words(e, this.wrapping_add(0xac));
    typed_call!(FAMILY, 0x0050_7590, set_point_90(e, target, x, y, z));
    let [x, y, z, _] = four_words(e, this.wrapping_add(0xb8));
    typed_call!(FAMILY, 0x0050_75c0, set_point_9c(e, target, x, y, z));
    let value = float_word(e, this.wrapping_add(0xfc));
    e.call(SET_A8, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0x100));
    typed_call!(
        ai::FAMILY,
        0x0093_14d0,
        ai::mobile_object::set_float_ac(e, Ptr::new(target), value)
    );
    let value = float_word(e, this.wrapping_add(0x104));
    e.call(SET_B0, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0x108));
    typed_call!(
        pathing::FAMILY,
        0x006e_5ee0,
        pathing::requests::opt_set_max(e, Ptr::new(target), value)
    );
    // `FILD qword` of the zero-extended word, `FSTP float`.
    let value = x87_store32(f64::from(e.mem.u32(this.wrapping_add(0x12c))));
    e.call(SET_134, &args![target, value]);
    let value = x87_store32(f64::from(e.mem.u32(this.wrapping_add(0x130))));
    e.call(SET_138, &args![target, value]);
    let value = float_word(e, this.wrapping_add(0x128));
    e.call(SET_148, &args![target, value]);
    e.with_stack(0x60, |e, locals| {
        // Three colours made, then the three divided.
        let scratch = locals.addr();
        let out = scratch.wrapping_add(0x30);
        for k in 0..3u32 {
            let color = e.mem.u32(this.wrapping_add(0xd4 + 4 * k));
            color_from_bytes(
                e,
                color,
                scratch.wrapping_add(0x10 * k),
                out.wrapping_add(0x10 * k),
            );
        }
        for k in 0..3u32 {
            let alpha = float_word(e, this.wrapping_add(0xe0 + 4 * k));
            e.mem.set_u32(out.wrapping_add(0x10 * k + 0xc), alpha);
        }
        let [r, g, b, a] = four_words(e, out);
        typed_call!(FAMILY, 0x0050_7630, set_color_c4(e, target, r, g, b, a));
        let [r, g, b, a] = four_words(e, out.wrapping_add(0x10));
        typed_call!(FAMILY, 0x0050_7660, set_color_d4(e, target, r, g, b, a));
        let [r, g, b, a] = four_words(e, out.wrapping_add(0x20));
        typed_call!(FAMILY, 0x0050_7690, set_color_e4(e, target, r, g, b, a));
    });
    let value = float_at(e, this.wrapping_add(0xec));
    typed_call!(
        pathing::FAMILY,
        0x006e_4ef0,
        pathing::covered_move::set_height_4ef0(e, Ptr::new(target), value)
    );
    let value = float_at(e, this.wrapping_add(0xf0));
    typed_call!(
        pathing::FAMILY,
        0x006e_4320,
        pathing::cover_request::set_max_cover_distance(e, Ptr::new(target), value)
    );
    let value = float_word(e, this.wrapping_add(0xf4));
    e.call(SET_C0, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0xc4));
    typed_call!(FAMILY, 0x0050_76e0, set_float_f4(e, target, value));
    let value = float_word(e, this.wrapping_add(0xc8));
    e.call(SET_F8, &args![target, value]);
    let value = float_word(e, this.wrapping_add(0xcc));
    e.call(SET_FC, &args![target, value]);
    let value = float_at(e, this.wrapping_add(0xd0));
    typed_call!(FAMILY, 0x0050_7720, set_float_100(e, target, value));
    let value = e.mem.u32(this.wrapping_add(0x78));
    typed_call!(
        pathing::FAMILY,
        0x006d_30e0,
        pathing::pathfind_cover::set_cover_search_info(e, Ptr::new(target), value)
    );
    let value = e.mem.u32(this.wrapping_add(0x84));
    e.call(SET_DATA_FORM, &args![target, value]);
    let value = e.mem.u32(this.wrapping_add(0x7c));
    typed_call!(FAMILY, 0x0050_7740, set_word_110(e, target, value));
    let value = e.mem.u32(this.wrapping_add(0x80));
    typed_call!(FAMILY, 0x0050_7760, set_word_114(e, target, value));
}

// Typed from 005074e0
/// A colour's four floats each divided by `divisor` (`FDIV float`, one store each) into `out`
/// (`thiscall`). Answers `out`.
pub fn color_divide(e: &mut Engine, this: u32, out: u32, divisor: f32) -> u32 {
    let parts = four_words(e, this)
        .map(|bits| x87_store32(x87_div(x87_load32(bits), x87_m32(divisor.to_bits()))));
    store_words(e, out, &parts);
    out
}

// Typed from 00507550
/// The `NiPointer` at +0x118 set to `object` (`thiscall`).
pub fn set_pointer_118(e: &mut Engine, this: u32, object: u32) {
    pointer_assign(e, this.wrapping_add(0x118), object);
}

// Typed from 00507570
/// The float at +0x80 set, quieted (`thiscall`).
pub fn set_float_80(e: &mut Engine, this: u32, value: f32) {
    e.mem
        .set_u32(this.wrapping_add(0x80), x87_quiet_bits(value.to_bits()));
}

// Typed from 00507590
/// The three words at +0x90 set (`thiscall`).
pub fn set_point_90(e: &mut Engine, this: u32, x: u32, y: u32, z: u32) {
    store_words(e, this.wrapping_add(0x90), &[x, y, z]);
}

// Typed from 005075c0
/// The three words at +0x9c set (`thiscall`).
pub fn set_point_9c(e: &mut Engine, this: u32, x: u32, y: u32, z: u32) {
    store_words(e, this.wrapping_add(0x9c), &[x, y, z]);
}

// Typed from 00507630
/// The four words at +0xc4 set (`thiscall`).
pub fn set_color_c4(e: &mut Engine, this: u32, r: u32, g: u32, b: u32, a: u32) {
    store_words(e, this.wrapping_add(0xc4), &[r, g, b, a]);
}

// Typed from 00507660
/// The four words at +0xd4 set (`thiscall`).
pub fn set_color_d4(e: &mut Engine, this: u32, r: u32, g: u32, b: u32, a: u32) {
    store_words(e, this.wrapping_add(0xd4), &[r, g, b, a]);
}

// Typed from 00507690
/// The four words at +0xe4 set (`thiscall`).
pub fn set_color_e4(e: &mut Engine, this: u32, r: u32, g: u32, b: u32, a: u32) {
    store_words(e, this.wrapping_add(0xe4), &[r, g, b, a]);
}

// Typed from 005076e0
/// The float at +0xf4 set, quieted (`thiscall`).
pub fn set_float_f4(e: &mut Engine, this: u32, value: f32) {
    e.mem
        .set_u32(this.wrapping_add(0xf4), x87_quiet_bits(value.to_bits()));
}

// Typed from 00507720
/// The float at +0x100 set, quieted (`thiscall`).
pub fn set_float_100(e: &mut Engine, this: u32, value: f32) {
    e.mem
        .set_u32(this.wrapping_add(0x100), x87_quiet_bits(value.to_bits()));
}

// Typed from 00507740
/// The word at +0x110 set (`thiscall`).
pub fn set_word_110(e: &mut Engine, this: u32, value: u32) {
    e.mem.set_u32(this.wrapping_add(0x110), value);
}

// Typed from 00507760
/// The word at +0x114 set (`thiscall`).
pub fn set_word_114(e: &mut Engine, this: u32, value: u32) {
    e.mem.set_u32(this.wrapping_add(0x114), value);
}

// Typed from 005077c0
/// `TESEffectShader::StartParticleShader` (Xbox PDB, `thiscall`, four words): 0 for a zero `word`;
/// else `ParticleShader::Start(first, second)`, set up with `word`, given `time`
/// (`InitParticleData`). Answers the particle shader.
pub fn start_particle_shader(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    word: u32,
    time: f32,
) -> u32 {
    if word == 0 {
        return 0;
    }
    let shader = e.call(PARTICLE_SHADER_START, &args![first, second]).u32();
    typed_call!(
        FAMILY,
        0x0050_7060,
        setup_particle_shader(e, this, shader, word)
    );
    e.call(
        PARTICLE_INIT_DATA,
        &args![shader, x87_quiet_bits(time.to_bits())],
    );
    shader
}

// Typed from 00507810
/// `TESEffectShader::StopParticleShader` (Xbox PDB, `thiscall`, two words):
/// `ParticleShader::Stop(first, second)`.
pub fn stop_particle_shader(e: &mut Engine, _this: u32, first: u32, second: u32) {
    e.call(PARTICLE_SHADER_STOP, &args![first, second]);
}

// Typed from 00507830
/// The shader's texture effect data (`thiscall`, a node and two objects): a 0x74 byte block
/// (`00aa13e0`, constructed by `00b668b0`, or null), its pointer at +8 cleared; the shader's two
/// colour words (+0x28, +0x50) as colours over 255 at +0x2c and +0x3c; 0.0 at +0x4c and +0x50; the
/// float at +0x4c at +0x54; twice the node's bound's radius at +0x58; the shader's words at +0x1c,
/// +0x74, +0x20 and +0x24 at +0x5c to +0x68; the pointers at +8 and +0x6c set to `first` and
/// `second`; the float at +0x118 truncated at +0x70; and with flag 0x10, the second colour's red,
/// green and blue less one.
/// Answers the block.
pub fn texture_effect_data(e: &mut Engine, this: u32, node: u32, first: u32, second: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, EFFECT_DATA_SIZE)
    );
    let data = if block == 0 {
        0
    } else {
        e.call(EFFECT_DATA_CONSTRUCT, &args![block]).u32()
    };
    let fill = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    let edge = e.call(SECOND_COLOR, &args![this]).u32();
    pointer_assign(e, data.wrapping_add(8), 0);
    e.with_stack(0x40, |e, locals| {
        let scratch = locals.addr();
        let out = scratch.wrapping_add(0x20);
        let made = color_from_bytes(e, fill, scratch, out);
        let words = four_words(e, made);
        store_words(e, data.wrapping_add(0x2c), &words);
        let made = color_from_bytes(e, edge, scratch.wrapping_add(0x10), out.wrapping_add(0x10));
        let words = four_words(e, made);
        store_words(e, data.wrapping_add(0x3c), &words);
    });
    e.mem.set_u32(data.wrapping_add(0x4c), x87_store32(0.0));
    e.mem.set_u32(data.wrapping_add(0x50), x87_store32(0.0));
    let value = typed_call!(FAMILY, 0x0050_7b00, float_at_4c(e, this));
    e.mem.set_u32(data.wrapping_add(0x54), x87_store32(value));
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let radius = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(bound))
    );
    e.mem.set_u32(
        data.wrapping_add(0x58),
        x87_store32(x87_add(radius, radius)),
    );
    let value = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(this))
    );
    e.mem.set_u32(data.wrapping_add(0x5c), value);
    let value = e.call(WORD_AT_74, &args![this]).u32();
    e.mem.set_u32(data.wrapping_add(0x60), value);
    let value = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    e.mem.set_u32(data.wrapping_add(0x64), value);
    let value = e.call(WORD_AT_24, &args![this]).u32();
    e.mem.set_u32(data.wrapping_add(0x68), value);
    pointer_assign(e, data.wrapping_add(8), first);
    pointer_assign(e, data.wrapping_add(0x6c), second);
    let value = typed_call!(FAMILY, 0x0050_7b20, float_at_118(e, this));
    let whole = x87_fistp64_chop(X87Ext::from(value));
    e.mem.set_u32(
        data.wrapping_add(0x70),
        crt::low_word(u64::from_ne_bytes(whole.to_ne_bytes())),
    );
    if typed_call!(FAMILY, 0x0050_7040, has_flag(e, this, 0x10)) {
        let minus_one = e.mem.f64(DOUBLE_MINUS_ONE);
        for offset in [0x3c, 0x40, 0x44] {
            let at = data.wrapping_add(offset);
            let sum = x87_add(x87_load32(e.mem.u32(at)), minus_one);
            e.mem.set_u32(at, x87_store32(sum));
        }
    }
    data
}

// Typed from 00507b00
/// The float at +0x4c as `FLD dword` puts it on the x87 stack, a signalling NaN quieted
/// (`thiscall`; one body for many classes).
pub fn float_at_4c(e: &mut Engine, this: u32) -> f64 {
    x87_load32(e.mem.u32(this.wrapping_add(0x4c)))
}

// Typed from 00507b20
/// The float at +0x118 as `FLD dword` puts it on the x87 stack, a signalling NaN quieted
/// (`thiscall`; one body for many classes).
pub fn float_at_118(e: &mut Engine, this: u32) -> f64 {
    x87_load32(e.mem.u32(this.wrapping_add(0x118)))
}

/// The node's lighting shader property: its shader property when that property's word at +0x1c
/// (`00441110`, read twice) is 8 to 12 (signed), else 0.
fn lighting_property(e: &mut Engine, node: u32) -> u32 {
    let property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, node, SHADER_PROPERTY)
    );
    if property == 0 {
        return 0;
    }
    let kind = |e: &mut Engine| -> i32 {
        let word = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(property))
        );
        i32::from_ne_bytes(word.to_ne_bytes())
    };
    if kind(e) >= LIGHTING_FIRST && kind(e) <= LIGHTING_LAST {
        property
    } else {
        0
    }
}

/// The texturing property's name (`00413f40` then `0043b1b0`).
fn texturing_name(e: &mut Engine, property: u32) -> u32 {
    let holder = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, property)
    );
    e.call(STRING_TEXT, &args![holder]).u32()
}

/// A node's children (slot +0xc) with `visit` on each, while the index is below their count.
fn each_child(e: &mut Engine, node: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    let children = e.vcall(node, SLOT_CHILDREN, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0043_b480,
            dispatch::scene::child_count(e, Ptr::new(children))
        ))
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, Ptr::new(children), index)
        );
        visit(e, child.addr());
        index = index.wrapping_add(1);
    }
}

// Typed from 00507b40
/// `TESEffectShader::StartTextureShader` (Xbox PDB, `thiscall`, a node and the effect data):
/// nothing for no node. A geometry (slot +0x18) with a lighting shader property has its texture
/// effect data set, unless flag 0x20 is set and its texturing property's name is empty or not
/// `"skin"`; any other node has each child done the same way.
pub fn start_texture_shader(e: &mut Engine, this: u32, node: u32, data: u32) {
    if node == 0 {
        return;
    }
    if e.vcall(node, SLOT_GEOMETRY, &args![]).u32() == 0 {
        each_child(e, node, |e, child| {
            typed_call!(
                FAMILY,
                0x0050_7b40,
                start_texture_shader(e, this, child, data)
            );
        });
        return;
    }
    let property = lighting_property(e, node);
    if property == 0 {
        return;
    }
    let mut apply = true;
    if typed_call!(FAMILY, 0x0050_7040, has_flag(e, this, 0x20)) {
        let texturing = typed_call!(
            cell_refs::FAMILY,
            0x00a5_9d30,
            cell_refs::scenegraph::get_property(e, node, TEXTURING_PROPERTY)
        );
        if texturing_name(e, texturing) == 0 {
            apply = false;
        } else {
            let name = texturing_name(e, texturing);
            if e.call(TEXT_COMPARE, &args![name, TEXT_SKIN]).u32() != 0 {
                apply = false;
            }
        }
    }
    if apply {
        e.call(SET_TEXTURE_EFFECT_DATA, &args![property, data]);
    }
}

// Typed from 00507c90
/// `TESEffectShader::StopTextureShader` (Xbox PDB, `thiscall`, a node and the effect data):
/// nothing for no node. A geometry with a lighting shader property whose texture effect data
/// (`00507d80`) is `data` has it cleared; any other node has each child done the same way.
pub fn stop_texture_shader(e: &mut Engine, this: u32, node: u32, data: u32) {
    if node == 0 {
        return;
    }
    if e.vcall(node, SLOT_GEOMETRY, &args![]).u32() == 0 {
        each_child(e, node, |e, child| {
            typed_call!(
                FAMILY,
                0x0050_7c90,
                stop_texture_shader(e, this, child, data)
            );
        });
        return;
    }
    let property = lighting_property(e, node);
    if property != 0 && e.call(TEXTURE_EFFECT_DATA, &args![property]).u32() == data {
        e.call(SET_TEXTURE_EFFECT_DATA, &args![property, 0u32]);
    }
}
