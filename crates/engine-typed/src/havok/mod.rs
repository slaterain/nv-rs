//! The Havok family: the physics world's step (`bhkWorld::Update`, `00c6ae70`, once a frame) and what
//! it calls for every body and every pair of touching shapes each frame, hottest first (the street's
//! calls a frame, 2026-11-21 profile): the collision filter's tests, the terrain's height field
//! triangles, the shapes' bounding boxes and vertices, the transform, rotation and quaternion maths,
//! and the rigid bodies' position and rotation getters.
//!
//! - [`filter`]: `bhkCollisionFilter::IsCollisionEnabled` and the filter's four pair tests (two
//!   collidables, two bodies' roots, a ray against a shape key, a world ray against a collidable).
//! - [`height_field`]: the terrain's height (`hkBSHeightFieldShape::getHeightAtImpl`), its triangle
//!   split, and the triangle height field collection's child shape, bounding box, welding info and
//!   height field.
//! - [`shapes`]: the capsule's and the sphere's bounding boxes, and the vertices the convex agents
//!   ask the sphere, the triangle and the convex vertices shapes for.
//! - [`maths`]: `hkMatrix3::setTranspose`, `hkTransform::setInverse`, `setMul` and
//!   `setMulInverseMul`, `hkQuaternion::setMul` and the rotation of a quaternion.
//! - [`bodies`]: `bhkRigidBody::GetPosition` and `GetRotation` (the collision family's world-data
//!   update calls them directly).
//!
//! Callers in this family call each other directly (`typed_call!`), and a shape's slot is answered
//! directly when it holds the known body; everything else stays by address.
//!
//! **Threads.** The original runs the step on an AI thread and the scene's world-data update and
//! the ray casts on the main thread too: [`Threads::Both`]. **Floats.** The SSE parts compute in
//! `f32` lane by lane in the exe's operand order (`MINPS`/`MAXPS` keep the exe's operand choice). The
//! few x87 steps are single operations on two floats (a radius plus a tolerance, a height plus the
//! bias): one `f32` operation, which is the exe's result at 53 bits and at 24 bits alike (a float
//! sum correctly rounded once; ADR-0014 leaves results outside float range and NaN payloads aside).
//! Floats the exe only moves through the x87 are quieted as `FLD`/`FSTP` quiets them.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod bodies;
pub mod filter;
pub mod height_field;
pub mod maths;
pub mod shapes;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(49);

/// `NV_TYPED=havok:off` turns it off. On by default, proved by its differential tests (each planted
/// mutant caught) and review.
pub static HAVOK: Family = Family {
    name: "havok",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c8_4740, filter::is_collision_enabled(u32, u32) -> bool),
        entry!(0x00c8_4880, filter::collidables(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c8_48b0, filter::bodies(Ptr, Ptr, u32, Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00c8_4900, filter::ray_and_shape(Ptr, Ptr, Ptr, u32, Ptr, u32) -> Ptr),
        entry!(0x00c8_4930, filter::world_ray(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ca_fec0, height_field::height_at(Ptr, i32, i32) -> f32),
        entry!(0x00cb_0020, height_field::triangle_flip(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_6450, height_field::height_field_of(Ptr) -> Ptr),
        entry!(0x00d2_6460, height_field::collection_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00d2_64d0, height_field::set_welding_info(Ptr, u32, u16)),
        entry!(0x00d2_6510, height_field::child_shape(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d2_25e0, shapes::capsule_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00cd_8100, shapes::sphere_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00cd_8080, shapes::sphere_vertices(Ptr, Ptr, i32, Ptr)),
        entry!(0x00d2_0370, shapes::triangle_vertices(Ptr, Ptr, i32, Ptr)),
        entry!(0x00d2_0270, shapes::triangle_supporting_vertex(Ptr, Ptr, Ptr)),
        entry!(0x00d5_9060, shapes::convex_vertices(Ptr, Ptr, i32, Ptr)),
        entry!(0x00cd_4ba0, maths::set_transpose(Ptr, Ptr)),
        entry!(0x00cb_21e0, maths::set_inverse(Ptr, Ptr)),
        entry!(0x00cb_2240, maths::set_mul(Ptr, Ptr, Ptr)),
        entry!(0x00cb_22f0, maths::set_mul_inverse_mul(Ptr, Ptr, Ptr)),
        entry!(0x00c6_6320, maths::quaternion_set_mul(Ptr, Ptr, Ptr)),
        entry!(0x00cb_2d90, maths::rotation_from_quaternion(Ptr, Ptr)),
        entry!(0x00c8_d0f0, bodies::position(Ptr, Ptr) -> Ptr),
        entry!(0x00c8_d130, bodies::rotation(Ptr, Ptr) -> Ptr),
    ]
}
