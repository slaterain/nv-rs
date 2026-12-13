use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn drop_matching_items(e: &mut Engine, entries: u32, items: u32, element_size: u32) {
    let entries_before = e.mem.i32(entries + 4);
    let items_before = e.mem.i32(items + 4);
    if entries_before == 0 {
        return;
    }
    e.with_stack(0x20, |e, frame| {
        let scratch = frame.addr();
        let found = frame.addr() + 0x10;
        e.mem.set_u32(scratch, 0);
        e.mem.set_u32(scratch + 4, 0);
        e.mem.set_u32(scratch + 8, EMPTY_CAPACITY);
        start_scratch_array(e, scratch, items_before, element_size as i32);
        let mut out = 0u32;
        for index in 0..items_before.max(0) as u32 {
            let item = e
                .mem
                .u32(items)
                .wrapping_add(index.wrapping_mul(element_size));
            let entry_count = e.mem.i32(entries + 4);
            let mut matched = None;
            let mut entry = e.mem.u32(entries);
            let mut position = 0;
            while position < entry_count {
                let at = typed_call!(
                    FAMILY,
                    0x00d9_e2b0,
                    crate::havok::scalar::equal_triplet(e, Ptr::new(entry), found, item)
                );
                if e.mem.u8(at) != 0 {
                    matched = Some(position);
                    break;
                }
                position += 1;
                entry = entry.wrapping_add(12);
            }
            match matched {
                Some(position) => {
                    let last = entry_count - 1;
                    e.mem.set_i32(entries + 4, last);
                    if last != position {
                        let data = e.mem.u32(entries);
                        copy_words(
                            e,
                            data.wrapping_add((last as u32).wrapping_mul(12)),
                            data.wrapping_add((position as u32).wrapping_mul(12)),
                            3,
                        );
                    }
                }
                None => {
                    let to = e.mem.u32(scratch).wrapping_add(out);
                    copy_words(e, item, to, element_size / 4);
                    out = out.wrapping_add(element_size);
                }
            }
        }
        let allocator = allocator_of_router(e);
        let new_size = items_before
            .wrapping_sub(entries_before)
            .wrapping_add(e.mem.i32(entries + 4));
        reserve(e, allocator, scratch, new_size, element_size);
        e.mem.set_i32(scratch + 4, new_size);
        swap_and_free_scratch(e, items, scratch, element_size);
    });
}
const EMPTY_CAPACITY: u32 = 0x8000_0000;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn reserve(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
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
fn start_scratch_array(e: &mut Engine, scratch: u32, count: i32, element_size: i32) {
    let allocator = allocator_of_router(e);
    let (data, granted) = if count == 0 {
        (0, 0)
    } else {
        e.with_stack(4, |e, cell| {
            e.mem.set_i32(cell.addr(), count.wrapping_mul(element_size));
            let data = e.vcall(allocator, 0xc, &args![cell]).u32();
            (data, e.mem.i32(cell.addr()) / element_size)
        })
    };
    let capacity = if granted == 0 {
        EMPTY_CAPACITY
    } else {
        granted as u32
    };
    e.mem.set_u32(scratch, data);
    e.mem.set_i32(scratch + 4, granted);
    e.mem.set_u32(scratch + 8, capacity);
}
fn swap_and_free_scratch(e: &mut Engine, array: u32, scratch: u32, element_size: u32) {
    typed_call!(
        FAMILY,
        0x00d9_ec10,
        crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
            e,
            Ptr::new(array),
            Ptr::new(scratch)
        )
    );
    let allocator = allocator_of_router(e);
    let capacity = e.mem.u32(scratch + 8);
    e.mem.set_u32(scratch + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(scratch);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn entry_key(e: &Engine, object: u32) -> (u32, u32) {
    let high = e.mem.u32(e.mem.u32(object + 0x58) + 0xd4);
    let low = e.mem.u32(e.mem.u32(object + 0x5c) + 0xd4);
    (high, low)
}
const LABEL_TT_END_OF_STEP_CBS: u32 = 0x010d_40ec;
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
// Typed from 00d9e2e0
pub fn calls_back_for_the_flagged_entries(e: &mut Engine, object: Ptr, callback: Ptr, third: u32) {
    let object = object.addr();
    let callback = callback.addr();
    let first_word = {
        let view = e.vcall(object, 0x40, &args![]).u32();
        e.mem.u32(view + 0x14)
    };
    let second_word = {
        let view = e.vcall(object, 0x40, &args![]).u32();
        e.mem.u32(view + 0x18)
    };
    let block = e.mem.u32(object + 0x3c);
    let count = u32::from(e.mem.u16(block + 4));
    let stride = u32::from(e.mem.u8(block + 0xa));
    let mut second_entry = block + 0x30 + (u32::from(e.mem.u16(block + 6)) << 5);
    let mut first_entry = block + 0x30;
    let view = e.vcall(object, 0x40, &args![]).u32();
    let flagged = e.mem.u8(e.mem.u32(view + 0x30) + 0x12) & 8 != 0;
    for index in (0..count).rev() {
        if e.mem.u8(second_entry + 0xf) & 1 != 0 || flagged {
            e.with_stack(0x34, |e, record| {
                let record = record.addr();
                e.mem.set_u32(record, third);
                e.mem.set_u32(record + 4, first_word);
                e.mem.set_u32(record + 8, second_word);
                e.mem.set_u32(record + 0xc, object);
                e.mem.set_u32(record + 0x10, 3);
                e.mem.set_u32(record + 0x14, first_entry);
                e.mem.set_u32(record + 0x18, second_entry);
                e.mem.set_u8(record + 0x1c, u8::from(flagged));
                e.mem.set_u8(record + 0x1d, u8::from(index == count - 1));
                e.mem.set_u8(record + 0x1e, u8::from(index == 0));
                e.mem.set_u32(record + 0x28, second_entry + 0x14);
                e.vcall(callback, 0, &args![record]);
            });
        }
        second_entry = second_entry.wrapping_add(stride);
        first_entry = first_entry.wrapping_add(0x20);
    }
}

// Typed from 00d9e4a0
pub fn drops_the_matching_16_byte_entries(e: &mut Engine, entries: Ptr, items: Ptr) {
    drop_matching_items(e, entries.addr(), items.addr(), 16);
}

// Typed from 00d9e680
pub fn drops_the_matching_12_byte_entries(e: &mut Engine, entries: Ptr, items: Ptr) {
    drop_matching_items(e, entries.addr(), items.addr(), 12);
}

// Typed from 00d9e8b0
pub fn merges_by_key(e: &mut Engine, first: Ptr, second: Ptr) {
    let first = first.addr();
    let second = second.addr();
    let mut from_first = e.mem.u32(first);
    let first_end = from_first.wrapping_add(e.mem.u32(first + 4).wrapping_shl(4));
    if from_first == first_end {
        return;
    }
    let total = e.mem.i32(second + 4).wrapping_add(e.mem.i32(first + 4));
    e.with_stack(0x10, |e, scratch| {
        let scratch = scratch.addr();
        e.mem.set_u32(scratch, 0);
        e.mem.set_u32(scratch + 4, 0);
        e.mem.set_u32(scratch + 8, EMPTY_CAPACITY);
        start_scratch_array(e, scratch, total, 12);
        let mut from_second = e.mem.u32(second);
        let second_end = from_second.wrapping_add((e.mem.i32(second + 4) as u32).wrapping_mul(12));
        let mut to = e.mem.u32(scratch);
        while from_first < first_end && from_second < second_end {
            let key_first = entry_key(e, e.mem.u32(from_first));
            let key_second = entry_key(e, e.mem.u32(from_second));
            if key_first < key_second {
                copy_words(e, from_first, to, 3);
                from_first = from_first.wrapping_add(0x10);
            } else {
                copy_words(e, from_second, to, 3);
                from_second = from_second.wrapping_add(12);
            }
            to = to.wrapping_add(12);
        }
        while from_first < first_end {
            copy_words(e, from_first, to, 3);
            from_first = from_first.wrapping_add(0x10);
            to = to.wrapping_add(12);
        }
        while from_second < second_end {
            copy_words(e, from_second, to, 3);
            from_second = from_second.wrapping_add(12);
            to = to.wrapping_add(12);
        }
        typed_call!(
            FAMILY,
            0x00d9_ec10,
            crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                e,
                Ptr::new(second),
                Ptr::new(scratch)
            )
        );
        e.mem.set_u32(first + 4, 0);
        let allocator = allocator_of_router(e);
        let capacity = e.mem.u32(scratch + 8);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(scratch);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
            );
        }
    });
}

