use engine_core::prelude::*;

// Typed from 00da2b50
pub fn hk_stack_tracer_call_tree_get_call_stack(
    e: &mut Engine,
    this: Ptr,
    node: i32,
    buffer: u32,
    max: i32,
) -> i32 {
    let tree = this.addr();
    let mut count: i32 = 0;
    let mut node = node;
    if max > 0 {
        loop {
            if node <= 0 {
                break;
            }
            let offset = (node as u32).wrapping_shl(4);
            let data = e.mem.u32(tree);
            let address = e.mem.u32(offset.wrapping_add(data));
            e.mem
                .set_u32(buffer.wrapping_add((count as u32).wrapping_mul(4)), address);
            let data = e.mem.u32(tree);
            node = e.mem.i32(offset.wrapping_add(data).wrapping_add(4));
            count += 1;
            if count >= max {
                break;
            }
        }
    }
    count
}
