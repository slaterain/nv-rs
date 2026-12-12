use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SYSTEM_ADD_RIGID_BODY: u32 = 0x00d0_64a0;
fn entity_active_byte(e: &mut Engine, entity: u32) -> u8 {
    e.with_stack(4, |e, scratch| {
        let result = typed_call!(
            FAMILY,
            0x00c9_bff0,
            crate::havok::sdk::hkpentity::hkp_entity_is_active(e, Ptr::new(entity), scratch)
        )
        .addr();
        e.mem.u8(result)
    })
}
fn index_of_word(e: &Engine, array: u32, word: u32) -> i32 {
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    (0..count.max(0))
        .find(|index| {
            e.mem
                .u32(data.wrapping_add((*index as u32).wrapping_mul(4)))
                == word
        })
        .unwrap_or(-1)
}
const PHYSICS_DATA_VTABLE: u32 = 0x010c_f9a4;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const SYSTEM_WITH_CONTACTS_VTABLE: u32 = 0x010d_07f4;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn append_word(e: &mut Engine, array: u32, word: u32) {
    let allocator = heap_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), word);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const MOTION_FIXED: u8 = 5;
const MOTION_KEYFRAMED: u8 = 4;
const NAME_CONSTRAINED: u32 = 0x010d_0808;
const NAME_FIXED: u32 = 0x010d_0834;
const NAME_KEYFRAMED: u32 = 0x010d_081c;
const NAME_PHANTOMS: u32 = 0x010c_41a4;
const NAME_UNCONSTRAINED: u32 = 0x010d_0848;
const SYSTEM_ADD_ACTION: u32 = 0x00d0_6590;
const SYSTEM_ADD_CONSTRAINT: u32 = 0x00d0_6540;
const SYSTEM_ADD_PHANTOM: u32 = 0x00d0_64f0;
fn name_physics_system(e: &mut Engine, system: u32, name: u32, like: u32) {
    e.call(STRING_PTR_ASSIGN, &args![system + 0x38, name]);
    let user_data = e.mem.u32(like + 0x3c);
    e.mem.set_u32(system + 0x3c, user_data);
}
fn new_physics_system(e: &mut Engine) -> u32 {
    let block = allocate_object(e, 0x44);
    typed_call!(
        FAMILY,
        0x00d0_65e0,
        crate::havok::dispatch_ops::hkpphysicssystem::physics_system_construct(e, Ptr::new(block))
    )
    .addr()
}
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
// Typed from 00d4bf70
pub fn try_move_entity(e: &mut Engine, destination: Ptr, source: Ptr, entity: u32) {
    let (destination, source) = (destination.addr(), source.addr());
    let source_index = index_of_word(e, source + 8, entity);
    if index_of_word(e, destination + 8, entity) != -1 || source_index == -1 {
        return;
    }
    let active = e.mem.u8(destination + 0x40) != 0 || entity_active_byte(e, entity) != 0;
    e.mem.set_u8(destination + 0x40, u8::from(active));
    typed_call!(
        FAMILY,
        0x00d0_64a0,
        crate::havok::callback_ops::hkpphysicssystem::physics_system_add_rigid_body(
            e,
            Ptr::new(destination),
            entity
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_6130,
        crate::havok::callback_ops::hkpphysicssystem::physics_system_remove_rigid_body(
            e,
            Ptr::new(source),
            source_index
        )
    );
}

// Typed from 00d4c000
pub fn find_by_name_ignores_case_and_unnamed_entries(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let me = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(me + 0x10) {
        let entry = e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
        let text = e.mem.u32(entry + 0x38) & 0xffff_fffe;
        if text != 0
            && typed_call!(
                FAMILY,
                0x00cb_0fe0,
                crate::havok::sdk::hkstring::hk_string_str_casecmp(e, text, name)
            ) == 0
        {
            return e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
        }
        index += 1;
    }
    0
}

// Typed from 00d4c220
pub fn the_constructor_makes_an_empty_data_object(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, PHYSICS_DATA_VTABLE);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, 0x8000_0000);
    e.mem.set_u32(me + 8, 0);
}

