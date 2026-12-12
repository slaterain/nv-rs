//! The hits, the kill and resurrection, the combat state and the life state of `engine_typed::ai::actor_p3` (batches ai-005 and ai-006), against
//! their translations in the seeded world of [`super::actor_p3_world`].

use super::actor_p3_world::{
    answer, answer_slot, eax, quiet, st0, Arg, InWorld, ACTOR, GOES_BY_ADDRESS, PROCESS, SPARE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, MAIN_THREAD};
use engine_typed::ai::actor_p3::{self, Actor, HitData};
use std::sync::atomic::{AtomicU32, Ordering};

/// The lip sync words [`actor_p3_life_state`]'s spoken line gave the acquire object.
static LIP_WORDS: AtomicU32 = AtomicU32::new(0);
/// The fallback duration settings [`actor_p3_life_state`]'s spoken line read.
static FALLBACKS: AtomicU32 = AtomicU32::new(0);
/// The controller rumbles [`actor_p3_hits`]'s hit on the player started.
static RUMBLES: AtomicU32 = AtomicU32::new(0);

/// The blocked attack, the combat hit and the hit taken, with its second form.
#[test]
fn actor_p3_hits() {
    Diff::new(entry!(
        0x0089_90a0,
        actor_p3::actor_handle_blocked_attack(Ptr<Actor>, u32, f32, Ptr<Actor>, u32)
    ))
    .in_world(
        0x0089_90a0,
        &[Arg::This, Arg::Word, Arg::Float, Arg::Ptr, Arg::Word],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_9200,
        actor_p3::fn_00899200(Ptr<Actor>, u8, u8)
    ))
    .in_world(0x0089_9200, &[Arg::This, Arg::Byte, Arg::Byte])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_9cb0,
        actor_p3::actor_combat_hit(Ptr<Actor>, Ptr<Actor>, u8, Ptr, u8)
    ))
    .in_world(
        0x0089_9cb0,
        &[Arg::This, Arg::Ptr, Arg::Byte, Arg::Ptr, Arg::Byte],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_a760,
        actor_p3::actor_hit_me(Ptr<Actor>, Ptr<HitData>, u8)
    ))
    .in_world(0x0089_a760, &[Arg::This, Arg::Ptr, Arg::Byte])
    .run()
    .assert_same();
    // The player's hit rumble at the thread's precision (0089cefa..0089cf02): 0.299 * 1000 is
    // 299 milliseconds on the main thread and chops to 298 on the others.
    Diff::new(entry!(
        0x0089_a760,
        actor_p3::actor_hit_me(Ptr<Actor>, Ptr<HitData>, u8)
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .setup(|e, _| {
        quiet(e, 0x0089_a760);
        let [hit, node, cell, time] = SPARE;
        let main = || engine_core::x87::control_word() == MAIN_THREAD;
        e.mem.set_u32(0x011d_ea3c, ACTOR);
        e.mem.set_f32(time, f32::from_bits(0x3e99_1687));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        answer(e, 0x0040_3e20, eax(time));
        answer_slot(e, ACTOR, 0x1d0, eax(node));
        answer(e, 0x008d_6f30, eax(cell));
        answer(e, 0x0045_0ff0, eax(1));
        e.register_double(0x00ec_62c0, move |_, a| {
            let milliseconds = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            if (298.0..300.0).contains(&milliseconds) {
                assert_eq!(
                    milliseconds,
                    if main() {
                        299.0
                    } else {
                        298.999_994_993_209_84
                    }
                );
            }
            eax(milliseconds as u32)
        });
        e.register_double(0x00a2_55b0, move |_, a| {
            assert_eq!(a[3], if main() { 299 } else { 298 });
            RUMBLES.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });
        vec![ACTOR, hit, 0]
    })
    .run()
    .assert_same();
    assert!(RUMBLES.load(Ordering::Relaxed) > 0, "the hit never rumbled");
    Diff::new(entry!(
        0x008a_4af0,
        actor_p3::actor_hit_me_ov2(Ptr<Actor>, Ptr<Actor>, f32, f32, u32, u32)
    ))
    .in_world(
        0x008a_4af0,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Float,
            Arg::Float,
            Arg::Word,
            Arg::Word,
        ],
    )
    .run()
    .assert_same();
}

