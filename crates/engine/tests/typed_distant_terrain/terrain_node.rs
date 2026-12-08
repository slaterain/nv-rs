use std::{cell::Cell, rc::Rc};

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::culling::layout::NiPoint3;
use engine_typed::distant_terrain::layout::*;
use engine_typed::distant_terrain::{terrain_node, DISTANT_TERRAIN};
use engine_typed::{
    ai, ai_queries, animation, cell_refs, crt, dispatch, draw, forms, game_update, multibound,
    pathing, scene,
};

use super::world::{
    crt_thread, empty_child_slot, scene_object, shape, storage, take_lod_fixes_seam, DIFFUSE_PATH,
    NORMAL_MAP_PATH,
};

use super::world::World;
use crate::world::slot_index;
use crate::world::{GET_CURRENT_THREAD_ID, MEMORY_MANAGER_ALLOCATE};
use crate::world::{
    SLOT_APPLY_PROPERTIES, SLOT_PROPERTY_KIND, SLOT_UPDATE_DOWNWARD, SLOT_UPDATE_UPWARD,
};
use engine_typed::distant_terrain::calls::BYTE_AT_29;
use engine_typed::distant_terrain::calls::{
    BYTE_AT_20, CELL_ALL_3D_FADING_IN, CLEAR_TREES_QUEUED_TO_HIDE, FILE_EXISTS,
    FILE_FINDER_GET_FILE, LIGHTING_DIFFUSE_TEXTURE, MODEL_LOADER_QUEUE_TEXTURE, PRINT_WARNING,
    SPRINTF_S, TASK_MANAGER_CANCEL_TASK, TES_CREATE_TEXTURE_IMAGE, WORLD_GET_CELL,
};

const ARCHIVE_LOOKUP: u32 = 0x00af_6540;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const TLS_GET_VALUE: u32 = 0x00fd_f044;

const NODE_UPDATE_PROPERTIES_DOWNWARD: u32 = 0x00a5_a140;
const TASK_CANCEL_SLOT: u32 = 0xc;

#[test]
fn reads_the_active_manager() {
    Diff::new(entry!(0x006f_d8e0, terrain_node::active_manager() -> Ptr<BGSTerrainManager>))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let world = World::new(e);
            if case.word(0) == 0 {
                e.set_global(ACTIVE_MANAGER, 0u32);
            }
            assert_eq!(e.get(world.manager, BGSTerrainManager::root), world.root);
            assert_eq!(e.get(world.root, BGSTerrainNode::manager), world.manager);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unloading_an_active_persistent_node_culls_but_keeps_its_chunk() {
    let mut e = Engine::new();
    let world = World::new(&mut e);
    let node = world.children[0];
    let chunk = world.chunks[0];
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    e.mem.set_u32(mesh.addr() + 0x30, 0x24);
    e.call_log = Some(Vec::new());
    e.call(0x006f_d7b0, &args![node, 1u32]);
    assert_eq!(e.get(node, BGSTerrainNode::chunk), chunk);
    assert_eq!(e.mem.u32(mesh.addr() + 0x30), 0x25);
    assert_eq!(e.get(world.root, BGSTerrainNode::children_loaded), 0);
    let calls = e.call_log.take().unwrap();
    assert!(calls.contains(&(0x006f_b6e0, vec![chunk.addr()])));
    assert!(calls.contains(&(0x006f_d8e0, vec![])));
}

const TIMER: u32 = 0x011f_6394;
const F32_BELOW_512_33: f32 = 512.329_47;
const F32_ABOVE_512_33: f32 = 512.329_5;

trait TerrainNodeDiff {
    fn with_node_families(self) -> Diff;

    fn with_node_cases(
        self,
        cases: &'static [u32],
        setup: impl Fn(&mut Engine, u32) -> Vec<u32> + 'static,
    ) -> Diff;
}

impl TerrainNodeDiff for Diff {
    fn with_node_families(self) -> Diff {
        self.family(&DISTANT_TERRAIN)
            .family(&engine_typed::draw_f::DRAW_F)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .family(&pathing::PATHING)
            .family(&ai::AI)
            .family(&ai_queries::AI_QUERIES)
            .family(&dispatch::DISPATCH)
            .family(&forms::FORMS)
            .family(&game_update::GAME_UPDATE)
            .family(&multibound::MULTIBOUND)
            .family(&animation::ANIMATION)
            .family(&cell_refs::CELL_REFS)
            .family(&crt::CRT)
            .family(&draw::DRAW)
    }

    fn with_node_cases(
        self,
        cases: &'static [u32],
        setup: impl Fn(&mut Engine, u32) -> Vec<u32> + 'static,
    ) -> Diff {
        self.with_node_families()
            .inputs(&[Input::Of(cases)])
            .setup(move |e, case| setup(e, case.word(0)))
    }
}

fn math_world(e: &mut Engine) -> World {
    let world = World::new(e);
    e.map(0x0126_fd90, 4);
    e.set_global(0x0126_fd90, 1u32);
    world
}

fn point(e: &mut Engine, x: f32, y: f32) -> Ptr<NiPoint3> {
    let point = Ptr::new(storage(e, 12));
    e.set(point, NiPoint3::x, x);
    e.set(point, NiPoint3::y, y);
    e.set(point, NiPoint3::z, -91.25);
    point
}

fn set_center(e: &mut Engine, node: Ptr<BGSTerrainNode>, x: f32, y: f32) {
    let center = node.at(BGSTerrainNode::center);
    e.set(center, NiPoint3::x, x);
    e.set(center, NiPoint3::y, y);
}

fn grid(e: &mut Engine, x: i32, y: i32) {
    let tes = e.global::<u32>(TES);
    e.mem.set_i32(tes + 0x24, x);
    e.mem.set_i32(tes + 0x28, y);
}

fn set_children(e: &mut Engine, node: Ptr<BGSTerrainNode>, children: [Ptr<BGSTerrainNode>; 4]) {
    for (index, child) in children.into_iter().enumerate() {
        e.mem.set_u32(
            node.addr() + BGSTerrainNode::children.off + 4 * index as u32,
            child.addr(),
        );
        if !child.is_null() {
            e.set(child, BGSTerrainNode::parent, node);
        }
    }
}

fn leaf_node(
    e: &mut Engine,
    manager: Ptr<BGSTerrainManager>,
    level: u32,
    x: i16,
    y: i16,
) -> Ptr<BGSTerrainNode> {
    let node = Ptr::new(storage(e, BGSTerrainNode::SIZE));
    e.set(node, BGSTerrainNode::manager, manager);
    e.set(node, BGSTerrainNode::level, level);
    e.set(node, BGSTerrainNode::base_x, x);
    e.set(node, BGSTerrainNode::base_y, y);
    e.set(node, BGSTerrainNode::has_geometry, 0);
    e.set(node, BGSTerrainNode::children_loaded, 0);
    e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
    e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
    e.set(node, BGSTerrainNode::tree_block, Ptr::NULL);
    e.set(node, BGSTerrainNode::parent, Ptr::NULL);
    e.mem
        .write(node.addr() + BGSTerrainNode::children.off, &[0; 16]);
    e.set(node, BGSTerrainNode::split, 0);
    e.set(node, BGSTerrainNode::persistent, 0);
    e.set(node, BGSTerrainNode::texture_fading, 0);
    e.set(node, BGSTerrainNode::split_distance, 4096.0);
    e.set(node, BGSTerrainNode::start_morph_distance, 128.0);
    e.set(node, BGSTerrainNode::end_morph_distance, 9.0);
    let half = level as f32 * 2048.0;
    set_center(
        e,
        node,
        f32::from(x) * 4096.0 + half,
        f32::from(y) * 4096.0 + half,
    );
    node
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(target, _)| *target == address)
        .map(|(_, args)| args.clone())
        .collect()
}

fn run_seed(
    address: u32,
    case: u32,
    control: u16,
    setup: impl FnOnce(&mut Engine, u32) -> Vec<u32>,
) -> (Engine, Vec<u32>, Ret) {
    let mut e = Engine::new_untyped_for_test();
    let args = setup(&mut e, case);
    e.call_log = Some(Vec::new());
    let previous = engine_core::x87::control_word();
    engine_core::x87::set_control_word(control);
    let result = e.call(address, &args);
    engine_core::x87::set_control_word(previous);
    (e, args, result)
}

fn controls() -> [u16; 2] {
    [0x007f, 0x027f]
}

fn distance_case(_: &mut Engine, case: u32) -> Vec<u32> {
    let (size, x, y): (f32, f32, f32) = match case {
        0 => (10.0, -3.0, 3.0),
        1 => (10.0, -6.0, 6.0),
        2 => (10.0, -2.0, 10.0),
        3 => (10.0, 11.0, -3.0),
        4 => (0.0, 418.125, 296.0625),
        5 => (10.0, f32::from_bits(0x7fc0_4321), -0.5),
        6 => (10.0, -3.0, 7.0),
        _ => (10.0, -20.0, -8.0),
    };
    args![0u32, 2.0f32, 2.0f32, size, x, y].to_vec()
}

fn square_distance_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    math_world(e);
    if case == 8 {
        return args![
            0u32,
            16_777_218.0f32,
            0.0f32,
            1.5f32,
            16_777_220.0f32,
            0.0f32
        ]
        .to_vec();
    }
    let mut args = distance_case(e, case);
    if case == 4 {
        args[1] = 0;
        args[2] = 0;
    }
    args
}

#[test]
fn square_distance_rounds_the_sum_at_the_thread_precision() {
    const CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];
    Diff::new(entry!(
        0x006f_e830,
        terrain_node::distance_from_square(Ptr<BGSTerrainNode>, f32, f32, f32, f32, f32) -> f64
    ))
    .with_node_cases(CASES, square_distance_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for (control, expected) in controls()
        .into_iter()
        .zip([F32_BELOW_512_33, F32_ABOVE_512_33])
    {
        let (e, _, result) = run_seed(0x006f_e830, 4, control, square_distance_seed);
        assert_eq!(result.f32(), expected);
        assert_eq!(calls(&e, 0x0040_19d0).len(), 1);
    }
    for (control, expected) in controls().into_iter().zip([0.0, 0.5]) {
        let (_, _, result) = run_seed(0x006f_e830, 8, control, square_distance_seed);
        assert_eq!(result.f32(), expected);
    }
}

fn test_distance_threshold(e: &mut Engine, case: u32, setting: Option<u32>) -> Vec<u32> {
    let world = math_world(e);
    let node = world.children[0];
    e.set(
        world.manager,
        BGSTerrainManager::min_level,
        if case == 7 { 0 } else { 1 },
    );
    e.set(node, BGSTerrainNode::level, 0);
    set_center(e, node, 0.0, 0.0);
    if case == 6 {
        grid(e, -8, -16);
    } else {
        grid(e, 300, -300);
    }
    let limit = match case {
        3 => f32::from_bits(0x7fc0_9134),
        4 => F32_ABOVE_512_33,
        _ => 64.0,
    };
    e.set(node, BGSTerrainNode::split_distance, limit);
    if let Some(setting) = setting {
        e.set_global(setting + 4, limit);
    }
    let (x, y) = match case {
        0 => (f32::from_bits(64.0f32.to_bits() - 1), 0.0),
        1 => (64.0, 0.0),
        2 => (f32::from_bits(64.0f32.to_bits() + 1), 0.0),
        4 => (418.125, 296.0625),
        5..=7 => (f32::from_bits(0x7fc0_2345), 0.0),
        _ => (63.0, 0.0),
    };
    let position = point(e, x, y);
    args![node, position].to_vec()
}

