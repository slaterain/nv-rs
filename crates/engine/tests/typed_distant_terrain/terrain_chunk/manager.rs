use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::distant_terrain::{layout::*, runs, terrain_manager, DISTANT_TERRAIN};
use engine_typed::{
    ai, animation, cell_refs, crt, dispatch, facegen, forms, game_update, pathing, scene,
};

use super::super::world::{crt_thread, scene_object, TREE_ID};
use super::lifecycle::put_lighting;
use super::{storage, World};
use crate::world::free_allocation;
use crate::world::{MEMORY_MANAGER_ALLOCATE, MEMORY_MANAGER_FREE};
use engine_typed::distant_terrain::calls::{
    ARRAY_REMOVE_AT, ARRAY_SET_AT, ARRAY_SET_SIZE, BS_FILE_READ, CLEAR_NODE_EFFECTS,
    DESTROY_ELEMENTS, FILE_FINDER_GET_FILE, INIT_DISTANT_TEXTURE_BLENDING, LOADED_GRID_WORLD_RECT,
    NI_OPERATOR_NEW, POINTER_ARRAY_CONSTRUCT, POINTER_ARRAY_DESTRUCT, SCENE_GRAPH_FINISH,
    SET_VIEWPORT_CENTER_AND_EXTENTS,
};

const CHILD_ARRAY_CONSTRUCT: u32 = 0x004a_ff00;
const NET_CONSTRUCT: u32 = 0x00a5_c200;

/// The format of the settings file's path.
const SETTINGS_PATH: u32 = 0x0106_e310;
const FIXTURE: u32 = 0x0301_8000;
/// The file finder (`011f81dc`) and its `Exist` (`00afe0d0`).
const FILE_FINDER: u32 = 0x011f_81dc;
const FINDER_EXIST: u32 = 0x00af_e0d0;
const DELETE_SETTINGS_FILE: u32 = 0x0301_9000;
const ATTACH_ROOT: u32 = 0x0301_9004;
const TREE_POSITION: u32 = 0x0301_9008;
const TREE_QUEUE_VTABLE: u32 = 0x0301_0600;

fn settings_reader(e: &mut Engine, file: u32, mode: u32) {
    e.mem.set_u32(file + 0x150, 0);
    e.mem.set_u32(file + 0x154, mode);
    e.register(BS_FILE_READ, |e, a| {
        let index = e.mem.u32(a[0] + 0x150);
        let mode = e.mem.u32(a[0] + 0x154);
        let word = [
            8,
            16,
            if mode == 4 { 16 } else { 8 },
            0xfff8,
            0xfff0,
            7,
            0xffff,
            8,
        ][index as usize];
        if a[2] == 2 {
            e.mem.set_u16(a[1], word as u16);
        } else {
            assert_eq!(a[2], 4);
            e.mem.set_u32(a[1], word);
        }
        e.mem.set_u32(a[0] + 0x150, index + 1);
        (0x1234 + a[2]).into_ret()
    });
}

#[test]
fn settings_reads_report_the_count_and_write_only_the_requested_width() {
    let setup = |e: &mut Engine, case: &Case| {
        let file = storage(e, 0x158);
        let out = storage(e, 8);
        settings_reader(e, file, 0);
        e.mem.set_u32(file + 0x150, case.word(0));
        vec![file, out]
    };
    Diff::new(entry!(0x006f_c920, terrain_manager::read_settings_short(Ptr, Ptr) -> Ptr))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 3, 5, 6, 7])])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x006f_c950, terrain_manager::read_settings_word(Ptr, Ptr) -> Ptr))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 3, 5, 6, 7])])
        .setup(setup)
        .run()
        .assert_same();
}

fn install_array_services(e: &mut Engine) {
    e.register(POINTER_ARRAY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], TREE_QUEUE_VTABLE);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        a[0].into_ret()
    });
    e.register(POINTER_ARRAY_DESTRUCT, |e, a| {
        let data = e.mem.u32(a[0] + 4);
        if data != 0 {
            e.mem.free(data);
            e.mem.set_u32(a[0] + 4, 0);
        }
        Ret::default()
    });
    e.register(DESTROY_ELEMENTS, |_, _| Ret::default());
    e.register(ARRAY_SET_SIZE, |e, a| {
        let data = storage(e, 4 * a[1]);
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, a[1]);
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register(ARRAY_SET_AT, |e, a| {
        let data = e.mem.u32(a[0] + 4);
        let word = e.mem.u32(a[2]);
        e.mem.set_u32(data + 4 * a[1], word);
        Ret::default()
    });
    e.register(ARRAY_REMOVE_AT, |e, a| {
        let count = e.mem.u32(a[0] + 8);
        let data = e.mem.u32(a[0] + 4);
        for i in a[1]..count - a[2] {
            let from = e.mem.u32(data + 4 * (i + a[2]));
            e.mem.set_u32(data + 4 * i, from);
        }
        e.mem.set_u32(a[0] + 8, count - a[2]);
        Ret::default()
    });
}

