use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const WORLD_DELETION_LISTENER_VTABLE: u32 = 0x010c_b1c4;
const ACTION_LISTENER_VTABLE: u32 = 0x010c_b1d4;
const CONSTRAINT_LISTENER_VTABLE: u32 = 0x010c_b1e4;
const VIEWER_REGISTRATIONS: [u32; 19] = [
    0x00d6_ad40,
    0x00d6_a850,
    0x00d6_a180,
    0x00d6_9a00,
    0x00d6_8e40,
    0x00d6_88d0,
    0x00d6_8800,
    0x00d6_86f0,
    0x00d6_7e10,
    0x00d6_78c0,
    0x00d6_6c90,
    0x00d6_6af0,
    0x00d6_5950,
    0x00d6_51c0,
    0x00d6_4630,
    0x00d6_3da0,
    0x00d6_3400,
    0x00d6_3000,
    0x00d6_2e60,
];
const CONSTRAINTS: (u32, u32) = (0x0126_908c, 0x010c_b200);
const ACTIONS: (u32, u32) = (0x0126_90d4, 0x010c_41dc);
const RELEASE: u32 = 0x00c9_05b0;
fn find_word(e: &Engine, array: u32, value: u32) -> Option<u32> {
    let size = e.mem.i32(array + 4);
    if size <= 0 {
        return None;
    }
    let data = e.mem.u32(array);
    (0..size as u32).find(|index| e.mem.u32(data.wrapping_add(4 * index)) == value)
}
fn notify_listener_kinds(e: &mut Engine, this: u32, tables: u32, slot: u32) {
    for (data_at, size_at, listener) in LISTENER_KINDS {
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(tables + size_at) {
            let data = e.mem.u32(tables + data_at);
            let item = e.mem.u32(data.wrapping_add(4 * index));
            e.vcall(this + listener, slot, &args![item]);
            index += 1;
        }
    }
}
const LISTENER_KINDS: [(u32, u32, u32); 4] = [
    (0x08, 0x0c, 0x5c),
    (0x2c, 0x30, 0x60),
    (0x20, 0x24, 0x68),
    (0x14, 0x18, 0x64),
];
fn remove_word_swap_last(e: &mut Engine, array: u32, index: u32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size != index {
        let data = e.mem.u32(array);
        let last = e.mem.u32(data.wrapping_add(4 * size));
        e.mem.set_u32(data.wrapping_add(4 * index), last);
    }
}
const WORLD_RECORDS: (u32, u32) = (0x0126_9104, 0x010c_b20c);
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const ACTION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b230;
const CONSTRAINT_LISTENER_FINAL_VTABLE: u32 = 0x010c_b240;
const CONTEXT_VTABLE: u32 = 0x010c_b2b4;
const DELETION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b294;
const DESTROYED_VTABLE: u32 = 0x0102_e388;
const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const ENTITY_LISTENER_FINAL_VTABLE: u32 = 0x010c_b278;
const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
const PHANTOM_LISTENER_FINAL_VTABLE: u32 = 0x010c_b260;
const PROCESS_CONTEXT_VTABLE: u32 = 0x010c_b2a4;
fn free_storage(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element_size: u32) {
    if capacity & 0x8000_0000 == 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const PROCESS_CONTEXT_BASE_VTABLE: u32 = 0x010c_b220;
// Typed from 00cd1e70
pub fn hkp_world_deletion_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), WORLD_DELETION_LISTENER_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this.addr()]);
    }
    this
}

// Typed from 00cd1e90
pub fn hkp_action_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), ACTION_LISTENER_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this.addr()]);
    }
    this
}

// Typed from 00cd1eb0
pub fn hkp_constraint_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), CONSTRAINT_LISTENER_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this.addr()]);
    }
    this
}

// Typed from 00cd1ed0
pub fn hkp_physics_context_register_all_physics_processes(e: &mut Engine) {
    for registration in VIEWER_REGISTRATIONS {
        e.call(registration, &args![]);
    }
}

// Typed from 00cd1fb0
pub fn the_constraint_thunks_skip_constraints_whose_data_answers_eleven(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    let me = this.addr();
    if e.mem.u32(me.wrapping_sub(0x58)) == 0 {
        return;
    }
    let data = e.mem.u32(constraint + 0xc);
    if data == 0 {
        return;
    }
    if e.vcall(data, 0x20, &args![]).u32() != 0xb {
        let owner = e.mem.u32(me.wrapping_sub(0x58));
        typed_call!(FAMILY,0x00cd_1330, crate::havok::sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(e, Ptr::new(owner), constraint, CONSTRAINTS.0, CONSTRAINTS.1, 0u32));
    }
}

