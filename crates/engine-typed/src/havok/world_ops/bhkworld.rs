use super::layouts::BhkWorld;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}
const SLOT_GET_HK_WORLD: u32 = 0x94;
const GLOBAL_ISLAND_SPLIT_FLAG: u32 = 0x0126_7b44;
const GLOBAL_TOLERANCE: u32 = 0x0101_7d00;
const GLOBAL_ZERO_VECTOR: u32 = 0x0126_7e30;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn clear_pointers(e: &mut Engine, array: u32, count: u32) {
    e.call(MEMSET, &args![array, 0u32, count.wrapping_mul(4)]);
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, 0x10);
    (tls, saved)
}
fn entity_owner_target(e: &mut Engine, entity: u32) -> u32 {
    if e.mem.u8(entity + 0x28) != 1 {
        return 0;
    }
    let base = entity.wrapping_add(0x10);
    base.wrapping_add_signed(e.mem.i8(base + 0x10) as i32)
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}
fn near_zero_vector(e: &mut Engine, vector: u32, tolerance: f32) -> bool {
    (0..3u32).all(|lane| {
        let value = e.mem.f32(vector + lane * 4);
        let zero = e.mem.f32(GLOBAL_ZERO_VECTOR + lane * 4);
        let mask = e.mem.u32(GLOBAL_ABSOLUTE_MASK + lane * 4);
        f32::from_bits((value - zero).to_bits() & mask) <= tolerance
    })
}
const GLOBAL_ABSOLUTE_MASK: u32 = 0x0101_7d10;
const MEMSET: u32 = 0x00ec_61c0;
const SCOPE_WORD: u32 = 0x2b4;
fn clear_entity_removal_flag(e: &mut Engine, entity: u32) {
    let target = entity_owner_target(e, entity);
    if target != 0 {
        let owner = e.mem.u32(target + 0xc);
        if owner != 0 {
            let flags = e.mem.u32(owner + 0x10);
            e.mem.set_u32(owner + 0x10, flags & !0x20);
        }
    }
}
const GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT: u32 = 0x011a_fe7c;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ALLOCATOR_VTABLE: u32 = 0x010c_3af8;
const BHK_STREAM_LOADERS: [(u32, u32); 54] = [
    (0x010c_40a0, 0x00c9_fe30), // "bhkBoxShape"
    (0x0109_bf34, 0x00cc_f890), // "bhkConvexListShape"
    (0x010c_408c, 0x00cc_f5d0), // "bhkConvexSweepShape"
    (0x010c_4074, 0x00cc_ea70), // "bhkConvexTransformShape"
    (0x010c_405c, 0x00cc_dd00), // "bhkConvexVerticesShape"
    (0x010c_4048, 0x00cc_d250), // "bhkCylinderShape"
    (0x010c_402c, 0x00cc_b9a0), // "bhkExtendedMeshShapeData"
    (0x010c_4014, 0x00cc_bd70), // "bhkExtendedMeshShape"
    (0x010c_4000, 0x00cb_7920), // "bhkMultiSphereShape"
    (0x010c_3ff0, 0x00ca_6670), // "bhkpMeshShape"
    (0x010c_3fdc, 0x00ca_6670), // "bhkNiTriStripsShape"
    (0x010c_3fc0, 0x00ca_53b0), // "bhkPackedNiTriStripsShape"
    (0x010c_3fa8, 0x00ca_34c0), // "hkPackedNiTriStripsData"
    (0x010c_3f98, 0x00cc_b200), // "bhkPlaneShape"
    (0x010c_3f88, 0x00ca_06d0), // "bhkSphereShape"
    (0x010c_3f74, 0x00cc_aa80), // "bhkTriangleShape"
    (0x010c_3f60, 0x00cc_9e60), // "bhkMoppBvTreeShape"
    (0x010c_3f4c, 0x00c8_c090), // "bhkTransformShape"
    (0x010c_3f3c, 0x00ca_ae30), // "bhkCapsuleShape"
    (0x010c_3f2c, 0x00c8_ae60), // "bhkListShape"
    (0x010c_3f10, 0x00cc_9700), // "bhkBallAndSocketConstraint"
    (0x010c_3ef0, 0x00cc_8dc0), // "bhkBallSocketConstraintChain"
    (0x010c_3edc, 0x00cb_dae0), // "bhkHingeConstraint"
    (0x010c_3ec0, 0x00cc_8520), // "bhkHingeLimitsConstraint"
    (0x010c_3eac, 0x00cc_7e70), // "bhkFixedConstraint"
    (0x010c_3e90, 0x00ca_a1c0), // "bhkLimitedHingeConstraint"
    (0x010c_3e78, 0x00cc_7500), // "bhkPrismaticConstraint"
    (0x010c_3e60, 0x00cc_67a0), // "bhkRagdollConstraint"
    (0x010c_3e44, 0x00cc_60b0), // "bhkRagdollLimitsConstraint"
    (0x010c_3e28, 0x00cc_5930), // "bhkStiffSpringConstraint"
    (0x010c_3e14, 0x00cc_5130), // "bhkWheelConstraint"
    (0x010c_3dfc, 0x00cc_4900), // "bhkBreakableConstraint"
    (0x010c_3de4, 0x00ca_99f0), // "bhkMalleableConstraint"
    (0x010c_3dcc, 0x00cc_42a0), // "bhkAngularDashpotAction"
    (0x010c_3db8, 0x00cc_3b30), // "bhkDashpotAction"
    (0x010c_3da8, 0x00cb_c5e0), // "bhkLiquidAction"
    (0x010c_3d90, 0x00c8_6de0), // "bhkMouseSpringAction"
    (0x010c_3d80, 0x00cc_33a0), // "bhkMotorAction"
    (0x010c_3d64, 0x00cb_84f0), // "bhkOrientHingedBodyAction"
    (0x010c_3d54, 0x00cc_2bc0), // "bhkSpringAction"
    (0x010c_3d44, 0x00c9_f5a0), // "bhkAabbPhantom"
    (0x010c_3a38, 0x00c6_5830), // "bhkCollisionObject"
    (0x010c_3d30, 0x00c8_7fc0), // "bhkPCollisionObject"
    (0x010c_3d18, 0x00cb_7640), // "bhkSPCollisionObject"
    (0x010c_3d00, 0x00c8_1730), // "bhkBlendCollisionObject"
    (0x010c_3cec, 0x00c9_b020), // "bhkBlendController"
    (0x010c_3cdc, 0x00c8_ed70), // "bhkRigidBody"
    (0x010c_3ccc, 0x00cb_39d0), // "bhkRigidBodyT"
    (0x010c_3cb4, 0x00c9_ef30), // "bhkSimpleShapePhantom"
    (0x010c_3c9c, 0x00cc_2410), // "bhkCachingShapePhantom"
    (0x010c_3c8c, 0x00cc_1ef0), // "bhkExtraData"
    (0x010c_3c78, 0x00cb_b0c0), // "bhkRagdollTemplate"
    (0x010c_3c60, 0x00cb_a2d0), // "bhkRagdollTemplateData"
    (0x010c_3c50, 0x00cc_1290), // "bhkPoseArray"
];
const GLOBAL_COLLISION_FILTER: u32 = 0x0126_77a8;
const GLOBAL_MEMORY_SYSTEM: u32 = 0x0126_77d4;
const GLOBAL_MULTITHREADED_SYSTEM: u32 = 0x0126_77d0;
const HEAP_ALLOC: u32 = 0x00aa_3e40;
const HAVOK_ADD_REFERENCE: u32 = 0x00c9_0510;
fn flush_full_removal_batches(e: &mut Engine, this: Ptr<BhkWorld>) {
    typed_call!(
        FAMILY,
        0x00c6_8a00,
        crate::havok::world_ops::bhkworld::removal_flush_order_depends_on_the_partial_flag(
            e,
            this.cast(),
            1
        )
    );
}
const GLOBAL_WORLD_COUNT: u32 = 0x0126_77a4;
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: Ptr) {
    let count = e.mem.u16(strings.addr() + 0xa) as u32;
    let capacity = e.mem.u16(strings.addr() + 8) as u32;
    if count >= capacity {
        let grow = e.mem.u16(strings.addr() + 0xe) as u32 + count;
        e.call(0x0096_ad30, &args![strings, grow]);
    }
    e.call(0x0096_ae90, &args![strings, count, slot]);
}
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const GLOBAL_ADD_PRELUDE_FLAG: u32 = 0x0126_77a1;
const GLOBAL_IDENTITY_MATRIX: u32 = 0x011a_9448;
const GLOBAL_IDENTITY_TRANSLATION: u32 = 0x011f_426c;
const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
const SET_COLLISION_OBJECT: u32 = 0x0062_bc90;
fn body_for_move(e: &mut Engine, collision: u32, body: u32) -> u32 {
    if e.call(BODY_ACCEPT_CHECK, &args![GLOBAL_BODY_CHECK_TABLE, body])
        .bool()
    {
        return body;
    }
    let cloned = e.vcall(body, 0x40, &[]).u32();
    e.with_stack(4, |e, slot| {
        e.call(POINTER_ASSIGN, &args![slot, cloned]);
        let copy = e.mem.u32(slot.addr());
        let mut result = 0;
        if copy != 0 {
            typed_call!(FAMILY,0x00c6_b980, crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(e, Ptr::new(collision), Ptr::new(0u32)));
            let memory = typed_call!(FAMILY,0x00c7_4ea0, crate::havok::dispatch_ops::bhkragdollcontroller::aligns_up_and_stores_the_distance_below(e, 0x40u32));
            let created = if memory != 0 {
                typed_call!(FAMILY,0x00cb_38c0, crate::havok::object_ops::bhkrigidbodyt::bhk_rigid_body_t_constructor(e, Ptr::new(memory), Ptr::new(copy))).addr()
            } else {
                0
            };
            e.with_stack(0x20, |e, vectors| {
                let position = vectors.addr();
                let rotation = vectors.addr() + 0x10;
                e.vcall(copy, 0xd4, &args![position]);
                e.vcall(copy, 0xd8, &args![rotation]);
                let position = e.mem.bytes(position, 16);
                let rotation = e.mem.bytes(rotation, 16);
                e.mem.write(created + 0x30, &position);
                e.mem.write(created + 0x20, &rotation);
            });
            e.vcall(created, 0xdc, &args![GLOBAL_ZERO_VECTOR]);
            e.vcall(created, 0xe0, &args![GLOBAL_BODY_ZERO_ARGUMENT]);
            typed_call!(FAMILY,0x00c6_b980, crate::havok::dispatch_ops::bhknicollisionobject::bhk_ni_collision_object_set_world_object(e, Ptr::new(collision), Ptr::new(created)));
            let count = e.call(INTERLOCKED_DECREMENT, &args![copy + 4]).i32();
            if count == 0 {
                e.vcall(copy, 4, &[]);
            }
            result = memory;
            e.mem.set_u32(slot.addr(), 0);
        }
        e.call(POINTER_RELEASE, &args![slot]);
        result
    })
}
fn move_body_to_other(e: &mut Engine, node: Ptr, other: Ptr, collision: u32, body: u32) {
    e.with_stack(0x80, |e, frame| {
        let transform = frame.addr();
        let transformed = frame.addr() + 0x40;
        let vector = frame.addr() + 0x50;
        let quaternion = frame.addr() + 0x60;
        let product = frame.addr() + 0x70;
        e.call(NI_TO_HK_TRANSFORM, &args![transform, node.addr() + 0x34]);
        let bias = read_vector(e, GLOBAL_QUATERNION_BIAS);
        let rotation = read_vector(e, body + 0x20);
        let position = read_vector(e, body + 0x30);
        let rotated = rotate_by_quaternion(rotation, position, bias, false);
        write_vector(e, vector, rotated);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(transformed),
                Ptr::new(transform),
                Ptr::new(vector)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_26e0,
            crate::havok::link_ops::hkquaternion::hk_quaternion_set(
                e,
                Ptr::new(quaternion),
                Ptr::new(transform)
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                Ptr::new(body + 0x20),
                Ptr::new(quaternion)
            )
        );
        let rotation = read_vector(e, body + 0x20);
        let moved = read_vector(e, transformed);
        let result = rotate_by_quaternion(rotation, moved, bias, true);
        write_vector(e, body + 0x30, result);
        let product_bytes = e.mem.bytes(product, 16);
        e.mem.write(body + 0x20, &product_bytes);
        e.call(SET_COLLISION_OBJECT, &args![other, collision]);
        e.call(SET_COLLISION_OBJECT, &args![node, 0u32]);
        let flags = e.mem.u32(node.addr() + 0x30);
        e.mem.set_u32(node.addr() + 0x30, (flags & !0x10) | 6);
    });
}
fn object_is_registered(e: &mut Engine, object: Ptr) -> bool {
    let record = e.call(OBJECT_RECORD, &args![object]).u32();
    record != 0 && e.mem.u32(record + 0xc) & 2 != 0
}
const BODY_ACCEPT_CHECK: u32 = 0x0043_b300;
const GLOBAL_BODY_CHECK_TABLE: u32 = 0x0126_83c8;
const GLOBAL_BODY_ZERO_ARGUMENT: u32 = 0x0126_83b0;
const GLOBAL_QUATERNION_BIAS: u32 = 0x010c_71e0;
const NI_TO_HK_TRANSFORM: u32 = 0x0056_df80;
const OBJECT_RECORD: u32 = 0x00c4_3490;
const POINTER_ASSIGN: u32 = 0x0063_3c90;
const POINTER_RELEASE: u32 = 0x0045_cec0;
fn read_vector(e: &mut Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn rotate_by_quaternion(q: [f32; 4], v: [f32; 4], bias: [f32; 4], negate_cross: bool) -> [f32; 4] {
    let product = [v[0] * q[0], v[1] * q[1], v[2] * q[2], v[3] * q[3]];
    let dot = product[2] + (product[1] + product[0]);
    let first = [v[1] * q[2], v[2] * q[0], v[0] * q[1], v[3] * q[3]];
    let second = [v[2] * q[1], v[0] * q[2], v[1] * q[0], v[3] * q[3]];
    let mut out = [0.0f32; 4];
    for lane in 0..4 {
        let cross = if negate_cross {
            first[lane] - second[lane]
        } else {
            second[lane] - first[lane]
        };
        let scaled = cross * q[3];
        let factor = (q[3] * q[3] + bias[lane]) * v[lane];
        let sum = factor + dot * q[lane];
        let total = scaled + sum;
        out[lane] = total + total;
    }
    out
}
fn write_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + u32::try_from(lane).expect("index fits in a game word") * 4,
            value,
        );
    }
}
const PHYSICS_CONTEXT_ADD_WORLD: u32 = 0x00cd_2530;
const PHYSICS_REGISTER_PROCESSES: u32 = 0x00cd_1ed0;
fn free_array_buffer(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, bytes: u32) {
    if capacity_word & 0x8000_0000 == 0 {
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;
const WORLD_DESTRUCTOR_VTABLE: u32 = 0x010c_40b4;
const GLOBAL_PARTIAL_FLUSH_DONE: u32 = 0x0126_77a2;
fn entity_add_flag(e: &mut Engine, owner: u32, object: Ptr) -> u32 {
    if e.global::<u8>(GLOBAL_ADD_ENTITY_CHECK) == 0 {
        return 1;
    }
    let kind = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object.addr());
        let record = e.call(ENTITY_OWNER_RECORD, &args![owner, slot]).u32();
        e.mem.u8(record) & 0x7f
    });
    if kind == 8 {
        return 1;
    }
    let tolerance = e.global::<f32>(GLOBAL_TOLERANCE);
    let position = e.call(OWNER_POSITION_VECTOR, &args![owner]).u32();
    if !near_zero_vector(e, position, tolerance) {
        return 1;
    }
    let rotation = e.call(OWNER_ROTATION_VECTOR, &args![owner]).u32();
    if near_zero_vector(e, rotation, tolerance) {
        0
    } else {
        1
    }
}
fn flush_entity_batch_partially(e: &mut Engine, this: Ptr<BhkWorld>) {
    if e.get(this, BhkWorld::iEntityBatchCount) >= 3000 {
        e.set(this, BhkWorld::iEntityBatchCount, 3000);
    }
    let count = e.get(this, BhkWorld::iEntityBatchCount);
    let limit = e.global::<u32>(GLOBAL_ENTITY_FLUSH_LIMIT);
    let take = count.min(limit);
    let remaining = count - take;
    let entities = e.get(this, BhkWorld::pEntityBatch).addr() + remaining * 4;
    typed_call!(FAMILY,0x00c6_74d0, crate::havok::world_ops::bhkworld::add_entity_batch_updates_owners_removes_ownerless_and_splits_once(e, this.cast::<()>(), Ptr::new(entities), take));
    e.set(this, BhkWorld::iEntityBatchCount, remaining);
    e.set_global(GLOBAL_PARTIAL_FLUSH_DONE, 1u8);
}
fn flush_pending_batches(e: &mut Engine, this: Ptr<BhkWorld>) {
    typed_call!(FAMILY,0x00c6_76e0, crate::havok::dispatch_ops::bhkworld::add_phantom_batch_clamps_the_count_even_without_a_world(e, this.cast()));
    typed_call!(
        FAMILY,
        0x00c6_aac0,
        crate::havok::patching_ops::bhkworld::action_batch_flush_clamps_and_skips_without_a_world(
            e,
            this.cast()
        )
    );
    typed_call!(FAMILY,0x00c6_7850, crate::havok::world_ops::bhkworld::add_constraint_batch_waits_for_entities_and_checks_islands(e, this.cast()));
}
fn owner_of_kind(e: &mut Engine, object: u32, kind: u8) -> Option<u32> {
    if e.mem.u8(object + 0x28) != kind {
        return None;
    }
    let base = object.wrapping_add(0x10);
    let target = base.wrapping_add_signed(e.mem.i8(base + 0x10) as i32);
    if target == 0 {
        return None;
    }
    let owner = e.mem.u32(target + 0xc);
    (owner != 0).then_some(owner)
}
const ENTITY_OWNER_RECORD: u32 = 0x0043_b4f0;
const GLOBAL_ADD_ENTITY_CHECK: u32 = 0x011b_0c44;
const GLOBAL_ENTITY_FLUSH_LIMIT: u32 = 0x011a_fe80;
const OWNER_POSITION_VECTOR: u32 = 0x0056_0d80;
const OWNER_ROTATION_VECTOR: u32 = 0x0056_0e10;
// Typed from 00c67430
pub fn snapshot_save_returns_the_result_byte_and_closes_the_stream(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> bool {
    e.with_stack(0x10, |e, stream| {
        typed_call!(
            FAMILY,
            0x00cc_04d0,
            crate::havok::object_ops::hkostream::opens_its_writer_through_the_file_system(
                e, stream, name
            )
        );
        let stream_field = e.mem.u32(stream.addr() + 8);
        let world = hk_world(e, this);
        e.with_stack(4, |e, result| {
            e.mem.set_u32(result.addr(), name);
            // 00c67493: the cdecl `hkpHavokSnapshot::save` takes six words (ADD ESP,0x18):
            // the three pushed last and, pushed first, 0, 0 and a word whose low byte is set
            // to 0 (its upper bytes are the leftover ECX; the save reads only the low byte,
            // `fn(.., flag.to_le_bytes()[0], ..)`).
            e.call(
                0x00cc_0d60,
                &args![result, world, stream_field, 0u32, 0u32, 0u32],
            );
            let saved = e.mem.u8(result.addr()) != 0;
            typed_call!(
                FAMILY,
                0x00cc_00e0,
                crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                    e,
                    stream.cast()
                )
            );
            saved
        })
    })
}

