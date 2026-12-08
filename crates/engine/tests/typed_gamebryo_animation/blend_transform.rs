//! Differential tests for `NiBlendTransformInterpolator`'s remaining methods: equality, cloning,
//! binary loading and the viewer strings (`engine_typed::animation::blend_transform`).
//!
//! Each test runs the native function against its translation with the animation family on, so the
//! `NiBlendInterpolator` base methods it calls run native too; the setups give them the objects,
//! streams and strings they read, and the doubles of what is not in the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{blend_transform, ANIMATION};

/// The item size and the test vtables (blend objects, streams, single interpolators).
const ITEM_SIZE: u32 = 0x18;
const OBJECT_VTABLE: u32 = 0x7000_0000;
const SINGLE_VTABLE: u32 = 0x7000_0200;
/// The vtable slots' doubles.
const RELEASE: u32 = 0x7200_0004;
const CLONE: u32 = 0x7200_0048;
const ITEM_EQUAL: u32 = 0x7200_005c;
const SINGLE_EQUAL: u32 = 0x7200_015c;
const STREAM_READ: u32 = 0x7100_0000;
const STREAM_WRITE: u32 = 0x7100_0010;
/// A scratch page the doubles answer from.
const SCRATCH: u32 = 0x0300_0000;

/// The Interlocked stand-ins: the count at the argument is stepped and answered.
fn interlocked(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(0x00fd_f1c4, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

/// The memory manager and the compiler's vector constructor iterator.
fn array_support(e: &mut Engine) {
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x0040_1050, |e, a| {
        for i in 0..a[2] {
            e.call(a[3], &args![a[0] + i * a[1]]);
        }
        Ret::default()
    });
}

/// A test vtable at `addr` with the given slots.
fn vtable(e: &mut Engine, addr: u32, slots: &[(u32, u32)]) {
    let len = slots
        .iter()
        .map(|(offset, _)| offset + 4)
        .max()
        .unwrap_or(4);
    let mut words = vec![0u32; (len / 4) as usize];
    for (offset, target) in slots {
        words[(offset / 4) as usize] = *target;
    }
    e.put_vtable(addr, &words);
}

/// A counted object (count at +4) with the test vtable.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

/// An item array of `count` items, the count word in front.
fn item_array(e: &mut Engine, count: u32) -> u32 {
    let block = e.mem.alloc(4 + ITEM_SIZE * count.max(1));
    e.mem.set_u32(block, count);
    block + 4
}

/// A blend interpolator of `size` items with the test vtable.
fn blend(e: &mut Engine, size: u8) -> u32 {
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, OBJECT_VTABLE);
    let array = item_array(e, u32::from(size));
    e.mem.set_u32(this + 0x14, array);
    e.mem.set_u8(this + 0xd, size);
    this
}

/// Fills item `index`.
fn put_item(
    e: &mut Engine,
    this: u32,
    index: u32,
    interpolator: u32,
    weight: f32,
    priority: u8,
    ease: f32,
) {
    let at = e.mem.u32(this + 0x14) + index * ITEM_SIZE;
    e.mem.set_u32(at, interpolator);
    e.mem.set_f32(at + 4, weight);
    e.mem.set_u8(at + 0xc, priority);
    e.mem.set_f32(at + 0x10, ease);
}

/// A test stream: its input reads the bytes of `input` in order, its output appends what is
/// written to the returned bytes; both check that the component-size word holds the size.
fn stream(
    e: &mut Engine,
    version: u32,
    input: &[u8],
) -> (u32, std::rc::Rc<std::cell::RefCell<Vec<u8>>>) {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    let stream = e.mem.alloc(0x260);
    e.mem.set_u32(stream + 0xd8, version);
    let istr = e.mem.alloc(0x10);
    let ostr = e.mem.alloc(0x10);
    e.mem.set_u32(istr + 8, STREAM_READ);
    e.mem.set_u32(ostr + 0xc, STREAM_WRITE);
    e.mem.set_u32(stream + 0x24c, istr);
    e.mem.set_u32(stream + 0x250, ostr);
    let queue: Rc<RefCell<VecDeque<u8>>> = Rc::new(RefCell::new(input.iter().copied().collect()));
    e.register_double(STREAM_READ, move |e, a| {
        assert_eq!(e.mem.u32(a[3]), a[2], "component size");
        for i in 0..a[2] {
            let value = queue.borrow_mut().pop_front().expect("stream input");
            e.mem.set_u8(a[1] + i, value);
        }
        a[2].into_ret()
    });
    let written: Rc<RefCell<Vec<u8>>> = Rc::default();
    let log = written.clone();
    e.register_double(STREAM_WRITE, move |e, a| {
        assert_eq!(e.mem.u32(a[3]), a[2], "component size");
        for i in 0..a[2] {
            log.borrow_mut().push(e.mem.u8(a[1] + i));
        }
        a[2].into_ret()
    });
    (stream, written)
}

