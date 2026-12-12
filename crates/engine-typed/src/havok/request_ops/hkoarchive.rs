use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn write_one(e: &mut Engine, this: Ptr, value: u64, size: i32) {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), value);
        typed_call!(
            FAMILY,
            0x00d6_0600,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
                e, this, slot, size, 1i32
            )
        );
    });
}
// Typed from 00d60900
pub fn hk_oarchive_write16(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 2);
}

// Typed from 00d60920
pub fn hk_oarchive_write16u(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 2);
}

// Typed from 00d60940
pub fn hk_oarchive_write32(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}

// Typed from 00d60960
pub fn hk_oarchive_write32u(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}

// Typed from 00d609a0
pub fn hk_oarchive_write64u(e: &mut Engine, this: Ptr, value: u64) {
    write_one(e, this, value, 8);
}

// Typed from 00d609c0
pub fn hk_oarchive_write_float32(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}
