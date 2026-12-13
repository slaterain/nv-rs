use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d5e750
pub fn constructs_and_collects_the_bounds(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    count: i32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0x16);
    e.mem.set_u32(me + 0x14, 0x010c_6fb0);
    e.mem.set_u32(me, 0x010d_10c4);
    e.mem.set_u32(me + 0x14, 0x010d_10a4);
    e.mem.set_u32(me + 0x44, 0);
    e.mem.set_u32(me + 0x48, 0);
    e.mem.set_u32(me + 0x4c, 0x8000_0000);
    e.mem.set_u32(me + 0x18, 1.0f32.to_bits());
    typed_call!(FAMILY,0x00d5_e6e0, crate::havok::dispatch_ops::support_94_copies_the_pointers_and_adds_a_reference_to_each::copies_the_pointers_and_adds_a_reference_to_each(e, this, source, count));
    typed_call!(FAMILY,0x00d5_e210, crate::havok::record_ops::support_94_slot_10_gives_the_field_address_or_null::without_children_or_flag(e, this, 1u8));
    this
}
