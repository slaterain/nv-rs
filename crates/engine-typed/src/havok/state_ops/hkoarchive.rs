use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
// Typed from 00d60860
pub fn opens_its_writer_through_the_file_system_object(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    swap: u8,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u8(this.addr() + 0xc, swap);
    let file_system = e.mem.u32(FILE_SYSTEM_GLOBAL);
    let writer = e.vcall(file_system, 0x10, &args![name]).u32();
    e.mem.set_u32(this.addr() + 8, writer);
    this
}

// Typed from 00d608a0
pub fn builds_its_own_buffered_writer(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    swap: u8,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u8(this.addr() + 0xc, swap);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block + 4, 0x1c);
    let writer = typed_call!(FAMILY,0x00d2_74c0, crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(e, Ptr::new(block), first, second, 0u8)).addr();
    e.mem.set_u32(this.addr() + 8, writer);
    this
}
