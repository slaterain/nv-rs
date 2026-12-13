use engine_core::x87::rsqrt_estimate;
fn stored(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}
use engine_core::prelude::*;

fn mark(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(0x0126_835c);
    let s = e.call(0x00fd_f044, &args![slot]).u32();
    let cursor = e.mem.u32(s + 4);
    if cursor < e.mem.u32(s + 12) {
        let tick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|t| u32::try_from(t.as_nanos() & u128::from(u32::MAX)).unwrap())
            .unwrap_or_default();
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, tick);
        e.mem.set_u32(s + 4, cursor + 12);
    }
}
fn plane(e: &mut Engine, shape: u32, x: u32, z: u32, split: bool, upper: bool) -> [f32; 3] {
    let mut h = |i: u32, j: u32| stored(e.vcall(shape, 52, &[x + i, z + j]).st0);
    if split {
        let a = h(0, 0);
        let b = h(1, 1);
        if upper {
            let c = h(1, 0);
            [a, c - a, b - c]
        } else {
            let c = h(0, 1);
            [a, b - c, c - a]
        }
    } else {
        let a = h(1, 0);
        let b = h(0, 1);
        if upper {
            let c = h(1, 1);
            [a + b - c, c - b, c - a]
        } else {
            let c = h(0, 0);
            [c, a - c, b - c]
        }
    }
}
// Typed from 00d24b50
pub fn cast(
    e: &mut Engine,
    this: Ptr,
    ray: Ptr,
    extra: u32,
    flag: u8,
    fraction: f32,
    collector: Ptr,
) {
    mark(e, 0x010c_e35c);
    e.with_stack(0x200, |e, block| {
        let f = block.addr() + 64;
        let shape = this.addr();
        let p = ray.addr();
        let hit = f + 192;
        let scale = [0, 4, 8, 12].map(|i| e.mem.f32(shape + 48 + i));
        let start = [0, 1, 2]
            .map(|i| scale[i] * e.mem.f32(p + 4 * u32::try_from(i).expect("bounded index")));
        let delta = [0, 1, 2].map(|i| {
            scale[i]
                * e.mem
                    .f32(p + 16 + 4 * u32::try_from(i).expect("bounded index"))
                - start[i]
        });
        e.vcall(shape, 56, &[f + 19]);
        let vertical = delta[0] == 0. && delta[2] == 0.;
        let mut split = e.mem.u8(f + 19) != 0;
        let width = e.mem.i32(shape + 16) - 1;
        let depth = e.mem.i32(shape + 20) - 1;
        let mut times = vec![0., 1.];
        let mut boundaries = |a: f32, d: f32, lo: i32, hi: i32| {
            if d != 0. {
                for i in lo..=hi {
                    let t = (i as f32 - a) / d;
                    if t > 0. && t < 1. {
                        times.push(t);
                    }
                }
            }
        };
        boundaries(start[0], delta[0], 0, width);
        boundaries(start[2], delta[2], 0, depth);
        let sign = if split { -1. } else { 1. };
        boundaries(
            start[0] + sign * start[2],
            delta[0] + sign * delta[2],
            -depth,
            width + depth,
        );
        times.sort_by(f32::total_cmp);
        times.dedup();
        let mut allow = flag != 0;
        for pair in times.windows(2) {
            let t = pair[0];
            let end = pair[1];
            let mid = (t + end) * 0.5;
            if t >= e.mem.f32(collector.addr() + 4) {
                break;
            }
            let u = start[0] + mid * delta[0];
            let v = start[2] + mid * delta[2];
            let x = engine_core::x87::fistp_chop(f64::from(u.floor()));
            let z = engine_core::x87::fistp_chop(f64::from(v.floor()));
            if x < 0 || x >= width || z < 0 || z >= depth {
                continue;
            }
            if vertical {
                e.vcall(shape, 56, &[f + 31]);
                split = e.mem.u8(f + 31) != 0;
            }
            let upper = if split {
                u - x as f32 > v - z as f32
            } else {
                u - x as f32 + v - z as f32 > 1.
            };
            let [h, sx, sz] = plane(
                e,
                shape,
                u32::try_from(x).expect("nonnegative cell"),
                u32::try_from(z).expect("nonnegative cell"),
                split,
                upper,
            );
            let separation = |time: f32| {
                start[1] + time * delta[1]
                    - (h + (start[0] + time * delta[0] - x as f32) * sx
                        + (start[2] + time * delta[2] - z as f32) * sz)
            };
            let a = separation(t);
            let b = separation(end);
            let when = if a >= 0. && b < 0. {
                t + (end - t) * a / (a - b)
            } else if allow && a < 0. && a - b > fraction * (end - t) {
                t
            } else {
                continue;
            };
            if when >= e.mem.f32(collector.addr() + 4) {
                continue;
            }
            let normal = [-sx * scale[0], scale[1], -sz * scale[2], scale[3]];
            let [nx, ny, nz, _] = normal;
            let len = nz * nz + (ny * ny + nx * nx);
            let r = rsqrt_estimate(len);
            let inv = if len == 0. {
                0.
            } else {
                0.5 * r * (3. - len * r * r)
            };
            for (i, n) in normal.into_iter().enumerate() {
                e.mem
                    .set_f32(hit + 4 * u32::try_from(i).expect("bounded index"), n * inv);
            }
            e.mem.set_f32(hit + 16, when);
            e.mem.set_u32(
                hit + 20,
                ((u32::try_from(z).expect("nonnegative cell")) << 16)
                    + 2 * u32::try_from(x).expect("nonnegative cell")
                    + u32::from(upper),
            );
            e.mem.set_u32(hit + 32, u32::MAX);
            e.mem.set_u32(hit + 64, 0);
            e.vcall(collector.addr(), 0, &[extra, hit]);
            allow = false;
        }
    });
    mark(e, 0x010c_41f8);
}
