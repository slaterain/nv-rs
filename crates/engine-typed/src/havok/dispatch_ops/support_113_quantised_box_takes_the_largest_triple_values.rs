use super::{addps, load_vec_wrapping as load_vec, mulps, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn scaled_offset(e: &Engine, parts: [f32; 3], scale: f32, base: u32) -> Vec4 {
    let lane_three = f32::from_bits(e.mem.u32(LANE_THREE));
    let packed = [parts[0], parts[1], parts[2], lane_three];
    let scaled = mulps(packed, [scale; 4]);
    addps(scaled, load_vec(e, base))
}
const LANE_THREE: u32 = 0x0101_1d78;

fn quantised_corner(e: &mut Engine, this: u32, index: u32, scale: f32, out: u32) {
    let table = e.mem.u32(this.wrapping_add(0x10));
    let parts = quantised_parts(e, table.wrapping_add(index.wrapping_mul(2)));
    let corner = scaled_offset(e, parts, scale, this);
    store_vec(e, out, corner);
}
fn quantised_parts(e: &Engine, address: u32) -> [f32; 3] {
    [
        f32::from(e.mem.u16(address)),
        f32::from(e.mem.u16(address.wrapping_add(2))),
        f32::from(e.mem.u16(address.wrapping_add(4))),
    ]
}
// Typed from 00e3cc20
pub fn quantised_box_takes_the_largest_triple_values(
    e: &mut Engine,
    table: u32,
    base: u32,
    scale: f32,
    out: u32,
    factor: u32,
) {
    let data = e.mem.u32(table);
    let groups = e.mem.i32(table.wrapping_add(4)) / 3;
    let (mut max_x, mut max_y, mut max_z) = (0u16, 0u16, 0u16);
    if groups > 0 {
        let mut cursor = data;
        for _ in 0..groups {
            max_x = max_x.max(e.mem.u16(cursor));
            max_y = max_y.max(e.mem.u16(cursor.wrapping_add(2)));
            max_z = max_z.max(e.mem.u16(cursor.wrapping_add(4)));
            cursor = cursor.wrapping_add(6);
        }
    }
    let parts = [f32::from(max_x), f32::from(max_y), f32::from(max_z)];
    let upper = scaled_offset(e, parts, scale, base);
    store_vec(e, out.wrapping_add(0x10), upper);
    let lower = load_vec(e, base);
    store_vec(e, out, lower);
    let times = load_vec(e, factor);
    let upper = mulps(load_vec(e, out.wrapping_add(0x10)), times);
    store_vec(e, out.wrapping_add(0x10), upper);
    let lower = load_vec(e, out);
    let times = load_vec(e, factor);
    store_vec(e, out, mulps(lower, times));
}

// Typed from 00e3cd50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn three_corners_are_scaled_and_offset(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    scale: f32,
    out_first: u32,
    out_second: u32,
    out_third: u32,
) {
    let this = this.addr();
    quantised_corner(e, this, first, scale, out_first);
    quantised_corner(e, this, second, scale, out_second);
    quantised_corner(e, this, third, scale, out_third);
}
