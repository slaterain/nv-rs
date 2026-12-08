//! Differential tests for `NiFloatsExtraDataController`'s typed functions
//! (`engine_typed::animation::floats_extra_controller`) against their translations in
//! `engine_gamebryo`'s `nifloatsextradatacontroller.rs`: the member copy and equality, the pose
//! interpolator's creation and synchronization, the clone and object factories, the deleting
//! destructor, the update, the binary load and save, and the viewer strings.
//!
//! The world: controllers with their flags, times, interpolators, extra data and floats indexes;
//! interpolators and objects whose vtable slots are stand-ins; streams whose binary transfers are
//! stand-ins; the exe's constants. Everything else runs as translated, in both engines, under both
//! x87 control words (the family runs on main and on the AI threads).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{floats_extra_controller, ANIMATION};

// The controller's fields, as the translation reads them.
const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA_NAME: u32 = 0x38;
const EXTRA_DATA: u32 = 0x3c;
const FLOATS_INDEX: u32 = 0x40;
const CONTROLLER_ID: u32 = 0x44;
const SIZE: u32 = 0x48;

// The exe's data.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const SCALED_TIME_RESET: u32 = 0x0109_6324;
const FLOATS_RTTI: u32 = 0x011f_3fcc;
/// The class name the `NiRTTI` record points at.
const FLOATS_RTTI_NAME: u32 = 0x011f_3008;

/// The empty `NiFixedString` handle the global holds.
const EMPTY: u32 = 0x0500_0008;
/// `-FLT_MAX`, the invalid marker; a quiet NaN; 1.0.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const ONE: u32 = 0x3f80_0000;

