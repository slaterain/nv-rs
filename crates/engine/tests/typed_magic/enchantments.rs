//! The enchantment items (`magic::enchantment_item`) against their translations
//! (`enchantmentitem.rs`). The objects are built with the game's layouts: the enchantment (0x44
//! bytes, its effect item list at +0x24 with its first node embedded and further nodes chained),
//! effect items (the setting at +0x14, the raw cost at +0x18) and effect settings (the flags at
//! +0x58). The `TESForm` constructor and destructor, the word getter at +0x34, the biped flag and
//! the effect list's functions run for real; the casts answer from a table the setup fills, and
//! the free, the effect item's destructor and cost, the `MagicItem` destructor and the "can not
//! wear" test are logging stand-ins.

use super::{link, ret};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::enchantment_item::{self as ench, EnchantmentItem};
use engine_typed::{ai, dispatch, draw, forms, magic, scene};

/// The C runtime's `operator delete` (`00401030`), which the scene family's list delete reaches
/// through `typed_call!`; the C runtime's own tests run it, so here it goes by address.
const CRT_DELETE: &[u32] = &[0x0040_1030];

/// `TESForm`'s globals: the live form count and the form-type table's checked flag.
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
/// The doubles 0.0 and 1.0 the effect list's cost rounding reads.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;

/// The callees with stand-ins.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FREE: u32 = 0x0040_1030;
const EFFECT_ITEM_DESTRUCT: u32 = 0x0040_3d50;
const EFFECT_ITEM_GET_COST: u32 = 0x0040_3f80;
const MAGIC_ITEM_DESTRUCT: u32 = 0x0040_a140;
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const BIPED_FLAG: u32 = 0x0047_c850;

/// The RTTI type descriptors the casts name.
const TYPE_TES_OBJECT: u32 = 0x0118_3128;
const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
const TYPE_TES_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
const TYPE_ENCHANTMENT_ITEM: u32 = 0x0118_3594;

/// The effect setting flags the code asks about.
const FLAG_20000: u32 = 0x0002_0000;
const FLAG_400000: u32 = 0x0040_0000;

/// What the forms family's `TESForm` constructor and destructor do in place where their
/// translations call: the base component's constructor, the empty list's constructor and the
/// temporary flag's test. Left out of the translation's calls under the constructors and
/// destructors (on both sides below the function's own level).
const FORMS_IN_PLACE: &[u32] = &[0x0040_2d30, 0x0096_a2d0, 0x0040_77c0];

/// The cases the tests share, as steps of the `Diff` chain.
trait Families {
    /// The families the native code reaches: its own (the effect list's functions included), the
    /// forms family's `TESForm` constructor and destructor, the AI family's word getter, the draw
    /// family's biped flag, and the leaves and the scene family's effect setting getter the effect
    /// list's functions call.
    fn ench(self) -> Diff;
    /// [`Families::ench`] for the constructors and destructors, which reach the `TESForm` ones.
    fn form_life(self) -> Diff;
}

impl Families for Diff {
    fn ench(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&forms::FORMS)
            .family(&ai::AI)
            .family(&draw::DRAW)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .family(&dispatch::DISPATCH)
    }
    fn form_life(self) -> Diff {
        self.ench().ignore_calls(FORMS_IN_PLACE)
    }
}

/// The pages and globals, and the stand-ins: the free, the effect item's destructor (answers its
/// object) and cost (its raw cost at +0x18 in `ST0`), the `MagicItem` destructor and the "can not
/// wear" test (the word at the extra list).
fn world(e: &mut Engine) {
    for page in [
        0x011c_5000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x0101_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(FORM_COUNT, 3);
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    e.register_double(FREE, |_, _| ret(0));
    e.register_double(EFFECT_ITEM_DESTRUCT, |_, a| ret(a[0]));
    e.register_double(EFFECT_ITEM_GET_COST, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0x18)),
        ..Ret::default()
    });
    e.register_double(MAGIC_ITEM_DESTRUCT, |_, _| ret(0));
    e.register_double(EXTRA_GET_CAN_NOT_WEAR, |e, a| ret(e.mem.u32(a[0]) & 1));
}

