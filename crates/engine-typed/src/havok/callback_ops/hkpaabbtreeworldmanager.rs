use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn pending_insert_if_absent(e: &mut Engine, manager: u32, key: u32, value: u32) {
    let map = manager + 0x50;
    let missing = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), key);
        e.call(MAP_GET, &args![map, key, slot]).u32()
    });
    if missing != 0 {
        let allocator = router_allocator(e);
        e.call(MAP_INSERT, &args![map, allocator, key, value]);
    }
}
const MAP_GET: u32 = 0x00cb_1980;
const MAP_INSERT: u32 = 0x00cb_1870;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d08940
pub fn inserts_an_absent_key_with_the_value_one(e: &mut Engine, this: Ptr, key: u32) {
    pending_insert_if_absent(e, this.addr(), key, 1);
}

// Typed from 00d08980
pub fn inserts_an_absent_key_with_the_value_minus_one(e: &mut Engine, this: Ptr, key: u32) {
    pending_insert_if_absent(e, this.addr(), key, 0xffff_ffff);
}

// Typed from 00d089c0
pub fn forwards_to_the_removal_from_the_first_listener(e: &mut Engine, this: Ptr, object: u32) {
    typed_call!(FAMILY,0x00d0_8570, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(e, Ptr::<()>::new(this.addr().wrapping_sub(0x14)), object));
}

// Typed from 00d089d0
pub fn forwards_to_the_removal_from_the_first_listener_ov2(e: &mut Engine, this: Ptr, object: u32) {
    typed_call!(FAMILY,0x00d0_8570, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(e, Ptr::<()>::new(this.addr().wrapping_sub(0x14)), object));
}

// Typed from 00d089e0
pub fn forwards_to_the_removal_from_the_second_listener(e: &mut Engine, this: Ptr, object: u32) {
    typed_call!(FAMILY,0x00d0_8570, crate::havok::dispatch_ops::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(e, Ptr::<()>::new(this.addr().wrapping_sub(0x18)), object));
}

// Typed from 00d08fb0
pub fn marks_the_manager_and_pushes_from_the_first_listener(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    let base = this.addr();
    e.mem.set_u8(base + 0x55, 1);
    e.mem.set_u8(base + 0x54, 0);
    typed_call!(
        FAMILY,
        0x00d0_8c90,
        crate::havok::dispatch_ops::hkpaabbtreeworldmanager::push_back_to_active_list(
            e,
            Ptr::<()>::new(base.wrapping_sub(0x14)),
            object.wrapping_add(0x10)
        )
    );
}

// Typed from 00d08fd0
pub fn marks_the_manager_and_pushes_from_the_second_listener(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    let base = this.addr();
    e.mem.set_u8(base + 0x51, 1);
    e.mem.set_u8(base + 0x50, 0);
    typed_call!(
        FAMILY,
        0x00d0_8c90,
        crate::havok::dispatch_ops::hkpaabbtreeworldmanager::push_back_to_active_list(
            e,
            Ptr::<()>::new(base.wrapping_sub(0x18)),
            object.wrapping_add(0x10)
        )
    );
}
