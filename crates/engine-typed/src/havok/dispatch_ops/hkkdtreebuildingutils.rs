use engine_core::prelude::*;
fn copy_16(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
// Typed from 00d9dab0
pub fn hk_kd_tree_building_utils_project_primitives(
    e: &mut Engine,
    source: Ptr,
    start: i32,
    end: i32,
    entries: Ptr,
) {
    let mut destination = ((start as u32) << 4).wrapping_add(entries.addr());
    let mut index = start;
    if start < end {
        e.with_stack(16, |e, entry| {
            while index < end {
                let key = e.vcall(source.addr(), 0x10, &args![index as u32]).u32();
                e.vcall(source.addr(), 0x14, &args![key, entry]);
                e.mem.set_u16(
                    entry.addr() + 6,
                    u16::from_le_bytes([key.to_le_bytes()[0], key.to_le_bytes()[1]]),
                );
                e.mem.set_u16(entry.addr() + 0xe, (key >> 16) as u16);
                index += 1;
                copy_16(e, destination, entry.addr());
                destination = destination.wrapping_add(0x10);
            }
        });
    }
}
