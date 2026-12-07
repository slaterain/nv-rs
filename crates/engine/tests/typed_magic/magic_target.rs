//! The magic targets (`magic::magic_target`): each test builds an actor in guest memory (its process,
//! base form, magic caster and magic target), the target's list of active effects (8-byte nodes, with
//! null effects and an empty last node where a variant has them), their spells, alchemy items, effect
//! items and settings, and compares the native functions with their translations.
//!
//! What stands in: the objects' virtual functions, the active effect's update and dispel (which set
//! the bytes the walks read), the comparison of two effect items, the cast (by the objects' vtables),
//! the allocator, the format, the HUD message, the entry point, the random number, the misc stat, the
//! form lookups, the image space modifiers and the task queue. The getters, the list's removal, the
//! queue of dispels and the rest of `MagicTarget` run as the game's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, magic_target as target};
use engine_typed::{
    ai, ai_queries, animation, dispatch, extra_data, game_update, interface, multibound, process,
    scene,
};

/// The test's own words: what the stand-ins answer and do.
const CONFIG: u32 = 0x0300_0000;
const EFFECT_LIST: u32 = CONFIG;
const IS_ACTOR: u32 = CONFIG + 4;
const STATS_OBJECT: u32 = CONFIG + 8;
/// What the cast to an alchemy item does from its second time on ([`cast`]), and how often it ran.
const CAST_CHANGE: u32 = CONFIG + 0xc;
const CASTS: u32 = CONFIG + 0x10;
/// The answers of the player's slot asked with 0x48 and of the actor's slot 0x360.
const PLAYER_VALUE: u32 = CONFIG + 0x14;
const ACTOR_360: u32 = CONFIG + 0x18;
/// The random number, the bits the entry point stores as the chance (0 keeps it), and the form the
/// lookups answer.
const ROLL: u32 = CONFIG + 0x1c;
const ENTRY_POINT: u32 = CONFIG + 0x20;
const FOUND_FORM: u32 = CONFIG + 0x24;
/// The dispel an effect's update asks for: the spell (0 for none).
const DISPEL_DURING_UPDATE: u32 = CONFIG + 0x28;

/// The vtables, and the functions in their slots, past `.text`.
const TARGET_VTABLE: u32 = 0x0301_0000;
const SPELL_VTABLE: u32 = 0x0301_1000;
const ALCHEMY_VTABLE: u32 = 0x0301_2000;
const EFFECT_VTABLE: u32 = 0x0301_3000;
const ACTOR_VTABLE: u32 = 0x0301_4000;
const CASTER_VTABLE: u32 = 0x0301_5000;
const PLAYER_VALUES_VTABLE: u32 = 0x0301_6000;
const TARGET_FN: u32 = 0x00ff_2000;
const SPELL_TYPE_FN: u32 = 0x00ff_2100;
const EFFECT_DELETE_FN: u32 = 0x00ff_2104;
const ACTOR_360_FN: u32 = 0x00ff_2108;
const ACTOR_3E4_FN: u32 = 0x00ff_210c;
const CASTER_CAST_FN: u32 = 0x00ff_2110;
const PLAYER_VALUE_FN: u32 = 0x00ff_2114;
/// The first word of an image space modifier, which the cast checks.
const MODIFIER_MARK: u32 = 0x1a5e_0001;

/// The exe's words the code reads.
const PLAYER: u32 = 0x011d_ea3c;
const USAGE_MONITOR: u32 = 0x011c_33f4;
const TASK_SETTING: u32 = 0x011c_3ea4;
const TASKS_ENABLED: u32 = 0x011d_fa19;
const TASK_QUEUE: u32 = 0x011d_f1a8;
const ADDICTION_USAGE: u32 = 0x011d_1878;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// The message settings, whose text is the word at +4.
const MESSAGES: [u32; 3] = [0x011d_1fc8, 0x011d_3c04, 0x011d_4cf0];

/// The `MagicTarget` functions the translations reach as plain Rust functions.
const PLAIN: &[u32] = &[
    0x0082_2b40,
    0x0082_2b90,
    0x0082_2c30,
    0x0082_4080,
    0x0082_40a0,
    0x0082_40f0,
    0x0082_4290,
    0x0082_4370,
    0x0082_4570,
    0x0082_4df0,
    0x0082_5610,
];

/// An active effect's offsets: elapsed seconds, spell, effect item, the active, started and done
/// bytes, flags, magnitude, duration, target, caster, spell type, source, displacement spell; past
/// it, what the update does ([`world`]) and how often it was dispelled.
const ELAPSED: u32 = 0x04;
const SPELL: u32 = 0x08;
const ITEM: u32 = 0x0c;
const ACTIVE: u32 = 0x10;
const STARTED: u32 = 0x11;
const DONE: u32 = 0x13;
const FLAGS: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const DURATION: u32 = 0x20;
const TARGET: u32 = 0x24;
const CASTER: u32 = 0x28;
const KIND: u32 = 0x2c;
const SOURCE: u32 = 0x3c;
const DISPLACEMENT: u32 = 0x44;
const ON_UPDATE: u32 = 0x50;
const DISPELS: u32 = 0x54;
const MARKED: u32 = 0x8000_0000;
/// A magic item's test word: its spell type.
const SPELL_TYPE: u32 = 0x2c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A block holding `words`.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    for k in 0..size / 4 {
        let word = words.get(k as usize).copied().unwrap_or(0);
        e.mem.set_u32(at + 4 * k, word);
    }
    at
}

