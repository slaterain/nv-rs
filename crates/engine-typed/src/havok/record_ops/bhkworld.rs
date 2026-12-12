use super::layouts::{BhkNiCollisionObject, BhkPickData, BhkWorld};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
const GLOBAL_PICK_LIMIT_ALTERNATE: u32 = 0x011a_fe78;
const GLOBAL_PICK_LIMIT_NORMAL: u32 = 0x011a_fe74;
const GLOBAL_PICK_LIMIT_SELECTOR: u32 = 0x0126_77cc;
const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
const HIT_COPY_FROM_INPUT: u32 = 0x009c_1a70;
const HIT_COPY_FROM_OUTPUT: u32 = 0x009c_1aa0;
const PICK_CALC_TO: u32 = 0x0045_8840;
const PROFILE_BEGIN_PICK_OBJECT: u32 = 0x010c_41fc;
const PROFILE_END: u32 = 0x010c_41f8;
const SORT_HITS: u32 = 0x00c8_55f0;
fn cast_ray_with_filter(e: &mut Engine, world: u32, pick: Ptr, filter: u32, output: u32) {
    e.with_stack(0x4c, |e, caster| {
        e.mem.set_u32(caster.addr(), RAY_COLLECTOR_VTABLE);
        e.mem.set_u32(caster.addr() + 0x40, 0);
        e.mem.set_u32(caster.addr() + 0x44, 0);
        let first = e.mem.u32(world + 0x58);
        let second = e.mem.u32(world + 0x7c);
        typed_call!(
            FAMILY,
            0x00cb_f860,
            crate::havok::casts::caster_cast_ray(
                e,
                caster,
                Ptr::new(first),
                pick,
                Ptr::new(second),
                filter,
                output
            )
        );
    });
}
fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.global::<u32>(GLOBAL_PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const GLOBAL_PROFILE_SLOT: u32 = 0x0126_835c;
const RAY_COLLECTOR_VTABLE: u32 = 0x010c_3bd4;
const SLOT_GET_HK_WORLD: u32 = 0x94;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00c66250
pub fn sets_the_reset_flag(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    _unused_1: u32,
) {
    let flags = e.get(collision_object, BhkNiCollisionObject::m_uFlags);
    e.set(
        collision_object,
        BhkNiCollisionObject::m_uFlags,
        flags | 0x40,
    );
}

// Typed from 00c66260
pub fn sets_or_clears_the_active_flag(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let value = e.mem.u32(request.addr().wrapping_add(0xc));
    let flags = e.get(collision_object, BhkNiCollisionObject::m_uFlags);
    if value != 0 {
        e.set(
            collision_object,
            BhkNiCollisionObject::m_uFlags,
            flags | 0x1,
        );
    } else {
        e.set(
            collision_object,
            BhkNiCollisionObject::m_uFlags,
            flags & 0xfffe,
        );
    }
}

// Typed from 00c66280
pub fn calls_slot_b0_with_the_value_zero_and_the_flag(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) -> u32 {
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(0x10)) != 0);
    let value = e.mem.u32(request.addr().wrapping_add(0xc));
    e.vcall(collision_object.addr(), 0xb0, &args![value, 0u32, flag])
        .u32()
}

// Typed from 00c662b0
pub fn calls_slot_c0_with_the_flag(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) -> u32 {
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(0xc)) != 0);
    e.vcall(collision_object.addr(), 0xc0, &args![flag]).u32()
}

// Typed from 00c66de0
pub fn bhk_world_link(e: &mut Engine, this: Ptr<BhkWorld>, linked: u32) {
    if !this.is_null() {
        let world = e.vcall(this.addr(), 0x94, &[]).u32();
        if world != 0 {
            e.mem.set_u32(
                world + 0x350,
                if linked & 0xff != 0 { this.addr() } else { 0 },
            );
        }
    }
    e.call(0x00c8_7c90, &args![this, linked]);
}

// Typed from 00c66f90
pub fn bhk_world_has_active_items(e: &mut Engine, this: Ptr<BhkWorld>) -> bool {
    let world = e.vcall(this.addr(), 0x94, &[]).u32();
    world != 0 && e.mem.u32(world + 0x2c) != 0
}

// Typed from 00c66fd0
pub fn bhk_pick_data_get_hk_rigid_body(e: &mut Engine, this: Ptr<BhkPickData>) -> Ptr {
    let collidable = e.get(this, BhkPickData::rootCollidable);
    if collidable.is_null() || e.mem.u8(collidable.addr() + 0x18) != 1 {
        return Ptr::NULL;
    }
    Ptr::new(
        collidable
            .addr()
            .wrapping_add_signed(e.mem.i8(collidable.addr() + 0x10) as i32),
    )
}

