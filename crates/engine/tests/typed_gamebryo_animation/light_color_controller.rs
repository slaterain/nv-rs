//! The differential tests of `engine_typed::animation::light_color_controller` against the
//! translations in `engine_gamebryo`'s `nilightcolorcontroller.rs`: each native function runs on
//! the same memory and inputs as its translation, under both x87 control words, and the results,
//! the memory written and the calls made are compared.
//!
//! The world: controller objects with their flags, scaled time, target and interpolator;
//! interpolators whose vtable slots are stand-ins for the virtual calls; lights, streams (with
//! their binary input/output streams) and the exe's constants.
//!
//! Functions of this batch that are called by address while the batch is not yet in
//! `animation/mod.rs` (`fn_00a57c80`): `translation_calls_plainly` compares their words (the
//! translation reaches them with a plain Rust call), `goes_by_address` lets the direct run go by
//! address, and the family is named so the typed version is what the address runs.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{light_color_controller, ANIMATION};

/// The exe's constants the code reads.
const FORCED_TIME: u32 = 0x0109_6324;
const OTHER_COLOR: u32 = 0x011f_4998;
const CLASS_NAME_POINTER: u32 = 0x011f_3fa8;
const NO_POINT: u32 = 0x011a_9424;

/// The callees the setup doubles (or that the family runs).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a3_8e00;
const COPY_MEMBERS: u32 = 0x00a5_7620;
const SINGLE_SAVE_BINARY: u32 = 0x00a3_9010;
const SINGLE_LOAD_BINARY: u32 = 0x00a3_8f80;
const SINGLE_IS_EQUAL: u32 = 0x00a3_9030;
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const DYNAMIC_CAST: u32 = 0x0065_3290;
const LIGHT_SET_AMBIENT: u32 = 0x004b_c280;
const LIGHT_SET_DIFFUSE: u32 = 0x004b_c2e0;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7d10;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The stream's version word and the binary stream's position.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;

/// The vtable stand-ins of this class's virtual calls, and the slots they sit in.
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_POINT3: u32 = 0x94;
const GET_RTTI: u32 = 0x0270_0008;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at.wrapping_add(4 * i), *v);
    }
}

/// A vtable whose slot `slot` holds `target`.
fn vtable(e: &mut Engine, slot: u32, target: u32) -> u32 {
    let table = e.mem.alloc(slot + 8);
    e.mem.set_u32(table.wrapping_add(slot), target);
    table
}

