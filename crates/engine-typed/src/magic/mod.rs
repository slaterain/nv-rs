//! The magic family: the game's magic items and effects (`fallout shared/magic` in the Xbox PDB's
//! units, `crates/engine-fallout-magic`), native: the alchemy, enchantment and ingredient items,
//! their effect item lists, the effect settings and their collection, the effect archetypes'
//! activation, and the magic targets' active effects (`fallout/magic`).
//!
//! **Threads.** Effect settings and the items' effect lists are read by the main thread (the
//! forms' load, the menus, the player's consumption) and by the AI threads (the actors' choice of
//! a potion or an aid item, their active effects): [`Threads::Both`]. **Floats.** Each x87 step
//! is computed at the running thread's precision, 24 bits on main and 53 bits on the others, and
//! stored as a float where the exe stores one: through engine-core's x87 helpers or
//! `crate::native::Real`.
//!
//! - [`alchemy_item`]: the Xbox PDB unit `fallout shared/magic/alchemyitem` (`alchemyitem.rs`).
//! - [`active_effect`]: the unit `fallout/magic/activeeffect` (`activeeffect.rs`).
//! - [`arrays`]: the 4-byte element arrays of the unit `fallout/magic` (`run_00822780.rs`).
//! - [`effect_archetype`]: the unit `effectarchetype` (`effectarchetype.rs`).
//! - [`effect_classes`]: the effect classes of `run_0080*.rs` and `run_0082*.rs`.
//! - [`effect_item_list`]: the unit `effectitemlist` (`effectitemlist.rs`).
//! - [`effect_setting`]: the unit `effectsetting` (`effectsetting.rs`).
//! - [`effect_setting_collection`]: the unit `effectsettingcollection`
//!   (`effectsettingcollection.rs`).
//! - [`enchantment_item`]: the unit `enchantmentitem` (`enchantmentitem.rs`).
//! - [`fog_projectile`]: the magic fog projectile (`run_0081a920.rs`).
//! - [`hit_effects`]: the magic hit effects and the shader hit helper (`run_0080cec0.rs`,
//!   `run_0081b650.rs`, `run_0081c530.rs`, `run_0081f000.rs`).
//! - [`ingredient_item`]: the unit `ingredientitem` (`ingredientitem.rs`).
//! - [`magic_target`]: the unit `fallout/magic/magictarget` (`magictarget.rs`).
//! - [`magic_target_adding`]: the same unit's functions that add an effect.
//! - [`magic_target_base`]: the magic target's base (`run_008229d0.rs`, `run_008255a0.rs`).
//! - [`non_actor_magic`]: the unit `run_00825a10` (`run_00825a10.rs`).
//! - [`open_effect`]: the units `run_008260b0` and `run_00826260` (`run_008260b0.rs`,
//!   `run_00826260.rs`).
//! - [`projectiles`]: the projectile classes (`run_0080f660.rs`, `run_008117d0.rs`,
//!   `run_00819250.rs`, `run_0081db60.rs`, `run_0081f000.rs`).
//! - [`script_effect`]: the unit `scripteffect` (`scripteffect.rs`).
//! - [`shield_effect`]: the unit `shieldeffect` (`shieldeffect.rs`).
//! - [`summon_creature_effect`]: the unit `summoncreatureeffect` (`summoncreatureeffect.rs`).
//! - [`sun_damage_effect`]: the unit `sundamageeffect` (`sundamageeffect.rs`).
//! - [`telekinesis`]: the telekinesis listener and the Havok array headers (`run_008070d0.rs`,
//!   `run_00807bf0.rs`).
//! - [`telekinesis_effect`]: the unit `telekinesiseffect` (`telekinesiseffect.rs`).
//! - [`turn_undead_effect`]: the unit `turnundeadeffect` (`turnundeadeffect.rs`).
//! - [`value_modifier_effect`]: the unit `run_0082ba60` (`run_0082ba60.rs`).

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod absorb_effect;
pub mod active_effect;
pub mod active_effect_base;
pub mod alchemy_item;
pub mod arrays;
pub mod associated_item_effect;
pub mod bhk_character_listener_spell;
pub mod bhk_telekinesis_listener;
pub mod bound_item_effect;
pub mod calm_effect;
pub mod chameleon_effect;
pub mod command_creature_effect;
pub mod command_effect;
pub mod command_humanoid_effect;
pub mod concussion_effect;
pub mod cure_effect;
pub mod darkness_effect;
pub mod demoralize_effect;
pub mod detect_life_effect;
pub mod disintegrate_armor_effect;
pub mod disintegrate_weapon_effect;
pub mod dispel_effect;
pub mod effect_archetype;
pub mod effect_classes;
pub mod effect_item_list;
pub mod effect_setting;
pub mod effect_setting_collection;
pub mod enchantment_item;
pub mod fog_projectile;
pub mod frenzy_effect;
pub mod hit_effects;
pub mod ingredient_item;
pub mod invisibility_effect;
pub mod light_effect;
pub mod limb_condition_effect;
pub mod lock_effect;
pub mod magic_ball_projectile;
pub mod magic_bolt_projectile;
pub mod magic_caster;
pub mod magic_caster_explosion;
pub mod magic_caster_projectile;
pub mod magic_caster_targets;
pub mod magic_fog_projectile;
pub mod magic_target;
pub mod magic_target_adding;
pub mod magic_target_base;
pub mod non_actor_magic;
pub mod open_effect;
pub mod projectiles;
pub mod script_effect;
pub mod shield_effect;
pub mod summon_creature_effect;
pub mod sun_damage_effect;
pub mod telekinesis;
pub mod telekinesis_effect;
pub mod turn_undead_effect;
pub mod value_modifier_effect;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(51);

