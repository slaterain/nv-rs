use engine_core::prelude::*;
const ADD_AGENT: u32 = 0x00cc_0f40;
// Typed from 00d10800
pub fn adds_an_agent_when_the_pair_table_says_so(e: &mut Engine, this: Ptr, pair: Ptr) {
    let owner = e.mem.u32(this.addr() + 4);
    let pair = pair.addr();
    let first_handle = e.mem.u32(pair);
    let first = first_handle.wrapping_add(i32::from(e.mem.i8(first_handle + 5)) as u32);
    let second_handle = e.mem.u32(pair + 4);
    let second = second_handle.wrapping_add(i32::from(e.mem.i8(second_handle + 5)) as u32);
    let second_type = i32::from(e.mem.i8(second + 0x1a));
    let input = e.mem.u32(owner + 0x78);
    let first_type = i32::from(e.mem.i8(first + 0x1a));
    let table = e.mem.u32(input);
    let selector = e.mem.u8((second_type as u32)
        .wrapping_add(table)
        .wrapping_add((first_type.wrapping_mul(5) as u32).wrapping_mul(2))
        .wrapping_add(0x1bb0));
    if selector != 0 {
        let offset = (i32::from(selector as i8) as u32) << 6;
        let value = e.mem.u32(offset.wrapping_add(table).wrapping_add(0x1c30));
        e.mem.set_u32(input + 0x14, value);
        e.call(ADD_AGENT, &args![first, second, input]);
    }
}
