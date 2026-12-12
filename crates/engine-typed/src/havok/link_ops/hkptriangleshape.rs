use super::layouts::HkpTriangleShape;
use super::{load_bits, load_vec, shufps, store_bits, sum3, zip_with};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const ALL_ONES: u32 = 0x010c_e1c0;
const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;
const PROFILE_BEGIN_CAST_RAY_BUNDLE: u32 = 0x010c_e1e4;
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
const VERTEX_C: u32 = 0x40;
fn cross(x: Vec4, y: Vec4) -> Vec4 {
    let left = zip_with(shufps(x, x, 0xc9), shufps(y, y, 0xd2), |p, q| p * q);
    let right = zip_with(shufps(x, x, 0xd2), shufps(y, y, 0xc9), |p, q| p * q);
    zip_with(left, right, |p, q| p - q)
}
fn edge_function(a: Vec4, s: [Vec4; 3], b: Vec4, n: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let d = [a[0] - s[0][lane], a[1] - s[1][lane], a[2] - s[2][lane]];
        let v = [b[0] - s[0][lane], b[1] - s[1][lane], b[2] - s[2][lane]];
        let c1 = v[2] * d[1] - d[2] * v[1];
        let c2 = d[2] * v[0] - v[2] * d[0];
        let c3 = v[1] * d[0] - d[1] * v[0];
        n[2] * c3 + ((n[1] * c2) + ((n[0] * c1) + 0.0))
    })
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let inverse = inverse_length(e, dot3(v, v));
    v.map(|lane| inverse * lane)
}
const LANE_BITS: u32 = 0x010c_92e0;

const ONES: u32 = 0x010c_7170;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

const PROFILE_END: u32 = 0x010c_41f8;

const SIGN_MASK: u32 = 0x010c_44d0;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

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
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}

// Typed from 00d20e70
pub fn hkp_triangle_shape_cast_ray_bundle_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    result: Ptr,
    input: Ptr,
    outputs: Ptr,
    in_mask: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_BUNDLE);
    let me = this.addr();
    let result = result.addr();
    let outputs = outputs.addr();
    let input = input.addr();
    for word in 0..4 {
        let value = e.mem.u32(in_mask.addr() + 4 * word);
        e.mem.set_u32(result + 4 * word, value);
    }
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let c = load_vec(e, me + VERTEX_C);
    let ab = zip_with(b, a, |p, q| p - q);
    let ac = zip_with(c, a, |p, q| p - q);
    let normal = cross(ab, ac);
    let plane = dot3(normal, a);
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
    let all_ones = load_bits(e, ALL_ONES);
    let signs = load_bits(e, SIGN_MASK);
    let factor = x87_quiet(e.global::<f32>(BUNDLE_THRESHOLD_FACTOR));

    let mut start_distance = [0.0f32; 4];
    let mut end_distance = [0.0f32; 4];
    for lane in 0..4 {
        // `n.z * z + (n.y * y + (n.x * x + 0))`.
        let along = |p: &[Vec4; 3]| {
            normal[2] * p[2][lane] + (normal[1] * p[1][lane] + (normal[0] * p[0][lane] + 0.0))
        };
        start_distance[lane] = along(&from) - plane;
        end_distance[lane] = along(&to) - plane;
    }
    let threshold = [dot3(normal, normal) * factor; 4];

    let mask_in = load_bits(e, result);
    let hit_fractions: Vec4 = std::array::from_fn(|ray| {
        e.mem.f32(
            outputs
                + 0x50 * u32::try_from(ray).expect("index fits in a game word")
                + OUT_HIT_FRACTION,
        )
    });
    let mut fraction = [0.0f32; 4];
    let mut mask = [0u32; 4];
    for lane in 0..4 {
        let u = start_distance[lane];
        let v = end_distance[lane];
        fraction[lane] = refined_reciprocal(u - v) * u;
        let dropped =
            ((all_ones[lane] & !mask_of(v == 0.0)) | mask_of(u == 0.0)) & mask_of(0.0 <= v * u);
        mask[lane] = (!dropped & all_ones[lane])
            & mask_in[lane]
            & mask_of(fraction[lane] < hit_fractions[lane]);
    }
    store_bits(e, result, mask);

    // The hit points and the three edge tests.
    let point: [Vec4; 3] = std::array::from_fn(|axis| {
        std::array::from_fn(|lane| {
            fraction[lane] * to[axis][lane] + (lane_ones[lane] - fraction[lane]) * from[axis][lane]
        })
    });
    let vertices = [a, b, c, a];
    for edge_index in 0..3 {
        let edge = edge_function(
            vertices[edge_index],
            point,
            vertices[edge_index + 1],
            normal,
        );
        for (lane, value) in edge.into_iter().enumerate() {
            mask[lane] &= mask_of(threshold[lane] <= value);
        }
    }
    store_bits(e, result, mask);

    // The normals: each hit ray renormalises the last one and gets it with
    // the sign bit of its start distance xor-ed in.
    let sign_bits = (0..4).fold(0u32, |bits, ray| bits | ((mask[ray] >> 31) << ray));
    let mut running = normal;
    for lane in 0..4 {
        if e.mem
            .u32(LANE_BITS + 4 * u32::try_from(lane).expect("index fits in a game word"))
            & sign_bits
            == 0
        {
            continue;
        }
        let output = outputs + 0x50 * u32::try_from(lane).expect("index fits in a game word");
        e.mem
            .set_f32(output + OUT_HIT_FRACTION, x87_quiet(fraction[lane]));
        running = normalised(e, running);
        let flipped: [u32; 4] = std::array::from_fn(|index| {
            (start_distance[lane].to_bits() & signs[index]) ^ running[index].to_bits()
        });
        store_bits(e, output, flipped);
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
