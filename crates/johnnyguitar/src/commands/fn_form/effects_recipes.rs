//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28): the readers of magic effects, recipes and
//! the karma title: an effect's actor value (`GetBaseEffectAV`) and archetype
//! (`GetBaseEffectArchetype`), the deprecated `GetActorValueModifierAlt`, a creature's combat
//! skill (`GetCreatureCombatSkill`), the player's karma title or tier text (`GetPlayerKarmaTitle`),
//! an actor effect's type (`GetActorEffectType`), the recipes that make a form
//! (`GetFormRecipesAlt`), a recipe category's flags (`GetRecipeCategoryFlags`) and an item's
//! effects as text (`GetItemEffectString`).

use super::super::{console_echo, Handlers};
use super::is_type;
use engine_core::prelude::*;
use nvse::commands::string::assign_to_string_var;
use nvse::commands::Read;
use nvse::vars::{self, Key, Value};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_BASE_EFFECT_AV, get_base_effect_av, None),
    (GET_BASE_EFFECT_ARCHETYPE, get_base_effect_archetype, None),
    (GET_ACTOR_VALUE_MODIFIER_ALT, get_actor_value_modifier_alt, None),
    (GET_CREATURE_COMBAT_SKILL, get_creature_combat_skill, None),
    (GET_PLAYER_KARMA_TITLE, get_player_karma_title, None),
    (GET_ACTOR_EFFECT_TYPE, get_actor_effect_type, None),
    (GET_FORM_RECIPES_ALT, get_form_recipes_alt, None),
    (GET_RECIPE_CATEGORY_FLAGS, get_recipe_category_flags, None),
    (GET_ITEM_EFFECT_STRING, get_item_effect_string, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_BASE_EFFECT_AV: u32 = 0x3103;
pub(crate) const GET_BASE_EFFECT_ARCHETYPE: u32 = 0x3104;
pub(crate) const GET_ACTOR_VALUE_MODIFIER_ALT: u32 = 0x3122;
pub(crate) const GET_CREATURE_COMBAT_SKILL: u32 = 0x3151;
pub(crate) const GET_ACTOR_EFFECT_TYPE: u32 = 0x3193;
pub(crate) const GET_PLAYER_KARMA_TITLE: u32 = 0x319c;
pub(crate) const GET_FORM_RECIPES_ALT: u32 = 0x31e7;
pub(crate) const GET_RECIPE_CATEGORY_FLAGS: u32 = 0x3271;
pub(crate) const GET_ITEM_EFFECT_STRING: u32 = 0x3276;

// ---- the classes ----

/// The classes' vtables JohnnyGuitar's `IS_TYPE` compares the form's first word with
/// (`kVtbl_*`, `nvse/GameForms.h` (JohnnyGuitar NVSE); each named so by its RTTI in the exe, and
/// listed in [`crate::vtables`]).
pub(crate) const VTBL_EFFECT_SETTING: u32 = 0x0101_2834;
pub(crate) const VTBL_SPELL_ITEM: u32 = 0x0101_3f8c;
pub(crate) const VTBL_CREATURE_BASE: u32 = 0x0104_8f5c;
pub(crate) const VTBL_RECIPE_CATEGORY: u32 = 0x0103_69dc;

/// The form types (`TESForm::typeID`, +4) `GetItemEffectString` switches on: ammo, an
/// ingestible, an item mod (`FORM_TYPE`, `BSEnums.hpp` (JohnnyGuitar NVSE)).
const TYPE_AMMO: u8 = 0x29;
const TYPE_INGESTIBLE: u8 = 0x2f;
const TYPE_ITEM_MOD: u8 = 0x67;

/// `TESForm::formID` (+0xC) and `TESObjectREFR::baseForm` (+0x20).
const FORM_ID: u32 = 0xc;
const REFR_BASE: u32 = 0x20;

// ---- magic effects ----

/// `EffectSetting::archtype` (+0x98, a byte) and `actorVal` (+0x9C, a byte).
const EFFECT_ARCHETYPE: u32 = 0x98;
const EFFECT_ACTOR_VALUE: u32 = 0x9c;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBaseEffectAV_Execute.
/// The actor value (a nonzero code) of the value-modifier effect (archetype 0); -1 for anything
/// else: a failed read, no form, not an effect setting, another archetype or actor value 0.
fn get_base_effect_av(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let read = Read::of(e, &a);
    let effect = read.form(0);
    if read.ok && effect != 0 && is_type(e, effect, VTBL_EFFECT_SETTING) {
        let value = e.mem.u8(effect + EFFECT_ACTOR_VALUE);
        if e.mem.u8(effect + EFFECT_ARCHETYPE) == 0 && value != 0 {
            a.set_result(e, f64::from(value));
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetBaseEffectArchetype_Execute.
/// The effect's archetype; -1 for a failed read, no form or not an effect setting.
fn get_base_effect_archetype(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let read = Read::of(e, &a);
    let effect = read.form(0);
    if read.ok && effect != 0 && is_type(e, effect, VTBL_EFFECT_SETTING) {
        a.set_result(e, f64::from(e.mem.u8(effect + EFFECT_ARCHETYPE)));
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetActorValueModifierAlt_Execute.
/// Deprecated: the result 0, the arguments not read.
fn get_actor_value_modifier_alt(e: &mut Engine, w: &[u32]) -> Ret {
    CommandArgs::new(w).set_result(e, 0.0);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetActorEffectType_Execute.
/// The spell's type (`SpellItem::type`, +0x34), echoed `GetActorEffectType >> %.2f` in console
/// mode. A failed read, no form or not a spell: the result -1, no echo.
fn get_actor_effect_type(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let spell = read.form(0);
    if read.ok && spell != 0 && is_type(e, spell, VTBL_SPELL_ITEM) {
        let kind = f64::from(e.mem.u32(spell + SPELL_TYPE));
        a.set_result(e, kind);
        console_echo(e, "GetActorEffectType >> %.2f", &args![kind]);
    } else {
        a.set_result(e, -1.0);
    }
    handled(true)
}

/// `SpellItem::type` (+0x34).
const SPELL_TYPE: u32 = 0x34;

// ---- creatures ----

/// `TESCreature::combatSkill` (+0x12D, a byte).
const CREATURE_COMBAT_SKILL: u32 = 0x12d;
/// `TESForm::IsActor` (vtable +0x100) and `TESObjectREFR::extraDataList` (+0x44), with the type
/// of its `ExtraLeveledCreature` (0x2E, `+0xC` the template) and `BaseExtraList::GetByType`
/// (`00410220`, `thiscall`: the list, the type).
const IS_ACTOR: u32 = 0x100;
const REFR_EXTRA: u32 = 0x44;
const EXTRA_LEVELED_CREATURE: u32 = 0x2e;
const EXTRA_VALUE: u32 = 0xc;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp: Actor::GetActorBase.
/// The actor's leveled-creature template when its extra data has one, else its base form.
fn actor_base(e: &mut Engine, actor: u32) -> u32 {
    let extra = e
        .call(
            EXTRA_GET_BY_TYPE,
            &args![actor + REFR_EXTRA, EXTRA_LEVELED_CREATURE],
        )
        .u32();
    if extra != 0 && e.mem.u32(extra + EXTRA_VALUE) != 0 {
        return e.mem.u32(extra + EXTRA_VALUE);
    }
    e.mem.u32(actor + REFR_BASE)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetCreatureCombatSkill_Execute.
/// The creature's combat skill: the argument's, else the calling actor's base. A failed read, no
/// argument and no calling actor, or a form that is not a creature: the result 0. JohnnyGuitar
/// compares the vtable of whatever the actor's base is, null included; a null base here fails
/// the type check instead (a deliberate guard).
fn get_creature_combat_skill(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let mut creature = read.form(0);
    if creature == 0 {
        if a.this_obj == 0 || !e.vcall(a.this_obj, IS_ACTOR, &args![]).bool() {
            return handled(true);
        }
        creature = actor_base(e, a.this_obj);
    }
    if creature != 0 && is_type(e, creature, VTBL_CREATURE_BASE) {
        a.set_result(e, f64::from(e.mem.u8(creature + CREATURE_COMBAT_SKILL)));
    }
    handled(true)
}

// ---- karma ----

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`), its `ActorValueOwner` (+0xA4) and
/// the owner's `GetActorValueF` (vtable +0xC) of the karma actor value (`kAVCode_Karma`, 0x17).
const PLAYER: u32 = 0x011d_ea3c;
const ACTOR_VALUE_OWNER: u32 = 0xa4;
const GET_ACTOR_VALUE_F: u32 = 0xc;
const AV_KARMA: u32 = 0x17;
/// `TESActorBaseData::GetAlignmentForKarma` (`0047E040`, `cdecl`: the karma as a float; the
/// tier, 0 to 4) and `Actor::GetKarmaTitle` (`0047E0E0`, `cdecl`: the actor; the title text).
const GET_KARMA_TIER: u32 = 0x0047_e040;
const GET_KARMA_TITLE: u32 = 0x0047_e0e0;
/// The game settings (`Setting` string pointers) the tiers 0 to 4 name: `sAlignGood`,
/// `sAlignNeutral`, `sAlignEvil`, `sAlignVeryGood`, `sAlignVeryEvil`.
const TIER_SETTINGS: [u32; 5] = [
    0x011d_41b4,
    0x011d_3208,
    0x011d_4580,
    0x011d_5000,
    0x011d_31d8,
];

/// The text at the pointer a game setting holds at `setting`.
fn setting_text(e: &Engine, setting: u32) -> Vec<u8> {
    let text = e.mem.u32(setting);
    if text == 0 {
        return Vec::new();
    }
    e.mem.cstr(text)
}

/// `text` in a guest buffer on the stack, ended by 0: its address to `f`.
fn with_text<R>(e: &mut Engine, text: &[u8], f: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(text.len() as u32 + 1, |e, at| {
        e.mem.write(at.addr(), text);
        e.mem.set_u8(at.addr() + text.len() as u32, 0);
        f(e, at)
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetPlayerKarmaTitle_Execute.
/// With the argument 1, the text of the player's karma tier (the game setting of the tier the
/// exe's `GetAlignmentForKarma` gives the player's karma); otherwise the player's karma title
/// (`Actor::GetKarmaTitle`). The string result, echoed `GetPlayerKarmaTitle >> %s` in console
/// mode. JohnnyGuitar leaves its text unset for a tier above 4 and prints and assigns whatever
/// the stack held; here it is the empty text, as it is for a title the exe does not answer
/// (deliberate guards). A failed read is the argument 0.
fn get_player_karma_title(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let tier_or_title = read.int(0, 0);
    let text = if tier_or_title == 1 {
        let player = e.mem.u32(PLAYER);
        let karma = e
            .vcall(
                player + ACTOR_VALUE_OWNER,
                GET_ACTOR_VALUE_F,
                &args![AV_KARMA],
            )
            .f32();
        let tier = e.call(GET_KARMA_TIER, &args![karma]).u32() as usize;
        match TIER_SETTINGS.get(tier) {
            Some(&setting) => setting_text(e, setting),
            None => Vec::new(),
        }
    } else {
        let player = e.mem.u32(PLAYER);
        let title = e.call(GET_KARMA_TITLE, &args![player]).u32();
        if title == 0 {
            Vec::new()
        } else {
            e.mem.cstr(title)
        }
    };
    with_text(e, &text, |e, at| {
        console_echo(e, "GetPlayerKarmaTitle >> %s", &args![at]);
    });
    assign_to_string_var(e, &a, &text);
    handled(true)
}

// ---- recipes ----

/// `TESDataHandler` (`*011C3F2C`) and its `kRecipes` (+0xA0, a `BSSimpleList` whose head node is
/// in place: the item, then the next node).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_RECIPES: u32 = 0xa0;
/// `TESRecipe::outputs` (+0x44, a `tList<RecipeComponent>` whose head node is in place) and
/// `RecipeComponent::item` (+4).
const RECIPE_OUTPUTS: u32 = 0x44;
const COMPONENT_ITEM: u32 = 4;
/// `TESRecipeCategory::flags` (+0x24).
const CATEGORY_FLAGS: u32 = 0x24;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetFormRecipesAlt_Execute.
/// An array of the recipes (in the data handler's list order) that have the form among their
/// outputs, compared by form id. The array is made whether or not the read, or the form, is
/// there; then it is empty.
fn get_form_recipes_alt(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let modi = vars::script_mod_index(e, a.script);
    let array = vars::create_array(e, vars::KEY_NUMBER, true, modi);
    a.set_result(e, f64::from(array));
    let read = Read::of(e, &a);
    let form = read.form(0);
    if !(read.ok && form != 0) {
        return handled(true);
    }
    let wanted = e.mem.u32(form + FORM_ID);
    let handler = e.mem.u32(DATA_HANDLER);
    let mut node = handler + DATA_RECIPES;
    let mut found = 0u32;
    while node != 0 && !(e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0) {
        let recipe = e.mem.u32(node);
        node = e.mem.u32(node + 4);
        if recipe == 0 {
            continue;
        }
        let mut output = recipe + RECIPE_OUTPUTS;
        if e.mem.u32(output) == 0 {
            continue;
        }
        while output != 0 {
            let component = e.mem.u32(output);
            if component != 0 {
                let item = e.mem.u32(component + COMPONENT_ITEM);
                if item != 0 && e.mem.u32(item + FORM_ID) == wanted {
                    let id = e.mem.u32(recipe + FORM_ID);
                    vars::set_element(e, array, &Key::Number(f64::from(found)), Value::Form(id));
                    found += 1;
                    break;
                }
            }
            output = e.mem.u32(output + 4);
        }
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetRecipeCategoryFlags_Execute.
/// The recipe category's flags, echoed `GetRecipeCategoryFlags >> %.f` in console mode. A failed
/// read, no form or not a recipe category: the result 0, no echo.
fn get_recipe_category_flags(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let category = read.form(0);
    if read.ok && category != 0 && is_type(e, category, VTBL_RECIPE_CATEGORY) {
        let flags = f64::from(e.mem.u32(category + CATEGORY_FLAGS));
        a.set_result(e, flags);
        console_echo(e, "GetRecipeCategoryFlags >> %.f", &args![flags]);
    }
    handled(true)
}

// ---- item effects ----

/// The size of the text buffer (`cEffects`) and the most text it holds.
const EFFECT_TEXT_SIZE: u32 = 512;
/// `TESObjectIMOD::description` (+0x74, a `TESDescription`), `TESDescription::Get` (`00482E90`,
/// `thiscall`: the description, the form, the chunk; the text or 0) and the chunk `'CSED'`.
const IMOD_DESCRIPTION: u32 = 0x74;
const DESCRIPTION_GET: u32 = 0x0048_2e90;
const CHUNK_DESC: u32 = 0x4353_4544;
/// `AlchemyItem::magicItem.list` (+0x3C) and `EnchantmentItem::magicItem.list` (+0x24), each an
/// `EffectItemList`; `EffectItemList::GetEffectsString` (`00406620`, `thiscall`: the list, the
/// buffer, its size).
const INGESTIBLE_EFFECTS: u32 = 0x3c;
const ENCHANTMENT_EFFECTS: u32 = 0x24;
const GET_EFFECTS_STRING: u32 = 0x0040_6620;
/// `TESAmmo::GetEffectNames` (`00503A70`, `thiscall`: the ammo, the buffer, its size).
const AMMO_EFFECT_NAMES: u32 = 0x0050_3a70;
/// `TESEnchantableForm::GetFormEnchanting` (`004BE330`, `cdecl`: the form; its enchantment).
const FORM_ENCHANTING: u32 = 0x004b_e330;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_GetItemEffectString_Execute.
/// The effects of the form (else the calling reference's base form) as text, assigned as the
/// string result (the empty one too) and echoed `GetItemEffectString >> %s` in console mode: an
/// item mod's description, an ingestible's or an ammo's effects, or the effects of the
/// enchantment of any other form (a weapon or armor; none: the empty text). With neither a form
/// nor a calling reference, or no base form: nothing assigned, the result 0. The text is kept to
/// the 511 bytes of JohnnyGuitar's buffer (its `strcpy_s` of a longer description aborts the
/// game; cut here, a deliberate guard).
fn get_item_effect_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let mut form = read.form(0);
    if form == 0 {
        if a.this_obj == 0 {
            return handled(true);
        }
        form = e.mem.u32(a.this_obj + REFR_BASE);
    }
    if form == 0 {
        return handled(true);
    }
    e.with_stack(EFFECT_TEXT_SIZE, |e, buffer| {
        let at = buffer.addr();
        for i in 0..EFFECT_TEXT_SIZE {
            e.mem.set_u8(at + i, 0);
        }
        match e.mem.u8(form + 4) {
            TYPE_ITEM_MOD => {
                let description = e
                    .call(
                        DESCRIPTION_GET,
                        &args![form + IMOD_DESCRIPTION, form, CHUNK_DESC],
                    )
                    .u32();
                if description != 0 {
                    let text = e.mem.cstr(description);
                    let kept = text.len().min(EFFECT_TEXT_SIZE as usize - 1);
                    e.mem.write(at, &text[..kept]);
                }
            }
            TYPE_INGESTIBLE => {
                e.call(
                    GET_EFFECTS_STRING,
                    &args![form + INGESTIBLE_EFFECTS, buffer, EFFECT_TEXT_SIZE],
                );
            }
            TYPE_AMMO => {
                e.call(AMMO_EFFECT_NAMES, &args![form, buffer, EFFECT_TEXT_SIZE]);
            }
            _ => {
                let enchantment = e.call(FORM_ENCHANTING, &args![form]).u32();
                if enchantment != 0 {
                    e.call(
                        GET_EFFECTS_STRING,
                        &args![enchantment + ENCHANTMENT_EFFECTS, buffer, EFFECT_TEXT_SIZE],
                    );
                }
            }
        }
        let text = e.mem.cstr(at);
        assign_to_string_var(e, &a, &text);
        console_echo(e, "GetItemEffectString >> %s", &args![buffer]);
    });
    handled(true)
}

#[cfg(test)]
#[path = "effects_recipes_tests.rs"]
mod tests;