// Typed from 00c674d0
pub fn add_entity_batch_updates_owners_removes_ownerless_and_splits_once(
    e: &mut Engine,
    this: Ptr,
    entities: Ptr,
    count: u32,
) {
    let scope = enter_scope(e);
    let world = hk_world(e, this);
    if world == 0 {
        leave_scope(e, scope);
        return;
    }
    // The hitch log's timer and count (main only; no effect on the game): the queued bodies added to the world as
    // one batch, their broad-phase inserts included.
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::HavokBodiesAddNs);
    if !engine_core::real_threads::on_other_game_thread() {
        engine_core::hitch::add(
            engine_core::hitch::Count::HavokBodiesAdded,
            u64::from(count),
        );
    }
    typed_call!(
        FAMILY,
        0x00c9_4bd0,
        crate::havok::hkpworld_l::add_entity_batch(
            e,
            Ptr::new(world),
            entities.addr(),
            count as i32,
            0u32 as i32
        )
    );
    let mut island_split = false;
    let tolerance = if count != 0 {
        e.global::<f32>(GLOBAL_TOLERANCE)
    } else {
        0.0
    };
    for index in 0..count {
        let entity = e.mem.u32(entities.addr() + index * 4);
        let target = entity_owner_target(e, entity);
        let mut owner = 0;
        if target != 0 {
            owner = e.mem.u32(target + 0xc);
            if owner != 0 {
                let flags = e.mem.u32(owner + 0x10);
                e.mem.set_u32(owner + 0x10, flags & !0x10);
            }
        }
        if owner == 0 {
            e.with_stack(4, |e, out| {
                typed_call!(
                    FAMILY,
                    0x00c9_1620,
                    crate::havok::hkpworld_i::remove_entity(
                        e,
                        Ptr::new(world),
                        out,
                        Ptr::new(entity)
                    )
                );
            });
        }
        if !island_split {
            let entity = e.mem.u32(entities.addr() + index * 4);
            let island = e.mem.u32(entity + 0xcc);
            if island != 0 && e.mem.u16(island + 0x20) != 0xffff {
                if e.global::<u8>(GLOBAL_ISLAND_SPLIT_FLAG) != 0 {
                    let first = e.mem.u32(island + 0x48);
                    let second = e.mem.u32(island + 0x4c);
                    typed_call!(
                        FAMILY,
                        0x00c9_2a80,
                        crate::havok::hkpworld_e::simulation_time_record(
                            e,
                            Ptr::new(world),
                            first,
                            second
                        )
                    );
                }
                e.call(0x00cb_6e70, &args![world, island]);
                island_split = true;
            }
        }
        let owner_object = if owner != 0 { e.mem.u32(owner + 8) } else { 0 };
        let first_vector = if owner_object != 0 {
            owner_object + 0x1b0
        } else {
            GLOBAL_ZERO_VECTOR
        };
        let mut activate = !near_zero_vector(e, first_vector, tolerance);
        if !activate {
            let second_vector = if owner_object != 0 {
                owner_object + 0x1c0
            } else {
                GLOBAL_ZERO_VECTOR
            };
            activate = !near_zero_vector(e, second_vector, tolerance);
        }
        if activate && owner_object != 0 {
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(owner_object))
            );
        }
        let entity = e.mem.u32(entities.addr() + index * 4);
        e.call(HAVOK_RELEASE, &args![entity]);
    }
    clear_pointers(e, entities.addr(), count);
    leave_scope(e, scope);
}

