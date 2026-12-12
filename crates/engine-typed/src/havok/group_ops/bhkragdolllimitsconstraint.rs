use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
fn transfer(e: &mut Engine, stream: u32, file_slot: u32, function: u32, buffer: u32, size: u32) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}
const CONSTRAINT_CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
// Typed from 00cc61f0
pub fn hk_ragdoll_limits_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONSTRAINT_CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for offset in [0x20u32, 0x50] {
        let file = e.mem.u32(stream.addr() + 0x24c);
        let read = e.mem.u32(file + 8);
        let count = e
            .call(read, &args![file, data + offset, 0x30u32, 0u32, 0u32])
            .u32();
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(count));
    }
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x20)));
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x50)));
    }
    for offset in [0xa0u32, 0xb0, 0xb4, 0x88, 0x8c] {
        transfer(e, stream.addr(), 0x24c, 8, data + offset, 4);
    }
}

// Typed from 00cc63e0
pub fn hk_ragdoll_limits_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONSTRAINT_CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x20)));
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x50)));
    }
    transfer(e, stream.addr(), 0x250, 0xc, data + 0x20, 0x30);
    transfer(e, stream.addr(), 0x250, 0xc, data + 0x50, 0x30);
    for offset in [0xa0u32, 0xb0, 0xb4, 0x88, 0x8c] {
        transfer(e, stream.addr(), 0x250, 0xc, data + offset, 4);
    }
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x20)));
        typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(data + 0x50)));
    }
}
