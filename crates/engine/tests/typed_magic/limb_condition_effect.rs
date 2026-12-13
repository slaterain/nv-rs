//! The limb condition effects (`magic::limb_condition_effect`) against their translations.
//!
//! What stands in: the allocator, the effect's vtable slot, the base methods, the dynamic cast
//! and the limb settings. The copy and the create reach the unit's constructor, so their tests
//! name the magic family.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, limb_condition_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for &(offset, value) in slots {
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x400);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn constructor_sets_the_vtable_and_the_body_part() {
    Diff::new(entry!(
        0x0080_f060,
        effect::fn_0080f060(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.register(0x0082_ba60, ok);
        vec![e.mem.alloc(0x50), case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_f0a0, effect::limb_condition_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let this = e.mem.alloc(0x50);
            let vtable = e.mem.alloc(0x600);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x44, vtable + 0x44);
            e.register(vtable + 0x44, ok);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.mem.set_u32(this + 0x4c, 0x1b);
            let block = e.mem.alloc(0x50);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_data_copies_the_body_part_into_limb_effects_only() {
    Diff::new(entry!(
        0x0080_f150,
        effect::limb_condition_effect_copy_data(Ptr, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let cast = case.word(0) != 0;
        let target = e.mem.alloc(0x50);
        e.register_double(0x00ec_43fb, move |_, _| ret(if cast { target } else { 0 }));
        e.register(0x0082_bbe0, ok);
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x4c, 0x1b);
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn create_constructs_or_answers_null() {
    Diff::new(entry!(0x0080_f1a0, effect::fn_0080f1a0(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x50);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn modify_actor_value_one_limb_or_all_seven() {
    Diff::new(entry!(
        0x0080_f220,
        effect::limb_condition_effect_modify_actor_value(Ptr, u32, f32, u32)
    ))
    .inputs(&[
        Input::Of(&[0xffff_ffff, 0x1a]),
        Input::F32,
        Input::Word,
        Input::Word,
    ])
    .max_cases(48)
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .setup(|e, case| {
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        let single = e.mem.alloc(4);
        let all = e.mem.alloc(4);
        e.mem.set_f32(single, 3.0);
        e.mem.set_f32(all, 2.0);
        e.register_double(0x0040_3e20, move |_, a| {
            ret(if a[0] == 0x011d_17ac { all } else { single })
        });
        let target = object(
            e,
            &[(0x360, case.word(2)), (0x39c, 0), (0x3a4, 0), (0x3ac, 0)],
        );
        let this = e.mem.alloc(0x100);
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, item);
        let setting = e.mem.alloc(0x60);
        e.mem.set_u32(setting + 0x58, case.word(2) & 3);
        e.register_double(0x0082_5c00, move |_, _| ret(setting));
        e.register(0x0040_3e60, |e, a| ret(e.mem.u32(a[0] + 0x58) & a[1]));
        vec![this, target, case.f32(1).to_bits(), case.word(3)]
    })
    .run()
    .assert_same();
}
