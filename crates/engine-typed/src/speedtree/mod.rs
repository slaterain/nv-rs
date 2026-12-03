//! The SpeedTree family: SpeedTreeRT, the tree library the game builds its trees' geometry with
//! (`crates/engine-speedtree`), native.
//!
//! **Threads.** A tree's geometry is computed when its model is made (`CSpeedTreeRT::Compute`,
//! `00b044a0`, from `BSTreeModel::InitFromBase`, `0066ac40`), and that runs from the loaders'
//! queued tree model (`QueuedTreeModel::Run`, `0043da00`, on the task threads) and from the tree
//! form's own load (`0050f810`, on main): [`Threads::Both`]. **Floats.** Each x87 step is computed
//! at the running thread's precision, 24 bits on main and 53 bits on the others, and stored as a
//! float where the exe stores one: through engine-core's x87 helpers (`x87_add`, `x87_mul`, ...,
//! which also keep the x87's choice of NaN and its double operands exact) or
//! `crate::native::Real`. A float the exe copies through the x87 (`FLD`, `FSTP`) is quieted as the
//! x87 quiets it.
//!
//! - [`branch`]: the Xbox PDB unit `SpeedTree/branch`, the branch builder (`CIdvBranch::Compute` and what it
//!   calls: the vertices, rings, normals, flares, buds and leaves), the `CVec3` and `CRotTransform`
//!   maths and the unit's `std::vector` code.
//! - [`indexedgeometry`]: the Xbox PDB unit `SpeedTree/indexedgeometry`, the geometry the branches fill: its
//!   detail levels and strips, the per-vertex arrays and the wind effect.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod branch;
pub mod frond_a;
pub mod frond_b;
pub mod frond_c;
pub mod indexedgeometry;
pub mod speedtreert_a;
pub mod speedtreert_b;
pub mod speedtreert_c;
pub mod speedtreert_d;
pub mod speedtreert_e;
pub mod speedtreert_f;
pub mod speedtreert_g;
pub mod speedtreert_h;
pub mod speedtreert_i;
pub mod speedtreert_j;
pub mod speedtreert_k;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(50);

