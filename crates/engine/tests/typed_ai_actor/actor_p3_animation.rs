//! The attacks, animation groups, process flags and packages of `engine_typed::ai::actor_p3` (batch ai-005), against
//! their translations in the seeded world of [`super::actor_p3_world`].

use super::actor_p3_world::{
    answer, answer_slot, eax, quiet, st0, Arg, InWorld, ACTOR, GOES_BY_ADDRESS, PROCESS, SPARE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD};
use engine_typed::ai::actor_p3::{self, Actor};
use std::sync::atomic::{AtomicU32, Ordering};

/// The draws of [`actor_p3_animation_groups`]'s queued action 0x11.
static DRAWS: AtomicU32 = AtomicU32::new(0);

/// The queued and started attacks, and the attack state the actor keeps.
#[test]
fn actor_p3_attacks() {
    Diff::new(entry!(
        0x0089_35f0,
        actor_p3::actor_queue_attack(Ptr<Actor>, u32) -> bool
    ))
    .in_world(0x0089_35f0, &[Arg::This, Arg::Word])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_3a40,
        actor_p3::actor_start_attack(Ptr<Actor>, u32) -> bool
    ))
    .in_world(0x0089_3a40, &[Arg::This, Arg::Word])
    .run()
    .assert_same();
    // The two chances add up at the thread's precision before the roll is compared with them (the
    // exe's `fadd` at 00894246): 63 + 1.0000001 against 64 keeps group 0x30 on the main thread and
    // gives 0x3e on the others.
    Diff::new(entry!(
        0x0089_3a40,
        actor_p3::actor_start_attack(Ptr<Actor>, u32) -> bool
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0x30])])
    .setup(|e, case| {
        quiet(e, 0x0089_3a40);
        answer_slot(e, ACTOR, 0x1e4, eax(SPARE[0]));
        answer_slot(e, ACTOR, 0x218, eax(1));
        answer_slot(e, ACTOR + 0xa4, 0x08, eax(63));
        answer_slot(e, PROCESS, 0x3f8, eax(1));
        answer(e, 0x008a_16d0, eax(1));
        e.register_double(0x0040_3e20, |_, a| eax(a[0] + 4));
        for (setting, value) in [
            (0x011d_1380, 10.0f32),
            (0x011d_10f8, 1.0),
            (0x011d_1500, 10.0),
            (0x011d_0a0c, 1.000_000_1 / 63.0),
        ] {
            e.mem.set_f32(setting + 4, value);
        }
        e.mem.set_f32(0x0101_6410, 100.0);
        answer(e, 0x0047_6b70, st0(64.0));
        e.map(0x0119_8000, 0x1000);
        e.register_double(0x0089_7910, |_, a| {
            let main = engine_core::x87::control_word() == MAIN_THREAD;
            assert_eq!(a[1], if main { 0x30 } else { 0x3e });
            Ret::default()
        });
        vec![ACTOR, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_4940, actor_p3::fn_00894940(Ptr<Actor>)))
        .in_world(0x0089_4940, &[Arg::This])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_4d90, actor_p3::fn_00894d90(Ptr<Actor>, u32)))
        .in_world(0x0089_4d90, &[Arg::This, Arg::Word])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_4e90, actor_p3::fn_00894e90(Ptr<Actor>)))
        .in_world(0x0089_4e90, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_4f90,
        actor_p3::fn_00894f90(Ptr<Actor>, u8) -> u32
    ))
    .in_world(0x0089_4f90, &[Arg::This, Arg::Byte])
    .run()
    .assert_same();
}

