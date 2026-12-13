use super::enter_scope;

use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RIGID_BODY_LOAD_BINARY: u32 = 0x00c8_ea30;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
const RIGID_BODY_SAVE_BINARY: u32 = 0x00c8_d960;
const VSLOT_RELEASE_CINFO: u32 = 0xa4;
fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const RIGID_BODY_SET_POSITION: u32 = 0x00c8_d170;
const RIGID_BODY_SET_ROTATION: u32 = 0x00c8_d1a0;
const VSLOT_GET_POSITION: u32 = 0xd4;
const VSLOT_GET_ROTATION: u32 = 0xd8;
fn add_vectors(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}
fn rotated_offset_half(e: &Engine, this: u32, q: Vector) -> Vector {
    let offset = load_vector(e, this + 0x30);
    let bias = load_vector(e, ROTATION_BIAS);
    let product = multiply(offset, q);
    let dot = product[2] + (product[1] + product[0]);
    let backward = multiply(
        [offset[1], offset[2], offset[0], offset[3]],
        [q[2], q[0], q[1], q[3]],
    );
    let forward = multiply(
        [offset[2], offset[0], offset[1], offset[3]],
        [q[1], q[2], q[0], q[3]],
    );
    let scalar = [q[3]; 4];
    let cross = multiply(subtract(forward, backward), scalar);
    let along = multiply(add_vectors(multiply(scalar, scalar), bias), offset);
    let toward = multiply([dot; 4], q);
    add_vectors(cross, add_vectors(along, toward))
}
fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const ROTATION_BIAS: u32 = 0x010c_71e0;
type Vector = [f32; 4];
fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;
const FIXED_STRING_DEFAULT: u32 = 0x0109_b220;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NAME_TEXT: u32 = 0x010c_3ccc;
const NI_MATRIX_FROM_ROTATION: u32 = 0x0062_4b10;
const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const OBJECT_SET_NAME: u32 = 0x00a5_b950;
const VSLOT_ATTACH_CHILD: u32 = 0xdc;

const COUNT_CLASS: u32 = 0x0126_83c0;
const COUNT_ENTITY: u32 = 0x0126_81fc;
const COUNT_RIGID_BODY: u32 = 0x0126_81bc;
const COUNT_WORLD_OBJECT: u32 = 0x0126_810c;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const HK_ADD_REFERENCE: u32 = 0x00c9_0510;
const HK_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
const VTABLE_CLASS: u32 = 0x010c_879c;
const VTABLE_ENTITY: u32 = 0x0103_02bc;
const VTABLE_RIGID_BODY: u32 = 0x0103_01b4;
const VTABLE_WORLD_OBJECT: u32 = 0x0103_0394;
fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
const CLASS_RTTI: u32 = 0x0126_83c8;
const NAME_LOCAL_POSITION: u32 = 0x010c_889c;
const NAME_LOCAL_ROTATION: u32 = 0x010c_88a8;
const RIGID_BODY_GET_VIEWER_STRINGS: u32 = 0x00c8_f870;
const VIEWER_STRING_CLASS: u32 = 0x00a7_d330;
const VIEWER_STRING_POINT: u32 = 0x00a5_9af0;
const VIEWER_STRING_QUATERNION: u32 = 0x00a6_e190;
fn push_viewer_string(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRINGS_GROW, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![array, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cb3070
pub fn bhk_rigid_body_t_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(RIGID_BODY_LOAD_BINARY, &args![this, stream]);
    e.with_stack(4, |e, created| {
        e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![created]);
    });
}

// Typed from 00cb3150
pub fn bhk_rigid_body_t_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(me, VSLOT_CREATE_CINFO, &args![created]).u32();
        copy_vector(e, cinfo + 0x30, me + 0x30);
        copy_vector(e, cinfo + 0x40, me + 0x20);
        e.call(RIGID_BODY_SAVE_BINARY, &args![this, stream]);
        let flag = e.mem.u32(created.addr());
        e.vcall(me, VSLOT_RELEASE_CINFO, &args![flag]);
    });
}

