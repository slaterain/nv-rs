use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6060;
// Typed from 00d942f0
pub fn the_island_flags_are_masked_and_the_split_gets_an_empty_array(
    e: &mut Engine,
    island: u32,
    argument: u32,
) {
    let flags = e.mem.u8(island.wrapping_add(0x25));
    e.mem.set_u8(island.wrapping_add(0x25), flags & 0xfc);
    e.with_stack(0xc, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00d0_7120,
            crate::havok::registry::hkpsimulationisland_empty_callback(e, Ptr::new(island))
        );
        let world = e.mem.u32(island.wrapping_add(0x18));
        e.call(
            SPLIT_SIMULATION_ISLAND,
            &args![island, world, argument, array],
        );
    });
}
