use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BODIES: u32 = 0x08;
fn array_remove(e: &mut Engine, array: u32, index: i32) {
    let item = element(e, array, index);
    e.call(REMOVE_REFERENCE, &args![item]);
    let last = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, last);
    if last != index {
        let data = e.mem.u32(array);
        let moved = e.mem.u32(data.wrapping_add((last as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn element(e: &Engine, array: u32, index: i32) -> u32 {
    let data = e.mem.u32(array);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}
const CONSTRAINTS: u32 = 0x14;
const ACTIONS: u32 = 0x20;
const ADD_REFERENCE: u32 = 0x00c9_0510;
fn array_push(e: &mut Engine, array: u32, item: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), item);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

const PHANTOMS: u32 = 0x2c;
// Typed from 00d06130
pub fn physics_system_remove_rigid_body(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + BODIES, index);
}

// Typed from 00d061b0
pub fn physics_system_remove_constraint(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + CONSTRAINTS, index);
}

// Typed from 00d061f0
pub fn physics_system_remove_action(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + ACTIONS, index);
}

// Typed from 00d064a0
pub fn physics_system_add_rigid_body(e: &mut Engine, this: Ptr, body: u32) {
    if body != 0 {
        e.call(ADD_REFERENCE, &args![body]);
        array_push(e, this.addr() + BODIES, body);
    }
}

// Typed from 00d064f0
pub fn physics_system_add_phantom(e: &mut Engine, this: Ptr, phantom: u32) {
    if phantom != 0 {
        e.call(ADD_REFERENCE, &args![phantom]);
        array_push(e, this.addr() + PHANTOMS, phantom);
    }
}

// Typed from 00d06540
pub fn physics_system_add_constraint(e: &mut Engine, this: Ptr, constraint: u32) {
    if constraint != 0 {
        e.call(ADD_REFERENCE, &args![constraint]);
        array_push(e, this.addr() + CONSTRAINTS, constraint);
    }
}

// Typed from 00d06590
pub fn physics_system_add_action(e: &mut Engine, this: Ptr, action: u32) {
    if action != 0 {
        e.call(ADD_REFERENCE, &args![action]);
        array_push(e, this.addr() + ACTIONS, action);
    }
}