#[test]
fn blend_transform_is_equal() {
    // The base's answer; the array size; the item equality's answer; which other-side field
    // differs; the single interpolator case; its equality's answer; whether the single time differs.
    Diff::new(entry!(
        0x00a4_0a20,
        blend_transform::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a3_6f10])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .setup(|e, case| {
        let base = case.word(0) != 0;
        e.register_double(0x00ba_87d0, move |_, _| base.into_ret());
        let item_equal = case.word(2) != 0;
        vtable(e, OBJECT_VTABLE, &[(0x5c, ITEM_EQUAL)]);
        e.register_double(ITEM_EQUAL, move |_, _| item_equal.into_ret());
        let single_equal = case.word(5) != 0;
        vtable(e, SINGLE_VTABLE, &[(0x5c, SINGLE_EQUAL)]);
        e.register_double(SINGLE_EQUAL, move |_, _| single_equal.into_ret());
        let size = case.word(1) as u8;
        let this = blend(e, size);
        let other = blend(e, size);
        for i in 0..u32::from(size) {
            let object = counted(e, 1);
            put_item(e, this, i, object, 1.0, 0, 1.0);
            let object = counted(e, 1);
            put_item(e, other, i, object, 1.0, 0, 1.0);
        }
        let single = counted(e, 1);
        e.mem.set_u32(single, SINGLE_VTABLE);
        match case.word(4) {
            0 => {}
            1 => {
                e.mem.set_u32(this + 0x18, single);
                e.mem.set_u32(other + 0x18, single);
            }
            _ => {
                e.mem.set_u32(this + 0x18, single);
                let other_single = counted(e, 1);
                e.mem.set_u32(other + 0x18, other_single);
            }
        }
        e.mem.set_f32(this + 0x1c, 0.5);
        e.mem.set_f32(other + 0x1c, 0.5);
        e.mem.set_f32(this + 0x20, 4.0);
        e.mem.set_f32(other + 0x20, 4.0);
        e.mem.set_u8(this + 0x10, 2);
        e.mem.set_u8(other + 0x10, 2);
        e.mem.set_u8(this + 0x11, 1);
        e.mem.set_u8(other + 0x11, 1);
        match case.word(3) {
            1 => e.mem.set_u8(other + 0xc, 1),
            2 => e.mem.set_f32(other + 0x1c, 0.25),
            3 => e.mem.set_u8(other + 0xe, 1),
            4 => e.mem.set_u8(other + 0xf, 1),
            5 => e.mem.set_u8(other + 0x10, 3),
            _ => {}
        }
        if case.word(6) != 0 {
            e.mem.set_f32(other + 0x20, 8.0);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn blend_transform_create_clone() {
    // The allocator's answer (a block or null), the cloning word, the manager-controlled flag, the
    // array size and whether the items hold interpolators.
    Diff::new(entry!(
        0x00a4_0a50,
        blend_transform::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Word,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE), (0x48, CLONE)]);
        e.register(RELEASE, |_, _| Ret::default());
        let clone = counted(e, 1);
        e.register_double(CLONE, move |_, _| clone.into_ret());
        e.register(0x00a5_d450, |_, _| Ret::default());
        e.map(0x0109_6000, 0x1000);
        e.mem.set_f32(0x0109_696c, f32::MIN);
        // A failed allocation's CopyMembers still writes, into the null page.
        e.map(0, 0x1000);
        let fail = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if fail { 0 } else { e.mem.alloc(a[0]) }.into_ret()
        });
        e.register(0x00a3_6890, |_, a| a[0].into_ret());
        let size = case.word(3) as u8;
        let this = blend(e, size);
        for i in 0..u32::from(size) {
            if case.word(4) != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 0.5, 3, 0.75);
                let at = e.mem.u32(this + 0x14) + i * ITEM_SIZE;
                e.mem.set_f32(at + 8, 0.25);
                e.mem.set_f32(at + 0x14, 1.5);
            }
        }
        e.mem.set_u8(this + 0xe, size);
        e.mem.set_u8(this + 0xf, 1);
        e.mem.set_u8(this + 0x10, 3);
        e.mem.set_u8(this + 0x11, 2);
        e.mem.set_f32(this + 0x20, 6.0);
        e.mem.set_f32(this + 0x1c, 0.125);
        e.mem
            .set_u8(this + 0xc, if case.word(2) != 0 { 1 } else { 0 });
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn blend_transform_load_binary() {
    // The file version; the manager-controlled flag; the array size.
    Diff::new(entry!(0x00a4_0ab0, blend_transform::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0x0a01_0070, 0x0a01_006e, 0x0a01_006c]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(256)
        .goes_by_address(&[0x00a3_7980])
        .setup(|e, case| {
            array_support(e);
            interlocked(e);
            e.register(0x00a5_d610, |_, _| Ret::default());
            let link = counted(e, 1);
            e.register_double(0x00a6_4620, move |_, _| link.into_ret());
            e.map(0x0109_6000, 0x1000);
            e.mem.set_f32(0x0109_696c, f32::MIN);
            // The fresh transform an old file version starts from, and the scratch the transform
            // reader's double copies it to for the memory comparison.
            e.map(0x011a_8000, 0x1000);
            e.map(0x011f_3000, 0x1000);
            for i in 0..3 {
                e.mem.set_u32(0x011a_8400 + 4 * i, 0x3f80_0000 + i);
            }
            for i in 0..4 {
                e.mem.set_u32(0x011f_3704 + 4 * i, 0xbf00_0000 + i);
            }
            e.mem.set_u32(0x0109_6b8c, 0x4000_0000);
            e.map(SCRATCH, 0x1000);
            e.register(0x00a3_8bb0, |e, a| {
                for i in 0..8 {
                    let word = e.mem.u32(a[0] + 4 * i);
                    e.mem.set_u32(SCRATCH + 4 * i, word);
                }
                Ret::default()
            });
            let version = case.word(0);
            let manager_controlled = case.word(1) != 0;
            let size = case.word(2) as u8;
            let mut bytes = vec![];
            if version >= 0x0a01_0070 {
                bytes.push(u8::from(manager_controlled));
                bytes.push(size);
                bytes.extend(0.5f32.to_le_bytes());
                if !manager_controlled {
                    for byte in [size, 1, 7, 6] {
                        bytes.push(byte);
                    }
                    for value in [1.5f32, 2.5, 3.5, 4.5] {
                        bytes.extend(value.to_le_bytes());
                    }
                    for _ in 0..size {
                        bytes.extend(1.0f32.to_le_bytes());
                        bytes.extend(0.5f32.to_le_bytes());
                        bytes.push(3);
                        bytes.extend(0.25f32.to_le_bytes());
                    }
                }
            } else {
                if version < 0x0a01_006e {
                    bytes.extend(u16::from(size).to_le_bytes());
                    bytes.extend(0u16.to_le_bytes());
                } else {
                    bytes.push(size);
                }
                for _ in 0..size {
                    bytes.extend(1.0f32.to_le_bytes());
                    bytes.extend(0.5f32.to_le_bytes());
                    if version < 0x0a01_006e {
                        bytes.extend(0x8000_0000u32.to_le_bytes());
                    } else {
                        bytes.push(3);
                    }
                    bytes.extend(0.25f32.to_le_bytes());
                }
                bytes.push(u8::from(manager_controlled));
                bytes.extend(0.5f32.to_le_bytes());
                bytes.push(1);
                bytes.extend(u16::from(size).to_le_bytes());
                bytes.extend(1u16.to_le_bytes());
                bytes.extend(8.0f32.to_le_bytes());
                bytes.extend(0x8000_0000u32.to_le_bytes());
                bytes.extend(5u32.to_le_bytes());
            }
            let (stream, _) = stream(e, version, &bytes);
            let this = e.mem.alloc(0x30);
            e.mem
                .set_u8(this + 0xc, if case.word(1) != 0 { 2 } else { 0 });
            vec![this, stream]
        })
        .local_at(STREAM_READ, 1, 4)
        .local_at(STREAM_READ, 3, 4)
        .local_at(0x00a3_8bb0, 0, 0x20)
        .run()
        .assert_same();
}

#[test]
fn blend_transform_get_viewer_strings() {
    // Whether the strings array is full (the grow path).
    Diff::new(entry!(
        0x00a4_1170,
        blend_transform::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a3_8080])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        // The base method is doubled: its own test covers it.
        e.register(0x00a3_8080, |_, _| Ret::default());
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(0x011f_3e64, 0x0109_6100);
        e.register(0x00a7_d330, |_, a| a[0].into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 0xe, 4);
        e.mem
            .set_u16(strings + 8, if case.word(0) != 0 { 1 } else { 8 });
        e.mem.set_u16(strings + 0xa, 1);
        let this = e.mem.alloc(0x30);
        vec![this, strings]
    })
    .local_at(0x0096_ae90, 2, 4)
    .run()
    .assert_same();
}
