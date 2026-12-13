use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn copy_vectors(e: &mut Engine, array: u32, source: u32, count: i32) {
    let mut to = e.mem.u32(array);
    let mut from = source;
    for _ in 0..count.max(0) {
        let vector = load_vec(e, from);
        store_vec(e, to, vector);
        from = from.wrapping_add(0x10);
        to = to.wrapping_add(0x10);
    }
}
fn empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn ensure_capacity(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
}
fn free_block(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}
fn regrow_vectors(e: &mut Engine, allocator: u32, array: u32, needed: i32, size_slot: u32) {
    let capacity_word = e.mem.u32(array + 8);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    if capacity < needed {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(array);
            free_block(e, allocator, data, (capacity as u32) << 4);
        }
        e.mem.set_u32(size_slot, (needed as u32) << 4);
        let block = e.vcall(allocator, 0xc, &args![size_slot]).u32();
        e.mem.set_u32(array, block);
        let size = e.mem.i32(size_slot);
        let slots = size.wrapping_add((size >> 31) & 0xf) >> 4;
        e.mem.set_u32(array + 8, slots as u32);
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00da12b0
pub fn weld_rewrites_the_vertices_and_drops_degenerate_triangles(
    e: &mut Engine,
    geometry: u32,
    tolerance: f32,
    compact: u8,
    vertex_remap: u32,
    triangle_remap: u32,
) {
    let triangle_count = e.mem.i32(geometry + 0x10);
    let vertex_count = e.mem.i32(geometry + 4);
    let allocator = router_allocator(e);
    ensure_capacity(e, allocator, vertex_remap, vertex_count, 4);
    let tolerance_bits = x87_quiet_bits(tolerance.to_bits());
    e.mem.set_u32(vertex_remap + 4, vertex_count as u32);
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        // `A1` (unique vertices) at +0x44, `A2` (compacted vertices) at +0x2c, `A3` (new indices)
        // at +0x38; `+0x24` is the size word the allocator calls travel in.
        let unique = frame + 0x44;
        empty_array(e, unique);
        e.call(
            0x00da_0f10,
            &args![
                geometry,
                unique,
                vertex_remap,
                f32::from_bits(tolerance_bits),
            ],
        );
        let unique_count = e.mem.i32(unique + 4);
        if compact != 0 {
            let compacted = frame + 0x2c;
            let table = frame + 0x38;
            empty_array(e, compacted);
            empty_array(e, table);
            let allocator = router_allocator(e);
            ensure_capacity(e, allocator, table, unique_count, 4);
            let table_size = e.mem.i32(table + 4);
            let table_data = e.mem.u32(table);
            let fill = unique_count.wrapping_sub(table_size);
            if fill > 0 {
                for slot in 0..fill as u32 {
                    let at = table_data
                        .wrapping_add((table_size as u32).wrapping_mul(4))
                        .wrapping_add(4 * slot);
                    e.mem.set_u32(at, 0xffff_ffff);
                }
            }
            e.mem.set_u32(table + 4, unique_count as u32);
            let mut index = 0i32;
            if e.mem.i32(vertex_remap + 4) > 0 {
                loop {
                    let table_data = e.mem.u32(table);
                    let remap_data = e.mem.u32(vertex_remap);
                    let unique_index = e
                        .mem
                        .u32(remap_data.wrapping_add((index as u32).wrapping_mul(4)));
                    let slot = table_data.wrapping_add(unique_index.wrapping_mul(4));
                    let mut new_index = e.mem.u32(slot);
                    if new_index == 0xffff_ffff {
                        new_index = e.mem.u32(compacted + 4);
                        e.mem.set_u32(slot, new_index);
                        let source = (unique_index << 4).wrapping_add(e.mem.u32(unique));
                        let allocator = router_allocator(e);
                        let capacity = e.mem.u32(compacted + 8) & 0x3fff_ffff;
                        if e.mem.u32(compacted + 4) == capacity {
                            typed_call!(
                                FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    Ptr::new(allocator),
                                    Ptr::new(compacted),
                                    0x10u32 as i32
                                )
                            );
                        }
                        let vector = load_vec(e, source);
                        let target =
                            (e.mem.u32(compacted + 4) << 4).wrapping_add(e.mem.u32(compacted));
                        store_vec(e, target, vector);
                        let size = e.mem.u32(compacted + 4).wrapping_add(1);
                        e.mem.set_u32(compacted + 4, size);
                    }
                    let remap_data = e.mem.u32(vertex_remap);
                    e.mem.set_u32(
                        remap_data.wrapping_add((index as u32).wrapping_mul(4)),
                        new_index,
                    );
                    index += 1;
                    if index >= e.mem.i32(vertex_remap + 4) {
                        break;
                    }
                }
            }
            let allocator = router_allocator(e);
            let new_count = e.mem.i32(compacted + 4);
            regrow_vectors(e, allocator, geometry, new_count, frame + 0x24);
            e.mem.set_u32(geometry + 4, new_count as u32);
            let from = e.mem.u32(compacted);
            copy_vectors(e, geometry, from, new_count);
            let allocator = router_allocator(e);
            let table_capacity = e.mem.u32(table + 8);
            e.mem.set_u32(table + 4, 0);
            if (table_capacity as i32) >= 0 {
                let bytes = (table_capacity & 0x3fff_ffff).wrapping_mul(4);
                let data = e.mem.u32(table);
                free_block(e, allocator, data, bytes);
            }
            e.mem.set_u32(table, 0);
            e.mem.set_u32(table + 8, 0x8000_0000);
            let allocator = router_allocator(e);
            let compacted_capacity = e.mem.u32(compacted + 8);
            e.mem.set_u32(compacted + 4, 0);
            if (compacted_capacity as i32) >= 0 {
                let bytes = (compacted_capacity & 0x3fff_ffff) << 4;
                let data = e.mem.u32(compacted);
                free_block(e, allocator, data, bytes);
            }
        } else {
            let allocator = router_allocator(e);
            regrow_vectors(e, allocator, geometry, unique_count, frame + 0x24);
            e.mem.set_u32(geometry + 4, unique_count as u32);
            let from = e.mem.u32(unique);
            copy_vectors(e, geometry, from, unique_count);
        }
        let allocator = router_allocator(e);
        let unique_capacity = e.mem.u32(unique + 8);
        e.mem.set_u32(unique + 4, 0);
        if (unique_capacity as i32) >= 0 {
            let bytes = (unique_capacity & 0x3fff_ffff) << 4;
            let data = e.mem.u32(unique);
            free_block(e, allocator, data, bytes);
        }
        for index in 0..triangle_count.max(0) as u32 {
            let triangles = e.mem.u32(geometry + 0xc);
            let triangle = triangles.wrapping_add(16 * index);
            for word in 0..3u32 {
                let old = e.mem.u32(triangle + 4 * word);
                let remap_data = e.mem.u32(vertex_remap);
                let new = e.mem.u32(remap_data.wrapping_add(old.wrapping_mul(4)));
                e.mem.set_u32(triangle + 4 * word, new);
            }
        }
        let allocator = router_allocator(e);
        ensure_capacity(e, allocator, triangle_remap, triangle_count, 4);
        let triangle_array = geometry.wrapping_add(0xc);
        e.mem.set_u32(triangle_remap + 4, triangle_count as u32);
        let mut cursor = e.mem.u32(triangle_array);
        for index in 0..triangle_count.max(0) as u32 {
            let triangles = e.mem.u32(triangle_array);
            let triangle = triangles.wrapping_add(16 * index);
            e.call(0x00da_0ba0, &args![frame + 0x1b, triangle]).u32();
            let mut new_index = 0xffff_ffff;
            if e.mem.u8(frame + 0x1b) == 0 {
                let start = e.mem.u32(triangle_array);
                for word in 0..4u32 {
                    let value = e.mem.u32(triangle + 4 * word);
                    e.mem.set_u32(cursor + 4 * word, value);
                }
                new_index = (cursor.wrapping_sub(start) as i32 >> 4) as u32;
                cursor = cursor.wrapping_add(0x10);
            }
            let remap_data = e.mem.u32(triangle_remap);
            e.mem.set_u32(remap_data.wrapping_add(4 * index), new_index);
        }
        let new_count = (cursor.wrapping_sub(e.mem.u32(triangle_array)) as i32) >> 4;
        let allocator = router_allocator(e);
        ensure_capacity(e, allocator, triangle_array, new_count, 0x10);
        e.mem.set_u32(triangle_array + 4, new_count as u32);
    });
}
