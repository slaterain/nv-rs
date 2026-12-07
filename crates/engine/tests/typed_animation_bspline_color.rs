//! Differential tests of `NiBSplineColorInterpolator`
//! (`engine_typed::animation::bspline_color`): the channel queries, the control handle, the
//! member copy, the constructor, the deleting destructor, the update, the factory and clone, the
//! binary load and save, the equality and the viewer strings, each against its translation at the
//! same exe address.
//!
//! The world: the class's RTTI record, a vtable whose control-point-count slot is a stand-in
//! answering the object's word, and a stand-in for each callee the translation reaches by address
//! (the base-class methods, the color's binary and inequality functions, the allocator and sized
//! delete, the stream's reader and writer, `NiGetViewerString` and the viewer-string array).
//! `Update` evaluates its curve in place through the compact B-spline family, so its test names
//! the animation family, ignores the callees that family does in place, and builds real spline and
//! basis data. Every comparison runs under both x87 control words (the animation family is
//! `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{bspline_color, ANIMATION};

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const NAN: u32 = 0x7fc0_0000;

/// The class's RTTI record and the name `"m_kColorACPHandle"`.
const RTTI: u32 = 0x011f_402c;
const CLASS_NAME: u32 = 0x0109_bbbb;
const NAME_HANDLE: u32 = 0x0109_9e3c;
/// The stand-in vtable (its control-point-count slot +0xE0) and the stand-in function.
const VT: u32 = 0x0200_0000;
const POINTS: u32 = 0x00ff_1000;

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

/// A 0x34-byte object's words from `base` (distinct per index).
fn pattern(base: u32) -> [u32; 13] {
    core::array::from_fn(|i| base.wrapping_mul(0x0101_0101).wrapping_add(i as u32))
}

/// The exe's data these read: the basis's float and double weights, `SSE2_AVAILABLE` for the
/// `_ftol2_sse` the basis reaches, and the class's RTTI record.
fn world(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x0106_c000,
        0x0109_9000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    e.mem.set_u32(0x0106_c2e0, 0x3eaa_aaab);
    e.mem.set_u64(
        0x0109_9ee0,
        f64::from(f32::from_bits(0x3eaa_aaab)).to_bits(),
    );
    e.mem.set_u32(0x0127_0a6c, 1);
    e.mem.set_u32(RTTI, CLASS_NAME);
}

/// A vtable at [`VT`] with `slot` holding `target`.
fn vtable_with_slot(e: &mut Engine, slot: u32, target: u32) {
    let mut slots = vec![0u32; (slot / 4 + 1) as usize];
    slots[(slot / 4) as usize] = target;
    e.put_vtable(VT, &slots);
}