/// The kill, the resurrection and what each sets on the actor.
#[test]
fn actor_p3_kill_and_resurrect() {
    Diff::new(entry!(
        0x0089_d6f0,
        actor_p3::fn_0089d6f0(Ptr<Actor>, f32, f32, Ptr<Actor>) -> u32
    ))
    .in_world(0x0089_d6f0, &[Arg::This, Arg::Float, Arg::Float, Arg::Ptr])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_d900,
        actor_p3::actor_kill(Ptr<Actor>, Ptr<Actor>, f32)
    ))
    .in_world(0x0089_d900, &[Arg::This, Arg::Ptr, Arg::Float])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_f580, actor_p3::fn_0089f580(Ptr<Actor>)))
        .in_world(0x0089_f580, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_f780,
        actor_p3::actor_resurrect(Ptr<Actor>, u8, u8, u8)
    ))
    .in_world(0x0089_f780, &[Arg::This, Arg::Byte, Arg::Byte, Arg::Byte])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_fb80, actor_p3::fn_0089fb80(Ptr<Actor>, u8)))
        .in_world(0x0089_fb80, &[Arg::This, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_fcf0,
        actor_p3::fn_0089fcf0(Ptr<Actor>, Ptr<Actor>, u32, u8, u32, u8, i32, u32, u32)
    ))
    .in_world(
        0x0089_fcf0,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Word,
            Arg::Byte,
            Arg::Word,
            Arg::Byte,
            Arg::Int,
            Arg::Word,
            Arg::Word,
        ],
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_0250, actor_p3::fn_008a0250(Ptr)))
        .in_world(0x008a_0250, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_0270,
        actor_p3::fn_008a0270(Ptr<Actor>, u8) -> u8
    ))
    .in_world(0x008a_0270, &[Arg::This, Arg::Byte])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_0330,
        actor_p3::fn_008a0330(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_0330, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_0360,
        actor_p3::fn_008a0360(Ptr<Actor>) -> u32
    ))
    .in_world(0x008a_0360, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_03a0, actor_p3::fn_008a03a0(Ptr<Actor>)))
        .in_world(0x008a_03a0, &[Arg::This])
        .run()
        .assert_same();
}

/// The stop of combat, the combat flag and the full restore.
#[test]
fn actor_p3_combat_state() {
    Diff::new(entry!(0x008a_05f0, actor_p3::fn_008a05f0(Ptr<Actor>)))
        .in_world(0x008a_05f0, &[Arg::This])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_0680,
        actor_p3::fn_008a0680(Ptr<Actor>, u32, u32)
    ))
    .in_world(0x008a_0680, &[Arg::This, Arg::Word, Arg::Word])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_06c0,
        actor_p3::actor_stop_combat(Ptr<Actor>, Ptr<Actor>)
    ))
    .in_world(0x008a_06c0, &[Arg::This, Arg::Ptr])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_08c0, actor_p3::fn_008a08c0(Ptr) -> u8))
        .in_world(0x008a_08c0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_08e0,
        actor_p3::actor_clear_in_combat(Ptr<Actor>, u8)
    ))
    .in_world(0x008a_08e0, &[Arg::This, Arg::Byte])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_0960,
        actor_p3::actor_restore_full_health_and_conditions(Ptr<Actor>)
    ))
    .in_world(0x008a_0960, &[Arg::This])
    .run()
    .assert_same();
}

