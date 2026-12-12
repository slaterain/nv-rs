use super::{
    addps, load_vec_wrapping as load_vec, mulps, sse_lane, store_vec_wrapping as store_vec, subps,
};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn rotate_and_translate(e: &Engine, rotation: Vec4, v: Vec4, translation: Vec4) -> Vec4 {
    let product = mulps(rotation, v);
    let partial = addss(shufps(product, product, 0x55), product);
    let dot = addss(shufps(product, product, 0xaa), partial);
    let first = mulps(shufps(rotation, rotation, 0xc9), shufps(v, v, 0xd2));
    let second = mulps(shufps(rotation, rotation, 0xd2), shufps(v, v, 0xc9));
    let cross = subps(first, second);
    let w = shufps(rotation, rotation, 0xff);
    let cross_w = mulps(cross, w);
    let w_squared = mulps(w, w);
    let constant = load_vec(e, ROTATION_CONSTANT);
    let adjusted = mulps(addps(w_squared, constant), v);
    let along = mulps(shufps(dot, dot, 0x00), rotation);
    let total = addps(cross_w, addps(adjusted, along));
    addps(addps(total, total), translation)
}
const ROTATION_CONSTANT: u32 = 0x010c_71e0;

fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}

fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

const BASE_ANIMATION_COPY: u32 = 0x00e2_f500;
fn reserve_block(e: &mut Engine, allocator: u32, array: u32, count: i32, size: i32) {
    let flags = e.mem.u32(array.wrapping_add(8));
    let capacity = flags & 0x3fff_ffff;
    if (capacity as i32) >= count {
        return;
    }
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            FREE_SLOT,
            &args![data, (capacity as i32).wrapping_mul(size)],
        );
    }
    let bytes = count.wrapping_mul(size);
    let granted = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_i32(slot, bytes);
        let block = e.vcall(allocator, ALLOCATE_SLOT, &args![slot]).u32();
        e.mem.set_u32(array, block);
        e.mem.i32(slot)
    });
    e.mem.set_i32(array.wrapping_add(8), granted / size);
}
const ALLOCATE_SLOT: u32 = 0xc;
const FREE_SLOT: u32 = 0x10;
// Typed from 00e401d0
pub fn identity_rotation_only_translates_the_position(
    e: &mut Engine,
    this: Ptr,
    offset: i32,
    transform: u32,
) {
    let this = this.addr();
    let rounds = e.mem.i32(this.wrapping_add(0x2c)) / e.mem.i32(this.wrapping_add(0x10));
    if rounds <= 0 {
        return;
    }
    e.with_stack(0x10, |e, copy| {
        let copy = copy.addr();
        for round in 0..rounds {
            let stride = e.mem.i32(this.wrapping_add(0x10));
            let array = e.mem.u32(this.wrapping_add(0x28));
            let index = stride.wrapping_mul(round).wrapping_add(offset);
            let element = (index as u32).wrapping_mul(0x30).wrapping_add(array);
            let position = load_vec(e, element);
            let quaternion = load_vec(e, element.wrapping_add(0x10));
            store_vec(e, copy, quaternion);
            let scale = load_vec(e, element.wrapping_add(0x20));
            let rotation = load_vec(e, transform.wrapping_add(0x10));
            let translation = load_vec(e, transform);
            let moved = rotate_and_translate(e, rotation, position, translation);
            store_vec(e, element, moved);
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(element.wrapping_add(0x10)),
                    Ptr::new(transform.wrapping_add(0x10)),
                    Ptr::new(copy)
                )
            );
            let factor = load_vec(e, transform.wrapping_add(0x20));
            store_vec(e, element.wrapping_add(0x20), mulps(factor, scale));
        }
    });
}

// Typed from 00e402e0
pub fn copy_constructor_allocates_and_copies_both_arrays(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    e.call(BASE_ANIMATION_COPY, &args![this, source]);
    e.mem.set_u32(this, 0x010e_5474);
    e.mem.set_u32(this.wrapping_add(0x28), 0);
    e.mem.set_u32(this.wrapping_add(0x2c), 0);
    e.mem.set_u32(this.wrapping_add(0x30), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0);
    e.mem.set_u32(this.wrapping_add(0x3c), 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let count = e.mem.i32(source.wrapping_add(0x2c));
    reserve_block(e, allocator, this.wrapping_add(0x28), count, 0x30);
    // The count is read again after the allocator ran.
    let count = e.mem.i32(source.wrapping_add(0x2c));
    let target = e.mem.u32(this.wrapping_add(0x28));
    e.mem.set_i32(this.wrapping_add(0x2c), count);
    let origin = e.mem.u32(source.wrapping_add(0x28));
    for element in 0..count.max(0) as u32 {
        let from = origin.wrapping_add(element.wrapping_mul(0x30));
        let to = target.wrapping_add(element.wrapping_mul(0x30));
        for row in 0..3u32 {
            let value = load_vec(e, from.wrapping_add(16 * row));
            store_vec(e, to.wrapping_add(16 * row), value);
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let count = e.mem.i32(source.wrapping_add(0x38));
    reserve_block(e, allocator, this.wrapping_add(0x34), count, 4);
    let count = e.mem.i32(source.wrapping_add(0x38));
    let target = e.mem.u32(this.wrapping_add(0x34));
    e.mem.set_i32(this.wrapping_add(0x38), count);
    let origin = e.mem.u32(source.wrapping_add(0x34));
    for element in 0..count.max(0) as u32 {
        let bits = e.mem.u32(origin.wrapping_add(4 * element));
        e.mem
            .set_u32(target.wrapping_add(4 * element), x87_quiet_bits(bits));
    }
    this
}
