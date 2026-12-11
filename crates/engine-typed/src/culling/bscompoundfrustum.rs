//! `BSMain/bscompoundfrustum.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A `BSCompoundFrustum` is a small program of frustum tests. Its operations
//! (`FunctionOp`: `op`, `jp`, `jf`) sit in an array of 12-byte entries; the
//! plane sets they test (`NiFrustumPlanes`, 0x64 bytes each) sit in a second
//! array. `iFreeOp` and `iFreePlane` count the used entries of the two (the
//! arrays' own `iSize` is their constructed size, which the grow helpers
//! keep). After `PrethreadOpList` every test operation carries the index of
//! the next operation to run when it passes (`jp`) and when it fails (`jf`),
//! and `Process` and its two siblings walk the list from `iFirstOp` until
//! they reach an end-of-list pass or fail.
//!
//! Operation codes (`BSCompoundFrustum::BSCFOperator`, Xbox PDB): see the
//! `OP_*` constants. A test operation (`OP_PORTAL`, `OP_OCCLUSION`) is
//! followed by one more entry whose `op` word holds the index of the plane
//! set it tests; the list walkers skip it.
//!
//! The array templates this unit instantiates (`BSSimpleArray` of
//! `NiFrustumPlanes` and of `FunctionOp`) are translated here as well. They
//! reach the allocator through the array's own vtable (slot +4 allocates
//! `count` elements, +8 frees, +0xC reallocates `(block, count)`), exactly as
//! the game does, so the tests put the two vtables in memory.
//!
//! `Clear` (`00c4a9c0`) is shared by both arrays and is called by address
//! ([`ARRAY_CLEAR`]); the unit is complete.
//!
//! C++ exception unwinding frames (constructor, destructor,
//! `_ConstructItems`) are not translated.

use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::{BSSimpleArray, NiPoint3};
use engine_core::units::platform::MEMORY_MANAGER;

// ---------------------------------------------------------------------------
// Constants

/// `BSCompoundFrustum::BSCFOperator` (Xbox PDB): `BSCF_OP_EOL`, the end of
/// the program as written (`PrethreadOpList` appends one).
pub(crate) const OP_END_OF_LIST: i32 = 1;
/// `BSCF_OP_EOLPASS`: the walk ends and the test passes.
pub(crate) const OP_END_PASS: i32 = 2;
/// `BSCF_OP_EOLFAIL`: the walk ends and the test fails.
pub(crate) const OP_END_FAIL: i32 = 3;
/// `BSCF_OP_GROUPINTERSECTION`: opens a group (written by `00c47a00`).
pub(crate) const OP_GROUP_INTERSECTION: i32 = 4;
/// `BSCF_OP_GROUPUNION`: opens a group (written by `StartGroupUnion`).
pub(crate) const OP_GROUP_UNION: i32 = 5;
/// `BSCF_OP_GROUPEND`: closes the innermost group.
pub(crate) const OP_GROUP_END: i32 = 6;
/// `BSCF_OP_PORTAL`: a test operation, followed by its plane set index.
pub(crate) const OP_PORTAL: i32 = 7;
/// `BSCF_OP_OCCLUSION`: a test operation, followed by its plane set index.
pub(crate) const OP_OCCLUSION: i32 = 8;

/// Size of a `NiFrustumPlanes` (six `NiPlane`s and the active-plane mask).
pub(crate) const FRUSTUM_PLANES_SIZE: u32 = 0x64;
/// Size of a `FunctionOp`.
pub(crate) const FUNCTION_OP_SIZE: u32 = 0xc;
/// Mask with the six planes of a `NiFrustumPlanes` active.
const ALL_PLANES_ACTIVE: u32 = 0x3f;

/// `MemoryManager::Deallocate(block)` (Xbox PDB), a method of the singleton
/// at [`MEMORY_MANAGER`].
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

/// `NiPlane::NiPlane_ov4(v0, v1, v2)` (Xbox PDB): the plane through three
/// points; returns `this`.
const NI_PLANE_FROM_POINTS: u32 = 0x00a6_99d0;
/// `NiFrustumPlanes::NiFrustumPlanes()` (Xbox PDB).
const NI_FRUSTUM_PLANES_CONSTRUCT: u32 = 0x0045_c620;

const REMOVE_EMPTY_GROUPS: u32 = 0x00c4_9700;
/// `fabs` (`00ec6cde`), double in, double out.
const FABS: u32 = 0x00ec_6cde;
/// `memset`.
const MEMSET: u32 = 0x00ec_61c0;

