use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const FLYING_COLORS_FLAG: u32 = 0x0126_a42c;
fn correct_impulse(
    e: &mut Engine,
    info: u32,
    params: u32,
    frame: u32,
    p2: f32,
    adjusted: Vec4,
    friction_term: f32,
) {
    let velocity = frame + 0x30;
    let impulse = frame + 0x40;
    store_vec(e, impulse, [0.0; 4]);
    let lane_two = x87_quiet(e.mem.f32(velocity + 8));
    let lane_one = x87_quiet(e.mem.f32(velocity + 4));
    let tangent_squared = crate::native::to_float(
        f64::from(lane_two) * f64::from(lane_two) + f64::from(lane_one) * f64::from(lane_one),
    );
    let normal_first = x87_quiet(e.mem.f32(velocity));
    let mut normal =
        crate::native::to_float(f64::from(normal_first) * f64::from(e.mem.f32(info + 0x13c)));
    if normal > p2 {
        e.mem.set_u8(params + 0x18, 1);
        normal = p2;
    }
    let row_zero = load_vec(e, info + 0x130);
    let remaining = sub(adjusted, mul(splat(normal), row_zero));
    store_vec(e, velocity, remaining);
    let u1 = f64::from(x87_quiet(e.mem.f32(velocity + 4)));
    let u2 = f64::from(x87_quiet(e.mem.f32(velocity + 8)));
    let diagonal = f64::from(x87_quiet(e.mem.f32(info + 0x158)));
    let cross_term = f64::from(e.mem.f32(info + 0x154));
    let minor_inverse = f64::from(e.mem.f32(info + 0x14c));
    let mut slide_first =
        crate::native::to_float((diagonal * u1 - u2 * cross_term) * minor_inverse);
    let middle = f64::from(x87_quiet(e.mem.f32(info + 0x144)));
    let mut slide_second = crate::native::to_float((u2 * middle - u1 * cross_term) * minor_inverse);
    let friction_squared = crate::native::to_float(
        f64::from(slide_second) * f64::from(slide_second)
            + f64::from(slide_first) * f64::from(slide_first),
    );
    let p0 = x87_quiet(e.mem.f32(params));
    let limited = crate::native::to_float(f64::from(p0) * f64::from(normal));
    let limit_squared = crate::native::to_float(f64::from(limited) * f64::from(limited));

    if limit_squared < friction_squared {
        let ratio = crate::native::to_float(f64::from(limit_squared) / f64::from(friction_squared));
        let scale = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(ratio)]).f64());
        slide_first = crate::native::to_float(f64::from(scale) * f64::from(slide_first));
        slide_second = crate::native::to_float(f64::from(scale) * f64::from(slide_second));
    }
    e.mem.set_f32(impulse + 4, x87_quiet(slide_first));
    e.mem.set_f32(impulse + 8, x87_quiet(slide_second));
    let row_one = load_vec(e, info + 0x140);
    let row_two = load_vec(e, info + 0x150);
    let remaining = load_vec(e, velocity);
    let remaining = sub(remaining, mul(splat(slide_first), row_one));
    let remaining = sub(remaining, mul(splat(slide_second), row_two));
    store_vec(e, velocity, remaining);
    let adjusted_first = f64::from(x87_quiet(e.mem.f32(velocity)));
    let mut second_normal = crate::native::to_float(
        (adjusted_first - f64::from(friction_term)) * f64::from(e.mem.f32(info + 0x13c)),
    );
    if f64::from(second_normal) < e.mem.f64(FRICTION_LIMIT) {
        second_normal = 0.0;
    }
    if f64::from(second_normal) + f64::from(normal) > f64::from(p2) {
        e.mem.set_u8(params + 0x18, 1);
        second_normal = crate::native::to_float(f64::from(p2) - f64::from(normal));
    }
    let total = crate::native::to_float(f64::from(normal) + f64::from(second_normal));
    e.mem.set_f32(impulse, total);
    let remaining = sub(load_vec(e, velocity), mul(splat(second_normal), row_zero));
    store_vec(e, velocity, remaining);
    let u2 = f64::from(x87_quiet(e.mem.f32(velocity + 8)));
    let u1 = f64::from(x87_quiet(e.mem.f32(velocity + 4)));
    let rest_squared = crate::native::to_float(u2 * u2 + u1 * u1);
    let tangent = x87_quiet(tangent_squared);
    let chosen = if tangent > rest_squared {
        rest_squared
    } else {
        tangent
    };
    let root = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(chosen)]).f64());
    let extra = crate::native::to_float(
        f64::from(root) * f64::from(e.mem.f32(info + 0x13c)) * f64::from(e.mem.f32(params + 0x14))
            + f64::from(e.mem.f32(impulse)),
    );
    e.mem.set_f32(impulse, extra);
    let reloaded = x87_quiet(e.mem.f32(impulse));
    if p2 < reloaded {
        e.mem.set_u8(params + 0x18, 1);
        e.mem.set_f32(impulse, x87_quiet(p2));
    }
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn rows_times(v: Vec4, first: Vec4, second: Vec4, third: Vec4) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(v[1]), second), mul(splat(v[0]), first)),
        mul(splat(v[2]), third),
    )
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
const FRICTION_LIMIT: u32 = 0x0101_2060;
const X87_SQRT: u32 = 0x00ec_6040;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

