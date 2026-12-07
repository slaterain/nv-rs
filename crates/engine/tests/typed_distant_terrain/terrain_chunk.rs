use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{
    layout::{
        BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask, BGSTerrainChunk, BGSTerrainNode,
        SimpleArray, TREE_TYPES,
    },
    runs, terrain_chunk, DISTANT_TERRAIN,
};
use engine_typed::{ai, dispatch, pathing, scene};

use super::world::{shape, storage, World};
use engine_typed::distant_terrain::layout::SLOT_POSITION;

#[test]
fn reads_the_persistent_node_byte() {
    Diff::new(entry!(
        0x006f_b150,
        terrain_chunk::node_is_persistent(Ptr<BGSTerrainNode>) -> u8
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0xfe])])
    .setup(|e, case| {
        let node = World::new(e).children[0];
        e.set(node, BGSTerrainNode::persistent, case.word(0) as u8);
        vec![node.addr()]
    })
    .run()
    .assert_same();
}

fn geometry(e: &mut Engine, mask: u32, flags: u32) -> Vec<u32> {
    let chunk = World::new(e).chunks[0];
    for (index, field) in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::reflected_water,
    ]
    .into_iter()
    .enumerate()
    {
        if mask & (1 << index) == 0 {
            e.set(chunk, field, Ptr::NULL);
        } else {
            let mesh = e.get(chunk, field);
            e.mem.set_u32(mesh.addr() + 0x30, flags | (4 << index));
        }
    }
    vec![chunk.addr()]
}

#[test]
fn hides_each_present_geometry() {
    Diff::new(entry!(
        0x006f_b6e0,
        terrain_chunk::hide_geometry(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 7])])
    .setup(|e, case| geometry(e, case.word(0), 0x20))
    .run()
    .assert_same();
}

#[test]
fn shows_each_present_geometry() {
    Diff::new(entry!(
        0x006f_b760,
        terrain_chunk::show_geometry(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 7])])
    .setup(|e, case| geometry(e, case.word(0), 0x21))
    .run()
    .assert_same();
}

