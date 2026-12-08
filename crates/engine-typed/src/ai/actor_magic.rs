//! The magic half of `Actor` (its own Xbox PDB source unit): eating and
//! drinking's use of an alchemy item, the casts a hit makes, the permanent magic (abilities and the
//! enchantments of worn items: cast, dispelled, preloaded, unloaded), `AddSpell` and `RemoveSpell`,
//! the actor's overrides of the `MagicCaster` virtuals (the caster at actor +0x88) and of the
//! `MagicTarget` virtuals (the target at actor +0x94), the radiation resistance multiplier, the
//! alpha and its multipliers, the hit shaders, the cast powers' list and the refraction.
//!
//! - `Actor::Eat` (`008c1de0`) and `Actor::CastAlchemy` (`008c2090`); `Actor::DrinkPotion`
//!   (`008c1f80`) stays a call by address: a fix replaces it (`overridable.tsv`), and the
//!   translation answers at its address.
//! - The casts a hit makes (`008c2190`: the spell, the weapon's enchantment, the poison; JIP LN's
//!   G118 seam kept in place), a weapon's or armour's enchantment (`008c2630`) and a worn item's
//!   (`008c1cd0`).
//! - `Actor::CastPermanentMagic` (`008c26e0`) and the permanent magic's dispel (`008c2b60`),
//!   preload (`008c2e50`) and unload (`008c30a0`), with the flag byte's bit 4 (`008c2e30`).
//! - `Actor::AddSpell` (`008c32f0`) and `Actor::RemoveSpell` (`008c3400`).
//! - The caster's virtuals: the refused cast's message (`008c3530`), the casting object
//!   (`008c3650`), the casting step (`008c3790`) and the target's start (`008c39b0`), the process
//!   forwarders (`008c3fb0`, `008c4020`, `008c4470`, `008c44c0`, `008c4510`, `008c45a0`), the
//!   cast check (`008c45e0`) and the effectiveness (`008c4610`).
//! - The target's virtuals: an effect's multiplier (`008c40e0`), `Actor::EffectAdded`
//!   (`008c4ab0`), the process's slot 0x5cc (`008c4cb0`), the two hit shaders (`008c4d10`,
//!   `008c4e10`, with their ids `008c4e00`, `008c4f00`) and the target list's slot 0x38
//!   (`008c4f10`); the target's apply (`008c48d0`), with JIP LN's OnHitEvent mark around its
//!   action flag's call (seam `0x8C49B7`) kept in place.
//! - `Actor::GetRadiationResistanceMult` (`008c4330`) and its reset (`008c4400`).
//! - `Actor::UpdateAlpha` (`008c4640`), `GetAlphaMult` and `SetAlphaMult` (`008c4850`,
//!   `008c4890`) and the process's alpha (`008c4790`, `008c47d0`, `008c47f0`, `008c4830`).
//! - The cast powers' list at +0xf4: find (`008c5000`), test (`008c4fe0`), remove (`008c4f90`)
//!   and `Actor::DeleteCastPowers` (`008c5090`).
//! - The refraction: its set (`008c50f0`) and `Actor::IsRefractive` (`008c51c0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the C runtime's dynamic cast
//! and allocator, the delete, the settings' readers, the effect item list's tests, the float
//! minimum, the extra data's refraction and base form, the scene's nodes and controllers, the
//! magic target's spell test and dispels, the actor base data's fatigue, the animation group's
//! kind, the player's 3D and animation). Every slot is called through the slot, and every other
//! callee by address, as the exe calls it: `Script::SetActionFlag` and the HUD message stay calls
//! by address, as a fix can override them.
//!
//! **Threads and floats.** The magic update runs on main and on the AI threads, so the family's
//! row says both. Most floats are moved (a load that quiets a signalling NaN, a sign flip, a
//! constant) or compared as the exe's `FCOMP` and flag tests compare them. The three computed
//! ones are the exe's x87 steps at the running thread's precision (`engine_core::x87`): the
//! radiation multiplier's `1 - m * c`, the light's product and the alpha's product, each stored
//! as the exe stores it.

use super::{
    actor_ammo, actor_frame, actor_life_state, actor_p6b, actor_update, movement, word_as, FAMILY,
};
use crate::magic::{self, effect_item_list, magic_target};
use crate::{
    ai_queries, animation, crt, dispatch, draw, draw_f, extra_data, forms, game_update, interface,
    scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor's magic caster and magic target bases, its process (+0x68) and its cached radiation
/// resistance multiplier (+0x19c); the caster's light (caster +4, actor +0x8c); the process's
/// alpha (+0x2b0); the cast powers' list (+0xf4).
const MAGIC_CASTER: u32 = 0x88;
const MAGIC_TARGET: u32 = 0x94;
const PROCESS: u32 = 0x68;
const RADIATION_MULT: u32 = 0x19c;
const PROCESS_ALPHA: u32 = 0x2b0;
const CAST_POWERS: u32 = 0xf4;
/// The object `0047c850` is asked about, the "cannot use" message setting and the sad Vault Boy
/// icon's path.
const ACTION_FLAG_OBJECT: u32 = 0x011d_e45c;
const CANNOT_USE_MESSAGE: u32 = 0x011d_39fc;
const SAD_ICON_PATH: u32 = 0x0102_08a0;
/// The process lists.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The settings: the radiation limit (`011d0ad8`).
const RADIATION_LIMIT_SETTING: u32 = 0x011d_0ad8;
/// The hit shaders' ids.
const HIT_SHADER_3584: u32 = 0x011c_3584;
const HIT_SHADER_3580: u32 = 0x011c_3580;
/// The five worn slots the permanent magic's dispel, preload and unload walk, and the number
/// `CastPermanentMagic` walks.
const WORN_SLOT_TABLE: u32 = 0x011a_337c;
const WORN_SLOTS: u32 = 20;
/// The exe's constants: the HUD message's seconds (a float), 0.0 (a double), the radiation
/// multiplier's reset (a float), its default limit (a float) and factor (a double), the magic
/// light's fade (a float) and scale (a double), the player's alpha scale (a float).
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const RADIATION_RESET: u32 = 0x0101_2054;
const RADIATION_LIMIT: u32 = 0x0101_6410;
const RADIATION_FACTOR: u32 = 0x0101_6408;
const LIGHT_FADE: u32 = 0x0108_5350;
const LIGHT_SCALE: u32 = 0x0101_de30;
const PLAYER_ALPHA_SCALE: u32 = 0x011a_3b38;
/// The type data `00653270` is given with a node.
const CONTROLLER_TYPE: u32 = 0x011f_36ac;

/// The run-time type descriptors given to `__RTDynamicCast`.
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_ENCHANTMENT_ITEM: u32 = 0x0118_3594;
const TYPE_MAGIC_CASTER: u32 = 0x011a_1224;
const TYPE_ACTOR: u32 = 0x0118_46d4;

/// `Actor::DrinkPotion` (a fix replaces it), `Script::SetActionFlag` and the HUD message (fixes
/// override them): called by address.
const DRINK_POTION: u32 = 0x008c_1f80;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const HUD_MESSAGE: u32 = 0x0070_52f0;
/// The callees called by address: a form's type byte, a reference's extra data list,
/// `PlayerCharacter::AddEatDrinkItem`, `MagicCaster::ReleaseCast`, the base data's spell list's
/// add, test and removal, the kinds' test, the default object, the list's first node, the
/// inventory changes and their worn item, the worn item's delete.
const TYPE_BYTE: u32 = 0x0040_1170;
const EXTRA_LIST: u32 = 0x005d_43c0;
const ADD_EAT_DRINK_ITEM: u32 = 0x0095_d0b0;
const RELEASE_CAST: u32 = 0x0081_5870;
const SPELL_LIST_ADD: u32 = 0x0048_d170;
const SPELL_LIST_HAS: u32 = 0x0048_d830;
const SPELL_LIST_REMOVE: u32 = 0x0048_d8d0;
const KIND_IS_PERMANENT: u32 = 0x0080_4b30;
const DEFAULT_OBJECT: u32 = 0x0058_db10;
const FIRST_NODE: u32 = 0x0071_7e50;
const INVENTORY_CHANGES: u32 = 0x004b_f220;
const WORN_ITEM: u32 = 0x004c_8c10;
const DELETE_WORN_ITEM: u32 = 0x0044_59e0;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// `FLD dword` of the float at `at`, its bits as `FSTP` stores them again (a signalling NaN
/// quieted).
fn moved(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// `pointer ? pointer + offset : 0`, the compiler's null-keeping adjustment to a base.
fn plus(pointer: u32, offset: u32) -> u32 {
    if pointer == 0 {
        0
    } else {
        pointer.wrapping_add(offset)
    }
}

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn runtime_cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0, source, target, 0)
    )
}

