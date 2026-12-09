//! The `MagicCaster` basics (`magic::magic_caster`) against their translations: the destructor
//! body, the caster actor, the cast entries, the release and interrupt, the form id lookups,
//! the cast check and the small shared helpers.
//!
//! What stands in: the caster's vtable slots, the spell's and target's slots, the settings, the
//! lights and the other units' functions. Where a test names the magic family, the batch's own
//! functions run natively in the typed run.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, magic_caster};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let o = e.mem.alloc(0x100);
    let vt = e.mem.alloc(0x800);
    e.mem.set_u32(o, vt);
    for (slot, target) in slots {
        e.mem.set_u32(vt + slot, *target);
    }
    o
}

/// A spell whose `MagicItem` part (+0x18) reports `kind` from slot +0x18.
fn spell_of_kind(e: &mut Engine, kind: u32) -> u32 {
    let spell = e.mem.alloc(0x40);
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(spell + 0x18, vt);
    e.mem.set_u32(vt + 0x18, 0x0300_0018);
    e.register_double(0x0300_0018, move |_, _| ret(kind));
    spell
}

/// A caster with a current spell of 0 (so `FindTargets` stops at once) and recording slots.
fn idle_caster(e: &mut Engine) -> u32 {
    let caster = object(
        e,
        &[
            (0x34, 0x0300_1034),
            (0x40, 0x0300_1040),
            (0x48, 0x0300_1048),
        ],
    );
    e.register_double(0x0300_1034, |_, _| ret(0));
    e.register_double(0x0300_1040, ok);
    e.register_double(0x0300_1048, ok);
    caster
}

