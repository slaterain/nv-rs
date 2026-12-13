//! The multibound family (the update half's fourth group, stage 1): the two passes main runs over the
//! loaded world once a frame, after the frame is shown, that keep the multibound culling current. The
//! reset pass takes every object's multibound shape back to "not tested"; the visibility pass tests
//! each again against the camera's frustum (the culling family's `BSMultiBoundAABB::WithinFrustum`,
//! called directly) and the portal graph's occlusion planes. About 170 objects a frame in the crowded
//! Goodsprings street (25 loaded cells, their multibound nodes, land and water), by the profile of
//! 2026-11-10.
//!
//! - [`pass`]: the visibility pass (`0045b070`) and the reset pass (`0045bc80`), with the portal
//!   graph's held and queued objects;
//! - [`occlusion`]: the shadow scene node's test of one multibound node (`00b5bbe0`);
//! - [`getters`]: the small functions they call for each object, cell and water entry;
//! - [`shape`]: `BSMultiBoundShape`'s constructor, deleting destructor, `GetRTTI` and the vtable
//!   slots that forward to `NiObject`;
//! - [`sphere`]: `BSMultiBoundSphere`'s members and the bound tests (frustum, point, other shapes);
//! - [`obb`]: `BSMultiBoundOBB`'s members, streaming, viewer strings and the box's bound and
//!   frustum tests;
//! - [`node`]: `BSMultiBoundNode`'s members, shape checks and occluder test;
//! - [`room`]: `BSMultiBoundRoom`'s members, its visibility and bound passes and the light
//!   array's allocator bits.
//!
//! What stays by address: the culling process's set-up, the terrain manager's calls (each once a
//! frame), `BSMultiBoundNode::VisibleAgainstActiveOccluders`, the shadow scene node's candidate
//! (`00b5f170`), the portal graph's lists and the queued objects' calls, and the objects' own slots.
//!
//! Stage 1: the objects stay in guest memory where the game made them; each function stays
//! registered at its exe address. **Integers only** (the near distance moves once through the x87
//! stack, which quiets a signalling NaN under any control word), so the row is [`Threads::Both`]:
//! nothing here depends on the control word.

use crate::culling::layout::BSMultiBoundShape;
use crate::image;
use crate::shader::layout::ShadowSceneNode;
use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod bsmultibound;
pub mod bsmultiboundaabb;
pub mod bsmultiboundcapsule;
pub mod getters;
pub mod node;
pub mod obb;
pub mod occlusion;
pub mod pass;
pub mod room;
pub mod shape;
pub mod sphere;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(22);

