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
//! - [`area_bound`]: `LoadedAreaBound`, the six walls around the loaded cells that turn bodies back.
//! - [`casts`] also: the world's ray cast and ray caster and the ragdoll's penetration cast.
//! - [`solver`]: the constraint solver's main loop (`hkSolveConstraints`): the elements' set-up, the
//!   Jacobian rows' impulses of every sub-step and the elements' integration.
//! - [`actions`]: `hkpReorientAction`'s construction, clone and per-step turn, and the MOPP
//!   modifier's deleting destructor.
//! - [`contacts`]: the contact-side classes: the response modifier's surface velocity and disable
//!   marker, the listener that rejects chassis collisions, and the manager that reports contact
//!   points and time-of-impact events to the world's and the entities' callbacks.
//! - [`ragdoll`]: the ragdoll constraint and limits data: their motors and pivots, the in-body and
//!   world-space set-ups, the validity checks, the constructors and the destructor.
//! - [`raycast_jobs`]: the kd-tree ray cast job utilities: splitting a build into jobs,
//!   transposing the bundle's rows, one ray's cast object and the bundle cast.
//! - [`rigid_body`]: `hkpRigidBody` and its construction info: the destructor and constructors, the
//!   shape and motion setters, the cached shape info, the queued operations of a locked world, the
//!   construction info's round trip, the clone and the property copy.
//! - [`viewers`]: the centre-of-mass and inertia debug viewers: their listener sub-objects, the
//!   world walks, the watched-body array, the per-frame callbacks and the process registrations.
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

