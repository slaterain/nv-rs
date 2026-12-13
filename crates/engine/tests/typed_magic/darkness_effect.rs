//! The darkness effects (`magic::darkness_effect`) against their translations.
//!
//! What stands in: the effect's vtable slot, the actor's 3D node and value object, the renderer,
//! the base-class methods and the allocator. The copy and the create reach the unit's
//! constructor, so their tests name the magic family and it runs natively.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, darkness_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable slots answer the given words; each slot's double sits at the slot's
/// own address.
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

/// An actor with a 3D node (slot +0x1d0) and a value object answering `value`; returns the
/// actor and an effect with the value index 0x2a and vtable slot 0x44.
fn rig(e: &mut Engine, value: f64) -> (u32, u32) {
    e.map(0x0101_2000, 0x8000);
    e.set_global(0x0101_7a40, 100.0f64);
    e.set_global(0x0101_2060, 0.0f64);
    e.set_global(0x0101_2070, 1.0f64);
    let actor = object(e, &[(0x1d0, 0x3d00)]);
    let values = object(e, &[]);
    let values_vtable = e.mem.u32(values);
    e.mem.set_u32(actor + 0xa4, values_vtable);
    e.mem.set_u32(values_vtable + 0xc, values_vtable + 0xc);
    e.register_double(values_vtable + 0xc, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
    for addr in [
        0x0082_c000,
        0x0082_c810,
        0x0082_cd10,
        0x0045_34f0,
        0x00b5_5b00,
    ] {
        e.register(addr, ok);
    }
    e.register(0x0059_bb30, |_, _| ret(0x7000));
    e.register_double(0x0082_2b40, move |_, _| ret(actor));
    let this = object(e, &[(0x44, 0)]);
    e.mem.set_u32(this + 0x48, 0x2a);
    (actor, this)
}

#[test]
fn constructor_sets_the_vtable() {
    Diff::new(entry!(
        0x0080_c460,
        effect::fn_0080c460(Ptr, u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.register(0x0082_ba60, ok);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_builds_a_darkness_effect() {
    Diff::new(entry!(0x0080_c4c0, effect::darkness_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let _ = rig(e, 0.0);
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.register(0x0082_ba60, ok);
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_darkens_the_actor_within_0_and_1() {
    Diff::new(entry!(0x0080_c570, effect::darkness_effect_start(Ptr)))
        .inputs(&[Input::F64])
        .max_cases(64)
        .float_sweep(16)
        .setup(|e, case| {
            let (_, this) = rig(e, case.f64(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_darkens_the_actor_again() {
    Diff::new(entry!(0x0080_c650, effect::darkness_effect_finish(Ptr)))
        .inputs(&[Input::F64])
        .max_cases(64)
        .float_sweep(16)
        .setup(|e, case| {
            let (_, this) = rig(e, case.f64(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0080c730_allocates_and_constructs() {
    Diff::new(entry!(
        0x0080_c730,
        effect::fn_0080c730(u32, u32, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        e.register(0x0082_ba60, ok);
        let made = case.word(3) != 0;
        let block = e.mem.alloc(0x4c);
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_darkens_the_actor_node() {
    Diff::new(entry!(
        0x0080_c7b0,
        effect::darkness_effect_finish_init_load_game(Ptr, u32)
    ))
    .inputs(&[Input::F64, Input::Flag])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let (actor, this) = rig(e, case.f64(0));
        let has_node = case.word(1) != 0;
        e.register_double(0x0043_fcd0, move |_, _| {
            ret(if has_node { 0x3e00 } else { 0 })
        });
        vec![this, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_sets_the_actor_node_to_full_darkness() {
    Diff::new(entry!(
        0x0080_c850,
        effect::darkness_effect_revert(Ptr, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let (actor, this) = rig(e, 25.0);
        let has_node = case.word(0) != 0;
        e.register_double(0x0043_fcd0, move |_, _| {
            ret(if has_node { 0x3e00 } else { 0 })
        });
        vec![this, actor]
    })
    .run()
    .assert_same();
}
