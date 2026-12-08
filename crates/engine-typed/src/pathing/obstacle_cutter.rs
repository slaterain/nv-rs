//! The obstacle cutter of `run_006bc8e0`: its preparation (`006bc8e0`, storing the mesh and undo
//! data and reserving the mesh's vertex and triangle arrays) and adding an obstacle's footprint to
//! it (`006bd040`: the four corners turned by the obstacle's matrix and moved by its translation,
//! each made a cutter vertex, each side a kind-1 edge, the long edges given the height index and
//! the obstacle).

use super::layout::NavMesh;
use super::FAMILY;
use crate::culling::layout::{NiMatrix3, NiPoint3};
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// Callees.
/// `006bebd0(this)`: resets the cutter's operation.
const RESET_OPERATION: u32 = 0x006b_ebd0;
/// `00694890(array, count, 1)`: reserves the mesh's vertex array (at +0x28).
const RESERVE_VERTICES: u32 = 0x0069_4890;
/// `006949d0(array, count, 1)`: reserves the mesh's triangle array (at +0x38).
const RESERVE_TRIANGLES: u32 = 0x0069_49d0;
/// `00697b70(navmesh, point, limit, height_delta, z_out)`: the z the navmesh gives the point.
const MESH_HEIGHT: u32 = 0x0069_7b70;
/// `006240d0(record)`: constructs the vertex record.
const RECORD_CONSTRUCT: u32 = 0x0062_40d0;
/// `006bf3c0(this, vertex_index, 1, 0, 0)`: makes a cutter vertex from its scrap heap.
const CUTTER_VERTEX: u32 = 0x006b_f3c0;
/// `007cb2e0(array, &value)`: appends a dword to the cutter's arrays (+0x1c vertices, +0x30 edges).
const ARRAY_ADD_DWORD: u32 = 0x007c_b2e0;
/// `006bf4d0(this, from, to, 1)`: makes a kind-1 cutter edge.
const CUTTER_EDGE: u32 = 0x006b_f4d0;
/// `006e5cc0(out, item + 8)`: `NiPointer::operator=`.
const NIPOINTER_ASSIGN: u32 = 0x006e_5cc0;
/// `006815c0`: the `NiPoint3` default constructor (answers `this`).
const POINT3_DEFAULT_CONSTRUCTOR: u32 = 0x0068_15c0;

/// Data the code reads from the exe: the height limit's `float` at `0101e704`, the `double` 64.0
/// at `010240c0`.
const HEIGHT_LIMIT: u32 = 0x0101_e704;
const SIXTY_FOUR: u32 = 0x0102_40c0;

/// Copies a point's three words (`MOV`, never through the x87 stack).
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// The obstacle pointer the cutter holds at +4, dereferenced (`00559450`).
fn obstacle(e: &mut Engine, obstacle_pointer: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, obstacle_pointer)
    )
}

// Typed from 006bc8e0
/// Prepares the cutter (`thiscall(this, mesh, undo) -> true`): the mesh at +0 and the undo record
/// at +8 stored, the operation reset (`006bebd0`), then the mesh's vertex (+0x28) and triangle
/// (+0x38) arrays reserved from the undo record's counts at +0x10 and +0x18.
pub fn cutter_prepare(e: &mut Engine, this: Ptr, mesh: Ptr, undo: Ptr) -> bool {
    e.mem.set_u32(this.addr(), mesh.addr());
    e.mem.set_u32(this.addr() + 8, undo.addr());
    e.call(RESET_OPERATION, &args![this]);
    let undo = e.mem.u32(this.addr() + 8);
    let mesh = e.mem.u32(this.addr());
    let vertices = e.mem.u32(undo + 0x10);
    e.call(
        RESERVE_VERTICES,
        &args![Ptr::<()>::new(mesh + 0x28), vertices, 1u32],
    );
    let undo = e.mem.u32(this.addr() + 8);
    let mesh = e.mem.u32(this.addr());
    let triangles = e.mem.u32(undo + 0x18);
    e.call(
        RESERVE_TRIANGLES,
        &args![Ptr::<()>::new(mesh + 0x38), triangles, 1u32],
    );
    true
}

// Typed from 006bd040
/// Adds the obstacle's footprint to the cutter (`thiscall(this)`): the four corners (x and y from
/// the obstacle's +0x40/+0x44 and +0x4c/+0x50, z its +0x48, each built by `00416870` in a temporary
/// and copied) are turned by the obstacle's +0x1c matrix (`004b4500`) and moved by its +0x10
/// translation (`00439e90`); `00697b70` on the navmesh may replace each z. Each corner becomes a
/// vertex (`00690fe0` on a `006240d0` copy of it, then `006bf3c0` on the cutter with 1, 0, 0,
/// appended to +0x1c) and each side a kind-1 edge (`006bf4d0` on the cutter, appended to +0x30). An
/// edge whose squared 2D length (`00595c80` of its second end's position minus its first's,
/// `00439ef0`) is above 64.0 gets the height index (`006ad3b0` of the obstacle's +0x6c minus
/// +0x60) at +0x16, 1 at +0x18 and +0x19, and the obstacle (`006e5cc0`) at +0x1c.
pub fn cutter_add_obstacle(e: &mut Engine, this: Ptr) {
    let obstacle_pointer = this.byte_add(4);
    // The frame's 0x108 bytes of locals, each at its `EBP` offset.
    e.with_stack(0x108, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x108 - offset;
        let corners = local(0x40);
        let vertices = local(0x10);
        let projected = local(0x78);
        let z_out = local(0x90);
        let record = local(0xa0);
        let edge_slot = local(0xac);
        let rotated = local(0xec);
        let moved = local(0xf8);
        let difference = local(0x104);
        // `_vector_constructor_iterator_` over the corners (0xc, 4, `006815c0`).
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, corners, 0xc, 4, POINT3_DEFAULT_CONSTRUCTOR)
        );
        // z (+0x48), y, x pushed (`FLD`/`FSTP` float), each corner built in its temporary
        // (EBP-0xbc, -0xc8, -0xd4, -0xe0) and copied into the array.
        for (index, (temporary, x_offset, y_offset)) in [
            (0xbcu32, 0x40u32, 0x44u32),
            (0xc8, 0x40, 0x50),
            (0xd4, 0x4c, 0x50),
            (0xe0, 0x4c, 0x44),
        ]
        .into_iter()
        .enumerate()
        {
            let index = u32::try_from(index).unwrap_or(u32::MAX);
            let o = obstacle(e, obstacle_pointer);
            let z = x87_quiet_bits(e.mem.u32(o + 0x48));
            let o = obstacle(e, obstacle_pointer);
            let y = x87_quiet_bits(e.mem.u32(o + y_offset));
            let o = obstacle(e, obstacle_pointer);
            let x = x87_quiet_bits(e.mem.u32(o + x_offset));
            let built = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local(temporary), x, y, z)
            );
            copy_point(e, built, corners + index * 12);
        }

        // `FLD [ESI+0x6c]; FSUB [EAX+0x60]; FSTP` (ESI the first getter's object, EAX the second's).
        let first_obstacle = obstacle(e, obstacle_pointer);
        let second_obstacle = obstacle(e, obstacle_pointer);
        let height_delta = x87_store32(x87_sub(
            x87_load32(e.mem.u32(first_obstacle + 0x6c)),
            x87_m32(e.mem.u32(second_obstacle + 0x60)),
        ));
        let height_index = typed_call!(
            FAMILY,
            0x006a_d3b0,
            super::navsearch::quantize_scaled(
                e,
                f32::from_bits(x87_quiet_bits(height_delta)),
                true,
                false
            )
        );
        let height_index = crate::geometry::low_half(height_index);

        // `_vector_constructor_iterator_` over the projected corners.
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, projected, 0xc, 4, POINT3_DEFAULT_CONSTRUCTOR)
        );
        for index in 0..4u32 {
            let corner = corners + index * 12;
            let point = projected + index * 12;
            // The first getter's +0x10 (the translation) is pushed before the second getter's +0x1c
            // (the matrix); `004b4500` into EBP-0xec, `00439e90` into EBP-0xf8, copied into the
            // projected corner.
            let translation = obstacle(e, obstacle_pointer) + 0x10;
            let matrix = obstacle(e, obstacle_pointer) + 0x1c;
            let turned = typed_call!(
                dispatch::FAMILY,
                0x004b_4500,
                dispatch::math::rotate(
                    e,
                    Ptr::<()>::new(matrix).cast::<NiMatrix3>(),
                    Ptr::<()>::new(rotated).cast::<NiPoint3>(),
                    Ptr::<()>::new(corner).cast::<NiPoint3>()
                )
            )
            .addr();
            let sum = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::<()>::new(turned).cast::<NiPoint3>(),
                    Ptr::<()>::new(moved).cast::<NiPoint3>(),
                    Ptr::<()>::new(translation).cast::<NiPoint3>()
                )
            )
            .addr();
            copy_point(e, sum, point);
            // The z into EBP-0x90, `00697b70` on the navmesh with the corner, the float at
            // 0101e704, the height difference and that z (each float `FLD`/`FSTP`); a true answer
            // stores the z back.
            e.mem.set_u32(z_out, x87_quiet_bits(e.mem.u32(point + 8)));
            let limit = x87_quiet_bits(e.global::<u32>(HEIGHT_LIMIT));
            let navmesh = e.mem.u32(this.addr());
            if e.call(
                MESH_HEIGHT,
                &args![
                    navmesh,
                    Ptr::<()>::new(point),
                    limit,
                    x87_quiet_bits(height_delta),
                    Ptr::<()>::new(z_out)
                ],
            )
            .bool()
            {
                e.mem.set_u32(point + 8, x87_quiet_bits(e.mem.u32(z_out)));
            }
        }

        for index in 0..4u32 {
            // `00690fe0` on a `006240d0` record (EBP-0xa0) holding a copy of the corner.
            e.call(RECORD_CONSTRUCT, &args![Ptr::<()>::new(record)]);
            copy_point(e, projected + index * 12, record);
            let navmesh = e.mem.u32(this.addr());
            let vertex_index = u32::from(crate::geometry::low_half(typed_call!(
                FAMILY,
                0x0069_0fe0,
                super::triangle::add_vertex(
                    e,
                    Ptr::<()>::new(navmesh).cast::<NavMesh>(),
                    Ptr::<()>::new(record)
                )
            )));
            // `MOV ECX,[EBP-0x108]`: the cutter (not the navmesh) makes the vertex, from its scrap
            // heap at +0xc.
            let vertex = e
                .call(CUTTER_VERTEX, &args![this, vertex_index, 1u32, 0u32, 0u32])
                .u32();
            let slot = vertices + index * 4;
            e.mem.set_u32(slot, vertex);
            e.call(
                ARRAY_ADD_DWORD,
                &args![this.byte_add(0x1c), Ptr::<()>::new(slot)],
            );
        }

        let mut edges = [0u32; 4];
        for index in 0..4u32 {
            let from = e.mem.u32(vertices + index * 4);
            let to = e.mem.u32(vertices + (index + 1) % 4 * 4);
            // `MOV ECX,[EBP-0x108]`: the cutter makes the edge.
            let edge = e.call(CUTTER_EDGE, &args![this, from, to, 1u32]).u32();
            e.mem.set_u32(edge_slot, edge);
            edges[index as usize] = edge;
            e.call(
                ARRAY_ADD_DWORD,
                &args![this.byte_add(0x30), Ptr::<()>::new(edge_slot)],
            );
        }

        for edge in edges {
            // The first end's position is pushed, then `00439ef0` on the second end's position (the
            // second minus the first) into EBP-0x104.
            let navmesh = e.mem.u32(this.addr());
            let first_index = u32::from(e.mem.u16(e.mem.u32(edge)));
            let first_position = typed_call!(
                FAMILY,
                0x0068_f0a0,
                super::navmesh::vertex_point(
                    e,
                    Ptr::<()>::new(navmesh).cast::<NavMesh>(),
                    crate::geometry::low_half(first_index)
                )
            )
            .addr();
            let navmesh = e.mem.u32(this.addr());
            let second_index = u32::from(e.mem.u16(e.mem.u32(edge + 4)));
            let second_position = typed_call!(
                FAMILY,
                0x0068_f0a0,
                super::navmesh::vertex_point(
                    e,
                    Ptr::<()>::new(navmesh).cast::<NavMesh>(),
                    crate::geometry::low_half(second_index)
                )
            )
            .addr();
            let vector = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<()>::new(second_position).cast::<NiPoint3>(),
                    Ptr::<()>::new(difference).cast::<NiPoint3>(),
                    Ptr::<()>::new(first_position).cast::<NiPoint3>()
                )
            )
            .addr();
            let length = f64::from(typed_call!(
                FAMILY,
                0x0059_5c80,
                super::point::length_xy_squared(e, Ptr::<()>::new(vector).cast::<NiPoint3>())
            ));
            // `FCOMP qword [010240c0]; TEST AH,0x41; JNZ`: only above 64.0 (not equal, not
            // unordered).
            if length > e.global::<f64>(SIXTY_FOUR) {
                e.mem.set_u16(edge + 0x16, height_index);
                e.mem.set_u8(edge + 0x18, 1);
                e.mem.set_u8(edge + 0x19, 1);
                e.call(
                    NIPOINTER_ASSIGN,
                    &args![Ptr::<()>::new(edge + 0x1c), obstacle_pointer],
                );
            }
        }
    });
}

