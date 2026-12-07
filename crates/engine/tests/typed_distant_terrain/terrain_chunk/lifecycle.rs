use std::cell::Cell;
use std::rc::Rc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{layout::*, terrain_chunk, DISTANT_TERRAIN};
use engine_typed::{
    ai, ai_queries, animation, archives, cell_refs, crt, dispatch, forms, game_update, magic,
    multibound, pathing, scene, scripts,
};

use super::super::world::scene_object;
use super::{shape, storage, World};

const FIXTURE: u32 = 0x0301_6000;
const VIRTUAL: u32 = 0x0301_7000;

fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> Ptr {
    let at = storage(e, size);
    let vtable = storage(e, 0x1f8);
    e.mem.set_u32(at, vtable);
    e.mem.set_u32(at + 4, 9);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    Ptr::new(at)
}

fn task(e: &Engine, chunk: Ptr<BGSTerrainChunk>) -> Ptr<BGSTerrainChunkLoadTask> {
    e.get(chunk, BGSTerrainChunk::load_task)
}

fn install_loaded_result(e: &mut Engine, w: &World, mask: u32) -> Ptr<BGSTerrainChunkLoadTask> {
    let chunk = w.chunks[0];
    let task = task(e, chunk);
    e.set(chunk, BGSTerrainChunk::done_loading, 0);
    for (index, (src, dst)) in [
        (BGSTerrainChunkLoadTask::mesh, BGSTerrainChunk::mesh),
        (BGSTerrainChunkLoadTask::water, BGSTerrainChunk::water),
        (
            BGSTerrainChunkLoadTask::reflected_water,
            BGSTerrainChunk::reflected_water,
        ),
        (
            BGSTerrainChunkLoadTask::scene_node,
            BGSTerrainChunk::scene_node,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let fresh = if mask & (1 << index) == 0 {
            Ptr::NULL
        } else {
            shape(e)
        };
        let old = e.get(chunk, dst);
        e.set(task, src, if mask & 0x10 != 0 { old } else { fresh });
    }
    task
}

#[test]
fn loaded_results_replace_all_four_pointers_and_notify_the_manager() {
    let replaced = Rc::new(Cell::new([0; 3]));
    let seen = Rc::clone(&replaced);
    Diff::new(entry!(
        0x006f_a990,
        terrain_chunk::take_loaded_chunk(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 15, 16])])
    .setup(move |e, case| {
        let w = World::new(e);
        install_loaded_result(e, &w, case.word(0));
        let chunk = w.chunks[0];
        if case.word(0) == 15 {
            let outgoing = [
                BGSTerrainChunk::mesh,
                BGSTerrainChunk::water,
                BGSTerrainChunk::reflected_water,
            ]
            .map(|field| {
                let old = object(e, 0x80, &[(4, VIRTUAL + 0x30)]);
                e.mem.set_u32(old.addr() + 4, 1);
                e.set(chunk, field, old);
                old
            });
            let successors = [1, 2, 3].map(|index| task(e, w.chunks[index]));
            let seen = Rc::clone(&seen);
            e.register_double(VIRTUAL + 0x30, move |e, words| {
                let index = outgoing
                    .iter()
                    .position(|old| old.addr() == words[0])
                    .unwrap();
                e.set(chunk, BGSTerrainChunk::load_task, successors[index]);
                let mut counts = seen.get();
                counts[index] += 1;
                seen.set(counts);
                Ret::default()
            });
        }
        vec![chunk.addr()]
    })
    .run()
    .assert_same();
    assert!(replaced.get().into_iter().all(|count| count > 0));
}

