//! Differential tests of `NiBoolData` (`engine_typed::animation::bool_data`) against its
//! translations: the key replacement, the binary load and save, the equality, the range copy,
//! the start-and-end guarantee and the viewer strings, each at its exe address.
//!
//! The world: the bool-key tables in the exe's data holding stand-in functions (delete, load,
//! after-load, equality and save), the animation key entries the two range functions call (by
//! address on both sides, their direct branch tested with the animation keys family), the
//! `NiObject` base functions, the stream's read and write functions, the reference-counting
//! import slots and a data object's vtable with a deleting slot. Every comparison runs under
//! both x87 control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::bool_data;

const NUM_KEYS: u32 = 0x08;
const KEYS: u32 = 0x0c;
const KEY_TYPE: u32 = 0x10;
const KEY_SIZE: u32 = 0x14;

const KEY_DELETE_TABLE: u32 = 0x011f_3918;
const KEY_SIZE_TABLE: u32 = 0x011f_3776;
const KEY_LOAD_TABLE: u32 = 0x011f_3e28;
const KEY_AFTER_LOAD_TABLE: u32 = 0x011f_37f8;
const KEY_EQUAL_TABLE: u32 = 0x011f_3b58;
const KEY_SAVE_TABLE: u32 = 0x011f_3ac8;
const RTTI: u32 = 0x011f_4054;
const NAME_NUM_KEYS: u32 = 0x0109_7164;

const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const GUARANTEE_KEY_AT_START_AND_END: u32 = 0x00a3_d930;
const COPY_SEQUENCE: u32 = 0x00a3_d630;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const DELETE: u32 = 0x00ee_0100;
const LOAD: u32 = 0x00ee_0200;
const AFTER_LOAD: u32 = 0x00ee_0300;
const READ: u32 = 0x00ee_0400;
const WRITE: u32 = 0x00ee_0500;
const EQUAL: u32 = 0x00ee_0600;
const SAVE: u32 = 0x00ee_0700;
const KEY_DELETE: u32 = 0x00ee_0800;
const DELETE_SLOT: u32 = 0x00ee_0900;
const VTABLE: u32 = 0x00ee_2000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The bool-key tables: type 3 has size 8, delete `DELETE`, load `LOAD`, after-load
/// `AFTER_LOAD`, equality `EQUAL` and save `SAVE`; type 5 has size 0x0c.
fn tables(e: &mut Engine) {
    e.map(KEY_SIZE_TABLE, 0x10);
    e.map(KEY_DELETE_TABLE, 0x40);
    e.map(KEY_LOAD_TABLE, 0x40);
    e.map(KEY_AFTER_LOAD_TABLE, 0x40);
    e.map(KEY_EQUAL_TABLE, 0x40);
    e.map(KEY_SAVE_TABLE, 0x40);
    for (key_type, size) in [(3u32, 8u8), (5, 0x0c)] {
        e.mem.set_u8(KEY_SIZE_TABLE + key_type, size);
        e.mem.set_u32(KEY_DELETE_TABLE + 4 * key_type, DELETE);
        e.mem.set_u32(KEY_LOAD_TABLE + 4 * key_type, LOAD);
        e.mem
            .set_u32(KEY_AFTER_LOAD_TABLE + 4 * key_type, AFTER_LOAD);
        e.mem.set_u32(KEY_SAVE_TABLE + 4 * key_type, SAVE);
    }
    for key_type in 0..16u32 {
        e.mem.set_u32(KEY_EQUAL_TABLE + 4 * key_type, EQUAL);
    }
    for addr in [DELETE, LOAD, AFTER_LOAD, SAVE, KEY_DELETE] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(LOAD, |_, _| 0x7000u32.into_ret());
    e.register_double(EQUAL, |e, a| {
        u32::from(e.mem.u8(a[0]) == e.mem.u8(a[1])).into_ret()
    });
}

