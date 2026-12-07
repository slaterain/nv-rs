//! Differential tests of `NiBSplineInterpolator`
//! (`engine_typed::animation::bspline_interpolator`): the active time range, the allocated size
//! and control point count, the base registration, the equality, the constructor and
//! destructor, the member copy, the binary load and save, the deleting destructor and the viewer
//! strings, each against its translation at the same exe address.
//!
//! The world: a vtable whose slots are stand-ins answering the case's words, stand-ins for the
//! callees the translations reach by address (the base-class methods, the stream's reader and
//! writer and link ids, the reference count and the viewer-string helpers), the class's RTTI
//! record and the exe's constants these read (the default times, the unset range). The base
//! functions the animation family already holds native (the `NiInterpolator` load and the
//! key-based member copy) run for real; their own jump targets are stand-ins.
//!
//! The animation family runs on main and on the AI threads, so every comparison runs under both
//! x87 control words ([`MAIN_THREAD`], [`OTHER_THREADS`]). These functions only copy and compare
//! floats, never compute with them, so the two are expected to agree bit for bit.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::bspline_interpolator::NiBSplineInterpolator;
use engine_typed::animation::{bspline_interpolator, ANIMATION};

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
/// `-FLT_MAX`; a quiet and a signalling NaN; minus zero.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
const MINUS_ZERO: u32 = 0x8000_0000;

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

/// A vtable at `at` with each `(slot, target)` set (every other slot 0).
fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
    let size = slots
        .iter()
        .map(|(slot, _)| slot / 4 + 1)
        .max()
        .unwrap_or(1);
    let mut words = vec![0u32; size as usize];
    for (slot, target) in slots {
        words[(slot / 4) as usize] = *target;
    }
    e.put_vtable(at, &words);
}

/// The exe's constants the active time range reads: the doubles `FLT_MAX` and `-FLT_MAX`.
fn unset_range(e: &mut Engine) {
    e.map(0x0102_3000, 0x1000);
    e.map(0x0102_4000, 0x1000);
    e.mem.set_u64(0x0102_31b0, f64::from(f32::MAX).to_bits());
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
}

