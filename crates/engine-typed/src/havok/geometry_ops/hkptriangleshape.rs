use super::layouts::HkpTriangleShape;
use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const NEXT_VERTEX_INDEX_TABLE: u32 = 0x011b_3b50;
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
const VERTEX_C: u32 = 0x40;
const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
const WELDING_ROWS: u32 = 0x0126_9210;
const WELD_FACTOR_TABLE: u32 = 0x011b_3b38;
fn inverse_rotate(columns: [Vec4; 3], v: Vec4) -> Vec4 {
    let lower = unpcklps(columns[0], columns[1]);
    let upper = unpckhps(columns[0], columns[1]);
    let x_table = movlhps(lower, columns[2]);
    let y_table = shufps(movhlps(x_table, lower), columns[2], 0xd4);
    let z_table = shufps(upper, columns[2], 0xe4);
    std::array::from_fn(|lane| (v[1] * y_table[lane] + v[0] * x_table[lane]) + v[2] * z_table[lane])
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let inverse = inverse_length(e, dot3(v, v));
    v.map(|lane| inverse * lane)
}
fn weld_blend(t: Vec4, en: Vec4, a: f32, b: f32) -> Vec4 {
    let crossed = cross(en, t);
    std::array::from_fn(|lane| crossed[lane] * b + a * t[lane])
}
fn cross(x: Vec4, y: Vec4) -> Vec4 {
    let left = zip_with(shufps(x, x, 0xc9), shufps(y, y, 0xd2), |p, q| p * q);
    let right = zip_with(shufps(x, x, 0xd2), shufps(y, y, 0xc9), |p, q| p * q);
    zip_with(left, right, |p, q| p - q)
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
type Vec4 = [f32; 4];

fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
const PROFILE_BEGIN_CAST_RAY: u32 = 0x010c_e1d0;
fn triangle_cast(e: &mut Engine, me: u32, input: u32, out: u32) -> bool {
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let c = load_vec(e, me + VERTEX_C);
    let from = load_vec(e, input);
    let to = load_vec(e, input + 0x10);
    let ab = zip_with(b, a, |p, q| p - q);
    let ac = zip_with(c, a, |p, q| p - q);
    let normal = cross(ab, ac);
    let plane = dot3(a, normal);
    let from_dot = dot3(from, normal);
    let to_dot = dot3(to, normal);

    let u = crate::native::to_float(from_dot as f64 - plane as f64);
    let v = crate::native::to_float(to_dot as f64 - plane as f64);
    let product = u as f64 * v as f64;

    let crossing = product < 0.0 || product.is_nan() || (u == 0.0 && v != 0.0);
    if !crossing {
        return false;
    }
    let difference = crate::native::to_float(u as f64 - v as f64);
    let fraction = crate::native::to_float(u as f64 / difference as f64);
    let old_fraction = e.mem.f32(out + OUT_HIT_FRACTION);
    if fraction >= old_fraction || fraction.is_nan() || old_fraction.is_nan() {
        return false;
    }
    let normal_squared = dot3(normal, normal);
    let ones = load_vec(e, ONES_CAST_RAY);
    let point: Vec4 =
        std::array::from_fn(|lane| (ones[lane] - fraction) * from[lane] + to[lane] * fraction);
    let to_a = zip_with(a, point, |p, q| p - q);
    let to_b = zip_with(b, point, |p, q| p - q);
    let to_c = zip_with(c, point, |p, q| p - q);
    let factor: f64 = e.global(EDGE_THRESHOLD_FACTOR);
    let threshold = crate::native::to_float(normal_squared as f64 * factor);

    let inside_a = dot3(cross(to_a, to_b), normal);
    if !(threshold)
        .partial_cmp(&(inside_a))
        .is_some_and(|order| order.is_le())
    {
        return false;
    }
    let inside_b = dot3(cross(to_b, to_c), normal);
    if !(inside_b)
        .partial_cmp(&(threshold))
        .is_some_and(|order| order.is_ge())
    {
        return false;
    }
    let inside_c = dot3(cross(to_c, to_a), normal);
    if !(inside_c)
        .partial_cmp(&(threshold))
        .is_some_and(|order| order.is_ge())
    {
        return false;
    }
    e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(fraction));

    let facing = if u > 0.0 {
        normal
    } else {
        normal.map(|lane| -lane)
    };
    let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
    store_vec(e, out, normalised(e, facing));
    e.mem.set_u32(
        out.wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}
const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;
const ONES_CAST_RAY: u32 = 0x010e_c7f0;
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
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d203f0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_triangle_shape_weld_contact_point_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    feature_points: Ptr,
    num_feature_points: Ptr,
    contact_point: Ptr,
    this_transform: Ptr,
    colliding_shape: Ptr,
    colliding_transform: Ptr,
    separating_normal: Ptr,
) -> u32 {
    let me = this.addr();
    let welding_type = e.get(this, HkpTriangleShape::m_weldingType) as u32;
    if welding_type == 6 {
        return 2;
    }
    let points = feature_points.addr();
    let count = e.mem.u8(num_feature_points.addr());
    let first_id = e.mem.u16(points) as u32;
    let mut vertex = e.mem.u32(VERTEX_INDEX_TABLE + 4 * first_id);
    if count > 1 {
        let second_id = e.mem.u16(points + 2) as u32;
        let mut other = e.mem.u32(VERTEX_INDEX_TABLE + 4 * second_id);
        if count == 3 {
            let third_id = e.mem.u16(points + 4) as u32;
            if second_id + third_id + first_id == 3 {
                return 2;
            }
            if other == vertex {
                other = e.mem.u32(VERTEX_INDEX_TABLE + 4 * third_id);
            }
            e.mem.set_u8(num_feature_points.addr(), 2);
            e.mem.set_u16(
                points,
                u16::from_le_bytes([vertex.to_le_bytes()[0], vertex.to_le_bytes()[1]]),
            );
            e.mem.set_u16(
                points + 2,
                u16::from_le_bytes([other.to_le_bytes()[0], other.to_le_bytes()[1]]),
            );
        }
        if e.mem.u32(NEXT_VERTEX_INDEX_TABLE + 4 * vertex) != other {
            vertex = other;
        }
    }
    let separating = separating_normal.addr();
    let normal_in = load_vec(e, separating);
    let transform = this_transform.addr();
    let columns: [Vec4; 3] = std::array::from_fn(|index| {
        load_vec(
            e,
            transform + 0x10 * u32::try_from(index).expect("index fits in a game word"),
        )
    });
    // The separating normal in shape space.
    let local_normal = inverse_rotate(columns, normal_in);
    let triangle_normal = e.with_stack(0x10, |e, scratch| {
        typed_call!(
            FAMILY,
            0x00d1_ff80,
            crate::havok::dispatch_ops::hkptriangleshape::the_unit_normal_of_three_points(
                e,
                Ptr::<()>::new(me + VERTEX_A),
                Ptr::<()>::new(me + VERTEX_B),
                Ptr::<()>::new(me + VERTEX_C),
                scratch
            )
        );
        load_vec(e, scratch.addr())
    });
    let along = x87_quiet(dot3(triangle_normal, local_normal));
    // `FABS`, then `FMUL` by the distance in the `w` lane.
    let scaled = crate::native::to_float(along.abs() as f64 * normal_in[3] as f64);
    let next_vertex = e.mem.u32(NEXT_VERTEX_INDEX_TABLE + 4 * vertex);
    let edge_end = load_vec(e, me.wrapping_add(next_vertex.wrapping_add(2) << 4));
    let edge_start = load_vec(e, me.wrapping_add(vertex.wrapping_add(2) << 4));
    let edge_unit = normalised(e, zip_with(edge_end, edge_start, |p, q| p - q));
    let welding_info = e.get(this, HkpTriangleShape::m_weldingInfo) as u32;
    // `AL * 5` in eight bits, then the shift count masked to five bits.
    let shift = (vertex.to_le_bytes()[0]).wrapping_mul(5) as u32 & 0x1f;
    let feature = (welding_info >> shift) & 0x1f;
    let row = WELDING_ROWS + 24 * feature;
    let row_value = |e: &Engine, index: u32| -> f32 { e.mem.f32(row + 4 * index) };

    if welding_type == 5 {
        // `row[0] <= s`: 1, else `row[2] <= s`: 0, `row[3] <= s`: 2,
        // `row[4] <= s`: 4, else 3.
        let column = if row_value(e, 0) <= along {
            1
        } else if row_value(e, 2) <= along {
            0
        } else if row_value(e, 3) <= along {
            2
        } else if row_value(e, 4) <= along {
            4
        } else {
            3
        };
        match column {
            2 => return 0,
            1 | 3 => return 2,
            _ => {}
        }
        if e.mem.u8(num_feature_points.addr()) == 1 {
            return 0;
        }
        let blended = weld_blend(
            triangle_normal,
            edge_unit,
            row_value(e, column),
            row_value(e, column + 1),
        );
        let unit = normalised(e, blended);
        // The part of the shape-space normal in the plane of the edge and
        // the blended direction.
        let dot_edge = dot3(edge_unit, local_normal);
        let dot_unit = dot3(unit, local_normal);
        let projected: Vec4 =
            std::array::from_fn(|lane| dot_edge * edge_unit[lane] + dot_unit * unit[lane]);
        let nvec = normalised(e, projected);
        let rotated = e.with_stack(0x20, |e, scratch| {
            let local = scratch.addr();
            store_vec(e, local + 0x10, nvec);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(local),
                    this_transform,
                    Ptr::new(local + 0x10)
                )
            );
            load_vec(e, local)
        });
        store_vec(e, separating, rotated);
        e.mem.set_f32(separating + 0xc, x87_quiet(scaled));
        return 1;
    }

    // Types 0 to 4: the row's column `m_weldingType` has to be above
    // (type 0) or below `t . wn`, else the contact is left alone.
    if welding_type == 0 {
        if !(row_value(e, 0))
            .partial_cmp(&(along))
            .is_some_and(|order| order.is_gt())
        {
            return 2;
        }
    } else if !(row_value(e, welding_type))
        .partial_cmp(&(along))
        .is_some_and(|order| order.is_lt())
    {
        return 2;
    }
    let blended = weld_blend(
        triangle_normal,
        edge_unit,
        row_value(e, welding_type),
        row_value(e, welding_type + 1),
    );
    let nvec = normalised(e, blended);
    let outcome = e.with_stack(0x30, |e, scratch| {
        let local = scratch.addr();
        store_vec(e, local, nvec);
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(local), this_transform, Ptr::new(local)));
        let rotated = load_vec(e, local);
        if e.get(this, HkpTriangleShape::m_isExtruded) != 0 {
            // The contact point in shape space against vertex A, along the
            // triangle normal scaled by the table entry of the type.
            let scale = e.mem.f32(WELD_FACTOR_TABLE + 4 * welding_type);
            let scaled_normal = triangle_normal.map(|lane| scale * lane);
            typed_call!(FAMILY,0x00c7_f690, crate::havok::sdk::hkvector4::set_transformed_inverse_pos(e, Ptr::new(local + 0x20), this_transform, contact_point));
            let point = load_vec(e, local + 0x20);
            let vertex_a = load_vec(e, me + VERTEX_A);
            let measured = dot3(zip_with(point, vertex_a, |p, q| p - q), scaled_normal);
            let minimum = typed_call!(FAMILY,0x00c9_e0f0, crate::havok::sdk::support_90_min_returns_a_only_when_b_is_greater::min_returns_a_only_when_b_is_greater(e, x87_quiet(measured), x87_quiet(scaled)));
            Some((rotated, x87_quiet(minimum)))
        } else {
            e.vcall(colliding_shape.addr(), 0x44, &args![local + 0x20]);
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(local + 0x20), colliding_transform, Ptr::new(local + 0x20)));
            let centre = load_vec(e, local + 0x20);
            let point = load_vec(e, contact_point.addr());
            let side = dot3(zip_with(point, centre, |p, q| p - q), rotated);
            // `MOVMSKPS` / `TEST CL,1`: the sign bit of the sum.
            side.is_sign_negative().then_some((rotated, scaled))
        }
    });
    let Some((normal_out, distance_out)) = outcome else {
        return 0;
    };
    store_vec(e, separating, normal_out);
    e.mem.set_f32(separating + 0xc, x87_quiet(distance_out));
    1
}

// Typed from 00d20a70
pub fn hkp_triangle_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let hit = triangle_cast(e, this.addr(), input.addr(), output.addr());
    profile_record(e, PROFILE_END);
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