/// `NV_TYPED=multibound`. Proved by its differential tests (each planted mutant caught) and the
/// byte-identical recorded street run in both presets (on against `NV_TYPED=multibound:off`), so on
/// unless `NV_TYPED` says otherwise.
pub static MULTIBOUND: Family = Family {
    name: "multibound",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

image! {
    /// `TES` (Xbox PDB), as far as the passes read it (0xc4 bytes on PC).
    pub struct TES / TESImage: 0x8c {
        0x00 vtable: u32,
        0x04 unknown_04: u32,
        /// `pGridCellA` (Xbox PDB): the loaded exterior cells.
        0x08 pGridCellA: u32,
        /// `pObjRoot` (Xbox PDB) to `iCurrentQueuedY`: not read here.
        0x0c unknown_0c: [u32; 10],
        /// `pInteriorCell` (Xbox PDB): the loaded interior cell, null outdoors.
        0x34 pInteriorCell: u32,
        /// `pInteriorBuffer` (Xbox PDB) to `bShowLANDborders`: not read here.
        0x38 unknown_38: [u32; 11],
        /// `pWaterSystem` (Xbox PDB).
        0x64 pWaterSystem: u32,
        /// `pSky` (Xbox PDB) to `fCell_delta_y`: not read here.
        0x68 unknown_68: [u32; 8],
        /// `pWorldSpace` (Xbox PDB).
        0x88 pWorldSpace: u32,
    }

    /// `GridCellArray` (Xbox PDB), as far as read (0x28 bytes).
    pub struct GridCellArray / GridCellArrayImage: 0x14 {
        0x00 vtable: u32,
        /// `iCenterX` (Xbox PDB).
        0x04 iCenterX: i32,
        /// `iCenterY` (Xbox PDB).
        0x08 iCenterY: i32,
        /// `iDimension` (Xbox PDB): the side of the square of loaded cells.
        0x0c iDimension: u32,
        /// `pGridCellA` (Xbox PDB): the cell slots, row by row.
        0x10 pGridCellA: u32,
    }
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![
        entry!(0x0045_b070, pass::add(Ptr<TES>, u32)),
        entry!(0x0045_bc80, pass::remove(Ptr<TES>, u8, u8)),
        entry!(0x00b5_bbe0, occlusion::add_object(Ptr<ShadowSceneNode>, u32, u32, u32, u32, u32)),
        entry!(0x0066_29f0, getters::multibound_of(Ptr) -> u32),
        entry!(0x0052_8820, getters::clear_cull_result(Ptr)),
        entry!(0x0054_5cb0, getters::cell_3d(Ptr) -> u32),
        entry!(0x0045_6fc0, getters::cell_child(Ptr, u32) -> u32),
        entry!(0x004b_a490, getters::grid_cell(Ptr<GridCellArray>, u32, u32) -> u32),
        entry!(0x0043_d4d0, getters::setting_value(Ptr) -> u32),
        entry!(0x0045_0b80, getters::shadow_scene_node(u32) -> u32),
        entry!(0x0045_4b30, getters::portal_graph(Ptr) -> u32),
        entry!(0x0045_bc00, getters::node_child(Ptr, u32) -> u32),
        entry!(0x004f_d3e0, getters::world_space(Ptr<TES>) -> u32),
        entry!(0x0070_ec90, getters::word_at_64(Ptr) -> u32),
        entry!(0x005a_8080, getters::address_3c(Ptr) -> u32),
        entry!(0x0067_33e0, getters::word_at_48(Ptr) -> u32),
        entry!(0x007b_52d0, getters::next_position(Ptr, Ptr) -> u32),
        entry!(0x0063_17a0, getters::item_address(Ptr, Ptr) -> u32),
        entry!(0x0045_bad0, getters::is_exactly(u32, Ptr) -> bool),
        entry!(0x0045_baf0, getters::rtti_is(Ptr, u32) -> bool),
        entry!(0x00c4_f980, shape::constructor(Ptr<BSMultiBoundShape>) -> Ptr),
        entry!(0x00c4_f9a0, shape::create_clone_forward(Ptr<BSMultiBoundShape>, u32) -> Ptr),
        entry!(0x00c4_f9b0, shape::copy_members(Ptr<BSMultiBoundShape>, Ptr<BSMultiBoundShape>, u32)),
        entry!(0x00c4_f9f0, shape::load_binary(Ptr<BSMultiBoundShape>, Ptr)),
        entry!(0x00c4_fa10, shape::link_object_forward(Ptr<BSMultiBoundShape>, Ptr)),
        entry!(0x00c4_fa30, shape::register_streamables(Ptr<BSMultiBoundShape>, Ptr) -> bool),
        entry!(0x00c4_fa60, shape::save_binary_forward(Ptr<BSMultiBoundShape>, Ptr)),
        entry!(0x00c4_fa80, shape::is_equal(Ptr<BSMultiBoundShape>, Ptr<BSMultiBoundShape>) -> u8),
        entry!(0x00c4_fab0, shape::get_viewer_strings(Ptr<BSMultiBoundShape>, Ptr)),
        entry!(0x00c4_fad0, shape::scalar_deleting_destructor(Ptr<BSMultiBoundShape>, u32) -> Ptr),
        entry!(0x00c4_fb00, shape::get_rtti() -> u32),
        entry!(0x00c3_8000, sphere::link_object_a(Ptr, Ptr)),
        entry!(0x00c4_fc50, sphere::link_object_b(Ptr, Ptr)),
        entry!(0x00c4_fb10, sphere::construct(Ptr) -> Ptr),
        entry!(0x00c3_8020, sphere::register_streamables_a(Ptr, Ptr) -> bool),
        entry!(0x00c4_fb30, sphere::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c4_fbc0, sphere::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c4_fc10, sphere::load_binary(Ptr, Ptr)),
        entry!(0x00c4_fc70, sphere::register_streamables_b(Ptr, Ptr) -> bool),
        entry!(0x00c4_fca0, sphere::save_binary(Ptr, Ptr)),
        entry!(0x00c4_fce0, sphere::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c4_fdb0, sphere::create() -> Ptr),
        entry!(0x00c4_fe30, sphere::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c4_fec0, sphere::q_type(Ptr) -> u32),
        entry!(0x00c4_fed0, sphere::check_bound(Ptr, Ptr) -> u32),
        entry!(0x00c4_ff60, sphere::check_bound_other(Ptr, Ptr) -> u32),
        entry!(0x00c5_0210, sphere::within_frustum(Ptr, Ptr) -> bool),
        entry!(0x00c5_02a0, sphere::completely_within_frustum(Ptr, Ptr) -> bool),
        entry!(0x00c5_0330, sphere::get_ni_bound(Ptr, Ptr)),
        entry!(0x00c5_0370, sphere::make_debug_geom(Ptr, Ptr, Ptr, u32, u32, u32, u32)),
        entry!(0x00c5_0380, sphere::q_point_within(Ptr, Ptr) -> bool),
        entry!(0x00c3_6430, obb::link_object(Ptr, Ptr)),
        entry!(0x00c3_6310, obb::construct(Ptr) -> Ptr),
        entry!(0x00c3_6330, obb::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c3_63c0, obb::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c3_6400, obb::load_binary(Ptr, Ptr)),
        entry!(0x00c3_6450, obb::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c3_6480, obb::save_binary(Ptr, Ptr)),
        entry!(0x00c3_64b0, obb::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_6500, obb::create() -> Ptr),
        entry!(0x00c3_6580, obb::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c3_65e0, obb::q_type(Ptr) -> u32),
        entry!(0x00c3_65f0, obb::check_bound(Ptr, Ptr) -> u32),
        entry!(0x00c3_69b0, obb::check_bound_other(Ptr, Ptr) -> u32),
        entry!(0x00c3_6f20, obb::within_frustum(Ptr, Ptr) -> bool),
        entry!(0x00c3_7050, obb::completely_within_frustum(Ptr, Ptr) -> bool),
        entry!(0x00c3_7110, obb::get_ni_bound(Ptr, Ptr)),
        entry!(0x00c3_7150, obb::make_debug_geom(Ptr, Ptr, Ptr, u32, u32, u32, u32)),
        entry!(0x00c3_78c0, obb::q_point_within(Ptr, Ptr) -> bool),
        entry!(0x00c3_7a00, obb::get_vertices(Ptr, Ptr)),
        entry!(0x00c3_7e00, obb::get_planes(Ptr, Ptr)),
        entry!(0x00c4_6970, node::construct(Ptr) -> Ptr),
        entry!(0x00c4_6a40, node::construct_with_word(Ptr, u32) -> Ptr),
        entry!(0x00c4_6af0, node::destruct(Ptr)),
        entry!(0x00c4_6ba0, node::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c4_6c30, node::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c4_6ca0, node::load_binary(Ptr, Ptr)),
        entry!(0x00c4_6cd0, node::link_object(Ptr, Ptr)),
        entry!(0x00c4_6d10, node::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c4_6d60, node::save_binary(Ptr, Ptr)),
        entry!(0x00c4_6da0, node::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c4_6df0, node::create() -> Ptr),
        entry!(0x00c4_6e70, node::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c4_7150, node::visible_against_active_occluders(Ptr, u32, u32, u32, Ptr, Ptr) -> bool),
        entry!(0x00c4_74a0, node::nearest_multi_bound_node(Ptr) -> Ptr),
        entry!(0x00c4_7530, node::q_point_within(Ptr, Ptr) -> u32),
        entry!(0x00c4_7570, node::check_bound(Ptr, Ptr) -> u32),
        entry!(0x00c4_75c0, node::check_bound_ov2(Ptr, Ptr) -> u32),
        entry!(0x00c4_7610, node::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_9640, room::construct(Ptr) -> Ptr),
        entry!(0x00c3_9770, room::destruct(Ptr)),
        entry!(0x00c3_9890, room::on_visible(Ptr, Ptr)),
        entry!(0x00c3_9a80, room::add_occluder(Ptr, u32)),
        entry!(0x00c3_9ad0, room::remove_occluder(Ptr, u32)),
        entry!(0x00c3_9b00, room::q_point_within(Ptr, Ptr) -> bool),
        entry!(0x00c3_9bb0, room::check_bound(Ptr, Ptr) -> u32),
        entry!(0x00c3_9c80, room::check_bound_ov2(Ptr, Ptr) -> u32),
        entry!(0x00c3_9d50, room::update_world_bound(Ptr)),
        entry!(0x00c3_a080, room::slot_48(Ptr, u32) -> u32),
        entry!(0x00c3_a090, room::slot_5c(Ptr, Ptr) -> u32),
        entry!(0x00c3_a0c0, room::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c3_a100, room::slot_50(Ptr, u32)),
        entry!(0x00c3_a110, room::slot_4c(Ptr, u32)),
        entry!(0x00c3_a120, room::slot_58(Ptr, u32)),
        entry!(0x00c3_a130, room::slot_54(Ptr, u32) -> bool),
        entry!(0x00c3_a620, room::light_array_destruct(Ptr)),
        entry!(0x00c3_a6a0, room::light_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_a140, room::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c3_a610, room::get_rtti(Ptr) -> u32),
        entry!(0x00c3_a640, room::allocate(Ptr, u32) -> u32),
        entry!(0x00c3_a670, room::reallocate(Ptr, u32, u32) -> u32),
    ];
    functions.extend(bsmultibound::registrations());
    functions.extend(bsmultiboundaabb::registrations());
    functions.extend(bsmultiboundcapsule::registrations());
    functions
}