/// `MemoryManager::GetThreadScrapHeap()`, `ScrapHeap::Allocate(size,
/// alignment)` and `ScrapHeap::Deallocate(block)` (Xbox PDB).
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
/// The alignment the scrap arrays pass to `ScrapHeap::Allocate`.
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// `BSOcclusionPlane` methods (Xbox PDB names where the map has them):
/// `GetFrustumPlanes(x, y, z, out)`, `GetVertices(out)`,
/// `GetJoinedPlaneType()`, `WithinFrustum(planes, flag, x, y, z)`,
/// `WithinFrustumFullTest(planes)`, and the two unnamed siblings
/// `00c344c0(planes, position)` and `00c347d0(planes)`.
const OCCLUSION_GET_FRUSTUM_PLANES: u32 = 0x00c3_3870;
const OCCLUSION_GET_VERTICES: u32 = 0x00c3_5c10;
const OCCLUSION_GET_JOINED_PLANE_TYPE: u32 = 0x00c3_5980;
const OCCLUSION_WITHIN_FRUSTUM: u32 = 0x00c3_3cf0;
const OCCLUSION_WITHIN_FRUSTUM_FULL_TEST: u32 = 0x00c3_4350;
const OCCLUSION_TEST_AGAINST_VIEW: u32 = 0x00c3_44c0;
const OCCLUSION_TEST_PLANES: u32 = 0x00c3_47d0;
/// `00b5aa00`: four flag bytes of an occlusion plane (+0xE6 to +0xE9) packed
/// into a 4-bit value, a bit set for each byte that is zero.
const OCCLUSION_FLAG_BITS: u32 = 0x00b5_aa00;

/// A debug-message routine (`005b5e40(text)`), called with the address of
/// the text.
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
/// `"BSCompoundFrustum : prethreading an effectively empty op list"`.
const EMPTY_OP_LIST_TEXT: u32 = 0x010c_1e44;

/// The camera position the occlusion code reads (three `float`s).
const VIEW_POSITION_GLOBAL: u32 = 0x011f_426c;

/// `5.0` (`double`): how far from the view position the portal's plane has
/// to be for its planes to stay active.
const DISTANCE_TOLERANCE: u32 = 0x0102_0998;

// ---------------------------------------------------------------------------
// Layouts

crate::image! {
    /// `NiFrustumPlanes` (Xbox PDB), 0x64 bytes: six `NiPlane`s, then the
    /// mask of the active planes.
    pub struct NiFrustumPlanes / NiFrustumPlanesImage: 0x64 {
0x0 reserved_0: [u8; 96],
0x60 m_uiActivePlanes: u32,
}

    /// `BSCompoundFrustum::FunctionOp` (Xbox PDB), 0xC bytes.
    pub struct FunctionOp / FunctionOpImage: 0x0c {
0x00 op: i32,
0x04 jp: i32,
0x08 jf: i32,
}

    /// `BSCompoundFrustum` (Xbox PDB), 0xA4 bytes. It has no vtable.
    pub struct BSCompoundFrustum / BSCompoundFrustumImage: 0xa4 {
0x00 bPrethreaded: bool,
0x1 reserved_1: [u8; 3],
0x04 kPlanes: Inline<BSSimpleArray> = [u8; 16],
0x14 kFunctionOperators: Inline<BSSimpleArray> = [u8; 16],
0x24 iFreePlane: i32,
0x28 iFreeOp: i32,
0x2C iFirstOp: i32,
0x30 kViewFrustum: Inline<NiFrustumPlanes> = [u8; 100],
0x94 kViewPosition: Inline<NiPoint3> = [u8; 12],
0xA0 bSkipViewFrustum: bool,
0xa1 reserved_a1: [u8; 3],
}
}

type Frustum = Ptr<BSCompoundFrustum>;
type Array = Ptr<BSSimpleArray>;

/// The array functions this unit calls inside its own code, by address: the culling family has native
/// versions of them (`engine_typed::culling::compound_arrays`), which a plain call would skip.
mod by_address {
    use super::Array;
    use engine_core::prelude::*;

    pub(super) fn planes_set_size(e: &mut Engine, this: Array, count: u32, shrink: bool) {
        e.call(0x00c4_a070, &args![this, count, shrink]);
    }

    pub(super) fn ops_set_size(e: &mut Engine, this: Array, count: u32, shrink: bool) {
        e.call(0x00c4_a1e0, &args![this, count, shrink]);
    }

    pub(super) fn planes_array_destroy(e: &mut Engine, this: Array) {
        e.call(0x00c4_a840, &args![this]);
    }

    pub(super) fn ops_array_destroy(e: &mut Engine, this: Array) {
        e.call(0x00c4_a8e0, &args![this]);
    }
}

// ---------------------------------------------------------------------------
// Helpers

fn planes_array(this: Frustum) -> Array {
    this.at(BSCompoundFrustum::kPlanes)
}

fn ops_array(this: Frustum) -> Array {
    this.at(BSCompoundFrustum::kFunctionOperators)
}

fn view_position(this: Frustum) -> Ptr<NiPoint3> {
    this.at(BSCompoundFrustum::kViewPosition)
}

fn view_frustum(this: Frustum) -> Ptr<NiFrustumPlanes> {
    this.at(BSCompoundFrustum::kViewFrustum)
}

