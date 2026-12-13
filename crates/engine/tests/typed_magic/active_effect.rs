//! The active effects (`magic::active_effect`) against their translations.
//!
//! What stands in: the effects' vtable slots (logging their words), the magic item and
//! setting getters, the condition test, the save buffer's byte, numeric-id and
//! variable-sized-value readers and writers (moving its position as the game does), the
//! save-load game's version, position and record, the list helpers, the allocator and the
//! constructors. The family's own functions run natively in the typed run, the leaf
//! family's getters too.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, active_effect as effect};

/// The knobs a test sets before the call, and the objects the stand-ins read.
const CONFIG: u32 = 0x0300_0000;
/// The save-load game object, its buffer and where `StartVariableSizedValue` hands the size.
const SIZE_SLOT: u32 = CONFIG + 0x400;
const SETTING_VALUE: u32 = CONFIG + 0x404;
const FORM: u32 = CONFIG + 0x408;
const RECORD: u32 = CONFIG + 0x500;
const BUFFER: u32 = 0x0400_0000;
/// The save buffer's byte capacity (a save past it stops the test).
const BUFFER_SIZE: u32 = 0x2000;

/// The exe's words the code reads: the doubles 0.0, 1.0 and 100.0, the player, the save-load
/// game, the size-report setting, the process lists and the scale's owner.
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
const HUNDRED: u32 = 0x0101_7a40;
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;

/// The exe's functions the code calls, by address (the real ones: a stand-in replaces them).
const OPERATOR_NEW: u32 = 0x0040_1000;
const NODE_INIT: u32 = 0x0047_0440;
const LIST_INSERT_FRONT: u32 = 0x005a_e3d0;
const CONSTRUCTOR: u32 = 0x0080_3d30;
const EFFECT_TEST: u32 = 0x007d_f210;
const EFFECT_VALUE: u32 = 0x0080_41a0;
const EFFECT_FLAG: u32 = 0x0080_3e80;
const EFFECT_TARGET: u32 = 0x0059_bb30;
const ITEM_TEST: u32 = 0x0083_3c20;
const RT_CAST: u32 = 0x00ec_43fb;
const SCALE_ADDRESS: u32 = 0x0040_3e20;
const CONDITION_TRUE: u32 = 0x0068_0c30;
const EFFECT_REAL_NOW: u32 = 0x006b_9130;
const FLOOR: u32 = 0x0040_6cc0;
const SETTING_GETTER: u32 = 0x0082_5c00;
const SETTING_FLAG: u32 = 0x0040_3e60;
const EFFECT_REAL_DURATION: u32 = 0x007d_f1f0;
const EFFECT_REAL_MAGNITUDE: u32 = 0x0049_5460;
const SET_REAL: u32 = 0x0069_3d50;
const ROUND: u32 = 0x0040_4040;
const SOUND_POINTER: u32 = 0x007d_f1d0;
const SOUND_OBJECT: u32 = 0x004f_d3e0;
const SOUND_INIT: u32 = 0x0041_a250;
const TARGET_AS_ACTOR: u32 = 0x0082_2b40;
const FILL: u32 = 0x004e_75d0;
const WORD_FN: u32 = 0x005e_39b0;
const ACTOR_SOUND: u32 = 0x0093_3150;
const SOUND_ASSIGN: u32 = 0x0041_8900;
const SOUND_DESTROY: u32 = 0x0048_3710;
const AUDIO_Q_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_HANDLE: u32 = 0x00ad_73b0;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_PLAY: u32 = 0x00ad_8830;
const SOUND_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_STOP: u32 = 0x00ad_88f0;
const SOUND_RELEASE: u32 = 0x00ad_8d10;
const SETTING_WORD: u32 = 0x0040_df90;
const INTERFACE_IS_IN_MENU_MODE: u32 = 0x0070_2360;

/// Stand-in addresses that vtables hold (never called by address from the code).
const COMPARE: u32 = 0x0300_1000;
const COPY_DATA: u32 = 0x0300_1014;
const TARGET_IS_ACTOR: u32 = 0x0300_1028;
const ACTOR_VALUE: u32 = 0x0300_102c;
const LIST_FIRST: u32 = 0x0300_1030;
const SPELL_KIND: u32 = 0x0300_1034;
const TARGET_REFERENCE: u32 = 0x0300_1044;
const START_SLOT: u32 = 0x0300_105c;
const FINISH_SLOT: u32 = 0x0300_1060;
const UPDATE_SLOT: u32 = 0x0300_1064;
const OWNER_KIND: u32 = 0x0300_1068;
const ACTOR_SLOT_22C: u32 = 0x0300_106c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| ret(eax));
}

/// The exe's pages and the answer block.
fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0118_3000,
        0x011a_0000,
        0x011d_1000,
        0x011d_e000,
        0x011e_0000,
        CONFIG,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(ONE, 1.0);
    e.mem.set_f64(HUNDRED, 100.0);
}

/// An object whose vtable has `slots` (byte offset, target); every other slot is 0.
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    e.register(NULL_SLOT, |_, _| ret(0));
    let vtable = e.mem.alloc(0x240);
    for slot in (0..0x240).step_by(4) {
        e.mem.set_u32(vtable + slot, NULL_SLOT);
    }
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let this = e.mem.alloc(0x100);
    for offset in (0..0x100).step_by(4) {
        e.mem.set_u32(this + offset, 0);
    }
    e.mem.set_u32(this, vtable);
    this
}

fn effect(e: &mut Engine) -> Ptr<effect::ActiveEffect> {
    let at = e.mem.alloc(0x48);
    for offset in (0..0x48).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    Ptr::new(at)
}

// ---- The list insert ----

