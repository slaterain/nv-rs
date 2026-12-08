//! The differential tests of the floats extra data point3 controller
//! (`engine_typed::animation::floats_extra_point3`) against its translations in
//! `engine_gamebryo`'s `nifloatsextradatapoint3controller.rs`: the interpolator type query, the
//! pose interpolator's creation and synchronisation, the controller ID, the factory, the clone,
//! the destructor, the update, the binary load and the viewer strings.
//!
//! The world: the exe's constants (the empty fixed string's handle, the class RTTI, the forced
//! time, the ID format and label); stand-ins for the base-class methods, the allocators, the
//! extra data's get and set, the fixed-string handle, the interlocked count, the viewer-string
//! helpers and the stream read; vtables whose slots answer the virtual calls; and the point3
//! interpolator's construction and pose, which are the animation family's own and run for real.
//!
//! The functions move floats only through the x87 (loads and stores, no arithmetic), so every
//! comparison runs bit for bit under both control words (the animation family is `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, floats_extra_point3};
use std::cell::RefCell;

/// The exe's data the controller reads: the empty fixed string's handle, the class RTTI, the
/// forced time, the ID format and the index label.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const RTTI: u32 = 0x011f_3fc4;
const FORCED_TIME: u32 = 0x0109_6324;
const FORMAT_NAME_INDEX: u32 = 0x0109_9268;
const TEXT_FLOATS_INDEX: u32 = 0x0109_9270;
/// The empty fixed string's handle, and another one.
const EMPTY_HANDLE: u32 = 0x0900_0008;
const OTHER_HANDLE: u32 = 0x0c00_0008;

