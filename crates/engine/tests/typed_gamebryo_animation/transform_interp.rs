//! The differential tests of `NiTransformInterpolator`'s members besides `Update`
//! (`engine_typed::animation::transform_interp`) against their translations: the key getters, the
//! time range, the channel-posed test, the binary and viewer-string methods, the data setter, the
//! constructor and factory, the sequence interpolator, the collapse, the member copy, the
//! destructor and the clone.
//!
//! The world: the exe's constants these functions read (the unset double, the range's floats, the
//! RTTI record, a collapse's default transform words), the counting `InterlockedIncrement` and
//! `InterlockedDecrement` imports, and per test the stand-ins of the callees and of the vtable
//! slots an object answers. The file has no float arithmetic (copies and compares only), so each
//! comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::transform_interp;

const ONE: u32 = 0x3f80_0000;
/// `-FLT_MAX`, the unset marker.
const LOWEST: u32 = 0xff7f_ffff;
const SNAN: u32 = 0x7f80_0001;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The exe's data these functions read.
const UNSET_DOUBLE: u32 = 0x0102_41b0;
const RANGE_BEGIN: u32 = 0x0109_7308;
const RANGE_END: u32 = 0x0101_5f5c;
const RTTI: u32 = 0x011f_3e50;
const DEFAULT_TRANSLATE: u32 = 0x011a_8400;
const DEFAULT_ROTATE: u32 = 0x011f_3704;
const DEFAULT_SCALE: u32 = 0x0109_6b8c;

/// The vtable slot functions these tests register (a released object's delete, a data's
/// register/equal/strings, a stream's save link).
const DELETE: u32 = 0x0300_2000;
const REGISTER_SLOT: u32 = 0x0300_2004;
const EQUAL_SLOT: u32 = 0x0300_2008;
const STRINGS_SLOT: u32 = 0x0300_200c;
const STREAM_SAVE: u32 = 0x0300_2010;
const KEYED_CHANNEL: u32 = 0x0300_2014;

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, at, w);
    at
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A reference-counted object: `count` at +4 and a vtable (a fresh block) whose slots are
/// `slots` (slot offset, function).
fn counted(e: &mut Engine, count: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, function) in slots {
        e.mem.set_u32(vtable + slot, *function);
    }
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

