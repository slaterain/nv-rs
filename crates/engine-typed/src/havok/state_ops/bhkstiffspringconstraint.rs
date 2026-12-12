use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_SIZE: u32 = 0x50;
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
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn mulps_lane(dest: u32, source: u32) -> u32 {
    let quiet_bit = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet_bit
    } else if f32::from_bits(source).is_nan() {
        source | quiet_bit
    } else {
        (f32::from_bits(dest) * f32::from_bits(source)).to_bits()
    }
}
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
fn stream_transfer(e: &mut Engine, io: u32, offset: u32, buffer: u32, size: u32, counted: bool) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}
// Typed from 00cc59c0
pub fn hk_stiff_spring_constraint_cinfo_clone_data(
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
        target = typed_call!(FAMILY,0x00d4_f0f0, crate::havok::sdk::hkpstiffspringconstraintdata::hkp_stiff_spring_constraint_data_construct(e, Ptr::new(block))).addr();
    }
    for block in [0x20, 0x30] {
        let bytes = e.mem.bytes(data + block, 0x10);
        e.mem.write(target + block, &bytes);
    }
    let bits = x87_quiet_bits(e.mem.u32(data + 0x44));
    e.mem.set_u32(target + 0x44, bits);
    let scale = x87_quiet_bits(e.mem.u32(info + 0x10));
    if f32::from_bits(scale) != 1.0 {
        for offset in (0x20..0x40).step_by(4) {
            let lane = e.mem.u32(target + offset);
            e.mem.set_u32(target + offset, mulps_lane(scale, lane));
        }
    }
    e.call(CINFO_CLONE_DATA, &args![this, target, info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc5ae0
pub fn hk_stiff_spring_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        let data = typed_call!(FAMILY,0x00d4_f0f0, crate::havok::sdk::hkpstiffspringconstraintdata::hkp_stiff_spring_constraint_data_construct(e, Ptr::new(block))).addr();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00cc5dd0
pub fn hk_stiff_spring_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x10), (0x30, 0x10), (0x44, 4)] {
        let io = e.mem.u32(stream + 0x250);
        stream_transfer(e, io, 0xc, data + offset, size, true);
    }
}