/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@UBoundsTriangleInfo@@$0EAA@@`.
const BOUNDS_TRIANGLE_ARRAY_VTABLE: u32 = 0x0106_c2e8;

/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@UPortalEdgeSwap@@$0EAA@@`.
const PORTAL_EDGE_SWAP_ARRAY_VTABLE: u32 = 0x0106_c2fc;

/// `008454f0` (unnamed in the engine map): the array release.
const ARRAY_RELEASE: u32 = 0x0084_54f0;

/// `BSScrapArray<NavMeshObstacleVertex*>`'s vtable.
const VERTEX_ARRAY_VTABLE: u32 = 0x0106_c310;

/// `BSScrapArray<NavMeshObstacleEdge*>`'s vtable.
const EDGE_ARRAY_VTABLE: u32 = 0x0106_c338;

/// `ObstacleUndoData`'s vtable.
const UNDO_DATA_VTABLE: u32 = 0x0106_c2d4;

/// `MemoryManager::GetThreadScrapHeap` (`00aa42e0`).
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;

/// `00401020` (no arguments): the memory manager.
const MEMORY_MANAGER: u32 = 0x0040_1020;

/// `00aa53f0`: `ScrapHeap::ScrapHeap`.
const SCRAP_HEAP_CTOR: u32 = 0x00aa_53f0;

/// The `BSScrapArray` base constructors of the vertex and edge arrays.
const VERTEX_ARRAY_BASE_CTOR: u32 = 0x006b_ff00;

const EDGE_ARRAY_BASE_CTOR: u32 = 0x006b_ff30;

/// The array sized set-ups (`006b3eb0` scrap, `006b3f40` simple, `006bfe70`).
const SCRAP_ARRAY_INIT: u32 = 0x006b_3eb0;

const SIMPLE_ARRAY_INIT: u32 = 0x006b_3f40;

const PORTAL_ARRAY_INIT: u32 = 0x006b_fe70;

/// `006bf870`/`006bfab0`: the `BSSimpleArray` vertex/edge destructor bodies.
const VERTEX_SIMPLE_ARRAY_DESTRUCT: u32 = 0x006b_f870;

const EDGE_SIMPLE_ARRAY_DESTRUCT: u32 = 0x006b_fab0;

/// `00401030`: `MemoryManager` deallocation (cdecl, the block).
const DEALLOCATE: u32 = 0x0040_1030;

/// `006bc870` (`RET 4`): copies the word at +0, the half-word at +4 and the word at +8.
const COPY_EDGE_HANDLE: u32 = 0x006b_c870;

/// `BSSimpleArray`/`BSScrapArray` element access: `0044ddc0` the count, `00877a30` the address of
/// the element at an index.
const ARRAY_COUNT: u32 = 0x0044_ddc0;

const ARRAY_ELEMENT: u32 = 0x0087_7a30;

/// Appending a word (`007cb2e0`).
const ARRAY_APPEND: u32 = 0x007c_b2e0;

/// `005eeda0` and `006a1440`: the address of the element at an index of the undo data's
/// triangle-index array (+0x20) and saved-triangle array (+0x30).
const TRIANGLE_INDEX_AT: u32 = 0x005e_eda0;

const SAVED_TRIANGLE_AT: u32 = 0x006a_1440;

/// `005582f0` (on the navmesh, one word: a 16-bit index): the triangle.
const NAVMESH_TRIANGLE: u32 = 0x0055_82f0;

/// `0068f0a0` (on the navmesh, one word: a 16-bit index): the vertex position.
const NAVMESH_VERTEX: u32 = 0x0068_f0a0;

/// `00559450`: the pointer an `NiPointer` holds.
const NI_POINTER_GET: u32 = 0x0055_9450;

/// `00401970`: releases a reference-counted object.
const RELEASE: u32 = 0x0040_1970;

/// `006be0c0` (on an edge): whether the edge takes part in the triangle search.
const EDGE_IS_OPEN: u32 = 0x006b_e0c0;

/// `006beea0` (on the cutter, two vertices): whether an edge may join them.
const EDGE_ALLOWED: u32 = 0x006b_eea0;

/// `006bf4d0` (on the cutter: two vertices, a kind): a new edge.
const NEW_EDGE: u32 = 0x006b_f4d0;

/// `006bf3c0` (on the cutter: a 16-bit vertex index, three flags): a new vertex.
const NEW_VERTEX: u32 = 0x006b_f3c0;

/// `006bcfe0` (on an edge: a 16-bit triangle index, a side).
const EDGE_SET_TRIANGLE: u32 = 0x006b_cfe0;

/// The comparison functions the sorted searches pass and the sort's.
const PORTAL_COMPARE: u32 = 0x006b_fb70;

const INDEX_COMPARE: u32 = 0x009a_3830;

const TRIANGLE_COMPARE: u32 = 0x0069_b1b0;

const TRIANGLE_COMPARE_2: u32 = 0x0069_b2a0;

const DESCENDING_COMPARE: u32 = 0x006b_fb30;

/// The count of the array at `array` (`0044ddc0`, the word at +8).
fn array_count(e: &mut Engine, array: u32) -> u32 {
    e.call(ARRAY_COUNT, &args![array]).u32()
}

/// The word stored at index `index` of `array` (an edge or vertex pointer).
fn array_word(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = e.call(ARRAY_ELEMENT, &args![array, index]).u32();
    e.mem.u32(slot)
}

/// Releases the object the `NiPointer` at +0x1c of the edge at `index` holds, when there is one
/// (the pointer is read again for the release, as the code does).
fn release_edge_object(e: &mut Engine, array: u32, index: u32) {
    let edge = array_word(e, array, index);
    if e.call(NI_POINTER_GET, &args![edge + 0x1c]).u32() != 0 {
        let edge = array_word(e, array, index);
        let object = e.call(NI_POINTER_GET, &args![edge + 0x1c]).u32();
        e.call(RELEASE, &args![object]);
    }
}

/// The triangle of the navmesh (`[this]`) whose 16-bit index `index` is.
fn obstacle_triangle(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let navmesh = e.mem.u32(this.addr());
    e.call(NAVMESH_TRIANGLE, &args![navmesh, index & 0xffff])
        .u32()
}

/// The position of the vertex whose 16-bit index is the word at `vertex`.
fn vertex_position(e: &mut Engine, this: Ptr, vertex: u32) -> u32 {
    let index = u32::from(e.mem.u16(vertex));
    let navmesh = e.mem.u32(this.addr());
    e.call(NAVMESH_VERTEX, &args![navmesh, index]).u32()
}

/// The `BSScrapArray` constructors: the base constructor (`base_ctor`, `ECX` only), the
/// instance's vtable, the scrap heap at +0x10 (`heap`, or the thread's scrap heap when it is
/// null), then `006b3eb0` with the two size words.
fn construct_scrap_array(
    e: &mut Engine,
    this: u32,
    base_ctor: u32,
    vtable: u32,
    capacity: u32,
    count: u32,
    heap: u32,
) -> u32 {
    e.call(base_ctor, &args![this]);
    e.mem.set_u32(this, vtable);
    let heap = if heap != 0 {
        heap
    } else {
        let manager = e.call(MEMORY_MANAGER, &args![]).u32();
        e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32()
    };
    e.mem.set_u32(this + 0x10, heap);
    e.call(SCRAP_ARRAY_INIT, &args![this, capacity, count]);
    this
}

// Typed from 006bc300
/// `ObstacleUndoData` scalar deleting destructor: runs the destructor body at `006bc330` and frees
/// 0x70 bytes only when `flags & 1` is set. Returns `this`.
pub fn obstacle_undo_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006b_c330, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x70u32)
        );
    }
    this
}

// Typed from 006bf6c0
/// Destructor of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@UBoundsTriangleInfo@@$0EAA@@`:
/// stores the instance's vtable at `this`, then calls `008454f0(this, 1)`.
pub fn bounds_triangle_info_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BOUNDS_TRIANGLE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006bf710
/// Destructor of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@UPortalEdgeSwap@@$0EAA@@`:
/// stores the instance's vtable at `this`, then calls `008454f0(this, 1)`.
pub fn portal_edge_swap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PORTAL_EDGE_SWAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006bbc30
/// Unnamed in the engine map (`ECX` only, plain `RET`): runs `ScrapHeap::ScrapHeap` (`00aa53f0`)
/// on the object and returns it.
pub fn scrap_heap_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SCRAP_HEAP_CTOR, &args![this]);
    this
}

// Typed from 006bf7d0
/// The `BSScrapArray<NavMeshObstacleVertex*>` constructor (`ECX` and three stack words, `RET 0xc`):
/// the base constructor `006bff00`, the vtable `0x0106_c310`, the scrap heap (the third word, or
/// `MemoryManager::GetThreadScrapHeap` when it is 0) at +0x10, then `006b3eb0` with the first two
/// words. Returns the array.
pub fn vertex_scrap_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    count: u32,
    heap: u32,
) -> Ptr {
    construct_scrap_array(
        e,
        this.addr(),
        VERTEX_ARRAY_BASE_CTOR,
        VERTEX_ARRAY_VTABLE,
        capacity,
        count,
        heap,
    );
    this
}

// Typed from 006bfa10
/// The `BSScrapArray<NavMeshObstacleEdge*>` constructor (`ECX` and three stack words, `RET 0xc`):
/// as [`vertex_scrap_array_ctor`] with the base constructor `006bff30` and the vtable `0x0106_c338`.
pub fn edge_scrap_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    count: u32,
    heap: u32,
) -> Ptr {
    construct_scrap_array(
        e,
        this.addr(),
        EDGE_ARRAY_BASE_CTOR,
        EDGE_ARRAY_VTABLE,
        capacity,
        count,
        heap,
    );
    this
}

// Typed from 006bf890
/// The `BSScrapArray<NavMeshObstacleVertex*>` destructor (`ECX` only, plain `RET`): stores the
/// vtable `0x0106_c310`, releases the buffer through `008454f0` with 1, then runs the base
/// destructor `006bf870`.
pub fn vertex_scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VERTEX_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    e.call(VERTEX_SIMPLE_ARRAY_DESTRUCT, &args![this]);
}

