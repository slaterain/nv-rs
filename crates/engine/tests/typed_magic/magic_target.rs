//! The magic targets (`magic::magic_target` and `magic::magic_target_adding`): each test builds an actor in guest memory (its process,
//! base form, magic caster and magic target), the target's list of active effects (8-byte nodes, with
//! null effects and an empty last node where a variant has them), their spells, alchemy items, effect
//! items and settings, and compares the native functions with their translations.
//!
//! What stands in: the objects' virtual functions, the active effect's update and dispel (which set
//! the bytes the walks read), the comparison of two effect items, the cast (by the objects' vtables),
//! the allocator, the formats, the HUD message, the entry point, the script's action flag, the
//! random number, the misc stat, the form lookups, the image space modifiers and the
//! task queue. The getters, the other list functions and the rest of `MagicTarget` run as the game's.

use super::{block, link, ret, st0};
use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::{self, magic_target as target, magic_target_adding as adding};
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
/// The answers of the target's slots: invulnerable, reflects, absorbs, and its resistance (a double).
const INVULNERABLE: u32 = CONFIG + 0x2c;
const REFLECTS: u32 = CONFIG + 0x30;
const ABSORBS: u32 = CONFIG + 0x34;
const RESISTANCE: u32 = CONFIG + 0x38;
/// The answers of the spells' slots 0x1c and 0x20, and of an effect's copy and check of its target.
const SPELL_1C: u32 = CONFIG + 0x40;
const SPELL_20: u32 = CONFIG + 0x44;
const COPY: u32 = CONFIG + 0x48;
const VALID_TARGET: u32 = CONFIG + 0x4c;
/// Whether an allocation fails, a form is a magic target, and the JIP seam's answer (2 for none).
const ALLOCATION_FAILS: u32 = CONFIG + 0x50;
const FORM_IS_TARGET: u32 = CONFIG + 0x54;
const SEAM_ANSWER: u32 = CONFIG + 0x58;
/// The effects in the target's list when `EffectAdded` is asked ([`SEEN_EFFECTS`] at most).
const SEEN_LIST: u32 = CONFIG + 0x80;
const SEEN_EFFECTS: u32 = 8;

/// The vtables, and the functions in their slots, past `.text`.
const TARGET_VTABLE: u32 = 0x0301_0000;
const SPELL_VTABLE: u32 = 0x0301_1000;
const ALCHEMY_VTABLE: u32 = 0x0301_2000;
const EFFECT_VTABLE: u32 = 0x0301_3000;
const ACTOR_VTABLE: u32 = 0x0301_4000;
const CASTER_VTABLE: u32 = 0x0301_5000;
const PLAYER_VALUES_VTABLE: u32 = 0x0301_6000;
const ENCHANTMENT_VTABLE: u32 = 0x0301_7000;
const INGREDIENT_VTABLE: u32 = 0x0301_8000;
const FORM_VTABLE: u32 = 0x0301_9000;
const TARGET_FN: u32 = 0x00ff_2000;
const SPELL_TYPE_FN: u32 = 0x00ff_2100;
const EFFECT_DELETE_FN: u32 = 0x00ff_2104;
const ACTOR_360_FN: u32 = 0x00ff_2108;
const ACTOR_3E4_FN: u32 = 0x00ff_210c;
const CASTER_CAST_FN: u32 = 0x00ff_2110;
const PLAYER_VALUE_FN: u32 = 0x00ff_2114;
/// The upper bytes of `EAX` that the stand-ins returning a byte leave behind.
const BYTE_NOISE: u32 = 0x5a5a_5a00;
const SPELL_1C_FN: u32 = 0x00ff_2118;
const SPELL_20_FN: u32 = 0x00ff_211c;
const EFFECT_COPY_FN: u32 = 0x00ff_2120;
const EFFECT_FINALIZE_FN: u32 = 0x00ff_2124;
const EFFECT_CHECK_TARGET_FN: u32 = 0x00ff_2128;
const FORM_IS_TARGET_FN: u32 = 0x00ff_212c;
const FORM_AS_TARGET_FN: u32 = 0x00ff_2130;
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
const NO_VALUE_SORT_KEY: u32 = 0x0101_3974;
const LOG_IS_ON: u32 = 0x011c_3534;
/// The open stats menu and its object of the picked limb.
const OPEN_MENU: u32 = 0x011d_ace0;
const FADE_OBJECT: u32 = 0x011d_ace4;
/// The archetypes' rows of 16 bytes, which start with their flags; two of the flags.
const ARCHETYPES: u32 = 0x0118_3328;
const HAS_ACTOR_VALUE: u32 = 2;
const ARCHETYPE_40: u32 = 0x40;
/// The message settings, whose text is the word at +4.
const MESSAGES: [u32; 3] = [0x011d_1fc8, 0x011d_3c04, 0x011d_4cf0];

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
/// The limb of an effect that keeps one.
const LIMB: u32 = 0x4c;
const ON_UPDATE: u32 = 0x50;
const DISPELS: u32 = 0x54;
/// The type descriptor an effect's cast succeeds for.
const CLASS: u32 = 0x58;
const MARKED: u32 = 0x8000_0000;
/// A magic item's test word: its spell type.
const SPELL_TYPE: u32 = 0x2c;
/// An effect item's range, actor value and setting, and a setting's flags and archetype.
const RANGE: u32 = 0x0c;
const ACTOR_VALUE: u32 = 0x10;
const SETTING: u32 = 0x14;
const SETTING_FLAGS: u32 = 0x58;
const ARCHETYPE: u32 = 0x98;

/// The cast: an alchemy item's magic item (by its vtable) to the alchemy item 0x30 before it, an
/// actor to itself, a marked form to an image space modifier, an enchantment's and an ingredient's magic
/// item to the item, an effect to the class it has. From the second cast to an alchemy item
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
        0x0118_3594 if first == ENCHANTMENT_VTABLE => ret(object - 0x18),
        0x0118_39dc if first == INGREDIENT_VTABLE => ret(object - 0x30),
        // The two effects that keep a limb, by the test word past them.
        0x011a_13d0 | 0x011a_118c if first == EFFECT_VTABLE => {
            ret(if e.mem.u32(object + CLASS) == a[3] {
                object
            } else {
                0
            })
        }
        0x0118_46d4 if first == ACTOR_VTABLE => ret(object),
        0x0118_62b8 if first == MODIFIER_MARK => ret(object),
        _ => ret(0),
    }
}

/// Makes `function` answer the `bool` at `WORD` in `AL`, with the rest of `EAX` set.
fn answers<const WORD: u32>(e: &mut Engine, function: u32) {
    e.register(function, |e, _| ret(0x5a5a_5a00 | e.mem.u32(WORD)));
}

