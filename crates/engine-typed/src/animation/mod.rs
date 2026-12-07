//! The animation family (the update half's fifth group): a skeleton's bones moved from their
//! animation each frame. `BSBipNode::UpdateAllButBip` walks a bip node's controllers; a
//! `NiMultiTargetTransformController` updates each bone it drives
//! (`BSTransCon::UpdateAllButTarget`) from its interpolator's transform:
//! `NiBlendTransformInterpolator::Update`, which takes one interpolator's value or blends several
//! by their normalized weights (`BlendValues`, `ComputeNormalizedWeights`), each a
//! `NiTransformInterpolator` whose `Update` interpolates the bone's translation, rotation and scale
//! from its keys (the animation keys family, in place). The transform's translation, rotation (from
//! its quaternion, `NiQuaternion::ToRotation`) and scale go into the bone. The player's update
//! reaches it through `Actor::UpdateAnimationMovement` (twice a frame), the actors' through their
//! animation updates (on the AI threads, and on main for the player and when the game runs them
//! there); the bones' world update after the frame is shown is `0096c970`'s.
//!
//! - [`bip`]: the bip node's walk, the transform controller's targets and the small tests and
//!   setters they make;
//! - [`blend`]: the blend transform interpolator's update, its single-value store, the blend of
//!   several and `NiQuaternion::Normalize`;
//! - [`weights`]: `NiBlendInterpolator::ComputeNormalizedWeights` and its case of two;
//! - [`interp`]: `NiTransformInterpolator::Update` with its data's key getters, and
//!   `NiFloatInterpolator::Update`;
//! - [`queued`]: the queued scene graph updates;
//! - [`controllers`]: the time controller's `DontDoUpdate` and `ComputeScaledTime`, the transform
//!   and multi-target transform controllers' and the controller manager's `Update`s;
//! - [`blend_float`]: the float blend interpolator's update, single store and blend of several,
//!   and the blend's highest weighted index;
//! - [`sequence`]: the controller sequence's scaled time and its weights' and times' hand-out;
//! - [`bhk_blend`]: the physics blend controller's update, and the ragdoll's relative rotation;
//! - [`bspline`]: the compact B-spline interpolator's update, its curves' values (compact and
//!   float), the degree-3 basis (`00a62660`, the exe's shared `this + 8` getter, which extra data,
//!   the shader library and cloning call too) and the compacted values' expansion;
//! - [`colors`]: the material color and alpha controllers, the point interpolator and the point
//!   blend (update, single store, blend of several);
//! - [`bools`]: the visibility controller, the bool and bool timeline interpolators and the bool
//!   blend;
//! - [`path`]: the path interpolator: its transform update, the segment searches (by key time, and at
//!   constant speed by arc length), the point, the speed, the segment length and the total length.
//! - [`bone`]: the bone's local translation and scale setters, a rotation matrix's column set and
//!   the absolute value the scale setter takes;
//! - [`transform`]: `NiQuatTransform`: the constructor, the translation's test, the rotation's
//!   address, the scale, the all-unset test, the inverse, `HierInvert`, `HierApply` and the product;
//! - [`accum`]: the accumulation root's blend (`NiBlendAccumTransformInterpolator`): its update,
//!   single store and its step, each item's step and the blend of several.
//! - [`sequence_update`]: the controller sequence's `Update` and `SetPhase`, the notes' listener and
//!   the owner's active set.
//! - [`anim_group`]: `TESAnimGroup`: its id's parts and the type table's tests the actors ask for
//!   every slot each frame, its times, notes, blend frames and speed, its constructor and
//!   destructors, the bone priorities a sequence gives and the file name's prefixes.
//!
//! The scene's controller walks (`004eff50`, `00a5d7c0`) call this family's controllers' updates
//! directly when a slot holds one ([`controllers`]), and the controllers and blends call a compact
//! B-spline, point, float or bool interpolator's update directly when its slot holds it.
//!
//! What stays by address: `BSTransCon::UpdateAllButTarget`, `NiBlendTransformInterpolator::Update`,
//! `NiBlendInterpolator::ComputeNormalizedWeights` and `NiTransformInterpolator::Update` where they
//! are called (typed here, but kNVSE hooks them, so a built-in may replace them:
//! `overridable.tsv`), an interpolator's own `Update` (slot +0x8c) but the compact B-spline, path
//! and accumulation blend ones' (answered directly), the tread controller's update; the
//! accumulation blend's blend of several (`00a39960`) and `ComputeNormalizedWeights` from the
//! accumulation's `Update` (both kNVSE's);
//! `NiControllerSequence::Update` (kNVSE's) from the manager; the physics blend controller's still
//! translated steps (its gains for a time, clearing its keys and force controller, restoring its
//! gains); `ComputeNormalizedWeights` from the point and bool blends (kNVSE's); an interpolator's
//! slot +0xd4 test. A `ComputeScaledTime` slot is done in place only when it holds the time
//! controller's own body.
//!
//! Stage 1: the objects stay in guest memory; each function stays registered at its exe address.
//! **On by default** since 2026-11-11 (`NV_TYPED=animation:off` turns it off): on its differential
//! tests, planted mutants and review, with no comparison run for native code (AGENT-RULES.md).
//! **Floats.** The actors' animation runs on the AI threads as well as main, so the row is
//! [`Threads::Both`] and the float maths is native at the running thread's precision: plain `f32`
//! on main (24 bits), `f64` locals rounded at each float store on the AI threads (53 bits)
//! (`crate::native::Real`); compares and copies plain (no x87 helper; the NaN quieting an x87 load
//! does is gone, which only a signalling NaN's payload could show, except where a float is copied
//! through the x87 into memory: the controllers, the float blend, the sequence and the physics
//! blend store such floats quiet, as the exe does). The interpolators, the blend
//! and the weights are the exe's arithmetic on both threads; the bip node's tests compare floats
//! within an ulp (`Diff::float_ulps`).

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod accum;
pub mod accum_blend;
pub mod alpha_controller;
pub mod anim_group;
pub mod animation_key;
pub mod bhk_blend;
pub mod bip;
pub mod blend;
pub mod blend_float;
pub mod blend_interp;
pub mod bone;
pub mod bone_lod;
pub mod bool_blend;
pub mod bool_interp;
pub mod bools;
pub mod bspline;
pub mod bspline_basis;
pub mod color_blend;
pub mod colors;
pub mod controllers;
pub mod float_blend;
pub mod forwarding;
pub mod frustum_fov;
pub mod grab_ik_note;
pub mod interp;
pub mod look_ik_note;
pub mod multi_target;
pub mod notes;
pub mod path;
pub mod point3_blend;
pub mod quat_blend;
pub mod queued;
pub mod rot_accum;
pub mod rtti;
pub mod sequence;
pub mod sequence_update;
pub mod transform;
pub mod tread;
pub mod tread_transf;
pub mod weights;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(24);

