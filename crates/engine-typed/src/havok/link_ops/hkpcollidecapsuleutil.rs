use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const EPSILON: f32 = 1.192_092_9e-7;
const FIFTH: f64 = 0.200_000_002_980_232_24;
const TWO_POW_MINUS_20: f64 = 9.536_743_164_062_5e-7;
const X87_SQRT: u32 = 0x00ec_6040;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
    p[2] + (p[1] + p[0])
}
fn load(e: &Engine, at: u32) -> Vec4 {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn negate(v: Vec4) -> Vec4 {
    v.map(|lane| f32::from_bits(lane.to_bits() ^ 0x8000_0000))
}
fn normalize_estimate(v: Vec4) -> Vec4 {
    let sum = dot3(v, v);
    let estimate = rsqrt_estimate(sum);
    let factor = if sum == 0.0 {
        0.0
    } else {
        (0.5 * estimate) * (3.0 - (sum * estimate) * estimate)
    };
    v.map(|lane| factor * lane)
}
fn scaled_add(scale: f32, direction: Vec4, base: Vec4) -> Vec4 {
    [
        scale * direction[0] + base[0],
        scale * direction[1] + base[1],
        scale * direction[2] + base[2],
        scale * direction[3] + base[3],
    ]
}
fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
type Vec4 = [f32; 4];
// Typed from 00cd58b0
pub fn hk_collide_capsule_util_manifold_caps_vs_caps(
    e: &mut Engine,
    capsule_a: Ptr,
    radius_a: f32,
    capsule_b: Ptr,
    radius_b: f32,
    out: Ptr,
) -> u32 {
    let a_start = load(e, capsule_a.addr());
    let a_end = load(e, capsule_a.addr() + 0x10);
    let b_start = load(e, capsule_b.addr());
    let b_end = load(e, capsule_b.addr() + 0x10);
    let out = out.addr();

    let mut v = sub(b_end, b_start);
    let mut u = sub(a_end, a_start);
    let mut uv = x87_quiet(dot3(v, u));
    // Axis A is walked so that the two directions do not point apart.
    let (start, end) = if uv < 0.0 {
        uv = x87_quiet(-uv);
        u = negate(u);
        (a_end, a_start)
    } else {
        (a_start, a_end)
    };
    let r = sub(b_start, start);
    let ur = dot3(r, u);
    let vr = dot3(r, v);
    let uu = dot3(u, u);
    let vv = dot3(v, v);
    let (uv_d, ur_d, vr_d, uu_d, vv_d) = (
        f64::from(uv),
        f64::from(ur),
        f64::from(vr),
        f64::from(uu),
        f64::from(vv),
    );
    let uuvv = vv_d * uu_d;
    let determinant = crate::native::to_float(uuvv - uv_d * uv_d);
    let den = x87_quiet(determinant.abs());
    let den_d = f64::from(den);
    let num = crate::native::to_float(vv_d * ur_d - uv_d * vr_d);
    let num_d = f64::from(num);

    let mut status: u32;
    let mut s: f32;
    if num_d * den_d >= den_d * den_d {
        s = 1.0;
        status = 1;
    } else if num <= 0.0 {
        s = 0.0;
        status = 2;
    } else {
        let magnitude = x87_quiet(crate::native::to_float(uuvv).abs());
        let threshold =
            crate::native::to_float((uv_d * uv_d + f64::from(magnitude)) * TWO_POW_MINUS_20);
        if threshold < den {
            s = crate::native::to_float(num_d / den_d);
            status = 0;
        } else {
            s = 1.0;
            status = 1;
        }
    }

    // The parameter on B: its own clamps replace the status bits when it leaves 0..1.
    let w = crate::native::to_float(uv_d * f64::from(s) - vr_d);
    let t: f32;
    let mut clamped_t = true;
    if w >= vv {
        status = 4;
        t = 1.0;
    } else if w <= 0.0 {
        status = 8;
        t = 0.0;
    } else {
        t = crate::native::to_float(f64::from(w) / vv_d);
        clamped_t = false;
    }
    if clamped_t {
        let projected = crate::native::to_float(uv_d * f64::from(t) + ur_d);
        if projected <= 0.0 {
            status |= 2;
            s = 0.0;
        } else if uu <= projected {
            status |= 1;
            s = 1.0;
        } else {
            s = crate::native::to_float(f64::from(projected) / uu_d);
        }
    }

    let radius_sum = crate::native::to_float(f64::from(radius_a) + f64::from(radius_b));
    let on_a = scaled_add(s, u, start);
    let on_b = scaled_add(t, v, b_start);
    let difference = sub(on_a, on_b);
    let previous_gap = x87_quiet(e.mem.f32(out + 0x1c));
    let min_gap = if previous_gap < EPSILON {
        EPSILON
    } else {
        previous_gap
    };
    let distance = x87_quiet(dot3(difference, difference).sqrt());
    store(e, out + 0x10, difference);
    let inverse = crate::native::to_float(1.0 / f64::from(distance));
    let gap = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));

    if !(min_gap)
        .partial_cmp(&(gap))
        .is_some_and(|order| order.is_gt())
    {
        // Far enough apart: the normal is the scaled difference and the gap is stored.
        let scaled = difference.map(|lane| inverse * lane);
        store(e, out + 0x10, scaled);
        e.mem.set_f32(out + 0x1c, gap);
        return status;
    }
    let mut distance = distance;
    if EPSILON > distance {
        // The axes touch: the normal is any perpendicular of the direction of A.
        distance = 0.0;
        let magnitude = [u[0].abs(), u[1].abs(), u[2].abs()];
        // `pair` is the axis index swapped with the smallest-magnitude one (0 or 1), `other`
        // the component the perpendicular is built from (2 unless it is the smallest).
        let (pair, other, smallest) = if magnitude[0] > magnitude[1] {
            (0usize, 1usize, magnitude[1])
        } else {
            (1, 0, magnitude[0])
        };
        let third = if magnitude[2] < smallest { other } else { 2 };
        let mut normal = [0.0f32; 4];
        normal[pair] = x87_quiet(u[third]);
        normal[third] = x87_quiet(-u[pair]);
        store(e, out + 0x10, normalize_estimate(normal));
    } else {
        let scaled = difference.map(|lane| inverse * lane);
        store(e, out + 0x10, scaled);
    }
    let depth = x87_quiet(crate::native::to_float(
        f64::from(radius_b) - f64::from(distance),
    ));
    let normal = load(e, out + 0x10);
    e.mem.set_f32(out + 0x1c, gap);
    store(e, out, scaled_add(depth, normal, on_a));
    if FIFTH * uu_d * vv_d < den_d {
        return status;
    }

    // The overlap of almost parallel axes: a contact at each end of the shorter stretch.
    let inverse_product = crate::native::to_float(1.0 / uuvv);
    let f3 = crate::native::to_float(f64::from(inverse_product) * vv_d);
    let f2 = crate::native::to_float(f64::from(inverse_product) * uu_d);
    let mut nvr = x87_quiet(-vr);
    let mut ur_loop = x87_quiet(ur);
    let mut s_point = start;
    let mut b_point = b_start;
    let mut slot = out + 0x20;
    for iteration in 0..2 {
        let mask = if iteration == 0 { 10 } else { 5 };
        if status & mask == 0 {
            'contact: {
                let mut s_side = false;
                if nvr > 0.0 {
                    if vv < nvr {
                        break 'contact;
                    }
                    if ur_loop > 0.0 {
                        if uu < ur_loop {
                            break 'contact;
                        }
                        let (ur_d, nvr_d) = (f64::from(ur_loop), f64::from(nvr));
                        s_side = ur_d * ur_d * f64::from(f3) < nvr_d * nvr_d * f64::from(f2);
                    }
                    if !s_side {
                        let step = crate::native::to_float(f64::from(nvr) * f64::from(f2));
                        b_point = scaled_add(step, v, b_point);
                    }
                } else if ur_loop > 0.0 {
                    if uu < ur_loop {
                        break 'contact;
                    }
                    s_side = true;
                }
                if s_side {
                    let step = crate::native::to_float(f64::from(ur_loop) * f64::from(f3));
                    s_point = scaled_add(step, u, s_point);
                }

                let offset = sub(s_point, b_point);
                let squared = dot3(offset, offset);
                let slot_gap = x87_quiet(e.mem.f32(slot + 0x1c));
                let limit = crate::native::to_float(f64::from(slot_gap) + f64::from(radius_sum));
                let limit_squared = crate::native::to_float(f64::from(limit) * f64::from(limit));
                if !(limit_squared)
                    .partial_cmp(&(squared))
                    .is_some_and(|order| order.is_gt())
                {
                    break 'contact;
                }
                let root = e.call(X87_SQRT, &args![f64::from(squared)]).f32();
                let normal = if EPSILON < squared {
                    normalize_estimate(offset)
                } else {
                    load(e, out + 0x10)
                };
                store(e, slot + 0x10, normal);
                let depth = crate::native::to_float(f64::from(radius_b) - f64::from(root));
                let contact_gap = crate::native::to_float(f64::from(root) - f64::from(radius_sum));
                e.mem.set_f32(slot + 0x1c, contact_gap);
                store(e, slot, scaled_add(depth, normal, s_point));
            }
        }
        if iteration == 1 {
            break;
        }
        // The second pass walks both axes from their far ends.
        let (uv_d, uu_d, vv_d) = (f64::from(uv), f64::from(uu), f64::from(vv));
        let next_nvr = crate::native::to_float((vv_d - f64::from(nvr)) - uv_d);
        let next_ur = crate::native::to_float((uu_d - f64::from(ur_loop)) - uv_d);
        s_point = end;
        b_point = b_end;
        u = negate(u);
        v = negate(v);
        slot += 0x20;
        nvr = next_nvr;
        ur_loop = next_ur;
    }
    status
}