// Typed from 006bfad0
/// The `BSScrapArray<NavMeshObstacleEdge*>` destructor (`ECX` only, plain `RET`): stores the
/// vtable `0x0106_c338`, releases the buffer through `008454f0` with 1, then runs the base
/// destructor `006bfab0`.
pub fn edge_scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EDGE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    e.call(EDGE_SIMPLE_ARRAY_DESTRUCT, &args![this]);
}

// Typed from 006bf690
/// The `BSSimpleArray<BoundsTriangleInfo>` constructor (`ECX` and two stack words, `RET 8`):
/// stores the vtable `0x0106_c2e8` and runs `006b3f40` with the two words. Returns the array.
pub fn bounds_triangle_info_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    count: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), BOUNDS_TRIANGLE_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_INIT, &args![this, capacity, count]);
    this
}

// Typed from 006bf6e0
/// The `BSSimpleArray<PortalEdgeSwap>` constructor (`ECX` only, plain `RET`): stores the vtable
/// `0x0106_c2fc` and runs `006bfe70` with 0 and 0. Returns the array.
pub fn portal_edge_swap_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), PORTAL_EDGE_SWAP_ARRAY_VTABLE);
    e.call(PORTAL_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006bbb80
/// `NavMeshObstacleCutter::NavMeshObstacleCutter` (`ECX` only, plain `RET`): `00633c90` on +4
/// with 0, the scrap heap at +0xc ([`scrap_heap_ctor`]), then the vertex array at +0x1c and the
/// edge array at +0x30 (0x100, 0, and the scrap heap's address from `006815c0`). Returns the cutter.
pub fn cutter_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0063_3c90, &args![base + 4, 0u32]);
    e.call(0x006b_bc30, &args![base + 0xc]);
    let heap = e.call(0x0068_15c0, &args![base + 0xc]).u32();
    e.call(0x006b_f7d0, &args![base + 0x1c, 0x100u32, 0u32, heap]);
    let heap = e.call(0x0068_15c0, &args![base + 0xc]).u32();
    e.call(0x006b_fa10, &args![base + 0x30, 0x100u32, 0u32, heap]);
    this
}

// Typed from 006bbc50
/// `NavMeshObstacleCutter::~NavMeshObstacleCutter` (`ECX` only, plain `RET`): for each edge of the
/// array at +0x30 whose word at `00559450` for the edge's +0x1c is not null, releases that object
/// through `00401970`; then the edge array ([`edge_scrap_array_dtor`]), the vertex array
/// ([`vertex_scrap_array_dtor`]), the scrap heap (`00982610` on +0xc) and `0045cec0` on +4 are
/// destroyed.
pub fn cutter_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    while index < array_count(e, base + 0x30) {
        let edge = array_word(e, base + 0x30, index);
        if e.call(NI_POINTER_GET, &args![edge + 0x1c]).u32() != 0 {
            let edge = array_word(e, base + 0x30, index);
            let object = e.call(NI_POINTER_GET, &args![edge + 0x1c]).u32();
            e.call(RELEASE, &args![object]);
        }
        index += 1;
    }
    e.call(0x006b_fad0, &args![base + 0x30]);
    e.call(0x006b_f890, &args![base + 0x1c]);
    e.call(0x0098_2610, &args![base + 0xc]);
    e.call(0x0045_cec0, &args![base + 4]);
}

// Typed from 006bc230
/// The `ObstacleUndoData` constructor (`ECX` only, plain `RET`): the base constructor `004968b0`,
/// the vtable `0x0106_c2d4`, then the members: `00633c90` on +0xc with 0, `0069ada0` on +0x20
/// (0x20, 0), the `BoundsTriangleInfo` array on +0x30 ([`bounds_triangle_info_array_ctor`] with
/// 0x20, 0), `006916f0` on +0x40 with 0x25, the `PortalEdgeSwap` array on +0x50
/// ([`portal_edge_swap_array_ctor`]), `006917d0` on +0x60, and 0 at +8. Returns the object.
pub fn undo_data_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0049_68b0, &args![this]);
    e.mem.set_u32(base, UNDO_DATA_VTABLE);
    e.call(0x0063_3c90, &args![base + 0xc, 0u32]);
    e.call(0x0069_ada0, &args![base + 0x20, 0x20u32, 0u32]);
    e.call(0x006b_f690, &args![base + 0x30, 0x20u32, 0u32]);
    e.call(0x0069_16f0, &args![base + 0x40, 0x25u32]);
    e.call(0x006b_f6e0, &args![base + 0x50]);
    e.call(0x0069_17d0, &args![base + 0x60]);
    e.mem.set_u32(base + 8, 0);
    this
}

// Typed from 006bc330
/// The `ObstacleUndoData` destructor (the scalar deleting destructor `006bc300` runs it; `ECX`
/// only, plain `RET`): the members in reverse order: `00691800` on +0x60, the `PortalEdgeSwap`
/// array on +0x50 ([`portal_edge_swap_array_dtor`]), `006919a0` on +0x40, the `BoundsTriangleInfo`
/// array on +0x30 ([`bounds_triangle_info_array_dtor`]), `00691800` on +0x20, `0045cec0` on +0xc,
/// then the base destructor `00496910`.
pub fn undo_data_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(0x0069_1800, &args![base + 0x60]);
    e.call(0x006b_f710, &args![base + 0x50]);
    e.call(0x0069_19a0, &args![base + 0x40]);
    e.call(0x006b_f6c0, &args![base + 0x30]);
    e.call(0x0069_1800, &args![base + 0x20]);
    e.call(0x0045_cec0, &args![base + 0xc]);
    e.call(0x0049_6910, &args![this]);
}

// Typed from 006bf340
/// Unnamed in the engine map (`ECX` the cutter, unused; one stack word, the edge, `RET 4`):
/// whether the edge is to be dropped. True when either end vertex has its byte +2 clear and its
/// byte +6 set (checked for the first vertex, then the second); otherwise true when both vertices
/// have byte +2 set and the edge's kind (+0x10) is not 1.
pub fn edge_should_drop(e: &mut Engine, _this: Ptr, edge: Ptr) -> bool {
    let first = e.mem.u32(edge.addr());
    if e.mem.u8(first + 2) == 0 && e.mem.u8(first + 6) != 0 {
        return true;
    }
    let second = e.mem.u32(edge.addr() + 4);
    if e.mem.u8(second + 2) == 0 && e.mem.u8(second + 6) != 0 {
        return true;
    }
    let first = e.mem.u32(edge.addr());
    if e.mem.u8(first + 2) == 0 {
        return false;
    }
    let second = e.mem.u32(edge.addr() + 4);
    e.mem.u8(second + 2) != 0 && e.mem.u32(edge.addr() + 0x10) != 1
}

// Typed from 006bf2a0
/// Unnamed in the engine map (`ECX` the cutter, one stack word: a vertex, `RET 4`): gives the
/// navmesh position of the vertex (its 16-bit index through `0068f0a0`) to `006bf2d0` on the
/// cutter and returns that answer (`AL`).
pub fn vertex_inside_cut(e: &mut Engine, this: Ptr, vertex: Ptr) -> bool {
    let position = vertex_position(e, this, vertex.addr());
    e.call(0x006b_f2d0, &args![this, position]).bool()
}

// Typed from 006bec20
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): `006910a0` on the navmesh.
pub fn reset_navmesh(e: &mut Engine, this: Ptr) {
    let navmesh = e.mem.u32(this.addr());
    e.call(0x0069_10a0, &args![navmesh]);
}

// Typed from 006beb80
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): when the undo data (+8) added
/// triangles (count at +0x1c), `006965d0` runs on the navmesh with the first new triangle's
/// 16-bit index (+0x18) and the last one's (first + count - 1, as a word).
pub fn restore_added_triangles(e: &mut Engine, this: Ptr) {
    let undo = e.mem.u32(this.addr() + 8);
    if e.mem.u32(undo + 0x1c) == 0 {
        return;
    }
    let first = e.mem.u32(undo + 0x18);
    let added = e.mem.u32(undo + 0x1c);
    let last = first.wrapping_add(added).wrapping_sub(1);
    let first_half = u32::from(e.mem.u16(undo + 0x18));
    let navmesh = e.mem.u32(this.addr());
    e.call(0x0069_65d0, &args![navmesh, first_half, last]);
}

// Typed from 006be660
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): every vertex of the vertex array
/// (+0x1c) whose byte +2 is set is passed to `00691820` on the navmesh's +0xe4 and on the undo
/// data's +0x60.
pub fn record_flagged_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    while index < array_count(e, base + 0x1c) {
        let vertex = array_word(e, base + 0x1c, index);
        if e.mem.u8(vertex + 2) != 0 {
            let vertex = array_word(e, base + 0x1c, index);
            let navmesh = e.mem.u32(base);
            e.call(0x0069_1820, &args![navmesh + 0xe4, vertex]);
            let vertex = array_word(e, base + 0x1c, index);
            let undo = e.mem.u32(base + 8);
            e.call(0x0069_1820, &args![undo + 0x60, vertex]);
        }
        index += 1;
    }
}

// Typed from 006be6f0
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): for each entry of the undo data's
/// array at +0x60 (`005eeda0`), the sorted search `0069b240` on the navmesh's +0xe4 (the entry, 0,
/// `0069b1b0`); a found index is removed there (`0069add0` with 1).
pub fn remove_recorded_entries(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    loop {
        let undo = e.mem.u32(base + 8);
        if index >= array_count(e, undo + 0x60) {
            break;
        }
        let undo = e.mem.u32(base + 8);
        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x60, index]).u32();
        let navmesh = e.mem.u32(base);
        let found = e
            .call(
                0x0069_b240,
                &args![navmesh + 0xe4, entry, 0u32, TRIANGLE_COMPARE],
            )
            .u32();
        if found != 0xffff_ffff {
            let navmesh = e.mem.u32(base);
            e.call(0x0069_add0, &args![navmesh + 0xe4, found, 1u32]);
        }
        index += 1;
    }
}

// Typed from 006be770
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): the new triangles (from the undo
/// data's first index +0x18, count +0x1c; the index as a word) get `00693bd0` with the cutter's
/// word at +0x44 plus 1; the saved triangles (undo +0x30) get it with their own `00699790` value
/// plus 1.
pub fn set_triangle_levels(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let undo = e.mem.u32(base + 8);
    let mut index = e.mem.u32(undo + 0x18);
    loop {
        let undo = e.mem.u32(base + 8);
        let end = e.mem.u32(undo + 0x18).wrapping_add(e.mem.u32(undo + 0x1c));
        if index >= end {
            break;
        }
        let value = e.mem.u32(base + 0x44).wrapping_add(1);
        let tri = obstacle_triangle(e, this, index);
        e.call(0x0069_3bd0, &args![tri, value]);
        index += 1;
    }
    let mut index = 0u32;
    loop {
        let undo = e.mem.u32(base + 8);
        if index >= array_count(e, undo + 0x30) {
            break;
        }
        let undo = e.mem.u32(base + 8);
        let saved = e.call(SAVED_TRIANGLE_AT, &args![undo + 0x30, index]).u32();
        let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(saved)));
        let value = u32::from(e.call(0x0069_9790, &args![tri]).u16()) + 1;
        e.call(0x0069_3bd0, &args![tri, value]);
        index += 1;
    }
}

