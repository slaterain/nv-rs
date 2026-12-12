use super::layouts::HkDebugDisplay;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DISPLAY_LINE: u32 = 0x00c9_86c0;
const TRANSFORM_POINT: u32 = 0x00c7_f7a0;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00c98780
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_transformed_line_puts_both_points_through_the_transform(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    from: u32,
    to: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let base = (block.addr() + 0xf) & !0xf;
        let (first, second) = (base + 0x10, base);
        e.call(TRANSFORM_POINT, &args![first, transform, from]);
        e.call(TRANSFORM_POINT, &args![second, transform, to]);
        e.call(
            DISPLAY_LINE,
            &args![this, first, second, colour, id_a, id_b],
        );
    });
}

// Typed from 00c98b60
pub fn the_axes_cross_runs_a_line_through_the_centre_along_each_axis(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    centre: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x80, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (axis_at, minus_at, plus_at) = (frame + 0x10, frame + 0x30, frame + 0x40);
        for lane in 0..3u32 {
            store_vec(e, axis_at, [0.0; 4]);
            e.mem.set_f32(axis_at + 4 * lane, x87_quiet(size));
            let a = load_vec(e, centre);
            let axis = load_vec(e, axis_at);
            store_vec(e, plus_at, zip_with(a, axis, |x, y| x + y));
            store_vec(e, minus_at, zip_with(a, axis, |x, y| x - y));
            e.call(
                DISPLAY_LINE,
                &args![this, plus_at, minus_at, colour, id_a, id_b],
            );
        }
    });
}

// Typed from 00c98be0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_transformed_axes_draw_the_axes_through_the_transformed_point(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    point: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let local = (block.addr() + 0xf) & !0xf;
        e.call(TRANSFORM_POINT, &args![local, transform, point]);
        typed_call!(FAMILY,0x00c9_8b60, crate::havok::record_ops::hkdebugdisplay::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(e, this, local, x87_quiet(size), colour, id_a, id_b));
    });
}

// Typed from 00c98c30
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_row_transformed_axes_use_the_other_transform_routine(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    point: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let local = (block.addr() + 0xf) & !0xf;
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(local), Ptr::new(transform), Ptr::new(point)));
        typed_call!(FAMILY,0x00c9_8b60, crate::havok::record_ops::hkdebugdisplay::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(e, this, local, x87_quiet(size), colour, id_a, id_b));
    });
}

// Typed from 00c99590
pub fn removing_the_last_handler_just_lowers_the_count(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    handler: u32,
) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let count = e.get(this, HkDebugDisplay::handlerCount);
    if count > 0 {
        let handlers = e.get(this, HkDebugDisplay::handlers).addr();
        let mut index = 0i32;
        loop {
            if e.mem
                .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)))
                == handler
            {
                let new_count = e.get(this, HkDebugDisplay::handlerCount).wrapping_sub(1);
                e.set(this, HkDebugDisplay::handlerCount, new_count);
                if new_count != index {
                    let handlers = e.get(this, HkDebugDisplay::handlers).addr();
                    let last = e
                        .mem
                        .u32(handlers.wrapping_add((new_count as u32).wrapping_mul(4)));
                    e.mem
                        .set_u32(handlers.wrapping_add((index as u32).wrapping_mul(4)), last);
                }
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}
