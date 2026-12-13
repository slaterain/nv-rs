use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn float_at_target(e: &mut Engine, this_addr: u32) -> f32 {
    let target = e.mem.u32(this_addr + 0x14);
    x87_quiet(e.mem.f32(target + 4))
}
// Typed from 00df7230
pub fn null_record_returns_the_float_only(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let this_addr = this.addr();
    let record = e.mem.u32(node.addr());
    if record != 0 {
        let previous = e.mem.u32(this_addr + 0x18);
        if previous != node.addr() {
            let holder = e.mem.u32(this_addr + 0x10) + 8;
            // The flag is the frame's `node` argument slot (`ESP+0x18` at the call): slot 4
            // writes it there and answers its address, and the byte is tested through that
            // address, so the test is made while the slot is there. (Scoped to the slot call
            // alone, the byte was read from a freed block.)
            let set = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), node.addr());
                let flag = e.vcall(holder, 4, &args![slot, previous, node]).u32();
                e.mem.u8(flag) != 0
            });
            if !set {
                return float_at_target(e, this_addr);
            }
            let table = e.mem.u32(this_addr + 0x20);
            let index = e.mem.u32(this_addr + 0x1c).wrapping_add(0xd);
            let selector = index
                .wrapping_shl(5)
                .wrapping_add(e.mem.u32(record + 0xc))
                .wrapping_add(table);
            let which = u32::from(e.mem.u8(selector));
            let entry = table
                .wrapping_add(which.wrapping_mul(0x14))
                .wrapping_add(0x9ac);
            let function = e.mem.u32(entry);
            let target = e.mem.u32(this_addr + 0x14);
            // 00df727c: `this + 0x18` read again after the slot-4 call, not the word passed to it.
            let current = e.mem.u32(this_addr + 0x18);
            e.call(
                function,
                &args![current, node, this_addr + 0x20, target, 0u32],
            );
        }
    }
    float_at_target(e, this_addr)
}

// Typed from 00df72c0
pub fn thunks_adjust_this_and_node(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let inner = e.mem.u32(node.addr() + 0x20);
    typed_call!(FAMILY,0x00df_7230, crate::havok::scene_ops::support_102_null_record_returns_the_float_only::null_record_returns_the_float_only(e, Ptr::<()>::new(this.addr().wrapping_sub(8)), Ptr::new(inner)))
}

// Typed from 00df72e0
pub fn thunks_adjust_this_and_node_ov2(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let inner = e.mem.u32(node.addr() + 0xc);
    typed_call!(FAMILY,0x00df_7230, crate::havok::scene_ops::support_102_null_record_returns_the_float_only::null_record_returns_the_float_only(e, Ptr::<()>::new(this.addr().wrapping_sub(0xc)), Ptr::new(inner)))
}

// Typed from 00df7300
pub fn thunks_adjust_this_and_node_ov3(e: &mut Engine, this: Ptr, out: Ptr, node: Ptr) -> Ptr {
    typed_call!(FAMILY,0x00df_7230, crate::havok::scene_ops::support_102_null_record_returns_the_float_only::null_record_returns_the_float_only(e, Ptr::<()>::new(this.addr().wrapping_sub(4)), node));
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00df7320
pub fn thunks_adjust_this_and_node_ov4(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    _unused_1: u32,
) -> f32 {
    let offset = i32::from(e.mem.i8(object.addr() + 5));
    let node = object.addr().wrapping_add(offset as u32);
    typed_call!(FAMILY,0x00df_7230, crate::havok::scene_ops::support_102_null_record_returns_the_float_only::null_record_returns_the_float_only(e, this, Ptr::new(node)))
}