/// `NV_TYPED=animation:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static ANIMATION: Family = Family {
    name: "animation",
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
        entry!(0x0049_3930, queued::update_queued_scenegraph(Ptr) -> bool),
        entry!(0x0049_3bd0, queued::update_scene_graph_no_controller(Ptr)),
        entry!(0x004f_0040, bip::update_all_but_bip(Ptr, f32)),
        entry!(0x004f_0380, bip::update_all_but_target(Ptr, f32, u8)),
        entry!(0x004f_05a0, bip::controller_active(Ptr) -> u32),
        entry!(0x004f_0360, bip::flags_share(Ptr, u32) -> u32),
        entry!(0x004f_0140, bip::flag_2(Ptr) -> bool),
        entry!(0x004f_02e0, bip::rotation_valid(Ptr) -> bool),
        entry!(0x004f_0320, bip::scale_valid(Ptr) -> bool),
        entry!(0x004f_0160, bip::set_rotation(Ptr, Ptr)),
        entry!(0x004f_0180, bip::to_rotation(Ptr, Ptr)),
        entry!(0x00a4_3350, tread_transf::get_key_content(Ptr, u16) -> u32),
        entry!(0x00a4_3370, tread_transf::create() -> Ptr),
        entry!(0x00a4_33b0, tread_transf::construct_link(Ptr) -> Ptr),
        entry!(0x00a4_3450, tread_transf::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a4_34b0, tread_transf::update(Ptr, f32, u32, u32) -> bool),
        entry!(0x00a4_3560, tread_transf::get_key_count(Ptr, u16) -> u32),
        entry!(0x00a4_3580, tread_transf::get_key_type(Ptr, u16) -> u32),
        entry!(0x00a4_35a0, tread_transf::get_key_array(Ptr, u16) -> u32),
        entry!(0x00a4_35c0, tread_transf::get_key_stride(Ptr, u16) -> u8),
        entry!(0x00a4_35e0, tread_transf::get_channel_posed(Ptr, u32) -> bool),
        entry!(0x00a4_3600, tread_transf::save_binary(Ptr, Ptr)),
        entry!(0x00a4_3690, tread_transf::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a4_3840, tread_transf::destruct(Ptr)),
        entry!(0x00a4_38d0, tread_transf::load_binary(Ptr, Ptr)),
        entry!(0x00a4_39e0, tread_transf::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_3a50, tread_transf::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_1110, blend::update_transform(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a5_5450, quat_blend::interpolator_is_correct_type(Ptr, u32) -> bool),
        entry!(0x00a5_5470, quat_blend::create() -> Ptr),
        entry!(0x00a5_54c0, quat_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a5_54e0, quat_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a5_5510, quat_blend::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a5_5590, quat_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_55c0, quat_blend::store_single_value(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_56b0, quat_blend::blend_values(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_5920, quat_blend::update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_5980, quat_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a4_0b30, blend::store_single_value(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_0c10, blend::blend_values(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a3_8560, blend::normalize(Ptr)),
        entry!(0x00a3_91c0, accum_blend::quat_transform_equal(Ptr, Ptr) -> bool),
        entry!(0x00a3_9230, accum_blend::default_constructor(Ptr) -> Ptr),
        entry!(0x00a3_9290, accum_blend::destructor(Ptr)),
        entry!(0x00a3_92b0, accum_blend::add_interp_info(Ptr, Ptr, f32, u32, f32) -> u8),
        entry!(0x00a3_93c0, accum_blend::remove_interp_info(Ptr, u32)),
        entry!(0x00a3_94b0, accum_blend::get_value(Ptr, Ptr) -> bool),
        entry!(0x00a3_9700, accum_blend::create() -> Ptr),
        entry!(0x00a3_9720, accum_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a3_9780, accum_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a3_9ec0, accum_blend::reallocate_arrays(Ptr) -> bool),
        entry!(0x00a3_a450, accum_blend::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a3_a4f0, accum_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a3_a660, accum_blend::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a3_a6b0, accum_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_2b00, bspline_basis::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a5_2b60, bspline_basis::create() -> Ptr),
        entry!(0x00a5_2bb0, bspline_basis::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_2be0, bspline_basis::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_2c10, bspline_basis::load_binary(Ptr, Ptr)),
        entry!(0x00a5_2c50, bspline_basis::save_binary(Ptr, Ptr)),
        entry!(0x00a5_2c90, bspline_basis::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_5a60, point3_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a5_5a80, point3_blend::create() -> Ptr),
        entry!(0x00a5_5ad0, point3_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a5_5b00, point3_blend::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_5b20, point3_blend::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_5e60, point3_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a5_5ec0, point3_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_5ef0, point3_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_3d00, bone_lod::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a5_3d70, bone_lod::link_object(Ptr, Ptr)),
        entry!(0x00a5_3ea0, bone_lod::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_41f0, bone_lod::set_bone_lod(Ptr, i32) -> bool),
        entry!(0x00a5_4340, bone_lod::post_link_object(Ptr, Ptr)),
        entry!(0x00a5_4440, bone_lod::process_clone(Ptr, Ptr)),
        entry!(0x00a5_49d0, bone_lod::save_binary(Ptr, Ptr)),
        entry!(0x00a5_4c40, bone_lod::load_binary(Ptr, Ptr)),
        entry!(0x00a5_50b0, bone_lod::construct(Ptr) -> Ptr),
        entry!(0x00a5_5130, bone_lod::target_is_required_type(Ptr) -> bool),
        entry!(0x00a5_5160, bone_lod::update(Ptr, f32)),
        entry!(0x00a5_5190, bone_lod::free_sets(Ptr)),
        entry!(0x00a5_52c0, bone_lod::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a5_5300, bone_lod::create() -> Ptr),
        entry!(0x00a5_5320, bone_lod::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_53f0, bone_lod::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_0520, float_blend::construct(Ptr, u32, f32, u32) -> Ptr),
        entry!(0x00a4_0560, float_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a4_0580, float_blend::create() -> Ptr),
        entry!(0x00a4_05b0, float_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_05f0, float_blend::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_0870, float_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a4_08b0, float_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a4_08f0, float_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a3_7260, weights::compute_normalized_weights(Ptr)),
        entry!(0x00a3_6bd0, weights::compute_for_two(Ptr)),
        entry!(0x00a3_6970, blend_interp::add_interp_info(Ptr, Ptr, f32, i8, f32) -> u8),
        entry!(0x00a3_6a90, blend_interp::remove_interp_info(Ptr, u8)),
        entry!(0x00a3_6dc0, blend_interp::collapse(Ptr)),
        entry!(0x00a3_6e10, blend_interp::guarantee_time_range(Ptr, f32, f32)),
        entry!(0x00a3_6e80, blend_interp::process_clone(Ptr, Ptr)),
        entry!(0x00a3_6f10, blend_interp::interp_array_item_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a3_6f80, blend_interp::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a3_6fd0, blend_interp::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a3_70a0, blend_interp::interp_array_item_construct(Ptr) -> Ptr),
        entry!(0x00a3_70b0, blend_interp::construct(Ptr, u8, f32, u8) -> Ptr),
        entry!(0x00a3_7170, blend_interp::destruct(Ptr)),
        entry!(0x00a3_71f0, blend_interp::interp_array_item_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00a3_7510, blend_interp::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a3_7670, blend_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a3_7690, blend_interp::reallocate_arrays(Ptr) -> bool),
        entry!(0x00a3_77b0, blend_interp::interp_array_item_load_binary(Ptr, Ptr)),
        entry!(0x00a3_78d0, blend_interp::interp_array_item_save_binary(Ptr, Ptr)),
        entry!(0x00a3_7980, blend_interp::load_binary(Ptr, Ptr)),
        entry!(0x00a3_7ec0, blend_interp::save_binary(Ptr, Ptr)),
        entry!(0x00a3_8080, blend_interp::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a3_c3c0, bool_interp::get_key_type(Ptr, u32) -> u32),
        entry!(0x00a3_c3d0, bool_interp::get_key_stride(Ptr, u32) -> u8),
        entry!(0x00a3_c5b0, bool_interp::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a5_3070, bool_interp::get_key_content(Ptr, u32) -> u32),
        entry!(0x00a5_3080, bool_interp::get_key_count(Ptr, u32) -> u32),
        entry!(0x00a5_3090, bool_interp::get_key_array(Ptr, u32) -> u32),
        entry!(0x00a5_30c0, bool_interp::collapse(Ptr)),
        entry!(0x00a5_31a0, bool_interp::set_pose_value(Ptr, u8)),
        entry!(0x00a5_31f0, bool_interp::guarantee_time_range(Ptr, f32, f32)),
        entry!(0x00a5_3220, bool_interp::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_3280, bool_interp::construct_with_data(Ptr, u32) -> Ptr),
        entry!(0x00a5_32d0, bool_interp::construct_with_value(Ptr, u8) -> Ptr),
        entry!(0x00a5_3300, bool_interp::get_sequence_interpolator(Ptr, f32, f32) -> Ptr),
        entry!(0x00a5_3480, bool_interp::copy_members(Ptr, Ptr, u32)),
        entry!(0x00a5_3500, bool_interp::create() -> Ptr),
        entry!(0x00a5_3540, bool_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_3590, bool_interp::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a5_3600, bool_interp::load_binary(Ptr, Ptr)),
        entry!(0x00a5_3680, bool_interp::save_binary(Ptr, Ptr)),
        entry!(0x00a5_36d0, bool_interp::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a3_fdb0, interp::transform_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a3_f990, interp::translate_keys(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x0058_cb00, interp::rotate_keys(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00a3_f9e0, interp::scale_keys(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00a3_c6d0, interp::float_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a3_6250, controllers::dont_do_update(Ptr, f32) -> bool),
        entry!(0x00a6_cd60, controllers::compute_scaled_time(Ptr, f32) -> f32),
        entry!(0x00a3_6680, controllers::transform_controller_update(Ptr, Ptr)),
        entry!(0x00a2_fbe0, controllers::multi_target_update(Ptr, Ptr)),
        entry!(0x00a2_e220, controllers::manager_update(Ptr, Ptr)),
        entry!(0x00a2_ec40, controllers::manager_rtti() -> Ptr),
        entry!(0x00a2_fbd0, controllers::multi_target_rtti() -> Ptr),
        entry!(0x00a4_0810, blend_float::update(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_0640, blend_float::store_single_value(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_06c0, blend_float::blend_values(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_05e0, blend_float::rtti() -> Ptr),
        entry!(0x00a3_68f0, blend_float::highest_weighted_index(Ptr) -> u8),
        entry!(0x00a3_0970, sequence::compute_scaled_time(Ptr, f32, bool) -> f32),
        entry!(0x00a3_2290, sequence::set_interps_weight_and_time(Ptr, f32, f32, f32)),
        entry!(0x00c9_b090, bhk_blend::update(Ptr, Ptr)),
        entry!(0x00c7_4ac0, bhk_blend::relative_rotation(Ptr, Ptr, Ptr)),
        entry!(0x00a6_2660, bspline::degree3_basis(Ptr) -> Ptr),
        entry!(0x00a5_1e80, bspline::basis_compute(Ptr, f32, Ptr, Ptr)),
        entry!(0x00a8_9650, bspline::expand_compact(Ptr, u32, f32, f32, Ptr, u32)),
        entry!(0x00a5_26b0, bspline::compacted_value_degree3(Ptr, f32, Ptr, u32, Ptr, u32, f32, f32)),
        entry!(0x00a5_2550, bspline::value_degree3(Ptr, f32, Ptr, u32, Ptr, u32)),
        entry!(0x00a5_0f60, bspline::comp_transform_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a4_b580, colors::material_color_update(Ptr, Ptr)),
        entry!(0x00a5_6a00, colors::alpha_update(Ptr, Ptr)),
        entry!(0x00a4_9870, colors::point3_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_5b90, colors::blend_point3_store_single(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_5c30, colors::blend_point3_blend_values(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_5e00, colors::blend_point3_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_33c0, bools::bool_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_30a0, bools::bool_channel_posed(Ptr, u32) -> bool),
        entry!(0x00a5_2d20, bools::timeline_keys(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00a5_2d80, bools::timeline_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_6620, bools::blend_bool_rtti() -> Ptr),
        entry!(0x00a5_66a0, bools::blend_bool_store_single(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_6710, bools::blend_bool_blend_values(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a5_6880, bools::blend_bool_update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x00a4_4e10, bools::vis_update(Ptr, Ptr)),
        entry!(0x00a3_e5f0, path::speed(Ptr, u32, u32, f32) -> f32),
        entry!(0x00a3_e680, path::length(Ptr, u32, u32, f32) -> f32),
        entry!(0x00a3_ddf0, path::point(Ptr, Ptr, u32, u32, f32) -> Ptr),
        entry!(0x00a3_e9a0, path::total_length(Ptr) -> f32),
        entry!(0x00a3_ea60, path::constant_speed_segment(Ptr, f32, Ptr, Ptr, Ptr)),
        entry!(0x00a3_ec30, path::segment(Ptr, f32, Ptr, Ptr, Ptr)),
        entry!(0x00a3_f120, path::update(Ptr, f32, u32, Ptr) -> bool),
        entry!(0x004b_4660, bone::set_column(Ptr, u32, f32, f32, f32)),
        entry!(0x0044_0460, bone::set_translate(Ptr, Ptr)),
        entry!(0x0040_8820, bone::abs_of(f32) -> f32),
        entry!(0x0044_0490, bone::set_scale(Ptr, f32)),
        entry!(0x0049_4260, transform::construct(Ptr) -> Ptr),
        entry!(0x0049_42c0, transform::translate_valid(Ptr) -> bool),
        entry!(0x0048_d150, transform::rotate_of(Ptr) -> Ptr),
        entry!(0x0049_5460, transform::scale_of(Ptr) -> f32),
        entry!(0x00a3_9180, transform::all_unset(Ptr) -> bool),
        entry!(0x00a3_85d0, transform::inverse(Ptr, Ptr)),
        entry!(0x00a3_86a0, transform::hier_invert(Ptr, Ptr)),
        entry!(0x00a3_8830, transform::hier_apply(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a3_8a00, transform::product(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a3_9530, accum::single_step(Ptr, f32, Ptr)),
        entry!(0x00a3_97b0, accum::store_single_value(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a3_9f60, accum::item_step(Ptr, u32, f32, Ptr)),
        entry!(0x00a3_9960, accum::blend(Ptr, u32, u32, Ptr) -> bool),
        entry!(0x00a3_a580, accum::update(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x0049_3880, queued::flag_set(Ptr, u8, u8)),
        entry!(0x0049_39b0, queued::pending_set(Ptr, u8)),
        entry!(0x0063_3c90, queued::pointer_init(Ptr, Ptr) -> Ptr),
        entry!(0x0049_5d00, controllers::sequence_count(Ptr) -> u32),
        entry!(0x00a3_6580, controllers::transform_controller_rtti() -> Ptr),
        entry!(0x00a3_28b0, sequence_update::set_phase(Ptr, f32, u8)),
        entry!(0x00a4_1410, sequence_update::notify(Ptr, Ptr)),
        entry!(0x00e7_ec00, sequence_update::add_unique(Ptr, Ptr)),
        entry!(0x00a3_4ba0, sequence_update::controller_sequence_update(Ptr, f32, u8)),
        entry!(0x00a4_2fe0, rtti::bs_blend_tread_transf_interpolator_rtti() -> Ptr),
        entry!(0x00a4_2e80, rtti::bs_frustum_fov_controller_rtti() -> Ptr),
        entry!(0x00a4_4350, rtti::bs_grab_ik_note_rtti() -> Ptr),
        entry!(0x00a4_3f70, rtti::bs_anim_note_rtti() -> Ptr),
        entry!(0x00a4_3f80, rtti::bs_look_ik_note_rtti() -> Ptr),
        entry!(0x00a3_5950, rtti::bs_multi_target_tread_transf_controller_rtti() -> Ptr),
        entry!(0x00a4_3ab0, rtti::bs_rot_accum_transf_interpolator_rtti() -> Ptr),
        entry!(0x00a4_3360, rtti::bs_tread_transf_interpolator_rtti() -> Ptr),
        entry!(0x00a5_6a80, rtti::ni_alpha_controller_rtti() -> Ptr),
        entry!(0x00a5_6060, rtti::ni_blend_color_interpolator_rtti() -> Ptr),
        entry!(0x00a3_6960, rtti::ni_blend_interpolator_rtti() -> Ptr),
        entry!(0x00a5_5af0, rtti::ni_blend_point3_interpolator_rtti() -> Ptr),
        entry!(0x00a5_5500, rtti::ni_blend_quaternion_interpolator_rtti() -> Ptr),
        entry!(0x00a4_0a40, rtti::ni_blend_transform_interpolator_rtti() -> Ptr),
        entry!(0x00a5_5120, rtti::ni_bone_lod_controller_rtti() -> Ptr),
        entry!(0x00a5_77b0, rtti::ni_bool_interp_controller_rtti() -> Ptr),
        entry!(0x00a5_32c0, rtti::ni_bool_interpolator_rtti() -> Ptr),
        entry!(0x00a5_2d70, rtti::ni_bool_timeline_interpolator_rtti() -> Ptr),
        entry!(0x00a5_2af0, rtti::ni_b_spline_basis_data_rtti() -> Ptr),
        entry!(0x00a5_1aa0, rtti::ni_b_spline_color_interpolator_rtti() -> Ptr),
        entry!(0x00a5_1770, rtti::ni_b_spline_comp_color_interpolator_rtti() -> Ptr),
        entry!(0x00a5_1520, rtti::ni_b_spline_comp_float_interpolator_rtti() -> Ptr),
        entry!(0x00a5_1270, rtti::ni_b_spline_comp_point3_interpolator_rtti() -> Ptr),
        entry!(0x00a5_0e40, rtti::ni_b_spline_comp_transform_interpolator_rtti() -> Ptr),
        entry!(0x00a5_2500, rtti::ni_b_spline_data_rtti() -> Ptr),
        entry!(0x00a5_0b70, rtti::ni_b_spline_float_interpolator_rtti() -> Ptr),
        entry!(0x00a5_7f70, rtti::ni_b_spline_interpolator_rtti() -> Ptr),
        entry!(0x00a5_06b0, rtti::ni_b_spline_point3_interpolator_rtti() -> Ptr),
        entry!(0x00a2_e1e0, rtti::ni_av_object_palette_rtti() -> Ptr),
        entry!(0x00a2_ede0, rtti::ni_default_av_object_palette_rtti() -> Ptr),
        entry!(0x00a3_1730, rtti::ni_controller_sequence_rtti() -> Ptr),
        entry!(0x00a4_ffe0, rtti::ni_b_spline_transform_interpolator_rtti() -> Ptr),
        entry!(0x00a4_fb00, rtti::ni_color_extra_data_controller_rtti() -> Ptr),
        entry!(0x00a3_bd70, rtti::ni_color_interpolator_rtti() -> Ptr),
        entry!(0x00a5_7290, rtti::ni_extra_data_controller_rtti() -> Ptr),
        entry!(0x00a4_f5d0, rtti::ni_flip_controller_rtti() -> Ptr),
        entry!(0x00a3_afd0, rtti::ni_geom_morpher_controller_rtti() -> Ptr),
        entry!(0x00a4_1230, rtti::ni_float_extra_data_controller_rtti() -> Ptr),
        entry!(0x00a5_7660, rtti::ni_float_interp_controller_rtti() -> Ptr),
        entry!(0x00a3_c380, rtti::ni_float_interpolator_rtti() -> Ptr),
        entry!(0x00a4_ef60, rtti::ni_floats_extra_data_controller_rtti() -> Ptr),
        entry!(0x00a4_eb40, rtti::ni_floats_extra_data_point3_controller_rtti() -> Ptr),
        entry!(0x00a5_6c00, rtti::ni_geom_morpher_update_task_rtti() -> Ptr),
        entry!(0x00a2_f8e0, rtti::ni_interp_controller_rtti() -> Ptr),
        entry!(0x00a5_7070, rtti::ni_interpolator_rtti() -> Ptr),
        entry!(0x00a3_ca40, rtti::ni_key_based_interpolator_rtti() -> Ptr),
        entry!(0x00a4_da80, rtti::ni_keyframe_manager_rtti() -> Ptr),
        entry!(0x00a4_d200, rtti::ni_light_color_controller_rtti() -> Ptr),
        entry!(0x00a4_cf90, rtti::ni_light_dimmer_controller_rtti() -> Ptr),
        entry!(0x00a4_cd30, rtti::ni_look_at_controller_rtti() -> Ptr),
        entry!(0x00a4_be10, rtti::ni_look_at_interpolator_rtti() -> Ptr),
        entry!(0x00a4_b570, rtti::ni_material_color_controller_rtti() -> Ptr),
        entry!(0x00a4_15e0, rtti::ni_morph_data_rtti() -> Ptr),
        entry!(0x00a4_9e00, rtti::ni_path_controller_rtti() -> Ptr),
        entry!(0x00a3_dab0, rtti::ni_pos_data_rtti() -> Ptr),
        entry!(0x00a3_dde0, rtti::ni_path_interpolator_rtti() -> Ptr),
        entry!(0x00a5_7ca0, rtti::ni_point3_interp_controller_rtti() -> Ptr),
        entry!(0x00a4_9640, rtti::ni_point3_interpolator_rtti() -> Ptr),
        entry!(0x00a4_8ab0, rtti::ni_quaternion_interpolator_rtti() -> Ptr),
        entry!(0x00a4_85a0, rtti::ni_float_controller_rtti() -> Ptr),
        entry!(0x00a4_85b0, rtti::ni_roll_controller_rtti() -> Ptr),
        entry!(0x00a4_8150, rtti::ni_rot_data_rtti() -> Ptr),
        entry!(0x00a4_7a10, rtti::ni_sequence_rtti() -> Ptr),
        entry!(0x00a4_7370, rtti::ni_sequence_stream_helper_rtti() -> Ptr),
        entry!(0x00a3_8e20, rtti::ni_single_interp_controller_rtti() -> Ptr),
        entry!(0x00a4_7140, rtti::ni_string_palette_rtti() -> Ptr),
        entry!(0x00a4_6b60, rtti::ni_text_key_extra_data_rtti() -> Ptr),
        entry!(0x00a4_6480, rtti::ni_texture_transform_controller_rtti() -> Ptr),
        entry!(0x00a3_6480, rtti::ni_blend_accum_transform_interpolator_rtti() -> Ptr),
        entry!(0x00a4_e0a0, rtti::ni_transform_data_rtti() -> Ptr),
        entry!(0x00a3_fad0, rtti::ni_transform_interpolator_rtti() -> Ptr),
        entry!(0x00a4_4850, notes::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a4_4880, notes::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_48c0, notes::register_collection(Ptr, Ptr) -> bool),
        entry!(0x00a8_4c70, notes::register_note(Ptr, Ptr) -> bool),
        entry!(0x00a4_4940, notes::create_collection() -> Ptr),
        entry!(0x00a4_4970, notes::destruct_collection(Ptr)),
        entry!(0x00a4_49c0, notes::link_collection(Ptr, Ptr)),
        entry!(0x00a4_4a10, notes::delete_collection(Ptr, u32) -> Ptr),
        entry!(0x00a4_4a30, notes::load_note(Ptr, Ptr)),
        entry!(0x00a4_4a90, notes::save_note(Ptr, Ptr)),
        entry!(0x00a4_4af0, notes::load_collection(Ptr, Ptr)),
        entry!(0x00a4_4b80, notes::save_collection(Ptr, Ptr)),
        entry!(0x00a4_4bf0, notes::note_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_6560, bool_blend::construct(Ptr, u32, f32, u32) -> Ptr),
        entry!(0x00a5_65a0, bool_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a5_65c0, bool_blend::create_object() -> Ptr),
        entry!(0x00a5_65f0, bool_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_6630, bool_blend::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_6650, bool_blend::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_68e0, bool_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a5_6920, bool_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a5_6960, bool_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a4_0a10, forwarding::bs_blend_tread_transf_interpolator_save_binary(Ptr, Ptr)),
        entry!(0x00a3_d540, animation_key::construct_euler_rot_key(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00a3_d630, animation_key::copy_sequence(u32, u32, Ptr, u32, f32, f32, Ptr, Ptr)),
        entry!(0x00a3_d930, animation_key::guarantee_key_at_start_and_end(u32, u32, Ptr, Ptr, f32, f32)),
        entry!(0x00a4_2fc0, forwarding::bs_blend_tread_transf_interpolator_load_binary(Ptr, Ptr)),
        entry!(0x00a4_2fd0, forwarding::bs_blend_tread_transf_interpolator_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_3330, forwarding::bs_blend_tread_transf_interpolator_link_object(Ptr, Ptr)),
        entry!(0x00a4_4ce0, forwarding::bs_frustum_fov_controller_save_binary(Ptr, Ptr)),
        entry!(0x00a4_4cf0, forwarding::bs_frustum_fov_controller_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_5ca0, forwarding::bs_grab_ik_note_link_object(Ptr, Ptr)),
        entry!(0x00a3_5840, forwarding::bs_multi_target_tread_transf_controller_load_binary(Ptr, Ptr)),
        entry!(0x00a3_5870, forwarding::bs_multi_target_tread_transf_controller_save_binary(Ptr, Ptr)),
        entry!(0x00a3_5880, forwarding::bs_multi_target_tread_transf_controller_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_3a70, forwarding::bs_rot_accum_transf_interpolator_load_binary(Ptr, Ptr)),
        entry!(0x00a4_3a80, forwarding::bs_rot_accum_transf_interpolator_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a4_3a90, forwarding::bs_rot_accum_transf_interpolator_save_binary(Ptr, Ptr)),
        entry!(0x00a4_3aa0, forwarding::bs_rot_accum_transf_interpolator_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_3340, forwarding::bs_tread_transf_interpolator_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_0aa0, forwarding::fn_00a40aa0(Ptr, Ptr, Ptr)),
        entry!(0x00a5_7c00, forwarding::ni_bool_interp_controller_save_binary(Ptr, Ptr)),
        entry!(0x00a5_7c10, forwarding::ni_bool_interp_controller_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_14d0, forwarding::ni_bool_timeline_interpolator_link_object(Ptr, Ptr)),
        entry!(0x00a5_2ce0, forwarding::ni_bool_timeline_interpolator_load_binary(Ptr, Ptr)),
        entry!(0x00a5_2cf0, forwarding::ni_bool_timeline_interpolator_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a5_2d00, forwarding::ni_bool_timeline_interpolator_save_binary(Ptr, Ptr)),
        entry!(0x00a5_2d10, forwarding::ni_bool_timeline_interpolator_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_eb00, forwarding::ni_color_extra_data_controller_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a4_faf0, forwarding::ni_color_extra_data_controller_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_7c70, forwarding::ni_float_interp_controller_load_binary(Ptr, Ptr)),
        entry!(0x00a4_eaf0, forwarding::ni_floats_extra_data_point3_controller_link_object(Ptr, Ptr)),
        entry!(0x00a8_8a40, forwarding::ni_interpolator_load_binary(Ptr, Ptr)),
        entry!(0x00aa_0ac0, forwarding::ni_key_based_interpolator_load_binary(Ptr, Ptr)),
        entry!(0x00aa_1000, forwarding::ni_key_based_interpolator_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a4_cf40, forwarding::ni_light_dimmer_controller_load_binary(Ptr, Ptr)),
        entry!(0x00a4_8550, forwarding::ni_roll_controller_load_binary(Ptr, Ptr)),
        entry!(0x00a4_8560, forwarding::ni_roll_controller_link_object(Ptr, Ptr)),
        entry!(0x00a4_8570, forwarding::ni_roll_controller_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a4_8580, forwarding::ni_roll_controller_save_binary(Ptr, Ptr)),
        entry!(0x00a4_8590, forwarding::ni_roll_controller_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_7350, forwarding::ni_sequence_stream_helper_load_binary(Ptr, Ptr)),
        entry!(0x00a4_7360, forwarding::ni_sequence_stream_helper_link_object(Ptr, Ptr)),
        entry!(0x00a5_d7b0, forwarding::ni_sequence_stream_helper_save_binary(Ptr, Ptr)),
        entry!(0x00a6_2130, forwarding::ni_sequence_stream_helper_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_2140, forwarding::ni_sequence_stream_helper_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a3_5850, forwarding::ni_single_interp_controller_link_object(Ptr, Ptr)),
        entry!(0x00a9_af00, forwarding::ni_text_key_extra_data_link_object(Ptr, Ptr)),
        entry!(0x00a2_fac0, multi_target::interpolator_is_correct_type(Ptr, Ptr, u32) -> bool),
        entry!(0x00a3_5890, multi_target::get_interpolator_count(Ptr) -> u16),
        entry!(0x00a3_58a0, multi_target::get_interpolator(Ptr, u16) -> Ptr),
        entry!(0x00a3_58b0, multi_target::guarantee_time_range(Ptr, f32, f32)),
        entry!(0x00a3_5900, multi_target::create_blend_interpolator(Ptr, u16, u32, u32, u32, u32) -> Ptr),
        entry!(0x00a3_5910, multi_target::find_link(Ptr, Ptr) -> u16),
        entry!(0x00a3_59d0, multi_target::create() -> Ptr),
        entry!(0x00a3_5a10, multi_target::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a3_5e90, multi_target::get_interpolator_id(Ptr, u16) -> u32),
        entry!(0x00a3_5eb0, multi_target::get_interpolator_index(Ptr, Ptr) -> u16),
        entry!(0x00a3_5f30, multi_target::get_interpolator_index_fx(Ptr, Ptr) -> u16),
        entry!(0x00a3_5f70, multi_target::set_link(Ptr, u16, Ptr, u16, Ptr)),
        entry!(0x00a3_5fc0, multi_target::set_link_target(Ptr, u16, Ptr)),
        entry!(0x00a3_5fe0, multi_target::fill_link(Ptr, Ptr, u16, Ptr) -> u16),
        entry!(0x00a4_3b00, rot_accum::update(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_3e40, rot_accum::create() -> Ptr),
        entry!(0x00a4_3ac0, rot_accum::link_object(Ptr, Ptr)),
        entry!(0x00a4_3df0, rot_accum::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_3e90, rot_accum::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_3f30, look_ik_note::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_3f90, look_ik_note::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_3fb0, look_ik_note::create() -> Ptr),
        entry!(0x00a4_3ff0, look_ik_note::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_4050, look_ik_note::parse_text_key(Ptr, Ptr) -> bool),
        entry!(0x00a4_4130, look_ik_note::load_binary(Ptr, Ptr)),
        entry!(0x00a4_4190, look_ik_note::save_binary(Ptr, Ptr)),
        entry!(0x00a4_41f0, look_ik_note::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a4_3f10, grab_ik_note::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a4_4310, grab_ik_note::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a4_4360, grab_ik_note::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_4380, grab_ik_note::create() -> Ptr),
        entry!(0x00a4_43c0, grab_ik_note::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_4430, grab_ik_note::parse_text_key(Ptr, Ptr) -> bool),
        entry!(0x00a4_4530, grab_ik_note::load_binary(Ptr, Ptr)),
        entry!(0x00a4_45c0, grab_ik_note::save_binary(Ptr, Ptr)),
        entry!(0x00a4_4650, grab_ik_note::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a3_5960, multi_target::destruct(Ptr)),
        entry!(0x00a3_5a80, multi_target::create_interps_and_links(Ptr, u16, u16)),
        entry!(0x00a3_5b90, multi_target::blend_vector_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a3_5c00, multi_target::update(Ptr, Ptr)),
        entry!(0x00a3_6050, multi_target::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_2cd0, frustum_fov::get_target_float_value(Ptr, Ptr)),
        entry!(0x00a4_2d00, frustum_fov::link_object(Ptr, Ptr)),
        entry!(0x00a5_69f0, alpha_controller::get_target_float_value(Ptr, Ptr)),
        entry!(0x00a5_6ae0, alpha_controller::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a5_6b30, alpha_controller::create_object() -> Ptr),
        entry!(0x00a5_6b60, alpha_controller::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00bc_3050, alpha_controller::interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a4_2d90, frustum_fov::interp_target_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a4_2dc0, frustum_fov::update(Ptr, Ptr)),
        entry!(0x00a4_2e90, frustum_fov::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a4_2ee0, frustum_fov::create() -> Ptr),
        entry!(0x00a4_2f10, frustum_fov::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_6a90, frustum_fov::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a4_3040, tread::store_single(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_3160, tread::blend(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_32d0, tread::update(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_2f80, tread::destruct(Ptr)),
        entry!(0x00a4_2f90, tread::create() -> Ptr),
        entry!(0x00a4_2ff0, tread::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a3_9100, tread::supports_transform(Ptr, Ptr) -> bool),
        entry!(0x00a4_4830, notes::destruct(Ptr)),
        entry!(0x00a4_4910, notes::collection_viewer_strings(Ptr, Ptr)),
        entry!(0x00a5_5f80, color_blend::construct(Ptr, u32, f32, u32) -> Ptr),
        entry!(0x00a5_5fd0, color_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool),
        entry!(0x00a5_5ff0, color_blend::create() -> Ptr),
        entry!(0x00a5_6040, color_blend::save_binary(Ptr, Ptr)),
        entry!(0x00a5_6070, color_blend::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_6090, color_blend::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_6110, color_blend::store_single_value(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a5_61c0, color_blend::blend_values(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a5_6400, color_blend::update(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a5_6460, color_blend::load_binary(Ptr, Ptr)),
        entry!(0x00a5_64a0, color_blend::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_64d0, color_blend::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a4_4840, notes::return_self(Ptr, u32) -> Ptr),
        entry!(0x00a4_4920, notes::collection_rtti() -> Ptr),
        entry!(0x00a4_4930, notes::parse_text_key(Ptr, Ptr) -> bool),
        entry!(0x005f_21c0, anim_group::construct(Ptr, u16) -> Ptr),
        entry!(0x005f_22d0, anim_group::destruct(Ptr)),
        entry!(0x005f_22a0, anim_group::delete(Ptr, u32) -> Ptr),
        entry!(0x005f_2450, anim_group::set_type(Ptr, u32)),
        entry!(0x005f_2820, anim_group::set_note_count(Ptr, u32)),
        entry!(0x005f_29f0, anim_group::set_note_time(Ptr, u32, f32)),
        entry!(0x005f_2a30, anim_group::set_note_word(Ptr, u32, u32)),
        entry!(0x005f_2a70, anim_group::set_note_priority_weight(Ptr, u32, u8, u32)),
        entry!(0x005f_2ac0, anim_group::set_note_priority(Ptr, u32, f32)),
        entry!(0x005f_2b20, anim_group::set_note_weight(Ptr, u32, u32)),
        entry!(0x005f_3740, anim_group::set_time(Ptr, u32, f32) -> bool),
        entry!(0x005f_3780, anim_group::time_at(Ptr, u32) -> f32),
        entry!(0x005f_2370, anim_group::pack(u32, u32, u32, u8) -> u32),
        entry!(0x005f_23c0, anim_group::movement_of(u16) -> u32),
        entry!(0x005f_2400, anim_group::weapon_of(u16) -> u32),
        entry!(0x005f_2440, anim_group::type_of(u16) -> u32),
        entry!(0x005f_23a0, anim_group::movement(Ptr) -> u32),
        entry!(0x005f_23e0, anim_group::weapon(Ptr) -> u32),
        entry!(0x005f_2420, anim_group::kind(Ptr) -> u32),
        entry!(0x005f_2610, anim_group::category_is_9(u32) -> bool),
        entry!(0x005f_26b0, anim_group::category_is_6(u32) -> bool),
        entry!(0x005f_25a0, anim_group::category_5_to_9(i32) -> bool),
        entry!(0x005f_2700, anim_group::is_reload_type(i32) -> bool),
        entry!(0x005f_25d0, anim_group::category_9(u16) -> bool),
        entry!(0x005f_26c0, anim_group::kind_5c_to_65(Ptr) -> bool),
        entry!(0x005f_2540, anim_group::is_attack(u16) -> bool),
        entry!(0x005f_2630, anim_group::is_aim(u16) -> bool),
        entry!(0x005f_2670, anim_group::category_6(u16) -> bool),
        entry!(0x005f_2720, anim_group::is_iron_sights(u16) -> bool),
        entry!(0x005f_2750, anim_group::is_iron_sights_type(u32) -> bool),
        entry!(0x005f_4b70, anim_group::set_blend_frames(Ptr, u8)),
        entry!(0x005f_4b90, anim_group::set_blend_out_frames(Ptr, u8)),
        entry!(0x005f_4bb0, anim_group::set_parent_name(Ptr, u32)),
        entry!(0x005f_4bd0, anim_group::set_item_priority(Ptr, u32, u8)),
        entry!(0x005f_4c00, anim_group::item_priority(Ptr, u32) -> u8),
        entry!(0x005f_4c40, anim_group::set_speed(Ptr, Ptr)),
        entry!(0x005f_4c70, anim_group::speed_length(Ptr) -> f32),
        entry!(0x005f_4c90, anim_group::speed(Ptr, Ptr) -> Ptr),
        entry!(0x005f_4cc0, anim_group::is_idle_type(u16) -> bool),
        entry!(0x005f_4d00, anim_group::fill_priorities(Ptr, Ptr)),
        entry!(0x005f_3870, anim_group::next_line(Ptr) -> Ptr),
        entry!(0x005f_38d0, anim_group::parse_file_name(Ptr, Ptr, Ptr, Ptr)),
    ]
}
