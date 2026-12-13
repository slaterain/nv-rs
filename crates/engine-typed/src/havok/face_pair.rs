use engine_core::x87::rsqrt_estimate;
fn stored(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}
use engine_core::prelude::*;

// Typed from 00e2d6c0
pub fn closest_pair(e: &mut Engine, a: u32, b: u32, out: u32, first: u32, second: u32) {
    let mut best = e.mem.f32(0x0104_da48);
    let eps = e.mem.f32(0x0104_da4c);
    let mut weights = [0.; 2];
    for i in (0..e.mem.i32(a + 16)).rev() {
        let p = a + 0xf70 + i as u32 * 80;
        let x = f64::from(e.mem.f32(p + 64));
        if x * x > f64::from(best) {
            continue;
        }
        for j in (1..e.mem.i32(b + 16)).rev() {
            let q = b + 0xf70 + j as u32 * 80;
            let y = f64::from(e.mem.f32(q + 64));
            if y * y > f64::from(best) {
                continue;
            }
            let product = |k: u32| e.mem.f32(p + k) * e.mem.f32(q + k);
            let dot = product(8) + (product(4) + product(0));
            if dot < e.mem.f32(0x0102_295c) {
                continue;
            }
            let cos = f64::from(dot);
            let u = stored(x - cos * y);
            let v = stored(y - cos * x);
            let (w, score) = match (u > eps, v > eps) {
                (true, true) => {
                    let flip = v > u;
                    let ratio = f64::from(if flip { u / v } else { v / u });
                    let den = 1. + ratio;
                    let big = stored(1. / den);
                    let small = stored(ratio * f64::from(big));
                    let w = if flip { [small, big] } else { [big, small] };
                    let norm = 1. + 2. * ratio * cos + ratio * ratio;
                    let separation = if flip { y + ratio * x } else { x + ratio * y };
                    (w, stored(separation * separation / norm))
                }
                (true, false) => ([1., 0.], stored(x * x)),
                (false, true) => ([0., 1.], stored(y * y)),
                _ => ([0.5, 0.5], stored(-x * x)),
            };
            if score < best {
                best = score;
                weights = w;
                e.mem.set_u32(first, p);
                e.mem.set_u32(second, q);
            }
        }
    }
    let p = e.mem.u32(first);
    let q = e.mem.u32(second);
    let [x, y, z] =
        [0, 4, 8].map(|k| weights[0] * e.mem.f32(p + k) + weights[1] * e.mem.f32(q + k));
    let len = z * z + (y * y + x * x);
    let est = rsqrt_estimate(len);
    let scale = if len == 0. {
        0.
    } else {
        0.5 * est * (3. - len * est * est)
    };
    for (k, v) in [x, y, z].into_iter().enumerate() {
        e.mem.set_f32(
            out + 4 * u32::try_from(k).expect("bounded index"),
            v * scale,
        );
    }
    let dist = e.call(0x00ec_6040, &args![f64::from(best.max(0.))]).f64();
    e.mem.set_f32(out + 12, stored(dist));
}
