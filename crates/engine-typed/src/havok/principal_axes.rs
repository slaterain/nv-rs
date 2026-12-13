//! Diagonalize a symmetric matrix by implicit shifts on its tridiagonal form.
use engine_core::prelude::*;
fn store_rows(e: &mut Engine, matrix: u32, rows: [[f64; 3]; 3]) {
    for (offset, row) in [0, 16, 32].into_iter().zip(rows) {
        for (j, v) in [0, 4, 8].into_iter().zip(row) {
            e.mem
                .set_u32(matrix + offset + j, engine_core::x87::x87_store32(v));
        }
    }
}
fn round(x: f64) -> f64 {
    engine_core::x87::x87_load32(engine_core::x87::x87_store32(x))
}
fn root(e: &mut Engine, x: f64) -> f64 {
    round(e.call(0x00ec_6040, &args![x]).f64())
}
// Typed from 00d5a6e0
#[allow(clippy::needless_range_loop)]
pub fn principal_axes(e: &mut Engine, result: u32, matrix: u32, iterations: i32) -> u32 {
    e.with_stack(0x60, |e, _| {
        let mut scale = 0.0f32;
        for row in 0..3 {
            let [x, y, z] = [0, 4, 8].map(|j| e.mem.f32(matrix + row * 16 + j));
            let norm = (z * z + (y * y + x * x)).sqrt();
            if norm > scale {
                scale = norm;
            }
        }
        let mut axis = [[0.0f64; 3]; 3];
        for (row, v) in axis.iter_mut().enumerate() {
            let ptr = matrix + 16 * u32::try_from(row).expect("matrix row");
            *v = [0, 4, 8].map(|offset| {
                let x = f64::from(e.mem.f32(ptr + offset));
                if scale == 0.0 {
                    x
                } else {
                    round(x / f64::from(scale))
                }
            });
        }
        // The square-root callback observes the current matrix, including intermediate rotations.
        store_rows(e, matrix, axis);
        let [[a, _, _], [b, c, _], [d, h, k]] = axis;
        let mut diag = [a, c, k];
        let mut off = [b, h, 0.0];
        if d == 0.0 {
            axis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            for j in [12, 28, 44] {
                e.mem.set_u32(matrix + j, 0);
            }
        } else {
            let len = root(e, round(b * b + d * d));
            let u = round(b / len);
            let v = round(d / len);
            let shift = round((k - c) * v + (u + u) * h);
            diag[1] = round(c + v * shift);
            diag[2] = round(k - v * shift);
            off = [len, round(h - u * shift), 0.0];
            axis = [[1.0, 0.0, 0.0], [0.0, u, v], [0.0, v, -u]];
        }
        store_rows(e, matrix, axis);
        let limit = f64::from(e.mem.f32(0x0109_59f4));
        let mut success = true;
        for start in 0..3 {
            let mut step = 0;
            while step < iterations {
                let end = (start..2).find(|&j| off[j].abs() < limit).unwrap_or(2);
                if end == start {
                    break;
                }
                let shift = round((diag[start + 1] - diag[start]) / (off[start] + off[start]));
                let norm = root(e, round(shift * shift + e.mem.f64(0x0101_2070)));
                let signed = if shift < 0.0 { -norm } else { norm };
                let mut g = round(diag[end] - diag[start] + off[start] / (shift + signed));
                let (mut sine, mut cosine, mut correction) = (1.0, 1.0, 0.0);
                for i in (start..end).rev() {
                    let f = round(sine * off[i]);
                    let b = round(cosine * off[i]);
                    let dominant = f.abs() > g.abs();
                    let ratio = round(if dominant { -g / f } else { -f / g });
                    let norm = root(e, round(ratio * ratio + e.mem.f64(0x0101_2070)));
                    let inv = round(e.mem.f64(0x0101_a6b0) / norm);
                    if dominant {
                        sine = -inv;
                        cosine = round(ratio * inv);
                        off[i + 1] = round(f / sine);
                    } else {
                        cosine = -inv;
                        sine = round(ratio * inv);
                        off[i + 1] = round(g / cosine);
                    }
                    let base = round(diag[i + 1] - correction);
                    let delta = round((diag[i] - base) * sine + (b + b) * cosine);
                    correction = round(sine * delta);
                    diag[i + 1] = round(base + correction);
                    g = round(cosine * delta - b);
                    for lane in 0..3 {
                        let upper = axis[i + 1][lane];
                        let lower = axis[i][lane];
                        axis[i + 1][lane] = round(lower * sine + upper * cosine);
                        axis[i][lane] = round(lower * cosine - upper * sine);
                    }
                    store_rows(e, matrix, axis);
                }
                diag[start] = round(diag[start] - correction);
                off[start] = g;
                off[end] = 0.0;
                step += 1;
            }
            if step == iterations {
                success = false;
                break;
            }
        }
        e.mem.set_u8(result, u8::from(success));
    });
    result
}