/// `NV_TYPED=magic:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static MAGIC: Family = Family {
    name: "magic",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = alchemy_item::funcs();
    all.extend(absorb_effect::funcs());
    all.extend(associated_item_effect::funcs());
    all.extend(bhk_character_listener_spell::funcs());
    all.extend(bhk_telekinesis_listener::funcs());
    all.extend(bound_item_effect::funcs());
    all.extend(calm_effect::funcs());
    all.extend(chameleon_effect::funcs());
    all.extend(command_creature_effect::funcs());
    all.extend(command_effect::funcs());
    all.extend(command_humanoid_effect::funcs());
    all.extend(concussion_effect::funcs());
    all.extend(cure_effect::funcs());
    all.extend(darkness_effect::funcs());
    all.extend(demoralize_effect::funcs());
    all.extend(detect_life_effect::funcs());
    all.extend(disintegrate_armor_effect::funcs());
    all.extend(disintegrate_weapon_effect::funcs());
    all.extend(dispel_effect::funcs());
    all.extend(frenzy_effect::funcs());
    all.extend(invisibility_effect::funcs());
    all.extend(light_effect::funcs());
    all.extend(limb_condition_effect::funcs());
    all.extend(lock_effect::funcs());
    all.extend(magic_ball_projectile::funcs());
    all.extend(magic_bolt_projectile::funcs());
    all.extend(magic_caster::funcs());
    all.extend(magic_caster_explosion::funcs());
    all.extend(magic_caster_projectile::funcs());
    all.extend(magic_caster_targets::funcs());
    all.extend(magic_fog_projectile::funcs());
    all.extend(active_effect::funcs());
    all.extend(active_effect_base::funcs());
    all.extend(arrays::funcs());
    all.extend(effect_archetype::funcs());
    all.extend(effect_classes::funcs());
    all.extend(effect_item_list::funcs());
    all.extend(effect_setting::funcs());
    all.extend(effect_setting_collection::funcs());
    all.extend(enchantment_item::funcs());
    all.extend(fog_projectile::funcs());
    all.extend(hit_effects::funcs());
    all.extend(ingredient_item::funcs());
    all.extend(magic_target::funcs());
    all.extend(magic_target_adding::funcs());
    all.extend(magic_target_base::funcs());
    all.extend(non_actor_magic::funcs());
    all.extend(open_effect::funcs());
    all.extend(projectiles::funcs());
    all.extend(script_effect::funcs());
    all.extend(shield_effect::funcs());
    all.extend(summon_creature_effect::funcs());
    all.extend(sun_damage_effect::funcs());
    all.extend(telekinesis::funcs());
    all.extend(telekinesis_effect::funcs());
    all.extend(turn_undead_effect::funcs());
    all.extend(value_modifier_effect::funcs());
    all
}