// Typed from 00c67850
pub fn add_constraint_batch_waits_for_entities_and_checks_islands(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
    if count != 0 && e.get(this, BhkWorld::iEntityBatchCount) == 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iConstraintInstanceBatchCount) {
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 && e.mem.u32(constraint + 8) == 0 {
                    let first = e.mem.u32(constraint + 0x14);
                    let second = e.mem.u32(constraint + 0x18);
                    if (first == 0 || e.mem.u32(first + 0xcc) != 0)
                        && (second == 0 || e.mem.u32(second + 0xcc) != 0)
                    {
                        typed_call!(
                            FAMILY,
                            0x00c9_7d30,
                            crate::havok::hkpworld_h::add_constraint(
                                e,
                                Ptr::new(world),
                                constraint
                            )
                        );
                    }
                }
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 {
                    e.call(HAVOK_RELEASE, &args![constraint]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
            let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c679a0
pub fn entity_removal_flush_clears_flag_five_releases_and_empties(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 3000);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
            typed_call!(
                FAMILY,
                0x00c9_51b0,
                crate::havok::hkpworld_k::remove_entity_batch(
                    e,
                    Ptr::new(world),
                    array,
                    count as i32
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iEntityRemoveBatchCount) {
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                clear_entity_removal_flag(e, entity);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![entity]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67aa0
pub fn bhk_world_remove_batched_entities_partial(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 3000);
        }
        let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
        let taken = e
            .global::<u32>(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT)
            .min(count);
        let first = count - taken;
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            typed_call!(
                FAMILY,
                0x00c9_51b0,
                crate::havok::hkpworld_k::remove_entity_batch(
                    e,
                    Ptr::new(world),
                    array + first * 4,
                    taken as i32
                )
            );
            let mut index = first;
            while index < e.get(this, BhkWorld::iEntityRemoveBatchCount) {
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                clear_entity_removal_flag(e, entity);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![entity]);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                e.mem.set_u32(array + index * 4, 0);
                index += 1;
            }
            e.set(this, BhkWorld::iEntityRemoveBatchCount, first);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67bc0
pub fn phantom_removal_flush_clears_flag_five(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iPhantomBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            typed_call!(
                FAMILY,
                0x00c9_5800,
                crate::havok::hkpworld_l::remove_phantom_batch(
                    e,
                    Ptr::new(world),
                    array,
                    count as i32
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iPhantomBatchCount) {
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                if phantom != 0 {
                    let body = e.mem.u32(phantom + 0xc);
                    if body != 0 {
                        let flags = e.mem.u8(body + 0x14);
                        e.mem.set_u8(body + 0x14, flags & 0xdf);
                    }
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![phantom]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iPhantomBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67cd0
pub fn action_removal_flush_removes_only_actions_with_a_world(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iActionBatchCount);
    if count != 0 {
        if count >= 100 {
            e.set(this, BhkWorld::iActionBatchCount, 100);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iActionBatchCount) {
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                let action = e.mem.u32(array + index * 4);
                if action != 0 && e.mem.u32(action + 8) != 0 {
                    typed_call!(
                        FAMILY,
                        0x00c9_7f50,
                        crate::havok::hkpworld_c::remove_action(e, Ptr::new(world), action)
                    );
                }
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                let action = e.mem.u32(array + index * 4);
                if action != 0 {
                    e.call(HAVOK_RELEASE, &args![action]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pActionBatch).addr();
            let count = e.get(this, BhkWorld::iActionBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iActionBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67df0
pub fn constraint_removal_flush_removes_only_constraints_with_a_world(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iConstraintInstanceBatchCount) {
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 && e.mem.u32(constraint + 8) != 0 {
                    e.with_stack(4, |e, out| {
                        typed_call!(
                            FAMILY,
                            0x00c9_7e80,
                            crate::havok::hkpworld_g::remove_constraint(
                                e,
                                Ptr::new(world),
                                out,
                                constraint
                            )
                        );
                    });
                }
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 {
                    e.call(HAVOK_RELEASE, &args![constraint]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
            let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67f20
pub fn list_clear_destroys_following_nodes_then_releases_the_head(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 4) != 0 {
        loop {
            let node = e.mem.u32(this.addr() + 4);
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(node + 4, 0);
            let node = e.mem.u32(this.addr() + 4);
            if node != 0 {
                typed_call!(
                    FAMILY,
                    0x00c6_8ae0,
                    crate::havok::world_ops::bhkworld::list_destructor_body_clears_the_list_once(
                        e,
                        Ptr::new(node)
                    )
                );
                e.call(HEAP_FREE, &args![HEAP_SINGLETON, node]);
            }
            e.mem.set_u32(this.addr() + 4, next);
            if next == 0 {
                break;
            }
        }
    }
    let head = e.mem.u32(this.addr());
    if head != 0 {
        let count = e.call(INTERLOCKED_DECREMENT, &args![head + 4]).i32();
        if count == 0 {
            e.vcall(head, 4, &[]);
        }
        e.mem.set_u32(this.addr(), 0);
    }
}

// Typed from 00c67fc0
pub fn thread_state_element_and_table_constructors(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    typed_call!(
        FAMILY,
        0x00c8_5770,
        crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(
            e,
            Ptr::new(this.addr() + 4)
        )
    );
    this
}

// Typed from 00c67fe0
pub fn thread_state_element_and_table_constructors_ov2(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(INITIALIZE_CRITICAL_SECTION, &args![this]);
    e.call(
        0x00ec_782f,
        &args![
            this.addr() + 0x18,
            0x2cu32,
            0x10u32,
            0x00c6_7fc0u32,
            0x00a2_9680u32
        ],
    );
    e.mem.set_u32(this.addr() + 0x2d8, 0);
    this
}

// Typed from 00c68050
pub fn bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(
    e: &mut Engine,
    this: Ptr,
) {
    e.call(ENTER_CRITICAL_SECTION, &args![this]);
    let used = e.mem.i32(this.addr() + 0x2d8);
    if used < 0x10 {
        let scope = enter_scope(e);
        let element = this
            .addr()
            .wrapping_add((used as u32).wrapping_mul(0x2c))
            .wrapping_add(0x18);
        let memory_system = typed_call!(
            FAMILY,
            0x00cb_bfc0,
            crate::havok::sdk::hkmemorysystem::hk_memory_system_get_instance(e)
        );
        // 00c680cb: the third word is a by-value flags struct (PUSH ECX; MOV [ESP],1), pushed
        // first: threadInit's flags = 1.
        e.vcall(
            memory_system,
            0xc,
            &args![element + 4, 0x010c_3c2cu32, 1u32],
        );
        typed_call!(
            FAMILY,
            0x00cb_b930,
            crate::havok::group_ops::hkbasesystem::hk_base_system_init_thread(e, element + 4)
        );
        let allocator = e.mem.u32(element + 0x14);
        let block = e.vcall(allocator, 4, &args![0x5000u32]).u32();
        e.mem.set_u32(element + 0x28, block);
        e.mem.set_u32(element + 8, block);
        e.mem.set_u32(element + 4, block);
        e.mem.set_u32(element + 0xc, block.wrapping_add(0x5000));
        let thread = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
        e.mem.set_u32(element, thread);
        let used = e.mem.i32(this.addr() + 0x2d8);
        e.mem.set_i32(this.addr() + 0x2d8, used.wrapping_add(1));
        leave_scope(e, scope);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00c68150
pub fn thread_state_element_and_table_constructors_ov3(e: &mut Engine, this: Ptr) {
    e.call(
        0x00ec_5fce,
        &args![this.addr() + 0x18, 0x2cu32, 0x10u32, 0x00a2_9680u32],
    );
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00c681b0
pub fn bhk_on_startup_callback_operator(e: &mut Engine) {
    typed_call!(FAMILY,0x00c6_8050, crate::havok::world_ops::bhkworld::bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(e, Ptr::new(0x0126_7830)));
}

// Typed from 00c68230
pub fn bhk_world_init_system(e: &mut Engine) {
    const ALLOCATOR_INITIALIZED: u32 = 0x0126_7b58;
    const ALLOCATOR_STORAGE: u32 = 0x0126_7b54;
    const MEMORY_SYSTEM_STORAGE: u32 = 0x0120_4410;
    const BUFFER: u32 = 0x0120_77a0;
    let scope = enter_scope(e);
    if e.global::<u8>(0x0126_8414) == 0 {
        if e.global::<u32>(ALLOCATOR_INITIALIZED) & 1 == 0 {
            let flags = e.global::<u32>(ALLOCATOR_INITIALIZED);
            e.set_global(ALLOCATOR_INITIALIZED, flags | 1);
            e.set_global(ALLOCATOR_STORAGE, ALLOCATOR_VTABLE);
            e.call(0x00ec_658f, &args![0x00fd_dd40u32]);
        }
        e.with_stack(8, |e, frame| {
            e.call(0x00cb_bfa0, &args![frame]);
            e.mem.set_u32(frame.addr(), 0);
            let system = typed_call!(FAMILY,0x00cd_0a60, crate::havok::object_ops::hkfreelistmemorysystem::hk_free_list_memory_system_hk_free_list_memory_system(e, Ptr::new(MEMORY_SYSTEM_STORAGE))).addr();
            typed_call!(FAMILY,0x00cd_06c0, crate::havok::scalar::set_paired_values(e, Ptr::new(system), ALLOCATOR_STORAGE));
            e.set_global(GLOBAL_MEMORY_SYSTEM, system);
            typed_call!(FAMILY,0x00cb_bfb0, crate::havok::sdk::hkmemorysystem::the_instance_setter_stores_its_argument_in_the_global(e, system));
            let system = e.global::<u32>(GLOBAL_MEMORY_SYSTEM);
            let router = e.vcall(system, 4, &args![frame, 1u32]).u32();
            let middle = e.mem.u32(router + 0x10);
            e.mem.set_u32(router + 0xc, middle);
            e.mem.set_u32(router + 0x18, middle);
            e.mem.set_u32(router + 4, BUFFER);
            e.mem.set_u32(router, BUFFER);
            e.mem.set_u32(router + 8, BUFFER + 0x60000);
            typed_call!(FAMILY,0x00cb_bb10, crate::havok::group_ops::hkbasesystem::start_up_makes_the_objects_and_runs_once(e, router, 0x0084_cbd0u32, 0u32));
        });
        e.call(0x00c8_28f0, &[]);
        let memory = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(memory + 0x10);
        let filter = e.vcall(allocator, 4, &args![0x30u32]).u32();
        e.mem.set_u16(filter + 4, 0x30);
        typed_call!(FAMILY,0x00cb_fba0, crate::havok::dispatch_ops::support_90_constructor_writes_the_final_table_words::constructor_writes_the_final_table_words(e, Ptr::new(filter)));
        e.mem.set_u32(filter, 0x010c_3c18);
        e.mem.set_u32(filter + 8, 0x010c_3c0c);
        e.mem.set_u32(filter + 0xc, 0x010c_3bf8);
        e.mem.set_u32(filter + 0x10, 0x010c_3bec);
        e.mem.set_u32(filter + 0x14, 0x010c_3be0);
        e.set_global(GLOBAL_COLLISION_FILTER, filter);
        for (name, creator) in BHK_STREAM_LOADERS {
            e.call(0x00a6_4900, &args![name, creator]);
        }
        if e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM) == 0 {
            let memory = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, 0x1cu32]).u32();
            let system = if memory != 0 {
                e.call(0x00cb_f400, &args![memory]).u32()
            } else {
                0
            };
            e.set_global(GLOBAL_MULTITHREADED_SYSTEM, system);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c687b0
pub fn bhk_world_create_cinfo(e: &mut Engine, this: Ptr<BhkWorld>, created: Ptr) -> Ptr {
    let scope = enter_scope(e);
    let missing = e.get(this, BhkWorld::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let memory = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(memory + 0x10);
        let object = e.vcall(allocator, 4, &args![0xf0u32]).u32();
        e.mem.set_u16(object + 4, 0xf0);
        let built = typed_call!(FAMILY,0x00c6_81c0, crate::havok::dispatch_ops::bhkworld::world_cinfo_constructor_sets_defaults_from_the_executable_constants(e, Ptr::new(object))).cast::<()>().addr();
        let info = if built != 0 { built + 0xf0 } else { 0 };
        let has_object = e.mem.u32(this.addr() + 8) != 0;
        e.set(this, BhkWorld::pInfo, Ptr::new(info));
        if has_object {
            let base = if info != 0 { info - 0xf0 } else { 0 };
            let world = hk_world(e, this.cast());
            if world != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1c50,
                    crate::havok::hkpworld_h::apply_cinfo(e, Ptr::new(world), Ptr::new(base))
                );
            }
        }
    }
    let info = e.get(this, BhkWorld::pInfo);
    leave_scope(e, scope);
    info
}

// Typed from 00c688b0
pub fn bhk_world_update_debug_color(e: &mut Engine, this: Ptr<BhkWorld>) {
    if !e.get(this, BhkWorld::pDebugger).is_null() {
        let mut remaining = e.get(this, BhkWorld::debugColorCount);
        if remaining != 0 {
            loop {
                remaining -= 1;
                let array = e.get(this, BhkWorld::debugColorData).addr();
                let first = e.mem.u32(array + remaining * 8);
                let second = e.mem.u32(array + remaining * 8 + 4);
                let target = e.global::<u32>(0x0126_81e0);
                typed_call!(
                    FAMILY,
                    0x00c9_84a0,
                    crate::havok::object_ops::hkdebugdisplay::hk_debug_display_set_geometry_color(
                        e,
                        Ptr::new(target),
                        second,
                        first,
                        0u32
                    )
                );
                if remaining == 0 {
                    break;
                }
            }
        }
    }
    e.set(this, BhkWorld::debugColorCount, 0);
}

// Typed from 00c68a00
pub fn removal_flush_order_depends_on_the_partial_flag(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    partial: u8,
) {
    typed_call!(FAMILY,0x00c6_7df0, crate::havok::world_ops::bhkworld::constraint_removal_flush_removes_only_constraints_with_a_world(e, this.cast()));
    typed_call!(
        FAMILY,
        0x00c6_7cd0,
        crate::havok::world_ops::bhkworld::action_removal_flush_removes_only_actions_with_a_world(
            e,
            this.cast()
        )
    );
    typed_call!(
        FAMILY,
        0x00c6_7bc0,
        crate::havok::world_ops::bhkworld::phantom_removal_flush_clears_flag_five(e, this.cast())
    );
    if partial != 0 {
        typed_call!(
            FAMILY,
            0x00c6_7aa0,
            crate::havok::world_ops::bhkworld::bhk_world_remove_batched_entities_partial(
                e,
                this.cast()
            )
        );
    } else {
        typed_call!(FAMILY,0x00c6_79a0, crate::havok::world_ops::bhkworld::entity_removal_flush_clears_flag_five_releases_and_empties(e, this.cast()));
    }
}

// Typed from 00c68a40
pub fn flush_of_entity_additions_clamps_and_empties_the_batch(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityBatchCount, 3000);
        }
        let array = e.get(this, BhkWorld::pEntityBatch);
        let count = e.get(this, BhkWorld::iEntityBatchCount);
        typed_call!(FAMILY,0x00c6_74d0, crate::havok::world_ops::bhkworld::add_entity_batch_updates_owners_removes_ownerless_and_splits_once(e, this.cast::<()>(), array, count));
        e.set(this, BhkWorld::iEntityBatchCount, 0);
    }
    leave_scope(e, scope);
}

// Typed from 00c68ae0
pub fn list_destructor_body_clears_the_list_once(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY,0x00c6_7f20, crate::havok::world_ops::bhkworld::list_clear_destroys_following_nodes_then_releases_the_head(e, this));
    let head = e.mem.u32(this.addr());
    if head != 0 {
        let count = e.call(INTERLOCKED_DECREMENT, &args![head + 4]).i32();
        if count == 0 {
            e.vcall(head, 4, &[]);
        }
    }
}

// Typed from 00c68bc0
pub fn bhk_world_cinfo_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x0055_3540, &args![this]);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = e.mem.u16(this.addr() + 4) as u32;
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00c68bf0
pub fn bhk_world_remove(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    let body = e.mem.u32(object.addr() + 0xc);
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if body == 0 {
            return true;
        }
        let flags = e.mem.u32(body + 0x10);
        if flags & 0x30 != 0 {
            return true;
        }
        e.mem.set_u32(body + 0x10, flags | 0x20);
        if e.get(this, BhkWorld::iEntityRemoveBatchCount) >= 0xbb8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
        let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(
            this,
            BhkWorld::iEntityRemoveBatchCount,
            count.wrapping_add(1),
        );
        return true;
    }
    if body == 0 || e.mem.u8(body + 0x10) & 0x30 != 0 {
        return true;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), object.addr());
        let result = typed_call!(
            FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), out, object)
        )
        .addr();
        e.mem.u8(result) != 0
    })
}

// Typed from 00c68cb0
pub fn bhk_world_remove_ov2(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    let body = e.mem.u32(object.addr() + 0xc);
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if body == 0 {
            return true;
        }
        let flags = e.mem.u8(body + 0x14);
        if flags & 0x30 != 0 {
            return true;
        }
        e.mem.set_u8(body + 0x14, flags | 0x20);
        if e.get(this, BhkWorld::iPhantomBatchCount) >= 0xc8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iPhantomBatchCount);
        let array = e.get(this, BhkWorld::pPhantomBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(this, BhkWorld::iPhantomBatchCount, count.wrapping_add(1));
        return true;
    }
    if body != 0 && e.mem.u8(body + 0x14) & 0x30 == 0 {
        typed_call!(
            FAMILY,
            0x00c9_2c70,
            crate::havok::hkpworld_h::remove_phantom(e, Ptr::new(world), object.addr())
        );
    }
    true
}

// Typed from 00c68d50
pub fn bhk_world_remove_ov3(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if e.get(this, BhkWorld::iConstraintInstanceBatchCount) >= 0xc8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
        let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(
            this,
            BhkWorld::iConstraintInstanceBatchCount,
            count.wrapping_add(1),
        );
    } else {
        e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), object.addr());
            typed_call!(
                FAMILY,
                0x00c9_7e80,
                crate::havok::hkpworld_g::remove_constraint(e, Ptr::new(world), out, object.addr())
            );
        });
    }
    true
}

