use crate::havok::tree_ops::hkaabbtree::{partition_primitives, Primitives};
use engine_core::prelude::*;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FLOAT_ONE: u32 = 0x0101_2068;
const NONE_WIDE: u32 = 0x7fff_ffff;
const WIDE_TREE_VTABLE: u32 = 0x010d_40a4;
const ZERO_VECTOR: u32 = 0x0126_7e30;
// Typed from 00d9a850
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn narrow_partition_uses_the_low_word_of_start_and_swaps(
    e: &mut Engine,
    bounds: Ptr,
    aabbs: Ptr,
    indices: Ptr,
    start: u32,
    count: i32,
    out1: Ptr,
    out2: Ptr,
    out_count1: Ptr,
    out_count2: Ptr,
) {
    partition_primitives(
        e,
        Primitives::Narrow,
        bounds.addr(),
        aabbs.addr(),
        indices.addr(),
        start as i32,
        count,
        (out1.addr(), out2.addr()),
        (out_count1.addr(), out_count2.addr()),
    );
}

// Typed from 00d9be20
pub fn manager_reset_clears_the_node_and_free_counts(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00d9c110
pub fn hk_aabb_tree_aabb_uint_construct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, WIDE_TREE_VTABLE);
    for at in [0x1cu32, 0x20, 0x24, 0x28, 0x2c, 0x30] {
        let value = if at == 0x24 || at == 0x30 {
            0x8000_0000
        } else {
            0
        };
        e.mem.set_u32(me + at, value);
    }
    let global = [
        e.mem.u32(ZERO_VECTOR),
        e.mem.u32(ZERO_VECTOR + 4),
        e.mem.u32(ZERO_VECTOR + 8),
        e.mem.u32(ZERO_VECTOR + 12),
    ];
    for target in [0x40u32, 0x50] {
        for (lane, bits) in global.into_iter().enumerate() {
            e.mem.set_u32(
                me + target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
    let one = e.mem.u32(FLOAT_ONE);
    let zero = e.mem.u32(FLOAT_ZERO);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x14, NONE_WIDE);
    for target in [0x60u32, 0x70] {
        for (lane, bits) in [one, one, one, zero].into_iter().enumerate() {
            e.mem.set_u32(
                me + target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
}