// Typed from 006be830
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): for each edge (+0x30) whose triangles
/// at +8 and +0xa are both set (not 0xffff), links them through `006907d0`: the triangle at +8
/// gets (the edge's word +0xc, the triangle at +0xa) and the one at +0xa gets (the edge's word
/// +0xe, the triangle at +8). Every field is read through a fresh element lookup, as the code does.
pub fn link_triangles_across_edges(e: &mut Engine, this: Ptr) {
    let edges = this.addr() + 0x30;
    let half = |e: &mut Engine, index: u32, offset: u32| {
        let edge = array_word(e, edges, index);
        u32::from(e.mem.u16(edge + offset))
    };
    let mut index = 0u32;
    while index < array_count(e, edges) {
        if half(e, index, 8) != 0xffff && half(e, index, 0xa) != 0xffff {
            let other = half(e, index, 0xa);
            let side = half(e, index, 0xc);
            let own = half(e, index, 8);
            let tri = obstacle_triangle(e, this, own);
            e.call(0x0069_07d0, &args![tri, side, other]);
            let other = half(e, index, 8);
            let side = half(e, index, 0xe);
            let own = half(e, index, 0xa);
            let tri = obstacle_triangle(e, this, own);
            e.call(0x0069_07d0, &args![tri, side, other]);
        }
        index += 1;
    }
}

// Typed from 006bc940
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): folds `00699760` (cdecl: the running
/// value, a triangle's `00699790` value as a 16-bit word) over the triangles of the undo data's
/// index array (+0x20) and then its saved triangles (+0x30), starting from 0; returns the result.
pub fn fold_triangle_levels(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let mut value = 0u32;
    for (array_offset, accessor) in [(0x20u32, TRIANGLE_INDEX_AT), (0x30, SAVED_TRIANGLE_AT)] {
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + array_offset) {
                break;
            }
            let undo = e.mem.u32(base + 8);
            let entry = e.call(accessor, &args![undo + array_offset, index]).u32();
            let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
            let level = u32::from(e.call(0x0069_9790, &args![tri]).u16());
            value = e.call(0x0069_9760, &args![value, level]).u32();
            index += 1;
        }
    }
    value
}

// Typed from 006bde50
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): for each vertex (+0x1c) whose byte
/// +2 is set, and each vertex whose byte +6 is clear and byte +3 or +4 set, an edge between them
/// is added (`006bf4d0` with kind 0, appended to +0x30) when `006beea0` allows it.
pub fn join_flagged_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vertices = base + 0x1c;
    let mut first = 0u32;
    while first < array_count(e, vertices) {
        let from = array_word(e, vertices, first);
        if e.mem.u8(from + 2) != 0 {
            let mut second = 0u32;
            while second < array_count(e, vertices) {
                let to = array_word(e, vertices, second);
                if e.mem.u8(to + 6) == 0
                    && (e.mem.u8(to + 3) != 0 || e.mem.u8(to + 4) != 0)
                    && e.call(EDGE_ALLOWED, &args![this, from, to]).bool()
                {
                    let edge = e.call(NEW_EDGE, &args![this, from, to, 0u32]).u32();
                    e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), edge);
                        e.call(ARRAY_APPEND, &args![base + 0x30, slot]);
                    });
                }
                second += 1;
            }
        }
        first += 1;
    }
}

/// Whether the edge at `index` is of kind 1 (+0x10) and one of its vertices (the first, then the
/// second) has neither byte +5 nor byte +4 set; every read goes through a fresh element lookup,
/// as the code does.
fn kind_one_with_lone_vertex(e: &mut Engine, edges: u32, index: u32) -> bool {
    let edge = array_word(e, edges, index);
    if e.mem.u32(edge + 0x10) != 1 {
        return false;
    }
    for offset in [0u32, 4] {
        let edge = array_word(e, edges, index);
        let vertex = e.mem.u32(edge + offset);
        if e.mem.u8(vertex + 5) != 0 {
            continue;
        }
        let edge = array_word(e, edges, index);
        let vertex = e.mem.u32(edge + offset);
        if e.mem.u8(vertex + 4) == 0 {
            return true;
        }
    }
    false
}

// Typed from 006bdcb0
/// `NavMeshObstacleCutter::RemoveInvalidEdges` (`ECX` the cutter, plain `RET`): removes (releasing
/// the edge's object at +0x1c first, then `009a4320` with the index and 1, the index stepping
/// back) every edge that [`edge_should_drop`] drops, and every edge of kind 1 one of whose
/// vertices has neither byte +5 nor byte +4 set.
pub fn remove_invalid_edges(e: &mut Engine, this: Ptr) {
    let edges = this.addr() + 0x30;
    let mut index = 0u32;
    while index < array_count(e, edges) {
        let edge = array_word(e, edges, index);
        let remove = e.call(0x006b_f340, &args![this, edge]).bool()
            || kind_one_with_lone_vertex(e, edges, index);
        if remove {
            release_edge_object(e, edges, index);
            e.call(0x009a_4320, &args![edges, index, 1u32]);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

/// The two edges' ends when they share one: `(shared, first's other, second's other)`, or `None`.
/// The cases are tried in the code's order (first/first, first/second, second/first, second/second).
fn shared_end(e: &mut Engine, first: u32, second: u32) -> Option<(u32, u32, u32)> {
    let (a0, a1) = (e.mem.u32(first), e.mem.u32(first + 4));
    let (b0, b1) = (e.mem.u32(second), e.mem.u32(second + 4));
    if a0 == b0 {
        Some((a0, a1, b1))
    } else if a0 == b1 {
        Some((a0, a1, b0))
    } else if a1 == b0 {
        Some((a1, a0, b1))
    } else if a1 == b1 {
        Some((a1, a0, b0))
    } else {
        None
    }
}

// Typed from 006bdf50
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): for each pair of open edges
/// (`006be0c0`; the second after the first in the array) that share an end, the edge closing the
/// triangle (between the two other ends) is added (`006bf4d0` with kind 0, appended to +0x30)
/// when `006beea0` allows it.
pub fn close_triangles_between_open_edges(e: &mut Engine, this: Ptr) {
    let edges = this.addr() + 0x30;
    let mut first = 0u32;
    while first < array_count(e, edges) {
        let a = array_word(e, edges, first);
        if e.call(EDGE_IS_OPEN, &args![a]).bool() {
            let mut second = first + 1;
            while second < array_count(e, edges) {
                let b = array_word(e, edges, second);
                if e.call(EDGE_IS_OPEN, &args![b]).bool() {
                    if let Some((_, from, to)) = shared_end(e, a, b) {
                        if e.call(EDGE_ALLOWED, &args![this, from, to]).bool() {
                            let edge = e.call(NEW_EDGE, &args![this, from, to, 0u32]).u32();
                            e.with_stack(4, |e, slot| {
                                e.mem.set_u32(slot.addr(), edge);
                                e.call(ARRAY_APPEND, &args![edges, slot]);
                            });
                        }
                    }
                }
                second += 1;
            }
        }
        first += 1;
    }
}

// Typed from 006bca20
/// Unnamed in the engine map (`ECX` the cutter, one stack word: the saved-triangle array,
/// `RET 4`): for each triangle of the undo data's index array (+0x20), flagged with `00519270`
/// (0x100), each side `k` (0..3) that `0068f1d0` says is not a border and `0068f200` says has a
/// neighbour: the neighbour's 16-bit index (`0068f2c0`), when below the navmesh's triangle count
/// (`00558200`) and not in the index array (sorted search `0069b240` with `0069b2a0`) nor already
/// in the saved array (16-bit word at each entry), is saved: the array grows by one (`006a8890`
/// with the new count and 1), the entry gets the index, the neighbour is flagged (`00691570`,
/// 0x100), and for each of its sides the entry records whether it is a border (byte +2+side) and
/// its neighbour word (+6+2*side).
pub fn save_new_neighbours(e: &mut Engine, this: Ptr, saved: Ptr) {
    let base = this.addr();
    let list = saved.addr();
    let mut index = 0u32;
    loop {
        let undo = e.mem.u32(base + 8);
        if index >= array_count(e, undo + 0x20) {
            break;
        }
        let undo = e.mem.u32(base + 8);
        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
        let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
        e.call(0x0051_9270, &args![tri, 0x100u32]);
        let mut side = 0i32;
        while side < 3 {
            let k = side as u32;
            if !e.call(0x0068_f1d0, &args![tri, k]).bool()
                && e.call(0x0068_f200, &args![tri, k]).bool()
            {
                e.with_stack(4, |e, slot| {
                    let neighbour = u32::from(e.call(0x0068_f2c0, &args![tri, k]).u16());
                    e.mem.set_u32(slot.addr(), neighbour);
                    let navmesh = e.mem.u32(base);
                    if neighbour >= e.call(0x0055_8200, &args![navmesh]).u32() {
                        return;
                    }
                    let other = obstacle_triangle(e, this, neighbour);
                    let undo = e.mem.u32(base + 8);
                    let found = e
                        .call(
                            0x0069_b240,
                            &args![undo + 0x20, slot, 0u32, TRIANGLE_COMPARE_2],
                        )
                        .u32();
                    if found != 0xffff_ffff {
                        return;
                    }
                    let mut listed = false;
                    let mut position = 0u32;
                    while position < array_count(e, list) {
                        let saved_entry = e.call(SAVED_TRIANGLE_AT, &args![list, position]).u32();
                        if u32::from(e.mem.u16(saved_entry)) == e.mem.u32(slot.addr()) {
                            listed = true;
                            break;
                        }
                        position += 1;
                    }
                    if listed {
                        return;
                    }
                    let count = array_count(e, list);
                    e.call(0x006a_8890, &args![list, count.wrapping_add(1), 1u32]);
                    let saved_entry = e.call(SAVED_TRIANGLE_AT, &args![list, count]).u32();
                    let neighbour = e.mem.u16(slot.addr());
                    e.mem.set_u16(saved_entry, neighbour);
                    e.call(0x0069_1570, &args![other, 0x100u32]);
                    for other_side in 0..3u32 {
                        let border = e.call(0x0068_f1d0, &args![other, other_side]).bool();
                        let saved_entry = e.call(SAVED_TRIANGLE_AT, &args![list, count]).u32();
                        e.mem.set_u8(saved_entry + 2 + other_side, u8::from(border));
                        let word = e.call(0x0068_f2c0, &args![other, other_side]).u16();
                        let saved_entry = e.call(SAVED_TRIANGLE_AT, &args![list, count]).u32();
                        e.mem.set_u16(saved_entry + 6 + other_side * 2, word);
                    }
                });
            }
            side += 1;
        }
        index += 1;
    }
}

// Typed from 006bcc60
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): builds the cut's border edges. For
/// each triangle of the undo data's index array (+0x20) and each side `k` (0..3): a border side
/// (`0068f1d0`) is kind 4 (outer); a side without a neighbour (0xffff from `0068f2c0`) kind 3; a
/// side whose neighbour is not in the index array (sorted search with `0069b1b0`) kind 2 (inner).
/// For such a side, its two vertices (`005582d0` with `k` and `(k + 1) % 3`) are found in the
/// vertex array (`006bf170`) or created (`006bf3c0` with the index, 0 and the inner/outer flags,
/// appended to +0x1c); found ones get the flags OR-ed into bytes +3 (inner) and +4 (outer). The
/// edge (`006bf4d0` with the kind) then gets: for kind 2, its triangles from
/// `NavMesh::GetMatchingEdge` (`006bcfe0`); for kind 3, `006997b0` on the navmesh with the triangle
/// and the edge's +0x1c; for kind 4, +0x20 cleared, the triangle at +0x24, the side at +0x28 and
/// the neighbour word at +0x2c. It is appended to +0x30, and for `k < 2` `00691040` records its
/// +0x16, +0x18 and +0x19.
pub fn build_border_edges(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x20, |e, locals| {
        let neighbour_slot = locals.addr();
        let vertex_slot = locals.addr() + 4;
        let edge_slot = locals.addr() + 8;
        let matched = locals.addr() + 0xc;
        let first_triangle = locals.addr() + 0x10;
        let second_triangle = locals.addr() + 0x14;
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + 0x20) {
                break;
            }
            let undo = e.mem.u32(base + 8);
            let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
            let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
            let mut side = 0i32;
            while side < 3 {
                let k = side as u32;
                let mut kind = 3u32;
                let mut inner = false;
                let mut outer = false;
                if e.call(0x0068_f1d0, &args![tri, k]).bool() {
                    kind = 4;
                    outer = true;
                } else if e.call(0x0068_f2c0, &args![tri, k]).u16() == 0xffff {
                    kind = 3;
                    outer = true;
                } else {
                    let neighbour = e.call(0x0068_f2c0, &args![tri, k]).u16();
                    e.mem.set_u16(neighbour_slot, neighbour);
                    let undo = e.mem.u32(base + 8);
                    let found = e
                        .call(
                            0x0069_b240,
                            &args![undo + 0x20, neighbour_slot, 0u32, TRIANGLE_COMPARE],
                        )
                        .u32();
                    if found == 0xffff_ffff {
                        kind = 2;
                        inner = true;
                    }
                }
                if inner || outer {
                    let ends = [
                        e.call(0x0055_82d0, &args![tri, k]).u16(),
                        e.call(0x0055_82d0, &args![tri, ((side + 1) % 3) as u32])
                            .u16(),
                    ];
                    let mut vertices = [0u32; 2];
                    for (end, vertex_index) in ends.into_iter().enumerate() {
                        let found = e
                            .call(0x006b_f170, &args![this, u32::from(vertex_index)])
                            .u32();
                        if found == 0xffff_ffff {
                            let vertex = e
                                .call(
                                    NEW_VERTEX,
                                    &args![
                                        this,
                                        u32::from(vertex_index),
                                        0u32,
                                        u32::from(inner),
                                        u32::from(outer)
                                    ],
                                )
                                .u32();
                            e.mem.set_u32(vertex_slot, vertex);
                            e.call(ARRAY_APPEND, &args![base + 0x1c, vertex_slot]);
                            vertices[end] = e.mem.u32(vertex_slot);
                        } else {
                            let vertex = array_word(e, base + 0x1c, found);
                            let flag = u8::from(e.mem.u8(vertex + 3) != 0 || inner);
                            let vertex = array_word(e, base + 0x1c, found);
                            e.mem.set_u8(vertex + 3, flag);
                            let vertex = array_word(e, base + 0x1c, found);
                            let flag = u8::from(e.mem.u8(vertex + 4) != 0 || outer);
                            let vertex = array_word(e, base + 0x1c, found);
                            e.mem.set_u8(vertex + 4, flag);
                            vertices[end] = array_word(e, base + 0x1c, found);
                        }
                    }
                    let edge = e
                        .call(NEW_EDGE, &args![this, vertices[0], vertices[1], kind])
                        .u32();
                    e.mem.set_u32(edge_slot, edge);
                    if kind == 2 {
                        let undo = e.mem.u32(base + 8);
                        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
                        let own = u32::from(e.mem.u16(entry));
                        let navmesh = e.mem.u32(base);
                        if e.call(
                            0x0068_f460,
                            &args![navmesh, own, k, matched, first_triangle, second_triangle],
                        )
                        .bool()
                        {
                            let edge = e.mem.u32(edge_slot);
                            let first = u32::from(e.mem.u16(first_triangle));
                            let second = u32::from(e.mem.u16(second_triangle));
                            e.call(EDGE_SET_TRIANGLE, &args![edge, first, second]);
                        }
                    }
                    if kind == 3 {
                        let edge = e.mem.u32(edge_slot);
                        let undo = e.mem.u32(base + 8);
                        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
                        let own = u32::from(e.mem.u16(entry));
                        let navmesh = e.mem.u32(base);
                        e.call(0x0069_97b0, &args![navmesh, own, edge + 0x1c]);
                    }
                    if kind == 4 {
                        let edge = e.mem.u32(edge_slot);
                        e.mem.set_u32(edge + 0x20, 0);
                        let undo = e.mem.u32(base + 8);
                        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
                        let own = e.mem.u16(entry);
                        let edge = e.mem.u32(edge_slot);
                        e.mem.set_u16(edge + 0x24, own);
                        e.mem.set_u32(edge + 0x28, k);
                        let neighbour = e.call(0x0068_f2c0, &args![tri, k]).u16();
                        let edge = e.mem.u32(edge_slot);
                        e.mem.set_u16(edge + 0x2c, neighbour);
                    }
                    e.call(ARRAY_APPEND, &args![base + 0x30, edge_slot]);
                    if k < 2 {
                        let edge = e.mem.u32(edge_slot);
                        e.call(
                            0x0069_1040,
                            &args![tri, k & 0xffff, edge + 0x16, edge + 0x18, edge + 0x19],
                        );
                    }
                }
                side += 1;
            }
            index += 1;
        }
    });
}

