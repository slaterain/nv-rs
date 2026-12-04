//! The cover objects of `pathfind`: the `PathingCoverLocation` constructors and destructor, the
//! `CombatCoverSearchInfo` constructor, the `CombatCoverLocation` scalar deleting destructor, the
//! open-edge count of a navmesh triangle, a holder comparison, a triangle-record assignment, the
//! avoid-node array setter and the `NiPointer` assignment it uses.
//!
//! No float maths: the one float moved (the time stamp's `-FLT_MAX`) is a load and a sign flip.

use super::layout::{CombatCoverLocation, PathingCoverLocation};
use super::pathfind_cover::combat_cover_location_destruct;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The vtable a `PathingCoverLocation` constructor installs (`0106cbc0`).
const PATHING_COVER_LOCATION_VTABLE: u32 = 0x0106_cbc0;
/// The zero vector at `011f426c` (three words).
const ZERO_VECTOR: u32 = 0x011f_426c;
/// `float` `FLT_MAX`: `006d32e0` stores its negation as the time stamp.
const FLOAT_MAXIMUM: u32 = 0x0106_cb30;
/// `ECX` = time stamp, stack (value): stores the value (`CombatTimeStamp` constructor).
const TIME_STAMP_CONSTRUCT: u32 = 0x0043_5de0;
/// `ECX` = array: constructs the `BSSimpleArray<PathingCoverLocation>`.
const COVER_LOCATION_ARRAY_CONSTRUCT: u32 = 0x006d_ae60;
/// `PathingLocation`'s constructor.
const LOCATION_CONSTRUCT: u32 = 0x006d_cbb0;
/// `PathingLocation`'s destructor.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `PathingLocation`'s constructor from a point, navmesh info and triangle.
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
/// `cdecl (block)`: frees a block from the allocator.
const MEMORY_FREE: u32 = 0x0040_1030;

/// The triangle list of a navmesh: a `BSSimpleArray` at +0x38.
const TRIANGLES: u32 = 0x38;
/// Element `index` of a triangle array (`00558dd0`).
const TRIANGLE_RECORD_ARRAY_ELEMENT: u32 = 0x0055_8dd0;
/// Whether a triangle edge has a neighbour (`0068f200`).
const TRIANGLE_HAS_NEIGHBOUR: u32 = 0x0068_f200;
/// The triangle reference assignment (`0069a690`).
const TRIANGLE_REFERENCE_ASSIGN: u32 = 0x0069_a690;
/// Whether the first words of two holders differ (`00631820`).
const HOLDER_DIFFERS: u32 = 0x0063_1820;
/// The reference counter release (`00401970`).
const REFERENCE_RELEASE: u32 = 0x0040_1970;
/// The reference counter add (`0040f6e0`).
const REFERENCE_ADD: u32 = 0x0040_f6e0;

// Typed from 006d32c0
/// `PathingCoverLocation` destructor: destroys the `PathingLocation` base.
pub fn cover_location_destruct(e: &mut Engine, this: Ptr<PathingCoverLocation>) {
    e.call(LOCATION_DESTRUCT, &args![this]);
}

// Typed from 006d3200
/// `PathingCoverLocation` constructor: the `PathingLocation` constructor, the derived vtable
/// (`0106cbc0`) and three default-constructed points at +0x28, +0x34 and +0x40. Returns `this`.
pub fn cover_location_new(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
) -> Ptr<PathingCoverLocation> {
    e.call(LOCATION_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), PATHING_COVER_LOCATION_VTABLE);
    for offset in [0x28u32, 0x34, 0x40] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Typed from 006d32e0
