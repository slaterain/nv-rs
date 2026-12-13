use super::layouts::BhkSPCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00c8_7f60;
const COLLISION_OBJECT_IS_EQUAL: u32 = 0x00c8_7fb0;
const BASE_CONSTRUCT: u32 = 0x00c6_b910;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const OBJECT_VTABLE: u32 = 0x0106_6acc;
const COPY_MEMBERS: u32 = 0x00c6_57f0;
const SCOPE_WORD: u32 = 0x2b4;
const NI_TRANSFORM_SIZE: u32 = 0x34;
const SHAPE_PHANTOM_GET_TRANSFORM: u32 = 0x00c9_ec60;
const VSLOT_SET_TRANSFORM: u32 = 0xb8;
const LOCK: u32 = 0x0126_7b80;
const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
const NODE_WORLD_TRANSFORM: u32 = 0x68;
const REFRESH_WORLD_TRANSFORM: u32 = 0x00a6_8bf0;
const SHAPE_PHANTOM_SET_TRANSFORM: u32 = 0x0056_df20;
const CLASS_RTTI: u32 = 0x0126_83d0;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00cb75f0
pub fn bhk_sp_collision_object_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLISION_OBJECT_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00cb7630
pub fn bhk_sp_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    e.call(COLLISION_OBJECT_IS_EQUAL, &args![this, other]).u32()
}

// Typed from 00cb7640
pub fn constructs_the_object_and_stores_the_vtable(e: &mut Engine) -> Ptr {
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, OBJECT_VTABLE);
    Ptr::new(block)
}

// Typed from 00cb76a0
pub fn bhk_sp_collision_object_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    let mut clone = 0;
    if block != 0 {
        e.call(BASE_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, OBJECT_VTABLE);
        clone = block;
    }
    e.call(COPY_MEMBERS, &args![this, clone, process]);
    e.mem.set_u32(thread + SCOPE_WORD, saved);
    Ptr::new(clone)
}

// Typed from 00cb7750
pub fn bhk_sp_collision_object_hk_to_ni_transform(e: &mut Engine, this: Ptr<BhkSPCollisionObject>) {
    let world = e.get(this, BhkSPCollisionObject::worldObject).addr();
    if world == 0 || e.mem.u32(world + 8) == 0 {
        return;
    }
    e.with_stack(NI_TRANSFORM_SIZE, |e, transform| {
        e.call(SHAPE_PHANTOM_GET_TRANSFORM, &args![world, transform]);
        e.vcall(this.addr(), VSLOT_SET_TRANSFORM, &args![transform]);
    });
}

// Typed from 00cb7790
pub fn bhk_sp_collision_object_ni_to_hk_transform(e: &mut Engine, this: Ptr<BhkSPCollisionObject>) {
    let world = e.get(this, BhkSPCollisionObject::worldObject).addr();
    let scene = e.get(this, BhkSPCollisionObject::sceneObject).addr();
    if scene == 0 {
        return;
    }
    e.call(REFRESH_WORLD_TRANSFORM, &args![scene]);
    if world == 0 || e.mem.u32(world + 8) == 0 {
        return;
    }
    e.with_stack(NI_TRANSFORM_SIZE, |e, transform| {
        for word in 0..NI_TRANSFORM_SIZE / 4 {
            let value = e.mem.u32(scene + NODE_WORLD_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        e.call(LOCK_ACQUIRE, &args![LOCK, 0u32]);
        e.call(SHAPE_PHANTOM_SET_TRANSFORM, &args![world, transform]);
    });
    let count = e.mem.u32(LOCK + 4).wrapping_sub(1);
    e.mem.set_u32(LOCK + 4, count);
    if count == 0 {
        e.mem.set_u32(LOCK, 0);
    }
}

// Typed from 00cb7800
pub fn bhk_sp_collision_object_add_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    typed_call!(
        FAMILY,
        0x00c8_82c0,
        crate::havok::record_ops::bhkpcollisionobject::bhk_p_collision_object_add_viewer_strings(
            e,
            this.cast(),
            strings
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}
