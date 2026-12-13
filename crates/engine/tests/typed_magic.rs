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

// The active effects.
#[path = "typed_magic/active_effect.rs"]
mod active_effect;
// The absorb effects.
#[path = "typed_magic/absorb_effect.rs"]
mod absorb_effect;
// The associated-item effects.
#[path = "typed_magic/associated_item_effect.rs"]
mod associated_item_effect;
// The character listener spell.
#[path = "typed_magic/bhk_character_listener_spell.rs"]
mod bhk_character_listener_spell;
// The telekinesis listeners.
#[path = "typed_magic/bhk_telekinesis_listener.rs"]
mod bhk_telekinesis_listener;
// The bound item effects.
#[path = "typed_magic/bound_item_effect.rs"]
mod bound_item_effect;
// The small effect subclasses: calm, cure, command creature and command humanoid.
#[path = "typed_magic/effect_classes.rs"]
mod effect_classes;
// The chameleon effects.
#[path = "typed_magic/chameleon_effect.rs"]
mod chameleon_effect;
// The command effects.
#[path = "typed_magic/command_effect.rs"]
mod command_effect;
// The concussion effects.
#[path = "typed_magic/concussion_effect.rs"]
mod concussion_effect;
// The darkness effects.
#[path = "typed_magic/darkness_effect.rs"]
mod darkness_effect;
// The demoralize effects.
#[path = "typed_magic/demoralize_effect.rs"]
mod demoralize_effect;
// The detect life effects.
#[path = "typed_magic/detect_life_effect.rs"]
mod detect_life_effect;
// The disintegrate armor effects.
#[path = "typed_magic/disintegrate_armor_effect.rs"]
mod disintegrate_armor_effect;
// The disintegrate weapon effects.
#[path = "typed_magic/disintegrate_weapon_effect.rs"]
mod disintegrate_weapon_effect;
// The dispel effects.
#[path = "typed_magic/dispel_effect.rs"]
mod dispel_effect;
// The lock effects.
#[path = "typed_magic/lock_effect.rs"]
mod lock_effect;
// The frenzy effects.
#[path = "typed_magic/frenzy_effect.rs"]
mod frenzy_effect;
// The invisibility effects.
#[path = "typed_magic/invisibility_effect.rs"]
mod invisibility_effect;
// The limb condition effects.
#[path = "typed_magic/limb_condition_effect.rs"]
mod limb_condition_effect;
// The light effects.
#[path = "typed_magic/light_effect.rs"]
mod light_effect;
// The alchemy and ingredient items and the effect archetypes.
#[path = "typed_magic/items.rs"]
mod items;
// The ball projectile.
#[path = "typed_magic/magic_ball_projectile.rs"]
mod magic_ball_projectile;
// The bolt projectile.
#[path = "typed_magic/magic_bolt_projectile.rs"]
mod magic_bolt_projectile;
// The fog projectile.
#[path = "typed_magic/magic_fog_projectile.rs"]
mod magic_fog_projectile;
// The magic caster's basics.
#[path = "typed_magic/magic_caster.rs"]
mod magic_caster;
// The magic caster's target search.
#[path = "typed_magic/magic_caster_targets.rs"]
mod magic_caster_targets;
// The magic caster's explosions.
#[path = "typed_magic/magic_caster_explosion.rs"]
mod magic_caster_explosion;
// The magic caster's projectile and light.
#[path = "typed_magic/magic_caster_projectile.rs"]
mod magic_caster_projectile;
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