fn split_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    test_distance_threshold(e, case, None)
}

fn objects_distance_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    test_distance_threshold(e, case, Some(BLOCK_LOAD_DISTANCE))
}

fn low_objects_distance_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    test_distance_threshold(e, case, Some(BLOCK_LOAD_DISTANCE_LOW))
}

fn trees_distance_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    test_distance_threshold(e, case, Some(TREE_LOAD_DISTANCE))
}

#[test]
fn splits_on_a_strict_distance_or_the_loaded_grid() {
    Diff::new(entry!(
        0x006f_e550,
        terrain_node::should_split(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7], split_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for control in controls() {
        let expected = [
            true,
            false,
            false,
            false,
            control == 0x007f,
            false,
            true,
            false,
        ];
        for (case, expected) in expected.into_iter().enumerate() {
            let (e, _, got) = run_seed(0x006f_e550, case as u32, control, split_seed);
            assert_eq!(got.bool(), expected, "case {case}, control {control:04x}");
            assert_eq!(calls(&e, 0x006f_e830).len(), usize::from(case < 6));
        }
    }
}

#[test]
fn object_and_tree_limits_use_strict_ordered_comparisons() {
    Diff::new(entry!(
        0x006f_e620,
        terrain_node::within_object_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], objects_distance_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_e6d0,
        terrain_node::within_low_object_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], low_objects_distance_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_e780,
        terrain_node::within_tree_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], trees_distance_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for (address, setup) in [
        (
            0x006f_e620,
            objects_distance_seed as fn(&mut Engine, u32) -> Vec<u32>,
        ),
        (0x006f_e6d0, low_objects_distance_seed),
        (0x006f_e780, trees_distance_seed),
    ] {
        for control in controls() {
            for (case, expected) in [true, false, false, false, control == 0x007f, false]
                .into_iter()
                .enumerate()
            {
                let (e, _, got) = run_seed(address, case as u32, control, setup);
                assert_eq!(got.bool(), expected, "case {case}, control {control:04x}");
                assert_eq!(calls(&e, 0x006f_e830).len(), 1);
            }
        }
    }
}

fn grid_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    let node = world.children[0];
    let (x, y) = match case {
        0 => (-12, -16),
        1 => (-11, -16),
        2 => (2, -16),
        3 => (3, -16),
        4 => (-8, -20),
        5 => (-8, -19),
        6 => (-8, -6),
        _ => (-8, -5),
    };
    grid(e, x, y);
    args![node].to_vec()
}

#[test]
fn loaded_grid_includes_each_touching_edge() {
    Diff::new(entry!(
        0x006f_ede0,
        terrain_node::intersects_loaded_grid(Ptr<BGSTerrainNode>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7], grid_seed)
    .run()
    .assert_same();
    for (case, expected) in [false, true, true, false, false, true, true, false]
        .into_iter()
        .enumerate()
    {
        let (_, _, got) = run_seed(0x006f_ede0, case as u32, 0x007f, grid_seed);
        assert_eq!(got.bool(), expected, "case {case}");
    }
}

fn ready_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    let node = world.root;
    for (i, chunk) in world.chunks.into_iter().enumerate() {
        e.set(
            chunk,
            BGSTerrainChunk::done_loading,
            u8::from(case == 0 || i != 2),
        );
        e.set(
            chunk,
            BGSTerrainChunk::attached,
            u8::from(case == 1 && i == 2),
        );
    }
    let (x, y) = match case {
        3 => (40, 0),
        4 => (41, 0),
        5 => (-41, 0),
        6 => (0, 45),
        7 => (0, -45),
        8 => (0, 44),
        9 => (0, -44),
        10 => (-40, 0),
        _ => (0, 0),
    };
    e.set(node, BGSTerrainNode::base_x, x);
    e.set(node, BGSTerrainNode::base_y, y);
    let node = if case == 11 { world.children[0] } else { node };
    args![node, case & 1].to_vec()
}

#[test]
fn children_ready_checks_all_quarters_and_the_signed_hard_limits() {
    Diff::new(entry!(
        0x006f_e920,
        terrain_node::children_ready(Ptr<BGSTerrainNode>, bool) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], ready_seed)
    .run()
    .assert_same();
    let expected = [
        true, true, false, false, true, true, true, true, false, false, false, false,
    ];
    for (case, expected) in expected.into_iter().enumerate() {
        let (e, _, got) = run_seed(0x006f_e920, case as u32, 0x007f, ready_seed);
        assert_eq!(got.bool(), expected, "case {case}");
        assert_eq!(
            calls(&e, 0x006f_ea10).len(),
            match case {
                0 | 1 => 4,
                11 => 0,
                _ => 3,
            }
        );
    }
}

#[test]
fn node_ready_checks_attached_loaded_and_children() {
    Diff::new(entry!(
        0x006f_ea10,
        terrain_node::node_ready(Ptr<BGSTerrainNode>, bool) -> bool
    ))
    .with_node_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let world = World::new(e);
        let seed = case.word(0);
        let node = if seed == 3 {
            world.root
        } else {
            world.children[0]
        };
        e.set(
            world.chunks[0],
            BGSTerrainChunk::attached,
            u8::from(seed == 0),
        );
        e.set(
            world.chunks[0],
            BGSTerrainChunk::done_loading,
            u8::from(seed != 2 && seed != 5),
        );
        if seed == 4 {
            e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
        }
        if seed == 5 {
            let original = world.chunks[0];
            let replacement = world.chunks[1];
            e.set(replacement, BGSTerrainChunk::done_loading, 1);
            e.register_double(BYTE_AT_29, move |e, words| {
                if words[0] == original.addr() {
                    e.set(node, BGSTerrainNode::chunk, replacement);
                }
                e.mem.u8(words[0] + 0x29).into_ret()
            });
        }
        args![node, seed & 1].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn tree_level_and_loaded_bytes() {
    Diff::new(entry!(0x006f_e510, terrain_node::tree_level() -> u32))
        .with_node_families()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x006f_e520,
        terrain_node::tree_loaded(Ptr<BGSDistantTreeBlock>) -> u8
    ))
    .with_node_families()
    .inputs(&[Input::Of(&[0, 1, 0xe7])])
    .setup(|e, case| {
        let block = World::new(e).trees[0];
        e.set(block, BGSDistantTreeBlock::loaded, case.word(0) as u8);
        args![block].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x006f_e540, terrain_node::tree_static_data_loaded() -> u8))
        .with_node_families()
        .inputs(&[Input::Of(&[0, 1, 0xf2])])
        .setup(|e, case| {
            World::new(e);
            e.set_global(TREE_STATIC_DATA_LOADED, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn selects_a_stored_or_empty_smart_pointer() {
    Diff::new(entry!(
        0x006f_e280,
        terrain_node::block_mesh(Ptr<BGSDistantObjectBlock>, bool) -> u32
    ))
    .with_node_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let block = World::new(e).blocks[0];
        if case.word(0) == 2 {
            e.set(block, BGSDistantObjectBlock::mesh, Ptr::NULL);
        }
        args![block, case.word(0) == 1].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn texture_offsets_cover_all_quarters_and_out_of_range_values() {
    Diff::new(entry!(
        0x006f_f210,
        terrain_node::parent_texture_offset(Ptr<BGSTerrainNode>, Ptr) -> Ptr
    ))
    .with_node_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, u32::MAX])])
    .setup(|e, case| {
        let node = World::new(e).children[1];
        e.set(node, BGSTerrainNode::parent_position, case.word(0));
        let out = storage(e, 8);
        args![node, out].to_vec()
    })
    .run()
    .assert_same();
}

fn constructor_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    e.register(PRINT_WARNING, |_, _| Ret::default());
    e.set(world.manager, BGSTerrainManager::min_level, 4);
    e.set(world.manager, BGSTerrainManager::max_level, 8);
    e.set_global(KEEP_LOW_DETAIL_TERRAIN + 4, u8::from(case != 1));
    e.set_global(SPLIT_DISTANCE_MULT + 4, f32::from_bits(0x3fc0_0001));
    let node = world.root;
    let (parent, level, start, end): (Ptr<BGSTerrainNode>, u32, f32, f32) = match case {
        0 | 1 => (Ptr::NULL, 16, 1.25, 1.0),
        2 => (Ptr::NULL, 4, 1.25, 1.0),
        3 => (world.children[0], 4, 0.75, 1.0),
        4 => (world.children[0], 4, 1.0, 1.0),
        5 => (world.children[0], 4, 1.25, 1.0),
        6 => (world.children[0], 4, f32::from_bits(0x7fc0_2341), 1.0),
        _ => {
            e.set(
                world.children[0],
                BGSTerrainNode::corner_radius,
                f32::from_bits(0x00c2_6506),
            );
            (world.children[0], 4, f32::from_bits(0x3f1a_0071), 0.25)
        }
    };
    e.set_global(MORPH_START_DISTANCE_MULT + 4, start);
    e.set_global(MORPH_END_DISTANCE_MULT + 4, end);
    args![
        node,
        world.manager,
        parent,
        -313i16 as u16,
        72u16,
        level,
        case == 2
    ]
    .to_vec()
}

#[test]
fn constructor_builds_quarters_and_compares_morph_distances() {
    Diff::new(entry!(
        0x006f_d210,
        terrain_node::constructor(
            Ptr<BGSTerrainNode>,
            Ptr<BGSTerrainManager>,
            Ptr<BGSTerrainNode>,
            u16,
            u16,
            u32,
            bool,
        ) -> Ptr<BGSTerrainNode>
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7], constructor_seed)
    .ignore_calls(&[0x0040_19d0, 0x00ec_6054])
    .run()
    .assert_same();
    for control in controls() {
        for case in 0..=7 {
            let (e, args, got) = run_seed(0x006f_d210, case, control, constructor_seed);
            assert_eq!(got.u32(), args[0]);
            let node = Ptr::new(got.u32());
            assert_eq!(calls(&e, 0x006f_d210).len(), if case < 2 { 21 } else { 1 });
            assert_eq!(
                calls(&e, 0x005b_5e40).len(),
                usize::from(case == 3),
                "case {case}, control {control:04x}, start {}, end {}",
                e.get(node, BGSTerrainNode::start_morph_distance),
                e.get(node, BGSTerrainNode::end_morph_distance),
            );
            if case < 2 {
                let children = node.addr() + BGSTerrainNode::children.off;
                for (i, ((x, y), quarter)) in [
                    ((-313, 72), 1),
                    ((-313, 80), 3),
                    ((-305, 72), 2),
                    ((-305, 80), 4),
                ]
                .into_iter()
                .enumerate()
                {
                    let child = Ptr::new(e.mem.u32(children + 4 * i as u32));
                    assert_eq!(e.get(child, BGSTerrainNode::base_x), x);
                    assert_eq!(e.get(child, BGSTerrainNode::base_y), y);
                    assert_eq!(e.get(child, BGSTerrainNode::parent_position), quarter);
                    assert_eq!(
                        e.get(child, BGSTerrainNode::persistent),
                        u8::from(case == 0)
                    );
                }
            } else if case == 7 {
                let expected = if control == 0x007f {
                    0x0074_f11c
                } else {
                    0x0074_f11b
                };
                assert_eq!(
                    e.get(node, BGSTerrainNode::start_morph_distance).to_bits(),
                    expected
                );
            }
        }
    }
}

