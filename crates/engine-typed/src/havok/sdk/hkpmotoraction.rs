use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4d7f0
pub fn hkp_motor_action_clone(
    e: &mut Engine,
    this: Ptr,
    first_array: Ptr,
    second_array: Ptr,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(first_array.addr() + 4) != 1 || e.mem.u32(second_array.addr() + 4) != 0 {
        return 0;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let clone = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(clone + 4, 0x40);
    let elements = e.mem.u32(first_array.addr());
    let entity = e.mem.u32(elements);
    let target = x87_quiet_bits(e.mem.u32(base + 0x30));
    let gain = x87_quiet_bits(e.mem.u32(base + 0x34));
    let result = e
        .call(
            0x00d4_d720,
            &args![clone, entity, base + 0x20, target, gain],
        )
        .u32();
    let enabled = e.mem.u8(base + 0x38);
    e.mem.set_u8(result + 0x38, enabled);
    let user_data = e.mem.u32(base + 0x10);
    e.mem.set_u32(result + 0x10, user_data);
    result
}
