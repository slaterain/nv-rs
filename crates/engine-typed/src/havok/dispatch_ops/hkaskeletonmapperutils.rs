use super::{add_lanes, load_bits, load_vec, mul, shufps, store_bits, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn store_identity_transform(e: &mut Engine, at: u32) {
    store_bits(e, at, [0; 4]);
    let rotation = load_bits(e, IDENTITY_QUATERNION);
    store_bits(e, at + 0x10, rotation);
    let one = e.mem.u32(FLOAT_ONE);
    store_bits(e, at + 0x20, [one; 4]);
}
const FLOAT_ONE: u32 = 0x0101_2068;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

const MESSAGE_INVALID: u32 = 0x010c_bb44;
const MESSAGE_TOLERANCE: u32 = 0x010c_bbd8;
const MESSAGE_UNSUPPORTED: u32 = 0x010c_bb58;
const MESSAGE_ZERO_LENGTH: u32 = 0x010c_bb78;
const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;
fn inverse_compose(e: &mut Engine, a: u32, b: u32, out: u32) {
    let bias = load_vec(e, ROTATION_BIAS);
    let translation = load_vec(e, a);
    let rotation = load_vec(e, a + 0x10);
    let scale = load_vec(e, a + 0x20);
    let forward = sub(
        mul(
            shufps(translation, translation, 0xc9),
            shufps(rotation, rotation, 0xd2),
        ),
        mul(
            shufps(translation, translation, 0xd2),
            shufps(rotation, rotation, 0xc9),
        ),
    );
    let moved = rotate_twice(forward, translation, rotation, bias);
    let negated = xor_bits(moved, load_bits(e, SIGN_MASK));
    let conjugate = xor_bits(load_vec(e, a + 0x10), load_bits(e, CONJUGATE_MASK));
    let ones = load_vec(e, ONES);
    let reciprocal_input = shufps(scale, unpckhps(scale, ones), 0xc4);
    let inverse_scale = and_bits(
        reciprocal_input.map(refined_reciprocal),
        load_bits(e, XYZ_MASK),
    );
    let b_translation = load_vec(e, b);
    let backward = rotate_twice(
        cross(conjugate, b_translation),
        b_translation,
        conjugate,
        bias,
    );
    store_vec(e, out, add_lanes(backward, negated));
    e.with_stack(0x10, |e, copy| {
        store_vec(e, copy.addr(), conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(out + 0x10),
                Ptr::new(copy.addr()),
                Ptr::new(b + 0x10)
            )
        );
    });
    let b_scale = load_vec(e, b + 0x20);
    store_vec(e, out + 0x20, mul(b_scale, inverse_scale));
}
fn length_of(v: Vec4) -> f32 {
    sum3(mul(v, v)).sqrt()
}
fn report(e: &mut Engine, message: u32, id: u32, line: u32) {
    e.with_stack(0x40, |e, builder| {
        e.with_stack(0x20c, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), buffer, 0x200u32));
            e.call(REPORT_BUILDER_TEXT, &args![builder, message]);
            let sink = e.global::<u32>(REPORT_SINK);
            e.vcall(sink, 0xc, &args![1u32, id, buffer, REPORT_FILE, line]);
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
const REPORT_FILE: u32 = 0x010c_bab0;
const REPORT_SINK: u32 = 0x0126_8360;
const ROTATION_BIAS: u32 = 0x010c_71e0;
const XYZ_MASK: u32 = 0x010c_4c10;
fn and_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}
fn rotate_twice(cross_term: Vec4, v: Vec4, q: Vec4, bias: Vec4) -> Vec4 {
    let dot = sum3(mul(q, v));
    let w = splat(q, 3);
    let weighted = add_lanes(mul(w, w), bias);
    let r = add_lanes(
        mul(cross_term, w),
        add_lanes(mul(weighted, v), mul([dot; 4], q)),
    );
    add_lanes(r, r)
}
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
const ONES: u32 = 0x010c_7170;
const SIGN_MASK: u32 = 0x010c_44d0;

fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn copy_pair_array(e: &mut Engine, array: u32, source: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let source_size = e.mem.i32(source + 4);
    let size = e.mem.i32(array + 4);
    let common = if source_size > size {
        size
    } else {
        source_size
    };
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < source_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if source_size < doubled {
            doubled
        } else {
            source_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                8u32 as i32
            )
        );
    }
    let source_data = e.mem.u32(source);
    let data = e.mem.u32(array);
    if common > 0 {
        for index in 0..common as u32 {
            let word = e.mem.u32(source_data.wrapping_add(8 * index));
            e.mem.set_u32(data.wrapping_add(8 * index), word);
            let word = e.mem.u32(source_data.wrapping_add(8 * index + 4));
            e.mem.set_u32(data.wrapping_add(8 * index + 4), word);
        }
    }
    let mut from = source_data.wrapping_add((common as u32).wrapping_mul(8));
    let mut to = data.wrapping_add((common as u32).wrapping_mul(8));
    let mut remaining = source_size.wrapping_sub(common);
    while remaining > 0 {
        if to != 0 {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            let word = e.mem.u32(from + 4);
            e.mem.set_u32(to + 4, word);
        }
        from = from.wrapping_add(8);
        to = to.wrapping_add(8);
        remaining -= 1;
    }
    e.mem.set_i32(array + 4, source_size);
}
// Typed from 00ce5430
pub fn makes_an_empty_chain_mapping(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at, 0);
    e.mem.set_u16(at + 4, 0);
    e.mem.set_u16(at + 2, 0);
    e.mem.set_u16(at + 6, 0);
    store_identity_transform(e, at + 0x10);
    store_identity_transform(e, at + 0x40);
    this
}

