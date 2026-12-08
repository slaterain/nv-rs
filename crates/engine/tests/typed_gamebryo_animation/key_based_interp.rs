//! The differential tests of `NiKeyBasedInterpolator`'s own methods
//! (`engine_typed::animation::key_based_interp`) against their translations: the constructor,
//! destructor and deleting destructor, the key address, the active time range and the viewer
//! strings.
//!
//! The world: the exe's constants the time range reads (the starting floats and the doubles it
//! compares them with) and the class RTTI the viewer strings name, an object whose vtable slots
//! answer the channel, key count, key array and key size calls, and doubles of the base-class
//! methods, the string store and the sized delete.
//!
//! The time range copies floats through the x87 and compares them plainly, so every comparison
//! runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::key_based_interp;

/// The class's `NiRTTI` record, and the floats and doubles the time range reads.
const RTTI: u32 = 0x011f_3740;
const RANGE_START_FLOAT: u32 = 0x0109_704c;
const RANGE_END_FLOAT: u32 = 0x0101_5f5c;
const RANGE_START_DOUBLE: u32 = 0x0102_31b0;
const RANGE_END_DOUBLE: u32 = 0x0102_41b0;

/// The object's vtable slots: the channel count, a channel's key count, key array and key size.
const COUNT_SLOT: u32 = 0x00ee_2000;
const KEY_COUNT_SLOT: u32 = 0x00ee_2010;
const KEY_ARRAY_SLOT: u32 = 0x00ee_2020;
const KEY_SIZE_SLOT: u32 = 0x00ee_2030;