/// The three `float` words of the view position, as the stack arguments the
/// occlusion plane methods take them in.
fn view_position_words(e: &Engine, this: Frustum) -> [u32; 3] {
    let at = view_position(this).addr();
    [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
}

/// Address of operation `index` (12-byte entries from the array's buffer).
fn op_address(e: &Engine, this: Frustum, index: i32) -> u32 {
    e.get(ops_array(this), BSSimpleArray::pBuffer)
        .wrapping_add((index as u32).wrapping_mul(FUNCTION_OP_SIZE))
}

fn op_code(e: &Engine, this: Frustum, index: i32) -> i32 {
    e.mem.i32(op_address(e, this, index))
}

fn set_op_code(e: &mut Engine, this: Frustum, index: i32, value: i32) {
    let at = op_address(e, this, index);
    e.mem.set_i32(at, value);
}

fn op_jump_pass(e: &Engine, this: Frustum, index: i32) -> i32 {
    e.mem.i32(op_address(e, this, index) + 4)
}

fn op_jump_fail(e: &Engine, this: Frustum, index: i32) -> i32 {
    e.mem.i32(op_address(e, this, index) + 8)
}

fn set_op_jump_pass(e: &mut Engine, this: Frustum, index: i32, value: i32) {
    let at = op_address(e, this, index) + 4;
    e.mem.set_i32(at, value);
}

fn set_op_jump_fail(e: &mut Engine, this: Frustum, index: i32, value: i32) {
    let at = op_address(e, this, index) + 8;
    e.mem.set_i32(at, value);
}

/// Appends an operation word at `iFreeOp` and advances `iFreeOp`.
fn append_op(e: &mut Engine, this: Frustum, value: i32) {
    let at = e.get(this, BSCompoundFrustum::iFreeOp);
    set_op_code(e, this, at, value);
    e.set(this, BSCompoundFrustum::iFreeOp, at.wrapping_add(1));
}

/// Address of plane set `index` (0x64-byte entries from the array's buffer).
fn plane_address(e: &Engine, this: Frustum, index: i32) -> u32 {
    e.get(planes_array(this), BSSimpleArray::pBuffer)
        .wrapping_add((index as u32).wrapping_mul(FRUSTUM_PLANES_SIZE))
}

/// Grows the operation array when `count` more entries would not leave it
/// room: `if (reserved <= iFreeOp + count) SetSize(reserved + grow, true)`.
fn ensure_op_room(e: &mut Engine, this: Frustum, count: i32, grow: i32) {
    let reserved = e.get(ops_array(this), BSSimpleArray::iReservedSize) as i32;
    let free = e.get(this, BSCompoundFrustum::iFreeOp);
    if reserved <= free.wrapping_add(count) {
        by_address::ops_set_size(e, ops_array(this), reserved.wrapping_add(grow) as u32, true);
    }
}

/// The same for the plane set array.
fn ensure_plane_room(e: &mut Engine, this: Frustum, count: i32, grow: i32) {
    let reserved = e.get(planes_array(this), BSSimpleArray::iReservedSize) as i32;
    let free = e.get(this, BSCompoundFrustum::iFreePlane);
    if reserved <= free.wrapping_add(count) {
        by_address::planes_set_size(
            e,
            planes_array(this),
            reserved.wrapping_add(grow) as u32,
            true,
        );
    }
}

/// `rep movsd` of one `NiFrustumPlanes` (25 words).
fn copy_frustum_planes(e: &mut Engine, from: u32, to: u32) {
    let bytes = e.mem.bytes(from, FRUSTUM_PLANES_SIZE);
    e.mem.write(to, &bytes);
}

/// `MemoryManager::GetThreadScrapHeap()` of the singleton.
fn thread_scrap_heap(e: &mut Engine) -> u32 {
    e.call(GET_THREAD_SCRAP_HEAP, &args![MEMORY_MANAGER]).u32()
}

/// `ScrapHeap::Allocate(size, alignment)` with the scrap arrays' alignment.
fn scrap_allocate(e: &mut Engine, heap: u32, size: u32) -> u32 {
    let alignment: u32 = e.global(SCRAP_ALIGNMENT);
    e.call(SCRAP_HEAP_ALLOCATE, &args![heap, size, alignment])
        .u32()
}

/// Reads word `index` of a scrap array of 32-bit entries.
fn scrap_word(e: &Engine, array: u32, index: i32) -> u32 {
    e.mem
        .u32(array.wrapping_add((index as u32).wrapping_mul(4)))
}

fn set_scrap_word(e: &mut Engine, array: u32, index: i32, value: u32) {
    e.mem
        .set_u32(array.wrapping_add((index as u32).wrapping_mul(4)), value);
}

/// The walk the three test functions share: from `iFirstOp`, runs `test`
/// on every test operation's plane set (address) and follows `jp` when it
/// passes and `jf` otherwise (any other operation counts as a fail), until
/// an end-of-list pass or fail; returns whether it ended in a pass.
fn walk_ops(
    e: &mut Engine,
    this: Frustum,
    test: &mut dyn FnMut(&mut Engine, i32, u32) -> bool,
) -> bool {
    let mut index = e.get(this, BSCompoundFrustum::iFirstOp);
    loop {
        let op = op_code(e, this, index);
        if op == OP_END_PASS || op == OP_END_FAIL {
            break;
        }
        let mut passed = false;
        if op == OP_PORTAL || op == OP_OCCLUSION {
            let plane_set = op_code(e, this, index.wrapping_add(1));
            let planes = plane_address(e, this, plane_set);
            passed = test(e, op, planes);
        }
        index = if passed {
            op_jump_pass(e, this, index)
        } else {
            op_jump_fail(e, this, index)
        };
    }
    op_code(e, this, index) == OP_END_PASS
}

// ---------------------------------------------------------------------------
// BSCompoundFrustum

// Typed from 00c47b50
/// Appends an `OP_PORTAL` test for an occlusion `plane` (the portal): the
/// operation, the index of a new plane set filled by
/// `BSOcclusionPlane::GetFrustumPlanes`, and, when the plane through the
/// portal's first three vertices lies more than 5.0 (a global) from the view
/// position, all six planes of the new set active (otherwise none). The
/// second stack word is never read.
pub fn fn_00c47b50(e: &mut Engine, this: Frustum, plane: Ptr, _unused_1: u32) {
    ensure_op_room(e, this, 2, 10);
    ensure_plane_room(e, this, 1, 4);
    e.with_stack(0x30 + 0x10, |e, scratch| {
        let vertices = scratch.addr();
        let portal_plane = vertices + 0x30;
        e.call(OCCLUSION_GET_VERTICES, &args![plane, vertices]);
        e.call(
            NI_PLANE_FROM_POINTS,
            &args![portal_plane, vertices, vertices + 12, vertices + 24],
        );
        append_op(e, this, OP_PORTAL);
        let free_plane = e.get(this, BSCompoundFrustum::iFreePlane);
        append_op(e, this, free_plane);
        let position = view_position_words(e, this);
        let planes = plane_address(e, this, free_plane);
        e.call(
            OCCLUSION_GET_FRUSTUM_PLANES,
            &args![plane, position[0], position[1], position[2], planes],
        );
        let dot = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, portal_plane, view_position(this))
        )
        .into_ret()
        .f64();
        let constant = e.mem.f32(portal_plane + 12);
        // `FSUB` in extended precision, stored as a `float`.
        let distance = crate::native::to_float(dot - f64::from(constant));
        let magnitude = crate::native::to_float(e.call(FABS, &args![f64::from(distance)]).f64());
        let tolerance: f64 = e.global(DISTANCE_TOLERANCE);
        let mask = if magnitude as f64 > tolerance {
            ALL_PLANES_ACTIVE
        } else {
            0
        };
        e.mem.set_u32(planes + 0x60, mask);
        e.set(this, BSCompoundFrustum::iFreePlane, free_plane + 1);
    });
}

