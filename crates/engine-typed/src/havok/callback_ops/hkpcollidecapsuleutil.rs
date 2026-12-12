use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const CLOSEST_FRAME_SIZE: u32 = 0x68;
const DIRECTION_A: u32 = 0x18;
const DIRECTION_B: u32 = 0x28;
const EPSILON: f32 = 1.192_092_9e-7;
const SEGMENTS: u32 = 0x38;
const X87_SQRT: u32 = 0x00ec_6040;
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    sub(mul(zxy(b), yzx(a)), mul(yzx(b), zxy(a)))
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
    p[2] + (p[1] + p[0])
}
fn flip(e: &Engine, v: Vec4) -> Vec4 {
    let mask = load(e, SIGN_MASK);
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i].to_bits()))
}
fn load(e: &Engine, at: u32) -> Vec4 {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn normalize(e: &Engine, v: Vec4) -> Vec4 {
    let sum = dot3(v, v);
    let estimate = rsqrt_estimate(sum);
    let factor = if sum == e.mem.f32(ZERO) {
        0.0
    } else {
        (e.mem.f32(HALF) * estimate) * (e.mem.f32(THREE) - (sum * estimate) * estimate)
    };
    v.map(|lane| factor * lane)
}
fn scaled_add(scale: f32, direction: Vec4, base: Vec4) -> Vec4 {
    [
        scale * direction[0] + base[0],
        scale * direction[1] + base[1],
        scale * direction[2] + base[2],
        scale * direction[3] + base[3],
    ]
}
fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
const HALF: u32 = 0x0101_6248;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
type Vec4 = [f32; 4];
const ZERO: u32 = 0x0101_1d78;
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
struct CapsuleTriangle {
    capsule: Ptr,
    capsule_radius: f32,
    triangle: Ptr,
    triangle_radius: f32,
    tolerance: f32,
    out: u32,
    features: u32,

    radius_sum: f32,

    large: f32,

    normal: Vec4,

    rows: [Vec4; 3],

    ends: [Vec4; 2],

    masks: [u32; 2],
}
const LARGE_GAP: u32 = 0x0104_da48;
const ONES: u32 = 0x010e_c7f0;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn edge_contacts(
    e: &mut Engine,
    frame: &CapsuleTriangle,
    end: usize,
    single: bool,
    contact: u32,
    locals: u32,
) {
    let mut feature_slot = end;
    let mut end_bit = 1u32 << end;
    let edge_direction_at = locals + 0x10;
    let result = locals + 0x30;
    for edge in 0..3u32 {
        let outside = if single {
            frame.masks[1] & frame.masks[0]
        } else {
            frame.masks[end]
        };
        if outside & (1 << edge) != 0 {
            continue;
        }
        let tip = e.mem.i8(EDGE_VERTICES + edge);
        let base = e.mem.i8(EDGE_VERTICES + 2 + edge);
        let base_at = vertex(frame.triangle, base);
        let edge_direction = sub(load(e, vertex(frame.triangle, tip)), load(e, base_at));
        store(e, edge_direction_at, edge_direction);
        let status = typed_call!(
            FAMILY,
            0x00d2_2e40,
            crate::havok::gsk::closest_segments(
                e,
                frame.capsule,
                Ptr::new(locals),
                Ptr::new(base_at),
                Ptr::new(edge_direction_at),
                Ptr::new(result)
            )
        );
        if frame.features != 0 {
            let kind = if status & 0xc != 0 { 1 } else { 2 };
            set_edge_feature(e, frame.features, feature_slot, kind, base, tip);
        }
        let gap = x87_quiet(e.mem.f32(contact + 0x1c));
        let reach = crate::native::to_float(f64::from(gap) + f64::from(frame.radius_sum));
        let reach_squared = crate::native::to_float(f64::from(reach) * f64::from(reach));
        let squared = x87_quiet(e.mem.f32(result + 0x20));
        if !(reach_squared)
            .partial_cmp(&(squared))
            .is_some_and(|order| order.is_gt())
        {
            continue;
        }
        if end_bit & status != 0 {
            if !single {
                continue;
            }
            feature_slot = 1;
            end_bit = 2;
        }
        let capsule_direction = load(e, locals);
        let edge_direction = load(e, edge_direction_at);
        let (direction, projected) = if status == 0 {
            (
                cross(capsule_direction, edge_direction),
                load(e, result + 0x10),
            )
        } else {
            let epsilon = x87_quiet(e.mem.f32(TOUCH_EPSILON));
            if !(epsilon)
                .partial_cmp(&(squared))
                .is_some_and(|order| order.is_ge())
            {
                let difference = load(e, result + 0x10);
                (difference, difference)
            } else {
                let plane = [
                    frame.rows[0][edge as usize],
                    frame.rows[1][edge as usize],
                    frame.rows[2][edge as usize],
                    e.mem.f32(ZERO),
                ];
                let across = cross(capsule_direction, edge_direction);
                let across_squared = dot3(across, across);
                store(e, result + 0x10, plane);
                if !(epsilon)
                    .partial_cmp(&(across_squared))
                    .is_some_and(|order| order.is_ge())
                {
                    (across, plane)
                } else {
                    (plane, plane)
                }
            }
        };
        let normal = normalize(e, direction);
        let along = x87_quiet(dot3(projected, normal));
        let (normal, along) = if 0.0 > along {
            (flip(e, normal), -along)
        } else {
            (normal, along)
        };
        let shift = crate::native::to_float(f64::from(frame.triangle_radius) - f64::from(along));
        let gap = crate::native::to_float(f64::from(along) - f64::from(frame.radius_sum));
        let point = load(e, result);
        store(e, contact, add_lanes(mul(splat(shift), normal), point));
        store(e, contact + 0x10, normal);
        e.mem.set_f32(contact + 0x1c, gap);
    }
}
fn end_contacts(e: &mut Engine, frame: &CapsuleTriangle, locals: u32) {
    let mut contact = frame.out;
    for end in 0..2 {
        let mask = frame.masks[end];
        if mask & 7 != 7 {
            edge_contacts(e, frame, end, false, contact, locals);
        } else {
            let point = load(
                e,
                frame.capsule.addr()
                    + 0x10 * u32::try_from(end).expect("index fits in a game word"),
            );
            let height = frame.ends[end][3];
            let radius = f64::from(frame.triangle_radius);
            let (shift, normal, signed) = if mask & 8 != 0 {
                (
                    crate::native::to_float(-radius - f64::from(height)),
                    flip(e, frame.normal),
                    -x87_quiet(height),
                )
            } else {
                (
                    crate::native::to_float(radius - f64::from(height)),
                    frame.normal,
                    x87_quiet(height),
                )
            };
            store(
                e,
                contact,
                add_lanes(mul(splat(shift), frame.normal), point),
            );
            store(e, contact + 0x10, normal);
            let gap = crate::native::to_float(f64::from(signed) - f64::from(frame.radius_sum));
            e.mem.set_f32(contact + 0x1c, gap);
            if frame.features != 0 {
                set_face_feature(e, frame.features, end);
            }
        }
        contact += 0x20;
    }
}
fn less_mask(a: Vec4, b: Vec4) -> u32 {
    (0..4).filter(|&i| a[i] < b[i]).map(|i| 1u32 << i).sum()
}
fn manifold_contacts(e: &mut Engine, frame: &CapsuleTriangle, either: u32, locals: u32) {
    let out = frame.out;
    for slot in 0..3 {
        e.mem.set_f32(out + 0x20 * slot + 0x1c, frame.tolerance);
    }
    let mut best = [0u32; 8];
    for (word, value) in best.iter_mut().zip(frame.ends.iter().flatten()) {
        *word = value.to_bits();
    }
    best[7] = frame.large.to_bits();
    let pair = locals + 0x10;
    for edge in 0..3u32 {
        if either & (1 << edge) != 0 {
            continue;
        }
        let first = e.mem.i8(EDGE_VERTICES + 2 + edge);
        let second = e.mem.i8(EDGE_VERTICES + edge);
        let from = load(e, vertex(frame.triangle, first));
        store(e, pair, from);
        let to = load(e, vertex(frame.triangle, second));
        store(e, pair + 0x10, to);
        let status = typed_call!(FAMILY,0x00cd_58b0, crate::havok::link_ops::hkpcollidecapsuleutil::hk_collide_capsule_util_manifold_caps_vs_caps(e, frame.capsule, frame.capsule_radius, Ptr::new(pair), frame.triangle_radius, Ptr::new(out)));
        if frame.features != 0 {
            let kind = if status & 0xc != 0 { 1 } else { 2 };
            for slot in 0..3 {
                set_edge_feature(e, frame.features, slot, kind, first, second);
            }
        }
        let gap = x87_quiet(e.mem.f32(out + 0x1c));
        if x87_quiet(f32::from_bits(best[7])) < gap {
            for (i, word) in best.iter().enumerate() {
                e.mem.set_u32(
                    out + 4 * u32::try_from(i).expect("index fits in a game word"),
                    *word,
                );
            }
        } else {
            for (i, word) in best.iter_mut().enumerate() {
                *word = e
                    .mem
                    .u32(out + 4 * u32::try_from(i).expect("index fits in a game word"));
            }
        }
    }
}
fn pierce_contacts(e: &mut Engine, frame: &CapsuleTriangle, start_height: f32) {
    let radius_sum = frame.radius_sum;
    let triangle_radius = frame.triangle_radius;
    let contact = frame.out + 0x20;
    let deepest = x87_quiet(e.mem.f32(LARGE_NEGATIVE_GAP));
    e.mem.set_f32(contact + 0x1c, deepest);
    for end in 0..2 {
        let mask = frame.masks[end];
        if mask & 7 != 7 {
            continue;
        }
        let height = frame.ends[end][3];
        let size = x87_quiet(x87_quiet(height).abs());
        let depth = crate::native::to_float(-f64::from(size) - f64::from(radius_sum));
        if !(x87_quiet(e.mem.f32(contact + 0x1c)))
            .partial_cmp(&(depth))
            .is_some_and(|order| order.is_lt())
        {
            continue;
        }
        let (normal, shift) = if mask & 8 != 0 {
            (
                frame.normal,
                crate::native::to_float(f64::from(triangle_radius) - f64::from(height)),
            )
        } else {
            (
                flip(e, frame.normal),
                crate::native::to_float(-f64::from(triangle_radius) - f64::from(height)),
            )
        };
        store(e, contact + 0x10, normal);
        let point = load(
            e,
            frame.capsule.addr() + 0x10 * u32::try_from(end).expect("index fits in a game word"),
        );
        e.mem.set_f32(contact + 0x1c, depth);
        store(
            e,
            contact,
            add_lanes(mul(splat(shift), frame.normal), point),
        );
    }

    let along = sub(frame.ends[1], frame.ends[0]);
    let rise = x87_quiet(along[3]);
    let rise_squared = f64::from(rise) * f64::from(rise);
    let (rise_d, start_d) = (f64::from(rise), f64::from(start_height));
    for (edge, &lane) in along.iter().take(3).enumerate() {
        let component = x87_quiet(lane);
        let component_d = f64::from(component);
        let length = crate::native::to_float(component_d * component_d + rise_squared);
        let inverse = crate::native::to_float(1.0 / f64::from(length));
        let start_distance = f64::from(frame.ends[0][edge]);
        let crossing = crate::native::to_float(component_d * start_d - start_distance * rise_d);
        let squared = crate::native::to_float(
            (f64::from(crossing) * f64::from(crossing)) * f64::from(inverse),
        );
        let gap = x87_quiet(e.mem.f32(contact + 0x1c));
        let reach = crate::native::to_float(f64::from(gap) + f64::from(radius_sum));
        if !(f64::from(squared))
            .partial_cmp(&(f64::from(reach) * f64::from(reach)))
            .is_some_and(|order| order.is_lt())
        {
            continue;
        }
        let projection = crate::native::to_float(start_distance * component_d + rise_d * start_d);
        let parameter = crate::native::to_float(f64::from(projection) * -f64::from(inverse));
        if !(f64::from(parameter))
            .partial_cmp(&(e.mem.f64(PARAMETER_BELOW)))
            .is_some_and(|order| order.is_gt())
        {
            continue;
        }
        if !(parameter)
            .partial_cmp(&(e.mem.f32(PARAMETER_ABOVE)))
            .is_some_and(|order| order.is_lt())
        {
            continue;
        }
        let plane = [
            frame.rows[0][edge],
            frame.rows[1][edge],
            frame.rows[2][edge],
            e.mem.f32(ZERO),
        ];
        let (rise_weight, component) = if 0.0 > rise {
            (-rise, x87_quiet(-component))
        } else {
            (rise, component)
        };
        let normal = add_lanes(
            mul(splat(rise_weight), plane),
            mul(splat(-component), frame.normal),
        );
        store(e, contact + 0x10, normalize(e, normal));
        let distance = e.call(X87_SQRT, &args![f64::from(squared)]).f32();
        let negative = -distance;
        let shift = crate::native::to_float(f64::from(triangle_radius) - f64::from(negative));
        let start = load(e, frame.capsule.addr());
        let end = load(e, frame.capsule.addr() + 0x10);
        let on_axis = add_lanes(
            mul(sub(load(e, ONES), splat(parameter)), start),
            mul(splat(parameter), end),
        );
        let normal = load(e, contact + 0x10);
        let position = add_lanes(on_axis, mul(splat(shift), normal));
        let gap = crate::native::to_float(f64::from(negative) - f64::from(radius_sum));
        e.mem.set_f32(contact + 0x1c, gap);
        store(e, contact, position);
    }

    if frame.features != 0 {
        for slot in 0..3 {
            set_face_feature(e, frame.features, slot);
        }
    }
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
const EDGE_VERTICES: u32 = 0x010c_b440;
const LARGE_NEGATIVE_GAP: u32 = 0x0104_e148;
const PARAMETER_ABOVE: u32 = 0x010c_b42c;
const PARAMETER_BELOW: u32 = 0x010c_b430;
const TOUCH_EPSILON: u32 = 0x010c_b428;
fn set_edge_feature(e: &mut Engine, features: u32, slot: usize, kind: u8, first: i8, second: i8) {
    let at = features + 8 * u32::try_from(slot).expect("index fits in a game word");
    e.mem.set_u16(at + 2, i16::from(first) as u16);
    e.mem.set_u8(at, kind);
    if kind == 2 {
        e.mem.set_u16(at + 4, i16::from(second) as u16);
    }
}
fn set_face_feature(e: &mut Engine, features: u32, slot: usize) {
    let at = features + 8 * u32::try_from(slot).expect("index fits in a game word");
    e.mem.set_u8(at, 3);
    e.mem.set_u16(at + 2, 0);
    e.mem.set_u16(at + 4, 1);
    e.mem.set_u16(at + 6, 2);
}
fn vertex(triangle: Ptr, index: i8) -> u32 {
    triangle.addr().wrapping_add((i32::from(index) << 4) as u32)
}
// Typed from 00cd6260
pub fn hk_collide_capsule_util_clostest_point_caps_vs_caps(
    e: &mut Engine,
    ends_a: Ptr,
    radius_a: f32,
    ends_b: Ptr,
    radius_b: f32,
    tolerance: f32,
    out: Ptr,
) -> u32 {
    let out = out.addr();
    e.with_stack(CLOSEST_FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let direction_a = sub(load(e, ends_a.addr() + 0x10), load(e, ends_a.addr()));
        store(e, frame + DIRECTION_A, direction_a);
        let direction_b = sub(load(e, ends_b.addr() + 0x10), load(e, ends_b.addr()));
        store(e, frame + DIRECTION_B, direction_b);
        let status = typed_call!(
            FAMILY,
            0x00d2_2e40,
            crate::havok::gsk::closest_segments(
                e,
                ends_a,
                Ptr::new(frame + DIRECTION_A),
                ends_b,
                Ptr::new(frame + DIRECTION_B),
                Ptr::new(frame + SEGMENTS)
            )
        );
        let radius_sum = crate::native::to_float(
            f64::from(x87_quiet(radius_a)) + f64::from(x87_quiet(radius_b)),
        );
        let limit =
            crate::native::to_float(f64::from(radius_sum) + f64::from(x87_quiet(tolerance)));
        let squared = e.mem.f32(frame + SEGMENTS + 0x20);
        if f64::from(squared) > f64::from(limit) * f64::from(limit) {
            return 1;
        }
        let distance = e.call(X87_SQRT, &args![f64::from(squared)]).f32();
        let normal = out + 0x10;
        let found = if status != 0 {
            let positive = 0.0 < squared;
            if positive {
                for word in 0..4 {
                    let value = e.mem.u32(frame + SEGMENTS + 0x10 + 4 * word);
                    e.mem.set_u32(normal + 4 * word, value);
                }
            }
            positive
        } else {
            let product = cross(direction_a, direction_b);
            let usable = EPSILON < dot3(product, product);
            if usable {
                let answer = load(e, frame + SEGMENTS + 0x10);
                let turned = if 0.0 > dot3(product, answer) {
                    flip(e, product)
                } else {
                    product
                };
                store(e, normal, turned);
            }
            usable
        };
        if !found {
            let magnitude = |e: &Engine, lane: u32| {
                f32::from_bits(
                    x87_quiet_bits(e.mem.u32(frame + DIRECTION_A + 4 * lane)) & 0x7fff_ffff,
                )
            };
            let (x, y, z) = (magnitude(e, 0), magnitude(e, 1), magnitude(e, 2));
            let (mut low, mut first, mut second) = (0u32, 1u32, 2u32);
            let mut least = x;
            if x > y {
                least = y;
                first = 0;
                low = second - 1;
            }
            if least > z {
                second = low;
            }
            store(e, normal, [0.0; 4]);
            let kept = x87_quiet_bits(e.mem.u32(frame + DIRECTION_A + 4 * second));
            e.mem.set_u32(normal + 4 * first, kept);
            let turned = x87_quiet_bits(e.mem.u32(frame + DIRECTION_A + 4 * first));
            e.mem.set_u32(normal + 4 * second, turned ^ 0x8000_0000);
        }
        let unit = normalize(e, load(e, normal));
        store(e, normal, unit);
        let depth = crate::native::to_float(f64::from(x87_quiet(radius_b)) - f64::from(distance));
        let position = scaled_add(depth, load(e, normal), load(e, frame + SEGMENTS));
        store(e, out, position);
        let gap = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));
        e.mem.set_f32(out + 0x1c, gap);
        0
    })
}

