use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
fn adjusted_pointer(e: &Engine, pointer: u32) -> u32 {
    if e.mem.u8(pointer + 0x18) == 1 {
        pointer.wrapping_add(e.mem.i8(pointer + 0x10) as u32)
    } else {
        0
    }
}
fn grow_array(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const ADDED_EVENT_FLOAT: u32 = 0x0104_da48;
const COLLISION_FRAME: u32 = 0x3100;
fn free_block(e: &mut Engine, block: u32, size: u32) {
    let allocator = allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}
fn init_empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dcd550
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_save_contact_points_util_serialize_entry(
    e: &mut Engine,
    entry: Ptr,
    larger_layout: u8,
    context: Ptr,
    size: Ptr,
    kind: Ptr,
    track: Ptr,
    record: Ptr,
) -> u32 {
    let entry = entry.addr();
    e.mem.set_u32(track.addr(), 0);
    let extra = if larger_layout != 0 { 0x10 } else { 0 };
    let payload = match e.mem.u8(entry) {
        0 | 1 => {
            e.mem.set_u32(size.addr(), 0x10);
            return 0;
        }
        2 | 3 | 10 | 11 => entry.wrapping_add(0x10 + extra),
        4 | 5 | 12 | 13 => entry.wrapping_add(0x20 + extra),
        6 | 14 => return 1,
        _ => return 0,
    };
    let agent_at = e
        .mem
        .u32(context.addr())
        .wrapping_add(u32::from(e.mem.u8(entry + 1)) * 0x50)
        .wrapping_add(0x16dc);
    let agent_process = e.mem.u32(agent_at);
    let agent = typed_call!(
        FAMILY,
        0x00dc_d4d0,
        crate::havok::scalar::hkp_save_contact_points_util_get_serialized_agent_type(
            e,
            agent_process
        )
    );
    e.mem.set_u32(kind.addr(), agent);
    match agent.wrapping_sub(1) {
        0..=3 => {
            e.mem.set_u32(kind.addr(), agent);
            e.mem.set_u32(size.addr(), u32::from(e.mem.u8(entry + 3)));
            0
        }
        4 => {
            e.mem.set_u32(kind.addr(), agent);
            e.mem.set_u32(size.addr(), u32::from(e.mem.u8(entry + 3)));
            if e.mem.u8(payload + 0xb) & 0x20 != 0 {
                return 0;
            }
            let found = typed_call!(
                FAMILY,
                0x00d3_2ad0,
                crate::havok::scalar::get_agent_1n_track_ov2(e, entry, payload)
            );
            e.mem.set_u32(track.addr(), found);
            typed_call!(FAMILY,0x00dc_df70, crate::havok::scene_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_serialize_1n_track(e, Ptr::new(found), context, record))
        }
        5..=8 => {
            e.mem.set_u32(size.addr(), u32::from(e.mem.u8(entry + 3)));
            e.mem.set_u32(kind.addr(), agent);
            e.mem.set_u32(track.addr(), payload);
            typed_call!(FAMILY,0x00dc_df70, crate::havok::scene_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_serialize_1n_track(e, Ptr::new(payload), context, record))
        }
        _ => 1,
    }
}

// Typed from 00dcd720
pub fn hkp_save_contact_points_util_serialize_collision_entry(
    e: &mut Engine,
    converter: Ptr,
    entry: Ptr,
    context: Ptr,
    record: Ptr,
) -> u32 {
    let converter = converter.addr();
    let entry = entry.addr();
    let record = record.addr();
    let object = e.mem.u32(entry + 8);
    if e.vcall(object, 0x34, &args![]).u32() != 0 {
        return 1;
    }
    let header = e.mem.u32(e.mem.u32(entry + 8) + 0x3c);
    if e.mem.u16(header + 4) == 0 {
        return 1;
    }
    // The exe's frame (`SUB ESP,0xc`, two pushes): 0x14 bytes, the kind at +0x8, the size at
    // +0xc and at +0x10 the byte 1 that is both the flag argument and the track out word
    // (00dcd757..00dcd77e).
    let (failed, kind, size) = e.with_stack(0x14, |e, frame| {
        let scratch = frame.addr() + 8;
        let (kind_at, size_at, track_at) = (scratch, scratch + 4, scratch + 8);
        e.mem.set_u8(track_at, 1);
        e.mem.set_u32(size_at, u32::MAX);
        e.mem.set_u32(kind_at, 0);
        let failed = typed_call!(FAMILY,0x00dc_d550, crate::havok::saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_serialize_entry(e, Ptr::new(entry), 1u8, context, Ptr::new(size_at), Ptr::new(kind_at), Ptr::new(track_at), Ptr::new(record + 0x114)));
        (failed, e.mem.u8(kind_at), e.mem.u32(size_at))
    });
    if failed != 0 {
        return 1;
    }
    e.mem.set_u8(record + 0x19, kind);
    if size != 0 {
        typed_call!(
            FAMILY,
            0x00cb_1260,
            crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                e,
                Ptr::new(record + 0x74),
                Ptr::new(entry),
                size
            )
        );
    }
    let object = e.mem.u32(entry + 8);
    let count = e.mem.i32(object + 0x24);
    grow_array(e, record + 0x68, count, 1);
    e.mem.set_u32(record + 0x6c, count as u32);
    if e.mem.i32(record + 0x6c) > 0 {
        let mut index: u32 = 0;
        loop {
            let source = e.mem.u32(object + 0x20);
            let byte = e.mem.u8(source.wrapping_add(index));
            let destination = e.mem.u32(record + 0x68);
            e.mem.set_u8(destination.wrapping_add(index), byte);
            index = index.wrapping_add(1);
            if index as i32 >= e.mem.i32(record + 0x6c) {
                break;
            }
        }
    }
    let header = e.mem.u32(object + 0x3c);
    let contact_bytes =
        (u32::from(e.mem.u8(header + 0xa)) * u32::from(e.mem.u16(header + 4))) as i32;
    grow_array(e, record + 0x50, contact_bytes, 1);
    e.mem.set_u32(record + 0x54, contact_bytes as u32);
    let contact_bytes = u32::from(e.mem.u8(header + 0xa)) * u32::from(e.mem.u16(header + 4));
    let source = header
        .wrapping_add(u32::from(e.mem.u16(header + 6)) << 5)
        .wrapping_add(0x30);
    let destination = e.mem.u32(record + 0x50);
    typed_call!(
        FAMILY,
        0x00cb_1260,
        crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
            e,
            Ptr::new(destination),
            Ptr::new(source),
            contact_bytes
        )
    );
    let points = i32::from(e.mem.u16(header + 4));
    grow_array(e, record + 0x5c, points, 0x20);
    e.mem.set_u32(record + 0x60, points as u32);
    let destination = e.mem.u32(record + 0x5c);
    let bytes = u32::from(e.mem.u16(header + 4)) << 5;
    typed_call!(
        FAMILY,
        0x00cb_1260,
        crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
            e,
            Ptr::new(destination),
            Ptr::new(header + 0x30),
            bytes
        )
    );
    let header = e.mem.u32(object + 0x3c);
    for word in 0..12 {
        let value = e.mem.u32(header + 4 * word);
        e.mem.set_u32(record + 0x20 + 4 * word, value);
    }
    let first = adjusted_pointer(e, e.mem.u32(entry + 0x10));
    let second = adjusted_pointer(e, e.mem.u32(entry + 0x14));
    let convert = e.mem.u8(converter);
    e.mem.set_u8(record + 0x18, convert);
    if convert != 0 {
        let function = e.mem.u32(converter + 4);
        let mapped = e.call(function, &args![first]).u32();
        e.mem.set_u32(record + 0x10, mapped);
        let function = e.mem.u32(converter + 4);
        let mapped = e.call(function, &args![second]).u32();
        e.mem.set_u32(record + 0x14, mapped);
        return 0;
    }
    e.mem.set_u32(record + 8, first);
    e.mem.set_u32(record + 0xc, second);
    e.call(ADD_REFERENCE, &args![first]);
    let second = e.mem.u32(record + 0xc);
    e.call(ADD_REFERENCE, &args![second]);
    0
}

