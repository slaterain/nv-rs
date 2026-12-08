//! The differential tests of the float interpolator's remaining methods
//! (`engine_typed::animation::float_interpolator`) against their translations: the constructor,
//! the channel test, the collapse, the pose value and time range, equality, the sequence
//! interpolator, the member copy, the binary load and save, the clone and the viewer strings.
//!
//! The world: the exe's constants the interpolator reads (the "no value" float, the class RTTI and
//! the member names), reference-counted data objects whose vtable slots answer the equality and
//! delete calls, a stream with its input and output files and its link slot, and doubles of the
//! base-class methods and the data helpers the code calls by address.
//!
//! Floats are only copied and compared through the x87 (a quieting copy), so every comparison runs
//! bit for bit under both control words (the animation family is `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, float_interpolator};

/// The exe's data the interpolator reads: the "no value" float, the class RTTI and the two member
/// names.
const INVALID_FLOAT: u32 = 0x0109_a918;
const RTTI: u32 = 0x011f_3738;
const NAME_FLOAT_VALUE: u32 = 0x0109_703c;
const NAME_FLOAT_DATA: u32 = 0x0109_702c;
/// The data object's and the stream's vtables, and the slots the code calls: an object's delete
/// (4), the data's equality (+0x5c), the stream's link (+0x30).
const DATA_VTABLE: u32 = 0x0002_0000;
const STREAM_VTABLE: u32 = 0x0002_1000;
const DELETE_SLOT: u32 = 0x0001_0010;
const EQUAL_SLOT: u32 = 0x0001_0034;
const LINK_SLOT: u32 = 0x0001_0050;
/// Where the viewer-string store writes its strings, inside the mapped page.
const STRINGS: u32 = 0x0109_8800;

const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
/// `-FLT_MAX`, the invalid marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;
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

/// An interpolator (0x18 bytes) whose float data is `data`.
fn interpolator(e: &mut Engine, data: u32) -> u32 {
    let this = block(e, 0x18, &[0; 6]);
    e.mem.set_u32(this + 0x10, data);
    this
}