/// The pair step the portal bookkeeping shares (`006be950` and `006bc3e0`): with the stack
/// entries `first` and `second` (0x1c bytes from `first`: the two 0xc-byte halves and a flag
/// byte), the sorted search `0049f7d0` (`006bfb70`) for `first` in `list`; a found index goes
/// once into `indices` (searched with `00719b20` and `009a3830`, appended through `007cb2e0`),
/// otherwise `first` is added to the list's +0x10 (`0069b310`) unless it is there. Then `second`
/// is added to `list` unless it is there.
fn merge_portal_pair(e: &mut Engine, list: u32, first: u32, second: u32, indices: u32, slot: u32) {
    let found = e
        .call(0x0049_f7d0, &args![list, first, 0u32, PORTAL_COMPARE])
        .u32();
    e.mem.set_u32(slot, found);
    if found != 0xffff_ffff {
        let listed = e
            .call(0x0071_9b20, &args![indices, slot, 0u32, INDEX_COMPARE])
            .u32();
        if listed == 0xffff_ffff {
            e.call(ARRAY_APPEND, &args![indices, slot]);
        }
    } else {
        let present = e
            .call(
                0x0049_f7d0,
                &args![list + 0x10, first, 0u32, PORTAL_COMPARE],
            )
            .u32();
        if present == 0xffff_ffff {
            e.call(0x0069_b310, &args![list + 0x10, first]);
        }
    }
    let present = e
        .call(0x0049_f7d0, &args![list, second, 0u32, PORTAL_COMPARE])
        .u32();
    if present == 0xffff_ffff {
        e.call(0x0069_b310, &args![list, second]);
    }
}

/// The tail both portal steps share: unless the index array is empty (`0076b610`), it is sorted
/// (`00729970` with `006bfb30`) and each index, from the last to the first, is removed from
/// `list` (`BSSimpleArray<NavMeshEdgeHandle>::Remove` with 1).
fn remove_listed_portals(e: &mut Engine, list: u32, indices: u32) {
    if e.call(0x0076_b610, &args![indices]).bool() {
        return;
    }
    e.call(0x0072_9970, &args![indices, DESCENDING_COMPARE]);
    let mut position = array_count(e, indices).wrapping_sub(1) as i32;
    while position >= 0 {
        let index = array_word(e, indices, position as u32);
        e.call(0x0061_bf70, &args![list, index, 1u32]);
        position -= 1;
    }
}

// Typed from 006be950
/// Unnamed in the engine map (`ECX` the cutter, one stack word: the portal list, `RET 4`): with a
/// stack index array (`00438660`/`00438690`), each outer edge (kind 4, +0x10) with a triangle
/// (+8 not 0xffff) makes a portal pair: an entry (`006240d0`, then word 0, the triangle at +4
/// and the edge's +0xc word at +8) copied (`006bc870`) into the second half, the edge's +0x20
/// data copied into the first (built by `006bc8b0`), the flag 1, the pair given to `006bf730` on
/// the undo data's +0x50, then merged into the list (see [`merge_portal_pair`]). Afterwards the
/// listed indices are removed (see [`remove_listed_portals`]).
pub fn collect_outer_portals(e: &mut Engine, this: Ptr, list: Ptr) {
    let base = this.addr();
    let edges = base + 0x30;
    e.with_stack(0x40, |e, locals| {
        let first = locals.addr();
        let second = first + 0xc;
        let flag = first + 0x18;
        let entry = first + 0x1c;
        let slot = first + 0x28;
        let indices = first + 0x2c;
        e.call(0x0043_8660, &args![indices]);
        let mut index = 0u32;
        while index < array_count(e, edges) {
            let edge = array_word(e, edges, index);
            if e.mem.u32(edge + 0x10) == 4 {
                let edge = array_word(e, edges, index);
                if e.mem.u16(edge + 8) != 0xffff {
                    e.call(0x0062_40d0, &args![entry]);
                    e.mem.set_u32(entry, 0);
                    let edge = array_word(e, edges, index);
                    let own = e.mem.u16(edge + 8);
                    e.mem.set_u16(entry + 4, own);
                    let edge = array_word(e, edges, index);
                    let side = u32::from(e.mem.u16(edge + 0xc));
                    e.mem.set_u32(entry + 8, side);
                    e.call(0x006b_c8b0, &args![first]);
                    e.call(0x006b_c870, &args![second, entry]);
                    let edge = array_word(e, edges, index);
                    e.call(0x006b_c870, &args![first, edge + 0x20]);
                    e.mem.set_u8(flag, 1);
                    let undo = e.mem.u32(base + 8);
                    e.call(0x006b_f730, &args![undo + 0x50, first]);
                    merge_portal_pair(e, list.addr(), first, second, indices, slot);
                }
            }
            index += 1;
        }
        remove_listed_portals(e, list.addr(), indices);
        e.call(0x0043_8690, &args![indices]);
    });
}

