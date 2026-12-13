use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00de6390
pub fn hkp_constraint_chain_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    chain: Ptr,
    display_handler: Ptr,
    id: u32,
    tag: u32,
) {
    let drawer = this.addr();
    let data = e.mem.u32(chain.addr() + 0xc);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(drawer + 0xc0),
            display_handler
        )
    );
    let links = (e.mem.u32(chain.addr() + 0x3c) as i32).wrapping_sub(1);
    if links <= 0 {
        return;
    }
    // The next body's transform at `+0`, the current body's at `+0x40`, the pivots at
    // `+0x80` and `+0x90`.
    e.with_stack(0xa0, |e, frame| {
        let next_transform = frame.addr();
        let current_transform = frame.addr() + 0x40;
        let pivot = frame.addr() + 0x80;
        let pivot_next = frame.addr() + 0x90;
        let mut strides = [0u32; 3];
        let mut link = 0i32;
        loop {
            let bodies = e.mem.u32(chain.addr() + 0x38);
            let current = e
                .mem
                .u32(bodies.wrapping_add((link as u32).wrapping_mul(4)));
            let next = e
                .mem
                .u32(bodies.wrapping_add((link as u32).wrapping_mul(4)) + 4);
            for row in 0..4 {
                copy_vec(e, next + 0xf0 + 0x10 * row, next_transform + 0x10 * row);
                copy_vec(
                    e,
                    current + 0xf0 + 0x10 * row,
                    current_transform + 0x10 * row,
                );
            }
            for row in 0..3 {
                copy_vec(e, next_transform + 0x10 * row, drawer + 0x90 + 0x10 * row);
                copy_vec(
                    e,
                    current_transform + 0x10 * row,
                    drawer + 0x60 + 0x10 * row,
                );
            }
            copy_vec(e, next_transform + 0x30, drawer + 0x30);
            copy_vec(e, current_transform + 0x30, drawer + 0x20);
            let kind = e.vcall(data, 0x20, &args![]).u32();
            let stride = match kind {
                0x64 => Some(strides[0]),
                0x65 => Some(strides[1]),
                0x66 => Some(strides[2]),
                _ => None,
            };
            if let Some(stride) = stride {
                let points = e.mem.u32(data + 0x18).wrapping_add(stride);
                copy_vec(e, points + 0x10, pivot_next);
                copy_vec(e, points, pivot);
            }
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(drawer + 0x50),
                    Ptr::new(next_transform),
                    Ptr::new(pivot_next)
                )
            );
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(drawer + 0x40),
                    Ptr::new(current_transform),
                    Ptr::new(pivot)
                )
            );
            typed_call!(
                FAMILY,
                0x00de_44c0,
                crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, this, id, tag)
            );
            typed_call!(
                FAMILY,
                0x00de_4530,
                crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(e, this, id, tag)
            );
            e.vcall(
                display_handler.addr(),
                0x24,
                &args![drawer + 0x40, drawer + 0x50, 0xffff_0000u32, id, tag],
            );
            strides[2] = strides[2].wrapping_add(0x50);
            strides[1] = strides[1].wrapping_add(0x20);
            strides[0] = strides[0].wrapping_add(0x30);
            link += 1;
            if link >= links {
                break;
            }
        }
    });
}