// Typed from 00cd6520
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_collide_capsule_util_caps_vs_tri(
    e: &mut Engine,
    capsule: Ptr,
    capsule_radius: f32,
    triangle: Ptr,
    triangle_radius: f32,
    cache: Ptr,
    tolerance: f32,
    search_manifold: u32,
    out: Ptr,
    features: Ptr,
) {
    let (out, features) = (out.addr(), features.addr());
    if features != 0 {
        for slot in 0..3 {
            e.mem.set_u8(features + 8 * slot, 0);
        }
    }
    let vertices = [0, 0x10, 0x20].map(|offset| load(e, triangle.addr() + offset));
    let scale = |e: &Engine, offset: u32| e.mem.f32(cache.addr() + offset);
    let opposite_0 = sub(vertices[2], vertices[1]);
    let opposite_1 = sub(vertices[0], vertices[2]);
    let opposite_2 = sub(vertices[1], vertices[0]);
    let normal = mul(cross(opposite_0, opposite_1), splat(scale(e, 0xc)));
    // The edge planes: each scaled edge crossed with the normal.
    let planes = [
        mul(splat(scale(e, 0)), opposite_0),
        mul(splat(scale(e, 4)), opposite_1),
        mul(splat(scale(e, 8)), opposite_2),
    ]
    .map(|edge| sub(mul(yzx(edge), zxy(normal)), mul(zxy(edge), yzx(normal))));
    // Transposed in place on the stack; every float it moves goes through FLD/FSTP.
    let rows: [Vec4; 3] = [0, 1, 2].map(|row| {
        [0, 1, 2, 3].map(|column| {
            if column == 3 {
                x87_quiet(normal[row])
            } else if column == row {
                planes[column][row]
            } else {
                x87_quiet(planes[column][row])
            }
        })
    });
    let first_offset = crate::native::to_float(f64::from(scale(e, 0x10)) * -f64::from(scale(e, 0)));
    let offset = [first_offset, 0.0, 0.0, 0.0];
    let capsule_start = load(e, capsule.addr());
    let capsule_end = load(e, capsule.addr() + 0x10);
    let in_frame = |point: Vec4| {
        let relative = sub(point, vertices[0]);
        add_lanes(
            add_lanes(
                mul(splat(relative[1]), rows[1]),
                mul(splat(relative[0]), rows[0]),
            ),
            add_lanes(mul(splat(relative[2]), rows[2]), offset),
        )
    };
    let ends = [in_frame(capsule_start), in_frame(capsule_end)];

    let capsule_radius = x87_quiet(capsule_radius);
    let triangle_radius = x87_quiet(triangle_radius);
    let tolerance = x87_quiet(tolerance);
    let radius_sum =
        crate::native::to_float(f64::from(capsule_radius) + f64::from(triangle_radius));
    let limit = crate::native::to_float(f64::from(radius_sum) + f64::from(tolerance));
    let large = x87_quiet(e.mem.f32(LARGE_GAP));
    for slot in 0..3 {
        e.mem.set_f32(out + 0x20 * slot + 0x1c, large);
    }
    if less_mask(splat(limit), ends[0]) & less_mask(splat(limit), ends[1]) != 0 {
        return;
    }
    let below = -limit;
    let start_height = x87_quiet(ends[0][3]);
    let end_height = x87_quiet(ends[1][3]);
    if below > start_height && end_height < below {
        return;
    }
    let zero = [0.0; 4];
    let masks = [less_mask(ends[0], zero), less_mask(ends[1], zero)];
    let frame = CapsuleTriangle {
        capsule,
        capsule_radius,
        triangle,
        triangle_radius,
        tolerance,
        out,
        features,
        radius_sum,
        large,
        normal,
        rows,
        ends,
        masks,
    };

    if (masks[0] ^ masks[1]) & 8 != 0 {
        // The ends are on both sides of the plane: where the axis crosses it.
        let fraction = crate::native::to_float(
            f64::from(start_height) / (f64::from(start_height) - f64::from(end_height)),
        );
        let crossing = add_lanes(
            mul(sub(load(e, ONES), splat(fraction)), ends[0]),
            mul(ends[1], splat(fraction)),
        );
        if less_mask(crossing, load(e, ZERO_VECTOR)) & 7 == 7 {
            pierce_contacts(e, &frame, start_height);
            return;
        }
    }

    // The frame's locals from 0xd0: the capsule's direction, at 0xe0 and 0xf0 an edge capsule
    // or (0xe0) an edge's direction, at 0x100 the closest-segments result.
    e.with_stack(0x60, |e, locals| {
        let locals = locals.addr();
        store(e, locals, sub(capsule_end, capsule_start));
        let either = masks[0] | masks[1];
        if either & 7 == 7 {
            end_contacts(e, &frame, locals);
        } else if search_manifold != 0 {
            manifold_contacts(e, &frame, either, locals);
        } else {
            edge_contacts(e, &frame, 0, true, out, locals);
        }
    });
}
