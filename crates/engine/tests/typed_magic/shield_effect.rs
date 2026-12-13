//! `ShieldEffect` (`magic::shield_effect`) against its translation.
//!
//! What stands in: the base `ValueModifierEffect` methods, the effect item's setting getter (a
//! translation of its own, not in a named family), the setting's flag test, the target getter,
//! the actor's virtual slots, the additional-value getter, the allocator and the save game's
//! accessors. The x87 steps run at the thread's precision on both sides.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::{self, shield_effect as shield};

const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const MAGNITUDE: u32 = 0x1c;
const DURATION: u32 = 0x20;
const CASTER: u32 = 0x28;
const SPELL_TYPE: u32 = 0x2c;
const ADDITIONAL_ACTOR_VALUE: u32 = 0x4c;
const COMPARED_DOUBLE: u32 = 0x0101_2060;
const SAVE_GAME: u32 = 0x011d_e45c;
const SLOT_3B4: u32 = 0x3b4;
const SLOT_39C: u32 = 0x39c;
const SLOT_3AC: u32 = 0x3ac;
const ACTOR_3B4_FN: u32 = 0x0ef2_0000;
const ACTOR_39C_FN: u32 = 0x0ef2_0010;
const ACTOR_3AC_FN: u32 = 0x0ef2_0020;
const COPY_DATA_FN: u32 = 0x0ef2_0030;
const IS_ACTOR_FN: u32 = 0x0ef2_0040;

