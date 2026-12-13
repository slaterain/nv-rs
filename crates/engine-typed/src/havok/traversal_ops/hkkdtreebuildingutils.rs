use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;
fn copy_16(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
fn copy_bounds_constant(e: &mut Engine, destination: u32) {
    for word in 0..4 {
        let value = e.mem.u32(BOUNDS_CONSTANT + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}
const BOUNDS_CONSTANT: u32 = 0x0126_84d0;
fn allocate_scratch_entries(e: &mut Engine, count: i32, request: u32) -> (u32, u32) {
    let allocator = heap_allocator(e);
    if count == 0 {
        return (0, EMPTY_CAPACITY);
    }
    e.mem.set_u32(request, (count as u32) << 4);
    let data = e.vcall(allocator, 0xc, &args![request]).u32();
    let capacity = e.mem.i32(request) / 16;
    (
        data,
        if capacity == 0 {
            EMPTY_CAPACITY
        } else {
            capacity as u32
        },
    )
}
fn build_in_four_parts(
    e: &mut Engine,
    source: Ptr,
    tree: Ptr,
    f: u32,
    root: u32,
    data_b: u32,
    capacity_b: u32,
) {
    let t = tree.addr();
    let first = e.mem.u32(t + 4);

    for part in 0..4u32 {
        let context = f + 0xf4 + 0x50 * part;
        e.mem.set_u32(context + 8, 0xffff_ffff);
        e.mem.set_u32(context, f + 0x74 + 8 * part);
        copy_bounds_constant(e, context + 0x40);
    }
    let primitives = e.vcall(source.addr(), 0xc, &args![]).u32();
    e.call(
        SPLIT_TREE_BUILDING,
        &args![
            f + 0x28,
            root,
            first,
            primitives,
            f + 0xf4,
            f + 0x54,
            f + 0x34
        ],
    );
    let size = e.mem.i32(t + 0x18);
    let quarter = size / 4;
    let rest = size
        .wrapping_sub(quarter)
        .wrapping_sub(quarter)
        .wrapping_sub(quarter);
    e.mem.set_i32(f + 0x68, quarter);
    e.mem.set_i32(f + 0x64, quarter);
    e.mem.set_i32(f + 0x6c, quarter);
    e.mem.set_i32(f + 0x70, rest);
    e.mem.set_u32(f + 8, 8);
    for part in 0..4u32 {
        let context = f + 0xf4 + 0x50 * part;
        let node = e.mem.u32(context);
        let word0 = e.mem.u32(node);
        let word1 = e.mem.u32(node + 4);
        e.mem.set_u32(f + 0x4c, word0);
        let sibling = e.mem.u32(context + 4);
        e.mem.set_u32(f + 0xa8, sibling);
        let first = e.mem.u32(t + 4);
        e.mem.set_u32(f + 0xa4, f + 0x4c);
        e.mem.set_u32(f + 0x50, word1);
        let range_start = e.mem.u32(context + 0xc);
        e.mem.set_u32(f + 0xac, first);
        let range_end = e.mem.u32(context + 0x10);
        copy_bounds_constant(e, f + 0xe4);
        e.mem.set_u32(f + 0xb0, range_start);
        e.mem.set_u32(f + 0xb4, range_end);
        copy_16(e, f + 0xc4, context + 0x20);
        typed_call!(
            FAMILY,
            0x00df_3110,
            crate::havok::scalar::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(
                e,
                Ptr::new(f + 0x234)
            )
        );
        let running = e.mem.u32(f + 8);
        let nodes = e.mem.u32(f + 0x10);
        e.mem.set_u32(f + 0xd4, f + 0x234);
        e.mem
            .set_u32(f + 0x24, nodes.wrapping_add(running.wrapping_mul(8)));
        let part_size = e.mem.u32(f + 0x64 + 4 * part);
        let rounded = (part_size & 1).wrapping_add(part_size);
        let offset = e.mem.u32(f + 0x54 + 4 * part).wrapping_add(rounded);
        e.mem.set_u32(f + 0x54 + 4 * part, offset);
        e.mem.set_u32(f + 8, running.wrapping_add(offset));
        let leaf_data = e.mem.u32(t + 0x1c);
        e.mem.set_u32(f + 0x30, 1);
        let built = e
            .call(
                BUILD_TREE_RECURSIVE,
                &args![f + 0xa4, f + 0x24, leaf_data, f + 0x30, f + 0x64 + 4 * part],
            )
            .u32();
        e.mem.set_u32(f + 0x94 + 4 * part, built.wrapping_add(2));
        typed_call!(
            FAMILY,
            0x00df_3160,
            crate::havok::registry::hk_kd_tree_builder_sparse_writer_flush(e, Ptr::new(f + 0x234))
        );
    }
    let primitives = e.vcall(source.addr(), 0xc, &args![]).i32();
    typed_call!(FAMILY,0x00d9_d950, crate::havok::link_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_complete_distributed_build(e, tree, primitives, Ptr::<()>::new(f + 0x94), Ptr::<()>::new(f + 0x54)));
    free_scratch_entries(e, data_b, capacity_b);
}
fn free_scratch_entries(e: &mut Engine, data: u32, capacity: u32) {
    let allocator = heap_allocator(e);
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 4],
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const SPLIT_TREE_BUILDING: u32 = 0x00df_37b0;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
// Typed from 00d9d880
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_kd_tree_building_utils_build_tree(
    e: &mut Engine,
    buffers: Ptr,
    nodes: u32,
    leaf_data: u32,
    context_word: u32,
    count: u32,
    counter: u32,
    result: Ptr,
) {
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        // The root's projected entry (16 bytes at +0x10): low bounds 0, high bounds 0xffff; the
        // two key halves (+0x16, +0x1e) are uninitialised in the exe.
        for offset in [0x10, 0x12, 0x14] {
            e.mem.set_u16(f + offset, 0);
        }
        for offset in [0x18, 0x1a, 0x1c] {
            e.mem.set_u16(f + offset, 0xffff);
        }
        e.mem.set_u32(f + 4, nodes);
        e.mem.set_u32(f + 0x20, buffers.addr());
        e.mem.set_u32(f + 0x24, 0);
        e.mem.set_u32(f + 0x2c, 0);
        e.mem.set_u32(f + 0x30, count);
        e.mem.set_u32(f + 0x28, context_word);
        copy_bounds_constant(e, f + 0x60);
        copy_16(e, f + 0x40, f + 0x10);
        e.mem.set_u32(f + 8, 1);
        typed_call!(
            FAMILY,
            0x00df_3110,
            crate::havok::scalar::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(
                e,
                Ptr::new(f + 0x70)
            )
        );
        e.mem.set_u32(f + 0x50, f + 0x70);
        e.mem.set_u32(f + 0xc, counter);
        let built = e
            .call(
                BUILD_TREE_RECURSIVE,
                &args![f + 0x20, f + 4, leaf_data, f + 8, f + 0xc],
            )
            .u32();
        e.mem.set_u32(result.addr(), built);
        typed_call!(
            FAMILY,
            0x00df_3160,
            crate::havok::registry::hk_kd_tree_builder_sparse_writer_flush(e, Ptr::new(f + 0x70))
        );
    });
}

// Typed from 00d9db30
pub fn hk_kd_tree_building_utils_build_tree_ov2(e: &mut Engine, buffers: Ptr, job: Ptr) {
    let j = job.addr();
    let count = e.mem.i32(j + 0x10);
    if count > 0 {
        let counter = e.mem.u32(j + 0x18);
        let leaf_data = e.mem.u32(j + 0x1c);
        let context_word = e.mem.u32(j + 4);
        let nodes = e.mem.u32(j);
        typed_call!(FAMILY,0x00d9_d880, crate::havok::traversal_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_build_tree(e, buffers, nodes, leaf_data, context_word, count as u32, counter, Ptr::<()>::new(j + 0xc)));
    }
}

// Typed from 00d9db60
pub fn hk_kd_tree_building_utils_build_tree_distributed(e: &mut Engine, source: Ptr, tree: Ptr) {
    e.with_stack(0x344, |e, frame| {
        let f = frame.addr();
        let t = tree.addr();
        let root = e.mem.u32(t);
        e.mem.set_u32(f + 0x10, root);
        let count = e.vcall(source.addr(), 0xc, &args![]).i32();
        let (data_a, capacity_a) = allocate_scratch_entries(e, count, f + 0x20);
        e.mem.set_u32(f + 0x14, data_a);
        e.mem.set_u32(f + 0x18, capacity_a);
        let count = e.vcall(source.addr(), 0xc, &args![]).i32();
        let (data_b, capacity_b) = allocate_scratch_entries(e, count, f + 0x1c);
        e.mem.set_u32(f + 0xc, data_b);
        e.mem.set_u32(f + 4, capacity_b);
        e.mem.set_u32(f + 0x28, data_a);
        e.mem.set_u32(f + 0x2c, data_b);
        let primitives = e.vcall(source.addr(), 0xc, &args![]).i32();
        typed_call!(FAMILY,0x00d9_dab0, crate::havok::dispatch_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_project_primitives(e, source, 0i32, primitives, Ptr::new(data_a)));
        // The root entry's low and high bounds (the key halves at +0x3a and +0x42 are padding).
        for offset in [0x34, 0x36, 0x38] {
            e.mem.set_u16(f + offset, 0);
        }
        for offset in [0x3c, 0x3e, 0x40] {
            e.mem.set_u16(f + offset, 0xffff);
        }
        let primitives = e.vcall(source.addr(), 0xc, &args![]).i32();
        if primitives < 8 {
            let first = e.mem.u32(t + 4);
            let counter = e.mem.u32(t + 0x18);
            let leaf_data = e.mem.u32(t + 0x1c);
            let root = e.mem.u32(t);
            let built = e.vcall(source.addr(), 0xc, &args![]).u32();
            typed_call!(FAMILY,0x00d9_d880, crate::havok::traversal_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_build_tree(e, Ptr::<()>::new(f + 0x28), root, leaf_data, first, built, counter, Ptr::<()>::new(t + 0xc)));
            free_scratch_entries(e, data_b, capacity_b);
        } else {
            build_in_four_parts(e, source, tree, f, root, data_b, capacity_b);
        }
        free_scratch_entries(e, data_a, capacity_a);
    });
}
