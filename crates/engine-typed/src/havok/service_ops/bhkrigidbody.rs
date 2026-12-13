use super::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::BSSimpleList;
fn swap_word(e: &mut Engine, address: u32) {
    let word = e.mem.u32(address);
    e.mem.set_u32(address, word.swap_bytes());
}
const GET_MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;
const RIGID_BODY_GET_CINFO: u32 = 0x00ca_8f50;
const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
fn copy_float(e: &mut Engine, destination: u32, source: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}
fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}
const ASSERT_STATE_BYTE: u32 = 0x011a_fe59;
const VSLOT_REMOVE: u32 = 0xa0;
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.call(EMPTY_LOCK, &args![this]);
}
fn property_record(e: &mut Engine, body: u32) -> u32 {
    let property = e.with_stack(8, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(e, out, body, PROPERTY_KEY)
        )
        .addr();
        e.mem.u32(result)
    });
    if property == 0 {
        0
    } else {
        e.vcall(property, 0x3c, &args![]).u32()
    }
}
const EMPTY_LOCK: u32 = 0x00a2_9680;
const PROPERTY_KEY: u32 = 0x0126_7b70;
const ANGLE_THRESHOLD: u32 = 0x0101_6978;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const HALF_VECTOR: u32 = 0x010c_71e0;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const SIGN_MASK: u32 = 0x010c_4c00;
const VSLOT_GET_CENTER_OF_MASS_IN_WORLD: u32 = 0xf0;
const VSLOT_GET_CENTER_OF_MASS_LOCAL: u32 = 0xec;
const VSLOT_GET_ROTATION_OV2: u32 = 0xd8;
type Vector = [f32; 4];
fn add_vectors(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn hk_body(e: &Engine, this: Ptr<BhkRigidBody>) -> u32 {
    if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    }
}
fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}
fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn rotate_half(c: Vector, q: Vector, bias: Vector) -> Vector {
    let product = multiply(c, q);
    let dot = product[2] + (product[1] + product[0]);
    let forward = multiply([c[2], c[0], c[1], c[3]], [q[1], q[2], q[0], q[3]]);
    let backward = multiply([c[1], c[2], c[0], c[3]], [q[2], q[0], q[1], q[3]]);
    let scalar = splat(q[3]);
    let cross = multiply(subtract(forward, backward), scalar);
    let along = multiply(add_vectors(multiply(scalar, scalar), bias), c);
    let toward = multiply(splat(dot), q);
    add_vectors(cross, add_vectors(along, toward))
}
fn splat(value: f32) -> Vector {
    [value; 4]
}
fn squared_length(vector: Vector) -> f32 {
    let squares = multiply(vector, vector);
    squares[2] + (squares[1] + squares[0])
}
fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
const AABB_W_FILL: u32 = 0x0101_1d78;
const ACTION_LIST_DESTRUCT: u32 = 0x004e_e840;
const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
const ENTITY_DESTRUCT: u32 = 0x00c9_d620;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const ENTITY_REMOVE: u32 = 0x00c9_d590;
const CAST_TO_COLLISION_OBJECT: u32 = 0x0065_3290;
const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
const VSLOT_IS_NODE: u32 = 0x0c;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
const VSLOT_CREATE_CLONE: u32 = 0x48;
const VSLOT_UPDATE_COLLISION_FILTER: u32 = 0xc4;
const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const WORLD_OBJECT_LINK_OBJECT: u32 = 0x00c8_59e0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
const HAVOK_ERROR_SLOT_MESSAGE: u32 = 0xc;
const HAVOK_SOURCE_FILE: u32 = 0x010c_60dc;
const OLD_CINFO_MESSAGE: u32 = 0x010c_6118;
const VSLOT_QUERY_CINFO_SIZE: u32 = 0xa8;
fn release_property_array(e: &mut Engine, cinfo: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(cinfo + 0x14);
    e.mem.set_u32(cinfo + 0x10, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff) * 8;
        let data = e.mem.u32(cinfo + 0xc);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00c8ce70
pub fn bhk_rigid_body_cinfo_endian(e: &mut Engine, this: Ptr<BhkRigidBodyCinfo>) {
    let base = this.addr();
    for word in 0..16 {
        swap_word(e, base + 0x30 + 4 * word);
    }
    typed_call!(
        FAMILY,
        0x00c8_cdb0,
        crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(
            e,
            Ptr::<()>::new(base + 0x70)
        )
    );
    for word in 0..4 {
        swap_word(e, base + 0xa0 + 4 * word);
    }
    let delay = e.mem.u16(base + 0x2e);
    e.mem.set_u16(base + 0x2e, delay.swap_bytes());
    for word in 0..9 {
        swap_word(e, base + 0xb0 + 4 * word);
    }
}

// Typed from 00c8cfd0
pub fn bhk_rigid_body_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    cinfo: Ptr<BhkRigidBodyCinfo>,
) {
    let info = cinfo.addr();
    e.call(WORLD_OBJECT_COPY_CINFO, &args![this, cinfo]);
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return;
    }
    e.call(RIGID_BODY_GET_CINFO, &args![body, info + 0x20]);
    let body = e.get(this, BhkRigidBody::phkObject);
    if !body.is_null() {
        let motion = typed_call!(
            FAMILY,
            0x00ca_86c0,
            crate::havok::bodies::keyframed_word(e, body)
        );
        if motion != 0 {
            let mass = typed_call!(
                FAMILY,
                0x00c8_6430,
                crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(motion))
            );
            e.mem.set_f32(info + BhkRigidBodyCinfo::m_mass.off, mass);
            copy_vector(e, info + 0xa0, motion + 0x90);
            copy_float(e, info + 0xb4, motion + 0xb4);
            copy_float(e, info + 0xb8, motion + 0xb8);
            e.vcall(motion, 0x14, &args![info + 0x70]);
            copy_vector(e, info + 0xa0, motion + 0x90);
        }
    }
    if !e.get(this, BhkRigidBody::phkObject).is_null() {
        let linear = e.call(GET_MAX_LINEAR_VELOCITY, &args![this]).f32();
        e.mem
            .set_f32(info + BhkRigidBodyCinfo::m_maxLinearVelocity.off, linear);
        let angular = typed_call!(
            FAMILY,
            0x00c8_cd20,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_get_max_angular_velocity(
                e,
                this.cast()
            )
        );
        e.mem
            .set_f32(info + BhkRigidBodyCinfo::m_maxAngularVelocity.off, angular);
    }
}

