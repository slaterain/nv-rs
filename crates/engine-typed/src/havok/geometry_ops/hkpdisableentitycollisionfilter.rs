use engine_core::prelude::*;

// Typed from 00e467d0
pub fn entity_list_walk_disables_a_match_on_either_address(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first: u32,
    second: u32,
) -> Ptr {
    let data = e.mem.u32(this.addr() + 0x2c);
    let count = e.mem.i32(this.addr() + 0x30);
    let mut enabled = 1;
    for index in 0..count.max(0) as u32 {
        let entry = e.mem.u32(data + 4 * index).wrapping_add(0x10);
        if entry == first || entry == second {
            enabled = 0;
            break;
        }
    }
    e.mem.set_u8(result.addr(), enabled);
    result
}
