use super::{load_bits, load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_NEGATIVE: u32 = 0x010c_71e0;
const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
const IS_APPROXIMATELY_EQUAL: u32 = 0x00ce_5120;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SET_CENTER_OF_MASS_LOCAL: u32 = 0x00ca_85f0;
const SET_TRANSFORM: u32 = 0x00ca_8890;
const SIGN_MASK: u32 = 0x010c_44d0;
const SILENCED_ID: u32 = 0x2ff8_c16f;
const SINK: u32 = 0x0126_8360;
const TOLERANCE: u32 = 0x0101_7d00;
const TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00cf_5990;
const XYZ_SIGN_MASK: u32 = 0x010c_4c00;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn inverse_scale(e: &Engine, scale: Vec4) -> Vec4 {
    let ones = load_vec(e, ONES);
    let lanes = shufps(scale, unpckhps(scale, ones), 0xc4);
    let refined = lanes.map(refined_reciprocal);
    andps(refined, load_bits(e, XYZ_MASK))
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn rotation(q: Vec4, v: Vec4, half: Vec4, inverse: bool) -> Vec4 {
    let w = shufps(q, q, 0xff);
    let dot = sum3(mulps(q, v));
    let cross = if inverse {
        subps(
            mulps(shufps(v, v, 0xc9), shufps(q, q, 0xd2)),
            mulps(shufps(v, v, 0xd2), shufps(q, q, 0xc9)),
        )
    } else {
        subps(
            mulps(shufps(q, q, 0xc9), shufps(v, v, 0xd2)),
            mulps(shufps(q, q, 0xd2), shufps(v, v, 0xc9)),
        )
    };
    let scaled = mulps(v, addps(mulps(w, w), half));
    addps(addps(scaled, mulps([dot; 4], q)), mulps(cross, w))
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn xorps(a: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane]))
}
const ONES: u32 = 0x010c_7170;
const XYZ_MASK: u32 = 0x010c_4c10;
fn andps(a: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(a[lane].to_bits() & mask[lane]))
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const ONE: u32 = 0x0101_2068;
const PIVOT_THRESHOLD: u32 = 0x0109_59f4;
const NOT_OWNED: u32 = 0x8000_0000;
const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
const TEXT_CANT_CREATE: u32 = 0x010c_be00;
const TEXT_CONSTRAINTS_NOT: u32 = 0x010c_bdec;
const TEXT_EXPECTING: u32 = 0x010c_bde0;
fn find_word(e: &Engine, list: u32, count: i32, value: u32) -> i32 {
    if count > 0 {
        let data = e.mem.u32(list);
        for index in 0..count {
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == value {
                return index;
            }
        }
    }
    -1
}
fn local_ints_filled(e: &mut Engine, count: u32, fill: u32) -> LocalInts {
    let array = local_ints_empty(e, count);
    let header = array.header;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(header + 8) & CAPACITY_MASK) as i32;
    let wanted = count as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let grown = doubled.max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(header),
                grown,
                4u32 as i32
            )
        );
    }
    let size = e.mem.u32(header + 4);
    let data = e.mem.u32(header);
    let missing = wanted.wrapping_sub(size as i32);
    if missing > 0 {
        for step in 0..missing as u32 {
            e.mem.set_u32(
                data.wrapping_add(size.wrapping_add(step).wrapping_mul(4)),
                fill,
            );
        }
    }
    e.mem.set_u32(header + 4, count);
    array
}
fn local_ints_release(e: &mut Engine, array: &LocalInts) {
    let header = array.header;
    if array.start == e.mem.u32(header) {
        e.mem.set_u32(header + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, array.start);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(header + 8);
    e.mem.set_u32(header + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(header);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(header, 0);
    e.mem.set_u32(header + 8, NOT_OWNED);
    e.mem.free(header);
}
fn release_raw(e: &mut Engine, start: u32, capacity_word: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, start);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if capacity_word as i32 >= 0 {
        let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![start, bytes]);
    }
}
fn report(e: &mut Engine, id: u32, buffer: u32, line: u32) {
    let sink = e.mem.u32(SINK);
    e.vcall(sink, 0xc, &args![1u32, id, buffer, SOURCE_FILE, line]);
}
fn reserve_bytes(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let start = e.mem.u32(router);
    e.mem.set_u32(
        router,
        start.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    start
}
fn resize_word_array(e: &mut Engine, array: u32, count: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(array + 8);
    let capacity = (capacity_word & CAPACITY_MASK) as i32;
    if capacity < count as i32 {
        if capacity_word as i32 >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), count.wrapping_mul(4));
            let data = e.vcall(allocator, 0xc, &args![slot]).u32();
            e.mem.set_u32(array, data);
            let granted = e.mem.i32(slot.addr());
            e.mem
                .set_i32(array + 8, granted.wrapping_add((granted >> 31) & 3) >> 2);
        });
    }
    e.mem.set_u32(array + 4, count);
}
fn with_builder(e: &mut Engine, body: impl FnOnce(&mut Engine, u32, u32)) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        body(e, builder, buffer);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
struct LocalInts {
    header: u32,
    start: u32,
}
const SOURCE_FILE: u32 = 0x010c_bd34;
fn local_ints_empty(e: &mut Engine, capacity: u32) -> LocalInts {
    let header = e.mem.alloc(12);
    e.mem.set_u32(header + 8, NOT_OWNED);
    let start = reserve_bytes(e, capacity.wrapping_mul(4));
    e.mem.set_u32(header, start);
    e.mem.set_u32(header + 8, capacity | NOT_OWNED);
    LocalInts { header, start }
}
fn push_back_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn release_heap_ints(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const SKELETON_VTABLE: u32 = 0x010c_4dec;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const TEXT_NO_BODY_NAME: u32 = 0x010c_7384;
fn reserve_elements(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let grown = doubled.max(wanted);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                grown,
                element_size as i32
            )
        );
    }
}
// Typed from 00ce9880
pub fn an_identity_pivot_leaves_the_body_alone(e: &mut Engine, transform: Ptr, body: Ptr) -> u32 {
    let x = transform.addr();
    let b = body.addr();
    // The exe aligns ESP (`AND ESP,0xfffffff0`), then `SUB ESP,0x118` and three pushes: P is
    // 0x124 bytes under the 16-byte boundary (00ce9883..00ce9894).
    with_aligned_frame(e, 0x124, |e, p| {
        let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE));
        e.mem.set_u32(p, tolerance);
        let result = e
            .call(
                IS_APPROXIMATELY_EQUAL,
                &args![x, p + 0xf, IDENTITY_TRANSFORM, tolerance],
            )
            .u32();
        if e.mem.u8(result) == 0 {
            typed_call!(
                FAMILY,
                0x00ce_5070,
                crate::havok::world::qs_from_transform(e, Ptr::new(p + 0x50), Ptr::new(b + 0xf0))
            );
            let half = load_vec(e, HALF_NEGATIVE);
            let q_body = load_vec(e, p + 0x60);
            let t = load_vec(e, x);
            let spun = rotation(q_body, t, half, false);
            let t_body = load_vec(e, p + 0x50);
            let new_translation = addps(addps(spun, spun), t_body);
            store_vec(e, p + 0x30, t);
            store_vec(e, p + 0xb0, new_translation);
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(p + 0xc0),
                    Ptr::new(p + 0x60),
                    Ptr::new(x + 0x10)
                )
            );
            let new_scale = mulps(load_vec(e, p + 0x70), load_vec(e, x + 0x20));
            let t = load_vec(e, p + 0x30);
            store_vec(e, p + 0xd0, new_scale);
            let q = load_vec(e, x + 0x10);
            let half = load_vec(e, HALF_NEGATIVE);
            let spun_back = rotation(q, t, half, true);
            let inverse_translation = xorps(addps(spun_back, spun_back), load_bits(e, SIGN_MASK));
            store_vec(e, p + 0x80, inverse_translation);
            let conjugate = xorps(load_vec(e, x + 0x10), load_bits(e, XYZ_SIGN_MASK));
            store_vec(e, p + 0x90, conjugate);
            let inverse = inverse_scale(e, load_vec(e, x + 0x20));
            for lane in 0..4 {
                let word = e.mem.u32(b + 0x140 + 4 * lane);
                e.mem.set_u32(p + 0x20 + 4 * lane, word);
            }
            store_vec(e, p + 0xa0, inverse);
            let sink = e.mem.u32(SINK);
            e.vcall(sink, 0x14, &args![p + 0xc, SILENCED_ID]);
            let sink = e.mem.u32(SINK);
            e.vcall(sink, 0x10, &args![SILENCED_ID, sink & 0xffff_ff00]);
            let shape = e.mem.u32(b + 0x10);
            typed_call!(
                FAMILY,
                0x00ce_50b0,
                crate::havok::vector_ops::hkqstransform::writes_the_rotation_and_the_translation(
                    e,
                    Ptr::new(p + 0x80),
                    Ptr::new(p + 0xe0)
                )
            );
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let block = e.vcall(allocator, 4, &args![0x70u32]).u32();
            e.mem.set_u16(block + 4, 0x70);
            let new_shape = e
                .call(TRANSFORM_SHAPE_CONSTRUCT, &args![block, shape, p + 0xe0])
                .u32();
            e.vcall(b, 0xc, &args![new_shape]);
            e.call(REMOVE_REFERENCE, &args![new_shape]);
            typed_call!(
                FAMILY,
                0x00d7_33e0,
                crate::havok::scalar::clear_pair(e, Ptr::new(p + 0x30))
            );
            typed_call!(FAMILY,0x00d7_3410, crate::havok::service_ops::support_96_matrix_is_copied_completed_and_decomposed::clearing_functions_zero_four_words(e, Ptr::new(p + 0x10)));
            typed_call!(
                FAMILY,
                0x00d7_48d0,
                crate::havok::scene_ops::hkptransformcollapseutil::collapse_holder(
                    e,
                    Ptr::new(b),
                    Ptr::new(p + 0x30),
                    Ptr::new(p + 0x10)
                )
            );
            let sink = e.mem.u32(SINK);
            let enabled = e.mem.u32(p + 0xc);
            e.vcall(sink, 0x10, &args![SILENCED_ID, enabled]);
            typed_call!(
                FAMILY,
                0x00ce_50b0,
                crate::havok::vector_ops::hkqstransform::writes_the_rotation_and_the_translation(
                    e,
                    Ptr::new(p + 0xb0),
                    Ptr::new(p + 0xe0)
                )
            );
            e.call(SET_TRANSFORM, &args![b, p + 0xe0]);
            if e.mem.u8(b + 0xe8) != 5 {
                typed_call!(
                    FAMILY,
                    0x00c7_f690,
                    crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                        e,
                        Ptr::new(p + 0x10),
                        Ptr::new(p + 0xe0),
                        Ptr::new(p + 0x20)
                    )
                );
                e.call(SET_CENTER_OF_MASS_LOCAL, &args![b, p + 0x10]);
            }
        }
    });
    0
}

