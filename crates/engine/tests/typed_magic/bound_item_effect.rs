//! The bound item effects (`magic::bound_item_effect`) against their translations.
//!
//! What stands in: the effect's vtable slots, the `AssociatedItemEffect` base methods, item
//! changes, the model loader, the actor's inventory, the RTTI casts and the process object.
//! The leaf family's getters run natively where a test names it (they are memory reads of the
//! objects the setup builds), and the magic family's own functions run natively in the tests
//! that name it.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, bound_item_effect as effect};

use effect::BoundItemEffect;

const LOADER: u32 = 0x0600_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable slots answer the given words; each slot's double sits at the slot's
/// own address.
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

/// A form whose `TESModel` at +0x3c (and +0x18) answers `model` from slot +0x14.
fn model_form(e: &mut Engine, model: u32) -> u32 {
    let form = e.mem.alloc(0x100);
    let model_object = object(e, &[(0x14, model)]);
    let vtable = e.mem.u32(model_object);
    e.mem.set_u32(form + 0x3c, vtable);
    e.mem.set_u32(form + 0x18, vtable);
    form
}

/// `__RTDynamicCast` answering `table[(object, target type)]`, else 0.
fn casts(e: &mut Engine, table: &[(u32, u32, u32)]) {
    let map: std::collections::HashMap<(u32, u32), u32> =
        table.iter().map(|(o, t, r)| ((*o, *t), *r)).collect();
    e.register_double(0x00ec_43fb, move |_, a| {
        map.get(&(a[0], a[3])).copied().unwrap_or(0).into_ret()
    });
}

/// The effect under test (0xac bytes with a vtable) and the exe's pages.
fn rig(e: &mut Engine) -> u32 {
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.set_global(0x011c_3b3c, LOADER);
    e.set_global(0x0101_2054, (-1.0f32).to_bits());
    let game = e.mem.alloc(0x100);
    e.set_global(0x011d_e45c, game);
    let this = e.mem.alloc(0xac);
    let vtable = e.mem.alloc(0x60);
    e.mem.set_u32(this, vtable);
    this
}

/// An item change (12 bytes) of `form`.
fn change(e: &mut Engine, form: u32) -> u32 {
    let change = e.mem.alloc(0xc);
    e.mem.set_u32(change + 8, form);
    change
}

/// The effect's spell (+8, slot +0x18 answering `spell_type`), effect item (+0xc) and a
/// setting with the model 0x99 from `GetAVEffect`; the costliest effect item answers 0.
fn spell_setup(e: &mut Engine, this: u32, spell_type: u32) {
    let spell = object(e, &[(0x18, spell_type)]);
    e.mem.set_u32(this + 8, spell);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0xc, item);
    let setting = model_form(e, 0x99);
    e.register_double(0x0040_a300, move |_, _| ret(setting));
    e.register(0x0040_64d0, |_, _| ret(0));
}