// Typed from 00c47d20
/// `BSCompoundFrustum::AddOcclusionPlane` (Xbox PDB): appends the tests for
/// an occlusion `plane`. `GetJoinedPlaneType` and the plane's joined plane
/// (a pointer in the slots at +0xEC, +0xF0, +0xF4, +0xF8 that the type and
/// the slots' contents select) decide the form:
///
/// - the joined plane's +0x40 is not 1, or the view position is on a
///   different side of the planes through the two planes' vertices, or there
///   is no joined plane: one `OP_OCCLUSION` test with a new plane set;
/// - otherwise, for type 0: the same single test; for type 1: an
///   intersection group with a test of the plane, a union of the joined
///   plane's and the plane's second tests, and the joined plane's test
///   (four new plane sets and 12 operations in all), the planes shared by
///   neighbouring tests made inactive.
pub fn bs_compound_frustum_add_occlusion_plane(e: &mut Engine, this: Frustum, plane: Ptr) {
    let plane_start = plane.addr();
    let joined_type = e.call(OCCLUSION_GET_JOINED_PLANE_TYPE, &args![plane]).i32();
    let joined: u32 = if joined_type == 1 {
        let slot = if e.mem.u32(plane_start + 0xf0) == 0 {
            3
        } else {
            1
        };
        e.mem.u32(plane_start + 0xec + slot * 4)
    } else {
        let slot = if e.mem.u32(plane_start + 0xec) != 0 {
            0
        } else {
            2
        };
        e.mem.u32(plane_start + 0xec + slot * 4)
    };

    let mut same_side = false;
    if joined != 0 {
        let position = view_position_words(e, this);
        let position_address = view_position(this).addr();
        same_side = e.with_stack(FRUSTUM_PLANES_SIZE + 0x30 + 0x10 + 0x10, |e, scratch| {
            let frustum = scratch.addr();
            let vertices = frustum + FRUSTUM_PLANES_SIZE;
            let first_plane = vertices + 0x30;
            let second_plane = first_plane + 0x10;
            e.call(NI_FRUSTUM_PLANES_CONSTRUCT, &args![frustum]);
            e.call(
                OCCLUSION_GET_FRUSTUM_PLANES,
                &args![plane, position[0], position[1], position[2], frustum],
            );
            e.call(OCCLUSION_GET_VERTICES, &args![plane, vertices]);
            e.call(
                NI_PLANE_FROM_POINTS,
                &args![first_plane, vertices, vertices + 12, vertices + 24],
            );
            let first_side = typed_call!(
                leaf::FAMILY,
                0x0049_da80,
                leaf::plane_side(e, first_plane, position_address)
            )
            .into_ret()
            .i32();
            e.call(
                OCCLUSION_GET_FRUSTUM_PLANES,
                &args![joined, position[0], position[1], position[2], frustum],
            );
            e.call(OCCLUSION_GET_VERTICES, &args![joined, vertices]);
            let made = e
                .call(
                    NI_PLANE_FROM_POINTS,
                    &args![second_plane, vertices, vertices + 12, vertices + 24],
                )
                .u32();
            // The plane the call returns is copied over the first one.
            let copy = e.mem.bytes(made, 0x10);
            e.mem.write(first_plane, &copy);
            let second_side = typed_call!(
                leaf::FAMILY,
                0x0049_da80,
                leaf::plane_side(e, first_plane, position_address)
            )
            .into_ret()
            .i32();
            first_side == second_side
        });
    }

    let joined_accepts = joined == 0 || e.mem.i32(joined + 0x40) == 1;
    if joined_accepts && same_side {
        if joined_type == 0 {
            add_single_occlusion_test(e, this, plane);
        } else if joined_type == 1 {
            ensure_op_room(e, this, 0xc, 0xc);
            ensure_plane_room(e, this, 4, 4);
            let first = e.get(this, BSCompoundFrustum::iFreePlane);
            for (op, plane_set) in [
                (OP_GROUP_INTERSECTION, None),
                (OP_OCCLUSION, Some(first)),
                (OP_OCCLUSION, Some(first + 1)),
                (OP_GROUP_UNION, None),
                (OP_OCCLUSION, Some(first + 2)),
                (OP_OCCLUSION, Some(first + 3)),
                (OP_GROUP_END, None),
                (OP_GROUP_END, None),
            ] {
                append_op(e, this, op);
                if let Some(plane_set) = plane_set {
                    append_op(e, this, plane_set);
                }
            }
            let position = view_position_words(e, this);
            let own_sets = [first, first + 2];
            for set in own_sets {
                let planes = plane_address(e, this, set);
                e.call(
                    OCCLUSION_GET_FRUSTUM_PLANES,
                    &args![plane, position[0], position[1], position[2], planes],
                );
            }
            // Which of the six planes of set 2 goes inactive depends on
            // which of the joined plane's slots (+0xF0) was used.
            let slot_first = e.mem.u32(plane_start + 0xf0) == 0;
            let shift_own: u32 = if slot_first { 3 } else { 2 };
            let planes = plane_address(e, this, first + 2);
            let mask = e.mem.u32(planes + 0x60);
            e.mem.set_u32(planes + 0x60, !(1u32 << shift_own) & mask);
            let slot: u32 = if slot_first { 3 } else { 1 };
            let joined_plane = e.mem.u32(plane_start + 0xec + slot * 4);
            let joined_sets = [first + 1, first + 3];
            for set in joined_sets {
                let planes = plane_address(e, this, set);
                e.call(
                    OCCLUSION_GET_FRUSTUM_PLANES,
                    &args![joined_plane, position[0], position[1], position[2], planes],
                );
            }
            let shift_joined = if slot_first {
                u32::from(shift_own == 4) + 4
            } else {
                u32::from(shift_own == 2) + 2
            };
            let planes = plane_address(e, this, first + 3);
            let mask = e.mem.u32(planes + 0x60);
            e.mem.set_u32(planes + 0x60, !(1u32 << shift_joined) & mask);
            e.set(this, BSCompoundFrustum::iFreePlane, first + 4);
        }
    } else {
        add_single_occlusion_test(e, this, plane);
    }
}

