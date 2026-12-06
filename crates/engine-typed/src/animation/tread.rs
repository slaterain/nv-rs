//! The blend interpolator for tread transforms.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

const VTABLE: u32 = 0x0109_7904;
const CURRENT_LERP: u32 = 0x30;

// Typed from 00a42f80
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x00a3_7170, &args![this]);
}

// Both the factory and CreateClone inline this allocation and construction sequence.
fn allocate(e: &mut Engine) -> Ptr {
    let object = e.call(0x00aa_13e0, &args![0x34u32]).u32();
    if object != 0 {
        e.call(0x00a3_6890, &args![object]);
        e.mem.set_u32(object.wrapping_add(CURRENT_LERP), 0);
        e.mem.set_u32(object, VTABLE);
    }
    Ptr::new(object)
}

// Typed from 00a42f90
pub fn create(e: &mut Engine) -> Ptr {
    allocate(e)
}

// Typed from 00a42ff0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = allocate(e);
    e.call(0x00a3_7510, &args![this, clone, cloning]);
    let lerp = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(CURRENT_LERP)));
    e.mem.set_u32(clone.addr().wrapping_add(CURRENT_LERP), lerp);
    clone
}

// Typed from 00a39100
pub fn supports_transform(e: &mut Engine, _this: Ptr, interpolator: Ptr) -> bool {
    e.vcall(interpolator.addr(), 0xb8, &[]).bool()
}