// Typed from 00c68f00
pub fn end_of_batch_removal_flushes_when_the_level_reaches_zero(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    partial: u8,
) {
    let level = e.get(this, BhkWorld::iBatchRemove);
    if level != 0 {
        e.set(this, BhkWorld::iBatchRemove, level - 1);
        if level - 1 == 0 {
            typed_call!(
                FAMILY,
                0x00c6_8a00,
                crate::havok::world_ops::bhkworld::removal_flush_order_depends_on_the_partial_flag(
                    e,
                    this.cast(),
                    partial
                )
            );
        }
    } else if e.get(this, BhkWorld::iEntityRemoveBatchCount) != 0 && partial == 0 {
        typed_call!(FAMILY,0x00c6_79a0, crate::havok::world_ops::bhkworld::entity_removal_flush_clears_flag_five_releases_and_empties(e, this.cast()));
    }
}

// Typed from 00c68f50
pub fn bs_simple_list_ni_pointer_bhk_action_remove(e: &mut Engine, this: Ptr, item: Ptr) {
    let target = e.mem.u32(item.addr());
    if target == 0 {
        return;
    }
    let second = e.mem.u32(this.addr() + 4);
    if second == 0 && e.mem.u32(this.addr()) == 0 {
        return;
    }
    let mut previous = this.addr();
    let mut node = this.addr();
    loop {
        if e.mem.u32(node) == target {
            if node == this.addr() {
                if second != 0 {
                    let after = e.mem.u32(second + 4);
                    e.mem.set_u32(this.addr() + 4, after);
                    typed_call!(
                        FAMILY,
                        0x00c6_63d0,
                        crate::havok::bodies::ref_assign(e, this, Ptr::new(second))
                    );
                    e.mem.set_u32(second + 4, 0);
                    typed_call!(FAMILY,0x00c6_8ae0, crate::havok::world_ops::bhkworld::list_destructor_body_clears_the_list_once(e, Ptr::new(second)));
                    e.call(HEAP_FREE, &args![HEAP_SINGLETON, second]);
                } else {
                    let head = e.mem.u32(this.addr());
                    if head != 0 {
                        let count = e.call(INTERLOCKED_DECREMENT, &args![head + 4]).i32();
                        if count == 0 {
                            e.vcall(head, 4, &[]);
                        }
                        e.mem.set_u32(this.addr(), 0);
                    }
                }
            } else {
                let after = e.mem.u32(node + 4);
                e.mem.set_u32(previous + 4, after);
                e.mem.set_u32(node + 4, 0);
                typed_call!(
                    FAMILY,
                    0x00c6_8ae0,
                    crate::havok::world_ops::bhkworld::list_destructor_body_clears_the_list_once(
                        e,
                        Ptr::new(node)
                    )
                );
                e.call(HEAP_FREE, &args![HEAP_SINGLETON, node]);
            }
            return;
        }
        previous = node;
        node = e.mem.u32(node + 4);
        if node == 0 {
            return;
        }
    }
}