// Typed from 00c8db50
pub fn bhk_rigid_body_add(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) -> bool {
    let body = if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    };
    let record = property_record(e, body);
    let marked =
        record != 0 && 1.0f32 == e.mem.f32(record + 0x18) && 1.0f32 == e.mem.f32(record + 0x1c);
    let wanted = !marked || e.mem.i32(record + 0x28) > 0 || e.mem.u8(ASSERT_STATE_BYTE) != 0;
    if !wanted || (e.get(this, BhkRigidBody::iFlags) >> 6) & 1 != 0 {
        if typed_call!(
            FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, this.cast())
        ) != 0
        {
            e.vcall(this.addr(), VSLOT_REMOVE, &args![]);
        }
        if record != 0 {
            e.mem.set_u32(record + 0x24, world);
        }
        return true;
    }
    let added = e.call(WORLD_OBJECT_ADD, &args![this, world]).bool();
    let mut proceed = true;
    if !added {
        let hk_object = e.get(this, BhkRigidBody::phkObject);
        proceed = false;
        if !hk_object.is_null() {
            lock(e, this);
            let in_world = e.mem.u32(hk_object.addr() + 8) != 0;
            lock(e, this);
            if in_world {
                let hk_object = e.get(this, BhkRigidBody::phkObject);
                if !hk_object.is_null() {
                    let motion = e.mem.u8(hk_object.addr() + 0xe8);
                    proceed = motion > 0 && (motion <= 3 || motion == 6);
                }
            }
        }
    }
    if proceed
        && !(marked && e.mem.i32(record + 0x28) <= 0)
        && (e.get(this, BhkRigidBody::iFlags) >> 6) & 1 == 0
    {
        typed_call!(
            FAMILY,
            0x00c8_dac0,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_act_con_to_world(
                e,
                this.cast(),
                world
            )
        );
    }
    if record != 0 {
        e.mem.set_u32(record + 0x24, world);
    }
    added
}

