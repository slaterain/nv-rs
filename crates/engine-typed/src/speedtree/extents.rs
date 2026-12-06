//! Extents unions and point inclusion, the 4x4 identity matrix, and the owner of three arrays and a vector.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, Engine};

use super::branch::OPERATOR_DELETE;

const SCALAR_DELETING_VTABLE: u32 = 0x010a_31fc;
const CVEC_CONSTRUCT: u32 = 0x00b3_c470;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
const EXTENTS_INITIAL_MINIMUM: u32 = 0x0101_6970;
const EXTENTS_INITIAL_MAXIMUM: u32 = 0x0101_5f5c;
const DEFAULT_FIELD_28: u32 = 0x0101_6248;
const DEFAULT_FIELD_2C: u32 = 0x0101_6264;
const DEFAULT_FIELD_30: u32 = 0x0103_0ff0;
const MEMBER_VECTOR_CONSTRUCT: u32 = 0x00b3_d830;

/// Copies the twelve words of an extents box from `source` to `dest` (`REP MOVSD`).
fn copy_extents(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..12u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

/// `FLD dword [from]; FSTP dword [to]`.
fn quiet_copy(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// Stores the `010a31fc` vtable at the start of the object (identified from the code;
/// `fastcall`; the class is unconfirmed).
// Typed from 00b3c910
pub fn construct_vtable(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCALAR_DELETING_VTABLE);
}

/// The extents box constructor (identified from the code; `fastcall`): constructs the minimum
/// point (`+0`) and the maximum point (`+0x18`) as `CVec`s (`00b3c470`) and resets the box
/// (`00b3cc30`). Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b3c930
pub fn construct_box(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(CVEC_CONSTRUCT, &args![this]);
    e.call(CVEC_CONSTRUCT, &args![this.addr() + 0x18]);
    typed_call!(FAMILY, 0x00b3_cc30, reset_box(e, this));
    this
}

/// The union of two extents boxes (identified from the code; `thiscall`: a result box and the
/// other box): copies `this` to a local, lowers its minimum (`+0`, `+4`, `+8`) to the other's
/// where the other's is smaller and raises its maximum (`+0x18`, `+0x1C`, `+0x20`) where the
/// other's is larger (ordered compares; a NaN never updates; the values copied through the
/// x87 stack), copies the local over the result box and runs the empty destructors of its two
/// points. Returns the result box.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b3c9a0
pub fn union_boxes(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    e.with_stack(0x30, |e, local| {
        copy_extents(e, local.addr(), this.addr());
        for axis in 0..3u32 {
            let other_minimum = x87_load32(e.mem.u32(other.addr() + 4 * axis));
            let own_minimum = x87_load32(e.mem.u32(this.addr() + 4 * axis));
            if own_minimum > other_minimum {
                quiet_copy(e, local.addr() + 4 * axis, other.addr() + 4 * axis);
            }
            let other_maximum = x87_load32(e.mem.u32(other.addr() + 0x18 + 4 * axis));
            let own_maximum = x87_load32(e.mem.u32(this.addr() + 0x18 + 4 * axis));
            if own_maximum < other_maximum {
                quiet_copy(
                    e,
                    local.addr() + 0x18 + 4 * axis,
                    other.addr() + 0x18 + 4 * axis,
                );
            }
        }
        copy_extents(e, out.addr(), local.addr());
        e.call(TRIVIAL_DESTRUCTOR, &args![local.addr() + 0x18]);
        e.call(TRIVIAL_DESTRUCTOR, &args![local]);
    });
    out
}

/// The growth of an extents box by one point (identified from the code; `thiscall`: a result
/// box and the point's three floats): the union of `00b3c9a0` with a box that is just the
/// point, in the exe's order (the three minimum compares, then the three maximum compares); the
/// result is copied over the result box and the empty destructors of the local's two points
/// run. Returns the result box.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b3caa0
pub fn include_point(e: &mut Engine, this: Ptr, out: Ptr, point: Ptr) -> Ptr {
    e.with_stack(0x30, |e, local| {
        copy_extents(e, local.addr(), this.addr());
        for axis in 0..3u32 {
            let value = x87_load32(e.mem.u32(point.addr() + 4 * axis));
            let minimum = x87_load32(e.mem.u32(local.addr() + 4 * axis));
            if minimum > value {
                quiet_copy(e, local.addr() + 4 * axis, point.addr() + 4 * axis);
            }
        }
        for axis in 0..3u32 {
            let value = x87_load32(e.mem.u32(point.addr() + 4 * axis));
            let maximum = x87_load32(e.mem.u32(local.addr() + 0x18 + 4 * axis));
            if maximum < value {
                quiet_copy(e, local.addr() + 0x18 + 4 * axis, point.addr() + 4 * axis);
            }
        }
        copy_extents(e, out.addr(), local.addr());
        e.call(TRIVIAL_DESTRUCTOR, &args![local.addr() + 0x18]);
        e.call(TRIVIAL_DESTRUCTOR, &args![local]);
    });
    out
}

/// Resets an extents box (identified from the code; `fastcall`): the minimum's three floats
/// (`+0`, `+4`, `+8`) get the float at `01016970` and the maximum's (`+0x18`, `+0x1C`, `+0x20`)
/// the float at `01015f5c`, each copied through the x87 stack (stored `+8`, `+4`, `+0`, then
/// `+0x20`, `+0x1C`, `+0x18`).
// Typed from 00b3cc30
pub fn reset_box(e: &mut Engine, this: Ptr) {
    for offset in [8u32, 4, 0] {
        quiet_copy(e, this.addr() + offset, EXTENTS_INITIAL_MINIMUM);
    }
    for offset in [8u32, 4, 0] {
        quiet_copy(e, this.addr() + 0x18 + offset, EXTENTS_INITIAL_MAXIMUM);
    }
}

/// The constructor of the 4x4 matrix (identified from the code; `fastcall`): makes it the identity
/// (`00b3ccd0`). Returns `this`.
// Typed from 00b3ccb0
pub fn construct_matrix(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00b3_ccd0, identity(e, this));
    this
}

