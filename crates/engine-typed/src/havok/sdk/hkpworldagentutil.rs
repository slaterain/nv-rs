use engine_core::prelude::*;
const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
const WARP_TIME_IN_AGENT: u32 = 0x00cf_dc90;
// Typed from 00cc0ea0
pub fn hkp_world_agent_util_invalidate_tim(e: &mut Engine, container: Ptr, tim: u32) {
    let c = container.addr();
    let mut index = 0u32;
    if e.mem.i32(c + 0x64) > 0 {
        loop {
            let elements = e.mem.u32(c + 0x60);
            let agent = e.mem.u32(elements.wrapping_add(index.wrapping_mul(8)));
            e.call(INVALIDATE_TIM_IN_AGENT, &args![agent, tim]);
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(c + 0x64) {
                break;
            }
        }
    }
}

// Typed from 00cc0ed0
pub fn hkp_world_agent_util_warp_time(
    e: &mut Engine,
    island: Ptr,
    first: f32,
    second: f32,
    third: u32,
) {
    let mut chunk = 0u32;
    if e.mem.i32(island.addr() + 0x60) > 0 {
        loop {
            let chunks = e.mem.u32(island.addr() + 0x5c);
            let mut entry = e.mem.u32(chunks + 4 * chunk);
            chunk += 1;
            let end = if chunk as i32 == e.mem.i32(island.addr() + 0x60) {
                e.mem.u32(island.addr() + 0x58).wrapping_add(entry)
            } else {
                entry.wrapping_add(0x200)
            };
            while entry < end {
                e.call(
                    WARP_TIME_IN_AGENT,
                    &args![entry, x87_quiet(first), x87_quiet(second), third],
                );
                entry = entry.wrapping_add(u32::from(e.mem.u8(entry + 3)));
            }
            if chunk as i32 >= e.mem.i32(island.addr() + 0x60) {
                break;
            }
        }
    }
}
