use super::{load_vec, mul, shufps, store_vec, zip_with};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn reciprocal(x: f32) -> f32 {
    crate::native::to_float(1.0f64 / f64::from(x87_quiet(x)))
}
const BOX_MOTION_VTABLE: u32 = 0x010c_6dc4;
const FLOAT_ONE: u32 = 0x0101_2068;
const MOTION_CONSTRUCT: u32 = 0x00c8_6530;
fn rotation(e: &Engine, motion: u32) -> (Vec4, Vec4, Vec4) {
    (
        load_vec(e, motion + ROTATION),
        load_vec(e, motion + ROTATION + 0x10),
        load_vec(e, motion + ROTATION + 0x20),
    )
}
const ROTATION: u32 = 0x10;

const INVERSE_INERTIA: u32 = 0xc0;
const LOCAL_CLAMP: u32 = 0x0104_da4c;
fn write_diagonal(e: &mut Engine, out: u32, lanes: [f32; 3]) {
    for row in 0..3 {
        store_vec(e, out + 0x10 * row, [0.0; 4]);
    }
    e.mem.set_f32(out, reciprocal(lanes[0]));
    e.mem.set_f32(out + 0x14, reciprocal(lanes[1]));
    e.mem.set_f32(out + 0x28, reciprocal(lanes[2]));
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

const SET_MUL_INVERSE: u32 = 0x00cd_5610;

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

const CHANGE_BASIS: u32 = 0x00cd_5880;
const WORLD_CLAMP: u32 = 0x010c_7200;
const LINEAR_VELOCITY: u32 = 0xd0;
// Typed from 00d1e670
pub fn hkp_box_motion_set_mass(e: &mut Engine, this: Ptr, mass: f32) {
    let inverse = reciprocal(mass);
    e.vcall(this.addr(), 0x10, &args![inverse]);
}

// Typed from 00d1e690
pub fn construct_fills_the_box_motion_fields(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
) -> Ptr {
    e.call(MOTION_CONSTRUCT, &args![this, position, rotation, 0u32]);
    let one = e.mem.u32(FLOAT_ONE);
    e.mem.set_u32(this.addr(), BOX_MOTION_VTABLE);
    e.mem.set_u8(this.addr() + 8, 3);
    for lane in 0..4 {
        e.mem.set_u32(this.addr() + 0xc0 + 4 * lane, one);
    }
    this
}

// Typed from 00d1e6f0
pub fn hkp_box_motion_get_inertia_local(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let clamp: f32 = e.global(LOCAL_CLAMP);
    let clamped = zip_with([clamp; 4], inverse, maxps);
    write_diagonal(e, out.addr(), [clamped[0], clamped[1], clamped[2]]);
}

// Typed from 00d1e750
pub fn hkp_box_motion_set_inertia_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    let motion = this.addr();
    let matrix = inertia.addr();
    let inverse_mass = e.mem.u32(motion + INVERSE_INERTIA + 0xc);
    let x = reciprocal(e.mem.f32(matrix));
    let y = reciprocal(e.mem.f32(matrix + 0x14));
    let z = reciprocal(e.mem.f32(matrix + 0x28));
    e.mem.set_f32(motion + INVERSE_INERTIA, x);
    e.mem.set_f32(motion + INVERSE_INERTIA + 4, y);
    e.mem.set_f32(motion + INVERSE_INERTIA + 8, z);
    e.mem.set_u32(motion + INVERSE_INERTIA + 0xc, inverse_mass);
}

// Typed from 00d1e7b0
pub fn hkp_box_motion_get_inertia_inv_local(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let out = out.addr();
    let diagonal =
        [0u32, 4, 8].map(|lane| x87_quiet_bits(e.mem.u32(motion + INVERSE_INERTIA + lane)));
    for row in 0..3 {
        store_vec(e, out + 0x10 * row, [0.0; 4]);
    }
    e.mem.set_u32(out, diagonal[0]);
    e.mem.set_u32(out + 0x14, diagonal[1]);
    e.mem.set_u32(out + 0x28, diagonal[2]);
}

// Typed from 00d1e810
pub fn hkp_box_motion_set_inertia_inv_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    let motion = this.addr();
    let matrix = inertia.addr();
    let x = e.mem.u32(matrix);
    let y = e.mem.u32(matrix + 0x14);
    let z = e.mem.u32(matrix + 0x28);
    let inverse_mass = e.mem.u32(motion + INVERSE_INERTIA + 0xc);
    e.mem.set_u32(motion + INVERSE_INERTIA, x);
    e.mem.set_u32(motion + INVERSE_INERTIA + 4, y);
    e.mem.set_u32(motion + INVERSE_INERTIA + 8, z);
    e.mem.set_u32(motion + INVERSE_INERTIA + 0xc, inverse_mass);
}

// Typed from 00d1e850
pub fn hkp_box_motion_get_inertia_inv_world(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let (r0, r1, r2) = rotation(e, motion);
    let scaled = [
        mul(splat(inverse, 0), r0),
        mul(splat(inverse, 1), r1),
        mul(splat(inverse, 2), r2),
    ];
    e.with_stack(0x30, |e, local| {
        for (row, vector) in scaled.into_iter().enumerate() {
            store_vec(
                e,
                local.addr() + 0x10 * u32::try_from(row).expect("index fits in a game word"),
                vector,
            );
        }
        e.call(SET_MUL_INVERSE, &args![out, local, motion + ROTATION]);
    });
}

// Typed from 00d1e8c0
pub fn hkp_box_motion_get_inertia_world(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let clamp = load_vec(e, WORLD_CLAMP);
    let clamped = zip_with(inverse, clamp, maxps);
    write_diagonal(e, out.addr(), [clamped[0], clamped[1], clamped[2]]);
    e.call(CHANGE_BASIS, &args![out, motion + ROTATION]);
}

// Typed from 00d1e920
pub fn hkp_box_motion_apply_force(e: &mut Engine, this: Ptr, delta_time: f32, force: Ptr) {
    let motion = this.addr();
    let force = load_vec(e, force.addr());
    let scaled = engine_core::sse::mulps([delta_time; 4], force);
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let change = engine_core::sse::mulps(splat(inverse, 3), scaled);
    let velocity = load_vec(e, motion + LINEAR_VELOCITY);
    store_vec(
        e,
        motion + LINEAR_VELOCITY,
        engine_core::sse::addps(change, velocity),
    );
}

// Typed from 00d1e970
pub fn hkp_box_motion_apply_force_ov2(
    e: &mut Engine,
    this: Ptr,
    delta_time: f32,
    force: Ptr,
    point: Ptr,
) {
    let force = load_vec(e, force.addr());
    let scaled = mul([delta_time; 4], force);
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), 0x50, &args![local, point]);
    });
}

// Typed from 00d1e9b0
pub fn hkp_box_motion_apply_torque(e: &mut Engine, this: Ptr, delta_time: f32, torque: Ptr) {
    let torque = load_vec(e, torque.addr());
    let scaled = mul([delta_time; 4], torque);
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), 0x54, &args![local]);
    });
}
