//! The magic functions translated in engine-fallout-unplaced-a (`run_00402b10`, `run_004056d0`,
//! `run_00406cc0`, `run_00407600`, `run_00407820`) against their translations: the scalar deleting
//! destructor before `AlchemyItem`'s, the effect list's record save, the actor value flag test, and
//! `EffectSetting`'s `Copy` with the field accessors it calls.
//!
//! What stands in: `__RTDynamicCast` (the cast answers the source plus 0x100 or null),
//! `TESForm::CopyAllComponents`, `operator delete`, the record writer's `AddChunk` (other families',
//! going by address to the stand-ins), the getters and setters no family holds, the data handler's
//! `GetNextID` and the form's vtable slot +0x128. Objects are filled with 0x6b6b6b6b.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, alchemy_item, effect_item_list, effect_setting};
use engine_typed::{game_update, multibound, pathing, scene};

const FILL: u32 = 0x6b6b_6b6b;
const VTABLE: u32 = 0x0710_0000;
const SLOTS: u32 = 0x0720_0000;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ACTOR_VALUE_INFOS: u32 = 0x011d_61c8;

fn object(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    for k in 0..size / 4 {
        e.mem.set_u32(at + 4 * k, FILL);
    }
    e.mem.set_u32(at, VTABLE);
    at
}

fn vtable(e: &mut Engine) {
    e.map(VTABLE, 0x1000);
    for k in 0..0x80u32 {
        e.mem.set_u32(VTABLE + 4 * k, SLOTS + 4 * k);
        e.register_double(SLOTS + 4 * k, move |_, _| ret(4 * k + 1));
    }
}

fn stand_ins(e: &mut Engine, addresses: &[u32]) {
    for &at in addresses {
        e.register_double(at, move |_, a| ret(at ^ a.first().copied().unwrap_or(0)));
    }
}

#[test]
fn magic_scalar_delete() {
    Diff::new(entry!(0x0040_2b10, alchemy_item::scalar_delete(Ptr, u32) -> Ptr))
        .family(&magic::MAGIC)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff])])
        .setup(|e, c| {
            stand_ins(e, &[0x0040_2d50, 0x0040_1030]);
            vec![object(e, 0x20), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_save_items() {
    // The list: null, one empty node, items with an empty node between, three items.
    Diff::new(entry!(0x0040_56d0, effect_item_list::save_items(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .family(&scene::SCENE)
        .goes_by_address(&[0x0048_5910])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            stand_ins(e, &[0x0048_5910, 0x0040_40b0]);
            if c.word(0) == 0 {
                return vec![0];
            }
            let items: &[bool] = match c.word(0) {
                1 => &[false],
                2 => &[true, false, true],
                _ => &[true, true, true],
            };
            // A cursor is 4 before its node; the node is (item, next).
            let cursors: Vec<u32> = items.iter().map(|_| object(e, 0x10)).collect();
            for (k, (&cursor, &has)) in cursors.iter().zip(items).enumerate() {
                let item = if has {
                    let item = object(e, 0x24);
                    let setting = object(e, 0x20);
                    e.mem.set_u32(setting + 0xc, 0x0100_0000 + k as u32);
                    e.mem.set_u32(item + 0x14, setting);
                    item
                } else {
                    0
                };
                e.mem.set_u32(cursor + 4, item);
                let next = cursors.get(k + 1).map_or(0, |n| n + 4);
                e.mem.set_u32(cursor + 8, next);
            }
            vec![cursors[0]]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_value_has_flag() {
    Diff::new(entry!(0x0040_6d70, effect_item_list::value_has_flag(i32, u32) -> bool))
        .family(&magic::MAGIC)
        .inputs(&[
            Input::Of(&[0, 5, 0x4c]),
            Input::Of(&[0, 1, 0x8000_0000, 0x0000_0400, 0xffff_ffff]),
        ])
        .setup(|e, c| {
            e.map(ACTOR_VALUE_INFOS & !0xfff, 0x2000);
            for k in 0..0x4d {
                let info = object(e, 0x48);
                e.mem.set_u32(info + 0x44, 0x8000_0400 ^ k);
                e.mem.set_u32(ACTOR_VALUE_INFOS + 4 * k, info);
            }
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_field_accessors() {
    Diff::new(entry!(
        0x0040_77e0,
        effect_setting::counter_effects_of(Ptr<_>) -> Ptr
    ))
    .field_getter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_7820,
        effect_setting::effect_shader(Ptr<_>) -> u32
    ))
    .field_getter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_7840,
        effect_setting::enchant_effect(Ptr<_>) -> u32
    ))
    .field_getter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_7860,
        effect_setting::set_float_90(Ptr<_>, f32)
    ))
    .float_setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_7880,
        effect_setting::set_float_94(Ptr<_>, f32)
    ))
    .float_setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_78a0,
        effect_setting::set_word_98(Ptr<_>, u32)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Word])
    .setup(|e, c| vec![object(e, 0xb0), c.word(0)])
    .run()
    .assert_same();
}

