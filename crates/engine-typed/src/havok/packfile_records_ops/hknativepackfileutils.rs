use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SECTIONS_AT: u32 = 0x40;
const SECTION_SIZE: u32 = 0x30;
fn twelfth(difference: u32) -> i32 {
    (difference as i32) / 12
}
// Typed from 00dc07d0
pub fn measure_packfile_sections(e: &mut Engine, data: Ptr, _unused_2: u32) -> u32 {
    let data = data.addr();
    let count = e.mem.i32(data + 0x14);
    let sections = if count > 0 { data + SECTIONS_AT } else { 0 };
    let mut quotients = 0i32;
    let mut sizes = 0u32;
    let mut leftover_size = 0u32;
    let mut processed = 0i32;
    if count >= 2 {
        let pairs = (count - 2) as u32 >> 1;
        for pair in 0..=pairs {
            for half in 0..2u32 {
                let section = sections + 0x60 * pair + SECTION_SIZE * half;
                let virtual_fixups = e.mem.u32(section + 0x20);
                let exports = e.mem.u32(section + 0x24);
                quotients = quotients.wrapping_add(twelfth(exports.wrapping_sub(virtual_fixups)));
                sizes = sizes.wrapping_add(
                    e.mem
                        .u32(section + 0x18)
                        .wrapping_add(e.mem.u32(section + 0x2c))
                        .wrapping_sub(exports),
                );
            }
        }
        processed = (pairs as i32 + 1) * 2;
    }
    let mut single = 0i32;
    if processed < e.mem.i32(data + 0x14) {
        let section = sections + SECTION_SIZE * processed as u32;
        let virtual_fixups = e.mem.u32(section + 0x20);
        let exports = e.mem.u32(section + 0x24);
        single = twelfth(exports.wrapping_sub(virtual_fixups));
        leftover_size = e
            .mem
            .u32(section + 0x18)
            .wrapping_sub(e.mem.u32(section + 0x28))
            .wrapping_sub(exports)
            .wrapping_add(e.mem.u32(section + 0x2c))
            .wrapping_add(e.mem.u32(section + 0x28));
    }
    let map_bytes = typed_call!(
        FAMILY,
        0x00cb_17f0,
        crate::havok::group_ops::hkmap::size_helpers(e, quotients.wrapping_add(single))
    );
    let count_bytes = (e.mem.u32(data + 0x14)).wrapping_mul(SECTION_SIZE);
    count_bytes
        .wrapping_add(sizes)
        .wrapping_add(map_bytes)
        .wrapping_add(0x20)
        .wrapping_add(leftover_size)
}
