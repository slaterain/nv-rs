//! `TurnUndeadEffect` (`magic::turn_undead_effect`) against its translation.
//!
//! What stands in: the `ActiveEffect` base's save, load and deleted-caster checks, the dispel,
//! the allocator, the target and caster actor getters, the actor's virtual slots and the
//! save/load singleton's writes. The leaf family's one-word getters run as the game's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, turn_undead_effect as turn};

/// The actor's vtable slots the code calls.
const SLOT_22C: u32 = 0x22c;
const SLOT_2E8: u32 = 0x2e8;
const SLOT_428: u32 = 0x428;
const SLOT_434: u32 = 0x434;
const SLOT_33C: u32 = 0x33c;
/// The stand-ins of the actor's slots.
const SLOT_22C_FN: u32 = 0x0ef0_0000;
const SLOT_2E8_FN: u32 = 0x0ef0_0010;
const SLOT_428_FN: u32 = 0x0ef0_0020;
const SLOT_434_FN: u32 = 0x0ef0_0030;
const SLOT_33C_FN: u32 = 0x0ef0_0040;
const IS_ACTOR_FN: u32 = 0x0ef0_0050;
/// `bTurned` (+0x48) and the save/load singleton.
const TURNED: u32 = 0x48;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const ACTIVE_EFFECT_SAVE_GAME: u32 = 0x0080_50d0;
const ACTIVE_EFFECT_LOAD_GAME: u32 = 0x0080_5330;
const SAVE_LOAD_WRITE: u32 = 0x0085_79b0;
const SAVE_LOAD_READ: u32 = 0x0085_79e0;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// An actor whose vtable slots answer through the stand-ins, and the magic target that is
/// 0x94 past it (what `GetTargetAsActor` gives back the actor from).
fn actor(e: &mut Engine) -> (u32, u32) {
    let vtable = e.mem.alloc(0x440);
    for slot in [SLOT_22C, SLOT_2E8, SLOT_428, SLOT_434] {
        e.mem.set_u32(vtable + slot, slot_fn(slot));
    }
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, vtable);
    let holder = actor + 0x94;
    let target_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(target_vtable + 0x0c, IS_ACTOR_FN);
    e.mem.set_u32(holder, target_vtable);
    (actor, holder)
}

fn slot_fn(slot: u32) -> u32 {
    match slot {
        SLOT_22C => SLOT_22C_FN,
        SLOT_2E8 => SLOT_2E8_FN,
        SLOT_428 => SLOT_428_FN,
        _ => SLOT_434_FN,
    }
}

