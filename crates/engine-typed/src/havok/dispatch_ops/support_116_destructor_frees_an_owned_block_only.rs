use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn set_working_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010e_88b4);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_88a4);
}
// Typed from 00e48740
pub fn destructor_frees_an_owned_block_only(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    set_working_vtables(e, this);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let flags = e.mem.u32(this.wrapping_add(0x14));
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(this.wrapping_add(0xc));
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_8894);
    e.mem.set_u32(this, 0x0102_e388);
}

// Typed from 00e48830
pub fn the_group_filter_answers_its_out_pointer(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    if (first ^ second) & 0xffff_0000 != 0 || first & 0xffff_0000 == 0 {
        let word = e.mem.u32(this.wrapping_add(0x34 + 4 * (first & 0x1f)));
        e.mem
            .set_u8(out, u8::from(word & (1 << (second & 0x1f)) != 0));
        return out;
    }
    let hit = (((second >> 5) ^ first) & 0x3e0 != 0) && (((first >> 5) ^ second) & 0x3e0 != 0);
    e.mem.set_u8(out, u8::from(hit));
    out
}

// Typed from 00e48a80
pub fn constructors_store_their_tables(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this.wrapping_add(0x14), 0x010c_3b8c);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010c_3bac);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010c_3b98);
    e.mem.set_u32(this.wrapping_add(8), 0x010c_3b80);
    e.mem.set_u32(this, 0x0102_e388);
}