#[test]
fn writes_lighting_weights_in_order() {
    Diff::new(entry!(
        0x006f_b940,
        terrain_chunk::set_blend_weights(Ptr, f32, f32, f32)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        let chunk = World::new(e).chunks[0];
        let property = e.get(chunk, BGSTerrainChunk::lighting_property);
        vec![
            property.addr(),
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn reads_segments_or_returns_one() {
    Diff::new(entry!(0x006f_bfe0, terrain_chunk::num_segments(Ptr) -> u32))
        .family(&DISTANT_TERRAIN)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let chunk = World::new(e).chunks[0];
            let mesh = e.get(chunk, BGSTerrainChunk::mesh);
            e.mem.set_u8(mesh.addr() + 0xcd, case.word(0) as u8);
            vec![mesh.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn drops_tree_types_through_the_real_array_clear() {
    Diff::new(entry!(
        0x006f_a160,
        runs::drop_tree_type_array(Ptr<SimpleArray>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        World::new(e);
        let array = Ptr::new(TREE_TYPES);
        e.set(array, SimpleArray::vtable, 0xdead_beef);
        if case.word(0) == 0 {
            e.set(array, SimpleArray::data, 0);
        }
        vec![TREE_TYPES]
    })
    .run()
    .assert_same();
}

#[test]
fn copies_the_object_tasks_mesh() {
    Diff::new(entry!(
        0x006f_aa30,
        runs::copy_loaded_mesh(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> Ptr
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
            1 => e.get(task, BGSDistantObjectBlockLoadTask::mesh).addr(),
            _ => shape(e).addr(),
        };
        e.mem.set_u32(out, previous);
        vec![task.addr(), out]
    })
    .run()
    .assert_same();
}

#[test]
fn morphs_only_a_chunk_with_a_mesh_and_property() {
    Diff::new(entry!(
        0x006f_aa90,
        runs::set_morph_factor(Ptr<BGSTerrainChunk>, f32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32])
    .setup(|e, case| {
        let chunk = World::new(e).chunks[0];
        match case.word(0) {
            0 => e.set(chunk, BGSTerrainChunk::mesh, Ptr::NULL),
            1 => e.set(chunk, BGSTerrainChunk::lighting_property, Ptr::NULL),
            _ => {}
        }
        vec![chunk.addr(), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn chunk_finish_takes_task_results_from_the_object_block_copy_routine() {
    use engine_typed::distant_terrain::layout::{BGSTerrainChunkLoadTask, BGSTerrainManager};

    let mut e = Engine::new();
    let world = World::new(&mut e);
    let chunk = world.chunks[1];
    let load = e.get(chunk, BGSTerrainChunk::load_task);
    let new_water = e.get(load, BGSTerrainChunkLoadTask::water);
    e.set(chunk, BGSTerrainChunk::water, Ptr::NULL);
    e.set(chunk, BGSTerrainChunk::done_loading, 0);
    e.call_log = Some(Vec::new());
    e.call(0x006f_a990, &args![chunk]);

    assert_eq!(e.get(chunk, BGSTerrainChunk::water), new_water);
    assert_eq!(e.get(chunk, BGSTerrainChunk::done_loading), 1);
    assert!(e.get(chunk, BGSTerrainChunk::load_task).is_null());
    assert_eq!(
        e.get(world.manager, BGSTerrainManager::needs_immediate_update),
        1
    );
    assert!(e.call_log.take().unwrap().contains(&(
        0x006f_6250,
        vec![load.addr(), chunk.addr() + BGSTerrainChunk::water.off],
    )));
}

#[test]
fn manager_hides_a_tree_in_the_fourth_child() {
    use engine_typed::distant_terrain::layout::{
        BGSDistantTreeBlock, TreeInstance, TreeMap, TreeMapItem,
    };

    use super::world::TREE_ID;

    let mut e = Engine::new();
    let world = World::new(&mut e);
    let form = storage(&mut e, 0x18);
    let file = storage(&mut e, 0x3f4);
    let vtable = 0x0301_3000;
    let position_getter = 0x0301_4000;
    let position = world.children[3].addr() + BGSTerrainNode::center.off;
    e.put_vtable(vtable, &[0; 0x7e]);
    e.mem.set_u32(vtable + SLOT_POSITION, position_getter);
    e.register_double(position_getter, move |_, _| position.into_ret());
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, TREE_ID);
    e.mem.set_u32(form + 0x10, file);
    e.mem.set_u32(form + 0x14, 0);
    e.mem.write(file + 0x3ec, &[0; 8]);

    let trees = world.trees[3];
    let map = trees.at(BGSDistantTreeBlock::instances);
    let buckets = e.get(map, TreeMap::buckets);
    let bucket = TREE_ID % e.get(map, TreeMap::bucket_count);
    let item = Ptr::new(e.mem.u32(buckets.addr() + 4 * bucket));
    let instance = Ptr::new(e.get(item, TreeMapItem::value));
    assert_ne!(e.get(instance, TreeInstance::hidden), 1);

    e.call_log = Some(Vec::new());
    e.call(0x006f_cfa0, &args![world.manager, form, 1u32]);
    assert_eq!(e.get(instance, TreeInstance::hidden), 1);
    let calls = e.call_log.take().unwrap();
    assert!(calls.contains(&(0x006f_ed30, vec![world.root.addr(), position])));
    assert!(calls.contains(&(0x006f_9230, vec![trees.addr(), TREE_ID, 1])));
    assert!(!calls
        .iter()
        .any(|&(address, _)| address == super::world::APPEND_WORD));
}

#[path = "terrain_chunk/runs.rs"]
mod runs_tests;

#[path = "terrain_chunk/loading.rs"]
mod loading;

#[path = "terrain_chunk/lifecycle.rs"]
mod lifecycle;

#[path = "terrain_chunk/manager.rs"]
mod manager;