fn morph_factor_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = math_world(e);
    let node = world.children[0];
    e.set(node, BGSTerrainNode::level, 0);
    set_center(e, node, 0.0, 0.0);
    let (x, y, start, end) = match case {
        0 => (8.0, 0.0, 128.0, 9.0),
        1 => (9.0, 0.0, 128.0, 9.0),
        2 => (10.0, 0.0, 128.0, 9.0),
        3 => (127.0, 0.0, 128.0, 9.0),
        4 => (128.0, 0.0, 128.0, 9.0),
        5 => (129.0, 0.0, 128.0, 9.0),
        6 => (f32::from_bits(0x7fc0_1234), 0.0, 128.0, 9.0),
        7 => (9.0, 0.0, 9.0, 9.0),
        8 => (418.125, 296.0625, 1024.0, 6.25),
        9 => (40.0, 0.0, 128.0, 9.0),
        _ => (40.0, 0.0, f32::MAX, -f32::MAX),
    };
    e.set(node, BGSTerrainNode::start_morph_distance, start);
    e.set(node, BGSTerrainNode::end_morph_distance, end);
    let position = point(e, x, y);
    args![node, position].to_vec()
}

#[test]
fn morph_factor_holds_at_both_ends_and_interpolates_in_between() {
    Diff::new(entry!(
        0x006f_eb20,
        terrain_node::morph_factor(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> f32
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], morph_factor_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for (case, expected) in [(0, 1.0), (1, 1.0), (4, 0.0), (5, 0.0)] {
        let (_, _, got) = run_seed(0x006f_eb20, case, 0x007f, morph_factor_seed);
        assert_eq!(got.f32(), expected);
    }
    for case in [6, 7] {
        let (_, _, got) = run_seed(0x006f_eb20, case, 0x007f, morph_factor_seed);
        assert!(got.f32().is_nan());
    }
    for (control, bits) in controls().into_iter().zip([0x3f3d_4f98, 0x3f3d_4f99]) {
        let (_, _, got) = run_seed(0x006f_eb20, 9, control, morph_factor_seed);
        assert_eq!(got.f32().to_bits(), bits);
        let (_, _, got) = run_seed(0x006f_eb20, 10, control, morph_factor_seed);
        assert_eq!(got.f32(), 0.5);
    }
}

fn contains_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = math_world(e);
    let thread = 0x0301_6000;
    e.map(thread, 0x214);
    e.map(0x011c_1000, 0x1000);
    const FLS_GETTER: u32 = 0x0301_6010;
    e.register(GET_LAST_ERROR, |_, _| Ret::default());
    e.register(SET_LAST_ERROR, |_, _| Ret::default());
    e.register(TLS_GET_VALUE, |_, _| FLS_GETTER.into_ret());
    e.register_double(FLS_GETTER, move |_, _| thread.into_ret());
    let node = world.children[0];
    set_center(e, node, 0.0, 0.0);
    let (x, y) = match case {
        0 => (16_383.0, -16_383.0),
        1 => (16_384.0, -16_384.0),
        2 => (16_385.0, -16_384.0),
        3 => (16_384.0, -16_385.0),
        4 => (16_384.0, f32::from_bits(0x7fc0_1234)),
        _ => (f32::from_bits(0x7fc0_2345), -16_384.0),
    };
    let position = point(e, x, y);
    args![node, position].to_vec()
}

#[test]
fn containment_includes_exact_edges_and_unordered_axes() {
    Diff::new(entry!(
        0x006f_ec00,
        terrain_node::contains_position(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], contains_seed)
    .run()
    .assert_same();
    for (case, expected) in [true, true, false, false, true, true]
        .into_iter()
        .enumerate()
    {
        let (e, _, got) = run_seed(0x006f_ec00, case as u32, 0x007f, contains_seed);
        assert_eq!(got.bool(), expected);
        assert_eq!(calls(&e, 0x0040_8840).len(), if case == 3 { 1 } else { 2 });
    }
}

fn lookup_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    let half = world.children[3];
    let grandchild = [
        leaf_node(e, world.manager, 4, 0, -8),
        leaf_node(e, world.manager, 4, 0, -4),
        leaf_node(e, world.manager, 4, 4, -8),
        leaf_node(e, world.manager, 4, 4, -4),
    ];
    set_children(e, half, grandchild);
    e.set(half, BGSTerrainNode::split, u8::from(case != 1));
    e.set(grandchild[3], BGSTerrainNode::chunk, world.chunks[3]);
    if case == 2 {
        e.set(grandchild[3], BGSTerrainNode::split, 1);
    }
    if case == 3 {
        e.set(half, BGSTerrainNode::tree_block, Ptr::NULL);
    }
    if case == 4 {
        e.set(world.chunks[3], BGSTerrainChunk::done_loading, 0);
    }
    let position = if case == 5 {
        point(e, 500_000.0, -600_000.0)
    } else {
        point(e, 6.0 * 4096.0, -2.0 * 4096.0)
    };
    args![world.root, position].to_vec()
}

#[test]
fn chunk_lookup_walks_three_levels_and_stops_at_the_drawn_chunk() {
    Diff::new(entry!(
        0x006f_ec90,
        terrain_node::find_chunk(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> Ptr<BGSTerrainChunk>
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], lookup_seed)
    .run()
    .assert_same();
    for (case, (count, found)) in [
        (9, true),
        (5, true),
        (9, false),
        (9, true),
        (9, false),
        (1, false),
    ]
    .into_iter()
    .enumerate()
    {
        let (e, _, got) = run_seed(0x006f_ec90, case as u32, 0x007f, lookup_seed);
        assert_eq!(calls(&e, 0x006f_ec90).len(), count);
        assert_eq!(got.u32() != 0, found);
    }
}

#[test]
fn tree_lookup_selects_the_tree_level_and_exits_outside_it() {
    Diff::new(entry!(
        0x006f_ed30,
        terrain_node::find_tree_block(
            Ptr<BGSTerrainNode>,
            Ptr<NiPoint3>,
        ) -> Ptr<BGSDistantTreeBlock>
    ))
    .with_node_cases(&[0, 3, 5], lookup_seed)
    .run()
    .assert_same();
    for (case, count, found) in [(0, 5, true), (3, 5, false), (5, 1, false)] {
        let (e, _, got) = run_seed(0x006f_ed30, case, 0x007f, lookup_seed);
        assert_eq!(calls(&e, 0x006f_ed30).len(), count);
        assert_eq!(got.u32() != 0, found);
    }
}

fn timer(e: &mut Engine, now: u32) {
    e.map(TIMER, 0x18);
    e.mem.set_u32(TIMER + 0x14, now);
}

const TEXTURE_SLOT: u32 = 0x0301_3010;

fn texture_fixture(e: &mut Engine, chunk: Ptr<BGSTerrainChunk>) {
    let property = e.get(chunk, BGSTerrainChunk::lighting_property);
    let vtable = 0x0301_3200;
    let mut slots = [0; 0x40];
    slots[slot_index(SLOT_SET_TEXTURE)] = TEXTURE_SLOT;
    e.put_vtable(vtable, &slots);
    e.mem.set_u32(property.addr(), vtable);
    e.register(TEXTURE_SLOT, |e, a| {
        e.mem.set_u32(a[0] + 0xb0 + a[1] * 4, a[3]);
        Ret::default()
    });
}

fn fade_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    let node = world.children[0];
    let chunk = world.chunks[0];
    timer(e, 1000);
    texture_fixture(e, chunk);
    e.set(node, BGSTerrainNode::texture_fading, 1);
    e.set(
        node,
        BGSTerrainNode::fade_start_time,
        1000u32.wrapping_sub(match case {
            0 => 79,
            1 => 249,
            2 => 250,
            3 => 251,
            4 => 0,
            7 => 2_139_095_167,
            _ => 50,
        }),
    );
    if case == 4 {
        e.set_global(TEXTURE_FADE_TIME + 4, 0u32);
    } else if case == 7 {
        e.set_global(TEXTURE_FADE_TIME + 4, 4_278_190_079u32);
    }
    if case == 5 {
        e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
    }
    if case == 6 {
        e.set(chunk, BGSTerrainChunk::lighting_property, Ptr::NULL);
    }
    args![node].to_vec()
}

#[test]
fn texture_fade_checks_geometry_and_ends_after_its_boundary() {
    Diff::new(entry!(
        0x006f_f3f0,
        terrain_node::advance_texture_morph(Ptr<BGSTerrainNode>)
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7], fade_seed)
    .run()
    .assert_same();
    for (case, set, end) in [
        (0, 1, 0),
        (1, 1, 0),
        (2, 1, 0),
        (3, 0, 1),
        (4, 1, 0),
        (5, 0, 0),
        (6, 0, 0),
    ] {
        let (e, _, _) = run_seed(0x006f_f3f0, case, 0x007f, fade_seed);
        assert_eq!(calls(&e, 0x006f_f210).len(), set);
        assert_eq!(calls(&e, 0x006f_f380).len(), end);
    }
    for (control, bits) in controls().into_iter().zip([0x3f00_0001, 0x3f00_0000]) {
        let (e, _, _) = run_seed(0x006f_f3f0, 7, control, fade_seed);
        let stores = calls(&e, 0x006f_b940);
        assert_eq!(stores.len(), 1);
        assert_eq!(stores[0][3], bits);
    }
}

fn start_morph_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    let node = world.children[0];
    let chunk = world.chunks[0];
    let parent = world.chunks[1];
    timer(e, 3451);
    texture_fixture(e, chunk);
    e.set(world.root, BGSTerrainNode::chunk, parent);
    if case == 0 {
        e.set(parent, BGSTerrainChunk::mesh, Ptr::NULL);
        e.set(chunk, BGSTerrainChunk::lighting_property, Ptr::NULL);
    } else {
        let mesh = e.get(parent, BGSTerrainChunk::mesh);
        let property = e.get(parent, BGSTerrainChunk::lighting_property);
        let list = e.mem.alloc(12);
        e.mem.set_u32(list + 8, property.addr());
        e.mem.set_u32(mesh.addr() + 0x24, list);
        e.mem.set_u32(property.addr() + 0x1c, 9);
        let vtable = 0x0301_3600;
        let property_kind = 0x0301_3700;
        let mut slots = [0; 0x24];
        slots[slot_index(SLOT_PROPERTY_KIND)] = property_kind;
        e.put_vtable(vtable, &slots);
        e.mem.set_u32(property.addr(), vtable);
        e.register(property_kind, |_, _| 3u32.into_ret());
        let replacement = world.chunks[2];
        e.set(replacement, BGSTerrainChunk::mesh, mesh);
        e.register_double(LIGHTING_DIFFUSE_TEXTURE, move |e, words| {
            e.set(world.root, BGSTerrainNode::chunk, replacement);
            let table = e.mem.u32(words[0] + 0xac);
            e.mem.u32(table).into_ret()
        });
        for offset in [0xac, 0xb0] {
            let texture = storage(e, 0x20);
            let table = e.mem.alloc(4);
            e.mem.set_u32(table, texture);
            e.mem.set_u32(property.addr() + offset, table);
        }
    }
    args![node].to_vec()
}

