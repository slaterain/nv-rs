//! `SunDamageEffect` (`magic::sun_damage_effect`) against its translation.
//!
//! What stands in: the target, reference and cell getters, the water and position helpers, the
//! setting values, the shader hit effect's constructor and the process lists. The leaf family's
//! list and word helpers run as the game's; so do this family's own functions.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, sun_damage_effect as sun};

const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
const GLOW: u32 = 0x48;
const HIT_APPLIED: u32 = 0x4c;
const SKIP: u32 = 0x4d;
const SLOT_POSITION: u32 = 0x1f4;
const PLAYER_SLOT_338: u32 = 0x338;
const TARGET_SLOT_REFERENCE: u32 = 0x4;
const SLOT_C4: u32 = 0xc4;
const REFERENCE_FN: u32 = 0x0ef4_0000;
const POSITION_FN: u32 = 0x0ef4_0010;
const PLAYER_338_FN: u32 = 0x0ef4_0020;
const HIT_C4_FN: u32 = 0x0ef4_0030;
const HIT_DELETE_FN: u32 = 0x0ef4_0040;
const COPY_DATA_FN: u32 = 0x0ef4_0050;

const PLAYER: u32 = 0x011d_ea3c;
const OBJECT_011DEA10: u32 = 0x011d_ea10;
const SAVE_GAME: u32 = 0x011d_e45c;
const PAIN_TIMER: u32 = 0x011a_14f8;
const DAMAGE_THRESHOLD: u32 = 0x0101_6408;
const COMPARED_DOUBLE: u32 = 0x0101_2060;
const RESTART_010231B0: u32 = 0x0102_31b0;
const HIT_EFFECT_FLOAT: u32 = 0x0101_2054;
const SETTING_011D1944: u32 = 0x011d_1944;
const SETTING_011D18D8: u32 = 0x011d_18d8;

// The ActiveEffect base constructor's inputs, in the 0102_3000 page the world maps.
const SPELL_PTR: u32 = 0x0102_3400;
const SPELL_VTABLE: u32 = 0x0102_3600;
const SPELL_TYPE_FN: u32 = 0x0ef4_0060;
const EFFECT_PTR: u32 = 0x0102_3500;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// A world the Diffs read: the effect, the reference it targets and the shader hit effect.
struct World {
    this: u32,
    reference: u32,
}