// Typed from 006be120
/// Unnamed in the engine map (`ECX` the cutter, plain `RET`): fills the cut with triangles. For
/// each open edge `a` (`006be0c0`) and each later open edge `b` that does not share its triangle
/// (+8, unless that is 0xffff) and shares an end (`p` shared, `q` and `r` the other ends of `a`
/// and `b`), the first open edge `c` after `b` that joins `q` and `r` (either way round) and
/// passes `006bec40` and `006bede0` (with `p`, `q`, `r`) closes a triangle, unless the cross
/// product (`004b3800`) of `q - p` and `r - p` (`00439ef0` on the positions) has a length
/// (`004a7290`) below 0.1. The triangle (`00691160`) gets its vertices (`006be630`), the edges'
/// records (`006ad2f0`, sides 0 and 1) and the outer edges' neighbour words (`00690e30`), in an
/// order set by the sign of the cross product's z (below 0.0: `p, r, q` with `b` and `c`;
/// otherwise `p, q, r` with `a` and `c`); it is added to the navmesh (`00691000`) and the three
/// edges learn their side (`006bcfe0`). A result of true means a triangle was added. After a
/// triangle, the search for `a` stops once `a` is no longer open; the next `b` is tried otherwise.
pub fn fill_cut_with_triangles(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let edges = base + 0x30;
    let mut added = false;
    e.with_stack(0x38, |e, locals| {
        let tri = locals.addr();
        let to_q = tri + 0x14;
        let to_r = tri + 0x20;
        let cross = tri + 0x2c;
        let mut first = 0u32;
        while first < array_count(e, edges) {
            let a = array_word(e, edges, first);
            if e.call(EDGE_IS_OPEN, &args![a]).bool() {
                let mut second = first + 1;
                let mut done = false;
                while !done && second < array_count(e, edges) {
                    let b = array_word(e, edges, second);
                    let candidate = e.call(EDGE_IS_OPEN, &args![b]).bool()
                        && !(e.mem.u16(a + 8) != 0xffff && e.mem.u16(a + 8) == e.mem.u16(b + 8));
                    if candidate {
                        if let Some((p, q, r)) = shared_end(e, a, b) {
                            let mut third = second + 1;
                            while third < array_count(e, edges) {
                                let c = array_word(e, edges, third);
                                third += 1;
                                if !e.call(EDGE_IS_OPEN, &args![c]).bool() {
                                    continue;
                                }
                                let (c0, c1) = (e.mem.u32(c), e.mem.u32(c + 4));
                                if !((c0 == q && c1 == r) || (c0 == r && c1 == q)) {
                                    continue;
                                }
                                if !e.call(0x006b_ec40, &args![this, p, q, r]).bool()
                                    || !e.call(0x006b_ede0, &args![this, p, q, r]).bool()
                                {
                                    continue;
                                }
                                let p_position = vertex_position(e, this, p);
                                let q_position = vertex_position(e, this, q);
                                e.call(0x0043_9ef0, &args![q_position, to_q, p_position]);
                                let p_position = vertex_position(e, this, p);
                                let r_position = vertex_position(e, this, r);
                                e.call(0x0043_9ef0, &args![r_position, to_r, p_position]);
                                e.call(0x004b_3800, &args![to_q, cross, to_r]);
                                let length = e.call(0x004a_7290, &args![cross]).f64();
                                let minimum: f64 = e.global(0x0101_ffa0);
                                // FCOMP with 0.1, `TEST AH,5; JP`: on to the triangle unless
                                // the length is below it.
                                if length < minimum {
                                    break;
                                }
                                e.call(0x0069_1160, &args![tri]);
                                let zero: f64 = e.global(0x0101_2060);
                                let below = x87_load32(e.mem.u32(cross + 8)) < zero;
                                let (pv, qv, rv) = (
                                    u32::from(e.mem.u16(p)),
                                    u32::from(e.mem.u16(q)),
                                    u32::from(e.mem.u16(r)),
                                );
                                let (first_edge, outer_sides) = if below {
                                    e.call(0x006b_e630, &args![tri, pv, rv, qv]);
                                    (b, [2u32, 0, 1])
                                } else {
                                    e.call(0x006b_e630, &args![tri, pv, qv, rv]);
                                    (a, [0u32, 2, 1])
                                };
                                for (record, edge) in [(0u32, first_edge), (1, c)] {
                                    let flags = (
                                        u32::from(e.mem.u16(edge + 0x16)),
                                        u32::from(e.mem.u8(edge + 0x18)),
                                        u32::from(e.mem.u8(edge + 0x19)),
                                    );
                                    e.call(
                                        0x006a_d2f0,
                                        &args![tri, record, flags.0, flags.1, flags.2],
                                    );
                                }
                                for (edge, side) in [
                                    (a, outer_sides[0]),
                                    (b, outer_sides[1]),
                                    (c, outer_sides[2]),
                                ] {
                                    if e.mem.u32(edge + 0x10) == 4 {
                                        let neighbour = u32::from(e.mem.u16(edge + 0x2c));
                                        e.call(0x0069_0e30, &args![tri, side, neighbour]);
                                    }
                                }
                                let navmesh = e.mem.u32(base);
                                let new_triangle =
                                    u32::from(e.call(0x0069_1000, &args![navmesh, tri]).u16());
                                added = true;
                                let zero: f64 = e.global(0x0101_2060);
                                let below = x87_load32(e.mem.u32(cross + 8)) < zero;
                                let sides = if below { [2u32, 0, 1] } else { [0u32, 2, 1] };
                                for (edge, side) in [(a, sides[0]), (b, sides[1]), (c, sides[2])] {
                                    e.call(EDGE_SET_TRIANGLE, &args![edge, new_triangle, side]);
                                }
                                if !e.call(EDGE_IS_OPEN, &args![a]).bool() {
                                    done = true;
                                }
                                break;
                            }
                        }
                    }
                    second += 1;
                }
            }
            first += 1;
        }
    });
    added
}

// Typed from 0061bf70
/// `BSSimpleArray<NavMeshEdgeHandle,1024>::Remove` (`ECX` the array, two stack words: the index
/// and a shrink flag byte, `RET 8`; 0xc-byte elements, buffer at +4, count at +8, capacity at
/// +0xc). With the flag and `006f3170` true, a new buffer of the capacity `00869600` gives is
/// allocated (vtable slot +4), the elements before the index are moved into it (`006dc6e0`), the
/// removed one is destroyed (`0072ba80` with 1), the rest moved after it (with the count minus 1,
/// as the code passes it), the old buffer freed (`006a8500`) and the new buffer and capacity
/// stored. Otherwise the element is destroyed and the later ones moved down in place. The count
/// drops by one.
pub fn edge_handle_array_remove(e: &mut Engine, this: Ptr, index: u32, shrink: u8) {
    let base = this.addr();
    let offset = index.wrapping_mul(0xc);
    if shrink != 0 && e.call(0x006f_3170, &args![this]).bool() {
        let capacity = e.call(0x0086_9600, &args![this]).u32();
        let buffer = e.vcall(base, 4, &args![capacity]).u32();
        let old = e.mem.u32(base + 4);
        e.call(0x006d_c6e0, &args![this, buffer, old, index]);
        let removed = offset.wrapping_add(e.mem.u32(base + 4));
        e.call(0x0072_ba80, &args![this, removed, 1u32]);
        let count = e.mem.u32(base + 8).wrapping_sub(1);
        let source = e.mem.u32(base + 4).wrapping_add(offset).wrapping_add(0xc);
        e.call(
            0x006d_c6e0,
            &args![this, offset.wrapping_add(buffer), source, count],
        );
        e.call(0x006a_8500, &args![this]);
        e.mem.set_u32(base + 4, buffer);
        e.mem.set_u32(base + 0xc, capacity);
    } else {
        let removed = offset.wrapping_add(e.mem.u32(base + 4));
        e.call(0x0072_ba80, &args![this, removed, 1u32]);
        let count = e.mem.u32(base + 8).wrapping_sub(index).wrapping_sub(1);
        let source = e.mem.u32(base + 4).wrapping_add(offset).wrapping_add(0xc);
        let target = offset.wrapping_add(e.mem.u32(base + 4));
        e.call(0x006d_c6e0, &args![this, target, source, count]);
    }
    let count = e.mem.u32(base + 8).wrapping_sub(1);
    e.mem.set_u32(base + 8, count);
}

// Typed from 0049c250
/// `NiTMapBase<..., unsigned short, NiPointer<ObstacleData>>::RemoveAt` (`ECX` the map, one
/// stack word: the 16-bit key, `RET 4`): finds the key's bucket (vtable slot +4 on the key) in the
/// bucket array (+8) and walks its chain (item +0 next, +4 the 16-bit key) comparing keys through
/// vtable slot +8 (the key, the item's key). A found item is unlinked, cleared (slot +0x10) and
/// freed (slot +0x18), the count (+0xc) drops and the answer is true; false otherwise.
pub fn obstacle_map_remove_at(e: &mut Engine, this: Ptr, key: u16) -> bool {
    let base = this.addr();
    let key = u32::from(key);
    let bucket = e.vcall(base, 4, &args![key]).u32();
    let head = e.mem.u32(base + 8).wrapping_add(bucket.wrapping_mul(4));
    let mut previous = e.mem.u32(head);
    if previous == 0 {
        return false;
    }
    let item_key = u32::from(e.mem.u16(previous + 4));
    let found = if e.vcall(base, 8, &args![key, item_key]).bool() {
        let next = e.mem.u32(previous);
        let head = e.mem.u32(base + 8).wrapping_add(bucket.wrapping_mul(4));
        e.mem.set_u32(head, next);
        previous
    } else {
        let mut item = e.mem.u32(previous);
        while item != 0 {
            let item_key = u32::from(e.mem.u16(item + 4));
            if e.vcall(base, 8, &args![key, item_key]).bool() {
                break;
            }
            previous = item;
            item = e.mem.u32(item);
        }
        if item == 0 {
            return false;
        }
        let next = e.mem.u32(item);
        e.mem.set_u32(previous, next);
        item
    };
    e.vcall(base, 0x10, &args![found]);
    e.vcall(base, 0x18, &args![found]);
    let count = e.mem.u32(base + 0xc).wrapping_sub(1);
    e.mem.set_u32(base + 0xc, count);
    true
}

/// The two halves of `edge` around `middle` (`006bf4d0` from the edge's first end to `middle`,
/// then from `middle` to its second end, both with `kind`).
fn split_edge_halves(e: &mut Engine, this: Ptr, edge: u32, middle: u32, kind: u32) -> (u32, u32) {
    let from = e.mem.u32(edge);
    let to = e.mem.u32(edge + 4);
    let first = e.call(NEW_EDGE, &args![this, from, middle, kind]).u32();
    let second = e.call(NEW_EDGE, &args![this, middle, to, kind]).u32();
    (first, second)
}

