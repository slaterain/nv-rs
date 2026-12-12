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
// Typed from 00e3c3b0
pub fn starts_after_the_index(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    first_triangle_that_is_not_degenerate(e, this.addr(), index.wrapping_add(1), 0)
}