#[test]
fn active_time_range_zeroes_only_the_unset_range() {
    // The begin and end words (the unset range, NaNs, ordinary times); the object's start and end.
    Diff::new(entry!(
        0x00a57d60,
        bspline_interpolator::get_active_time_range(Ptr<NiBSplineInterpolator>, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x7f7f_ffff, 0xff7f_ffff, 0, NAN, ONE, SNAN]),
        Input::Of(&[0xff7f_ffff, 0x7f7f_ffff, 0, NAN, TWO, MINUS_ZERO]),
        Input::Of(&[ONE, TWO, NAN]),
        Input::Of(&[HALF, ONE]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        unset_range(e);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_u32(this + 0xc, c.word(2));
        e.mem.set_u32(this + 0x10, c.word(3));
        let range = block(e, 8, &[c.word(0), c.word(1)]);
        vec![this, range, range + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn allocated_size_is_the_dimension_times_the_points_times_the_point_size() {
    // The channel; whether the control points are compressed; the dimension; the point count.
    const VT: u32 = 0x0200_0000;
    const COMPRESSED: u32 = 0x0300_0001;
    const DIMENSION: u32 = 0x0300_0002;
    const POINTS: u32 = 0x0300_0003;
    Diff::new(entry!(
        0x00a57da0,
        bspline_interpolator::get_allocated_size(Ptr<NiBSplineInterpolator>, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Flag,
        Input::Of(&[0, 1, 3, 0x8000_0000]),
        Input::Of(&[0, 2, 5, 0xffff_ffff]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let compressed = c.word(1);
        let dimension = c.word(2);
        let count = c.word(3);
        e.register_double(COMPRESSED, move |_, _| ret(compressed));
        e.register_double(DIMENSION, move |_, _| ret(dimension));
        e.register_double(POINTS, move |_, _| ret(count));
        vtable(
            e,
            VT,
            &[(0xf0, COMPRESSED), (0xe4, DIMENSION), (0xe0, POINTS)],
        );
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_u32(this, VT);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn control_point_count_comes_from_the_basis() {
    // The channel (16-bit compare); the channel count; data present; basis data present; the
    // handle (0xFFFF means none).
    const VT: u32 = 0x0200_0000;
    const CHANNELS: u32 = 0x0300_0001;
    const HANDLE: u32 = 0x0300_0002;
    Diff::new(entry!(
        0x00a57e00,
        bspline_interpolator::get_control_point_count(Ptr<NiBSplineInterpolator>, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x1_0000, 0xffff, 0xffff_0000]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0xffff, 5]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        // A null basis data is read at address 8, as the exe would: the page is mapped so both
        // sides read the same word instead of stopping.
        e.map(0, 0x1000);
        e.mem.set_u32(8, 0x7777_7777);
        let channels = c.word(1);
        let handle = c.word(4);
        e.register_double(CHANNELS, move |_, _| ret(channels));
        e.register_double(HANDLE, move |_, _| ret(handle));
        vtable(e, VT, &[(0xdc, CHANNELS), (0xf8, HANDLE)]);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_u32(this, VT);
        e.mem
            .set_u32(this + 0x14, if c.word(2) != 0 { 0x4000 } else { 0 });
        let basis_data = block(e, 0x10, &[0x2222_2222, 0x3333_3333, 12, 0x4444_4444]);
        e.mem
            .set_u32(this + 0x18, if c.word(3) != 0 { basis_data } else { 0 });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_registers_both_children() {
    // The stream; the base's answer; data present; basis data present.
    const VT: u32 = 0x0200_0000;
    const BASE: u32 = 0x00a8_1fe0;
    const CHILD: u32 = 0x0300_0002;
    Diff::new(entry!(
        0x00a57e50,
        bspline_interpolator::register_streamables(Ptr<NiBSplineInterpolator>, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let answer = c.word(1);
        e.register_double(BASE, move |_, _| ret(answer));
        e.register(CHILD, |_, a| ret(a[1]));
        vtable(e, VT, &[(0x54, CHILD)]);
        let data = block(e, 8, &[VT, 0x1111_1111]);
        let basis_data = block(e, 8, &[VT, 0x2222_2222]);
        let this = block(e, 0x1c, &[0x3333_3333; 7]);
        e.mem
            .set_u32(this + 0x14, if c.word(2) != 0 { data } else { 0 });
        e.mem
            .set_u32(this + 0x18, if c.word(3) != 0 { basis_data } else { 0 });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_the_times_then_the_children() {
    // The base's answer; the start and end times of both; data and basis data present on each;
    // the children's answer.
    const VT: u32 = 0x0200_0000;
    const BASE: u32 = 0x00ba_87d0;
    const CHILD: u32 = 0x0300_0002;
    Diff::new(entry!(
        0x00a57e90,
        bspline_interpolator::is_equal(
            Ptr<NiBSplineInterpolator>,
            Ptr<NiBSplineInterpolator>,
        ) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[ONE, TWO, NAN, SNAN, MINUS_ZERO]),
        Input::Of(&[ONE, HALF, NAN, SNAN]),
        Input::Of(&[ONE, TWO, NAN]),
        Input::Of(&[ONE, HALF, NAN]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        let base = c.word(0);
        let child = c.word(9);
        e.register_double(BASE, move |_, _| ret(base));
        e.register_double(CHILD, move |_, _| ret(child));
        vtable(e, VT, &[(0x5c, CHILD)]);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        let other = block(e, 0x1c, &[0x2222_2222; 7]);
        for (object, f) in [(this, 1usize), (other, 2)] {
            e.mem.set_u32(object + 0xc, c.word(f));
            e.mem.set_u32(object + 0x10, c.word(f + 2));
        }
        let pointer = |e: &mut Engine, present: u32| {
            if present != 0 {
                block(e, 8, &[VT, 0])
            } else {
                0
            }
        };
        let this_data = pointer(e, c.word(5));
        let other_data = pointer(e, c.word(6));
        let this_basis = pointer(e, c.word(7));
        let other_basis = pointer(e, c.word(8));
        e.mem.set_u32(this + 0x14, this_data);
        e.mem.set_u32(other + 0x14, other_data);
        e.mem.set_u32(this + 0x18, this_basis);
        e.mem.set_u32(other + 0x18, other_basis);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_sets_the_times_the_vtable_and_counts_both_pointers() {
    // The default start and end floats; data and basis data given or not.
    const INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_6ff0;
    const INCREMENT: u32 = 0x00fd_f1c0;
    Diff::new(entry!(
        0x00a57f20,
        bspline_interpolator::constructor(Ptr<NiBSplineInterpolator>, u32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::Of(&[0, 0x4000]),
        Input::Of(&[0, 0x5000]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.map(0x0101_5000, 0x1000);
        e.map(0x0109_a000, 0x1000);
        e.mem.set_u32(0x0109_ae80, c.f32(0).to_bits());
        e.mem.set_u32(0x0101_5f5c, c.f32(1).to_bits());
        e.register(INTERPOLATOR_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        e.register(INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        let data = if c.word(2) != 0 {
            block(e, 8, &[0x3333_3333, 1])
        } else {
            0
        };
        let basis_data = if c.word(3) != 0 {
            block(e, 8, &[0x4444_4444, 2])
        } else {
            0
        };
        let this = block(e, 0x1c, &[0x5555_5555; 7]);
        vec![this, data, basis_data]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_both_pointers() {
    // Data present and its count; basis data present and its count.
    const VT: u32 = 0x0200_0000;
    const INTERPOLATOR_DESTRUCTOR: u32 = 0x00a5_7010;
    const DECREMENT: u32 = 0x00fd_f1c4;
    const DELETE_THIS: u32 = 0x0300_0001;
    Diff::new(entry!(
        0x00a57f80,
        bspline_interpolator::destructor(Ptr<NiBSplineInterpolator>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(INTERPOLATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        e.register(DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        vtable(e, VT, &[(4, DELETE_THIS)]);
        let data = block(e, 8, &[VT, c.word(2)]);
        let basis_data = block(e, 8, &[VT, c.word(3)]);
        let this = block(e, 0x1c, &[0x5555_5555; 7]);
        e.mem
            .set_u32(this + 0x14, if c.word(0) != 0 { data } else { 0 });
        e.mem
            .set_u32(this + 0x18, if c.word(1) != 0 { basis_data } else { 0 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_the_times_shares_the_data_and_clones_the_basis() {
    // The cloning word; source data and basis data present; the clone's old data and basis data
    // present, with their counts; the clone's answer; the source start and end times.
    const VT: u32 = 0x0200_0000;
    const BASE_JUMP: u32 = 0x00a5_d450;
    const OBJECT_CLONE: u32 = 0x00a5_d3f0;
    const INCREMENT: u32 = 0x00fd_f1c0;
    const DECREMENT: u32 = 0x00fd_f1c4;
    const DELETE_THIS: u32 = 0x0300_0001;
    Diff::new(entry!(
        0x00a57fd0,
        bspline_interpolator::copy_members(
            Ptr<NiBSplineInterpolator>,
            Ptr<NiBSplineInterpolator>,
            Ptr,
        )
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0x4000]),
        Input::Of(&[0, 0x5000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[ONE, NAN]),
        Input::Of(&[TWO, SNAN]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(BASE_JUMP, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        e.register(INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        let copy = block(e, 8, &[VT, 0]);
        let cloned = c.word(7) != 0;
        e.register_double(
            OBJECT_CLONE,
            move |_, _| {
                if cloned {
                    ret(copy)
                } else {
                    ret(0)
                }
            },
        );
        vtable(e, VT, &[(4, DELETE_THIS)]);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_u32(this + 0xc, c.word(8));
        e.mem.set_u32(this + 0x10, c.word(9));
        let data = block(e, 8, &[VT, 1]);
        let basis_data = block(e, 8, &[VT, 1]);
        e.mem
            .set_u32(this + 0x14, if c.word(1) != 0 { data } else { 0 });
        e.mem
            .set_u32(this + 0x18, if c.word(2) != 0 { basis_data } else { 0 });
        let clone = block(e, 0x1c, &[0x2222_2222; 7]);
        let old_data = block(e, 8, &[VT, c.word(5)]);
        let old_basis = block(e, 8, &[VT, c.word(6)]);
        e.mem
            .set_u32(clone + 0x14, if c.word(3) != 0 { old_data } else { 0 });
        e.mem
            .set_u32(clone + 0x18, if c.word(4) != 0 { old_basis } else { 0 });
        vec![this, clone, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_times_and_links_both_objects() {
    // The stream; the reader's answer (added to its position); the read's fill; the two linked
    // objects; the old data and basis data present, with their counts.
    const BASE_JUMP: u32 = 0x00a5_d610;
    const RESOLVE: u32 = 0x00a6_4620;
    const READ: u32 = 0x0300_0000;
    const INCREMENT: u32 = 0x00fd_f1c0;
    const DECREMENT: u32 = 0x00fd_f1c4;
    const DELETE_THIS: u32 = 0x0300_0001;
    const VT: u32 = 0x0200_0000;
    Diff::new(entry!(
        0x00a58080,
        bspline_interpolator::load_binary(Ptr<NiBSplineInterpolator>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 4, 0xffff_ffff]),
        Input::Of(&[0, 0x3f80_0000, 0x8000_0000]),
        Input::Of(&[0, 0x4000]),
        Input::Of(&[0, 0x5000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(BASE_JUMP, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        e.register(INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        let (answer, fill) = (c.word(1), c.word(2));
        e.register_double(READ, move |e, a| {
            assert_eq!(a[2], 4);
            e.mem.set_u32(a[1], fill ^ a[1]);
            ret(answer)
        });
        let first = if c.word(3) != 0 {
            block(e, 8, &[VT, 1])
        } else {
            0
        };
        let second = if c.word(4) != 0 {
            block(e, 8, &[VT, 1])
        } else {
            0
        };
        let mut linked = vec![second, first];
        e.register_double(RESOLVE, move |_, _| linked.pop().unwrap().into_ret());
        vtable(e, VT, &[(4, DELETE_THIS)]);
        let reader = block(e, 0x10, &[0, 0, READ, 0]);
        let stream = block(e, 0x250, &[0; 0x94]);
        e.mem.set_u32(stream + 0x24c, reader);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        let old_data = block(e, 8, &[VT, c.word(7)]);
        let old_basis = block(e, 8, &[VT, c.word(8)]);
        e.mem
            .set_u32(this + 0x14, if c.word(5) != 0 { old_data } else { 0 });
        e.mem
            .set_u32(this + 0x18, if c.word(6) != 0 { old_basis } else { 0 });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_times_and_links() {
    // The stream; the writer's answer (added to its position); the data and basis data.
    const BASE_SAVE: u32 = 0x00a7_24d0;
    const WRITE: u32 = 0x0300_0200;
    const LINK_ID: u32 = 0x0300_0001;
    const VT: u32 = 0x0200_0000;
    Diff::new(entry!(
        0x00a58160,
        bspline_interpolator::save_binary(Ptr<NiBSplineInterpolator>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 4, 0xffff_ffff]),
        Input::Of(&[0, 0x4000]),
        Input::Of(&[0, 0x5000]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(BASE_SAVE, |_, _| Ret::default());
        e.register(LINK_ID, |_, a| ret(a[1] ^ 0x5555_5555));
        vtable(e, VT, &[(0x30, LINK_ID)]);
        let writer = block(e, 0x10, &[0, c.word(1), 0, WRITE]);
        let stream = block(e, 0x254, &[0; 0x95]);
        e.mem.set_u32(stream, VT);
        e.mem.set_u32(stream + 0x250, writer);
        let this = block(e, 0x1c, &[0x1111_1111; 7]);
        e.mem.set_u32(this + 0x14, c.word(2));
        e.mem.set_u32(this + 0x18, c.word(3));
        e.register_double(WRITE, |e, a| {
            assert_eq!(a[2], 4);
            e.mem.u32(a[3]).into_ret()
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructor_deletes_only_on_bit_0() {
    // The flags: only bit 0 asks for the delete.
    const INTERPOLATOR_DESTRUCTOR: u32 = 0x00a5_7010;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    Diff::new(entry!(
        0x00a581e0,
        bspline_interpolator::scalar_deleting_destructor(Ptr<NiBSplineInterpolator>, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001, 0xffff_ffff])])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.register(INTERPOLATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        // No data or basis data: the destructor only stores its vtable and calls the base.
        let this = block(e, 0x1c, &[0; 7]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn viewer_strings_append_the_name_the_times_and_the_children() {
    // The array's capacity, size and growth step; data and basis data present.
    const VT: u32 = 0x0200_0000;
    const PARENT: u32 = 0x00a5_70b0;
    const NAME: u32 = 0x00a7_d330;
    const VALUE: u32 = 0x00a7_d550;
    const GROW: u32 = 0x0096_ad30;
    const SET_AT: u32 = 0x0096_ae90;
    const CHILD: u32 = 0x0300_0001;
    const CLASS_NAME: u32 = 0x0109_7777;
    Diff::new(entry!(
        0x00a58200,
        bspline_interpolator::get_viewer_strings(Ptr<NiBSplineInterpolator>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[4, 3, 0]),
        Input::Of(&[2, 3, 5]),
        Input::Of(&[5, 0, 0xffff]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[ONE, NAN, SNAN]),
        Input::Of(&[TWO, HALF, LOWEST]),
    ])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_4240, CLASS_NAME);
        e.register(PARENT, |_, _| Ret::default());
        e.register(NAME, |_, a| ret(a[0] ^ 0x1111_1111));
        e.register(VALUE, |_, a| ret(a[1]));
        e.register(GROW, |_, _| Ret::default());
        e.register(SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            Ret::default()
        });
        vtable(e, VT, &[(0x60, CHILD)]);
        e.register(CHILD, |_, a| ret(a[1]));
        let data = block(e, 8, &[VT, 0x1111_1111]);
        let basis_data = block(e, 8, &[VT, 0x2222_2222]);
        let this = block(e, 0x1c, &[0x3333_3333; 7]);
        e.mem.set_u32(this + 0xc, c.word(5));
        e.mem.set_u32(this + 0x10, c.word(6));
        e.mem
            .set_u32(this + 0x14, if c.word(3) != 0 { data } else { 0 });
        e.mem
            .set_u32(this + 0x18, if c.word(4) != 0 { basis_data } else { 0 });
        let strings = block(e, 0x10, &[0; 4]);
        e.mem.set_u16(strings + 8, c.word(0) as u16);
        e.mem.set_u16(strings + 0xa, c.word(1) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