/// The cast: an alchemy item's magic item (by its vtable) to the alchemy item 0x30 before it, an
/// actor to itself, a marked form to an image space modifier. From the second cast to an alchemy item
/// on, [`CAST_CHANGE`] 1 answers 0, and 2 changes the item's word at +0xa0.
fn cast(e: &mut Engine, a: &[u32]) -> Ret {
    let object = a[0];
    if object == 0 {
        return ret(0);
    }
    let first = e.mem.u32(object);
    match a[3] {
        0x0118_30cc => {
            if first != ALCHEMY_VTABLE {
                return ret(0);
            }
            let casts = e.mem.u32(CASTS) + 1;
            e.mem.set_u32(CASTS, casts);
            match e.mem.u32(CAST_CHANGE) {
                1 if casts > 1 => return ret(0),
                2 if casts > 1 => e.mem.set_u32(object + 0x70, 0xc),
                _ => {}
            }
            ret(object - 0x30)
        }
        0x0118_46d4 if first == ACTOR_VTABLE => ret(object),
        0x0118_62b8 if first == MODIFIER_MARK => ret(object),
        _ => ret(0),
    }
}

/// The exe's pages and words, the vtables and the stand-ins.
fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x011c_3000,
        0x011d_1000,
        0x011d_3000,
        0x011d_4000,
        0x011d_e000,
        0x011d_f000,
        CONFIG,
        TARGET_VTABLE,
        SPELL_VTABLE,
        ALCHEMY_VTABLE,
        EFFECT_VTABLE,
        ACTOR_VTABLE,
        CASTER_VTABLE,
        PLAYER_VALUES_VTABLE,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_f64(HUNDRED_DOUBLE, 100.0);
    e.mem.set_f32(MESSAGE_SECONDS, 2.0);
    for (k, setting) in MESSAGES.iter().enumerate() {
        e.mem.set_u32(setting + 4, 0x7e47_0000 + k as u32);
    }
    // The vtables.
    for slot in [0x04, 0x08, 0x0c, 0x18] {
        e.mem.set_u32(TARGET_VTABLE + slot, TARGET_FN + slot);
    }
    e.mem.set_u32(SPELL_VTABLE + 0x18, SPELL_TYPE_FN);
    e.mem.set_u32(ALCHEMY_VTABLE + 0x18, SPELL_TYPE_FN);
    e.mem.set_u32(EFFECT_VTABLE, EFFECT_DELETE_FN);
    e.mem.set_u32(ACTOR_VTABLE + 0x360, ACTOR_360_FN);
    e.mem.set_u32(ACTOR_VTABLE + 0x3e4, ACTOR_3E4_FN);
    e.mem.set_u32(CASTER_VTABLE + 4, CASTER_CAST_FN);
    e.mem.set_u32(PLAYER_VALUES_VTABLE + 8, PLAYER_VALUE_FN);
    e.register(TARGET_FN + 0x04, |e, _| ret(e.mem.u32(STATS_OBJECT)));
    e.register(TARGET_FN + 0x08, |e, _| ret(e.mem.u32(EFFECT_LIST)));
    // A `bool` in `AL`, with the rest of `EAX` set.
    e.register(TARGET_FN + 0x0c, |e, _| {
        ret(0x5a5a_5a00 | e.mem.u32(IS_ACTOR))
    });
    e.register(TARGET_FN + 0x18, |_, _| ret(0));
    e.register(SPELL_TYPE_FN, |e, a| ret(e.mem.u32(a[0] + SPELL_TYPE)));
    e.register(EFFECT_DELETE_FN, |e, a| {
        e.mem.set_u32(a[0], 0xdead_0000 | a[1]);
        ret(a[0])
    });
    e.register(ACTOR_360_FN, |e, _| ret(0x5a5a_5a00 | e.mem.u32(ACTOR_360)));
    // Takes the spell off the list of the actor's base form.
    e.register(ACTOR_3E4_FN, |e, a| {
        let list = e.mem.u32(a[0] + 0x20) + 0x80;
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), a[1]);
            e.call(0x0090_5330, &args![list, slot]);
        });
        ret(1)
    });
    e.register(CASTER_CAST_FN, |_, _| ret(0));
    e.register(PLAYER_VALUE_FN, |e, _| ret(e.mem.u32(PLAYER_VALUE)));
    e.register(0x00ec_43fb, cast);
    // The memory manager's allocation and `operator delete`.
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0040_1030, |_, _| ret(0));
    // The active effect's update: the seconds kept as elapsed, then done (bit 0), marked for removal
    // (bit 1) or a dispel asked of its target (bit 2).
    e.register(0x0080_4560, |e, a| {
        let effect = a[0];
        e.mem.set_u32(effect + ELAPSED, a[1]);
        let does = e.mem.u32(effect + ON_UPDATE);
        if does & 1 != 0 {
            e.mem.set_u8(effect + DONE, 1);
        }
        if does & 2 != 0 {
            let flags = e.mem.u32(effect + FLAGS);
            e.mem.set_u32(effect + FLAGS, flags | MARKED);
        }
        if does & 4 != 0 {
            let spell = e.mem.u32(DISPEL_DURING_UPDATE);
            let target = e.mem.u32(effect + TARGET);
            e.call(0x0082_4400, &args![target, spell, 0u32, 0u32]);
        }
        ret(0)
    });
    e.register(0x0080_4210, |e, a| {
        e.mem.set_u8(a[0] + DONE, 1);
        let n = e.mem.u32(a[0] + DISPELS);
        e.mem.set_u32(a[0] + DISPELS, n + 1 + 0x100 * (a[1] & 0xff));
        ret(0)
    });
    e.register(0x0080_43f0, |_, _| ret(0));
    // Two effect items differ when their first words do.
    e.register(0x0040_42a0, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    // The format writes its words, so that the message shows which text and name it was.
    e.register(0x0040_6d00, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        e.mem.set_u32(a[0] + 4, a[3]);
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(1)
    });
    e.register(0x0070_52f0, |_, _| ret(1));
    e.register(0x005e_58f0, |e, a| {
        let bits = e.mem.u32(ENTRY_POINT);
        if bits != 0 {
            e.mem.set_u32(a[2], bits);
        }
        ret(0)
    });
    e.register(0x0048_7f50, |e, _| ret(e.mem.u32(ROLL)));
    e.register(0x004d_5c60, |_, _| ret(0));
    e.register(0x0058_db10, |e, _| ret(e.mem.u32(FOUND_FORM)));
    e.register(0x0048_39c0, |e, _| ret(e.mem.u32(FOUND_FORM)));
    e.register(0x0052_99a0, |_, _| ret(0));
    e.register(0x0052_9ae0, |_, _| ret(0));
    e.register(0x0087_b890, |_, _| ret(0));
}

