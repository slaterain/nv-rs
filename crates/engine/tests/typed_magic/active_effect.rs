//! `ActiveEffect`'s constructor, flag setter, destructor body and scalar deleting destructor
//! (`magic::active_effect`) against their translations.
//!
//! The world is the effect's 0x48-byte block with a spell whose vtable answers its slot 0x18,
//! an effect item (its magnitude, duration and list stand-ins), a hit-effect list and a valid
//! sound handle. The list helper functions are the leaves family's, so it is named.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::active_effect::ActiveEffect;
use engine_typed::magic::{self, active_effect};

const BLOCK: u32 = 0x0310_0000;
const SPELL: u32 = 0x0310_1000;
const SPELL_VTABLE: u32 = 0x0310_2000;
const SPELL_SLOT: u32 = 0x00ff_1018;
const EFFECT: u32 = 0x0310_3000;
const LIST: u32 = 0x0310_4000;
const HIT: u32 = 0x0310_5000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The world: the spell's type slot, the effect item's numbers and list, the hit list node and
/// the sound handle.
fn world(e: &mut Engine, list_word: u32) {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(SPELL, 0x1000);
    e.mem.map(SPELL_VTABLE, 0x1000);
    e.mem.map(EFFECT, 0x1000);
    e.mem.map(LIST, 0x1000);
    e.mem.map(HIT, 0x1000);
    e.mem.set_u32(SPELL, SPELL_VTABLE);
    e.mem.set_u32(SPELL_VTABLE + 0x18, SPELL_SLOT);
    e.register_double(SPELL_SLOT, |_, _| ret(6));
    e.register_double(0x0041_a250, nothing);
    e.register_double(0x0040_4390, |_, _| ret(25));
    e.register_double(0x0040_44d0, |_, _| ret((-3i32) as u32));
    // `00409140` is a family member: it runs, answering the item's +0x1c.
    e.mem.set_u32(EFFECT + 0x1c, LIST);
    e.mem.set_u32(LIST, list_word);
    e.mem.set_u32(LIST + 4, 0);
}

#[test]
fn active_effect_constructs() {
    Diff::new(entry!(
        0x0080_3d30,
        active_effect::construct(Ptr<ActiveEffect>, u32, u32, u32) -> Ptr<ActiveEffect>
    ))
    .family(&leaf::LEAVES)
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Word, Input::Flag, Input::Flag])
    .setup(|e, c| {
        world(e, c.word(3));
        let this = BLOCK + c.word(0) * 0x200;
        let effect = if c.word(2) != 0 { EFFECT } else { 0 };
        vec![this, c.word(1), SPELL, effect]
    })
    .run()
    .assert_same();
}

#[test]
fn active_effect_sets_flags() {
    Diff::new(entry!(
        0x0080_3e80,
        active_effect::set_flags(Ptr<ActiveEffect>, u32)
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        world(e, 0);
        let this = BLOCK + c.word(0) * 0x200;
        e.mem.set_u32(this + 0x18, 0x5);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

/// The world of the destructor: a hit list of two nodes (or an empty head) and a valid sound.
fn destruct_world(e: &mut Engine, nodes: bool, sound_valid: bool) {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(HIT, 0x1000);
    e.register_double(0x0046_1310, nothing);
    e.register_double(0x0098_4f60, nothing);
    e.register_double(0x0047_0470, nothing);
    e.register_double(0x0047_02f0, nothing);
    e.register_double(0x00ad_8ce0, move |_, _| ret(u32::from(sound_valid)));
    e.register_double(0x00ad_88f0, nothing);
    e.register_double(0x00ad_8d10, nothing);
    e.register_double(0x0048_3710, nothing);
    e.register_double(0x0040_1030, nothing);
    if nodes {
        let second = HIT + 0x20;
        e.mem.set_u32(HIT, 0x41);
        e.mem.set_u32(HIT + 4, second);
        e.mem.set_u32(second, 0x42);
    }
}

#[test]
fn active_effect_destructs() {
    Diff::new(entry!(
        0x0080_3ed0,
        active_effect::destruct(Ptr<ActiveEffect>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        destruct_world(e, c.word(0) != 0, c.word(1) != 0);
        let this = BLOCK + c.word(2) * 0x200;
        e.mem
            .set_u32(this + 0x40, if c.word(0) != 0 { HIT } else { 0 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn active_effect_deletes() {
    Diff::new(entry!(
        0x0080_3ea0,
        active_effect::delete_effect(Ptr<ActiveEffect>, u32) -> Ptr<ActiveEffect>
    ))
    .family(&leaf::LEAVES)
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        destruct_world(e, c.word(0) != 0, c.word(1) != 0);
        let this = BLOCK + c.word(2) * 0x200;
        e.mem
            .set_u32(this + 0x40, if c.word(0) != 0 { HIT } else { 0 });
        vec![this, c.word(2)]
    })
    .run()
    .assert_same();
}
