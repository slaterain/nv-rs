//! The differential tests of `NiTransformData` (`engine_typed::animation::transform_data`)
//! against its translation: the object's creation and destruction, the key lists' replacement,
//! the range copies, the NIF load and save, the equality test and the viewer strings.
//!
//! The world: the exe's key tables in `.data` (delete, create, load, equal and save functions and
//! the key sizes) filled with stand-ins, the animation keys' own tables for the range copies, the
//! stream read and write functions, the viewer-string helpers and the counted objects'
//! interlocked operations. The file has no float arithmetic; the times are copies, so each
//! comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{transform_data, ANIMATION};
use std::collections::VecDeque;

/// The exe's key tables in `.data`.
const ROT_DELETE: u32 = 0x011f_38d0;
const POS_DELETE: u32 = 0x011f_38b8;
const SCALE_DELETE: u32 = 0x011f_38a0;
const ROT_CREATE: u32 = 0x011f_3de0;
const POS_CREATE: u32 = 0x011f_3dc8;
const SCALE_CREATE: u32 = 0x011f_3db0;
const ROT_LOAD: u32 = 0x011f_37b0;
const POS_LOAD: u32 = 0x011f_3798;
const SCALE_LOAD: u32 = 0x011f_3780;
const ROT_EQUAL: u32 = 0x011f_3b10;
const POS_EQUAL: u32 = 0x011f_3af8;
const SCALE_EQUAL: u32 = 0x011f_3ae0;
const ROT_SAVE: u32 = 0x011f_3a80;
const POS_SAVE: u32 = 0x011f_3a68;
const SCALE_SAVE: u32 = 0x011f_3a50;
const ROT_SIZE: u32 = 0x011f_3764;
const POS_SIZE: u32 = 0x011f_375e;
const SCALE_SIZE: u32 = 0x011f_3758;
const START_AND_END_FUNCTIONS: u32 = 0x011f_3810;
const ARRAY_FUNCTIONS: u32 = 0x011f_3930;
const COPY_FUNCTIONS: u32 = 0x011f_39c0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const RTTI: u32 = 0x011f_3fbc;

/// The exe's callees the tests stand in for.
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const BASE_SAVE_BINARY: u32 = 0x00a8_9af0;
const EULER_KEYS_RELEASE: u32 = 0x00a2_9ad0;
const WARNING: u32 = 0x00a2_9680;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_USHORT: u32 = 0x00a7_d490;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The stand-ins the key tables point at, one per table entry (`+ type`).
const ROT_DELETE_FN: u32 = 0x0300_0100;
const POS_DELETE_FN: u32 = 0x0300_0200;
const SCALE_DELETE_FN: u32 = 0x0300_0300;
const ROT_CREATE_FN: u32 = 0x0300_0400;
const POS_CREATE_FN: u32 = 0x0300_0500;
const SCALE_CREATE_FN: u32 = 0x0300_0600;
const ROT_LOAD_FN: u32 = 0x0300_0700;
const POS_LOAD_FN: u32 = 0x0300_0800;
const SCALE_LOAD_FN: u32 = 0x0300_0900;
const ROT_EQUAL_FN: u32 = 0x0300_0a00;
const POS_EQUAL_FN: u32 = 0x0300_0b00;
const SCALE_EQUAL_FN: u32 = 0x0300_0c00;
const ROT_SAVE_FN: u32 = 0x0300_0d00;
const POS_SAVE_FN: u32 = 0x0300_0e00;
const SCALE_SAVE_FN: u32 = 0x0300_0f00;
const START_AND_END_FN: u32 = 0x0300_1000;
const MAKE: u32 = 0x0300_1100;
const COPY: u32 = 0x0300_1110;
const LOG: u32 = 0x0300_1120;

