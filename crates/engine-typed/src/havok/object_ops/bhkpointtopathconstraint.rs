use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_SIZE: u32 = 0xb0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00d86300
pub fn hk_point_to_path_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    info: u32,
) {
    let (word, saved) = enter_scope(e);
    let data = e.mem.u32(this.addr() + 4);
    let mut target = target;
    if target == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        target = typed_call!(
            FAMILY,
            0x00de_e750,
            crate::havok::vector_ops::hkppointtopathconstraintdata::point_to_path_construct(
                e,
                Ptr::new(block)
            )
        )
        .addr();
    }
    let gain = x87_quiet_bits(e.mem.u32(data + 0x1c));
    e.mem.set_u32(target + 0x1c, gain);
    let flag = e.mem.u8(data + 0x20);
    e.mem.set_u8(target + 0x20, flag);
    for block in 3..11u32 {
        let bytes = e.mem.bytes(data + block * 0x10, 0x10);
        e.mem.write(target + block * 0x10, &bytes);
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(info + 0x10)));
    if scale != 1.0 {
        for block in [0x60, 0xa0] {
            for lane in 0..4 {
                let address = target + block + 4 * lane;
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
        }
    }
    e.call(CINFO_CLONE_DATA, &args![this, target, info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00d86470
pub fn hk_point_to_path_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        let data = typed_call!(
            FAMILY,
            0x00de_e750,
            crate::havok::vector_ops::hkppointtopathconstraintdata::point_to_path_construct(
                e,
                Ptr::new(block)
            )
        )
        .addr();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}