/// The casts: each `(object, target type)` listed answers its result, every other cast 0.
fn casts(e: &mut Engine, table: &[(u32, u32, u32)]) {
    let table = table.to_vec();
    e.register_double(DYNAMIC_CAST, move |_, a| {
        let answer = table
            .iter()
            .find(|(object, target, _)| *object == a[0] && *target == a[3])
            .map_or(0, |(_, _, answer)| *answer);
        ret(answer)
    });
}

/// An effect setting with `flags` (+0x58).
fn setting(e: &mut Engine, flags: u32) -> u32 {
    let at = e.mem.alloc(0x60);
    e.mem.set_u32(at + 0x58, flags);
    at
}

/// An effect item of a setting with `flags`, its raw cost `cost` (+0x18).
fn effect(e: &mut Engine, flags: u32, cost: f32) -> u32 {
    let at = e.mem.alloc(0x24);
    let setting = setting(e, flags);
    e.mem.set_u32(at + 0x14, setting);
    e.mem.set_f32(at + 0x18, cost);
    at
}

/// The effects of list `kind`: none; one; two, the second with flag 0x20000; one flagged 0x400000
/// (left out of the searches and the cost) and a negative one; a node without an effect, then one.
fn effects(e: &mut Engine, kind: u32) -> Vec<u32> {
    match kind {
        0 => vec![],
        1 => vec![effect(e, 0x10, 2.5)],
        2 => vec![effect(e, 0x20, 1.75), effect(e, FLAG_20000, 0.3)],
        3 => vec![
            effect(e, FLAG_20000 | FLAG_400000, 9.0),
            effect(e, 0x10, -4.25),
        ],
        _ => vec![0, effect(e, FLAG_20000, 1.0 / 3.0)],
    }
}

/// An enchantment: its effect list holding `effects` (the first in the embedded node), the casting
/// type, the overrides and the flags byte set.
fn enchantment(e: &mut Engine, effects: &[u32], data: [u32; 3], flags: u8) -> u32 {
    let this = e.mem.alloc(0x44);
    e.mem.set_u32(this, 0x0101_2ea4);
    e.mem.set_u8(this + 4, 0x13);
    e.mem.set_u32(this + 0xc, 0x0100_0abc);
    e.mem.set_u32(this + 0x18, 0x0101_2e5c);
    e.mem.set_u32(this + 0x24, 0x0101_2e44);
    e.mem.set_u32(this + 0x28, 0);
    e.mem.set_u32(this + 0x2c, 0);
    link(e, this + 0x28, effects, false);
    e.mem.set_u32(this + 0x34, data[0]);
    e.mem.set_u32(this + 0x38, data[1]);
    e.mem.set_u32(this + 0x3c, data[2]);
    e.mem.set_u8(this + 0x40, flags);
    e.mem.set_u8(this + 0x41, 0x5a);
    this
}

/// A fresh object of `size` bytes, filled with `fill`.
fn fresh(e: &mut Engine, size: u32, fill: u32) -> u32 {
    let at = e.mem.alloc(size);
    for offset in (0..size).step_by(4) {
        e.mem.set_u32(at + offset, fill);
    }
    at
}

const FILLS: &[u32] = &[0, 0xcdcd_cdcd];
const DELETE_FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_ffff];
const LISTS: &[u32] = &[0, 1, 2, 3, 4];

