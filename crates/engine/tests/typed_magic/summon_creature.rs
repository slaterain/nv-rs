//! `SummonCreatureEffect` (`magic::summon_creature_effect`) against its translation.
//!
//! What stands in: the reference, process, Havok, particle and pick helpers, the settings and
//! the save buffer. The leaf family's one-word getters run as the game's, and so do this
//! family's own functions (among them the effect setting's archetype test `004064b0`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, summon_creature_effect as summon};

const SUMMONED_CREATURE: u32 = 0x4c;
const TARGET_SET: u32 = 0x50;
const APPEAR_TIME: u32 = 0x54;
const APPEAR_LOCATION: u32 = 0x58;
const APPEAR_ROTATION: u32 = 0x64;
const PLACEMENT: u32 = 0x70;
const CACHED: u32 = 0x71;
const ELAPSED: u32 = 0x4;
const SLOT_22C: u32 = 0x22c;
const SLOT_C4: u32 = 0xc4;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_1FC: u32 = 0x1fc;
const SLOT_260: u32 = 0x260;
const SLOT_694: u32 = 0x694;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_MODEL: u32 = 0x14;
const SLOT_IS_ACTOR_TARGET: u32 = 0xc;

/// The vtable slots' stand-ins.
const SLOT_22C_FN: u32 = 0x0ef6_0000;
const SLOT_C4_FN: u32 = 0x0ef6_0010;
const IS_ACTOR_FN: u32 = 0x0ef6_0020;
const SLOT_1FC_FN: u32 = 0x0ef6_0030;
const SLOT_260_FN: u32 = 0x0ef6_0040;
const SLOT_694_FN: u32 = 0x0ef6_0050;
const POSITION_FN: u32 = 0x0ef6_0060;
const MODEL_FN: u32 = 0x0ef6_0070;
const TARGET_IS_ACTOR_FN: u32 = 0x0ef6_0080;

