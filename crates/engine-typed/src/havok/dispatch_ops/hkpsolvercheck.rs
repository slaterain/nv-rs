use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EXPIRED_MESSAGE: u32 = 0x010d_a160;
const INVALID_MESSAGE: u32 = 0x010d_a1c8;
const KEY_MASK_XOR: u32 = 0xf2e6_ef51;
const KEY_TEXT: u32 = 0x010c_3a50;
const REPORT_ERROR: u32 = 0x00cb_1750;
fn find_stop(e: &Engine, from: u32) -> Option<u32> {
    let mut p = from;
    loop {
        let c = e.mem.u8(p);
        if c == 0 || c == b'.' {
            return Some(p);
        }
        p = p.wrapping_add(1);
        if p == 0 {
            return None;
        }
    }
}
fn hex_value(c: u8) -> i32 {
    if c.wrapping_sub(0x30) <= 9 {
        i32::from(c as i8) - 0x30
    } else if c.wrapping_sub(0x41) <= 5 {
        i32::from(c as i8) - 0x37
    } else if c.wrapping_sub(0x61) <= 5 {
        i32::from(c as i8) - 0x57
    } else {
        -1
    }
}
// Typed from 00df22f0
pub fn hkp_process_flying_colors(e: &mut Engine, out: Ptr) -> u32 {
    e.mem.set_u8(out.addr(), 0);
    let mut first = u32::MAX;
    let mut second = u32::MAX;
    let mut value = hex_value(e.mem.u8(KEY_TEXT + 2));
    let mut at = KEY_TEXT + 3;
    while value >= 0 {
        first = (first << 4).wrapping_add(value as u32);
        value = hex_value(e.mem.u8(at));
        at += 1;
    }
    value = hex_value(e.mem.u8(at + 2));
    at += 3;
    while value >= 0 {
        second = (second << 4).wrapping_add(value as u32);
        value = hex_value(e.mem.u8(at));
        at += 1;
    }
    let negative = first >> 31 != 0;
    let name = find_stop(e, KEY_TEXT)
        .and_then(|p| find_stop(e, p.wrapping_add(1)))
        .map(|p| p + 1);
    let Some(name) = name else {
        e.call(REPORT_ERROR, &args![INVALID_MESSAGE]);
        return 1;
    };
    if negative {
        let date = (first ^ KEY_MASK_XOR) & 0x7fff_ffff;
        let now = (u32::from_le_bytes(
            typed_call!(FAMILY, 0x00e2_9910, crate::havok::records::current_time(e)).to_le_bytes()
                [..4]
                .try_into()
                .unwrap(),
        ) as i32)
            >> 8;
        let difference = (date as i32).wrapping_sub(now);
        if (date as i32) < now || difference > 0x96c99 {
            e.call(REPORT_ERROR, &args![EXPIRED_MESSAGE]);
            return 2;
        }
        e.mem.set_u8(out.addr(), 1);
        return if difference < 0xd2f { 3 } else { 0 };
    }
    let mut hash = 0u32;
    if e.mem.u8(name) != 0 {
        let mut q = name;
        loop {
            let c = e.mem.u8(q + 1);
            hash = hash.wrapping_mul(0x17);
            q += 1;
            hash = hash.wrapping_add(i32::from(c as i8) as u32);
            if c == 0 {
                break;
            }
        }
    }
    if second != ((hash ^ KEY_MASK_XOR) & 0x7fff_ffff) {
        e.call(REPORT_ERROR, &args![INVALID_MESSAGE]);
        return 1;
    }
    e.mem.set_u8(out.addr(), 1);
    0
}