/// `NV_TYPED=speedtree:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static SPEEDTREE: Family = Family {
    name: "speedtree",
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
        // the Xbox PDB unit `SpeedTree/branch`: CVec3 and CRotTransform maths.
        entry!(0x00b1_2720, branch::angle_between(Ptr, Ptr) -> f32),
        entry!(0x00b1_2790, branch::normalize(Ptr)),
        entry!(0x00b1_2810, branch::cross(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2890, branch::vector_times_matrix(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2940, branch::matrix_product(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2af0, branch::identity(Ptr) -> Ptr),
        entry!(0x00b1_2b50, branch::matrix_times_vector(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2c00, branch::rotate_yz(Ptr, f32, f32)),
        entry!(0x00b1_2d50, branch::rotate_axis(Ptr, f32, f32, f32, f32)),
        entry!(0x00b1_2ec0, branch::rotate_axis_from_identity(Ptr, f32, f32, f32, f32)),
        entry!(0x00b1_3000, branch::interpolate(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00b1_3040, branch::difference_of(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_34d0, branch::rotate_y(Ptr, f32)),
        entry!(0x00b1_4230, branch::fast_length(Ptr) -> f32),
        // CIdvBranch.
        entry!(0x00b1_0dc0, branch::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00b1_0e90, branch::destruct(Ptr)),
        entry!(0x00b1_1050, branch::compute(Ptr, i32, f32, i32, Ptr, f32, f32, Ptr, Ptr, Ptr, Ptr, f32, i32, f32)),
        entry!(0x00b1_30a0, branch::vertex_construct(Ptr) -> Ptr),
        entry!(0x00b1_3100, branch::compute_bud(Ptr, Ptr, f32, u32, Ptr, f32, Ptr, Ptr, Ptr, f32, i32)),
        entry!(0x00b1_35a0, branch::build_strips(Ptr, u16, Ptr)),
        entry!(0x00b1_3820, branch::collect_branches(Ptr, Ptr)),
        entry!(0x00b1_3970, branch::parse_branch_parameter(Ptr) -> Ptr),
        entry!(0x00b1_3a40, branch::build_blossom_vectors(Ptr)),
        entry!(0x00b1_3b50, branch::is_blossom(Ptr, Ptr, f32) -> bool),
        entry!(0x00b1_3c10, branch::make_leaf(Ptr, Ptr, f32, Ptr, Ptr, Ptr, f32, i32, Ptr)),
        entry!(0x00b1_4280, branch::leaf_is_clear(Ptr, Ptr, u32, Ptr) -> bool),
        entry!(0x00b1_4450, branch::emit_ring(Ptr, Ptr, f32, f32, i32, Ptr, Ptr, f32, u32, f32, i32)),
        entry!(0x00b1_4980, branch::flare_influence(Ptr, f32, f32) -> f32),
        entry!(0x00b1_4ae0, branch::wind_at_marker(Ptr, i32, f32, f32) -> f32),
        entry!(0x00b1_4b10, branch::wind_blend(Ptr, f32, f32) -> f32),
        entry!(0x00b1_4b40, branch::compute_volume(Ptr)),
        entry!(0x00b1_4be0, branch::fill_branch(Ptr, Ptr, f32)),
        entry!(0x00b1_4ca0, branch::build_flares(Ptr, Ptr)),
        entry!(0x00b1_4e90, branch::random_between(f32, f32) -> f32),
        entry!(0x00b1_4ed0, branch::emit_normals(Ptr, Ptr, u16)),
        entry!(0x00b1_5110, branch::blended_percent(Ptr) -> f32),
        // The std::vector code of the branch unit.
        entry!(0x00b1_38c0, branch::whole_int_range(Ptr) -> u32),
        entry!(0x00b1_5170, branch::byte_vector_at(Ptr, u32) -> u32),
        entry!(0x00b1_51a0, branch::destroy_vector(Ptr)),
        entry!(0x00b1_5210, branch::destroy_flare_vector(Ptr)),
        entry!(0x00b1_5280, branch::push_flare(Ptr, Ptr)),
        entry!(0x00b1_5390, branch::push_int(Ptr, Ptr)),
        entry!(0x00b1_54d0, branch::insert_flare(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00b1_5600, branch::clear_flares(Ptr)),
        entry!(0x00b1_6950, branch::int_range(u32, u32, u32, u32, u8) -> u32),
        entry!(0x00b3_2350, branch::clear_ints(Ptr)),
        // the Xbox PDB unit `SpeedTree/indexedgeometry`.
        entry!(0x00b2_fb30, indexedgeometry::set_num_lod_levels(Ptr, u16)),
        entry!(0x00b2_fc50, indexedgeometry::transform_coords(Ptr, Ptr)),
        entry!(0x00b2_fdc0, indexedgeometry::add_strip(Ptr, u16, u32, u16)),
        entry!(0x00b3_0020, indexedgeometry::add_color(Ptr, Ptr)),
        entry!(0x00b3_0060, indexedgeometry::pack_color(Ptr, Ptr) -> u32),
        entry!(0x00b3_00c0, indexedgeometry::add_position(Ptr, Ptr)),
        entry!(0x00b3_0190, indexedgeometry::add_normal(Ptr, Ptr)),
        entry!(0x00b3_01f0, indexedgeometry::add_tex_coords(Ptr, Ptr, i16)),
        entry!(0x00b3_04f0, indexedgeometry::add_tex_coord1(Ptr, Ptr)),
        entry!(0x00b3_0560, indexedgeometry::add_wind(Ptr, f32, u8)),
        entry!(0x00b3_05f0, indexedgeometry::add_tangent(Ptr, Ptr)),
        entry!(0x00b3_0660, indexedgeometry::add_binormal(Ptr, Ptr)),
        entry!(0x00b3_06d0, indexedgeometry::reset_strip_counter(Ptr, u16)),
        entry!(0x00b3_0730, indexedgeometry::first_strip(Ptr, u16) -> Ptr),
        entry!(0x00b3_0800, indexedgeometry::compute_wind_effect(Ptr, u16) -> bool),
        entry!(0x00b3_1020, indexedgeometry::original_coords(Ptr, u32) -> Ptr),
        entry!(0x00b3_2210, indexedgeometry::push_color(Ptr, Ptr)),
        // the tree object's accessors and the indexed-geometry front/strip getters.
        entry!(0x00b0_8c80, speedtreert_c::get_bounding_box(Ptr, u32)),
        entry!(0x00b0_8cc0, speedtreert_c::compute_leaf_static_lighting(Ptr)),
        entry!(0x00b0_96a0, speedtreert_c::construct_parse_error(Ptr, Ptr) -> Ptr),
        entry!(0x00b0_9780, speedtreert_c::parse_error_destruct(Ptr)),
        entry!(0x00b0_97b0, speedtreert_c::parse_error_copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00b0_9f70, speedtreert_c::string_destruct(Ptr)),
        entry!(0x00b0_a260, speedtreert_c::collision_object_count(Ptr) -> i32),
        entry!(0x00b0_a2a0, speedtreert_c::get_collision_object(Ptr, u32, u32, u32, u32)),
        entry!(0x00b0_a7a0, speedtreert_c::delete_frond_geometry(Ptr)),
        entry!(0x00b0_a9a0, speedtreert_c::strip_count(Ptr, i16) -> u16),
        entry!(0x00b0_aa20, speedtreert_c::first_strip_length(Ptr, i16) -> u32),
        entry!(0x00b0_ab20, speedtreert_c::get_geometry(Ptr, u32, u32, u16, u16, u16)),
        entry!(0x00b0_b1d0, speedtreert_c::get_branch_geometry(Ptr, u32, i16)),
        entry!(0x00b0_b4b0, speedtreert_c::first_color(Ptr) -> u32),
        entry!(0x00b0_b530, speedtreert_c::first_coord(Ptr) -> u32),
        entry!(0x00b0_b5b0, speedtreert_c::first_normal(Ptr) -> u32),
        entry!(0x00b0_b630, speedtreert_c::first_binormal(Ptr) -> u32),
        entry!(0x00b0_b6b0, speedtreert_c::first_tangent(Ptr) -> u32),
        entry!(0x00b0_b730, speedtreert_c::first_tex_coord(Ptr) -> u32),
        entry!(0x00b0_b7b0, speedtreert_c::first_tex_coord1(Ptr) -> u32),
        // `CSpeedTreeRT` of the Xbox PDB unit `SpeedTree/speedtreert`.
        entry!(0x00b0_7490, speedtreert_b::store_engine_cc(Ptr, f32)),
        entry!(0x00b0_74c0, speedtreert_b::store_engine_d0(Ptr, f32)),
        entry!(0x00b0_74f0, speedtreert_b::leaf_wind_method(Ptr) -> u32),
        entry!(0x00b0_7510, speedtreert_b::set_leaf_wind_method(Ptr, u32)),
        entry!(0x00b0_76c0, speedtreert_b::branch_wind_method(Ptr) -> u32),
        entry!(0x00b0_76e0, speedtreert_b::set_branch_wind_method(Ptr, u32)),
        entry!(0x00b0_78e0, speedtreert_b::frond_wind_method(Ptr) -> u32),
        entry!(0x00b0_7900, speedtreert_b::set_frond_wind_method(Ptr, u32)),
        entry!(0x00b0_7db0, speedtreert_b::set_num_wind_matrices(u16)),
        entry!(0x00b0_7f20, speedtreert_b::resize_wind_matrices(Ptr, u16)),
        entry!(0x00b0_8050, speedtreert_b::set_local_matrices(Ptr, u32, u32)),
        entry!(0x00b0_84f0, speedtreert_b::set_discrete_leaf_flag(u32)),
        entry!(0x00b0_8500, speedtreert_b::set_two_engine_floats(Ptr, f32, f32)),
        entry!(0x00b0_85a0, speedtreert_b::discrete_frond_lod_level(Ptr, f32) -> u16),
        entry!(0x00b0_8730, speedtreert_b::frond_lod_levels(Ptr) -> u16),
        entry!(0x00b0_8750, speedtreert_b::clear_branch_colors(Ptr)),
        entry!(0x00b0_8780, speedtreert_b::clear_branch_wind(Ptr)),
        entry!(0x00b0_88b0, speedtreert_b::update_leaf_geometry(Ptr)),
        entry!(0x00b0_88d0, speedtreert_b::delete_branch_geometry(Ptr)),
        // the Xbox PDB unit `SpeedTree/speedtreert`, first group.
        entry!(0x00b0_5000, speedtreert_a::vector_times_matrix_4x4(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b0_50d0, speedtreert_a::destroy_embedded_tex_coords(Ptr)),
        entry!(0x00b0_5130, speedtreert_a::construct_embedded_tex_coords(Ptr) -> Ptr),
        entry!(0x00b0_5210, speedtreert_a::make_instance(Ptr) -> Ptr),
        entry!(0x00b0_6180, speedtreert_a::parse_bool(Ptr) -> bool),
        entry!(0x00b0_6260, speedtreert_a::set_size_outputs(Ptr, u32, u32)),
        entry!(0x00b0_6280, speedtreert_a::set_tree_size(Ptr, f32, f32)),
        entry!(0x00b0_6440, speedtreert_a::branch_wind_level(Ptr) -> u32),
        entry!(0x00b0_6660, speedtreert_a::set_branch_lighting_method(Ptr, u32)),
        entry!(0x00b0_6810, speedtreert_a::set_leaf_lighting_method(Ptr, u32)),
        entry!(0x00b0_69c0, speedtreert_a::set_frond_lighting_method(Ptr, u32)),
        entry!(0x00b0_6b70, speedtreert_a::get_camera(u32, u32)),
        entry!(0x00b0_7060, speedtreert_a::set_time(f32)),
        entry!(0x00b0_71c0, speedtreert_a::set_rocking_leaves(Ptr, u8)),
        entry!(0x00b0_71f0, speedtreert_a::set_num_leaf_rocking_groups(Ptr, u32)),
        entry!(0x00b0_7390, speedtreert_a::set_engine_float_9c(Ptr, f32)),
        entry!(0x00b0_73c0, speedtreert_a::set_engine_float_98(Ptr, f32)),
        entry!(0x00b0_73f0, speedtreert_a::trunk_width(Ptr) -> f32),
        entry!(0x00b0_7440, speedtreert_a::trunk_length(Ptr) -> f32),
        // the Xbox PDB unit `SpeedTree/speedtreert`.
        entry!(0x00b0_b830, speedtreert_d::wind_weights(Ptr) -> u32),
        entry!(0x00b0_c470, speedtreert_d::azimuth(Ptr) -> f32),
        entry!(0x00b0_c780, speedtreert_d::fill_billboard_vertices(Ptr, f32, f32) -> Ptr),
        entry!(0x00b0_cb10, speedtreert_d::leaf_lod_size_factors(Ptr) -> u32),
        entry!(0x00b0_cd40, speedtreert_d::parse_projected_shadow(Ptr, Ptr)),
        entry!(0x00b0_cdd0, speedtreert_d::compute_self_shadow_tex_coords(Ptr)),
        entry!(0x00b0_cf90, speedtreert_d::vec3_add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b0_cff0, speedtreert_d::vec3_scale(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00b0_d040, speedtreert_d::texture_names(Ptr, u32)),
        entry!(0x00b0_d490, speedtreert_d::frond_texture_name(Ptr, u32) -> u32),
        entry!(0x00b0_d5f0, speedtreert_d::horizontal_billboard_corners(Ptr)),
        entry!(0x00b0_d500, speedtreert_d::parse_user_data(Ptr, Ptr)),
        entry!(0x00b0_d7c0, speedtreert_d::copy_string(u32) -> u32),
        entry!(0x00b0_dc10, speedtreert_d::clear_vector(Ptr)),
        entry!(0x00b0_dfb0, speedtreert_d::construct_shape_vector(Ptr) -> Ptr),
        entry!(0x00b0_e090, speedtreert_d::push_shape(Ptr, Ptr)),
        entry!(0x00b0_eb30, speedtreert_d::shape_iterator_next(Ptr) -> Ptr),
        entry!(0x00b0_ebb0, speedtreert_d::shape_iterator_deref(Ptr) -> u32),
        entry!(0x00b0_ec20, speedtreert_d::word_iterator_next(Ptr) -> Ptr),
        // the tree's transient data release and `SetError`.
        entry!(0x00b0_87d0, speedtreert_g::free_transient_data(Ptr)),
        entry!(0x00b0_9270, speedtreert_g::set_error(u32)),
        // the Xbox PDB unit `SpeedTree/speedtreert`, fifth group.
        entry!(0x00b0_6c10, speedtreert_e::set_camera(u32, u32)),
        entry!(0x00b0_4db0, speedtreert_e::transform_collision_shapes(Ptr, Ptr)),
        entry!(0x00b0_7b00, speedtreert_e::set_wind_strength(Ptr, f32, f32, f32) -> f32),
        entry!(0x00b0_9730, speedtreert_e::parse_error_deleting_destruct(Ptr, u32) -> Ptr),
        entry!(0x00b0_b920, speedtreert_e::get_frond_geometry(Ptr, u32, i16)),
        entry!(0x00b0_36d0, speedtreert_h::instance_constructor(Ptr, Ptr) -> Ptr),
        entry!(0x00b0_bc00, speedtreert_h::leaf_geometry(Ptr, u32, i16)),
        entry!(0x00b0_b8b0, speedtreert_f::wind_matrix_indices(Ptr) -> u32),
        entry!(0x00b0_c8d0, speedtreert_f::get_transition_values(f32, u32, f32, f32, f32, f32, u32, u32, u32, u32)),
        entry!(0x00b0_c4f0, speedtreert_f::billboard_geometry(Ptr, u32)),
        entry!(0x00b0_c050, speedtreert_f::billboard_geometry_360(Ptr, u32, u32)),
        entry!(0x00b0_ad00, speedtreert_f::leaf_geometry_for_lod(Ptr, u32, f32)),
        // the Xbox PDB unit `SpeedTree/frondengine`, first group.
        entry!(0x00b1_8300, frond_a::level(Ptr) -> u32),
        entry!(0x00b1_8320, frond_a::enabled(Ptr) -> u8),
        entry!(0x00b1_de20, frond_a::clear_guide_vector(Ptr)),
        entry!(0x00b1_e2f0, frond_a::clear_texture_vector(Ptr)),
        // the frond engine's `std::vector` code and the `CVec3` store.
        entry!(0x00b1_add0, frond_c::vec3_store(Ptr, f32, f32, f32)),
        entry!(0x00b1_e1e0, frond_c::push_texture(Ptr, Ptr)),
        entry!(0x00b1_e640, frond_c::push_float_vector(Ptr, Ptr)),
        entry!(0x00b1_d980, frond_b::push_vertex(Ptr, Ptr)),
        entry!(0x00b1_db00, frond_b::element_at(Ptr, u32) -> Ptr),
        entry!(0x00b1_db40, frond_b::push_guide(Ptr, Ptr)),
        entry!(0x00b1_df80, frond_b::push_guide_lod(Ptr, Ptr)),
        entry!(0x00b0_53e0, speedtreert_i::delete_transient_data(Ptr)),
        entry!(0x00b0_5420, speedtreert_i::load_tree(Ptr, u32) -> u8),
        entry!(0x00b0_8ec0, speedtreert_i::notify_all_trees_of_event(i32)),
        entry!(0x00b0_44a0, speedtreert_j::compute(Ptr, Ptr, u32, bool) -> u8),
        entry!(0x00b0_6090, speedtreert_j::construct_memory_access(Ptr, u32, i32) -> Ptr),
        entry!(0x00b0_61e0, speedtreert_j::destruct_memory_access(Ptr)),
        entry!(0x00b0_59e0, speedtreert_j::load_tree_from_memory(Ptr, u32, u32) -> u8),
        // the tree file's lod, wind, embedded texture, composite-map and collision chunks, the
        // parse-error constructor, the by-value string constructor and `NoPath`.
        entry!(0x00b0_92a0, speedtreert_k::parse_lod_info(Ptr, Ptr)),
        entry!(0x00b0_9480, speedtreert_k::parse_error_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00b0_97e0, speedtreert_k::parse_wind_info(Ptr, Ptr)),
        entry!(0x00b0_9960, speedtreert_k::parse_embedded_tex_coords(Ptr, Ptr)),
        entry!(0x00b0_9ef0, speedtreert_k::string_construct_by_value(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00b0_9f90, speedtreert_k::filename_no_path(Ptr, Ptr) -> Ptr),
        entry!(0x00b0_a490, speedtreert_k::parse_collision_objects(Ptr, Ptr)),
        entry!(0x00b0_d810, speedtreert_k::parse_composite_map(Ptr, Ptr)),
    ]
}