#[test]
fn starts_texture_morph_only_for_a_chunk_with_lighting() {
    Diff::new(entry!(
        0x006f_f2c0,
        terrain_node::start_texture_morph(Ptr<BGSTerrainNode>)
    ))
    .with_node_cases(&[0, 1], start_morph_seed)
    .run()
    .assert_same();
    for case in [0, 1] {
        let (e, args, _) = run_seed(0x006f_f2c0, case, 0x007f, start_morph_seed);
        assert_eq!(calls(&e, 0x006f_abc0).len(), 2);
        let textures = calls(&e, TEXTURE_SLOT);
        assert_eq!(textures.len(), (case * 2) as usize);
        if case == 1 {
            let weights = calls(&e, 0x006f_b940);
            assert_eq!(weights[0][1..], [0.5f32.to_bits(), 0, 0]);
            let diffuse = &textures[0];
            let normal = &textures[1];
            assert_eq!(diffuse[1..3], [0, 1]);
            assert_eq!(normal[1..3], [1, 1]);
            assert!(diffuse[3] != 0 && normal[3] != 0 && diffuse[3] != normal[3]);
        }
        assert_eq!(
            e.get(Ptr::new(args[0]), BGSTerrainNode::fade_start_time),
            if case == 0 { 0 } else { 3451 }
        );
    }
}

fn morph_walk_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = World::new(e);
    timer(e, 119);
    let root = world.root;
    e.set(root, BGSTerrainNode::chunk, world.chunks[0]);
    e.set(root, BGSTerrainNode::persistent, u8::from(case == 1));
    e.set(root, BGSTerrainNode::texture_fading, u8::from(case == 1));
    e.set(root, BGSTerrainNode::split, u8::from(case != 2));
    e.set(root, BGSTerrainNode::parent_position, 3);
    if case == 3 {
        e.set(root, BGSTerrainNode::chunk, Ptr::NULL);
    }
    if case == 4 {
        e.set(world.chunks[0], BGSTerrainChunk::done_loading, 0);
    }
    e.set(world.children[0], BGSTerrainNode::chunk, Ptr::NULL);
    e.set(world.children[1], BGSTerrainNode::split, 1);
    let under = [
        leaf_node(e, world.manager, 4, -8, -16),
        leaf_node(e, world.manager, 4, -8, -12),
        leaf_node(e, world.manager, 4, -4, -16),
        leaf_node(e, world.manager, 4, -4, -12),
    ];
    e.set(under[0], BGSTerrainNode::chunk, world.chunks[0]);
    set_children(e, world.children[0], under);
    let position = point(e, 80_123.0, -51_234.0);
    args![root, position].to_vec()
}

#[test]
fn morph_walk_covers_each_exit_and_visits_three_levels() {
    Diff::new(entry!(
        0x006f_ea70,
        terrain_node::update_morphs(Ptr<BGSTerrainNode>, Ptr<NiPoint3>)
    ))
    .with_node_cases(&[0, 1, 2, 3, 4], morph_walk_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for (case, (visits, morphs, fades)) in [(1, 1, 0), (9, 5, 1), (9, 5, 0), (9, 4, 0), (9, 3, 0)]
        .into_iter()
        .enumerate()
    {
        let (e, _, _) = run_seed(0x006f_ea70, case as u32, 0x007f, morph_walk_seed);
        assert_eq!(calls(&e, 0x006f_ea70).len(), visits, "case {case}");
        assert_eq!(calls(&e, 0x006f_aa90).len(), morphs, "case {case}");
        assert_eq!(calls(&e, 0x006f_f3f0).len(), fades, "case {case}");
    }
}

fn segments(e: &mut Engine, shape: Ptr, primitives: &[u32]) {
    let count = primitives.len() as u32;
    let model = storage(e, 0x44);
    e.mem
        .set_u16(model + 0x40, primitives.iter().sum::<u32>() as u16);
    e.mem.set_u32(shape.addr() + 0xb8, model);
    let data = storage(e, draw::layout::Segment::SIZE * count);
    e.mem.set_u32(shape.addr() + 0xc4, data);
    e.mem.set_u32(shape.addr() + 0xc8, count);
    e.mem.set_u8(shape.addr() + 0xcc, 1);
    e.mem.set_u8(shape.addr() + 0xcd, 0);
    for (index, count) in primitives.iter().copied().enumerate() {
        let segment = data + index as u32 * draw::layout::Segment::SIZE;
        e.mem.set_u32(segment, 39 * index as u32 + 3);
        e.mem.set_u32(segment + 4, count);
        e.mem.set_u8(segment + 8, 1);
    }
}

fn segment_seed(e: &mut Engine, case: &Case) -> Vec<u32> {
    let object = shape(e);
    segments(e, object, &[0, 7, 0, 11]);
    // Pass an interior base so the signed negative index is in bounds.
    let segments = e.mem.u32(object.addr() + 0xc4);
    e.mem
        .set_u32(object.addr() + 0xc4, segments + draw::layout::Segment::SIZE);
    args![object, case.word(0)].to_vec()
}

#[test]
fn segment_test_reads_the_primitive_count_at_the_index() {
    Diff::new(entry!(0x006f_f0a0, terrain_node::segment_is_empty(Ptr, i32) -> bool))
        .with_node_families()
        .inputs(&[Input::Of(&[u32::MAX, 0, 1, 2])])
        .setup(segment_seed)
        .run()
        .assert_same();
}

#[derive(Clone, Copy)]
struct Visibility {
    node: Ptr<BGSTerrainNode>,
    shape: Ptr,
}

fn visibility_fixture(e: &mut Engine, case: u32) -> Visibility {
    let world = World::new(e);
    let node = world.children[0];
    let block = world.blocks[0];
    let shape = e.get(block, BGSDistantObjectBlock::mesh);
    e.set(node, BGSTerrainNode::base_x, -9);
    e.set(node, BGSTerrainNode::base_y, 15);
    e.set(node, BGSTerrainNode::level, 3);
    segments(e, shape, &[4, 7, 9, 0, 13]);
    let cells: [u32; 5] = std::array::from_fn(|i| {
        let cell = storage(e, 0x100);
        e.mem.set_u8(cell + 0x26, if i == 2 { 4 } else { 5 });
        e.mem.set_u8(cell + 0x27, u8::from(i != 1));
        cell
    });
    e.register_double(WORLD_GET_CELL, move |_, a| {
        let offset = (a[1] as i32 + 9) * 3 + (a[2] as i32 - 15);
        cells.get(offset as usize).copied().unwrap_or(0).into_ret()
    });
    e.register(CELL_ALL_3D_FADING_IN, |e, a| {
        e.mem.u8(a[0] + 0x27).into_ret()
    });
    if case == 0 || case == 2 || case == 5 {
        grid(e, -11, 13);
    } else if case == 1 {
        grid(e, -12, 12);
    } else {
        grid(e, -100, 100);
    }
    if case == 2 {
        e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
    }
    if case == 4 {
        e.set(block, BGSDistantObjectBlock::mesh, Ptr::NULL);
    }
    if case != 4 && case != 5 {
        e.set(block, BGSDistantObjectBlock::stinger, Ptr::NULL);
    } else {
        let old = e.get(block, BGSDistantObjectBlock::stinger);
        e.mem.set_u16(old.addr() + 0xa6, 0);
        e.mem.set_u16(old.addr() + 0xa8, 0);
    }
    Visibility { node, shape }
}

fn block_visibility_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let fixture = visibility_fixture(e, case);
    args![fixture.node, 0x0d15_7a11u32].to_vec()
}

fn water_visibility_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let fixture = visibility_fixture(e, case);
    args![
        fixture.node,
        if case == 2 { Ptr::NULL } else { fixture.shape },
        0x1ce0_7a11u32
    ]
    .to_vec()
}

#[test]
fn block_visibility_merges_segments_then_updates_stingers() {
    Diff::new(entry!(
        0x006f_ee90,
        terrain_node::update_block_visibility(Ptr<BGSTerrainNode>, u32)
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5], block_visibility_seed)
    .run()
    .assert_same();
    for (case, disable, enable, all) in [
        (0, vec![0, 4], vec![1, 2, 3], 0),
        (1, vec![0, 4], vec![1, 2, 3], 0),
        (2, vec![], vec![], 0),
        (3, vec![], vec![], 1),
        (4, vec![], vec![], 0),
        (5, vec![0, 4], vec![1, 2, 3], 0),
    ] {
        let (e, _, _) = run_seed(0x006f_ee90, case, 0x007f, block_visibility_seed);
        assert_eq!(
            calls(&e, 0x00a8_7020)
                .iter()
                .map(|words| words[1])
                .collect::<Vec<_>>(),
            disable
        );
        assert_eq!(
            calls(&e, 0x00a8_6ff0)
                .iter()
                .map(|words| words[1])
                .collect::<Vec<_>>(),
            enable
        );
        assert_eq!(calls(&e, 0x00a8_72d0).len(), all);
        assert_eq!(
            calls(&e, 0x006f_bfe0).len(),
            if [0, 1, 5].contains(&case) { 9 } else { 0 }
        );
        if case == 5 {
            let log = e.call_log.as_ref().unwrap();
            let merge = log
                .iter()
                .position(|(addr, _)| *addr == 0x00a8_7040)
                .unwrap();
            let stinger = log
                .iter()
                .position(|(addr, _)| *addr == 0x006f_5970)
                .unwrap();
            assert!(merge < stinger);
        }
        assert_eq!(calls(&e, 0x006f_5a70).len(), usize::from(case == 4));
    }
}

/// [`block_visibility_seed`]'s node inside the loaded range (cases 0 and 1) or outside it (2 and
/// 3), its block's scene node holding a second segmented shape after the mesh and an empty slot
/// (the child array's used length 3, its occupied count 2); in the odd cases
/// the row `NV_LOD_FIXES_INSTALLED` takes the visibility update's seam (`006feeea`).
fn every_shape_visibility_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let fixture = visibility_fixture(e, if case < 2 { 0 } else { 3 });
    let block = e.get(fixture.node, BGSTerrainNode::object_block);
    let second = shape(e);
    segments(e, second, &[4, 7, 9, 0, 13]);
    let spare = shape(e);
    let node = scene_object(e, &[fixture.shape, spare, second]);
    empty_child_slot(e, node, 1);
    e.set(block, BGSDistantObjectBlock::scene_node, node);
    if case % 2 == 1 {
        take_lod_fixes_seam(e, 0x006f_eeea);
    }
    args![fixture.node, 0x0d15_7a11u32].to_vec()
}

