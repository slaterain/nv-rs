//! The command effects (`magic::command_effect`) against their translations.
//!
//! What stands in: the actor's and commander's vtable slots and their `008d8520` objects, the
//! package helpers, the caster and target getters and the effect's own vtable slot. The start,
//! update and finish reach their unit's own functions, so their tests name the magic family;
//! every test that reads through the leaf getters names the leaf family.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, command_effect as effect};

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

struct Rig {
    this: u32,
    actor: u32,
    commander: u32,
}

/// An actor and a commander with their `008d8520` objects (slots +0x27c answering the
/// packages given; the actor object's +0x52c answering `following`), the actor's slots
/// +0x22c answering `busy`, and an effect whose +0x28 is a caster.
fn rig(
    e: &mut Engine,
    actor_package: u32,
    commander_package: u32,
    following: u32,
    busy: u32,
) -> Rig {
    e.map(0x0101_6000, 0x1000);
    e.map(0x0102_4000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.set_global(0x0101_6410, 100.0f32.to_bits());
    e.set_global(0x0102_4100, (-100.0f32).to_bits());
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x28, 0x7100);
    let this_vtable = e.mem.alloc(0x800);
    e.mem.set_u32(this, this_vtable);
    e.mem.set_u32(this_vtable + 0x2c, 0x0500_002c);
    e.register(0x0500_002c, |_, _| ret(0));
    // The caster at +0x28: its stats object answers 0.
    e.map(0x7100, 0x1000);
    let caster_vtable = e.mem.alloc(0x800);
    e.mem.set_u32(0x7100, caster_vtable);
    e.mem.set_u32(caster_vtable + 0x2c, 0x0500_012c);
    e.register(0x0500_012c, |_, _| ret(0));
    let actor = object(e, &[(0x460, 0), (0x3a0, 0), (0x22c, busy), (0x2e8, 0)]);
    let commander = object(e, &[]);
    let actor_object = object(e, &[(0x528, 0), (0x52c, following), (0x27c, actor_package)]);
    let commander_object = object(e, &[(0x27c, commander_package)]);
    e.mem.set_u32(actor + 0x68, actor_object);
    e.mem.set_u32(commander + 0x68, commander_object);
    e.register(0x0059_bb30, |_, _| ret(0x7000));
    e.register_double(0x0082_2b40, move |_, _| ret(actor));
    for addr in [
        0x0080_3e80,
        0x0045_34f0,
        0x0049_3bb0,
        0x0041_ca90,
        0x0088_1570,
    ] {
        e.register(addr, ok);
    }
    Rig {
        this,
        actor,
        commander,
    }
}

#[test]
fn forwarder_fn_0080b640_forwards_this_and_the_argument() {
    Diff::new(entry!(0x0080_b640, effect::fn_0080b640(Ptr, u32) -> bool))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            e.register(0x0040_1290, |_, a| (0x100 | (a[1] & 1)).into_ret());
            vec![0x1000, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn command_copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_b590, effect::command_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let made = case.word(0) != 0;
            e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
            e.register(0x0080_b560, |_, _| ret(0x9004));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn command_start_puts_the_actor_under_command() {
    Diff::new(entry!(0x0080_b660, effect::command_effect_start(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let rig = rig(e, 0, 0x2700, 0, 0);
            vec![rig.this]
        })
        .run()
        .assert_same();
}

#[test]
fn command_update_dispels_a_busy_actor_or_keeps_the_command() {
    Diff::new(entry!(0x0080_b6f0, effect::command_effect_update(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let rig = rig(e, 0, 0, case.word(0), case.word(1));
            vec![rig.this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn command_finish_releases_the_actor() {
    Diff::new(entry!(0x0080_b7c0, effect::command_effect_finish(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let rig = rig(e, 0, 0, 0, 0);
            vec![rig.this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0080b8f0_follows_only_when_the_packages_allow() {
    Diff::new(entry!(0x0080_b8f0, effect::fn_0080b8f0(u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .max_cases(64)
        .setup(|e, case| {
            let rig = rig(e, 0x2600, 0x2700, 0, 0);
            if case.word(0) == 0 {
                e.mem.set_u32(rig.actor + 0x68, 0);
            }
            let kind = if case.word(1) != 0 { 0x12 } else { 0x11 };
            e.register_double(0x0041_ca90, move |_, _| ret(kind));
            let actor_test = case.word(2);
            e.register_double(0x0049_3bb0, move |_, _| ret(actor_test));
            let run_once = case.word(3);
            e.register_double(0x0088_1570, move |_, _| ret(run_once));
            vec![rig.actor, rig.commander]
        })
        .run()
        .assert_same();
}

#[test]
fn command_init_sets_the_command_up() {
    Diff::new(entry!(
        0x0080_b850,
        effect::command_effect_init_commanded_actor(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let rig = rig(e, 0, 0x2700, 0, 0);
        if case.word(0) != 0 {
            e.set_global(0x011d_ea3c, rig.commander);
        }
        vec![rig.actor, rig.commander]
    })
    .run()
    .assert_same();
}

#[test]
fn command_cleanup_releases_the_actor() {
    Diff::new(entry!(
        0x0080_b9e0,
        effect::command_effect_cleanup_commanded_actor(u32, u32, u8)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        let rig = rig(e, 0, 0, 0, 0);
        vec![rig.actor, rig.commander, case.word(0)]
    })
    .run()
    .assert_same();
}
