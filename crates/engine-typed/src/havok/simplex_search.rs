use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type V = [f32; 4];
fn get(e: &Engine, p: u32) -> V {
    [0, 4, 8, 12].map(|i| e.mem.f32(p + i))
}
fn put(e: &mut Engine, p: u32, v: V) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem
            .set_f32(p + 4 * u32::try_from(i).expect("bounded index"), x);
    }
}
fn sub(a: V, b: V) -> V {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f32 {
    a[2] * b[2] + (a[1] * b[1] + a[0] * b[0])
}
fn norm(a: V) -> f32 {
    dot(a, a)
}
fn unit(a: V) -> V {
    let n = norm(a);
    let r = rsqrt_estimate(n);
    let s = if n == 0. {
        0.
    } else {
        0.5 * r * (3. - n * r * r)
    };
    a.map(|x| x * s)
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.,
    ]
}
fn normal(a: V) -> V {
    let [x, y, z, _] = a.map(f32::abs);
    let basis = if x < y && x < z {
        [1., 0., 0., 0.]
    } else if y <= z {
        [0., 1., 0., 0.]
    } else {
        [0., 0., 1., 0.]
    };
    unit(cross(basis, a))
}
fn weights(e: &mut Engine, p: u32, w: u32) {
    typed_call!(
        FAMILY,
        0x00e6_1a10,
        crate::havok::triangle_features::barycentric(
            e,
            Ptr::new(0x0126_7e30u32),
            Ptr::new(p),
            Ptr::new(p + 16),
            Ptr::new(p + 32),
            Ptr::new(w)
        )
    );
}
fn blend(e: &Engine, p: u32, w: u32) -> V {
    let [a, b, c, _] = get(e, w);
    [0, 4, 8, 12]
        .map(|i| b * e.mem.f32(p + 16 + i) + a * e.mem.f32(p + i) + c * e.mem.f32(p + 32 + i))
}
// Typed from 00e62d30
pub fn grow(e: &mut Engine, this: Ptr, output: Ptr, code: Ptr) -> u32 {
    let t = this.addr();
    let out = output.addr();
    let status = code.addr();
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        let mut visited = -1;
        let candidate = f + 144;
        let other = f + 304;
        loop {
            let size = e.mem.u32(t + 108);
            let points = e.mem.u32(t + 104);
            let threshold = e.mem.f32(t + 80);
            let mut chosen = candidate;
            match size {
                0 => {
                    let mut dir = get(e, t + 48).map(|x| -x);
                    if norm(dir) <= threshold {
                        dir = get(e, 0x0126_8380);
                    }
                    put(e, f + 80, dir);
                    typed_call!(
                        FAMILY,
                        0x00e6_2b20,
                        crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::makes_the_support_point_of_the_difference(e, Ptr::new(t), Ptr::new(f + 80), Ptr::new(candidate))
                    );
                    typed_call!(
                        FAMILY,
                        0x00e6_2c10,
                        crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::appends_three_vectors_to_three_arrays(e, Ptr::new(t), Ptr::new(candidate))
                    );
                    let len = norm(get(e, e.mem.u32(t + 104)));
                    if len <= threshold {
                        let mut n = unit(dir);
                        n[3] = len.sqrt();
                        put(e, out, n);
                        put(e, out + 16, get(e, candidate + 16));
                        e.mem.set_u32(status, 0);
                        return 1;
                    }
                    visited = 0;
                    continue;
                }
                1 => {
                    let a = get(e, points);
                    if norm(a) <= threshold {
                        if visited >= 0 {
                            break;
                        }
                        e.mem.set_u32(t + 108, 0);
                        continue;
                    }
                    typed_call!(
                        FAMILY,
                        0x00e6_2b20,
                        crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::makes_the_support_point_of_the_difference(e, Ptr::new(t), Ptr::new(points), Ptr::new(other))
                    );
                    put(e, f + 256, a.map(|v| -v));
                    typed_call!(
                        FAMILY,
                        0x00e6_2b20,
                        crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::makes_the_support_point_of_the_difference(e, Ptr::new(t), Ptr::new(f + 256), Ptr::new(candidate))
                    );
                    if norm(sub(get(e, candidate), a)) <= norm(sub(get(e, other), a)) {
                        chosen = other;
                    }
                }
                2 => {
                    let edge = sub(get(e, points), get(e, points + 16));
                    if norm(edge) <= threshold {
                        if visited >= 1 {
                            break;
                        }
                        e.mem.set_u32(t + 108, 1);
                        continue;
                    }
                    let u = normal(edge);
                    put(e, f + 32, u);
                    put(e, f + 288, unit(cross(edge, u)));
                    typed_call!(
                        FAMILY,
                        0x00e6_2c60,
                        crate::havok::query_ops::support_116_updates_the_best_direction_only_when_it_is_farther::keeps_the_farther_support_point(e, Ptr::new(t), Ptr::new(f + 224), Ptr::new(f + 32), Ptr::new(points), Ptr::new(candidate))
                    );
                    typed_call!(
                        FAMILY,
                        0x00e6_2c60,
                        crate::havok::query_ops::support_116_updates_the_best_direction_only_when_it_is_farther::keeps_the_farther_support_point(e, Ptr::new(t), Ptr::new(f + 208), Ptr::new(f + 288), Ptr::new(points), Ptr::new(other))
                    );
                    if !(e.mem.f32(f + 208) - e.mem.f32(f + 224)).is_sign_negative() {
                        chosen = other;
                    }
                }
                3 | 4 => {
                    let a = get(e, points);
                    let b = get(e, points + 16);
                    let edge = sub(a, b);
                    let plane = cross(edge, sub(b, get(e, points + 32)));
                    if size == 4 {
                        let volume = f64::from(dot(sub(get(e, points + 48), a), plane));
                        if volume * volume > f64::from(threshold * norm(plane)) {
                            e.mem.set_u32(status, 0);
                            return 0;
                        }
                        if visited >= 3 {
                            break;
                        }
                        e.mem.set_u32(t + 108, 3);
                        continue;
                    }
                    if norm(plane) == 0. {
                        if visited < 2 {
                            e.mem.set_u32(t + 108, 2);
                            continue;
                        }
                        let s = e.mem.u32(t + 96);
                        let alpha = (dot(a, edge) / norm(edge)).clamp(0., 1.);
                        let position = [0, 4, 8, 12].map(|i| (1. - alpha) * e.mem.f32(s + i) + alpha * e.mem.f32(s + 16 + i));
                        put(e, out, normal(edge));
                        put(e, out + 16, position);
                        e.mem.set_u32(status, 0);
                        return 1;
                    }
                    let n = unit(plane);
                    put(e, f + 128, n);
                    typed_call!(
                        FAMILY,
                        0x00e6_2c60,
                        crate::havok::query_ops::support_116_updates_the_best_direction_only_when_it_is_farther::keeps_the_farther_support_point(e, Ptr::new(t), Ptr::new(f + 240), Ptr::new(f + 128), Ptr::new(points), Ptr::new(candidate))
                    );
                    if (e.mem.f32(f + 240) - e.mem.f32(t + 64)).is_sign_negative() {
                        put(e, out, n);
                        weights(e, points, f + 48);
                        put(e, out + 16, blend(e, e.mem.u32(t + 96), f + 48));
                        e.mem.set_u32(status, 0);
                        return 1;
                    }
                }
                _ => break,
            }
            visited = size as i32;
            typed_call!(
                FAMILY,
                0x00e6_2c10,
                crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::appends_three_vectors_to_three_arrays(e, Ptr::new(t), Ptr::new(chosen))
            );
        }
        e.mem.set_u32(status, 5);
        1
    })
}
fn expand(e: &mut Engine, t: u32, f: u32) -> Option<(u32, u32)> {
    let s = f + 48;
    let [a, b, c] = [96, 100, 104].map(|i| e.mem.u32(t + i));
    typed_call!(
        FAMILY,
        0x00e6_3ba0,
        crate::havok::link_ops::support_116_builds_the_matrix_and_the_normal::copies_the_three_blocks_and_starts_the_machine(e, Ptr::new(s), Ptr::new(a), Ptr::new(b), Ptr::new(c))
    );
    loop {
        let face = typed_call!(FAMILY, 0x00df_b0b0, crate::havok::sdk::support_102_probe_other_than_one_returns_two_without_solving::minimum_entry_is_the_first_strictly_smaller(e, Ptr::new(s))).addr();
        let count = e.mem.u32(s + 8);
        let entry = f + 80 + 64 * count;
        e.mem.set_u32(s + 8, count + 1);
        e.mem.set_u32(entry + 48, 0);
        typed_call!(
            FAMILY,
            0x00e6_2b20,
            crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::makes_the_support_point_of_the_difference(e, Ptr::new(t), Ptr::new(face), Ptr::new(entry))
        );
        let p = get(e, entry);
        let n = get(e, face);
        if (0..3).any(|i| {
            dot(sub(p, get(e, e.mem.u32(face + 16 + i * 16))), n) < e.mem.f32(t + 64 + 4 * i)
        }) {
            return Some((face, 0));
        }
        e.mem.set_f32(s, e.mem.f32(0x010e_cedc));
        e.mem.set_f32(s + 4, e.mem.f32(0x0104_da48));
        e.mem.set_u32(f + 24, 0);
        e.mem.set_u32(f + 28, 0);
        let clipped = typed_call!(
            FAMILY,
            0x00e6_3af0,
            crate::havok::utility_ops::support_116_clip_against_plane::clip_against_plane(
                e,
                Ptr::new(face),
                Ptr::new(entry),
                Ptr::new(s),
                Ptr::new(s + 4)
            )
        );
        e.mem.set_u32(face + 68, clipped);
        if clipped != 1
            || e.call(0x00e6_7660, &args![s, face, entry, f + 28, f + 24])
                .u32()
                != 0
        {
            return None;
        }
        let reported = e.mem.i32(f + 28);
        if e.mem.i32(s + 12) - e.mem.i32(s + 16) + 100 < reported {
            return Some((face, 2));
        }
        let value = e.mem.u32(f + 24);
        if e.call(0x00e6_7740, &args![s, reported as u32, value, entry])
            .u32()
            != 0
        {
            return None;
        }
        if e.mem.i32(s + 8) >= 55 {
            return Some((face, 2));
        }
    }
}
// Typed from 00e63770
pub fn search(e: &mut Engine, this: Ptr, output: Ptr) -> u32 {
    let t = this.addr();
    let out = output.addr();
    e.with_stack(0x2ee0, |e, frame| {
        let f = frame.addr();
        let w = f + 32;
        let (mut face, code) = loop {
            e.mem.set_u32(f + 28, 0);
            if e.call(0x00e6_2d30, &args![t, out, f + 28]).u32() == 1 {
                let result = e.mem.u32(f + 28);
                if result != 5 {
                    return result;
                }
            } else if let Some(pair) = expand(e, t, f) {
                break pair;
            }
            let count = e.mem.u32(t + 92).wrapping_add(1);
            e.mem.set_u32(t + 92, count);
            if count == 1 {
                e.mem.set_u32(t + 108, 1);
                continue;
            }
            if count >= 20 {
                return 5;
            }
            e.mem.set_u32(t + 108, 0);
            let random = e.call(0x00e6_2ac0, &args![count]).st0;
            let nudge = f32::from_bits(engine_core::x87::x87_store32(
                (random - e.mem.f64(0x0103_2980)) * e.mem.f64(0x010d_bb40),
            ));
            let mut v = get(e, t + 48);
            for item in &mut v[..3] {
                *item += nudge;
            }
            v[3] += e.mem.f32(w + 12);
            put(e, w, v);
            put(e, t + 48, v);
        };
        for _ in 0..10 {
            let points = e.mem.u32(t + 104);
            for k in [0, 16, 32] {
                put(e, points + k, get(e, e.mem.u32(face + 16 + k)));
            }
            weights(e, points, w);
            if !(0..3).any(|i| e.mem.f32(w + i * 4) < 0.) {
                break;
            }
            face = e.call(0x00e6_7ae0, &args![f + 48, face]).u32();
        }
        let a = e.mem.u32(t + 96);
        let b = e.mem.u32(t + 100);
        for k in [0, 16, 32] {
            let vertex = e.mem.u32(face + 16 + k);
            put(e, a + k, get(e, vertex + 16));
            put(e, b + k, get(e, vertex + 32));
        }
        e.mem.set_u32(t + 108, 3);
        put(e, out + 16, blend(e, a, w));
        put(e, out, get(e, face).map(|x| -x));
        e.mem.set_f32(out + 12, -e.mem.f32(face + 64));
        code
    })
}
