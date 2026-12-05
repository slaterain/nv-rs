//! `hkArray` of 16-byte elements as the tree nodes' pointer and word arrays use it (the code at
//! `0066d9e0` to `0066db70`): the append, the release through the thread's allocator, the
//! elements' constructor and the allocator's free slot.

use super::{world, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The array's capacity (`0062a100`, `thiscall`: the capacity word's low 30 bits), its elements'
/// destruction (`0062a120`, `thiscall`), the allocator lookup (`004a4840`, `thiscall` on a zeroed
/// stack byte, one word) and the element constructor (`004a3f10`, `thiscall` on the element, one
/// word).
const ARRAY_CAPACITY: u32 = 0x0062_a100;
const ARRAY_DESTROY_ELEMENTS: u32 = 0x0062_a120;
const ARRAY_ALLOCATOR: u32 = 0x004a_4840;
const ELEMENT_CONSTRUCT: u32 = 0x004a_3f10;
/// The capacity word's flag bit 31: the array does not own its buffer.
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const ELEMENT_SIZE: u32 = 0x10;

// Typed from 0066d9e0
/// Appends one 16-byte element to the array at `this` (data `+0`, size `+4`): when the size equals
/// the capacity (`0062a100`) it grows the array first (`00c90940`), then constructs the element at
/// `data + size * 16` from `value` ([`construct_elements`] with a count of 1) and increments the
/// size. Answers `this`.
pub fn append_element(e: &mut Engine, this: Ptr, allocator: u32, value: u32) -> Ptr {
    let base = this.addr();
    let capacity = e.call(ARRAY_CAPACITY, &args![this]).u32();
    if e.mem.u32(base.wrapping_add(4)) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            world::reserve_more(e, Ptr::new(allocator), this, ELEMENT_SIZE as i32)
        );
    }
    let element = (e.mem.u32(base.wrapping_add(4)) << 4).wrapping_add(e.mem.u32(base));
    typed_call!(
        FAMILY,
        0x0066_db30,
        construct_elements(e, element, 1, value, 0)
    );
    let size = e.mem.u32(base.wrapping_add(4));
    e.mem.set_u32(base.wrapping_add(4), size.wrapping_add(1));
    this
}

// Typed from 0066dab0
/// Asks `004a4840` (on a zeroed byte on its stack, with `this`) for the allocator and releases the
/// array through it ([`release`]).
pub fn release_with_allocator(e: &mut Engine, this: Ptr) {
    let allocator = e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0);
        e.call(ARRAY_ALLOCATOR, &args![byte, this]).u32()
    });
    typed_call!(FAMILY, 0x0066_dae0, release(e, this, allocator));
}

// Typed from 0066dae0
/// The array's release (data `+0`, capacity and flags `+8`): destroys the elements (`0062a120`);
/// unless the capacity word has bit 31 set, frees the buffer through `allocator` ([`free_block`]
/// with the data and the capacity, `0062a100`); then clears the data and sets the capacity word to
/// `0x80000000`.
pub fn release(e: &mut Engine, this: Ptr, allocator: u32) {
    let base = this.addr();
    e.call(ARRAY_DESTROY_ELEMENTS, &args![this]);
    if e.mem.u32(base.wrapping_add(8)) & DONT_DEALLOCATE == 0 {
        let capacity = e.call(ARRAY_CAPACITY, &args![this]).u32();
        let data = e.mem.u32(base);
        typed_call!(
            FAMILY,
            0x0066_db70,
            free_block(e, Ptr::new(allocator), data, capacity)
        );
    }
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(8), DONT_DEALLOCATE);
}

// Typed from 0066db30
/// Constructs `count` 16-byte elements from `first` on (signed count), each with `value`
/// (`004a3f10`); the fourth word, a tag byte, is not read.
pub fn construct_elements(e: &mut Engine, first: u32, count: i32, value: u32, _tag: u32) {
    let mut index = 0i32;
    while index < count {
        let element = ((index as u32) << 4).wrapping_add(first);
        e.call(ELEMENT_CONSTRUCT, &args![element, value]);
        index += 1;
    }
}

// Typed from 0066db70
/// Calls the allocator's slot 0x10 with `first` and `count * 16` (`count << 4`); its answer is
/// passed on.
pub fn free_block(e: &mut Engine, this: Ptr, first: u32, count: u32) -> u32 {
    e.vcall(this.addr(), 0x10, &args![first, count << 4]).u32()
}
