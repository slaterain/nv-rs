use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;
const ONE: u32 = 0x0101_2068;
const UNIT_W_VECTOR: u32 = 0x010c_71b0;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const RELEASE_FIELD: u32 = 0x00c9_05b0;
fn clear_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00ce5310
pub fn initialiser_writes_the_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for (offset, word) in [
        (0x0, 0),
        (0x4, 0),
        (0x8, 0),
        (0xc, 0),
        (0x10, NOT_OWNED),
        (0x14, 0),
        (0x18, 0),
        (0x1c, NOT_OWNED),
        (0x20, 0),
        (0x24, 0),
        (0x28, NOT_OWNED),
    ] {
        e.mem.set_u32(base + offset, word);
    }
    e.mem.set_u8(base + 0x60, 1);
    for lane in 0..4 {
        e.mem.set_u32(base + 0x30 + 4 * lane, 0);
    }
    copy_vector(e, UNIT_W_VECTOR, base + 0x40);
    let one = e.mem.u32(ONE);
    for lane in 0..4 {
        e.mem.set_u32(base + 0x50 + 4 * lane, one);
    }
    this
}

// Typed from 00ce5370
pub fn destructor_frees_owned_arrays_and_releases_the_pointers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    clear_array(e, base + 0x20, 2);
    clear_array(e, base + 0x14, 0x70);
    clear_array(e, base + 8, 0x40);
    for field in [base + 4, base] {
        let pointer = e.mem.u32(field);
        if pointer != 0 {
            e.call(RELEASE_FIELD, &args![pointer]);
        }
        e.mem.set_u32(field, 0);
    }
}