/// The world of `CheckTarget`, `Start`, `Finish` and the saves: the actor slots, the target and
/// caster getters, the effect's words, the save singleton.
fn world(e: &mut Engine, scenario: u32) -> (u32, u32, u32) {
    e.map(0x011d_e000, 0x1000);
    e.set_global::<u32>(SAVE_LOAD_GAME, 0x4444);
    let (actor, holder) = actor(e);
    e.mem.set_u32(actor + 0x10, scenario & 1);
    e.mem
        .set_u32(holder + 0x70, u32::from(scenario & 0x40 == 0));
    e.mem.set_u32(actor + 0x11, (scenario >> 1) & 1);
    e.mem.set_u32(actor + 0x12, (scenario >> 2) & 1);
    e.mem.set_u32(actor + 0x14, 0x5555);
    e.mem.set_u32(actor + 0x68, 0x6666);
    let vtable = e.mem.alloc(0x700);
    e.mem.set_u32(vtable + SLOT_33C, SLOT_33C_FN);
    let process = e.mem.alloc(0x10);
    e.mem.set_u32(process, vtable);
    e.mem.set_u32(actor + 0x68, process);
    let this = e.mem.alloc(0x50);
    e.mem.set_u32(this + 0x24, holder);
    e.mem.set_u32(this + 0x28, holder);
    e.mem
        .set_u8(this + TURNED, u8::from(scenario >> 3 & 1 != 0));
    e.mem.set_u32(this + 0x1c, 0x7777);
    e.register(0x0059_bb30, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(IS_ACTOR_FN, |e, a| e.mem.u32(a[0] + 0x70).into_ret());
    e.register_double(0x0081_5410, move |_, a| {
        if a[0] != 0 { actor } else { 0 }.into_ret()
    });
    e.register_double(SLOT_22C_FN, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register_double(SLOT_2E8_FN, |e, a| e.mem.u32(a[0] + 0x11).into_ret());
    e.register(SLOT_428_FN, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register(SLOT_434_FN, |_, _| Ret::default());
    e.register(SLOT_33C_FN, |_, _| Ret::default());
    e.register(0x0049_5460, |_, _| Ret {
        st0: 25.0,
        ..Ret::default()
    });
    e.register(0x0087_f9f0, |_, _| 0xffff_0007u32.into_ret());
    e.register_double(0x0064_94d0, move |_, _| {
        u32::from((scenario >> 4) & 1 != 0).into_ret()
    });
    e.register_double(0x00ec_43fb, move |_, a| {
        if (scenario >> 5) & 1 != 0 && a[0] != 0 {
            0x1234u32.into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(0x0060_8d80, |e, a| e.mem.u32(a[0] + 0x12).into_ret());
    e.register(0x0049_3bb0, |e, a| e.mem.u32(a[0] + 0x12).into_ret());
    quiet(
        e,
        &[
            0x0080_6200,
            0x0080_4210,
            0x0040_1000,
            0x008d_0600,
            ACTIVE_EFFECT_SAVE_GAME,
            ACTIVE_EFFECT_LOAD_GAME,
            SAVE_LOAD_WRITE,
            SAVE_LOAD_READ,
        ],
    );
    e.call_log = Some(vec![]);
    (this, actor, holder)
}

#[test]
fn check_deleted_caster_dispels() {
    Diff::new(entry!(
        0x0080_ba50,
        turn::turn_undead_check_deleted(Ptr, u32) -> bool
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[7, 8])])
    .setup(|e, c| {
        quiet(e, &[0x0080_6200, 0x0080_4210]);
        let this = e.mem.alloc(0x50);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_and_factory() {
    Diff::new(entry!(
        0x0082_b370,
        turn::turn_undead_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Word,
        Input::Of(&[super::BASE_SPELL]),
        Input::Of(&[super::BASE_EFFECT]),
    ])
    .setup(|e, c| {
        super::base_effect(e);
        let this = e.mem.alloc(0x50);
        e.mem.set_u8(this + TURNED, 0xff);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_b6d0, turn::turn_undead_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[
            Input::Word,
            Input::Of(&[super::BASE_SPELL]),
            Input::Of(&[super::BASE_EFFECT]),
        ])
        .setup(|e, c| {
            super::base_effect(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b6d0, turn::turn_undead_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[
            Input::Word,
            Input::Of(&[super::BASE_SPELL]),
            Input::Of(&[super::BASE_EFFECT]),
        ])
        .setup(|e, c| {
            super::base_effect(e);
            e.register(0x0040_1000, |_, _| 0u32.into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_carries_turned_and_fills_the_copy() {
    Diff::new(entry!(0x0082_b3b0, turn::turn_undead_copy(Ptr) -> u32))
        .family(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[])
        .setup(|e, _| {
            super::base_effect(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let vtable = e.mem.alloc(0x48);
            e.mem.set_u32(vtable + 0x44, 0x0ef1_0000);
            e.register(0x0ef1_0000, |_, _| Ret::default());
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x28, 0xa);
            e.mem.set_u32(this + 8, super::BASE_SPELL);
            e.mem.set_u32(this + 0xc, super::BASE_EFFECT);
            e.mem.set_u8(this + TURNED, 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn check_target_needs_a_turnable_actor() {
    Diff::new(entry!(
        0x0082_b460,
        turn::turn_undead_check_target(Ptr, u32) -> bool
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19,
        0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x30, 0x31, 0x32, 0x33, 0x34,
        0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f,
    ])])
    .setup(|e, c| {
        let (this, _, holder) = world(e, c.word(0));
        let target = if c.word(0) & 0x40 != 0 { 0 } else { holder };
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn start_turns_with_target_and_caster() {
    let scenarios: &'static [u32] = &[0x8, 0x0, 0x8 | 0x1];
    Diff::new(entry!(0x0082_b530, turn::turn_undead_start(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(scenarios)])
        .setup(|e, c| {
            let (this, _, _) = world(e, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_releases_a_turned_target() {
    let scenarios: &'static [u32] = &[0x8 | 0x4, 0x0, 0x8];
    Diff::new(entry!(0x0082_b5e0, turn::turn_undead_finish(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(scenarios)])
        .setup(|e, c| {
            let (this, _, _) = world(e, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_and_load_the_turned_byte() {
    let setup = |e: &mut Engine, _c: &Case| {
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(SAVE_LOAD_GAME, 0x4444);
        quiet(
            e,
            &[
                ACTIVE_EFFECT_SAVE_GAME,
                ACTIVE_EFFECT_LOAD_GAME,
                SAVE_LOAD_WRITE,
                SAVE_LOAD_READ,
            ],
        );
        vec![e.mem.alloc(0x50), 9]
    };
    Diff::new(entry!(0x0082_b750, turn::turn_undead_save_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b780, turn::turn_undead_load_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
}