pub mod actions;
pub mod agents;
pub mod area_bound;
pub mod arrays;
pub mod bodies;
pub mod bounds;
pub mod casts;
pub mod contacts;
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
pub mod hkdataobjectdict_d;
pub mod hkdataobjectdict_e;
pub mod hkdataobjectdict_f;
pub mod hkdataobjectdict_g;
pub mod hkdataobjectdict_h;
pub mod hkdataobjectdict_i;
pub mod hkdataobjectdict_j;
pub mod hkdataobjectdict_k;
pub mod hkdataobjectdict_l;
pub mod hkpworld_a;
pub mod hkpworld_b;
pub mod hkpworld_c;
pub mod hkpworld_d;
pub mod hkpworld_e;
pub mod hkpworld_f;
pub mod hkpworld_g;
pub mod hkpworld_h;
pub mod hkpworld_i;
pub mod hkpworld_j;
pub mod hkpworld_k;
pub mod keyframe;
pub mod maths;
pub mod mopp;
pub mod motion;
pub mod objects;
pub mod ragdoll;
pub mod raycast_jobs;
pub mod rigid_body;
pub mod shapes;
pub mod solver;
pub mod viewers;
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
        entry!(0x00e0_0910, mopp::mopp_modifier_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00da_9880, gsk::convert_feature(Ptr, Ptr, Ptr)),
        entry!(0x00da_9790, gsk::export_cache(Ptr, Ptr)),
        entry!(0x00da_bca0, gsk::closest_point(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00da_fe70, gsk::init_triangle(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d2_2e40, gsk::closest_segments(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00cb_9770, world::force_update(Ptr, u32)),
        entry!(0x00c7_fa90, world::scene_object_of(Ptr) -> u32),
        entry!(0x00c9_08c0, world::reserve(Ptr, Ptr, i32, i32)),
        entry!(0x00c9_0940, world::reserve_more(Ptr, Ptr, i32)),
        entry!(0x0062_71b0, area_bound::update(Ptr<area_bound::LoadedAreaBound>, u32, Ptr<crate::multibound::GridCellArray>)),
        entry!(0x0062_7920, area_bound::scale_by(Ptr, Ptr)),
        entry!(0x0062_7980, area_bound::build_walls(Ptr<area_bound::LoadedAreaBound>, u32, Ptr)),
        entry!(0x0062_81a0, area_bound::copy_box(Ptr, Ptr) -> Ptr),
        entry!(
            0x0062_81d0,
            area_bound::loaded_bounds(Ptr<area_bound::LoadedAreaBound>, u32, Ptr<crate::multibound::GridCellArray>, Ptr) -> bool
        ),
        entry!(0x0062_85e0, area_bound::set_minimum(Ptr, Ptr, Ptr)),
        entry!(0x0062_8640, area_bound::set_maximum(Ptr, Ptr, Ptr)),
        entry!(0x0062_86a0, area_bound::shape_box(Ptr, u32, f32, u32)),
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
        entry!(0x00c9_1c50, hkpworld_h::apply_cinfo(Ptr, Ptr)),
        entry!(0x00c9_2c70, hkpworld_h::remove_phantom(Ptr, u32)),
        entry!(0x00c9_2d70, hkpworld_h::init_mt_step(Ptr, u32, f32) -> u32),
        entry!(0x00c9_7d30, hkpworld_h::add_constraint(Ptr, u32) -> u32),
        entry!(0x00c9_77c0, hkpworld_h::set_collision_filter(Ptr, u32, u8, u32, u32)),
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
        entry!(0x00c9_1000, hkpworld_a::copy_gravity(Ptr, Ptr)),
        entry!(0x00c9_1020, hkpworld_a::current_time(Ptr) -> f32),
        entry!(0x00c9_1030, hkpworld_a::current_psi_time(Ptr) -> f32),
        entry!(0x00c9_10a0, hkpworld_a::nothing_10a0(Ptr, u32)),
        entry!(0x00c9_10b0, hkpworld_a::check_determinism(Ptr)),
        entry!(0x00c9_1110, hkpworld_a::broad_phase_border(Ptr) -> Ptr),
        entry!(0x00c9_11a0, hkpworld_a::nothing_11a0(Ptr)),
        entry!(0x00c9_11f0, hkpworld_a::lock_island_constraint_update(Ptr, u32)),
        entry!(0x00c9_1230, hkpworld_a::unlock_island_constraint_update(Ptr, u32)),
        entry!(0x00c9_1700, hkpworld_a::null_action_listener(Ptr, u32)),
        entry!(0x00c9_1750, hkpworld_a::null_constraint_listener(Ptr, u32)),
        entry!(0x00c9_17a0, hkpworld_a::null_entity_listener(Ptr, u32)),
        entry!(0x00c9_17f0, hkpworld_a::null_phantom_listener(Ptr, u32)),
        entry!(0x00c9_1840, hkpworld_a::null_island_activation_listener(Ptr, u32)),
        entry!(0x00c9_3570, hkpworld_a::memory_watch_dog(Ptr) -> Ptr),
        entry!(0x00c9_0f30, hkpworld_b::multithread_config_new(Ptr) -> Ptr),
        entry!(0x00c9_11d0, hkpworld_b::lock_island_for_constraint_update(Ptr, u32)),
        entry!(0x00c9_1210, hkpworld_b::unlock_island_for_constraint_update(Ptr, u32)),
        entry!(0x00c9_18e0, hkpworld_b::remove_world_post_simulation_listener(Ptr, u32)),
        entry!(0x00c9_1a20, hkpworld_b::remove_contact_listener(Ptr, u32)),
        entry!(0x00c9_1a70, hkpworld_b::remove_world_deletion_listener(Ptr, u32)),
        entry!(0x00c9_37a0, hkpworld_b::push_action_listener(Ptr, u32)),
        entry!(0x00c9_37e0, hkpworld_b::push_constraint_listener(Ptr, u32)),
        entry!(0x00c9_3820, hkpworld_b::push_entity_listener(Ptr, u32)),
        entry!(0x00c9_3860, hkpworld_b::push_phantom_listener(Ptr, u32)),
        entry!(0x00c9_38a0, hkpworld_b::push_island_activation_listener(Ptr, u32)),
        entry!(0x00c9_3920, hkpworld_b::add_world_post_simulation_listener(Ptr, u32)),
        entry!(0x00c9_3a20, hkpworld_b::push_collision_listener(Ptr, u32)),
        entry!(0x00c9_3a60, hkpworld_b::push_world_deletion_listener(Ptr, u32)),
        entry!(0x00c9_82d0, hkpworld_b::bool_out(Ptr, u32, u32, u32) -> u32),
        entry!(0x00c9_1040, hkpworld_c::set_simulation_time(Ptr, f32)),
        entry!(0x00c9_1060, hkpworld_c::simulation_test(Ptr) -> u32),
        entry!(0x00c9_1120, hkpworld_c::flush_pending_operations(Ptr)),
        entry!(0x00c9_1140, hkpworld_c::flush_body_operations(Ptr)),
        entry!(0x00c9_1160, hkpworld_c::enqueue_operation(Ptr, Ptr)),
        entry!(0x00c9_1180, hkpworld_c::lock_world(Ptr)),
        entry!(0x00c9_1190, hkpworld_c::unlock_world(Ptr)),
        entry!(0x00c9_1270, hkpworld_c::update_tree(Ptr, u32, u32)),
        entry!(0x00c9_1b70, hkpworld_c::step_simulation_time(Ptr, f32) -> u32),
        entry!(0x00c9_7f50, hkpworld_c::remove_action(Ptr, u32)),
        entry!(0x00c9_8260, hkpworld_c::null_contact_mgr_factory_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c9_8310, hkpworld_c::ray_caster_deleting_destructor_14(Ptr, u32) -> u32),
        entry!(0x00c9_8320, hkpworld_c::ray_caster_deleting_destructor_8(Ptr, u32) -> u32),
        entry!(0x00c9_8330, hkpworld_c::ray_caster_deleting_destructor_c(Ptr, u32) -> u32),
        entry!(0x00c9_8370, hkpworld_c::filter_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c9_0e60, hkpworld_d::solver_info(Ptr, f32, f32)),
        entry!(0x00c9_0ed0, hkpworld_d::motion_filter_bits(Ptr, u32, u32, i32)),
        entry!(0x00c9_11b0, hkpworld_d::unlock_read_only(Ptr)),
        entry!(0x00c9_1250, hkpworld_d::kd_tree_clear(Ptr)),
        entry!(0x00c9_1ba0, hkpworld_d::simulation_slot_14(Ptr) -> u32),
        entry!(0x00c9_1bd0, hkpworld_d::simulation_slot_18(Ptr) -> u32),
        entry!(0x00c9_2760, hkpworld_d::active_island_bodies(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c9_28c0, hkpworld_d::all_island_actions(Ptr, Ptr)),
        entry!(0x00c9_2a30, hkpworld_d::object_call_or_queue(Ptr, u32, u32) -> u32),
        entry!(0x00c9_2b00, hkpworld_d::island_span_calls(Ptr)),
        entry!(0x00c9_82a0, hkpworld_d::accepts_pair_18(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_82b0, hkpworld_d::accepts_pair_20(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_82c0, hkpworld_d::accepts_pair_14(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_82e0, hkpworld_d::ray_caster_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c9_8350, hkpworld_d::simple_world_ray_caster_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c9_0e40, hkpworld_e::contact_mgr_factory_calc_content_statistics(Ptr, Ptr, u32)),
        entry!(0x00c9_10d0, hkpworld_e::set_broad_phase_border(Ptr, Ptr)),
        entry!(0x00c9_1470, hkpworld_e::queue_simulation_operation(Ptr, u32, u32, u32)),
        entry!(0x00c9_1b10, hkpworld_e::step_delta_time(Ptr, f32) -> u32),
        entry!(0x00c9_1c00, hkpworld_e::finish_mt_step(Ptr, u32, u32) -> u32),
        entry!(0x00c9_2110, hkpworld_e::dispatch_batched_jobs(Ptr, u32, i32, u32, u32, u32, i32)),
        entry!(0x00c9_26a0, hkpworld_e::add_inactive_island_bodies(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c9_27f0, hkpworld_e::add_island_constraints(Ptr, Ptr)),
        entry!(0x00c9_2a80, hkpworld_e::simulation_time_record(Ptr, u32, u32)),
        entry!(0x00c9_2b50, hkpworld_e::mem_usage_for_integration(Ptr, u32)),
        entry!(0x00c9_2bd0, hkpworld_e::add_entity_action(Ptr, u32, u32)),
        entry!(0x00c9_3ae0, hkpworld_e::step_multithreaded(Ptr, u32, u32, f32) -> u32),
        entry!(0x00c9_3b30, hkpworld_e::build_physics_systems(Ptr, u32)),
        entry!(0x00c9_3c30, hkpworld_e::activate_region(Ptr, u32)),
        entry!(0x00c9_7e30, hkpworld_e::create_and_add_constraint_instance(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00c9_3d10, hkpworld_f::finish_loading(Ptr, u32) -> Ptr),
        entry!(0x00c9_13b0, hkpworld_f::reenable_collision_between_entity_pair(Ptr, Ptr, Ptr)),
        entry!(0x00c9_36a0, hkpworld_f::add_phantom(Ptr, u32) -> u32),
        entry!(0x00c9_44a0, hkpworld_f::update_collision_filter_on_phantom(Ptr, u32, u32)),
        entry!(0x00c9_76a0, hkpworld_f::move_action_to_island(u32, u32)),
        entry!(0x00c9_2290, hkpworld_g::fn_00c92290(Ptr, u32, i32, u32, u32, u32, i32)),
        entry!(0x00c9_2430, hkpworld_g::linear_cast(Ptr, u32, u32, u32, u32)),
        entry!(0x00c9_2540, hkpworld_g::fn_00c92540(Ptr, u32, i32, u32, u32, u32, i32)),
        entry!(0x00c9_6df0, hkpworld_g::get_penetrations(Ptr, u32, u32, u32)),
        entry!(0x00c9_7e80, hkpworld_g::remove_constraint(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c9_1620, hkpworld_i::remove_entity(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c9_2040, hkpworld_i::cast_ray_ov2(Ptr, u32, u32)),
        entry!(0x00c9_7370, hkpworld_i::add_action(Ptr, u32) -> u32),
        entry!(0x00c9_7510, hkpworld_i::remove_action_immediately(Ptr, u32)),
        entry!(0x00c9_7f80, hkpworld_i::add_physics_system(Ptr, u32)),
        entry!(0x00c9_14d0, hkpworld_j::add_entity(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c9_54e0, hkpworld_j::add_phantom_batch(Ptr, u32, i32)),
        entry!(0x00c9_3580, hkpworld_j::remove_all(Ptr)),
        entry!(0x00c9_7850, hkpworld_j::get_closest_points(Ptr, u32, u32, u32)),
        entry!(0x00c9_8340, hkpworld_j::deleting_destructor_thunk(Ptr, u32) -> u32),
        entry!(0x00c9_2db0, hkpworld_k::calc_content_statistics(Ptr, u32, u32)),
        entry!(0x00c9_3e50, hkpworld_k::destructor(Ptr)),
        entry!(0x00c9_46e0, hkpworld_k::update_collision_filter_on_entity(Ptr, u32, i32, u32)),
        entry!(0x00c9_51b0, hkpworld_k::remove_entity_batch(Ptr, u32, i32)),
        entry!(0x00c9_6ff0, hkpworld_k::update_collision_filter_on_world(Ptr, i32, u32)),
        entry!(0x00dc_b340, hkdataobjectdict_f::as_vec(u32, u32, u32) -> u32),
        entry!(0x00dc_b3d0, hkdataobjectdict_f::as_int(u32, u32) -> u64),
        entry!(0x00dc_b400, hkdataobjectdict_f::as_real(u32, u32) -> f64),
        entry!(0x00dc_b430, hkdataobjectdict_f::as_half(u32, u32, u32) -> u32),
        entry!(0x00dc_b460, hkdataobjectdict_f::as_object(u32, u32) -> u32),
        entry!(0x00dc_b690, hkdataobjectdict_f::assign_ov2(u32, u32, u32)),
        entry!(0x00dc_b6c0, hkdataobjectdict_f::assign_ov3(u32, u32, u32)),
        entry!(0x00dc_b6f0, hkdataobjectdict_f::assign_ov4(u32, u32, u32)),
        entry!(0x00dc_b760, hkdataobjectdict_f::assign_ov6(u32, u32, u32)),
        entry!(0x00dc_b820, hkdataobjectdict_f::assign_ov10(u32, u32, u32)),
        entry!(0x00dc_89d0, hkdataobjectdict_g::array_of_tuples_get_type(Ptr) -> u32),
        entry!(0x00dc_89e0, hkdataobjectdict_g::array_of_tuples_get_class(Ptr) -> u32),
        entry!(0x00dc_89f0, hkdataobjectdict_g::array_of_tuples_clear(Ptr)),
        entry!(0x00dc_8fc0, hkdataobjectdict_g::multi_map_clear(u32)),
        entry!(0x00dc_9910, hkdataobjectdict_g::data_object_dict_assign_ov5(Ptr, u32, i16)),
        entry!(0x00dc_b650, hkdataobjectdict_g::struct_array_object_assign(u32, u32, u32)),
        entry!(0x00dc_b720, hkdataobjectdict_g::struct_array_object_assign_ov5(u32, u32, f32)),
        entry!(0x00dc_b7c0, hkdataobjectdict_g::struct_array_object_assign_ov8(u32, u32, i8)),
        entry!(0x00dc_b7f0, hkdataobjectdict_g::struct_array_object_assign_ov9(u32, u32, i16)),
        entry!(0x00dc_bcd0, hkdataobjectdict_g::data_object_dict_as_vec(Ptr, u32, u32) -> u32),
        entry!(0x00dc_6fc0, hkdataobjectdict_e::array_of_tuples_view_get_type(Ptr) -> u32),
        entry!(0x00dc_6fd0, hkdataobjectdict_e::array_of_tuples_view_clear(Ptr)),
        entry!(0x00dc_9550, hkdataobjectdict_e::hk_data_object_dict_get_member_value(Ptr, u32, i32) -> u32),
        entry!(0x00dc_96a0, hkdataobjectdict_e::hk_data_object_dict_destruct(Ptr)),
        entry!(0x00dc_98d0, hkdataobjectdict_e::hk_data_object_dict_assign_ov4(Ptr, u32, f32)),
        entry!(0x00dc_9a50, hkdataobjectdict_e::vec_array_implementation_construct(u32, i32) -> u32),
        entry!(0x00dc_a090, hkdataobjectdict_e::pointer_array_implementation_set_object(u32, i32, u32)),
        entry!(0x00dc_a260, hkdataobjectdict_e::int_array_implementation_construct(u32) -> u32),
        entry!(0x00dc_a5a0, hkdataobjectdict_e::real_array_implementation_construct(u32) -> u32),
        entry!(0x00dc_a650, hkdataobjectdict_e::cstring_array_implementation_construct(u32) -> u32),
        entry!(0x00dc_b370, hkdataobjectdict_e::struct_array_object_as_string(u32, u32) -> u32),
        entry!(0x00dc_b3a0, hkdataobjectdict_e::struct_array_object_as_array(u32, u32) -> u32),
        entry!(0x00dc_b490, hkdataobjectdict_e::struct_array_implementation_swizzle_object_member(u32, u32) -> u32),
        entry!(0x00dc_bc20, hkdataobjectdict_e::hk_data_object_dict_as_string(Ptr, u32) -> u32),
        entry!(0x00dc_bca0, hkdataobjectdict_e::hk_data_object_dict_as_object(Ptr, u32) -> u32),
        entry!(0x00dc_8a60, hkdataobjectdict_d::as_array(Ptr, i32) -> u32),
        entry!(0x00dc_9a80, hkdataobjectdict_d::vec_get_type(u32) -> u32),
        entry!(0x00dc_9b00, hkdataobjectdict_d::vec_get_size(u32) -> i32),
        entry!(0x00dc_a1c0, hkdataobjectdict_d::byte_array_construct(u32) -> u32),
        entry!(0x00dc_72e0, hkdataobjectdict_d::set_class_version(Ptr, u32, i32)),
        entry!(0x00dc_73a0, hkdataobjectdict_d::find_objects_by_exact_class(Ptr, u32, u32)),
        entry!(0x00dc_73c0, hkdataobjectdict_d::find_objects_by_base_class(Ptr, u32, u32)),
        entry!(0x00dc_9570, hkdataobjectdict_d::intern(Ptr, u32, u32) -> u32),
        entry!(0x00dc_ad80, hkdataobjectdict_d::get_num_members(Ptr) -> i32),
        entry!(0x00dc_bd10, hkdataobjectdict_d::as_real(Ptr, u32) -> f64),
        entry!(0x00dc_a420, hkdataobjectdict_d::int_array_set_all_ov4(u32, u32, i32)),
        entry!(0x00dc_a480, hkdataobjectdict_d::int_array_set_all_ov5(u32, u32, i32)),
        entry!(0x00dc_a4e0, hkdataobjectdict_d::int_array_set_all_ov6(u32, u32, i32)),
        entry!(0x00dc_a540, hkdataobjectdict_d::int_array_set_all_ov7(u32, u32, i32)),
        entry!(0x00dc_7dc0, hkdataobjectdict_d::cast_object(Ptr, u32, u32)),
        entry!(0x00dc_7070, hkdataobjectdict_h::array_of_tuples_view_as_vec(Ptr, i32) -> u32),
        entry!(0x00dc_70c0, hkdataobjectdict_h::array_of_tuples_view_as_string(Ptr, i32) -> u32),
        entry!(0x00dc_8e30, hkdataobjectdict_h::fn_00dc8e30(u32, u32) -> i32),
        entry!(0x00dc_9640, hkdataobjectdict_h::hk_data_object_dict_access_by_name(Ptr, u32, u32) -> u32),
        entry!(0x00dc_97f0, hkdataobjectdict_h::hk_data_object_dict_assign(Ptr, u32, u32)),
        entry!(0x00dc_a040, hkdataobjectdict_h::pointer_array_implementation_construct(u32, u32) -> u32),
        entry!(0x00dc_a210, hkdataobjectdict_h::byte_array_implementation_set_all(u32, u32, i32)),
        entry!(0x00dc_a5f0, hkdataobjectdict_h::real_array_implementation_set_all(u32, u32, i32)),
        entry!(0x00dc_b1a0, hkdataobjectdict_h::struct_array_object_get_member_value(u32, u32, i32) -> u32),
        entry!(0x00dc_bc50, hkdataobjectdict_h::hk_data_object_dict_as_int(Ptr, u32) -> u64),
        entry!(0x00dc_6ff0, hkdataobjectdict_l::array_of_tuples_view_set_all(Ptr, u32, i32)),
        entry!(0x00dc_7030, hkdataobjectdict_l::array_of_tuples_view_set_all_ov2(Ptr, u32, i32)),
        entry!(0x00dc_8e50, hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(Ptr, u32) -> u32),
        entry!(0x00dc_8fe0, hkdataobjectdict_l::fn_00dc8fe0(u32, u32, u32)),
        entry!(0x00dc_95d0, hkdataobjectdict_l::hk_data_object_dict_has_member(Ptr, u32) -> bool),
        entry!(0x00dc_9830, hkdataobjectdict_l::hk_data_object_dict_assign_ov2(Ptr, u32, u32)),
        entry!(0x00dc_9d10, hkdataobjectdict_l::basic_array_implementation_u8_set_size(u32, i32)),
        entry!(0x00dc_9db0, hkdataobjectdict_l::basic_array_implementation_i64_set_size(u32, i32)),
        entry!(0x00dc_ad10, hkdataobjectdict_l::hk_data_class_dict_get_declared_member_index_by_name(Ptr, u32) -> i32),
        entry!(0x00dc_b320, hkdataobjectdict_l::struct_array_object_intern(u32, u32, u32) -> u32),
        entry!(0x00dc_7090, hkdataobjectdict_i::array_of_tuples_view_set_vec(Ptr, i32, u32)),
        entry!(0x00dc_70e0, hkdataobjectdict_i::array_of_tuples_view_set_string(Ptr, i32, u32)),
        entry!(0x00dc_7110, hkdataobjectdict_i::array_of_tuples_view_as_real(Ptr, i32) -> f64),
        entry!(0x00dc_7160, hkdataobjectdict_i::array_of_tuples_view_as_int(Ptr, i32) -> u32),
        entry!(0x00dc_71b0, hkdataobjectdict_i::array_of_tuples_view_as_int64(Ptr, i32) -> u64),
        entry!(0x00dc_7200, hkdataobjectdict_i::array_of_tuples_view_as_object(Ptr, i32) -> u32),
        entry!(0x00dc_7250, hkdataobjectdict_i::array_of_tuples_view_as_array(Ptr, i32) -> u32),
        entry!(0x00dc_8a00, hkdataobjectdict_i::array_of_tuples_implementation_reserve(Ptr, i32)),
        entry!(0x00dc_8a20, hkdataobjectdict_i::array_of_tuples_implementation_set_size(Ptr, i32)),
        entry!(0x00dc_b850, hkdataobjectdict_i::struct_array_object_assign_ov11(u32, u32, u64)),
        entry!(0x00dc_7130, hkdataobjectdict_j::array_of_tuples_view_set_real(Ptr, i32, f32)),
        entry!(0x00dc_7180, hkdataobjectdict_j::array_of_tuples_view_set_int(Ptr, i32, u32)),
        entry!(0x00dc_71d0, hkdataobjectdict_j::array_of_tuples_view_set_int64(Ptr, i32, u32, u32)),
        entry!(0x00dc_7220, hkdataobjectdict_j::array_of_tuples_view_set_object(Ptr, i32, u32)),
        entry!(0x00dc_7270, hkdataobjectdict_j::array_of_tuples_view_set_array(Ptr, i32, u32)),
        entry!(0x00dc_72a0, hkdataobjectdict_j::hk_data_world_dict_get_contents(Ptr, u32) -> u32),
        entry!(0x00dc_72c0, hkdataobjectdict_j::hk_data_world_dict_find_object(Ptr, u32, u32) -> u32),
        entry!(0x00dc_90a0, hkdataobjectdict_j::hk_data_object_dict_self_destruct(Ptr)),
        entry!(0x00dc_9ad0, hkdataobjectdict_j::vec_array_implementation_set_vec(u32, i32, u32)),
        entry!(0x00dc_a0f0, hkdataobjectdict_j::pointer_array_destruct(u32)),
        entry!(0x00dc_7300, hkdataobjectdict_k::hk_data_world_dict_find_class(Ptr, u32) -> u32),
        entry!(0x00dc_7320, hkdataobjectdict_k::hk_data_world_dict_rename_class(Ptr, u32, u32)),
        entry!(0x00dc_8080, hkdataobjectdict_k::hk_data_world_dict_destruct(Ptr)),
        entry!(0x00dc_8a40, hkdataobjectdict_k::array_of_tuples_implementation_get_size(Ptr) -> i32),
        entry!(0x00dc_9fd0, hkdataobjectdict_k::vec_array_implementation_deleting_destructor(u32, u8) -> u32),
        entry!(0x00dc_b0e0, hkdataobjectdict_k::struct_array_implementation_as_object(u32, i32) -> u32),
        entry!(0x00dc_b210, hkdataobjectdict_k::struct_array_implementation_clear(u32)),
        entry!(0x00dc_b250, hkdataobjectdict_k::struct_array_implementation_reserve(u32, i32)),
        entry!(0x00dc_b2b0, hkdataobjectdict_k::struct_array_implementation_find(u32, u32) -> i32),
        entry!(0x00dc_b790, hkdataobjectdict_k::struct_array_object_assign_ov7(u32, u32, u32, u32)),
        entry!(0x00e3_60f0, contacts::reject_chassis_listener_destruct(Ptr)),
        entry!(0x00cd_fcd0, contacts::response_modifier_set_surface_velocity(Ptr, u32, Ptr, Ptr)),
        entry!(0x00cd_ff60, contacts::response_modifier_disable_constraint(Ptr, Ptr)),
        entry!(0x00ce_0020, contacts::response_modifier_enable_constraint(Ptr, Ptr)),
        entry!(0x00cf_c5a0, contacts::report_contact_mgr_construct(Ptr, u32, Ptr, Ptr) -> Ptr),
        entry!(
            0x00cf_c5f0,
            contacts::report_contact_mgr_add_contact_point_impl(Ptr, u32, u32, u32, Ptr, u32, Ptr) -> u32
        ),
        entry!(
            0x00cf_c760,
            contacts::report_contact_mgr_add_toi_impl(Ptr, u32, u32, u32, Ptr, f32, u32, u32, Ptr, Ptr) -> u32
        ),
        entry!(0x00cf_c860, contacts::report_contact_mgr_remove_toi_impl(Ptr, u32, u32)),
        entry!(0x00cf_c8e0, contacts::report_contact_mgr_remove_contact_point_impl(Ptr, u16, u32)),
        entry!(0x00cf_c960, contacts::report_contact_mgr_confirm_toi(Ptr, Ptr, u32, u32)),
        entry!(0x00cf_ca20, contacts::report_contact_mgr_factory_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00cf_ca40,
            contacts::report_contact_mgr_factory_create_contact_mgr(Ptr, Ptr, Ptr, u32) -> Ptr
        ),
        entry!(0x00cf_ca90, contacts::report_contact_mgr_process_contact_impl(Ptr, Ptr, Ptr, u32, Ptr)),
        entry!(0x00cd_e960, ragdoll::ragdoll_set_max_linear_impulse(Ptr, f32)),
        entry!(0x00cd_e970, ragdoll::ragdoll_get_max_linear_impulse(Ptr) -> f32),
        entry!(0x00cd_e980, ragdoll::ragdoll_set_body_to_notify(Ptr, u32)),
        entry!(0x00cd_e9a0, ragdoll::ragdoll_get_notified_body_index(Ptr) -> u32),
        entry!(0x00cd_e9b0, ragdoll::ragdoll_get_constraint_info(Ptr, u32)),
        entry!(0x00cd_e9d0, ragdoll::ragdoll_get_runtime_info(Ptr, u32, Ptr)),
        entry!(0x00cd_e9f0, ragdoll::ragdoll_set_max_friction_torque(Ptr, f32)),
        entry!(0x00cd_ea00, ragdoll::ragdoll_set_flag_byte(Ptr, u8)),
        entry!(0x00cd_ea20, ragdoll::ragdoll_get_twist_motor(Ptr) -> Ptr),
        entry!(0x00cd_ea30, ragdoll::ragdoll_set_motor(Ptr, u32, Ptr)),
        entry!(0x00cd_ea70, ragdoll::ragdoll_set_twist_motor(Ptr, Ptr)),
        entry!(0x00cd_ea80, ragdoll::ragdoll_get_cone_motor(Ptr) -> Ptr),
        entry!(0x00cd_ea90, ragdoll::ragdoll_set_cone_motor(Ptr, Ptr)),
        entry!(0x00cd_eaa0, ragdoll::ragdoll_get_plane_motor(Ptr) -> Ptr),
        entry!(0x00cd_eab0, ragdoll::ragdoll_set_plane_motor(Ptr, Ptr)),
        entry!(0x00cd_ead0, ragdoll::ragdoll_get_type(Ptr) -> u32),
        entry!(0x00cd_eae0, ragdoll::ragdoll_set_in_world_space(Ptr, u32, u32, u32, u32, u32)),
        entry!(
            0x00cd_ed30,
            ragdoll::ragdoll_set_in_body_space(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00cd_ef90, ragdoll::ragdoll_twist_limit(Ptr, f32, f32)),
        entry!(0x00cd_f090, ragdoll::ragdoll_is_valid(Ptr, u32) -> u32),
        entry!(0x00cd_f190, ragdoll::ragdoll_rotation_a(Ptr, u32)),
        entry!(0x00cd_f1c0, ragdoll::ragdoll_rotation_b(Ptr, u32)),
        entry!(0x00cd_f1f0, ragdoll::ragdoll_destructor_body(Ptr)),
        entry!(0x00cd_f230, ragdoll::ragdoll_set_target(Ptr, u32)),
        entry!(0x00cd_f290, ragdoll::ragdoll_set_motors_active(Ptr, u32, u8)),
        entry!(0x00cd_f2f0, ragdoll::ragdoll_constructor(Ptr) -> Ptr),
        entry!(0x00cd_f460, ragdoll::ragdoll_atoms_construct(Ptr) -> Ptr),
        entry!(0x00cd_f530, ragdoll::ragdoll_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d4_f130, ragdoll::ragdoll_limits_get_constraint_info(Ptr, Ptr)),
        entry!(0x00d4_f150, ragdoll::ragdoll_limits_get_runtime_info(Ptr, u32, Ptr)),
        entry!(0x00d4_f170, ragdoll::ragdoll_limits_is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00d4_f270, ragdoll::ragdoll_limits_set_cone_flag(Ptr, u8)),
        entry!(0x00d4_f290, ragdoll::ragdoll_limits_get_type(Ptr) -> u32),
        entry!(0x00d4_f2a0, ragdoll::ragdoll_limits_construct(Ptr) -> Ptr),
        entry!(0x00e4_44f0, actions::reorient_action_construct(Ptr, u32, Ptr, Ptr, f32, f32) -> Ptr),
        entry!(0x00e4_4540, actions::reorient_action_clone(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e4_45b0, actions::reorient_action_apply_action(Ptr, Ptr)),
        entry!(
            0x00e2_aa70,
            raycast_jobs::initialize_build_setup_jobs(u32, i32, u32, u32, i32, Ptr)
        ),
        entry!(0x00e2_ab00, raycast_jobs::transpose_rows(Ptr, Ptr, Ptr)),
        entry!(0x00e2_abf0, raycast_jobs::cast_one_ray(u32, Ptr, u32, Ptr)),
        entry!(0x00e2_acf0, raycast_jobs::cast_ray_bundle(u32, Ptr, u32, Ptr)),
        entry!(0x00ca_80a0, rigid_body::rigid_body_destructor_body(Ptr)),
        entry!(0x00ca_80b0, rigid_body::rigid_body_get_motion_state(Ptr) -> Ptr),
        entry!(0x00ca_80c0, rigid_body::rigid_body_has_deactivation(Ptr) -> bool),
        entry!(0x00ca_80d0, rigid_body::rigid_body_set_extent(Ptr, Ptr)),
        entry!(0x00ca_8150, rigid_body::rigid_body_update_cached_shape_info(Ptr, Ptr, Ptr)),
        entry!(0x00ca_8240, rigid_body::create_dynamic_rigid_motion(u32, Ptr, Ptr, f32, Ptr, u32, f32, f32, Ptr)),
        entry!(0x00ca_8420, rigid_body::rigid_body_set_motion_type(Ptr, u32, u32, u32)),
        entry!(0x00ca_84b0, rigid_body::rigid_body_set_shape(Ptr, Ptr) -> bool),
        entry!(0x00ca_85f0, rigid_body::rigid_body_set_center_of_mass_local(Ptr, Ptr)),
        entry!(0x00ca_8630, rigid_body::rigid_body_apply_deactivation(Ptr, u8)),
        entry!(0x00ca_8700, rigid_body::rigid_body_warped(Ptr)),
        entry!(0x00ca_8800, rigid_body::rigid_body_set_position(Ptr, Ptr)),
        entry!(0x00ca_8830, rigid_body::rigid_body_set_rotation(Ptr, Ptr)),
        entry!(0x00ca_8890, rigid_body::rigid_body_set_transform(Ptr, Ptr)),
        entry!(0x00ca_88c0, rigid_body::rigid_body_set_motion_float_c(Ptr, f32)),
        entry!(0x00ca_88e0, rigid_body::rigid_body_set_motion_float_10(Ptr, f32)),
        entry!(0x00ca_8920, rigid_body::rigid_body_motion_slot_1c(Ptr, Ptr)),
        entry!(0x00ca_8960, rigid_body::rigid_body_move(Ptr, Ptr, Ptr)),
        entry!(0x00ca_8a80, rigid_body::rigid_body_queue_vector_1b(Ptr, Ptr)),
        entry!(0x00ca_8af0, rigid_body::rigid_body_queue_pair_1c(Ptr, Ptr, Ptr)),
        entry!(0x00ca_8b80, rigid_body::rigid_body_queue_vector_1d(Ptr, Ptr)),
        entry!(0x00ca_8bf0, rigid_body::rigid_body_shape_key_fits(Ptr, Ptr) -> Ptr),
        entry!(0x00ca_8c90, rigid_body::rigid_body_ctor(Ptr, Ptr) -> Ptr),
        entry!(0x00ca_8f50, rigid_body::rigid_body_get_cinfo(Ptr, Ptr)),
        entry!(0x00ca_90c0, rigid_body::rigid_body_clone(Ptr) -> Ptr),
        entry!(0x00ca_9210, rigid_body::rigid_body_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00ca_9240, rigid_body::character_motion_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ca_9270, rigid_body::sphere_motion_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ca_92a0, rigid_body::rigid_body_copy_properties(Ptr, Ptr)),
        entry!(0x00cf_5ea0, rigid_body::rigid_body_cinfo_construct(Ptr) -> Ptr),
        entry!(0x00d6_9b20, viewers::world_removal(Ptr, Ptr)),
        entry!(0x00d6_9c10, viewers::world_addition(Ptr, Ptr)),
        entry!(0x00d6_9d00, viewers::post_simulation_callback(Ptr, u32)),
        entry!(0x00d6_9f60, viewers::add_to_every_world(Ptr)),
        entry!(0x00d6_9fa0, viewers::removal_thunk(Ptr, Ptr)),
        entry!(0x00d6_9fb0, viewers::addition_thunk(Ptr, Ptr)),
        entry!(0x00d6_9fc0, viewers::array_remove_first(Ptr, u32)),
        entry!(0x00d6_a000, viewers::array_append(Ptr, u32)),
        entry!(0x00d6_a040, viewers::viewer_construct(Ptr, u32) -> Ptr),
        entry!(0x00d6_a0a0, viewers::viewer_destruct(Ptr)),
        entry!(0x00d6_a140, viewers::centre_of_mass_creator(u32) -> u32),
        entry!(0x00d6_a180, viewers::centre_of_mass_register_viewer()),
        entry!(0x00d6_7340, viewers::inertia_post_simulation_callback(Ptr, u32)),
        entry!(0x00d6_7880, viewers::inertia_creator(u32) -> u32),
        entry!(0x00d6_78c0, viewers::inertia_register_viewer()),

    ]
}