/// The data word of a list node: `[node]` through `006815c0`.
fn node_value(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn word_at_8(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The actor's base form through `004181e0`.
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

/// The enchantable part of `form` (a bound object), 0 for none.
fn enchantable(e: &mut Engine, form: u32) -> u32 {
    runtime_cast(e, form, TYPE_BOUND_OBJECT, TYPE_ENCHANTABLE_FORM)
}

/// The actor's slot 0x17c with the ten words the use of an item always passes: (item, extra, 1,
/// 0, 0, 0, 0, 0, 1, 0).
fn finish_use(e: &mut Engine, actor: u32, item: u32, extra: u32) {
    e.vcall(
        actor,
        0x17c,
        &args![item, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

/// The caster's slot 0x40 with `source`, then `MagicCaster::ReleaseCast(released)`.
fn cast_and_release(e: &mut Engine, actor: u32, source: u32, released: u32) {
    let caster = actor.wrapping_add(MAGIC_CASTER);
    e.vcall(caster, 0x40, &args![source]);
    e.call(RELEASE_CAST, &args![caster, released]);
}

/// The caster's slots 0x40 (`source`) and 0x48 (`target`), then `MagicCaster::ReleaseCast`.
fn cast_at(e: &mut Engine, actor: u32, source: u32, target: u32, released: u32) {
    let caster = actor.wrapping_add(MAGIC_CASTER);
    e.vcall(caster, 0x40, &args![source]);
    e.vcall(caster, 0x48, &args![target]);
    e.call(RELEASE_CAST, &args![caster, released]);
}

/// The kind of a magic item (its member +0x18's slot 0x18) passes `00804b30`.
fn kind_is_permanent(e: &mut Engine, item: u32) -> bool {
    let kind = e.vcall(item.wrapping_add(0x18), 0x18, &[]).u32();
    e.call(KIND_IS_PERMANENT, &args![kind]).bool()
}

/// Walks the actor's two effect lists (the base form's list at +0x7c, then the list at +0x2c of
/// what the actor's slot 0x37c answers, asked again when it answers one), calling `visit(effect,
/// second list)` with every node's data word.
fn for_each_effect(e: &mut Engine, actor: u32, mut visit: impl FnMut(&mut Engine, u32, bool)) {
    let base = base_form(e, actor);
    let mut node = e.call(FIRST_NODE, &args![base.wrapping_add(0x7c)]).u32();
    while node != 0 {
        let effect = node_value(e, node);
        visit(e, effect, false);
        node = next_node(e, node);
    }
    let mut node = if e.vcall(actor, 0x37c, &[]).u32() != 0 {
        let owner = e.vcall(actor, 0x37c, &[]).u32();
        e.call(FIRST_NODE, &args![owner.wrapping_add(0x2c)]).u32()
    } else {
        0
    };
    while node != 0 {
        let effect = node_value(e, node);
        visit(e, effect, true);
        node = next_node(e, node);
    }
}

/// Walks the five worn slots of the table: each slot's worn item (`004c8c10`) and its enchantable
/// part's enchantment (0 for none) go to `visit(worn, enchantment)`; the worn item is deleted.
fn for_each_worn_enchantment(
    e: &mut Engine,
    actor: u32,
    mut visit: impl FnMut(&mut Engine, u32, u32),
) {
    let changes = e.call(INVENTORY_CHANGES, &args![actor]).u32();
    for index in 0..5u32 {
        let slot = e.mem.u32(WORN_SLOT_TABLE.wrapping_add(4 * index));
        let worn = e.call(WORN_ITEM, &args![changes, slot, 0u32]).u32();
        let part = if worn != 0 {
            let form = word_at_8(e, worn);
            enchantable(e, form)
        } else {
            0
        };
        let enchantment = if part != 0 { next_node(e, part) } else { 0 };
        visit(e, worn, enchantment);
        if worn != 0 {
            e.call(DELETE_WORN_ITEM, &args![worn, 1u32]);
        }
    }
}

/// The default object 0x13 cast to a spell item, 0 for none.
fn default_spell(e: &mut Engine) -> u32 {
    let object = e.call(DEFAULT_OBJECT, &args![0x13u32]).u32();
    if object == 0 {
        return 0;
    }
    runtime_cast(e, object, TYPE_FORM, TYPE_SPELL_ITEM)
}

// ---- Eating and the alchemy items ---------------------------------------------------------------

// Typed from 008c1cd0
/// `0080f7d0` on the actor with the worn item's form (+8) and the word two pointers deep behind its
/// first word (0 when that is 0); answers its byte (`thiscall`, `RET 4`).
pub fn cast_worn_item(e: &mut Engine, this: Ptr, worn_item: Ptr) -> bool {
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn_item));
    let value = if first != 0 {
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, worn_item));
        node_value(e, first)
    } else {
        0
    };
    let form = word_at_8(e, worn_item.addr());
    e.call(0x0080_f7d0, &args![this, form, value]).bool()
}

// Typed from 008c1de0
/// `Actor::Eat` (Xbox PDB; `RET 0xc`): nothing for no item. An item its slot 0x94 refuses is not
/// used: the player is shown the "cannot use" message. Otherwise, unless `0047c850` answers for
/// its object, the script action flag 2 is set on the actor's and the item's extra data (JIP LN's
/// MarkScriptEvent handed the item); the item's effects (+0x30, when its slot 0xec says it has
/// them) go to the caster's slot 0x40 and the cast is released, and the actor's slot 0x17c ends
/// the use. The player, unless `consume_now`, only queues the effects
/// (`PlayerCharacter::AddEatDrinkItem`) and ends the use when that takes them.
pub fn eat(e: &mut Engine, this: Ptr, item: Ptr, extra: Ptr, consume_now: bool) {
    let actor = this.addr();
    if item.is_null() {
        return;
    }
    if e.vcall(item.addr(), 0x94, &[]).bool() {
        if actor == player(e) {
            let text = typed_call!(
                game_update::FAMILY,
                0x0040_3df0,
                game_update::readers::setting_string(e, CANNOT_USE_MESSAGE)
            );
            let seconds = moved(e, MESSAGE_SECONDS);
            e.call(
                HUD_MESSAGE,
                &args![text, 0u32, SAD_ICON_PATH, 0u32, seconds, 0u32],
            );
        }
        return;
    }
    let object = e.mem.u32(ACTION_FLAG_OBJECT);
    if !typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, object)
    ) {
        {
            // JIP LN NVSE's MarkScriptEvent reads this call's caller's first stack word.
            let _caller =
                e.mark_caller_word(engine_core::extend::Hook::MarkScriptEvent, item.addr());
            e.call(SET_ACTION_FLAG, &args![this, extra, 2u32]);
        }
        let list = e.call(EXTRA_LIST, &args![this]).u32();
        {
            // JIP LN NVSE's MarkScriptEvent reads this call's caller's first stack word.
            let _caller =
                e.mark_caller_word(engine_core::extend::Hook::MarkScriptEvent, item.addr());
            e.call(SET_ACTION_FLAG, &args![item, list, 2u32]);
        }
    }
    let effects = if e.vcall(item.addr(), 0xec, &[]).bool() {
        item.addr().wrapping_add(0x30)
    } else {
        0
    };
    let is_player = actor == player(e);
    if !is_player || consume_now {
        cast_and_release(e, actor, effects, 0);
        if !is_player {
            finish_use(e, actor, item.addr(), extra.addr());
        }
    } else {
        let player = player(e);
        if e.call(ADD_EAT_DRINK_ITEM, &args![player, effects]).bool() {
            finish_use(e, actor, item.addr(), extra.addr());
        }
    }
}

// Typed from 008c2090
/// `Actor::CastAlchemy` (Xbox PDB; `RET 8`): nothing for an item whose slot 0x18 answers neither 7
/// nor 8. With `consume` a type 7 is drunk (`Actor::DrinkPotion`, by address) and the rest eaten
/// ([`eat`]), each now; without it the item goes to the caster's slot 0x40, the cast is released
/// and the actor's slot 0x17c ends the use of its bound object.
pub fn cast_alchemy(e: &mut Engine, this: Ptr, item: Ptr, consume: bool) {
    let actor = this.addr();
    if e.vcall(item.addr(), 0x18, &[]).i32() != 7 && e.vcall(item.addr(), 0x18, &[]).i32() != 8 {
        return;
    }
    let bound = runtime_cast(e, item.addr(), TYPE_MAGIC_ITEM, TYPE_BOUND_OBJECT);
    if consume {
        if e.vcall(item.addr(), 0x18, &[]).i32() == 7 {
            let potion = runtime_cast(e, item.addr(), TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
            e.call(DRINK_POTION, &args![this, potion, 0u32, true]);
        } else {
            typed_call!(
                FAMILY,
                0x008c_1de0,
                eat(e, this, Ptr::new(bound), Ptr::NULL, true)
            );
        }
    } else {
        cast_and_release(e, actor, item.addr(), 0);
        finish_use(e, actor, bound, 0);
    }
}

// ---- A hit's casts and the enchantments --------------------------------------------------------

/// The weapon test in [`cast_on_hit`] (`jnz` at `0x8C227F`: the projectile's weapon only when the
/// item gave none). JIP LN NVSE's G118 (a fix, the row `NV_JIP_GAME_PATCHES`) removes the `jnz`:
/// when the seam answers, the projectile's own weapon replaces the item's whenever it has one.
/// With the word's `FIXES` bit clear: one load, false.
#[inline]
fn projectile_weapon_first(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x008c_227f, &[]).is_some()
}

