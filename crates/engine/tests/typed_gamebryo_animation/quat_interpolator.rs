//! The differential tests of the quaternion interpolator's remaining methods
//! (`engine_typed::animation::quat_interpolator`) against their translations: the key content,
//! the channel-posed test, the collapse, the time range and its guarantee, the binary methods,
//! equality, the sequence interpolator, the update, the clone and the viewer strings.
//!
//! The world: the exe's constants the interpolator reads (the default quaternion, `FLT_MAX` and
//! `-FLT_MAX`, the class RTTI and the member names), reference-counted rotation data whose vtable
//! slots answer the equality and delete calls, a stream with its save-link slot, and doubles of
//! the quaternion tests, the key interpolation, the base-class methods and the allocator the code
//! calls by address.
//!
//! The interpolator has no float arithmetic (values are copied and compared through the x87), so
//! every comparison runs bit for bit under both control words (the animation family is
//! `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{quat_interpolator, ANIMATION};

/// The exe's data the interpolator reads: the default quaternion (`011f4208`), `FLT_MAX` and
/// `-FLT_MAX`, the class RTTI and the member names.
const DEFAULT_QUATERNION: u32 = 0x011f_4208;
const HIGHEST_FLOAT: u32 = 0x0109_86e8;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const RTTI: u32 = 0x011f_3f60;
/// Where the viewer-string store writes its strings, inside the mapped page.
const STRINGS: u32 = 0x0109_8800;

/// `NiQuaternionInterpolator`'s fields.
const LAST_TIME: u32 = 8;
const QUATERNION_VALUE: u32 = 0xc;
const DATA: u32 = 0x1c;
const LAST_INDEX: u32 = 0x20;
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

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const HALF: u32 = 0x3f00_0000;
/// `-FLT_MAX`, the invalid marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
/// Floats for the time arguments: ordinary, negative, zero, NaN (quiet and signalling), infinite.
const FLOATS: [u32; 7] = [ONE, 0xbfc0_0000, 0, NAN, SNAN, 0x7f80_0000, LOWEST];
/// Times for the update: the last time's float, zero, a small one, a big one, NaN, -FLT_MAX and a
/// signalling NaN.
const TIMES: &[u32] = &[ONE, 0, 0x3e80_0000, 0x4030_0000, NAN, LOWEST, SNAN];
/// Eight floats swept along by the float sweep.
const SWEPT8: [Input; 8] = [
    Input::F32Swept(0x3f9d_70a4),
    Input::F32Swept(0xbf40_0000),
    Input::F32Swept(0x3eaa_aaab),
    Input::F32Swept(0x4049_0fdb),
    Input::F32Swept(0xbe4c_cccd),
    Input::F32Swept(0x3f35_04f3),
    Input::F32Swept(0x40a0_0000),
    Input::F32Swept(0xbfb3_3333),
];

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

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// The case's float `i` as a word.
fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

/// A reference-counted object (count at +4) whose vtable is [`DATA_VTABLE`].
fn counted(e: &mut Engine, references: u32) -> u32 {
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, DATA_VTABLE);
    e.mem.set_u32(object + 4, references);
    object
}

/// An interpolator block (0x24 bytes), filled with a byte no case can mistake for a stored field,
/// its data set to `data`.
fn interpolator(e: &mut Engine, data: u32) -> u32 {
    let this = block(e, OBJECT_SIZE, &[0xcdcd_cdcd; 9]);
    e.mem.set_u32(this + DATA, data);
    this
}

/// Rotation data (counted once) with its key count, key array, key type and key size.
fn rot_data(e: &mut Engine, count: u32, key_type: u32, keys: u32, size: u8) -> u32 {
    let data = counted(e, 1);
    e.mem.set_u32(data + 8, count);
    e.mem.set_u32(data + 0xc, keys);
    e.mem.set_u32(data + 0x10, key_type);
    e.mem.set_u8(data + 0x14, size);
    data
}

