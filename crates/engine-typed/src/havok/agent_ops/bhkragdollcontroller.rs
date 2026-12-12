use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAST_OBJECT: u32 = 0x0065_3290;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const NULL_STRING: u32 = 0x0109_b220;
const POSE_LOADER_LOAD: u32 = 0x00e9_2760;
const STRING_COPY: u32 = 0x00a5_b690;
fn allocate_from_router(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}
fn release_reference(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
fn release_scratch_array(e: &mut Engine, array: u32) {
    let backup = e.mem.u32(array + 0xc);
    if e.mem.u32(array) == backup {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, backup);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn take_scratch_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let chunk = e.mem.u32(router);
    e.mem.set_u32(router, chunk.wrapping_add(0x100));
    e.mem.set_u32(array, chunk);
    e.mem.set_u32(array + 8, 0x8000_0040);
    e.mem.set_u32(array + 0xc, chunk);
}
// Typed from 00c7e9a0
pub fn bhk_ragdoll_controller_init(e: &mut Engine, this: Ptr, node: u32, name: u32) {
    const COLLISION_CAST_TYPE: u32 = 0x0126_83c8;
    const HEAD_BONE_NAME: u32 = 0x0101_f604;
    const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
    const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
    const REGISTER_SHARE: u32 = 0x00b5_82b0;

    const MAKE_IDENTITY: u32 = 0x00a8_6bf0;

    const COMPOSE_ROTATION: u32 = 0x0062_4ad0;
    const NODE_TRANSFORM_FETCH: u32 = 0x0062_c250;
    const STRING_SEARCH: u32 = 0x00ec_7750;

    const CREATE_MAPPING: u32 = 0x00ce_61c0;

    let base = this.addr();
    // The name string.
    let previous = e.mem.u32(base + 0x2a0);
    if previous != name {
        let copy = e.call(STRING_COPY, &args![name]).u32();
        e.mem.set_u32(base + 0x2a0, copy);
        if previous != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![previous.wrapping_sub(8)]);
        }
    }
    if name == 0 {
        let held = e.mem.u32(node + 8);
        if e.mem.u32(base + 0x2a0) != held {
            if held != e.mem.u32(NULL_STRING) {
                e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_sub(8)]);
            }
            let current = e.mem.u32(base + 0x2a0);
            if current != e.mem.u32(NULL_STRING) {
                e.call(INTERLOCKED_DECREMENT, &args![current.wrapping_sub(8)]);
            }
            e.mem.set_u32(base + 0x2a0, held);
        }
    }
    // The share data for the name.
    let share_slot = base + 0x2a4;
    let name_word = e.mem.u32(base + 0x2a0);
    e.call(
        POSE_LOADER_LOAD,
        &args![0x011b_0300u32, name_word, share_slot],
    );
    if e.mem.u32(share_slot) == 0 {
        let object = e.call(ALLOCATE_OBJECT, &args![0x20u32]).u32();
        let object = if object != 0 {
            e.call(OBJECT_CONSTRUCT, &args![object]);
            e.mem.set_u32(object, 0x010c_4b74);
            for offset in [8, 0xc, 0x10, 0x14, 0x1c] {
                e.mem.set_u32(object + offset, 0);
            }
            object
        } else {
            0
        };
        let old = e.mem.u32(share_slot);
        if old != object {
            if old != 0 {
                release_reference(e, old);
            }
            e.mem.set_u32(share_slot, object);
            if object != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
            }
        }
        let pointer = e.mem.u32(share_slot);
        if pointer != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![pointer + 4]);
        }
        let name_word = e.mem.u32(base + 0x2a0);
        e.call(REGISTER_SHARE, &args![0x011b_0300u32, name_word, pointer]);
    }
    // The collision object of the node.
    if typed_call!(
        FAMILY,
        0x00c8_02d0,
        crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(
            e,
            Ptr::new(node)
        )
    ) == 0
    {
        return;
    }
    let collision = typed_call!(
        FAMILY,
        0x00c8_02d0,
        crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(
            e,
            Ptr::new(node)
        )
    );
    let collision_node = e.mem.u32(collision + 8);
    let world = e.mem.u32(collision_node + 0x18);
    e.mem.set_u32(base + 0x58, world);
    e.with_stack(0x200, |e, frame| {
        let frame = frame.addr();
        let first = frame + 0x2c;
        let second = frame + 0x1c;
        take_scratch_array(e, first);
        take_scratch_array(e, second);
        typed_call!(FAMILY,0x00c7_b140, crate::havok::link_ops::bhkragdollcontroller::collects_the_node_found_through_the_casts_and_recurses_into_the_children(e, collision_node, first, second));
        if typed_call!(FAMILY,0x00ce_a030, crate::havok::group_ops::hkaragdollutils::hka_ragdoll_utils_reorder_for_ragdoll(e, Ptr::new(first), Ptr::new(second))) != 1 {
            let share = e.mem.u32(share_slot);
            if e.mem.u32(share + 8) == 0 {
                let skeleton = typed_call!(FAMILY,0x00ce_b2c0, crate::havok::group_ops::hkaragdollutils::hka_ragdoll_utils_construct_skeleton_for_ragdoll(e, Ptr::new(first), Ptr::new(second)));
                e.mem.set_u32(share + 8, skeleton);
                let skeleton_transform = e.mem.u32(skeleton + 0x24);
                typed_call!(FAMILY,0x00c7_4dd0, crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(e, Ptr::new(skeleton_transform), Ptr::<()>::new(collision_node + 0x34)))
                ;
                let object = e.mem.u32(collision + 0x10);
                let cast = if object == 0 {
                    0
                } else {
                    e.call(CAST_OBJECT, &args![object, COLLISION_CAST_TYPE])
                        .u32()
                };
                let transform = frame + 0x3c;
                let buffer = frame + 0xa4;
                e.call(MAKE_IDENTITY, &args![transform]);
                if cast != 0 {
                    for offset in [0, 4, 8, 0xc] {
                        let word = e.mem.u32(cast + 0x30 + offset);
                        e.mem.set_u32(buffer + 0x30 + offset, word);
                    }
                    typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(buffer), Ptr::new(cast + 0x20)));
                    e.call(COMPOSE_ROTATION, &args![transform, buffer]);
                }
                let result = e
                    .call(
                        NODE_TRANSFORM_FETCH,
                        &args![collision_node + 0x34, buffer, transform],
                    )
                    .u32();
                let copy = frame + 0x70;
                for index in 0..13 {
                    let word = e.mem.u32(result + 4 * index);
                    e.mem.set_u32(copy + 4 * index, word);
                }
                let share = e.mem.u32(share_slot);
                let skeleton = e.mem.u32(share + 8);
                let skeleton_transform = e.mem.u32(skeleton + 0x24);
                typed_call!(FAMILY,0x00c7_4dd0, crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(e, Ptr::new(skeleton_transform), Ptr::new(copy)))
                    ;
            }
            let share = e.mem.u32(share_slot);
            let skeleton = e.mem.u32(share + 8);
            if skeleton != 0 {
                let instance = typed_call!(FAMILY,0x00ce_a810, crate::havok::agent_ops::hkaragdollutils::hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(e, Ptr::new(skeleton), Ptr::new(first), Ptr::new(second)));
                e.mem.set_u32(base + 0x48, instance);
                let mut index = 0u32;
                while (index as i32) < e.mem.u32(skeleton + 0x1c) as i32 {
                    let bones = e.mem.u32(skeleton + 0x18);
                    let bone_name =
                        e.mem.u32(bones.wrapping_add(index.wrapping_mul(8))) & 0xffff_fffe;
                    if e.call(STRING_SEARCH, &args![bone_name, HEAD_BONE_NAME])
                        .u32()
                        != 0
                    {
                        e.mem.set_u32(base + 0x2b8, index);
                    }
                    index = index.wrapping_add(1);
                }
                if e.mem.u32(base + 0x48) != 0 {
                    let block = allocate_from_router(e, 0x48);
                    let controller = if block != 0 {
                        let instance = e.mem.u32(base + 0x48);
                        typed_call!(FAMILY,0x00cd_b400, crate::havok::link_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_constructor(e, Ptr::new(block), Ptr::new(instance))).addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(base + 0x4c, controller);
                    let target = e.mem.u32(controller);
                    for index in 0..12 {
                        let source = 0x0126_7c7c + 0xc * index;
                        copy_quiet(e, source, target + 4 * index);
                    }
                    e.mem.set_u8(base + 0x42, 1);
                    let grab = typed_call!(FAMILY,0x00c7_5460, crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_init_grab_ik(e, this));
                    e.mem.set_u8(base + 0x21c, grab);
                }
            }
            typed_call!(FAMILY,0x00c7_e3b0, crate::havok::link_ops::bhkragdollcontroller::builds_the_skeleton_and_the_pose_from_the_bone_records(e, this));
            let share = e.mem.u32(share_slot);
            if e.mem.u32(share + 0x10) == 0 && e.mem.u32(share + 0x14) == 0 {
                let structure = e.mem.u32(e.mem.u32(share + 0xc) + 0x18);
                e.mem.set_u8(structure + 4, 0);
                let structure = e.mem.u32(e.mem.u32(e.mem.u32(share_slot) + 8) + 0x18);
                e.mem.set_u8(structure + 4, 0);
                let params = frame + 0xa4;
                let first_buffer = frame + 0x174;
                let second_buffer = frame + 0x104;
                typed_call!(FAMILY,0x00ce_5310, crate::havok::sdk::support_90_initialiser_writes_the_defaults::initialiser_writes_the_defaults(e, Ptr::new(first_buffer)));
                typed_call!(FAMILY,0x00ce_5310, crate::havok::sdk::support_90_initialiser_writes_the_defaults::initialiser_writes_the_defaults(e, Ptr::new(second_buffer)));
                typed_call!(FAMILY,0x00c7_bfd0, crate::havok::dispatch_ops::bhkragdollcontroller::initialises_the_record_with_a_quiet_copy_of_the_float(e, Ptr::new(params))).cast::<()>();
                let share = e.mem.u32(share_slot);
                let word = e.mem.u32(share + 0xc);
                e.mem.set_u32(params, word);
                let word = e.mem.u32(share + 8);
                e.mem.set_u32(params + 4, word);
                e.mem.set_u8(params + 0x39, 0);
                e.call(CREATE_MAPPING, &args![params, first_buffer, second_buffer]);
                typed_call!(FAMILY,0x00c7_c2b0, crate::havok::dispatch_ops::bhkragdollcontroller::empties_its_three_arrays_of_eight_byte_elements(e, Ptr::new(params)));
                typed_call!(FAMILY,0x00c7_9e20, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_check_mappers_for_warnings(e, this));
                let block = allocate_from_router(e, 0x80);
                e.mem.set_u16(block + 4, 0x80);
                let mapping = typed_call!(FAMILY,0x00ce_4a20, crate::havok::state_ops::hkaskeletonmapper::the_constructor_sets_the_count_the_vtable_and_assigns_the_data(e, Ptr::new(block), Ptr::new(first_buffer))).addr();
                let share = e.mem.u32(share_slot);
                e.mem.set_u32(share + 0x10, mapping);
                let block = allocate_from_router(e, 0x80);
                e.mem.set_u16(block + 4, 0x80);
                let mapping = typed_call!(FAMILY,0x00ce_4a20, crate::havok::state_ops::hkaskeletonmapper::the_constructor_sets_the_count_the_vtable_and_assigns_the_data(e, Ptr::new(block), Ptr::new(second_buffer))).addr();
                let share = e.mem.u32(share_slot);
                e.mem.set_u32(share + 0x14, mapping);
                typed_call!(FAMILY,0x00ce_5370, crate::havok::sdk::support_90_initialiser_writes_the_defaults::destructor_frees_owned_arrays_and_releases_the_pointers(e, Ptr::new(second_buffer)));
                typed_call!(FAMILY,0x00ce_5370, crate::havok::sdk::support_90_initialiser_writes_the_defaults::destructor_frees_owned_arrays_and_releases_the_pointers(e, Ptr::new(first_buffer)));
            }
        }
        release_scratch_array(e, second);
        release_scratch_array(e, first);
    });
}
