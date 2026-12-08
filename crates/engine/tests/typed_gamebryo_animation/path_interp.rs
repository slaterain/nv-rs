//! The differential tests of the path interpolator's non-update half (`engine_typed::animation::
//! path_interp`) against its translation: the key getters, the active-time range and the guaranteed
//! one, cloning and streamables, the destructor with its clone and factory, binary load and save,
//! the sequence interpolator, equality, the stale lengths' recompute, the viewer strings and
//! `CalcRefFrame`.
//!
//! Each test builds the same world on both engines and stubs the addressed callees it does not
//! want to run, so the comparison is of the function itself: its result, the memory it writes and
//! the calls it makes. The float maths runs under both x87 control words (the harness's default).
//! Floats written into the world are folded to safe magnitudes ([`fold`]), where the exe's x87
//! exponent range and `f32` agree.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::path_interp;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
/// `-FLT_MAX`, the unset marker; a quiet NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;

/// The stand-ins' vtable: every slot holds `VT_FN + slot`.
const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;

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
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// A float in play: its sign and mantissa kept, its exponent folded into 2^-8 .. 1; zeros,
/// infinities and NaNs as they come.
fn fold(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((119 + exponent % 8) << 23)
}

/// The case's float `i`, folded.
fn folded(case: &Case, i: usize) -> u32 {
    fold(case.f32(i).to_bits())
}

/// A vtable of stand-in slots.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// Any stand-in slot: answers the word at the object's +4.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 4))
}

/// An object of `size` bytes with its own vtable and `w` from +4.
fn object(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size.max(4 + 4 * w.len() as u32));
    e.mem.set_u32(o, vt);
    words(e, o + 4, w);
    o
}

/// The vtable's slots registered as stand-ins.
fn stand_ins(e: &mut Engine) {
    for slot in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + slot, any_slot);
    }
}

/// The interlocked operations over memory.
fn counting(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        ret(v)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        ret(v)
    });
}

/// A key-data object (`NiPosData`/`NiFloatData` shape).
fn key_data(e: &mut Engine, count: u32, key_type: u32, keys: u32, size: u8) -> u32 {
    let data = e.mem.alloc(0x18);
    e.mem.set_u32(data + 8, count);
    e.mem.set_u32(data + 0xc, keys);
    e.mem.set_u32(data + 0x10, key_type);
    e.mem.set_u8(data + 0x14, size);
    data
}

/// A path interpolator object (0x5c bytes) with its vtable.
fn interpolator(e: &mut Engine) -> u32 {
    object(e, 0x5c, &[0; 22])
}

/// Two data objects with distinct key data, for the channel getters.
fn data_pair(e: &mut Engine) -> (u32, u32) {
    (
        key_data(e, 5, 2, 0x4000, 0x10),
        key_data(e, 7, 3, 0x5000, 0x14),
    )
}

// ---- The key getters and the time ranges ----

