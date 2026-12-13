use std::{cell::Cell, rc::Rc};

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::culling::layout::NiBound;
use engine_typed::distant_terrain::{
    layout::{
        BGSDistantTreeBlock, BGSDistantTreeBlockLoadTask, BGSTerrainManager, BGSTerrainNode,
        SimpleArray, TreeGroup, TreeInstance, TreeMap, TreeMapItem, TreeType, TASK_MANAGER, TES,
        TREE_ATLAS_TEXTURE, TREE_GROUP_ARRAY_VTABLE, TREE_GROUP_MAP_BASE_VTABLE,
        TREE_GROUP_MAP_VTABLE, TREE_INSTANCE_ARRAY_VTABLE, TREE_INSTANCE_MAP_BASE_VTABLE,
        TREE_INSTANCE_MAP_VTABLE, TREE_SHADER_TEXTURE, TREE_SHARED_ALPHA, TREE_SHARED_STENCIL,
        TREE_STATIC_DATA_LOADED, TREE_TASK_VTABLE, TREE_TYPES, TREE_TYPE_ARRAY_VTABLE,
    },
    tree_block, DISTANT_TERRAIN,
};
use engine_typed::{
    ai, animation, cell_refs, crt, culling, dispatch, draw_f, extra_data, game_update, interface,
    pathing, scene, scripts,
};

use super::world::{
    append_word, decrement, ni_allocator, shape, storage, World, APPEND_WORD, TREE_ID,
};
use crate::world::slot_index;
use crate::world::{
    GET_CURRENT_THREAD_ID, INTERLOCKED_DECREMENT, MEMORY_MANAGER_ALLOCATE, MEMORY_MANAGER_FREE,
};
use crate::world::{
    SLOT_APPLY_PROPERTIES, SLOT_PROPERTY_KIND, SLOT_UPDATE_DOWNWARD, SLOT_UPDATE_UPWARD,
};
use engine_typed::distant_terrain::calls::{
    ADDITIONAL_DATA_CONSTRUCT, ADDITIONAL_DATA_SET_BLOCK, ADDITIONAL_DATA_SET_BLOCK_COUNT,
    ADDITIONAL_DATA_SET_STREAM, ALPHA_SET_BLENDING, ALPHA_SET_TESTING, ALPHA_SET_TEST_FUNCTION,
    ALPHA_SET_THRESHOLD, BOUND_CONSTRUCT, BS_FILE_READ, DISTANT_TREE_CONSTRUCT,
    FILE_FINDER_GET_FILE, FILE_FINDER_GET_FILE_OV2, GEOMETRY_DATA_SET_SHARED,
    NI_ALPHA_PROPERTY_CONSTRUCT, NI_AV_OBJECT_ATTACH_PROPERTY, NI_TRI_SHAPE_DATA_CONSTRUCT,
    PRINT_WARNING, QUEUED_FILE_CANCEL, QUEUED_FILE_CHECK_FINISHED, QUEUED_FILE_DONE,
    QUEUED_FILE_ENTRY_CONSTRUCT, QUEUED_FILE_ENTRY_DESTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
    QUEUED_FILE_ENTRY_SET_FILE_NAME, RESIZABLE_TRI_SHAPE_CONSTRUCT, SECURITY_CHECK_COOKIE,
    SET_DATA_STREAM_COUNT, SHADER_MANAGER_PREPARE_OBJECT, SHADER_PROPERTY_TYPE, SPRINTF_S,
    TES_CREATE_TEXTURE_IMAGE, TWO_SIDED_PROPERTY_CONSTRUCT, TWO_SIDED_SET_MODE,
};
use engine_typed::distant_terrain::layout::{
    SLOT_ATTACH_CHILD, SLOT_DETACH_CHILD, SLOT_FORM_NAME, SLOT_GET_GEOMETRY_BOUND,
    SLOT_SET_GEOMETRY_BOUND, SLOT_TASK_MANAGER_QUEUE,
};

const COSINE: u32 = 0x00ec_9f70;
const MEMORY_MANAGER_REALLOCATE: u32 = 0x00aa_4150;
const SINE: u32 = 0x00ec_a0a0;

trait DiffFixture {
    fn with_fixture(self, configure: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl DiffFixture for Diff {
    fn with_fixture(self, configure: impl FnOnce(Diff) -> Diff) -> Diff {
        configure(self)
    }
}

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
            e.register_double(INTERLOCKED_DECREMENT, move |e, a| {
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
    .family(&dispatch::DISPATCH)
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

const ARRAY_VTABLE: u32 = 0x0302_0000;
const ARRAY_ALLOCATE: u32 = 0x0302_0100;
const ARRAY_FREE: u32 = 0x0302_0104;
const ARRAY_REALLOCATE: u32 = 0x0302_0108;

fn array(e: &mut Engine, stride: u32, size: u32, capacity: u32) -> Ptr<SimpleArray> {
    let this = Ptr::new(storage(e, SimpleArray::SIZE));
    let buffer = if capacity == 0 {
        0
    } else {
        storage(e, stride * capacity)
    };
    e.set(this, SimpleArray::vtable, ARRAY_VTABLE);
    e.set(this, SimpleArray::data, buffer);
    e.set(this, SimpleArray::size, size);
    e.set(this, SimpleArray::capacity, capacity);
    e.put_vtable(
        ARRAY_VTABLE,
        &[0, ARRAY_ALLOCATE, ARRAY_FREE, ARRAY_REALLOCATE],
    );
    e.register_double(ARRAY_ALLOCATE, move |e, a| {
        storage(e, stride * a[1]).into_ret()
    });
    e.register(ARRAY_FREE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(ARRAY_REALLOCATE, move |e, a| {
        let old_capacity = e.get(Ptr::new(a[0]), SimpleArray::capacity);
        let mut bytes = vec![0; (stride * old_capacity.min(a[2])) as usize];
        e.mem.read(a[1], &mut bytes);
        let new = storage(e, stride * a[2]);
        e.mem.write(new, &bytes);
        e.mem.free(a[1]);
        new.into_ret()
    });
    this
}

fn type_fields(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x75b);
    for (index, bits) in [
        13.75f32.to_bits(),
        81.125f32.to_bits(),
        0.125f32.to_bits(),
        0.578125f32.to_bits(),
        0x7f80_1234,
        (-0.0f32).to_bits(),
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(this + 4 + index as u32 * 4, bits);
    }
    let geometry = shape(e);
    e.mem
        .set_u32(this + TreeType::geometry.off, geometry.addr());
}

fn type_fixture(e: &mut Engine, count: u32) -> u32 {
    let buffer = storage(e, TreeType::SIZE * count.max(1));
    for index in 0..count {
        type_fields(e, buffer + TreeType::SIZE * index);
    }
    buffer
}

#[test]
fn constructs_a_tree_type() {
    Diff::new(entry!(
        0x006f_9060,
        tree_block::construct_tree_type(Ptr<TreeType>) -> Ptr<TreeType>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .setup(|e, _| vec![storage(e, TreeType::SIZE)])
    .run()
    .assert_same();
}

#[test]
fn destroys_a_tree_type_with_or_without_geometry() {
    Diff::new(entry!(
        0x006f_9080,
        tree_block::destroy_tree_type(Ptr<TreeType>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        World::new(e);
        let this = type_fixture(e, 1);
        if case.word(0) == 0 {
            e.mem.set_u32(this + TreeType::geometry.off, 0);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn assigns_tree_type_and_its_geometry_reference() {
    Diff::new(entry!(
        0x006f_9d90,
        tree_block::assign_tree_type(Ptr<TreeType>, Ptr<TreeType>) -> Ptr<TreeType>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        World::new(e);
        let source = type_fixture(e, 1);
        let target = if case.word(0) == 0 {
            source
        } else {
            type_fixture(e, 1)
        };
        if source != target {
            e.mem.write(target, &[0x6b; 28]);
        }
        vec![target, source]
    })
    .run()
    .assert_same();
}

#[test]
fn appends_tree_type_to_empty_full_and_partial_arrays() {
    Diff::new(entry!(
        0x006f_9c20,
        tree_block::append_tree_type(Ptr<SimpleArray>, Ptr<TreeType>) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .family(&animation::ANIMATION)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        World::new(e);
        let (size, capacity) = [(0, 0), (3, 3), (2, 4)][case.word(0) as usize];
        let this = array(e, TreeType::SIZE, size, capacity);
        let data = e.get(this, SimpleArray::data);
        for index in 0..size {
            type_fields(e, data + TreeType::SIZE * index);
        }
        let item = type_fixture(e, 1);
        vec![this.addr(), item]
    })
    .run()
    .assert_same();
}

#[test]
fn constructs_tree_types_in_place() {
    Diff::new(entry!(
        0x006f_9ff0,
        tree_block::construct_tree_types(Ptr<SimpleArray>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| {
        let count = case.word(0);
        let buffer = if case.word(1) == 0 {
            0
        } else {
            storage(e, TreeType::SIZE * count.max(1))
        };
        if buffer == 0 {
            e.map(TreeType::SIZE, TreeType::SIZE * count.max(1));
        }
        vec![0, buffer, count]
    })
    .run()
    .assert_same();
}

#[test]
fn destroys_tree_types_in_place() {
    Diff::new(entry!(
        0x006f_a090,
        tree_block::destroy_tree_types(Ptr<SimpleArray>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        World::new(e);
        let count = case.word(0);
        vec![0, type_fixture(e, count), count]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_tree_type_releases_geometry_before_free() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_a0d0,
        tree_block::delete_tree_type(Ptr<TreeType>, u32) -> Ptr<TreeType>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&draw_f::DRAW_F)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        World::new(e);
        let this = type_fixture(e, 1);
        let geometry = e.mem.u32(this + TreeType::geometry.off);
        let seen = seen.clone();
        let flags = case.word(0);
        e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
            assert_ne!(flags & 1, 0);
            assert_eq!(a[1], this);
            assert_eq!(e.mem.u32(geometry + 4), 7);
            seen.set(seen.get() + 1);
            e.mem.free(this);
            Ret::default()
        });
        vec![this, flags]
    })
    .run()
    .assert_same();
    assert!(frees.get() > 0);
}

#[test]
fn constructs_an_empty_tree_type_array() {
    Diff::new(entry!(
        0x006f_a100,
        tree_block::construct_tree_type_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
    ))
    .family(&DISTANT_TERRAIN)
    .setup(|e, _| vec![storage(e, SimpleArray::SIZE)])
    .run()
    .assert_same();
}

#[test]
fn initializes_tree_type_array_with_requested_capacity_and_size() {
    Diff::new(entry!(
        0x006f_a180,
        tree_block::init_tree_type_array(Ptr<SimpleArray>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let this = array(e, TreeType::SIZE, 0, 0);
        vec![this.addr(), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_tree_type_array_releases_types_and_buffer_before_free() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_a130,
        tree_block::delete_tree_type_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&draw_f::DRAW_F)
    .family(&pathing::PATHING)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 3])])
    .setup(move |e, case| {
        World::new(e);
        let count = case.word(1);
        let this = Ptr::new(storage(e, SimpleArray::SIZE));
        let buffer = if count == 0 {
            0
        } else {
            type_fixture(e, count)
        };
        e.set(this, SimpleArray::vtable, TREE_TYPE_ARRAY_VTABLE);
        e.set(this, SimpleArray::capacity, count);
        e.set(this, SimpleArray::size, count);
        e.set(this, SimpleArray::data, buffer);
        let seen = seen.clone();
        let flags = case.word(0);
        e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
            if a[1] == this.addr() {
                assert_ne!(flags & 1, 0);
                assert_eq!(e.get(this, SimpleArray::data), 0);
                assert_eq!(e.get(this, SimpleArray::size), 0);
                seen.set(seen.get() + 1);
            } else {
                assert_ne!(count, 0);
                assert_eq!(a[1], buffer);
                for index in 0..count {
                    let at = buffer + TreeType::SIZE * index + TreeType::geometry.off;
                    assert_eq!(e.mem.u32(e.mem.u32(at) + 4), 7);
                }
            }
            e.mem.free(a[1]);
            Ret::default()
        });
        vec![this.addr(), flags]
    })
    .run()
    .assert_same();
    assert!(frees.get() > 0);
}

fn map_constructor_fixture(diff: Diff, allocs: Rc<Cell<[u32; 3]>>) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(move |e, case| {
            let size = case.word(0);
            let index = [0, 1, 7].iter().position(|&n| n == size).unwrap();
            let allocs = allocs.clone();
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
                assert_eq!(a[1], 4 * size);
                let mut counts = allocs.get();
                counts[index] += 1;
                allocs.set(counts);
                storage(e, a[1]).into_ret()
            });
            vec![storage(e, TreeMap::SIZE), size]
        })
}

#[test]
fn construct_instance_map_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let allocs = seen.clone();
    Diff::new(entry!(
        0x006f_9680,
        tree_block::construct_instance_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| map_constructor_fixture(diff, allocs))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > 0);
}

#[test]
fn construct_group_map_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let allocs = seen.clone();
    Diff::new(entry!(
        0x006f_96b0,
        tree_block::construct_group_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| map_constructor_fixture(diff, allocs))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > 0);
}

#[test]
fn construct_instance_map_base_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let allocs = seen.clone();
    Diff::new(entry!(
        0x006f_98c0,
        tree_block::construct_instance_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| map_constructor_fixture(diff, allocs))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > 0);
}

#[test]
fn construct_group_map_base_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let allocs = seen.clone();
    Diff::new(entry!(
        0x006f_9a00,
        tree_block::construct_group_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| map_constructor_fixture(diff, allocs))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > 0);
}

fn map_fixture(e: &mut Engine, vtable: u32, nonempty: bool) -> (Ptr<TreeMap>, Vec<u32>) {
    let this = Ptr::new(storage(e, TreeMap::SIZE));
    let count = 7;
    let table = storage(e, 4 * count);
    e.mem.write(table, &[0; 28]);
    e.set(this, TreeMap::vtable, vtable);
    e.set(this, TreeMap::bucket_count, count);
    e.set(this, TreeMap::buckets, Ptr::new(table));
    let mut keys = Vec::new();
    if nonempty {
        let stride = if vtable == TREE_GROUP_MAP_VTABLE {
            TreeGroup::SIZE
        } else {
            TreeInstance::SIZE
        };
        let values = storage(e, 5 * stride);
        for (index, key) in [5, 3, 10, 17, 26].into_iter().enumerate() {
            let item = Ptr::new(storage(e, TreeMapItem::SIZE));
            let bucket = table + (key % count) * 4;
            e.set(item, TreeMapItem::next, Ptr::new(e.mem.u32(bucket)));
            e.set(item, TreeMapItem::key, key);
            e.set(item, TreeMapItem::value, values + index as u32 * stride);
            e.mem.set_u32(bucket, item.addr());
            keys.push(item.addr());
        }
        keys = [keys[3], keys[2], keys[1], keys[4], keys[0]].into();
    }
    e.set(this, TreeMap::size, keys.len() as u32);
    (this, keys)
}

#[test]
fn updates_or_inserts_a_tree_map_item_across_colliding_buckets() {
    let insertions = Rc::new(Cell::new([0; 6]));
    let seen = insertions.clone();
    Diff::new(entry!(
        0x006f_9a80,
        tree_block::set_map_value(Ptr<TreeMap>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&engine_typed::save::SAVE)
    .family(&crt::CRT)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 3, 10, 17, 24, 4]), Input::Flag])
    .setup(move |e, case| {
        World::new(e);
        let key = case.word(0);
        let index = [0, 3, 10, 17, 24, 4]
            .iter()
            .position(|&n| n == key)
            .unwrap();
        let vtable = if case.word(1) == 0 {
            TREE_INSTANCE_MAP_VTABLE
        } else {
            TREE_GROUP_MAP_VTABLE
        };
        let (this, _) = map_fixture(e, vtable, key != 0);
        let seen = seen.clone();
        e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
            assert_eq!(a[1], TreeMapItem::SIZE);
            if key == 4 {
                let old = e.get(this, TreeMap::buckets);
                let size = u32::BITS / 8 * e.get(this, TreeMap::bucket_count);
                let replacement = storage(e, size);
                let buckets = e.mem.bytes(old.addr(), size);
                e.mem.write(replacement, &buckets);
                e.set(this, TreeMap::buckets, Ptr::new(replacement));
            }
            let mut counts = seen.get();
            counts[index] += 1;
            seen.set(counts);
            storage(e, a[1]).into_ret()
        });
        vec![this.addr(), key, storage(e, TreeInstance::SIZE)]
    })
    .run()
    .assert_same();
    let [empty, tail, middle, head, collision, new_bucket] = insertions.get();
    assert!(empty > 0 && collision > 0 && new_bucket > 0);
    assert_eq!([tail, middle, head], [0; 3]);
}