#[test]
fn load_finish_names_present_parts_or_clears_canceled_results() {
    Diff::new(entry!(
        0x006f_c020,
        terrain_chunk::finish_chunk_load(Ptr<BGSTerrainChunkLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .family(&scene::SCENE)
    .inputs(&[
        Input::Of(&[0, 1, 3, 5, 7]),
        Input::Flag,
        Input::Of(&[1, 8, u32::MAX]),
    ])
    .setup(|e, case| {
        let w = World::new(e);
        let task = install_loaded_result(e, &w, case.word(0));
        e.set(task, BGSTerrainChunkLoadTask::canceled, case.word(1) as u8);
        e.set(task, BGSTerrainChunkLoadTask::level, case.word(2));
        e.register(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(0x0043_b1b0, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0043_81b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        e.register(0x00ec_623a, |e, a| {
            for (i, word) in a[1..].iter().enumerate() {
                e.mem.set_u32(a[0] + i as u32 * 4, *word);
            }
            24u32.into_ret()
        });
        e.register(0x00a5_b950, |e, a| {
            let name = e.mem.u32(a[1]);
            let bytes = e.mem.bytes(name, 24);
            e.mem.write(a[0] + 0x40, &bytes);
            Ret::default()
        });
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn io_load_handles_failed_streams_flat_objects_and_water_children() {
    Diff::new(entry!(
        0x006f_bd00,
        terrain_chunk::run_chunk_load(Ptr<BGSTerrainChunkLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2, 3, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, case| {
        let w = World::new(e);
        let task = task(e, w.chunks[0]);
        let mesh = shape(e);
        let water = object(e, 0x140, &[(0x18, VIRTUAL), (0x28, VIRTUAL + 4)]);
        let reflected = shape(e);
        e.register(VIRTUAL, |_, a| a[0].into_ret());
        e.register(VIRTUAL + 4, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
        e.mem.set_u32(
            water.addr() + 0x20,
            if case.word(3) == 0 { 0 } else { water.addr() },
        );
        e.mem.set_u32(
            water.addr() + 0xc8,
            if case.word(3) == 4 { 3 } else { case.word(3) },
        );
        e.mem
            .set_u8(water.addr() + 0xcd, u8::from(case.word(3) == 4));
        let nodes = [mesh, water, reflected, shape(e)];
        let count = case.word(1) as usize;
        let root = scene_object(e, &nodes[..count]);
        e.map(FIXTURE, 0x1000);
        e.mem.set_u32(
            FIXTURE,
            if case.word(0) == 2 {
                root.addr()
            } else {
                mesh.addr()
            },
        );
        e.mem.set_u32(FIXTURE + 4, water.addr());
        e.mem.set_u32(FIXTURE + 8, count as u32);
        e.mem.set_u8(FIXTURE + 0xc, u8::from(case.word(0) != 0));
        e.mem.set_u8(WATER_LOD_SETTING + 4, case.word(2) as u8);
        e.register(0x00c3_cff0, |_, _| 0x1700u32.into_ret());
        e.register(0x0043_cfd0, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            a[0].into_ret()
        });
        e.register(0x00c3_a8a0, |e, a| {
            assert_eq!(e.mem.u32(a[0]), 0x1234);
            assert_eq!(a[2], 0x1700);
            (e.mem.u8(FIXTURE + 0xc) != 0).into_ret()
        });
        e.register(0x0043_b200, |e, a| e.mem.u32(FIXTURE + 4 * a[1]).into_ret());
        e.register(0x0043_b1e0, |e, _| e.mem.u32(FIXTURE + 8).into_ret());
        e.register(0x0043_d090, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn archive_index_distinguishes_no_file_no_owner_and_found() {
    Diff::new(entry!(
        0x006f_c440,
        terrain_chunk::chunk_file_index(Ptr<BGSTerrainChunkLoadTask>) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai_queries::AI_QUERIES)
    .family(&archives::ARCHIVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 17, u32::MAX])])
    .setup(|e, case| {
        let w = World::new(e);
        let task = task(e, w.chunks[0]);
        e.map(0x011f_8000, 0x1000);
        let file = storage(e, 0x40);
        if case.word(0) >= 2 {
            let archive = storage(e, 0x1cc);
            let dirs = storage(e, 0x10);
            let list_node = storage(e, 8);
            e.mem.set_u32(0x011f_8160, list_node);
            e.mem.set_u32(list_node, archive);
            e.mem.set_u32(list_node + 4, 0);
            e.mem.set_u32(archive + 0x15c, 5);
            e.mem.set_u32(archive + 0x170, 1);
            e.mem.set_u16(archive + 0x180, case.word(0) as u16 - 1);
            e.mem.set_u32(archive + 0x184, dirs);
            e.mem.set_u32(archive + 0x1c8, case.word(1));
            e.mem.set_u32(dirs + 8, 2);
            e.mem.set_u32(dirs + 0xc, file);
        }
        e.mem.set_u32(
            task.addr() + 0x2c,
            if case.word(0) == 0 { 0 } else { file + 16 },
        );
        e.register(0x00fd_f05c, |_, _| Ret::default());
        e.register(0x00fd_f100, |_, _| Ret::default());
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

pub(super) fn put_lighting(e: &mut Engine, chunk: Ptr<BGSTerrainChunk>, class: u32) -> Ptr {
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    e.mem.set_u32(mesh.addr() + 0x24, 0);
    e.register(0x0043_8220, |_, _| 3u32.into_ret());
    if class == 0 {
        return Ptr::NULL;
    }
    let property = object(e, 0x100, &[(0x8c, VIRTUAL + 0x10)]);
    e.register(VIRTUAL + 0x10, |_, _| 3u32.into_ret());
    e.mem.set_u32(property.addr() + 0x1c, class);
    let list_node = storage(e, 0xc);
    e.mem.set_u32(list_node, 0);
    e.mem.set_u32(list_node + 8, property.addr());
    e.mem.set_u32(mesh.addr() + 0x24, list_node);
    e.register(0x0054_0540, |_, _| 0x1131u32.into_ret());
    e.register(0x0054_0570, |_, _| 0x2262u32.into_ret());
    property
}

#[test]
fn texture_lookup_checks_lighting_class_at_both_boundaries() {
    Diff::new(entry!(
        0x006f_abc0,
        terrain_chunk::texture(Ptr<BGSTerrainChunk>, u32) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&pathing::PATHING)
    .family(&forms::FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 7, 8, 9, 12, 13, u32::MAX]),
        Input::Of(&[0, 1, 0x80]),
    ])
    .setup(|e, case| {
        let w = World::new(e);
        let chunk = w.chunks[0];
        put_lighting(e, chunk, case.word(0));
        if case.word(0) == 1 {
            e.set(chunk, BGSTerrainChunk::mesh, Ptr::NULL);
        }
        e.register(0x005b_5e40, |_, _| Ret::default());
        vec![chunk.addr(), case.word(1)]
    })
    .run()
    .assert_same();
}

const PREPARE_DATA: u32 = 0x80;
const PREPARE_DATA_SIZE: u32 = 0x40;
const RENDERER_OBJECT: u32 = 0xc0;
const PRECACHED_MESH: u32 = 0x24;

fn renderer_object_data(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 0x14, a[1]);
    e.mem.set_u32(a[0] + 0x18, a[2]);
    0x5341u32.into_ret()
}

fn prepare_fixture(e: &mut Engine, chunk: Ptr<BGSTerrainChunk>) {
    let property = put_lighting(e, chunk, 9);
    let renderer = object(e, 0x100, &[(0x118, VIRTUAL + 0x14), (0xec, VIRTUAL + 0x18)]);
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    let geometry = storage(e, PREPARE_DATA_SIZE);
    e.mem.set_u32(mesh.addr() + PREPARE_DATA, geometry);
    e.mem
        .set_u32(mesh.addr() + RENDERER_OBJECT, renderer.addr());
    e.map(FIXTURE, 0x1000);
    e.mem.set_u32(FIXTURE, renderer.addr());
    e.register(0x0044_1130, |e, a| {
        e.mem.set_u32(a[0] + 0xe0, a[1] | (a[2] << 16));
        Ret::default()
    });
    e.register(0x00b5_7e30, |e, a| {
        e.mem.set_u32(a[0] + 0x88, 1);
        Ret::default()
    });
    e.register(0x0054_95f0, |e, a| {
        e.mem.u32(a[0] + PREPARE_DATA).into_ret()
    });
    for (address, offset) in [
        (0x0044_10d0, 0x10),
        (0x00a6_7050, 0x14),
        (0x0044_10f0, 0x18),
    ] {
        e.register_double(address, move |e, a| {
            e.mem.set_u32(a[0] + offset, a[1]);
            Ret::default()
        });
    }
    e.register(0x0043_c4b0, |e, _| e.mem.u32(FIXTURE).into_ret());
    e.register(VIRTUAL + 0x14, renderer_object_data);
    e.register(VIRTUAL + 0x18, |e, a| {
        e.mem.set_u32(a[0] + 0x1c, a[4]);
        e.mem.set_u32(a[0] + PRECACHED_MESH, a[1]);
        Ret::default()
    });
    e.register(0x00e7_4120, |e, a| {
        e.mem.set_u8(a[0] + 0x20, 1);
        Ret::default()
    });
    e.mem.set_u32(property.addr() + 0xf0, 0x4040_0000);
}

#[test]
fn prepares_a_mesh_once_with_its_lighting_property() {
    let swaps = Rc::new(Cell::new(0));
    let seen = swaps.clone();
    Diff::new(entry!(
        0x006f_b7e0,
        terrain_chunk::prepare(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, case| {
        let w = World::new(e);
        let chunk = w.chunks[0];
        prepare_fixture(e, chunk);
        e.set(
            chunk,
            BGSTerrainChunk::prepared,
            u8::from(case.word(0) == 0),
        );
        if case.word(0) == 1 {
            e.set(chunk, BGSTerrainChunk::mesh, Ptr::NULL);
        }
        if case.word(0) == 2 {
            let original = e.get(chunk, BGSTerrainChunk::mesh);
            let replacement = shape(e);
            let precached = shape(e);
            let renderer = e.mem.u32(original.addr() + RENDERER_OBJECT);
            let data = storage(e, PREPARE_DATA_SIZE);
            let precache_data = storage(e, PREPARE_DATA_SIZE);
            e.mem.set_u32(replacement.addr() + PREPARE_DATA, data);
            e.mem
                .set_u32(replacement.addr() + RENDERER_OBJECT, renderer);
            e.mem
                .set_u32(precached.addr() + PREPARE_DATA, precache_data);
            e.mem.set_u32(precached.addr() + RENDERER_OBJECT, renderer);
            e.register_double(0x00b5_7e30, move |e, words| {
                e.mem.set_u32(words[0] + 0x88, 1);
                e.set(chunk, BGSTerrainChunk::mesh, replacement);
                Ret::default()
            });
            let seen = seen.clone();
            e.register_double(VIRTUAL + 0x14, move |e, words| {
                let result = renderer_object_data(e, words);
                assert_eq!(words[1], replacement.addr());
                let prepared = e.mem.bytes(data, PREPARE_DATA_SIZE);
                e.mem.write(precache_data, &prepared);
                e.set(chunk, BGSTerrainChunk::mesh, precached);
                seen.set(seen.get() + 1);
                result
            });
        }
        vec![chunk.addr()]
    })
    .run()
    .assert_same();
    assert!(swaps.get() > 0);
}

fn water_fixture(e: &mut Engine, w: &World, shapes: u32, references: u32, nodes: u32) {
    let chunk = w.chunks[0];
    e.map(FIXTURE, 0x1000);
    let water_bound = object(e, 0xc0, &[(0xe8, VIRTUAL + 0x20)]);
    e.set(w.manager, BGSTerrainManager::water_root, water_bound);
    e.register(VIRTUAL + 0x20, |e, a| {
        e.mem.set_u32(a[0] + 0x74, a[1]);
        Ret::default()
    });
    e.register(VIRTUAL + 0x24, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(VIRTUAL + 0x28, |e, a| {
        e.mem.set_u32(a[0] + 0x44, a[1]);
        Ret::default()
    });
    for (index, (shape_field, node_field, reference_field)) in [
        (
            BGSTerrainChunk::water,
            BGSTerrainChunk::water_node,
            BGSTerrainChunk::water_reference,
        ),
        (
            BGSTerrainChunk::reflected_water,
            BGSTerrainChunk::reflected_water_node,
            BGSTerrainChunk::reflected_water_reference,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let bit = 1 << index;
        let old_node = e.get(chunk, node_field);
        if nodes & bit == 0 {
            e.set(chunk, node_field, Ptr::NULL);
        }
        let shape = if shapes & bit == 0 {
            Ptr::NULL
        } else {
            let shape = object(e, 0x100, &[(0x28, VIRTUAL + 0x24)]);
            e.mem.set_u32(
                shape.addr() + 0x40,
                if index == 0 { shape.addr() } else { 0 },
            );
            shape
        };
        e.set(chunk, shape_field, shape);
        let reference = if references & bit == 0 {
            Ptr::NULL
        } else {
            let child = object(e, 0x100, &[(0x14, VIRTUAL + 0x24)]);
            e.mem.set_u32(child.addr() + 0x40, old_node.addr());
            let root = scene_object(e, &[child]);
            let reference = object(e, 0x80, &[(0x10, VIRTUAL + 0x28), (0x1d0, VIRTUAL + 0x24)]);
            e.mem.set_u32(reference.addr() + 0x40, root.addr());
            reference
        };
        e.set(chunk, reference_field, reference);
        e.mem.set_u32(FIXTURE + 4 * index as u32, reference.addr());
    }
    e.register(0x004e_4c80, |e, a| {
        e.mem.set_u32(a[1] + 0x4c, a[4]);
        e.mem.set_u32(a[1] + 0x50, a[3]);
        e.mem.u32(FIXTURE + a[5] * 4).into_ret()
    });
    e.register(0x00a8_72d0, |e, a| {
        e.mem.set_u8(a[0] + 0x48, 1);
        Ret::default()
    });
    e.register(0x004e_5140, |e, a| {
        e.mem.set_u32(a[1] + 0x48, a[2]);
        e.mem.set_u32(a[1] + 0x4c, a[3]);
        Ret::default()
    });
}

fn water_inputs() -> [Input; 5] {
    [
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ]
}

#[test]
fn attaches_water_and_reflected_water_in_game_order() {
    Diff::new(entry!(
        0x006f_b170,
        terrain_chunk::attach_water(Ptr<BGSTerrainChunk>, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&water_inputs())
    .setup(|e, case| {
        let w = World::new(e);
        water_fixture(e, &w, case.word(0), case.word(1), case.word(2));
        e.set_global(WATER_LOD_SWITCH, case.word(3) as u8);
        let tes = e.global::<u32>(TES);
        e.mem.set_u32(tes + 0x64, 0x5330);
        let chunk = w.chunks[0];
        let water = e.get(chunk, BGSTerrainChunk::water);
        if !water.is_null() {
            let replacement = object(e, 0x100, &[(0x28, VIRTUAL + 0x24)]);
            e.mem.set_u32(replacement.addr() + 0x40, replacement.addr());
            e.register_double(VIRTUAL + 0x24, move |e, words| {
                if words[0] == water.addr() {
                    e.set(chunk, BGSTerrainChunk::water, replacement);
                }
                e.mem.u32(words[0] + 0x40).into_ret()
            });
        }
        vec![chunk.addr(), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn detaches_each_existing_water_reference_even_without_a_water_system() {
    let mut inputs = water_inputs().to_vec();
    inputs.push(Input::Flag);
    Diff::new(entry!(
        0x006f_b3d0,
        terrain_chunk::detach_water(Ptr<BGSTerrainChunk>, u8)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&multibound::MULTIBOUND)
    .inputs(&inputs)
    .setup(|e, case| {
        let w = World::new(e);
        water_fixture(e, &w, case.word(0), case.word(1), case.word(2));
        e.set_global(WATER_LOD_SWITCH, case.word(3) as u8);
        let tes = e.global::<u32>(TES);
        e.mem.set_u32(tes + 0x64, case.word(5) * 0x5330);
        let chunk = w.chunks[0];
        let reference = e.get(chunk, BGSTerrainChunk::water_reference);
        let replacement = object(e, 0x80, &[(0x10, VIRTUAL + 0x28)]);
        e.register_double(0x004e_5140, move |e, words| {
            e.mem.set_u32(words[1] + 0x48, words[2]);
            e.mem.set_u32(words[1] + 0x4c, words[3]);
            if words[1] == reference.addr() {
                e.set(chunk, BGSTerrainChunk::water_reference, replacement);
            }
            Ret::default()
        });
        vec![chunk.addr(), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn chunk_constructor_queues_a_load_with_sign_extended_cell_coordinates() {
    Diff::new(entry!(
        0x006f_a210,
        terrain_chunk::chunk_new(
            Ptr<BGSTerrainChunk>,
            Ptr<BGSTerrainNode>,
            u32,
            u32,
            u32,
        ) -> Ptr<BGSTerrainChunk>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&ai::AI)
    .family(&animation::ANIMATION)
    .family(&cell_refs::CELL_REFS)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family(&scene::SCENE)
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(&[0x8000, 0x7fff, 0xffff]),
        Input::Of(&[0xfffe, 17]),
    ])
    .setup(|e, case| {
        let w = World::new(e);
        let chunk = storage(e, BGSTerrainChunk::SIZE);
        e.register(0x0052_8cb0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(0x00c3_ce60, |e, a| {
            e.mem.set_u32(a[0] + 8, 3);
            e.mem.set_u32(a[0] + 0xc, 2);
            e.mem.set_u32(a[0] + 0x20, 0);
            a[0].into_ret()
        });
        e.register(0x00c3_cee0, |e, a| {
            e.mem.set_u32(a[0] + 0x28, e.mem.u8(a[1]).into());
            Ret::default()
        });
        e.register(0x00c3_cf60, |_, _| Ret::default());
        e.register(0x0040_6d00, |e, a| {
            if a[2] == 0x0106_e0c8 {
                e.mem.write(a[0], b"Data\\mesh");
            }
            9u32.into_ret()
        });
        e.register(0x00ec_623a, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            4u32.into_ret()
        });
        e.register(0x0043_cc60, |_, _| 3u32.into_ret());
        e.register(0x0044_36c0, |e, a| {
            let tag = e.mem.u32(a[1]);
            e.mem
                .set_u32(a[3] + if tag == 0x0106_e100 { 0x18 } else { 0x1c }, tag);
            Ret::default()
        });
        e.register(0x00c3_c930, |_, _| Ret::default());
        vec![chunk, w.children[0].addr(), 8, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn drops_loaded_and_loading_chunks_including_the_texture_purge() {
    Diff::new(entry!(
        0x006f_a420,
        terrain_chunk::chunk_drop(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        let w = World::new(e);
        let chunk = w.chunks[0];
        let parent = object(e, 0xb0, &[(0xe8, VIRTUAL + 0x2c)]);
        e.set_global(0x011d_86a8, parent.addr());
        e.register(VIRTUAL + 0x2c, |e, a| {
            e.mem.set_u32(a[0] + 0x74, a[1]);
            Ret::default()
        });
        match case.word(0) {
            0 => e.set(chunk, BGSTerrainChunk::scene_node, Ptr::NULL),
            1 => {}
            2 | 3 => e.set(chunk, BGSTerrainChunk::mesh, Ptr::NULL),
            _ => unreachable!(),
        }
        if case.word(0) == 3 {
            e.set(chunk, BGSTerrainChunk::load_task, Ptr::NULL);
        }
        let purge = storage(e, 8);
        e.mem.set_u8(purge + 6, case.word(1) as u8);
        e.set_global(0x011d_ea0c, purge);
        e.register(0x0044_ac40, |e, a| {
            e.mem.set_u8(a[1] + 0x58, 1);
            Ret::default()
        });
        e.register(0x00c4_5830, |e, a| {
            if a[0] != 0 {
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count - 1);
            }
            Ret::default()
        });
        e.register(0x00a6_1cd0, |e, _| {
            e.mem.set_u32(0x011d_ea08, 1);
            Ret::default()
        });
        vec![chunk.addr()]
    })
    .run()
    .assert_same();
}

fn attach_fixture(e: &mut Engine, w: &World, water_bounds: Rc<Cell<usize>>) {
    let chunk = w.chunks[0];
    let parent = object(e, 0xb0, &[(0xdc, VIRTUAL + 0x30), (0xa4, VIRTUAL + 0x34)]);
    e.mem.set_u32(parent.addr() + 0x18, 0);
    e.set_global(0x011d_86a8, parent.addr());
    e.register(VIRTUAL + 0x30, |e, a| {
        e.mem.set_u32(a[0] + 0x70, a[1]);
        assert_eq!(a[2], 1);
        Ret::default()
    });
    e.register(VIRTUAL + 0x34, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 0x74, value);
        Ret::default()
    });
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    e.mem.set_u32(mesh.addr() + 0x18, 0);
    let vtable = e.mem.u32(mesh.addr());
    e.mem.set_u32(vtable + 0xa4, VIRTUAL + 0x34);
    e.mem.set_u32(vtable + 0xb0, VIRTUAL + 0x38);
    e.register(VIRTUAL + 0x38, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0);
        e.mem.set_u32(a[0] + 0x78, 1);
        Ret::default()
    });
    e.map(0x011f_4000, 0x2000);
    e.register(0x00fd_f1d0, |_, _| 0x1234u32.into_ret());
    e.register(0x00aa_4060, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    let scene = e.get(chunk, BGSTerrainChunk::scene_node);
    let bound = storage(e, 0x10);
    let shape = storage(e, 0x24);
    e.mem.set_u32(scene.addr() + 0xac, bound);
    e.mem.set_u32(bound + 0xc, shape);
    for (index, word) in [5.0, -11.0, 23.0, 16.0, 27.0, 39.0].into_iter().enumerate() {
        e.mem.set_f32(shape + 0xc + 4 * index as u32, word);
    }
    let aabb_vtable = storage(e, 0xc0);
    e.mem.set_u32(aabb_vtable + 0xb8, VIRTUAL + 0x3c);
    e.map(FIXTURE, 0x1000);
    e.mem.set_u32(FIXTURE + 0x30, aabb_vtable);
    e.register(0x00c3_7ec0, |e, a| {
        let vtable = e.mem.u32(FIXTURE + 0x30);
        e.mem.set_u32(a[0], vtable);
        a[0].into_ret()
    });
    e.register_double(0x0045_36e0, move |_, _| {
        water_bounds.set(water_bounds.get() + 1);
        (9.0 + 2f64.powi(-20)).into_ret()
    });
    for (address, offset) in [(VIRTUAL + 0x3c, 0xc), (0x0043_9680, 0x18)] {
        e.register_double(address, move |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0] + offset, &bytes);
            Ret::default()
        });
    }
    e.register(0x00c4_6970, |e, a| {
        e.mem.set_u32(a[0] + 4, 1);
        a[0].into_ret()
    });
    e.register(0x00c3_5e00, |_, a| a[0].into_ret());
    e.register(0x004a_ddc0, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register(0x0043_9920, |e, a| {
        e.mem.set_u32(a[0] + 0xac, a[1]);
        Ret::default()
    });
}

#[test]
fn attaches_the_loaded_chunk_and_builds_two_distinct_water_bounds() {
    let water_bounds = Rc::new(Cell::new(0));
    let seen = Rc::clone(&water_bounds);
    Diff::new(entry!(
        0x006f_acb0,
        terrain_chunk::attach(Ptr<BGSTerrainChunk>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .family(&animation::ANIMATION)
    .family(&cell_refs::CELL_REFS)
    .family(&scene::SCENE)
    .family(&dispatch::DISPATCH)
    .family(&game_update::GAME_UPDATE)
    .family(&multibound::MULTIBOUND)
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(move |e, case| {
        let w = World::new(e);
        let chunk = w.chunks[0];
        attach_fixture(e, &w, Rc::clone(&seen));
        prepare_fixture(e, chunk);
        e.set(chunk, BGSTerrainChunk::prepared, case.word(2) as u8);
        match case.word(0) {
            0 => e.set(chunk, BGSTerrainChunk::done_loading, 0),
            1 => e.set(chunk, BGSTerrainChunk::attached, 0x80),
            2 => e.set(chunk, BGSTerrainChunk::scene_node, Ptr::NULL),
            _ => {}
        }
        e.set(
            w.children[0],
            BGSTerrainNode::persistent,
            u8::from(case.word(1) > 0),
        );
        e.set(
            w.children[0],
            BGSTerrainNode::split,
            u8::from(case.word(1) > 1),
        );
        vec![chunk.addr()]
    })
    .run()
    .assert_same();
    assert_eq!(water_bounds.get(), 72);
}