const PLAYER: u32 = 0x011d_ea3c;
const SAVE_GAME: u32 = 0x011d_e45c;
const OBJECT_011DEA10: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SORT_REFERENCE: u32 = 0x011d_cc58;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// A World like the translation's own test world: the actor, the creature and the player share
/// one vtable, the effect's target is the actor's magic target (0x94 past it), the creature's
/// process is at +0x80, and the non-family callees are stand-ins.
fn world(e: &mut Engine) -> (u32, u32) {
    super::base_effect(e);
    // The sound handle the effect destructor checks and destroys: always invalid.
    e.register(0x00ad_8ce0, |_, _| 0u32.into_ret());
    e.register(0x0048_3710, |_, _| Ret::default());
    for page in [
        0x0101_1000,
        0x0101_7000,
        0x011d_1000,
        0x0101_3000,
        0x0101_5000,
        0x0101_b000,
        0x0101_e000,
        0x0102_0000,
        0x0102_4000,
        0x011a_9000,
        0x011c_3000,
        0x011d_c000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global::<f32>(0x011f_426c, 1.0);
    e.set_global::<f32>(0x011f_426c + 4, 2.0);
    e.set_global::<f32>(0x011f_426c + 8, 3.0);
    e.set_global::<f32>(0x0101_e6ec, 64.0);
    e.set_global::<u32>(SAVE_GAME, 0x3000);
    e.set_global::<u32>(DATA_HANDLER, 0x3100);
    e.set_global::<u32>(OBJECT_011DEA10, 0x3200);
    e.set_global::<u32>(0x011d_ea10, 0x3200);

    let vtable = e.mem.alloc(0x700);
    for (slot, double) in [
        (SLOT_POSITION, POSITION_FN),
        (SLOT_22C, SLOT_22C_FN),
        (SLOT_C4, SLOT_C4_FN),
        (SLOT_IS_ACTOR, IS_ACTOR_FN),
        (SLOT_1FC, SLOT_1FC_FN),
        (SLOT_260, SLOT_260_FN),
        (SLOT_694, SLOT_694_FN),
        (SLOT_MODEL, MODEL_FN),
        (0, 0x0ef6_0090),
        (8, 0x0ef6_00a0),
    ] {
        e.mem.set_u32(vtable + slot, double);
    }
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, vtable);
    let target = actor + 0x94;
    let target_vtable = e.mem.alloc(0x10);
    e.mem
        .set_u32(target_vtable + SLOT_IS_ACTOR_TARGET, TARGET_IS_ACTOR_FN);
    e.mem.set_u32(target, target_vtable);
    let creature = e.mem.alloc(0x200);
    e.mem.set_u32(creature, vtable);
    e.mem.set_u32(creature + 0x80, vtable);
    // The creature's process at +0x68 (the leaf getter's field), with a vtable.
    e.mem.set_u32(creature + 0x68, creature + 0x100);
    e.mem.set_u32(creature + 0x100, vtable);
    let player = e.mem.alloc(0x200);
    e.mem.set_u32(player, vtable);
    e.mem.set_u32(player + 0x94, target_vtable);
    e.set_global::<u32>(PLAYER, player);
    let this = e.mem.alloc(0x74);
    e.mem.set_u32(this + 0x8, 0x5100);
    e.mem.set_u32(this + 0xc, 0x5200);
    e.mem.set_u32(this + 0x24, target);
    e.mem.set_u32(this + 0x28, 0x5400);
    let position = e.mem.alloc(0x10);
    e.mem.set_f32(position, 10.0);
    e.mem.set_f32(position + 4, 20.0);
    e.mem.set_f32(position + 8, 30.0);
    e.register(0x0059_bb30, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(TARGET_IS_ACTOR_FN, |_, _| 1u32.into_ret());
    e.register_double(POSITION_FN, move |_, _| position.into_ret());
    e.register_double(0x0043_0830, move |_, _| position.into_ret());
    e.register(SLOT_22C_FN, |_, _| 0u32.into_ret());
    e.register(IS_ACTOR_FN, |_, _| 1u32.into_ret());
    e.register(SLOT_1FC_FN, |_, _| Ret::default());
    e.register(SLOT_260_FN, |_, _| Ret::default());
    e.register(SLOT_694_FN, |_, _| Ret::default());
    e.register(SLOT_C4_FN, |_, _| Ret::default());
    e.register(MODEL_FN, |_, _| 0x6700u32.into_ret());
    e.register(0x0082_5c00, |_, _| 0x6800u32.into_ret());
    e.register(0x0045_7990, |_, _| 0x10u32.into_ret());
    e.register(0x0040_8820, |_, _| 0.5f64.into_ret());
    e.register(0x005b_9e80, |_, _| 0.5f64.into_ret());
    e.register(0x005c_53d0, |_, _| 0.25f64.into_ret());
    e.register(0x004a_3760, |_, a| a[2].into_ret());
    e.register(0x0068_90b0, |_, _| 0x6800u32.into_ret());
    e.register(0x0049_0e40, |_, _| 0x6900u32.into_ret());
    e.register(0x004b_6220, |_, _| 1.5f64.into_ret());
    e.register(0x0040_a420, |_, _| Ret::default());
    e.register(0x0040_b800, |_, _| Ret::default());
    e.register(0x0067_33e0, |_, _| 0x6a00u32.into_ret());
    e.register(0x0040_3e60, |_, _| 1u32.into_ret());
    let sort_reference = e.mem.alloc(0x200);
    let sort_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(sort_vtable + SLOT_POSITION, POSITION_FN);
    e.mem.set_u32(sort_reference, sort_vtable);
    e.set_global::<u32>(SORT_REFERENCE, sort_reference);
    e.register(0x00ec_43fb, |_, a| a[0].into_ret());
    let created = e.mem.alloc(0x200);
    e.mem.set_u32(created, vtable);
    e.mem.set_u32(created + 0x68, created + 0x100);
    e.mem.set_u32(created + 0x100, vtable);
    e.register_double(0x0046_98a0, move |_, _| created.into_ret());
    e.register(0x0040_46b0, |_, a| a[1].into_ret());
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.register(0x0055_d520, |_, _| 0x6d00u32.into_ret());
    e.register(0x0057_5d70, |_, _| 0x6e00u32.into_ret());
    e.register(0x0048_39c0, |_, _| 0x7777u32.into_ret());
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0081_f580, |_, a| a[0].into_ret());
    e.register(0x005f_5f80, |_, _| 0u32.into_ret());
    e.register(0x0085_7a10, |_, _| Ret::default());
    e.register(0x0085_7aa0, |e, a| {
        e.mem.set_u32(a[1], 0);
        0u32.into_ret()
    });
    e.register(0x0085_79b0, |_, _| Ret::default());
    e.register(0x0085_79e0, |_, _| Ret::default());
    quiet(
        e,
        &[
            0x0ef6_0090,
            0x0ef6_00a0,
            0x0080_6d50,
            0x0080_4210,
            0x0089_d900,
            0x008f_eab0,
            0x0080_b9e0,
            0x0080_b8f0,
            0x0080_b850,
            0x0096_1280,
            0x0097_3fd0,
            0x0097_4a50,
            0x0098_4f60,
            0x0046_1310,
            0x0047_0470,
            0x0047_02f0,
            0x0047_0440,
            0x0043_9e90,
            0x0043_9ef0,
            0x004a_3e00,
            0x0062_2290,
            0x0056_e090,
            0x0056_e120,
            0x0056_e2d0,
            0x0045_43c0,
            0x00c8_5810,
            0x0062_0ff0,
            0x0062_1290,
            0x00c9_eba0,
            0x0062_1210,
            0x0056_09f0,
            0x00c9_f420,
            0x0062_11b0,
            0x00c9_eec0,
            0x0056_ea90,
            0x0056_e950,
            0x0050_ebf0,
            0x0057_b0a0,
            0x004a_3c20,
            0x008c_71b0,
            0x004a_39f0,
            0x004a_3f70,
            0x004a_3da0,
            0x004a_3eb0,
            0x0045_8420,
            0x005c_53f0,
            0x0057_5830,
            0x0056_4930,
            0x0080_6da0,
            0x0080_6de0,
            0x0080_6e30,
            0x0080_6e70,
        ],
    );
    e.call_log = Some(vec![]);
    (this, target)
}

