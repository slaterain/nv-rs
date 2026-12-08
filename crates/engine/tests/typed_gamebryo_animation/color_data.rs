//! The differential tests of `NiColorData`'s typed functions
//! (`engine_typed::animation::color_data`) against their translations: the start and end keys'
//! guarantee, the destructor, the factory, the equality, the key replacement, the sequence
//! trimming, the binary load and save and the viewer strings.
//!
//! The world: a `NiColorData` object (vtable, key count, keys, type, key size), the colour rows
//! of the animation key tables in `.data` holding the stand-ins of the per-type functions
//! (delete, compare, save, load), and the `NiObject`, stream, allocator and viewer-string
//! functions the code calls by address. The two functions taking times (`GuaranteeKeysAtStartAndEnd`
//! and `GetSequenceData`) run under both threads' control words, as the family does: they only
//! move the floats through the x87, but the animation keys functions they call do their
//! arithmetic there. The animation keys family's `CopySequence` and `GuaranteeKeyAtStartAndEnd`
//! run for real, named with the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{self, color_data};

const RTTI: u32 = 0x011f_3750;
const KEY_SIZES: u32 = 0x011f_376a;
const KEY_DELETERS: u32 = 0x011f_38e8;
const KEY_COMPARERS: u32 = 0x011f_3b28;
const KEY_SAVERS: u32 = 0x011f_3a98;
const KEY_LOADERS: u32 = 0x011f_3df8;

const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_VALUE: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The stand-ins the per-key-type tables point at, the stream's read and write functions, and an
/// object's vtable delete slot.
const DELETER: u32 = 0x7100_0030;
const COMPARER: u32 = 0x7100_0040;
const SAVER: u32 = 0x7100_0050;
const LOADER: u32 = 0x7100_0020;
const READ: u32 = 0x7200_0008;
const WRITE: u32 = 0x7300_0004;
const DELETE_SLOT: u32 = 0x7400_0004;

/// The start and end times tried by the sequence test: before the keys, among them, past them,
/// inverted and NaN.
const STARTS: [u32; 4] = [0x0000_0000, 0x3fc0_0000, 0x4080_0000, 0x7fc0_0000];
const ENDS: [u32; 4] = [0x4000_0000, 0x4060_0000, 0x4080_0000, 0x7fc0_0000];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data pages the code reads (the animation key tables and the RTTI record at
/// 0x011f3xxx, the viewer-string label at 0x0109_7164).
fn pages(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.map(0x0109_7000, 0x1000);
}

/// The exe's colour key tables for every type (sizes 0x10 + type, one stand-in each): the deleter
/// (it marks its block), the comparer (the two first words equal), the saver and the loader
/// (nothing), and the RTTI record.
fn world(e: &mut Engine) {
    pages(e);
    e.mem.set_u32(RTTI, 0x0444_0000);
    for key_type in 0..8u32 {
        e.mem.set_u8(KEY_SIZES + key_type, 0x10 + key_type as u8);
    }
    for (table, function) in [
        (KEY_DELETERS, DELETER),
        (KEY_COMPARERS, COMPARER),
        (KEY_SAVERS, SAVER),
        (KEY_LOADERS, LOADER),
    ] {
        for key_type in 0..8u32 {
            e.mem.set_u32(table + 4 * key_type, function);
        }
    }
    e.register(DELETER, |e, a| {
        e.mem.set_u32(a[0], 0xdead_beef);
        Ret::default()
    });
    e.register(COMPARER, |e, a| {
        (e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
    });
    e.register(SAVER, |_, _| Ret::default());
    e.register(LOADER, |_, _| Ret::default());
}

/// A `NiColorData` (0x18 bytes) with its fields set.
fn data(e: &mut Engine, count: u32, keys: u32, key_type: u32, size: u8) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 8, count);
    e.mem.set_u32(this + 0xc, keys);
    e.mem.set_u32(this + 0x10, key_type);
    e.mem.set_u8(this + 0x14, size);
    this
}

