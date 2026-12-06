//! The obstacle and door records of `navmesh_util`: the mesh's obstacle-undo record array at
//! `NavMesh + 0xD0` and its indexed removal, the closed-door records at `+0x68` (the scan that
//! marks the triangles a door closes and the removal by the door's form id), the triangle's
//! obstacle edge lists (the edge map at `+0x88`, the preferred-vertex array at `+0x98` and the
//! neighbour-edge map at `+0xE4`), the door record's destructor, and the mesh's repair of the
//! neighbouring meshes' portal records.
//!
//! These run on the main thread and on the AI threads (the family's row is `Threads::Both`). The
//! one float chain, the door-bounds narrowing of `006997e0`, is computed in `f64` exactly as the
//! translation does (the absolute values, their comparisons and the product with the exe's double)
//! and stored with [`to_float`]; the door repair's squared distances go to [`point::length_squared`]
//! and compare as `f64` against the exe's double, as `FCOM m64` does.

use super::layout::{NavMesh, NavMeshInfo};
use super::{double_global, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Offsets inside a `NavMesh` this module reads.
const UNDO_ARRAY: u32 = 0xd0;
const CLOSED_DOOR_ARRAY: u32 = 0x68;
const EDGE_MAP: u32 = 0x88;
const PREFERRED_VERTEX_ARRAY: u32 = 0x98;
const NEIGHBOUR_EDGE_MAP: u32 = 0xe4;

/// The exe's data: the three `float`s the door-bounds scan starts its adjustment from (`011f426c`),
/// the `double` the narrowed extent scales by (`0106b168`) and the `double` the door repair's
/// endpoint distances are limited by (`0106b178`).
const RANDOM_POINT_BASE: u32 = 0x011f_426c;
const SCALE_DOUBLE: u32 = 0x0106_b168;
const DISTANCE_LIMIT: u32 = 0x0106_b178;

/// Callees outside the family, by address.
const CUTTER_NEW: u32 = 0x006b_bb80;
const CUTTER_UNDO: u32 = 0x006b_c3e0;
const CUTTER_RELEASE: u32 = 0x006b_c8e0;
const CUTTER_REDO: u32 = 0x006b_bd30;
const CUTTER_DROP: u32 = 0x006b_bc50;
const VECTOR_CTOR_ITERATOR: u32 = 0x00ec_782f;
const VECTOR_DTOR_ITERATOR: u32 = 0x00ec_5fce;
const COPY_WORD: u32 = 0x006e_5cc0;
const WORD_ELEMENT: u32 = 0x005e_eda0;
const SET_TRIANGLE_FLAGS: u32 = 0x0069_1570;
const CLOSED_DOOR_APPEND: u32 = 0x0069_b030;
const BOUNDS_REFERENCE: u32 = 0x0063_3c90;
const REFERENCE_DROP: u32 = 0x0045_cec0;
const REMOVE_RECORD: u32 = 0x0098_3720;
const CLEAR_TRIANGLE_FLAGS: u32 = 0x0051_9270;
const MAP_AT_END: u32 = 0x0069_b080;
const TOPOLOGY_REPAIR: u32 = 0x0069_9b60;
const CLEAR_EDGE_LIST: u32 = 0x0084_54f0;
const MAP_INSERT: u32 = 0x0069_b0a0;
const MAP_FIND: u32 = 0x0069_b240;
const WORD_COMPARATOR: u32 = 0x0069_b1b0;
const POINTER_NEW: u32 = 0x0042_fb00;
const POINTER_DROP: u32 = 0x0042_fa40;
const HEAP_FREE: u32 = 0x0040_1030;

// Typed from 00699000
/// Removes the indexed obstacle undo record from the mesh's array at `+0xD0`
/// (`thiscall(mesh, index, context)`). If it is the newest entry, it is undone when its state
/// (+8) is 1, then released and removed. Older entries are left in place when their referenced
/// triangle range is empty ([`obstacle_record_max_type`] is 0); otherwise the later records are
/// undone and replayed in index order, with the state-1 records' sources captured and redone.
/// Always returns 1.
pub fn remove_undo_record(e: &mut Engine, this: Ptr<NavMesh>, index: u32, context: Ptr) -> u32 {
    let array = this.byte_add(UNDO_ARRAY);
    let record_at = |e: &mut Engine, index: u32| -> Ptr {
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        Ptr::new(typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, entry)
        ))
    };
    // 0069903e..00699059: the record is fetched first, then the size.
    let record = record_at(e, index);
    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
    if index == size.wrapping_sub(1) {
        e.with_stack(0x4c, |e, cutter| {
            e.call(CUTTER_NEW, &args![cutter]);
            if e.mem.u32(record.addr() + 8) == 1 {
                e.call(CUTTER_UNDO, &args![cutter, this, record, context]);
            }
            e.call(CUTTER_RELEASE, &args![cutter, this, record]);
            typed_call!(
                FAMILY,
                0x0069_9590,
                super::mesh_util::undo_remove(e, this.cast(), index)
            );
            e.call(CUTTER_DROP, &args![cutter]);
        });
    } else if typed_call!(
        FAMILY,
        0x0069_9690,
        obstacle_record_max_type(e, this, record)
    ) == 0
    {
        e.with_stack(0x4c, |e, cutter| {
            e.call(CUTTER_NEW, &args![cutter]);
            if e.mem.u32(record.addr() + 8) == 1 {
                e.call(CUTTER_UNDO, &args![cutter, this, record, context]);
            }
            e.call(CUTTER_DROP, &args![cutter]);
        });
    } else {
        e.with_stack(400, |e, captured| {
            e.call(
                VECTOR_CTOR_ITERATOR,
                &args![captured, 4u32, 100u32, 0x0066_94e0u32, 0x0045_cec0u32],
            );
            let mut captured_count = 0;
            e.with_stack(0x4c, |e, cutter| {
                e.call(CUTTER_NEW, &args![cutter]);
                // 00699170: the size is read again here.
                let mut cursor = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
                    .wrapping_sub(1);
                while cursor != index.wrapping_sub(1) {
                    // 006991b4..006991e8, 0069921e, 00699262: the record is fetched
                    // anew (`00877a30`, `00559450`) for each use.
                    let state = record_at(e, cursor);
                    if e.mem.u32(state.addr() + 8) == 1 {
                        let undo = record_at(e, cursor);
                        e.call(CUTTER_UNDO, &args![cutter, this, undo, context]);
                        if index < cursor {
                            let source = record_at(e, cursor).byte_add(0x0c);
                            e.call(
                                COPY_WORD,
                                &args![captured.byte_add(captured_count * 4), source],
                            );
                            captured_count += 1;
                        }
                    }
                    let undo = record_at(e, cursor);
                    e.call(CUTTER_RELEASE, &args![cutter, this, undo]);
                    typed_call!(
                        FAMILY,
                        0x0069_9590,
                        super::mesh_util::undo_remove(e, this.cast(), cursor)
                    );
                    cursor = cursor.wrapping_sub(1);
                }
                while cursor != u32::MAX {
                    // 006992c5, 006992ea: fetched again for the erase.
                    let state = record_at(e, cursor);
                    if e.mem.u32(state.addr() + 8) != 3 {
                        break;
                    }
                    let undo = record_at(e, cursor);
                    e.call(CUTTER_RELEASE, &args![cutter, this, undo]);
                    typed_call!(
                        FAMILY,
                        0x0069_9590,
                        super::mesh_util::undo_remove(e, this.cast(), cursor)
                    );
                    cursor = cursor.wrapping_sub(1);
                }
                for item in 0..captured_count {
                    e.call(
                        CUTTER_REDO,
                        &args![cutter, this, captured.byte_add(item * 4), context],
                    );
                }
                e.call(CUTTER_DROP, &args![cutter]);
            });
            e.call(
                VECTOR_DTOR_ITERATOR,
                &args![captured, 4u32, 100u32, 0x0045_cec0u32],
            );
        });
    }
    1
}

