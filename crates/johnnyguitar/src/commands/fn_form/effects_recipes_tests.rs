//! Tests of `fn_form::effects_recipes`' commands, called through their records, on forms built in
//! the test's memory (their class's vtable first, their type byte at +4, their form id at +0xC).

use super::*;
use crate::test_support::*;
use nvse::vars::{self, Data, Key};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable, the type byte and the form id.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// An engine with the pages the commands read mapped: the data handler's global and the game
/// settings, the player's global.
fn game() -> Engine {
    let mut e = engine(true);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_0000, 0x1_0000);
    e
}

/// Calls `opcode` on the reference `this` with `args`: the handler's `al` and the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// A recorded print: the format, the first two words of the arguments and, when the first is a
/// string's address, its text.
type Print = (Vec<u8>, u32, u32, Vec<u8>);

/// The console turned on, its prints recorded (`strings`: the first argument a string).
fn console(e: &mut Engine, strings: bool) -> Rc<RefCell<Vec<Print>>> {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let list = a[2];
        let first = e.mem.u32(list);
        let text = if strings {
            e.mem.cstr(first)
        } else {
            Vec::new()
        };
        p.borrow_mut()
            .push((e.mem.cstr(a[1]), first, e.mem.u32(list + 4), text));
        Ret::default()
    });
    printed
}

/// The double a print's two words make.
fn double_of(low: u32, high: u32) -> f64 {
    f64::from_bits(u64::from(low) | (u64::from(high) << 32))
}

/// The text a string result names.
fn string_of(e: &Engine, result: f64) -> Vec<u8> {
    vars::string(e, result as u32).expect("a string")
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_BASE_EFFECT_AV, "GetBaseEffectAV"),
        (GET_BASE_EFFECT_ARCHETYPE, "GetBaseEffectArchetype"),
        (GET_ACTOR_VALUE_MODIFIER_ALT, "GetActorValueModifierAlt"),
        (GET_CREATURE_COMBAT_SKILL, "GetCreatureCombatSkill"),
        (GET_ACTOR_EFFECT_TYPE, "GetActorEffectType"),
        (GET_PLAYER_KARMA_TITLE, "GetPlayerKarmaTitle"),
        (GET_FORM_RECIPES_ALT, "GetFormRecipesAlt"),
        (GET_RECIPE_CATEGORY_FLAGS, "GetRecipeCategoryFlags"),
        (GET_ITEM_EFFECT_STRING, "GetItemEffectString"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// GetBaseEffectAV: the actor value (+0x9C) of a value-modifier (+0x98 archetype 0) effect; -1
/// for another archetype, actor value 0, another class or no form.
/// GetBaseEffectArchetype: the archetype; -1 for another class or no form.
#[test]
fn base_effect_actor_value_and_archetype() {
    let mut e = game();
    let effect = new_form(&mut e, 0xb0, VTBL_EFFECT_SETTING, 0x10, 0x0010_0001);
    let other = new_form(&mut e, 0xb0, VTBL_SPELL_ITEM, 0x18, 0x0010_0002);
    script_ref(&mut e, 1, effect);
    script_ref(&mut e, 2, other);
    script_ref(&mut e, 3, 0);
    e.mem.set_u8(effect + 0x9c, 5);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]), (1, 5.0));
    assert_eq!(call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(1)]).1, 0.0);

    e.mem.set_u8(effect + 0x98, 3);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]).1, -1.0);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(1)]).1, 3.0);

    e.mem.set_u8(effect + 0x98, 0);
    e.mem.set_u8(effect + 0x9c, 0);
    assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(1)]).1, -1.0);

    for index in [2, 3] {
        assert_eq!(call(&mut e, GET_BASE_EFFECT_AV, &[form(index)]).1, -1.0);
        assert_eq!(
            call(&mut e, GET_BASE_EFFECT_ARCHETYPE, &[form(index)]).1,
            -1.0
        );
    }
}