/// LOD Fixes and Improvements built in: without its row only the block's mesh has its segments
/// over loaded cells hidden (or all shown outside the loaded range), as in the original; with
/// it the block's other shape gets the same, after the mesh.
#[test]
fn block_visibility_segments_every_shape_only_with_lod_fixes() {
    Diff::new(entry!(
        0x006f_ee90,
        terrain_node::update_block_visibility(Ptr<BGSTerrainNode>, u32)
    ))
    .with_node_cases(&[0, 1, 2, 3], every_shape_visibility_seed)
    .run()
    .assert_same();
    for case in [0, 1, 2, 3] {
        let (e, args, _) = run_seed(0x006f_ee90, case, 0x007f, every_shape_visibility_seed);
        let block = e.get(
            Ptr::<BGSTerrainNode>::new(args[0]),
            BGSTerrainNode::object_block,
        );
        let mesh = e.get(block, BGSDistantObjectBlock::mesh).addr();
        let node = e.get(block, BGSDistantObjectBlock::scene_node).addr();
        let second = e.mem.u32(e.mem.u32(node + 0xa0) + 8);
        let row = case % 2 == 1;
        let shapes = |address: u32| {
            calls(&e, address)
                .iter()
                .map(|words| (words[0], words[1]))
                .collect::<Vec<_>>()
        };
        let each = |indices: &[u32]| {
            let mut out: Vec<_> = indices.iter().map(|&index| (mesh, index)).collect();
            if row {
                out.extend(indices.iter().map(|&index| (second, index)));
            }
            out
        };
        if case < 2 {
            assert_eq!(shapes(0x00a8_7020), each(&[0, 4]), "case {case}");
            assert_eq!(shapes(0x00a8_6ff0), each(&[1, 2, 3]), "case {case}");
            assert!(calls(&e, 0x00a8_72d0).is_empty());
        } else {
            assert!(calls(&e, 0x00a8_7020).is_empty());
            let all: Vec<u32> = calls(&e, 0x00a8_72d0).iter().map(|w| w[0]).collect();
            assert_eq!(all, if row { vec![mesh, second] } else { vec![mesh] });
        }
    }
}

#[test]
fn water_visibility_checks_grid_edges_and_applies_each_segment() {
    Diff::new(entry!(
        0x006f_f0d0,
        terrain_node::update_water_visibility(Ptr<BGSTerrainNode>, Ptr, u32)
    ))
    .with_node_cases(&[0, 1, 2, 3], water_visibility_seed)
    .run()
    .assert_same();
    for (case, disable, enable, all) in [
        (0, vec![0, 1, 4], vec![2, 3], 0),
        (1, vec![0, 1, 4], vec![2, 3], 0),
        (2, vec![], vec![], 0),
        (3, vec![], vec![], 1),
    ] {
        let (e, _, _) = run_seed(0x006f_f0d0, case, 0x007f, water_visibility_seed);
        assert_eq!(
            calls(&e, 0x00a8_7020)
                .iter()
                .map(|words| words[1])
                .collect::<Vec<_>>(),
            disable
        );
        assert_eq!(
            calls(&e, 0x00a8_6ff0)
                .iter()
                .map(|words| words[1])
                .collect::<Vec<_>>(),
            enable
        );
        assert_eq!(calls(&e, 0x00a8_72d0).len(), all);
        assert_eq!(calls(&e, 0x0055_7d30).len(), 0);
    }
}

fn cold_chunk(e: &mut Engine, chunk: Ptr<BGSTerrainChunk>) {
    for field in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::reflected_water,
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
        BGSTerrainChunk::lighting_property,
    ] {
        e.set(chunk, field, Ptr::NULL);
    }
    e.set(chunk, BGSTerrainChunk::load_task, Ptr::NULL);
}

fn cold_block(e: &mut Engine, block: Ptr<BGSDistantObjectBlock>) {
    for field in [
        BGSDistantObjectBlock::mesh,
        BGSDistantObjectBlock::scene_node,
        BGSDistantObjectBlock::old_mesh,
        BGSDistantObjectBlock::stinger,
        BGSDistantObjectBlock::old_stinger,
    ] {
        e.set(block, field, Ptr::NULL);
    }
    e.set(block, BGSDistantObjectBlock::load_task, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::stinger_task, Ptr::NULL);
}

fn cold_trees(e: &mut Engine, block: Ptr<BGSDistantTreeBlock>) {
    // An empty block can still own the array buffers and both hash tables.
    e.set(block.at(BGSDistantTreeBlock::groups), SimpleArray::size, 0);
    e.set(
        block.at(BGSDistantTreeBlock::trees_queued_to_hide),
        SimpleArray::size,
        0,
    );
    e.set(block, BGSDistantTreeBlock::load_task, Ptr::NULL);
}

fn lifecycle_world(e: &mut Engine) -> World {
    let world = math_world(e);
    e.register(GET_CURRENT_THREAD_ID, |_, _| 0x3322u32.into_ret());
    // The global NiPointer deferred-release array after static initialization.
    e.set_global(0x0120_2e18, 1u32);
    let release_slots = e.mem.alloc(32 * 4);
    e.set_global(0x0120_2e24, release_slots);
    e.set_global(0x0120_2e28, 32u16);
    e.set_global(0x0120_2e2e, 16u16);
    let options = storage(e, 12);
    e.mem.set_u8(options + 6, 0);
    e.set_global(0x011d_ea0c, options);
    for tree in world.trees {
        cold_trees(e, tree);
    }
    for block in world.blocks {
        cold_block(e, block);
    }
    for chunk in world.chunks {
        cold_chunk(e, chunk);
    }
    world
}

fn deleting_destructor_seed(member: usize) -> impl Fn(&mut Engine, u32) -> Vec<u32> {
    move |e, flags| {
        let world = lifecycle_world(e);
        let block = [
            world.chunks[0].addr(),
            world.blocks[0].addr(),
            world.trees[0].addr(),
        ][member];
        vec![block, flags]
    }
}

#[test]
fn deleting_destructors_run_the_body_before_the_flagged_free() {
    Diff::new(entry!(
        0x006f_d8f0,
        terrain_node::delete_chunk(Ptr<BGSTerrainChunk>, u32) -> Ptr<BGSTerrainChunk>
    ))
    .with_node_cases(&[0, 1, 2, 3], deleting_destructor_seed(0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_d920,
        terrain_node::delete_object_block(
            Ptr<BGSDistantObjectBlock>,
            u32,
        ) -> Ptr<BGSDistantObjectBlock>
    ))
    .with_node_cases(&[0, 1, 2, 3], deleting_destructor_seed(1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_d950,
        terrain_node::delete_tree_block(Ptr<BGSDistantTreeBlock>, u32) -> Ptr<BGSDistantTreeBlock>
    ))
    .with_node_cases(&[0, 1, 2, 3], deleting_destructor_seed(2))
    .run()
    .assert_same();
    for (member, address) in [0x006f_d8f0, 0x006f_d920, 0x006f_d950]
        .into_iter()
        .enumerate()
    {
        for flags in 0..=3 {
            let (e, args, got) = run_seed(address, flags, 0x007f, deleting_destructor_seed(member));
            assert_eq!(got.u32(), args[0]);
            let log = e.call_log.as_ref().unwrap();
            let body = [0x006f_a420, 0x006f_5370, 0x006f_76b0][member];
            let destroy = log
                .iter()
                .position(|(addr, words)| *addr == body && words == &[args[0]])
                .unwrap();
            let free = log
                .iter()
                .position(|(addr, words)| *addr == 0x0040_1030 && words == &[args[0]]);
            assert_eq!(free.is_some(), flags & 1 != 0);
            assert!(free.map_or(true, |free| destroy < free));
        }
    }
}

fn unload_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = lifecycle_world(e);
    let node = world.children[0];
    if case == 0 {
        let mesh = shape(e);
        e.set(world.chunks[0], BGSTerrainChunk::mesh, mesh);
        e.mem.set_u32(mesh.addr() + 0x30, 0x34);
    }
    if case == 1 {
        e.set_global(ACTIVE_MANAGER, 0u32);
    }
    if case == 2 {
        e.set(node, BGSTerrainNode::persistent, 0);
    }
    if case == 3 {
        e.set(node, BGSTerrainNode::has_geometry, 0);
    }
    if case == 5 {
        e.set(node, BGSTerrainNode::parent, Ptr::NULL);
    }
    let flags = [1u32, 1, 1, 1, 7, 0, 2, 4][case as usize];
    args![node, flags].to_vec()
}

#[test]
fn unload_mask_and_active_persistence_control_three_resources() {
    Diff::new(entry!(
        0x006f_d7b0,
        terrain_node::unload(Ptr<BGSTerrainNode>, u32)
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7], unload_seed)
    .run()
    .assert_same();
    for case in 0..8 {
        let (e, args, _) = run_seed(0x006f_d7b0, case, 0x007f, unload_seed);
        assert_eq!(calls(&e, 0x006f_b6e0).len(), usize::from(case == 0));
        assert_eq!(
            calls(&e, 0x006f_d8f0).len(),
            usize::from([1, 2, 4].contains(&case))
        );
        assert_eq!(
            calls(&e, 0x006f_d920).len(),
            usize::from([4, 6].contains(&case))
        );
        assert_eq!(
            calls(&e, 0x006f_d950).len(),
            usize::from([4, 7].contains(&case))
        );
        let node: Ptr<BGSTerrainNode> = Ptr::new(args[0]);
        let parent = e.get(node, BGSTerrainNode::parent);
        if !parent.is_null() {
            assert_eq!(e.get(parent, BGSTerrainNode::children_loaded), 0);
        }
    }
}

fn lifecycle_tree(e: &mut Engine, case: u32) -> (World, Ptr<BGSTerrainNode>) {
    let world = lifecycle_world(e);
    let extra = leaf_node(e, world.manager, 4, -8, -16);
    let second = leaf_node(e, world.manager, 4, -4, -12);
    set_children(e, world.children[0], [extra, Ptr::NULL, second, Ptr::NULL]);
    e.set(extra, BGSTerrainNode::has_geometry, 1);
    e.set(extra, BGSTerrainNode::persistent, 1);
    e.set(extra, BGSTerrainNode::chunk, world.chunks[0]);
    e.set(world.children[0], BGSTerrainNode::chunk, Ptr::NULL);
    e.set(world.chunks[0], BGSTerrainChunk::node, extra);
    e.set(world.children[1], BGSTerrainNode::persistent, 0);
    e.set(second, BGSTerrainNode::tree_block, world.trees[1]);
    e.set(world.children[1], BGSTerrainNode::tree_block, Ptr::NULL);
    let root = if case == 1 {
        world.children[0]
    } else {
        world.root
    };
    (world, root)
}

fn destruct_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let (_, root) = lifecycle_tree(e, case);
    args![root].to_vec()
}

fn unload_tree_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let (_, root) = lifecycle_tree(e, case);
    args![root, if case == 2 { 1u32 } else { 7u32 }].to_vec()
}

#[test]
fn destructor_deletes_children_through_the_real_node_deleter() {
    Diff::new(entry!(
        0x006f_d750,
        terrain_node::destruct(Ptr<BGSTerrainNode>)
    ))
    .with_node_cases(&[0, 1], destruct_seed)
    .run()
    .assert_same();
    for (case, nodes) in [(0, 7), (1, 3)] {
        let (e, _, _) = run_seed(0x006f_d750, case, 0x007f, destruct_seed);
        assert_eq!(calls(&e, 0x006f_d750).len(), nodes);
        assert_eq!(calls(&e, 0x006f_ca40).len(), nodes - 1);
    }
}

