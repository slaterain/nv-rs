use super::layouts::BhkNiCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_RTTI: u32 = 0x0126_7b70;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let array = e.mem.u32(node + 0xa0);
    e.mem.u32(array + 4 * index)
}
fn child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.mem.u16(node + 0xa6))
}
const RIGID_BODY_NAME_STATIC: u32 = 0x0126_81c0;
const STATIC_ACCESSOR: u32 = 0x0065_3290;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
// Typed from 00c6b980
pub fn bhk_ni_collision_object_set_world_object(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    body: Ptr,
) {
    let current = e.get(this, BhkNiCollisionObject::spWorldObject);
    if current == body {
        return;
    }
    if !current.is_null() {
        let havok_object = e.mem.u32(current.addr() + 8);
        if havok_object != 0 {
            e.call(EMPTY_LOCK, &args![current]);
            e.with_stack(8, |e, removed| {
                typed_call!(
                    FAMILY,
                    0x00cd_2a50,
                    crate::havok::sdk::hkpworldobject::hkp_world_object_remove_property(
                        e,
                        Ptr::new(havok_object),
                        removed,
                        CLASS_RTTI
                    )
                );
            });
            e.call(EMPTY_LOCK, &args![current]);
        }
    }
    let old = e.get(this, BhkNiCollisionObject::spWorldObject);
    if old != body {
        release_reference(e, old.addr());
        e.set(this, BhkNiCollisionObject::spWorldObject, body);
        if !body.is_null() {
            e.call(INTERLOCKED_INCREMENT, &args![body.addr() + 4]);
        }
    }
    let attached = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !attached.is_null() {
        let havok_object = e.mem.u32(attached.addr() + 8);
        if havok_object != 0 {
            e.call(EMPTY_LOCK, &args![attached]);
            typed_call!(
                FAMILY,
                0x00cd_2be0,
                crate::havok::sdk::hkpworldobject::hkp_world_object_add_property(
                    e,
                    Ptr::new(havok_object),
                    CLASS_RTTI,
                    this.addr(),
                    0u32
                )
            );
            e.call(EMPTY_LOCK, &args![attached]);
        }
    }
}

// Typed from 00c6bd00
pub fn bhk_ni_collision_object_reset_sim(e: &mut Engine, node: Ptr, recurse: bool) {
    visit_bhk_ni_collision_object_reset_sim(e, node, recurse)
}

fn visit_bhk_ni_collision_object_reset_sim(e: &mut Engine, node: Ptr, recurse: bool) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let as_collision = e.vcall(collision, 0x38, &args![]).u32();
        if as_collision != 0 {
            let flags = e.mem.u16(as_collision + 0xc);
            e.mem.set_u16(as_collision + 0xc, flags | 0x40);
        }
    }
    if recurse {
        let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
        if as_node != 0 {
            let mut remaining = child_count(e, as_node);
            while remaining != 0 {
                let child = child_at(e, as_node, remaining - 1);
                remaining -= 1;
                visit_bhk_ni_collision_object_reset_sim(e, Ptr::new(child), true);
            }
        }
    }
}

// Typed from 00c6c210
pub fn bhk_ni_collision_object_set_rigid_body_name(e: &mut Engine, node: Ptr) {
    visit_bhk_ni_collision_object_set_rigid_body_name(e, node)
}

fn visit_bhk_ni_collision_object_set_rigid_body_name(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let as_collision = e.vcall(collision, 0x38, &args![]).u32();
        if as_collision != 0 && e.mem.u32(as_collision + 0x10) != 0 {
            // 00c6c237: `00653290` (RET 4) is a thiscall on the world object at +0x10
            // (ECX from 00c6c22b).
            let world_object = e.mem.u32(as_collision + 0x10);
            let accessor = e
                .call(
                    STATIC_ACCESSOR,
                    &args![world_object, RIGID_BODY_NAME_STATIC],
                )
                .u32();
            if accessor != 0 {
                let name = e.mem.u32(node.addr() + 8);
                let target = e.mem.u32(accessor + 8) + 0x74;
                e.call(STRING_PTR_ASSIGN, &args![target, name]);
            }
        }
    }
    let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
    if as_node != 0 {
        let count = child_count(e, as_node);
        for index in 0..count {
            let child = child_at(e, as_node, index);
            visit_bhk_ni_collision_object_set_rigid_body_name(e, Ptr::new(child));
        }
    }
}
