//! The differential tests of the bool timeline interpolator's remaining methods
//! (`engine_typed::animation::bool_timeline`) against their translation: the constructor, the
//! deleting destructor, the factory, the clone and the viewer strings.
//!
//! The world: the exe's constants the class reads (its vtable, RTTI record and the unset bool
//! byte), a reference-counted bool data object whose vtable's delete slot is a no-op, and doubles
//! of the base-class methods, the allocator and the viewer-string helpers the class calls by
//! address.
//!
//! The class moves floats only through the x87 (the base constructor's quieting copies), so every
//! comparison runs bit for bit under both control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::bool_timeline;

/// The class's vtable, RTTI record and size, and the unset bool byte, which the class reads.
const VTABLE: u32 = 0x0109_9fb4;
const RTTI: u32 = 0x011f_4044;
const INVALID_BOOL: u32 = 0x0109_a914;
const THIS_SIZE: u32 = 0x20;
/// The fields the class reads: the data (+0x10).
const DATA: u32 = 0x10;
/// The data object's vtable and its delete slot (4).
const DATA_VTABLE: u32 = 0x0002_0000;
const DELETE_SLOT: u32 = 0x0001_0010;
/// The base-class methods, allocator and viewer-string helpers the class calls by address.
const KEY_BASED_CONSTRUCT: u32 = 0x00a3_ca10;
const KEY_BASED_DESTRUCT: u32 = 0x00a3_ca30;
const BASE_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_BOOL: u32 = 0x00a7_d410;
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The interlocked count changes (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// A scratch word the registered doubles answer from, inside a mapped page.
const SCRATCH: u32 = 0x0300_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's constants, a data vtable whose delete slot is a no-op, and the interlocked count
/// changes.
fn world(e: &mut Engine) {
    for page in [0x0109_9000, 0x0109_a000, 0x011f_4000, SCRATCH] {
        e.map(page, 0x1000);
    }
    e.mem.set_u8(INVALID_BOOL, 2);
    e.mem.set_u32(RTTI, 0x0109_1111);
    e.mem.set_u32(VTABLE, 0x0109_a000);
    let mut slots = vec![0u32; 0x10 / 4];
    slots[1] = DELETE_SLOT;
    e.put_vtable(DATA_VTABLE, &slots);
    e.register(DELETE_SLOT, |_, _| Ret::default());
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
}

/// A reference-counted bool data object (count at +4).
fn bool_data(e: &mut Engine, references: u32) -> u32 {
    let data = e.mem.alloc(0x18);
    e.mem.set_u32(data, DATA_VTABLE);
    e.mem.set_u32(data + 4, references);
    data
}

#[test]
fn bool_timeline_construct_with_data() {
    // The data: none, or a reference-counted object.
    Diff::new(entry!(
        0x00a5_2f00,
        bool_timeline::construct_with_data(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .goes_by_address(&[0x00a5_3280, 0x00a5_3480, 0x00a5_36d0])
    .setup(|e, case| {
        world(e);
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        let data = if case.word(0) == 1 {
            bool_data(e, 3)
        } else {
            0
        };
        let this = e.mem.alloc(THIS_SIZE);
        e.mem.write(this, &[0xcd; THIS_SIZE as usize]);
        vec![this, data]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_timeline_scalar_deleting_destructor() {
    // The data's reference count (0: no data) and the flags.
    Diff::new(entry!(
        0x00a5_2f30,
        bool_timeline::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.register(KEY_BASED_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(THIS_SIZE);
        let data = match case.word(0) {
            0 => 0,
            references => bool_data(e, references - 1),
        };
        e.mem.set_u32(this + DATA, data);
        vec![this, case.word(1)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn bool_timeline_create_clone() {
    // The allocator's answer (a block or nothing), the source data's presence and the cloning
    // word.
    Diff::new(entry!(
        0x00a5_2f80,
        bool_timeline::create_clone(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Of(&[0, 0x9000])])
    .goes_by_address(&[0x00a5_3280, 0x00a5_3480, 0x00a5_36d0])
    .setup(|e, case| {
        world(e);
        // The member copy of the failed allocation writes at address 0.
        e.map(0, 0x1000);
        e.mem.set_u32(SCRATCH, case.word(0));
        e.register(NI_ALLOCATE, |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                e.mem.alloc(a[0])
            } else {
                0
            }
            .into_ret()
        });
        e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(THIS_SIZE);
        let data = if case.word(1) == 1 {
            bool_data(e, 2)
        } else {
            0
        };
        e.mem.set_u32(this + DATA, data);
        vec![this, case.word(2)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bool_timeline_create_object() {
    // The allocator's answer.
    Diff::new(entry!(0x00a5_2fe0, bool_timeline::create_object() -> Ptr))
        .inputs(&[Input::Flag])
        .goes_by_address(&[0x00a5_3280, 0x00a5_3480, 0x00a5_36d0])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SCRATCH, case.word(0));
            e.register(NI_ALLOCATE, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    e.mem.alloc(a[0])
                } else {
                    0
                }
                .into_ret()
            });
            e.register(KEY_BASED_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn bool_timeline_get_viewer_strings() {
    // Whether the strings array is full (the grow path).
    Diff::new(entry!(
        0x00a5_3020,
        bool_timeline::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Flag])
    .goes_by_address(&[0x00a5_3280, 0x00a5_3480, 0x00a5_36d0])
    .setup(|e, case| {
        world(e);
        e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(VIEWER_STRING_BOOL, |_, a| a[1].into_ret());
        e.register(VIEWER_STRING_POINTER, |_, a| a[1].into_ret());
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |_, _| Ret::default());
        let strings = e.mem.alloc(0x20);
        e.mem
            .set_u16(strings + 8, if case.word(0) != 0 { 1 } else { 8 });
        e.mem.set_u16(strings + 0xa, 1);
        e.mem.set_u16(strings + 0xe, 2);
        let this = e.mem.alloc(THIS_SIZE);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
