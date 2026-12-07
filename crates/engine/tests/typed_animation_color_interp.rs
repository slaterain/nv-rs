//! The differential tests of the color interpolator (`engine_typed::animation::color_interp`)
//! against its translation: the key getters, the channel posed test, the pose color setter, the
//! time range, the binary methods, the constructors, the collapse, the sequence interpolator, the
//! update, the member copy, the factory, the equality, the clone, the viewer strings and the
//! destructor.
//!
//! The world: the exe's constants the interpolator reads (the invalid color, the class RTTI and
//! the member names), a reference-counted data object whose vtable slots answer the register,
//! equality and delete calls, a stream with its save-link slot, and doubles of the base-class
//! methods and the allocator it calls by address.
//!
//! The interpolator only moves floats through the x87 (a quieting copy), so every comparison runs
//! bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{color_interp, ANIMATION};

const INVALID_COLOR: u32 = 0x011a_9430;
const RTTI: u32 = 0x011f_3730;

const LAST_TIME: u32 = 8;
const COLOR_VALUE: u32 = 0xc;
const COLOR_DATA: u32 = 0x1c;
const LAST_INDEX: u32 = 0x20;
const DATA_NUM_KEYS: u32 = 8;
const DATA_KEYS: u32 = 0xc;
const DATA_KEY_TYPE: u32 = 0x10;
const DATA_KEY_SIZE: u32 = 0x14;
const OBJECT_SIZE: u32 = 0x24;

/// The data object's and the stream's vtables, and the slots the code calls: an object's delete
/// (4), the data's register streamables (+0x54) and equality (+0x5c), the stream's save link id
/// (+0x30).
const DATA_VTABLE: u32 = 0x0002_0000;
const STREAM_VTABLE: u32 = 0x0002_1000;
const DELETE_SLOT: u32 = 0x0001_0010;
const REGISTER_SLOT: u32 = 0x0001_0030;
const EQUAL_SLOT: u32 = 0x0001_0034;
const LINK_SLOT: u32 = 0x0001_0050;

/// `-FLT_MAX` (the invalid marker), a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
const FLOATS: [u32; 5] = [0x3f80_0000, 0x3f00_0000, LOWEST, NAN, SNAN];

const INVALID: [u32; 4] = [LOWEST; 4];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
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

/// A reference-counted object (count at +4) whose vtable's delete slot is a no-op.
fn counted(e: &mut Engine, references: u32) -> u32 {
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, DATA_VTABLE);
    e.mem.set_u32(object + 4, references);
    object
}

/// An interpolator block, filled with a byte no case can mistake for a stored field (its color
/// data pointer cleared, as a constructor leaves it).
fn interpolator(e: &mut Engine) -> u32 {
    let this = block(e, OBJECT_SIZE, &[0xcdcd_cdcd; 9]);
    e.mem.set_u32(this + COLOR_DATA, 0);
    this
}

