//! `hkpCharacterContext`'s deleting destructor: the base destructor, then the block's return
//! to the memory router's allocator with the size kept at `+4` when bit 0 of the flags is set.

use super::agents;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The base destructor of the class (`00ca95e0`, by address in the translation too).
const BASE_DESTRUCTOR: u32 = 0x00ca_95e0;

// Typed from 00ca9810
/// Deleting destructor: runs the base destructor (`0x00ca_95e0`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(BASE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
