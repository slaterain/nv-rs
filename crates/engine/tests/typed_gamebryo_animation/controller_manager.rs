//! Differential tests for the controller manager family (`controller_manager` of `engine-typed`):
//! each typed function against its translation, on the same memory and inputs. The world is built
//! per test: managers, sequences, maps and palettes are plain blocks whose fields the code reads by
//! offset, and every callee is a double (or a typed member where the translation calls it plainly).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{controller_manager, ANIMATION};

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const ARRAY_FREE: u32 = 0x00a4_7600;
const OBJECT_POST_LINK_OBJECT: u32 = 0x00a8_9af0;
const SEQUENCE_ATTACH_TO_TARGET: u32 = 0x00a3_2c70;
const FIXED_STRING_FROM_CHARS: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const OBJECT_VTABLE: u32 = 0x0300_0000;
const DELETE_THIS: u32 = 0x0300_1004;
const DEACTIVATE: u32 = 0x0300_108c;
const MAP_VTABLE: u32 = 0x0300_2000;
const HASH_FUNCTION: u32 = 0x0300_2004;
const DELETE_ITEM: u32 = 0x0300_2008;
const NEW_ITEM: u32 = 0x0300_2004;
const ITEM_SET: u32 = 0x00a6_e550;

/// A vtable at `vt` whose slot `slot` (a byte offset) holds `target`.
fn vtable(e: &mut Engine, vt: u32, slots: &[(u32, u32)]) {
    let mut table = vec![0u32; 0x100 / 4];
    for (slot, target) in slots {
        table[(slot / 4) as usize] = *target;
    }
    e.put_vtable(vt, &table);
}

/// A counted test object: vtable [`OBJECT_VTABLE`], reference count 1, 0x100 bytes.
fn object(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 4, 1);
    object
}

/// `InterlockedIncrement`/`Decrement` doubles that keep the count in memory.
fn counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

/// The object vtable with its `DeleteThis` slot and a double there.
fn deletable(e: &mut Engine) {
    vtable(e, OBJECT_VTABLE, &[(0x04, DELETE_THIS)]);
    e.register(DELETE_THIS, |_, _| Ret::default());
}

/// A string map: `buckets` buckets holding the items `(bucket, key, value)`; the copy flag as
/// given. Answers the map.
fn string_map(e: &mut Engine, buckets: u32, items: &[(u32, u32, u32)], copy: bool) -> u32 {
    let map = e.mem.alloc(0x14);
    let table = e.mem.alloc(4 * buckets.max(1));
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u8(map + 0x10, u8::from(copy));
    for (bucket, key, value) in items {
        let item = e.mem.alloc(12);
        e.mem.set_u32(item, e.mem.u32(table + 4 * bucket));
        e.mem.set_u32(item + 4, *key);
        e.mem.set_u32(item + 8, *value);
        e.mem.set_u32(table + 4 * bucket, item);
    }
    map
}

/// A 0x7c-byte manager block.
fn manager(e: &mut Engine) -> u32 {
    e.mem.alloc(0x7c)
}

/// Puts `elements` into the sequence array at `+0x34` (capacity `elements.len() + spare`).
fn set_sequences(e: &mut Engine, this: u32, elements: &[u32], spare: u16) -> u32 {
    let storage = e
        .mem
        .alloc(4 * (elements.len() as u32 + u32::from(spare)) + 4);
    let mut present = 0u16;
    for (index, element) in elements.iter().enumerate() {
        e.mem.set_u32(storage + 4 * index as u32, *element);
        if *element != 0 {
            present += 1;
        }
    }
    let array = this + 0x34;
    e.mem.set_u32(array + 4, storage);
    e.mem.set_u16(array + 8, elements.len() as u16 + spare);
    e.mem.set_u16(array + 0xa, elements.len() as u16);
    e.mem.set_u16(array + 0xc, present);
    e.mem.set_u16(array + 0xe, 10);
    storage
}

/// Puts `elements` into the active set at `+0x44`.
fn set_active(e: &mut Engine, this: u32, elements: &[u32]) -> u32 {
    let storage = e.mem.alloc(4 * elements.len() as u32 + 4);
    for (index, element) in elements.iter().enumerate() {
        e.mem.set_u32(storage + 4 * index as u32, *element);
    }
    let active = this + 0x44;
    e.mem.set_u32(active, storage);
    e.mem.set_u32(active + 4, elements.len() as u32);
    e.mem.set_u32(active + 8, elements.len() as u32);
    storage
}

#[test]
fn av_object_palette_scalar_deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a2_e1f0,
        controller_manager::av_object_palette_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

