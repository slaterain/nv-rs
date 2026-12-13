use super::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::BSSimpleList;
const DEFAULT_MAX_LINEAR_VELOCITY: u32 = 0x0101_3974;
const DEFAULT_PENETRATION_DEPTH: u32 = 0x0103_0ff4;
const DEFAULT_RESTITUTION: u32 = 0x010c_608c;
const GET_MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;
const MAX_LINEAR_VELOCITY_FLOOR: u32 = 0x0101_7b70;
const PENETRATION_DEPTH_CEILING: u32 = 0x0101_8a90;
const PENETRATION_DEPTH_FLOOR: u32 = 0x0104_da4c;
const QUALITY_EXTENT_LIMIT: u32 = 0x0126_77bc;
const QUALITY_VELOCITY_LIMIT: u32 = 0x0126_77c0;
const QUALITY_VELOCITY_SCALE: u32 = 0x011b_0c48;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RESTITUTION_CEILING: u32 = 0x0102_e958;
const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;
const RIGID_BODY_SET_MOTION_TYPE: u32 = 0x00ca_8420;
const VSLOT_POST_INIT: u32 = 0xbc;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
fn copy_float(e: &mut Engine, destination: u32, source: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.call(EMPTY_LOCK, &args![this]);
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const EMPTY_LOCK: u32 = 0x00a2_9680;
const SCOPE_WORD: u32 = 0x2b4;
const ENTITY_SAVE_BINARY: u32 = 0x00c9_d530;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
fn stream_write_word(e: &mut Engine, out: u32, data: u32) {
    let write = e.mem.u32(out + 0xc);
    let written = e.with_stack(4, |e, four| {
        e.mem.set_u32(four.addr(), 4);
        e.call(write, &args![out, data, 4u32, four, 1u32]).u32()
    });
    let position = e.mem.u32(out + 4);
    e.mem.set_u32(out + 4, position.wrapping_add(written));
}
const FIX_LAYER: u32 = 0x0062_6cb0;
const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;
const ENTITY_LOAD_BINARY: u32 = 0x00c9_d4f0;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const CAST_TO_COLLISION_OBJECT: u32 = 0x0065_3290;
const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
const NODE_PREPARE: u32 = 0x00a6_8bf0;
const VSLOT_IS_NODE: u32 = 0x0c;
const VSLOT_SET_HAVOK_ASSERT_STATE: u32 = 0xfc;
fn construct_rigid_body(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x1cu32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, BHK_SERIALIZABLE_VTABLE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    count_object(e, SERIALIZABLE_COUNT);
    e.mem.set_u32(object, BHK_ENTITY_VTABLE);
    count_object(e, ENTITY_COUNT);
    e.mem.set_u32(object, BHK_RIGID_BODY_VTABLE);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0);
    count_object(e, RIGID_BODY_COUNT);
    object
}
const BHK_ENTITY_VTABLE: u32 = 0x0103_02bc;
const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
const BHK_SERIALIZABLE_VTABLE: u32 = 0x0103_0394;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const SERIALIZABLE_COUNT: u32 = 0x0126_810c;
fn count_object(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const ACTION_COUNT_NAME: u32 = 0x010c_6194;
const ACTION_ITEM_NAME: u32 = 0x010c_618c;
const ANGULAR_DAMPING_NAME: u32 = 0x010c_6204;
const ANGULAR_VELOCITY_NAME: u32 = 0x010c_61c8;
const CENTER_OF_MASS_NAME: u32 = 0x010c_621c;
const ENTITY_GET_VIEWER_STRINGS: u32 = 0x00c9_d6b0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FRICTION_NAME: u32 = 0x010c_61f8;
const INERTIA_TENSOR_NAME: u32 = 0x010c_61b8;
const ITEM_FORMAT: u32 = 0x010c_59e4;
const LINEAR_DAMPING_NAME: u32 = 0x010c_620c;
const LINEAR_VELOCITY_NAME: u32 = 0x010c_61d0;
const MASS_NAME: u32 = 0x010c_6214;
const MAX_ANGULAR_VELOCITY_NAME: u32 = 0x010c_61d8;
const MAX_LINEAR_VELOCITY_NAME: u32 = 0x010c_61e4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const NI_QUATERNION_GET_VIEWER_STRING: u32 = 0x00a6_e190;
const PENETRATION_DEPTH_NAME: u32 = 0x010c_61ac;
const POSITION_NAME: u32 = 0x010c_6220;
const QUALITY_TYPE_NAME: u32 = 0x010c_61a0;
const RESTITUTION_NAME: u32 = 0x010c_61f0;
const RIGID_BODY_CLASS_NAME: u32 = 0x0126_81c0;
const ROTATION_NAME: u32 = 0x0104_49cc;
const VSLOT_GET_RTTI: u32 = 0x08;
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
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
fn set_viewer_string_counted(e: &mut Engine, strings: u32, text: u32) {
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + index]);
    }
    let size = u32::from(e.mem.u16(strings + 0xa));
    if index >= size {
        e.mem.set_u16(
            strings + 0xa,
            u16::from_le_bytes((index + 1).to_le_bytes()[..2].try_into().unwrap()),
        );
        if text != 0 {
            let count = e.mem.u16(strings + 0xc);
            e.mem.set_u16(strings + 0xc, count.wrapping_add(1));
        }
    } else {
        let slot = e.mem.u32(strings + 4) + 4 * index;
        let old = e.mem.u32(slot);
        let count = e.mem.u16(strings + 0xc);
        if text != 0 {
            if old == 0 {
                e.mem.set_u16(strings + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(strings + 0xc, count.wrapping_add(0xffff));
        }
    }
    let base = e.mem.u32(strings + 4);
    e.mem.set_u32(base + 4 * index, text);
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00c8d650
pub fn bhk_rigid_body_init(e: &mut Engine, this: Ptr<BhkRigidBody>, cinfo: Ptr<BhkRigidBodyCinfo>) {
    let (word, saved) = enter_scope(e);
    let info = cinfo.addr();
    let floor = e.global::<f32>(PENETRATION_DEPTH_FLOOR);
    let depth = e.get(cinfo, BhkRigidBodyCinfo::m_allowedPenetrationDepth);
    if floor >= depth || depth as f64 > e.global::<f64>(PENETRATION_DEPTH_CEILING) {
        copy_float(e, info + 0xd0, DEFAULT_PENETRATION_DEPTH);
    }
    let max_velocity = e.get(cinfo, BhkRigidBodyCinfo::m_maxLinearVelocity);
    if (max_velocity as f64) < e.global::<f64>(MAX_LINEAR_VELOCITY_FLOOR) {
        copy_float(e, info + 0xc8, DEFAULT_MAX_LINEAR_VELOCITY);
    }
    let restitution = e.get(cinfo, BhkRigidBodyCinfo::m_restitution);
    if (restitution as f64) >= e.global::<f64>(RESTITUTION_CEILING) {
        copy_float(e, info + 0xc4, DEFAULT_RESTITUTION);
    }
    let mut override_motion = 8i32;
    if e.get(cinfo, BhkRigidBodyCinfo::m_mass) == 0.0 {
        if e.mem.u8(info + 0xd4) == 5 {
            e.mem.set_u8(info + 0xd7, 0);
        }
    } else {
        let motion = e.mem.i8(info + 0xd4) as i32;
        if motion == 4 || motion == 5 {
            override_motion = motion;
            e.mem.set_u8(info + 0xd4, 1);
            e.mem.set_u8(info + 0xd7, 4);
        } else if e.mem.u8(info + 0xd7) == 0xff {
            e.mem.set_u8(info + 0xd7, 4);
        }
    }
    let solver = e.mem.i8(info + 0xd6);
    if !(solver < 5 && solver > 0) {
        e.mem.set_u8(info + 0xd6, 2);
    }
    let filter = e.mem.u32(info);
    let shape = e.mem.u32(info + 4);
    e.mem.set_u8(info + 0xda, 3);
    e.mem.set_u32(info + 0x20, filter);
    e.mem.set_u32(info + 0x24, shape);
    let allocator = memory_allocator(e);
    let raw = e.vcall(allocator, 4, &args![0x220u32]).u32();
    e.mem.set_u16(raw + 4, 0x220);
    let body = e.call(RIGID_BODY_CONSTRUCT, &args![raw, info + 0x20]).u32();
    if override_motion != 8 {
        e.mem.set_u8(info + 0xd4, override_motion.to_le_bytes()[0]);
        e.call(
            RIGID_BODY_SET_MOTION_TYPE,
            &args![body, override_motion as u32, 1u32, 0u32],
        );
    }
    e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![body]);
    e.call(REMOVE_REFERENCE, &args![body]);
    let motion = e.mem.i8(info + 0xd4) as i32;
    if motion > 0 && (motion <= 3 || motion == 6) {
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            let handle = body.addr() + 0x10;
            let extent = e.with_stack(0x20, |e, boxes| {
                let low = boxes.addr();
                let high = low + 0x10;
                typed_call!(
                    FAMILY,
                    0x00c8_d390,
                    crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_get_aabb_local(
                        e,
                        this.cast(),
                        boxes
                    )
                );
                [0, 4, 8].map(|lane| e.mem.f32(high + lane) - e.mem.f32(low + lane))
            });
            let smallest = if extent[1] < extent[0] {
                if extent[2] < extent[1] {
                    2
                } else {
                    1
                }
            } else if extent[2] < extent[0] {
                2
            } else {
                0
            };
            let limit = e.global::<f32>(QUALITY_EXTENT_LIMIT);
            let set_quality = |e: &mut Engine, quality: u8| {
                e.mem.set_u8(handle + 0x1a, quality);
                e.mem.set_u8(info + 0xd7, quality);
            };
            if limit < extent[smallest] {
                set_quality(e, 2);
            } else {
                let velocity = e.call(GET_MAX_LINEAR_VELOCITY, &args![this]).f32();
                let scaled = crate::native::to_float(
                    e.global::<f32>(QUALITY_VELOCITY_SCALE) as f64 * velocity as f64,
                );
                if e.global::<f32>(QUALITY_VELOCITY_LIMIT) > scaled {
                    set_quality(e, 2);
                } else if e.mem.u8(info + 0xd7) == 2 {
                    set_quality(e, 4);
                }
            }
        }
    }
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8d960
pub fn bhk_rigid_body_save_binary(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) {
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        typed_call!(
            FAMILY,
            0x00c8_ce70,
            crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_cinfo_endian(
                e,
                Ptr::new(cinfo)
            )
        );
    }
    e.call(ENTITY_SAVE_BINARY, &args![this, stream]);
    let count = typed_call!(
        FAMILY,
        0x00c8_d0d0,
        crate::havok::dispatch_ops::bhkrigidbody::item_count_counts_until_the_empty_node(
            e,
            this.cast()
        )
    );
    let out = e.mem.u32(stream + 0x250);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), count);
        stream_write_word(e, out, slot.addr());
    });
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        e.vcall(stream, 0x30, &args![item]);
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
    let out = e.mem.u32(stream + 0x250);
    stream_write_word(e, out, this.addr() + BhkRigidBody::iFlags.off);
    if e.mem.u8(stream + 0x1e4) != 1 {
        typed_call!(
            FAMILY,
            0x00c8_ce70,
            crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_cinfo_endian(
                e,
                Ptr::new(cinfo)
            )
        );
    }
}