// Typed from 00d4c250
pub fn hkp_physics_data_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let info = e.mem.u32(me + 8);
    e.mem.set_u32(me, PHYSICS_DATA_VTABLE);
    if info != 0 {
        e.call(REMOVE_REFERENCE, &args![info]);
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(me + 0x10) {
        let system = e.mem.u32(e.mem.u32(me + 0xc) + index * 4);
        e.call(REMOVE_REFERENCE, &args![system]);
        index += 1;
    }
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(me + 0x14);
    e.mem.set_u32(me + 0x10, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xc);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x14, 0x8000_0000);
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00d4c2d0
pub fn populate_makes_the_cinfo_and_the_contact_system_and_appends_it(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    save_contacts: u8,
) {
    let me = this.addr();
    if e.mem.u32(me + 8) == 0 {
        let block = allocate_object(e, 0xf0);
        let info = typed_call!(FAMILY,0x00c9_0b80, crate::havok::sdk::support_90_constructor_writes_every_default_and_nothing_else::constructor_writes_every_default_and_nothing_else(e, Ptr::new(block))).addr();
        e.mem.set_u32(me + 8, info);
    }
    let info = e.mem.u32(me + 8);
    typed_call!(
        FAMILY,
        0x00c9_1c50,
        crate::havok::hkpworld_h::apply_cinfo(e, Ptr::new(world), Ptr::new(info))
    );
    let systems = me + 0xc;
    typed_call!(
        FAMILY,
        0x00c9_3b30,
        crate::havok::hkpworld_e::build_physics_systems(e, Ptr::new(world), systems)
    );
    if save_contacts != 0 {
        e.with_stack(8, |e, options| {
            let system = allocate_object(e, 0x50);
            typed_call!(FAMILY,0x00d0_65e0, crate::havok::dispatch_ops::hkpphysicssystem::physics_system_construct(e, Ptr::new(system)));
            e.mem.set_u32(system, SYSTEM_WITH_CONTACTS_VTABLE);
            e.mem.set_u32(system + 0x44, 0);
            e.mem.set_u32(system + 0x48, 0);
            e.mem.set_u32(system + 0x4c, 0x8000_0000);
            typed_call!(FAMILY,0x00dc_da40, crate::havok::scene_ops::hkpsavecontactpointsutil::serializes_every_entry_of_every_item(e, options, Ptr::new(world), Ptr::new(system)));
            e.mem.set_u8(system + 0x40, 0);
            append_word(e, systems, system);
        });
    }
}

