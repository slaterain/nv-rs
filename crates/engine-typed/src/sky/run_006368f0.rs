//! The functions the linker placed between the moon and the precipitation code: the moon-phase
//! test `Sky::Update` calls, the climate's phase length, the moons' texture unload and the
//! `Precipitation` constructor.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::FAMILY;
use crate::{animation, scene};

/// The calendar (`011de7b8`) and its day count (`00867de0`).
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_GET_DAYS: u32 = 0x0086_7de0;
/// The moon phase the last test saw (`011cca80`).
const LAST_MOON_PHASE: u32 = 0x011c_ca80;
/// `NiAVObject::GetProperty` (`00a59d30`), the cast `00653270` and `SkyShaderProperty::ms_RTTI`.
const GET_PROPERTY: u32 = 0x00a5_9d30;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const SKY_SHADER_PROPERTY_RTTI: u32 = 0x0120_05b8;
/// The `SkyShaderProperty` base map and file name setters (`006348e0`, `00634900`) and the empty
/// `NiFixedString` (`011f49e0`).
const SET_BASE_MAP: u32 = 0x0063_48e0;
const SET_FILE_NAME: u32 = 0x0063_4900;
const EMPTY_FIXED_STRING_OBJECT: u32 = 0x011f_49e0;
/// `Precipitation`'s vtable (`0104ed98`).
const PRECIPITATION_VTABLE: u32 = 0x0104_ed98;

// Typed from 006368f0
/// With a current climate whose phase length is not 0: the phase is
/// `(days % (8 * length)) / length` from the calendar's day count; answers 1 and remembers it
/// when it differs from the phase last seen, else 0.
pub fn moon_phase_applies(e: &mut Engine, sky: u32) -> bool {
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sky)) == 0 {
        return false;
    }
    let climate = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sky));
    if typed_call!(FAMILY, 0x0063_6980, phase_length(e, climate)) == 0 {
        return false;
    }
    let days = e.call(CALENDAR_GET_DAYS, &args![CALENDAR]).u32();
    let climate = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sky));
    let cycle = typed_call!(FAMILY, 0x0063_6980, phase_length(e, climate)) << 3;
    let rest = days % cycle;
    let climate = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sky));
    let phase = rest / typed_call!(FAMILY, 0x0063_6980, phase_length(e, climate));
    if phase == e.global::<u32>(LAST_MOON_PHASE) {
        return false;
    }
    e.set_global(LAST_MOON_PHASE, phase);
    true
}

// Typed from 00636980
/// The low six bits of the byte at `+0x55` of a climate: its moon phase length.
pub fn phase_length(e: &mut Engine, climate: u32) -> u32 {
    u32::from(e.mem.u8(climate + 0x55)) & 0x0000_003f
}

// Typed from 006369a0
/// For the moon mesh (`+0x10`) and then the shadow mesh (`+0x14`): a `SkyShaderProperty` as
/// property 3 loses its base map and takes the empty file name.
pub fn unload_moon_textures(e: &mut Engine, moon: u32) {
    for slot in [0x10u32, 0x14] {
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, moon + slot));
        let property = e.call(GET_PROPERTY, &args![mesh, 3u32]).u32();
        let sky_property = e
            .call(DYNAMIC_CAST, &args![SKY_SHADER_PROPERTY_RTTI, property])
            .u32();
        if sky_property != 0 {
            e.call(SET_BASE_MAP, &args![sky_property, 0u32]);
            e.call(
                SET_FILE_NAME,
                &args![sky_property, EMPTY_FIXED_STRING_OBJECT],
            );
        }
    }
}

// Typed from 00636a40
/// `Precipitation`'s constructor: the vtable, both roots constructed from 0 and assigned 0,
/// birth rate 0, no queued model, no parent. Answers `this`.
pub fn precipitation_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, PRECIPITATION_VTABLE);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(base + 4), Ptr::new(0))
    );
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(base + 8), Ptr::new(0))
    );
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + 4), Ptr::new(0))
    );
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + 8), Ptr::new(0))
    );
    e.mem.set_f32(base + 0x10, 0.0);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0xc, 0);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_68f0, moon_phase_applies(u32) -> bool),
        entry!(0x0063_6980, phase_length(u32) -> u32),
        entry!(0x0063_69a0, unload_moon_textures(u32)),
        entry!(0x0063_6a40, precipitation_construct(Ptr) -> Ptr),
    ]
}
