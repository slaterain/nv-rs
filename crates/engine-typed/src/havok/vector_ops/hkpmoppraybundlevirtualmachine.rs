use engine_core::prelude::*;
const SIGN_BITS: u32 = 0x010c_44d0;
fn ld(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .u32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}
fn refined_reciprocal(d: Lanes) -> Lanes {
    let r = rcpps(d);
    let correction = mulps(mulps(r, d), r);
    subps(addps(r, r), correction)
}
fn st(e: &mut Engine, address: u32, v: Lanes) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x - y)
}
fn xorps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] ^ b[i])
}
type Lanes = [u32; 4];
fn addps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x + y)
}
fn lanewise(a: Lanes, b: Lanes, f: impl Fn(f32, f32) -> f32) -> Lanes {
    std::array::from_fn(|i| f(f32::from_bits(a[i]), f32::from_bits(b[i])).to_bits())
}
fn rcpps(v: Lanes) -> Lanes {
    std::array::from_fn(|i| rcp_estimate(f32::from_bits(v[i])).to_bits())
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
// Typed from 00dd2fd0
pub fn reciprocal_pair_gives_the_fractions(e: &mut Engine, a: u32, out: u32, b: u32, result: u32) {
    let b_vec = ld(e, b);
    let a_vec = ld(e, a);
    let r = refined_reciprocal(subps(b_vec, a_vec));
    st(e, result, mulps(b_vec, r));
    let a_again = ld(e, a);
    let product = mulps(a_again, r);
    st(e, out, product);
    let sign = ld(e, SIGN_BITS);
    st(e, out, xorps(product, sign));
}
