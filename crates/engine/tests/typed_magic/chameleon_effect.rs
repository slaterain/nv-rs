//! The chameleon effects (`magic::chameleon_effect`) against their translations.
//!
//! What stands in: the actor's vtable slots, its value object, the float helpers and the two
//! settings, the base-class methods and the effect's own vtable slot. The copy and the create
//! reach the unit's constructor, so their tests name the magic family and it runs natively.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, chameleon_effect as effect};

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

/// An object whose vtable slots answer the given words; each slot's double sits at the slot's
/// own address.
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

/// An effect object of 0x100 bytes with the value index 0x2a and vtable slot 0x44.
fn make_effect(e: &mut Engine) -> u32 {
    let this = object(e, &[(0x44, 0)]);
    e.mem.set_u32(this + 0x48, 0x2a);
    this
}

/// The actor's world: its value object answering `value`, the alpha slots, the float helpers,
/// the settings, the base-class methods and the target getters.
fn rig(e: &mut Engine, value: f64, test: u32) -> u32 {
    e.map(0x0101_2000, 0x8000);
    e.set_global(0x0101_7a40, 100.0f64);
    e.set_global(0x0101_2060, 0.0f64);
    let actor = object(e, &[(0x41c, 0), (0x384, 0)]);
    let values = object(e, &[]);
    let values_vtable = e.mem.u32(values);
    e.mem.set_u32(actor + 0xa4, values_vtable);
    e.mem.set_u32(values_vtable + 0xc, values_vtable + 0xc);
    e.register_double(values_vtable + 0xc, move |_, _| st0(value));
    e.register(0x0040_4010, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        st0(f64::from(if x < y { y } else { x }))
    });
    e.register(0x0040_ebd0, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        st0(f64::from(if x > y { y } else { x }))
    });
    e.register(0x0040_df50, |_, _| st0(0.25));
    e.register(0x0040_df70, |_, _| st0(0.75));
    e.register(0x004b_3ab0, |_, a| {
        let p: Vec<f64> = a.iter().map(|w| f64::from(f32::from_bits(*w))).collect();
        st0((p[4] - p[2]) / (p[3] - p[2]) * (p[1] - p[0]) + p[0])
    });
    for addr in [
        0x0082_c000,
        0x0082_c810,
        0x0082_cd10,
        0x0045_34f0,
        0x008c_4640,
    ] {
        e.register(addr, ok);
    }
    e.register_double(0x005b_9b00, move |_, _| ret(test));
    e.register(0x0059_bb30, |_, _| ret(0x7000));
    e.register_double(0x0082_2b40, move |_, _| ret(actor));
    actor
}

#[test]
fn constructor_sets_the_vtable() {
    Diff::new(entry!(
        0x0080_acf0,
        effect::fn_0080acf0(Ptr, u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.register(0x0082_ba60, ok);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_builds_a_chameleon_effect() {
    Diff::new(entry!(0x0080_ad20, effect::chameleon_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            rig(e, 50.0, 1);
            let this = make_effect(e);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            e.register(0x0082_ba60, ok);
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_fades_by_the_clamped_value() {
    Diff::new(entry!(0x0080_add0, effect::chameleon_effect_start(Ptr)))
        .inputs(&[Input::F64, Input::Flag])
        .max_cases(64)
        .float_sweep(16)
        .setup(|e, case| {
            rig(e, case.f64(0), case.word(1));
            vec![make_effect(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_restores_the_alpha() {
    Diff::new(entry!(0x0080_aef0, effect::chameleon_effect_finish(Ptr)))
        .inputs(&[Input::F64, Input::Flag])
        .max_cases(64)
        .float_sweep(16)
        .setup(|e, case| {
            rig(e, case.f64(0), case.word(1));
            vec![make_effect(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0080b040_allocates_and_constructs() {
    Diff::new(entry!(
        0x0080_b040,
        effect::fn_0080b040(u32, u32, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        e.register(0x0082_ba60, ok);
        let made = case.word(3) != 0;
        let block = e.mem.alloc(0x4c);
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_fades_the_actor() {
    Diff::new(entry!(
        0x0080_b0c0,
        effect::chameleon_effect_finish_init_load_game(Ptr, u32)
    ))
    .inputs(&[Input::F64, Input::Flag])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let actor = rig(e, case.f64(0), case.word(1));
        vec![make_effect(e), actor]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_clears_the_alpha() {
    Diff::new(entry!(
        0x0080_b1b0,
        effect::chameleon_effect_revert(Ptr, u32)
    ))
    .inputs(&[Input::F64, Input::Flag])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let actor = rig(e, case.f64(0), case.word(1));
        vec![make_effect(e), actor]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_load_game_fades_only_an_active_effect() {
    Diff::new(entry!(
        0x0080_b200,
        effect::chameleon_effect_finish_load_game(Ptr, u32)
    ))
    .inputs(&[Input::F64, Input::Flag, Input::Flag])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let actor = rig(e, case.f64(0), case.word(1));
        e.register(0x0080_67b0, ok);
        let this = make_effect(e);
        e.mem.set_u8(this + 0x10, case.word(2) as u8);
        let holder = object(e, &[(0xc, actor)]);
        vec![this, holder]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_ov2_clears_the_alpha() {
    Diff::new(entry!(
        0x0080_b310,
        effect::chameleon_effect_revert_ov2(Ptr, u32)
    ))
    .inputs(&[Input::F64, Input::Flag])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, case| {
        let actor = rig(e, case.f64(0), case.word(1));
        let holder = object(e, &[(0xc, actor)]);
        vec![make_effect(e), holder]
    })
    .run()
    .assert_same();
}