#[test]
fn unloading_subtree_clears_children_and_releases_root_tree_data_last() {
    Diff::new(entry!(
        0x006f_d980,
        terrain_node::unload_subtree(Ptr<BGSTerrainNode>, u32)
    ))
    .with_node_cases(&[0, 1, 2], unload_tree_seed)
    .run()
    .assert_same();
    for (case, visited) in [(0, 7), (1, 3), (2, 7)] {
        let (e, _, _) = run_seed(0x006f_d980, case, 0x007f, unload_tree_seed);
        assert_eq!(calls(&e, 0x006f_d980).len(), visited);
        assert_eq!(calls(&e, 0x006f_83f0).len(), usize::from(case == 0));
        if case == 0 {
            let log = e.call_log.as_ref().unwrap();
            let last_unload = log
                .iter()
                .rposition(|(address, _)| *address == 0x006f_d7b0)
                .unwrap();
            let release = log
                .iter()
                .position(|(address, _)| *address == 0x006f_83f0)
                .unwrap();
            assert!(last_unload < release);
        }
    }
}

#[test]
fn persistent_chunk_deletion_visits_the_full_subtree() {
    Diff::new(entry!(
        0x006f_da10,
        terrain_node::delete_persistent_chunks(Ptr<BGSTerrainNode>)
    ))
    .with_node_cases(&[0, 1], destruct_seed)
    .run()
    .assert_same();
    for (case, visited, deleted) in [(0, 7, 3), (1, 3, 1)] {
        let (e, _, _) = run_seed(0x006f_da10, case, 0x007f, destruct_seed);
        assert_eq!(calls(&e, 0x006f_da10).len(), visited);
        assert_eq!(calls(&e, 0x006f_d8f0).len(), deleted);
    }
}

fn transition_distance(e: &mut Engine, node: Ptr<BGSTerrainNode>, case: u32) -> Ptr<NiPoint3> {
    let half = e.get(node, BGSTerrainNode::level) as f32 * 2048.0;
    set_center(e, node, -half, -half);
    let (x, y) = match case {
        0 => (f32::from_bits(64.0f32.to_bits() - 1), -32.0),
        1 => (64.0, -32.0),
        2 => (f32::from_bits(64.0f32.to_bits() + 1), -32.0),
        3 => (f32::from_bits(0x7fc0_2663), -32.0),
        4 => (418.125, 296.0625),
        5 => (f32::from_bits(32.0f32.to_bits() - 1), -32.0),
        6 => (32.0, -32.0),
        7 => (f32::from_bits(32.0f32.to_bits() + 1), -32.0),
        _ => (16.0, -16.0),
    };
    point(e, x, y)
}

fn loading_services(e: &mut Engine) {
    e.map(0x010a_4348, 28);
    e.mem.write(0x010a_4348, b"spt\0");
    e.mem.write(0x010a_434c, b"Trees\0");
    e.mem.write(0x010a_4354, b"meshes\\\0");
    e.mem.write(0x010a_435c, b"meshes\\\0");
    e.map(0x0109_b220, 4);
    let extensions: [&[u8]; 6] = [b"", b".nif", b".kf", b".dds", b".wav", b".adp"];
    e.map(0x011a_cfbc, 60);
    for (index, extension) in extensions.into_iter().enumerate() {
        e.mem.write(0x011a_cfbc + 10 * index as u32, extension);
    }
    let queue = e.mem.alloc(0x20);
    let queue_vtable = 0x0301_6400;
    let queue_task = 0x0301_6500;
    let mut slots = [0; 0x13];
    slots[slot_index(SLOT_TASK_MANAGER_QUEUE)] = queue_task;
    e.put_vtable(queue_vtable, &slots);
    e.mem.set_u32(queue, queue_vtable);
    e.set_global(TASK_MANAGER, queue);
    e.register(queue_task, |e, a| {
        let count = e.mem.u32(a[0] + 4);
        assert!(count < 6);
        e.mem.set_u32(a[0] + 8 + 4 * count, a[1]);
        e.mem.set_u32(a[0] + 4, count + 1);
        Ret::default()
    });
    let path: &[u8] = b"Data\\Textures\\Terrain.dds";
    crt_thread(e, &[(DIFFUSE_PATH, path), (NORMAL_MAP_PATH, path)]);
    let loader = storage(e, 0x40);
    e.set_global(MODEL_LOADER, loader);
    e.register_double(MODEL_LOADER_QUEUE_TEXTURE, move |_, a| {
        assert_eq!(a[0], loader);
        0u32.into_ret()
    });
    e.map(0x011f_4400, 4);
    e.set_global(0x011f_4400, 19u32);
    e.register(SPRINTF_S, |e, a| {
        let path = b"Data\\Meshes\\Terrain.nif\0";
        e.mem.write(a[0], path);
        (path.len() as u32 - 1).into_ret()
    });
    e.register(FILE_FINDER_GET_FILE, |_, _| 0u32.into_ret());
    e.register(ARCHIVE_LOOKUP, |_, _| 0u32.into_ret());
    e.map(0x011c_16bc, 4);
    e.set_global(0x011c_16bc, 0x27e4_109du32);
    e.register(FILE_EXISTS, |_, _| 0u32.into_ret());
    e.register(TASK_MANAGER_CANCEL_TASK, |e, a| {
        e.vcall(a[1], TASK_CANCEL_SLOT, &args![0u32, 0u32])
    });
    let player = storage(e, 0xe00);
    e.mem.set_u8(player + 0xdf2, 1);
    e.set_global(PLAYER, player);
}

fn update_objects_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = lifecycle_world(e);
    loading_services(e);
    let node = world.children[0];
    let block = world.blocks[0];
    grid(e, -300, -300);
    let pos = transition_distance(e, node, if case == 16 { 11 } else { case });
    e.set_global(
        BLOCK_LOAD_DISTANCE + 4,
        if case == 4 { F32_ABOVE_512_33 } else { 64.0 },
    );
    e.set_global(BLOCK_LOAD_DISTANCE_LOW + 4, 32.0f32);
    e.set(
        block,
        BGSDistantObjectBlock::high_priority,
        u8::from(![5, 12].contains(&case)),
    );
    if case == 8 {
        e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
    }
    if case == 9 {
        e.set(block, BGSDistantObjectBlock::detach_flag, 1);
        e.set(block, BGSDistantObjectBlock::high_priority, 0);
    }
    if [10, 14, 15].contains(&case) {
        let shape = shape(e);
        segments(e, shape, &[3, 5, 0, 7]);
        e.set(block, BGSDistantObjectBlock::mesh, shape);
        e.set(block, BGSDistantObjectBlock::attached, 1);
        e.set(
            block,
            BGSDistantObjectBlock::done_loading,
            u8::from(case != 15),
        );
        e.set(block, BGSDistantObjectBlock::high_priority, 0);
    }
    if case == 16 {
        const SWAP_ON_QUEUE: u32 = 0x0301_6950;
        let replacement = world.blocks[1];
        e.set(block, BGSDistantObjectBlock::detach_flag, 1);
        e.set(replacement, BGSDistantObjectBlock::detach_flag, 0);
        e.mem.set_u32(OBJECT_TASK_VTABLE + 0x20, SWAP_ON_QUEUE);
        e.register_double(SWAP_ON_QUEUE, move |e, words| {
            let result = e.call(0x006f_7070, words);
            e.set(node, BGSTerrainNode::object_block, replacement);
            result
        });
    }
    if case == 12 {
        e.set_global(BLOCK_LOAD_DISTANCE_LOW + 4, 8.0f32);
    }
    let root = if case == 13 {
        e.set(world.root, BGSTerrainNode::level, 32);
        e.set(world.children[1], BGSTerrainNode::level, 16);
        e.set(world.children[2], BGSTerrainNode::level, 4);
        e.set(world.children[3], BGSTerrainNode::level, 4);
        let under = leaf_node(e, world.manager, 4, 3, 11);
        set_children(
            e,
            world.children[1],
            [under, Ptr::NULL, Ptr::NULL, Ptr::NULL],
        );
        e.set(block, BGSDistantObjectBlock::high_priority, 0);
        world.root
    } else {
        node
    };
    args![root, pos, case == 10].to_vec()
}

#[test]
fn update_objects_uses_both_distances_and_preserves_transition_order() {
    let mesh_checks = Rc::new(Cell::new([0; 3]));
    let seen = Rc::clone(&mesh_checks);
    Diff::new(entry!(
        0x006f_dfc0,
        terrain_node::update_object_blocks(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_cases(
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        move |e, case| {
            let args = update_objects_seed(e, case);
            if let Some(index) = [10, 14, 15].iter().position(|&n| n == case) {
                let seen = Rc::clone(&seen);
                e.register_double(BYTE_AT_20, move |e, words| {
                    let block = Ptr::new(words[0]);
                    assert!(!e.get(block, BGSDistantObjectBlock::mesh).is_null());
                    let loading = e.get(block, BGSDistantObjectBlock::done_loading);
                    assert_eq!(loading, u8::from(case != 15));
                    let mut checks = seen.get();
                    checks[index] += 1;
                    seen.set(checks);
                    loading.into_ret()
                });
            }
            args
        },
    )
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    assert!(mesh_checks.get().into_iter().all(|count| count > 0));
    for control in controls() {
        for case in 0..=16 {
            let (e, args, _) = run_seed(0x006f_dfc0, case, control, update_objects_seed);
            assert_eq!(calls(&e, 0x006f_dfc0).len(), if case == 13 { 6 } else { 1 });
            assert_eq!(
                calls(&e, 0x006f_d920).len(),
                usize::from([1, 2, 3].contains(&case) || case == 4 && control == 0x027f)
            );
            assert_eq!(calls(&e, 0x006f_5160).len(), usize::from(case == 8));
            assert_eq!(calls(&e, 0x006f_5af0).len(), usize::from(case == 9));
            assert_eq!(
                calls(&e, 0x006f_6370).len(),
                usize::from(case == 11 || case == 16)
            );
            assert_eq!(calls(&e, 0x006f_6540).len(), usize::from(case == 12));
            if [5, 6, 7].contains(&case) {
                let ret = e.get(Ptr::new(args[0]), BGSTerrainNode::object_block);
                assert_eq!(
                    e.get(ret, BGSDistantObjectBlock::high_priority),
                    u8::from(case != 5)
                );
            }
            if [10, 14, 15].contains(&case) {
                assert_eq!(calls(&e, 0x006f_5ca0).len(), usize::from(case != 15));
                assert_eq!(calls(&e, 0x006f_ee90).len(), usize::from(case == 10));
            }
            if case == 10 {
                let log = e.call_log.as_ref().unwrap();
                let attach = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_5ca0)
                    .unwrap();
                let visibility = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_ee90)
                    .unwrap();
                assert!(attach < visibility);
            }
        }
    }
}

fn update_trees_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = lifecycle_world(e);
    loading_services(e);
    let node = world.children[0];
    let position = transition_distance(e, node, case);
    e.set_global(
        TREE_LOAD_DISTANCE + 4,
        if case == 4 { F32_ABOVE_512_33 } else { 64.0 },
    );
    if case == 5 || case == 9 {
        e.set(node, BGSTerrainNode::tree_block, Ptr::NULL);
    }
    if case == 9 {
        e.register(MEMORY_MANAGER_ALLOCATE, |e, words| {
            let size = words[1];
            if size == BGSDistantTreeBlock::SIZE {
                return 0u32.into_ret();
            }
            storage(e, size).into_ret()
        });
    }
    if case == 6 {
        e.set(world.trees[0], BGSDistantTreeBlock::loaded, 0);
    }
    if case == 7 {
        e.set_global(TREE_STATIC_DATA_LOADED, 0u8);
        e.map(0x0106_ddf0, 4);
        e.mem.write(0x0106_ddf0, b"DLC4");
        e.register(TES_CREATE_TEXTURE_IMAGE, |e, a| {
            e.mem.set_u32(a[2], 0);
            Ret::default()
        });
        e.register(PRINT_WARNING, |_, _| Ret::default());
    }
    let root = if case == 8 {
        e.set(world.root, BGSTerrainNode::level, 32);
        e.set(world.children[1], BGSTerrainNode::level, 16);
        e.set(world.children[2], BGSTerrainNode::level, 4);
        e.set(world.children[3], BGSTerrainNode::level, 4);
        let under = leaf_node(e, world.manager, 4, 3, 11);
        set_children(
            e,
            world.children[1],
            [under, Ptr::NULL, Ptr::NULL, Ptr::NULL],
        );
        world.root
    } else {
        node
    };
    args![root, position].to_vec()
}