/// The one-test form of `AddOcclusionPlane`: room for 2 operations and a
/// plane set, `OP_OCCLUSION` and the set's index, the set filled from
/// `plane`.
fn add_single_occlusion_test(e: &mut Engine, this: Frustum, plane: Ptr) {
    ensure_op_room(e, this, 2, 10);
    ensure_plane_room(e, this, 1, 4);
    append_op(e, this, OP_OCCLUSION);
    let free_plane = e.get(this, BSCompoundFrustum::iFreePlane);
    append_op(e, this, free_plane);
    let position = view_position_words(e, this);
    let planes = plane_address(e, this, free_plane);
    e.call(
        OCCLUSION_GET_FRUSTUM_PLANES,
        &args![plane, position[0], position[1], position[2], planes],
    );
    e.set(this, BSCompoundFrustum::iFreePlane, free_plane + 1);
}

// Typed from 00c48db0
/// `BSCompoundFrustum::BuildForPortal` (Xbox PDB): builds this frustum from
/// `source` for the occlusion plane `portal`. Operations are copied one by
/// one; for every test operation (`OP_PORTAL` or `OP_OCCLUSION`) the plane
/// set is copied too, its operation entry records `iFreePlane`, and, when
/// `portal` passes `WithinFrustumFullTest` on the set and `00b5aa00(portal)`
/// is 0xF, the copied set has no active planes. Ends with the operation
/// count of `source` and `RemoveEmptyGroups`.
///
/// The copied plane set lands at the same index it had in `source` (the
/// code subtracts two locals that are always zero).
pub fn bs_compound_frustum_build_for_portal(
    e: &mut Engine,
    this: Frustum,
    source: Frustum,
    portal: Ptr,
) {
    let op_count = e.get(source, BSCompoundFrustum::iFreeOp);
    by_address::ops_set_size(e, ops_array(this), op_count as u32, true);
    let source_planes = e.get(source, BSCompoundFrustum::iFreePlane);
    by_address::planes_set_size(e, planes_array(this), source_planes as u32, true);
    let mut index = 0;
    while index < op_count {
        let op = op_code(e, source, index);
        if (OP_PORTAL..=OP_OCCLUSION).contains(&op) {
            let source_set = op_code(e, source, index + 1);
            let from = plane_address(e, source, source_set);
            let inside = e
                .call(OCCLUSION_WITHIN_FRUSTUM_FULL_TEST, &args![portal, from])
                .bool();
            set_op_code(e, this, index, op);
            let free_op = e.get(this, BSCompoundFrustum::iFreeOp);
            e.set(this, BSCompoundFrustum::iFreeOp, free_op.wrapping_add(1));
            let free_plane = e.get(this, BSCompoundFrustum::iFreePlane);
            set_op_code(e, this, index + 1, free_plane);
            let free_op = e.get(this, BSCompoundFrustum::iFreeOp);
            e.set(this, BSCompoundFrustum::iFreeOp, free_op.wrapping_add(1));
            let from = plane_address(e, source, source_set);
            let to = plane_address(e, this, source_set);
            copy_frustum_planes(e, from, to);
            e.set(
                this,
                BSCompoundFrustum::iFreePlane,
                free_plane.wrapping_add(1),
            );
            if inside && e.call(OCCLUSION_FLAG_BITS, &args![portal]).u32() == 0xf {
                let to = plane_address(e, this, source_set);
                e.mem.set_u32(to + 0x60, 0);
            }
            index += 1;
        } else {
            set_op_code(e, this, index, op);
            let free_op = e.get(this, BSCompoundFrustum::iFreeOp);
            e.set(this, BSCompoundFrustum::iFreeOp, free_op.wrapping_add(1));
        }
        index += 1;
    }
    e.set(this, BSCompoundFrustum::iFreeOp, op_count);
    e.call(REMOVE_EMPTY_GROUPS, &args![this]);
}

