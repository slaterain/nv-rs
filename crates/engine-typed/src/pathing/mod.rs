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
//!
//! Two units are the exception to "without the x87 helpers": [`slpoint`] and [`navsearch`]'s
//! quantizer keep the exe's long x87 chains with comparisons at unstored precision (a `FCOM`
//! between two stack words the native code cannot reproduce as `f32`/`f64` steps), so they model
//! each step with the [`engine_core::x87`] helpers, which answer both control words as the exe
//! does; their module docs say so.

use self::layout::StaticAvoidNode;

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::types::NiTPointerMap;
use engine_core::{entry, AbiFn, Engine};

use crate::culling::layout::NiPoint3;
use crate::native::Real;
use builder_detail::closest_triangle_point_entry;
use engine_core::ptr::{Field, Ptr};
use layout::{
    AStarQueue, AStarSearch, Arc, CombatCoverLocation, Counter, CoverReservationInfo, CutterEdge,
    EdgeLocation, EdgePair, MeshEdge, NavMesh, NavMeshGrid, NavMeshInfo, NavMeshPortal,
    NavMeshTriangle, PathingCoverLocation, PathingLOSGridMap, PathingLOSMap, PathingLocation,
    PathingRequest, PathingRequestClosePoint, PathingRequestCover, PathingRequestCoveredMove,
    PathingRequestFlee, PathingRequestHide, PathingRequestLOS, PathingRequestOptimalLocation,
    PathingRequestSafeStraightLine, PathingSolution, Point2, SearchLocation, SimpleArray, SortNode,
    Sphere, TeleportPath,
};
use navmesh_bounds::NavMeshBounds;
use navmeshrender::NavMeshRender;
use raycast::{PathingSearchRayCast, RayCastPath, RayCastPathRequest};
use smoother_pov::{walk_arc_entry, walk_arc_fits_entry};