// Typed from 00699690
/// Returns the greatest triangle type referenced by the obstacle record's 16-bit triangle index
/// array at +0x20 (2-byte elements, `005eeda0`) and its saved-triangle array at +0x30 (12-byte
/// elements, `006a1440`, the index the first half-word); each array's count is read before every
/// element (`thiscall(mesh, obstacle)`).
pub fn obstacle_record_max_type(e: &mut Engine, this: Ptr<NavMesh>, obstacle: Ptr) -> u32 {
    let mut largest = 0;
    // 006996cc: the +0x20 array's element is `005eeda0`; 00699725: the +0x30 array's is `006a1440`.
    for (offset, saved) in [(0x20u32, false), (0x30u32, true)] {
        let array = obstacle.byte_add(offset);
        let mut index = 0u32;
        // 006996b8/00699711: the count (`0044ddc0`) before each element.
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            let element = if saved {
                typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, array.cast(), index)
                )
            } else {
                e.call(WORD_ELEMENT, &args![array, index]).u32()
            };
            let triangle_index = e.mem.u16(element);
            let triangle = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, triangle_index)
            );
            #[allow(clippy::cast_possible_truncation)]
            let triangle_type = typed_call!(
                FAMILY,
                0x0069_9790,
                super::mesh_util::triangle_type(e, triangle.cast())
            ) as u16;
            largest = typed_call!(
                FAMILY,
                0x0069_9760,
                super::mesh_util::max_word(e, largest, triangle_type)
            );
            index += 1;
        }
    }
    largest
}

