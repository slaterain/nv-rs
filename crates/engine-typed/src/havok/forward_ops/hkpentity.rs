use engine_core::prelude::*;
fn constraint_at(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let me = this.addr();
    let masters = i32::from(e.mem.u16(me + 0xb0));
    if index < masters {
        let data = e.mem.u32(me + 0xac);
        e.mem
            .u32((index as u32).wrapping_mul(0x30).wrapping_add(data))
    } else {
        let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
        e.mem
            .u32(data.wrapping_add(((index - masters) as u32).wrapping_mul(4)))
    }
}
const ENTITY_SLAVES_DATA: u32 = 0xb4;
// Typed from 00c9c390
pub fn constraint_count_and_lookup_span_masters_then_slaves_2(
    e: &mut Engine,
    this: Ptr,
    index: i32,
) -> u32 {
    constraint_at(e, this, index)
}

// Typed from 00c9c3c0
pub fn constraint_count_and_lookup_span_masters_then_slaves_3(
    e: &mut Engine,
    this: Ptr,
    index: i32,
) -> u32 {
    constraint_at(e, this, index)
}