const ONE: u32 = 0x3f80_0000;
const NAN: u32 = 0x7fc0_0000;
/// `-FLT_MAX`, the invalid marker.
const LOWEST: u32 = 0xff7f_ffff;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// The exe's data pages and the constants the functions read.
fn exe_data(e: &mut Engine) {
    for page in [0x0109_6000, 0x0109_9000, 0x0109_b000, 0x011f_3000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_u32(RTTI, 0x011f_4000);
    e.mem.set_u32(FORCED_TIME, 9.0f32.to_bits());
    e.mem.set_u32(FORMAT_NAME_INDEX, 0x0109_8000);
    e.mem.set_u32(TEXT_FLOATS_INDEX, 0x0109_8004);
}

/// An object of `size` bytes with a vtable of 0x100 bytes whose slots hold `slots`.
fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(vtable.wrapping_add(*slot), *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

#[test]
fn interpolator_is_correct_type_asks_for_point3_values() {
    // The interpolator's answer to its slot 0xb0.
    Diff::new(entry!(
        0x00a4_ead0,
        floats_extra_point3::interpolator_is_correct_type(Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .inputs(&[Input::Of(&[1, 0, 0xffff_ffff])])
    .setup(|e, case| {
        exe_data(e);
        let answer = case.word(0);
        e.register_double(0x00ee_a000, move |_, _| ret(answer));
        let interpolator = object(e, 8, &[(0xb0, 0x00ee_a000)]);
        vec![0, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn create_pose_interpolator_poses_at_the_extra_data_floats() {
    // The allocation succeeds or fails.
    Diff::new(entry!(
        0x00a4_eb50,
        floats_extra_point3::create_pose_interpolator(Ptr<_>, u32) -> u32
    ))
    .inputs(&[Input::Flag])
    .goes_by_address(&[0x00a4_9650])
    .setup(|e, case| {
        exe_data(e);
        let success = case.word(0);
        let block = e.mem.alloc(0x20);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x20);
            ret(if success == 1 { block } else { 0 })
        });
        e.register_double(0x00a8_9020, |_, a| ret_f(f64::from(a[1]) + 0.5));
        e.register(0x00a3_ca10, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 0x3c, 0x6000);
        e.mem.set_u32(this + 0x40, 2);
        vec![this, 0]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn fn_00a4ebd0_builds_the_controller_id() {
    // The ID before: none, the empty string's handle, or another; a name or none.
    Diff::new(entry!(
        0x00a4_ebd0,
        floats_extra_point3::fn_00a4ebd0(Ptr<_>) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        exe_data(e);
        let handles = RefCell::new(vec![0x0a00_0008u32, 0x0b00_0008]);
        e.register_double(0x00a5_b690, move |_, _| {
            let mut handles = handles.borrow_mut();
            ret(if handles.is_empty() {
                0x0d00_0008
            } else {
                handles.remove(0)
            })
        });
        e.register(0x00fd_f1c4, |_, a| ret(a[0].wrapping_sub(1)));
        let text = e.mem.alloc(0x40);
        e.register_double(0x00aa_1070, move |_, _| ret(text));
        e.register(0x00a3_05b0, |_, _| Ret::default());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(
            this + 0x44,
            match case.word(0) {
                0 => 0,
                1 => EMPTY_HANDLE,
                _ => OTHER_HANDLE,
            },
        );
        if case.word(1) == 1 {
            let name = e.mem.alloc(8);
            e.mem.set_cstr(name, b"Bone");
            e.mem.set_u32(this + 0x38, name);
        }
        e.mem.set_u32(this + 0x40, 3);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_copies_the_members() {
    // The allocation succeeds or fails; the index.
    Diff::new(entry!(
        0x00a4_ec80,
        floats_extra_point3::create_clone(Ptr<_>, Ptr<_>) -> u32
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        exe_data(e);
        // The index is written through a null clone when the allocation fails.
        e.map(0, 0x1000);
        let success = case.word(0);
        let block = e.mem.alloc(0x48);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x48);
            ret(if success == 1 { block } else { 0 })
        });
        e.register(0x00a5_72a0, |_, _| Ret::default());
        e.register(0x00c3_12f0, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 0x40, case.word(1));
        vec![this, 0x9000]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn create_object_builds_the_controller() {
    // The allocation succeeds or fails.
    Diff::new(entry!(
        0x00a4_ecd0,
        floats_extra_point3::create_object() -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        exe_data(e);
        let success = case.word(0);
        let block = e.mem.alloc(0x48);
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x48);
            ret(if success == 1 { block } else { 0 })
        });
        e.register(0x00a5_72a0, |_, _| Ret::default());
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_uncounts_the_id() {
    // The flags (bit 0: delete); the ID (the empty string's, another, none).
    Diff::new(entry!(
        0x00a4_ed10,
        floats_extra_point3::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        e.register(0x00fd_f1c4, |_, a| ret(a[0].wrapping_sub(1)));
        e.register(0x00a5_72d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        let id = match case.word(0) >> 1 {
            0 => EMPTY_HANDLE,
            1 => OTHER_HANDLE,
            _ => 0,
        };
        e.mem.set_u32(this + 0x44, id);
        vec![this, case.word(0) & 1]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn synchronize_pose_interpolator_sets_the_cast_interpolator_pose() {
    // The interpolator present or not; the cast answers the pose or null.
    Diff::new(entry!(
        0x00a4_ed50,
        floats_extra_point3::synchronize_pose_interpolator(Ptr<_>, u32, u32)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        exe_data(e);
        // A null pose interpolator still gets the pose written at its start.
        e.map(0, 0x1000);
        e.register_double(0x00a8_9020, |_, a| ret_f(f64::from(a[1]) + 0.5));
        let cast = case.word(1);
        let pose = e.mem.alloc(0x20);
        e.register_double(0x0065_3290, move |_, a| {
            assert_eq!(a[1], 0x011f_3f70);
            ret(if cast == 1 { pose } else { 0 })
        });
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 0x3c, 0x6000);
        e.mem.set_u32(this + 0x40, 1);
        let interpolator = if case.word(0) == 1 { 0x4400 } else { 0 };
        vec![this, interpolator, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn update_writes_the_point_into_the_extra_data() {
    // The flags (inactive, active, forced); the last time; an interpolator or none; the always
    // update and point3 update answers; extra data or none; the update time.
    Diff::new(entry!(
        0x00a4_edd0,
        floats_extra_point3::update(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .local_at(0x00ee_a110, 3, 0xc)
    .inputs(&[
        Input::Of(&[0, 8, 0x28]),
        Input::Of(&[ONE, 0x4040_0000]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[ONE, NAN, LOWEST]),
    ])
    .setup(|e, case| {
        exe_data(e);
        let always = case.word(3);
        let updated = case.word(4);
        e.register_double(0x00ee_a100, move |_, _| ret(always));
        e.register_double(0x00ee_a110, move |e, a| {
            if updated == 1 {
                for k in 0..3u32 {
                    let value = [0x3e80_0000, 0x3fa0_0000, 0x4000_0000][k as usize];
                    e.mem.set_u32(a[3].wrapping_add(4 * k), value);
                }
            }
            ret(updated)
        });
        e.register(0x00a8_9000, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 8, case.word(0));
        e.mem.set_u32(this + 0x20, case.word(1));
        e.mem.set_u32(this + 0x28, 3.5f32.to_bits());
        e.mem.set_u32(this + 0x2c, 0x7000);
        e.mem.set_u32(this + 0x40, 4);
        e.mem
            .set_u32(this + 0x3c, if case.word(5) == 1 { 0x6000 } else { 0 });
        let interpolator = if case.word(2) == 1 {
            object(e, 8, &[(0xd4, 0x00ee_a100), (0x94, 0x00ee_a110)])
        } else {
            0
        };
        e.mem.set_u32(this + 0x34, interpolator);
        let update = e.mem.alloc(8);
        e.mem.set_u32(update, case.word(6));
        vec![this, update]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_index() {
    // The stream position before the read; the bytes it answers.
    Diff::new(entry!(
        0x00a4_ee90,
        floats_extra_point3::load_binary(Ptr<_>, Ptr<_>)
    ))
    .local_at(0x00ee_a200, 3, 4)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        exe_data(e);
        e.register(0x00a5_71a0, |_, _| Ret::default());
        let (position, bytes) = (case.word(0), case.word(1));
        e.register_double(0x00ee_a200, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 4);
            e.mem.set_u32(a[1], 0x11);
            ret(bytes)
        });
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 8, 0x00ee_a200);
        e.mem.set_u32(input + 4, position);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream + 0x24c, input);
        let this = e.mem.alloc(0x48);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_name_and_index() {
    // The array has room or must grow.
    Diff::new(entry!(
        0x00a4_eed0,
        floats_extra_point3::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .local_at(0x0096_ae90, 2, 4)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        exe_data(e);
        e.register(0x00a5_7420, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0xa1));
        e.register(0x00a7_d4d0, |_, _| ret(0xa2));
        e.register_double(0x0096_ad30, |e, a| {
            e.mem
                .set_u16(a[0] + 8, u16::try_from(a[1]).unwrap_or(u16::MAX));
            Ret::default()
        });
        e.register(0x0096_ae90, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 0x40, 7);
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = if case.word(0) == 1 {
            (1u16, 1u16)
        } else {
            (2, 1)
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
