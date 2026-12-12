use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn first_triangle_that_is_not_degenerate(
    e: &mut Engine,
    this: u32,
    start: i32,
    flag_offset: u32,
) -> i32 {
    let mut index = start;
    while index < e.mem.u32(this + 0x18) as i32 {
        let records = e.mem.u32(this + 0x14);
        let record = records.wrapping_add((index as u32).wrapping_shl(4));
        let vertices = e.mem.u32(this + 8);
        let corner = |e: &Engine, field: u32| {
            e.mem
                .u32(record + field)
                .wrapping_shl(4)
                .wrapping_add(vertices)
        };
        let (first, second, third) = (corner(e, 0), corner(e, 4), corner(e, 8));
        let tolerance = x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE));
        let flag = e.with_stack(4, |e, temporary| {
            typed_call!(
                FAMILY,
                0x00ce_b8d0,
                crate::havok::scene_ops::hkptriangleutil::hkp_triangle_util_is_degenerate(
                    e,
                    Ptr::new(temporary.addr() + flag_offset),
                    Ptr::new(first),
                    Ptr::new(second),
                    Ptr::new(third),
                    f32::from_bits(tolerance)
                )
            )
            .addr()
        });
        if e.mem.u8(flag) == 0 {
            return index;
        }
        index = index.wrapping_add(1);
    }
    -1
}
const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
// Typed from 00e3c340
pub fn without_triangles_gives_minus_one(e: &mut Engine, this: Ptr) -> i32 {
    first_triangle_that_is_not_degenerate(e, this.addr(), 0, 3)
}

// Typed from 00e3c430
pub fn builds_the_object(e: &mut Engine, this: Ptr, index: i32, out: Ptr) -> Ptr {
    let base = this.addr();
    let shifted = (index as u32).wrapping_shl(4);
    let target = out.addr();
    if target != 0 {
        let records = e.mem.u32(base + 0x14);
        let radius = x87_quiet_bits(x87_quiet_bits(e.mem.u32(base + 0x2c)));
        let flag = e.mem.u8(base + 0x30);
        let info = e.mem.u16(shifted.wrapping_add(records).wrapping_add(0xc));
        e.mem.set_u32(target + 0x10, radius);
        e.mem.set_u16(target + 6, 1);
        e.mem.set_u32(target + 8, 0);
        e.mem.set_u32(target + 0xc, 3);
        e.mem.set_u32(target, 0x010c_749c);
        e.mem.set_u16(target + 0x14, info);
        e.mem.set_u8(target + 0x16, flag);
        for word in 0..4 {
            e.mem.set_u32(target + 0x50 + 4 * word, 0);
        }
        e.mem.set_u8(target + 0x17, 0);
    }
    for (field, destination) in [(0u32, 0x20u32), (4, 0x30), (8, 0x40)] {
        let records = e.mem.u32(base + 0x14);
        let vertex = e
            .mem
            .u32(shifted.wrapping_add(records).wrapping_add(field))
            .wrapping_shl(4)
            .wrapping_add(e.mem.u32(base + 8));
        for word in 0..4u32 {
            let value = e.mem.u32(vertex + 4 * word);
            e.mem
                .set_u32(target.wrapping_add(destination + 4 * word), value);
        }
    }
    out
}
