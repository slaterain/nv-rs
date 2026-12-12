use engine_core::prelude::*;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
fn within(e: &Engine, a: Vec4, b: Vec4, epsilon: f32) -> [bool; 4] {
    let mask: [u32; 4] = std::array::from_fn(|lane| {
        e.mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let difference = sub_ps(a, b);
    std::array::from_fn(|lane| f32::from_bits(difference[lane].to_bits() & mask[lane]) <= epsilon)
}
const ABS_MASK: u32 = 0x0101_7d10;
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    })
}
type Vec4 = [f32; 4];
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_four(x: Vec4) -> f32 {
    (x[3] + x[1]) + (x[2] + x[0])
}
// Typed from 00ce5120
pub fn hk_qs_transform_is_approximately_equal(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    other: Ptr,
    epsilon: f32,
) -> Ptr {
    let first = within(
        e,
        load_vec(e, this.addr()),
        load_vec(e, other.addr()),
        epsilon,
    );
    let second = within(
        e,
        load_vec(e, this.addr() + 0x20),
        load_vec(e, other.addr() + 0x20),
        epsilon,
    );
    if !(first[..3].iter().all(|lane| *lane) && second[..3].iter().all(|lane| *lane)) {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let mut quaternion = load_vec(e, this.addr() + 0x10);
    let target = load_vec(e, other.addr() + 0x10);
    if sum_four(mul_ps(quaternion, target)) < 0.0 {
        let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
        quaternion = mul_ps([minus_one; 4], quaternion);
    }
    let close = within(e, quaternion, target, epsilon);
    e.mem
        .set_u8(out.addr(), u8::from(close.iter().all(|lane| *lane)));
    out
}
