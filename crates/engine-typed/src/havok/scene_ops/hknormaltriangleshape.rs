use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00d212d0
pub fn hk_normal_triangle_shape_cast_ray(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    third: u32,
) -> Ptr {
    let lane = |e: &Engine, base: u32, i: u32| e.mem.f32(base + 4 * i);
    let ray = [0, 1, 2].map(|i| lane(e, input.addr() + 0x10, i) - lane(e, input.addr(), i));
    let squares = ray.map(|v| v * v);
    let sum = squares[2] + (squares[1] + squares[0]);
    let reciprocal = rsqrt_estimate(sum);
    let zero = e.mem.f32(ZERO);
    let is_zero = sum == zero;
    let three = e.mem.f32(THREE);
    let half = e.mem.f32(HALF);
    let refined = (half * reciprocal) * (three - (sum * reciprocal) * reciprocal);
    let factor = if is_zero { 0.0 } else { refined };
    let normal = [0, 1, 2].map(|i| lane(e, this.addr() + 0x60, i));
    let products = [0, 1, 2].map(|i| (factor * ray[i]) * normal[i]);
    let dot = products[2] + (products[1] + products[0]);
    let hit = if 0.0 > dot {
        e.with_stack(4, |e, local| {
            e.vcall(this.addr(), 0x20, &args![local, input, third]);
            e.mem.u8(local.addr()) != 0
        })
    } else {
        false
    };
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
