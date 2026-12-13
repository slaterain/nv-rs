use super::layouts::HkpSimulationIsland;
use engine_core::prelude::*;
const ACTION_ISLAND: u32 = 0x0c;
// Typed from 00d07130
pub fn remove_action_nulls_its_slot_and_flags_the_island(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    action: Ptr,
) {
    let size = e.get(this, HkpSimulationIsland::m_actionsSize);
    let data = e.get(this, HkpSimulationIsland::m_actions).addr();
    let mut index: i32 = -1;
    let mut candidate = 0;
    while candidate < size {
        if e.mem
            .u32(data.wrapping_add((candidate as u32).wrapping_mul(4)))
            == action.addr()
        {
            index = candidate;
            break;
        }
        candidate += 1;
    }
    let data = e.get(this, HkpSimulationIsland::m_actions).addr();
    e.mem
        .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), 0);
    e.mem.set_u32(action.addr() + ACTION_ISLAND, 0);
    let flags = e.get(this, HkpSimulationIsland::flags);
    e.set(this, HkpSimulationIsland::flags, (flags & 0xdd) | 0x11);
}