fn map_destructor_fixture(
    diff: Diff,
    vtable: u32,
    base_vtable: u32,
    derived: bool,
    deleting: bool,
    seen: Rc<Cell<[u32; 3]>>,
) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&draw_f::DRAW_F)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, case| {
            World::new(e);
            let state = case.word(0);
            let flags = case.word(1);
            let (this, items) = map_fixture(e, vtable, state == 2);
            let buckets = e.get(this, TreeMap::buckets).addr();
            if state == 0 {
                e.set(this, TreeMap::buckets, Ptr::NULL);
                e.set(this, TreeMap::bucket_count, 0);
            }
            e.set(this, TreeMap::vtable, 0x6b6b_6b6b);
            let next = Cell::new(0);
            let seen = seen.clone();
            e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
                let index = next.get();
                if a[1] == this.addr() {
                    assert!(deleting && flags & 1 != 0);
                    assert_eq!(
                        index,
                        if derived { items.len() } else { 0 } + usize::from(state != 0)
                    );
                    assert_eq!(e.get(this, TreeMap::vtable), base_vtable);
                } else if a[1] == buckets {
                    assert_ne!(state, 0);
                    assert_eq!(index, if derived { items.len() } else { 0 });
                    assert_eq!(e.get(this, TreeMap::vtable), base_vtable);
                } else {
                    assert!(derived);
                    assert_eq!(a[1], items[index]);
                    assert_eq!(e.get(this, TreeMap::vtable), vtable);
                    assert_eq!(e.mem.u32(a[1] + TreeMapItem::value.off), 0);
                }
                let mut counts = seen.get();
                counts[state as usize] += 1;
                seen.set(counts);
                next.set(index + 1);
                e.mem.free(a[1]);
                Ret::default()
            });
            if deleting {
                vec![this.addr(), flags]
            } else {
                vec![this.addr()]
            }
        })
}

#[test]
fn destroy_instance_map_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9940,
        tree_block::destroy_instance_map(Ptr<TreeMap>)
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_INSTANCE_MAP_VTABLE,
            TREE_INSTANCE_MAP_BASE_VTABLE,
            true,
            false,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert_eq!(no_storage, 0);
    assert!(nonempty > empty);
}

#[test]
fn destroy_group_map_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9b80,
        tree_block::destroy_group_map(Ptr<TreeMap>)
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_GROUP_MAP_VTABLE,
            TREE_GROUP_MAP_BASE_VTABLE,
            true,
            false,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert_eq!(no_storage, 0);
    assert!(nonempty > empty);
}

#[test]
fn delete_instance_map_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_96e0,
        tree_block::delete_instance_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_INSTANCE_MAP_VTABLE,
            TREE_INSTANCE_MAP_BASE_VTABLE,
            true,
            true,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert!(no_storage > 0);
    assert!(nonempty > empty);
}

#[test]
fn delete_group_map_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9710,
        tree_block::delete_group_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_GROUP_MAP_VTABLE,
            TREE_GROUP_MAP_BASE_VTABLE,
            true,
            true,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert!(no_storage > 0);
    assert!(nonempty > empty);
}

#[test]
fn destroy_instance_map_base_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_99a0,
        tree_block::destroy_instance_map_base(Ptr<TreeMap>)
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_INSTANCE_MAP_VTABLE,
            TREE_INSTANCE_MAP_BASE_VTABLE,
            false,
            false,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert_eq!(no_storage, 0);
    assert_eq!(nonempty, empty);
}

#[test]
fn destroy_group_map_base_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9be0,
        tree_block::destroy_group_map_base(Ptr<TreeMap>)
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_GROUP_MAP_VTABLE,
            TREE_GROUP_MAP_BASE_VTABLE,
            false,
            false,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert_eq!(no_storage, 0);
    assert_eq!(nonempty, empty);
}

#[test]
fn delete_instance_map_base_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9d30,
        tree_block::delete_instance_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_INSTANCE_MAP_VTABLE,
            TREE_INSTANCE_MAP_BASE_VTABLE,
            false,
            true,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert!(no_storage > 0);
    assert_eq!(nonempty, empty);
}

#[test]
fn delete_group_map_base_matches_translation() {
    let frees = Rc::new(Cell::new([0; 3]));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9d60,
        tree_block::delete_group_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
    ))
    .with_fixture(|diff| {
        map_destructor_fixture(
            diff,
            TREE_GROUP_MAP_VTABLE,
            TREE_GROUP_MAP_BASE_VTABLE,
            false,
            true,
            seen,
        )
    })
    .run()
    .assert_same();
    let [no_storage, empty, nonempty] = frees.get();
    assert!(empty > 0 && nonempty > 0);
    assert!(no_storage > 0);
    assert_eq!(nonempty, empty);
}

fn array_constructor_fixture(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&pathing::PATHING)
        .setup(|e, _| vec![storage(e, SimpleArray::SIZE)])
}

#[test]
fn construct_group_array_matches_translation() {
    Diff::new(entry!(
        0x006f_9870,
        tree_block::construct_group_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
    ))
    .with_fixture(array_constructor_fixture)
    .run()
    .assert_same();
}

#[test]
fn construct_instance_array_matches_translation() {
    Diff::new(entry!(
        0x006f_9740,
        tree_block::construct_instance_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
    ))
    .with_fixture(array_constructor_fixture)
    .run()
    .assert_same();
}

