//! The Havok family: the physics world's step (`bhkWorld::Update`, `00c6ae70`, once a frame) and what
//! it calls for every body and every pair of touching shapes each frame, hottest first (the street's
//! calls a frame, 2026-11-21 profile): the bodies' integrator, the narrow phase's agents, the collision
//! filter's tests, the terrain's height field triangles, the shapes' bounding boxes and vertices, the
//! transform, rotation and quaternion maths, the bodies' accessors and the collision objects'
//! world-data update.
//!
//! - [`motion`]: `hkRigidMotionUtilApplyForcesAndStep`, `ApplyForcesAndBuildAccumulators` and
//!   `ApplyAccumulators`: every body's gravity, damping, integration and deactivation check.
//! - [`agents`]: `hkBvTreeAgent3::process`, `hkPredGskAgent3::process` and the thread's memory
//!   router.
//! - [`filter`]: `bhkCollisionFilter::IsCollisionEnabled` and the filter's four pair tests (two
//!   collidables, two bodies' roots, a ray against a shape key, a world ray against a collidable).
//! - [`height_field`]: the terrain's height (`hkBSHeightFieldShape::getHeightAtImpl`), its triangle
//!   split, and the triangle height field collection's child shape, bounding box, welding info and
//!   height field.
//! - [`shapes`]: the capsule's and the sphere's bounding boxes, the vertices the convex agents ask
//!   the sphere, the triangle and the convex vertices shapes for, and the packed triangle strips'
//!   child triangle.
//! - [`maths`]: `hkMatrix3::setTranspose`, `hkTransform::setInverse`, `setMul` and
//!   `setMulInverseMul`, `hkQuaternion::setMul`, the rotation of a quaternion, its normalisation,
//!   packing and angle, the rotated direction and the rows times a vector.
//! - [`bodies`]: `bhkRigidBody`'s position, rotation and centre of mass getters, the motions'
//!   velocity setters, `hkpEntity::activate` and the other accessors read for every moving body.
//! - [`objects`]: `bhkCollisionObject::UpdateWorldData` and the base update it continues in.
//! - [`bounds`]: `hkAabbUtil::calcAabb`, the convex vertices shape's and the sampled height
//!   field's boxes, and the terrain tree's box query (its cells, keys and next key).
//! - [`mopp`]: the MOPP trees' box query and ray cast and their virtual machines' entries.
//! - [`gsk`]: the convex pairs' closest point, feature distance and cache export, the triangle
//!   cache and the closest points of two segments.
//! - [`world`]: the force controllers, the bodies' position setters, the entity listener, the
//!   character controller's radius and distance, the ragdoll's bone bodies, `hkArray` growth.
//! - [`arrays`]: the 16-byte element `hkArray` code of the tree nodes: append, release, the elements'
//!   constructor and the allocator's free slot.
//! - [`casts`] also: the world's ray cast and ray caster and the ragdoll's penetration cast.
//! - [`solver`]: the constraint solver's main loop (`hkSolveConstraints`): the elements' set-up, the
//!   Jacobian rows' impulses of every sub-step and the elements' integration.
//!
//! Callers in this family call each other directly (`typed_call!`), and a shape's or a collision
//! object's slot is answered directly when it holds the known body; everything else stays by
//! address.
//!
//! **Threads.** The original runs the step on an AI thread and the scene's world-data update and
//! the ray casts on the main thread too: [`Threads::Both`]. **Floats.** The SSE parts compute in
//! `f32` lane by lane in the exe's operand order (`MINPS`/`MAXPS` keep the exe's operand choice). The
//! x87 steps run at the running thread's precision (`crate::native::Real`, `at_precision`): the
//! step runs on main and on the Havok threads, and `solve` runs the solver set-up beside the
//! integrator on one thread, so every part of it rounds alike; the rest are single operations on
//! two floats (a radius plus a tolerance, a height plus the bias): one `f32` operation, which is the
//! exe's result at 53 bits and at 24 bits alike (ADR-0014 leaves results outside float range and
//! NaN payloads aside). Floats the exe only moves through the x87 are quieted as `FLD`/`FSTP`
//! quiets them.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

