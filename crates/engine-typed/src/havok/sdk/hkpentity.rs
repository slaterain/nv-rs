use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_ISLAND: u32 = 0xcc;
const DEACTIVATION_COUNTER_LIMIT: u32 = 0x0104_da48;
const ENTITY_WORLD: u32 = 0x08;
const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;
const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;
const ADD_CLASS_CONTENTS: u32 = 0x00cf_6580;
const ENTITY_CLASS_RECORD: u32 = 0x0126_88c8;
const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
const ENTITY_SLAVES_DATA: u32 = 0xb4;
const ENTITY_SLAVES_SIZE: u32 = 0xb8;
const NAME_ACTIVATION_LISTENERS: u32 = 0x010c_6f18;
const NAME_COLLISION_LISTENERS: u32 = 0x010c_6f3c;
const NAME_CONSTRAINTS_SLAVE: u32 = 0x010c_6f4c;
const NAME_ENTITY_LISTENERS: u32 = 0x010c_6f2c;
const NAME_SAVED_MOTION: u32 = 0x010c_6f0c;
const WORLD_OBJECT_CLASS_RECORD: u32 = 0x0126_8808;
fn report_array(e: &mut Engine, collector: u32, name: u32, data: u32, used: u32, allocated: u32) {
    e.vcall(
        collector,
        0x14,
        &args![STATISTICS_ARRAY_KIND, name, data, used, allocated],
    );
}
const STATISTICS_ARRAY_KIND: u32 = 3;
fn small_array_add(e: &mut Engine, array: u32, value: u32) {
    let size = u32::from(e.mem.u16(array + 4));
    if size != 0 {
        let data = e.mem.u32(array);
        for index in 0..size {
            if e.mem.u32(data + index * 4) == 0 {
                e.mem.set_u32(data + index * 4, value);
                return;
            }
        }
    }
    if e.mem.u16(array + 4) == e.mem.u16(array + 6) & 0x3fff {
        e.call(SMALL_ARRAY_GROW, &args![array, 4u32]);
    }
    let size = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    let size = e.mem.u16(array + 4);
    e.mem.set_u16(array + 4, size.wrapping_add(1));
}
const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;
fn extended_listeners(e: &mut Engine, entity: u32) -> u32 {
    if e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS) == 0 {
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x10u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u16(block + 4, 0);
            e.mem.set_u16(block + 6, 0x8000);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u16(block + 0xc, 0);
            e.mem.set_u16(block + 0xe, 0x8000);
        }
        e.mem.set_u32(entity + ENTITY_EXTENDED_LISTENERS, block);
    }
    e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS)
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const ENTITY_DEFAULT_FRICTION: u32 = 0x0102_31a8;
const ENTITY_DEFAULT_RESTITUTION: u32 = 0x0101_6248;
const ENTITY_VTABLE: u32 = 0x010c_6f7c;
const MAX_SIZE_MOTION_VTABLE: u32 = 0x010c_6c64;
// Typed from 00c9bff0
pub fn hkp_entity_is_active(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let island = e.mem.u32(this.addr() + ENTITY_ISLAND);
    let state = if island == 0 {
        0
    } else {
        (e.mem.u8(island + 0x26) >> 2) & 3
    };
    e.mem.set_u8(result.addr(), state);
    result
}

// Typed from 00c9c240
pub fn hkp_entity_deactivate(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let island = e.mem.u32(me + ENTITY_ISLAND);
    if island == 0 || (e.mem.u8(island + 0x26) >> 2) & 3 == 0 {
        return;
    }
    if e.mem.u8(island + 0x25) & 0xf != 0 {
        let world = e.mem.u32(me + ENTITY_WORLD);
        let saved = e.mem.u32(world + 0xb4);
        e.mem.set_u32(world + 0xb4, 0);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let flags = e.mem.u8(island + 0x25);
        e.mem.set_u8(island + 0x25, flags & 0xf3);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let flags = e.mem.u8(island + 0x25);
        e.mem.set_u8(island + 0x25, (flags & 0xfd) | 1);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let world = e.mem.u32(me + ENTITY_WORLD);
        e.call(SPLIT_SIMULATION_ISLAND, &args![world, island]);
        let world = e.mem.u32(me + ENTITY_WORLD);
        e.mem.set_u32(world + 0xb4, saved);
    }
    let island = e.mem.u32(me + ENTITY_ISLAND);
    if e.mem.i32(island + 0x4c) > 0 {
        let limit = x87_quiet(e.mem.f32(DEACTIVATION_COUNTER_LIMIT));
        let mut slot = e.mem.u32(island + 0x48);
        let mut index = 0;
        loop {
            let entity = e.mem.u32(slot);
            e.mem.set_f32(entity + 0x1dc, limit);
            index += 1;
            e.mem.set_f32(entity + 0x1ec, limit);
            slot += 4;
            if index >= e.mem.i32(island + 0x4c) {
                break;
            }
        }
    }
    let world = e.mem.u32(me + ENTITY_WORLD);
    e.call(MARK_ISLAND_INACTIVE, &args![world, island]);
}