fn array_destructor_fixture(
    diff: Diff,
    vtable: u32,
    stride: u32,
    deleting: bool,
    seen: Rc<Cell<u32>>,
) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&draw_f::DRAW_F)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, case| {
            World::new(e);
            let size = case.word(0);
            let flags = case.word(1);
            let this = array(e, stride, size, size);
            let buffer = e.get(this, SimpleArray::data);
            for i in 0..size {
                e.mem.set_u32(buffer + i * stride, 100 + i);
            }
            let seen = seen.clone();
            e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
                assert_eq!(e.get(this, SimpleArray::vtable), vtable);
                if a[1] == this.addr() {
                    assert!(deleting && flags & 1 != 0);
                    assert_eq!(e.get(this, SimpleArray::data), 0);
                    assert_eq!(e.get(this, SimpleArray::size), 0);
                    seen.set(seen.get() + 1);
                } else {
                    assert_eq!(a[1], buffer);
                    assert_eq!(e.get(this, SimpleArray::size), size);
                }
                e.mem.free(a[1]);
                Ret::default()
            });
            if deleting {
                vec![this.addr(), flags]
            } else {
                vec![this.addr()]
            }
        })
}

#[test]
fn destroy_group_array_matches_translation() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_98a0,
        tree_block::destroy_group_array(Ptr<SimpleArray>)
    ))
    .with_fixture(|diff| array_destructor_fixture(diff, TREE_GROUP_ARRAY_VTABLE, 4, false, seen))
    .run()
    .assert_same();
    assert_eq!(frees.get(), 0);
}

#[test]
fn destroy_instance_array_matches_translation() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9770,
        tree_block::destroy_instance_array(Ptr<SimpleArray>)
    ))
    .with_fixture(|diff| {
        array_destructor_fixture(
            diff,
            TREE_INSTANCE_ARRAY_VTABLE,
            TreeInstance::SIZE,
            false,
            seen,
        )
    })
    .run()
    .assert_same();
    assert_eq!(frees.get(), 0);
}

#[test]
fn delete_group_array_matches_translation() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9d00,
        tree_block::delete_group_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
    ))
    .with_fixture(|diff| array_destructor_fixture(diff, TREE_GROUP_ARRAY_VTABLE, 4, true, seen))
    .run()
    .assert_same();
    assert!(frees.get() > 0);
}

#[test]
fn delete_instance_array_matches_translation() {
    let frees = Rc::new(Cell::new(0));
    let seen = frees.clone();
    Diff::new(entry!(
        0x006f_9cd0,
        tree_block::delete_instance_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
    ))
    .with_fixture(|diff| {
        array_destructor_fixture(
            diff,
            TREE_INSTANCE_ARRAY_VTABLE,
            TreeInstance::SIZE,
            true,
            seen,
        )
    })
    .run()
    .assert_same();
    assert!(frees.get() > 0);
}

fn instance_initialization_fixture(diff: Diff, init: bool, reached: Rc<Cell<[u32; 3]>>) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 1, 4])])
        .setup(move |e, case| {
            let size = case.word(0);
            let capacity = case.word(1);
            let this = array(e, TreeInstance::SIZE, 0, 0);
            let buffer = if !init && capacity == 0 {
                0
            } else {
                storage(e, TreeInstance::SIZE * size.max(1))
            };
            if buffer == 0 {
                e.map(TreeInstance::SIZE, TreeInstance::SIZE * size.max(1));
            }
            let reached = reached.clone();
            let next = Cell::new(0);
            e.register_double(BOUND_CONSTRUCT, move |e, a| {
                let start = if init {
                    e.get(this, SimpleArray::data)
                } else {
                    buffer
                };
                let index = next.get() + u32::from(buffer == 0);
                assert_eq!(a[0], start + TreeInstance::SIZE * index);
                assert!(index < size);
                next.set(next.get() + 1);
                let mut counts = reached.get();
                counts[if size == 4 { 2 } else { size as usize }] += 1;
                reached.set(counts);
                e.mem.set_u32(a[0], 0xffff_0000 + index);
                a[0].into_ret()
            });
            vec![this.addr(), if init { capacity } else { buffer }, size]
        })
}

#[test]
fn construct_instances_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let reached = seen.clone();
    Diff::new(entry!(
        0x006f_9e10,
        tree_block::construct_instances(Ptr<SimpleArray>, u32, u32)
    ))
    .with_fixture(|diff| instance_initialization_fixture(diff, false, reached))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > one);
}

#[test]
fn init_instance_array_matches_translation() {
    let seen = Rc::new(Cell::new([0; 3]));
    let reached = seen.clone();
    Diff::new(entry!(
        0x006f_9f60,
        tree_block::init_instance_array(Ptr<SimpleArray>, u32, u32)
    ))
    .with_fixture(|diff| instance_initialization_fixture(diff, true, reached))
    .run()
    .assert_same();
    let [empty, one, many] = seen.get();
    assert_eq!(empty, 0);
    assert!(one > 0 && many > one);
}

fn instance_capacity_fixture(diff: Diff, direct_resize: bool) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&pathing::PATHING)
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, case| {
            let (size, capacity, new_capacity) = [
                (0, 0, 4),
                (3, 3, 7),
                (2, 5, 6),
                (4, 5, 2),
                (3, 5, 3),
                (2, 5, 5),
            ][case.word(0) as usize];
            let this = array(e, TreeInstance::SIZE, size, capacity);
            let buffer = e.get(this, SimpleArray::data);
            for word in 0..size * TreeInstance::SIZE / 4 {
                e.mem.set_u32(buffer + word * 4, 0xbc00_0000 + word);
            }
            if case.word(0) == 2 {
                let stride = TreeInstance::SIZE;
                let replacement = storage(e, stride * capacity);
                e.mem
                    .write(replacement, &vec![0x92; (stride * size) as usize]);
                e.register_double(ARRAY_ALLOCATE, move |e, words| {
                    e.set(this, SimpleArray::data, replacement);
                    storage(e, stride * words[1]).into_ret()
                });
            }
            if direct_resize {
                vec![this.addr(), new_capacity, size.min(new_capacity)]
            } else {
                vec![this.addr(), new_capacity]
            }
        })
}

#[test]
fn resize_instance_buffer_matches_translation() {
    Diff::new(entry!(
        0x006f_9eb0,
        tree_block::resize_instance_buffer(Ptr<SimpleArray>, u32, u32)
    ))
    .with_fixture(|diff| instance_capacity_fixture(diff, true))
    .run()
    .assert_same();
}

#[test]
fn set_instance_capacity_matches_translation() {
    Diff::new(entry!(
        0x006f_9790,
        tree_block::set_instance_capacity(Ptr<SimpleArray>, u32)
    ))
    .with_fixture(|diff| instance_capacity_fixture(diff, false))
    .run()
    .assert_same();
}

#[test]
fn appends_the_whole_instance_to_empty_full_and_partial_arrays() {
    Diff::new(entry!(
        0x006f_9800,
        tree_block::append_instance(Ptr<SimpleArray>, Ptr<TreeInstance>) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let (size, capacity) = [(0, 0), (3, 3), (2, 4)][case.word(0) as usize];
        let this = array(e, TreeInstance::SIZE, size, capacity);
        let data = e.get(this, SimpleArray::data);
        for i in 0..size * TreeInstance::SIZE / 4 {
            e.mem.set_u32(data + i * 4, 0x45b2_0000 + i);
        }
        let item = storage(e, TreeInstance::SIZE);
        for i in 0..TreeInstance::SIZE / 4 {
            e.mem.set_u32(item + i * 4, 0x2504_0851 + i * 5);
        }
        vec![this.addr(), item]
    })
    .run()
    .assert_same();
}

#[test]
fn reallocates_a_buffer_of_full_instance_records() {
    Diff::new(entry!(
        0x006f_9850,
        tree_block::reallocate_instances(Ptr<SimpleArray>, u32, u32) -> u32
    ))
    .family(&DISTANT_TERRAIN)
    .family(&extra_data::EXTRA_DATA)
    .ignore_calls(&[0x0040_1020])
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        let count = case.word(0);
        let buffer = storage(e, 3 * TreeInstance::SIZE);
        e.register_double(MEMORY_MANAGER_REALLOCATE, move |e, a| {
            assert_eq!(a[1], buffer);
            assert_eq!(a[2], count * TreeInstance::SIZE);
            let mut old = vec![0; a[2].min(3 * TreeInstance::SIZE) as usize];
            e.mem.read(a[1], &mut old);
            let new = storage(e, a[2]);
            e.mem.write(new, &old);
            e.mem.free(a[1]);
            new.into_ret()
        });
        vec![0, buffer, count]
    })
    .run()
    .assert_same();
}

const FIXTURE_WORLD_VTABLE: u32 = 0x0302_0200;
const FIXTURE_WORLD_NAME: u32 = 0x0302_0300;
const FILE_VTABLE: u32 = 0x0302_0400;
const CLOSE_FILE: u32 = 0x0302_0500;
const TASK_QUEUE: u32 = 0x0302_0504;

fn install_world_name(e: &mut Engine, names: &[&[u8]]) -> u32 {
    let world = storage(e, 4);
    e.mem.set_u32(world, FIXTURE_WORLD_VTABLE);
    let mut slots = [0; 0x4d];
    slots[slot_index(SLOT_FORM_NAME)] = FIXTURE_WORLD_NAME;
    e.put_vtable(FIXTURE_WORLD_VTABLE, &slots);
    let names = names
        .iter()
        .map(|name| {
            let at = storage(e, name.len() as u32);
            e.mem.write(at, name);
            at
        })
        .collect::<Vec<_>>();
    let next = Cell::new(0);
    e.register_double(FIXTURE_WORLD_NAME, move |_, a| {
        assert_eq!(a[0], world);
        let i = next.get();
        next.set(i + 1);
        names[i % names.len()].into_ret()
    });
    world
}

fn read_c_string(e: &Engine, mut addr: u32) -> String {
    let mut bytes = Vec::new();
    while e.mem.u8(addr) != 0 {
        bytes.push(e.mem.u8(addr));
        addr += 1;
    }
    String::from_utf8(bytes).unwrap()
}

fn install_formatter(e: &mut Engine) {
    e.register(SPRINTF_S, |e, a| {
        let formatted = match a[2] {
            0x0106_de08 => format!(
                r"Data\Meshes\Landscape\LOD\{}\Trees\TreeTypes.lst",
                read_c_string(e, a[3])
            ),
            0x0106_ddb8 => format!(r"\Data\Textures\Landscape\Trees\{}", read_c_string(e, a[3])),
            0x0106_de90 => format!(
                r"Data\Meshes\Landscape\LOD\{}\Trees\{}.Level{}.X{}.Y{}.DTL",
                read_c_string(e, a[3]),
                read_c_string(e, a[4]),
                a[5] as i32,
                a[6] as i32,
                a[7] as i32
            ),
            0x0106_df00 => format!(
                "Tree LOD Task for block ( {}, {} ) at level ( {} )",
                a[3] as i32, a[4] as i32, a[5] as i32
            ),
            format => panic!("unexpected format address {format:#x}"),
        };
        if a[1] > 0 {
            let len = formatted.len().min(a[1] as usize - 1);
            e.mem.write(a[0], &formatted.as_bytes()[..len]);
            e.mem.set_u8(a[0] + len as u32, 0);
        }
        (formatted.len() as u32).into_ret()
    });
}