// Typed from 008c2190
/// The casts a hit makes (`thiscall`, `RET 0x10`): up to three magic items go to the caster's
/// slots 0x40 (the source) and 0x48 (the target's magic target) and are released: the actor's own
/// spell (its base form's +0x70 list's first, +0x18; only without an item change, and only when
/// the base data's fatigue word is 0xff or the group of the process's animation), the weapon's
/// enchantment (the item change's form of type byte 0x28, or the projectile's weapon (+0xf8),
/// first or only when the item gave none as G118 says; its +0x74 enchantment, or the source's
/// base form's +0x84 object's +0x54 one), and the item change's poison (`004bdcc0`, released by
/// `004bdd80`). False (and nothing cast) when the source's slot 0x304 answers 3 or nothing is
/// found; `out_flag` is cleared first.
pub fn cast_on_hit(
    e: &mut Engine,
    this: Ptr,
    item_change: Ptr,
    target: Ptr,
    source: Ptr,
    out_flag: Ptr,
) -> bool {
    let actor = this.addr();
    e.mem.set_u8(out_flag.addr(), 0);
    let mut spell = 0u32;
    let mut effect_source = 0u32;
    let mut poison = 0u32;
    if !source.is_null() && e.vcall(source.addr(), 0x304, &[]).i32() == 3 {
        return false;
    }
    if item_change.is_null() {
        let base = base_form(e, actor);
        let node = next_node(e, base.wrapping_add(0x70));
        spell = plus(node, 0x18);
    }
    if spell == 0 && item_change.is_null() && source.is_null() {
        return false;
    }
    if spell == 0 {
        let mut form = 0u32;
        if !item_change.is_null() && word_at_8(e, item_change.addr()) != 0 {
            let inner = word_at_8(e, item_change.addr());
            if e.call(TYPE_BYTE, &args![inner]).i32() == 0x28 {
                form = word_at_8(e, item_change.addr());
            }
        }
        let any_form = projectile_weapon_first(e);
        if (any_form || form == 0)
            && !source.is_null()
            && typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, source)
            ) != 0
        {
            form = typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, source)
            );
        }
        if !item_change.is_null() {
            poison = e.call(0x004b_dcc0, &args![item_change]).u32();
        }
        if form != 0 {
            effect_source = next_node(e, form.wrapping_add(0x74));
            if effect_source == 0 && !source.is_null() {
                let owner = if base_form(e, source.addr()) != 0 {
                    let source_base = base_form(e, source.addr());
                    e.call(0x004f_d3c0, &args![source_base]).u32()
                } else {
                    0
                };
                if owner != 0 {
                    effect_source = next_node(e, owner.wrapping_add(0x54));
                }
            }
        }
    }
    if spell == 0 && effect_source == 0 && poison == 0 {
        return false;
    }
    let released = if spell != 0 {
        base_form(e, actor)
    } else if !source.is_null() {
        typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, source)
        )
    } else {
        word_at_8(e, item_change.addr())
    };
    let target_magic = plus(target.addr(), MAGIC_TARGET);
    if spell != 0 {
        let base = base_form(e, actor);
        let fatigue = u32::from(typed_call!(
            forms::FAMILY,
            0x004a_8ae0,
            forms::actor_base_data::fatigue(e, base.wrapping_add(0x70))
        ));
        let mut matches = fatigue == 0xff;
        if !matches {
            let process_now = process(e, actor);
            if process_now != 0 && e.vcall(process_now, 0x3e8, &[]).u32() != 0 {
                let process_now = process(e, actor);
                let animation = e.vcall(process_now, 0x3e8, &[]).u32();
                if e.call(0x0048_f7f0, &args![animation]).u32() != 0 {
                    let process_now = process(e, actor);
                    let animation = e.vcall(process_now, 0x3e8, &[]).u32();
                    let data = e.call(0x0048_f7f0, &args![animation]).u32();
                    if typed_call!(
                        animation::FAMILY,
                        0x005f_2420,
                        animation::anim_group::kind(e, Ptr::new(data))
                    ) == fatigue
                    {
                        matches = true;
                    }
                }
            }
        }
        if matches {
            cast_at(e, actor, spell, target_magic, released);
        }
    }
    if effect_source != 0 {
        cast_at(
            e,
            actor,
            effect_source.wrapping_add(0x18),
            target_magic,
            released,
        );
    }
    if poison != 0 {
        cast_at(e, actor, poison.wrapping_add(0x30), target_magic, released);
        if !item_change.is_null() {
            e.call(0x004b_dd80, &args![item_change]);
        }
    }
    true
}

// Typed from 008c2630
/// A weapon's or armour's enchantment (`thiscall`, `RET 8`): for a form of type byte 0x18 or 0x1a
/// with an enchantment behind its enchantable part, the caster's slot 0x14 with (the
/// enchantment's +0x18, the form, 0).
pub fn cast_enchantment(e: &mut Engine, this: Ptr, form: Ptr, _unused: u32) {
    if e.call(TYPE_BYTE, &args![form]).i32() != 0x18
        && e.call(TYPE_BYTE, &args![form]).i32() != 0x1a
    {
        return;
    }
    let part = enchantable(e, form.addr());
    let enchantment = if part != 0 { next_node(e, part) } else { 0 };
    if enchantment != 0 {
        e.vcall(
            this.addr().wrapping_add(MAGIC_CASTER),
            0x14,
            &args![enchantment.wrapping_add(0x18), form, 0u32],
        );
    }
}

// ---- The permanent magic ------------------------------------------------------------------------

/// The caster's slots 0x00 (entry, 1) and 0x10 (entry, the magic target, 1) for a list node's
/// entry that is there.
fn cast_list_entry(e: &mut Engine, actor: u32, node: u32) {
    let entry = node_value(e, node);
    if entry != 0 {
        let caster = actor.wrapping_add(MAGIC_CASTER);
        e.vcall(caster, 0x00, &args![entry, 1u32]);
        let target = plus(actor, MAGIC_TARGET);
        e.vcall(caster, 0x10, &args![entry, target, 1u32]);
    }
}

// Typed from 008c26e0
/// `Actor::CastPermanentMagic` (Xbox PDB; `RET 4`). Without `from_worn_items` every entry of the
/// base form's list at +0x7c and of the list at +0x2c of the actor's slot 0x37c object goes to
/// the caster's slots 0x00 and 0x10; with it the 20 worn slots are walked and each enchantment
/// whose form no earlier slot took and [`cast_worn_item`] accepts goes to the caster's slot 0x14
/// with (its +0x18, the form, 1). Both end with the default object 0x13 as a spell, cast (slot
/// 0x00 with 1) when it is no spell target of the actor yet.
pub fn cast_permanent_magic(e: &mut Engine, this: Ptr, from_worn_items: bool) {
    let actor = this.addr();
    let caster = actor.wrapping_add(MAGIC_CASTER);
    if !from_worn_items {
        let base = base_form(e, actor);
        let mut node = e.call(FIRST_NODE, &args![base.wrapping_add(0x7c)]).u32();
        while node != 0 {
            cast_list_entry(e, actor, node);
            node = next_node(e, node);
        }
        let mut node = if e.vcall(actor, 0x37c, &[]).u32() != 0 {
            let owner = e.vcall(actor, 0x37c, &[]).u32();
            e.call(FIRST_NODE, &args![owner.wrapping_add(0x2c)]).u32()
        } else {
            0
        };
        while node != 0 {
            cast_list_entry(e, actor, node);
            node = next_node(e, node);
        }
    } else {
        let changes = e.call(INVENTORY_CHANGES, &args![this]).u32();
        let mut taken = [0u32; WORN_SLOTS as usize];
        for slot in 0..WORN_SLOTS {
            let worn = e.call(WORN_ITEM, &args![changes, slot, 0u32]).u32();
            let part = if worn != 0 {
                let form = word_at_8(e, worn);
                enchantable(e, form)
            } else {
                0
            };
            let enchantment = if part != 0 { next_node(e, part) } else { 0 };
            if enchantment != 0 {
                let mut seen = false;
                let mut earlier = 0;
                while earlier < slot as usize && !seen {
                    seen = taken[earlier] != 0 && word_at_8(e, worn) == taken[earlier];
                    earlier += 1;
                }
                if !seen
                    && typed_call!(FAMILY, 0x008c_1cd0, cast_worn_item(e, this, Ptr::new(worn)))
                {
                    let form = word_at_8(e, worn);
                    e.vcall(
                        caster,
                        0x14,
                        &args![enchantment.wrapping_add(0x18), form, 1u32],
                    );
                    taken[slot as usize] = word_at_8(e, worn);
                }
            }
            if worn != 0 {
                e.call(DELETE_WORN_ITEM, &args![worn, 1u32]);
            }
        }
    }
    let object = e.call(DEFAULT_OBJECT, &args![0x13u32]).u32();
    if object != 0 {
        let spell = runtime_cast(e, object, TYPE_FORM, TYPE_SPELL_ITEM);
        if spell != 0
            && !typed_call!(
                magic::FAMILY,
                0x0082_2b90,
                magic_target::is_spell_target(
                    e,
                    Ptr::new(plus(actor, MAGIC_TARGET)),
                    spell.wrapping_add(0x18),
                    true
                )
            )
        {
            e.vcall(caster, 0x00, &args![spell, 1u32]);
        }
    }
}

