use engine_core::prelude::*;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
// Typed from 00d1bad0
pub fn is_zero_inside_and_the_squared_distance_outside(
    e: &mut Engine,
    aabb: u32,
    point: u32,
) -> f32 {
    let p = lanes(e, point);
    let minimum = lanes(e, aabb);
    let maximum = lanes(e, aabb.wrapping_add(0x10));
    if (0..3).all(|lane| minimum[lane] <= p[lane] && p[lane] <= maximum[lane]) {
        return 0.0;
    }
    let squares = [0usize, 1, 2, 3].map(|lane| {
        let clamped = maxps(minps(p[lane], maximum[lane]), minimum[lane]);
        let delta = clamped - p[lane];
        delta * delta
    });
    let low_pair = squares[1] + squares[0];
    x87_quiet(squares[2] + low_pair)
}