// Typed from 00c493a0
/// Like `Process`, for a `target` object whose pointer at +0xC is an object
/// with two virtual tests taking a plane set (slot +0x9C for the view
/// frustum and for `OP_PORTAL`; slot +0xA0, inverted, for `OP_OCCLUSION`).
/// True when the walk ends in an end-of-list pass.
pub fn fn_00c493a0(e: &mut Engine, this: Frustum, target: Ptr) -> bool {
    let tester = e.mem.u32(target.addr() + 0xc);
    let mut result = true;
    if !e.get(this, BSCompoundFrustum::bSkipViewFrustum) {
        result = e.vcall(tester, 0x9c, &args![view_frustum(this)]).bool();
    }
    if result && e.get(this, BSCompoundFrustum::iFreeOp) > 0 {
        result = walk_ops(e, this, &mut |e, op, planes| {
            let tester = e.mem.u32(target.addr() + 0xc);
            if op == OP_PORTAL {
                e.vcall(tester, 0x9c, &args![planes]).bool()
            } else {
                !e.vcall(tester, 0xa0, &args![planes]).bool()
            }
        });
    }
    result
}

// Typed from 00c49560
/// Like `Process`, testing an occlusion `plane` instead of a bound: against
/// the view frustum with `00c344c0(plane; view frustum, view position)`,
/// `OP_PORTAL` with `WithinFrustum(planes, 0, camera position globals)` and
/// `OP_OCCLUSION` with the inverse of `00c347d0`. True when the walk ends in
/// an end-of-list pass.
pub fn fn_00c49560(e: &mut Engine, this: Frustum, plane: Ptr) -> bool {
    let mut result = true;
    if !e.get(this, BSCompoundFrustum::bSkipViewFrustum) {
        result = e
            .call(
                OCCLUSION_TEST_AGAINST_VIEW,
                &args![plane, view_frustum(this), view_position(this)],
            )
            .bool();
    }
    if result && e.get(this, BSCompoundFrustum::iFreeOp) > 0 {
        result = walk_ops(e, this, &mut |e, op, planes| {
            if op == OP_PORTAL {
                let x: u32 = e.global(VIEW_POSITION_GLOBAL);
                let y: u32 = e.global(VIEW_POSITION_GLOBAL + 4);
                let z: u32 = e.global(VIEW_POSITION_GLOBAL + 8);
                e.call(
                    OCCLUSION_WITHIN_FRUSTUM,
                    &args![plane, planes, 0u32, x, y, z],
                )
                .bool()
            } else {
                !e.call(OCCLUSION_TEST_PLANES, &args![plane, planes]).bool()
            }
        });
    }
    result
}

