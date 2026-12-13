use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const BIAS_LOW: u32 = 0x0101_6978;
const BIAS_ONE: u32 = 0x010c_b448;
const FIRST_POINT: u32 = 0x20;
const FOURTH_LANE: u32 = 0x0101_7d00;
const FRAME_SIZE: u32 = 0x40;
const REGIONS: u32 = 0x010c_b438;
const SECOND_POINT: u32 = 0x30;
const SEGMENT_VERTICES: u32 = 0x010c_b440;
const SIGN_MASK: u32 = 0x010c_44d0;
const X87_SQRT: u32 = 0x00ec_6040;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    let by_a = [b[2] * a[1], b[0] * a[2], b[1] * a[0], b[3] * a[3]];
    let by_b = [b[1] * a[2], b[2] * a[0], b[0] * a[1], b[3] * a[3]];
    zip_with(by_a, by_b, |x, y| x - y)
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
    p[2] + (p[1] + p[0])
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    if sum == e.mem.f32(ZERO) {
        0.0
    } else {
        (e.mem.f32(HALF) * estimate) * (e.mem.f32(THREE) - (sum * estimate) * estimate)
    }
}
fn segment_feature(e: &mut Engine, feature: u32, code: u32, own: u16, other: u16) {
    match code {
        4 => set_feature(e, feature, 1, [own, 0]),
        8 => set_feature(e, feature, 1, [other, 0]),
        _ => set_feature(e, feature, 2, [own, other]),
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn vertex(e: &Engine, triangle: u32, at: u32) -> u32 {
    triangle.wrapping_add_signed(i32::from(i8::from_ne_bytes([e.mem.u8(at)])) << 4)
}
fn word_of(e: &Engine, at: u32) -> u16 {
    u16::from_ne_bytes(i16::from(i8::from_ne_bytes([e.mem.u8(at)])).to_ne_bytes())
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn set_feature(e: &mut Engine, feature: u32, count: u8, indices: [u16; 2]) {
    if feature == 0 {
        return;
    }
    e.mem.set_u8(feature, count);
    e.mem.set_u16(feature + 2, indices[0]);
    if count == 2 {
        e.mem.set_u16(feature + 4, indices[1]);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00cd7850
pub fn hkp_collide_triangle_util_closest_point_triangle(
    e: &mut Engine,
    point: Ptr,
    triangle: Ptr,
    cache: Ptr,
    out: Ptr,
    feature: Ptr,
) -> u32 {
    let (point, triangle, cache, out, feature) = (
        point.addr(),
        triangle.addr(),
        cache.addr(),
        out.addr(),
        feature.addr(),
    );
    if feature != 0 {
        e.mem.set_u8(feature, 0);
    }
    let to_first = sub(load_vec(e, triangle + 0x10), load_vec(e, point));
    let first_edge = sub(load_vec(e, triangle), load_vec(e, triangle + 0x10));
    let along_first = dot3(first_edge, to_first);
    let second_edge = sub(load_vec(e, triangle + 0x20), load_vec(e, triangle + 0x10));
    let along_second = dot3(second_edge, to_first);
    let cached =
        |e: &Engine, offset: u32| f64::from(crate::havok::quiet(e.mem.f32(cache + offset)));
    let (first, second) = (f64::from(along_first), f64::from(along_second));
    let x = crate::native::to_float(cached(e, 8) * second - cached(e, 4) * first);
    let y = crate::native::to_float(first * cached(e, 8) - second * cached(e, 0));
    let bias = e.mem.f64(BIAS_LOW);
    let one = e.mem.f64(BIAS_ONE);
    let lanes: Vec4 = [
        crate::native::to_float(f64::from(x) + bias),
        crate::native::to_float((one - f64::from(x)) - f64::from(y)),
        crate::native::to_float(f64::from(y) + bias),
        crate::havok::quiet(e.mem.f32(FOURTH_LANE)),
    ];
    let mask: u32 = (0..4)
        .filter(|&lane| {
            e.mem
                .f32(ZERO_VECTOR + 4 * u32::try_from(lane).expect("index fits in a game word"))
                < lanes[lane]
        })
        .map(|lane| 1u32 << lane)
        .sum::<u32>()
        & 7;
    if mask == 7 {
        let normal = cross(first_edge, second_edge);
        store_vec(e, out, normal);
        let scale = e.mem.f32(cache + 0xc);
        let scaled = normal.map(|lane| scale * lane);
        let side = crate::havok::quiet(dot3(to_first, scaled));
        e.mem.set_f32(out + 0x10, side);
        store_vec(e, out, scaled);
        if 0.0 < side {
            let mask = load_vec(e, SIGN_MASK);
            let turned = zip_with(scaled, mask, |lane, bits| {
                f32::from_bits(lane.to_bits() ^ bits.to_bits())
            });
            store_vec(e, out, turned);
        } else {
            e.mem.set_f32(out + 0x10, -side);
        }
        if feature != 0 {
            e.mem.set_u8(feature, 3);
            for (n, index) in [0u16, 1, 2].into_iter().enumerate() {
                e.mem.set_u16(
                    feature + 2 + 2 * u32::try_from(n).expect("index fits in a game word"),
                    index,
                );
            }
        }
        return 0;
    }
    let region = e.mem.u8(REGIONS + mask) as i8 as i32;
    if region < 0 {
        let edge = (region + 8) as u32;
        let end_vertex = vertex(e, triangle, SEGMENT_VERTICES + edge);
        let start_vertex = vertex(e, triangle, SEGMENT_VERTICES + 2 + edge);
        let near = word_of(e, SEGMENT_VERTICES + edge);
        let far = word_of(e, SEGMENT_VERTICES + 2 + edge);
        return e.with_stack(FRAME_SIZE, |e, frame| {
            let closest_at = frame.addr() + FIRST_POINT;
            let code = typed_call!(
                FAMILY,
                0x00d2_30e0,
                crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                    e,
                    Ptr::new(point),
                    Ptr::new(start_vertex),
                    Ptr::new(end_vertex),
                    Ptr::new(closest_at)
                )
            );
            segment_feature(e, feature, code, near, far);
            let difference = sub(load_vec(e, point), load_vec(e, closest_at));
            let squared = dot3(difference, difference);
            let factor = inverse_length(e, squared);
            store_vec(e, out, difference.map(|lane| lane * factor));
            e.mem
                .set_f32(out + 0x10, crate::havok::quiet(squared * factor));
            1
        });
    }
    let own = region as u32;
    let start = triangle + (own << 4);
    let first_end = vertex(e, triangle, SEGMENT_VERTICES + 2 + own);
    let second_end = vertex(e, triangle, SEGMENT_VERTICES + own);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let first_code = typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                e,
                Ptr::new(point),
                Ptr::new(start),
                Ptr::new(first_end),
                Ptr::new(frame + FIRST_POINT)
            )
        );
        let second_code = typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                e,
                Ptr::new(point),
                Ptr::new(second_end),
                Ptr::new(start),
                Ptr::new(frame + SECOND_POINT)
            )
        );
        let from_first = sub(load_vec(e, point), load_vec(e, frame + FIRST_POINT));
        let from_second = sub(load_vec(e, point), load_vec(e, frame + SECOND_POINT));
        let first_squared = crate::havok::quiet(dot3(from_first, from_first));
        let second_squared = crate::havok::quiet(dot3(from_second, from_second));
        let first_wins = second_squared > first_squared;
        let (squared, difference) = if first_wins {
            let other = word_of(e, SEGMENT_VERTICES + 2 + own);
            segment_feature(
                e,
                feature,
                first_code,
                u16::from_le_bytes([own.to_le_bytes()[0], own.to_le_bytes()[1]]),
                other,
            );
            (first_squared, from_first)
        } else {
            let other = word_of(e, SEGMENT_VERTICES + own);
            segment_feature(
                e,
                feature,
                second_code,
                u16::from_le_bytes([own.to_le_bytes()[0], own.to_le_bytes()[1]]),
                other,
            );
            (second_squared, from_second)
        };
        let root = e.call(X87_SQRT, &args![f64::from(squared)]).f32();
        let inverse = crate::native::to_float(1.0 / f64::from(root));
        e.mem.set_f32(
            out + 0x10,
            crate::native::to_float(f64::from(squared) * f64::from(inverse)),
        );
        store_vec(e, out, difference.map(|lane| inverse * lane));
        1
    })
}
