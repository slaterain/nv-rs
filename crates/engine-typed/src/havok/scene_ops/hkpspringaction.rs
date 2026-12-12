use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_DAMPING: u32 = 0x0101_e2bc;
const DEFAULT_STRENGTH: u32 = 0x0101_3974;
const SPRING_ACTION_VTABLE: u32 = 0x010d_08f4;
// Typed from 00d4d340
pub fn hkp_spring_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    user_data: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00cf_4d80,
        crate::havok::service_ops::hkpbinaryaction::hkp_binary_action_construct(
            e, this, entity_a, entity_b, user_data
        )
    );
    e.mem.set_f32(base + 0x50, 1.0);
    e.mem.set_u32(base, SPRING_ACTION_VTABLE);
    let strength = x87_quiet_bits(e.mem.u32(DEFAULT_STRENGTH));
    e.mem.set_u32(base + 0x54, strength);
    let damping = x87_quiet_bits(e.mem.u32(DEFAULT_DAMPING));
    e.mem.set_u32(base + 0x58, damping);
    e.mem.set_u8(base + 0x5c, 1);
    e.mem.set_u8(base + 0x5d, 1);
    this
}