// Typed from 00c49850
/// `BSCompoundFrustum::PrethreadOpList` (Xbox PDB): fills in the `jp` and
/// `jf` jump targets of the operation list so the walkers can follow them.
/// Does nothing but set `bPrethreaded` when it already is or the list is
/// empty.
///
/// Three operation words are appended past `iFreeOp` (`OP_END_OF_LIST`,
/// pass, fail; `iFreeOp` is not advanced, so they are the targets the
/// jumps use). Three scrap-heap word arrays of `iFreeOp / 2` entries track
/// the groups: the kind of each open group, the end of each closed group,
/// and a running group id. Pass one finds where every group ends and stops
/// (with `iFreeOp` set to 0 and `bPrethreaded` still clear) if an
/// `OP_END_OF_LIST` shows up inside a group; pass two writes the targets,
/// remembering the first test operation as `iFirstOp`; with no test
/// operation at all it reports through the debug message routine and
/// stores `iFirstOp = iFreeOp + 1`; pass three shortens every test
/// operation's jumps over operations that are not tests or ends. Those two
/// early exits leave the scrap arrays allocated, as the game does.
pub fn bs_compound_frustum_prethread_op_list(e: &mut Engine, this: Frustum) {
    if e.get(this, BSCompoundFrustum::bPrethreaded) || e.get(this, BSCompoundFrustum::iFreeOp) <= 0
    {
        e.set(this, BSCompoundFrustum::bPrethreaded, true);
        return;
    }
    let end_pass_index = e.get(this, BSCompoundFrustum::iFreeOp).wrapping_add(1);
    let end_fail_index = e.get(this, BSCompoundFrustum::iFreeOp).wrapping_add(2);
    ensure_op_room(e, this, 3, 10);
    let free_op = e.get(this, BSCompoundFrustum::iFreeOp);
    set_op_code(e, this, free_op, OP_END_OF_LIST);
    set_op_code(e, this, free_op + 1, OP_END_PASS);
    set_op_code(e, this, free_op + 2, OP_END_FAIL);

    let slots = free_op / 2;
    let heap = thread_scrap_heap(e);
    let kinds = scrap_allocate(e, heap, (slots as u32) << 2);
    e.mem.set_u32(kinds, 0);
    let mut depth: i32 = 0;
    let mut next_group = 1u32;
    let group_ends = scrap_allocate(e, heap, (slots as u32) << 2);
    let group_ids = scrap_allocate(e, heap, (slots as u32) << 2);

    // Pass one: where every group ends.
    let mut index = 0;
    while index < e.get(this, BSCompoundFrustum::iFreeOp).wrapping_add(1) {
        match op_code(e, this, index) {
            OP_END_OF_LIST => {
                e.mem.set_u32(group_ends, index as u32);
                if depth != 0 {
                    e.set(this, BSCompoundFrustum::iFreeOp, 0);
                    return;
                }
            }
            OP_GROUP_INTERSECTION | OP_GROUP_UNION => {
                depth += 1;
                set_scrap_word(e, kinds, depth, next_group);
                next_group += 1;
            }
            OP_GROUP_END => {
                let group = scrap_word(e, kinds, depth) as i32;
                set_scrap_word(e, group_ends, group, index as u32);
                depth -= 1;
            }
            OP_PORTAL | OP_OCCLUSION => index += 1,
            _ => {}
        }
        index += 1;
    }

    // Pass two: the jump targets.
    e.call(MEMSET, &args![kinds, 0u32, (slots as u32) << 2]);
    e.mem.set_u32(kinds, 0);
    e.mem.set_u32(group_ids, 0);
    depth = 1;
    next_group = 1;
    let mut found_test = false;
    let mut index = 0;
    while index < e.get(this, BSCompoundFrustum::iFreeOp).wrapping_add(1) {
        match op_code(e, this, index) {
            OP_END_OF_LIST => {
                set_op_jump_pass(e, this, index, end_pass_index);
                set_op_jump_fail(e, this, index, end_fail_index);
            }
            OP_GROUP_INTERSECTION | OP_GROUP_UNION => {
                let op = op_code(e, this, index);
                set_scrap_word(e, kinds, depth, op as u32);
                set_scrap_word(e, group_ids, depth, next_group);
                next_group += 1;
                set_op_jump_pass(e, this, index, index + 1);
                set_op_jump_fail(e, this, index, index + 1);
                depth += 1;
            }
            OP_GROUP_END => {
                depth -= 1;
                let kind = scrap_word(e, kinds, depth - 1) as i32;
                let group = scrap_word(e, group_ids, depth - 1) as i32;
                let group_end = scrap_word(e, group_ends, group) as i32;
                if kind == 0 {
                    set_op_jump_pass(e, this, index, index + 1);
                    set_op_jump_fail(e, this, index, index + 1);
                } else if kind == OP_GROUP_INTERSECTION {
                    set_op_jump_pass(e, this, index, index + 1);
                    set_op_jump_fail(e, this, index, group_end);
                } else if kind == OP_GROUP_UNION {
                    set_op_jump_pass(e, this, index, group_end);
                    set_op_jump_fail(e, this, index, index + 1);
                }
            }
            OP_PORTAL | OP_OCCLUSION => {
                if !found_test {
                    e.set(this, BSCompoundFrustum::iFirstOp, index);
                    found_test = true;
                }
                let kind = scrap_word(e, kinds, depth - 1) as i32;
                let group = scrap_word(e, group_ids, depth - 1) as i32;
                let group_end = scrap_word(e, group_ends, group) as i32;
                let free_op = e.get(this, BSCompoundFrustum::iFreeOp);
                if kind == 0 {
                    set_op_jump_pass(e, this, index, free_op);
                    set_op_jump_fail(e, this, index, free_op);
                } else if kind == OP_GROUP_INTERSECTION {
                    set_op_jump_pass(e, this, index, index + 2);
                    set_op_jump_fail(e, this, index, group_end);
                } else if kind == OP_GROUP_UNION {
                    set_op_jump_pass(e, this, index, group_end);
                    set_op_jump_fail(e, this, index, index + 2);
                }
                index += 1;
            }
            _ => {}
        }
        index += 1;
    }

    if !found_test {
        e.call(DEBUG_MESSAGE, &args![EMPTY_OP_LIST_TEXT]);
        e.set(this, BSCompoundFrustum::iFirstOp, end_pass_index);
        e.set(this, BSCompoundFrustum::bPrethreaded, true);
        return;
    }

    // Pass three: shorten the test operations' jumps.
    let mut index = e.get(this, BSCompoundFrustum::iFirstOp);
    while index < e.get(this, BSCompoundFrustum::iFreeOp) {
        let op = op_code(e, this, index);
        if (OP_PORTAL..=OP_OCCLUSION).contains(&op) {
            loop {
                let target = op_jump_pass(e, this, index);
                let target_op = op_code(e, this, target);
                if matches!(
                    target_op,
                    OP_PORTAL | OP_OCCLUSION | OP_END_PASS | OP_END_FAIL
                ) {
                    break;
                }
                let next = op_jump_pass(e, this, target);
                set_op_jump_pass(e, this, index, next);
            }
            loop {
                let target = op_jump_fail(e, this, index);
                let target_op = op_code(e, this, target);
                if matches!(
                    target_op,
                    OP_PORTAL | OP_OCCLUSION | OP_END_PASS | OP_END_FAIL
                ) {
                    break;
                }
                let next = op_jump_fail(e, this, target);
                set_op_jump_fail(e, this, index, next);
            }
            index += 1;
        }
        index += 1;
    }
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, kinds]);
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, group_ends]);
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, group_ids]);
    e.set(this, BSCompoundFrustum::bPrethreaded, true);
}