// Typed from 006bd540
/// `NavMeshObstacleCutter::SplitEdges` (`ECX` the cutter, plain `RET`): splits each kind-1 edge
/// (the obstacle's) where it crosses a kind-3 or kind-4 edge (the cut's border) that shares no
/// vertex with it. The crossing point comes from `006ba100` (cdecl: the border edge's two
/// positions, the edge's two positions, the stack point, prepared by `006815c0`). When it lies
/// within 0.0001 (`0101_41cc`, as a `float`) of one of the four ends (the border edge's first,
/// then second, then the edge's first, then second, each distance the length `00595c80` of
/// `00439ef0`'s difference), that vertex is used and only the other edge is split; otherwise a
/// new vertex is made (`00690fe0` on the navmesh with a copy of the point in an `006240d0`
/// record, `006bf3c0` with 1, 0, 1, appended to +0x1c) and both are split. A split edge's halves
/// (`006bf4d0`) are marked at +0x2e and take its +0x16 word, its +0x18/+0x19 flags on the matching
/// half, its +0x1c object (`006e5cc0`) and, for the border edge, its +0x20 data (`006bc870`) and
/// +0x2c word. The split edges are released and removed (`006bf8f0`, the later index first) with
/// the outer index following, the halves appended to +0x30, and the search moves to the next
/// obstacle edge.
pub fn split_edges(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let edges = base + 0x30;
    e.with_stack(0x60, |e, locals| {
        let point = locals.addr();
        let difference = point + 0xc;
        let record = point + 0x18;
        let chosen_slot = point + 0x24;
        let halves = point + 0x28;
        let mut index = 0u32;
        while index < array_count(e, edges) {
            let edge = array_word(e, edges, index);
            if e.mem.u32(edge + 0x10) != 1 {
                index = index.wrapping_add(1);
                continue;
            }
            let (own_first, own_second) = (e.mem.u32(edge), e.mem.u32(edge + 4));
            let own_first_position = vertex_position(e, this, own_first);
            let own_second_position = vertex_position(e, this, own_second);
            let mut other_index = 0u32;
            while other_index < array_count(e, edges) {
                let other = array_word(e, edges, other_index);
                let other_kind = e.mem.u32(other + 0x10);
                if other_kind != 3 && other_kind != 4 {
                    other_index += 1;
                    continue;
                }
                let (other_first, other_second) = (e.mem.u32(other), e.mem.u32(other + 4));
                let other_first_position = vertex_position(e, this, other_first);
                let other_second_position = vertex_position(e, this, other_second);
                if other_first == own_first
                    || other_second == own_first
                    || other_first == own_second
                    || other_second == own_second
                {
                    other_index += 1;
                    continue;
                }
                e.call(0x0068_15c0, &args![point]);
                let crosses = e
                    .call(
                        0x006b_a100,
                        &args![
                            other_first_position,
                            other_second_position,
                            own_first_position,
                            own_second_position,
                            point
                        ],
                    )
                    .bool();
                if !crosses {
                    other_index += 1;
                    continue;
                }
                // `FLD`/`FSTP` of the `float` 0.0001 into a local, loaded again for each test.
                let epsilon_bits = x87_quiet_bits(e.global::<u32>(0x0101_41cc));
                let epsilon = x87_load32(epsilon_bits);
                let near = |e: &mut Engine, position: u32| {
                    let vector = e
                        .call(0x0043_9ef0, &args![position, difference, point])
                        .u32();
                    let length = e.call(0x0059_5c80, &args![vector]).f64();
                    // `FLD epsilon; FCOMPP; TEST AH,0x41; JNZ`: near only when the
                    // epsilon is greater (not equal, not unordered).
                    epsilon > length
                };
                let (chosen, split_own, split_other) = if near(e, other_first_position) {
                    (other_first, true, false)
                } else if near(e, other_second_position) {
                    (other_second, true, false)
                } else if near(e, own_first_position) {
                    (own_first, false, true)
                } else if near(e, own_second_position) {
                    (own_second, false, true)
                } else {
                    e.call(0x0062_40d0, &args![record]);
                    for word in 0..3u32 {
                        let value = e.mem.u32(point + 4 * word);
                        e.mem.set_u32(record + 4 * word, value);
                    }
                    let navmesh = e.mem.u32(base);
                    let vertex_index =
                        u32::from(e.call(0x0069_0fe0, &args![navmesh, record]).u16());
                    let vertex = e
                        .call(NEW_VERTEX, &args![this, vertex_index, 1u32, 0u32, 1u32])
                        .u32();
                    e.mem.set_u32(chosen_slot, vertex);
                    e.call(ARRAY_APPEND, &args![base + 0x1c, chosen_slot]);
                    (e.mem.u32(chosen_slot), true, true)
                };
                let mut own_halves = (0u32, 0u32);
                let mut other_halves = (0u32, 0u32);
                if split_own {
                    own_halves = split_edge_halves(e, this, edge, chosen, 1);
                    let (first, second) = own_halves;
                    e.mem.set_u8(first + 0x2e, 1);
                    e.mem.set_u8(second + 0x2e, 1);
                    let word = e.mem.u16(edge + 0x16);
                    e.mem.set_u16(first + 0x16, word);
                    e.mem.set_u16(second + 0x16, word);
                    if e.mem.u8(edge + 0x18) != 0 {
                        e.mem.set_u8(first + 0x18, 1);
                    }
                    if e.mem.u8(edge + 0x19) != 0 {
                        e.mem.set_u8(second + 0x19, 1);
                    }
                    e.call(0x006e_5cc0, &args![first + 0x1c, edge + 0x1c]);
                    e.call(0x006e_5cc0, &args![second + 0x1c, edge + 0x1c]);
                }
                if split_other {
                    let kind = e.mem.u32(other + 0x10);
                    let first = e
                        .call(NEW_EDGE, &args![this, other_first, chosen, kind])
                        .u32();
                    let kind = e.mem.u32(other + 0x10);
                    let second = e
                        .call(NEW_EDGE, &args![this, chosen, other_second, kind])
                        .u32();
                    other_halves = (first, second);
                    e.mem.set_u8(first + 0x2e, 1);
                    e.call(0x006b_c870, &args![first + 0x20, other + 0x20]);
                    let word = e.mem.u16(other + 0x2c);
                    e.mem.set_u16(first + 0x2c, word);
                    e.mem.set_u8(second + 0x2e, 1);
                    e.call(0x006b_c870, &args![second + 0x20, other + 0x20]);
                    let word = e.mem.u16(other + 0x2c);
                    e.mem.set_u16(second + 0x2c, word);
                    let word = e.mem.u16(other + 0x16);
                    e.mem.set_u16(first + 0x16, word);
                    e.mem.set_u16(second + 0x16, word);
                    if e.mem.u8(other + 0x18) != 0 {
                        e.mem.set_u8(first + 0x18, 1);
                    }
                    if e.mem.u8(other + 0x19) != 0 {
                        e.mem.set_u8(second + 0x19, 1);
                    }
                    e.call(0x006e_5cc0, &args![first + 0x1c, other + 0x1c]);
                    e.call(0x006e_5cc0, &args![second + 0x1c, other + 0x1c]);
                }
                let remove = |e: &mut Engine, at: u32| {
                    e.call(0x006b_f8f0, &args![edges, at, 1u32]);
                };
                if split_own && split_other {
                    release_edge_object(e, edges, index);
                    release_edge_object(e, edges, other_index);
                    if index > other_index {
                        remove(e, index);
                        remove(e, other_index);
                        index = index.wrapping_sub(2);
                    } else {
                        remove(e, other_index);
                        remove(e, index);
                        index = index.wrapping_sub(1);
                    }
                } else {
                    if split_own {
                        release_edge_object(e, edges, index);
                        remove(e, index);
                        index = index.wrapping_sub(1);
                    }
                    if split_other {
                        release_edge_object(e, edges, other_index);
                        remove(e, other_index);
                        if index > other_index {
                            index = index.wrapping_sub(1);
                        }
                    }
                }
                for (split, (first, second)) in
                    [(split_own, own_halves), (split_other, other_halves)]
                {
                    if split {
                        e.mem.set_u32(halves, first);
                        e.call(ARRAY_APPEND, &args![edges, halves]);
                        e.mem.set_u32(halves + 4, second);
                        e.call(ARRAY_APPEND, &args![edges, halves + 4]);
                    }
                }
                break;
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 006bbd30
/// `NavMeshObstacleCutter::SplitNavMeshFromObstacle` (`ECX` the cutter, three stack words: the
/// navmesh, the obstacle, the portal list, `RET 0xc`). Stores the navmesh, the obstacle
/// (`NiPointer` assignment `006e5cc0` at +4), empties the vertex array, releases the edges'
/// objects and empties the edge array (`008454f0` with 0), and makes the undo data (0x70 bytes
/// through `00aa13e0`, [`undo_data_ctor`], at +8). `006987d0` on the navmesh collects the
/// triangles the obstacle touches (the obstacle, a point of three 5.0 floats from `00416870`,
/// the undo data's +0x20); with none (`0076b610`) the undo data is deleted (vtable slot 0 with
/// one) and the answer is false. Otherwise the undo data gets kind 1 (+8), the obstacle (+0xc),
/// the navmesh's `00990a60` count (+0x10) and triangle count (+0x18); +0x44 gets
/// [`fold_triangle_levels`]; the neighbours are saved ([`save_new_neighbours`]), the cut
/// triangles flagged (`00691570`, 0x20), the border edges built ([`build_border_edges`]); each
/// cut triangle's obstacle data (`GetAt` on the navmesh's +0xe0 map) moves into the undo data's
/// offset +0x40 map (`SetAt` with an `NiPointer` copy, `00559a40`) and out of the navmesh's
/// ([`obstacle_map_remove_at`]). `NavMesh::AddObstacleUndoData`, [`split_edges`], vertices
/// passing [`vertex_inside_cut`] get byte +6, [`remove_invalid_edges`], [`join_flagged_vertices`],
/// then [`fill_cut_with_triangles`]: when it adds no triangle, the navmesh's +0x28 and +0x38 lists
/// drop the saved counts (`00694890`/`006949d0` with 1), the undo data is deleted and the answer
/// is false. Otherwise [`close_triangles_between_open_edges`], [`fill_cut_with_triangles`] again,
/// [`link_triangles_across_edges`], [`collect_outer_portals`] with the list, the undo data's added
/// counts (+0x14, +0x1c), the levels ([`set_triangle_levels`]), each new triangle mapped to the
/// obstacle in the navmesh's +0xe0 map, [`restore_added_triangles`], [`reset_navmesh`],
/// [`record_flagged_vertices`], `00699510` on the navmesh with the undo data, and true.
pub fn split_nav_mesh_from_obstacle(
    e: &mut Engine,
    this: Ptr,
    navmesh: Ptr,
    obstacle: Ptr,
    portals: Ptr,
) -> bool {
    let base = this.addr();
    e.mem.set_u32(base, navmesh.addr());
    e.call(0x006e_5cc0, &args![base + 4, obstacle]);
    e.call(ARRAY_RELEASE, &args![base + 0x1c, 0u32]);
    let mut index = 0u32;
    while index < array_count(e, base + 0x30) {
        release_edge_object(e, base + 0x30, index);
        index += 1;
    }
    e.call(ARRAY_RELEASE, &args![base + 0x30, 0u32]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70u32)
    );
    let undo = if block == 0 {
        0
    } else {
        e.call(0x006b_c230, &args![block]).u32()
    };
    e.mem.set_u32(base + 8, undo);
    let size_bits = x87_quiet_bits(e.global::<u32>(0x0101_712c));
    let collected = e.with_stack(0xc, |e, point| {
        let undo = e.mem.u32(base + 8);
        e.call(0x0041_6870, &args![point, size_bits, size_bits, size_bits]);
        let navmesh = e.mem.u32(base);
        e.call(0x0069_87d0, &args![navmesh, obstacle, point, undo + 0x20]);
        let undo = e.mem.u32(base + 8);
        !e.call(0x0076_b610, &args![undo + 0x20]).bool()
    });
    let delete_undo = |e: &mut Engine| {
        let undo = e.mem.u32(base + 8);
        if undo != 0 {
            e.vcall(undo, 0, &args![1u32]);
        }
    };
    if !collected {
        delete_undo(e);
        return false;
    }
    let undo = e.mem.u32(base + 8);
    e.mem.set_u32(undo + 8, 1);
    e.call(0x006e_5cc0, &args![undo + 0xc, obstacle]);
    let navmesh = e.mem.u32(base);
    let first_count = e.call(0x0099_0a60, &args![navmesh]).u32();
    e.mem.set_u32(undo + 0x10, first_count);
    let navmesh = e.mem.u32(base);
    let triangle_count = e.call(0x0055_8200, &args![navmesh]).u32();
    let undo = e.mem.u32(base + 8);
    e.mem.set_u32(undo + 0x18, triangle_count);
    let level = e.call(0x006b_c940, &args![this]).u32();
    e.mem.set_u32(base + 0x44, level);
    let undo = e.mem.u32(base + 8);
    e.call(0x006b_ca20, &args![this, undo + 0x30]);
    let mut index = 0u32;
    loop {
        let undo = e.mem.u32(base + 8);
        if index >= array_count(e, undo + 0x20) {
            break;
        }
        let undo = e.mem.u32(base + 8);
        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
        let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
        e.call(0x0069_1570, &args![tri, 0x20u32]);
        index += 1;
    }
    e.call(0x006b_cc60, &args![this]);
    let mut index = 0u32;
    loop {
        let undo = e.mem.u32(base + 8);
        if index >= array_count(e, undo + 0x20) {
            break;
        }
        let undo = e.mem.u32(base + 8);
        let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
        let key = u32::from(e.mem.u16(entry));
        e.with_stack(8, |e, slots| {
            let data = slots.addr();
            let argument = data + 4;
            e.call(0x0063_3c90, &args![data, 0u32]);
            let navmesh = e.mem.u32(base);
            let map = e.mem.u32(navmesh + 0xe0);
            if e.call(0x0069_afb0, &args![map, key, data]).bool() {
                e.call(0x0055_9a40, &args![argument, data]);
                let pointer = e.mem.u32(argument);
                let undo = e.mem.u32(base + 8);
                e.call(0x0069_46a0, &args![undo + 0x40, key, pointer]);
                let navmesh = e.mem.u32(base);
                let map = e.mem.u32(navmesh + 0xe0);
                #[allow(clippy::cast_possible_truncation)]
                // The map key truncates to u16 as in the exe.
                e.call(0x0049_c250, &args![map, key as u16]);
            }
            e.call(0x0045_cec0, &args![data]);
        });
        index += 1;
    }
    e.call(0x006b_d040, &args![this]);
    e.call(0x006b_d540, &args![this]);
    let mut index = 0u32;
    while index < array_count(e, base + 0x1c) {
        let vertex = array_word(e, base + 0x1c, index);
        if e.call(0x006b_f2a0, &args![this, vertex]).bool() {
            let vertex = array_word(e, base + 0x1c, index);
            e.mem.set_u8(vertex + 6, 1);
        }
        index += 1;
    }
    e.call(0x006b_dcb0, &args![this]);
    e.call(0x006b_de50, &args![this]);
    if !e.call(0x006b_e120, &args![this]).bool() {
        let navmesh = e.mem.u32(base);
        let undo = e.mem.u32(base + 8);
        let saved = e.mem.u32(undo + 0x10);
        e.call(0x0069_4890, &args![navmesh + 0x28, saved, 1u32]);
        let navmesh = e.mem.u32(base);
        let undo = e.mem.u32(base + 8);
        let saved = e.mem.u32(undo + 0x18);
        e.call(0x0069_49d0, &args![navmesh + 0x38, saved, 1u32]);
        delete_undo(e);
        return false;
    }
    e.call(0x006b_df50, &args![this]);
    e.call(0x006b_e120, &args![this]);
    e.call(0x006b_e830, &args![this]);
    e.call(0x006b_e950, &args![this, portals]);
    let navmesh = e.mem.u32(base);
    let count = e.call(0x0099_0a60, &args![navmesh]).u32();
    let undo = e.mem.u32(base + 8);
    let added = count.wrapping_sub(e.mem.u32(undo + 0x10));
    e.mem.set_u32(undo + 0x14, added);
    let navmesh = e.mem.u32(base);
    let count = e.call(0x0055_8200, &args![navmesh]).u32();
    let undo = e.mem.u32(base + 8);
    let added = count.wrapping_sub(e.mem.u32(undo + 0x18));
    e.mem.set_u32(undo + 0x1c, added);
    e.call(0x006b_e770, &args![this]);
    let undo = e.mem.u32(base + 8);
    let mut index = e.mem.u32(undo + 0x18);
    loop {
        let undo = e.mem.u32(base + 8);
        let end = e.mem.u32(undo + 0x18).wrapping_add(e.mem.u32(undo + 0x1c));
        if index >= end {
            break;
        }
        e.with_stack(4, |e, argument| {
            e.call(0x0055_9a40, &args![argument, base + 4]);
            let pointer = e.mem.u32(argument.addr());
            let navmesh = e.mem.u32(base);
            let map = e.mem.u32(navmesh + 0xe0);
            e.call(0x0069_46a0, &args![map, index & 0xffff, pointer]);
        });
        index += 1;
    }
    e.call(0x006b_eb80, &args![this]);
    e.call(0x006b_ec20, &args![this]);
    e.call(0x006b_e660, &args![this]);
    let navmesh = e.mem.u32(base);
    let undo = e.mem.u32(base + 8);
    e.call(0x0069_9510, &args![navmesh, undo]);
    true
}

// Typed from 006bc3e0
/// `NavMeshObstacleCutter::UndoNavMeshFromObstacleUndoData` (`ECX` the cutter, three stack
/// words: the navmesh, the undo data, the portal list, `RET 0xc`; answers true). Stores the
/// navmesh and the undo data; with a stack index array, each saved portal pair of the undo data
/// (+0x50, `006bf670`: the second half from the entry, the first from entry +0xc, built by
/// `006bc8b0`/`006bc870`, flag 0) is merged back into the list (see [`merge_portal_pair`]) and
/// the listed indices removed. The cut triangles get `00519270` (0x20); the saved triangles
/// (+0x30) get `00519270` (0x100) and each side's neighbour back (`00690e30` for a border side,
/// `006907d0` otherwise); the new triangles get `00691570` (0x20); the saved triangles' levels
/// drop by one (`00693bd0` with `00699790` - 1); the new triangles leave the navmesh's +0xe0
/// obstacle map ([`obstacle_map_remove_at`]) and every entry of the undo data's +0x40 map goes
/// back into it (`004b9ba0`/`GetNext` `006947e0`, `SetAt` with an `NiPointer` copy). Then
/// [`reset_navmesh`], [`remove_recorded_entries`] and the undo data's kind (+8) becomes 3.
pub fn undo_nav_mesh_from_obstacle_undo_data(
    e: &mut Engine,
    this: Ptr,
    navmesh: Ptr,
    undo: Ptr,
    portals: Ptr,
) -> bool {
    let base = this.addr();
    e.mem.set_u32(base, navmesh.addr());
    e.mem.set_u32(base + 8, undo.addr());
    let list = portals.addr();
    e.with_stack(0x40, |e, locals| {
        let first = locals.addr();
        let second = first + 0xc;
        let flag = first + 0x18;
        let slot = first + 0x1c;
        let indices = first + 0x20;
        e.call(0x0043_8660, &args![indices]);
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + 0x50) {
                break;
            }
            e.call(0x006b_c8b0, &args![first]);
            let undo = e.mem.u32(base + 8);
            let entry = e.call(0x006b_f670, &args![undo + 0x50, index]).u32();
            e.call(0x006b_c870, &args![second, entry]);
            let undo = e.mem.u32(base + 8);
            let entry = e.call(0x006b_f670, &args![undo + 0x50, index]).u32();
            e.call(0x006b_c870, &args![first, entry + 0xc]);
            e.mem.set_u8(flag, 0);
            merge_portal_pair(e, list, first, second, indices, slot);
            index += 1;
        }
        remove_listed_portals(e, list, indices);
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + 0x20) {
                break;
            }
            let undo = e.mem.u32(base + 8);
            let entry = e.call(TRIANGLE_INDEX_AT, &args![undo + 0x20, index]).u32();
            let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
            e.call(0x0051_9270, &args![tri, 0x20u32]);
            index += 1;
        }
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + 0x30) {
                break;
            }
            let undo = e.mem.u32(base + 8);
            let entry = e.call(SAVED_TRIANGLE_AT, &args![undo + 0x30, index]).u32();
            let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
            e.call(0x0051_9270, &args![tri, 0x100u32]);
            let mut side = 0i32;
            while side < 3 {
                let k = side as u32;
                let undo = e.mem.u32(base + 8);
                let entry = e.call(SAVED_TRIANGLE_AT, &args![undo + 0x30, index]).u32();
                let border = e.mem.u8(entry + 2 + k) != 0;
                let undo = e.mem.u32(base + 8);
                let entry = e.call(SAVED_TRIANGLE_AT, &args![undo + 0x30, index]).u32();
                let neighbour = u32::from(e.mem.u16(entry + 6 + k * 2));
                let restore = if border { 0x0069_0e30 } else { 0x0069_07d0 };
                e.call(restore, &args![tri, k, neighbour]);
                side += 1;
            }
            index += 1;
        }
        let undo = e.mem.u32(base + 8);
        let mut index = e.mem.u32(undo + 0x18);
        loop {
            let undo = e.mem.u32(base + 8);
            let end = e.mem.u32(undo + 0x18).wrapping_add(e.mem.u32(undo + 0x1c));
            if index >= end {
                break;
            }
            let tri = obstacle_triangle(e, this, index);
            e.call(0x0069_1570, &args![tri, 0x20u32]);
            index += 1;
        }
        let mut index = 0u32;
        loop {
            let undo = e.mem.u32(base + 8);
            if index >= array_count(e, undo + 0x30) {
                break;
            }
            let undo = e.mem.u32(base + 8);
            let entry = e.call(SAVED_TRIANGLE_AT, &args![undo + 0x30, index]).u32();
            let tri = obstacle_triangle(e, this, u32::from(e.mem.u16(entry)));
            let level = u32::from(e.call(0x0069_9790, &args![tri]).u16()).wrapping_sub(1);
            e.call(0x0069_3bd0, &args![tri, level]);
            index += 1;
        }
        let undo = e.mem.u32(base + 8);
        let mut index = e.mem.u32(undo + 0x18);
        loop {
            let undo = e.mem.u32(base + 8);
            let end = e.mem.u32(undo + 0x18).wrapping_add(e.mem.u32(undo + 0x1c));
            if index >= end {
                break;
            }
            let navmesh = e.mem.u32(base);
            let map = e.mem.u32(navmesh + 0xe0);
            #[allow(clippy::cast_possible_truncation)]
            // The map index truncates to u16 as in the exe.
            e.call(0x0049_c250, &args![map, index as u16]);
            index += 1;
        }
        e.with_stack(0x10, |e, iteration| {
            let position = iteration.addr();
            let key = position + 4;
            let data = position + 8;
            let argument = position + 0xc;
            let undo = e.mem.u32(base + 8);
            let start = e.call(0x004b_9ba0, &args![undo + 0x40]).u32();
            e.mem.set_u32(position, start);
            while e.mem.u32(position) != 0 {
                e.call(0x0063_3c90, &args![data, 0u32]);
                let undo = e.mem.u32(base + 8);
                e.call(0x0069_47e0, &args![undo + 0x40, position, key, data]);
                e.call(0x0055_9a40, &args![argument, data]);
                let pointer = e.mem.u32(argument);
                let navmesh = e.mem.u32(base);
                let map = e.mem.u32(navmesh + 0xe0);
                let key_word = u32::from(e.mem.u16(key));
                e.call(0x0069_46a0, &args![map, key_word, pointer]);
                e.call(0x0045_cec0, &args![data]);
            }
        });
        e.call(0x006b_ec20, &args![this]);
        e.call(0x006b_e6f0, &args![this]);
        let undo = e.mem.u32(base + 8);
        e.mem.set_u32(undo + 8, 3);
        e.call(0x0043_8690, &args![indices]);
    });
    true
}