// Typed from 00d9ea80
pub fn hkp_end_of_step_callback_util_post_simulation_callback(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) {
    profile_record(e, LABEL_TT_END_OF_STEP_CBS);
    let me = this.addr();
    let sixteen = me + 0x18;
    let twelve = me + 0xc;
    let removals = me + 0x24;
    typed_call!(
        FAMILY,
        0x00d9_e4a0,
        crate::havok::group_ops::hkpendofstepcallbackutil::drops_the_matching_16_byte_entries(
            e,
            Ptr::new(removals),
            Ptr::new(sixteen)
        )
    );
    typed_call!(
        FAMILY,
        0x00d9_e680,
        crate::havok::group_ops::hkpendofstepcallbackutil::drops_the_matching_12_byte_entries(
            e,
            Ptr::new(removals),
            Ptr::new(twelve)
        )
    );
    if e.mem.u8(me + 8) != 0 {
        let count = e.mem.i32(me + 0x1c);
        if count > 1 {
            let data = e.mem.u32(sixteen);
            typed_call!(FAMILY,0x00d9_ec40, crate::havok::dispatch_ops::support_97_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word::the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(e, data, 0u32 as i32, count.wrapping_sub(1), 0u32));
        }
        typed_call!(
            FAMILY,
            0x00d9_e8b0,
            crate::havok::group_ops::hkpendofstepcallbackutil::merges_by_key(
                e,
                Ptr::new(sixteen),
                Ptr::new(twelve)
            )
        );
    } else {
        let count = e.mem.i32(me + 0x1c);
        let allocator = allocator_of_router(e);
        let before = e.mem.i32(me + 0x10);
        reserve(e, allocator, twelve, before.wrapping_add(count), 12);
        e.mem
            .set_i32(me + 0x10, e.mem.i32(me + 0x10).wrapping_add(count));
        let mut to = e
            .mem
            .u32(twelve)
            .wrapping_add((before as u32).wrapping_mul(12));
        for index in 0..count.max(0) as u32 {
            let from = e.mem.u32(sixteen).wrapping_add(index.wrapping_mul(0x10));
            copy_words(e, from, to, 3);
            to = to.wrapping_add(12);
        }
        e.mem.set_u32(me + 0x1c, 0);
    }
    let count = e.mem.i32(me + 0x10);
    for index in 0..count.max(0) as u32 {
        let entry = e.mem.u32(twelve).wrapping_add(index.wrapping_mul(12));
        let object = e.mem.u32(entry);
        let view = e.vcall(object, 0x40, &args![]).u32();
        let owner = typed_call!(
            FAMILY,
            0x00cf_3dd0,
            crate::havok::scalar::get_entity_value(e, Ptr::new(view))
        );
        if e.mem.u8(owner + 0x26) & 0xc != 0 {
            let callback = e.mem.u32(entry + 4);
            let third = e.mem.u32(entry + 8);
            typed_call!(FAMILY,0x00d9_e2e0, crate::havok::group_ops::hkpendofstepcallbackutil::calls_back_for_the_flagged_entries(e, Ptr::new(object), Ptr::new(callback), third));
        }
    }
    e.mem.set_u32(me + 4, 0);
    profile_record(e, PROFILE_END);
}