// Typed from 00c8dcb0
pub fn bhk_rigid_body_force_add(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) -> bool {
    let added = e.call(WORLD_OBJECT_ADD, &args![this, world]).bool();
    if added {
        typed_call!(
            FAMILY,
            0x00c8_dac0,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_act_con_to_world(
                e,
                this.cast(),
                world
            )
        );
    }
    let body = if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    };
    let record = property_record(e, body);
    if record != 0 {
        e.mem.set_u32(record + 0x24, world);
    }
    added
}

// Typed from 00c8de20
pub fn blends_the_velocity_towards_the_target(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    position: Ptr,
    rotation: Ptr,
    rate: f32,
    blend: f32,
) {
    let object = this.addr();
    let bias = load_vector(e, HALF_VECTOR);
    let (mut linear, mut angular) = e.with_stack(0x60, |e, scratch| {
        let area = scratch.addr();
        let (vector, current, conjugate, difference, axis) =
            (area, area + 0x10, area + 0x20, area + 0x30, area + 0x40);
        let centre = e
            .vcall(object, VSLOT_GET_CENTER_OF_MASS_LOCAL, &args![vector])
            .u32();
        let centre = load_vector(e, centre);
        let q = load_vector(e, rotation.addr());
        let rotated = rotate_half(centre, q, bias);
        let target = add_vectors(
            add_vectors(rotated, rotated),
            load_vector(e, position.addr()),
        );
        let world_centre = e
            .vcall(object, VSLOT_GET_CENTER_OF_MASS_IN_WORLD, &args![vector])
            .u32();
        let world_centre = load_vector(e, world_centre);
        let mut linear = multiply(splat(rate), subtract(target, world_centre));
        let length = squared_length(linear).sqrt();
        let limit = e.call(GET_MAX_LINEAR_VELOCITY, &args![this]).f32();
        if limit < length {
            let scale = crate::native::to_float(limit as f64 / length as f64);
            linear = multiply(splat(scale), linear);
        }
        let current_rotation = e
            .vcall(object, VSLOT_GET_ROTATION_OV2, &args![current])
            .u32();
        let current_rotation = load_vector(e, current_rotation);
        let sign_mask = [0, 4, 8, 12].map(|lane| e.mem.u32(SIGN_MASK + lane));
        let conjugated: Vector = [0, 1, 2, 3]
            .map(|lane| f32::from_bits(current_rotation[lane].to_bits() ^ sign_mask[lane]));
        store_vector(e, conjugate, conjugated);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(difference),
                rotation,
                Ptr::new(conjugate)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(difference))
        );
        let default = load_vector(e, DEFAULT_VECTOR);
        store_vector(e, axis, default);
        let angle = typed_call!(
            FAMILY,
            0x00c7_4c20,
            crate::havok::maths::quaternion_angle(e, Ptr::new(difference))
        );
        let mut angular = default;
        if angle as f64 > e.global::<f64>(ANGLE_THRESHOLD) {
            typed_call!(
                FAMILY,
                0x00c7_4c90,
                crate::havok::keyframe::quaternion_axis(e, Ptr::new(difference), Ptr::new(axis))
            );
            let scaled = crate::native::to_float(angle as f64 * rate as f64);
            angular = multiply(splat(scaled), load_vector(e, axis));
        }
        let length = squared_length(angular).sqrt();
        let limit = typed_call!(
            FAMILY,
            0x00c8_cd20,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_get_max_angular_velocity(
                e,
                this.cast()
            )
        );
        if limit < length {
            let scale = crate::native::to_float(limit as f64 / length as f64);
            angular = multiply(splat(scale), angular);
        }
        (linear, angular)
    });
    let world = typed_call!(
        FAMILY,
        0x00c8_7a40,
        crate::havok::bodies::world_of(e, this.cast())
    );
    if world != 0 {
        let gravity = e.mem.f32(world + 0x10 + 8);
        linear[2] = crate::native::to_float(
            linear[2] as f64 - (gravity as f64 * blend as f64) / rate as f64,
        );
    }
    let body = hk_body(e, this);
    let old_linear = load_vector(
        e,
        if body == 0 {
            DEFAULT_VECTOR
        } else {
            body + 0x1b0
        },
    );
    let ones = load_vector(e, ONES_VECTOR);
    let mix = splat(blend);
    linear = add_vectors(
        multiply(subtract(ones, mix), old_linear),
        multiply(mix, linear),
    );
    let old_angular = load_vector(
        e,
        if body == 0 {
            DEFAULT_VECTOR
        } else {
            body + 0x1c0
        },
    );
    angular = add_vectors(
        multiply(subtract(ones, mix), old_angular),
        multiply(mix, angular),
    );
    if body != 0 {
        e.with_stack(0x10, |e, velocity| {
            store_vector(e, velocity.addr(), linear);
            lock(e, this);
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(e, Ptr::new(body), velocity)
            );
            lock(e, this);
        });
    }
    let body = hk_body(e, this);
    if body != 0 {
        e.with_stack(0x10, |e, velocity| {
            store_vector(e, velocity.addr(), angular);
            lock(e, this);
            typed_call!(
                FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(e, Ptr::new(body), velocity)
            );
            lock(e, this);
        });
    }
}