/// `CombatCoverSearchInfo` constructor: the zero vector in `TargetLocation` and `Center`, radius
/// 0, the time stamp set to `-FLT_MAX` (`00435de0`), the cover location array constructed
/// (`006dae60`), the key, state and flag cleared. Returns `this`.
pub fn combat_cover_search_info_new(e: &mut Engine, this: Ptr) -> Ptr {
    for i in 0..3u32 {
        let v = e.mem.u32(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(this.addr() + 4 * i, v);
    }
    for i in 0..3u32 {
        let v = e.mem.u32(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(this.addr() + 0xc + 4 * i, v);
    }
    e.mem.set_f32(this.addr() + 0x18, 0.0);
    let maximum = e.global::<f32>(FLOAT_MAXIMUM);
    e.call(TIME_STAMP_CONSTRUCT, &args![this.addr() + 0x1c, -maximum]);
    e.call(COVER_LOCATION_ARRAY_CONSTRUCT, &args![this.addr() + 0x20]);
    e.mem.set_u32(this.addr() + 0x30, 0);
    e.mem.set_u32(this.addr() + 0x34, 0);
    e.mem.set_u8(this.addr() + 0x38, 0);
    this
}

// Typed from 006d3370
/// `CombatCoverLocation` scalar deleting destructor: runs `006d33a0` and frees the block when bit
/// 0 of `flags` is set. Returns `this`.
pub fn combat_cover_location_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr<CombatCoverLocation>,
    flags: u32,
) -> Ptr<CombatCoverLocation> {
    typed_call!(FAMILY, 0x006d_33a0, combat_cover_location_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006d6e50
/// `PathingCoverLocation` constructor at a navmesh point: the `PathingLocation` constructor for a
/// position, navmesh info and triangle (`006dd010`), the derived vtable (`0106cbc0`) and three
/// default-constructed points at +0x28, +0x34 and +0x40. Returns `this`.
pub fn cover_location_new_at(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    position: u32,
    info: u32,
    triangle: u16,
) -> Ptr<PathingCoverLocation> {
    e.call(
        LOCATION_CONSTRUCT_FROM_MESH_POINT,
        &args![this, position, info, triangle],
    );
    e.mem.set_u32(this.addr(), PATHING_COVER_LOCATION_VTABLE);
    for offset in [0x28u32, 0x34, 0x40] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Typed from 006d8910
/// How many of the three edges of triangle `triangle` of a navmesh have a neighbouring triangle
/// (`u16` neighbour other than `0xffff`).
pub fn open_edge_count(e: &mut Engine, this: Ptr, triangle: u16) -> u8 {
    let mut count = 0u8;
    for edge in 0..3u32 {
        let record = e
            .call(
                TRIANGLE_RECORD_ARRAY_ELEMENT,
                &args![this.addr() + TRIANGLES, triangle as u32],
            )
            .u32();
        if e.call(TRIANGLE_HAS_NEIGHBOUR, &args![record, edge]).bool() {
            count += 1;
        }
    }
    count
}

// Typed from 006d7a20
/// Whether the first words of two `NiPointer` holders differ: `00631820` with `other`.
pub fn holder_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(HOLDER_DIFFERS, &args![this, other]).bool()
}

// Typed from 006d4ce0
/// Assigns a triangle record: the reference (`0069a690`), then the `u16` at +8 and the byte at +10
/// (the three edge marks). Returns `this`.
pub fn assign_triangle_record(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(TRIANGLE_REFERENCE_ASSIGN, &args![this, other]);
    let marks = e.mem.u16(other.addr() + 8);
    e.mem.set_u16(this.addr() + 8, marks);
    let mark = e.mem.u8(other.addr() + 10);
    e.mem.set_u8(this.addr() + 10, mark);
    this
}

// Typed from 006d61e0
/// Passes `argument` to `006dadb0` on the member at this + 0x94 (the `spAvoidNodeArray` of a
/// request).
pub fn set_avoid_node_array(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x006d_adb0,
        avoid_node_array_assign(e, Ptr::new(this.addr() + 0x94), argument)
    );
}

// Typed from 006dadb0
/// `NiPointer::operator=` for the `PathingAvoidNodeArray` slot: when `array` differs from the
/// pointer held, releases the old object (the reference counter word at +0x10 of the pointee) and
/// takes a reference on the new one. Returns `this`.
pub fn avoid_node_array_assign(e: &mut Engine, this: Ptr, array: u32) -> Ptr {
    let old = e.mem.u32(this.addr());
    if old != array {
        if old != 0 {
            e.call(REFERENCE_RELEASE, &args![old + 0x10]);
        }
        e.mem.set_u32(this.addr(), array);
        if array != 0 {
            e.call(REFERENCE_ADD, &args![array + 0x10]);
        }
    }
    this
}
