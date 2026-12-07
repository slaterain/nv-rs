//! Differential tests for the float controller (`NiFloatController`): its binary load and save,
//! destructor, animation keys, clone processing, linking, streamable registration, equality, member
//! copy and viewer strings, each against its translation.
//!
//! The world: the controller object with its float data (+0x38) and a vtable whose slots are
//! stand-ins (`VT_FN + slot`) that log through the call recorder and answer what each case sets;
//! the `NiTimeController` base functions and the stream's link readers are stand-ins too, and
//! `InterlockedIncrement` / `InterlockedDecrement` step the reference counts as the exe's do.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{float_controller, ANIMATION};

/// The stand-in address of vtable slot `slot`: every object's vtable holds `VT_FN + slot`.
const VT_FN: u32 = 0x0270_0000;
const VT_SLOTS: u32 = 0x100;

/// `InterlockedIncrement` / `InterlockedDecrement` stand-ins: the count at the argument is
/// stepped and answered.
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

/// A vtable whose slots hold [`VT_FN`] plus the slot offset.
fn vtable(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vtable + slot, VT_FN + slot);
    }
    vtable
}

/// An object of `size` bytes with its own vtable and reference count `count`.
fn object(e: &mut Engine, size: u32, count: u32) -> u32 {
    let vtable = vtable(e);
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

#[test]
fn load_binary_reads_the_data_link() {
    Diff::new(entry!(0x00a5_7970, float_controller::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            e.register(0x00a6_d5e0, |_, _| Ret::default());
            e.register(0x00a6_45b0, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            let stream = e.mem.alloc(0x10);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_releases_the_data() {
    // The float data (none, count 1: the release deletes it, count 2: it stays).
    Diff::new(entry!(0x00a5_7990, float_controller::destructor(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            interlocked(e);
            e.register(0x00a6_d290, |_, _| Ret::default());
            e.register(VT_FN + 4, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            if case.word(0) != 0 {
                let data = object(e, 0x40, case.word(0));
                e.mem.set_u32(this + 0x38, data);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn get_anim_reports_the_data_or_clears_the_outputs() {
    // The float data (none, present) and its count (0, 4, 0xffff).
    Diff::new(entry!(
        0x00a5_79f0,
        float_controller::get_anim(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let count = [0u32, 4, 0xffff][case.word(1) as usize];
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(data + 8, count);
            e.mem.set_u32(data + 0xc, 0x7000 + count);
            e.mem.set_u32(data + 0x10, count >> 1);
            e.mem.set_u8(data + 0x14, count as u8);
            e.mem.set_u32(this + 0x38, data);
        }
        let outputs = e.mem.alloc(12);
        for i in 0..12 {
            e.mem.set_u8(outputs + i, 0xaa);
        }
        vec![this, outputs, outputs + 4, outputs + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_passes_on_to_the_data() {
    // The float data (none, present).
    Diff::new(entry!(
        0x00a5_7a40,
        float_controller::process_clone(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00a6_d0c0, |_, _| Ret::default());
        e.register(VT_FN + 0x68, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let data = object(e, 0x40, 1);
            e.mem.set_u32(this + 0x38, data);
        }
        let cloning = e.mem.alloc(0x10);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn link_object_assigns_the_linked_data() {
    // The old float data (none, count 1, the same as the new one) and the new one (none, an
    // object).
    Diff::new(entry!(0x00a5_7a70, float_controller::link_object(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            interlocked(e);
            e.register(0x00a6_d500, |_, _| Ret::default());
            e.register(VT_FN + 4, |_, _| Ret::default());
            let linked = if case.word(1) == 0 {
                0
            } else {
                object(e, 0x40, 1)
            };
            e.register_double(0x00a6_3430, move |_, _| linked.into_ret());
            let this = e.mem.alloc(0x40);
            let old = match case.word(0) {
                1 => object(e, 0x40, 1),
                2 => linked,
                _ => 0,
            };
            e.mem.set_u32(this + 0x38, old);
            let stream = e.mem.alloc(0x10);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn register_streamables_registers_the_data_after_the_base() {
    // The base's answer (false, true, true in the low byte only).
    Diff::new(entry!(
        0x00a5_7ad0,
        float_controller::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(0x00a6_d0f0, move |_, _| answer.into_ret());
        e.register(VT_FN + 0x54, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        let data = object(e, 0x40, 1);
        e.mem.set_u32(this + 0x38, data);
        let stream = e.mem.alloc(0x10);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_links_the_data() {
    // The float data (an object, none).
    Diff::new(entry!(0x00a5_7b00, float_controller::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00a6_d730, |_, _| Ret::default());
            e.register(VT_FN + 0x30, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            if case.word(0) != 0 {
                let data = object(e, 0x40, 1);
                e.mem.set_u32(this + 0x38, data);
            }
            let stream = object(e, 0x40, 1);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn is_equal_asks_the_data() {
    // The base's answer (false, true, true in the low byte only) and the data's (the same).
    Diff::new(entry!(
        0x00a5_7b20,
        float_controller::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a6_cc80, move |_, _| base.into_ret());
        let answer = case.word(1);
        e.register_double(VT_FN + 0x5c, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        let data = object(e, 0x40, 1);
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(other + 0x38, 0x6100);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_clones_the_data_into_the_destination() {
    // The source float data (none, present); the destination's old one (none, count 1, the
    // clone itself).
    Diff::new(entry!(
        0x00a5_7b50,
        float_controller::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        interlocked(e);
        e.register(0x00a6_cfe0, |_, _| Ret::default());
        e.register(VT_FN + 4, |_, _| Ret::default());
        let clone = object(e, 0x40, 2);
        e.register_double(VT_FN + 0x48, move |_, _| clone.into_ret());
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let data = object(e, 0x40, 1);
            e.mem.set_u32(this + 0x38, data);
        }
        let destination = e.mem.alloc(0x40);
        match case.word(1) {
            1 => {
                let old = object(e, 0x40, 1);
                e.mem.set_u32(destination + 0x38, old);
            }
            2 => e.mem.set_u32(destination + 0x38, clone),
            _ => {}
        }
        vec![this, destination, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_appends_the_class_name_growing_a_full_array() {
    // The array's size (below, at and above its capacity 2) and growth step.
    Diff::new(entry!(
        0x00a5_7bb0,
        float_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_4230, 0x0300_0000);
        e.register(0x00a6_d830, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| (a[0] ^ 0x5555).into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x10, text);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(1) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
