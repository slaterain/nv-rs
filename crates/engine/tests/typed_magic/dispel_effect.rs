//! The dispel effects (`magic::dispel_effect`) against their translations.
//!
//! What stands in: the allocator, the constructor, the target's effect list, the spell and
//! caster accessors, the magnitude and the magnitude setting. The start reaches the leaf
//! family, so its test names the leaves; its `Dispel` and caster-actor calls go by address
//! here (their direct branches run in the active effect and magic caster tests).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, dispel_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_d950, effect::dispel_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x48);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0080_d900, |_, a| ret(a[0]));
            vec![this]
        })
        .run()
        .assert_same();
}

/// An effect whose spell (+8) has type `kind` (slot +0x18) and a list at +0xc whose slot 8
/// costs `cost`.
fn spell_effect(e: &mut Engine, kind: u32, cost: f64) -> u32 {
    let spell = object(e, &[(0x18, kind)]);
    // The start reads the list field's word (+0xc) as the vtable of the slot it calls.
    let list = object(e, &[]);
    e.mem.set_u32(list + 8, list + 8);
    e.register_double(list + 8, move |_, _| Ret {
        st0: cost,
        ..Ret::default()
    });
    e.mem.set_u32(spell + 0xc, list);
    let effect = e.mem.alloc(0x48);
    e.mem.set_u32(effect + 8, spell);
    effect
}

#[test]
fn start_dispels_the_cheaper_effects_of_type_0() {
    Diff::new(entry!(0x0080_da00, effect::dispel_effect_start(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0080_4210, 0x0081_5410])
        .inputs(&[Input::Flag, Input::Flag, Input::F64, Input::F64])
        .max_cases(64)
        .setup(|e, case| {
            let item_is_null = case.word(0) != 0;
            let has_caster = case.word(1) != 0;
            let magnitude = case.f64(2);
            let cost = case.f64(3);
            let this = e.mem.alloc(0x48);
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, item);
            e.mem
                .set_u32(item + 0xc, if item_is_null { 0 } else { 0x99 });
            e.mem
                .set_u32(this + 0x28, if has_caster { 0x7100 } else { 0 });
            let cheap = spell_effect(e, 0, cost);
            let dear = spell_effect(e, 0, cost + 1.0);
            let other_kind = spell_effect(e, 1, 1.0);
            let unordered = spell_effect(e, 0, f64::NAN);
            // A list of the four, this effect and a null item, then the empty node.
            let mut next = 0;
            for item in [cheap, this, dear, 0, other_kind, unordered].iter().rev() {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, *item);
                e.mem.set_u32(node + 4, next);
                next = node;
            }
            let target = object(e, &[(8, next)]);
            e.register_double(0x0059_bb30, move |_, _| ret(target));
            e.register_double(0x0081_5410, |_, _| ret(0x5100));
            e.register_double(0x0049_5460, move |_, _| Ret {
                st0: magnitude,
                ..Ret::default()
            });
            let value = e.mem.alloc(4);
            e.mem.set_f32(value, 2.0);
            e.register_double(0x0040_3e20, move |_, _| ret(value));
            e.register(0x0080_4210, ok);
            vec![this]
        })
        .run()
        .assert_same();
}