// Typed from 006997e0
/// Collects the triangles intersecting the narrowed obstacle bounds, then marks them as closed-door
/// triangles (flag `0x1000`) and appends a record for this door to the mesh's array at `+0x68`.
/// Existing records for the same door are preserved (`thiscall(mesh, door, bounds)`). The bounds'
/// extent (the corner at +0x4c minus the one at +0x40) is narrowed on its largest absolute axis by
/// the exe's double at `0106b168`; always returns true.
pub fn collect_closed_door_triangles(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    door: Ptr,
    bounds: Ptr,
) -> bool {
    e.with_stack(52, |e, scratch| {
        let extent = scratch;
        let adjustment = scratch.byte_add(12);
        let triangles = scratch.byte_add(24);
        let reference = scratch.byte_add(40);
        let record = scratch.byte_add(44);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                bounds.byte_add(0x4c).cast(),
                extent.cast(),
                bounds.byte_add(0x40).cast()
            )
        );
        for axis in 0..3 {
            let initial = e.mem.u32(RANDOM_POINT_BASE + axis * 4);
            e.mem.set_u32(adjustment.addr() + axis * 4, initial);
        }
        let absolute = |e: &mut Engine, axis: u32| {
            let value = e.mem.f32(extent.addr() + axis * 4);
            f64::from(typed_call!(
                FAMILY,
                0x0040_8840,
                super::point::abs(e, value)
            ))
        };
        let x = absolute(e, 0);
        let y = absolute(e, 1);
        // TEST AH,0x41 takes the alternate branch for <= and unordered.
        let candidate = if y > x { 0 } else { 1 };
        let smaller = absolute(e, candidate);
        let z = absolute(e, 2);
        let axis = if z > smaller { candidate } else { 2 };
        let value = -absolute(e, axis) * double_global(e, SCALE_DOUBLE);
        e.mem.set_f32(adjustment.addr() + axis * 4, to_float(value));
        typed_call!(
            FAMILY,
            0x0069_17d0,
            super::search::index_array_new(e, triangles.cast())
        );
        e.call(BOUNDS_REFERENCE, &args![reference, bounds]);
        typed_call!(
            FAMILY,
            0x0069_87d0,
            super::navmesh_util_edges::fn_006987d0(e, this, reference, adjustment, triangles)
        );
        e.call(REFERENCE_DROP, &args![reference]);
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, triangles)) {
            let element = e.call(WORD_ELEMENT, &args![triangles, index]).u32();
            let triangle_index = e.mem.u16(element);
            let existing = typed_call!(
                FAMILY,
                0x0069_9af0,
                nav_mesh_get_closed_door_info_for_triangle(e, this, triangle_index)
            );
            if existing.is_null() || e.mem.u32(existing.addr()) != door.addr() {
                let element = e.call(WORD_ELEMENT, &args![triangles, index]).u32();
                let triangle_index = e.mem.u16(element);
                let triangle = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    super::navmesh::triangle(e, this, triangle_index)
                )
                .addr();
                e.call(SET_TRIANGLE_FLAGS, &args![triangle, 0x1000u32]);
                typed_call!(
                    FAMILY,
                    0x0069_2870,
                    super::navmesh::portal_new(e, record.cast())
                );
                e.mem.set_u32(record.addr(), door.addr());
                let element = e.call(WORD_ELEMENT, &args![triangles, index]).u32();
                let triangle_index = e.mem.u16(element);
                e.mem.set_u16(record.addr() + 4, triangle_index);
                e.call(
                    CLOSED_DOOR_APPEND,
                    &args![this.byte_add(CLOSED_DOOR_ARRAY), record],
                );
            }
            index = index.wrapping_add(1);
        }
        typed_call!(
            FAMILY,
            0x0069_1800,
            super::search::index_array_drop(e, triangles.cast())
        );
    });
    true
}