#[test]
fn formats_tree_block_path_with_both_world_names_and_signed_coordinates() {
    Diff::new(entry!(
        0x006f_8890,
        tree_block::format_tree_block_path(u32, u32, u32, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[
        Input::Of(&[0x02a6_7fff, 0x0380_8000, 0x1234_ffff]),
        Input::Of(&[0x5678_7fff, 0x9876_8000, 0x4321_0001]),
    ])
    .setup(|e, case| {
        install_formatter(e);
        let world = install_world_name(e, &[b"FileName\0", b"DirName\0"]);
        vec![storage(e, 0x104), world, 4, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

fn load_task(e: &mut Engine, world: &World) -> Ptr<BGSDistantTreeBlockLoadTask> {
    e.get(world.trees[0], BGSDistantTreeBlock::load_task)
}

#[test]
fn constructs_load_task_and_passes_the_relative_file_path_to_base() {
    let initialized = Rc::new(Cell::new(0));
    let seen = initialized.clone();
    Diff::new(entry!(
        0x006f_9360,
        tree_block::construct_load_task(
            Ptr<BGSDistantTreeBlockLoadTask>,
            Ptr<BGSDistantTreeBlock>,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<BGSDistantTreeBlockLoadTask>
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 0x1111_8000, 0x2222_7fff])])
    .setup(move |e, case| {
        let block = storage(e, BGSDistantTreeBlock::SIZE);
        let this = storage(e, BGSDistantTreeBlockLoadTask::SIZE);
        let world = install_world_name(e, &[b"FileName\0", b"DirName\0"]);
        install_formatter(e);
        e.map(0x011c_16bc, 4);
        e.mem.set_u32(0x011c_16bc, 0x1457_bead);
        e.register(SECURITY_CHECK_COOKIE, |_, a| {
            assert_eq!(a, &[0x1457_bead]);
            Ret::default()
        });
        e.register(QUEUED_FILE_ENTRY_CONSTRUCT, |e, a| {
            assert_eq!(a[1], 3);
            e.mem.set_u32(a[0] + 8, 3);
            a[0].into_ret()
        });
        let x = case.word(0);
        let y = 0x44ab_fffe;
        let seen = seen.clone();
        e.register_double(QUEUED_FILE_ENTRY_SET_FILE_NAME, move |e, a| {
            assert_eq!(
                read_c_string(e, a[1]),
                format!(
                    r"Meshes\Landscape\LOD\DirName\Trees\FileName.Level8.X{}.Y-2.DTL",
                    x as i16
                )
            );
            let ptr = Ptr::new(a[0]);
            assert_eq!(e.get(ptr, BGSDistantTreeBlockLoadTask::block).addr(), block);
            assert_eq!(e.get(ptr, BGSDistantTreeBlockLoadTask::x), x);
            assert_eq!(e.get(ptr, BGSDistantTreeBlockLoadTask::y), y);
            assert_eq!(e.get(ptr, BGSDistantTreeBlockLoadTask::finished_queuing), 0);
            assert_eq!(e.get(ptr, BGSDistantTreeBlockLoadTask::canceled), 0);
            seen.set(seen.get() + 1);
            e.mem
                .set_u32(a[0] + 0x28, read_c_string(e, a[1]).len() as u32);
            Ret::default()
        });
        e.register(QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, |e, a| {
            assert_ne!(e.mem.u32(a[0] + 0x28), 0x6b6b_6b6b);
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            Ret::default()
        });
        vec![this, block, world, x, y, 8, 0x516a_19f0]
    })
    .run()
    .assert_same();
    assert!(initialized.get() > 0);
}

fn task_destructor_fixture(diff: Diff, deleting: bool, reached: Rc<Cell<[u32; 2]>>) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, case| {
            let this = storage(e, BGSDistantTreeBlockLoadTask::SIZE);
            let flags = case.word(0);
            let base = reached.clone();
            e.register_double(QUEUED_FILE_ENTRY_DESTRUCT, move |e, a| {
                assert_eq!(a[0], this);
                assert_eq!(e.mem.u32(this), TREE_TASK_VTABLE);
                e.mem.set_u32(this + 8, 0);
                let mut counts = base.get();
                counts[0] += 1;
                base.set(counts);
                Ret::default()
            });
            let free = reached.clone();
            e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
                assert!(deleting && flags & 1 != 0);
                assert_eq!(a[1], this);
                assert_eq!(e.mem.u32(this + 8), 0);
                let mut counts = free.get();
                counts[1] += 1;
                free.set(counts);
                e.mem.free(this);
                Ret::default()
            });
            if deleting {
                vec![this, flags]
            } else {
                vec![this]
            }
        })
}

#[test]
fn destroy_load_task_matches_translation() {
    let seen = Rc::new(Cell::new([0; 2]));
    let reached = seen.clone();
    Diff::new(entry!(
        0x006f_94a0,
        tree_block::destroy_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
    ))
    .with_fixture(|diff| task_destructor_fixture(diff, false, reached))
    .run()
    .assert_same();
    let [base, free] = seen.get();
    assert!(base > 0);
    assert_eq!(free, 0);
}

#[test]
fn delete_load_task_matches_translation() {
    let seen = Rc::new(Cell::new([0; 2]));
    let reached = seen.clone();
    Diff::new(entry!(
        0x006f_9470,
        tree_block::delete_load_task(
            Ptr<BGSDistantTreeBlockLoadTask>,
            u32,
        ) -> Ptr<BGSDistantTreeBlockLoadTask>
    ))
    .with_fixture(|diff| task_destructor_fixture(diff, true, reached))
    .run()
    .assert_same();
    let [base, free] = seen.get();
    assert!(base > 0);
    assert!(free > 0);
}

#[test]
fn queues_task_then_checks_its_finished_state() {
    let checks = Rc::new(Cell::new(0));
    let seen = checks.clone();
    Diff::new(entry!(
        0x006f_94c0,
        tree_block::queue_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .setup(move |e, _| {
        let world = World::new(e);
        let this = load_task(e, &world);
        e.set(this, BGSDistantTreeBlockLoadTask::finished_queuing, 0x6b);
        e.mem.set_u32(this.addr() + 0xc, 6);
        e.register(QUEUED_FILE_DONE, |_, _| 1u32.into_ret());
        let seen = seen.clone();
        e.register_double(QUEUED_FILE_CHECK_FINISHED, move |e, a| {
            assert_eq!(a[0], this.addr());
            assert_eq!(
                e.get(this, BGSDistantTreeBlockLoadTask::finished_queuing),
                1
            );
            seen.set(seen.get() + 1);
            Ret::default()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(checks.get() > 0);
}

#[test]
fn checks_load_task_for_dispatch_to_queue_or_base() {
    let counts = Rc::new(Cell::new([0; 2]));
    let seen = counts.clone();
    Diff::new(entry!(
        0x006f_94e0,
        tree_block::check_load_task_finished(Ptr<BGSDistantTreeBlockLoadTask>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1, 0x101, 0x100]), Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let this = Ptr::new(storage(e, BGSDistantTreeBlockLoadTask::SIZE));
        let ready = case.word(0);
        let queued = case.word(1);
        let items = case.word(2);
        e.set(
            this,
            BGSDistantTreeBlockLoadTask::finished_queuing,
            queued as u8,
        );
        e.mem.set_u32(this.addr() + 0xc, items);
        e.register_double(QUEUED_FILE_DONE, move |_, a| {
            assert_eq!(a[0], this.addr());
            ready.into_ret()
        });
        let queue = storage(e, 4);
        e.map(TASK_MANAGER, 4);
        e.set_global(TASK_MANAGER, queue);
        e.mem.set_u32(queue, FIXTURE_WORLD_VTABLE);
        let mut slots = [0; 0x13];
        slots[slot_index(SLOT_TASK_MANAGER_QUEUE)] = TASK_QUEUE;
        e.put_vtable(FIXTURE_WORLD_VTABLE, &slots);
        for (index, callee) in [TASK_QUEUE, QUEUED_FILE_CHECK_FINISHED]
            .into_iter()
            .enumerate()
        {
            let seen = seen.clone();
            e.register_double(callee, move |_, a| {
                assert_ne!(ready as u8, 0);
                assert_ne!(queued, 0);
                assert_eq!(items as usize, index);
                assert_eq!(a[index ^ 1], this.addr());
                let mut counts = seen.get();
                counts[index] += 1;
                seen.set(counts);
                Ret::default()
            });
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(counts.get().iter().all(|&count| count > 0));
}

#[test]
fn marks_task_canceled_before_forwarding_both_words() {
    Diff::new(entry!(
        0x006f_9540,
        tree_block::cancel_load_task(Ptr<BGSDistantTreeBlockLoadTask>, u32, u32)
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 0x1234_0080])])
    .setup(|e, case| {
        let this = Ptr::new(storage(e, BGSDistantTreeBlockLoadTask::SIZE));
        let first = case.word(0);
        let second = 0xfedc_3021;
        e.register_double(QUEUED_FILE_CANCEL, move |e, a| {
            assert_eq!(a, &[this.addr(), first, second]);
            assert_eq!(e.get(this, BGSDistantTreeBlockLoadTask::canceled), 1);
            Ret::default()
        });
        vec![this.addr(), first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn describes_tree_load_task_with_distinct_signed_coordinates() {
    Diff::new(entry!(
        0x006f_9640,
        tree_block::load_task_description(Ptr<BGSDistantTreeBlockLoadTask>, u32, u32) -> bool
    ))
    .family(&DISTANT_TERRAIN)
    .inputs(&[Input::Of(&[0, 1, 25, 0x104])])
    .setup(|e, case| {
        install_formatter(e);
        let this = Ptr::new(storage(e, BGSDistantTreeBlockLoadTask::SIZE));
        e.set(this, BGSDistantTreeBlockLoadTask::x, (-49i32) as u32);
        e.set(this, BGSDistantTreeBlockLoadTask::y, 170);
        e.set(this, BGSDistantTreeBlockLoadTask::level, 8);
        vec![this.addr(), storage(e, 0x104), case.word(0)]
    })
    .run()
    .assert_same();
}

fn finish_task_fixture(diff: Diff, task: bool, seen: Rc<Cell<u32>>) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(move |e, case| {
            let world = World::new(e);
            let block = world.trees[0];
            let this = load_task(e, &world);
            let exists = case.word(0) as u8;
            let canceled = case.word(1) as u8;
            e.set(this, BGSDistantTreeBlockLoadTask::file_exists, exists);
            e.set(this, BGSDistantTreeBlockLoadTask::canceled, canceled);
            e.set(block, BGSDistantTreeBlock::loaded, 0);
            let seen = seen.clone();
            if case.word(2) == 0 {
                e.set(block, BGSDistantTreeBlock::load_task, Ptr::NULL);
            }
            e.register_double(INTERLOCKED_DECREMENT, move |e, a| {
                assert!(!task || (exists != 0 && canceled == 0));
                assert_eq!(a[0], this.addr() + 8);
                assert_eq!(e.get(block, BGSDistantTreeBlock::loaded), 1);
                assert_eq!(
                    e.get(world.manager, BGSTerrainManager::needs_immediate_update),
                    1
                );
                seen.set(seen.get() + 1);
                decrement(e, a)
            });
            vec![if task { this.addr() } else { block.addr() }]
        })
}

#[test]
fn finish_tree_block_matches_translation() {
    let releases = Rc::new(Cell::new(0));
    let seen = releases.clone();
    Diff::new(entry!(
        0x006f_88e0,
        tree_block::finish_tree_block(Ptr<BGSDistantTreeBlock>)
    ))
    .with_fixture(|diff| finish_task_fixture(diff, false, seen))
    .run()
    .assert_same();
    assert!(releases.get() > 0);
}

#[test]
fn finish_load_task_matches_translation() {
    let releases = Rc::new(Cell::new(0));
    let seen = releases.clone();
    Diff::new(entry!(
        0x006f_9610,
        tree_block::finish_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
    ))
    .with_fixture(|diff| finish_task_fixture(diff, true, seen))
    .run()
    .assert_same();
    assert!(releases.get() > 0);
}

const MAX_TREE_INSTANCES: u32 = 0x00bb_6030;
const PARENT_VTABLE: u32 = 0x0302_0600;
const GEOMETRY_VTABLE: u32 = 0x0302_0800;
const PROPERTY_VTABLE: u32 = 0x0302_0a00;
const DETACH_GEOMETRY: u32 = 0x0302_0b00;
const ATTACH_GEOMETRY: u32 = 0x0302_0b04;
const SET_BOUND: u32 = 0x0302_0b08;
const GET_BOUND: u32 = 0x0302_0b0c;
const UPDATE_DOWNWARD: u32 = 0x0302_0b10;
const UPDATE_UPWARD: u32 = 0x0302_0b14;
const PROPERTIES_DOWNWARD: u32 = 0x0302_0b18;
const PROPERTY_KIND: u32 = 0x0302_0b1c;

fn install_free(e: &mut Engine) {
    e.register(MEMORY_MANAGER_FREE, |e, a| {
        if a[1] != 0 {
            e.mem.free(a[1]);
        }
        Ret::default()
    });
}

fn install_reallocate(e: &mut Engine) {
    e.register(MEMORY_MANAGER_REALLOCATE, |e, a| {
        let len = e.mem.block_size(a[1]).unwrap().min(a[2]);
        let mut bytes = vec![0; len as usize];
        e.mem.read(a[1], &mut bytes);
        let fresh = storage(e, a[2]);
        e.mem.write(fresh, &bytes);
        e.mem.free(a[1]);
        fresh.into_ret()
    });
}

fn geometry_services(e: &mut Engine, max: u32, allocation_fails: bool, builds: Rc<Cell<u32>>) {
    e.map(0x0101_7cf8, 8);
    e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000);
    e.register_double(MAX_TREE_INSTANCES, move |_, _| max.into_ret());
    e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
        if allocation_fails {
            0
        } else {
            storage(e, a[1].max(1))
        }
        .into_ret()
    });
    ni_allocator(e, move |e, size| {
        if allocation_fails {
            0
        } else {
            storage(e, size)
        }
    });
    install_free(e);
    e.register(ADDITIONAL_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    for (callee, offset) in [
        (ADDITIONAL_DATA_SET_BLOCK_COUNT, 4),
        (SET_DATA_STREAM_COUNT, 8),
    ] {
        e.register_double(callee, move |e, a| {
            assert_eq!(a[1], 1);
            if a[0] != 0 {
                e.mem.set_u32(a[0] + offset, a[1]);
            }
            Ret::default()
        });
    }
    e.register_double(ADDITIONAL_DATA_SET_BLOCK, move |e, a| {
        assert_eq!((a[1], a[3], a[4]), (0, max * 32, 1));
        if a[0] != 0 {
            let mut bytes = vec![0x6b; a[3] as usize];
            e.mem.read(a[2], &mut bytes);
            for (index, word) in bytes.chunks_exact(4).enumerate() {
                assert_eq!(
                    u32::from_le_bytes(word.try_into().unwrap()),
                    ((index / 8) as f32).to_bits()
                );
            }
            let data = storage(e, a[3].max(1));
            e.mem.write(data, &bytes);
            e.mem.set_u32(a[0] + 0xc, data);
        }
        Ret::default()
    });
    e.register_double(ADDITIONAL_DATA_SET_STREAM, move |e, a| {
        assert_eq!(&a[1..], &[0, 0, 0, 1, max * 8, 4, 4]);
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x10, a[5]);
        }
        Ret::default()
    });
    e.register_double(NI_TRI_SHAPE_DATA_CONSTRUCT, move |e, a| {
        assert_eq!((a[1], a[8]), (max * 8, max * 4));
        assert_eq!([a[4], a[6], a[7]], [0, 1, 0]);
        builds.set(builds.get() + 1);
        e.mem.set_u32(a[0] + 4, 2);
        for (index, &word) in a[1..].iter().enumerate() {
            e.mem.set_u32(a[0] + 8 + index as u32 * 4, word);
        }
        a[0].into_ret()
    });
    e.register(GEOMETRY_DATA_SET_SHARED, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x30, a[1]);
        }
        Ret::default()
    });
}

fn tree_io_diff(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&leaf::LEAVES)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&animation::ANIMATION)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&pathing::PATHING)
        .family_with_doubles(&scene::SCENE)
        .family_with_doubles(&engine_typed::save::SAVE)
        .local_at(0x0040_4eb0, 0, 4)
        .local_at(0x0040_4f00, 0, 4)
        .local_at(0x0040_4ee0, 0, 4)
        .local_at(0x0040_4f70, 0, 4)
        .local_at(0x0063_3c90, 0, 4)
        .local_at(0x0055_9450, 0, 4)
        .local_at(0x0066_b0d0, 0, 4)
        .local_at(0x006e_5cc0, 1, 4)
        .local_at(0x0045_cec0, 0, 4)
        .local_at(0x0085_3130, 2, 4)
        .local_at(APPEND_WORD, 1, 4)
        .local_at(0x006f_9800, 1, TreeInstance::SIZE)
        .local_at(0x006f_8470, 2, TreeInstance::SIZE)
        .local_at(0x006f_9060, 0, TreeType::SIZE)
        .local_at(0x006f_9080, 0, TreeType::SIZE)
        .local_at(0x006f_86b0, 0, TreeType::SIZE)
        .local_at(0x006f_9c20, 1, TreeType::SIZE)
        .local_at(0x006f_9d90, 1, TreeType::SIZE)
        .max_calls(4500)
}

