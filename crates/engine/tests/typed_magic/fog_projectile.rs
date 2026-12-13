//! `MagicFogProjectile` (`magic::fog_projectile`) against its translations: whether it can
//! update, the target-list insert, the node store, the debug area sphere and the save size.
//!
//! The leaves family is named for the node helpers and the point constructor. The projectile's
//! vtable slots, the effect and setting getters and the scene-object calls are stand-ins.

use super::{ret, st0};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, fog_projectile};

const BLOCK: u32 = 0x0350_0000;
const VTABLE: u32 = 0x0350_1000;
const LIST: u32 = 0x0350_2000;
const OBJECT: u32 = 0x0350_3000;
const OBJECT_VTABLE: u32 = 0x0350_4000;
const SAVE_GAME_ADDR: u32 = 0x011d_e45c;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn can_update() {
    Diff::new(entry!(0x0081_a920, fog_projectile::can_update(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            let this = BLOCK + c.word(0) * 0x100;
            e.mem
                .set_u32(this + 0xb4, if c.word(1) != 0 { 1 } else { 2 });
            e.mem
                .set_u32(this + 8, if c.word(0) != 0 { 0x20 } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn target_list_node_construct() {
    Diff::new(entry!(
        0x0081_aa80,
        fog_projectile::target_list_node_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        vec![BLOCK + c.word(0) * 0x100, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn add_target_pair() {
    Diff::new(entry!(
        0x0081_a960,
        fog_projectile::add_target_pair(Ptr, u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(VTABLE, 0x1000);
        e.mem.map(LIST, 0x1000);
        let this = BLOCK;
        e.mem.set_u32(this + 0x98, 0x77);
        e.mem.set_u32(VTABLE + 4, 0x00ff_6004);
        e.register_double(0x00ff_6004, |_, _| ret(0xaaa0));
        e.register_double(0x0081_0fd0, |e, a| ret(e.mem.u32(a[0] + 0x98)));
        let allocation_fails = c.word(4) != 0;
        e.register_double(0x0040_1000, move |e, _| {
            ret(if allocation_fails {
                0
            } else {
                e.mem.alloc(0xc)
            })
        });
        let first = e.mem.alloc(8);
        e.mem.set_u32(first, VTABLE);
        let second = e.mem.alloc(0x10);
        e.mem
            .set_u32(second + 8, if c.word(1) != 0 { 0x77 } else { 0x78 });
        e.mem
            .set_u32(second + 0xc, if c.word(2) != 0 { 0xbbb0 } else { 0xccc0 });
        if c.word(3) != 0 {
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node, 0xaaa0);
            e.mem.set_u32(node + 4, e.mem.u32(second + 0xc));
            e.mem.set_u32(this + 0xc8, node);
        }
        vec![
            this,
            if c.word(0) != 0 { first } else { 0 },
            if c.word(0) != 0 { second } else { 0 },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn save_size() {
    Diff::new(entry!(
        0x0081_ad00,
        fog_projectile::save_size(Ptr, u32) -> u16
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(SAVE_GAME_ADDR & !0xfff, 0x1000);
        e.mem.set_u32(SAVE_GAME_ADDR, 0x3000);
        e.register_double(0x0081_e830, |_, _| ret(0x1234_0100));
        let version = if c.word(1) != 0 { 0x71 } else { 0x70 };
        e.register_double(0x008d_f040, move |_, _| ret(version));
        let this = BLOCK + c.word(0) * 0x100;
        e.mem
            .set_u32(this + 0xb4, if c.word(2) != 0 { 1 } else { 0 });
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node + 8, 0);
        if c.word(3) != 0 {
            let second = e.mem.alloc(0xc);
            e.mem.set_u32(second + 8, 0);
            e.mem.set_u32(node + 8, second);
        }
        e.mem
            .set_u32(this + 0xc8, if c.word(3) != 0 { node } else { 0 });
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn add_debug_sphere() {
    Diff::new(entry!(0x0081_aab0, fog_projectile::add_debug_sphere(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            e.mem.map(VTABLE, 0x1000);
            e.mem.map(OBJECT, 0x1000);
            e.mem.map(OBJECT_VTABLE, 0x1000);
            let this = BLOCK;
            e.mem.set_u32(this, VTABLE);
            e.mem.set_u32(VTABLE + 0x1d0, 0x00ff_6010);
            e.mem.set_u32(OBJECT_VTABLE + 0x9c, 0x00ff_6014);
            e.mem.set_u32(OBJECT_VTABLE + 0xc, 0x00ff_6018);
            e.mem.set_u32(OBJECT_VTABLE + 0xdc, 0x00ff_601c);
            let object = OBJECT;
            e.mem.set_u32(object, OBJECT_VTABLE);
            let has_object = c.word(0) != 0;
            let has_display = c.word(1) != 0;
            let no_node = c.word(3) != 0;
            e.register_double(0x00ff_6010, move |_, _| {
                ret(if has_object { object } else { 0 })
            });
            e.register_double(0x00ff_6014, move |_, _| ret(u32::from(has_display)));
            e.register_double(0x00ff_6018, move |_, a| ret(if no_node { 0 } else { a[0] }));
            e.register_double(0x00ff_601c, nothing);
            e.register_double(0x0043_8170, |_, a| ret(a[0]));
            e.register_double(0x0043_81b0, nothing);
            e.register_double(0x0058_6150, |_, _| ret(0x900));
            e.register_double(0x0040_4420, |_, _| ret(10));
            let value = e.mem.alloc(4);
            e.mem.set_f32(value, 3.0);
            e.register_double(0x0040_3e20, move |_, _| ret(value));
            e.register_double(0x009c_dae0, |_, _| st0(4.0));
            e.register_double(0x00c5_6680, |_, _| ret(0x5150));
            e.register_double(0x00a5_b950, nothing);
            e.register_double(0x0044_0460, nothing);
            e.register_double(0x0093_1ed0, |e, a| {
                e.mem.set_u32(a[1], 0x4242);
                ret(a[1])
            });
            e.register_double(0x00c8_4470, nothing);
            e.register_double(0x00aa_13e0, |_, _| ret(0x6000));
            e.register_double(0x00a7_5650, |_, a| ret(a[0] + 1));
            e.register_double(0x0045_34f0, nothing);
            e.register_double(0x004b_c450, nothing);
            e.register_double(0x0043_9410, nothing);
            e.register_double(0x00a5_a040, nothing);
            vec![this]
        })
        .run()
        .assert_same();
}
