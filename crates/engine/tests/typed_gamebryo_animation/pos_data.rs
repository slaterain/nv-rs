//! The differential tests of `NiPosData`'s functions (`engine_typed::animation::pos_data`)
//! against their translations: the create function, the key replacement with and without
//! deleting the old keys, binary load and save, the destructor, the start and end keys'
//! guarantee, equality, the sequence copy and the viewer strings.
//!
//! The world: the exe's per-key-type tables in `.data` (key sizes, and the key creator, loader,
//! deleter, comparer and saver) with stand-ins that log as calls, the viewer-string helpers, the
//! `NiObject` members these functions call, the two interlocked imports, and per test the
//! stream's read and write functions. Every object is built in the setup from the case's words;
//! no float arithmetic of its own runs here (the times are only quieted and passed on), so each
//! comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::pos_data;

const VTABLE: u32 = 0x0109_717c;
const KEY_SIZES: u32 = 0x011f_375e;
const KEY_CREATORS: u32 = 0x011f_3dc8;
const KEY_LOADERS: u32 = 0x011f_3798;
const KEY_DELETERS: u32 = 0x011f_38b8;
const KEY_COMPARERS: u32 = 0x011f_3af8;
const KEY_SAVERS: u32 = 0x011f_3a68;
const RTTI: u32 = 0x011f_3f68;

const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_COUNT: u32 = 0x00a7_d510;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const GUARANTEE: u32 = 0x00a3_d930;
const COPY_SEQUENCE: u32 = 0x00a3_d630;

/// The stand-ins the per-key-type tables point at, the stream's read and write functions, and an
/// object's vtable delete slot.
const CREATOR: u32 = 0x7100_0010;
const LOADER: u32 = 0x7100_0020;
const DELETER: u32 = 0x7100_0030;
const COMPARER: u32 = 0x7100_0040;
const SAVER: u32 = 0x7100_0050;
const READ: u32 = 0x7200_0008;
const WRITE: u32 = 0x7300_0004;
const DELETE_SLOT: u32 = 0x7400_0004;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data and the stand-ins: the key tables for every type (sizes 0x10 + type, one
/// stand-in each), the RTTI record, the creator (a fresh block), the loader (nothing), the deleter
/// (it marks its block), the comparer (the two words equal) and the saver (nothing).
fn world(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.map(0x0109_7000, 0x1000);
    e.mem.set_u32(RTTI, 0x0444_0000);
    for key_type in 0..8u32 {
        e.mem.set_u8(KEY_SIZES + key_type, 0x10 + key_type as u8);
    }
    for (table, function) in [
        (KEY_CREATORS, CREATOR),
        (KEY_LOADERS, LOADER),
        (KEY_DELETERS, DELETER),
        (KEY_COMPARERS, COMPARER),
        (KEY_SAVERS, SAVER),
    ] {
        for key_type in 0..8u32 {
            e.mem.set_u32(table + 4 * key_type, function);
        }
    }
    e.register(CREATOR, |e, _| e.mem.alloc(0x20).into_ret());
    e.register(LOADER, |_, _| Ret::default());
    e.register(DELETER, |e, a| {
        e.mem.set_u32(a[0], 0xdead_beef);
        Ret::default()
    });
    e.register(COMPARER, |e, a| {
        (e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
    });
    e.register(SAVER, |_, _| Ret::default());
}

/// A `NiPosData` (0x18 bytes) with its fields set.
fn data(e: &mut Engine, count: u32, keys: u32, key_type: u32, size: u8) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 8, count);
    e.mem.set_u32(this + 0xc, keys);
    e.mem.set_u32(this + 0x10, key_type);
    e.mem.set_u8(this + 0x14, size);
    this
}

/// A counted object (0x18 bytes): a vtable whose slot +4 is `delete`, the count at +4.
fn counted(e: &mut Engine, count: u32, delete: u32) -> u32 {
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 4, delete);
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

