//! `SpellItem`'s three slots of its `MagicItem` and `EffectItemList` parts
//! (`magic::enchantment_item`): the flag tests and the level, against their translations.

use super::{ret, st0};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, enchantment_item as item};

/// The slot 8 stand-in of the part's vtable.
const COST_FN: u32 = 0x00ff_e008;

/// A `SpellItem` of 0x6b bytes and the address of its part at `part`, whose vtable's slot 8 answers
/// `cost`. `0040e210` answers `answer`, the two level callees words of their own.
fn spell(e: &mut Engine, part: u32, answer: u32, cost: f64) -> u32 {
    let at = e.mem.alloc(0x60);
    for i in 0..0x60 {
        e.mem.set_u8(at + i, 0x6b);
    }
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 8, COST_FN);
    e.mem.set_u32(at + part, vt);
    e.register_double(0x0040_e210, move |_, _| ret(answer));
    e.register_double(COST_FN, move |_, _| st0(cost));
    e.register(0x0063_9b40, |_, a| ret(a[0] ^ 0x6b6b_0001));
    e.register(0x0064_91d0, |_, a| ret(a[0] ^ 0x6b6b_0002));
    at + part
}

/// `0040e210`'s answers: true in `AL` with high bits, false with high bits, plain true.
const ANSWERS: &[u32] = &[0x6b6b_6b01, 0x6b6b_6b00, 1];

#[test]
fn magic_spell_level() {
    // Flag 1 set or clear; the slot's float an ordinary one, one that rounds, a NaN.
    Diff::new(entry!(0x0040_e600, item::spell_level(u32) -> u32))
        .family(&magic::MAGIC)
        .max_cases(3 * 3)
        .inputs(&[Input::Of(ANSWERS), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let cost = [2.5, 0.1, f64::NAN][c.word(1) as usize];
            vec![spell(e, 0x24, c.word(0), cost)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_spell_flag_20() {
    Diff::new(entry!(0x0040_e650, item::spell_flag_20(u32) -> bool))
        .spell_flag()
        .run()
        .assert_same();
}

#[test]
fn magic_spell_flag_40() {
    Diff::new(entry!(0x0040_e670, item::spell_flag_40(u32) -> u32))
        .spell_flag()
        .run()
        .assert_same();
}

/// The flag slots' shape.
trait SpellFlag {
    fn spell_flag(self) -> Diff;
}

impl SpellFlag for Diff {
    /// The flag slots' cases: each answer of `0040e210`.
    fn spell_flag(self) -> Diff {
        self.family(&magic::MAGIC)
            .inputs(&[Input::Of(ANSWERS)])
            .setup(|e, c| vec![spell(e, 0x18, c.word(0), 1.0)])
    }
}
