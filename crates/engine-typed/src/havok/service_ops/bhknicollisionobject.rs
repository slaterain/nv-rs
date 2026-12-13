use super::layouts::BhkNiCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_COPY_MEMBERS: u32 = 0x00aa_1000;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const NI_POINTER_ASSIGN: u32 = 0x00a5_f860;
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
const BASE_LINK_OBJECT: u32 = 0x00a8_0ff0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const BASE_DESTRUCTOR_BODY: u32 = 0x00a8_0fc0;
const OBJECT_COUNT: u32 = 0x0126_7b60;
const VTABLE: u32 = 0x010c_4314;
// Typed from 00c6ba30
pub fn copy_members_without_a_world_object_only_copies_the_flags(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    destination: Ptr<BhkNiCollisionObject>,
    process: Ptr,
) {
    e.call(BASE_COPY_MEMBERS, &args![this, destination, process]);
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(destination, BhkNiCollisionObject::m_uFlags, flags);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if body != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![body + 4]);
        let map = e.mem.u32(process.addr());
        // The out slot is the stack word that held the `destination` argument.
        let clone = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), destination.addr());
            if e.call(CLONE_MAP_GET_AT, &args![map, body, slot]).bool() {
                e.mem.u32(slot.addr())
            } else {
                e.vcall(body, 0x48, &args![process]).u32()
            }
        });
        e.with_stack(4, |e, held| {
            e.call(NI_POINTER_ASSIGN, &args![held, clone]);
            let held_object = e.mem.u32(held.addr());
            typed_call!(FAMILY,0x00c6_b980, crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(e, destination.cast(), Ptr::new(held_object)));
            release_reference(e, held_object);
        });
        release_reference(e, body);
    }
}

// Typed from 00c6bb70
pub fn bhk_ni_collision_object_link_object(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject);
    if !scene.is_null() {
        let flags = e.mem.u32(scene.addr() + 0x30);
        e.mem
            .set_u32(scene.addr() + 0x30, (flags & 0xffff_ffef) | 6);
    }
    let body: Ptr = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).ptr();
    typed_call!(
        FAMILY,
        0x00c6_b980,
        crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(
            e,
            this.cast(),
            body
        )
    );
}

// Typed from 00c6c290
pub fn destructor_body_clears_the_world_object_and_the_count(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
) {
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !body.is_null() {
        e.vcall(body.addr(), 0xa0, &args![]);
    }
    typed_call!(
        FAMILY,
        0x00c6_b980,
        crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(
            e,
            this.cast(),
            Ptr::<()>::NULL
        )
    );
    let remaining = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    release_reference(e, remaining);
    e.call(BASE_DESTRUCTOR_BODY, &args![this]);
}