// Typed from 00cd1ff0
pub fn the_constraint_thunks_skip_constraints_whose_data_answers_eleven_ov2(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    let me = this.addr();
    if e.mem.u32(me.wrapping_sub(0x58)) == 0 {
        return;
    }
    let data = e.mem.u32(constraint + 0xc);
    if data == 0 {
        return;
    }
    if e.vcall(data, 0x20, &args![]).u32() != 0xb {
        let owner = e.mem.u32(me.wrapping_sub(0x58));
        typed_call!(FAMILY,0x00cd_10a0, crate::havok::sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e, Ptr::new(owner), constraint));
    }
}

// Typed from 00cd2020
pub fn the_action_thunks_pass_the_object_on_through_the_owner(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x5c));
    if owner != 0 {
        typed_call!(FAMILY,0x00cd_1330, crate::havok::sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(e, Ptr::new(owner), object, ACTIONS.0, ACTIONS.1, 0u32));
    }
}

// Typed from 00cd2040
pub fn the_action_thunks_pass_the_object_on_through_the_owner_ov2(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x5c));
    if owner != 0 {
        typed_call!(FAMILY,0x00cd_10a0, crate::havok::sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e, Ptr::new(owner), object));
    }
}

// Typed from 00cd2080
pub fn unhooking_a_world_removes_its_record_and_tells_the_listeners(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let me = this.addr();
    if e.mem.u32(me + 0xc) == 0 || world == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(e, Ptr::new(world), me + 0x5c)
    );
    typed_call!(
        FAMILY,
        0x00c9_17f0,
        crate::havok::hkpworld_a::null_phantom_listener(e, Ptr::new(world), me + 0x60)
    );
    typed_call!(
        FAMILY,
        0x00c9_1700,
        crate::havok::hkpworld_a::null_action_listener(e, Ptr::new(world), me + 0x68)
    );
    typed_call!(
        FAMILY,
        0x00c9_1750,
        crate::havok::hkpworld_a::null_constraint_listener(e, Ptr::new(world), me + 0x64)
    );
    let found = find_word(e, me + 0x6c, world);
    let owner = e.mem.u32(me + 0xc);
    if let Some(index) = found.filter(|_| owner != 0) {
        let offset = index.wrapping_mul(0xf0);
        let record = e.mem.u32(me + 0x78).wrapping_add(offset);
        typed_call!(FAMILY,0x00cd_10a0, crate::havok::sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e, Ptr::new(owner), record));
        let record = e.mem.u32(me + 0x78).wrapping_add(offset);
        e.vcall(record, 0, &args![0u32]);
        let count = e.mem.u32(me + 0x7c).wrapping_sub(1);
        e.mem.set_u32(me + 0x7c, count);
        if count != index {
            let data = e.mem.u32(me + 0x78);
            let source = count.wrapping_mul(0xf0).wrapping_add(data);
            let destination = data.wrapping_add(offset);
            for word in 0..0x3c {
                let value = e.mem.u32(source + 4 * word);
                e.mem.set_u32(destination + 4 * word, value);
            }
        }
    }
    let tables = typed_call!(
        FAMILY,
        0x00c9_29e0,
        crate::havok::hkpworld_e::create_physics_system(e, Ptr::new(world))
    )
    .addr();
    notify_listener_kinds(e, me, tables, 8);
    e.call(RELEASE, &args![tables]);
}

// Typed from 00cd2260
pub fn removing_a_world_tells_the_listeners_and_unhooks_it(e: &mut Engine, this: Ptr, world: u32) {
    let me = this.addr();
    let Some(index) = find_word(e, me + 0x6c, world) else {
        return;
    };
    let deletion_listener = if me == 0 { 0 } else { me + 0x58 };
    typed_call!(
        FAMILY,
        0x00c9_1a70,
        crate::havok::hkpworld_b::remove_world_deletion_listener(
            e,
            Ptr::new(world),
            deletion_listener
        )
    );
    let mut at = 0u32;
    while (at as i32) < e.mem.i32(me + 0x88) {
        let listener = e.mem.u32(e.mem.u32(me + 0x84).wrapping_add(4 * at));
        e.vcall(listener, 8, &args![world]);
        at += 1;
    }
    typed_call!(FAMILY,0x00cd_2080, crate::havok::listener_ops::hkpphysicscontext::unhooking_a_world_removes_its_record_and_tells_the_listeners(e, Ptr::new(me), world));
    remove_word_swap_last(e, me + 0x6c, index);
}

