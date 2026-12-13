//! `MagicTarget`'s base (`magic::magic_target_base`) against its translations: the
//! constructor, the destructor body, the scalar deleting destructor, the two vtable answers and
//! the condition re-evaluation walk.
//!
//! The list node helpers are the leaves family's, so it is named where they run. The target's
//! vtable (slot 8: the effect list) and the effect getters are stand-ins.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, magic_target_base};

const BLOCK: u32 = 0x0320_0000;
const VTABLE: u32 = 0x0320_1000;
const SLOT_LIST: u32 = 0x00ff_2008;
const LIST: u32 = 0x0320_2000;
const COMPARED_DOUBLE: u32 = 0x0101_2060;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The target at `BLOCK`, its vtable answering slot 8 with [`LIST`].
fn target(e: &mut Engine) -> u32 {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(VTABLE, 0x1000);
    e.mem.set_u32(VTABLE + 8, SLOT_LIST);
    e.register_double(SLOT_LIST, |_, _| ret(LIST));
    let this = BLOCK;
    e.mem.set_u32(this, VTABLE);
    this
}

#[test]
fn magic_target_constructs() {
    Diff::new(entry!(
        0x0082_2a40,
        magic_target_base::magic_target_construct(Ptr) -> Ptr
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0096_a2d0, nothing);
        let this = BLOCK + c.word(0) * 0x200;
        e.mem.set_u8(this + 4, 1);
        e.mem.set_u8(this + 5, 1);
        vec![this]
    })
    .run()
    .assert_same();
}

/// A list of two nodes holding `first` and `second`, the third word of each the next node.
fn linked(e: &mut Engine, first: u32, second: u32) -> u32 {
    let a = LIST;
    let b = LIST + 0x20;
    e.mem.set_u32(a, first);
    e.mem.set_u32(a + 4, b);
    e.mem.set_u32(b, second);
    e.mem.set_u32(b + 4, 0);
    a
}

#[test]
fn magic_target_destructs() {
    Diff::new(entry!(
        0x0082_2a80,
        magic_target_base::magic_target_destruct(Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(LIST, 0x1000);
        e.register_double(0x0040_1030, nothing);
        e.register_double(0x0047_0470, nothing);
        e.register_double(0x0046_ffb0, nothing);
        let this = BLOCK;
        let head = if c.word(0) != 0 {
            linked(
                e,
                if c.word(1) != 0 { 0x7100 } else { 0 },
                if c.word(1) != 0 { 0x7300 } else { 0 },
            )
        } else {
            0
        };
        e.mem.set_u32(this + 8, head);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_target_deletes() {
    Diff::new(entry!(
        0x0082_29d0,
        magic_target_base::magic_target_delete(Ptr, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0081_de70, nothing);
        e.register_double(0x0040_1030, nothing);
        vec![BLOCK + c.word(0) * 0x200, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_destruct_forward() {
    Diff::new(entry!(
        0x0082_2a00,
        magic_target_base::magic_projectile_destruct_forward(Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0081_de70, nothing);
        vec![BLOCK + c.word(0) % 0x800]
    })
    .run()
    .assert_same();
}

#[test]
fn check_resistance() {
    Diff::new(entry!(
        0x0082_2a20,
        magic_target_base::check_resistance(Ptr, f32)
    ))
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.mem.map(COMPARED_DOUBLE & !0xfff, 0x1000);
        e.mem.set_f64(COMPARED_DOUBLE, 2.5);
        vec![BLOCK + c.word(0) * 0x200, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn answers_one() {
    Diff::new(entry!(
        0x0082_2a70,
        magic_target_base::answers_one(Ptr, u32, u32, u32) -> f32
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        vec![BLOCK, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn evaluate_effect_conditions() {
    Diff::new(entry!(
        0x0082_55a0,
        magic_target_base::evaluate_effect_conditions(Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = target(e);
        e.mem.map(LIST, 0x1000);
        // A flagged effect, a null item, a displaced effect, a plain one.
        let effects = [0x100u32, 0, 0x300, 0x400];
        let mut next = 0;
        let mut first = 0;
        for &effect in effects.iter().rev() {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, effect);
            e.mem.set_u32(node + 4, next);
            next = node;
            first = node;
        }
        e.mem.set_u32(LIST, first);
        e.register_double(0x007d_f210, |_, a| ret(u32::from(a[0] == 0x100)));
        e.register_double(0x0080_41a0, |_, a| ret(u32::from(a[0] == 0x300)));
        e.register_double(0x0080_43f0, nothing);
        let _ = c;
        vec![this]
    })
    .run()
    .assert_same();
}