// Typed from 00c8dd10
pub fn bhk_rigid_body_set_motion_type(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    motion: i32,
) -> bool {
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return false;
    }
    let word = body.addr() + 0x2c;
    let flags = e.mem.u32(word);
    let current = e.mem.u8(body.addr() + 0xe8) as i32;
    let layer = flags & 0x7f;
    if layer == 8 || layer == 0x1d {
        let dynamic = motion > 0 && (motion < 4 || motion == 6);
        let new_layer = if dynamic { 0x1d } else { 8 };
        let new_flags = (flags & !0x7f) | new_layer;
        if motion == current {
            e.call(FIX_LAYER, &args![this, new_flags]);
        } else {
            lock(e, this);
            e.mem.set_u32(word, new_flags);
            e.call(
                RIGID_BODY_SET_MOTION_TYPE,
                &args![body, motion as u32, 1u32, 0u32],
            );
            lock(e, this);
        }
        return true;
    }
    if current == motion {
        return false;
    }
    if (4..=5).contains(&current) {
        let dynamic = e.with_stack(4, |e, slot| {
            e.mem.set_i32(slot.addr(), motion);
            e.call(0x00c8_cce0, &args![slot]).bool()
        });
        if dynamic {
            let mass = e.call(GET_DYNAMIC_MASS, &args![this]).f32();
            if mass == 0.0 {
                return false;
            }
        }
    }
    lock(e, this);
    e.call(
        RIGID_BODY_SET_MOTION_TYPE,
        &args![body, motion as u32, 1u32, 0u32],
    );
    lock(e, this);
    true
}

