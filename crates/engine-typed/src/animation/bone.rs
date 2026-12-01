//! What a bone's transform controller writes into the bone for every bone it moves, every frame:
//! the bone's local translation and scale (`NiAVObject`, +0x58 and +0x64), and a rotation matrix's
//! columns (`NiQuaternion::ToRotation` fills the bone's +0x34 with three); and the float's absolute
//! value the scale's setter takes.

use super::FAMILY;
use crate::pathing;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{typed_call, Engine};

/// The bone's local translation (+0x58, three floats) and scale (+0x64).
const LOCAL_TRANSLATE: u32 = 0x58;
const LOCAL_SCALE: u32 = 0x64;

// Typed from 004b4660
/// A matrix column set from three floats (`thiscall(matrix, column, x, y, z)`, the matrix nine
/// floats by rows): `x`, `y`, `z` through `FLD`/`FSTP` (a signalling NaN is stored quiet) into
/// `column` of rows 0, 1 and 2.
pub fn set_column(e: &mut Engine, this: Ptr, column: u32, x: f32, y: f32, z: f32) {
    let base = this.addr().wrapping_add(column.wrapping_mul(4));
    for (row, value) in (0u32..).zip([x, y, z]) {
        e.mem.set_u32(
            base.wrapping_add(0xc * row),
            x87_quiet_bits(value.to_bits()),
        );
    }
}

// Typed from 00440460
/// The bone's local translation set (`thiscall(object, point)`, no name in the engine map): the
/// point's three words copied to +0x58.
pub fn set_translate(e: &mut Engine, this: Ptr, point: Ptr) {
    for i in 0..3u32 {
        let word = e.mem.u32(point.addr().wrapping_add(4 * i));
        e.mem
            .set_u32(this.addr().wrapping_add(LOCAL_TRANSLATE + 4 * i), word);
    }
}

// Typed from 00408820
/// A float's absolute value (`cdecl(value)`): the value through `FLD`/`FSTP` handed to `00408840`
/// (the pathing family's, which calls the C runtime's `fabs`); its result in `ST0`.
pub fn abs_of(e: &mut Engine, value: f32) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x0040_8840,
        pathing::point::abs(e, x87_quiet(value))
    )
}

// Typed from 00440490
/// The bone's local scale set (`thiscall(object, scale)`, no name in the engine map): the absolute
/// value of the scale ([`abs_of`]) stored as a float at +0x64.
pub fn set_scale(e: &mut Engine, this: Ptr, scale: f32) {
    let value = typed_call!(FAMILY, 0x0040_8820, abs_of(e, x87_quiet(scale)));
    e.mem.set_u32(
        this.addr().wrapping_add(LOCAL_SCALE),
        x87_quiet_bits(value.to_bits()),
    );
}