// The attach callee is a family member of its own world, so the family is not named here and
// it stays a stand-in.
#[test]
fn controller_manager_post_link_object_attaches_each_sequence() {
    Diff::new(entry!(
        0x00a2_e2e0,
        controller_manager::controller_manager_post_link_object(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(OBJECT_POST_LINK_OBJECT, |_, _| Ret::default());
        e.register(SEQUENCE_ATTACH_TO_TARGET, |_, _| Ret::default());
        let this = manager(e);
        e.mem.set_u32(this + 0x2c, 0x7700);
        let elements: &[u32] = match case.word(0) {
            0 => &[0x11, 0, 0x33],
            1 => &[],
            _ => &[0x21],
        };
        set_sequences(e, this, elements, 0);
        let stream = e.mem.alloc(4);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn deactivate_sequences_in_state_deactivates_the_sequences_in_state_4() {
    Diff::new(entry!(
        0x00a2_e420,
        controller_manager::deactivate_sequences_in_state(Ptr, f32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
    .setup(|e, case| {
        let this = manager(e);
        let sequences: Vec<u32> = (0..3).map(|_| object(e)).collect();
        let states = [[4u32, 1, 4], [0, 0, 0], [4, 4, 4], [1, 2, 3]][case.word(0) as usize];
        for (sequence, state) in sequences.iter().zip(states) {
            e.mem.set_u32(sequence + 0x44, state);
        }
        set_active(e, this, &sequences);
        vtable(e, OBJECT_VTABLE, &[(0x8c, DEACTIVATE)]);
        e.register(DEACTIVATE, |_, _| Ret::default());
        vec![this, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn string_pointer_map_destructor_frees_copied_keys_and_clears_each_map() {
    Diff::new(entry!(
        0x00a2_e460,
        controller_manager::string_pointer_map_destructor(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        let map = match case.word(0) {
            0 => string_map(e, 3, &[(0, 0xa0, 1), (0, 0xa1, 2), (2, 0xa2, 3)], true),
            1 => string_map(e, 2, &[(1, 0xa0, 1)], false),
            _ => string_map(e, 0, &[], true),
        };
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn map_base_scalar_deleting_destructor_removes_all_and_deletes() {
    Diff::new(entry!(
        0x00a2_e4d0,
        controller_manager::map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, 0, &[], false);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_map_scalar_deleting_destructor_removes_all_twice_and_deletes() {
    Diff::new(entry!(
        0x00a2_e510,
        controller_manager::pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, 0, &[], false);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn string_pointer_map_scalar_deleting_destructor_runs_the_body_and_deletes() {
    Diff::new(entry!(
        0x00a2_e550,
        controller_manager::string_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, 0, &[], false);
        vec![map, case.word(0)]
    })
    .goes_by_address(&[0x00a2_e460])
    .translation_calls_plainly(&[0x00a2_e460])
    .run()
    .assert_same();
}

#[test]
fn sequence_array_remove_all_releases_and_clears_every_element() {
    Diff::new(entry!(
        0x00a2_e620,
        controller_manager::sequence_array_remove_all(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(4 * 4);
        let kept = object(e);
        e.mem.set_u32(kept + 4, 2);
        let dropped = object(e);
        let elements: &[u32] = if case.word(0) == 0 {
            &[kept, 0, dropped]
        } else {
            &[0, 0, 0]
        };
        for (index, element) in elements.iter().enumerate() {
            e.mem.set_u32(storage + 4 * index as u32, *element);
        }
        e.mem.set_u32(array + 4, storage);
        e.mem.set_u16(array + 0xa, 3);
        e.mem.set_u16(array + 0xc, 2);
        vec![array]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_assign_chars_replaces_a_handle() {
    Diff::new(entry!(
        0x00a2_e750,
        controller_manager::fixed_string_assign_chars(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x9000, 0x2000, 0x3000]),
        Input::Of(&[0x3000, 0x4000]),
    ])
    .setup(|e, case| {
        e.map(EMPTY_FIXED_STRING, 4);
        e.set_global(EMPTY_FIXED_STRING, 0x9000u32);
        e.register(FIXED_STRING_FROM_CHARS, |_, a| (a[0] + 0x1000).into_ret());
        e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, case.word(0));
        vec![slot, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_map_base_scalar_deleting_destructor_removes_all_and_deletes() {
    Diff::new(entry!(
        0x00a2_e790,
        controller_manager::fixed_string_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, 0, &[], false);
        vec![map, case.word(0)]
    })
    .goes_by_address(&[0x00aa_01f0])
    .translation_calls_plainly(&[0x00aa_01f0])
    .run()
    .assert_same();
}

#[test]
fn default_av_object_palette_set_scene_stores_the_scene() {
    Diff::new(entry!(
        0x00a2_edf0,
        controller_manager::default_av_object_palette_set_scene(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x6600])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x1c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn default_av_object_palette_get_av_object_finds_a_name() {
    Diff::new(entry!(
        0x00a2_ee00,
        controller_manager::default_av_object_palette_get_av_object(Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x1004, 0x1008, 0x1005, 0x100c])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x1c);
        let table = e.mem.alloc(16);
        e.mem.set_u32(this + 0xc, 4);
        e.mem.set_u32(this + 0x10, table);
        for (handle, value) in [(0x1004u32, 0xau32), (0x1008, 0xb), (0x1005, 0xc)] {
            let item = e.mem.alloc(12);
            let slot = table + 4 * (handle % 4);
            e.mem.set_u32(item, e.mem.u32(slot));
            e.mem.set_u32(item + 4, handle);
            e.mem.set_u32(item + 8, value);
            e.mem.set_u32(slot, item);
        }
        let name = e.mem.alloc(4);
        e.mem.set_u32(name, case.word(0));
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_array_scalar_deleting_destructor_frees_the_elements() {
    Diff::new(entry!(
        0x00a2_eb80,
        controller_manager::sequence_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(ARRAY_FREE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(16);
        e.mem.set_u32(array + 4, storage);
        vec![array, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_map_remove_all_deletes_every_item() {
    Diff::new(entry!(
        0x00aa_01f0,
        controller_manager::fixed_string_map_remove_all(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        vtable(e, MAP_VTABLE, &[(0x08, DELETE_ITEM)]);
        e.register(DELETE_ITEM, |_, _| Ret::default());
        let map = if case.word(0) == 0 {
            string_map(
                e,
                3,
                &[(0, 0x1000, 0xa), (0, 0x1003, 0xb), (2, 0x1002, 0xc)],
                false,
            )
        } else {
            string_map(e, 0, &[], false)
        };
        e.mem.set_u32(map, MAP_VTABLE);
        e.mem.set_u32(map + 0xc, 3);
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_map_delete_item_replaces_the_key_and_frees_the_item() {
    Diff::new(entry!(
        0x00aa_0330,
        controller_manager::fixed_string_map_delete_item(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x4000])])
    .setup(|e, case| {
        e.map(EMPTY_FIXED_STRING, 4);
        e.set_global(EMPTY_FIXED_STRING, 0x9000u32);
        e.register(FIXED_STRING_FROM_CHARS, |_, _| 0x9000u32.into_ret());
        e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 4, case.word(0));
        e.mem.set_u32(item + 8, 0x77);
        vec![0, item]
    })
    .run()
    .assert_same();
}

#[test]
fn find_sequence_using_interpolator_walks_the_sequences() {
    Diff::new(entry!(
        0x00a2_e570,
        controller_manager::find_sequence_using_interpolator(Ptr, u32, bool) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x71, 0x99, 0x70]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        let this = manager(e);
        let with_interps = |e: &mut Engine, state: u32, interps: &[u32]| {
            let sequence = object(e);
            let array = e.mem.alloc(0x10 * interps.len() as u32 + 0x10);
            for (index, interpolator) in interps.iter().enumerate() {
                e.mem.set_u32(array + 0x10 * index as u32, *interpolator);
            }
            e.mem.set_u32(sequence + 0x14, array);
            e.mem.set_u32(sequence + 0xc, interps.len() as u32);
            e.mem.set_u32(sequence + 0x44, state);
            sequence
        };
        let idle = with_interps(e, 0, &[0x70, 0x71]);
        let busy = with_interps(e, 1, &[0, 0x80, 0x71]);
        set_sequences(e, this, &[0, idle, busy], 0);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_array_set_at_keeps_the_counts() {
    Diff::new(entry!(
        0x00a2_e680,
        controller_manager::sequence_array_set_at(Ptr, u32, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3, 4]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(0x00ec_658f, |_, _| Ret::default());
        e.map(0x011f_36a4, 8);
        e.mem.set_u32(0x011f_36a8, 0);
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(4 * 6);
        let old = object(e);
        e.mem.set_u32(storage, old);
        e.mem.set_u32(array + 4, storage);
        e.mem.set_u16(array + 8, 4);
        e.mem.set_u16(array + 0xa, 2);
        e.mem.set_u16(array + 0xc, 1);
        e.mem.set_u16(array + 0xe, 10);
        let holder = e.mem.alloc(4);
        if case.word(1) != 0 {
            let element = object(e);
            e.mem.set_u32(holder, element);
        }
        vec![array, case.word(0), holder]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_array_set_size_grows_shrinks_and_frees() {
    Diff::new(entry!(
        0x00a4_7770,
        controller_manager::sequence_array_set_size(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 6, 3])])
    .setup(|e, case| {
        silent_counting(e);
        deletable(e);
        e.register(0x00c1_d790, |e, a| {
            (e.mem.alloc(4 * a[0] + 8) + 4).into_ret()
        });
        e.register(ARRAY_FREE, |_, _| Ret::default());
        e.register(0x00ec_658f, |_, _| Ret::default());
        e.map(0x011f_36a4, 8);
        e.mem.set_u32(0x011f_36a8, 0);
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(4 * 3 + 8);
        let a = object(e);
        let b = object(e);
        e.mem.set_u32(storage, a);
        e.mem.set_u32(storage + 4, 0);
        e.mem.set_u32(storage + 8, b);
        e.mem.set_u32(array + 4, storage + 4);
        e.mem.set_u16(array + 8, 3);
        e.mem.set_u16(array + 0xa, 3);
        e.mem.set_u16(array + 0xc, 2);
        e.mem.set_u16(array + 0xe, 10);
        vec![array, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_map_set_at_updates_or_adds_an_item() {
    Diff::new(entry!(
        0x00a6_e980,
        controller_manager::fixed_string_map_set_at(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x1001, 0x1005]), Input::Of(&[0x55, 0x66])])
    .setup(|e, case| {
        vtable(e, MAP_VTABLE, &[(0x04, NEW_ITEM)]);
        e.register_double(NEW_ITEM, |e, _| e.mem.alloc(12).into_ret());
        e.register(ITEM_SET, |_, _| Ret::default());
        let map = string_map(e, 4, &[(1, 0x1001, 0xa)], false);
        e.mem.set_u32(map, MAP_VTABLE);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, case.word(0));
        vec![map, key, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn default_av_object_palette_set_av_object_removes_or_sets() {
    Diff::new(entry!(
        0x00a2_ee40,
        controller_manager::default_av_object_palette_set_av_object(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00aa_0250, |_, _| Ret::default());
        vtable(e, MAP_VTABLE, &[(0x04, NEW_ITEM)]);
        e.register_double(NEW_ITEM, |e, _| e.mem.alloc(12).into_ret());
        e.register(ITEM_SET, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        let table = e.mem.alloc(16);
        e.mem.set_u32(this + 0xc, 4);
        e.mem.set_u32(this + 0x10, table);
        e.mem.set_u32(this + 8, MAP_VTABLE);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, 0x1001);
        let object = if case.word(0) != 0 { 0x77 } else { 0 };
        vec![this, key, object]
    })
    .goes_by_address(&[0x00a6_e980])
    .translation_calls_plainly(&[0x00a6_e980])
    .run()
    .assert_same();
}

#[test]
fn default_av_object_palette_scalar_deleting_destructor_clears_the_map() {
    Diff::new(entry!(
        0x00a2_ee70,
        controller_manager::default_av_object_palette_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        let table = e.mem.alloc(4);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 0x10, table);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_01f0])
    .translation_calls_plainly(&[0x00aa_01f0])
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn fixed_string_map_scalar_deleting_destructor_clears_twice_and_deletes() {
    Diff::new(entry!(
        0x00a2_eb40,
        controller_manager::fixed_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, 0, &[], false);
        vec![map, case.word(0)]
    })
    .goes_by_address(&[0x00aa_01f0])
    .translation_calls_plainly(&[0x00aa_01f0])
    .run()
    .assert_same();
}

/// A stream object (0x5c4 bytes) whose input and output streams are 0x10-byte objects with the
/// given read and write function addresses and NIF version. Answers the stream.
fn stream_with(e: &mut Engine, read: u32, write: u32, version: u32) -> u32 {
    let stream = e.mem.alloc(0x5c4);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(input + 8, read);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 0xc, write);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    e.mem.set_u32(stream + 0xd8, version);
    stream
}

const WRITE: u32 = 0x0300_3000;
const READ: u32 = 0x0300_3100;
const SAVE_LINK_ID: u32 = 0x0300_3030;

#[test]
fn controller_manager_save_binary_writes_the_flag_the_count_and_the_links() {
    Diff::new(entry!(
        0x00a2_e9f0,
        controller_manager::controller_manager_save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(WRITE, |_, a| a[2].into_ret());
        e.register(SAVE_LINK_ID, |_, _| Ret::default());
        e.register(0x00a6_d730, |_, _| Ret::default());
        let stream = stream_with(e, 0, WRITE, 0);
        vtable(e, 0x0300_3200, &[(0x30, SAVE_LINK_ID)]);
        e.mem.set_u32(stream, 0x0300_3200);
        let this = manager(e);
        e.mem.set_u8(this + 0x68, (case.word(0) & 1) as u8);
        e.mem.set_u32(this + 0x78, 0x5151);
        let elements: &[u32] = match case.word(0) {
            0 => &[],
            1 => &[0x11, 0, 0x33],
            _ => &[0, 0],
        };
        set_sequences(e, this, elements, 0);
        vec![this, stream]
    })
    .local_at(WRITE, 1, 8)
    .local_at(WRITE, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn controller_manager_load_binary_reads_the_flag_and_the_palette() {
    Diff::new(entry!(
        0x00a2_eaa0,
        controller_manager::controller_manager_load_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068])])
    .setup(|e, case| {
        e.register(READ, |e, a| {
            e.mem.set_u8(a[1], 7);
            1u32.into_ret()
        });
        e.register(0x00a6_d5e0, |_, _| Ret::default());
        e.register(0x00a6_4670, |_, _| Ret::default());
        counting(e);
        deletable(e);
        let new_palette = object(e);
        e.register_double(0x00a6_4620, move |_, _| new_palette.into_ret());
        let old_palette = object(e);
        let this = manager(e);
        e.mem.set_u32(this + 0x78, old_palette);
        let stream = stream_with(e, READ, 0, case.word(0));
        vec![this, stream]
    })
    .local_at(READ, 1, 8)
    .local_at(READ, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn controller_manager_destructor_takes_the_manager_apart() {
    Diff::new(entry!(
        0x00a2_ebb0,
        controller_manager::controller_manager_destructor(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(0x00a4_1450, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_FREE, |_, _| Ret::default());
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(0x00a6_d290, |_, _| Ret::default());
        let this = manager(e);
        let sequence = object(e);
        set_sequences(e, this, &[sequence], 0);
        set_active(e, this, &[sequence]);
        if case.word(0) & 1 != 0 {
            let palette = object(e);
            e.mem.set_u32(this + 0x78, palette);
        }
        if case.word(0) & 2 != 0 {
            let listener = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x64, listener);
        }
        let blend_storage = e.mem.alloc(8);
        e.mem.set_u32(this + 0x6c, blend_storage);
        e.mem.set_u32(this + 0x74, 5);
        let map_table = e.mem.alloc(8);
        e.mem.set_u32(this + 0x58, map_table);
        vec![this]
    })
    .goes_by_address(&[0x00a2_e620, 0x00a2_e460])
    .translation_calls_plainly(&[0x00a2_e620, 0x00a2_e460])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_remove_sequence_hands_it_back_and_releases_it() {
    Diff::new(entry!(
        0x00a2_ec50,
        controller_manager::controller_manager_remove_sequence(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(0x00a4_7540, |e, a| {
            let storage = e.mem.u32(a[0] + 4);
            let element = e.mem.u32(storage + 4 * a[2]);
            e.mem.set_u32(storage + 4 * a[2], 0);
            e.mem.set_u32(a[1], element);
            e.mem.set_u32(element + 4, e.mem.u32(element + 4) + 1);
            Ret::default()
        });
        e.register(0x00e9_1fd0, |_, _| Ret::default());
        let this = manager(e);
        let first = object(e);
        let second = object(e);
        set_sequences(e, this, &[first, second], 0);
        set_active(e, this, &[first, second]);
        let wanted = [second, first, 0x1234][case.word(0) as usize];
        vec![this, wanted]
    })
    .goes_by_address(&[0x00a2_e7d0])
    .translation_calls_plainly(&[0x00a2_e7d0])
    .local_at(0x00a2_e7d0, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn detach_all_sequences_detaches_and_clears_every_sequence() {
    Diff::new(entry!(
        0x00a2_e9a0,
        controller_manager::detach_all_sequences(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        let this = manager(e);
        let first = object(e);
        let second = object(e);
        e.mem.set_u32(first + 0x40, this);
        e.mem.set_u32(second + 0x40, this);
        let elements: &[u32] = match case.word(0) {
            0 => &[],
            1 => &[first, 0, second],
            _ => &[0],
        };
        set_sequences(e, this, elements, 0);
        vec![this]
    })
    .goes_by_address(&[0x00a2_e620])
    .translation_calls_plainly(&[0x00a2_e620])
    .run()
    .assert_same();
}

#[test]
fn sequence_array_add_first_empty_fills_a_hole_or_appends() {
    Diff::new(entry!(
        0x00a2_ec90,
        controller_manager::sequence_array_add_first_empty(Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        silent_counting(e);
        e.register(0x00c1_d790, |e, a| {
            (e.mem.alloc(4 * a[0] + 8) + 4).into_ret()
        });
        e.register(ARRAY_FREE, |_, _| Ret::default());
        e.register(0x00ec_658f, |_, _| Ret::default());
        e.map(0x011f_36a4, 8);
        e.mem.set_u32(0x011f_36a8, 0);
        let this = e.mem.alloc(0x10);
        let elements: &[u32] = match case.word(0) {
            0 => &[0x11, 0, 0, 0x22, 0x33],
            1 => &[0x11, 0, 0x22, 0],
            2 => &[0x11],
            _ => &[],
        };
        let spare = match case.word(0) {
            2 => 0u16,
            _ => 3u16,
        };
        let storage = e
            .mem
            .alloc(4 * (elements.len() as u32 + u32::from(spare)) + 8);
        let mut present = 0u16;
        for (index, element) in elements.iter().enumerate() {
            e.mem.set_u32(storage + 4 * index as u32, *element);
            if *element != 0 {
                present += 1;
            }
        }
        e.mem.set_u32(this + 4, storage);
        e.mem.set_u16(this + 8, elements.len() as u16 + spare);
        e.mem.set_u16(this + 0xa, elements.len() as u16);
        e.mem.set_u16(this + 0xc, present);
        e.mem.set_u16(this + 0xe, 10);
        let holder = e.mem.alloc(4);
        if case.word(1) != 0 {
            let element = object(e);
            e.mem.set_u32(holder, element);
        }
        vec![this, holder]
    })
    .goes_by_address(&[0x00a2_e680, 0x00a4_7770])
    .translation_calls_plainly(&[0x00a2_e680, 0x00a4_7770])
    .run()
    .assert_same();
}

#[test]
fn default_av_object_palette_construct_builds_the_map() {
    Diff::new(entry!(
        0x00a2_ed80,
        controller_manager::default_av_object_palette_construct(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x4f, 1, 0])])
    .setup(|e, case| {
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        e.register(0x00a6_e960, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this + 0x14, 0xdead);
        vec![this, 0x6600, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_manager_construct_sets_up_the_fields_and_listener() {
    Diff::new(entry!(
        0x00a2_eed0,
        controller_manager::controller_manager_construct(Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00a6_d220, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        if case.word(0) == 0 {
            e.register(0x00aa_3e40, |_, _| Ret::default());
        } else {
            e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x00a4_14f0, |_, a| a[0].into_ret());
        }
        let this = manager(e);
        for offset in (4..0x7c).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_0000 + offset);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_manager_scalar_deleting_destructor_runs_the_body_and_deletes() {
    Diff::new(entry!(
        0x00a2_ef80,
        controller_manager::controller_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.register(0x00a4_1450, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_FREE, |_, _| Ret::default());
        e.register(TABLE_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(0x00a6_d290, |_, _| Ret::default());
        let this = manager(e);
        let map_table = e.mem.alloc(8);
        e.mem.set_u32(this + 0x58, map_table);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00a2_ebb0, 0x00a2_e620, 0x00a2_e460])
    .translation_calls_plainly(&[0x00a2_e620, 0x00a2_e460])
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_construct_with_target_sets_the_target_and_makes_a_palette() {
    Diff::new(entry!(
        0x00a2_efa0,
        controller_manager::controller_manager_construct_with_target(Ptr, Ptr, u8) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        counting(e);
        e.register(0x00a6_d220, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        e.register(0x00a6_d450, |_, _| Ret::default());
        if case.word(1) == 0 {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            e.register(0x00a6_e960, |_, _| Ret::default());
        }
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00a4_14f0, |_, a| a[0].into_ret());
        let this = manager(e);
        for offset in (4..0x7c).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_0000 + offset);
        }
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(target + 8, 0x7700);
        vec![this, target, case.word(0)]
    })
    .goes_by_address(&[0x00a2_ed80])
    .translation_calls_plainly(&[0x00a2_ed80])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

/// `InterlockedIncrement`/`Decrement` doubles that touch no memory (for handle words and
/// fixtures that only need a stable answer): the increment answers 2, the decrement 1.
fn silent_counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |_, _| 2u32.into_ret());
    e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
}

/// The globals for fixed strings: the empty string's handle word (0x9000) and the static
/// `NiFixedString` at 011f49e0 (handle 0x7800).
fn map_fixed_strings(e: &mut Engine) {
    e.map(EMPTY_FIXED_STRING, 4);
    e.set_global(EMPTY_FIXED_STRING, 0x9000u32);
    e.map(0x011f_49e0, 4);
    e.set_global(0x011f_49e0, 0x7800u32);
}

/// The array storage doubles: `SetSize`'s allocate, the array free, `atexit` and the null static.
fn array_storage_doubles(e: &mut Engine) {
    e.register(0x00c1_d790, |e, a| {
        (e.mem.alloc(4 * a[0] + 8) + 4).into_ret()
    });
    e.register(ARRAY_FREE, |_, _| Ret::default());
    e.register(0x00ec_658f, |_, _| Ret::default());
    e.map(0x011f_36a4, 8);
}

/// A manager with a target (name handle 0x7700 at +8), an empty sequence array with room for
/// `spare`, and the doubles `AddSequence` needs.
fn adding_manager(e: &mut Engine, spare: u16) -> (u32, u32) {
    map_fixed_strings(e);
    silent_counting(e);
    array_storage_doubles(e);
    e.register(0x004e_eae0, |_, _| Ret::default());
    e.register(0x0043_b9f0, |_, _| Ret::default());
    e.register(0x00a6_42a0, |_, _| Ret::default());
    let this = manager(e);
    let target = e.mem.alloc(0x20);
    e.mem.set_u32(target + 8, 0x7700);
    e.mem.set_u32(this + 0x2c, target);
    set_sequences(e, this, &[], spare);
    (this, target)
}

// The attach callee is a family member of its own world, so the family is not named here and
// it stays a stand-in.
#[test]
fn controller_manager_add_sequence_appends_and_names() {
    Diff::new(entry!(
        0x00a2_f0c0,
        controller_manager::controller_manager_add_sequence(Ptr, Ptr, Ptr, bool) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let (this, _) = adding_manager(e, 4);
        let sequence = object(e);
        if case.word(0) != 0 {
            e.mem.set_u32(sequence + 0x40, 0x1234);
        }
        if case.word(1) != 0 {
            e.mem.set_u32(sequence + 0x5c, 0x7c00);
        }
        e.mem.set_u32(sequence + 8, 0x7a00);
        let attach = case.word(3) != 0;
        e.register_double(SEQUENCE_ATTACH_TO_TARGET, move |_, _| attach.into_ret());
        let name = e.mem.alloc(4);
        e.mem
            .set_u32(name, if case.word(4) != 0 { 0x9000 } else { 0x7b00 });
        vec![this, sequence, name, case.word(2)]
    })
    .goes_by_address(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .translation_calls_plainly(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .run()
    .assert_same();
}

// The sequence constructor and copy callees are family members of their own world, so the
// family is not named here and they stay stand-ins.
#[test]
fn get_temp_blend_sequence_makes_or_reuses_one() {
    Diff::new(entry!(
        0x00a2_f170,
        controller_manager::get_temp_blend_sequence(Ptr, Ptr, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[3, 7]),
        Input::Of(&[0x55]),
    ])
    .setup(|e, case| {
        let (this, _) = adding_manager(e, 6);
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(FIXED_STRING_FROM_CHARS, |_, _| 0x8800u32.into_ret());
        e.register(0x00a3_2a10, |_, a| a[0].into_ret());
        e.register(0x00e8_ea60, |_, _| Ret::default());
        e.register(0x00a3_0880, |_, _| Ret::default());
        e.register(0x00a3_2fa0, |_, _| Ret::default());
        let busy = object(e);
        e.mem.set_u32(busy + 0x44, 1);
        let idle = object(e);
        let pool_elements: &[u32] = match case.word(0) {
            0 => &[],
            1 => &[busy],
            _ => &[busy, idle],
        };
        let pool = e.mem.alloc(4 * pool_elements.len() as u32 + 4);
        for (index, element) in pool_elements.iter().enumerate() {
            e.mem.set_u32(pool + 4 * index as u32, *element);
        }
        e.mem.set_u32(this + 0x6c, pool);
        e.mem.set_u32(this + 0x70, pool_elements.len() as u32);
        e.mem.set_u32(this + 0x74, pool_elements.len() as u32);
        let source = object(e);
        e.mem.set_u32(source + 0xc, case.word(1));
        vec![this, source, case.word(2)]
    })
    .goes_by_address(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .translation_calls_plainly(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_copy_members_copies_the_flag_sequences_and_palette() {
    Diff::new(entry!(
        0x00a2_f380,
        controller_manager::controller_manager_copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_fixed_strings(e);
        silent_counting(e);
        array_storage_doubles(e);
        e.register(0x00a6_cfe0, |_, _| Ret::default());
        e.register(0x00a6_42a0, |_, _| Ret::default());
        e.register(0x004e_eae0, |_, _| Ret::default());
        e.register(0x0043_b9f0, |_, _| Ret::default());
        let destination = manager(e);
        set_sequences(e, destination, &[], 8);
        let this = manager(e);
        e.mem.set_u8(this + 0x68, case.word(1) as u8);
        let sequence = object(e);
        e.mem.set_u32(sequence + 8, 0x7a00);
        let elements: &[u32] = match case.word(0) {
            0 => &[],
            1 => &[sequence],
            _ => &[sequence, 0],
        };
        set_sequences(e, this, elements, 0);
        if case.word(1) != 0 {
            let palette = object(e);
            e.mem.set_u32(this + 0x78, palette);
        }
        let clone = object(e);
        vtable(e, OBJECT_VTABLE, &[(0x48, 0x0300_1048)]);
        e.register_double(0x0300_1048, move |_, _| clone.into_ret());
        vec![this, destination, 0x7777]
    })
    .goes_by_address(&[0x00a2_f0c0, 0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .translation_calls_plainly(&[0x00a2_f0c0, 0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .run()
    .assert_same();
}

// The attach callee is a family member of its own world, so the family is not named here and
// it stays a stand-in.
#[test]
fn controller_manager_process_clone_shares_or_clones_the_temp_sequences() {
    Diff::new(entry!(
        0x00a2_f420,
        controller_manager::controller_manager_process_clone(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        silent_counting(e);
        e.register(0x00a6_d0c0, |_, _| Ret::default());
        e.register(0x00a3_2c70, |_, _| Ret::default());
        e.register(0x0300_6004, |_, _| 0u32.into_ret());
        e.register(0x0300_6008, |_, a| (a[1] == a[2]).into_ret());
        e.register(0x00e8_e3a0, |e, a| {
            let old = e.mem.u32(a[0]);
            let used = e.mem.u32(a[0] + 8);
            let storage = e.mem.alloc(4 * a[1]);
            for index in 0..used {
                let value = e.mem.u32(old + 4 * index);
                e.mem.set_u32(storage + 4 * index, value);
            }
            e.mem.set_u32(a[0], storage);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        vtable(e, OBJECT_VTABLE, &[(0x68, 0x0300_1068)]);
        e.register(0x0300_1068, |_, _| Ret::default());
        let this = manager(e);
        e.mem.set_u32(this + 0x2c, 0x7700);
        let clone = manager(e);
        let sequence = object(e);
        set_sequences(e, this, &[sequence], 0);
        let shared = object(e);
        let cloned = object(e);
        let counterpart = object(e);
        let pool = e.mem.alloc(8);
        e.mem.set_u32(pool, cloned);
        e.mem.set_u32(pool + 4, shared);
        e.mem.set_u32(this + 0x6c, pool);
        e.mem.set_u32(this + 0x70, 2);
        e.mem.set_u32(this + 0x74, 2);
        let palette = object(e);
        e.mem.set_u32(this + 0x78, palette);
        let map = e.mem.alloc(0x10);
        vtable(e, 0x0300_6000, &[(4, 0x0300_6004), (8, 0x0300_6008)]);
        e.mem.set_u32(map, 0x0300_6000);
        let table = e.mem.alloc(4);
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 4, cloned);
        e.mem.set_u32(item + 8, counterpart);
        e.mem.set_u32(table, item);
        e.mem.set_u32(map + 8, table);
        let process = e.mem.alloc(8);
        e.mem.set_u32(process, map);
        let clone_address = clone;
        e.register_double(0x00a5_3c30, move |e, a| {
            e.mem.set_u32(a[2], clone_address);
            true.into_ret()
        });
        if case.word(0) != 0 {
            let storage = e.mem.alloc(8);
            e.mem.set_u32(clone + 0x6c, storage);
            e.mem.set_u32(clone + 0x70, 2);
        }
        vec![this, process]
    })
    .local_at(0x00a5_3c30, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn controller_manager_register_streamables_registers_sequences_and_palette() {
    Diff::new(entry!(
        0x00a2_f610,
        controller_manager::controller_manager_register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        silent_counting(e);
        let base = case.word(0) != 0;
        e.register_double(0x00a6_d0f0, move |_, _| base.into_ret());
        vtable(e, OBJECT_VTABLE, &[(0x54, 0x0300_1054)]);
        e.register(0x0300_1054, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.register(0x00a6_e960, |_, _| Ret::default());
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        let this = manager(e);
        e.mem.set_u32(this + 0x2c, 0x7700);
        let sequence = object(e);
        set_sequences(e, this, &[sequence, 0], 0);
        if case.word(1) != 0 {
            let palette = object(e);
            e.mem.set_u32(this + 0x78, palette);
        }
        let stream = e.mem.alloc(4);
        vec![this, stream]
    })
    .goes_by_address(&[0x00a2_ed80])
    .translation_calls_plainly(&[0x00a2_ed80])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_create_makes_a_manager_or_null() {
    Diff::new(entry!(
        0x00a2_f6c0,
        controller_manager::controller_manager_create() -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00a6_d220, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00a4_14f0, |_, a| a[0].into_ret());
        if case.word(0) == 0 {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        vec![]
    })
    .goes_by_address(&[0x00a2_eed0])
    .translation_calls_plainly(&[0x00a2_eed0])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_link_object_adopts_each_sequence() {
    Diff::new(entry!(
        0x00a2_f6e0,
        controller_manager::controller_manager_link_object(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let (this, _) = adding_manager(e, 0);
        e.register(0x00a6_d500, |_, _| Ret::default());
        let count = case.word(0);
        e.register_double(0x00a6_3460, move |_, _| count.into_ret());
        let free = object(e);
        let owned = object(e);
        e.mem.set_u32(owned + 0x40, 0x1234);
        let answer = if case.word(1) != 0 { owned } else { free };
        e.register_double(0x00a6_3430, move |_, _| answer.into_ret());
        let stream = e.mem.alloc(4);
        vec![this, stream]
    })
    .goes_by_address(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .translation_calls_plainly(&[0x00a2_ec90, 0x00a2_e680, 0x00a4_7770])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_create_clone_makes_and_copies_a_manager() {
    Diff::new(entry!(
        0x00a2_f850,
        controller_manager::controller_manager_create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_fixed_strings(e);
        silent_counting(e);
        array_storage_doubles(e);
        e.mem.map(0, 0x1000);
        e.register(0x00a6_d220, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00ec_61c0, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00a4_14f0, |_, a| a[0].into_ret());
        e.register(0x00a6_cfe0, |_, _| Ret::default());
        e.register(0x00a6_42a0, |_, _| Ret::default());
        if case.word(0) == 0 {
            e.register(0x00aa_13e0, |_, _| Ret::default());
        } else {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        let this = manager(e);
        set_sequences(e, this, &[], 0);
        vec![this, 0x7777]
    })
    .goes_by_address(&[
        0x00a2_eed0,
        0x00a2_f380,
        0x00a2_f0c0,
        0x00a2_ec90,
        0x00a2_e680,
        0x00a4_7770,
    ])
    .translation_calls_plainly(&[
        0x00a2_eed0,
        0x00a2_f380,
        0x00a2_f0c0,
        0x00a2_ec90,
        0x00a2_e680,
        0x00a4_7770,
    ])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_manager_is_equal_compares_the_map_and_the_sequences() {
    Diff::new(entry!(
        0x00a2_e320,
        controller_manager::controller_manager_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        let scenario = case.word(0);
        let base = scenario != 0;
        e.register_double(0x00a6_cc80, move |_, _| base.into_ret());
        vtable(e, OBJECT_VTABLE, &[(0x5c, 0x0300_105c)]);
        let answers: Vec<bool> = match scenario {
            4 => vec![false],
            5 => vec![false],
            _ => vec![true, true],
        };
        let queue = std::rc::Rc::new(std::cell::RefCell::new(answers));
        let answers = queue.clone();
        e.register_double(0x0300_105c, move |_, _| {
            answers.borrow_mut().remove(0).into_ret()
        });
        let first = object(e);
        let second = object(e);
        let this = manager(e);
        let other = manager(e);
        let this_count = 1u16;
        let other_count = if scenario == 1 { 2u16 } else { 1 };
        let this_elements: &[u32] = match scenario {
            6 => &[0],
            _ => &[first],
        };
        let other_elements: &[u32] = match scenario {
            5 => &[second],
            6 => &[0],
            _ => &[second],
        };
        set_sequences(e, this, this_elements, 0);
        set_sequences(e, other, other_elements, 0);
        let this_array = this + 0x34;
        let other_array = other + 0x34;
        e.mem.set_u16(this_array + 0xa, this_count);
        e.mem.set_u16(other_array + 0xa, other_count);
        if matches!(scenario, 2..=4) {
            let map = this + 0x50;
            let table = e.mem.alloc(4);
            let item = e.mem.alloc(12);
            e.mem.set_u32(item + 4, 0x55);
            e.mem.set_u32(item + 8, first);
            e.mem.set_u32(table, item);
            e.mem.set_u32(map + 4, 1);
            e.mem.set_u32(map + 8, table);
        }
        e.register(0x00b5_7f20, |e, a| {
            let item = e.mem.u32(a[1]);
            e.mem.set_u32(a[2], e.mem.u32(item + 4));
            e.mem.set_u32(a[3], e.mem.u32(item + 8));
            let next = e.mem.u32(item);
            e.mem.set_u32(a[1], next);
            Ret::default()
        });
        let found = scenario != 3;
        let counterpart = second;
        e.register_double(0x0085_3130, move |e, a| {
            e.mem.set_u32(a[2], counterpart);
            found.into_ret()
        });
        vec![this, other]
    })
    .local_at(0x00b5_7f20, 1, 4)
    .local_at(0x00b5_7f20, 2, 4)
    .local_at(0x00b5_7f20, 3, 4)
    .local_at(0x0085_3130, 2, 4)
    .run()
    .assert_same();
}

#[test]
fn take_sequence_out_removes_from_the_array_the_map_and_the_active_set() {
    Diff::new(entry!(
        0x00a2_e7d0,
        controller_manager::take_sequence_out(Ptr, u32, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        counting(e);
        deletable(e);
        e.register(0x00a4_7540, |e, a| {
            let storage = e.mem.u32(a[0] + 4);
            let element = e.mem.u32(storage + 4 * a[2]);
            e.mem.set_u32(storage + 4 * a[2], 0);
            e.mem.set_u32(a[1], element);
            e.mem.set_u32(element + 4, e.mem.u32(element + 4) + 1);
            Ret::default()
        });
        e.register(0x00e9_1fd0, |_, _| Ret::default());
        let this = manager(e);
        let first = object(e);
        let second = object(e);
        let held = object(e);
        set_sequences(e, this, &[first, second], 0);
        set_active(e, this, &[first, second]);
        e.mem.set_u32(second + 0x40, this);
        let map = this + 0x50;
        vtable(e, MAP_VTABLE, &[(4, HASH_FUNCTION)]);
        e.register(HASH_FUNCTION, |_, _| 0u32.into_ret());
        let table = e.mem.alloc(4);
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 4, 0x55);
        e.mem.set_u32(item + 8, second);
        e.mem.set_u32(table, item);
        e.mem.set_u32(map, MAP_VTABLE);
        e.mem.set_u32(map + 4, 1);
        e.mem.set_u32(map + 8, table);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, if case.word(1) != 0 { held } else { 0 });
        let wanted = [second, first, 0x1234][case.word(0) as usize];
        vec![this, wanted, out]
    })
    .run()
    .assert_same();
}