/// The reference-counted object machinery: the interlocked count changes and a vtable whose
/// deleting slot is a no-op.
fn references(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.put_vtable(VTABLE, &[0, DELETE_SLOT]);
    e.register(DELETE_SLOT, |_, _| Ret::default());
}

/// A `NiBoolData` object (0x18 bytes): its reference count, key count, key array, key type 3
/// and key size 2.
fn bool_data_object(e: &mut Engine, references: u32, count: u32, keys: u32) -> u32 {
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + 4, references);
    e.mem.set_u32(object + NUM_KEYS, count);
    e.mem.set_u32(object + KEYS, keys);
    e.mem.set_u32(object + KEY_TYPE, 3);
    e.mem.set_u8(object + KEY_SIZE, 2);
    object
}

#[test]
fn bool_data_guarantee_keys_at_start_and_end() {
    // The key type; the key array; the key count; the two times.
    Diff::new(entry!(
        0x00a5_37a0,
        bool_data::guarantee_keys_at_start_and_end(Ptr, f32, f32)
    ))
    .goes_by_address(&[GUARANTEE_KEY_AT_START_AND_END])
    .inputs(&[
        Input::Of(&[0, 3, 5]),
        Input::Of(&[0x6000, 0x7000]),
        Input::Of(&[0, 1, 7]),
        Input::F32,
        Input::F32,
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        e.register_double(GUARANTEE_KEY_AT_START_AND_END, |e, a| {
            let keys = e.mem.u32(a[2]);
            e.mem.set_u32(a[2], keys ^ 0x1000);
            let count = e.mem.u32(a[3]);
            e.mem.set_u32(a[3], count.wrapping_add(1));
            Ret::default()
        });
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + KEYS, case.word(1));
        e.mem.set_u32(this + KEY_TYPE, case.word(0));
        e.mem.set_u32(this + NUM_KEYS, case.word(2));
        vec![this, case.f32(3).to_bits(), case.f32(4).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_data_is_equal() {
    // The base answer; the count, key type and key size both objects start with; what differs in
    // the other object (nothing, count, type, size, a key byte).
    Diff::new(entry!(0x00a5_3830, bool_data::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 3]),
            Input::Of(&[2, 4]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            references(e);
            tables(e);
            let answer = case.word(0);
            e.register_double(NI_OBJECT_IS_EQUAL, move |_, _| answer.into_ret());
            let ours = e.mem.alloc(0x10);
            let theirs = e.mem.alloc(0x10);
            e.mem.write(ours, &[1, 0, 2, 0, 3, 0, 4, 0]);
            e.mem.write(theirs, &[1, 0, 2, 0, 3, 0, 4, 0]);
            let (count, kind, size) = (case.word(1), case.word(2), case.word(3) as u8);
            let this = bool_data_object(e, 1, count, ours);
            let other = bool_data_object(e, 1, count, theirs);
            e.mem.set_u32(this + KEY_TYPE, kind);
            e.mem.set_u32(other + KEY_TYPE, kind);
            e.mem.set_u8(this + KEY_SIZE, size);
            e.mem.set_u8(other + KEY_SIZE, size);
            match case.word(4) {
                1 => e.mem.set_u32(other + NUM_KEYS, count.wrapping_add(1)),
                2 => e.mem.set_u32(other + KEY_TYPE, kind.wrapping_add(1)),
                3 => e.mem.set_u8(other + KEY_SIZE, size.wrapping_add(1)),
                4 => e.mem.set_u8(theirs + 2, 9),
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_data_replace_anim() {
    // Whether old keys are there to delete; the new key array, count and type.
    Diff::new(entry!(
        0x00a5_38b0,
        bool_data::replace_anim(Ptr, u32, u32, u32)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0x6000]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 3]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        tables(e);
        let this = e.mem.alloc(0x18);
        if case.word(0) == 1 {
            e.mem.set_u32(this + KEYS, 0x5000);
            e.mem.set_u32(this + KEY_TYPE, 3);
        }
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_data_get_sequence_data() {
    // Whether the source has keys; the two times; whether the result already holds an object.
    Diff::new(entry!(
        0x00a5_3910,
        bool_data::get_sequence_data(Ptr, f32, f32, Ptr)
    ))
    .goes_by_address(&[COPY_SEQUENCE])
    .inputs(&[Input::Flag, Input::F32, Input::F32, Input::Flag])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, case| {
        references(e);
        tables(e);
        let this = bool_data_object(e, 1, if case.word(0) == 1 { 4 } else { 0 }, 0x6000);
        let copy = bool_data_object(e, 0, 4, 0x6800);
        e.register_double(NI_OBJECT_CREATE_DEEP_COPY, move |e, a| {
            e.mem.set_u32(a[1], copy);
            let references = e.mem.u32(copy + 4);
            e.mem.set_u32(copy + 4, references + 1);
            Ret::default()
        });
        e.register(COPY_SEQUENCE, |e, a| {
            assert_eq!((e.mem.u32(a[6]), e.mem.u32(a[7])), (0, 0));
            e.mem.set_u32(a[6], 0x6900);
            e.mem.set_u32(a[7], 2);
            Ret::default()
        });
        let result = e.mem.alloc(4);
        if case.word(3) == 1 {
            let old = bool_data_object(e, 1, 0, 0);
            e.mem.set_u32(result, old);
        }
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits(), result]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_data_load_binary() {
    // The file version (old: type 5; new: the type read); the key count; the key type word.
    Diff::new(entry!(0x00a5_3a50, bool_data::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0x0a01_0067, 0x0a01_0068, 0x0a01_0069]),
            Input::Of(&[0, 4]),
            Input::Of(&[3, 5]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            tables(e);
            e.register(NI_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            let stream = e.mem.alloc(0x100);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 0x24c, input);
            e.mem.set_u32(stream + 0xd8, case.word(0));
            e.mem.set_u32(input + 8, READ);
            let words = [case.word(1), case.word(2)];
            let mut next = words.into_iter();
            e.register_double(READ, move |e, a| {
                let word = next.next().unwrap();
                e.mem.set_u32(a[1], word);
                ret(4)
            });
            let this = e.mem.alloc(0x18);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_data_save_binary() {
    // Whether there are keys; the write's answer.
    Diff::new(entry!(0x00a5_3b20, bool_data::save_binary(Ptr, Ptr)))
        .inputs(&[Input::Flag, Input::Of(&[0, 4, 0xffff_ffff])])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            tables(e);
            e.register(NI_OBJECT_SAVE_BINARY, |_, _| Ret::default());
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, WRITE);
            let stream = e.mem.alloc(0x254);
            e.mem.set_u32(stream + 0x250, output);
            let answer = case.word(1);
            e.register_double(WRITE, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                ret(answer)
            });
            let this = bool_data_object(e, 1, if case.word(0) == 1 { 2 } else { 0 }, 0x6000);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_data_get_viewer_strings() {
    // The key count; the array's capacity, size and growth step.
    Diff::new(entry!(0x00a5_3ba0, bool_data::get_viewer_strings(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 6, 0x7fff_ffff]),
            Input::Of(&[1, 4]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[2, 5]),
        ])
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, case| {
            references(e);
            e.map(RTTI, 4);
            e.map(NAME_NUM_KEYS, 4);
            e.mem.set_u32(RTTI, 0x0109_2222);
            e.register(NI_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xb1));
            e.register(NI_GET_VIEWER_STRING_UNSIGNED, |_, _| ret(0xb2));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            e.register(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
                Ret::default()
            });
            let this = bool_data_object(e, 1, case.word(0), 0);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, case.word(1) as u16);
            e.mem.set_u16(strings + 0xa, case.word(2) as u16);
            e.mem.set_u16(strings + 0xe, case.word(3) as u16);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