fn file_fixture(e: &mut Engine, mode: u32) {
    let file = storage(e, 0x158);
    let vtable = storage(e, 4);
    e.mem.set_u32(vtable, DELETE_SETTINGS_FILE);
    e.mem.set_u32(file, vtable);
    settings_reader(e, file, mode);
    e.map(FIXTURE, 0x1000);
    e.mem.set_u32(FIXTURE, mode);
    e.mem.set_u32(FIXTURE + 4, file);
    e.register(DELETE_SETTINGS_FILE, |e, a| {
        e.mem.set_u32(a[0] + 0x14c, a[1]);
        Ret::default()
    });
    crt_thread(e, &[(SETTINGS_PATH, b"settings %x")]);
    // `FileFinder::Exist` (the game update family's) runs: the finder's own `Exist` stands in.
    let finder = storage(e, 4);
    e.map(FILE_FINDER, 4);
    e.set_global(FILE_FINDER, finder);
    e.register(FINDER_EXIST, |e, a| {
        assert!(e.mem.cstr(a[1]).starts_with(b"settings "));
        (e.mem.u32(FIXTURE) != 0).into_ret()
    });
    e.register(FILE_FINDER_GET_FILE, |e, _| {
        if e.mem.u32(FIXTURE) == 1 {
            0u32.into_ret()
        } else {
            e.mem.u32(FIXTURE + 4).into_ret()
        }
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        if a[1] == 0x60 && e.mem.u32(FIXTURE) == 2 {
            0u32.into_ret()
        } else {
            storage(e, a[1]).into_ret()
        }
    });
}

#[test]
fn manager_loads_settings_and_creates_only_the_missing_roots() {
    Diff::new(entry!(
        0x006f_c490,
        terrain_manager::manager_new(Ptr<BGSTerrainManager>, Ptr) -> Ptr<BGSTerrainManager>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&game_update::GAME_UPDATE)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&animation::ANIMATION)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family(&facegen::FACEGEN)
    .family(&scene::SCENE)
    .translation_calls_plainly(&[0x0040_19d0])
    .ignore_calls(&[0x00ec_6054])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = World::new(e);
        let world = e.get(w.manager, BGSTerrainManager::world);
        install_array_services(e);
        file_fixture(e, case.word(0));
        e.map(0x011f_426c, 12);
        let parent = scene_object(e, &[]);
        let water = scene_object(e, &[]);
        let parent_vtable = e.mem.u32(parent.addr());
        e.mem
            .set_u32(parent_vtable + SLOT_ATTACH_CHILD, ATTACH_ROOT);
        e.mem.set_u32(parent.addr() + 0x18, water.addr());
        let tes = e.global::<u32>(TES);
        e.mem.set_u32(
            tes + 0x10,
            if case.word(1) == 0 { 0 } else { parent.addr() },
        );
        e.mem.set_u32(tes + 0x14, water.addr());
        if case.word(1) == 1 {
            e.set_global(0x011d_86a8, parent.addr());
        }
        if case.word(1) == 3 {
            e.register(NI_OPERATOR_NEW, |_, _| 0u32.into_ret());
        }
        e.register(ATTACH_ROOT, |e, a| {
            assert_eq!(a[2], 1);
            let first = e.mem.u32(a[0] + 0x80);
            e.mem
                .set_u32(a[0] + if first == 0x6b6b_6b6b { 0x80 } else { 0x84 }, a[1]);
            Ret::default()
        });
        let manager = Ptr::new(storage(e, BGSTerrainManager::SIZE));
        let next_lod = scene_object(e, &[]);
        let next_parent = scene_object(e, &[]);
        e.mem.set_u32(next_lod.addr() + 0x18, next_parent.addr());
        e.register_double(SCENE_GRAPH_FINISH, move |e, a| {
            e.mem.set_u32(a[0] + 0x78, a[1]);
            if a[0] == parent.addr() {
                e.set(manager, BGSTerrainManager::lod_root, next_lod);
            }
            Ret::default()
        });
        e.register(NET_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register(CHILD_ARRAY_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, a[1]);
            e.mem.set_u16(a[0] + 0xe, a[2] as u16);
            a[0].into_ret()
        });
        vec![manager.addr(), world.addr()]
    })
    .run()
    .assert_same();
}