// Typed from 00cb31a0
pub fn bhk_rigid_body_t_post_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let me = this.addr();
    copy_vector(e, me + 0x30, cinfo + 0x30);
    copy_vector(e, me + 0x20, cinfo + 0x40);
    copy_vector(e, cinfo + 0x30, DEFAULT_VECTOR);
    copy_vector(e, cinfo + 0x40, IDENTITY_QUATERNION);
    e.call(RIGID_BODY_SET_POSITION, &args![this, cinfo + 0x30]);
    e.call(RIGID_BODY_SET_ROTATION, &args![this, cinfo + 0x40]);
    typed_call!(
        FAMILY,
        0x00c8_76d0,
        crate::havok::object_ops::bhkserializable::bhk_serializable_post_init(e, this, cinfo)
    );
}

// Typed from 00cb3250
pub fn bhk_rigid_body_t_set_rotation(e: &mut Engine, this: Ptr, rotation: Ptr) {
    e.with_stack(0x10, |e, product| {
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                product,
                rotation,
                Ptr::new(this.addr() + 0x20)
            )
        );
        e.call(RIGID_BODY_SET_ROTATION, &args![this, product]);
    });
}

// Typed from 00cb3310
pub fn bhk_rigid_body_t_get_transform(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    e.vcall(this.addr(), VSLOT_GET_POSITION, &args![out.addr() + 0x30]);
    e.with_stack(0x10, |e, rotation| {
        e.vcall(this.addr(), VSLOT_GET_ROTATION, &args![rotation]);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, out, rotation)
        );
    });
    out
}

// Typed from 00cb3480
pub fn bhk_rigid_body_t_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    if this.is_null() || e.mem.u32(this.addr() + 8) == 0 {
        return;
    }
    e.with_stack(0x10, |e, rotation| {
        e.vcall(this.addr(), VSLOT_GET_ROTATION, &args![rotation]);
        let q = load_vector(e, rotation.addr());
        let half = rotated_offset_half(e, this.addr(), q);
        let target = add_vectors(add_vectors(half, half), load_vector(e, position.addr()));
        e.with_stack(0x10, |e, moved| {
            store_vector(e, moved.addr(), target);
            e.call(RIGID_BODY_SET_POSITION, &args![this, moved]);
        });
    });
}

// Typed from 00cb3570
pub fn bhk_rigid_body_t_set_pos_rot(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    let q = load_vector(e, rotation.addr());
    let half = rotated_offset_half(e, this.addr(), q);
    let target = add_vectors(add_vectors(half, half), load_vector(e, position.addr()));
    e.with_stack(0x20, |e, scratch| {
        let moved = scratch.addr();
        let product = moved + 0x10;
        store_vector(e, moved, target);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                rotation,
                Ptr::new(this.addr() + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(product))
        );
        typed_call!(
            FAMILY,
            0x00c8_d1d0,
            crate::havok::world::set_pos_rot(e, this, Ptr::new(moved), Ptr::new(product))
        );
    });
}

