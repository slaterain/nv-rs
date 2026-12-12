use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const KEY_STRING: u32 = 0x010c_3aa0;
const MESSAGE_EXPIRED: u32 = 0x010e_cf00;
const MESSAGE_INVALID: u32 = 0x010e_cf68;
const REPORT: u32 = 0x00cb_1750;
fn find_part_end(e: &Engine, cursor: u32) -> Option<u32> {
    let mut cursor = cursor;
    loop {
        let character = e.mem.u8(cursor);
        if character == 0 || character == b'.' {
            return Some(cursor);
        }
        cursor = cursor.wrapping_add(1);
        if cursor == 0 {
            return None;
        }
    }
}
fn hex_digit(character: u8) -> i32 {
    match character {
        b'0'..=b'9' => i32::from(character) - 0x30,
        b'A'..=b'F' => i32::from(character) - 0x37,
        b'a'..=b'f' => i32::from(character) - 0x57,
        _ => -1,
    }
}
// Typed from 00e63c60
pub fn hka_process_flying_colors(e: &mut Engine, valid: Ptr) -> u32 {
    e.mem.set_u8(valid.addr(), 0);
    let mut high = 0xffff_ffffu32;
    let mut low = 0xffff_ffffu32;
    let mut digit = hex_digit(e.mem.u8(KEY_STRING + 2));
    let mut cursor = KEY_STRING + 3;
    if digit >= 0 {
        loop {
            high = (high << 4).wrapping_add(digit as u32);
            digit = hex_digit(e.mem.u8(cursor));
            cursor += 1;
            if digit < 0 {
                break;
            }
        }
    }
    cursor += 2;
    digit = hex_digit(e.mem.u8(cursor));
    cursor += 1;
    if digit >= 0 {
        loop {
            low = (low << 4).wrapping_add(digit as u32);
            digit = hex_digit(e.mem.u8(cursor));
            cursor += 1;
            if digit < 0 {
                break;
            }
        }
    }
    let dated = high >> 31 != 0;
    let invalid = |e: &mut Engine| {
        e.call(REPORT, &args![MESSAGE_INVALID]);
        1
    };
    let Some(first) = find_part_end(e, KEY_STRING) else {
        return invalid(e);
    };
    let start = first.wrapping_add(1);
    if start == 0 {
        return invalid(e);
    }
    let Some(second) = find_part_end(e, start) else {
        return invalid(e);
    };
    let text = second + 1;
    if dated {
        let date = (high ^ 0xd4ef_e34a) & 0x7fff_ffff;
        let today = (u32::from_le_bytes(
            typed_call!(FAMILY, 0x00e2_9910, crate::havok::records::current_time(e)).to_le_bytes()
                [..4]
                .try_into()
                .unwrap(),
        ) as i32)
            >> 8;
        let left = (date as i32).wrapping_sub(today);
        if (date as i32) < today || left > 0x96c99 {
            e.call(REPORT, &args![MESSAGE_EXPIRED]);
            return 2;
        }
        if left < 0xd2f {
            e.mem.set_u8(valid.addr(), 1);
            return 3;
        }
    } else {
        let mut hash = 0u32;
        let mut at = text;
        if e.mem.u8(at) != 0 {
            loop {
                let character = e.mem.u8(at + 1);
                hash = hash
                    .wrapping_mul(0x17)
                    .wrapping_add(i32::from(character as i8) as u32);
                at += 1;
                if character == 0 {
                    break;
                }
            }
        }
        if low != ((hash ^ 0xd4ef_e34a) & 0x7fff_ffff) {
            return invalid(e);
        }
    }
    e.mem.set_u8(valid.addr(), 1);
    0
}