/// The interlocked operations, counting in memory.
fn interlocked(e: &mut Engine) {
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

#[test]
fn register_streamables_answers_the_parent() {
    Diff::new(entry!(
        0x00a4_61c0,
        light_color_controller::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x00a5_7780, |_, a| (a[0] ^ a[1]).into_ret());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_flags() {
    // The flags word, the bytes the transfer moves.
    Diff::new(entry!(
        0x00a4_b840,
        light_color_controller::save_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0x10])])
    .goes_by_address(&[0x00a5_7c00, 0x00a5_7c70, 0x00a5_7c10])
    .setup(|e, case| {
        e.register(SINGLE_SAVE_BINARY, |_, _| Ret::default());
        let moved = case.word(1);
        let binary = e.mem.alloc(0x10);
        e.mem.set_u32(binary.wrapping_add(0xc), 0x00ee_0000);
        e.register_double(0x00ee_0000, move |_, a| {
            assert_eq!(a[2], 2);
            moved.into_ret()
        });
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(stream.wrapping_add(STREAM_OUTPUT), binary);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this.wrapping_add(0x38), case.word(0));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_target_point3_value_reads_ambient_or_diffuse() {
    // A target or not; the color flag; the three lanes (the diffuse's are the same, sign
    // flipped, so a wrong channel shows).
    Diff::new(entry!(
        0x00a4_d150,
        light_color_controller::get_target_point3_value(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 0x100]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        let value = e.mem.alloc(0xc);
        words(e, value, &[0x1111_1111, 0x2222_2222, 0x3333_3333]);
        e.mem.set_u32(this.wrapping_add(0x38), case.word(1));
        if case.word(0) != 0 {
            let light = e.mem.alloc(0xe0);
            for k in 0..3u32 {
                let bits = case.f32(2 + k as usize).to_bits();
                e.mem.set_u32(light.wrapping_add(0xc8 + 4 * k), bits);
                e.mem
                    .set_u32(light.wrapping_add(0xd4 + 4 * k), bits ^ 0x8000_0000);
            }
            e.mem.set_u32(this.wrapping_add(0x2c), light);
        }
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn get_ctlr_id_names_the_driven_color() {
    Diff::new(entry!(
        0x00a4_d1b0,
        light_color_controller::get_ctlr_id(Ptr<_>) -> u32
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this.wrapping_add(0x38), case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_flag_bit_0() {
    // The base's answer and the two flag words.
    Diff::new(entry!(
        0x00a4_d1d0,
        light_color_controller::is_equal(Ptr<_>, Ptr<_>) -> u8
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Word, Input::Word])
    .goes_by_address(&[0x00a5_7c00, 0x00a5_7c70, 0x00a5_7c10])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(SINGLE_IS_EQUAL, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        e.mem.set_u32(this.wrapping_add(0x38), case.word(1));
        e.mem.set_u32(other.wrapping_add(0x38), case.word(2));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn interp_target_is_correct_type_walks_the_rtti_chain() {
    // The chain's shape: null target; the class itself; one base down; a chain that misses; no
    // record.
    Diff::new(entry!(
        0x00a4_d210,
        light_color_controller::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let kind = case.word(0);
        if kind == 0 {
            return vec![0x1234, 0];
        }
        let record = e.mem.alloc(8);
        let rtti = match kind {
            1 => 0x011f_4a28,
            2 => {
                let base = e.mem.alloc(8);
                e.mem.set_u32(base.wrapping_add(4), 0x011f_4a28);
                e.mem.set_u32(record.wrapping_add(4), base);
                record
            }
            3 => {
                let other = e.mem.alloc(8);
                e.mem.set_u32(other.wrapping_add(4), 0);
                e.mem.set_u32(record.wrapping_add(4), other);
                record
            }
            _ => 0,
        };
        let table = vtable(e, 8, GET_RTTI);
        let target = e.mem.alloc(8);
        e.mem.set_u32(target, table);
        e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
        vec![0x1234, target]
    })
    .run()
    .assert_same();
}

#[test]
fn update_clamps_the_color_into_the_light() {
    // Forced; the update time equal to the last time (DontDoUpdate skips); the interpolator's
    // always-update answer; whether its point update gives a color; the color's three lanes;
    // a target; the ambient flag; an interpolator.
    Diff::new(entry!(
        0x00a4_d240,
        light_color_controller::update(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .setup(|e, case| {
        e.map(FORCED_TIME, 4);
        e.mem.set_u32(FORCED_TIME, 0x4040_0000);
        e.map(OTHER_COLOR, 0xc);
        words(e, OTHER_COLOR, &[0x1111_1111, 0x2222_2222, 0x3333_3333]);
        let this = e.mem.alloc(0x40);
        let update = e.mem.alloc(8);
        e.mem.set_u32(update, 0x4020_0000);
        let forced = case.word(0) != 0;
        e.mem
            .set_u16(this.wrapping_add(8), if forced { 0x20 } else { 0x08 });
        e.mem.set_u32(this.wrapping_add(0x28), 0x4010_0000);
        e.mem.set_u32(
            this.wrapping_add(0x20),
            if case.word(1) != 0 {
                0x4020_0000
            } else {
                0x4100_0000
            },
        );
        let always = case.word(2) != 0;
        let gives = case.word(3) != 0;
        let color = [0u32, 1, 2].map(|i| case.f32(4 + i as usize).to_bits());
        let table = e.mem.alloc(0x100);
        e.mem
            .set_u32(table.wrapping_add(SLOT_ALWAYS_UPDATE), 0x00ee_1000);
        e.mem
            .set_u32(table.wrapping_add(SLOT_UPDATE_POINT3), 0x00ee_1010);
        e.register_double(0x00ee_1000, move |_, _| always.into_ret());
        e.register_double(0x00ee_1010, move |e, a| {
            let out = a[3];
            for (k, bits) in color.iter().enumerate() {
                e.mem.set_u32(out.wrapping_add(4 * k as u32), *bits);
            }
            gives.into_ret()
        });
        let interpolator = if case.word(9) != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, table);
            object
        } else {
            0
        };
        e.mem.set_u32(this.wrapping_add(0x34), interpolator);
        if case.word(7) != 0 {
            e.mem.set_u32(this.wrapping_add(0x2c), 0x9000);
        }
        e.mem.set_u32(this.wrapping_add(0x38), case.word(8));
        let light = e.mem.alloc(8);
        e.register_double(DYNAMIC_CAST, move |_, a| {
            assert_eq!(a[1], 0x011f_4a28);
            light.into_ret()
        });
        let seen = e.mem.alloc(0x20);
        e.register_double(LIGHT_SET_AMBIENT, move |e, a| {
            e.mem.set_u32(seen, a[1]);
            e.mem.set_u32(seen.wrapping_add(4), e.mem.u32(a[1]));
            Ret::default()
        });
        e.register_double(LIGHT_SET_DIFFUSE, move |e, a| {
            e.mem.set_u32(seen.wrapping_add(0x10), a[1]);
            e.mem.set_u32(seen.wrapping_add(0x14), e.mem.u32(a[1]));
            Ret::default()
        });
        vec![this, update]
    })
    .run()
    .assert_same();
}

#[test]
fn link_object_makes_the_interpolator_of_old_files() {
    // The version old or current; the allocation succeeds or fails; the data present or not;
    // the old interpolator none, the new one, or another counted twice or once.
    Diff::new(entry!(
        0x00a4_d3a0,
        light_color_controller::link_object(Ptr<_>, Ptr<_>)
    ))
    .goes_by_address(&[0x00a4_95f0])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.map(0, 0x1000);
        e.map(NO_POINT, 0xc);
        words(e, NO_POINT, &[0xff7f_ffff, 0xff7f_ffff, 0xff7f_ffff]);
        interlocked(e);
        e.register(KEY_BASED_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        let collapse = 0x00ee_2000;
        let delete_this = 0x00ee_2100;
        e.register(collapse, |_, _| Ret::default());
        e.register(delete_this, |_, _| Ret::default());
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(table.wrapping_add(4), delete_this);
        e.mem.set_u32(table.wrapping_add(0xbc), collapse);
        let delete_table = vtable(e, 4, delete_this);
        // The NiPoint3Interpolator constructor stores the exe's vtable: its collapse slot is a
        // stand-in too.
        e.map(0x0109_8000, 0x1000);
        e.mem.set_u32(0x0109_88d8, collapse);
        e.mem.set_u32(0x0109_8820, delete_this);
        // Address 0 gets a vtable so a failed allocation with no old interpolator still calls
        // slot 0xbc somewhere.
        e.mem.set_u32(0, table);
        let data = if case.word(2) != 0 {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, delete_table);
            e.mem.set_u32(data.wrapping_add(4), 1);
            data
        } else {
            0
        };
        e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| data.into_ret());
        let made = e.mem.alloc(0x20);
        e.mem.set_u32(made, table);
        e.mem.set_u32(made.wrapping_add(4), 1);
        let success = case.word(1) != 0;
        e.register_double(OPERATOR_NEW, move |_, a| {
            assert_eq!(a[0], 0x20);
            if success {
                made.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = e.mem.alloc(0x40);
        match case.word(3) {
            0 => {}
            1 => e.mem.set_u32(this.wrapping_add(0x34), made),
            2 | 3 => {
                let old_table = e.mem.alloc(0xc0);
                e.mem.set_u32(old_table.wrapping_add(4), delete_this);
                e.mem.set_u32(old_table.wrapping_add(0xbc), collapse);
                let old = e.mem.alloc(8);
                e.mem.set_u32(old, old_table);
                e.mem
                    .set_u32(old.wrapping_add(4), if case.word(3) == 3 { 1 } else { 2 });
                e.mem.set_u32(this.wrapping_add(0x34), old);
            }
            _ => {}
        }
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(
            stream.wrapping_add(STREAM_VERSION),
            if case.word(0) != 0 {
                0x0a01_0067
            } else {
                0x0a01_0068
            },
        );
        vec![this, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_deletes_on_bit_0() {
    // The flags; the interpolator none, counted twice, or counted once.
    Diff::new(entry!(
        0x00a4_d460,
        light_color_controller::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        interlocked(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        if case.word(1) != 0 {
            let delete_this = 0x00ee_3000;
            e.register(delete_this, |_, _| Ret::default());
            let table = vtable(e, 4, delete_this);
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(
                interpolator.wrapping_add(4),
                if case.word(1) == 2 { 2 } else { 1 },
            );
            e.mem.set_u32(this.wrapping_add(0x34), interpolator);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_flags() {
    // The allocation succeeds or fails; the flags; the cloning process word.
    Diff::new(entry!(
        0x00a4_d4b0,
        light_color_controller::create_clone(Ptr<_>, Ptr<_>) -> u32
    ))
    .translation_calls_plainly(&[0x00a5_7c80])
    .goes_by_address(&[0x00a5_7c80])
    .inputs(&[Input::Flag, Input::Word, Input::Word])
    .setup(|e, case| {
        // A failed allocation is a null object the flags are written through.
        e.map(0, 0x1000);
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            assert_eq!(a[0], 0x3c);
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(INTERP_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        e.register(COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this.wrapping_add(0x38), case.word(1));
        vec![this, case.word(2)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_the_controller() {
    // The allocation succeeds or fails.
    Diff::new(entry!(
        0x00a4_d500,
        light_color_controller::create_object() -> u32
    ))
    .translation_calls_plainly(&[0x00a5_7c80])
    .goes_by_address(&[0x00a5_7c80])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let success = case.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            assert_eq!(a[0], 0x3c);
            if success {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(INTERP_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_takes_old_flags_or_reads_them() {
    // The stream version; the old flags word; the bytes the transfer moves.
    Diff::new(entry!(
        0x00a4_d530,
        light_color_controller::load_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 0x0a00_0101, 0x0a00_0102, 0x0a01_0067, 0x0a01_0068]),
        Input::Word,
        Input::Of(&[0, 1, 2, 0x10]),
    ])
    .goes_by_address(&[0x00a5_7c00, 0x00a5_7c70, 0x00a5_7c10])
    .setup(|e, case| {
        e.register(SINGLE_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
        let moved = case.word(2);
        let binary = e.mem.alloc(0x10);
        e.mem.set_u32(binary.wrapping_add(0x8), 0x00ee_4000);
        e.register_double(0x00ee_4000, move |e, a| {
            assert_eq!(a[2], 2);
            e.mem.set_u16(a[1], 0x1234);
            moved.into_ret()
        });
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(stream.wrapping_add(STREAM_INPUT), binary);
        e.mem
            .set_u32(stream.wrapping_add(STREAM_VERSION), case.word(0));
        e.mem
            .set_u16(stream.wrapping_add(0x286), case.word(1) as u16);
        let this = e.mem.alloc(0x40);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The capacity (high 16 bits) and size (low 16 bits) of the array; the class name's word;
    // the grow step; the string the name gives.
    Diff::new(entry!(
        0x00a4_d5a0,
        light_color_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[
            0x0002_0004,
            0x0003_0003,
            0x0004_0000,
            0x0000_0005,
            0xffff_0000,
            0x0001_ffff,
        ]),
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
        Input::Of(&[0x7777_0001, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        e.map(CLASS_NAME_POINTER, 4);
        e.mem.set_u32(CLASS_NAME_POINTER, case.word(1));
        let this = e.mem.alloc(0x40);
        let strings = e.mem.alloc(0x20);
        e.mem
            .set_u16(strings.wrapping_add(8), (case.word(0) >> 16) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(0) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xe), case.word(2) as u16);
        e.register(PARENT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let text = case.word(3);
        e.register_double(NI_GET_VIEWER_STRING, move |_, _| text.into_ret());
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x18), a[1]);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), e.mem.u32(a[2]));
            e.mem.set_u32(a[0].wrapping_add(0x14), a[1]);
            Ret::default()
        });
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00a57c80_runs_the_base_then_stores_the_vtable() {
    Diff::new(entry!(
        0x00a5_7c80,
        light_color_controller::fn_00a57c80(Ptr<_>) -> Ptr<_>
    ))
    .setup(|e, _| {
        e.register(INTERP_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this, 0x1111_1111);
        vec![this]
    })
    .run()
    .assert_same();
}