/// The exe's data pages and the key tables, every entry a stand-in's own address (so a wrong
/// table or type shows in the calls).
fn world(e: &mut Engine) {
    e.map(0x011f_3000, 0x2000);
    e.map(0x011f_6000, 0x1000);
    e.mem.set_u32(MEMORY_MANAGER, MEMORY_MANAGER);
    for kind in 0..8u32 {
        for (table, base) in [
            (ROT_DELETE, ROT_DELETE_FN),
            (POS_DELETE, POS_DELETE_FN),
            (SCALE_DELETE, SCALE_DELETE_FN),
            (ROT_CREATE, ROT_CREATE_FN),
            (POS_CREATE, POS_CREATE_FN),
            (SCALE_CREATE, SCALE_CREATE_FN),
            (ROT_LOAD, ROT_LOAD_FN),
            (POS_LOAD, POS_LOAD_FN),
            (SCALE_LOAD, SCALE_LOAD_FN),
            (ROT_EQUAL, ROT_EQUAL_FN),
            (POS_EQUAL, POS_EQUAL_FN),
            (SCALE_EQUAL, SCALE_EQUAL_FN),
            (ROT_SAVE, ROT_SAVE_FN),
            (POS_SAVE, POS_SAVE_FN),
            (SCALE_SAVE, SCALE_SAVE_FN),
        ] {
            e.mem.set_u32(table + 4 * kind, base + kind);
        }
        e.mem.set_u8(ROT_SIZE + kind, 0x10 + kind as u8);
        e.mem.set_u8(POS_SIZE + kind, 0x20 + kind as u8);
        e.mem.set_u8(SCALE_SIZE + kind, 0x30 + kind as u8);
    }
    // The start/end table indexes `type + 6 * content`, up to 7 + 12.
    for i in 0..20u32 {
        e.mem
            .set_u32(START_AND_END_FUNCTIONS + 4 * i, START_AND_END_FN + i);
        e.mem.set_u32(ARRAY_FUNCTIONS + 4 * i, MAKE);
        e.mem.set_u32(COPY_FUNCTIONS + 4 * i, COPY);
    }
    for i in 0..24u32 {
        e.mem.set_u8(SCALE_SIZE + i, 8);
    }
}

