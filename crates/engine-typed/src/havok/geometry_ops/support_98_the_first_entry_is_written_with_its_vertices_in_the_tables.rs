use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MANIFOLD_REMOVE_POINT: u32 = 0x00da_e220;
fn rewrite_entry_and_tables(e: &mut Engine, record: u32, info: u32, word: u32) {
    let count_a = e.mem.u8(info + 8);
    e.mem.set_u8(record + 4, count_a);
    let count_b = e.mem.u8(info + 9);
    e.mem.set_u8(record + 5, count_b);
    e.mem.set_u16(
        record + 6,
        u16::from_le_bytes([word.to_le_bytes()[0], word.to_le_bytes()[1]]),
    );
    e.mem.set_u32(record + 8, 0);
    let table = record + 4 + 8 * u32::from(e.mem.u8(record + 2));
    let mut added = 0u32;
    if e.mem.u8(info + 8) > 0 {
        let mut j = 0u32;
        loop {
            let value = e.mem.u16(info + 2 * j);
            let mut index = 0u32;
            let mut found = false;
            if e.mem.u8(record) != 0 {
                loop {
                    if e.mem.u16(table + 2 * index) == value {
                        found = true;
                        break;
                    }
                    index += 1;
                    if index >= u32::from(e.mem.u8(record)) {
                        break;
                    }
                }
            }
            if !found {
                let mut k = u32::from(e.mem.u8(record + 1)) + u32::from(e.mem.u8(record));
                if k > index {
                    loop {
                        let moved = e.mem.u16(table + 2 * k - 2);
                        e.mem.set_u16(table + 2 * k, moved);
                        k -= 1;
                        if k <= index {
                            break;
                        }
                    }
                }
                e.mem.set_u16(table + 2 * index, value);
                let count = e.mem.u8(record);
                e.mem.set_u8(record, count.wrapping_add(1));
                added += 0x10;
            }
            e.mem.set_u8(record + j + 8, (index << 4).to_le_bytes()[0]);
            j += 1;
            if j >= u32::from(e.mem.u8(info + 8)) {
                break;
            }
        }
    }
    if added != 0 && e.mem.u8(record + 2) > 1 {
        let mut entry = record + 0xc;
        let mut number = 1u32;
        loop {
            let mut c = u32::from(e.mem.u8(entry));
            if e.mem.u8(entry + 1) != 0 {
                loop {
                    let at = entry + c + 4;
                    let byte = e.mem.u8(at);
                    e.mem.set_u8(at, byte.wrapping_add(added.to_le_bytes()[0]));
                    c += 1;
                    if c >= u32::from(e.mem.u8(entry)) + u32::from(e.mem.u8(entry + 1)) {
                        break;
                    }
                }
            }
            number += 1;
            entry += 8;
            if number >= u32::from(e.mem.u8(record + 2)) {
                break;
            }
        }
    }
    if e.mem.u8(info + 9) > 0 {
        let mut j = 0u32;
        loop {
            let first = u32::from(e.mem.u8(info + 8));
            let value = e.mem.u16(info + 2 * (first + j));
            let start = u32::from(e.mem.u8(record));
            let end = u32::from(e.mem.u8(record + 1)) + start;
            let mut index = start;
            let mut found = false;
            if (index as i32) < (end as i32) {
                loop {
                    if e.mem.u16(table + 2 * index) == value {
                        found = true;
                        break;
                    }
                    index += 1;
                    if (index as i32) >= (end as i32) {
                        break;
                    }
                }
            }
            if !found {
                e.mem.set_u16(table + 2 * index, value);
                let count = e.mem.u8(record + 1);
                e.mem.set_u8(record + 1, count.wrapping_add(1));
            }
            let first = u32::from(e.mem.u8(info + 8));
            e.mem
                .set_u8(record + first + j + 8, (index << 4).to_le_bytes()[0]);
            j += 1;
            if (j as i32) >= i32::from(e.mem.u8(info + 9)) {
                break;
            }
        }
    }
}

