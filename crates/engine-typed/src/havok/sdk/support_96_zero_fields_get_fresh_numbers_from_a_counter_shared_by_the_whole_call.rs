use engine_core::prelude::*;

// Typed from 00d74b70
pub fn zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call(
    e: &mut Engine,
    entries: u32,
    count: i32,
    group: u32,
) {
    let mut counter = 0u32;
    let mut index = 0i32;
    if count <= 0 {
        return;
    }
    loop {
        let entry = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(4)));
        let first = e.mem.u32(entry.wrapping_add(0x14));
        let second = e.mem.u32(entry.wrapping_add(0x18));
        if first != 0
            && e.mem.u32(first.wrapping_add(0x10)) != 0
            && second != 0
            && e.mem.u32(second.wrapping_add(0x10)) != 0
        {
            let first_word = e.mem.u32(first.wrapping_add(0x2c));
            let second_word = e.mem.u32(second.wrapping_add(0x2c));
            let mut first_middle = (first_word >> 5) & 0x1f;
            let mut second_middle = (second_word >> 5) & 0x1f;
            let mut first_high = (first_word >> 10) & 0x1f;
            let mut second_high = (second_word >> 10) & 0x1f;
            let first_low = first_word & 0x1f;
            let second_low = second_word & 0x1f;
            if first_middle == 0 {
                first_middle = counter;
                counter = counter.wrapping_add(1);
            }
            if second_middle == 0 {
                second_middle = counter;
                counter = counter.wrapping_add(1);
            }
            if first_high == 0 {
                first_high = second_middle;
            } else {
                second_high = first_middle;
            }
            let shifted = group << 6;
            let first_result = (((shifted | first_high) << 5 | first_middle) << 5) | first_low;
            let second_result = (((shifted | second_high) << 5 | second_middle) << 5) | second_low;
            e.mem.set_u32(first.wrapping_add(0x2c), first_result);
            e.mem.set_u32(second.wrapping_add(0x2c), second_result);
        }
        index += 1;
        if index >= count {
            break;
        }
    }
}
