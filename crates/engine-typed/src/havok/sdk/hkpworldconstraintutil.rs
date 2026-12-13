use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ATOM_ADD_MODIFIER_DATA: u32 = 0x00d2_2090;
const FIRST_MODIFIER_TYPE: u16 = 0x17;
const SIZE_TABLE: u32 = 0x010c_b7a8;
const MEM_MOVE: u32 = 0x00cb_1270;
const RECORD_SIZE: u32 = 0x30;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d275a0
pub fn hkp_world_constraint_util_update_father_of_moved_atom(
    e: &mut Engine,
    instance: Ptr,
    old: u32,
    new: u32,
    size: u16,
) {
    let inst = instance.addr();
    let first = e.mem.u32(inst + 0x10);
    let record = e.mem.u32(inst + 0x30);
    if first == 0 {
        if record != 0 {
            e.mem.set_u32(record + 0xc, new);
            e.mem.set_u16(record + 0x10, size);
        }
    } else if first == old {
        e.mem.set_u32(inst + 0x10, new);
        if record != 0 {
            e.mem.set_u32(record + 0xc, new);
            e.mem.set_u16(record + 0x10, size);
        }
    } else {
        let mut previous = first;
        let mut current = e.mem.u32(first + 0x14);
        while current != old {
            previous = current;
            current = e.mem.u32(current + 0x14);
        }
        e.mem.set_u32(previous + 0x14, new);
        e.mem.set_u16(previous + 0x12, size);
    }
}

// Typed from 00d27610
pub fn record_search_xors_the_body_words_with_the_body(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
) -> u32 {
    let bodies = [body_a, body_b];
    for (side, &body) in bodies.iter().enumerate() {
        let other = bodies[1 - side];
        let count = u32::from(e.mem.u16(body + 0xb0));
        let array = e.mem.u32(body + 0xac);
        for index in 0..count {
            let record = array.wrapping_add(index * 0x30);
            let first = e.mem.u32(record + 4);
            let second = e.mem.u32(record + 8);
            if second ^ first ^ body == other {
                return e.mem.u32(record);
            }
        }
    }
    0
}

// Typed from 00d27690
pub fn hkp_world_constraint_util_remove_and_delete_modifier(
    e: &mut Engine,
    instance: Ptr,
    owner: Ptr,
    modifier_type: u32,
) {
    let inst = instance.addr();
    let owner_addr = owner.addr();
    e.vcall(owner_addr, 0x18, &args![]);
    let first = e.mem.u32(inst + 0x10);
    if first == 0 {
        return;
    }
    let record = e.mem.u32(inst + 0x30);
    let removed = if u32::from(e.mem.u16(first)) == modifier_type {
        let next = e.mem.u32(first + 0x14);
        if record != 0 {
            e.mem.set_u32(record + 0xc, next);
            let size = e.mem.u16(first + 0x12);
            e.mem.set_u16(record + 0x10, size);
        }
        // `SBB` / `NOT` / `AND`: zero when the next atom's type is below 0x17.
        let kept = if e.mem.u16(next) < FIRST_MODIFIER_TYPE {
            0
        } else {
            next
        };
        e.mem.set_u32(inst + 0x10, kept);
        first
    } else {
        let mut previous = first;
        let mut current = e.mem.u32(first + 0x14);
        if e.mem.u16(current) < FIRST_MODIFIER_TYPE {
            return;
        }
        loop {
            if u32::from(e.mem.u16(current)) == modifier_type {
                let after = e.mem.u32(current + 0x14);
                e.mem.set_u32(previous + 0x14, after);
                let size = e.mem.u16(current + 0x12);
                e.mem.set_u16(previous + 0x12, size);
                break current;
            }
            previous = current;
            current = e.mem.u32(current + 0x14);
            if e.mem.u16(current) < FIRST_MODIFIER_TYPE {
                return;
            }
        }
    };
    if record != 0 {
        e.with_stack(0x14, |e, buffer| {
            // The 16-byte info (zeroed) and, after it, the flag byte (zero), as in the exe.
            let info = buffer.addr();
            let flag = info + 0x10;
            e.call(ATOM_ADD_MODIFIER_DATA, &args![removed, info, flag]);
            let body_b = e.mem.u32(inst + 0x18);
            let body_a = e.mem.u32(inst + 0x14);
            let bodies = e.mem.u8(body_b + 0xd2) | e.mem.u8(body_a + 0xd2);
            let combined = e.mem.u8(flag) & bodies;
            e.mem.set_u8(flag, combined);
            let amount = e.mem.u16(SIZE_TABLE + u32::from(combined & 7) * 2);
            let counter = e.mem.u32(owner_addr + 0xc);
            e.mem
                .set_u32(owner_addr + 0xc, counter.wrapping_add(u32::from(amount)));
            let own = e.mem.u32(inst + 0x30);
            let total = e.mem.u16(own + 0x14);
            e.mem.set_u16(own + 0x14, total.wrapping_add(amount));
            let first_word = e.mem.u32(record);
            typed_call!(FAMILY,0x00cb_7480, crate::havok::sdk::hkpworldoperationutil::owner_info_is_taken_off_the_owner_and_the_record(e, owner, Ptr::new(first_word), Ptr::new(info)));
        });
    }
    let size = u32::from(e.mem.u16(removed + 0x10));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![removed, size]);
}