#[test]
fn check_target_needs_an_actor() {
    Diff::new(entry!(0x0080_d4b0, summon::summon_check_target(Ptr, u32) -> bool))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let target = e.mem.alloc(0x100);
            let vtable = e.mem.alloc(0x10);
            e.mem
                .set_u32(vtable + SLOT_IS_ACTOR_TARGET, TARGET_IS_ACTOR_FN);
            e.mem.set_u32(target, vtable);
            let target = if c.word(0) != 0 { target } else { 0 };
            vec![e.mem.alloc(0x74), target]
        })
        .run()
        .assert_same();
}

#[test]
fn constructor_and_factory() {
    Diff::new(entry!(
        0x0082_8470,
        summon::summon_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Of(&[super::BASE_SPELL]),
        Input::Of(&[super::BASE_EFFECT]),
    ])
    .setup(|e, c| {
        world(e);
        let block = e.mem.alloc(0x74);
        for i in 0..29 {
            e.mem.set_u32(block + 4 * i, 0xffff_ffff);
        }
        vec![block, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_8760, summon::summon_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_1000, |_, _| 0u32.into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn destructors_unload_when_cached() {
    for (cached, words) in [(true, &[1u32][..]), (false, &[1]), (true, &[0])] {
        Diff::new(entry!(0x0082_8560, summon::summon_deleting_destructor(Ptr, u32) -> Ptr))
            .family_with_doubles(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Of(words)])
            .setup(move |e, c| {
                world(e);
                let this = e.mem.alloc(0x74);
                e.mem.set_u8(this + CACHED, u8::from(cached));
                vec![this, c.word(0)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0082_8590, summon::summon_destroy(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x74);
            e.mem.set_u8(this + CACHED, 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_and_factory() {
    Diff::new(entry!(0x0082_8610, summon::summon_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x74);
            e.mem.set_u32(this + SUMMONED_CREATURE, 0x7000);
            e.mem.set_u8(this + TARGET_SET, 1);
            e.mem.set_f32(this + APPEAR_TIME, 2.5);
            e.mem.set_f32(this + APPEAR_LOCATION + 4, 7.0);
            e.mem.set_f32(this + APPEAR_ROTATION + 8, 9.0);
            e.mem.set_u8(this + PLACEMENT, 1);
            e.mem.set_u8(this + CACHED, 1);
            e.mem.set_u32(this + 8, super::BASE_SPELL);
            e.mem.set_u32(this + 0xc, super::BASE_EFFECT);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_places_the_summon_effect() {
    // Bits: 1 the target is set (the body runs), 2 the summoned creature is set, 4 cached.
    let words: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(0x0082_87e0, summon::summon_start(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let (_, target) = world(e);
            let word = c.word(0);
            let this = e.mem.alloc(0x74);
            if word & 1 != 0 {
                e.mem.set_u32(this + 0x24, target);
            }
            e.mem.set_u32(this + 0x8, 0x5100);
            e.mem.set_u32(this + 0xc, 0x5200);
            e.mem.set_u32(
                this + SUMMONED_CREATURE,
                if word & 2 != 0 { 0x7000 } else { 0 },
            );
            e.mem.set_u8(this + CACHED, u8::from(word & 4 != 0));
            // The effect setting whose object the particle effect asks for a model.
            let setting = e.mem.alloc(0x40);
            let setting_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(setting_vtable + 0x14, MODEL_FN);
            e.mem.set_u32(setting + 0x18, setting_vtable);
            e.register_double(0x0082_5c00, move |_, _| setting.into_ret());
            e.register(0x0068_9920, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_kills_or_cleans_up_the_creature() {
    // Bits: 1 cached, 2 the creature's process word +0x28 is set (the cleanup branch),
    // 4 its slot +0x22C answers true (no kill).
    let words: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(0x0082_89e0, summon::summon_finish(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let (_, target) = world(e);
            let word = c.word(0);
            let this = e.mem.alloc(0x74);
            e.mem.set_u32(this + 0x24, target);
            e.mem.set_u32(this + 0x8, 0x5100);
            let creature = e.mem.alloc(0x200);
            let creature_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(creature_vtable + SLOT_22C, SLOT_22C_FN);
            e.mem.set_u32(creature_vtable + SLOT_C4, SLOT_C4_FN);
            e.mem.set_u32(creature, creature_vtable);
            // The creature's process, whose word at +0x28 is what the finish reads.
            let process = e.mem.alloc(0x40);
            e.mem.set_u32(creature + 0x68, process);
            e.mem
                .set_u32(process + 0x28, if word & 2 != 0 { 0x1234 } else { 0 });
            e.mem.set_u32(this + SUMMONED_CREATURE, creature);
            e.mem.set_u8(this + CACHED, u8::from(word & 1 != 0));
            if word & 4 != 0 {
                e.register(SLOT_22C_FN, |_, _| 1u32.into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn update_dispels_or_summons() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_8ba0, summon::summon_update(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x74);
            e.mem.set_u8(this + PLACEMENT, u8::from(c.word(0) & 1 != 0));
            e.mem.set_f32(
                this + APPEAR_TIME,
                if c.word(0) & 2 != 0 { 2.0 } else { 1.0 },
            );
            e.mem.set_f32(this + ELAPSED, 1.0);
            e.mem.set_u32(
                this + SUMMONED_CREATURE,
                if c.word(0) & 4 != 0 { 0x7000 } else { 0 },
            );
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn spots_and_scoring() {
    Diff::new(entry!(
        0x0082_8da0,
        summon::summon_candidate_spots(Ptr, u32, u32, u32) -> i32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        vec![0x1000, 0x2000, 0x3000, 0x4000]
    })
    .run()
    .assert_same();
    // This build's 00828da0 answers 0, so with the family on the search returns before its
    // loop. Run it without the family and double 00828da0 (three spots in a block) and
    // 00828f00 (accepting the spot whose index is the case word; 9 accepts none), so the loop
    // advances and the out point and the block's free are reached.
    Diff::new(entry!(0x0082_8cb0, summon::summon_find_spot(Ptr, u32, u32, u32) -> bool))
        .inputs(&[Input::Of(&[1, 9])])
        .goes_by_address(&[0x0082_8da0, 0x0082_8f00])
        .setup(|e, c| {
            world(e);
            let accept = c.word(0);
            e.register(0x00ec_6f20, |_, _| Ret::default());
            e.register_double(0x0082_8da0, move |e, a| {
                let block = e.mem.alloc(0x24);
                for i in 0..3 {
                    e.mem.set_u32(block + 0xc * i, i);
                }
                e.mem.set_u32(a[1], block);
                3i32.into_ret()
            });
            e.register_double(0x0082_8f00, move |e, a| {
                u32::from(e.mem.u32(a[2]) == accept).into_ret()
            });
            let this = e.mem.alloc(0x10);
            let actor = e.mem.alloc(0x10);
            let creature = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            vec![this, actor, creature, out]
        })
        .run()
        .assert_same();
}

#[test]
fn score_and_comparison() {
    // Distances below near, between near and far, and beyond far: one per factor branch.
    let words: &'static [u32] = &[10, 50, 100];
    let setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        world(e);
        e.set_global::<f32>(0x0101_b2d0, 30.0);
        e.set_global::<f32>(0x0101_3d84, 80.0);
        e.set_global::<f64>(0x0101_1588, 1.0);
        let distance = f64::from(c.word(0));
        e.register_double(0x0045_7990, move |_, _| Ret {
            st0: distance,
            ..Ret::default()
        });
        // The frame stays the identity, so the score is the distance factor alone.
        for helper in [0x004a_0c90, 0x004b_45b0, 0x004b_3ae0, 0x004a_0c10] {
            e.register(helper, |_, _| Ret::default());
        }
        let spot = e.mem.alloc(0x10);
        e.mem.set_f32(spot, 50.0);
        let reference: u32 = e.global(SORT_REFERENCE);
        vec![reference, spot]
    };
    Diff::new(entry!(0x0082_8dc0, summon::summon_score_spot(u32, u32) -> f32))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(setup)
        .run()
        .assert_same();
    // The comparison's answers: -1 (the first scores more), 1 (the second does), 0 (equal)
    // and -1 again when the scores are unordered (a NaN side factor). 00439ef0 copies the
    // spot's first word into the score's out point and 00457990 answers it as the distance,
    // so each score's distance factor follows its spot: 10 is below near, 90 beyond far.
    Diff::new(entry!(0x0082_8b20, summon::summon_compare_spots(u32, u32) -> i32))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let word = c.word(0);
            e.set_global::<f32>(0x0101_b2d0, 30.0);
            e.set_global::<f32>(0x0101_3d84, 80.0);
            e.set_global::<f64>(0x0101_1588, 1.0);
            for helper in [0x004a_0c90, 0x004b_45b0, 0x004b_3ae0, 0x004a_0c10] {
                e.register(helper, |_, _| Ret::default());
            }
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            let (first_value, second_value) = match word {
                1 => (90.0, 10.0),
                2 => (10.0, 10.0),
                _ => (10.0, 90.0),
            };
            e.mem.set_f32(first, first_value);
            e.mem.set_f32(second, second_value);
            e.register(0x0043_9ef0, |e, a| {
                let value = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], value);
                Ret::default()
            });
            e.register(0x0045_7990, |e, a| {
                f64::from(f32::from_bits(e.mem.u32(a[0]))).into_ret()
            });
            if word == 3 {
                e.register(0x0040_8820, |_, _| f64::NAN.into_ret());
            }
            vec![first, second]
        })
        .run()
        .assert_same();
}

#[test]
fn fits_when_nothing_is_in_the_way() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_8f00, summon::summon_fits(Ptr, u32, u32) -> bool))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let (this, target) = world(e);
            e.mem.set_u32(this + 0x24, target);
            let spot = e.mem.alloc(0xc);
            e.mem.set_f32(spot + 8, 5.0);
            if c.word(0) & 1 != 0 {
                e.register(0x0056_09f0, |_, a| u32::from(a[0] == 0x111).into_ret());
            }
            if c.word(0) & 2 != 0 {
                e.register(0x0056_09f0, |_, a| u32::from(a[0] == 0x222).into_ret());
            }
            e.register(0x0062_1210, |_, _| 0x111u32.into_ret());
            e.register(0x005c_53f0, |_, _| 0x222u32.into_ret());
            vec![this, 0x7000, spot]
        })
        .run()
        .assert_same();
}

#[test]
fn do_summon_places_or_reports() {
    let words: &'static [u32] = &[0, 1, 2];
    Diff::new(entry!(0x0082_94e0, summon::summon_do_summon(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let (this, target) = world(e);
            e.mem.set_u32(this + 0x24, target);
            if c.word(0) & 1 != 0 {
                e.register(0x00ec_43fb, |_, _| 0u32.into_ret());
            }
            if c.word(0) & 2 != 0 {
                e.register(IS_ACTOR_FN, |_, _| 0u32.into_ret());
            }
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn save_size_save_load_and_init() {
    let setup = |e: &mut Engine, _c: &engine_core::typed::diff::Case| {
        world(e);
        let this = e.mem.alloc(0x74);
        vec![this, 9]
    };
    Diff::new(entry!(0x0082_9720, summon::summon_get_save_size(Ptr, u32) -> u16))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_97a0, summon::summon_save_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_9850, summon::summon_load_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_9900, summon::summon_init_load_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn limit_dispels_the_oldest_over_the_limit() {
    Diff::new(entry!(
        0x0082_9970,
        summon::summon_limit_player_creatures(Ptr)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        e.mem.set_f32(0x0101_5f5c, 0.0);
        e.register(0x0081_0fd0, |_, _| 0u32.into_ret());
        e.register(0x0040_3c80, |_, _| 1u32.into_ret());
        e.register(0x0043_d4d0, |_, a| a[0].into_ret());
        e.mem.set_u32(0x011d_171c, 2);
        let effects: Vec<u32> = (0..3).map(|_| e.mem.alloc(8)).collect();
        for (effect, elapsed) in effects.iter().zip([1.0f32, 3.0, 2.0]) {
            e.mem.set_f32(effect + 4, elapsed);
        }
        let mut next = 0;
        for &effect in effects.iter().rev() {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, effect);
            e.mem.set_u32(node + 4, next);
            next = node;
        }
        let player: u32 = e.global(PLAYER);
        let target_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(target_vtable + 8, 0x0ef6_00b0);
        e.register_double(0x0ef6_00b0, move |_, _| next.into_ret());
        e.mem.set_u32(player + 0x94, target_vtable);
        vec![e.mem.alloc(0x74)]
    })
    .run()
    .assert_same();
}
