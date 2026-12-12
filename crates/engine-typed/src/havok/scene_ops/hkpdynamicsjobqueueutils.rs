use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
// Typed from 00d96530
pub fn hkp_agent_sector_header_allocate(e: &mut Engine, count: i32, size: u32) -> Ptr {
    let block = allocate(
        e,
        (i32::from(i16::from_le_bytes(
            (count).to_le_bytes()[..2].try_into().unwrap(),
        )) * 4
            + 0xc) as u32,
    );
    let sector_size = size << 4;
    e.mem.set_u32(block + 4, count as u32);
    e.mem.set_u32(block, count as u32);
    e.mem.set_u32(block + 8, sector_size + 0x20);
    for index in 0..count.max(0) as u32 {
        let sector = allocate(e, sector_size + 0x20);
        e.mem.set_u32(block + 0xc + 4 * index, sector);
        if sector != 0 {
            let header = sector + 0x10;
            e.mem.set_u32(header, 0x10);
            e.mem.set_u32(header + 4, 0);
            e.mem.set_u32(header + 8, sector_size);
        }
    }
    Ptr::new(block)
}
