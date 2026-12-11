//! The magic hit effects and the shader hit helper (`magic::hit_effects`) against their
//! translations: the two global accesses, the shader-hit distance test, and the
//! `MagicHitEffect`, `MagicModelHitEffect` and `MagicShaderHitEffect` constructors.
//!
//! The distance test's world is the translation's own test world: a player and a reference
//! sharing a vtable whose slots are stand-ins, the shader word set, the setting value, and a
//! hit effect block whose slot +0xC4 answers true. The case chooses the reference, the
//! distance's sign, the flag and a NaN setting.

use super::{ret, st0};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, hit_effects};

const BLOCK: u32 = 0x0370_0000;
const VTABLE: u32 = 0x0370_1000;
const POSITION: u32 = 0x0370_2000;
const PLAYER_ADDR: u32 = 0x011d_ea3c;
const SHADER_ADDR: u32 = 0x011c_3588;
const HIT_FLOAT: u32 = 0x0101_2054;
const LIFETIME: u32 = 0x0101_6970;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn clear_hit_flag() {
    Diff::new(entry!(0x0080_cec0, hit_effects::clear_hit_flag()))
        .inputs(&[])
        .setup(|e, _| {
            e.mem.map(0x011d_c000, 0x100);
            e.mem.set_u32(0x011d_c034, 0xffff_ffff);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_word() {
    Diff::new(entry!(0x0080_d0d0, hit_effects::shader_word() -> u32))
        .inputs(&[])
        .setup(|e, _| {
            e.mem.map(0x011c_3000, 0x1000);
            e.mem.set_u32(0x011c_3588, 0x4321);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_hit_distance_test() {
    Diff::new(entry!(
        0x0080_ced0,
        hit_effects::shader_hit_distance_test(u32, u8) -> bool
    ))
    .family(&leaf::LEAVES)
    .family(&magic::MAGIC)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(VTABLE, 0x1000);
        e.mem.map(POSITION, 0x1000);
        e.mem.map(0x011c_3000, 0x1000);
        e.mem.map(0x011d_e000, 0x1000);
        e.mem.map(0x0101_2000, 0x1000);
        e.mem.map(0x011e_0000, 0x1000);
        e.mem
            .set_u32(SHADER_ADDR, if c.word(3) != 0 { 0 } else { 0x6600 });
        e.mem.set_u32(HIT_FLOAT, (-1.0f32).to_bits());
        e.mem.set_u32(VTABLE + 0x1f4, 0x00ff_8000);
        e.mem.set_u32(VTABLE + 0x22c, 0x00ff_8004);
        let player = BLOCK + 0x100;
        e.mem.set_u32(player, VTABLE);
        e.mem.set_u32(PLAYER_ADDR, player);
        let reference = if c.word(4) != 0 {
            player
        } else {
            BLOCK + 0x200
        };
        e.mem.set_u32(reference, VTABLE);
        e.mem.set_f32(POSITION, 1.0);
        e.mem.set_f32(POSITION + 4, 2.0);
        e.mem.set_f32(POSITION + 8, 3.0);
        let value = BLOCK + 0x300;
        e.mem
            .set_f32(value, if c.word(2) != 0 { f32::NAN } else { 2.0 });
        e.mem.set_u32(reference + 0x68, reference);
        e.mem.set_u32(reference + 0x28, u32::from(c.word(6) != 0));
        let slot_22c = c.word(5) != 0;
        let form_flag = c.word(7) != 0;
        e.register_double(0x0040_3e20, move |_, _| ret(value));
        e.register_double(0x00ff_8000, |_, _| ret(POSITION));
        e.register_double(0x00ff_8004, move |_, _| ret(u32::from(slot_22c)));
        let effect_vtable = BLOCK + 0x400;
        e.mem.set_u32(effect_vtable, 0x00ff_8008);
        e.mem.set_u32(effect_vtable + 0xc4, 0x00ff_800c);
        e.register_double(0x00ff_8008, nothing);
        e.register_double(0x00ff_800c, |_, _| ret(1));
        let block = BLOCK + 0x500;
        e.mem.set_u32(block, effect_vtable);
        e.register_double(0x0043_9ef0, |_, a| ret(a[1]));
        let distance = if c.word(1) != 0 { -1.0f64 } else { 1.0f64 };
        e.register_double(0x004a_7290, move |_, _| st0(distance));
        e.register_double(0x0047_7ba0, move |_, _| ret(u32::from(form_flag)));
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        e.register_double(0x0081_f580, |_, a| ret(a[0]));
        e.register_double(0x0097_3fd0, nothing);
        e.register_double(0x0097_4a50, nothing);
        vec![reference, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_hit_effect_construct() {
    Diff::new(entry!(
        0x0081_b650,
        hit_effects::magic_hit_effect_construct(Ptr) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(0x0101_6000, 0x1000);
        e.mem.set_u32(
            LIFETIME,
            if c.word(1) != 0 {
                0x7f80_0001
            } else {
                2.5f32.to_bits()
            },
        );
        e.register_double(0x0068_27b0, nothing);
        let this = BLOCK + c.word(0) * 0x100;
        for i in 0..10 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_model_hit_effect_construct() {
    Diff::new(entry!(
        0x0081_c530,
        hit_effects::magic_model_hit_effect_construct(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(0x0101_6000, 0x1000);
        e.mem.set_u32(LIFETIME, 2.5f32.to_bits());
        e.register_double(0x0068_27b0, nothing);
        for addr in [0x0063_3c90, 0x0066_b0d0, 0x0044_dee0] {
            e.register_double(addr, nothing);
        }
        let this = BLOCK + c.word(0) * 0x100;
        for i in 0..15 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_construct() {
    Diff::new(entry!(
        0x0081_f220,
        hit_effects::magic_shader_hit_effect_construct(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(0x0101_6000, 0x1000);
        e.mem.set_u32(LIFETIME, 2.5f32.to_bits());
        e.register_double(0x0068_27b0, nothing);
        for addr in [0x0082_2530, 0x0082_2580, 0x0063_3c90, 0x0066_b0d0] {
            e.register_double(addr, nothing);
        }
        let this = BLOCK + c.word(0) * 0x100;
        for i in 0..0x1b {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}