// Typed from 008c2b60
/// The permanent magic dispelled from the magic target (`thiscall`): every entry of the two
/// effect lists of a permanent kind (`00804b30`; in the first list only when
/// [`flag_byte_40_bit_4`] is clear), the enchantments of the five worn slots' forms (as sources),
/// and the default object 0x13 when it is such a spell.
pub fn dispel_permanent_magic(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let target = Ptr::new(plus(actor, MAGIC_TARGET));
    for_each_effect(e, actor, |e, effect, second_list| {
        if effect != 0
            && kind_is_permanent(e, effect)
            && (second_list
                || !typed_call!(FAMILY, 0x008c_2e30, flag_byte_40_bit_4(e, Ptr::new(effect))))
        {
            typed_call!(
                magic::FAMILY,
                0x0082_4400,
                magic_target::dispel(e, target, effect.wrapping_add(0x18), 0, 0)
            );
        }
    });
    for_each_worn_enchantment(e, actor, |e, worn, enchantment| {
        if enchantment != 0 {
            let form = word_at_8(e, worn);
            typed_call!(
                magic::FAMILY,
                0x0082_48e0,
                magic_target::dispel_source(e, target, form, false)
            );
        }
    });
    let spell = default_spell(e);
    if spell != 0 && kind_is_permanent(e, spell) {
        typed_call!(
            magic::FAMILY,
            0x0082_4400,
            magic_target::dispel(e, target, spell.wrapping_add(0x18), 0, 0)
        );
    }
}

// Typed from 008c2e30
/// Bit 4 of the flag byte +0x40 (`0040e210` with 4).
pub fn flag_byte_40_bit_4(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0040_e210, &args![this, 4u32]).bool()
}

/// Preloads (`0040a420`) or unloads (`0040b800`) the permanent magic's items: the two effect
/// lists' entries of a permanent kind and the worn slots' enchantments with `with`, the default
/// object 0x13's spell (when of such a kind) with `last`.
fn load_permanent_magic(e: &mut Engine, actor: u32, callee: u32, with: u32, last: u32) {
    for_each_effect(e, actor, |e, effect, _| {
        if effect != 0 && kind_is_permanent(e, effect) {
            e.call(callee, &args![effect.wrapping_add(0x18), with]);
        }
    });
    for_each_worn_enchantment(e, actor, |e, _, enchantment| {
        if enchantment != 0 {
            e.call(callee, &args![enchantment.wrapping_add(0x18), with]);
        }
    });
    let spell = default_spell(e);
    if spell != 0 && kind_is_permanent(e, spell) {
        e.call(callee, &args![spell.wrapping_add(0x18), last]);
    }
}

// Typed from 008c2e50
/// The permanent magic's items preloaded (`MagicItem::Preload`, `0040a420` with 0).
pub fn preload_permanent_magic(e: &mut Engine, this: Ptr) {
    load_permanent_magic(e, this.addr(), 0x0040_a420, 0, 0);
}

// Typed from 008c30a0
/// The permanent magic's items unloaded (`MagicItem::Unload`, `0040b800` with 1; the default
/// object's spell with 0).
pub fn unload_permanent_magic(e: &mut Engine, this: Ptr) {
    load_permanent_magic(e, this.addr(), 0x0040_b800, 1, 0);
}

// ---- The spells -------------------------------------------------------------------------------

// Typed from 008c32f0
/// `Actor::AddSpell` (Xbox PDB; `RET 4`): the spell into the base form's spell list (+0x7c;
/// when it went in, the base form's slot 0x48 with 0x10); a spell of a permanent kind that is no
/// spell target of the actor yet is cast too (the caster's slots 0x00 and 0x10 with 0). True when
/// either happened.
pub fn add_spell(e: &mut Engine, this: Ptr, spell: Ptr) -> bool {
    let actor = this.addr();
    let base = base_form(e, actor);
    let mut result = e
        .call(SPELL_LIST_ADD, &args![base.wrapping_add(0x7c), spell])
        .bool();
    if result {
        let base = base_form(e, actor);
        e.vcall(base, 0x48, &args![0x10u32]);
    }
    if kind_is_permanent(e, spell.addr()) {
        let present = typed_call!(
            magic::FAMILY,
            0x0082_2b90,
            magic_target::is_spell_target(
                e,
                Ptr::new(plus(actor, MAGIC_TARGET)),
                plus(spell.addr(), 0x18),
                true
            )
        );
        if !present {
            result = true;
            let caster = actor.wrapping_add(MAGIC_CASTER);
            e.vcall(caster, 0x00, &args![spell, 0u32]);
            e.vcall(caster, 0x10, &args![spell, plus(actor, MAGIC_TARGET), 0u32]);
        }
    }
    result
}

// Typed from 008c3400
/// `Actor::RemoveSpell` (Xbox PDB; `RET 4`): the spell out of the base form's spell list when it
/// is there (then the base form's slot 0x48 with 0x10), dispelled from the magic target when of a
/// permanent kind and a spell target, and for a spell of kind 2 its cast power removed when the
/// list has one. True when anything was removed.
pub fn remove_spell(e: &mut Engine, this: Ptr, spell: Ptr) -> bool {
    let actor = this.addr();
    let mut result = false;
    let base = base_form(e, actor);
    if e.call(SPELL_LIST_HAS, &args![base.wrapping_add(0x7c), spell])
        .bool()
    {
        let base = base_form(e, actor);
        e.call(SPELL_LIST_REMOVE, &args![base.wrapping_add(0x7c), spell]);
        let base = base_form(e, actor);
        e.vcall(base, 0x48, &args![0x10u32]);
        result = true;
    }
    if kind_is_permanent(e, spell.addr()) {
        let target = Ptr::new(plus(actor, MAGIC_TARGET));
        let item = plus(spell.addr(), 0x18);
        if typed_call!(
            magic::FAMILY,
            0x0082_2b90,
            magic_target::is_spell_target(e, target, item, true)
        ) {
            typed_call!(
                magic::FAMILY,
                0x0082_4400,
                magic_target::dispel(e, target, item, 0, 0)
            );
            result = true;
        }
    }
    if e.vcall(spell.addr().wrapping_add(0x18), 0x18, &[]).i32() == 2
        && typed_call!(FAMILY, 0x008c_4fe0, has_cast_power(e, this, spell))
    {
        typed_call!(FAMILY, 0x008c_4f90, remove_cast_power(e, this, spell));
        result = true;
    }
    result
}

// ---- The magic caster's virtuals ----------------------------------------------------------------

// Typed from 008c3530
/// The caster's slot 0x20 (`this` the caster at actor +0x88): asks its slot 0x28 with the item of
/// its slot 0x34 (and a local for the kind) whether the cast goes on; when it does, the process's
/// slot 0x3dc with 1 ([`process_slot_3dc`]). When it does not, the player is told: the item's
/// skill (`004065e0` of its +0xc list) goes to `00962030` through `0040ca30`, and the item's text
/// of that kind (`0040bef0`, a string local destroyed after) is shown as a HUD message.
pub fn caster_check_cast(e: &mut Engine, this: Ptr) {
    let caster = this.addr();
    let actor = caster.wrapping_sub(MAGIC_CASTER);
    e.with_stack(12, |e, locals| {
        let kind_slot = locals.addr();
        let text = locals.addr().wrapping_add(4);
        let item = e.vcall(caster, 0x34, &[]).u32();
        if e.vcall(caster, 0x28, &args![item, 0u32, kind_slot, 0u32])
            .bool()
        {
            typed_call!(FAMILY, 0x008c_45a0, process_slot_3dc(e, Ptr::new(actor), 1));
            return;
        }
        if actor != player(e) {
            return;
        }
        let item = e.vcall(caster, 0x34, &[]).u32();
        let skill = typed_call!(
            magic::FAMILY,
            0x0040_65e0,
            effect_item_list::associated_skill(e, Ptr::new(item.wrapping_add(0xc)))
        );
        let hashed = e.call(0x0040_ca30, &args![skill]).u32();
        let player = player(e);
        e.call(0x0096_2030, &args![player, hashed]);
        let seconds = moved(e, MESSAGE_SECONDS);
        let kind = e.mem.u32(kind_slot);
        let item = e.vcall(caster, 0x34, &[]).u32();
        let message = e.call(0x0040_bef0, &args![item, text, kind]).u32();
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, message));
        e.call(HUD_MESSAGE, &args![first, 0u32, 0u32, 0u32, seconds, 0u32]);
        e.call(0x0040_37d0, &args![text]);
    });
}