/// The exe's constants and the stand-ins every test may reach: the interlocked count changes, the
/// delete, register, equality and link slots, and the two vtables.
fn world(e: &mut Engine) {
    for page in [0x0109_6000, 0x011a_9000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    words(e, INVALID_COLOR, &INVALID);
    e.mem.set_u32(RTTI, 0x0109_5151);
    e.register_double(0x00fd_f1c0, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register_double(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register(DELETE_SLOT, |_, _| Ret::default());
    e.register(REGISTER_SLOT, |_, _| Ret::default());
    e.register(EQUAL_SLOT, |_, _| Ret::default());
    e.register(LINK_SLOT, |_, _| Ret::default());
    let mut slots = vec![0u32; 0x60 / 4];
    slots[1] = DELETE_SLOT;
    slots[0x54 / 4] = REGISTER_SLOT;
    slots[0x5c / 4] = EQUAL_SLOT;
    e.put_vtable(DATA_VTABLE, &slots);
    let mut stream = vec![0u32; 0x34 / 4];
    stream[0x30 / 4] = LINK_SLOT;
    e.put_vtable(STREAM_VTABLE, &stream);
}

#[test]
fn color_interp_get_key_content() {
    // The channel word (not read).
    Diff::new(entry!(
        0x00a3_bbf0,
        color_interp::get_key_content(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| vec![e.mem.alloc(OBJECT_SIZE), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_key_count() {
    // Data or none; the channel word (not read).
    Diff::new(entry!(
        0x00a3_bc00,
        color_interp::get_key_count(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        let data = e.mem.alloc(0x18);
        e.mem.set_u32(data + DATA_NUM_KEYS, 7);
        let this = e.mem.alloc(OBJECT_SIZE);
        if case.word(0) == 1 {
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_key_type() {
    // Data or none; the channel word (not read).
    Diff::new(entry!(
        0x00a3_bc10,
        color_interp::get_key_type(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        let data = e.mem.alloc(0x18);
        e.mem.set_u32(data + DATA_KEY_TYPE, 0x1234_5678);
        let this = e.mem.alloc(OBJECT_SIZE);
        if case.word(0) == 1 {
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_key_stride() {
    // Data or none; the channel word (not read).
    Diff::new(entry!(
        0x00a3_bc20,
        color_interp::get_key_stride(Ptr, u32) -> u8
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        let data = e.mem.alloc(0x18);
        e.mem.set_u8(data + DATA_KEY_SIZE, 0x14);
        let this = e.mem.alloc(OBJECT_SIZE);
        if case.word(0) == 1 {
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_key_array() {
    // Data or none; the channel word (not read).
    Diff::new(entry!(
        0x00a4_87f0,
        color_interp::get_key_array(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        let data = e.mem.alloc(0x18);
        e.mem.set_u32(data + DATA_KEYS, 0x5000);
        let this = e.mem.alloc(OBJECT_SIZE);
        if case.word(0) == 1 {
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_channel_posed() {
    // Data or none; the color equal to the invalid one or not; the channel word.
    Diff::new(entry!(
        0x00a3_bc40,
        color_interp::get_channel_posed(Ptr, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x004a_4cc0, |e, a| {
            let equal = (0..4).all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i));
            ret(u32::from(equal))
        });
        let this = interpolator(e);
        if case.word(0) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        let color = if case.word(1) == 1 {
            INVALID
        } else {
            [0x3f80_0000; 4]
        };
        words(e, this + COLOR_VALUE, &color);
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_set_pose_color() {
    // Data or none; the four color words.
    Diff::new(entry!(
        0x00a3_bc60,
        color_interp::set_pose_color(Ptr, u32, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, SNAN, 0xffff_ffff]),
        Input::Of(&[0, 1, SNAN, 0xffff_ffff]),
        Input::Of(&[0, 1, SNAN, 0xffff_ffff]),
        Input::Of(&[0, 1, SNAN, 0xffff_ffff]),
    ])
    .max_cases(64)
    .setup(|e, case| {
        world(e);
        let this = interpolator(e);
        if case.word(0) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_guarantee_time_range() {
    // Data or none; start; end.
    Diff::new(entry!(
        0x00a3_bcb0,
        color_interp::guarantee_time_range(Ptr, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
    .max_cases(128)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_d0e0, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(0) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_save_binary() {
    // Data or none.
    Diff::new(entry!(0x00a3_bce0, color_interp::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a7_24d0, |_, _| Ret::default());
            e.register(0x00a6_98a0, |_, _| Ret::default());
            let this = interpolator(e);
            if case.word(0) == 1 {
                let data = counted(e, 1);
                e.mem.set_u32(this + COLOR_DATA, data);
            }
            let stream = e.mem.alloc(0x34);
            e.mem.set_u32(stream, STREAM_VTABLE);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn color_interp_construct() {
    // Data or none.
    Diff::new(entry!(
        0x00a3_bd10,
        color_interp::construct(Ptr, Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = interpolator(e);
        let data = if case.word(0) == 1 { counted(e, 1) } else { 0 };
        vec![this, data]
    })
    .run()
    .assert_same();
}

const COLOR_WORDS: [u32; 4] = [0, 1, SNAN, 0xffff_ffff];

#[test]
fn color_interp_construct_with_color() {
    // The four color words.
    Diff::new(entry!(
        0x00a3_bd80,
        color_interp::construct_with_color(Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
        Input::Of(&COLOR_WORDS),
    ])
    .max_cases(64)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = interpolator(e);
        vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_collapse() {
    // Data or none; the key count; the key type; the key size; a later key differs or not.
    Diff::new(entry!(0x00a3_bdc0, color_interp::collapse(Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 5, 2, 9]),
            Input::Of(&[2, 4]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(0x004a_4c90, |e, a| {
                let differs = (0..4).any(|i| e.mem.u32(a[0] + 4 * i) != e.mem.u32(a[1] + 4 * i));
                ret(u32::from(differs))
            });
            let (count, key_type, key_size, differs) =
                (case.word(1), case.word(2), case.word(3), case.word(4));
            let this = interpolator(e);
            words(e, this + COLOR_VALUE, &[9; 4]);
            if case.word(0) == 1 {
                let data = counted(e, 1);
                e.mem.set_u32(data + DATA_NUM_KEYS, count);
                e.mem.set_u32(data + DATA_KEY_TYPE, key_type);
                e.mem
                    .set_u8(data + DATA_KEY_SIZE, u8::try_from(key_size).unwrap());
                let keys = e.mem.alloc(count * key_size + 0x20);
                for i in 0..count {
                    let color = if i > 0 && differs == 1 {
                        [0u32; 4]
                    } else {
                        [1, 2, 3, 4]
                    };
                    words(e, keys + 4 + key_size * i, &color);
                }
                e.mem.set_u32(data + DATA_KEYS, keys);
                e.mem.set_u32(this + COLOR_DATA, data);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn color_interp_get_sequence_interpolator() {
    // Data or none; the sequence data answered or not; the copy's old data (none, another, the
    // same); start; end.
    Diff::new(entry!(
        0x00a3_bef0,
        color_interp::get_sequence_interpolator(Ptr, f32, f32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
    ])
    .setup(|e, case| {
        world(e);
        let copy = interpolator(e);
        let old = counted(e, 1);
        let new = counted(e, 1);
        let at_copy = match case.word(2) {
            0 => 0,
            1 => old,
            _ => new,
        };
        e.mem.set_u32(copy + COLOR_DATA, at_copy);
        e.mem.set_u32(copy + LAST_INDEX, 9);
        let answer = case.word(1);
        e.register_double(0x00a3_d270, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            if answer == 1 {
                e.mem.set_u32(a[3], new);
            }
            Ret::default()
        });
        e.register_double(0x00a5_7050, move |_, _| ret(copy));
        let this = interpolator(e);
        if case.word(0) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_update() {
    // The time equals the last time or not; data or none; keys or none; the color equals the
    // invalid one or not; the time.
    Diff::new(entry!(
        0x00a3_bfb0,
        color_interp::update(Ptr, f32, Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::F32,
    ])
    .max_cases(256)
    .setup(|e, case| {
        world(e);
        e.register(0x004a_4cc0, |e, a| {
            let equal = (0..4).all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i));
            ret(u32::from(equal))
        });
        let time = case.f32(4);
        let this = interpolator(e);
        let last = if case.word(0) == 1 {
            time.to_bits()
        } else {
            0x4048_f5c3
        };
        e.mem.set_u32(this + LAST_TIME, last);
        let color = if case.word(3) == 1 {
            INVALID
        } else {
            [0x3f00_0000; 4]
        };
        words(e, this + COLOR_VALUE, &color);
        if case.word(1) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(data + DATA_NUM_KEYS, case.word(2));
            e.mem.set_u32(data + DATA_KEYS, 0x7000);
            e.mem.set_u32(data + DATA_KEY_TYPE, 2);
            e.mem.set_u8(data + DATA_KEY_SIZE, 0x14);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        e.register_double(0x00a2_96c0, |e, a| {
            words(
                e,
                a[0],
                &[0x3dcc_cccd, 0x3e4c_cccd, 0x3e99_999a, 0x3ecc_cccd],
            );
            ret(a[0])
        });
        let value = block(e, 0x10, &[0xdead_beef; 4]);
        vec![this, time.to_bits(), 0, value]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_copy_members() {
    // Source data or none; the destination's data (none, another, the same); the last index;
    // cloning.
    Diff::new(entry!(
        0x00a3_c0a0,
        color_interp::copy_members(Ptr, Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 7]),
        Input::Of(&[0, 0x900]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let source = interpolator(e);
        words(e, source + COLOR_VALUE, &[1, 2, SNAN, 4]);
        let data = counted(e, 1);
        e.mem.set_u32(
            source + COLOR_DATA,
            if case.word(0) == 1 { data } else { 0 },
        );
        e.mem.set_u32(source + LAST_INDEX, case.word(2));
        let destination = interpolator(e);
        let old = counted(e, 1);
        let at_destination = match case.word(1) {
            0 => 0,
            1 => old,
            _ => data,
        };
        e.mem.set_u32(destination + COLOR_DATA, at_destination);
        vec![source, destination, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_create() {
    // The allocation succeeds or not.
    Diff::new(entry!(0x00a3_c130, color_interp::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let object = interpolator(e);
            let ok = case.word(0);
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], OBJECT_SIZE);
                ret(if ok == 1 { object } else { 0 })
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn color_interp_is_equal() {
    // The base answer; the colors equal or not; data on this and the other; the data's own
    // answer.
    Diff::new(entry!(0x00a3_c190, color_interp::is_equal(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let base = case.word(0);
            e.register_double(0x00c8_5800, move |_, _| ret(base));
            e.register(0x004a_4c90, |e, a| {
                let differs = (0..4).any(|i| e.mem.u32(a[0] + 4 * i) != e.mem.u32(a[1] + 4 * i));
                ret(u32::from(differs))
            });
            let answer = case.word(3);
            e.register_double(EQUAL_SLOT, move |_, _| ret(answer));
            let data = counted(e, 1);
            let other_data = counted(e, 1);
            let this = interpolator(e);
            let other = interpolator(e);
            words(e, this + COLOR_VALUE, &[0; 4]);
            let color = if case.word(1) == 1 {
                [1, 0, 0, 0]
            } else {
                [0; 4]
            };
            words(e, other + COLOR_VALUE, &color);
            if case.word(2) & 1 != 0 {
                e.mem.set_u32(this + COLOR_DATA, data);
            }
            if case.word(2) & 2 != 0 {
                e.mem.set_u32(other + COLOR_DATA, other_data);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn color_interp_create_clone() {
    // The allocation succeeds or not; source data or none; the source color word; the last
    // index; cloning.
    Diff::new(entry!(
        0x00a3_c1f0,
        color_interp::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, SNAN, 0xffff_ffff]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 0x900]),
    ])
    .max_cases(64)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        // A failed allocation copies into address 0, as the exe does: map it.
        e.map(0, 0x1000);
        let object = interpolator(e);
        let ok = case.word(0);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], OBJECT_SIZE);
            ret(if ok == 1 { object } else { 0 })
        });
        let source = interpolator(e);
        words(e, source + COLOR_VALUE, &[case.word(2); 4]);
        let data = counted(e, 1);
        e.mem.set_u32(
            source + COLOR_DATA,
            if case.word(1) == 1 { data } else { 0 },
        );
        e.mem.set_u32(source + LAST_INDEX, case.word(3));
        vec![source, case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_get_viewer_strings() {
    // The strings array's capacity, size and grow step; data or none.
    Diff::new(entry!(
        0x00a3_c270,
        color_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 4, 0xffff]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a6_9720, |_, _| ret(0xa2));
        e.register(0x00a7_d5a0, |_, _| ret(0xa3));
        e.register_double(0x0096_ad30, |e, a| {
            e.mem
                .set_u16(a[0] + 8, u16::try_from(a[1]).unwrap_or(u16::MAX));
            Ret::default()
        });
        e.register_double(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            Ret::default()
        });
        let this = interpolator(e);
        if case.word(3) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 8, u16::try_from(case.word(0)).unwrap());
        e.mem
            .set_u16(strings + 0xa, u16::try_from(case.word(1)).unwrap());
        e.mem
            .set_u16(strings + 0xe, u16::try_from(case.word(2)).unwrap());
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_register_streamables() {
    // The base answer; data or none; the stream.
    Diff::new(entry!(
        0x00a4_89f0,
        color_interp::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x700, 0x800]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(0x00aa_0ad0, move |_, _| ret(answer));
        let this = interpolator(e);
        if case.word(1) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_scalar_deleting_destructor() {
    // Data or none; the flags.
    Diff::new(entry!(
        0x00a4_8dd0,
        color_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca30, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = interpolator(e);
        if case.word(0) == 1 {
            let data = counted(e, 1);
            e.mem.set_u32(this + COLOR_DATA, data);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}