// Typed from 00c9c400
pub fn hkp_entity_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    let me = this.addr();
    let used = e.mem.u32(me + ENTITY_SLAVES_SIZE) << 2;
    let allocated = (e.mem.u32(me + 0xbc) & 0x3fff_ffff) << 2;
    let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
    report_array(e, collector, NAME_CONSTRAINTS_SLAVE, data, used, allocated);
    e.call(
        ADD_CLASS_CONTENTS,
        &args![me, ENTITY_CLASS_RECORD, collector],
    );
    let capacity = u32::from(e.mem.u16(me + 0x206));
    if capacity & 0x8000 == 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(me + 0x200);
        let used = u32::from(e.mem.u16(me + 0x204)) << 2;
        report_array(
            e,
            collector,
            NAME_COLLISION_LISTENERS,
            data,
            used,
            (capacity & 0x3fff) << 2,
        );
    }
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        let capacity = u32::from(e.mem.u16(block + 0xe));
        if capacity & 0x8000 == 0 || e.mem.u8(collector + 0x10) != 0 {
            let data = e.mem.u32(block + 8);
            let used = u32::from(e.mem.u16(block + 0xc)) << 2;
            report_array(
                e,
                collector,
                NAME_ENTITY_LISTENERS,
                data,
                used,
                (capacity & 0x3fff) << 2,
            );
        }
        let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
        let capacity = u32::from(e.mem.u16(block + 6));
        if capacity & 0x8000 == 0 || e.mem.u8(collector + 0x10) != 0 {
            let data = e.mem.u32(block);
            let used = u32::from(e.mem.u16(block + 4)) << 2;
            report_array(
                e,
                collector,
                NAME_ACTIVATION_LISTENERS,
                data,
                used,
                (capacity & 0x3fff) << 2,
            );
        }
    }
    let saved_motion = e.mem.u32(me + 0x1f8);
    e.vcall(
        collector,
        0xc,
        &args![NAME_SAVED_MOTION, saved_motion, 0u32],
    );
    typed_call!(
        FAMILY,
        0x00cd_2b00,
        crate::havok::sdk::hkpworldobject::hkp_world_object_calc_content_statistics(
            e,
            Ptr::new(me),
            Ptr::new(collector),
            WORLD_OBJECT_CLASS_RECORD
        )
    );
}

// Typed from 00c9c540
pub fn listener_arrays_reuse_null_entries_and_grow_when_full(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    small_array_add(e, this.addr() + 0x200, listener);
}

// Typed from 00c9c5b0
pub fn listener_add_makes_the_block_and_reuses_null_entries(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    let array = block + 8;
    let size = u32::from(e.mem.u16(block + 0xc));
    if size > 0 {
        let data = e.mem.u32(array);
        let mut index = 0u32;
        loop {
            if e.mem.u32(data + index * 4) == 0 {
                e.mem.set_u32(data + index * 4, listener);
                return;
            }
            index += 1;
            if index >= u32::from(e.mem.u16(array + 4)) {
                break;
            }
        }
    }
    let capacity = e.mem.u16(array + 6) & 0x3fff;
    if u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]) == capacity {
        e.call(SMALL_ARRAY_GROW, &args![array, 4u32]);
    }
    let count = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    e.mem.set_u32(data + count * 4, listener);
    e.mem.set_u16(
        array + 4,
        (u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]])).wrapping_add(1),
    );
}

// Typed from 00c9c670
pub fn listener_remove_writes_before_the_data_when_absent(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    let array = block + 8;
    let count = u32::from(e.mem.u16(block + 0xc));
    let data = e.mem.u32(array);
    for index in 0..count {
        if e.mem.u32(data + index * 4) == listener {
            e.mem.set_u32(data + index * 4, 0);
            return;
        }
    }
    e.mem.set_u32(data.wrapping_sub(4), 0);
}

// Typed from 00c9cce0
pub fn hkp_entity_construct(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00cd_2ce0,
        crate::havok::sdk::hkpworldobject::hkp_world_object_construct(
            e,
            Ptr::new(me),
            Ptr::new(info),
            1u32
        )
    );
    e.mem.set_u32(me, ENTITY_VTABLE);
    let restitution = x87_quiet(e.mem.f32(ENTITY_DEFAULT_RESTITUTION));
    e.mem.set_f32(me + 0x90, restitution);
    let friction = x87_quiet(e.mem.f32(ENTITY_DEFAULT_FRICTION));
    e.mem.set_f32(me + 0x94, friction);
    e.mem.set_u32(me + 0xac, 0);
    e.mem.set_u16(me + 0xb0, 0);
    e.mem.set_u16(me + 0xb2, 0x8000);
    e.mem.set_u32(me + 0xb4, 0);
    e.mem.set_u32(me + 0xb8, 0);
    e.mem.set_u32(me + 0xbc, 0x8000_0000);
    e.mem.set_u32(me + 0xc8, 0x8000_0000);
    e.mem.set_u32(me + 0xc0, 0);
    e.mem.set_u32(me + 0xc4, 0);
    e.mem.set_u32(me + 0xd8, 0);
    e.mem.set_u8(me + 0xde, 3);
    e.mem.set_u8(me + 0xdf, 1);
    e.mem.set_u16(me + 0xdc, 0);
    e.mem.set_u32(me + 0x1f8, 0);
    e.mem.set_u32(me + 0xe0, MAX_SIZE_MOTION_VTABLE);
    e.mem.set_u32(me + 0x200, 0);
    e.mem.set_u16(me + 0x204, 0);
    e.mem.set_u16(me + 0x206, 0x8000);
    e.mem.set_u32(me + 0x208, 0);
    e.mem.set_u16(me + 0x20c, 0);
    e.mem.set_u16(me + 0x20e, 0x8000);
    e.mem.set_u32(me + 0x210, 0);
    e.mem.set_f32(me + 0x9c, 1.0);
    e.mem.set_u32(me + 0xcc, 0);
    e.mem.set_u32(me + ENTITY_EXTENDED_LISTENERS, 0);
    e.mem.set_u32(me + 0x98, 0);
    e.mem.set_u32(me + 0xa4, 0);
    e.mem.set_u8(me + 0xd1, 0);
    e.mem.set_u32(me + 0xa0, 0);
    e.mem.set_u16(me + 0xa8, 0xffff);
    e.mem.set_u32(me + 0xd4, 0xffff_ffff);
    this
}