/// The animations picked by speed, the animation groups and their durations.
#[test]
fn actor_p3_animation_groups() {
    Diff::new(entry!(0x0089_50f0, actor_p3::fn_008950f0(Ptr, f32)))
        .in_world(0x0089_50f0, &[Arg::Ptr, Arg::Float])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_5110,
        actor_p3::actor_pick_animations(Ptr<Actor>, f32, f32)
    ))
    .in_world(0x0089_5110, &[Arg::This, Arg::Float, Arg::Float])
    .run()
    .assert_same();
    // The queued actions the seeded world never answers, each with its sequence finished and a
    // weapon in hand but not drawn: with 0x11 the actor draws it and the queued action is cleared.
    Diff::new(entry!(
        0x0089_5110,
        actor_p3::actor_pick_animations(Ptr<Actor>, f32, f32)
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0x11, 3, 5, 6, 0xb, 0xc])])
    .setup(|e, case| {
        quiet(e, 0x0089_5110);
        let [animation, controller, weapon, form] = SPARE;
        let sequence = 0x0c00;
        answer_slot(e, ACTOR, 0x1e4, eax(animation));
        answer(e, 0x0093_06d0, eax(controller));
        answer(e, 0x0044_ddc0, eax(form));
        answer_slot(e, PROCESS, 0x148, eax(weapon));
        answer_slot(e, PROCESS, 0x3e4, eax(case.word(0)));
        answer_slot(e, PROCESS, 0x3e8, eax(sequence));
        answer(e, 0x008a_6970, eax(1));
        answer(e, 0x0080_41a0, eax(1));
        answer(e, 0x004b_da70, eax(1));
        answer_slot(e, ACTOR, 0x3ec, Ret::default());
        let draw = e.mem.u32(e.mem.u32(ACTOR) + 0x3ec);
        e.register_double(draw, |_, _| {
            DRAWS.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });
        vec![ACTOR, 1.0f32.to_bits(), 1.0f32.to_bits()]
    })
    .run()
    .assert_same();
    assert!(
        DRAWS.load(Ordering::Relaxed) > 0,
        "the weapon was never drawn"
    );
    Diff::new(entry!(0x0089_7890, actor_p3::fn_00897890(Ptr) -> bool))
        .in_world(0x0089_7890, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_78b0, actor_p3::fn_008978b0() -> u32))
        .in_world(0x0089_78b0, &[])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_78c0, actor_p3::fn_008978c0() -> u32))
        .in_world(0x0089_78c0, &[])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_78d0, actor_p3::fn_008978d0(Ptr) -> bool))
        .in_world(0x0089_78d0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_78f0, actor_p3::fn_008978f0(Ptr, u32, u8)))
        .in_world(0x0089_78f0, &[Arg::Ptr, Arg::Int, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_7910,
        actor_p3::actor_get_anim_group(Ptr<Actor>, u32, u32, u8, Ptr) -> u16
    ))
    .in_world(
        0x0089_7910,
        &[Arg::This, Arg::Word, Arg::Word, Arg::Byte, Arg::Ptr],
    )
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_7b30, actor_p3::fn_00897b30(Ptr) -> u32))
        .in_world(0x0089_7b30, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_7b50,
        actor_p3::actor_get_anim_group_duration(Ptr<Actor>, u32) -> f32
    ))
    .in_world(0x0089_7b50, &[Arg::This, Arg::Word])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_7bd0, actor_p3::fn_00897bd0(Ptr<Actor>, u32)))
        .in_world(0x0089_7bd0, &[Arg::This, Arg::Word])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_7de0,
        actor_p3::fn_00897de0(Ptr<Actor>, Ptr, u8, u8, u8, Ptr, Ptr, f32, f32)
    ))
    .in_world(
        0x0089_7de0,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Byte,
            Arg::Byte,
            Arg::Byte,
            Arg::Ptr,
            Arg::Ptr,
            Arg::Float,
            Arg::Float,
        ],
    )
    .run()
    .assert_same();
}

/// The process's flags and timers set through the actor.
#[test]
fn actor_p3_process_flags() {
    Diff::new(entry!(0x0089_8200, actor_p3::fn_00898200(Ptr, u8)))
        .in_world(0x0089_8200, &[Arg::Ptr, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_8250, actor_p3::fn_00898250(Ptr, f32)))
        .in_world(0x0089_8250, &[Arg::Ptr, Arg::Float])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_8280, actor_p3::fn_00898280(Ptr, u8)))
        .in_world(0x0089_8280, &[Arg::Ptr, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_82a0, actor_p3::fn_008982a0(Ptr, u8)))
        .in_world(0x0089_82a0, &[Arg::Ptr, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_8fd0, actor_p3::fn_00898fd0(Ptr) -> bool))
        .in_world(0x0089_8fd0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_8ff0, actor_p3::fn_00898ff0(Ptr<Actor>) -> u8))
        .in_world(0x0089_8ff0, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_9030,
        actor_p3::fn_00899030(Ptr<Actor>) -> u32
    ))
    .in_world(0x0089_9030, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_9060, actor_p3::fn_00899060(Ptr<Actor>, u8)))
        .in_world(0x0089_9060, &[Arg::This, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_90f0,
        actor_p3::fn_008990f0(Ptr<Actor>) -> u32
    ))
    .in_world(0x0089_90f0, &[Arg::This])
    .run()
    .assert_same();
}

/// The avoid and surface packages, and the packages started against another actor.
#[test]
fn actor_p3_packages() {
    Diff::new(entry!(
        0x0089_82c0,
        actor_p3::actor_initiate_avoid_package(Ptr<Actor>, Ptr, f32)
    ))
    .in_world(0x0089_82c0, &[Arg::This, Arg::Ptr, Arg::Float])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_84c0,
        actor_p3::actor_initiate_surface_package(Ptr<Actor>)
    ))
    .in_world(0x0089_84c0, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_85d0, actor_p3::fn_008985d0(Ptr<Actor>)))
        .in_world(0x0089_85d0, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_8650,
        actor_p3::fn_00898650(Ptr<Actor>, Ptr<Actor>, f32)
    ))
    .in_world(0x0089_8650, &[Arg::This, Arg::Ptr, Arg::Float])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_87f0,
        actor_p3::fn_008987f0(Ptr<Actor>, Ptr<Actor>, u32)
    ))
    .in_world(0x0089_87f0, &[Arg::This, Arg::Ptr, Arg::Word])
    .run()
    .assert_same();
}