// Typed from 00daf1e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_first_entry_is_written_with_its_vertices_in_the_tables(
    e: &mut Engine,
    record: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    info: u32,
    out: u32,
    points: u32,
    object: u32,
    flag: u32,
) -> u32 {
    let (result, word) = if e.mem.u8(record + 2) == 4 {
        let index = typed_call!(
            FAMILY,
            0x00da_ee00,
            crate::havok::callback_ops::support_98_drop_index::drop_index(e, points)
        );
        if index == 4 {
            return 5;
        }
        let id = u32::from(e.mem.u16(record + index * 8 + 6));
        let extra = e.mem.u32(a4 + 4);
        e.vcall(object, 0x14, &args![id, extra]);
        if index != 0 {
            let first = e.mem.u32(record + 4);
            e.mem.set_u32(record + index * 8 + 4, first);
            let second = e.mem.u32(record + 8);
            e.mem.set_u32(record + index * 8 + 8, second);
        } else {
            let first = e.mem.u32(record + 0xc);
            e.mem.set_u32(record + 4, first);
            let second = e.mem.u32(record + 0x10);
            e.mem.set_u32(record + 8, second);
        }
        e.call(MANIFOLD_REMOVE_POINT, &args![record]);
        let answered = e
            .vcall(object, 0xc, &args![a1, a2, a3, a4, info, out])
            .u16();
        if answered == 0xffff {
            let first = e.mem.u32(record + 0x1c);
            let second = e.mem.u32(record + 0x20);
            e.mem.set_u32(record + 4, first);
            let count = u32::from(e.mem.u8(record + 2));
            e.mem.set_u32(record + 8, second);
            let mut destination = record + (count - 1) * 8 + 4;
            let mut remaining =
                (i32::from(e.mem.u8(record + 1)) + i32::from(e.mem.u8(record)) - 1) >> 1;
            e.mem.set_u8(record + 2, (count - 1).to_le_bytes()[0]);
            if remaining >= 0 {
                loop {
                    let moved = e.mem.u32(destination + 8);
                    e.mem.set_u32(destination, moved);
                    destination += 4;
                    remaining -= 1;
                    if remaining < 0 {
                        break;
                    }
                }
            }
            let slot = points + index * 0x30;
            let vector = load_vec(e, points + 0x90);
            store_vec(e, slot, vector);
            let vector = load_vec(e, points + 0xa0);
            store_vec(e, slot + 0x10, vector);
            let last = e.mem.u32(points + 0xb0);
            e.mem.set_u32(slot + 0x20, last);
            return 6;
        }
        let vector = load_vec(e, out);
        e.mem.set_u32(out + 0x20, u32::from(answered));
        let slot = points + index * 0x30;
        store_vec(e, slot, vector);
        let vector = load_vec(e, out + 0x10);
        store_vec(e, slot + 0x10, vector);
        let last = e.mem.u32(out + 0x20);
        e.mem.set_u32(slot + 0x20, last);
        (index, u32::from(answered))
    } else {
        let word = if flag == 0 || e.mem.u8(info + 9) == 3 {
            let answered = u32::from(
                e.vcall(object, 0xc, &args![a1, a2, a3, a4, info, out])
                    .u16(),
            );
            if answered == 0xffff {
                return 5;
            }
            answered
        } else {
            0xffff
        };
        e.mem.set_u32(out + 0x20, word);
        let count = u32::from(e.mem.u8(record + 2));
        let mut remaining =
            (i32::from(e.mem.u8(record + 1)) + i32::from(e.mem.u8(record)) - 1) >> 1;
        let mut source = record.wrapping_add(((remaining + 2 * count as i32) * 4 + 4) as u32);
        let mut destination =
            record.wrapping_add(((remaining + 2 * (count as i32 + 1)) * 4 + 4) as u32);
        if remaining >= 0 {
            loop {
                let moved = e.mem.u32(source);
                source = source.wrapping_sub(4);
                e.mem.set_u32(destination, moved);
                destination = destination.wrapping_sub(4);
                remaining -= 1;
                if remaining < 0 {
                    break;
                }
            }
        }
        let first = e.mem.u32(record + 4);
        e.mem.set_u32(record + count * 8 + 4, first);
        let second = e.mem.u32(record + 8);
        e.mem.set_u32(record + count * 8 + 8, second);
        e.mem.set_u8(record + 2, (count + 1).to_le_bytes()[0]);
        (4, word)
    };
    rewrite_entry_and_tables(e, record, info, word);
    result
}
