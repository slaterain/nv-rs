//! The small effect subclasses against their translations: the calm, cure, command
//! creature and command humanoid effects (`magic::calm_effect`, `magic::cure_effect`,
//! `magic::command_creature_effect`, `magic::command_humanoid_effect`).
//!
//! What stands in: the effects' vtable slots, their base-class methods, the target objects
//! and their slots, the level formula, the combat controllers and the RTTI casts. None of
//! these functions reaches another function of a typed family, so the tests name none and
//! can double every callee.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{
    calm_effect, command_creature_effect, command_humanoid_effect, cure_effect,
};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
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

/// An effect of `size` bytes with a vtable whose slot 0x44 is a double.
fn effect(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x60);
    e.mem.set_u32(vtable + 0x44, vtable + 0x44);
    e.register(vtable + 0x44, ok);
    let this = e.mem.alloc(size);
    e.mem.set_u32(this, vtable);
    this
}

// ---- CalmEffect ----

#[test]
fn calm_copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_a930, calm_effect::calm_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = effect(e, 0x4c);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let made = case.word(0) != 0;
            e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
            e.register(0x0080_a900, |_, _| ret(0x9004));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn calm_check_target_asks_the_level_formula() {
    Diff::new(entry!(
        0x0080_a9e0,
        calm_effect::calm_effect_check_target(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .max_cases(64)
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        let actor = object(e, &[(0x22c, case.word(0)), (0x2e8, 0)]);
        let present = case.word(3) != 0;
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        let actor_test = case.word(1);
        e.register_double(0x0049_3bb0, move |_, _| ret(actor_test));
        e.register(0x0049_5460, |_, _| st0(25.0));
        e.register(0x0087_f9f0, |_, _| ret(0x0003_0007));
        let accepted = case.word(2);
        e.register_double(0x0064_94d0, move |_, _| ret(accepted));
        e.register_double(0x0059_bb30, move |_, _| {
            ret(if present { 0x2000 } else { 0 })
        });
        vec![this, if present { 0x2000 } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn calm_start_calms_the_combat_controller() {
    Diff::new(entry!(0x0080_aa90, calm_effect::calm_effect_start(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let actor = object(e, &[(0x428, 0x4280)]);
            let present = case.word(0) != 0;
            e.register_double(0x0059_bb30, move |_, _| {
                ret(if present { 0x2000 } else { 0 })
            });
            e.register_double(0x0082_2b40, move |_, _| ret(actor));
            e.register(0x0082_c000, ok);
            e.register(0x0098_07d0, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn calm_update_dispels_when_the_target_stops_being_calm() {
    Diff::new(entry!(
        0x0080_ab10,
        calm_effect::calm_effect_update(Ptr, f32)
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::F32])
    .max_cases(64)
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        let actor = object(e, &[(0x22c, case.word(0)), (0x2e8, 0), (0x428, 0x4280)]);
        e.register(0x0059_bb30, |_, _| ret(0x2000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        let calm = case.word(1);
        e.register_double(0x0047_c850, move |_, _| ret(calm));
        e.register(0x0082_c660, ok);
        e.register(0x0080_4210, ok);
        vec![this, case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn calm_finish_ends_the_combat_controller() {
    Diff::new(entry!(0x0080_abf0, calm_effect::calm_effect_finish(Ptr)))
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let actor = object(e, &[(0x428, 0x4280)]);
            e.register(0x0059_bb30, |_, _| ret(0x2000));
            e.register_double(0x0082_2b40, move |_, _| ret(actor));
            e.register(0x0082_c810, ok);
            e.register(0x0048_3710, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- CureEffect ----

#[test]
fn cure_copy_picks_the_constructor_by_the_word_at_4c() {
    Diff::new(entry!(0x0080_c0f0, cure_effect::cure_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let this = effect(e, 0x50);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.mem.set_u32(this + 0x48, 0x48);
            e.mem
                .set_u32(this + 0x4c, if case.word(0) != 0 { 7 } else { 0xffff_ffff });
            let made = case.word(1) != 0;
            e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
            e.register(0x0080_c070, |_, _| ret(0x9004));
            e.register(0x0080_c0b0, |_, _| ret(0x9004));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn cure_start_cures_by_kind_or_dispels_by_word() {
    Diff::new(entry!(0x0080_c210, cure_effect::cure_effect_start(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = effect(e, 0x50);
            e.mem.set_u32(this + 0x48, 0x48);
            e.mem
                .set_u32(this + 0x4c, if case.word(0) != 0 { 9 } else { 0xffff_ffff });
            e.register(0x0059_bb30, |_, _| ret(0x7000));
            e.register(0x0082_4630, ok);
            e.register(0x0082_4800, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- CommandCreatureEffect ----

#[test]
fn command_creature_copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(
        0x0080_b3a0,
        command_creature_effect::command_creature_effect_copy(Ptr) -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = effect(e, 0x48);
        e.mem.set_u32(this + 8, 0x08);
        e.mem.set_u32(this + 0xc, 0x0c);
        e.mem.set_u32(this + 0x28, 0x28);
        let made = case.word(0) != 0;
        e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
        e.register(0x0080_b370, |_, _| ret(0x9004));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn command_creature_check_target_needs_a_creature_and_the_level_formula() {
    Diff::new(entry!(
        0x0080_b450,
        command_creature_effect::command_creature_effect_check_target(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        let actor = object(e, &[(0x21c, case.word(0))]);
        let present = case.word(2) != 0;
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0049_5460, |_, _| st0(12.5));
        e.register(0x0087_f9f0, |_, _| ret(0x0001_0009));
        let accepted = case.word(1);
        e.register_double(0x0064_94d0, move |_, _| ret(accepted));
        vec![this, if present { 0x2000 } else { 0 }]
    })
    .run()
    .assert_same();
}

// ---- CommandHumanoidEffect ----

#[test]
fn command_humanoid_copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(
        0x0080_bac0,
        command_humanoid_effect::command_humanoid_effect_copy(Ptr) -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = effect(e, 0x48);
        e.mem.set_u32(this + 8, 0x08);
        e.mem.set_u32(this + 0xc, 0x0c);
        e.mem.set_u32(this + 0x28, 0x28);
        let made = case.word(0) != 0;
        e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
        e.register(0x0080_ba90, |_, _| ret(0x9004));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn command_humanoid_check_target_needs_a_free_character() {
    Diff::new(entry!(
        0x0080_bb70,
        command_humanoid_effect::command_humanoid_effect_check_target(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        let character = object(e, &[(0x360, case.word(1))]);
        let cast = case.word(0) != 0;
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if cast { character } else { 0 })
        });
        e.register(0x0049_5460, |_, _| st0(3.0));
        e.register(0x0087_f9f0, |_, _| ret(4));
        let accepted = case.word(2);
        e.register_double(0x0064_94d0, move |_, _| ret(accepted));
        vec![this, 0x2000]
    })
    .run()
    .assert_same();
}
