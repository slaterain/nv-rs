//! `TeleportPath` and its two arrays (the `teleportpath` unit of `fallout shared/pathfinding`):
//! the constructor, destructor, `Clear`, `ComputeLength`, the `BSSimpleArray<ParentSpaceNode>`
//! and `<TeleportLink>` constructors, destructors, allocation, initialization and scalar
//! deleting destructors, and the folded `CopyTo` body.

use super::layout::{SimpleArray, TeleportPath};
use super::{navmesh, point, pov_search, search, FAMILY};
use crate::culling::layout::NiPoint3;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// The `BSSimpleArray<ParentSpaceNode,1024>` vtable (`0106d974`) and the
/// `BSSimpleArray<TeleportLink,1024>` one (`0106d988`).
const SPACES_VTABLE: u32 = 0x0106_d974;
const DOORS_VTABLE: u32 = 0x0106_d988;
/// `006dbcf0` (`thiscall(array, buffer, count)`, `RET 8`): constructs `count` `TeleportLink`s.
const DOORS_CONSTRUCT_ELEMENTS: u32 = 0x006d_bcf0;
/// `operator new` (`00401000`, cdecl `(size)`) and `operator delete` (`00401030`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `0069cfe0` (thiscall `(target, source)`, `RET 4`).
const DOOR_ARRAY_SET_SIZE: u32 = 0x0069_cfe0;
/// `0076b610` (`thiscall`): whether the array is empty; `00558dd0`, `006a1420` and `006cedb0`
/// (`thiscall`): the address of an element, of the first and of the last.
const IS_EMPTY: u32 = 0x0076_b610;
const FIRST_ELEMENT: u32 = 0x006a_1420;
const LAST_ELEMENT: u32 = 0x006c_edb0;
/// The door reference's virtual slot +0x1F4: its position.
const REFERENCE_POSITION_SLOT: u32 = 0x1f4;
/// `-1.0` (`float`): the length of a path without spaces (`01012054`).
const NO_PATH_LENGTH: u32 = 0x0101_2054;

/// Releases the array at `array` (`008454f0` with 1).
fn release_array(e: &mut Engine, array: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, Ptr::new(array), 1)
    );
}

/// `00457990` on `a - b` (through `00439ef0` into the local `diff`).
fn distance(e: &mut Engine, a: u32, b: u32, diff: Ptr) -> f64 {
    let diff = typed_call!(
        FAMILY,
        0x0043_9ef0,
        point::subtract(
            e,
            Ptr::<NiPoint3>::new(a),
            diff.cast(),
            Ptr::<NiPoint3>::new(b)
        )
    );
    typed_call!(FAMILY, 0x0045_7990, point::length(e, diff)) as f64
}

// Typed from 006f48b0
/// `TeleportPath::TeleportPath` (Xbox PDB): constructs both arrays (`006f4b10`, `006f4b60`) and
/// the start and end points (`006815c0`). Returns `this` (`thiscall(this) -> this`).
pub fn teleport_path_new(e: &mut Engine, this: Ptr<TeleportPath>) -> Ptr<TeleportPath> {
    typed_call!(FAMILY, 0x006f_4b10, spaces_array_new(e, this.cast()));
    typed_call!(
        FAMILY,
        0x006f_4b60,
        doors_array_new(e, this.byte_add(0x10).cast())
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x20).addr())
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x2c).addr())
    );
    this
}

// Typed from 006f4930
/// `TeleportPath::~TeleportPath` (Xbox PDB): destroys `Doors` (`006f4b90`), then `Spaces`
/// (`006f4b40`) (`thiscall(this)`).
pub fn teleport_path_dtor(e: &mut Engine, this: Ptr<TeleportPath>) {
    typed_call!(
        FAMILY,
        0x006f_4b90,
        doors_array_dtor(e, this.byte_add(0x10).cast())
    );
    typed_call!(FAMILY, 0x006f_4b40, spaces_array_dtor(e, this.cast()));
}

// Typed from 006f4990
/// `TeleportPath::Clear` (Xbox PDB): `008454f0(array, 1)` on `Spaces`, then on `Doors`
/// (`thiscall(this)`).
pub fn teleport_path_clear(e: &mut Engine, this: Ptr<TeleportPath>) {
    release_array(e, this.addr());
    release_array(e, this.addr() + 0x10);
}

