//! Differential tests for the blend interpolator: its items, array, streams and strings.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{blend_interp, ANIMATION};

/// The item size and the test vtables (objects, streams).
const ITEM_SIZE: u32 = 0x18;
const OBJECT_VTABLE: u32 = 0x7000_0000;
const STREAM_VTABLE: u32 = 0x7000_0100;
const SINGLE_VTABLE: u32 = 0x7000_0200;
/// The vtable slots' doubles.
const RELEASE: u32 = 0x7200_0004;
const CLONE: u32 = 0x7200_0048;
const SAVE_LINK: u32 = 0x7200_0030;
const ITEM_EQUAL: u32 = 0x7200_005c;
const SINGLE_EQUAL: u32 = 0x7200_015c;
const ITEM_PROCESS_CLONE: u32 = 0x7200_0068;
const ITEM_COLLAPSE: u32 = 0x7200_00bc;
const ITEM_GUARANTEE: u32 = 0x7200_00c4;
const STREAM_READ: u32 = 0x7100_0000;
const STREAM_WRITE: u32 = 0x7100_0010;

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
fn item_constructor_clears_the_interpolator() {
    Diff::new(entry!(
        0x00a370a0,
        blend_interp::interp_array_item_construct(Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        let item = e.mem.alloc(ITEM_SIZE);
        e.mem.set_u32(item, 0x1234);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn item_assignment_counts_and_copies_the_fields() {
    Diff::new(entry!(
        0x00a371f0,
        blend_interp::interp_array_item_assign(Ptr, Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0x3fc0_0000, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
        e.register(RELEASE, |_, _| Ret::default());
        let to = e.mem.alloc(ITEM_SIZE);
        let from = e.mem.alloc(ITEM_SIZE);
        let fresh = counted(e, 1);
        let old = match case.word(0) {
            0 => 0,
            1 => counted(e, 1),
            2 => counted(e, 2),
            _ => fresh,
        };
        let new = if case.word(1) == 0 { 0 } else { fresh };
        e.mem.set_u32(to, old);
        e.mem.set_u32(from, new);
        e.mem.set_u32(from + 4, case.word(2));
        e.mem.set_f32(from + 8, 2.5);
        e.mem.set_u8(from + 0xc, 7);
        e.mem.set_f32(from + 0x10, 3.5);
        e.mem.set_f32(from + 0x14, 4.5);
        vec![to, from]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_sets_the_defaults_and_makes_the_array() {
    Diff::new(entry!(
        0x00a370b0,
        blend_interp::construct(Ptr, u8, f32, u8) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 3])])
    .max_cases(256)
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        e.map(0x0109_6000, 0x1000);
        e.mem.set_f32(0x0109_696c, f32::MIN);
        // The NiInterpolator constructor's last time and the object counter it steps.
        e.map(0x0101_5000, 0x1000);
        e.mem.set_u32(0x0101_5f5c, 0x7f80_0001);
        e.map(0x011f_4000, 0x1000);
        let this = e.mem.alloc(0x30);
        vec![this, case.word(0), case.f32(1).to_bits(), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_the_items_and_frees_the_array() {
    Diff::new(entry!(0x00a37170, blend_interp::destruct(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            array_support(e);
            interlocked(e);
            vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
            e.register(RELEASE, |_, _| Ret::default());
            e.map(0x011f_4000, 0x1000);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this, 0x0109_697c);
            if case.word(0) != 0 {
                let array = item_array(e, 2);
                e.mem.set_u32(this + 0x14, array);
                let first = counted(e, 1);
                let second = counted(e, 2);
                if case.word(1) & 1 != 0 {
                    e.mem.set_u32(array, first);
                }
                if case.word(1) & 2 != 0 {
                    e.mem.set_u32(array + ITEM_SIZE, second);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn add_interp_info_fills_grows_and_updates_the_priorities() {
    Diff::new(entry!(
        0x00a36970,
        blend_interp::add_interp_info(Ptr, Ptr, f32, i8, f32) -> u8
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Of(&[0, 1, 3]),
        Input::F32,
        Input::Of(&[0x05, 0x80, 0x00, 0x85]),
        Input::F32,
        Input::Of(&[0x80, 0x10]),
        Input::Of(&[0x05, 0x80]),
        Input::Flag,
    ])
    .max_cases(256)
    .translation_calls_plainly(&[0x00a371f0])
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE), (0xe8, 0x00a3_7690)]);
        e.register(RELEASE, |_, _| Ret::default());
        e.map(0x011a_8000, 0x1000);
        e.mem
            .set_u8(0x011a_83ff, if case.word(7) == 0 { 0 } else { 2 });
        e.map(0x0109_6000, 0x1000);
        e.mem.set_f32(0x0109_696c, f32::MIN);
        let size = case.word(0) as u8;
        let this = blend(e, size);
        let used = case.word(1);
        for i in 0..u32::from(size) {
            if (used >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 1.0, 1, 1.0);
            }
        }
        e.mem.set_u8(this + 0xe, used.count_ones() as u8);
        e.mem.set_u8(this + 0x10, case.word(5) as u8);
        e.mem.set_u8(this + 0x11, case.word(6) as u8);
        let interpolator = counted(e, 1);
        vec![
            this,
            interpolator,
            case.f32(2).to_bits(),
            case.word(3),
            case.f32(4).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_interp_info_releases_and_recomputes() {
    Diff::new(entry!(
        0x00a36a90,
        blend_interp::remove_interp_info(Ptr, u8)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0b011, 0b101, 0b110, 0b111]),
        Input::Of(&[0, 1, 2, 0x80]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .max_cases(512)
    .setup(|e, case| {
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
        e.register(RELEASE, |_, _| Ret::default());
        e.map(0x0109_6000, 0x1000);
        e.mem.set_f32(0x0109_696c, f32::MIN);
        let size = case.word(0) as u8;
        let this = blend(e, size);
        let present = case.word(2);
        for i in 0..u32::from(size) {
            if (present >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 1.0, i as u8, 1.0);
                let at = e.mem.u32(this + 0x14) + i * ITEM_SIZE;
                e.mem.set_f32(at + 0x14, 5.0 + i as f32);
            }
        }
        e.mem.set_u8(this + 0xe, case.word(4) as u8);
        e.mem.set_u8(this + 0xf, case.word(5) as u8);
        e.mem.set_u8(this + 0x10, case.word(3) as u8);
        e.mem.set_u8(this + 0x11, 0x80);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn collapse_visits_the_single_or_every_item() {
    Diff::new(entry!(0x00a36dc0, blend_interp::collapse(Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[2, 3]),
            Input::Of(&[0b01, 0b11]),
            Input::Flag,
        ])
        .setup(|e, case| {
            vtable(e, OBJECT_VTABLE, &[(0xbc, ITEM_COLLAPSE)]);
            e.register(ITEM_COLLAPSE, |_, _| Ret::default());
            let size = case.word(1) as u8;
            let this = blend(e, size);
            for i in 0..u32::from(size) {
                if (case.word(2) >> i) & 1 != 0 {
                    let object = counted(e, 1);
                    put_item(e, this, i, object, 1.0, 0, 1.0);
                }
            }
            e.mem.set_u8(this + 0xe, case.word(0) as u8);
            let single = if case.word(3) != 0 || case.word(0) == 1 {
                counted(e, 1)
            } else {
                0
            };
            e.mem.set_u32(this + 0x18, single);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn guarantee_time_range_visits_and_quiets_the_times() {
    Diff::new(entry!(
        0x00a36e10,
        blend_interp::guarantee_time_range(Ptr, f32, f32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[2, 3]),
        Input::Of(&[0b01, 0b11]),
        Input::F32,
        Input::F32,
    ])
    .max_cases(256)
    .setup(|e, case| {
        vtable(e, OBJECT_VTABLE, &[(0xc4, ITEM_GUARANTEE)]);
        e.register(ITEM_GUARANTEE, |_, _| Ret::default());
        let size = case.word(1) as u8;
        let this = blend(e, size);
        for i in 0..u32::from(size) {
            if (case.word(2) >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 1.0, 0, 1.0);
            }
        }
        e.mem.set_u8(this + 0xe, case.word(0) as u8);
        let single = counted(e, 1);
        e.mem.set_u32(this + 0x18, single);
        vec![this, case.f32(3).to_bits(), case.f32(4).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_maps_the_single_interpolator() {
    Diff::new(entry!(0x00a36e80, blend_interp::process_clone(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 3])])
        .setup(|e, case| {
            vtable(e, OBJECT_VTABLE, &[(0x68, ITEM_PROCESS_CLONE)]);
            e.register(ITEM_PROCESS_CLONE, |_, _| Ret::default());
            e.register(0x00a5_d430, |_, _| Ret::default());
            let this = blend(e, 2);
            let object = this;
            for i in 0..2u32 {
                if (case.word(3) >> i) & 1 != 0 {
                    let object = counted(e, 1);
                    put_item(e, this, i, object, 1.0, 0, 1.0);
                }
            }
            let single = if case.word(1) != 0 { counted(e, 1) } else { 0 };
            e.mem.set_u32(this + 0x18, single);
            let cloning = e.mem.alloc(0x10);
            let map = e.mem.alloc(0x100);
            e.mem.set_u32(cloning, map);
            let found_this = case.word(0) != 0;
            let found_single = case.word(2) != 0;
            e.register_double(0x00a5_3c30, move |e, a| {
                let key = a[1];
                let answer = if key == object {
                    found_this
                } else {
                    found_single
                };
                e.mem.set_u32(a[2], key.wrapping_add(0x100));
                answer.into_ret()
            });
            vec![this, cloning]
        })
        .local_at(0x00a5_3c30, 2, 4)
        .run()
        .assert_same();
}

#[test]
fn item_equality_compares_interpolators_and_fields() {
    Diff::new(entry!(
        0x00a36f10,
        blend_interp::interp_array_item_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0x3fc0_0000, 0x4040_0000, 0x7fc0_0000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0x3fc0_0000, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        vtable(e, OBJECT_VTABLE, &[(0x5c, ITEM_EQUAL)]);
        let answer = case.word(1) != 0;
        e.register_double(ITEM_EQUAL, move |_, _| answer.into_ret());
        let a = e.mem.alloc(ITEM_SIZE);
        let b = e.mem.alloc(ITEM_SIZE);
        let object = counted(e, 1);
        match case.word(0) {
            1 => e.mem.set_u32(a, object),
            2 => e.mem.set_u32(b, object),
            3 => {
                e.mem.set_u32(a, object);
                e.mem.set_u32(b, object);
            }
            _ => {}
        }
        e.mem.set_f32(a + 4, 1.0);
        e.mem.set_u32(b + 4, case.word(2));
        e.mem.set_f32(a + 8, 2.0);
        e.mem.set_f32(b + 8, 2.0);
        e.mem.set_u8(a + 0xc, 3);
        e.mem.set_u8(b + 0xc, if case.word(3) == 0 { 3 } else { 4 });
        e.mem.set_f32(a + 0x10, 3.5);
        e.mem.set_u32(b + 0x10, case.word(4));
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_visits_the_items_unless_manager_controlled() {
    Diff::new(entry!(
        0x00a36f80,
        blend_interp::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 2]),
        Input::Of(&[0b01, 0b11]),
    ])
    .setup(|e, case| {
        let base = case.word(0) != 0;
        e.register_double(0x00a8_1fe0, move |_, _| base.into_ret());
        vtable(e, OBJECT_VTABLE, &[(0x54, 0x7200_0054)]);
        e.register(0x7200_0054, |_, _| Ret::default());
        let size = case.word(2) as u8;
        let this = blend(e, size);
        for i in 0..u32::from(size) {
            if (case.word(3) >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 1.0, 0, 1.0);
            }
        }
        e.mem
            .set_u8(this + 0xc, if case.word(1) != 0 { 1 } else { 0 });
        vec![this, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_every_member() {
    Diff::new(entry!(
        0x00a36fd0,
        blend_interp::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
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
    .translation_calls_plainly(&[0x00a36f10])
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
        let single_vtable = SINGLE_VTABLE;
        e.mem.set_u32(this, OBJECT_VTABLE);
        e.mem.set_u32(other, OBJECT_VTABLE);
        e.mem.set_u32(single, single_vtable);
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
fn copy_members_clones_the_items_unless_manager_controlled() {
    Diff::new(entry!(
        0x00a37510,
        blend_interp::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE), (0x48, CLONE)]);
        e.register(RELEASE, |_, _| Ret::default());
        let clone = e.mem.alloc(0x20);
        e.mem.set_u32(clone, OBJECT_VTABLE);
        e.mem.set_u32(clone + 4, 1);
        e.register_double(CLONE, move |_, _| clone.into_ret());
        e.register(0x00a5_d450, |_, _| Ret::default());
        e.map(0x0109_6000, 0x1000);
        e.mem.set_f32(0x0109_696c, f32::MIN);
        let size = case.word(1) as u8;
        let this = blend(e, size);
        for i in 0..u32::from(size) {
            if case.word(2) != 0 {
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
            .set_u8(this + 0xc, if case.word(0) != 0 { 1 } else { 0 });
        let destination = e.mem.alloc(0x30);
        vec![this, destination, 0x5000]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a37670,
        blend_interp::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
        e.register(RELEASE, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        e.map(0x011f_4000, 0x1000);
        let this = blend(e, 2);
        let first = counted(e, 1);
        put_item(e, this, 0, first, 1.0, 0, 1.0);
        let second = counted(e, 2);
        put_item(e, this, 1, second, 1.0, 0, 1.0);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn reallocate_arrays_grows_by_the_step() {
    Diff::new(entry!(
        0x00a37690,
        blend_interp::reallocate_arrays(Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 2, 3]),
        Input::Of(&[1, 2, 4]),
        Input::Of(&[0b01, 0b11, 0b10]),
    ])
    .translation_calls_plainly(&[0x00a371f0])
    .setup(|e, case| {
        array_support(e);
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
        e.register(RELEASE, |_, _| Ret::default());
        e.map(0x011a_8000, 0x1000);
        e.mem.set_u8(0x011a_83ff, case.word(0) as u8);
        let size = case.word(1) as u8;
        let this = blend(e, size);
        for i in 0..u32::from(size) {
            if (case.word(2) >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 0.5, 3, 0.75);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn item_load_binary_reads_the_link_and_fields() {
    Diff::new(entry!(
        0x00a377b0,
        blend_interp::interp_array_item_load_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0x0a01_006d, 0x0a01_006e]),
        Input::Of(&[0x8000_0000, 7]),
        Input::Flag,
    ])
    .setup(|e, case| {
        interlocked(e);
        vtable(e, OBJECT_VTABLE, &[(4, RELEASE)]);
        e.register(RELEASE, |_, _| Ret::default());
        let link = counted(e, 1);
        e.register_double(0x00a6_4620, move |_, _| link.into_ret());
        let this = e.mem.alloc(ITEM_SIZE);
        if case.word(2) != 0 {
            let old = counted(e, 1);
            e.mem.set_u32(this, old);
        }
        let version = case.word(0);
        let mut bytes = vec![];
        bytes.extend(1.5f32.to_le_bytes());
        bytes.extend(2.5f32.to_le_bytes());
        if version < 0x0a01_006e {
            bytes.extend(case.word(1).to_le_bytes());
        } else {
            bytes.push(7);
        }
        bytes.extend(3.5f32.to_le_bytes());
        let (stream, _) = stream(e, version, &bytes);
        vec![this, stream]
    })
    .local_at(STREAM_READ, 1, 4)
    .local_at(STREAM_READ, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn item_save_binary_writes_the_link_and_fields() {
    Diff::new(entry!(
        0x00a378d0,
        blend_interp::interp_array_item_save_binary(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0x3fc0_0000, 0x7f80_0001])])
    .setup(|e, case| {
        let (stream, _) = stream(e, 0x1400_0000, &[]);
        vtable(e, STREAM_VTABLE, &[(0x30, SAVE_LINK)]);
        e.mem.set_u32(stream, STREAM_VTABLE);
        e.register(SAVE_LINK, |_, _| Ret::default());
        let at = e.mem.alloc(ITEM_SIZE);
        e.mem.set_u32(at, 0x4444);
        e.mem.set_f32(at + 4, 1.0);
        e.mem.set_f32(at + 8, 0.25);
        e.mem.set_u8(at + 0xc, 9);
        e.mem.set_u32(at + 0x10, case.word(0));
        e.mem.set_f32(at + 0x14, 2.0);
        vec![at, stream]
    })
    .local_at(STREAM_WRITE, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_every_format() {
    Diff::new(entry!(0x00a37980, blend_interp::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0x0a01_0070, 0x0a01_006e, 0x0a01_006c]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(256)
        .setup(|e, case| {
            array_support(e);
            interlocked(e);
            e.register(0x00a5_d610, |_, _| Ret::default());
            let link = counted(e, 1);
            e.register_double(0x00a6_4620, move |_, _| link.into_ret());
            e.map(0x0109_6000, 0x1000);
            e.mem.set_f32(0x0109_696c, f32::MIN);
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
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_everything_unless_manager_controlled() {
    Diff::new(entry!(0x00a37ec0, blend_interp::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .translation_calls_plainly(&[0x00a378d0])
        .setup(|e, case| {
            e.register(0x00a7_24d0, |_, _| Ret::default());
            let (stream, _) = stream(e, 0x1400_0000, &[]);
            vtable(e, STREAM_VTABLE, &[(0x30, SAVE_LINK)]);
            e.mem.set_u32(stream, STREAM_VTABLE);
            e.register(SAVE_LINK, |_, _| Ret::default());
            let size = case.word(1) as u8;
            let this = blend(e, size);
            for i in 0..u32::from(size) {
                let object = counted(e, 1);
                put_item(e, this, i, object, 0.5, 3, 0.75);
            }
            e.mem
                .set_u8(this + 0xc, if case.word(0) != 0 { 1 } else { 0 });
            e.mem.set_u8(this + 0xe, size);
            e.mem.set_u8(this + 0xf, 1);
            e.mem.set_u8(this + 0x10, 3);
            e.mem.set_u8(this + 0x11, 2);
            e.mem.set_f32(this + 0x1c, 0.5);
            e.mem.set_f32(this + 0x20, 1.5);
            e.mem.set_f32(this + 0x24, 2.5);
            e.mem.set_f32(this + 0x28, 3.5);
            e.mem.set_f32(this + 0x2c, 4.5);
            e.mem.set_u32(this + 0x18, 0x5555);
            vec![this, stream]
        })
        .local_at(STREAM_WRITE, 3, 4)
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_lists_the_members_and_the_sequenced_items() {
    Diff::new(entry!(
        0x00a38080,
        blend_interp::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0b01, 0b11]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.register(0x00a5_70b0, |_, _| Ret::default());
        e.map(0x011f_3000, 0x1000);
        e.map(0x011a_8000, 0x1000);
        e.mem.set_u32(0x011f_36fc, 0x0109_6000);
        e.mem.set_u8(0x011a_83ff, 4);
        for maker in [
            0x00a7_d330,
            0x00a7_d410,
            0x00a7_d370,
            0x00a7_d550,
            0x00a7_d4d0,
            0x00a7_d5e0,
        ] {
            e.register(maker, |_, a| a[0].into_ret());
        }
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 0xe, 4);
        e.mem.set_u16(strings + 8, 8);
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let size = case.word(0) as u8;
        let this = blend(e, size);
        e.mem.set_u8(this + 0xc, 3);
        e.mem.set_u8(this + 0xe, 2);
        e.mem.set_u8(this + 0xf, 1);
        e.mem.set_u8(this + 0x10, 0xfe);
        e.mem.set_u8(this + 0x11, 7);
        e.mem.set_f32(this + 0x1c, 0.5);
        e.mem.set_f32(this + 0x24, 1.5);
        e.mem.set_f32(this + 0x28, 2.5);
        for i in 0..u32::from(size) {
            if (case.word(2) >> i) & 1 != 0 {
                let object = counted(e, 1);
                put_item(e, this, i, object, 1.0, 6, 0.25);
                let at = e.mem.u32(this + 0x14) + i * ITEM_SIZE;
                e.mem.set_f32(at + 8, 0.5);
                e.mem.set_f32(at + 0x10, 0.125);
            }
        }
        let holder = case.word(3);
        e.mem
            .set_u32(0x011f_36f4, if holder & 1 != 0 { 0x99 } else { 0 });
        e.mem
            .set_u32(0x011f_36f8, if holder & 2 != 0 { 0x98 } else { 0 });
        let sequence = e.mem.alloc(0xc);
        e.mem.set_u32(sequence + 8, 0x0abc);
        e.register_double(0x00a2_e570, move |_, a| {
            let found = if a[1] == 0x4444 { 0 } else { sequence };
            found.into_ret()
        });
        if case.word(2) & 1 != 0 {
            let at = e.mem.u32(this + 0x14);
            e.mem.set_u32(at, 0x4444);
        }
        vtable(e, OBJECT_VTABLE, &[(0x60, 0x7200_0060)]);
        e.register(0x7200_0060, |_, _| Ret::default());
        vec![this, strings]
    })
    .local_at(0x0096_ae90, 2, 4)
    .run()
    .assert_same();
}
