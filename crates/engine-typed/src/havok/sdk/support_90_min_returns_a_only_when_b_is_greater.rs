use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;
const SIGN_MASK: u32 = 0x010c_44d0;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mask_lanes(e: &Engine, mask_addr: u32, value: Lanes, xor: bool) -> Lanes {
    std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(mask_addr + 4 * u32::try_from(lane).expect("index fits in a game word"));
        let bits = value[lane].to_bits();
        f32::from_bits(if xor { bits ^ mask } else { bits & mask })
    })
}
fn mul_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
type Lanes = [f32; 4];
// Typed from 00c9e0f0
pub fn min_returns_a_only_when_b_is_greater(_e: &mut Engine, a: f32, b: f32) -> f32 {
    if b > a {
        x87_quiet(a)
    } else {
        x87_quiet(b)
    }
}

// Typed from 00c9e120
pub fn aabb_of_a_transformed_box_spreads_around_the_translation(
    e: &mut Engine,
    transform: Ptr,
    half_extents: Ptr,
    margin: f32,
    out: Ptr,
) {
    let base = transform.addr();
    let v = load_lanes(e, half_extents.addr());
    let (c0, c1, c2) = (
        load_lanes(e, base),
        load_lanes(e, base + 0x10),
        load_lanes(e, base + 0x20),
    );
    let by_y = mask_lanes(e, ABS_MASK, mul_lanes([v[1]; 4], c1), false);
    let by_x = mask_lanes(e, ABS_MASK, mul_lanes([v[0]; 4], c0), false);
    let first = add_lanes(by_y, by_x);
    let by_z = mask_lanes(e, ABS_MASK, mul_lanes([v[2]; 4], c2), false);
    let second = add_lanes(by_z, [margin; 4]);
    let extent = add_lanes(first, second);
    let translation = load_lanes(e, base + 0x30);
    let low = add_lanes(mask_lanes(e, SIGN_MASK, extent, true), translation);
    let high = add_lanes(translation, extent);
    for lane in 0..4 {
        e.mem.set_f32(
            out.addr() + 4 * u32::try_from(lane).expect("index fits in a game word") + 0x10,
            high[lane],
        );
        e.mem.set_f32(
            out.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
            low[lane],
        );
    }
}
