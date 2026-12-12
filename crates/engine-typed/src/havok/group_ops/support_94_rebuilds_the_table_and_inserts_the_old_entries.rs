use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_KEY: u32 = 0xffff_ffff;
// Typed from 00d5f670
pub fn rebuilds_the_table_and_inserts_the_old_entries(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    wanted: i32,
) {
    let me = this.addr();
    let slots = if wanted > 8 { wanted } else { 8 };
    let owned = e.mem.u32(me + 4) & 0x8000_0000;
    let old_table = e.mem.u32(me);
    let old_mask = e.mem.u32(me + 8);
    let old_slots = old_mask.wrapping_add(1);
    let table = e.vcall(allocator, 4, &args![(slots as u32) << 4]).u32();
    e.mem.set_u32(me, table);
    if slots > 0 {
        for slot in 0..slots as u32 {
            let table = e.mem.u32(me);
            e.mem.set_u32(table.wrapping_add(slot * 16), EMPTY_KEY);
        }
    }
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, (slots as u32).wrapping_sub(1));
    if (old_slots as i32) > 0 {
        let mut slot = old_table;
        for _ in 0..old_slots {
            let key = e.mem.u32(slot);
            if key != EMPTY_KEY {
                let first = e.mem.u32(slot + 4);
                let second = e.mem.u32(slot + 8);
                let third = e.mem.u32(slot + 0xc);
                typed_call!(FAMILY,0x00d5_f480, crate::havok::sdk::support_94_inserts_overwrites_and_probes::inserts_overwrites_and_probes(e, this, allocator, key, first, second, third));
            }
            slot = slot.wrapping_add(0x10);
        }
    }
    if owned == 0 {
        e.vcall(allocator, 8, &args![old_table, old_slots << 4]);
    }
}
