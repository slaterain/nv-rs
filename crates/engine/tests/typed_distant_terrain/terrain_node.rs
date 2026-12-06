use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{
    layout::{BGSTerrainChunk, BGSTerrainManager, BGSTerrainNode, ACTIVE_MANAGER},
    terrain_node, DISTANT_TERRAIN,
};

use super::world::World;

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
