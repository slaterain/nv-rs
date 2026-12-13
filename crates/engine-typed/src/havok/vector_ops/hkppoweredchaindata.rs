use super::{load_bits, store_bits};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const ZERO_VECTOR: u32 = 0x0126_83b0;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn copy_bits(e: &mut Engine, from: u32, to: u32) {
    let v = load_bits(e, from);
    store_bits(e, to, v);
}

// Typed from 00e3b850
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn adding_a_link_grows_the_array_only_when_it_is_full(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    target: u32,
    motor_x: u32,
    motor_y: u32,
    motor_z: u32,
) {
    let array = this.addr() + 0x18;
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x50u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let element = size.wrapping_mul(0x50).wrapping_add(e.mem.u32(array));
    copy_bits(e, pivot_a, element);
    copy_bits(e, pivot_b, element + 0x10);
    copy_bits(e, target, element + 0x20);
    e.mem.set_u32(element + 0x40, motor_x);
    e.call(ADD_REFERENCE, &args![motor_x]);
    e.mem.set_u32(element + 0x44, motor_y);
    e.call(ADD_REFERENCE, &args![motor_y]);
    e.mem.set_u32(element + 0x48, motor_z);
    e.call(ADD_REFERENCE, &args![motor_z]);
    e.mem.set_u8(element + 0x4c, 0);
    copy_bits(e, ZERO_VECTOR, element + 0x30);
}