// Typed from 006f49c0
/// `TeleportPath::ComputeLength` (Xbox PDB): the path's length in `ST0`. -1.0 (`01012054`)
/// without spaces; without doors the distance from `Start` to `End`; otherwise the sum, kept
/// in a `float`, of the distances from `Start` to the first door's position (virtual slot
/// +0x1F4), from each door's position to the previous door's `DoorTeleportLocation`, and from
/// `End` to the last door's `DoorTeleportLocation` (`thiscall(this) -> f64`).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the sum in a float.
pub fn teleport_path_compute_length(e: &mut Engine, this: Ptr<TeleportPath>) -> f64 {
    let doors = this.addr() + 0x10;
    let start = this.addr() + 0x20;
    let end = this.addr() + 0x2c;
    if e.call(IS_EMPTY, &args![this]).bool() {
        return x87_quiet(e.global::<f32>(NO_PATH_LENGTH)) as f64;
    }
    e.with_stack(0x30, |e, locals| {
        if e.call(IS_EMPTY, &args![doors]).bool() {
            return distance(e, end, start, locals);
        }
        let mut total = 0.0f32;
        let first = typed_call!(
            FAMILY,
            FIRST_ELEMENT,
            pov_search::first_triangle(e, Ptr::new(doors))
        );
        let door = e.mem.u32(first);
        let position = e.vcall(door, REFERENCE_POSITION_SLOT, &args![]).u32();
        let length = distance(e, position, start, locals.byte_add(0xc));
        total = (length + total as f64) as f32;
        let mut i = 1u32;
        while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) {
            let link = typed_call!(
                FAMILY,
                0x0055_8dd0,
                navmesh::triangle_at(e, Ptr::<SimpleArray>::new(doors), i)
            )
            .addr();
            let door = e.mem.u32(link);
            let previous = typed_call!(
                FAMILY,
                0x0055_8dd0,
                navmesh::triangle_at(e, Ptr::<SimpleArray>::new(doors), i - 1)
            )
            .addr();
            let position = e.vcall(door, REFERENCE_POSITION_SLOT, &args![]).u32();
            let teleport = previous + 4;
            let length = distance(e, position, teleport, locals.byte_add(0x18));
            total = (length + total as f64) as f32;
            i += 1;
        }
        let last = e.call(LAST_ELEMENT, &args![doors]).u32();
        let teleport = last + 4;
        let length = distance(e, end, teleport, locals.byte_add(0x24));
        total = (length + total as f64) as f32;
        total as f64
    })
}

// Typed from 006f4b10
/// The `BSSimpleArray<ParentSpaceNode,1024>` constructor: the vtable `0106d974`, then
/// `006b3f40(this, 0, 0)` (`thiscall(this) -> this`).
pub fn spaces_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, SPACES_VTABLE);
    typed_call!(FAMILY, 0x006b_3f40, search::init_nodes(e, this, 0, 0));
    this
}

// Typed from 006f4b40
/// The `BSSimpleArray<ParentSpaceNode,1024>` destructor: the vtable `0106d974`, then
/// `008454f0(this, 1)` (`thiscall(this)`).
pub fn spaces_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, SPACES_VTABLE);
    release_array(e, this.addr());
}

// Typed from 006f4b60
/// The `BSSimpleArray<TeleportLink,1024>` constructor: the vtable `0106d988`, then the empty
/// initialization (`006f4c40(this, 0, 0)`) (`thiscall(this) -> this`).
pub fn doors_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, DOORS_VTABLE);
    typed_call!(FAMILY, 0x006f_4c40, doors_init(e, this, 0, 0));
    this
}

// Typed from 006f4b90
/// The `BSSimpleArray<TeleportLink,1024>` destructor: the vtable `0106d988`, then
/// `008454f0(this, 1)` (`thiscall(this)`).
pub fn doors_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, DOORS_VTABLE);
    release_array(e, this.addr());
}

// Typed from 006f4bb0
/// The `TeleportLink` array's allocation (vtable slot +4): `operator new(count * 0x10)`
/// (`thiscall(this, count) -> ...`; `this` never read).
pub fn doors_allocate_4bb0(e: &mut Engine, _this: Ptr, count: u32) -> Ptr {
    e.call(OPERATOR_NEW, &args![count << 4]).ptr()
}

// Typed from 006f4be0
/// The `BSSimpleArray<ParentSpaceNode,1024>` scalar deleting destructor: the destructor
/// (`006f4b40`), then `operator delete` when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn spaces_delete_4be0(e: &mut Engine, this: Ptr<SimpleArray>, flags: u32) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006f_4b40, spaces_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006f4c10
/// The `BSSimpleArray<TeleportLink,1024>` scalar deleting destructor: the destructor
/// (`006f4b90`), then `operator delete` when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn doors_delete_4c10(e: &mut Engine, this: Ptr<SimpleArray>, flags: u32) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006f_4b90, doors_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006f4c40
/// Initializes the `TeleportLink` array (`thiscall(this, capacity, count)`, `RET 8`): clears
/// buffer, size and capacity; reserves `max(capacity, count)` elements through vtable slot +4
/// when that is not 0; when `count` is not 0, constructs that many (`006dbcf0(this, buffer,
/// count)`) and sets the size to it.
pub fn doors_init(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let reserved = capacity.max(count);
    if reserved != 0 {
        let buffer = e.vcall(this.addr(), 4, &args![reserved]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, reserved);
    }
    if count != 0 {
        let buffer = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            DOORS_CONSTRUCT_ELEMENTS,
            search::construct_16s(e, this.cast(), buffer, count)
        );
        e.set(this, SimpleArray::size, count);
    }
}

// Typed from 009d9ee0
/// Named `BSSimpleArray<ParentSpaceNode,1024>::CopyTo<1024>` in the engine map, but the body
/// (shared by identical-code folding) is `0069cfe0(target, this + 0xB4)` (`thiscall(this,
/// target)`).
pub fn copy_to_9d9ee0(e: &mut Engine, this: Ptr, target: Ptr) {
    e.call(DOOR_ARRAY_SET_SIZE, &args![target, this.addr() + 0xb4]);
}
