use engine_core::prelude::*;
const AABB_TREE_QUERY: u32 = 0x00d9_a2a0;
const KD_TREE_QUERY: u32 = 0x00d9_84b0;
const QUERY_MARGIN: u32 = 0x0104_da4c;
// Typed from 00d08740
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn queries_both_trees_with_stack_objects(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) {
    let base = this.addr();
    e.with_stack(0x90, |e, object| {
        let q = object.addr();
        let tree = e.mem.u32(base + 0x10);
        if tree != 0 {
            let margin = x87_quiet_bits(e.mem.u32(QUERY_MARGIN));
            e.mem.set_u32(q, 0x010c_cfcc);
            e.mem.set_u32(q + 0x24, 0);
            e.mem.set_u32(q + 0x80, margin);
            e.call(
                KD_TREE_QUERY,
                &args![q, tree, word_1, word_2, word_3, word_4, word_5, word_6, word_7],
            );
        }
        if e.mem.u8(base + 0x24) != 0 {
            let margin = x87_quiet_bits(e.mem.u32(QUERY_MARGIN));
            e.mem.set_u32(q + 0x80, margin);
            let inactive_tree = e.mem.u32(base + 0xc);
            e.mem.set_u32(q, 0x010c_cfec);
            e.mem.set_u32(q + 4, 0x010c_cfe0);
            e.mem.set_u32(q + 0x24, 0);
            e.call(
                AABB_TREE_QUERY,
                &args![
                    q,
                    inactive_tree,
                    word_1,
                    word_2,
                    word_3,
                    word_4,
                    word_5,
                    word_6,
                    word_7
                ],
            );
        }
    });
}
