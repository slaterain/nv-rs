use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;

const DRAW_BODY_FRAMES: u32 = 0x00de_4530;
const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;
const HALF_F32: u32 = 0x0101_6248;
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00de7580
pub fn hkp_stiff_spring_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    display_handler: Ptr,
    id: u32,
    tag: u32,
) {
    let base = this.addr();
    let display = display_handler.addr();
    let data = e.mem.u32(constraint.addr() + 0xc);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(base + 0xc0),
            Ptr::new(display)
        )
    );
    e.with_stack(0x90, |e, frame| {
        let transform_a = frame.addr();
        let transform_b = frame.addr() + 0x40;
        let stop_point = frame.addr() + 0x80;
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(base),
                constraint,
                Ptr::new(transform_a),
                Ptr::new(transform_b)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x50),
                Ptr::new(transform_a),
                Ptr::new(data + 0x30)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(base + 0x40),
                Ptr::new(transform_b),
                Ptr::new(data + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, Ptr::new(base), id, tag)
        );
        e.call(DRAW_BODY_FRAMES, &args![base, id, tag]);
        let length = x87_quiet(e.mem.f32(data + 0x44));
        let start = load_vec(e, base + 0x40);
        let end = load_vec(e, base + 0x50);
        let delta = zip_with(end, start, |end, start| end - start);
        let squares = delta.map(|lane| lane * lane);
        let inverse = inverse_length(e, sum3(squares));
        let direction = delta.map(|lane| inverse * lane);
        let stop = zip_with(direction, start, |direction, start| {
            length * direction + start
        });
        let vtable = e.mem.u32(display);
        let half = x87_quiet(e.global::<f32>(HALF_F32));
        let color = e
            .call(RGB_FROM_FLOATS, &args![0.0f32, half, 1.0f32, 1.0f32])
            .u32();
        store_vec(e, stop_point, stop);
        let draw_line = e.mem.u32(vtable + 0x24);
        let line = args![display, base + 0x40, stop_point, color, id, tag];
        e.call(draw_line, &line);
        e.vcall(
            display,
            0x24,
            &args![stop_point, base + 0x50, 0xffff_0000u32, id, tag],
        );
    });
}