/// An actor with a process and a base form; its magic target.
fn actor(e: &mut Engine) -> u32 {
    let actor = block(e, 0x200, &[ACTOR_VTABLE]);
    let base = block(e, 0x100, &[]);
    e.mem.set_u32(actor + 0x20, base);
    e.mem.set_u32(actor + 0x68, 0x0707_0707);
    e.mem.set_u32(actor + 0x88, CASTER_VTABLE);
    e.mem.set_u32(actor + 0x94, TARGET_VTABLE);
    e.mem.set_u32(actor + 0xa4, PLAYER_VALUES_VTABLE);
    e.mem.set_u32(IS_ACTOR, 1);
    e.mem.set_u32(STATS_OBJECT, actor);
    actor + 0x94
}

/// A list of `items` (0 for a null one between others), with an empty node after them when `tail`.
fn list(e: &mut Engine, items: &[u32], tail: bool) -> u32 {
    let first = block(e, 8, &[]);
    let mut node = first;
    for (k, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if tail || k + 1 < items.len() {
            let next = block(e, 8, &[]);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    first
}

/// A magic item of a spell type with a name, that is no alchemy item.
fn spell(e: &mut Engine, kind: u32) -> u32 {
    let spell = block(e, 0x40, &[SPELL_VTABLE, 0x4a3e_0000 | kind]);
    e.mem.set_u32(spell + 4, 0x4a3e_0000 | kind);
    e.mem.set_u32(spell + SPELL_TYPE, kind);
    spell
}

/// An alchemy item: its magic item at +0x30 (of type 7) and the word at +0xa0.
fn alchemy(e: &mut Engine, word_a0: u32) -> u32 {
    let item = block(e, 0xd8, &[]);
    e.mem.set_u32(item + 0x30, ALCHEMY_VTABLE);
    e.mem.set_u32(item + 0x34, 0x4a3e_a1c0);
    e.mem.set_u32(item + 0x30 + SPELL_TYPE, 7);
    e.mem.set_u32(item + 0xa0, word_a0);
    item
}

/// An effect item: its first word (what the comparison reads) and its setting of `flags`.
fn item(e: &mut Engine, word: u32, flags: u32) -> u32 {
    let setting = block(e, 0xb0, &[]);
    e.mem.set_u32(setting + 0x58, flags);
    block(e, 0x24, &[word, 0, 0, 0, 0, setting])
}

/// An active effect of a spell with an effect item: active, with the test's caster and source.
fn effect(e: &mut Engine, spell: u32, item: u32) -> u32 {
    let effect = block(e, 0x60, &[EFFECT_VTABLE]);
    e.mem.set_u32(effect + SPELL, spell);
    e.mem.set_u32(effect + ITEM, item);
    e.mem.set_u8(effect + ACTIVE, 1);
    e.mem.set_f32(effect + ELAPSED, 3.5);
    e.mem.set_f32(effect + DURATION, 30.0);
    e.mem.set_u32(effect + CASTER, CASTER_A);
    e.mem.set_u32(effect + SOURCE, 0x50_0001);
    effect
}

const CASTER_A: u32 = 0xca_0001;
const CASTER_B: u32 = 0xca_0002;

/// The list variants of [`matching_list`].
const MATCH_LISTS: &[u32] = &[0, 1, 2, 3, 4, 5];

/// The effects the searches by spell choose from, set as the target's list. Each kind fails one test
/// of the search: done, another spell, another caster, another source, another effect item. 0: no
/// list. 1: an empty one. 2: each of those, a null one, then two that match. 3: those that match
/// first. 4: none that matches. 5: one of another effect item and an empty node. Answers the effect given to the search.
fn matching_list(e: &mut Engine, spell_item: u32, variant: u32) -> u32 {
    let same = item(e, 1, 0);
    let different = item(e, 2, 0);
    let other_spell = spell(e, 3);
    let done = effect(e, spell_item, same);
    e.mem.set_u8(done + DONE, 1);
    let of_other_spell = effect(e, other_spell, same);
    let of_other_caster = effect(e, spell_item, same);
    e.mem.set_u32(of_other_caster + CASTER, CASTER_B);
    let of_other_source = effect(e, spell_item, same);
    e.mem.set_u32(of_other_source + SOURCE, 0x50_0002);
    let of_other_item = effect(e, spell_item, different);
    let first = effect(e, spell_item, same);
    let second = effect(e, spell_item, same);
    let fails = [done, of_other_spell, of_other_item];
    let head = match variant {
        0 => 0,
        1 => list(e, &[], false),
        2 => list(
            e,
            &[
                done,
                0,
                of_other_spell,
                of_other_caster,
                of_other_source,
                of_other_item,
                first,
                second,
            ],
            false,
        ),
        3 => list(
            e,
            &[first, second, of_other_item, 0, of_other_caster],
            false,
        ),
        4 => list(e, &fails, false),
        _ => list(e, &[of_other_item], true),
    };
    e.mem.set_u32(EFFECT_LIST, head);
    let like = item(e, 1, 0);
    let given = effect(e, spell_item, like);
    e.mem.set_f32(given + DURATION, 12.5);
    given
}

/// The families these functions reach.
trait TargetFamilies {
    fn target(self) -> Self;
}

impl TargetFamilies for Diff {
    fn target(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .family(&ai::AI)
            .family(&ai_queries::AI_QUERIES)
            .family(&animation::ANIMATION)
            .family(&dispatch::DISPATCH)
            .family(&extra_data::EXTRA_DATA)
            .family(&game_update::GAME_UPDATE)
            .family(&interface::INTERFACE)
            .family(&multibound::MULTIBOUND)
            .family(&process::PROCESS)
            .translation_calls_plainly(PLAIN)
    }
}

/// `GetUsageMonitorEffectMagnitude`: no spell, a spell without a usage monitor effect, and one with
/// it; the target without the spell, with only the monitor's effects (not enough), and with another
/// effect of the spell too, a null one and an empty last node; every kind of magnitude.
#[test]
fn magic_target_usage_monitor_magnitude() {
    Diff::new(entry!(
        0x0082_2eb0,
        target::usage_monitor_magnitude(Ptr<target::MagicTarget>, u32) -> f32
    ))
    .target()
    .inputs(&[
        Input::Of(&[2, 0, 1]),
        Input::Of(&[3, 0, 1, 2, 4]),
        Input::F32,
        Input::F32,
    ])
    .float_sweep(200)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 0);
        let plain = item(e, 1, 0);
        let monitor = item(e, 2, 0);
        let setting = e.mem.u32(monitor + 0x14);
        e.mem.set_u32(USAGE_MONITOR, setting);
        // The spell's effect list at +0xc: its first node at +0x10.
        e.mem.set_u32(s + 0x10, plain);
        if case.word(0) == 2 {
            let node = block(e, 8, &[monitor, 0]);
            e.mem.set_u32(s + 0x14, node);
        }
        let of_plain = effect(e, s, plain);
        e.mem.set_f32(of_plain + MAGNITUDE, 1000.0);
        let a = effect(e, s, monitor);
        e.mem.set_u32(a + MAGNITUDE, case.f32(2).to_bits());
        let b = effect(e, s, monitor);
        e.mem.set_u32(b + MAGNITUDE, case.f32(3).to_bits());
        let head = match case.word(1) {
            0 => 0,
            1 => list(e, &[], false),
            2 => list(e, &[a, b], false),
            3 => list(e, &[a, 0, of_plain, b], false),
            _ => list(e, &[of_plain, a, b], true),
        };
        e.mem.set_u32(EFFECT_LIST, head);
        vec![this, if case.word(0) == 0 { 0 } else { s }]
    })
    .run()
    .assert_same();
}

