use engine_core::prelude::*;
const EPSILON: u32 = 0x010d_5270;
const GROWTH: u32 = 0x010d_5288;
const RATIO: u32 = 0x010d_5268;
const SQUARE_LIMIT: u32 = 0x010d_5280;
const START_MINIMUM: u32 = 0x0104_da48;
const START_RATIO: u32 = 0x010d_5278;
fn rounded(value: f64) -> f64 {
    x87_load32(store_float(value))
}
fn squared_length(v: Vec4) -> Vec4 {
    let squares = mulps(v, v);
    let sum = addss(shufps(squares, squares, 0x55), squares);
    addss(shufps(squares, squares, 0xaa), sum)
}
fn st0_above(st0: f64, operand: f64) -> bool {
    fcom_status(st0, operand) & 0x41 == 0
}
fn st0_below(st0: f64, operand: f64) -> bool {
    fcom_status(st0, operand) & 5 == 1
}
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
// Typed from 00daee00
pub fn drop_index(e: &mut Engine, points: u32) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let (minimum_at, maximum_at, scratch_at) = (f, f + 4, f + 0xc);
        let distance_at = |k: u32| f + 0x10 + 4 * k;
        let flag_at = |k: u32| f + 0x20 + 4 * k;
        let point = |k: u32| points.wrapping_add(0x30 * k);
        let query = load_vec(e, points + 0xc0);
        e.mem.set_u32(maximum_at, store_float(0.0));
        let start = x87_load32(e.mem.u32(START_MINIMUM));
        e.mem.set_u32(minimum_at, store_float(start));
        for k in 0..5 {
            e.mem.set_u32(flag_at(k), 0);
        }
        let mut farthest = 0u32;
        let mut nearest = 0u32;
        for k in 0..4 {
            let difference = subps(query, load_vec(e, point(k)));
            let total = squared_length(difference);
            let distance = x87_load32(total[0].to_bits());
            e.mem.set_u32(distance_at(k), store_float(distance));
            if st0_below(x87_load32(e.mem.u32(maximum_at)), distance) {
                e.mem.set_u32(maximum_at, store_float(distance));
                farthest = k;
            }
            if st0_above(x87_load32(e.mem.u32(minimum_at)), distance) {
                e.mem.set_u32(minimum_at, store_float(distance));
                nearest = k;
            }
        }
        let depth = x87_load32(e.mem.u32(points + 0xdc));
        let depth_difference = rounded(depth - x87_m32(e.mem.u32(point(nearest) + 0x1c)));
        e.mem.set_u32(flag_at(farthest), 1);
        e.mem.set_u32(scratch_at, store_float(depth_difference));
        let anchor = point(farthest);
        let scaled = rounded(x87_load32(e.mem.u32(maximum_at)) * e.mem.f64(GROWTH));
        e.mem.set_u32(maximum_at, store_float(scaled));
        let mut second = 4u32;
        for k in 0..5 {
            if e.mem.u32(flag_at(k)) == 0 {
                let difference = subps(load_vec(e, anchor), load_vec(e, point(k)));
                let distance = x87_load32(squared_length(difference)[0].to_bits());
                if st0_below(x87_load32(e.mem.u32(maximum_at)), distance) {
                    e.mem.set_u32(maximum_at, store_float(distance));
                    second = k;
                }
            }
        }
        let anchor_vec = load_vec(e, anchor);
        e.mem.set_u32(maximum_at, store_float(0.0));
        let second_vec = load_vec(e, point(second));
        e.mem.set_u32(flag_at(second), 1);
        let edge = subps(anchor_vec, second_vec);
        let mut third = 0u32;
        for k in 0..5 {
            if e.mem.u32(flag_at(k)) == 0 {
                let offset = subps(load_vec(e, point(k)), anchor_vec);
                let first_product = mulps(shufps(offset, offset, 0xc9), shufps(edge, edge, 0xd2));
                let second_product = mulps(shufps(offset, offset, 0xd2), shufps(edge, edge, 0xc9));
                let cross = subps(first_product, second_product);
                let distance = x87_load32(squared_length(cross)[0].to_bits());
                if st0_below(x87_load32(e.mem.u32(maximum_at)), distance) {
                    e.mem.set_u32(maximum_at, store_float(distance));
                    third = k;
                }
            }
        }
        e.mem.set_u32(flag_at(third), 1);
        e.mem.set_u32(maximum_at, store_float(0.0));
        let third_at = point(third);
        let mut fourth = 0u32;
        for k in 0..5 {
            if e.mem.u32(flag_at(k)) == 0 {
                let difference = subps(load_vec(e, third_at), load_vec(e, point(k)));
                let distance = x87_load32(squared_length(difference)[0].to_bits());
                if st0_below(x87_load32(e.mem.u32(maximum_at)), distance) {
                    e.mem.set_u32(maximum_at, store_float(distance));
                    fourth = k;
                }
            }
        }
        e.mem.set_u32(flag_at(fourth), 1);
        let first_unflagged =
            |e: &Engine| (0..5).find(|k| e.mem.u32(flag_at(*k)) == 0).unwrap_or(0);
        if e.mem.u32(flag_at(4)) != 0 {
            return first_unflagged(e);
        }
        let depth_gap = x87_load32(e.mem.u32(scratch_at));
        if !st0_below(depth_gap, 0.0) {
            return first_unflagged(e);
        }
        let minimum = x87_load32(e.mem.u32(minimum_at));
        let limit = rounded(depth_gap * rounded(depth_gap * e.mem.f64(SQUARE_LIMIT)));
        if !st0_below(minimum, limit) {
            return first_unflagged(e);
        }
        e.mem
            .set_u32(maximum_at, x87_quiet_bits(e.mem.u32(START_RATIO)));
        let mut answer = 4u32;
        let reference = rounded(depth);
        let epsilon = e.mem.f64(EPSILON);
        for k in 0..4u32 {
            let other = x87_load32(e.mem.u32(point(k) + 0x1c));
            let gap = rounded(rounded(other - reference));
            let square = rounded(rounded(gap * gap));
            let bound = if k == 3 {
                rounded(rounded(epsilon + x87_m32(store_float(square))))
            } else {
                rounded(rounded(square + epsilon))
            };
            let distance = x87_load32(e.mem.u32(distance_at(k)));
            let product = if k == 0 {
                rounded(e.mem.f64(RATIO) * distance)
            } else {
                rounded(distance * x87_m32(e.mem.u32(maximum_at)))
            };
            if st0_below(product, bound) {
                answer = k;
                if k != 3 {
                    let quotient = rounded(bound / rounded(distance + epsilon));
                    e.mem.set_u32(maximum_at, store_float(quotient));
                }
            }
        }
        answer
    })
}
fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
