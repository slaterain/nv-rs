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
fn transform(e: &Engine, m: u32, v: V) -> V {
    [0, 4, 8, 12].map(|i| {
        (v[1] * e.mem.f32(m + 16 + i) + v[0] * e.mem.f32(m + i))
            + (v[2] * e.mem.f32(m + 32 + i) + e.mem.f32(m + 48 + i))
    })
}
#[derive(Clone, Copy)]
struct Vertex {
    point: V,
    local: V,
}
struct Feature {
    mask: [usize; 2],
    points: [V; 2],
    distance: f32,
}
/// Project the origin onto each candidate pair of features. Each additional
/// vertex contributes one free barycentric coordinate. A negative coordinate
/// places the projection outside that feature.
#[allow(clippy::needless_range_loop)]
fn project(sets: &[Vec<Vertex>; 2], mask: [usize; 2]) -> Option<Feature> {
    let mut points = [[0.; 4]; 2];
    let mut basis = [[0.; 4]; 3];
    let mut owner = [0; 3];
    let mut n = 0;
    for side in 0..2 {
        let mut active = sets[side]
            .iter()
            .enumerate()
            .filter(|(i, _)| mask[side] & (1 << i) != 0)
            .map(|(_, v)| v.point);
        points[side] = active.next()?;
        for v in active {
            if n == 3 {
                return None;
            }
            basis[n] = if side == 0 {
                sub(v, points[side])
            } else {
                sub(points[side], v)
            };
            owner[n] = side;
            n += 1;
        }
    }
    let d = sub(points[1], points[0]);
    let mut gram = [[0.; 4]; 3];
    for i in 0..n {
        for j in 0..n {
            gram[i][j] = dot(basis[i], basis[j]);
        }
        gram[i][n] = dot(basis[i], d);
    }
    for i in 0..n {
        let pivot = gram[i][i];
        if pivot <= 0. {
            return None;
        }
        for j in i..=n {
            gram[i][j] /= pivot;
        }
        for row in 0..n {
            if row != i {
                let factor = gram[row][i];
                for col in i..=n {
                    gram[row][col] -= factor * gram[i][col];
                }
            }
        }
    }
    let mut residual = [1.; 2];
    for i in 0..n {
        let weight = gram[i][n];
        let side = owner[i];
        residual[side] -= weight;
        if weight < 0. || residual[side] < 0. {
            return None;
        }
        for k in 0..4 {
            points[side][k] += basis[i][k] * if side == 0 { weight } else { -weight };
        }
    }
    let delta = sub(points[0], points[1]);
    Some(Feature {
        mask,
        points,
        distance: dot(delta, delta),
    })
}
fn nearest(sets: &[Vec<Vertex>; 2]) -> Feature {
    let mut best = project(sets, [1, 1]).unwrap();
    for a in 1..1 << sets[0].len() {
        for b in 1..1 << sets[1].len() {
            if let Some(pair) = project(sets, [a, b]) {
                if pair.distance < best.distance {
                    best = pair;
                }
            }
        }
    }
    best
}
fn save(e: &mut Engine, t: u32, sets: &[Vec<Vertex>; 2]) {
    for (i, v) in sets[0].iter().enumerate() {
        put(
            e,
            t + 32 + u32::try_from(i).expect("bounded index") * 16,
            v.point,
        );
    }
    for (i, v) in sets[1].iter().enumerate() {
        put(
            e,
            t + 160 + u32::try_from(i).expect("bounded index") * 16,
            v.point,
        );
        put(
            e,
            t + 224 + u32::try_from(i).expect("bounded index") * 16,
            v.local,
        );
    }
}
// Typed from 00e4c730
pub fn closest(e: &mut Engine, t: u32, input: u32, ids: u32, out: u32) -> u32 {
    e.with_stack(0x400, |e, frame| {
        let f = frame.addr() + 244;
        let a = e.mem.u32(input + 64);
        let b = e.mem.u32(input + 68);
        let mut counts = [1, 1];
        if ids != 0 {
            let tag = e.mem.u8(ids + 4);
            counts = [u32::from(tag >> 4), u32::from(tag & 15)];
            e.vcall(b, 8, &[ids + counts[0], counts[1], t + 224]);
            e.vcall(a, 8, &[ids, counts[0], t + 32]);
            for i in (0..counts[1]).rev() {
                put(
                    e,
                    t + 160 + 16 * i,
                    transform(e, input, get(e, t + 224 + 16 * i)),
                );
            }
        }
        if ids == 0 || counts.contains(&0) {
            counts = [1, 1];
            put(e, f + 272, [1., 0., 0., 0.]);
            put(e, f + 160, [-1., -0., -0., -0.]);
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(f + 160),
                    Ptr::new(input),
                    Ptr::new(f + 160)
                )
            );
            e.vcall(a, 4, &[f + 272, t + 32]);
            e.vcall(b, 4, &[f + 160, t + 224]);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(t + 160),
                    Ptr::new(input),
                    Ptr::new(t + 224)
                )
            );
        }
        let mut sets: [Vec<Vertex>; 2] = [0, 1].map(|side| {
            (0..counts[side])
                .map(|i| Vertex {
                    point: get(e, t + [32, 160][side] + 16 * i),
                    local: get(e, t + [32, 224][side] + 16 * i),
                })
                .collect()
        });
        let mut tolerance = e.mem.f32(0x0107_18c0);
        let answer = loop {
            tolerance *= e.mem.f32(0x0104_f498);
            e.mem.set_u32(t + 20, 0);
            let feature = nearest(&sets);
            for (side, set) in sets.iter_mut().enumerate() {
                let mut index = 0;
                set.retain(|_| {
                    let keep = feature.mask[side] & (1 << index) != 0;
                    index += 1;
                    keep
                });
                counts[side] = u32::try_from(set.len()).expect("bounded index");
            }
            save(e, t, &sets);
            let [p, q] = feature.points;
            let delta = sub(p, q);
            let r = rsqrt_estimate(feature.distance);
            let inv = if feature.distance == 0. {
                0.
            } else {
                0.5 * r * (3. - feature.distance * r * r)
            };
            let mut n = delta.map(|x| x * inv);
            put(e, t + 288, n);
            let distance = dot(sub(sets[0][0].point, sets[1][0].point), n);
            e.mem.set_u32(t + 16, counts[1]);
            if distance < tolerance || counts[0] + counts[1] > 4 {
                e.mem.set_u32(t + 28, 1);
                if e.mem.u32(t + 24) != 0 {
                    if counts[0] + counts[1] > 4 {
                        counts = if counts[0] > counts[1] {
                            [3, 1]
                        } else {
                            [1, 3]
                        };
                    }
                    break 4;
                }
                e.mem.set_u32(f + 24, counts[0]);
                e.mem.set_u32(f + 20, counts[1]);
                typed_call!(
                    FAMILY,
                    0x00e4_c230,
                    crate::havok::simplex_contacts_ops::hkgsk::hk_gsk_handle_penetration(
                        e,
                        t,
                        a,
                        b,
                        input,
                        f + 24,
                        f + 20,
                        out
                    )
                );
                counts = [e.mem.u32(f + 24), e.mem.u32(f + 20)];
                break 0;
            }
            put(e, f + 272, n.map(|x| -x));
            let local = [0, 16, 32, 32].map(|off| dot(get(e, input + off), n));
            put(e, f + 352, local);
            e.vcall(a, 4, &[f + 272, f + 480]);
            e.vcall(b, 4, &[f + 352, f + 160]);
            let va = get(e, f + 480);
            let vb = get(e, f + 160);
            let world = transform(e, input, vb);
            put(e, t + 160 + counts[1] * 16, world);
            let gains = [
                dot(sub(sets[0][0].point, va), n),
                dot(sub(vb, sets[1][0].local), local),
            ];
            let side = usize::from(gains[1] > gains[0]);
            if gains[side] <= tolerance {
                if distance > e.mem.f32(input + 80) {
                    break 3;
                }
                n[3] = distance;
                put(e, out, n);
                put(e, t + 288, n);
                let witness = if counts[0] == 1 {
                    sets[0][0].point
                } else if counts[1] == 1 {
                    [0, 1, 2, 3].map(|i| q[i] + distance * n[i])
                } else {
                    put(e, t + 304, p);
                    p
                };
                put(e, out + 16, witness);
                break 0;
            }
            let v = if side == 0 {
                Vertex {
                    point: va,
                    local: va,
                }
            } else {
                Vertex {
                    point: world,
                    local: vb,
                }
            };
            if sets[side].len() >= 4 || sets[side].iter().any(|old| old.local[..3] == v.local[..3])
            {
                break 3;
            }
            sets[side].push(v);
            e.mem.set_u32(t + 28, 1);
        };
        if ids != 0 {
            for k in 0..3 {
                e.mem.set_u8(ids + k, e.mem.u8(t + 44 + k * 16));
            }
            for k in 0..3 {
                e.mem
                    .set_u8(ids + counts[0] + k, e.mem.u8(t + 236 + k * 16));
            }
            e.mem.set_u8(
                ids + 4,
                u8::try_from((counts[0] << 4) | counts[1]).expect("simplex sizes"),
            );
        }
        answer
    })
}
