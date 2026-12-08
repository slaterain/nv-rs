//! The differential tests of `NiExtraDataController`'s typed functions
//! (`engine_typed::animation::extra_data_controller`) against their translations: the
//! constructor and destructor, the extra-data lookup, the target and type tests, the stream and
//! clone hooks and the viewer strings, each built here from scratch.
//!
//! What stands in: the reference counts, the base class's constructor, destructor, stream,
//! equality and viewer-string functions, the extra-data lookup, the clone map and pointer
//! assignment, the extra data's name getter and the class's virtual slots. Everything else runs
//! translated on one side and typed on the other.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::extra_data_controller;

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const RTTI: u32 = 0x011f_4218;

/// The object vtable's slots: delete (+4), RTTI (+8), register (+0x20) and compare (+0x5c).
const DELETE_THIS: u32 = 0x0310_0000;
const GET_RTTI: u32 = 0x0310_0010;
const REGISTER_FIXED_STRING: u32 = 0x0310_0020;
const DATA_IS_EQUAL: u32 = 0x0310_0030;

/// The callees.
const BASE_CONSTRUCT: u32 = 0x00a3_8e00;
const BASE_PROCESS_CLONE: u32 = 0x00a3_8f50;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a3_8fe0;
const BASE_IS_EQUAL: u32 = 0x00a3_9030;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_90a0;
const BASE_DESTRUCTOR: u32 = 0x00a6_d290;
const BASE_SET_TARGET: u32 = 0x00a6_d450;
const BASE_POST_LINK_OBJECT: u32 = 0x00a8_9af0;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const EXTRA_DATA_NAME_ADDRESS: u32 = 0x00a6_2660;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FIXED: u32 = 0x00a7_d5e0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

/// The reference counts, one object vtable's slot targets, the empty fixed string and the class
/// RTTI.
fn common(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        word(count)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        word(count)
    });
    e.register(DELETE_THIS, |_, _| Ret::default());
    e.register(GET_RTTI, |_, _| word(0));
    e.register(REGISTER_FIXED_STRING, |_, _| Ret::default());
    e.register(DATA_IS_EQUAL, |_, _| word(1));
    e.map(EMPTY_FIXED_STRING, 4);
    e.set_global(EMPTY_FIXED_STRING, 0x0800u32);
    e.map(RTTI, 4);
    e.mem.set_u32(RTTI, 0x5151);
}

/// An object with a reference count and a vtable whose slots point at the stand-ins.
fn object(e: &mut Engine, count: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 4, DELETE_THIS);
    e.mem.set_u32(vtable + 8, GET_RTTI);
    e.mem.set_u32(vtable + 0x20, REGISTER_FIXED_STRING);
    e.mem.set_u32(vtable + 0x5c, DATA_IS_EQUAL);
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