fn billboards_fixture(diff: Diff, append: bool, seen: Rc<Cell<u32>>) -> Diff {
    tree_io_diff(diff)
        .translation_calls_plainly(&[0x0040_19d0])
        .ignore_calls(&[0x00ec_6054])
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(move |e, case| {
            World::new(e);
            let count = case.word(0);
            geometry_services(e, count, count == 0 && !append, seen.clone());
            install_reallocate(e);
            let this = type_fixture(e, 1);
            e.mem.set_f32(
                this + TreeType::width.off,
                if case.word(1) == 0 {
                    109.137_51
                } else {
                    -31.447_27
                },
            );
            e.mem.set_f32(this + TreeType::height.off, 173.825_01);
            vec![this]
        })
}

#[test]
fn allocate_static_data_for_tree_type_matches_translation() {
    let built = Rc::new(Cell::new(0));
    let seen = built.clone();
    Diff::new(entry!(
        0x006f_7a80,
        tree_block::allocate_static_data_for_tree_type(Ptr<TreeType>)
    ))
    .with_fixture(|diff| billboards_fixture(diff, false, seen))
    .run()
    .assert_same();
    assert!(built.get() > 0);
}

#[test]
fn append_and_allocate_tree_type_matches_translation() {
    let built = Rc::new(Cell::new(0));
    let seen = built.clone();
    Diff::new(entry!(
        0x006f_86b0,
        tree_block::append_and_allocate_tree_type(Ptr<TreeType>)
    ))
    .with_fixture(|diff| billboards_fixture(diff, true, seen))
    .family(&extra_data::EXTRA_DATA)
    .ignore_calls(&[0x0040_1020])
    .run()
    .assert_same();
    assert!(built.get() > 0);
}

fn file_fixture(e: &mut Engine, bytes: Vec<u8>, completed: Rc<Cell<u32>>) -> u32 {
    let file = storage(e, 0x10);
    e.put_vtable(FILE_VTABLE, &[CLOSE_FILE]);
    e.mem.set_u32(file, FILE_VTABLE);
    e.mem.set_u32(file + 4, 0);
    e.mem.set_u32(file + 8, bytes.len() as u32);
    e.mem.set_u8(file + 0xc, 0);
    e.register_double(BS_FILE_READ, move |e, a| {
        assert_eq!(a[0], file);
        assert_eq!(e.mem.u8(file + 0xc), 0);
        let start = e.mem.u32(file + 4) as usize;
        let end = (start + a[2] as usize).min(bytes.len());
        assert!([4, 32].contains(&a[2]));
        if start < end {
            e.mem.write(a[1], &bytes[start..end]);
        }
        e.mem.set_u32(file + 4, end as u32);
        if start < end && end == bytes.len() {
            completed.set(completed.get() + 1);
        }
        ((end - start) as u32).into_ret()
    });
    e.register_double(CLOSE_FILE, move |e, a| {
        assert_eq!(a, &[file, 1]);
        assert_eq!(e.mem.u32(file + 4), e.mem.u32(file + 8));
        e.mem.set_u8(file + 0xc, 1);
        file.into_ret()
    });
    file
}