/// The exe's constants and the stand-ins every test may reach: the interlocked count changes, the
/// delete, equality and link slots, and the two vtables.
fn world(e: &mut Engine) {
    for page in [0x0109_a000, 0x011f_3000, 0x0109_7000, 0x0109_8000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(INVALID_FLOAT, LOWEST);
    e.mem.set_u32(RTTI, 0x0109_7000);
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
    e.register(EQUAL_SLOT, |_, _| Ret::default());
    e.register(LINK_SLOT, |_, _| Ret::default());
    let mut slots = vec![0u32; 0x60 / 4];
    slots[1] = DELETE_SLOT;
    slots[0x5c / 4] = EQUAL_SLOT;
    e.put_vtable(DATA_VTABLE, &slots);
    let mut stream = vec![0u32; 0x34 / 4];
    stream[0x30 / 4] = LINK_SLOT;
    e.put_vtable(STREAM_VTABLE, &stream);
}

#[test]
fn construct_stores_the_value_the_vtable_and_no_data() {
    // The value: NaNs included (the x87 copy quiets a signalling one).
    Diff::new(entry!(0x00a3_c390, float_interpolator::construct(Ptr, f32) -> Ptr))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            world(e);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let this = block(e, 0x18, &[0xcdcd_cdcd; 6]);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn get_channel_posed_needs_no_data_and_a_valid_value() {
    // Data or none; the value: the invalid marker, an ordinary one, a quiet or a signalling NaN.
    Diff::new(entry!(0x00a3_c3f0, float_interpolator::get_channel_posed(Ptr, u32) -> bool))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let data = counted(e, 1);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            let value = [LOWEST, ONE, NAN, SNAN][case.word(1) as usize];
            e.mem.set_u32(this + 0xc, value);
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn collapse_keeps_a_constant_value_and_drops_the_data() {
    // Data or none; the key count; the key type; the key size; what the keys hold (all the first
    // value, a later one differing, all NaN, or a signalling NaN).
    Diff::new(entry!(0x00a3_c420, float_interpolator::collapse(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 5, 2]),
            Input::Of(&[8, 0x10]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            world(e);
            let (count, key_type, size, kind) =
                (case.word(1), case.word(2), case.word(3), case.word(4));
            let data = counted(e, 1);
            e.mem.set_u32(data + 8, count);
            e.mem.set_u32(data + 0x10, key_type);
            e.mem.set_u8(data + 0x14, u8::try_from(size).unwrap());
            let keys = e.mem.alloc(4 + size * count.max(1));
            for k in 0..count {
                let value = match kind {
                    0 => ONE,
                    1 if k > 0 => TWO,
                    2 => NAN,
                    _ => SNAN,
                };
                e.mem.set_u32(keys + 4 + size * k, value);
            }
            e.mem.set_u32(data + 0xc, keys);
            let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
            e.mem.set_u32(this + 0xc, 0x4120_0000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn set_pose_value_releases_the_data_and_stores_the_value() {
    // Data or none; the value.
    Diff::new(entry!(
        0x00a3_c500,
        float_interpolator::set_pose_value(Ptr, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::F32])
    .setup(|e, case| {
        world(e);
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn guarantee_time_range_forwards_to_the_data() {
    // Data or none; start; end.
    Diff::new(entry!(
        0x00a3_c540,
        float_interpolator::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&FLOATS), Input::Of(&FLOATS)])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cc40, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_the_value_and_the_data() {
    // The base's answer; the values (equal, different, both NaN); data on this (bit 0) and the other
    // (bit 1); the data's own equality answer.
    Diff::new(entry!(0x00a3_c5e0, float_interpolator::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let answer = case.word(0);
            e.register_double(0x00c8_5800, move |_, _| ret(answer));
            let equal = case.word(3);
            e.register_double(EQUAL_SLOT, move |_, _| ret(equal));
            let data = counted(e, 1);
            let other_data = counted(e, 1);
            let this = interpolator(e, if case.word(2) & 1 != 0 { data } else { 0 });
            let other = interpolator(e, if case.word(2) & 2 != 0 { other_data } else { 0 });
            let (value, other_value) = match case.word(1) {
                0 => (ONE, ONE),
                1 => (ONE, TWO),
                _ => (NAN, NAN),
            };
            e.mem.set_u32(this + 0xc, value);
            e.mem.set_u32(other + 0xc, other_value);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn get_sequence_interpolator_assigns_the_sequence_data() {
    // Data or none; the sequence data given or not; the copy or null; old data on the copy or none;
    // start; end.
    Diff::new(entry!(
        0x00a3_c640,
        float_interpolator::get_sequence_interpolator(Ptr, f32, f32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&FLOATS),
        Input::Of(&FLOATS),
    ])
    .local_at(0x00a3_ce20, 3, 4)
    .setup(|e, case| {
        world(e);
        let copy = block(e, 0x18, &[0; 6]);
        let old = counted(e, 1);
        e.mem
            .set_u32(copy + 0x10, if case.word(3) == 1 { old } else { 0 });
        e.mem.set_u32(copy + 0x14, 9);
        let give_copy = case.word(2);
        e.register_double(0x00a57050, move |_, _| {
            ret(if give_copy == 1 { copy } else { 0 })
        });
        let new = counted(e, 0);
        let give_data = case.word(1);
        e.register_double(0x00a3_ce20, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            if give_data == 1 {
                e.mem.set_u32(new + 4, 1);
                e.mem.set_u32(a[3], new);
            }
            Ret::default()
        });
        e.register(0x007f_c2b0, |_, _| Ret::default());
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        vec![this, case.word(4), case.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_the_value_the_data_and_the_index() {
    // Source data or none; the destination already holds the same data or another; cloning.
    Diff::new(entry!(
        0x00a3_c780,
        float_interpolator::copy_members(Ptr, Ptr, u32)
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
        e.mem.set_u32(source + 0xc, SNAN);
        e.mem.set_u32(source + 0x14, 7);
        let dest = interpolator(e, if case.word(1) == 1 { data } else { old });
        e.mem.set_u32(dest + 0xc, 0x4120_0000);
        e.mem.set_u32(dest + 0x14, 0);
        vec![source, dest, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_value_and_resolves_the_data() {
    // Old data or none; the resolved data or none; the value read.
    Diff::new(entry!(
        0x00a3_c800,
        float_interpolator::load_binary(Ptr, Ptr)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::F32])
    .local_at(0x0270_0100, 3, 4)
    .setup(|e, case| {
        world(e);
        let read_value = case.f32(2).to_bits();
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(input + 4, 0x10);
        e.mem.set_u32(input + 8, 0x0270_0100);
        e.register_double(0x0270_0100, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 4);
            e.mem.set_u32(a[1], read_value);
            ret(4)
        });
        let data = counted(e, 0);
        let give = case.word(1);
        e.register_double(0x00a6_4620, move |_, _| {
            ret(if give == 1 { data } else { 0 })
        });
        let old = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { old } else { 0 });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_value_and_links_the_data() {
    // Data or none; the value; the position the file starts at.
    Diff::new(entry!(
        0x00a3_c880,
        float_interpolator::save_binary(Ptr, Ptr)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::Of(&[0, 8])])
    .local_at(0x0270_0104, 3, 4)
    .setup(|e, case| {
        world(e);
        e.register(0x00a7_24d0, |_, _| Ret::default());
        let destination = e.mem.alloc(4);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x20);
        e.mem.set_u32(output + 4, case.word(2));
        e.mem.set_u32(output + 0xc, 0x0270_0104);
        e.mem.set_u32(output + 0x10, destination);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(stream, STREAM_VTABLE);
        e.register(0x0270_0104, |e, a| {
            assert_eq!(e.mem.u32(a[3]), 4);
            let source = e.mem.u32(a[1]);
            e.mem.set_u32(e.mem.u32(a[0] + 0x10), source);
            ret(4)
        });
        let data = counted(e, 1);
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        e.mem.set_u32(this + 0xc, case.f32(1).to_bits());
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_a_copy_or_copies_into_null() {
    // Whether the allocation succeeds; source data or none; cloning.
    Diff::new(entry!(0x00a3_c8d0, float_interpolator::create_clone(Ptr, u32) -> Ptr))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x900]),
        ])
        .setup(|e, case| {
            world(e);
            // The member copy writes through a null clone when the allocation fails, as in the exe.
            e.map(0, 0x100);
            e.register(0x00a3_ca10, |_, _| Ret::default());
            e.register(0x00aa_0ab0, |_, _| Ret::default());
            let block = block(e, 0x18, &[0; 6]);
            let ok = case.word(0);
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x18);
                ret(if ok == 1 { block } else { 0 })
            });
            let data = counted(e, 1);
            let source = interpolator(e, if case.word(1) == 1 { data } else { 0 });
            e.mem.set_u32(source + 0xc, SNAN);
            e.mem.set_u32(source + 0x14, 5);
            vec![source, case.word(2)]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_name_the_value_and_the_data() {
    // Data or none; the array has room or must grow.
    Diff::new(entry!(
        0x00a3_c940,
        float_interpolator::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .local_at(0x0096_ae90, 2, 4)
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_cbf0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a7_d550, |_, a| {
            assert_eq!(a[0], NAME_FLOAT_VALUE);
            assert_eq!(a[1], 0x7fc0_0001);
            ret(0xa2)
        });
        e.register(0x00a7_d5a0, |_, a| {
            assert_eq!(a[0], NAME_FLOAT_DATA);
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
        let this = interpolator(e, if case.word(0) == 1 { data } else { 0 });
        e.mem.set_u32(this + 0xc, SNAN);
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
