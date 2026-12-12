use super::layouts::HkUnionFind;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn parents(e: &Engine, this: Ptr<HkUnionFind>) -> u32 {
    let array = e.get(this, HkUnionFind::m_parents);
    e.mem.u32(array.addr())
}
fn write(e: &mut Engine, base: u32, index: i32, value: i32) {
    e.mem.set_i32(word(base, index), value);
}
fn word(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(4))
}
fn read(e: &Engine, base: u32, index: i32) -> i32 {
    e.mem.i32(word(base, index))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NO_OWNED_MEMORY: u32 = 0x8000_0000;
// Typed from 00d27f70
pub fn constructor_makes_every_node_a_root(
    e: &mut Engine,
    this: Ptr<HkUnionFind>,
    array: Ptr,
    count: i32,
) {
    e.set(this, HkUnionFind::m_parents, array);
    e.set(this, HkUnionFind::m_numNodes, count);
    let mut index = 0;
    while index < count {
        let data = parents(e, this);
        write(e, data, index, -1);
        index += 1;
    }
}

// Typed from 00d28030
pub fn join_merges_into_the_smaller_root_and_compresses_paths(
    e: &mut Engine,
    this: Ptr<HkUnionFind>,
    a: i32,
    b: i32,
) {
    let mut data = parents(e, this);
    let mut cursor_a = a;
    let parent_of_a = read(e, data, a);
    if parent_of_a >= 0 {
        let mut root = parent_of_a;
        let mut next = parent_of_a;
        while next >= 0 {
            root = next;
            next = read(e, data, root);
        }
        loop {
            let old = read(e, data, cursor_a);
            write(e, data, cursor_a, root);
            data = parents(e, this);
            cursor_a = old;
            if read(e, data, old) < 0 {
                break;
            }
        }
    }
    data = parents(e, this);
    let mut cursor_b = b;
    let parent_of_b = read(e, data, b);
    if parent_of_b >= 0 {
        let mut root = parent_of_b;
        let mut next = parent_of_b;
        while next >= 0 {
            root = next;
            next = read(e, data, root);
        }
        loop {
            let old = read(e, data, cursor_b);
            write(e, data, cursor_b, root);
            data = parents(e, this);
            cursor_b = old;
            if read(e, data, old) < 0 {
                break;
            }
        }
    }
    if cursor_a == cursor_b {
        return;
    }
    data = parents(e, this);
    let size_a = read(e, data, cursor_a);
    if cursor_a < cursor_b {
        let size_b = read(e, data, cursor_b);
        write(e, data, cursor_a, size_a.wrapping_add(size_b));
        data = parents(e, this);
        write(e, data, cursor_b, cursor_a);
    } else {
        let size_b = read(e, data, cursor_b);
        write(e, data, cursor_b, size_b.wrapping_add(size_a));
        data = parents(e, this);
        write(e, data, cursor_a, cursor_b);
    }
}

// Typed from 00d280e0
pub fn flatten_points_every_node_at_its_root(e: &mut Engine, this: Ptr<HkUnionFind>) {
    let start = parents(e, this);
    let count = e.get(this, HkUnionFind::m_numNodes);
    let end = word(start, count);
    let mut cursor = start;
    while cursor != end {
        let entry = e.mem.i32(cursor);
        if entry >= 0 && read(e, start, entry) >= 0 {
            loop {
                let entry = e.mem.i32(cursor);
                let grand = read(e, start, entry);
                e.mem.set_i32(cursor, grand);
                let data = parents(e, this);
                let entry = e.mem.i32(cursor);
                if read(e, data, entry) < 0 {
                    break;
                }
            }
        }
        cursor = cursor.wrapping_add(4);
    }
}

// Typed from 00d28120
pub fn numbering_groups_collects_their_sizes(e: &mut Engine, this: Ptr<HkUnionFind>, sizes: Ptr) {
    typed_call!(FAMILY,0x00d2_80e0, crate::havok::collection_ops::support_92_constructor_makes_every_node_a_root::flatten_points_every_node_at_its_root(e, this.cast()));
    let array = sizes.addr();
    let mut group = 0;
    let mut index = 0;
    while index < e.get(this, HkUnionFind::m_numNodes) {
        let data = parents(e, this);
        let entry = read(e, data, index);
        if entry < 0 {
            let size = entry.wrapping_neg();
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        4u32 as i32
                    )
                );
            }
            let count = e.mem.u32(array + 4);
            let slot = word(e.mem.u32(array), count as i32);
            e.mem.set_i32(slot, size);
            e.mem.set_u32(array + 4, count.wrapping_add(1));
            let data = parents(e, this);
            write(e, data, index, group);
            group += 1;
        } else {
            let root_entry = read(e, data, entry);
            write(e, data, index, root_entry);
        }
        index += 1;
    }
}

// Typed from 00d281b0
pub fn moving_the_biggest_group_to_the_front_renumbers_the_nodes(
    e: &mut Engine,
    this: Ptr<HkUnionFind>,
    sizes: Ptr,
) -> i32 {
    let count = e.mem.i32(sizes.addr() + 4);
    let data = e.mem.u32(sizes.addr());
    let mut biggest = read(e, data, 0);
    let mut best = 0;
    let mut index = 1;
    if count <= index {
        return 0;
    }
    while index < count {
        let size = read(e, data, index);
        if biggest < size {
            biggest = size;
            best = index;
        }
        index += 1;
    }
    if best == 0 {
        return 0;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let (table, capacity_flags) = if count == 0 {
        (0, NO_OWNED_MEMORY)
    } else {
        // The exe's frame (`SUB ESP,0x8`, four pushes): 0x18 bytes, the byte count at +0x10
        // (00d2820e).
        let (table, granted) = e.with_stack(0x18, |e, frame| {
            let bytes = frame.addr() + 0x10;
            e.mem.set_i32(bytes, count.wrapping_mul(4));
            let table = e.vcall(allocator, 0xc, &args![bytes]).u32();
            (table, e.mem.i32(bytes))
        });
        // Signed division by 4 (`CDQ; AND EDX, 3; ADD; SAR 2`).
        let quarter = (granted.wrapping_add((granted >> 31) & 3) >> 2) as u32;
        (
            table,
            if quarter == 0 {
                NO_OWNED_MEMORY
            } else {
                quarter
            },
        )
    };
    let mut position = 0;
    while position < count {
        e.mem.set_i32(word(table, position), position);
        position += 1;
    }
    e.mem.set_i32(table, best);
    write(e, table, best, 0);
    let sizes_data = e.mem.u32(sizes.addr());
    let first = read(e, sizes_data, 0);
    let moved = read(e, sizes_data, best);
    write(e, sizes_data, best, first);
    let sizes_data = e.mem.u32(sizes.addr());
    write(e, sizes_data, 0, moved);
    let mut node = 0;
    while node < e.get(this, HkUnionFind::m_numNodes) {
        let data = parents(e, this);
        let entry = read(e, data, node);
        let renumbered = read(e, table, entry);
        write(e, data, node, renumbered);
        node += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    if (capacity_flags as i32) >= 0 {
        let bytes = (capacity_flags & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![table, bytes]);
    }
    best
}
