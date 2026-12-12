use engine_core::prelude::*;
fn replace_entry(e: &mut Engine, slot: u32, object: u32) {
    e.call(ADD_REFERENCE, &args![object]);
    let old = e.mem.u32(slot);
    e.call(REMOVE_REFERENCE, &args![old]);
    e.mem.set_u32(slot, object);
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00cfb1f0
pub fn two_mirrored_entries_are_replaced_with_reference_counting(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    first: u32,
    second: u32,
) {
    let table = this.addr() + 0xc;
    let slot = table.wrapping_add(first.wrapping_add(second.wrapping_mul(8)).wrapping_mul(4));
    replace_entry(e, slot, object);
    let slot = table.wrapping_add(second.wrapping_add(first.wrapping_mul(8)).wrapping_mul(4));
    replace_entry(e, slot, object);
}
