//! `fallout shared/havok/foislandactivationlistener`'s `hkpIslandActivationListener` scalar
//! deleting destructor: the destructor body (a vtable store) and, with bit 0 of the flags, the
//! object's free.
//!
//! **Threads.** Main: `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::Engine;

/// The class's destructor body (`00624210`): stores the vtable `0104de10` at +0 of `this`.
const DESTRUCTOR: u32 = 0x0062_4210;
/// `00401030(block)`: the game's `operator delete` (cdecl, one argument).
const FREE: u32 = 0x0040_1030;

// Typed from 006241e0
/// `hkpIslandActivationListener::_scalar_deleting_destructor_` (Xbox PDB name, from the engine
/// map): runs the destructor body and, when bit 0 of `flags` is set, frees `this`. Returns
/// `this`.
pub fn island_activation_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR, &engine_core::args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &engine_core::args![this]);
    }
    this
}
