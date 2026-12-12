use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn sub_dispatcher(e: &Engine, this: u32, pair: u32) -> u32 {
    let first = e.mem.u32(pair);
    let second = e.mem.u32(pair + 4);
    let first_type = i32::from(e.mem.i8(first + 4));
    let second_type = i32::from(e.mem.i8(second + 4));
    let index = second_type.wrapping_add(first_type.wrapping_mul(8)) as u32;
    e.mem.u32(this.wrapping_add(index.wrapping_mul(4)))
}
fn remove_duplicates_large(e: &mut Engine, first: u32, second: u32) {
    let capacity = typed_call!(
        FAMILY,
        0x00cb_1810,
        crate::havok::sdk::hkmap::slot_bytes_is_a_power_of_two_slot_count(e, e.mem.i32(first + 4))
    ) as i32;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let stack_allocator = e.mem.u32(router + 0xc);
    let (block, size_field) = if capacity == 0 {
        (0, NO_ALLOCATION)
    } else {
        e.with_stack(4, |e, size| {
            e.mem.set_i32(size.addr(), capacity);
            let block = e.vcall(stack_allocator, 0xc, &args![size]).u32();
            let granted = e.mem.u32(size.addr());
            (block, if granted == 0 { NO_ALLOCATION } else { granted })
        })
    };
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        typed_call!(
            FAMILY,
            0x00cb_1b80,
            crate::havok::record_ops::hkmap::buffer_setup_marks_every_slot_empty(
                e,
                Ptr::new(map),
                block,
                capacity as u32
            )
        );

        let mut index = 0i32;
        if e.mem.i32(first + 4) > 0 {
            loop {
                let data = e.mem.u32(first);
                let x = e.mem.u32(data.wrapping_add(8 * index as u32));
                let y = e.mem.u32(data.wrapping_add(8 * index as u32 + 4));
                let (low, high) = if x > y { (y, x) } else { (x, y) };
                let slot = e.call(MAP_FIND_KEY, &args![map, low, high]).i32();
                if slot > e.mem.i32(map + 8) {
                    let router =
                        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let allocator = e.mem.u32(router + 0x10);
                    let value = ((index as u32) << 8) | 1;
                    let value_high = ((value as i32) >> 31) as u32;
                    e.call(
                        MAP_INSERT,
                        &args![map, allocator, low, high, value, value_high],
                    );
                } else {
                    let value_at = e.mem.u32(map) + (slot as u32).wrapping_mul(16) + 8;
                    let value = e.mem.u64(value_at).wrapping_add(1);
                    e.mem.set_u64(value_at, value);
                    let data = e.mem.u32(first);
                    e.mem.set_u32(data.wrapping_add(8 * index as u32), 0);
                }
                index += 1;
                if index >= e.mem.i32(first + 4) {
                    break;
                }
            }
        }

        let mut kept = 0i32;
        let mut index = 0i32;
        if e.mem.i32(second + 4) > 0 {
            loop {
                let data = e.mem.u32(second);
                let x = e.mem.u32(data.wrapping_add(8 * index as u32));
                let y = e.mem.u32(data.wrapping_add(8 * index as u32 + 4));
                let (low, high) = if x > y { (y, x) } else { (x, y) };
                let slot = e.call(MAP_FIND_KEY, &args![map, low, high]).i32();
                if slot > e.mem.i32(map + 8) {
                    copy_pair(e, data, kept as u32, index as u32);
                    kept += 1;
                } else {
                    let value_at = e.mem.u32(map) + (slot as u32).wrapping_mul(16) + 8;
                    let value = e.mem.u64(value_at);
                    if (value & 0xff) as i32 > 1 {
                        e.mem.set_u64(value_at, value.wrapping_sub(1));
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00cb_1d20,
                            crate::havok::dispatch_ops::hkmap::remove_moves_displaced_elements_back(
                                e,
                                Ptr::new(map),
                                slot as u32
                            )
                        );
                        let first_data = e.mem.u32(first);
                        let owner =
                            u32::from_le_bytes(value.to_le_bytes()[..4].try_into().unwrap()) >> 8;
                        e.mem.set_u32(first_data.wrapping_add(8 * owner), 0);
                    }
                }
                index += 1;
                if index >= e.mem.i32(second + 4) {
                    break;
                }
            }
        }
        reserve_pairs(e, second, kept);
        e.mem.set_i32(second + 4, kept);

        let mut kept = 0i32;
        let mut index = 0i32;
        while index < e.mem.i32(first + 4) {
            let data = e.mem.u32(first);
            if e.mem.u32(data.wrapping_add(8 * index as u32)) != 0 {
                copy_pair(e, data, kept as u32, index as u32);
                kept += 1;
            }
            index += 1;
        }
        reserve_pairs(e, first, kept);
        e.mem.set_i32(first + 4, kept);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
        e.call(MAP_DESTRUCT, &args![map]);
    });
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let stack_allocator = e.mem.u32(router + 0xc);
    if (size_field as i32) >= 0 {
        e.vcall(
            stack_allocator,
            0x10,
            &args![block, size_field & CAPACITY_MASK],
        );
    }
}
fn remove_duplicates_small(e: &mut Engine, first: u32, second: u32) {
    let mut kept = 0i32;
    let mut index = 0i32;
    if e.mem.i32(second + 4) > 0 {
        loop {
            let mut found_at = 0i32;
            let first_count = e.mem.i32(first + 4);
            if first_count > 0 {
                let data = e.mem.u32(second);
                let a = e.mem.u32(data.wrapping_add(8 * index as u32));
                let b = e.mem.u32(data.wrapping_add(8 * index as u32 + 4));
                let first_data = e.mem.u32(first);
                while found_at < first_count {
                    if pair_matches(e, first_data, found_at as u32, a, b) {
                        break;
                    }
                    found_at += 1;
                }
            }
            let first_count = e.mem.i32(first + 4);
            if found_at == first_count {
                if kept != index {
                    let data = e.mem.u32(second);
                    copy_pair(e, data, kept as u32, index as u32);
                }
                kept += 1;
            } else {
                let remaining = first_count - 1;
                e.mem.set_i32(first + 4, remaining);
                let data = e.mem.u32(first);
                let bytes = remaining.wrapping_sub(found_at).wrapping_mul(8);
                let mut to = data.wrapping_add(8 * found_at as u32);
                if bytes > 0 {
                    let mut words = ((bytes - 1) as u32 >> 2) + 1;
                    while words != 0 {
                        let word = e.mem.u32(to + 8);
                        e.mem.set_u32(to, word);
                        to += 4;
                        words -= 1;
                    }
                }
            }
            index += 1;
            if index >= e.mem.i32(second + 4) {
                break;
            }
        }
    }
    reserve_pairs(e, second, kept);
    e.mem.set_i32(second + 4, kept);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1e40;
const MAP_DESTRUCT: u32 = 0x00a2_9680;
const MAP_FIND_KEY: u32 = 0x00cb_1c60;
const MAP_INSERT: u32 = 0x00cb_1bc0;
const NO_ALLOCATION: u32 = 0x8000_0000;
fn copy_pair(e: &mut Engine, data: u32, to: u32, from: u32) {
    let first = e.mem.u32(data.wrapping_add(8 * from));
    let second = e.mem.u32(data.wrapping_add(8 * from + 4));
    e.mem.set_u32(data.wrapping_add(8 * to), first);
    e.mem.set_u32(data.wrapping_add(8 * to + 4), second);
}
fn pair_matches(e: &Engine, list_data: u32, index: u32, a: u32, b: u32) -> bool {
    let at = list_data.wrapping_add(8 * index);
    let (x, y) = (e.mem.u32(at), e.mem.u32(at + 4));
    (x == a && y == b) || (y == a && x == b)
}
fn reserve_pairs(e: &mut Engine, array: u32, needed: i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let count = if needed < doubled { doubled } else { needed };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                8u32 as i32
            )
        );
    }
}
// Typed from 00cf7080
pub fn hkp_typed_broad_phase_dispatcher_add_pairs(
    e: &mut Engine,
    this: Ptr,
    pairs: Ptr,
    count: i32,
    filter: Ptr,
) {
    e.with_stack(4, |e, out| {
        let mut pair = pairs.addr();
        for _ in 0..count.max(0) {
            let first = e.mem.u32(pair);
            let second = e.mem.u32(pair + 4);
            let first_owner = first.wrapping_add(i32::from(e.mem.i8(first + 5)) as u32);
            let second_owner = second.wrapping_add(i32::from(e.mem.i8(second + 5)) as u32);
            let answer = e
                .vcall(filter.addr(), 4, &args![out, first_owner, second_owner])
                .u32();
            if e.mem.u8(answer) != 0 {
                let dispatcher = sub_dispatcher(e, this.addr(), pair);
                e.vcall(dispatcher, 4, &args![pair]);
            }
            pair = pair.wrapping_add(8);
        }
    });
}

// Typed from 00cf70f0
pub fn hkp_typed_broad_phase_dispatcher_remove_pairs(
    e: &mut Engine,
    this: Ptr,
    pairs: Ptr,
    count: i32,
) {
    let mut pair = pairs.addr();
    for _ in 0..count.max(0) {
        let dispatcher = sub_dispatcher(e, this.addr(), pair);
        e.vcall(dispatcher, 8, &args![pair]);
        pair = pair.wrapping_add(8);
    }
}

// Typed from 00cf7130
pub fn hkp_typed_broad_phase_dispatcher_remove_duplicates(e: &mut Engine, first: Ptr, second: Ptr) {
    let first_count = e.mem.i32(first.addr() + 4);
    let second_count = e.mem.i32(second.addr() + 4);
    let shorter = if first_count < second_count {
        first_count
    } else {
        second_count
    };
    if shorter < 0x20 {
        remove_duplicates_small(e, first.addr(), second.addr());
    } else {
        remove_duplicates_large(e, first.addr(), second.addr());
    }
}