/// The stand-ins every table entry holds: the deletes, creates, loads, equals, saves and the
/// start/end function (which grows its list), the array maker and key copy of the range copies,
/// the memory manager's allocate, the object's base methods, the viewer-string helpers, the
/// counted objects' delete and the interlocked operations.
fn stand_ins(e: &mut Engine) {
    for i in 0..8u32 {
        for base in [
            ROT_DELETE_FN,
            POS_DELETE_FN,
            SCALE_DELETE_FN,
            ROT_LOAD_FN,
            POS_LOAD_FN,
            SCALE_LOAD_FN,
            ROT_SAVE_FN,
            POS_SAVE_FN,
            SCALE_SAVE_FN,
        ] {
            e.register(base + i, |_, _| Ret::default());
        }
        for base in [ROT_CREATE_FN, POS_CREATE_FN, SCALE_CREATE_FN] {
            e.register(base + i, |_, a| (0x7000 + a[1]).into_ret());
        }
        for base in [ROT_EQUAL_FN, POS_EQUAL_FN, SCALE_EQUAL_FN] {
            e.register(base + i, |_, a| u32::from(a[0] == a[1]).into_ret());
        }
    }
    for i in 0..20u32 {
        e.register(START_AND_END_FN + i, |e, a| {
            let count = e.mem.u32(a[2]).wrapping_add(1);
            e.mem.set_u32(a[2], count);
            let keys = e.mem.u32(a[1]).wrapping_add(8);
            e.mem.set_u32(a[1], keys);
            Ret::default()
        });
    }
    e.register(MAKE, |e, a| e.mem.alloc(8 * a[0]).into_ret());
    e.register(COPY, |e, a| {
        for i in 0..2u32 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        Ret::default()
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
    e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
    e.register(OBJECT_LOAD_BINARY, |_, _| Ret::default());
    e.register(OBJECT_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
    e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
    e.register(EULER_KEYS_RELEASE, |_, _| Ret::default());
    e.register(WARNING, |_, _| Ret::default());
    e.register(NI_GET_VIEWER_STRING, |_, a| a[0].into_ret());
    e.register(NI_GET_VIEWER_STRING_USHORT, |_, a| (a[0] + a[1]).into_ret());
    e.register(STRINGS_GROW, |_, _| Ret::default());
    e.register(STRINGS_SET_AT, |e, a| {
        let size = e.mem.u16(a[0] + 0xa);
        e.mem.set_u16(a[0] + 0xa, size + 1);
        let text = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 0x10 + 4 * u32::from(size), text);
        Ret::default()
    });
    e.register(LOG, |_, _| Ret::default());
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

/// An empty `NiTransformData` (every field zero).
fn data(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x2c);
    e.mem.write(this, &[0; 0x2c]);
    this
}

/// A counted `NiTransformData` (count at +4, every key list empty).
fn counted_data(e: &mut Engine, count: u32) -> u32 {
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 4, LOG);
    let object = e.mem.alloc(0x2c);
    e.mem.write(object, &[0; 0x2c]);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

#[test]
fn guarantee_keys_at_start_and_end_runs_on_each_list_with_keys() {
    // The three lists' counts, types and keys; the range's begin and end.
    Diff::new(entry!(
        0x00a4_df40,
        transform_data::guarantee_keys_at_start_and_end(Ptr<_>, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
    ])
    .max_cases(300)
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        e.map(0x1000, 0x1000);
        e.mem.set_u32(0x1000, x87_quiet_bits(case.f32(6).to_bits()));
        e.mem.set_u32(0x1100, x87_quiet_bits(case.f32(7).to_bits()));
        e.mem.set_u32(0x1200, x87_quiet_bits(case.f32(6).to_bits()));
        let this = data(e);
        for (i, (count, kind, keys)) in [(8, 0x10, 0x20), (0xa, 0x14, 0x24), (0xc, 0x18, 0x28)]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u16(this + count, case.word(2 * i) as u16);
            e.mem.set_u32(this + kind, case.word(2 * i + 1));
            e.mem.set_u32(this + keys, 0x1000 + 0x100 * i as u32);
        }
        vec![this, case.f32(6).to_bits(), case.f32(7).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn create_builds_empty_transform_data() {
    // Whether operator new fails.
    Diff::new(entry!(0x00a4_e040, transform_data::create() -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let fails = case.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if fails {
                    return 0u32.into_ret();
                }
                let block = e.mem.alloc(a[0]);
                e.mem.write(block, &[0xee; 0x2c]);
                block.into_ret()
            });
            e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn take_position_keys_takes_or_clears_the_list() {
    // The keys, the count and the type.
    Diff::new(entry!(
        0x00a4_e0b0,
        transform_data::take_position_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 0x500]),
        Input::Of(&[0, 1, 0x1_0003]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        world(e);
        let this = data(e);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn take_scale_keys_takes_or_clears_the_list() {
    // The keys, the count and the type.
    Diff::new(entry!(
        0x00a4_e0f0,
        transform_data::take_scale_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 0x500]),
        Input::Of(&[0, 1, 0x1_0003]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        world(e);
        let this = data(e);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_fields_then_every_key() {
    // The base answer; whether the counts, types, sizes and keys match; the equal functions'
    // answer.
    Diff::new(entry!(
        0x00a4_e130,
        transform_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let this = data(e);
        let other = data(e);
        let same_keys = case.word(5) != 0;
        for (i, (count, kind, size, keys)) in [
            (8, 0x10, 0x1c, 0x20),
            (0xa, 0x14, 0x1d, 0x24),
            (0xc, 0x18, 0x1e, 0x28),
        ]
        .into_iter()
        .enumerate()
        {
            let i = i as u32;
            e.mem.set_u16(this + count, 1 + i as u16);
            e.mem.set_u32(this + kind, 1 + i);
            e.mem.set_u8(this + size, 0x10 + i as u8);
            e.mem.set_u32(this + keys, 0x7000 + 0x100 * i);
            let differs = i == 0 && case.word(1) == 0;
            e.mem
                .set_u16(other + count, 1 + i as u16 + u16::from(differs));
            let differs = i == 0 && case.word(2) == 0;
            e.mem.set_u32(other + kind, 1 + i + u32::from(differs));
            let differs = i == 0 && case.word(3) == 0;
            e.mem
                .set_u8(other + size, 0x10 + i as u8 + u8::from(differs));
            let other_keys = if same_keys {
                0x7000 + 0x100 * i
            } else {
                0x9000 + 0x100 * i
            };
            e.mem.set_u32(other + keys, other_keys);
        }
        let base = case.word(0) != 0;
        e.register_double(OBJECT_IS_EQUAL, move |_, _| u32::from(base).into_ret());
        let selector = case.word(4);
        for kind in 0..8u32 {
            for base in [ROT_EQUAL_FN, POS_EQUAL_FN, SCALE_EQUAL_FN] {
                e.register_double(base + kind, move |_, a| {
                    u32::from(selector == 0 || a[0] == a[1]).into_ret()
                });
            }
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_body_deletes_every_key_list() {
    // Whether each list has keys, and its type (rotation type 4: Euler keys).
    Diff::new(entry!(0x00a4_e270, transform_data::destructor_body(Ptr<_>)))
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 4]),
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            stand_ins(e);
            let this = data(e);
            for (i, (keys, kind)) in [(0x20, 0x10), (0x24, 0x14), (0x28, 0x18)]
                .into_iter()
                .enumerate()
            {
                if case.word(2 * i) != 0 {
                    e.mem.set_u32(this + keys, 0x7000);
                }
                e.mem.set_u32(this + kind, case.word(2 * i + 1));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn set_rotation_keys_deletes_and_takes_or_empties() {
    // The list's current keys and type; the new keys, count and type.
    Diff::new(entry!(
        0x00a4_e2e0,
        transform_data::set_rotation_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 0x500]),
        Input::Of(&[0, 1, 0x1_0003]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let this = data(e);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x20, 0x7000);
        }
        e.mem.set_u32(this + 0x10, case.word(1));
        vec![this, case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_position_keys_deletes_and_takes_or_empties() {
    // The list's current keys and type; the new keys, count and type.
    Diff::new(entry!(
        0x00a4_e350,
        transform_data::set_position_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x500]),
        Input::Of(&[0, 1, 0x1_0003]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let this = data(e);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x24, 0x7000);
        }
        e.mem.set_u32(this + 0x14, case.word(1));
        vec![this, case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_scale_keys_deletes_and_takes_or_empties() {
    // The list's current keys and type; the new keys, count and type.
    Diff::new(entry!(
        0x00a4_e3b0,
        transform_data::set_scale_keys(Ptr<_>, u32, u32, u32)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x500]),
        Input::Of(&[0, 1, 0x1_0003]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let this = data(e);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x28, 0x7000);
        }
        e.mem.set_u32(this + 0x18, case.word(1));
        vec![this, case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_on_bit_0() {
    // The flags; whether the lists have keys and their types.
    Diff::new(entry!(
        0x00a4_e5b0,
        transform_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 4]),
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = data(e);
        if case.word(1) != 0 {
            e.mem.set_u32(this + 0x20, 0x7000);
        }
        e.mem.set_u32(this + 0x10, case.word(2));
        if case.word(3) != 0 {
            e.mem.set_u32(this + 0x24, 0x7100);
        }
        e.mem.set_u32(this + 0x14, case.word(4));
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn get_sequence_data_copies_each_list_into_the_copy() {
    // The three lists' counts, types and keys; the deep copy's answer; the data slot's old
    // object; the range's begin and end.
    Diff::new(entry!(
        0x00a4_e410,
        transform_data::get_sequence_data(Ptr<_>, f32, f32, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::F32,
    ])
    .max_cases(400)
    .expect_stops(|case| {
        // A failed deep copy is still given the key lists: reading a null object stops.
        case.word(6) == 0 && [0, 2, 4].into_iter().any(|i| case.word(i) != 0)
    })
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let copy = counted_data(e, 0);
        let other = counted_data(e, 1);
        let made = if case.word(6) != 0 { copy } else { 0 };
        e.register_double(OBJECT_CREATE_DEEP_COPY, move |e, a| {
            e.mem.set_u32(a[1], made);
            if made != 0 {
                e.mem.set_u32(made + 4, 1);
            }
            Ret::default()
        });
        let this = data(e);
        for (i, (count, kind, keys)) in [(8, 0x10, 0x20), (0xa, 0x14, 0x24), (0xc, 0x18, 0x28)]
            .into_iter()
            .enumerate()
        {
            let n = case.word(2 * i);
            let keys_at = e.mem.alloc(8 * n.max(1));
            for k in 0..n {
                e.mem.set_u32(keys_at + 8 * k, case.f32(8).to_bits());
                e.mem.set_u32(keys_at + 8 * k + 4, case.f32(9).to_bits());
            }
            e.mem.set_u16(this + count, n as u16);
            e.mem.set_u32(this + kind, case.word(2 * i + 1));
            e.mem.set_u32(this + keys, keys_at);
        }
        let out = e.mem.alloc(4);
        e.mem.set_u32(
            out,
            match case.word(7) {
                0 => 0,
                1 => other,
                _ => copy,
            },
        );
        vec![this, case.f32(8).to_bits(), case.f32(9).to_bits(), out]
    })
    .run()
    .assert_same();
}

const BINARY_READ: u32 = 0x0300_2000;
const BINARY_WRITE: u32 = 0x0300_2004;

#[test]
fn load_binary_reads_the_three_key_lists() {
    // The rotation count and type, the scale count and type (the position list is empty).
    Diff::new(entry!(
        0x00a4_e5d0,
        transform_data::load_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 2, 0x1_0002]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        let mut answers = VecDeque::new();
        answers.push_back(case.word(0));
        if case.word(0) != 0 {
            answers.push_back(case.word(1));
        }
        answers.push_back(0);
        answers.push_back(case.word(2));
        if case.word(2) != 0 {
            answers.push_back(case.word(3));
        }
        e.register_double(BINARY_READ, move |e, a| {
            let word = answers.pop_front().unwrap_or(0);
            e.mem.set_u32(a[1], word);
            4u32.into_ret()
        });
        let stream = e.mem.alloc(0x300);
        e.mem.write(stream, &[0; 0x300]);
        let input = e.mem.alloc(0x10);
        e.mem.write(input, &[0; 0x10]);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(input + 8, BINARY_READ);
        let this = data(e);
        vec![this, stream]
    })
    .goes_by_address(&[0x00a2_9680])
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_each_list() {
    // The three lists' counts and types.
    Diff::new(entry!(
        0x00a4_e810,
        transform_data::save_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        e.register(BINARY_WRITE, |e, a| {
            let position = e.mem.u32(a[0] + 4);
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0] + 0x10 + position, word);
            4u32.into_ret()
        });
        let stream = e.mem.alloc(0x300);
        e.mem.write(stream, &[0; 0x300]);
        let output = e.mem.alloc(0x100);
        e.mem.write(output, &[0; 0x100]);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, BINARY_WRITE);
        let this = data(e);
        e.mem.set_u16(this + 8, case.word(0) as u16);
        e.mem.set_u32(this + 0x10, case.word(1));
        e.mem.set_u32(this + 0x20, 0x7000);
        e.mem.set_u16(this + 0xc, case.word(2) as u16);
        e.mem.set_u32(this + 0x18, case.word(3));
        e.mem.set_u32(this + 0x28, 0x7200);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_class_and_counts() {
    // The three counts; the strings' size, capacity and step.
    Diff::new(entry!(
        0x00a4_e990,
        transform_data::get_viewer_strings(Ptr<_>, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 5]),
        Input::Of(&[1, 3]),
    ])
    .setup(|e, case| {
        world(e);
        stand_ins(e);
        e.mem.set_u32(RTTI, 0x0108_0000);
        let this = data(e);
        e.mem.set_u16(this + 8, case.word(0) as u16);
        e.mem.set_u16(this + 0xa, case.word(1) as u16);
        e.mem.set_u16(this + 0xc, case.word(2) as u16);
        let strings = e.mem.alloc(0x100);
        e.mem.write(strings, &[0; 0x100]);
        e.mem.set_u16(strings + 8, case.word(3) as u16);
        e.mem.set_u16(strings + 0xa, case.word(4) as u16);
        e.mem.set_u16(strings + 0xe, case.word(5) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
