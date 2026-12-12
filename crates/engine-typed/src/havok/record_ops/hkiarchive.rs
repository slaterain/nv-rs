use super::layouts::HkIArchive;
use engine_core::prelude::*;

// Typed from 00dd8fe0
pub fn hk_i_archive_read_array_generic(
    e: &mut Engine,
    this: Ptr<HkIArchive>,
    buffer: u32,
    element_size: u32,
    count: i32,
) {
    let total = element_size.wrapping_mul(count as u32);
    let reader = e.get(this, HkIArchive::reader).addr();
    e.vcall(reader, 0x10, &args![buffer, total]);
    if !e.get(this, HkIArchive::swapBytes) {
        return;
    }
    if !matches!(element_size, 2 | 4 | 8) {
        return;
    }
    for index in 0..u32::try_from(count).unwrap_or_default() {
        let element = buffer.wrapping_add(index.wrapping_mul(element_size));
        let mut bytes = e.mem.bytes(element, element_size);
        bytes.reverse();
        e.mem.write(element, &bytes);
    }
}

// Typed from 00dd90d0
pub fn hk_i_archive_read_raw(e: &mut Engine, this: Ptr<HkIArchive>, buffer: u32, size: u32) -> u32 {
    let reader = e.get(this, HkIArchive::reader).addr();
    e.vcall(reader, 0x10, &args![buffer, size]).u32()
}

// Typed from 00dd90e0
pub fn hk_i_archive_is_ok(e: &mut Engine, this: Ptr<HkIArchive>, flag: Ptr) -> Ptr {
    let reader = e.get(this, HkIArchive::reader).addr();
    e.vcall(reader, 0xc, &args![flag]);
    flag
}