/// A sun damage effect (spell type 4) whose target answers a reference through slot +4; the
/// reference is the player when `is_player`; every non-family callee is a stand-in and the
/// formula answers `damage`.
fn world(e: &mut Engine, is_player: bool, damage: f64) -> World {
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0102_3000,
        0x011a_1000,
        0x011d_1000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global::<f64>(DAMAGE_THRESHOLD, 0.0);
    e.set_global::<f64>(COMPARED_DOUBLE, 0.0);
    e.set_global::<f64>(RESTART_010231B0, 1.0);
    e.set_global::<f32>(HIT_EFFECT_FLOAT, -1.0);
    e.set_global::<f32>(PAIN_TIMER, 5.0);
    e.set_global::<u32>(SAVE_GAME, 0x3000);
    let holder = e.mem.alloc(0x100);
    e.set_global::<u32>(OBJECT_011DEA10, holder);
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(holder + 0x68, object);
    e.set_global::<f32>(SETTING_011D1944 + 4, 30.0);
    e.set_global::<f32>(SETTING_011D18D8 + 4, 40.0);
    let target_vtable = e.mem.alloc(0x10);
    e.mem
        .set_u32(target_vtable + TARGET_SLOT_REFERENCE, REFERENCE_FN);
    let target = e.mem.alloc(0x10);
    e.mem.set_u32(target, target_vtable);
    let own_vtable = e.mem.alloc(0x50);
    e.mem.set_u32(own_vtable + 0x44, COPY_DATA_FN);
    let this = e.mem.alloc(0x50);
    e.mem.set_u32(this, own_vtable);
    e.mem.set_u32(this + 0x24, target);
    e.mem.set_u32(this + 0x2c, 4);
    e.mem.set_f32(this + 0x1c, 4.0);
    // The ActiveEffect base constructor: the spell's type slot, the effect item's numbers and
    // list, and the sound handle.
    e.mem.set_u32(SPELL_PTR, SPELL_VTABLE);
    e.mem.set_u32(SPELL_VTABLE + 0x18, SPELL_TYPE_FN);
    e.register_double(SPELL_TYPE_FN, |_, _| 4u32.into_ret());
    let effect_list = e.mem.alloc(8);
    e.mem.set_u32(EFFECT_PTR + 0x1c, effect_list);
    e.register_double(0x0040_4390, |_, _| 25i32.into_ret());
    e.register_double(0x0040_44d0, |_, _| 3i32.into_ret());
    e.register_double(0x0041_a250, |_, _| Ret::default());
    let reference_vtable = e.mem.alloc(0x400);
    e.mem.set_u32(reference_vtable + SLOT_POSITION, POSITION_FN);
    e.mem
        .set_u32(reference_vtable + PLAYER_SLOT_338, PLAYER_338_FN);
    let reference = e.mem.alloc(0x100);
    e.mem.set_u32(reference, reference_vtable);
    let player = if is_player {
        reference
    } else {
        let other = e.mem.alloc(0x100);
        e.mem.set_u32(other, reference_vtable);
        other
    };
    e.set_global::<u32>(PLAYER, player);
    // The player's magic target (player + 0x94) answers the reference too.
    e.mem.set_u32(player + 0x94, target_vtable);
    let position = e.mem.alloc(0xc);
    e.mem.set_f32(position + 8, 10.0);
    let hit_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(hit_vtable, HIT_DELETE_FN);
    e.mem.set_u32(hit_vtable + SLOT_C4, HIT_C4_FN);
    let hit = e.mem.alloc(0x6c);
    e.mem.set_u32(hit, hit_vtable);
    let settings = e.mem.alloc(8);
    e.mem.set_f32(settings, 30.0);
    e.mem.set_f32(settings + 4, 40.0);
    e.register(0x0059_bb30, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(REFERENCE_FN, move |_, _| reference.into_ret());
    e.register(0x008d_6f30, |_, _| 0x7700u32.into_ret());
    e.register(0x0057_5d10, |_, _| 0u32.into_ret());
    e.register(0x0045_4b10, |_, _| 0u32.into_ret());
    e.register(0x0045_18e0, |_, _| 0u32.into_ret());
    e.register_double(0x0040_3e20, move |_, a| {
        if a[0] == SETTING_011D1944 {
            settings.into_ret()
        } else {
            (settings + 4).into_ret()
        }
    });
    e.register(0x0044_edb0, |_, _| 0u32.into_ret());
    e.register(0x0082_5c00, |_, _| 0u32.into_ret());
    e.register(0x0096_6a20, |_, _| 1.0f64.into_ret());
    e.register(0x0059_5ea0, |_, _| 2.0f64.into_ret());
    e.register(0x0059_6030, |_, _| 3.0f64.into_ret());
    e.register(0x0049_5460, |_, _| 4.0f64.into_ret());
    e.register(0x0057_b0a0, |_, _| 10.0f64.into_ret());
    e.register_double(POSITION_FN, move |_, _| position.into_ret());
    e.register_double(0x0064_9390, move |_, _| damage.into_ret());
    e.register(0x007d_f1d0, |_, _| 0x8800u32.into_ret());
    e.register(0x0040_7820, |_, _| 0x8900u32.into_ret());
    e.register(0x0055_b980, |e, a| e.mem.u32(a[0] + 0x2c).into_ret());
    e.register_double(0x00aa_13e0, move |_, _| hit.into_ret());
    e.register(0x0081_f580, |_, a| a[0].into_ret());
    e.register(HIT_C4_FN, |_, _| 1u32.into_ret());
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0047_0440, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, 0);
        a[0].into_ret()
    });
    e.register(0x0040_3ea0, |e, a| e.mem.u32(a[0] + 0x1c).into_ret());
    quiet(
        e,
        &[
            PLAYER_338_FN,
            COPY_DATA_FN,
            HIT_DELETE_FN,
            0x008a_7d50,
            0x0097_3fd0,
            0x0097_4a50,
            0x0098_4f60,
            0x0046_1310,
            0x0047_0470,
            0x0047_02f0,
            0x0080_50d0,
            0x0080_5330,
            0x0085_79b0,
            0x0085_79e0,
        ],
    );
    e.call_log = Some(vec![]);
    World { this, reference }
}