/// The life state, the critical stage and the damage dealt.
#[test]
fn actor_p3_life_state() {
    Diff::new(entry!(
        0x008a_1800,
        actor_p3::actor_set_life_state(Ptr<Actor>, u32)
    ))
    .in_world(0x008a_1800, &[Arg::This, Arg::Word])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_1a40, actor_p3::fn_008a1a40(Ptr<Actor>, u32)))
        .in_world(0x008a_1a40, &[Arg::This, Arg::Word])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_1a70,
        actor_p3::actor_apply_critical_stage(Ptr<Actor>)
    ))
    .in_world(0x008a_1a70, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_1bd0,
        actor_p3::fn_008a1bd0(Ptr<Actor>, Ptr, Ptr, u32, u8, u8, u32, u8) -> u32
    ))
    .in_world(
        0x008a_1bd0,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Ptr,
            Arg::Word,
            Arg::Byte,
            Arg::Byte,
            Arg::Word,
            Arg::Byte,
        ],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_20d0,
        actor_p3::fn_008a20d0(
            Ptr<Actor>,
            u32,
            Ptr,
            u32,
            u32,
            i32,
            u32,
            u32,
            Ptr<Actor>,
            u8,
            u8,
            u8,
            u8,
            u8,
        ) -> f32
    ))
    .in_world(
        0x008a_20d0,
        &[
            Arg::This,
            Arg::Word,
            Arg::Ptr,
            Arg::Word,
            Arg::Word,
            Arg::Int,
            Arg::Word,
            Arg::Word,
            Arg::Ptr,
            Arg::Byte,
            Arg::Byte,
            Arg::Byte,
            Arg::Byte,
            Arg::Byte,
        ],
    )
    .run()
    .assert_same();
    // The playback delay and the lip sync word at the thread's precision (008a29ed..008a29f3,
    // 008a2afc..008a2b26): (0.5 + 1.579) * 1000 is 2079 on the main thread and just under it on
    // the others, and 30.001 * 1000 plus it chops to 32080 and 32079.
    Diff::new(entry!(
        0x008a_20d0,
        actor_p3::fn_008a20d0(
            Ptr<Actor>,
            u32,
            Ptr,
            u32,
            u32,
            i32,
            u32,
            u32,
            Ptr<Actor>,
            u8,
            u8,
            u8,
            u8,
            u8,
        ) -> f32
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .setup(|e, _| {
        quiet(e, 0x008a_20d0);
        let [lip_sync, animation, node, _] = SPARE;
        let main = || engine_core::x87::control_word() == MAIN_THREAD;
        answer(e, 0x008d_8520, eax(PROCESS));
        answer_slot(e, PROCESS, 0x37c, eax(lip_sync));
        answer_slot(e, ACTOR, 0x1d0, eax(node));
        answer_slot(e, ACTOR, 0x1e4, eax(animation));
        answer_slot(e, ACTOR, 0x21c, eax(1));
        answer(e, 0x004d_5a90, st0(f32::from_bits(0x3fca_1cab)));
        answer(e, 0x008a_2d20, st0(0.5));
        answer(e, 0x0045_3700, st0(f32::from_bits(0x41f0_020c)));
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.register_double(0x00ec_62c0, move |_, a| {
            let milliseconds = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            if milliseconds > 2000.0 {
                assert_eq!(
                    milliseconds,
                    if main() {
                        2079.0
                    } else {
                        2_078.999_755_859_375
                    }
                );
            }
            Ret::default()
        });
        answer_slot(e, PROCESS, 0x74c, Ret::default());
        let lip_word = e.mem.u32(e.mem.u32(PROCESS) + 0x74c);
        e.register_double(lip_word, move |_, a| {
            assert_eq!(a[1], if main() { 32080 } else { 32079 });
            LIP_WORDS.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });
        vec![ACTOR, 0x0d00, 0x0e00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();
    assert!(
        LIP_WORDS.load(Ordering::Relaxed) > 0,
        "the lip sync word was never set"
    );
    // The fallback duration at the thread's precision (008a2aa2..008a2ab0): a line with no lip
    // sync length and no sound duration lasts 0.05 + 0.1 * 3, whose product rounds on the main
    // thread first. Only the result shows it, so both bodies' results are compared.
    Diff::new(entry!(
        0x008a_20d0,
        actor_p3::fn_008a20d0(
            Ptr<Actor>,
            u32,
            Ptr,
            u32,
            u32,
            i32,
            u32,
            u32,
            Ptr<Actor>,
            u8,
            u8,
            u8,
            u8,
            u8,
        ) -> f32
    ))
    .goes_by_address(GOES_BY_ADDRESS)
    .setup(|e, _| {
        quiet(e, 0x008a_20d0);
        let [lip_sync, animation, node, per_unit] = SPARE;
        answer(e, 0x008d_8520, eax(PROCESS));
        answer_slot(e, PROCESS, 0x37c, eax(lip_sync));
        answer_slot(e, ACTOR, 0x1d0, eax(node));
        answer_slot(e, ACTOR, 0x1e4, eax(animation));
        answer(e, 0x004d_5a90, st0(0.05));
        answer(e, 0x008a_2d20, st0(0.0));
        e.mem.set_f32(per_unit, 0.1);
        e.register_double(0x0040_3e20, move |_, a| {
            if a[0] == 0x011c_d0bc {
                FALLBACKS.fetch_add(1, Ordering::Relaxed);
            }
            eax(per_unit)
        });
        vec![ACTOR, 0x0d00, 0x0e00, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();
    assert!(
        FALLBACKS.load(Ordering::Relaxed) > 0,
        "the fallback duration was never reached"
    );
}