/// A shield effect (magnitude 3.0, duration and spell type from `scenario`, additional value
/// 7) whose target is an actor with slot stand-ins, the effect setting's flag 2 from
/// `scenario`, every callee a stand-in. Answers the effect's and the actor's addresses.
fn world(e: &mut Engine, scenario: u32) -> (u32, u32) {
    super::base_effect(e);
    e.map(0x0101_2000, 0x100);
    e.map(0x011d_e000, 0x1000);
    e.set_global::<f64>(COMPARED_DOUBLE, 0.0);
    e.set_global::<u32>(SAVE_GAME, 0x3000);
    let own_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(own_vtable + 0x44, COPY_DATA_FN);
    let this = e.mem.alloc(0x50);
    e.mem.set_u32(this, own_vtable);
    e.mem.set_u32(this + SPELL, super::BASE_SPELL);
    let effect_item = e.mem.alloc(0x4c);
    e.mem.set_u32(effect_item + 0x14, 0x9100);
    e.mem.set_u32(this + EFFECT, effect_item);
    e.mem.set_f32(this + MAGNITUDE, 3.0);
    let duration: f32 = if scenario & 1 != 0 { 0.0 } else { 5.0 };
    e.mem.set_f32(this + DURATION, duration);
    e.mem.set_u32(this + 0x24, 0xa000);
    e.mem.set_u32(this + CASTER, 0xb000);
    e.mem
        .set_u32(this + SPELL_TYPE, if scenario & 2 != 0 { 4 } else { 0 });
    e.mem.set_u32(this + ADDITIONAL_ACTOR_VALUE, 7);
    let actor_vtable = e.mem.alloc(0x400);
    e.mem.set_u32(actor_vtable + SLOT_3B4, ACTOR_3B4_FN);
    e.mem.set_u32(actor_vtable + SLOT_39C, ACTOR_39C_FN);
    e.mem.set_u32(actor_vtable + SLOT_3AC, ACTOR_3AC_FN);
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, actor_vtable);
    // The magic target 0x94 past the actor: `GetTargetAsActor` gives the actor back.
    let target = actor + 0x94;
    let target_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(target_vtable + 0x0c, IS_ACTOR_FN);
    e.mem.set_u32(target, target_vtable);
    e.mem.set_u32(this + 0x24, target);
    e.register(0x0059_bb30, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register(IS_ACTOR_FN, |_, _| 1u32.into_ret());
    e.register_double(0x0040_3e60, move |_, a| {
        u32::from(a[1] == 2 && scenario & 4 != 0).into_ret()
    });
    e.register(0x0068_a810, |e, a| {
        e.mem.u32(a[0] + ADDITIONAL_ACTOR_VALUE).into_ret()
    });
    e.register(0x0040_3ea0, |_, _| 0x21u32.into_ret());
    e.register(0x0067_3400, |e, a| {
        e.mem.set_u32(a[0] + 0x48, a[1]);
        Ret::default()
    });
    e.register(0x00ec_43fb, |_, a| a[0].into_ret());
    e.register(0x0085_79b0, |_, _| Ret::default());
    e.register(0x0085_79e0, |_, _| Ret::default());
    e.register(0x008d_f040, |_, _| 0x6eu32.into_ret());
    for callee in [
        ACTOR_3B4_FN,
        ACTOR_39C_FN,
        ACTOR_3AC_FN,
        COPY_DATA_FN,
        0x0082_bbe0,
        0x0082_c000,
        0x0082_c660,
        0x0082_c810,
        0x0080_2d90,
        0x0080_2db0,
        0x0080_2dd0,
        0x0040_3e80,
        0x0058_6150,
        0x0040_3ea0,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    (this, actor)
}

#[test]
fn construct_copy_and_make() {
    Diff::new(entry!(
        0x0082_7f20,
        shield::shield_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, c.word(0) & 7);
        let this = e.mem.alloc(0x50);
        let effect = e.mem.alloc(0x4c);
        let effect_list = e.mem.alloc(8);
        e.mem.set_u32(effect + 0x1c, effect_list);
        vec![this, c.word(0), super::BASE_SPELL, effect]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_7fa0, shield::shield_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[])
        .setup(|e, _| {
            let (this, _) = world(e, 0);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_7fa0, shield::shield_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[])
        .setup(|e, _| {
            let (this, _) = world(e, 0);
            e.register(0x0040_1000, |_, _| 0u32.into_ret());
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_80a0, shield::shield_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0);
            e.register(0x0040_1000, |_, _| 0u32.into_ret());
            let effect = e.mem.alloc(0x4c);
            vec![c.word(0), c.word(1), effect]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_data_copies_the_additional_value_to_a_shield() {
    Diff::new(entry!(0x0082_8050, shield::shield_copy_data(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (this, _) = world(e, 0);
            let target = e.mem.alloc(0x50);
            let cast = c.word(0) != 0;
            e.register_double(0x00ec_43fb, move |_, a| {
                if cast {
                    a[0].into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![this, target]
        })
        .run()
        .assert_same();
}

#[test]
fn start_adds_the_magnitude_when_flagged_or_instant() {
    let scenarios: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(0x0082_8120, shield::shield_start(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(scenarios)])
        .setup(|e, c| {
            let (this, _) = world(e, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn update_adds_magnitude_times_seconds() {
    let scenarios: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(0x0082_81b0, shield::shield_update(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(scenarios), Input::F32])
        .setup(|e, c| {
            let (this, _) = world(e, c.word(0));
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_takes_the_magnitude_back_when_flagged() {
    let scenarios: &'static [u32] = &[0, 2, 4, 6];
    Diff::new(entry!(0x0082_8260, shield::shield_finish(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(scenarios)])
        .setup(|e, c| {
            let (this, _) = world(e, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn modify_skips_without_actor_or_for_value_0x4d() {
    let words: &'static [u32] = &[0, 1, 2, 3, 4];
    Diff::new(entry!(
        0x0082_82e0,
        shield::shield_modify_additional_actor_value(Ptr, u32, f32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(words), Input::Of(&[0x7f80_0001])])
    .setup(|e, c| {
        let (this, actor) = world(e, c.word(0));
        let actor = if c.word(0) & 1 != 0 { 0 } else { actor };
        e.mem.set_u32(
            this + ADDITIONAL_ACTOR_VALUE,
            if c.word(0) & 2 != 0 { 0x4d } else { 9 },
        );
        vec![this, actor, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_size_save_and_load_by_version() {
    // Both sides of the 0x6E check: below it nothing extra is saved, from it on it is.
    for version in [0x6du32, 0x6e] {
        let setup = move |e: &mut Engine, _c: &Case| {
            let (this, _) = world(e, 0);
            e.register_double(0x008d_f040, move |_, _| version.into_ret());
            e.register(0x0080_2d90, |_, _| 0xfffeu32.into_ret());
            e.register(0x0080_2db0, |_, _| Ret::default());
            e.register(0x0080_2dd0, |_, _| Ret::default());
            vec![this, 9]
        };
        Diff::new(entry!(0x0082_83a0, shield::shield_get_save_size(Ptr, u32) -> u16))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_83f0, shield::shield_save_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_8430, shield::shield_load_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
    }
}
