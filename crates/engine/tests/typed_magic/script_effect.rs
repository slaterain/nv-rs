//! `ScriptEffect` (`magic::script_effect`) against its translation.
//!
//! What stands in: the `ActiveEffect` base methods, the script's `ScriptLocals` helpers, the
//! save buffer's accessors, the target's vtable slot and the allocator. The leaf family's list
//! and word helpers run as the game's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, script_effect as script};

const SCRIPT: u32 = 0x48;
const LOCALS: u32 = 0x4c;
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
const TARGET_SLOT_REFERENCE: u32 = 0x4;
const REFERENCE_FN: u32 = 0x0ef3_0000;
const SAVE_GAME: u32 = 0x011d_e45c;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_GAME_FLAG: u32 = 0x0047_c850;
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;

// The ActiveEffect base constructor's inputs, in a page of their own.
const SPELL_PTR: u32 = 0x0320_0000;
const SPELL_VTABLE: u32 = 0x0320_0100;
const SPELL_TYPE_FN: u32 = 0x0320_0200;
const EFFECT_PTR: u32 = 0x0320_0300;
const EFFECT_LIST: u32 = 0x0320_0400;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// An effect with a script and locals (when `locals`), a target whose slot +4 answers a
/// reference, the save object at 0x3000 with `version`, and every callee a stand-in.
fn world(e: &mut Engine, _locals: bool, version: u32) {
    e.map(0x011d_e000, 0x1000);
    // The base constructor: the spell's type slot, the effect item's numbers and list, and the
    // sound handle.
    e.map(0x0320_0000, 0x1000);
    e.mem.set_u32(SPELL_PTR, SPELL_VTABLE);
    e.mem.set_u32(SPELL_VTABLE + 0x18, SPELL_TYPE_FN);
    e.register_double(SPELL_TYPE_FN, |_, _| 6u32.into_ret());
    e.mem.set_u32(EFFECT_PTR + 0x1c, EFFECT_LIST);
    e.register_double(0x0040_4390, |_, _| 25i32.into_ret());
    e.register_double(0x0040_44d0, |_, _| 3i32.into_ret());
    e.register_double(0x0041_a250, |_, _| Ret::default());
    // The sound handle the destructor checks and destroys: always invalid.
    e.register(0x00ad_8ce0, |_, _| 0u32.into_ret());
    e.register(0x0048_3710, |_, _| Ret::default());
    e.set_global::<u32>(SAVE_GAME, 0x3000);
    e.register_double(SAVE_VERSION, move |_, _| version.into_ret());
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + TARGET_SLOT_REFERENCE, REFERENCE_FN);
    let target = e.mem.alloc(0x8);
    e.mem.set_u32(target, vtable);
    e.register_double(ACTIVE_EFFECT_TARGET, move |_, _| target.into_ret());
    e.register(REFERENCE_FN, |_, _| 0x5150u32.into_ret());
    e.register(SAVE_GAME_FLAG, |_, _| 0u32.into_ret());
    e.register(0x005a_94f0, |_, _| 0x20u32.into_ret());
    e.register(0x0080_4f80, |_, _| 0x100u32.into_ret());
    e.register(0x005a_bf60, |_, _| 0x6600u32.into_ret());
    e.register(0x0085_79e0, |e, a| {
        e.mem.set_u16(a[1], 0x33);
        Ret::default()
    });
    e.register(0x0086_4980, |e, a| {
        e.mem.set_u8(a[1], 1);
        Ret::default()
    });
    quiet(
        e,
        &[
            0x0040_45e0,
            0x0041_af70,
            0x0040_1030,
            0x0040_1000,
            0x0080_4090,
            0x00ec_43fb,
            0x005a_8f40,
            0x005a_9290,
            0x005a_c340,
            0x005a_c3c0,
            0x005a_c380,
            0x0080_6230,
            0x0086_5e50,
            0x0080_50d0,
            0x0080_5330,
            0x0080_6420,
            0x0045_34f0,
            0x005a_9670,
            0x005a_9950,
            0x005a_9d00,
            0x005a_9db0,
            0x005a_9f20,
            0x005a_8b80,
            0x005a_8bc0,
            0x0085_79b0,
            0x0085_7bd0,
        ],
    );
    let _ = (SCRIPT, LOCALS, SPELL, EFFECT, CASTER);
    e.call_log = Some(vec![]);
}

/// The effect: a script at +0x48 and locals at +0x4c when `locals`.
fn effect(e: &mut Engine, locals: bool) -> u32 {
    let this = e.mem.alloc(0x50);
    e.mem.set_u32(this + SCRIPT, 0x500);
    if locals {
        e.mem.set_u32(this + LOCALS, 0x600);
    }
    this
}

