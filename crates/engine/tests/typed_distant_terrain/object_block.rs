use std::{cell::Cell, rc::Rc};

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::distant_terrain::{
    layout::{BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask, SimpleList, BLOCKS_LOADED},
    object_block, DISTANT_TERRAIN,
};
use engine_typed::{ai, dispatch, multibound, scene};

use super::world::{shape, storage, World};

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
    e.register(0x0040_6d00, write_fixture_format);
    for (address, format) in PATH_FORMATS {
        e.map(address, format.len() as u32 + 1);
        e.mem.set_cstr(address, format);
    }
    let file = storage(e, 8);
    let directory = storage(e, 10);
    e.mem.set_cstr(file, b"FileWS");
    e.mem.set_cstr(directory, b"DirWS");
    let world = storage(e, 4);
    let vtable = storage(e, 0x134);
    let name_slot = 0x0302_0000;
    e.mem.set_u32(world, vtable);
    e.mem.set_u32(vtable + 0x130, name_slot);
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
        e.register_double(0x0054_3c30, move |e, a| {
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