/// `$e` computed with `R` the running thread's x87 precision ([`crate::native::Real`]): `f32` on main
/// (24 bits), `f64` on the Havok threads (53 bits): the x87 steps between two float stores, each
/// rounded as the exe rounds it on that thread.
macro_rules! at_precision {
    ($e:expr) => {
        if crate::native::float_precision() {
            type R = f32;
            $e
        } else {
            type R = f64;
            $e
        }
    };
}

pub mod agents;
pub mod arrays;
pub mod bodies;
pub mod bounds;
pub mod casts;
pub mod filter;
pub mod gsk;
pub mod height_field;
pub mod hkdataobject_a;
pub mod hkdataobject_b;
pub mod hkdataobject_c;
pub mod hkdataobject_d;
pub mod hkdataobjectdict_a;
pub mod hkdataobjectdict_b;
pub mod hkdataobjectdict_c;
pub mod keyframe;
pub mod maths;
pub mod mopp;
pub mod motion;
pub mod objects;
pub mod shapes;
pub mod solver;
pub mod world;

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
        entry!(0x00d2_8a30, motion::apply_forces_and_step(Ptr, Ptr, Ptr, Ptr, i32, u32) -> i32),
        entry!(0x00d2_9bf0, motion::apply_accumulators(Ptr, Ptr, Ptr, Ptr, i32, u32) -> i32),
        entry!(0x00d2_9830, motion::apply_forces_and_build_accumulators(Ptr, Ptr, i32, u32, Ptr) -> Ptr),
        entry!(0x00c7_f700, maths::set_rotated_dir(Ptr, Ptr, Ptr)),
        entry!(0x004b_4ab0, maths::rows_times_vector(Ptr, Ptr, Ptr)),
        entry!(0x004b_4ad0, maths::rows_times_vector_body(Ptr, Ptr, Ptr)),
        entry!(0x0056_11c0, maths::normalize(Ptr)),
        entry!(0x0056_11e0, maths::normalize_body(Ptr)),
        entry!(0x00d9_75d0, maths::pack_quaternion(Ptr) -> u32),
        entry!(0x00c7_4a70, maths::acos(f32) -> f32),
        entry!(0x00c7_4c20, maths::quaternion_angle(Ptr) -> f32),
        entry!(0x00c8_d200, bodies::centre_of_mass_local(Ptr, Ptr) -> Ptr),
        entry!(0x00c8_d240, bodies::centre_of_mass_in_world(Ptr, Ptr) -> Ptr),
        entry!(0x00c8_64b0, bodies::set_linear_velocity(Ptr, Ptr)),
        entry!(0x00c8_64d0, bodies::set_angular_velocity(Ptr, Ptr)),
        entry!(0x00ca_86c0, bodies::keyframed_word(Ptr) -> u32),
        entry!(0x00c8_7a40, bodies::world_of(Ptr) -> u32),
        entry!(0x00ca_c980, bodies::proxy_phantom(Ptr) -> u32),
        entry!(0x00c9_c1d0, bodies::activate(Ptr)),
        entry!(0x00c6_63d0, bodies::ref_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00c6_5890, objects::update_world_data(Ptr, u32)),
        entry!(0x00c6_b670, objects::ni_update_world_data(Ptr, u32)),
        entry!(0x00c6_59a0, objects::q_keyframe(Ptr) -> bool),
        entry!(0x00ca_3b10, shapes::welding_enabled(Ptr) -> bool),
        entry!(0x00ca_39a0, shapes::triangle_construct(Ptr, f32) -> Ptr),
        entry!(0x00ca_3c40, shapes::strips_child_shape(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d0_70a0, shapes::nothing(Ptr, u32, u32)),
        entry!(0x00c8_5750, agents::memory_router() -> u32),
        entry!(0x00d2_d890, agents::bv_tree_process(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00d4_1a30, agents::pred_gsk_process(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00c8_e160, keyframe::apply_hard_keyframe(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c7_4c90, keyframe::quaternion_axis(Ptr, Ptr)),
        entry!(0x0056_1690, keyframe::object_set_linear_velocity(Ptr, Ptr)),
        entry!(0x0056_17c0, keyframe::object_set_angular_velocity(Ptr, Ptr)),
        entry!(0x0056_16d0, keyframe::rigid_set_linear_velocity(Ptr, Ptr)),
        entry!(0x0056_1800, keyframe::rigid_set_angular_velocity(Ptr, Ptr)),
        entry!(0x0056_1730, keyframe::within(Ptr, Ptr, f32) -> u32),
        entry!(0x00c6_bbb0, objects::set_transform(Ptr, Ptr)),
        entry!(0x00c6_b5f0, objects::rotations_match(Ptr, Ptr, f32) -> bool),
        entry!(0x00cb_3200, bodies::rigid_t_rotation(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_3370, bodies::rigid_t_position(Ptr, Ptr) -> Ptr),
        entry!(0x00c6_d840, bodies::get_property(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00c8_5ef0, bodies::world_object_property(Ptr, u32, u32) -> Ptr),
        entry!(0x00ca_c0f0, bodies::proxy_world(Ptr) -> u32),
        entry!(0x00ca_c110, bodies::un_mark_write(Ptr) -> u32),
        entry!(0x00cf_cc20, bodies::release(Ptr)),
        entry!(0x0062_1270, bodies::flags_masked(u32, u32) -> u32),
        entry!(0x0062_6870, bodies::clear_count(Ptr)),
        entry!(0x0062_6790, bodies::empty_loop(u32, i32)),
        entry!(0x00c7_f640, maths::set_transformed_pos(Ptr, Ptr, Ptr)),
        entry!(0x00cd_4e00, maths::matrix_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00cb_2160, maths::transform_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00ca_37e0, shapes::strips_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00d5_8ee0, shapes::convex_supporting_vertex(Ptr, Ptr, Ptr)),
        entry!(0x00d5_8d10, shapes::convex_sphere_count(Ptr) -> u32),
        entry!(0x00cf_edd0, agents::process_agent(Ptr, Ptr, Ptr)),
        entry!(0x00cb_f710, casts::add_broad_phase_handle(Ptr, Ptr, u32) -> f32),
        entry!(0x00cf_2510, casts::phantom_cast_ray(Ptr, Ptr, u32)),
        entry!(0x00d2_6b30, casts::tree_cast(Ptr, u32, u32, u32)),
        entry!(0x00d2_60d0, casts::field_cast(Ptr, Ptr, u32, Ptr)),
        entry!(0x00c9_e2a0, casts::convex_cast(Ptr, u32, Ptr, Ptr)),
        entry!(0x00ca_9440, casts::closest_add_hit(Ptr, Ptr, Ptr)),
        entry!(0x00cf_0860, casts::shape_keys(Ptr, i32, Ptr) -> i32),
        entry!(0x0043_b4d0, filter::layer_of(Ptr) -> u32),
        entry!(0x0062_4070, filter::biped_layer(Ptr) -> bool),
        entry!(0x00d2_6230, bounds::calc_aabb(Ptr, Ptr, Ptr, f32, Ptr)),
        entry!(0x00d5_91d0, bounds::convex_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00d2_49f0, bounds::field_aabb(Ptr, Ptr, f32, Ptr)),
        entry!(0x00d2_6940, bounds::query_extents(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d2_6ba0, bounds::tree_query_aabb(Ptr, Ptr, Ptr, i32) -> i32),
        entry!(0x00d2_63a0, bounds::next_key(Ptr, u32) -> u32),
        entry!(0x00dd_1da0, mopp::obb_query_aabb(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d5_4810, mopp::shape_query_aabb(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00dd_2ed0, mopp::long_ray(Ptr, u32, Ptr, Ptr, u32, Ptr)),
        entry!(0x00d5_4720, mopp::shape_cast_ray(Ptr, u32, Ptr, u32)),
        entry!(0x00da_9880, gsk::convert_feature(Ptr, Ptr, Ptr)),
        entry!(0x00da_9790, gsk::export_cache(Ptr, Ptr)),
        entry!(0x00da_bca0, gsk::closest_point(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00da_fe70, gsk::init_triangle(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d2_2e40, gsk::closest_segments(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00cb_9770, world::force_update(Ptr, u32)),
        entry!(0x00c7_fa90, world::scene_object_of(Ptr) -> u32),
        entry!(0x00c9_08c0, world::reserve(Ptr, Ptr, i32, i32)),
        entry!(0x00c9_0940, world::reserve_more(Ptr, Ptr, i32)),
        entry!(0x0066_d9e0, arrays::append_element(Ptr, u32, u32) -> Ptr),
        entry!(0x0066_dab0, arrays::release_with_allocator(Ptr)),
        entry!(0x0066_dae0, arrays::release(Ptr, u32)),
        entry!(0x0066_db30, arrays::construct_elements(u32, i32, u32, u32)),
        entry!(0x0066_db70, arrays::free_block(Ptr, u32, u32) -> u32),
        entry!(0x00cb_2450, world::set_axis_angle(Ptr, Ptr, f32)),
        entry!(0x00ce_5070, world::qs_from_transform(Ptr, Ptr)),
        entry!(0x00cb_0f30, world::to_lower(u32) -> u8),
        entry!(0x00c9_a430, world::listener_body(Ptr, u32) -> u32),
        entry!(0x00c9_a600, world::entity_added(Ptr, u32)),
        entry!(0x00c8_7a50, world::world_rw(Ptr) -> u32),
        entry!(0x00c8_63e0, world::motion_set_position_and_rotation(Ptr, u32, u32)),
        entry!(0x00ca_8860, world::body_set_position_and_rotation(Ptr, Ptr, Ptr)),
        entry!(0x00c8_d1d0, world::set_pos_rot(Ptr, Ptr, Ptr)),
        entry!(0x00ca_c960, world::proxy_set_velocity(Ptr, Ptr)),
        entry!(0x00c7_be20, world::bone_bodies(Ptr, Ptr)),
        entry!(0x00c6_e280, world::controller_radius(Ptr) -> f32),
        entry!(0x00c6_d6b0, world::controller_distance(Ptr, Ptr, u32)),
        entry!(0x00d2_6310, casts::rotate_normal_add_hit(Ptr, Ptr, Ptr)),
        entry!(0x00cb_f860, casts::caster_cast_ray(Ptr, Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00c9_1f70, casts::world_cast_ray(Ptr, u32, u32)),
        entry!(0x00ca_1c50, casts::ragdoll_cast_ray(Ptr, Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c7_f750, maths::set_mul3(Ptr, Ptr, Ptr)),
        entry!(0x00cb_32a0, bodies::rigid_t_centre_in_world(Ptr, Ptr) -> Ptr),
        entry!(0x00d8_d030, solver::solve_constraints(u32, u32, u32, u32) -> u32),
        entry!(0x00db_a650, hkdataobject_a::hk_data_class_constructor(Ptr, u32) -> Ptr),
        entry!(0x00db_a660, hkdataobject_a::hk_data_class_destructor(Ptr)),
        entry!(0x00db_a670, hkdataobject_a::hk_data_class_is_null(Ptr) -> bool),
        entry!(0x00db_a680, hkdataobject_a::hk_data_class_get_name(Ptr) -> u32),
        entry!(0x00db_a690, hkdataobject_a::hk_data_class_get_version(Ptr) -> u32),
        entry!(0x00db_a6a0, hkdataobject_a::hk_data_class_get_parent(Ptr, Ptr) -> Ptr),
        entry!(0x00db_a6c0, hkdataobject_a::hk_data_class_get_world(Ptr) -> u32),
        entry!(0x00db_a6f0, hkdataobject_a::hk_data_class_get_num_declared_members(Ptr) -> i32),
        entry!(0x00db_a720, hkdataobject_a::fn_00dba720(Ptr, u32, u32) -> u32),
        entry!(0x00db_a730, hkdataobject_a::hk_data_class_get_num_members(Ptr) -> i32),
        entry!(0x00db_a740, hkdataobject_a::fn_00dba740(Ptr, u32) -> u32),
        entry!(0x00db_a760, hkdataobject_a::hk_data_object_constructor(Ptr, u32) -> Ptr),
        entry!(0x00db_a780, hkdataobject_a::hk_data_object_constructor_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00db_a7f0, hkdataobject_a::hk_data_object_destructor(Ptr)),
        entry!(0x00db_a810, hkdataobject_a::hk_data_object_get_handle(Ptr, Ptr) -> Ptr),
        entry!(0x00db_a850, hkdataobject_a::hk_data_object_get_class(Ptr, Ptr) -> Ptr),
        entry!(0x00db_a870, hkdataobject_a::hk_data_object_operator(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_a890, hkdataobject_b::hk_data_object_operator_ov2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_a8b0, hkdataobject_b::fn_00dba8b0(Ptr) -> u32),
        entry!(0x00db_a8c0, hkdataobject_b::fn_00dba8c0(Ptr, u32) -> u32),
        entry!(0x00db_a8d0, hkdataobject_b::fn_00dba8d0(Ptr, u32) -> u32),
        entry!(0x00db_a8e0, hkdataobject_b::fn_00dba8e0(Ptr, u32) -> u32),
        entry!(0x00db_a8f0, hkdataobject_b::fn_00dba8f0(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_a910, hkdataobject_b::hk_data_object_has_member(Ptr, u32) -> u32),
        entry!(0x00db_a920, hkdataobject_b::hk_data_object_value_get_type(Ptr) -> u32),
        entry!(0x00db_a980, hkdataobject_b::hk_data_object_is_null(Ptr) -> bool),
        entry!(0x00db_a990, hkdataobject_b::hk_data_object_value_as_int(Ptr) -> u32),
        entry!(0x00db_a9a0, hkdataobject_b::hk_data_object_value_as_vec(Ptr, u32) -> u32),
        entry!(0x00db_a9c0, hkdataobject_b::hk_data_object_value_as_string(Ptr) -> u32),
        entry!(0x00db_a9d0, hkdataobject_b::hk_data_object_value_as_object(Ptr, Ptr) -> Ptr),
        entry!(0x00db_aa00, hkdataobject_b::hk_data_object_value_as_real(Ptr) -> f32),
        entry!(0x00db_aa10, hkdataobject_b::fn_00dbaa10(Ptr, u32)),
        entry!(0x00db_aa30, hkdataobject_b::hk_data_object_value_operator(Ptr, i32)),
        entry!(0x00db_aa50, hkdataobject_b::hk_data_object_value_operator_ov2(Ptr, Ptr)),
        entry!(0x00db_aa90, hkdataobject_c::fn_00dbaa90(Ptr, u32, u32)),
        entry!(0x00db_aab0, hkdataobject_c::hk_data_object_value_operator_ov3(Ptr, f32)),
        entry!(0x00db_ab10, hkdataobject_c::hk_data_object_value_set_vec(Ptr, u32, u32)),
        entry!(0x00db_ab30, hkdataobject_c::hk_data_object_value_operator_ov4(Ptr, u32)),
        entry!(0x00db_ab50, hkdataobject_c::hk_data_array_constructor(Ptr, u32) -> Ptr),
        entry!(0x00db_ab70, hkdataobject_c::hk_data_array_destructor(Ptr)),
        entry!(0x00db_ab90, hkdataobject_c::hk_data_array_operator(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_abb0, hkdataobject_c::hk_data_array_operator_ov2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_abe0, hkdataobject_c::hk_data_array_set_size(Ptr, u32) -> u32),
        entry!(0x00db_ac00, hkdataobject_c::hk_data_array_get_size(Ptr) -> i32),
        entry!(0x00db_ac10, hkdataobject_c::hk_data_array_get_type(Ptr) -> u32),
        entry!(0x00db_ac20, hkdataobject_c::hk_data_array_get_class(Ptr, Ptr) -> Ptr),
        entry!(0x00db_ac40, hkdataobject_c::hk_data_array_value_get_type(Ptr) -> u32),
        entry!(0x00db_ac50, hkdataobject_c::hk_data_array_value_as_vec(Ptr, u32) -> u32),
        entry!(0x00db_ac70, hkdataobject_c::hk_data_array_value_as_string(Ptr) -> u32),
        entry!(0x00db_ac80, hkdataobject_c::hk_data_array_value_as_real(Ptr) -> f32),
        entry!(0x00db_ac90, hkdataobject_c::hk_data_array_value_as_int(Ptr) -> u32),
        entry!(0x00dc_6fe0, hkdataobjectdict_a::array_of_tuples_view_get_size(Ptr) -> i32),
        entry!(0x00dc_9b10, hkdataobjectdict_a::vec_array_implementation_clear(u32)),
        entry!(0x00dc_9bc0, hkdataobjectdict_a::fn_00dc9bc0() -> u32),
        entry!(0x00dc_9bd0, hkdataobjectdict_a::basic_array_implementation_object_set_size(u32, i32)),
        entry!(0x00dc_9cd0, hkdataobjectdict_a::basic_array_implementation_u8_reserve(u32, i32)),
        entry!(0x00dc_9d70, hkdataobjectdict_a::basic_array_implementation_i64_reserve(u32, i32)),
        entry!(0x00dc_9e20, hkdataobjectdict_a::basic_array_implementation_object_reserve(u32, i32)),
        entry!(0x00dc_a080, hkdataobjectdict_a::pointer_array_implementation_as_object(u32, i32) -> u32),
        entry!(0x00dc_a1e0, hkdataobjectdict_a::byte_array_implementation_as_int(u32, i32) -> u32),
        entry!(0x00dc_a1f0, hkdataobjectdict_a::byte_array_implementation_set_int(u32, i32, u8)),
        entry!(0x00dc_a280, hkdataobjectdict_a::int_array_implementation_as_int(u32, i32) -> u32),
        entry!(0x00dc_a2f0, hkdataobjectdict_b::int_array_implementation_set_all(u32, u32, i32)),
        entry!(0x00dc_72f0, hkdataobjectdict_b::hk_data_world_dict_get_type(Ptr, u32) -> u32),
        entry!(0x00dc_7390, hkdataobjectdict_b::hk_data_world_dict_find_all_classes(Ptr, u32)),
        entry!(0x00dc_73e0, hkdataobjectdict_b::fn_00dc73e0(u32) -> u32),
        entry!(0x00dc_9b20, hkdataobjectdict_b::vec_array_implementation_reserve(u32, i32)),
        entry!(0x00dc_9b60, hkdataobjectdict_b::vec_array_implementation_set_size(u32, i32)),
        entry!(0x00dc_b170, hkdataobjectdict_b::struct_array_object_is_valid(u32, i32) -> bool),
        entry!(0x00dc_9240, hkdataobjectdict_b::object_tracker_find_tracked_classes(u32, u32)),
        entry!(0x00dc_9ab0, hkdataobjectdict_b::vec_array_implementation_as_vec(u32, i32) -> u32),
        entry!(0x00dc_a5c0, hkdataobjectdict_b::real_array_implementation_as_real(u32, i32) -> f64),
        entry!(0x00dc_ac10, hkdataobjectdict_b::hk_data_class_dict_get_name(Ptr) -> u32),
        entry!(0x00dc_9530, hkdataobjectdict_c::hk_data_object_dict_is_valid(Ptr<hkdataobjectdict_c::HkDataObjectDict>, i32) -> bool),
        entry!(0x00dc_9540, hkdataobjectdict_c::hk_data_object_dict_get_member_name(Ptr<hkdataobjectdict_c::HkDataObjectDict>, i32) -> u32),
        entry!(0x00dc_a290, hkdataobjectdict_c::int_array_implementation_set_int(u32, i32, i32)),
        entry!(0x00dc_a2b0, hkdataobjectdict_c::int_array_implementation_as_int64(u32, i32) -> u64),
        entry!(0x00dc_a360, hkdataobjectdict_c::int_array_implementation_set_all_ov2(u32, u32, i32)),
        entry!(0x00dc_a5d0, hkdataobjectdict_c::real_array_implementation_set_real(u32, i32, f32)),
        entry!(0x00dc_a750, hkdataobjectdict_c::byte_array_implementation_deleting_destructor(u32, u8) -> u32),
        entry!(0x00dc_a7b0, hkdataobjectdict_c::int_array_implementation_deleting_destructor(u32, u8) -> u32),
        entry!(0x00dc_b0d0, hkdataobjectdict_c::hk_data_object_dict_get_handle(u32, u32) -> u32),
        entry!(0x00dc_b190, hkdataobjectdict_c::struct_array_object_get_member_name(u32, i32) -> u32),
        entry!(0x00dc_bbf0, hkdataobjectdict_c::hk_data_object_dict_as_array(Ptr<hkdataobjectdict_c::HkDataObjectDict>, u32) -> u32),
        entry!(0x00db_aca0, hkdataobject_d::data_array_value_as_object(Ptr, Ptr) -> Ptr),
        entry!(0x00db_acd0, hkdataobject_d::data_array_value_as_array(Ptr, Ptr) -> Ptr),
        entry!(0x00db_ad00, hkdataobject_d::data_array_value_operator(Ptr, Ptr)),
        entry!(0x00db_ad20, hkdataobject_d::data_array_value_operator_ov2(Ptr, f32)),
        entry!(0x00db_ad60, hkdataobject_d::data_array_value_set_vec(Ptr, u32, u32)),
        entry!(0x00db_ada0, hkdataobject_d::data_array_value_operator_ov3(Ptr, u32)),
        entry!(0x00db_adc0, hkdataobject_d::data_array_value_operator_ov4(Ptr, u32)),
        entry!(0x00db_ae10, hkdataobject_d::forward_80(Ptr, u32, u32) -> u32),
        entry!(0x00db_ae80, hkdataobject_d::forward_64(Ptr, u32, u32) -> u32),
        entry!(0x00db_aea0, hkdataobject_d::array_slot_1c_handle(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_aed0, hkdataobject_d::class_get_all_member_info(Ptr, Ptr)),
        entry!(0x00db_af10, hkdataobject_d::class_get_all_declared_member_info(Ptr, Ptr)),
        entry!(0x00db_af50, hkdataobject_d::object_equal(Ptr, Ptr) -> bool),
        entry!(0x00db_af90, hkdataobject_d::object_not_equal(Ptr, Ptr) -> bool),
        entry!(0x00db_afb0, hkdataobject_d::object_value_as_array(Ptr, Ptr) -> Ptr),
        entry!(0x00db_afe0, hkdataobject_d::class_get_cinfo(Ptr, Ptr)),
    ]
}
