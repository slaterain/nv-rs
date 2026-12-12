use engine_core::prelude::*;
const ISLAND_ENTITIES: u32 = 0x48;
// Typed from 00cb3f90
pub fn orders_islands_by_the_unique_id_of_their_first_entity(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
) -> Ptr {
    let before = if b.addr() == 0 {
        false
    } else if a.addr() == 0 {
        true
    } else {
        let first_of_a = e.mem.u32(e.mem.u32(a.addr() + ISLAND_ENTITIES));
        let first_of_b = e.mem.u32(e.mem.u32(b.addr() + ISLAND_ENTITIES));
        e.mem.u32(first_of_a + 0xd4) < e.mem.u32(first_of_b + 0xd4)
    };
    e.mem.set_u8(result.addr(), u8::from(before));
    result
}