// Typed from 00c8ea30
pub fn bhk_rigid_body_load_binary(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) {
    e.call(ENTITY_LOAD_BINARY, &args![this, stream]);
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u8(stream + 0x1e5) != 1 {
        typed_call!(
            FAMILY,
            0x00c8_ce70,
            crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_cinfo_endian(
                e,
                Ptr::new(cinfo)
            )
        );
    }
    if e.mem.f32(cinfo + 0xc8) as f64 > e.global::<f64>(MAX_LINEAR_VELOCITY_FLOOR) {
        copy_float(e, cinfo + 0xc8, DEFAULT_MAX_LINEAR_VELOCITY);
    }
    if e.mem.f32(cinfo + 0xb0) == 0.0 && e.call(GET_DYNAMIC_MASS, &args![this]).f32() == 0.0 {
        let layer = e.mem.u32(cinfo) & 0x7f;
        if layer != 2 && layer != 0x1c {
            e.mem.set_u8(cinfo + 0xd4, 5);
        }
        if layer == 0xe {
            e.mem.set_u8(cinfo + 0xd4, 4);
        }
    }
    e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]);
    let input = e.mem.u32(stream + 0x24c);
    let read = e.mem.u32(input + 8);
    let flags = this.addr() + BhkRigidBody::iFlags.off;
    let count = e.with_stack(4, |e, four| {
        e.mem.set_u32(four.addr(), 4);
        e.call(read, &args![input, flags, 4u32, four, 1u32]).u32()
    });
    let position = e.mem.u32(input + 4);
    e.mem.set_u32(input + 4, position.wrapping_add(count));
}