fn type_data(e: &mut Engine, count: Option<u32>) -> Vec<u8> {
    let Some(count) = count else {
        return Vec::new();
    };
    let mut bytes = count.to_le_bytes().to_vec();
    for i in 0..count {
        let geometry = shape(e);
        for word in [
            700 + i * 19,
            (89.171_89 + i as f32 * 11.0).to_bits(),
            (73.338_76 + i as f32 * 19.0).to_bits(),
            0.125f32.to_bits(),
            0.234_49f32.to_bits(),
            0.717_82f32.to_bits(),
            0.953_76f32.to_bits(),
            geometry.addr(),
        ] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    bytes
}

fn instance_words(i: u32) -> [u32; 8] {
    let [x, y, z, angle, scale] = [
        [73.114_99f32, -130.145_84, 0.601_542, 0.170_719, 0.818_273],
        [109.655_58, 101.399_635, -27.013_395, -2.812_437, 2.691_27],
        [130.470_58, 103.485_405, -63.598_545, 3.532_189, 1.511_24],
        [-170.232_67, 60.701_24, -98.133_42, -4.549_23, 3.511_89],
    ][(i % 4) as usize];
    [
        x.to_bits(),
        y.to_bits(),
        z.to_bits(),
        angle.to_bits(),
        scale.to_bits(),
        0x957 + i * 7,
        0x459 + i,
        0x6b6b_6b00 | (i % 2),
    ]
}

fn block_data(case: u32) -> Vec<u8> {
    if case == 0 {
        return Vec::new();
    }
    let groups: &[(u32, u32)] = match case {
        1 => &[],
        2 => &[(1, 1)],
        _ => &[(0, 0), (1, 5), (0, 2), (1, 2)],
    };
    let mut bytes = (groups.len() as u32).to_le_bytes().to_vec();
    let mut index = 0;
    for &(tree_type, count) in groups {
        bytes.extend_from_slice(&tree_type.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        for _ in 0..count {
            for word in instance_words(index) {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
            index += 1;
        }
    }
    bytes
}

fn unoccupied_block(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    e.set(this.at(BGSDistantTreeBlock::groups), SimpleArray::size, 0);
    for field in [
        BGSDistantTreeBlock::instances,
        BGSDistantTreeBlock::groups_by_type,
    ] {
        let map = this.at(field);
        let buckets = e.get(map, TreeMap::buckets).addr();
        let count = e.get(map, TreeMap::bucket_count);
        e.mem.write(buckets, &vec![0; (4 * count) as usize]);
        e.set(map, TreeMap::size, 0);
    }
}

fn tree_reader_diff(diff: Diff) -> Diff {
    tree_io_diff(diff)
        .local_at(0x0046_2d80, 1, 4)
        .local_at(0x0062_40d0, 0, TreeInstance::SIZE)
        .local_at(0x0068_15c0, 0, TreeInstance::SIZE)
}

#[test]
fn reads_empty_single_and_multitype_files_with_split_groups() {
    let completed = Rc::new(Cell::new(0));
    let done = completed.clone();
    Diff::new(entry!(
        0x006f_8b40,
        tree_block::read_tree_block(Ptr<BGSDistantTreeBlock>, u32)
    ))
    .with_fixture(tree_reader_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        let this = World::new(e).trees[0];
        unoccupied_block(e, this);
        e.register(MAX_TREE_INSTANCES, |_, _| 3u32.into_ret());
        install_free(e);
        let file = file_fixture(e, block_data(case.word(0)), done.clone());
        vec![this.addr(), file]
    })
    .run()
    .assert_same();
    assert!(completed.get() > 0);
}

#[test]
fn reads_zero_one_or_several_tree_types_and_builds_their_data() {
    let completed = Rc::new(Cell::new(0));
    let built = Rc::new(Cell::new(0));
    let seen = (completed.clone(), built.clone());
    Diff::new(entry!(0x006f_8f80, tree_block::read_tree_types(u32)))
        .with_fixture(tree_reader_diff)
        .translation_calls_plainly(&[0x0040_19d0])
        .ignore_calls(&[0x00ec_6054])
        .inputs(&[Input::Of(&[0, 1, 2, 4])])
        .setup(move |e, case| {
            World::new(e);
            geometry_services(e, 3, false, seen.1.clone());
            let count = case.word(0).checked_sub(1);
            let data = type_data(e, count);
            let file = file_fixture(e, data, seen.0.clone());
            vec![file]
        })
        .run()
        .assert_same();
    assert!(completed.get() > 0 && built.get() > 0);
}

#[test]
fn adds_to_available_groups_or_creates_groups_at_capacity() {
    let warnings = Rc::new(Cell::new(0));
    let seen = warnings.clone();
    Diff::new(entry!(
        0x006f_8470,
        tree_block::add_tree(Ptr<BGSDistantTreeBlock>, u32, Ptr<TreeInstance>)
    ))
    .with_fixture(tree_io_diff)
    .family(&extra_data::EXTRA_DATA)
    .ignore_calls(&[0x0040_1020])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .expect_stops(|case| case.word(0) <= 1 && case.word(2) == 2)
    .setup(move |e, case| {
        let this = World::new(e).trees[0];
        let kind = case.word(0);
        let max = case.word(1);
        let state = case.word(2);
        if state != 0 {
            let map = this.at(BGSDistantTreeBlock::groups_by_type);
            let buckets = e.get(map, TreeMap::buckets).addr();
            let item = Ptr::new(e.mem.u32(buckets + 4));
            e.set(item, TreeMapItem::value, 0);
        }
        if state == 2 {
            e.register(MEMORY_MANAGER_ALLOCATE, |_, _| 0u32.into_ret());
        }
        install_reallocate(e);
        e.register_double(MAX_TREE_INSTANCES, move |_, _| max.into_ret());
        let seen = seen.clone();
        e.register_double(PRINT_WARNING, move |_, a| {
            assert!(kind >= 2);
            assert_eq!(a, &[0x0106_de40, kind]);
            seen.set(seen.get() + 1);
            Ret::default()
        });
        let instance = storage(e, TreeInstance::SIZE);
        for (i, word) in instance_words(7).into_iter().enumerate() {
            e.mem.set_u32(instance + i as u32 * 4, word);
        }
        vec![this.addr(), kind, instance]
    })
    .run()
    .assert_same();
    assert!(warnings.get() > 0);
}

#[test]
fn runs_tree_load_task_when_the_file_exists_and_task_is_live() {
    let completed = Rc::new(Cell::new(0));
    let done = completed.clone();
    Diff::new(entry!(
        0x006f_9570,
        tree_block::run_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
    ))
    .with_fixture(tree_reader_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let world = World::new(e);
        let this = load_task(e, &world);
        unoccupied_block(e, world.trees[0]);
        unoccupied_block(e, world.trees[1]);
        e.set(this, BGSDistantTreeBlockLoadTask::file_exists, 0x6b);
        e.set(
            this,
            BGSDistantTreeBlockLoadTask::canceled,
            case.word(1) as u8,
        );
        e.mem.set_u32(this.addr() + 0x28, 0xc0ad_d340);
        e.register(MAX_TREE_INSTANCES, |_, _| 3u32.into_ret());
        install_free(e);
        let file = file_fixture(e, block_data(3), done.clone());
        let replacement = world.trees[1];
        e.register_double(CLOSE_FILE, move |e, words| {
            assert_eq!(words, &[file, 1]);
            assert_eq!(e.mem.u32(file + 4), e.mem.u32(file + 8));
            e.mem.set_u8(file + 0xc, 1);
            e.mem.set_u8(
                file + 0xd,
                e.get(this, BGSDistantTreeBlockLoadTask::file_exists),
            );
            e.set(this, BGSDistantTreeBlockLoadTask::block, replacement);
            file.into_ret()
        });
        let opened = if case.word(0) == 0 { 0 } else { file };
        e.register_double(FILE_FINDER_GET_FILE_OV2, move |_, a| {
            assert_eq!(a, &[0xc0ad_d340, 0, 0x800, 1]);
            opened.into_ret()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(completed.get() > 0);
}

#[test]
fn allocates_static_data_with_world_specific_atlas_and_optional_type_file() {
    let builds = Rc::new(Cell::new(0));
    let atlases = Rc::new(Cell::new([0; 2]));
    let completions = Rc::new(Cell::new(0));
    let seen = (builds.clone(), atlases.clone(), completions.clone());
    Diff::new(entry!(0x006f_77a0, tree_block::allocate_static_data(u32)))
        .with_fixture(tree_reader_diff)
        .translation_calls_plainly(&[0x0040_19d0])
        .ignore_calls(&[0x00ec_6054])
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x24, 0x1c]),
        ])
        .expect_stops(|case| case.word(3) != 0)
        .setup(move |e, case| {
            World::new(e);
            geometry_services(e, 3, false, seen.0.clone());
            let failed_size = case.word(3);
            ni_allocator(e, move |e, size| {
                if size == failed_size {
                    0
                } else {
                    storage(e, size)
                }
            });
            install_formatter(e);
            e.map(0x011c_16bc, 4);
            for (at, text) in [
                (0x0106_dddc, b"TreeSwampLOD.dds\0".as_slice()),
                (0x0106_ddf0, b"DLC4\0".as_slice()),
                (0x0106_ddf8, b"TreeDeadLOD.dds\0".as_slice()),
            ] {
                e.map(at, text.len() as u32);
                e.mem.write(at, text);
            }
            let swamp = case.word(0) == 1;
            let type_file = case.word(1) == 1;
            let texture_loaded = case.word(2) == 1;
            let name = if swamp {
                b"DLC4PointLookout\0".as_slice()
            } else {
                b"Wasteland\0".as_slice()
            };
            let world = install_world_name(e, &[name]);
            let types = type_data(e, Some(2));
            let file = file_fixture(e, types, seen.2.clone());
            e.register_double(FILE_FINDER_GET_FILE, move |e, a| {
                let name = if swamp {
                    "DLC4PointLookout"
                } else {
                    "Wasteland"
                };
                assert_eq!(
                    read_c_string(e, a[0]),
                    format!(r"Data\Meshes\Landscape\LOD\{name}\Trees\TreeTypes.lst")
                );
                assert_eq!(&a[1..], &[0, 0x800]);
                if type_file { file } else { 0 }.into_ret()
            });
            let atlases = seen.1.clone();
            e.register_double(TES_CREATE_TEXTURE_IMAGE, move |e, a| {
                assert_eq!(a[0], e.global::<u32>(TES));
                assert_eq!(&a[2..], &[TREE_ATLAS_TEXTURE, 1, 1]);
                let texture = if swamp {
                    "TreeSwampLOD.dds"
                } else {
                    "TreeDeadLOD.dds"
                };
                assert_eq!(
                    read_c_string(e, a[1]),
                    format!(r"\Data\Textures\Landscape\Trees\{texture}")
                );
                let mut counts = atlases.get();
                counts[usize::from(swamp)] += 1;
                atlases.set(counts);
                if texture_loaded {
                    let texture = shape(e);
                    e.mem.set_u32(a[2], texture.addr());
                }
                Ret::default()
            });
            e.register_double(PRINT_WARNING, move |_, a| {
                assert!(!texture_loaded);
                assert_eq!(a, &[0x0106_dd94]);
                Ret::default()
            });
            for (constructor, size) in [
                (TWO_SIDED_PROPERTY_CONSTRUCT, 0x24),
                (NI_ALPHA_PROPERTY_CONSTRUCT, 0x1c),
            ] {
                e.register_double(constructor, move |e, a| {
                    assert_eq!(e.mem.u8(TREE_STATIC_DATA_LOADED), 1);
                    e.mem.set_u32(a[0] + 4, 2);
                    e.mem.set_u32(a[0] + 8, size);
                    a[0].into_ret()
                });
            }
            for (setter, global, offset, expected) in [
                (TWO_SIDED_SET_MODE, TREE_SHARED_STENCIL, 0xc, 3),
                (ALPHA_SET_TESTING, TREE_SHARED_ALPHA, 0xc, 1),
                (ALPHA_SET_BLENDING, TREE_SHARED_ALPHA, 0x10, 0),
                (ALPHA_SET_THRESHOLD, TREE_SHARED_ALPHA, 0x14, 0x80),
                (ALPHA_SET_TEST_FUNCTION, TREE_SHARED_ALPHA, 0x18, 4),
            ] {
                e.register_double(setter, move |e, a| {
                    assert_eq!(a, &[e.global::<u32>(global), expected]);
                    e.mem.set_u32(a[0] + offset, a[1]);
                    Ret::default()
                });
            }
            vec![world]
        })
        .run()
        .assert_same();
    assert!(builds.get() > 0 && completions.get() > 0);
    assert!(atlases.get().iter().all(|&count| count > 0));
}

fn install_parent(e: &mut Engine, detach: Rc<Cell<u32>>) -> u32 {
    let obj = storage(e, 0x140);
    e.mem.set_u32(obj, PARENT_VTABLE);
    for offset in [0x18, 0x24, 0x2c, 0x30, 0x7c] {
        e.mem.set_u32(obj + offset, 0);
    }
    let mut slots = [0; 0x40];
    slots[slot_index(SLOT_ATTACH_CHILD)] = ATTACH_GEOMETRY;
    slots[slot_index(SLOT_DETACH_CHILD)] = DETACH_GEOMETRY;
    slots[slot_index(SLOT_UPDATE_UPWARD)] = UPDATE_UPWARD;
    e.put_vtable(PARENT_VTABLE, &slots);
    e.set_global(0x011d_86bc, obj);
    e.register_double(DETACH_GEOMETRY, move |e, a| {
        assert_eq!(a[0], obj);
        assert_ne!(a[1], 0);
        e.mem.set_u32(a[1] + 0x18, 0);
        detach.set(detach.get() + 1);
        Ret::default()
    });
    e.register_double(ATTACH_GEOMETRY, move |e, a| {
        assert_eq!(a[0], obj);
        assert_eq!(a[2], 1);
        e.mem.set_u32(a[1] + 0x18, obj);
        let count = e.mem.u32(obj + 0x7c);
        e.mem.set_u32(obj + 0x80 + 4 * count, a[1]);
        e.mem.set_u32(obj + 0x7c, count + 1);
        count.into_ret()
    });
    e.register(UPDATE_UPWARD, |e, a| {
        let count = e.mem.u32(a[0] + 0x30);
        e.mem.set_u32(a[0] + 0x30, count + 1);
        Ret::default()
    });
    obj
}

fn fill_group_instances(e: &mut Engine, group: Ptr<TreeGroup>, count: u32) {
    let data = storage(e, TreeInstance::SIZE * count.max(1));
    for i in 0..count {
        for (word, value) in instance_words(i).into_iter().enumerate() {
            e.mem
                .set_u32(data + i * TreeInstance::SIZE + word as u32 * 4, value);
        }
    }
    let instances = group.at(TreeGroup::instances);
    e.set(instances, SimpleArray::vtable, TREE_INSTANCE_ARRAY_VTABLE);
    e.set(instances, SimpleArray::data, data);
    e.set(instances, SimpleArray::size, count);
    e.set(instances, SimpleArray::capacity, count);
}

#[test]
fn constructs_group_with_empty_geometry_and_instances() {
    Diff::new(entry!(
        0x006f_8650,
        tree_block::construct_group(Ptr<TreeGroup>) -> Ptr<TreeGroup>
    ))
    .family(&DISTANT_TERRAIN)
    .family(&animation::ANIMATION)
    .setup(|e, _| vec![storage(e, TreeGroup::SIZE)])
    .run()
    .assert_same();
}

fn group_destructor_fixture(diff: Diff, deleting: bool, seen: Rc<Cell<[u32; 2]>>) -> Diff {
    diff.family_with_doubles(&DISTANT_TERRAIN)
        .family_with_doubles(&draw_f::DRAW_F)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 4])])
        .setup(move |e, case| {
            World::new(e);
            let group = Ptr::new(storage(e, TreeGroup::SIZE));
            let flags = case.word(0);
            let size = case.word(1);
            fill_group_instances(e, group, size);
            let geometry = shape(e);
            e.set(group, TreeGroup::geometry, geometry);
            let array = group.at(TreeGroup::instances);
            let buffer = e.get(array, SimpleArray::data);
            let seen = seen.clone();
            e.register_double(MEMORY_MANAGER_FREE, move |e, a| {
                let mut counts = seen.get();
                if a[1] == group.addr() {
                    assert!(deleting && flags & 1 != 0);
                    assert_eq!(e.get(array, SimpleArray::data), 0);
                    assert_eq!(e.mem.u32(geometry.addr() + 4), 7);
                    counts[1] += 1;
                } else {
                    assert_eq!(a[1], buffer);
                    assert_eq!(e.mem.u32(geometry.addr() + 4), 8);
                    counts[0] += 1;
                }
                seen.set(counts);
                e.mem.free(a[1]);
                Ret::default()
            });
            if deleting {
                vec![group.addr(), flags]
            } else {
                vec![group.addr()]
            }
        })
}