// Typed from 00c67110
pub fn calls_slot_a0_of_the_world_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    _unused_1: u32,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    e.vcall(world_object.addr(), 0xa0, &args![]);
}

// Typed from 00c67130
pub fn hands_the_flag_to_the_world_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(0xc)) != 0);
    e.call(0x00c8_5d20, &args![world_object, flag]);
}

// Typed from 00c67150
pub fn copies_the_float_to_offset_94_of_the_havok_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(8));
    let value = x87_quiet_bits(e.mem.u32(request.addr().wrapping_add(0xc)));
    e.mem.set_u32(havok_object.wrapping_add(0x94), value);
}

// Typed from 00c67180
pub fn copies_the_float_to_offset_90_of_the_havok_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(8));
    let value = x87_quiet_bits(e.mem.u32(request.addr().wrapping_add(0xc)));
    e.mem.set_u32(havok_object.wrapping_add(0x90), value);
}

// Typed from 00c671b0
pub fn hands_the_flag_to_the_body(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    if collision_object.is_null() {
        return;
    }
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(0xc)) != 0);
    e.call(0x0056_1580, &args![body, flag]);
}

// Typed from 00c671f0
pub fn leaves_an_empty_scene_object_and_a_null_scene_object_alone(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    _unused_1: u32,
) {
    let scene_object = e.get(collision_object, BhkNiCollisionObject::m_pkSceneObject);
    if scene_object.is_null() {
        return;
    }
    let me = scene_object.addr();
    let held = e.mem.u32(me.wrapping_add(0x1c));
    if held != 0 {
        if e.call(0x00fd_f1c4, &args![held.wrapping_add(4)]).u32() == 0 {
            e.vcall(held, 4, &args![]);
        }
        e.mem.set_u32(me.wrapping_add(0x1c), 0);
    }
    let again = e.mem.u32(me.wrapping_add(0x1c));
    if again != 0 && e.mem.u32(again.wrapping_add(8)) != me {
        e.vcall(again, 0x8c, &args![me]);
    }
}

// Typed from 00c67240
pub fn hands_the_value_to_the_world_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let value = e.mem.u32(request.addr().wrapping_add(0xc));
    e.call(0x00c8_5ce0, &args![world_object, value]);
}

// Typed from 00c67260
pub fn without_a_havok_object_only_clears_the_request_byte(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(8));
    if havok_object != 0 {
        // The out byte is the frame's argument slot (`ESP+8`): `00c9bff0` writes the state
        // there and answers its address, and the byte is tested through that address, so the
        // test is made while the slot is there. (Scoped to `00c9bff0` alone, the byte was read
        // from a freed block.)
        let active = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), collision_object.addr());
            let found = typed_call!(
                FAMILY,
                0x00c9_bff0,
                crate::havok::sdk::hkpentity::hkp_entity_is_active(e, Ptr::new(havok_object), slot)
            )
            .addr();
            e.mem.u8(found) != 0
        });
        if active {
            let count = e.mem.u32(request.addr().wrapping_add(0xc));
            e.mem
                .set_u32(request.addr().wrapping_add(0xc), count.wrapping_add(1));
        }
    }
    e.mem.set_u8(request.addr().wrapping_add(4), 0);
}

// Typed from 00c672a0
pub fn without_a_havok_object_only_updates_the_filter(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e
        .get(collision_object, BhkNiCollisionObject::spWorldObject)
        .addr();
    let new_bits = e.mem.u32(request.addr().wrapping_add(0x10));
    let expected = e.mem.u32(request.addr().wrapping_add(0xc));
    let havok_object = e.mem.u32(world_object.wrapping_add(8));
    let mut word = 0;
    if havok_object != 0 {
        let member = havok_object.wrapping_add(0x10);
        if member != 0 {
            word = e.mem.u32(member.wrapping_add(0x1c));
        }
    }
    let current = word & 0x7f;
    if new_bits == current {
        return;
    }
    if expected != 0 && expected != current {
        return;
    }
    let updated = ((word ^ new_bits) & 0x7f) ^ word;
    if havok_object != 0 {
        e.call(0x00a2_9680, &args![world_object]);
        let member = havok_object.wrapping_add(0x10);
        e.call(0x00a2_9680, &args![world_object]);
        if member != 0 {
            e.mem.set_u32(member.wrapping_add(0x1c), updated);
        }
    }
    e.vcall(world_object, 0xc4, &args![]);
}

// Typed from 00c68990
pub fn sets_or_clears_bit_6_of_the_body_flags(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    request: Ptr,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let flags = e.mem.u32(body.wrapping_add(0x10));
    if e.mem.u32(request.addr().wrapping_add(0xc)) != 0 {
        e.mem.set_u32(body.wrapping_add(0x10), flags | 0x40);
    } else {
        e.mem.set_u32(body.wrapping_add(0x10), flags & 0xffff_ffbf);
    }
}