/// GetActorValueModifierAlt: deprecated, the result 0 over what was there, nothing read.
#[test]
fn actor_value_modifier_alt_answers_zero() {
    let mut e = game();
    let words = line(&mut e, GET_ACTOR_VALUE_MODIFIER_ALT, &[]);
    e.mem.set_f64(RESULT, 9.0);
    let execute = e
        .mem
        .u32(nvse::table::record_of(&e, GET_ACTOR_VALUE_MODIFIER_ALT) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    assert_eq!(e.mem.f64(RESULT), 0.0);
}

/// GetCreatureCombatSkill (+0x12D): the argument's; without one the calling actor's base (its
/// `ExtraLeveledCreature`'s template, +0x10, when it has one, not its original base); a non-creature, a caller that is not an
/// actor, no caller, an actor without a base: 0.
#[test]
fn creature_combat_skill_takes_the_argument_or_the_actor_base() {
    let mut e = game();
    let template = Rc::new(Cell::new(0u32));
    let t = template.clone();
    e.register_double(0x0041_0220, move |_, a| {
        assert_eq!(a[1], 0x2e);
        t.get().into_ret()
    });
    let actor_vtable = e.mem.alloc(0x200);
    let yes = 0x0fff_0020;
    e.register(yes, |_, _| 1u32.into_ret());
    e.mem.set_u32(actor_vtable + 0x100, yes);
    let object_vtable = e.mem.alloc(0x200);
    let no = 0x0fff_0024;
    e.register(no, |_, _| Ret::default());
    e.mem.set_u32(object_vtable + 0x100, no);

    let creature = new_form(&mut e, 0x160, VTBL_CREATURE_BASE, 0x2b, 0x0010_0010);
    e.mem.set_u8(creature + 0x12d, 40);
    let leveled = new_form(&mut e, 0x160, VTBL_CREATURE_BASE, 0x2b, 0x0010_0011);
    e.mem.set_u8(leveled + 0x12d, 70);
    let other = new_form(&mut e, 0x160, VTBL_SPELL_ITEM, 0x18, 0x0010_0012);
    e.mem.set_u8(other + 0x12d, 99);
    script_ref(&mut e, 1, creature);
    script_ref(&mut e, 2, other);

    let actor = new_form(&mut e, 0x200, actor_vtable, 0x3b, 0x0010_0020);
    e.mem.set_u32(actor + 0x20, creature);
    let thing = new_form(&mut e, 0x200, object_vtable, 0x3a, 0x0010_0021);
    e.mem.set_u32(thing + 0x20, creature);

    assert_eq!(
        call(&mut e, GET_CREATURE_COMBAT_SKILL, &[form(1)]),
        (1, 40.0)
    );
    assert_eq!(call(&mut e, GET_CREATURE_COMBAT_SKILL, &[form(2)]).1, 0.0);
    assert_eq!(
        call_on(&mut e, GET_CREATURE_COMBAT_SKILL, actor, &[]).1,
        40.0
    );
    assert_eq!(
        call_on(&mut e, GET_CREATURE_COMBAT_SKILL, actor, &[form(2)]).1,
        0.0,
        "the argument is not a creature: no fallback"
    );

    template.set(e.mem.alloc(0x14));
    e.mem.set_u32(template.get() + 0xc, other);
    e.mem.set_u32(template.get() + 0x10, leveled);
    assert_eq!(
        call_on(&mut e, GET_CREATURE_COMBAT_SKILL, actor, &[]).1,
        70.0
    );
    template.set(0);

    assert_eq!(
        call_on(&mut e, GET_CREATURE_COMBAT_SKILL, thing, &[]).1,
        0.0
    );
    assert_eq!(call(&mut e, GET_CREATURE_COMBAT_SKILL, &[]).1, 0.0);
    e.mem.set_u32(actor + 0x20, 0);
    assert_eq!(
        call_on(&mut e, GET_CREATURE_COMBAT_SKILL, actor, &[]).1,
        0.0,
        "a null base fails the type check"
    );
}

/// GetPlayerKarmaTitle: with the argument 1 the game setting of the tier the exe gives the
/// player's karma (`GetActorValueF` of the karma, 0x17); otherwise the exe's title of the player.
/// Echoed `GetPlayerKarmaTitle >> %s` in console mode only. A tier above 4: the empty text.
#[test]
fn karma_title_or_tier_text() {
    let mut e = game();
    let player = e.mem.alloc(0x200);
    e.set_global::<u32>(PLAYER, player);
    let owner_vtable = e.mem.alloc(0x40);
    let karma = Rc::new(Cell::new(0.0f32));
    let k = karma.clone();
    let value = 0x0fff_0030;
    e.register_double(value, move |_, a| {
        assert_eq!(a[1], 0x17);
        k.get().into_ret()
    });
    e.mem.set_u32(owner_vtable + 0xc, value);
    e.mem.set_u32(player + 0xa4, owner_vtable);
    e.register_double(0x0047_e040, |_, a| {
        ((f32::from_bits(a[0]) / 100.0) as u32).into_ret()
    });
    let title = e.mem.alloc(0x20);
    e.mem.write(title, b"Vault Dweller\0");
    e.register_double(0x0047_e0e0, move |_, a| {
        assert_eq!(a[0], player);
        title.into_ret()
    });
    for (i, setting) in TIER_SETTINGS.into_iter().enumerate() {
        let text = e.mem.alloc(0x20);
        e.mem.write(text, format!("tier {i}\0").as_bytes());
        e.mem.set_u32(setting, text);
    }

    let (ok, r) = call(&mut e, GET_PLAYER_KARMA_TITLE, &[]);
    assert_eq!(ok, 1);
    assert_eq!(string_of(&e, r), b"Vault Dweller");
    let printed = console(&mut e, true);
    for (kind, value, expected) in [
        (1, 300.0, &b"tier 3"[..]),
        (1, 0.0, b"tier 0"),
        (1, 400.0, b"tier 4"),
        (1, 900.0, b""),
        (0, 300.0, b"Vault Dweller"),
        (2, 300.0, b"Vault Dweller"),
    ] {
        karma.set(value);
        let (_, r) = call(&mut e, GET_PLAYER_KARMA_TITLE, &[int(kind)]);
        assert_eq!(string_of(&e, r), expected, "{kind} {value}");
        let (format, _, _, text) = printed.borrow().last().unwrap().clone();
        assert_eq!(format, b"GetPlayerKarmaTitle >> %s");
        assert_eq!(text, expected);
    }
    assert_eq!(printed.borrow().len(), 6);
}

/// GetActorEffectType: the spell's type (+0x34), echoed `GetActorEffectType >> %.2f` in console
/// mode; not a spell or no form: -1, no echo.
#[test]
fn actor_effect_type_reads_the_spell() {
    let mut e = game();
    let printed = console(&mut e, false);
    let spell = new_form(&mut e, 0x44, VTBL_SPELL_ITEM, 0x14, 0x0010_0030);
    e.mem.set_u32(spell + 0x34, 5);
    let effect = new_form(&mut e, 0xb0, VTBL_EFFECT_SETTING, 0x10, 0x0010_0031);
    script_ref(&mut e, 1, spell);
    script_ref(&mut e, 2, effect);
    script_ref(&mut e, 3, 0);
    assert_eq!(call(&mut e, GET_ACTOR_EFFECT_TYPE, &[form(1)]), (1, 5.0));
    let (format, low, high, _) = printed.borrow()[0].clone();
    assert_eq!(format, b"GetActorEffectType >> %.2f");
    assert_eq!(double_of(low, high), 5.0);
    for index in [2, 3] {
        assert_eq!(call(&mut e, GET_ACTOR_EFFECT_TYPE, &[form(index)]).1, -1.0);
    }
    assert_eq!(printed.borrow().len(), 1);
}

/// A recipe with the components `items` as its outputs (a `tList` whose head node is in place at
/// +0x44), as `TESRecipe` builds them.
fn new_recipe(e: &mut Engine, id: u32, items: &[u32]) -> u32 {
    let recipe = new_form(e, 0x5c, 0x0103_6b2c, 0x6a, id);
    let mut node = recipe + 0x44;
    for (i, &item) in items.iter().enumerate() {
        let component = e.mem.alloc(8);
        e.mem.set_u32(component + 4, item);
        e.mem.set_u32(node, component);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    recipe
}

/// GetFormRecipesAlt: the recipes whose outputs hold a form of the argument's id, in the data
/// handler's order, one entry each; the array is made with no recipe, no form or an unread
/// argument.
#[test]
fn form_recipes_lists_the_recipes_that_make_it() {
    let mut e = game();
    let target = new_form(&mut e, 0x40, 0x0102_b0c4, 0x20, 0x0010_0100);
    let twin = new_form(&mut e, 0x40, 0x0102_b0c4, 0x20, 0x0010_0100);
    let other = new_form(&mut e, 0x40, 0x0102_b0c4, 0x20, 0x0010_0101);
    let (r1, r2, r3, r4, r5) = (
        new_recipe(&mut e, 0x0010_0201, &[other, target]),
        new_recipe(&mut e, 0x0010_0202, &[]),
        new_recipe(&mut e, 0x0010_0203, &[other]),
        new_recipe(&mut e, 0x0010_0204, &[twin, target]),
        new_recipe(&mut e, 0x0010_0205, &[0, other]),
    );
    let handler = e.mem.alloc(0x1000);
    e.mem.set_u32(DATA_HANDLER, handler);
    let mut node = handler + 0xa0;
    for recipe in [r1, r2, r3, r4, r5] {
        e.mem.set_u32(node, recipe);
        let next = e.mem.alloc(8);
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    script_ref(&mut e, 1, target);
    script_ref(&mut e, 2, other);
    script_ref(&mut e, 3, 0);

    let ids = |e: &mut Engine, array: f64| -> Vec<u32> {
        let id = array as u32;
        let len = vars::array(e, id).expect("an array").len();
        (0..len)
            .map(|i| match vars::get_element(e, id, &Key::Number(i as f64)) {
                Some(element) => match element.data {
                    Data::Form(f) => f,
                    other => panic!("a form expected, got {other:?}"),
                },
                None => panic!("element {i} missing"),
            })
            .collect()
    };
    let (ok, r) = call(&mut e, GET_FORM_RECIPES_ALT, &[form(1)]);
    assert_eq!(ok, 1);
    assert_eq!(ids(&mut e, r), [0x0010_0201, 0x0010_0204]);
    let (_, r) = call(&mut e, GET_FORM_RECIPES_ALT, &[form(2)]);
    assert_eq!(ids(&mut e, r), [0x0010_0201, 0x0010_0203, 0x0010_0205]);
    let (_, r) = call(&mut e, GET_FORM_RECIPES_ALT, &[form(3)]);
    assert_eq!(ids(&mut e, r), Vec::<u32>::new(), "no form: an empty array");
}

/// GetRecipeCategoryFlags: the category's flags (+0x24), echoed `GetRecipeCategoryFlags >> %.f`
/// in console mode; not a category or no form: 0, no echo.
#[test]
fn recipe_category_flags() {
    let mut e = game();
    let printed = console(&mut e, false);
    let category = new_form(&mut e, 0x2c, VTBL_RECIPE_CATEGORY, 0x6b, 0x0010_0300);
    e.mem.set_u32(category + 0x24, 3);
    let other = new_form(&mut e, 0x2c, VTBL_SPELL_ITEM, 0x18, 0x0010_0301);
    e.mem.set_u32(other + 0x24, 9);
    script_ref(&mut e, 1, category);
    script_ref(&mut e, 2, other);
    script_ref(&mut e, 3, 0);
    assert_eq!(
        call(&mut e, GET_RECIPE_CATEGORY_FLAGS, &[form(1)]),
        (1, 3.0)
    );
    let (format, low, high, _) = printed.borrow()[0].clone();
    assert_eq!(format, b"GetRecipeCategoryFlags >> %.f");
    assert_eq!(double_of(low, high), 3.0);
    for index in [2, 3] {
        assert_eq!(
            call(&mut e, GET_RECIPE_CATEGORY_FLAGS, &[form(index)]).1,
            0.0
        );
    }
    assert_eq!(printed.borrow().len(), 1);
}

/// Writes `text` and its 0 at `at`.
fn put(e: &mut Engine, at: u32, text: &[u8]) {
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// GetItemEffectString by class: an item mod's description (the exe's `TESDescription::Get`,
/// chunk `'CSED'`, cut at 511 bytes, none: empty), an ingestible's or an ammo's effects, a
/// weapon's or armor's enchantment effects (none: empty); the string assigned, echoed in console
/// mode. The form is the argument, else the calling reference's base; with neither the result is
/// 0, no string, no echo.
#[test]
fn item_effect_string_by_class() {
    let mut e = game();
    let printed = console(&mut e, true);
    let imod = new_form(&mut e, 0xb0, 0x0102_b5ac, TYPE_ITEM_MOD, 0x0010_0400);
    let alch = new_form(&mut e, 0xd8, 0x0101_1964, TYPE_INGESTIBLE, 0x0010_0401);
    let ammo = new_form(&mut e, 0xdc, 0x0102_6064, TYPE_AMMO, 0x0010_0402);
    let weapon = new_form(&mut e, 0x388, 0x0102_c51c, 0x28, 0x0010_0403);
    let armor = new_form(&mut e, 0x190, 0x0102_a62c, 0x18, 0x0010_0404);
    let enchantment = new_form(&mut e, 0x44, 0x0101_2000, 0x15, 0x0010_0405);
    for (i, f) in [imod, alch, ammo, weapon, armor].into_iter().enumerate() {
        script_ref(&mut e, i as u16 + 1, f);
    }

    let description = e.mem.alloc(0x400);
    put(&mut e, description, b"Fits a scope.");
    let at = Rc::new(Cell::new(description));
    let d = at.clone();
    e.register_double(0x0048_2e90, move |_, a| {
        assert_eq!((a[0], a[1], a[2]), (imod + 0x74, imod, 0x4353_4544));
        d.get().into_ret()
    });
    e.register_double(0x0040_6620, move |e, a| {
        assert_eq!(a[2], 512);
        let text: &[u8] = match a[0] {
            x if x == alch + 0x3c => b"Restore Health",
            x if x == enchantment + 0x24 => b"Fortify Luck",
            x => panic!("effects of {x:08x}"),
        };
        put(e, a[1], text);
        Ret::default()
    });
    e.register_double(0x0050_3a70, move |e, a| {
        assert_eq!((a[0], a[2]), (ammo, 512));
        put(e, a[1], b"Armor Piercing");
        Ret::default()
    });
    e.register_double(0x004b_e330, move |_, a| {
        (if a[0] == weapon { enchantment } else { 0 }).into_ret()
    });

    let mut seen = 0;
    for (index, expected) in [
        (1, &b"Fits a scope."[..]),
        (2, b"Restore Health"),
        (3, b"Armor Piercing"),
        (4, b"Fortify Luck"),
        (5, b""),
    ] {
        let (ok, r) = call(&mut e, GET_ITEM_EFFECT_STRING, &[form(index)]);
        assert_eq!(ok, 1);
        assert_eq!(string_of(&e, r), expected, "form {index}");
        seen += 1;
        let (format, _, _, text) = printed.borrow()[seen - 1].clone();
        assert_eq!(format, b"GetItemEffectString >> %s");
        assert_eq!(text, expected, "echo {index}");
    }

    let long = vec![b'x'; 600];
    put(&mut e, description, &long);
    let (_, r) = call(&mut e, GET_ITEM_EFFECT_STRING, &[form(1)]);
    assert_eq!(string_of(&e, r), vec![b'x'; 511], "cut to the buffer");
    at.set(0);
    let (_, r) = call(&mut e, GET_ITEM_EFFECT_STRING, &[form(1)]);
    assert_eq!(string_of(&e, r), b"", "no description: empty");
    seen += 2;

    let reference = new_form(&mut e, 0x100, 0x0102_f55c, 0x3a, 0x0010_0410);
    e.mem.set_u32(reference + 0x20, alch);
    let (_, r) = call_on(&mut e, GET_ITEM_EFFECT_STRING, reference, &[]);
    assert_eq!(string_of(&e, r), b"Restore Health", "the caller's base");
    seen += 1;
    assert_eq!(printed.borrow().len(), seen);

    e.mem.set_u32(reference + 0x20, 0);
    assert_eq!(
        call_on(&mut e, GET_ITEM_EFFECT_STRING, reference, &[]).1,
        0.0
    );
    assert_eq!(call(&mut e, GET_ITEM_EFFECT_STRING, &[]).1, 0.0);
    assert_eq!(printed.borrow().len(), seen, "nothing assigned, no echo");
}
