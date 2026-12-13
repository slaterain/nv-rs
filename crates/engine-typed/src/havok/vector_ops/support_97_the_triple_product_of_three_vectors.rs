use super::{
    addps, load_vec_wrapping as load_vec, mulps, sse_lane, store_vec_wrapping as store_vec, subps,
};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}

fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

const SIX: u32 = 0x0103_4208;

const BOX_MARGIN: u32 = 0x0101_3ea4;
const HIGH_WEIGHT: u32 = 0x010c_d644;
const MAX_START: u32 = 0x0104_da48;
const MIN_START: u32 = 0x0104_e148;
const ONE: u32 = 0x0101_2070;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn cvtdq2ps(v: [u32; 4]) -> Vec4 {
    v.map(|lane| lane as i32 as f32)
}
fn divps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a / b))
}
fn fistp_truncate(value: f64) -> i64 {
    engine_core::x87::fistp_chop64(value)
}
fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn pslld(v: [u32; 4], count: u32) -> [u32; 4] {
    v.map(|lane| lane.checked_shl(count).unwrap_or(0))
}
fn psrld(v: [u32; 4], count: u32) -> [u32; 4] {
    v.map(|lane| lane.checked_shr(count).unwrap_or(0))
}
// Typed from 00da0bd0
pub fn the_triple_product_of_three_vectors(e: &mut Engine, eax: u32, ecx: u32, third: u32) -> f32 {
    let p = load_vec(e, eax);
    let q = load_vec(e, ecx);
    let q_yzx = shufps(q, q, 0xc9);
    let p_zxy = shufps(p, p, 0xd2);
    let p_yzx = shufps(p, p, 0xc9);
    let first = mulps(q_yzx, p_zxy);
    let q_zxy = shufps(q, q, 0xd2);
    let second = mulps(q_zxy, p_yzx);
    let t = load_vec(e, third);
    let cross = mulps(subps(second, first), t);
    let sum = addss(shufps(cross, cross, 0x55), cross);
    let total = addss(shufps(cross, cross, 0xaa), sum);
    f32::from_bits(x87_quiet_bits(total[0].to_bits()))
}

// Typed from 00da0c30
pub fn the_signed_volume_of_a_tetrahedron_is_a_sixth_and_an_empty_mesh_is_zero(
    e: &mut Engine,
    mesh: u32,
) -> f32 {
    let mut sum = 0u32;
    let mut triangles = e.mem.i32(mesh + 0x10);
    if triangles > 0 {
        let vertices = e.mem.u32(mesh);
        let mut triangle = e.mem.u32(mesh + 0xc);
        while triangles != 0 {
            let corner_two = e.mem.u32(triangle + 8);
            let corner_one = e.mem.u32(triangle + 4);
            let v2 = load_vec(e, vertices.wrapping_add(corner_two << 4));
            let v1 = load_vec(e, vertices.wrapping_add(corner_one << 4));
            let corner_zero = e.mem.u32(triangle);
            let first = mulps(shufps(v1, v1, 0xc9), shufps(v2, v2, 0xd2));
            let second = mulps(shufps(v1, v1, 0xd2), shufps(v2, v2, 0xc9));
            let v0 = load_vec(e, vertices.wrapping_add(corner_zero << 4));
            let cross = mulps(subps(first, second), v0);
            let part = addss(shufps(cross, cross, 0x55), cross);
            let total = addss(shufps(cross, cross, 0xaa), part);
            sum = store_float(rounded(x87_load32(total[0].to_bits()) + x87_m32(sum)));
            triangle = triangle.wrapping_add(0x10);
            triangles = triangles.wrapping_sub(1);
        }
    }
    let six = e.mem.f64(SIX);
    let result = store_float(rounded(x87_load32(sum) / six));
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 00da0ce0
pub fn the_points_are_moved_by_the_transform_in_place(e: &mut Engine, transform: u32, points: u32) {
    let mut index = 0i32;
    if e.mem.i32(points + 4) <= 0 {
        return;
    }
    let mut offset = 0u32;
    loop {
        let data = e.mem.u32(points);
        let address = data.wrapping_add(offset);
        let v = load_vec(e, address);
        let c1 = load_vec(e, transform + 0x10);
        let c0 = load_vec(e, transform);
        let by_y = mulps(shufps(v, v, 0x55), c1);
        let by_x = mulps(shufps(v, v, 0x00), c0);
        let sum = addps(by_y, by_x);
        let c2 = load_vec(e, transform + 0x20);
        let by_z = mulps(shufps(v, v, 0xaa), c2);
        let translation = load_vec(e, transform + 0x30);
        let moved = addps(addps(sum, by_z), translation);
        store_vec(e, address, moved);
        index += 1;
        offset = offset.wrapping_add(0x10);
        if index >= e.mem.i32(points + 4) {
            break;
        }
    }
}

// Typed from 00da0d50
pub fn points_snap_to_a_grid_inside_their_bounding_box(e: &mut Engine, points: u32, levels: i32) {
    let count = e.mem.i32(points + 4);
    let mut minimum = [f32::from_bits(e.mem.u32(MAX_START)); 4];
    let mut maximum = [f32::from_bits(e.mem.u32(MIN_START)); 4];
    if count > 0 {
        let data = e.mem.u32(points);
        for index in 0..count as u32 {
            let v = load_vec(e, data.wrapping_add(16 * index));
            minimum = minps(minimum, v);
            maximum = maxps(maximum, v);
        }
    }
    let margin = [f32::from_bits(e.mem.u32(BOX_MARGIN)); 4];
    maximum = addps(maximum, margin);
    let steps = store_float(rounded(f64::from(levels) - e.mem.f64(ONE)));
    minimum = subps(minimum, margin);
    let extent = subps(maximum, minimum);
    let step_count = [f32::from_bits(steps); 4];
    let step_size = divps(extent, step_count);
    let scale = divps(step_count, extent);
    if count <= 0 {
        return;
    }
    let weight = [f32::from_bits(x87_quiet_bits(e.mem.u32(HIGH_WEIGHT))); 4];
    let mut index = 0i32;
    let mut offset = 0u32;
    loop {
        let data = e.mem.u32(points);
        let address = data.wrapping_add(offset);
        let v = load_vec(e, address);
        let zero = load_vec(e, ZERO_VECTOR);
        let scaled = mulps(subps(v, minimum), scale);
        let integers: [u32; 4] = std::array::from_fn(|lane| {
            u32::from_le_bytes(
                fistp_truncate(x87_load32(scaled[lane].to_bits())).to_le_bytes()[..4]
                    .try_into()
                    .unwrap(),
            )
        });
        let low = cvtdq2ps(psrld(pslld(integers, 16), 16));
        let high = cvtdq2ps(psrld(integers, 16));
        let rebuilt = addps(mulps(high, weight), low);
        let clamped = minps(step_count, maxps(zero, rebuilt));
        let snapped = addps(mulps(clamped, step_size), minimum);
        store_vec(e, address, snapped);
        index += 1;
        offset = offset.wrapping_add(0x10);
        if index >= e.mem.i32(points + 4) {
            break;
        }
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
