use engine_core::prelude::*;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00df3210
pub fn eight_vectors_are_zeroed(e: &mut Engine, target: u32) -> u32 {
    for vector in 0..8 {
        for lane in 0..4 {
            e.mem.set_u32(target + 0x10 * vector + 4 * lane, 0);
        }
    }
    target.wrapping_add(0x60)
}

// Typed from 00df32a0
pub fn entries_are_set_and_vectors_copied(e: &mut Engine, array: u32, index: u32) {
    let entry = array.wrapping_add(index.wrapping_mul(8));
    e.mem.set_u32(entry, 0x7fff_ffff);
    e.mem.set_u32(entry + 4, 0);
}

// Typed from 00df32d0
pub fn entries_are_set_and_vectors_copied_ov2(
    e: &mut Engine,
    entries: u32,
    source: u32,
    destination: u32,
    slot: u32,
    index: u32,
) {
    let offset = index << 4;
    copy_vector(
        e,
        source.wrapping_add(offset),
        destination.wrapping_add(offset),
    );
    let entry = entries.wrapping_add(slot.wrapping_mul(8));
    e.mem.set_u32(entry, index & 0x7fff_ffff);
    e.mem.set_u32(entry + 4, 1);
}

// Typed from 00df3330
pub fn entries_are_set_and_vectors_copied_ov3(
    e: &mut Engine,
    entries: u32,
    source: u32,
    destination: u32,
    slot: u32,
    index: u32,
    count: i32,
) -> u32 {
    let offset = index << 4;
    let entry = entries.wrapping_add(slot.wrapping_mul(8));
    e.mem.set_u32(entry, index & 0x7fff_ffff);
    e.mem.set_u32(entry + 4, count as u32);
    if count > 0 {
        let mut from = source.wrapping_add(offset);
        let mut to = destination.wrapping_add(offset);
        for _ in 0..count {
            copy_vector(e, from, to);
            from = from.wrapping_add(0x10);
            to = to.wrapping_add(0x10);
        }
    }
    (count as u32).wrapping_add(count as u32).wrapping_sub(2)
}
