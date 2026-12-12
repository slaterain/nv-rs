use super::layouts::HkpSphereShape;
use super::{load_bits, load_vec, store_bits, store_vec, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const BUNDLE_THRESHOLD_FACTOR: u32 = 0x0101_6410;
const HALF_VECTOR: u32 = 0x010c_71d0;
const LANE_BITS: u32 = 0x010c_92e0;
const ONES: u32 = 0x010c_7170;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const PROFILE_BEGIN_CAST_RAY_BUNDLE: u32 = 0x010c_b600;
const PROFILE_END: u32 = 0x010c_41f8;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE_VECTOR: u32 = 0x010c_71c0;
type Vec4 = [f32; 4];

fn mask_of(test: bool) -> u32 {
    if test {
        u32::MAX
    } else {
        0
    }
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
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}

const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cd8220
pub fn hkp_sphere_shape_cast_ray_bundle_impl(
    e: &mut Engine,
    this: Ptr<HkpSphereShape>,
    result: Ptr,
    input: Ptr,
    outputs: Ptr,
    in_mask: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_BUNDLE);
    let result = result.addr();
    let outputs = outputs.addr();
    let radius = e.get(this, HkpSphereShape::m_radius);
    let factor = x87_quiet(e.global::<f32>(BUNDLE_THRESHOLD_FACTOR));
    for word in 0..4 {
        let value = e.mem.u32(in_mask.addr() + 4 * word);
        e.mem.set_u32(result + 4 * word, value);
    }
    let input = input.addr();
    let from: [Vec4; 3] = std::array::from_fn(|axis| {
        load_vec(
            e,
            input + 0x10 * u32::try_from(axis).expect("index fits in a game word"),
        )
    });
    let to: [Vec4; 3] = std::array::from_fn(|axis| {
        load_vec(
            e,
            input + 0x30 + 0x10 * u32::try_from(axis).expect("index fits in a game word"),
        )
    });
    let lane_ones = load_vec(e, ONES);
    let signs = load_bits(e, SIGN_MASK);
    let three = load_vec(e, THREE_VECTOR);
    let half = load_vec(e, HALF_VECTOR);
    let mask_in = load_bits(e, result);

    let delta: [Vec4; 3] = std::array::from_fn(|axis| zip_with(to[axis], from[axis], |t, f| t - f));
    let rad = [radius; 4];
    let rad_squared = zip_with(rad, rad, |a, b| a * b);
    let mut b = [0.0f32; 4];
    let mut l = [0.0f32; 4];
    for lane in 0..4 {
        let along_x = from[0][lane] * delta[0][lane];
        let along_y = from[1][lane] * delta[1][lane];
        let along_z = from[2][lane] * delta[2][lane];
        b[lane] = (along_y + along_x) + along_z;
        let dx = delta[0][lane] * delta[0][lane];
        let dy = delta[1][lane] * delta[1][lane];
        let dz = delta[2][lane] * delta[2][lane];
        l[lane] = (dy + dx) + dz;
    }
    let mut neg_b_or_zero = [0.0f32; 4];
    let mut a_squared = [0.0f32; 4];
    let mut a_linear = [0.0f32; 4];
    let mut inverse_l = [0.0f32; 4];
    let mut t = [0.0f32; 4];
    let mut point: [Vec4; 3] = [[0.0; 4]; 3];
    for lane in 0..4 {
        let b_squared = b[lane] * b[lane];
        // `CMPLTPS`: the line's closest point is used as the start.
        let moved = (l[lane] * rad_squared[lane]) * factor < b_squared;
        let selected = if moved { b[lane].to_bits() } else { 0 };
        neg_b_or_zero[lane] = f32::from_bits(selected ^ signs[lane]);
        a_squared[lane] = if moved { 0.0 } else { b_squared };
        a_linear[lane] = if moved { 0.0 } else { b[lane] };
        inverse_l[lane] = refined_reciprocal(l[lane]);
        t[lane] = neg_b_or_zero[lane] * inverse_l[lane];
        for axis in 0..3 {
            point[axis][lane] =
                to[axis][lane] * t[lane] + (lane_ones[lane] - t[lane]) * from[axis][lane];
        }
    }
    let mut accumulated = [0.0f32; 4];
    for coordinate in point {
        for lane in 0..4 {
            accumulated[lane] += coordinate[lane] * coordinate[lane];
        }
    }
    let mut entry = [0.0f32; 4];
    let mut mask = [0u32; 4];
    let hit_fractions: Vec4 = std::array::from_fn(|ray| {
        e.mem.f32(
            outputs
                + 0x50 * u32::try_from(ray).expect("index fits in a game word")
                + OUT_HIT_FRACTION,
        )
    });
    for lane in 0..4 {
        let negated_l = f32::from_bits(l[lane].to_bits() ^ signs[lane]);
        let discriminant = (accumulated[lane] - rad_squared[lane]) * negated_l + a_squared[lane];
        let positive = 0.0 < discriminant;
        let estimate = rsqrt_estimate(discriminant);
        let root_scale = (three[lane] - (discriminant * estimate) * estimate)
            * (estimate * half[lane])
            * discriminant;
        let root = if positive { root_scale } else { 0.0 };
        entry[lane] = ((neg_b_or_zero[lane] - a_linear[lane]) - root) * inverse_l[lane];
        mask[lane] = mask_in[lane]
            & mask_of(positive)
            & mask_of(entry[lane] < hit_fractions[lane])
            & mask_of(0.0 <= entry[lane]);
    }
    store_bits(e, result, mask);

    // The unit normals: `(to * entry + from * (1 - entry)) / radius`.
    let inverse_radius = refined_reciprocal(radius);
    let sign_bits = (0..4).fold(0u32, |bits, ray| bits | ((mask[ray] >> 31) << ray));
    for lane in 0..4 {
        // `MOVMSKPS` / `TEST [table], bits`.
        if e.mem
            .u32(LANE_BITS + 4 * u32::try_from(lane).expect("index fits in a game word"))
            & sign_bits
            == 0
        {
            continue;
        }
        let mut normal = [0.0f32; 4];
        for axis in 0..3 {
            let sum =
                to[axis][lane] * entry[lane] + from[axis][lane] * (lane_ones[lane] - entry[lane]);
            normal[axis] = inverse_radius * sum;
        }
        let output = outputs + 0x50 * u32::try_from(lane).expect("index fits in a game word");
        e.mem
            .set_f32(output + OUT_HIT_FRACTION, x87_quiet(entry[lane]));
        store_vec(e, output, normal);
        let key_index = e.mem.u32(output + OUT_SHAPE_KEY_INDEX);
        e.mem.set_u32(
            output
                .wrapping_add(key_index.wrapping_mul(4))
                .wrapping_add(OUT_SHAPE_KEYS),
            0xffff_ffff,
        );
    }
    profile_record(e, PROFILE_END);
    Ptr::new(result)
}