// Typed from 00d4c3b0
pub fn hkp_physics_data_split_physics_systems(e: &mut Engine, source: Ptr, output: Ptr) {
    let (source, output) = (source.addr(), output.addr());
    e.with_stack(0x10, |e, entities| {
        let entities = entities.addr();
        let all = new_physics_system(e);
        for (array, adder) in [
            (8, SYSTEM_ADD_RIGID_BODY),
            (0x20, SYSTEM_ADD_ACTION),
            (0x14, SYSTEM_ADD_CONSTRAINT),
            (0x2c, SYSTEM_ADD_PHANTOM),
        ] {
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(source + array + 4) {
                let item = e.mem.u32(e.mem.u32(source + array) + index * 4);
                e.call(adder, &args![all, item]);
                index += 1;
            }
        }
        let unconstrained = new_physics_system(e);
        name_physics_system(e, unconstrained, NAME_UNCONSTRAINED, all);
        e.mem.set_u8(unconstrained + 0x40, 0);
        let fixed = new_physics_system(e);
        name_physics_system(e, fixed, NAME_FIXED, all);
        e.mem.set_u8(fixed + 0x40, 0);
        let keyframed = new_physics_system(e);
        name_physics_system(e, keyframed, NAME_KEYFRAMED, all);
        e.mem.set_u8(keyframed + 0x40, 0);
        while e.mem.i32(all + 0xc) > 0 {
            let group = new_physics_system(e);
            name_physics_system(e, group, NAME_CONSTRAINED, all);
            let first_body = e.mem.u32(e.mem.u32(all + 8));
            let active = entity_active_byte(e, first_body);
            e.mem.set_u8(group + 0x40, active);
            let first_body = e.mem.u32(e.mem.u32(all + 8));
            typed_call!(FAMILY,0x00d0_64a0, crate::havok::callback_ops::hkpphysicssystem::physics_system_add_rigid_body(e, Ptr::new(group), first_body));
            typed_call!(FAMILY,0x00d0_6130, crate::havok::callback_ops::hkpphysicssystem::physics_system_remove_rigid_body(e, Ptr::new(all), 0u32 as i32));
            loop {
                let mut moved = false;
                let mut body_index = 0i32;
                if e.mem.i32(group + 0xc) > 0 {
                    loop {
                        let body = e.mem.u32(e.mem.u32(group + 8) + body_index as u32 * 4);
                        let mut constraint = 0i32;
                        if e.mem.i32(all + 0x18) > 0 {
                            loop {
                                let current =
                                    e.mem.u32(e.mem.u32(all + 0x14) + constraint as u32 * 4);
                                if e.mem.u32(current + 0x14) == body
                                    || e.mem.u32(current + 0x18) == body
                                {
                                    moved = true;
                                    typed_call!(FAMILY,0x00d0_6540, crate::havok::callback_ops::hkpphysicssystem::physics_system_add_constraint(e, Ptr::new(group), current));
                                    let current =
                                        e.mem.u32(e.mem.u32(all + 0x14) + constraint as u32 * 4);
                                    let other = e.mem.u32(current + 0x18)
                                        ^ e.mem.u32(current + 0x14)
                                        ^ body;
                                    if other != 0 && e.mem.u8(other + 0xe8) != MOTION_FIXED {
                                        typed_call!(FAMILY,0x00d4_bf70, crate::havok::scene_ops::hkpphysicsdata::try_move_entity(e, Ptr::new(group), Ptr::new(all), other));
                                    }
                                    typed_call!(FAMILY,0x00d0_61b0, crate::havok::callback_ops::hkpphysicssystem::physics_system_remove_constraint(e, Ptr::new(all), constraint));
                                } else {
                                    constraint += 1;
                                }
                                if constraint >= e.mem.i32(all + 0x18) {
                                    break;
                                }
                            }
                        }
                        let mut action = 0i32;
                        if e.mem.i32(all + 0x24) > 0 {
                            loop {
                                e.mem.set_u32(entities, 0);
                                e.mem.set_u32(entities + 4, 0);
                                e.mem.set_u32(entities + 8, 0x8000_0000);
                                let current = e.mem.u32(e.mem.u32(all + 0x20) + action as u32 * 4);
                                e.vcall(current, 0x10, &args![entities]);
                                let mut limit = e.mem.i32(entities + 4);
                                let mut found = false;
                                if limit > 0 {
                                    let mut position = 0i32;
                                    loop {
                                        let data = e.mem.u32(entities);
                                        if e.mem.u32(data + position as u32 * 4) == body {
                                            let current = e
                                                .mem
                                                .u32(e.mem.u32(all + 0x20) + action as u32 * 4);
                                            typed_call!(FAMILY,0x00d0_6590, crate::havok::callback_ops::hkpphysicssystem::physics_system_add_action(e, Ptr::new(group), current));
                                            typed_call!(FAMILY,0x00d0_61f0, crate::havok::callback_ops::hkpphysicssystem::physics_system_remove_action(e, Ptr::new(all), action));
                                            found = true;
                                            limit = e.mem.i32(entities + 4);
                                            let mut other_index = 0i32;
                                            if limit > 0 {
                                                loop {
                                                    let data = e.mem.u32(entities);
                                                    let other =
                                                        e.mem.u32(data + other_index as u32 * 4);
                                                    if other != body
                                                        && e.mem.u8(other + 0xe8) != MOTION_FIXED
                                                    {
                                                        typed_call!(FAMILY,0x00d4_bf70, crate::havok::scene_ops::hkpphysicsdata::try_move_entity(e, Ptr::new(group), Ptr::new(all), other));
                                                        limit = e.mem.i32(entities + 4);
                                                    }
                                                    other_index += 1;
                                                    if other_index >= limit {
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                        position += 1;
                                        if position >= limit {
                                            break;
                                        }
                                    }
                                }
                                if !found {
                                    action += 1;
                                }
                                let allocator = heap_allocator(e);
                                let capacity = e.mem.u32(entities + 8);
                                e.mem.set_u32(entities + 4, 0);
                                if (capacity as i32) >= 0 {
                                    let data = e.mem.u32(entities);
                                    e.vcall(
                                        allocator,
                                        0x10,
                                        &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
                                    );
                                }
                                let more = action < e.mem.i32(all + 0x24);
                                e.mem.set_u32(entities, 0);
                                e.mem.set_u32(entities + 8, 0x8000_0000);
                                if !more {
                                    break;
                                }
                            }
                        }
                        body_index += 1;
                        if body_index >= e.mem.i32(group + 0xc) {
                            break;
                        }
                    }
                }
                if !moved {
                    break;
                }
            }
            if e.mem.u32(group + 0x18) == 0 && e.mem.u32(group + 0x24) == 0 {
                let body = e.mem.u32(e.mem.u32(group + 8));
                let active = e.mem.u32(body + 0xcc) == 0 || entity_active_byte(e, body) != 0;
                let motion = e.mem.u8(body + 0xe8);
                let target = if motion == MOTION_KEYFRAMED {
                    let was = e.mem.u8(keyframed + 0x40) != 0;
                    e.mem.set_u8(keyframed + 0x40, u8::from(was || active));
                    keyframed
                } else if motion == MOTION_FIXED {
                    fixed
                } else {
                    let was = e.mem.u8(unconstrained + 0x40) != 0;
                    e.mem.set_u8(unconstrained + 0x40, u8::from(was || active));
                    unconstrained
                };
                typed_call!(FAMILY,0x00d0_64a0, crate::havok::callback_ops::hkpphysicssystem::physics_system_add_rigid_body(e, Ptr::new(target), body));
                e.vcall(group, 0, &args![1u32]);
            } else {
                append_word(e, output + 0x10, group);
            }
        }
        for (slot, system) in [(4, keyframed), (0, fixed), (8, unconstrained)] {
            if e.mem.u32(system + 0xc) != 0 {
                e.mem.set_u32(output + slot, system);
            } else {
                e.vcall(system, 0, &args![1u32]);
                e.mem.set_u32(output + slot, 0);
            }
        }
        if e.mem.i32(all + 0x30) > 0 {
            let phantoms = new_physics_system(e);
            name_physics_system(e, phantoms, NAME_PHANTOMS, all);
            e.mem.set_u32(output + 0xc, phantoms);
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(all + 0x30) {
                let item = e.mem.u32(e.mem.u32(all + 0x2c) + index * 4);
                typed_call!(FAMILY,0x00d0_64f0, crate::havok::callback_ops::hkpphysicssystem::physics_system_add_phantom(e, Ptr::new(phantoms), item));
                index += 1;
            }
        } else {
            e.mem.set_u32(output + 0xc, 0);
        }
        e.vcall(all, 0, &args![1u32]);
    });
}