/// Sets the 4x4 matrix at `this` to the identity (identified from the code; `fastcall`): sixteen
/// floats, 1.0 on the diagonal and 0.0 elsewhere.
// Typed from 00b3ccd0
pub fn identity(e: &mut Engine, this: Ptr) {
    for index in 0..16u32 {
        let value: f32 = if index % 5 == 0 { 1.0 } else { 0.0 };
        e.mem.set_f32(this.addr() + 4 * index, value);
    }
}

/// The constructor of a class with a `std::vector` at `+0x10` (identified from the code; class
/// unconfirmed; `fastcall`): sets the byte at `+0` to 1, the float at `+4` to 1.0, `+0xC` to 2,
/// constructs the vector at `+0x10` (`00b3d830`), copies the floats at `01016248`, `01016264`
/// and `01030ff0` (through the x87 stack) to `+0x28`, `+0x2C` and `+0x30`, sets `+0x34` to 1,
/// `+0x40` to 3, `+0x44` to 4 and clears `+0x48`, `+0x4C`, `+0x50` and `+0x54`. Returns `this`.
// Typed from 00b3cd60
pub fn construct_owner(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u8(base, 1);
    e.mem.set_f32(base + 4, 1.0);
    e.mem.set_u32(base + 0x0C, 2);
    e.call(MEMBER_VECTOR_CONSTRUCT, &args![base + 0x10]);
    quiet_copy(e, base + 0x28, DEFAULT_FIELD_28);
    quiet_copy(e, base + 0x2C, DEFAULT_FIELD_2C);
    quiet_copy(e, base + 0x30, DEFAULT_FIELD_30);
    e.mem.set_u32(base + 0x34, 1);
    e.mem.set_u32(base + 0x40, 3);
    e.mem.set_u32(base + 0x44, 4);
    for offset in [0x48u32, 0x4C, 0x50, 0x54] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

/// The destructor of the class `00b3cd60` builds (identified from the code; `fastcall`): frees
/// the array at `+0x54` (and clears it), when `+0x4C` is set frees each of its `+0x44` entries
/// and the array itself (and clears it), frees the array at `+0x50` (and clears it), destructs
/// the vector at `+0x10` (`00b3db50`) and frees its first word's block.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b3ce30
pub fn destroy_owner(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let block = e.mem.u32(base + 0x54);
    e.call(OPERATOR_DELETE, &args![block]);
    e.mem.set_u32(base + 0x54, 0);
    if e.mem.u32(base + 0x4C) != 0 {
        let mut index: i32 = 0;
        while index < e.mem.i32(base + 0x44) {
            let entry = e.mem.u32(
                e.mem
                    .u32(base + 0x4C)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            e.call(OPERATOR_DELETE, &args![entry]);
            index += 1;
        }
        let array = e.mem.u32(base + 0x4C);
        e.call(OPERATOR_DELETE, &args![array]);
        e.mem.set_u32(base + 0x4C, 0);
    }
    let block = e.mem.u32(base + 0x50);
    e.call(OPERATOR_DELETE, &args![block]);
    e.mem.set_u32(base + 0x50, 0);
    typed_call!(
        FAMILY,
        0x00b3_db50,
        super::texture_vectors::tidy(e, Ptr::new(base + 0x10))
    );
    let proxy = e.mem.u32(base + 0x10);
    e.call(OPERATOR_DELETE, &args![proxy]);
}
