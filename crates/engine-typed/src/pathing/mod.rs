//! The pathing family (F4 of the migration plan, stage 1): the code the AI threads run most. The
//! census (measure/typed/t3, `threads.tsv`) puts the navmesh search on the tasklet threads 2 to 7
//! (start `00b023f0`) and the AI threads 17 and 18, with a little on the main thread: the navmesh's
//! triangle, vertex and edge getters, the matching edge across meshes, the triangle under a point and
//! its height, the search's node keys, goal test and arrays, the point-of-view search's angles, arcs
//! and sphere tangents, the pathing locations, and the point helpers all of them call.
//!
//! Stage 1: the objects stay in guest memory where the game made them and are read through their
//! [`layout`]. Each function stays registered at its exe address; a call by address inside the family
//! is a `typed_call!`.
//!
//! **Floats.** Every function here runs on the main thread and on other threads, so the family's row
//! is [`Threads::Both`] and its maths is native (ADR-0014's float rule), without the x87 helpers: a
//! function whose float results are each one operation on two floats (a difference, a sum, a scale,
//! a quotient, a root), stored, computes in plain `f32` on every thread, which is the same float the
//! exe stores at either precision. A function with longer chains (a sum of products, a product
//! compared before it is stored) is written once over [`Real`](crate::native::Real) and runs as `f32`
//! on the main thread (its 24-bit precision rounds every step to a float, as the exe's code does
//! there) or as `f64` on the AI threads (53 bits: each step a double, only the exe's float stores
//! rounding to a float), chosen once per call from the thread's control word. The operations keep
//! the exe's order. A comparison is written as the branch the exe's `FCOM` and flag test take, so
//! unordered operands (a NaN) take the exe's branch; a comparison with one of the exe's doubles
//! compares the value as a double, as `FCOM m64` does. Floats the exe only moves through the x87
//! stack are copied plain (a signalling NaN is not quieted on the way: the game can't see it).
//! Integers and logic are exact.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn, Engine};

use crate::culling::layout::NiPoint3;
use crate::native::Real;
use engine_core::ptr::{Field, Ptr};
use layout::{
    AStarQueue, AStarSearch, Arc, Counter, CutterEdge, EdgeLocation, EdgePair, MeshEdge, NavMesh,
    NavMeshGrid, NavMeshInfo, NavMeshPortal, NavMeshTriangle, PathingLocation, PathingRequestCover,
    PathingRequestLOS, PathingRequestSafeStraightLine, Point2, SearchLocation, SimpleArray,
    SortNode, Sphere,
};
use navmesh_bounds::NavMeshBounds;

pub mod area_point_test;
pub mod array_destructors;
pub mod avoid_node;
pub mod builder_accessors;
pub mod builder_nodes;
pub mod builder_run;
pub mod cover_request;
pub mod layout;
pub mod location;
pub mod los;
pub mod los_grid;
pub mod los_map;
pub mod los_request;
pub mod manager_events;
pub mod manager_messages;
pub mod manager_result;
pub mod manager_state;
pub mod max_cost;
pub mod mesh_util;
pub mod message_queue;
pub mod navmesh;
pub mod navmesh_arrays;
pub mod navmesh_bounds;
pub mod navmesh_misc;
pub mod navmesh_records;
pub mod ni_pointer_map;
pub mod obstacle;
pub mod obstacle_build;
pub mod obstacle_containers;
pub mod obstacle_data;
pub mod obstacle_debug;
pub mod obstacle_geometry;
pub mod obstacle_listener_ctors;
pub mod obstacle_listeners;
pub mod obstacle_manager;
pub mod obstacle_manager_life;
pub mod obstacle_ops;
pub mod obstacle_portals;
pub mod obstacle_queues;
pub mod obstacle_update;
pub mod path_arrays;
pub mod path_holders;
pub mod pathfind;
pub mod pathfind_accessors;
pub mod pause_control;
pub mod point;
pub mod portal_edge_swap;
pub mod pov;
pub mod pov_arrays;
pub mod pov_search;
pub mod pov_search_misc;
pub mod queue;
pub mod ray_arrays;
pub mod ray_build;
pub mod ray_lookup;
pub mod ray_query;
pub mod request;
pub mod request_scan;
pub mod routing;
pub mod scrap_records;
pub mod search;
pub mod search_variants;
pub mod smoother_arrays;
pub mod smoother_pov;
pub mod static_queue;
pub mod storage;
pub mod task_data;
pub mod task_group;
pub mod task_messages;
pub mod triangle;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(7);