/// The exe's constants and the two counting imports.
fn world(e: &mut Engine) {
    for page in [
        0x0101_5000,
        0x0102_4000,
        0x0109_6000,
        0x0109_7000,
        0x011a_8000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(UNSET_DOUBLE, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(RANGE_BEGIN, 0x7f7f_ffff);
    e.mem.set_u32(RANGE_END, LOWEST);
    words(e, DEFAULT_TRANSLATE, &[ONE, 0x4000_0000, 0x4040_0000]);
    words(e, DEFAULT_ROTATE, &[ONE, 0, 0, 0]);
    e.mem.set_u32(DEFAULT_SCALE, LOWEST);
    e.mem.set_u32(RTTI, 0x0108_0000);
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

/// A 0x48-byte transform interpolator with a marker everywhere but its data pointer.
fn interpolator(e: &mut Engine) -> u32 {
    let this = block(e, 0x48, &[0x5555_5555; 0x12]);
    e.mem.set_u32(this + 0x2c, 0);
    this
}

/// An interpolator with its data's fields distinct per key list.
fn interpolator_with_data(e: &mut Engine) -> (u32, u32) {
    let this = interpolator(e);
    let data = e.mem.alloc(0x2c);
    words(e, data, &[0; 0xb]);
    e.mem.set_u32(this + 0x2c, data);
    e.mem.set_u16(data + 0x8, 3);
    e.mem.set_u16(data + 0xa, 4);
    e.mem.set_u16(data + 0xc, 5);
    e.mem.set_u32(data + 0x10, 0x11);
    e.mem.set_u32(data + 0x14, 0x12);
    e.mem.set_u32(data + 0x18, 0x13);
    e.mem.set_u8(data + 0x1c, 0x21);
    e.mem.set_u8(data + 0x1d, 0x22);
    e.mem.set_u8(data + 0x1e, 0x23);
    e.mem.set_u32(data + 0x20, 0x31);
    e.mem.set_u32(data + 0x24, 0x32);
    e.mem.set_u32(data + 0x28, 0x33);
    (this, data)
}

#[test]
fn transform_interp_get_key_content() {
    // The (unread) interpolator; the channel word (only its low 16 bits count).
    Diff::new(entry!(
        0x00a3_f570,
        transform_interp::get_key_content(u32, u16) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 0x1234]),
        Input::Of(&[0, 1, 2, 3, 0xffff, 0x1_0002]),
    ])
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_key_count() {
    // Data or none; the channel.
    Diff::new(entry!(
        0x00a3_f5b0,
        transform_interp::get_key_count(Ptr<_>, u16) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 0xffff])])
    .setup(|e, case| {
        world(e);
        let (this, _) = interpolator_with_data(e);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0x2c, 0);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_key_type() {
    // Data or none; the channel.
    Diff::new(entry!(
        0x00a3_f600,
        transform_interp::get_key_type(Ptr<_>, u16) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 0xffff])])
    .setup(|e, case| {
        world(e);
        let (this, _) = interpolator_with_data(e);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0x2c, 0);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_key_array() {
    // Data or none; the channel.
    Diff::new(entry!(
        0x00a3_f650,
        transform_interp::get_key_array(Ptr<_>, u16) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 0xffff])])
    .setup(|e, case| {
        world(e);
        let (this, _) = interpolator_with_data(e);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0x2c, 0);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_key_stride() {
    // Data or none; the channel.
    Diff::new(entry!(
        0x00a3_f6a0,
        transform_interp::get_key_stride(Ptr<_>, u16) -> u8
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 0xffff])])
    .setup(|e, case| {
        world(e);
        let (this, _) = interpolator_with_data(e);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0x2c, 0);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_guarantee_time_range() {
    // Data or none; the two times (NaNs quieted on the way).
    Diff::new(entry!(
        0x00a3_f6f0,
        transform_interp::guarantee_time_range(Ptr<_>, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
    .setup(|e, case| {
        world(e);
        e.register(0x00a4_df40, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(0) != 0 {
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_channel_posed() {
    // The channel word; data or none; the translation's x, the rotation's x and the scale.
    Diff::new(entry!(
        0x00a3_f720,
        transform_interp::get_channel_posed(Ptr<_>, u32) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0x1_0001]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let this = interpolator(e);
        if case.word(1) != 0 {
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 0x2c, data);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0xe0, KEYED_CHANNEL);
            e.mem.set_u32(this, vtable);
        }
        e.register(KEYED_CHANNEL, |_, a| {
            u32::from(a[1] & 0xffff == 1).into_ret()
        });
        e.mem.set_u32(this + 0xc, case.f32(2).to_bits());
        e.mem.set_u32(this + 0x1c, case.f32(3).to_bits());
        e.mem.set_u32(this + 0x28, case.f32(4).to_bits());
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_load_binary() {
    // The stream's link id: none or an object; the old data: none or an object; whether the
    // transform's tested parts are unset.
    Diff::new(entry!(
        0x00a3_f7b0,
        transform_interp::load_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00aa_0ac0, |_, _| Ret::default());
        let unset = case.word(2) != 0;
        e.register_double(0x00a3_8bb0, move |e, a| {
            for i in 0..8u32 {
                let word = if unset && matches!(i, 0 | 4 | 7) {
                    LOWEST
                } else {
                    0x3f80_0000 + i
                };
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            Ret::default()
        });
        let resolved = if case.word(0) != 0 {
            counted(e, 1, &[])
        } else {
            0
        };
        e.register_double(0x00a6_4620, move |_, _| resolved.into_ret());
        let old = if case.word(1) != 0 {
            counted(e, 1, &[(4, DELETE)])
        } else {
            0
        };
        e.register(DELETE, |_, _| Ret::default());
        let this = interpolator(e);
        e.mem.set_u32(this + 0x2c, old);
        let stream = e.mem.alloc(8);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_register_streamables() {
    // Data or none; the stream (the base answers true only for 0x77).
    Diff::new(entry!(
        0x00a3_f870,
        transform_interp::register_streamables(Ptr<_>, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x66, 0x77])])
    .setup(|e, case| {
        world(e);
        e.register(0x00aa_0ad0, |_, a| u32::from(a[1] == 0x77).into_ret());
        e.register(REGISTER_SLOT, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(0) != 0 {
            let data = counted(e, 1, &[(0x54, REGISTER_SLOT)]);
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_save_binary() {
    // Data or none.
    Diff::new(entry!(
        0x00a3_f8a0,
        transform_interp::save_binary(Ptr<_>, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a9_5ca0, |_, _| Ret::default());
        e.register(0x00a3_8b60, |_, _| Ret::default());
        e.register(STREAM_SAVE, |_, _| Ret::default());
        let stream = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x30, STREAM_SAVE);
        e.mem.set_u32(stream, vtable);
        let this = interpolator(e);
        if case.word(0) != 0 {
            let data = counted(e, 1, &[]);
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_is_equal() {
    // The base's answer; the transform's; which data each has (none, one, both, both other); the
    // data's answer.
    Diff::new(entry!(
        0x00a3_f8d0,
        transform_interp::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let (base, transform, data_equal) =
            (case.word(0) != 0, case.word(1) != 0, case.word(3) != 0);
        e.register_double(0x00c8_5800, move |_, _| u32::from(base).into_ret());
        e.register_double(0x00a3_91c0, move |_, _| u32::from(transform).into_ret());
        e.register_double(EQUAL_SLOT, move |_, _| u32::from(data_equal).into_ret());
        let this = interpolator(e);
        let other = interpolator(e);
        match case.word(2) {
            1 => {
                let data = counted(e, 1, &[(0x5c, EQUAL_SLOT)]);
                e.mem.set_u32(this + 0x2c, data);
            }
            2 | 3 => {
                let mine = counted(e, 1, &[(0x5c, EQUAL_SLOT)]);
                let theirs = if case.word(2) == 3 { mine + 0x20 } else { mine };
                e.mem.set_u32(this + 0x2c, mine);
                e.mem.set_u32(other + 0x2c, theirs);
            }
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_set_data() {
    // The old data or none; the new data or none; the new object's references.
    Diff::new(entry!(0x00a3_f930, transform_interp::set_data(Ptr<_>, u32)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
            e.register(DELETE, |_, _| Ret::default());
            let this = interpolator(e);
            let old = if case.word(0) != 0 {
                counted(e, 1, &[(4, DELETE)])
            } else {
                0
            };
            e.mem.set_u32(this + 0x2c, old);
            e.mem.set_u16(this + 0x30, 7);
            e.mem.set_u16(this + 0x32, 8);
            e.mem.set_u16(this + 0x34, 9);
            let new = if case.word(1) != 0 {
                counted(e, case.word(2), &[])
            } else {
                0
            };
            vec![this, new]
        })
        .run()
        .assert_same();
}

#[test]
fn transform_interp_construct() {
    // The eight transform words.
    Diff::new(entry!(
        0x00a3_fae0,
        transform_interp::construct(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0x8000_0000]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 4, LOWEST]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 6]),
        Input::Of(&[0, 7]),
        Input::Of(&[0, 8, SNAN]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = interpolator(e);
        let mut words = vec![this];
        words.extend((0..8).map(|i| case.word(i)));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_active_time_range() {
    // Data or none; the translation count; the rotation type; the rotation count; the scale
    // count; the Euler axis counts (two bits each); four key times.
    Diff::new(entry!(
        0x00a3_fb20,
        transform_interp::get_active_time_range(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[1, 4]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 0b01_10]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let this = interpolator(e);
        if case.word(0) != 0 {
            let data = e.mem.alloc(0x2c);
            words(e, data, &[0; 0xb]);
            let times = [case.f32(6), case.f32(7), case.f32(8), case.f32(9)];
            let keys = |e: &mut Engine, count: u32, size: u32, first: usize| -> u32 {
                let keys = e.mem.alloc(size * count.max(1));
                for i in 0..count {
                    let time = times[(first + i as usize) % times.len()];
                    e.mem.set_u32(keys + size * i, time.to_bits());
                }
                keys
            };
            let position = keys(e, case.word(1), 0x10, 0);
            e.mem.set_u16(data + 0xa, case.word(1) as u16);
            e.mem.set_u8(data + 0x1d, 0x10);
            e.mem.set_u32(data + 0x24, position);
            let rotation = if case.word(2) == 4 {
                let euler = e.mem.alloc(0x40);
                for axis in 0..3u32 {
                    let count = (case.word(5) >> (2 * axis)) & 3;
                    e.mem.set_u32(euler + 0x14 + 4 * axis, count);
                    e.mem.set_u8(euler + 0x2c + axis, 8);
                    let list = keys(e, count, 8, axis as usize);
                    e.mem.set_u32(euler + 0x30 + 4 * axis, list);
                }
                euler
            } else {
                keys(e, case.word(3), 0x14, 1)
            };
            e.mem.set_u16(data + 0x8, case.word(3) as u16);
            e.mem.set_u32(data + 0x10, case.word(2));
            e.mem.set_u8(data + 0x1c, 0x14);
            e.mem.set_u32(data + 0x20, rotation);
            let scale = keys(e, case.word(4), 8, 2);
            e.mem.set_u16(data + 0xc, case.word(4) as u16);
            e.mem.set_u8(data + 0x1e, 8);
            e.mem.set_u32(data + 0x28, scale);
            e.mem.set_u32(this + 0x2c, data);
        }
        let begin = e.mem.alloc(4);
        let end = e.mem.alloc(4);
        vec![this, begin, end]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_sequence_interpolator() {
    // The base's answer (none or an interpolator); data or none; the sequence data (none or an
    // object); the interpolator's old data or none; the two times.
    Diff::new(entry!(
        0x00a3_fd10,
        transform_interp::get_sequence_interpolator(Ptr<_>, f32, f32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        e.register(DELETE, |_, _| Ret::default());
        let sequence = interpolator(e);
        let base = if case.word(0) != 0 { sequence } else { 0 };
        e.register_double(0x00a5_7050, move |_, _| base.into_ret());
        let this = interpolator(e);
        if case.word(1) != 0 {
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 0x2c, data);
        }
        let part = if case.word(2) != 0 {
            counted(e, 1, &[(4, DELETE)])
        } else {
            0
        };
        e.register_double(0x00a4_e410, move |e, a| {
            e.mem.set_u32(a[3], part);
            Ret::default()
        });
        if case.word(3) != 0 {
            let old = counted(e, 2, &[(4, DELETE)]);
            e.mem.set_u32(sequence + 0x2c, old);
        }
        vec![this, case.f32(4).to_bits(), case.f32(5).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_collapse() {
    // Data or none; the three lists' counts, types and whether their keys agree; the own parts
    // set (three bits); the data's references.
    Diff::new(entry!(0x00a3_ffd0, transform_interp::collapse(Ptr<_>)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 5, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 4, 5]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 2, 5]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[1, 2]),
        ])
        .max_cases(2000)
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x40);
            words(e, data, &[0; 0x10]);
            let refs = case.word(11);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 4, DELETE);
            e.mem.set_u32(data, vtable);
            e.mem.set_u32(data + 4, refs);
            e.register(DELETE, |_, _| Ret::default());
            e.register(0x00a4_e350, |e, a| {
                e.mem.set_u16(a[0] + 0xa, 0);
                Ret::default()
            });
            e.register(0x00a4_e2e0, |e, a| {
                e.mem.set_u16(a[0] + 0x8, 0);
                Ret::default()
            });
            e.register(0x00a4_e3b0, |e, a| {
                e.mem.set_u16(a[0] + 0xc, 0);
                Ret::default()
            });
            e.register(0x0043_9090, |e, a| {
                let differ = (0..3).any(|i| e.mem.u32(a[0] + 4 * i) != e.mem.u32(a[1] + 4 * i));
                u32::from(differ).into_ret()
            });
            let this = interpolator(e);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x2c, data);
            }
            let own = case.word(10);
            for (bit, tested, start, len) in [
                (1u32, 0xcu32, 0xcu32, 3u32),
                (2, 0x1c, 0x18, 4),
                (4, 0x28, 0x28, 1),
            ] {
                if own & bit != 0 {
                    for i in 0..len {
                        e.mem.set_u32(this + start + 4 * i, 0x4000_0000 + i);
                    }
                } else {
                    e.mem.set_u32(this + tested, LOWEST);
                }
            }
            // The three key lists, their first key's value and whether the rest repeat it.
            let list = |e: &mut Engine,
                        count: u32,
                        size: u32,
                        value_words: u32,
                        same: bool,
                        first_time: f32|
             -> u32 {
                let keys = e.mem.alloc(size * count.max(1));
                for i in 0..count {
                    e.mem
                        .set_u32(keys + size * i, (first_time + i as f32).to_bits());
                    for k in 0..value_words {
                        let value = if same {
                            0x4000_0000 + k
                        } else {
                            0x4000_0000 + k + i
                        };
                        e.mem.set_u32(keys + size * i + 4 * (k + 1), value);
                    }
                }
                keys
            };
            let position = list(e, case.word(1), 0x10, 3, case.word(3) != 0, 0.5);
            e.mem.set_u16(data + 0xa, case.word(1) as u16);
            e.mem.set_u32(data + 0x14, case.word(2));
            e.mem.set_u8(data + 0x1d, 0x10);
            e.mem.set_u32(data + 0x24, position);
            let rotation = list(e, case.word(4), 0x14, 4, case.word(6) != 0, 1.5);
            e.mem.set_u16(data + 0x8, case.word(4) as u16);
            e.mem.set_u32(data + 0x10, case.word(5));
            e.mem.set_u8(data + 0x1c, 0x14);
            e.mem.set_u32(data + 0x20, rotation);
            let scale = list(e, case.word(7), 8, 1, case.word(9) != 0, 2.5);
            e.mem.set_u16(data + 0xc, case.word(7) as u16);
            e.mem.set_u32(data + 0x18, case.word(8));
            e.mem.set_u8(data + 0x1e, 8);
            e.mem.set_u32(data + 0x28, scale);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn transform_interp_copy_members() {
    // The source's data or none; the clone's old data or none.
    Diff::new(entry!(
        0x00a4_0360,
        transform_interp::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let this = interpolator(e);
        let clone = interpolator(e);
        for word in 0..8u32 {
            e.mem.set_u32(this + 0xc + 4 * word, 0x500 + word);
        }
        for word in 0..3u32 {
            e.mem.set_u32(this + 0x38 + 4 * word, 0x600 + word);
        }
        e.mem.set_u16(this + 0x30, 1);
        e.mem.set_u16(this + 0x32, 2);
        e.mem.set_u16(this + 0x34, 3);
        if case.word(0) != 0 {
            let data = counted(e, 1, &[]);
            e.mem.set_u32(this + 0x2c, data);
        }
        if case.word(1) != 0 {
            let old = counted(e, 1, &[(4, DELETE)]);
            e.mem.set_u32(clone + 0x2c, old);
        }
        e.register(DELETE, |_, _| Ret::default());
        vec![this, clone, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn transform_interp_create_object() {
    // The allocator's answer: a block, or null.
    Diff::new(entry!(
        0x00a4_03f0,
        transform_interp::create_object() -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let succeeds = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if succeeds {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x00a3_fa30, |e, a| {
            e.mem.set_u32(a[0], 0x1234_5678);
            a[0].into_ret()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn transform_interp_scalar_deleting_destructor() {
    // Data or none; the flags.
    Diff::new(entry!(
        0x00a4_0410,
        transform_interp::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca30, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.register(DELETE, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(0) != 0 {
            let data = counted(e, 1, &[(4, DELETE)]);
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn transform_interp_create_clone() {
    // The allocator's answer; the source's data or none.
    Diff::new(entry!(
        0x00a4_0460,
        transform_interp::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        // A failed allocation still copies onto the null object, as the exe does.
        e.map(0, 0x1000);
        let succeeds = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if succeeds {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x00a3_fa30, |_, a| a[0].into_ret());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(1) != 0 {
            let data = counted(e, 1, &[]);
            e.mem.set_u32(this + 0x2c, data);
        }
        vec![this, 0x77]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn transform_interp_get_viewer_strings() {
    // The strings' size, capacity and step; data or none.
    Diff::new(entry!(
        0x00a4_04b0,
        transform_interp::get_viewer_strings(Ptr<_>, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 4, 0xffff]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        for function in [
            0x00a3_cbf0,
            0x0096_ad30,
            0x0096_ae90,
            0x00a3_8cb0,
            STRINGS_SLOT,
        ] {
            e.register(function, |_, _| Ret::default());
        }
        e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
        let this = interpolator(e);
        if case.word(3) != 0 {
            let data = counted(e, 1, &[(0x60, STRINGS_SLOT)]);
            e.mem.set_u32(this + 0x2c, data);
        }
        let strings = e.mem.alloc(0x20);
        words(e, strings, &[0; 8]);
        e.mem.set_u16(strings + 8, case.word(1) as u16);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