/// Floats for the key times and the starting values: 1, -0.5, NaN (quiet and signalling) and 0.
const FLOATS: [u32; 5] = [0x3f80_0000, 0xbf00_0000, 0x7fc0_0000, 0x7f80_0001, 0];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn key_based_interp_construct() {
    // The vtable word already at this or another.
    Diff::new(entry!(0x00a3_ca10, key_based_interp::construct(Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00a5_6ff0, |e, a| {
                e.mem.set_u32(a[0], 0x1111_1111);
                Ret::default()
            });
            let this = e.mem.alloc(0x0c);
            e.mem.set_u32(
                this,
                if case.word(0) == 1 {
                    0x0109_7054
                } else {
                    0xdead_beef
                },
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn key_based_interp_destruct() {
    // The vtable word already at this or another.
    Diff::new(entry!(0x00a3_ca30, key_based_interp::destruct(Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00a5_7010, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x2222_2222);
                Ret::default()
            });
            let this = e.mem.alloc(0x0c);
            e.mem
                .set_u32(this, if case.word(0) == 1 { 0x0109_7054 } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn key_based_interp_scalar_deleting_destructor() {
    // The flags: bit 0 decides the sized delete.
    Diff::new(entry!(
        0x00a3_ca50,
        key_based_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00a5_7010, |e, a| {
            e.mem.set_u32(a[0] + 4, 0x3333_3333);
            Ret::default()
        });
        e.register_double(0x00aa_1460, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x0c);
        e.mem.set_u32(this, 0xdead_beef);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn key_based_interp_get_key_at() {
    // The index and the channel; the slots answer a key size (a byte) and an array from the
    // channel.
    Diff::new(entry!(
        0x00a3_ca80,
        key_based_interp::get_key_at(Ptr, u32, u32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 7, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0xec, KEY_ARRAY_SLOT);
        e.mem.set_u32(vtable + 0xf0, KEY_SIZE_SLOT);
        e.register_double(KEY_ARRAY_SLOT, |_, a| {
            ret(0x4000u32.wrapping_add(0x100u32.wrapping_mul(a[1])))
        });
        e.register_double(KEY_SIZE_SLOT, |_, a| ret(0xff00 | 8u32.wrapping_add(a[1])));
        let this = e.mem.alloc(0x0c);
        e.mem.set_u32(this, vtable);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn key_based_interp_get_active_time_range() {
    // The channel count (its low 16 bits); a key count added to each channel's; the key size
    // (its low byte); the first and last key times (or the starting floats themselves); the
    // starting floats; whether the doubles still equal them.
    Diff::new(entry!(
        0x00a3_cac0,
        key_based_interp::get_active_time_range(Ptr, Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0x1_0000]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[4, 8]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        for page in [0x0101_5000, 0x0102_3000, 0x0102_4000, 0x0109_7000] {
            e.map(page, 0x1000);
        }
        let start_float = case.word(5);
        let end_float = case.word(6);
        e.mem.set_u32(RANGE_START_FLOAT, start_float);
        e.mem.set_u32(RANGE_END_FLOAT, end_float);
        let unchanged = case.word(7) == 1;
        e.mem.set_f64(
            RANGE_START_DOUBLE,
            if unchanged {
                f64::from(f32::from_bits(start_float))
            } else {
                12345.0
            },
        );
        e.mem.set_f64(
            RANGE_END_DOUBLE,
            if unchanged {
                f64::from(f32::from_bits(end_float))
            } else {
                -54321.0
            },
        );
        // Each channel's keys start at 0x10 + 0x40 * channel: the whole block holds the last
        // key's time, and each channel's first key its own (or the starting floats, so the
        // compares meet them exactly).
        let same = case.word(8) == 1;
        let first_time = if same { start_float } else { case.word(3) };
        let last_time = if same { end_float } else { case.word(4) };
        let keys = e.mem.alloc(0x200);
        for i in 0..0x200 / 4 {
            e.mem.set_u32(keys + 4 * i, last_time);
        }
        for channel in 0..3u32 {
            e.mem.set_u32(keys + 0x10 + 0x40 * channel, first_time);
        }
        let count = case.word(0);
        let base = case.word(1);
        let size = case.word(2);
        let vtable = e.mem.alloc(0x100);
        for (slot, target) in [
            (0xdc, COUNT_SLOT),
            (0xe0, KEY_COUNT_SLOT),
            (0xec, KEY_ARRAY_SLOT),
            (0xf0, KEY_SIZE_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, target);
        }
        e.register_double(COUNT_SLOT, move |_, _| ret(0xabcd_0000 | count));
        e.register_double(KEY_COUNT_SLOT, move |_, a| ret(base.wrapping_add(a[1])));
        e.register_double(KEY_ARRAY_SLOT, move |_, a| {
            ret(if a[1] == 1 {
                0
            } else {
                keys.wrapping_add(0x10)
                    .wrapping_add(0x40u32.wrapping_mul(a[1]))
            })
        });
        e.register_double(KEY_SIZE_SLOT, move |_, _| ret(0xff00 | size));
        let this = e.mem.alloc(0x0c);
        e.mem.set_u32(this, vtable);
        let range = e.mem.alloc(8);
        vec![this, range, range + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn key_based_interp_get_viewer_strings() {
    // The array has room or must grow; its size; the step.
    Diff::new(entry!(
        0x00a3_cbf0,
        key_based_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[3, 0xffff]),
    ])
    .local_at(0x0096_ae90, 2, 4)
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(RTTI, 0x0109_0000);
        e.register_double(0x00a5_70b0, |e, a| {
            e.mem.set_u32(a[1], 0x1111_1111);
            Ret::default()
        });
        e.register_double(0x00a7_d330, |_, _| ret(0xa1));
        e.register_double(0x0096_ad30, |e, a| {
            e.mem
                .set_u16(a[0] + 8, u16::try_from(a[1]).unwrap_or(u16::MAX));
            e.mem.set_u32(a[0] + 0xc, a[1]);
            Ret::default()
        });
        e.register_double(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x10 + 4 * a[1], text);
            Ret::default()
        });
        let this = e.mem.alloc(0x0c);
        let strings = e.mem.alloc(0x30);
        let capacity = if case.word(0) == 1 { 0x10 } else { 2 };
        e.mem.set_u16(strings + 8, capacity);
        e.mem
            .set_u16(strings + 0xa, u16::try_from(case.word(1)).unwrap());
        e.mem
            .set_u16(strings + 0xe, u16::try_from(case.word(2)).unwrap());
        vec![this, strings]
    })
    .run()
    .assert_same();
}
