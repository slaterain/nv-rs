use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
        e.mem.u32(address.wrapping_add(12)),
    ]
}
type Lanes = [u32; 4];
fn mulps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_mul(dest[lane], source[lane]))
}
fn sse_mul(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a * b)
}
fn sse_lane(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
// Typed from 00d679c0
pub fn finds_the_largest_component_and_adds_3_when_it_is_positive(
    e: &mut Engine,
    vector: Ptr,
) -> i32 {
    let lanes = load_lanes(e, vector.addr());
    let squares = mulps(lanes, lanes);
    let mask = load_lanes(e, ABS_MASK);
    let value = |lane: usize| x87_load32(squares[lane] & mask[lane]);
    let (a, b, c) = (value(0), value(1), value(2));
    // `x` is not above `y` (the `FCOM` flags C0 or C3: below, equal or unordered).
    let not_above = |x: f64, y: f64| x <= y || x.is_nan() || y.is_nan();
    let index: u32 = if not_above(b, a) {
        if not_above(c, a) {
            0
        } else {
            2
        }
    } else if not_above(c, b) {
        1
    } else {
        2
    };
    let component = e.mem.u32(vector.addr().wrapping_add(index.wrapping_mul(4)));
    if 0.0 < x87_m32(component) {
        (index + 3) as i32
    } else {
        index as i32
    }
}