// Typed from 00dce180
pub fn hkp_save_contact_points_util_deserialize_collision_entry(
    e: &mut Engine,
    options: Ptr,
    saved: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    context: Ptr,
    agent: Ptr,
) -> u32 {
    let options = options.addr();
    let saved = saved.addr();
    let body_a = body_a.addr();
    let body_b = body_b.addr();
    let context = context.addr();
    let agent = agent.addr();
    let island_b = e.mem.u32(body_b + 0xcc);
    let mut island = e.mem.u32(body_a + 0xcc);
    let object = e.mem.u32(agent + 8);
    if island != island_b {
        if e.mem.u8(body_a + 0xe8) == 5 {
            island = island_b;
        } else if e.mem.u8(body_b + 0xe8) != 5 {
            island = typed_call!(FAMILY,0x00cc_0e20, crate::havok::dispatch_ops::hkpworldagentutil::hkp_world_agent_util_get_island_from_agent_entry(e, agent, Ptr::new(island), Ptr::new(island_b))).addr();
        }
    }
    let saved_kind = e.mem.i8(saved + 0x19) as u32;
    let failed = typed_call!(FAMILY,0x00dc_d6a0, crate::havok::group_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_destroy_old_entry(e, saved_kind, Ptr::new(context), object, island, Ptr::new(agent)));
    if failed != 0 {
        return 1;
    }
    let first_body = e.mem.u32(agent + 0x10);
    if body_a != adjusted_pointer(e, first_body) {
        let second_body = e.mem.u32(agent + 0x14);
        e.mem.set_u32(agent + 0x10, second_body);
        e.mem.set_u32(agent + 0x14, first_body);
        let low = e.mem.u16(agent + 4);
        let high = e.mem.u16(agent + 6);
        e.mem.set_u16(agent + 4, high);
        e.mem.set_u16(agent + 6, low);
        let first = e.mem.u32(object + 0x58);
        let second = e.mem.u32(object + 0x5c);
        e.mem.set_u32(object + 0x58, second);
        e.mem.set_u32(object + 0x5c, first);
        if e.mem.u32(object + 0x74) != 0 {
            let owner = e.mem.u32(object + 0x74);
            let first = e.mem.u32(owner + 4);
            let second = e.mem.u32(owner + 8);
            e.mem.set_u32(owner + 4, second);
            e.mem.set_u32(owner + 8, first);
            let owner = e.mem.u32(object + 0x74);
            let flipped = u8::from(e.mem.u8(owner + 0x1a) == 0);
            e.mem.set_u8(owner + 0x1a, flipped);
        }
    }
    let saved_kind = e.mem.i8(saved + 0x19) as u32;
    let failed = typed_call!(FAMILY,0x00dc_de10, crate::havok::scene_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_deserialize_entry(e, Ptr::new(saved), saved_kind, Ptr::new(saved + 0x114), Ptr::new(context), Ptr::new(agent)));
    if failed != 0 {
        return 1;
    }
    let size = e.mem.i32(saved + 0x6c);
    grow_array(e, object + 0x20, size, 1);
    e.mem.set_u32(object + 0x24, size as u32);
    if size > 0 {
        let mut index: u32 = 0;
        loop {
            let byte = e.mem.u8(e.mem.u32(saved + 0x68).wrapping_add(index));
            let destination = e.mem.u32(object + 0x20);
            e.mem.set_u8(destination.wrapping_add(index), byte);
            index += 1;
            if index as i32 >= e.mem.i32(object + 0x24) {
                break;
            }
        }
    }
    let atoms = e.mem.u32(object + 0x3c);
    if e.mem.u16(atoms + 4) == 0 {
        let first_body = e.mem.u32(agent + 0x10);
        let body = adjusted_pointer(e, first_body);
        let world = e.mem.u32(body + 8);
        let counter = e.mem.u32(world + 0x94).wrapping_sub(1);
        e.mem.set_u32(world + 0x94, counter);
        e.mem.set_u8(world + 0x9c, 1);
        typed_call!(FAMILY,0x00cb_3ca0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_add_constraint_immediately(e, Ptr::new(world), Ptr::new(object + 0x44), 1u32));
        let counter = e.mem.u32(world + 0x94).wrapping_add(1);
        e.mem.set_u32(world + 0x94, counter);
        e.mem.set_u8(world + 0x9c, 0);
    }
    let atoms = e.mem.u32(object + 0x3c);
    let count = u32::from(e.mem.u16(atoms + 4));
    let mut size_bytes = (count >> 1) * 0x70 + (count & 1) * 0x30 + 0x80;
    let mut elements = count + 2;
    let mut temps = count + 3;
    if count >= 2 {
        size_bytes += 0x20;
        elements += 1;
        temps += 1;
    }
    if e.mem.u32(object + 0x74) != 0 {
        let owner = e.mem.u32(object + 0x74);
        let island_at = e.mem.u32(owner + u32::from(e.mem.u8(owner + 0x1a)) * 4 + 4);
        let counters = e.mem.u32(island_at + 0xcc);
        let value = e.mem.u32(counters + 0xc).wrapping_sub(size_bytes);
        e.mem.set_u32(counters + 0xc, value);
        let value = e.mem.u32(counters + 0x10).wrapping_sub(elements);
        e.mem.set_u32(counters + 0x10, value);
        let value = e.mem.u32(counters + 0x14).wrapping_sub(temps);
        e.mem.set_u32(counters + 0x14, value);
        let owner = e.mem.u32(object + 0x74);
        let value = e.mem.u16(owner + 0x16).wrapping_sub(u16::from_le_bytes([
            elements.to_le_bytes()[0],
            elements.to_le_bytes()[1],
        ]));
        e.mem.set_u16(owner + 0x16, value);
        let value = e.mem.u16(owner + 0x18).wrapping_sub(u16::from_le_bytes([
            temps.to_le_bytes()[0],
            temps.to_le_bytes()[1],
        ]));
        e.mem.set_u16(owner + 0x18, value);
        let value = e.mem.u16(owner + 0x14).wrapping_sub(u16::from_le_bytes([
            size_bytes.to_le_bytes()[0],
            size_bytes.to_le_bytes()[1],
        ]));
        e.mem.set_u16(owner + 0x14, value);
    }
    let atoms = e.mem.u32(object + 0x3c);
    let rounded = typed_call!(
        FAMILY,
        0x00d9_2440,
        crate::havok::dispatch_ops::hkpconstraintatomutil::atom_size_round_up(
            e,
            u32::from(e.mem.u16(atoms + 2)) as i32
        )
    ) as u32;
    free_block(e, atoms, rounded);
    let atom_count = u32::from(e.mem.u16(saved + 0x24));
    let new_atoms = typed_call!(FAMILY,0x00d9_2510, crate::havok::service_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_allocate_atom(e, atom_count, u32::from(e.mem.u8(saved + 0x28)), u32::from(e.mem.u8(saved + 0x29)), u32::from(e.mem.u16(saved + 0x2c)))).addr();
    e.mem.set_u32(object + 0x3c, new_atoms);
    e.mem.set_u16(
        new_atoms + 4,
        u16::from_le_bytes([atom_count.to_le_bytes()[0], atom_count.to_le_bytes()[1]]),
    );
    let atoms = e.mem.u32(object + 0x3c);
    for word in 0..8 {
        let value = e.mem.u32(saved + 0x30 + 4 * word);
        e.mem.set_u32(atoms + 0x10 + 4 * word, value);
    }
    let atoms = e.mem.u32(object + 0x3c);
    let owner = e.mem.u32(object + 0x74);
    e.mem.set_u32(owner + 0xc, atoms);
    let atoms = e.mem.u32(object + 0x3c);
    let owner = e.mem.u32(object + 0x74);
    let word = e.mem.u16(atoms + 2);
    e.mem.set_u16(owner + 0x10, word);
    let atoms = e.mem.u32(object + 0x3c);
    let count = u32::from(e.mem.u16(atoms + 4));
    let size_bytes = (count >> 1) * 0x70 + (count & 1) * 0x30 + 0x80;
    let mut info = [size_bytes + 0x20, size_bytes, count + 2, count + 3];
    if count >= 2 {
        info[2] += 1;
        info[3] += 1;
        info[1] = size_bytes + 0x20;
    }
    let owner = e.mem.u32(object + 0x74);
    let island_at = e.mem.u32(owner + u32::from(e.mem.u8(owner + 0x1a)) * 4 + 4);
    let counters = e.mem.u32(island_at + 0xcc);
    // The stack frame of the exe: the ids array at +0x1C, the constraint info at +0x28
    // (00dce44e), an event at +0x3C and the words the exe stores there (some far away from
    // the event, at +0x30A0 to +0x30C4). The frame starts on a 16-byte boundary
    // (`AND ESP,0xfffffff0`, `0x30f4` bytes through `_chkstk`, three pushes).
    e.with_stack(COLLISION_FRAME + 0x10, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        let info_at = frame + 0x28;
        for (index, value) in info.iter().enumerate() {
            e.mem.set_u32(info_at + 4 * u32::try_from(index).expect("index fits in a game word"), *value);
        }
        typed_call!(FAMILY,0x00cb_74d0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_constraint_owner_add_constraint_info(e, Ptr::new(counters), Ptr::new(object + 0x44), Ptr::new(info_at)));
        let atoms = e.mem.u32(object + 0x3c);
        let contact_bytes = u32::from(e.mem.u8(atoms + 0xa)).wrapping_mul(atom_count);
        let destination = atoms
            .wrapping_add(u32::from(e.mem.u16(atoms + 6)) << 5)
            .wrapping_add(0x30);
        let source = e.mem.u32(saved + 0x50);
        typed_call!(FAMILY,0x00cb_1260, crate::havok::callback_ops::hkstring::hk_string_mem_cpy(e, Ptr::new(destination), Ptr::new(source), contact_bytes));
        let source = e.mem.u32(saved + 0x5c);
        let atoms = e.mem.u32(object + 0x3c);
        typed_call!(FAMILY,0x00cb_1260, crate::havok::callback_ops::hkstring::hk_string_mem_cpy(e, Ptr::new(atoms + 0x30), Ptr::new(source), atom_count << 5));
        if e.mem.u8(options + 1) != 0 {
            let atoms = e.mem.u32(object + 0x3c);
            let stride = u32::from(e.mem.u8(atoms + 0xa));
            let mut cursor = atoms
                .wrapping_add(u32::from(e.mem.u16(atoms + 6)) << 5)
                .wrapping_add(0x30);
            if e.mem.u16(atoms + 4) != 0 {
                let mut index: i32 = 0;
                loop {
                    e.mem.set_u32(cursor + 8, 0);
                    let total = i32::from(e.mem.u16(e.mem.u32(object + 0x3c) + 4));
                    index += 1;
                    cursor = cursor.wrapping_add(stride);
                    if index >= total {
                        break;
                    }
                }
            }
        }
        let ids = frame + 0x1c;
        init_empty_array(e, ids);
        e.vcall(object, 0x30, &args![ids]);
        let event = frame + 0x3c;
        let mut count = e.mem.i32(ids + 4);
        if e.mem.u8(options + 8) != 0 && count > 0 {
            let mut index: u32 = 0;
            loop {
                let id = u32::from(
                    e.mem
                        .u16(e.mem.u32(ids).wrapping_add(index.wrapping_mul(2))),
                );
                let quiet = crate::havok::quiet_bits(e.global::<u32>(ADDED_EVENT_FLOAT));
                e.mem.set_u32(frame + 0x30a0, quiet);
                e.mem.set_u32(frame + 0x30c0, 0);
                e.mem.set_u32(frame + 0x74, 0);
                e.mem.set_u32(frame + 0x30c4, 0);
                e.mem.set_u32(frame + 0x38, 0);
                e.mem.set_u32(frame + 0x10, 0);
                if e.mem.u8(options + 0xa) != 0 {
                    e.mem.set_u32(frame + 0x38, body_a + 0x10);
                    e.mem.set_u32(frame + 0x10, body_b + 0x10);
                }
                let point = e.vcall(object, 0x28, &args![id]).u32();
                let properties = e.vcall(object, 0x2c, &args![id]).u32();
                e.mem.set_u32(frame + 0x58, 0);
                let first = e.mem.u32(frame + 0x38);
                e.mem.set_u32(event, first);
                let second = e.mem.u32(frame + 0x10);
                e.mem.set_u32(event + 4, second);
                e.mem.set_u32(event + 0x10, properties);
                e.mem.set_u32(event + 8, 1);
                e.mem.set_u32(event + 0x14, 0);
                e.mem.set_u32(event + 0x18, point);
                e.mem.set_u32(event + 0x24, object);
                e.mem.set_u32(event + 0x28, context);
                e.mem.set_u32(event + 0x2c, frame + 0x70);
                e.mem.set_u32(event + 0x20, 0);
                e.mem.set_u16(event + 0x30, u16::from_le_bytes([id.to_le_bytes()[0],id.to_le_bytes()[1]]));
                if e.mem.u32(object + 8) == 0 {
                    let word = e.mem.u16(object + 0x12);
                    e.mem.set_u16(event + 0x32, word);
                } else {
                    e.mem.set_u16(event + 0x32, 0);
                }
                let world = e.mem.u32(body_a + 8);
                typed_call!(FAMILY,0x00d0_1850, crate::havok::callbacks::fire_contact_point_added(e, Ptr::new(world), event));
                if e.mem.u16(body_a + 0x204) != 0 {
                    typed_call!(FAMILY,0x00d0_0110, crate::havok::scene_ops::hkpentitycallbackutil::contact_point_added_internal(e, Ptr::new(body_a), event));
                }
                if e.mem.u16(body_b + 0x204) != 0 {
                    typed_call!(FAMILY,0x00d0_0110, crate::havok::scene_ops::hkpentitycallbackutil::contact_point_added_internal(e, Ptr::new(body_b), event));
                }
                index += 1;
                count = e.mem.i32(ids + 4);
                if index as i32 >= count {
                    break;
                }
            }
        }
        if e.mem.u8(options + 9) != 0 {
            let total = count;
            if total > 0 {
                let mut index: u32 = 0;
                loop {
                    let id = u32::from(
                        e.mem
                            .u16(e.mem.u32(ids).wrapping_add(index.wrapping_mul(2))),
                    );
                    let point = e.vcall(object, 0x28, &args![id]).u32();
                    if e.mem.u8(point + 0xf) & 1 == 0 {
                        let point = e.vcall(object, 0x28, &args![id]).u32();
                        let properties = e.vcall(object, 0x2c, &args![id]).u32();
                        e.mem.set_u32(frame + 0x50, properties);
                        e.mem.set_u32(frame + 0x54, point);
                        e.mem.set_u32(frame + 0x64, point.wrapping_add(0x14));
                        let world = e.mem.u32(body_a + 8);
                        e.mem.set_u32(event, 2);
                        e.mem.set_u32(event + 0xc, object);
                        e.mem.set_u32(event + 4, body_a);
                        e.mem.set_u32(event + 8, body_b);
                        e.mem.set_u32(event + 0x10, 4);
                        e.mem.set_u8(event + 0x1c, 0);
                        e.mem.set_u8(event + 0x1d, 0);
                        e.mem.set_u8(event + 0x1e, 0);
                        e.mem.set_u32(event + 0x20, 0);
                        e.mem.set_u32(event + 0x24, 0);
                        e.mem.set_u32(event + 0x2c, 0);
                        e.mem.set_u32(event + 0x30, 0);
                        typed_call!(FAMILY,0x00d0_0ca0, crate::havok::callbacks::fire_contact_point_callback(e, Ptr::new(world), event));
                        e.mem.set_u32(event, 0);
                        if e.mem.u16(body_a + 0x204) != 0 {
                            typed_call!(FAMILY,0x00cf_ff00, crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(e, Ptr::new(body_a), event));
                        }
                        e.mem.set_u32(event, 1);
                        if e.mem.u16(body_b + 0x204) != 0 {
                            typed_call!(FAMILY,0x00cf_ff00, crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(e, Ptr::new(body_b), event));
                        }
                    }
                    index += 1;
                    if index as i32 >= total {
                        break;
                    }
                }
            }
        }
        typed_call!(FAMILY,0x00cf_dbe0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_invalidate_tim_in_agent(e, Ptr::new(agent), Ptr::new(context)));
        let allocator_object = allocator(e);
        let capacity = e.mem.u32(ids + 8);
        e.mem.set_u32(ids + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(ids);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(2);
            e.vcall(allocator_object, 0x10, &args![data, bytes]);
        }
    });
    0
}

