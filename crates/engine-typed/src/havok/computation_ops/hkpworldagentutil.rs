use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cc10b0
pub fn hkp_world_agent_util_remove_agent(e: &mut Engine, entry: Ptr) -> u32 {
    let entry = entry.addr();
    let collidable_a = e.mem.u32(entry.wrapping_add(0x10));
    let owner_a =
        collidable_a.wrapping_add(i32::from(e.mem.i8(collidable_a.wrapping_add(0x10))) as u32);
    let collidable_b = e.mem.u32(entry.wrapping_add(0x14));
    let group_a = e.mem.u32(owner_a.wrapping_add(0xcc));
    let owner_b =
        collidable_b.wrapping_add(i32::from(e.mem.i8(collidable_b.wrapping_add(0x10))) as u32);
    let group_b = e.mem.u32(owner_b.wrapping_add(0xcc));
    let chosen = if group_a == group_b {
        let flags = e.mem.u8(group_a.wrapping_add(0x25));
        e.mem.set_u8(group_a.wrapping_add(0x25), (flags & 0xfd) | 1);
        group_a
    } else if e.mem.u8(owner_a.wrapping_add(0xe8)) == 5 {
        group_b
    } else if e.mem.u8(owner_b.wrapping_add(0xe8)) == 5 {
        group_a
    } else {
        let island = typed_call!(FAMILY,0x00cc_0e20, crate::havok::dispatch_ops::hkpworldagentutil::hkp_world_agent_util_get_island_from_agent_entry(e, entry, Ptr::new(group_a), Ptr::new(group_b)));
        let flags = e.mem.u8(group_a.wrapping_add(0x25));
        e.mem.set_u8(group_a.wrapping_add(0x25), (flags & 0xfd) | 1);
        let second_group = e.mem.u32(owner_b.wrapping_add(0xcc));
        let flags = e.mem.u8(second_group.wrapping_add(0x25));
        e.mem
            .set_u8(second_group.wrapping_add(0x25), (flags & 0xfd) | 1);
        island.addr()
    };
    let holder = e.mem.u32(chosen.wrapping_add(0x18));
    let value = e.mem.u32(holder.wrapping_add(0x80));
    let manager = e.mem.u32(entry.wrapping_add(8));
    typed_call!(
        FAMILY,
        0x00cf_ea30,
        crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_destroy_agent(
            e,
            Ptr::new(chosen.wrapping_add(0x58)),
            Ptr::new(entry),
            Ptr::new(value),
            chosen
        )
    );
    e.vcall(manager, 0x24, &args![entry]).u32()
}
