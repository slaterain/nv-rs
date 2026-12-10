//! The differential tests of the animation family's `BSAnimNoteReceiver`
//! (`engine_typed::animation::anim_note_receiver`) against its translations.
//!
//! The world: a receiver whose array of 8-byte (type, callback) pairs sits at +8 with its data at
//! +4 and 16-bit count at +0xa, doubles of the array's operations over it, and stand-ins for the
//! allocator, the interface's destructor and the callbacks.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation;

const RECEIVER_VTABLE: u32 = 0x0101_fc74;
const ARRAY_COUNT: u32 = 0x0065_8930;
const ARRAY_REMOVE_LAST: u32 = 0x004b_07e0;
const ARRAY_DESTRUCT: u32 = 0x004b_07b0;
const ARRAY_ADD: u32 = 0x0096_a610;
const INTERFACE_DESTRUCT: u32 = 0x004b_0530;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The `typed_call!` addresses that go by address here: their direct branches run in other tests.
const BY_ADDRESS: &[u32] = &[
    0x0087_7a30, // leaf: the array element
    0x0044_ddc0, // leaf: the note's type
    0x0040_1030, // draw: the operator delete
    0x0040_1000, // crt: the operator new
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The array's operations as their bodies do them: data at +4, count at +0xa.
fn array_world(e: &mut Engine) {
    e.register(ARRAY_COUNT, |e, a| ret(u32::from(e.mem.u16(a[0] + 0xa))));
    e.register(ARRAY_REMOVE_LAST, |e, a| {
        let count = u32::from(e.mem.u16(a[0] + 0xa)).wrapping_sub(1);
        e.mem.set_u16(a[0] + 0xa, count as u16);
        ret(e.mem.u32(e.mem.u32(a[0] + 4) + 4 * count))
    });
    e.register(ARRAY_DESTRUCT, |e, a| {
        e.mem.set_u32(0x0300_0000, a[0]);
        Ret::default()
    });
    e.register(ARRAY_ADD, |e, a| {
        let count = u32::from(e.mem.u16(a[0] + 0xa));
        let data = e.mem.u32(a[0] + 4);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(data + 4 * count, value);
        e.mem.set_u16(a[0] + 0xa, (count + 1) as u16);
        Ret::default()
    });
    e.map(0x0300_0000, 0x1000);
}

/// A receiver with `entries` (type, callback) in its array.
fn receiver(e: &mut Engine, entries: &[(u32, u32)]) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this, RECEIVER_VTABLE);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0xc, data);
    e.mem.set_u16(this + 0x12, entries.len() as u16);
    for (i, &(kind, callback)) in entries.iter().enumerate() {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, kind);
        e.mem.set_u32(entry + 4, callback);
        e.mem.set_u32(data + 4 * i as u32, entry);
    }
    this
}

#[test]
fn anim_note_receiver_find_type() {
    Diff::new(entry!(
        0x004b_06b0,
        animation::anim_note_receiver::find_type(u32, u32, u32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0xff]),
        Input::Of(&[0x100, 0x200, 0x300]),
    ])
    .setup(|e, case| {
        array_world(e);
        let this = receiver(e, &[(1, 0x100), (2, 0x200), (1, 0x100), (1, 0x300)]);
        vec![this, case.word(0), case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_add_type() {
    Diff::new(entry!(
        0x004b_05d0,
        animation::anim_note_receiver::add_type(u32, u32, u32) -> bool
    ))
    .translation_calls_plainly(&[0x004b_06b0, 0x004b_0680])
    .goes_by_address(&[OPERATOR_NEW])
    .inputs(&[Input::Of(&[1, 3]), Input::Of(&[0x100, 0x400]), Input::Flag])
    .setup(|e, case| {
        array_world(e);
        let give = case.word(2);
        e.register_double(OPERATOR_NEW, move |e, a| {
            ret(if give != 0 { e.mem.alloc(a[0]) } else { 0 })
        });
        let this = receiver(e, &[(1, 0x100)]);
        vec![this, case.word(0), case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_update() {
    Diff::new(entry!(
        0x004b_0730,
        animation::anim_note_receiver::update(u32, u32)
    ))
    .inputs(&[Input::Of(&[4, 5])])
    .setup(|e, case| {
        array_world(e);
        for callback in [0x0150_0000u32, 0x0150_0100] {
            e.register(callback, |_, _| Ret::default());
        }
        let this = receiver(e, &[(4, 0x0150_0000), (5, 0x0150_0100), (4, 0x0150_0100)]);
        e.mem.set_u32(this + 4, 0x0700_0000);
        let note = e.mem.alloc(0x10);
        e.mem.set_u32(note + 8, case.word(0));
        vec![this, note]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_destructor() {
    Diff::new(entry!(
        0x004b_0480,
        animation::anim_note_receiver::destructor(u32)
    ))
    .goes_by_address(&[OPERATOR_DELETE])
    .translation_calls_plainly(&[0x004b_05b0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        array_world(e);
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        e.register(INTERFACE_DESTRUCT, |_, _| Ret::default());
        let entries = if case.word(0) != 0 {
            &[(1u32, 2u32), (3, 4)][..]
        } else {
            &[][..]
        };
        let this = receiver(e, entries);
        vec![this]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x004b_0580,
        animation::anim_note_receiver::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .goes_by_address(&[OPERATOR_DELETE])
    .translation_calls_plainly(&[0x004b_0480, 0x004b_05b0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        array_world(e);
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        e.register(INTERFACE_DESTRUCT, |_, _| Ret::default());
        let this = receiver(e, &[(1, 2)]);
        vec![this, case.word(0)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_interface_deleting_destructor() {
    Diff::new(entry!(
        0x004b_0550,
        animation::anim_note_receiver::interface_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .goes_by_address(&[OPERATOR_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        e.register(INTERFACE_DESTRUCT, |_, _| Ret::default());
        let object = e.mem.alloc(8);
        vec![object, case.word(0)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_destroy_array() {
    Diff::new(entry!(
        0x004b_05b0,
        animation::anim_note_receiver::destroy_array(Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(ARRAY_DESTRUCT, |_, _| Ret::default());
        vec![case.word(0)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_note_receiver_construct_type() {
    Diff::new(entry!(
        0x004b_0680,
        animation::anim_note_receiver::construct_type(Ptr, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(8);
        vec![this, case.word(0), case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}
