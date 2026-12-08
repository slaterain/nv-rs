//! The inventory, gold, talk and small reads of `engine_typed::ai::actor_p3` (batch ai-005), against
//! their translations in the seeded world of [`super::actor_p3_world`].

use super::actor_p3_world::{Arg, InWorld};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, MAIN_THREAD};
use engine_typed::ai::actor_p3::{self, Actor};

/// The gold count and payment, the inventory searches and the picked-up object's removal.
#[test]
fn actor_p3_gold_and_items() {
    Diff::new(entry!(
        0x0089_1d70,
        actor_p3::actor_get_gold_amount(Ptr<Actor>) -> u32
    ))
    .in_world(0x0089_1d70, &[Arg::This])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_1db0,
        actor_p3::actor_has_objects(Ptr<Actor>, u32, u32, u32, u32, u32) -> bool
    ))
    .in_world(
        0x0089_1db0,
        &[
            Arg::This,
            Arg::Word,
            Arg::Word,
            Arg::Word,
            Arg::Word,
            Arg::Word,
        ],
    )
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_1e00,
        actor_p3::fn_00891e00(Ptr<Actor>, Ptr, u32, u8)
    ))
    .in_world(0x0089_1e00, &[Arg::This, Arg::Ptr, Arg::Word, Arg::Byte])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_2460,
        actor_p3::actor_remove_picked_up_object_from_world(Ptr, u8)
    ))
    .in_world(0x0089_2460, &[Arg::Ptr, Arg::Byte])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_24e0,
        actor_p3::actor_pay_gold_to_actor(Ptr<Actor>, u32, u32)
    ))
    .in_world(0x0089_24e0, &[Arg::This, Arg::Word, Arg::Word])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_2520,
        actor_p3::fn_00892520(Ptr<Actor>, Ptr, Ptr, u32)
    ))
    .in_world(0x0089_2520, &[Arg::This, Arg::Ptr, Arg::Ptr, Arg::Word])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_29a0,
        actor_p3::fn_008929a0(Ptr<Actor>, Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .in_world(
        0x0089_29a0,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Ptr,
            Arg::Word,
            Arg::Word,
            Arg::Word,
        ],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_2e90,
        actor_p3::fn_00892e90(Ptr<Actor>, Ptr, u32, Ptr, u32, u32) -> bool
    ))
    .in_world(
        0x0089_2e90,
        &[
            Arg::This,
            Arg::Ptr,
            Arg::Word,
            Arg::Ptr,
            Arg::Word,
            Arg::Word,
        ],
    )
    .run()
    .assert_same();
}

/// Whether to talk to someone, and the package locations remembered at load.
#[test]
fn actor_p3_talk_and_package_locations() {
    Diff::new(entry!(
        0x0089_3190,
        actor_p3::actor_should_talk_to(Ptr<Actor>, Ptr) -> bool
    ))
    .in_world(0x0089_3190, &[Arg::This, Arg::Ptr])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_3340,
        actor_p3::actor_init_package_locations(Ptr<Actor>, u8)
    ))
    .in_world(0x0089_3340, &[Arg::This, Arg::Byte])
    .run()
    .assert_same();
}

/// The random worn armour and the one-word reads and stores of the actor and its process.
#[test]
fn actor_p3_worn_armor_and_small_reads() {
    Diff::new(entry!(0x0089_d5e0, actor_p3::fn_0089d5e0(Ptr) -> bool))
        .in_world(0x0089_d5e0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_d600, actor_p3::fn_0089d600(Ptr) -> Ptr))
        .in_world(0x0089_d600, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_d620, actor_p3::fn_0089d620(Ptr) -> u32))
        .in_world(0x0089_d620, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_d640,
        actor_p3::fn_0089d640(Ptr, u32, u32, u32)
    ))
    .in_world(0x0089_d640, &[Arg::Ptr, Arg::Word, Arg::Word, Arg::Word])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_d670, actor_p3::fn_0089d670(Ptr) -> u8))
        .in_world(0x0089_d670, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_d690, actor_p3::fn_0089d690(Ptr) -> u8))
        .in_world(0x0089_d690, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_d6b0, actor_p3::fn_0089d6b0(Ptr) -> u32))
        .in_world(0x0089_d6b0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_d6d0, actor_p3::fn_0089d6d0(Ptr) -> u32))
        .in_world(0x0089_d6d0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_d8b0,
        actor_p3::actor_get_random_worn_armor(Ptr<Actor>, u8) -> u32
    ))
    .in_world(0x0089_d8b0, &[Arg::This, Arg::Byte])
    .control_words(&[MAIN_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(0x0089_f4e0, actor_p3::fn_0089f4e0(Ptr) -> u32))
        .in_world(0x0089_f4e0, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_f500, actor_p3::fn_0089f500(Ptr) -> u8))
        .in_world(0x0089_f500, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_f520, actor_p3::fn_0089f520(Ptr, u8)))
        .in_world(0x0089_f520, &[Arg::Ptr, Arg::Byte])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_f540, actor_p3::fn_0089f540(Ptr) -> u8))
        .in_world(0x0089_f540, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_f560, actor_p3::fn_0089f560(Ptr)))
        .in_world(0x0089_f560, &[Arg::Ptr])
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
}
