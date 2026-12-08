use std::{cell::Cell, rc::Rc};

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::distant_terrain::{
    layout::{
        BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask, BGSTerrainManager, BGSTerrainNode,
        SimpleList, BLOCKS_LOADED, HIGH_PRIORITY_BLOCK_COUNT, LOW_PRIORITY_BLOCK_COUNT,
        MODEL_LOADER, OBJECT_TASK_VTABLE, PLAYER, TASK_MANAGER, TES,
    },
    object_block, DISTANT_TERRAIN,
};
use engine_typed::{
    ai, animation, cell_refs, crt, dispatch, draw, game_update, magic, multibound, scene, setup,
};

use super::world::{empty_child_slot, scene_object, shape, storage, take_lod_fixes_seam, World};
use crate::world::free_allocation;
use crate::world::{GET_CURRENT_THREAD_ID, MEMORY_MANAGER_ALLOCATE, MEMORY_MANAGER_FREE};
use crate::world::{
    SLOT_APPLY_PROPERTIES, SLOT_DELETE_THIS, SLOT_PROPERTY_KIND, SLOT_UPDATE_DOWNWARD,
};
use engine_typed::distant_terrain::calls::{
    ALPHA_PROPERTY_TYPE, BS_SHADER_MANAGER_GET_SHADER, BS_STREAM_DESTRUCT, BS_STREAM_LOAD,
    BYTE_AT_24, FILE_EXISTS, LOD_OBJECTS_OBJECT, MODEL_LOADER_QUEUE_TEXTURE,
    NI_ALPHA_PROPERTY_CONSTRUCT, NI_AV_OBJECT_ATTACH_PROPERTY, NI_AV_OBJECT_REMOVE_PROPERTY,
    NI_OPERATOR_NEW, NI_POINTER_DIFFERS, PRINT_WARNING, QUEUED_FILE_CANCEL,
    QUEUED_FILE_ENTRY_CONSTRUCT, QUEUED_FILE_ENTRY_DESTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
    QUEUED_FILE_ENTRY_GET_FILE, QUEUED_FILE_ENTRY_SET_FILE_NAME, RENDERER_AFTER_QUEUE,
    SHADER_PROPERTY_TYPE, SPRINTF_S, STREAM_CONSTRUCT, STREAM_ROOT, TASK_MANAGER_CANCEL_TASK,
    TASK_PRIORITY, TASK_STATE_AT_LEAST_4, WORLD_GET_CELL_FROM_WORLD_COORD,
};
use engine_typed::distant_terrain::layout::{
    SLOT_AS_SEGMENTED_TRI_SHAPE, SLOT_ATTACH_CHILD, SLOT_CLONE_PROPERTY, SLOT_DETACH_CHILD,
    SLOT_FORM_NAME, SLOT_PRECACHE_MESH, SLOT_SHADER_OWNER_DATA,
};

const NOT_SEGMENTED_SHAPE: u32 = 0x0302_0008;

