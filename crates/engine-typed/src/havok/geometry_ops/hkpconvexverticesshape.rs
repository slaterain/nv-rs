use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const PROFILE_BEGIN_CONVEX: u32 = 0x010d_0fb0;
const PROFILE_END: u32 = 0x010c_41f8;
fn cast_ray_against_hull(e: &mut Engine, me: u32, input: u32, out: u32) -> bool {
    if e.mem.u32(me + PLANE_EQUATIONS + 4) == 0 {
        let piece = e.mem.u32(me + CONVEX_PIECE);
        if piece != 0 {
            build_plane_equations(e, me, piece);
        }
    }
    let mut entry = x87_quiet(e.global::<f32>(MINUS_ONE));
    let mut exit = x87_quiet(e.mem.f32(out + OUT_HIT_FRACTION));
    let mut normal: Vec4 = [0.0; 4];
    let from = load_vec(e, input + RAY_FROM);
    let to = load_vec(e, input + RAY_TO);

    let distance = |plane: Vec4, point: Vec4| -> f32 {
        (plane[1] * point[1] + plane[0] * point[0]) + (plane[2] * point[2] + plane[3])
    };
    let planes_size = e.mem.i32(me + PLANE_EQUATIONS + 4);
    let mut index = planes_size.wrapping_sub(1);
    if index < 0 {
        return false;
    }
    while index >= 0 {
        let data = e.mem.u32(me + PLANE_EQUATIONS);
        let plane = load_vec(e, data.wrapping_add((index as u32) << 4));
        let start = distance(plane, from);
        let end = distance(plane, to);

        let start_behind = start < 0.0 || start.is_nan();
        let end_behind = end < 0.0 || end.is_nan();
        if start_behind {
            if !end_behind {
                let crossing =
                    crate::native::to_float(f64::from(start) / (f64::from(start) - f64::from(end)));

                if !(crossing)
                    .partial_cmp(&(exit))
                    .is_some_and(|order| order.is_gt())
                {
                    exit = crossing;
                }
                if exit < entry {
                    return false;
                }
            }
        } else if end_behind {
            let crossing =
                crate::native::to_float(f64::from(start) / (f64::from(start) - f64::from(end)));
            if crossing >= entry {
                entry = crossing;
                normal = plane;
            }
            if exit < entry {
                return false;
            }
        } else {
            return false;
        }
        index -= 1;
    }

    if entry < 0.0 {
        return false;
    }
    let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(out + OUT_HIT_FRACTION, entry);
    for (lane, value) in normal.into_iter().enumerate() {
        e.mem.set_f32(
            out + OUT_NORMAL + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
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
const CONVEX_PIECE: u32 = 0x50;
const MINUS_ONE: u32 = 0x0101_2054;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_NORMAL: u32 = 0x00;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const PLANE_EQUATIONS: u32 = 0x54;
const PROFILE_SLOT: u32 = 0x0126_835c;
const RAY_FROM: u32 = 0x00;
const RAY_TO: u32 = 0x10;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
type Vec4 = [f32; 4];
fn build_plane_equations(e: &mut Engine, this: u32, piece: u32) {
    let face_vertices = e.mem.u32(piece + PIECE_FACE_VERTICES);
    let mut offsets = e.mem.u32(piece + PIECE_FACE_OFFSETS);
    let face_count = e.mem.i32(piece + PIECE_FACE_OFFSETS_SIZE).wrapping_sub(1);
    let array = this + PLANE_EQUATIONS;
    for _ in 0..face_count.max(0) {
        let face = face_vertices.wrapping_add(u32::from(e.mem.u16(offsets)));
        let corners: [[f32; 3]; 3] = std::array::from_fn(|corner| {
            let index = u32::from(
                e.mem
                    .u8(face + u32::try_from(corner).expect("index fits in a game word")),
            );
            vertex_through_x87(e, this, index)
        });
        let [v0, v1, v2] = corners;
        let a: [f32; 3] = std::array::from_fn(|axis| v1[axis] - v0[axis]);
        let b: [f32; 3] = std::array::from_fn(|axis| v2[axis] - v0[axis]);
        let normal = [
            b[2] * a[1] - b[1] * a[2],
            b[0] * a[2] - b[2] * a[0],
            b[1] * a[0] - b[0] * a[1],
        ];
        let squared = normal[2] * normal[2] + (normal[1] * normal[1] + normal[0] * normal[0]);
        let inverse = inverse_length(e, squared);
        let plane: [f32; 3] = normal.map(|lane| inverse * lane);
        let along = plane[2] * v0[2] + (plane[1] * v0[1] + plane[0] * v0[0]);
        let zero: f32 = e.global(ZEROS);
        let distance = x87_quiet(zero - along);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    0x10u32 as i32
                )
            );
        }
        offsets = offsets.wrapping_add(2);
        let size = e.mem.u32(array + 4);
        let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(0x10));
        store_vec(e, slot, [plane[0], plane[1], plane[2], distance]);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
}

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PIECE_FACE_OFFSETS: u32 = 0x28;
const PIECE_FACE_OFFSETS_SIZE: u32 = 0x2c;
const PIECE_FACE_VERTICES: u32 = 0x1c;
const ZEROS: u32 = 0x010c_7160;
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

fn vertex_through_x87(e: &Engine, this: u32, index: u32) -> [f32; 3] {
    let (block, lane) = vertex_slot(e, this, index);
    std::array::from_fn(|axis| {
        x87_quiet(
            e.mem.f32(
                block + 0x10 * u32::try_from(axis).expect("index fits in a game word") + 4 * lane,
            ),
        )
    })
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn vertex_slot(e: &Engine, this: u32, index: u32) -> (u32, u32) {
    let data = e.mem.u32(this + ROTATED_VERTICES);
    (
        data.wrapping_add((index >> 2).wrapping_mul(FOUR_VECTORS)),
        index & 3,
    )
}
const FOUR_VECTORS: u32 = 0x30;
const ROTATED_VERTICES: u32 = 0x40;
// Typed from 00d592a0
pub fn hkp_convex_vertices_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CONVEX);
    let hit = cast_ray_against_hull(e, this.addr(), input.addr(), output.addr());
    profile_record(e, PROFILE_END);
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