// Typed from 00c8e940
pub fn returns_the_centre_and_total_of_a_tree(
    e: &mut Engine,
    root: Ptr,
    out_centre: Ptr,
    out_total: Ptr,
) {
    let (centre, total) = e.with_stack(0x20, |e, scratch| {
        let centre = scratch.addr();
        let total = centre + 0x10;
        let zero = e.mem.u32(AABB_W_FILL);
        for lane in 0..4 {
            e.mem.set_u32(centre + 4 * lane, zero);
        }
        e.mem.set_f32(total, 0.0);
        typed_call!(
            FAMILY,
            0x00c8_e800,
            crate::havok::dispatch_ops::bhkrigidbody::accumulates_the_mass_weighted_centre(
                e,
                root,
                Ptr::new(centre),
                Ptr::new(total)
            )
        );
        (load_vector(e, centre), e.mem.u32(total))
    });
    store_vector(e, out_centre.addr(), centre);
    e.mem.set_u32(out_total.addr(), x87_quiet_bits(total));
}

// Typed from 00c8e9c0
pub fn bhk_rigid_body_destruct(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.mem.set_u32(this.addr(), BHK_RIGID_BODY_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_da40,
        crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_kill(e, this.cast())
    );
    let count = e.mem.u32(RIGID_BODY_COUNT);
    e.mem.set_u32(RIGID_BODY_COUNT, count.wrapping_sub(1));
    e.call(
        ACTION_LIST_DESTRUCT,
        &args![this.at(BhkRigidBody::ActionConstraint)],
    );
    e.call(ENTITY_DESTRUCT, &args![this]);
}

// Typed from 00c8eb00
pub fn bhk_rigid_body_remove(e: &mut Engine, this: Ptr<BhkRigidBody>) -> u32 {
    let flags = e.get(this, BhkRigidBody::iFlags);
    e.set(this, BhkRigidBody::iFlags, flags & 0xffff_ff77);
    typed_call!(FAMILY,0x00c8_e770, crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_remove_action_constraints_from_world(e, this.cast()));
    e.call(ENTITY_REMOVE, &args![this]).u32()
}

// Typed from 00c8ecf0
pub fn empties_the_lists_of_a_whole_tree(e: &mut Engine, node: Ptr) {
    visit_empties_the_lists_of_a_whole_tree(e, node)
}

