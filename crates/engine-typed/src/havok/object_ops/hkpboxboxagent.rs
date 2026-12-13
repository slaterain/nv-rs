use engine_core::prelude::*;

// Typed from 00d40180
pub fn hkp_box_box_agent_cleanup(e: &mut Engine, this: Ptr, argument: u32) {
    let agent = this.addr();
    if e.mem.u8(agent + 0x31) != 0 {
        let mut index = 0u32;
        let mut slot = agent + 0x12;
        loop {
            let owner = e.mem.u32(agent + 8);
            let id = u32::from(e.mem.u16(slot));
            e.vcall(owner, 0x14, &args![id, argument]);
            index += 1;
            slot += 4;
            if index >= u32::from(e.mem.u8(agent + 0x31)) {
                break;
            }
        }
    }
    e.vcall(agent, 0, &args![1u32]);
}
