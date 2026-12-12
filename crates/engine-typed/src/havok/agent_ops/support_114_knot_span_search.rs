use engine_core::prelude::*;
fn compare_status(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0x00
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn parity_even(value: u8, mask: u8) -> bool {
    (value & mask).count_ones() % 2 == 0
}
// Typed from 00e53830
pub fn knot_span_search(e: &mut Engine, last: i32, degree: i32, u: f32, knots: Ptr) -> i32 {
    let base = e.mem.u32(knots.addr());
    let at = |e: &Engine, index: i32| {
        x87_load32(e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4))))
    };
    let u = x87_load32(u.to_bits());
    if compare_status(at(e, last.wrapping_add(1)), u) == 0x40 {
        return last;
    }
    let mut upper = last.wrapping_add(1);
    let mut lower = degree;
    loop {
        let sum = upper.wrapping_add(lower);
        let middle = sum.wrapping_sub(sum >> 31) >> 1;
        if compare_status(at(e, middle), u) & 0x41 != 0 {
            let above = compare_status(at(e, middle.wrapping_add(1)), u);
            if parity_even(above, 0x41) {
                return middle;
            }
        }
        if compare_status(at(e, middle), u) & 0x41 != 0 {
            lower = middle;
        } else {
            upper = middle;
        }
    }
}