// Typed from 008c3650
/// The caster's slot 0x30: the casting object. 0 when the actor's slot 0x1d0 answers 0. Otherwise
/// from the player's animation (`00950a60` with 1; for the player when its 3D (`00950bb0` with 0)
/// passes `00456610`) or the actor's slot 0x1e4: `00496940`, `00537bd0`, its slot 0x8c with
/// `00499b70`'s word, and that one's slot 0xc, each step 0 for a 0 before it.
pub fn caster_casting_object(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if e.vcall(actor, 0x1d0, &[]).u32() == 0 {
        return 0;
    }
    let player = player(e);
    let start = if actor == player
        && typed_call!(
            FAMILY,
            0x0095_0bb0,
            actor_update::player_3d(e, Ptr::new(player), 0)
        ) != 0
        && {
            let node = typed_call!(
                FAMILY,
                0x0095_0bb0,
                actor_update::player_3d(e, Ptr::new(player), 0)
            );
            e.call(0x0045_6610, &args![node]).bool()
        } {
        typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, player, 1)
        )
    } else {
        e.vcall(actor, 0x1e4, &[]).u32()
    };
    let first = if start != 0 {
        e.call(0x0049_6940, &args![start]).u32()
    } else {
        0
    };
    let second = if first != 0 {
        e.call(0x0053_7bd0, &args![first]).u32()
    } else {
        0
    };
    let third = if second != 0 {
        let word = e.call(0x0049_9b70, &[]).u32();
        e.vcall(second, 0x8c, &args![word]).u32()
    } else {
        0
    };
    if third != 0 {
        e.vcall(third, 0xc, &[]).u32()
    } else {
        0
    }
}

/// The node's controller's interpolator of `00499b80`'s word (`00653270` with the controller type,
/// then `0047a520`), 0 for none; the controller too.
fn node_interpolator(e: &mut Engine, node: u32) -> (u32, u32) {
    let controller = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, CONTROLLER_TYPE, node)
    );
    if controller == 0 {
        return (0, 0);
    }
    let word = e.call(0x0049_9b80, &[]).u32();
    let interpolator = e.call(0x0047_a520, &args![controller, word]).u32();
    (controller, interpolator)
}

// Typed from 008c3790
/// The casting step (`thiscall` on the actor): without a casting object (the caster's slot 0x30)
/// the process's slot 0x3dc with 0. The process (the actor's slot 0x1e4) is ready when its state
/// 2 (`00491040`) has the generic location 1. With a target (the caster's slot 0x34) the target's
/// start ([`caster_start_target`]) when the object has no children and the process is ready.
/// Without one: an object with children is prepared (`004def90`, unless ready), and each child
/// whose controller's interpolator is below its end (`00508100` < `00508120`) goes to the object's
/// slot 0xf0 with its index; an object left with no children ends with slot 0x3dc and 0.
pub fn caster_step(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let caster = actor.wrapping_add(MAGIC_CASTER);
    let item = e.vcall(caster, 0x30, &[]).u32();
    if item == 0 {
        typed_call!(FAMILY, 0x008c_45a0, process_slot_3dc(e, this, 0));
        return;
    }
    let target = e.vcall(caster, 0x34, &[]).u32();
    let mut ready = false;
    let process = e.vcall(actor, 0x1e4, &[]).u32();
    if process != 0 {
        let state = e.call(0x0049_1040, &args![process, 2u32]).u32();
        if state != 0
            && typed_call!(
                FAMILY,
                0x0080_41a0,
                actor_frame::generic_location(e, Ptr::new(state))
            ) == 1
        {
            ready = true;
        }
    }
    let children = |e: &mut Engine| {
        typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(item))
        )
    };
    if target != 0 {
        if children(e) == 0 && ready {
            typed_call!(
                FAMILY,
                0x008c_39b0,
                caster_start_target(e, this, Ptr::new(target))
            );
        }
        return;
    }
    if children(e) != 0 {
        if !ready {
            e.call(0x004d_ef90, &args![item]);
        }
        let mut index = 0u32;
        while index
            < u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, Ptr::new(item))
            ))
        {
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(item), index)
            )
            .addr();
            let node = if child != 0 {
                typed_call!(
                    dispatch::FAMILY,
                    0x0043_b230,
                    dispatch::scene::first_controller(e, Ptr::new(child))
                )
                .addr()
            } else {
                0
            };
            let interpolator = if node != 0 {
                node_interpolator(e, node).1
            } else {
                0
            };
            if interpolator != 0 {
                let end = e.call(0x0050_8120, &args![interpolator]).f64();
                // `FCOMP` with the end, `TEST AH, 5`, `JP`: below it (not a NaN).
                if e.call(0x0050_8100, &args![interpolator]).f64() < end {
                    e.vcall(item, 0xf0, &args![index]);
                }
            }
            index += 1;
        }
    }
    if children(e) == 0 {
        typed_call!(FAMILY, 0x008c_45a0, process_slot_3dc(e, this, 0));
    }
}

// Typed from 008c39b0
/// The target's start (`thiscall` on the actor, `RET 4`): a target the cast-source check
/// (`0040a300` with 0) passes with a count at its +0x18 makes the object (`0081e440`). With the
/// casting object (the caster's slot 0x30) and that object: the casting object is prepared and
/// given it (slot 0xdc with 1); a target with a `004fd380` while `00525420` is false replaces the
/// caster's light (actor +0x8c, deleted with 1; a new `0x1c`-byte `0081bf80` with the radius at
/// +0xc of that and the casting object, set by `006ecd40`). The object's first controller's
/// interpolator is reset and played (`0048fef0`, `0047aab0`, `0047aa40`), faded by the negated
/// fade (`0098adb0`), and drives the light (`0081c470` with 1 and its value times the scale;
/// `0081c320` with 0).
pub fn caster_start_target(e: &mut Engine, this: Ptr, target: Ptr) {
    let actor = this.addr();
    let caster = actor.wrapping_add(MAGIC_CASTER);
    let light_at = caster.wrapping_add(4);
    let mut object = 0u32;
    let mut checked = 0u32;
    if !target.is_null() {
        checked = e.call(0x0040_a300, &args![target, 0u32]).u32();
        if checked != 0
            && e.call(0x0048_cee0, &args![checked.wrapping_add(0x18)])
                .u32()
                != 0
        {
            object = e.call(0x0081_e440, &args![checked]).u32();
        }
    }
    let item = e.vcall(caster, 0x30, &[]).u32();
    if item == 0 || object == 0 {
        return;
    }
    e.call(0x004d_ef90, &args![item]);
    e.vcall(item, 0xdc, &args![object, 1u32]);
    if e.call(0x004f_d380, &args![checked]).u32() != 0 && !e.call(0x0052_5420, &[]).bool() {
        if e.mem.u32(light_at) != 0 {
            let old = e.mem.u32(light_at);
            e.call(0x0080_fcc0, &args![old, 1u32]);
        }
        e.mem.set_u32(light_at, 0);
        let memory =
            typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x1c)).addr();
        let light = if memory != 0 {
            let holder = e.call(0x004f_d380, &args![checked]).u32();
            let radius = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, holder));
            e.call(0x0081_bf80, &args![memory, radius, item]).u32()
        } else {
            0
        };
        e.call(0x006e_cd40, &args![caster, light]);
    }
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr();
    let (controller, interpolator) = node_interpolator(e, node);
    if interpolator != 0 {
        e.call(0x0048_fef0, &args![controller, 0.0f32]);
        e.call(
            0x0047_aab0,
            &args![controller, interpolator, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
        );
        typed_call!(
            game_update::FAMILY,
            0x0047_aa40,
            game_update::cell_frame::manager_set_active(e, controller, 1)
        );
        // `FLD`, `FCHS`, `FSTP`: the fade's sign flipped.
        let fade = moved(e, LIGHT_FADE) ^ 0x8000_0000;
        e.call(0x0098_adb0, &args![interpolator, fade]);
        if e.mem.u32(light_at) != 0 {
            let value = e.call(0x0050_8100, &args![interpolator]).f64();
            let scaled = x87_store32(x87_mul(value, double_at(e, LIGHT_SCALE)));
            let light = e.mem.u32(light_at);
            e.call(0x0081_c470, &args![light, 1u32, scaled]);
        }
    }
    if e.mem.u32(light_at) != 0 {
        let light = e.mem.u32(light_at);
        e.call(0x0081_c320, &args![light, 0.0f32]);
    }
}

// Typed from 008c3fb0
/// The caster's slot 0x00 (`this` the caster at actor +0x88; `RET 8`): the process's slot 0x3c0
/// with (the caster, `first`, `second`); nothing without a process.
pub fn caster_process_slot_3c0(e: &mut Engine, this: Ptr, first: u32, second: u8) {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if process(e, actor) == 0 {
        return;
    }
    let caster = if actor == 0 { 0 } else { this.addr() };
    let process = process(e, actor);
    e.vcall(process, 0x3c0, &args![caster, first, second]);
}

