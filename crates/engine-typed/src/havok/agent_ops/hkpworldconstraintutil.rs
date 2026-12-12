use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const RECORD_SIZE: u32 = 0x30;
const SIZE_TABLE: u32 = 0x010c_b7a8;
// Typed from 00d27ac0
pub fn hkp_world_constraint_util_add_constraint(e: &mut Engine, _unused_0: u32, instance: Ptr) {
    let inst = instance.addr();
    e.call(ADD_REFERENCE, &args![inst]);
    // The exe's 0x74-byte frame: scratch bytes at +0xE and +0xF, the 8-byte answer at +0x24,
    // the constraint info at +0x2C and the record at +0x44.
    e.with_stack(0x74, |e, frame| {
        let frame = frame.addr();
        let info = frame + 0x2c;
        let record = frame + 0x44;
        let flag_byte = frame + 0xe;
        let answer_byte = frame + 0xf;
        let runtime_size_slot = frame + 0x24;
        let data = e.mem.u32(inst + 0xc);
        e.vcall(data, 0x3c, &args![info]);
        let atoms = e.mem.u32(inst + 0x10);
        let body_a = e.mem.u32(inst + 0x14);
        let body_b = e.mem.u32(inst + 0x18);
        e.mem.set_u32(record, inst);
        e.mem.set_u32(record + 4, body_a);
        e.mem.set_u32(record + 8, body_b);
        if atoms != 0 {
            e.mem.set_u32(record + 0xc, atoms);
            let size = e.mem.u16(atoms + 0x10);
            e.mem.set_u16(record + 0x10, size);
        } else {
            let from_info = e.mem.u32(info + 0x10);
            e.mem.set_u32(record + 0xc, from_info);
            let size = e.mem.u16(info + 0x14);
            e.mem.set_u16(record + 0x10, size);
        }
        e.mem.set_u8(record + 0x13, e.mem.u8(inst + 0x1c));
        let a_is_fixed = if e.mem.u8(body_a + 0xe8) == 5 {
            true
        } else {
            if e.mem.u8(body_b + 0xe8) != 5 && e.mem.u32(body_a + 0xcc) != e.mem.u32(body_b + 0xcc)
            {
                let world = e.mem.u32(body_a + 8);
                typed_call!(FAMILY,0x00cb_5570, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_merge_islands(e, Ptr::new(world), Ptr::new(body_a), Ptr::new(body_b)));
            }
            e.mem.u8(body_a + 0xe8) == 5
        };
        e.mem.set_u8(record + 0x1a, u8::from(a_is_fixed));
        let master = e.mem.u32(record + 4 + 4 * u32::from(a_is_fixed));
        let island = e.mem.u32(master + 0xcc);
        e.mem.set_u32(inst + 8, island);
        e.mem
            .set_u32(island + 0x1c, e.mem.u32(island + 0x1c).wrapping_add(1));
        let atom_type = e.mem.u16(e.mem.u32(record + 0xc));
        e.mem.set_u8(record + 0x1b, 1);
        e.mem.set_u8(record + 0x12, 0);
        if atom_type == 1 {
            let data = e.mem.u32(inst + 0xc);
            e.mem.set_u8(record + 0x12, 2);
            let reported = e.vcall(data, 0x34, &args![answer_byte]).u32();
            if e.mem.u8(reported) != 0 {
                e.mem.set_u8(record + 0x12, e.mem.u8(record + 0x12) | 4);
            }
            let verdict = e.vcall(inst, 0x18, &args![]).u32();
            e.mem.set_u8(record + 0x1b, u8::from(verdict == 0));
        } else if atom_type == 0x14 {
            e.mem.set_u8(record + 0x12, 2);
        }
        e.mem.set_u8(flag_byte, 0);
        let modifier = e.mem.u32(inst + 0x10);
        if modifier != 0 {
            let added = typed_call!(FAMILY,0x00d2_2120, crate::havok::link_ops::hkpconstraintatom::hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info(e, Ptr::new(modifier), Ptr::new(info), Ptr::new(flag_byte)));
            e.mem.set_u8(record + 0x12, e.mem.u8(record + 0x12) | added.to_le_bytes()[0]);
        }
        if atom_type == 0x16 {
            let flags =
                e.mem.u8(e.mem.u32(inst + 0x18) + 0xd2) | e.mem.u8(e.mem.u32(inst + 0x14) + 0xd2);
            let masked = flags.wrapping_sub(flags & e.mem.u8(flag_byte));
            let extra = u32::from(e.mem.u16(SIZE_TABLE + u32::from(masked & 7) * 2));
            e.mem
                .set_u32(info + 4, e.mem.u32(info + 4).wrapping_add(extra));
        }
        e.mem.set_u16(record + 0x16, 0);
        e.mem.set_u16(record + 0x18, 0);
        e.mem.set_u32(inst + 0x30, record);
        e.mem.set_u16(record + 0x14, 0);
        let island_owner = e.mem.u32(inst + 8);
        typed_call!(FAMILY,0x00cb_74d0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_constraint_owner_add_constraint_info(e, Ptr::new(island_owner), Ptr::new(inst), Ptr::new(info)));

        // Find the place in the master's sorted array.
        let list = master + 0xac;
        let count = u32::from(e.mem.u16(master + 0xb0));
        let mut index = 0u32;
        let mut cursor = e.mem.u32(list);
        if count > 0 {
            loop {
                let priority = e.mem.u8(record + 0x13);
                let other_priority = e.mem.u8(cursor + 0x13);
                if priority < other_priority {
                    break;
                }
                if priority == other_priority {
                    let order = e.mem.u32(e.mem.u32(record) + 0x34);
                    let other_order = e.mem.u32(e.mem.u32(cursor) + 0x34);
                    if order < other_order {
                        break;
                    }
                    if order == other_order {
                        let their_other = e.mem.u32(cursor + 8) ^ e.mem.u32(cursor + 4) ^ master;
                        let my_other = master ^ e.mem.u32(record + 8) ^ e.mem.u32(record + 4);
                        if e.mem.u32(my_other + 0xd4) < e.mem.u32(their_other + 0xd4) {
                            break;
                        }
                    }
                }
                index += 1;
                cursor += RECORD_SIZE;
                if index >= count {
                    break;
                }
            }
        }
        let capacity = e.mem.u16(list + 6) & 0x3fff;
        let first_to_fix = if (u16::from_le_bytes([count.to_le_bytes()[0],count.to_le_bytes()[1]])) < capacity { index } else { 0 };
        typed_call!(FAMILY,0x00d2_7f50, crate::havok::dispatch_ops::hkpworldconstraintutil::insert_one_forwards_with_a_count_of_one(e, Ptr::new(list), index, Ptr::new(record)));
        let mut fix = first_to_fix;
        while fix < u32::from(e.mem.u16(list + 4)) {
            let slot = e.mem.u32(list) + fix * RECORD_SIZE;
            let owner_instance = e.mem.u32(slot);
            e.mem.set_u32(owner_instance + 0x30, slot);
            fix += 1;
        }

        // The runtime data.
        let placed = e.mem.u32(inst + 0x30);
        let placed_instance = e.mem.u32(placed);
        let placed_data = e.mem.u32(placed_instance + 0xc);
        let flags = u32::from(e.mem.u8(inst + 0x1d));
        e.vcall(placed_data, 0x24, &args![flags, runtime_size_slot]);
        let size = e.mem.u32(runtime_size_slot).wrapping_add(0xf) & 0xffff_fff0;
        e.mem.set_u32(runtime_size_slot, size);
        e.mem.set_u16(placed + 0x20, u16::from_le_bytes([size.to_le_bytes()[0],size.to_le_bytes()[1]]));
        if size == 0 {
            e.mem.set_u32(placed + 0x1c, 0);
        } else {
            let block = master + 0xc0;
            let used = e.mem.u32(master + 0xc4);
            let old_block = e.mem.u32(master + 0xc0);
            let new_used = used.wrapping_add(size);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(block + 8) & 0x3fff_ffff;
            if (capacity as i32) < (new_used as i32) {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(block), new_used as i32, 1u32 as i32));
            }
            e.mem.set_u32(block + 4, new_used);
            let mut end_of_runtime = e.mem.u32(block);
            let delta = end_of_runtime.wrapping_sub(old_block);
            if (index as i32) > 0 {
                let mut offset = 0u32;
                let mut remaining = index;
                loop {
                    let slot = e.mem.u32(list).wrapping_add(offset);
                    let runtime = e.mem.u32(slot + 0x1c);
                    if runtime != 0 {
                        let slot_size = u32::from(e.mem.u16(slot + 0x20));
                        let moved = runtime.wrapping_add(delta);
                        e.mem.set_u32(slot + 0x1c, moved);
                        end_of_runtime = moved.wrapping_add(slot_size);
                    }
                    offset = offset.wrapping_add(RECORD_SIZE);
                    remaining -= 1;
                    if remaining == 0 {
                        break;
                    }
                }
            }
            let rounded = u32::from(e.mem.u16(placed + 0x20));
            let tail = e
                .mem
                .u32(block + 4)
                .wrapping_sub(rounded)
                .wrapping_sub(end_of_runtime)
                .wrapping_add(e.mem.u32(block));
            typed_call!(FAMILY,0x00cb_1270, crate::havok::callback_ops::hkstring::hk_string_mem_move(e, Ptr::new(rounded.wrapping_add(end_of_runtime)), Ptr::new(end_of_runtime), tail));
            let shift = delta.wrapping_add(u32::from(e.mem.u16(placed + 0x20)));
            e.mem.set_u32(placed + 0x1c, end_of_runtime);
            let mut next = index.wrapping_add(1);
            if (next as i32) < i32::from(e.mem.u16(list + 4)) {
                loop {
                    let slot = e.mem.u32(list).wrapping_add(next.wrapping_mul(RECORD_SIZE));
                    let runtime = e.mem.u32(slot + 0x1c);
                    let fixed = if runtime != 0 {
                        runtime.wrapping_add(shift)
                    } else {
                        0
                    };
                    e.mem.set_u32(slot + 0x1c, fixed);
                    next = next.wrapping_add(1);
                    if (next as i32) >= i32::from(e.mem.u16(list + 4)) {
                        break;
                    }
                }
            }
        }
        let placed_instance = e.mem.u32(placed);
        let placed_data = e.mem.u32(placed_instance + 0xc);
        let rounded = u32::from(e.mem.u16(placed + 0x20));
        let runtime = e.mem.u32(placed + 0x1c);
        e.vcall(placed_data, 0x2c, &args![inst, runtime, rounded]);

        // Join the other body's slave list.
        let other_index = 2 - u32::from(e.mem.u8(placed + 0x1a));
        let other = e.mem.u32(placed + other_index * 4);
        e.mem.set_u16(placed + 0x22, e.mem.u16(other + 0xb8));
        let slaves = other + 0xb4;
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(slaves + 8) & 0x3fff_ffff;
        if e.mem.u32(slaves + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(slaves), 4u32 as i32));
        }
        let used = e.mem.u32(slaves + 4);
        let data = e.mem.u32(slaves);
        e.mem.set_u32(data.wrapping_add(used.wrapping_mul(4)), inst);
        e.mem.set_u32(slaves + 4, used.wrapping_add(1));
    });
}
