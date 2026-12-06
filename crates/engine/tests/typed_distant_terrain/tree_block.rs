use std::{cell::Cell, rc::Rc};

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{
    layout::{
        BGSDistantTreeBlock, SimpleArray, TREE_ATLAS_TEXTURE, TREE_SHADER_TEXTURE,
        TREE_SHARED_ALPHA, TREE_SHARED_STENCIL, TREE_TYPES,
    },
    tree_block, DISTANT_TERRAIN,
};
use engine_typed::{dispatch, pathing, scene};

use super::world::{append_word, decrement, shape, World, APPEND_WORD, TREE_ID};

#[test]
fn replaces_the_shader_texture() {
    Diff::new(entry!(0x006f_7a60, tree_block::set_shader_texture(u32)))
        .family(&DISTANT_TERRAIN)
        .family(&scene::SCENE)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            World::new(e);
            let old = shape(e);
            e.set_global(TREE_SHADER_TEXTURE, old.addr());
            let texture = match case.word(0) {
                0 => 0,
                1 => old.addr(),
                _ => shape(e).addr(),
            };
            vec![texture]
        })
        .run()
        .assert_same();
}

#[test]
fn releases_static_geometry_and_textures() {
    let releases = Rc::new(Cell::new([0, 0]));
    let seen = releases.clone();
    Diff::new(entry!(0x006f_83f0, tree_block::release_static_data()))
        .family(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family(&pathing::PATHING)
        .family(&scene::SCENE)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(move |e, case| {
            World::new(e);
            for address in [
                TREE_SHARED_STENCIL,
                TREE_SHARED_ALPHA,
                TREE_ATLAS_TEXTURE,
                TREE_SHADER_TEXTURE,
            ] {
                let object = shape(e);
                e.set_global(address, object.addr());
            }
            if case.word(0) == 0 {
                e.set(Ptr::new(TREE_TYPES), SimpleArray::size, 0);
            }
            let seed = case.word(0) as usize;
            let seen = seen.clone();
            e.register_double(0x00fd_f1c4, move |e, a| {
                let mut counts = seen.get();
                counts[seed] += 1;
                seen.set(counts);
                decrement(e, a)
            });
            vec![]
        })
        .run()
        .assert_same();
    let [without_types, with_types] = releases.get();
    assert!(without_types > 0 && with_types > without_types);
}

#[test]
fn hides_existing_instances_and_queues_missing_ones() {
    let queued = Rc::new(Cell::new(0));
    let seen = queued.clone();
    Diff::new(entry!(
        0x006f_9230,
        tree_block::hide_instance(Ptr<BGSDistantTreeBlock>, u32, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(&[TREE_ID, TREE_ID + 7]),
        Input::Of(&[1, 0, 0x100]),
    ])
    .setup(move |e, case| {
        let block = World::new(e).trees[0];
        let id = case.word(0);
        let queue = case.word(1);
        let seen = seen.clone();
        e.register_double(APPEND_WORD, move |e, a| {
            assert_ne!(id, TREE_ID);
            assert_ne!(queue as u8, 0);
            assert_eq!(
                a[0],
                block.addr() + BGSDistantTreeBlock::trees_queued_to_hide.off
            );
            assert_eq!(e.mem.u32(a[1]), id);
            seen.set(seen.get() + 1);
            append_word(e, a)
        });
        vec![block.addr(), id, queue]
    })
    .run()
    .assert_same();
    assert!(queued.get() > 0);
}

#[test]
fn shows_only_existing_instances() {
    Diff::new(entry!(
        0x006f_92a0,
        tree_block::show_instance(Ptr<BGSDistantTreeBlock>, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[TREE_ID, TREE_ID + 7])])
    .setup(|e, case| vec![World::new(e).trees[0].addr(), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn clears_tree_types_with_or_without_freeing_the_buffer() {
    Diff::new(entry!(
        0x006f_9c70,
        tree_block::clear_tree_types(Ptr<SimpleArray>, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .inputs(&[Input::Flag, Input::Of(&[1, 0, 0x100])])
    .setup(|e, case| {
        World::new(e);
        if case.word(0) == 0 {
            e.set(Ptr::new(TREE_TYPES), SimpleArray::data, 0);
        }
        vec![TREE_TYPES, case.word(1)]
    })
    .run()
    .assert_same();
}