#[test]
fn magic_enchantment_new() {
    Diff::new(entry!(
        0x0040_9080,
        ench::new(Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem>
    ))
    .form_life()
    .inputs(&[Input::Of(FILLS)])
    .setup(|e, c| {
        world(e);
        vec![fresh(e, 0x44, c.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_magic_item_form_new() {
    Diff::new(entry!(
        0x0040_9190,
        ench::magic_item_form_new(Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem>
    ))
    .form_life()
    .inputs(&[Input::Of(FILLS)])
    .setup(|e, c| {
        world(e);
        vec![fresh(e, 0x44, c.word(0))]
    })
    .run()
    .assert_same();
}

/// An enchantment to destroy: effects of list `kind`, temporary or not (flag 0x4000 at +8).
fn dying(e: &mut Engine, kind: u32, temporary: u32) -> u32 {
    world(e);
    let effects = effects(e, kind);
    let this = enchantment(e, &effects, [2, 7, 9], 1);
    e.mem.set_u32(this + 8, temporary);
    this
}

#[test]
fn magic_enchantment_destroy() {
    Diff::new(entry!(0x0040_92a0, ench::destroy(Ptr<EnchantmentItem>)))
        .form_life()
        .inputs(&[Input::Of(LISTS), Input::Of(&[0, 0x4000])])
        .setup(|e, c| vec![dying(e, c.word(0), c.word(1))])
        .goes_by_address(CRT_DELETE)
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_deleting_destructor() {
    Diff::new(entry!(
        0x0040_9160,
        ench::deleting_destructor(Ptr<EnchantmentItem>, u32) -> Ptr<EnchantmentItem>
    ))
    .form_life()
    .inputs(&[Input::Of(DELETE_FLAGS), Input::Of(&[0, 2])])
    .setup(|e, c| vec![dying(e, c.word(1), 0), c.word(0)])
    .goes_by_address(CRT_DELETE)
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_magic_item_form_destroy() {
    Diff::new(entry!(
        0x0040_9210,
        ench::magic_item_form_destroy(Ptr<EnchantmentItem>)
    ))
    .form_life()
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 0x4000])])
    .setup(|e, c| vec![dying(e, c.word(0), c.word(1))])
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_magic_item_form_deleting_destructor() {
    Diff::new(entry!(
        0x0040_9270,
        ench::magic_item_form_deleting_destructor(
            Ptr<EnchantmentItem>,
            u32,
        ) -> Ptr<EnchantmentItem>
    ))
    .form_life()
    .inputs(&[Input::Of(DELETE_FLAGS)])
    .setup(|e, c| vec![dying(e, 1, 0), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_remove_effects() {
    Diff::new(entry!(
        0x0040_9340,
        ench::remove_effects(Ptr<EnchantmentItem>)
    ))
    .ench()
    .inputs(&[Input::Of(LISTS)])
    .setup(|e, c| vec![dying(e, c.word(0), 0)])
    .goes_by_address(CRT_DELETE)
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_init_data() {
    Diff::new(entry!(0x0040_9310, ench::init_data(Ptr<EnchantmentItem>)))
        .ench()
        .inputs(&[Input::Of(FILLS)])
        .setup(|e, c| {
            world(e);
            vec![fresh(e, 0x44, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_chunk_tag_and_name() {
    Diff::new(entry!(0x0040_9130, ench::chunk_tag(u32) -> u32))
        .ench()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9140, ench::plus_1c(u32) -> u32))
        .ench()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_set_cost_override() {
    Diff::new(entry!(
        0x0040_9480,
        ench::set_cost_override(Ptr<EnchantmentItem>, u32)
    ))
    .ench()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let this = enchantment(e, &[], [2, 7, 9], 3);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_enchantment_set_flag_1_unless() {
    // The flags byte before; the argument's low byte zero or not, with bits above it.
    Diff::new(entry!(0x0040_9100, ench::set_flag_1_unless(u32, u8)))
        .ench()
        .inputs(&[
            Input::Of(&[0, 1, 0xfe, 0xff]),
            Input::Of(&[0, 1, 0x100, 0xff, 0x8000_0001]),
        ])
        .setup(|e, c| {
            world(e);
            let this = enchantment(e, &[], [2, 7, 9], c.word(0) as u8);
            vec![this + 0x18, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_book_flag_1() {
    Diff::new(entry!(0x0040_9700, ench::book_flag_1(u32) -> bool))
        .ench()
        .inputs(&[Input::Of(&[0, 1, 0xfe, 0xff, 0x80])])
        .setup(|e, c| {
            let book = fresh(e, 0xc4, 0xffff_ffff);
            e.mem.set_u8(book + 0xc0, c.word(0) as u8);
            vec![book]
        })
        .run()
        .assert_same();
}

/// The other enchantment of the comparison and the copy: `which` 0 is a `MagicItem` that is no
/// enchantment; 1 is the same as this; 2 to 5 differ in the charge override, the cost override,
/// the casting type and the flags byte; 6 differs only in the bytes after the flags byte.
fn other(e: &mut Engine, this: u32, which: u32) -> u32 {
    let mut data = [2, 7, 9];
    let mut flags = 3u8;
    match which {
        2 => data[1] = 8,
        3 => data[2] = 0xffff_fff7,
        4 => data[0] = 3,
        5 => flags = 0x83,
        _ => {}
    }
    let other = enchantment(e, &[], data, flags);
    if which == 6 {
        e.mem.set_u8(other + 0x41, 0x11);
    }
    let mut table = vec![];
    if which != 0 {
        table.push((other + 0x18, TYPE_ENCHANTMENT_ITEM, other));
    }
    table.push((this + 0x18, TYPE_ENCHANTMENT_ITEM, this));
    casts(e, &table);
    other + 0x18
}

#[test]
fn magic_enchantment_differs() {
    Diff::new(entry!(0x0040_9360, ench::differs(u32, u32) -> bool))
        .ench()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            world(e);
            let this = enchantment(e, &[], [2, 7, 9], 3);
            let other = other(e, this, c.word(0));
            vec![this + 0x18, other]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_copy_from() {
    Diff::new(entry!(0x0040_9400, ench::copy_from(u32, u32)))
        .ench()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            world(e);
            let this = enchantment(e, &[], [0, 0x55, 0x66], 0x40);
            let other = other(e, this, c.word(0));
            vec![this + 0x18, other]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_enchantment_cost() {
    // The flags byte (flag 1 or not); a cost override that is negative, too big for a float's
    // mantissa, the lowest; the effect lists; the unread argument.
    Diff::new(entry!(0x0040_94a0, ench::cost(u32, u32) -> f64))
        .ench()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 0xff]),
            Input::Of(&[0, 5, 0xfeff_ffff, 0x8000_0000, 0x7fff_ffff]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x1234]),
        ])
        .setup(|e, c| {
            world(e);
            let effects = effects(e, c.word(2));
            let this = enchantment(e, &effects, [2, 7, c.word(1)], c.word(0) as u8);
            vec![this + 0x24, c.word(3)]
        })
        .run()
        .assert_same();
}

/// The form types the suitability tells apart: each case of its switch, the types around them.
const SUIT_TYPES: &[u32] = &[
    0x18, 0x19, 0x1a, 0x28, 0x29, 0x2a, 0x2b, 0x51, 0x17, 0x1b, 0x2c, 0x50, 0x52,
];

/// The suitability's world: an enchantment with the casting type and effect list of the case, and
/// a form of the case's type whose casts to `TESObject` and to the biped model form or weapon
/// answer as the case says, its book flags byte set.
fn suits_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let effects = effects(e, c.word(2));
    let this = enchantment(e, &effects, [c.word(1), 7, 9], 0);
    let form = fresh(e, 0x100, 0);
    e.mem.set_u8(form + 4, c.word(0) as u8);
    e.mem.set_u8(form + 0xc0, c.word(5) as u8);
    let object = form + 0x30;
    e.mem.set_u8(object + 4, c.word(0) as u8);
    e.mem.set_u8(object + 0xc0, c.word(5) as u8);
    let mut table = vec![];
    if c.word(3) != 0 {
        table.push((form, TYPE_TES_OBJECT, object));
    }
    if c.word(4) != 0 {
        table.push((form, TYPE_TES_BIPED_MODEL_FORM, form + 0x60));
        table.push((object, TYPE_TES_OBJECT_WEAP, object + 0x10));
    }
    casts(e, &table);
    vec![this, form]
}

const SUIT_INPUTS: &[Input] = &[
    Input::Of(SUIT_TYPES),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(LISTS),
    Input::Flag,
    Input::Flag,
    Input::Of(&[0, 1, 0xfe]),
];

#[test]
fn magic_enchantment_suits_form() {
    Diff::new(entry!(
        0x0040_94f0,
        ench::suits_form(Ptr<EnchantmentItem>, u32) -> bool
    ))
    .ench()
    .inputs(SUIT_INPUTS)
    .max_cases(1024)
    .setup(suits_setup)
    .run()
    .assert_same();
}

/// The biped model form's flag set: the draw family's body always answers false, so a stand-in at
/// its address answers true here (the call goes by address; the other tests run its direct branch).
#[test]
fn magic_enchantment_suits_form_biped_flag() {
    Diff::new(entry!(
        0x0040_94f0,
        ench::suits_form(Ptr<EnchantmentItem>, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .family(&ai::AI)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .goes_by_address(&[BIPED_FLAG])
    .inputs(&[
        Input::Of(&[0x1a]),
        Input::Of(&[0, 3]),
        Input::Of(LISTS),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0]),
    ])
    .setup(|e, c| {
        let words = suits_setup(e, c);
        e.register_double(BIPED_FLAG, |_, _| ret(1));
        words
    })
    .run()
    .assert_same();
}

/// The effect settings' flags the validity tells apart: none needed, each needed one, each
/// excluded one, the body flag, and the weapons' flag.
const EFFECT_FLAGS: &[u32] = &[
    0,
    0x10,
    0x10 | 0x0004_0000,
    0x10 | 0x80,
    0x10 | 0x100,
    0x10 | FLAG_20000,
    0x20,
    0x30 | FLAG_20000,
];

/// The validity's world: a form of the case's type (or none), its casts to the enchantable form and
/// the biped model form answering as the case says, an extra list that can be worn or not (or
/// none), and an effect setting of the case's flags (or none).
fn valid_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let form = fresh(e, 0x40, 0);
    e.mem.set_u8(form + 4, c.word(3) as u8);
    let mut table = vec![];
    if c.word(4) != 0 {
        table.push((form, TYPE_TES_ENCHANTABLE_FORM, form + 0x20));
    }
    if c.word(5) != 0 {
        table.push((form, TYPE_TES_BIPED_MODEL_FORM, form + 0x30));
    }
    casts(e, &table);
    let extra = match c.word(1) {
        0 => 0,
        wear => {
            let extra = e.mem.alloc(8);
            e.mem.set_u32(extra, wear - 1);
            extra
        }
    };
    let effect = match c.word(2) {
        0 => 0,
        k => setting(e, EFFECT_FLAGS[k as usize - 1]),
    };
    vec![if c.word(0) != 0 { form } else { 0 }, extra, effect]
}

const VALID_TYPES: &[u32] = &[0x2b, 0x18, 0x19, 0x1a, 0x28, 0x29, 0x2a, 0x17, 0x30];

#[test]
fn magic_enchantment_is_valid_effect() {
    Diff::new(entry!(
        0x0040_9720,
        ench::is_valid_effect_for_enchantment(u32, u32, u32) -> bool
    ))
    .ench()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(VALID_TYPES),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .setup(valid_setup)
    .run()
    .assert_same();
}

/// The biped model form's flag set (a stand-in, as for the suitability).
#[test]
fn magic_enchantment_is_valid_effect_biped_flag() {
    Diff::new(entry!(
        0x0040_9720,
        ench::is_valid_effect_for_enchantment(u32, u32, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .goes_by_address(&[BIPED_FLAG])
    .inputs(&[
        Input::Of(&[1]),
        Input::Of(&[0, 1]),
        Input::Of(&[2, 6, 8]),
        Input::Of(&[0x18, 0x1a]),
        Input::Of(&[1]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let words = valid_setup(e, c);
        e.register_double(BIPED_FLAG, |_, _| ret(1));
        words
    })
    .run()
    .assert_same();
}
