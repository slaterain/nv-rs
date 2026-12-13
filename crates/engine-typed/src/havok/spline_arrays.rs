//! hkArray storage and knot operations used by spline fitting.
use crate::havok::{
    self,
    spatial_ops::{knot_search, support_114_vector_copy as vector},
    FAMILY,
};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_add, x87_div, x87_load32, x87_store32, x87_sub},
};
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e));
    e.mem.u32(router + 16)
}
fn data(e: &Engine, array: Ptr, i: i32) -> u32 {
    e.mem
        .u32(array.addr())
        .wrapping_add(4u32.wrapping_mul(i as u32))
}
fn get(e: &Engine, array: Ptr, i: i32) -> f32 {
    havok::quiet(e.mem.f32(data(e, array, i)))
}
fn set(e: &mut Engine, array: Ptr, i: i32, v: f32) {
    e.mem.set_f32(data(e, array, i), v);
}
fn wide(v: f32) -> f64 {
    x87_load32(v.to_bits())
}
fn stored(v: f64) -> f32 {
    f32::from_bits(x87_store32(v))
}
pub(super) fn resize(e: &mut Engine, array: Ptr, n: i32, width: i32) {
    let alloc = Ptr::new(allocator(e));
    let cap = e.mem.i32(array.addr() + 8) & 0x3fff_ffff;
    if n > cap {
        let next = n.max(cap * 2);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            havok::world::reserve(e, alloc, array, next, width)
        );
    }
    e.mem.set_u32(array.addr() + 4, n as u32);
}
pub(super) fn allocate(e: &mut Engine, array: Ptr, n: i32, width: i32, size: u32) {
    let alloc = allocator(e);
    let (buffer, count, capacity) = if n > 0 {
        e.mem.set_u32(size, n.wrapping_mul(width) as u32);
        let buffer = e.vcall(alloc, 12, &[size]).u32();
        let capacity = e.mem.i32(size) / width;
        (buffer, (n as u32), (capacity as u32))
    } else {
        (0, 0, 0x8000_0000)
    };
    e.mem.set_u32(array.addr(), buffer);
    e.mem.set_u32(array.addr() + 4, count);
    e.mem.set_u32(array.addr() + 8, capacity);
}
pub(super) fn release(e: &mut Engine, array: Ptr, width: u32) {
    let alloc = allocator(e);
    let cap = e.mem.i32(array.addr() + 8);
    e.mem.set_u32(array.addr() + 4, 0);
    if cap >= 0 {
        e.vcall(
            alloc,
            16,
            &[
                e.mem.u32(array.addr()),
                width.wrapping_mul((cap as u32) & 0x3fff_ffff),
            ],
        );
    }
}
// Typed from 00e568f0
pub fn chord_parameters(e: &mut Engine, last: i32, controls: Ptr, out: Ptr) {
    e.with_stack(0x200, |e, frame| {
        resize(e, out, last + 1, 4);
        set(e, out, 0, 0.0);
        for i in 1..=last {
            let current = Ptr::new(data(e, controls, i * 4));
            let previous = Ptr::new(current.addr() - 16);
            let tmp = Ptr::new(frame.addr() + 0xf0);
            let delta = typed_call!(
                FAMILY,
                0x00e5_32b0,
                vector::vector_difference_into_a_result(e, current, tmp, previous)
            );
            let length = typed_call!(
                FAMILY,
                0x00e5_4ae0,
                vector::length_uses_the_crt_square_root(e, delta)
            );
            let total = stored(x87_add(wide(length), wide(get(e, out, i - 1))));
            set(e, out, i, total);
        }
        for i in 1..last {
            let u = stored(x87_div(wide(get(e, out, i)), wide(get(e, out, last))));
            set(e, out, i, u);
        }
        set(e, out, last, 1.0);
    })
}
// Typed from 00e57210
pub fn repeat_knots(e: &mut Engine, knots: Ptr, count: i32) -> i32 {
    let distinct = typed_call!(
        FAMILY,
        0x00e5_4840,
        knot_search::distinct_count(e, knots, count)
    );
    let mut dst = count + distinct;
    resize(e, knots, dst + 1, 4);
    for i in (1..=count).rev() {
        let value = get(e, knots, i);
        if value != get(e, knots, i - 1) {
            set(e, knots, dst, value);
            dst -= 1;
        }
        set(e, knots, dst, value);
        dst -= 1;
    }
    let first = get(e, knots, 0);
    set(e, knots, dst, first);
    distinct - 2
}
// Typed from 00e57370
pub fn compact_knots(e: &mut Engine, knots: Ptr, count: i32) -> i32 {
    let mut kept = 0;
    for i in 0..count {
        let value = get(e, knots, i);
        if value == get(e, knots, i + 1) {
            set(e, knots, kept, value);
            kept += 1;
        }
    }
    let end = get(e, knots, count);
    set(e, knots, kept, end);
    resize(e, knots, kept + 1, 4);
    count - kept - 1
}
// Typed from 00e57490
#[allow(clippy::too_many_arguments)]
pub fn spans_covered(
    e: &mut Engine,
    out: Ptr,
    last: i32,
    degree: i32,
    knots: Ptr,
    count: i32,
    parameters: Ptr,
    margin: f32,
) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        let base = frame.addr() + 0x1dc;
        let marks = Ptr::new(base + 12);
        allocate(e, marks, last + 1, 1, base + 20);
        let flags = e.mem.u32(marks.addr());
        if last >= 0 {
            e.call(0x00ec_61c0, &[flags, 0, ((last + 1) as u32)]);
        }
        for i in 0..=count {
            let u = get(e, parameters, i);
            let span = typed_call!(
                FAMILY,
                0x00e5_3830,
                havok::agent_ops::support_114_knot_span_search::knot_span_search(
                    e, last, degree, u, knots
                )
            );
            let left = stored(x87_add(wide(get(e, knots, span)), wide(margin)));
            if (span == last || left <= u)
                && u <= stored(x87_sub(wide(get(e, knots, span + 1)), wide(margin)))
            {
                e.mem.set_u8(flags.wrapping_add((span - degree) as u32), 1);
            }
        }
        let mut covered = true;
        for i in 0..=last {
            let tmp = Ptr::new(base + 56);
            let changed = typed_call!(
                FAMILY,
                0x00e5_48f0,
                knot_search::mark_change(e, tmp, degree + i, knots, last + degree + 1)
            );
            if e.mem.u8(changed.addr()) != 0 && e.mem.u8(flags + (i as u32)) == 0 {
                covered = false;
                break;
            }
        }
        e.mem.set_u8(out.addr(), u8::from(covered));
        release(e, marks, 1);
        out
    })
}