// The callees.
const BASE_COPY_MEMBERS: u32 = 0x00a3_8ef0;
const EXTRA_DATA_CONTROLLER_CONSTRUCT: u32 = 0x00a5_72a0;
const EXTRA_DATA_CONTROLLER_DESTRUCT: u32 = 0x00a5_72d0;
const EXTRA_DATA_CONTROLLER_IS_EQUAL: u32 = 0x00a5_71e0;
const EXTRA_DATA_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a5_7420;
const BASE_LOAD_BINARY: u32 = 0x00a5_71a0;
const BASE_SAVE_BINARY: u32 = 0x00a5_7130;
const FLOATS_EXTRA_DATA_GET_VALUE: u32 = 0x00a8_9020;
const FLOATS_EXTRA_DATA_SET_VALUE: u32 = 0x00a8_9000;
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const OBJECT_CAST: u32 = 0x0065_3290;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// The stream's binary input and output, and the position word the transfer advances.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x04;
const BINARY_STREAM_READ: u32 = 0x08;
const BINARY_STREAM_WRITE: u32 = 0x0c;
const STREAM_FILE_VERSION: u32 = 0xd8;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// The exe's data pages and the constants the functions read.
fn world(e: &mut Engine) {
    for page in [0x0109_6000, 0x0109_b000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(FIXED_STRING_EMPTY, EMPTY);
    e.mem.set_u32(SCALED_TIME_RESET, LOWEST);
    e.mem.set_u32(FLOATS_RTTI, FLOATS_RTTI_NAME);
    e.mem.set_u32(FLOATS_RTTI_NAME, 0x5151_0001);
}

/// Counting `Interlocked` doubles.
fn counts(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// A counted string handle (a block whose first word is the count, the handle 8 bytes in).
fn handle(e: &mut Engine, count: u32) -> u32 {
    let at = e.mem.alloc(0x10).wrapping_add(8);
    e.mem.set_u32(at.wrapping_sub(8), count);
    at
}

#[test]
fn copy_members_assigns_the_counted_name() {
    // The source's and the destination's extra-data name: the empty string, one counted handle,
    // another.
    Diff::new(entry!(
        0x00c3_12f0,
        floats_extra_controller::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.register(BASE_COPY_MEMBERS, |e, a| {
            if a[1] != 0 {
                e.mem.set_u32(a[1].wrapping_add(0x10), a[2]);
            }
            Ret::default()
        });
        let first = handle(e, 1);
        let second = handle(e, 2);
        let handles = [EMPTY, first, second];
        let this = e.mem.alloc(SIZE);
        let dest = e.mem.alloc(SIZE);
        e.mem.set_u32(
            this.wrapping_add(EXTRA_DATA_NAME),
            handles[case.word(0) as usize],
        );
        e.mem.set_u32(
            dest.wrapping_add(EXTRA_DATA_NAME),
            handles[case.word(1) as usize],
        );
        vec![this, dest, 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_needs_the_base_and_the_same_index() {
    // The base's answer; the two floats indexes.
    Diff::new(entry!(
        0x00a4_eb10,
        floats_extra_controller::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(EXTRA_DATA_CONTROLLER_IS_EQUAL, move |_, _| ret(answer));
        let this = e.mem.alloc(SIZE);
        let other = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), case.word(1));
        e.mem
            .set_u32(other.wrapping_add(FLOATS_INDEX), case.word(2));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_holds_the_indexed_value() {
    // Whether the allocation succeeds; the value `GetValue` leaves in ST0.
    Diff::new(entry!(
        0x00a4_ef70,
        floats_extra_controller::create_pose_interpolator(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        world(e);
        let block = e.mem.alloc(0x18);
        let allocated = case.word(0) != 0;
        e.register_double(
            NI_ALLOCATE,
            move |_, _| {
                if allocated {
                    ret(block)
                } else {
                    ret(0)
                }
            },
        );
        let value = f64::from(case.f32(1));
        e.register_double(FLOATS_EXTRA_DATA_GET_VALUE, move |_, _| st0(value));
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), 3);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), 0x6000);
        vec![this, 9]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_copies_and_takes_the_index() {
    // Whether the allocation succeeds; the cloning word; the source's extra-data name (empty or a
    // counted handle).
    Diff::new(entry!(
        0x00a4_efb0,
        floats_extra_controller::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .translation_calls_plainly(&[0x00c3_12f0])
    .inputs(&[Input::Flag, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.map(0, 0x100);
        e.mem.set_u32(EXTRA_DATA_NAME, EMPTY);
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        e.register(EXTRA_DATA_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(EXTRA_DATA_NAME), EMPTY);
            Ret::default()
        });
        let block = e.mem.alloc(SIZE);
        let allocated = case.word(0) != 0;
        e.register_double(
            NI_ALLOCATE,
            move |_, _| {
                if allocated {
                    ret(block)
                } else {
                    ret(0)
                }
            },
        );
        let name = if case.word(2) == 0 {
            EMPTY
        } else {
            handle(e, 1)
        };
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), 5);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA_NAME), name);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_an_empty_controller_or_answers_null() {
    // Whether the allocation succeeds.
    Diff::new(entry!(
        0x00a4_f000,
        floats_extra_controller::create_object() -> Ptr<_>
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let block = e.mem.alloc(SIZE);
        let allocated = case.word(0) != 0;
        e.register_double(
            NI_ALLOCATE,
            move |_, _| {
                if allocated {
                    ret(block)
                } else {
                    ret(0)
                }
            },
        );
        e.register(EXTRA_DATA_CONTROLLER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(CONTROLLER_ID), EMPTY);
            Ret::default()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_releases_the_id_and_deletes_on_bit_0() {
    // The flags; the controller ID (the empty string or a counted handle).
    Diff::new(entry!(
        0x00a4_f040,
        floats_extra_controller::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.register(EXTRA_DATA_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(SIZE);
        let id = if case.word(1) == 0 {
            EMPTY
        } else {
            handle(e, 1)
        };
        e.mem.set_u32(this.wrapping_add(CONTROLLER_ID), id);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_sets_the_indexed_value() {
    // The interpolator present or not; whether the cast finds a float interpolator; the value
    // `GetValue` leaves in ST0.
    Diff::new(entry!(
        0x00a4_f080,
        floats_extra_controller::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag, Input::F32])
    .setup(|e, case| {
        world(e);
        let cast = e.mem.alloc(0x18);
        let found = case.word(1) != 0;
        e.register_double(
            OBJECT_CAST,
            move |_, _| {
                if found {
                    ret(cast)
                } else {
                    ret(0)
                }
            },
        );
        let value = f64::from(case.f32(2));
        e.register_double(FLOATS_EXTRA_DATA_GET_VALUE, move |_, _| st0(value));
        // A failed cast calls `SetPoseValue` at address 0: its float data word must be readable.
        e.map(0, 0x100);
        let interpolator = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), 3);
        e.mem.set_u32(this.wrapping_add(EXTRA_DATA), 0x6000);
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn update_stores_the_interpolated_value_at_the_index() {
    // The flags (inactive, active, disabled 0x20, forced 0x80, both); the time; whether the last
    // time equals it; the interpolator (none, its update succeeding or failing); its
    // always-update answer; the float it writes; whether there is extra data.
    Diff::new(entry!(
        0x00a4_f0c0,
        floats_extra_controller::update(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x08, 0x00, 0x20, 0x28, 0x88]),
        Input::Of(&[ONE, 0, NAN, LOWEST]),
        Input::Flag,
        Input::Of(&[1, 0, 2]),
        Input::Flag,
        Input::Of(&[ONE, NAN, LOWEST]),
        Input::Flag,
    ])
    .max_cases(2048)
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(SIZE);
        e.mem.set_u8(this.wrapping_add(FLAGS), case.word(0) as u8);
        e.mem.set_u32(this.wrapping_add(SCALED_TIME), ONE);
        e.mem.set_u32(this.wrapping_add(TARGET), 0x6000);
        let time = case.word(1);
        let last = if case.word(2) != 0 {
            time
        } else {
            time ^ 0x0000_1000
        };
        e.mem.set_u32(this.wrapping_add(0x20), last);
        let update = e.mem.alloc(4);
        e.mem.set_u32(update, time);
        let kind = case.word(3);
        if kind != 0 {
            let update_slot = 0x00f0_0100;
            let always_slot = 0x00f0_0104;
            let table = e.mem.alloc(0x100);
            e.mem.set_u32(table.wrapping_add(0x9c), update_slot);
            e.mem.set_u32(table.wrapping_add(0xd4), always_slot);
            let interpolator = e.mem.alloc(0x10);
            e.mem.set_u32(interpolator, table);
            e.mem.set_u32(this.wrapping_add(INTERPOLATOR), interpolator);
            let value = case.word(5);
            let succeeds = kind == 1;
            e.register_double(update_slot, move |e, a| {
                e.mem.set_u32(a[3], value);
                ret(u32::from(succeeds))
            });
            let always = case.word(4) != 0;
            e.register_double(always_slot, move |_, _| ret(u32::from(always)));
        }
        e.mem.set_u32(
            this.wrapping_add(EXTRA_DATA),
            if case.word(6) != 0 { 0x6100 } else { 0 },
        );
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), 7);
        e.register(FLOATS_EXTRA_DATA_SET_VALUE, |_, _| Ret::default());
        vec![this, update]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_index_and_an_old_link() {
    // The file version; the bytes the transfer answers; the binary stream's position.
    Diff::new(entry!(
        0x00a4_f150,
        floats_extra_controller::load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x0a01_0068, 0x0a01_0067, 0]),
        Input::Of(&[0, 1, 4, 0xffff_ffff]),
        Input::Of(&[0, 0x100]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
        let bytes = case.word(1);
        let transfer = 0x00f0_0200;
        e.register_double(transfer, move |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(a[3]).wrapping_add(bytes));
            ret(bytes)
        });
        let this = e.mem.alloc(SIZE);
        let stream = e.mem.alloc(0x260);
        let binary = e.mem.alloc(0x10);
        e.mem
            .set_u32(binary.wrapping_add(BINARY_STREAM_POSITION), case.word(2));
        e.mem
            .set_u32(binary.wrapping_add(BINARY_STREAM_READ), transfer);
        e.mem.set_u32(stream.wrapping_add(STREAM_INPUT), binary);
        e.mem
            .set_u32(stream.wrapping_add(STREAM_FILE_VERSION), case.word(0));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_index() {
    // The bytes the transfer answers; the binary stream's position.
    Diff::new(entry!(
        0x00a4_f1a0,
        floats_extra_controller::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 4, 0xffff_ffff]), Input::Of(&[0, 0x100])])
    .setup(|e, case| {
        world(e);
        e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
        let bytes = case.word(0);
        let transfer = 0x00f0_0204;
        e.register_double(transfer, move |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), e.mem.u32(a[1]));
            ret(bytes)
        });
        let this = e.mem.alloc(SIZE);
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), 0x1122_3344);
        let stream = e.mem.alloc(0x260);
        let binary = e.mem.alloc(0x10);
        e.mem
            .set_u32(binary.wrapping_add(BINARY_STREAM_POSITION), case.word(1));
        e.mem
            .set_u32(binary.wrapping_add(BINARY_STREAM_WRITE), transfer);
        e.mem.set_u32(stream.wrapping_add(STREAM_OUTPUT), binary);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_name_and_the_index() {
    // The array's capacity, size and grow step; the floats index.
    Diff::new(entry!(
        0x00a4_f1e0,
        floats_extra_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 0xffff]),
        Input::Of(&[0, 1, 0xffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 7, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(EXTRA_DATA_CONTROLLER_GET_VIEWER_STRINGS, |_, _| {
            Ret::default()
        });
        e.register_double(NI_GET_VIEWER_STRING, |e, a| {
            ret(e.mem.u32(a[0]).wrapping_add(1))
        });
        e.register_double(NI_GET_VIEWER_STRING_INT, |_, a| ret(a[1] ^ 0x100));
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
        e.mem.set_u32(this.wrapping_add(FLOATS_INDEX), case.word(3));
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings.wrapping_add(8), case.word(0) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xa), case.word(1) as u16);
        e.mem
            .set_u16(strings.wrapping_add(0xe), case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
