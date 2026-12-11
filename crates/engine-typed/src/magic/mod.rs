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
//! - [`effect_archetype`]: the unit `effectarchetype` (`effectarchetype.rs`).
//! - [`effect_item_list`]: the unit `effectitemlist` (`effectitemlist.rs`).
//! - [`effect_setting`]: the unit `effectsetting` (`effectsetting.rs`).
//! - [`effect_setting_collection`]: the unit `effectsettingcollection`
//!   (`effectsettingcollection.rs`).
//! - [`enchantment_item`]: the unit `enchantmentitem` (`enchantmentitem.rs`).
//! - [`ingredient_item`]: the unit `ingredientitem` (`ingredientitem.rs`).
//! - [`magic_target`]: the unit `fallout/magic/magictarget` (`magictarget.rs`).
//! - [`magic_target_adding`]: the same unit's functions that add an effect.
//! - [`non_actor_magic`]: the unit `run_00825a10` (`run_00825a10.rs`).
//! - [`open_effect`]: the units `run_008260b0` and `run_00826260` (`run_008260b0.rs`,
//!   `run_00826260.rs`).
//! - [`script_effect`]: the unit `scripteffect` (`scripteffect.rs`).
//! - [`shield_effect`]: the unit `shieldeffect` (`shieldeffect.rs`).
//! - [`summon_creature_effect`]: the unit `summoncreatureeffect` (`summoncreatureeffect.rs`).
//! - [`sun_damage_effect`]: the unit `sundamageeffect` (`sundamageeffect.rs`).
//! - [`telekinesis_effect`]: the unit `telekinesiseffect` (`telekinesiseffect.rs`).
//! - [`turn_undead_effect`]: the unit `turnundeadeffect` (`turnundeadeffect.rs`).
//! - [`value_modifier_effect`]: the unit `run_0082ba60` (`run_0082ba60.rs`).

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod alchemy_item;
pub mod effect_archetype;
pub mod effect_item_list;
pub mod effect_setting;
pub mod effect_setting_collection;
pub mod enchantment_item;
pub mod ingredient_item;
pub mod magic_target;
pub mod magic_target_adding;
pub mod non_actor_magic;
pub mod open_effect;
pub mod script_effect;
pub mod shield_effect;
pub mod summon_creature_effect;
pub mod sun_damage_effect;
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
    all.extend(effect_archetype::funcs());
    all.extend(effect_item_list::funcs());
    all.extend(effect_setting::funcs());
    all.extend(effect_setting_collection::funcs());
    all.extend(enchantment_item::funcs());
    all.extend(ingredient_item::funcs());
    all.extend(magic_target::funcs());
    all.extend(magic_target_adding::funcs());
    all.extend(non_actor_magic::funcs());
    all.extend(open_effect::funcs());
    all.extend(script_effect::funcs());
    all.extend(shield_effect::funcs());
    all.extend(summon_creature_effect::funcs());
    all.extend(sun_damage_effect::funcs());
    all.extend(telekinesis_effect::funcs());
    all.extend(turn_undead_effect::funcs());
    all.extend(value_modifier_effect::funcs());
    all
}
