use super::{load_vec, store_vec, sum3, zip_with};
use engine_core::prelude::*;

fn supporting_vertex_id(e: &mut Engine, this: u32, direction: Vec4) -> u32 {
    let a = load_vec(e, this + VERTEX_A);
    let b = load_vec(e, this + VERTEX_B);
    let direction_u = load_vec(e, this + DIRECTION_U);
    let direction_v = load_vec(e, this + DIRECTION_V);
    let span = zip_with(b, a, |p, q| p - q);
    let along_u = dot3(direction, direction_u);
    let along_v = dot3(direction, direction_v);

    let squared = crate::native::to_float(
        f64::from(along_u) * f64::from(along_u) + f64::from(along_v) * f64::from(along_v),
    );
    let tiny: f32 = e.global(TINY_LENGTH_SQUARED);

    let (along_v, along_u, v_not_negative) = if squared < tiny || squared.is_nan() {
        (0.0f32, 1.0f32, 1u32)
    } else {
        let length = x87_sqrt(e, squared);
        let inverse = crate::native::to_float(1.0 / f64::from(length));
        let along_v = crate::native::to_float(f64::from(along_v) * f64::from(inverse));
        let along_u = crate::native::to_float(f64::from(inverse) * f64::from(along_u));
        (along_v, along_u, (0.0 <= along_v) as u32)
    };
    let u_not_negative = (along_u >= 0.0) as u32;
    let abs_u = along_u.abs();
    let abs_v = along_v.abs();
    let (u_is_larger, smaller) = if abs_u >= abs_v {
        (1u32, abs_v)
    } else {
        (0u32, abs_u)
    };
    let along_axis = dot3(direction, span);
    let backwards = (along_axis <= 0.0) as u32;
    let slope: f32 = e.global(INDEX_SLOPE);
    let offset: f32 = e.global(INDEX_OFFSET);
    let bias: f64 = e.global(INDEX_BIAS);
    let scaled = ((f64::from(slope) * f64::from(smaller)) - f64::from(offset)) + bias;
    let step = fistp(crate::native::to_float(scaled));
    let high = u_is_larger + 2 * (u_not_negative + 2 * (v_not_negative + 2 * backwards));
    (high << 4).wrapping_add(u32::from_ne_bytes(step.to_ne_bytes()))
}
fn vertex_from_id(e: &mut Engine, this: u32, id: u32) -> Vec4 {
    let bits = id & 0xffff;
    let half: f64 = e.global(HALF_DOUBLE);
    let scale: f32 = e.global(ID_ANGLE_SCALE);
    let step = crate::native::to_float((bits & 0xf) as f64 + half);
    let first = crate::native::to_float(f64::from(step) * f64::from(scale));
    let remainder = crate::native::to_float(1.0 - f64::from(first) * f64::from(first));
    let second = x87_sqrt(e, remainder);
    let (mut factor_u, mut factor_v) = if bits & 0x10 != 0 {
        (second, first)
    } else {
        (first, second)
    };
    if bits & 0x40 == 0 {
        factor_v = -factor_v;
    }
    if bits & 0x20 == 0 {
        factor_u = -factor_u;
    }
    let direction_u = load_vec(e, this + DIRECTION_U);
    let direction_v = load_vec(e, this + DIRECTION_V);
    let radius = e.mem.f32(this + CYLINDER_RADIUS);
    let end = load_vec(e, this + 0x10 * (3 - ((bits >> 7) & 1)));
    std::array::from_fn(|lane| {
        ((factor_v * direction_v[lane]) + (factor_u * direction_u[lane])) * radius + end[lane]
    })
}
const CYLINDER_RADIUS: u32 = 0x14;
const DIRECTION_U: u32 = 0x40;
const DIRECTION_V: u32 = 0x50;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
const INDEX_BIAS: u32 = 0x0103_c7c8;
const INDEX_OFFSET: u32 = 0x011b_5be8;
const INDEX_SLOPE: u32 = 0x011b_5be0;
const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
type Vec4 = [f32; 4];
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
fn fistp(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}
fn x87_sqrt(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(e.call(X87_SQRT, &args![f64::from(value)]).f64())
}

const X87_SQRT: u32 = 0x00ec_6040;

const HALF: u32 = 0x0101_6248;
// Typed from 00d57400
pub fn hkp_cylinder_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let direction = load_vec(e, direction.addr());
    let id = supporting_vertex_id(e, this.addr(), direction);
    let vertex = vertex_from_id(e, this.addr(), id);
    store_vec(e, out.addr(), vertex);
    e.mem.set_u32(out.addr() + 0xc, id | 0x3f00_0000);
}

// Typed from 00d57830
pub fn hkp_cylinder_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    let a = load_vec(e, this.addr() + VERTEX_A);
    let b = load_vec(e, this.addr() + VERTEX_B);
    let half: f32 = e.global(HALF);
    let sum = zip_with(b, a, |p, q| p + q);
    store_vec(e, out.addr(), sum.map(|lane| half * lane));
}
