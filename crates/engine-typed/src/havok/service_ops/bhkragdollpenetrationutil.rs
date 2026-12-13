use super::layouts::ConstrainedSystem;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const NODE_BODY_TYPE: u32 = 0x0126_81c0;
const NODE_CAST_TYPE: u32 = 0x011f_4428;
const NODE_OWNER_TYPE: u32 = 0x0126_7e64;
fn cast_scene_object(e: &mut Engine, object: u32, to: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, to]).u32()
}
const DYNAMIC_CAST: u32 = 0x0065_3290;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00ca0d70
pub fn bs_simple_array_constrained_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(FAMILY,0x00ca_0d40, crate::havok::dispatch_ops::bhkragdollpenetrationutil::the_array_destructor_frees_the_buffer_through_the_static_slot(e, this));
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00ca1f00
pub fn the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list_a: u32,
    list_b: u32,
) {
    visit_the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
        e, this, node, list_a, list_b,
    )
}

fn visit_the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list_a: u32,
    list_b: u32,
) {
    if node == 0 {
        return;
    }
    let owner = e.mem.u32(node + 0x1c);
    if owner != 0 {
        let casted = cast_scene_object(e, owner, NODE_OWNER_TYPE);
        if casted != 0 {
            let holder = e.mem.u32(casted + 0x10);
            if holder != 0 {
                let body = cast_scene_object(e, holder, NODE_BODY_TYPE);
                if body != 0 && e.vcall(body, 0x94, &args![]).u32() != 0 {
                    typed_call!(FAMILY,0x00ca_11e0, crate::havok::dispatch_ops::bhkragdollpenetrationutil::gathering_collects_the_items_and_the_body(e, this, body, list_a, list_b));
                }
            }
        }
    }
    let as_node = cast_scene_object(e, node, NODE_CAST_TYPE);
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0;
        loop {
            let child = e.mem.u32(e.mem.u32(as_node + 0xa0) + 4 * index);
            visit_the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
                e, this, child, list_a, list_b,
            );
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}

// Typed from 00ca2020
pub fn destroying_a_system_deletes_its_parts_inside_the_allocation_scope(
    e: &mut Engine,
    this: Ptr<ConstrainedSystem>,
) {
    let tls = e.tls() + 0x2b4;
    let saved = e.mem.u32(tls);
    e.mem.set_u32(tls, 0x10);
    let skeleton = e.get(this, ConstrainedSystem::pSkel).addr();
    if skeleton != 0 {
        e.vcall(skeleton, 0, &args![1u32]);
    }
    let instance = e.get(this, ConstrainedSystem::pRagdollInstance);
    if !instance.is_null() {
        e.call(REMOVE_REFERENCE, &args![instance]);
    }
    let detector = e.get(this, ConstrainedSystem::pDetectionUtil);
    if !detector.is_null() {
        e.call(REMOVE_REFERENCE, &args![detector]);
    }
    let phantom = e.get(this, ConstrainedSystem::pBoundingPhantom).addr();
    if phantom != 0 {
        e.vcall(phantom, 0, &args![1u32]);
    }
    e.mem.set_u32(tls, saved);
    typed_call!(FAMILY,0x00ca_1fb0, crate::havok::dispatch_ops::bhkragdollpenetrationutil::emptying_the_penetration_array_destroys_items_and_frees_owned_buffers(e, Ptr::<()>::new(this.addr() + 0x14)));
}