/// The exe's pages and words, the vtables and the stand-ins.
fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0118_3000,
        0x011c_3000,
        0x011d_1000,
        0x011d_3000,
        0x011d_4000,
        0x011d_8000,
        0x011d_a000,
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
        ENCHANTMENT_VTABLE,
        INGREDIENT_VTABLE,
        FORM_VTABLE,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_f64(HUNDRED_DOUBLE, 100.0);
    e.mem.set_f32(MESSAGE_SECONDS, 2.0);
    e.mem.set_f32(NO_VALUE_SORT_KEY, 1000.0);
    for (k, setting) in MESSAGES.iter().enumerate() {
        e.mem.set_u32(setting + 4, 0x7e47_0000 + k as u32);
    }
    // The vtables.
    for slot in (0x04..=0x2c).step_by(4) {
        e.mem.set_u32(TARGET_VTABLE + slot, TARGET_FN + slot);
    }
    for table in [
        SPELL_VTABLE,
        ALCHEMY_VTABLE,
        ENCHANTMENT_VTABLE,
        INGREDIENT_VTABLE,
    ] {
        e.mem.set_u32(table + 0x18, SPELL_TYPE_FN);
        e.mem.set_u32(table + 0x1c, SPELL_1C_FN);
        e.mem.set_u32(table + 0x20, SPELL_20_FN);
    }
    e.mem.set_u32(EFFECT_VTABLE, EFFECT_DELETE_FN);
    e.mem.set_u32(EFFECT_VTABLE + 4, EFFECT_COPY_FN);
    e.mem.set_u32(EFFECT_VTABLE + 8, EFFECT_FINALIZE_FN);
    e.mem.set_u32(EFFECT_VTABLE + 0x4c, EFFECT_CHECK_TARGET_FN);
    e.mem.set_u32(FORM_VTABLE + 0xf0, FORM_IS_TARGET_FN);
    e.mem.set_u32(FORM_VTABLE + 0x19c, FORM_AS_TARGET_FN);
    e.mem.set_u32(ACTOR_VTABLE + 0x360, ACTOR_360_FN);
    e.mem.set_u32(ACTOR_VTABLE + 0x3e4, ACTOR_3E4_FN);
    e.mem.set_u32(CASTER_VTABLE + 4, CASTER_CAST_FN);
    e.mem.set_u32(PLAYER_VALUES_VTABLE + 8, PLAYER_VALUE_FN);
    e.register(TARGET_FN + 0x04, |e, _| ret(e.mem.u32(STATS_OBJECT)));
    e.register(TARGET_FN + 0x08, |e, _| ret(e.mem.u32(EFFECT_LIST)));
    answers::<IS_ACTOR>(e, TARGET_FN + 0x0c);
    e.register(TARGET_FN + 0x14, |e, _| {
        let mut node = e.mem.u32(EFFECT_LIST);
        for k in 0..SEEN_EFFECTS {
            if node == 0 {
                break;
            }
            let effect = e.mem.u32(node);
            e.mem.set_u32(SEEN_LIST + 4 * k, effect);
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    for slot in [0x18, 0x1c, 0x20] {
        e.register(TARGET_FN + slot, |_, _| ret(0));
    }
    answers::<INVULNERABLE>(e, TARGET_FN + 0x10);
    answers::<ABSORBS>(e, TARGET_FN + 0x28);
    answers::<REFLECTS>(e, TARGET_FN + 0x2c);
    answers::<SPELL_1C>(e, SPELL_1C_FN);
    answers::<SPELL_20>(e, SPELL_20_FN);
    answers::<VALID_TARGET>(e, EFFECT_CHECK_TARGET_FN);
    answers::<FORM_IS_TARGET>(e, FORM_IS_TARGET_FN);
    e.register(TARGET_FN + 0x24, |e, _| st0(e.mem.f64(RESISTANCE)));
    e.register(EFFECT_COPY_FN, |e, _| ret(e.mem.u32(COPY)));
    e.register(EFFECT_FINALIZE_FN, |_, _| ret(0));
    e.register(FORM_AS_TARGET_FN, |_, a| ret(a[0] + 0x94));
    e.register(SPELL_TYPE_FN, |e, a| ret(e.mem.u32(a[0] + SPELL_TYPE)));
    e.register(EFFECT_DELETE_FN, |e, a| {
        e.mem.set_u32(a[0], 0xdead_0000 | a[1]);
        ret(a[0])
    });
    answers::<ACTOR_360>(e, ACTOR_360_FN);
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
    e.register(0x0040_1000, |e, a| {
        if e.mem.u32(ALLOCATION_FAILS) != 0 {
            return ret(0);
        }
        ret(block(e, a[0], &[0x6b6b_6b6b; 3]))
    });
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
    // Two effect items differ when their first words do. The answer is a byte (`AL`): the rest of
    // `EAX` is noise, so a reader of the whole word differs.
    e.register(0x0040_42a0, |e, a| {
        ret(BYTE_NOISE | u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    // The format writes its words, so that the message shows which text and name it was.
    e.register(0x0040_6d00, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        e.mem.set_u32(a[0] + 4, a[3]);
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(1)
    });
    e.register(0x0070_52f0, |_, _| ret(1));
    // `sprintf`: its words, so that the comparison of the texts shows them.
    e.register(0x00ec_623a, |e, a| {
        for (k, &word) in a[1..8].iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * k as u32, word);
        }
        ret(1)
    });
    e.register(0x0046_fd30, |e, a| {
        ret(e.mem.u32(a[0] + 8).wrapping_sub(e.mem.u32(a[1] + 8)))
    });
    // An effect item's name: its first word, in the string given. The string's destructor clears it.
    e.register(0x0040_4670, |e, a| {
        let name = 0x4e00_0000 | e.mem.u32(a[0]);
        e.mem.set_u32(a[1], name);
        ret(a[1])
    });
    e.register(0x0040_37d0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0055_d520, |_, a| ret(a[0] ^ 0x4e4e_0000));
    e.register(0x005a_c750, |_, _| ret(0));
    // Two effect items exclude each other when their first words are the same (a byte, as above).
    e.register(0x0040_dfa0, |e, a| {
        ret(BYTE_NOISE | u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    e.register(0x0080_4bc0, |_, _| ret(0));
    e.register(0x005e_58f0, |e, a| {
        let bits = e.mem.u32(ENTRY_POINT);
        if bits != 0 {
            e.mem.set_u32(a[2], bits);
        }
        ret(0)
    });
    // The random number's generator (`00476c00`) and its next value (`00476be0`), the roll.
    e.register(0x0047_6c00, |_, _| ret(0x0047_6c01));
    e.register(0x0047_6be0, |e, _| ret(e.mem.u32(ROLL)));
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
    link(e, first, items, tail);
    first
}

/// 0 to `N - 1`: every choice of some effects ([`set_effects`]).
const fn choices<const N: usize>() -> [u32; N] {
    let mut all = [0; N];
    let mut k = 0;
    while k < N {
        all[k] = k as u32;
        k += 1;
    }
    all
}

const CHOICES_16: &[u32] = &choices::<16>();
const CHOICES_32: &[u32] = &choices::<32>();
const CHOICES_64: &[u32] = &choices::<64>();
const CHOICES_128: &[u32] = &choices::<128>();

/// How a list ends: with its last effect, with an empty node, or there is none at all.
const ENDS: &[u32] = &[0, 1, 2];

/// Sets the target's list to the effects whose bit is set in `chosen`, with an end of [`ENDS`].
fn set_effects(e: &mut Engine, effects: &[u32], chosen: u32, end: u32) {
    let of_list: Vec<u32> = (effects.iter().enumerate())
        .filter(|(k, _)| chosen >> k & 1 != 0)
        .map(|(_, &effect)| effect)
        .collect();
    let head = if end == 2 {
        0
    } else {
        list(e, &of_list, end == 1)
    };
    e.mem.set_u32(EFFECT_LIST, head);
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
    e.mem.set_u32(setting + SETTING_FLAGS, flags);
    // The magnitude is also the word the stand-ins read.
    block(e, 0x24, &[word, 0x11, 0x22, 0, 0x33, setting])
}

/// Sets the archetype of an effect item's setting, and the archetype's flags.
fn set_archetype(e: &mut Engine, item: u32, archetype: u32, flags: u32) {
    let setting = e.mem.u32(item + SETTING);
    e.mem.set_u32(setting + ARCHETYPE, archetype);
    e.mem.set_u32(ARCHETYPES + 16 * archetype, flags);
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

/// The effect setting's getter, which the interface family's functions read in place.
const IN_PLACE: &[u32] = &[0x0082_5c00];

/// The families these functions reach.
trait TargetFamilies {
    /// All but the interface family.
    fn near_target(self) -> Self;
    /// All, for a function that does not itself call a getter of [`IN_PLACE`].
    fn target(self) -> Self;
    /// For the functions that do: the interface family's functions go by address.
    fn adding_target(self) -> Self;
}

impl TargetFamilies for Diff {
    fn near_target(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .family(&ai::AI)
            .family(&ai_queries::AI_QUERIES)
            .family(&animation::ANIMATION)
            .family(&dispatch::DISPATCH)
            .family(&extra_data::EXTRA_DATA)
            .family(&game_update::GAME_UPDATE)
            .family(&multibound::MULTIBOUND)
            .family(&process::PROCESS)
            // The allocator and the form lookup: their families' own tests run them.
            .goes_by_address(&[0x0040_1000, 0x0040_1030, 0x0048_39c0])
    }

    fn target(self) -> Diff {
        self.near_target()
            .family(&interface::INTERFACE)
            .ignore_calls(IN_PLACE)
    }

    fn adding_target(self) -> Diff {
        self.near_target().goes_by_address(&[
            0x0070_5cf0,
            0x007d_f1b0,
            0x007d_f1d0,
            0x007d_f210,
            0x007e_06b0,
        ])
    }
}

/// Two NaNs of different significands: an x87 sum keeps the larger one, in either order.
const NANS: [u32; 2] = [0x7fc0_0001, 0x7fc1_2345];

/// Which two floats a test adds ([`summands`]).
const NAN_CHOICES: &[u32] = &[0, 1, 2];

/// The bits of two floats to add: the case's, from its word `at`, or with a 1 or 2 in the word after
/// them [`NANS`] in either order.
fn summands(case: &Case, at: usize) -> (u32, u32) {
    match case.word(at + 2) {
        0 => (case.f32(at).to_bits(), case.f32(at + 1).to_bits()),
        1 => (NANS[0], NANS[1]),
        _ => (NANS[1], NANS[0]),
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
        Input::Of(NAN_CHOICES),
    ])
    .float_sweep(200)
    .setup(|e, case| {
        world(e);
        let (first, second) = summands(case, 2);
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
        e.mem.set_u32(a + MAGNITUDE, first);
        let b = effect(e, s, monitor);
        e.mem.set_u32(b + MAGNITUDE, second);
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
        Input::Of(&[!0, 0]),
        Input::Of(ENDS),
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
        set_effects(e, &effects, case.word(1), case.word(2));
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
    .inputs(&[Input::F32, Input::F32, Input::Of(NAN_CHOICES)])
    .max_cases(700)
    .float_sweep(200)
    .setup(|e, case| {
        world(e);
        let (first, second) = summands(case, 0);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let existing = effect(e, s, its_item);
        e.mem.set_u32(existing + DURATION, first);
        let given = effect(e, s, its_item);
        e.mem.set_u32(given + DURATION, second);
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
    .goes_by_address(&[0x0048_7f50])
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
    .goes_by_address(&[0x0048_7f50])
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
    .goes_by_address(&[0x0048_7f50])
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

/// The address of `RemoveEffect`'s argument, as the list's removal got it, and what the removal and then
/// `EffectRemoved` store there.
const ARGUMENT_AT: u32 = CONFIG + 0x68;
const KEPT_ARGUMENT: u32 = CONFIG + 0x6c;
const NEW_ARGUMENT: u32 = CONFIG + 0x70;

/// `RemoveEffect` reads its argument again after each call: the list's removal has its address, and
/// clears it or not, and `EffectRemoved` then stores another effect or none.
#[test]
fn magic_target_remove_effect_reads_its_argument_again() {
    Diff::new(entry!(
        0x0082_51c0,
        target::remove_effect(Ptr<target::MagicTarget>, u32, bool)
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.register(0x0090_5330, |e, a| {
            let effect = e.mem.u32(KEPT_ARGUMENT);
            e.mem.set_u32(a[1], effect);
            e.mem.set_u32(ARGUMENT_AT, a[1]);
            ret(0)
        });
        e.register(TARGET_FN + 0x18, |e, _| {
            let argument = e.mem.u32(ARGUMENT_AT);
            let effect = e.mem.u32(NEW_ARGUMENT);
            e.mem.set_u32(argument, effect);
            ret(0)
        });
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let fx = effect(e, s, its_item);
        if case.word(1) != 0 {
            e.mem.set_u32(KEPT_ARGUMENT, fx);
        }
        if case.word(2) != 0 {
            let other = effect(e, s, its_item);
            e.mem.set_u32(NEW_ARGUMENT, other);
        }
        let head = list(e, &[fx], false);
        e.mem.set_u32(EFFECT_LIST, head);
        e.mem.set_u32(TASK_SETTING + 4, 2);
        e.mem.set_u8(TASKS_ENABLED, case.word(0) as u8);
        vec![this, fx, 1]
    })
    .run()
    .assert_same();
}

/// `GetTargetAsActor`, of an actor and of another target.
#[test]
fn magic_target_as_actor() {
    Diff::new(entry!(
        0x0082_2b40,
        target::target_as_actor(Ptr<target::MagicTarget>) -> u32
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.mem.set_u32(IS_ACTOR, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

/// The effects the searches for a spell tell apart: null, of another spell, of the usage monitor,
/// inactive, and two that match.
fn spell_effects(e: &mut Engine, s: u32) -> [u32; 6] {
    let plain = item(e, 1, 0);
    let monitor = item(e, 2, 0);
    let monitor_setting = e.mem.u32(monitor + SETTING);
    e.mem.set_u32(USAGE_MONITOR, monitor_setting);
    let other_spell = spell(e, 3);
    let inactive = effect(e, s, plain);
    e.mem.set_u8(inactive + ACTIVE, 0);
    [
        0,
        effect(e, other_spell, plain),
        effect(e, s, monitor),
        inactive,
        effect(e, s, plain),
        effect(e, s, plain),
    ]
}

/// `IsSpellTarget`: every choice of the effects, with and without the inactive ones.
#[test]
fn magic_target_is_spell_target() {
    Diff::new(entry!(
        0x0082_2b90,
        target::is_spell_target(Ptr<target::MagicTarget>, u32, bool) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_64),
        Input::Of(ENDS),
        Input::Of(&[0, 1, 0x100]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let effects = spell_effects(e, s);
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, s, case.word(2)]
    })
    .run()
    .assert_same();
}

/// `IsLastEffect`: every choice of the effects, for one of them and for a usage monitor effect.
#[test]
fn magic_target_is_last_effect() {
    Diff::new(entry!(
        0x0082_2c30,
        target::is_last_effect(Ptr<target::MagicTarget>, u32, u32) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_64),
        Input::Of(ENDS),
        Input::Of(&[4, 5, 2]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let effects = spell_effects(e, s);
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, s, effects[case.word(2) as usize]]
    })
    .run()
    .assert_same();
}

/// The search for an archetype: a null effect, one of another archetype, an inactive one and two that
/// match.
#[test]
fn magic_target_has_archetype() {
    Diff::new(entry!(
        0x0082_2cf0,
        target::has_archetype(Ptr<target::MagicTarget>, u32, bool) -> bool
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_32), Input::Of(ENDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let of_7 = item(e, 1, 0);
        set_archetype(e, of_7, 7, 0);
        let of_8 = item(e, 1, 0);
        set_archetype(e, of_8, 8, 0);
        let inactive = effect(e, s, of_7);
        e.mem.set_u8(inactive + ACTIVE, 0);
        let effects = [
            0,
            effect(e, s, of_8),
            inactive,
            effect(e, s, of_7),
            effect(e, s, of_7),
        ];
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, 7, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The search for an effect setting: a null effect, one of another setting and two that match.
#[test]
fn magic_target_has_setting() {
    Diff::new(entry!(
        0x0082_2d80,
        target::has_setting(Ptr<target::MagicTarget>, u32) -> bool
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_16), Input::Of(ENDS)])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let other_item = item(e, 1, 0);
        let effects = [
            0,
            effect(e, s, other_item),
            effect(e, s, its_item),
            effect(e, s, its_item),
        ];
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, e.mem.u32(its_item + SETTING)]
    })
    .run()
    .assert_same();
}

/// The search for an effect that harms the health: a null effect, one without an actor value, one on
/// another value, one that does no harm, and two that match.
#[test]
fn magic_target_loses_health() {
    Diff::new(entry!(
        0x0082_2e00,
        target::loses_health(Ptr<target::MagicTarget>) -> bool
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_64), Input::Of(ENDS)])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let mut of = |archetype: u32, flags: u32, value: u32, setting_flags: u32| {
            let its_item = item(e, 1, setting_flags);
            set_archetype(e, its_item, archetype, flags);
            e.mem.set_u32(its_item + ACTOR_VALUE, value);
            effect(e, s, its_item)
        };
        let effects = [
            0,
            of(1, !HAS_ACTOR_VALUE, 0x10, 4),
            of(2, HAS_ACTOR_VALUE, 0x11, 4),
            of(2, HAS_ACTOR_VALUE, 0x10, !4),
            of(2, HAS_ACTOR_VALUE, 0x10, 4),
            of(2, HAS_ACTOR_VALUE, 0x10, 4),
        ];
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

/// The search for an effect on an actor value: the target, the value (the effect's, another, and the two
/// that stand for none), the effect's spell type, its flag 0x80, the actor's slot 0x360 and the setting's
/// flag 2, beside a null effect, one on another value and one that matches.
#[test]
fn magic_target_has_value_effect() {
    Diff::new(entry!(
        0x0082_2f70,
        target::has_value_effect(Ptr<target::MagicTarget>, u32) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0x12, 0x14, 0xffff_ffff, 0x4d]),
        Input::Of(&[4, 3]),
        Input::Of(&[0, 0x80]),
        Input::Of(&[0, 1]),
        Input::Of(&[2, !2]),
        Input::Of(&[0b0100, 0b0111, 0b1111, 0b1100, 0]),
        Input::Of(ENDS),
    ])
    .max_cases(1200)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.mem.set_u32(IS_ACTOR, case.word(0));
        e.mem.set_u32(ACTOR_360, case.word(4));
        let s = spell(e, 3);
        let mut of = |value: u32, setting_flags: u32| {
            let its_item = item(e, 1, setting_flags);
            set_archetype(e, its_item, 2, HAS_ACTOR_VALUE);
            e.mem.set_u32(its_item + ACTOR_VALUE, value);
            effect(e, s, its_item)
        };
        // An effect on the value asked, where the value stands for none.
        let value = if case.word(1) == 0x14 {
            0x12
        } else {
            case.word(1)
        };
        let effects = [0, of(0x13, 2), of(value, case.word(5)), of(value, 2)];
        e.mem.set_u32(effects[2] + KIND, case.word(2));
        e.mem.set_u32(effects[2] + FLAGS, case.word(3));
        set_effects(e, &effects, case.word(6), case.word(7));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The flag 0x40 of an effect item's archetype.
#[test]
fn magic_target_item_archetype_flag_40() {
    Diff::new(entry!(
        0x0082_31f0,
        adding::item_archetype_flag_40(u32) -> bool
    ))
    .target()
    // The archetype and its row are read in place too.
    .ignore_calls(&[0x0081_0fd0, 0x0040_3c80])
    .inputs(&[Input::Of(&[0, 5]), Input::Of(&[0, 0x40, !0x40, !0])])
    .setup(|e, case| {
        world(e);
        let its_item = item(e, 1, 0);
        set_archetype(e, its_item, case.word(0), case.word(1));
        vec![its_item]
    })
    .run()
    .assert_same();
}

/// The caster the effects are added from: it is no caster of [`effect`], so that only an effect given
/// it matches.
const CASTER_C: u32 = 0xca_0003;

/// A target that takes `effect` of the magic item `s` by default: a resistance of 0.375, a valid target
/// and a copy to add. Its list has an effect of the spell from [`CASTER_C`], a null one, and one of
/// another spell. Answers the target, the effect, and the effect of the spell it has.
fn adding(e: &mut Engine, s: u32) -> (u32, u32, u32) {
    let this = actor(e);
    e.mem.set_f64(RESISTANCE, 0.375);
    e.mem.set_u32(VALID_TARGET, 1);
    let its_item = item(e, 1, 0);
    let added = effect(e, s, its_item);
    e.mem.set_u32(added + CASTER, CASTER_C);
    e.mem.set_f32(added + MAGNITUDE, 7.25);
    let copy_item = item(e, 5, 0);
    e.mem.set_u32(copy_item + 8, 0x44);
    let copy = effect(e, s, copy_item);
    e.mem.set_f32(copy + MAGNITUDE, 2.75);
    e.mem.set_f32(copy + DURATION, 55.5);
    e.mem.set_u32(COPY, copy);
    let like = item(e, 1, 0);
    let existing = effect(e, s, like);
    e.mem.set_u32(existing + CASTER, CASTER_C);
    let other_spell = spell(e, 0);
    let other_item = item(e, 9, 0);
    let other = effect(e, other_spell, other_item);
    set_effects(e, &[existing, 0, other], 0b111, 0);
    (this, added, existing)
}

/// `AddTarget`: the effect item's range, the archetype's flag 0x40 and the spell's slots 0x1c and 0x20,
/// which skip the checks, and the target that reflects, absorbs or takes the effect.
#[test]
fn magic_target_add_target() {
    Diff::new(entry!(
        0x0082_30f0,
        adding::add_target(Ptr<target::MagicTarget>, u32, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[1, 0, 2]),
        Input::Of(&[0, ARCHETYPE_40]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let s = spell(e, 0);
        let (this, added, _) = adding(e, s);
        let its_item = e.mem.u32(added + ITEM);
        e.mem.set_u32(its_item + RANGE, case.word(0));
        set_archetype(e, its_item, 3, case.word(1));
        e.mem.set_u32(SPELL_1C, case.word(2));
        e.mem.set_u32(SPELL_20, case.word(3));
        e.mem.set_u32(REFLECTS, case.word(4));
        e.mem.set_u32(ABSORBS, case.word(5));
        vec![this, CASTER_C, s, added, 0x7777_7777]
    })
    .run()
    .assert_same();
}

/// `CheckAddEffect`'s refusals: the resistance (0, below, above, one that a float rounds to 0, no number)
/// and what makes it 1, an invulnerable target and a hostile effect, a target that is not valid, the
/// stats object and the log.
#[test]
fn magic_target_check_add_effect_refusals() {
    const RESISTANCES: [f64; 7] = [0.1, 0.0, -0.0, -0.5, 1e-60, f64::NAN, f64::INFINITY];
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        // The spell type, the archetype's flags and the spell's slot 0x1c.
        Input::Of(&[0, 4]),
        Input::Of(&[0, ARCHETYPE_40]),
        Input::Of(&[0, 1]),
        // Invulnerable, hostile, a valid target.
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[1, 0]),
        // A stats object, the log.
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
    ])
    .max_cases(1200)
    .setup(|e, case| {
        world(e);
        let s = spell(e, case.word(1));
        let (this, added, _) = adding(e, s);
        e.mem
            .set_f64(RESISTANCE, RESISTANCES[case.word(0) as usize]);
        let its_item = e.mem.u32(added + ITEM);
        set_archetype(e, its_item, 3, case.word(2));
        e.mem.set_u32(SPELL_1C, case.word(3));
        e.mem.set_u32(INVULNERABLE, case.word(4));
        let setting = e.mem.u32(its_item + SETTING);
        e.mem.set_u32(setting + SETTING_FLAGS, case.word(5));
        e.mem.set_u32(VALID_TARGET, case.word(6));
        if case.word(7) == 0 {
            e.mem.set_u32(STATS_OBJECT, 0);
        }
        e.mem.set_u8(LOG_IS_ON, case.word(8) as u8);
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// Makes the item of `added` the usage monitor effect of the magic item `s`.
fn monitor_usage(e: &mut Engine, s: u32, added: u32) -> u32 {
    let monitor = e.mem.u32(added + ITEM);
    let setting = e.mem.u32(monitor + SETTING);
    e.mem.set_u32(USAGE_MONITOR, setting);
    e.mem.set_u32(s + 0x10, monitor);
    monitor
}

/// `CheckAddEffect` of a usage monitor effect: the target has none, one or two effects of it behind a
/// null one and others, and no withdrawal runs, one of the spell (active or not) or one of another.
#[test]
fn magic_target_check_add_effect_usage_monitor() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(CHOICES_16),
        Input::Of(ENDS),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let s = spell(e, 0);
        let (this, added, existing) = adding(e, s);
        let monitor = monitor_usage(e, s, added);
        let first = effect(e, s, monitor);
        e.mem.set_f32(first + MAGNITUDE, 1.5);
        let second = effect(e, s, monitor);
        e.mem.set_f32(second + MAGNITUDE, 4.5);
        let withdrawal = spell(e, 10);
        let its_item = item(e, 6, 0);
        let running = effect(e, withdrawal, its_item);
        let displaced_by = if case.word(2) == 3 { s + 4 } else { s };
        e.mem.set_u32(running + DISPLACEMENT, displaced_by);
        e.mem.set_u8(running + ACTIVE, u8::from(case.word(2) == 1));
        let runs = u32::from(case.word(2) != 0) << 4;
        let effects = [existing, 0, first, second, running];
        set_effects(e, &effects, case.word(0) | runs, case.word(1));
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// The sum of the magnitudes of two usage monitor effects, for every kind of float.
#[test]
fn magic_target_check_add_effect_usage_sum() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[Input::F32, Input::F32, Input::Of(NAN_CHOICES)])
    .max_cases(700)
    .float_sweep(200)
    .setup(|e, case| {
        world(e);
        let (first, second) = summands(case, 0);
        let s = spell(e, 0);
        let (this, added, _) = adding(e, s);
        let monitor = monitor_usage(e, s, added);
        e.mem.set_u32(added + MAGNITUDE, first);
        let existing = effect(e, s, monitor);
        e.mem.set_u32(existing + MAGNITUDE, second);
        set_effects(e, &[existing], 1, 0);
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// JIP LN NVSE's answer whether an alchemy item's effect keeps its duration: [`SEAM_ANSWER`], for the
/// alchemy item and effect it is given, or none.
fn chem_duration_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    e.mem.set_u32(CONFIG + 0x60, a[0]);
    e.mem.set_u32(CONFIG + 0x64, a[1]);
    let answer = e.mem.u32(SEAM_ANSWER);
    (answer != 2).then_some(answer)
}

/// `CheckAddEffect`'s entry points: the magic item (a withdrawal, an alchemy item, one of type 7 that is
/// none, another), a hostile effect, the target, the duration before and after, and JIP's seam (off, on
/// without a handler, with one that answers no, yes or nothing, and off with one that answers yes).
#[test]
fn magic_target_check_add_effect_duration() {
    /// JIP's fixes off, with a handler at the seam.
    const SEAM_OFF: u32 = 5;
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[1, 0]),
        Input::Of(&[0x4120_0000, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0, 0x3fa0_0000, 0x7f80_0001]),
        Input::Of(&[0, 1, 2, 3, 4, SEAM_OFF]),
    ])
    .max_cases(800)
    .setup(|e, case| {
        world(e);
        let s = match case.word(0) {
            0 => alchemy(e, 0) + 0x30,
            1 => spell(e, 10),
            2 => spell(e, 7),
            _ => spell(e, 0),
        };
        let (this, added, _) = adding(e, s);
        let its_item = e.mem.u32(added + ITEM);
        let setting = e.mem.u32(its_item + SETTING);
        e.mem.set_u32(setting + SETTING_FLAGS, case.word(1));
        e.mem.set_u32(IS_ACTOR, case.word(2));
        e.mem.set_u32(added + DURATION, case.word(3));
        e.mem.set_u32(ENTRY_POINT, case.word(4));
        let seam = case.word(5);
        if seam != 0 && seam != SEAM_OFF {
            e.set_jip_patches(jip_patches::FIXES);
        }
        if seam > 1 {
            e.on_site(SiteSlot::new(Owner::Jip, 0x0082_36fd), chem_duration_seam);
            let answer = if seam == SEAM_OFF { 1 } else { seam - 2 };
            e.mem.set_u32(SEAM_ANSWER, answer);
        }
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// Opens the stats menu in limb mode, with the limb of fade group 4 picked.
fn pick_limb(e: &mut Engine) {
    let menu = block(e, 0x300, &[]);
    e.mem.set_u8(menu + 0x2a0, 1);
    e.mem.set_u32(OPEN_MENU, menu);
    let picked = block(e, 0x4c, &[4]);
    e.mem.set_u32(FADE_OBJECT, picked);
}

/// `CheckAddEffect` of an effect that keeps a limb: the two archetypes and others, an effect of either
/// class or none, and a limb picked in the stats menu or not.
#[test]
fn magic_target_check_add_effect_limb() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[0x22, 0x23, 0x21, 0x24]),
        Input::Of(&[0x011a_13d0, 0x011a_118c, 0]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case| {
        world(e);
        let s = spell(e, 0);
        let (this, added, _) = adding(e, s);
        let its_item = e.mem.u32(added + ITEM);
        set_archetype(e, its_item, case.word(0), 0);
        e.mem.set_u32(added + CLASS, case.word(1));
        if case.word(2) != 0 {
            pick_limb(e);
        }
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// The words of `AddTarget` for an effect that takes the limb picked in the stats menu, and the effect.
fn adding_limb(e: &mut Engine) -> (Vec<u32>, u32) {
    world(e);
    let s = spell(e, 0);
    let (this, added, _) = adding(e, s);
    let its_item = e.mem.u32(added + ITEM);
    set_archetype(e, its_item, 0x22, 0);
    e.mem.set_u32(added + CLASS, 0x011a_13d0);
    pick_limb(e);
    (vec![this, CASTER_C, s, added, 0], added)
}

/// The limb, with the interface family on. `AddTarget` is what runs: the getters that the family reads in
/// place are also called by `CheckAddEffect`, and the comparison leaves them out only below the function
/// under test.
#[test]
fn magic_target_add_target_takes_the_picked_limb() {
    Diff::new(entry!(
        0x0082_30f0,
        adding::add_target(Ptr<target::MagicTarget>, u32, u32, u32, u32) -> bool
    ))
    .target()
    .ignore_calls(&[0x0081_0fd0, 0x0040_3c80, 0x0070_ed80, 0x0055_9450])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| adding_limb(e).0)
    .run()
    .assert_same();
    let mut e = Engine::new_untyped_for_test();
    let (words, added) = adding_limb(&mut e);
    e.call(0x0082_30f0, &words);
    assert_eq!(e.mem.u32(added + LIMB), 0x1e);
}

/// What `CheckAddEffect` does with the effects the target has, by spell type: the duration, the spell
/// item's flags and the effect's source, with an effect of the spell that matches or not, dispelled at
/// once or queued.
#[test]
fn magic_target_check_add_effect_replaces() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[0, 5, 6, 7, 8, 9, 4]),
        Input::Of(&[0x4120_0000, 0, 0x8000_0000, 0xbf80_0000, 0x7fc0_0000]),
        Input::Of(&[0, 2, !2 & 0xff]),
        // No source, one of the form type 0x19, one of another.
        Input::Of(&[2, 0, 1]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(1300)
    .setup(|e, case| {
        world(e);
        // A spell item: its magic item at +0x18, its flags at +0x40.
        let spell_item = block(e, 0x80, &[]);
        let s = spell_item + 0x18;
        e.mem.set_u32(s, SPELL_VTABLE);
        e.mem.set_u32(s + SPELL_TYPE, case.word(0));
        let (this, added, existing) = adding(e, s);
        e.mem.set_u8(spell_item + 0x40, case.word(2) as u8);
        e.mem.set_u32(added + DURATION, case.word(1));
        let source = match case.word(3) {
            0 => 0,
            1 => block(e, 0x10, &[0, 0x7777_7719]),
            _ => block(e, 0x10, &[0, 0x7777_7718]),
        };
        e.mem.set_u32(added + SOURCE, source);
        e.mem.set_u32(existing + SOURCE, source);
        if case.word(4) == 0 {
            e.mem.set_u8(existing + DONE, 1);
        }
        e.mem.set_u8(this + 5, case.word(5) as u8);
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// `CheckAddEffect` of an effect with flag 0x100: the setting's flags, and every choice of a null
/// effect, one whose item does not exclude the effect's and two of two spells whose items do.
#[test]
fn magic_target_check_add_effect_excludes() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(CHOICES_16),
        Input::Of(ENDS),
        Input::Of(&[0x1_0000, 0x2_0000, !0x3_0000 & !1]),
        Input::Of(&[0x100, !0x100]),
    ])
    .setup(|e, case| {
        world(e);
        let s = spell(e, 0);
        let (this, added, existing) = adding(e, s);
        e.mem.set_u32(added + FLAGS, case.word(3));
        let its_item = e.mem.u32(added + ITEM);
        let setting = e.mem.u32(its_item + SETTING);
        e.mem.set_u32(setting + SETTING_FLAGS, case.word(2));
        let other_spell = spell(e, 2);
        let other_item = item(e, 9, 0);
        let like = item(e, 1, 0);
        let effects = [
            0,
            effect(e, s, other_item),
            effect(e, other_spell, like),
            existing,
        ];
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// `CheckAddEffect`'s copy: none, or one for a list or without one, of an ingredient or another magic
/// item, logged with a stats object or without.
#[test]
fn magic_target_check_add_effect_copy() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0]),
        // The copy's magnitude and duration.
        Input::Of(&[0x3dcc_cccd, 0x7f80_0001]),
        Input::Of(&[0x3e99_999a, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        world(e);
        let s = alchemy(e, 0) + 0x30;
        e.mem.set_u32(s + SPELL_TYPE, 8);
        if case.word(2) != 0 {
            e.mem.set_u32(s, INGREDIENT_VTABLE);
        }
        let (this, added, _) = adding(e, s);
        let copy = e.mem.u32(COPY);
        e.mem.set_u32(copy + MAGNITUDE, case.word(5));
        e.mem.set_u32(copy + DURATION, case.word(6));
        if case.word(0) == 0 {
            e.mem.set_u32(COPY, 0);
        }
        if case.word(1) == 0 {
            e.mem.set_u32(EFFECT_LIST, 0);
        }
        if case.word(3) == 0 {
            e.mem.set_u32(STATS_OBJECT, 0);
        }
        e.mem.set_u8(LOG_IS_ON, case.word(4) as u8);
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// Where `CheckAddEffect` puts the copy among the effects the target has: before, between or after them,
/// beside an equal one, in the place of a null one, and in an empty list.
#[test]
fn magic_target_check_add_effect_inserts_in_order() {
    Diff::new(entry!(
        0x0082_3210,
        adding::check_add_effect(Ptr<target::MagicTarget>, u32, u32, u32) -> bool
    ))
    .adding_target()
    .inputs(&[
        // The first word of the copy's item, which its name and so its order come from.
        Input::Of(&[5, 1, 3, 7, 9]),
        Input::Of(&[0b1011, 0b1111, 0b0011, 0b0001, 0]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let s = spell(e, 8);
        let (this, added, _) = adding(e, s);
        let copy = e.mem.u32(COPY);
        let copy_item = e.mem.u32(copy + ITEM);
        e.mem.set_u32(copy_item, case.word(0));
        let [low, middle, high] = [2, 5, 8].map(|word| {
            let its_item = item(e, word, 0);
            effect(e, s, its_item)
        });
        let effects = [low, middle, 0, high];
        set_effects(e, &effects, case.word(1), case.word(2));
        vec![this, CASTER_C, s, added]
    })
    .run()
    .assert_same();
}

/// The spell item's flag 2, among the other bits of its byte.
#[test]
fn magic_target_spell_item_flag_2() {
    Diff::new(entry!(0x0082_3c20, adding::spell_item_flag_2(u32) -> bool))
        .target()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xfd, 0xff])])
        .setup(|e, case| {
            world(e);
            let spell_item = block(e, 0x44, &[0xffff_ffff; 0x10]);
            e.mem.set_u32(spell_item + 0x40, 0xffff_ff00 | case.word(0));
            vec![spell_item]
        })
        .run()
        .assert_same();
}

/// The flags words an active effect's flags are read from and changed in.
const FLAG_WORDS: &[u32] = &[0, 0x200, !0x200, MARKED, !MARKED, !0];

/// The words of a call on an active effect whose flags are the case's first word.
fn flagged(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let its_item = item(e, 1, 0);
    let s = spell(e, 0);
    let fx = effect(e, s, its_item);
    e.mem.set_u32(fx + FLAGS, case.word(0));
    vec![fx]
}

/// An active effect's flag 0x200.
#[test]
fn magic_target_has_flag_200() {
    Diff::new(entry!(0x0082_4080, target::has_flag_200(u32) -> bool))
        .target()
        .inputs(&[Input::Of(FLAG_WORDS)])
        .setup(flagged)
        .run()
        .assert_same();
}

/// The mark for removal, set and cleared.
#[test]
fn magic_target_mark_removed() {
    Diff::new(entry!(0x0082_40a0, target::mark_removed(u32, bool)))
        .target()
        .inputs(&[Input::Of(FLAG_WORDS), Input::Of(&[0, 1, 0x80, 0x100])])
        .setup(|e, case| {
            let mut words = flagged(e, case);
            words.push(case.word(1));
            words
        })
        .run()
        .assert_same();
}

/// The mark for removal, read.
#[test]
fn magic_target_is_marked_removed() {
    Diff::new(entry!(0x0082_40f0, target::is_marked_removed(u32) -> bool))
        .target()
        .inputs(&[Input::Of(FLAG_WORDS)])
        .setup(flagged)
        .run()
        .assert_same();
}

/// A queued dispel: the first one and one before others; a failed allocation stops.
#[test]
fn magic_target_queue_dispel() {
    Diff::new(entry!(
        0x0082_4290,
        target::queue_dispel(Ptr<target::MagicTarget>, u32, u32, u32)
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .expect_stops(|case| case.word(1) != 0)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        if case.word(0) != 0 {
            let queued = block(e, 0xc, &[1, 2, 3]);
            e.mem.set_u32(this + 8, queued);
        }
        e.mem.set_u32(ALLOCATION_FAILS, case.word(1));
        vec![this, 0x50_1111, 0x50_2222, 0x50_3333]
    })
    .run()
    .assert_same();
}

/// `DispelQueuedSpells`: every choice of a null entry and three dispels (of a spell, of one from a
/// caster, of one effect), with an empty last node or not.
#[test]
fn magic_target_dispel_queued_spells() {
    Diff::new(entry!(
        0x0082_4370,
        target::dispel_queued_spells(Ptr<target::MagicTarget>)
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_16), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let spells = [spell(e, 0), spell(e, 2), spell(e, 3)];
        let its_item = item(e, 1, 0);
        let effects: Vec<u32> = (0..6).map(|k| effect(e, spells[k / 2], its_item)).collect();
        e.mem.set_u32(effects[3] + CASTER, CASTER_B);
        let entries = [
            block(e, 0xc, &[spells[0], 0, 0]),
            0,
            block(e, 0xc, &[spells[1], CASTER_B, 0]),
            block(e, 0xc, &[spells[2], CASTER_A, effects[5]]),
        ];
        // The queue is built as a list and its first node copied into the target.
        set_effects(e, &entries, case.word(0), case.word(1));
        let queue = e.mem.u32(EFFECT_LIST);
        for k in [0, 4] {
            let word = e.mem.u32(queue + k);
            e.mem.set_u32(this + 8 + k, word);
        }
        set_effects(e, &effects, !0, 0);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The dispel of an effect item: a null effect, one that is done, of another spell, of another caster
/// and of another item, and two that match.
#[test]
fn magic_target_dispel_item() {
    Diff::new(entry!(
        0x0082_4570,
        target::dispel_item(Ptr<target::MagicTarget>, u32, u32, u32)
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_128),
        Input::Of(&[0, CASTER_A, CASTER_B]),
        Input::Of(ENDS),
    ])
    .max_cases(1200)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let other_spell = spell(e, 3);
        let its_item = item(e, 1, 0);
        let other_item = item(e, 1, 0);
        let effects = [
            effect(e, s, its_item),
            effect(e, s, its_item),
            0,
            effect(e, other_spell, its_item),
            effect(e, s, its_item),
            effect(e, s, other_item),
            effect(e, s, its_item),
        ];
        e.mem.set_u8(effects[1] + DONE, 1);
        e.mem.set_u32(effects[4] + CASTER, CASTER_B);
        set_effects(e, &effects, case.word(0), case.word(2));
        vec![this, its_item, s, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The dispel of an archetype: an effect that is done, of another archetype and of another caster, and
/// two that match. A null effect is passed over without a caster and stops with one.
#[test]
fn magic_target_dispel_archetype() {
    Diff::new(entry!(
        0x0082_4800,
        target::dispel_archetype(Ptr<target::MagicTarget>, u32, u32)
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_64),
        Input::Of(&[0, CASTER_A, CASTER_B]),
        Input::Of(ENDS),
    ])
    .max_cases(600)
    .expect_stops(|case| case.word(0) & 0b10_0000 != 0 && case.word(1) != 0 && case.word(2) != 2)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let of_7 = item(e, 1, 0);
        set_archetype(e, of_7, 7, 0);
        let of_8 = item(e, 1, 0);
        set_archetype(e, of_8, 8, 0);
        // The last effect is not null, so that the null one is no empty node.
        let effects = [
            effect(e, s, of_7),
            effect(e, s, of_7),
            effect(e, s, of_8),
            effect(e, s, of_7),
            effect(e, s, of_7),
            0,
            effect(e, s, of_8),
        ];
        e.mem.set_u8(effects[1] + DONE, 1);
        e.mem.set_u32(effects[3] + CASTER, CASTER_B);
        set_effects(e, &effects, case.word(0) | 0b100_0000, case.word(2));
        vec![this, 7, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The dispel of a source: none given, a null effect, one without a source, one that is done, one of
/// another source, and two that match.
#[test]
fn magic_target_dispel_source() {
    Diff::new(entry!(
        0x0082_48e0,
        target::dispel_source(Ptr<target::MagicTarget>, u32, bool)
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_64),
        Input::Of(&[0x50_0001, 0]),
        Input::Of(&[0, 1]),
        Input::Of(ENDS),
    ])
    .max_cases(800)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let mut of = |source: u32| {
            let fx = effect(e, s, its_item);
            e.mem.set_u32(fx + SOURCE, source);
            fx
        };
        let effects = [
            of(0x50_0001),
            of(0x50_0001),
            0,
            of(0),
            of(0x50_0002),
            of(0x50_0001),
        ];
        e.mem.set_u8(effects[1] + DONE, 1);
        set_effects(e, &effects, case.word(0), case.word(3));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The dispel of every effect: a null one, one that is done and two others.
#[test]
fn magic_target_dispel_all() {
    Diff::new(entry!(
        0x0082_4970,
        target::dispel_all(Ptr<target::MagicTarget>)
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_16), Input::Of(ENDS)])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 3);
        let its_item = item(e, 1, 0);
        let effects = [
            effect(e, s, its_item),
            0,
            effect(e, s, its_item),
            effect(e, s, its_item),
        ];
        e.mem.set_u8(effects[0] + DONE, 1);
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

/// The dispel of the listed spell types: an effect of each type, of a magic item that is an enchantment
/// (of two casting types) or none, beside a null one and one that stays.
#[test]
fn magic_target_dispel_listed_types() {
    Diff::new(entry!(
        0x0082_49d0,
        target::dispel_listed_types(Ptr<target::MagicTarget>, bool)
    ))
    .target()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0b111, 0b010, 0]),
        Input::Of(ENDS),
    ])
    .max_cases(800)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        // An enchantment: its magic item at +0x18, its casting type at +0x34.
        let enchantment = block(e, 0x60, &[]);
        let s = enchantment + 0x18;
        let table = if case.word(1) == 2 {
            SPELL_VTABLE
        } else {
            ENCHANTMENT_VTABLE
        };
        e.mem.set_u32(s, table);
        e.mem.set_u32(s + SPELL_TYPE, case.word(0));
        e.mem.set_u32(enchantment + 0x34, case.word(1) & 1);
        let its_item = item(e, 1, 0);
        let stays = spell(e, 4);
        let effects = [0, effect(e, s, its_item), effect(e, stays, its_item)];
        set_effects(e, &effects, case.word(3), case.word(4));
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The displacement of a spell's effects: a null one, one of another spell and two that match.
#[test]
fn magic_target_displace_spell() {
    Diff::new(entry!(
        0x0082_4df0,
        target::displace_spell(Ptr<target::MagicTarget>, u32, u32)
    ))
    .target()
    .inputs(&[Input::Of(CHOICES_16), Input::Of(ENDS)])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let s = spell(e, 10);
        let other_spell = spell(e, 10);
        let its_item = item(e, 1, 0);
        let effects = [
            effect(e, s, its_item),
            0,
            effect(e, other_spell, its_item),
            effect(e, s, its_item),
        ];
        set_effects(e, &effects, case.word(0), case.word(1));
        vec![this, 0x50_4444, s]
    })
    .run()
    .assert_same();
}

/// The order of two effects: the settings' flags that they have no duration or magnitude, and every kind
/// of float for both.
#[test]
fn magic_target_compare_effects() {
    const SETTING_FLAG_WORDS: &[u32] = &[0, 0x80, 0x100, 0x180, !0x180];
    Diff::new(entry!(0x0082_5270, adding::compare_effects(u32, u32) -> i32))
        .adding_target()
        .stack_bytes(0x240)
        .inputs(&[
            Input::Of(SETTING_FLAG_WORDS),
            Input::Of(SETTING_FLAG_WORDS),
            Input::F32,
            Input::F32,
        ])
        .setup(|e, case| {
            world(e);
            let s = spell(e, 0);
            let mut of = |word: u32, flags: u32, magnitude: f32, duration: f32| {
                let its_item = item(e, word, flags);
                let fx = effect(e, s, its_item);
                e.mem.set_u32(fx + MAGNITUDE, magnitude.to_bits());
                e.mem.set_u32(fx + DURATION, duration.to_bits());
                fx
            };
            let first = of(3, case.word(0), case.f32(2), case.f32(3));
            let second = of(8, case.word(1), case.f32(3), 12.5);
            vec![first, second]
        })
        .run()
        .assert_same();
}

/// The form id of an actor and of another target's stats object.
#[test]
fn magic_target_form_id() {
    Diff::new(entry!(
        0x0082_54c0,
        target::target_form_id(Ptr<target::MagicTarget>) -> u32
    ))
    .target()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        e.mem.set_u32(this - 0x94 + 0xc, 0x0012_3456);
        let stats = block(e, 0x10, &[0, 0, 0, 0x0065_4321]);
        e.mem.set_u32(STATS_OBJECT, stats);
        e.mem.set_u32(IS_ACTOR, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

/// The magic target of a form id: no form, one that is no target and one that is.
#[test]
fn magic_target_by_form_id() {
    Diff::new(entry!(0x0082_5550, target::target_by_form_id(u32) -> u32))
        .target()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[1, 0])])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                let form = block(e, 0x10, &[FORM_VTABLE]);
                e.mem.set_u32(FOUND_FORM, form);
            }
            e.mem.set_u32(FORM_IS_TARGET, case.word(1));
            vec![0x0012_3456]
        })
        .run()
        .assert_same();
}

/// The search for a withdrawal, of a spell or any: a null effect, one without a spell, one of another
/// spell type, one of another displacement spell, an inactive one and two that match.
#[test]
fn magic_target_withdrawal_runs() {
    Diff::new(entry!(
        0x0082_5610,
        target::withdrawal_runs(Ptr<target::MagicTarget>, u32, bool) -> bool
    ))
    .target()
    .inputs(&[
        Input::Of(CHOICES_128),
        Input::Of(&[0x50_5555, 0]),
        Input::Of(&[0, 1]),
        Input::Of(ENDS),
    ])
    .max_cases(1600)
    .setup(|e, case| {
        world(e);
        let this = actor(e);
        let withdrawal = spell(e, 10);
        let other = spell(e, 9);
        let its_item = item(e, 1, 0);
        let mut of = |s: u32, displaced_by: u32| {
            let fx = effect(e, s, its_item);
            e.mem.set_u32(fx + DISPLACEMENT, displaced_by);
            fx
        };
        let effects = [
            0,
            of(0, 0x50_5555),
            of(other, 0x50_5555),
            of(withdrawal, 0x50_6666),
            of(withdrawal, 0x50_5555),
            of(withdrawal, 0x50_5555),
            of(withdrawal, 0x50_5555),
        ];
        e.mem.set_u8(effects[4] + ACTIVE, 0);
        set_effects(e, &effects, case.word(0), case.word(3));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}