// Typed from 00ce9db0
pub fn pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted(
    e: &mut Engine,
    constraints: Ptr,
) -> u32 {
    // The exe aligns ESP, then `SUB ESP,0x54` and three pushes: a 0x60-byte frame under the
    // boundary, the pivot transform at +0x30 (00ce9e6a).
    with_aligned_frame(e, 0x60, |e, frame| {
        let list = constraints.addr();
        let size = e.mem.i32(list + 4);
        let mut answer = 0;
        let mut index: i32 = 0;
        if size > 0 {
            loop {
                let data = e.mem.u32(list);
                let constraint = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if !e.call(0x00ce_9ba0, &args![constraint, 1]).bool() {
                    answer = 1;
                } else {
                    let pivot = e.call(0x00ce_9c40, &args![constraint]).u32();
                    for lane in 0..4 {
                        let word = e.mem.u32(pivot + 4 * lane);
                        e.mem.set_u32(frame + 0x20 + 4 * lane, word);
                        e.mem.set_u32(frame + 0x30 + 4 * lane, word);
                        let rotation_word = e.mem.u32(IDENTITY_ROTATION + 4 * lane);
                        e.mem.set_u32(frame + 0x40 + 4 * lane, rotation_word);
                        let one = e.mem.u32(ONE);
                        e.mem.set_u32(frame + 0x50 + 4 * lane, one);
                    }
                    let body = e.mem.u32(constraint + 0x14);
                    let squared = mulps(load_vec(e, frame + 0x30), load_vec(e, frame + 0x30));
                    let length = sum3(squared);
                    let threshold = f64::from(x87_quiet(e.mem.f32(PIVOT_THRESHOLD)));
                    if threshold < f64::from(length) {
                        let moved = typed_call!(FAMILY,0x00ce_9880, crate::havok::group_ops::hkaragdollutils::an_identity_pivot_leaves_the_body_alone(e, Ptr::<()>::new(frame + 0x30), Ptr::new(body)));
                        if moved != 0 {
                            answer = 1;
                        }
                    }
                }
                index += 1;
                if index >= size {
                    break;
                }
            }
        }
        answer
    })
}