#[test]
fn pos_data_create() {
    // Whether the allocation fails.
    Diff::new(entry!(0x00a4_9020, pos_data::create() -> Ptr))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            if case.word(0) == 1 {
                e.register(NI_ALLOCATE, |_, _| Ret::default());
            } else {
                e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register(NI_OBJECT_CONSTRUCT, |e, a| {
                e.mem.write(a[0], &[0xaa; 0x18]);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn pos_data_replace_anim() {
    // The old keys present; the key type; the new keys present; the new count.
    Diff::new(entry!(
        0x00a4_90e0,
        pos_data::replace_anim(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let old = if case.word(0) == 1 {
            e.mem.alloc(0x10)
        } else {
            0
        };
        let this = data(e, 0x1111_1111, old, case.word(1), 0x55);
        e.mem.set_u32(this, VTABLE);
        let keys = if case.word(2) == 1 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        vec![this, keys, case.word(3), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pos_data_load_binary() {
    // The key count read; the key type; the read's byte count; whether the creator gives keys;
    // whether the data already has keys (deleted by the replacement).
    Diff::new(entry!(0x00a4_9240, pos_data::load_binary(Ptr<_>, Ptr<_>)))
        .inputs(&[
            Input::Of(&[0, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[4, 8]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(NI_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            let gives = case.word(3) == 1;
            e.register_double(CREATOR, move |e, _| {
                if gives {
                    e.mem.alloc(0x20).into_ret()
                } else {
                    Ret::default()
                }
            });
            let count = case.word(0);
            let key_type = case.word(1);
            let done = case.word(2);
            // The words the input hands out: the key count first, then the key type.
            let mut words = vec![key_type, count];
            e.register_double(READ, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                e.mem.set_u32(a[1], words.pop().unwrap());
                ret(done)
            });
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 4, 0x100);
            e.mem.set_u32(input + 8, READ);
            let stream = e.mem.alloc(0x250);
            e.mem.set_u32(stream + 0x24c, input);
            let old = if case.word(4) == 1 {
                e.mem.alloc(0x10)
            } else {
                0
            };
            let this = data(e, 0x2222_2222, old, key_type, 0x99);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn pos_data_destructor() {
    // The keys present; the key type; the base destructor's answer.
    Diff::new(entry!(0x00a4_8fb0, pos_data::destructor(Ptr<_>) -> u32))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 0x1234_5678, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let answer = case.word(2);
            e.register_double(NI_OBJECT_DESTRUCT, move |_, _| ret(answer));
            let keys = if case.word(0) == 1 {
                e.mem.alloc(0x10)
            } else {
                0
            };
            let this = data(e, 2, keys, case.word(1), 0x33);
            e.mem.set_u32(this, 0x5555_5555);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn pos_data_guarantee_keys_at_start_and_end() {
    // The keys present; the key type; the two times (NaNs among them: each is quieted first).
    Diff::new(entry!(
        0x00a4_8f70,
        pos_data::guarantee_keys_at_start_and_end(Ptr<_>, f32, f32)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        e.register_double(GUARANTEE, |e, a| {
            let keys = e.mem.u32(a[2]).wrapping_add(0x100);
            e.mem.set_u32(a[2], keys);
            let count = e.mem.u32(a[3]).wrapping_add(1);
            e.mem.set_u32(a[3], count);
            Ret::default()
        });
        let keys = if case.word(0) == 1 {
            e.mem.alloc(0x10)
        } else {
            0
        };
        let this = data(e, 2, keys, case.word(1), 0x22);
        vec![this, case.f32(2).to_bits(), case.f32(3).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn pos_data_set_anim_keys() {
    // The new keys present; the count; the key type.
    Diff::new(entry!(
        0x00a4_8fe0,
        pos_data::set_anim_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 4]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        for i in 0..6u32 {
            e.mem.set_u32(this + 4 * i, 0x5151_5151 + i);
        }
        let keys = if case.word(0) == 1 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        vec![this, keys, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn pos_data_is_equal() {
    // The base answer; the key count; whether the count, type, size or a key differs.
    Diff::new(entry!(
        0x00a4_9060,
        pos_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let base = case.word(0);
        e.register_double(NI_OBJECT_IS_EQUAL, move |_, _| ret(base));
        let count = case.word(1);
        let size = 0x12u8;
        let mine = e.mem.alloc(0x200);
        let theirs = e.mem.alloc(0x200);
        for i in 0..0x80u32 {
            e.mem.set_u32(mine + 4 * i, 0x1111_0000 + i);
            e.mem.set_u32(theirs + 4 * i, 0x1111_0000 + i);
        }
        if case.word(5) == 1 && count != 0 {
            let at = u32::from(size).wrapping_mul(count - 1);
            let word = e.mem.u32(theirs + at) ^ 1;
            e.mem.set_u32(theirs + at, word);
        }
        let this = data(e, count, mine, 2, size);
        let other = data(
            e,
            if case.word(2) == 1 {
                count.wrapping_add(1)
            } else {
                count
            },
            theirs,
            if case.word(3) == 1 { 3 } else { 2 },
            if case.word(4) == 1 {
                size.wrapping_add(1)
            } else {
                size
            },
        );
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn pos_data_get_sequence_data() {
    // The shape (0: no keys and no copy; 1: no keys, a copy; 2: keys and a copy); whether the
    // result already holds one; whether the sequence gives keys; the two times.
    Diff::new(entry!(
        0x00a4_9140,
        pos_data::get_sequence_data(Ptr<_>, f32, f32, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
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
        e.register(DELETE_SLOT, |e, a| {
            e.mem.set_u32(a[0] + 0x14, 0xdead_0100);
            Ret::default()
        });
        let copy = counted(e, 0, DELETE_SLOT);
        e.mem.set_u32(copy + 8, 0);
        e.mem.set_u32(copy + 0xc, 0);
        let (count, gives_copy) = match case.word(0) {
            0 => (0, false),
            1 => (0, true),
            _ => (5, true),
        };
        e.register_double(NI_OBJECT_CREATE_DEEP_COPY, move |e, a| {
            if gives_copy {
                e.mem.set_u32(a[1], copy);
                let count = e.mem.u32(copy + 4).wrapping_add(1);
                e.mem.set_u32(copy + 4, count);
            }
            Ret::default()
        });
        let gives_keys = case.word(2) == 1;
        e.register_double(COPY_SEQUENCE, move |e, a| {
            if gives_keys {
                e.mem.set_u32(a[6], 0x7500);
                e.mem.set_u32(a[7], 3);
            }
            Ret::default()
        });
        let this = data(e, count, 0x6000, 2, 0x12);
        let old = counted(e, 1, DELETE_SLOT);
        let result = e.mem.alloc(4);
        e.mem
            .set_u32(result, if case.word(1) == 1 { old } else { 0 });
        vec![this, case.f32(3).to_bits(), case.f32(4).to_bits(), result]
    })
    .run()
    .assert_same();
}

#[test]
fn pos_data_save_binary() {
    // The key count; the key type; the write's byte count.
    Diff::new(entry!(0x00a4_9300, pos_data::save_binary(Ptr<_>, u32)))
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1]), Input::Of(&[4, 8])])
        .setup(|e, case| {
            world(e);
            e.register(NI_OBJECT_SAVE_BINARY, |_, _| Ret::default());
            let done = case.word(2);
            e.register_double(WRITE, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                ret(done)
            });
            let stream = e.mem.alloc(0x250);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, WRITE);
            e.mem.set_u32(stream + 0x250, output);
            let this = data(e, case.word(0), 0x6000, case.word(1), 0x14);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn pos_data_get_viewer_strings() {
    // The key count; the array's capacity, size and step.
    Diff::new(entry!(
        0x00a4_9380,
        pos_data::get_viewer_strings(Ptr<_>, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 9]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(RTTI, 0x0444_0000);
        e.register(NI_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| 0x0600_0001u32.into_ret());
        e.register(NI_GET_VIEWER_STRING_COUNT, |_, _| 0x0600_0002u32.into_ret());
        e.register(STRINGS_SET_SIZE, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], text);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        let base = e.mem.alloc(0x40);
        e.mem.set_u32(strings + 4, base);
        e.mem.set_u16(strings + 8, case.word(1) as u16);
        e.mem.set_u16(strings + 0xa, case.word(2) as u16);
        e.mem.set_u16(strings + 0xe, case.word(3) as u16);
        let this = data(e, case.word(0), 0, 0, 0);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
