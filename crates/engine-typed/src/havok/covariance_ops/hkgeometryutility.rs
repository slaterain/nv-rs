use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
const JITTER_SCALE: u32 = 0x0101_3ea4;
const NINE_AS_DOUBLE: u32 = 0x0102_e438;
const THIRD_FLOAT: u32 = 0x0106_c2e0;
const TWELVE_AS_DOUBLE: u32 = 0x0103_5710;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
type Vec4 = [f32; 4];
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() & 1 == 0
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits >> 63 != 0) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
// Typed from 00d5c1a0
pub fn get_mean_and_covariance(
    e: &mut Engine,
    vertices: u32,
    count: i32,
    stride: u32,
    covariance: u32,
    mean: u32,
    jitter: u8,
) {
    let triangles = count / 3;
    let zero = e.mem.f32(ZERO_FLOAT);
    e.with_stack(0x40, |e, frame| {
        let array = frame.addr();
        let generator = array + 0x10;
        let random = array + 0x20;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = e.mem.i32(array + 4);
        let wanted = size.wrapping_add(triangles);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let new_capacity = if wanted < doubled { doubled } else { wanted };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), new_capacity, 0x10u32 as i32));
        }
        e.mem.set_i32(array + 4, size.wrapping_add(triangles));
        let mut record = e.mem.u32(array).wrapping_add((size as u32) << 4);
        let zero_vector = [0.0f32; 4];
        store_vec4(e, covariance, zero_vector);
        store_vec4(e, covariance + 0x10, zero_vector);
        store_vec4(e, covariance + 0x20, zero_vector);
        let mut total = 0.0f32;
        let mut weighted = zero_vector;
        if triangles <= 0 {
            // Nothing to walk: the identity covariance and a zero mean.
            store_vec4(e, mean, zero_vector);
            for (offset, one) in [(0u32, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
                e.mem.set_f32(covariance + offset, one);
            }
        } else {
            let mut vertex = vertices;
            let nine = e.mem.f64(NINE_AS_DOUBLE);
            let third = e.mem.f32(THIRD_FLOAT);
            for _ in 0..triangles {
                let mut read = |e: &Engine| {
                    let v = [
                        e.mem.f32(vertex),
                        e.mem.f32(vertex + 4),
                        e.mem.f32(vertex + 8),
                        zero,
                    ];
                    vertex = vertex.wrapping_add(stride);
                    v
                };
                let a = read(e);
                let b = read(e);
                let c = read(e);
                let ab = if jitter != 0 {
                    e.mem.set_u32(generator, count as u32);
                    e.mem.set_u32(generator + 4, count as u32);
                    typed_call!(FAMILY,0x00d5_d660, crate::havok::sdk::support_94_steps_the_generator_four_times::steps_the_generator_four_times(e, Ptr::new(generator), Ptr::new(random)));
                    let scale = e.mem.f32(JITTER_SCALE);
                    let r = load_vec4(e, random);
                    sub4(add4(mul4([scale; 4], r), a), b)
                } else {
                    sub4(a, b)
                };
                let ac = sub4(a, c);
                let normal = sub4(
                    mul4(rotate_d2(ac), rotate_c9(ab)),
                    mul4(rotate_c9(ac), rotate_d2(ab)),
                );
                let length = sum3(mul4(normal, normal)).sqrt();
                let area = x87_to_float(float_to_x87(length)*e.mem.f64(HALF_AS_DOUBLE));
                let sum = add4(b, a);
                let positive = compare_flags(float_to_x87(area), 0.0) & 0x41 == 0;
                let centroid = mul4([third; 4], add4(sum, c));
                if positive {
                    store_vec4(e, record, centroid);
                    total = x87_to_float(float_to_x87(area)+float_to_x87(total));
                    weighted = add4(mul4([area; 4], centroid), weighted);
                    for k in 0..3usize {
                        for r in 0..3usize {
                            let slot = covariance + 0x10 * u32::try_from(r).expect("index fits in a game word") + 4 * u32::try_from(k).expect("index fits in a game word");
                            let value = x87_to_float(((((((float_to_x87(centroid[k])*nine)*float_to_x87(centroid[r]))+(float_to_x87(a[r])*float_to_x87(a[k])))+(float_to_x87(b[r])*float_to_x87(b[k])))+(float_to_x87(c[k])*float_to_x87(c[r])))*float_to_x87(area))+float_to_x87(e.mem.f32(slot)));
                            e.mem.set_f32(slot, value);
                        }
                    }
                } else {
                    store_vec4(e, record, centroid);
                    for k in 0..3usize {
                        for r in 0..3usize {
                            let slot = covariance + 0x10 * u32::try_from(r).expect("index fits in a game word") + 4 * u32::try_from(k).expect("index fits in a game word");
                            let value = x87_to_float((((float_to_x87(b[k])*float_to_x87(b[r]))+(float_to_x87(a[r])*float_to_x87(a[k])))+(float_to_x87(c[k])*float_to_x87(c[r])))+float_to_x87(e.mem.f32(slot)));
                            e.mem.set_f32(slot, value);
                        }
                    }
                }
                record = record.wrapping_add(0x10);
            }
            if test_parity_even(compare_flags(float_to_x87(total), 0.0), 0x41) {
                let inverse = x87_to_float(1.0/float_to_x87(total));
                let mean_vector = mul4([inverse; 4], weighted);
                let twelve = e.mem.f64(TWELVE_AS_DOUBLE);
                for k in 0..3usize {
                    for r in 0..3usize {
                        let slot = covariance + 0x10 * u32::try_from(r).expect("index fits in a game word") + 4 * u32::try_from(k).expect("index fits in a game word");
                        let value = x87_to_float((float_to_x87(e.mem.f32(slot))/twelve)-((float_to_x87(mean_vector[r])*float_to_x87(mean_vector[k]))*float_to_x87(total)));
                        e.mem.set_f32(slot, value);
                    }
                }
                store_vec4(e, mean, mean_vector);
            } else {
                store_vec4(e, mean, zero_vector);
                store_vec4(e, covariance, zero_vector);
                store_vec4(e, covariance + 0x10, zero_vector);
                store_vec4(e, covariance + 0x20, zero_vector);
                for (offset, one) in [(0u32, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
                    e.mem.set_f32(covariance + offset, one);
                }
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (flags & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}
