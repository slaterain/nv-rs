//! The effect classes' constructors and destructors (`magic::non_actor_magic`,
//! `magic::open_effect` and `magic::value_modifier_effect`) against their translations.
//!
//! What stands in: the base classes' constructors and destructors, the list helpers, the
//! allocator, the entries' virtual slots and the setting getters. The vtable stores and the
//! field writes are compared in memory.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::{self, non_actor_magic as non_actor, open_effect, value_modifier_effect};

/// The exe's globals and the slots of the test's objects.
const PLAYER: u32 = 0x011d_ea3c;
const DESTRUCTOR_FLAG_OBJECT: u32 = 0x011c_3f2c;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_IS_PROJECTILE: u32 = 0x224;
const SLOT_DROP_CASTER: u32 = 0x314;
/// `__RTDynamicCast`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;

/// The stand-ins' own addresses.
const IS_ACTOR_FN: u32 = 0x0e7f_0000;
const IS_PROJECTILE_FN: u32 = 0x0e7f_0010;
const DROP_CASTER_FN: u32 = 0x0e7f_0020;

/// The callees that run as translations of their own (nothing here): every one this file's native
/// code calls is a stand-in.
fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

#[test]
fn non_actor_caster_constructors() {
    Diff::new(entry!(
        0x0082_5a10,
        non_actor::non_actor_magic_caster_default(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[])
    .setup(|e, _| {
        quiet(e, &[0x0040_ec80, 0x0081_5300]);
        let this = e.mem.alloc(0x24);
        for i in 0..9 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_5ad0,
        non_actor::non_actor_magic_caster_construct(Ptr, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 0x700])])
    .setup(|e, c| {
        quiet(e, &[0x0040_ec80, 0x0081_5300]);
        let this = e.mem.alloc(0x24);
        for i in 0..9 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// An entry object whose three slots answer the actor/projectile tests and the drop.
fn entry_object(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x320);
    e.mem.set_u32(vtable + SLOT_IS_ACTOR, IS_ACTOR_FN);
    e.mem.set_u32(vtable + SLOT_IS_PROJECTILE, IS_PROJECTILE_FN);
    e.mem.set_u32(vtable + SLOT_DROP_CASTER, DROP_CASTER_FN);
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, vtable);
    entry
}

/// The world the caster's destructor and dropping walk: two entries in each list, the player set,
/// and every callee a stand-in. `flag` is what `004226e0` answers.
fn caster_world(e: &mut Engine, flag: u32) {
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.set_global::<u32>(PLAYER, 0x9000);
    e.set_global::<u32>(DESTRUCTOR_FLAG_OBJECT, 0x5000);
    quiet(
        e,
        &[
            0x0042_26e0,
            0x0057_6760,
            0x0081_53b0,
            0x0040_ecb0,
            0x0040_1030,
            0x008c_4f10,
            DROP_CASTER_FN,
            IS_ACTOR_FN,
            IS_PROJECTILE_FN,
        ],
    );
    let actor = entry_object(e);
    let projectile = entry_object(e);
    e.register_double(IS_ACTOR_FN, move |_, a| u32::from(a[0] == actor).into_ret());
    e.register_double(IS_PROJECTILE_FN, move |_, a| {
        u32::from(a[0] == projectile).into_ret()
    });
    e.register(DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(0x0042_26e0, move |_, _| flag.into_ret());
    e.register(0x0071_7e50, |_, _| 0x4000u32.into_ret());
    e.register(0x005b_e5c0, |_, _| 2u32.into_ret());
    e.register(0x005d_e0f0, |_, _| 1u32.into_ret());
    e.register_double(0x0096_8670, move |_, a| {
        (if a[1] == 0 { actor } else { projectile }).into_ret()
    });
    e.call_log = Some(vec![]);
}

#[test]
fn non_actor_caster_deleting_destructor_drops_it() {
    for flag in [0u32, 1] {
        Diff::new(entry!(
            0x0082_5aa0,
            non_actor::non_actor_magic_caster_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(move |e, c| {
            caster_world(e, flag);
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 0x20, 0x6000);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }
    // The destructor alone, and the dropping alone.
    Diff::new(entry!(
        0x0082_5b60,
        non_actor::non_actor_magic_caster_destroy(Ptr)
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[])
    .setup(|e, _| {
        caster_world(e, 0);
        let this = e.mem.alloc(0x24);
        e.mem.set_u32(this + 0x20, 0x6000);
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_5c20,
        non_actor::drop_caster_from_holders(Ptr)
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[])
    .setup(|e, _| {
        caster_world(e, 0);
        vec![e.mem.alloc(0x24)]
    })
    .run()
    .assert_same();
}

#[test]
fn non_actor_target_constructors_and_destructors() {
    let setup = |e: &mut Engine, c: &Case| {
        quiet(e, &[0x0040_ec80, 0x0096_a2d0]);
        let this = e.mem.alloc(0x28);
        for i in 0..10 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this, c.word(0)]
    };
    Diff::new(entry!(
        0x0082_5ea0,
        non_actor::non_actor_magic_target_default(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[])
    .setup(|e, _| {
        quiet(e, &[0x0040_ec80, 0x0096_a2d0]);
        let this = e.mem.alloc(0x28);
        for i in 0..10 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_5fd0,
        non_actor::non_actor_magic_target_construct(Ptr, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 0x7777])])
    .setup(setup)
    .run()
    .assert_same();
    for flags in [0u32, 1] {
        let words: &'static [u32] = if flags == 0 { &[0] } else { &[1] };
        Diff::new(entry!(
            0x0082_5f30,
            non_actor::non_actor_magic_target_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .family(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0, 0x0072_6070])
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            quiet(e, &[0x0046_ffb0, 0x0040_ecb0, 0x0040_1030]);
            vec![e.mem.alloc(0x28), c.word(0)]
        })
        .run()
        .assert_same();
    }
    Diff::new(entry!(
        0x0082_5f60,
        non_actor::non_actor_magic_target_destroy(Ptr)
    ))
    .family(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0, 0x0072_6070])
    .inputs(&[])
    .setup(|e, _| {
        quiet(e, &[0x0046_ffb0, 0x0040_ecb0]);
        vec![e.mem.alloc(0x28)]
    })
    .run()
    .assert_same();
}

#[test]
fn open_effect_constructor_and_factory() {
    Diff::new(entry!(
        0x0082_60b0,
        open_effect::open_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Word,
        Input::Of(&[super::BASE_SPELL]),
        Input::Of(&[super::BASE_EFFECT]),
    ])
    .setup(|e, c| {
        super::base_effect(e);
        let this = e.mem.alloc(0x48);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    for allocation in [true, false] {
        Diff::new(entry!(0x0082_6260, open_effect::open_effect_make(u32, u32, u32) -> u32))
            .family(&magic::MAGIC)
            .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
            .inputs(&[
                Input::Word,
                Input::Of(&[super::BASE_SPELL]),
                Input::Of(&[super::BASE_EFFECT]),
            ])
            .setup(move |e, c| {
                if allocation {
                    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
                } else {
                    e.register(0x0040_1000, |_, _| 0u32.into_ret());
                }
                super::base_effect(e);
                vec![c.word(0), c.word(1), c.word(2)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn value_modifier_effect_constructor() {
    Diff::new(entry!(
        0x0082_ba60,
        value_modifier_effect::value_modifier_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, c| {
        super::base_effect(e);
        e.register_double(0x0040_4390, |_, _| 7i32.into_ret());
        let has_second = c.word(1) != 0;
        let has_flag = c.word(2) != 0;
        e.register_double(0x0040_3e80, move |_, _| u32::from(has_second).into_ret());
        e.register(0x0058_6150, |_, _| 0x2au32.into_ret());
        e.register(0x0040_3ea0, |_, _| 0x10u32.into_ret());
        e.register_double(0x0040_3e60, move |_, a| {
            u32::from(a[1] == 0x100 && has_flag).into_ret()
        });
        let this = e.mem.alloc(0x4c);
        let effect = e.mem.alloc(0x4c);
        e.mem.set_u32(effect + 0x14, 0x500);
        vec![this, c.word(0), super::BASE_SPELL, effect]
    })
    .run()
    .assert_same();
}
