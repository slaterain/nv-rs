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
//!
//! The scene's controller walks (`004eff50`, `00a5d7c0`) call this family's controllers' updates
//! directly when a slot holds one ([`controllers`]), and the controllers and blends call a compact
//! B-spline, point, float or bool interpolator's update directly when its slot holds it.
//!
//! What stays by address: `BSTransCon::UpdateAllButTarget`, `NiBlendTransformInterpolator::Update`,
//! `NiBlendInterpolator::ComputeNormalizedWeights` and `NiTransformInterpolator::Update` where they
//! are called (typed here, but kNVSE hooks them, so a built-in may replace them:
//! `overridable.tsv`), an interpolator's own `Update` (slot +0x8c) but the compact B-spline
//! one's, the transform's getters and the bone's setters, the tread controller's update;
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

pub mod bhk_blend;
pub mod bip;
pub mod blend;
pub mod blend_float;
pub mod bools;
pub mod bspline;
pub mod colors;
pub mod controllers;
pub mod interp;
pub mod path;
pub mod queued;
pub mod sequence;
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
        entry!(0x00a4_1110, blend::update_transform(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_0b30, blend::store_single_value(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a4_0c10, blend::blend_values(Ptr, f32, Ptr, Ptr) -> bool),
        entry!(0x00a3_8560, blend::normalize(Ptr)),
        entry!(0x00a3_7260, weights::compute_normalized_weights(Ptr)),
        entry!(0x00a3_6bd0, weights::compute_for_two(Ptr)),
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
    ]
}