// Typed from 00c8f210
pub fn bhk_rigid_body_set_fixed(e: &mut Engine, node: Ptr, fix: bool, extra: u32) {
    visit_bhk_rigid_body_set_fixed(e, node, fix, extra)
}

fn visit_bhk_rigid_body_set_fixed(e: &mut Engine, node: Ptr, fix: bool, extra: u32) {
    if node.is_null() {
        return;
    }
    e.call(NODE_PREPARE, &args![node]);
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
                if fix {
                    e.call(0x00c8_f080, &args![body]);
                } else {
                    typed_call!(
                        FAMILY,
                        0x00c8_eb20,
                        crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_un_fix(
                            e,
                            Ptr::new(body),
                            extra & 0xff != 0
                        )
                    );
                }
            }
        }
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0u32;
        loop {
            let array = e.mem.u32(as_node + 0xa0);
            let child = e.mem.u32(array + 4 * index);
            visit_bhk_rigid_body_set_fixed(e, Ptr::new(child), fix, extra);
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}

// Typed from 00c8f400
pub fn bhk_rigid_body_create_clone(e: &mut Engine, this: Ptr<BhkRigidBody>, arg: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![0u32]);
    let clone = construct_rigid_body(e);
    typed_call!(
        FAMILY,
        0x00c8_f2a0,
        crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_copy_members(
            e,
            this.cast(),
            Ptr::new(clone),
            arg
        )
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![1u32]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c8f5a0
pub fn bhk_rigid_body_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    created: Ptr,
) -> Ptr<BhkRigidBodyCinfo> {
    let (word, saved) = enter_scope(e);
    let missing = e.get(this, BhkRigidBody::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0xf0u32])
            .u32();
        let shift = 0x10 - (block & 0xf) as u8;
        let cinfo = block + u32::from(shift);
        e.mem.set_u8(cinfo - 1, shift);
        let cinfo = e
            .call(0x00c8_f510, &args![cinfo])
            .ptr::<BhkRigidBodyCinfo>();
        e.set(this, BhkRigidBody::pInfo, cinfo.cast());
        if !e.get(this, BhkRigidBody::phkObject).is_null() {
            typed_call!(
                FAMILY,
                0x00c8_cfd0,
                crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_copy_cinfo(
                    e,
                    this.cast(),
                    cinfo
                )
            );
        }
    }
    let info = e.get(this, BhkRigidBody::pInfo);
    e.mem.set_u32(word, saved);
    info.cast()
}

