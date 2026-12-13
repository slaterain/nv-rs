use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const X87_SQRT: u32 = 0x00ec_6040;
fn length_squared(v: Vec4) -> f32 {
    dot3(v, v)
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
type Vec4 = [f32; 4];
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const ELEMENT_FILL: u32 = 0x0126_7e30;
const ONE_LANES: u32 = 0x010e_c7f0;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const SIGN_BITS: u32 = 0x010c_44d0;
// Typed from 00d6b330
pub fn limit_vector_length(e: &mut Engine, vector: Ptr, limit: f32) {
    let v = load_vec(e, vector.addr());
    let squared = length_squared(v);
    let limit_squared = crate::native::to_float(f64::from(limit) * f64::from(limit));
    if limit_squared < squared {
        let root = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(squared)]).f64());
        let inverse = crate::native::to_float(1.0 / f64::from(root));
        let factor = crate::native::to_float(f64::from(inverse) * f64::from(limit));
        store_vec(e, vector.addr(), mul4(splat(factor), v));
    }
}

// Typed from 00d6b3c0
pub fn calculate_limit_ratio(e: &mut Engine, vector: Ptr, inner: f32, outer: f32) -> f32 {
    let v = load_vec(e, vector.addr());
    let inner_squared = crate::native::to_float(f64::from(inner) * f64::from(inner));
    let squared = length_squared(v);
    let ratio = crate::native::to_float(f64::from(squared) / f64::from(inner_squared));
    if inner_squared < squared {
        let outer_squared = crate::native::to_float(f64::from(outer) * f64::from(outer));
        let factor = if outer_squared > squared {
            let quotient = crate::native::to_float(f64::from(inner_squared) / f64::from(squared));
            crate::native::to_float(e.call(X87_SQRT, &args![f64::from(quotient)]).f64())
        } else {
            crate::native::to_float((f64::from(inner) * f64::from(outer)) / f64::from(squared))
        };
        store_vec(e, vector.addr(), mul4(splat(factor), v));
    }
    ratio
}

