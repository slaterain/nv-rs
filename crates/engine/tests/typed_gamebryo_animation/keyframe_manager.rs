//! Differential tests for the keyframe manager family (`keyframe_manager` of `engine-typed`):
//! each typed function against its translation, on the same memory and inputs. The world is
//! built per test: managers, maps, link tables and streams are plain blocks whose fields the
//! code reads by offset, and every callee is a double.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{keyframe_manager, ANIMATION};
use std::cell::RefCell;

const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_ALLOC: u32 = 0x00aa_1070;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMSET: u32 = 0x00ec_61c0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const SET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_4700;
const LOAD_CSTRING: u32 = 0x00a6_4ce0;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const SEQUENCE_CONSTRUCT: u32 = 0x00a4_7bd0;
const SEQUENCE_ADD: u32 = 0x00a4_7a20;
const FIND_SEQUENCE: u32 = 0x00a4_8070;
const SEQUENCE_00A473D0: u32 = 0x00a4_73d0;
const MAP_SET_AT: u32 = 0x00e9_27f0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ARRAY_GROW: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

const OLD_LINKS: u32 = 0x011f_3fb0;
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const BINARY_STREAM_READ: u32 = 0x8;
/// The read function the test streams put in their input stream.
const READ_FN: u32 = 0x00ee_9100;

const DELETE_THIS: u32 = 0x0300_1004;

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

/// A map (0x14 bytes) whose bucket table holds `chains` (each bucket's keys, newest first) and
/// whose copy-strings byte is `copy`.
fn string_map(e: &mut Engine, chains: &[Vec<u32>], copy: bool) -> u32 {
    let map = e.mem.alloc(0x14);
    let table = e.mem.alloc(4 * chains.len().max(1) as u32);
    for (bucket, keys) in chains.iter().enumerate() {
        for key in keys {
            let item = e.mem.alloc(8);
            e.mem.set_u32(item, e.mem.u32(table + 4 * bucket as u32));
            e.mem.set_u32(item + 4, *key);
            e.mem.set_u32(table + 4 * bucket as u32, item);
        }
    }
    e.mem.set_u32(map + 4, chains.len() as u32);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u8(map + 0x10, u8::from(copy));
    map
}

/// A sequence-like object (0x34 bytes) named `name`, its pointer count 0.
fn named_sequence(e: &mut Engine, name: u32) -> u32 {
    let sequence = e.mem.alloc(0x34);
    e.mem.set_u32(sequence + 8, name);
    sequence
}

/// The old-file link table (0x40 bytes) with `sequences` entries of `pairs` pairs each: its
/// four arrays' data blocks filled, the sequence count at +0x2a.
fn old_link_table(e: &mut Engine, sequences: u32, pairs: u32) -> u32 {
    let table = e.mem.alloc(0x40);
    let words = e.mem.alloc(4 * sequences.max(1));
    let names = e.mem.alloc(4 * sequences.max(1));
    let counts = e.mem.alloc(4 * sequences.max(1));
    let entries = e.mem.alloc(4 * (sequences * pairs).max(1));
    for i in 0..sequences {
        e.mem.set_u32(words + 4 * i, 0x222 + i);
        e.mem.set_u32(names + 4 * i, 0x111 + i);
        e.mem.set_u32(counts + 4 * i, pairs);
    }
    for i in 0..sequences * pairs {
        e.mem.set_u32(entries + 4 * i, 0x333 + i);
    }
    e.mem.set_u32(table + 4, words);
    e.mem.set_u32(table + 0x14, names);
    e.mem.set_u32(table + 0x24, counts);
    e.mem.set_u32(table + 0x34, entries);
    e.mem.set_u16(table + 0x2a, sequences as u16);
    table
}

