use super::{load_bits, store_bits, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EPSILON: u32 = 0x0101_7d00;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const KIND_CONVEX_TRANSFORM: u32 = 0xc;
const KIND_CONVEX_TRANSLATE: u32 = 0xb;
const KIND_TRANSFORM: u32 = 0xf;
const MATRIX3_IS_APPROX_EQUAL: u32 = 0x00cd_4e00;
const TRANSFORM_IS_APPROX_EQUAL: u32 = 0x00cb_2160;
fn add_reference_and_answer(e: &mut Engine, object: u32) -> u32 {
    add_reference(e, object);
    object
}
fn comparison_holds(e: &mut Engine, function: u32, words: &[u32]) -> bool {
    let flag = e.call(function, words).u32();
    e.mem.u8(flag) != 0
}
fn make_convex_transform_shape(e: &mut Engine, child: u32, transform: u32) -> u32 {
    let block = allocate_object(e, 0x60);
    e.call(
        CONVEX_TRANSFORM_SHAPE_CONSTRUCT,
        &args![block, child, transform, 1u32],
    )
    .u32()
}
fn make_convex_translate(e: &mut Engine, child: u32, translation: u32) -> u32 {
    let block = allocate_object(e, 0x30);
    let radius = quiet_bits(e, child + 0x10);
    typed_call!(
        FAMILY,
        0x00c9_e340,
        crate::havok::sdk::hkpconvexshape::hkp_convex_transform_shape_base_ctor(
            e,
            Ptr::new(block),
            0xbu32,
            f32::from_bits(radius),
            Ptr::new(child),
            1u32
        )
    );
    e.mem.set_u32(block, CONVEX_TRANSLATE_VTABLE);
    let mask = load_bits(e, TRANSLATION_MASK);
    let source = load_bits(e, translation);
    store_bits(
        e,
        block + 0x20,
        std::array::from_fn(|lane| source[lane] & mask[lane]),
    );
    e.mem.set_u32(block + 0x1c, 0);
    block
}
fn make_transform_shape(e: &mut Engine, shape: u32, transform: u32) -> u32 {
    let block = allocate_object(e, 0x70);
    e.call(TRANSFORM_SHAPE_CONSTRUCT, &args![block, shape, transform])
        .u32()
}
fn quiet_bits(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}
const CONVEX_TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00d5_d7a0;
const CONVEX_TRANSLATE_VTABLE: u32 = 0x010d_0e5c;
const TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00cf_5990;
const TRANSLATION_MASK: u32 = 0x010c_4c10;
fn add_reference(e: &mut Engine, object: u32) {
    e.call(ADD_REFERENCE, &args![object]);
}
fn allocate_object(e: &mut Engine, size: u16) -> u32 {
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![u32::from(size)]).u32();
    e.mem.set_u16(block + 4, size);
    block
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

const COLLAPSE_HOLDERS: u32 = 0x00d7_4850;
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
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
fn release_array(e: &mut Engine, array: u32, element_size: u32) -> u32 {
    let allocator = allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity_word & NOT_OWNED != 0 {
        return capacity_word;
    }
    let data = e.mem.u32(array);
    let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element_size);
    e.vcall(allocator, 0x10, &args![data, bytes]).u32()
}
fn set_empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00d73590
pub fn transform_transform_shape(e: &mut Engine, shape: Ptr, transform: Ptr) -> u32 {
    let (shape, transform) = (shape.addr(), transform.addr());
    e.with_stack(0x90, |e, frame| {
        let frame = frame.addr();
        let epsilon = quiet_bits(e, EPSILON);
        let identity = comparison_holds(
            e,
            TRANSFORM_IS_APPROX_EQUAL,
            &args![transform, frame + 0xc, IDENTITY_TRANSFORM, epsilon],
        );
        if identity {
            return add_reference_and_answer(e, shape);
        }
        match e.mem.u32(shape + 0xc) {
            KIND_CONVEX_TRANSLATE => {
                let plain_rotation = comparison_holds(
                    e,
                    MATRIX3_IS_APPROX_EQUAL,
                    &args![transform, frame + 0xd, IDENTITY_TRANSFORM, epsilon],
                );
                if !plain_rotation {
                    return make_transform_shape(e, shape, transform);
                }
                let translate = frame + 0x10;
                store_vec(e, translate, [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, translate + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, translate + 0x20, [0.0, 0.0, 1.0, 0.0]);
                copy_vec(e, shape + 0x20, translate + 0x30);
                let product = frame + 0x50;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(translate)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xe, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x18);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_convex_translate(e, child, shape + 0x20)
            }
            KIND_CONVEX_TRANSFORM => {
                let product = frame + 0x10;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(shape + 0x20)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xf, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x18);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_convex_transform_shape(e, child, product)
            }
            KIND_TRANSFORM => {
                let product = frame + 0x10;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(shape + 0x30)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xc, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x14);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_transform_shape(e, child, product)
            }
            _ => make_transform_shape(e, shape, transform),
        }
    })
}

// Typed from 00d748d0
pub fn collapse_holder(e: &mut Engine, holder: Ptr, policy: Ptr, counters: Ptr) -> u32 {
    let holder = holder.addr();
    let (policy, counters) = (policy.addr(), counters.addr());
    e.with_stack(0xc, |e, holders| {
        let holders = holders.addr();
        set_empty_array(e, holders);
        array_push_word(e, holders, holder);
        let answer = e
            .call(COLLAPSE_HOLDERS, &args![holders, policy, counters])
            .u32();
        release_array(e, holders, 4);
        answer
    })
}
