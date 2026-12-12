use engine_core::prelude::*;
use std::cmp::Ordering;
fn contact_relation(e: &Engine, this: u32, other: u32, a: f32, sum: f32, limit: u32) -> u32 {
    let load = |base: u32, lane: u32| e.mem.f32(base + 4 * lane);
    let difference: [f32; 3] = std::array::from_fn(|i| {
        load(this, u32::try_from(i).expect("index fits in a game word"))
            - load(other, u32::try_from(i).expect("index fits in a game word"))
    });
    let other_normal: [f32; 3] = std::array::from_fn(|i| {
        load(
            other,
            4 + u32::try_from(i).expect("index fits in a game word"),
        )
    });
    let this_normal: [f32; 3] = std::array::from_fn(|i| {
        load(
            this,
            4 + u32::try_from(i).expect("index fits in a game word"),
        )
    });

    let sum3 = |p: [f32; 3]| p[2] + (p[1] + p[0]);
    let along_other = sum3(std::array::from_fn(|i| other_normal[i] * difference[i]));
    let along_this = sum3(std::array::from_fn(|i| this_normal[i] * difference[i]));
    let normals = sum3(std::array::from_fn(|i| this_normal[i] * other_normal[i]));
    let one = e.mem.f64(ONE);
    let scaled = (f64::from(normals) - one) * f64::from(a);
    let behind = crate::native::to_float(-f64::from(along_this) + scaled);
    let ahead = crate::native::to_float(scaled + f64::from(along_other));

    if sum < behind {
        return 0;
    }
    let word = e.mem.u32(this + 0x20);
    if f64::from(normals) > e.mem.f64(PARALLEL_DOT) && word == 0xffff {
        return 0;
    }
    let distance_this = f64::from(e.mem.f32(this + 0x1c));
    let distance_other = f64::from(e.mem.f32(other + 0x1c));
    if word == 0xffff
        && f64::from(normals) < e.mem.f64(LOW_DOT)
        && f64::from(behind) + f64::from(ahead) < e.mem.f64(SMALL_DEPTH)
    {
        let bound = crate::native::to_float(-f64::from(sum) * 2.0);
        if distance_other + distance_this < f64::from(bound) {
            return 2;
        }
    }
    let tolerance = if word == 0xffff {
        0.0f32
    } else {
        crate::native::to_float(f64::from(e.mem.f32(limit)) * e.mem.f64(TOLERANCE_SCALE))
    };

    let remaining = (distance_this - f64::from(tolerance)).partial_cmp(&distance_other);
    u32::from(matches!(remaining, Some(Ordering::Less) | None))
}
const LOW_DOT: u32 = 0x0102_17d8;
const ONE: u32 = 0x0101_2070;
const PARALLEL_DOT: u32 = 0x010c_c5d0;
const SMALL_DEPTH: u32 = 0x0101_ffa0;
const TOLERANCE_SCALE: u32 = 0x0103_c7c8;
const UPDATE_SHAPE_CALLBACK: u32 = 0x00da_3f90;
// Typed from 00da37d0
pub fn contact_comparison_returns_two_for_a_conflict(
    e: &mut Engine,
    this_contact: Ptr,
    other: Ptr,
    tolerance: f32,
    limit: Ptr,
    margin: f32,
) -> u32 {
    let sum = crate::native::to_float(f64::from(tolerance) + f64::from(margin));
    contact_relation(
        e,
        this_contact.addr(),
        other.addr(),
        tolerance,
        sum,
        limit.addr(),
    )
}

// Typed from 00da48e0
pub fn hk_agent1n_machine_update_shape_collection_filter(e: &mut Engine, track: Ptr, input: Ptr) {
    e.call(0x00da_44d0, &args![track, input, UPDATE_SHAPE_CALLBACK]);
}
