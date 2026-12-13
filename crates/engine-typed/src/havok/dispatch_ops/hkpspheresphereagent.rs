use super::hkpsphereboxagent::profile_record;
use super::{load_vec, mul, store_vec, sum3, zip_with, Vec4};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
const LABEL_SPHERE_SPHERE: u32 = 0x010c_f1a4;
const LABEL_END: u32 = 0x010c_41f8;
/// The CRT square root (`00ec6040`, argument in ST0, result in ST0).
const X87_SQRT: u32 = 0x00ec_6040;
/// The vector (the first row of the identity `hkMatrix3`) that is the normal of two spheres
/// with the same centre.
const COINCIDENT_NORMAL: u32 = 0x0126_8370;

/// What the two radii and the centres give: `(A - B)`, the radii and the centre of B.
struct Spheres {
    /// The sphere radius of A and B (the `float`s at `shape + 0x10`, taken through the x87).
    radius_a: f32,
    radius_b: f32,
    /// The centre of A minus the centre of B, and the centre of B.
    difference: Vec4,
    centre_b: Vec4,
}

/// Reads the radii and centres of the two bodies.
fn spheres(e: &Engine, body_a: u32, body_b: u32) -> Spheres {
    let radius_a = x87_quiet(e.mem.f32(e.mem.u32(body_a) + 0x10));
    let radius_b = x87_quiet(e.mem.f32(e.mem.u32(body_b) + 0x10));
    let centre_a = load_vec(e, e.mem.u32(body_a + 8) + 0x30);
    let centre_b = load_vec(e, e.mem.u32(body_b + 8) + 0x30);
    Spheres {
        radius_a,
        radius_b,
        difference: zip_with(centre_a, centre_b, |a, b| a - b),
        centre_b,
    }
}

/// `1 / sqrt(distance squared)` the way the exe makes it for a positive squared distance: the
/// CRT's `sqrt` rounded to a `float`, divided into one on the x87 and rounded again.
fn inverse_distance(e: &mut Engine, distance_squared: f32) -> f32 {
    let root = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(distance_squared)]).f64());
    crate::native::to_float(1.0 / f64::from(root))
}

/// The contact the sphere pair leaves: the position and the normal (fourth lane: the
/// separating distance).
struct Contact {
    position: Vec4,
    normal: Vec4,
}

/// The contact of `processCollision` (`00d3f780`) for squared distance `distance_squared` of
/// the centres (above zero: the normal is the difference times the inverse distance and the
/// separating distance the product of the squared distance and the inverse distance, less the
/// radius sum, all in `f64` until the store; else the normal is the constant at `01268370`
/// and the separating distance the negated radius sum).
fn process_contact(e: &mut Engine, s: &Spheres, distance_squared: f32) -> Contact {
    let radius_sum = f64::from(s.radius_a) + f64::from(s.radius_b);
    let (mut normal, separation) = if distance_squared > 0.0 {
        let inverse = inverse_distance(e, distance_squared);
        (
            mul([inverse; 4], s.difference),
            crate::native::to_float(f64::from(distance_squared) * f64::from(inverse) - radius_sum),
        )
    } else {
        (
            load_vec(e, COINCIDENT_NORMAL),
            crate::native::to_float(-radius_sum),
        )
    };
    let position = add(mul([s.radius_b; 4], normal), s.centre_b);
    normal[3] = separation;
    Contact { position, normal }
}

fn closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let s = spheres(e, body_a.addr(), body_b.addr());
    let reach = crate::native::to_float(
        f64::from(s.radius_a) + f64::from(s.radius_b) + f64::from(e.mem.f32(input.addr() + 8)),
    );
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(reach) * f64::from(reach);
    if f64::from(distance_squared) < reach_squared {
        e.with_stack(0x28, |e, point| {
            let point = point.addr();
            let radius_sum = f64::from(s.radius_b) + f64::from(s.radius_a);
            let (mut normal, projected) = if distance_squared > 0.0 {
                let inverse = inverse_distance(e, distance_squared);
                (
                    mul([inverse; 4], s.difference),
                    crate::native::to_float(f64::from(distance_squared) * f64::from(inverse)),
                )
            } else {
                let constant = load_vec(e, COINCIDENT_NORMAL);
                let stale = f32::from_bits(e.mem.u32(point + 0x1c));
                ([constant[0], constant[1], constant[2], stale], 0.0)
            };
            let position = add(mul([s.radius_b; 4], normal), s.centre_b);
            normal[3] = crate::native::to_float(f64::from(projected) - radius_sum);
            store_vec(e, point, position);
            store_vec(e, point + 0x10, normal);
            e.mem.set_u32(point + 0x20, body_a.addr());
            e.mem.set_u32(point + 0x24, body_b.addr());
            e.vcall(collector.addr(), 4, &args![point]);
        });
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f6a0
pub fn static_penetration(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let s = spheres(e, body_a.addr(), body_b.addr());
    let radius_sum = crate::native::to_float(f64::from(s.radius_a) + f64::from(s.radius_b));
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(radius_sum) * f64::from(radius_sum);
    if f64::from(distance_squared) < reach_squared {
        e.vcall(collector.addr(), 4, &args![body_a, body_b]);
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3fcc0
pub fn penetration(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00d3_f6a0,
        static_penetration(e, body_a, body_b, input, collector)
    );
}

// Typed from 00d3f780
pub fn process_contact_pair(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let id_at = this.addr() + 0xc;
    let s = spheres(e, body_a.addr(), body_b.addr());
    let reach = crate::native::to_float(
        f64::from(s.radius_a) + f64::from(s.radius_b) + f64::from(e.mem.f32(input.addr() + 8)),
    );
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(reach) * f64::from(reach);
    if f64::from(distance_squared) < reach_squared {
        let record = e.mem.u32(output.addr());
        let found = process_contact(e, &s, distance_squared);
        store_vec(e, record, found.position);
        store_vec(e, record + 0x10, found.normal);
        if e.mem.u16(id_at) == 0xffff {
            let manager = e.mem.u32(this.addr() + 8);
            let id = e
                .vcall(
                    manager,
                    0xc,
                    &args![body_a, body_b, input, output, 0u32, record],
                )
                .u16();
            e.mem.set_u16(id_at, id);
        }
        let id = e.mem.u16(id_at);
        if id != 0xffff {
            e.mem.set_u32(record + 0x20, u32::from(id));
            let free = e.mem.u32(output.addr());
            e.mem.set_u32(output.addr(), free.wrapping_add(0x30));
        }
    } else {
        let id = e.mem.u16(id_at);
        if id != 0xffff {
            let manager = e.mem.u32(this.addr() + 8);
            let second = e.mem.u32(output.addr() + 4);
            e.vcall(manager, 0x14, &args![u32::from(id), second]);
            e.mem.set_u16(id_at, 0xffff);
        }
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f980
pub fn closest_pair(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3fb20
pub fn static_closest_pair(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(e, body_a, body_b, input, collector);
}