// Typed from 00699af0
/// Returns the first closed-door edge record at `NavMesh + 0x68` whose triangle index (+4) matches
/// `triangle`, or null if no entry matches (`thiscall(mesh, triangle)`). The array's size is read
/// for every test of the loop.
pub fn nav_mesh_get_closed_door_info_for_triangle(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
) -> Ptr {
    let records = this.byte_add(CLOSED_DOOR_ARRAY);
    let mut index = 0u32;
    // 00699b11: the size is read for every test of the loop.
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, records)) {
        let record = typed_call!(
            FAMILY,
            0x0069_50d0,
            super::search::entry_8(e, records.cast(), index)
        );
        if e.mem.u16(record + 4) == triangle {
            // 00699b40: the match is fetched again; that call's result is returned.
            return Ptr::new(typed_call!(
                FAMILY,
                0x0069_50d0,
                super::search::entry_8(e, records.cast(), index)
            ));
        }
        index = index.wrapping_add(1);
    }
    Ptr::NULL
}

// Typed from 00699a30
/// Removes the records at `NavMesh + 0x68` whose first word matches `form_id`
/// (`thiscall(mesh, form_id)`). Before each removal, the record's triangle flag at bit `0x1000`
/// is cleared when its triangle index remains within the mesh's triangle count. Always returns
/// true.
#[allow(clippy::cast_possible_truncation)]
pub fn remove_closed_door_records(e: &mut Engine, this: Ptr<NavMesh>, form_id: u32) -> bool {
    let records = this.byte_add(CLOSED_DOOR_ARRAY);
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, records)) {
        let record = typed_call!(
            FAMILY,
            0x0069_50d0,
            super::search::entry_8(e, records.cast(), index)
        );
        if e.mem.u32(record) == form_id {
            let triangle = e.mem.u16(record + 4) as u32;
            if triangle < typed_call!(FAMILY, 0x0055_8200, super::navmesh::triangle_count(e, this))
            {
                let triangle = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    super::navmesh::triangle(e, this, triangle as u16)
                );
                e.call(CLEAR_TRIANGLE_FLAGS, &args![triangle, 0x1000u32]);
            }
            e.call(REMOVE_RECORD, &args![records, index, 1u32]);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 0069a830
/// Adds the unique neighbouring edges around a triangle, plus its stored extra-edge entry (the
/// preferred-vertex array at `+0x98`) when present, to the supplied edge list, returning the number
/// added (`thiscall(mesh, triangle, edge_list)`). The edge map at `+0x88` is repaired
/// (`00699b60`) first when it is at end.
pub fn add_triangle_unique_edges(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    edge_list: Ptr,
) -> u32 {
    let edge_map = this.byte_add(EDGE_MAP);
    if e.call(MAP_AT_END, &args![edge_map]).bool() {
        e.call(TOPOLOGY_REPAIR, &args![this]);
    }
    e.call(CLEAR_EDGE_LIST, &args![edge_list, 0u32]);
    let triangle_data = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, this, triangle)
    );
    let mut added = 0;
    for edge_index in 0..3u32 {
        let edge = typed_call!(
            FAMILY,
            0x0055_82d0,
            super::navmesh::vertex(e, triangle_data, edge_index)
        );
        let exists = e.with_stack(8, |e, edge_storage| {
            e.mem.set_u16(edge_storage.addr(), edge);
            e.call(MAP_INSERT, &args![edge_map, edge, edge_storage.byte_add(4)])
                .bool()
        });
        if exists {
            e.with_stack(2, |e, edge_storage| {
                e.mem.set_u16(edge_storage.addr(), edge);
                typed_call!(
                    FAMILY,
                    0x0069_1820,
                    super::search::push_index(e, edge_list.cast(), edge_storage)
                );
            });
            added += 1;
        }
    }
    let extras = this.byte_add(PREFERRED_VERTEX_ARRAY);
    if u32::from(triangle) < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, extras)) {
        let extra = e.call(WORD_ELEMENT, &args![extras, triangle]).ptr::<()>();
        if e.mem.u16(extra.addr()) != u16::MAX {
            typed_call!(
                FAMILY,
                0x0069_1820,
                super::search::push_index(e, edge_list.cast(), extra)
            );
            added += 1;
        }
    }
    added
}