#[test]
fn color_data_guarantee_keys_at_start_and_end() {
    // The two times, the key type (a colour key, or an Euler rotation key whose three sequences
    // are guaranteed in turn), the key count of the colour case, whether the data has keys, and
    // (with one key) whether its time is the start.
    Diff::new(entry!(
        0x00a3_d0e0,
        color_data::guarantee_keys_at_start_and_end(Ptr, f32, f32)
    ))
    .family(&animation::ANIMATION)
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::Of(&[3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        // The per-type function appends a key at the time it is given: one more key, the array
        // moved on. Index 3 for the Euler sequences' content 0 keys, 21 for the colour keys.
        for index in [3u32, 21] {
            e.mem.set_u32(0x011f_3810 + 4 * index, 0x00ee_0100);
        }
        e.register_double(0x00ee_0100, |e, a| {
            let keys = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], keys.wrapping_add(0x20));
            let count = e.mem.u32(a[2]);
            e.mem.set_u32(a[2], count.wrapping_add(1));
            ret(0)
        });
        let this = e.mem.alloc(0x18);
        if case.word(2) == 4 {
            // An Euler key with three colour sequences: two keys, one key at the start time (so
            // the guarantee leaves it alone), and none.
            let euler = e.mem.alloc(0x48);
            let first = e.mem.alloc(0x30);
            let second = e.mem.alloc(0x10);
            e.mem.set_u32(first, 0x3f80_0000);
            e.mem.set_u32(second, case.f32(0).to_bits());
            e.mem.set_u32(euler + 0x14, 2);
            e.mem.set_u32(euler + 0x18, 1);
            e.mem.set_u32(euler + 0x20, 3);
            e.mem.set_u32(euler + 0x24, 3);
            e.mem.set_u32(euler + 0x28, 3);
            e.mem.set_u32(euler + 0x30, first);
            e.mem.set_u32(euler + 0x34, second);
            e.mem.set_u32(this + 0xc, euler);
            e.mem.set_u32(this + 0x10, 4);
        } else {
            let count = case.word(3);
            let keys = if count != 0 { e.mem.alloc(0x40) } else { 0 };
            if keys != 0 {
                let first = if case.word(4) == 1 {
                    case.f32(0).to_bits()
                } else {
                    case.f32(0).to_bits() ^ 1
                };
                e.mem.set_u32(keys, first);
            }
            e.mem.set_u32(this + 8, count);
            e.mem.set_u32(this + 0xc, keys);
            e.mem.set_u32(this + 0x10, 3);
        }
        vec![this, case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .max_cases(400)
    .run()
    .assert_same();
}

#[test]
fn color_data_destruct() {
    // Whether the data has a key array, and its type (whose table row deletes it).
    Diff::new(entry!(0x00a3_d120, color_data::destruct(Ptr)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            e.register_double(NI_OBJECT_DESTRUCT, |_, _| ret(0));
            let this = e.mem.alloc(0x18);
            let old_keys = e.mem.alloc(0x10);
            e.mem
                .set_u32(this + 0xc, if case.word(0) == 1 { old_keys } else { 0 });
            e.mem.set_u32(this + 0x10, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn color_data_create_object() {
    // Whether the allocator succeeds.
    Diff::new(entry!(0x00a3_d150, color_data::create_object() -> Ptr))
        .inputs(&[Input::Of(&[1, 0])])
        .setup(|e, case| {
            let block = e.mem.alloc(0x18);
            e.mem.write(block, &[0xaa; 0x18]);
            let works = case.word(0) == 1;
            e.register_double(NI_ALLOCATE, move |_, _| ret(if works { block } else { 0 }));
            // The base constructor: a marker in the reference count, which the factory leaves
            // alone.
            e.register_double(NI_OBJECT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x1234);
                ret(0)
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn color_data_is_equal() {
    // The base answer; this key count; a header field that differs (count, type or size); a key
    // that differs (none, the first, the last).
    Diff::new(entry!(
        0x00a3_d190,
        color_data::is_equal(Ptr, Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let base = case.word(0) == 1;
        e.register_double(NI_OBJECT_IS_EQUAL, move |_, _| ret(base as u32));
        let count = case.word(1);
        let this = e.mem.alloc(0x18);
        let other = e.mem.alloc(0x18);
        let this_keys = e.mem.alloc(0x24);
        let other_keys = e.mem.alloc(0x24);
        for i in 0..3u32 {
            e.mem.set_u32(this_keys + 0xc * i, i + 1);
            e.mem.set_u32(other_keys + 0xc * i, i + 1);
        }
        for (object, keys) in [(this, this_keys), (other, other_keys)] {
            e.mem.set_u32(object + 8, count);
            e.mem.set_u32(object + 0xc, keys);
            e.mem.set_u32(object + 0x10, 3);
            e.mem.set_u8(object + 0x14, 0x0c);
        }
        match case.word(2) {
            1 => e.mem.set_u32(other + 8, count + 1),
            2 => e.mem.set_u32(other + 0x10, 4),
            3 => e.mem.set_u8(other + 0x14, 8),
            _ => {}
        }
        match case.word(3) {
            1 => e.mem.set_u32(other_keys, 9),
            2 => e.mem.set_u32(other_keys + 0x18, 9),
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn color_data_replace_anim() {
    // The old keys present; the key type; the new keys present; the new count.
    Diff::new(entry!(
        0x00a3_d210,
        color_data::replace_anim(Ptr, u32, u32, u32)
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
fn color_data_get_sequence_data() {
    // Whether the deep copy is made, this key count, the result slot (empty, the copy, another
    // object), the copy's reference count, and the two times.
    Diff::new(entry!(
        0x00a3_d270,
        color_data::get_sequence_data(Ptr, f32, f32, Ptr)
    ))
    .family(&animation::ANIMATION)
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
        Input::Of(&STARTS),
        Input::Of(&ENDS),
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        let copy = e.mem.alloc(0x18);
        let other = e.mem.alloc(0x18);
        let keys = e.mem.alloc(0x40);
        let new_array = e.mem.alloc(0x40);
        let existing = e.mem.alloc(0x10);
        let result = e.mem.alloc(4);
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable + 4, DELETE_SLOT);
        for object in [copy, other] {
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(object + 4, 1);
        }
        e.mem.set_u32(copy + 4, case.word(3));
        e.mem.set_u32(copy + 0xc, existing);
        e.mem.set_u32(copy + 0x10, 3);
        e.mem.set_u8(copy + 0x14, 0x0c);
        let make = case.word(0) == 1;
        let num_keys = if make { case.word(1) } else { 0 };
        e.mem.set_u32(this + 8, num_keys);
        e.mem.set_u32(this + 0xc, keys);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u8(this + 0x14, 0x0c);
        e.mem.set_u32(
            result,
            match case.word(2) {
                0 => 0,
                1 => copy,
                _ => other,
            },
        );
        for (i, time) in [0.0f32, 1.0, 2.0, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_u32(keys + 0xc * i as u32, time.to_bits());
        }
        // The animation key tables for the colour rows (type 3, content 3: index 21).
        e.mem.set_u8(0x011f_3758 + 21, 0x0c);
        e.mem.set_u32(0x011f_3930 + 4 * 21, 0x00ee_0200);
        e.mem.set_u32(0x011f_39c0 + 4 * 21, 0x00ee_0300);
        e.register_double(0x00ee_0200, move |_, _| ret(new_array));
        e.register_double(0x00ee_0300, |e, a| {
            for i in 0..3u32 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            ret(0)
        });
        e.register_double(NI_OBJECT_CREATE_DEEP_COPY, move |e, a| {
            if make {
                e.mem.set_u32(a[1], copy);
            }
            ret(0)
        });
        e.register_double(INTERLOCKED_INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register_double(INTERLOCKED_DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register_double(DELETE_SLOT, |_, _| ret(0));
        vec![this, case.word(4), case.word(5), result]
    })
    .run()
    .assert_same();
}

#[test]
fn color_data_load_binary() {
    // The key count read; the key type; the read's byte count; whether the loader gives keys;
    // whether the data already has keys (deleted by the replacement).
    Diff::new(entry!(0x00a3_d370, color_data::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[4, 8]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            e.register_double(NI_OBJECT_LOAD_BINARY, |_, _| ret(0));
            let gives = case.word(3) == 1;
            e.register_double(LOADER, move |e, _| {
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
fn color_data_save_binary() {
    // The key count; the key type; the write's byte count.
    Diff::new(entry!(0x00a3_d410, color_data::save_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1]), Input::Of(&[4, 8])])
        .setup(|e, case| {
            world(e);
            e.register_double(NI_OBJECT_SAVE_BINARY, |_, _| ret(0));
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
fn color_data_get_viewer_strings() {
    // The key count; the array's capacity, size and grow step.
    Diff::new(entry!(
        0x00a3_d490,
        color_data::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 9]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        pages(e);
        e.mem.set_u32(RTTI, 0x0444_0000);
        e.register(NI_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| 0x0600_0001u32.into_ret());
        e.register(NI_GET_VIEWER_STRING_VALUE, |_, _| 0x0600_0002u32.into_ret());
        e.register(STRINGS_GROW, |_, _| Ret::default());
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
