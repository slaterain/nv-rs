use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::distant_terrain::{layout::*, runs, terrain_chunk, DISTANT_TERRAIN};
use engine_typed::{ai, animation, dispatch, pathing, scene};

use super::{shape, storage, World};
use crate::world::free_allocation;
use crate::world::slot_index;
use crate::world::MEMORY_MANAGER_FREE;
use engine_typed::distant_terrain::calls::{
    MODEL_LOADER_QUEUE_TEXTURE, QUEUED_FILE_CANCEL, QUEUED_FILE_CHECK_FINISHED,
    QUEUED_FILE_ENTRY_CONSTRUCT, QUEUED_FILE_ENTRY_DESTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
    QUEUED_FILE_ENTRY_SET_FILE_NAME, SPRINTF, SPRINTF_S, TASK_PRIORITY,
};

const WORLD_NAME: u32 = 0x0301_3014;
const FINISHED_TASK: u32 = 0x0301_3018;
const VTABLE: u32 = 0x0301_4000;

fn task(e: &Engine, world: &World) -> Ptr<BGSTerrainChunkLoadTask> {
    e.get(world.chunks[0], BGSTerrainChunk::load_task)
}

fn finish_checks(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>, dependencies: u32, left: u32) {
    let list = storage(e, 0x14);
    e.mem.set_u32(list + 8, 2);
    e.mem.set_u32(list + 0x10, dependencies);
    e.mem.set_u32(this.addr() + 0x20, list);
    e.mem.set_u32(this.addr() + 0xc, left);
    let manager = storage(e, 0x14);
    let mut slots = [0; 0x13];
    slots[slot_index(SLOT_TASK_MANAGER_QUEUE)] = FINISHED_TASK;
    e.put_vtable(VTABLE, &slots);
    e.mem.set_u32(manager, VTABLE);
    e.set_global(TASK_MANAGER, manager);
    e.register(FINISHED_TASK, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register(QUEUED_FILE_CHECK_FINISHED, |e, a| {
        e.mem.set_u32(a[0] + 0x18, 0x5531);
        Ret::default()
    });
}

#[test]
fn check_finished_waits_for_dependencies_and_queueing() {
    Diff::new(entry!(0x006f_7140, terrain_chunk::check_finished(Ptr)))
        .family(&DISTANT_TERRAIN)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            let w = World::new(e);
            let task = task(e, &w);
            e.set(
                task,
                BGSTerrainChunkLoadTask::finished_queuing,
                case.word(0) as u8,
            );
            finish_checks(e, task, case.word(1), case.word(2));
            vec![task.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn adds_the_chunk_to_the_end_of_the_loaded_list() {
    Diff::new(entry!(
        0x006f_a670,
        terrain_chunk::add_loaded_chunk(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        if case.word(0) == 0 {
            e.mem.set_u64(CHUNKS_LOADED, 0);
        }
        vec![w.chunks[3].addr()]
    })
    .run()
    .assert_same();
}

fn formatters(e: &mut Engine) -> Ptr {
    let world = storage(e, 0x10);
    e.mem.set_u32(world, VTABLE + 0x200);
    e.mem.set_u32(world + 4, 0);
    e.map(VTABLE + 0x200, 0x140);
    e.mem.set_u32(VTABLE + 0x330, WORLD_NAME);
    e.register(WORLD_NAME, |e, a| {
        let n = e.mem.u32(a[0] + 4) + 1;
        e.mem.set_u32(a[0] + 4, n);
        (0x1234 + n).into_ret()
    });
    e.register(SPRINTF_S, |e, a| write_format_words(e, a[0], &a[2..]));
    e.register(SPRINTF, |e, a| write_format_words(e, a[0], &a[1..]));
    Ptr::new(world)
}

fn write_format_words(e: &mut Engine, buffer: u32, words: &[u32]) -> Ret {
    for (index, word) in words.iter().enumerate() {
        e.mem.set_u32(buffer + index as u32 * 4, *word);
    }
    (words.len() as u32 * 4).into_ret()
}

#[test]
fn formats_paths_with_the_second_name_first_and_signed_coordinates() {
    let setup = |e: &mut Engine, case: &Case| {
        let buffer = storage(e, 0x104);
        let world = formatters(e);
        vec![buffer, world.addr(), 8, case.word(0), case.word(1)]
    };
    Diff::new(entry!(
        0x006f_aad0,
        terrain_chunk::mesh_path(Ptr, Ptr, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[
        Input::Of(&[0x7fff, 0x8000, 0xffff]),
        Input::Of(&[0, 1, 0xfffc]),
    ])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_ab20,
        terrain_chunk::diffuse_path(Ptr, Ptr, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[
        Input::Of(&[0x7fff, 0x8000, 0xffff]),
        Input::Of(&[0, 1, 0xfffc]),
    ])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_ab70,
        terrain_chunk::normal_map_path(Ptr, Ptr, u32, u16, u16)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[
        Input::Of(&[0x7fff, 0x8000, 0xffff]),
        Input::Of(&[0, 1, 0xfffc]),
    ])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn copies_loaded_reflected_water_and_scene_as_smart_pointers() {
    let setup = |e: &mut Engine, case: &Case| {
        let w = World::new(e);
        let task = task(e, &w);
        let out = storage(e, 4);
        let water = e.get(task, BGSTerrainChunkLoadTask::reflected_water);
        let scene = e.get(task, BGSTerrainChunkLoadTask::scene_node);
        let old = match case.word(0) {
            0 => Ptr::NULL,
            1 => shape(e),
            2 => water,
            _ => scene,
        };
        e.mem.set_u32(out, old.addr());
        if case.word(0) == 1 {
            e.set(task, BGSTerrainChunkLoadTask::reflected_water, Ptr::NULL);
        }
        if case.word(0) == 2 {
            e.set(task, BGSTerrainChunkLoadTask::scene_node, Ptr::NULL);
        }
        vec![task.addr(), out]
    };
    Diff::new(entry!(
        0x006f_aa50,
        runs::copy_loaded_reflected_water(Ptr<BGSTerrainChunkLoadTask>, Ptr) -> Ptr
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_aa70,
        runs::copy_loaded_scene(Ptr<BGSTerrainChunkLoadTask>, Ptr) -> Ptr
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn load_task_constructor_names_the_entry_without_the_data_prefix() {
    Diff::new(entry!(
        0x006f_b980,
        terrain_chunk::load_task_new(
            Ptr<BGSTerrainChunkLoadTask>,
            Ptr<BGSTerrainChunk>,
            Ptr,
            u32,
            u32,
            u32,
        ) -> Ptr<BGSTerrainChunkLoadTask>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0xffff_8000, 0x4242_7fff]),
        Input::Of(&[0x8888_0013, 0xffff_fffa]),
    ])
    .setup(|e, case| {
        let w = World::new(e);
        let world = formatters(e);
        let task = storage(e, BGSTerrainChunkLoadTask::SIZE);
        e.register(QUEUED_FILE_ENTRY_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            a[0].into_ret()
        });
        e.register(QUEUED_FILE_ENTRY_SET_FILE_NAME, |e, a| {
            let named = e.mem.u32(a[1]);
            e.mem.set_u32(a[0] + 0x28, named);
            Ret::default()
        });
        e.register(QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            Ret::default()
        });
        vec![
            task,
            w.chunks[0].addr(),
            world.addr(),
            case.word(0),
            case.word(1),
            8,
        ]
    })
    .run()
    .assert_same();
}

fn drop_fixture(e: &mut Engine, mask: u32) -> Ptr<BGSTerrainChunkLoadTask> {
    let w = World::new(e);
    let task = task(e, &w);
    for (index, field) in [
        BGSTerrainChunkLoadTask::mesh,
        BGSTerrainChunkLoadTask::water,
        BGSTerrainChunkLoadTask::reflected_water,
        BGSTerrainChunkLoadTask::scene_node,
    ]
    .into_iter()
    .enumerate()
    {
        if mask & (1 << index) == 0 {
            e.set(task, field, Ptr::NULL);
        }
    }
    e.register(QUEUED_FILE_ENTRY_DESTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0107_8840);
        Ret::default()
    });
    e.register(MEMORY_MANAGER_FREE, free_allocation);
    task
}

#[test]
fn load_task_drop_releases_each_held_object() {
    Diff::new(entry!(
        0x006f_bb10,
        terrain_chunk::load_task_drop(Ptr<BGSTerrainChunkLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 15])])
    .setup(|e, case| vec![drop_fixture(e, case.word(0)).addr()])
    .run()
    .assert_same();
}

#[test]
fn deleting_load_task_destructor_frees_it_only_with_the_low_bit() {
    Diff::new(entry!(
        0x006f_bae0,
        terrain_chunk::load_task_delete(
            Ptr<BGSTerrainChunkLoadTask>,
            u32,
        ) -> Ptr<BGSTerrainChunkLoadTask>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::draw_f::DRAW_F)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x8000_0000])])
    .setup(|e, case| vec![drop_fixture(e, 15).addr(), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn queue_load_submits_diffuse_and_normal_maps_before_checking_completion() {
    Diff::new(entry!(
        0x006f_bbd0,
        terrain_chunk::queue_chunk_load(Ptr<BGSTerrainChunkLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        let task = task(e, &w);
        let world = formatters(e);
        let replacement = formatters(e);
        e.mem.set_u32(replacement.addr() + 4, 17);
        finish_checks(e, task, case.word(0), case.word(1));
        e.set(task, BGSTerrainChunkLoadTask::world, world);
        e.set(task, BGSTerrainChunkLoadTask::finished_queuing, 0);
        let loader = storage(e, 0x2c);
        e.mem.set_u32(loader, 0);
        e.set_global(MODEL_LOADER, loader);
        e.register(TASK_PRIORITY, |_, _| 3u32.into_ret());
        e.register_double(MODEL_LOADER_QUEUE_TEXTURE, move |e, a| {
            let n = e.mem.u32(a[0]);
            assert!(n < 2);
            assert_eq!(e.mem.u8(a[3] + 0x30), 0);
            assert_eq!(a[2], 3);
            let words = e.mem.bytes(a[1], 20);
            e.mem.write(a[0] + 4 + 20 * n, &words);
            e.mem.set_u32(a[0], n + 1);
            if n == 0 {
                e.set(task, BGSTerrainChunkLoadTask::world, replacement);
                e.set(task, BGSTerrainChunkLoadTask::level, 16);
                e.set(task, BGSTerrainChunkLoadTask::x, 13);
                e.set(task, BGSTerrainChunkLoadTask::y, -17i32 as u32);
            }
            Ret::default()
        });
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn cancel_records_the_flag_before_forwarding_both_words() {
    Diff::new(entry!(
        0x006f_bcd0,
        terrain_chunk::cancel_chunk_load(Ptr<BGSTerrainChunkLoadTask>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 0x80, 1]), Input::Of(&[0, 0x100, u32::MAX])])
    .setup(|e, case| {
        let w = World::new(e);
        let task = task(e, &w);
        e.set(task, BGSTerrainChunkLoadTask::canceled, case.word(0) as u8);
        e.register(QUEUED_FILE_CANCEL, |e, a| {
            assert_eq!(e.mem.u8(a[0] + 0x58), 1);
            e.mem.set_u32(a[0] + 0x18, a[1]);
            e.mem.set_u32(a[0] + 0x1c, a[2]);
            Ret::default()
        });
        vec![task.addr(), case.word(1), 0x61]
    })
    .run()
    .assert_same();
}

#[test]
fn describes_the_load_with_full_coordinates_and_level() {
    Diff::new(entry!(
        0x006f_c400,
        terrain_chunk::describe_chunk_load(Ptr<BGSTerrainChunkLoadTask>, Ptr, u32) -> bool
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0x10, 0x2c, 0x104])])
    .setup(|e, case| {
        let w = World::new(e);
        let task = task(e, &w);
        let buffer = storage(e, 0x104);
        e.register(SPRINTF_S, |e, a| write_format_words(e, a[0], &a[1..]));
        vec![task.addr(), buffer, case.word(0)]
    })
    .run()
    .assert_same();
}