// Typed from 006bfbe0
/// `BSSimpleArray<BoundsTriangleInfo,1024>` scalar deleting destructor (`RET 4`): the
/// destructor body `006bf6c0`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn bounds_triangle_info_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006b_f6c0, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006bfc10
/// `BSSimpleArray<PortalEdgeSwap,1024>` scalar deleting destructor (`RET 4`): the destructor
/// body `006bf710`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn portal_edge_swap_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006b_f710, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006bfc40
/// Unnamed in the engine map (`thiscall`, `RET 4`; called by
/// `006bf730`): copies `other` into `this` member by member: the 0xC-byte part at +0 and the one
/// at +0xC through `006bc870`, then the byte at +0x18. Returns `this`.
pub fn copy_portal_pair(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(COPY_EDGE_HANDLE, &args![this, other]);
    e.call(
        COPY_EDGE_HANDLE,
        &args![
            this.addr().wrapping_add(0xc),
            other.addr().wrapping_add(0xc)
        ],
    );
    let byte = e.mem.u8(other.addr().wrapping_add(0x18));
    e.mem.set_u8(this.addr().wrapping_add(0x18), byte);
    this
}

// Typed from 006bfc80
/// `BSSimpleArray<NavMeshObstacleVertex *,1024>` scalar deleting destructor (`RET 4`): the
/// destructor body `006bf870`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn vertex_simple_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(VERTEX_SIMPLE_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006bfcb0
/// `BSScrapArray<NavMeshObstacleVertex *,1024>` scalar deleting destructor (`RET 4`): the
/// destructor body `006bf890`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn vertex_scrap_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006b_f890, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006bfce0
/// `BSSimpleArray<NavMeshObstacleEdge *,1024>` scalar deleting destructor (`RET 4`): the
/// destructor body `006bfab0`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn edge_simple_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(EDGE_SIMPLE_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006bfd10
/// `BSScrapArray<NavMeshObstacleEdge *,1024>` scalar deleting destructor (`RET 4`): the
/// destructor body `006bfad0`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn edge_scrap_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006b_fad0, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}
