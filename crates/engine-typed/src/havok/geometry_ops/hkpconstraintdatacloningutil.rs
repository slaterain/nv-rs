use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d858f0
pub fn hkp_constraint_data_cloning_util_clone_if_can_have_motors(e: &mut Engine, data: Ptr) -> Ptr {
    let at = data.addr();
    let kind = e.vcall(at, 0x20, &args![]).u32();
    let (size, construct, motors): (u32, u32, &[u32]) = match kind {
        2 => (0xe0, 0x00cb_9090, &[0xb0][..]),
        6 => (0xd0, 0x00d4_fe80, &[0xac][..]),
        7 => (0x140, 0x00cd_f2f0, &[0xe0, 0xe4, 0xe8][..]),
        _ => return Ptr::NULL,
    };
    let block = allocate_block(e, size);
    let copy: Ptr = e.call(construct, &args![block]).ptr();
    let atoms = copy.addr() + 0x10;
    match kind {
        2 => e
            .call(0x00d8_5a20, &args![atoms, Ptr::<()>::new(at + 0x10)])
            .ptr::<()>(),
        6 => e
            .call(0x00d8_5af0, &args![atoms, Ptr::<()>::new(at + 0x10)])
            .ptr::<()>(),
        _ => e
            .call(0x00d8_5ba0, &args![atoms, Ptr::<()>::new(at + 0x10)])
            .ptr::<()>(),
    };
    let word = e.mem.u32(at + 8);
    e.mem.set_u32(copy.addr() + 8, word);
    for motor_offset in motors {
        let motor = e.mem.u32(copy.addr() + motor_offset);
        if motor != 0 {
            let cloned = e.vcall(motor, 0xc, &args![]).u32();
            e.mem.set_u32(copy.addr() + motor_offset, cloned);
        }
    }
    copy
}
