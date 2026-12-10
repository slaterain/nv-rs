//! The race class's shared functions of the script crate: the `TESRace` constructor and
//! destructor, the body model's constructor, the race's text, and its `ClearData` and
//! `InitializeData` vtable slots.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, typed_call, Engine};

/// `base + stride * a + size * b`, as the exe's `IMUL`/`LEA` arithmetic.
fn element(base: u32, stride: u32, a: u32, size: u32, b: u32) -> u32 {
    base.wrapping_add(stride.wrapping_mul(a))
        .wrapping_add(size.wrapping_mul(b))
}

// Typed from 00610210
/// Constructor of the form `CreateFormOfType` (`00465110`) makes for form type 0xc (0x524
/// bytes); `ECX` is the object. The engine map gives it no name (a `range-sub` function), so the
/// class is unconfirmed. It runs the base and component constructors by address, stores the
/// vtable pointers and sets the fields to their start values.
pub fn race_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0048_3370, &args![this]);
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.call(0x0048_2c50, &args![base + 0x24]);
    e.call(0x0048_cfe0, &args![base + 0x2c]);
    e.call(0x0048_ba00, &args![base + 0x40]);
    e.mem.set_u32(base, 0x0104_b4bc);
    e.mem.set_u32(base + 0x18, 0x0104_b4a4);
    e.mem.set_u32(base + 0x24, 0x0104_b48c);
    e.mem.set_u32(base + 0x2c, 0x0104_b46c);
    e.mem.set_u32(base + 0x40, 0x0104_b458);
    e.call(0x0047_ff70, &args![base + 0x74]);
    e.call(0x0047_ff70, &args![base + 0x80]);
    e.call(0x0096_a2d0, &args![base + 0x8c]);
    e.call(0x0096_a2d0, &args![base + 0xa8]);
    e.call(
        0x00ec_782f,
        &args![base + 0xb0, 0x18, 0x10, 0x0048_8f50, 0x0048_9070],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x230, 0xc, 0x10, 0x0048_e270, 0x0048_e2e0],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x2f0, 0xc, 0x6, 0x0048_e270, 0x0048_e2e0],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x338, 0x18, 0x6, 0x0048_8f50, 0x0048_9070],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x3c8, 0x18, 0x2, 0x0061_04a0, 0x0051_b950],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x3f8, 0x20, 0x4, 0x0044_9610, 0x0044_9680],
    );
    e.call(
        0x00ec_782f,
        &args![base + 0x478, 0x20, 0x4, 0x0044_9610, 0x0044_9680],
    );
    e.call(0x0040_37b0, &args![base + 0x50c]);
    e.call(0x0060_b9e0, &args![base + 0x514, 0x0, 0x1]);
    e.call(0x004f_15a0, &args![this, 0xc]);
    typed_call!(FAMILY, 0x0061_06a0, race_initialize_data(e, this));
    this
}

// Typed from 006104a0
/// Constructor of the race's two body models (the array at +0x3c8 the constructor builds with
/// it): the `TESModel` constructor (`00488f50`), then the vtable `0104b5f8`. Returns `this`
/// (`ECX`, no stack words). The engine map gives it no name.
pub fn body_model_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0048_8f50, &args![this]);
    e.mem.set_u32(this.addr(), 0x0104_b5f8);
    this
}

// Typed from 00610430
/// The text of the string at `this + 0x50c` (`00559450`), or the empty string at `01011584`
/// when it has none (`ECX`, no stack words). The engine map gives it no name.
pub fn race_text(e: &mut Engine, this: Ptr) -> u32 {
    let text = this.addr() + 0x50c;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)) != 0 {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text))
    } else {
        0x0101_1584
    }
}

