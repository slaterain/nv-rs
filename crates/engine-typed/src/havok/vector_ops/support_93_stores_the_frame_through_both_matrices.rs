use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
fn cross(a: Lanes, b: Lanes) -> Lanes {
    let minuend = mul(zxy(b), yzx(a));
    let subtrahend = mul(yzx(b), zxy(a));
    engine_core::sse::subps(minuend, subtrahend)
}
fn lanes(e: &Engine, at: u32) -> Lanes {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn normalised(e: &Engine, v: Lanes) -> Lanes {
    let zero = e.mem.f32(ZERO_F32);
    let three = e.mem.f32(THREE_F32);
    let half = e.mem.f32(HALF_F32);
    let scale = normalising_scale(sum_of_three(mul(v, v)), zero, half, three);
    mul([scale; 4], v)
}
fn packed_rows(e: &Engine, at: u32) -> [Lanes; 3] {
    let r0 = lanes(e, at);
    let r1 = lanes(e, at + 0x10);
    let r2 = lanes(e, at + 0x20);
    [
        [r0[0], r1[0], r2[0], r2[1]],
        [r0[1], r1[1], r2[1], r2[3]],
        [r0[2], r1[2], r2[2], r2[3]],
    ]
}
fn store(e: &mut Engine, at: u32, value: Lanes) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(u32::try_from(lane).expect("index fits in a game word") * 4),
            word.to_bits(),
        );
    }
}
fn transformed(v: Lanes, packed: [Lanes; 3]) -> Lanes {
    let by_y = mul([v[1]; 4], packed[1]);
    let by_x = mul([v[0]; 4], packed[0]);
    let by_z = mul([v[2]; 4], packed[2]);
    engine_core::sse::addps(engine_core::sse::addps(by_y, by_x), by_z)
}
const HALF_F32: u32 = 0x0101_6248;
type Lanes = [f32; 4];
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn sum_of_three(v: Lanes) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
fn yzx(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
// Typed from 00d4f3d0
pub fn stores_the_frame_through_both_matrices(
    e: &mut Engine,
    this: Ptr,
    first_matrix: u32,
    second_matrix: u32,
    first: u32,
    second: u32,
) {
    let me = this.addr();
    let ua = normalised(e, lanes(e, first));
    let ub = normalised(e, lanes(e, second));
    let c = cross(ua, ub);
    let packed = packed_rows(e, first_matrix);
    for (index, v) in [ua, ub, c].into_iter().enumerate() {
        let moved = transformed(v, packed);
        store(
            e,
            me + 0x20 + u32::try_from(index).expect("index fits in a game word") * 0x10,
            moved,
        );
    }
    let packed = packed_rows(e, second_matrix);
    for (index, v) in [ua, ub, c].into_iter().enumerate() {
        let moved = transformed(v, packed);
        store(
            e,
            me + 0x50 + u32::try_from(index).expect("index fits in a game word") * 0x10,
            moved,
        );
    }
}

// Typed from 00d4f5d0
pub fn stores_two_normalised_pairs_and_their_cross_products(
    e: &mut Engine,
    this: Ptr,
    copy_a: u32,
    copy_b: u32,
    direct_a: u32,
    direct_b: u32,
) {
    let me = this.addr();
    let first = normalised(e, lanes(e, direct_a));
    store(e, me + 0x20, first);
    let raw = lanes(e, copy_a);
    store(e, me + 0x30, raw);
    let second = normalised(e, lanes(e, me + 0x30));
    store(e, me + 0x30, second);
    let first = lanes(e, me + 0x20);
    let second = lanes(e, me + 0x30);
    store(e, me + 0x40, cross(first, second));
    let third = normalised(e, lanes(e, direct_b));
    store(e, me + 0x50, third);
    let raw = lanes(e, copy_b);
    store(e, me + 0x60, raw);
    let fourth = normalised(e, lanes(e, me + 0x60));
    store(e, me + 0x60, fourth);
    let third = lanes(e, me + 0x50);
    let fourth = lanes(e, me + 0x60);
    store(e, me + 0x70, cross(third, fourth));
}
