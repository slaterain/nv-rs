use engine_core::prelude::*;
const LIST_CLEAR: u32 = 0x00b4_df30;
const OBJECT_POOL: u32 = 0x011f_6238;
const POOL_FREE: u32 = 0x00aa_4060;
// Typed from 00cbc810
pub fn list_remove_unlinks_the_middle_node_then_the_head_then_empties_the_list(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) {
    let value = e.mem.u32(source.addr());
    if value == 0 {
        return;
    }
    let head = this.addr();
    let second = e.mem.u32(head + 4);
    if second == 0 && e.mem.u32(head) == 0 {
        return;
    }
    let mut previous = head;
    let mut node = head;
    while e.mem.u32(node) != value {
        previous = node;
        node = e.mem.u32(node + 4);
        if node == 0 {
            return;
        }
    }
    if node == head {
        if second == 0 {
            e.mem.set_u32(head, 0);
            return;
        }
        let next = e.mem.u32(second + 4);
        e.mem.set_u32(head + 4, next);
        let second_value = e.mem.u32(second);
        e.mem.set_u32(head, second_value);
        e.mem.set_u32(second + 4, 0);
        e.call(LIST_CLEAR, &args![second]);
        e.call(POOL_FREE, &args![OBJECT_POOL, second]);
    } else {
        let next = e.mem.u32(node + 4);
        e.mem.set_u32(previous + 4, next);
        e.mem.set_u32(node + 4, 0);
        e.call(LIST_CLEAR, &args![node]);
        e.call(POOL_FREE, &args![OBJECT_POOL, node]);
    }
}