// Typed from 008c4020
/// The caster's slot 0x10 (`RET 0xc`): the process's slot 0x3c4 with (the caster, `first`,
/// `second`, `third`); nothing without a process.
pub fn caster_process_slot_3c4(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u8) {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if process(e, actor) == 0 {
        return;
    }
    let caster = if actor == 0 { 0 } else { this.addr() };
    let process = process(e, actor);
    e.vcall(process, 0x3c4, &args![caster, first, second, third]);
}

// Typed from 008c4470
/// The caster's slot 0x40 (`RET 4`): the process's slot 0x3cc with `value`; nothing without a
/// process.
pub fn caster_process_slot_3cc(e: &mut Engine, this: Ptr, value: u32) {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if process(e, actor) == 0 {
        return;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3cc, &args![value]);
}

// Typed from 008c44c0
/// The caster's slot 0x44: the process's slot 0x3d0, 0 without a process.
pub fn caster_process_slot_3d0(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if process(e, actor) == 0 {
        return 0;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3d0, &[]).u32()
}

// Typed from 008c4510
/// The caster's slot 0x48 (`RET 4`): the process's slot 0x3d4 with `value`; nothing without a
/// process.
pub fn caster_process_slot_3d4(e: &mut Engine, this: Ptr, value: u32) {
    let actor = this.addr().wrapping_sub(MAGIC_CASTER);
    if process(e, actor) == 0 {
        return;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3d4, &args![value]);
}

// Typed from 008c45a0
/// The process's slot 0x3dc with `value` (`thiscall` on the actor, `RET 4`); nothing without a
/// process.
pub fn process_slot_3dc(e: &mut Engine, this: Ptr, value: u8) {
    let actor = this.addr();
    if process(e, actor) == 0 {
        return;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3dc, &args![value]);
}

// Typed from 008c45e0
/// The caster's slot 0x28 (`RET 0x10`): true; the count at `out_count` cleared and the
/// multiplier at `out_mult` set to 1.0 where they are given.
pub fn caster_can_cast(
    e: &mut Engine,
    _this: Ptr,
    _item: u32,
    out_mult: Ptr,
    out_count: Ptr,
    _unused: u32,
) -> bool {
    if !out_count.is_null() {
        e.mem.set_u32(out_count.addr(), 0);
    }
    if !out_mult.is_null() {
        e.mem.set_u32(out_mult.addr(), 1.0f32.to_bits());
    }
    true
}

// Typed from 008c4610
/// The caster's slot 0x3c, `GetMagicEffectivenessModifier` (`RET 8`): `008153a0` on the same
/// caster with (`flag`, `value` moved through the x87), its `ST0` as it is.
pub fn caster_effectiveness(e: &mut Engine, this: Ptr, flag: u8, value: f32) -> f64 {
    let value = x87_quiet_bits(value.to_bits());
    e.call(0x0081_53a0, &args![this, flag, value]).f64()
}

// ---- The magic target's virtuals ---------------------------------------------------------------

// Typed from 008c40e0
/// The target's slot 0x24 (`this` the target at actor +0x94; `RET 0xc`): an effect's multiplier.
/// 1.0 for an item whose list at +0xc is not hostile (`00405d80`) or an effect with flag 0x100
/// (`00804b60`); for an alchemy item (type 7) that can't be a poison (`00405da0`) when the
/// effect's setting fails `00404710`; and for an ingredient (type 8) whose +0x3c part's slot 4
/// answers. Otherwise `006492a0(first, second)`: `first` the actor value 0x13 for a poison or a
/// type 5 item (else 0.0); `second` the actor value of the effect's setting's +0x68 word (unless
/// -1, and only while `first` is 0.0), lowered to the radiation limit setting where the actor's
/// slot 0x360 answers and the setting is below it. The caster is cast to an actor whose result
/// nothing reads.
pub fn target_effect_multiplier(
    e: &mut Engine,
    this: Ptr,
    caster: Ptr,
    magic_item: Ptr,
    effect: Ptr,
) -> f32 {
    let actor = this.addr().wrapping_sub(MAGIC_TARGET);
    let item = magic_item.addr();
    if !typed_call!(
        magic::FAMILY,
        0x0040_5d80,
        effect_item_list::is_hostile(e, Ptr::new(item.wrapping_add(0xc)))
    ) || e.call(0x0080_4b60, &args![effect]).bool()
    {
        return 1.0;
    }
    let alchemy = if e.vcall(item, 0x18, &[]).i32() == 7 {
        runtime_cast(e, item, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM)
    } else {
        0
    };
    let poison = alchemy != 0
        && typed_call!(
            magic::FAMILY,
            0x0040_5da0,
            effect_item_list::can_be_poison(e, Ptr::new(alchemy.wrapping_add(0x3c)))
        );
    if alchemy != 0 && !poison {
        let setting = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
        if !e.call(0x0040_4710, &args![setting]).bool() {
            return 1.0;
        }
    }
    if e.vcall(item, 0x18, &[]).i32() == 8 {
        let ingredient = runtime_cast(e, item, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
        if ingredient != 0 && e.vcall(ingredient.wrapping_add(0x3c), 4, &[]).bool() {
            return 1.0;
        }
    }
    runtime_cast(e, caster.addr(), 0x011a_1224, 0x0118_46d4);
    let first = if poison || e.vcall(item, 0x18, &[]).i32() == 5 {
        e.vcall(this.addr().wrapping_add(0x10), 0xc, &args![0x13u32])
            .f32()
    } else {
        0.0
    };
    let zero = double_at(e, ZERO_DOUBLE);
    let mut second = 0.0f32;
    if actor != 0 {
        let setting = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
        let resolved = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(setting))
        );
        let value = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, resolved));
        // `FCOMP` with 0.0, `TEST AH, 0x44`, `JP`: exactly 0.0.
        if value != 0xffff_ffff && f64::from(first) == zero {
            second = e.vcall(actor.wrapping_add(0xa4), 0xc, &args![value]).f32();
        }
        if e.vcall(actor, 0x360, &[]).bool() {
            let limit = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, RADIATION_LIMIT_SETTING)
            );
            if e.mem.f32(limit) < second {
                let limit = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, RADIATION_LIMIT_SETTING)
                );
                second = f32::from_bits(moved(e, limit));
            }
        }
    }
    e.call(0x0064_92a0, &args![first, second]).f32()
}

// Typed from 008c48d0
/// The target's slot 0 (`this` the target at actor +0x94; `RET 0x10`): applies an effect. False
/// for a ghost (`008ace90`) when the item's type (its slot 0x18) is not 4; otherwise the answer
/// of `008230f0(caster, item, effect, 0)` on the target. Then, for an item whose list at +0xc is
/// hostile (`00405d80`), whose type `00804b30` does not take, and a caster that is an actor with
/// another `007af430` word than this actor's: `Script::SetActionFlag(caster actor, the actor's
/// extra data, 0x80)`, marked for JIP LN NVSE's OnHitEvent (its seam `0x8C49B7`); the actor's
/// slot 0x4bc with (the caster actor, the effect) unless the item is of type 7, or an enchantment
/// (type 6) of kind 2 (`005f36f0`) whose effect's holder (`00639b40`) is missing, not of type
/// 0x29, or of type 0x29 without `flag`; and `007038b0` on the actor when the caster actor is the
/// player.
pub fn target_apply_effect(
    e: &mut Engine,
    this: Ptr,
    caster: Ptr,
    magic_item: Ptr,
    effect: Ptr,
    flag: bool,
) -> bool {
    let target = this.addr();
    let actor = target.wrapping_sub(MAGIC_TARGET);
    let item = magic_item.addr();
    if typed_call!(
        FAMILY,
        0x008a_ce90,
        actor_life_state::is_ghost(e, Ptr::new(actor))
    ) != 0
        && e.vcall(item, 0x18, &[]).i32() != 4
    {
        return false;
    }
    let applied = e
        .call(
            0x0082_30f0,
            &args![target, caster, magic_item, effect, 0u32],
        )
        .bool();
    if !typed_call!(
        magic::FAMILY,
        0x0040_5d80,
        effect_item_list::is_hostile(e, Ptr::new(item.wrapping_add(0xc)))
    ) {
        return applied;
    }
    let kind = e.vcall(item, 0x18, &[]).u32();
    if e.call(KIND_IS_PERMANENT, &args![kind]).bool() {
        return applied;
    }
    let caster_actor = runtime_cast(e, caster.addr(), TYPE_MAGIC_CASTER, TYPE_ACTOR);
    if caster_actor == 0
        || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, caster_actor))
            == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor))
    {
        return applied;
    }
    let list = e.call(EXTRA_LIST, &args![actor]).u32();
    let mark = e.mark_caller(engine_core::extend::Hook::OnHitEvent, 0x008c_49b7);
    e.call(SET_ACTION_FLAG, &args![caster_actor, list, 0x80u32]);
    drop(mark);
    let mut apply = true;
    if e.vcall(item, 0x18, &[]).i32() == 6 {
        let enchantment = runtime_cast(e, item, TYPE_MAGIC_ITEM, TYPE_ENCHANTMENT_ITEM);
        if enchantment != 0
            && typed_call!(
                FAMILY,
                0x005f_36f0,
                movement::word_at_34(e, Ptr::new(enchantment))
            ) == 2
        {
            let holder = e.call(0x0063_9b40, &args![effect]).u32();
            // The exe reads the holder's type a second time only when the first read passes.
            apply = holder != 0
                && e.call(TYPE_BYTE, &args![holder]).i32() == 0x29
                && (e.call(TYPE_BYTE, &args![holder]).i32() != 0x29 || flag);
        }
    }
    if e.vcall(item, 0x18, &[]).i32() == 7 {
        apply = false;
    }
    if apply {
        e.vcall(actor, 0x4bc, &args![caster_actor, effect]);
    }
    if caster_actor == player(e) {
        e.call(0x0070_38b0, &args![actor]);
    }
    applied
}

