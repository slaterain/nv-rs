//! The frenzy effects (`magic::frenzy_effect`) against their translations.
//!
//! What stands in: the effect's constructor and vtable slots, the target and caster lookups,
//! the actor list, the actor's vtable slots and the save-load game. The copy and the create
//! reach the unit's constructor, so their tests name the magic family; the start reaches the
//! leaf family's caster getter, and the finish doubles everything it calls.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, frenzy_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target's answer).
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

#[test]
fn constructor_sets_the_vtable_and_clears_started() {
    Diff::new(entry!(
        0x0080_dbb0,
        effect::fn_0080dbb0(Ptr, u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.register(0x0082_ba60, ok);
        vec![e.mem.alloc(0x50), case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_carries_the_started_byte_and_copies_data() {
    Diff::new(entry!(0x0080_dbf0, effect::frenzy_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let started = (case.word(1) & 1) as u8;
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.mem.set_u8(this + 0x4c, started);
            let block = e.mem.alloc(0x50);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![this]
        })
        .expect_stops(|case| case.word(0) == 0)
        .run()
        .assert_same();
}

#[test]
fn check_target_needs_a_free_character_and_the_level_formula() {
    Diff::new(entry!(
        0x0080_dca0,
        effect::frenzy_effect_check_target(Ptr, u32) -> bool
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Flag,
        Input::F64,
    ])
    .max_cases(32)
    .setup(|e, case| {
        let cast = case.word(0) != 0;
        let busy = case.word(1);
        let other_busy = case.word(2);
        let accepted = case.word(3) != 0;
        let magnitude = case.f64(4);
        let character = object(e, &[(0x22c, busy), (0x2e8, other_busy)]);
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if cast { character } else { 0 })
        });
        e.register_double(0x0049_5460, move |_, _| Ret {
            st0: magnitude,
            ..Ret::default()
        });
        e.register_double(0x0087_f9f0, |_, _| 3u16.into_ret());
        e.register_double(0x0064_94d0, move |_, _| u8::from(accepted).into_ret());
        vec![e.mem.alloc(0x50), 0x2000]
    })
    .run()
    .assert_same();
}

#[test]
fn start_marks_a_turned_target() {
    Diff::new(entry!(0x0080_dd30, effect::frenzy_effect_start(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_actor = case.word(0) != 0;
            let has_caster = case.word(1) != 0;
            let test = case.word(2) != 0;
            let this = e.mem.alloc(0x50);
            e.mem
                .set_u32(this + 0x28, if has_caster { 0x7100 } else { 0 });
            e.register_double(0x0082_c000, ok);
            e.register_double(0x0059_bb30, move |_, _| {
                ret(if has_actor { 0x7000 } else { 0 })
            });
            e.register_double(0x0082_2b40, |_, _| ret(0x5000));
            e.register_double(0x0081_5410, |_, _| ret(0x5100));
            e.register_double(0x0049_3bb0, move |_, _| u8::from(test).into_ret());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_calms_the_actors_around_the_target() {
    Diff::new(entry!(0x0080_ddd0, effect::frenzy_effect_finish(Ptr)))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let started = case.word(0) != 0;
            let actor_test = case.word(1) != 0;
            let ally_test = case.word(2) != 0;
            let actor = object(e, &[(0x434, 0)]);
            let ally = object(e, &[(0x100, 1), (0x434, 0)]);
            let stranger = object(e, &[(0x100, 0)]);
            let this = e.mem.alloc(0x50);
            e.mem.set_u8(this + 0x4c, u8::from(started));
            e.register_double(0x0082_c810, ok);
            e.register_double(0x0059_bb30, |_, _| ret(0x7000));
            e.register_double(0x0082_2b40, move |_, _| ret(actor));
            e.register_double(0x0049_3bb0, move |_, a| {
                let answer = if a[0] == actor {
                    actor_test
                } else if a[0] == ally {
                    ally_test
                } else {
                    false
                };
                u8::from(answer).into_ret()
            });
            e.register_double(0x0071_7e50, |_, _| ret(0x6000));
            e.register_double(0x005b_e5c0, |_, _| 4u32.into_ret());
            let actors = [actor, ally, stranger, 0];
            e.register_double(0x0096_8670, move |_, a| actors[a[1] as usize].into_ret());
            e.register_double(0x008a_6730, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn create_allocates_and_constructs() {
    Diff::new(entry!(0x0080_df10, effect::fn_0080df10(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x50);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_size_adds_the_started_byte() {
    Diff::new(entry!(0x0080_df90, effect::fn_0080df90(Ptr, u32) -> u16))
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register_double(0x0080_2d90, |_, _| 0x0010u16.into_ret());
            vec![e.mem.alloc(0x50), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_carries_the_started_byte() {
    Diff::new(entry!(
        0x0080_dfd0,
        effect::frenzy_effect_save_game(Ptr, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let game = e.mem.alloc(0x100);
        e.set_global(0x011d_e45c, game);
        e.register(0x0080_2db0, ok);
        e.register(0x0085_79b0, ok);
        let this = e.mem.alloc(0x50);
        e.mem.set_u8(this + 0x4c, 7);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_carries_the_started_byte() {
    Diff::new(entry!(
        0x0080_e000,
        effect::frenzy_effect_load_game(Ptr, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let game = e.mem.alloc(0x100);
        e.set_global(0x011d_e45c, game);
        e.register(0x0080_2dd0, ok);
        e.register(0x0085_79e0, ok);
        let this = e.mem.alloc(0x50);
        e.mem.set_u8(this + 0x4c, 7);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
