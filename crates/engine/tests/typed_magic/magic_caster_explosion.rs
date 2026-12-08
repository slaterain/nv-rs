//! The `MagicCaster` explosions (`magic::magic_caster_explosion`) against their translations:
//! `CheckWillKill`, `DoExplosion`, the phantom's body list, the body impulse, `ExplodeActor`
//! and the line-of-sight pick.
//!
//! What stands in: the actors', targets' and worlds' vtable slots, the settings, the Havok and
//! node functions. Where a test names the magic family, the batch's own functions run natively
//! in the typed run.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_caster_explosion as explosion};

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

/// A `float` setting read through `00403e20`: each named setting's value.
fn settings(e: &mut Engine, values: &[(u32, f32)]) {
    let values = values.to_vec();
    e.register_double(0x0040_3e20, move |e, a| {
        let value = values
            .iter()
            .find(|(s, _)| *s == a[0])
            .map(|(_, v)| *v)
            .unwrap_or(0.0);
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, value);
        p.into_ret()
    });
}

/// The constants at their addresses: the doubles `0.0`, `0.5`, `2.0`, `0.75`, the float `4.0`,
/// the default point and the explosion offset.
fn constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_d000,
        0x0101_e000,
        0x011a_9000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_de30, 0.75);
    e.mem.set_f32(0x0101_e570, 4.0);
    e.mem.set_u32(0x011f_426c, 0x1010);
    e.mem.set_u32(0x011f_4270, 0x2020);
    e.mem.set_u32(0x011f_4274, 0x3030);
    e.mem.set_u32(0x011a_9478, 0x1111);
    e.mem.set_u32(0x011a_947c, 0x2222);
    e.mem.set_u32(0x011a_9480, 0x3333);
}

const AREA_FACTOR: u32 = 0x011d_15e0;
const FORCE_LIMIT_SETTING: u32 = 0x011d_1884;
const FORCE_SCALE_SETTING: u32 = 0x011d_1b8c;
const PUSH_THRESHOLD_SETTING: u32 = 0x011d_180c;
const PLAYER: u32 = 0x011d_ea3c;
const FTOL: u32 = 0x00ec_62c0;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const EXPLOSION_FORCE: u32 = 0x0064_9300;
const GET_MAGIC_EFFECT_COST: u32 = 0x0064_90b0;
const SETTING_BASE_COST: u32 = 0x0063_9b20;
const EFFECT_ITEM_GET_MAGNITUDE: u32 = 0x0040_4390;
const EFFECT_ITEM_GET_DURATION: u32 = 0x0040_44d0;
const PHANTOM_INFO_CONSTRUCT: u32 = 0x0056_e4e0;
const PHANTOM_INFO_DESTRUCT: u32 = 0x0056_d730;
const POINT_SUM: u32 = 0x0043_9e90;
const VECTOR_COPY: u32 = 0x004a_3e00;
const DEFAULT_LAYER: u32 = 0x005d_be10;
const FILTER_INFO: u32 = 0x0062_2290;
const AABB_PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
const AABB_PHANTOM_DESTRUCT: u32 = 0x00c9_f530;
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
const PHANTOM_REMOVE: u32 = 0x00c9_f420;
const PROXY_ENTRY: u32 = 0x0062_9ab0;
const ENTRY_REFERENCE: u32 = 0x004b_59f0;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CHARACTER_PROXY: u32 = 0x004a_e750;
const PROXY_LIST: u32 = 0x0045_c650;
const BODY_POSITION: u32 = 0x0063_10c0;
const COPY_POINT: u32 = 0x0045_8620;
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const POINT_COMPONENT: u32 = 0x004a_51b0;
const POINT_SCALED: u32 = 0x0045_bb20;
const BODY_MASS: u32 = 0x004b_4ea0;
const MASS_VECTOR: u32 = 0x005d_bf20;
const VECTOR_MULTIPLY: u32 = 0x0062_7920;
const HKP_ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const HKP_ENTITY_MOTION: u32 = 0x009d_9f40;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const ACTOR_FATIGUE: u32 = 0x0089_3530;
const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const TRANSFORM_CONSTRUCT: u32 = 0x0047_6a80;
const INVERT_TRANSFORM: u32 = 0x004b_4880;
const TRANSFORM_POINT: u32 = 0x0052_4c40;
const NODE_TRANSFORM: u32 = 0x0046_1130;
const CONSOLE_ENABLED: u32 = 0x005b_6f70;
const ACTOR_NAME: u32 = 0x0055_d520;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_SET_FILTER: u32 = 0x004a_3f70;
const PICK_SET_FROM: u32 = 0x004a_3da0;
const PICK_SET_TO: u32 = 0x004a_3eb0;
const FILTER_CONSTRUCT: u32 = 0x008c_71b0;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
const CONTROLLER_GROUP: u32 = 0x0081_9250;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const GET_HEIGHT: u32 = 0x0088_53a0;
const PARENT_CELL: u32 = 0x008d_6f30;
const EFFECT_LIST_IS_HOSTILE: u32 = 0x0040_5d80;
const ACTOR_HEALTH: u32 = 0x0056_8ad0;
const DURATION_PART: u32 = 0x0040_4010;
const DURATION_SCALE: u32 = 0x0040_ebd0;
const ADJUST_HEALTH_MODIFIER: u32 = 0x0088_08a0;
const ACTIVE_EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_USES_OWN_VALUE: u32 = 0x0040_3e80;
const SETTING_ACTOR_VALUE: u32 = 0x0058_6150;
const EFFECT_ITEM_ACTOR_VALUE: u32 = 0x0040_3ea0;
const ACTIVE_EFFECT_MAGNITUDE: u32 = 0x0049_5460;
const ACTIVE_EFFECT_DURATION: u32 = 0x007d_f1f0;

