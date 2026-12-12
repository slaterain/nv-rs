use engine_core::prelude::*;
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
// Typed from 00e3f950
pub fn get_num_data_chunks(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    let a = this.addr();
    let mut chunks = if (e.mem.u32(a + NUM_TRANSFORM_TRACKS) as i32) <= 0 {
        1
    } else {
        2
    };
    if (e.mem.u32(a + NUM_FLOAT_TRACKS) as i32) > 0 {
        chunks += 1;
    }
    chunks
}
