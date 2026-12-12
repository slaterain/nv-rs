//! The speeds, the detection and the head tracking of `engine_typed::ai::actor_p3` (batch ai-006), against
//! their translations in the seeded world of [`super::actor_p3_world`].

use super::actor_p3_world::{
    answer, answer_slot, eax, quiet, st0, Arg, InWorld, ACTOR, GOES_BY_ADDRESS, PROCESS, SPARE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD};
use engine_typed::ai::actor_p3::{self, Actor};

/// The speeds, and the health and fatigue as fractions.
#[test]
fn actor_p3_speeds_and_percentages() {
    Diff::new(entry!(
        0x0089_3530,
        actor_p3::actor_get_fatigue_percentage(Ptr<Actor>) -> f32
    ))
    .in_world(0x0089_3530, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_3590,
        actor_p3::actor_get_health_percentage(Ptr<Actor>) -> f32
    ))
    .in_world(0x0089_3590, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_0a90, actor_p3::fn_008a0a90(u32) -> f64))
        .in_world(0x008a_0a90, &[Arg::ValueOwner])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_0ad0, actor_p3::fn_008a0ad0(u32) -> f64))
        .in_world(0x008a_0ad0, &[Arg::ValueOwner])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_0b10,
        actor_p3::actor_get_current_speed(Ptr<Actor>) -> f32
    ))
    .in_world(0x008a_0b10, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_0c20,
        actor_p3::fn_008a0c20(Ptr<Actor>) -> f32
    ))
    .in_world(0x008a_0c20, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_0c60,
        actor_p3::fn_008a0c60(Ptr<Actor>) -> f32
    ))
    .in_world(0x008a_0c60, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_0cd0, actor_p3::fn_008a0cd0(u32) -> f64))
        .in_world(0x008a_0cd0, &[Arg::ValueOwner])
        .run()
        .assert_same();
}

/// The detection level against another actor, and the weapon-drawn and package reads.
#[test]
fn actor_p3_detection() {
    Diff::new(entry!(
        0x008a_0d10,
        actor_p3::actor_get_detection_level_against_actor(
            Ptr<Actor>,
            u8,
            Ptr<Actor>,
            Ptr,
            u8,
            u8,
            u32,
            Ptr,
        ) -> i32
    ))
    .in_world(
        0x008a_0d10,
        &[
            Arg::This,
            Arg::Byte,
            Arg::Ptr,
            Arg::Ptr,
            Arg::Byte,
            Arg::Byte,
            Arg::Word,
            Arg::Ptr,
        ],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_16b0,
        actor_p3::fn_008a16b0(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_16b0, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_16d0,
        actor_p3::actor_is_weapon_drawn(Ptr<Actor>) -> u8
    ))
    .in_world(0x008a_16d0, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_1760,
        actor_p3::fn_008a1760(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_1760, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
}

/// The head tracking, the dialogue and greeting reads and the actor's timers.
#[test]
fn actor_p3_head_tracking_and_dialogue() {
    Diff::new(entry!(0x008a_2d20, actor_p3::fn_008a2d20() -> f32))
        .in_world(0x008a_2d20, &[])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_2d40,
        actor_p3::fn_008a2d40(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_2d40, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_2ed0,
        actor_p3::fn_008a2ed0(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_2ed0, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_2fa0,
        actor_p3::fn_008a2fa0(Ptr<Actor>, Ptr) -> u32
    ))
    .in_world(0x008a_2fa0, &[Arg::This, Arg::Ptr])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_30f0, actor_p3::fn_008a30f0() -> u32))
        .in_world(0x008a_30f0, &[])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3100, actor_p3::fn_008a3100(Ptr<Actor>, f32)))
        .in_world(0x008a_3100, &[Arg::This, Arg::Float])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3b30, actor_p3::fn_008a3b30(Ptr<Actor>) -> u8))
        .in_world(0x008a_3b30, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3b50, actor_p3::fn_008a3b50(Ptr) -> f32))
        .in_world(0x008a_3b50, &[Arg::Ptr])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3b70, actor_p3::fn_008a3b70(Ptr, u32, u8)))
        .in_world(0x008a_3b70, &[Arg::Ptr, Arg::Word, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3bd0, actor_p3::fn_008a3bd0(Ptr) -> u8))
        .in_world(0x008a_3bd0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3bf0, actor_p3::fn_008a3bf0(Ptr, u8)))
        .in_world(0x008a_3bf0, &[Arg::Ptr, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3c10, actor_p3::fn_008a3c10() -> f32))
        .in_world(0x008a_3c10, &[])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3c30, actor_p3::fn_008a3c30() -> f32))
        .in_world(0x008a_3c30, &[])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_3c50, actor_p3::fn_008a3c50(Ptr<Actor>, u32)))
        .in_world(0x008a_3c50, &[Arg::This, Arg::Word])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_3ed0,
        actor_p3::fn_008a3ed0(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_3ed0, &[Arg::This])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_40e0,
        actor_p3::fn_008a40e0(Ptr<Actor>, u32) -> u8
    ))
    .in_world(0x008a_40e0, &[Arg::This, Arg::Word])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_46a0, actor_p3::fn_008a46a0(Ptr) -> u8))
        .in_world(0x008a_46a0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_46c0,
        actor_p3::fn_008a46c0(Ptr<Actor>, Ptr<Actor>) -> f32
    ))
    .in_world(0x008a_46c0, &[Arg::This, Arg::Ptr])
    .run()
    .assert_same();
    // Each step of the score rounds at the thread's precision: (1000 - 100.1) / (1000 - 200), and
    // for the actor the acquire object targets (1000 - 200) / 1000 times the timer 0.1 plus one.
    Diff::new(entry!(
        0x008a_46c0,
        actor_p3::fn_008a46c0(Ptr<Actor>, Ptr<Actor>) -> f32
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        quiet(e, 0x008a_46c0);
        let other = SPARE[0];
        let targeted = case.word(0) == 1;
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.register_double(0x0040_3e20, |_, a| eax(a[0] + 4));
        e.mem
            .set_f32(0x011c_d114 + 4, if targeted { 0.0 } else { 200.0 });
        answer(e, 0x0057_23b0, st0(if targeted { 200.0 } else { 100.1 }));
        if targeted {
            answer_slot(e, PROCESS, 0x678, eax(other));
            e.mem.set_f32(ACTOR + 0x158, 0.1);
        }
        vec![ACTOR, other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_4810,
        actor_p3::actor_can_head_track(Ptr<Actor>, Ptr<Actor>, u8) -> u8
    ))
    .in_world(0x008a_4810, &[Arg::This, Arg::Ptr, Arg::Byte])
    .run()
    .assert_same();
}
