//! Differential tests for `NiColorExtraDataController`'s typed functions
//! (`engine_typed::animation::color_extra_controller`) against their translations in
//! `engine_gamebryo`'s `nicolorextradatacontroller.rs`: the blend and pose interpolators it
//! makes, its factory, clone and destructor, the link that wraps an old file's colour data, the
//! pose synchronization, the per-frame update and the viewer strings.
//!
//! The world: controllers with their flags, times, targets, interpolators and extra data; the
//! exe's constants (the scaled-time reset, the empty fixed string, the invalid colour, the RTTI
//! records); interpolators and objects whose vtable slots are stand-ins; the interlocked counts.
//! Each typed callee goes by address first (the translation) and then direct (the typed version),
//! so a family-wide cascade stays out of these comparisons. Every comparison runs under both x87
//! control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::color_extra_controller;

// The controller's fields, as the translation reads them.
const FLAGS: u32 = 0x08;
const LAST_TIME: u32 = 0x20;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA_NAME: u32 = 0x38;
const EXTRA_DATA: u32 = 0x3c;
const EXTRA_DATA_COLOR: u32 = 0x0c;
const SIZE: u32 = 0x40;

// The exe's data.
const INVALID_COLOR: u32 = 0x011a_9430;
const RTTI: u32 = 0x011f_3fdc;
const EXTRA_DATA_CONTROLLER_RTTI: u32 = 0x011f_4218;
const NI_COLOR_INTERPOLATOR_RTTI: u32 = 0x011f_3730;
const SCALED_TIME_RESET: u32 = 0x0109_6324;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_10_1_0_104: u32 = 0x0a01_0068;

// The callees.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const BASE_CONSTRUCTOR: u32 = 0x00a3_8e00;
const BASE_DESTRUCTOR: u32 = 0x00a6_d290;
const BASE_COPY_MEMBERS: u32 = 0x00a3_8ef0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const BLEND_BASE_CONSTRUCT: u32 = 0x00a3_70b0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FIXED: u32 = 0x00a7_d5e0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const OBJECT_CAST: u32 = 0x0065_3290;
const COLOR_EXTRA_DATA_SET_VALUE: u32 = 0x00a8_93b0;

// The vtable slots the code calls.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_IS_COLOR_VALUE_SUPPORTED: u32 = 0xb4;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_COLOR: u32 = 0x90;
const SLOT_COMPUTE_SCALED_TIME: u32 = 0xa4;

/// `-FLT_MAX` (the invalid marker), a quiet NaN and 1.0.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const ONE: u32 = 0x3f80_0000;
/// Four colour words: a zero, an ordinary float, a signalling NaN and all ones.
const COLOR_WORDS: [u32; 4] = [0, ONE, 0x7f80_0001, 0xffff_ffff];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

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
        ret(count)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
}

/// The exe's data pages and the constants the code reads.
fn world(e: &mut Engine) {
    for page in [
        0x0109_6000,
        0x0109_b000,
        0x011a_9000,
        0x011f_3000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(SCALED_TIME_RESET, 0x4040_0000);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0x0500_0008);
    words(
        e,
        INVALID_COLOR,
        &[0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444],
    );
    e.mem.set_u32(RTTI, 0x5151_0001);
    e.mem.set_u32(EXTRA_DATA_CONTROLLER_RTTI, 0x5151_0002);
}