#[test]
fn constructor_sets_the_vtable_and_clears_the_state() {
    Diff::new(entry!(
        0x0080_7e10,
        effect::fn_00807e10(Ptr<BoundItemEffect>, u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(32)
    .setup(|e, case| {
        let this = rig(e);
        e.mem.write(this + 0x4c, &[0xff; 0x60]);
        e.register(0x0080_6c20, ok);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_only_with_bit_0() {
    Diff::new(entry!(
        0x0080_7eb0,
        effect::bound_item_effect_scalar_deleting_destructor(Ptr<BoundItemEffect>, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.register(0x0040_1030, ok);
        e.register(0x0080_d930, ok);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_cached_models_and_item_changes() {
    Diff::new(entry!(
        0x0080_7ee0,
        effect::fn_00807ee0(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0044_5300, ok);
        e.register(0x0041_afa0, ok);
        e.register(0x004b_c780, ok);
        e.register(0x0044_59e0, ok);
        e.register(0x0080_d930, ok);
        let weapon = model_form(e, 0x77);
        let weapon_change = change(e, 0x5000);
        e.set(
            Ptr::new(this),
            BoundItemEffect::pDisplacedWeapon,
            weapon_change,
        );
        e.set(Ptr::new(this), BoundItemEffect::bWeaponCached, 1);
        let shirt = change(e, 0x6000);
        e.mem.set_u32(this + 0x50 + 4 * 3, shirt);
        e.set(Ptr::new(this), BoundItemEffect::bWornCached, 1);
        let reference = e.mem.alloc(0x100);
        let target = object(e, &[(4, reference)]);
        e.mem.set_u32(reference + 0x20, 0x9100);
        e.register_double(0x0059_bb30, move |_, _| ret(target));
        e.register(0x005f_0cc0, |_, _| ret(1));
        e.register(0x0048_11e0, |_, _| ret(0x88));
        casts(
            e,
            &[
                (0x5000, 0x0118_3998, weapon),
                (0x9100, 0x0118_3a1c, 0x9200),
                (0x6000, 0x0118_3978, 0x6100),
            ],
        );
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_copies_items_and_queues_the_cached_models() {
    Diff::new(entry!(
        0x0080_82c0,
        effect::bound_item_effect_copy(Ptr<BoundItemEffect>) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0080_6c20, ok);
        e.register(0x004b_c780, ok);
        e.register(0x004b_c650, |_, a| a[0].into_ret());
        e.register(0x0044_4040, ok);
        let weapon = model_form(e, 0x77);
        let weapon_change = change(e, 0x5000);
        e.set(
            Ptr::new(this),
            BoundItemEffect::pDisplacedWeapon,
            weapon_change,
        );
        e.set(Ptr::new(this), BoundItemEffect::bWeaponCached, 1);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        let shirt = change(e, 0x6000);
        e.mem.set_u32(this + 0x50 + 4 * 5, shirt);
        e.set(Ptr::new(this), BoundItemEffect::bWornCached, 1);
        let target = object(e, &[(4, 0)]);
        e.register_double(0x0059_bb30, move |_, _| ret(target));
        e.register(0x0048_11e0, |_, _| ret(0x88));
        casts(
            e,
            &[(0x5000, 0x0118_3998, weapon), (0x6000, 0x0118_3978, 0x6100)],
        );
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_008085f0_allocates_and_constructs() {
    Diff::new(entry!(
        0x0080_85f0,
        effect::fn_008085f0(u32, u32, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        rig(e);
        e.register(0x0080_6c20, ok);
        let block = e.mem.alloc(0xac);
        let made = case.word(3) != 0;
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn start_dispels_without_an_actor_or_item() {
    Diff::new(entry!(
        0x0080_8680,
        effect::bound_item_effect_start(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0059_bb30, |_, _| ret(0));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        e.register(0x0080_4210, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn start_loads_the_setting_model_and_reads_its_time() {
    Diff::new(entry!(
        0x0080_8680,
        effect::bound_item_effect_start(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.register(0x0059_bb30, |_, _| ret(0x7000));
        e.register(0x0082_2b40, |_, _| ret(0x7100));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        let spell_type = if case.word(0) != 0 { 4 } else { 1 };
        spell_setup(e, this, spell_type);
        if spell_type == 4 {
            // The effect item is the costliest: the model stays loaded.
            let item = e.mem.u32(this + 0xc);
            e.register_double(0x0040_64d0, move |_, _| ret(item));
        }
        e.register(0x0044_7080, |_, _| ret(0x5555));
        e.register(0x004b_6220, |_, _| st0(2.5));
        e.mem.set_u32(this + 0xa0, 0x1234);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn update_waits_for_the_appear_time_then_summons() {
    Diff::new(entry!(
        0x0080_8800,
        effect::bound_item_effect_update(Ptr<BoundItemEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::F32])
    .max_cases(64)
    .setup(|e, case| {
        let this = rig(e);
        e.mem.set_f32(this + 4, case.f32(0));
        e.mem.set_f32(this + 0xa0, case.f32(1));
        // The summon finds neither a weapon nor an armor: it dispels.
        e.register(0x0059_bb30, |_, _| ret(0));
        e.register(0x0067_33e0, |_, _| ret(0));
        casts(e, &[]);
        e.register(0x0080_3e80, ok);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn update_keeps_the_weapon_set_up_and_dispels_for_the_player() {
    Diff::new(entry!(
        0x0080_8800,
        effect::bound_item_effect_update(Ptr<BoundItemEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        e.set(Ptr::new(this), BoundItemEffect::bSetupItem, 1);
        let actor = object(e, &[(0x190, 0)]);
        e.set_global(0x011d_ea3c, actor);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        casts(e, &[(0x4000, 0x0118_3998, 0x4100)]);
        let held = change(e, 0x4100);
        let process = object(e, &[(0x530, 0), (0x148, held), (0x454, 0)]);
        e.mem.set_u32(actor + 0x68, process);
        let lists = e.mem.alloc(8);
        e.mem.set_u32(lists, 0x3300);
        e.mem.set_u32(held, lists);
        e.register(0x008a_6970, |_, _| ret(0));
        e.register(0x0041_ab70, ok);
        e.register(0x0080_3e80, ok);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn update_sets_up_a_worn_armor() {
    Diff::new(entry!(
        0x0080_8800,
        effect::bound_item_effect_update(Ptr<BoundItemEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        e.set(Ptr::new(this), BoundItemEffect::bSetupItem, 1);
        let actor = object(e, &[(0x190, 0)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        casts(e, &[(0x4000, 0x0118_3a34, 0x4200)]);
        e.register(0x004b_f220, |_, _| ret(0x8000));
        e.register(0x004b_fda0, |_, _| ret(0x3400));
        e.register(0x0041_ab70, ok);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn summon_swaps_the_held_weapon() {
    Diff::new(entry!(
        0x0080_8a30,
        effect::fn_00808a30(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0040_a300, |_, _| ret(0));
        e.register(0x0040_64d0, |_, _| ret(0));
        let actor = object(e, &[(0x190, 0)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        let old_weapon = model_form(e, 0x66);
        casts(
            e,
            &[
                (0x4000, 0x0118_3998, 0x4100),
                (0x5000, 0x0118_3998, old_weapon),
            ],
        );
        // The held weapon's change: its list node's first extra list is 0x3300.
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, 0x3300);
        let held = change(e, 0x5000);
        e.mem.set_u32(held, node);
        let process = object(e, &[(0x148, held), (0x450, 0), (0x530, 0)]);
        e.mem.set_u32(actor + 0x68, process);
        e.register(0x0040_fe20, |_, _| ret(3));
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x004b_c550, |e, a| {
            e.mem.set_u32(a[0], 0x1111);
            a[0].into_ret()
        });
        e.register(0x0041_0360, |_, a| a[0].into_ret());
        e.register(0x0041_2380, ok);
        e.register(0x005a_e3d0, ok);
        e.register(0x0088_c790, ok);
        e.register(0x0088_c650, ok);
        e.register(0x0041_ab70, ok);
        e.register(0x0044_7080, |_, _| ret(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn summon_remembers_the_worn_items_an_armor_displaces() {
    Diff::new(entry!(
        0x0080_8a30,
        effect::fn_00808a30(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0040_a300, |_, _| ret(0));
        e.register(0x0040_64d0, |_, _| ret(0));
        let actor = object(e, &[(0x190, 0)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        casts(
            e,
            &[(0x4000, 0x0118_3a34, 0x4200), (0x6000, 0x0118_3978, 0x6100)],
        );
        // Slot 2 is filled and worn by a shirt whose list node has no extra list.
        e.register(0x0048_0af0, |_, a| u32::from(a[1] == 2).into_ret());
        e.register(0x005d_43c0, |_, _| ret(0x3000));
        e.register(0x0041_8520, |_, _| ret(0x3100));
        let node = e.mem.alloc(8);
        let shirt = change(e, 0x6000);
        e.mem.set_u32(shirt, node);
        e.register_double(0x004c_8c10, move |_, _| ret(shirt));
        e.register(0x0048_11e0, |_, _| ret(0x88));
        e.register(0x0044_7080, |_, _| ret(0));
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x004b_c650, |_, a| a[0].into_ret());
        e.register(0x0041_0360, |_, a| a[0].into_ret());
        e.register(0x004b_f220, |_, _| ret(0x8000));
        e.register(0x004b_fda0, |_, _| ret(0x3400));
        e.register(0x0088_c650, ok);
        e.register(0x0044_59e0, ok);
        e.register(0x0041_ab70, ok);
        e.register(0x0080_4210, ok);
        e.register(0x0080_3e80, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_gives_the_displaced_weapon_back() {
    Diff::new(entry!(
        0x0080_91a0,
        effect::bound_item_effect_finish(Ptr<BoundItemEffect>)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        let actor = object(e, &[(0x17c, 0), (0x1d0, 1)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        casts(e, &[(0x4000, 0x0118_3998, 0x4100)]);
        e.register(0x004b_f220, |_, _| ret(0x8000));
        e.register(0x004b_fda0, |_, _| ret(0x3400));
        e.register(0x0041_b040, ok);
        e.register(0x0088_c790, ok);
        e.register(0x0088_c650, ok);
        let old = change(e, 0x5000);
        e.set(Ptr::new(this), BoundItemEffect::pDisplacedWeapon, old);
        e.register(0x0057_5610, |_, _| ret(1));
        let process = object(e, &[(0x450, 0)]);
        e.mem.set_u32(actor + 0x68, process);
        e.mem.set_u32(process + 0x28, 1);
        e.register(0x0070_37c0, ok);
        e.register(0x0093_3270, ok);
        e.register(0x0048_3710, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_releases_armor_slots_and_makes_the_hit_effect() {
    Diff::new(entry!(
        0x0080_91a0,
        effect::bound_item_effect_finish(Ptr<BoundItemEffect>)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        e.set(Ptr::new(this), BoundItemEffect::bSpellModelCached, 1);
        let actor = object(e, &[(0x17c, 0), (0x1d0, 1)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        casts(e, &[(0x4000, 0x0118_3a34, 0x4200)]);
        e.register(0x004b_f220, |_, _| ret(0x8000));
        e.register(0x004b_fda0, |_, _| ret(0));
        e.register(0x0048_0af0, |_, a| u32::from(a[1] == 4).into_ret());
        let shirt = change(e, 0x6000);
        e.mem.set_u32(this + 0x50 + 4 * 4, shirt);
        e.register(0x0057_5610, |_, _| ret(0));
        e.register(0x0088_c650, ok);
        e.register(0x0088_c790, ok);
        e.register(0x0044_5300, ok);
        e.register(0x0044_4040, ok);
        e.register(0x0044_7080, |_, _| ret(0));
        let process = object(e, &[]);
        e.mem.set_u32(actor + 0x68, process);
        spell_setup(e, this, 1);
        let item = e.mem.u32(this + 0xc);
        e.register_double(0x0040_64d0, move |_, _| ret(item));
        let setting = model_form(e, 0x99);
        e.register_double(0x007d_f1d0, move |_, _| ret(setting));
        e.register_double(0x0048_cee0, move |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x00aa_13e0, |_, _| ret(0x9900));
        let hit = object(e, &[(0xc4, 1)]);
        e.register_double(0x0081_c720, move |_, _| ret(hit));
        e.register(0x0097_3fd0, ok);
        e.register(0x0093_3270, ok);
        e.register(0x0048_3710, ok);
        e.register(0x0070_37c0, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_008099c0_accepts_only_characters() {
    Diff::new(entry!(
        0x0080_99c0,
        effect::fn_008099c0(Ptr<BoundItemEffect>, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0x1000, 0x2000])])
    .setup(|e, case| {
        let this = rig(e);
        casts(e, &[(0x1000, 0x011a_0f14, 0x0f6c)]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_size_counts_the_displaced_items() {
    Diff::new(entry!(
        0x0080_9a00,
        effect::bound_item_effect_get_save_size(Ptr<BoundItemEffect>, u32) -> u16
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        let version = if case.word(0) != 0 { 0x6bu32 } else { 0x40 };
        e.register_double(0x008d_f040, move |_, _| ret(version));
        e.register(0x0080_6da0, |_, _| ret(0x0001_000a));
        let blocks = case.word(1);
        e.register_double(0x0086_2110, move |_, _| ret(blocks));
        let value = e.mem.alloc(4);
        e.register_double(0x0040_8d60, move |_, _| ret(value));
        e.register(0x004b_e5a0, |e, a| e.mem.u32(a[0]).into_ret());
        let weapon = e.mem.alloc(0xc);
        e.mem.set_u32(weapon, 7);
        e.set(Ptr::new(this), BoundItemEffect::pDisplacedWeapon, weapon);
        let shirt = e.mem.alloc(0xc);
        e.mem.set_u32(shirt, 3);
        e.mem.set_u32(this + 0x50 + 4 * 9, shirt);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn save_game_writes_presence_bytes_and_the_state() {
    Diff::new(entry!(
        0x0080_9bd0,
        effect::bound_item_effect_save_game(Ptr<BoundItemEffect>, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.register(0x0080_6de0, ok);
        let version = if case.word(0) != 0 { 0x6bu32 } else { 0x40 };
        e.register_double(0x008d_f040, move |_, _| ret(version));
        e.register(0x0086_2110, |_, _| ret(0));
        let value = e.mem.alloc(4);
        e.register_double(0x0040_8d60, move |_, _| ret(value));
        e.register(0x0082_5c00, |_, _| ret(0));
        e.register(0x0085_79b0, ok);
        e.register(0x004b_e6f0, ok);
        let shirt = e.mem.alloc(0xc);
        e.mem.set_u32(this + 0x50, shirt);
        e.mem.set_f32(this + 0xa0, 1.5);
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        e.set(Ptr::new(this), BoundItemEffect::bSetupItem, 1);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_reads_the_items_and_drops_formless_ones() {
    Diff::new(entry!(
        0x0080_9e60,
        effect::bound_item_effect_load_game(Ptr<BoundItemEffect>, u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0080_6e30, ok);
        e.register(0x008d_f040, |_, _| ret(0x41));
        e.register(0x0086_2110, |_, _| ret(0));
        // Weapon present; item 0 present with a form, item 1 present without one.
        let mut data = vec![1u8, 1, 1];
        data.extend([0u8; 18]);
        data.extend(2.0f32.to_le_bytes());
        data.push(0);
        let stream = std::rc::Rc::new(std::cell::RefCell::new(
            data.into_iter().collect::<std::collections::VecDeque<u8>>(),
        ));
        e.register_double(0x0085_79e0, move |e, a| {
            for i in 0..a[2] {
                let byte = stream.borrow_mut().pop_front().unwrap();
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0076_b630, |_, a| a[0].into_ret());
        let loads = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let count = std::rc::Rc::clone(&loads);
        e.register_double(0x004b_e930, move |e, a| {
            count.set(count.get() + 1);
            // The third change loaded (item 1) has no form.
            if count.get() != 3 {
                e.mem.set_u32(a[0] + 8, 0x6000);
            }
            Ret::default()
        });
        e.register(0x0044_59e0, ok);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn init_load_game_requeues_models_and_unequips_displaced_items() {
    Diff::new(entry!(
        0x0080_a2d0,
        effect::bound_item_effect_init_load_game(Ptr<BoundItemEffect>, u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0080_6e70, ok);
        e.register(0x008d_f040, |_, _| ret(0x60));
        e.set(Ptr::new(this), BoundItemEffect::bItemSummoned, 1);
        let actor = object(e, &[(0x190, 0)]);
        e.register_double(0x0059_bb30, move |_, _| ret(0x7000));
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        let weapon = model_form(e, 0x77);
        casts(
            e,
            &[(0x5000, 0x0118_3998, weapon), (0x4000, 0x0118_3108, 0x4300)],
        );
        let old = change(e, 0x5000);
        e.set(Ptr::new(this), BoundItemEffect::pDisplacedWeapon, old);
        e.register(0x004b_ed00, ok);
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x004b_c650, |e, a| {
            let form = e.mem.u32(a[1] + 8);
            e.mem.set_u32(a[0] + 8, form);
            a[0].into_ret()
        });
        e.register(0x005d_43c0, |_, _| ret(0x3000));
        e.register(0x0041_8520, |_, _| ret(0x3100));
        e.register(0x0067_33e0, |_, _| ret(0x4000));
        e.register(0x004c_8f30, |_, _| ret(0));
        e.register(0x0088_c790, ok);
        e.register(0x0088_c650, ok);
        e.register(0x0044_59e0, ok);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0080a700_hands_the_item_to_another_bound_armor() {
    Diff::new(entry!(
        0x0080_a700,
        effect::fn_0080a700(u32, u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        // The actor's magic target at +0x94: its slot 8 gives the effect list.
        let actor = e.mem.alloc(0x200);
        let other = e.mem.alloc(0xac);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, other);
        let target_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(actor + 0x94, target_vtable);
        e.mem.set_u32(target_vtable + 8, target_vtable + 8);
        e.register_double(target_vtable + 8, move |_, _| ret(node));
        e.register(0x0067_33e0, |_, a| ret(a[0] + 1));
        casts(
            e,
            &[
                (0x6000, 0x0118_3978, 0x6100),
                (other, 0x011a_0ed8, other),
                (other + 1, 0x0118_3a34, 0x4200),
            ],
        );
        e.register(0x0048_0af0, |_, a| u32::from(a[1] == 6).into_ret());
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x004b_c650, |_, a| a[0].into_ret());
        let shirt = change(e, 0x6000);
        let effect = if case.word(0) != 0 { other } else { this };
        vec![actor, shirt, effect]
    })
    .run()
    .assert_same();
}