#[test]
fn insert_keeps_the_list_in_order() {
    Diff::new(entry!(
        0x007a_7eb0,
        effect::bs_simple_list_active_effect_insert(Ptr, u32, u32)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 5, 15, 25]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let head = e.mem.alloc(8);
        if c.word(1) != 0 {
            let second = e.mem.alloc(8);
            e.mem.set_u32(head, 10);
            e.mem.set_u32(head + 4, second);
            e.mem.set_u32(second, 20);
            e.mem.set_u32(second + 4, 0);
        }
        e.register(COMPARE, |_, a| {
            ret((a[0] as i32).wrapping_sub(a[1] as i32) as u32)
        });
        e.register_double(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
        e.register(NODE_INIT, |e, a| {
            let item = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        e.register(LIST_INSERT_FRONT, |e, a| {
            let list = a[0];
            let item = e.mem.u32(a[1]);
            if e.mem.u32(list) != 0 {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, e.mem.u32(list));
                e.mem.set_u32(node + 4, e.mem.u32(list + 4));
                e.mem.set_u32(list + 4, node);
            }
            e.mem.set_u32(list, item);
            ret(0)
        });
        vec![head, c.word(0), COMPARE]
    })
    .run()
    .assert_same();
}

// ---- Copy ----

#[test]
fn copy_makes_a_new_effect_and_copies_its_data() {
    Diff::new(entry!(
        0x0080_3fe0,
        effect::active_effect_copy(Ptr<effect::ActiveEffect>) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(CONFIG, c.word(0));
        let this = effect(e);
        let vtable = e.mem.alloc(0x240);
        e.mem.set_u32(this.addr(), vtable);
        e.mem.set_u32(vtable + 0x44, COPY_DATA);
        e.set(this, effect::ActiveEffect::pSpell, 0x1111);
        e.set(this, effect::ActiveEffect::pEffect, 0x2222);
        e.set(this, effect::ActiveEffect::pCaster, 0x3333);
        e.register_double(OPERATOR_NEW, |e, a| {
            if e.mem.u32(CONFIG) != 0 {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        e.register(CONSTRUCTOR, |e, a| {
            for k in 1..a.len() {
                e.mem.set_u32(a[0] + 4 * (k as u32 - 1), a[k]);
            }
            ret(a[0])
        });
        e.register(COPY_DATA, |e, a| {
            if a[1] != 0 {
                e.mem.set_u32(a[1] + 0x1c, e.mem.u32(a[0] + 0x1c));
                e.mem.set_u32(a[1] + 0x18, e.mem.u32(a[0] + 0x18));
            }
            ret(0)
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_data_copies_the_state_and_quiets_float_nans() {
    Diff::new(entry!(
        0x0080_4090,
        effect::active_effect_copy_data(Ptr<effect::ActiveEffect>, Ptr<effect::ActiveEffect>)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        let from = e.mem.alloc(0x48);
        let to = e.mem.alloc(0x48);
        for offset in (0..0x48).step_by(4) {
            e.mem.set_u32(from + offset, 0x1111_0000 + offset);
            e.mem.set_u32(to + offset, 0xeeee_eeee);
        }
        e.mem.set_u32(from + 4, 0x7f80_0001);
        e.mem.set_u32(from + 0x1c, 0xff80_0001);
        e.mem.set_u32(from + 0x20, 0x7fc1_2345);
        vec![from, to]
    })
    .run()
    .assert_same();
}

// ---- Finalize and dispel ----

#[test]
fn finalize_reevaluates_only_when_allowed() {
    Diff::new(entry!(
        0x0080_4160,
        effect::active_effect_finalize(Ptr<effect::ActiveEffect>)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        answer(e, EFFECT_TEST, u32::from(c.word(0) & 1 != 0));
        answer(e, EFFECT_VALUE, u32::from(c.word(0) & 2 != 0));
        answer(e, EFFECT_TARGET, 0);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn dispel_marks_done_and_updates_when_asked() {
    Diff::new(entry!(
        0x0080_4210,
        effect::active_effect_dispel(Ptr<effect::ActiveEffect>, bool)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        answer(e, EFFECT_FLAG, 0);
        answer(e, EFFECT_TEST, 0);
        answer(e, EFFECT_VALUE, 0);
        answer(e, EFFECT_TARGET, 0);
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- fn_00804250 ----

#[test]
fn find_blocking_effect_checks_the_target_and_the_spells() {
    Diff::new(entry!(
        0x0080_4250,
        effect::fn_00804250(Ptr<effect::ActiveEffect>) -> bool
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        world(e);
        let selector = c.word(0);
        let this = effect(e);
        // The target is an actor whose object at +0xa4 answers a word for 0x48.
        let actor = e.mem.alloc(0x200);
        let target_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(target_vtable + 0xc, TARGET_IS_ACTOR);
        e.mem.set_u32(actor + 0x94, target_vtable);
        let value_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(value_vtable + 8, ACTOR_VALUE);
        e.mem.set_u32(actor + 0xa4, value_vtable);
        e.set(this, effect::ActiveEffect::pTarget, actor + 0x94);
        answer(e, TARGET_IS_ACTOR, u32::from(selector & 1 != 0));
        answer(e, ACTOR_VALUE, 0x48 * u32::from(selector & 2 != 0));
        // The target object's list holds one item whose spell is an AlchemyItem (type 7).
        let target_object = object(e, &[(8, LIST_FIRST)]);
        answer(e, EFFECT_TARGET, target_object);
        let node = e.mem.alloc(8);
        answer(e, LIST_FIRST, node);
        let item = e.mem.alloc(0x10);
        let item_spell = object(e, &[(0x18, SPELL_KIND)]);
        answer(e, SPELL_KIND, 7);
        e.mem.set_u32(item + 8, item_spell);
        e.mem.set_u32(node, item);
        answer(e, ITEM_TEST, 1);
        let alchemy = object(e, &[]);
        answer(e, RT_CAST, alchemy);
        e.set(this, effect::ActiveEffect::pSpell, 0x1234);
        e.set(
            this,
            effect::ActiveEffect::pDisplacementSpell,
            if selector & 4 != 0 { item_spell } else { 0 },
        );
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

// ---- fn_008043f0 ----

#[test]
fn re_evaluate_needs_a_boundary_unless_forced() {
    Diff::new(entry!(
        0x0080_43f0,
        effect::fn_008043f0(Ptr<effect::ActiveEffect>, f32, bool)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3f80_0000, 0x4000_0000, 0x0000_0000]),
        Input::Flag,
    ])
    .setup(|e, c| {
        world(e);
        let selector = c.word(0);
        let this = effect(e);
        let owner = object(e, &[]);
        e.set(this, effect::ActiveEffect::pEffect, owner);
        let spell = object(e, &[]);
        e.set(this, effect::ActiveEffect::pSpell, spell);
        answer(e, EFFECT_TEST, u32::from(selector & 1 != 0));
        answer(e, EFFECT_VALUE, u32::from(selector & 2 != 0));
        let target_object = object(e, &[(4, TARGET_REFERENCE)]);
        answer(e, EFFECT_TARGET, target_object);
        e.register_double(TARGET_REFERENCE, move |_, _| {
            ret(if selector & 4 != 0 { 0x1234 } else { 0 })
        });
        let scale = e.mem.alloc(4);
        e.mem.set_f32(scale, 2.0);
        answer(e, SCALE_ADDRESS, scale);
        answer(e, CONDITION_TRUE, u32::from(selector & 1 != 0));
        answer(e, EFFECT_REAL_NOW, 5.0f32.to_bits());
        e.mem.set_u32(CONFIG, 0);
        e.register_double(FLOOR, |e, _| {
            let n = e.mem.u32(CONFIG);
            e.mem.set_u32(CONFIG, n + 1);
            Ret {
                st0: if n == 0 { 2.5 } else { 3.0 },
                ..Ret::default()
            }
        });
        // fn_00804250: the target is no actor, no displacement spell.
        let target = object(e, &[(0xc, TARGET_IS_ACTOR)]);
        answer(e, TARGET_IS_ACTOR, 0);
        e.set(this, effect::ActiveEffect::pTarget, target);
        answer(e, RT_CAST, 0);
        vec![this.addr(), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

// ---- fn_00804560 ----

#[test]
fn update_advances_starts_and_finishes_the_effect() {
    Diff::new(entry!(
        0x0080_4560,
        effect::fn_00804560(Ptr<effect::ActiveEffect>, f32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[
            0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 0x1ff, 0xfff, 0xaaa, 0x555,
        ]),
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        let selector = c.word(0);
        e.mem.set_u32(CONFIG, selector);
        let this = effect(e);
        let base = this.addr();
        let vtable = e.mem.alloc(0x240);
        e.mem.set_u32(base, vtable);
        for (slot, target) in [(0x0c, UPDATE_SLOT), (0x50, START_SLOT), (0x58, FINISH_SLOT)] {
            e.mem.set_u32(vtable + slot, target);
        }
        for target in [START_SLOT, FINISH_SLOT, UPDATE_SLOT] {
            answer(e, target, 0);
        }
        answer(e, EFFECT_TEST, 0);
        answer(e, EFFECT_VALUE, 0);
        answer(e, EFFECT_FLAG, 0);
        answer(e, 0x0081_b8e0, 0);
        answer(e, 0x0047_0470, 0);
        answer(e, 0x0047_02f0, 0);
        answer(e, 0x008c_7aa0, 0);
        answer(e, 0x0045_37b0, 0);
        answer(e, 0x0087_aec0, 0);
        // The owner (the effect's spell, word +8) answers its type through its slot 0x18.
        let owner = object(e, &[(0x18, OWNER_KIND)]);
        e.set(this, effect::ActiveEffect::pSpell, owner);
        answer(e, OWNER_KIND, 0);
        // The effect's item, the setting getter's argument.
        let owner = object(e, &[]);
        e.set(this, effect::ActiveEffect::pEffect, owner);
        // The target: an actor (or not), whose reference is the player's or not.
        let actor = e.mem.alloc(0x200);
        let target_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(target_vtable + 0xc, TARGET_IS_ACTOR);
        e.mem.set_u32(actor + 0x94, target_vtable);
        let actor_vtable = e.mem.alloc(0x240);
        e.mem.set_u32(actor, actor_vtable);
        e.mem.set_u32(actor_vtable + 0x22c, ACTOR_SLOT_22C);
        e.set(this, effect::ActiveEffect::pTarget, actor + 0x94);
        e.mem.set_u32(PLAYER, 0x7000);
        answer(e, TARGET_IS_ACTOR, u32::from(selector & 1 != 0));
        answer(e, ACTOR_SLOT_22C, u32::from(selector & 2 != 0));
        let target_object = object(e, &[(4, TARGET_REFERENCE)]);
        answer(e, EFFECT_TARGET, target_object);
        answer(e, TARGET_REFERENCE, 0x7000);
        answer(e, SETTING_GETTER, 0x5500);
        answer(e, SETTING_WORD, 1);
        answer(e, EFFECT_REAL_DURATION, 10.0f32.to_bits());
        answer(e, EFFECT_REAL_NOW, c.f32(1).to_bits());
        // fn_00804cd0 stops at once: no sound id.
        answer(e, SOUND_POINTER, 0x5300);
        answer(e, SOUND_OBJECT, 0);
        answer(e, SOUND_IS_VALID, 1);
        answer(e, SOUND_STOP, 0);
        // The setting's flags: bit 0 of the selector is flag 1, bit 1 is 0x80, bit 2 is 0x100.
        e.register_double(SETTING_FLAG, move |_, a| {
            let on = match a[1] {
                0x80 => selector & 32 != 0,
                0x100 => selector & 1024 != 0,
                0x0800_0000 => selector & 128 != 0,
                0x1000_0000 => selector & 4096 != 0,
                _ => false,
            };
            ret(u32::from(on))
        });
        e.register_double(INTERFACE_IS_IN_MENU_MODE, move |_, _| {
            ret(u32::from(selector & 64 != 0))
        });
        e.set(
            this,
            effect::ActiveEffect::bStarted,
            u8::from(selector & 4 != 0),
        );
        e.set(
            this,
            effect::ActiveEffect::bFinished,
            u8::from(selector & 8 != 0),
        );
        e.set(
            this,
            effect::ActiveEffect::bActive,
            u8::from(selector & 16 != 0),
        );
        e.set(
            this,
            effect::ActiveEffect::bDone,
            u8::from(selector & 32 != 0),
        );
        e.set(
            this,
            effect::ActiveEffect::iFlags,
            0x40 * u32::from(selector & 256 != 0)
                | 0x20 * u32::from(selector & 512 != 0)
                | 0x100 * u32::from(selector & 1024 != 0),
        );
        e.set(
            this,
            effect::ActiveEffect::eSpellType,
            if selector & 2048 != 0 { 4 } else { 0 },
        );
        vec![base, c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

// ---- The flags ----

#[test]
fn flag_test_reads_the_effect_flags() {
    Diff::new(entry!(
        0x0080_4b60,
        effect::fn_00804b60(Ptr<effect::ActiveEffect>) -> bool
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        let flags = [0u32, 0x100, 0x160, 0xffff_ffff][c.word(0) as usize];
        e.set(this, effect::ActiveEffect::iFlags, flags);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn any_flag_tests_the_mask() {
    Diff::new(entry!(
        0x0080_4b80,
        effect::fn_00804b80(Ptr<effect::ActiveEffect>, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .inputs(&[
        Input::Of(&[0, 0x160, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x40, 0x81, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        e.set(this, effect::ActiveEffect::iFlags, c.word(0));
        vec![this.addr(), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_flags_clears_the_mask() {
    Diff::new(entry!(
        0x0080_4ba0,
        effect::fn_00804ba0(Ptr<effect::ActiveEffect>, u32)
    ))
    .family(&magic::MAGIC)
    .inputs(&[
        Input::Of(&[0, 0x160, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x140, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        e.set(this, effect::ActiveEffect::iFlags, c.word(0));
        vec![this.addr(), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn spell_type_1_4_and_10_have_no_duration() {
    Diff::new(entry!(0x0080_4b30, effect::fn_00804b30(i32) -> bool))
        .family(&magic::MAGIC)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn set_magnitude_quiets_a_signalling_nan() {
    Diff::new(entry!(
        0x0080_4cb0,
        effect::fn_00804cb0(Ptr<effect::ActiveEffect>, f32)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0]), Input::F32])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        vec![this.addr(), c.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

// ---- AdjustEffectiveness ----

#[test]
fn adjust_effectiveness_scales_or_clamps_the_magnitude() {
    Diff::new(entry!(
        0x0080_4bc0,
        effect::active_effect_adjust_effectiveness(Ptr<effect::ActiveEffect>, f32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
    .setup(|e, c| {
        world(e);
        let selector = c.word(0);
        let this = effect(e);
        let owner = object(e, &[]);
        e.set(this, effect::ActiveEffect::pEffect, owner);
        let setting = object(e, &[]);
        e.mem.set_u32(
            setting + 0x58,
            (0x180 * u32::from(selector & 1 != 0)) | (0x100 * u32::from(selector & 2 != 0)),
        );
        answer(e, SETTING_GETTER, setting);
        e.register_double(SETTING_FLAG, move |_, a| {
            let on = (a[1] == 0x180 && selector & 1 != 0) || (a[1] == 0x100 && selector & 2 != 0);
            ret(u32::from(on))
        });
        answer(e, EFFECT_REAL_MAGNITUDE, 6.0f32.to_bits());
        answer(e, EFFECT_REAL_DURATION, 4.0f32.to_bits());
        e.register(SET_REAL, |e, a| {
            e.mem.set_u32(a[0] + 0x1c, a[1]);
            ret(0)
        });
        e.register(ROUND, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])),
            ..Ret::default()
        });
        let factor = c.f32(1);
        vec![this.addr(), factor.to_bits()]
    })
    .run()
    .assert_same();
}

// ---- CheckDeletedCaster ----

#[test]
fn check_deleted_caster_clears_only_its_own_caster() {
    Diff::new(entry!(
        0x0080_6200,
        effect::active_effect_check_deleted_caster(Ptr<effect::ActiveEffect>, u32) -> bool
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let this = effect(e);
        e.set(this, effect::ActiveEffect::pCaster, 0x4444);
        let caster = [0x4444u32, 0x5555, 0][c.word(0) as usize];
        vec![this.addr(), caster]
    })
    .run()
    .assert_same();
}

// ---- SetFlags ----

#[test]
fn set_flags_calls_the_flag_setter_twice() {
    Diff::new(entry!(
        0x0080_5650,
        effect::fn_00805650(Ptr<effect::ActiveEffect>)
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        let this = effect(e);
        e.register(EFFECT_FLAG, |e, a| {
            let flags = e.mem.u32(a[0] + 0x18);
            e.mem.set_u32(a[0] + 0x18, flags | a[1]);
            ret(0)
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

// ---- The save buffer ----

/// The save-load game's position (+0x14), version byte (+0x80) and record (+0x84).
const POSITION: u32 = 0x14;
const VERSION: u32 = 0x80;
const LOADING_RECORD: u32 = 0x84;
/// The save-load game's word +0x88, which `004fd3e0` answers.
const SAVING_RECORD: u32 = 0x88;

/// The exe's save and load functions, by address.
const SAVE_BYTES: u32 = 0x0085_79b0;
const LOAD_BYTES: u32 = 0x0085_79e0;
const SAVE_NUMERIC: u32 = 0x0085_7a10;
const LOAD_NUMERIC: u32 = 0x0085_7aa0;
const SKIP_BYTES: u32 = 0x0085_7bd0;
const SAVE_VERSION: u32 = 0x008d_f040;
const USE_BLOCKS: u32 = 0x0086_2110;
const SETTING_VALUE_ADDRESS: u32 = 0x0040_8d60;
const FORM_LOOKUP: u32 = 0x0048_39c0;
const MESSAGE: u32 = 0x005b_5e40;
const SAVE_WARNING: u32 = 0x0084_5cc0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5db0;
const SAVE_FORM_ID_OV2: u32 = 0x0086_5df0;
const START_VALUE: u32 = 0x0086_5f20;
const SAVE_VALUE: u32 = 0x0086_5f60;
const SAVE_VALUE_OV2: u32 = 0x0086_5ff0;
const CASTER_ID: u32 = 0x0081_8be0;
const TARGET_ID: u32 = 0x0082_54c0;
const ITEM_ID: u32 = 0x0040_a1e0;
const CASTER_BY_ID: u32 = 0x0081_8c60;
const TARGET_BY_ID: u32 = 0x0082_5550;
const ITEM_BY_ID: u32 = 0x0040_a250;
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const ALLOCATE_HIT: u32 = 0x00aa_13e0;
const HIT5_CTOR: u32 = 0x0081_c530;
const HIT6_CTOR: u32 = 0x0081_f220;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
const LOAD_FORM_ID_OV2: u32 = 0x0086_48e0;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_VALUE: u32 = 0x0086_4a60;
const SKIP_LOAD: u32 = 0x0049_bb50;
const HIT_SET_EFFECT: u32 = 0x0098_4f60;

/// Vtable slots the save and load functions call, and the stand-ins they hold.
const KIND_9C: u32 = 0x0300_1100;
const SAVE_14: u32 = 0x0300_1104;
const SAVE_18: u32 = 0x0300_1108;
const SAVE_D4: u32 = 0x0300_110c;
const SIZE_10: u32 = 0x0300_1110;
const LOAD_D8: u32 = 0x0300_1114;
const LOAD_DC: u32 = 0x0300_1118;
const LOAD_E0: u32 = 0x0300_111c;
const INIT_B8: u32 = 0x0300_1120;
const FINISH_BC: u32 = 0x0300_1124;
const LOAD_OV2_1C: u32 = 0x0300_1128;
const LOAD_OV2_20: u32 = 0x0300_112c;
const LOAD_OV2_B0: u32 = 0x0300_1130;
const NAME_130: u32 = 0x0300_1134;
const NULL_SLOT: u32 = 0x0300_1138;
const REFERENCE_POSITION: u32 = 0x0300_113c;

/// The save-load object's word a `00825c00` on something else answers.
const OTHER_POSITION: u32 = CONFIG + 0x10;

/// The world added to every test: page 0 with a null object (its vtable answers every slot
/// with 0), so a virtual call on a null pointer runs as the exe's would.
fn null_object(e: &mut Engine) {
    e.map(0, 0x1000);
    let vtable = e.mem.alloc(0x600);
    for slot in (0..0x600).step_by(4) {
        e.mem.set_u32(vtable + slot, NULL_SLOT);
    }
    e.mem.set_u32(0, vtable);
    e.register(NULL_SLOT, |_, _| ret(0));
}

/// The save buffer and the save-load game object, with the exe's save and load functions
/// standing in as the game's: bytes, numeric ids and variable-sized values move the
/// position; the version, position and record come from the object.
fn save_world(e: &mut Engine, version: u8, blocks: bool) {
    world(e);
    null_object(e);
    e.map(BUFFER, BUFFER_SIZE);
    let game = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, game);
    e.mem.set_u32(game + POSITION, BUFFER);
    e.mem.set_u8(game + VERSION, version);
    e.mem.set_u32(game + LOADING_RECORD, 0);
    e.mem.set_u32(game + SAVING_RECORD, 0);
    let other = e.mem.alloc(0x100);
    e.mem.set_u32(OTHER_POSITION, other);
    e.mem.set_u8(SETTING_VALUE, 0);
    answer(e, SETTING_VALUE_ADDRESS, SETTING_VALUE);
    answer(e, USE_BLOCKS, u32::from(blocks));
    e.register_double(SAVE_VERSION, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + VERSION)))
    });
    e.register_double(SETTING_GETTER, |e, a| {
        ret(if a[0] == e.mem.u32(SAVE_LOAD_GAME) {
            e.mem.u32(a[0] + POSITION)
        } else {
            e.mem.u32(OTHER_POSITION)
        })
    });
    e.register(SAVE_BYTES, |e, a| write_bytes(e, a, a[2]));
    e.register(LOAD_BYTES, |e, a| read_bytes(e, a, a[2]));
    e.register(SAVE_NUMERIC, |e, a| write_bytes(e, a, a[2]));
    e.register(LOAD_NUMERIC, |e, a| read_bytes(e, a, a[2]));
    e.register(SKIP_BYTES, |e, a| {
        let at = e.mem.u32(a[0] + POSITION);
        e.mem.set_u32(a[0] + POSITION, at + a[1]);
        ret(0)
    });
    e.register(SKIP_LOAD, |e, a| {
        let at = e.mem.u32(a[0] + POSITION);
        e.mem.set_u32(a[0] + POSITION, at + a[1]);
        ret(0)
    });
    e.register(SAVE_DATA, |e, a| write_bytes(e, a, a[2]));
    e.register(SAVE_FORM_ID, |e, a| write_words(e, a, 1));
    e.register(SAVE_FORM_ID_OV2, |e, a| write_words(e, a, 1));
    e.register(LOAD_FORM_ID_OV2, |e, a| read_bytes(e, a, 4));
    e.register(LOAD_DATA, |e, a| read_bytes(e, a, a[2]));
    e.register(LOAD_FORM_ID, |e, a| {
        let at = e.mem.u32(a[0] + POSITION);
        let id = e.mem.u32(at);
        e.mem.set_u32(a[0] + POSITION, at + 4);
        ret(id)
    });
    e.register(LOAD_VALUE, |e, a| {
        let at = e.mem.u32(a[0] + POSITION);
        let value = e.mem.u32(at);
        e.mem.set_u32(a[0] + POSITION, at + 4);
        ret(value)
    });
    e.register(START_VALUE, |e, _| {
        e.mem.set_u32(SIZE_SLOT, 0);
        ret(SIZE_SLOT)
    });
    e.register(SAVE_VALUE, |e, a| {
        e.mem.set_u32(SIZE_SLOT, a[1]);
        ret(0)
    });
    e.register(SAVE_VALUE_OV2, |e, a| {
        e.mem.set_u32(a[2], a[1]);
        ret(0)
    });
    // GetMagicCasterFormID is native now: the null object's vtable answers +0x2C with 0,
    // and the RTTI cast is answered.
    answer(e, RT_CAST, 0);
    answer(e, TARGET_ID, 0x0d00);
    answer(e, ITEM_ID, 0x0e00);
    answer(e, ADD_TEMP_EFFECT, 0);
    answer(e, 0x0080_3e80, 0);
    answer(e, 0x0081_b8e0, 0);
    answer(e, 0x0047_0470, 0);
    answer(e, 0x0047_02f0, 0);
    e.register(ALLOCATE_HIT, |e, a| ret(e.mem.alloc(a[0])));
    // The made hit effects answer the slots the loads call on them.
    for ctor in [HIT5_CTOR, HIT6_CTOR] {
        e.register(ctor, |e, _| {
            ret(object(e, &[(0xd8, LOAD_D8), (0xb0, LOAD_OV2_B0)]))
        });
    }
    e.register_double(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(NODE_INIT, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(LIST_INSERT_FRONT, |_, _| ret(0));
    answer(e, HIT_SET_EFFECT, 0);
    answer(e, MESSAGE, 0);
    answer(e, SAVE_WARNING, 0);
    let form = object(e, &[(0x130, NAME_130)]);
    e.mem.set_u32(FORM, form);
    answer(e, FORM_LOOKUP, form);
    let made = object(e, &[]);
    // GetMagicCasterByNumericID is native now: the form lookup answers nothing.
    answer(e, FORM_LOOKUP, 0);
    answer(e, TARGET_BY_ID, made);
    answer(e, ITEM_BY_ID, made);
    answer(e, NAME_130, 0x7777);

    for target in [
        KIND_9C,
        SAVE_14,
        SAVE_18,
        SAVE_D4,
        SIZE_10,
        LOAD_D8,
        LOAD_DC,
        LOAD_E0,
        INIT_B8,
        FINISH_BC,
        LOAD_OV2_1C,
        LOAD_OV2_20,
        LOAD_OV2_B0,
    ] {
        answer(e, target, 0);
    }
    answer(e, SIZE_10, 6);
}

/// The save or load stub `a` (this, address, size): copies `size` bytes between the address
/// and the buffer at the save-load object's position, moving it on.
fn write_bytes(e: &mut Engine, a: &[u32], size: u32) -> Ret {
    let game = a[0];
    let at = e.mem.u32(game + POSITION);
    for k in 0..size {
        let byte = e.mem.u8(a[1] + k);
        e.mem.set_u8(at + k, byte);
    }
    e.mem.set_u32(game + POSITION, at + size);
    ret(0)
}

fn read_bytes(e: &mut Engine, a: &[u32], size: u32) -> Ret {
    let game = a[0];
    let at = e.mem.u32(game + POSITION);
    for k in 0..size {
        let byte = e.mem.u8(at + k);
        e.mem.set_u8(a[1] + k, byte);
    }
    e.mem.set_u32(game + POSITION, at + size);
    ret(0)
}

/// A form id writer (`a`: this, id, word): four bytes from the id word.
fn write_words(e: &mut Engine, a: &[u32], words: u32) -> Ret {
    let game = a[0];
    let at = e.mem.u32(game + POSITION);
    for k in 0..words {
        let word = e.mem.u32(a[1] + 4 * k);
        e.mem.set_u32(at + 4 * k, word);
    }
    e.mem.set_u32(game + POSITION, at + 4 * words);
    ret(0)
}

/// A `BSSimpleList` whose head node is at the returned address, holding `items`.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    if items.is_empty() {
        return head;
    }
    let mut node = head;
    for (k, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if k + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        } else {
            e.mem.set_u32(node + 4, 0);
        }
    }
    head
}

/// A hit effect: an object whose vtable has `slots`.
fn hit_effect(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    object(e, slots)
}

// ---- GetSaveSize ----

#[test]
fn get_save_size_counts_the_hit_effects() {
    Diff::new(entry!(
        0x0080_4f80,
        effect::active_effect_get_save_size(Ptr<effect::ActiveEffect>, u32) -> u16
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let version = [0x29u8, 0x2a, 0x41, 0x48][c.word(0) as usize];
        save_world(e, version, false);
        let this = effect(e);
        let hits = if c.word(1) != 0 {
            let first = hit_effect(e, &[(0x9c, KIND_9C), (0xd0, SIZE_10)]);
            let second = hit_effect(e, &[(0x9c, KIND_9C), (0xd0, SIZE_10)]);
            list(e, &[first, second])
        } else {
            list(e, &[])
        };
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        vec![this.addr(), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---- SaveGame and LoadGame (the save-load object's forms) ----

/// A hit-effect list of `count` effects, each answering a kind and a save slot.
fn hit_list(e: &mut Engine, count: u32) -> u32 {
    let mut items = Vec::new();
    for _ in 0..count {
        items.push(hit_effect(
            e,
            &[(0x9c, KIND_9C), (0xd4, SAVE_D4), (0xa8, SAVE_18)],
        ));
    }
    list(e, &items)
}

#[test]
fn save_game_writes_the_effect_and_its_hit_effects() {
    Diff::new(entry!(
        0x0080_50d0,
        effect::active_effect_save_game(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let version = [0x29u8, 0x2a, 0x41, 0x48][c.word(0) as usize];
        save_world(e, version, false);
        let this = effect(e);
        let caster = e.mem.alloc(0x100);
        let caster_vt = e.mem.alloc(0x200);
        e.mem.set_u32(caster, caster_vt);
        e.mem.set_u32(caster_vt + 0x2c, NULL_SLOT);
        e.set(this, effect::ActiveEffect::pCaster, caster);
        e.set(this, effect::ActiveEffect::pTarget, 0x222);
        e.set(this, effect::ActiveEffect::pSource, 0x333);
        e.set(this, effect::ActiveEffect::iFlags, 0x101);
        let hits = hit_list(e, c.word(1));
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_reads_the_effect_and_its_hit_effects() {
    Diff::new(entry!(
        0x0080_5330,
        effect::active_effect_load_game(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let version = [0x29u8, 0x2a, 0x41, 0x48][c.word(0) as usize];
        save_world(e, version, false);
        for k in 0..0x80u32 {
            e.mem
                .set_u8(BUFFER + k, (k as u8).wrapping_mul(37).wrapping_add(11));
        }
        // The count byte comes after the 8 fields (0x11) and three ids (0xc): +0x1d.
        e.mem.set_u8(BUFFER + 0x1d, c.word(1) as u8);
        // The kind of the first hit effect, just after it.
        let kinds = [0u8, 5, 6];
        e.mem.set_u8(BUFFER + 0x1e, kinds[c.word(2) as usize]);
        // A flag byte after the hits (version 0x41 or 0x2a with a count byte).
        e.mem.set_u8(BUFFER + 0x28, 1);
        vec![this_of(e), 0]
    })
    .run()
    .assert_same();
}

fn this_of(e: &mut Engine) -> u32 {
    effect(e).addr()
}

#[test]
fn init_load_game_turns_ids_into_objects() {
    Diff::new(entry!(
        0x0080_5670,
        effect::active_effect_init_load_game(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let selector = c.word(0);
        save_world(e, 0x2a, false);
        let this = effect(e);
        e.set(
            this,
            effect::ActiveEffect::pCaster,
            if selector & 1 != 0 { 0x111 } else { 0 },
        );
        e.set(
            this,
            effect::ActiveEffect::pTarget,
            if selector & 2 != 0 { 0x222 } else { 0 },
        );
        e.set(this, effect::ActiveEffect::pSource, 0x333);
        let item = hit_effect(e, &[(0xdc, LOAD_DC)]);
        let hits = if c.word(1) != 0 {
            list(e, &[item])
        } else {
            list(e, &[])
        };
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_adds_temp_effects_and_restarts_the_sound() {
    Diff::new(entry!(
        0x0080_5760,
        effect::active_effect_finish_init_load_game(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let version = if c.word(0) != 0 { 0x2a } else { 0x29 };
        save_world(e, version, false);
        let this = effect(e);
        let item = hit_effect(e, &[(0xe0, LOAD_E0)]);
        let hits = if c.word(1) != 0 {
            list(e, &[item])
        } else {
            list(e, &[])
        };
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        answer(e, SOUND_POINTER, 0x5300);
        answer(e, SOUND_OBJECT, 0);
        let hit_flag = c.word(1);
        e.register_double(SETTING_FLAG, move |_, a| {
            ret(u32::from(a[1] == 0x400 && hit_flag != 0))
        });
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

// ---- SaveActiveEffect and LoadActiveEffect ----

#[test]
fn one_effect_size_counts_its_own() {
    Diff::new(entry!(
        0x0080_5810,
        effect::fn_00805810(Ptr<effect::ActiveEffect>, u32) -> u16
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
    .setup(|e, c| {
        let version = if c.word(0) != 0 { 0x2a } else { 0x29 };
        save_world(e, version, false);
        let this = effect(e);
        let vtable = e.mem.alloc(0x240);
        e.mem.set_u32(this.addr(), vtable);
        e.mem.set_u32(vtable + 0x10, SIZE_10);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn save_active_effect_writes_its_size_id_and_index() {
    Diff::new(entry!(
        0x0080_5880,
        effect::active_effect_save_active_effect(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
    .setup(|e, c| {
        let version = if c.word(0) != 0 { 0x2a } else { 0x29 };
        save_world(e, version, false);
        let this = effect(e);
        let vtable = e.mem.alloc(0x240);
        e.mem.set_u32(this.addr(), vtable);
        e.mem.set_u32(vtable + 0x10, SIZE_10);
        e.mem.set_u32(vtable + 0x18, SAVE_18);
        e.set(this, effect::ActiveEffect::pSpell, 0x444);
        e.set(this, effect::ActiveEffect::pEffect, 0x555);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn load_active_effect_makes_it_or_skips_it() {
    Diff::new(entry!(
        0x0080_5920,
        effect::active_effect_load_active_effect(u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, if c.word(0) != 0 { 0x2a } else { 0x29 }, false);
        // The bytes the save wrote: an id and an index, read through LoadNumericID and a byte.
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + POSITION, BUFFER);
        e.mem.set_u32(BUFFER + 4, 0x1234);
        e.mem.set_u8(BUFFER + 8, 2);
        // Whether the spell and its item are found.
        let found = c.word(0);
        e.register_double(ITEM_BY_ID, move |_, _| {
            ret(if found != 0 { FORM + 0x30 } else { 0 })
        });
        vec![0]
    })
    .run()
    .assert_same();
}

// ---- The effect list save and load ----

#[test]
fn list_size_counts_the_effects() {
    Diff::new(entry!(
        0x0080_5a00,
        effect::fn_00805a00(u32, u32) -> u16
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, c.word(0) & 1 != 0);
        e.mem.set_u8(SETTING_VALUE, u8::from(c.word(0) & 2 != 0));
        e.mem.set_u32(
            e.mem.u32(SAVE_LOAD_GAME) + SAVING_RECORD,
            if c.word(1) != 0 { RECORD } else { 0 },
        );
        let item = hit_effect(e, &[(0x10, SIZE_10)]);
        let items: &[u32] = if c.word(1) != 0 { &[item] } else { &[] };
        let effects = list(e, items);
        e.register_double(SOUND_OBJECT, |e, a| ret(e.mem.u32(a[0] + SAVING_RECORD)));
        vec![effects, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn save_effect_list_writes_a_block_and_a_count() {
    Diff::new(entry!(0x0080_5b40, effect::fn_00805b40(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            save_world(e, 0x2a, c.word(0) & 1 != 0);
            e.mem.set_u8(SETTING_VALUE, u8::from(c.word(0) & 2 != 0));
            let item = hit_effect(e, &[(0x10, SIZE_10), (0x18, SAVE_18)]);
            let items: &[u32] = if c.word(1) != 0 { &[item] } else { &[] };
            let effects = list(e, items);
            vec![effects, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn load_effect_list_reverts_then_inserts() {
    Diff::new(entry!(0x0080_5d40, effect::fn_00805d40(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let blocks = c.word(0) != 0;
            save_world(e, 0x2a, blocks);
            let old = hit_effect(e, &[(0, SAVE_14)]);
            let head = list(e, &[old]);
            let game = e.mem.u32(SAVE_LOAD_GAME);
            if blocks {
                e.mem.set_u32(BUFFER, 0x424c_4f4b);
                e.mem
                    .set_u16(BUFFER + 4, if c.word(1) != 0 { 4 } else { 5 });
                e.mem.set_u16(BUFFER + 6, 0);
                e.mem.set_u32(game + POSITION, BUFFER);
            } else {
                e.mem.set_u16(BUFFER, 0);
                e.mem.set_u32(game + POSITION, BUFFER);
            }
            answer(e, 0x0047_0470, 0);
            answer(e, RT_CAST, 0);
            vec![head, 0]
        })
        .run()
        .assert_same();
}

// ---- The list walkers ----

#[test]
fn walk_effects_calls_slot_28() {
    Diff::new(entry!(0x0080_60e0, effect::fn_008060e0(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, c| {
            save_world(e, 0x2a, false);
            answer(e, 0x0300_1200, 0);
            let item = hit_effect(e, &[(0x28, 0x0300_1200)]);
            let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
            vec![list(e, items), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn walk_effects_calls_slot_34() {
    Diff::new(entry!(0x0080_61b0, effect::fn_008061b0(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, c| {
            save_world(e, 0x2a, false);
            answer(e, 0x0300_1204, 0);
            let item = hit_effect(e, &[(0x34, 0x0300_1204)]);
            let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
            vec![list(e, items), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_list_effects_also_touch_the_actor_object() {
    Diff::new(entry!(0x0080_6130, effect::fn_00806130(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            save_world(e, 0x2a, false);
            answer(e, 0x0300_1208, 0);
            let item = hit_effect(e, &[(0x2c, 0x0300_1208)]);
            let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
            let actor = e.mem.alloc(0x100);
            let watched = object(e, &[(0x580, 0x0300_120c)]);
            e.mem
                .set_u32(actor + 0x68, if c.word(1) != 0 { watched } else { 0 });
            answer(e, 0x0300_120c, 0);
            vec![list(e, items), actor]
        })
        .run()
        .assert_same();
}

// ---- The save buffer forms ----

#[test]
fn save_game_buffer_writes_the_effect_and_hit_effects() {
    Diff::new(entry!(
        0x0080_6230,
        effect::active_effect_save_game_ov2(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let this = effect(e);
        let hit = hit_effect(e, &[(0x9c, KIND_9C), (0xa8, SAVE_18)]);
        let hits = if c.word(0) != 0 {
            list(e, &[hit])
        } else {
            list(e, &[])
        };
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        vec![this.addr(), e.mem.u32(SAVE_LOAD_GAME)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_buffer_reads_the_effect_and_hit_effects() {
    Diff::new(entry!(
        0x0080_6420,
        effect::active_effect_load_game_ov2(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let this = effect(e);
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + POSITION, BUFFER);
        for k in 0..0x60u32 {
            e.mem
                .set_u8(BUFFER + k, (k as u8).wrapping_mul(53).wrapping_add(7));
        }
        // The variable-sized count (after the 0x15 bytes of fields, three ids and the
        // source id: +0x25), then the kind of the first hit effect.
        let count = c.word(0);
        e.mem.set_u32(BUFFER + 0x25, count);
        let kinds = [0u8, 5, 6];
        e.mem.set_u8(BUFFER + 0x29, kinds[c.word(0) as usize % 3]);
        vec![this.addr(), game]
    })
    .run()
    .assert_same();
}

#[test]
fn init_load_game_buffer_turns_ids_into_objects() {
    Diff::new(entry!(
        0x0080_66d0,
        effect::active_effect_init_load_game_ov2(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let selector = c.word(0);
        save_world(e, 0x2a, false);
        let this = effect(e);
        e.set(
            this,
            effect::ActiveEffect::pCaster,
            if selector & 1 != 0 { 1 } else { 0 },
        );
        e.set(
            this,
            effect::ActiveEffect::pTarget,
            if selector & 2 != 0 { 2 } else { 0 },
        );
        e.set(
            this,
            effect::ActiveEffect::pDisplacementSpell,
            if selector & 4 != 0 { 3 } else { 0 },
        );
        let hit = hit_effect(e, &[(0xb8, INIT_B8)]);
        let hits = list(e, &[hit]);
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_load_game_runs_the_hit_effects() {
    Diff::new(entry!(
        0x0080_67b0,
        effect::active_effect_finish_load_game(Ptr<effect::ActiveEffect>, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let this = effect(e);
        let hit = hit_effect(e, &[(0xbc, FINISH_BC)]);
        let hits = if c.word(0) != 0 {
            list(e, &[hit])
        } else {
            list(e, &[])
        };
        e.set(this, effect::ActiveEffect::pHitEffects, hits);
        answer(e, SOUND_POINTER, 0x5300);
        answer(e, SOUND_OBJECT, 0);
        answer(e, SETTING_FLAG, 0);
        vec![this.addr(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn save_one_effect_of_a_list() {
    Diff::new(entry!(
        0x0080_6840,
        effect::fn_00806840(u32, Ptr<effect::ActiveEffect>)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + 0xc, BUFFER);
        e.register(SAVE_14, |e, a| {
            let at = e.mem.u32(a[0] + 0xc);
            e.mem.set_u32(a[0] + 0xc, at + 4);
            ret(0)
        });
        let this = effect(e);
        let vtable = e.mem.alloc(0x240);
        e.mem.set_u32(vtable + 0x14, SAVE_14);
        e.mem.set_u32(this.addr(), vtable);
        let spell = object(e, &[]);
        e.set(
            this,
            effect::ActiveEffect::pSpell,
            if c.word(0) != 0 { spell } else { 0 },
        );
        let item = object(e, &[]);
        e.set(this, effect::ActiveEffect::pEffect, item);
        vec![game, this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn load_one_effect_of_a_list() {
    Diff::new(entry!(
        0x0080_6910,
        effect::active_effect_load_active_effect_ov2(u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + POSITION, BUFFER);
        e.mem.set_u32(BUFFER, 0x1234);
        e.mem.set_u8(BUFFER + 4, 2);
        e.mem.set_u32(BUFFER + 8, 0x0f00);
        e.mem.set_u32(BUFFER + 12, 0x20);
        // The archetype getter is native now: the setting it reads holds the word.
        let matching = c.word(0);
        let setting = e.mem.alloc(0x100);
        e.mem
            .set_u32(setting + 0x98, if matching != 0 { 0x0f00 } else { 0x0e00 });
        e.register_double(SETTING_GETTER, move |_, _| ret(setting));
        vec![game]
    })
    .run()
    .assert_same();
}

#[test]
fn save_effect_list_buffer_writes_each_effect() {
    Diff::new(entry!(
        0x0080_6a10,
        effect::active_effect_save_active_effect_list(u32, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + 0xc, BUFFER);
        e.register(SAVE_14, |e, a| {
            let at = e.mem.u32(a[0] + 0xc);
            e.mem.set_u32(a[0] + 0xc, at + 4);
            ret(0)
        });
        let first = hit_effect(e, &[(0x14, SAVE_14)]);
        let items: &[u32] = if c.word(0) != 0 { &[first] } else { &[] };
        let effects = list(e, items);
        vec![game, effects]
    })
    .run()
    .assert_same();
}

#[test]
fn load_effect_list_buffer_reverts_then_loads() {
    Diff::new(entry!(
        0x0080_6a90,
        effect::active_effect_load_active_effect_list(u32, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        let game = e.mem.u32(SAVE_LOAD_GAME);
        e.mem.set_u32(game + POSITION, BUFFER);
        let count = c.word(0);
        e.mem.set_u32(BUFFER, count);
        // For the one effect: its spell id, index, setting word and size.
        e.mem.set_u32(BUFFER + 4, 0x1234);
        e.mem.set_u8(BUFFER + 8, 2);
        e.mem.set_u32(BUFFER + 12, 0x0f00);
        e.mem.set_u32(BUFFER + 16, 0x20);
        answer(e, 0x0047_0470, 0);
        let old = hit_effect(e, &[(0x30, SAVE_18), (0, SAVE_14)]);
        vec![game, list(e, &[old])]
    })
    .run()
    .assert_same();
}

// ---- The remaining walkers ----

#[test]
fn walk_items_runs_their_slots() {
    Diff::new(entry!(0x0080_6b00, effect::fn_00806b00(u32, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
        .setup(|e, c| {
            save_world(e, 0x2a, false);
            answer(e, 0x0300_1210, 0);
            let item = hit_effect(e, &[(0x24, 0x0300_1210)]);
            let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
            vec![0, list(e, items)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_load_list_runs_their_slots() {
    Diff::new(entry!(
        0x0080_6b50,
        effect::active_effect_finish_load_active_effect_list(u32, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        answer(e, 0x0300_1214, 0);
        let item = hit_effect(e, &[(0x40, 0x0300_1214)]);
        let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
        vec![0, list(e, items)]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_list_destroys_the_effects() {
    Diff::new(entry!(
        0x0080_6ba0,
        effect::active_effect_revert_active_effect_list(u32, u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0])])
    .setup(|e, c| {
        save_world(e, 0x2a, false);
        answer(e, 0x0300_1218, 0);
        answer(e, 0x0300_121c, 0);
        let item = hit_effect(e, &[(0x30, 0x0300_1218), (0, 0x0300_121c)]);
        let items: &[u32] = if c.word(0) != 0 { &[item] } else { &[] };
        answer(e, 0x0047_0470, 0);
        vec![0, list(e, items)]
    })
    .run()
    .assert_same();
}

#[test]
fn start_sound_plays_through_the_actor_or_the_reference() {
    Diff::new(entry!(
        0x0080_4cd0,
        effect::fn_00804cd0(Ptr<effect::ActiveEffect>)
    ))
    .family_with_doubles(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let selector = c.word(0);
        save_world(e, 0x2a, false);
        let this = effect(e);
        // The sound id: the setting's object has a word +0xc, or the getter answers 0.
        let owner = object(e, &[(0x18, OWNER_KIND)]);
        e.set(this, effect::ActiveEffect::pSpell, owner);
        answer(e, OWNER_KIND, 4 * (selector & 1));
        let setting = object(e, &[]);
        e.mem.set_u32(setting + 0xc, 0x77);
        answer(e, SOUND_POINTER, setting);
        let sound_object = object(e, &[]);
        e.mem.set_u32(sound_object + 0xc, 0x77);
        e.register_double(SOUND_OBJECT, move |_, _| {
            ret(if selector & 2 != 0 { sound_object } else { 0 })
        });
        let target_object = object(e, &[(4, TARGET_REFERENCE)]);
        answer(e, EFFECT_TARGET, target_object);
        let reference = object(e, &[(0x1f4, REFERENCE_POSITION)]);
        answer(e, TARGET_REFERENCE, reference);
        let position = e.mem.alloc(12);
        e.mem.set_f32(position, 1.0);
        e.mem.set_f32(position + 4, 2.0);
        e.mem.set_u32(position + 8, 0x7f80_0001);
        answer(e, REFERENCE_POSITION, position);
        answer(e, SOUND_INIT, 0);
        answer(
            e,
            TARGET_AS_ACTOR,
            if selector & 4 != 0 { 0x6000 } else { 0 },
        );
        e.register_double(SETTING_FLAG, move |_, _| ret(u32::from(selector & 8 != 0)));
        let filled = e.mem.alloc(8);
        e.mem.set_u32(filled + 4, 0x99);
        answer(e, FILL, filled);
        e.register_double(WORD_FN, move |_, _| ret(u32::from(selector & 16 != 0)));
        answer(e, ACTOR_SOUND, 0x8888);
        answer(e, SOUND_ASSIGN, 0);
        answer(e, SOUND_DESTROY, 0);
        answer(e, AUDIO_Q_INSTANCE, 0x5800);
        answer(e, AUDIO_HANDLE, 0);
        answer(e, SOUND_SET_POSITION, 0);
        answer(e, SOUND_PLAY, 0);
        answer(e, SOUND_IS_VALID, u32::from(selector & 32 != 0));
        answer(e, SOUND_STOP, 0);
        answer(e, SOUND_RELEASE, 0);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

mod base {
    //! `ActiveEffect`'s constructor, flag setter, destructor body and scalar deleting destructor
    //! (`magic::active_effect_base`) against their translations.
    //!
    //! The world is the effect's 0x48-byte block with a spell whose vtable answers its slot 0x18,
    //! an effect item (its magnitude, duration and list stand-ins), a hit-effect list and a valid
    //! sound handle. The list helper functions are the leaves family's, so it is named.

    use super::ret;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::magic::active_effect_base::ActiveEffect;
    use engine_typed::magic::{self, active_effect_base};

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
            active_effect_base::construct(Ptr<ActiveEffect>, u32, u32, u32) -> Ptr<ActiveEffect>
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
            active_effect_base::set_flags(Ptr<ActiveEffect>, u32)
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
            active_effect_base::destruct(Ptr<ActiveEffect>)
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
            active_effect_base::delete_effect(Ptr<ActiveEffect>, u32) -> Ptr<ActiveEffect>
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
}