#[test]
fn check_will_kill_adds_up_the_spells_effects() {
    Diff::new(entry!(
        0x0081_7970,
        explosion::magic_caster_check_will_kill(Ptr, u32, u32) -> bool
    ))
    .goes_by_address(&[0x0081_5410])
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        let effect = e.mem.alloc(0x40);
        e.mem.set_u32(effect + 8, 0x7777);
        let node = e.mem.alloc(8);
        let has_effect = w >= 5;
        e.mem.set_u32(node, if has_effect { effect } else { 0 });
        // The caster actor: `this - 0x88`.
        let base = e.mem.alloc(0x100);
        let this = base + 0x88;
        let caster_vt = e.mem.alloc(0x200);
        e.mem.set_u32(this, caster_vt);
        e.mem.set_u32(caster_vt + 0x2c, 0x0300_002c);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0101);
        let is_actor = w & 1 != 0;
        e.register_double(0x0300_0101, move |_, _| ret(u32::from(is_actor)));
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        let target = object(e, &[(4, 0x0300_0004), (8, 0x0300_0008)]);
        let reference = object(e, &[(0x100, 0x0300_0102), (0x1d0, 0x0300_01d0)]);
        e.register_double(0x0300_0004, move |_, _| {
            ret(if w >= 1 { reference } else { 0 })
        });
        e.register_double(0x0300_0008, move |_, _| ret(if w >= 1 { node } else { 0 }));
        e.register_double(0x0300_0102, move |_, _| ret(u32::from(w >= 2)));
        e.register_double(0x0300_01d0, move |_, _| ret(u32::from(w >= 3)));
        e.register_double(EFFECT_LIST_IS_HOSTILE, move |_, _| ret(u32::from(w >= 4)));
        e.register_double(ACTOR_HEALTH, |_, _| st0(10.0));
        e.register_double(ACTIVE_EFFECT_SETTING, |_, _| ret(0x8888));
        e.register_double(SETTING_USES_OWN_VALUE, move |_, _| {
            ret(u32::from(w & 8 != 0))
        });
        e.register_double(SETTING_ACTOR_VALUE, |_, _| ret(0x10));
        e.register_double(EFFECT_ITEM_ACTOR_VALUE, |_, _| ret(0x10));
        e.register_double(SETTING_HAS_FLAG, |_, a| ret(u32::from(a[1] == 4)));
        e.register_double(ACTIVE_EFFECT_MAGNITUDE, |_, _| st0(2.0));
        e.register_double(ACTIVE_EFFECT_DURATION, move |_, _| {
            st0(if w & 0x10 != 0 { 3.0 } else { 0.0 })
        });
        e.register_double(DURATION_PART, |_, _| st0(1.5));
        e.register_double(DURATION_SCALE, |_, _| st0(2.0));
        e.register_double(ADJUST_HEALTH_MODIFIER, |_, _| st0(1.0));
        vec![this, if w == 0 { 0 } else { target }, 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn the_phantom_body_list_needs_a_proxy() {
    Diff::new(entry!(0x0081_8110, explosion::fn_00818110(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let proxy = e.mem.alloc(8);
            let has = case.word(0) != 0;
            e.register_double(CHARACTER_PROXY, move |_, _| {
                ret(if has { proxy } else { 0 })
            });
            e.register_double(PROXY_LIST, |_, _| ret(0x4321));
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn a_body_gets_the_explosions_impulse() {
    Diff::new(entry!(
        0x0081_8150,
        explosion::fn_00818150(Ptr, u32, u32, u32, u32, u32, f32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        constants(e);
        settings(
            e,
            &[
                (AREA_FACTOR, 1.0),
                (FORCE_LIMIT_SETTING, 3.0),
                (FORCE_SCALE_SETTING, 0.5),
            ],
        );
        e.register_double(FTOL, |_, _| ret(2));
        e.register_double(EFFECT_ITEM_GET_AREA, |_, _| ret(4));
        let positive = case.word(0) != 0;
        e.register_double(EXPLOSION_FORCE, move |_, _| {
            st0(if positive { 5.0 } else { 0.0 })
        });
        let source_point = e.mem.alloc(0xc);
        e.mem.set_u32(source_point, 0x1111);
        e.mem.set_u32(source_point + 4, 0x2222);
        e.mem.set_u32(source_point + 8, 0x3333);
        e.register_double(BODY_POSITION, move |_, _| ret(source_point));
        e.register_double(COPY_POINT, |e, a| {
            for i in 0..3 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(POINT_DIFFERENCE, |e, a| {
            for i in 0..3 {
                let word = e
                    .mem
                    .u32(a[0] + 4 * i)
                    .wrapping_sub(e.mem.u32(a[2] + 4 * i));
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(UNITIZE_GET_LENGTH, |_, _| st0(2.5));
        let component = e.mem.alloc(4);
        e.mem.set_f32(component, 1.0);
        e.register_double(POINT_COMPONENT, move |_, _| ret(component));
        e.register_double(POINT_SCALED, |e, a| {
            for i in 0..3 {
                let word = e.mem.u32(a[0] + 4 * i);
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(BODY_MASS, |_, _| st0(60.0));
        e.register_double(VECTOR_COPY, ok);
        e.register_double(MASS_VECTOR, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        let _ = VECTOR_MULTIPLY;
        e.register_double(VECTOR_MULTIPLY, ok);
        e.register_double(HKP_ENTITY_ACTIVATE, ok);
        let motion = object(e, &[(0x4c, 0x0300_004c)]);
        e.register_double(HKP_ENTITY_MOTION, move |_, _| ret(motion));
        e.register_double(0x0300_004c, ok);
        let body = object(e, &[]);
        vec![body, 0x1000, 1, 2, 3, 0x44, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn an_actor_explosion_pushes_or_knocks_down() {
    Diff::new(entry!(
        0x0081_8310,
        explosion::magic_caster_explode_actor(Ptr, u32, u32, u32, u32, u32, f32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        settings(
            e,
            &[
                (AREA_FACTOR, 1.0),
                (FORCE_LIMIT_SETTING, 100.0),
                (FORCE_SCALE_SETTING, 1.0),
                (PUSH_THRESHOLD_SETTING, if w & 1 != 0 { 1.0 } else { 100.0 }),
            ],
        );
        e.register_double(FTOL, |_, _| ret(2));
        e.register_double(EFFECT_ITEM_GET_AREA, |_, _| ret(4));
        e.register_double(EXPLOSION_FORCE, |_, _| st0(2.0));
        let actor = object(
            e,
            &[
                (0x1dc, 0x0300_01dc),
                (0x1d8, 0x0300_01d8),
                (0x1f4, 0x0300_01f4),
                (0x478, 0x0300_0478),
            ],
        );
        let top = e.mem.alloc(0xc);
        let bottom = e.mem.alloc(0xc);
        e.mem.set_u32(top + 8, 10);
        e.mem.set_u32(bottom + 8, 4);
        e.register_double(0x0300_01dc, move |_, _| ret(top));
        e.register_double(0x0300_01d8, move |_, _| ret(bottom));
        let position = e.mem.alloc(0xc);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        e.register_double(0x0300_0478, ok);
        e.register_double(POINT_DIFFERENCE, |e, a| {
            for i in 0..3 {
                let word = e
                    .mem
                    .u32(a[0] + 4 * i)
                    .wrapping_sub(e.mem.u32(a[2] + 4 * i));
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(POINT_LENGTH, |_, _| st0(1.5));
        e.register_double(ACTOR_FATIGUE, |_, _| st0(0.5));
        e.register_double(CLAMPED_ACTOR_VALUE, |_, _| ret(0x40));
        let process = object(e, &[(0x418, 0x0300_0418)]);
        e.register_double(0x0300_0418, ok);
        // The caster: `this` is the caster object, `this - 0x88` its actor.
        let base = e.mem.alloc(0x100);
        let this = base + 0x88;
        let caster_vt = e.mem.alloc(0x200);
        e.mem.set_u32(this, caster_vt);
        e.mem.set_u32(caster_vt + 0x2c, 0x0300_002c);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(w >= 2)));
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        e.mem.set_u32(actor + 0x68, process);
        let actor_vt = e.mem.alloc(0x800);
        e.mem.set_u32(base, actor_vt);
        e.mem.set_u32(actor_vt + 0x1d0, 0x0300_02d0);
        let node = object(e, &[]);
        e.register_double(0x0300_02d0, move |_, _| ret(if w >= 3 { node } else { 0 }));
        e.register_double(TRANSFORM_CONSTRUCT, ok);
        let own = e.mem.alloc(0x40);
        e.register_double(NODE_TRANSFORM, move |_, _| ret(own));
        e.register_double(INVERT_TRANSFORM, ok);
        e.register_double(TRANSFORM_POINT, |e, a| {
            for i in 0..3 {
                let word = e.mem.u32(a[2] + 4 * i);
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            ret(a[1])
        });
        e.register_double(CONSOLE_ENABLED, move |_, _| ret(u32::from(w & 4 != 0)));
        e.register_double(ACTOR_NAME, |_, _| ret(0x1234));
        e.register_double(CONSOLE_PRINT, ok);
        vec![this, actor, 1, 2, 3, 0x44, 1.5f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn an_explosion_makes_its_phantom_and_tests_the_actors() {
    Diff::new(entry!(
        0x0081_7b90,
        explosion::magic_caster_do_explosion(Ptr, u32, u32, u32, u32, u32, u32, u32, f32, f32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        constants(e);
        e.map(0x011d_e000, 0x1000);
        e.mem.set_u32(PLAYER, 0);
        settings(e, &[(AREA_FACTOR, 1.0)]);
        let flagged = case.word(0) != 0;
        e.register_double(EFFECT_ITEM_SETTING, |_, _| ret(0x4444));
        e.register_double(SETTING_HAS_FLAG, move |_, _| ret(u32::from(flagged)));
        e.register_double(EFFECT_ITEM_GET_AREA, |_, _| ret(4));
        e.register_double(EFFECT_ITEM_GET_MAGNITUDE, |_, _| ret(3));
        e.register_double(EFFECT_ITEM_GET_DURATION, |_, _| ret(2));
        e.register_double(FTOL, |_, _| ret(2));
        e.register_double(SETTING_BASE_COST, |_, _| st0(1.0));
        e.register_double(GET_MAGIC_EFFECT_COST, |_, _| st0(7.0));
        e.register_double(PHANTOM_INFO_CONSTRUCT, ok);
        e.register_double(POINT_SUM, |e, a| {
            for i in 0..3 {
                let word = e.mem.u32(a[0] + 4 * i);
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            ret(a[1])
        });
        e.register_double(VECTOR_COPY, ok);
        e.register_double(DEFAULT_LAYER, |_, _| ret(2));
        e.register_double(FILTER_INFO, |e, a| {
            e.mem.set_u32(a[0], 0x9999);
            ret(a[0])
        });
        e.register_double(AABB_PHANTOM_CONSTRUCT, ok);
        e.register_double(CELL_HAVOK_WORLD, |_, _| ret(0x5000));
        e.register_double(WORLD_OBJECT_ADD, ok);
        e.register_double(CHARACTER_PROXY, |_, _| ret(0x6000));
        let bodies = e.mem.alloc(8);
        e.register_double(PROXY_LIST, move |_, _| ret(bodies));
        e.register_double(PHANTOM_REMOVE, ok);
        e.register_double(AABB_PHANTOM_DESTRUCT, ok);
        e.register_double(PHANTOM_INFO_DESTRUCT, ok);
        let this = object(e, &[(0x2c, 0x0300_002c)]);
        e.register_double(0x0300_002c, |_, _| ret(0));
        let effect = e.mem.alloc(0x20);
        vec![
            this,
            1,
            2,
            3,
            0x5000,
            0x7777,
            effect,
            0,
            1.0f32.to_bits(),
            1.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn the_line_of_sight_pick() {
    Diff::new(entry!(
        0x0081_90d0,
        explosion::magic_caster_run_explosion_los_pick(Ptr, u32, u32, u32, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        let actor = object(e, &[(0x1f4, 0x0300_01f4)]);
        let position = e.mem.alloc(0xc);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        let cell = e.mem.alloc(0x10);
        e.register_double(PARENT_CELL, move |_, _| ret(if w >= 1 { cell } else { 0 }));
        let world = object(e, &[(0xc8, 0x0300_00c8)]);
        e.register_double(CELL_HAVOK_WORLD, move |_, _| {
            ret(if w >= 1 { world } else { 0 })
        });
        e.register_double(0x0300_00c8, move |_, _| ret(u32::from(w >= 2)));
        e.register_double(SET_MULTI_LAYER_COLLISION, ok);
        e.register_double(GET_HEIGHT, |_, _| st0(6.0));
        e.register_double(PICK_CONSTRUCT, ok);
        e.register_double(FILTER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        e.register_double(FILTER_SET_LAYER, ok);
        e.register_double(GET_CHAR_CONTROLLER, move |_, _| {
            ret(if w >= 3 { 0x3000 } else { 0 })
        });
        e.register_double(CONTROLLER_GROUP, |_, _| ret(0x77));
        e.register_double(DEFAULT_LAYER, |_, _| ret(2));
        e.register_double(FILTER_SET_GROUP, ok);
        e.register_double(PICK_SET_FILTER, ok);
        e.register_double(PICK_SET_FROM, ok);
        e.register_double(PICK_SET_TO, ok);
        vec![e.mem.alloc(0x10), 1, 2, 3, if w == 0 { 0 } else { actor }]
    })
    .run()
    .assert_same();
}
