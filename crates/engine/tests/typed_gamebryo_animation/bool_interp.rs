//! The differential tests of the bool interpolator (`engine_typed::animation::bool_interp`)
//! against its translation: the key getters, the streamables and viewer strings, the collapse and
//! pose methods, the equality, the constructors, the factory, the clone, the destructor and the
//! binary methods.
//!
//! The world: the exe's constants the interpolator reads (the unset bool, the class RTTI and the
//! member names), a reference-counted data object whose vtable slots answer the register,
//! equality and delete calls, a stream with its file, read, write and link slots, and doubles of
//! the base-class methods and the allocator it calls by address.
//!
//! The interpolator moves floats only through the x87 (a quieting copy), so every comparison runs
//! bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bool_interp;

/// The unset bool, the class RTTI and the two member names, which the interpolator reads.
const INVALID_BOOL: u32 = 0x0109_a914;
const RTTI: u32 = 0x011f_404c;
const NAME_BOOL_VALUE: u32 = 0x0109_a1bc;
const NAME_BOOL_DATA: u32 = 0x0109_a1ac;
const INVALID: u8 = 2;

/// The data object's and the stream's vtables, and the slots the code calls: an object's delete
/// (4), the data's register streamables (+0x54) and equality (+0x5c), the stream's link (+0x30).
const DATA_VTABLE: u32 = 0x0002_0000;
const STREAM_VTABLE: u32 = 0x0002_1000;
const DELETE_SLOT: u32 = 0x0001_0010;
const REGISTER_SLOT: u32 = 0x0001_0030;
const EQUAL_SLOT: u32 = 0x0001_0034;
const LINK_SLOT: u32 = 0x0001_0050;
/// The stream file's read and write functions.
const READ: u32 = 0x0001_0020;
const WRITE: u32 = 0x0001_0040;
/// Where the viewer-string store writes its strings, inside the mapped page.
const STRINGS: u32 = 0x0109_a800;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
const FLOATS: [u32; 5] = [ONE, HALF, LOWEST, NAN, SNAN];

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

