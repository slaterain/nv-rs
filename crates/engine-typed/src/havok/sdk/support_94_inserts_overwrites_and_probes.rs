use engine_core::prelude::*;
const EMPTY_KEY: u32 = 0xffff_ffff;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
// Typed from 00d5f480
pub fn inserts_overwrites_and_probes(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    key: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let me = this.addr();
    let entries = e.mem.u32(me + 4);
    let mask = e.mem.u32(me + 8);
    let doubled = (entries & 0x7fff_ffff).wrapping_add(entries & 0x7fff_ffff) as i32;
    if doubled > mask as i32 {
        let wanted = mask.wrapping_add(mask).wrapping_add(2);
        e.call(0x00d5_f670, &args![this, allocator, wanted]);
    }
    let mask = e.mem.u32(me + 8);
    let table = e.mem.u32(me);
    let mut index = (key >> 4).wrapping_mul(HASH_MULTIPLIER) & mask;
    let mut added = 1u32;
    if e.mem.u32(table.wrapping_add(index << 4)) != EMPTY_KEY {
        loop {
            if e.mem.u32(table.wrapping_add(index << 4)) == key {
                added = 0;
                break;
            }
            index = index.wrapping_add(1) & mask;
            if e.mem.u32(table.wrapping_add(index << 4)) == EMPTY_KEY {
                break;
            }
        }
    }
    let count = e.mem.u32(me + 4).wrapping_add(added);
    e.mem.set_u32(me + 4, count);
    let slot = index << 4;
    e.mem.set_u32(table.wrapping_add(slot), key);
    let values = e.mem.u32(me).wrapping_add(slot).wrapping_add(4);
    e.mem.set_u32(values, first);
    e.mem.set_u32(values + 4, second);
    e.mem.set_u32(values + 8, third);
}