// Typed from 00d6b510
pub fn build_bone_transforms(
    e: &mut Engine,
    cursor: Ptr,
    list: Ptr,
    weights: Ptr,
    default_parent: Ptr,
    out: Ptr,
) {
    let list = list.addr();
    if (e.mem.u32(list) as i32) <= 0 {
        return;
    }
    // The locals: +0x30 the translation, +0x40 the rotation, +0x50 and +0x60 the parent
    // bone's translation and rotation, +0x80 the blended translation, +0x90 its rotation.
    e.with_stack(0xb0, |e, frame| {
        let f = frame.addr();
        let mut cursor = cursor.addr();
        let mut element = out.addr();
        let mut i = 0u32;
        loop {
            'element: {
                let parent_index = i32::from(
                    e.mem
                        .u16(e.mem.u32(list + 8).wrapping_add(i.wrapping_mul(2)))
                        as i16,
                );
                let parent = if parent_index >= 0 {
                    out.addr()
                        .wrapping_add((parent_index as u32).wrapping_mul(0x60))
                        .wrapping_add(0x30)
                } else {
                    default_parent.addr()
                };
                let moved = rotate_and_move(
                    e,
                    load_vec(e, parent + 0x10),
                    load_vec(e, cursor),
                    load_vec(e, parent),
                );
                store_vec(e, element + 0x30, moved);
                typed_call!(
                    FAMILY,
                    0x00c6_6320,
                    crate::havok::maths::quaternion_set_mul(
                        e,
                        Ptr::new(element + 0x40),
                        Ptr::new(parent + 0x10),
                        Ptr::new(cursor + 0x10)
                    )
                );
                let parent_scale = load_vec(e, parent + 0x20);
                let local_scale = load_vec(e, cursor + 0x20);
                copy_vec(e, element + 0x40, f + 0x40);
                copy_vec(e, element + 0x30, f + 0x30);
                store_vec(e, element + 0x50, mul4(parent_scale, local_scale));
                let indices = e.mem.u32(list + 0xc);
                let index = if indices == 0 {
                    0
                } else {
                    let index = e.mem.u32(indices.wrapping_add(i.wrapping_mul(4)));
                    if index == u32::MAX {
                        break 'element;
                    }
                    index
                };
                let mut weight = x87_quiet(
                    e.mem
                        .f32(weights.addr().wrapping_add(index.wrapping_mul(0x30))),
                );
                let factors = e.mem.u32(list + 0x10);
                if factors != 0 {
                    let factor = x87_quiet(e.mem.f32(factors.wrapping_add(i.wrapping_mul(4))));
                    weight = crate::native::to_float(f64::from(factor) * f64::from(weight));
                }
                if 0.0 < weight && parent_index >= 0 {
                    let bones = e.mem.u32(list + 4);
                    let parent_bone = e
                        .mem
                        .u32(bones.wrapping_add((parent_index as u32).wrapping_mul(4)));
                    copy_vec(e, parent_bone + 0x120, f + 0x50);
                    copy_vec(e, parent_bone + 0x160, f + 0x60);
                    let blended = rotate_and_move(
                        e,
                        load_vec(e, f + 0x60),
                        load_vec(e, cursor),
                        load_vec(e, f + 0x50),
                    );
                    store_vec(e, f + 0x80, blended);
                    typed_call!(
                        FAMILY,
                        0x00c6_6320,
                        crate::havok::maths::quaternion_set_mul(
                            e,
                            Ptr::new(f + 0x90),
                            Ptr::new(f + 0x60),
                            Ptr::new(cursor + 0x10)
                        )
                    );
                    // The scale the code multiplies out here (`01012068` times the local
                    // scale) goes to a local that nothing reads.
                    typed_call!(
                        FAMILY,
                        0x00cb_2850,
                        crate::havok::vector_ops::hkquaternion::hk_quaternion_set_slerp(
                            e,
                            Ptr::new(f + 0x40),
                            Ptr::new(f + 0x40),
                            Ptr::new(f + 0x90),
                            weight
                        )
                    );
                    let own = load_vec(e, f + 0x30);
                    let target = load_vec(e, f + 0x80);
                    let one_minus = sub4(load_vec(e, ONE_LANES), splat(weight));
                    store_vec(
                        e,
                        f + 0x30,
                        add4(mul4(one_minus, own), mul4(splat(weight), target)),
                    );
                }
                let bone = e
                    .mem
                    .u32(e.mem.u32(list + 4).wrapping_add(i.wrapping_mul(4)));
                let rotation = load_vec(e, f + 0x40);
                let position = rotate_and_move(
                    e,
                    rotation,
                    load_vec(e, bone + 0x170),
                    load_vec(e, f + 0x30),
                );
                store_vec(e, element, position);
                store_vec(e, element + 0x10, rotation);
                let fill = load_bits(e, ELEMENT_FILL);
                store_bits(e, element + 0x20, fill);
            }
            i += 1;
            cursor = cursor.wrapping_add(0x30);
            element = element.wrapping_add(0x60);
            if (i as i32) >= (e.mem.u32(list) as i32) {
                break;
            }
        }
    });
}

// Typed from 00d6bec0
pub fn calculate_rotation_difference(e: &mut Engine, a: Ptr, b: Ptr, out: Ptr) {
    let (a, b, out) = (a.addr(), b.addr(), out.addr());
    let b_vec = load_vec(e, b);
    let a_vec = load_vec(e, a);
    let cross = engine_core::sse::subps(
        engine_core::sse::mulps(rotate_lanes_d2(b_vec), rotate_lanes_c9(a_vec)),
        engine_core::sse::mulps(rotate_lanes_c9(b_vec), rotate_lanes_d2(a_vec)),
    );
    store_vec(e, out, cross);
    let b_w = splat(load_vec(e, b)[3]);
    let a_vec = load_vec(e, a);
    let cross = engine_core::sse::subps(cross, engine_core::sse::mulps(b_w, a_vec));
    store_vec(e, out, cross);
    let a_vec = load_vec(e, a);
    let b_vec = load_vec(e, b);
    let sum = engine_core::sse::addps(engine_core::sse::mulps(splat(a_vec[3]), b_vec), cross);
    let doubled = engine_core::sse::addps(sum, sum);
    store_vec(e, out, doubled);
    let products = engine_core::sse::mulps(load_vec(e, b), load_vec(e, a));
    let pairs = engine_core::sse::addps(shufps(products, products, 0x4e), products);
    let total = engine_core::sse::addps(shufps(pairs, pairs, 0xb1), pairs);
    if total[0].to_bits() >> 31 != 0 {
        let signs = load_bits(e, SIGN_BITS);
        let flipped: [u32; 4] = std::array::from_fn(|lane| doubled[lane].to_bits() ^ signs[lane]);
        store_bits(e, out, flipped);
    }
}
