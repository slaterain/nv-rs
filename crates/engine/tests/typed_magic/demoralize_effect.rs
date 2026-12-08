//! The demoralize effects (`magic::demoralize_effect`) against their translations.
//!
//! What stands in: the actor's vtable slots, the caster and target getters, the combat
//! controller, the level formula and the RTTI cast. The finish reaches the leaf family's
//! actor-object getter, so its test names the leaf family.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::demoralize_effect as effect;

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

/// A target actor (the given slots), an effect whose +0x28 is a caster, and the caster actor
/// 0x5100.
fn rig(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
    e.map(0x0101_2000, 0x1000);
    e.set_global(0x0101_2054, (-1.0f32).to_bits());
    let mut all = slots.to_vec();
    all.push((0x434, 0));
    let actor = object(e, &all);
    let this = e.mem.alloc(0x4c);
    e.mem.set_u32(this + 0x28, 0x7100);
    e.register(0x0059_bb30, |_, _| ret(0x7000));
    e.register_double(0x0082_2b40, move |_, _| ret(actor));
    e.register(0x0081_5410, |_, _| ret(0x5100));
    for addr in [0x008d_0600, 0x0088_1680, 0x008a_6730] {
        e.register(addr, ok);
    }
    (actor, this)
}

#[test]
fn copy_carries_the_started_byte() {
    Diff::new(entry!(0x0080_c8d0, effect::demoralize_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .expect_stops(|case| case.word(0) == 0)
        .setup(|e, case| {
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.mem.set_u8(this + 0x48, 1);
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0080_c890, |_, a| a[0].into_ret());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn check_target_accepts_creatures_and_others_unless_00608d80() {
    Diff::new(entry!(
        0x0080_c980,
        effect::demoralize_effect_check_target(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .max_cases(64)
    .setup(|e, case| {
        let (_, this) = rig(e, &[(0x22c, 0), (0x2e8, 0)]);
        e.register(0x0049_5460, |_, _| Ret {
            st0: 30.0,
            ..Ret::default()
        });
        e.register(0x0087_f9f0, |_, _| ret(5));
        let accepted = case.word(1);
        e.register_double(0x0064_94d0, move |_, _| ret(accepted));
        let creature = case.word(2) != 0;
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if creature { 0x2000 } else { 0 })
        });
        let npc_test = case.word(3);
        e.register_double(0x0060_8d80, move |_, _| ret(npc_test));
        let present = case.word(0) != 0;
        vec![this, if present { 0x2000 } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn start_sets_a_controller_or_makes_the_actor_flee() {
    Diff::new(entry!(0x0080_ca50, effect::demoralize_effect_start(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let controller = if case.word(0) != 0 { 0x4280 } else { 0 };
            let (_, this) = rig(e, &[(0x428, controller), (0x410, 0)]);
            let fleeing = case.word(1) != 0;
            e.register_double(0x008a_6650, move |_, _| ret(u32::from(fleeing)));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_restores_the_actor() {
    Diff::new(entry!(0x0080_cb60, effect::demoralize_effect_finish(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let (actor, this) = rig(e, &[]);
            e.mem.set_u8(this + 0x48, case.word(0) as u8);
            let actor_test = case.word(1);
            e.register_double(0x0049_3bb0, move |_, _| ret(actor_test));
            let object = object(e, &[(0x33c, 0)]);
            e.mem.set_u32(actor + 0x68, object);
            let fleeing = case.word(2);
            e.register_double(0x008a_6650, move |_, _| ret(fleeing));
            vec![this]
        })
        .run()
        .assert_same();
}
