//! The differential test of every typed function of the magic family (`engine_typed::magic`)
//! against its translation, one file per group of the family's units under `typed_magic/`. The
//! family's row is `Threads::Both`, so each comparison runs under both control words.

use engine as _;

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
