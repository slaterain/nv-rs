use engine_core::prelude::*;
fn walk_pairs(e: &mut Engine, this: Ptr, body_a: Ptr, slot: u32, words: [u32; 3]) {
    profile_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(body_a.addr());
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(body_a.addr() + 8);
    let mut remaining = e.mem.i32(this.addr() + 0x10).wrapping_sub(1);
    let mut pair = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0x20 + CHILD_SHAPE_BUFFER, |e, frame| {
        let record = frame.addr();
        let buffer = frame.addr() + 0x20;
        e.mem.set_u32(record + 8, entry_word);
        e.mem.set_u32(record + 12, body_a.addr());
        while remaining >= 0 {
            let key = e.mem.u32(pair);
            let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
            e.mem.set_u32(record, child);
            e.mem.set_u32(record + 4, key);
            let agent = e.mem.u32(pair + 4);
            e.vcall(agent, slot, &args![record, words[0], words[1], words[2]]);
            pair = pair.wrapping_add(8);
            remaining -= 1;
        }
    });
    profile_record(e, PROFILE_END);
}
const CHILD_SHAPE_BUFFER: u32 = 0x200;
const LABEL_SHAPE_COLLECTION: u32 = 0x010c_f300;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
const CLOSEST_POINTS_TABLE: u32 = 0x9a8;
fn walk_static(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
    table_offset: u32,
    stop_when_flagged: bool,
) {
    profile_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(first.addr());
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(first.addr() + 8);
    let second_object = e.mem.u32(second.addr());
    let selector = e.mem.u32(second_object + 0xc);
    e.with_stack(0x20 + 0x10 + CHILD_SHAPE_BUFFER, |e, frame| {
        let answer = frame.addr();
        let record = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        e.mem.set_u32(record + 8, entry_word);
        e.mem.set_u32(record + 12, first.addr());
        let mut key = e.vcall(collection, 8, &args![]).u32();
        while key != NO_KEY {
            let filter = e.mem.u32(third.addr() + 0xc) + 0xc;
            let returned = e
                .vcall(
                    filter,
                    4,
                    &args![answer, third, second, first, collection, key],
                )
                .u32();
            if e.mem.u8(returned) != 0 {
                let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
                e.mem.set_u32(record, child);
                e.mem.set_u32(record + 4, key);
                let table = e.mem.u32(third.addr());
                let type_word = e.mem.u32(child.wrapping_add(0xc));
                let index_address = type_word
                    .wrapping_add(0xd)
                    .wrapping_shl(5)
                    .wrapping_add(table)
                    .wrapping_add(selector);
                let index = u32::from(e.mem.u8(index_address));
                let function = e
                    .mem
                    .u32(table + table_offset + index.wrapping_mul(DISPATCH_ENTRY));
                e.call(function, &args![record, second, third, fourth]);
                if stop_when_flagged && e.mem.u8(fourth + 4) != 0 {
                    break;
                }
            }
            key = e.vcall(collection, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, PROFILE_END);
}
const DISPATCH_ENTRY: u32 = 0x14;
const NO_KEY: u32 = 0xffff_ffff;
const DISPATCH_TABLE: u32 = 0x9ac;
const PENETRATIONS_TABLE: u32 = 0x9a4;
// Typed from 00d437a0
pub fn hkp_shape_collection_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: u32,
    input: u32,
    output: u32,
) {
    walk_pairs(e, this, body_a, 0x18, [body_b, input, output]);
}

// Typed from 00d43880
pub fn hkp_shape_collection_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: u32,
    input: u32,
    output: u32,
) {
    walk_pairs(e, this, body_a, 0x10, [body_b, input, output]);
}

// Typed from 00d43960
pub fn the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) {
    walk_static(e, first, second, third, fourth, CLOSEST_POINTS_TABLE, false);
}

// Typed from 00d43aa0
pub fn hkp_shape_collection_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    profile_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(entry.addr());
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(entry.addr() + 8);
    let mut remaining = e.mem.i32(this.addr() + 0x10).wrapping_sub(1);
    let mut pair = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0x20 + CHILD_SHAPE_BUFFER, |e, frame| {
        let record = frame.addr();
        let buffer = frame.addr() + 0x20;
        while remaining >= 0 {
            let key = e.mem.u32(pair);
            let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
            e.mem.set_u32(record, child);
            e.mem.set_u32(record + 4, key);
            e.mem.set_u32(record + 8, entry_word);
            e.mem.set_u32(record + 12, entry.addr());
            let agent = e.mem.u32(pair + 4);
            e.vcall(agent, 0x14, &args![record, a, b, c, d]);
            pair = pair.wrapping_add(8);
            remaining -= 1;
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d43b90
pub fn the_filtered_keys_are_dispatched_through_the_table(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
    fifth: u32,
) {
    profile_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(first.addr());
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(first.addr() + 8);
    let second_object = e.mem.u32(second.addr());
    let selector = e.mem.u32(second_object + 0xc);
    e.with_stack(0x20 + 0x10 + CHILD_SHAPE_BUFFER, |e, frame| {
        let answer = frame.addr();
        let record = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        let mut key = e.vcall(collection, 8, &args![]).u32();
        while key != u32::MAX {
            let filter_owner = e.mem.u32(third.addr() + 0xc);
            let filter = filter_owner + 0xc;
            let returned = e
                .vcall(
                    filter,
                    4,
                    &args![answer, third, second, first, collection, key],
                )
                .u32();
            if e.mem.u8(returned) != 0 {
                let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
                e.mem.set_u32(record, child);
                e.mem.set_u32(record + 4, key);
                e.mem.set_u32(record + 8, entry_word);
                e.mem.set_u32(record + 12, first.addr());
                let table = e.mem.u32(third.addr());
                let type_word = e.mem.u32(child.wrapping_add(0xc));
                let index_address = type_word
                    .wrapping_add(0xd)
                    .wrapping_shl(5)
                    .wrapping_add(table)
                    .wrapping_add(selector);
                let index = u32::from(e.mem.u8(index_address));
                let function = e
                    .mem
                    .u32(table + DISPATCH_TABLE + index.wrapping_mul(DISPATCH_ENTRY));
                e.call(function, &args![record, second, third, fourth, fifth]);
            }
            key = e.vcall(collection, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d43cd0
pub fn hkp_shape_collection_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: u32,
    input: u32,
    output: u32,
) {
    profile_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(body_a.addr());
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(body_a.addr() + 8);
    let mut remaining = e.mem.i32(this.addr() + 0x10).wrapping_sub(1);
    let mut pair = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0x20 + CHILD_SHAPE_BUFFER, |e, frame| {
        let record = frame.addr();
        let buffer = frame.addr() + 0x20;
        e.mem.set_u32(record + 8, entry_word);
        e.mem.set_u32(record + 12, body_a.addr());
        while remaining >= 0 {
            let key = e.mem.u32(pair);
            let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
            e.mem.set_u32(record + 4, key);
            e.mem.set_u32(record, child);
            let agent = e.mem.u32(pair + 4);
            e.vcall(agent, 0xc, &args![record, body_b, input, output]);
            if e.mem.u8(output + 4) != 0 {
                break;
            }
            pair = pair.wrapping_add(8);
            remaining -= 1;
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d43dc0
pub fn the_static_penetrations_walk_stops_when_the_flag_is_set(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) {
    walk_static(e, first, second, third, fourth, PENETRATIONS_TABLE, true);
}
