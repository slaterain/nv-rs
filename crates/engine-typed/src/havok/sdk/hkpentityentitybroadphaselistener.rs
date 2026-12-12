use engine_core::prelude::*;
const FIND_AGENT: u32 = 0x00cf_dd70;
const REMOVE_AGENT: u32 = 0x00cc_10b0;
// Typed from 00d10860
pub fn hkp_entity_entity_broad_phase_listener_remove_collision_pair(
    e: &mut Engine,
    _this: Ptr,
    pair: Ptr,
) {
    let pair = pair.addr();
    let first_handle = e.mem.u32(pair);
    let first = first_handle.wrapping_add(i32::from(e.mem.i8(first_handle + 5)) as u32);
    let second_handle = e.mem.u32(pair + 4);
    let second = second_handle.wrapping_add(i32::from(e.mem.i8(second_handle + 5)) as u32);
    let agent = e.call(FIND_AGENT, &args![first, second]).u32();
    if agent != 0 {
        e.call(REMOVE_AGENT, &args![agent]);
    }
}
