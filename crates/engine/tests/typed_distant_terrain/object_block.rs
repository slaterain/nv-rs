use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{
    layout::{BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask},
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
