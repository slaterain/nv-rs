//! The differential tests of the point3 interpolator's remaining methods
//! (`engine_typed::animation::point3_interp`) against their translations: the key getters, the
//! pose value, the time range, the binary and viewer-string methods, the constructors, the
//! collapse, the sequence interpolator, the member copy, the factory, equality, the destructor and
//! the clone.
//!
//! The world: the exe's constants the interpolator reads (the "no value" point, the class RTTI and
//! the member names), reference-counted data objects whose vtable slots answer the register,
//! equality and delete calls, a stream with its link slot, and doubles of the base-class methods,
//! the point helpers and the allocator the code calls by address.
//!
//! The interpolator moves floats only through the x87 (a quieting copy), so every comparison runs
//! bit for bit under both control words (the animation family is `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::point3_interp;

/// The exe's data the interpolator reads: the "no value" point, the class RTTI and the two member
/// names.
const NO_POINT: u32 = 0x011a_9424;
const RTTI: u32 = 0x011f_3f70;
/// The data object's and the stream's vtables, and the slots the code calls: an object's delete
/// (4), the data's register streamables (+0x54) and equality (+0x5c), the stream's link (+0x30).
const DATA_VTABLE: u32 = 0x0002_0000;
const STREAM_VTABLE: u32 = 0x0002_1000;
const DELETE_SLOT: u32 = 0x0001_0010;
const REGISTER_SLOT: u32 = 0x0001_0030;
const EQUAL_SLOT: u32 = 0x0001_0034;
const LINK_SLOT: u32 = 0x0001_0050;
/// Where the viewer-string store writes its strings, inside the mapped page.
const STRINGS: u32 = 0x0109_8800;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
/// `-FLT_MAX`, the invalid marker; a quiet NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
/// Floats for the time arguments: ordinary, negative, zero, NaN (quiet and signalling), infinite.
const FLOATS: [u32; 7] = [ONE, 0xbfc0_0000, 0, NAN, 0x7f80_0001, 0x7f80_0000, LOWEST];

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

/// A reference-counted object of 0x18 bytes (count at +4) whose vtable is [`DATA_VTABLE`].
fn counted(e: &mut Engine, references: u32) -> u32 {
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, DATA_VTABLE);
    e.mem.set_u32(object + 4, references);
    object
}

/// An interpolator (0x20 bytes) whose data is `data`.
fn interpolator(e: &mut Engine, data: u32) -> u32 {
    let this = block(e, 0x20, &[0; 8]);
    e.mem.set_u32(this + 0x18, data);
    this
}

