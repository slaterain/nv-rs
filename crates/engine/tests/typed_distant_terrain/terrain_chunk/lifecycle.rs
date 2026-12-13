use std::cell::Cell;
use std::rc::Rc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::distant_terrain::{layout::*, terrain_chunk, DISTANT_TERRAIN};
use engine_typed::{
    ai, ai_queries, animation, archives, cell_refs, crt, dispatch, forms, game_update, magic,
    multibound, pathing, scene, scripts,
};

use super::super::world::{crt_thread, scene_object, DIFFUSE_PATH, NORMAL_MAP_PATH};
use super::{shape, storage, World};
use crate::world::free_allocation;
use crate::world::{GET_CURRENT_THREAD_ID, MEMORY_MANAGER_FREE};
use crate::world::{
    SLOT_APPLY_PROPERTIES, SLOT_DELETE_THIS, SLOT_PROPERTY_KIND, SLOT_UPDATE_DOWNWARD,
};
use engine_typed::distant_terrain::calls::{
    ADD_DISTANT_WATER, BS_SHADER_PROPERTY_SET_FLAG, BS_STREAM_DESTRUCT, BS_STREAM_LOAD,
    DEFER_RELEASE, FIXED_STRING_CONSTRUCT, FIXED_STRING_C_STR, FIXED_STRING_DESTRUCT,
    GEOMETRY_DATA_SET_BYTE_38, GEOMETRY_DATA_SET_BYTE_39, GEOMETRY_GET_DATA,
    GEOMETRY_SET_CONSISTENCY, LIGHTING_DIFFUSE_TEXTURE, LIGHTING_NORMAL_MAP,
    MODEL_LOADER_QUEUE_TEXTURE, MULTI_BOUND_NODE_CONSTRUCT, MULTI_BOUND_SET_DATA,
    MULTI_BOUND_SET_SHAPE, NI_OBJECT_NET_SET_NAME, PRINT_WARNING, QUEUED_FILE_CHECK_FINISHED,
    QUEUED_FILE_ENTRY_CONSTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, QUEUED_FILE_ENTRY_GET_FILE,
    QUEUED_FILE_ENTRY_SET_FILE_NAME, REMOVE_DISTANT_WATER, RENDERER, RENDERER_AFTER_QUEUE,
    ROOT_SET_LOCAL_TRANSLATE, SHADER_MANAGER_PREPARE_OBJECT, SHADER_PROPERTY_TYPE,
    SHAPE_ENABLE_ALL_SEGMENTS, SPRINTF, SPRINTF_S, STREAM_CONSTRUCT, STREAM_ROOT,
    STREAM_ROOT_COUNT, TASK_MANAGER_CANCEL_TASK, TASK_POINTER_CONSTRUCT, TASK_PRIORITY,
    TEXTURE_PALETTE_PURGE_UNUSED, WORLD_SPACE_WATER_HEIGHT,
};

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const FIXTURE: u32 = 0x0301_6000;
const WATER_AS_GEOMETRY: u32 = 0x0301_7000;
const WATER_AS_SEGMENTED_TRI_SHAPE: u32 = 0x0301_7004;
const LIGHTING_KIND: u32 = 0x0301_7010;
const GET_RENDERER_DATA: u32 = 0x0301_7014;
const PRECACHE_MESH: u32 = 0x0301_7018;
const DETACH_WATER_BOUND: u32 = 0x0301_7020;
const WATER_OBJECT: u32 = 0x0301_7024;
const DELETE_WATER_REFERENCE: u32 = 0x0301_7028;
const DETACH_LAND_NODE: u32 = 0x0301_702c;
const ATTACH_LAND_NODE: u32 = 0x0301_7030;
const UPDATE_LAND_NODE: u32 = 0x0301_7034;
const APPLY_LAND_PROPERTIES: u32 = 0x0301_7038;
const SET_WATER_BOUND_CENTER: u32 = 0x0301_703c;
const DELETE_OLD_RESULT: u32 = 0x0301_7030;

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
                let old = object(e, 0x80, &[(SLOT_DELETE_THIS, DELETE_OLD_RESULT)]);
                e.mem.set_u32(old.addr() + 4, 1);
                e.set(chunk, field, old);
                old
            });
            let successors = [1, 2, 3].map(|index| task(e, w.chunks[index]));
            let seen = Rc::clone(&seen);
            e.register_double(DELETE_OLD_RESULT, move |e, words| {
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
        e.register(FIXED_STRING_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(FIXED_STRING_C_STR, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(FIXED_STRING_DESTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        e.register(SPRINTF, |e, a| {
            for (i, word) in a[1..].iter().enumerate() {
                e.mem.set_u32(a[0] + i as u32 * 4, *word);
            }
            24u32.into_ret()
        });
        e.register(NI_OBJECT_NET_SET_NAME, |e, a| {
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
        let water = object(
            e,
            0x140,
            &[
                (SLOT_AS_GEOMETRY, WATER_AS_GEOMETRY),
                (SLOT_AS_SEGMENTED_TRI_SHAPE, WATER_AS_SEGMENTED_TRI_SHAPE),
            ],
        );
        let reflected = shape(e);
        e.register(WATER_AS_GEOMETRY, |_, a| a[0].into_ret());
        e.register(WATER_AS_SEGMENTED_TRI_SHAPE, |e, a| {
            e.mem.u32(a[0] + 0x20).into_ret()
        });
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
        e.register(QUEUED_FILE_ENTRY_GET_FILE, |_, _| 0x1700u32.into_ret());
        e.register(STREAM_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            a[0].into_ret()
        });
        e.register(BS_STREAM_LOAD, |e, a| {
            assert_eq!(e.mem.u32(a[0]), 0x1234);
            assert_eq!(a[2], 0x1700);
            (e.mem.u8(FIXTURE + 0xc) != 0).into_ret()
        });
        e.register(STREAM_ROOT, |e, a| e.mem.u32(FIXTURE + 4 * a[1]).into_ret());
        e.register(STREAM_ROOT_COUNT, |e, _| e.mem.u32(FIXTURE + 8).into_ret());
        e.register(BS_STREAM_DESTRUCT, |e, a| {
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
        e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        vec![task.addr()]
    })
    .run()
    .assert_same();
}

pub(super) fn put_lighting(e: &mut Engine, chunk: Ptr<BGSTerrainChunk>, class: u32) -> Ptr {
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    e.mem.set_u32(mesh.addr() + 0x24, 0);
    e.register(SHADER_PROPERTY_TYPE, |_, _| 3u32.into_ret());
    if class == 0 {
        return Ptr::NULL;
    }
    let property = object(e, 0x100, &[(SLOT_PROPERTY_KIND, LIGHTING_KIND)]);
    e.register(LIGHTING_KIND, |_, _| 3u32.into_ret());
    e.mem.set_u32(property.addr() + 0x1c, class);
    let list_node = storage(e, 0xc);
    e.mem.set_u32(list_node, 0);
    e.mem.set_u32(list_node + 8, property.addr());
    e.mem.set_u32(mesh.addr() + 0x24, list_node);
    e.register(LIGHTING_DIFFUSE_TEXTURE, |_, _| 0x1131u32.into_ret());
    e.register(LIGHTING_NORMAL_MAP, |_, _| 0x2262u32.into_ret());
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
        e.register(PRINT_WARNING, |_, _| Ret::default());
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
    let renderer = object(
        e,
        0x100,
        &[
            (SLOT_SHADER_OWNER_DATA, GET_RENDERER_DATA),
            (SLOT_PRECACHE_MESH, PRECACHE_MESH),
        ],
    );
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    let geometry = storage(e, PREPARE_DATA_SIZE);
    e.mem.set_u32(mesh.addr() + PREPARE_DATA, geometry);
    e.mem
        .set_u32(mesh.addr() + RENDERER_OBJECT, renderer.addr());
    e.map(FIXTURE, 0x1000);
    e.mem.set_u32(FIXTURE, renderer.addr());
    e.register(BS_SHADER_PROPERTY_SET_FLAG, |e, a| {
        e.mem.set_u32(a[0] + 0xe0, a[1] | (a[2] << 16));
        Ret::default()
    });
    e.register(SHADER_MANAGER_PREPARE_OBJECT, |e, a| {
        e.mem.set_u32(a[0] + 0x88, 1);
        Ret::default()
    });
    e.register(GEOMETRY_GET_DATA, |e, a| {
        e.mem.u32(a[0] + PREPARE_DATA).into_ret()
    });
    for (address, offset) in [
        (GEOMETRY_DATA_SET_BYTE_38, 0x10),
        (GEOMETRY_SET_CONSISTENCY, 0x14),
        (GEOMETRY_DATA_SET_BYTE_39, 0x18),
    ] {
        e.register_double(address, move |e, a| {
            e.mem.set_u32(a[0] + offset, a[1]);
            Ret::default()
        });
    }
    e.register(RENDERER, |e, _| e.mem.u32(FIXTURE).into_ret());
    e.register(GET_RENDERER_DATA, renderer_object_data);
    e.register(PRECACHE_MESH, |e, a| {
        e.mem.set_u32(a[0] + 0x1c, a[4]);
        e.mem.set_u32(a[0] + PRECACHED_MESH, a[1]);
        Ret::default()
    });
    e.register(RENDERER_AFTER_QUEUE, |e, a| {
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
            e.register_double(SHADER_MANAGER_PREPARE_OBJECT, move |e, words| {
                e.mem.set_u32(words[0] + 0x88, 1);
                e.set(chunk, BGSTerrainChunk::mesh, replacement);
                Ret::default()
            });
            let seen = seen.clone();
            e.register_double(GET_RENDERER_DATA, move |e, words| {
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
    let water_bound = object(e, 0xc0, &[(SLOT_DETACH_CHILD, DETACH_WATER_BOUND)]);
    e.set(w.manager, BGSTerrainManager::water_root, water_bound);
    e.register(DETACH_WATER_BOUND, |e, a| {
        e.mem.set_u32(a[0] + 0x74, a[1]);
        Ret::default()
    });
    e.register(WATER_OBJECT, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(DELETE_WATER_REFERENCE, |e, a| {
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
            let shape = object(e, 0x100, &[(SLOT_AS_SEGMENTED_TRI_SHAPE, WATER_OBJECT)]);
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
            let child = object(e, 0x100, &[(SLOT_WATER_CHILD_OBJECT, WATER_OBJECT)]);
            e.mem.set_u32(child.addr() + 0x40, old_node.addr());
            let root = scene_object(e, &[child]);
            let reference = object(
                e,
                0x80,
                &[
                    (SLOT_DELETE_WATER_REFERENCE, DELETE_WATER_REFERENCE),
                    (SLOT_GET_3D, WATER_OBJECT),
                ],
            );
            e.mem.set_u32(reference.addr() + 0x40, root.addr());
            reference
        };
        e.set(chunk, reference_field, reference);
        e.mem.set_u32(FIXTURE + 4 * index as u32, reference.addr());
    }
    e.register(ADD_DISTANT_WATER, |e, a| {
        e.mem.set_u32(a[1] + 0x4c, a[4]);
        e.mem.set_u32(a[1] + 0x50, a[3]);
        e.mem.u32(FIXTURE + a[5] * 4).into_ret()
    });
    e.register(SHAPE_ENABLE_ALL_SEGMENTS, |e, a| {
        e.mem.set_u8(a[0] + 0x48, 1);
        Ret::default()
    });
    e.register(REMOVE_DISTANT_WATER, |e, a| {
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
            let replacement = object(e, 0x100, &[(SLOT_AS_SEGMENTED_TRI_SHAPE, WATER_OBJECT)]);
            e.mem.set_u32(replacement.addr() + 0x40, replacement.addr());
            e.register_double(WATER_OBJECT, move |e, words| {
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
        let replacement = object(
            e,
            0x80,
            &[(SLOT_DELETE_WATER_REFERENCE, DELETE_WATER_REFERENCE)],
        );
        e.register_double(REMOVE_DISTANT_WATER, move |e, words| {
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
        e.register(TASK_POINTER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(QUEUED_FILE_ENTRY_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 8, 3);
            e.mem.set_u32(a[0] + 0xc, 2);
            e.mem.set_u32(a[0] + 0x20, 0);
            a[0].into_ret()
        });
        e.register(QUEUED_FILE_ENTRY_SET_FILE_NAME, |e, a| {
            e.mem.set_u32(a[0] + 0x28, e.mem.u8(a[1]).into());
            Ret::default()
        });
        e.register(QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, |_, _| Ret::default());
        e.register(SPRINTF_S, |e, a| {
            if a[2] == 0x0106_e0c8 {
                e.mem.write(a[0], b"Data\\mesh");
            }
            9u32.into_ret()
        });
        crt_thread(
            e,
            &[
                (DIFFUSE_PATH, b"d %x %x %d %d %d"),
                (NORMAL_MAP_PATH, b"n %x %x %d %d %d"),
            ],
        );
        e.register(TASK_PRIORITY, |_, _| 3u32.into_ret());
        e.register(MODEL_LOADER_QUEUE_TEXTURE, |e, a| {
            let tag = e.mem.u32(a[1]);
            e.mem
                .set_u32(a[3] + if tag as u8 == b'd' { 0x18 } else { 0x1c }, tag);
            Ret::default()
        });
        e.register(QUEUED_FILE_CHECK_FINISHED, |_, _| Ret::default());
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
        let parent = object(e, 0xb0, &[(SLOT_DETACH_CHILD, DETACH_LAND_NODE)]);
        e.set_global(0x011d_86a8, parent.addr());
        e.register(DETACH_LAND_NODE, |e, a| {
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
        e.register(TASK_MANAGER_CANCEL_TASK, |e, a| {
            e.mem.set_u8(a[1] + 0x58, 1);
            Ret::default()
        });
        e.register(DEFER_RELEASE, |e, a| {
            if a[0] != 0 {
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count - 1);
            }
            Ret::default()
        });
        e.register(TEXTURE_PALETTE_PURGE_UNUSED, |e, _| {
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
    let parent = object(
        e,
        0xb0,
        &[
            (SLOT_ATTACH_CHILD, ATTACH_LAND_NODE),
            (SLOT_UPDATE_DOWNWARD, UPDATE_LAND_NODE),
        ],
    );
    e.mem.set_u32(parent.addr() + 0x18, 0);
    e.set_global(0x011d_86a8, parent.addr());
    e.register(ATTACH_LAND_NODE, |e, a| {
        e.mem.set_u32(a[0] + 0x70, a[1]);
        assert_eq!(a[2], 1);
        Ret::default()
    });
    e.register(UPDATE_LAND_NODE, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 0x74, value);
        Ret::default()
    });
    let mesh = e.get(chunk, BGSTerrainChunk::mesh);
    e.mem.set_u32(mesh.addr() + 0x18, 0);
    let vtable = e.mem.u32(mesh.addr());
    e.mem
        .set_u32(vtable + SLOT_UPDATE_DOWNWARD, UPDATE_LAND_NODE);
    e.mem
        .set_u32(vtable + SLOT_APPLY_PROPERTIES, APPLY_LAND_PROPERTIES);
    e.register(APPLY_LAND_PROPERTIES, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0);
        e.mem.set_u32(a[0] + 0x78, 1);
        Ret::default()
    });
    e.map(0x011f_4000, 0x2000);
    e.register(GET_CURRENT_THREAD_ID, |_, _| 0x1234u32.into_ret());
    e.register(MEMORY_MANAGER_FREE, free_allocation);
    let scene = e.get(chunk, BGSTerrainChunk::scene_node);
    let bound = storage(e, 0x10);
    let shape = storage(e, 0x24);
    e.mem.set_u32(scene.addr() + 0xac, bound);
    e.mem.set_u32(bound + 0xc, shape);
    for (index, word) in [5.0, -11.0, 23.0, 16.0, 27.0, 39.0].into_iter().enumerate() {
        e.mem.set_f32(shape + 0xc + 4 * index as u32, word);
    }
    // The real AABB constructor installs the PC vtable after building its shape base.
    let aabb_vtable = 0x0101_e8e4;
    e.map(aabb_vtable, 0xc0);
    e.mem
        .set_u32(aabb_vtable + SLOT_SET_BOUND_CENTER, SET_WATER_BOUND_CENTER);
    e.map(FIXTURE, 0x1000);
    e.register(0x00c4_f980, |_, a| a[0].into_ret());
    e.register(0x00a5_d3a0, |_, a| a[0].into_ret());
    e.register_double(WORLD_SPACE_WATER_HEIGHT, move |_, _| {
        water_bounds.set(water_bounds.get() + 1);
        (9.0 + 2f64.powi(-20)).into_ret()
    });
    for (address, offset) in [
        (SET_WATER_BOUND_CENTER, 0xc),
        (ROOT_SET_LOCAL_TRANSLATE, 0x18),
    ] {
        e.register_double(address, move |e, a| {
            let bytes = e.mem.bytes(a[1], 12);
            e.mem.write(a[0] + offset, &bytes);
            Ret::default()
        });
    }
    e.register(MULTI_BOUND_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 4, 1);
        a[0].into_ret()
    });
    e.register(MULTI_BOUND_SET_SHAPE, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register(MULTI_BOUND_SET_DATA, |e, a| {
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
    .family_with_doubles(&DISTANT_TERRAIN)
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .family_with_doubles(&animation::ANIMATION)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&scene::SCENE)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family_with_doubles(&multibound::MULTIBOUND)
    .family_with_doubles(&scripts::SCRIPTS)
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
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
    assert_eq!(water_bounds.get(), 72);
}