// Typed from 00cd22f0
pub fn hooking_a_world_appends_and_announces_a_record(e: &mut Engine, this: Ptr, world: u32) {
    let me = this.addr();
    if e.mem.u32(me + 0xc) == 0 || world == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c9_1180,
        crate::havok::hkpworld_c::lock_world(e, Ptr::new(world))
    );
    typed_call!(
        FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(e, Ptr::new(world), me + 0x5c)
    );
    typed_call!(
        FAMILY,
        0x00c9_3860,
        crate::havok::hkpworld_b::push_phantom_listener(e, Ptr::new(world), me + 0x60)
    );
    typed_call!(
        FAMILY,
        0x00c9_37a0,
        crate::havok::hkpworld_b::push_action_listener(e, Ptr::new(world), me + 0x68)
    );
    typed_call!(
        FAMILY,
        0x00c9_37e0,
        crate::havok::hkpworld_b::push_constraint_listener(e, Ptr::new(world), me + 0x64)
    );
    let array = me + 0x78;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0xf0u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let next = size.wrapping_mul(0xf0).wrapping_add(e.mem.u32(array));
    if next != 0 {
        typed_call!(FAMILY,0x00c9_0b80, crate::havok::sdk::support_90_constructor_writes_every_default_and_nothing_else::constructor_writes_every_default_and_nothing_else(e, Ptr::new(next)));
    }
    let size = e.mem.u32(array + 4);
    let record = size.wrapping_mul(0xf0).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    typed_call!(
        FAMILY,
        0x00c9_1c50,
        crate::havok::hkpworld_h::apply_cinfo(e, Ptr::new(world), Ptr::new(record))
    );
    let owner = e.mem.u32(me + 0xc);
    if owner != 0 {
        typed_call!(FAMILY,0x00cd_1330, crate::havok::sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(e, Ptr::new(owner), record, WORLD_RECORDS.0, WORLD_RECORDS.1, 0u32));
    }
    let tables = typed_call!(
        FAMILY,
        0x00c9_29e0,
        crate::havok::hkpworld_e::create_physics_system(e, Ptr::new(world))
    )
    .addr();
    notify_listener_kinds(e, me, tables, 4);
    e.call(RELEASE, &args![tables]);
    typed_call!(
        FAMILY,
        0x00c9_1190,
        crate::havok::hkpworld_c::unlock_world(e, Ptr::new(world))
    );
}

// Typed from 00cd2460
pub fn the_deletion_listener_thunk_passes_the_context_on(e: &mut Engine, this: Ptr, world: u32) {
    typed_call!(FAMILY,0x00cd_2260, crate::havok::listener_ops::hkpphysicscontext::removing_a_world_tells_the_listeners_and_unhooks_it(e, Ptr::new(this.addr().wrapping_sub(0x58)), world));
}

// Typed from 00cd2470
pub fn a_listener_is_added_once_growing_the_array_when_it_is_full(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let array = this.addr() + 0x84;
    if find_word(e, array, listener).is_none() {
        push_word(e, array, listener);
    }
}

// Typed from 00cd24d0
pub fn switching_the_process_context_unhooks_and_hooks_every_world(
    e: &mut Engine,
    this: Ptr,
    enabled: u32,
) {
    let me = this.addr();
    let context = me.wrapping_sub(8);
    if e.mem.u32(me + 4) != 0 {
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(me + 0x68) {
            let world = e.mem.u32(e.mem.u32(me + 0x64).wrapping_add(4 * index));
            typed_call!(FAMILY,0x00cd_2080, crate::havok::listener_ops::hkpphysicscontext::unhooking_a_world_removes_its_record_and_tells_the_listeners(e, Ptr::new(context), world));
            index += 1;
        }
    }
    e.mem.set_u32(me + 4, enabled);
    if enabled != 0 {
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(me + 0x68) {
            let world = e.mem.u32(e.mem.u32(me + 0x64).wrapping_add(4 * index));
            typed_call!(FAMILY,0x00cd_22f0, crate::havok::listener_ops::hkpphysicscontext::hooking_a_world_appends_and_announces_a_record(e, Ptr::new(context), world));
            index += 1;
        }
    }
}

// Typed from 00cd2530
pub fn adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let me = this.addr();
    if find_word(e, me + 0x6c, world).is_some() {
        return;
    }
    let deletion_listener = if me == 0 { 0 } else { me + 0x58 };
    typed_call!(
        FAMILY,
        0x00c9_3a60,
        crate::havok::hkpworld_b::push_world_deletion_listener(
            e,
            Ptr::new(world),
            deletion_listener
        )
    );
    push_word(e, me + 0x6c, world);
    let mut at = 0u32;
    while (at as i32) < e.mem.i32(me + 0x88) {
        let listener = e.mem.u32(e.mem.u32(me + 0x84).wrapping_add(4 * at));
        e.vcall(listener, 4, &args![world]);
        at += 1;
    }
    typed_call!(FAMILY,0x00cd_22f0, crate::havok::listener_ops::hkpphysicscontext::hooking_a_world_appends_and_announces_a_record(e, Ptr::new(me), world));
}