// Typed from 00c8f870
pub fn bhk_rigid_body_get_viewer_strings(e: &mut Engine, this: Ptr<BhkRigidBody>, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    let array = strings.addr();
    e.call(ENTITY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RIGID_BODY_CLASS_NAME);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, array, text);
    e.with_stack(0x200, |e, area| {
        let cinfo = area.addr();
        let point = cinfo + 0xe0;
        let quaternion = cinfo + 0xf0;
        let diagonal = cinfo + 0x100;
        let buffer = cinfo + 0x110;
        e.call(0x00c8_f510, &args![cinfo])
            .ptr::<BhkRigidBodyCinfo>();
        typed_call!(
            FAMILY,
            0x00c8_cfd0,
            crate::havok::service_ops::bhkrigidbody::bhk_rigid_body_copy_cinfo(
                e,
                this.cast(),
                Ptr::new(cinfo)
            )
        );
        e.call(NI_POINT3_FROM_VECTOR, &args![point, cinfo + 0x30]);
        let text = e
            .call(NI_POINT3_GET_VIEWER_STRING, &args![point, POSITION_NAME])
            .u32();
        push_viewer_string(e, array, text);
        for (lane, from) in [0x4cu32, 0x40, 0x44, 0x48].into_iter().enumerate() {
            copy_float(
                e,
                quaternion + 4 * u32::try_from(lane).expect("index fits in a game word"),
                cinfo + from,
            );
        }
        let text = e
            .call(
                NI_QUATERNION_GET_VIEWER_STRING,
                &args![quaternion, ROTATION_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        e.call(NI_POINT3_FROM_VECTOR, &args![point, cinfo + 0xa0]);
        let text = e
            .call(
                NI_POINT3_GET_VIEWER_STRING,
                &args![point, CENTER_OF_MASS_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        let float_string = |e: &mut Engine, name: u32, offset: u32| {
            let bits = x87_quiet_bits(e.mem.u32(cinfo + offset));
            e.call(NI_GET_VIEWER_STRING_FLOAT, &args![name, bits]).u32()
        };
        for (name, offset) in [
            (MASS_NAME, 0xb0),
            (LINEAR_DAMPING_NAME, 0xb4),
            (ANGULAR_DAMPING_NAME, 0xb8),
            (FRICTION_NAME, 0xc0),
            (RESTITUTION_NAME, 0xc4),
        ] {
            let text = float_string(e, name, offset);
            push_viewer_string(e, array, text);
        }
        let motion = i32::from(e.mem.i8(cinfo + 0xd4));
        typed_call!(
            FAMILY,
            0x00c8_ee20,
            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_motion_type(
                e, strings, motion
            )
        );
        for (name, offset) in [
            (MAX_LINEAR_VELOCITY_NAME, 0xc8),
            (MAX_ANGULAR_VELOCITY_NAME, 0xcc),
        ] {
            let text = float_string(e, name, offset);
            push_viewer_string(e, array, text);
        }
        for (name, offset) in [
            (LINEAR_VELOCITY_NAME, 0x50u32),
            (ANGULAR_VELOCITY_NAME, 0x60),
        ] {
            e.call(NI_POINT3_FROM_VECTOR, &args![point, cinfo + offset]);
            let text = e
                .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                .u32();
            push_viewer_string(e, array, text);
        }
        for (lane, from) in [0x70u32, 0x84, 0x98].into_iter().enumerate() {
            copy_float(
                e,
                diagonal + 4 * u32::try_from(lane).expect("index fits in a game word"),
                cinfo + from,
            );
        }
        let text = e
            .call(
                NI_POINT3_GET_VIEWER_STRING,
                &args![diagonal, INERTIA_TENSOR_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        let text = float_string(e, PENETRATION_DEPTH_NAME, 0xd0);
        push_viewer_string(e, array, text);
        let quality = e.call(0x00c8_d4a0, &args![cinfo]).u32();
        let text = e
            .call(
                NI_GET_VIEWER_STRING_TEXT,
                &args![QUALITY_TYPE_NAME, quality],
            )
            .u32();
        push_viewer_string(e, array, text);
        let count = typed_call!(
            FAMILY,
            0x00c8_d0d0,
            crate::havok::dispatch_ops::bhkrigidbody::item_count_counts_until_the_empty_node(
                e,
                this.cast()
            )
        );
        let text = e
            .call(NI_GET_VIEWER_STRING_INT, &args![ACTION_COUNT_NAME, count])
            .u32();
        push_viewer_string(e, array, text);
        let mut node = this.at(BhkRigidBody::ActionConstraint);
        loop {
            let item = e.get(node, BSSimpleList::m_item);
            if item == 0 {
                break;
            }
            let rtti = e.vcall(item, VSLOT_GET_RTTI, &args![]).u32();
            let name = e.mem.u32(rtti);
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, ITEM_FORMAT, name, item],
            );
            let text = e
                .call(NI_GET_VIEWER_STRING_TEXT, &args![ACTION_ITEM_NAME, buffer])
                .u32();
            set_viewer_string_counted(e, array, text);
            node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
            if node.is_null() {
                break;
            }
        }
        release_property_array(e, cinfo);
    });
    e.mem.set_u32(word, saved);
}