// Typed from 00cea030
pub fn hka_ragdoll_utils_reorder_for_ragdoll(e: &mut Engine, bodies: Ptr, constraints: Ptr) -> u32 {
    let bodies = bodies.addr();
    let constraints = constraints.addr();
    let n = e.mem.u32(bodies + 4);
    let m = e.mem.u32(constraints + 4);
    let expected = n.wrapping_sub(1);
    if m != expected {
        with_builder(e, |e, builder, buffer| {
            let b = typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(builder),
                    Ptr::new(TEXT_EXPECTING)
                )
            )
            .addr();
            let b = e.call(TEXT_BUILDER_APPEND_INT, &args![b, expected]).u32();
            let b = typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(b),
                    Ptr::new(TEXT_CONSTRAINTS_NOT)
                )
            )
            .addr();
            let b = e.call(TEXT_BUILDER_APPEND_INT, &args![b, m]).u32();
            typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(b),
                    Ptr::new(TEXT_CANT_CREATE)
                )
            );
            report(e, 0xabba_54bb, buffer, 0x144);
        });
        return 1;
    }
    let n_signed = n as i32;
    let m_signed = m as i32;
    let by_constraint = local_ints_filled(e, n, 0);
    let order = reserve_bytes(e, n.wrapping_mul(4));
    let parent = local_ints_filled(e, n, 0xffff_ffff);
    let flagged_n = n | NOT_OWNED;
    let mut constraint_index: i32 = 0;
    if m_signed > 0 {
        loop {
            let constraint = e.mem.u32(
                e.mem
                    .u32(constraints)
                    .wrapping_add((constraint_index as u32).wrapping_mul(4)),
            );
            let body_b = e.mem.u32(constraint + 0x18);
            let body_a = e.mem.u32(constraint + 0x14);
            let count = e.mem.i32(bodies + 4);
            let first = find_word(e, bodies, count, body_a);
            let second = find_word(e, bodies, count, body_b);
            let rejected = first < 0
                || second < 0
                || e.mem.u32(
                    e.mem
                        .u32(parent.header)
                        .wrapping_add((first as u32).wrapping_mul(4)),
                ) != 0xffff_ffff
                || e.mem.u32(
                    e.mem
                        .u32(by_constraint.header)
                        .wrapping_add((first as u32).wrapping_mul(4)),
                ) != 0;
            if rejected {
                local_ints_release(e, &parent);
                release_raw(e, order, flagged_n);
                local_ints_release(e, &by_constraint);
                return 1;
            }
            let at = e
                .mem
                .u32(by_constraint.header)
                .wrapping_add((first as u32).wrapping_mul(4));
            e.mem.set_u32(at, constraint_index as u32);
            constraint_index += 1;
            let at = e
                .mem
                .u32(parent.header)
                .wrapping_add((first as u32).wrapping_mul(4));
            e.mem.set_u32(at, second as u32);
            if constraint_index >= m_signed {
                break;
            }
        }
    }
    let depth = local_ints_filled(e, n, 0);
    if n_signed > 0 {
        for body in 0..n_signed {
            let mut chain = e.mem.i32(
                e.mem
                    .u32(parent.header)
                    .wrapping_add((body as u32).wrapping_mul(4)),
            );
            if chain != -1 {
                loop {
                    let at = e
                        .mem
                        .u32(depth.header)
                        .wrapping_add((body as u32).wrapping_mul(4));
                    let value = e.mem.u32(at);
                    e.mem.set_u32(at, value.wrapping_add(1));
                    chain = e.mem.i32(
                        e.mem
                            .u32(parent.header)
                            .wrapping_add((chain as u32).wrapping_mul(4)),
                    );
                    if chain == -1 {
                        break;
                    }
                }
            }
        }
        for index in 0..n {
            e.mem
                .set_u32(order.wrapping_add(index.wrapping_mul(4)), index);
        }
    }
    let outer = n_signed.wrapping_sub(1);
    if outer > 0 {
        let mut first = 0u32;
        let mut remaining = outer;
        let mut start = 1i32;
        loop {
            let mut second = start;
            while second < n_signed {
                let depths = e.mem.u32(depth.header);
                let first_at = depths.wrapping_add(first.wrapping_mul(4));
                let second_at = depths.wrapping_add((second as u32).wrapping_mul(4));
                let first_depth = e.mem.i32(first_at);
                if first_depth > e.mem.i32(second_at) {
                    let second_depth = e.mem.u32(second_at);
                    e.mem.set_u32(first_at, second_depth);
                    e.mem.set_u32(second_at, first_depth as u32);
                    let first_order = e.mem.u32(order.wrapping_add(first.wrapping_mul(4)));
                    let second_order = e
                        .mem
                        .u32(order.wrapping_add((second as u32).wrapping_mul(4)));
                    e.mem
                        .set_u32(order.wrapping_add(first.wrapping_mul(4)), second_order);
                    e.mem.set_u32(
                        order.wrapping_add((second as u32).wrapping_mul(4)),
                        first_order,
                    );
                }
                second += 1;
            }
            start += 1;
            first = first.wrapping_add(1);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    local_ints_release(e, &depth);
    let sorted_bodies = reserve_bytes(e, n.wrapping_mul(4));
    let sorted_constraints = reserve_bytes(e, m.wrapping_mul(4));
    let flagged_m = m | NOT_OWNED;
    if n_signed > 0 {
        let mut out = sorted_constraints.wrapping_sub(4);
        for index in 0..n_signed {
            let at = (index as u32).wrapping_mul(4);
            let original = e.mem.u32(order.wrapping_add(at));
            let body = e
                .mem
                .u32(e.mem.u32(bodies).wrapping_add(original.wrapping_mul(4)));
            e.mem.set_u32(sorted_bodies.wrapping_add(at), body);
            if index > 0 {
                let entry = e.mem.i32(
                    e.mem
                        .u32(by_constraint.header)
                        .wrapping_add(original.wrapping_mul(4)),
                );
                if entry >= 0 {
                    let picked = e.mem.u32(
                        e.mem
                            .u32(constraints)
                            .wrapping_add((entry as u32).wrapping_mul(4)),
                    );
                    e.mem.set_u32(out, picked);
                } else {
                    e.mem.set_u32(out, 0);
                }
            }
            out = out.wrapping_add(4);
        }
    }
    resize_word_array(e, bodies, n);
    let data = e.mem.u32(bodies);
    if n_signed > 0 {
        for index in 0..n {
            let word = e.mem.u32(sorted_bodies.wrapping_add(index.wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add(index.wrapping_mul(4)), word);
        }
    }
    resize_word_array(e, constraints, m);
    let data = e.mem.u32(constraints);
    if m_signed > 0 {
        for index in 0..m {
            let word = e
                .mem
                .u32(sorted_constraints.wrapping_add(index.wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add(index.wrapping_mul(4)), word);
        }
    }
    release_raw(e, sorted_constraints, flagged_m);
    release_raw(e, sorted_bodies, flagged_n);
    local_ints_release(e, &parent);
    release_raw(e, order, flagged_n);
    local_ints_release(e, &by_constraint);
    0
}

// Typed from 00ceaf60
pub fn the_two_marked_groups_of_bones_each_make_an_instance(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    out_first: u32,
    out_second: u32,
) {
    // The exe's frame (`SUB ESP,0x3c`, four pushes): 0x4c bytes, the allocation request word at
    // +0x18 (00ceaf9e), the three arrays at +0x28, +0x34 and +0x40 (00ceaff3..00ceb013).
    e.with_stack(0x4c, |e, frame| {
        let frame = frame.addr();
        let t = this.addr();
        let outputs = [out_first, out_second];
        let marks = [0u8, 1u8];
        let skeleton = e.mem.u32(t + 0x2c);
        let bone_count = e.mem.u32(skeleton + 0x1c);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let mut buffer: u32 = 0;
        let mut buffer_capacity: u32 = NOT_OWNED;
        if bone_count != 0 {
            let request = frame + 0x18;
            e.mem.set_u32(request, bone_count);
            buffer = e.vcall(allocator, 0xc, &args![request]).u32();
            let granted = e.mem.u32(request);
            if granted != 0 {
                buffer_capacity = granted;
            }
        }
        let skeleton = e.mem.u32(t + 0x2c);
        typed_call!(
            FAMILY,
            0x00cd_d410,
            crate::havok::vector_ops::hkaskeletonutils::marks_the_bones_below_a_bone(
                e,
                Ptr::new(skeleton),
                root as i32,
                buffer,
                1u8
            )
        );
        for pass in 0..2 {
            let arrays = frame + 0x28;
            let (x, y, z) = (arrays, arrays + 0xc, arrays + 0x18);
            for array in [x, y, z] {
                e.mem.set_u32(array + 8, NOT_OWNED);
            }
            let mark = marks[pass];
            let mut bone: i32 = 0;
            let skeleton = e.mem.u32(t + 0x2c);
            if e.mem.i32(skeleton + 0x1c) > 0 {
                loop {
                    if e.mem.u8(buffer.wrapping_add(bone as u32)) != mark {
                        push_back_word(e, x, 0xffff_ffff);
                    } else {
                        let index = e.mem.i32(
                            e.mem
                                .u32(t + 0x20)
                                .wrapping_add((bone as u32).wrapping_mul(4)),
                        );
                        let mut body: u32 = 0;
                        if index >= 0 {
                            body = e.mem.u32(
                                e.mem
                                    .u32(t + 8)
                                    .wrapping_add((index as u32).wrapping_mul(4)),
                            );
                        }
                        let before = index.wrapping_sub(1);
                        let mut constraint: u32 = 0;
                        if before >= 0 {
                            constraint = e.mem.u32(
                                e.mem
                                    .u32(t + 0x14)
                                    .wrapping_add((before as u32).wrapping_mul(4)),
                            );
                        }
                        if body == 0 {
                            push_back_word(e, x, 0xffff_ffff);
                        } else {
                            let bodies_so_far = e.mem.u32(y + 4);
                            push_back_word(e, x, bodies_so_far);
                            push_back_word(e, y, body);
                            if bone as u32 != root && bone != 0 {
                                push_back_word(e, z, constraint);
                            }
                        }
                    }
                    bone += 1;
                    let skeleton = e.mem.u32(t + 0x2c);
                    if bone >= e.mem.i32(skeleton + 0x1c) {
                        break;
                    }
                }
            }
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
            e.mem.set_u16(block + 4, 0x30);
            let skeleton = e.mem.u32(t + 0x2c);
            let instance = typed_call!(
                FAMILY,
                0x00ce_2510,
                crate::havok::sdk::hkaragdollinstance::hka_ragdoll_instance_constructor(
                    e,
                    Ptr::new(block),
                    Ptr::new(y),
                    Ptr::new(z),
                    Ptr::new(skeleton),
                    Ptr::new(x)
                )
            )
            .addr();
            e.mem.set_u32(outputs[pass], instance);
            release_heap_ints(e, x);
            release_heap_ints(e, z);
            release_heap_ints(e, y);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        if buffer_capacity as i32 >= 0 {
            e.vcall(
                allocator,
                0x10,
                &args![buffer, buffer_capacity & CAPACITY_MASK],
            );
        }
    })
}

// Typed from 00ceb2c0
pub fn hka_ragdoll_utils_construct_skeleton_for_ragdoll(
    e: &mut Engine,
    bodies: Ptr,
    constraints: Ptr,
) -> u32 {
    // The exe aligns ESP, then `SUB ESP,0x2b4` and three pushes: S is 0x2c0 bytes under the
    // boundary (00ceb2c3..00ceb2ce); the transforms at S + 0x60 and S + 0x90 (00ceb48f, 00ceb4a7).
    with_aligned_frame(e, 0x2c0, |e, frame| {
        let bodies = bodies.addr();
        let constraints = constraints.addr();
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let skeleton = e.vcall(allocator, 4, &args![0x48u32]).u32();
        e.mem.set_u16(skeleton + 6, 1);
        e.mem.set_u16(skeleton + 4, 0x48);
        e.mem.set_u32(skeleton, SKELETON_VTABLE);
        e.call(STRING_PTR_CONSTRUCT, &args![skeleton + 8]);
        for array in [0xc, 0x18, 0x24, 0x30, 0x3c] {
            e.mem.set_u32(skeleton + array, 0);
            e.mem.set_u32(skeleton + array + 4, 0);
            e.mem.set_u32(skeleton + array + 8, NOT_OWNED);
        }
        let n = e.mem.u32(bodies + 4);
        let n_signed = n as i32;
        // The bones: room for `n`, extra strings destroyed, new ones constructed.
        reserve_elements(e, skeleton + 0x18, n_signed, 8);
        let extra = e.mem.i32(skeleton + 0x1c).wrapping_sub(n_signed);
        let mut element = e.mem.u32(skeleton + 0x18).wrapping_add(n.wrapping_mul(8));
        if extra > 0 {
            for _ in 0..extra {
                typed_call!(
                    FAMILY,
                    0x00cb_0c00,
                    crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(element))
                );
                element = element.wrapping_add(8);
            }
        }
        let size = e.mem.u32(skeleton + 0x1c);
        let missing = n_signed.wrapping_sub(size as i32);
        let mut element = e
            .mem
            .u32(skeleton + 0x18)
            .wrapping_add(size.wrapping_mul(8));
        if missing > 0 {
            for _ in 0..missing {
                if element != 0 {
                    e.call(STRING_PTR_CONSTRUCT, &args![element]);
                    e.mem.set_u8(element + 4, 0);
                }
                element = element.wrapping_add(8);
            }
        }
        e.mem.set_u32(skeleton + 0x1c, n);
        reserve_elements(e, skeleton + 0xc, n_signed, 2);
        e.mem.set_u32(skeleton + 0x10, n);
        reserve_elements(e, skeleton + 0x24, n_signed, 0x30);
        e.mem.set_u32(skeleton + 0x28, n);
        if n_signed > 0 {
            // The exe's frame: the child's `hkQsTransform` at `S + 0x60`, the parent's at `S + 0x90`,
            // the inverse of the parent's scale at `S + 0x50`, the conjugated rotation at `S + 0x40`.
            let mut index: i32 = 0;
            let mut offset: u32 = 0;
            loop {
                let mut parent: i32 = -1;
                if index != 0 {
                    let constraint = e.mem.u32(
                        e.mem
                            .u32(constraints)
                            .wrapping_add((index as u32).wrapping_mul(4))
                            .wrapping_sub(4),
                    );
                    let parent_body = e.mem.u32(constraint + 0x18);
                    if index > 0 {
                        let list = e.mem.u32(bodies);
                        for search in 0..index {
                            let candidate = e
                                .mem
                                .u32(list.wrapping_add((search as u32).wrapping_mul(4)));
                            if candidate == parent_body {
                                parent = search;
                                break;
                            }
                        }
                    }
                }
                let parents = e.mem.u32(skeleton + 0xc);
                e.mem.set_u16(
                    parents.wrapping_add((index as u32).wrapping_mul(2)),
                    u16::from_le_bytes([parent.to_le_bytes()[0], parent.to_le_bytes()[1]]),
                );
                let list = e.mem.u32(bodies);
                let bones = e.mem.u32(skeleton + 0x18);
                let body = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                let bone = bones.wrapping_add((index as u32).wrapping_mul(8));
                if parent >= 0 {
                    let parent_body = e
                        .mem
                        .u32(list.wrapping_add((parent as u32).wrapping_mul(4)));
                    typed_call!(
                        FAMILY,
                        0x00ce_5070,
                        crate::havok::world::qs_from_transform(
                            e,
                            Ptr::new(frame + 0x60),
                            Ptr::new(body + 0xf0)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00ce_5070,
                        crate::havok::world::qs_from_transform(
                            e,
                            Ptr::new(frame + 0x90),
                            Ptr::new(parent_body + 0xf0)
                        )
                    );
                    let half = load_vec(e, HALF_NEGATIVE);
                    let q_parent = load_vec(e, frame + 0xa0);
                    let t_parent = load_vec(e, frame + 0x90);
                    let pose = e.mem.u32(skeleton + 0x24).wrapping_add(offset);
                    let spun = rotation(q_parent, t_parent, half, true);
                    let negated = xorps(addps(spun, spun), load_bits(e, SIGN_MASK));
                    let conjugate = xorps(q_parent, load_bits(e, XYZ_SIGN_MASK));
                    let inverse = inverse_scale(e, load_vec(e, frame + 0xb0));
                    store_vec(e, frame + 0x50, inverse);
                    let t_child = load_vec(e, frame + 0x60);
                    store_vec(e, frame + 0x30, negated);
                    store_vec(e, frame + 0x40, conjugate);
                    let spun_child = rotation(conjugate, t_child, half, false);
                    let translation = addps(addps(spun_child, spun_child), negated);
                    store_vec(e, pose, translation);
                    typed_call!(
                        FAMILY,
                        0x00c6_6320,
                        crate::havok::maths::quaternion_set_mul(
                            e,
                            Ptr::new(pose + 0x10),
                            Ptr::new(frame + 0x40),
                            Ptr::new(frame + 0x70)
                        )
                    );
                    let scale = mulps(load_vec(e, frame + 0x80), load_vec(e, frame + 0x50));
                    store_vec(e, pose + 0x20, scale);
                } else {
                    let pose = e.mem.u32(skeleton + 0x24).wrapping_add(offset);
                    typed_call!(
                        FAMILY,
                        0x00ce_5070,
                        crate::havok::world::qs_from_transform(
                            e,
                            Ptr::new(pose),
                            Ptr::new(body + 0xf0)
                        )
                    );
                }
                let name = e.mem.u32(body + 0x74) & 0xffff_fffe;
                if name != 0 {
                    e.call(STRING_PTR_ASSIGN_TEXT, &args![bone, name]);
                } else {
                    with_builder(e, |e, builder, buffer| {
                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_NO_BODY_NAME)));
                        report(e, 0xabba_cc14, buffer, 0x22e);
                    });
                }
                e.mem.set_u8(bone + 4, u8::from(index != 0));
                offset = offset.wrapping_add(0x30);
                index += 1;
                if index >= n_signed {
                    break;
                }
            }
        }
        if e.mem.i32(skeleton + 0x1c) > 0 {
            let first_bone = e.mem.u32(skeleton + 0x18);
            e.call(STRING_PTR_ASSIGN, &args![skeleton + 8, first_bone]);
        }
        skeleton
    })
}
