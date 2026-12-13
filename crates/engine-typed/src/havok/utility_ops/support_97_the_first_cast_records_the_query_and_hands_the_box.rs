use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAST_FIRST: u32 = 0x00df_2750;
struct CastArguments {
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
}
fn cast_setup(e: &mut Engine, this: u32, shift: u32, a: &CastArguments, frame: u32) {
    e.mem.set_u32(this + 0xc + shift, a.arg6);
    e.mem.set_u32(this + 8 + shift, a.arg3);
    e.mem.set_u32(this + 0x10 + shift, a.arg7);
    e.mem.set_u32(this + 0x14 + shift, a.arg1);
    e.mem.set_u32(this + 4 + shift, a.arg2);
    let node = e.mem.u32(a.arg1);
    let word = e.mem.u32(node + 0xc);
    e.mem.set_u32(this + 0x18 + shift, word);
    for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(a.arg4 + offset);
        e.mem.set_u32(this + 0x20 + offset, word);
    }
    for (from, to) in [(0x20u32, 0x40u32), (0x30, 0x50), (0x40, 0x60)] {
        let vector = load_vec(e, a.arg4 + from);
        store_vec(e, this + to, vector);
    }
    e.mem.set_u32(this + 0x88, a.arg5);
    let radius = x87_quiet_bits(e.mem.u32(a.arg2 + 0x14));
    e.mem.set_u32(frame + 0x1c, radius);
    let transform = e.mem.u32(a.arg1 + 8);
    let translation = load_vec(e, transform + 0x30);
    let origin = load_vec(e, a.arg2);
    let difference = subps(origin, translation);
    store_vec(e, this + 0x70, difference);
    store_vec(e, frame + 0x20, difference);
    let squares = mulps(difference, difference);
    let y = shufps(squares, squares, 0x55);
    let z = shufps(squares, squares, 0xaa);
    let partial = addss(y, squares);
    let total = addss(z, partial);
    let length = sqrtss(total, total);
    e.mem.set_f32(frame + 0x18, length[0]);
    let stored = x87_quiet_bits(e.mem.u32(frame + 0x18));
    e.mem.set_u32(this + 0x84, stored);
    let radius_again = x87_quiet_bits(e.mem.u32(frame + 0x1c));
    e.mem.set_u32(this + 0x28, radius_again);
    let object = e.mem.u32(a.arg1);
    let shape_transform = e.mem.u32(a.arg1 + 8);
    let tolerance = x87_quiet_bits(e.mem.u32(a.arg2 + 0x14));
    e.vcall(
        object,
        0x1c,
        &args![shape_transform, f32::from_bits(tolerance), frame + 0x30],
    );
    let padding = [f32::from_bits(e.mem.u32(PADDING)), 0.0, 0.0, 0.0];
    let box_scale = load_vec(e, BOX_SCALE);
    let maximum = load_vec(e, frame + 0x40);
    let minimum = load_vec(e, frame + 0x30);
    let padding_all = shufps(padding, padding, 0);
    let scale = subps(box_scale, padding_all);
    let scaled_minimum = mulps(scale, minimum);
    let scaled_maximum = mulps(maximum, padding_all);
    let first_distance = x87_quiet_bits(e.mem.u32(a.arg2 + 0x10));
    e.mem.set_u32(this + 0x80, first_distance);
    let first = addps(scaled_minimum, scaled_maximum);
    store_vec(e, frame + 0x50, first);
    let moved = addps(first, load_vec(e, frame + 0x20));
    store_vec(e, frame + 0x60, moved);
    let extent = subps(maximum, minimum);
    let broadcast = shufps(padding, padding, 0);
    store_vec(e, frame + 0x70, mulps(broadcast, extent));
}
const BOX_SCALE: u32 = 0x010e_c7f0;
const PADDING: u32 = 0x0101_6248;
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn sqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    let root = if source[0].is_nan() {
        sse_quiet(source[0])
    } else {
        source[0].sqrt()
    };
    [root, dest[1], dest[2], dest[3]]
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
const CAST_SECOND: u32 = 0x00d1_c2b0;
// Typed from 00d984b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_first_cast_records_the_query_and_hands_the_box(
    e: &mut Engine,
    this: Ptr,
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    let this = this.addr();
    let arguments = CastArguments {
        arg1: a1,
        arg2: a2,
        arg3: a3,
        arg4: a4,
        arg5: a5,
        arg6: a6,
        arg7: a7,
    };
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        cast_setup(e, this, 0, &arguments, frame);
        let ray_float = x87_quiet_bits(e.mem.u32(a5));
        e.call(
            CAST_FIRST,
            &args![
                frame + 0x17,
                a0,
                frame + 0x50,
                this,
                f32::from_bits(ray_float)
            ],
        )
        .u32()
    })
}

// Typed from 00d9a220
pub fn the_float_getters_run_and_return_the_stored_fraction(
    e: &mut Engine,
    this: Ptr,
    arg: u32,
) -> f32 {
    let word = e.mem.u32(arg + 0x20);
    typed_call!(FAMILY,0x00d9_a070, crate::havok::dispatch_ops::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction::the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(e, this, word));
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr() + 0x1c)))
}

// Typed from 00d9a240
pub fn the_float_getters_run_and_return_the_stored_fraction_ov2(
    e: &mut Engine,
    this: Ptr,
    arg: u32,
) -> f32 {
    let word = e.mem.u32(arg + 0xc);
    typed_call!(FAMILY,0x00d9_a070, crate::havok::dispatch_ops::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction::the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(e, Ptr::<()>::new(this.addr().wrapping_sub(4)), word));
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr() + 0x18)))
}

// Typed from 00d9a2a0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_second_cast_shifts_the_fields_and_ends_in(
    e: &mut Engine,
    this: Ptr,
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    let this = this.addr();
    let arguments = CastArguments {
        arg1: a1,
        arg2: a2,
        arg3: a3,
        arg4: a4,
        arg5: a5,
        arg6: a6,
        arg7: a7,
    };
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        cast_setup(e, this, 4, &arguments, frame);
        let ray_float = x87_quiet_bits(e.mem.u32(a2 + 0x10));
        e.call(
            CAST_SECOND,
            &args![
                a0,
                frame + 0x30,
                frame + 0x50,
                this + 4,
                f32::from_bits(ray_float),
                0u32,
                0u32
            ],
        )
        .u32()
    })
}
