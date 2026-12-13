use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTIONS: u32 = 0x20;
const BODIES: u32 = 0x08;
const CONSTRAINTS: u32 = 0x14;
const NAME: u32 = 0x38;
const PHANTOMS: u32 = 0x2c;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
fn array_assign(e: &mut Engine, array: u32, other: u32) {
    let allocator = allocator(e);
    let flags = e.mem.u32(array + 8);
    let capacity = (flags & CAPACITY_MASK) as i32;
    let other_size = e.mem.i32(other + 4);
    if capacity < other_size {
        if flags as i32 >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let bytes = (other_size as u32).wrapping_mul(4);
        let (data, granted) = e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), bytes);
            let data = e.vcall(allocator, 0xc, &args![local]).u32();
            (data, e.mem.i32(local.addr()))
        });
        e.mem.set_u32(array, data);
        e.mem
            .set_i32(array + 8, (granted + ((granted >> 31) & 3)) >> 2);
    }
    let size = e.mem.i32(other + 4);
    let data = e.mem.u32(array);
    e.mem.set_i32(array + 4, size);
    let other_data = e.mem.u32(other);
    for index in 0..size.max(0) as u32 {
        let word = e.mem.u32(other_data.wrapping_add(4 * index));
        e.mem.set_u32(data.wrapping_add(4 * index), word);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d06290
pub fn assignment_copies_the_arrays_the_name_and_the_trailing_fields(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) {
    let (this, other) = (this.addr(), other.addr());
    array_assign(e, this + BODIES, other + BODIES);
    array_assign(e, this + PHANTOMS, other + PHANTOMS);
    array_assign(e, this + CONSTRAINTS, other + CONSTRAINTS);
    array_assign(e, this + ACTIONS, other + ACTIONS);
    e.call(STRING_PTR_ASSIGN, &args![this + NAME, other + NAME]);
    let word = e.mem.u32(other + 0x3c);
    e.mem.set_u32(this + 0x3c, word);
    let flag = e.mem.u8(other + 0x40);
    e.mem.set_u8(this + 0x40, flag);
}
