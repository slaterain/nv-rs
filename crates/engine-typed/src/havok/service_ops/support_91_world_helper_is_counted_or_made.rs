use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d0b040
pub fn world_helper_is_counted_or_made(e: &mut Engine, world: Ptr) {
    let world = world.addr();
    let helper = e.mem.u32(world + 0x1c0);
    if helper != 0 {
        let count = e.mem.u32(helper + 0x10);
        e.mem.set_u32(helper + 0x10, count.wrapping_add(1));
        return;
    }
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x4cu32]).u32();
    e.mem.set_u16(block + 4, 0x4c);
    let made = typed_call!(FAMILY,0x00d0_b180, crate::havok::dispatch_ops::support_91_helper_constructor_and_destructors::helper_constructor_and_destructors_ov2(e, Ptr::new(block))).cast::<()>().addr();
    e.mem.set_u32(world + 0x1c0, made);
    let part = if made != 0 { made.wrapping_add(0xc) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3a60,
        crate::havok::hkpworld_b::push_world_deletion_listener(e, Ptr::new(world), part)
    );
    if made != 0 {
        typed_call!(
            FAMILY,
            0x00c9_37e0,
            crate::havok::hkpworld_b::push_constraint_listener(
                e,
                Ptr::new(world),
                made.wrapping_add(8)
            )
        );
        typed_call!(FAMILY,0x00d9_e250, crate::havok::object_ops::support_97_the_listener_functions_pass_this_plus_8_or_null::the_listener_functions_pass_this_plus_8_or_null(e, Ptr::new(made.wrapping_add(0x14)), world));
    } else {
        typed_call!(
            FAMILY,
            0x00c9_37e0,
            crate::havok::hkpworld_b::push_constraint_listener(e, Ptr::new(world), 0u32)
        );
        typed_call!(FAMILY,0x00d9_e250, crate::havok::object_ops::support_97_the_listener_functions_pass_this_plus_8_or_null::the_listener_functions_pass_this_plus_8_or_null(e, Ptr::new(0x14u32), world));
    }
}

// Typed from 00d0b1e0
pub fn helper_constructor_and_destructors(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY,0x00d0_b0d0, crate::havok::dispatch_ops::support_91_helper_constructor_and_destructors::helper_constructor_and_destructors(e, Ptr::<()>::new(base + 0x14)));
    e.mem.set_u32(base + 0xc, 0x010c_b1c4);
    e.mem.set_u32(base + 8, 0x010c_b1e4);
    e.mem.set_u32(base, 0x0102_e388);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