pub mod activation_listener;
pub mod area_point_test;
pub mod array_destructors;
pub mod arrays;
pub mod avoid_node;
pub mod builder_accessors;
pub mod builder_arrays;
pub mod builder_build;
pub mod builder_detail;
pub mod builder_nodes;
pub mod builder_path;
pub mod builder_run;
pub mod builder_segments;
pub mod circle;
pub mod cover_request;
pub mod covered_move;
pub mod element_array;
pub mod geometry;
pub mod info_search;
pub mod layout;
pub mod loadsave;
pub mod location;
pub mod lock_free_queue;
pub mod los;
pub mod los_grid;
pub mod los_map;
pub mod los_request;
pub mod manager_arrays;
pub mod manager_events;
pub mod manager_lists;
pub mod manager_messages;
pub mod manager_result;
pub mod manager_state;
pub mod mark_set;
pub mod max_cost;
pub mod mesh_util;
pub mod message_queue;
pub mod navmesh;
pub mod navmesh_arrays;
pub mod navmesh_bounds;
pub mod navmesh_members;
pub mod navmesh_misc;
pub mod navmesh_records;
pub mod navmesh_search;
pub mod navmeshmath;
pub mod navmeshrender;
pub mod navsearch;
pub mod ni_pointer_map;
pub mod obstacle;
pub mod obstacle_callbacks;
pub mod obstacle_containers;
pub mod obstacle_data;
pub mod obstacle_debug;
pub mod obstacle_geometry;
pub mod obstacle_listener_ctors;
pub mod obstacle_listeners;
pub mod obstacle_lists;
pub mod obstacle_manager;
pub mod obstacle_maps;
pub mod obstacle_ops;
pub mod obstacle_update;
pub mod path_arrays;
pub mod path_holders;
pub mod pathbuilder;
pub mod pathfind;
pub mod pathfind_accessors;
pub mod pathfind_cover;
pub mod pathfind_dispatch;
pub mod pathfind_paths;
pub mod pathfind_points;
pub mod pathfind_query;
pub mod pathfind_solvers;
pub mod pause_control;
pub mod placement_new;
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
pub mod raycast;
pub mod request;
pub mod request_scan;
pub mod requests;
pub mod routing;
pub mod scrap_records;
pub mod search;
pub mod search_flee;
pub mod search_variants;
pub mod simple_arrays;
pub mod slpoint;
pub mod smoother;
pub mod smoother_arrays;
pub mod smoother_pov;
pub mod solution;
pub mod static_queue;
pub mod storage;
pub mod task_data;
pub mod task_group;
pub mod task_messages;
pub mod tasklet;
pub mod teleport;
pub mod teleport_door;
pub mod triangle;
pub mod virtual_node;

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
        (0x006c_db40, closest_triangle_point_entry as AbiFn),
        entry!(0x006d_fba0, navmesh_info_map::info_array_rebuild(Ptr, Ptr)),
        entry!(0x006d_fcb0, navmesh_info_map::info_item_new(Ptr, u32, u32) -> Ptr),
        entry!(0x006b_82e0, navmesh_info_map::cell_map_base_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_82b0, navmesh_info_map::world_map_base_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_8280, navmesh_info_map::info_map_base_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_7e80, navmesh_info_map::cell_map_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_7e50, navmesh_info_map::world_map_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_7e20, navmesh_info_map::info_map_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_81f0, navmesh_info_map::cell_map_dtor(Ptr)),
        entry!(0x006b_80d0, navmesh_info_map::world_map_dtor(Ptr)),
        entry!(0x006b_7fd0, navmesh_info_map::info_map_dtor(Ptr)),
        entry!(0x006b_8250, navmesh_info_map::cell_map_base_dtor(Ptr)),
        entry!(0x006b_8130, navmesh_info_map::world_map_base_dtor(Ptr)),
        entry!(0x006b_8030, navmesh_info_map::info_map_base_dtor(Ptr)),
        entry!(0x006b_7df0, navmesh_info_map::cell_map_new(Ptr, u32) -> Ptr),
        entry!(0x006b_7dc0, navmesh_info_map::world_map_new(Ptr, u32) -> Ptr),
        entry!(0x006b_8160, navmesh_info_map::cell_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006b_8060, navmesh_info_map::world_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006b_7eb0, navmesh_info_map::info_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006b_7f20, navmesh_info_map::map_step(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00695230, navmesh_loadsave::obstacle_array_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006950f0, navmesh_loadsave::door_portal_array_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006950a0, navmesh_loadsave::int_array_scalar_deleting_dtor(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x00695040, navmesh_loadsave::copy_closed_doors(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694fe0, navmesh_loadsave::copy_obstacles(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694f80, navmesh_loadsave::copy_unsigned_shorts(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694f20, navmesh_loadsave::copy_edge_infos(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694ea0, navmesh_loadsave::copy_triangles(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694e30, navmesh_loadsave::copy_vertices(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x00694e10, navmesh_loadsave::int_array_dtor(Ptr<SimpleArray>)),
        entry!(0x00694de0, navmesh_loadsave::int_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x00694d30, navmesh_loadsave::pov_map_get_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00694c50, navmesh_loadsave::pov_map_set_at(Ptr, u16, u32)),
        entry!(0x00694b10, navmesh_loadsave::edge_info_array_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006949d0, navmesh_loadsave::triangle_array_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x00694890, navmesh_loadsave::vertex_array_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006947e0, navmesh_loadsave::obstacle_map_get_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x006946a0, navmesh_loadsave::obstacle_map_set_at(Ptr, u16, u32)),
        entry!(0x00694660, navmesh_loadsave::clamp_u16(Ptr, u16, u16)),
        entry!(0x00694620, navmesh_loadsave::mesh_set_altered(Ptr<NavMesh>, u32)),
        entry!(0x0069_4500, navmesh_loadsave::set_disable_nav_mesh(u32, u8) -> bool),

        entry!(0x0069_42e0, navmesh_loadsave::copy_into_other(Ptr<NavMesh>, Ptr)),
        entry!(0x0069_42c0, navmesh_loadsave::mesh_set_form_id(Ptr<NavMesh>, u32)),
        entry!(
            0x0069_41c0,
            navmesh_loadsave::group_record_for(Ptr<NavMesh>, Ptr, Ptr)
        ),
        entry!(
            0x0069_40e0,
            navmesh_loadsave::group_record_matches(Ptr<NavMesh>, Ptr, u8, u8) -> bool
        ),
        entry!(0x0069_4090, navmesh_loadsave::set_listed(Ptr<NavMesh>, u8)),
        entry!(0x0069_3fe0, navmesh_loadsave::set_flag_20(Ptr<NavMesh>, u8)),
        entry!(
            0x0069_3f30,
            navmesh_loadsave::get_form_detailed_string(Ptr<NavMesh>, Ptr)
        ),
        entry!(0x0069_3ef0, navmesh_loadsave::info_flag_10(Ptr, bool)),
        entry!(0x0069_3e60, navmesh_loadsave::flags_800_20_follow_up(Ptr<NavMesh>)),
        entry!(0x0069_3dc0, navmesh_loadsave::data_chunk_byte_swap(Ptr)),
        entry!(0x0069_3db0, navmesh_loadsave::entry_size_old() -> u32),
        entry!(0x0069_3d10, navmesh_loadsave::entry_size_v5(Ptr) -> u32),
        entry!(0x0069_3cf0, navmesh_loadsave::entry_size_tail(Ptr) -> u32),
        entry!(0x0069_3cd0, navmesh_loadsave::entry_size_v9(Ptr) -> u32),
        entry!(0x0069_3c10, navmesh_loadsave::triangle_byte_swap(Ptr<NavMeshTriangle>)),
        entry!(0x0069_3bd0, navmesh_loadsave::set_bits_13_15(Ptr<NavMeshTriangle>, u16)),
        entry!(0x0069_3bb0, navmesh_loadsave::toggle_flag_10(Ptr<NavMeshTriangle>)),
        entry!(0x0069_2950, navmesh_loadsave::nav_mesh_load(Ptr<NavMesh>, Ptr) -> bool),
        entry!(
            0x005e_ee80,
            navmesh_loadsave::unsigned_short_set_size(Ptr<SimpleArray>, u32, bool)
        ),
        entry!(0x006b_6740, navmesh_info_map::save(Ptr)),
        entry!(0x006b_6580, navmesh_info_map::update(Ptr) -> u8),
        entry!(0x006b_6c60, navmesh_info_map::check_map(Ptr)),
        entry!(0x006b_7b70, navmesh_info_map::remove_from_cell_key_map(Ptr, u32)),
        entry!(0x006b_7910, navmesh_info_map::list_all(Ptr, Ptr)),
        entry!(0x006b_7770, navmesh_info_map::cell_of(Ptr) -> u32),
        entry!(0x006b_6a00, navmesh_info_map::delete_nav_mesh_info(Ptr, u32)),
        entry!(0x006b_6990, navmesh_info_map::remove_nav_mesh_info(Ptr, u32)),
        entry!(0x006b_6940, navmesh_info_map::add_nav_mesh_info(Ptr, u32)),
        entry!(0x006b_6910, navmesh_info_map::compare_form(Ptr, Ptr) -> u32),
        entry!(0x006b_63c0, navmesh_info_map::init_item(Ptr)),
        entry!(0x006b_6b20, navmesh_info_map::clear(Ptr)),
        entry!(0x006b_68b0, navmesh_info_map::form_step(Ptr, u8)),
        entry!(0x006b_7cb0, navmesh_info_map::check_arrays(Ptr) -> bool),
        entry!(0x006b_7980, navmesh_info_map::add_to_cell_key_map(Ptr, u32)),
        entry!(0x006b_78b0, navmesh_info_map::interior_array(Ptr, Ptr) -> u32),
        entry!(0x006b_7b30, navmesh_info_map::cell_key_of(Ptr) -> u32),
        entry!(0x006b_77b0, navmesh_info_map::cast_cell(Ptr) -> u32),
        entry!(0x006b_7d90, navmesh_info_map::info_map_ctor(Ptr, u32) -> Ptr),
        entry!(0x006b_5c30, navmesh_info_map::construct(Ptr) -> Ptr),
        entry!(0x009d_9ee0, teleport::copy_to_9d9ee0(Ptr, Ptr)),
        entry!(
            0x006f_4c40,
            teleport::doors_init(Ptr<SimpleArray>, u32, u32)
        ),
        entry!(
            0x006f_4c10,
            teleport::doors_delete_4c10(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_4be0,
            teleport::spaces_delete_4be0(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_4bb0, teleport::doors_allocate_4bb0(Ptr, u32) -> Ptr),
        entry!(0x006f_4b90, teleport::doors_array_dtor(Ptr<SimpleArray>)),
        entry!(
            0x006f_4b60,
            teleport::doors_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_4b40, teleport::spaces_array_dtor(Ptr<SimpleArray>)),
        entry!(
            0x006f_4b10,
            teleport::spaces_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_49c0,
            teleport::teleport_path_compute_length(Ptr<TeleportPath>) -> f64
        ),
        entry!(0x006f_4990, teleport::teleport_path_clear(Ptr<TeleportPath>)),
        entry!(0x006f_4930, teleport::teleport_path_dtor(Ptr<TeleportPath>)),
        entry!(
            0x006f_48b0,
            teleport::teleport_path_new(Ptr<TeleportPath>) -> Ptr<TeleportPath>
        ),
        entry!(0x006f_31c0, smoother::avoid_simple_array_new_31c0(Ptr) -> Ptr),
        entry!(
            0x006f_30b0,
            smoother::avoid_scrap_delete_30b0(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_3080,
            smoother::avoid_simple_delete_3080(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_3050,
            smoother::location_scrap_delete_3050(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_3020,
            smoother::bounds_edge_scrap_delete_3020(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2ff0,
            smoother::bounds_edge_simple_delete_2ff0(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2fc0,
            smoother::unique_vert_scrap_delete_2fc0(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2f90,
            smoother::unique_vert_simple_delete_2f90(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2f60,
            smoother::path_edge_scrap_delete_2f60(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2f30,
            smoother::path_edge_simple_delete_2f30(Ptr, u32) -> Ptr
        ),
        entry!(
            0x006f_2ed0,
            smoother::avoid_scrap_realloc_2ed0(Ptr, u32, u32) -> u32
        ),
        entry!(
            0x006f_2ea0,
            smoother::avoid_scrap_allocate_2ea0(Ptr, u32) -> u32
        ),
        entry!(0x006f_2e40, smoother::avoid_scrap_array_dtor_2e40(Ptr)),
        entry!(0x006f_2d80, smoother::avoid_scrap_array_new_2d80(Ptr) -> Ptr),
        entry!(0x006f_2d20, smoother::avoid_push_2d20(Ptr, Ptr) -> u32),
        entry!(0x006f_2ca0, smoother::bool_scrap_array_new_2ca0(Ptr, u32) -> Ptr),
        entry!(
            0x006f_2c40,
            smoother::location_scrap_realloc_2c40(Ptr, u32, u32) -> u32
        ),
        entry!(
            0x006f_2c10,
            smoother::location_scrap_allocate_2c10(Ptr, u32) -> u32
        ),
        entry!(0x006e_d4e0, smoother::element_delete_ed4e0(Ptr, u32) -> Ptr),
        entry!(0x006e_d220, smoother::smoother_dtor_d220(Ptr)),
        entry!(
            0x006f_2e20,
            smoother::avoid_buffer_realloc_2e20(Ptr, u32, u32) -> u32
        ),
        entry!(0x006f_2e00, smoother::avoid_array_dtor_2e00(Ptr)),
        entry!(0x006f_3320, search::array_init_sized(Ptr<SimpleArray>, u32, u32)),
        entry!(0x006f_3280, search::construct_elements_10(Ptr, u32, u32)),
        entry!(0x006f_31f0, search::array_push(Ptr<SimpleArray>) -> u32),
        entry!(0x006e_7650, search::cache_new(Ptr) -> Ptr),
        entry!(0x006e_7620, search::thread_heap_alloc(u32, u32) -> u32),
        entry!(0x006a_1a00, pov_search::array_ctor_remove_index(Ptr) -> Ptr),
        entry!(0x006a_19b0, pov_search::array_ctor_vert_array(Ptr, u32) -> Ptr),
        entry!(0x006a_1920, pov_search::reserve_one(Ptr) -> u32),
        entry!(0x006a_1900, pov_search::byte_span_40(Ptr, u32, u32) -> u32),
        entry!(0x006a_18b0, pov_search::array_ctor_link(Ptr) -> Ptr),
        entry!(0x006a_1860, pov_search::array_ctor_node(Ptr) -> Ptr),
        entry!(0x006a_1720, pov_search::set_size(Ptr, u32, u8)),
        entry!(0x006a_16d0, pov_search::array_ctor_pov_array(Ptr) -> Ptr),
        entry!(0x006a_1630, pov_search::run_search(Ptr, u32, u32, u8) -> bool),
        entry!(0x006a_15b0, pov_search::astar_dtor(Ptr)),
        entry!(0x006a_1500, pov_search::astar_ctor(Ptr) -> Ptr),
        entry!(0x006a_14b0, pov_search::array_ctor_pov(Ptr) -> Ptr),
        entry!(0x006a_1460, pov_search::contains_key(Ptr, u32) -> bool),
        entry!(0x006a_1330, pov_search::draw_line(Ptr, Ptr, u32)),
        entry!(0x006a_1180, pov_search::draw_arc(Ptr, f32, Ptr, Ptr, u32, u32)),
        entry!(0x006a_0ef0, pov_search::check_segment_against_navmesh(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006a_0c50, pov_search::check_arc_against_navmesh2(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, Ptr) -> bool),
        entry!(0x006a_0ac0, pov_search::segment_cost(Ptr, u32, u32, u32, u32) -> f64),
        entry!(0x006a_0940, pov_search::arc_cost(Ptr, u32, u32, u32, u32, u32, u32, u32) -> f64),
        entry!(0x006a_08d0, pov_search::set_node_data(Ptr, Ptr, u32, u32, u32)),
        entry!(0x006a_08a0, pov_search::is_goal_node(Ptr, Ptr) -> bool),
        entry!(0x006a_0840, pov_search::angle_of(Ptr) -> f64),
        entry!(0x006a_07a0, pov_search::segment_angle(Ptr, f32) -> f64),
        entry!(0x006a_06f0, pov_search::orders_by_angle(Ptr, Ptr) -> bool),
        entry!(0x006a_0580, pov_search::rotate_back(Ptr, Ptr) -> Ptr),
        entry!(0x006a_0520, pov_search::rotate(Ptr, Ptr) -> Ptr),
        entry!(0x0069_f9d0, pov_search::get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0069_f010, pov_search::run_pov_search(Ptr, Ptr, Ptr, Ptr, u32, u32) -> bool),
        entry!(0x0069_efa0, pov_search::pov_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0069_e3b0, pov_search::build_pov_list_for_triangles(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0069_e2c0, pov_search::pov_ctor(Ptr) -> Ptr),
        entry!(0x0069_e200, pov_search::dtor_body(Ptr)),
        entry!(0x0069_e1d0, pov_search::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006b_fd10, obstacle_cutter::edge_scrap_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_fce0, obstacle_cutter::edge_simple_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_fcb0, obstacle_cutter::vertex_scrap_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_fc80, obstacle_cutter::vertex_simple_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_fc40, obstacle_cutter::copy_portal_pair(Ptr, Ptr) -> Ptr),
        entry!(0x006b_fc10, obstacle_cutter::portal_edge_swap_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_fbe0, obstacle_cutter::bounds_triangle_info_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006b_c3e0, obstacle_cutter::undo_nav_mesh_from_obstacle_undo_data(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_bd30, obstacle_cutter::split_nav_mesh_from_obstacle(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_d540, obstacle_cutter::split_edges(Ptr)),
        entry!(0x0049_c250, obstacle_cutter::obstacle_map_remove_at(Ptr, u16) -> bool),
        entry!(0x0061_bf70, obstacle_cutter::edge_handle_array_remove(Ptr, u32, u8)),
        entry!(0x006b_e120, obstacle_cutter::fill_cut_with_triangles(Ptr) -> bool),
        entry!(0x006b_e950, obstacle_cutter::collect_outer_portals(Ptr, Ptr)),
        entry!(0x006b_cc60, obstacle_cutter::build_border_edges(Ptr)),
        entry!(0x006b_ca20, obstacle_cutter::save_new_neighbours(Ptr, Ptr)),
        entry!(0x006b_df50, obstacle_cutter::close_triangles_between_open_edges(Ptr)),
        entry!(0x006b_dcb0, obstacle_cutter::remove_invalid_edges(Ptr)),
        entry!(0x006b_de50, obstacle_cutter::join_flagged_vertices(Ptr)),
        entry!(0x006b_c940, obstacle_cutter::fold_triangle_levels(Ptr) -> u32),
        entry!(0x006b_e830, obstacle_cutter::link_triangles_across_edges(Ptr)),
        entry!(0x006b_e770, obstacle_cutter::set_triangle_levels(Ptr)),
        entry!(0x006b_e6f0, obstacle_cutter::remove_recorded_entries(Ptr)),
        entry!(0x006b_e660, obstacle_cutter::record_flagged_vertices(Ptr)),
        entry!(0x006b_eb80, obstacle_cutter::restore_added_triangles(Ptr)),
        entry!(0x006b_ec20, obstacle_cutter::reset_navmesh(Ptr)),
        entry!(0x006b_f2a0, obstacle_cutter::vertex_inside_cut(Ptr, Ptr) -> bool),
        entry!(0x006b_f340, obstacle_cutter::edge_should_drop(Ptr, Ptr) -> bool),
        entry!(0x006b_c300, obstacle_cutter::obstacle_undo_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x006b_c330, obstacle_cutter::undo_data_dtor(Ptr)),
        entry!(0x006b_c230, obstacle_cutter::undo_data_ctor(Ptr) -> Ptr),
        entry!(0x006b_f710, obstacle_cutter::portal_edge_swap_array_dtor(Ptr)),
        entry!(0x006b_f6c0, obstacle_cutter::bounds_triangle_info_array_dtor(Ptr)),
        entry!(0x006b_f6e0, obstacle_cutter::portal_edge_swap_array_ctor(Ptr) -> Ptr),
        entry!(0x006b_f690, obstacle_cutter::bounds_triangle_info_array_ctor(Ptr, u32, u32) -> Ptr),
        entry!(0x006b_fad0, obstacle_cutter::edge_scrap_array_dtor(Ptr)),
        entry!(0x006b_f890, obstacle_cutter::vertex_scrap_array_dtor(Ptr)),
        entry!(0x006b_fa10, obstacle_cutter::edge_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006b_f7d0, obstacle_cutter::vertex_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006b_bc30, obstacle_cutter::scrap_heap_ctor(Ptr) -> Ptr),
        entry!(0x006b_bc50, obstacle_cutter::cutter_dtor(Ptr)),
        entry!(0x006b_bb80, obstacle_cutter::cutter_ctor(Ptr) -> Ptr),
        entry!(
            0x006a_9a70,
            search_flee::flee_is_goal_node(Ptr<search_flee::NavMeshSearchFlee>, Ptr<search_flee::AStarNode>) -> bool
        ),

        entry!(
            0x006a_9620,
            search_flee::flee_get_node_connections(Ptr<search_flee::NavMeshSearchFlee>, Ptr<search_flee::AStarNode>, Ptr) -> bool
        ),
        entry!(
            0x006a_9580,
            search_flee::flee_set_node_data(Ptr<search_flee::NavMeshSearchFlee>, Ptr<search_flee::AStarNode>, Ptr, u16)
        ),
        entry!(
            0x006a_92e0,
            search_flee::flee_build_node_path(Ptr<search_flee::NavMeshSearchFlee>, Ptr, Ptr, Ptr, u32) -> bool
        ),
        entry!(0x006a_b180, los::los_is_goal_node(Ptr, Ptr) -> bool),
        entry!(0x006a_acb0, los::los_get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006a_ac10, los::los_set_node_data(Ptr, Ptr, u32, u32)),
        entry!(0x006a_a780, los::los_build_node_path(Ptr, u32, Ptr, u32, u32) -> bool),
        entry!(0x006e_3de0, requests::avoid_array_init(Ptr, u32, u32)),
        entry!(0x006e_3c60, requests::avoid_array_base_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_3c40, requests::avoid_array_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006e_3c10, requests::avoid_array_allocate(Ptr, u32) -> u32),
        entry!(0x006e_3ad0, requests::avoid_array_set_size(Ptr, u32, u8)),
        entry!(0x006e_3ab0, requests::avoid_array_base_dtor(Ptr)),
        entry!(0x006e_3a80, requests::avoid_array_base_new(Ptr) -> Ptr),
        entry!(0x006e_3a50, requests::scalar_delete_3a50(Ptr, u32) -> Ptr),
        entry!(0x006e_39d0, requests::avoid_array_dtor(Ptr)),
        entry!(0x006e_3960, requests::avoid_array_new(Ptr) -> Ptr),
        entry!(0x006e_38d0, requests::init_load_game(Ptr, u32)),
        entry!(0x006e_38b0, requests::avoid_array_derived_dtor(Ptr)),
        entry!(0x006e_3880, requests::avoid_array_derived_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_3850, requests::avoid_array_derived_new(Ptr) -> Ptr),
        entry!(0x006e_34f0, requests::request_load_game(Ptr, u32)),
        entry!(0x006e_3230, requests::request_save_game(Ptr, u32)),
        entry!(0x006e_2f80, requests::create_pathing_request(u32) -> Ptr),
        entry!(0x006e_2be0, requests::print_debug_text(Ptr, u32)),
        entry!(0x006e_2bb0, requests::set_initial_heading(Ptr, f32)),
        entry!(0x006e_2b90, requests::set_can_fly(Ptr, u8)),
        entry!(0x006e_2b70, requests::set_can_swim(Ptr, u8)),
        entry!(0x006e_2b50, requests::set_cant_open_doors(Ptr, u8)),
        entry!(0x006e_2b20, requests::set_lock_data_from_actor(Ptr, u32)),
        entry!(0x006e_29f0, requests::fill_from_actor(Ptr, u32)),
        entry!(0x006e_29d0, requests::set_smoothing_randomness(Ptr, f32)),
        entry!(0x006e_29b0, requests::set_lock_data(Ptr, u32)),
        entry!(0x006e_2980, requests::set_center(Ptr, u32, f32)),
        entry!(0x006e_2960, requests::set_goal_z_delta(Ptr, f32)),
        entry!(0x006e_2750, requests::request_copy_to(Ptr, Ptr)),
        entry!(0x006e_26a0, requests::request_copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x006e_2620, requests::request_dtor(Ptr)),
        entry!(0x006e_25e0, requests::request_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_25d0, requests::default_target_radius() -> f32),
        entry!(0x006e_2420, requests::request_construct(Ptr) -> Ptr),
        entry!(0x006d_c070, pathfind::cover_array_init(Ptr, u32, u32)),

        entry!(0x006d_bd90, pathfind_solvers_b::cover_location_array_add(Ptr, Ptr) -> u32),
        entry!(0x006d_bcc0, pathfind_array_deleters::navmesh_tri_handle_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006d_bc90, pathfind_array_entries::crossed_triangle_scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006d_bc60, pathfind_array_entries::crossed_triangle_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006d_bc30, pathfind_array_entries::float_scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006d_bc00, pathfind_array_entries::float_simple_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006d_bbb0, pathfind_array_entries::assign_tri_fan(Ptr, Ptr) -> Ptr),
        entry!(0x006d_bb80, pathfind_array_entries::tri_fan_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006d_bb40, pathfind_array_deleters::candidate_entry_assign(Ptr, Ptr) -> Ptr),
        entry!(0x006d_bb10, pathfind_array_deleters::fast_navmesh_edge_proxy_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006d_bae0, pathfind_array_deleters::pathing_node_scrap_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006d_bab0, pathfind_array_deleters::pathing_node_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006d_ba80, pathfind_array_deleters::pathing_cover_location_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006d_ba10, pathfind_array_deleters::tri_handle_array_dtor(Ptr)),
        entry!(0x006d_b9e0, pathfind_array_deleters::tri_handle_array_ctor(Ptr) -> Ptr),
        entry!(0x006d_b950, pathfind_array_deleters::crossed_triangle_scrap_array_dtor(Ptr)),
        entry!(0x006d_b890, pathfind_solvers_b::crossed_triangle_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006d_b7a0, pathfind_solvers_b::float_scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006d_b540, pathfind_solvers_c::float_array_insert(Ptr, u32, Ptr)),
        entry!(0x006d_b4d0, pathfind_array_deleters::tri_fan_array_dtor(Ptr)),
        entry!(0x006d_b4a0, pathfind_cover_arrays::tri_fan_array_ctor(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006d_b450, pathfind_solvers_a::path_point_array_add(Ptr, Ptr) -> u32),
        entry!(0x006d_b400, pathfind_solvers_b::candidate_array_add(Ptr, Ptr) -> u32),
        entry!(0x006d_b3e0, pathfind_cover_arrays::candidate_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006d_b3b0, pathfind_cover_arrays::candidate_array_ctor(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006d_b350, pathfind_solvers_a::scrap_array_destruct(Ptr)),
        entry!(0x006d_b290, pathfind_solvers_b::scrap_array_ctor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006d_b140, pathfind::path_array_remove(Ptr, u32, u32, bool)),
        entry!(0x006d_b0d0, pathfind_cover_arrays::path_array_set_reserved_size(Ptr<SimpleArray>, u32)),
        entry!(0x006d_b0b0, pathfind_cover_arrays::cover_location_array_reallocate(Ptr<SimpleArray>, Ptr, u32) -> u32),
        entry!(0x006d_b060, pathfind_cover_arrays::cover_location_array_allocate(Ptr<SimpleArray>, u32) -> Ptr),
        entry!(0x006d_af20, pathfind::cover_array_insert(Ptr, u32, Ptr)),
        entry!(0x006d_aeb0, pathfind_cover_arrays::cover_location_array_set_reserved_size(Ptr<SimpleArray>, u32)),
        entry!(0x006d_ae90, pathfind_cover_arrays::cover_location_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006d_ae60, pathfind_cover_arrays::cover_location_array_ctor(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006d_ae00, pathfind_cover_arrays::add_entry_16(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006d_adb0, pathfind_cover_objects::avoid_node_array_assign(Ptr, u32) -> Ptr),
        entry!(0x006d_ad70, pathfind_solvers_a::request_base_destruct(Ptr)),
        entry!(0x006d_ad40, pathfind_misc::copy_point_to_b0(Ptr, Ptr<NiPoint3>)),
        entry!(0x006d_a7c0, pathfind::profile_pathing(Ptr, Ptr, u32, u32) -> f32),
        entry!(0x006d_a420, pathfind::first_tangent_back(Ptr, f32, Ptr, f32) -> Ptr),
        entry!(
            0x006d_99a0,
            pathfind::build_first_tangent(Ptr, f32, Ptr, Ptr, f32) -> Ptr
        ),
        entry!(0x006d_9830, pathfind_solvers_c::nav_mesh_z_for_location(Ptr, Ptr) -> bool),
        entry!(0x006d_97b0, pathfind_solvers_b::get_nav_mesh_z_for_location(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_9480, pathfind::no_open_edge_near(Ptr, f32) -> bool),
        entry!(0x006d_93d0, pathfind_misc::boxes_overlap(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
        entry!(0x006d_9350, pathfind_solvers_b::query_cell_form(Ptr, u32, f32, Ptr) -> u32),
        entry!(0x006d_91d0, pathfind_solvers_c::fill_navmesh_list(Ptr) -> bool),
        entry!(0x006d_9100, pathfind_solvers_b::get_navmesh_normal_for_location(Ptr, Ptr) -> bool),
        entry!(
            0x006d_8a40,
            pathfind::collect_navmeshes(Ptr, f32, Ptr, bool) -> bool
        ),
        entry!(0x006d_8a20, pathfind_misc::collect_own_navmesh(Ptr, f32, Ptr) -> bool),
        entry!(0x006d_8a00, pathfind_misc::collect_navmeshes(Ptr, f32, Ptr) -> bool),
        entry!(0x006d_89d0, pathfind_misc::fill_score_entry(Ptr, u32, u8) -> Ptr),
        entry!(0x006d_89b0, pathfind_misc::navmesh_slot(Ptr<layout::PathingLOSMap>, u32) -> Ptr),
        entry!(0x006d_8990, pathfind_los_fields::navmesh_count(Ptr<PathingLOSMap>) -> u32),
        entry!(0x006d_8970, pathfind_los_fields::set_triangle_score(Ptr<PathingLOSMap>, u32, u8)),
        entry!(0x006d_8910, pathfind_cover_objects::open_edge_count(Ptr, u16) -> u8),
        entry!(
            0x006d_7f40,
            pathfind::score_los_map(Ptr, Ptr, bool, f32, f32) -> bool
        ),
        entry!(0x006d_7f00, pathfind_los_fields::radius_above_zero(Ptr<PathingLOSGridMap>) -> bool),
        entry!(0x006d_7ee0, pathfind_los_fields::triangle_score(Ptr<PathingLOSMap>, u32) -> u8),
        entry!(0x006d_7ca0, pathfind::refresh_los_grid_map(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_7a40, pathfind::find_closest_reachable_location(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x006d_7a20, pathfind_cover_objects::holder_differs(Ptr, Ptr) -> bool),
        entry!(0x0069_2740, navmesh_members::avoid_node_array_init(Ptr<SimpleArray>, u32, u32)),

        entry!(0x0069_21d0, navmesh_members::avoid_node_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_21a0, navmesh_members::obstacle_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_2170, navmesh_members::pov_map_base_scalar_delete(Ptr<Counter>, u32) -> Ptr<Counter>),
        entry!(0x0069_2140, navmesh_members::closed_door_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_2110, navmesh_members::door_portal_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_20e0, navmesh_members::edge_info_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_20b0, navmesh_members::triangle_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_2080, navmesh_members::vertex_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x0069_2050, navmesh_members::obstacle_map_scalar_delete(Ptr<Counter>, u32) -> Ptr<Counter>),
        entry!(0x0069_2000, navmesh_members::avoid_node_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x0069_1fe0, navmesh_members::avoid_node_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1fb0, navmesh_members::avoid_node_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1f90, navmesh_members::obstacle_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1f60, navmesh_members::obstacle_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1f30, navmesh_members::pov_map_release_item(Ptr<Counter>, Ptr)),
        entry!(0x0069_1f00, navmesh_members::pov_map_base_drop(Ptr<Counter>)),
        entry!(0x0069_1ea0, navmesh_members::pov_map_drop(Ptr<Counter>)),
        entry!(0x0069_1e70, navmesh_members::pov_map_set_value(Ptr<Counter>, Ptr, u16, u32)),
        entry!(0x0069_1de0, navmesh_members::pov_map_base_new(Ptr<Counter>, u32) -> Ptr<Counter>),
        entry!(0x0069_1dc0, navmesh_members::closed_door_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1d90, navmesh_members::closed_door_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1d70, navmesh_members::door_portal_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1d40, navmesh_members::door_portal_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1c10, navmesh_members::edge_info_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x0069_1bf0, navmesh_members::edge_info_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1bc0, navmesh_members::edge_info_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1b60, navmesh_members::triangle_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x0069_1b40, navmesh_members::triangle_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1b10, navmesh_members::triangle_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1ab0, navmesh_members::vertex_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x0069_1a90, navmesh_members::vertex_array_drop(Ptr<SimpleArray>)),
        entry!(0x0069_1a60, navmesh_members::vertex_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x0069_1930, navmesh_members::obstacle_map_set_value(Ptr<Counter>, Ptr, u16, Ptr)),
        entry!(0x0069_18c0, navmesh_members::map_base_new(Ptr<Counter>, u32) -> Ptr<Counter>),
        entry!(0x006c_efa0, builder_arrays::clear_virtual_nodes(Ptr<SimpleArray>, bool)),
        entry!(0x006c_ef10, builder_arrays::virtual_node_add_slot(Ptr<SimpleArray>) -> u32),
        entry!(0x006c_eea0, builder_arrays::reserve_links(Ptr<SimpleArray>, u32)),
        entry!(0x006c_ee30, builder_arrays::reserve_spaces(Ptr<SimpleArray>, u32)),
        entry!(0x006c_ee10, builder_arrays::edge_element(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006c_edf0, builder_arrays::first_edge(Ptr<SimpleArray>) -> u32),
        entry!(0x006c_edd0, builder_arrays::last_location(u32) -> u32),
        entry!(0x006c_edb0, builder_arrays::last_link(Ptr<SimpleArray>) -> u32),
        entry!(0x006c_ed90, builder_arrays::last_space(Ptr<SimpleArray>) -> u32),
        entry!(0x006c_ed70, builder_arrays::first_space(Ptr<SimpleArray>) -> u32),
        entry!(0x006c_ed60, builder_arrays::ret_true(u32, u32, u32, u32, u32) -> bool),
        entry!(0x006c_d8a0, builder_detail::smooth(Ptr<pathbuilder::PathBuilder>, u32, u32, u32, u32, u32) -> bool),
        entry!(0x006c_d880, builder_detail::set_search_word(u32, u32)),
        entry!(0x006c_d670, builder_detail::run_navmesh_search(Ptr<pathbuilder::PathBuilder>, u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x006c_d650, builder_detail::los_filter_new(u32) -> u32),
        entry!(0x006c_d5a0, builder_detail::water_filter_new(u32) -> u32),
        entry!(0x006c_d1f0, builder_detail::direct_line(Ptr<pathbuilder::PathBuilder>, u32, u32) -> bool),
        entry!(0x006c_ec40, builder_path::build_plain_segment(Ptr<pathbuilder::PathBuilder>, u32, u32) -> bool),
        entry!(0x006c_c5a0, builder_path::set_door_flag(u32, bool)),
        entry!(0x006c_c560, builder_path::set_teleport_door(u32, u32)),
        // Written but not registered until tests drive their main paths (callers reach them by
        // address): the detailed build 006ca0e0, 006ca500, 006ca850, 006caa40, 006cac90, 006cb050,
        // 006cb950, 006cc5e0, 006cde50 and 006ce2d0, and 006d3b40, 006d4120 and 006d4570.
        entry!(0x006c_b900, builder_segments::edge_copy(u32, u32) -> u32),
        entry!(0x006c_b6a0, builder_segments::pull_end_onto_edge(Ptr<pathbuilder::PathBuilder>, u32, u32, u32) -> bool),
        entry!(0x006c_b4c0, builder_segments::build_straight_path_using_ray_casts(Ptr<pathbuilder::PathBuilder>, u32, u32, u32) -> i32),
        entry!(0x006c_b3a0, builder_segments::ray_cast_request_new(u32) -> u32),
        entry!(0x006c_ac70, builder_segments::node_has_flag_2(u32) -> bool),
        entry!(0x006c_e8b0, builder_build::build_nav_mesh_info_path_in_space(Ptr<pathbuilder::PathBuilder>, u32, u32, u32, u32) -> bool),
        entry!(0x006c_e7e0, builder_build::add_virtual_pathing_node(u32, u32, u32) -> u32),
        entry!(0x006c_9b20, builder_build::build_teleport_door_path(Ptr<pathbuilder::PathBuilder>) -> bool),
        entry!(0x006c_94c0, builder_build::build_nav_mesh_info_path(Ptr<pathbuilder::PathBuilder>, u32, u32) -> bool),
        entry!(0x006d_74c0, pathfind_query::fn_006d74c0(Ptr, Ptr, u32, u32, Ptr, Ptr) -> bool),
        entry!(0x006d_7490, pathfind_misc::check_line_of_sight(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_7350, pathfind_solvers_c::check_line_of_sight(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_7110, pathfind_query::pathing_find_point_on_nav_mesh(u32, u32, Ptr, f32, Ptr) -> bool),
        entry!(0x006d_6f80, pathfind_solvers_c::find_closest_point_on_navmesh(u32, u32, Ptr, Ptr) -> bool),
        entry!(0x006d_6ee0, pathfind_cover::set_cover_points(Ptr<PathingCoverLocation>, Ptr, Ptr, Ptr)),
        entry!(0x006d_6e50, pathfind_cover_objects::cover_location_new_at(Ptr<PathingCoverLocation>, u32, u32, u16) -> Ptr<PathingCoverLocation>),
        entry!(0x006d_6e30, pathfind_los_fields::hide_cover(Ptr<PathingRequestCover>) -> u8),
        entry!(0x006d_6e10, pathfind_los_fields::sort_farthest_first(Ptr<PathingRequestCover>) -> u8),
        entry!(0x006d_6df0, pathfind_los_fields::find_behind_target(Ptr<PathingRequestCover>) -> u8),
        entry!(0x006d_6dd0, pathfind_los_fields::find_both_sides(Ptr<PathingRequestCover>) -> u8),
        entry!(0x006d_6db0, pathfind_request_fields::can_crouch(Ptr<PathingRequestCover>) -> u8),
        entry!(0x006d_6d90, pathfind_request_fields::crouch_height(Ptr<PathingRequestCover>) -> f32),
        entry!(0x006d_6d60, pathfind_request_fields::copy_threat(Ptr<PathingRequestCover>, Ptr) -> Ptr),
        entry!(0x006d_62e0, pathfind_paths::fn_006d62e0(Ptr, Ptr) -> u32),
        entry!(0x006d_62c0, pathfind_request_fields::compute_path(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_6200, pathfind_solvers_b::compute_low_path_distance(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_61e0, pathfind_cover_objects::set_avoid_node_array(Ptr, u32)),
        entry!(0x006d_61b0, pathfind_request_fields::store_point(Ptr, Ptr)),
        entry!(0x006d_5490, pathfind_paths::fn_006d5490(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x006d_5420, pathfind_solvers_c::base_solver_run_with_word(Ptr, Ptr, u32) -> u32),
        entry!(0x006d_53b0, pathfind_solvers_a::solve_base_no_arguments(Ptr<PathingRequest>, Ptr) -> u32),
        entry!(0x006d_5340, pathfind_solvers_a::solve_base_with_arguments(Ptr<PathingRequest>, Ptr, u32, u32) -> u32),
        entry!(0x006d_4f70, pathfind_paths::pathing_build_low_path(Ptr, Ptr, Ptr, u32, u32) -> bool),
        entry!(0x006d_4eb0, pathfind_solvers_b::compute_teleport_door_path_length(Ptr, Ptr, f32, u32, u32) -> f32),
        entry!(0x006d_4d20, pathfind_solvers_c::build_teleport_door_path(Ptr, Ptr, Ptr, u32, f32, u32, u32) -> bool),
        entry!(0x006d_4ce0, pathfind_cover_objects::assign_triangle_record(Ptr, Ptr) -> Ptr),
        entry!(0x006d_4550, pathfind_solvers_a::path_point_construct(Ptr) -> Ptr),
        entry!(0x006d_4020, pathfind_array_entries::compare_path_points(Ptr, Ptr) -> i32),
        entry!(0x006d_3ff0, pathfind_request_fields::copy_search_point(Ptr, Ptr)),
        entry!(0x006d_3b20, pathfind_solvers_a::safe_straight_line_destruct(Ptr<PathingRequest>)),
        entry!(0x006d_3b00, pathfind_request_fields::set_target_radius(Ptr<PathingRequest>, f32)),
        entry!(0x006d_3ae0, pathfind_request_fields::set_actor_radius(Ptr<PathingRequest>, f32)),
        entry!(0x006d_3ac0, pathfind_array_entries::set_origin(Ptr, Ptr)),
        entry!(0x006d_3780, pathfind_points::pathing_find_safe_straight_line_path_point(Ptr, Ptr, f32, Ptr) -> bool),
        entry!(0x006d_34d0, pathfind_cover::fn_006d34d0(Ptr<PathingRequest>, Ptr) -> bool),
        entry!(0x006d_33c0, pathfind_solvers_c::random_point_near_origin(Ptr, Ptr)),
        entry!(0x006d_33a0, pathfind_cover::combat_cover_location_destruct(Ptr<CombatCoverLocation>)),
        entry!(0x006d_3370, pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(Ptr<CombatCoverLocation>, u32) -> Ptr<CombatCoverLocation>),
        entry!(0x006d_32e0, pathfind_cover_objects::combat_cover_search_info_new(Ptr) -> Ptr),
        entry!(0x006d_32c0, pathfind_cover_objects::cover_location_destruct(Ptr<PathingCoverLocation>)),
        entry!(0x006d_3280, pathfind_cover::cover_reservation_info_new(Ptr<CoverReservationInfo>) -> Ptr<CoverReservationInfo>),
        entry!(0x006d_3200, pathfind_cover_objects::cover_location_new(Ptr<PathingCoverLocation>) -> Ptr<PathingCoverLocation>),
        entry!(0x006d_3150, pathfind_cover::combat_cover_location_new(Ptr<CombatCoverLocation>) -> Ptr<CombatCoverLocation>),
        entry!(0x006d_3120, pathfind_cover::clear_cover(Ptr<PathingRequestCoveredMove>)),
        entry!(0x006d_3100, pathfind_cover::set_cover_location(Ptr<PathingRequestCoveredMove>, u32)),
        entry!(0x006d_30e0, pathfind_cover::set_cover_search_info(Ptr<PathingRequestCoveredMove>, u32)),
        entry!(0x006d_30b0, pathfind_cover::set_cover_location_point(Ptr, Ptr)),
        entry!(0x006d_2c80, pathfind_solvers::fn_006d2c80(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_23d0, pathfind_solvers::fn_006d23d0(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_1f80, pathfind_solvers::fn_006d1f80(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_1c60, pathfind_solvers::fn_006d1c60(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_1660, pathfind_solvers::fn_006d1660(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_1520, pathfind_solvers_c::append_virtual_node(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x006d_12a0, pathfind_solvers::fn_006d12a0(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_0be0, pathfind_solvers::fn_006d0be0(Ptr<PathingRequest>, Ptr<PathingSolution>) -> bool),
        entry!(0x006d_0b80, pathfind_solvers_a::base_solver_destruct(Ptr)),
        entry!(0x006d_0b10, pathfind_solvers_a::solve_base(Ptr<PathingRequest>, Ptr) -> bool),
        entry!(0x006d_0900, pathfind_solvers_a::solve_request(Ptr<PathingRequest>, Ptr) -> bool),
        entry!(0x006d_0870, pathfind_array_entries::pathing_init() -> bool),
        entry!(0x0049_f210, pathfind_array_entries::parent_space_node_add(Ptr<SimpleArray>, Ptr) -> i32),
        entry!(0x006e_1250, los_grid::char_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),

        entry!(0x006e_1220, los_grid::cell_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_11f0, los_grid::table_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_10c0, los_grid::char_array_set_size(Ptr, u32, u8)),
        entry!(0x006e_1020, los_grid::cell_array_ctor(Ptr) -> Ptr),
        entry!(0x006e_0e80, los_grid::grid_ctor(Ptr<los_grid::LosGrid>) -> Ptr<los_grid::LosGrid>),
        entry!(0x006e_0d20, los_grid::grid_map_load_game(Ptr<los_grid::LosGridMap>, Ptr)),
        entry!(0x006e_0c40, los_grid::grid_map_save_game(Ptr<los_grid::LosGridMap>, Ptr)),
        entry!(0x006e_0bc0, los_grid::location_update(Ptr<los_grid::LosGridMap>, Ptr, u8) -> bool),
        entry!(0x006e_0b50, los_grid::location_test(Ptr<los_grid::LosGridMap>, Ptr) -> u8),
        entry!(0x006e_0b00, los_grid::percent_seen(Ptr) -> f32),
        entry!(0x006e_0a90, los_grid::grid_ctor_from_info(Ptr<los_grid::LosGrid>, Ptr) -> Ptr<los_grid::LosGrid>),
        entry!(0x006e_0920, los_grid::update_from_los_map(Ptr<los_grid::LosGridMap>, Ptr) -> bool),
        entry!(0x006e_08f0, los_grid::grid_nav_mesh(Ptr<los_grid::LosGrid>, Ptr) -> bool),
        entry!(0x006e_07a0, los_grid::fill_los_map(Ptr<los_grid::LosGridMap>, Ptr) -> bool),
        entry!(0x006e_0730, los_grid::grid_ctor_from_nav_mesh(Ptr<los_grid::LosGrid>, Ptr) -> Ptr<los_grid::LosGrid>),
        entry!(0x006e_05f0, los_grid::add_grids(Ptr<los_grid::LosGridMap>, Ptr) -> bool),
        entry!(0x006e_05b0, los_grid::reset(Ptr<los_grid::LosGridMap>)),
        entry!(0x006e_0590, los_grid::cell_dtor(Ptr<los_grid::LosGridCell>)),
        entry!(0x006e_0560, los_grid::cell_scalar_deleting_dtor(Ptr<los_grid::LosGridCell>, u32) -> Ptr<los_grid::LosGridCell>),
        entry!(0x006e_04b0, los_grid::grid_dtor(Ptr<los_grid::LosGrid>)),
        entry!(0x006e_0480, los_grid::grid_scalar_deleting_dtor(Ptr<los_grid::LosGrid>, u32) -> Ptr<los_grid::LosGrid>),
        entry!(0x006e_03e0, los_grid::clear_grids(Ptr<los_grid::LosGridMap>)),
        entry!(0x006e_0320, los_grid::set_up(Ptr<los_grid::LosGridMap>, Ptr, f32)),
        entry!(0x006e_02a0, los_grid::grid_map_dtor(Ptr<los_grid::LosGridMap>)),
        entry!(0x006e_0270, los_grid::grid_map_scalar_deleting_dtor(Ptr<los_grid::LosGridMap>, u32) -> Ptr<los_grid::LosGridMap>),
        entry!(0x006e_01d0, los_grid::grid_map_ctor(Ptr<los_grid::LosGridMap>) -> Ptr<los_grid::LosGridMap>),
        entry!(0x006e_0190, los_grid::cell_ctor(Ptr<los_grid::LosGridCell>) -> Ptr<los_grid::LosGridCell>),
        entry!(0x006e_0070, los_grid::grid_load_game(Ptr<los_grid::LosGrid>, Ptr)),
        entry!(0x006d_ffc0, los_grid::grid_save_game(Ptr<los_grid::LosGrid>, Ptr)),
        entry!(0x006d_fe90, los_grid::update_location(Ptr<los_grid::LosGrid>, Ptr, u8) -> bool),
        entry!(0x006d_fdc0, los_grid::cell_test_location(Ptr<los_grid::LosGrid>, Ptr) -> u8),
        entry!(0x006d_fd70, los_grid::cell_pass_b(Ptr<los_grid::LosGrid>, u32) -> bool),
        entry!(0x006d_fd20, los_grid::cell_pass_a(Ptr<los_grid::LosGrid>, u32) -> bool),
        entry!(0x006d_fb00, los_grid::set_nav_mesh_info(Ptr<los_grid::LosGrid>, Ptr)),
        entry!(0x006d_fa70, los_grid::cell_load_game(Ptr<los_grid::LosGridCell>, Ptr)),
        entry!(0x006d_f9c0, los_grid::cell_save_game(Ptr<los_grid::LosGridCell>, Ptr)),
        entry!(0x0085_2950, los_map::add_to_key_array(Ptr, u32, u32)),
        entry!(0x006e_2050, los_map::has_key(Ptr<los_map::LosMap>, u32) -> u32),
        entry!(0x006e_2000, los_map::clear_scores(Ptr<los_map::LosMap>)),
        entry!(0x006e_1800, los_map::debug_geometry(Ptr<los_map::LosMap>) -> u32),
        entry!(0x006e_1770, los_map::first_unseen(Ptr<los_map::LosMap>, Ptr, Ptr) -> bool),
        entry!(0x006e_1670, los_map::locate(Ptr<los_map::LosMap>, u32, Ptr, Ptr) -> bool),
        entry!(0x006e_1650, los_map::offset_lookup(Ptr<los_map::LosMap>, u32, Ptr) -> u32),
        entry!(0x006e_1610, los_map::first_score(Ptr<los_map::LosMap>, u32) -> u32),
        entry!(0x006e_1500, los_map::set_up(Ptr<los_map::LosMap>, Ptr) -> bool),
        entry!(0x006e_1470, los_map::dtor(Ptr<los_map::LosMap>)),
        entry!(0x006e_1440, los_map::scalar_deleting_dtor(Ptr<los_map::LosMap>, u32) -> Ptr<los_map::LosMap>),
        entry!(0x006b_83f0, info_search::info_search_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006b_8420, info_search::info_search_dtor_body(Ptr)),
        entry!(0x006b_8490, info_search::get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x006b_8c50,
            info_search::run_from_locations(Ptr, u32, Ptr, u32, Ptr, u32, u32, u32, u32) -> bool
        ),
        entry!(0x006b_8d90, info_search::astar_ctor(Ptr) -> Ptr),
        entry!(0x006b_8e40, info_search::astar_dtor_body(Ptr)),
        entry!(0x006b_8ec0, info_search::add_start_node(Ptr, u32, Ptr, f32) -> u32),
        entry!(0x006b_8f40, info_search::run(Ptr, u32, u32, u8) -> bool),
        entry!(0x006b_8fe0, info_search::node_for_key(Ptr, u32, f32, Ptr) -> u32),
        entry!(0x006b_9150, info_search::astar_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006b_9180, info_search::search(Ptr) -> u32),
        entry!(0x006b_9400, info_search::heap_ctor(Ptr) -> Ptr),
        entry!(0x006b_9420, info_search::node_new(Ptr) -> u32),
        entry!(0x006b_94a0, info_search::queue_insert(Ptr, Ptr)),
        entry!(0x006b_9540, info_search::queue_remove(Ptr, Ptr)),
        entry!(0x006b_9590, info_search::scrap_array_ctor(Ptr) -> Ptr),
        entry!(0x006b_9610, info_search::simple_array_dtor_body(Ptr)),
        entry!(0x006b_9630, info_search::simple_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006b_9660, info_search::scrap_array_dtor_body(Ptr)),
        entry!(0x006b_96c0, info_search::node_ctor(Ptr) -> Ptr),
        entry!(0x006b_9730, info_search::scrap_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006b_9760, info_search::simple_array_ctor(Ptr) -> Ptr),
        entry!(
            0x006a_b4a0,
            max_cost::build_node_path(Ptr, u32, Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x006a_b670,
            max_cost::search_point(Ptr, Ptr, u32, Ptr, Ptr, Ptr, f32) -> Ptr
        ),
        entry!(0x006a_b8e0, max_cost::get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006a_bbb0, max_cost::scrap_node_array_ctor(Ptr) -> Ptr),
        entry!(0x006a_bcb0, max_cost::scrap_node_array_allocate(Ptr, u32) -> u32),
        entry!(0x006a_bce0, max_cost::scrap_node_array_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006a_bd40, max_cost::scrap_link_array_ctor(Ptr) -> Ptr),
        entry!(0x006a_bea0, max_cost::simple_node_array_scalar_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_bed0, max_cost::simple_link_array_scalar_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_bf00, max_cost::scrap_node_array_scalar_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_bf30, max_cost::scrap_link_array_scalar_dtor(Ptr, u32) -> Ptr),
        entry!(0x006e_4080, cover_request::cover_request_new(Ptr<PathingRequestCover>) -> Ptr<PathingRequestCover>),
        entry!(0x006e_4220, cover_request::cover_copy_to(Ptr<PathingRequestCover>, Ptr)),
        entry!(
            0x006e_4430,
            cover_request::cover_location_assign(Ptr<cover_request::PathingCoverLocation>, Ptr<cover_request::PathingCoverLocation>) -> Ptr<cover_request::PathingCoverLocation>
        ),
        entry!(
            0x006e_4500,
            cover_request::cover_location_set_heights(Ptr<cover_request::PathingCoverLocation>, u16, u16, u16, u8, u8, u8)
        ),
        entry!(0x006e_4570, cover_request::cover_location_key(Ptr<cover_request::PathingCoverLocation>) -> u32),
        entry!(0x006e_4630, cover_request::cover_key(u32, u16, u8) -> u32),
        entry!(0x006e_4650, cover_request::cover_owner_is(Ptr<cover_request::PathingCoverLocation>, u32) -> bool),
        entry!(0x006e_4740, cover_request::cover_owner_word(Ptr<cover_request::PathingCoverLocation>) -> u32),
        entry!(0x006e_4820, cover_request::cover_height_is_2(Ptr<cover_request::PathingCoverLocation>) -> bool),
        entry!(0x006e_4840, cover_request::right_vertex_farther(Ptr<cover_request::PathingCoverLocation>, u32) -> bool),
        entry!(0x006e_48a0, cover_request::cover_location_save(Ptr<cover_request::PathingCoverLocation>, u32)),
        entry!(0x006e_4980, cover_request::cover_location_load(Ptr<cover_request::PathingCoverLocation>, u32)),
        entry!(0x006e_9f60, task_data::request_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_9f90, task_data::ray_cast_path_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_b200, routing::enqueue(Ptr, u32, u8) -> bool),
        entry!(0x006e_bbd0, routing::enqueue_from_owner(Ptr, u32, u8) -> bool),
        // Point helpers.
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
        // Batch 27a: the mesh's constructor and destructor, its parent space and check, the
        // matching edge record, the grid cell lookups, the cover list, the static avoid nodes
        // and the two map instances.
        entry!(0x0068_eb80, navmesh::mesh_new(Ptr<NavMesh>) -> Ptr<NavMesh>),
        entry!(0x0068_ed30, navmesh::mesh_delete(Ptr<NavMesh>, u32) -> Ptr<NavMesh>),
        entry!(0x0068_ed70, navmesh::mesh_destroy(Ptr<NavMesh>)),
        entry!(0x0068_ef70, navmesh::parent_space(Ptr<NavMesh>) -> Ptr),
        entry!(0x0068_f160, navmesh::triangle_vertex_points(Ptr<NavMesh>, u16, Ptr, Ptr, Ptr)),
        entry!(0x0068_f2e0, navmesh::info_to_mesh(Ptr, Ptr) -> bool),
        entry!(0x0068_f320, navmesh::info_formless(Ptr) -> bool),
        entry!(0x0068_f340, navmesh::matching_edge_ref(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        entry!(0x0068_f6b0, navmesh::door_portal(Ptr<NavMesh>, u16) -> u32),
        entry!(0x0068_f6d0, navmesh::check_mesh(Ptr<NavMesh>, u32) -> bool),
        entry!(0x0069_08f0, navmesh::check_neighbour_cells(Ptr<NavMesh>) -> bool),
        entry!(0x0069_0d50, navmesh::clear_mesh(Ptr<NavMesh>, u32)),
        entry!(0x0069_1040, navmesh::unpack_edge_bits(Ptr<NavMeshTriangle>, u16, Ptr, Ptr, Ptr)),
        entry!(0x0069_10a0, navmesh::rebuild_cover(Ptr<NavMesh>)),
        entry!(0x0069_1160, navmesh::triangle_new(Ptr<NavMeshTriangle>) -> Ptr<NavMeshTriangle>),
        entry!(0x0069_11c0, navmesh::grid_cell_count(Ptr<NavMesh>) -> u32),
        entry!(0x0069_11f0, navmesh::mesh_cell(Ptr<NavMesh>, u32) -> Ptr),
        entry!(0x0069_1210, navmesh::cell_at_index(Ptr<NavMeshGrid>, u32) -> Ptr),
        entry!(0x0069_1240, navmesh::mesh_cell_number(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_1260, navmesh::grid_cell_number(Ptr<NavMeshGrid>, Ptr) -> u32),
        entry!(0x0069_12a0, navmesh::grid_cell_of_point(Ptr<NavMeshGrid>, Ptr, Ptr, Ptr)),
        entry!(0x0069_1350, navmesh::cells_touching_triangle(Ptr<NavMesh>, u16, Ptr<SimpleArray>) -> u32),
        entry!(0x0069_14e0, navmesh::cell_contains_triangle(Ptr<NavMeshGrid>, u16, u32, u32) -> bool),
        entry!(0x0069_1510, navmesh::add_avoid_node(Ptr<NavMesh>, Ptr, u16, f32, f32) -> u32),
        entry!(0x0069_1570, navmesh::set_triangle_flags(Ptr<NavMeshTriangle>, u32)),
        entry!(0x0069_1590, navmesh::avoid_node_new(Ptr<StaticAvoidNode>, Ptr, u16, f32, f32) -> Ptr<StaticAvoidNode>),
        entry!(0x0069_15d0, navmesh::avoid_node_base_new(Ptr<StaticAvoidNode>, Ptr, f32, f32) -> Ptr<StaticAvoidNode>),
        entry!(0x0069_1620, navmesh::avoid_node_count(Ptr<NavMesh>) -> u32),
        entry!(0x0069_1640, navmesh::avoid_node_at(Ptr<NavMesh>, u32) -> Ptr),
        entry!(0x0069_1660, navmesh::avoid_nodes_for_triangle(Ptr<NavMesh>, u16, Ptr<SimpleArray>) -> bool),
        entry!(0x0069_16f0, navmesh::obstacle_map_new(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>),
        entry!(0x0069_1720, navmesh::pov_map_new(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>),
        entry!(0x0069_1750, navmesh::element_28(Ptr<SimpleArray>, u32) -> Ptr),
        entry!(0x0069_1770, navmesh::obstacle_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>),
        entry!(0x0069_17a0, navmesh::pov_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>),
        entry!(0x006e_abe0, task_group::initialize(Ptr) -> bool),
        entry!(0x006e_ac40, task_group::destroy(Ptr)),
        // The search.
        // The navmesh search's straight-line point (navmeshsearchslpoint): its destructor and
        // scalar deleting destructor, the two request-taking search runs, the straight-line point
        // test and `IsGoalNode`.
        // The arrays' element constructors, construct loops, moves, grows and pushes.
        // The 0x54-byte cover-location array's clear, construct, destruct, move and grow.
        // The reference-is-set test and the POV search's constructor.
        // The unnamed run_006e2210 object and the flee and close-point requests.
        // The hide and optimal-location requests.
        // The covered-move request.
        // The path smoother's arrays.
        // The teleport path and its two arrays.
        // The navmesh-search scrap arrays, the side-field packer, the quantizer, the POV search
        // constructor and the 2D point scaler of run_006ad180.
        // The marked-index byte-map object of run_006df200.
        // The 6-byte-element array, the two EdgeExtraInfo loaders and the search grid of
        // run_0069d0f0.
        // The 0x1c-byte obstacle vertex/edge array's init, dtors, push, construct, grow and move.
        // The virtual-pathing-node and pathing-location arrays of run_006cfe30.
        // The BSSimpleArray template code of run_006dc100.
        // The point-of-view search.
        // The avoid nodes.
        // The LOS search's small functions.
        // The safe straight-line request.
        // The LOS request.
        // The cover request's destructor and setters.
        // The unnamed geometry helpers.
        // Pathing locations.
        // The max-cost search.
        // The LOS map's folded NiTMap and its helpers.
        // The LOS grid map's table and arrays.
        // The obstacle task's tasklet data and operations array.
        // The smoother's POV arrays and holder.
        // The smoother POV's A* search, its arrays and the path build.
        // The hide, LOS and flee searches' small members.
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
        // The POV search's batch 28b: the node-list unlink, the word compares, the 8-byte array
        // find/append, the nine scalar deleting destructors, the element constructors and
        // construct loops, the sized initialisers, the buffer reserves and element move, the
        // array constructors and the scrap array's destructor body, and the A* search loop.
        entry!(0x006a_1fb0, pov_search::unlink(Ptr, Ptr)),
        entry!(0x006a_1b20, pov_search::words_equal(Ptr, Ptr) -> bool),
        entry!(0x006a_1b00, pov_search::words_equal_forward(Ptr, Ptr) -> bool),
        entry!(0x006a_1b80, pov_search::compare_words(u32, u32) -> u32),
        entry!(0x006a_1aa0, pov_search::find_from(Ptr, u32, u32, u32) -> u32),
        entry!(0x006a_1a50, pov_search::append_value(Ptr, Ptr) -> u32),
        entry!(0x006a_1ba0, pov_search::pov_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1bd0, pov_search::search_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1c00, pov_search::pov_list_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1c30, pov_search::search_node_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1c60, pov_search::search_link_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1c90, pov_search::handle_list_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_1cc0, pov_search::remove_index_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_2440, pov_search::element_ffff(Ptr) -> Ptr),
        entry!(0x006a_2000, pov_search::construct_pov_arrays(Ptr, u32, u32)),
        entry!(0x006a_23a0, pov_search::construct_words(Ptr, u32, u32)),
        entry!(0x006a_2630, pov_search::construct_40s(Ptr, u32, u32)),
        entry!(0x006a_26d0, pov_search::construct_handle_arrays(Ptr, u32, u32)),
        entry!(0x006a_2130, pov_search::init_40s(Ptr, u32, u32)),
        entry!(0x006a_20a0, pov_search::init_pov_arrays(Ptr, u32, u32)),
        entry!(0x006a_2310, pov_search::init_handle_lists(Ptr, u32, u32)),
        entry!(0x006a_2470, pov_search::init_words(Ptr, u32, u32)),
        entry!(0x006a_2270, pov_search::move_3c(Ptr, u32, u32, u32)),
        entry!(0x006a_21c0, pov_search::reserve_3c(Ptr, u32, u32)),
        entry!(0x006a_2770, pov_search::reserve_moved(Ptr, u32, u32)),
        entry!(0x006a_2850, pov_search::node_array_ctor(Ptr) -> Ptr),
        entry!(0x006a_2880, pov_search::vert_handle_array_ctor(Ptr) -> Ptr),
        entry!(0x006a_2500, pov_search::scrap_array_ctor(Ptr) -> Ptr),
        entry!(0x006a_25d0, pov_search::scrap_array_dtor(Ptr)),
        entry!(0x006a_1cf0, pov_search::search_loop(Ptr) -> u32),
        entry!(0x006a_25a0, pov_search::node_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_2820, pov_search::scrap_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006a_28d0, pov_search::vert_handle_scalar_delete(Ptr, u32) -> Ptr),
        // The POV search's array destructor bodies and member release.
        // The navmesh triangle's accessors.
        // The navmesh utilities.
        // The path smoother POV's arrays.
        // Smaller navmesh_util helpers.
        entry!(0x0069_6a10, navmesh_misc::grid_bounds_copy(Ptr<NavMeshGrid>, Ptr, Ptr)),
        entry!(0x0069_6c00, navmesh_misc::grid_forward(Ptr<NavMesh>, u32, u32, u32)),
        entry!(0x0069_6c30, navmesh_misc::copy_assign_54(Ptr, Ptr) -> Ptr),
        entry!(0x0069_6c60, navmesh_misc::copy_44(Ptr, Ptr) -> Ptr),
        entry!(0x0069_97b0, navmesh_misc::obstacle_map_lookup(Ptr, u16, Ptr) -> bool),
        entry!(0x0069_a730, navmesh_misc::embedded_lists_new(Ptr) -> Ptr),
        entry!(0x0069_a700, navmesh_misc::pack_edge_descriptor(Ptr, Ptr)),
        entry!(0x0069_ae60, navmesh_misc::compare_keys(Ptr, Ptr) -> u32),
        // The navmesh_util repair and grid helpers.
        entry!(0x0069_53b0, navmesh_util_repair::nav_mesh_fix_portals_from_nav_mesh_deletion(Ptr)),
        entry!(0x0069_5660, navmesh_util_repair::flip_triangle(Ptr<NavMesh>, u16)),
        entry!(0x0069_57f0, navmesh_util_repair::mesh_bounds(Ptr<NavMesh>, Ptr, Ptr)),
        entry!(0x0069_59b0, navmesh_util_repair::rebuild_grid(Ptr<NavMesh>)),
        entry!(0x0069_6500, navmesh_util_grid::grid_cell_insert(Ptr<NavMeshGrid>, u32, u32, u32)),
        entry!(0x0069_6540, navmesh_util_grid::segments_intersect_2d(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0069_65d0, navmesh_util_grid::grid_range_insert(Ptr<NavMesh>, u16, u16) -> bool),
        entry!(0x0069_67f0, navmesh_util_grid::grid_range_remove(Ptr<NavMesh>, u16, u16) -> bool),
        entry!(0x0069_6ca0, navmesh_util_grid::copy_20(Ptr, Ptr) -> Ptr),
        // The navmesh_util point and triangle queries.
        entry!(0x0069_7010, navmesh_util_query::fn_00697010(Ptr<NavMesh>, Ptr, f32, Ptr, Ptr, bool) -> bool),
        entry!(0x0069_7290, navmesh_util_query::fn_00697290(Ptr<NavMesh>, Ptr, u16) -> Ptr),
        entry!(0x0069_7440, navmesh_util_query::fn_00697440(Ptr<NavMesh>, u16, Ptr)),
        entry!(0x0069_7590, navmesh_util_query::nav_mesh_find_portal_triangles(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        entry!(0x0069_7670, navmesh_util_query::fn_00697670(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        entry!(0x0069_76a0, navmesh_util_query::fn_006976a0(Ptr<NavMesh>, u16, i32) -> Ptr),
        entry!(0x0069_7730, navmesh_util_query::fn_00697730(Ptr<NavMesh>, u16, Ptr, Ptr, f32, f32) -> bool),
        entry!(0x0069_7810, navmesh_util_query::fn_00697810(Ptr<NavMesh>, u16, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0069_7b70, navmesh_util_query::fn_00697b70(Ptr<NavMesh>, Ptr, f32, f32, Ptr) -> bool),
        entry!(0x0069_7c10, navmesh_util_query::fn_00697c10(Ptr<NavMesh>, Ptr, f32, Ptr) -> bool),
        entry!(0x0069_7d40, navmesh_util_query::fn_00697d40(Ptr<NavMesh>, Ptr, Ptr, f32) -> Ptr),
        // The navmesh_util edge and obstacle helpers.
        entry!(0x0069_8160, navmesh_util_edges::nav_mesh_find_interecting_edge2(Ptr<NavMesh>, Ptr, u16, i32, u32, Ptr) -> Ptr),
        entry!(0x0069_8300, navmesh_util_edges::fn_00698300(Ptr) -> Ptr),
        entry!(0x0069_8580, navmesh_util_edges::fn_00698580(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0069_85c0, navmesh_util_edges::fn_006985c0(Ptr) -> Ptr),
        entry!(0x0069_86d0, navmesh_util_edges::fn_006986d0(Ptr) -> bool),
        entry!(0x0069_87d0, navmesh_util_edges::fn_006987d0(Ptr<NavMesh>, Ptr, Ptr, Ptr)),
        entry!(0x0069_8f40, navmesh_util_edges::nav_mesh_add_obstacle(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        // The navmesh_util door and obstacle records.
        entry!(0x0069_8fc0, navmesh_util_maps::undo_apply_for_key(Ptr<NavMesh>, Ptr, Ptr) -> u32),
        entry!(0x0069_9000, navmesh_util_doors::remove_undo_record(Ptr<NavMesh>, u32, Ptr) -> u32),
        entry!(0x0069_93c0, navmesh_util_maps::obstacle_map_clear(Ptr<NavMesh>)),
        entry!(0x0069_9450, navmesh_util_maps::map_pair_new(Ptr) -> Ptr),
        entry!(0x0069_94b0, navmesh_util_maps::map_pair_drop(Ptr)),
        entry!(0x0069_9510, navmesh_util_maps::obstacle_map_copy(Ptr, Ptr) -> u32),
        entry!(0x0069_95c0, navmesh_util_maps::undo_index_of_form(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_9630, navmesh_util_maps::undo_record_for_key(Ptr<NavMesh>, Ptr, Ptr) -> u32),
        entry!(0x0069_9690, navmesh_util_doors::obstacle_record_max_type(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_97e0, navmesh_util_doors::collect_closed_door_triangles(Ptr<NavMesh>, Ptr, Ptr) -> bool),
        entry!(0x0069_9a30, navmesh_util_doors::remove_closed_door_records(Ptr<NavMesh>, u32) -> bool),
        entry!(0x0069_9af0, navmesh_util_doors::nav_mesh_get_closed_door_info_for_triangle(Ptr<NavMesh>, u16) -> Ptr),
        entry!(0x0069_a7a0, navmesh_util_doors::destruct_and_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_a830, navmesh_util_doors::add_triangle_unique_edges(Ptr<NavMesh>, u16, Ptr) -> u32),
        entry!(0x0069_a940, navmesh_util_doors::add_triangle_map_edges(Ptr<NavMesh>, u16, Ptr) -> u32),
        entry!(0x0069_a9d0, navmesh_util_doors::obstacle_map_insert(Ptr, u16, Ptr) -> bool),
        entry!(0x0069_aa20, navmesh_util_doors::repair_neighbour_portal_record(Ptr<NavMesh>) -> bool),
        entry!(0x0069_ad40, navmesh_util_maps::vertex_map_new(Ptr, u32) -> Ptr),
        // The navmesh's record helpers.
        entry!(0x0068_ef50, navmesh_records::get_save_parent_cell(Ptr) -> u32),
        entry!(0x0069_0860, navmesh_records::info_get_mesh(Ptr, Ptr) -> bool),
        entry!(0x0069_1000, navmesh_records::append_triangle(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_1020, navmesh_records::append_edge_info(Ptr<NavMesh>, Ptr) -> u32),
        entry!(0x0069_0e90, navmesh_records::delete_extra_edge_info(Ptr<NavMesh>, u16)),
        // The navmesh_util containers: the BSSimpleArray wrappers' operations and destructors.
        entry!(0x0069_ada0, simple_arrays::vector_delete(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0069_add0, simple_arrays::remove_words(Ptr, u32, u32)),
        entry!(0x0069_aeb0, simple_arrays::sort_words(Ptr, Ptr)),
        entry!(0x0069_af30, simple_arrays::edge_handle_array_new(Ptr) -> Ptr),
        entry!(0x0069_af60, simple_arrays::edge_handle_array_drop(Ptr)),
        entry!(0x0069_b030, simple_arrays::append_edge_handle(Ptr, Ptr) -> u32),
        entry!(0x0069_b120, simple_arrays::remove_dwords(Ptr, u32, u32)),
        entry!(0x0069_b1b0, simple_arrays::words_equal(Ptr, Ptr) -> bool),
        entry!(0x0069_b1d0, simple_arrays::boolean_array_drop(Ptr)),
        entry!(0x0069_b1f0, simple_arrays::allocate_bools(Ptr, u32) -> Ptr),
        entry!(0x0069_b220, simple_arrays::reallocate_buffer(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0069_b240, simple_arrays::find_word(Ptr, Ptr, u32, u32) -> i32),
        entry!(0x0069_b2a0, simple_arrays::word_equals_dword(Ptr, Ptr) -> bool),
        entry!(0x0069_b310, simple_arrays::append_fast_edge(Ptr, Ptr) -> u32),
        entry!(0x0069_b7b0, simple_arrays::info_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_b7e0, simple_arrays::edge_handle_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_b810, simple_arrays::boolean_array_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_b840, simple_arrays::fast_edge_array_delete(Ptr, u32) -> Ptr),
        // The navmesh_util maps: the obstacle map's lookup and the fast-vertex map.
        entry!(0x0069_ad70, vertex_map::map_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_afb0, vertex_map::obstacle_map_get_at(Ptr, u16, Ptr) -> bool),
        entry!(0x0069_b080, vertex_map::map_is_empty(Ptr) -> bool),
        entry!(0x0069_b0a0, vertex_map::map_get_at(Ptr, u16, Ptr) -> bool),
        entry!(0x0069_b360, vertex_map::vertex_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x0069_b3d0, vertex_map::vertex_map_set_at(Ptr, u32, u32, u32)),
        entry!(0x0069_b4d0, vertex_map::vertex_map_get_at(Ptr, u32, u32, Ptr) -> bool),
        entry!(0x0069_b560, vertex_map::vertex_map_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0069_b620, vertex_map::vertex_key_hash_index(Ptr, u32, u32) -> u32),
        entry!(0x0069_b640, vertex_map::vertex_key_hash(Ptr) -> u64),
        entry!(0x0069_b680, vertex_map::vertex_keys_equal(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x0069_b6a0, vertex_map::vertex_map_set_value(Ptr, Ptr, u32, u32, u32)),
        entry!(0x0069_b6d0, vertex_map::map_destroy(Ptr)),
        entry!(0x0069_b730, vertex_map::map_base_destroy(Ptr)),
        entry!(0x0069_b760, vertex_map::map_item_alloc(Ptr) -> Ptr),
        entry!(0x0069_b780, vertex_map::map_item_release(Ptr, Ptr)),
        entry!(0x0069_b870, vertex_map::vertex_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x0069_b8a0, vertex_map::map_item_new(Ptr) -> Ptr),
        // The obstacle cutter of run_006bc8e0.
        entry!(0x006b_c8e0, obstacle_cutter::cutter_prepare(Ptr, Ptr, Ptr) -> bool),
        entry!(0x006b_d040, obstacle_cutter::cutter_add_obstacle(Ptr)),
        // The small accessors of pathfind.
        // Small navmeshpovsearch helpers.
        // The obstacle manager's update queues and Havok listeners.
        // The pathing tasklet's small message handlers.
        // The path builder's small accessors.
        // The path manager's state machine.
        // The path manager's small message and flag helpers.
        // The obstacle listeners' constructors and destructors.
        // The ObstacleData record.
        // The obstacle manager's queues and bookkeeping.
        entry!(0x006c_1130, obstacle_manager::queue_navmesh_enable(Ptr, u32)),
        entry!(0x006c_1150, obstacle_manager::queue_navmesh_disable(Ptr, u32)),
        entry!(0x006c_1170, obstacle_manager::request_update_all(Ptr)),
        entry!(0x006c_1190, obstacle_manager::add_reference_obstacles(Ptr, u32)),
        entry!(0x006c_1590, obstacle_manager::remove_reference_obstacles(Ptr, u32)),
        entry!(0x006c_1760, obstacle_manager::reregister_obstacle(Ptr, u32)),
        // The BSTasklet base: constructor, destructor, deleting destructor, the group add.
        entry!(0x006c_5e40, tasklet::new(Ptr) -> Ptr),
        entry!(0x006c_5e70, tasklet::dtor(Ptr)),
        entry!(0x006c_5e90, tasklet::scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_5ec0, tasklet::group_add(Ptr, u32, u8) -> bool),
        // The obstacle task: the task of a navmesh and the ObstacleTaskData constructor.
        entry!(0x006c_5ef0, obstacle_task::task_for_navmesh(Ptr, u32) -> u32),
        entry!(0x006c_77a0, obstacle_task::new(Ptr, u32) -> Ptr),
        // The obstacle manager's three NiTMap instances: constructors, destructors, deleting
        // destructors and the reference map's SetAt.
        entry!(0x006c_5fc0, obstacle_maps::reference_map_new(Ptr, u32) -> Ptr),
        entry!(0x006c_6070, obstacle_maps::rigid_body_map_new(Ptr, u32) -> Ptr),
        entry!(0x006c_60a0, obstacle_maps::task_map_new(Ptr, u32) -> Ptr),
        entry!(0x006c_6260, obstacle_maps::reference_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006c_68b0, obstacle_maps::rigid_body_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006c_6b10, obstacle_maps::task_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006c_6350, obstacle_maps::reference_map_dtor(Ptr)),
        entry!(0x006c_6a80, obstacle_maps::rigid_body_map_dtor(Ptr)),
        entry!(0x006c_6ae0, obstacle_maps::rigid_body_map_base_dtor(Ptr)),
        entry!(0x006c_6b80, obstacle_maps::task_map_dtor(Ptr)),
        entry!(0x006c_6be0, obstacle_maps::task_map_base_dtor(Ptr)),
        entry!(0x006c_6920, obstacle_maps::reference_map_set_at(Ptr, u32, u32)),
        entry!(0x006c_60d0, obstacle_maps::reference_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_6100, obstacle_maps::rigid_body_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_6130, obstacle_maps::task_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7140, obstacle_maps::reference_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_71d0, obstacle_maps::rigid_body_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7200, obstacle_maps::task_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        // The obstacle update list's Contains.
        entry!(0x006c_6400, obstacle_lists::obstacle_list_contains(Ptr, u32) -> bool),
        // The obstacle manager's BSSimpleArray members: constructors, destructors and deleting
        // destructors.
        entry!(0x006c_6160, manager_arrays::obstacle_array_new(Ptr) -> Ptr),
        entry!(0x006c_6190, manager_arrays::obstacle_array_dtor(Ptr)),
        entry!(0x006c_6c10, manager_arrays::task_array_new(Ptr) -> Ptr),
        entry!(0x006c_6c40, manager_arrays::task_array_dtor(Ptr)),
        entry!(0x006c_6c60, manager_arrays::navmesh_holder_array_new(Ptr) -> Ptr),
        entry!(0x006c_6ce0, manager_arrays::navmesh_holder_array_dtor(Ptr)),
        entry!(0x006c_6d40, manager_arrays::cell_array_new(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x006c_6de0, manager_arrays::cell_array_base_dtor(Ptr)),
        entry!(0x006c_6e00, manager_arrays::cell_array_dtor(Ptr)),
        entry!(0x006c_7110, manager_arrays::obstacle_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7230, manager_arrays::task_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7260, manager_arrays::navmesh_holder_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7290, manager_arrays::cell_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_72c0, manager_arrays::scrap_cell_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        // The LockFreeQueue<bhkRigidBody *>: constructor, interface allocation, destructor, clear,
        // push, pop, the interface's push/pop/node retirement, the interface manager's deleting
        // destructor and destructor, and the queue's deleting destructor.
        entry!(0x006c_6450, lock_free_queue::new(Ptr, u32, u32) -> Ptr),
        entry!(0x006c_65b0, lock_free_queue::allocate_interface(Ptr, u32) -> u32),
        entry!(0x006c_5ff0, lock_free_queue::push(Ptr, u32)),
        entry!(0x006c_6030, lock_free_queue::pop(Ptr, u32) -> bool),
        entry!(0x006c_6680, lock_free_queue::dtor(Ptr)),
        entry!(0x006c_6700, lock_free_queue::clear(Ptr, u8)),
        entry!(0x006c_6e60, lock_free_queue::interface_push(Ptr, u32)),
        entry!(0x006c_6fe0, lock_free_queue::interface_pop(Ptr, u32) -> bool),
        entry!(0x006c_71a0, lock_free_queue::interface_manager_delete(Ptr, u32) -> Ptr),
        entry!(0x006c_74a0, lock_free_queue::interface_manager_dtor(Ptr)),
        entry!(0x006c_7170, lock_free_queue::scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006c_7560, lock_free_queue::retire_node(Ptr, u32)),
        // The obstacle manager's door handlers, reference replacement and node-tree builders.
        entry!(0x006c_0dc0, obstacle_ops::door_opened(Ptr, u32)),
        entry!(0x006c_1060, obstacle_ops::door_gone(Ptr, u32)),
        entry!(0x006c_1920, obstacle_ops::replace_reference_obstacles(Ptr, u32, u32)),
        entry!(0x006c_2210, obstacle_ops::collect_node_obstacles(u32, u32) -> bool),
        entry!(0x006c_2550, obstacle_ops::fill_obstacle_from_node(u32, u32) -> bool),
        // The map and list template instances the obstacle manager uses.
        entry!(0x0055_9120, obstacle_containers::reference_map_get_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0063_1620, obstacle_containers::obstacle_list_remove(Ptr, Ptr)),
        entry!(0x0069_1a30, obstacle_containers::reference_map_delete_item(Ptr, Ptr)),
        entry!(0x006a_63e0, obstacle_containers::rigid_body_map_set_value(Ptr, Ptr, u32, u32)),
        // The Havok listeners' entity callbacks.
        entry!(0x006c_0190, obstacle_callbacks::entity_deactivated(Ptr, u32)),
        entry!(0x006c_01d0, obstacle_callbacks::entity_activated(Ptr, u32)),
        entry!(0x006c_0280, obstacle_callbacks::entity_removed(Ptr, u32)),
        // The ReferenceObstacleArray record.
        entry!(0x006c_1480, obstacle_data::reference_obstacle_array_new(Ptr) -> Ptr),
        entry!(0x006c_14f0, obstacle_data::reference_obstacle_array_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006c_1520, obstacle_data::reference_obstacle_array_drop(Ptr)),
        // The obstacle manager's lifecycle.
        entry!(0x006c_02c0, obstacle_manager::manager_new(Ptr) -> Ptr),
        entry!(0x006c_0510, obstacle_manager::manager_delete(Ptr)),
        entry!(0x006c_0720, obstacle_manager::instance() -> Ptr),
        entry!(0x006c_07d0, obstacle_manager::initialize(Ptr) -> bool),
        entry!(0x006c_08e0, obstacle_manager::check_tasklet_group(Ptr) -> bool),
        entry!(0x006c_0900, obstacle_manager::release(Ptr)),
        entry!(0x006c_09d0, obstacle_manager::flush_tasklet_group(Ptr)),
        entry!(0x006c_09f0, obstacle_manager::clear_all_obstacles(Ptr)),
        // The obstacle manager's reference add/remove, door close, lost-3D and array fill.
        entry!(0x006c_0c30, obstacle_ops::add_obstacle_for_reference(Ptr, u32)),
        entry!(0x006c_0c80, obstacle_ops::remove_obstacle_for_reference(Ptr, u32)),
        entry!(0x006c_0f10, obstacle_ops::on_door_close(Ptr, u32)),
        entry!(0x006c_1cb0, obstacle_ops::on_obstacle_lost3d(Ptr, u32)),
        entry!(0x006c_34f0, obstacle_ops::fill_reference_obstacles(u32, u32) -> bool),
        entry!(0x006c_3520, obstacle_ops::rebuild_reference_obstacles(u32, u32) -> bool),
        // The obstacle manager's queue steps of the per-frame update.
        entry!(0x006c_45e0, obstacle_manager::handle_queued_refs_to_add(Ptr)),
        entry!(0x006c_47e0, obstacle_manager::handle_queued_refs_to_remove(Ptr)),
        entry!(0x006c_4900, obstacle_manager::enable_queued_navmeshes(Ptr) -> bool),
        entry!(0x006c_4970, obstacle_manager::disable_queued_navmeshes(Ptr) -> bool),
        entry!(0x006c_49e0, obstacle_manager::drain_add_queue(Ptr)),
        entry!(0x006c_4ad0, obstacle_manager::drain_remove_queue(Ptr)),
        entry!(0x006c_4c30, obstacle_manager::reregister_all(Ptr)),
        entry!(0x006c_4d30, obstacle_manager::reregister_moved(Ptr)),
        entry!(0x006c_4ec0, obstacle_manager::hand_tasks_on(Ptr)),
        entry!(0x006c_4f70, obstacle_manager::add_processed_task(Ptr, u32)),
        entry!(0x006c_4fb0, obstacle_manager::handle_doors_to_remove(Ptr) -> bool),
        entry!(0x006c_5190, obstacle_manager::handle_doors_to_add(Ptr) -> bool),
        // The obstacle's spatial side: cells, overlapping navmeshes, point-in-box, prepare, refresh.
        entry!(0x006c_1ea0, obstacle_space::get_cell_list_for_obstacle(u32, u32) -> bool),
        entry!(0x006c_2050, obstacle_space::overlapping_navmeshes(u32, u32) -> bool),
        entry!(0x006c_3570, obstacle_space::point_in_obstacle_box(u32, u32, f32, f32) -> bool),
        entry!(0x006c_2650, obstacle_space::prepare_obstacle(u32) -> bool),
        entry!(0x006c_3440, obstacle_space::refresh_obstacle(u32)),
        // The per-frame update, the task counts and cycle, the task finish/free and portals.
        entry!(0x006c_3640, obstacle_update::update(Ptr)),
        entry!(0x006c_3920, obstacle_update::processed_task_count(Ptr) -> u32),
        entry!(0x006c_3970, obstacle_update::background_task_count(Ptr) -> u32),
        entry!(0x006c_39c0, obstacle_update::run_update_cycle(Ptr)),
        entry!(0x006c_3ba0, obstacle_update::reconnect_portals(Ptr) -> bool),
        entry!(0x006c_4390, obstacle_update::join_portal_ends(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x006c_4460, obstacle_update::link_one_portal_side(Ptr, u32, u32, u32) -> bool),
        entry!(0x006c_44d0, obstacle_update::finish_processed_tasks(Ptr) -> bool),
        entry!(0x006c_4540, obstacle_update::free_processed_tasks(Ptr) -> bool),
        // The debug bounding boxes and the task hand-over to the tasklet group.
        entry!(0x006c_5460, obstacle_debug::draw_obstacles(Ptr, u8)),
        entry!(0x006c_5840, obstacle_debug::create_bounding_box3d_node(Ptr, u32, u32)),
        entry!(0x006c_5b20, obstacle_debug::add_bounding_box_node(Ptr, u32)),
        entry!(0x006c_5c50, obstacle_debug::remove_bounding_box_node(Ptr, u32)),
        entry!(0x006c_5ce0, obstacle_debug::queue_task(Ptr, u32) -> bool),
        // The builder's virtual-node appenders, door-flag test and heading accessors.
        // The builder's virtual-node run finder and flag accessors.
        // The pathfind solvers' random-angle helpers.
        // The manager's task-data delete, task read lock, message queue and message lifecycle.
        // The manager's yield flag and completion result.
        // The PathBuilder of run_006c8d00.
        entry!(0x006c_8d00, pathbuilder::builder_delete(Ptr<pathbuilder::PathBuilder>, u32) -> Ptr<pathbuilder::PathBuilder>),
        entry!(0x006c_8d30, pathbuilder::builder_new(Ptr<pathbuilder::PathBuilder>, Ptr, Ptr<pathbuilder::PathingSolution>) -> Ptr<pathbuilder::PathBuilder>),
        entry!(0x006c_8dd0, pathbuilder::water_filter_new(Ptr) -> Ptr),
        entry!(0x006c_8df0, pathbuilder::filter_new(Ptr) -> Ptr),
        entry!(0x006c_8e10, pathbuilder::prepare(Ptr<pathbuilder::PathBuilder>) -> bool),
        entry!(0x006c_8f50, pathbuilder::build_between_infos(Ptr<pathbuilder::PathBuilder>, u32, u32) -> bool),
        entry!(0x006c_90d0, pathbuilder::add_virtual_node(Ptr<pathbuilder::PathingSolution>, Ptr) -> u32),
        entry!(0x006c_9170, pathbuilder::update_from_node(Ptr<pathbuilder::PathBuilder>, u32, Ptr) -> i32),
        entry!(0x006c_9350, pathbuilder::remove_last_current_node(Ptr<pathbuilder::PathingSolution>)),
        entry!(0x006c_9380, pathbuilder::remove_current_node_at(Ptr<pathbuilder::PathingSolution>, u32)),
        entry!(0x006c_93a0, pathbuilder::clear_loaded_range(Ptr<pathbuilder::PathingSolution>)),
        entry!(0x006c_93d0, pathbuilder::reset_loaded_range(Ptr<pathbuilder::PathBuilder>) -> u32),
        entry!(0x006c_93f0, pathbuilder::reset_nodes(Ptr<pathbuilder::PathBuilder>, u32) -> i32),
        // The array template instances of the pathbuilder unit (batch 26b): the pathing-node
        // array's remove and clear, the location/edge/search-link/search-node array
        // constructors, the scrap-array constructors and destructors, the bool array's push,
        // the scrap-heap allocate and reallocate, the edge array's allocate, reallocate and
        // sized init, and the scalar deleting destructors.
        entry!(0x006c_f000, pathbuilder::remove_pathing_node(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006c_f120, pathbuilder::clear_pathing_nodes(Ptr<SimpleArray>, bool)),
        entry!(0x006c_f180, pathbuilder::location_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006c_f1b0, pathbuilder::location_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006c_f200, pathbuilder::edge_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006c_f230, pathbuilder::edge_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006c_f250, pathbuilder::edge_array_allocate(Ptr, u32) -> u32),
        entry!(0x006c_f280, pathbuilder::edge_array_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006c_f2a0, pathbuilder::info_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_f3a0, pathbuilder::reference_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_f440, pathbuilder::reference_scrap_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006c_f520, pathbuilder::bool_array_add(Ptr<SimpleArray>, Ptr) -> u32),
        entry!(0x006c_f570, pathbuilder::bool_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_f670, pathbuilder::bool_scrap_array_allocate(Ptr, u32) -> u32),
        entry!(0x006c_f6a0, pathbuilder::bool_scrap_array_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006c_f780, pathbuilder::segment_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_f840, pathbuilder::segment_scrap_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006c_f9a0, pathbuilder::search_link_array_new(Ptr<SimpleArray>, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_f9d0, pathbuilder::search_node_array_new(Ptr<SimpleArray>, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fa00, pathbuilder::tri_handle_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fac0, pathbuilder::tri_handle_scrap_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006c_fb20, pathbuilder::int_scrap_array_new(Ptr<SimpleArray>, u32, u32, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fbc0, pathbuilder::int_scrap_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006c_fc80, pathbuilder::edge_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fcb0, pathbuilder::info_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fce0, pathbuilder::reference_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fd10, pathbuilder::segment_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fd40, pathbuilder::bool_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fd70, pathbuilder::segment_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fda0, pathbuilder::tri_handle_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fdd0, pathbuilder::tri_handle_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006c_fe00, pathbuilder::int_scrap_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006d_0310, pathbuilder::edge_array_init(Ptr<SimpleArray>, u32, u32)),
        // The ray-cast search (`PathingSearchRayCast`) of pathingsearchraycast: the constructor
        // and destructors, `BuildPath`, the cache's build and release, `InitRayCasts`, the
        // stepped and single casts, the edges' bounds and the edge removal.







        // The navmesh maths: the XY-plane segment and line intersections and the segment-circle test.

        // The unnamed load/save helpers of run_006b4850.

        // The hkpEntityActivationListener interface of run_006c00d0.

        // The circle geometry of the path smoother (run_006bab00).

                entry!(0x0040_19b0, point::root(f32) -> f32),
                entry!(0x0040_19d0, point::root_rounded(f32) -> f32),
                entry!(0x0040_8840, point::abs(f32) -> f32),
                entry!(0x0043_9180, point::scale_by(Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
                entry!(0x0043_9e90, point::add(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x0043_9ef0, point::subtract(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x0044_1110, location::world_space(Ptr<PathingLocation>) -> u32),
                entry!(0x0045_7990, point::length(Ptr<NiPoint3>) -> f32),
                entry!(0x0045_79e0, point::root_of(f32) -> f32),
                entry!(0x0049_c4c0, search::hash_16(Ptr<Counter>, u16) -> u32),
                entry!(0x004a_0bd0, point::negated(Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x004a_3760, point::scaled(Ptr<NiPoint3>, f32, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x004a_7290, point::length_squared(Ptr<NiPoint3>) -> f32),





                entry!(0x0058_9850, point::length_2d(Ptr<Point2>) -> f32),
                entry!(0x0059_5c80, point::length_xy_squared(Ptr<NiPoint3>) -> f32),
                entry!(0x0063_c8a0, point::add_to(Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),













                entry!(0x006927d0, search::construct_small_elements(Ptr, u32, u32)),
                entry!(0x0069_0770, triangle::has_cover_flags(Ptr<NavMeshTriangle>) -> bool),
                entry!(0x0069_0790, triangle::clear_edge_info(Ptr<NavMeshTriangle>, u32)),
                entry!(0x0069_07d0, triangle::clear_edge_info_to(Ptr<NavMeshTriangle>, u32, u16)),




                entry!(0x0069_0df0, triangle::set_vertex(Ptr<NavMeshTriangle>, u32, u16)),
                entry!(0x0069_0e10, triangle::has_edge_info(Ptr<NavMeshTriangle>) -> bool),
                entry!(0x0069_0e30, triangle::set_edge_info(Ptr<NavMeshTriangle>, u32, u16)),
                entry!(0x0069_0e70, triangle::flag_0x400(Ptr<NavMeshTriangle>) -> bool),

                entry!(0x0069_0fe0, triangle::add_vertex(Ptr<NavMesh>, Ptr) -> u32),



                entry!(0x0069_17d0, search::index_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x0069_1800, search::index_array_drop(Ptr<SimpleArray>)),
                entry!(0x0069_1820, search::push_index(Ptr<SimpleArray>, Ptr) -> u32),
                entry!(0x0069_1870, search::allocate_indices(Ptr<SimpleArray>, u32) -> u32),
                entry!(0x0069_18a0, search::copy_indices(Ptr<SimpleArray>, u32, u32) -> u32),
                entry!(0x0069_19a0, search::array_dtor(Ptr)),
                entry!(0x0069_1a00, search::array_dtor_body(Ptr)),
                entry!(0x0069_1c60, search::copy_entry_12(Ptr, Ptr) -> Ptr),
                entry!(0x0069_1c90, search::remove_entries_12(Ptr<SimpleArray>, u32, u32)),
                entry!(0x0069_1d20, search::reallocate_entries_12(Ptr<SimpleArray>, u32, u32) -> u32),
                entry!(0x0069_1e50, search::keys_equal_16(Ptr, u16, u16) -> bool),
                entry!(0x0069_2200, search::next_index(Ptr<SimpleArray>) -> u32),
                entry!(0x0069_2290, search::init_indices(Ptr<SimpleArray>, u32, u32)),
                entry!(0x0069_2320, arrays::construct_2320(Ptr, u32, u32)),
                entry!(0x0069_23c0, arrays::element_ctor_23c0(Ptr) -> Ptr),
                entry!(0x0069_23f0, arrays::init_23f0(Ptr<SimpleArray>, u32, u32)),
                entry!(0x0069_2480, arrays::move_2480(Ptr, u32, u32, u32)),
                entry!(0x0069_2520, arrays::init_2520(Ptr<SimpleArray>, u32, u32)),
                entry!(0x0069_25b0, arrays::push_25b0(Ptr<SimpleArray>) -> u32),
                entry!(0x0069_2640, arrays::construct_2640(Ptr, u32, u32)),
                entry!(0x0069_26e0, arrays::element_ctor_26e0(Ptr) -> Ptr),
                entry!(0x0069_2710, arrays::element_ctor_2710(Ptr) -> Ptr),

                entry!(0x0069_28a0, search::move_elements_40(Ptr<SimpleArray>, u32, u32, u32)),





                entry!(0x0069_50d0, search::entry_8(Ptr<SimpleArray>, u32) -> u32),


                entry!(0x0069_57d0, mesh_util::has_packed_edge_bits(Ptr<NavMeshTriangle>) -> bool),










                entry!(0x0069_8030, mesh_util::packed_edge_bits(Ptr<NavMeshTriangle>, u16) -> u32),


                entry!(0x0069_85f0, pov::copy_pair(Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),
                entry!(0x0069_8620, pov::relative(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),
                entry!(0x0069_8680, pov::quadrant(Ptr<Point2>) -> u32),
                entry!(0x0069_9590, mesh_util::undo_remove(Ptr, u32)),
                entry!(0x0069_9760, mesh_util::max_word(u32, u16) -> u32),
                entry!(0x0069_9790, mesh_util::triangle_type(Ptr) -> u32),

                entry!(0x0069_a660, pov::triangle_ref_set(Ptr<MeshEdge>, u32, u16) -> Ptr<MeshEdge>),
                entry!(0x0069_a690, pov::triangle_ref_copy(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
                entry!(0x0069_a6c0, pov::mesh_edge_set(Ptr<MeshEdge>, u32, u16, u32) -> Ptr<MeshEdge>),


                entry!(0x0069_a7d0, mesh_util::drop_embedded_lists(Ptr)),


                entry!(0x0069_af80, search::allocate_entries(Ptr<SimpleArray>, u32) -> u32),
                entry!(0x0069_b2c0, search::edge_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x0069_b2f0, search::edge_array_drop(Ptr<SimpleArray>)),
                entry!(0x0069_d0c0, search::bounds_triangle_array_delete(Ptr, u32) -> Ptr),
                entry!(0x0069_d0f0, element_array::construct_elements(Ptr, u32, u32)),
                entry!(
            0x0069_d140,
            element_array::init_element_array(Ptr<SimpleArray>, u32, u32)
        ),
                entry!(0x0069_d1d0, element_array::edge_extra_info_load(Ptr, Ptr, u32)),
                entry!(
            0x0069_d240,
            element_array::edge_extra_info_load_old(Ptr, Ptr, u32)
        ),
                entry!(0x0069_d280, element_array::grid_new(Ptr<NavMeshGrid>) -> Ptr<NavMeshGrid>),
                entry!(0x0069_d2d0, element_array::grid_reset(Ptr<NavMeshGrid>)),

                entry!(
            0x0069_d4b0,
            element_array::grid_collect_triangles(Ptr<NavMeshGrid>, Ptr, u32, Ptr)
        ),
                entry!(
            0x0069_d790,
            element_array::grid_cell_corner(Ptr<NavMeshGrid>, Ptr, u32, u32) -> Ptr
        ),
                entry!(0x0069_d800, element_array::grid_setup(Ptr<NavMeshGrid>, Ptr, Ptr, u32)),
                entry!(0x0069_dec0, search::list_element(Ptr, u32) -> u32),

                entry!(0x0069_e090, pov::ref_is_set(Ptr) -> bool),
                entry!(0x0069_e0c0, point::on_circle(Ptr<Point2>, Ptr<NiPoint3>, f32) -> Ptr<NiPoint3>),
                entry!(0x0069_e110, pov::pov_search_new(Ptr) -> Ptr),
                entry!(0x0069_e390, search::first_word_at_94(Ptr) -> u32),


                entry!(0x0069_ef80, search::request_radius(Ptr) -> f64),
                entry!(0x0069_efd0, pov_arrays::release_member(Ptr)),

                entry!(0x0069_f920, pov_search_misc::append_node(Ptr, u32, u32) -> u32),
                entry!(0x006a_0480, pov::vertex_new(Ptr) -> Ptr),
                entry!(0x006a_04b0, pov::sphere_new(Ptr<Sphere>, Ptr<NiPoint3>, f32) -> Ptr<Sphere>),
                entry!(0x006a_04e0, pov::angle_new(Ptr<Point2>, f32) -> Ptr<Point2>),
                entry!(0x006a_05e0, pov::arc_new(Ptr<Arc>, Ptr<Point2>, Ptr<Point2>, u32) -> Ptr<Arc>),
                entry!(0x006a_0620, pov::arc_assign(Ptr<Arc>, Ptr<Arc>) -> Ptr<Arc>),
                entry!(0x006a_0660, pov::arc_contains(Ptr<Arc>, Ptr<Point2>) -> bool),
                entry!(0x006a_0870, pov::tangents_new(Ptr) -> Ptr),
                entry!(0x006a_0c10, pov::edge_location_new(Ptr<EdgeLocation>, Ptr<MeshEdge>, Ptr<NiPoint3>) -> Ptr<EdgeLocation>),
                entry!(0x006a_0e50, pov::edge_location_copy(Ptr<EdgeLocation>, Ptr<EdgeLocation>) -> Ptr<EdgeLocation>),
                entry!(0x006a_0e90, pov::rotated(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> Ptr<Point2>),




                entry!(0x006a_14e0, pov_arrays::pov_array_dtor(Ptr)),
                entry!(0x006a_1700, pov_arrays::pov_list_array_dtor(Ptr)),
                entry!(0x006a_1890, pov_arrays::search_node_array_dtor(Ptr)),
                entry!(0x006a_18e0, pov_arrays::search_link_array_dtor(Ptr)),
                entry!(0x006a_19e0, pov_arrays::vert_handle_list_array_dtor(Ptr)),
                entry!(0x006a_1a30, pov_arrays::remove_index_array_dtor(Ptr)),


                entry!(0x006a_1f90, search::scrap_new(u32, Ptr) -> u32),




                entry!(0x006a_64b0, search::mesh_node_map_drop(Ptr<Counter>)),
                entry!(0x006a_65b0, search::cell_node_map_drop(Ptr<Counter>)),
                entry!(0x006a_68b0, search::fwd_68d0(Ptr)),
                entry!(0x006a_68d0, search::member_8_ctor(Ptr)),
                entry!(0x006a_68f0, search::construct_zeroed_fours(Ptr, u32, u32)),
                entry!(0x006a_6a40, search::nav_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
                entry!(0x006a_6eb0, search::location_center(Ptr<SearchLocation>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),

                entry!(0x006a_79c0, search::is_goal(Ptr<AStarSearch>, Ptr) -> bool),
                entry!(0x006a_7ad0, search::element(Ptr, u32) -> u32),

                entry!(0x006a_7b10, search::search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
                entry!(0x006a_7f50, search::first_float(Ptr<SortNode>) -> f64),
                entry!(0x006a_8500, search::free_data(Ptr<SimpleArray>)),
                entry!(0x006a_8a30, search::construct_20s(Ptr, u32, u32)),
                entry!(0x006a_9200, search::flee_search_new(Ptr) -> Ptr),
                entry!(0x006a_9290, search::flee_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006a_92c0, search::flee_dtor(Ptr)),
                entry!(0x006a_94f0, search::node_key(Ptr, Ptr, u16) -> u32),
                entry!(0x006a_9520, location::is_valid(Ptr<PathingLocation>) -> bool),
                entry!(0x006a_9540, search::at_34(Ptr) -> u32),
                entry!(0x006a_9560, search_variants::allow_incomplete_path(Ptr) -> u8),
                entry!(0x006a_9cb0, search::hide_search_new(Ptr) -> Ptr),
                entry!(0x006a_9d30, search_variants::hide_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006a_9d60, search_variants::hide_ctor_body(Ptr)),
                entry!(0x006a_a620, search::los_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
                entry!(0x006a_a6e0, search_variants::los_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006a_a710, search_variants::los_dtor_body(Ptr)),
                entry!(0x006a_abd0, los::location_position(Ptr, Ptr) -> Ptr),
                entry!(0x006a_abf0, los::flag_byte(Ptr) -> u8),
                entry!(0x006a_b150, los::copy_member_c8(Ptr, Ptr) -> Ptr),
                entry!(0x006a_b360, point::member_b4(Ptr) -> Ptr),
                entry!(0x006a_b380, point::copy_member_point(Ptr, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x006a_b3b0, los::los_score(Ptr, u32, u32) -> u8),
                entry!(0x006a_b410, search::max_cost_search_new(Ptr<layout::MaxCostSearch>) -> Ptr<layout::MaxCostSearch>),
                entry!(0x006a_b450, max_cost::scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006a_b480, max_cost::dtor_body(Ptr)),
                entry!(0x006a_bb60, max_cost::is_goal_node(Ptr, Ptr) -> bool),
                entry!(0x006a_bb90, max_cost::best_node_so_far(Ptr) -> u32),
                entry!(0x006a_bc30, max_cost::simple_array_dtor(Ptr)),
                entry!(0x006a_bc50, max_cost::scrap_array_dtor(Ptr)),
                entry!(0x006a_bf60, search::search_node_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006a_bf90, search::search_link_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006a_bfc0, search::location_array_drop(Ptr<SimpleArray>)),
                entry!(0x006a_bfe0, search::location_array_delete(Ptr, u32) -> Ptr),
                entry!(0x006a_c010, search::array_clear_sized(Ptr<SimpleArray>, u8)),
                entry!(0x006a_c070, search::destruct_elements_28(Ptr, u32, u32)),
                entry!(0x006a_c0b0, search::element_28_delete(Ptr, u32) -> Ptr),
                entry!(0x006a_c0e0, search::sl_point_search_new(Ptr) -> Ptr),
                entry!(0x006a_c180, slpoint::sl_point_delete(Ptr, u32) -> Ptr),
                entry!(0x006a_c1b0, slpoint::sl_point_dtor(Ptr)),
                entry!(0x006a_c220, slpoint::sl_point_run(Ptr, u32, u32, u32) -> bool),
                entry!(
            0x006a_c340,
            slpoint::sl_point_run_word(Ptr, u32, u32, u32, u32, u32) -> u32
        ),
                entry!(0x006a_c3f0, slpoint::sl_point_is_goal(Ptr, Ptr) -> bool),
                entry!(0x006a_c8b0, slpoint::sl_point_test(Ptr, Ptr, Ptr, u32, Ptr) -> bool),
                entry!(0x006a_d180, navsearch::scale_point_2d(Ptr, f32) -> Ptr),
                entry!(
            0x006a_d1b0,
            navsearch::node_scrap_array_new(Ptr, u32, u32, u32) -> Ptr
        ),
                entry!(
            0x006a_d250,
            navsearch::link_scrap_array_new(Ptr, u32, u32, u32) -> Ptr
        ),
                entry!(
            0x006a_d2f0,
            navsearch::side_field_pack(Ptr, u16, u16, u8, u8)
        ),
                entry!(0x006a_d3b0, navsearch::quantize_scaled(f32, bool, bool) -> u32),
                entry!(0x006a_d4c0, navsearch::pov_search_new(Ptr) -> Ptr),
                entry!(0x006a_d660, smoother_pov::search_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006a_d690, smoother_pov::search_dtor_body(Ptr)),
                entry!(0x006a_d770, smoother_pov::run(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
                entry!(0x006a_dcb0, smoother_pov::build_povs(Ptr)),
                entry!(0x006a_e120, smoother_pov::pov_ctor(Ptr) -> Ptr),
                entry!(0x006a_e190, smoother_pov::start_pov(Ptr)),
                entry!(0x006a_e280, smoother_pov::goal_pov(Ptr)),
                entry!(0x006a_e370, smoother_pov::edge_verts(Ptr)),
                entry!(0x006a_ea90, smoother_pov::add_left_vert(Ptr, Ptr, Ptr)),
                entry!(0x006a_eb00, smoother_pov::add_right_vert(Ptr, Ptr, Ptr)),
                entry!(0x006a_eb70, smoother_pov::edge_vert_ctor(Ptr) -> Ptr),
                entry!(0x006a_eba0, smoother_pov::corner_pov(Ptr, Ptr, u32, u8)),
                entry!(0x006a_efc0, smoother_pov::obstacle_povs(Ptr)),
                entry!(0x006a_f2b0, smoother_pov::avoid_node_povs(Ptr)),
                entry!(0x006a_f500, smoother_pov::side_povs(Ptr)),
                entry!(0x006a_fcc0, smoother_pov::write_solution(Ptr, u8)),
                entry!(0x006b_0570, smoother_pov::set_node_point(Ptr, Ptr)),
                entry!(0x006b_05a0, smoother_pov::last_node(Ptr) -> Ptr),
                entry!(0x006b_05d0, search::byte_at_40(Ptr) -> u8),
                entry!(0x006b_05f0, smoother_pov::walk_segment(Ptr, u32, u16, Ptr, Ptr)),
                entry!(0x006b_0a60, smoother_pov::side_direction(Ptr, Ptr, Ptr, u32) -> Ptr),
                entry!(0x006b_0ad0, smoother_pov::get_node_connections(Ptr, Ptr, Ptr) -> bool),
                entry!(0x006b_0f40, smoother_pov::try_connection(Ptr, Ptr, Ptr, Ptr) -> bool),
                entry!(0x006b_1970, smoother_pov::link_to_goal(Ptr) -> bool),
                entry!(0x006b_1d80, smoother_pov::link_ctor(Ptr) -> Ptr),
                entry!(0x006b_1dc0, smoother_pov::is_goal_node(Ptr, Ptr) -> bool),
                entry!(0x006b_1df0, smoother_pov::set_node_data(Ptr, Ptr, Ptr, u32)),
                (0x006b_1e50, walk_arc_entry as AbiFn),
                entry!(0x006b_2060, smoother_pov::check_segment(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
                (0x006b_23d0, walk_arc_fits_entry as AbiFn),
                entry!(0x006b_25f0, smoother_pov::triple_check_segment(Ptr, Ptr, Ptr, Ptr, u8, u8, Ptr) -> bool),
                entry!(0x006b_2c00, smoother_pov::avoid_cost(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
                entry!(0x006b_2fc0, smoother_pov::narrow_edges(Ptr, Ptr) -> bool),
                entry!(0x006b_30e0, smoother_pov::link_at(Ptr, u32) -> Ptr),
                entry!(0x006b_3100, smoother_pov::link_last(Ptr) -> Ptr),
                entry!(0x006b_3120, smoother_pov::edge_vert_at(Ptr, u32) -> Ptr),
                entry!(0x006b_3140, smoother_pov::edge_vert_last(Ptr) -> Ptr),
                entry!(0x006b_3160, search::entry_14(Ptr<SimpleArray>, u32) -> u32),
                entry!(0x006b_3180, smoother_pov::triangle_first(Ptr) -> Ptr),
                entry!(0x006b_31a0, smoother_pov::triangle_last(Ptr) -> Ptr),
                entry!(0x006b_31c0, smoother_pov::astar_ctor(Ptr) -> Ptr),
                entry!(0x006b_3270, smoother_pov::astar_dtor(Ptr)),
                entry!(0x006b_32f0, smoother_pov::add_start_node(Ptr, u32, Ptr, f32) -> u32),
                entry!(0x006b_3380, smoother_pov::run_search(Ptr, Ptr, Ptr, u8) -> bool),
                entry!(0x006b_3420, smoother_pov::find_or_add_node(Ptr, u32, f32, Ptr) -> u32),
                entry!(0x006b_3570, smoother_pov::pov_array_ctor(Ptr) -> Ptr),
                entry!(0x006b_35a0, smoother_pov::pov_array_dtor(Ptr)),
                entry!(0x006b_35c0, smoother_pov::node_array_ctor(Ptr) -> Ptr),
                entry!(0x006b_35f0, smoother_pov::node_array_dtor(Ptr)),
                entry!(0x006b_3610, smoother_pov::link_array_ctor(Ptr) -> Ptr),
                entry!(0x006b_3640, smoother_pov::link_array_dtor(Ptr)),
                entry!(0x006b_3660, smoother_arrays::link_array_append(Ptr<SimpleArray>, Ptr) -> u32),
                entry!(0x006b_36b0, smoother_pov::link_buffer_allocate(Ptr, u32) -> u32),
                entry!(0x006b_36e0, smoother_arrays::edge_vert_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006b_3710, smoother_arrays::edge_vert_array_drop(Ptr<SimpleArray>)),
                entry!(0x006b_3730, smoother_arrays::vert_array_append(Ptr<SimpleArray>, Ptr) -> u32),
                entry!(0x006b_3780, smoother_pov::edge_vert_buffer_allocate(Ptr, u32) -> u32),
                entry!(0x006b_37b0, smoother_pov::holder_new(Ptr, u32) -> Ptr),
                entry!(0x006b_37e0, smoother_pov::holder_drop(Ptr)),
                entry!(0x006b_3800, smoother_arrays::navmesh_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006b_3830, smoother_arrays::navmesh_array_drop(Ptr<SimpleArray>)),
                entry!(0x006b_3850, smoother_pov::astar_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_3880, smoother_arrays::pov_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_38b0, smoother_arrays::node_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_38e0, smoother_arrays::link_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_3910, smoother_pov::link_copy(Ptr, Ptr) -> Ptr),
                entry!(0x006b_3970, smoother_pov::edge_vert_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_39a0, pov::edge_pair_copy(Ptr<EdgePair>, Ptr<EdgePair>) -> Ptr<EdgePair>),
                entry!(0x006b_3a00, smoother_pov::navmesh_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_3a30, smoother_pov::search_loop_entry(Ptr) -> u32),
                entry!(0x006b_3cb0, smoother_pov::build_path(Ptr, Ptr, Ptr, Ptr) -> bool),
                entry!(0x006b_3d90, smoother_pov::heap_new_node(Ptr) -> u32),
                entry!(0x006b_3de0, search::slots_new(Ptr) -> Ptr),
                entry!(0x006b_3e10, smoother_pov::queue_push(Ptr, Ptr)),
                entry!(0x006b_3eb0, search::init_vertices(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006b_3f40, search::init_nodes(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006b_3fd0, smoother_pov::link_index_of_new(Ptr) -> u32),
                entry!(0x006b_4060, search::next_slot(Ptr<SimpleArray>) -> u32),
                entry!(0x006b_40f0, search::construct_32s(Ptr, u32, u32)),
                entry!(0x006b_4190, smoother_pov::edge_vert_init(Ptr, u32, u32)),
                entry!(0x006b_4220, smoother_pov::scrap_array_ctor(Ptr) -> Ptr),
                entry!(0x006b_42a0, smoother_pov::astar_node_array_dtor(Ptr)),
                entry!(0x006b_42c0, smoother_pov::node_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_42f0, smoother_pov::scrap_array_dtor(Ptr)),
                entry!(0x006b_4350, smoother_pov::queue_pop(Ptr) -> u32),
                entry!(0x006b_43f0, smoother_pov::node_ctor(Ptr) -> Ptr),
                entry!(0x006b_4450, smoother_pov::link_set_size(Ptr, u32, u8)),
                entry!(0x006b_4590, smoother_pov::link_grow(Ptr, u32, u32)),
                entry!(0x006b_4640, smoother_pov::scrap_array_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_4670, smoother_pov::astar_node_array_ctor(Ptr) -> Ptr),

                entry!(0x006b_4850, loadsave::scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006b_4880, loadsave::fixed_part_size(Ptr) -> u32),
                entry!(0x006b_48f0, loadsave::save_fixed_part(Ptr, u32)),
                entry!(0x006b_4b50, loadsave::load_fixed_part(Ptr, u32, Ptr, i32)),
                entry!(0x006b_4e10, loadsave::connections_size(Ptr) -> u32),
                entry!(0x006b_4e80, loadsave::save_connections(Ptr, u32)),


                entry!(0x006b_81d0, search::keys_equal(Ptr, u32, u32) -> u8),
                entry!(0x006b_8310, search::free_item(Ptr, Ptr)),
                entry!(0x006b_8340, search::info_search_new(Ptr<AStarSearch>) -> Ptr<AStarSearch>),
                entry!(0x006b_8c20, search::info_is_goal(Ptr, Ptr) -> u32),
                entry!(0x006b_9130, search::second_float(Ptr<SortNode>) -> f64),
                entry!(0x006b_9470, search::queue_new(Ptr<AStarQueue>) -> Ptr<AStarQueue>),
                entry!(0x006b_9710, search::sort_key(Ptr<SortNode>) -> f32),
                entry!(0x006b_9790, geometry::barycentric_copied(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr) -> bool),
                entry!(0x006b_9820, geometry::barycentric_2d(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr) -> bool),
                entry!(0x006b_9940, geometry::distance_to_line(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> f32),
                entry!(0x006b_99e0, geometry::dot_2d(Ptr<Point2>, Ptr<Point2>) -> f32),
                entry!(0x006b_9a10, geometry::segment_plane(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> i32),
                entry!(0x006b_9b10, pov::distance_to_segment(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr) -> f32),
                entry!(0x006b_9c20, geometry::closest_on_segment(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x006b_9cf0, pov::height_in(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr, f32, f32) -> bool),
                entry!(0x006b_9e90, pov::crossing(Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>, Ptr<Point2>) -> bool),
                entry!(0x006b_a010, geometry::segments_cross(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a100, geometry::crossing_at(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a240, pov::intersection(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a3d0, navmeshmath::segment_line_2d(Ptr<Point2>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<Point2>),
                entry!(0x006b_a550, navmeshmath::segment_line(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x006b_a6e0, navmeshmath::line_hit_by_segment(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a7e0, navmeshmath::segment_hit_by_line(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a8c0, navmeshmath::circle_tangents(Ptr<NiPoint3>, f32, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_a9e0, navmeshmath::segment_circle_intersection(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, f32) -> bool),
                entry!(0x006b_ab00, pov::segment_within(Ptr<NiPoint3>, f32, Ptr<NiPoint3>, Ptr<NiPoint3>) -> bool),
                entry!(0x006b_ac20, circle::segment_circle(Ptr<Sphere>, Ptr<circle::Segment>, Ptr) -> bool),
                entry!(0x006b_b510, circle::add_offset(Ptr<circle::Segment>, Ptr<NiPoint3>)),
                entry!(0x006b_b540, circle::direction(Ptr<circle::Segment>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x006b_b570, pov::sphere_tangents(Ptr<Sphere>, Ptr<Sphere>, u32, Ptr) -> u32),
                entry!(0x006b_b8b0, circle::circle_test(Ptr<Sphere>, Ptr, Ptr<Sphere>) -> bool),
                entry!(0x006b_bad0, circle::random_in_triangle(Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>, Ptr<NiPoint3>) -> Ptr<NiPoint3>),
                entry!(0x006b_c870, pov::mesh_edge_copy(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
                entry!(0x006b_c8b0, pov::queue_pair_new(Ptr) -> Ptr),

                entry!(0x006b_fd40, arrays::push_bfd40(Ptr<SimpleArray>) -> u32),
                entry!(0x006b_fdd0, arrays::construct_1c(Ptr, u32, u32)),
                entry!(0x006b_fe70, arrays::init_1c(Ptr<SimpleArray>, u32, u32)),
                entry!(
            0x006b_ff00,
            arrays::obstacle_vertex_array_dtor(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
                entry!(
            0x006b_ff30,
            arrays::obstacle_edge_array_dtor(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
                entry!(0x006b_ff60, arrays::grow_bff60(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006c_0010, arrays::move_c0010(Ptr, u32, u32, u32)),
                entry!(0x006c_00b0, obstacle_listener_ctors::deactivation_listener_new(Ptr) -> Ptr),
                entry!(0x006c_00d0, activation_listener::deleting_destructor_00d0(Ptr, u32) -> Ptr),
                entry!(0x006c_0100, activation_listener::activation_listener_new(Ptr) -> Ptr),
                entry!(0x006c_0120, activation_listener::deleting_destructor_0120(Ptr, u32) -> Ptr),
                entry!(0x006c_0150, activation_listener::activation_listener_destructor(Ptr)),
                entry!(0x006c_0170, activation_listener::activation_listener_forwarder(Ptr)),
                entry!(0x006c_0210, obstacle_listener_ctors::removal_listener_new(Ptr) -> Ptr),
                entry!(0x006c_0230, obstacle_listener_ctors::removal_listener_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006c_0260, obstacle_listener_ctors::removal_listener_drop(Ptr)),









                entry!(0x006c_1c70, obstacle_listeners::queue_obstacle_add(Ptr, u32)),
                entry!(0x006c_1c90, obstacle_listeners::queue_obstacle_remove(Ptr, u32)),
                entry!(0x006c_1d60, obstacle_listeners::register_listeners(Ptr, u32)),
                entry!(0x006c_1da0, obstacle_listeners::add_entity_listener(Ptr, u32)),
                entry!(0x006c_1dd0, obstacle_listeners::add_activation_listener(Ptr, u32)),
                entry!(0x006c_1e00, obstacle_listeners::unregister_listeners(Ptr, u32)),
                entry!(0x006c_1e40, obstacle_listeners::remove_entity_listener(Ptr, u32)),
                entry!(0x006c_1e70, obstacle_listeners::remove_activation_listener(Ptr, u32)),

                entry!(0x006c_23c0, obstacle_data::obstacle_data_new(Ptr) -> Ptr),
                entry!(0x006c_2490, obstacle_data::obstacle_data_scalar_delete(Ptr, u32) -> Ptr),
                entry!(0x006c_24d0, obstacle_data::obstacle_data_drop(Ptr)),

                entry!(0x006c_4350, pov::mesh_edge_new(Ptr<MeshEdge>, Ptr<MeshEdge>) -> Ptr<MeshEdge>),
                entry!(0x006c_6a60, search::hash(Ptr<Counter>, u32) -> u32),
                entry!(0x006c_72f0, search::allocate_record(Ptr) -> Ptr),
                entry!(0x006c_7370, search::construct_record(Ptr) -> Ptr),
                entry!(0x006c_7390, search::construct_record_member(Ptr) -> Ptr),
                entry!(0x006c_7530, search::cell_array_base_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006c_7850, search::win32_tasklet_data_new(Ptr) -> Ptr),
                entry!(0x006c_78d0, search::tasklet_data_new(Ptr) -> Ptr),
                entry!(0x006c_78f0, obstacle::tasklet_vtable(Ptr)),
                entry!(0x006c_7910, obstacle::tasklet_data_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006c_7940, obstacle::task_base_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006c_7970, obstacle::obstacle_task_data_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006c_79a0, obstacle::obstacle_task_data_dtor(Ptr)),
                entry!(0x006c_85c0, obstacle::timer_byte(u32) -> u32),
                entry!(0x006c_87c0, obstacle::operations_array_ctor(Ptr) -> Ptr),
                entry!(0x006c_87f0, obstacle::operations_array_dtor(u32)),
                entry!(0x006c_89b0, obstacle::operations_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006c_8a90, arrays::construct_8a90(Ptr, u32, u32)),
                entry!(0x006c_8b30, arrays::element_ctor_8b30(Ptr) -> Ptr),
                entry!(0x006c_8b90, arrays::destruct_8b90(Ptr, u32, u32)),
                entry!(0x006c_8bd0, arrays::move_8bd0(Ptr, u32, u32, u32)),













                entry!(0x006c_9900, search::at_5c(u32) -> u32),
                entry!(0x006c_9920, builder_nodes::add_virtual_node_info(u32, u32) -> u32),
                entry!(0x006c_99c0, builder_nodes::add_virtual_node_point_info(u32, u32, u32) -> u32),
                entry!(0x006c_9a70, builder_nodes::add_virtual_node_info_point_door(u32, u32, u32, u32) -> u32),
                entry!(0x006c_9fa0, builder_accessors::set_incomplete(u32, u8)),
                entry!(0x006c_9fc0, builder_run::find_virtual_node_run(Ptr, i32, u32, u32) -> bool),
                entry!(0x006c_a0c0, builder_nodes::virtual_node_is_door(u32) -> bool),
                entry!(0x006c_a4c0, builder_accessors::first_tangent_uses_heading(u32) -> bool),
                entry!(0x006c_a4e0, builder_accessors::initial_heading(u32) -> f32),
                entry!(0x006c_a830, builder_accessors::node_has_flag_1(u32) -> bool),
                entry!(0x006c_aa20, builder_accessors::request_byte_a1(u32) -> bool),
                entry!(0x006c_b410, builder_accessors::ray_cast_request_drop(u32)),
                entry!(0x006c_b480, builder_accessors::ray_cast_path_new(u32) -> u32),
                entry!(0x006c_b4a0, builder_accessors::ray_cast_path_drop(u32)),
                entry!(0x006c_d1d0, builder_run::request_byte_0xa3(u32) -> bool),

                entry!(0x006c_fe30, arrays::destruct_fe30(Ptr, u32, u32)),
                entry!(0x006c_fe70, arrays::grow_fe70(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006c_ff20, arrays::destruct_ff20(Ptr, u32, u32)),
                entry!(0x006c_ff60, arrays::set_size_cff60(Ptr<SimpleArray>, u32, u8)),
                entry!(0x006d_00a0, arrays::construct_d00a0(Ptr, u32, u32)),
                entry!(0x006d_0140, arrays::init_d0140(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_01d0, arrays::set_size_d01d0(Ptr<SimpleArray>, u32, u8)),
                entry!(0x006d_03a0, arrays::array_a_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006d_03d0, search::construct_12s(Ptr, u32, u32)),
                entry!(0x006d_0420, arrays::array_b_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006d_0450, arrays::next_slot_0450(Ptr<SimpleArray>) -> u32),
                entry!(0x006d_04e0, arrays::array_dtor_04e0(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006d_0510, arrays::element_delete_0510(Ptr, u32) -> Ptr),
                entry!(0x006d_0540, arrays::move_0540(Ptr, u32, u32, u32)),
                entry!(0x006d_05e0, arrays::construct_05e0(Ptr, u32, u32)),
                entry!(0x006d_0680, arrays::grow_0680(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_0730, arrays::move_0730(Ptr, u32, u32, u32)),
                entry!(0x006d_07d0, arrays::move_07d0(Ptr, u32, u32, u32)),
                entry!(0x006d_1600, pathfind::random_angle() -> f32),
                entry!(0x006d_1620, pathfind::random_angle_on(Ptr) -> f32),
                entry!(0x006d_1bc0, pathfind_accessors::set_embedded_location(Ptr, Ptr)),
                entry!(0x006d_1be0, pathfind_accessors::first_ignored_goal(Ptr) -> u32),
                entry!(0x006d_1c00, pathfind_accessors::last_valid_node(Ptr) -> u32),
                entry!(0x006d_1c20, pathfind_accessors::closest_node(Ptr) -> u32),
                entry!(0x006d_1c40, pathfind_accessors::los_map(Ptr) -> u32),
                entry!(0x006d_2c00, pathfind_accessors::location_set_flag_2(Ptr<PathingLocation>)),
                entry!(0x006d_2c20, pathfind_accessors::min_distance(Ptr) -> f32),
                entry!(0x006d_2c40, pathfind_accessors::max_distance(Ptr) -> f32),
                entry!(0x006d_2c60, pathfind_accessors::set_cost_limit(Ptr, f32)),
                entry!(0x006d_4ca0, search::edges_equal(Ptr<MeshEdge>, Ptr<MeshEdge>) -> bool),
                entry!(0x006d_5320, location::world_location_new(Ptr) -> Ptr),


                entry!(0x006d_ad90, search::entry_14_of(Ptr<SimpleArray>, u32) -> u32),
                entry!(0x006d_b090, search::free_block(Ptr<SimpleArray>, u32)),
                entry!(0x006d_b4f0, search::append_edge(Ptr<SimpleArray>, u32) -> u32),
                entry!(0x006d_bcf0, search::construct_16s(Ptr, u32, u32)),
                entry!(0x006d_bde0, arrays::clear_54(Ptr<SimpleArray>, u8)),
                entry!(0x006d_be40, arrays::construct_bde0(Ptr, u32, u32)),
                entry!(0x006d_bee0, arrays::destruct_bde0(Ptr, u32, u32)),
                entry!(0x006d_bf20, arrays::move_bf20(Ptr, u32, u32, u32)),
                entry!(0x006d_bfc0, arrays::grow_bfc0(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_c100, arrays::node_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006d_c130, arrays::construct_dc130(Ptr, Ptr, u32)),
                entry!(0x006d_c1d0, arrays::init_dc1d0(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_c260, arrays::add_slot_dc260(Ptr<SimpleArray>) -> u32),
                entry!(0x006d_c2f0, arrays::float_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
                entry!(0x006d_c320, arrays::push_float(Ptr<SimpleArray>, Ptr) -> u32),
                entry!(
            0x006d_c370,
            arrays::crossed_triangle_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
                entry!(0x006d_c3a0, arrays::construct_dc3a0(Ptr, Ptr, u32)),
                entry!(0x006d_c440, arrays::init_dc440(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_c4d0, arrays::element_dc4d0_delete(Ptr, u32) -> Ptr),
                entry!(0x006d_c500, arrays::add_slot_dc500(Ptr<SimpleArray>) -> u32),
                entry!(0x006d_c590, arrays::grow_dc590(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006d_c640, arrays::move_dc640(Ptr, u32, u32, u32)),
                entry!(0x006d_c6e0, arrays::move_dc6e0(Ptr, u32, u32, u32)),
                entry!(0x006d_c780, avoid_node::cost_for_point(Ptr, Ptr) -> f32),
                entry!(0x006d_c990, avoid_node::array_cost_for_point(Ptr, Ptr) -> f32),
                entry!(0x006d_cbb0, location::new(Ptr<PathingLocation>) -> Ptr<PathingLocation>),
                entry!(0x006d_cc40, location::copy(Ptr<PathingLocation>, Ptr<PathingLocation>) -> Ptr<PathingLocation>),
                entry!(0x006d_cce0, location::assign(Ptr<PathingLocation>, Ptr<PathingLocation>) -> Ptr<PathingLocation>),
                entry!(0x006d_cee0, location::new_at(Ptr<PathingLocation>, u32, u32, u32) -> Ptr<PathingLocation>),
                entry!(0x006d_cf20, location::new_in(Ptr<PathingLocation>, Ptr<NiPoint3>, Ptr<NavMeshInfo>) -> Ptr<PathingLocation>),
                entry!(0x006d_d4f0, location::cell(Ptr<PathingLocation>) -> u32),
                entry!(0x006d_d610, location::mesh(Ptr<PathingLocation>, Ptr) -> bool),
                entry!(0x006d_d640, location::mesh_and_triangle(Ptr<PathingLocation>, Ptr, Ptr) -> bool),
                entry!(0x006d_d6a0, location::has_triangle(Ptr<PathingLocation>) -> bool),
                entry!(0x006d_f160, search::first_element(Ptr<SimpleArray>) -> u32),
                entry!(0x006d_f200, mark_set::mark_set_init(Ptr, u32, u32)),
                entry!(0x006d_f230, mark_set::mark_set_write(Ptr, Ptr) -> bool),
                entry!(0x006d_f440, mark_set::mark_set_read(Ptr, Ptr) -> bool),
                entry!(0x006d_f5f0, mark_set::mark_set_is_marked(Ptr, Ptr) -> bool),
                entry!(0x006d_f760, mark_set::index_getter_f760(Ptr) -> u16),
                entry!(0x006d_f780, mark_set::mark_set_mark(Ptr, Ptr, u8) -> bool),
                entry!(0x006e_0ea0, los_grid::table_ctor(Ptr, u32) -> Ptr),
                entry!(0x006e_0ed0, los_grid::element_at(Ptr, u32) -> Ptr),
                entry!(0x006e_0ef0, los_grid::table_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006e_0f20, los_grid::table_base_ctor(Ptr, u32) -> Ptr),
                entry!(0x006e_0f90, los_grid::table_dtor(Ptr)),
                entry!(0x006e_0ff0, los_grid::table_base_dtor(Ptr)),
                entry!(0x006e_1050, los_grid::cell_array_dtor(Ptr)),
                entry!(0x006e_1070, los_grid::char_array_ctor(Ptr) -> Ptr),
                entry!(0x006e_10a0, los_grid::word_array_dtor(Ptr)),
                entry!(0x006e_1280, search::placement_new_ones(Ptr, u32, u32)),
                entry!(0x006e_12c0, search::array_grow(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006e_1370, search::los_map_new(Ptr, u32, u32, u32, f32) -> Ptr),
                entry!(0x006e_1f80, los_map::min_byte(i8, i8) -> i8),
                entry!(0x006e_1fb0, los_map::max_byte(i8, i8) -> i8),
                entry!(0x006e_1fe0, los_map::children_set_size(Ptr, u32)),
                entry!(0x006e_2080, los_map::construct(Ptr, u32) -> Ptr),
                entry!(0x006e_20b0, los_map::ni_t_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006e_20e0, los_map::construct_base(Ptr, u32) -> Ptr),
                entry!(0x006e_2150, los_map::ni_t_map_dtor(Ptr)),
                entry!(0x006e_21b0, los_map::ni_t_map_base_dtor(Ptr)),
                entry!(0x006e_21e0, los_map::ni_t_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
                entry!(0x006e_2210, requests::default_new_2210(Ptr) -> Ptr),
                entry!(0x006e_2280, requests::construct_2280(Ptr, u32, Ptr) -> Ptr),
                entry!(0x006e_22d0, requests::destruct_22d0(Ptr)),
                entry!(0x006e_22f0, requests::activate_22f0(Ptr, u32) -> bool),
                entry!(0x006e_2330, requests::flags_2330(Ptr) -> bool),
                entry!(0x006e_2350, requests::save_2350(Ptr, u32)),
                entry!(0x006e_23b0, requests::load_23b0(Ptr, u32)),
                entry!(0x006e_3c90, search::construct_elements_24(Ptr, u32, u32)),
                entry!(0x006e_3d30, search::array_grow_3d30(Ptr<SimpleArray>, u32, u32)),
                entry!(0x006e_3e70, search::move_elements_24(Ptr, u32, u32, u32)),
                entry!(0x006e_3f10, search::delete_fwd_3a50(Ptr, u32) -> u32),
                entry!(0x006e_3f20, search::delete_fwd_3880(Ptr, u32) -> u32),
                entry!(
            0x006e_3f30,
            requests::close_point_new(Ptr<PathingRequestClosePoint>) -> Ptr<PathingRequestClosePoint>
        ),
                entry!(
            0x006e_3f70,
            requests::close_point_delete(Ptr<PathingRequestClosePoint>, u32) -> Ptr<PathingRequestClosePoint>
        ),
                entry!(
            0x006e_3fb0,
            requests::close_point_copy_new(Ptr<PathingRequestClosePoint>, Ptr<PathingRequestClosePoint>) -> Ptr<PathingRequestClosePoint>
        ),
                entry!(
            0x006e_4030,
            requests::close_point_copy_to(Ptr<PathingRequestClosePoint>, Ptr<PathingRequestClosePoint>)
        ),
                entry!(0x006e_41e0, cover_request::scalar_deleting_destructor(Ptr, u32) -> Ptr),
                entry!(0x006e_4320, cover_request::set_max_cover_distance(Ptr<PathingRequestCover>, f32)),
                entry!(0x006e_4340, cover_request::set_max_height_change(Ptr<PathingRequestCover>, f32)),
                entry!(0x006e_4360, cover_request::set_find_both_sides(Ptr<PathingRequestCover>, u8)),
                entry!(0x006e_4380, cover_request::set_find_behind_target(Ptr<PathingRequestCover>, u8)),
                entry!(0x006e_43a0, cover_request::set_sort_farthest_first(Ptr<PathingRequestCover>, u8)),
                entry!(0x006e_43c0, cover_request::set_sort_distance_from_target(Ptr<PathingRequestCover>, u8)),
                entry!(0x006e_43e0, cover_request::set_hide_cover(Ptr<PathingRequestCover>, u8)),
                entry!(0x006e_4400, cover_request::set_projection_vector(Ptr<PathingRequestCover>, u32)),
                entry!(
            0x006e_4a50,
            covered_move::covered_move_new(Ptr<PathingRequestCoveredMove>) -> Ptr<PathingRequestCoveredMove>
        ),
                entry!(
            0x006e_4ba0,
            covered_move::get_type_4ba0(Ptr<PathingRequestCoveredMove>) -> u32
        ),
                entry!(
            0x006e_4bb0,
            covered_move::covered_move_delete(Ptr<PathingRequestCoveredMove>, u32) -> Ptr<PathingRequestCoveredMove>
        ),
                entry!(
            0x006e_4bf0,
            covered_move::covered_move_dtor(Ptr<PathingRequestCoveredMove>)
        ),
                entry!(0x006e_4cd0, covered_move::search_info_delete(Ptr, u32) -> Ptr),
                entry!(0x006e_4d00, covered_move::search_info_dtor(Ptr)),
                entry!(
            0x006e_4d20,
            covered_move::covered_move_copy_new(Ptr<PathingRequestCoveredMove>, Ptr<PathingRequestCoveredMove>) -> Ptr<PathingRequestCoveredMove>
        ),
                entry!(
            0x006e_4dd0,
            covered_move::covered_move_copy_to(Ptr<PathingRequestCoveredMove>, Ptr<PathingRequestCoveredMove>)
        ),
                entry!(
            0x006e_4ef0,
            covered_move::set_height_4ef0(Ptr<PathingRequestCoveredMove>, f32)
        ),
                entry!(
            0x006e_4f10,
            covered_move::set_target_4f10(Ptr<PathingRequestCoveredMove>, Ptr)
        ),
                entry!(0x006e_4f50, covered_move::reset_target_4f50(Ptr<PathingRequestCoveredMove>)),
                entry!(
            0x006e_4f90,
            covered_move::unreachable_array_4f90(Ptr<PathingRequestCoveredMove>) -> Ptr<SimpleArray>
        ),
                entry!(
            0x006e_4fb0,
            covered_move::target_array_4fb0(Ptr<PathingRequestCoveredMove>) -> Ptr<SimpleArray>
        ),
                entry!(
            0x006e_4fd0,
            covered_move::save_game_4fd0(Ptr<PathingRequestCoveredMove>, Ptr)
        ),
                entry!(
            0x006e_51a0,
            covered_move::load_game_51a0(Ptr<PathingRequestCoveredMove>, Ptr)
        ),
                entry!(
            0x006e_5330,
            covered_move::uint_array_copy_to(Ptr<SimpleArray>, Ptr<SimpleArray>)
        ),
                entry!(
            0x006e_5390,
            requests::flee_new(Ptr<PathingRequestFlee>) -> Ptr<PathingRequestFlee>
        ),
                entry!(0x006e_53c0, requests::flee_delete(Ptr, u32) -> Ptr),
                entry!(
            0x006e_5400,
            requests::flee_copy_new(Ptr<PathingRequestFlee>, Ptr) -> Ptr<PathingRequestFlee>
        ),
                entry!(0x006e_5470, requests::flee_copy_to(Ptr<PathingRequestFlee>, Ptr)),
                entry!(0x006e_54b0, requests::flee_save(Ptr<PathingRequestFlee>, u32)),
                entry!(0x006e_54e0, requests::flee_load(Ptr<PathingRequestFlee>, u32)),
                entry!(
            0x006e_5510,
            requests::hide_new(Ptr<PathingRequestHide>) -> Ptr<PathingRequestHide>
        ),
                entry!(0x006e_55a0, requests::hide_delete(Ptr, u32) -> Ptr),
                entry!(0x006e_55e0, requests::hide_dtor(Ptr<PathingRequestHide>)),
                entry!(
            0x006e_5640,
            requests::hide_copy_new(Ptr<PathingRequestHide>, Ptr) -> Ptr<PathingRequestHide>
        ),
                entry!(0x006e_56f0, requests::hide_copy_to(Ptr<PathingRequestHide>, Ptr)),
                entry!(0x006e_5740, requests::hide_save(Ptr<PathingRequestHide>, u32)),
                entry!(0x006e_5790, requests::hide_load(Ptr<PathingRequestHide>, u32)),
                entry!(0x006e_57e0, los_request::new(Ptr<PathingRequestLOS>) -> Ptr<PathingRequestLOS>),
                entry!(0x006e_5890, los_request::scalar_deleting_destructor(Ptr<PathingRequestLOS>, u32) -> Ptr<PathingRequestLOS>),
                entry!(0x006e_58d0, los_request::destructor(Ptr<PathingRequestLOS>)),
                entry!(0x006e_5940, los_request::copy_new(Ptr<PathingRequestLOS>, Ptr<PathingRequestLOS>) -> Ptr<PathingRequestLOS>),
                entry!(0x006e_5a40, los_request::set_search_center(Ptr<PathingRequestLOS>, u32, u32, u32, f32)),
                entry!(0x006e_5a80, los_request::copy_to(Ptr<PathingRequestLOS>, Ptr<PathingRequestLOS>)),
                entry!(0x006e_5b20, los_request::save_game(Ptr<PathingRequestLOS>, Ptr)),
                entry!(0x006e_5c00, los_request::load_game(Ptr<PathingRequestLOS>, Ptr)),
                entry!(
            0x006e_5d10,
            requests::opt_new(Ptr<PathingRequestOptimalLocation>) -> Ptr<PathingRequestOptimalLocation>
        ),
                entry!(0x006e_5d70, requests::opt_delete(Ptr, u32) -> Ptr),
                entry!(
            0x006e_5db0,
            requests::opt_copy_new(Ptr<PathingRequestOptimalLocation>, Ptr) -> Ptr<PathingRequestOptimalLocation>
        ),
                entry!(
            0x006e_5e60,
            requests::opt_copy_to(Ptr<PathingRequestOptimalLocation>, Ptr)
        ),
                entry!(0x006e_5ee0, requests::opt_set_max(Ptr, f32)),
                entry!(0x006e_5f00, requests::opt_save(Ptr<PathingRequestOptimalLocation>, u32)),
                entry!(0x006e_5f50, requests::opt_load(Ptr<PathingRequestOptimalLocation>, u32)),
                entry!(0x006e_5fa0, request::new(Ptr<PathingRequestSafeStraightLine>) -> Ptr<PathingRequestSafeStraightLine>),
                entry!(0x006e_5fd0, request::scalar_deleting_destructor(Ptr, u32) -> Ptr),
                entry!(0x006e_6010, request::copy_new(Ptr<PathingRequestSafeStraightLine>, Ptr) -> Ptr<PathingRequestSafeStraightLine>),
                entry!(0x006e_6080, request::copy_to(Ptr<PathingRequestSafeStraightLine>, Ptr)),
                entry!(0x006e_60c0, request::set_target(Ptr<PathingRequestSafeStraightLine>, u32)),
                entry!(0x006e_60e0, request::save_game(Ptr<PathingRequestSafeStraightLine>, u32)),
                entry!(0x006e_6110, request::load_game(Ptr<PathingRequestSafeStraightLine>, u32)),
                entry!(0x006e_6140, request::init_load_game(Ptr<PathingRequestSafeStraightLine>, u32)),
                entry!(
            0x006e_61a0,
            raycast::construct(Ptr<PathingSearchRayCast>) -> Ptr<PathingSearchRayCast>
        ),

        entry!(0x006e_cce0, manager_lists::tls_data_init(Ptr)),
        entry!(0x006e_cc70, manager_lists::free_list_prepend(Ptr<manager_lists::FreeList>, Ptr)),
        entry!(
            0x006e_cc40,
            manager_lists::free_list_new(Ptr<manager_lists::FreeList>) -> Ptr<manager_lists::FreeList>
        ),
        entry!(
            0x006e_cc20,
            manager_lists::node_base_new(Ptr<manager_lists::NodeBase>) -> Ptr<manager_lists::NodeBase>
        ),
        entry!(
            0x006e_cc00,
            manager_lists::item_base_new(Ptr<manager_lists::ItemBase>) -> Ptr<manager_lists::ItemBase>
        ),
        // ---- batch 21: leftovers ----
        entry!(0x006e_6da0, placement_new::placement_new(u32, u32) -> u32),
        entry!(0x006f_5370, virtual_node::distant_block_dtor(Ptr)),
        entry!(0x006f_5160, virtual_node::distant_block_new(Ptr, Ptr, u32, u32, u32, u8) -> Ptr),
        entry!(0x006f_5100, virtual_node::load_game(Ptr<layout::VirtualPathingNode>, Ptr)),
        entry!(0x006f_50b0, virtual_node::save_game(Ptr<layout::VirtualPathingNode>, Ptr)),
        entry!(0x006f_5060, virtual_node::set_location(Ptr, u32)),
        entry!(0x006f_5020, virtual_node::resolve_navmesh(Ptr)),
        entry!(0x006f_4f90, virtual_node::from_point_object(Ptr, u32, u32) -> Ptr),
        entry!(
            0x006f_4f00,
            virtual_node::from_object_point_door(Ptr, u32, u32, u32) -> Ptr
        ),
        entry!(0x006f_4ed0, virtual_node::copy_point_to_location(Ptr, u32)),
        entry!(0x006f_4e40, virtual_node::from_object(Ptr, u32) -> Ptr),
        entry!(0x006f_4da0, virtual_node::from_location(Ptr, u32, u32) -> Ptr),
        entry!(0x006f_4880, teleport_door::node_array_base_new(Ptr) -> Ptr),
        entry!(0x006f_4850, teleport_door::scrap_node_array_delete(Ptr, u32) -> Ptr),
        entry!(0x006f_47f0, teleport_door::search_node_new(Ptr) -> Ptr),
        entry!(0x006f_46f0, teleport_door::open_list_pop(Ptr) -> u32),
        entry!(0x006f_4690, teleport_door::scrap_node_array_dtor(Ptr)),
        entry!(0x006f_4660, teleport_door::simple_array_node_delete(Ptr, u32) -> Ptr),
        entry!(0x006f_4640, teleport_door::simple_array_node_dtor(Ptr)),
        entry!(0x006f_45c0, teleport_door::scrap_node_array_new(Ptr) -> Ptr),
        entry!(0x006f_4480, teleport_door::node_array_set_size(Ptr, u32, bool)),
        entry!(0x006f_4430, teleport_door::open_list_remove(Ptr, u32)),
        entry!(0x006f_4390, teleport_door::open_list_insert(Ptr, u32)),
        entry!(0x006f_4340, teleport_door::pool_node_new(Ptr) -> u32),
        entry!(0x006f_4320, teleport_door::node_pool_new(Ptr) -> Ptr),
        entry!(0x006f_4230, teleport_door::write_node_path(Ptr, u32, Ptr, Ptr) -> bool),
        entry!(0x006f_3fb0, teleport_door::search_loop(Ptr) -> u32),
        entry!(0x006f_3f80, teleport_door::a_star_base_delete(Ptr, u32) -> Ptr),
        entry!(0x006f_3e30, teleport_door::find_or_make_node(Ptr, u32, f32, Ptr) -> u32),
        entry!(0x006f_3d90, teleport_door::search_run(Ptr, Ptr, Ptr, bool) -> bool),
        entry!(0x006f_3d00, teleport_door::add_start_node(Ptr, u32, Ptr, f32) -> u32),
        entry!(0x006f_3c80, teleport_door::a_star_base_dtor(Ptr)),
        entry!(0x006f_3bd0, teleport_door::a_star_base_new(Ptr) -> Ptr),
        entry!(0x006f_3b00, teleport_door::is_goal_node(Ptr, u32) -> bool),
        entry!(0x006f_36d0, teleport_door::get_node_connections(Ptr, u32, Ptr) -> bool),
        entry!(
            0x006f_34e0,
            teleport_door::build_node_path(Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32) -> bool
        ),
        entry!(0x006f_3460, teleport_door::teleport_door_search_dtor(Ptr)),
        entry!(0x006f_3430, teleport_door::teleport_door_search_delete(Ptr, u32) -> Ptr),
        // ---- batch 21: the teleport-door search and the virtual pathing node ----
        entry!(0x006f_33b0, teleport_door::teleport_door_search_new(Ptr) -> Ptr),
        entry!(
            0x006e_6280,
            raycast::scalar_delete(Ptr<PathingSearchRayCast>, u32) -> Ptr<PathingSearchRayCast>
        ),
                entry!(0x006e_62b0, raycast::destruct(Ptr<PathingSearchRayCast>)),
                entry!(
            0x006e_6320,
            raycast::build_path(Ptr<PathingSearchRayCast>, Ptr<RayCastPathRequest>, Ptr<RayCastPath>) -> u32
        ),
                entry!(0x006e_6ae0, raycast::build_cache(Ptr<PathingSearchRayCast>)),
                entry!(0x006e_6bd0, raycast::free_cache(Ptr<PathingSearchRayCast>)),
                entry!(0x006e_6c00, raycast::init_ray_casts(Ptr<PathingSearchRayCast>) -> bool),
                entry!(0x006e_6db0, raycast::release_ray_casts(Ptr<PathingSearchRayCast>)),
                entry!(
            0x006e_6e40,
            raycast::stepped_cast(Ptr<PathingSearchRayCast>, Ptr, Ptr) -> bool
        ),
                entry!(
            0x006e_7190,
            raycast::single_cast(Ptr<PathingSearchRayCast>, Ptr, Ptr) -> bool
        ),
                entry!(
            0x006e_7230,
            raycast::edge_bounds(Ptr<PathingSearchRayCast>, Ptr<SimpleArray>)
        ),

        entry!(0x006e_7500, raycast::remove_edge(Ptr<SimpleArray>, u32, bool)),

        // The navmesh maths: the XY-plane segment and line intersections and the segment-circle test.







        // The unnamed load/save helpers of run_006b4850.







        // The hkpEntityActivationListener interface of run_006c00d0.






        // The circle geometry of the path smoother (run_006bab00).






        // ---- batch 21: pathingsolution ----
        entry!(0x006e_76f0, solution::scalar_deleting_destructor(Ptr<solution::PathingSolution>, u32) -> Ptr<solution::PathingSolution>),
        entry!(0x006e_7720, solution::destructor(Ptr<solution::PathingSolution>)),
        entry!(0x006e_77b0, solution::clear(Ptr<solution::PathingSolution>)),
        entry!(0x006e_7800, solution::virtual_path_length(Ptr<solution::PathingSolution>) -> f32),
        entry!(0x006e_78d0, solution::current_path_length(Ptr<solution::PathingSolution>) -> f32),
        entry!(0x006e_7970, solution::current_node(Ptr<solution::PathingSolution>, u32) -> Ptr<solution::PathingNode>),
        entry!(0x006e_7990, solution::distance_to_next(Ptr<solution::PathingSolution>, i32) -> f32),
        entry!(0x006e_7a10, solution::point_at(Ptr<solution::PathingSolution>, f32, Ptr)),
        entry!(0x006e_7b60, solution::curve_new(Ptr<solution::CurveSegment>) -> Ptr<solution::CurveSegment>),
        entry!(0x006e_7bd0, solution::zero_block(Ptr) -> Ptr),
        entry!(0x006e_7c20, solution::set_parameter(Ptr<solution::CurveSegment>, f32)),
        entry!(0x006e_7c40, solution::set_weights(Ptr<solution::CurveSegment>, f32)),
        entry!(0x006e_7cc0, solution::curve_point(Ptr<solution::CurveSegment>, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x006e_7d10, solution::copy_block(Ptr, Ptr) -> Ptr),
        entry!(0x006e_7d60, solution::blend(Ptr<solution::CurveSegment>, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x006e_7e10, solution::node_block(Ptr<solution::PathingNode>, Ptr) -> Ptr),
        entry!(0x006e_7e70, solution::walk(Ptr<solution::PathingSolution>, f32, f32, bool, Ptr, Ptr) -> bool),
        entry!(0x006e_8450, solution::load_blocks(Ptr<solution::CurveSegment>, Ptr, Ptr)),
        entry!(0x006e_8480, solution::first_current_node(Ptr<solution::PathingSolution>) -> Ptr<solution::PathingNode>),
        entry!(0x006e_84b0, solution::length_up_to(Ptr<solution::PathingSolution>, f32) -> f32),
        entry!(0x006e_8680, solution::segment_at_fraction(Ptr<solution::PathingSolution>, f32, f32, Ptr) -> f32),
        entry!(0x006e_8790, solution::point_along(Ptr<solution::PathingSolution>, Ptr, f32, f32) -> Ptr),
        entry!(0x006e_8ab0, solution::copy_to(Ptr<solution::PathingSolution>, Ptr<solution::PathingSolution>)),
        entry!(0x006e_8b10, solution::save_game(Ptr<solution::PathingSolution>, Ptr)),
        entry!(0x006e_8d50, solution::load_game(Ptr<solution::PathingSolution>, Ptr)),
        entry!(0x006e_8f40, solution::virtual_element(Ptr<SimpleArray>, u32) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006e_8f60, solution::virtual_element_at(Ptr<SimpleArray>, u32) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006e_8f80, solution::current_element(Ptr<SimpleArray>, u32) -> Ptr<solution::PathingNode>),
        entry!(0x006e_8fa0, solution::current_element_at(Ptr<SimpleArray>, u32) -> Ptr<solution::PathingNode>),
        entry!(0x006e_8fc0, solution::current_first(Ptr<SimpleArray>) -> Ptr<solution::PathingNode>),
        entry!(0x006e_8fe0, solution::current_last(Ptr<SimpleArray>) -> Ptr<solution::PathingNode>),
        entry!(0x006e_9000, solution::curve_sum(Ptr<solution::CurveSegment>, Ptr, Ptr, Ptr, Ptr) -> f32),
        entry!(0x006e_9050, solution::virtual_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006e_9080, solution::virtual_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006e_90a0, solution::virtual_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006e_91e0, solution::virtual_allocate(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006e_9210, solution::virtual_reallocate(Ptr<SimpleArray>, u32, u32) -> u32),
        entry!(0x006e_9230, solution::current_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006e_9260, solution::current_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006e_9280, solution::current_set_size(Ptr<SimpleArray>, u32, bool)),
        entry!(0x006e_93c0, solution::current_allocate(Ptr<SimpleArray>, u32) -> u32),
        entry!(0x006e_93f0, solution::current_reallocate(Ptr<SimpleArray>, u32, u32) -> u32),
        entry!(0x006e_9410, solution::copy_virtual_array(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x006e_9470, solution::copy_current_array(Ptr<SimpleArray>, Ptr<SimpleArray>)),
        entry!(0x006e_94d0, solution::virtual_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006e_9500, solution::current_array_scalar_delete(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006e_9530, solution::virtual_node_assign(Ptr<layout::VirtualPathingNode>, Ptr<layout::VirtualPathingNode>) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006e_9570, solution::current_node_assign(Ptr<solution::PathingNode>, Ptr<solution::PathingNode>) -> Ptr<solution::PathingNode>),
        entry!(0x006e_9670, solution::virtual_array_init(Ptr<SimpleArray>, u32, u32)),
        entry!(0x006e_97a0, solution::current_array_init(Ptr<SimpleArray>, u32, u32)),
        entry!(0x006e_9830, solution::find_on_curve(Ptr<solution::CurveSegment>, f32, f32, bool, Ptr, Ptr, f32) -> bool),
        entry!(0x006e_9af0, solution::curve_length(Ptr<solution::CurveSegment>, f32, f32, u32) -> f32),

        entry!(0x006e_a350, ray_build::build_pending(Ptr) -> i32),
        entry!(0x006e_bfb0, search::assign_token(Ptr, Ptr) -> Ptr),
        entry!(0x006f_4790, search::scaled_cost(Ptr, Ptr<SortNode>) -> u32),
        entry!(0x006e_a490, search::all_paths_ready(Ptr) -> bool),
        entry!(0x006e_c260, message_queue::try_push(Ptr<message_queue::Queue>, u32) -> bool),
        entry!(0x006e_c2e0, message_queue::try_pop(Ptr<message_queue::Queue>, Ptr) -> bool),
        entry!(0x006e_c4b0, static_queue::try_push(Ptr<static_queue::StaticQueue>, u32) -> bool),
        entry!(0x006e_c5b0, static_queue::try_pop(Ptr<static_queue::StaticQueue>, Ptr) -> bool),
        entry!(0x006f_30e0, search::smoother_path_edge_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3110, search::smoother_unique_vertex_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3140, search::smoother_bounds_edge_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006f_3170, search::smoother_array_should_shrink(Ptr<SimpleArray>) -> bool),
        entry!(0x006e_95d0, search::construct_virtual_nodes(Ptr, u32, u32)),
        entry!(0x006e_9700, search::construct_current_nodes(Ptr, u32, u32)),
        entry!(0x006e_78b0, search::solution_node(Ptr, u32) -> u32),
        entry!(0x006e_9ab0, search::segment_point(Ptr, Ptr, f32) -> Ptr),
        entry!(0x006e_cba0, search::tagged_new(Ptr, u8, u32) -> Ptr),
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
        entry!(0x006f_4cd0, location::virtual_node_new(Ptr<layout::VirtualPathingNode>) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006f_4d00, location::virtual_node_from_location(Ptr<layout::VirtualPathingNode>, Ptr<PathingLocation>) -> Ptr<layout::VirtualPathingNode>),
        entry!(0x006e_9c00, task_messages::message_new(Ptr, u32, u32) -> Ptr),
        entry!(0x006e_9c30, task_messages::message_copy(Ptr, Ptr) -> Ptr),
        entry!(0x006e_9c60, task_messages::debug_data_copy(Ptr, Ptr) -> Ptr),
        entry!(0x006e_a330, task_messages::task_data_set_cancelled(Ptr)),
        entry!(0x006e_b310, manager_state::pause(Ptr)),
        entry!(0x006e_b390, manager_state::is_paused(Ptr) -> bool),
        entry!(0x006e_b3b0, manager_state::resume(Ptr)),
        entry!(0x006e_b420, manager_state::is_running(Ptr) -> bool),
        entry!(0x006e_b670, manager_state::cancel_unless_complete(Ptr, u8)),
        entry!(0x006e_b790, manager_state::try_read_lock(Ptr) -> bool),
        entry!(0x006e_b7b0, manager_messages::read_unlock(Ptr)),
        entry!(0x006e_b7d0, manager_messages::cancel_flag(Ptr) -> u8),
        entry!(0x006e_b7f0, manager_messages::enqueue_message(Ptr, u32)),
        entry!(0x006e_b820, manager_messages::build_path_message_new(Ptr) -> Ptr),
        entry!(0x006e_b850, manager_messages::stop_task(Ptr)),
        entry!(0x006e_9c90, manager_events::task_data_scalar_delete(Ptr, u32) -> Ptr),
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
        // The navmesh renderer (navmeshrender.rs): its constructors and destructors, drawing
        // switches, triangle helpers, maps and arrays, and the draw-only navmesh builder.
        entry!(0x006a_2920, navmeshrender::init_sdm()),
        entry!(0x006a_29a0, navmeshrender::shutdown()),
        entry!(0x006a_29f0, navmeshrender::render_scalar_deleting_dtor(Ptr<NavMeshRender>, u32) -> Ptr<NavMeshRender>),
        entry!(0x006a_2a20, navmeshrender::nav_mesh_render_new(Ptr<NavMeshRender>) -> Ptr<NavMeshRender>),
        entry!(0x006a_3580, navmeshrender::render_dtor(Ptr<NavMeshRender>)),
        entry!(0x006a_36e0, navmeshrender::set_draw(Ptr<NavMeshRender>, u8)),
        entry!(0x006a_37a0, navmeshrender::add_draw_only_nav_meshes(Ptr<NavMeshRender>, Ptr, bool)),
        entry!(0x006a_5af0, navmeshrender::cover_height(u32) -> f32),
        entry!(0x006a_5b30, navmeshrender::triangle_vertices(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x006a_5b70, navmeshrender::triangle_links(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x006a_5bb0, navmeshrender::remove_draw_only_nav_meshes(Ptr<NavMeshRender>, Ptr)),
        entry!(0x006a_5ca0, navmeshrender::redraw(Ptr<NavMeshRender>)),
        entry!(0x006a_5da0, navmeshrender::triangle_style(Ptr<NavMeshRender>, Ptr) -> u32),
        entry!(0x006a_5ee0, navmeshrender::set_transparent_overlay(Ptr<NavMeshRender>, bool)),
        entry!(0x006a_61b0, navmeshrender::detach_geometry(Ptr<NavMeshRender>)),
        entry!(0x006a_6290, navmeshrender::nav_mesh_map_new(Ptr, u32) -> Ptr),
        entry!(0x006a_62c0, navmeshrender::cell_map_new(Ptr, u32) -> Ptr),
        entry!(0x006a_62f0, navmeshrender::byte_array_at(Ptr, u32) -> u32),
        entry!(0x006a_6310, navmeshrender::nav_mesh_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6340, navmeshrender::cell_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6370, navmeshrender::nav_mesh_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6450, navmeshrender::nav_mesh_map_dtor(Ptr)),
        entry!(0x006a_64e0, navmeshrender::cell_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6550, navmeshrender::cell_map_dtor(Ptr)),
        entry!(0x006a_65e0, navmeshrender::point_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6610, navmeshrender::colour_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6640, navmeshrender::colour_array_dtor(Ptr)),
        entry!(0x006a_6660, navmeshrender::colour_array_set_size(Ptr, u32, bool)),
        entry!(0x006a_67a0, navmeshrender::byte_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_67d0, navmeshrender::byte_array_dtor(Ptr)),
        entry!(0x006a_67f0, navmeshrender::nav_mesh_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6820, navmeshrender::cell_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6850, navmeshrender::colour_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6880, navmeshrender::byte_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_69b0, navmeshrender::colour_array_base_new(Ptr, u32, u32)),
        entry!(0x006a_78f0, navmesh_search::center_radius(Ptr) -> f32),
        entry!(0x006a_7910, navmesh_search::request_center(Ptr, Ptr) -> Ptr),
        entry!(0x006a_7940, navmesh_search::can_swim(Ptr) -> u8),
        entry!(0x006a_7960, navmesh_search::can_fly(Ptr) -> u8),
        entry!(0x006a_7980, navmesh_search::try_curved_path(Ptr) -> u8),
        entry!(0x006a_79a0, navmesh_search::ignore_locks(Ptr) -> u8),
        entry!(0x006a_7d30, navmesh_search::set_max_fitness(Ptr<navmesh_search::NavMeshSearch>, f32)),
        entry!(0x006a_7f60, navmesh_search::static_avoid_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006a_7f90, navmesh_search::static_avoid_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006a_7fe0, navmesh_search::static_avoid_array_deleting_dtor(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006a_8380, navmesh_search::node_heap_new(Ptr) -> Ptr),
        entry!(0x006a_8490, navmesh_search::unlink_node(Ptr<AStarQueue>, Ptr<navmesh_search::AStarNode>)),
        entry!(0x006a_84e0, navmesh_search::queue_clear(Ptr<AStarQueue>)),
        entry!(0x006a_8660, navmesh_search::queue_pop(Ptr<AStarQueue>) -> Ptr<navmesh_search::AStarNode>),
        entry!(0x006a_8700, navmesh_search::node_new(Ptr<navmesh_search::AStarNode>) -> Ptr<navmesh_search::AStarNode>),
        entry!(0x006a_85b0, navmesh_search::node_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006a_85d0, navmesh_search::node_array_deleting_dtor(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006a_8600, navmesh_search::scrap_array_dtor(Ptr<SimpleArray>)),
        entry!(0x006a_89d0, navmesh_search::scrap_array_deleting_dtor(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>),
        entry!(0x006a_7bc0, navmesh_search::search_dtor(Ptr<navmesh_search::NavMeshSearch>)),
        entry!(0x006a_7fb0, navmesh_search::search_deleting_dtor(Ptr<navmesh_search::NavMeshSearch>, u32) -> Ptr<navmesh_search::NavMeshSearch>),
        entry!(0x006a_6b00, navmesh_search::nav_search_dtor(Ptr<navmesh_search::NavMeshSearch>)),
        entry!(0x006a_6ad0, navmesh_search::nav_search_deleting_dtor(Ptr<navmesh_search::NavMeshSearch>, u32) -> Ptr<navmesh_search::NavMeshSearch>),
        entry!(0x006a_8530, navmesh_search::scrap_array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006a_8a00, navmesh_search::array_new(Ptr<SimpleArray>) -> Ptr<SimpleArray>),
        entry!(0x006a_83a0, navmesh_search::node_allocate(Ptr) -> Ptr<navmesh_search::AStarNode>),
        entry!(0x006a_83f0, navmesh_search::queue_add_node(Ptr<AStarQueue>, Ptr<navmesh_search::AStarNode>)),
        entry!(0x006a_7c40, navmesh_search::search_reset(Ptr<navmesh_search::NavMeshSearch>)),
        entry!(0x006a_7c90, navmesh_search::add_start_node(Ptr<navmesh_search::NavMeshSearch>, u32, Ptr, f32) -> Ptr<navmesh_search::AStarNode>),
        entry!(0x006a_7e00, navmesh_search::get_or_create_node(Ptr<navmesh_search::NavMeshSearch>, u32, f32, Ptr) -> u32),
        entry!(0x006a_7d60, navmesh_search::search(Ptr<navmesh_search::NavMeshSearch>, Ptr, Ptr, bool) -> bool),
        entry!(0x006a_8010, navmesh_search::search_loop(Ptr<navmesh_search::NavMeshSearch>) -> Ptr<navmesh_search::AStarNode>),
        entry!(0x006a_8290, navmesh_search::build_path(Ptr<navmesh_search::NavMeshSearch>, Ptr<navmesh_search::AStarNode>, Ptr, Ptr) -> bool),
        entry!(0x006a_8750, navmesh_search::node_array_set_size(Ptr<SimpleArray>, u32, u8)),
        entry!(0x006a_8890, navmesh_search::link_array_set_size(Ptr<SimpleArray>, u32, u8)),
        entry!(0x006a_6ef0, navmesh_search::set_node_data(Ptr<navmesh_search::NavMeshSearch>, Ptr<navmesh_search::AStarNode>, Ptr, u16)),
        entry!(0x006a_6fa0, navmesh_search::get_node_connections(Ptr<navmesh_search::NavMeshSearch>, Ptr<navmesh_search::AStarNode>, Ptr) -> bool),
        entry!(0x006a_6b70, navmesh_search::run_search(Ptr<navmesh_search::NavMeshSearch>, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
    ]
}

pub mod obstacle_space;
pub mod obstacle_task;

pub mod obstacle_cutter;

pub mod vertex_map;

pub mod navmesh_util_doors;

pub mod navmesh_util_edges;

pub mod navmesh_util_grid;

pub mod navmesh_util_maps;

pub mod navmesh_util_query;

pub mod navmesh_util_repair;

pub mod navmesh_info_map;

pub mod navmesh_loadsave;

pub mod pathfind_array_deleters;

pub mod pathfind_array_entries;

pub mod pathfind_cover_arrays;

pub mod pathfind_cover_objects;

pub mod pathfind_los_fields;

pub mod pathfind_misc;

pub mod pathfind_request_fields;

pub mod pathfind_solvers_a;

pub mod pathfind_solvers_b;

pub mod pathfind_solvers_c;
