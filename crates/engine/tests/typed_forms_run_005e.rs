//! The differential test of the forms family's anonymous `fallout_shared` units from `005e0830` to
//! `005e9590` (batch forms-033, `engine_typed::forms::run_005e`) against their translations.
//!
//! Worlds are built per unit: a named object with a stand-in vtable slot, a list of items with
//! their names, arrays whose allocator answers, a script variable with its string member, the
//! members of an object whose values the callees answer. Callees outside the typed families are
//! doubles; the leaves and this family are named, so their natives run too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::{run_005e, FORMS};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn set_name_then_slot() {
    Diff::new(entry!(
        0x005e_0830,
        run_005e::set_name_then_slot(Ptr, u32, u8) -> u32
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0x101, 0xff])])
    .setup(|e, case| {
        e.register(0x004f_8ac0, |_, _| Ret::default());
        e.put_vtable(0x0060_0000, &[0; 8]);
        e.mem.set_u32(0x0060_0018, 0x0061_0000);
        e.register(0x0061_0000, |_, a| ret(a[0] ^ 0x55));
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, 0x0060_0000);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn find_item_by_name() {
    Diff::new(entry!(
        0x005e_0860,
        run_005e::find_item_by_name(Ptr, u32, Ptr) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x7000, 0x7100, 0x7200])])
    .setup(|e, case| {
        e.register(0x0040_4dc0, |_, a| u32::from(a[0] != a[1]).into_ret());
        let this = e.mem.alloc(0x120);
        let items = [e.mem.alloc(0xc), e.mem.alloc(0xc)];
        e.mem.set_u32(items[0] + 8, 0x7000);
        e.mem.set_u32(items[1] + 8, 0x7100);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, items[1]);
        e.mem.set_u32(this + 0x10c, items[0]);
        e.mem.set_u32(this + 0x110, second);
        let found = e.mem.alloc(4);
        vec![this, case.word(0), found]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_array() {
    Diff::new(entry!(
        0x005e_0a30,
        run_005e::construct_array(Ptr, u16, u16) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff]), Input::Of(&[0, 2, 0x8000])])
    .setup(|e, case| {
        e.register(0x0096_afc0, |_, a| ret(0x5000 + a[0]));
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn forward_to_store() {
    Diff::new(entry!(
        0x005e_0b80,
        run_005e::forward_to_store(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x0053_7e90, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn store_value_plus_size() {
    Diff::new(entry!(
        0x005e_0ad0,
        run_005e::store_value_plus_size(Ptr, u32, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        e.register(0x0053_7e90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x100);
        e.mem.set_u32(this + 8, 0x180);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn member_difference() {
    Diff::new(entry!(
        0x005e_0b10,
        run_005e::member_difference(Ptr) -> u32
    ))
    .family(&FORMS)
    .setup(|e, _| {
        e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x100);
        e.mem.set_u32(this + 8, 0x180);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn subtract_and_add() {
    Diff::new(entry!(0x005e_0b40, run_005e::subtract(u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0b50, run_005e::add(u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn hand_block_to_router() {
    Diff::new(entry!(
        0x005e_0b60,
        run_005e::hand_block_to_router(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x00c8_5750, |_, _| 0x6000u32.into_ret());
        e.register(0x0053_7e90, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_script_variable() {
    Diff::new(entry!(
        0x005e_28b0,
        run_005e::construct_script_variable(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .setup(|e, _| {
        e.register(0x0040_37b0, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x1234);
        e.mem.set_u32(this + 4, 0xdead);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn zero_script_variable() {
    Diff::new(entry!(
        0x005e_28e0,
        run_005e::zero_script_variable(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x18);
        for offset in (0..0x18).step_by(4) {
            e.mem.set_u32(this + offset, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_script_variable() {
    Diff::new(entry!(
        0x005e_2910,
        run_005e::copy_script_variable(Ptr, u32) -> Ptr
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0x8000_0000, 0x7ff0_0000, 0x3ff0_0000]),
    ])
    .setup(|e, case| {
        e.register(0x0040_37b0, |_, _| Ret::default());
        e.register(0x0050_1c10, |_, _| Ret::default());
        let source = e.mem.alloc(0x20);
        e.mem.set_u32(source, 7);
        e.mem.set_u64(
            source + 8,
            (u64::from(case.word(1)) << 32) | u64::from(case.word(0)),
        );
        e.mem.set_u8(source + 0x10, 1);
        let copy = e.mem.alloc(0x20);
        e.mem.set_u32(copy + 4, 0xdead);
        vec![copy, source]
    })
    .run()
    .assert_same();
}

#[test]
fn script_variable_differs() {
    Diff::new(entry!(
        0x005e_29a0,
        run_005e::script_variable_differs(Ptr, u32) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0x8000_0000, 0x7ff0_0000, 0x3ff0_0000]),
    ])
    .setup(|e, case| {
        e.register(0x0050_1c30, |_, a| u32::from(a[0] != a[1]).into_ret());
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u64(
            b + 8,
            (u64::from(case.word(1)) << 32) | u64::from(case.word(0)),
        );
        vec![a, b]
    })
    .run()
    .assert_same();
}
