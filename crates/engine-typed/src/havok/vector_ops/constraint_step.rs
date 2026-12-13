use crate::{
    crt,
    native::{float_precision, round_to_24_bits, to_float},
};
use engine_core::{typed_call, Engine};

fn float(v: f64) -> f64 {
    f64::from(to_float(v))
}
fn root(e: &mut Engine, v: f64) -> f64 {
    float(typed_call!(
        crt::FAMILY,
        0x00ec_6040,
        crt::math::ci_sqrt(e, v)
    ))
}

// Typed from 00e59700
pub fn advance_constraint(e: &mut Engine, table: u32, state: u32, out: u32) {
    let single = float_precision();
    let product = |a: f64, b: f64| {
        if single {
            round_to_24_bits(a * b)
        } else {
            a * b
        }
    };
    let squared = |a, b| product(a, a) + product(b, b);
    let read = |e: &Engine, off| f64::from(e.mem.f32(state + off));
    let one = f64::from_bits(e.mem.u64(0x0101_2070));
    let x = float(read(e, 0x94) * read(e, 0x84));
    let y = float(read(e, 0x90) * read(e, 0x80));
    e.mem.set_f32(out + 0x1c, to_float(x));
    e.mem.set_f32(out + 0x20, to_float(y));
    let length = squared(x, y);
    if (if single {
        round_to_24_bits(length)
    } else {
        length
    }) < one
    {
        e.mem.set_f32(
            state + 0x98,
            to_float(f64::from_bits(e.mem.u64(0x0101_2060))),
        );
        return;
    }
    // Find the two samples bracketing the unit circle.
    let t = |i: u32| f64::from(e.mem.f32(table + 4 * i));
    let mut a = float(t(17) * x);
    let mut b = float(t(0) * y);
    let mut length = float(squared(a, b));
    let mut previous = (0., 0., 0.);
    for index in 1..16 {
        if length > one {
            break;
        }
        previous = (a, b, length);
        a = float(t(16) * a);
        b = float(t(index) * y);
        length = float(squared(a, b));
    }
    let (pa, pb, prior_length) = previous;
    let above = float(root(e, length) - one);
    let below = float(root(e, prior_length) - one);
    let epsilon = f64::from(e.mem.f32(0x0104_da4c));
    let nonzero = |v: f64| if v.abs() < epsilon { epsilon } else { v };
    let inverse = float(one / nonzero(float(above - below)));
    let current = float(-below * inverse);
    let prior = float(above * inverse);
    let low = f64::from(e.mem.f32(0x010e_c9e8));
    let high = f64::from(e.mem.f32(0x0105_6528));
    let blend = |a, b| {
        let v = float(product(prior, a) + product(current, b));
        if v < low {
            low
        } else if v > high {
            high
        } else {
            v
        }
    };
    let z = float(read(e, 0x8c) * blend(pa, a));
    let w = float(read(e, 0x88) * blend(pb, b));
    let leftover = float(read(e, 0x84) - z);
    let delta = float(read(e, 0x80) - w);
    e.mem.set_f32(state + 0x84, to_float(z));
    e.mem.set_f32(state + 0x98, to_float(delta));
    e.mem.set_f32(state + 0x80, to_float(w));
    let sum = nonzero(float(squared(read(e, 0x68), read(e, 0x60))));
    let v1 = float(product(read(e, 0x7c), delta) * read(e, 0x88));
    let v2 = float(product(read(e, 0x74), leftover) * read(e, 0x8c));
    let norm = root(e, float(float(squared(v2, v1)) * float(one / sum)));
    e.mem.set_f32(out + 8, to_float(norm));
}