// ---------------------------------------------------------------------------
// BSSimpleArray<NiFrustumPlanes, 1024> and BSSimpleArray<FunctionOp, 1024>

// Typed from 00c4a960
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_scalar_deleting_destructor_`
/// (Xbox PDB): runs the destructor and, when bit 0 of `flags` is set, gives
/// the object itself back to the memory manager. Returns `this`.
pub fn bs_simple_array_ni_frustum_planes_scalar_deleting_destructor(
    e: &mut Engine,
    this: Array,
    flags: u32,
) -> u32 {
    by_address::planes_array_destroy(e, this);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this.addr()
}

// Typed from 00c4a990
/// `BSSimpleArray<BSCompoundFrustum::FunctionOp, 1024>::_scalar_deleting_destructor_`
/// (Xbox PDB): runs the destructor and, when bit 0 of `flags` is set, gives
/// the object itself back to the memory manager. Returns `this`.
pub fn bs_simple_array_function_op_scalar_deleting_destructor(
    e: &mut Engine,
    this: Array,
    flags: u32,
) -> u32 {
    by_address::ops_array_destroy(e, this);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this.addr()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_7b50, fn_00c47b50(Ptr<BSCompoundFrustum>, Ptr, u32)),
        entry!(
            0x00c4_7d20,
            bs_compound_frustum_add_occlusion_plane(Ptr<BSCompoundFrustum>, Ptr)
        ),
        entry!(
            0x00c4_8db0,
            bs_compound_frustum_build_for_portal(
                Ptr<BSCompoundFrustum>,
                Ptr<BSCompoundFrustum>,
                Ptr,
            )
        ),
        entry!(
            0x00c4_93a0,
            fn_00c493a0(Ptr<BSCompoundFrustum>, Ptr) -> bool
        ),
        entry!(
            0x00c4_9560,
            fn_00c49560(Ptr<BSCompoundFrustum>, Ptr) -> bool
        ),
        entry!(
            0x00c4_9850,
            bs_compound_frustum_prethread_op_list(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_a960,
            bs_simple_array_ni_frustum_planes_scalar_deleting_destructor(
                Ptr<BSSimpleArray>,
                u32,
            ) -> u32
        ),
        entry!(
            0x00c4_a990,
            bs_simple_array_function_op_scalar_deleting_destructor(Ptr<BSSimpleArray>, u32) -> u32
        ),
    ]
}