#[test]
fn get_channel_posed_asks_the_control_point_count_of_channel_zero() {
    // The channel (0, 1, 0x10000, 0xffff, 0xffff0000); the count the slot answers.
    Diff::new(entry!(
        0x00a5_0610,
        bspline_color::get_channel_posed(Ptr, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 0x1_0000, 0xffff, 0xffff_0000]),
        Input::Of(&[0, 1, 8]),
    ])
    .setup(|e, c| {
        world(e);
        vtable_with_slot(e, 0xe0, POINTS);
        e.register(POINTS, |e, a| ret(e.mem.u32(a[0] + 0x30)));
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        e.mem.set_u32(this, VT);
        e.mem.set_u32(this + 0x30, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_degree_answers_three_for_channel_zero() {
    Diff::new(entry!(
        0x00a5_0a40,
        bspline_color::get_degree(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 0x1_0000, 0xffff, 0xffff_0000]),
    ])
    .run()
    .assert_same();
}

#[test]
fn register_streamables_answers_the_base() {
    // The object and the stream (unread by the double); the base's answer.
    Diff::new(entry!(
        0x00a5_0b10,
        bspline_color::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        let answer = c.word(2);
        e.register_double(0x00a5_7e50, move |_, _| ret(answer));
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_dimension_answers_four_for_channel_zero() {
    Diff::new(entry!(
        0x00a5_1a00,
        bspline_color::get_dimension(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 0x1_0000, 0xffff, 0xffff_0000]),
    ])
    .run()
    .assert_same();
}

#[test]
fn get_control_handle_reads_it_for_channel_zero() {
    Diff::new(entry!(
        0x00a5_1a20,
        bspline_color::get_control_handle(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0x1_0000, 0xffff])])
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        e.mem.set_u32(this + 0x2c, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_control_handle_stores_it_for_channel_zero() {
    Diff::new(entry!(
        0x00a5_1a40,
        bspline_color::set_control_handle(Ptr, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 0x1_0000])])
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_the_color_and_handle_after_the_base() {
    // The source and destination words; the cloning word. The base double wrecks the destination's
    // five words, which the copy must put back.
    Diff::new(entry!(
        0x00a5_1a60,
        bspline_color::copy_members(Ptr, Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(0x00a5_7fd0, |e, a| {
            for i in 0..5 {
                e.mem.set_u32(a[1] + 0x1c + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        let this = block(e, 0x34, &pattern(c.word(0)));
        let dest = block(e, 0x34, &pattern(c.word(1)));
        vec![this, dest, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_sets_the_vtable_color_and_handle() {
    // The data, the handle and the basis data; the base double wrecks the object first.
    Diff::new(entry!(
        0x00a5_1ab0,
        bspline_color::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0x4000]),
        Input::Of(&[0, 9, 0xffff, 0x1234_5678]),
        Input::Of(&[0, 0x5000]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00a5_7f20, |e, a| {
            for i in 0..13 {
                e.mem.set_u32(a[0] + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_deleting_destructor_deletes_only_on_bit_0() {
    // The flags: only bit 0 asks for the delete.
    Diff::new(entry!(
        0x00a5_1af0,
        bspline_color::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.register(0x00a5_7f80, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, 0xdead_beef);
            Ret::default()
        });
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// Times, end times, last times, basis counts and color/point words for the update.
const TIMES: &[u32] = &[0, HALF, ONE, 0x4000_0000, 0x40a0_0000, NAN];
const ENDS: &[u32] = &[0x4080_0000, 0x3f80_0000, 0];
const LASTS: &[u32] = &[ONE, 0, HALF];
const QUANTITIES: &[u32] = &[7, 9, 12];
const COLOR: &[u32] = &[0x3f80_0000, 0xbf80_0000, 0x7fc0_0000, 0x1234_5678];
const POINT_WORDS: &[u32] = &[
    0x3f80_0000,
    0x3f00_0000,
    0xbf80_0000,
    0x3eaa_aaab,
    0,
    0x3f80_0001,
];

/// A spline data (`NiBSplineData`, 0x18 bytes) whose control points cycle the case's point words.
fn spline_data(e: &mut Engine, case: &Case) -> u32 {
    let points = e.mem.alloc(4 * 80);
    let compact = e.mem.alloc(2 * 80);
    for k in 0..80u32 {
        e.mem
            .set_u32(points + 4 * k, case.word(6 + (k as usize % 4)));
        e.mem.set_u16(
            compact + 2 * k,
            (0x1234u32.wrapping_mul(k + 1) & 0xffff) as u16,
        );
    }
    block(e, 0x18, &[0x0109_9e54, 1, points, compact, 80, 80])
}

/// A basis data (`NiBSplineBasisData`, 0x28 bytes): the basis at +8 with `quantity` points and a
/// last time no case has, so the basis is always computed.
fn basis_data(e: &mut Engine, quantity: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    words(e, d, &[0x0109_9e54, 1]);
    words(
        e,
        d + 8,
        &[
            quantity,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            0x5555_5555,
            0x7777_7777,
            1,
            4,
        ],
    );
    d
}

#[test]
fn update_evaluates_the_curve() {
    // The time; the handle valid or not; the end time; the last time; the basis count; a color
    // seed; four point words.
    Diff::new(entry!(
        0x00a5_1b10,
        bspline_color::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .ignore_calls(&[0x00a5_1e80, 0x00a6_2660])
    .goes_by_address(&[0x00ec_62c0])
    .inputs(&[
        Input::Of(TIMES),
        Input::Of(&[0, 1]),
        Input::Of(ENDS),
        Input::Of(LASTS),
        Input::Of(QUANTITIES),
        Input::Of(COLOR),
        Input::Of(POINT_WORDS),
        Input::Of(POINT_WORDS),
        Input::Of(POINT_WORDS),
        Input::Of(POINT_WORDS),
    ])
    .max_cases(400)
    .setup(|e, c| {
        world(e);
        let data = spline_data(e, c);
        let bd = basis_data(e, c.word(4));
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        e.mem.set_u32(this + 8, c.word(3));
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 0x10, c.word(2));
        e.mem.set_u32(this + 0x14, data);
        e.mem.set_u32(this + 0x18, bd);
        let seed = c.word(5);
        for i in 0..4 {
            e.mem
                .set_u32(this + 0x1c + 4 * i, seed ^ i.wrapping_mul(0x0101_0101));
        }
        e.mem
            .set_u32(this + 0x2c, if c.word(1) == 0 { 0xffff } else { 2 });
        let color = block(e, 0x10, &[0x6666_6666; 4]);
        vec![this, c.word(0), 0x1234, color]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_color_and_handle() {
    // The allocator's answer (a block, or null); the cloning word; the source color.
    Diff::new(entry!(
        0x00a5_1bf0,
        bspline_color::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Of(COLOR)])
    .setup(|e, c| {
        world(e);
        // A failed allocation writes to the null page, as the exe does.
        e.map(0, 0x1000);
        let success = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7f20, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(0x00a5_7fd0, |e, a| {
            for i in 0..5 {
                e.mem.set_u32(a[1] + 0x1c + 4 * i, 0xdead_beef);
            }
            Ret::default()
        });
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        for i in 0..4 {
            e.mem
                .set_u32(this + 0x1c + 4 * i, c.word(2).wrapping_add(i));
        }
        e.mem.set_u32(this + 0x2c, c.word(2) ^ 0xffff);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_a_new_interpolator() {
    // The allocator's answer: a block, or null.
    Diff::new(entry!(
        0x00a5_1c60,
        bspline_color::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let success = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if success {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(0x00a5_7f20, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_handle_through_the_writer() {
    // The writer's byte count (wrapping) and the write's answer.
    const WRITE: u32 = 0x0300_0200;
    Diff::new(entry!(0x00a5_1ca0, bspline_color::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 0x10, 0xffff_fff0]),
            Input::Of(&[0, 4, 0xffff_ffff]),
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x00a5_8160, |_, _| Ret::default());
            e.register(0x00a6_98a0, |_, _| Ret::default());
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer + 4, c.word(0));
            e.mem.set_u32(writer + 0xc, WRITE);
            let stream = e.mem.alloc(0x254);
            e.mem.set_u32(stream + 0x250, writer);
            let this = block(e, 0x34, &[0x5555_5555; 13]);
            let answer = c.word(1);
            e.register_double(WRITE, move |e, a| {
                assert_eq!((a[0], a[1], a[2], a[4]), (writer, this + 0x2c, 4, 1));
                assert_eq!(e.mem.u32(a[3]), 4);
                ret(answer)
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn is_equal_compares_base_color_and_handle() {
    // The base's answer; the color inequality's answer; the two handles.
    Diff::new(entry!(
        0x00a5_1cf0,
        bspline_color::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 3]),
        Input::Of(&[0, 3, 4]),
    ])
    .setup(|e, c| {
        world(e);
        let base = c.word(0);
        let color = c.word(1);
        e.register_double(0x00a5_7e90, move |_, _| ret(base));
        e.register_double(0x004a_4c90, move |_, _| ret(color));
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        let other = block(e, 0x34, &[0x6666_6666; 13]);
        e.mem.set_u32(this + 0x2c, c.word(2));
        e.mem.set_u32(other + 0x2c, c.word(3));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_handle_through_the_reader() {
    // The reader's byte count (wrapping) and the read's answer.
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(0x00a5_1d30, bspline_color::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 0x10, 0xffff_fff0]),
            Input::Of(&[0, 4, 0xffff_ffff]),
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x00a5_8080, |_, _| Ret::default());
            e.register(0x00a6_9800, |_, _| Ret::default());
            let reader = e.mem.alloc(0x10);
            e.mem.set_u32(reader + 4, c.word(0));
            e.mem.set_u32(reader + 8, READ);
            let stream = e.mem.alloc(0x250);
            e.mem.set_u32(stream + 0x24c, reader);
            let this = block(e, 0x34, &[0x5555_5555; 13]);
            let answer = c.word(1);
            e.register_double(READ, move |e, a| {
                assert_eq!((a[0], a[1], a[2], a[4]), (reader, this + 0x2c, 4, 1));
                assert_eq!(e.mem.u32(a[3]), 4);
                e.mem.set_u32(a[1], 0x7777_0000u32.wrapping_add(answer));
                ret(answer)
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name_and_handle() {
    // The array's capacity, size and growth step; the handle.
    Diff::new(entry!(
        0x00a5_1d80,
        bspline_color::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00a5_8200, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| {
            assert_eq!(a[0], CLASS_NAME);
            ret(0x51)
        });
        e.register(0x00a7_d510, |_, a| {
            assert_eq!(a[0], NAME_HANDLE);
            ret(0x52)
        });
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = block(e, 0x34, &[0x5555_5555; 13]);
        e.mem.set_u32(this + 0x2c, c.word(3));
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
