use super::{load_vec, splat, store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
const FRACTION_START: u32 = 0x0104_da48;
const TOLERANCE: u32 = 0x0101_7d00;
const ZERO_VECTOR: u32 = 0x010c_7160;
fn andps(a: V, b: V) -> V {
    std::array::from_fn(|lane| f32::from_bits(a[lane].to_bits() & b[lane].to_bits()))
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn ld(e: &Engine, at: u32) -> V {
    load_vec(e, at)
}
fn st(e: &mut Engine, at: u32, v: V) {
    store_vec(e, at, v);
}
type V = Vec4;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
// Typed from 00cd8a50
pub fn single_cast_places_the_position(
    e: &mut Engine,
    this: Ptr,
    query: Ptr,
    point: Ptr,
    second: Ptr,
    out_position: Ptr,
    out_normal: Ptr,
) -> bool {
    let me = this.addr();
    let query = query.addr();
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let r_bits = x87_quiet_bits(e.mem.u32(me + 0x7c));
        e.mem.set_u32(f + 0xc, r_bits);
        let direction = ld(e, me + 0x40);
        let origin = ld(e, point.addr());
        let x_bits = x87_quiet_bits(e.mem.u32(me + 0x80));
        e.mem.set_u32(f + 0x1c, x_bits);
        let one_sided = e.mem.u8(query + 0x84) == 0;
        let x = x87_load32(x_bits);
        let collidable = e.mem.u32(query + 0x64);
        let reach_bits = store_float(rounded(x + x87_m32(r_bits)));
        e.mem.set_u32(f + 0x1c, reach_bits);
        e.mem
            .set_u32(f + 0x10, x87_quiet_bits(e.mem.u32(FRACTION_START)));
        let minus_x_bits = store_float(-x);
        e.mem.set_u32(f + 0x14, minus_x_bits);
        e.mem.set_u32(f + 0x18, x87_quiet_bits(minus_x_bits));
        let minus_x = f32::from_bits(e.mem.u32(f + 0x18));
        let radius = f32::from_bits(e.mem.u32(f + 0xc));
        let end = addps(mulps(splat(minus_x), direction), origin);
        st(e, f + 0x34, end);
        let start = addps(mulps(splat(radius), direction), origin);
        st(e, f + 0x24, start);
        let reply = if one_sided {
            e.vcall(
                collidable,
                8,
                &args![f + 0xb, f + 0x24, f + 0x34, f + 0x10, f + 0x54],
            )
        } else {
            let extra = e.mem.u32(query + 0x80);
            e.vcall(
                collidable,
                4,
                &args![f + 0xa, f + 0x24, f + 0x34, extra, f + 0x10, f + 0x54],
            )
        };
        let hit_first = e.mem.u8(reply.u32()) != 0;
        e.mem
            .set_u32(f + 0x18, x87_quiet_bits(e.mem.u32(FRACTION_START)));
        let other = ld(e, second.addr());
        let again = ld(e, point.addr());
        let mask = ABSOLUTE_MASK;
        let distance = andps(subps(other, again), ld(e, mask));
        let tolerance = e.mem.f32(TOLERANCE);
        let near = (0..3).all(|lane| distance[lane] <= tolerance);
        let mut hit_second = false;
        if !near {
            let nx_bits = x87_quiet_bits(e.mem.u32(f + 0x14));
            e.mem.set_u32(f + 0x14, nx_bits);
            let direction = ld(e, me + 0x40);
            let collidable = e.mem.u32(query + 0x64);
            let nx = f32::from_bits(e.mem.u32(f + 0x14));
            let end = addps(mulps(splat(nx), direction), other);
            st(e, f + 0x34, end);
            let radius = f32::from_bits(e.mem.u32(f + 0xc));
            let start = addps(mulps(splat(radius), direction), other);
            st(e, f + 0x24, start);
            let reply = if one_sided {
                e.vcall(
                    collidable,
                    8,
                    &args![f + 0xa, f + 0x24, f + 0x34, f + 0x14, f + 0x44],
                )
            } else {
                let extra = e.mem.u32(query + 0x80);
                e.vcall(
                    collidable,
                    4,
                    &args![f + 0xb, f + 0x24, f + 0x34, extra, f + 0x14, f + 0x44],
                )
            };
            hit_second = e.mem.u8(reply.u32()) != 0;
            if hit_second {
                let direction = ld(e, me + 0x40);
                let normal = ld(e, f + 0x44);
                let slope = sum_of_three(mulps(direction, normal));
                e.mem.set_u32(f + 0x20, slope.to_bits());
                let slope = x87_load32(slope.to_bits());
                // `FCOM` of the slope with 0.0: only a slope above zero (or a NaN) goes on.
                if slope <= 0.0 {
                    hit_second = false;
                } else {
                    let start = ld(e, f + 0x24);
                    let nx = f32::from_bits(e.mem.u32(f + 0x14));
                    let end = ld(e, f + 0x34);
                    let along = addps(mulps(splat(nx), subps(end, start)), start);
                    let s_r = sum_of_three(mulps(along, normal));
                    let neg_s_r = ld(e, ZERO_VECTOR)[0] - s_r;
                    e.mem.set_u32(f + 0x18, neg_s_r.to_bits());
                    let origin = ld(e, point.addr());
                    let radius = f32::from_bits(e.mem.u32(f + 0xc));
                    let moved = addps(mulps(splat(radius), direction), origin);
                    let s_p = sum_of_three(mulps(moved, normal));
                    e.mem.set_u32(f + 0x20, s_p.to_bits());
                    let sum = rounded(x87_load32(s_p.to_bits()) + x87_m32(neg_s_r.to_bits()));
                    let numerator_bits = store_float(-sum);
                    e.mem.set_u32(f + 0x20, numerator_bits);
                    let numerator = x87_load32(numerator_bits);
                    let reach = -x87_load32(e.mem.u32(f + 0x1c));
                    let denominator_bits = store_float(rounded(slope * reach));
                    e.mem.set_u32(f + 0x20, denominator_bits);
                    let t2 = rounded(numerator / x87_m32(denominator_bits));
                    e.mem.set_u32(f + 0x18, store_float(t2));
                }
            }
        }
        let second_fraction = x87_load32(e.mem.u32(f + 0x18));
        let fraction;
        if !hit_first {
            if !hit_second {
                return false;
            }
            copy_vector(e, f + 0x44, out_normal.addr());
            fraction = second_fraction;
        } else {
            let first_fraction = x87_load32(e.mem.u32(f + 0x10));
            if first_fraction > second_fraction {
                copy_vector(e, f + 0x44, out_normal.addr());
                fraction = second_fraction;
            } else {
                copy_vector(e, f + 0x54, out_normal.addr());
                fraction = first_fraction;
            }
        }
        e.mem.set_u32(f + 0x18, store_float(fraction));
        let t = x87_load32(e.mem.u32(f + 0x18));
        let scaled = rounded(t * x87_m32(e.mem.u32(f + 0x1c)));
        let moved = rounded(scaled - x87_m32(e.mem.u32(f + 0xc)));
        e.mem.set_u32(f + 0x20, store_float(moved));
        let negated = -x87_load32(e.mem.u32(f + 0x20));
        e.mem.set_u32(f + 0x20, store_float(negated));
        let scale = f32::from_bits(e.mem.u32(f + 0x20));
        let direction = ld(e, me + 0x40);
        let origin = ld(e, point.addr());
        st(
            e,
            out_position.addr(),
            addps(mulps(splat(scale), direction), origin),
        );
        true
    })
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