/// The getters and setters `Copy` calls by address, and the counter effect list's clear and add.
const COPY_CALLEES: &[u32] = &[
    0x0062_86d0,
    0x005a_8060,
    0x004e_e4b0,
    0x0058_6150,
    0x0081_0570,
    0x008d_8500,
    0x0040_7800,
    0x009e_3360,
    0x005f_5f80,
    0x004f_d380,
    0x0057_bd60,
    0x0044_2a80,
    0x004f_ebd0,
    0x004f_b070,
    0x008a_c890,
    0x004f_d3c0,
    0x004f_b090,
    0x0085_7230,
    0x008c_e390,
    0x008c_c6d0,
    0x0081_0fd0,
    0x0048_51b0,
    0x0046_9800,
    0x0047_0470,
    0x005a_e3d0,
];
/// The float getters, each answering a different value in `ST0`.
const FLOAT_GETTERS: [u32; 3] = [0x0063_9b20, 0x0064_4930, 0x009b_0bd0];

#[test]
fn magic_copy_from() {
    // Cast or not; temporary (flag 0x4000) or not; the id 0 or not; the float getters' answers
    // (asymmetric, past a float's range, NaN).
    Diff::new(entry!(0x0040_7600, effect_setting::copy_from(Ptr<_>, Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family(&pathing::PATHING)
        .family(&game_update::GAME_UPDATE)
        .goes_by_address(&[0x00ec_43fb, 0x0048_51b0, 0x0047_0470])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x4000, !0x4000]),
            Input::Of(&[0, 0x0001_2345]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            vtable(e);
            stand_ins(e, COPY_CALLEES);
            let floats: [f64; 3] = match c.word(3) {
                0 => [1.25, -3.5e-3, 7.0e10],
                1 => [1.0e40, -1.0e-45, f64::NAN],
                _ => [f64::from_bits(0x7ff0_0000_0000_0001), -0.0, 0.1],
            };
            for (k, &getter) in FLOAT_GETTERS.iter().enumerate() {
                let value = floats[k];
                e.register_double(getter, move |_, _| Ret {
                    st0: value,
                    ..Ret::default()
                });
            }
            let cast = c.word(0) != 0;
            e.register_double(0x00ec_43fb, move |_, a| {
                ret(if cast { a[0] + 0x100 } else { 0 })
            });
            e.map(DATA_HANDLER & !0xfff, 0x1000);
            e.mem.set_u32(DATA_HANDLER, 0x0090_0000);
            let this = object(e, 0xb0);
            e.mem.set_u32(this + 8, c.word(1));
            e.mem.set_u32(this + 0xc, c.word(2));
            let source = object(e, 0x200);
            e.mem.set_u32(source + 0x100 + 0x90, 0xc2f6_e979);
            // The cast source's counter effects: one item, then the end.
            e.mem
                .set_u32(source + 0x100 + 0xa0, 0x0001_0000 + c.word(3));
            e.mem.set_u32(source + 0x100 + 0xa4, 0);
            vec![this, source]
        })
        .run()
        .assert_same();
}

trait FieldGetter {
    fn field_getter(self) -> Diff;
}

impl FieldGetter for Diff {
    fn field_getter(self) -> Diff {
        self.family(&magic::MAGIC)
            .inputs(&[Input::Of(&[0x1234_5678, 0])])
            .setup(|e, c| {
                let this = object(e, 0xb0);
                e.mem.set_u32(this + 0x78, c.word(0));
                e.mem.set_u32(this + 0x7c, !c.word(0));
                vec![this]
            })
    }
}

trait FloatSetter {
    fn float_setter(self) -> Diff;
}

impl FloatSetter for Diff {
    fn float_setter(self) -> Diff {
        self.family(&magic::MAGIC)
            .inputs(&[Input::F32])
            .setup(|e, c| vec![object(e, 0xb0), c.f32(0).to_bits()])
    }
}