#[test]
fn destroy_group_matches_translation() {
    let reached = Rc::new(Cell::new([0; 2]));
    let seen = reached.clone();
    Diff::new(entry!(
        0x006f_8830,
        tree_block::destroy_group(Ptr<TreeGroup>)
    ))
    .with_fixture(|diff| group_destructor_fixture(diff, false, seen))
    .run()
    .assert_same();
    let [buffer, group] = reached.get();
    assert!(buffer > 0);
    assert_eq!(group, 0);
}

#[test]
fn delete_group_matches_translation() {
    let reached = Rc::new(Cell::new([0; 2]));
    let seen = reached.clone();
    Diff::new(entry!(
        0x006f_8800,
        tree_block::delete_group(Ptr<TreeGroup>, u32) -> Ptr<TreeGroup>
    ))
    .with_fixture(|diff| group_destructor_fixture(diff, true, seen))
    .run()
    .assert_same();
    let [buffer, group] = reached.get();
    assert!(buffer > 0);
    assert!(group > 0);
}

#[test]
fn clears_groups_and_detaches_only_groups_that_have_geometry() {
    let detaches = Rc::new(Cell::new(0));
    let unlinks = Rc::new(Cell::new(0));
    let reached = detaches.clone();
    let unlinked = unlinks.clone();
    Diff::new(entry!(
        0x006f_86e0,
        tree_block::clear_groups(Ptr<BGSDistantTreeBlock>)
    ))
    .with_fixture(tree_io_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        let this = World::new(e).trees[0];
        let groups = this.at(BGSDistantTreeBlock::groups);
        let mode = case.word(0);
        e.set(groups, SimpleArray::size, mode.min(2));
        let data = e.get(groups, SimpleArray::data);
        let group = Ptr::new(e.mem.u32(data + 4));
        fill_group_instances(e, group, 3);
        install_parent(e, reached.clone());
        install_free(e);
        if mode == 3 {
            let geometry = e.get(group, TreeGroup::geometry);
            e.put_vtable(GEOMETRY_VTABLE, &[0, SET_BOUND]);
            e.mem.set_u32(geometry.addr(), GEOMETRY_VTABLE);
            e.mem.set_u32(geometry.addr() + 4, 1);
            let unlinked = unlinked.clone();
            e.register_double(SET_BOUND, move |e, a| {
                assert_eq!(a[0], geometry.addr());
                e.mem.set_u32(data + 4, 0);
                e.mem.free(geometry.addr());
                unlinked.set(unlinked.get() + 1);
                Ret::default()
            });
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(detaches.get() > unlinks.get() && unlinks.get() > 0);
}

fn add_queued_ids(e: &mut Engine, block: Ptr<BGSDistantTreeBlock>, count: u32) {
    e.with_stack(4, |e, id| {
        for i in 0..count {
            e.mem
                .set_u32(id.addr(), if i % 2 == 0 { TREE_ID } else { TREE_ID + i });
            let queue = block.at(BGSDistantTreeBlock::trees_queued_to_hide);
            append_word(e, &[queue.addr(), id.addr()]);
        }
    });
}

#[test]
fn hides_queued_instance_ids_and_releases_the_queue() {
    Diff::new(entry!(
        0x006f_9300,
        tree_block::hide_queued_trees(Ptr<BGSDistantTreeBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&pathing::PATHING)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let block = World::new(e).trees[0];
        add_queued_ids(e, block, case.word(0));
        vec![block.addr()]
    })
    .run()
    .assert_same();
}

fn shader_property(e: &mut Engine, this: u32, count: u32) {
    let mut slots = [0; 0x24];
    slots[slot_index(SLOT_PROPERTY_KIND)] = PROPERTY_KIND;
    e.put_vtable(PROPERTY_VTABLE, &slots);
    e.mem.set_u32(this, PROPERTY_VTABLE);
    e.mem.set_u32(this + 4, 2);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x60, count);
    let buffer = storage(e, count.max(1) * 0x20);
    e.mem.set_u32(this + 0x64, buffer);
    e.register(PROPERTY_KIND, |_, _| 3u32.into_ret());
}

fn bound_diff(diff: Diff) -> Diff {
    tree_io_diff(diff)
        .family_with_doubles(&culling::CULLING)
        .family_with_doubles(&scripts::SCRIPTS)
        .translation_calls_plainly(&[0x0040_19d0])
        .ignore_calls(&[0x00ec_6054])
        .local_at(0x0062_40d0, 0, 16)
        .local_at(0x0068_15c0, 0, 16)
        .local_at(0x0041_6870, 0, 12)
        .local_at(0x0043_9ef0, 0, 12)
        .local_at(0x0043_9ef0, 1, 12)
        .local_at(0x0043_9ef0, 2, 12)
        .local_at(0x0053_d280, 0, 12)
        .local_at(0x0053_d280, 1, 12)
        .local_at(0x0043_9e90, 0, 12)
        .local_at(0x0043_9e90, 1, 12)
        .local_at(0x0043_9e90, 2, 12)
        .local_at(0x0045_7990, 0, 12)
        .local_at(0x004a_51d0, 0, 16)
        .local_at(0x004a_51d0, 1, 12)
}

const GEOMETRY_BOUND: u32 = 0x70;
const UPDATE_COUNT: u32 = 0x50;

fn install_bound_geometry(e: &mut Engine, geometry: u32, radius: f32, observed: Rc<Cell<u32>>) {
    let mesh_bound = storage(e, NiBound::SIZE);
    e.mem.set_f32(mesh_bound + 0xc, radius);
    e.mem.set_u32(geometry, GEOMETRY_VTABLE);
    let mut slots = [0; 0x40];
    slots[slot_index(SLOT_GET_GEOMETRY_BOUND)] = GET_BOUND;
    slots[slot_index(SLOT_SET_GEOMETRY_BOUND)] = SET_BOUND;
    slots[slot_index(SLOT_UPDATE_DOWNWARD)] = UPDATE_DOWNWARD;
    slots[slot_index(SLOT_APPLY_PROPERTIES)] = PROPERTIES_DOWNWARD;
    e.put_vtable(GEOMETRY_VTABLE, &slots);
    e.mem.set_u32(geometry + GEOMETRY_BOUND, mesh_bound);
    e.register_double(GET_BOUND, move |e, a| {
        observed.set(observed.get() + 1);
        e.mem.u32(a[0] + GEOMETRY_BOUND).into_ret()
    });
    e.register(SET_BOUND, |e, a| {
        for (i, &word) in a[1..].iter().enumerate() {
            e.mem.set_u32(a[0] + 0xd0 + i as u32 * 4, word);
        }
        Ret::default()
    });
    e.register(UPDATE_DOWNWARD, |e, a| {
        assert_eq!(a[2], 0);
        let mut data = [0; 9];
        e.mem.read(a[1], &mut data);
        assert_eq!(data, [0; 9]);
        let count = e.mem.u32(a[0] + UPDATE_COUNT);
        e.mem.set_u32(a[0] + UPDATE_COUNT, count + 1);
        Ret::default()
    });
    e.register(PROPERTIES_DOWNWARD, |e, a| {
        assert_ne!(a[1], 0);
        e.mem.set_u32(a[0] + 0x54, e.mem.u32(a[1]));
        Ret::default()
    });
}

#[test]
fn computes_full_group_bounds_from_asymmetric_instance_positions() {
    let seen = Rc::new(Cell::new(0));
    let reached = seen.clone();
    Diff::new(entry!(
        0x006f_8910,
        tree_block::group_bound(
            Ptr<BGSDistantTreeBlock>,
            Ptr<NiBound>,
            Ptr<TreeGroup>,
        ) -> Ptr<NiBound>
    ))
    .with_fixture(bound_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(move |e, case| {
        let world = World::new(e);
        let group = Ptr::new(storage(e, TreeGroup::SIZE));
        let size = case.word(0);
        fill_group_instances(e, group, size);
        let geometry = shape(e);
        let radius = if case.word(1) == 0 {
            109.137_51
        } else {
            0.000_087_991_12
        };
        install_bound_geometry(e, geometry.addr(), radius, reached.clone());
        e.set(group, TreeGroup::geometry, geometry);
        vec![
            world.trees[0].addr(),
            storage(e, NiBound::SIZE),
            group.addr(),
        ]
    })
    .run()
    .assert_same();
    assert!(seen.get() > 0);
}

#[test]
fn sets_visible_hidden_and_unused_shader_records_with_count_clamping() {
    let counts = Rc::new(Cell::new([0; 3]));
    let reached = counts.clone();
    Diff::new(entry!(
        0x006f_90a0,
        tree_block::setup_shader_property(Ptr<BGSDistantTreeBlock>, u32, Ptr<TreeGroup>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&pathing::PATHING)
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 3, 5])])
    .setup(move |e, case| {
        World::new(e);
        let count = case.word(0);
        let group = Ptr::new(storage(e, TreeGroup::SIZE));
        fill_group_instances(e, group, count);
        e.register(MAX_TREE_INSTANCES, |_, _| 4u32.into_ret());
        let property = storage(e, 0x68);
        shader_property(e, property, 4);
        let reached = reached.clone();
        let next = Cell::new(0);
        e.register_double(COSINE, move |_, words| {
            let index = next.get();
            assert!(index < 4);
            next.set(index + 1);
            let mut counts = reached.get();
            counts[if index >= count {
                2
            } else {
                (index % 2) as usize
            }] += 1;
            reached.set(counts);
            let angle = f64::take(words, &mut 0);
            let expected = if index < count {
                f64::from(f32::from_bits(instance_words(index)[3]))
            } else {
                0.0
            };
            assert_eq!(angle, expected);
            angle.cos().into_ret()
        });
        e.register(SINE, |_, a| f64::take(a, &mut 0).sin().into_ret());
        vec![0, property, group.addr()]
    })
    .run()
    .assert_same();
    assert!(counts.get().iter().all(|&count| count > 0));
}