/// The exe's constants and the stand-ins every test may reach: the interlocked count changes, the
/// delete, register, equality and link slots, and the two vtables.
fn world(e: &mut Engine) {
    for page in [0x0101_5000, 0x0109_8000, 0x011f_3000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    words(e, DEFAULT_QUATERNION, &[HALF, ONE, TWO, 0x4040_0000]);
    e.mem.set_u32(HIGHEST_FLOAT, f32::MAX.to_bits());
    e.mem.set_u32(LOWEST_FLOAT, f32::MIN.to_bits());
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
fn quat_interpolator_get_key_content() {
    // The object and channel words (neither read).
    Diff::new(entry!(
        0x00a4_87e0,
        quat_interpolator::get_key_content(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 0x1000]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_get_channel_posed() {
    // Data or none; the compare's answer.
    Diff::new(entry!(
        0x00a4_8800,
        quat_interpolator::get_channel_posed(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let answer = case.word(1);
        e.register_double(0x00a9_2660, move |_, _| ret(answer));
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        words(e, this + QUATERNION_VALUE, &[ONE, TWO, HALF, 0x4040_0000]);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_collapse() {
    // Data or none; the key count; the key type; the key size; a later key differs or not.
    Diff::new(entry!(0x00a4_8820, quat_interpolator::collapse(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 5, 4, 2]),
            Input::Of(&[0x10, 0x14]),
            Input::Of(&[0, 1]),
        ])
        .local_at(0x0064_a290, 1, 0x10)
        .setup(|e, case| {
            world(e);
            e.register(0x0064_a290, |e, a| {
                (e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
            });
            let (count, key_type, size, differs) =
                (case.word(1), case.word(2), case.word(3), case.word(4));
            let keys = e.mem.alloc(4 + size * count.max(1));
            for k in 0..count {
                let base = keys + 4 + size * k;
                let value = if k > 0 && differs == 1 { TWO } else { ONE };
                words(e, base, &[value; 4]);
            }
            let data = rot_data(e, count, key_type, keys, u8::try_from(size).unwrap());
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            words(e, this + QUATERNION_VALUE, &[0x4120_0000; 4]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn quat_interpolator_guarantee_time_range() {
    // Data or none; start; end.
    Diff::new(entry!(
        0x00a4_8960,
        quat_interpolator::guarantee_time_range(Ptr, f32, f32)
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
fn quat_interpolator_save_binary() {
    // Data or none.
    Diff::new(entry!(
        0x00a4_8a20,
        quat_interpolator::save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a7_24d0, |_, _| Ret::default());
        e.register(0x00a6_e4a0, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        let stream = block(e, 0x10, &[STREAM_VTABLE, 0, 0, 0]);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_is_equal() {
    // The base's answer; the values differ or not; data on this (bit 0) and the other (bit 1);
    // the data's own equality answer.
    Diff::new(entry!(
        0x00a4_8a50,
        quat_interpolator::is_equal(Ptr, Ptr) -> bool
    ))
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
        e.register(0x0064_a290, |e, a| {
            (e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
        });
        let equal = case.word(3);
        e.register_double(EQUAL_SLOT, move |_, _| ret(equal));
        let data = counted(e, 1);
        let other_data = counted(e, 1);
        let this = interpolator(e, if case.word(2) & 1 != 0 { data } else { 0 });
        let other = interpolator(e, if case.word(2) & 2 != 0 { other_data } else { 0 });
        words(e, this + QUATERNION_VALUE, &[1, 2, 3, 4]);
        let value = if case.word(1) == 1 {
            [1, 2, 3, 4]
        } else {
            [5, 6, 7, 8]
        };
        words(e, other + QUATERNION_VALUE, &value);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_get_active_time_range() {
    // Data or none; the key count; the key type (4: Euler); the key size; the axis counts; the
    // axis sizes; the key times.
    Diff::new(entry!(
        0x00a4_8ac0,
        quat_interpolator::get_active_time_range(Ptr, Ptr, Ptr)
    ))
    .inputs(&inputs(&[
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 4]),
            Input::Of(&[0x14, 0x24]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 8]),
        ],
        &SWEPT8,
    ]))
    .setup(|e, case| {
        world(e);
        let (count, size) = (case.word(1), case.word(3));
        let keys = e.mem.alloc(0x200);
        words(e, keys, &[bits(case, 6)]);
        if count > 0 {
            e.mem.set_u32(keys + (count - 1) * size, bits(case, 7));
        }
        for axis in 0..3u32 {
            // The axis array starts inside its block, so a count of 0 (whose last key is read
            // before the array) still reads the block.
            let array = e.mem.alloc(0x50) + 0x10;
            let axis_count = case.word(4) + axis;
            let axis_size = case.word(5);
            e.mem.set_u32(array, bits(case, 6 + axis as usize % 2));
            e.mem.set_u32(
                array.wrapping_add(axis_count.wrapping_sub(1).wrapping_mul(axis_size)),
                bits(case, 7 - axis as usize % 2),
            );
            e.mem.set_u32(keys + 0x30 + 4 * axis, array);
            e.mem.set_u32(keys + 0x14 + 4 * axis, axis_count);
            e.mem
                .set_u8(keys + 0x2c + axis, u8::try_from(axis_size).unwrap());
        }
        let data = rot_data(e, count, case.word(2), keys, u8::try_from(size).unwrap());
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        let begin = block(e, 4, &[0x1234_5678]);
        let end = block(e, 4, &[0x9abc_def0]);
        vec![this, begin, end]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_get_sequence_interpolator() {
    // Data or none; the sequence data given or not; old data on the sequence or none; start; end.
    Diff::new(entry!(
        0x00a4_8bc0,
        quat_interpolator::get_sequence_interpolator(Ptr, f32, f32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
    ])
    .local_at(0x00a4_8280, 3, 4)
    .setup(|e, case| {
        world(e);
        let sequence = block(e, 0x30, &[0; 12]);
        let old = counted(e, 1);
        e.mem
            .set_u32(sequence + DATA, if case.word(2) == 1 { old } else { 0 });
        e.mem.set_u32(sequence + LAST_INDEX, 9);
        e.register_double(0x00a5_7050, move |_, _| ret(sequence));
        let new = counted(e, 0);
        let give = case.word(1);
        e.register_double(0x00a4_8280, move |e, a| {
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
fn quat_interpolator_update() {
    // The time; data or none; the key count; the key type; the key size; the last time equals the
    // time or not; the compare's answer; the value's and the generated quaternion's floats.
    Diff::new(entry!(
        0x00a4_8c80,
        quat_interpolator::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .inputs(&inputs(&[
        &[
            Input::Of(TIMES),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2]),
            Input::Of(&[1, 4]),
            Input::Of(&[0x14, 0x24]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ],
        &SWEPT8,
    ]))
    .local_at(0x00a2_8740, 0, 0x10)
    .setup(|e, case| {
        world(e);
        let answer = case.word(6);
        e.register_double(0x00a9_2660, move |_, _| ret(answer));
        let generated: [u32; 4] = core::array::from_fn(|i| bits(case, 11 + i));
        e.register_double(0x00a2_8740, move |e, a| {
            words(e, a[0], &generated);
            ret(a[0])
        });
        let keys = e.mem.alloc(0x100);
        let data = rot_data(
            e,
            case.word(2),
            case.word(3),
            keys,
            u8::try_from(case.word(4)).unwrap(),
        );
        let this = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        let time = case.word(0);
        let last = if case.word(5) == 1 { time } else { !time };
        e.mem.set_u32(this + LAST_TIME, last);
        words(
            e,
            this + QUATERNION_VALUE,
            &[bits(case, 7), bits(case, 8), bits(case, 9), bits(case, 10)],
        );
        let out = block(e, 0x10, &[0x6666_6666; 4]);
        vec![this, time, 0, out]
    })
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_create_clone() {
    // The allocation succeeds or not; source data or none; cloning.
    Diff::new(entry!(
        0x00a4_8e20,
        quat_interpolator::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x900]),
    ])
    .setup(|e, case| {
        world(e);
        // The member copy writes through a null clone when the allocation fails, as in the exe.
        e.map(0, 0x1000);
        // The interpolator constructors run for real (`00a3ca10`, `00a56ff0`, now the family's);
        // only the object constructor they reach is a double.
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        let object = block(e, OBJECT_SIZE, &[0xcdcd_cdcd; 9]);
        let ok = case.word(0);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], OBJECT_SIZE);
            ret(if ok == 1 { object } else { 0 })
        });
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(1) == 1 { data } else { 0 });
        words(e, this + QUATERNION_VALUE, &[1, 2, 3, 4]);
        e.mem.set_u32(this + LAST_INDEX, 5);
        vec![this, case.word(2)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn quat_interpolator_get_viewer_strings() {
    // Data or none; the array has room or must grow.
    Diff::new(entry!(
        0x00a4_8ea0,
        quat_interpolator::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .local_at(0x0096_ae90, 2, 4)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a6_e190, |_, _| ret(0xa2));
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
