use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_VTABLE: u32 = 0x010d_77d8;

// Typed from 00dce930
pub fn record_constructor_sets_the_vtable_and_empty_arrays(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, RECORD_VTABLE);
    e.mem.set_u32(at + 0x10, u32::MAX);
    e.mem.set_u32(at + 0x14, u32::MAX);
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0xc, 0);
    e.mem.set_u8(at + 0x18, 0);
    e.mem.set_u16(at + 0x20, 0x16);
    e.mem.set_u16(at + 0x30, 0);
    e.mem.set_u16(at + 0x32, 3);
    for offset in (0x34..=0x54).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    for array in [0x58, 0x64, 0x70] {
        e.mem.set_u32(at + array, 0x8000_0000);
    }
    for offset in [0x5c, 0x60, 0x68, 0x6c] {
        e.mem.set_u32(at + offset, 0);
    }
    for array in [0x114, 0x120] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, 0x8000_0000);
    }
    e.mem.set_u32(at + 0x12c, 0x103);
    e.mem.set_u32(at + 0x130, 1);
    this
}

// Typed from 00dce9e0
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_5d10,
        crate::havok::records::release_table(e, this)
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
