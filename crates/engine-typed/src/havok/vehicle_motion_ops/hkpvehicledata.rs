use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABS_MASK: u32 = 0x0101_7d10;
const DESCRIPTION: u32 = 0x50;
const DESCRIPTION_ABS_ROW_0: u32 = 0x50;
const DESCRIPTION_ABS_ROW_1: u32 = 0x40;
const DESCRIPTION_ABS_ROW_2: u32 = 0x30;
const DESCRIPTION_AXLE_FIRSTS: u32 = 0x9c;
const DESCRIPTION_AXLE_SUMS: u32 = 0x94;
const DESCRIPTION_CHASSIS_SCALE: u32 = 0x90;
const DESCRIPTION_CHASSIS_VECTOR: u32 = 0x20;
const DESCRIPTION_MATRIX: u32 = 0x60;
const DESCRIPTION_VEHICLE_FLOAT: u32 = 0xa4;
const FRAME_SIZE: u32 = 0x100;
const SCALED_ROWS: u32 = 0x20;
const TRANSFORM_SIZE: u32 = 0x30;
const WHEEL_AXLE: u32 = 0x24;
const WHEEL_SIZE: u32 = 0x28;
fn abs_lanes(e: &Engine, address: u32, mask: [u32; 4]) -> [f32; 4] {
    masked_abs(e, address, mask).map(f32::from_bits)
}
fn masked_abs(e: &Engine, address: u32, mask: [u32; 4]) -> [u32; 4] {
    let lanes = load_bits(e, address);
    std::array::from_fn(|lane| lanes[lane] & mask[lane])
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00e39ab0
pub fn hkp_vehicle_data_init(e: &mut Engine, this: Ptr, wheel_transforms: u32, chassis: u32) {
    let data = this.addr();
    e.mem.set_u8(data + 0x190, 1);
    // A wheel count that is zero or negative (a signed byte) runs none of the loops.
    let wheel_count = i32::from(e.mem.u8(data + 0x20) as i8);
    let wheels = e.mem.u32(data + 0x8c);
    let mut axle_count = 0i32;
    for index in 0..wheel_count {
        let axle = i32::from(e.mem.u8(wheels + WHEEL_SIZE * index as u32 + WHEEL_AXLE) as i8);
        axle_count = axle_count.max(axle + 1);
    }
    let size = e.mem.u32(data + 0x9c) as i32;
    if axle_count > size {
        let array = data + 0x98;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < axle_count {
            let wanted = (capacity + capacity).max(axle_count);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    1u32 as i32
                )
            );
        }
        e.mem.set_u32(array + 4, axle_count as u32);
    }
    let size = e.mem.u32(data + 0x9c) as i32;
    let storage = e.mem.u32(data + 0x98);
    for index in 0..size {
        e.mem.set_u8(storage.wrapping_add(index as u32), 0);
    }
    for index in 0..wheel_count {
        let axle = i32::from(e.mem.u8(wheels + WHEEL_SIZE * index as u32 + WHEEL_AXLE) as i8);
        let slot = storage.wrapping_add(axle as u32);
        let count = e.mem.u8(slot);
        e.mem.set_u8(slot, count.wrapping_add(1));
    }
    // The divided pairs (x87 divisions rounded to `float`), then the weighted sum of the
    // absolute rows; the fourth lane is replaced by 1.0.
    let first = e.mem.f32(data + 0x68) / e.mem.f32(data + 0x74);
    let second = e.mem.f32(data + 0x60) / e.mem.f32(data + 0x78);
    let third = e.mem.f32(data + 0x64) / e.mem.f32(data + 0x7c);
    let mask = load_bits(e, ABS_MASK);
    let weighted = add_lanes(
        add_lanes(
            mul([second; 4], abs_lanes(e, data + 0x40, mask)),
            mul([first; 4], abs_lanes(e, data + 0x30, mask)),
        ),
        mul([third; 4], abs_lanes(e, data + 0x50, mask)),
    );
    let inertia = [weighted[0], weighted[1], weighted[2], 1.0];
    let mass = f64::from(typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(chassis + 0xe0))
    ));
    let inverse_mass = crate::native::to_float(1.0f64 / mass);
    let scaled = mul([inverse_mass; 4], inertia);
    store_vec(e, data + 0x180, scaled);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let description = frame + DESCRIPTION;
        copy_vec(e, chassis + 0x170, description + DESCRIPTION_CHASSIS_VECTOR);
        for (row, lane) in [scaled[0], scaled[1], scaled[2]].into_iter().enumerate() {
            let offset = 0x10 * u32::try_from(row).expect("index fits in a game word");
            let rotation = load_vec(e, chassis + 0xf0 + offset);
            store_vec(e, frame + SCALED_ROWS + offset, mul([lane; 4], rotation));
        }
        typed_call!(FAMILY,0x00cd_5610, crate::havok::service_ops::hkmatrix3::hk_matrix3_set_mul_inverse(e, Ptr::new(description + DESCRIPTION_MATRIX), Ptr::new(frame + SCALED_ROWS), Ptr::new(chassis + 0xf0)));
        let chassis_scale = x87_quiet_bits(e.mem.u32(chassis + 0x1ac));
        e.mem
            .set_u32(description + DESCRIPTION_CHASSIS_SCALE, chassis_scale);
        let vehicle_float = x87_quiet_bits(e.mem.u32(data + 0x80));
        e.mem
            .set_u32(description + DESCRIPTION_VEHICLE_FLOAT, vehicle_float);
        let rows = [
            (0x30, DESCRIPTION_ABS_ROW_0),
            (0x40, DESCRIPTION_ABS_ROW_1),
            (0x50, DESCRIPTION_ABS_ROW_2),
        ];
        for (source, target) in rows {
            let bits = masked_abs(e, data + source, mask);
            store_bits(e, description + target, bits);
        }
        e.mem.set_u32(description + DESCRIPTION_AXLE_SUMS, 0);
        e.mem.set_u32(description + DESCRIPTION_AXLE_SUMS + 4, 0);
        let transforms = e.mem.u32(wheel_transforms);
        for index in 0..wheel_count {
            let wheel = wheels + WHEEL_SIZE * index as u32;
            let transform = transforms + TRANSFORM_SIZE * index as u32;
            let axle = i32::from(e.mem.u8(wheel + WHEEL_AXLE) as i8) as u32;
            let first_value = x87_quiet_bits(e.mem.u32(wheel));
            e.mem.set_u32(
                description + DESCRIPTION_AXLE_FIRSTS + axle.wrapping_mul(4),
                first_value,
            );
            let scale = e.mem.f32(transform + 0x20);
            let moved = add_lanes(
                mul([scale; 4], load_vec(e, transform + 0x10)),
                load_vec(e, transform),
            );
            store_vec(e, description + axle.wrapping_mul(0x10), moved);
            // The product stays in extended precision for the addition and is rounded to
            // `float` when stored; the `double` here holds the 48-bit product exactly.
            let product = f64::from(e.mem.f32(wheel + 4)) * f64::from(e.mem.f32(wheel));
            let sum_address = description + DESCRIPTION_AXLE_SUMS + axle.wrapping_mul(4);
            let sum = product + f64::from(e.mem.f32(sum_address));
            e.mem.set_f32(sum_address, crate::native::to_float(sum));
        }
        typed_call!(FAMILY,0x00e5_93f0, crate::havok::scene_ops::hkpvehiclefrictionsolver::hk_vehicle_friction_description_init_values(e, Ptr::new(description), Ptr::new(data + 0xa4)));
    });
}
