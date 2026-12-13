use super::layouts::HkpTyremarksInfo;
use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

fn update_wheel(
    e: &mut Engine,
    this: Ptr<HkpTyremarksInfo>,
    vehicle: Ptr,
    index: u32,
    step: Vec4,
    rotated: Vec4,
) {
    let data = e.mem.u32(vehicle.addr() + 0x1c);
    let state = e
        .mem
        .u32(vehicle.addr() + 0x48)
        .wrapping_add(index.wrapping_mul(0xe0));
    let min = e.get(this, HkpTyremarksInfo::m_min_tyremark_energy);
    let max = e.get(this, HkpTyremarksInfo::m_max_tyremark_energy);
    let above = crate::native::to_float(
        f64::from(x87_quiet(e.mem.f32(state + 0xc8))) - f64::from(x87_quiet(min)),
    );
    let strength = if above > 0.0 {
        let range = f64::from(x87_quiet(max)) - f64::from(x87_quiet(min));
        let scaled = crate::native::to_float(f64::from(above) * (STRENGTH_RANGE / range));
        if f64::from(scaled) > STRENGTH_RANGE {
            STRENGTH_MAX
        } else {
            scaled
        }
    } else {
        0.0
    };
    let table = e.mem.u32(data + 0x8c);
    let radius = x87_quiet(e.mem.f32(table.wrapping_add(index.wrapping_mul(0x28)) + 8));
    let near_vector = load_vec(e, state + 0x10);
    let origin = load_vec(e, state);
    let base: Vec4 = std::array::from_fn(|lane| BASE_SCALE * near_vector[lane] + origin[lane]);
    let edge = crate::native::to_float(NEGATIVE_HALF * f64::from(radius));
    let side = crate::native::to_float(f64::from(radius) * HALF);
    let mut centre: Vec4 = std::array::from_fn(|lane| side * rotated[lane] + base[lane]);
    centre[0] = crate::native::to_float(f64::from(centre[0]) + f64::from(step[0]));
    centre[3] = crate::native::to_float(f64::from(centre[3]) + f64::from(step[3]));
    let mut left: Vec4 = std::array::from_fn(|lane| edge * rotated[lane] + base[lane] + step[lane]);
    left[3] = strength;
    let right = [
        centre[0],
        x87_quiet(centre[1] + step[1]),
        x87_quiet(centre[2] + step[2]),
        strength,
    ];
    e.with_stack(POINT_SIZE, |e, point| {
        typed_call!(FAMILY,0x00e3_9e50, crate::havok::sdk::support_113_clears_32_bytes::clears_32_bytes(e, point));
        store_vec(e, point.addr(), left);
        store_vec(e, point.addr() + 0x10, right);
        let wheels = e.get(this, HkpTyremarksInfo::m_tyremarks_wheel);
        let wheel = e.mem.u32(wheels.addr().wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY,0x00e3_9f50, crate::havok::scene_ops::hkptyremarksinfo::adding_a_point_stores_it_and_advances_the_ring(e, Ptr::new(wheel), point));
    });
}
const BASE_SCALE: f32 = 0.05;
const HALF: f64 = 0.5;
const NEGATIVE_HALF: f64 = -0.5;
const POINT_SIZE: u32 = 0x20;
const STRENGTH_MAX: f32 = 255.0;
const STRENGTH_RANGE: f64 = 255.0;
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
// Typed from 00e39fd0
pub fn update_tyremarks_info(e: &mut Engine, this: Ptr<HkpTyremarksInfo>, time: f32, vehicle: Ptr) {
    let body = e.mem.u32(vehicle.addr() + 0x18);
    let velocity = load_vec(e, body + 0x1b0);
    let data = e.mem.u32(vehicle.addr() + 0x1c);
    let step: Vec4 = velocity.map(|lane| time * lane);
    let rotated = e.with_stack(0x10, |e, result| {
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                result,
                Ptr::new(body + 0xf0),
                Ptr::new(data + 0x50)
            )
        );
        load_vec(e, result.addr())
    });
    let mut count = i32::from(e.mem.u8(data + 0x20) as i8);
    let mut i = 0i32;
    while i < count {
        update_wheel(e, this, vehicle, i as u32, step, rotated);
        // The count is read again after every wheel.
        let data = e.mem.u32(vehicle.addr() + 0x1c);
        count = i32::from(e.mem.u8(data + 0x20) as i8);
        i += 1;
    }
}