// Typed from 0069a940
/// Adds the triangle's neighbouring edges that are already in the map at `NavMesh + 0xe4` to the
/// supplied edge list, returning the number added (`thiscall(mesh, triangle, edge_list)`).
pub fn add_triangle_map_edges(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    edge_list: Ptr,
) -> u32 {
    e.call(CLEAR_EDGE_LIST, &args![edge_list, 0u32]);
    let triangle_data = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, this, triangle)
    );
    let mut added = 0;
    for edge_index in 0..3u32 {
        let edge = typed_call!(
            FAMILY,
            0x0055_82d0,
            super::navmesh::vertex(e, triangle_data, edge_index)
        );
        let found = e.with_stack(2, |e, edge_storage| {
            e.mem.set_u16(edge_storage.addr(), edge);
            e.call(
                MAP_FIND,
                &args![
                    this.byte_add(NEIGHBOUR_EDGE_MAP),
                    edge_storage,
                    0u32,
                    WORD_COMPARATOR
                ],
            )
            .u32()
        });
        if found != u32::MAX {
            e.with_stack(2, |e, edge_storage| {
                e.mem.set_u16(edge_storage.addr(), edge);
                typed_call!(
                    FAMILY,
                    0x0069_1820,
                    super::search::push_index(e, edge_list.cast(), edge_storage)
                );
            });
            added += 1;
        }
    }
    added
}

// Typed from 0069a9d0
/// Ensures the obstacle map at `this + 0x88` is not at end (running the topology repair `00699b60`
/// on `this` when it is), then forwards the key and value to the map's insertion helper `0069b0a0`
/// and answers the helper's value (`thiscall(this, key, value)`).
pub fn obstacle_map_insert(e: &mut Engine, this: Ptr, key: u16, value: Ptr) -> bool {
    let map = this.byte_add(EDGE_MAP);
    if e.call(MAP_AT_END, &args![map]).bool() {
        // 0069a9ef: `00699b60` is a thiscall on `this` (ECX loaded at 0069a9ec).
        e.call(TOPOLOGY_REPAIR, &args![this]);
    }
    e.call(MAP_INSERT, &args![map, key, value]).bool()
}

// Typed from 0069a7a0
/// Runs the object destructor (`0069a7d0`, the embedded lists at `+0x18` and `+8`) and deletes
/// `this` (`00401030`) when bit zero of `flags` is set (`thiscall(this, flags)`); returns `this`.
pub fn destruct_and_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0069_a7d0,
        super::mesh_util::drop_embedded_lists(e, this)
    );
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![this]);
    }
    this
}

