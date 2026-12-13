use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUARTER: u32 = 0x0101_622c;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00de7020
pub fn hkp_point_to_path_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    id: u32,
    tag: u32,
) {
    let base = this.addr();
    let data = e.mem.u32(constraint + 0xc);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(base + 0xc0),
            Ptr::new(display_handler)
        )
    );
    // The frame's slots are addressed from the stack pointer after the prologue; the block
    // starts 0xc bytes above it.
    e.with_stack(0x104, |e, frame| {
        let f = frame.addr().wrapping_sub(0xc);
        let first_block = f + 0x50;
        let product = f + 0x90;
        let second_block = f + 0xd0;
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(base),
                Ptr::new(constraint),
                Ptr::new(first_block),
                Ptr::new(second_block)
            )
        );
        copy_vec(e, first_block + 0x30, base + 0x50);
        let runtime = e.mem.u32(constraint + 0x14).wrapping_add(0xf0);
        typed_call!(
            FAMILY,
            0x00de_e820,
            crate::havok::sdk::hkppointtopathconstraintdata::point_to_path_calc_pivot(
                e,
                Ptr::new(data),
                runtime,
                base + 0x40
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(base),
                id,
                tag
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, Ptr::new(base), id, tag)
        );
        if e.mem.u32(data + 0x18) == 0 {
            return;
        }
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(product),
                Ptr::new(first_block),
                Ptr::new(data + 0x70)
            )
        );
        let path = e.mem.u32(data + 0x18);
        if path == 0 {
            return;
        }
        e.mem.set_u32(f + 0x10, 0);
        e.mem.set_u32(f + 0x14, 0);
        e.mem.set_u32(f + 0x18, 0x8000_0000);
        e.vcall(path, 0x2c, &args![f + 0x10]);
        let count = e.mem.i32(f + 0x14);
        if count > 1 {
            let mut remaining = count - 1;
            let mut offset = 0x10u32;
            loop {
                let points = e.mem.u32(f + 0x10);
                copy_vec(e, points.wrapping_add(offset), f + 0x20);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(f + 0x40),
                        Ptr::new(product),
                        Ptr::new(f + 0x20)
                    )
                );
                let points = e.mem.u32(f + 0x10);
                copy_vec(e, points.wrapping_add(offset).wrapping_sub(0x10), f + 0x20);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(f + 0x30),
                        Ptr::new(product),
                        Ptr::new(f + 0x20)
                    )
                );
                let green = x87_quiet_bits(e.mem.u32(QUARTER));
                let colour = typed_call!(
                    FAMILY,
                    0x00ca_bb30,
                    crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
                        e,
                        0.0,
                        f32::from_bits(green),
                        1.0,
                        1.0
                    )
                );
                e.vcall(
                    display_handler,
                    0x24,
                    &args![f + 0x40, f + 0x30, colour, id, tag],
                );
                offset = offset.wrapping_add(0x10);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(f + 0x18);
        e.mem.set_u32(f + 0x14, 0);
        if capacity & 0x8000_0000 == 0 {
            let points = e.mem.u32(f + 0x10);
            e.vcall(
                allocator,
                0x10,
                &args![points, (capacity & 0x3fff_ffff) << 4],
            );
        }
    });
}
