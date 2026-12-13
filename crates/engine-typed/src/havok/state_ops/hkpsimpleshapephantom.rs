use engine_core::prelude::*;
fn collision_function(
    e: &Engine,
    base: u32,
    index: i32,
    dispatcher: u32,
    offset: u32,
) -> (u32, u32) {
    let own_shape = e.mem.u32(base + 0x10);
    let own_type = e.mem.u32(own_shape + 0xc);
    let other = item_at(e, e.mem.u32(base + 0x160), index);
    let other_shape = e.mem.u32(other);
    let other_type = e.mem.u32(other_shape + 0xc);
    let cell = own_type
        .wrapping_add(0xd)
        .wrapping_shl(5)
        .wrapping_add(other_type);
    let kind = u32::from(e.mem.u8(dispatcher.wrapping_add(cell)));
    let function = e.mem.u32(
        dispatcher
            .wrapping_add(kind.wrapping_mul(20))
            .wrapping_add(offset),
    );
    (function, other)
}
fn item_at(e: &Engine, table: u32, index: i32) -> u32 {
    e.mem.u32(item_address(table, index))
}
fn item_address(table: u32, index: i32) -> u32 {
    table.wrapping_add((index as u32).wrapping_mul(4))
}
// Typed from 00d1f520
pub fn hkp_simple_shape_phantom_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    input: u32,
) {
    let base = this.addr();
    let mut input = input;
    if input == 0 {
        let world = e.mem.u32(base + 8);
        input = e.mem.u32(world + 0x78);
    }
    let mut index = e.mem.i32(base + 0x164).wrapping_sub(1);
    let dispatcher = e.mem.u32(input);
    while index >= 0 {
        let (function, other) = collision_function(e, base, index, dispatcher, 0x9a4);
        e.call(function, &args![base + 0x10, other, input, collector]);
        if e.mem.u8(collector + 4) != 0 {
            break;
        }
        index = index.wrapping_sub(1);
    }
}