// Typed from 0069aa20
/// Repairs the neighbouring mesh's portal record when it has one candidate edge or when reversed
/// endpoints identify a unique match (`thiscall(mesh)`): for every triangle with an edge leading
/// to another mesh, the other mesh's edge info's triangle is scanned for its outgoing edges; when
/// exactly one candidate remains (or the endpoints at the exe's double limit `0106b178` match
/// reversed), the info that `006976a0` returns on the other mesh is reset to this mesh's info,
/// this triangle and state 3. Always returns true.
#[allow(clippy::cast_possible_truncation)]
pub fn repair_neighbour_portal_record(e: &mut Engine, this: Ptr<NavMesh>) -> bool {
    let mut triangle_index = 0u32;
    while triangle_index < typed_call!(FAMILY, 0x0055_8200, super::navmesh::triangle_count(e, this))
    {
        let triangle = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, triangle_index as u16)
        );
        if !triangle.is_null()
            && typed_call!(
                FAMILY,
                0x0069_0e10,
                super::triangle::has_edge_info(e, triangle)
            )
        {
            for edge in 0..3i32 {
                if !typed_call!(
                    FAMILY,
                    0x0068_f1d0,
                    super::navmesh::edge_flag(e, triangle, edge as u32)
                ) {
                    continue;
                }
                let extra_index =
                    typed_call!(FAMILY, 0x0068_f2c0, super::navmesh::link(e, triangle, edge));
                let extra = typed_call!(
                    FAMILY,
                    0x0069_3d30,
                    super::navmesh::edge_info_at(e, this, extra_index)
                );
                e.with_stack(76, |e, scratch| {
                    let reference = scratch;
                    let start = scratch.byte_add(4);
                    let end = scratch.byte_add(16);
                    let other_start = scratch.byte_add(28);
                    let other_end = scratch.byte_add(40);
                    let difference = scratch.byte_add(52);
                    let second_difference = scratch.byte_add(64);
                    e.call(POINTER_NEW, &args![reference]);
                    let holder = Ptr::<NavMeshInfo>::new(e.mem.u32(extra + 4));
                    if typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        super::navmesh::resolve(e, holder, reference)
                    ) {
                        let other_index = e.mem.u16(extra + 8);
                        let other_mesh = Ptr::<NavMesh>::new(typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, reference)
                        ));
                        let other_triangle = typed_call!(
                            FAMILY,
                            0x0055_82f0,
                            super::navmesh::triangle(e, other_mesh, other_index)
                        );
                        if !other_triangle.is_null() {
                            let mut candidates = 0;
                            let mut chosen = -1i32;
                            for candidate in 0..3i32 {
                                if typed_call!(
                                    FAMILY,
                                    0x0068_f1d0,
                                    super::navmesh::edge_flag(e, other_triangle, candidate as u32)
                                ) {
                                    candidates += 1;
                                    chosen = candidate;
                                }
                            }
                            if candidates != 0 {
                                typed_call!(
                                    FAMILY,
                                    0x0068_f0c0,
                                    super::navmesh::edge_points(
                                        e,
                                        this,
                                        triangle_index as u16,
                                        edge,
                                        start.cast(),
                                        end.cast()
                                    )
                                );
                                for candidate in 0..3i32 {
                                    let other_index = e.mem.u16(extra + 8);
                                    let other_mesh = Ptr::<NavMesh>::new(typed_call!(
                                        leaf::FAMILY,
                                        0x0055_9450,
                                        leaf::word_at_0(e, reference)
                                    ));
                                    typed_call!(
                                        FAMILY,
                                        0x0068_f0c0,
                                        super::navmesh::edge_points(
                                            e,
                                            other_mesh,
                                            other_index,
                                            candidate,
                                            other_start.cast(),
                                            other_end.cast()
                                        )
                                    );
                                    let delta = typed_call!(
                                        FAMILY,
                                        0x0043_9ef0,
                                        super::point::subtract(
                                            e,
                                            start.cast(),
                                            difference.cast(),
                                            other_end.cast()
                                        )
                                    )
                                    .addr();
                                    let distance = f64::from(typed_call!(
                                        FAMILY,
                                        0x004a_7290,
                                        super::point::length_squared(
                                            e,
                                            Ptr::<NiPoint3>::new(delta)
                                        )
                                    ));
                                    if distance < double_global(e, DISTANCE_LIMIT) {
                                        let delta = typed_call!(
                                            FAMILY,
                                            0x0043_9ef0,
                                            super::point::subtract(
                                                e,
                                                end.cast(),
                                                second_difference.cast(),
                                                other_start.cast()
                                            )
                                        )
                                        .addr();
                                        let distance = f64::from(typed_call!(
                                            FAMILY,
                                            0x004a_7290,
                                            super::point::length_squared(
                                                e,
                                                Ptr::<NiPoint3>::new(delta)
                                            )
                                        ));
                                        if distance < double_global(e, DISTANCE_LIMIT) {
                                            chosen = candidate;
                                            candidates = 1;
                                            break;
                                        }
                                    }
                                }
                            }
                            if candidates == 1 {
                                let other_index = e.mem.u16(extra + 8);
                                let other_mesh = Ptr::<NavMesh>::new(typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, reference)
                                ));
                                let target = typed_call!(
                                    FAMILY,
                                    0x0069_76a0,
                                    super::navmesh_util_query::fn_006976a0(
                                        e,
                                        other_mesh,
                                        other_index,
                                        chosen
                                    )
                                );
                                let mesh_info =
                                    typed_call!(FAMILY, 0x0068_efb0, super::navmesh::info(e, this));
                                e.mem.set_u32(target.addr() + 4, mesh_info);
                                e.mem.set_u16(target.addr() + 8, triangle_index as u16);
                                e.mem.set_u32(target.addr(), 3);
                            }
                        }
                    }
                    e.call(POINTER_DROP, &args![reference]);
                });
            }
        }
        triangle_index = triangle_index.wrapping_add(1);
    }
    true
}