// Typed from 008c4ab0
/// `Actor::EffectAdded` (Xbox PDB), the target's slot (`RET 4`): nothing for no effect or an actor
/// without a process (target -0x2c). For an effect whose setting's `0040df90` key is set: the
/// process's slot 0x5c8 with (the target's slot 8, the key) answering false calls its slot 0x5cc;
/// asked again, answering true while the process lists' `00974e90` takes (the actor, the key),
/// `00805650` runs on the effect. Then an effect whose `0084e3a0` setting passes `00404710`, with a
/// type (`0055b980`) other than 4, a setting without the flag 0x1000000 (`00403e60`) and no
/// ingestible flag (an ingredient's or alchemy item's +0x3c slot 4), makes `008a7d50` run on the
/// actor with (1, 1).
pub fn effect_added(e: &mut Engine, this: Ptr, effect: Ptr) {
    let target = this.addr();
    let actor = target.wrapping_sub(MAGIC_TARGET);
    let process_at = target.wrapping_sub(0x2c);
    if effect.is_null() || e.mem.u32(process_at) == 0 {
        return;
    }
    let key = |e: &mut Engine| {
        let part = typed_call!(
            interface::FAMILY,
            0x007d_f1d0,
            interface::stats_menu::fn_007df1d0(e, effect)
        );
        e.call(0x0040_df90, &args![part]).u32()
    };
    let key_now = key(e);
    if key_now != 0 {
        let value = e.vcall(target, 8, &[]).u32();
        let process = e.mem.u32(process_at);
        if !e.vcall(process, 0x5c8, &args![value, key_now]).bool() {
            let process = e.mem.u32(process_at);
            e.vcall(process, 0x5cc, &[]);
        }
    }
    let key_now = key(e);
    if key_now != 0 {
        let value = e.vcall(target, 8, &[]).u32();
        let process = e.mem.u32(process_at);
        if e.vcall(process, 0x5c8, &args![value, key_now]).bool()
            && e.call(0x0097_4e90, &args![PROCESS_LISTS, actor, key_now])
                .bool()
        {
            e.call(0x0080_5650, &args![effect]);
        }
    }
    let kind = |e: &mut Engine| {
        typed_call!(
            ai_queries::FAMILY,
            0x0055_b980,
            ai_queries::queries::word_at_2c(e, effect.addr())
        )
    };
    let mut ingestible = false;
    if kind(e) != 7 || kind(e) != 8 {
        let form = word_at_8(e, effect.addr());
        let ingredient = runtime_cast(e, form, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
        if ingredient != 0 {
            ingestible = e.vcall(ingredient.wrapping_add(0x3c), 4, &[]).bool();
        } else {
            let form = word_at_8(e, effect.addr());
            let alchemy = runtime_cast(e, form, TYPE_MAGIC_ITEM, TYPE_ALCHEMY_ITEM);
            if alchemy != 0 {
                ingestible = e.vcall(alchemy.wrapping_add(0x3c), 4, &[]).bool();
            }
        }
    }
    let setting = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
    if e.call(0x0040_4710, &args![setting]).bool() && kind(e) != 4 {
        let part = typed_call!(
            interface::FAMILY,
            0x007d_f1d0,
            interface::stats_menu::fn_007df1d0(e, effect)
        );
        if !e.call(0x0040_3e60, &args![part, 0x0100_0000u32]).bool() && !ingestible {
            typed_call!(
                FAMILY,
                0x008a_7d50,
                actor_ammo::trigger_pain(e, word_as(actor), 1u8, 1u8)
            );
        }
    }
}

// Typed from 008c4cb0
/// A target's slot (`RET 4`): for an effect whose setting's `0040df90` key is set, the process's
/// slot 0x5cc, when the actor has a process (target -0x2c).
pub fn target_process_slot_5cc(e: &mut Engine, this: Ptr, effect: Ptr) {
    let process_at = this.addr().wrapping_sub(0x2c);
    if effect.is_null() || e.mem.u32(process_at) == 0 {
        return;
    }
    let part = typed_call!(
        interface::FAMILY,
        0x007d_f1d0,
        interface::stats_menu::fn_007df1d0(e, effect)
    );
    if e.call(0x0040_df90, &args![part]).u32() != 0 {
        let process = e.mem.u32(process_at);
        e.vcall(process, 0x5cc, &[]);
    }
}

/// A hit shader of `id` for the actor: a `0x6c`-byte `0081f580` (the actor, the id, 0.0) given to
/// the process lists (`00973fd0`) when its slot 0xc4 answers, else deleted (slot 0 with 1).
fn add_hit_shader(e: &mut Engine, target: u32, id: u32) {
    let actor = target.wrapping_sub(MAGIC_TARGET);
    let memory = e.call(0x00aa_13e0, &args![0x6cu32]).u32();
    let shader = if memory != 0 {
        e.call(0x0081_f580, &args![memory, actor, id, 0.0f32]).u32()
    } else {
        0
    };
    if e.vcall(shader, 0xc4, &[]).bool() {
        e.call(0x0097_3fd0, &args![PROCESS_LISTS, shader]);
    } else if shader != 0 {
        e.vcall(shader, 0, &args![1u32]);
    }
}

// Typed from 008c4d10
/// A target's slot (`RET 8`): the hit shader of [`hit_shader_id_3584`].
pub fn add_hit_shader_3584(e: &mut Engine, this: Ptr, _first: u32, _second: u32) {
    let id = typed_call!(FAMILY, 0x008c_4e00, hit_shader_id_3584(e));
    add_hit_shader(e, this.addr(), id);
}

// Typed from 008c4e00
/// The word at `011c3584` (a hit shader's id).
pub fn hit_shader_id_3584(e: &mut Engine) -> u32 {
    e.mem.u32(HIT_SHADER_3584)
}

// Typed from 008c4e10
/// A target's slot (`RET 8`): the hit shader of [`hit_shader_id_3580`].
pub fn add_hit_shader_3580(e: &mut Engine, this: Ptr, _first: u32, _second: u32) {
    let id = typed_call!(FAMILY, 0x008c_4f00, hit_shader_id_3580(e));
    add_hit_shader(e, this.addr(), id);
}

// Typed from 008c4f00
/// The word at `011c3580` (a hit shader's id).
pub fn hit_shader_id_3580(e: &mut Engine) -> u32 {
    e.mem.u32(HIT_SHADER_3580)
}

// Typed from 008c4f10
/// Each node of the list the target's slot 8 answers (`thiscall` on the actor, `RET 4`), while
/// `005ae380` takes the node: its object's slot 0x38 with `value`, for a node with an object.
/// Nothing for a 0 `value`.
pub fn target_list_slot_38(e: &mut Engine, this: Ptr, value: u32) {
    if value == 0 {
        return;
    }
    let mut node = e
        .vcall(this.addr().wrapping_add(MAGIC_TARGET), 8, &[])
        .u32();
    while node != 0 {
        if e.call(0x005a_e380, &args![node]).u32() == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) != 0 {
            let object = node_value(e, node);
            e.vcall(object, 0x38, &args![value]);
        }
        node = next_node(e, node);
    }
}

// ---- The radiation resistance and the alpha ----------------------------------------------------

// Typed from 008c4330
/// `Actor::GetRadiationResistanceMult` (Xbox PDB): the cached multiplier (+0x19c), recomputed
/// while it is below 0.0 as `1 - m * c` (`FMUL`, `FSUBR` at the thread's precision, stored as a
/// float): `m` the smaller (`0040ebd0`) of the limit (the setting where the actor's slot 0x360
/// answers, else the exe's float) and the actor value 0x14, 0.0 when below 0.0; `c` the exe's
/// factor.
pub fn radiation_resistance_mult(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let at = actor.wrapping_add(RADIATION_MULT);
    let zero = double_at(e, ZERO_DOUBLE);
    // `FCOMP` with 0.0, `TEST AH, 5`, `JP`: below it (not a NaN).
    if x87_load32(e.mem.u32(at)) < zero {
        let limit = if e.vcall(actor, 0x360, &[]).bool() {
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, RADIATION_LIMIT_SETTING)
            );
            moved(e, setting)
        } else {
            moved(e, RADIATION_LIMIT)
        };
        let resistance = e
            .vcall(actor.wrapping_add(0xa4), 0xc, &args![0x14u32])
            .f32();
        let mut mix = typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, f32::from_bits(limit), resistance)
        )
        .to_bits();
        if x87_load32(mix) < zero {
            mix = 0;
        }
        let product = x87_mul(x87_load32(mix), double_at(e, RADIATION_FACTOR));
        e.mem.set_u32(at, x87_store32(x87_sub(1.0, product)));
    }
    f32::from_bits(moved(e, at))
}