/// `UpdateTarget`'s walk: one effect's every state (marked already, its spell type, its setting's
/// flag 2, started, flag 0x80, a displacement spell, what its update does) alone, first, in the middle
/// or last in the list, beside a null effect and one that is removed as well.
#[test]
fn magic_target_update_walk() {
    Diff::new(entry!(
        0x0082_3c40,
        target::update_target(Ptr<target::MagicTarget>, f32)
    ))
    .target()
    // The setting's getter (`007df1d0`) reads it in place.
    .ignore_calls(&[0x0082_5c00])
    .inputs(&[
        // Where the effect is.
        Input::Of(&[0, 1, 2, 3]),
        // Marked for removal before.
        Input::Of(&[0, MARKED]),
        // The spell type: a lasting one or not.
        Input::Of(&[1, 4, 10, 3]),
        // The setting's flags, started.
        Input::Of(&[2, 0]),
        Input::Of(&[1, 0]),
        // The flag 0x80 and the displacement spell.
        Input::Of(&[0, 0x80]),
        Input::Of(&[0, 0x1234]),
        // Nothing, done, marked, a dispel.
        Input::Of(&[0, 1, 2, 4]),
    ])
    .max_cases(800)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, case.word(3));
        let fx = effect(e, s, its_item);
        e.mem.set_u32(fx + FLAGS, case.word(1) | case.word(5));
        e.mem.set_u32(fx + KIND, case.word(2));
        e.mem.set_u8(fx + STARTED, u8::from(case.word(4) != 0));
        e.mem.set_u32(fx + DISPLACEMENT, case.word(6));
        e.mem.set_u32(fx + ON_UPDATE, case.word(7));
        e.mem.set_u32(fx + TARGET, this);
        // Dispelled by the update when it asks: done during the next update.
        let other_spell = spell(e, 0);
        e.mem.set_u32(DISPEL_DURING_UPDATE, other_spell);
        let other_item = item(e, 2, 0);
        let removed = effect(e, other_spell, other_item);
        e.mem.set_u32(removed + FLAGS, MARKED);
        let stays = effect(e, other_spell, other_item);
        let head = match case.word(0) {
            0 => list(e, &[fx], false),
            1 => list(e, &[fx, removed, stays], false),
            2 => list(e, &[stays, 0, fx, removed], true),
            _ => list(e, &[removed, stays, fx], false),
        };
        e.mem.set_u32(EFFECT_LIST, head);
        vec![this, 0.25f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// `UpdateTarget` on a target that is no actor, an actor without a process and one with it; without a
/// list, with an empty one and with an effect; every kind of seconds.
#[test]
fn magic_target_update_gate() {
    Diff::new(entry!(
        0x0082_3c40,
        target::update_target(Ptr<target::MagicTarget>, f32)
    ))
    .target()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[2, 0, 1]),
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.mem.set_u32(IS_ACTOR, case.word(0));
        e.mem.set_u32(this - 0x94 + 0x68, case.word(1));
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let fx = effect(e, s, its_item);
        let head = match case.word(2) {
            0 => 0,
            1 => list(e, &[], false),
            _ => list(e, &[fx], false),
        };
        e.mem.set_u32(EFFECT_LIST, head);
        vec![this, case.f32(3).to_bits()]
    })
    .run()
    .assert_same();
}

