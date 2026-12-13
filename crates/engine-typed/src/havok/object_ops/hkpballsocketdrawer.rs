use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DRAW_BODY_FRAMES: u32 = 0x00de_4530;
// Typed from 00de8090
pub fn hkp_ball_socket_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    id: u32,
    tag: u32,
) {
    let base = this.addr();
    let data = e.mem.u32(constraint + 0xc).wrapping_add(0x10);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(base + 0xc0),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x80, |e, blocks| {
        let first = blocks.addr();
        let second = first + 0x40;
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(base),
                Ptr::new(constraint),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x50),
                Ptr::new(first),
                Ptr::new(data.wrapping_add(0x20))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x40),
                Ptr::new(second),
                Ptr::new(data.wrapping_add(0x10))
            )
        );
    });
    typed_call!(
        FAMILY,
        0x00de_44c0,
        crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, Ptr::new(base), id, tag)
    );
    e.call(DRAW_BODY_FRAMES, &args![base, id, tag]);
    e.vcall(
        display_handler,
        0x24,
        &args![base + 0x40, base + 0x50, 0xffff_0000u32, id, tag],
    );
}
