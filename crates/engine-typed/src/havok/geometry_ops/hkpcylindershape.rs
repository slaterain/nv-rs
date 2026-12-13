use super::{load_vec, store_vec, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const PROFILE_BEGIN_CYLINDER: u32 = 0x010d_0f70;
const PROFILE_END: u32 = 0x010c_41f8;
fn cast_ray_against_cylinder(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    output: Ptr,
    scratch: Ptr,
) -> bool {
    let me = this.addr();
    let out = output.addr();
    let from_address = input.addr() + RAY_FROM;
    let to_address = input.addr() + RAY_TO;
    let base = scratch.addr();
    let (p0_address, p1_address) = (base + 0x30, base + 0x40);
    let (distance_address, parameter_address, spare_address) =
        (base + 0x24, base + 0x28, base + 0x2c);
    let (axis_direction_address, ray_direction_address) = (base + 0x60, base + 0x70);
    let closest_address = base + 0x80;
    let (vector_b_address, vector_a_address) = (base + 0x90, base + 0xa0);

    let reach = crate::native::to_float(
        f64::from(e.mem.f32(me + CYLINDER_RADIUS)) + f64::from(e.mem.f32(me + CONVEX_RADIUS)),
    );
    let direction_u = load_vec(e, me + DIRECTION_U);
    let direction_v = load_vec(e, me + DIRECTION_V);
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let scale = e.mem.f32(me + CONVEX_RADIUS);
    let cross = zip_with(
        zip_with(
            shuffle_zxy(direction_u),
            shuffle_yzx(direction_v),
            |p, q| p * q,
        ),
        zip_with(
            shuffle_yzx(direction_u),
            shuffle_zxy(direction_v),
            |p, q| p * q,
        ),
        |p, q| p - q,
    );
    let offset = cross.map(|lane| lane * scale);
    let p0 = zip_with(a, offset, |p, q| p + q);
    let p1 = zip_with(b, offset, |p, q| p - q);
    store_vec(e, p0_address, p0);
    store_vec(e, p1_address, p1);
    e.call(
        CLOSEST_POINT_ON_SEGMENT,
        &args![from_address, p0_address, p1_address, closest_address],
    );

    let from = load_vec(e, from_address);
    let to = load_vec(e, to_address);
    let closest = load_vec(e, closest_address);
    let to_closest = zip_with(from, closest, |p, q| p - q);

    let distance = sum3(zip_with(to_closest, to_closest, |p, q| p * q)).sqrt();
    if reach > distance {
        let segment = zip_with(p1, p0, |p, q| p - q);
        let behind_start = sum3(zip_with(
            zip_with(from, p0, |p, q| p - q),
            segment,
            |p, q| p * q,
        ));
        if 0.0 < behind_start {
            let past_end = sum3(zip_with(
                zip_with(from, p1, |p, q| p - q),
                segment,
                |p, q| p * q,
            ));
            if 0.0 > past_end {
                return false;
            }
        }
    }

    let large_distance = x87_quiet(e.global::<f32>(LARGE_DISTANCE));
    e.mem.set_f32(distance_address, large_distance);
    let ray_direction = zip_with(to, from, |p, q| p - q);
    let axis_direction = zip_with(p1, p0, |p, q| p - q);
    store_vec(e, ray_direction_address, ray_direction);
    store_vec(e, axis_direction_address, axis_direction);
    e.call(
        CLOSEST_POINTS_WRAPPER,
        &args![
            from_address,
            ray_direction_address,
            p0_address,
            axis_direction_address,
            distance_address,
            parameter_address,
            spare_address,
            vector_a_address,
            vector_b_address
        ],
    );

    let reach_squared = f64::from(reach) * f64::from(reach);
    let distance_squared = x87_quiet(e.mem.f32(distance_address));
    if f64::from(distance_squared) > reach_squared {
        return false;
    }

    let epsilon: f32 = e.global(EPSILON);
    let axis_length_squared = sum3(zip_with(axis_direction, axis_direction, |p, q| p * q));

    if !(epsilon)
        .partial_cmp(&(axis_length_squared))
        .is_some_and(|order| order.is_lt())
    {
        return false;
    }

    let inverse = inverse_length(e, axis_length_squared);
    let axis = axis_direction.map(|lane| inverse * lane);
    let axis_length = axis_length_squared * inverse;

    let product = zip_with(ray_direction, axis, |p, q| p * q);
    let along_axis = sum3(product);
    let minus_along = x87_quiet(-along_axis);
    let perpendicular = zip_with(axis, ray_direction, |u, d| minus_along * u + d);
    let perpendicular_squared = sum3(zip_with(perpendicular, perpendicular, |p, q| p * q));
    let entry = if perpendicular_squared == 0.0 {
        x87_quiet(e.global::<f32>(MINUS_ONE))
    } else {
        let parameter = f64::from(x87_quiet(e.mem.f32(parameter_address)));
        let numerator = crate::native::to_float(reach_squared - f64::from(distance_squared));
        let inverse_perpendicular = inverse_length(e, perpendicular_squared);
        let root = x87_sqrt(e, numerator);
        let scaled = crate::native::to_float(f64::from(root) * f64::from(inverse_perpendicular));
        crate::native::to_float(parameter - f64::from(scaled))
    };

    let nearest = e.mem.f32(out + OUT_HIT_FRACTION);
    if (nearest < entry) != (nearest == entry) {
        return false;
    }

    let ones = load_vec(e, ONES);
    let point = interpolate(ones, from, to, entry);
    let a_along = sum3(zip_with(axis, p0, |p, q| p * q));
    let point_along = sum3(zip_with(point, axis, |p, q| p * q));
    let height = crate::native::to_float(f64::from(point_along) - f64::from(a_along));

    if entry >= 0.0 && height > 0.0 && height < axis_length {
        let fraction = crate::native::to_float(f64::from(height) / f64::from(axis_length));
        e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(entry));
        let on_axis = interpolate(ones, p0, p1, fraction);
        let normal = zip_with(point, on_axis, |p, q| p - q);
        let normal_inverse = inverse_length(e, sum3(zip_with(normal, normal, |p, q| p * q)));
        let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
        store_vec(
            e,
            out + OUT_NORMAL,
            normal.map(|lane| normal_inverse * lane),
        );
        e.mem.set_u32(
            out.wrapping_add(key_index.wrapping_mul(4))
                .wrapping_add(OUT_SHAPE_KEYS),
            0xffff_ffff,
        );
        return true;
    }

    let from_along = sum3(zip_with(from, axis, |p, q| p * q));
    let (side, end) = if from_along < a_along {
        (x87_quiet(e.global::<f32>(MINUS_ONE)), p0)
    } else {
        let far_plane = crate::native::to_float(f64::from(axis_length) + f64::from(a_along));

        if !(far_plane)
            .partial_cmp(&(from_along))
            .is_some_and(|order| order.is_lt())
        {
            return false;
        }
        (1.0f32, p1)
    };
    let to_end_along = sum3(zip_with(zip_with(end, from, |p, q| p - q), axis, |p, q| {
        p * q
    }));

    let plane_distance = crate::native::to_float(
        (f64::from(to_end_along) * f64::from(side)) * std::hint::black_box(-1.0),
    );
    if plane_distance < 0.0 {
        return false;
    }
    let negated_side = f64::from(side) * std::hint::black_box(-1.0);
    let approach = crate::native::to_float(negated_side * f64::from(sum3(product)));
    let scaled_nearest = f64::from(approach) * f64::from(nearest);

    let plane_distance_wide = f64::from(plane_distance);
    if (scaled_nearest < plane_distance_wide) != (scaled_nearest == plane_distance_wide) {
        return false;
    }
    let fraction = crate::native::to_float(plane_distance_wide / f64::from(approach));
    let at_plane = interpolate(ones, from, to, fraction);
    let in_plane = zip_with(at_plane, end, |p, q| p - q);
    let radial_squared = sum3(zip_with(in_plane, in_plane, |p, q| p * q));
    if f64::from(radial_squared) > reach_squared {
        return false;
    }
    let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(fraction));
    store_vec(e, out + OUT_NORMAL, axis.map(|lane| side * lane));
    e.mem.set_u32(
        out.wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const CLOSEST_POINTS_WRAPPER: u32 = 0x00d2_2700;
const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_24c0;
const CONVEX_RADIUS: u32 = 0x10;
const CYLINDER_RADIUS: u32 = 0x14;
const DIRECTION_U: u32 = 0x40;
const DIRECTION_V: u32 = 0x50;
const EPSILON: u32 = 0x0104_da4c;
const LARGE_DISTANCE: u32 = 0x0104_da48;
const MINUS_ONE: u32 = 0x0101_2054;
const ONES: u32 = 0x010e_c7f0;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_NORMAL: u32 = 0x00;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const PROFILE_SLOT: u32 = 0x0126_835c;
const RAY_FROM: u32 = 0x00;
const RAY_TO: u32 = 0x10;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
fn interpolate(ones: Vec4, start: Vec4, end: Vec4, fraction: f32) -> Vec4 {
    std::array::from_fn(|lane| (ones[lane] - fraction) * start[lane] + end[lane] * fraction)
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

fn shuffle_yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn x87_sqrt(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(e.call(X87_SQRT, &args![f64::from(value)]).f64())
}

const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
type Vec4 = [f32; 4];
const X87_SQRT: u32 = 0x00ec_6040;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00d57d50
pub fn hkp_cylinder_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CYLINDER);
    let hit = e.with_stack(0xc0, |e, scratch| {
        cast_ray_against_cylinder(e, this, input, output, scratch)
    });
    e.mem.set_u8(result.addr(), u8::from(hit));
    profile_record(e, PROFILE_END);
    result
}