/// `UpdateTarget`'s wear-off message for an effect that ends: whose it is, whether it was active, its
/// flag 0x200, the spell, whether it is the last one, whether a withdrawal runs and what the player's
/// slot answers then, the withdrawal effect and the image space modifier.
#[test]
fn magic_target_update_wear_off() {
    Diff::new(entry!(
        0x0082_3c40,
        target::update_target(Ptr<target::MagicTarget>, f32)
    ))
    .target()
    .inputs(&[
        // The player: the target's actor, another, none.
        Input::Of(&[0, 1, 2]),
        // Active, flag 0x200.
        Input::Of(&[1, 0]),
        Input::Of(&[0, 0x200]),
        // An alchemy item, a spell of type 7 that is none, a spell of another type.
        Input::Of(&[0, 1, 2]),
        // Another effect of the spell is left.
        Input::Of(&[0, 1]),
        // No withdrawal, one that runs, one of another spell.
        Input::Of(&[0, 1, 2]),
        // The player's value, the withdrawal effect, the default object.
        Input::Of(&[0, 1]),
        Input::Of(&[1, 0]),
        Input::Of(&[2, 1, 0]),
    ])
    .max_cases(800)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let player = match case.word(0) {
            0 => this - 0x94,
            1 => block(e, 0x200, &[ACTOR_VTABLE]),
            _ => 0,
        };
        e.mem.set_u32(PLAYER, player);
        let chem = alchemy(e, 0);
        e.mem.set_u32(chem + 0xc0, case.word(7) * 0x0abc);
        let s = match case.word(3) {
            0 => chem + 0x30,
            1 => spell(e, 7),
            _ => spell(e, 6),
        };
        let its_item = item(e, 1, 0);
        let fx = effect(e, s, its_item);
        e.mem.set_u32(fx + TARGET, this);
        e.mem.set_u8(fx + ACTIVE, u8::from(case.word(1) != 0));
        e.mem.set_u32(fx + FLAGS, case.word(2));
        e.mem.set_u32(fx + ON_UPDATE, 1);
        let mut effects = vec![fx];
        if case.word(4) != 0 {
            effects.push(effect(e, s, its_item));
        }
        if case.word(5) != 0 {
            let withdrawal = spell(e, 10);
            let running = effect(e, withdrawal, its_item);
            let displaced_by = if case.word(5) == 1 { s } else { s + 4 };
            e.mem.set_u32(running + DISPLACEMENT, displaced_by);
            effects.push(running);
        }
        let head = list(e, &effects, false);
        e.mem.set_u32(EFFECT_LIST, head);
        e.mem.set_u32(PLAYER_VALUE, case.word(6));
        let form = match case.word(8) {
            0 => 0,
            1 => block(e, 0x10, &[0x0f0f_0f0f]),
            _ => block(e, 0x10, &[MODIFIER_MARK]),
        };
        e.mem.set_u32(FOUND_FORM, form);
        vec![this, 0.5f32.to_bits()]
    })
    .run()
    .assert_same();
}