// Typed from 00dcea10
pub fn hkp_save_contact_points_util_load_contact_points_internal(
    e: &mut Engine,
    converter: Ptr,
    group: Ptr,
    world: Ptr,
    selector: Ptr,
) {
    let converter = converter.addr();
    let group = group.addr();
    let world = world.addr();
    let selector = selector.addr();
    let counter = e.mem.u32(world + 0x94).wrapping_add(1);
    e.mem.set_u32(world + 0x94, counter);
    let mut index = e.mem.i32(group + 0x48).wrapping_sub(1);
    if index >= 0 {
        loop {
            let list = e.mem.u32(group + 0x44);
            let entry = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
            let (body_a, body_b) = if e.mem.u8(entry + 0x18) != 0 {
                let function = e.mem.u32(converter + 4);
                let first = e.mem.u32(entry + 0x10);
                let body_a = e.call(function, &args![first]).u32();
                let function = e.mem.u32(converter + 4);
                let second = e.mem.u32(entry + 0x14);
                let body_b = e.call(function, &args![second]).u32();
                (body_a, body_b)
            } else {
                (e.mem.u32(entry + 8), e.mem.u32(entry + 0xc))
            };
            if body_a != 0 && body_b != 0 {
                let mut accepted = e.vcall(selector, 4, &args![body_a]).u32() != 0;
                if !accepted {
                    accepted = e.vcall(selector, 4, &args![body_b]).u32() != 0;
                }
                if accepted {
                    let agent = typed_call!(
                        FAMILY,
                        0x00cf_dd70,
                        crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_find_agent(
                            e,
                            Ptr::new(body_a + 0x10),
                            Ptr::new(body_b + 0x10)
                        )
                    )
                    .addr();
                    if agent != 0 {
                        if e.mem.u32(entry + 0x12c) != 0x103 {
                            let context = e.mem.u32(world + 0x78);
                            typed_call!(FAMILY,0x00e0_62a0, crate::havok::scene_ops::hkpsavecontactpointsendianutil::hkp_save_contact_points_endian_util_swap_endian_type_in_collision_entry(e, Ptr::new(context), Ptr::new(entry)));
                        }
                        let context = e.mem.u32(world + 0x78);
                        let failed = typed_call!(FAMILY,0x00dc_e180, crate::havok::saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_deserialize_collision_entry(e, Ptr::new(converter), Ptr::new(entry), Ptr::new(body_a), Ptr::new(body_b), Ptr::new(context), Ptr::new(agent)));
                        if e.mem.u8(converter) != 0 && failed != 0 {
                            let list = e.mem.u32(group + 0x44);
                            let doomed =
                                e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                            e.call(REMOVE_REFERENCE, &args![doomed]);
                            let remaining = e.mem.i32(group + 0x48).wrapping_sub(1);
                            e.mem.set_u32(group + 0x48, remaining as u32);
                            let last = e.mem.i32(group + 0x48);
                            if last != index {
                                let list = e.mem.u32(group + 0x44);
                                let moved =
                                    e.mem.u32(list.wrapping_add((last as u32).wrapping_mul(4)));
                                e.mem.set_u32(
                                    list.wrapping_add((index as u32).wrapping_mul(4)),
                                    moved,
                                );
                            }
                        }
                    }
                }
            }
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
        }
    }
    let counter = e.mem.u32(world + 0x94).wrapping_sub(1);
    e.mem.set_u32(world + 0x94, counter);
    if counter == 0 && e.mem.u8(world + 0x9c) == 0 {
        if e.mem.u32(world + 0x8c) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1120,
                crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
            );
        }
        if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1140,
                crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
            );
        }
    }
}
