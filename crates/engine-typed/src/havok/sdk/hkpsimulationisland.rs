use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn release_frame_array(e: &mut Engine, header: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(header + 8);
    e.mem.set_u32(header + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(header);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn stop_reached(e: &Engine, context: u32) -> bool {
    let first = e.mem.u32(context);
    let second = e.mem.u32(first);
    e.mem.u32(second) == e.mem.u32(context + 4).wrapping_neg()
}
// Typed from 00d070c0
pub fn hkp_simulation_island_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
) {
    let owner = e.mem.u32(constraint.addr() + 0x14);
    let world = e.mem.u32(owner + 8);
    typed_call!(FAMILY,0x00cb_3c80, crate::havok::sdk::hkpworldoperationutil::hkp_world_operation_util_add_constraint_to_critical_locked_island(e, Ptr::new(world), constraint));
}

// Typed from 00d074c0
pub fn pairs_entity_indexes_with_ids_in_the_first_pass(
    e: &mut Engine,
    this: u32,
    context: u32,
) -> bool {
    let entity_count = e.mem.i32(this + 0x4c);
    // Pass 1.
    let mut i = 0i32;
    if entity_count > 0 {
        loop {
            let entities = e.mem.u32(this + 0x48);
            let entity = e.mem.u32(entities.wrapping_add(4 * i as u32));
            let list = entity.wrapping_add(0x60);
            let mut j = 0i32;
            if e.mem.i32(list + 4) > j {
                loop {
                    let records = e.mem.u32(list);
                    let record = e.mem.u32(records.wrapping_add(8 * j as u32 + 4));
                    let object = record.wrapping_add(e.mem.i8(record + 0x10) as u32);
                    if e.mem.u8(object + 0xe8) != 5 {
                        let id = u32::from(e.mem.u16(object + 0xa8));
                        e.call(0x00d2_8030, &args![context, i as u32, id]);
                        if stop_reached(e, context) {
                            return true;
                        }
                    }
                    j += 1;
                    if j >= e.mem.i32(list + 4) {
                        break;
                    }
                }
            }
            i += 1;
            if i >= e.mem.i32(this + 0x4c) {
                break;
            }
        }
    }
    // Pass 2.
    let mut index = 0i32;
    if e.mem.i32(this + 0x4c) > 0 {
        loop {
            let entities = e.mem.u32(this + 0x48);
            let entity = e.mem.u32(entities.wrapping_add(4 * index as u32));
            if e.mem.u16(entity + 0xb0) != 0 {
                let mut n = 0i32;
                let mut offset = 0u32;
                loop {
                    let table = e.mem.u32(entity + 0xac);
                    let first = e.mem.u32(table.wrapping_add(offset + 4));
                    if e.mem.u8(first + 0xe8) != 5 {
                        let second = e.mem.u32(table.wrapping_add(offset + 8));
                        if e.mem.u8(second + 0xe8) != 5 {
                            let first_id = u32::from(e.mem.u16(first + 0xa8));
                            let second_id = u32::from(e.mem.u16(second + 0xa8));
                            e.call(0x00d2_8030, &args![context, first_id, second_id]);
                            if stop_reached(e, context) {
                                return true;
                            }
                        }
                    }
                    n += 1;
                    offset = offset.wrapping_add(0x30);
                    if n >= i32::from(e.mem.u16(entity + 0xb0)) {
                        break;
                    }
                }
            }
            index += 1;
            if index >= e.mem.i32(this + 0x4c) {
                break;
            }
        }
    }
    // Pass 3, with the exe's local array: header (data, size, capacity word) and 10 words of storage.
    e.with_stack(0x34, |e, frame| {
        let header = frame.addr();
        e.mem.set_u32(header, header + 0xc);
        e.mem.set_u32(header + 4, 0);
        e.mem.set_u32(header + 8, 0x8000_000a);
        let mut slot_index = 0i32;
        if e.mem.i32(this + 0x3c) > 0 {
            loop {
                let slots = e.mem.u32(this + 0x38);
                let slot = slots.wrapping_add(4 * slot_index as u32);
                if e.mem.u32(slot) != 0 {
                    e.mem.set_u32(header + 4, 0);
                    let object = e.mem.u32(slot);
                    e.vcall(object, 0x10, &args![header]);
                    let mut size = e.mem.i32(header + 4);
                    let mut data = e.mem.u32(header);
                    let mut scan = 0i32;
                    let mut first = -1i32;
                    loop {
                        if scan >= size {
                            break;
                        }
                        let candidate = e.mem.u32(data.wrapping_add(4 * scan as u32));
                        if e.mem.u8(candidate + 0xe8) != 5 {
                            first = scan;
                        }
                        scan += 1;
                        if first == -1 {
                            continue;
                        }
                        if scan >= size {
                            break;
                        }
                        loop {
                            let current = e.mem.u32(data.wrapping_add(4 * scan as u32));
                            if e.mem.u8(current + 0xe8) != 5 {
                                let current_id = u32::from(e.mem.u16(current + 0xa8));
                                let first_object = e.mem.u32(data.wrapping_add(4 * first as u32));
                                let first_id = u32::from(e.mem.u16(first_object + 0xa8));
                                e.call(0x00d2_8030, &args![context, first_id, current_id]);
                                if stop_reached(e, context) {
                                    release_frame_array(e, header);
                                    return true;
                                }
                                size = e.mem.i32(header + 4);
                                data = e.mem.u32(header);
                            }
                            scan += 1;
                            if scan >= size {
                                break;
                            }
                        }
                        break;
                    }
                }
                slot_index += 1;
                if slot_index >= e.mem.i32(this + 0x3c) {
                    break;
                }
            }
        }
        release_frame_array(e, header);
        stop_reached(e, context)
    })
}
