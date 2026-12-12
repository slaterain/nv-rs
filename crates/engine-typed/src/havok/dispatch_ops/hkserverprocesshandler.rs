use engine_core::prelude::*;

// Typed from 00d60d40
pub fn finds_the_index_of_a_process_by_id(e: &mut Engine, this: u32, id: u32) -> i32 {
    let count = e.mem.i32(this + 0x3c);
    let mut index: i32 = 0;
    if count > 0 {
        loop {
            let data = e.mem.u32(this + 0x38);
            let process = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            if e.vcall(process, 4, &args![]).u32() == id {
                return index;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    -1
}
