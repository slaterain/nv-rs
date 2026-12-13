//! The invisibility effects (`magic::invisibility_effect`) against their translations.
//!
//! What stands in: the actor's vtable slots and actor-value owner, the high process, the hit
//! effect and its model, the settings and the allocator. The copy and the create reach the
//! unit's constructor, so their tests name the magic family; the process getter is the leaf
//! family's, so the start, finish, finish-init-load and revert tests name it.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, invisibility_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

const ZERO: u32 = 0x0101_2060;
const MINUS_ONE: u32 = 0x0101_2054;
const PLAYER_FADE_OUT_VALUE: u32 = 0x0107_a214;
const PLAYER: u32 = 0x011d_ea3c;

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x700);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

/// An actor (0x7000) with fade slots, an actor-value owner answering `value`, a high process
/// answering `kind`, and a hit effect; the player pointer is the actor when `is_player`.
fn rig(e: &mut Engine, value: i32, player_test: bool, is_player: bool, kind: u32) -> (u32, u32) {
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f32(MINUS_ONE, -1.0);
    e.map(0x0107_a000, 0x1000);
    e.mem.set_f32(PLAYER_FADE_OUT_VALUE, 0.25);
    e.map(0x011d_e000, 0x1000);
    let this = e.mem.alloc(0x50);
    e.mem.set_u32(this + 0x48, 17);
    let actor = object(e, &[(0x41c, 0), (0x384, 0)]);
    let owner = e.mem.alloc(0x600);
    e.mem.set_u32(owner + 8, owner + 8);
    e.register_double(owner + 8, move |_, _| value.into_ret());
    e.mem.set_u32(actor + 0xa4, owner);
    e.mem.set_u32(PLAYER, if is_player { actor } else { 1 });
    let high = object(e, &[(0x610, kind)]);
    let hit = object(e, &[(0, 0), (0xc4, 0)]);
    let model = e.mem.alloc(0x600);
    e.mem.set_u32(model + 0x14, model + 0x14);
    e.register_double(model + 0x14, |_, _| ret(0x4444));
    e.register(0x0059_bb30, |_, _| ret(0x6000));
    e.register_double(0x0082_2b40, move |_, _| ret(actor));
    e.register_double(0x005b_9b00, move |_, _| u8::from(player_test).into_ret());
    e.register_double(0x00ec_43fb, move |_, _| ret(high));
    e.register_double(0x007d_f1d0, move |_, _| ret(0x9000));
    for addr in [
        0x0082_c000,
        0x0082_c810,
        0x0082_cd10,
        0x0045_34f0,
        0x008f_e960,
        0x008f_e8f0,
        0x008c_4640,
        0x0097_3fd0,
    ] {
        e.register(addr, ok);
    }
    (this, actor)
}

#[test]
fn constructor_runs_the_base_and_sets_the_vtable() {
    Diff::new(entry!(0x0080_e030, effect::fn_0080e030(Ptr, u32, u32, u32) -> Ptr))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            e.register(0x0082_ba60, ok);
            vec![e.mem.alloc(0x4c), case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_constructs_in_a_new_block() {
    Diff::new(entry!(0x0080_e060, effect::invisibility_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn create_constructs_or_answers_null() {
    Diff::new(entry!(0x0080_e4c0, effect::fn_0080e4c0(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0082_ba60, ok);
            vec![case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn start_fades_by_value_and_player() {
    Diff::new(entry!(0x0080_e110, effect::invisibility_effect_start(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Flag, Input::Flag, Input::Of(&[3, 4])])
        .max_cases(64)
        .setup(|e, case| {
            let (this, _) = rig(
                e,
                case.word(0) as i32,
                case.word(1) != 0,
                case.word(2) != 0,
                case.word(3),
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_fades_back_and_makes_the_hit_effect() {
    Diff::new(entry!(0x0080_e230, effect::invisibility_effect_finish(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 0xffff_ffff]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .max_cases(96)
        .setup(|e, case| {
            let value = case.word(0) as i32;
            let (this, _) = rig(e, value, case.word(1) != 0, case.word(2) != 0, 3);
            if case.word(3) != 0 {
                e.mem.set_f64(ZERO, -1.0);
            }
            let model = case.word(4) != 0;
            let keep = case.word(5) != 0;
            let setting = e.mem.alloc(0x40);
            let model_vtable = e.mem.alloc(0x600);
            e.mem.set_u32(model_vtable + 0x14, model_vtable + 0x14);
            e.register_double(model_vtable + 0x14, |_, _| ret(0x4444));
            e.mem.set_u32(setting + 0x18, model_vtable);
            e.register_double(0x007d_f1d0, move |_, _| ret(setting));
            e.register_double(0x0048_cee0, move |_, _| ret(if model { 5 } else { 0 }));
            let block = e.mem.alloc(0x3c);
            e.register_double(0x00aa_13e0, move |_, _| ret(block));
            let hit_vtable = e.mem.alloc(0x600);
            e.mem.set_u32(hit_vtable, hit_vtable);
            e.register(hit_vtable, ok);
            e.mem.set_u32(hit_vtable + 0xc4, hit_vtable + 0xc4);
            e.register_double(hit_vtable + 0xc4, move |_, _| u8::from(keep).into_ret());
            let hit = e.mem.alloc(8);
            e.mem.set_u32(hit, hit_vtable);
            e.register_double(0x0081_c720, move |_, _| hit.into_ret());
            e.register_double(0x0040_df50, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            e.register_double(0x0040_df70, |_, _| Ret {
                st0: 3.0,
                ..Ret::default()
            });
            e.register_double(0x004b_3ab0, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_init_load_game_fades_or_updates() {
    Diff::new(entry!(
        0x0080_e540,
        effect::invisibility_effect_finish_init_load_game(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let (this, actor) = rig(e, 0, case.word(1) != 0, case.word(2) != 0, 3);
        vec![this, if case.word(0) != 0 { actor } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_fades_or_updates() {
    Diff::new(entry!(
        0x0080_e5b0,
        effect::invisibility_effect_revert(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let (this, actor) = rig(e, 0, case.word(1) != 0, case.word(2) != 0, 3);
        vec![this, if case.word(0) != 0 { actor } else { 0 }]
    })
    .run()
    .assert_same();
}
