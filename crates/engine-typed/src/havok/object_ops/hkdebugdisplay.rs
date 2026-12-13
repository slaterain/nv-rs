use super::layouts::HkDebugDisplay;
use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const SLOT_SET_GEOMETRY_COLOR: u32 = 0xc;
fn forward_to_handlers(e: &mut Engine, this: Ptr<HkDebugDisplay>, slot: u32, words: &[u32]) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let mut index = 0i32;
    while e.get(this, HkDebugDisplay::handlerCount) > index {
        let handlers = e.get(this, HkDebugDisplay::handlers).addr();
        let handler = e
            .mem
            .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(handler, slot, words);
        index = index.wrapping_add(1);
    }
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const QS_TRANSFORM_FROM_TRANSFORM: u32 = 0x00ce_52e0;
const SLOT_DISPLAY_LINE: u32 = 0x24;

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const DISPLAY_ROTATED_LINE: u32 = 0x00c9_9610;
const DISPLAY_AXIS_ARROWS: u32 = 0x00c9_9720;
// Typed from 00c984a0
pub fn hk_debug_display_set_geometry_color(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_SET_GEOMETRY_COLOR, &[a, b, c]);
}

// Typed from 00c987e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_qs_transformed_line_makes_the_transform_first(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    from: u32,
    to: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x50, |e, block| {
        let local = (block.addr() + 0xf) & !0xf;
        e.call(QS_TRANSFORM_FROM_TRANSFORM, &args![local, transform]);
        typed_call!(FAMILY,0x00c9_8780, crate::havok::record_ops::hkdebugdisplay::the_transformed_line_puts_both_points_through_the_transform(e, this, local, from, to, colour, id_a, id_b));
    });
}

// Typed from 00c98820
pub fn the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    start: u32,
    offset: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let sum_at = (block.addr() + 0xf) & !0xf;
        let sum = zip_with(load_vec(e, start), load_vec(e, offset), |a, b| a + b);
        store_vec(e, sum_at, sum);
        let mut index = 0i32;
        while e.get(this, HkDebugDisplay::handlerCount) > index {
            let handlers = e.get(this, HkDebugDisplay::handlers).addr();
            let handler = e
                .mem
                .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(
                handler,
                SLOT_DISPLAY_LINE,
                &args![start, sum_at, colour, id_a, id_b],
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c995f0
pub fn clearing_empties_the_list_under_the_lock(e: &mut Engine, this: Ptr<HkDebugDisplay>) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.set(this, HkDebugDisplay::handlerCount, 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

// Typed from 00c996e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_rotated_line_of_a_transform_makes_the_qs_transform_first(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    point: u32,
    vector: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x50, |e, block| {
        let local = (block.addr() + 0xf) & !0xf;
        e.call(QS_TRANSFORM_FROM_TRANSFORM, &args![local, transform]);
        e.call(
            DISPLAY_ROTATED_LINE,
            &args![this, local, point, vector, colour, id_a, id_b],
        );
    });
}

// Typed from 00c99870
pub fn the_axis_arrows_of_a_transform_make_the_qs_transform_and_quiet_the_size(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    transform: u32,
    size: f32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x50, |e, block| {
        let local = (block.addr() + 0xf) & !0xf;
        e.call(QS_TRANSFORM_FROM_TRANSFORM, &args![local, transform]);
        e.call(
            DISPLAY_AXIS_ARROWS,
            &args![this, local, x87_quiet(size), id_a, id_b],
        );
    });
}

// Typed from 00c99f80
pub fn allocates_and_hands_the_block_to_the_constructor(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x18u32]).u32();
    e.mem.set_u16(block + 4, 0x18);
    e.call(0x00c9_9eb0, &args![block]).u32()
}
