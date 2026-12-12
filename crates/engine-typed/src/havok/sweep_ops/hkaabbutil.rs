use engine_core::prelude::*;
fn keep_three_lanes(e: &Engine, value: [f32; 4]) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| {
        f32::from_bits(
            value[i].to_bits()
                & e.mem.u32(
                    KEEP_THREE_LANES + 4 * u32::try_from(i).expect("index fits in a game word"),
                ),
        )
    })
}
fn max_lanes(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| if dst[i] > src[i] { dst[i] } else { src[i] })
}
fn min_lanes(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| if dst[i] < src[i] { dst[i] } else { src[i] })
}
fn point_through_x87(e: &Engine, at: u32) -> [f32; 4] {
    [
        x87_quiet(e.mem.f32(at)),
        x87_quiet(e.mem.f32(at + 4)),
        x87_quiet(e.mem.f32(at + 8)),
        0.0,
    ]
}
fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
const KEEP_THREE_LANES: u32 = 0x010c_4c10;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn store_empty_bounds(e: &mut Engine, out: u32) {
    let low = e.mem.f32(BOUNDS_START_MIN);
    let high = e.mem.f32(BOUNDS_START_MAX);
    set_lanes(e, out, [low; 4]);
    set_lanes(e, out + 0x10, [high; 4]);
}
const BOUNDS_START_MAX: u32 = 0x0104_e148;
const BOUNDS_START_MIN: u32 = 0x0104_da48;
// Typed from 00cbeaf0
pub fn hk_aabb_util_calc_aabb(e: &mut Engine, points: Ptr, count: i32, stride: i32, out: Ptr) {
    let first = point_through_x87(e, points.addr());
    let mut low = first;
    let mut high = first;
    if count > 1 {
        // The exe walks a pointer at the third float of the next point.
        let mut at = points.addr().wrapping_add(stride as u32).wrapping_add(8);
        let mut remaining = count - 1;
        loop {
            let next = point_through_x87(e, at.wrapping_sub(8));
            at = at.wrapping_add(stride as u32);
            remaining -= 1;
            low = min_lanes(low, next);
            high = max_lanes(high, next);
            if remaining == 0 {
                break;
            }
        }
    }
    let low = keep_three_lanes(e, low);
    let high = keep_three_lanes(e, high);
    set_lanes(e, out.addr(), low);
    set_lanes(e, out.addr() + 0x10, high);
}

// Typed from 00cbeb70
pub fn hk_aabb_util_calc_aabb_ov2(e: &mut Engine, vectors: Ptr, count: i32, out: Ptr) {
    if count == 0 {
        store_empty_bounds(e, out.addr());
        return;
    }
    let first = lanes(e, vectors.addr());
    let mut low = first;
    let mut high = first;
    if count > 1 {
        let mut at = vectors.addr().wrapping_add(0x10);
        let mut remaining = count - 1;
        loop {
            let next = lanes(e, at);
            at = at.wrapping_add(0x10);
            remaining -= 1;
            low = min_lanes(low, next);
            high = max_lanes(high, next);
            if remaining == 0 {
                break;
            }
        }
    }
    let low = keep_three_lanes(e, low);
    let high = keep_three_lanes(e, high);
    set_lanes(e, out.addr(), low);
    set_lanes(e, out.addr() + 0x10, high);
}

// Typed from 00cbebf0
pub fn bounds_of_pointed_to_vectors_for_no_vectors(
    e: &mut Engine,
    pointers: Ptr,
    count: i32,
    out: Ptr,
) {
    let out = out.addr();
    if count == 0 {
        store_empty_bounds(e, out);
        return;
    }
    let first = e.mem.u32(pointers.addr());
    let first_vector = lanes(e, first);
    set_lanes(e, out, first_vector);
    set_lanes(e, out + 0x10, first_vector);
    if count > 1 {
        let mut index = 1i32;
        loop {
            let pointer = e.mem.u32(pointers.addr().wrapping_add(4 * index as u32));
            let new_low = lanes(e, pointer);
            let current_low = lanes(e, out);
            let low = min_lanes(new_low, current_low);
            let current_high = lanes(e, out + 0x10);
            set_lanes(e, out, low);
            let pointer = e.mem.u32(pointers.addr().wrapping_add(4 * index as u32));
            let new_high = lanes(e, pointer);
            index += 1;
            let high = max_lanes(new_high, current_high);
            set_lanes(e, out + 0x10, high);
            if index >= count {
                break;
            }
        }
    }
    e.mem.set_f32(out + 0xc, 0.0);
    e.mem.set_f32(out + 0x1c, 0.0);
}