#[test]
fn updates_only_stale_shader_properties_that_are_present() {
    let reads = Rc::new(Cell::new(0));
    let seen = reads.clone();
    Diff::new(entry!(
        0x006f_91a0,
        tree_block::update_shader_properties(Ptr<BGSDistantTreeBlock>)
    ))
    .family(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family(&pathing::PATHING)
    .family(&cell_refs::CELL_REFS)
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let this = World::new(e).trees[0];
        let groups = this.at(BGSDistantTreeBlock::groups);
        let data = e.get(groups, SimpleArray::data);
        let first = Ptr::new(e.mem.u32(data));
        let second = Ptr::new(e.mem.u32(data + 4));
        e.set(first, TreeGroup::shader_current, 0);
        e.set(second, TreeGroup::shader_current, case.word(0) as u8);
        let geometry = e.get(second, TreeGroup::geometry);
        e.mem.set_u32(geometry.addr() + 0x24, 0);
        let replacement = shape(e);
        e.mem.set_u32(replacement.addr() + 0x24, 0);
        if case.word(1) == 1 {
            let property = storage(e, 0x68);
            shader_property(e, property, 4);
            let list_node = storage(e, 0xc);
            e.mem.set_u32(list_node, 0);
            e.mem.set_u32(list_node + 4, 0);
            e.mem.set_u32(list_node + 8, property);
            e.mem.set_u32(replacement.addr() + 0x24, list_node);
            fill_group_instances(e, second, 3);
        }
        let seen = seen.clone();
        let current = case.word(0);
        e.register_double(SHADER_PROPERTY_TYPE, move |e, _| {
            assert_eq!(current, 0);
            e.set(second, TreeGroup::geometry, replacement);
            seen.set(seen.get() + 1);
            3u32.into_ret()
        });
        e.register(MAX_TREE_INSTANCES, |_, _| 4u32.into_ret());
        e.register(COSINE, |_, a| f64::take(a, &mut 0).cos().into_ret());
        e.register(SINE, |_, a| f64::take(a, &mut 0).sin().into_ret());
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(reads.get() > 0);
}

#[test]
fn attaches_tree_geometry_and_shader_buffers_once_then_hides_queued_ids() {
    let computed = Rc::new(Cell::new(0));
    let geometry_swaps = Rc::new(Cell::new(0));
    let rounded = Rc::new(Cell::new([None, None]));
    let reached = computed.clone();
    let swapped = geometry_swaps.clone();
    let radii = rounded.clone();
    Diff::new(entry!(
        0x006f_8c40,
        tree_block::attach_tree_block(Ptr<BGSDistantTreeBlock>)
    ))
    .with_fixture(bound_diff)
    .family(&extra_data::EXTRA_DATA)
    .family(&game_update::GAME_UPDATE)
    .family(&interface::INTERFACE)
    .family(&cell_refs::CELL_REFS)
    .local_at(0x0043_d410, 0, 9)
    .local_at(0x00a5_9c60, 1, 9)
    .local_at(UPDATE_DOWNWARD, 1, 9)
    .local_at(0x006f_8910, 1, NiBound::SIZE)
    .local_at(0x00a5_e3a0, 1, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .expect_stops(|case| case.word(0) >= 4)
    .setup(move |e, case| {
        let world = World::new(e);
        let this = world.trees[0];
        let mode = case.word(0);
        e.set(this, BGSDistantTreeBlock::loaded, u8::from(mode != 0));
        e.set(this, BGSDistantTreeBlock::attached, u8::from(mode == 1));
        add_queued_ids(e, this, 3);
        let groups = this.at(BGSDistantTreeBlock::groups);
        let data = e.get(groups, SimpleArray::data);
        if mode == 2 {
            e.set(groups, SimpleArray::size, 0);
        }
        for i in 0..2 {
            let group = Ptr::new(e.mem.u32(data + 4 * i));
            fill_group_instances(e, group, 2 + i);
        }
        install_parent(e, Rc::new(Cell::new(0)));
        e.map(0x011f_4000, 0x2000);
        e.register(GET_CURRENT_THREAD_ID, |_, _| 7u32.into_ret());
        e.register(MAX_TREE_INSTANCES, |_, _| 4u32.into_ret());
        ni_allocator(e, move |e, size| {
            if (mode == 4 && size == 0xd8) || (mode == 5 && size == 0x68) {
                0
            } else {
                storage(e, size)
            }
        });
        let node = e.get(this, BGSDistantTreeBlock::node);
        let world_root = shape(e);
        e.mem.set_u32(world_root.addr() + UPDATE_COUNT, 0);
        install_bound_geometry(e, world_root.addr(), 15.11, reached.clone());
        let manager = e.get(node, BGSTerrainNode::manager);
        e.mem.set_u32(manager.addr() + 8, world_root.addr());
        for at in [TREE_SHARED_STENCIL, TREE_SHARED_ALPHA] {
            let property = storage(e, 0x68);
            shader_property(e, property, 4);
            e.set_global(at, property);
        }
        let reached = reached.clone();
        let swapped = swapped.clone();
        let radii = radii.clone();
        let geometry_index = Cell::new(0);
        e.register_double(RESIZABLE_TRI_SHAPE_CONSTRUCT, move |e, a| {
            assert!(mode >= 3);
            assert_ne!(a[1], 0);
            let item = geometry_index.get();
            geometry_index.set(item + 1);
            e.mem.set_u32(a[0] + 4, 2);
            for offset in [0x18, 0x24, 0x2c, UPDATE_COUNT, 0x54] {
                e.mem.set_u32(a[0] + offset, 0);
            }
            e.mem.set_u32(a[0] + 0x68, a[1]);
            install_bound_geometry(e, a[0], 91.447_25 + 19.7 * item as f32, reached.clone());
            if mode == 3 && item == 0 {
                let group = Ptr::new(e.mem.u32(data));
                let original = Ptr::new(a[0]);
                let replacement = shape(e);
                e.mem.set_u32(replacement.addr() + UPDATE_COUNT, 0);
                install_bound_geometry(e, replacement.addr(), 76.0, reached.clone());
                let reached = reached.clone();
                let swapped = swapped.clone();
                e.register_double(GET_BOUND, move |e, words| {
                    if words[0] == original.addr() && e.get(group, TreeGroup::geometry) == original
                    {
                        e.set(group, TreeGroup::geometry, replacement);
                        swapped.set(swapped.get() + 1);
                    }
                    reached.set(reached.get() + 1);
                    e.mem.u32(words[0] + GEOMETRY_BOUND).into_ret()
                });
            }
            if item == 1 {
                let radii = radii.clone();
                e.register_double(SET_BOUND, move |e, a| {
                    let precision = usize::from(engine_core::x87::control_word() & 0x300 != 0);
                    let mut bits = radii.get();
                    if let Some(previous) = bits[precision] {
                        assert_eq!(previous, a[4]);
                    }
                    bits[precision] = Some(a[4]);
                    radii.set(bits);
                    for (i, &word) in a[1..].iter().enumerate() {
                        e.mem.set_u32(a[0] + 0xd0 + i as u32 * 4, word);
                    }
                    Ret::default()
                });
            }
            a[0].into_ret()
        });
        e.register(DISTANT_TREE_CONSTRUCT, |e, a| {
            shader_property(e, a[0], 4);
            a[0].into_ret()
        });
        e.register(NI_AV_OBJECT_ATTACH_PROPERTY, |e, a| {
            let geometry = a[0];
            let property = a[1];
            let item = storage(e, 12);
            e.mem.set_u32(item, e.mem.u32(geometry + 0x24));
            e.mem.set_u32(item + 8, property);
            e.mem.set_u32(geometry + 0x24, item);
            let count = e.mem.u32(geometry + 0x2c);
            e.mem.set_u32(geometry + 0x2c, count + 1);
            e.mem.set_u32(property + 4, e.mem.u32(property + 4) + 1);
            Ret::default()
        });
        e.register(SHADER_MANAGER_PREPARE_OBJECT, |e, a| {
            assert_eq!(&a[1..], &[0, 0]);
            e.mem.set_u32(a[0] + 0x48, 0);
            Ret::default()
        });
        super::trig_fixture::install_trig(e);
        vec![this.addr()]
    })
    .run()
    .assert_same();
    assert!(computed.get() > 0);
    assert!(geometry_swaps.get() > 0);
    let [main, worker] = rounded.get();
    assert_ne!(main.unwrap(), worker.unwrap());
}
