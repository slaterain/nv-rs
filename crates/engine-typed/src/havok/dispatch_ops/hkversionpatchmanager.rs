use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00db8540
pub fn sets_up_the_object_and_its_member(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0x010d_6138);
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(0xc), 0);
    e.mem.set_u32(me.wrapping_add(0x10), 0);
    e.mem.set_u32(me.wrapping_add(0x14), 0x8000_0000);
    let array = me.wrapping_add(0x18);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.call(0x00cb_2030, &args![array, allocator, 0u32]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let member = e.vcall(allocator, 4, &args![0x2cu32]).u32();
    if member == 0 {
        e.mem.set_u32(me.wrapping_add(8), 0);
        return this;
    }
    // 00db859b-00db85c4: the ignored word is the scratch slot (`this`) with its low byte 0.
    let ignored = me & 0xffff_ff00;
    e.call(0x00d8_7790, &args![member, ignored]);
    e.mem.set_u32(member.wrapping_add(0x10), 0);
    e.mem.set_u32(member.wrapping_add(0x14), 0);
    e.mem.set_u32(member.wrapping_add(0x18), 0x8000_0000);
    e.call(0x00d8_7790, &args![member.wrapping_add(0x1c), ignored]);
    e.mem.set_u32(me.wrapping_add(8), member);
    this
}