// Typed from 00610ac0
/// The `ClearData` slot (+0x18, `TESForm`'s order in the Xbox PDB) of the `TESRace` vtable
/// (`0104b4bc`, its RTTI name `.?AVTESRace@@`): empties the hair and eye lists (`00613850`,
/// `00613950`), then calls virtual slot +4 (`ClearDataComponent`) of every head part model and
/// texture (8 per sex), every body part texture and model (3 per sex) and both body models.
/// `ECX`, no stack words.
pub fn race_clear_data(e: &mut Engine, this: Ptr) {
    let race = this.addr();
    e.call(0x0061_3850, &args![this]);
    e.call(0x0061_3950, &args![this]);
    for sex in 0..2 {
        for part in 0..8 {
            e.vcall(element(race + 0xb0, 0xc0, sex, 0x18, part), 4, &args![]);
            e.vcall(element(race + 0x230, 0x60, sex, 0xc, part), 4, &args![]);
        }
    }
    for sex in 0..2 {
        for part in 0..3 {
            e.vcall(element(race + 0x2f0, 0x24, sex, 0xc, part), 4, &args![]);
            e.vcall(element(race + 0x338, 0x48, sex, 0x18, part), 4, &args![]);
        }
        e.vcall(element(race + 0x3c8, 0x18, sex, 0, 0), 4, &args![]);
    }
}

/// Default path tables (pointers in `.data`): head part models and textures (8 per sex), body
/// part textures and models (3 per sex), body models (one per sex).
const HEAD_MODEL_PATHS: u32 = 0x0119_9fe8;
const HEAD_TEXTURE_PATHS: u32 = 0x0119_a028;
const BODY_TEXTURE_PATHS: u32 = 0x0119_a068;
const BODY_PART_PATHS: u32 = 0x0119_a080;
const BODY_MODEL_PATHS: u32 = 0x0119_9fbc;

// Typed from 006106a0
/// The `InitializeData` slot (+0x14) of the `TESRace` vtable: clears the 0x24 bytes of data at
/// +0x50 and sets its seven skill bytes (every other byte from +0x50) to 0xff, the four floats
/// at +0x60..+0x6c to 1.0, the default hair (+0x94, +0x98) to none, the voices to the defaults
/// (`[011cb298]`, `[011cb29c]`), the floats at +0xa0, +0xa4 to 0.0 and the bytes at +0x9c, +0x9d
/// to 0; copies the default face coordinates into the race's set for each sex (`005d9fb0`,
/// `CopyFaceGenCoord`) and initializes it (`InitFaceGenCoord`); clears the word at +0x4f8;
/// resets every head part, body part and body model to its default path (slot 0, then slot 0x18
/// or `TESSoundFile::SetSoundFile` with the path tables); and clears the older and younger races
/// (+0x504, +0x508). `ECX`, no stack words.
pub fn race_initialize_data(e: &mut Engine, this: Ptr) {
    let race = this.addr();
    e.call(0x0040_3d30, &args![race + 0x50, 0u32, 0x24u32]);
    for i in 0..7 {
        e.mem.set_u8(race + 0x50 + 2 * i, 0xff);
    }
    for i in 0..2 {
        // FLD1 / FSTP float.
        e.mem.set_u32(race + 0x68 + 4 * i, x87_store32(1.0));
        e.mem.set_u32(race + 0x60 + 4 * i, x87_store32(1.0));
    }
    e.mem.set_u32(race + 0x94, 0);
    e.mem.set_u32(race + 0x98, 0);
    let male = e.global::<u32>(0x011c_b298);
    e.mem.set_u32(race + 0x4fc, male);
    let female = e.global::<u32>(0x011c_b29c);
    e.mem.set_u32(race + 0x500, female);
    // FLDZ / FSTP float.
    e.mem.set_u32(race + 0xa0, x87_store32(0.0));
    e.mem.set_u32(race + 0xa4, x87_store32(0.0));
    e.mem.set_u8(race + 0x9c, 0);
    e.mem.set_u8(race + 0x9d, 0);
    for sex in 0..2u32 {
        let coord = e.call(0x005d_9fb0, &args![this, sex]).u32();
        let default = e.call(0x0065_21e0, &args![]).u32();
        e.call(0x0065_29a0, &args![default, coord, 0u32, 0u32]);
        let coord = e.call(0x005d_9fb0, &args![this, sex]).u32();
        e.call(0x0065_21f0, &args![coord]);
    }
    e.mem.set_u16(race + 0x4f8, 0);
    for sex in 0..2 {
        for part in 0..8 {
            let model = element(race + 0xb0, 0xc0, sex, 0x18, part);
            e.vcall(model, 0, &args![]);
            let path = e.mem.u32(element(HEAD_MODEL_PATHS, 0x20, sex, 4, part));
            e.vcall(model, 0x18, &args![path]);
            let texture = element(race + 0x230, 0x60, sex, 0xc, part);
            e.vcall(texture, 0, &args![]);
            let path = e.mem.u32(element(HEAD_TEXTURE_PATHS, 0x20, sex, 4, part));
            e.call(0x0048_9100, &args![texture, path]);
        }
    }
    for sex in 0..2 {
        for part in 0..3 {
            let texture = element(race + 0x2f0, 0x24, sex, 0xc, part);
            e.vcall(texture, 0, &args![]);
            let path = e.mem.u32(element(BODY_TEXTURE_PATHS, 0xc, sex, 4, part));
            e.call(0x0048_9100, &args![texture, path]);
            let model = element(race + 0x338, 0x48, sex, 0x18, part);
            e.vcall(model, 0, &args![]);
            let path = e.mem.u32(element(BODY_PART_PATHS, 0xc, sex, 4, part));
            e.vcall(model, 0x18, &args![path]);
        }
        let model = element(race + 0x3c8, 0x18, sex, 0, 0);
        e.vcall(model, 0, &args![]);
        let path = e.mem.u32(element(BODY_MODEL_PATHS, 4, sex, 0, 0));
        e.vcall(model, 0x18, &args![path]);
    }
    e.mem.set_u32(race + 0x504, 0);
    e.mem.set_u32(race + 0x508, 0);
}