// Typed from 008c4400
/// The cached radiation resistance multiplier (+0x19c) reset to the exe's float.
pub fn reset_radiation_resistance_mult(e: &mut Engine, this: Ptr) {
    let value = moved(e, RADIATION_RESET);
    e.mem
        .set_u32(this.addr().wrapping_add(RADIATION_MULT), value);
}

// Typed from 008c4640
/// `Actor::UpdateAlpha` (Xbox PDB): when `005b9b00` answers and the actor is refractive, only its
/// slot 0x384 with (1, the refraction's +0xc). Otherwise its slot 0x41c with the alpha: 1.0
/// times, with a process whose +0x28 word (`0045cd60`) is 0, the process's slot 0x5ac and
/// `008bcdd0` (`FMUL` at the thread's precision, stored as a float), and for the player times the
/// exe's player scale. (The exe's clamp to the setting `011d1b38` sits behind a local that is
/// always 0, and never runs.)
pub fn update_alpha(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if e.call(0x005b_9b00, &[]).bool() && typed_call!(FAMILY, 0x008c_51c0, is_refractive(e, this)) {
        let list = e.call(EXTRA_LIST, &args![this]).u32();
        let extra = typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, list)
        );
        let value = moved(e, extra.wrapping_add(0xc));
        e.vcall(actor, 0x384, &args![1u32, value]);
        return;
    }
    let one = 1.0f32.to_bits();
    let mut process_factor = one;
    let mut alpha_mult = one;
    if e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            alpha_mult = e.vcall(process, 0x5ac, &[]).f32().to_bits();
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            process_factor = typed_call!(
                FAMILY,
                0x008b_cdd0,
                actor_p6b::process_fade_value(e, Ptr::new(process))
            )
            .to_bits();
            // Its answer 2 sets a factor that is 1.0 already.
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            e.vcall(process, 0x610, &[]);
        }
    }
    let product = x87_mul(1.0, x87_m32(process_factor));
    let mut alpha = x87_store32(x87_mul(product, x87_m32(alpha_mult)));
    if actor == player(e) {
        let scale = e.mem.u32(PLAYER_ALPHA_SCALE);
        alpha = x87_store32(x87_mul(x87_load32(alpha), x87_m32(scale)));
    }
    let alpha = x87_quiet_bits(alpha);
    e.vcall(actor, 0x41c, &args![alpha]);
}

// Typed from 008c4790
/// The process's alpha (+0x2b0) set to `value` ([`set_alpha_2b0`]) when the actor has a process
/// whose +0x28 word is 0 (`RET 4`).
pub fn set_process_alpha(e: &mut Engine, this: Ptr, value: f32) {
    let actor = this.addr();
    if e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            typed_call!(
                FAMILY,
                0x008c_47d0,
                set_alpha_2b0(e, Ptr::new(process), value)
            );
        }
    }
}

// Typed from 008c47d0
/// The float +0x2b0 set (`RET 4`; `FLD`/`FSTP`, a signalling NaN quieted).
pub fn set_alpha_2b0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(PROCESS_ALPHA),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008c47f0
/// The process's alpha ([`alpha_2b0`]) when the actor has a process whose +0x28 word is 0,
/// otherwise 1.0.
pub fn process_alpha(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    if e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            let process = e.mem.u32(actor.wrapping_add(PROCESS));
            return typed_call!(FAMILY, 0x008c_4830, alpha_2b0(e, Ptr::new(process)));
        }
    }
    1.0
}

// Typed from 008c4830
/// The float +0x2b0 (`FLD`, a signalling NaN quieted).
pub fn alpha_2b0(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(moved(e, this.addr().wrapping_add(PROCESS_ALPHA)))
}

// Typed from 008c4850
/// `Actor::GetAlphaMult` (Xbox PDB): the process's slot 0x5ac, 1.0 without a process.
pub fn alpha_mult(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    if e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        e.vcall(process, 0x5ac, &[]).f32()
    } else {
        1.0
    }
}

// Typed from 008c4890
/// `Actor::SetAlphaMult` (Xbox PDB; `RET 4`): the process's slot 0x5b0 with `value` (moved through
/// the x87); nothing without a process.
pub fn set_alpha_mult(e: &mut Engine, this: Ptr, value: f32) {
    let actor = this.addr();
    if e.mem.u32(actor.wrapping_add(PROCESS)) != 0 {
        let process = e.mem.u32(actor.wrapping_add(PROCESS));
        e.vcall(process, 0x5b0, &args![x87_quiet_bits(value.to_bits())]);
    }
}

// ---- The cast powers ----------------------------------------------------------------------------

// Typed from 008c4f90
/// The cast power [`find_cast_power`] finds for `key` taken out of the list at +0xf4 (`00905330`,
/// given a local holding it) and freed (`RET 4`).
pub fn remove_cast_power(e: &mut Engine, this: Ptr, key: Ptr) {
    let found = typed_call!(FAMILY, 0x008c_5000, find_cast_power(e, this, key));
    if found == 0 {
        return;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), found);
        e.call(
            0x0090_5330,
            &args![this.addr().wrapping_add(CAST_POWERS), local],
        );
        let entry = e.mem.u32(local.addr());
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(entry))
        );
    });
}

// Typed from 008c4fe0
/// Whether [`find_cast_power`] finds one for `key` (`RET 4`).
pub fn has_cast_power(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    typed_call!(FAMILY, 0x008c_5000, find_cast_power(e, this, key)) != 0
}

// Typed from 008c5000
/// The first object of the list at +0xf4 (from its inline head) whose first word is `key`; 0 for
/// no key, an empty list or none (`RET 4`).
pub fn find_cast_power(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    let mut found = 0u32;
    if key.is_null() {
        return found;
    }
    let head = this.addr().wrapping_add(CAST_POWERS);
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head));
    if e.mem.u32(slot) != 0 {
        let mut node = head;
        while node != 0 && found == 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) != 0 {
                let object = node_value(e, node);
                if e.mem.u32(object) == key.addr() {
                    found = node_value(e, node);
                }
            }
            node = next_node(e, node);
        }
    }
    found
}

// Typed from 008c5090
/// `Actor::DeleteCastPowers` (Xbox PDB): every object of the list at +0xf4 freed, then the list
/// cleared (`00470470`).
pub fn delete_cast_powers(e: &mut Engine, this: Ptr) {
    let head = this.addr().wrapping_add(CAST_POWERS);
    let mut node = head;
    while node != 0 {
        let object = node_value(e, node);
        if object != 0 {
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, Ptr::new(object))
            );
        }
        node = next_node(e, node);
    }
    e.call(0x0047_0470, &args![head]);
}

// ---- The refraction ----------------------------------------------------------------------------

// Typed from 008c50f0
/// The refraction set (`RET 8`): with `enabled` and an amount (`value`) not above 0.0, the
/// process's slot 0x5b4 gives it (with a process); `enabled` is cleared while the amount stays
/// not above 0.0. `00b68770` gets (the actor's slot 0x1d0, the flag, the amount, 0, 0.0, 0), and
/// the actor's extra data list, when it has one, the refraction (`00422750`, the flag and the
/// original `value`).
pub fn set_refraction(e: &mut Engine, this: Ptr, enabled: u8, value: f32) {
    let actor = this.addr();
    let zero = double_at(e, ZERO_DOUBLE);
    let mut amount = x87_quiet_bits(value.to_bits());
    if enabled != 0 && x87_load32(amount) <= zero && process(e, actor) != 0 {
        let process = process(e, actor);
        amount = e.vcall(process, 0x5b4, &[]).f32().to_bits();
    }
    let mut flag = enabled;
    if flag != 0 && x87_load32(amount) <= zero {
        flag = 0;
    }
    let source = e.vcall(actor, 0x1d0, &[]).u32();
    e.call(
        0x00b6_8770,
        &args![source, flag, amount, 0u32, 0.0f32, 0u32],
    );
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    if list != 0 {
        let value = f32::from_bits(x87_quiet_bits(value.to_bits()));
        typed_call!(
            extra_data::FAMILY,
            0x0042_2750,
            extra_data::followers::set_refraction_property(e, list, flag, value)
        );
    }
}

// Typed from 008c51c0
/// `Actor::IsRefractive` (Xbox PDB): whether the actor's extra data list has the refraction
/// (`00422820`).
pub fn is_refractive(e: &mut Engine, this: Ptr) -> bool {
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    list != 0
        && typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, list)
        ) != 0
}