// Typed from 00c69010
pub fn world_constructor_initialises_fields_and_arrays(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    cinfo: Ptr,
) -> Ptr<BhkWorld> {
    let base = this.addr();
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this.cast()));
    e.set(this, BhkWorld::pInfo, Ptr::NULL);
    e.mem.set_u32(base, 0x010c_40b4);
    e.set(this, BhkWorld::pDebugger, Ptr::NULL);
    e.set(this, BhkWorld::bAdded, false);
    e.set(this, BhkWorld::bEnabled, false);
    e.set(this, BhkWorld::bDebugDisplay, false);
    for offset in [0x18, 0x1c, 0x20, 0x24, 0x28, 0x30, 0x38, 0x40, 0x48, 0x50] {
        e.mem.set_u32(base + offset, 0);
    }
    let zero_vector = e.mem.bytes(GLOBAL_ZERO_VECTOR, 16);
    e.mem.write(base + 0x60, &zero_vector);
    e.mem.set_u32(base + 0x70, 0);
    e.mem.set_u32(base + 0x74, 0);
    e.mem.set_u32(base + 0x78, 0x8000_0000);
    e.mem.set_u32(base + 0x7c, 0);
    e.mem.set_u32(base + 0x80, 0);
    e.mem.set_u32(base + 0x84, 0x8000_0000);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0);
    let scope = enter_scope(e);
    let worlds = e.global::<u32>(GLOBAL_WORLD_COUNT);
    e.set_global(GLOBAL_WORLD_COUNT, worlds.wrapping_add(1));
    for (field, size) in [
        (0x2cu32, 12000u32),
        (0x34, 800),
        (0x3c, 400),
        (0x44, 800),
        (0x4c, 12000),
    ] {
        let block = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, size]).u32();
        e.mem.set_u32(base + field, block);
        e.call(MEMSET, &args![block, 0u32, size]);
    }
    let tau_ratio = e.global::<f32>(0x0126_7b38);
    e.set_global(0x0126_7b38, if tau_ratio < 1.0 { tau_ratio } else { 1.0 });
    typed_call!(FAMILY,0x00c6_7f20, crate::havok::world_ops::bhkworld::list_clear_destroys_following_nodes_then_releases_the_head(e, Ptr::<()>::new(base + 0x90)));
    let cinfo_base: Ptr = if cinfo.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(cinfo.addr() + 0xf0)
    };
    typed_call!(
        FAMILY,
        0x00c6_6c90,
        crate::havok::dispatch_ops::bhkworld::bhk_world_init(e, this.cast(), cinfo_base)
    );
    let world = hk_world(e, this.cast());
    let tau = e.mem.f32(world + 0x1e4);
    e.set(this, BhkWorld::fOriginalTau, tau);
    let world = hk_world(e, this.cast());
    let damping = e.mem.f32(world + 0x1e8);
    e.set(this, BhkWorld::fOriginalDamping, damping);
    leave_scope(e, scope);
    this
}

