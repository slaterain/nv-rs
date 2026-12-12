use super::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::BSSimpleList;
const HK_UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;
fn swap_word(e: &mut Engine, address: u32) {
    let word = e.mem.u32(address);
    e.mem.set_u32(address, word.swap_bytes());
}
const AABB_HIGH_FILL: u32 = 0x0101_7d00;
const AABB_LOW_FILL: u32 = 0x0104_ffb8;
const AABB_W_FILL: u32 = 0x0101_1d78;
const SHAPE_QUERY_CONTEXT: u32 = 0x0126_8370;
fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    e.call(EMPTY_LOCK, &args![this]);
}
const EMPTY_LOCK: u32 = 0x00a2_9680;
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
const ACTION_LIST_CLEAR: u32 = 0x004e_e920;
const ENTITY_KILL: u32 = 0x00c9_d4c0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const CONSTRAINT_RTTI: u32 = 0x0126_818c;
const FIXED_CONSTRAINT_RTTI: u32 = 0x0126_8628;
const VSLOT_ADD: u32 = 0x9c;
fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, VSLOT_GET_RTTI, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}
const VSLOT_GET_RTTI: u32 = 0x08;
const CONSTRAINT_GET_WORLD: u32 = 0x00c8_9a00;
const VSLOT_REMOVE: u32 = 0xa0;
fn item_kind(e: &mut Engine, item: u32) -> (bool, bool) {
    if is_kind_of(e, item, CONSTRAINT_RTTI) {
        (true, false)
    } else {
        (false, is_kind_of(e, item, ACTION_RTTI))
    }
}
const ACTION_RTTI: u32 = 0x0126_8158;
const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const VSLOT_GET_CENTER_OF_MASS_IN_WORLD: u32 = 0xf0;
const VSLOT_IS_NODE: u32 = 0x0c;
fn add_vectors(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}
fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn splat(value: f32) -> Vector {
    [value; 4]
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
type Vector = [f32; 4];
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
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
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const DEFAULT_CINFO_MAX_ANGULAR_VELOCITY: u32 = 0x010c_60d8;
const DEFAULT_CINFO_MAX_LINEAR_VELOCITY: u32 = 0x0102_2958;
const RIGID_BODY_CINFO_HK_CONSTRUCT: u32 = 0x00cf_5ea0;
// Typed from 00c8cd20
pub fn bhk_rigid_body_get_max_angular_velocity(e: &mut Engine, this: Ptr<BhkRigidBody>) -> f32 {
    if this.is_null() {
        return 0.0;
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return 0.0;
    }
    let motion = typed_call!(
        FAMILY,
        0x00ca_86c0,
        crate::havok::bodies::keyframed_word(e, body)
    );
    let index = if motion != 0 {
        e.mem.u8(motion + 0xbd)
    } else {
        let quantised = e.mem.u8(body.addr() + 0x19d);
        let bits = x87_quiet_bits(e.mem.u32(QUANTISED_FLOAT_TABLE + 4 * quantised as u32));
        e.with_stack(8, |e, scratch| {
            let value = scratch.addr();
            let byte = value + 4;
            e.mem.set_u32(value, bits);
            e.call(HK_UFLOAT8_ASSIGN, &args![byte, value]);
            e.mem.u8(byte)
        })
    };
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(QUANTISED_FLOAT_TABLE + 4 * index as u32),
    ))
}

// Typed from 00c8cdb0
pub fn swapping_the_inertia_tensor_swaps_twelve_words(e: &mut Engine, matrix: Ptr) {
    for word in 0..12 {
        swap_word(e, matrix.addr() + 4 * word);
    }
}

// Typed from 00c8cdf0
pub fn bhk_rigid_body_cinfo_scale(e: &mut Engine, this: Ptr<BhkRigidBodyCinfo>, scale: f32) {
    let base = this.addr();
    for lane in 0..4 {
        let at = base + BhkRigidBodyCinfo::m_centerOfMass.off + 4 * lane;
        let value = e.mem.f32(at);
        e.mem.set_f32(at, scale * value);
    }
    let cube = crate::native::to_float((scale as f64 * scale as f64) * scale as f64);
    for column in [0x70u32, 0x80, 0x90] {
        for lane in 0..3 {
            let at = base + column + 4 * lane;
            let value = e.mem.f32(at);
            e.mem
                .set_f32(at, crate::native::to_float(value as f64 * cube as f64));
        }
    }
    let at = base + BhkRigidBodyCinfo::m_mass.off;
    let mass = e.mem.f32(at);
    e.mem
        .set_f32(at, crate::native::to_float(scale as f64 * mass as f64));
}

