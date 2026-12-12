use engine_core::prelude::*;
type Lanes = [u32; 4];
const ONES: u32 = 0x010c_7170;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x + y)
}
fn andnps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| !a[i] & b[i])
}
fn andps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] & b[i])
}
fn cmpleps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| {
        if f32::from_bits(a[i]) <= f32::from_bits(b[i]) {
            u32::MAX
        } else {
            0
        }
    })
}
fn cmpltps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| {
        if f32::from_bits(a[i]) < f32::from_bits(b[i]) {
            u32::MAX
        } else {
            0
        }
    })
}
fn ld(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .u32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn movmskps(v: Lanes) -> u32 {
    (0..4).fold(0, |mask, i| mask | ((v[i] >> 31) << i))
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}
fn orps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] | b[i])
}
fn shufps(v: Lanes, imm: u32) -> Lanes {
    std::array::from_fn(|i| v[((imm >> (2 * i)) & 3) as usize])
}
fn lanewise(a: Lanes, b: Lanes, f: impl Fn(f32, f32) -> f32) -> Lanes {
    std::array::from_fn(|i| f(f32::from_bits(a[i]), f32::from_bits(b[i])).to_bits())
}
// Typed from 00dd3120
pub fn ascending_count_needs_half_of_the_active_rays(
    e: &mut Engine,
    starts: u32,
    mask: u32,
    ends: u32,
) -> u32 {
    let m = ld(e, mask);
    let ends_vec = ld(e, ends);
    let one = ld(e, ONES);
    let starts_vec = ld(e, starts);
    let below = andps(cmpltps(starts_vec, ends_vec), m);
    let zero = [0u32; 4];
    let weight = |v: Lanes| mulps(orps(andnps(v, zero), andps(v, one)), one);
    // Sum the four lanes with the two shuffle-and-add_lanes steps of the code.
    let sum_all = {
        let w = weight(m);
        let pairs = addps(shufps(w, 0x4e), w);
        addps(shufps(pairs, 0xb1), pairs)
    };
    let sum_below = {
        let w = weight(below);
        let pairs = addps(shufps(w, 0x4e), w);
        addps(shufps(pairs, 0xb1), pairs)
    };
    let all = shufps(sum_all, 0);
    let twice_below = {
        let v = shufps(sum_below, 0);
        addps(v, v)
    };
    movmskps(cmpleps(all, twice_below))
}
