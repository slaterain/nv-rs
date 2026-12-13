//! The disintegrate armor effects (`magic::disintegrate_armor_effect`) against their
//! translations.
//!
//! What stands in: the allocator, the constructor, the target lookup, the armor slot, the item
//! changes, the message and the save-load game. The copy and the save/load reach the active
//! effect family, so those go by address here (their direct branches run in the active effect
//! tests); the item-change getter is the leaf family's, so the save test names it.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{
    self,
    disintegrate_armor_effect::{self as effect, DisintegrateArmorEffect},
};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn deleting_destructor_deletes_and_frees() {
    Diff::new(entry!(
        0x0080_d1e0,
        effect::disintegrate_armor_effect_scalar_deleting_destructor(
            Ptr<DisintegrateArmorEffect>,
            u32,
        ) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .family_with_doubles(&magic::MAGIC)
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.mem
            .set_u32(this + 0x48, if case.word(1) != 0 { 0x4800 } else { 0 });
        e.register(0x0040_1030, ok);
        e.register(0x0044_59e0, ok);
        e.register(0x0080_3ed0, ok);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_deletes_the_armor() {
    Diff::new(entry!(
        0x0080_d210,
        effect::fn_0080d210(Ptr<DisintegrateArmorEffect>)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.mem
            .set_u32(this + 0x48, if case.word(0) != 0 { 0x4800 } else { 0 });
        e.register(0x0044_59e0, ok);
        e.register(0x0080_3ed0, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_constructs_and_copies_through_active_effect() {
    Diff::new(entry!(
        0x0080_d2a0,
        effect::disintegrate_armor_effect_copy(Ptr<DisintegrateArmorEffect>) -> u32
    ))
    .goes_by_address(&[0x0080_4090])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.mem.set_u32(this + 8, 0x08);
        e.mem.set_u32(this + 0xc, 0x0c);
        e.mem.set_u32(this + 0x28, 0x28);
        let made = case.word(0) != 0;
        let block = e.mem.alloc(0x4c);
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        e.register(0x0080_d1a0, |_, a| ret(a[0]));
        e.register(0x0080_4090, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn start_damages_a_worn_armor_and_reports_it() {
    Diff::new(entry!(
        0x0080_d340,
        effect::disintegrate_armor_effect_start(Ptr<DisintegrateArmorEffect>)
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::F64])
    .max_cases(64)
    .setup(|e, case| {
        let has_actor = case.word(0) != 0;
        let has_armor = case.word(1) != 0;
        let reports = case.word(2) != 0;
        let magnitude = case.f64(3);
        let vtable = e.mem.alloc(0x400);
        e.mem.set_u32(vtable + 0x3c8, vtable + 0x3c8);
        e.register_double(vtable + 0x3c8, ok);
        let actor = e.mem.alloc(0x10);
        e.mem.set_u32(actor, vtable);
        e.register_double(0x0059_bb30, move |_, _| {
            ret(if has_actor { 0x7000 } else { 0 })
        });
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register_double(0x0089_d8b0, move |_, _| {
            ret(if has_armor { 0x4800 } else { 0 })
        });
        e.register_double(0x0049_5460, move |_, _| Ret {
            st0: magnitude,
            ..Ret::default()
        });
        e.register_double(0x005b_6f70, move |_, _| u8::from(reports).into_ret());
        e.register_double(0x004b_e2d0, |_, _| ret(0x6100));
        e.register_double(0x0055_d520, |_, _| ret(0x6200));
        e.register(0x0070_3c00, ok);
        e.register(0x0044_59e0, ok);
        vec![e.mem.alloc(0x4c)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_size_adds_the_slot_from_version_0x37() {
    Diff::new(entry!(
        0x0080_d4f0,
        effect::disintegrate_armor_effect_get_save_size(Ptr<DisintegrateArmorEffect>, u32) -> u16
    ))
    .goes_by_address(&[0x0080_4f80])
    .inputs(&[Input::Of(&[0x36, 0x37]), Input::Word])
    .setup(|e, case| {
        let version = case.word(0) as u8;
        e.map(0x011d_e000, 0x1000);
        let game = e.mem.alloc(0x100);
        e.set_global(0x011d_e45c, game);
        e.register_double(0x008d_f040, move |_, _| version.into_ret());
        e.register_double(0x0080_4f80, |_, _| 0x20u16.into_ret());
        vec![e.mem.alloc(0x4c), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_game_writes_the_first_filled_slot() {
    Diff::new(entry!(
        0x0080_d540,
        effect::disintegrate_armor_effect_save_game(Ptr<DisintegrateArmorEffect>, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0080_50d0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let has_armor = case.word(0) != 0;
        let has_form = case.word(1) != 0;
        e.map(0x011d_e000, 0x1000);
        let game = e.mem.alloc(0x100);
        e.set_global(0x011d_e45c, game);
        e.register_double(0x008d_f040, |_, _| 0x37u8.into_ret());
        e.register(0x0080_50d0, ok);
        let scratch = e.mem.alloc(4);
        e.register_double(0x0085_79b0, move |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(scratch, value);
            Ret::default()
        });
        let this = e.mem.alloc(0x4c);
        let change = if has_armor { e.mem.alloc(0xc) } else { 0 };
        e.mem.set_u32(this + 0x48, change);
        if change != 0 {
            e.mem.set_u32(change + 8, if has_form { 0x6000 } else { 0 });
        }
        e.register_double(0x00ec_43fb, |_, _| ret(0x4200));
        e.register(0x0048_0af0, |_, a| u8::from(a[1] >= 3).into_ret());
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_finds_the_worn_item_of_the_slot() {
    Diff::new(entry!(
        0x0080_d610,
        effect::disintegrate_armor_effect_load_game(Ptr<DisintegrateArmorEffect>, u32)
    ))
    .goes_by_address(&[0x0080_5330])
    .inputs(&[Input::Of(&[0xffff_ffff, 5]), Input::Flag])
    .setup(|e, case| {
        let saved = case.word(0);
        let has_changes = case.word(1) != 0;
        e.map(0x011d_e000, 0x1000);
        let game = e.mem.alloc(0x100);
        e.set_global(0x011d_e45c, game);
        e.register_double(0x008d_f040, |_, _| 0x37u8.into_ret());
        e.register(0x0080_5330, ok);
        e.register_double(0x0085_79e0, move |e, a| {
            e.mem.set_u32(a[1], saved);
            Ret::default()
        });
        e.register_double(0x005d_43c0, |_, _| ret(0x3000));
        e.register_double(0x0041_8520, move |_, _| {
            ret(if has_changes { 0x3100 } else { 0 })
        });
        e.register_double(0x004c_8c10, |_, _| ret(0x4900));
        e.register(0x0044_59e0, ok);
        vec![e.mem.alloc(0x4c), 0x7100]
    })
    .run()
    .assert_same();
}