/// `Dispel`: every list, a caster or none, an effect or none, at once or queued.
#[test]
fn magic_target_dispel() {
    Diff::new(entry!(
        0x0082_4400,
        target::dispel(Ptr<target::MagicTarget>, u32, u32, u32)
    ))
    .target()
    .inputs(&[
        Input::Of(MATCH_LISTS),
        Input::Of(&[0, CASTER_A, CASTER_B]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x80]),
    ])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let given = matching_list(e, s, case.word(0));
        e.mem.set_u8(this + 5, case.word(3) as u8);
        let given = if case.word(2) == 0 { 0 } else { given };
        vec![this, s, case.word(1), given]
    })
    .run()
    .assert_same();
}

/// The dispel by spell type, for the effects: those of that type, of another, done, null, of an alchemy
/// item that can be poison or cannot.
#[test]
fn magic_target_dispel_type_effects() {
    Diff::new(entry!(
        0x0082_4630,
        target::dispel_type(Ptr<target::MagicTarget>, u32)
    ))
    .target()
    .inputs(&[
        Input::Of(&[0, 3, 5, 7, 0xffff_ffff]),
        Input::Of(&[2, 0, 1, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let hostile = item(e, 1, 1);
        let harmless = item(e, 2, 0);
        let poison = alchemy(e, 0);
        e.mem.set_u32(poison + 0x40, hostile);
        let medicine = alchemy(e, 0);
        e.mem.set_u32(medicine + 0x40, harmless);
        let of_3 = spell(e, 3);
        let of_5 = spell(e, 5);
        let mut effects = vec![];
        for s in [of_3, of_5, poison + 0x30, medicine + 0x30] {
            let done = effect(e, s, hostile);
            e.mem.set_u8(done + DONE, 1);
            effects.extend([effect(e, s, hostile), 0, done]);
        }
        let head = match case.word(1) {
            0 => 0,
            1 => list(e, &[], false),
            2 => list(e, &effects, false),
            _ => list(e, &effects, true),
        };
        e.mem.set_u32(EFFECT_LIST, head);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The dispel of type 1: no stats object, one that is no actor, and an actor whose base form has no
/// spell, none of type 1, or several among others and a null one, each taken off.
#[test]
fn magic_target_dispel_type_actor_spells() {
    Diff::new(entry!(
        0x0082_4630,
        target::dispel_type(Ptr<target::MagicTarget>, u32)
    ))
    .target()
    // The base form's getter (`004181e0`) reads it in place.
    .ignore_calls(&[0x007a_f430])
    .inputs(&[Input::Of(&[2, 0, 1]), Input::Of(&[2, 0, 1, 3])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        match case.word(0) {
            0 => e.mem.set_u32(STATS_OBJECT, 0),
            1 => {
                let other = block(e, 0x10, &[0x0f0f_0f0f]);
                e.mem.set_u32(STATS_OBJECT, other);
            }
            _ => {}
        }
        // A spell item: its magic item at +0x18.
        let spell_item = |e: &mut Engine, kind: u32| {
            let s = block(e, 0x60, &[]);
            e.mem.set_u32(s + 0x18, SPELL_VTABLE);
            e.mem.set_u32(s + 0x18 + SPELL_TYPE, kind);
            s
        };
        let spells = match case.word(1) {
            0 => vec![],
            1 => vec![spell_item(e, 0), spell_item(e, 4)],
            2 => vec![
                spell_item(e, 1),
                spell_item(e, 4),
                0,
                spell_item(e, 1),
                spell_item(e, 1),
                spell_item(e, 0),
            ],
            _ => vec![spell_item(e, 1)],
        };
        let base = e.mem.u32(this - 0x94 + 0x20);
        let chain = list(e, &spells, false);
        for k in [0, 4] {
            let word = e.mem.u32(chain + k);
            e.mem.set_u32(base + 0x80 + k, word);
        }
        vec![this, 1]
    })
    .run()
    .assert_same();
}

/// The reset of a matching effect: every list, a caster or none, an effect or none.
#[test]
fn magic_target_reset_matching() {
    Diff::new(entry!(
        0x0082_4af0,
        target::reset_matching(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(MATCH_LISTS),
        Input::Of(&[0, CASTER_A, CASTER_B]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let given = matching_list(e, s, case.word(0));
        let given = if case.word(2) == 0 { 0 } else { given };
        vec![this, s, case.word(1), given]
    })
    .run()
    .assert_same();
}

/// The extension of a matching effect: every list, a caster or none, for a spell, an alchemy item and
/// one that extends any effect (whose later casts fail, or whose word changes during the walk), and a
/// spell of type 7 that is no alchemy item.
#[test]
fn magic_target_extend_matching() {
    Diff::new(entry!(
        0x0082_4c00,
        target::extend_matching(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(MATCH_LISTS),
        Input::Of(&[0, CASTER_A, CASTER_B]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = match case.word(2) {
            0 => spell(e, 3),
            1 => spell(e, 7),
            2 => alchemy(e, 0xc) + 0x30,
            _ => alchemy(e, 0xd) + 0x30,
        };
        e.mem.set_u32(CAST_CHANGE, case.word(3));
        let given = matching_list(e, s, case.word(0));
        vec![this, s, case.word(1), given]
    })
    .run()
    .assert_same();
}

/// The extension with no effect given: nothing without a match, and with one the exe reads the
/// duration of a null effect, which stops.
#[test]
fn magic_target_extend_matching_null_effect() {
    Diff::new(entry!(
        0x0082_4c00,
        target::extend_matching(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|case| case.word(0) == 2)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        // No list, an empty one, and one with a match.
        matching_list(e, s, case.word(0));
        vec![this, s, 0, 0]
    })
    .run()
    .assert_same();
}

/// The extended duration, for every kind of float.
#[test]
fn magic_target_extend_matching_durations() {
    Diff::new(entry!(
        0x0082_4c00,
        target::extend_matching(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .target()
    .inputs(&[Input::F32, Input::F32])
    .max_cases(700)
    .float_sweep(200)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let existing = effect(e, s, its_item);
        e.mem.set_u32(existing + DURATION, case.f32(0).to_bits());
        let given = effect(e, s, its_item);
        e.mem.set_u32(given + DURATION, case.f32(1).to_bits());
        let head = list(e, &[existing], false);
        e.mem.set_u32(EFFECT_LIST, head);
        vec![this, s, 0, given]
    })
    .run()
    .assert_same();
}

/// What an addiction test sets: the item's chance and withdrawal effect, a usage monitor effect, the
/// usage and its threshold.
struct Addiction {
    chance: u32,
    withdrawal: bool,
    monitored: bool,
    usage: u32,
    threshold: u32,
}

/// The target and the alchemy item of an addiction test. The target has an effect of the item, the
/// item's usage monitor effect, one displaced effect and one of the withdrawal's spell.
fn addiction(e: &mut Engine, with: &Addiction) -> (u32, u32) {
    world(e);
    let this = actor(e);
    let chem = alchemy(e, 0);
    let plain = item(e, 1, 0);
    let monitor = item(e, 2, 0);
    let setting = e.mem.u32(monitor + 0x14);
    e.mem.set_u32(USAGE_MONITOR, setting);
    e.mem.set_u32(chem + 0x40, plain);
    if with.monitored {
        let node = block(e, 8, &[monitor, 0]);
        e.mem.set_u32(chem + 0x44, node);
    }
    e.mem.set_u32(chem + 0xc4, with.chance);
    let withdrawal = block(e, 0x60, &[]);
    e.mem.set_u32(withdrawal + 0x18, SPELL_VTABLE);
    e.mem.set_u32(withdrawal + 0x18 + SPELL_TYPE, 10);
    if with.withdrawal {
        e.mem.set_u32(chem + 0xc0, withdrawal);
    }
    e.mem.set_u32(ADDICTION_USAGE + 4, with.threshold);
    let of_chem = effect(e, chem + 0x30, plain);
    let usage = effect(e, chem + 0x30, monitor);
    e.mem.set_u32(usage + MAGNITUDE, with.usage);
    let other = spell(e, 3);
    let displaced = effect(e, other, plain);
    e.mem.set_u32(displaced + DISPLACEMENT, 0x1234);
    let of_withdrawal = effect(e, withdrawal + 0x18, plain);
    let head = list(e, &[of_chem, usage, displaced, of_withdrawal], false);
    e.mem.set_u32(EFFECT_LIST, head);
    (this, chem)
}

/// `CheckAddiction`'s branches: no item, no withdrawal effect, no chance, a target that is no actor,
/// the usage below, at and above its threshold, a roll that fails or not, the actor's slot 0x360, a
/// withdrawal that runs already, and the form of the image space modifier.
#[test]
fn magic_target_check_addiction() {
    Diff::new(entry!(
        0x0082_4e70,
        target::check_addiction(Ptr<target::MagicTarget>, u32) -> bool
    ))
    .target()
    .goes_by_address(&[0x0048_39c0])
    .inputs(&[
        // The item, a withdrawal effect, a chance, an actor: one missing, or none.
        Input::Of(&[0, 1, 2, 3, 4]),
        // No usage monitor; the usage below, at and above the threshold.
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[10, 99, 110, 0xffff_ffff]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1]),
        Input::Of(&[2, 1, 0]),
    ])
    .max_cases(1000)
    .setup(|e, case| {
        let missing = case.word(0);
        let usage = [0.0f32, 20.0, 25.0, 75.0][case.word(1) as usize];
        let with = Addiction {
            chance: if missing == 3 { 0.0f32 } else { 0.25 }.to_bits(),
            withdrawal: missing != 2,
            monitored: case.word(1) != 0,
            usage: usage.to_bits(),
            threshold: 25.0f32.to_bits(),
        };
        let (this, chem) = addiction(e, &with);
        e.mem.set_u32(IS_ACTOR, u32::from(missing != 4));
        e.mem.set_u32(ROLL, case.word(2));
        e.mem.set_u32(ACTOR_360, case.word(3));
        if case.word(4) != 0 {
            // The withdrawal displaced by the item: it runs already.
            let mut node = e.mem.u32(EFFECT_LIST);
            for _ in 0..3 {
                node = e.mem.u32(node + 4);
            }
            let running = e.mem.u32(node);
            e.mem.set_u32(running + DISPLACEMENT, chem + 0x30);
        }
        let form = match case.word(5) {
            0 => 0,
            1 => block(e, 0x10, &[0x0f0f_0f0f]),
            _ => block(e, 0x10, &[MODIFIER_MARK]),
        };
        e.mem.set_u32(FOUND_FORM, form);
        vec![this, if missing == 1 { 0 } else { chem }]
    })
    .run()
    .assert_same();
}

/// The chance of an item without a usage monitor effect, kept or replaced by the entry point, against
/// rolls at its edge: every kind of float, and 0.07 and 0.29, whose product with 100 is the roll itself
/// at 24 bits and on one side of it at 53.
#[test]
fn magic_target_check_addiction_chance() {
    const CHANCES: &[u32] = &[
        0x3d8f_5c29, // 0.07
        0x3e94_7ae1, // 0.29
        0x3f80_0000, // 1
        0x8000_0000, // -0
        0xbf80_0000, // -1
        0x0000_0001, // the smallest denormal
        0x7f80_0000, // infinity
        0x7fc0_0000, // a quiet NaN
        0x7f80_0001, // a signalling NaN
    ];
    Diff::new(entry!(
        0x0082_4e70,
        target::check_addiction(Ptr<target::MagicTarget>, u32) -> bool
    ))
    .target()
    .goes_by_address(&[0x0048_39c0])
    .inputs(&[
        Input::Of(CHANCES),
        Input::Of(&[0, 0x3d8f_5c29, 0x3e94_7ae1, 0x7f80_0001]),
        Input::Of(&[7, 29, 0, 99]),
    ])
    .setup(|e, case| {
        let with = Addiction {
            chance: case.word(0),
            withdrawal: true,
            monitored: false,
            usage: 0,
            threshold: 0,
        };
        let (this, chem) = addiction(e, &with);
        e.mem.set_u32(ENTRY_POINT, case.word(1));
        e.mem.set_u32(ROLL, case.word(2));
        vec![this, chem]
    })
    .run()
    .assert_same();
}

/// The chance from the usage above its threshold, which the entry point is given: every kind of float,
/// and sweeps whose difference is rounded at 24 bits before the division.
#[test]
fn magic_target_check_addiction_usage() {
    Diff::new(entry!(
        0x0082_4e70,
        target::check_addiction(Ptr<target::MagicTarget>, u32) -> bool
    ))
    .target()
    .goes_by_address(&[0x0048_39c0])
    .inputs(&[Input::F32, Input::F32])
    .max_cases(700)
    .float_sweep(400)
    .setup(|e, case| {
        let with = Addiction {
            chance: 1.0f32.to_bits(),
            withdrawal: true,
            monitored: true,
            usage: case.f32(0).to_bits(),
            threshold: case.f32(1).to_bits(),
        };
        let (this, chem) = addiction(e, &with);
        e.mem.set_u32(ROLL, 1);
        vec![this, chem]
    })
    .run()
    .assert_same();
}

/// `RemoveEffect`: only marked, or removed as the first, a middle or the last effect, one not in the
/// list or a null one, and deleted by a task (the setting above 1 and the byte set) or at once.
#[test]
fn magic_target_remove_effect() {
    Diff::new(entry!(
        0x0082_51c0,
        target::remove_effect(Ptr<target::MagicTarget>, u32, bool)
    ))
    .target()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[1, 0]),
        Input::Of(&[2, 1, 0, 0xffff_ffff]),
        Input::Of(&[1, 0]),
    ])
    // Marking a null effect writes to its flags.
    .expect_stops(|case| case.word(0) == 4 && case.word(1) == 0)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let mut effects = [0; 4];
        for fx in &mut effects {
            *fx = effect(e, s, its_item);
            e.mem.set_u32(*fx + FLAGS, 0x81);
        }
        let head = list(e, &effects[..3], false);
        e.mem.set_u32(EFFECT_LIST, head);
        e.mem.set_u32(TASK_SETTING + 4, case.word(2));
        e.mem.set_u8(TASKS_ENABLED, case.word(3) as u8);
        e.mem.set_u32(TASK_QUEUE, 0x7a5c_0001);
        let given = effects.get(case.word(0) as usize).copied().unwrap_or(0);
        vec![this, given, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `RemoveEffect` reads its argument again after the list's removal, which has its address: one that
/// clears it leaves nothing to delete.
#[test]
fn magic_target_remove_effect_reads_its_argument_again() {
    Diff::new(entry!(
        0x0082_51c0,
        target::remove_effect(Ptr<target::MagicTarget>, u32, bool)
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.register(0x0090_5330, |e, a| {
            e.mem.set_u32(a[1], 0);
            ret(0)
        });
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let fx = effect(e, s, its_item);
        let head = list(e, &[fx], false);
        e.mem.set_u32(EFFECT_LIST, head);
        e.mem.set_u32(TASK_SETTING + 4, 2);
        e.mem.set_u8(TASKS_ENABLED, case.word(0) as u8);
        vec![this, fx, 1]
    })
    .run()
    .assert_same();
}
