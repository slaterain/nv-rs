use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dd7c40
pub fn the_walk_answers_its_flag_pointer(
    e: &mut Engine,
    this: u32,
    out_done: u32,
    count: i32,
    out_count: u32,
) -> u32 {
    let mut looked = 0i32;
    if count > 0 {
        loop {
            let current = e.mem.u32(this + 8);
            if current != 0 {
                let block = e.mem.u32(current);
                if block == 0 {
                    e.mem.set_i32(out_count, looked);
                    e.mem.set_u32(this + 8, 0);
                    e.mem.set_u8(out_done, 1);
                    return out_done;
                }
                if typed_call!(FAMILY,0x00dd_7b40, crate::havok::dispatch_ops::support_99_a_block_with_all_its_elements_free_is_taken_whole::a_block_with_all_its_elements_free_is_taken_whole(e, this, block)) == 0 {
                    e.mem.set_u32(this + 8, block);
                } else {
                    let next = e.mem.u32(block);
                    let current = e.mem.u32(this + 8);
                    e.mem.set_u32(current, next);
                    let list = e.mem.u32(this + 0x10);
                    e.mem.set_u32(block, list);
                    e.mem.set_u32(this + 0x10, block);
                }
            } else {
                let block = e.mem.u32(this + 0xc);
                if block == 0 {
                    e.mem.set_i32(out_count, looked);
                    e.mem.set_u32(this + 8, 0);
                    e.mem.set_u8(out_done, 1);
                    return out_done;
                }
                if typed_call!(FAMILY,0x00dd_7b40, crate::havok::dispatch_ops::support_99_a_block_with_all_its_elements_free_is_taken_whole::a_block_with_all_its_elements_free_is_taken_whole(e, this, block)) == 0 {
                    e.mem.set_u32(this + 8, block);
                } else {
                    let next = e.mem.u32(block);
                    let list = e.mem.u32(this + 0x10);
                    e.mem.set_u32(this + 0xc, next);
                    e.mem.set_u32(block, list);
                    e.mem.set_u32(this + 0x10, block);
                }
            }
            looked += 1;
            if looked >= count {
                break;
            }
        }
    }
    e.mem.set_i32(out_count, looked);
    let done = e.mem.u32(this + 8) == 0;
    e.mem.set_u8(out_done, u8::from(done));
    out_done
}
