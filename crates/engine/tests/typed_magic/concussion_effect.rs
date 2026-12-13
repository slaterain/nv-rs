//! The concussion effects (`magic::concussion_effect`) against their translations.
//!
//! What stands in: the effect's vtable slot, the actor's slots and embedded object, the
//! settings, the image-space modifier, the audio handle, the process object and the allocator.
//! The update reaches its unit's apply check, so its test names the magic family; every test
//! that reads through the leaf getters names the leaf family.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, concussion_effect as effect};

use effect::ConcussionEffect;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable slots point at the addresses `base + slot`, each doubled to
/// answer the given word.
fn object_with_slots(e: &mut Engine, base: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x400);
    for &(slot, answer) in slots {
        e.mem.set_u32(vtable + slot, base + slot);
        e.register_double(base + slot, move |_, _| ret(answer));
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    object
}

#[test]
fn get_concussion_finds_the_modifier_once_when_enabled() {
    Diff::new(entry!(
        0x0080_bfa0,
        effect::tes_image_space_modifier_get_concussion() -> u32
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x0118_a000, 0x1000);
        e.map(0x011c_9000, 0x1000);
        e.mem.set_u8(0x0118_abb1, case.word(0) as u8);
        if case.word(1) != 0 {
            e.set_global(0x011c_9704, 0x1168u32);
        }
        e.register(0x0048_39c0, |_, a| (a[0] + 0x1000).into_ret());
        e.register(0x00ec_43fb, |_, a| (a[0] + 4).into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_constructs_with_caster_spell_effect_and_copies_the_timer() {
    Diff::new(entry!(
        0x0080_bcb0,
        effect::concussion_effect_copy(Ptr<ConcussionEffect>) -> u32
    ))
    .inputs(&[Input::Flag])
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, case| {
        let made = case.word(0) != 0;
        let copy = e.mem.alloc(0x4c);
        e.register_double(0x0040_1000, move |_, _| ret(if made { copy } else { 0 }));
        e.register(0x0080_bc70, |_, a| a[0].into_ret());
        let this = object_with_slots(e, 0x7000, &[(0x44, 0)]);
        e.mem.set_u32(this + 0x28, 0x28);
        e.mem.set_u32(this + 8, 0x08);
        e.mem.set_u32(this + 0xc, 0x0c);
        e.mem.set_u32(this + 0x48, 0x7f80_0001);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn check_target_needs_an_actor_answering_false_twice() {
    Diff::new(entry!(
        0x0080_bd60,
        effect::concussion_effect_check_target(Ptr<ConcussionEffect>, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        let actor = object_with_slots(e, 0x7000, &[(0x22c, case.word(0)), (0x2e8, case.word(1))]);
        let present = case.word(2) != 0;
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        vec![0, if present { 0x10 } else { 0 }]
    })
    .run()
    .assert_same();
}

/// The world of the apply check: the settings, the constants, the player, the actor and the
/// process object.
fn apply_engine(
    e: &mut Engine,
    threshold: f32,
    value: f64,
    embedded: u32,
    slot360: u32,
    resting: u32,
) -> (u32, u32) {
    for page in [
        0x0101_2000,
        0x011d_1000,
        0x011c_f000,
        0x011d_b000,
        0x011d_e000,
        0x0118_a000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    let values = e.mem.alloc(8);
    e.mem.set_f32(values, threshold);
    e.mem.set_u32(values + 4, 0x7f80_0002);
    e.register_double(0x0040_3e20, move |_, a| {
        let address = if a[0] == 0x011d_1ba4 {
            values
        } else {
            values + 4
        };
        address.into_ret()
    });
    e.register_double(0x008b_e870, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
    e.register_double(0x0094_df60, move |_, _| ret(resting));
    e.register(0x0052_99a0, ok);
    e.register(0x0045_3a70, |_, _| ret(0x5555));
    e.register(0x00ad_7550, |_, a| a[1].into_ret());
    e.register(0x00ad_8830, ok);
    e.register(0x0048_3710, ok);
    let process = object_with_slots(e, 0x9000, &[(0x44, 0)]);
    let actor = object_with_slots(e, 0x7000, &[(0x360, slot360)]);
    e.mem.set_u32(actor + 0x68, process);
    let inner_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(inner_vtable + 8, 0x8008);
    e.register_double(0x8008, move |_, _| ret(embedded));
    e.mem.set_u32(actor + 0xa4, inner_vtable);
    e.mem.set_u32(0x011d_ea3c, 0x4444);
    let this = e.mem.alloc(0x4c);
    e.mem.set_f32(this + 0x48, 2.0);
    (this, actor)
}

#[test]
fn apply_triggers_sound_and_reaction() {
    Diff::new(entry!(
        0x0080_be40,
        effect::concussion_effect_check_apply_concussion(Ptr<ConcussionEffect>, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::F32,
        Input::F64,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let (this, actor) = apply_engine(
            e,
            case.f32(0),
            case.f64(1),
            case.word(2),
            case.word(3),
            case.word(4),
        );
        vec![this, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn update_adds_time_and_checks_an_actor_target() {
    Diff::new(entry!(
        0x0080_bdd0,
        effect::concussion_effect_update(Ptr<ConcussionEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::F32, Input::Flag])
    .max_cases(32)
    .float_sweep(8)
    .setup(|e, case| {
        let (this, actor) = apply_engine(e, case.f32(0), 0.0, 0, 0, 0);
        e.mem.set_f32(this + 0x48, case.f32(1));
        e.register(0x0045_34f0, ok);
        let target = case.word(2) != 0;
        e.register_double(0x0059_bb30, move |_, _| {
            ret(if target { 0x3000 } else { 0 })
        });
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        vec![this, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}
