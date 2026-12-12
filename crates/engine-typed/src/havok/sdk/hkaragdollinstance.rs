use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const POSE_FROM_RIGID_BODIES: u32 = 0x00ce_1760;
const ROOT_TRANSFORM: u32 = 0x0126_8700;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn add_references(e: &mut Engine, this: u32, field: u32) {
    let mut k = 0u32;
    while (k as i32) < e.mem.i32(this + field + 4) {
        let object = e.mem.u32(e.mem.u32(this + field).wrapping_add(4 * k));
        if object != 0 {
            e.call(ADD_REFERENCE, &args![object]);
        }
        k += 1;
    }
}
fn assign_array(e: &mut Engine, this: u32, field: u32, source: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(this + field + 8);
    let wanted = e.mem.i32(source + 4);
    let held = (capacity & CAPACITY_MASK) as i32;
    if held < wanted {
        if capacity as i32 >= 0 {
            let data = e.mem.u32(this + field);
            let bytes = (held as u32).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        let bytes = (wanted as u32).wrapping_mul(4);
        let (block, rounded) = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(this + field, block);
        let slots = rounded.wrapping_add((rounded >> 31) & 3) >> 2;
        e.mem.set_u32(this + field + 8, slots as u32);
    }
    let size = e.mem.u32(source + 4);
    let target = e.mem.u32(this + field);
    e.mem.set_u32(this + field + 4, size);
    let from = e.mem.u32(source);
    for k in 0..(size as i32).max(0) as u32 {
        let word = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(target.wrapping_add(4 * k), word);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const NOT_OWNED: u32 = 0x8000_0000;
const VTABLE: u32 = 0x010c_b830;
// Typed from 00ce18d0
pub fn the_current_pose_is_the_pose_over_the_root_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    e.call(
        POSE_FROM_RIGID_BODIES,
        &args![this, out, ROOT_TRANSFORM, 0u32],
    );
}

// Typed from 00ce22c0
pub fn assigning_bodies_and_constraints_grows_the_arrays_and_takes_references(
    e: &mut Engine,
    this: Ptr,
    bodies: Ptr,
    constraints: Ptr,
    skeleton: Ptr,
) {
    let (this, skeleton) = (this.addr(), skeleton.addr());
    if skeleton != 0 {
        e.call(ADD_REFERENCE, &args![skeleton]);
    }
    let old = e.mem.u32(this + 0x2c);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(this + 0x2c, skeleton);
    assign_array(e, this, 8, bodies.addr());
    assign_array(e, this, 0x14, constraints.addr());
    add_references(e, this, 8);
    add_references(e, this, 0x14);
}

// Typed from 00ce2510
pub fn hka_ragdoll_instance_constructor(
    e: &mut Engine,
    this: Ptr,
    bodies: Ptr,
    constraints: Ptr,
    skeleton: Ptr,
    mapping: Ptr,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u16(at + 6, 1);
    for (offset, word) in [
        (0x8, 0),
        (0xc, 0),
        (0x10, NOT_OWNED),
        (0x1c, NOT_OWNED),
        (0x14, 0),
        (0x18, 0),
        (0x28, NOT_OWNED),
        (0x20, 0),
        (0x24, 0),
        (0x2c, 0),
    ] {
        e.mem.set_u32(at + offset, word);
    }
    typed_call!(FAMILY,0x00ce_22c0, crate::havok::sdk::hkaragdollinstance::assigning_bodies_and_constraints_grows_the_arrays_and_takes_references(e, this, bodies, constraints, skeleton));
    assign_array(e, at, 0x20, mapping.addr());
    this
}