#[test]
fn the_default_cast_time_is_one() {
    Diff::new(entry!(
        0x0081_53a0,
        magic_caster::fn_008153a0(Ptr, u32, u32) -> f64
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| vec![case.word(0), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

#[test]
fn the_destructor_body_deletes_the_light() {
    Diff::new(entry!(0x0081_53b0, magic_caster::fn_008153b0(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(0x0080_fcc0, ok);
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this, 0x1234_5678);
            e.mem
                .set_u32(this + 4, if case.word(0) != 0 { 0x5000 } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn the_caster_actor_needs_an_actor_stats_object() {
    Diff::new(entry!(
        0x0081_5410,
        magic_caster::magic_caster_get_caster_as_actor(Ptr) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = case.word(0);
        e.map(0, 0x1000);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        let actor = w == 2 || w == 3;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(actor)));
        let caster = if w == 3 { 0 } else { e.mem.alloc(0x100) + 0x88 };
        let caster_vt = e.mem.alloc(0x200);
        e.mem.set_u32(caster, caster_vt);
        e.mem.set_u32(caster_vt + 0x2c, 0x0300_002c);
        e.register_double(0x0300_002c, move |_, _| ret(if w == 0 { 0 } else { stats }));
        vec![caster]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_ability_only_for_kind_four() {
    Diff::new(entry!(
        0x0081_5600,
        magic_caster::magic_caster_cast_ability(Ptr, u32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[4, 2]), Input::Flag])
    .setup(|e, case| {
        let caster = idle_caster(e);
        let spell = spell_of_kind(e, case.word(0));
        vec![caster, spell, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_spell_by_the_spells_kind() {
    Diff::new(entry!(
        0x0081_5480,
        magic_caster::magic_caster_cast_spell(Ptr, u32, u32, u8) -> bool
    ))
    .goes_by_address(&[0x0081_8af0])
    .inputs(&[
        Input::Of(&[0, 1, 4, 0xa, 6]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        let kind = case.word(0);
        let current = case.word(1) != 0;
        let target = case.word(2);
        let has_target = case.word(3) != 0;
        let disabled = case.word(4) != 0;
        let spell = e.mem.alloc(0x40);
        let spell_vt = e.mem.alloc(0x200);
        e.mem.set_u32(spell, spell_vt);
        e.mem.set_u32(spell_vt + 0x18, 0x0300_0018);
        e.register_double(0x0300_0018, move |_, _| ret(kind));
        let caster = object(
            e,
            &[
                (0x00, 0x0300_1000),
                (0x04, 0x0300_1004),
                (0x10, 0x0300_1010),
                (0x1c, 0x0300_101c),
                (0x20, 0x0300_1020),
                (0x34, 0x0300_1034),
                (0x40, 0x0300_1040),
                (0x48, 0x0300_1048),
            ],
        );
        for target_addr in [
            0x0300_1000,
            0x0300_1004,
            0x0300_1010,
            0x0300_101c,
            0x0300_1020,
            0x0300_1040,
            0x0300_1048,
        ] {
            e.register_double(target_addr, ok);
        }
        e.register_double(0x0300_1034, move |_, _| {
            ret(if current { 0x4444 } else { 0 })
        });
        e.register_double(0x0040_62a0, move |_, _| ret(u32::from(disabled)));
        e.register_double(0x0040_5f30, move |_, _| ret(u32::from(has_target)));
        e.register_double(0x00ec_43fb, |_, a| ret(a[0] ^ 0x100));
        vec![caster, spell, target, 9]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_addiction_and_radiation_set_the_spell() {
    Diff::new(entry!(
        0x0081_5670,
        magic_caster::magic_caster_cast_addiction(Ptr, u32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0xa, 1]), Input::Flag])
    .setup(|e, case| {
        let caster = idle_caster(e);
        let spell = spell_of_kind(e, case.word(0));
        vec![caster, spell, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_radiation_sets_the_spell() {
    Diff::new(entry!(
        0x0081_56e0,
        magic_caster::magic_caster_cast_radiation(Ptr, u32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let caster = idle_caster(e);
        let spell = spell_of_kind(e, 6);
        vec![
            caster,
            if case.word(0) != 0 { spell } else { 0 },
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_spell_immediate_sets_the_target_and_spell() {
    Diff::new(entry!(
        0x0081_5740,
        magic_caster::magic_caster_cast_spell_immediate(Ptr, u32, u8, u32, f32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag, Input::F32, Input::Flag])
    .setup(|e, case| {
        let caster = idle_caster(e);
        let spell = spell_of_kind(e, 1);
        vec![
            caster,
            spell,
            case.word(0),
            case.word(1),
            case.f32(2).to_bits(),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn transfer_disease_only_for_kind_one_and_a_target() {
    Diff::new(entry!(
        0x0081_57a0,
        magic_caster::magic_caster_transfer_disease(Ptr, u32, u32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[1, 2]), Input::Flag])
    .setup(|e, case| {
        let caster = idle_caster(e);
        let spell = spell_of_kind(e, case.word(0));
        vec![caster, spell, if case.word(1) != 0 { 0x7777 } else { 0 }, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn cast_worn_enchantment_sets_the_spell() {
    Diff::new(entry!(
        0x0081_5820,
        magic_caster::magic_caster_cast_worn_enchantment(Ptr, u32, u32, u8)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        let caster = idle_caster(e);
        vec![
            caster,
            if case.word(0) != 0 { 0x6666 } else { 0 },
            case.word(1),
            1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn start_cast_releases_with_no_source() {
    Diff::new(entry!(
        0x0081_5380,
        magic_caster::magic_caster_start_cast(Ptr)
    ))
    .family(&magic::MAGIC)
    .setup(|e, _| {
        let caster = idle_caster(e);
        vec![caster]
    })
    .run()
    .assert_same();
}

#[test]
fn create_active_effect_forwards_to_the_archetypes() {
    Diff::new(entry!(
        0x0081_5cd0,
        magic_caster::magic_caster_create_active_effect(Ptr, u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        e.register_double(0x0040_3ab0, |_, a| ret(a[0] ^ a[1] ^ a[2] ^ a[3]));
        vec![case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn apply_to_target_goes_through_slot_zero() {
    Diff::new(entry!(
        0x0081_7940,
        magic_caster::fn_00817940(Ptr, u32, u32, u32, u32, u32, u32, u8) -> u32
    ))
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, case| {
        let target = object(e, &[(0, 0x0300_0000)]);
        e.register_double(0x0300_0000, |_, a| ret(a[0] ^ a[2]));
        vec![
            case.word(0),
            target,
            case.word(2),
            case.word(3),
            case.word(4),
            case.word(5),
            case.word(6),
            case.word(7),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn linear_impulse_activates_then_hands_to_the_motion() {
    Diff::new(entry!(
        0x0081_82d0,
        magic_caster::hkp_rigid_body_apply_linear_impulse(Ptr, u32)
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let body = object(e, &[]);
        let motion = object(e, &[(0x4c, 0x0300_004c)]);
        e.register_double(0x00c9_c1d0, ok);
        e.register_double(0x009d_9f40, move |_, _| ret(motion));
        e.register_double(0x0300_004c, ok);
        vec![body, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_state_setter_ignores_the_second_word() {
    Diff::new(entry!(
        0x0081_8af0,
        magic_caster::fn_00818af0(Ptr, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_caster_form_id_of_an_actor_or_a_non_actor() {
    Diff::new(entry!(
        0x0081_8be0,
        magic_caster::magic_caster_get_magic_caster_form_id(Ptr) -> u32
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = case.word(0);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        let actor = w == 1;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(actor)));
        let base = e.mem.alloc(0x100);
        let caster = base + 0x88;
        let caster_vt = e.mem.alloc(0x200);
        e.mem.set_u32(caster, caster_vt);
        e.mem.set_u32(caster_vt + 0x2c, 0x0300_002c);
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        e.mem.set_u32(base + 0xc, 0x1111);
        let non_actor = object(e, &[]);
        let reference = object(e, &[]);
        e.mem.set_u32(reference + 0xc, 0x2222);
        let non_actor_vt = e.mem.alloc(0x200);
        e.mem.set_u32(non_actor + 0xc, non_actor_vt);
        e.mem.set_u32(non_actor_vt + 0x2c, 0x0300_012c);
        e.register_double(0x0300_012c, move |_, _| {
            ret(if w == 2 { reference } else { 0 })
        });
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if w >= 2 { non_actor } else { 0 })
        });
        vec![caster]
    })
    .run()
    .assert_same();
}

#[test]
fn the_caster_by_numeric_id() {
    Diff::new(entry!(
        0x0081_8c60,
        magic_caster::magic_caster_get_magic_caster_by_numeric_id(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = case.word(0);
        let form = object(e, &[]);
        let form_vt = e.mem.alloc(0x200);
        e.mem.set_u32(form, form_vt);
        e.mem.set_u32(form_vt + 0xf0, 0x0300_00f0);
        e.mem.set_u32(form_vt + 0x198, 0x0300_0198);
        e.register_double(0x0300_00f0, move |_, _| ret(u32::from(w >= 2)));
        e.register_double(0x0300_0198, |_, _| ret(0xda7a));
        e.register_double(0x0048_39c0, move |_, _| ret(if w == 0 { 0 } else { form }));
        vec![0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn the_cast_check_fills_where_given() {
    Diff::new(entry!(
        0x0081_8cb0,
        magic_caster::magic_caster_check_cast(Ptr, u32, u32, u32, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = case.word(0);
        let this = e.mem.alloc(0x10);
        let value = e.mem.alloc(4);
        let word = e.mem.alloc(4);
        e.mem.set_u32(value, 0xdead);
        e.mem.set_u32(word, 0xbeef);
        vec![
            this,
            0,
            if w & 1 != 0 { value } else { 0 },
            if w & 2 != 0 { word } else { 0 },
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn target_self_applies_the_effect_to_the_caster_as_target() {
    Diff::new(entry!(
        0x0081_5c50,
        magic_caster::magic_caster_target_self(Ptr, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_426c, 0x1111);
        e.mem.set_u32(0x011f_4270, 0x2222);
        e.mem.set_u32(0x011f_4274, 0x3333);
        let this = object(e, &[(0x34, 0x0300_1034)]);
        e.register_double(0x0300_1034, |_, _| ret(0x9999));
        let target = object(e, &[(0, 0x0300_0000)]);
        e.register_double(0x0300_0000, |_, _| ret(1));
        let cast = case.word(0) != 0;
        e.register_double(0x00ec_43fb, move |_, _| ret(if cast { target } else { 0 }));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn interrupt_cast_stops_the_node_and_releases_the_model() {
    Diff::new(entry!(
        0x0081_5b00,
        magic_caster::magic_caster_interrupt_cast(Ptr)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let w = case.word(0);
        e.map(0x011c_3000, 0x1000);
        e.mem.set_u32(0x011c_3b3c, 0x1234);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        let is_actor = w & 1 != 0;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(is_actor)));
        let this = object(
            e,
            &[
                (0x24, 0x0300_0024),
                (0x2c, 0x0300_002c),
                (0x30, 0x0300_0030),
                (0x34, 0x0300_0034),
                (0x40, 0x0300_0040),
                (0x48, 0x0300_0048),
            ],
        );
        e.mem.set_u32(this + 4, 0);
        e.register_double(0x0300_0024, ok);
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        let stopped = w & 2 != 0;
        e.register_double(0x0300_0030, move |_, _| {
            ret(if stopped { 0x8888 } else { 0 })
        });
        e.register_double(0x0300_0034, move |_, _| {
            ret(if w & 4 != 0 { 0x5555 } else { 0 })
        });
        e.register_double(0x0300_0040, ok);
        e.register_double(0x0300_0048, ok);
        e.register_double(0x0045_3470, move |_, _| ret(u32::from(stopped)));
        e.register_double(0x004d_ef90, ok);
        let setting = e.mem.alloc(0x40);
        let setting_vt = e.mem.alloc(0x200);
        e.mem.set_u32(setting + 0x18, setting_vt);
        e.mem.set_u32(setting_vt + 0x14, 0x0300_0114);
        e.register_double(0x0300_0114, ok);
        e.register_double(0x0040_a300, move |_, _| ret(setting));
        e.register_double(0x0048_cee0, move |_, _| ret(if w & 8 != 0 { 1 } else { 0 }));
        e.register_double(0x0044_5300, ok);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn release_cast_handles_a_failed_check() {
    Diff::new(entry!(
        0x0081_5870,
        magic_caster::magic_caster_release_cast(Ptr, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = case.word(0);
        e.map(0x0101_6000, 0x1000);
        e.mem.set_f32(0x0101_62c0, 2.0);
        e.mem.set_f32(0x0101_6264, 0.75);
        let base = e.mem.alloc(0x100);
        let this = base.wrapping_add(0x88);
        let this_vt = e.mem.alloc(0x800);
        e.mem.set_u32(this, this_vt);
        for (slot, target) in [
            (0x24, 0x0300_0024),
            (0x28, 0x0300_0028),
            (0x2c, 0x0300_002c),
            (0x34, 0x0300_0034),
            (0x40, 0x0300_0040),
            (0x48, 0x0300_0048),
        ] {
            e.mem.set_u32(this_vt + slot, target);
        }
        let actor_vt = e.mem.alloc(0x800);
        e.mem.set_u32(base, actor_vt);
        e.mem.set_u32(actor_vt + 0x360, 0x0300_0360);
        e.register_double(0x0300_0024, ok);
        e.register_double(0x0300_0040, ok);
        e.register_double(0x0300_0048, ok);
        e.register_double(0x0300_0034, |_, _| ret(0x4444));
        e.register_double(0x0300_0028, |ee, a| {
            // CheckCast fills the word and fails.
            ee.mem.set_u32(a[3], 0x20);
            Ret::default()
        });
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        let is_actor = w & 1 != 0;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(is_actor)));
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        e.register_double(0x0300_0360, move |_, _| ret(u32::from(w & 2 != 0)));
        e.register_double(0x0040_a300, move |_, _| {
            ret(if w & 1 != 0 { 0x1000 } else { 0 })
        });
        e.register_double(0x0040_bef0, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            Ret::default()
        });
        e.register_double(0x0070_52f0, ok);
        e.register_double(0x0040_37d0, ok);
        e.register_double(0x00ec_43fb, |_, _| ret(0));
        vec![this, 0]
    })
    .run()
    .assert_same();
}
