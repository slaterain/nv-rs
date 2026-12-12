use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, at: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn maxps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] > b[i] { a[i] } else { b[i] })
}
fn minps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] < b[i] { a[i] } else { b[i] })
}
fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00e3c800
pub fn hkp_multi_ray_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    _unused_2: u32,
    aabb: Ptr,
) {
    let t = this.addr();
    let count = e.mem.u32(t + 0x14) as i32;
    e.with_stack(0x260, |e, frame| {
        let array = frame.addr() + 0x50;
        e.mem.set_u32(array, frame.addr() + 0x60);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0010);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count >= doubled { count } else { doubled };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    0x20u32 as i32
                )
            );
        }
        let m = transform.addr();
        let columns = [0, 4, 8, 12].map(|first| load_vec(e, m + 4 * first));
        let mut index = count.wrapping_mul(2).wrapping_sub(1);
        e.mem.set_u32(array + 4, count as u32);
        let mut to = e.mem.u32(array).wrapping_add(index.wrapping_shl(4) as u32);
        let mut from = e
            .mem
            .u32(t + 0x10)
            .wrapping_add(index.wrapping_shl(4) as u32);
        loop {
            let [x, y, z, _] = load_vec(e, from);
            let point: Vec4 = std::array::from_fn(|lane| {
                (y * columns[1][lane] + x * columns[0][lane])
                    + (z * columns[2][lane] + columns[3][lane])
            });
            store_vec(e, to, point);
            index = index.wrapping_sub(1);
            from = from.wrapping_sub(0x10);
            to = to.wrapping_sub(0x10);
            if index < 0 {
                break;
            }
        }
        let start_of = |e: &Engine, at: u32| [f32::from_bits(e.mem.u32(at)); 4];
        let mut minimum = start_of(e, BOX_MINIMUM_START);
        let mut maximum = start_of(e, BOX_MAXIMUM_START);
        let mut remaining = e.mem.u32(array + 4) as i32;
        let mut at = e.mem.u32(array);
        if remaining > 0 {
            loop {
                let second = load_vec(e, at + 0x10);
                let first = load_vec(e, at);
                at = at.wrapping_add(0x20);
                remaining -= 1;
                minimum = minps(minimum, second);
                maximum = maxps(maximum, second);
                minimum = minps(minimum, first);
                maximum = maxps(maximum, first);
                if remaining == 0 {
                    break;
                }
            }
        }
        store_vec(e, aabb.addr(), minimum);
        store_vec(e, aabb.addr() + 0x10, maximum);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity_word = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity_word & 0x3fff_ffff) << 5],
            );
        }
    });
}
