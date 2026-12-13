use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const HALF: u32 = 0x0101_6248;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MIDDLE_ANGLE: u32 = 0x0103_b100;
const ONES: u32 = 0x010e_c7f0;
const QUARTER_DOUBLE: u32 = 0x0102_90b0;
const SMALL_ANGLE: u32 = 0x010c_8150;
const STEP_LAST_LANE: u32 = 0x010c_9240;
const THREE: u32 = 0x0101_7718;
const TWO_DOUBLE: u32 = 0x0101_1590;
const ZERO: u32 = 0x0101_1d78;
fn blend(ones: [f32; 4], a: [f32; 4], b: [f32; 4], s: [f32; 4]) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| (ones[i] - s[i]) * a[i] + b[i] * s[i])
}
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn normalise(q: [f32; 4], zero: f32, half: f32, three: f32) -> [f32; 4] {
    let squares = q.map(|lane| lane * lane);
    let swapped = shufps(squares, squares, 0x4e);
    let pairs = [0, 1, 2, 3].map(|i| swapped[i] + squares[i]);
    let crossed = shufps(pairs, pairs, 0xb1);
    let sum = crossed[0] + pairs[0];
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    let scale = if sum == zero { 0.0 } else { value };
    q.map(|lane| scale * lane)
}
fn recentre(e: &mut Engine, input: u32, base: u32) {
    let local = lanes(e, input + 0x80);
    let (row0, row1, row2) = (lanes(e, base), lanes(e, base + 0x10), lanes(e, base + 0x20));
    let translation = lanes(e, base + 0x30);
    let y = shufps(local, local, 0x55);
    let x = shufps(local, local, 0x00);
    let z = shufps(local, local, 0xaa);
    let moved = [0, 1, 2, 3].map(|i| (y[i] * row1[i] + x[i] * row0[i]) + z[i] * row2[i]);
    set_lanes(
        e,
        base + 0x30,
        [0, 1, 2, 3].map(|i| translation[i] - moved[i]),
    );
}
fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
fn shufps(dst: [f32; 4], src: [f32; 4], imm: u32) -> [f32; 4] {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
// Typed from 00cbec90
pub fn hk_aabb_util_init_offset_aabb_input(e: &mut Engine, input: Ptr, output: Ptr) {
    // Stack words (checked against the disassembly of `00cbec90`): the exe reads no stack word
    // it has not written first. The zero lanes in the 16-byte slots at +0x30, +0x40 and +0x50 are
    // written zeros (`XORPS` then `MOVSS` of a constant into a zeroed register), not garbage;
    // the slots at +0x10, +0x14, +0x18 and +0x1c are stored before each read.
    let p = input.addr();
    let o = output.addr();
    e.mem.set_u32(o, p);
    typed_call!(
        FAMILY,
        0x00cb_21e0,
        crate::havok::maths::set_inverse(e, Ptr::new(o + 0x160), Ptr::new(p))
    );
    let ones = lanes(e, ONES);
    let (zero, half, three) = (e.mem.f32(ZERO), e.mem.f32(HALF), e.mem.f32(THREE));
    let start = e.mem.f32(p + 0x4c);
    let inverse_duration = e.mem.f32(p + 0x5c);
    let fraction = crate::native::to_float(
        (f64::from(start) - f64::from(start)) * f64::from(inverse_duration),
    );
    // The exe's frame: `x` is the stack pointer after the prologue pushes.
    e.with_stack(0x90, |e, frame| {
        let x = frame.addr();
        e.mem.set_f32(x + 0x14, fraction);
        let blend_at = |e: &Engine, s: [f32; 4]| {
            let a = lanes(e, p + 0x60);
            let b = lanes(e, p + 0x70);
            blend(ones, a, b, s)
        };
        let first = blend_at(e, [fraction; 4]);
        set_lanes(e, x + 0x60, [fraction; 4]);
        let unit = normalise(first, zero, half, three);
        set_lanes(e, x + 0x50, [half, 0.0, 0.0, 0.0]);
        set_lanes(e, x + 0x40, [three, 0.0, 0.0, 0.0]);
        set_lanes(e, x + 0x20, unit);
        set_lanes(e, x + 0x30, [0.0; 4]);
        let rows = o + 0x120;
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, Ptr::new(rows), Ptr::new(x + 0x20))
        );
        let blend_centre = |e: &Engine, s: [f32; 4]| {
            let a = lanes(e, p + 0x40);
            let b = lanes(e, p + 0x50);
            blend(ones, a, b, s)
        };
        let centre = blend_centre(e, lanes(e, x + 0x60));
        set_lanes(e, rows + 0x30, centre);
        recentre(e, p, rows);
        if 0.0 == inverse_duration {
            e.mem.set_u32(o + 0x110, 0);
            return;
        }
        let step_time = crate::native::to_float(1.0 / f64::from(inverse_duration));
        e.mem.set_f32(x + 0x14, step_time);
        let angle = x87_quiet(e.mem.f32(p + 0x9c));
        e.mem.set_f32(x + 0x10, angle);
        let small = e.mem.f64(SMALL_ANGLE);
        let angle_wide = f64::from(angle);
        let half_double = e.mem.f64(HALF_DOUBLE);
        if angle_wide <= small {
            for row in 0..4 {
                let value = lanes(e, rows + 0x10 * row);
                set_lanes(e, o + 0x10 + 0x10 * row, value);
            }
            let reduced = crate::native::to_float(1.0 - (angle_wide * angle_wide) * half_double);
            e.mem.set_f32(x + 0x14, reduced);
            let last = crate::native::to_float(1.0 / f64::from(reduced));
            e.mem.set_f32(o + 0x4c, last);
            e.mem.set_u32(o + 0x110, 1);
            return;
        }
        let middle = e.mem.f64(MIDDLE_ANGLE);
        if angle_wide <= middle {
            let time =
                crate::native::to_float(f64::from(step_time) * half_double + f64::from(start));
            e.mem.set_f32(x + 0x18, time);
            let shifted = crate::native::to_float(
                (f64::from(time) - f64::from(start)) * f64::from(inverse_duration),
            );
            e.mem.set_f32(x + 0x18, shifted);
            let second = blend_at(e, [shifted; 4]);
            set_lanes(e, x + 0x20, [shifted; 4]);
            let unit = normalise(second, zero, half, three);
            set_lanes(e, x + 0x60, unit);
            let step = o + 0x10;
            typed_call!(
                FAMILY,
                0x00cb_2d90,
                crate::havok::maths::rotation_from_quaternion(
                    e,
                    Ptr::new(step),
                    Ptr::new(x + 0x60)
                )
            );
            let squared = (angle_wide * angle_wide) * e.mem.f64(QUARTER_DOUBLE);
            let centre = blend_centre(e, lanes(e, x + 0x20));
            set_lanes(e, step + 0x30, centre);
            recentre(e, p, step);
            let reduced = crate::native::to_float(1.0 - squared * half_double);
            e.mem.set_f32(x + 0x14, reduced);
            let last = crate::native::to_float(1.0 / f64::from(reduced));
            e.mem.set_f32(o + 0x4c, last);
            e.mem.set_u32(o + 0x110, 1);
            return;
        }
        e.mem.set_u32(o + 0x110, 0);
        let count_wide = (angle_wide + small) / small;
        let count = crate::native::to_float(count_wide);
        e.mem.set_f32(x + 0x10, count);
        let inverse_count = crate::native::to_float(1.0 / f64::from(count));
        e.mem.set_f32(x + 0x18, inverse_count);
        e.mem.set_f32(x + 0x10, 1.0);
        let limit = f64::from(count);
        let mut again = limit > 1.0;
        while again {
            let current = e.mem.f32(x + 0x10);
            let start_copy = x87_quiet(e.mem.f32(p + 0x4c));
            e.mem.set_f32(x + 0x1c, start_copy);
            let index = e.mem.u32(o + 0x110);
            e.mem.set_u32(o + 0x110, index.wrapping_add(1));
            let scaled = (f64::from(current) * f64::from(inverse_count)) * f64::from(step_time);
            let moment = crate::native::to_float(scaled + f64::from(start_copy));
            e.mem.set_f32(x + 0x1c, moment);
            let moment = crate::native::to_float(
                (f64::from(moment) - f64::from(start)) * f64::from(inverse_duration),
            );
            e.mem.set_f32(x + 0x1c, moment);
            let entry = index.wrapping_shl(6).wrapping_add(o).wrapping_add(0x10);
            let blended = blend_at(e, [moment; 4]);
            set_lanes(e, x + 0x70, [moment; 4]);
            let unit = normalise(blended, zero, half, three);
            set_lanes(e, x + 0x60, unit);
            typed_call!(
                FAMILY,
                0x00cb_2d90,
                crate::havok::maths::rotation_from_quaternion(
                    e,
                    Ptr::new(entry),
                    Ptr::new(x + 0x60)
                )
            );
            let centre = blend_centre(e, lanes(e, x + 0x70));
            set_lanes(e, entry + 0x30, centre);
            recentre(e, p, entry);
            let last = x87_quiet(e.mem.f32(STEP_LAST_LANE));
            e.mem.set_f32(entry + 0x3c, last);
            let next = crate::native::to_float(f64::from(current) + e.mem.f64(TWO_DOUBLE));
            e.mem.set_f32(x + 0x10, next);
            again = f64::from(next) < limit;
        }
    });
}