/// The exe's constants and the stand-ins every test may reach: the interlocked count changes, the
/// delete, register, equality and link slots, and the two vtables.
fn world(e: &mut Engine) {
    for page in [0x0109_a000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u8(INVALID_BOOL, INVALID);
    e.mem.set_u32(RTTI, 0x0109_1111);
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

/// An interpolator (0x18 bytes) with `data` at +0x10.
fn interpolator(e: &mut Engine, data: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0x10, data);
    this
}

#[test]
fn bool_interp_get_key_type() {
    Diff::new(entry!(0x00a3_c3c0, bool_interp::get_key_type(Ptr, u32) -> u32))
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
fn bool_interp_get_key_stride() {
    Diff::new(entry!(
        0x00a3_c3d0,
        bool_interp::get_key_stride(Ptr, u32) -> u8
    ))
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
fn bool_interp_get_key_content() {
    Diff::new(entry!(
        0x00a5_3070,
        bool_interp::get_key_content(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        vec![e.mem.alloc(0x18), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_get_key_count() {
    Diff::new(entry!(0x00a5_3080, bool_interp::get_key_count(Ptr, u32) -> u32))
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
fn bool_interp_get_key_array() {
    Diff::new(entry!(0x00a5_3090, bool_interp::get_key_array(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(data + 0xc, 0x5000);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_interp_register_streamables() {
    // The base's answer; data or none; the stream.
    Diff::new(entry!(
        0x00a3_c5b0,
        bool_interp::register_streamables(Ptr, Ptr) -> bool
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
fn bool_interp_collapse() {
    // Data or none; the key count; the key type; the key size; the second key differs or not.
    Diff::new(entry!(0x00a5_30c0, bool_interp::collapse(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 5, 2, 9]),
            Input::Of(&[2, 4]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let (count, key_type, key_size, differs) =
                (case.word(1), case.word(2), case.word(3), case.word(4));
            let data = counted(e, 1);
            e.mem.set_u32(data + 8, count);
            e.mem.set_u32(data + 0x10, key_type);
            e.mem.set_u8(data + 0x14, u8::try_from(key_size).unwrap());
            let keys = e.mem.alloc(8 + count * key_size);
            for i in 0..count {
                let value = if i > 0 && differs == 1 { 0 } else { 1 };
                e.mem.set_u8(keys + 4 + key_size * i, value);
            }
            e.mem.set_u32(data + 0xc, keys);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            e.mem.set_u8(this + 0xc, 7);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_interp_set_pose_value() {
    // Data or none; the value byte.
    Diff::new(entry!(0x00a5_31a0, bool_interp::set_pose_value(Ptr, u8)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            world(e);
            let data = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_interp_guarantee_time_range() {
    // Data or none; start; end.
    Diff::new(entry!(
        0x00a5_31f0,
        bool_interp::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&FLOATS), Input::Of(&FLOATS)])
    .setup(|e, case| {
        world(e);
        e.register(0x00a5_37a0, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_is_equal() {
    // The object test's answer; the other value byte; data on this and the other.
    Diff::new(entry!(
        0x00a5_3220,
        bool_interp::is_equal(Ptr, Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(0x00c8_5800, move |_, _| ret(answer));
        let data = counted(e, 1);
        let other_data = counted(e, 1);
        let this = interpolator(e, if case.word(2) & 1 != 0 { data } else { 0 });
        let other = interpolator(e, if case.word(2) & 2 != 0 { other_data } else { 0 });
        e.mem.set_u8(this + 0xc, 1);
        e.mem
            .set_u8(other + 0xc, u8::try_from(case.word(1)).unwrap());
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_construct_with_data() {
    // Data or none.
    Diff::new(entry!(
        0x00a5_3280,
        bool_interp::construct_with_data(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = block(e, 0x18, &[0xcdcd_cdcd; 6]);
        let data = counted(e, 1);
        vec![this, if case.word(0) == 1 { data } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_construct_with_value() {
    // The value byte.
    Diff::new(entry!(
        0x00a5_32d0,
        bool_interp::construct_with_value(Ptr, u8) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = block(e, 0x18, &[0xcdcd_cdcd; 6]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_get_sequence_interpolator() {
    // Data or none; the sequence data answered or not; old data on the sequence; start; end.
    Diff::new(entry!(
        0x00a5_3300,
        bool_interp::get_sequence_interpolator(Ptr, f32, f32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
    ])
    .setup(|e, case| {
        world(e);
        let sequence = e.mem.alloc(0x18);
        let old = counted(e, 1);
        e.mem
            .set_u32(sequence + 0x10, if case.word(2) == 1 { old } else { 0 });
        e.mem.set_u32(sequence + 0x14, 9);
        e.register_double(0x00a5_7050, move |_, _| ret(sequence));
        let new = counted(e, 0);
        let give = case.word(1);
        e.register_double(0x00a5_3910, move |e, a| {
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
fn bool_interp_copy_members() {
    // Source data or none; the destination already holds the same data or another; cloning.
    Diff::new(entry!(
        0x00a5_3480,
        bool_interp::copy_members(Ptr, Ptr, u32)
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
        e.mem.set_u8(source + 0xc, 1);
        e.mem.set_u32(source + 0x14, 7);
        let dest = interpolator(e, if case.word(1) == 1 { data } else { old });
        e.mem.set_u8(dest + 0xc, 0);
        e.mem.set_u32(dest + 0x14, 0);
        vec![source, dest, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_interp_create() {
    // The allocation succeeds or not.
    Diff::new(entry!(0x00a5_3500, bool_interp::create() -> Ptr))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let block = block(e, 0x18, &[0xcdcd_cdcd; 6]);
            let ok = case.word(0);
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x18);
                ret(if ok == 1 { block } else { 0 })
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn bool_interp_scalar_deleting_destructor() {
    // Data or none; the flags.
    Diff::new(entry!(
        0x00a5_3540,
        bool_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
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
fn bool_interp_create_clone() {
    // The allocation succeeds or not; source data or none; the source value and index; cloning.
    Diff::new(entry!(
        0x00a5_3590,
        bool_interp::create_clone(Ptr, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 7]),
        Input::Of(&[0, 0x900]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_ca10, |_, _| Ret::default());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let block = block(e, 0x18, &[0xcdcd_cdcd; 6]);
        let ok = case.word(0);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x18);
            ret(if ok == 1 { block } else { 0 })
        });
        let data = counted(e, 1);
        let source = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        e.mem
            .set_u8(source + 0xc, u8::try_from(case.word(2)).unwrap());
        e.mem.set_u32(source + 0x14, case.word(3));
        vec![source, case.word(4)]
    })
    // A failed allocation leaves the clone null, and the member copy writes through it.
    .expect_stops(|case| case.word(0) == 0)
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bool_interp_load_binary() {
    // Old data or none; the resolved data or none; the bytes read.
    Diff::new(entry!(0x00a5_3600, bool_interp::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(0x00aa_0ac0, |_, _| Ret::default());
            let old = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { old } else { 0 });
            let file = e.mem.alloc(0x10);
            e.mem.set_u32(file + 4, 0x40);
            e.mem.set_u32(file + 8, READ);
            let got = case.word(2);
            e.register_double(READ, move |e, a| {
                assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (1, 1, 1));
                e.mem.set_u8(a[1], 1);
                ret(got)
            });
            let stream = e.mem.alloc(0x250);
            e.mem.set_u32(stream + 0x24c, file);
            let data = counted(e, 1);
            let resolved = case.word(1);
            e.register_double(0x00a6_4620, move |_, _| {
                ret(if resolved == 1 { data } else { 0 })
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_interp_save_binary() {
    // Data or none; the bytes written.
    Diff::new(entry!(0x00a5_3680, bool_interp::save_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            e.register(0x00a9_5ca0, |_, _| Ret::default());
            let data = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            e.mem.set_u8(this + 0xc, 1);
            let file = e.mem.alloc(0x10);
            e.mem.set_u32(file + 4, 0x20);
            e.mem.set_u32(file + 0xc, WRITE);
            let written = case.word(1);
            e.register_double(WRITE, move |e, a| {
                assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (1, 1, 1));
                ret(written)
            });
            let stream = e.mem.alloc(0x254);
            e.mem.set_u32(stream + 0x250, file);
            e.mem.set_u32(stream, STREAM_VTABLE);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bool_interp_get_viewer_strings() {
    // The value byte; data or none; the array's capacity and size (grow or not).
    Diff::new(entry!(
        0x00a5_36d0,
        bool_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a7_d410, |_, a| {
            assert_eq!(a[0], NAME_BOOL_VALUE);
            ret(0xa2)
        });
        e.register(0x00a7_d5a0, |_, a| {
            assert_eq!(a[0], NAME_BOOL_DATA);
            ret(0xa3)
        });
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
        let this = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        e.mem
            .set_u8(this + 0xc, u8::try_from(case.word(0)).unwrap());
        let strings = e.mem.alloc(0x10);
        let (capacity, size, step) = if case.word(2) == 1 {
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