#[test]
fn update_trees_compares_distance_and_refreshes_in_order() {
    Diff::new(entry!(
        0x006f_e330,
        terrain_node::update_trees(Ptr<BGSTerrainNode>, Ptr<NiPoint3>)
    ))
    .with_node_cases(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], update_trees_seed)
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for control in controls() {
        for case in 0..=9 {
            let (e, _, _) = run_seed(0x006f_e330, case, control, update_trees_seed);
            assert_eq!(calls(&e, 0x006f_e330).len(), if case == 8 { 6 } else { 1 });
            assert_eq!(
                calls(&e, 0x006f_d950).len(),
                usize::from([1, 2, 3].contains(&case) || case == 4 && control == 0x027f)
            );
            assert_eq!(calls(&e, 0x006f_7540).len(), usize::from(case == 5));
            assert_eq!(calls(&e, 0x006f_77a0).len(), usize::from(case == 7));
            let refresh = [0, 7, 8].contains(&case) || case == 4 && control == 0x007f;
            assert_eq!(calls(&e, 0x006f_8c40).len(), usize::from(refresh));
            if case == 9 {
                assert_eq!(
                    calls(&e, 0x0040_1000),
                    vec![vec![BGSDistantTreeBlock::SIZE]]
                );
            }
            if refresh {
                let log = e.call_log.as_ref().unwrap();
                let attach = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_8c40)
                    .unwrap();
                let shader = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_91a0)
                    .unwrap();
                assert!(attach < shader);
            }
        }
    }
}

#[test]
fn update_trees_uses_the_block_installed_during_attach() {
    let attaches = Rc::new(Cell::new(0));
    let count = Rc::clone(&attaches);
    Diff::new(entry!(
        0x006f_e330,
        terrain_node::update_trees(Ptr<BGSTerrainNode>, Ptr<NiPoint3>)
    ))
    .with_node_families()
    .ignore_calls(&[0x00ec_6054])
    .setup(move |e, _| {
        let args = update_trees_seed(e, 0);
        let node = Ptr::new(args[0]);
        let old = e.get(node, BGSTerrainNode::tree_block);
        e.set(old, BGSDistantTreeBlock::loaded, 1);
        e.set(old, BGSDistantTreeBlock::attached, 1);
        let replacement = Ptr::new(storage(e, BGSDistantTreeBlock::SIZE));
        cold_trees(e, replacement);
        let count = Rc::clone(&count);
        e.register_double(CLEAR_TREES_QUEUED_TO_HIDE, move |e, words| {
            assert_eq!(words, &[old.addr()]);
            e.set(node, BGSTerrainNode::tree_block, replacement);
            count.set(count.get() + 1);
            Ret::default()
        });
        args
    })
    .run()
    .assert_same();
    assert!(attaches.get() >= 2);
}

const ATTACH_SCENE_CHILD: u32 = 0x0301_6900;

fn attach_scene_child(e: &mut Engine, a: &[u32]) -> Ret {
    let children = e.mem.u32(a[0] + 0xa0);
    e.mem.set_u32(children, a[1]);
    e.mem.set_u16(a[0] + 0xa6, 1);
    e.mem.set_u16(a[0] + 0xa8, 1);
    e.mem.set_u32(a[1] + 0x18, a[0]);
    Ret::default()
}

fn attachable_chunk(e: &mut Engine, world: &World) {
    let chunk = world.chunks[0];
    let mesh = shape(e);
    let property = Ptr::new(storage(e, 0x100));
    let root = e.get(world.manager, BGSTerrainManager::lod_root);
    let children = e.mem.alloc(4);
    e.mem.set_u32(root.addr() + 0xa0, children);
    e.mem.set_u16(root.addr() + 0xa4, 1);
    e.set(chunk, BGSTerrainChunk::mesh, mesh);
    e.set(chunk, BGSTerrainChunk::lighting_property, property);
    e.set(chunk, BGSTerrainChunk::attached, 0);
    e.set(world.root, BGSTerrainNode::persistent, 0);
    e.set_global(0x011d_86a8, root.addr());
    e.map(0x011f_4000, 0x2000);

    let scene_vtable = 0x0301_6800;
    let update = 0x0301_6904;
    let mut slots = [0; 0x40];
    slots[slot_index(SLOT_ATTACH_CHILD)] = ATTACH_SCENE_CHILD;
    slots[slot_index(SLOT_UPDATE_DOWNWARD)] = update;
    slots[slot_index(SLOT_UPDATE_WORLD_BOUND)] = update;
    slots[slot_index(SLOT_UPDATE_UPWARD)] = update;
    slots[slot_index(SLOT_APPLY_PROPERTIES)] = NODE_UPDATE_PROPERTIES_DOWNWARD;
    e.put_vtable(scene_vtable, &slots);
    for object in [root, mesh] {
        e.mem.set_u32(object.addr(), scene_vtable);
        e.mem.set_u32(object.addr() + 0x24, 0);
        e.mem.set_u32(object.addr() + 0x2c, 0);
    }
    e.register(ATTACH_SCENE_CHILD, attach_scene_child);
    e.register(update, |_, _| Ret::default());
}

fn terrain_seed(e: &mut Engine, case: u32) -> Vec<u32> {
    let world = lifecycle_world(e);
    loading_services(e);
    e.set(world.manager, BGSTerrainManager::max_level, 8);
    e.set(world.manager, BGSTerrainManager::min_level, 4);
    grid(e, 100, -100);
    let root = world.root;
    e.set(root, BGSTerrainNode::level, 8);
    e.set(root, BGSTerrainNode::has_geometry, 1);
    e.set(root, BGSTerrainNode::persistent, 1);
    e.set(root, BGSTerrainNode::children_loaded, 0);
    e.set(root, BGSTerrainNode::chunk, world.chunks[0]);
    e.set(world.chunks[0], BGSTerrainChunk::node, root);
    e.set(world.chunks[0], BGSTerrainChunk::done_loading, 1);
    e.set(world.chunks[0], BGSTerrainChunk::attached, 1);
    for node in world.children {
        e.set(node, BGSTerrainNode::level, 4);
        e.set(node, BGSTerrainNode::has_geometry, 0);
        e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
    }
    e.set(
        root,
        BGSTerrainNode::split_distance,
        if case == 4 { F32_ABOVE_512_33 } else { 64.0 },
    );
    let position = transition_distance(e, root, case);
    if case == 5 || case == 9 {
        e.set(root, BGSTerrainNode::chunk, Ptr::NULL);
        if case == 5 {
            e.set(root, BGSTerrainNode::split_distance, 8.0);
        }
    }
    if (10..=13).contains(&case) {
        e.set(world.manager, BGSTerrainManager::min_level, 8);
        let location = storage(e, 0x100);
        e.mem.set_u16(
            location + 0x4e,
            match case {
                11 => 0,
                12 => 3,
                _ => 2,
            },
        );
        let tes = e.global::<u32>(TES);
        e.mem.set_u32(tes + 0x88, location);
        if case != 13 {
            grid(e, -8, -16);
        }
        let mesh = shape(e);
        e.set(world.chunks[0], BGSTerrainChunk::mesh, mesh);
        e.mem.set_u32(mesh.addr() + 0x30, 0x24);
    }
    if case == 6 {
        e.set(root, BGSTerrainNode::split_distance, 0.0);
        let water = shape(e);
        segments(e, water, &[3, 5, 0, 7]);
        e.set(world.chunks[0], BGSTerrainChunk::water, water);
        let reflected = shape(e);
        segments(e, reflected, &[2, 0, 11]);
        e.set(world.chunks[0], BGSTerrainChunk::reflected_water, reflected);
    }
    if case == 7 {
        e.set(world.chunks[0], BGSTerrainChunk::attached, 0);
        e.set(world.chunks[0], BGSTerrainChunk::done_loading, 0);
    }
    if case == 8 {
        e.set(root, BGSTerrainNode::level, 16);
        e.set(root, BGSTerrainNode::base_x, -8);
        e.set(root, BGSTerrainNode::base_y, -16);
        e.set(root, BGSTerrainNode::chunk, Ptr::NULL);
        e.set(root, BGSTerrainNode::persistent, 0);
        e.set(root, BGSTerrainNode::has_geometry, 0);
        let [split, merge, _, _] = world.children;
        e.set(split, BGSTerrainNode::level, 8);
        e.set(split, BGSTerrainNode::split_distance, 100_000.0);
        e.set(split, BGSTerrainNode::chunk, world.chunks[0]);
        e.set(split, BGSTerrainNode::has_geometry, 1);
        e.set(world.chunks[0], BGSTerrainChunk::node, split);
        let under = [
            leaf_node(e, world.manager, 4, -8, -16),
            leaf_node(e, world.manager, 4, -8, -12),
            leaf_node(e, world.manager, 4, -4, -16),
            leaf_node(e, world.manager, 4, -4, -12),
        ];
        set_children(e, split, under);
        for node in under {
            let chunk = Ptr::new(storage(e, BGSTerrainChunk::SIZE));
            cold_chunk(e, chunk);
            e.set(chunk, BGSTerrainChunk::node, node);
            e.set(chunk, BGSTerrainChunk::done_loading, 1);
            e.set(chunk, BGSTerrainChunk::attached, 1);
            e.set(node, BGSTerrainNode::chunk, chunk);
        }
        e.set(merge, BGSTerrainNode::level, 8);
        e.set(merge, BGSTerrainNode::has_geometry, 1);
        e.set(merge, BGSTerrainNode::children_loaded, 1);
        e.set(merge, BGSTerrainNode::chunk, world.chunks[1]);
        e.set(world.chunks[1], BGSTerrainChunk::node, merge);
        e.set(world.chunks[1], BGSTerrainChunk::attached, 1);
        e.set(merge, BGSTerrainNode::split_distance, 0.0);
        let merged = leaf_node(e, world.manager, 4, 0, -16);
        e.set(merged, BGSTerrainNode::has_geometry, 1);
        e.set(merged, BGSTerrainNode::chunk, world.chunks[2]);
        e.set(world.chunks[2], BGSTerrainChunk::node, merged);
        set_children(e, merge, [merged, Ptr::NULL, Ptr::NULL, Ptr::NULL]);
    }
    if case == 14 {
        let level = 0x0100_0001;
        e.set(world.manager, BGSTerrainManager::min_level, level);
        e.set(world.manager, BGSTerrainManager::max_level, level);
        e.set(root, BGSTerrainNode::level, level);
        e.set_global(DETAIL_TEXTURE_SCALE + 4, 1.5f32);
        attachable_chunk(e, &world);
    }
    args![root, position, case == 6].to_vec()
}

