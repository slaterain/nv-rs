//! The differential tests of `NiFloatData`'s typed functions
//! (`engine_typed::animation::float_data`) against their translations: the destructor, the
//! factory, the equality, the key setters, the sequence trimming, the binary load and save and the
//! viewer strings. The world: a `NiFloatData` object (vtable, key count, keys, type, key size), the
//! animation key tables in `.data` holding the stand-ins of the per-type functions (delete, load,
//! after-load, compare, save), and the `NiObject`, stream, allocator and viewer-string functions
//! the code calls by address.
//!
//! The two functions taking times (`GuaranteeKeysAtStartAndEnd`, `GetSequenceData`) run under both
//! threads' control words, as the family does: they only move the floats through the x87, but the
//! animation keys functions they call do their arithmetic there.
//!
//! What stands in: everything the code calls by address. The animation keys family's
//! `CopySequence` and `GuaranteeKeyAtStartAndEnd` run for real, named with the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{self, float_data};

const ONE: u32 = 0x3f80_0000;
const NAN: u32 = 0x7fc0_0000;

/// The start and end times tried by the sequence tests: before the keys, among them, past them,
/// inverted and NaN.
const STARTS: [u32; 4] = [0x0000_0000, 0x3fc0_0000, 0x4080_0000, NAN];
const ENDS: [u32; 4] = [0x4000_0000, 0x4060_0000, 0x4080_0000, NAN];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data pages the code reads (the animation key tables and the RTTI record at 0x011f3xxx,
/// the viewer-string label at 0x0109_7164).
fn world(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.map(0x0109_7000, 0x1000);
}

/// What every test adds: the family (so its `typed_call!`s reach the real functions), both
/// threads' control words, and the call budget.
trait Fresh {
    fn fresh(self) -> Diff;
}

impl Fresh for Diff {
    fn fresh(self) -> Diff {
        self.family(&animation::ANIMATION)
            .control_words(&[MAIN_THREAD, OTHER_THREADS])
    }
}

#[test]
fn float_data_guarantee_keys_at_start_and_end() {
    // The two times, the key type (a float key, or an Euler rotation key whose three sequences
    // are guaranteed in turn) and whether the data has keys.
    Diff::new(entry!(
        0x00a3_cc40,
        float_data::ni_float_data_guarantee_keys_at_start_and_end(Ptr, f32, f32)
    ))
    .fresh()
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::Of(&[3, 4]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        e.mem.set_u32(0x011f_3810 + 12, 0x00ee_0100);
        // The per-type function appends a key at the time it is given: one more key, the array
        // moved on.
        e.register_double(0x00ee_0100, |e, a| {
            let keys = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], keys.wrapping_add(0x20));
            let count = e.mem.u32(a[2]);
            e.mem.set_u32(a[2], count.wrapping_add(1));
            ret(0)
        });
        let this = e.mem.alloc(0x18);
        if case.word(2) == 3 {
            e.mem
                .set_u32(this + 0xc, if case.word(3) == 1 { 0x7000 } else { 0 });
            e.mem.set_u32(this + 0x10, 3);
        } else {
            // An Euler key with three float sequences: two keys, one key at the start time (so the
            // guarantee leaves it alone), and none.
            let euler = e.mem.alloc(0x48);
            let first = e.mem.alloc(0x30);
            let second = e.mem.alloc(0x10);
            e.mem.set_u32(first, ONE);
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
        }
        vec![this, case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .max_cases(400)
    .run()
    .assert_same();
}

#[test]
fn float_data_destruct() {
    // Whether the data has a key array, and its type (whose table row deletes it).
    Diff::new(entry!(0x00a3_cc80, float_data::ni_float_data_destruct(Ptr)))
        .fresh()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            for key_type in 0..4u32 {
                e.mem.set_u32(0x011f_38a0 + 4 * key_type, 0x00ee_0100);
            }
            e.register_double(0x00ee_0100, |e, a| {
                e.mem.set_u32(a[0], 0xdead);
                ret(0)
            });
            e.register_double(0x00a5_d3d0, |_, _| ret(0));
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
fn float_data_set_anim() {
    // The keys, count and type: all set, or one missing (which clears the four fields).
    Diff::new(entry!(
        0x00a3_ccb0,
        float_data::fn_00a3ccb0(Ptr, u32, u32, u32)
    ))
    .fresh()
    .inputs(&[
        Input::Of(&[0, 0x6000]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        let this = e.mem.alloc(0x18);
        e.mem.write(this, &[0xaa; 0x18]);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_data_create_object() {
    // Whether the allocator succeeds.
    Diff::new(entry!(
        0x00a3_cd00,
        float_data::ni_float_data_create_object() -> Ptr
    ))
    .fresh()
    .inputs(&[Input::Of(&[1, 0])])
    .setup(|e, case| {
        world(e);
        let block = e.mem.alloc(0x18);
        e.mem.write(block, &[0xaa; 0x18]);
        let works = case.word(0) == 1;
        e.register_double(0x00aa_13e0, move |_, _| ret(if works { block } else { 0 }));
        // The base constructor: a marker in the reference count, which the factory leaves alone.
        e.register_double(0x00a5_d3a0, |e, a| {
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
fn float_data_is_equal() {
    // The base answer, this key count, a header field that differs (count, type or size), and a
    // key that differs (none, the first, the last).
    Diff::new(entry!(
        0x00a3_cd40,
        float_data::ni_float_data_is_equal(Ptr, Ptr) -> bool
    ))
    .fresh()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        for key_type in 0..4u32 {
            e.mem.set_u32(0x011f_3ae0 + 4 * key_type, 0x00ee_0100);
        }
        e.register_double(0x00ee_0100, |e, a| {
            ret((e.mem.u32(a[0]) == e.mem.u32(a[1])) as u32)
        });
        let base = case.word(0) == 1;
        e.register_double(0x00a5_d470, move |_, _| ret(base as u32));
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
fn float_data_replace_anim() {
    // The new keys, count and type: all set, or one missing (the old keys deleted either way).
    Diff::new(entry!(
        0x00a3_cdc0,
        float_data::ni_float_data_replace_anim(Ptr, u32, u32, u32)
    ))
    .fresh()
    .inputs(&[
        Input::Of(&[0, 0x6000]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, case| {
        world(e);
        for key_type in 0..4u32 {
            e.mem.set_u32(0x011f_38a0 + 4 * key_type, 0x00ee_0100);
        }
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        e.register_double(0x00ee_0100, |e, a| {
            e.mem.set_u32(a[0], 0xdead);
            ret(0)
        });
        let this = e.mem.alloc(0x18);
        let old_keys = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, old_keys);
        e.mem.set_u32(this + 0x10, 3);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_data_get_sequence_data() {
    // Whether the deep copy is made, this key count, the result slot (empty, the copy, another
    // object), the copy's reference count, and the two times.
    Diff::new(entry!(
        0x00a3_ce20,
        float_data::ni_float_data_get_sequence_data(Ptr, f32, f32, Ptr)
    ))
    .fresh()
    .translation_calls_plainly(&[0x00a3_cdc0])
    .goes_by_address(&[0x00a3_cdc0])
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
        e.mem.set_u32(vtable + 4, 0x00ee_0400);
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
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        e.mem.set_u32(0x011f_3930 + 12, 0x00ee_0200);
        e.mem.set_u32(0x011f_39c0 + 12, 0x00ee_0300);
        e.mem.set_u32(0x011f_38a0 + 12, 0x00ee_0500);
        e.register_double(0x00ee_0200, move |_, _| ret(new_array));
        e.register_double(0x00ee_0300, |e, a| {
            for i in 0..3u32 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            ret(0)
        });
        e.register_double(0x00ee_0500, |e, a| {
            e.mem.set_u32(a[0], 0xdead);
            ret(0)
        });
        e.register_double(0x00a5_d510, move |e, a| {
            if make {
                e.mem.set_u32(a[1], copy);
            }
            ret(0)
        });
        e.register_double(0x00fd_f1c0, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register_double(0x00fd_f1c4, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register_double(0x00ee_0400, |_, _| ret(0));
        vec![this, case.word(4), case.word(5), result]
    })
    .run()
    .assert_same();
}

#[test]
fn float_data_load_binary() {
    // The key count and type the stream reads, and whether the data already has keys.
    Diff::new(entry!(
        0x00a3_cf10,
        float_data::ni_float_data_load_binary(Ptr, Ptr)
    ))
    .fresh()
    .translation_calls_plainly(&[0x00a3_cdc0])
    .goes_by_address(&[0x00a3_cdc0])
    .inputs(&[Input::Of(&[0, 5]), Input::Of(&[0, 1]), Input::Of(&[3, 4])])
    .setup(|e, case| {
        world(e);
        let count = case.word(0);
        let key_type = case.word(2);
        for key_type in 0..6u32 {
            e.mem.set_u8(0x011f_3758 + key_type, 0x0c);
            e.mem.set_u32(0x011f_3db0 + 4 * key_type, 0x00ee_0200);
            e.mem.set_u32(0x011f_3780 + 4 * key_type, 0x00ee_0300);
            e.mem.set_u32(0x011f_38a0 + 4 * key_type, 0x00ee_0500);
        }
        let this = e.mem.alloc(0x18);
        let old_keys = e.mem.alloc(0x10);
        if case.word(1) == 1 {
            e.mem.set_u32(this + 0xc, old_keys);
            e.mem.set_u32(this + 0x10, 3);
        }
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(input + 8, 0x00ee_0400);
        let read = vec![count, key_type];
        let mut next = read.into_iter();
        e.register_double(0x00ee_0400, move |e, a| {
            e.mem.set_u32(a[1], next.next().unwrap_or(0));
            ret(4)
        });
        e.register_double(0x00a5_d610, |_, _| ret(0));
        e.register_double(0x00ee_0200, |_, _| ret(0x7400));
        e.register_double(0x00ee_0300, |_, _| ret(0));
        e.register_double(0x00ee_0500, |e, a| {
            e.mem.set_u32(a[0], 0xdead);
            ret(0)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn float_data_save_binary() {
    // The key count: keys saved through the type's function, or none.
    Diff::new(entry!(
        0x00a3_cfd0,
        float_data::ni_float_data_save_binary(Ptr, Ptr)
    ))
    .fresh()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(0x011f_3758 + 3, 0x0c);
        e.mem.set_u32(0x011f_3a50 + 12, 0x00ee_0200);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, case.word(0));
        e.mem.set_u32(this + 0xc, 0x7000);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u8(this + 0x14, 0x0c);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, 0x00ee_0400);
        e.register_double(0x00ee_0400, |_, _| ret(4));
        e.register_double(0x00a8_9af0, |_, _| ret(0));
        e.register_double(0x00ee_0200, |_, _| ret(0));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn float_data_get_viewer_strings() {
    // The viewer-string array's size and capacity (grown when full), and the key count.
    Diff::new(entry!(
        0x00a3_d050,
        float_data::ni_float_data_get_viewer_strings(Ptr, Ptr)
    ))
    .fresh()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
        Input::Of(&[0, 6]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(0x011f_3748, 0x5151);
        e.register_double(0x00a5_d6e0, |_, _| ret(0));
        e.register_double(0x00a7_d330, |_, _| ret(0x7100));
        e.register_double(0x00a7_d510, |_, _| ret(0x7200));
        e.register_double(0x0096_ad30, |_, _| ret(0));
        e.register_double(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa) + 1;
            e.mem.set_u16(a[0] + 0xa, size);
            ret(0)
        });
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, case.word(2));
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(1) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, 3);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
