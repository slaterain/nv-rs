//! `bhkRigidBody`'s position and rotation getters (`GetPosition`, `GetRotation`, the vtable's +0xd4
//! and +0xd8), which the collision family's world-data update and the actors' bone updates read for
//! every moving body each frame. A `bhkRigidBody` holds its Havok `hkpRigidBody` at +8, whose
//! position is at +0x120 and rotation quaternion at +0x160.

use engine_core::ptr::Ptr;
use engine_core::Engine;

/// The shared zero vector (`01267e30`) and the default rotation (`012683b0`) a body without a Havok
/// body answers.
const NO_POSITION: u32 = 0x0126_7e30;
const NO_ROTATION: u32 = 0x0126_83b0;

/// The 16 bytes at `offset` of the Havok body (or at `fallback` without one, or without `this`)
/// copied to `out`, which it answers.
fn copy(e: &mut Engine, this: Ptr, offset: u32, out: Ptr, fallback: u32) -> Ptr {
    let body = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr().wrapping_add(8))
    };
    let from = if body == 0 {
        fallback
    } else {
        body.wrapping_add(offset)
    };
    for word in 0..4u32 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(out.addr().wrapping_add(4 * word), value);
    }
    out
}

// Typed from 00c8d0f0
/// `bhkRigidBody::GetPosition` (Xbox PDB's `_ov2`; `thiscall(this, &out)`): the Havok body's
/// position (+0x120), or the zero vector at `01267e30` without one, copied to `out`; answers `out`.
pub fn position(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x120, out, NO_POSITION)
}

// Typed from 00c8d130
/// `bhkRigidBody::GetRotation` (Xbox PDB's `_ov2`; `thiscall(this, &out)`): the Havok body's
/// rotation (+0x160), or the default rotation at `012683b0` without one, copied to `out`; answers
/// `out`.
pub fn rotation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x160, out, NO_ROTATION)
}
