use crate::havok::{self, FAMILY};
use engine_core::x87::rsqrt_estimate;
use engine_core::{prelude::*, typed_call};
fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e))
}
fn read(e: &Engine, p: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|i| e.mem.f32(p + i))
}
fn dot(a: [f32; 4], b: [f32; 4]) -> f32 {
    (a[0] * b[0] + a[1] * b[1]) + (a[2] * b[2] + a[3] * b[3])
}
// Typed from 00e4f910
pub fn analyze(e: &mut Engine, block: u32, flags: u32, out: u32, report: u8) {
    e.with_stack(0x400, |e, frame| {
        let base = e.mem.u32(block);
        let n = e.mem.u32(block + 4);
        let m = e.mem.u32(block + 8);
        let r = router(e);
        let table = e.mem.u32(r);
        e.mem.set_u32(r, table + ((n * 48 + 127) & !127));
        router(e);
        let mut lo = [e.mem.f32(0x0104_da48); 4];
        let mut hi = [e.mem.f32(0x0104_e148); 4];
        for i in 0..n * m {
            let v = read(e, base + 48 * i);
            for k in 0..4 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        let mut cursor = out;
        for t in 0..n {
            let [absolute, relative, rotation, scale] = [12, 24, 36, 48].map(|off| e.mem.f32(e.mem.u32(block + off) + 4 * t));
            let omit_w = e.mem.u8(e.mem.u32(block + 60) + t) != 0;
            let mut avg = [[0.; 4]; 3];
            let mut min_w = f32::MAX;
            let mut max_w = f32::MIN;
            for i in 0..m {
                for (g, sum) in avg.iter_mut().enumerate() {
                    let v = read(e, base + (n * i + t) * 48 + u32::try_from(g).expect("bounded index") * 16);
                    if g == 1 {
                        min_w = min_w.min(v[3]);
                        max_w = max_w.max(v[3]);
                    }
                    let negative = g == 1 && dot(*sum, v) < 0.;
                    for k in 0..4 {
                        sum[k] += if negative { -v[k] } else { v[k] };
                    }
                }
            }
            let inv = 1. / m as f32;
            for g in [0, 2] {
                avg[g] = avg[g].map(|x| x * inv);
            }
            let norm = dot(avg[1], avg[1]);
            avg[1] = if norm <= e.mem.f32(0x0104_da4c) {
                [0., 0., 0., 1.]
            } else {
                let est = rsqrt_estimate(norm);
                let factor = 0.5 * est * (3. - norm * est * est);
                avg[1].map(|x| x * factor)
            };
            if omit_w {
                avg[1][3] = if min_w > 0.1 {
                    2.
                } else if max_w < -0.1 {
                    -2.
                } else {
                    avg[1][3]
                };
            }
            let mut bits = 0u16;
            for g in 0..3 {
                let width = if g == 1 { 4 } else { 3 };
                let id = match g {
                    0 => [0.; 4],
                    1 => [0., 0., 0., 1.],
                    _ => [1.; 4],
                };
                let tol = [absolute, rotation, scale][g];
                let within_tolerance = |k: usize, d: f32| {
                    let relative_ok = g == 0 && relative > 0. && d <= relative * (hi[k] - lo[k]);
                    if g == 0 && relative > 0. && absolute > 0. {
                        relative_ok && d <= absolute
                    } else {
                        relative_ok || (tol > 0. && d <= tol)
                    }
                };
                let mut mask = 0u32;
                for i in 0..m {
                    let v = read(e, base + (n * i + t) * 48 + 16 * u32::try_from(g).expect("bounded index"));
                    for k in 0..width {
                        if g == 1 && k == 3 && omit_w {
                            continue;
                        }
                        if !within_tolerance(k, (v[k] - avg[g][k]).abs()) {
                            mask |= 1 << k;
                        }
                    }
                }
                if g == 1 && omit_w && min_w < -0.1 && max_w > 0.1 {
                    mask = 15;
                }
                if mask != 0 {
                    bits |= u16::from(e.mem.u8(0x011b_e718 + mask)) << [5, 9, 12][g];
                } else if !(g == 1 && omit_w && avg[1][3].abs() == 2.) && (0..width).all(|k| within_tolerance(k, 2. * (avg[g][k] - id[k]).abs())) {
                    bits |= 2 << (2 * g);
                    avg[g] = id;
                } else {
                    bits |= 1 << (2 * g);
                }
                for (k, v) in avg[g].into_iter().enumerate() {
                    e.mem.set_f32(table + t * 48 + 16 * u32::try_from(g).expect("bounded index") + 4 * u32::try_from(k).expect("bounded index"), v);
                }
            }
            e.mem.set_u16(flags + 2 * t, bits);
            for (g, group) in avg.into_iter().enumerate() {
                if (bits >> (g * 2)) & 3 == 2 {
                    continue;
                }
                for (k, v) in group.into_iter().take(if g == 1 { 4 } else { 3 }).enumerate() {
                    if bits & (1 << ([8, 12, 15][g] - k)) == 0 {
                        e.mem.set_f32(cursor, v);
                        cursor += 4;
                    }
                }
            }
        }
        if report != 0 {
            let stats = frame.addr() + 0x338;
            for i in 0..14 {
                e.mem.set_u32(stats + i * 4, 0);
            }
            typed_call!(FAMILY, 0x00e4_ead0, crate::havok::link_ops::hkatrackanalysis::transform_statistics_derive_the_static_dofs(e, flags, n, stats));
            typed_call!(FAMILY, 0x00e4_e660, crate::havok::sdk::hkatrackanalysis::analysis_stats_display_report(e, Ptr::new(stats)));
        }
        let r = router(e);
        e.mem.set_u32(r, table);
        router(e);
    });
}
