use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_MOVE: u32 = 0x00d2_cc70;
const COLLECT_VERTEX_POSITIONS: u32 = 0x00e6_1480;
const APPEND_GEOMETRY: u32 = 0x00e6_1530;
const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
const INSERT_VERTICES: u32 = 0x00d5_a4c0;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
fn section_id_of(e: &mut Engine, ids: u32, key: u32) -> u32 {
    let size = e.mem.i32(ids.wrapping_add(4));
    if size > 0 {
        let data = e.mem.u32(ids);
        for index in 0..size as u32 {
            if e.mem.u32(data.wrapping_add(4 * index)) == key {
                return index;
            }
        }
    }
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(ids.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(ids.wrapping_add(4)) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(ids), 4u32 as i32)
        );
    }
    let count = e.mem.u32(ids.wrapping_add(4));
    let data = e.mem.u32(ids);
    e.mem.set_u32(data.wrapping_add(count.wrapping_mul(4)), key);
    let count = e.mem.u32(ids.wrapping_add(4));
    e.mem.set_u32(ids.wrapping_add(4), count.wrapping_add(1));
    size as u32
}
// Typed from 00e4aaa0
pub fn insert_shifts_the_tail_and_copies_the_new_elements(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove: i32,
    items: u32,
    insert: i32,
) {
    let this = this.addr();
    let size = e.mem.i32(this.wrapping_add(4));
    let new_size = size.wrapping_sub(remove).wrapping_add(insert);
    let tail = size.wrapping_sub(index).wrapping_sub(remove);
    let capacity = (e.mem.u32(this.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this),
                wanted,
                0x10u32 as i32
            )
        );
    }
    let data = e.mem.u32(this);
    let source = (remove.wrapping_add(index) as u32)
        .wrapping_shl(4)
        .wrapping_add(data);
    let destination = (index.wrapping_add(insert) as u32)
        .wrapping_shl(4)
        .wrapping_add(data);
    e.call(
        MEM_MOVE,
        &args![destination, source, (tail as u32).wrapping_shl(4)],
    );
    let mut cursor = (index as u32).wrapping_shl(4).wrapping_add(e.mem.u32(this));
    for element in 0..insert.max(0) as u32 {
        let from = items.wrapping_add(16 * element);
        for word in 0..4u32 {
            let value = e.mem.u32(from.wrapping_add(4 * word));
            e.mem.set_u32(cursor.wrapping_add(4 * word), value);
        }
        cursor = cursor.wrapping_add(16);
    }
    e.mem.set_i32(this.wrapping_add(4), new_size);
}

// Typed from 00e4ab50
pub fn every_section_gets_the_collect_call_with_the_argument(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) {
    let this = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0xc)) {
        let sections = e.mem.u32(this.wrapping_add(8));
        let section = e.mem.u32(sections.wrapping_add(index.wrapping_mul(4)));
        e.call(COLLECT_VERTEX_POSITIONS, &args![section, argument]);
        index += 1;
    }
}

// Typed from 00e4ab80
pub fn geometry_is_appended_with_the_vertex_offset_and_section_ids(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    ids: u32,
) {
    let this = this.addr();
    let mut section_id = u32::MAX;
    if e.mem.i32(this.wrapping_add(0xc)) <= 0 {
        return;
    }
    let mut index = 0i32;
    loop {
        let offset = e.mem.u32(target.wrapping_add(4));
        if ids != 0 {
            let sections = e.mem.u32(this.wrapping_add(8));
            let section = e
                .mem
                .u32(sections.wrapping_add((index as u32).wrapping_mul(4)));
            let key = e.mem.u32(section.wrapping_add(0x18));
            section_id = section_id_of(e, ids, key);
        }
        e.with_stack(0x20, |e, geometry| {
            let geometry = geometry.addr();
            for array in [geometry, geometry.wrapping_add(0xc)] {
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array.wrapping_add(4), 0);
                e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
            }
            let sections = e.mem.u32(this.wrapping_add(8));
            let section = e
                .mem
                .u32(sections.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(APPEND_GEOMETRY, &args![section, geometry, section_id]);
            let triangles = geometry.wrapping_add(0xc);
            let mut triangle = 0u32;
            while (triangle as i32) < e.mem.i32(triangles.wrapping_add(4)) {
                for word in [0u32, 4, 8] {
                    let data = e.mem.u32(triangles);
                    let at = data
                        .wrapping_add(triangle.wrapping_mul(16))
                        .wrapping_add(word);
                    let value = e.mem.u32(at).wrapping_add(offset);
                    e.mem.set_u32(at, value);
                }
                triangle += 1;
            }
            let vertex_count = e.mem.u32(geometry.wrapping_add(4));
            let vertex_data = e.mem.u32(geometry);
            let allocator = heap_allocator(e);
            e.call(
                INSERT_VERTICES,
                &args![target, allocator, offset, vertex_data, vertex_count],
            );
            let triangle_count = e.mem.u32(triangles.wrapping_add(4));
            let triangle_data = e.mem.u32(triangles);
            let at_end = e.mem.u32(target.wrapping_add(0x10));
            let allocator = heap_allocator(e);
            typed_call!(FAMILY,0x00e4_ae00, crate::havok::sdk::support_116_insert_is_a_splice_without_removal::insert_is_a_splice_without_removal(e, Ptr::new(target.wrapping_add(0xc)), allocator, at_end, triangle_data, triangle_count));
            e.call(GEOMETRY_DESTRUCTOR, &args![geometry]);
        });
        index += 1;
        if index >= e.mem.i32(this.wrapping_add(0xc)) {
            break;
        }
    }
}