#[test]
fn string_template_map_destruct_frees_copied_keys() {
    Diff::new(entry!(
        0x00a4_d660,
        keyframe_manager::ni_t_string_template_map_destruct(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        let chains: Vec<Vec<u32>> = match case.word(0) % 4 {
            0 => vec![vec![0xa1, 0xa0], vec![0xa2]],
            1 => vec![vec![0xa3]],
            2 => vec![vec![], vec![], vec![0xa4]],
            _ => vec![],
        };
        let map = string_map(e, &chains, case.word(0) & 1 != 0);
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00a4d6d0_hashes_the_name() {
    Diff::new(entry!(
        0x00a4_d6d0,
        keyframe_manager::fn_00a4d6d0(Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, case.word(0) % 37 + 1);
        let name = e.mem.alloc(8);
        for (i, byte) in case.word(1).to_le_bytes().iter().enumerate() {
            e.mem.set_u8(name + i as u32, *byte);
        }
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00a4d700_map_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a4_d700,
        keyframe_manager::fn_00a4d700(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe]), Input::Flag])
    .setup(|e, case| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, &[], false);
        if case.word(1) == 0 {
            e.mem.set_u32(map + 8, 0);
        }
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00a4d740_pointer_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a4_d740,
        keyframe_manager::fn_00a4d740(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe]), Input::Flag])
    .setup(|e, case| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
        let map = string_map(e, &[], false);
        if case.word(1) == 0 {
            e.mem.set_u32(map + 8, 0);
        }
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00a4d780_builds_the_old_link_table() {
    Diff::new(entry!(0x00a4_d780, keyframe_manager::fn_00a4d780(Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let table = e.mem.alloc(0x40);
            e.mem.write(table, &[0xaa; 0x40]);
            e.mem.set_u32(table, case.word(0));
            vec![table]
        })
        .run()
        .assert_same();
}

#[test]
fn link_object_builds_sequences_or_maps_linked_ones() {
    // `NiSequence::Add` (00a47a20) is a family member now: the family is not named here, so the
    // test's stand-in for it stays a stand-in on both sides.
    Diff::new(entry!(
        0x00a4_d810,
        keyframe_manager::ni_keyframe_manager_link_object(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_LINK_OBJECT, |_, _| Ret::default());
        e.register(MAP_SET_AT, |_, _| Ret::default());
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(SEQUENCE_ADD, |_, _| Ret::default());
        e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        counting(e);
        let manager = e.mem.alloc(0x48);
        let stream = e.mem.alloc(0x260);
        e.map(OLD_LINKS, 4);
        match case.word(0) {
            0 => {
                e.mem.set_u32(stream + STREAM_VERSION, 0x0401_0003);
                let a = named_sequence(e, 0x10);
                let b = named_sequence(e, 0x20);
                let queue = RefCell::new(vec![a, b]);
                e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| {
                    queue.borrow_mut().remove(0).into_ret()
                });
                e.register(GET_NUMBER_OF_LINK_IDS, |_, _| 2u32.into_ret());
            }
            1 => {
                e.mem.set_u32(stream + STREAM_VERSION, 0x0401_0002);
                let table = old_link_table(e, 1, 2);
                e.mem.set_u32(OLD_LINKS, table);
                let sequence = named_sequence(e, 0x55);
                let block = e.mem.alloc(0x34);
                e.register_double(NI_ALLOCATE, move |_, _| block.into_ret());
                e.register_double(SEQUENCE_CONSTRUCT, move |_, _| sequence.into_ret());
                // The sequence holds an object already: linking another releases it.
                let old = e.mem.alloc(0x10);
                let vtable = e.mem.alloc(0x10);
                e.mem.set_u32(vtable + 4, DELETE_THIS);
                e.mem.set_u32(old, vtable);
                e.mem.set_u32(old + 4, 1);
                e.mem.set_u32(sequence + 0x2c, old);
                let queue = RefCell::new(vec![e.mem.alloc(8), e.mem.alloc(8), e.mem.alloc(8)]);
                e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| {
                    queue.borrow_mut().remove(0).into_ret()
                });
            }
            _ => {
                e.mem.set_u32(stream + STREAM_VERSION, 0x0401_0002);
                let table = old_link_table(e, 0, 0);
                e.mem.set_u32(OLD_LINKS, table);
            }
        }
        vec![manager, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn string_pointer_map_scalar_deleting_destructor_runs_the_body() {
    Diff::new(entry!(
        0x00a4_da00,
        keyframe_manager::ni_t_string_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe]), Input::Flag])
    .setup(|e, case| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
        let chains: Vec<Vec<u32>> = if case.word(1) != 0 {
            vec![vec![0xa0], vec![0xa1]]
        } else {
            vec![]
        };
        let map = string_map(e, &chains, true);
        vec![map, case.word(0)]
    })
    .goes_by_address(&[0x00a4_d660])
    .translation_calls_plainly(&[0x00a4_d660])
    .run()
    .assert_same();
}

#[test]
fn fn_00a4da20_constructs_the_manager() {
    Diff::new(entry!(0x00a4_da20, keyframe_manager::fn_00a4da20(Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
            let buckets = e.mem.alloc(0x94);
            e.register_double(NI_ALLOC, move |_, _| buckets.into_ret());
            e.register(MEMSET, |_, _| Ret::default());
            let manager = e.mem.alloc(0x48);
            for k in 0..0x12 {
                e.mem.set_u32(manager + 4 * k, case.word(0));
            }
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_manager_scalar_deleting_destructor_tears_down_the_map() {
    Diff::new(entry!(
        0x00a4_da90,
        keyframe_manager::ni_keyframe_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfffe]), Input::Flag])
    .setup(|e, case| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let manager = e.mem.alloc(0x48);
        let chains: Vec<Vec<u32>> = if case.word(1) != 0 {
            vec![vec![0xa0]]
        } else {
            vec![]
        };
        let map = string_map(e, &chains, true);
        let map_words = [4u32, 8, 0xc, 0x10];
        for offset in map_words {
            e.mem
                .set_u32(manager + 0x34 + offset, e.mem.u32(map + offset));
        }
        vec![manager, case.word(0)]
    })
    .goes_by_address(&[0x00a4_d660])
    .translation_calls_plainly(&[0x00a4_d660])
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn fn_00a4dac0_adds_the_found_sequence() {
    Diff::new(entry!(
        0x00a4_dac0,
        keyframe_manager::fn_00a4dac0(Ptr, u32, u32, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        e.register(MAP_SET_AT, |_, _| Ret::default());
        e.register(SEQUENCE_00A473D0, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        counting(e);
        let sequence = named_sequence(e, 0x4444);
        let count = match case.word(0) % 3 {
            0 => 0,
            1 => 1,
            _ => 2,
        };
        e.mem.set_u32(sequence + 4, count);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, DELETE_THIS);
        e.mem.set_u32(sequence, vtable);
        let found = if case.word(0) % 3 == 0 { 0 } else { sequence };
        e.register_double(FIND_SEQUENCE, move |e, a| {
            e.mem.set_u32(a[2], found);
            Ret::default()
        });
        let manager = e.mem.alloc(0x48);
        let second = if case.word(1) != 0 { 0x1234 } else { 0 };
        vec![manager, 0x11, second, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn create_object_allocates_and_constructs() {
    Diff::new(entry!(
        0x00a4_db60,
        keyframe_manager::ni_keyframe_manager_create_object() -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let block = if case.word(0) != 0 {
            e.mem.alloc(0x48)
        } else {
            0
        };
        e.register_double(NI_ALLOCATE, move |_, _| block.into_ret());
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
        let buckets = e.mem.alloc(0x94);
        e.register_double(NI_ALLOC, move |_, _| buckets.into_ret());
        e.register(MEMSET, |_, _| Ret::default());
        vec![]
    })
    .goes_by_address(&[0x00a4_da20])
    .translation_calls_plainly(&[0x00a4_da20])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_sequences_or_the_old_link_table() {
    Diff::new(entry!(
        0x00a4_db80,
        keyframe_manager::ni_keyframe_manager_load_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
        e.register(SET_NUMBER_OF_LINK_IDS, |_, _| Ret::default());
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(FIND_SEQUENCE, |_, _| Ret::default());
        let mut next = 0x9000u32;
        e.register_double(LOAD_CSTRING, move |e, a| {
            next += 1;
            e.mem.set_u32(a[1], next);
            Ret::default()
        });
        let new = case.word(0) != 0;
        let words: Vec<u32> = if new {
            vec![3, 1, 7, 0, 0]
        } else {
            vec![2, 0, 5, 2, 1, 9]
        };
        let queue = RefCell::new(words);
        e.register_double(READ_FN, move |e, a| {
            let word = queue.borrow_mut().remove(0);
            let bytes = word.to_le_bytes();
            e.mem.write(a[1], &bytes[..a[2] as usize]);
            a[2].into_ret()
        });
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + BINARY_STREAM_READ, READ_FN);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream + STREAM_INPUT, input);
        e.mem.set_u32(
            stream + STREAM_VERSION,
            if new { 0x0401_0003 } else { 0x0401_0002 },
        );
        if !new {
            e.map(OLD_LINKS, 4);
            let table = e.mem.alloc(0x40);
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| table.into_ret());
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            e.register(ARRAY_GROW, |e, a| {
                // A bigger data block holding the old entries, and the new capacity.
                let data = e.mem.alloc(4 * a[1]);
                let old = e.mem.u32(a[0] + 4);
                for i in 0..u32::from(e.mem.u16(a[0] + 0xa)) {
                    let word = e.mem.u32(old + 4 * i);
                    e.mem.set_u32(data + 4 * i, word);
                }
                e.mem.set_u32(a[0] + 4, data);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
        }
        let manager = e.mem.alloc(0x48);
        vec![manager, stream]
    })
    .goes_by_address(&[0x00a4_dac0, 0x00a4_d780])
    .translation_calls_plainly(&[0x00a4_dac0, 0x00a4_d780])
    .run()
    .assert_same();
}
