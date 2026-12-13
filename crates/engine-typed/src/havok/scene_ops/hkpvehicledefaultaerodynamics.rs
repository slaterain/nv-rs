use super::layouts::HkpVehicleDefaultAerodynamics;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: f64 = 0.5;
const MINUS_HALF: f64 = -0.5;
const EXTRA_GRAVITY: u32 = 0x20;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] * b[i])
}
fn read_vec4(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|i| {
        e.mem
            .f32(address + 4 * u32::try_from(i).expect("index fits in a game word"))
    })
}
fn splat(a: Vec4, lane: usize) -> Vec4 {
    [a[lane]; 4]
}
fn write_vec4(e: &mut Engine, address: u32, value: Vec4) {
    for (i, lane) in value.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
type Vec4 = [f32; 4];
// Typed from 00e442e0
pub fn calc_aerodynamic_lift(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAerodynamics>,
    x: f32,
) -> f32 {
    // `FLD airDensity; FMUL 0.5; FMUL dword liftCoefficient; FMUL dword frontalArea;
    // FLD x; FLD ST0; FMULP ST2; FMULP`, with the x87 NaN choice (#199).
    let density = f64::from(x87_quiet(
        e.get(this, HkpVehicleDefaultAerodynamics::m_air_density),
    ));
    let lift = x87_m32(
        e.get(this, HkpVehicleDefaultAerodynamics::m_lift_coefficient)
            .to_bits(),
    );
    let area = x87_m32(
        e.get(this, HkpVehicleDefaultAerodynamics::m_frontal_area)
            .to_bits(),
    );
    let product = rounded(rounded(rounded(density * HALF) * lift) * area);
    let x = f64::from(x87_quiet(x));
    let result = crate::native::to_float(rounded(rounded(product * x) * x));
    x87_quiet(result)
}

// Typed from 00e44340
pub fn calc_aerodynamic_drag(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAerodynamics>,
    x: f32,
) -> f32 {
    // `FLD x; FLD ST0; FABS; FSTP/FLD |x|; FLD airDensity; FMUL -0.5; FMUL dword
    // dragCoefficient; FMUL dword frontalArea; FMULP; FMULP`, with the x87 NaN choice (#199).
    let x = x87_quiet(x);
    let magnitude = x.abs();
    let density = f64::from(x87_quiet(
        e.get(this, HkpVehicleDefaultAerodynamics::m_air_density),
    ));
    let drag = x87_m32(
        e.get(this, HkpVehicleDefaultAerodynamics::m_drag_coefficient)
            .to_bits(),
    );
    let area = x87_m32(
        e.get(this, HkpVehicleDefaultAerodynamics::m_frontal_area)
            .to_bits(),
    );
    let product = rounded(rounded(rounded(density * MINUS_HALF) * drag) * area);
    let result = crate::native::to_float(rounded(
        f64::from(x) * rounded(f64::from(magnitude) * product),
    ));
    x87_quiet(result)
}

// Typed from 00e44370
pub fn calc_aerodynamics(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAerodynamics>,
    _unused_1: u32,
    instance: Ptr,
    output: Ptr,
) {
    let body = e.mem.u32(instance.addr() + 0x18);
    let data = e.mem.u32(instance.addr() + 0x1c);
    let u = read_vec4(e, data + 0x40);
    let r0 = read_vec4(e, body + 0xf0);
    let r1 = read_vec4(e, body + 0x100);
    let r2 = read_vec4(e, body + 0x110);
    let a = add_lanes(
        add_lanes(mul(splat(u, 0), r0), mul(splat(u, 1), r1)),
        mul(splat(u, 2), r2),
    );
    let w = read_vec4(e, data + 0x30);
    let w_z = mul(splat(w, 2), r2);
    let w_xy = add_lanes(mul(splat(w, 0), r0), mul(splat(w, 1), r1));
    let velocity = read_vec4(e, body + 0x1b0);
    let p = mul(velocity, a);
    let s = (p[1] + p[0]) + p[2];
    let drag_slot_argument = x87_quiet_bits(s.to_bits());
    let this_word = this.addr();
    let drag = e.vcall(this_word, 0x10, &args![drag_slot_argument]).f32();
    let drag = x87_quiet(drag);
    let lift = e.vcall(this_word, 0x14, &args![drag_slot_argument]).f32();
    let lift = x87_quiet(lift);
    let drag_force = mul([drag; 4], a);
    let force = add_lanes(mul([lift; 4], add_lanes(w_xy, w_z)), drag_force);
    write_vec4(e, output.addr(), force);
    let mass = typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(body + 0xe0))
    );
    let mass = x87_quiet(mass);
    let gravity = mul([mass; 4], read_vec4(e, this_word + EXTRA_GRAVITY));
    let stored = read_vec4(e, output.addr());
    write_vec4(e, output.addr(), add_lanes(gravity, stored));
    write_vec4(e, output.addr() + 0x10, [0.0; 4]);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