// Typed from 00ce5a70
pub fn hka_skeleton_mapper_utils_compute_mapping_transform(
    e: &mut Engine,
    mode: u32,
    a: Ptr,
    b: Ptr,
    out: Ptr,
    tolerance: f32,
    fallback_scale: f32,
) {
    let (a, b, out) = (a.addr(), b.addr(), out.addr());
    if mode == 0 {
        inverse_compose(e, a, b, out);
    } else if mode == 1 {
        let tolerance = x87_quiet(tolerance);
        if tolerance < 0.0 {
            report(e, MESSAGE_TOLERANCE, 0xabba_39c3, 0x34e);
        }
        let length_a = length_of(load_vec(e, a));
        let length_b = length_of(load_vec(e, b));
        let small_a = length_a <= tolerance;
        let small_b = length_b <= tolerance;
        let scale = if !small_a && !small_b {
            crate::native::to_float(f64::from(length_b) / f64::from(length_a))
        } else {
            if small_a != small_b {
                report(e, MESSAGE_ZERO_LENGTH, 0xabba_2b94, 0x35c);
            }
            x87_quiet(fallback_scale)
        };
        store_bits(e, out + 0x20, [scale.to_bits(); 4]);
        e.call(QUATERNION_SET_MUL_2, &args![out + 0x10, b + 0x10, a + 0x10]);
        let negated = f32::from_bits(scale.to_bits() ^ 0x8000_0000);
        let moved = mul([negated; 4], load_vec(e, a));
        store_vec(e, out, add_lanes(moved, load_vec(e, b)));
    } else {
        report(e, MESSAGE_UNSUPPORTED, 0xabba_ef91, 0x36c);
    }
    let valid = e.with_stack(4, |e, flag| {
        let answer = typed_call!(
            FAMILY,
            0x00ce_50e0,
            crate::havok::vector_ops::hkqstransform::checks_the_ten_used_lanes_for_finite_values(
                e,
                Ptr::new(out),
                Ptr::new(flag.addr())
            )
        )
        .addr();
        e.mem.u8(answer)
    });
    if valid == 0 {
        report(e, MESSAGE_INVALID, 0xabba_10fc, 0x371);
    }
}

// Typed from 00ce5e60
pub fn sums_the_chain_up_to_the_stop_bone(
    e: &mut Engine,
    skeleton: Ptr,
    transforms: Ptr,
    stop: i16,
    start: i16,
    out_length: Ptr,
    out_vector: Ptr,
) {
    let (length_at, vector_at) = (out_length.addr(), out_vector.addr());
    e.mem.set_u32(length_at, 0);
    store_bits(e, vector_at, [0; 4]);
    let mut index = start;
    while index > stop {
        let slot = i32::from(index).wrapping_mul(0x30) as u32;
        let at = transforms.addr().wrapping_add(slot);
        let current = load_vec(e, vector_at);
        let rotation = load_vec(e, at + 0x10);
        let bias = load_vec(e, ROTATION_BIAS);
        let moved = rotate_twice(cross(rotation, current), current, rotation, bias);
        store_vec(e, vector_at, moved);
        let translation = load_vec(e, at);
        store_vec(e, vector_at, add_lanes(moved, translation));
        let total = f64::from(x87_quiet(e.mem.f32(length_at)));
        let step = f64::from(x87_quiet(length_of(load_vec(e, at))));
        e.mem
            .set_f32(length_at, crate::native::to_float(total + step));
        let parents = e.mem.u32(skeleton.addr() + 0xc);
        let parent_slot = (i32::from(index) as u32).wrapping_mul(2);
        index = e.mem.u16(parents.wrapping_add(parent_slot)) as i16;
    }
}

// Typed from 00ce9580
pub fn hka_skeleton_mapper_utils_params_params(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0, 4, 8] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0xc, 0x10] {
        let word = x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(to + offset, word);
    }
    for array in [0x14, 0x20, 0x2c] {
        e.mem.set_u32(to + array, 0);
        e.mem.set_u32(to + array + 4, 0);
        e.mem.set_u32(to + array + 8, 0x8000_0000);
    }
    let flag = e.mem.u8(from + 0x38);
    e.mem.set_u8(to + 0x38, flag);
    let flag = e.mem.u8(from + 0x39);
    e.mem.set_u8(to + 0x39, flag);
    for offset in [0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for array in [0x14, 0x20, 0x2c] {
        copy_pair_array(e, to + array, from + array);
    }
    this
}
