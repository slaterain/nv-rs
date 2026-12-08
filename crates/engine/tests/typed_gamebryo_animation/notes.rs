//! Differential coverage for Gamebryo animation notes.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{notes, ANIMATION};

#[test]
fn note_identity() {
    Diff::new(entry!(0x00a4_4840, notes::return_self(Ptr, u32) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a4_4920, notes::collection_rtti() -> Ptr))
        .family(&ANIMATION)
        .run()
        .assert_same();
}

#[test]
fn note_reads_key_time() {
    Diff::new(entry!(0x00a4_4930, notes::parse_text_key(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, case| {
            let note = e.mem.alloc(16);
            let key = if case.word(1) == 0 {
                e.mem.alloc(4)
            } else {
                note + 12
            };
            e.mem.set_u32(key, case.f32(0).to_bits());
            vec![note, key]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_restores_note_vtable_before_base_call() {
    Diff::new(entry!(0x00a4_4830, notes::destruct(Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            let note = e.mem.alloc(16);
            e.mem.set_u32(note, 0x1234);
            e.register(0x00a5_d3d0, |e, args| {
                assert_eq!(e.mem.u32(args[0]), 0x0109_7bf4);
                0u32.into_ret()
            });
            vec![note]
        })
        .run()
        .assert_same();
}

#[test]
fn collection_forwards_viewer_strings() {
    Diff::new(entry!(
        0x00a4_4910,
        notes::collection_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        let note_list = e.mem.alloc(16);
        let strings = e.mem.alloc(16);
        e.register(0x00a5_d6e0, |e, args| {
            e.mem.set_u32(args[1], args[0]);
            0u32.into_ret()
        });
        vec![note_list, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn note_copy_members() {
    Diff::new(entry!(0x00a4_4850, notes::copy_members(Ptr, Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, c| {
            let note = e.mem.alloc(32);
            let dst = if c.word(1) == 0 { note + 4 } else { note + 16 };
            e.mem.set_u32(note + 8, 0x7f80_1234);
            e.mem.set_u32(note + 12, c.f32(0).to_bits());
            e.register(0x00a5_d450, |_, _| 0u32.into_ret());
            vec![note, dst, 0x1234]
        })
        .run()
        .assert_same();
}

#[test]
fn compare_note_members() {
    Diff::new(entry!(0x00a4_4880, notes::is_equal(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::F32,
            Input::Of(&[0, 0x8000_0000, 1]),
            Input::Flag,
            Input::Of(&[0x100, 2]),
        ])
        .setup(|e, c| {
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let time = c.f32(0).to_bits();
            e.mem.set_u32(a, c.word(3));
            e.mem.set_u32(a + 8, 7);
            e.mem.set_u32(b + 8, 7 + c.word(2));
            e.mem.set_u32(a + 12, time);
            e.mem.set_u32(b + 12, time ^ c.word(1));
            e.register(0x00a5_d470, |e, args| e.mem.u32(args[0]).into_ret());
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn create_note_collection() {
    Diff::new(entry!(0x00a4_4940, notes::create_collection() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, args| {
                    let p = e.mem.alloc(args[0]);
                    e.mem.set_u32(p + 8, 0x1234);
                    p.into_ret()
                });
            }
            e.register(0x00a5_d3a0, |e, args| {
                e.mem.set_u32(args[0], 0x5678);
                e.mem.set_u32(args[0] + 4, 1);
                0u32.into_ret()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn register_note_collection() {
    Diff::new(entry!(0x00a4_48c0, notes::register_collection(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0x100, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let collection = e.mem.alloc(16);
            let array = e.mem.alloc(12);
            let vtable = e.mem.alloc(0x58);
            let stream = e.mem.alloc(4);
            e.mem.set_u32(stream, collection);
            e.mem.set_u32(collection + 4, c.word(1));
            e.mem.set_u32(collection + 8, array);
            e.mem.set_u16(collection + 12, c.word(0) as u16);
            e.mem.set_u32(vtable + 0x54, 0x0270_0054);
            for i in 0..3 {
                let note = e.mem.alloc(12);
                e.mem.set_u32(array + 4 * i, note);
                e.mem.set_u32(note, vtable);
                e.mem
                    .set_u32(note + 4, if i == c.word(2) { 0x100 } else { 2 });
                e.mem.set_u32(note + 8, c.word(3));
            }
            e.register(0x00a5_d2f0, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0270_0054, |e, a| {
                if e.mem.u32(a[0] + 8) != 0 {
                    let owner = e.mem.u32(a[1]);
                    e.mem.set_u16(owner + 12, 1);
                }
                e.mem.u32(a[0] + 4).into_ret()
            });
            vec![collection, stream]
        })
        .run()
        .assert_same();
}

/// The cleanup tests' collection of two notes (the second null): its owner, with its table's
/// slots registered, and the call's words (the owner, and the index when deleting).
fn collection_cleanup_args(e: &mut Engine, c: &Case, deleting: bool) -> Vec<u32> {
    let owner = e.mem.alloc(16);
    let table = e.mem.alloc(4);
    let array = e.mem.alloc(12);
    e.mem.set_u32(owner + 8, array);
    e.mem.set_u16(owner + 12, c.word(0) as u16);
    e.mem.set_u32(table, 0x0270_0010);
    for i in [0, 2] {
        let child = e.mem.alloc(12);
        e.mem.set_u32(child, table);
        e.mem.set_u32(child + 4, owner);
        e.mem.set_u32(child + 8, c.word(2));
        e.mem.set_u32(array + 4 * i, child);
    }
    e.register(0x0270_0010, |e, a| {
        let owner = e.mem.u32(a[0] + 4);
        assert_eq!(e.mem.u32(owner), 0x0109_7dd4);
        if e.mem.u32(a[0] + 8) != 0 {
            e.mem.set_u16(owner + 12, 1);
        }
        0u32.into_ret()
    });
    for addr in [0x00aa_4060, 0x00a5_d3d0, 0x00aa_1460] {
        e.register(addr, |_, _| 0u32.into_ret());
    }
    if deleting {
        vec![owner, c.word(1)]
    } else {
        vec![owner]
    }
}

#[test]
fn collection_destructor() {
    Diff::new(entry!(0x00a4_4970, notes::destruct_collection(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| collection_cleanup_args(e, c, false))
        .run()
        .assert_same();
}

#[test]
fn collection_deleter() {
    Diff::new(entry!(0x00a4_4a10, notes::delete_collection(Ptr, u32) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| collection_cleanup_args(e, c, true))
        .goes_by_address(&[0x00aa_1460])
        .run()
        .assert_same();
}

#[test]
fn link_stream_objects_and_increment_references() {
    Diff::new(entry!(0x00a4_49c0, notes::link_collection(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let owner = e.mem.alloc(16);
            let array = e.mem.alloc(12);
            let stream = e.mem.alloc(4);
            let objects = e.mem.alloc(24);
            e.mem.set_u32(stream, objects);
            e.mem.set_u32(owner + 8, array);
            e.mem.set_u16(owner + 12, c.word(0) as u16);
            e.register(0x00a6_3430, |e, a| {
                let next = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], next + 8);
                next.into_ret()
            });
            e.register(0x00fd_f1c0, |e, a| {
                let count = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            vec![owner, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn register_note_uses_base_low_byte() {
    Diff::new(entry!(0x00a8_4c70, notes::register_note(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 0x100, 2, 0xffff_ffff])])
        .setup(|e, c| {
            let stream = e.mem.alloc(4);
            e.mem.set_u32(stream, c.word(0));
            e.register(0x00a5_d2f0, |e, a| e.mem.u32(a[1]).into_ret());
            vec![0x0102_0304, stream]
        })
        .run()
        .assert_same();
}

/// The note binary tests' words: the note and the stream over a 24-byte binary block, its load
/// (or save) filename slot pointing at it, its read (or write) slot registered, and the block's
/// third word the case's.
fn note_binary_args(e: &mut Engine, c: &Case, loading: bool) -> Vec<u32> {
    let note = e.mem.alloc(16);
    let stream = e.mem.alloc(0x254);
    let binary = e.mem.alloc(24);
    e.mem.set_u32(note + 8, 0x1234);
    e.mem.set_u32(note + 12, 0x7f80_1234);
    e.mem
        .set_u32(stream + if loading { 0x24c } else { 0x250 }, binary);
    e.mem
        .set_u32(binary + if loading { 8 } else { 12 }, 0x0270_0030);
    e.mem.set_u32(binary + 4, u32::MAX - 2);
    e.mem.set_u32(binary + 16, c.word(0));
    e.register(0x00a5_d610, |_, _| 0u32.into_ret());
    if loading {
        e.register(0x0270_0030, |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            let position = e.mem.u32(a[0] + 4);
            let count = e.mem.u32(a[0] + 16);
            for i in 0..count {
                e.mem.set_u8(a[1] + i, position.wrapping_add(i) as u8);
            }
            count.into_ret()
        });
    } else {
        e.register(0x0270_0030, |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            let digest = e.mem.u32(a[0] + 20).rotate_left(7) ^ e.mem.u32(a[1]);
            e.mem.set_u32(a[0] + 20, digest);
            e.mem.u32(a[0] + 16).into_ret()
        });
    }
    vec![note, stream]
}

#[test]
fn note_loads_binary_fields() {
    Diff::new(entry!(0x00a4_4a30, notes::load_note(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 2, 4])])
        .setup(|e, c| note_binary_args(e, c, true))
        .run()
        .assert_same();
}

#[test]
fn note_saves_binary_fields() {
    Diff::new(entry!(0x00a4_4a90, notes::save_note(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 2, 4])])
        .setup(|e, c| note_binary_args(e, c, false))
        .run()
        .assert_same();
}

/// The collection binary tests' words: the owner of three notes, the stream over a 20-byte
/// binary block (its vtable's slot registered), the block's load (or save) slot registered, and
/// the owner's count the load sets (or the case's the save reads).
fn collection_binary_args(e: &mut Engine, c: &Case, loading: bool) -> Vec<u32> {
    let owner = e.mem.alloc(16);
    let array = e.mem.alloc(12);
    let stream = e.mem.alloc(0x254);
    let binary = e.mem.alloc(20);
    let vtable = e.mem.alloc(0x34);
    e.mem.set_u32(stream, vtable);
    e.mem.set_u32(vtable + 0x30, 0x0270_0034);
    e.mem.set_u32(stream + 4, owner);
    e.mem.set_u32(stream + 8, c.word(1));
    e.mem.set_u32(owner + 8, array);
    e.mem
        .set_u16(owner + 12, if loading { 7 } else { c.word(0) as u16 });
    for i in 0..3 {
        e.mem.set_u32(array + 4 * i, 0x1234 + i);
    }
    e.mem
        .set_u32(stream + if loading { 0x24c } else { 0x250 }, binary);
    e.mem
        .set_u32(binary + if loading { 8 } else { 12 }, 0x0270_0030);
    e.mem.set_u32(binary + 16, c.word(0));
    if loading {
        e.register(0x0270_0030, |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (2, 2, 1));
            let count = e.mem.u32(a[0] + 16);
            e.mem.set_u16(a[1], count as u16);
            2u32.into_ret()
        });
    } else {
        e.register(0x0270_0030, |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (2, 2, 1));
            let count = e.mem.u16(a[1]);
            e.mem.set_u16(a[0] + 16, count);
            2u32.into_ret()
        });
    }
    e.register(0x00a5_d610, |_, _| 0u32.into_ret());
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    for addr in [0x00a6_45b0, 0x0270_0034] {
        e.register(addr, |e, a| {
            if e.mem.u32(a[0] + 8) != 0 {
                let owner = e.mem.u32(a[0] + 4);
                e.mem.set_u16(owner + 12, 1);
            }
            0u32.into_ret()
        });
    }
    vec![owner, stream]
}

#[test]
fn collection_loads_binary_links() {
    Diff::new(entry!(0x00a4_4af0, notes::load_collection(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| collection_binary_args(e, c, true))
        .run()
        .assert_same();
}

#[test]
fn collection_saves_binary_links() {
    Diff::new(entry!(0x00a4_4b80, notes::save_collection(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| collection_binary_args(e, c, false))
        .run()
        .assert_same();
}

#[test]
fn note_viewer_strings() {
    Diff::new(entry!(0x00a4_4bf0, notes::note_viewer_strings(Ptr, Ptr)))
        .family(&ANIMATION)
        .family(&engine_typed::process::PROCESS)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 2, 4]),
            Input::Of(&[0, 0x7f80_1234, 0x8000_0000]),
        ])
        .setup(|e, c| {
            let note = e.mem.alloc(16);
            let strings = e.mem.alloc(16);
            let storage = e.mem.alloc(16);
            e.mem.set_u32(note + 8, c.word(0));
            e.mem.set_u32(note + 12, c.word(2));
            e.mem.set_u32(strings + 4, storage);
            e.mem.set_u16(strings + 8, c.word(1) as u16);
            e.mem.set_u16(strings + 14, 2);
            e.register(0x00a5_d6e0, |_, _| 0u32.into_ret());
            for maker in [0x00a7_d550, 0x00a7_d5e0] {
                e.register(maker, |_, a| (a[0] ^ a[1]).into_ret());
            }
            e.register(0x0096_ad30, |e, a| {
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                0u32.into_ret()
            });
            vec![note, strings]
        })
        .run()
        .assert_same();
}