#[test]
fn path_interp_get_key_content() {
    // The channel, only its low 16 bits.
    Diff::new(entry!(
        0x00a3_da80,
        path_interp::get_key_content(Ptr, u16) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff, 0x0001_0001, 0xffff_fffe])])
    .setup(|e, c| {
        let this = interpolator(e);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_pos_data_scalar_deleting_destructor() {
    // The flags: only bit 0 deletes.
    Diff::new(entry!(
        0x00a3_dac0,
        path_interp::pos_data_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe, 0xffff_ffff])])
    .setup(|e, c| {
        e.register(0x00a4_8fb0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = block(e, 0x18, &[0x5555_5555; 6]);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn path_interp_get_key_count() {
    Diff::new(entry!(0x00a3_dae0, path_interp::get_key_count(Ptr, u16) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff])])
        .setup(|e, c| {
            let this = interpolator(e);
            let (path, percentage) = data_pair(e);
            words(e, this + 0x18, &[path, percentage]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_get_key_type() {
    Diff::new(entry!(0x00a3_db10, path_interp::get_key_type(Ptr, u16) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff])])
        .setup(|e, c| {
            let this = interpolator(e);
            let (path, percentage) = data_pair(e);
            words(e, this + 0x18, &[path, percentage]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_get_key_array() {
    Diff::new(entry!(
        0x00a3_db40,
        path_interp::get_key_array(Ptr, u16) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff])])
    .setup(|e, c| {
        let this = interpolator(e);
        let (path, percentage) = data_pair(e);
        words(e, this + 0x18, &[path, percentage]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_get_key_stride() {
    Diff::new(entry!(
        0x00a3_db70,
        path_interp::get_key_stride(Ptr, u16) -> u8
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff])])
    .setup(|e, c| {
        let this = interpolator(e);
        let (path, percentage) = data_pair(e);
        words(e, this + 0x18, &[path, percentage]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_get_active_time_range() {
    // The key count the slot answers; whether the first and last key exist; their times.
    Diff::new(entry!(
        0x00a3_dba0,
        path_interp::get_active_time_range(Ptr, Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[HALF, ONE, NAN, LOWEST]),
        Input::Of(&[0x4040_0000, LOWEST, NAN, HALF]),
    ])
    .setup(|e, c| {
        for page in [0x0109_7000, 0x0101_5000, 0x0102_3000, 0x0102_4000] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x0109_7170, 0x7f7f_ffff);
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        e.mem.set_u64(0x0102_31b0, f64::from(f32::MAX).to_bits());
        e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
        let this = object(e, 0x5c, &[0; 22]);
        e.mem.set_u32(this + 0x50, c.word(0));
        e.register(VT_FN + 0xe0, |e, a| ret(e.mem.u32(a[0] + 0x50)));
        let first = block(e, 4, &[c.word(3)]);
        let last = block(e, 4, &[c.word(4)]);
        let first_on = c.word(1);
        let last_on = c.word(2);
        e.register_double(0x00a3_ca80, move |_, a| {
            let on = if a[1] == 0 { first_on } else { last_on };
            if on != 0 {
                ret(if a[1] == 0 { first } else { last })
            } else {
                ret(0)
            }
        });
        let begin = block(e, 4, &[0x6666_6666]);
        let end = block(e, 4, &[0x6666_6666]);
        vec![this, begin, end]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_guarantee_time_range() {
    // Whether percentage data is there; the start and end times.
    Diff::new(entry!(
        0x00a3_dc50,
        path_interp::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
    .setup(|e, c| {
        e.register(0x00a3_cc40, |_, _| Ret::default());
        let this = interpolator(e);
        if c.word(0) != 0 {
            let percentage = key_data(e, 2, 1, 0x6000, 8);
            e.mem.set_u32(this + 0x1c, percentage);
        }
        vec![this, folded(c, 1), folded(c, 2)]
    })
    .run()
    .assert_same();
}

// ---- Cloning, streamables and the path keys ----

#[test]
fn path_interp_process_clone() {
    // Which data objects are there.
    Diff::new(entry!(0x00a3_dc80, path_interp::process_clone(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            stand_ins(e);
            e.register(0x00a5_d430, |_, _| Ret::default());
            let this = object(e, 0x5c, &[0; 22]);
            let path = object(e, 0x18, &[0x1234]);
            let percentage = object(e, 0x18, &[0x5678]);
            words(
                e,
                this + 0x18,
                &[
                    if c.word(0) & 1 != 0 { path } else { 0 },
                    if c.word(0) & 2 != 0 { percentage } else { 0 },
                ],
            );
            vec![this, 0x5555]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_register_streamables() {
    // The base's answer; which data objects are there.
    Diff::new(entry!(
        0x00a3_dcc0,
        path_interp::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        stand_ins(e);
        let this = object(e, 0x5c, &[0; 22]);
        e.mem.set_u32(this + 0x50, c.word(0));
        e.register(0x00aa_0ad0, |e, a| ret(e.mem.u32(a[0] + 0x50)));
        let path = object(e, 0x18, &[0x1234]);
        let percentage = object(e, 0x18, &[0x5678]);
        words(
            e,
            this + 0x18,
            &[
                if c.word(1) & 1 != 0 { path } else { 0 },
                if c.word(1) & 2 != 0 { percentage } else { 0 },
            ],
        );
        vec![this, 0x7000]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_path_keys_out() {
    // Whether path data is there.
    Diff::new(entry!(
        0x00a3_dd00,
        path_interp::path_keys_out(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = interpolator(e);
        if c.word(0) != 0 {
            let data = key_data(e, 9, 4, 0x8000, 0x1c);
            e.mem.set_u32(this + 0x18, data);
        }
        let out = block(e, 0x10, &[0x6666_6666; 4]);
        vec![this, out, out + 4, out + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_destruct() {
    // Which data objects are there; their counts; whether the length table is there.
    Diff::new(entry!(0x00a3_dd40, path_interp::destruct(Ptr)))
        .inputs(&[
            Input::Of(&[0, 3, 1, 2]),
            Input::Of(&[1, 2, 0]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            stand_ins(e);
            counting(e);
            e.register(0x00aa_10f0, |_, _| Ret::default());
            e.register(0x00a3_ca30, |_, _| Ret::default());
            let this = object(e, 0x5c, &[0; 22]);
            let path = object(e, 0x18, &[0x1234]);
            let percentage = object(e, 0x18, &[0x5678]);
            let counts = [c.word(1), c.word(1).wrapping_mul(2)];
            for (object, count) in [(path, counts[0]), (percentage, counts[1])] {
                e.mem.set_u32(object + 4, count);
            }
            words(
                e,
                this + 0x18,
                &[
                    if c.word(0) & 1 != 0 { path } else { 0 },
                    if c.word(0) & 2 != 0 { percentage } else { 0 },
                ],
            );
            e.mem
                .set_u32(this + 0x20, if c.word(2) != 0 { 0x4444 } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The frame at a ratio between two path keys ----

/// The exe's data `calc_ref_frame` reads, and its addressed geometry helpers as doubles.
fn frame_world(e: &mut Engine) {
    for page in [0x011a_9000, 0x0109_7000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    for i in 0..9u32 {
        e.mem
            .set_u32(0x011a_9448 + 4 * i, if i % 4 == 0 { ONE } else { 0 });
    }
    words(e, 0x011a_9484, &[0, 0, ONE]);
    e.mem.set_u32(0x0109_7304, 0x3fa2_2b8b);
    e.mem.set_u32(0x011f_3e44, 0);
    e.mem.set_u32(0x011f_3e40, 0);
    // The frame vectors and curvature come from the two keys; the rest from the key after them.
    e.register(0x00a2_77c0, |e, a| {
        let source = a[1];
        for (out, at) in [(a[4], 4u32), (a[5], 0x14), (a[6], 0x24)] {
            for k in 0..3u32 {
                let w = e.mem.u32(source + at + 4 * k);
                e.mem.set_u32(out + 4 * k, w);
            }
        }
        let curvature = e.mem.u32(a[2] + 0x34);
        e.mem.set_u32(a[7], curvature);
        ret(0)
    });
    e.register(0x0053_d1a0, |e, a| {
        for k in 0..3u32 {
            let x = e.mem.f32(a[2] + 4 * k);
            e.mem.set_f32(a[1] + 4 * k, x * 0.5 + 1.0);
        }
        ret(0)
    });
    e.register(0x004a_3760, |e, a| {
        let factor = f32::from_bits(a[1]);
        for k in 0..3u32 {
            let v = e.mem.f32(a[2] + 4 * k) * factor;
            e.mem.set_f32(a[0] + 4 * k, v);
        }
        ret(a[0])
    });
    e.register(0x0043_9e90, |e, a| {
        for k in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * k) + e.mem.f32(a[2] + 4 * k);
            e.mem.set_f32(a[1] + 4 * k, v);
        }
        ret(a[1])
    });
    e.register(0x004a_0c10, |e, a| {
        for k in 0..3u32 {
            let v = e.mem.f32(a[0] + 4 * k) * 2.0;
            e.mem.set_f32(a[0] + 4 * k, v);
        }
        Ret::default()
    });
    e.register(0x004b_3800, |e, a| {
        let p = |e: &Engine, at: u32, i: u32| e.mem.f32(at + 4 * i);
        let (l, r) = (a[0], a[2]);
        let v = [
            p(e, l, 1) * p(e, r, 2) - p(e, l, 2) * p(e, r, 1),
            p(e, l, 2) * p(e, r, 0) - p(e, l, 0) * p(e, r, 2),
            p(e, l, 0) * p(e, r, 1) - p(e, l, 1) * p(e, r, 0),
        ];
        for (k, x) in v.into_iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * k as u32, x);
        }
        ret(a[1])
    });
    e.register(0x0041_68a0, |e, a| {
        for i in 0..9u32 {
            e.mem.set_u32(a[0] + 4 * i, a[1]);
        }
        Ret::default()
    });
    e.register(0x0043_f8d0, |e, a| {
        let left = e.mem.f32(a[0]);
        for i in 0..9u32 {
            let v = e.mem.f32(a[2] + 4 * i) + left;
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x00ec_9050, |_, a| {
        let v = f32::from_bits(a[1]);
        ret_f(f64::from(v * 2.0))
    });
}

#[test]
fn path_interp_calc_ref_frame() {
    // The ratio; the flags (follow, smooth, closed, bank, negated); the smoothing, bank angle and
    // maximum curvature; the follow axis; the bank direction; the key type; the key count; the two
    // keys; and floats the keys hold.
    Diff::new(entry!(
        0x00a3_de50,
        path_interp::calc_ref_frame(Ptr, u32, u32, f32, Ptr)
    ))
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 4, 0x44, 0x0c, 0x04, 0x06, 0x24, 0x34, 0x64, 0x02]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 0, 0xffff_ffff]),
        Input::Of(&[2, 1]),
        Input::Of(&[3, 1, 0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .max_cases(400)
    .setup(|e, c| {
        frame_world(e);
        let this = object(e, 0x5c, &[0; 22]);
        let keys = block(e, 0xc0, &[0; 0x30]);
        let count = c.word(8);
        let data = if count == 0 {
            0
        } else {
            key_data(e, count, c.word(7), keys, 0x40)
        };
        e.mem.set_u32(this + 0x18, data);
        e.mem.set_u16(this + 0xc, c.word(1) as u16);
        e.mem.set_u32(this + 0x28, folded(c, 3));
        e.mem.set_u32(this + 0x2c, folded(c, 4));
        e.mem.set_u16(this + 0x30, c.word(5) as u16);
        e.mem.set_u32(this + 0x34, folded(c, 4));
        e.mem.set_u32(this + 0x38, c.word(6));
        // The keys: each 0x40 bytes, the frame helper reading +4, +0x14, +0x24 and +0x34.
        for key in 0..3u32 {
            for (i, at) in [4u32, 0x14, 0x24, 0x34].into_iter().enumerate() {
                e.mem.set_u32(keys + 0x40 * key + at, folded(c, 11 + i));
            }
        }
        let matrix = block(e, 0x24, &[0x6666_6666; 9]);
        vec![this, c.word(9), c.word(10), folded(c, 0), matrix]
    })
    .run()
    .assert_same();
}

// ---- The sequence interpolator and equality ----

#[test]
fn path_interp_get_sequence_interpolator() {
    // Whether percentage data is there; the old data's count; whether the sequence data exists;
    // the start and end times.
    Diff::new(entry!(
        0x00a3_e6f0,
        path_interp::get_sequence_interpolator(Ptr, f32, f32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        stand_ins(e);
        counting(e);
        let sequence = object(e, 0x5c, &[0; 22]);
        let old = key_data(e, 0, 0, 0, 0);
        let vt = vtable(e);
        e.mem.set_u32(old, vt);
        e.mem.set_u32(old + 4, c.word(1));
        e.mem.set_u32(sequence + 0x1c, old);
        e.mem.set_u32(sequence + 0x14, 0x99);
        e.register_double(0x00a5_7050, move |_, _| ret(sequence));
        let new = key_data(e, 0, 0, 0, 0);
        let made = c.word(2);
        e.register_double(0x00a3_ce20, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            if made != 0 {
                e.mem.set_u32(a[3], new);
                e.mem.set_u32(new + 4, 2);
            }
            Ret::default()
        });
        let this = interpolator(e);
        if c.word(0) != 0 {
            let percentage = key_data(e, 2, 1, 0x6000, 8);
            e.mem.set_u32(this + 0x1c, percentage);
        }
        vec![this, folded(c, 3), folded(c, 4)]
    })
    .run()
    .assert_same();
}

/// Two interpolators, their fields from the case: 0 the base answer, 1 which data each side has
/// (2 bits each), 2 and 3 each data's IsEqual, 4 which has lengths, 5 a length word, 6 the total,
/// 7 the flags, 8 the bank direction, 9 the bank angle, 10 the smoothing, 11 the follow axis and
/// 12 whether the second length word differs.
fn equal_pair(e: &mut Engine, c: &Case) -> (u32, u32) {
    stand_ins(e);
    e.register(0x00c8_5800, |e, a| ret(e.mem.u32(a[0] + 0x50)));
    // Data objects whose +4 word is what their IsEqual slot answers.
    let path = object(e, 0x18, &[c.word(2), 2, 0x7000, 0, 0, 0]);
    let percentage = object(e, 0x18, &[c.word(3), 2, 0x7100, 0, 0, 0]);
    let mut pair = [0u32; 2];
    for (i, this) in pair.iter_mut().enumerate() {
        *this = object(e, 0x5c, &[0; 22]);
        let at = *this;
        let present = c.word(1) >> (2 * i);
        words(
            e,
            at + 0x18,
            &[
                if present & 1 != 0 { path } else { 0 },
                if present & 2 != 0 { percentage } else { 0 },
            ],
        );
        let lengths_present = (c.word(4) >> i) & 1;
        if lengths_present != 0 {
            let differs = c.word(12) & (i as u32);
            let lengths = block(e, 8, &[0x1111_1111, c.word(5) ^ differs]);
            e.mem.set_u32(at + 0x20, lengths);
        }
        e.mem.set_u32(at + 0x24, folded(c, 6));
        e.mem.set_u16(at + 0xc, c.word(7) as u16);
        e.mem.set_u32(at + 0x38, c.word(8));
        e.mem.set_u32(at + 0x28, folded(c, 9));
        e.mem.set_u32(at + 0x2c, folded(c, 10));
        e.mem.set_u16(at + 0x30, c.word(11) as u16);
    }
    e.mem.set_u32(pair[0] + 0x50, c.word(0));
    (pair[0], pair[1])
}

#[test]
fn path_interp_is_equal() {
    // The base's answer; which data each side has (2 bits each); each data's IsEqual; which has
    // lengths; a length word; the total; the flags; the bank direction; the bank angle and
    // smoothing; the follow axis; whether the second length word differs.
    Diff::new(entry!(
        0x00a3_e7b0,
        path_interp::is_equal(Ptr, Ptr) -> bool
    ))
    .translation_calls_plainly(&[0x00a3_dd00])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3]),
        Input::Of(&[0x1111_1111, 0x2222_2222]),
        Input::F32,
        Input::Of(&[0x35, 0, 0x34, 0x36]),
        Input::Of(&[0x35, 0, 2]),
        Input::F32,
        Input::F32,
        Input::Of(&[2, 0, 1, 3]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(400)
    .setup(|e, c| {
        let pair = equal_pair(e, c);
        vec![pair.0, pair.1]
    })
    .run()
    .assert_same();
}

// ---- The destructor's clone, the stale lengths, the streams and the factory ----

#[test]
fn path_interp_scalar_deleting_destructor() {
    // The flags: only bit 0 deletes.
    Diff::new(entry!(
        0x00a3_e980,
        path_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe, 0xffff_ffff])])
    .setup(|e, c| {
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00a3_ca30, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = object(e, 0x5c, &[0; 22]);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn path_interp_refresh_total_length() {
    // The flags; the total the recompute gives.
    Diff::new(entry!(0x00a3_ea40, path_interp::refresh_total_length(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 0x11, 0x10]), Input::F32])
        .setup(|e, c| {
            e.register(0x00a3_e9a0, |e, a| {
                ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x24))))
            });
            let this = object(e, 0x5c, &[0; 22]);
            e.mem.set_u16(this + 0xc, c.word(0) as u16);
            e.mem.set_u32(this + 0x24, folded(c, 1));
            vec![this]
        })
        .run()
        .assert_same();
}

/// A stream whose input's read function is `read` at `input + 8`.
fn stream(e: &mut Engine, read: u32, answer: u32) -> u32 {
    let stream = e.mem.alloc(0x260);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(input + 8, read);
    e.mem.set_u32(input + 0xc, answer);
    stream
}

#[test]
fn path_interp_load_binary() {
    // How many of the bytes the read function says it read (0: none, 1: all).
    Diff::new(entry!(0x00a3_ed90, path_interp::load_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let all = c.word(0);
            let mut n = 0u8;
            e.register_double(0x0090_0300, move |e, a| {
                n += 1;
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, n);
                }
                ret(if all != 0 { a[2] } else { 0 })
            });
            e.register(0x00aa_0ac0, |_, _| Ret::default());
            e.register(0x00a6_45b0, |_, _| Ret::default());
            let this = interpolator(e);
            let stream = stream(e, 0x0090_0300, 0);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_link_object() {
    // The flags (constant speed, stale); the key count; whether the old data exists; the
    // curvature the key type's function answers.
    Diff::new(entry!(0x00a3_ee80, path_interp::link_object(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 0x10, 0x11, 0x1]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1]),
            Input::F32,
        ])
        .setup(|e, c| {
            stand_ins(e);
            counting(e);
            e.register(0x00a9_5ca0, |_, _| Ret::default());
            let path = key_data(e, c.word(1), 1, 0x8000, 8);
            let percentage = key_data(e, 1, 1, 0x9000, 8);
            let mut linked = vec![percentage, path];
            e.register_double(0x00a6_3430, move |_, _| ret(linked.pop().unwrap_or(0)));
            e.register(0x00a3_e9a0, |e, a| {
                ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x24))))
            });
            e.map(0x011f_3000, 0x1000);
            e.mem.set_u32(0x011f_3d38 + 4, 0x0090_0400);
            let curvature = folded(c, 3);
            e.register_double(0x0090_0400, move |_, _| {
                ret_f(f64::from(f32::from_bits(curvature)))
            });
            let this = object(e, 0x5c, &[0; 22]);
            if c.word(2) != 0 {
                let old = object(e, 0x18, &[0x1234]);
                e.mem.set_u32(old + 4, 1);
                e.mem.set_u32(this + 0x18, old);
            }
            e.mem.set_u16(this + 0xc, c.word(0) as u16);
            e.mem.set_u32(this + 0x24, (-1.0f32).to_bits());
            vec![this, 0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_save_binary() {
    Diff::new(entry!(0x00a3_ef70, path_interp::save_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            stand_ins(e);
            e.register(0x00a9_5ca0, |_, _| Ret::default());
            let stream = object(e, 0x260, &[0; 4]);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, 0x0300_0000);
            e.mem.set_u32(stream + 0x250, output);
            e.register(0x0300_0000, |e, a| {
                assert_eq!(e.mem.u32(a[3]), a[2]);
                ret(a[2])
            });
            let this = object(e, 0x5c, &[0; 22]);
            words(
                e,
                this + 0x18,
                &[
                    if c.word(0) != 0 { 0x1111 } else { 0 },
                    if c.word(0) != 0 { 0x2222 } else { 0 },
                ],
            );
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn path_interp_construct() {
    // Whether path and percentage data are given; their counts.
    Diff::new(entry!(
        0x00a3_f060,
        path_interp::construct(Ptr, Ptr, Ptr) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[1, 2])])
    .setup(|e, c| {
        counting(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        e.map(0x011a_9000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        words(e, 0x011a_9424, &[0x7f7f_ffff; 3]);
        words(e, 0x011f_4208, &[ONE, 0, 0, 0]);
        let path = if c.word(0) != 0 {
            let p = block(e, 0x18, &[0; 6]);
            e.mem.set_u32(p + 4, c.word(2));
            p
        } else {
            0
        };
        let percentage = if c.word(1) != 0 {
            let p = block(e, 0x18, &[0; 6]);
            e.mem.set_u32(p + 4, c.word(2));
            p
        } else {
            0
        };
        let this = block(e, 0x5c, &[0; 23]);
        vec![this, path, percentage]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_copy_members() {
    // The source's flags; whether it has path data; whether it has lengths; the path key count;
    // the total; the destination's flags before the copy.
    Diff::new(entry!(
        0x00a3_f2f0,
        path_interp::copy_members(Ptr, Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0x7e, 0x10, 0x11, 0, 0x7f]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::F32,
        Input::Of(&[0, 0x11, 0x10]),
    ])
    .setup(|e, c| {
        stand_ins(e);
        counting(e);
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(4))));
        e.register(0x00ec_44d0, |_, _| Ret::default());
        e.register(0x00a3_e9a0, |e, a| {
            ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x24))))
        });
        e.register(VT_FN + 0x48, |e, _| ret(e.mem.alloc(0x18)));
        let this = object(e, 0x5c, &[0; 22]);
        let destination = object(e, 0x5c, &[0; 22]);
        if c.word(1) != 0 {
            let data = key_data(e, c.word(3), 1, 0x8000, 8);
            let vt = vtable(e);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(this + 0x18, data);
        }
        if c.word(2) != 0 {
            e.mem.set_u32(this + 0x20, 0x4000);
        }
        e.mem.set_u16(this + 0xc, c.word(0) as u16);
        e.mem.set_u32(this + 0x24, folded(c, 4));
        e.mem.set_u16(destination + 0xc, c.word(5) as u16);
        e.mem.set_u32(destination + 0x24, (-1.0f32).to_bits());
        vec![this, destination, 0x5555]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_create() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a3_f4b0, path_interp::create() -> Ptr))
        .translation_calls_plainly(&[0x00a3_f060])
        .inputs(&[Input::Of(&[1, 0])])
        .setup(|e, c| {
            counting(e);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let succeeds = c.word(0);
            e.register_double(0x00aa_13e0, move |e, a| {
                if succeeds != 0 {
                    ret(e.mem.alloc(a[0]))
                } else {
                    ret(0)
                }
            });
            e.map(0x011a_9000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_5000, 0x1000);
            e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
            e.mem.set_u32(0x0101_5f5c, LOWEST);
            words(e, 0x011a_9424, &[0x7f7f_ffff; 3]);
            words(e, 0x011f_4208, &[ONE, 0, 0, 0]);
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn path_interp_get_viewer_strings() {
    // The size, the capacity and the step of the string array.
    Diff::new(entry!(
        0x00a3_f4d0,
        path_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[1, 4]),
    ])
    .setup(|e, c| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(0x011f_3e48, 0x0444_0000);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| ret(a[0] | 1));
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(0x0300_0000, text);
            Ret::default()
        });
        let this = interpolator(e);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        e.map(0x0300_0000, 0x1000);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn path_interp_create_clone() {
    // Whether the allocation succeeds; whether the source has lengths.
    Diff::new(entry!(
        0x00a3_f520,
        path_interp::create_clone(Ptr, Ptr) -> Ptr
    ))
    .translation_calls_plainly(&[0x00a3_f060, 0x00a3_f2f0])
    .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1])])
    // A failed allocation leaves a null destination, which the copy writes through: the exe stops
    // there, the same on both sides.
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        stand_ins(e);
        counting(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(4))));
        e.register(0x00ec_44d0, |_, _| Ret::default());
        e.register(0x00a3_e9a0, |e, a| {
            ret_f(f64::from(f32::from_bits(e.mem.u32(a[0] + 0x24))))
        });
        e.register(VT_FN + 0x48, |e, _| ret(e.mem.alloc(0x18)));
        let succeeds = c.word(0);
        e.register_double(0x00aa_13e0, move |e, a| {
            if succeeds != 0 {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.map(0x011a_9000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        e.mem.set_u32(0x0101_5f5c, LOWEST);
        words(e, 0x011a_9424, &[0x7f7f_ffff; 3]);
        words(e, 0x011f_4208, &[ONE, 0, 0, 0]);
        let this = object(e, 0x5c, &[0; 22]);
        let data = key_data(e, 2, 1, 0x8000, 8);
        let vt = vtable(e);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(this + 0x18, data);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x20, 0x4000);
        }
        e.mem.set_u32(this + 0x24, c.word(1));
        vec![this, 0x5555]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}
