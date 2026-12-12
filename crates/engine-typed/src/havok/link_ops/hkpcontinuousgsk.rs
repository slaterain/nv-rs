use engine_core::prelude::*;
const LOWER_FRACTION: u32 = 0x0101_ffa0;
const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;
const QUARTER: u32 = 0x0102_90b0;
const UPPER_FRACTION: u32 = 0x0106_b9e8;
const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
type Lanes = [u32; 4];
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00db4ca0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn collide_point_with_plane_final(
    e: &mut Engine,
    state: Ptr,
    plane: Ptr,
    point: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    _unused_1: u32,
    best: Ptr,
) -> f32 {
    let plane = plane.addr();
    let best = best.addr();
    let (mut a, mut b, mut c, mut d) = (a, b, c, d);
    let mut fraction = x87_quiet_bits(a);
    let tolerance = store_float(rounded(
        x87_load32(e.mem.u32(plane + 0x10)) * e.mem.f64(QUARTER),
    ));
    for step in 0..10u32 {
        let target = x87_load32(e.mem.u32(plane));
        let near = x87_load32(c);
        if target >= near {
            break;
        }
        let span = store_float(rounded(x87_load32(d) - near));
        if -x87_load32(tolerance) < x87_load32(span) {
            break;
        }
        fraction = store_float(rounded(rounded(target - near) / x87_load32(span)));
        if step % 2 == 0 {
            let above_lower = x87_load32(fraction) > e.mem.f64(LOWER_FRACTION);
            if !above_lower {
                fraction = x87_quiet_bits(e.mem.u32(LOWER_FRACTION_FLOAT));
            }
            let below_upper = x87_load32(fraction) < e.mem.f64(UPPER_FRACTION);
            if !below_upper {
                fraction = x87_quiet_bits(e.mem.u32(UPPER_FRACTION_FLOAT));
            }
        }
        let weight = x87_load32(fraction);
        let from_start = rounded(rounded(1.0 - weight) * x87_load32(a));
        let from_end = rounded(weight * x87_load32(b));
        fraction = store_float(rounded(from_start + from_end));

        let distance = e.with_stack(0x130, |e, work| {
            let work = work.addr();
            e.call(0x00db_4b50, &args![state, x87_quiet_bits(fraction), work]);
            let position = load_lanes(e, work + 0xd0);
            let normal = load_lanes(e, work + 0xc0);
            let difference = lanes_op(load_lanes(e, point.addr()), position, sub);
            let product = lanes_op(difference, normal, mul);
            let high = sse(product[2], normal[3], add_lanes);
            let low = sse(product[1], product[0], add_lanes);
            sse(high, low, add_lanes)
        });
        let error = store_float(rounded(x87_load32(distance) - x87_load32(e.mem.u32(plane))));
        if x87_load32(tolerance) > x87_load32(error).abs() {
            break;
        }
        let reached = x87_load32(e.mem.u32(plane));
        let below = reached > x87_load32(distance);
        if below {
            b = x87_quiet_bits(fraction);
            d = x87_quiet_bits(distance);
        } else {
            a = x87_quiet_bits(fraction);
            c = x87_quiet_bits(distance);
        }
    }
    let current = x87_load32(e.mem.u32(best));
    if current > x87_load32(fraction) {
        let replaced = x87_quiet_bits(fraction);
        e.mem.set_u32(best, replaced);
        copy_vector(e, point.addr(), best + 0x10);
        f32::from_bits(replaced)
    } else {
        f32::from_bits(store_float(current))
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