#[test]
fn create_blend_interpolator_builds_a_colour_blend() {
    // The allocation succeeds or not; the manager flag; the threshold; the array size.
    Diff::new(entry!(
        0x00a4_fa70,
        color_extra_controller::create_blend_interpolator(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_5f80])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::F32,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let ok = case.word(0) != 0;
        let block = e.mem.alloc(0x44);
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], 0x44);
            if ok {
                ret(block)
            } else {
                ret(0)
            }
        });
        e.register(BLEND_BASE_CONSTRUCT, |_, _| Ret::default());
        vec![
            0x5000,
            0x6000,
            case.word(1),
            0x7000,
            case.f32(2).to_bits(),
            case.word(3),
        ]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn interpolator_is_correct_type_asks_the_interpolator() {
    // An interpolator or null; the slot's answer; the index word (not read).
    Diff::new(entry!(
        0x00a4_faa0,
        color_extra_controller::interpolator_is_correct_type(Ptr, Ptr, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, case| {
        let answer = case.word(1) != 0;
        let slot = 0x0300_0100;
        e.register_double(slot, move |_, _| ret(u32::from(answer)));
        let table = vtable(e, SLOT_IS_COLOR_VALUE_SUPPORTED, slot);
        let interpolator = if case.word(0) != 0 {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, table);
            object
        } else {
            // A null interpolator still reads its vtable at address 0.
            e.map(0, 0x100);
            e.mem.set_u32(0, table);
            0
        };
        vec![0x1234, interpolator, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_a_controller_or_answers_null() {
    // The allocation succeeds or not.
    Diff::new(entry!(
        0x00a4_fac0,
        color_extra_controller::create_object() -> Ptr
    ))
    .goes_by_address(&[0x00a5_72a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let ok = case.word(0) != 0;
        let block = e.mem.alloc(SIZE);
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], SIZE);
            if ok {
                ret(block)
            } else {
                ret(0)
            }
        });
        e.register(BASE_CONSTRUCTOR, |_, _| Ret::default());
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_and_deletes_on_bit_0() {
    // The flags word; which members are set (extra data, name, interpolator) and their counts.
    Diff::new(entry!(
        0x00a4_fb10,
        color_extra_controller::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_72d0])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        world(e);
        interlocked(e);
        let delete = 0x0300_0200;
        e.register(delete, |_, _| Ret::default());
        let table = vtable(e, SLOT_DELETE_THIS, delete);
        e.register(BASE_DESTRUCTOR, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(SIZE);
        let config = case.word(1);
        if config & 1 != 0 {
            let extra = e.mem.alloc(8);
            e.mem.set_u32(extra, table);
            e.mem
                .set_u32(extra.wrapping_add(4), if config & 4 != 0 { 0 } else { 2 });
            e.mem.set_u32(this.wrapping_add(EXTRA_DATA), extra);
        }
        let name = if config & 2 != 0 {
            let handle = e.mem.alloc(0x10).wrapping_add(8);
            handle
        } else {
            e.mem.u32(EMPTY_FIXED_STRING)
        };
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA_NAME), name);
        if config & 8 != 0 {
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(
                interpolator.wrapping_add(4),
                if config & 4 != 0 { 0 } else { 1 },
            );
            e.mem.set_u32(this.wrapping_add(INTERPOLATOR), interpolator);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_holds_the_extra_data_colour() {
    // The allocation succeeds or not; the four colour words.
    Diff::new(entry!(
        0x00a4_fb30,
        color_extra_controller::create_pose_interpolator(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a3_bd80])
    .inputs(&[
        Input::Flag,
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
    ])
    .max_cases(1024)
    .setup(|e, case| {
        world(e);
        let ok = case.word(0) != 0;
        let block = e.mem.alloc(0x24);
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], 0x24);
            if ok {
                ret(block)
            } else {
                ret(0)
            }
        });
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        let extra = e.mem.alloc(0x20);
        words(
            e,
            extra.wrapping_add(EXTRA_DATA_COLOR),
            &[case.word(1), case.word(2), case.word(3), case.word(4)],
        );
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), extra);
        vec![this, 7]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_and_copies() {
    // The allocation succeeds or not; the cloning word; the source name empty or a counted
    // handle.
    Diff::new(entry!(
        0x00a4_fb80,
        color_extra_controller::create_clone(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a5_72a0, 0x00c3_12f0])
    .inputs(&[Input::Flag, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        interlocked(e);
        // The member copy reads the destination's name even when the clone is null (+0x38).
        e.map(0, 0x1000);
        e.mem.set_u32(0x38, e.mem.u32(EMPTY_FIXED_STRING));
        e.register(BASE_CONSTRUCTOR, |_, _| Ret::default());
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        let ok = case.word(0) != 0;
        let block = e.mem.alloc(SIZE);
        e.mem.set_u32(
            block.wrapping_add(EXTRA_DATA_NAME),
            e.mem.u32(EMPTY_FIXED_STRING),
        );
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], SIZE);
            if ok {
                ret(block)
            } else {
                ret(0)
            }
        });
        let name = if case.word(2) == 0 {
            e.mem.u32(EMPTY_FIXED_STRING)
        } else {
            e.mem.alloc(0x10).wrapping_add(8)
        };
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA_NAME), name);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn link_object_of_an_old_file_wraps_the_colour_data() {
    // The stream version old or current; the allocation succeeds or not; the data present; the
    // old interpolator none, the new one, or another counted twice or once.
    Diff::new(entry!(
        0x00a4_fc00,
        color_extra_controller::link_object(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a3_bd10])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        world(e);
        interlocked(e);
        e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
        let collapse = 0x0300_0300;
        let delete = 0x0300_0310;
        e.register(collapse, |_, _| Ret::default());
        e.register(delete, |_, _| Ret::default());
        // The constructed NiColorInterpolator's vtable stores these slots.
        e.mem.set_u32(0x0109_6e14u32.wrapping_add(4), delete);
        e.mem
            .set_u32(0x0109_6e14u32.wrapping_add(SLOT_COLLAPSE), collapse);
        // Address 0 gets a vtable too: a failed allocation with no old interpolator still calls
        // slot 0xbc.
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(table.wrapping_add(4), delete);
        e.mem.set_u32(table.wrapping_add(SLOT_COLLAPSE), collapse);
        e.map(0, 0x1000);
        e.mem.set_u32(0, table);
        let data = if case.word(2) != 0 {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, table);
            e.mem.set_u32(data.wrapping_add(4), 1);
            data
        } else {
            0
        };
        e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| ret(data));
        let ok = case.word(1) != 0;
        let block = e.mem.alloc(0x24);
        e.register_double(NI_ALLOCATE, move |_, a| {
            assert_eq!(a[0], 0x24);
            if ok {
                ret(block)
            } else {
                ret(0)
            }
        });
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(SIZE);
        match case.word(3) {
            0 => {}
            1 => e.mem.set_u32(this.wrapping_add(INTERPOLATOR), block),
            2 | 3 => {
                let old = e.mem.alloc(8);
                e.mem.set_u32(old, table);
                e.mem
                    .set_u32(old.wrapping_add(4), if case.word(3) == 3 { 1 } else { 2 });
                e.mem.set_u32(this.wrapping_add(INTERPOLATOR), old);
            }
            _ => {}
        }
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(
            stream.wrapping_add(STREAM_FILE_VERSION),
            if case.word(0) != 0 {
                VERSION_10_1_0_104
            } else {
                VERSION_10_1_0_104 - 1
            },
        );
        vec![this, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_passes_the_colour() {
    // The interpolator present or not; the cast finds a color interpolator or not; the cast
    // result has colour data (released); the four colour words.
    Diff::new(entry!(
        0x00a4_fc90,
        color_extra_controller::synchronize_pose_interpolator(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00a3_bc60])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
    ])
    .max_cases(1024)
    .setup(|e, case| {
        world(e);
        interlocked(e);
        // A failed cast calls the pose setter at address 0: its data word must be readable.
        e.map(0, 0x1000);
        let delete = 0x0300_0400;
        e.register(delete, |_, _| Ret::default());
        let table = vtable(e, SLOT_DELETE_THIS, delete);
        let cast = e.mem.alloc(0x24);
        e.mem.set_u32(cast, table);
        if case.word(2) != 0 {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, table);
            e.mem.set_u32(data.wrapping_add(4), 1);
            e.mem.set_u32(cast.wrapping_add(0x1c), data);
        }
        let found = case.word(1) != 0;
        e.register_double(OBJECT_CAST, move |_, a| {
            assert_eq!(a[1], NI_COLOR_INTERPOLATOR_RTTI);
            if found {
                ret(cast)
            } else {
                ret(0)
            }
        });
        let extra = e.mem.alloc(0x20);
        words(
            e,
            extra.wrapping_add(EXTRA_DATA_COLOR),
            &[case.word(3), case.word(4), case.word(5), case.word(6)],
        );
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), extra);
        let interpolator = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        vec![this, interpolator, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn update_hands_the_colour_to_the_extra_data() {
    // The flags byte; the time; whether the last time equals it; the interpolator (none, its
    // update succeeding or failing); its always-update answer; the colour it writes; whether
    // there is extra data.
    Diff::new(entry!(
        0x00a4_fce0,
        color_extra_controller::update(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a3_6250])
    .inputs(&[
        Input::Of(&[0x00, 0x08, 0x20, 0x28, 0x48, 0x88, 0xc8]),
        Input::Of(&[ONE, NAN, LOWEST]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[ONE, NAN]),
        Input::Flag,
    ])
    .max_cases(1024)
    .local_at(0x0300_0510, 3, 16)
    .setup(|e, case| {
        world(e);
        let always_slot = 0x0300_0500;
        let update_slot = 0x0300_0510;
        let scaled_slot = 0x0300_0520;
        let object = e.mem.alloc(SIZE);
        let table = e.mem.alloc(0xb0);
        e.mem
            .set_u32(table.wrapping_add(SLOT_COMPUTE_SCALED_TIME), scaled_slot);
        e.mem.set_u32(object, table);
        e.mem.set_u8(object.wrapping_add(FLAGS), case.word(0) as u8);
        e.mem.set_u32(object.wrapping_add(SCALED_TIME), 0x4020_0000);
        e.mem.set_u32(object.wrapping_add(TARGET), 0x6000);
        let time = case.word(1);
        e.mem.set_u32(
            object.wrapping_add(LAST_TIME),
            if case.word(2) != 0 {
                time
            } else {
                time ^ 0x0000_1000
            },
        );
        let update = e.mem.alloc(8);
        e.mem.set_u32(update, time);
        let kind = case.word(3);
        if kind != 0 {
            let interpolator_table = e.mem.alloc(0x100);
            e.mem.set_u32(
                interpolator_table.wrapping_add(SLOT_ALWAYS_UPDATE),
                always_slot,
            );
            e.mem.set_u32(
                interpolator_table.wrapping_add(SLOT_UPDATE_COLOR),
                update_slot,
            );
            let interpolator = e.mem.alloc(8);
            e.mem.set_u32(interpolator, interpolator_table);
            e.mem
                .set_u32(object.wrapping_add(INTERPOLATOR), interpolator);
        }
        let always = case.word(4) != 0;
        e.register_double(always_slot, move |_, _| ret(u32::from(always)));
        let colour = case.word(5);
        let succeeds = kind == 1;
        e.register_double(update_slot, move |e, a| {
            for k in 0..4u32 {
                assert_eq!(e.mem.u32(a[3].wrapping_add(4 * k)), 0);
                e.mem.set_u32(a[3].wrapping_add(4 * k), colour);
            }
            ret(u32::from(succeeds))
        });
        e.register(scaled_slot, |_, a| {
            ret_f(f64::from(f32::from_bits(a[1])) + 1.5)
        });
        e.register(COLOR_EXTRA_DATA_SET_VALUE, |_, _| Ret::default());
        if case.word(6) != 0 {
            let extra = e.mem.alloc(0x20);
            e.mem.set_u32(object.wrapping_add(EXTRA_DATA), extra);
        }
        vec![object, update]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name() {
    // The array's capacity and size (a word each in the first input); the class name's word; the
    // grow step.
    Diff::new(entry!(
        0x00a4_fd90,
        color_extra_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_7420])
    .local_at(STRINGS_SET_AT, 2, 4)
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
    ])
    .setup(|e, case| {
        world(e);
        e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| ret(a[0].wrapping_add(1)));
        e.register(NI_GET_VIEWER_STRING_FIXED, |_, a| ret(a[1].wrapping_add(2)));
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x18), a[1]);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), e.mem.u32(a[2]));
            e.mem.set_u32(a[0].wrapping_add(0x14), a[1]);
            let size = e.mem.u16(a[0].wrapping_add(0xa)).wrapping_add(1);
            e.mem.set_u16(a[0].wrapping_add(0xa), size);
            Ret::default()
        });
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(
            this.wrapping_add(EXTRA_DATA_NAME),
            e.mem.u32(EMPTY_FIXED_STRING),
        );
        let strings = e.mem.alloc(0x20);
        e.mem
            .set_u16(strings.wrapping_add(8), (case.word(0) >> 16) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(0) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xe), case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
