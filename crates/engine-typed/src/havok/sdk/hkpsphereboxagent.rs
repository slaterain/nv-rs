use engine_core::prelude::*;
const BRIDGE_IS_PENETRATING: u32 = 0x00da_f8e0;
const CREATE_AGENT: u32 = 0x00d3_c400;
const CREATE_BRIDGE_AGENT: u32 = 0x00d3_c380;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const STATIC_CLOSEST_POINTS: u32 = 0x00d3_cc00;
const STATIC_PENETRATIONS: u32 = 0x00d3_c440;
const SYMMETRIC_CLOSEST_POINTS: u32 = 0x00d3_d040;
const SYMMETRIC_IS_PENETRATING: u32 = 0x00d3_ac80;
const SYMMETRIC_PENETRATIONS: u32 = 0x00d3_cfc0;
// Typed from 00d3c3c0
pub fn hkp_sphere_box_agent_cleanup(e: &mut Engine, this: u32, owner_argument: u32) -> u32 {
    let id = e.mem.u16(this + 0xc);
    if id != 0xffff {
        let owner = e.mem.u32(this + 8);
        e.vcall(owner, 0x14, &args![u32::from(id), owner_argument]);
    }
    e.vcall(this, 0, &args![1u32]).u32()
}

// Typed from 00d3cef0
pub fn registry_entries_are_the_agent_function_tables(e: &mut Engine, registry: u32) {
    e.with_stack(0x18, |e, entry| {
        let base = entry.addr();
        for (slot, target) in [
            CREATE_AGENT,
            SYMMETRIC_PENETRATIONS,
            SYMMETRIC_CLOSEST_POINTS,
            SYMMETRIC_IS_PENETRATING,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(
                base + 4 * u32::try_from(slot).expect("index fits in a game word"),
                target,
            );
        }
        e.mem.set_u8(base + 0x10, 1);
        e.mem.set_u8(base + 0x11, 0);
        e.call(REGISTER_AGENT, &args![registry, entry, 4u32, 1u32]);
        for (slot, target) in [
            CREATE_BRIDGE_AGENT,
            STATIC_PENETRATIONS,
            STATIC_CLOSEST_POINTS,
            BRIDGE_IS_PENETRATING,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(
                base + 4 * u32::try_from(slot).expect("index fits in a game word"),
                target,
            );
        }
        e.mem.set_u8(base + 0x10, 0);
        e.mem.set_u8(base + 0x11, 0);
        e.call(REGISTER_AGENT, &args![registry, entry, 1u32, 4u32]);
    });
}