// Typed from 00df5f80
pub fn hk_simple_constraint_util_collide(
    e: &mut Engine,
    info: u32,
    params: u32,
    first: u32,
    second: u32,
) -> f32 {
    if e.mem.u8(FLYING_COLORS_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(FLYING_COLORS_FLAG)
            )
        );
        if e.mem.u8(FLYING_COLORS_FLAG) == 0 {
            return 0.0;
        }
    }
    e.with_stack(0x60, |e, frame| {
        let velocity = frame.addr() + 0x30;
        let impulse = frame.addr() + 0x40;
        typed_call!(FAMILY,0x00df_5e80, crate::havok::dispatch_ops::hkpsimpleconstraintutil::hk_simple_constraint_util_get_point_velocity(e, info, first, second, velocity));
        let p3 = x87_quiet(e.mem.f32(params + 0xc));
        if p3 < x87_quiet(e.mem.f32(velocity)) {
            e.mem.set_f32(velocity, p3);
            let p4 = x87_quiet(e.mem.f32(params + 0x10));
            if p4 <= p3 {
                return 0.0;
            }
        }
        // The velocity is negated and its first lane replaced.
        let signs = load_bits(e, SIGN_MASK);
        let original = load_vec(e, velocity);
        let negated: Vec4 =
            std::array::from_fn(|lane| f32::from_bits(original[lane].to_bits() ^ signs[lane]));
        store_vec(e, velocity, negated);
        let p1 = x87_quiet(e.mem.f32(params + 4));
        let negative_first = x87_quiet(e.mem.f32(velocity));
        let friction_term = crate::native::to_float(f64::from(p1) * f64::from(negative_first));
        let p4 = x87_quiet(e.mem.f32(params + 0x10));
        let new_first =
            crate::native::to_float(f64::from(negative_first) + (f64::from(p4) + f64::from(friction_term)));
        e.mem.set_f32(velocity, new_first);
        let adjusted = load_vec(e, velocity);
        let rows = [
            load_vec(e, info + 0x160),
            load_vec(e, info + 0x170),
            load_vec(e, info + 0x180),
        ];
        let p2 = x87_quiet(e.mem.f32(params + 8));
        let mut jacobian = rows_times(adjusted, rows[0], rows[1], rows[2]);
        store_vec(e, impulse, jacobian);
        let mut first_lane = x87_quiet(e.mem.f32(impulse));
        e.mem.set_u8(params + 0x18, 0);
        if p2 < first_lane {
            let ratio = crate::native::to_float(f64::from(p2) / f64::from(first_lane));
            jacobian = mul(splat(ratio), jacobian);
            store_vec(e, impulse, jacobian);
            first_lane = x87_quiet(e.mem.f32(impulse));
            e.mem.set_u8(params + 0x18, 1);
        }
        let p0 = x87_quiet(e.mem.f32(params));
        let squares = mul(jacobian, jacobian);
        let tangent_squared = crate::native::to_float(f64::from(squares[2]) + f64::from(squares[1]));
        let cone = crate::native::to_float((f64::from(p0) * f64::from(p0)) * f64::from(squares[0]));
        if cone < tangent_squared || first_lane < 0.0 {
            correct_impulse(e, info, params, frame.addr(), p2, adjusted, friction_term);
        }
        // The value left on the x87 stack is the impulse's first lane.
        let result = x87_quiet(e.mem.f32(impulse));
        typed_call!(FAMILY,0x00df_5d20, crate::havok::dispatch_ops::hkpsimpleconstraintutil::apply_impulse_moves_both_records_and_clears_the_fourth_lanes(e, info, impulse, first, second));
        result
    })
}
