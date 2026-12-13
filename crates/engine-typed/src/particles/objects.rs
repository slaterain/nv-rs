//! The small objects of `NiParticle`: the particle-system update wrapper (`00c21910`), the
//! `NiPSysEmitter` constructor and member copy, and the `NiPSysData` constructor.
//!
//! **Floats.** Copies and zero/one stores only: each float goes through the x87 (`FLD`/`FSTP`), so a
//! signalling NaN is quieted; written here as the bit operation. The initial colour's four words
//! are the exception: the exe copies them plainly, as the code does.

use super::NiPSysData;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiPSysEmitter` (Xbox PDB) fields, floats as their bits: the speed and its variation (+0x18,
/// +0x1c), the declination and its variation (+0x20, +0x24), the planar angle and its variation
/// (+0x28, +0x2c), the initial colour (+0x30, four words), the initial radius (+0x40), the radius
/// variation (+0x44), the life span and its variation (+0x48, +0x4c) and the scale (+0x50).
const SPEED: u32 = 0x18;
const SPEED_VAR: u32 = 0x1c;
const DECLINATION: u32 = 0x20;
const DECLINATION_VAR: u32 = 0x24;
const PLANAR_ANGLE: u32 = 0x28;
const PLANAR_ANGLE_VAR: u32 = 0x2c;
const INITIAL_COLOR: u32 = 0x30;
const INITIAL_RADIUS: u32 = 0x40;
const RADIUS_VAR: u32 = 0x44;
const LIFE_SPAN: u32 = 0x48;
const LIFE_SPAN_VAR: u32 = 0x4c;
const SCALE: u32 = 0x50;

/// The particle system's update step (`00c1af20`) the wrapper runs.
const SYSTEM_UPDATE_STEP: u32 = 0x00c1_af20;
/// The `NiPSysModifier` constructor (`00c31720`) and member copy (`00c31780`).
const MODIFIER_CONSTRUCTOR: u32 = 0x00c3_1720;
const MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
/// `NiPSysEmitter`'s vtable and the initial colour the constructor reads (`011a9be0`, four
/// floats).
const EMITTER_VTABLE: u32 = 0x010b_de84;
const DEFAULT_COLOR: u32 = 0x011a_9be0;
/// `NiPSysData`'s base constructor (`00a963f0`) and vtable.
const PSYS_DATA_BASE_CONSTRUCTOR: u32 = 0x00a9_63f0;
const PSYS_DATA_VTABLE: u32 = 0x010b_e254;

// Typed from 00c21910
/// A particle system's update wrapper (`thiscall`, two words): when the byte at +5 of `update` is
/// set it only sets the byte at +6 to 1; otherwise `00c1af20` runs with both words and the quieted
/// float at +0 of `update` becomes the word at +0x110 of `this`.
pub fn update_wrapper(e: &mut Engine, this: Ptr, update: Ptr, value: u32) {
    if e.mem.u8(update.addr() + 5) != 0 {
        e.mem.set_u8(update.addr() + 6, 1);
        return;
    }
    e.call(SYSTEM_UPDATE_STEP, &args![this, update, value]);
    let time = super::data::quiet(e.mem.u32(update.addr()));
    e.mem.set_u32(this.addr() + 0x110, time);
}

// Typed from 00c21f00
/// The `NiPSysEmitter` constructor: the modifier constructor, the vtable, the speed, its variation,
/// the declination and its variation, the planar angle and its variation all zero, the initial
/// colour from `011a9be0`, the initial radius and the scale one, the radius variation, the life
/// span and its variation zero. Answers `this`.
pub fn emitter_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MODIFIER_CONSTRUCTOR, &args![this]);
    let zero = 0.0f32.to_bits();
    let one = 1.0f32.to_bits();
    e.mem.set_u32(this.addr() + SPEED, zero);
    e.mem.set_u32(this.addr(), EMITTER_VTABLE);
    for field in [
        SPEED_VAR,
        DECLINATION,
        DECLINATION_VAR,
        PLANAR_ANGLE,
        PLANAR_ANGLE_VAR,
    ] {
        e.mem.set_u32(this.addr() + field, zero);
    }
    for word in 0..4 {
        let value = e.global::<u32>(DEFAULT_COLOR + 4 * word);
        e.mem.set_u32(this.addr() + INITIAL_COLOR + 4 * word, value);
    }
    e.mem.set_u32(this.addr() + INITIAL_RADIUS, one);
    e.mem.set_u32(this.addr() + SCALE, one);
    e.mem.set_u32(this.addr() + RADIUS_VAR, zero);
    e.mem.set_u32(this.addr() + LIFE_SPAN, zero);
    e.mem.set_u32(this.addr() + LIFE_SPAN_VAR, zero);
    this
}

// Typed from 00c21f60
/// The `NiPSysEmitter` member copy into `dest` (`thiscall`, `RET 8`: `dest`, cloning process): the
/// modifier member copy, then the speed, its variation, the declination and its variation, the
/// planar angle and its variation, the initial colour (by word), the initial radius, the life span
/// and its variation, and the radius variation (last); each float is quieted through the x87. The
/// scale is not copied.
pub fn emitter_copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    e.call(MODIFIER_COPY_MEMBERS, &args![this, dest, process]);
    let copy_float = |e: &mut Engine, field: u32| {
        let value = super::data::quiet(e.mem.u32(this.addr() + field));
        e.mem.set_u32(dest.addr() + field, value);
    };
    for field in [
        SPEED,
        SPEED_VAR,
        DECLINATION,
        DECLINATION_VAR,
        PLANAR_ANGLE,
        PLANAR_ANGLE_VAR,
    ] {
        copy_float(e, field);
    }
    for word in 0..4 {
        let off = INITIAL_COLOR + 4 * word;
        let value = e.mem.u32(this.addr() + off);
        e.mem.set_u32(dest.addr() + off, value);
    }
    for field in [INITIAL_RADIUS, LIFE_SPAN, LIFE_SPAN_VAR, RADIUS_VAR] {
        copy_float(e, field);
    }
}

// Typed from 00c24c90
/// The `NiPSysData` default constructor: the base constructor (`00a963f0`), then the words at
/// +0x70 and +0x74 and the 16-bit counts at +0x78 and +0x7a cleared, the class's vtable set (between
/// the two count clears, as the exe stores it). Answers `this`.
pub fn psys_data_constructor(e: &mut Engine, this: Ptr<NiPSysData>) -> Ptr<NiPSysData> {
    e.call(PSYS_DATA_BASE_CONSTRUCTOR, &args![this]);
    let t = this.addr();
    e.mem.set_u32(t + 0x70, 0);
    e.mem.set_u32(t + 0x74, 0);
    e.mem.set_u16(t + 0x78, 0);
    e.mem.set_u32(t, PSYS_DATA_VTABLE);
    e.mem.set_u16(t + 0x7a, 0);
    this
}
