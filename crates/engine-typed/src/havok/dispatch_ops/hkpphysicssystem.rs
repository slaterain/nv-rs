use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const ACTIONS: u32 = 0x20;
const BODIES: u32 = 0x08;
const CONSTRAINTS: u32 = 0x14;
const PHANTOMS: u32 = 0x2c;
fn release_elements(e: &mut Engine, array: u32, count: i32) {
    for index in 0..count {
        let slot = e
            .mem
            .u32(array)
            .wrapping_add((index as u32).wrapping_mul(4));
        let item = e.mem.u32(slot);
        if item != 0 {
            e.call(REMOVE_REFERENCE, &args![item]);
        }
    }
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const NAME: u32 = 0x38;
const PHYSICS_SYSTEM_VTABLE: u32 = 0x010c_ce28;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;
// Typed from 00d05df0
pub fn tranform_phantom(e: &mut Engine, this: Ptr, transform: Ptr) {
    let kind = e.vcall(this.addr(), 0x14, &args![]).u32();
    if kind == 0 {
        let translation = load_vec(e, transform.addr() + 0x30);
        e.with_stack(0x20, |e, aabb| {
            for word in 0..8 {
                let value = e.mem.u32(this.addr() + 0xb0 + 4 * word);
                e.mem.set_u32(aabb.addr() + 4 * word, value);
            }
            let low = zip_with(translation, load_vec(e, aabb.addr()), |a, b| a + b);
            store_vec(e, aabb.addr(), low);
            let high = zip_with(translation, load_vec(e, aabb.addr() + 0x10), |a, b| a + b);
            store_vec(e, aabb.addr() + 0x10, high);
            typed_call!(
                FAMILY,
                0x00cf_24a0,
                crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(e, this, aabb)
            );
        });
    } else if kind.wrapping_sub(1) <= 1 {
        e.with_stack(0x40, |e, copy| {
            for word in 0..16 {
                let value = e.mem.u32(this.addr() + 0xb0 + 4 * word);
                e.mem.set_u32(copy.addr() + 4 * word, value);
            }
            typed_call!(
                FAMILY,
                0x00cb_23e0,
                crate::havok::sdk::hktransform::hk_transform_set_mul_eq(e, copy, transform)
            );
            typed_call!(
                FAMILY,
                0x00c9_e910,
                crate::havok::sdk::hkpshapephantom::hkp_shape_phantom_set_transform(e, this, copy)
            );
        });
    }
}

// Typed from 00d06090
pub fn physics_system_remove_all(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let count = e.mem.i32(this + 0xc);
    release_elements(e, this + BODIES, count);
    let count = e.mem.i32(this + 0x30);
    e.mem.set_u32(this + 0xc, 0);
    release_elements(e, this + PHANTOMS, count);
    let count = e.mem.i32(this + 0x18);
    e.mem.set_u32(this + 0x30, 0);
    release_elements(e, this + CONSTRAINTS, count);
    let count = e.mem.i32(this + 0x24);
    e.mem.set_u32(this + 0x18, 0);
    release_elements(e, this + ACTIONS, count);
    e.mem.set_u32(this + 0x24, 0);
}

// Typed from 00d065e0
pub fn physics_system_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, PHYSICS_SYSTEM_VTABLE);
    e.mem.set_u16(this_addr + 6, 1);
    e.mem.set_u32(this_addr + 0x10, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + 0x8, 0);
    e.mem.set_u32(this_addr + 0xc, 0);
    e.mem.set_u32(this_addr + 0x14, 0);
    e.mem.set_u32(this_addr + 0x18, 0);
    e.mem.set_u32(this_addr + 0x1c, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + 0x20, 0);
    e.mem.set_u32(this_addr + 0x24, 0);
    e.mem.set_u32(this_addr + 0x28, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + 0x2c, 0);
    e.mem.set_u32(this_addr + 0x30, 0);
    e.mem.set_u32(this_addr + 0x34, DONT_DEALLOCATE);
    e.call(STRING_PTR_CONSTRUCT, &args![this_addr + NAME, 0u32]);
    e.mem.set_u32(this_addr + 0x3c, 0);
    e.mem.set_u8(this_addr + 0x40, 1);
    this
}
