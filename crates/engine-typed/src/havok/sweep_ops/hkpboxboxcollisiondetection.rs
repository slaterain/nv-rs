use engine_core::prelude::*;
fn cmpltps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(if a[lane] < b[lane] { u32::MAX } else { 0 }))
}
fn movmskps(v: Vec4) -> u32 {
    lane_bits(v)
        .iter()
        .enumerate()
        .fold(0, |mask, (lane, bits)| mask | (bits >> 31) << lane)
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    v.map(f32::to_bits)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn feature_byte(mask: u32, flags: u32) -> u8 {
    (((mask & 7) << 4) | ((flags >> 0x1c) & 8)).to_le_bytes()[0]
}
// Typed from 00db0dc0
pub fn packs_signs_and_axes_of_both_vectors(
    e: &mut Engine,
    vector_b: Ptr,
    out: Ptr,
    vector_a: Ptr,
    axis_a: u32,
    axis_b: u32,
) {
    let mut a = load_vec(e, vector_a.addr());
    let mut b = load_vec(e, vector_b.addr());
    a[axis_a as usize] = 1.0;
    let negative_a = movmskps(cmpltps(a, [0.0; 4]));
    b[axis_b as usize] = 1.0;
    let negative_b = movmskps(cmpltps(b, [0.0; 4]));
    let first = (((negative_a.to_le_bytes()[0]) | 0xf8) << 4) | axis_a.to_le_bytes()[0];
    let second = (((!negative_b).to_le_bytes()[0] & 7) << 4).wrapping_add(axis_b.to_le_bytes()[0]);
    e.mem.set_u8(out.addr(), first);
    e.mem.set_u8(out.addr() + 1, second);
}

// Typed from 00db0e50
pub fn packs_sign_bits_and_the_side_flag(e: &mut Engine, vector: Ptr, flags: u32) -> u32 {
    let negative = movmskps(cmpltps(load_vec(e, vector.addr()), [0.0; 4]));
    u32::from(feature_byte(negative, flags))
}

// Typed from 00db1d90
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn runs_the_helper_for_the_four_side_combinations(
    e: &mut Engine,
    this: Ptr,
    manifold: Ptr,
    axis_a: u32,
    axis_b: u32,
    selector_a: u32,
    selector_b: u32,
    vector_a: Ptr,
    vector_b: Ptr,
    threshold: f32,
) {
    let mut a = load_vec(e, vector_a.addr());
    let mut b = load_vec(e, vector_b.addr());
    a[axis_a as usize] = 1.0;
    b[axis_b as usize] = 1.0;
    let negative_a = movmskps(cmpltps(a, [0.0; 4]));
    let negative_b = movmskps(cmpltps(b, [0.0; 4]));
    let first = (((negative_a.to_le_bytes()[0]) | 0xf8) << 4) | axis_a.to_le_bytes()[0];
    let second = (((!negative_b).to_le_bytes()[0] & 7) << 4).wrapping_add(axis_b.to_le_bytes()[0]);
    let side = |selector: u32| {
        if selector == 0 {
            0
        } else {
            u32::from(selector != 1) + 1
        }
    };
    let flip_a = (1u32 << (side(selector_a) + 4)).to_le_bytes()[0];
    let flip_b = (1u32 << (side(selector_b) + 4)).to_le_bytes()[0];
    let threshold = x87_quiet(threshold);
    e.with_stack(4, |e, entry| {
        let entry = entry.addr();
        e.mem.set_u32(entry, 0);
        e.mem.set_u8(entry, first);
        e.mem.set_u8(entry + 1, second);
        e.call(0x00db_1990, &args![this, manifold, entry, threshold]);
        let flipped = e.mem.u8(entry) ^ flip_a;
        e.mem.set_u8(entry, flipped);
        e.call(0x00db_1990, &args![this, manifold, entry, threshold]);
        let flipped = e.mem.u8(entry + 1) ^ flip_b;
        e.mem.set_u8(entry + 1, flipped);
        e.call(0x00db_1990, &args![this, manifold, entry, threshold]);
        let flipped = e.mem.u8(entry) ^ flip_a;
        e.mem.set_u8(entry, flipped);
        e.call(0x00db_1990, &args![this, manifold, entry, threshold]);
    });
}