/// The exe's constants and the stand-ins every test may reach: the interlocked count changes, the
/// delete, register, equality and link slots, and the two vtables.
fn world(e: &mut Engine) {
    for page in [0x011a_9000, 0x011f_3000, 0x0109_8000] {
        e.map(page, 0x1000);
    }
    words(e, NO_POINT, &[LOWEST, TWO, 0x4048_f5c3]);
    e.mem.set_u32(RTTI, 0x0109_8000);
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
fn point3_interp_get_key_count() {
    // Data or none; the (unread) channel.
    Diff::new(entry!(0x00a4_9410, point3_interp::get_key_count(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(data + 8, 9);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_get_key_type() {
    // Data or none; the (unread) channel.
    Diff::new(entry!(0x00a4_9420, point3_interp::get_key_type(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(data + 0x10, 0x1234_5678);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_get_key_array() {
    // Data or none; the (unread) channel.
    Diff::new(entry!(0x00a4_9430, point3_interp::get_key_array(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(data + 0xc, 0x6000);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_get_key_stride() {
    // Data or none; the (unread) channel.
    Diff::new(entry!(0x00a4_9440, point3_interp::get_key_stride(Ptr, u32) -> u8))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x18);
            e.mem.set_u8(data + 0x14, 7);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_get_channel_posed() {
    // Data or none; the point (the "no value" point, another, a NaN lane); the (unread) channel.
    Diff::new(entry!(
        0x00a4_9460,
        point3_interp::get_channel_posed(Ptr, u32) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        let no = [
            e.mem.u32(NO_POINT),
            e.mem.u32(NO_POINT + 4),
            e.mem.u32(NO_POINT + 8),
        ];
        let point = match case.word(1) {
            0 => no,
            1 => [ONE, no[1], no[2]],
            _ => [NAN, no[1], no[2]],
        };
        words(e, this + 0xc, &point);
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_set_pose_value() {
    // Data or none; the point's three words.
    Diff::new(entry!(
        0x00a4_94b0,
        point3_interp::set_pose_value(Ptr, u32, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_guarantee_time_range() {
    // Data or none; start; end.
    Diff::new(entry!(
        0x00a4_9500,
        point3_interp::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&FLOATS), Input::Of(&FLOATS)])
    .setup(|e, case| {
        world(e);
        e.register(0x00a4_8f70, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_load_binary() {
    // Old data or none; the resolved data or none.
    Diff::new(entry!(0x00a4_9530, point3_interp::load_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00aa_0ac0, |_, _| Ret::default());
            e.register(0x00a5_9be0, |e, a| {
                words(e, a[0], &[ONE, TWO, 0x4040_0000]);
                Ret::default()
            });
            let old = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { old } else { 0 });
            let resolved = counted(e, 0);
            let give = case.word(1);
            e.register_double(0x00a6_4620, move |_, _| {
                ret(if give == 1 { resolved } else { 0 })
            });
            let stream = e.mem.alloc(0x10);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_register_streamables() {
    // The base's answer; data or none; the stream.
    Diff::new(entry!(
        0x00a4_9590,
        point3_interp::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x700, 0x800]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(0x00aa_0ad0, move |_, _| ret(answer));
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_save_binary() {
    // Data or none.
    Diff::new(entry!(0x00a4_95c0, point3_interp::save_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a9_5ca0, |_, _| Ret::default());
            e.register(0x00a6_9780, |_, _| Ret::default());
            let data = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            let stream = block(e, 0x10, &[STREAM_VTABLE, 0, 0, 0]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_construct_with_data() {
    // Data or none.
    Diff::new(entry!(
        0x00a4_95f0,
        point3_interp::construct_with_data(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = block(e, 0x20, &[0xcdcd_cdcd; 8]);
        let data = counted(e, 1);
        vec![this, if case.word(0) == 1 { data } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_construct_with_value() {
    // The point's three words.
    Diff::new(entry!(
        0x00a4_9650,
        point3_interp::construct_with_value(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = block(e, 0x20, &[0xcdcd_cdcd; 8]);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_collapse() {
    // Data or none; the key count; the key type; the key size; a later key differs or not.
    Diff::new(entry!(0x00a4_9690, point3_interp::collapse(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 5, 2]),
            Input::Of(&[0x10, 0x14]),
            Input::Of(&[0, 1]),
        ])
        .local_at(0x0043_9090, 1, 0xc)
        .setup(|e, case| {
            world(e);
            e.register(0x0043_9090, |e, a| {
                (e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
            });
            let (count, key_type, size, differs) =
                (case.word(1), case.word(2), case.word(3), case.word(4));
            let data = counted(e, 1);
            e.mem.set_u32(data + 8, count);
            e.mem.set_u32(data + 0x10, key_type);
            e.mem.set_u8(data + 0x14, u8::try_from(size).unwrap());
            let keys = e.mem.alloc(4 + size * count.max(1));
            for k in 0..count {
                let base = keys + 4 + size * k;
                let value = if k > 0 && differs == 1 { TWO } else { ONE };
                words(e, base, &[value; 3]);
            }
            e.mem.set_u32(data + 0xc, keys);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            words(e, this + 0xc, &[0x4120_0000; 3]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_get_sequence_interpolator() {
    // Data or none; the sequence data given or not; old data on the sequence or none; start; end.
    Diff::new(entry!(
        0x00a4_97b0,
        point3_interp::get_sequence_interpolator(Ptr, f32, f32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
    ])
    .local_at(0x00a4_9140, 3, 4)
    .setup(|e, case| {
        world(e);
        let sequence = block(e, 0x20, &[0; 8]);
        let old = counted(e, 1);
        e.mem
            .set_u32(sequence + 0x18, if case.word(2) == 1 { old } else { 0 });
        e.mem.set_u32(sequence + 0x1c, 9);
        e.register_double(0x00a5_7050, move |_, _| ret(sequence));
        let new = counted(e, 0);
        let give = case.word(1);
        e.register_double(0x00a4_9140, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            if give == 1 {
                e.mem.set_u32(new + 4, 1);
                e.mem.set_u32(a[3], new);
            }
            Ret::default()
        });
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_copy_members() {
    // Source data or none; the destination already holds the same data or another; cloning.
    Diff::new(entry!(
        0x00a4_99a0,
        point3_interp::copy_members(Ptr, Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x900]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let data = counted(e, 1);
        let old = counted(e, 1);
        let source = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        words(e, source + 0xc, &[1, 2, 3]);
        e.mem.set_u32(source + 0x1c, 7);
        let dest = interpolator(e, if case.word(1) == 1 { data } else { old });
        words(e, dest + 0xc, &[9, 9, 9]);
        e.mem.set_u32(dest + 0x1c, 0);
        vec![source, dest, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_interp_create() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a4_9a30, point3_interp::create() -> Ptr))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let block = block(e, 0x20, &[0xcdcd_cdcd; 8]);
            let ok = case.word(0);
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x20);
                ret(if ok == 1 { block } else { 0 })
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn point3_interp_is_equal() {
    // The base's answer; the points equal or not; data on this (bit 0) and the other (bit 1); the
    // data's own equality answer.
    Diff::new(entry!(0x00a4_9a80, point3_interp::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let answer = case.word(0);
            e.register_double(0x00c8_5800, move |_, _| ret(answer));
            e.register(0x0043_9090, |e, a| {
                (e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
            });
            let equal = case.word(3);
            e.register_double(EQUAL_SLOT, move |_, _| ret(equal));
            let data = counted(e, 1);
            let other_data = counted(e, 1);
            let this = interpolator(e, if case.word(2) & 1 != 0 { data } else { 0 });
            let other = interpolator(e, if case.word(2) & 2 != 0 { other_data } else { 0 });
            words(e, this + 0xc, &[1, 2, 3]);
            let point = if case.word(1) == 1 {
                [1, 2, 3]
            } else {
                [4, 5, 6]
            };
            words(e, other + 0xc, &point);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_interp_scalar_deleting_destructor() {
    // Data or none; the flags.
    Diff::new(entry!(
        0x00a4_9ae0,
        point3_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca30, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn point3_interp_create_clone() {
    // Whether the allocation succeeds; source data or none; cloning.
    Diff::new(entry!(
        0x00a4_9b30,
        point3_interp::create_clone(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x900]),
    ])
    .setup(|e, case| {
        world(e);
        // The member copy writes through a null clone when the allocation fails, as in the exe.
        e.map(0, 0x1000);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let block = block(e, 0x20, &[0xcdcd_cdcd; 8]);
        let ok = case.word(0);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x20);
            ret(if ok == 1 { block } else { 0 })
        });
        let data = counted(e, 1);
        let source = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        words(e, source + 0xc, &[1, 2, 3]);
        e.mem.set_u32(source + 0x1c, 5);
        vec![source, case.word(2)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn point3_interp_get_viewer_strings() {
    // Data or none; the array has room or must grow.
    Diff::new(entry!(
        0x00a4_9bb0,
        point3_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .local_at(0x0096_ae90, 2, 4)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a5_9af0, |_, _| ret(0xa2));
        e.register(0x00a7_d5a0, |_, _| ret(0xa3));
        e.register_double(0x0096_ad30, |e, a| {
            e.mem
                .set_u16(a[0] + 8, u16::try_from(a[1]).unwrap_or(u16::MAX));
            Ret::default()
        });
        e.register_double(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(STRINGS + 4 * a[1], text);
            Ret::default()
        });
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        let strings = block(e, 0x10, &[0; 4]);
        let (capacity, size, step) = if case.word(1) == 1 {
            (0x10u16, 0u16, 4u16)
        } else {
            (2, 1, 4)
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