#[test]
fn constructor_copy_and_factory() {
    Diff::new(entry!(
        0x0082_9a70,
        sun::sun_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Word,
        Input::Of(&[SPELL_PTR]),
        Input::Of(&[EFFECT_PTR]),
    ])
    .setup(|e, c| {
        world(e, false, 0.0);
        let block = e.mem.alloc(0x50);
        for i in 0..20 {
            e.mem.set_u32(block + 4 * i, 0xffff_ffff);
        }
        vec![block, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_a0d0, sun::sun_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, false, 0.0);
            e.register(0x0040_1000, |_, _| 0u32.into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_carries_the_fields() {
    Diff::new(entry!(0x0082_9ac0, sun::sun_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[])
        .setup(|e, _| {
            world(e, false, 0.0);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let this = e.mem.alloc(0x50);
            let vtable = e.mem.alloc(0x50);
            e.mem.set_u32(vtable + 0x44, COPY_DATA_FN);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + SPELL, SPELL_PTR);
            e.mem.set_u32(this + EFFECT, EFFECT_PTR);
            e.mem.set_u32(this + CASTER, 0x83);
            e.mem.set_u32(this + GLOW, 0x7f80_0001);
            e.mem.set_u8(this + HIT_APPLIED, 1);
            e.mem.set_u8(this + SKIP, 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn damage_gets_its_inputs() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_a1b0, sun::sun_damage(Ptr) -> f64))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let w = world(e, false, 2.5);
            if c.word(0) & 1 != 0 {
                e.register(REFERENCE_FN, |_, _| 0u32.into_ret());
            }
            if c.word(0) & 2 != 0 {
                e.register(0x0057_5d10, |_, _| 1u32.into_ret());
            }
            vec![w.this]
        })
        .run()
        .assert_same();
}

#[test]
fn is_causing_damage_only_for_the_player_target() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_a150, sun::sun_is_causing_damage(Ptr) -> bool))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let w = world(e, true, 2.5);
            let player: u32 = e.global(PLAYER);
            e.mem.set_u32(
                w.this + 0x24,
                if c.word(0) & 1 != 0 {
                    player + 0x94
                } else {
                    w.reference
                },
            );
            if c.word(0) & 2 != 0 {
                e.register(0x0064_9390, |_, _| 0.0f64.into_ret());
            }
            vec![w.this]
        })
        .run()
        .assert_same();
}

#[test]
fn update_damages_the_player() {
    // Bits: 1 the reference is the player, 2 the sun damage is 2.5, 4 the reference is
    // interior, 8 skip the next damage, 16 the pain timer is -1 (the pain reaction),
    // 32 it is 1 (the equal restart).
    let words: &'static [u32] = &[0, 1, 3, 7, 8, 19, 35, 39];
    Diff::new(entry!(0x0082_9bb0, sun::sun_update(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words), Input::F32])
        .setup(|e, c| {
            let w = world(
                e,
                c.word(0) & 1 != 0,
                if c.word(0) & 2 != 0 { 2.5 } else { 0.0 },
            );
            if c.word(0) & 4 != 0 {
                e.register(0x0057_5d10, |_, _| 1u32.into_ret());
            }
            e.mem.set_u8(w.this + SKIP, u8::from(c.word(0) & 8 != 0));
            if c.word(0) & 16 != 0 {
                e.set_global::<f32>(PAIN_TIMER, -1.0);
            }
            if c.word(0) & 32 != 0 {
                e.set_global::<f32>(PAIN_TIMER, 1.0);
            }
            let _ = w.reference;
            vec![w.this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_effect_on_is_skipped_or_deleted() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_9e00, sun::sun_set_hit_effect(Ptr, u8)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            let w = world(e, false, 2.5);
            let list = e.mem.alloc(8);
            e.mem
                .set_u32(w.this + 0x40, if c.word(0) & 1 != 0 { list } else { 0 });
            if c.word(0) & 2 != 0 {
                e.register(HIT_C4_FN, |_, _| 0u32.into_ret());
            }
            if c.word(0) & 4 != 0 {
                e.mem.set_u32(w.this + 0x2c, 3);
            }
            vec![w.this, u32::from(c.word(0) & 8 == 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_size_save_and_load_by_version() {
    for version in [0x71u32, 0x70] {
        let setup = move |e: &mut Engine, _c: &engine_core::typed::diff::Case| {
            let w = world(e, false, 0.0);
            e.register_double(0x008d_f040, move |_, _| version.into_ret());
            e.register(0x0080_4f80, |_, _| 0x30u32.into_ret());
            vec![w.this, 9]
        };
        Diff::new(entry!(0x0082_a390, sun::sun_get_save_size(Ptr, u32) -> u16))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_a3e0, sun::sun_save_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_a420, sun::sun_load_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(setup)
            .run()
            .assert_same();
    }
}