#[test]
fn constructor_sets_the_class_and_the_empty_name() {
    Diff::new(entry!(
        0x00a5_72a0,
        extra_data_controller::constructor(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        common(e);
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0x1234);
        e.mem.set_u32(this + 0x3c, 0x5678);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_registers_the_name_when_the_base_does() {
    Diff::new(entry!(
        0x00a5_7100,
        extra_data_controller::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        common(e);
        let answer = case.word(0);
        e.register_double(BASE_REGISTER_STREAMABLES, move |_, _| word(answer));
        let this = e.mem.alloc(0x40);
        let stream = object(e, 1);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn process_clone_assigns_the_cloned_extra_data() {
    Diff::new(entry!(
        0x00a5_7150,
        extra_data_controller::process_clone(Ptr, Ptr)
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        common(e);
        e.register(BASE_PROCESS_CLONE, |_, _| Ret::default());
        e.register(POINTER_ASSIGN, |_, _| Ret::default());
        let clone = e.mem.alloc(0x40);
        if case.word(1) != 0 {
            e.mem.set_u32(clone + 0x2c, 0x7100);
        }
        e.register_double(CLONE_MAP_LOOKUP, move |e, a| {
            let found = if a[1] == 0x6600 { 0x6611 } else { clone };
            e.mem.set_u32(a[2], found);
            word(1)
        });
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x2c, 0x7000);
        }
        e.mem.set_u32(this + 0x3c, 0x6600);
        let cloning = e.mem.alloc(4);
        e.mem.set_u32(cloning, 0x9900);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_base_extra_data_and_name() {
    Diff::new(entry!(
        0x00a5_71e0,
        extra_data_controller::is_equal(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        common(e);
        let base = case.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| word(base));
        let equal = case.word(2);
        e.register_double(DATA_IS_EQUAL, move |_, _| word(equal));
        let this = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0x900);
        e.mem.set_u32(other + 0x38, 0x900);
        let extra = object(e, 1);
        let other_extra = object(e, 1);
        match case.word(1) {
            0 => {}
            1 => e.mem.set_u32(this + 0x3c, extra),
            2 => e.mem.set_u32(other + 0x3c, other_extra),
            3 => {
                e.mem.set_u32(this + 0x3c, extra);
                e.mem.set_u32(other + 0x3c, other_extra);
            }
            _ => e.mem.set_u32(other + 0x38, 0x901),
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn extra_data_lookup_replaces_the_pointer() {
    Diff::new(entry!(0x00a5_7240, extra_data_controller::fn_00a57240(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            common(e);
            let found = object(e, 0);
            let old = object(e, 2);
            let doomed = object(e, 1);
            let busy = object(e, 3);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x2c, 0x7000);
            let answer = match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 0x3c, old);
                    0
                }
                1 => {
                    e.mem.set_u32(this + 0x3c, doomed);
                    found
                }
                2 => {
                    e.mem.set_u32(this + 0x3c, found);
                    found
                }
                3 => found,
                _ => {
                    e.mem.set_u32(this + 0x3c, busy);
                    found
                }
            };
            e.register_double(GET_EXTRA_DATA, move |_, _| word(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_releases_the_members() {
    Diff::new(entry!(0x00a5_72d0, extra_data_controller::destructor(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            common(e);
            e.register(BASE_DESTRUCTOR, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            let name = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x38, name + 8);
            match case.word(0) {
                0 => {}
                1 => {
                    let extra = object(e, 1);
                    let interpolator = object(e, 2);
                    e.mem.set_u32(this + 0x34, interpolator);
                    e.mem.set_u32(this + 0x3c, extra);
                }
                2 => {
                    let extra = object(e, 2);
                    let interpolator = object(e, 1);
                    e.mem.set_u32(this + 0x34, interpolator);
                    e.mem.set_u32(this + 0x3c, extra);
                    e.mem.set_u32(this + 0x38, 0x0800);
                }
                _ => e.mem.set_u32(this + 0x38, 0x0800),
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn set_target_drops_the_extra_data_and_looks_it_up_again() {
    Diff::new(entry!(
        0x00a5_7330,
        extra_data_controller::set_target(Ptr, Ptr)
    ))
    .inputs(&[Input::Flag])
    .translation_calls_plainly(&[0x00a5_7240])
    .setup(|e, case| {
        common(e);
        e.register(BASE_SET_TARGET, |e, a| {
            e.mem.set_u32(a[0] + 0x2c, a[1]);
            Ret::default()
        });
        let found = object(e, 0);
        e.register_double(GET_EXTRA_DATA, move |_, _| word(found));
        let this = e.mem.alloc(0x40);
        let old = object(e, 1);
        e.mem.set_u32(this + 0x3c, old);
        let target = if case.word(0) != 0 { 0x7000 } else { 0 };
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn post_link_object_looks_up_only_with_a_target() {
    Diff::new(entry!(
        0x00a5_7400,
        extra_data_controller::post_link_object(Ptr, Ptr)
    ))
    .inputs(&[Input::Flag])
    .translation_calls_plainly(&[0x00a5_7240])
    .setup(|e, case| {
        common(e);
        e.register(BASE_POST_LINK_OBJECT, |_, _| Ret::default());
        e.register_double(GET_EXTRA_DATA, |_, _| word(0));
        let this = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x2c, 0x7000);
        }
        vec![this, 0x5000]
    })
    .run()
    .assert_same();
}

#[test]
fn interp_target_is_correct_type_finds_the_named_extra_data() {
    Diff::new(entry!(
        0x00a5_7380,
        extra_data_controller::interp_target_is_correct_type(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        common(e);
        e.register_double(GET_RTTI, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
        e.register_double(EXTRA_DATA_NAME_ADDRESS, |_, a| (a[0] + 8).into_ret());
        let mut target = object(e, 1);
        let derived = e.mem.alloc(8);
        e.mem.set_u32(derived + 4, 0x011f_4304);
        e.mem.set_u32(target + 0x30, derived);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first + 8, 0x910);
        e.mem.set_u32(second + 8, 0x920);
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, first);
        e.mem.set_u32(array + 4, second);
        e.mem.set_u32(target + 0x10, array);
        e.mem.set_u16(target + 0x14, 2);
        let this = e.mem.alloc(0x40);
        match case.word(0) {
            0 => target = 0,
            1 => e.mem.set_u32(this + 0x38, 0x0800),
            2 => {
                e.mem.set_u32(this + 0x38, 0x920);
                e.mem.set_u16(target + 0x14, 0);
            }
            3 => e.mem.set_u32(this + 0x38, 0x920),
            4 => e.mem.set_u32(this + 0x38, 0x930),
            _ => e.mem.set_u32(target + 0x30, 0),
        }
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_adds_the_name_and_the_extra_data_name() {
    Diff::new(entry!(
        0x00a5_7420,
        extra_data_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .setup(|e, _| {
        common(e);
        e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| word(0x7100));
        e.register(NI_GET_VIEWER_STRING_FIXED, |_, _| word(0x7200));
        e.register(STRINGS_GROW, |e, a| {
            let capacity = e.mem.u16(a[0] + 8);
            e.mem.set_u16(a[0] + 8, capacity + a[1] as u16);
            Ret::default()
        });
        e.register(STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa) + 1;
            e.mem.set_u16(a[0] + 0xa, size);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0x940);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 4);
        e.mem.set_u16(strings + 0xa, 4);
        e.mem.set_u16(strings + 0xe, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