fn leaf_root(e: &mut Engine, w: &World) -> Ptr<BGSTerrainNode> {
    let root = w.root;
    for offset in [0, 4, 8, 12] {
        e.mem
            .set_u32(root.addr() + BGSTerrainNode::children.off + offset, 0);
    }
    e.set(root, BGSTerrainNode::chunk, Ptr::NULL);
    e.set(root, BGSTerrainNode::object_block, Ptr::NULL);
    e.set(root, BGSTerrainNode::tree_block, Ptr::NULL);
    e.set(root, BGSTerrainNode::has_geometry, 0);
    e.set(root, BGSTerrainNode::level, 8);
    root
}

#[test]
fn deletes_the_terrain_subtree_and_respects_the_delete_flag() {
    Diff::new(entry!(
        0x006f_ca40,
        terrain_manager::delete_root(Ptr<BGSTerrainNode>, u32) -> Ptr<BGSTerrainNode>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::draw_f::DRAW_F)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        let root = leaf_root(e, &w);
        e.register(MEMORY_MANAGER_FREE, free_allocation);
        if case.word(1) != 0 {
            let child = w.children[2];
            e.mem
                .set_u32(root.addr() + BGSTerrainNode::children.off + 8, child.addr());
            e.set(child, BGSTerrainNode::has_geometry, 0);
            e.set(child, BGSTerrainNode::object_block, Ptr::NULL);
            e.set(child, BGSTerrainNode::tree_block, Ptr::NULL);
        }
        vec![root.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn drops_roots_and_the_tree_queue_from_a_manager() {
    Diff::new(entry!(
        0x006f_c980,
        terrain_manager::manager_drop(Ptr<BGSTerrainManager>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::draw_f::DRAW_F)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&scene::SCENE)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        leaf_root(e, &w);
        install_array_services(e);
        e.register(MEMORY_MANAGER_FREE, free_allocation);
        if case.word(0) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        }
        if case.word(1) == 0 {
            e.set(w.manager, BGSTerrainManager::water_root, Ptr::NULL);
        }
        vec![w.manager.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn runs_root_operations_only_when_a_root_is_present() {
    let setup = |e: &mut Engine, case: &Case| {
        let w = World::new(e);
        leaf_root(e, &w);
        if case.word(0) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        }
        vec![w.manager.addr()]
    };
    Diff::new(entry!(
        0x006f_ca70,
        terrain_manager::update_root_members(Ptr<BGSTerrainManager>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_ce00,
        terrain_manager::unload_root(Ptr<BGSTerrainManager>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn reads_the_count_of_loaded_tree_blocks() {
    Diff::new(entry!(0x006f_cda0, terrain_manager::loaded_tree_block_count() -> u32))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 1, 0x100, u32::MAX])])
        .setup(|e, case| {
            e.map(TREE_BLOCK_COUNT, 4);
            e.set_global(TREE_BLOCK_COUNT, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

fn lookup_fixture(e: &mut Engine, mode: u32) -> (World, u32) {
    let w = World::new(e);
    let point = match mode {
        0 => {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
            w.children[3].addr() + BGSTerrainNode::center.off
        }
        1 => {
            let point = storage(e, 12);
            e.mem.set_f32(point, 400_000.0);
            e.mem.set_f32(point + 4, -530_000.0);
            e.mem.set_f32(point + 8, 20.0);
            point
        }
        _ => w.children[3].addr() + BGSTerrainNode::center.off,
    };
    (w, point)
}

#[test]
fn finds_chunks_and_trees_by_position_in_the_subtree() {
    let setup = |e: &mut Engine, case: &Case| {
        let (w, point) = lookup_fixture(e, case.word(0));
        vec![w.manager.addr(), point]
    };
    Diff::new(entry!(
        0x006f_ceb0,
        terrain_manager::chunk_at(Ptr<BGSTerrainManager>, u32) -> Ptr<BGSTerrainChunk>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_cef0,
        terrain_manager::tree_block(Ptr<BGSTerrainManager>, u32) -> Ptr<BGSDistantTreeBlock>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn manager_texture_getters_select_the_correct_map_of_the_chunk() {
    let setup = |e: &mut Engine, case: &Case| {
        let (w, point) = lookup_fixture(e, case.word(0));
        put_lighting(e, w.chunks[3], 8);
        vec![w.manager.addr(), point]
    };
    Diff::new(entry!(
        0x006f_ce30,
        terrain_manager::diffuse_texture(Ptr<BGSTerrainManager>, u32) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_ce70,
        terrain_manager::normal_texture(Ptr<BGSTerrainManager>, u32) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(setup)
    .run()
    .assert_same();
}

fn tree_reference(e: &mut Engine, id: u32, position: u32) -> u32 {
    let form = storage(e, 0x20);
    let file = storage(e, 0x3f4);
    let vtable = storage(e, 0x1f8);
    e.mem.set_u32(vtable + SLOT_POSITION, TREE_POSITION);
    e.register(TREE_POSITION, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, id);
    e.mem.set_u32(form + 0x10, file);
    e.mem.set_u32(form + 0x14, 0);
    e.mem.set_u32(form + 0x18, position);
    e.mem.set_u64(file + 0x3ec, 0);
    form
}

#[test]
fn manager_hides_owned_trees_and_can_queue_unowned_ones() {
    Diff::new(entry!(
        0x006f_cfa0,
        terrain_manager::hide_tree(Ptr<BGSTerrainManager>, u32, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&forms::FORMS)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .ignore_calls(&[0x0046_0140, 0x0046_4df0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let (w, position) = lookup_fixture(e, case.word(0));
        let form = tree_reference(e, TREE_ID + case.word(1), position);
        vec![w.manager.addr(), form, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_shows_an_owned_tree_again() {
    Diff::new(entry!(
        0x006f_d010,
        runs::show_tree(Ptr<BGSTerrainManager>, Ptr)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&forms::FORMS)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .ignore_calls(&[0x0046_0140, 0x0046_4df0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let (w, position) = lookup_fixture(e, case.word(0));
        let form = tree_reference(e, TREE_ID + case.word(1), position);
        let map = w.trees[3].at(BGSDistantTreeBlock::instances);
        let buckets = e.get(map, TreeMap::buckets);
        let entry = Ptr::new(
            e.mem
                .u32(buckets.addr() + 4 * (TREE_ID % e.get(map, TreeMap::bucket_count))),
        );
        let instance = Ptr::new(e.get(entry, TreeMapItem::value));
        e.set(instance, TreeInstance::hidden, 1);
        vec![w.manager.addr(), form]
    })
    .run()
    .assert_same();
}

fn queue_items(e: &mut Engine, manager: Ptr<BGSTerrainManager>, items: &[u32]) {
    let queue = manager.at(BGSTerrainManager::trees_queued_to_hide);
    let data = e.get(queue, SimpleArray::data);
    for (index, item) in items.iter().copied().enumerate() {
        e.mem.set_u32(data + 4 * index as u32, item);
    }
    e.set(queue, SimpleArray::size, items.len() as u32);
}

#[test]
fn removes_adjacent_and_separated_duplicate_trees_from_the_queue() {
    Diff::new(entry!(
        0x006f_cf30,
        terrain_manager::release_tree(Ptr<BGSTerrainManager>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[1, 2, 3, 4])])
    .setup(|e, case| {
        let w = World::new(e);
        install_array_services(e);
        if case.word(0) != 0 {
            queue_items(e, w.manager, &[1, 2, 2, 1, 3, 2]);
        }
        vec![w.manager.addr(), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn updates_morph_parameters_only_with_terrain_enabled_and_a_root() {
    Diff::new(entry!(
        0x006f_cdb0,
        terrain_manager::update_morph_parameters(Ptr<BGSTerrainManager>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&game_update::GAME_UPDATE)
    .ignore_calls(&[0x00ec_6054])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        e.set_global(TERRAIN_UPDATE_ENABLED, case.word(0) as u8);
        e.mem.set_u8(UPDATE_TERRAIN_SETTING + 4, case.word(1) as u8);
        if case.word(2) == 0 {
            e.set(w.manager, BGSTerrainManager::root, Ptr::NULL);
        } else {
            e.set(w.manager, BGSTerrainManager::root, w.children[0]);
        }
        vec![
            w.manager.addr(),
            w.children[0].addr() + BGSTerrainNode::center.off,
        ]
    })
    .run()
    .assert_same();
}

fn update_fixture(e: &mut Engine, w: &World, active: u32, root: bool) {
    let node = leaf_root(e, w);
    e.set(
        w.manager,
        BGSTerrainManager::root,
        if root { node } else { Ptr::NULL },
    );
    e.set(w.manager, BGSTerrainManager::min_level, 8);
    e.set(w.manager, BGSTerrainManager::block_level, 16);
    e.set(w.manager, BGSTerrainManager::needs_immediate_update, 0x80);
    let other = Ptr::new(storage(e, BGSTerrainManager::SIZE));
    e.set(other, BGSTerrainManager::root, Ptr::NULL);
    e.set_global(
        ACTIVE_MANAGER,
        [0, w.manager.addr(), other.addr(), other.addr()][active as usize],
    );
    if active == 3 {
        let texture_node = scene_object(e, &[]);
        e.set_global(0x011d_86bc, texture_node.addr());
    }
    e.register(CLEAR_NODE_EFFECTS, |e, a| {
        e.mem.set_u8(a[0] + 0x7c, 1);
        Ret::default()
    });
    e.register(LOADED_GRID_WORLD_RECT, |e, a| {
        e.mem.write(a[1], &[0x31, 0x62, 0x17, 0x28].repeat(4));
        Ret::default()
    });
    e.register(SET_VIEWPORT_CENTER_AND_EXTENTS, |e, a| {
        let words = e.mem.bytes(a[0], 16);
        e.mem.write(FIXTURE, &words);
        Ret::default()
    });
    e.register(INIT_DISTANT_TEXTURE_BLENDING, |e, a| {
        e.mem.set_u32(a[0] + 0x20, 1);
        Ret::default()
    });
    e.map(FIXTURE, 0x1000);
    install_array_services(e);
    e.set(node, BGSTerrainNode::tree_block, w.trees[0]);
    e.set(w.trees[0], BGSDistantTreeBlock::loaded, 0);
}

#[test]
fn manager_update_gates_calls_switches_active_managers_and_keeps_unowned_trees() {
    Diff::new(entry!(
        0x006f_ca90,
        terrain_manager::update(Ptr<BGSTerrainManager>, Ptr, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::draw_f::DRAW_F)
    .family(&ai::AI)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&forms::FORMS)
    .ignore_calls(&[0x0046_0140, 0x0046_4df0, 0x00ec_6054])
    .family(&game_update::GAME_UPDATE)
    .family(&pathing::PATHING)
    .family(&scene::SCENE)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 2, 4, 8, 14]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .max_cases(192)
    .setup(|e, case| {
        let w = World::new(e);
        update_fixture(e, &w, case.word(1), case.word(0) != 2);
        e.set_global(TERRAIN_UPDATE_ENABLED, u8::from(case.word(0) != 0));
        e.mem
            .set_u8(UPDATE_TERRAIN_SETTING + 4, u8::from(case.word(0) != 1));
        e.mem
            .set_u8(UPDATE_OBJECTS_SETTING + 4, u8::from(case.word(3) != 0));
        e.mem
            .set_u8(UPDATE_TREES_SETTING + 4, u8::from(case.word(3) != 1));
        e.set_global(TREE_BLOCK_COUNT, u32::from(case.word(3) != 2));
        let position = w.root.addr() + BGSTerrainNode::center.off;
        if case.word(0) == 4 {
            let replacement = w.children[3];
            e.set(replacement, BGSTerrainNode::level, 4);
            e.register_double(INIT_DISTANT_TEXTURE_BLENDING, move |e, words| {
                e.mem.set_u32(words[0] + 0x20, 1);
                e.set(w.manager, BGSTerrainManager::root, replacement);
                Ret::default()
            });
        }
        if case.word(0) >= 3 && case.word(3) >= 3 {
            let owned = tree_reference(e, TREE_ID, position);
            let far = storage(e, 12);
            e.mem.set_f32(far, 1_000_000.0);
            e.mem.set_f32(far + 4, -1_000_000.0);
            let first = tree_reference(e, TREE_ID + 1, far);
            let second = tree_reference(e, TREE_ID + 2, far);
            let refs = if case.word(3) == 3 {
                vec![owned]
            } else {
                vec![first, owned, second]
            };
            queue_items(e, w.manager, &refs);
            if case.word(3) == 4 {
                let replacement = tree_reference(e, TREE_ID + 3, far);
                let queue = w.manager.at(BGSTerrainManager::trees_queued_to_hide);
                e.register_double(TREE_POSITION, move |e, words| {
                    if words[0] == first {
                        let data = e.get(queue, SimpleArray::data);
                        e.mem.set_u32(data, replacement);
                    }
                    e.mem.u32(words[0] + 0x18).into_ret()
                });
            }
        }
        vec![w.manager.addr(), position, case.word(2)]
    })
    .run()
    .assert_same();
}
