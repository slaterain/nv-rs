use engine_core::prelude::*;
fn count_edge(mask: &mut u32, code: u8) {
    let nibble = u32::from(code) >> 4;
    let (first, second, third) = (!nibble & 1, !(nibble >> 1) & 1, !(nibble >> 2) & 1);
    let shift = match code & 0xf {
        0 => second + third * 2,
        1 => first + 4 + third * 2,
        _ => first + 8 + second * 2,
    };
    count_pair(mask, shift);
}
fn count_face(mask: &mut u32, code: u8, skip: u32) {
    let nibble = u32::from(code) >> 4;
    let (first, second, third) = (!nibble & 1, !(nibble >> 1) & 1, !(nibble >> 2) & 1);
    if skip != 0 {
        count_pair(mask, second + third * 2);
    }
    if skip != 1 {
        count_pair(mask, first + 4 + third * 2);
    }
    if skip != 2 {
        count_pair(mask, first + 8 + second * 2);
    }
}
fn feature_axis(code: u32) -> u32 {
    let shifted = (code as i32) >> 4;
    if shifted & 1 != 0 {
        0
    } else if shifted & 2 != 0 {
        1
    } else {
        2
    }
}
fn count_pair(mask: &mut u32, shift: u32) {
    let bit = 1u32 << (shift * 2);
    if *mask & (bit * 2) == 0 {
        *mask += bit;
    }
}
// Typed from 00db0b00
pub fn check_completeness(e: &mut Engine, manifold: Ptr, first_code: u32, second_code: u32) {
    let manifold = manifold.addr();
    let count = e.mem.u8(manifold + 0x21);
    if count < 3 {
        return;
    }
    if e.mem.u8(manifold + 0x20) >= 4 {
        e.mem.set_u8(manifold + 0x22, 1);
        return;
    }
    let first_axis = feature_axis(first_code);
    let second_axis = feature_axis(second_code);
    let (mut first_mask, mut second_mask) = (0u32, 0u32);
    for index in 0..u32::from(count) {
        let kind = e.mem.u8(manifold + index * 4);
        let code = e.mem.u8(manifold + index * 4 + 1);
        if kind < 3 {
            count_face(&mut second_mask, code, second_axis);
        } else if kind < 7 {
            count_face(&mut first_mask, code, first_axis);
        } else {
            count_edge(&mut first_mask, kind);
            count_edge(&mut second_mask, code);
        }
    }
    let complete = first_mask & 0x55_5555 == 0 && second_mask & 0x55_5555 == 0;
    e.mem.set_u8(manifold + 0x22, u8::from(complete));
}
