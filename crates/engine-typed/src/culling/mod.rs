//! The culling family (T7 of the migration plan, stage 1): the scene graph's visibility walk. Each
//! frame a culling process walks the scene (`NiAVObject::Cull`, Xbox PDB); for each object it tests
//! the object's world bound against the camera's frustum planes (`NiCullingProcess::DoCulling`,
//! `NiBound::WhichSide`), and a visible object's `OnVisible` either walks its children (a node) or
//! hands itself to the process to be drawn (a geometry). The bounds themselves come from the update
//! pass (`UpdateWorldBound`, `NiBound::Update`, `NiBound::Merge`), which this family types as well.
//!
//! Stage 1: the objects stay in guest memory where the game made them and are read through their
//! [`layout`]. Each function stays registered at its exe address, so the vtables reach the typed
//! version unchanged; a call by address inside the family is a `typed_call!`.
//!
//! **Floats.** The per-thread census (measure/typed/t3, `threads.tsv`) has the culling walk on the
//! main thread and on game thread 12 (`00aa64d0`; about 1 call in 700), and the bound updates on
//! threads 14 to 16 as well. So the family's row is [`Threads::Both`], and its maths is native by
//! ADR-0014's float rule (since 2026-11-11): what also runs off the main thread in `f64` locals
//! rounded where the exe stores a float ([`crate::anim_keys::narrow`]), in the exe's order, which on
//! the other threads' 53-bit precision is the exe's arithmetic bit for bit (the bounds' and planes'
//! dot products, the merge); a single operation on two floats stored at once in plain `f32`, which
//! rounds to the same float (a product of two floats is exact in an `f64`; a sum, difference or
//! quotient rounded to 53 bits and then to 24 rounds as once, since 53 >= 2 * 24 + 2); what only the
//! main thread runs (the fade-node culler) in plain `f32`, the exe's 24-bit arithmetic there.
//! Comparisons read the floats plainly, NaN-aware as the exe; a float the exe copies through the x87
//! stack is copied as it is (a signalling NaN keeps its payload). The billboard node's turn to the camera and
//! the camera's matrix, frustum and projection ([`billboard`], [`camera`]) are written over
//! [`crate::native::Real`] (the exe's arithmetic at either thread's precision) and move a float the exe
//! moves through the x87 stack quiet, as the exe does.

use engine_core::ptr::{Field, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn, Engine};
use layout::{
    BSCompoundFrustum, BSCullingProcess, BSMultiBoundAABB, BSMultiBoundNode, NiAVObject, NiBound,
    NiCullingProcess, NiFrustum, NiFrustumPlanes, NiGeometry, NiNode, NiPlane, NiPoint3,
    NiTransform,
};

pub mod billboard;
pub mod bound;
pub mod bscompoundfrustum;
pub mod bscullingprocess;
pub mod camera;
pub mod compact;
pub mod compound;
pub mod compound_arrays;
pub mod compound_build;
pub mod fade;
pub mod layout;
mod par;
pub mod particles;
#[doc(hidden)]
pub use par::{counts_for_tests as par_counts_for_tests, set_for_tests as par_set_for_tests};
#[doc(hidden)]
pub use visible::set_read_ahead_for_tests as read_ahead_set_for_tests;
pub mod planes;
mod probe;
pub mod process;
pub mod scene_graph;
pub mod shared;
pub mod update;
pub mod visible;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(2);

