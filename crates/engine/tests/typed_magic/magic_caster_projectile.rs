//! The `MagicCaster` projectile and light (`magic::magic_caster_projectile`) against their
//! translations: `FireProjectile`, the light's update and its fade test.
//!
//! What stands in: the caster's, actor's and reference's vtable slots, the projectile and node
//! functions, the settings and the constants. Where a test names the magic family, the batch's
//! own functions run natively in the typed run.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, F32_VALUES};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_caster_projectile as projectile};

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

fn constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0104_e000,
        0x011d_1000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0104_ee98, 0.7);
    e.mem.set_u32(0x011f_426c, 0x1010);
    e.mem.set_u32(0x011f_4270, 0x2020);
    e.mem.set_u32(0x011f_4274, 0x3030);
}

const PLAYER: u32 = 0x011d_ea3c;
const SPEED_SETTING: u32 = 0x011d_16f8;
const SETTING_VALUE: u32 = 0x0040_3e20;
const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
const GET_AV_EFFECT: u32 = 0x0040_a300;
const ANGLES: u32 = 0x0043_0830;
const MAGIC_NODE_POSITION: u32 = 0x0045_bb80;
const MAGIC_LIGHT_DELETE: u32 = 0x0080_fcc0;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
const PROJECTILE_LAUNCH: u32 = 0x0081_e040;
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
const GET_LOOKING: u32 = 0x0093_1d70;
const ANGLE_TO_TARGET: u32 = 0x009a_86e0;
const ANGLE_TO_TARGET_OV2: u32 = 0x009a_87f0;
const COMBAT_SEGMENT: u32 = 0x0098_1920;
const POINT_ADD: u32 = 0x0063_c8a0;
const POINT_SUM: u32 = 0x0043_9e90;

#[test]
fn the_light_fades_above_zero() {
    Diff::new(entry!(0x0081_8ba0, projectile::fn_00818ba0(Ptr) -> bool))
        .inputs(&[Input::Of(F32_VALUES)])
        .setup(|e, case| {
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x14, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn the_light_updates_and_is_deleted_once_faded() {
    Diff::new(entry!(0x0081_8b10, projectile::fn_00818b10(Ptr, f32)))
        .goes_by_address(&[0x0081_8ba0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::F32])
        .setup(|e, case| {
            let w = case.word(0);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            let this = object(e, &[(0x34, 0x0300_0034)]);
            let light = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, if w & 1 != 0 { light } else { 0 });
            e.mem
                .set_u32(light + 0x14, if w & 4 != 0 { 0x3f80_0000 } else { 0 });
            e.register_double(MAGIC_LIGHT_UPDATE, ok);
            e.register_double(MAGIC_LIGHT_DELETE, ok);
            e.register_double(0x0300_0034, move |_, _| {
                ret(if w & 2 != 0 { 0x4444 } else { 0 })
            });
            vec![this, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fire_projectile_launches_from_an_actor_or_a_reference() {
    Diff::new(entry!(
        0x0081_8610,
        projectile::magic_caster_fire_projectile(Ptr)
    ))
    .goes_by_address(&[0x0081_5410])
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        e.mem
            .set_u32(PLAYER, if w & 0x40 != 0 { 0x0bad_0001 } else { 0 });
        e.register_double(SETTING_VALUE, |e, _| {
            let p = e.mem.alloc(4);
            e.mem.set_f32(p, 0.5);
            p.into_ret()
        });
        let stats = object(
            e,
            &[
                (0x100, 0x0300_0100),
                (0x1f4, 0x0300_01f4),
                (0x1dc, 0x0300_01dc),
                (0x1d8, 0x0300_01d8),
            ],
        );
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(w & 1 != 0)));
        let reference = stats;
        let desired = object(e, &[(4, 0x0300_0004)]);
        e.register_double(0x0300_0004, |_, _| ret(0x1234));
        let caster_vt_base = e.mem.alloc(0x800);
        let base = e.mem.alloc(0x100);
        let this = base + 0x88;
        e.mem.set_u32(this, caster_vt_base);
        let actor_vt = e.mem.alloc(0x800);
        e.mem.set_u32(base, actor_vt);
        e.mem.set_u32(actor_vt + 0x2bc, 0x0300_02bc);
        e.mem.set_u32(actor_vt + 0x428, 0x0300_0428);
        e.register_double(0x0300_02bc, |_, _| st0(0.5));
        let combat = object(e, &[]);
        e.register_double(0x0300_0428, move |_, _| ret(combat));
        e.mem.set_u32(caster_vt_base + 0x2c, 0x0300_002c);
        e.mem.set_u32(caster_vt_base + 0x30, 0x0300_0030);
        e.mem.set_u32(caster_vt_base + 0x34, 0x0300_0034);
        e.mem.set_u32(caster_vt_base + 0x44, 0x0300_0044);
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        let node = e.mem.alloc(0x20);
        e.register_double(0x0300_0030, move |_, _| {
            ret(if w & 8 != 0 { node } else { 0 })
        });
        e.register_double(0x0300_0034, |_, _| ret(0x9999));
        e.register_double(0x0300_0044, move |_, _| {
            ret(if w & 4 != 0 { desired } else { 0 })
        });
        let position = e.mem.alloc(0xc);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        let top = e.mem.alloc(0xc);
        let bottom = e.mem.alloc(0xc);
        e.mem.set_u32(top + 8, 10);
        e.mem.set_u32(bottom + 8, 4);
        e.register_double(0x0300_01dc, move |_, _| ret(top));
        e.register_double(0x0300_01d8, move |_, _| ret(bottom));
        e.register_double(PROJECTILE_SPEED, |_, _| st0(3.0));
        e.register_double(ANGLE_TO_TARGET, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(ANGLES, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(POINT_SUM, |e, a| {
            for i in 0..3 {
                let word = e
                    .mem
                    .u32(a[0] + 4 * i)
                    .wrapping_add(e.mem.u32(a[2] + 4 * i));
                e.mem.set_u32(a[1] + 4 * i, word);
            }
            ret(a[1])
        });
        e.register_double(POINT_ADD, |e, a| {
            for i in 0..3 {
                let word = e
                    .mem
                    .u32(a[0] + 4 * i)
                    .wrapping_add(e.mem.u32(a[1] + 4 * i));
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(GET_COSTLIEST_EFFECT, move |_, _| {
            ret(if w & 2 != 0 { 0x5555 } else { 0 })
        });
        e.register_double(GET_AV_EFFECT, |_, _| ret(0x6666));
        e.register_double(GET_LOOKING, |_, _| st0(0.25));
        e.register_double(MAGIC_NODE_POSITION, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(0x0098_1920, |_, _| ret(7));
        e.register_double(ANGLE_TO_TARGET_OV2, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(PROJECTILE_LAUNCH, ok);
        e.register_double(MAGIC_LIGHT_DELETE, ok);
        vec![this]
    })
    .run()
    .assert_same();
}