#[test]
fn update_terrain_uses_the_chunk_installed_during_attach() {
    let attaches = Rc::new(Cell::new(0));
    let count = Rc::clone(&attaches);
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_families()
    .setup(move |e, _| {
        let args = terrain_seed(e, 14);
        let node = Ptr::new(args[0]);
        let old = e.get(node, BGSTerrainNode::chunk);
        let mesh = e.get(old, BGSTerrainChunk::mesh);
        let replacement = Ptr::new(storage(e, BGSTerrainChunk::SIZE));
        cold_chunk(e, replacement);
        e.set(replacement, BGSTerrainChunk::done_loading, 1);
        e.set(replacement, BGSTerrainChunk::attached, 1);
        let property = Ptr::new(storage(e, 0x100));
        e.set(replacement, BGSTerrainChunk::lighting_property, property);
        e.set(replacement, BGSTerrainChunk::node, node);
        let count = Rc::clone(&count);
        e.register_double(ATTACH_SCENE_CHILD, move |e, words| {
            let result = attach_scene_child(e, words);
            if words[1] == mesh.addr() {
                e.set(node, BGSTerrainNode::chunk, replacement);
                count.set(count.get() + 1);
            }
            result
        });
        args
    })
    .run()
    .assert_same();
    assert!(attaches.get() >= 2);
}

#[test]
fn loaded_child_waits_for_its_siblings_before_attaching() {
    let visits = Rc::new(Cell::new([0, 0]));
    let seen = Rc::clone(&visits);
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_families()
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let ready = case.word(0);
        let args = terrain_seed(e, 14);
        let node = Ptr::new(args[0]);
        let manager = e.get(node, BGSTerrainNode::manager);
        let level = e.get(node, BGSTerrainNode::level);
        let min_level = e.get(manager, BGSTerrainManager::min_level);
        let parent = leaf_node(e, manager, level + 1, -8, -16);
        let siblings = std::array::from_fn::<_, 3, _>(|_| {
            let sibling = leaf_node(e, manager, min_level, 0, 0);
            let chunk = Ptr::new(storage(e, BGSTerrainChunk::SIZE));
            cold_chunk(e, chunk);
            e.set(chunk, BGSTerrainChunk::attached, 0);
            e.set(chunk, BGSTerrainChunk::done_loading, ready as u8);
            e.set(sibling, BGSTerrainNode::chunk, chunk);
            sibling
        });
        e.set(node, BGSTerrainNode::parent, parent);
        set_children(e, parent, [node, siblings[0], siblings[1], siblings[2]]);
        let seen = Rc::clone(&seen);
        e.register_double(ATTACH_SCENE_CHILD, move |e, words| {
            let mut visits = seen.get();
            visits[ready as usize] += 1;
            seen.set(visits);
            attach_scene_child(e, words)
        });
        args
    })
    .run()
    .assert_same();
    assert_eq!(visits.get()[0], 0);
    assert!(visits.get()[1] > 0);
}

#[test]
fn above_max_splits_out_of_range() {
    let checked = Rc::new(Cell::new(0));
    let seen = Rc::clone(&checked);
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_families()
    .ignore_calls(&[0x00ec_6054])
    .setup(move |e, _| {
        let world = lifecycle_world(e);
        let node = world.root;
        let max_level = e.get(world.children[0], BGSTerrainNode::level);
        e.set(world.manager, BGSTerrainManager::max_level, max_level);
        e.set(node, BGSTerrainNode::children_loaded, 0);
        e.set(node, BGSTerrainNode::split, 0);
        for chunk in world.chunks {
            e.set(chunk, BGSTerrainChunk::attached, 1);
        }
        grid(e, 100, -100);
        let position = transition_distance(e, node, 1);
        let distance = e.get(position, NiPoint3::x);
        e.set(node, BGSTerrainNode::split_distance, distance);
        let first = world.chunks[0];
        let seen = Rc::clone(&seen);
        e.register_double(BYTE_AT_29, move |e, words| {
            if words[0] == first.addr() && e.get(node, BGSTerrainNode::split) == 1 {
                seen.set(seen.get() + 1);
            }
            e.get(Ptr::new(words[0]), BGSTerrainChunk::attached)
                .into_ret()
        });
        args![node, position, false].to_vec()
    })
    .run()
    .assert_same();
    assert!(checked.get() > 0);
}

fn max_level_split_seed(
    e: &mut Engine,
) -> (Ptr<BGSTerrainNode>, Ptr<NiPoint3>, Ptr<BGSTerrainChunk>) {
    let world = lifecycle_world(e);
    let node = world.children[0];
    let level = e.get(node, BGSTerrainNode::level);
    let min_level = level / 2;
    e.set(world.manager, BGSTerrainManager::max_level, level);
    e.set(world.manager, BGSTerrainManager::min_level, min_level);
    e.set(world.chunks[0], BGSTerrainChunk::attached, 1);
    let x = e.get(node, BGSTerrainNode::base_x);
    let y = e.get(node, BGSTerrainNode::base_y);
    let half = i16::try_from(min_level).unwrap();
    let children = [(x, y), (x, y + half), (x + half, y), (x + half, y + half)]
        .map(|(x, y)| leaf_node(e, world.manager, min_level, x, y));
    set_children(e, node, children);
    let [first, ..] = children.map(|child| {
        e.set(child, BGSTerrainNode::has_geometry, 1);
        let chunk = Ptr::new(storage(e, BGSTerrainChunk::SIZE));
        cold_chunk(e, chunk);
        e.set(chunk, BGSTerrainChunk::node, child);
        e.set(chunk, BGSTerrainChunk::done_loading, 1);
        e.set(chunk, BGSTerrainChunk::attached, 1);
        e.set(child, BGSTerrainNode::chunk, chunk);
        chunk
    });
    grid(e, i32::from(x), i32::from(y));
    let position = node.at(BGSTerrainNode::center);
    (node, position, first)
}

#[test]
fn waits_for_a_loading_child_when_the_max_level_node_splits() {
    let checked = Rc::new(Cell::new(0));
    let seen = Rc::clone(&checked);
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_families()
    .ignore_calls(&[0x00ec_6054])
    .setup(move |e, _| {
        let (node, position, waiting) = max_level_split_seed(e);
        e.set(waiting, BGSTerrainChunk::attached, 0);
        e.set(waiting, BGSTerrainChunk::done_loading, 0);
        let seen = Rc::clone(&seen);
        e.register_double(BYTE_AT_29, move |e, words| {
            if words[0] == waiting.addr() && e.get(node, BGSTerrainNode::split) == 1 {
                seen.set(seen.get() + 1);
            }
            e.get(Ptr::new(words[0]), BGSTerrainChunk::attached)
                .into_ret()
        });
        args![node, position, false].to_vec()
    })
    .run()
    .assert_same();
    assert!(checked.get() > 0);
}

#[test]
fn failed_chunk_allocation_leaves_the_node_without_a_chunk() {
    let checked = Rc::new(Cell::new(0));
    let seen = Rc::clone(&checked);
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_families()
    .ignore_calls(&[0x00ec_6054])
    .setup(move |e, _| {
        let (node, position, _) = max_level_split_seed(e);
        e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
        let seen = Rc::clone(&seen);
        e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, words| {
            if words[1] == BGSTerrainChunk::SIZE {
                seen.set(seen.get() + 1);
                0u32.into_ret()
            } else {
                storage(e, words[1]).into_ret()
            }
        });
        args![node, position, false].to_vec()
    })
    .run()
    .assert_same();
    assert!(checked.get() > 0);
}

#[test]
fn update_terrain_walks_three_levels_and_orders_both_handoffs() {
    Diff::new(entry!(
        0x006f_daa0,
        terrain_node::update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
    ))
    .with_node_cases(
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
        terrain_seed,
    )
    .ignore_calls(&[0x00ec_6054])
    .run()
    .assert_same();
    for control in controls() {
        for case in 0..=14 {
            let (e, args, _) = run_seed(0x006f_daa0, case, control, terrain_seed);
            let split = [0, 7, 8, 9].contains(&case) || case == 4 && control == 0x007f;
            let visits = if case == 8 {
                9
            } else if split {
                5
            } else {
                1
            };
            assert_eq!(
                calls(&e, 0x006f_daa0).len(),
                visits,
                "case {case}, control {control:04x}"
            );
            assert_eq!(
                e.get(Ptr::new(args[0]), BGSTerrainNode::split),
                u8::from(split)
            );
            assert_eq!(
                calls(&e, 0x006f_a210).len(),
                usize::from(case == 5 || case == 9)
            );
            assert_eq!(calls(&e, 0x006f_f0d0).len(), if case == 6 { 2 } else { 0 });
            if (10..=13).contains(&case) {
                let updates = calls(&e, 0x0045_0f90);
                let hides = updates.iter().filter(|words| words[1] == 1).count();
                assert_eq!(hides, usize::from(case == 10));
                assert_eq!(calls(&e, 0x0058_6340).len(), if case == 11 { 1 } else { 2 });
            }
            if case == 14 {
                let updates = calls(&e, 0x0050_7700);
                assert_eq!(updates.len(), 1);
                let scale = if control == 0x007f {
                    6_291_456.0f32
                } else {
                    6_291_456.5f32
                };
                assert_eq!(updates[0][1], scale.to_bits());
                assert_eq!(
                    calls(&e, 0x0054_67c0)
                        .iter()
                        .map(|words| words[1])
                        .collect::<Vec<_>>(),
                    [0, 1]
                );
            }
            if case == 8 {
                let log = e.call_log.as_ref().unwrap();
                let last_fade = log
                    .iter()
                    .rposition(|(addr, _)| *addr == 0x006f_f2c0)
                    .unwrap();
                let hide = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_b6e0)
                    .unwrap();
                let show = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_b760)
                    .unwrap();
                let unload_child = log
                    .iter()
                    .position(|(addr, _)| *addr == 0x006f_d980)
                    .unwrap();
                assert_eq!(calls(&e, 0x006f_f2c0).len(), 4);
                assert_eq!(calls(&e, 0x006f_d980).len(), 1);
                assert!(last_fade < hide && show < unload_child);
            }
        }
    }
}