/// `NV_TYPED=culling`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `culling:off`).
pub static CULLING: Family = Family {
    name: "culling",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// `m_uFlags` bit 0: the application culled the object (`APP_CULLED_MASK`).
pub const FLAG_APP_CULLED: u32 = 0x1;

/// The empty bound an object without one reads (`NiAVObject`'s static `NullBoundS`, Xbox PDB).
pub const NULL_BOUND: Ptr<NiBound> = Ptr::new(0x011f_4288);
/// `NiPoint3::ZERO`.
pub const POINT_ZERO: u32 = 0x011f_426c;

/// The float bits of a field moved by `MOV` (a copy that never touches the x87 stack).
#[inline(always)]
pub(crate) fn copy_float<S, D>(
    e: &mut Engine,
    from: Ptr<S>,
    from_field: Field<S, f32>,
    to: Ptr<D>,
    to_field: Field<D, f32>,
) {
    let v = e.get(from, from_field);
    e.set(to, to_field, v);
}

/// `FLDZ; FCOMP radius; FNSTSW; TEST AH,0x44; JP`: whether a radius is anything but zero (a NaN
/// radius is not zero: unordered sets C3 and C2, even parity, taken; equal sets C3 alone).
#[inline(always)]
pub(crate) fn radius_not_zero(e: &Engine, bound: Ptr<NiBound>) -> bool {
    e.get(bound, NiBound::m_fRadius) != 0.0
}

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![
        entry!(
            0x004b_6160,
            bound::plane_distance(Ptr<NiPlane>, Ptr<NiPoint3>) -> f32
        ),
        entry!(
            0x004b_6100,
            bound::which_side(Ptr<NiBound>, Ptr<NiPlane>) -> u32
        ),
        entry!(0x00a7_f3f0, bound::merge(Ptr<NiBound>, Ptr<NiBound>)),
        entry!(0x00b4_e490, fade::on_visible(Ptr, Ptr)),
        entry!(
            0x00a5_9e00,
            visible::cull(Ptr<NiAVObject>, Ptr<NiCullingProcess>)
        ),
        entry!(
            0x00a6_94e0,
            process::do_culling(Ptr<NiCullingProcess>, Ptr<NiAVObject>)
        ),
        entry!(
            0x00a5_dbe0,
            visible::node_on_visible(Ptr<NiNode>, Ptr<NiCullingProcess>)
        ),
        entry!(
            0x0066_bf50,
            visible::tree_on_visible(Ptr<NiNode>, Ptr<NiCullingProcess>)
        ),
        entry!(
            0x00c4_ee90,
            process::bs_process(Ptr<BSCullingProcess>, Ptr<NiAVObject>)
        ),
        entry!(
            0x00c4_f1d0,
            process::append_virtual(Ptr<BSCullingProcess>, Ptr<NiGeometry>)
        ),
        entry!(
            0x00a6_94a0,
            process::set_frustum(Ptr<NiCullingProcess>, Ptr<NiFrustum>)
        ),
        entry!(
            0x00c4_f070,
            process::bs_process_scene(Ptr<BSCullingProcess>, u32, Ptr<NiAVObject>, u32)
        ),
        entry!(
            0x00bc_2b30,
            process::fade_culler_process(Ptr<NiCullingProcess>, u32)
        ),
        entry!(
            0x00c3_87f0,
            process::within_frustum(Ptr<BSMultiBoundAABB>, Ptr<NiFrustumPlanes>) -> bool
        ),
        entry!(
            0x00a7_fd90,
            visible::geometry_on_visible(Ptr<NiGeometry>, Ptr<NiCullingProcess>)
        ),
        entry!(
            0x00c4_6f60,
            visible::multibound_node_on_visible(Ptr<BSMultiBoundNode>, Ptr<BSCullingProcess>)
        ),
        entry!(0x00a6_8bf0, update::update_world_transform(Ptr<NiAVObject>)),
        entry!(0x00a6_8c60, update::update_world_data(Ptr<NiAVObject>, u32)),
        entry!(
            0x00a7_fdd0,
            update::bound_update(Ptr<NiBound>, Ptr<NiBound>, Ptr<NiTransform>)
        ),
        entry!(
            0x00a7_fea0,
            update::bound_transform(Ptr<NiBound>, Ptr<NiTransform>)
        ),
        entry!(
            0x00a8_0710,
            update::geometry_update_world_bound(Ptr<NiGeometry>)
        ),
        entry!(
            0x004a_51d0,
            update::set_center_and_radius(Ptr<NiBound>, Ptr<NiPoint3>, f32)
        ),
        entry!(0x0054_67e0, update::ensure_world_bound(Ptr<NiAVObject>)),
        entry!(0x00a5_e2d0, update::node_update_world_bound(Ptr<NiNode>)),
        entry!(
            0x00a6_9990,
            update::plane_through(Ptr<NiPlane>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr
        ),
        entry!(
            0x00a7_4e10,
            planes::frustum_planes_set(Ptr<NiFrustumPlanes>, Ptr<NiFrustum>, Ptr<NiTransform>)
        ),
        entry!(
            0x00c4_7980,
            compound::set_camera(Ptr<BSCompoundFrustum>, u32)
        ),
        entry!(
            0x00c4_9050,
            compound::active_state(Ptr<BSCompoundFrustum>) -> u32
        ),
        entry!(
            0x00c4_9100,
            compound::set_active_state(Ptr<BSCompoundFrustum>, u32)
        ),
        entry!(
            0x00c4_91a0,
            compound::process(Ptr<BSCompoundFrustum>, Ptr<NiAVObject>) -> bool
        ),
        // Around the shadow scene node's walk: the shared add, the accumulator's set-up slot, the portal
        // graph's always-rendered objects, the billboard node's `OnVisible`.
        entry!(
            0x00c4_f320,
            shared::add_shared(Ptr<BSCullingProcess>, u32) -> u8
        ),
        entry!(0x00c4_f360, shared::begin(Ptr<BSCullingProcess>)),
        entry!(0x00c5_b5a0, shared::always_render_at(Ptr, u32) -> u32),
        entry!(0x00c5_b5d0, shared::always_render_count(Ptr) -> u16),
        entry!(
            0x00a7_e610,
            shared::billboard_on_visible(Ptr<NiNode>, Ptr<NiCullingProcess>)
        ),
        // A particle object's `OnVisible`, its sort by depth and the sort's quicksort; the bounds'
        // equality the geometry's bound update asks.
        entry!(
            0x00a9_b2a0,
            particles::on_visible(Ptr<NiGeometry>, Ptr<NiCullingProcess>)
        ),
        entry!(0x00a9_6910, particles::sort(Ptr, Ptr)),
        entry!(0x00a9_66c0, particles::quick_sort(Ptr, i32, i32)),
        entry!(
            0x00a9_2660,
            update::bound_equal(Ptr<NiBound>, Ptr<NiBound>) -> bool
        ),
        // The billboard node turned to the camera, its camera frame and world bound.
        entry!(0x00a7_de40, billboard::rotate_to_camera(Ptr, Ptr)),
        entry!(0x00a7_dc40, billboard::camera_frame(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a7_e630, billboard::update_world_bound(Ptr)),
        // The camera's matrix, bound, world data, frustum, aspect and projection; the frustum's and
        // the plane's constructors.
        entry!(0x00a7_0ba0, camera::world_to_camera(Ptr)),
        entry!(0x00a7_0b40, camera::update_world_bound(Ptr)),
        entry!(0x00a7_11b0, camera::update_world_data(Ptr, u32)),
        entry!(0x00a6_faf0, camera::set_view_frustum(Ptr, Ptr)),
        entry!(0x00a6_fb90, camera::fit_aspect(Ptr, f32, bool)),
        entry!(0x00a6_fdb0, camera::project(Ptr, Ptr, Ptr, Ptr, Ptr, f32) -> bool),
        entry!(0x00a7_1b70, camera::frustum_new(Ptr, u32) -> Ptr),
        entry!(0x00a7_1b80, camera::frustum_from_planes(Ptr, f32, f32, f32, f32, f32, f32, u32) -> Ptr),
        entry!(0x00a6_9940, camera::plane_new(Ptr) -> Ptr),
        entry!(0x00a6_9970, camera::plane_from_normal(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00a6_99d0, camera::plane_through_points(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        // The camera's constructor and deleting destructor.
        entry!(0x00a7_12f0, camera::camera_new(Ptr) -> Ptr),
        entry!(0x00a7_0050, camera::camera_delete(Ptr, u32) -> Ptr),
        // NiCullingProcess: its class, constructor, deleting destructor and both `Process` forms.
        entry!(0x00a6_93f0, process::rtti() -> Ptr),
        entry!(
            0x00a6_9400,
            process::process_new(Ptr<NiCullingProcess>, u32) -> Ptr
        ),
        entry!(0x00a6_9470, process::process_delete(Ptr, u32) -> Ptr),
        entry!(
            0x00a6_9570,
            process::process_scene(Ptr<NiCullingProcess>, Ptr, Ptr<NiAVObject>, u32)
        ),
        entry!(
            0x00a6_9640,
            process::process_object(Ptr<NiCullingProcess>, Ptr<NiAVObject>)
        ),
        // The scene graph's camera: its field of view, far distances (the base class's and the game's),
        // the port reset, the far plane moved by the frame rate, the camera under the first child.
        entry!(
            0x00c5_2020,
            scene_graph::set_camera_fov(Ptr, f32, bool, Ptr, bool)
        ),
        entry!(0x00c5_2450, scene_graph::far_distance(Ptr) -> f32),
        entry!(0x0087_86b0, scene_graph::game_far_distance(Ptr) -> f32),
        entry!(0x00c5_2520, scene_graph::reset_port(Ptr)),
        entry!(
            0x00c5_2590,
            scene_graph::view_distance_by_frame_rate(Ptr, f32)
        ),
        entry!(0x00c5_1f20, scene_graph::camera_under_first_child(Ptr)),
        // The compound frustum's life and its two arrays.
        entry!(0x00c4_7660, compound_arrays::new(Ptr) -> Ptr),
        entry!(0x00c4_7770, compound_arrays::destroy(Ptr)),
        entry!(0x00c4_77f0, compound_arrays::copy_members(Ptr, Ptr)),
        entry!(0x00c4_9fe0, compound_arrays::planes_array_new(Ptr) -> Ptr),
        entry!(0x00c4_a1b0, compound_arrays::ops_array_new(Ptr) -> Ptr),
        entry!(0x00c4_a5a0, compound_arrays::ops_init(Ptr, u32, u32)),
        entry!(
            0x00c4_a070,
            compound_arrays::planes_set_size(Ptr, u32, bool)
        ),
        entry!(0x00c4_a1e0, compound_arrays::ops_set_size(Ptr, u32, bool)),
        entry!(
            0x00c4_a360,
            compound_arrays::planes_construct_items(Ptr, u32, u32)
        ),
        entry!(
            0x00c4_a420,
            compound_arrays::planes_reallocate_buffer(Ptr, u32, u32)
        ),
        entry!(
            0x00c4_a4e0,
            compound_arrays::ops_reallocate_buffer(Ptr, u32, u32)
        ),
        entry!(
            0x00c4_a640,
            compound_arrays::planes_move_items(Ptr, u32, u32, u32)
        ),
        entry!(0x00c4_a860, compound_arrays::planes_allocate(Ptr, u32) -> u32),
        entry!(0x00c4_a900, compound_arrays::ops_allocate(Ptr, u32) -> u32),
        entry!(0x00c4_a890, compound_arrays::array_free(Ptr, u32)),
        entry!(0x00c4_a8b0, compound_arrays::planes_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x00c4_a930, compound_arrays::ops_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x00c4_a840, compound_arrays::planes_array_destroy(Ptr)),
        entry!(0x00c4_a8e0, compound_arrays::ops_array_destroy(Ptr)),
        entry!(0x00c4_a9c0, compound_arrays::clear(Ptr, bool)),
        // The compound frustum's program built (the shadow scene node's portal frustums) and the
        // plane set tests it runs.
        entry!(
            0x00c4_7a00,
            compound_build::start_group_intersection(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_7a70,
            compound_build::start_group_union(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_7ae0,
            compound_build::end_group(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_8800,
            compound_build::add_compound_frustum(Ptr<BSCompoundFrustum>, Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_8a10,
            compound_build::shift_ops(Ptr<BSCompoundFrustum>, i32, bool)
        ),
        entry!(
            0x00c4_8b90,
            compound_build::wrap_in_union(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_8ca0,
            compound_build::wrap_in_intersection(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_8fe0,
            compound_build::count_tests(Ptr<BSCompoundFrustum>) -> i32
        ),
        entry!(
            0x00c4_9700,
            compound_build::remove_empty_groups(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_a6e0,
            compound_build::bound_in_planes(
                Ptr<BSCompoundFrustum>,
                Ptr<NiBound>,
                Ptr<NiFrustumPlanes>,
            ) -> bool
        ),
        entry!(
            0x00c4_9f10,
            compound_build::check_groups(Ptr<BSCompoundFrustum>)
        ),
        entry!(
            0x00c4_a790,
            compound_build::bound_past_occluder(
                Ptr<BSCompoundFrustum>,
                Ptr<NiBound>,
                Ptr<NiFrustumPlanes>,
            ) -> bool
        ),
    ];
    functions.extend(bscompoundfrustum::registrations());
    functions.extend(bscullingprocess::registrations());
    functions
}
