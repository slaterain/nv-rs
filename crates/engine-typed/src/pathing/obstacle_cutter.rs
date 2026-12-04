//! The obstacle cutter of `run_006bc8e0`: its preparation (`006bc8e0`, storing the mesh and undo
//! data and reserving the mesh's vertex and triangle arrays) and adding an obstacle's footprint to
//! it (`006bd040`: the four corners turned by the obstacle's matrix and moved by its translation,
//! each made a cutter vertex, each side a kind-1 edge, the long edges given the height index and
//! the obstacle).

use super::layout::NavMesh;
use super::{navmesh, navsearch, point, triangle, FAMILY};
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
            navsearch::quantize_scaled(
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
                point::add(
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
                triangle::add_vertex(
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
                navmesh::vertex_point(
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
                navmesh::vertex_point(
                    e,
                    Ptr::<()>::new(navmesh).cast::<NavMesh>(),
                    crate::geometry::low_half(second_index)
                )
            )
            .addr();
            let vector = typed_call!(
                FAMILY,
                0x0043_9ef0,
                point::subtract(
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
                point::length_xy_squared(e, Ptr::<()>::new(vector).cast::<NiPoint3>())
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

#[path = "obstacle_cutter_ops.rs"]
mod ops;
pub use ops::*;
