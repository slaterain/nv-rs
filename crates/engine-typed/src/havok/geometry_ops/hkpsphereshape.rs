use super::layouts::HkpSphereShape;
use super::{load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROFILE_BEGIN_CAST_RAY: u32 = 0x010c_b5f4;
const PROFILE_END: u32 = 0x010c_41f8;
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
fn sphere_cast(e: &mut Engine, radius: f32, rays: u32, out: u32) -> bool {
    let radius_squared = crate::native::to_float(radius as f64 * radius as f64);
    let from = load_vec(e, rays);
    let to = load_vec(e, rays + 0x10);
    let direction = zip_with(to, from, |t, f| t - f);

    let along = x87_quiet(dot3(from, direction));

    if along >= 0.0 {
        return false;
    }
    let length_squared = dot3(direction, direction);
    let hundred: f64 = e.global(HUNDRED);
    let threshold =
        crate::native::to_float((length_squared as f64 * radius_squared as f64) * hundred);
    let along_squared = along as f64 * along as f64;
    let ones = load_vec(e, ONES_RAY_UTIL);

    let (start_offset, start_along, start): (f32, f32, Vec4) = if (threshold as f64) < along_squared
    {
        if length_squared < radius_squared {
            return false;
        }
        let offset = x87_quiet(-along);
        let fraction = crate::native::to_float(offset as f64 / length_squared as f64);
        let point =
            std::array::from_fn(|lane| (ones[lane] - fraction) * from[lane] + to[lane] * fraction);
        (offset, 0.0, point)
    } else {
        (0.0, along, from)
    };
    let gap =
        crate::native::to_float(sum3(start.map(|lane| lane * lane)) as f64 - radius_squared as f64);
    let discriminant = crate::native::to_float(
        start_along as f64 * start_along as f64 - length_squared as f64 * gap as f64,
    );

    if discriminant <= 0.0 {
        return false;
    }
    let root = crate::native::to_float(e.call(X87_SQRT, &args![discriminant as f64]).f64());
    let behind = x87_quiet(-start_along);
    let nearer = crate::native::to_float(behind as f64 - root as f64);
    let entry = crate::native::to_float(nearer as f64 + start_offset as f64);
    let old_fraction = e.mem.f32(out + OUT_HIT_FRACTION);
    let scaled = crate::native::to_float(length_squared as f64 * old_fraction as f64);

    if scaled <= entry || entry < 0.0 {
        return false;
    }
    let fraction = crate::native::to_float(entry as f64 / length_squared as f64);
    let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(fraction));
    let inverse_radius = crate::native::to_float(1.0 / radius as f64);
    let point: Vec4 =
        std::array::from_fn(|lane| (ones[lane] - fraction) * from[lane] + to[lane] * fraction);
    store_vec(e, out, point.map(|lane| inverse_radius * lane));
    e.mem.set_u32(
        out.wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}
const HUNDRED: u32 = 0x0101_7a40;
const ONES_RAY_UTIL: u32 = 0x010e_c7f0;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
type Vec4 = [f32; 4];
const X87_SQRT: u32 = 0x00ec_6040;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

// Typed from 00cd8190
pub fn hkp_sphere_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpSphereShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let radius = x87_quiet(e.get(this, HkpSphereShape::m_radius));
    typed_call!(
        FAMILY,
        0x00cd_85c0,
        crate::havok::geometry_ops::hkpsphereshape::hkp_sphere_util_cast_ray_util(
            e, result, radius, input, output
        )
    )
    .cast::<()>();
    profile_record(e, PROFILE_END);
    result
}

// Typed from 00cd85c0
pub fn hkp_sphere_util_cast_ray_util(
    e: &mut Engine,
    result: Ptr,
    radius: f32,
    rays: Ptr,
    output: Ptr,
) -> Ptr {
    let hit = sphere_cast(e, radius, rays.addr(), output.addr());
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
