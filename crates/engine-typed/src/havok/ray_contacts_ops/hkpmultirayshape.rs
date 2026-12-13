use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const VTABLE: u32 = 0x010e_222c;
type Vec4 = [f32; 4];
const ZERO: u32 = 0x0101_1d78;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_vec(e: &Engine, at: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00e3c680
pub fn initialize_ray_shape(e: &mut Engine, this: Ptr, rays: Ptr, count: i32, scale: f32) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0x18);
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x14, 0);
    e.mem.set_u32(t + 0x18, 0x8000_0000);
    e.mem
        .set_u32(t + 0x1c, crate::havok::quiet_bits(scale.to_bits()));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let old_size = e.mem.u32(t + 0x14);
    let capacity = (e.mem.u32(t + 0x18) & 0x3fff_ffff) as i32;
    let needed = (old_size as i32).wrapping_add(count);
    if capacity < needed {
        let doubled = capacity.wrapping_mul(2);
        let wanted = if needed < doubled { doubled } else { needed };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(t + 0x10),
                wanted,
                0x20u32 as i32
            )
        );
    }
    let new_size = e.mem.u32(t + 0x14).wrapping_add(count as u32);
    e.mem.set_u32(t + 0x14, new_size);
    let mut out = old_size.wrapping_shl(5).wrapping_add(e.mem.u32(t + 0x10));
    let mut src = rays.addr();
    for _ in 0..count.max(0) {
        let zero = e.mem.f32(ZERO);
        let three = e.mem.f32(THREE);
        let half = e.mem.f32(HALF);
        copy_vec(e, src, out);
        copy_vec(e, src + 0x10, out + 0x10);
        let start = load_vec(e, out);
        let end = load_vec(e, out + 0x10);
        let diff: Vec4 = std::array::from_fn(|lane| end[lane] - start[lane]);
        let squares = diff.map(|d| d * d);
        let length_squared = squares[2] + (squares[1] + squares[0]);
        e.mem
            .set_f32(out + 0xc, crate::havok::quiet(length_squared.sqrt()));
        let estimate = rsqrt_estimate(length_squared);
        let step = half * estimate * (three - length_squared * estimate * estimate);
        let factor = if length_squared == zero { 0.0 } else { step };
        let stored_scale = e.mem.f32(t + 0x1c);
        let moved: Vec4 =
            std::array::from_fn(|lane| factor * diff[lane] * stored_scale + end[lane]);
        store_vec(e, out + 0x10, moved);
        out = out.wrapping_add(0x20);
        src = src.wrapping_add(0x20);
    }
    this
}