// Typed from 00c69240
pub fn bhk_world_get_viewer_strings(e: &mut Engine, this: Ptr<BhkWorld>, strings: Ptr) {
    const COUNTERS: [(u32, u32); 8] = [
        (0x010c_41e4, 0x0126_77a4),
        (0x010c_41dc, 0x0126_8154),
        (0x010c_41d0, 0x0126_8188),
        (0x010c_41c4, 0x0126_81fc),
        (0x010c_41b8, 0x0126_81bc),
        (0x010c_41b0, 0x0126_80f8),
        (0x010c_41a4, 0x0126_8238),
        (0x010c_4190, 0x0126_8654),
    ];
    let scope = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_78c0,
        crate::havok::query_ops::bhkserializable::bhk_serializable_get_viewer_strings(
            e,
            this.cast(),
            strings
        )
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(0x0126_7824);
        let text = e.call(0x00a7_d330, &args![name]).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        let enabled = e.mem.u8(this.addr() + BhkWorld::bEnabled.off);
        e.mem.set_u8(slot.addr(), enabled);
        let word = e.mem.u32(slot.addr());
        let text = e.call(0x00a7_d370, &args![0x0109_c7d8u32, word]).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        let attached = !e.get(this, BhkWorld::pDebugger).is_null();
        e.mem.set_u8(slot.addr(), u8::from(attached));
        let word = e.mem.u32(slot.addr());
        let text = e.call(0x00a7_d370, &args![0x010c_41ecu32, word]).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        for (label, counter) in COUNTERS {
            let value = e.mem.u32(counter);
            let text = e.call(0x00a7_d510, &args![label, value]).u32();
            e.mem.set_u32(slot.addr(), text);
            append_viewer_string(e, strings, slot);
        }
    });
    leave_scope(e, scope);
}

// Typed from 00c69580
pub fn remove_action_updates_the_list_then_queues_or_removes(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    action: Ptr,
) -> bool {
    let scope = enter_scope(e);
    let world = hk_world(e, this.cast());
    if world == 0 || action.is_null() {
        leave_scope(e, scope);
        return false;
    }
    let reference = e.mem.u32(action.addr() + 0x10);
    if reference != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            e.call(INTERLOCKED_INCREMENT, &args![reference + 4]);
            typed_call!(
                FAMILY,
                0x00c6_8f50,
                crate::havok::world_ops::bhkworld::bs_simple_list_ni_pointer_bhk_action_remove(
                    e,
                    Ptr::<()>::new(this.addr() + 0x90),
                    slot
                )
            );
            let count = e.call(INTERLOCKED_DECREMENT, &args![reference + 4]).i32();
            if count == 0 {
                e.vcall(reference, 4, &[]);
            }
        });
    }
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if e.get(this, BhkWorld::iActionBatchCount) >= 0x64 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![action]);
        let count = e.get(this, BhkWorld::iActionBatchCount);
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        e.mem.set_u32(array + count * 4, action.addr());
        e.set(this, BhkWorld::iActionBatchCount, count.wrapping_add(1));
    } else {
        typed_call!(
            FAMILY,
            0x00c9_7f50,
            crate::havok::hkpworld_c::remove_action(e, Ptr::new(world), action.addr())
        );
    }
    leave_scope(e, scope);
    true
}

