//! The absorb effect (`magic::absorb_effect`) against its translation.
//!
//! What stands in: the effect's pointer members and base-class methods, the bolt's node
//! members and setters, the spine lookups, the settings and the per-frame helpers. The magic
//! family's own functions run natively in the typed run, and the leaf family's getters too
//! where a test names them; a test of a function with no `typed_call!` names no family, so it
//! can double everything it calls.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, absorb_effect as effect};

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

/// An object whose vtable maps the given slots (byte offset, target).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let o = e.mem.alloc(0x200);
    let vt = e.mem.alloc(0x600);
    e.mem.set_u32(o, vt);
    for (slot, target) in slots {
        e.mem.set_u32(vt + slot, *target);
    }
    o
}

/// Pointer members as plain words: construct and destruct do nothing, assign writes.
fn pointers(e: &mut Engine) {
    e.register(0x0063_3c90, ok);
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0045_cec0, ok);
}

/// The effect's double 0.0 and the settings pages, with the two setting readers.
fn globals(e: &mut Engine) {
    e.map(0x0101_2000, 0x1000);
    e.map(0x011d_1000, 0x1000);
    e.map(0x011d_b000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.register(0x0040_3e20, |_, a| ret(a[0]));
    e.register(0x0043_d4d0, |_, a| ret(a[0]));
}

/// An effect of 0x200 bytes with the item at +0xC, the magnitude at +0x20, a caster word at
/// +0x28 and vtable slots 0x44, 0x60 and 0x64.
fn effect(e: &mut Engine, magnitude: f32) -> u32 {
    let this = object(
        e,
        &[
            (0x2c, 0x0900_002c),
            (0x44, 0x0900_0044),
            (0x60, 0x0900_0060),
            (0x64, 0x0900_0064),
        ],
    );
    e.register(0x0900_002c, |_, _| ret(0));
    e.mem.set_u32(this + 0xc, 0x1234);
    e.mem.set_f32(this + 0x20, magnitude);
    e.mem.set_u32(this + 0x28, 0);
    e.register(0x0900_0044, ok);
    e.register(0x0900_0060, |_, _| ret(9));
    e.register(0x0900_0064, ok);
    this
}

/// The detrimental test: the setting of the item, and its flag 2.
fn detrimental(e: &mut Engine, yes: bool) {
    e.register(0x0082_5c00, |_, a| ret(a[0] + 1));
    if yes {
        e.register(0x0040_3e60, |_, a| ret(u32::from(a[1] == 2)));
    } else {
        e.register(0x0040_3e60, |_, _| ret(0));
    }
}

/// The destructor's doubles: the pointer members, the bolt's stop, the node's owner, the base
/// destructor and the delete.
fn destructor_doubles(e: &mut Engine) {
    pointers(e);
    e.register(0x00bc_1470, ok);
    e.register(0x0096_11e0, |_, _| ret(0));
    e.register(0x0080_d930, ok);
    e.register(0x0040_1030, ok);
}

#[test]
fn value_modifier_effect_get_save_size_forwards_this_and_the_actor() {
    Diff::new(entry!(
        0x0080_2d90,
        effect::value_modifier_effect_get_save_size(Ptr, Ptr)
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let actor = e.mem.alloc(0x10);
        e.register(0x0080_4f80, |_, _| ret(0xdead_beef));
        vec![this, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn value_modifier_effect_save_game_forwards_this_and_the_argument() {
    Diff::new(entry!(
        0x0080_2db0,
        effect::value_modifier_effect_save_game(Ptr, Ptr)
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let argument = e.mem.alloc(0x10);
        e.register(0x0080_50d0, ok);
        vec![this, argument]
    })
    .run()
    .assert_same();
}

#[test]
fn value_modifier_effect_load_game_forwards_this_and_the_argument() {
    Diff::new(entry!(
        0x0080_2dd0,
        effect::value_modifier_effect_load_game(Ptr, Ptr)
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let argument = e.mem.alloc(0x10);
        e.register(0x0080_5330, ok);
        vec![this, argument]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_sets_the_vtable_and_four_null_pointers() {
    Diff::new(entry!(
        0x0080_2cb0,
        effect::fn_00802cb0(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(64)
    .setup(|e, case| {
        pointers(e);
        e.register(0x0082_ba60, ok);
        let this = e.mem.alloc(0x5c);
        e.mem.set_u32(this + 0x58, 7);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_with_flag_one() {
    Diff::new(entry!(
        0x0080_2df0,
        effect::absorb_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        destructor_doubles(e);
        let this = e.mem.alloc(0x5c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_stops_the_bolt_and_gives_the_node_back() {
    Diff::new(entry!(0x0080_2e20, effect::absorb_effect_destructor(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            destructor_doubles(e);
            let owner = object(e, &[(0xe8, 0x0900_00e8)]);
            e.register(0x0900_00e8, ok);
            e.register_double(0x0096_11e0, move |_, _| ret(owner));
            let this = e.mem.alloc(0x5c);
            e.mem.set_u32(this + 0x4c, 0x4c4c);
            e.mem.set_u32(this + 0x58, 0x5858);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_builds_a_new_effect_from_three_words() {
    Diff::new(entry!(0x0080_2f40, effect::absorb_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .setup(|e, _| {
            pointers(e);
            e.register(0x0082_ba60, ok);
            let block = e.mem.alloc(0x5c);
            e.register_double(0x0040_1000, move |_, _| ret(block));
            let this = effect(e, 1.0);
            e.mem.set_u32(this + 0x28, 0x28);
            e.mem.set_u32(this + 8, 8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn create_allocates_and_constructs() {
    Diff::new(entry!(
        0x0080_2ff0,
        effect::fn_00802ff0(u32, u32, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(64)
    .setup(|e, case| {
        pointers(e);
        e.register(0x0082_ba60, ok);
        let block = e.mem.alloc(0x5c);
        e.register_double(0x0040_1000, move |_, _| ret(block));
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `Start3D` leaving early: a real node, flags found, no target.
fn quiet_start3d(e: &mut Engine) {
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x00a5_ecb0, |_, a| ret(a[0]));
    e.register(0x0044_8a80, |_, _| ret(0x77));
    e.register(0x00a5_bdd0, |_, _| ret(0x55));
    e.register(0x0051_9230, ok);
    e.register(0x0059_bb30, |_, _| ret(0));
}

#[test]
fn start_gives_the_caster_the_negated_magnitude_when_detrimental_or_zero() {
    Diff::new(entry!(0x0080_3070, effect::absorb_effect_start(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::F32, Input::Flag])
        .max_cases(64)
        .setup(|e, case| {
            globals(e);
            pointers(e);
            quiet_start3d(e);
            e.register(0x0082_c000, ok);
            e.register(0x0082_be10, ok);
            e.register(0x0049_5460, |_, _| st0(3.0));
            detrimental(e, case.word(1) != 0);
            let this = effect(e, case.f32(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// An actor for `Update`: slot 0x1D0 answers `has_3d`, slot 0x22C `dead`, its +0xA4 component's
/// slot 8 answers `value`.
fn actor(e: &mut Engine, base: u32, has_3d: u32, dead: u32, value: u32) -> u32 {
    let a = object(e, &[(0x1d0, base), (0x22c, base + 4)]);
    let component = e.mem.alloc(0x10);
    e.mem.set_u32(a + 0xa4, component);
    e.mem.set_u32(component + 8, base + 8);
    e.register_double(base, move |_, _| ret(has_3d));
    e.register_double(base + 4, move |_, _| ret(dead));
    e.register_double(base + 8, move |_, _| ret(value));
    a
}

/// `Update`'s doubles: the base update, the dispel target's flag, the magnitude, the target
/// and caster getters, the distance and reach, and the effect's vtable slots.
fn update_doubles(e: &mut Engine, caster: u32, target: u32) {
    globals(e);
    pointers(e);
    e.register(0x0082_c660, ok);
    e.register(0x0080_3e80, ok);
    e.register(0x0070_5cf0, |_, _| ret(0));
    e.register(0x0049_5460, |_, _| st0(2.0));
    e.register_double(0x0059_bb30, move |_, _| ret(u32::from(target != 0)));
    e.register_double(0x0082_2b40, move |_, _| ret(target));
    e.register(0x0057_23b0, |_, _| st0(100.0));
    e.register(0x0064_63e0, |_, a| st0(f64::from(f32::from_bits(a[0]))));
}

#[test]
fn update_drains_and_dispels_out_of_reach() {
    Diff::new(entry!(0x0080_3120, effect::absorb_effect_update(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::F32, Input::Flag])
        .max_cases(64)
        .setup(|e, case| {
            let target = actor(e, 0x0910_0000, 1, 0, 0);
            let caster = actor(e, 0x0920_0000, 1, 0, 5);
            update_doubles(e, caster, target);
            detrimental(e, false);
            let this = effect(e, 2.0);
            // Near (500) or far (50) reach: the flag picks.
            e.mem
                .set_f32(0x011d_1aa8, if case.word(1) != 0 { 500.0 } else { 50.0 });
            let found = e.mem.alloc(0x20);
            let acquire = object(e, &[(0x504, 0x0930_0504)]);
            e.register_double(0x0930_0504, move |_, _| ret(found));
            e.mem.set_u32(caster + 0x68, acquire);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn update_dispels_without_live_actors_and_skips_the_drain_when_detrimental() {
    Diff::new(entry!(0x0080_3120, effect::absorb_effect_update(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::F32, Input::Flag])
        .max_cases(64)
        .setup(|e, case| {
            let target = actor(e, 0x0910_0000, 1, case.word(1), 5);
            let caster = actor(e, 0x0920_0000, 1, 0, 5);
            update_doubles(e, caster, target);
            detrimental(e, true);
            let this = effect(e, case.f32(0));
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_takes_back_the_adjusted_magnitude_and_stops_the_bolt() {
    Diff::new(entry!(0x0080_33b0, effect::absorb_effect_finish(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            pointers(e);
            e.register(0x0082_c810, ok);
            e.register(0x0049_5460, |_, _| st0(3.0));
            e.register(0x0082_ce70, |_, a| {
                st0(f64::from(f32::from_bits(a[1])) + 1.0)
            });
            e.register(0x0080_4210, ok);
            e.register(0x00bc_1470, ok);
            e.register(0x0096_11e0, |_, _| ret(0));
            detrimental(e, case.word(0) != 0);
            let this = effect(e, 2.0);
            e.mem.set_u32(this + 0x4c, 0x4c4c);
            e.mem.set_u32(this + 0x58, 0x5858);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start3d_builds_the_bolt_between_the_spines() {
    Diff::new(entry!(0x0080_34c0, effect::absorb_effect_start3_d(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            globals(e);
            pointers(e);
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x00a5_ecb0, |_, a| ret(a[0]));
            e.register(0x0044_8a80, |_, _| ret(0x77));
            e.register(0x00a5_bdd0, |_, _| ret(0));
            e.register(0x00c4_2f70, |_, a| ret(a[0]));
            e.register(0x00a5_bc40, ok);
            e.register(0x0051_9230, ok);
            let this = e.mem.alloc(0x5c);
            let target = object(e, &[(0x1e4, 0x0940_01e4), (0x1d0, 0x0940_01d0)]);
            let caster = object(e, &[(0x1e4, 0x0950_01e4), (0x1d0, 0x0950_01d0)]);
            let target_ref = object(e, &[(4, 0x0940_0004)]);
            let caster_ref = object(e, &[(0x2c, 0x0950_002c)]);
            e.register_double(0x0940_0004, move |_, _| ret(target));
            e.register_double(0x0950_002c, move |_, _| ret(caster));
            e.register_double(0x0059_bb30, move |_, _| ret(target_ref));
            e.mem.set_u32(this + 0x28, caster_ref);
            e.register(0x0940_01e4, |_, _| ret(0x41));
            e.register(0x0950_01e4, |_, _| ret(0x51));
            e.register(0x0940_01d0, |_, _| ret(0x4d0));
            e.register(0x0950_01d0, |_, _| ret(0x5d0));
            let cell_node = object(e, &[(0xdc, 0x0960_00dc)]);
            e.register(0x0960_00dc, ok);
            e.register(0x008d_6f30, |_, _| ret(0xce));
            e.register_double(0x0054_97a0, move |_, _| ret(cell_node));
            let bolt = e.mem.alloc(0x180);
            e.register_double(0x00bc_18d0, move |_, _| ret(bolt));
            e.register(0x0049_6940, |_, a| ret(a[0] + 0x100));
            let root = object(e, &[(0x8c, 0x0970_008c)]);
            e.register(0x0970_008c, |_, _| ret(0x5e));
            e.register_double(0x0053_7bd0, move |_, _| ret(root));
            e.register(0x0043_8170, |_, a| ret(a[0]));
            e.register(0x0043_81b0, ok);
            e.register_double(0x0082_2510, move |_, a| ret(u32::from(a[0] == this + 0x50)));
            for setter in [
                0x0082_1620,
                0x0050_7780,
                0x0050_77a0,
                0x005f_9b10,
                0x00bc_2360,
            ] {
                e.register(setter, ok);
            }
            e.register(0x0041_4430, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
                }
                ret(a[0])
            });
            for (i, s) in [
                0x011d_1710u32,
                0x011d_1c88,
                0x011d_1af0,
                0x011d_1d3c,
                0x011d_1ac0,
                0x011d_1ab4,
                0x011d_1680,
                0x011d_18b4,
                0x011d_1570,
                0x011d_1c94,
                0x011d_1818,
                0x011d_1830,
                0x011d_16a4,
            ]
            .iter()
            .enumerate()
            {
                e.mem.set_f32(*s, i as f32 + 1.0);
            }
            e.mem.set_u32(0x011d_1c64, 0x1c64);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start3d_without_a_caster_stops_after_the_flags() {
    Diff::new(entry!(0x0080_34c0, effect::absorb_effect_start3_d(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            pointers(e);
            quiet_start3d(e);
            let this = e.mem.alloc(0x5c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn byte_setters_store_their_bytes() {
    Diff::new(entry!(0x0080_3a50, effect::fn_00803a50(Ptr, u8)))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_3b10, effect::fn_00803b10(Ptr, u8)))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn word_setter_stores_at_0x128() {
    Diff::new(entry!(0x0080_3a70, effect::fn_00803a70(Ptr, u32)))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn colour_setters_store_four_words() {
    Diff::new(entry!(
        0x0080_3ab0,
        effect::fn_00803ab0(Ptr, u32, u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x180);
        vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_3ae0,
        effect::fn_00803ae0(Ptr, u32, u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .max_cases(32)
    .setup(|e, case| {
        let this = e.mem.alloc(0x180);
        vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_setters_quiet_signalling_nans() {
    Diff::new(entry!(0x0080_3a90, effect::fn_00803a90(Ptr, f32)))
        .inputs(&[Input::F32])
        .max_cases(32)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_3b30, effect::fn_00803b30(Ptr, f32)))
        .inputs(&[Input::F32])
        .max_cases(32)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_3b50, effect::fn_00803b50(Ptr, f32)))
        .inputs(&[Input::F32])
        .max_cases(32)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn update3d_aims_the_node_and_updates_the_bolt() {
    Diff::new(entry!(
        0x0080_3b70,
        effect::absorb_effect_update3_d(Ptr, f32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        globals(e);
        let this = e.mem.alloc(0x5c);
        let from = e.mem.alloc(12);
        let to = e.mem.alloc(12);
        for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            e.mem.set_f32(from + 4 * i as u32, *v);
            e.mem.set_f32(to + 4 * i as u32, v * 3.0 + 1.0);
        }
        for (offset, value) in [(0x4cu32, 0x4c4c), (0x50, from), (0x54, to), (0x58, 0x5858)] {
            e.mem.set_u32(this + offset, value);
        }
        e.mem.set_u8(0x011d_b9f4, case.word(1) as u8);
        e.register(0x0045_bb80, |_, a| ret(a[0]));
        e.register(0x0044_0460, ok);
        e.register(0x0043_9ef0, |e, a| {
            for i in 0..3 {
                let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
                e.mem.set_f32(a[1] + 4 * i, v);
            }
            Ret::default()
        });
        e.register(0x0045_7990, |e, a| {
            let p: Vec<f64> = (0..3).map(|i| f64::from(e.mem.f32(a[0] + 4 * i))).collect();
            st0((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
        });
        e.register(0x004b_5550, |_, a| {
            st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
        });
        e.register(0x00a5_9780, ok);
        e.register(0x0043_fa80, ok);
        e.register(0x00bc_2740, ok);
        e.mem.set_f32(0x011d_1c10, 7.0);
        vec![this, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_passes_the_word_then_starts_the_3d() {
    Diff::new(entry!(
        0x0080_3d00,
        effect::absorb_effect_finish_init_load_game(Ptr, u32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        pointers(e);
        quiet_start3d(e);
        e.register(0x0082_cd10, ok);
        let this = e.mem.alloc(0x5c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
