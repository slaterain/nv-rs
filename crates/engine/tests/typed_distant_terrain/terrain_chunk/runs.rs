use std::cell::{Cell, RefCell};
use std::rc::Rc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::distant_terrain::{layout::*, runs, DISTANT_TERRAIN};
use engine_typed::{ai, culling, dispatch, draw, forms, game_update, multibound, pathing, scene};

use super::{storage, World};
use crate::world::SLOT_TEST_FRUSTUM;
use engine_typed::distant_terrain::calls::{ATTACH_OBJECTS_AT_BLOCK_LEVEL, BYTE_AT_24};

const TEST_FRUSTUM: u32 = 0x0301_3010;

#[test]
fn chunk_pointer_reads_only_the_member_at_10() {
    Diff::new(entry!(0x006f_a820, runs::held_at_10(Ptr) -> u32))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x5070, 0xfedc_ba98])])
        .setup(|e, case| {
            let object = storage(e, 0x20);
            e.mem.set_u32(object + 0x10, case.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn reads_the_node_split_byte() {
    Diff::new(entry!(
        0x006f_a840,
        runs::node_is_split(Ptr<BGSTerrainNode>) -> u8
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(|e, case| {
        let node = storage(e, BGSTerrainNode::SIZE);
        e.mem
            .set_u8(node + BGSTerrainNode::split.off, case.word(0) as u8);
        vec![node]
    })
    .run()
    .assert_same();
}

#[test]
fn removes_only_the_requested_chunk_from_the_loaded_list() {
    Diff::new(entry!(
        0x006f_a6a0,
        runs::remove_loaded_chunk(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let w = World::new(e);
        let index = case.word(0) as usize;
        if index == 5 {
            e.mem.set_u64(CHUNKS_LOADED, 0);
        }
        vec![w.chunks.get(index).map_or(0x4130, |chunk| chunk.addr())]
    })
    .run()
    .assert_same();
}

fn culling_world(e: &mut Engine, layout: u32, result: u32) -> World {
    let w = World::new(e);
    e.map(0x011f_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2070, 1.0);
    let shadow = storage(e, 0x1e4);
    e.mem.set_u32(shadow + 0x1e0, 0);
    e.mem.set_u32(0x011f_91c8, shadow);
    e.mem.set_u64(BLOCKS_LOADED, 0);
    if layout == 0 {
        e.mem.set_u64(CHUNKS_LOADED, 0);
        return w;
    }
    let empty_entry = e.mem.u32(CHUNKS_LOADED + 4);
    e.mem.set_u32(empty_entry, 0);
    e.set(w.children[2], BGSTerrainNode::split, 0x80);
    for field in [
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
    ] {
        e.set(w.chunks[3], field, Ptr::NULL);
    }
    let water = Ptr::new(storage(e, 0xb0));
    e.set(w.chunks[3], BGSTerrainChunk::water_node, water);
    let vtable = storage(e, 0xa0);
    e.mem.set_u32(vtable + SLOT_TEST_FRUSTUM, TEST_FRUSTUM);
    for (index, chunk) in w.chunks.into_iter().enumerate() {
        for (part, field) in [
            BGSTerrainChunk::scene_node,
            BGSTerrainChunk::water_node,
            BGSTerrainChunk::reflected_water_node,
        ]
        .into_iter()
        .enumerate()
        {
            let node = e.get(chunk, field);
            if node == Ptr::NULL {
                continue;
            }
            let bound = storage(e, 0x10);
            let shape = storage(e, 0x18);
            e.mem.set_u32(node.addr() + 0xac, bound);
            e.mem.set_u16(node.addr() + 0xa8, 1);
            e.mem.set_u32(bound + 0xc, shape);
            e.mem.set_u32(shape, vtable);
            e.mem.set_u32(shape + 8, result);
            e.mem.set_u32(shape + 0x10, (index * 3 + part) as u32);
        }
    }
    w
}

fn camera(e: &mut Engine) -> u32 {
    let camera = storage(e, 0x100);
    for (index, value) in [
        1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 64.0, -16.0, 3.0, 1.0,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_f32(camera + 0x68 + 4 * index as u32, value);
    }
    for (index, value) in [-1.0, 1.0, 2.0, -2.0, 0.5, 800.0, 0.0]
        .into_iter()
        .enumerate()
    {
        e.mem.set_f32(camera + 0xdc + 4 * index as u32, value);
    }
    camera
}

fn frustum_double(e: &mut Engine, seen: Rc<RefCell<Vec<u32>>>) {
    e.register_double(TEST_FRUSTUM, move |e, a| {
        let part = e.mem.u32(a[0] + 0x10);
        seen.borrow_mut().push(part);
        (part % 2).into_ret()
    });
}

#[test]
fn culls_each_present_part_of_unsplit_chunks() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let recorded = Rc::clone(&seen);
    Diff::new(entry!(0x006f_a6d0, runs::cull_loaded_chunks(u32, u32)))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&draw::DRAW)
        .family(&multibound::MULTIBOUND)
        .family(&culling::CULLING)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, case| {
            culling_world(e, case.word(0), 0);
            frustum_double(e, Rc::clone(&recorded));
            let process = storage(e, 0x94);
            e.mem.set_u32(process + 0x90, case.word(1));
            vec![camera(e), process]
        })
        .run()
        .assert_same();
    assert_eq!(&*seen.borrow(), &[0, 1, 2, 10].repeat(12));
}

#[test]
fn culling_reads_the_later_nodes_and_list_link_when_needed() {
    let visited = Rc::new(RefCell::new([Vec::new(), Vec::new()]));
    let recorded = Rc::clone(&visited);
    Diff::new(entry!(0x006f_a6d0, runs::cull_loaded_chunks(u32, u32)))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&draw::DRAW)
        .family(&multibound::MULTIBOUND)
        .family(&culling::CULLING)
        .inputs(&[Input::Flag])
        .setup(move |e, case| {
            let w = culling_world(e, 1, 0);
            let chunk = w.chunks[0];
            let water = e.get(w.chunks[1], BGSTerrainChunk::water_node);
            let reflection = e.get(w.chunks[1], BGSTerrainChunk::reflected_water_node);
            let truncate = case.word(0) as usize;
            let recorded = Rc::clone(&recorded);
            e.register_double(TEST_FRUSTUM, move |e, words| {
                let part = e.mem.u32(words[0] + 0x10);
                recorded.borrow_mut()[truncate].push(part);
                if part == 0 {
                    e.set(chunk, BGSTerrainChunk::water_node, water);
                }
                if part == 4 && truncate != 0 {
                    e.set(chunk, BGSTerrainChunk::reflected_water_node, reflection);
                    e.mem.set_u32(CHUNKS_LOADED + 4, 0);
                }
                (part % 2).into_ret()
            });
            let process = storage(e, 0x94);
            e.mem.set_u32(process + 0x90, 0);
            vec![camera(e), process]
        })
        .run()
        .assert_same();
    let visited = visited.borrow();
    assert!(!visited[0].is_empty() && !visited[1].is_empty());
    assert_eq!(visited[0], [0, 4, 2, 10].repeat(visited[0].len() / 4));
    assert_eq!(visited[1], [0, 4, 5].repeat(visited[1].len() / 3));
}

#[test]
fn resets_each_present_part_even_on_split_chunks() {
    Diff::new(entry!(0x006f_a860, runs::reset_loaded_chunk_culling()))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            culling_world(e, case.word(0), 2);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn begins_the_culling_pass_with_a_camera_and_optional_root() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let recorded = Rc::clone(&seen);
    Diff::new(entry!(
        0x006f_d080,
        runs::begin_culling_pass(Ptr<BGSTerrainManager>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&culling::CULLING)
    .family(&draw::DRAW)
    .family(&multibound::MULTIBOUND)
    .family(&scene::SCENE)
    .ignore_calls(&[0x00a6_9990])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let w = culling_world(e, case.word(1), 0);
        frustum_double(e, Rc::clone(&recorded));
        if case.word(0) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        }
        vec![w.manager.addr(), camera(e)]
    })
    .run()
    .assert_same();
    assert_eq!(&*seen.borrow(), &[0, 1, 2, 10].repeat(6));
}

#[test]
fn ends_the_culling_pass_only_when_the_manager_has_a_root() {
    let visited = Rc::new(Cell::new(0));
    let recorded = Rc::clone(&visited);
    Diff::new(entry!(
        0x006f_d130,
        runs::end_culling_pass(Ptr<BGSTerrainManager>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let w = culling_world(e, case.word(1), 1);
        if case.word(0) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        }
        e.set_global(BLOCKS_LOADED, w.blocks[0].addr());
        let recorded = Rc::clone(&recorded);
        let populated = case.word(1) != 0;
        let expected = case.word(0) != 0;
        e.register_double(BYTE_AT_24, move |e, a| {
            assert!(expected);
            assert_eq!(a[0], w.blocks[0].addr());
            if populated {
                for (index, chunk) in w.chunks.iter().copied().enumerate() {
                    for field in [
                        BGSTerrainChunk::scene_node,
                        BGSTerrainChunk::water_node,
                        BGSTerrainChunk::reflected_water_node,
                    ] {
                        let node = e.get(chunk, field);
                        if !node.is_null() {
                            let bound = e.mem.u32(node.addr() + 0xac);
                            let shape = e.mem.u32(bound + 0xc);
                            assert_eq!(e.mem.u32(shape + 8), u32::from(index == 1));
                        }
                    }
                }
            }
            recorded.set(recorded.get() + 1);
            true.into_ret()
        });
        vec![w.manager.addr()]
    })
    .run()
    .assert_same();
    assert_eq!(visited.get(), 12);
}

#[test]
fn water_mode_switch_applies_to_present_chunks_before_storing_the_byte() {
    let setup = |e: &mut Engine, case: &Case| {
        let w = culling_world(e, case.word(0), 2);
        for chunk in w.chunks {
            e.set(chunk, BGSTerrainChunk::water, Ptr::NULL);
            e.set(chunk, BGSTerrainChunk::reflected_water, Ptr::NULL);
        }
        e.set_global(WATER_LOD_SWITCH, case.word(2) as u8);
        vec![case.word(1)]
    };
    Diff::new(entry!(0x006f_a920, runs::set_water_lod(u8)))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xff]), Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x006f_d1f0, runs::update_water_lod(u8)))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xff]), Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn visibility_passes_walk_empty_and_populated_lists() {
    let setup = |e: &mut Engine, case: &Case| {
        let w = World::new(e);
        if case.word(0) == 0 {
            e.mem.set_u64(CHUNKS_LOADED, 0);
        }
        e.set(w.children[0], BGSTerrainNode::persistent, 0);
        e.set(w.children[1], BGSTerrainNode::split, 1);
        e.set(w.chunks[2], BGSTerrainChunk::node, w.root);
        e.set(w.root, BGSTerrainNode::persistent, 1);
        e.set(w.root, BGSTerrainNode::split, 1);
        let min_level = e.get(w.manager, BGSTerrainManager::min_level);
        e.set(w.children[0], BGSTerrainNode::level, min_level);
        e.set(w.children[0], BGSTerrainNode::chunk, Ptr::NULL);
        if case.word(0) == 2 {
            e.set(w.root, BGSTerrainNode::base_x, 41);
        }
        vec![]
    };
    Diff::new(entry!(
        0x006f_b5d0,
        super::terrain_chunk::show_persistent_chunks()
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_b640,
        super::terrain_chunk::restore_geometry_visibility()
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&forms::FORMS)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(0x006f_d1a0, runs::select_persistent_chunks()))
        .family(&DISTANT_TERRAIN)
        .family(&ai::AI)
        .family(&forms::FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family(&scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x006f_d1b0, runs::restore_chunk_visibility()))
        .family(&DISTANT_TERRAIN)
        .family(&ai::AI)
        .family(&forms::FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family(&scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn terrain_flag_setter_and_wrappers_write_only_one_byte() {
    Diff::new(entry!(0x006f_d1d0, runs::set_terrain_flag(u8)))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 1, 0x80, 0xdead_beef])])
        .setup(|e, case| {
            e.map(0x011f_5b3c, 4);
            e.mem.set_u32(0x011f_5b3c, 0x6b6b_6b6b);
            case.words()
        })
        .run()
        .assert_same();
    let setup = |e: &mut Engine, _: &Case| {
        e.map(0x011f_5b3c, 4);
        e.mem.set_u32(0x011f_5b3c, 0x6b6b_6b6b);
        vec![]
    };
    Diff::new(entry!(0x006f_d1c0, runs::enable_terrain_flag()))
        .family(&DISTANT_TERRAIN)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x006f_d1e0, runs::disable_terrain_flag()))
        .family(&DISTANT_TERRAIN)
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn checks_current_world_lod_only_when_the_world_and_manager_exist() {
    Diff::new(entry!(0x006f_d150, runs::current_world_has_lod() -> bool))
        .family(&DISTANT_TERRAIN)
        .family(&game_update::GAME_UPDATE)
        .family(&multibound::MULTIBOUND)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w = World::new(e);
            let tes = e.global::<u32>(TES);
            let world = e.get(w.manager, BGSTerrainManager::world);
            match case.word(0) {
                0 => e.mem.set_u32(tes + 0x88, 0),
                1 => e.mem.set_u32(world.addr() + 0x3c, 0),
                2 => e.set(w.manager, BGSTerrainManager::has_lod, 0),
                _ => e.set(w.manager, BGSTerrainManager::has_lod, 0x80),
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn visits_the_payloads_of_the_managers_root() {
    Diff::new(entry!(
        0x006f_d060,
        runs::visit_root_payloads(Ptr<BGSTerrainManager>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        if case.word(0) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        }
        e.register(ATTACH_OBJECTS_AT_BLOCK_LEVEL, |e, a| {
            e.set_global(ACTIVE_MANAGER, a[0]);
            Ret::default()
        });
        vec![w.manager.addr()]
    })
    .run()
    .assert_same();
}