// Typed from 00d277c0
pub fn hkp_world_constraint_util_find_modifier(
    e: &mut Engine,
    instance: Ptr,
    modifier_type: u32,
) -> u32 {
    let mut atom = e.mem.u32(instance.addr() + 0x10);
    if atom == 0 {
        return 0;
    }
    if u32::from(e.mem.u16(atom)) == modifier_type {
        return atom;
    }
    loop {
        atom = e.mem.u32(atom + 0x14);
        if e.mem.u16(atom) < FIRST_MODIFIER_TYPE {
            return 0;
        }
        if u32::from(e.mem.u16(atom)) == modifier_type {
            return atom;
        }
    }
}

// Typed from 00d27820
pub fn hkp_world_constraint_util_remove_constraint(e: &mut Engine, instance: Ptr) {
    let inst = instance.addr();
    let owner = e.mem.u32(inst + 8);
    let flags = e.mem.u8(owner + 0x25);
    e.mem.set_u8(owner + 0x25, (flags & 0xfd) | 1);
    let record = e.mem.u32(inst + 0x30);
    let size_a = u32::from(e.mem.u16(record + 0x14));
    let size_c = u32::from(e.mem.u16(record + 0x18));
    let size_b = u32::from(e.mem.u16(record + 0x16));
    if e.mem.u32(inst + 0x30) != 0 {
        let owner_now = e.mem.u32(inst + 8);
        for (offset, amount) in [(0xc, size_a), (0x10, size_b), (0x14, size_c)] {
            let value = e.mem.u32(owner_now + offset);
            e.mem
                .set_u32(owner_now + offset, value.wrapping_sub(amount));
        }
        let record_now = e.mem.u32(inst + 0x30);
        for (offset, amount) in [(0x16, size_b), (0x18, size_c), (0x14, size_a)] {
            let value = e.mem.u16(record_now + offset);
            e.mem.set_u16(
                record_now + offset,
                value.wrapping_sub(u16::from_le_bytes([
                    amount.to_le_bytes()[0],
                    amount.to_le_bytes()[1],
                ])),
            );
        }
    }
    let count = e.mem.u32(owner + 0x1c);
    e.mem.set_u32(owner + 0x1c, count.wrapping_sub(1));
    e.mem.set_u32(inst + 8, 0);
    let slot = e.mem.u16(record + 0x22);
    let which = u32::from(e.mem.u8(record + 0x1a));
    let slave_body = e.mem.u32(record + (2 - which) * 4);
    let slave_data = e.mem.u32(slave_body + 0xb4);
    let slave_size = e.mem.u32(slave_body + 0xb8);
    let last = e.mem.u32(
        slave_data
            .wrapping_add(slave_size.wrapping_mul(4))
            .wrapping_sub(4),
    );
    e.mem.set_u32(slave_data + u32::from(slot) * 4, last);
    e.mem.set_u32(
        slave_body + 0xb8,
        e.mem.u32(slave_body + 0xb8).wrapping_sub(1),
    );
    let last_record = e.mem.u32(last + 0x30);
    e.mem.set_u16(last_record + 0x22, slot);
    let which = u32::from(e.mem.u8(record + 0x1a));
    let master = e.mem.u32(record + which * 4 + 4);
    let runtime = e.mem.u32(record + 0x1c);
    let mut shift = 0u32;
    if runtime != 0 {
        let size = u32::from(e.mem.u16(record + 0x20));
        shift = 0u32.wrapping_sub(size);
        let source = size.wrapping_add(runtime);
        let bytes = e
            .mem
            .u32(master + 0xc4)
            .wrapping_sub(source)
            .wrapping_add(e.mem.u32(master + 0xc0));
        e.call(MEM_MOVE, &args![runtime, source, bytes]);
        let used = e.mem.u32(master + 0xc4);
        e.mem.set_u32(
            master + 0xc4,
            used.wrapping_sub(u32::from(e.mem.u16(record + 0x20))),
        );
        e.mem.set_u32(record + 0x1c, 0);
    }
    e.mem.set_u32(inst + 0x30, 0);
    let count = u32::from(e.mem.u16(master + 0xb0));
    let array = e.mem.u32(master + 0xac);
    let end = count
        .wrapping_mul(RECORD_SIZE)
        .wrapping_sub(RECORD_SIZE)
        .wrapping_add(array);
    let mut cursor = record;
    if cursor < end {
        loop {
            let next = e.mem.bytes(cursor + RECORD_SIZE, RECORD_SIZE);
            e.mem.write(cursor, &next);
            let moved = e.mem.u32(cursor);
            e.mem.set_u32(moved + 0x30, cursor);
            let runtime = e.mem.u32(cursor + 0x1c);
            let fixed = if runtime == 0 {
                0
            } else {
                runtime.wrapping_add(shift)
            };
            e.mem.set_u32(cursor + 0x1c, fixed);
            cursor += RECORD_SIZE;
            if cursor >= end {
                break;
            }
        }
    }
    let count = e.mem.u16(master + 0xb0);
    e.mem.set_u16(master + 0xb0, count.wrapping_add(0xffff));
    e.call(REMOVE_REFERENCE, &args![inst]);
}
