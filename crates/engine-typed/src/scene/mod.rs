//! The scene family (the update half's first group, stage 1): the downward update pass over the
//! scene graph's node classes the typed `NiNode` pass (`dispatch::scene::update_downward`) does not
//! cover itself, so that the walk stays native across a geometry, a fade node and a particle system,
//! and the skinned geometry's bound with the transform inverse it needs. The pass runs once a frame
//! over every attached scene (about 1,700 objects a frame in the crowded Goodsprings street: 1,267
//! nodes and 402 geometries, by the profile of 2026-11-10). With more than one thread the actors'
//! scene graphs reach it from the queued node updates ([`queue`]), which main runs after the frame
//! is shown.
//!
//! [`passes`] holds the other update passes: the selected, rigid and transform-and-bounds passes of
//! a plain object (`00a59fd0`, `00a59d80`), `NiNode`'s rigid, upward and controllers' passes
//! (`00a5e1f0`, `00a5db30`, `00a5e280`), the billboard node's three passes (`00a7da80`, `00a7dae0`,
//! `00a7dab0`), the fade node's selected pass (`00b4ea20`), an object's controllers' pass
//! (`00a5a030`), the attach updates (`00a59cc0`, `00a59cf0`, `00a59d00`) and the controller helpers
//! (`00a5a0e0`, `00a5a110`, `00a5c570`, `00a5d7c0`). [`walk`] dispatches each pass's slot
//! (`downward`, `selected`, `rigid`, `transform_and_bounds`, `upward`), which the typed `NiNode`
//! passes of the dispatch family use for their children too.
//!
//! [`master`]: `BSMasterParticleSystem`'s three downward passes (`00c5e350`, `00c5e3d0`,
//! `00c5e450`), its emitters' clearing (`00c5e080`), the child systems' active test (`00c5eb90`),
//! and the child list (`00c5de70` with its walk `00c5e280`, reached from `00c513f0` and
//! `PostLinkObject`, not from the passes; `00c5dea0`); the child array's constructor and deleting
//! destructor (`00c5ec10`, `00c5eca0`) and the system's (`00c5db90`, `00c5eb20`). Three have no
//! caller in the exe (no code or data reference): `00c5df00`, `00c5e010` and the array's plain
//! destructor `00c5eb60` (its vtable holds the deleting one); they are native for completeness only.
//!
//! [`properties`]: the property passes (`UpdateProperties` `00a5a040` and its attach form `00a5a430`,
//! the downward passes `00a5a140` and `00a5db60`, the upward pass `00a5e3a0`, the local push
//! `00a5a170`) and `NiPropertyState` (`00a89ab0`, `00a89960`, `00a89900`, `00a89810`, `00a89890`).
//! [`children`]: `NiNode`'s attach, detaches and stores at an index (`00a5ed10`, `00a5eb20`,
//! `00a5d8f0`, `00a5d8a0`, `00a93ea0`, `00a5e690`, `00a5e780`, `00a5ee30`). [`node`]: the selective
//! update flags (`00a5a450`, `00a5e440`), the bound's block (`00a59dc0`), the effects' attach update
//! (`00a59db0`), the search by name (`00a59e20`, `00a5e560`), the classes' `GetRTTI` (`00a5a420`,
//! `00a5e9c0`), `NiAVObject`'s and `NiNode`'s constructors and destructors (`00a5aa20`, `00a5a390`,
//! `00a5ecb0`, `00a5e930`, `00a5ece0`).
//!
//! [`classes`]: the update slots of the other classes the passes reach: the particle system's world
//! data, world bound, selected pass, selective flags and `GetRTTI` (`00c1add0`, `00c1af60`,
//! `00c1af20`, `00c1b020`, `00c1b5b0`), the point, directional and spot lights' world data
//! (`00a7d7a0`, `00a75cb0`, `00a94d90`), the multi-bound node's passes, world bound and `GetRTTI`
//! (`00c3a5b0`, `00c3a5e0`, `00c47250`, `00c47650`) and the temporary node manager's passes and
//! expiry (`00c44e40`, `00c44e70`, `00c44ea0`, `00c44ed0`), the fade node's `GetRTTI` (`00b4e1d0`).
//! The property passes answer a property class's kind (slot +0x8c) in place. [`node`] also sets an
//! object's controller list (`00a5c000`).
//!
//! [`trees`]: the SpeedTree trees' per-frame update: `BSTreeNode`'s two update passes (`0066c070`,
//! `0066bf80`), its falling leaves' timer (`0066ca50`), the tree model's level of detail
//! (`BSTreeModel::Update` `00669a10` with its level counts `00669990`, `006699d0`) and the node's
//! visibility setters and part getters it drives (`0066bc40`, `0066bc90`, `0066bce0`, `0066bd30`,
//! `0066bdb0`, `0066be30`, `0066b5c0`, `0066b5e0`, `0066b600`, `0066b7d0`, `0066b840`), the tree
//! manager's switches (`0054ee20`, `0051d740`, `00664840`, `005b9790`, `00669fb0`) and the cull flag
//! (`00450f90`, `0043b370`). [`speedtree`]: the `CSpeedTreeRT` and `CTreeEngine` level of detail
//! those ask (`00b065e0`, `00b08480`, `00b08440`, `00b08200`, `00b2bd40`, `00b04d40`, `00b08530`,
//! `00b086f0`, `00b08710`, `00b051e0`), the geometry record (`00b029f0`, `00b02ac0` and their parts
//! `00b02b70`, `00b02c90`, `00b02dc0`, `00b02e00`, `00b02d40`, `00b02c10`) and the leaf shader
//! data's angles (`00bb39e0`).
//! SpeedTree's leaves as the leaf geometry asks for them: the discrete leaf level (`00b08610`), a
//! level's record (`00b28e40`) and the vertex program table (`00b27870` through `00b08af0`).
//!
//! [`tree_model`]: `BSTreeModel`, the geometry, shaders and textures made from a SpeedTree.
//! [`tree_geometry`]: the branch, leaf and billboard geometry it makes.
//! [`tree_init`]: how one is made, from a SpeedTree file or as an instance.
//! [`tree_manager`]: `BSTreeManager` and the settings the trees are made with.
//! [`tree_wind`]: the trees' per-frame update and their wind.
//! [`tree_node`]: `BSTreeNode`, a placed tree. [`tree_art`]: how a model makes one.
//! [`tree_collision`]: the Havok phantom of its leaves. [`tree_contacts`]: what touches them.
//!
//! [`maths`]: the matrix inverse the skinned bound asks (`004b46a0` with `004b45b0`, `004b4600`), the
//! row vector times a matrix (`004b3ae0`), the linear interpolation (`004b3ab0`), the distance
//! against a radius (`004b5440`, `004b5470`) and a map's first item (`004b9ba0`). [`helpers`]: the
//! small shared helpers the render set-up, the culling walk and the update call by address (a list's
//! emptiness, counted pointers, growing arrays, the heap context scope, the reference of a node, a
//! rendered texture, one-word getters). [`extra`]: `NiObjectNET::GetExtraData` (`00a5bdd0`).
//! [`containers`]: the chained list, the arrays and the `NiTArray`s the forms and menus share.
//! [`string_maps`]: the hash maps' `SetAt`, the string map's hash and fill, and map destructors.
//! [`frame`]: the small callees the set-up, the culling walk and the scene's helpers called by
//! address each frame (a list position's step, getters, counted pointer stores, the culling
//! processes' destructors, the image space textures).
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays
//! registered at its exe address, so the vtables reach the typed version unchanged; a call into a
//! family is a `typed_call!`, and a virtual call is direct only when the slot holds the typed
//! function the game's classes put there ([`crate::slot_target`]).
//!
//! **Floats.** The pass runs on the main thread and, for the actors' animated scenes, on the AI
//! threads, so the family's row is [`Threads::Both`]. Its x87 code is native maths (ADR-0014's float
//! rule): the skinned bound's per-axis sums and the transform inverse's
//! reciprocal are each one operation of floats stored at once, so plain `f32` gives the exe's float
//! on either thread's word; the bound's radius, which the exe moves through the x87, is copied with
//! a signalling NaN quieted as the x87 does (one bit). The temporary nodes' expiry (`00c44ed0`)
//! is one subtraction of two floats stored at once at each step, so plain `f32` too. The trees'
//! timer, SpeedTree's distance and levels of detail and [`maths`] keep sums, products and quotients
//! on the x87 stack between stores: they go through engine-core's x87 steps, which round as the
//! running thread's control word does.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

