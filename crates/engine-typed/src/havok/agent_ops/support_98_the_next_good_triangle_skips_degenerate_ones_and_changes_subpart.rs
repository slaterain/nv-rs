use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SLOT_GET_TRIANGLE: u32 = 0x14;
const SUBPART_SIZE: u32 = 0x38;
fn subpart_of(key: u32, bits: u32) -> u32 {
    key >> (0x20u32.wrapping_sub(bits) & 31)
}
fn triangle_in_subpart(key: u32, bits: u32) -> u32 {
    (0xffff_ffffu32 >> (bits & 31)) & key
}
fn triangle_is_degenerate(e: &mut Engine, triangle: u32, flag: u32) -> bool {
    let tolerance = tolerance_bits(e);
    let at = typed_call!(
        FAMILY,
        0x00ce_b8d0,
        crate::havok::scene_ops::hkptriangleutil::hkp_triangle_util_is_degenerate(
            e,
            Ptr::new(flag),
            Ptr::new(triangle + 0x20),
            Ptr::new(triangle + 0x30),
            Ptr::new(triangle + 0x40),
            f32::from_bits(tolerance)
        )
    )
    .addr();
    e.mem.u8(at) != 0
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn tolerance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE))
}
const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
// Typed from 00dccc30
pub fn the_next_good_triangle_skips_degenerate_ones_and_changes_subpart(
    e: &mut Engine,
    this: u32,
    key: u32,
) -> u32 {
    // The exe aligns ESP, then `SUB ESP,0x214` and three pushes: a 0x220-byte frame, the triangle
    // buffer at +0x20 (00dccca3), the answer byte at +0x1b (00dcccca).
    with_aligned_frame(e, 0x220, |e, frame| {
        let buffer = frame + 0x20;
        let bits = e.mem.u32(this + 0x20);
        let mut subpart = subpart_of(key, bits);
        let mut triangle = triangle_in_subpart(key, bits);
        let mut offset = subpart.wrapping_mul(SUBPART_SIZE);
        loop {
            let subparts = e.mem.u32(this + 0x24);
            triangle = triangle.wrapping_add(1);
            let count = e.mem.i32(offset.wrapping_add(subparts).wrapping_add(0x1c));
            if triangle as i32 >= count {
                subpart = subpart.wrapping_add(1);
                offset = offset.wrapping_add(SUBPART_SIZE);
                if subpart >= e.mem.u32(this + 0x28) {
                    break 0xffff_ffff;
                }
                triangle = 0;
            }
            let bits = e.mem.u32(this + 0x20);
            let candidate = (subpart << (0x20u32.wrapping_sub(bits) & 31)) | triangle;
            let shape = e
                .vcall(this, SLOT_GET_TRIANGLE, &args![candidate, buffer])
                .u32();
            if !triangle_is_degenerate(e, shape, frame + 0x1b) {
                break candidate;
            }
        }
    })
}
