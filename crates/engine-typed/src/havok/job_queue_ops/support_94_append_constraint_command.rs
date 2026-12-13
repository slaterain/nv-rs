use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_costs(e: &mut Engine, scheme: u32, size: u32, a: u32, b: u32) {
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), a);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), b);
}
fn push_command_pair(e: &mut Engine, kit: Ptr, first: u32, second: u32) {
    let scheme = scheme_of(e, kit);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), first);
    let scheme = scheme_of(e, kit);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), second);
}
fn push_scheme_vector(e: &mut Engine, kit: Ptr, lanes: Lanes) -> u32 {
    let scheme = scheme_of(e, kit);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_lanes(e, scheme.wrapping_add(SCHEME_VECTORS), lanes);
    old
}
fn scheme_of(e: &Engine, kit: Ptr) -> u32 {
    e.mem.u32(kit.addr().wrapping_add(4))
}
fn vector_with_fill(e: &Engine, x: u32, y: u32) -> Lanes {
    let fill = e.mem.u32(FILL_LANE);
    [x, y, fill, fill]
}
const FILL_LANE: u32 = 0x0101_1d78;
type Lanes = [u32; 4];
const SCHEME_COMMANDS: u32 = 0x1c;
const SCHEME_COUNT_A: u32 = 0x08;
const SCHEME_COUNT_B: u32 = 0x0c;
const SCHEME_SIZE: u32 = 0x04;
const SCHEME_VECTORS: u32 = 0x10;
const SCHEME_VECTOR_COUNT: u32 = 0x14;
fn add_to(e: &mut Engine, address: u32, amount: u32) {
    let value = e.mem.u32(address);
    e.mem.set_u32(address, value.wrapping_add(amount));
}
fn push_lanes(e: &mut Engine, array: u32, lanes: Lanes) {
    make_room(e, array, 16);
    store_pushed(e, array, lanes);
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    push_word_with(e, array, value, 0x10);
}
fn make_room(e: &mut Engine, array: u32, element_size: u32) {
    make_room_with(e, array, element_size, 0x10);
}
fn push_word_with(e: &mut Engine, array: u32, value: u32, allocator_slot: u32) {
    make_room_with(e, array, 4, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn store_pushed(e: &mut Engine, array: u32, lanes: Lanes) {
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    store_lanes(e, data.wrapping_add(size.wrapping_shl(4)), lanes);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn store_lanes(e: &mut Engine, address: u32, lanes: Lanes) {
    for (index, lane) in (0u32..).zip(lanes) {
        e.mem.set_u32(address.wrapping_add(4 * index), lane);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d521b0
pub fn append_constraint_command(e: &mut Engine, this: Ptr, kind: u8, x: f32, y: f32) -> u32 {
    push_command_pair(e, this, 0x10, u32::from(kind));
    let lanes = vector_with_fill(e, x.to_bits(), y.to_bits());
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_costs(e, scheme, 0x40, 1, 1);
    old
}
