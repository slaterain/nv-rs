use engine_core::prelude::*;

// Typed from 00d61600
pub fn finds_a_character_below_the_end(
    e: &mut Engine,
    this: Ptr,
    wanted: u8,
    start: i32,
    end: i32,
) -> i32 {
    let last = e.mem.i32(this.addr().wrapping_add(4)).wrapping_sub(1);
    let limit = end.min(last);
    if start >= limit {
        return -1;
    }
    let data = e.mem.u32(this.addr());
    let mut index = start;
    loop {
        if e.mem.u8(data.wrapping_add(index as u32)) == wanted {
            return index;
        }
        index = index.wrapping_add(1);
        if index >= limit {
            return -1;
        }
    }
}
