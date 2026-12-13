//! The projectile classes (`magic::projectiles`) against their translations: the
//! `MagicProjectile` base constructor, the ball, bolt and fog constructors and deleting
//! destructors, the impulse and collision helpers, a point copy and three accessors.
//!
//! The leaves family is named where node/point helpers run. Every callee by address is a
//! stand-in; the settings and float globals are mapped pages with case-chosen values.

use super::{ret, st0};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, projectiles};

const BLOCK: u32 = 0x0360_0000;
const SEEN: u32 = 0x0360_1000;
const VTABLE: u32 = 0x0360_2000;
const OBJECT: u32 = 0x0360_3000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn record_float_at_8() {
    Diff::new(entry!(
        0x0080_f790,
        projectiles::record_float_at_8(Ptr, u32) -> f32
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        let record = BLOCK;
        e.mem.set_u32(
            record + 8,
            if c.word(1) != 0 {
                0x7f80_0001
            } else {
                2.5f32.to_bits()
            },
        );
        e.register_double(0x0043_0830, move |_, _| ret(record));
        vec![0x1234, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn store_byte_at_87() {
    Diff::new(entry!(0x0080_f7b0, projectiles::store_byte_at_87(Ptr, u8)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            let this = BLOCK + c.word(0) * 0x100;
            e.mem.set_u8(this + 0x86, 0x11);
            e.mem.set_u8(this + 0x88, 0x22);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn answers_true() {
    Diff::new(entry!(
        0x0080_f7d0,
        projectiles::answers_true(Ptr, u32, u32) -> bool
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        vec![BLOCK, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_global_point() {
    Diff::new(entry!(0x0080_f760, projectiles::copy_global_point(Ptr, u32) -> u32))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            e.mem.map(0x011f_4000, 0x1000);
            for i in 0..3 {
                e.mem
                    .set_u32(0x011f_426c + 4 * i, c.word(1).wrapping_add(i));
            }
            vec![0x1234, BLOCK]
        })
        .run()
        .assert_same();
}

/// A projectile world: the `MagicProjectile` base constructor's own callees and the sound handle
/// are stand-ins, so the base runs for real (its family is named by the tests). The function under
/// test keeps its own translation.
fn projectile_world(e: &mut Engine, under_test: u32) {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(SEEN, 0x1000);
    e.mem.map(VTABLE, 0x1000);
    if under_test != 0x0081_dbb0 {
        e.register_double(0x0092_eb50, nothing);
        e.register_double(0x0046_a010, nothing);
        e.register_double(0x008d_7510, |_, a| ret(a[0] + 8));
        e.register_double(0x0057_5690, nothing);
        e.register_double(0x0040_1000, |_, _| ret(BLOCK + 0x800));
    }
    e.register_double(0x0041_a250, nothing);
}

#[test]
fn magic_ball_projectile_construct() {
    Diff::new(entry!(
        0x0080_f6e0,
        projectiles::magic_ball_projectile_construct(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        projectile_world(e, 0);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem.set_u32(this + 0xc0, 0xffff_ffff);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_ball_projectile_delete() {
    Diff::new(entry!(
        0x0080_f7e0,
        projectiles::magic_ball_projectile_delete(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0080_fb30, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_bolt_projectile_construct() {
    Diff::new(entry!(
        0x0081_17d0,
        projectiles::magic_bolt_projectile_construct(Ptr) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        projectile_world(e, 0);
        e.mem.map(0x0101_7000, 0x1000);
        e.mem.set_u32(
            0x0101_7a3c,
            if c.word(0) != 0 {
                0x7f80_0001
            } else {
                1.5f32.to_bits()
            },
        );
        e.register_double(0x0063_3c90, |_, _| Ret::default());
        e.register_double(0x0066_b0d0, |_, _| Ret::default());
        e.register_double(0x0081_33d0, nothing);
        let this = BLOCK;
        for i in 0..0x38 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn form_flag_20_is_clear() {
    Diff::new(entry!(
        0x0081_1930,
        projectiles::form_flag_20_is_clear(Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem
            .set_u32(this + 8, if c.word(1) != 0 { 0x20 } else { 0x100 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_bolt_projectile_delete() {
    Diff::new(entry!(
        0x0081_1950,
        projectiles::magic_bolt_projectile_delete(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0081_1e10, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn member_high_half() {
    Diff::new(entry!(0x0081_9250, projectiles::member_high_half(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            let this = BLOCK;
            e.mem
                .set_u32(this + 0x594, if c.word(0) != 0 { c.word(1) } else { 0 });
            e.register_double(0x0043_b4f0, |e, a| {
                e.mem.set_u32(a[1], a[0].wrapping_mul(0x10));
                ret(a[1])
            });
            e.register_double(0x004a_3a20, |e, a| ret(e.mem.u32(a[0]) >> 16));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_fog_projectile_construct() {
    Diff::new(entry!(
        0x0081_92a0,
        projectiles::magic_fog_projectile_construct(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        projectile_world(e, 0);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem.set_u32(this + 0xc8, 0xffff_ffff);
        e.mem.set_u32(this + 0xcc, 0xffff_ffff);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_fog_projectile_delete() {
    Diff::new(entry!(
        0x0081_9330,
        projectiles::magic_fog_projectile_delete(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0081_96e0, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_buffer_destruct() {
    Diff::new(entry!(
        0x0081_db90,
        projectiles::load_game_buffer_destruct_entry(Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0086_46f0, nothing);
        vec![BLOCK + c.word(0) % 0x800]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_buffer_delete() {
    Diff::new(entry!(
        0x0081_db60,
        projectiles::load_game_buffer_delete(Ptr, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0086_46f0, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_construct() {
    Diff::new(entry!(
        0x0081_dbb0,
        projectiles::magic_projectile_construct(Ptr) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        projectile_world(e, 0x0081_dbb0);
        e.register_double(0x0092_eb50, nothing);
        e.register_double(0x0046_a010, nothing);
        e.register_double(0x008d_7510, |_, a| ret(a[0] + 8));
        e.register_double(0x0057_5690, nothing);
        e.register_double(0x0040_1000, |_, _| ret(BLOCK + 0x800));
        let this = BLOCK + c.word(0) * 0x100;
        for offset in [0x88u32, 0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0] {
            e.mem.set_u32(this + offset, 0xffff_ffff);
        }
        e.mem.set_u32(this + 0x20, c.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_delete() {
    Diff::new(entry!(
        0x0081_dcd0,
        projectiles::magic_projectile_delete(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0081_de70, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn activate_and_slot() {
    Diff::new(entry!(
        0x0081_f1e0,
        projectiles::activate_and_slot(Ptr, u32, u32)
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(VTABLE, 0x1000);
        e.register_double(0x00c9_c1d0, nothing);
        e.register_double(0x009d_9f40, move |_, a| ret(a[0] + 0xe0));
        e.mem.set_u32(VTABLE + 0x50, 0x00ff_7000);
        e.register_double(0x00ff_7000, nothing);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem.set_u32(this + 0xe0, VTABLE);
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn apply_impulse() {
    Diff::new(entry!(
        0x0081_f000,
        projectiles::apply_impulse(Ptr, f32, f32, f32, f32, f32, f32, u32)
    ))
    .family(&leaf::LEAVES)
    .family(&magic::MAGIC)
    .inputs(&[
        Input::Of(&[2, 8, 10, 14, 29, 3]),
        Input::Of(&[0x3f80_0000, 0xc000_0000]),
        Input::Of(&[0x4000_0000]),
        Input::Of(&[0x4040_0000]),
        Input::Of(&[0x4080_0000]),
        Input::Of(&[0x40a0_0000]),
        Input::Of(&[0x40c0_0000]),
        Input::Flag,
    ])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(SEEN, 0x1000);
        e.mem.map(VTABLE, 0x1000);
        e.mem.map(OBJECT, 0x1000);
        e.mem.map(0x0105_4000, 0x1000);
        e.mem.map(0x00ff_7000, 0x1000);
        e.mem.map(0x011c_e000, 0x3000);
        e.mem.set_u32(0x0105_46cc, 2.0f32.to_bits());
        for (setting, value) in [
            (0x011c_f9d4u32, 3.0f32),
            (0x011c_ecac, 5.0),
            (0x011c_e3e4, 7.0),
            (0x011c_e798, 11.0),
            (0x011c_f114, 4.0),
            (0x011c_e224, 0.5),
        ] {
            e.mem.set_f32(setting + 4, value);
        }
        let layer = c.word(0);
        let has_object = c.word(7) != 0;
        e.mem.set_u32(VTABLE + 0x98, 0x00ff_7010);
        e.register_double(0x00ff_7010, move |_, _| {
            ret(if has_object { OBJECT } else { 0 })
        });
        e.register_double(0x0043_b4f0, move |e, a| {
            e.mem.set_u32(a[1], layer);
            ret(a[1])
        });
        e.register_double(0x0043_b4d0, |e, a| ret(e.mem.u32(a[0]) & 0x7f));
        e.register_double(0x0040_3e20, |_, a| ret(a[0] + 4));
        e.register_double(0x004b_5400, |_, _| st0(2.0));
        e.register_double(0x004a_3e00, |e, a| {
            for i in 0..3 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            Ret::default()
        });
        e.register_double(0x0062_aea0, nothing);
        e.register_double(0x005d_bf20, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0062_7920, nothing);
        e.register_double(0x0048_3710, nothing);
        e.register_double(0x004a_e750, |_, _| ret(0x4400));
        e.register_double(0x00c9_c1d0, nothing);
        e.mem.set_u32(SEEN, 0x00ff_7018);
        e.mem.set_u32(0x00ff_7018 + 0x50, 0x00ff_701c);
        e.register_double(0x009d_9f40, |_, _| ret(SEEN));
        e.register_double(0x00ff_701c, nothing);
        let reference = BLOCK + 0x100;
        e.mem.set_u32(reference, VTABLE);
        vec![
            BLOCK,
            c.word(1),
            c.word(2),
            c.word(3),
            c.word(4),
            c.word(5),
            c.word(6),
            reference,
        ]
    })
    .run()
    .assert_same();
}