// Typed from 006104c0
/// The `TESRace` destructor body (the scalar deleting destructor runs it): stores the vtables
/// back (`0104b4bc`, and the components' at +0x18, +0x24, +0x2c, +0x40), clears the data
/// ([`race_clear_data`]), destroys +0x514 (`006013a0`) and the string at +0x50c (`004037d0`),
/// the arrays the constructor built (`eh vector destructor iterator` on +0x478, +0x3f8,
/// +0x3c8, +0x338, +0x2f0, +0x230, +0xb0 with their element destructors), the lists at +0xa8
/// and +0x8c (`0046ffb0`), the attributes at +0x80 and +0x74 (`0047ffa0`), the components at
/// +0x40 (`0048ba70`), +0x2c (`0048d060`), +0x18 (`00591300`) and finally `TESForm::~TESForm`
/// (`00483630`). `ECX`, no stack words.
pub fn race_destructor(e: &mut Engine, this: Ptr) {
    let race = this.addr();
    e.mem.set_u32(race, 0x0104_b4bc);
    e.mem.set_u32(race + 0x18, 0x0104_b4a4);
    e.mem.set_u32(race + 0x24, 0x0104_b48c);
    e.mem.set_u32(race + 0x2c, 0x0104_b46c);
    e.mem.set_u32(race + 0x40, 0x0104_b458);
    typed_call!(FAMILY, 0x0061_0ac0, race_clear_data(e, this));
    e.call(0x0060_13a0, &args![race + 0x514]);
    e.call(0x0040_37d0, &args![race + 0x50c]);
    let arrays: [(u32, u32, u32, u32); 7] = [
        (0x478, 0x20, 4, 0x0044_9680),
        (0x3f8, 0x20, 4, 0x0044_9680),
        (0x3c8, 0x18, 2, 0x0051_b950),
        (0x338, 0x18, 6, 0x0048_9070),
        (0x2f0, 0xc, 6, 0x0048_e2e0),
        (0x230, 0xc, 0x10, 0x0048_e2e0),
        (0xb0, 0x18, 0x10, 0x0048_9070),
    ];
    for (offset, size, count, destructor) in arrays {
        e.call(0x00ec_5fce, &args![race + offset, size, count, destructor]);
    }
    e.call(0x0046_ffb0, &args![race + 0xa8]);
    e.call(0x0046_ffb0, &args![race + 0x8c]);
    e.call(0x0047_ffa0, &args![race + 0x80]);
    e.call(0x0047_ffa0, &args![race + 0x74]);
    e.call(0x0048_ba70, &args![race + 0x40]);
    e.call(0x0048_d060, &args![race + 0x2c]);
    e.call(0x0059_1300, &args![race + 0x18]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 00610470
/// The `TESRace` scalar deleting destructor (slot +0x10 of its vtable): runs
/// [`race_destructor`] on `this`, then frees `this` with `00401030` when bit 0 of `flags` is set.
/// Returns `this`. `__thiscall`, `RET 4`.
pub fn race_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0061_04c0, race_destructor(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}