fn visit_empties_the_lists_of_a_whole_tree(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let cast = e
            .call(
                CAST_TO_COLLISION_OBJECT,
                &args![collision, COLLISION_OBJECT_KEY],
            )
            .u32();
        if cast != 0 {
            let body = e.mem.u32(cast + 0x10);
            if body != 0 {
                typed_call!(FAMILY,0x00c8_ec60, crate::havok::dispatch_ops::bhkrigidbody::empties_the_list_removing_items_that_are_in_a_world(e, Ptr::new(body)));
            }
        }
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0u32;
        loop {
            let array = e.mem.u32(as_node + 0xa0);
            let child = e.mem.u32(array + 4 * index);
            visit_empties_the_lists_of_a_whole_tree(e, Ptr::new(child));
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}

// Typed from 00c8f2a0
pub fn bhk_rigid_body_copy_members(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    destination: Ptr<BhkRigidBody>,
    arg: Ptr,
) {
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if (e.get(this, BhkRigidBody::iFlags) >> 9) & 1 != 0 {
        e.mem.set_u8(cinfo + 0xd4, 1);
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(arg.addr() + 0x10)));
    if scale != 1.0 {
        typed_call!(
            FAMILY,
            0x00c8_cdf0,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_cinfo_scale(
                e,
                Ptr::new(cinfo),
                scale
            )
        );
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    let frame_link = e.mem.u32(body.addr() + 0x210);
    e.mem.set_u32(cinfo + 0x28, frame_link);
    e.call(WORLD_OBJECT_COPY_MEMBERS, &args![this, destination, arg]);
    let merged = (e.get(destination, BhkRigidBody::iFlags) | e.get(this, BhkRigidBody::iFlags))
        & 0xffff_fc07;
    e.set(destination, BhkRigidBody::iFlags, merged);
    let body = hk_body(e, this);
    let filter = if body == 0 { 0 } else { e.mem.u32(body + 0x2c) };
    if (filter >> 13) & 1 != 0 || 1.0f32 != e.mem.f32(arg.addr() + 0x10) {
        let target = hk_body(e, destination);
        let filter = if target == 0 {
            0
        } else {
            e.mem.u32(target + 0x2c)
        };
        if target != 0 {
            lock(e, destination);
            lock(e, destination);
            e.mem.set_u32(target + 0x2c, filter | 0x2000);
        }
        e.vcall(destination.addr(), VSLOT_UPDATE_COLLISION_FILTER, &args![]);
    }
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        let clone = e.vcall(item, VSLOT_CREATE_CLONE, &args![arg]).u32();
        typed_call!(
            FAMILY,
            0x00c8_ef80,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_act_con(
                e,
                destination.cast(),
                clone
            )
        );
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
}

// Typed from 00c8f3c0
pub fn bhk_rigid_body_link_object(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) {
    e.call(WORLD_OBJECT_LINK_OBJECT, &args![this, stream]);
    let mut remaining = e.call(STREAM_GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    if remaining != 0 {
        loop {
            let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            if linked != 0 {
                typed_call!(
                    FAMILY,
                    0x00c8_ef80,
                    crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_act_con(
                        e,
                        this.cast(),
                        linked
                    )
                );
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

// Typed from 00c8f6e0
pub fn bhk_rigid_body_load_cinfo(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) -> u32 {
    let size = e.vcall(this.addr(), VSLOT_QUERY_CINFO_SIZE, &args![]).u32();
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u32(stream + 4) >= 0x23 {
        typed_call!(
            FAMILY,
            0x00c8_7710,
            crate::havok::dispatch_ops::bhkserializable::bhk_serializable_load_c_info(
                e,
                this.cast(),
                Ptr::new(stream)
            )
        );
        return size;
    }
    e.with_stack(0x1e0, |e, area| {
        let old = area.addr();
        let text = old + 0xe0;
        e.mem.set_u8(old + 8, 1);
        e.mem.set_u8(old + 0x18, 1);
        e.mem.set_u32(old + 0xc, 0);
        e.mem.set_u32(old + 0x10, 0);
        e.mem.set_u32(old + 0x14, 0x8000_0000);
        e.mem.set_u32(old, 0);
        e.mem.set_u32(old + 4, 0);
        e.mem.set_u16(old + 0x1a, 0xffff);
        let input = e.mem.u32(stream + 0x24c);
        let read = e.mem.u32(input + 8);
        let count = e.call(read, &args![input, old, 0xe0u32, 0u32, 0u32]).u32();
        let position = e.mem.u32(input + 4);
        e.mem.set_u32(input + 4, position.wrapping_add(count));
        typed_call!(FAMILY,0x00c8_d510, crate::havok::dispatch_ops::bhkrigidbody::old_cinfo_conversion_renumbers_the_motion_and_moves_the_floats(e, Ptr::new(cinfo), Ptr::new(old)));
        release_property_array(e, old);
        e.call(
            FORMAT_TEXT,
            &args![text, 0x100u32, OLD_CINFO_MESSAGE, stream + 0xe0],
        );
        let reporter = e.mem.u32(HAVOK_ERROR_OBJECT);
        e.vcall(
            reporter,
            HAVOK_ERROR_SLOT_MESSAGE,
            &args![0u32, 0x234f_2250u32, text, HAVOK_SOURCE_FILE, 0x220u32],
        );
    });
    size
}