/// `NV_TYPED=pathing`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `pathing:off`).
pub static PATHING: Family = Family {
    name: "pathing",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The float `FLT_MAX` at `01016970`.
pub(crate) const FLOAT_MAX: u32 = 0x0101_6970;

/// The low word of a 64-bit integer (what the exe reads back after `FISTP qword`).
#[inline(always)]
pub(crate) fn low_word(v: i64) -> u32 {
    let b = v.to_le_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// A float in the exe's data.
#[inline(always)]
pub(crate) fn float_global(e: &Engine, addr: u32) -> f32 {
    f32::from_bits(e.global::<u32>(addr))
}

/// A `double` in the exe's data.
#[inline(always)]
pub(crate) fn double_global(e: &Engine, addr: u32) -> f64 {
    f64::from_bits(e.global::<u64>(addr))
}

/// A float field loaded as `R` (`FLD dword`, or a memory operand).
#[inline(always)]
pub(crate) fn get<R: Real, S>(e: &Engine, p: Ptr<S>, f: Field<S, f32>) -> R {
    R::load(e.get(p, f).to_bits())
}

/// A float as `R`.
#[inline(always)]
pub(crate) fn real<R: Real>(v: f32) -> R {
    R::load(v.to_bits())
}

/// `FSTP dword`: `R` rounded to a float.
#[inline(always)]
pub(crate) fn float<R: Real>(v: R) -> f32 {
    f32::from_bits(v.store())
}

/// Copies a point's three floats as words (`MOV`, never through the x87 stack).
#[inline(always)]
pub(crate) fn copy_point(e: &mut Engine, from: Ptr<NiPoint3>, to: Ptr<NiPoint3>) {
    for f in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let v = e.get(from, f);
        e.set(to, f, v);
    }
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_9f60, task_data::request_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_9f90, task_data::ray_cast_path_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_b200, routing::enqueue(Ptr, u32, u8) -> bool),
        entry!(0x006e_bbd0, routing::enqueue_from_owner(Ptr, u32, u8) -> bool),
        // Point helpers.
        entry!(0x006a_b360, point::member_b4(Ptr) -> Ptr),
        entry!(0x006a_b380, point::copy_member_point(Ptr, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0043_9ef0, point::subtract(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0043_9e90, point::add(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x004a_3760, point::scaled(Ptr<NiPoint3>, f32, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0043_9180, point::scale_by(Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
        entry!(0x0063_c8a0, point::add_to(Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0059_5c80, point::length_xy_squared(Ptr<NiPoint3>) -> f32),
        entry!(0x004a_7290, point::length_squared(Ptr<NiPoint3>) -> f32),
        entry!(0x0045_7990, point::length(Ptr<NiPoint3>) -> f32),
        entry!(0x0058_9850, point::length_2d(Ptr<Point2>) -> f32),
        entry!(0x0040_8840, point::abs(f32) -> f32),
        entry!(0x0040_19b0, point::root(f32) -> f32),
        entry!(0x0045_79e0, point::root_of(f32) -> f32),
        entry!(0x0040_19d0, point::root_rounded(f32) -> f32),
        entry!(0x004a_0bd0, point::negated(Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0069_e0c0, point::on_circle(Ptr<Point2>, Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
        // The navmesh.
        entry!(0x0055_82f0, navmesh::triangle(Ptr<NavMesh>, u16) -> Ptr<NavMeshTriangle>),
        entry!(0x0069_2870, navmesh::portal_new(Ptr<NavMeshPortal>) -> Ptr<NavMeshPortal>),
        entry!(0x0069_2940, navmesh::delete_from_secondary_base(Ptr, u32) -> Ptr),
        entry!(0x0055_8dd0, navmesh::triangle_at(Ptr<SimpleArray>, u32) -> Ptr<NavMeshTriangle>),
        entry!(0x0055_82d0, navmesh::vertex(Ptr<NavMeshTriangle>, u32) -> u16),
        entry!(0x0069_5370, navmesh::edge_info_count(Ptr<NavMesh>) -> u32),
        entry!(0x0069_5390, navmesh::fill_bytes(Ptr, i32, u32) -> Ptr),
        entry!(0x0055_8200, navmesh::triangle_count(Ptr<NavMesh>) -> u32),
        entry!(0x0055_8220, navmesh::center(Ptr<NavMesh>, Ptr<NiPoint3>, u16) -> Ptr<NiPoint3>),
        entry!(0x0068_f0a0, navmesh::vertex_point(Ptr<NavMesh>, u16) -> Ptr<NiPoint3>),
        entry!(0x006a_1440, navmesh::entry_12(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006a_7af0, navmesh::entry_12_of(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x0069_1140, navmesh::has_flags(Ptr<NavMeshTriangle>, u32) -> bool),
        entry!(0x006b_cfe0, navmesh::add_edge_triangle(Ptr<CutterEdge>, u16, u16)),
        entry!(0x0068_f1d0, navmesh::edge_flag(Ptr<NavMeshTriangle>, u32) -> bool),
        entry!(0x0069_3b70, navmesh::flag_40(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0069_3b90, navmesh::flag_10(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x006a_5ec0, navmesh::flag_200(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0068_f200, navmesh::has_link(Ptr<NavMeshTriangle>, i32) -> bool),
        entry!(0x0068_f2c0, navmesh::link(Ptr<NavMeshTriangle>, i32) -> u16),
        entry!(0x0068_f230, navmesh::edge_info(Ptr<NavMesh>, u16, i32) -> u32),
        entry!(0x0069_3d30, navmesh::edge_info_at(Ptr<NavMesh>, u16) -> u32),
        entry!(0x0068_efb0, navmesh::info(Ptr<NavMesh>) -> u32),
        entry!(0x0068_f460, navmesh::matching_edge(Ptr<NavMesh>, u16, i32, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0068_f670, navmesh::matching_edge_of(Ptr<NavMesh>, Ptr<MeshEdge>, Ptr) -> bool),
        entry!(0x0068_f3b0, navmesh::matching_edge_held(Ptr<NavMesh>, u16, i32, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0068_f0c0, navmesh::edge_points(Ptr<NavMesh>, u16, i32, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
        entry!(0x0068_efd0, navmesh::edge(Ptr<NavMesh>, Ptr, u16, i32) -> Ptr),
        entry!(0x0068_f040, navmesh::edge_vertices(Ptr<NavMesh>, Ptr, u16, i32) -> Ptr),
        entry!(0x0069_7980, navmesh::triangle_z(Ptr<NavMesh>, u16, Ptr<NiPoint3>, f32, f32, Ptr) -> bool),
        entry!(0x0069_8320, navmesh::crossed_edge(Ptr<NavMesh>, u16, i32, Ptr<Point2>, Ptr<Point2>) -> i32),
        entry!(0x0069_8060, navmesh::triangle_edge(Ptr<NavMesh>, u16, i32, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> i32),
        entry!(0x0069_6a50, navmesh::triangle_for(Ptr<NavMesh>, Ptr<NiPoint3>, u32) -> u16),
        entry!(0x0069_6cf0, navmesh::closest_triangle(Ptr<NavMesh>, Ptr<NiPoint3>, Ptr, Ptr) -> bool),
        entry!(0x0069_69e0, navmesh::grid_range(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        entry!(0x0069_67c0, navmesh::grid_cell(Ptr<NavMeshGrid>, u32, u32) -> u32),
        entry!(0x0069_d370, navmesh::grid_cell_at(Ptr<NavMeshGrid>, Ptr<NiPoint3>, Ptr)),
        entry!(0x0069_71e0, navmesh::plane_normal(Ptr<NavMesh>, Ptr<NiPoint3>, u16) -> Ptr<NiPoint3>),
        entry!(0x006c_d5c0, navmesh::water_can_cross(Ptr, u32, u32, u32, Ptr<NavMesh>, u16, u32) -> bool),
        entry!(0x006a_78d0, navmesh::referenced_triangle(Ptr<MeshEdge>) -> Ptr<NavMeshTriangle>),
        entry!(0x0069_ad00, navmesh::resolve(Ptr<NavMeshInfo>, Ptr) -> bool),
        entry!(0x0069_0890, navmesh::hold(Ptr, u32)),
        entry!(0x006b_46a0, navmesh::info_new(Ptr<NavMeshInfo>) -> Ptr<NavMeshInfo>),
        entry!(0x0069_0830, navmesh::info_world_space(Ptr<NavMeshInfo>) -> u32),
        entry!(0x0069_0800, navmesh::parent_world_space(Ptr<NavMeshInfo>) -> u32),
        entry!(0x0069_dfb0, navmesh::is_loaded(Ptr<NavMeshInfo>) -> bool),
        entry!(0x006a_1b60, navmesh::info_mesh(Ptr<NavMeshInfo>) -> u32),
        entry!(0x0069_3d70, navmesh::reference_by_id(Ptr, u32) -> u32),
        entry!(0x006b_77e0, navmesh::info_for_cell(Ptr, Ptr) -> u32),
        entry!(0x006b_7850, navmesh::info_in_world(Ptr, Ptr, u32) -> u32),
        entry!(0x006d_6f40, navmesh::potential_info(u32) -> u32),
        entry!(0x006d_6f60, navmesh::potential_info_in_world(u32, u32) -> u32),
        entry!(0x006e_abe0, task_group::initialize(Ptr) -> bool),
        entry!(0x006e_ac40, task_group::destroy(Ptr)),
        // The search.
        entry!(0x0069_28a0, search::move_elements_40(Ptr<SimpleArray>, u32, u32, u32)),
        entry!(0x006c_72f0, search::allocate_record(Ptr) -> Ptr),
        entry!(0x006c_7370, search::construct_record(Ptr) -> Ptr),
        entry!(0x006c_7390, search::construct_record_member(Ptr) -> Ptr),
        entry!(0x006e_a350, ray_build::build_pending(Ptr) -> i32),
        entry!(0x006b_9710, search::sort_key(Ptr<SortNode>) -> f32),
        entry!(0x006b_9130, search::second_float(Ptr<SortNode>) -> f64),
        entry!(0x0069_ef80, search::request_radius(Ptr) -> f64),
        entry!(0x006a_7f50, search::first_float(Ptr<SortNode>) -> f64),
        entry!(0x006b_81d0, search::keys_equal(Ptr, u32, u32) -> u8),
        entry!(0x0069_1e50, search::keys_equal_16(Ptr, u16, u16) -> bool),
        entry!(0x006c_6a60, search::hash(Ptr<Counter>, u32) -> u32),
        entry!(0x0049_c4c0, search::hash_16(Ptr<Counter>, u16) -> u32),
        entry!(0x006e_bfb0, search::assign_token(Ptr, Ptr) -> Ptr),
        entry!(0x006a_94f0, search::node_key(Ptr, Ptr, u16) -> u32),
        entry!(0x0069_e390, search::first_word_at_94(Ptr) -> u32),
        entry!(0x006f_4790, search::scaled_cost(Ptr, Ptr<SortNode>) -> u32),
        entry!(0x006a_1f90, search::scrap_new(u32, Ptr) -> u32),
        entry!(0x006e_a490, search::all_paths_ready(Ptr) -> bool),
        entry!(0x006a_79c0, search::is_goal(Ptr<AStarSearch>, Ptr) -> bool),
        entry!(0x006e_c260, message_queue::try_push(Ptr<message_queue::Queue>, u32) -> bool),
        entry!(0x006e_c2e0, message_queue::try_pop(Ptr<message_queue::Queue>, Ptr) -> bool),
        entry!(0x006b_8c20, search::info_is_goal(Ptr, Ptr) -> u32),
        entry!(0x006e_c4b0, static_queue::try_push(Ptr<static_queue::StaticQueue>, u32) -> bool),
        entry!(0x006e_c5b0, static_queue::try_pop(Ptr<static_queue::StaticQueue>, Ptr) -> bool),
        entry!(0x006a_6eb0, search::location_center(Ptr<SearchLocation>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x006d_f160, search::first_element(Ptr<SimpleArray>) -> u32),
        entry!(0x006a_7ad0, search::element(Ptr, u32) -> u32),
        entry!(0x0069_dec0, search::list_element(Ptr, u32) -> u32),
        entry!(0x0069_50d0, search::entry_8(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006b_3160, search::entry_14(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006d_ad90, search::entry_14_of(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006a_8500, search::free_data(Ptr<SimpleArray>)),
        entry!(0x006f_30e0, search::smoother_path_edge_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3110, search::smoother_unique_vertex_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3140, search::smoother_bounds_edge_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3170, search::smoother_array_should_shrink(Ptr<SimpleArray>) -> bool),
        entry!(0x006b_3eb0, search::init_vertices(Ptr<SimpleArray>, u32, u32)),
        entry!(0x006b_3f40, search::init_nodes(Ptr<SimpleArray>, u32, u32)),
        entry!(0x0069_2290, search::init_indices(Ptr<SimpleArray>, u32, u32)),
        entry!(0x0069_2200, search::next_index(Ptr<SimpleArray>) -> u32),
        entry!(0x006b_4060, search::next_slot(Ptr<SimpleArray>) -> u32),
        entry!(0x0069_1820, search::push_index(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x0069_18a0, search::copy_indices(Ptr<SimpleArray>, u32, u32) -> u32),
        entry!(0x0069_1870, search::allocate_indices(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x0069_af80, search::allocate_entries(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006a_64b0, search::mesh_node_map_drop(Ptr<Counter>)),
        entry!(0x006a_65b0, search::cell_node_map_drop(Ptr<Counter>)),
        entry!(0x006d_b090, search::free_block(Ptr<SimpleArray>, u32)),
        entry!(0x006a_bf60, search::search_node_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006a_bf90, search::search_link_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006a_bfc0, search::location_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1c60, search::copy_entry_12(Ptr, Ptr) -> Ptr),
        entry!(0x0069_1c90, search::remove_entries_12(Ptr<SimpleArray>, u32, u32)),
        entry!(0x0069_1d20, search::reallocate_entries_12(Ptr<SimpleArray>, u32, u32) -> u32),
        entry!(0x0069_17d0, search::index_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1800, search::index_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_b2c0, search::edge_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_b2f0, search::edge_array_drop(Ptr<SimpleArray>)),
        entry!(0x006c_7530, search::cell_array_base_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_19a0, search::array_dtor(Ptr)),
        entry!(0x0069_1a00, search::array_dtor_body(Ptr)),
        entry!(0x006a_8a30, search::construct_20s(Ptr, u32, u32)),
        entry!(0x006d_03d0, search::construct_12s(Ptr, u32, u32)),
        entry!(0x006e_95d0, search::construct_virtual_nodes(Ptr, u32, u32)),
        entry!(0x006e_9700, search::construct_current_nodes(Ptr, u32, u32)),
        entry!(0x006d_bcf0, search::construct_16s(Ptr, u32, u32)),
        entry!(0x006b_40f0, search::construct_32s(Ptr, u32, u32)),
        entry!(0x006b_3de0, search::slots_new(Ptr) -> Ptr),
        entry!(0x006b_9470, search::queue_new(Ptr<AStarQueue>) -> Ptr<AStarQueue>),
        entry!(0x006a_b410, search::max_cost_search_new(Ptr<layout::MaxCostSearch>) -> Ptr<layout::MaxCostSearch>),
        entry!(0x006a_7b10, search::search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
        entry!(0x006a_9cb0, search::hide_search_new(Ptr) -> Ptr),
        entry!(0x006a_9200, search::flee_search_new(Ptr) -> Ptr),
        entry!(0x006a_92c0, search::flee_dtor(Ptr)),
        entry!(0x006a_9290, search::flee_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6a40, search::nav_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
        entry!(0x006a_a620, search::los_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
        entry!(0x006c_9900, search::at_5c(u32) -> u32),
        entry!(0x006a_9540, search::at_34(Ptr) -> u32),
        entry!(0x006b_05d0, search::byte_at_40(Ptr) -> u8),
        entry!(0x006d_4ca0, search::edges_equal(Ptr<MeshEdge>, Ptr<MeshEdge>) -> bool),
        entry!(0x006d_b4f0, search::append_edge(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006e_78b0, search::solution_node(Ptr, u32) -> u32),
        entry!(0x006e_9ab0, search::segment_point(Ptr, Ptr, f32) -> Ptr),
        entry!(0x006b_8310, search::free_item(Ptr, Ptr)),
        entry!(0x006b_8340, search::info_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
        entry!(0x006e_cba0, search::tagged_new(Ptr, u8, u32) -> Ptr),
        // The point-of-view search.
        entry!(0x0069_85f0, pov::copy_pair(Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),
        entry!(0x0069_8620, pov::relative(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),
        entry!(0x006a_0e90, pov::rotated(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),
        entry!(0x0069_8680, pov::quadrant(Ptr<Point2>) -> u32),
        entry!(0x006a_0660, pov::arc_contains(Ptr<Arc>, Ptr<Point2>) -> bool),
        entry!(0x006a_04b0, pov::sphere_new(Ptr<Sphere>, Ptr<NiPoint3>, f32) -> Ptr<Sphere>),
        entry!(0x006a_04e0, pov::angle_new(Ptr<Point2>, f32) -> Ptr<Point2>),
        entry!(0x006a_05e0, pov::arc_new(Ptr<Arc>, Ptr<Point2>, Ptr<Point2>, u32) -> Ptr<Arc>),
        entry!(0x006a_0620, pov::arc_assign(Ptr<Arc>, Ptr<Arc>) -> Ptr<Arc>),
        entry!(0x006a_0480, pov::vertex_new(Ptr) -> Ptr),
        entry!(0x006a_0870, pov::tangents_new(Ptr) -> Ptr),
        entry!(0x006c_4350, pov::mesh_edge_new(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
        entry!(0x006b_c870, pov::mesh_edge_copy(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
        entry!(0x0069_a690, pov::triangle_ref_copy(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
        entry!(0x0069_a660, pov::triangle_ref_set(Ptr<MeshEdge>, u32, u16) -> Ptr<MeshEdge>),
        entry!(0x0069_a6c0, pov::mesh_edge_set(Ptr<MeshEdge>, u32, u16, u32) -> Ptr<MeshEdge>),
        entry!(0x006b_39a0, pov::edge_pair_copy(Ptr<EdgePair>, Ptr<EdgePair>) -> Ptr<EdgePair>),
        entry!(0x006a_0c10, pov::edge_location_new(Ptr<EdgeLocation>, Ptr<MeshEdge>, Ptr<NiPoint3>) -> Ptr<EdgeLocation>),
        entry!(0x006a_0e50, pov::edge_location_copy(Ptr<EdgeLocation>, Ptr<EdgeLocation>) -> Ptr<EdgeLocation>),
        entry!(0x006b_9b10, pov::distance_to_segment(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr) -> f32),
        entry!(0x006b_a240, pov::intersection(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
        entry!(0x006b_9e90, pov::crossing(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> bool),
        entry!(0x006b_9cf0, pov::height_in(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr, f32, f32) -> bool),
        entry!(0x006b_ab00, pov::segment_within(Ptr<NiPoint3>, f32, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
        entry!(0x006b_b570, pov::sphere_tangents(Ptr<Sphere>, Ptr<Sphere>, u32, Ptr) -> u32),
        // The avoid nodes.
        entry!(0x006d_c780, avoid_node::cost_for_point(Ptr, Ptr) -> f32),
        entry!(0x006d_c990, avoid_node::array_cost_for_point(Ptr, Ptr) -> f32),
        // The LOS search's small functions.
        entry!(0x006a_abf0, los::flag_byte(Ptr) -> u8),
        entry!(0x006a_abd0, los::location_position(Ptr, Ptr) -> Ptr),
        entry!(0x006a_b150, los::copy_member_c8(Ptr, Ptr) -> Ptr),
        entry!(0x006a_b3b0, los::los_score(Ptr, u32, u32) -> u8),
        // The safe straight-line request.
        entry!(0x006e_5fd0, request::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006e_5fa0, request::new(Ptr<PathingRequestSafeStraightLine>) -> Ptr<PathingRequestSafeStraightLine>),
        entry!(0x006e_6010, request::copy_new(Ptr<PathingRequestSafeStraightLine>, Ptr) -> Ptr<PathingRequestSafeStraightLine>),
        entry!(0x006e_6080, request::copy_to(Ptr<PathingRequestSafeStraightLine>, Ptr)),
        entry!(0x006e_60c0, request::set_target(Ptr<PathingRequestSafeStraightLine>, u32)),
        entry!(0x006e_60e0, request::save_game(Ptr<PathingRequestSafeStraightLine>, u32)),
        entry!(0x006e_6110, request::load_game(Ptr<PathingRequestSafeStraightLine>, u32)),
        entry!(0x006e_6140, request::init_load_game(Ptr<PathingRequestSafeStraightLine>, u32)),
        // The LOS request.
        entry!(0x006e_57e0, los_request::new(Ptr<PathingRequestLOS>) -> Ptr<PathingRequestLOS>),
        entry!(0x006e_5890, los_request::scalar_deleting_destructor(Ptr<PathingRequestLOS>, u32) -> Ptr<PathingRequestLOS>),
        entry!(0x006e_58d0, los_request::destructor(Ptr<PathingRequestLOS>)),
        entry!(0x006e_5940, los_request::copy_new(Ptr<PathingRequestLOS>, Ptr<PathingRequestLOS>) -> Ptr<PathingRequestLOS>),
        entry!(0x006e_5a40, los_request::set_search_center(Ptr<PathingRequestLOS>, u32, u32, u32, f32)),
        entry!(0x006e_5a80, los_request::copy_to(Ptr<PathingRequestLOS>, Ptr<PathingRequestLOS>)),
        entry!(0x006e_5b20, los_request::save_game(Ptr<PathingRequestLOS>, Ptr)),
        entry!(0x006e_5c00, los_request::load_game(Ptr<PathingRequestLOS>, Ptr)),
        // The cover request's destructor and setters.
        entry!(0x006e_41e0, cover_request::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006e_4320, cover_request::set_max_cover_distance(Ptr<PathingRequestCover>, f32)),
        entry!(0x006e_4340, cover_request::set_max_height_change(Ptr<PathingRequestCover>, f32)),
        entry!(0x006e_4360, cover_request::set_find_both_sides(Ptr<PathingRequestCover>, u8)),
        entry!(0x006e_4380, cover_request::set_find_behind_target(Ptr<PathingRequestCover>, u8)),
        entry!(0x006e_43a0, cover_request::set_sort_farthest_first(Ptr<PathingRequestCover>, u8)),
        entry!(0x006e_43c0, cover_request::set_sort_distance_from_target(Ptr<PathingRequestCover>, u8)),
        entry!(0x006e_43e0, cover_request::set_hide_cover(Ptr<PathingRequestCover>, u8)),
        entry!(0x006e_4400, cover_request::set_projection_vector(Ptr<PathingRequestCover>, u32)),
        entry!(0x006e_cb40, queue::linked_queue_new(Ptr<queue::LinkedQueue>) -> Ptr<queue::LinkedQueue>),
        entry!(0x006e_cb70, queue::static_queue_new(Ptr<queue::StaticQueue>) -> Ptr<queue::StaticQueue>),
        entry!(0x006e_bda0, storage::free_list_base_destruct(Ptr)),
        entry!(0x006e_be30, storage::free_list_base_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_bdc0, storage::task_stack_base_destruct(Ptr)),
        entry!(0x006e_be60, storage::task_stack_base_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_c900, request_scan::match_item(Ptr<request_scan::RequestScanner>, u32) -> u8),
        entry!(0x006e_be90, ray_arrays::ray_request_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006e_bec0, ray_arrays::ray_request_array_destruct(Ptr<SimpleArray>)),
        entry!(0x006e_ca20, ray_arrays::ray_request_array_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006e_bee0, ray_arrays::ray_result_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006e_bf10, ray_arrays::ray_result_array_destruct(Ptr<SimpleArray>)),
        entry!(0x006e_ca50, ray_arrays::ray_result_array_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006e_b250, ray_lookup::ray_to_navmesh(Ptr, u32, Ptr, Ptr, u32, u8) -> i32),
        entry!(0x006e_b2b0, ray_lookup::ray_path(Ptr, u32, Ptr, Ptr, u32) -> i32),
        entry!(0x006e_bc20, ray_query::get_ray_path(Ptr, u32, Ptr, Ptr, u32) -> i32),
        entry!(0x006e_bbf0, ray_query::get_ray_path_to_navmesh(Ptr, u32, Ptr, Ptr, u32, u8) -> i32),
        entry!(0x006e_bc70, pause_control::pause(Ptr)),
        entry!(0x006e_bc90, pause_control::is_paused(Ptr) -> bool),
        entry!(0x006e_bcb0, pause_control::is_running(Ptr) -> bool),
        entry!(0x006e_bcd0, pause_control::resume(Ptr)),
        // Pathing locations.
        entry!(0x0044_1110, location::world_space(Ptr<PathingLocation>) -> u32),
        entry!(0x006a_9520, location::is_valid(Ptr<PathingLocation>) -> bool),
        entry!(0x006d_d640, location::mesh_and_triangle(Ptr<PathingLocation>, Ptr, Ptr) -> bool),
        entry!(0x006d_d610, location::mesh(Ptr<PathingLocation>, Ptr) -> bool),
        entry!(0x006d_d6a0, location::has_triangle(Ptr<PathingLocation>) -> bool),
        entry!(0x006d_d4f0, location::cell(Ptr<PathingLocation>) -> u32),
        entry!(0x006f_4cd0, location::virtual_node_new(Ptr<layout::VirtualPathingNode>) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006f_4d00, location::virtual_node_from_location(Ptr<layout::VirtualPathingNode>, Ptr<PathingLocation>) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006d_cbb0, location::new(Ptr<PathingLocation>) -> Ptr<PathingLocation>),
        entry!(0x006d_cee0, location::new_at(Ptr<PathingLocation>, u32, u32, u32) -> Ptr<PathingLocation>),
        entry!(0x006d_cf20, location::new_in(Ptr<PathingLocation>, Ptr<NiPoint3>, Ptr<NavMeshInfo>) -> Ptr<PathingLocation>),
        entry!(0x006d_cc40, location::copy(Ptr<PathingLocation>, Ptr<PathingLocation>) -> Ptr<PathingLocation>),
        entry!(0x006d_cce0, location::assign(Ptr<PathingLocation>, Ptr<PathingLocation>) -> Ptr<PathingLocation>),
        entry!(0x006d_5320, location::world_location_new(Ptr) -> Ptr),
        // The max-cost search.
        entry!(0x006a_b480, max_cost::dtor_body(Ptr)),
        entry!(0x006a_bc30, max_cost::simple_array_dtor(Ptr)),
        entry!(0x006a_bc50, max_cost::scrap_array_dtor(Ptr)),
        entry!(0x006a_b450, max_cost::scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_bb60, max_cost::is_goal_node(Ptr, Ptr) -> bool),
        entry!(0x006a_bb90, max_cost::best_node_so_far(Ptr) -> u32),
        // The LOS map's folded NiTMap and its helpers.
        entry!(0x006e_20e0, los_map::construct_base(Ptr, u32) -> Ptr),
        entry!(0x006e_2080, los_map::construct(Ptr, u32) -> Ptr),
        entry!(0x006e_20b0, los_map::ni_t_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_2150, los_map::ni_t_map_dtor(Ptr)),
        entry!(0x006e_21b0, los_map::ni_t_map_base_dtor(Ptr)),
        entry!(0x006e_21e0, los_map::ni_t_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_1f80, los_map::min_byte(i8, i8) -> i8),
        entry!(0x006e_1fb0, los_map::max_byte(i8, i8) -> i8),
        entry!(0x006e_1fe0, los_map::children_set_size(Ptr, u32)),
        // The LOS grid map's table and arrays.
        entry!(0x006e_0ed0, los_grid::element_at(Ptr, u32) -> Ptr),
        entry!(0x006e_0f20, los_grid::table_base_ctor(Ptr, u32) -> Ptr),
        entry!(0x006e_0ea0, los_grid::table_ctor(Ptr, u32) -> Ptr),
        entry!(0x006e_0f90, los_grid::table_dtor(Ptr)),
        entry!(0x006e_0ff0, los_grid::table_base_dtor(Ptr)),
        entry!(0x006e_0ef0, los_grid::table_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_1070, los_grid::char_array_ctor(Ptr) -> Ptr),
        entry!(0x006e_10a0, los_grid::word_array_dtor(Ptr)),
        entry!(0x006e_1050, los_grid::cell_array_dtor(Ptr)),
        // The obstacle task's tasklet data and operations array.
        entry!(0x006c_85c0, obstacle::timer_byte(u32) -> u32),
        entry!(0x006c_78f0, obstacle::tasklet_vtable(Ptr)),
        entry!(0x006c_7910, obstacle::tasklet_data_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7940, obstacle::task_base_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_79a0, obstacle::obstacle_task_data_dtor(Ptr)),
        entry!(0x006c_7970, obstacle::obstacle_task_data_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_87c0, obstacle::operations_array_ctor(Ptr) -> Ptr),
        entry!(0x006c_87f0, obstacle::operations_array_dtor(u32)),
        entry!(0x006c_89b0, obstacle::operations_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        // The smoother's POV arrays and holder.
        entry!(0x006b_3570, smoother_pov::pov_array_ctor(Ptr) -> Ptr),
        entry!(0x006b_35a0, smoother_pov::pov_array_dtor(Ptr)),
        entry!(0x006b_35c0, smoother_pov::node_array_ctor(Ptr) -> Ptr),
        entry!(0x006b_35f0, smoother_pov::node_array_dtor(Ptr)),
        entry!(0x006b_3610, smoother_pov::link_array_ctor(Ptr) -> Ptr),
        entry!(0x006b_3640, smoother_pov::link_array_dtor(Ptr)),
        entry!(0x006b_36b0, smoother_pov::link_buffer_allocate(Ptr, u32) -> u32),
        entry!(0x006b_3780, smoother_pov::edge_vert_buffer_allocate(Ptr, u32) -> u32),
        entry!(0x006b_37b0, smoother_pov::holder_new(Ptr, u32) -> Ptr),
        entry!(0x006b_37e0, smoother_pov::holder_drop(Ptr)),
        // The hide, LOS and flee searches' small members.
        entry!(0x006a_9d60, search_variants::hide_ctor_body(Ptr)),
        entry!(0x006a_9d30, search_variants::hide_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_a710, search_variants::los_dtor_body(Ptr)),
        entry!(0x006a_a6e0, search_variants::los_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_9560, search_variants::allow_incomplete_path(Ptr) -> u8),
        // The POV search's small members.
        entry!(0x0069_ef40, pov_search::low_14(Ptr) -> u32),
        entry!(0x0069_ef60, pov_search::top_2(Ptr) -> u32),
        entry!(0x0069_f900, pov_search::wrapping_add(Ptr, u32, u32) -> u32),
        entry!(0x006a_1490, pov_search::element_24(Ptr, u32) -> u32),
        entry!(0x006a_1400, pov_search::element_24_forward(Ptr, u32) -> u32),
        entry!(0x006a_1420, pov_search::first_triangle(Ptr) -> u32),
        entry!(0x006a_1f70, pov_search::scrap_init(Ptr) -> Ptr),
        entry!(0x006a_28b0, pov_search::byte_span(Ptr, u32, u32) -> u32),
        entry!(0x006a_2580, pov_search::node_array_dtor(Ptr)),
        entry!(0x006a_2900, pov_search::vert_handle_array_dtor(Ptr)),
        // The POV search's array destructor bodies and member release.
        entry!(0x006a_14e0, pov_arrays::pov_array_dtor(Ptr)),
        entry!(0x006a_1700, pov_arrays::pov_list_array_dtor(Ptr)),
        entry!(0x006a_1890, pov_arrays::search_node_array_dtor(Ptr)),
        entry!(0x006a_18e0, pov_arrays::search_link_array_dtor(Ptr)),
        entry!(0x006a_19e0, pov_arrays::vert_handle_list_array_dtor(Ptr)),
        entry!(0x006a_1a30, pov_arrays::remove_index_array_dtor(Ptr)),
        entry!(0x0069_efd0, pov_arrays::release_member(Ptr)),
        // The navmesh triangle's accessors.
        entry!(0x0069_0770, triangle::has_cover_flags(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0069_0e10, triangle::has_edge_info(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0069_0e70, triangle::flag_0x400(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0069_0df0, triangle::set_vertex(Ptr<NavMeshTriangle>, u32, u16)),
        entry!(0x0069_0790, triangle::clear_edge_info(Ptr<NavMeshTriangle>, u32)),
        entry!(0x0069_07d0, triangle::clear_edge_info_to(Ptr<NavMeshTriangle>, u32, u16)),
        entry!(0x0069_0e30, triangle::set_edge_info(Ptr<NavMeshTriangle>, u32, u16)),
        entry!(0x0069_0fe0, triangle::add_vertex(Ptr<NavMesh>, Ptr) -> u32),
        // The navmesh utilities.
        entry!(0x0069_57d0, mesh_util::has_packed_edge_bits(Ptr<NavMeshTriangle>) -> bool),
        entry!(0x0069_8030, mesh_util::packed_edge_bits(Ptr<NavMeshTriangle>, u16) -> u32),
        entry!(0x0069_9760, mesh_util::max_word(u32, u16) -> u32),
        entry!(0x0069_9790, mesh_util::triangle_type(Ptr) -> u32),
        entry!(0x0069_9590, mesh_util::undo_remove(Ptr, u32)),
        entry!(0x0069_a7d0, mesh_util::drop_embedded_lists(Ptr)),
        // The path smoother POV's arrays.
        entry!(0x006b_36e0, smoother_arrays::edge_vert_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006b_3710, smoother_arrays::edge_vert_array_drop(Ptr<SimpleArray>)),
        entry!(0x006b_3660, smoother_arrays::link_array_append(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006b_3730, smoother_arrays::vert_array_append(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006b_3800, smoother_arrays::navmesh_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006b_3830, smoother_arrays::navmesh_array_drop(Ptr<SimpleArray>)),
        entry!(0x006b_3880, smoother_arrays::pov_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_38b0, smoother_arrays::node_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_38e0, smoother_arrays::link_array_scalar_delete(Ptr, u32) -> Ptr),
        // Smaller navmesh_util helpers.
        entry!(0x0069_6a10, navmesh_misc::grid_bounds_copy(Ptr<NavMeshGrid>, Ptr, Ptr)),
        entry!(0x0069_6c00, navmesh_misc::grid_forward(Ptr<NavMesh>, u32, u32, u32)),
        entry!(0x0069_6c30, navmesh_misc::copy_assign_54(Ptr, Ptr) -> Ptr),
        entry!(0x0069_6c60, navmesh_misc::copy_44(Ptr, Ptr) -> Ptr),
        entry!(0x0069_97b0, navmesh_misc::obstacle_map_lookup(Ptr, u16, Ptr) -> bool),
        entry!(0x0069_a730, navmesh_misc::embedded_lists_new(Ptr) -> Ptr),
        entry!(0x0069_a700, navmesh_misc::pack_edge_descriptor(Ptr, Ptr)),
        entry!(0x0069_ae60, navmesh_misc::compare_keys(Ptr, Ptr) -> u32),
        // The navmesh's record helpers.
        entry!(0x0068_ef50, navmesh_records::get_save_parent_cell(Ptr) -> u32),
        entry!(0x0069_0860, navmesh_records::info_get_mesh(Ptr, Ptr) -> bool),
        entry!(0x0069_1000, navmesh_records::append_triangle(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_1020, navmesh_records::append_edge_info(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_0e90, navmesh_records::delete_extra_edge_info(Ptr<NavMesh>, u16)),
        // The small accessors of pathfind.
        entry!(0x006d_1bc0, pathfind_accessors::set_embedded_location(Ptr, Ptr)),
        entry!(0x006d_1be0, pathfind_accessors::first_ignored_goal(Ptr) -> u32),
        entry!(0x006d_1c00, pathfind_accessors::last_valid_node(Ptr) -> u32),
        entry!(0x006d_1c20, pathfind_accessors::closest_node(Ptr) -> u32),
        entry!(0x006d_1c40, pathfind_accessors::los_map(Ptr) -> u32),
        entry!(0x006d_2c00, pathfind_accessors::location_set_flag_2(Ptr<PathingLocation>)),
        entry!(0x006d_2c20, pathfind_accessors::min_distance(Ptr) -> f32),
        entry!(0x006d_2c40, pathfind_accessors::max_distance(Ptr) -> f32),
        entry!(0x006d_2c60, pathfind_accessors::set_cost_limit(Ptr, f32)),
        // Small navmeshpovsearch helpers.
        entry!(0x0069_f920, pov_search_misc::append_node(Ptr, u32, u32) -> u32),
        // The obstacle manager's update queues and Havok listeners.
        entry!(0x006c_1c70, obstacle_listeners::queue_obstacle_add(Ptr, u32)),
        entry!(0x006c_1c90, obstacle_listeners::queue_obstacle_remove(Ptr, u32)),
        entry!(0x006c_1da0, obstacle_listeners::add_entity_listener(Ptr, u32)),
        entry!(0x006c_1dd0, obstacle_listeners::add_activation_listener(Ptr, u32)),
        entry!(0x006c_1e40, obstacle_listeners::remove_entity_listener(Ptr, u32)),
        entry!(0x006c_1e70, obstacle_listeners::remove_activation_listener(Ptr, u32)),
        entry!(0x006c_1d60, obstacle_listeners::register_listeners(Ptr, u32)),
        entry!(0x006c_1e00, obstacle_listeners::unregister_listeners(Ptr, u32)),
        // The pathing tasklet's small message handlers.
        entry!(0x006e_9c00, task_messages::message_new(Ptr, u32, u32) -> Ptr),
        entry!(0x006e_9c30, task_messages::message_copy(Ptr, Ptr) -> Ptr),
        entry!(0x006e_9c60, task_messages::debug_data_copy(Ptr, Ptr) -> Ptr),
        entry!(0x006e_a330, task_messages::task_data_set_cancelled(Ptr)),
        // The path builder's small accessors.
        entry!(0x006c_9fa0, builder_accessors::set_incomplete(u32, u8)),
        entry!(0x006c_a4c0, builder_accessors::first_tangent_uses_heading(u32) -> bool),
        entry!(0x006c_a4e0, builder_accessors::initial_heading(u32) -> f32),
        entry!(0x006c_a830, builder_accessors::node_has_flag_1(u32) -> bool),
        entry!(0x006c_aa20, builder_accessors::request_byte_a1(u32) -> bool),
        entry!(0x006c_b410, builder_accessors::ray_cast_request_drop(u32)),
        entry!(0x006c_b480, builder_accessors::ray_cast_path_new(u32) -> u32),
        entry!(0x006c_b4a0, builder_accessors::ray_cast_path_drop(u32)),
        // The path manager's state machine.
        entry!(0x006e_b310, manager_state::pause(Ptr)),
        entry!(0x006e_b390, manager_state::is_paused(Ptr) -> bool),
        entry!(0x006e_b3b0, manager_state::resume(Ptr)),
        entry!(0x006e_b420, manager_state::is_running(Ptr) -> bool),
        entry!(0x006e_b670, manager_state::cancel_unless_complete(Ptr, u8)),
        entry!(0x006e_b790, manager_state::try_read_lock(Ptr) -> bool),
        // The path manager's small message and flag helpers.
        entry!(0x006e_b7b0, manager_messages::read_unlock(Ptr)),
        entry!(0x006e_b7d0, manager_messages::cancel_flag(Ptr) -> u8),
        entry!(0x006e_b7f0, manager_messages::enqueue_message(Ptr, u32)),
        entry!(0x006e_b820, manager_messages::build_path_message_new(Ptr) -> Ptr),
        entry!(0x006e_b850, manager_messages::stop_task(Ptr)),
        // The obstacle listeners' constructors and destructors.
        entry!(0x006c_00b0, obstacle_listener_ctors::deactivation_listener_new(Ptr) -> Ptr),
        entry!(0x006c_0210, obstacle_listener_ctors::removal_listener_new(Ptr) -> Ptr),
        entry!(0x006c_0260, obstacle_listener_ctors::removal_listener_drop(Ptr)),
        entry!(0x006c_0230, obstacle_listener_ctors::removal_listener_scalar_delete(Ptr, u32) -> Ptr),
        // The ObstacleData record.
        entry!(0x006c_23c0, obstacle_data::obstacle_data_new(Ptr) -> Ptr),
        entry!(0x006c_24d0, obstacle_data::obstacle_data_drop(Ptr)),
        entry!(0x006c_2490, obstacle_data::obstacle_data_scalar_delete(Ptr, u32) -> Ptr),
        // The obstacle manager's queues and bookkeeping.
        entry!(0x006c_1130, obstacle_manager::queue_navmesh_enable(Ptr, u32)),
        entry!(0x006c_1150, obstacle_manager::queue_navmesh_disable(Ptr, u32)),
        entry!(0x006c_1170, obstacle_manager::request_update_all(Ptr)),
        entry!(0x006c_1190, obstacle_manager::add_reference_obstacles(Ptr, u32)),
        entry!(0x006c_1590, obstacle_manager::remove_reference_obstacles(Ptr, u32)),
        entry!(0x006c_1760, obstacle_manager::reregister_obstacle(Ptr, u32)),
        // The obstacle manager's door handlers, reference replacement and node-tree builders.
        entry!(0x006c_0dc0, obstacle_ops::door_opened(Ptr, u32)),
        entry!(0x006c_1060, obstacle_ops::door_gone(Ptr, u32)),
        entry!(0x006c_1920, obstacle_ops::replace_reference_obstacles(Ptr, u32, u32)),
        entry!(0x006c_2210, obstacle_ops::collect_node_obstacles(u32, u32) -> bool),
        entry!(0x006c_2550, obstacle_ops::fill_obstacle_from_node(u32, u32) -> bool),
        // The obstacle manager's life, its Havok listener callbacks, reference queues, door close
        // and lost-3D handlers.
        entry!(0x006c_0190, obstacle_listeners::entity_deactivated(Ptr, u32)),
        entry!(0x006c_01d0, obstacle_listeners::entity_activated(Ptr, u32)),
        entry!(0x006c_0280, obstacle_listeners::entity_removed(Ptr, u32)),
        entry!(0x006c_02c0, obstacle_manager_life::manager_new(Ptr) -> Ptr),
        entry!(0x006c_0510, obstacle_manager_life::manager_drop(Ptr)),
        entry!(0x006c_0720, obstacle_manager_life::instance() -> Ptr),
        entry!(0x006c_07d0, obstacle_manager_life::initialize(Ptr) -> bool),
        entry!(0x006c_08e0, obstacle_manager_life::group_check(Ptr) -> bool),
        entry!(0x006c_0900, obstacle_manager_life::release(Ptr)),
        entry!(0x006c_09d0, obstacle_manager_life::group_flush(Ptr)),
        entry!(0x006c_09f0, obstacle_manager_life::clear_all_obstacles(Ptr)),
        entry!(0x006c_0c30, obstacle_ops::add_obstacle_for_reference(Ptr, u32)),
        entry!(0x006c_0c80, obstacle_ops::remove_obstacle_for_reference(Ptr, u32)),
        entry!(0x006c_0f10, obstacle_ops::door_closed(Ptr, u32)),
        entry!(0x006c_1cb0, obstacle_ops::obstacle_lost_3d(Ptr, u32)),
        // The builder's virtual-node appenders, door-flag test and heading accessors.
        entry!(0x006c_9920, builder_nodes::add_virtual_node_info(u32, u32) -> u32),
        entry!(0x006c_99c0, builder_nodes::add_virtual_node_point_info(u32, u32, u32) -> u32),
        entry!(0x006c_9a70, builder_nodes::add_virtual_node_info_point_door(u32, u32, u32, u32) -> u32),
        entry!(0x006c_a0c0, builder_nodes::virtual_node_is_door(u32) -> bool),
        // The builder's virtual-node run finder and flag accessors.
        entry!(0x006c_9fc0, builder_run::find_virtual_node_run(Ptr, i32, u32, u32) -> bool),
        entry!(0x006c_d1d0, builder_run::request_byte_0xa3(u32) -> bool),
        // The pathfind solvers' random-angle helpers.
        entry!(0x006d_1600, pathfind::random_angle() -> f32),
        entry!(0x006d_1620, pathfind::random_angle_on(Ptr) -> f32),
        // The manager's task-data delete, task read lock, message queue and message lifecycle.
        entry!(0x006e_9c90, manager_events::task_data_scalar_delete(Ptr, u32) -> Ptr),
        // The manager's yield flag and completion result.
        entry!(0x006e_a9d0, manager_result::completion_init(Ptr) -> Ptr),
        entry!(0x006e_aa00, manager_result::completion_copy(Ptr, Ptr) -> Ptr),
        // The search link, obstacle and portal edge swap arrays, the obstacle records and the debug geometry map.
        entry!(0x006a_bdc0, array_destructors::search_link_array_drop(Ptr<SimpleArray>)),
        entry!(0x006a_bde0, array_destructors::search_link_scrap_array_drop(Ptr<SimpleArray>)),
        entry!(0x006b_f870, array_destructors::obstacle_vertex_array_drop(Ptr<SimpleArray>)),
        entry!(0x006b_fab0, array_destructors::obstacle_edge_array_drop(Ptr<SimpleArray>)),
        entry!(0x006b_f2d0, area_point_test::any_element_contains(Ptr, Ptr) -> bool),
        entry!(0x006b_f3c0, scrap_records::vertex_alloc(Ptr, u16, u8, u8, u8) -> Ptr),
        entry!(0x006b_f480, scrap_records::vertex_new(Ptr, u16, u8, u8, u8) -> Ptr),
        entry!(0x006b_f4d0, scrap_records::edge_alloc(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006b_f570, scrap_records::edge_new(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006b_f670, portal_edge_swap::element_at(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006b_f730, portal_edge_swap::append(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006b_f780, portal_edge_swap::allocate(Ptr, u32) -> u32),
        entry!(0x006b_f7b0, portal_edge_swap::reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006b_fb30, portal_edge_swap::compare_words(u32, u32) -> i32),
        entry!(0x006b_fb70, portal_edge_swap::handles_equal_callback(u32, u32) -> u8),
        entry!(0x006b_fb90, portal_edge_swap::handles_equal(Ptr, Ptr) -> u8),
        entry!(0x006c_61b0, ni_pointer_map::array_add(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006c_62d0, ni_pointer_map::map_get(Ptr, u32, Ptr) -> bool),
        entry!(0x006c_63b0, ni_pointer_map::map_drop(Ptr)),
        entry!(0x006c_63e0, ni_pointer_map::member_allocate_record(Ptr) -> Ptr),
        // The path arrays: destructors, the scrap float array, appends, the byte search and copies.
        entry!(0x006c_f340, path_arrays::array_drop_with_base(Ptr<SimpleArray>)),
        entry!(0x006c_f610, path_arrays::scrap_bool_array_drop(Ptr<SimpleArray>)),
        entry!(0x006c_f820, path_arrays::virtual_node_segment_array_drop(Ptr<SimpleArray>)),
        entry!(0x006c_faa0, path_arrays::tri_handle_array_drop(Ptr<SimpleArray>)),
        entry!(0x006d_b330, path_arrays::pathing_node_array_drop(Ptr<SimpleArray>)),
        entry!(0x006d_b930, path_arrays::crossed_triangle_array_drop(Ptr<SimpleArray>)),
        entry!(0x006d_b680, path_arrays::scrap_float_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006d_b740, path_arrays::scrap_float_array_drop(Ptr<SimpleArray>)),
        entry!(0x006c_f4c0, path_arrays::append_12(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006d_b840, path_arrays::append_8(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006d_ba30, path_arrays::append_triangle_ref(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006c_f700, path_arrays::byte_array_find(Ptr<SimpleArray>, u32, u32, u32) -> u32),
        entry!(0x006c_f760, path_arrays::bytes_equal(Ptr, Ptr) -> bool),
        entry!(0x006c_f900, path_arrays::path_point_assign(Ptr, Ptr) -> Ptr),
        entry!(0x006c_f8a0, path_arrays::copy_path_points(Ptr<SimpleArray>, u32)),
        entry!(0x006c_f940, path_arrays::copy_locations(Ptr<SimpleArray>, u32)),
        // The path object holder and the message queue destructors.
        entry!(0x006e_bf60, path_holders::holder_new(Ptr, u32) -> Ptr),
        entry!(0x006e_bf30, path_holders::holder_copy(Ptr, Ptr) -> Ptr),
        entry!(0x006e_bf90, path_holders::holder_drop(Ptr)),
        entry!(0x006e_c1c0, path_holders::pathing_message_queue_drop(Ptr)),
        entry!(0x006e_c1e0, path_holders::pathing_message_queue_base_drop(Ptr)),
        entry!(0x006e_c200, path_holders::pathing_message_queue_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_c410, path_holders::av_object_queue_drop(Ptr)),
        entry!(0x006e_c430, path_holders::av_object_queue_base_drop(Ptr)),
        entry!(0x006e_c450, path_holders::av_object_queue_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_c480, path_holders::av_object_queue_base_scalar_delete(Ptr, u32) -> Ptr),
        // The navmesh's small arrays: door entries, bytes, edge entries and the cell's navmesh pointers.
        entry!(0x0069_b920, navmesh_arrays::door_entry_new(Ptr) -> Ptr),
        entry!(0x0069_b940, navmesh_arrays::byte_array_init(Ptr<SimpleArray>, u32, u32)),
        entry!(0x0069_b9d0, navmesh_arrays::construct_entries(Ptr, u32, u32)),
        entry!(0x0069_ba70, navmesh_arrays::entry_array_init(Ptr<SimpleArray>, u32, u32)),
        entry!(0x0069_bb00, navmesh_arrays::remove(Ptr<SimpleArray>, u32)),
        entry!(0x0069_bb90, navmesh_arrays::find(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x0069_bc50, navmesh_arrays::remove_at(Ptr<SimpleArray>, u32)),
        entry!(0x0069_bca0, navmesh_arrays::clear(Ptr<SimpleArray>)),
        // NavMeshBounds and its arrays.
        entry!(0x0069_bcf0, navmesh_bounds::new(Ptr<NavMeshBounds>) -> Ptr<NavMeshBounds>),
        entry!(0x0069_bda0, navmesh_bounds::destroy(Ptr<NavMeshBounds>)),
        entry!(0x0069_be00, navmesh_bounds::reset(Ptr<NavMeshBounds>)),
        entry!(0x0069_bea0, navmesh_bounds::contains(Ptr<NavMeshBounds>, Ptr<NiPoint3>) -> bool),
        entry!(0x0069_c070, navmesh_bounds::offset(Ptr<NavMeshBounds>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
        entry!(0x0069_c460, navmesh_bounds::save_size(Ptr<NavMeshBounds>) -> u32),
        entry!(0x0069_c4c0, navmesh_bounds::save(Ptr<NavMeshBounds>, u32)),
        entry!(0x0069_c8f0, navmesh_bounds::load(Ptr<NavMeshBounds>, u32, Ptr, u32)),
        entry!(0x0069_cc80, navmesh_bounds::copy(Ptr<NavMeshBounds>, Ptr<NavMeshBounds>)),
        entry!(0x0069_ccf0, navmesh_bounds::triangle_at(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x0069_cd10, navmesh_bounds::triangle_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_cd40, navmesh_bounds::triangle_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_cd60, navmesh_bounds::triangle_array_set_size(Ptr<SimpleArray>, u32, u8)),
        entry!(0x0069_cea0, navmesh_bounds::vertex_array_set_size(Ptr<SimpleArray>, u32, u8)),
        entry!(0x0069_d050, navmesh_bounds::triangle_array_copy(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        // The obstacle cutter's vertex and edge geometry.
        entry!(0x006b_e0c0, obstacle_geometry::edge_has_room(Ptr) -> bool),
        entry!(0x006b_e630, obstacle_geometry::set_three(Ptr, u16, u16, u16)),
        entry!(0x006b_ebd0, obstacle_geometry::hand_range(Ptr)),
        entry!(0x006b_ec40, obstacle_geometry::triangle_is_clear(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_ede0, obstacle_geometry::centroid_on_mesh(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_eea0, obstacle_geometry::edge_is_clear(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_f170, obstacle_geometry::record_index(Ptr, u16) -> u32),
        entry!(0x006b_f1d0, obstacle_geometry::record_is_settled(Ptr, Ptr) -> bool),
        entry!(0x006b_f220, obstacle_geometry::on_listed_triangle(Ptr, Ptr) -> bool),
        // The shared map and list bodies, the ReferenceObstacleArray and the obstacles' debug boxes.
        entry!(0x0055_9120, obstacle_containers::map_get_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0063_1620, obstacle_containers::ni_pointer_list_remove(Ptr, Ptr)),
        entry!(0x0069_1a30, obstacle_containers::map_delete_item(Ptr, Ptr)),
        entry!(0x006a_63e0, obstacle_containers::map_set_value(Ptr, Ptr, u32, u32)),
        entry!(0x006c_1480, obstacle_data::reference_obstacle_array_new(Ptr) -> Ptr),
        entry!(0x006c_1520, obstacle_data::reference_obstacle_array_drop(Ptr)),
        entry!(0x006c_14f0, obstacle_data::reference_obstacle_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006c_5460, obstacle_debug::draw_obstacles(Ptr, u8)),
        entry!(0x006c_5840, obstacle_debug::create_bounding_box_node(Ptr, u32, u32)),
        entry!(0x006c_5b20, obstacle_debug::add_bounding_box_node(Ptr, u32)),
        // An obstacle's cells, overlapped navmeshes, build from its rigid body, activity, the reference's obstacle refill and the point test.
        entry!(0x006c_1ea0, obstacle_build::cell_list_for_obstacle(u32, u32) -> bool),
        entry!(0x006c_2050, obstacle_build::overlapping_navmeshes(u32, u32) -> bool),
        entry!(0x006c_2650, obstacle_build::build_from_rigid_body(u32) -> bool),
        entry!(0x006c_3440, obstacle_build::update_active(u32)),
        entry!(0x006c_34f0, obstacle_build::fill_reference_obstacles(u32, u32) -> bool),
        entry!(0x006c_3520, obstacle_build::refill_reference_obstacles(u32, u32) -> bool),
        entry!(0x006c_3570, obstacle_build::contains_point(u32, u32, f32, f32) -> bool),
        // The obstacle manager's queue steps.
        entry!(0x006c_45e0, obstacle_queues::add_queued_references(Ptr)),
        entry!(0x006c_47e0, obstacle_queues::remove_queued_references(Ptr)),
        entry!(0x006c_4900, obstacle_queues::enable_queued_navmeshes(Ptr) -> bool),
        entry!(0x006c_4970, obstacle_queues::disable_queued_navmeshes(Ptr) -> bool),
        entry!(0x006c_49e0, obstacle_queues::drain_obstacles_to_add(Ptr)),
        entry!(0x006c_4ad0, obstacle_queues::drain_obstacles_to_remove(Ptr)),
        entry!(0x006c_4c30, obstacle_queues::reregister_all(Ptr)),
        entry!(0x006c_4d30, obstacle_queues::reregister_moved(Ptr)),
        entry!(0x006c_4fb0, obstacle_queues::open_queued_doors(Ptr) -> bool),
        entry!(0x006c_5190, obstacle_queues::close_queued_doors(Ptr) -> bool),
        // The obstacle manager's update round and portal reconnection.
        entry!(0x006c_3640, obstacle_update::update(Ptr)),
        entry!(0x006c_3920, obstacle_update::processed_task_count(Ptr) -> u32),
        entry!(0x006c_3970, obstacle_update::background_task_count(Ptr) -> u32),
        entry!(0x006c_39c0, obstacle_update::flush(Ptr)),
        entry!(0x006c_44d0, obstacle_update::finish_processed_tasks(Ptr) -> bool),
        entry!(0x006c_4540, obstacle_update::free_processed_tasks(Ptr) -> bool),
        entry!(0x006c_4ec0, obstacle_update::start_queued_tasks(Ptr)),
        entry!(0x006c_4f70, obstacle_update::add_processed_task(Ptr, u32)),
        entry!(0x006c_3ba0, obstacle_portals::reconnect_portals(Ptr) -> bool),
        entry!(0x006c_4390, obstacle_portals::join_portals(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x006c_4460, obstacle_portals::link_portal(Ptr, u32, u32, u32) -> bool),
    ]
}