// Typed from 00c69960
pub fn bhk_world_add_objects_and_move_controller(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    node: Ptr,
    other: Ptr,
) -> bool {
    let scope = enter_scope(e);
    let mut added = false;
    if !node.is_null() && !other.is_null() && object_is_registered(e, other) {
        let mut found = 0u32;
        let holder = e.mem.u32(node.addr() + 0x1c);
        if holder != 0 {
            let collision = e.vcall(holder, 0x38, &[]).u32();
            if collision != 0 {
                let body = e.mem.u32(collision + 0x10);
                found = 1;
                if body != 0 && !e.vcall(collision, 0xb4, &[]).bool() {
                    e.set(this, BhkWorld::bAdded, true);
                    added = true;
                    if other != node {
                        let target = body_for_move(e, collision, body);
                        if target != 0 {
                            move_body_to_other(e, node, other, collision, target);
                        } else {
                            e.call(SET_COLLISION_OBJECT, &args![other, collision]);
                            e.call(SET_COLLISION_OBJECT, &args![node, 0u32]);
                            let identity = e.mem.bytes(GLOBAL_IDENTITY_MATRIX, 36);
                            e.mem.write(node.addr() + 0x34, &identity);
                            for offset in [0u32, 4, 8] {
                                let value = e.mem.u32(GLOBAL_IDENTITY_TRANSLATION + offset);
                                e.mem.set_u32(node.addr() + 0x58 + offset, value);
                            }
                            let flags = e.mem.u32(node.addr() + 0x30);
                            e.mem.set_u32(node.addr() + 0x30, (flags & !0x10) | 6);
                        }
                    }
                }
            }
        }
        e.with_stack(0x1c, |e, request| {
            let base = request.addr();
            e.mem.set_u32(base, this.addr());
            e.mem.set_u8(base + 4, 1);
            if e.global::<u8>(GLOBAL_ADD_PRELUDE_FLAG) != 0 {
                e.mem.set_u32(base + 8, 0xa);
                typed_call!(FAMILY,0x00c6_8e90, crate::havok::patching_ops::bhkworld::request_callback_table_dispatches_by_kind(e, other, request));
            }
            e.mem.set_u32(base + 8, 0);
            e.mem.set_u32(base + 0xc, found);
            e.mem.set_u32(base + 0x10, 0);
            e.mem.set_u32(base + 0x14, 0);
            e.mem.set_u32(base + 0x18, 1);
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE);
            if callback != 0 {
                typed_call!(FAMILY,0x00c6_8900, crate::havok::patching_ops::bhkworld::scene_visit_marks_flags_calls_back_and_recurses_into_children(e, other, request, callback));
            }
        });
    }
    leave_scope(e, scope);
    added
}

// Typed from 00c6a540
pub fn bhk_world_update_actions(e: &mut Engine, this: Ptr<BhkWorld>, delta: f32) {
    let head = this.addr() + 0x90;
    let mut node = head;
    while node != 0 {
        let next = e.mem.u32(node + 4);
        let item = e.mem.u32(node);
        if next == 0 && item == 0 {
            break;
        }
        let mut following = next;
        if item != 0 {
            if e.vcall(item, 0x94, &[]).u32() == 0 {
                if node == head {
                    following = node;
                }
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), item);
                    e.call(INTERLOCKED_INCREMENT, &args![item + 4]);
                    typed_call!(FAMILY,0x00c6_8f50, crate::havok::world_ops::bhkworld::bs_simple_list_ni_pointer_bhk_action_remove(e, Ptr::new(head), slot));
                    let count = e.call(INTERLOCKED_DECREMENT, &args![item + 4]).i32();
                    if count == 0 {
                        e.vcall(item, 4, &[]);
                    }
                });
            } else {
                e.vcall(item, 0xc4, &args![delta]);
            }
        }
        node = following;
    }
}

// Typed from 00c6a640
pub fn bhk_world_set_visual_debugger(e: &mut Engine, this: Ptr<BhkWorld>, enable: u8) {
    let scope = enter_scope(e);
    let debugger = e.get(this, BhkWorld::pDebugger);
    if enable == 0 {
        if !debugger.is_null() {
            hk_world(e, this.cast());
            e.call(HAVOK_RELEASE, &args![debugger]);
            e.set(this, BhkWorld::pDebugger, Ptr::NULL);
        }
    } else if debugger.is_null() {
        e.with_stack(12, |e, contexts| {
            let base = contexts.addr();
            e.mem.set_u32(base, 0);
            e.mem.set_u32(base + 4, 0);
            e.mem.set_u32(base + 8, 0x8000_0000);
            e.call(PHYSICS_REGISTER_PROCESSES, &[]);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let memory = e.vcall(allocator, 4, &args![0x90u32]).u32();
            e.mem.set_u16(memory + 4, 0x90);
            let context = typed_call!(FAMILY,0x00cd_25d0, crate::havok::scene_ops::hkpphysicscontext::the_constructor_builds_the_vtables_and_the_empty_arrays(e, Ptr::new(memory))).addr();
            let world = hk_world(e, this.cast());
            e.call(PHYSICS_CONTEXT_ADD_WORLD, &args![context, world]);
            let entry = if context != 0 { context + 8 } else { 0 };
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
            if e.mem.u32(base + 4) == capacity {
                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), contexts, 4u32 as i32));
            }
            let size = e.mem.u32(base + 4);
            let data = e.mem.u32(base);
            e.mem.set_u32(data + size * 4, entry);
            e.mem.set_u32(base + 4, size + 1);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let memory = e.vcall(allocator, 4, &args![0x90u32]).u32();
            e.mem.set_u16(memory + 4, 0x90);
            let created = typed_call!(FAMILY,0x00cd_1780, crate::havok::agent_ops::hkvisualdebugger::hk_visual_debugger_hk_visual_debugger(e, Ptr::new(memory), contexts, 0u32)).addr();
            e.set(this, BhkWorld::pDebugger, Ptr::new(created));
            typed_call!(FAMILY,0x00cd_0d00, crate::havok::agent_ops::hkvisualdebugger::hk_visual_debugger_serve(e, Ptr::new(created), 0x61a9u32));
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity_word = e.mem.u32(base + 8);
            let data = e.mem.u32(base);
            e.mem.set_u32(base + 4, 0);
            free_array_buffer(
                e,
                allocator,
                data,
                capacity_word,
                (capacity_word & 0x3fff_ffff) * 4,
            );
        });
    }
    leave_scope(e, scope);
}

// Typed from 00c6a870
pub fn bhk_world_deactivate_all_islands(e: &mut Engine, this: Ptr) {
    let world = hk_world(e, this);
    if world == 0 {
        return;
    }
    hk_world(e, this);
    e.call(CLEANUP_DIRTY_ISLANDS, &args![world]);
    hk_world(e, this);
    let mut data = 0u32;
    let mut capacity_word = 0x8000_0000u32;
    hk_world(e, this);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let count = e.mem.i32(world + 0x2c);
    if count > 0 {
        let allocator = e.mem.u32(router + 0x10);
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem.set_i32(size.addr(), count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        data = block;
        capacity_word = (granted.wrapping_add((granted >> 31) & 3) >> 2) as u32;
    }
    let source = e.mem.u32(world + 0x28);
    for index in 0..count.max(0) as u32 {
        let island = e.mem.u32(source + index * 4);
        e.mem.set_u32(data + index * 4, island);
    }
    hk_world(e, this);
    let tolerance = e.global::<f32>(GLOBAL_TOLERANCE);
    for index in 0..count.max(0) as u32 {
        let island = e.mem.u32(data + index * 4);
        let bodies = e.mem.i32(island + 0x4c);
        let mut moving = false;
        let mut body_index = 0;
        while body_index < bodies && !moving {
            let bodies_array = e.mem.u32(island + 0x48);
            let body = e.mem.u32(bodies_array + body_index as u32 * 4);
            if !near_zero_vector(e, body + 0x1b0, tolerance)
                || !near_zero_vector(e, body + 0x1c0, tolerance)
            {
                moving = true;
            }
            body_index += 1;
        }
        if !moving {
            hk_world(e, this);
            typed_call!(FAMILY,0x00cb_5420, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_mark_island_inactive(e, Ptr::new(world), Ptr::new(island)));
            hk_world(e, this);
        }
    }
    hk_world(e, this);
    e.call(CLEANUP_DIRTY_ISLANDS, &args![world]);
    hk_world(e, this);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 4,
    );
}