use crate::culling::layout::{NiAVObject, NiNode};
use crate::speedtree::speedtreert::CSpeedTreeRT;
use tree_geometry::WindVertices;
use tree_manager::{BSTreeManager, ModelMap};
use tree_model::BSTreeModel;
use tree_node::BSTreeNode;

pub mod bsblastnode;
pub mod bsbound;
pub mod bsdamagestage1;
pub mod bsdebrisnode;
pub mod bsdecalpvextradata;
pub mod bsfurnituremarker;
pub mod bsninode;
pub mod bsrangenode;
pub mod bsreference;
pub mod bsscenegraph;
pub mod bsscissortrishape;
pub mod children;
pub mod classes;
pub mod clone_pool;
pub mod containers;
pub mod extra;
pub mod frame;
pub mod helpers;
pub mod master;
pub mod maths;
pub mod node;
pub mod passes;
pub mod properties;
pub mod queue;
pub mod skin;
pub mod speedtree;
pub mod string_maps;
pub mod tree_art;
pub mod tree_collision;
pub mod tree_contacts;
pub mod tree_geometry;
pub mod tree_init;
pub mod tree_manager;
pub mod tree_model;
pub mod tree_node;
pub mod tree_wind;
pub mod trees;
pub mod walk;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(19);

/// The members the scene lane's switched callers in other families (culling, dispatch, geometry,
/// lights, multibound, particles, set-up, scene node) call with `typed_call!`: the test files of those
/// families, which don't name this family, list them as going by address (`typed_dispatch`'s
/// `scene_helpers` and `scene_frame` Diffs run their direct branches).
pub const SWITCHED_CALLEES: &[u32] = &[
    // Batch 10: the maths and the shared helpers.
    0x004b_46a0,
    0x004b_3ae0,
    0x004b_3ab0,
    0x0076_b610,
    0x004f_9bf0,
    0x0056_c7f0,
    0x0055_9a40,
    0x0066_b0d0,
    0x00a7_b850,
    0x0049_5d50,
    0x00a8_9af0,
    0x0076_1540,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_4f70,
    0x004b_c320,
    0x0056_f930,
    0x00a5_bdd0,
    0x00b0_8af0,
    // Batch 11: the set-up's and the culling walk's small callees.
    0x0057_cbe0,
    0x0045_18e0,
    0x0047_6c90,
    0x0055_85e0,
    0x0089_1170,
    0x007d_6bb0,
    0x0071_0ab0,
    0x004d_c540,
    0x004a_0fd0,
    0x00c4_6270,
    0x00a6_93e0,
    0x004a_0f60,
    0x004d_ee10,
    0x004d_ee70,
    0x0071_2e60,
    0x00b6_b260,
    0x00ba_3770,
    0x00ba_37a0,
    0x00ba_39a0,
    0x00ba_3a00,
    0x00ba_3cb0,
    // The dispatch family calls these three: the camera stamp in the frustum test, the shared zero
    // vector, the save queue's flag compare.
    0x0082_5c00,
    0x0045_8b20,
    0x0082_2510,
];

