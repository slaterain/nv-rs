use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dffb00
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY,0x00e4_6b80, crate::havok::utility_ops::hkpconstrainedsystemfilterclass::destructor_body_installs_vtables_and_releases(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e46b80
pub fn destructor_body_installs_vtables_and_releases(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let held = e.mem.u32(base + 0x34);
    e.mem.set_u32(base, 0x010e_7874);
    e.mem.set_u32(base + 0x8, 0x010e_7868);
    e.mem.set_u32(base + 0xc, 0x010e_7854);
    e.mem.set_u32(base + 0x10, 0x010e_7848);
    e.mem.set_u32(base + 0x14, 0x010e_783c);
    e.mem.set_u32(base + 0x30, 0x010e_781c);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(base + 0x30, 0x010c_b1e4);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x8, 0x010c_3b80);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00e46da0
pub fn four_word_variant_asks_the_filter(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> Ptr {
    let filter = e.mem.u32(this.addr() + 0x24);
    if filter != 0 {
        let enabled = e.with_stack(4, |e, result| {
            let answer = e
                .vcall(
                    filter + 0x10,
                    0,
                    &args![result, word_1, word_2, word_3, word_4],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}
