use engine_core::prelude::*;
fn find_key_word(e: &mut Engine, map: u32, key: u32, slot_shift: u32) -> u32 {
    let mask = e.mem.i32(map + 8);
    if mask > 0 {
        let slots = e.mem.u32(map);
        let mask = mask as u32;
        let mut slot = hash(key) & mask;
        let mut found = e.mem.u32(slots.wrapping_add(slot.wrapping_shl(slot_shift)));
        while found != EMPTY {
            if found == key {
                return slot;
            }
            slot = slot.wrapping_add(1) & mask;
            found = e.mem.u32(slots.wrapping_add(slot.wrapping_shl(slot_shift)));
        }
    }
    (mask as u32).wrapping_add(1)
}
const EMPTY: u32 = 0xffff_ffff;
fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
fn remove_slot(e: &mut Engine, map: u32, index: u32, slot_shift: u32, value_words: u32) {
    let offset = |slot: u32| slot.wrapping_shl(slot_shift);
    let count = e.mem.u32(map + 4).wrapping_sub(1);
    e.mem.set_u32(map + 4, count);
    let slots = e.mem.u32(map);
    e.mem.set_u32(slots.wrapping_add(offset(index)), EMPTY);
    let slots = e.mem.u32(map);
    let mask = e.mem.u32(map + 8);

    let mut probe = mask.wrapping_add(index) & mask;
    if e.mem.u32(slots.wrapping_add(offset(probe))) != EMPTY {
        loop {
            probe = probe.wrapping_add(mask) & mask;
            if e.mem.u32(slots.wrapping_add(offset(probe))) == EMPTY {
                break;
            }
        }
    }
    let first_after = probe.wrapping_add(1) & mask;
    let mut hole = index;
    let mut current = index.wrapping_add(1) & mask;
    if e.mem.u32(slots.wrapping_add(offset(current))) == EMPTY {
        return;
    }
    loop {
        let slots = e.mem.u32(map);
        let key = e.mem.u32(slots.wrapping_add(offset(current)));
        let home = hash(key) & mask;
        let moves = (current < first_after || home <= hole)
            && (hole <= current || (home <= hole && current < home))
            && (home <= hole || first_after <= home);
        if moves {
            e.mem.set_u32(slots.wrapping_add(offset(hole)), key);
            let slots = e.mem.u32(map);
            for word in 1..=value_words {
                let value = e.mem.u32(slots.wrapping_add(offset(current)) + 4 * word);
                e.mem
                    .set_u32(slots.wrapping_add(offset(hole)) + 4 * word, value);
            }
            let slots = e.mem.u32(map);
            e.mem.set_u32(slots.wrapping_add(offset(current)), EMPTY);
            hole = current;
        }
        let mask = e.mem.u32(map + 8);
        current = current.wrapping_add(1) & mask;
        let slots = e.mem.u32(map);
        if e.mem.u32(slots.wrapping_add(offset(current))) == EMPTY {
            break;
        }
    }
}
const CRT_SNPRINTF: u32 = 0x00ec_a38d;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
const LINE_FORMAT: u32 = 0x010d_4df0;
const NO_SYMBOL_WARNING: u32 = 0x010d_4e18;
const UNKNOWN_NAME: u32 = 0x010d_4e08;
const WARNING_PRINTED: u32 = 0x0126_9a88;
const WIN_MAIN: u32 = 0x010d_4e00;
// Typed from 00d5f520
pub fn the_map_lookup_and_removal_use_16_byte_slots(e: &mut Engine, map: Ptr, key: u32) -> u32 {
    find_key_word(e, map.addr(), key, 4)
}

// Typed from 00d5f570
pub fn the_map_lookup_and_removal_use_16_byte_slots_ov2(e: &mut Engine, map: Ptr, index: u32) {
    remove_slot(e, map.addr(), index, 4, 3);
}

// Typed from 00da2990
pub fn prints_a_line_per_address_until_win_main(
    e: &mut Engine,
    this: Ptr,
    trace: Ptr,
    count: i32,
    output: u32,
    context: u32,
) {
    let tracer = this.addr();
    let process = e.call(GET_CURRENT_PROCESS, &args![]).u32();
    if count <= 0 {
        return;
    }
    e.with_stack(0x101c, |e, frame| {
        let f = frame.addr();
        let mut index = 0i32;
        loop {
            let address = e
                .mem
                .u32(trace.addr().wrapping_add((index as u32).wrapping_mul(4)));
            let table = e.mem.u32(tracer + 8);
            for offset in [0x1c, 0x2c, 0x20, 0x24, 0x28, 0x30, 0x00] {
                e.mem.set_u32(f + offset, 0);
            }
            e.mem.set_u32(f + 0x1c, 0x18);
            e.mem.set_u32(f + 0x2c, 0x7e8);
            let symbol_function = e.mem.u32(table + 0x18);
            let found = e
                .call(symbol_function, &args![process, address, f, f + 0x1c])
                .u32();
            if found == 0 {
                if e.mem.u8(WARNING_PRINTED) == 0 {
                    e.call(output, &args![NO_SYMBOL_WARNING, context]);
                    e.mem.set_u8(WARNING_PRINTED, 1);
                }
                for word in 0..2 {
                    let value = e.mem.u32(UNKNOWN_NAME + 4 * word);
                    e.mem.set_u32(f + 0x30 + 4 * word, value);
                }
                let tail = e.mem.u16(UNKNOWN_NAME + 8);
                e.mem.set_u16(f + 0x38, tail);
            } else if e.mem.cstr(f + 0x30) == e.mem.cstr(WIN_MAIN) {
                return;
            }
            for offset in [4, 8, 0xc, 0x10, 0x14, 0x18] {
                e.mem.set_u32(f + offset, 0);
            }
            e.mem.set_u32(f + 4, 0x18);
            let table = e.mem.u32(tracer + 8);
            let line_function = e.mem.u32(table + 0x28);
            e.call(line_function, &args![process, address, 0u32, f, f + 4]);
            let line = e.mem.u32(f + 0xc);
            let file = e.mem.u32(f + 0x10);
            e.call(
                CRT_SNPRINTF,
                &args![f + 0x81c, 0x800u32, LINE_FORMAT, file, line, f + 0x30],
            );
            e.call(output, &args![f + 0x81c, context]);
            index += 1;
            if index >= count {
                break;
            }
        }
    });
}