#[test]
fn selects_normal_or_stinger_node() {
    Diff::new(entry!(
        0x006f_5800,
        object_block::block_scene_node(Ptr<BGSDistantObjectBlock>, bool) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let block = World::new(e).blocks[0];
        let normal = e.get(block, BGSDistantObjectBlock::scene_node);
        let stinger = e.get(block, BGSDistantObjectBlock::stinger);
        assert!(!normal.is_null() && !stinger.is_null() && normal != stinger);
        vec![block.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn shows_the_scene_subtree() {
    Diff::new(entry!(
        0x006f_5a70,
        object_block::show_subtree(Ptr<BGSDistantObjectBlock>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let block = World::new(e).blocks[0];
        let object = match case.word(0) {
            0 => e.get(block, BGSDistantObjectBlock::scene_node).addr(),
            1 => shape(e).addr(),
            _ => 0,
        };
        vec![block.addr(), object]
    })
    .expect_stops(|case| case.word(0) == 2)
    .run()
    .assert_same();
}

#[test]
fn reads_the_priority_byte() {
    Diff::new(entry!(
        0x006f_6070,
        object_block::high_priority(Ptr<BGSDistantObjectBlock>) -> u8
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let block = World::new(e).blocks[0];
        e.set(
            block,
            BGSDistantObjectBlock::high_priority,
            case.word(0) as u8,
        );
        vec![block.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn assigns_the_loaded_node() {
    Diff::new(entry!(
        0x006f_6250,
        object_block::copy_loaded_node(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let block = World::new(e).blocks[0];
        let task = e.get(block, BGSDistantObjectBlock::load_task);
        let out = storage(e, 4);
        let previous = match case.word(0) {
            0 => 0,
            1 => e
                .get(task, BGSDistantObjectBlockLoadTask::scene_node)
                .addr(),
            _ => shape(e).addr(),
        };
        e.mem.set_u32(out, previous);
        vec![task.addr(), out]
    })
    .run()
    .assert_same();
}

const PATH_FORMATS: [(u32, &[u8]); 7] = [
    (
        0x0106_da7c,
        b"Data\\Meshes\\Landscape\\LOD\\%s\\Blocks\\%s.Level%i.X%i.Y%i.NIF",
    ),
    (
        0x0106_dab8,
        b"Data\\Meshes\\Landscape\\LOD\\%s\\Blocks\\%s.Level%i.High.X%i.Y%i.NIF",
    ),
    (
        0x0106_daf8,
        b"Data\\Meshes\\Landscape\\LOD\\%s\\Blocks\\%s.Level%i.X%i.Y%i.PostApocalypse.NIF",
    ),
    (
        0x0106_db44,
        b"Data\\Meshes\\Landscape\\LOD\\%s\\Stinger\\%s.Level%i.X%i.Y%i.NIF",
    ),
    (
        0x0106_db80,
        b"Data\\Meshes\\Landscape\\LOD\\%s\\Stinger\\%s.Level%i.High.X%i.Y%i.NIF",
    ),
    (
        0x0106_dbc4,
        b"Data\\Textures\\Landscape\\LOD\\%s\\Blocks\\%s.Buildings.dds",
    ),
    (
        0x0106_dbfc,
        b"Data\\Textures\\Landscape\\LOD\\%s\\Blocks\\%s.Buildings_n.dds",
    ),
];

fn write_fixture_format(e: &mut Engine, a: &[u32]) -> Ret {
    let mut format = e.mem.cstr(a[2]).into_iter();
    let mut words = a[3..].iter();
    let mut output = Vec::new();
    while let Some(byte) = format.next() {
        if byte == b'%' {
            let word = *words.next().unwrap();
            match format.next() {
                Some(b's') => output.extend(e.mem.cstr(word)),
                Some(b'i') => output.extend((word as i32).to_string().bytes()),
                other => panic!("unsupported conversion {other:?}"),
            }
        } else {
            output.push(byte);
        }
    }
    assert!(words.next().is_none());
    if output.len() >= a[1] as usize {
        e.mem.set_u8(a[0], 0);
        return (-1i32).into_ret();
    }
    e.mem.set_cstr(a[0], &output);
    (output.len() as u32).into_ret()
}

fn path_world(e: &mut Engine) -> u32 {
    path_world_named(e, b"FileWS", b"DirWS", 0x0302_0000)
}

fn path_world_named(e: &mut Engine, file_name: &[u8], dir_name: &[u8], name_slot: u32) -> u32 {
    e.register(SPRINTF_S, write_fixture_format);
    for (address, format) in PATH_FORMATS {
        e.map(address, format.len() as u32 + 1);
        e.mem.set_cstr(address, format);
    }
    let file = storage(e, file_name.len() as u32 + 1);
    let directory = storage(e, dir_name.len() as u32 + 1);
    e.mem.set_cstr(file, file_name);
    e.mem.set_cstr(directory, dir_name);
    let world = storage(e, 4);
    let vtable = storage(e, 0x134);
    e.mem.set_u32(world, vtable);
    e.mem.set_u32(vtable + SLOT_FORM_NAME, name_slot);
    let mut first = true;
    e.register_double(name_slot, move |_, a| {
        assert_eq!(a[0], world);
        let value = if first { file } else { directory };
        first = !first;
        value.into_ret()
    });
    world
}

const MESH_PATH_INPUTS: [Input; 2] = [Input::Of(&[4, 8, 32]), Input::Of(&[0, 1, 2])];

fn mesh_path_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    let world = path_world(e);
    let buffer = storage(e, 0x104);
    let (x, y) = [(-13i16, 157i16), (289, -937), (i16::MIN, i16::MAX)][case.word(1) as usize];
    vec![
        buffer,
        world,
        case.word(0),
        u32::from(x as u16),
        u32::from(y as u16),
    ]
}

fn texture_path_case(e: &mut Engine, _: &Case) -> Vec<u32> {
    vec![storage(e, 0x104), path_world(e)]
}

#[test]
fn formats_block_path() {
    Diff::new(entry!(
        0x006f_55f0,
        object_block::block_path(u32, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&MESH_PATH_INPUTS)
    .setup(mesh_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_high_priority_block_path() {
    Diff::new(entry!(
        0x006f_5640,
        object_block::high_priority_block_path(u32, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&MESH_PATH_INPUTS)
    .setup(mesh_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_post_apocalypse_block_path() {
    Diff::new(entry!(
        0x006f_5690,
        object_block::post_apocalypse_block_path(u32, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&MESH_PATH_INPUTS)
    .setup(mesh_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_stinger_path() {
    Diff::new(entry!(
        0x006f_56e0,
        object_block::stinger_path(u32, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&MESH_PATH_INPUTS)
    .setup(mesh_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_high_priority_stinger_path() {
    Diff::new(entry!(
        0x006f_5730,
        object_block::high_priority_stinger_path(u32, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&MESH_PATH_INPUTS)
    .setup(mesh_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_diffuse_texture_path() {
    Diff::new(entry!(
        0x006f_5780,
        object_block::diffuse_texture_path(u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .setup(texture_path_case)
    .run()
    .assert_same();
}

#[test]
fn formats_normal_texture_path() {
    Diff::new(entry!(
        0x006f_57c0,
        object_block::normal_texture_path(u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .setup(texture_path_case)
    .run()
    .assert_same();
}

#[test]
fn resets_loaded_multibounds_with_optional_stinger() {
    let checked = Rc::new(Cell::new(0));
    let seen = checked.clone();
    let report = Diff::new(entry!(
        0x006f_5840,
        object_block::reset_object_block_cull_results()
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .setup(move |e, _| {
        let world = World::new(e);
        let mut list = Ptr::new(BLOCKS_LOADED);
        let mut results = Vec::new();
        for block in world.blocks {
            e.set(list, SimpleList::item, block.addr());
            let next = Ptr::new(storage(e, SimpleList::SIZE));
            e.set(list, SimpleList::next, next);
            list = next;
            for field in [
                BGSDistantObjectBlock::scene_node,
                BGSDistantObjectBlock::stinger,
            ] {
                let scene = e.get(block, field);
                let bound = storage(e, 0x10);
                let shape = storage(e, 0x0c);
                e.mem.set_u32(scene.addr() + 0xac, bound);
                e.mem.set_u32(bound + 0xc, shape);
                results.push(shape + 8);
            }
        }
        e.set(list, SimpleList::item, 0);
        e.set(list, SimpleList::next, Ptr::NULL);
        e.set(world.blocks[2], BGSDistantObjectBlock::stinger, Ptr::NULL);
        let seen = seen.clone();
        e.register_double(BYTE_AT_24, move |e, a| {
            let index = world
                .blocks
                .iter()
                .position(|block| block.addr() == a[0])
                .unwrap();
            if index == 3 {
                let actual: Vec<_> = results.iter().map(|&at| e.mem.u32(at)).collect();
                assert_eq!(
                    actual[..6],
                    [0, 0, 0x6b6b_6b6b, 0x6b6b_6b6b, 0, 0x6b6b_6b6b]
                );
                seen.set(seen.get() + 1);
            }
            (if index % 2 == 0 { 0x100u32 } else { 0x101 }).into_ret()
        });
        vec![]
    })
    .run();
    report.assert_same();
    assert_eq!(checked.get(), 3 * report.runs);
}

#[test]
fn sets_subtree_visibility_from_the_low_byte() {
    Diff::new(entry!(
        0x006f_58e0,
        object_block::set_subtree_visibility(u32, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0x100, 0x101, 0xff]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        World::new(e);
        if case.word(1) == 2 {
            return vec![0, case.word(0)];
        }
        let root = if case.word(1) == 0 {
            scene_object(e, &[])
        } else {
            let first = shape(e);
            let second = shape(e);
            e.mem.set_u32(second.addr() + 0x30, 0x6a);
            scene_object(e, &[first, second])
        };
        vec![root.addr(), case.word(0)]
    })
    .expect_stops(|case| case.word(1) == 2)
    .run()
    .assert_same();
}

#[test]
fn updates_stinger_visibility_for_loaded_cells_and_skips_empty_children() {
    const POSITIONS: [[u32; 3]; 3] = [
        [0x457f_ffff, 0xc481_0001, 0x8000_0000],
        [0x4580_0000, 0x4681_0003, 0x3f80_0001],
        [0x4580_0001, 0xc386_0007, 0x4878_0001],
    ];
    let visits = Rc::new(Cell::new([0; 3]));
    let seen = visits.clone();
    let report = Diff::new(entry!(
        0x006f_5970,
        object_block::update_stinger_visibility(Ptr<BGSDistantObjectBlock>, u32, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .family(&draw::DRAW)
    .family(&cell_refs::CELL_REFS)
    .setup(move |e, _| {
        let world = World::new(e);
        let children = std::array::from_fn::<_, 3, _>(|_| shape(e));
        let unused = shape(e);
        let root = scene_object(e, &[children[0], unused, children[1], children[2]]);
        let array = e.mem.u32(root.addr() + 0xa0);
        e.mem.set_u32(array + 4, 0);
        let cells = std::array::from_fn::<_, 3, _>(|i| {
            for (j, bits) in POSITIONS[i].iter().enumerate() {
                e.mem
                    .set_u32(children[i].addr() + 0x8c + 4 * j as u32, *bits);
            }
            let cell = storage(e, 0xd4);
            e.mem.set_u8(cell + 0x26, [4, 5, 6][i]);
            e.mem.set_u8(cell + 0xd0, [1, 0, 1][i]);
            if i < 2 {
                e.mem.set_u32(children[i].addr() + 0x30, 0x30);
            }
            cell
        });
        let space = e.get(world.manager, BGSTerrainManager::world).addr();
        let tes = e.global::<u32>(TES);
        let replacement = storage(e, 0xa0);
        e.mem.set_u32(replacement + 0x88, space);
        let seen = seen.clone();
        e.register_double(WORLD_GET_CELL_FROM_WORLD_COORD, move |e, a| {
            assert_eq!(a[0], space);
            let point = std::array::from_fn(|i| e.mem.u32(a[1] + 4 * i as u32));
            let i = POSITIONS.iter().position(|&bits| bits == point).unwrap();
            let mut visits = seen.get();
            visits[i] += 1;
            seen.set(visits);
            e.set_global(TES, if i == 1 { tes } else { replacement });
            cells[i].into_ret()
        });
        vec![
            world.blocks[0].addr(),
            root.addr(),
            0x1234_5678,
            0xffff_ff95,
            0x8965_6b37,
        ]
    })
    .run();
    report.assert_same();
    assert_eq!(visits.get(), [3 * report.runs; 3]);
}

fn seed_loaded_list(e: &mut Engine, items: &[u32]) {
    let mut node = Ptr::new(BLOCKS_LOADED);
    for (i, &item) in items.iter().enumerate() {
        let next = if i + 1 == items.len() {
            Ptr::NULL
        } else {
            Ptr::new(storage(e, SimpleList::SIZE))
        };
        e.set(node, SimpleList::item, item);
        e.set(node, SimpleList::next, next);
        node = next;
    }
}

#[test]
fn appends_to_empty_or_populated_loaded_list() {
    Diff::new(entry!(
        0x006f_6090,
        object_block::list_loaded_block(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let world = World::new(e);
        seed_loaded_list(
            e,
            &[if case.word(0) == 0 {
                0
            } else {
                world.blocks[1].addr()
            }],
        );
        vec![world.blocks[0].addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn recognizes_non_null_entries_in_the_loaded_list() {
    Diff::new(entry!(
        0x006f_6100,
        object_block::is_block_listed(Ptr<BGSDistantObjectBlock>) -> bool
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let world = World::new(e);
        let [first, second, missing, _] = world.blocks.map(Ptr::addr);
        seed_loaded_list(e, &[first, 0, second]);
        vec![[first, second, missing, 0][case.word(0) as usize]]
    })
    .run()
    .assert_same();
}

#[test]
fn removes_all_loaded_list_occurrences() {
    Diff::new(entry!(
        0x006f_60c0,
        object_block::unlist_loaded_block(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let world = World::new(e);
        let [target, other, last, _] = world.blocks.map(Ptr::addr);
        match case.word(0) {
            0 => seed_loaded_list(e, &[other, last]),
            1 => seed_loaded_list(e, &[other, target, last]),
            _ => seed_loaded_list(e, &[target, other, target, last]),
        }
        vec![target]
    })
    .max_calls(128)
    .run()
    .assert_same();
}

#[test]
fn takes_or_discards_finished_regular_and_stinger_results() {
    const DELETE_OLD_MESH: u32 = 0x0302_002c;
    const REF_COUNT: u32 = 4;
    let deletions = Rc::new(Cell::new(0));
    let seen = deletions.clone();
    Diff::new(entry!(
        0x006f_6150,
        object_block::take_loaded_objects(Ptr<BGSDistantObjectBlock>, bool)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 3, 4, 5]), Input::Of(&[0, 3, 4]), Input::Flag])
    .setup(move |e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        e.set(block, BGSDistantObjectBlock::done_loading, 0x6b);
        for (i, holder) in [
            BGSDistantObjectBlock::load_task,
            BGSDistantObjectBlock::stinger_task,
        ]
        .into_iter()
        .enumerate()
        {
            let task = e.get(world.blocks[i], BGSDistantObjectBlock::load_task);
            let state = case.word(i);
            e.mem.set_u32(task.addr() + 0xc, state);
            e.set(block, holder, if state == 0 { Ptr::NULL } else { task });
            let mesh = shape(e);
            let node = scene_object(e, &[]);
            e.set(task, BGSDistantObjectBlockLoadTask::mesh, mesh);
            e.set(task, BGSDistantObjectBlockLoadTask::scene_node, node);
        }
        if case.words() == [4, 0, 1] {
            let old = shape(e);
            e.mem.set_u32(old.addr() + REF_COUNT, 1);
            e.set(block, BGSDistantObjectBlock::mesh, old);
            with_slot(e, old, SLOT_DELETE_THIS, DELETE_OLD_MESH);
            let replacement = e.get(world.blocks[2], BGSDistantObjectBlock::load_task);
            let seen = seen.clone();
            e.register_double(DELETE_OLD_MESH, move |e, words| {
                assert_eq!(words, [old.addr()]);
                e.set(block, BGSDistantObjectBlock::load_task, replacement);
                e.mem.free(old.addr());
                seen.set(seen.get() + 1);
                Ret::default()
            });
        }
        if case.words() == [5, 0, 1] {
            let task = e.get(block, BGSDistantObjectBlock::load_task);
            let replacement = e.get(world.blocks[2], BGSDistantObjectBlock::load_task);
            e.register_double(TASK_STATE_AT_LEAST_4, move |e, words| {
                if words[0] == task.addr() {
                    e.set(block, BGSDistantObjectBlock::load_task, replacement);
                }
                (e.mem.u32(words[0] + 0xc) as i32 >= 4).into_ret()
            });
        }
        vec![block.addr(), case.word(2)]
    })
    .run()
    .assert_same();
    assert!(deletions.get() > 0);
}

#[test]
fn reads_the_player_post_apocalypse_byte() {
    Diff::new(entry!(0x006f_6520, object_block::player_post_apocalypse(Ptr) -> u8))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let player = storage(e, 0xdf4);
            e.mem.set_u8(player + 0xdf2, case.word(0) as u8);
            vec![player]
        })
        .run()
        .assert_same();
}

#[test]
fn marks_a_block_for_detach() {
    Diff::new(entry!(
        0x006f_73b0,
        object_block::mark_for_detach(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let block = Ptr::new(storage(e, BGSDistantObjectBlock::SIZE));
        e.set(
            block,
            BGSDistantObjectBlock::detach_flag,
            case.word(0) as u8,
        );
        vec![block.addr()]
    })
    .run()
    .assert_same();
}

const QUEUE_COMPLETE: u32 = 0x0302_0004;
const HOOK_EXPECTED_WORDS: u32 = 0x0302_1000;
const HOOK_MODE: u32 = HOOK_EXPECTED_WORDS + 16;
const HOOK_CALLS: u32 = HOOK_MODE + 4;

fn fixture_lod_path(e: &mut Engine, a: &[u32]) -> Option<u32> {
    for (i, &word) in a[..4].iter().enumerate() {
        assert_eq!(word, e.mem.u32(HOOK_EXPECTED_WORDS + 4 * i as u32));
    }
    e.mem.set_u32(HOOK_CALLS, e.mem.u32(HOOK_CALLS) + 1);
    if e.mem.u32(HOOK_MODE) == 1 {
        e.mem.set_cstr(a[4], b"Data\\Alternate\\-19.71.nif");
        Some(1)
    } else {
        None
    }
}

fn install_task_constructor_services(e: &mut Engine, player_flag: u8, exists: bool) {
    let player = storage(e, 0xdf4);
    e.set_global(PLAYER, player);
    e.mem.set_u8(player + 0xdf2, player_flag);
    e.register(QUEUED_FILE_ENTRY_CONSTRUCT, |e, a| {
        assert_eq!(a[1], 3);
        e.mem.set_u32(a[0] + 8, 2);
        e.mem.set_u32(a[0] + 0xc, 1);
        e.mem.set_u32(a[0] + 0x28, 0);
        a[0].into_ret()
    });
    e.register(QUEUED_FILE_ENTRY_SET_FILE_NAME, |e, a| {
        let name = e.mem.cstr(a[1]);
        let copy = storage(e, name.len() as u32 + 1);
        e.mem.set_cstr(copy, &name);
        e.mem.set_u32(a[0] + 0x28, copy);
        Ret::default()
    });
    e.register(QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, |e, a| {
        assert_eq!(a[1], 0);
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register_double(FILE_EXISTS, move |e, a| {
        assert_eq!(a[1..], [0, 0, u32::MAX]);
        assert!(e.mem.cstr(a[0]).starts_with(b"Data\\"));
        exists.into_ret()
    });
}

#[test]
fn constructs_load_tasks_with_and_without_the_path_hook() {
    use engine_core::extend::{Hook, Owner, SiteSlot};
    let checked = Rc::new(Cell::new([0; 11]));
    let seen = checked.clone();
    let report = Diff::new(entry!(
        0x006f_6d10,
        object_block::construct_load_task(
            Ptr<BGSDistantObjectBlockLoadTask>,
            Ptr<BGSDistantObjectBlock>,
            u32,
            u32,
            u32,
            u32,
            u8,
            u8,
            u8,
        ) -> Ptr
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(move |e, case| {
        World::new(e);
        let seed = case.word(0) as usize;
        let (flag, high, stinger, player, has_user, mode, exists, expected) = [
            (
                0,
                0,
                0,
                0,
                false,
                1,
                false,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.NIF",
            ),
            (
                1,
                0,
                0,
                0,
                false,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.PostApocalypse.NIF",
            ),
            (
                0,
                0,
                0,
                3,
                false,
                1,
                false,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.NIF",
            ),
            (0, 0, 0, 0, true, 1, true, "Alternate\\-19.71.nif"),
            (
                1,
                0,
                0,
                0,
                true,
                1,
                false,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.NIF",
            ),
            (
                1,
                0,
                0,
                0,
                true,
                2,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.PostApocalypse.NIF",
            ),
            (
                0,
                2,
                0,
                0,
                true,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.High.X-19.Y71.NIF",
            ),
            (
                1,
                1,
                0,
                0,
                false,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.High.X-19.Y71.NIF",
            ),
            (
                1,
                0,
                2,
                0,
                true,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Stinger\\FileWS.Level8.X-19.Y71.NIF",
            ),
            (
                1,
                1,
                1,
                0,
                true,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Stinger\\FileWS.Level8.High.X-19.Y71.NIF",
            ),
            (
                0,
                0,
                0,
                1,
                false,
                1,
                true,
                "Meshes\\Landscape\\LOD\\DirWS\\Blocks\\FileWS.Level8.X-19.Y71.PostApocalypse.NIF",
            ),
        ][seed];
        install_task_constructor_services(e, player, exists);
        let world = path_world(e);
        let block = storage(e, BGSDistantObjectBlock::SIZE);
        let task = storage(e, BGSDistantObjectBlockLoadTask::SIZE);
        let expected = if seed == 2 {
            let replacement = path_world_named(e, b"NewWorld", b"NewDir", 0x0302_0060);
            e.register_double(FILE_EXISTS, move |e, words| {
                assert_eq!(words[1..], [0, 0, u32::MAX]);
                assert!(e.mem.cstr(words[0]).ends_with(b"PostApocalypse.NIF"));
                e.set(
                    Ptr::new(task),
                    BGSDistantObjectBlockLoadTask::world,
                    Ptr::new(replacement),
                );
                0u32.into_ret()
            });
            "Meshes\\Landscape\\LOD\\NewDir\\Blocks\\NewWorld.Level8.X-19.Y71.NIF"
        } else {
            expected
        };
        let x = 0x0321_ffed;
        let y = 0xa127_0047;
        e.map(HOOK_EXPECTED_WORDS, 24);
        for (i, word) in [world, 8, x, y, mode, 0].into_iter().enumerate() {
            e.mem.set_u32(HOOK_EXPECTED_WORDS + i as u32 * 4, word);
        }
        e.on_site(SiteSlot::new(Owner::Jip, 0x006f_6df1), fixture_lod_path);
        if has_user {
            e.add_hook_user(Hook::MakeObjLODPath, true);
        }
        let seen = seen.clone();
        e.register_double(QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, move |e, a| {
            assert_eq!(a, &[task, 0]);
            assert_eq!(
                e.mem.u32(HOOK_CALLS),
                u32::from(has_user && high == 0 && stinger == 0)
            );
            assert_eq!(e.mem.cstr(e.mem.u32(task + 0x28)), expected.as_bytes());
            assert_eq!(e.mem.u32(task + 0x34), x);
            assert_eq!(e.mem.u32(task + 0x38), y);
            let mut cases = seen.get();
            cases[seed] += 1;
            seen.set(cases);
            Ret::default()
        });
        vec![task, block, world, x, y, 8, flag, high, stinger]
    })
    .run();
    report.assert_same();
    assert_eq!(checked.get(), [3 * report.control_words.len(); 11]);
}

fn install_queue_services(e: &mut Engine, replacement_world: Option<u32>) {
    let loader = storage(e, 0x10);
    e.set_global(MODEL_LOADER, loader);
    e.mem.set_u32(OBJECT_TASK_VTABLE + 0x28, QUEUE_COMPLETE);
    e.register(QUEUE_COMPLETE, |e, a| {
        assert_eq!(e.mem.u8(a[0] + 0x30), 1);
        Ret::default()
    });
    e.register(TASK_PRIORITY, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(MODEL_LOADER_QUEUE_TEXTURE, move |e, a| {
        assert_eq!(a[0], loader);
        assert_eq!(a[2], e.mem.u32(a[3] + 0xc));
        assert_eq!(e.mem.u8(a[3] + 0x30), 0);
        if let Some(world) = replacement_world {
            e.set(
                Ptr::new(a[3]),
                BGSDistantObjectBlockLoadTask::world,
                Ptr::new(world),
            );
        }
        let path = e.mem.cstr(a[1]);
        let output = storage(e, path.len() as u32 + 1);
        e.mem.set_cstr(output, &path);
        e.mem.set_u32(loader, output);
        Ret::default()
    });
}

#[test]
fn queues_regular_block_textures_and_marks_queue_complete() {
    let counts = Rc::new(Cell::new([0; 2]));
    let seen = counts.clone();
    let report = Diff::new(entry!(
        0x006f_7070,
        object_block::queue_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let world = World::new(e);
        let task = e.get(world.blocks[0], BGSDistantObjectBlock::load_task);
        let replacement = path_world_named(e, b"SecondWorld", b"SecondDir", 0x0302_0060);
        install_queue_services(e, Some(replacement));
        let seed = case.word(0) as usize;
        e.set(task, BGSDistantObjectBlockLoadTask::stinger, seed as u8);
        e.set(task, BGSDistantObjectBlockLoadTask::finished_queuing, 0);
        let space = path_world(e);
        e.set(task, BGSDistantObjectBlockLoadTask::world, Ptr::new(space));
        let seen = seen.clone();
        e.register_double(QUEUE_COMPLETE, move |e, a| {
            assert_eq!(a, &[task.addr()]);
            assert_eq!(
                e.get(task, BGSDistantObjectBlockLoadTask::finished_queuing),
                1
            );
            let loader: u32 = e.global(MODEL_LOADER);
            if seed == 0 {
                assert_eq!(
                    e.mem.cstr(e.mem.u32(loader)),
                    b"Data\\Textures\\Landscape\\LOD\\SecondDir\\Blocks\\SecondWorld.Buildings_n.dds"
                );
            } else {
                assert_eq!(e.mem.u32(loader), 0x6b6b_6b6b);
            }
            let mut counts = seen.get();
            counts[seed] += 1;
            seen.set(counts);
            Ret::default()
        });
        vec![task.addr()]
    })
    .run();
    report.assert_same();
    assert_eq!(
        counts.get(),
        [
            3 * report.control_words.len(),
            2 * report.control_words.len()
        ]
    );
}

fn reload_case(
    e: &mut Engine,
    case: &Case,
    is_replacement: bool,
    high: bool,
    seen: &Rc<Cell<usize>>,
) -> Vec<u32> {
    let world = World::new(e);
    let block = world.blocks[0];
    let prior = e.get(block, BGSDistantObjectBlock::load_task);
    let stinger = e.get(world.blocks[1], BGSDistantObjectBlock::load_task);
    let had_tasks = case.word(0) != 0;
    let player_flag = case.word(1) as u8;
    if had_tasks {
        e.set(block, BGSDistantObjectBlock::stinger_task, stinger);
    } else {
        e.set(block, BGSDistantObjectBlock::load_task, Ptr::NULL);
    }
    e.set(block, BGSDistantObjectBlock::detach_count, 0x6259);
    let manager = storage(e, 0x20);
    e.set_global(TASK_MANAGER, manager);
    e.register_double(TASK_MANAGER_CANCEL_TASK, move |e, a| {
        assert!(is_replacement && had_tasks);
        assert_eq!(a[0], manager);
        assert_eq!(a[2], 0);
        assert!(a[1] == prior.addr() || a[1] == stinger.addr());
        e.mem.set_u32(manager, e.mem.u32(manager).wrapping_add(1));
        Ret::default()
    });
    if case.word(2) != 0 {
        e.register(MEMORY_MANAGER_ALLOCATE, |_, a| {
            assert_eq!(a[1], 0x58);
            0u32.into_ret()
        });
    }
    install_task_constructor_services(e, player_flag, false);
    install_queue_services(e, None);
    let space = path_world(e);
    let seen = seen.clone();
    e.register_double(QUEUE_COMPLETE, move |e, a| {
        let task = e.get(block, BGSDistantObjectBlock::load_task);
        assert_eq!(a[0], task.addr());
        assert_eq!(
            e.get(task, BGSDistantObjectBlockLoadTask::x),
            (-32761i32) as u32
        );
        assert_eq!(e.get(task, BGSDistantObjectBlockLoadTask::y), 817);
        assert_eq!(e.get(task, BGSDistantObjectBlockLoadTask::stinger), 0);
        assert_eq!(
            e.get(block, BGSDistantObjectBlock::detach_count),
            if is_replacement { 0 } else { 0x6259 }
        );
        assert_eq!(e.get(block, BGSDistantObjectBlock::done_loading), 1);
        let suffix = if high {
            b".High.X-32761.Y817.NIF".as_slice()
        } else {
            b".Level8.X-32761.Y817.NIF"
        };
        assert!(e.mem.cstr(e.mem.u32(task.addr() + 0x28)).ends_with(suffix));
        assert_eq!(
            e.mem.u32(manager),
            0x6b6b_6b6b + 2 * u32::from(is_replacement && had_tasks)
        );
        seen.set(seen.get() + 1);
        Ret::default()
    });
    vec![block.addr(), space, 8, 0x18007, 0xfe00_0331]
}

#[test]
fn queues_a_high_priority_load_and_preserves_existing_stinger_task() {
    let queued = Rc::new(Cell::new(0));
    let seen = queued.clone();
    let report = Diff::new(entry!(
        0x006f_6270,
        object_block::queue_high_priority_load(Ptr<BGSDistantObjectBlock>, u32, u32, i16, i16)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(move |e, case| reload_case(e, case, false, true, &seen))
    .expect_stops(|case| case.word(2) != 0)
    .run();
    report.assert_same();
    assert_eq!(queued.get(), 3 * (report.runs - report.stopped));
}

#[test]
fn reloads_a_regular_block_and_cancels_both_existing_tasks() {
    let queued = Rc::new(Cell::new(0));
    let seen = queued.clone();
    let report = Diff::new(entry!(
        0x006f_6370,
        object_block::reload(Ptr<BGSDistantObjectBlock>, u32, u32, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(move |e, case| reload_case(e, case, true, false, &seen))
    .expect_stops(|case| case.word(2) != 0)
    .run();
    report.assert_same();
    assert_eq!(queued.get(), 3 * (report.runs - report.stopped));
}

#[test]
fn reloads_a_high_priority_block_and_cancels_both_existing_tasks() {
    let queued = Rc::new(Cell::new(0));
    let seen = queued.clone();
    let report = Diff::new(entry!(
        0x006f_6540,
        object_block::reload_high_priority(Ptr<BGSDistantObjectBlock>, u32, u32, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(move |e, case| reload_case(e, case, true, true, &seen))
    .expect_stops(|case| case.word(2) != 0)
    .run();
    report.assert_same();
    assert_eq!(queued.get(), 3 * (report.runs - report.stopped));
}

fn install_task_destructor_services(e: &mut Engine) {
    e.register(QUEUED_FILE_ENTRY_DESTRUCT, |e, a| {
        assert_eq!(e.mem.u32(a[0] + 0x48), 0);
        assert_eq!(e.mem.u32(a[0] + 0x4c), 0);
        e.mem.set_u32(a[0], 0x010b_f4a0);
        Ret::default()
    });
    e.register(MEMORY_MANAGER_FREE, free_allocation);
}

#[test]
fn destroys_load_task_pointers_before_the_base() {
    Diff::new(entry!(
        0x006f_6fe0,
        object_block::destroy_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let world = World::new(e);
        install_task_destructor_services(e);
        let task = e.get(world.blocks[0], BGSDistantObjectBlock::load_task);
        e.set(task, BGSDistantObjectBlockLoadTask::vtable, 0x6b6b_6b6b);
        if case.word(0) == 0 {
            e.set(task, BGSDistantObjectBlockLoadTask::mesh, Ptr::NULL);
        }
        if case.word(1) == 0 {
            e.set(task, BGSDistantObjectBlockLoadTask::scene_node, Ptr::NULL);
        }
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn deletes_the_destroyed_task_only_for_flag_bit_zero() {
    Diff::new(entry!(
        0x006f_6fb0,
        object_block::delete_load_task(Ptr<BGSDistantObjectBlockLoadTask>, u32) -> Ptr
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::draw_f::DRAW_F)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let world = World::new(e);
        install_task_destructor_services(e);
        let task = e.get(world.blocks[0], BGSDistantObjectBlock::load_task);
        vec![task.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cancels_the_load_task_once() {
    let cancels = Rc::new(Cell::new(0));
    let seen = cancels.clone();
    let report = Diff::new(entry!(
        0x006f_71a0,
        object_block::cancel_load_task(Ptr<BGSDistantObjectBlockLoadTask>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(move |e, case| {
        let task = Ptr::new(storage(e, BGSDistantObjectBlockLoadTask::SIZE));
        let previous = case.word(0) as u8;
        e.set(task, BGSDistantObjectBlockLoadTask::canceled, previous);
        let seen = seen.clone();
        e.register_double(QUEUED_FILE_CANCEL, move |e, a| {
            assert_eq!(previous, 0);
            assert_eq!(a, &[task.addr(), 0x1234_5678, 0x8765_4321]);
            assert_eq!(e.get(task, BGSDistantObjectBlockLoadTask::canceled), 1);
            seen.set(seen.get() + 1);
            Ret::default()
        });
        vec![task.addr(), 0x1234_5678, 0x8765_4321]
    })
    .run();
    report.assert_same();
    assert_eq!(cancels.get(), 2 * report.control_words.len());
}

#[test]
fn describes_the_load_task_using_full_signed_words_and_the_buffer_size() {
    Diff::new(entry!(
        0x006f_74b0,
        object_block::load_task_description(Ptr<BGSDistantObjectBlockLoadTask>, u32, u32) -> bool
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[24, 53, 54, 100])])
    .setup(|e, case| {
        let task = Ptr::new(storage(e, BGSDistantObjectBlockLoadTask::SIZE));
        e.set(task, BGSDistantObjectBlockLoadTask::x, (-70_003i32) as u32);
        e.set(task, BGSDistantObjectBlockLoadTask::y, 165_543);
        e.set(task, BGSDistantObjectBlockLoadTask::level, 32);
        e.map(0x0106_dcbc, 54);
        e.mem.set_cstr(
            0x0106_dcbc,
            b"Object LOD Task for block ( %i, %i ) at level ( %i )",
        );
        e.register(SPRINTF_S, write_fixture_format);
        vec![task.addr(), storage(e, 100), case.word(0)]
    })
    .run()
    .assert_same();
}

fn with_slot(e: &mut Engine, object: Ptr, slot: u32, target: u32) {
    let source = e.mem.u32(object.addr());
    let bytes = e.mem.bytes(source, 0x130);
    let table = storage(e, 0x130);
    e.mem.write(table, &bytes);
    e.mem.set_u32(table + slot, target);
    e.mem.set_u32(object.addr(), table);
}

#[test]
fn runs_load_task_with_file_lookup_failures_and_both_root_object_types() {
    let checked = Rc::new(Cell::new([0; 7]));
    let seen = checked.clone();
    let report = Diff::new(entry!(
        0x006f_71e0,
        object_block::run_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .stack_bytes(0x5d8)
    .setup(move |e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        let task = e.get(block, BGSDistantObjectBlock::load_task);
        let seed = case.word(0) as usize;
        let file = if [2, 3, 6].contains(&seed) {
            storage(e, 12)
        } else {
            0
        };
        let exists = [1, 4, 5].contains(&seed);
        let success = seed >= 3;
        let high = seed != 0;
        let name = storage(e, 24);
        e.mem.set_cstr(name, b"Meshes\\block.nif");
        e.mem.set_u32(task.addr() + 0x28, name);
        e.set(block, BGSDistantObjectBlock::high_priority, u8::from(high));
        e.set(block, BGSDistantObjectBlock::detach_flag, 0);
        let prior_mesh = e.get(task, BGSDistantObjectBlockLoadTask::mesh);
        let prior_node = e.get(task, BGSDistantObjectBlockLoadTask::scene_node);
        let child = shape(e);
        let (root, mesh, node) = if seed == 3 {
            let root = scene_object(e, &[child]);
            (root, child, root)
        } else if seed == 6 {
            let root = scene_object(e, &[]);
            (root, Ptr::NULL, root)
        } else {
            (child, child, prior_node)
        };
        e.register_double(QUEUED_FILE_ENTRY_GET_FILE, move |_, a| {
            assert_eq!(a, &[task.addr(), 0, 1]);
            file.into_ret()
        });
        e.register_double(FILE_EXISTS, move |_, a| {
            assert_eq!(file, 0);
            assert_eq!(a, &[name, 0, 6, 1]);
            exists.into_ret()
        });
        e.register(STREAM_CONSTRUCT, |e, a| {
            e.mem.write(a[0], &[0x6b; 0x5d4]);
            a[0].into_ret()
        });
        e.register_double(BS_STREAM_LOAD, move |e, a| {
            assert!(file != 0 || exists);
            assert_eq!(a[1..], [name, file]);
            e.mem.set_u32(a[0] + 0x5d0, 0xd386_509c);
            (if success { 0xa301u32 } else { 0x3300u32 }).into_ret()
        });
        e.register_double(STREAM_ROOT, move |e, a| {
            assert!(success);
            assert_eq!(e.mem.u32(a[0] + 0x5d0), 0xd386_509c);
            assert_eq!(a[1], 0);
            root.addr().into_ret()
        });
        let seen = seen.clone();
        e.register_double(BS_STREAM_DESTRUCT, move |e, a| {
            assert_eq!(
                e.mem.u32(a[0] + 0x5d0),
                if file != 0 || exists {
                    0xd386_509c
                } else {
                    0x6b6b_6b6b
                }
            );
            assert_eq!(
                e.get(task, BGSDistantObjectBlockLoadTask::mesh),
                if success { mesh } else { prior_mesh }
            );
            assert_eq!(
                e.get(task, BGSDistantObjectBlockLoadTask::scene_node),
                if success { node } else { prior_node }
            );
            assert_eq!(
                e.get(block, BGSDistantObjectBlock::detach_flag),
                u8::from(high && !success)
            );
            let mut counts = seen.get();
            counts[seed] += 1;
            seen.set(counts);
            Ret::default()
        });
        vec![task.addr()]
    })
    .run();
    report.assert_same();
    assert_eq!(checked.get(), [3 * report.control_words.len(); 7]);
}

#[test]
fn finishes_tasks_with_meshes_empty_files_and_cancellations() {
    let messages = Rc::new(Cell::new(0));
    let seen = messages.clone();
    let report = Diff::new(entry!(
        0x006f_73d0,
        object_block::finish_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&game_update::GAME_UPDATE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        let task = e.get(block, BGSDistantObjectBlock::load_task);
        let seed = case.word(0);
        let mesh = shape(e);
        e.set(
            task,
            BGSDistantObjectBlockLoadTask::mesh,
            if seed < 3 { mesh } else { Ptr::NULL },
        );
        e.set(
            task,
            BGSDistantObjectBlockLoadTask::canceled,
            u8::from(seed == 2 || seed == 4),
        );
        if seed == 5 {
            e.set(task, BGSDistantObjectBlockLoadTask::block, Ptr::NULL);
        }
        e.set(task, BGSDistantObjectBlockLoadTask::level, 16);
        e.set(task, BGSDistantObjectBlockLoadTask::x, (-31i32) as u32);
        e.set(task, BGSDistantObjectBlockLoadTask::y, 83);
        e.set(block, BGSDistantObjectBlock::done_loading, 0x6b);
        e.set(
            world.manager,
            BGSTerrainManager::needs_immediate_update,
            0x6b,
        );
        if seed == 0 {
            let replacement = world.blocks[1];
            let manager = Ptr::new(storage(e, BGSTerrainManager::SIZE));
            let replacement_mesh = shape(e);
            e.set(world.children[1], BGSTerrainNode::manager, manager);
            e.register_double(TASK_STATE_AT_LEAST_4, move |e, words| {
                if words[0] == task.addr() {
                    e.set(task, BGSDistantObjectBlockLoadTask::block, replacement);
                    e.set(task, BGSDistantObjectBlockLoadTask::mesh, replacement_mesh);
                }
                (e.mem.u32(words[0] + 0xc) as i32 >= 4).into_ret()
            });
        }
        if seed == 1 {
            with_slot(e, mesh, SLOT_AS_SEGMENTED_TRI_SHAPE, NOT_SEGMENTED_SHAPE);
        }
        e.register(NOT_SEGMENTED_SHAPE, |_, _| 0u32.into_ret());
        let seen = seen.clone();
        e.register_double(PRINT_WARNING, move |e, a| {
            assert_eq!(seed, 1);
            assert_eq!(a, &[0x0106_dc70, 16, (-31i32) as u32, 83]);
            assert_eq!(
                e.get(world.manager, BGSTerrainManager::needs_immediate_update),
                1
            );
            assert_eq!(e.get(block, BGSDistantObjectBlock::mesh), mesh);
            seen.set(seen.get() + 1);
            Ret::default()
        });
        vec![task.addr()]
    })
    .run();
    report.assert_same();
    assert_eq!(messages.get(), 3 * report.control_words.len());
}

const ATTACH_CHILD: u32 = 0x0302_000c;
const DETACH_CHILD: u32 = 0x0302_0010;

fn install_parent_node(e: &mut Engine) -> Ptr {
    let parent = scene_object(e, &[]);
    with_slot(e, parent, SLOT_ATTACH_CHILD, ATTACH_CHILD);
    with_slot(e, parent, SLOT_DETACH_CHILD, DETACH_CHILD);
    e.set_global(0x011d_8690, parent.addr());
    e.register(ATTACH_CHILD, |e, a| {
        assert_eq!(a[2], 1);
        if a[1] != 0 {
            e.mem.set_u32(a[1] + 0x18, a[0]);
        }
        Ret::default()
    });
    e.register(DETACH_CHILD, |e, a| {
        if a[1] != 0 {
            e.mem.set_u32(a[1] + 0x18, 0);
        }
        Ret::default()
    });
    parent
}

#[test]
fn detaches_normal_and_stinger_children_and_unlists_the_block() {
    Diff::new(entry!(
        0x006f_5af0,
        object_block::detach(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&cell_refs::CELL_REFS)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        let parent = install_parent_node(e);
        for (i, field) in [
            BGSDistantObjectBlock::mesh,
            BGSDistantObjectBlock::scene_node,
            BGSDistantObjectBlock::stinger,
        ]
        .into_iter()
        .enumerate()
        {
            if case.word(i) == 0 {
                e.set(block, field, Ptr::NULL);
            } else {
                let child = e.get(block, field);
                e.mem.set_u32(child.addr() + 0x18, parent.addr());
            }
        }
        let replacement_node = world.children[1];
        let replacement_manager = Ptr::new(storage(e, BGSTerrainManager::SIZE));
        e.set(
            replacement_node,
            BGSTerrainNode::manager,
            replacement_manager,
        );
        e.register_double(LOD_OBJECTS_OBJECT, move |_, _| parent.into_ret());
        e.register_double(DETACH_CHILD, move |e, words| {
            if words[1] != 0 {
                e.mem.set_u32(words[1] + 0x18, 0);
            }
            e.set(block, BGSDistantObjectBlock::node, replacement_node);
            Ret::default()
        });
        let old_mesh = shape(e);
        let old_stinger = shape(e);
        e.mem.set_u32(old_mesh.addr() + 0x18, parent.addr());
        e.set(block, BGSDistantObjectBlock::old_mesh, old_mesh);
        e.set(block, BGSDistantObjectBlock::old_stinger, old_stinger);
        let task = e.get(world.blocks[1], BGSDistantObjectBlock::load_task);
        e.set(block, BGSDistantObjectBlock::stinger_task, task);
        e.set(block, BGSDistantObjectBlock::detach_flag, 0x6b);
        e.set_global(LOW_PRIORITY_BLOCK_COUNT, 17u32);
        seed_loaded_list(e, &[block.addr(), world.blocks[1].addr(), block.addr()]);
        vec![block.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn attaches_replacements_and_moves_priority_counts() {
    Diff::new(entry!(
        0x006f_5ca0,
        object_block::attach(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag])
    .setup(|e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        install_parent_node(e);
        let seed = case.word(0);
        let mesh = e.get(block, BGSDistantObjectBlock::mesh);
        let stinger = e.get(block, BGSDistantObjectBlock::stinger);
        let old_mesh = if [1, 2].contains(&seed) {
            shape(e)
        } else {
            Ptr::NULL
        };
        let old_stinger = if [1, 4].contains(&seed) {
            shape(e)
        } else {
            Ptr::NULL
        };
        if !old_mesh.is_null() {
            let target = shape(e);
            e.mem.set_u32(old_mesh.addr() + 0x18, target.addr());
        }
        e.set(block, BGSDistantObjectBlock::old_mesh, old_mesh);
        e.set(block, BGSDistantObjectBlock::old_stinger, old_stinger);
        if [0, 5, 8].contains(&seed) {
            e.set(block, BGSDistantObjectBlock::mesh, Ptr::NULL);
        }
        if [2, 3, 5, 7, 8].contains(&seed) {
            e.set(block, BGSDistantObjectBlock::scene_node, Ptr::NULL);
        }
        if [0, 2, 3, 4, 8].contains(&seed) {
            e.set(block, BGSDistantObjectBlock::stinger, Ptr::NULL);
        }
        e.set(block, BGSDistantObjectBlock::attached, u8::from(seed == 6));
        e.set(
            block,
            BGSDistantObjectBlock::high_priority,
            case.word(1) as u8,
        );
        e.set_global(HIGH_PRIORITY_BLOCK_COUNT, 33u32);
        e.set_global(LOW_PRIORITY_BLOCK_COUNT, 17u32);
        e.register_double(NI_POINTER_DIFFERS, move |e, a| {
            assert!(e.mem.u32(a[0]) == mesh.addr() || e.mem.u32(a[0]) == stinger.addr());
            0u32.into_ret()
        });
        seed_loaded_list(
            e,
            &[world.blocks[1].addr(), block.addr(), world.blocks[2].addr()],
        );
        vec![block.addr()]
    })
    .run()
    .assert_same();
}

const PROPERTY_KIND: u32 = 0x0302_0014;
const CLONE_PROPERTY: u32 = 0x0302_0018;
const APPLY_PROPERTIES: u32 = 0x0302_001c;
const UPDATE_GEOMETRY: u32 = 0x0302_0020;
const RENDER_MESH: u32 = 0x0302_0024;
const SHADER_OWNER_DATA: u32 = 0x0302_0028;
const GEOMETRY_DATA: u32 = 0xb8;
const GEOMETRY_DATA_SIZE: u32 = 0x50;
const GEOMETRY_UPDATE_MARKER: u32 = 0xf4;

fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> Ptr {
    let object = storage(e, size);
    let table = storage(e, 0x130);
    e.mem.set_u32(object, table);
    for &(slot, target) in slots {
        e.mem.set_u32(table + slot, target);
    }
    Ptr::new(object)
}

fn fixture_property(e: &mut Engine, kind: u32) -> Ptr {
    let property = object_with_slots(
        e,
        0x64,
        &[
            (SLOT_PROPERTY_KIND, PROPERTY_KIND),
            (SLOT_CLONE_PROPERTY, CLONE_PROPERTY),
        ],
    );
    e.mem.set_u32(property.addr() + 0x10, kind);
    property
}

fn fixture_geometry(e: &mut Engine, clone: bool) -> Ptr {
    let geom = shape(e);
    let property = fixture_property(e, 3);
    let cloned = if clone {
        fixture_property(e, 3)
    } else {
        Ptr::NULL
    };
    e.mem.set_u32(property.addr() + 0x5c, cloned.addr());
    e.mem.set_u32(property.addr() + 0x58, 0x21);
    if clone {
        e.mem.set_u32(cloned.addr() + 0x58, 0x36);
    }
    let item = storage(e, 0xc);
    e.mem.set_u32(item, 0);
    e.mem.set_u32(item + 8, property.addr());
    e.mem.set_u32(geom.addr() + 0x24, item);
    e.mem.set_u32(geom.addr() + 0x2c, 1);
    let data = storage(e, GEOMETRY_DATA_SIZE);
    e.mem.set_u32(data + 0x30, 0);
    e.mem.set_u32(geom.addr() + GEOMETRY_DATA, data);
    with_slot(e, geom, SLOT_APPLY_PROPERTIES, APPLY_PROPERTIES);
    with_slot(e, geom, SLOT_UPDATE_DOWNWARD, UPDATE_GEOMETRY);
    geom
}

fn clone_fixture_property(e: &mut Engine, a: &[u32]) -> Ret {
    assert_eq!(a[2..], [0, 1]);
    e.mem.u32(a[0] + 0x5c).into_ret()
}

fn shader_owner_data(e: &mut Engine, a: &[u32]) -> Ret {
    assert_eq!(e.mem.u32(a[0] + 8), e.mem.u32(a[2] + 0x58));
    (a[2] ^ 0x755a).into_ret()
}

fn install_prepare_services(e: &mut Engine, rendered: Rc<Cell<usize>>) {
    let renderer = object_with_slots(e, 0x20, &[(SLOT_PRECACHE_MESH, RENDER_MESH)]);
    let owner = object_with_slots(e, 0x20, &[(SLOT_SHADER_OWNER_DATA, SHADER_OWNER_DATA)]);
    e.map(0x011f_4000, 0x2000);
    e.set_global(0x011f_4748, renderer.addr());
    e.register(GET_CURRENT_THREAD_ID, |_, _| 19u32.into_ret());
    e.register(MEMORY_MANAGER_FREE, |e, a| {
        if a[1] != 0 {
            e.mem.free(a[1]);
        }
        Ret::default()
    });
    e.register(PROPERTY_KIND, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register(CLONE_PROPERTY, clone_fixture_property);
    e.register(NI_ALPHA_PROPERTY_CONSTRUCT, |e, a| {
        let vtable = storage(e, 0x90);
        e.mem.set_u32(vtable + SLOT_PROPERTY_KIND, PROPERTY_KIND);
        e.mem.set_u32(a[0], vtable);
        e.mem.set_u32(a[0] + 0x10, 0);
        e.mem.set_u16(a[0] + 0x18, 0);
        a[0].into_ret()
    });
    e.register(NI_AV_OBJECT_ATTACH_PROPERTY, |e, a| {
        let item = storage(e, 0xc);
        let head = e.mem.u32(a[0] + 0x24);
        e.mem.set_u32(item, head);
        e.mem.set_u32(item + 8, a[1]);
        e.mem.set_u32(a[0] + 0x24, item);
        e.mem.set_u32(a[0] + 0x2c, e.mem.u32(a[0] + 0x2c) + 1);
        Ret::default()
    });
    e.register(NI_AV_OBJECT_REMOVE_PROPERTY, |e, a| {
        let mut link = a[0] + 0x24;
        while e.mem.u32(link) != 0 {
            let item = e.mem.u32(link);
            let property = e.mem.u32(item + 8);
            if e.mem.u32(property + 0x10) == a[1] {
                e.mem.set_u32(link, e.mem.u32(item));
                e.mem.set_u32(a[0] + 0x2c, e.mem.u32(a[0] + 0x2c) - 1);
                e.mem.free(item);
                break;
            }
            link = item;
        }
        Ret::default()
    });
    e.register_double(BS_SHADER_MANAGER_GET_SHADER, move |e, a| {
        assert!(a[0] == 0x21 || a[0] == 0x36);
        e.mem.set_u32(owner.addr() + 8, a[0]);
        owner.addr().into_ret()
    });
    e.register(APPLY_PROPERTIES, |e, a| {
        e.mem.set_u32(a[0] + 0xf0, e.mem.u32(a[0] + 0x2c));
        Ret::default()
    });
    e.register(UPDATE_GEOMETRY, |e, a| {
        assert_eq!(a[2], 0);
        assert_eq!(e.mem.bytes(a[1], 9), [0; 9]);
        e.mem.set_u32(a[0] + GEOMETRY_UPDATE_MARKER, 0x2257);
        Ret::default()
    });
    e.register(SHADER_OWNER_DATA, shader_owner_data);
    e.register_double(RENDER_MESH, move |e, a| {
        assert_eq!(a[0], renderer.addr());
        assert_eq!(a[2..4], [0, 0]);
        assert_eq!(e.mem.u32(a[1] + GEOMETRY_UPDATE_MARKER), 0x2257);
        let data = e.mem.u32(a[1] + GEOMETRY_DATA);
        assert_eq!(e.mem.bytes(data + 0x38, 2), [0, 1]);
        assert_eq!(e.mem.u16(data + 0xe), 0x4b6b);
        e.mem.set_u32(renderer.addr() + 8, a[4]);
        rendered.set(rendered.get() + 1);
        Ret::default()
    });
    e.register(RENDERER_AFTER_QUEUE, |e, a| {
        e.mem
            .set_u32(a[0] + 0xc, e.mem.u32(a[0] + 0xc).wrapping_add(1));
        Ret::default()
    });
}

#[test]
fn prepares_regular_and_stinger_geometry_when_needed() {
    let rendered = Rc::new(Cell::new(0));
    let seen = rendered.clone();
    let owner_swaps = Rc::new(Cell::new(0));
    let clone_swaps = Rc::new(Cell::new(0));
    let saw_owner = owner_swaps.clone();
    let saw_clone = clone_swaps.clone();
    let report = Diff::new(entry!(
        0x006f_66e0,
        object_block::prepare(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .family(&magic::MAGIC)
    .family(&multibound::MULTIBOUND)
    .family(&scene::SCENE)
    .family(&setup::SETUP)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(move |e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        let node = e.get(block, BGSDistantObjectBlock::node);
        e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
        install_prepare_services(e, seen.clone());
        let seed = case.word(0);
        if seed == 6 {
            e.register(NI_OPERATOR_NEW, |_, _| 0u32.into_ret());
        }
        let mesh = if seed == 1 {
            Ptr::NULL
        } else {
            fixture_geometry(e, seed == 2)
        };
        let stinger = if seed == 2 {
            Ptr::NULL
        } else {
            fixture_geometry(e, seed == 1)
        };
        let old = shape(e);
        e.set(block, BGSDistantObjectBlock::mesh, mesh);
        e.set(block, BGSDistantObjectBlock::stinger, stinger);
        if seed == 0 {
            let [without_property, with_lod_property, with_shader, precached] =
                std::array::from_fn(|_| fixture_geometry(e, false));
            let field = BGSDistantObjectBlock::mesh;
            e.register_double(ALPHA_PROPERTY_TYPE, move |e, _| {
                if e.get(block, field) == mesh {
                    e.set(block, field, without_property);
                }
                0u32.into_ret()
            });
            e.register_double(NI_OPERATOR_NEW, move |e, words| {
                if words[0] == 0x1c && e.get(block, field) == without_property {
                    e.set(block, field, with_lod_property);
                }
                storage(e, words[0]).into_ret()
            });
            e.register_double(SHADER_PROPERTY_TYPE, move |e, _| {
                if e.get(block, field) == with_lod_property {
                    e.set(block, field, with_shader);
                }
                3u32.into_ret()
            });
            let saw_owner = saw_owner.clone();
            e.register_double(SHADER_OWNER_DATA, move |e, a| {
                let result = shader_owner_data(e, a);
                if a[1] == with_shader.addr() {
                    let from = e.mem.u32(a[1] + GEOMETRY_DATA);
                    let to = e.mem.u32(precached.addr() + GEOMETRY_DATA);
                    let data = e.mem.bytes(from, GEOMETRY_DATA_SIZE);
                    e.mem.write(to, &data);
                    let updated = e.mem.u32(a[1] + GEOMETRY_UPDATE_MARKER);
                    e.mem
                        .set_u32(precached.addr() + GEOMETRY_UPDATE_MARKER, updated);
                    e.set(block, field, precached);
                    saw_owner.set(saw_owner.get() + 1);
                }
                result
            });
        }
        if seed == 2 {
            let replacement = fixture_geometry(e, false);
            let saw_clone = saw_clone.clone();
            e.register_double(CLONE_PROPERTY, move |e, a| {
                let result = clone_fixture_property(e, a);
                assert_eq!(a[1], mesh.addr());
                e.set(block, BGSDistantObjectBlock::mesh, replacement);
                saw_clone.set(saw_clone.get() + 1);
                result
            });
        }
        e.set(
            block,
            BGSDistantObjectBlock::prepared,
            u8::from((3..=5).contains(&seed)),
        );
        e.set(
            block,
            BGSDistantObjectBlock::old_mesh,
            match seed {
                3 => mesh,
                4 => old,
                _ => Ptr::NULL,
            },
        );
        e.set(
            block,
            BGSDistantObjectBlock::old_stinger,
            match seed {
                3 => stinger,
                4 => old,
                _ => Ptr::NULL,
            },
        );
        vec![block.addr()]
    })
    .expect_stops(|case| case.word(0) == 6)
    .run();
    report.assert_same();
    assert_eq!(rendered.get(), 18 * report.control_words.len());
    assert!(owner_swaps.get() > 0);
    assert!(clone_swaps.get() > 0);
}

#[test]
fn prepares_stinger_leaf_geometry_and_skips_empty_children() {
    let rendered = Rc::new(Cell::new(0));
    let seen = rendered.clone();
    let report = Diff::new(entry!(
        0x006f_6a90,
        object_block::prepare_stinger_subtree(Ptr<BGSDistantObjectBlock>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .family(&magic::MAGIC)
    .family(&multibound::MULTIBOUND)
    .family(&scene::SCENE)
    .family(&setup::SETUP)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(move |e, case| {
        let world = World::new(e);
        let block = world.blocks[0];
        let node = e.get(block, BGSDistantObjectBlock::node);
        e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
        install_prepare_services(e, seen.clone());
        let seed = case.word(0);
        if seed == 4 {
            e.register(NI_OPERATOR_NEW, |_, _| 0u32.into_ret());
        }
        let object = match seed {
            0 => Ptr::NULL,
            1 => scene_object(e, &[]),
            2 | 4 => fixture_geometry(e, true),
            _ => {
                let first = fixture_geometry(e, false);
                let second = fixture_geometry(e, true);
                let spare = shape(e);
                let root = scene_object(e, &[first, spare, second]);
                let children = e.mem.u32(root.addr() + 0xa0);
                e.mem.set_u32(children + 4, 0);
                e.mem.set_u32(first.addr() + 0x18, 0);
                e.mem.set_u32(second.addr() + 0x18, 0);
                root
            }
        };
        vec![block.addr(), object.addr()]
    })
    .expect_stops(|case| case.word(0) == 4)
    .run();
    report.assert_same();
    assert_eq!(rendered.get(), 9 * report.control_words.len());
}

/// The geometry's shader (`set_operations`, `00874460`, its +0xC0), 0 until it is prepared: a
/// geometry without one is never drawn.
const GEOMETRY_SHADER: u32 = 0xc0;

/// A block whose scene node holds three geometries and an empty slot before the last two (the
/// child array's used length 4, its occupied count 3), the first its mesh, none
/// prepared or shaded; with `row`, the row `NV_LOD_FIXES_INSTALLED` takes the prepare's seam
/// (`006f67d7`).
fn every_shape_block(
    e: &mut Engine,
    rendered: Rc<Cell<usize>>,
    row: bool,
) -> (Ptr<BGSDistantObjectBlock>, [Ptr; 3]) {
    let world = World::new(e);
    let block = world.blocks[0];
    let node = e.get(block, BGSDistantObjectBlock::node);
    e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
    install_prepare_services(e, rendered);
    let shapes = [
        fixture_geometry(e, false),
        fixture_geometry(e, false),
        fixture_geometry(e, true),
    ];
    let spare = shape(e);
    let scene = scene_object(e, &[shapes[0], spare, shapes[1], shapes[2]]);
    empty_child_slot(e, scene, 1);
    for geometry in shapes {
        e.mem.set_u32(geometry.addr() + 0x18, 0);
        e.mem.set_u32(geometry.addr() + GEOMETRY_SHADER, 0);
    }
    e.set(block, BGSDistantObjectBlock::mesh, shapes[0]);
    e.set(block, BGSDistantObjectBlock::scene_node, scene);
    e.set(block, BGSDistantObjectBlock::stinger, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::old_mesh, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::old_stinger, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::prepared, 0);
    if row {
        take_lod_fixes_seam(e, 0x006f_67d7);
    }
    (block, shapes)
}

/// LOD Fixes and Improvements built in: without its row only the block's mesh gets a shader and
/// goes to the renderer, as in the original; with it every geometry of the block's node does.
#[test]
fn prepares_every_shape_of_the_block_only_with_lod_fixes() {
    let seen = Rc::new(Cell::new(0));
    let rendered = seen.clone();
    Diff::new(entry!(
        0x006f_66e0,
        object_block::prepare(Ptr<BGSDistantObjectBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .family(&magic::MAGIC)
    .family(&multibound::MULTIBOUND)
    .family(&scene::SCENE)
    .family(&setup::SETUP)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let (block, _) = every_shape_block(e, rendered.clone(), case.word(0) != 0);
        vec![block.addr()]
    })
    .run()
    .assert_same();
    assert!(seen.get() > 0);
    for row in [false, true] {
        let rendered = Rc::new(Cell::new(0));
        let mut e = Engine::new_untyped_for_test();
        let (block, shapes) = every_shape_block(&mut e, rendered.clone(), row);
        e.call(0x006f_66e0, &[block.addr()]);
        let shaded = shapes.map(|geometry| e.mem.u32(geometry.addr() + GEOMETRY_SHADER) != 0);
        assert_eq!(shaded, [true, row, row], "row {row}");
        assert_eq!(rendered.get(), if row { 3 } else { 1 });
    }
}
