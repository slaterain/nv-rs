//! The differential test of every typed function of the magic family (`engine_typed::magic`)
//! against its translation, one file per group of the family's units under `typed_magic/`. The
//! family's row is `Threads::Both`, so each comparison runs under both control words.

use engine as _;
use engine_core::{Engine, Ret};

/// What a stand-in that answers in `EAX` returns.
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// What a stand-in that answers in `ST0` returns.
fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// A block that starts with `words`, the rest zero.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    for k in 0..size / 4 {
        let word = words.get(k as usize).copied().unwrap_or(0);
        e.mem.set_u32(at + 4 * k, word);
    }
    at
}

/// Links `items` into the list that starts at `node`, with an empty node after them when `tail`.
fn link(e: &mut Engine, mut node: u32, items: &[u32], tail: bool) {
    for (k, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if tail || k + 1 < items.len() {
            let next = block(e, 8, &[]);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

// The RTTI records the crt family's `__RTDynamicCast` reads.
#[path = "rtti/records.rs"]
mod rtti_records;

// The alchemy and ingredient items and the effect archetypes.
#[path = "typed_magic/items.rs"]
mod items;
// The effect item lists.
#[path = "typed_magic/effect_lists.rs"]
mod effect_lists;
// The effect settings and their collection.
#[path = "typed_magic/settings.rs"]
mod settings;
// The enchantment items.
#[path = "typed_magic/enchantments.rs"]
mod enchantments;
// The magic targets' active effects.
#[path = "typed_magic/magic_target.rs"]
mod magic_target;
// The active effects' constructor, destructor and flags.
#[path = "typed_magic/active_effect.rs"]
mod active_effect;
// The effect classes' constructors, factories and destructors.
#[path = "typed_magic/effect_units.rs"]
mod effect_units;
// The effect classes' constructors and destructors.
#[path = "typed_magic/effects.rs"]
mod effects;
// The magic target's base.
#[path = "typed_magic/magic_target_base.rs"]
mod magic_target_base;
// The arrays of 4-byte elements.
#[path = "typed_magic/arrays.rs"]
mod arrays;
// The projectiles.
#[path = "typed_magic/projectiles.rs"]
mod projectiles;
// The magic fog projectile.
#[path = "typed_magic/fog_projectile.rs"]
mod fog_projectile;
// The magic hit effects.
#[path = "typed_magic/hit_effects.rs"]
mod hit_effects;
// The turn undead effect.
#[path = "typed_magic/turn_undead.rs"]
mod turn_undead;
// The shield effect.
#[path = "typed_magic/shield_effect.rs"]
mod shield_effect;
// The script effect.
#[path = "typed_magic/script_effect.rs"]
mod script_effect;
// The sun damage effect.
#[path = "typed_magic/sun_damage.rs"]
mod sun_damage;
// The telekinesis listener, the Havok array headers and the telekinesis effect.
#[path = "typed_magic/telekinesis.rs"]
mod telekinesis;
// The summon creature effect.
#[path = "typed_magic/summon_creature.rs"]
mod summon_creature;