/// `NV_TYPED=scene`. Proved by its differential tests (each planted mutant caught) and the
/// byte-identical recorded street run in both presets (on against `NV_TYPED=scene:off`), so on
/// unless `NV_TYPED` says otherwise.
pub static SCENE: Family = Family {
    name: "scene",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![
        entry!(0x00a5_9f90, walk::object_update_downward(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00b4_ded0, walk::fade_update_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00c1_ad90, walk::particles_update_downward(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00a5_9c60, walk::update(Ptr, u32)),
        // The other update passes and the controller helpers they ask.
        entry!(0x00a5_9d80, passes::object_transform_and_bounds(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_9fd0, passes::object_update_selected(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00a5_db30, passes::node_update_upward(Ptr)),
        entry!(0x00a5_e1f0, passes::node_update_rigid(Ptr<NiNode>, u32, u32)),
        entry!(0x00a5_e280, passes::node_update_controllers(Ptr<NiNode>, u32)),
        entry!(0x00a5_a030, passes::object_update_controllers(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_a0e0, passes::has_transform_controller(Ptr<NiAVObject>) -> bool),
        entry!(0x00a5_a110, passes::has_property_controller(Ptr<NiAVObject>) -> bool),
        entry!(0x00a5_c570, passes::get_controller(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_d7c0, passes::property_update(Ptr, u32)),
        entry!(0x00a7_da80, passes::billboard_update_selected(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a7_dae0, passes::billboard_update_downward(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a7_dab0, passes::billboard_update_rigid(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00b4_ea20, passes::fade_update_selected(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a5_9cc0, passes::pre_attach_update(Ptr<NiAVObject>, Ptr, Ptr)),
        entry!(0x00a5_9cf0, passes::post_attach_update(Ptr<NiAVObject>)),
        entry!(0x00a5_9d00, passes::attach_parent(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a8_6530, skin::skin_bound(Ptr, Ptr)),
        entry!(0x008b_42e0, skin::transform_inverse(Ptr, Ptr)),
        // The queued node updates main runs after the frame is shown.
        entry!(0x0055_2570, queue::run_queued()),
        entry!(0x0055_26b0, queue::waiting(Ptr) -> bool),
        entry!(0x0055_26d0, queue::set_waiting(Ptr, bool)),
        entry!(0x0055_26f0, queue::update_geometries(Ptr)),
        // BSMasterParticleSystem's passes and the child list they ask.
        entry!(0x00c5_eb90, master::child_has_active_particles(Ptr) -> bool),
        entry!(0x00c5_e080, master::clear_unreferenced_emitters(Ptr)),
        entry!(0x00c5_e350, master::update_downward(Ptr, Ptr, u32)),
        entry!(0x00c5_e3d0, master::update_selected(Ptr, Ptr, u32)),
        entry!(0x00c5_e450, master::update_rigid(Ptr, Ptr, u32)),
        entry!(0x00c5_de70, master::update_particle_system_list(Ptr)),
        entry!(0x00c5_e280, master::collect(Ptr, Ptr, Ptr)),
        entry!(0x00c5_dea0, master::mark_children(Ptr)),
        entry!(0x00c5_df00, master::counts(Ptr, Ptr)),
        entry!(0x00c5_e010, master::has_multi_target_emitter(Ptr) -> bool),
        entry!(0x00c5_ec10, master::array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x00c5_eb60, master::array_drop(Ptr)),
        entry!(0x00c5_eca0, master::array_delete(Ptr, u32) -> Ptr),
        entry!(0x00c5_db90, master::destruct(Ptr)),
        entry!(0x00c5_eb20, master::delete(Ptr, u32) -> Ptr),
        // The property passes and the property state.
        entry!(0x00a5_a040, properties::update_properties(Ptr)),
        entry!(0x00a5_a430, properties::pre_attach_update_properties(Ptr, Ptr)),
        entry!(0x00a5_a140, properties::object_properties_downward(Ptr, u32)),
        entry!(0x00a5_a170, properties::push_local_properties(Ptr, Ptr, bool, Ptr) -> Ptr),
        entry!(0x00a5_db60, properties::node_properties_downward(Ptr, u32)),
        entry!(0x00a5_e3a0, properties::node_properties_upward(Ptr, u32)),
        entry!(0x00a8_9ab0, properties::state_new(Ptr) -> Ptr),
        entry!(0x00a8_9960, properties::state_reset(Ptr)),
        entry!(0x00a8_9900, properties::state_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9810, properties::state_copy(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9890, properties::state_drop(Ptr)),
        // A node's children.
        entry!(0x00a5_ed10, children::attach_child(Ptr, u32, u32)),
        entry!(0x00a5_eb20, children::add_first_empty(Ptr, Ptr) -> u32),
        entry!(0x00a5_d8f0, children::detach_child(Ptr, u32)),
        entry!(0x00a5_d8a0, children::detach_child_at(Ptr, u32)),
        entry!(0x00a9_3ea0, children::set_at_dropping(Ptr, u32, u32)),
        entry!(0x00a5_e690, children::detach_child_at_out(Ptr, u32, u32)),
        entry!(0x00a5_e780, children::detach_child_out(Ptr, u32, u32)),
        entry!(0x00a5_ee30, children::set_at(Ptr, u32, u32, u32)),
        // Flags, bounds, names, classes, making and taking down.
        entry!(0x00a5_9db0, node::pre_attach_update_effects(Ptr, u32)),
        entry!(0x00a5_9dc0, node::set_bound(Ptr, Ptr)),
        entry!(0x00a5_a450, node::object_selective_flags(Ptr, Ptr, bool, Ptr)),
        entry!(0x00a5_e440, node::node_selective_flags(Ptr, u32, u32, u32)),
        entry!(0x00a5_9e20, node::object_by_name(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_e560, node::node_by_name(Ptr, u32) -> u32),
        entry!(0x00a5_a420, node::object_rtti(Ptr) -> Ptr),
        entry!(0x00a5_e9c0, node::node_rtti() -> Ptr),
        entry!(0x00a5_aa20, node::object_new(Ptr) -> Ptr),
        entry!(0x00a5_a390, node::object_drop(Ptr)),
        entry!(0x00a5_ecb0, node::node_new(Ptr, u32) -> Ptr),
        entry!(0x00a5_e930, node::node_drop(Ptr)),
        entry!(0x00a5_ece0, node::node_delete(Ptr, u32) -> Ptr),
        // The other classes' update slots: particle system, lights, multi-bound node, temporary nodes.
        entry!(0x00c1_add0, classes::particles_world_data(Ptr<NiAVObject>, u32)),
        entry!(0x00c1_af60, classes::particles_world_bound(Ptr<NiAVObject>)),
        entry!(0x00c1_af20, classes::particles_update_selected(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00c1_b020, classes::particles_selective_flags(Ptr<NiAVObject>, Ptr, Ptr, Ptr)),
        entry!(0x00c1_b5b0, classes::particles_rtti() -> Ptr),
        entry!(0x00a7_d7a0, classes::point_light_world_data(Ptr<NiAVObject>, u32)),
        entry!(0x00a7_5cb0, classes::directional_light_world_data(Ptr<NiAVObject>, u32)),
        entry!(0x00a9_4d90, classes::spot_light_world_data(Ptr<NiAVObject>, u32)),
        entry!(0x00c3_a5b0, classes::multi_bound_update_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00c3_a5e0, classes::multi_bound_update_upward(Ptr<NiNode>)),
        entry!(0x00c4_7250, classes::multi_bound_world_bound(Ptr<NiNode>)),
        entry!(0x00c4_7650, classes::multi_bound_rtti(Ptr) -> u32),
        entry!(0x00c4_4ed0, classes::remove_expired(Ptr<NiNode>, f32)),
        entry!(0x00c4_4e40, classes::temp_update_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00c4_4e70, classes::temp_update_selected(Ptr<NiNode>, u32, u32)),
        entry!(0x00c4_4ea0, classes::temp_update_rigid(Ptr<NiNode>, u32, u32)),
        entry!(0x00b4_e1d0, classes::fade_node_rtti(Ptr) -> u32),
        entry!(0x00a5_c000, node::set_controllers(Ptr, u32)),
        // BSNiNode: its constructor, clone and destructor, and the constructor that rebuilds it from
        // another node.
        entry!(0x00c5_f570, bsninode::construct(Ptr<NiNode>) -> Ptr),
        entry!(0x00c5_f5a0, bsninode::reparent_skin_instances(Ptr<NiNode>, Ptr, Ptr)),
        entry!(0x00c5_f680, bsninode::build_from_source(Ptr<NiNode>, Ptr, bool) -> Ptr),
        entry!(0x00c5_faa0, bsninode::destruct(Ptr<NiNode>)),
        entry!(0x00c5_fac0, bsninode::create_clone(Ptr<NiNode>, u32) -> Ptr),
        entry!(0x00c5_fb60, bsninode::copy_members(Ptr<NiNode>, Ptr<NiNode>, u32)),
        entry!(0x00c5_fb80, bsninode::name_with_suffix(Ptr, u32)),
        entry!(0x00c5_fc20, bsninode::scalar_deleting_destructor(Ptr<NiNode>, u32) -> Ptr),
        entry!(0x00c5_fc60, bsninode::get_rtti(Ptr<NiNode>) -> u32),
        // The SpeedTree trees' update: the node's passes, timer, setters and getters, the model's level of
        // detail, the manager's switches, the cull flag.
        entry!(0x0066_c070, trees::update_selected(Ptr<NiNode>, Ptr, u32)),
        entry!(0x0066_bf80, trees::update_downward(Ptr<NiNode>, Ptr, u32)),
        entry!(0x0066_ca50, trees::timer_fires(Ptr, f32) -> bool),
        entry!(0x0066_9a10, trees::model_update(Ptr, Ptr)),
        entry!(0x0066_9990, trees::model_branch_levels(Ptr) -> u16),
        entry!(0x0066_99d0, trees::model_leaf_levels(Ptr) -> u16),
        entry!(0x0066_bc40, trees::set_visibility_for_branches(Ptr, u8) -> bool),
        entry!(0x0066_bc90, trees::set_visibility_for_leaves(Ptr, u8) -> bool),
        entry!(0x0066_bce0, trees::set_visibility_for_billboards(Ptr, u8) -> bool),
        entry!(0x0066_bd30, trees::set_visibility_on_branch(Ptr, u16, u8) -> bool),
        entry!(0x0066_bdb0, trees::set_visibility_on_leaf(Ptr, u16, u8) -> bool),
        entry!(0x0066_be30, trees::set_visibility_on_billboard(Ptr, u8) -> bool),
        entry!(0x0066_b5c0, trees::branch_node(Ptr) -> u32),
        entry!(0x0066_b5e0, trees::leaf_node(Ptr) -> u32),
        entry!(0x0066_b600, trees::billboard_node(Ptr) -> u32),
        entry!(0x0066_b7d0, trees::branch_level(Ptr, u16) -> u32),
        entry!(0x0066_b840, trees::leaf_level(Ptr, u16) -> u32),
        entry!(0x0054_ee20, trees::trees_on() -> u8),
        entry!(0x0051_d740, trees::trees_setting() -> u8),
        entry!(0x0066_4840, trees::tree_manager(u8) -> Ptr),
        entry!(0x005b_9790, trees::leaves_visible() -> bool),
        entry!(0x0066_9fb0, trees::lod_forced() -> u8),
        entry!(0x0045_0f90, trees::set_app_culled(Ptr, u8)),
        entry!(0x0043_b370, trees::set_flag(Ptr, u8, u32)),
        entry!(0x0066_6020, trees::model_map_base_drop(Ptr)),
        // The tree model.
        entry!(0x0066_6910, tree_model::delete_speed_tree(Ptr, u32) -> Ptr),
        entry!(0x0066_6f00, tree_model::is_instance(Ptr<BSTreeModel>) -> bool),
        entry!(0x0066_7120, tree_model::delete_pointer_array(Ptr, u32) -> Ptr),
        entry!(0x0066_94e0, tree_model::construct_pointer(Ptr) -> Ptr),
        entry!(0x0066_98f0, tree_model::create_alpha_property() -> Ptr),
        entry!(0x0066_a630, tree_model::rigid_body(Ptr<BSTreeModel>) -> u32),
        entry!(0x0066_67d0, tree_model::delete(Ptr<BSTreeModel>, u32) -> Ptr<BSTreeModel>),
        entry!(0x0066_6800, tree_model::destruct(Ptr<BSTreeModel>)),
        entry!(0x0066_6940, tree_model::apply_base_object(Ptr<BSTreeModel>, Ptr)),
        entry!(0x0066_6f20, tree_model::forced_curve_scalar() -> f32),
        entry!(0x0066_6f40, tree_model::forced_branch_dimming() -> f32),
        entry!(0x0066_6f60, tree_model::forced_leaf_dimming() -> f32),
        entry!(0x0066_6f80, tree_model::forced_min_bud_angle() -> f32),
        entry!(0x0066_6fa0, tree_model::forced_max_bud_angle() -> f32),
        entry!(0x0066_6fc0, tree_model::clear(Ptr<BSTreeModel>)),
        entry!(0x0066_7190, tree_model::create_geometry(Ptr<BSTreeModel>, Ptr)),
        entry!(0x0066_7470, tree_geometry::create_branches(Ptr<BSTreeModel>)),
        entry!(0x0066_84d0, tree_geometry::set_wind_vertices(Ptr<WindVertices>, u32, u16)),
        entry!(0x0066_8500, tree_geometry::create_leaves(Ptr<BSTreeModel>, Ptr)),
        entry!(0x0066_94c0, tree_geometry::set_rustle_scale(Ptr, f32)),
        entry!(0x0066_9500, tree_geometry::create_billboard(Ptr<BSTreeModel>, Ptr)),
        entry!(0x0066_98d0, tree_geometry::shader_declaration(Ptr) -> u32),
        // The tree node, how it is made, and the collision of its leaves.
        entry!(0x0066_9fd0, tree_art::create_art(Ptr<BSTreeModel>, f32) -> Ptr),
        entry!(0x0066_b120, tree_node::construct(Ptr<BSTreeNode>, u32, u32) -> Ptr<BSTreeNode>),
        entry!(0x0066_b5b0, tree_node::rtti(Ptr) -> u32),
        entry!(0x0066_b620, tree_node::billboard(Ptr<BSTreeNode>) -> u32),
        entry!(0x0066_b660, tree_node::havok_flags() -> u32),
        entry!(0x0066_b680, tree_node::delete(Ptr<BSTreeNode>, u32) -> Ptr<BSTreeNode>),
        entry!(0x0066_b6c0, tree_node::destruct(Ptr<BSTreeNode>)),
        entry!(0x0066_b8b0, tree_node::add_branch_level(Ptr<BSTreeNode>, u16, u32) -> bool),
        entry!(0x0066_ba30, tree_node::add_leaf_level(Ptr<BSTreeNode>, u16, u32) -> bool),
        entry!(0x0066_bbb0, tree_node::set_billboard(Ptr<BSTreeNode>, u32)),
        entry!(0x0066_bec0, tree_node::set_billboard_property(Ptr<BSTreeNode>, u32) -> bool),
        entry!(0x0066_d880, tree_node::viewer_strings(Ptr<BSTreeNode>, u32)),
        entry!(0x0066_c160, tree_contacts::update(Ptr<BSTreeNode>, f32)),
        entry!(0x0066_c930, tree_contacts::normalize(Ptr)),
        entry!(0x0066_c9c0, tree_contacts::set_contact_point(Ptr, u32, u32, f32)),
        entry!(0x0066_ca00, tree_contacts::character_velocity(Ptr, u32)),
        entry!(0x0066_d7c0, tree_contacts::leaf_phantom(Ptr<BSTreeNode>) -> u32),
        entry!(0x0062_2430, tree_collision::transform_info_size(Ptr) -> u32),
        entry!(0x0066_b640, tree_collision::construct_collision_object(Ptr) -> Ptr),
        entry!(0x0066_cb40, tree_collision::make_havok_leaves(Ptr<BSTreeNode>, Ptr<CSpeedTreeRT>, f32)),
        entry!(0x0066_d3a0, tree_collision::construct_sp_collision_object(Ptr, u32) -> Ptr),
        entry!(0x0066_d3d0, tree_collision::construct_p_collision_object(Ptr, u32) -> Ptr),
        entry!(0x0066_d400, tree_collision::p_collision_object_rtti(Ptr) -> u32),
        entry!(0x0066_d410, tree_collision::destruct_p_collision_object(Ptr)),
        entry!(0x0066_d430, tree_collision::sp_collision_object_rtti(Ptr) -> u32),
        entry!(0x0066_d440, tree_collision::delete_sp_collision_object(Ptr, u32) -> Ptr),
        entry!(0x0066_d470, tree_collision::destruct_sp_collision_object(Ptr)),
        entry!(0x0066_d490, tree_collision::construct_multi_sphere(Ptr, u32) -> Ptr),
        entry!(0x0066_d510, tree_collision::multi_sphere_rtti(Ptr) -> u32),
        entry!(0x0066_d520, tree_collision::delete_multi_sphere(Ptr, u32) -> Ptr),
        entry!(0x0066_d550, tree_collision::construct_transform_info(Ptr) -> Ptr),
        entry!(0x0066_d590, tree_collision::construct_transform_shape(Ptr, u32) -> Ptr),
        entry!(0x0066_d610, tree_collision::transform_shape_rtti(Ptr) -> u32),
        entry!(0x0066_d620, tree_collision::delete_transform_shape(Ptr, u32) -> Ptr),
        entry!(0x0066_d650, tree_collision::construct_capsule_info(Ptr) -> Ptr),
        entry!(0x0066_d6a0, tree_collision::construct_capsule(Ptr, u32) -> Ptr),
        entry!(0x0066_d720, tree_collision::capsule_rtti(Ptr) -> u32),
        entry!(0x0066_d730, tree_collision::capsule_info_size(Ptr) -> u32),
        entry!(0x0066_d740, tree_collision::delete_capsule(Ptr, u32) -> Ptr),
        entry!(0x0066_d770, tree_collision::construct_spheres_info(Ptr) -> Ptr),
        entry!(0x0066_d7a0, tree_collision::destruct_spheres_info(Ptr)),
        entry!(0x0066_d9b0, tree_collision::push_vector(Ptr, u32) -> Ptr),
        entry!(0x0066_da50, tree_collision::destruct_vectors(Ptr)),
        // The tree manager and its settings.
        entry!(0x0066_5570, tree_manager::near_distance() -> f32),
        entry!(0x0066_55a0, tree_manager::near_distance_base() -> f32),
        entry!(0x0066_55c0, tree_manager::far_distance() -> f32),
        entry!(0x0066_55f0, tree_manager::far_distance_base() -> f32),
        entry!(0x0066_b0b0, tree_manager::tree_size_conversion() -> f32),
        // The tree manager itself, its model map, and how a model is made.
        entry!(0x0066_4440, tree_manager::construct(Ptr<BSTreeManager>) -> Ptr<BSTreeManager>),
        entry!(0x0066_4740, tree_manager::destruct(Ptr<BSTreeManager>)),
        entry!(0x0066_4820, tree_manager::set_shader_canopy_shadow(u32)),
        entry!(0x0066_4870, tree_manager::create(u8)),
        entry!(0x0066_4940, tree_manager::destroy()),
        entry!(0x0066_4990, tree_manager::delete(Ptr<BSTreeManager>, u32) -> Ptr<BSTreeManager>),
        entry!(0x0066_49c0, tree_manager::model_array(Ptr<BSTreeManager>, u32) -> u32),
        entry!(0x0066_4b50, tree_manager::model(Ptr<BSTreeManager>, u32, u32, u32)),
        entry!(0x0066_4cd0, tree_manager::clear_models(u8)),
        entry!(0x0066_4f50, tree_manager::create_tree(Ptr<BSTreeManager>, u32, u32) -> u32),
        entry!(0x0066_5610, tree_manager::canopy_shadow() -> u32),
        entry!(0x0066_5860, tree_manager::clear_canopy_shadow()),
        entry!(0x0066_5b80, tree_manager::add_background_loaded_tree(Ptr<BSTreeManager>, u32, u32)),
        entry!(0x0066_5be0, tree_manager::remove_background_loaded_tree(Ptr<BSTreeManager>, u32)),
        entry!(0x0066_5c50, tree_manager::construct_model_map(Ptr<ModelMap>, u32) -> Ptr<ModelMap>),
        entry!(0x0066_5c80, tree_manager::delete_model_map(Ptr<ModelMap>, u32) -> Ptr<ModelMap>),
        entry!(0x0066_5f50, tree_manager::construct_model_map_base(Ptr<ModelMap>, u32) -> Ptr<ModelMap>),
        entry!(0x0066_5fc0, tree_manager::destruct_model_map(Ptr<ModelMap>)),
        entry!(0x0066_6270, tree_manager::delete_model_map_base(Ptr<ModelMap>, u32) -> Ptr<ModelMap>),
        entry!(0x0066_4720, tree_wind::set_canopy_shadow_scale(u32)),
        entry!(0x0066_52e0, tree_wind::update(u32, u8)),
        entry!(0x0066_5520, tree_wind::set_canopy_shadow_grass(f32)),
        entry!(0x0066_58b0, tree_wind::update_wind(Ptr<BSTreeManager>)),
        entry!(0x0066_52c0, tree_init::set_initialized(Ptr<BSTreeModel>, u8)),
        entry!(0x0066_6650, tree_init::construct(Ptr<BSTreeModel>) -> Ptr<BSTreeModel>),
        entry!(0x0066_a650, tree_init::init_as_instance(Ptr<BSTreeModel>, Ptr<BSTreeModel>) -> bool),
        entry!(0x0066_ac40, tree_init::init_from_base(Ptr<BSTreeModel>, Ptr, u32) -> bool),
        // SpeedTree: the position, the level of detail, the level counts, the geometry record.
        entry!(0x00b0_65e0, speedtree::set_position(Ptr, f32, f32, f32)),
        entry!(0x00b0_8480, speedtree::set_lod_level(Ptr, f32)),
        entry!(0x00b0_8440, speedtree::get_lod_level(Ptr) -> f32),
        entry!(0x00b0_8200, speedtree::compute_lod_level(Ptr)),
        entry!(0x00b2_bd40, speedtree::compute_lod(Ptr) -> f32),
        entry!(0x00b0_4d40, speedtree::distance(Ptr, Ptr) -> f32),
        entry!(0x00b0_8530, speedtree::discrete_branch_lod_level(Ptr, f32) -> u16),
        entry!(0x00b0_86f0, speedtree::branch_lod_levels(Ptr) -> u16),
        entry!(0x00b0_8710, speedtree::leaf_lod_levels(Ptr) -> u16),
        entry!(0x00b0_51e0, speedtree::instance_parent(Ptr) -> Ptr),
        entry!(0x00b0_29f0, speedtree::geometry_new(Ptr) -> Ptr),
        entry!(0x00b0_2ac0, speedtree::geometry_drop(Ptr)),
        entry!(0x00b0_2b70, speedtree::indexed_new(Ptr) -> Ptr),
        entry!(0x00b0_2c90, speedtree::leaf_new(Ptr) -> Ptr),
        entry!(0x00b0_2dc0, speedtree::billboard_new(Ptr) -> Ptr),
        entry!(0x00b0_2e00, speedtree::billboard_drop(Ptr)),
        entry!(0x00b0_2d40, speedtree::leaf_drop(Ptr)),
        entry!(0x00b0_2c10, speedtree::indexed_drop(Ptr)),
        entry!(0x00bb_39e0, speedtree::set_leaf_angles(Ptr, u32, u32)),
        // SpeedTree's leaves: the discrete level, a level's record, the vertex program table.
        entry!(0x00b0_8610, speedtree::discrete_leaf_lod_level(Ptr, f32) -> u16),
        entry!(0x00b2_8e40, speedtree::leaf_lod_record(Ptr, Ptr, u16, u32, u32, u32)),
        entry!(0x00b2_7870, speedtree::vertex_program_table(Ptr, Ptr) -> u32),
        entry!(0x00b0_8af0, speedtree::leaf_billboard_table(Ptr, Ptr) -> u32),
        // The matrix and vector maths.
        entry!(0x004b_46a0, maths::inverse_into(Ptr, Ptr) -> bool),
        entry!(0x004b_45b0, maths::inverse(Ptr, Ptr) -> Ptr),
        entry!(0x004b_4600, maths::zero(Ptr)),
        entry!(0x004b_3ae0, maths::row_times(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004b_3ab0, maths::lerp(f32, f32, f32, f32, f32) -> f32),
        entry!(0x004b_5440, maths::distance_against(Ptr, Ptr, f32) -> i32),
        entry!(0x004b_5470, maths::length_against(Ptr, f32) -> i32),
        entry!(0x004b_9ba0, maths::map_first(Ptr) -> u32),
        // The shared helpers: list emptiness, counted pointers, growing arrays, the heap context scope,
        // the reference of a node, a rendered texture, the getters.
        entry!(0x0076_b610, helpers::word_8_is_zero(Ptr) -> bool),
        entry!(0x004f_9bf0, helpers::word_at_ac(Ptr) -> u32),
        entry!(0x0056_c7f0, helpers::held_at_2c(Ptr) -> u32),
        entry!(0x004b_6e70, helpers::held_at_13c(Ptr) -> u32),
        entry!(0x0055_9a40, helpers::pointer_copy(Ptr, Ptr) -> Ptr),
        entry!(0x0066_b0d0, helpers::pointer_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_b850, helpers::tri_list(Ptr) -> u32),
        entry!(0x00a7_b860, helpers::tri_shape_data_rtti() -> Ptr),
        entry!(0x0049_5d50, helpers::blend_interpolator_at(Ptr, u8) -> Ptr),
        entry!(0x00a8_9af0, helpers::nothing(Ptr, u32)),
        entry!(0x0043_8b90, helpers::array_is_full(Ptr) -> bool),
        entry!(0x009a_3910, helpers::array_next_capacity(Ptr) -> u32),
        entry!(0x0076_1540, helpers::array_add_slot(Ptr) -> u32),
        entry!(0x0040_4f50, helpers::heap_context() -> u32),
        entry!(0x0040_4f30, helpers::set_heap_context(u32)),
        entry!(0x0040_4f00, helpers::scope_start(Ptr, u32, u8, u32, u32)),
        entry!(0x0040_4eb0, helpers::scope_enter(Ptr, u32, u8, u32, u32) -> Ptr),
        entry!(0x0040_4f70, helpers::scope_restore(Ptr)),
        entry!(0x0040_4ee0, helpers::scope_leave(Ptr)),
        entry!(0x004b_c320, helpers::rendered_texture(Ptr, u32) -> u32),
        entry!(0x0056_f930, helpers::reference_for_3d(u32) -> u32),
        // NiObjectNET's extra data by name.
        entry!(0x00a5_bdd0, extra::get_extra_data(Ptr, Ptr) -> Ptr),
        // Batch 11: the set-up's and the culling walk's small by-address callees.
        entry!(0x0057_cbe0, frame::list_step(Ptr, Ptr) -> u32),
        entry!(0x0082_2510, frame::word_equals(Ptr, u32) -> u32),
        entry!(0x004a_4460, frame::list_is_empty(Ptr) -> bool),
        entry!(0x0045_18e0, frame::cell_has_water(Ptr) -> bool),
        entry!(0x0082_5c00, frame::word_at_14(Ptr) -> u32),
        entry!(0x0047_6c90, frame::word_at_f8(Ptr) -> u32),
        entry!(0x0055_85e0, frame::held_at_8(Ptr) -> u32),
        entry!(0x0089_1170, frame::member_at_20(Ptr) -> u32),
        entry!(0x007d_6bb0, frame::member_at_14(Ptr) -> Ptr),
        entry!(0x0071_0ab0, frame::float_at_670(Ptr) -> f32),
        entry!(0x0045_8b20, frame::zero_vector() -> Ptr),
        entry!(0x004d_c540, frame::assign_at_8(Ptr, Ptr)),
        entry!(0x004a_0fd0, frame::set_accumulator(Ptr, Ptr)),
        entry!(0x00c4_6270, frame::pointer_assign_from(Ptr, Ptr) -> Ptr),
        entry!(0x00a6_93e0, frame::culling_process_base(Ptr)),
        entry!(0x004a_0f60, frame::culling_process_destruct(Ptr)),
        entry!(0x006d_b720, frame::float_array_destruct(Ptr)),
        entry!(0x004d_ee10, frame::renderer_width(Ptr) -> u32),
        entry!(0x004d_ee70, frame::renderer_height(Ptr) -> u32),
        entry!(0x0071_2e60, frame::set_viewport(Ptr, Ptr)),
        entry!(0x00b6_b260, frame::render_target_group(Ptr) -> u32),
        entry!(0x00ba_3770, frame::rendered_texture_of(Ptr) -> u32),
        entry!(0x00ba_37a0, frame::set_texture(Ptr, u32)),
        entry!(0x00ba_39a0, frame::return_rendered_texture(Ptr)),
        entry!(0x00ba_3a00, frame::image_space_texture_destruct(Ptr)),
        entry!(0x00ba_3aa0, frame::texture_array_set_at(Ptr, u32, Ptr)),
        entry!(0x00ba_3cb0, frame::effect_set_texture(Ptr, u32, u32, u32)),
        // The container templates.
        entry!(0x0046_ffb0, containers::list_destruct(Ptr)),
        entry!(0x0047_0470, containers::list_clear(Ptr)),
        entry!(0x0047_02f0, containers::list_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_0440, containers::node_new(Ptr, Ptr) -> Ptr),
        entry!(0x0046_ffd0, containers::cell_array_destruct(Ptr)),
        entry!(0x0047_0070, containers::addon_node_array_destruct(Ptr)),
        entry!(0x0047_0110, containers::form_large_array_destruct(Ptr)),
        entry!(0x0047_0320, containers::cell_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_0350, containers::cell_primitive_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_0380, containers::addon_node_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_03b0, containers::addon_node_primitive_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_03e0, containers::form_large_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_0410, containers::form_large_primitive_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0047_04e0, containers::cell_array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x0047_0550, containers::addon_node_array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x004b_0260, containers::object_array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x0047_0040, containers::cell_primitive_array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x0047_00a0, containers::addon_node_primitive_array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x0047_0140, containers::words_add(Ptr, Ptr) -> u32),
        entry!(0x0048_6b80, containers::words_remove_at(Ptr, u32) -> u32),
        entry!(0x0047_05c0, containers::list_new_node(Ptr) -> u32),
        entry!(0x0047_00d0, containers::list_add_head(Ptr, Ptr)),
        entry!(0x0049_f1c0, containers::point_array_new(Ptr) -> Ptr),
        entry!(0x0049_f1f0, containers::point_array_destruct(Ptr)),
        entry!(0x004a_e700, containers::proxy_field(Ptr) -> u32),
        entry!(0x004a_e6c0, containers::proxy_word(Ptr) -> u32),
        entry!(0x004a_e6a0, containers::proxy_list_count(Ptr) -> u32),
        entry!(0x004b_0460, containers::pointer_equals(Ptr, Ptr) -> bool),
        entry!(0x004b_02d0, containers::object_array_set_at_grow(Ptr, u32, Ptr) -> u32),
        entry!(0x004b_0310, containers::object_array_set_at(Ptr, u32, Ptr)),
        // The hash maps.
        entry!(0x0047_0200, string_maps::set_at(Ptr, u32, u32)),
        entry!(0x0048_6df0, string_maps::key_to_hash_index(Ptr, u32) -> u32),
        entry!(0x0048_6ae0, string_maps::set_value(Ptr, u32, u32, u32)),
        entry!(0x0048_6c80, string_maps::string_map_destruct_outer(Ptr)),
        entry!(0x0048_6ca0, string_maps::string_map_destruct(Ptr)),
        entry!(0x0048_6d60, string_maps::form_map_destruct(Ptr)),
        entry!(0x0048_6dc0, string_maps::form_map_base_destruct(Ptr)),
        entry!(0x004a_9850, string_maps::texture_map_destruct(Ptr)),
        entry!(0x004a_98b0, string_maps::texture_map_base_destruct(Ptr)),
        entry!(0x004a_99d0, string_maps::cell_map_base_destruct(Ptr)),
        entry!(0x004b_0910, clone_pool::make_clones(Ptr, Ptr, u32)),
        entry!(0x004b_0c80, clone_pool::construct(Ptr) -> Ptr),
    ];
    functions.extend(bsfurnituremarker::registrations());
    functions.extend(bsrangenode::registrations());
    functions.extend(bsreference::registrations());
    functions.extend(bsscenegraph::registrations());
    functions.extend(bsscissortrishape::registrations());
    functions.extend(bsblastnode::registrations());
    functions.extend(bsbound::registrations());
    functions.extend(bsdamagestage1::registrations());
    functions.extend(bsdebrisnode::registrations());
    functions.extend(bsdecalpvextradata::registrations());
    functions
}
