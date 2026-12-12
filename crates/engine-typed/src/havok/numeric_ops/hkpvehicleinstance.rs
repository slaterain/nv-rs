use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn rows_times(v: Vec4, r0: Vec4, r1: Vec4, r2: Vec4) -> Vec4 {
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shufps(movhlps(column_x, low), r2, 0xd4);
    let column_z = shufps(high, r2, 0xe4);
    let part_y = mul([v[1]; 4], column_y);
    let part_x = mul([v[0]; 4], column_x);
    let part_z = mul(column_z, [v[2]; 4]);
    add_lanes(add_lanes(part_y, part_x), part_z)
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

type Vec4 = [f32; 4];
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

const SIGN_MASK: u32 = 0x010c_44d0;
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
const ABS_MASK: u32 = 0x0101_7d10;
const BODY_SET_INERTIA: u32 = 0x00ca_8920;
const BODY_SET_MASS: u32 = 0x00ca_88c0;
fn reserve_array(e: &mut Engine, array: u32, count: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        capacity = capacity.wrapping_add(capacity);
        if count >= capacity {
            capacity = count;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                capacity,
                element_size as i32
            )
        );
    }
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
// Typed from 00e38140
pub fn clamps_the_velocities_to_the_limit(
    e: &mut Engine,
    this: Ptr,
    factor: f32,
    records: u32,
    bodies: u32,
) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    if e.mem.i32(data + 0x9c) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let body = e.mem.u32(bodies.wrapping_add(index.wrapping_mul(4)));
        let skipped = body == 0
            || e.mem.u8(body + 0xe8) == 5
            || (index != 0 && e.mem.u32(bodies) == e.mem.u32(bodies + 4));
        if !skipped {
            let motion = body + 0xe0;
            let record = e
                .mem
                .u32(records.wrapping_add(index.wrapping_mul(0x60)) + 0x30);
            let ten = e.mem.f64(0x0102_0758);
            let limit = crate::native::to_float(f64::from(factor) * ten);
            let row_0 = load_vec(e, record + 0x50);
            let row_1 = load_vec(e, record + 0x60);
            let row_2 = load_vec(e, record + 0x70);
            let v = load_vec(e, record + 0x20);
            let first = rows_times(v, row_0, row_1, row_2);
            let second = load_vec(e, record + 0x10);
            let linear = load_vec(e, motion + 0xe0);
            let angular = load_vec(e, motion + 0xd0);
            let sign = load_bits(e, SIGN_MASK);
            let negated = [0, 1, 2, 3].map(|lane| f32::from_bits(limit.to_bits() ^ sign[lane]));
            let clamp = |x: Vec4, centre: Vec4| -> Vec4 {
                let low = zip_with(subps(x, centre), [limit; 4], minps);
                addps(zip_with(low, negated, maxps), centre)
            };
            let first = clamp(first, linear);
            let second = clamp(second, angular);
            e.with_stack(32, |e, local| {
                store_vec(e, local.addr(), first);
                store_vec(e, local.addr() + 16, second);
                e.vcall(motion, 0x44, &args![local.addr()]);
                e.vcall(motion, 0x40, &args![local.addr() + 16]);
            });
        }
        index += 1;
        let data = e.mem.u32(t + 0x1c);
        if index as i32 >= e.mem.i32(data + 0x9c) {
            break;
        }
    }
}

// Typed from 00e387e0
pub fn hkp_vehicle_instance_init(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    if e.mem.u8(data + 0x190) == 0 {
        let target = e.mem.u32(t + 0x34).wrapping_add(8);
        let body = e.mem.u32(t + 0x18);
        e.vcall(data, 0xc, &args![target, body]);
    }
    let data = e.mem.u32(t + 0x1c);
    let mask = load_bits(e, ABS_MASK);
    let scaled = |e: &Engine, vector: u32, scale: u32| -> Vec4 {
        let bits = load_bits(e, data + vector);
        let magnitude = [0, 1, 2, 3].map(|lane| f32::from_bits(bits[lane] & mask[lane]));
        mulps(magnitude, splat(e.mem.f32(data + scale)))
    };
    let first = scaled(&*e, 0x30, 0x74);
    let second = scaled(&*e, 0x40, 0x78);
    let third = scaled(&*e, 0x50, 0x7c);
    let sum = addps(addps(first, second), third);
    let body = e.mem.u32(t + 0x18);
    let mass = typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(body + 0xe0))
    );
    let diagonal = mulps(splat(mass), sum);
    let second_mass = typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(body + 0xe0))
    );
    e.with_stack(0x30, |e, matrix| {
        let m = matrix.addr();
        store_vec(e, m, [x87_quiet(diagonal[0]), 0.0, 0.0, 0.0]);
        store_vec(e, m + 0x10, [0.0, x87_quiet(diagonal[1]), 0.0, 0.0]);
        store_vec(e, m + 0x20, [0.0, 0.0, x87_quiet(diagonal[2]), 0.0]);
        let body = e.mem.u32(t + 0x18);
        e.call(BODY_SET_MASS, &args![body, x87_quiet(second_mass)]);
        let body = e.mem.u32(t + 0x18);
        e.call(BODY_SET_INERTIA, &args![body, m]);
    });
    let data = e.mem.u32(t + 0x1c);
    let wheels = i32::from(e.mem.i8(data + 0x20));
    reserve_array(e, t + 0x48, wheels, 0xe0);
    e.mem.set_u32(t + 0x4c, wheels as u32);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(t + 0x4c) {
        let record = e.mem.u32(t + 0x48).wrapping_add(index.wrapping_mul(0xe0));
        typed_call!(
            FAMILY,
            0x00e3_70b0,
            crate::havok::group_ops::hkpvehicleinstance::initialises_a_wheel_record(
                e,
                Ptr::new(record)
            )
        );
        index += 1;
    }
    let data = e.mem.u32(t + 0x1c);
    let wheels = i32::from(e.mem.i8(data + 0x20));
    reserve_array(e, t + 0xa0, wheels, 1);
    e.mem.set_u32(t + 0xa4, wheels as u32);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(t + 0xa4) {
        let flags = e.mem.u32(t + 0xa0);
        e.mem.set_u8(flags.wrapping_add(index), 0);
        index += 1;
    }
    e.mem.set_f32(t + 0xac, 0.0);
    e.mem.set_f32(t + 0xbc, 0.0);
    let data = e.mem.u32(t + 0x1c);
    let wheels = i32::from(e.mem.i8(data + 0x20));
    reserve_array(e, t + 0xc0, wheels, 4);
    e.mem.set_u32(t + 0xc4, wheels as u32);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(t + 0xc4) {
        let floats = e.mem.u32(t + 0xc0);
        e.mem.set_f32(floats.wrapping_add(index * 4), 0.0);
        index += 1;
    }
    e.mem.set_f32(t + 0xb4, 0.0);
    e.mem.set_f32(t + 0xb8, 0.0);
    for k in 0..3 {
        e.mem.set_u8(t + 0xcc + k, 0);
    }
    e.mem.set_f32(t + 0xd0, 0.0);
    let wheel_collide = e.mem.u32(t + 0x3c);
    e.vcall(wheel_collide, 0xc, &args![t]);
    let wheel_collide = e.mem.u32(t + 0x3c);
    e.mem.set_u8(wheel_collide + 8, 1);
}