// Typed from 00cb3650
pub fn bhk_rigid_body_t_create_display_geometry(e: &mut Engine, this: Ptr, parent: u32) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let node = if parent == 0 {
        let block = e.call(HEAP_ALLOCATE, &args![0xacu32]).u32();
        if block == 0 {
            0
        } else {
            e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
        }
    } else if e.mem.u32(parent + 8) == 0 {
        parent
    } else {
        let block = e.call(HEAP_ALLOCATE, &args![0xacu32]).u32();
        let node = if block == 0 {
            0
        } else {
            e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
        };
        e.vcall(parent, VSLOT_ATTACH_CHILD, &args![node, 1u32]);
        e.with_stack(0x10, |e, update| {
            e.call(NODE_UPDATE, &args![node, update]);
        });
        node
    };
    let name = e.call(FIXED_STRING_ASSIGN, &args![NAME_TEXT]).u32();
    e.with_stack(4, |e, handle| {
        e.mem.set_u32(handle.addr(), name);
        e.call(OBJECT_SET_NAME, &args![node, handle]);
        let handle = e.mem.u32(handle.addr());
        if handle != e.global::<u32>(FIXED_STRING_DEFAULT) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
    e.with_stack(0x30, |e, rotation| {
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, rotation, Ptr::new(me + 0x20))
        );
        e.with_stack(0x10, |e, vector| {
            copy_vector(e, vector.addr(), me + 0x30);
            e.with_stack(0x24, |e, matrix| {
                e.call(NI_MATRIX_FROM_ROTATION, &args![matrix, rotation]);
                e.with_stack(0xc, |e, point| {
                    e.call(NI_POINT3_FROM_VECTOR, &args![point, vector]);
                    for word in 0..9 {
                        let value = e.mem.u32(matrix.addr() + 4 * word);
                        e.mem.set_u32(node + 0x34 + 4 * word, value);
                    }
                    for axis in 0..3 {
                        let value = e.mem.u32(point.addr() + 4 * axis);
                        e.mem.set_u32(node + 0x58 + 4 * axis, value);
                    }
                });
            });
        });
    });
    let result = typed_call!(
        FAMILY,
        0x00c8_d2f0,
        crate::havok::record_ops::bhkrigidbody::bhk_rigid_body_create_display_geometry(
            e,
            this.cast(),
            node
        )
    );
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cb38c0
pub fn bhk_rigid_body_t_constructor(e: &mut Engine, this: Ptr, body: Ptr) -> Ptr {
    let me = this.addr();
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(me, VTABLE_WORLD_OBJECT);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    count_up(e, COUNT_WORLD_OBJECT);
    e.mem.set_u32(me, VTABLE_ENTITY);
    count_up(e, COUNT_ENTITY);
    e.mem.set_u32(me, VTABLE_RIGID_BODY);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    count_up(e, COUNT_RIGID_BODY);
    e.mem.set_u32(me, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    let havok_body = e.mem.u32(body.addr() + 8);
    e.call(HK_ADD_REFERENCE, &args![havok_body]);
    let mut shape = 0;
    if havok_body != 0 {
        e.call(EMPTY_LOCK, &args![body]);
        e.call(EMPTY_LOCK, &args![body]);
        let shape_slot = havok_body + 0x10;
        let havok_shape = e.mem.u32(shape_slot);
        if havok_shape != 0 {
            shape = e.mem.u32(havok_shape + 8);
            if shape != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![shape + 4]);
            }
        }
    }
    e.vcall(body.addr(), VSLOT_SET_HK_OBJECT, &args![0u32]);
    typed_call!(
        FAMILY,
        0x00c8_7760,
        crate::havok::object_ops::bhkserializable::bhk_serializable_seth_k_object(
            e,
            this.cast(),
            havok_body
        )
    );
    if e.call(INTERLOCKED_DECREMENT, &args![shape + 4]).u32() == 0 {
        e.vcall(shape, 4, &args![]);
    }
    e.call(HK_REMOVE_REFERENCE, &args![havok_body]);
    this
}

// Typed from 00cb3b20
pub fn bhk_rigid_body_t_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    e.call(RIGID_BODY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let class_text = e.call(VIEWER_STRING_CLASS, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), class_text);
    e.with_stack(0x1c, |e, scratch| {
        let point = scratch.addr();
        let quaternion = point + 0xc;
        // `NiQuaternion` order is w, x, y, z: the local rotation's x, y, z, w (`+0x20` ..
        // `+0x2c`) go to `+4`, `+8`, `+0xc` and `+0`.
        for (source, target) in [(0x20u32, 4u32), (0x24, 8), (0x28, 0xc), (0x2c, 0)] {
            let bits = x87_quiet_bits(e.mem.u32(me + source));
            e.mem.set_u32(quaternion + target, bits);
        }
        e.call(NI_POINT3_FROM_VECTOR, &args![point, me + 0x30]);
        let text = e
            .call(
                VIEWER_STRING_QUATERNION,
                &args![quaternion, NAME_LOCAL_ROTATION],
            )
            .u32();
        push_viewer_string(e, strings.addr(), text);
        let text = e
            .call(VIEWER_STRING_POINT, &args![point, NAME_LOCAL_POSITION])
            .u32();
        push_viewer_string(e, strings.addr(), text);
    });
    e.mem.set_u32(word, saved);
}