#[test]
fn constructor_and_factory() {
    Diff::new(entry!(
        0x0082_7740,
        script::script_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Word,
        Input::Of(&[SPELL_PTR]),
        Input::Of(&[EFFECT_PTR]),
    ])
    .setup(|e, c| {
        world(e, false, 0x50);
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + LOCALS, 9);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    for allocation in [true, false] {
        Diff::new(entry!(0x0082_7a40, script::script_make(u32, u32, u32) -> u32))
            .family_with_doubles(&magic::MAGIC)
            .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
            .inputs(&[
                Input::Word,
                Input::Of(&[SPELL_PTR]),
                Input::Of(&[EFFECT_PTR]),
            ])
            .setup(move |e, c| {
                world(e, false, 0x50);
                if allocation {
                    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
                } else {
                    e.register(0x0040_1000, |_, _| 0u32.into_ret());
                }
                e.register(0x0040_45e0, |_, a| a[0].wrapping_add(1).into_ret());
                vec![c.word(0), c.word(1), c.word(2)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn destructor_and_deleting_destructor() {
    for (locals, words) in [(true, &[1u32][..]), (false, &[1]), (true, &[0])] {
        Diff::new(entry!(0x0082_77c0, script::script_deleting_destructor(Ptr, u32) -> Ptr))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Of(words)])
            .setup(move |e, c| {
                world(e, locals, 0x50);
                vec![effect(e, locals), c.word(0)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0082_77f0, script::script_destroy(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e, c.word(0) != 0, 0x50);
            vec![effect(e, c.word(0) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_constructs_a_copy_and_lets_it_take_the_data() {
    Diff::new(entry!(0x0082_7880, script::script_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[Input::Flag])
        .setup(|e, _c| {
            world(e, false, 0x50);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let this = e.mem.alloc(0x50);
            let vtable = e.mem.alloc(0x50);
            e.mem.set_u32(vtable + 0x44, 0x0ef3_0100);
            e.register(0x0ef3_0100, |_, _| Ret::default());
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + SPELL, SPELL_PTR);
            e.mem.set_u32(this + EFFECT, EFFECT_PTR);
            e.mem.set_u32(this + CASTER, 0x28);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_data_copies_the_script_and_its_variables() {
    Diff::new(entry!(0x0082_7930, script::script_copy_data(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e, false, 0x50);
            let target = e.mem.alloc(0x50);
            let new_locals = e.mem.alloc(0x20);
            let cast = c.word(0) != 0;
            e.register_double(0x00ec_43fb, move |_, a| {
                if cast {
                    a[0].into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x005a_bf60, move |_, _| new_locals.into_ret());
            e.register(0x0040_1000, |_, _| 0x8888u32.into_ret());
            let variable = e.mem.alloc(0x10);
            e.mem.set_u32(variable, 7);
            e.mem.set_u64(variable + 8, 0x7ff0_0000_0000_0001);
            let empty = e.mem.alloc(8);
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, variable);
            e.mem.set_u32(node + 4, empty);
            let locals = e.mem.alloc(0x20);
            e.mem.set_u32(locals + 0xc, node);
            e.mem
                .set_u32(locals + 0x10, if c.word(1) != 0 { 1 } else { 0 });
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + SCRIPT, 0x500);
            e.mem.set_u32(this + LOCALS, locals);
            vec![this, target]
        })
        .run()
        .assert_same();
}

#[test]
fn start_and_update_run_the_script_blocks() {
    Diff::new(entry!(0x0082_7ac0, script::script_start(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e, false, 0x50);
            vec![effect(e, c.word(0) != 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_7bd0, script::script_update(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            world(e, false, 0x50);
            vec![effect(e, c.word(0) != 0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_runs_the_script_and_deletes_the_locals() {
    for (locals, flag) in [(true, 0u32), (false, 0), (true, 1)] {
        Diff::new(entry!(0x0082_7b20, script::script_finish(Ptr)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(move |e, _| {
                world(e, locals, 0x50);
                e.register_double(SAVE_GAME_FLAG, move |_, _| flag.into_ret());
                vec![effect(e, locals)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn save_size_save_and_load_by_version() {
    for version in [0x2au32, 0x29] {
        let setup = move |e: &mut Engine, c: &Case| {
            world(e, c.word(0) != 0, version);
            vec![effect(e, c.word(0) != 0), 9]
        };
        Diff::new(entry!(0x0082_7c20, script::script_get_save_size(Ptr, u32) -> u16))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Flag])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_7ca0, script::script_save_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Flag])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_7d30, script::script_load_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Flag])
            .setup(setup)
            .run()
            .assert_same();
        Diff::new(entry!(0x0082_7de0, script::script_revert(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Flag])
            .setup(setup)
            .run()
            .assert_same();
    }
}

#[test]
fn buffered_save_and_load() {
    Diff::new(entry!(0x0082_7e10, script::script_save_game_ov2(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e, c.word(0) != 0, 0x50);
            vec![effect(e, c.word(0) != 0), 0x900]
        })
        .run()
        .assert_same();
    for (locals, flag) in [(true, true), (false, true), (true, false)] {
        Diff::new(entry!(0x0082_7e60, script::script_load_game_ov2(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(move |e, _| {
                world(e, locals, 0x50);
                e.register_double(0x0086_4980, move |e, a| {
                    e.mem.set_u8(a[1], u8::from(flag));
                    Ret::default()
                });
                vec![effect(e, locals), 0x900]
            })
            .run()
            .assert_same();
    }
}