// Typed from 00c6aca0
pub fn destructor_body_tears_the_world_down_in_order(e: &mut Engine, this: Ptr<BhkWorld>) {
    let base = this.addr();
    e.mem.set_u32(base, WORLD_DESTRUCTOR_VTABLE);
    let scope = enter_scope(e);
    let worlds = e.global::<u32>(GLOBAL_WORLD_COUNT);
    e.set_global(GLOBAL_WORLD_COUNT, worlds.wrapping_sub(1));
    let debugger = e.get(this, BhkWorld::pDebugger);
    if !debugger.is_null() {
        hk_world(e, this.cast());
        e.call(HAVOK_RELEASE, &args![debugger]);
        e.set(this, BhkWorld::pDebugger, Ptr::NULL);
    }
    e.mem.set_u32(scope.0 + SCOPE_WORD, 0x10);
    hk_world(e, this.cast());
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    for field in [0x2cu32, 0x34, 0x3c, 0x44, 0x4c] {
        let block = e.mem.u32(base + field);
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, block]);
    }
    let mut index = 0;
    while (index as i32) < e.get(this, BhkWorld::entityListenerCount) {
        let listeners = e.get(this, BhkWorld::entityListeners).addr();
        let listener = e.mem.u32(listeners + index * 4);
        if listener != 0 {
            e.vcall(listener, 0, &args![1u32]);
        }
        index += 1;
    }
    e.set(this, BhkWorld::entityListenerCount, 0);
    typed_call!(FAMILY,0x00c6_7f20, crate::havok::world_ops::bhkworld::list_clear_destroys_following_nodes_then_releases_the_head(e, Ptr::<()>::new(base + 0x90)));
    leave_scope(e, scope);
    typed_call!(
        FAMILY,
        0x00c6_8ae0,
        crate::havok::world_ops::bhkworld::list_destructor_body_clears_the_list_once(
            e,
            Ptr::<()>::new(base + 0x90)
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.set(this, BhkWorld::debugColorCount, 0);
    let capacity_word = e.mem.u32(base + 0x84);
    let data = e.get(this, BhkWorld::debugColorData).addr();
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 8,
    );
    e.set(this, BhkWorld::debugColorData, Ptr::NULL);
    e.mem.set_u32(base + 0x84, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(base + 0x74, 0);
    let capacity_word = e.mem.u32(base + 0x78);
    let data = e.get(this, BhkWorld::entityListeners).addr();
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 4,
    );
    e.set(this, BhkWorld::entityListeners, Ptr::NULL);
    e.mem.set_u32(base + 0x78, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00c8_77b0,
        crate::havok::object_ops::bhkserializable::bhk_serializable_destructor(e, this.cast())
    );
}

// Typed from 00c6b070
pub fn bhk_world_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    flags: u8,
) -> Ptr<BhkWorld> {
    typed_call!(
        FAMILY,
        0x00c6_aca0,
        crate::havok::world_ops::bhkworld::destructor_body_tears_the_world_down_in_order(
            e,
            this.cast()
        )
    );
    if flags & 1 != 0 && !this.is_null() {
        let padding = e.mem.u8(this.addr() - 1) as u32;
        e.call(
            HEAP_FREE,
            &args![HEAP_SINGLETON, this.addr().wrapping_sub(padding)],
        );
    }
    this
}

// Typed from 00c6b0a0
pub fn bhk_world_add(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) {
    if this.is_null() {
        return;
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        return;
    }
    let batching = e.get(this, BhkWorld::iBatchAdd) != 0;
    if e.mem.u8(object.addr() + 0x28) == 1 {
        let owner = e.mem.u32(object.addr() + 0xc);
        if owner == 0 || e.mem.u8(owner + 0x10) & 0x30 != 0 {
            return;
        }
        if !batching {
            let flag = entity_add_flag(e, owner, object);
            typed_call!(
                FAMILY,
                0x00c9_14d0,
                crate::havok::hkpworld_j::add_entity(e, Ptr::new(world), object, flag)
            );
        } else {
            if e.get(this, BhkWorld::iEntityBatchCount) >= 3000 {
                flush_entity_batch_partially(e, this);
                flush_pending_batches(e, this);
            }
            let flags = e.mem.u32(owner + 0x10);
            e.mem.set_u32(owner + 0x10, flags | 0x10);
            e.call(HAVOK_ADD_REFERENCE, &args![object]);
            let count = e.get(this, BhkWorld::iEntityBatchCount);
            let array = e.get(this, BhkWorld::pEntityBatch).addr();
            e.mem.set_u32(array + count * 4, object.addr());
            e.set(this, BhkWorld::iEntityBatchCount, count.wrapping_add(1));
        }
        return;
    }
    let Some(owner) = owner_of_kind(e, object.addr(), 2) else {
        return;
    };
    if e.mem.u8(owner + 0x14) & 0x30 != 0 {
        return;
    }
    if !batching {
        typed_call!(
            FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(e, Ptr::new(world), object.addr())
        );
        return;
    }
    if e.get(this, BhkWorld::iPhantomBatchCount) >= 200 {
        if e.get(this, BhkWorld::iEntityBatchCount) != 0
            && e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0
        {
            flush_entity_batch_partially(e, this);
        }
        flush_pending_batches(e, this);
    }
    let flags = e.mem.u8(owner + 0x14);
    e.mem.set_u8(owner + 0x14, flags | 0x10);
    e.call(HAVOK_ADD_REFERENCE, &args![object]);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    let array = e.get(this, BhkWorld::pPhantomBatch).addr();
    e.mem.set_u32(array + count * 4, object.addr());
    e.set(this, BhkWorld::iPhantomBatchCount, count.wrapping_add(1));
}

// Typed from 00c6b320
pub fn bhk_world_add_ov2(e: &mut Engine, this: Ptr<BhkWorld>, constraint: Ptr) {
    if this.is_null() {
        return;
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        return;
    }
    if e.get(this, BhkWorld::iBatchAdd) == 0 {
        if constraint.is_null() || e.mem.u32(constraint.addr() + 8) != 0 {
            return;
        }
        for offset in [0x14u32, 0x18] {
            let entity = e.mem.u32(constraint.addr() + offset);
            if entity != 0 && e.mem.u32(entity + 0xcc) == 0 {
                return;
            }
        }
        typed_call!(
            FAMILY,
            0x00c9_7d30,
            crate::havok::hkpworld_h::add_constraint(e, Ptr::new(world), constraint.addr())
        );
    } else {
        if e.get(this, BhkWorld::iConstraintInstanceBatchCount) >= 200 {
            typed_call!(FAMILY,0x00c6_8a40, crate::havok::world_ops::bhkworld::flush_of_entity_additions_clamps_and_empties_the_batch(e, this.cast()));
            flush_pending_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![constraint]);
        let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
        let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
        e.mem.set_u32(array + count * 4, constraint.addr());
        e.set(
            this,
            BhkWorld::iConstraintInstanceBatchCount,
            count.wrapping_add(1),
        );
    }
}

// Typed from 00c6b3c0
pub fn bhk_world_add_ov3(e: &mut Engine, this: Ptr<BhkWorld>, action: Ptr) {
    let scope = enter_scope(e);
    if !this.is_null() {
        let world = hk_world(e, this.cast());
        if world != 0 {
            if e.get(this, BhkWorld::iBatchAdd) == 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_7370,
                    crate::havok::hkpworld_i::add_action(e, Ptr::new(world), action.addr())
                );
            } else {
                if e.get(this, BhkWorld::iActionBatchCount) >= 100 {
                    if e.get(this, BhkWorld::iEntityBatchCount) != 0
                        && e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0
                    {
                        flush_entity_batch_partially(e, this);
                    }
                    flush_pending_batches(e, this);
                }
                e.call(HAVOK_ADD_REFERENCE, &args![action]);
                let count = e.get(this, BhkWorld::iActionBatchCount);
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                e.mem.set_u32(array + count * 4, action.addr());
                e.set(this, BhkWorld::iActionBatchCount, count.wrapping_add(1));
            }
            let inner = if action.is_null() {
                0
            } else {
                e.mem.u32(action.addr() + 0x10)
            };
            if inner != 0 {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), inner);
                    e.call(INTERLOCKED_INCREMENT, &args![inner + 4]);
                    typed_call!(FAMILY,0x00c6_8b50, crate::havok::dispatch_ops::bhkworld::list_add_head_pushes_the_old_head_into_a_new_second_node(e, Ptr::<()>::new(this.addr() + 0x90), slot));
                    let count = e.call(INTERLOCKED_DECREMENT, &args![inner + 4]).i32();
                    if count == 0 {
                        e.vcall(inner, 4, &[]);
                    }
                });
            }
        }
    }
    leave_scope(e, scope);
}
