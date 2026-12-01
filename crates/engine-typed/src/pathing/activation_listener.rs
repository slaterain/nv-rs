//! The `hkpEntityActivationListener` interface (the `run_006c00d0` unit of `fallout
//! shared/pathfinding`): the constructor that stores the interface's vtable, the destructor
//! body that re-stores it, the forwarder to that body, and the two scalar deleting destructors
//! that free the object through `operator delete` when bit 0 of `flags` is set.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `hkpEntityActivationListener` vtable (its RTTI locator names
/// `.?AVhkpEntityActivationListener@@`).
const ENTITY_ACTIVATION_LISTENER_VTABLE: u32 = 0x0106_c3c4;
/// The game's `operator delete` (`00401030`, cdecl, the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 006c0100
/// The `hkpEntityActivationListener` constructor: stores the interface's vtable at `+0` and
/// answers `this`.
pub fn activation_listener_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem
        .set_u32(this.addr(), ENTITY_ACTIVATION_LISTENER_VTABLE);
    this
}

// Typed from 006c0150
/// The `hkpEntityActivationListener` destructor body: stores the interface's vtable at `+0`.
pub fn activation_listener_destructor(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr(), ENTITY_ACTIVATION_LISTENER_VTABLE);
}

// Typed from 006c0170
/// A forwarder: hands `this` to the destructor body `006c0150` and returns nothing.
pub fn activation_listener_forwarder(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006c_0150, activation_listener_destructor(e, this));
}

// Typed from 006c00d0
/// The scalar deleting destructor (`thiscall`, `RET 4`): the forwarder `006c0170`, then the object
/// freed (`00401030`) when bit 0 of `flags` is set; answers `this`.
pub fn deleting_destructor_00d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_0170, activation_listener_forwarder(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006c0120
/// The scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `006c0150`, then
/// the object freed (`00401030`) when bit 0 of `flags` is set; answers `this`.
pub fn deleting_destructor_0120(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_0150, activation_listener_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
