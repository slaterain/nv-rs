use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BODIES: u32 = 0x08;
const CONSTRAINTS: u32 = 0x14;
const CONSTRAINT_TRANSFORM: u32 = 0x00cf_30f0;
const PHANTOMS: u32 = 0x2c;
const RIGID_BODY_SET_TRANSFORM: u32 = 0x00ca_8890;
fn element(e: &Engine, array: u32, index: i32) -> u32 {
    let data = e.mem.u32(array);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}
const ACTIONS: u32 = 0x20;
const BASE_VTABLE: u32 = 0x0102_e388;
const NAME: u32 = 0x38;
const PHYSICS_SYSTEM_VTABLE: u32 = 0x010c_ce28;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
fn array_release(e: &mut Engine, array: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & DONT_DEALLOCATE == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, DONT_DEALLOCATE);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d05f60
pub fn physics_system_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0xc) {
        e.with_stack(0x40, |e, copy| {
            for word in 0..16 {
                let value = e.mem.u32(transform.addr() + 4 * word);
                e.mem.set_u32(copy.addr() + 4 * word, value);
            }
            let body = element(e, this.addr() + BODIES, index as i32);
            typed_call!(
                FAMILY,
                0x00cb_23e0,
                crate::havok::sdk::hktransform::hk_transform_set_mul_eq(
                    e,
                    copy,
                    Ptr::new(body.wrapping_add(0xf0))
                )
            );
            let body = element(e, this.addr() + BODIES, index as i32);
            e.call(RIGID_BODY_SET_TRANSFORM, &args![body, copy]);
        });
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0x18) {
        let constraint = element(e, this.addr() + CONSTRAINTS, index as i32);
        e.call(CONSTRAINT_TRANSFORM, &args![constraint, transform]);
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0x30) {
        let phantom = element(e, this.addr() + PHANTOMS, index as i32);
        typed_call!(
            FAMILY,
            0x00d0_5df0,
            crate::havok::dispatch_ops::hkpphysicssystem::tranform_phantom(
                e,
                Ptr::new(phantom),
                transform
            )
        );
        index += 1;
    }
}

// Typed from 00d06640
pub fn physics_system_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PHYSICS_SYSTEM_VTABLE);
    typed_call!(
        FAMILY,
        0x00d0_6090,
        crate::havok::dispatch_ops::hkpphysicssystem::physics_system_remove_all(e, this)
    );
    e.call(STRING_PTR_DESTRUCT, &args![this.addr() + NAME]);
    array_release(e, this.addr() + PHANTOMS);
    array_release(e, this.addr() + ACTIONS);
    array_release(e, this.addr() + CONSTRAINTS);
    array_release(e, this.addr() + BODIES);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