// Typed from 00c689c0
pub fn needs_a_world_object_and_a_body(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    _unused_1: u32,
) {
    let world_object = e.get(collision_object, BhkNiCollisionObject::spWorldObject);
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), 0x40, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(8));
    if havok_object != 0 && e.mem.u8(havok_object.wrapping_add(0xe8)) != 5 {
        return;
    }
    e.vcall(body, 0xe4, &args![4u32]);
}

// Typed from 00c68e30
pub fn bhk_world_set_debug_object_color(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    object: Ptr,
    color: u32,
) {
    let wrapper = e.mem.u32(object.addr() + 8);
    let reference = if wrapper != 0 { wrapper + 0x10 } else { 0 };
    let array = this.addr() + 0x7c;
    let memory = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(memory + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, reference);
        e.mem.set_u32(slot + 4, color);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00c696d0
pub fn bhk_world_pick_object(e: &mut Engine, this: Ptr<BhkWorld>, pick: Ptr) -> bool {
    let base = pick.addr();
    if e.global::<u8>(GLOBAL_PICK_COUNT_OVERRIDE) == 0 {
        let limit = if e.global::<u8>(GLOBAL_PICK_LIMIT_SELECTOR) != 0 {
            e.global::<f32>(GLOBAL_PICK_LIMIT_ALTERNATE)
        } else {
            e.global::<f32>(GLOBAL_PICK_LIMIT_NORMAL)
        };
        if limit < e.global::<f32>(GLOBAL_WORLD_FLOAT) {
            e.mem.set_u8(base + 0xac, 1);
            e.mem.set_f32(base + 0x40, 1.0);
            e.mem.set_u32(base + 0x44, u32::MAX);
            e.mem.set_u32(base + 0x50, u32::MAX);
            e.mem.set_u32(base + 0x80, 0);
            e.mem.set_u32(base + 0x70, 0);
            return false;
        }
    }
    profile_record(e, PROFILE_BEGIN_PICK_OBJECT);
    let mut hit = false;
    let world = hk_world(e, this.cast());
    if world != 0 {
        e.call(PICK_CALC_TO, &args![pick]);
        let result = base + 0x30;
        e.mem.set_f32(base + 0x40, 1.0);
        e.mem.set_u32(base + 0x80, 0);
        e.mem.set_u32(base + 0x44, u32::MAX);
        e.mem.set_u32(base + 0x70, 0);
        e.mem.set_u32(base + 0x50, u32::MAX);
        let output = e.mem.u32(base + 0xa8);
        let filter = e.mem.u32(base + 0xa0);
        if output != 0 {
            if filter == 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1f70,
                    crate::havok::casts::world_cast_ray(e, Ptr::new(world), pick.addr(), output)
                );
            } else {
                cast_ray_with_filter(e, world, pick, filter, output);
            }
            if e.mem.u32(output + 0x14) != 0 {
                e.call(SORT_HITS, &args![output]);
                let best = e.mem.u32(output + 0x10);
                e.call(HIT_COPY_FROM_OUTPUT, &args![result, best]);
                let value = e.mem.u32(best + 0x50);
                e.mem.set_u32(result + 0x50, value);
                hit = true;
            }
        } else {
            let input = e.mem.u32(base + 0xa4);
            if input != 0 {
                e.mem.set_f32(input + 0x20, 1.0);
                e.mem.set_u32(input + 0x60, 0);
                e.mem.set_u32(input + 0x24, u32::MAX);
                e.mem.set_u32(input + 0x50, 0);
                e.mem.set_u32(input + 0x30, u32::MAX);
                e.mem.set_f32(input + 4, 1.0);
                if filter == 0 {
                    typed_call!(
                        FAMILY,
                        0x00c9_1f70,
                        crate::havok::casts::world_cast_ray(e, Ptr::new(world), pick.addr(), input)
                    );
                } else {
                    cast_ray_with_filter(e, world, pick, filter, input);
                }
                if e.mem.u32(input + 0x60) != 0 {
                    e.call(HIT_COPY_FROM_INPUT, &args![result, input + 0x10]);
                    hit = true;
                }
            } else {
                typed_call!(
                    FAMILY,
                    0x00c9_2040,
                    crate::havok::hkpworld_i::cast_ray_ov2(e, Ptr::new(world), pick.addr(), result)
                );
                hit = e.mem.u32(base + 0x80) != 0;
            }
        }
    }
    profile_record(e, PROFILE_END);
    hit
}
