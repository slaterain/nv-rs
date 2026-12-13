use super::{add_lanes, load_vec, mul, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const COMMAND_SIZES: u32 = 0x011b_9414;

fn clamp_to_zero(value: f32) -> f32 {
    if value > 0.0 {
        0.0
    } else {
        value
    }
}
fn row_velocity(e: &Engine, row: u32, a: u32, b: u32) -> f32 {
    let by_b = mul(load_vec(e, row + 0x20), load_vec(e, b + 0x20));
    let by_a = mul(load_vec(e, row + 0x10), load_vec(e, a + 0x20));
    let linear = zip_with(load_vec(e, a + 0x10), load_vec(e, b + 0x10), |x, y| x - y);
    sum3(add_lanes(
        add_lanes(by_b, by_a),
        mul(linear, load_vec(e, row)),
    ))
}

// Typed from 00d9f6f0
pub fn hk_solve_get_toi_violating_constraint_velocity(
    e: &mut Engine,
    _unused_1: u32,
    schema: u32,
    bodies: u32,
    limit: i32,
    out: u32,
) -> u32 {
    e.with_stack(0x180, |e, frame| {
        let frame = frame.addr();
        let first_copy = frame + 0x70;
        let second_copy = frame + 0xf0;
        let mut body_a = u32::from(e.mem.u16(schema + 4))
            .wrapping_mul(0x80)
            .wrapping_add(bodies);
        let mut body_b = u32::from(e.mem.u16(schema + 6))
            .wrapping_mul(0x80)
            .wrapping_add(bodies);
        let mut cursor = schema + 0x10;
        let mut out = out;
        let mut count = 0u32;
        // The 1-based number of the next row; the double-row command needs it and the next.
        let mut slot = 1i32;
        loop {
            let command = i32::from(e.mem.i8(cursor));
            match command {
                0 | 1 | 0x16 | 0x17 | 0x18 => return count,
                2 => cursor = cursor.wrapping_add(e.mem.u32(cursor + 4)),
                3 | 8 | 9 | 0xa | 0xc | 0xd | 0xe | 0xf | 0x19 | 0x1a => loop {
                    let index = i32::from(e.mem.i8(cursor)) as u32;
                    let size = u32::from(e.mem.u8(COMMAND_SIZES.wrapping_add(index)));
                    cursor = cursor.wrapping_add(size);
                    if i32::from(e.mem.i8(cursor)) != command {
                        break;
                    }
                },
                5..=7 | 0x10..=0x13 => {
                    if slot > limit {
                        return count;
                    }
                    let value = row_velocity(e, cursor, body_a, body_b);
                    let value = if command >= 0x10 {
                        clamp_to_zero(value)
                    } else {
                        value
                    };
                    e.mem.set_f32(out, value);
                    count += 1;
                    slot += 1;
                    out = out.wrapping_add(4);
                    cursor = cursor.wrapping_add(if command == 7 { 0x40 } else { 0x30 });
                }
                0x14 | 0x15 => {
                    if slot.wrapping_add(1) > limit {
                        return count;
                    }
                    let first = clamp_to_zero(row_velocity(e, cursor, body_a, body_b));
                    e.mem.set_f32(out, first);
                    let second = clamp_to_zero(row_velocity(e, cursor + 0x30, body_a, body_b));
                    e.mem.set_f32(out + 4, second);
                    count += 2;
                    slot += 2;
                    out = out.wrapping_add(8);
                    cursor = cursor.wrapping_add(0x70);
                }
                0x1b => {
                    typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(first_copy), Ptr::new(body_a)));
                    body_a = first_copy;
                    typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(second_copy), Ptr::new(body_b)));
                    body_b = second_copy;
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0x30), Ptr::new(cursor), Ptr::new(first_copy + 0x20)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0x60), Ptr::new(cursor + 0x30), Ptr::new(second_copy + 0x20)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0x50), Ptr::new(cursor), Ptr::new(first_copy + 0x50)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0x40), Ptr::new(cursor + 0x30), Ptr::new(second_copy + 0x50)));
                    for (body, product) in [
                        (first_copy + 0x10, frame + 0x30),
                        (first_copy + 0x40, frame + 0x50),
                        (second_copy + 0x10, frame + 0x60),
                        (second_copy + 0x40, frame + 0x40),
                    ] {
                        let sum = add_lanes(load_vec(e, body), load_vec(e, product));
                        store_vec(e, body, sum);
                    }
                    cursor = cursor.wrapping_add(0x60);
                }
                _ => panic!(
                    "00d9f739: schema command {command:#x} at {cursor:#010x}: the exe spins here for ever"
                ),
            }
        }
    })
}