// Typed from 00c8d0d0
pub fn item_count_counts_until_the_empty_node(e: &mut Engine, this: Ptr<BhkRigidBody>) -> u32 {
    let mut count = 0;
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    while e.get(node, BSSimpleList::m_item) != 0 {
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        count += 1;
        if node.is_null() {
            break;
        }
    }
    count
}

// Typed from 00c8d390
pub fn bhk_rigid_body_get_aabb_local(e: &mut Engine, this: Ptr<BhkRigidBody>, out: Ptr) {
    let mut shape = 0;
    if !this.is_null() {
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            shape = e.mem.u32(body.addr() + 0x10);
        }
    }
    if shape != 0 {
        let margin = x87_quiet_bits(e.mem.u32(AABB_HIGH_FILL));
        e.vcall(shape, 0x1c, &args![SHAPE_QUERY_CONTEXT, margin, out]);
    } else {
        let low = e.mem.u32(AABB_LOW_FILL);
        let high = e.mem.u32(AABB_HIGH_FILL);
        let w = e.mem.u32(AABB_W_FILL);
        for (lane, value) in [low, low, low, w].into_iter().enumerate() {
            e.mem.set_u32(
                out.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
        for (lane, value) in [high, high, high, w].into_iter().enumerate() {
            e.mem.set_u32(
                out.addr() + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
    }
}

// Typed from 00c8d510
pub fn old_cinfo_conversion_renumbers_the_motion_and_moves_the_floats(
    e: &mut Engine,
    this: Ptr<BhkRigidBodyCinfo>,
    old: Ptr,
) {
    let dest = this.addr();
    let src = old.addr();
    e.mem.set_f32(dest + 0xbc, 1.0);
    e.mem.set_u32(dest + 0x28, 0);
    let filter = e.mem.u32(src);
    e.mem.set_u32(dest, filter);
    e.mem.set_u32(dest + 0x20, filter);
    let shape = e.mem.u32(src + 0x24);
    e.mem.set_u32(dest + 0x24, shape);
    let response = e.mem.u8(src + 0x28);
    e.mem.set_u8(dest + 0x2c, response);
    let delay = e.mem.u16(src + 0x2a);
    e.mem.set_u16(dest + 0x2e, delay);
    for block in 0..8 {
        copy_vector(e, dest + 0x30 + 0x10 * block, src + 0x30 + 0x10 * block);
    }
    for (to, from) in [
        (0xb0u32, 0xb0u32),
        (0xb4, 0xb4),
        (0xb8, 0xb8),
        (0xc0, 0xbc),
        (0xc4, 0xc0),
        (0xc8, 0xc4),
        (0xcc, 0xc8),
        (0xd0, 0xcc),
    ] {
        copy_float(e, dest + to, src + from);
    }
    let mut motion = e.mem.i8(src + 0xd0) as i32 as u32;
    if motion >= 5 {
        motion = motion.wrapping_sub(2);
    } else if motion >= 3 {
        motion -= 1;
    }
    e.mem.set_u8(dest + 0xd4, motion.to_le_bytes()[0]);
    let deactivation = e.mem.u8(src + 0xd1) == 2;
    e.mem.set_u8(dest + 0xd5, u8::from(deactivation));
    let solver = e.mem.u8(src + 0xd2);
    e.mem.set_u8(dest + 0xd6, solver);
    let mut quality = e.mem.i8(src + 0xd3) as i32;
    if quality < 3 {
        quality -= 1;
    }
    e.mem.set_u8(dest + 0xd7, quality.to_le_bytes()[0]);
}

// Typed from 00c8da40
pub fn bhk_rigid_body_kill(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    let (word, saved) = enter_scope(e);
    let list = this.at(BhkRigidBody::ActionConstraint);
    e.call(ACTION_LIST_CLEAR, &args![list]);
    e.call(ENTITY_KILL, &args![this]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8dac0
pub fn bhk_rigid_body_add_act_con_to_world(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) {
    let restricted = (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 != 0;
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        let add_lanes = if restricted {
            is_kind_of(e, item, CONSTRAINT_RTTI) && {
                let item = e.get(node, BSSimpleList::m_item);
                item != 0 && is_kind_of(e, item, FIXED_CONSTRAINT_RTTI)
            }
        } else {
            true
        };
        if add_lanes {
            let item = e.get(node, BSSimpleList::m_item);
            e.vcall(item, VSLOT_ADD, &args![world]);
        }
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
}

// Typed from 00c8e770
pub fn bhk_rigid_body_remove_action_constraints_from_world(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
) {
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        if e.get(node, BSSimpleList::m_pkNext) == 0 && e.get(node, BSSimpleList::m_item) == 0 {
            return;
        }
        let item = e.get(node, BSSimpleList::m_item);
        if item != 0 {
            let in_world = match item_kind(e, item) {
                (true, _) => e.call(CONSTRAINT_GET_WORLD, &args![item]).u32() != 0,
                (false, true) => {
                    typed_call!(
                        FAMILY,
                        0x00c8_7a40,
                        crate::havok::bodies::world_of(e, Ptr::new(item))
                    ) != 0
                }
                (false, false) => false,
            };
            if in_world {
                e.vcall(item, VSLOT_REMOVE, &args![]);
            }
        }
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            return;
        }
    }
}

// Typed from 00c8e800
pub fn accumulates_the_mass_weighted_centre(e: &mut Engine, node: Ptr, centre: Ptr, total: Ptr) {
    visit_accumulates_the_mass_weighted_centre(e, node, centre, total)
}

fn visit_accumulates_the_mass_weighted_centre(e: &mut Engine, node: Ptr, centre: Ptr, total: Ptr) {
    if node.is_null() {
        return;
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 {
        let mut index = 0u32;
        if e.mem.u16(as_node + 0xa6) != 0 {
            loop {
                let children = e.mem.u32(as_node + 0xa0);
                let child = e.mem.u32(children + 4 * index);
                visit_accumulates_the_mass_weighted_centre(e, Ptr::new(child), centre, total);
                index += 1;
                if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                    break;
                }
            }
        }
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision == 0 {
        return;
    }
    if !is_kind_of(e, collision, COLLISION_OBJECT_KEY) {
        return;
    }
    let body = e.mem.u32(collision + 0x10);
    if body == 0 {
        return;
    }
    let mass = e.call(GET_DYNAMIC_MASS, &args![body]).f32();
    e.with_stack(0x10, |e, world_centre| {
        e.vcall(
            body,
            VSLOT_GET_CENTER_OF_MASS_IN_WORLD,
            &args![world_centre],
        );
        let sum = crate::native::to_float(e.mem.f32(total.addr()) as f64 + mass as f64);
        e.mem.set_f32(total.addr(), sum);
        let ratio = crate::native::to_float(mass as f64 / sum as f64);
        let blend = splat(ratio);
        let old = load_vector(e, centre.addr());
        let new = load_vector(e, world_centre.addr());
        let mixed = add_vectors(
            multiply(subtract(load_vector(e, ONES_VECTOR), blend), old),
            multiply(new, blend),
        );
        store_vector(e, centre.addr(), mixed);
    });
}

// Typed from 00c8eb20
pub fn bhk_rigid_body_un_fix(e: &mut Engine, this: Ptr<BhkRigidBody>, add_to_world: bool) {
    let (word, saved) = enter_scope(e);
    if (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 != 0 {
        let world = typed_call!(
            FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, this.cast())
        );
        let world_field = if world == 0 {
            0
        } else {
            e.mem.u32(world + 0x350)
        };
        if world_field != 0 {
            let mut node = this.at(BhkRigidBody::ActionConstraint);
            loop {
                let item = e.get(node, BSSimpleList::m_item);
                if item == 0 {
                    break;
                }
                if !is_kind_of(e, item, CONSTRAINT_RTTI) {
                    panic!("00c8eb20 loops forever on a list item that is not a bhkConstraint");
                }
                if e.call(CONSTRAINT_GET_WORLD, &args![item]).u32() != 0 {
                    e.vcall(item, VSLOT_REMOVE, &args![]);
                    typed_call!(FAMILY,0x00c8_8990, crate::havok::dispatch_ops::weaponobject::erasing_a_node_takes_over_the_next_object(e, this.at(BhkRigidBody::ActionConstraint).addr()));
                } else {
                    node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
                    if add_to_world {
                        e.vcall(item, VSLOT_ADD, &args![world_field]);
                    }
                }
                if node.is_null() {
                    break;
                }
            }
            let flags = e.get(this, BhkRigidBody::iFlags);
            e.set(this, BhkRigidBody::iFlags, flags & 0xffff_fffb);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8ec60
pub fn empties_the_list_removing_items_that_are_in_a_world(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
) {
    let head = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(head, BSSimpleList::m_item);
        if item == 0 {
            return;
        }
        let in_world = match item_kind(e, item) {
            (true, _) => e.call(CONSTRAINT_GET_WORLD, &args![item]).u32() != 0,
            (false, true) => {
                typed_call!(
                    FAMILY,
                    0x00c8_7a40,
                    crate::havok::bodies::world_of(e, Ptr::new(item))
                ) != 0
            }
            (false, false) => false,
        };
        if in_world {
            e.vcall(item, VSLOT_REMOVE, &args![]);
        }
        typed_call!(
            FAMILY,
            0x00c8_8990,
            crate::havok::dispatch_ops::weaponobject::erasing_a_node_takes_over_the_next_object(
                e,
                head.addr()
            )
        );
    }
}

// Typed from 00c8ee20
pub fn bhk_rigid_body_add_motion_type(e: &mut Engine, strings: Ptr, motion: i32) {
    let value = match motion {
        1 => 0x010c_60d0,
        2 => 0x010c_60c0,
        3 => 0x010c_60bc,
        4 => 0x010c_60b0,
        5 => 0x010c_60a8,
        6 => 0x010c_609c,
        _ => 0x010c_6094,
    };
    let text = e
        .call(NI_GET_VIEWER_STRING_TEXT, &args![0x010c_60c8u32, value])
        .u32();
    if (1..=6).contains(&motion) {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), text);
            e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        });
    } else {
        push_viewer_string(e, strings.addr(), text);
    }
}

// Typed from 00c8ef80
pub fn bhk_rigid_body_add_act_con(e: &mut Engine, this: Ptr<BhkRigidBody>, item: u32) {
    let (word, saved) = enter_scope(e);
    if item != 0 {
        let (constraint, action) = item_kind(e, item);
        if constraint || action {
            e.call(INTERLOCKED_INCREMENT, &args![item + 4]);
            e.with_stack(4, |e, held| {
                e.mem.set_u32(held.addr(), item);
                typed_call!(FAMILY,0x00c8_0a30, crate::havok::dispatch_ops::bhkutilfunctions::bs_simple_list_ni_pointer_bhk_serializable_add_head(e, this.at(BhkRigidBody::ActionConstraint).cast(), held));
            });
            if e.call(INTERLOCKED_DECREMENT, &args![item + 4]).u32() == 0 {
                e.vcall(item, 4, &args![]);
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8f510
pub fn bhk_rigid_body_cinfo_construct(
    e: &mut Engine,
    this: Ptr<BhkRigidBodyCinfo>,
) -> Ptr<BhkRigidBodyCinfo> {
    let base = this.addr();
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0x8000_0000);
    e.mem.set_u8(base + 8, 1);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u8(base + 0x18, 1);
    e.mem.set_u16(base + 0x1a, 0xffff);
    e.call(RIGID_BODY_CINFO_HK_CONSTRUCT, &args![base + 0x20]);
    copy_float(e, base + 0xc8, DEFAULT_CINFO_MAX_LINEAR_VELOCITY);
    e.mem.set_u8(base + 0xd7, 0xff);
    copy_float(e, base + 0xcc, DEFAULT_CINFO_MAX_ANGULAR_VELOCITY);
    this
}
