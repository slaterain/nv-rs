use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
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
fn sum(v: V) -> f32 {
    v[2] + (v[1] + v[0])
}
fn arm(e: &Engine, point: V, body: u32, axis: V, sign: f32) -> V {
    let center = get(e, body + 64);
    let [x, y, z, _] = [0, 1, 2, 3].map(|i| point[i] - center[i]);
    let [a, b, c, _] = axis;
    let r = [y * c - z * b, z * a - x * c, x * b - y * a];
    [0, 4, 8, 12].map(|k| {
        sign * ((r[1] * e.mem.f32(body + 96 + k) + r[0] * e.mem.f32(body + 80 + k))
            + r[2] * e.mem.f32(body + 112 + k))
    })
}
fn projection(e: &Engine, row: u32, a: u32, b: u32) -> f32 {
    sum([0, 4, 8, 12].map(|k| {
        let delta = e.mem.f32(a + 16 + k) - e.mem.f32(b + 16 + k);
        e.mem.f32(row + 32 + k) * e.mem.f32(b + 32 + k)
            + e.mem.f32(row + 16 + k) * e.mem.f32(a + 32 + k)
            + delta * e.mem.f32(row + k)
    }))
}
fn apply(e: &mut Engine, row: u32, a: u32, b: u32, impulse: f32) {
    for (body, sign, angular) in [(a, 1., 16), (b, -1., 32)] {
        let linear = sign * impulse * e.mem.f32(body + 60);
        for k in [0, 4, 8, 12] {
            let change = impulse * e.mem.f32(body + 48 + k) * e.mem.f32(row + angular + k);
            e.mem.set_f32(
                body + 16 + k,
                e.mem.f32(body + 16 + k) + linear * e.mem.f32(row + k),
            );
            e.mem
                .set_f32(body + 32 + k, e.mem.f32(body + 32 + k) + change);
        }
    }
}
fn root(e: &mut Engine, value: f32) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(
        e.call(0x00ec_6040, &args![f64::from(value)]).st0,
    ))
}
// Typed from 00e59a40
pub fn solve(e: &mut Engine, factor: u32, settings: u32, state: u32, out: u32) {
    let flag = 0x0126_efb9;
    if e.mem.u8(flag) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(flag)
            )
        );
        if e.mem.u8(flag) == 0 {
            return;
        }
    }
    e.with_stack(0x400, |e, frame| {
        let f = frame.addr() + 0x200;
        let rows = [f + 112, f + 272];
        let bodies = [e.mem.u32(state + 48), e.mem.u32(state + 144)];
        let a = state + 208;
        let ma = get(e, a + 48);
        let eps = f32::from_bits(engine_core::x87::x87_store32(e.mem.f64(0x010c_9300)));
        for i in 0..2 {
            let row = rows[i];
            let p = state + u32::try_from(i).expect("bounded index") * 96;
            let dst = out + u32::try_from(i).expect("bounded index") * 36;
            let b = bodies[i];
            let mb = get(e, b + 48);
            let point = get(e, p);
            for (off, src, slot) in [(0, 32, 24), (48, 16, 20)] {
                let axis = get(e, p + src);
                let u = arm(e, point, a, axis, 1.);
                let v = arm(e, point, b, axis, -1.);
                put(e, row + off, axis);
                put(e, row + off + 16, u);
                put(e, row + off + 32, v);
                let w = [0, 1, 2].map(|k| u[k] * u[k] * ma[k] + v[k] * v[k] * mb[k]);
                let mass = ((ma[3] + mb[3] + w[1]) + (w[2] + w[0])) + eps;
                e.mem.set_f32(row + off + 44, mass);
                e.mem.set_f32(row + off + 28, 1. / mass);
                if off == 0 {
                    let adjusted = mass
                        + e.mem
                            .f32(settings + 84 + u32::try_from(i).expect("bounded index") * 100);
                    e.mem.set_f32(row + 120, 1. / adjusted);
                    e.mem.set_f32(row + 124, adjusted);
                } else {
                    e.mem.set_f32(row + 112, 1. / mass);
                    e.mem.set_f32(row + 116, mass);
                }
                let speed = projection(e, row + off, state + 336, e.mem.u32(p + 52));
                e.mem.set_f32(dst + slot, e.mem.f32(dst + slot) + speed);
            }
        }
        let shared = bodies[0] == bodies[1];
        let mb = get(e, bodies[0] + 48);
        let cross = sum([0, 1, 2, 3].map(|k| {
            let pair = |off: u32| {
                e.mem
                    .f32(rows[0] + off + 4 * u32::try_from(k).expect("bounded index"))
                    * e.mem
                        .f32(rows[1] + off + 4 * u32::try_from(k).expect("bounded index"))
            };
            let u = pair(48) * ma[3];
            let v = pair(64) * ma[k];
            if shared {
                (u + pair(48) * mb[3]) + (pair(80) * mb[k] + v)
            } else {
                u + v
            }
        }));
        let load = e.mem.f32(state + 68) + e.mem.f32(state + 164);
        let dt = e.mem.f32(factor);
        for i in 0..2 {
            let row = rows[i];
            let dst = out + u32::try_from(i).expect("bounded index") * 36;
            let impulse = e.mem.f32(dst + 16);
            if impulse != 0. {
                apply(e, row, a, bodies[i], impulse);
            }
            let p = state + 96 * u32::try_from(i).expect("bounded index");
            let s = settings + 100 * u32::try_from(i).expect("bounded index");
            let force = load * e.mem.f32(s + 104) + e.mem.f32(p + 68) * e.mem.f32(s + 100);
            e.mem.set_f32(row + 108, force);
            e.mem.set_f32(dst + 8, 0.);
        }
        for i in 0..2 {
            let row = rows[i];
            let dst = out + 36 * u32::try_from(i).expect("bounded index");
            let p = state + 96 * u32::try_from(i).expect("bounded index");
            let lateral = projection(e, row, a, bodies[i]);
            let forward = projection(e, row + 48, a, bodies[i])
                + e.mem.f32(dst + 20)
                    * f32::from_bits(engine_core::x87::x87_store32(e.mem.f64(0x0102_90b0)));
            let pressure = e.mem.f32(row + 108).abs() * dt;
            let speed = if e.mem.u8(p + 80) != 0 {
                -lateral
            } else {
                e.mem.set_f32(dst + 24, 0.);
                e.mem.f32(dst)
            };
            e.mem.set_f32(row + 96, lateral);
            e.mem.set_f32(row + 100, speed);
            e.mem.set_f32(row + 104, forward);
            let slope = e.mem.f32(p + 60);
            let mut friction = e.mem.f32(p + 56);
            if slope != 0. {
                friction = (friction + slope * root(e, forward * forward + speed * speed))
                    .min(e.mem.f32(p + 64))
                    .max(0.);
            }
            let limit = pressure * friction;
            for k in [136, 140] {
                e.mem.set_f32(row + k, limit);
                e.mem.set_f32(row + k + 8, 1. / (limit + eps));
            }
            e.mem.set_f32(
                row + 128,
                speed * dt + e.mem.f32(row + 56) * e.mem.f32(row + 116),
            );
        }
        let matrix = f + 80;
        let inverse = f + 48;
        put(
            e,
            matrix,
            [
                e.mem.f32(rows[0] + 116),
                cross,
                cross,
                e.mem.f32(rows[1] + 116),
            ],
        );
        typed_call!(
            FAMILY,
            0x00e5_9340,
            crate::havok::matrix_inverse_ops::support_116_invert_two_by_two::invert_two_by_two(
                e,
                f + 79,
                matrix,
                inverse,
                0.0f32
            )
        );
        let mut squared = [0.; 2];
        for i in 0..2 {
            let row = rows[i];
            let j = u32::try_from(i).expect("bounded index") * 8;
            let impulse = -(e.mem.f32(inverse + j) * e.mem.f32(rows[0] + 104)
                + e.mem.f32(inverse + j + 4) * e.mem.f32(rows[1] + 104));
            e.mem.set_f32(row + 132, impulse);
            let x = e.mem.f32(row + 128) * e.mem.f32(row + 144);
            let y = impulse * e.mem.f32(row + 148);
            squared[i] = x * x + y * y;
            let dst = out + u32::try_from(i).expect("bounded index") * 36;
            if squared[i] <= 1. {
                e.mem.set_f32(dst + 28, y);
                e.mem.set_f32(dst + 32, x);
            }
        }
        let saturated = squared[0] > 1. || squared[1] > 1.;
        if saturated {
            let first = usize::from(squared[1] > squared[0]);
            for i in [first, 1 - first] {
                let row = rows[i];
                let dst = out + u32::try_from(i).expect("bounded index") * 36;
                e.mem
                    .set_f32(row + 132, -e.mem.f32(row + 104) * e.mem.f32(row + 112));
                typed_call!(
                    FAMILY,
                    0x00e5_9700,
                    crate::havok::vector_ops::constraint_step::advance_constraint(
                        e,
                        settings + 8 + 100 * u32::try_from(i).expect("bounded index"),
                        row,
                        dst
                    )
                );
                let next = rows[1 - i] + 104;
                e.mem
                    .set_f32(next, e.mem.f32(next) + cross * e.mem.f32(row + 132));
            }
        }
        for i in 0..2 {
            let dst = out + 36 * u32::try_from(i).expect("bounded index");
            let row = rows[i];
            let impulse = e.mem.f32(row + 132);
            e.mem.set_f32(
                dst,
                if saturated {
                    e.mem.f32(row + 124) * e.mem.f32(row + 152)
                } else {
                    0.
                },
            );
            e.mem
                .set_f32(dst + 4, if saturated { e.mem.f32(row + 104) } else { 0. });
            e.mem.set_f32(dst + 16, e.mem.f32(row + 128));
            e.mem.set_f32(dst + 12, e.mem.f32(factor + 4) * impulse);
            apply(e, row + 48, a, bodies[i], impulse);
        }
    });
}