// Typed from 00cd2690
pub fn the_destructor_removes_the_worlds_and_frees_owned_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut index = e.mem.i32(me + 0x70).wrapping_sub(1);
    e.mem.set_u32(me, CONTEXT_VTABLE);
    e.mem.set_u32(me + 8, PROCESS_CONTEXT_VTABLE);
    e.mem.set_u32(me + 0x58, DELETION_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x5c, ENTITY_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x60, PHANTOM_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x64, CONSTRAINT_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x68, ACTION_LISTENER_FINAL_VTABLE);
    while index >= 0 {
        let world = e
            .mem
            .u32(e.mem.u32(me + 0x6c).wrapping_add(4 * index as u32));
        typed_call!(FAMILY,0x00cd_2260, crate::havok::listener_ops::hkpphysicscontext::removing_a_world_tells_the_listeners_and_unhooks_it(e, Ptr::new(me), world));
        index = index.wrapping_sub(1);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x8c);
    e.mem.set_u32(me + 0x88, 0);
    let data = e.mem.u32(me + 0x84);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(me + 0x84, 0);
    e.mem.set_u32(me + 0x8c, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(me + 0x7c);
    let mut record = e.mem.u32(me + 0x78);
    for _ in 0..count.max(0) {
        e.vcall(record, 0, &args![0u32]);
        record = record.wrapping_add(0xf0);
    }
    let capacity = e.mem.u32(me + 0x80);
    e.mem.set_u32(me + 0x7c, 0);
    let data = e.mem.u32(me + 0x78);
    free_storage(e, allocator, data, capacity, 0xf0);
    e.mem.set_u32(me + 0x78, 0);
    e.mem.set_u32(me + 0x80, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x74);
    e.mem.set_u32(me + 0x70, 0);
    let data = e.mem.u32(me + 0x6c);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(me + 0x6c, 0);
    e.mem.set_u32(me + 0x74, 0x8000_0000);
    e.mem.set_u32(me + 0x68, ACTION_LISTENER_VTABLE);
    e.mem.set_u32(me + 0x64, CONSTRAINT_LISTENER_VTABLE);
    e.mem.set_u32(me + 0x60, PHANTOM_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + 0x5c, ENTITY_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + 0x58, WORLD_DELETION_LISTENER_VTABLE);
    typed_call!(
        FAMILY,
        0x00cd_27f0,
        crate::havok::listener_ops::hkpphysicscontext::the_process_context_body_frees_both_arrays(
            e,
            Ptr::new(me + 8)
        )
    );
    e.mem.set_u32(me, DESTROYED_VTABLE);
}

// Typed from 00cd27f0
pub fn the_process_context_body_frees_both_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, PROCESS_CONTEXT_BASE_VTABLE);
    for (data_at, size_at, capacity_at) in [(0x2c, 0x30, 0x34), (0x8, 0xc, 0x10)] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(me + capacity_at);
        e.mem.set_u32(me + size_at, 0);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(me + data_at);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(me + data_at, 0);
        e.mem.set_u32(me + capacity_at, 0x8000_0000);
    }
}

// Typed from 00cd1f30
pub fn announce_entity(e: &mut Engine, this: Ptr, object: u32) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x50));
    if owner != 0 {
        typed_call!(FAMILY, 0x00cd_1330, crate::havok::sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(e, Ptr::new(owner), object, ENTITIES.0, ENTITIES.1, object + 0x10));
    }
}

// Typed from 00cd1f60
pub fn withdraw_entity(e: &mut Engine, this: Ptr, object: u32) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x50));
    if owner != 0 {
        typed_call!(FAMILY, 0x00cd_10a0, crate::havok::sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,Ptr::new(owner),object));
    }
}

// Typed from 00cd1f70
pub fn announce_phantom(e: &mut Engine, this: Ptr, object: u32) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x54));
    if owner != 0 {
        typed_call!(FAMILY, 0x00cd_1330, crate::havok::sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(e, Ptr::new(owner), object, PHANTOMS.0, PHANTOMS.1, object + 0x10));
    }
}

// Typed from 00cd1fa0
pub fn withdraw_phantom(e: &mut Engine, this: Ptr, object: u32) {
    let owner = e.mem.u32(this.addr().wrapping_sub(0x54));
    if owner != 0 {
        typed_call!(FAMILY, 0x00cd_10a0, crate::havok::sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,Ptr::new(owner),object));
    }
}
const ENTITIES: (u32, u32) = (0x0126_88c8, 0x010c_41c4);
const PHANTOMS: (u32, u32) = (0x0126_902c, 0x010c_41a4);
