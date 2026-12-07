//! Tests of `fn_form`'s commands, called through their records, on forms built in the test's
//! memory (their class's vtable first, their type byte at +4).

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// A form argument: script reference `index` (`r`).
fn form(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A form of `size` bytes with the class's vtable and the type byte.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    f
}

const WEAP: u8 = 0x28;
const STAT: u8 = 0x20;
const ARMO: u8 = 0x18;
const CELL: u8 = 0x39;
const REFR: u8 = 0x3a;
const EFSH: u8 = 0x4f;
const DEBR: u8 = 0x52;
const NPC: u8 = 0x2a;
const CREA: u8 = 0x2b;
const QUST: u8 = 0x47;
const TXST: u8 = 0x04;
const FACT: u8 = 0x08;
const CAMS: u8 = 0x5e;

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (
            SET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            "SetInteriorLightingTraitNumeric",
        ),
        (SET_WEAPON_1ST_PERSON_MODEL, "SetWeapon1stPersonModel"),
        (SET_EQUIP_TYPE, "SetEquipType"),
        (SET_WEAPON_WORLD_MODEL_PATH, "SetWeaponWorldModelPath"),
        (
            SET_EFFECT_SHADER_TRAIT_NUMERIC,
            "SetEffectShaderTraitNumeric",
        ),
        (CLEAR_ARMOR_ALT_TEXTURE, "ClearArmorAltTexture"),
        (GET_BASE_SCALE, "GetBaseScale"),
        (GET_QUEST_FAILED, "GetQuestFailed"),
        (SET_MESSAGE_ICON_PATH, "SetMessageIconPath"),
        (GET_MESSAGE_ICON_PATH, "GetMessageIconPath"),
        (GET_AVAILABLE_PERKS, "GetAvailablePerks"),
        (SET_ARMOR_ALT_TEXTURE, "SetArmorAltTexture"),
        (CLEAR_WEAPON_ALT_TEXTURE, "ClearWeaponAltTexture"),
        (SET_FACTION_FLAGS, "SetFactionFlags"),
        (GET_CAMERA_SHOT_TRAIT_NUMERIC, "GetCameraShotTraitNumeric"),
        (SET_CAMERA_SHOT_TRAIT_NUMERIC, "SetCameraShotTraitNumeric"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// SetWeapon1stPersonModel: type 0 the first-person object (+0x250), 1 to 7 the mod objects in
/// JohnnyGuitar's order (mod 1, 2, 12, 3, 13, 23, 123 of the array at +0x254); no static clears.
/// Not a weapon, a non-static or type 8: the result 0, nothing written.
#[test]
fn weapon_1st_person_model_maps_the_types() {
    let mut e = engine(true);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, stat);
    for (kind, field) in [
        (0, 0x250),
        (1, 0x254),
        (2, 0x258),
        (3, 0x260),
        (4, 0x25c),
        (5, 0x268),
        (6, 0x264),
        (7, 0x26c),
    ] {
        let r = call(
            &mut e,
            SET_WEAPON_1ST_PERSON_MODEL,
            &[form(1), int(kind), form(2)],
        );
        assert_eq!(r, (1, 1.0), "type {kind}");
        assert_eq!(e.mem.u32(weapon + field), stat, "type {kind}");
    }
    let (_, r) = call(&mut e, SET_WEAPON_1ST_PERSON_MODEL, &[form(1), int(3)]);
    assert_eq!(r, 1.0);
    assert_eq!(e.mem.u32(weapon + 0x260), 0, "no static clears");

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 3, armor);
    let before = e.mem.u32(weapon + 0x250);
    for args in [
        vec![form(2), int(0), form(2)],
        vec![form(1), int(0), form(3)],
        vec![form(1), int(8), form(2)],
    ] {
        let (_, r) = call(&mut e, SET_WEAPON_1ST_PERSON_MODEL, &args);
        assert_eq!(r, 0.0);
    }
    assert_eq!(e.mem.u32(weapon + 0x250), before);
}

/// SetWeaponWorldModelPath: the path through the world model's (+0x200) `SetModel` (vtable
/// +0x18), here a stand-in that takes the text into the model's string; not a weapon: 0.
#[test]
fn weapon_world_model_path_goes_through_set_model() {
    let mut e = engine(true);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let model_vtable = e.mem.alloc(0x20);
    const SET_MODEL_STAND_IN: u32 = 0x0fff_0010;
    e.mem.set_u32(model_vtable + 0x18, SET_MODEL_STAND_IN);
    e.mem.set_u32(weapon + 0x200, model_vtable);
    e.register(SET_MODEL_STAND_IN, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0] + 4, buffer);
        e.mem.set_u16(a[0] + 8, text.len() as u16);
        Ret::default()
    });
    script_ref(&mut e, 1, weapon);
    let (_, r) = call(
        &mut e,
        SET_WEAPON_WORLD_MODEL_PATH,
        &[form(1), s(b"Weapons\\2HandRifle\\Varmint.nif")],
    );
    assert_eq!(r, 1.0);
    let at = e.mem.u32(weapon + 0x204);
    assert_eq!(e.mem.cstr(at), b"Weapons\\2HandRifle\\Varmint.nif");

    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    script_ref(&mut e, 2, stat);
    let (_, r) = call(&mut e, SET_WEAPON_WORLD_MODEL_PATH, &[form(2), s(b"x.nif")]);
    assert_eq!(r, 0.0);

    // A path longer than JohnnyGuitar's `MAX_PATH` buffer, read whole (`NV_NVSE_LIST_GUARD`):
    // handed on whole, and the caller's frame above the command's own is left as it was.
    nvse::commands::array::set_fix(&mut e, nvse::commands::array::LIST_GUARD, true);
    let long: Vec<u8> = (0..1000).map(|i| b'a' + (i % 26) as u8).collect();
    e.with_stack(0x800, |e, caller| {
        for i in 0..0x800 {
            e.mem.set_u8(caller.addr() + i, 0xcc);
        }
        let (_, r) = call(e, SET_WEAPON_WORLD_MODEL_PATH, &[form(1), s(&long)]);
        assert_eq!(r, 1.0);
        assert!((0..0x800).all(|i| e.mem.u8(caller.addr() + i) == 0xcc));
    });
    let at = e.mem.u32(weapon + 0x204);
    assert_eq!(e.mem.cstr(at), long);
}

/// SetEquipType: the type (0 to 13) into the `BGSEquipType` the cast finds on the object (a
/// reference's base object); a form without one, or a type out of range: 0.
#[test]
fn equip_type_is_set_on_the_object() {
    let mut e = engine(true);
    const YES: u32 = 0x0fff_0020;
    const NO: u32 = 0x0fff_0024;
    e.register(YES, |_, _| 1u32.into_ret());
    e.register(NO, |_, _| 0u32.into_ret());
    // A weapon-like object, a reference and another form (each answering `IsReference`).
    let object_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(object_vtable + 0xf0, NO);
    let reference_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(reference_vtable + 0xf0, YES);
    let other_vtable = e.mem.alloc(0x200);
    e.mem.set_u32(other_vtable + 0xf0, NO);
    // The cast: the object's equip type at +0xC4 for the weapon class, none for others.
    e.register_double(0x00ec_43fb, move |e, a| {
        assert_eq!(
            (a[2], a[3]),
            (
                nvse::commands::rtti::TES_FORM,
                nvse::commands::rtti::BGS_EQUIP_TYPE
            )
        );
        let cast = if a[0] != 0 && e.mem.u32(a[0]) == object_vtable {
            a[0] + 0xc4
        } else {
            0
        };
        cast.into_ret()
    });
    let weapon = new_form(&mut e, 0x388, object_vtable, WEAP);
    let reference = new_form(&mut e, 0x100, reference_vtable, REFR);
    e.mem.set_u32(reference + 0x20, weapon);
    let other = new_form(&mut e, 0x100, other_vtable, STAT);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, reference);
    script_ref(&mut e, 3, other);

    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(1), int(3)]).1, 1.0);
    assert_eq!(e.mem.u32(weapon + 0xc8), 3);
    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(2), int(13)]).1, 1.0);
    assert_eq!(e.mem.u32(weapon + 0xc8), 13, "set on the reference's base");
    assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(3), int(2)]).1, 0.0);
    for out in [14, -1] {
        assert_eq!(call(&mut e, SET_EQUIP_TYPE, &[form(1), int(out)]).1, 0.0);
    }
    assert_eq!(e.mem.u32(weapon + 0xc8), 13);
}

/// A texture swap of `index` in a node of the game's heap list.
fn swap(e: &mut Engine, index: i32) -> u32 {
    let s = e.mem.alloc(0x88);
    e.mem.set_u32(s + 4, index as u32);
    s
}

/// The items of the list whose head node is at `head`.
fn items(e: &Engine, head: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut node = head;
    while node != 0 {
        out.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    out
}

/// ClearArmorAltTexture: -1 empties the model's list (the head node's item and link cleared, the
/// other nodes freed, not the swaps); an index takes the swap of that index out of the list as
/// the release's `tList::Remove` does (a node behind the head is unlinked from the node before it
/// and freed; the head takes its next node's item and link and that node is freed), not freeing
/// the swap; the result 1, or 0 for an index no swap has.
/// Models 1 to 4 are the biped and world ones at +0x7C, +0x9C, +0xBC, +0xDC.
#[test]
fn armor_alt_texture_clears_or_removes() {
    let mut e = engine(true);
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        assert_eq!(a[0], engine_core::units::platform::MEMORY_MANAGER);
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 1, armor);

    // -1: the male world model's list of two emptied.
    let world = armor + 0xbc;
    let (w0, w1) = (swap(&mut e, 4), swap(&mut e, 5));
    let wn = e.mem.alloc(8);
    e.mem.set_u32(world + 0x18, w0);
    e.mem.set_u32(world + 0x1c, wn);
    e.mem.set_u32(wn, w1);
    let r = call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(3), int(-1)]);
    assert_eq!(r.1, 1.0);
    assert_eq!(items(&e, world + 0x18), [0]);
    assert_eq!(*freed.borrow(), [wn]);

    // An index: the female biped model's list of three.
    let biped = armor + 0x9c;
    let (s0, s1, s2) = (swap(&mut e, 0), swap(&mut e, 1), swap(&mut e, 2));
    let (n1, n2) = (e.mem.alloc(8), e.mem.alloc(8));
    e.mem.set_u32(biped + 0x18, s0);
    e.mem.set_u32(biped + 0x1c, n1);
    e.mem.set_u32(n1, s1);
    e.mem.set_u32(n1 + 4, n2);
    e.mem.set_u32(n2, s2);
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(1)]).1,
        1.0
    );
    // The middle node, behind the head: unlinked and freed.
    assert_eq!(items(&e, biped + 0x18), [s0, s2]);
    assert_eq!(*freed.borrow(), [wn, n1]);
    // The last node, behind the head: unlinked and freed.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(2)]).1,
        1.0
    );
    assert_eq!(items(&e, biped + 0x18), [s0]);
    assert_eq!(*freed.borrow(), [wn, n1, n2]);
    // No such index: the result 0, nothing freed.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(9)]).1,
        0.0
    );
    assert_eq!(freed.borrow().len(), 3);
    // The head's own swap, alone: the head loses its item.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(2), int(0)]).1,
        1.0
    );
    assert_eq!(items(&e, biped + 0x18), [0]);
    assert_eq!(freed.borrow().len(), 3);
    // Another model or not an armor: 0.
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(1), int(5), int(-1)]).1,
        0.0
    );
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 2, weapon);
    assert_eq!(
        call(&mut e, CLEAR_ARMOR_ALT_TEXTURE, &[form(2), int(1), int(-1)]).1,
        0.0
    );
}

/// SetInteriorLightingTraitNumeric: traits 0 to 15 into an interior cell's lighting data (colour
/// bytes, integers, floats), echoed in console mode with the trait and the value
/// (`ConsoleManager::Print`); an exterior, a trait out of range or not a cell: 0, no echo.
#[test]
fn interior_lighting_traits_are_written() {
    let mut e = engine(true);
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let list = a[2];
        let value =
            f64::from_bits(u64::from(e.mem.u32(list + 4)) | (u64::from(e.mem.u32(list + 8)) << 32));
        p.borrow_mut()
            .push((e.mem.cstr(a[1]), e.mem.u32(list), value));
        Ret::default()
    });
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    e.mem.set_u8(cell + 0x24, 1);
    let data = e.mem.alloc(0x2c);
    e.mem.set_u32(cell + 0x48, data);
    script_ref(&mut e, 1, cell);

    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            &[form(1), int(which), num(v)],
        )
        .1
    };
    assert_eq!(set(&mut e, 0, 200.0), 1.0);
    assert_eq!(set(&mut e, 4, 300.9), 1.0);
    assert_eq!(set(&mut e, 11, 7.0), 1.0);
    assert_eq!(set(&mut e, 6, -45.7), 1.0);
    assert_eq!(set(&mut e, 12, 64.5), 1.0);
    assert_eq!(set(&mut e, 14, 2.0), 1.0);
    assert_eq!(set(&mut e, 15, 9000.0), 1.0);
    assert_eq!(e.mem.u8(data), 200);
    assert_eq!(
        e.mem.u8(data + 5),
        (300 & 0xff) as u8,
        "truncated, low byte"
    );
    assert_eq!(e.mem.u8(data + 0xa), 7);
    assert_eq!(e.mem.u32(data + 0x14) as i32, -45);
    assert_eq!(e.mem.f32(data + 0xc), 64.5);
    assert_eq!(e.mem.f32(data + 0x24), 2.0);
    assert_eq!(e.mem.f32(data + 0x20), 9000.0);
    assert_eq!(
        printed.borrow()[0],
        (
            b"SetInteriorLightingTraitNumeric %d >> %.2f".to_vec(),
            0,
            200.0
        )
    );
    assert_eq!(printed.borrow().len(), 7);

    for out in [16, -1] {
        assert_eq!(set(&mut e, out, 1.0), 0.0);
    }
    assert_eq!(printed.borrow().len(), 7);
    e.mem.set_u8(cell + 0x24, 0);
    assert_eq!(set(&mut e, 0, 1.0), 0.0);
    assert_eq!(e.mem.u8(data), 200, "an exterior: nothing written");
    assert_eq!(printed.borrow().len(), 7);
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    script_ref(&mut e, 1, weapon);
    assert_eq!(set(&mut e, 0, 1.0), 0.0);
    assert_eq!(printed.borrow().len(), 7);
}

/// SetEffectShaderTraitNumeric: the data word (+0x18 + 4 * trait) by the trait's kind: the
/// flags byte, a colour swapped from `0xRRGGBB`, a whole number, a float, or (61) the debris the
/// form id names; a form id of another form leaves it but answers 1. Not a shader or trait 77:
/// 0.
#[test]
fn effect_shader_traits_by_kind() {
    let mut e = engine(true);
    let shader = new_form(&mut e, 0x170, VTBL_EFFECT_SHADER, EFSH);
    let debris = new_form(&mut e, 0x24, VTBL_DEBRIS, DEBR);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    let forms = [(0x0001_0a01u32, debris), (0x0001_0a02, stat)];
    e.register_double(0x0048_39c0, move |_, a| {
        let found = forms.iter().find(|(id, _)| *id == a[0]).map_or(0, |f| f.1);
        found.into_ret()
    });
    script_ref(&mut e, 1, shader);
    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_EFFECT_SHADER_TRAIT_NUMERIC,
            &[form(1), int(which), num(v)],
        )
        .1
    };
    let word = |e: &Engine, which: u32| e.mem.u32(shader + 0x18 + 4 * which);

    assert_eq!(set(&mut e, 4, f64::from(0x0012_3456)), 1.0);
    assert_eq!(word(&e, 4), 0x0056_3412);
    assert_eq!(set(&mut e, 48, f64::from(0x00ff_0000)), 1.0);
    assert_eq!(word(&e, 48), 0x0000_00ff);
    assert_eq!(set(&mut e, 26, 5.9), 1.0);
    assert_eq!(word(&e, 26), 5);
    assert_eq!(set(&mut e, 5, 2.5), 1.0);
    assert_eq!(e.mem.f32(shader + 0x18 + 4 * 5), 2.5);
    assert_eq!(set(&mut e, 0, 300.0), 1.0);
    assert_eq!(e.mem.u8(shader + 0x18), (300 & 0xff) as u8);

    assert_eq!(set(&mut e, 61, f64::from(0x0001_0a01)), 1.0);
    assert_eq!(word(&e, 61), debris);
    assert_eq!(set(&mut e, 61, f64::from(0x0001_0a02)), 1.0);
    assert_eq!(word(&e, 61), debris, "not a debris: left");

    assert_eq!(set(&mut e, 77, 1.0), 0.0);
    script_ref(&mut e, 1, stat);
    assert_eq!(set(&mut e, 5, 9.0), 0.0);
    assert_eq!(e.mem.f32(shader + 0x18 + 4 * 5), 2.5);
}

/// Calls the condition eval of `opcode`: the result.
fn eval(e: &mut Engine, opcode: u32, this_obj: u32, arg1: u32) -> f64 {
    e.mem.set_f64(RESULT, -1.0);
    let at = nvse::table::eval_address(opcode);
    e.call(at, &[this_obj, arg1, 0, RESULT]);
    e.mem.f64(RESULT)
}

/// The page of the game's data at `at`, mapped if it is not yet.
fn map_page(e: &mut Engine, at: u32) {
    if !e.mem.is_mapped(at) {
        e.map(at & !0xfff, 0x1000);
    }
}

/// GetBaseScale: an NPC's height (+0x1F4) or a creature's base scale (+0x13C), 0 for another
/// form; without one the calling reference's `GetScale`, as a command and as a condition.
#[test]
fn base_scale_by_form_or_caller() {
    let mut e = engine(true);
    e.register_double(0x0056_7400, |_, _| 1.25f32.into_ret());
    let npc = new_form(&mut e, 0x20c, VTBL_STATIC, NPC);
    e.mem.set_f32(npc + 0x1f4, 1.5);
    let creature = new_form(&mut e, 0x160, VTBL_STATIC, CREA);
    e.mem.set_f32(creature + 0x13c, 0.5);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    let reference = new_form(&mut e, 0x100, VTBL_STATIC, REFR);
    for (index, f, scale) in [(1, npc, 1.5), (2, creature, 0.5), (3, stat, 0.0)] {
        script_ref(&mut e, index, f);
        assert_eq!(call(&mut e, GET_BASE_SCALE, &[form(index)]).1, scale);
        assert_eq!(eval(&mut e, GET_BASE_SCALE, reference, f), scale);
    }
    let mut words = line(&mut e, GET_BASE_SCALE, &[]);
    words[2] = reference;
    let record = nvse::table::record_of(&e, GET_BASE_SCALE);
    let execute = e.mem.u32(record + 0x18);
    e.call(execute, &words);
    assert_eq!(e.mem.f64(RESULT), 1.25);
    assert_eq!(eval(&mut e, GET_BASE_SCALE, reference, 0), 1.25);
    assert_eq!(eval(&mut e, GET_BASE_SCALE, 0, 0), 0.0);
}

/// GetQuestFailed: 1 for the quest flag 0x40 alone, as a command and as a condition.
#[test]
fn quest_failed_reads_the_flag() {
    let mut e = engine(true);
    let quest = new_form(&mut e, 0x6c, VTBL_STATIC, QUST);
    script_ref(&mut e, 1, quest);
    for (flags, failed) in [(0x01, 0.0), (0x41, 1.0), (0x40, 1.0), (0x02, 0.0)] {
        e.mem.set_u8(quest + 0x3c, flags);
        assert_eq!(call(&mut e, GET_QUEST_FAILED, &[form(1)]).1, failed);
        assert_eq!(eval(&mut e, GET_QUEST_FAILED, 0, quest), failed);
    }
    assert_eq!(eval(&mut e, GET_QUEST_FAILED, 0, 0), 0.0);
}

/// SetMessageIconPath and GetMessageIconPath: a biped model form's male or female message icon
/// (+0xA4, +0xB4) or a message icon form's own (whatever the sex), set through `SetTextureName` and
/// read back; a form with neither, or a biped one with a sex above 1: set answers 0 and writes
/// nothing, get assigns "".
#[test]
fn message_icon_paths_by_sex_and_class() {
    let mut e = engine(true);
    map_page(&mut e, 0x0101_1584);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    let message = new_form(&mut e, 0x40, VTBL_STATIC, STAT);
    let other = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    e.register_double(0x00ec_43fb, move |_, a| {
        let cast = match a[3] {
            nvse::commands::rtti::TES_BIPED_MODEL_FORM if a[0] == armor => armor + 0x70,
            BGS_MESSAGE_ICON if a[0] == message => message + 0x18,
            _ => 0,
        };
        cast.into_ret()
    });
    e.register_double(0x0048_9100, |e, a| {
        let text = e.mem.cstr(a[1]);
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, &text);
        e.mem.set_u32(a[0] + 4, buffer);
        Ret::default()
    });
    script_ref(&mut e, 1, armor);
    script_ref(&mut e, 2, message);
    script_ref(&mut e, 3, other);
    let get = |e: &mut Engine, args: &[Vec<u8>]| {
        let (_, id) = call(e, GET_MESSAGE_ICON_PATH, args);
        nvse::vars::string(e, id as u32)
    };
    let set = |e: &mut Engine, path: &[u8], args: &[Vec<u8>]| {
        let mut all = vec![s(path)];
        all.extend_from_slice(args);
        call(e, SET_MESSAGE_ICON_PATH, &all).1
    };

    assert_eq!(get(&mut e, &[form(1)]), Some(Vec::new()), "no name yet");
    assert_eq!(set(&mut e, b"male.dds", &[form(1)]), 1.0);
    assert_eq!(set(&mut e, b"female.dds", &[form(1), int(1)]), 1.0);
    let male = e.mem.u32(armor + 0x70 + 0xa4 + 8);
    assert_eq!(e.mem.cstr(male), b"male.dds");
    let female = e.mem.u32(armor + 0x70 + 0xb4 + 8);
    assert_eq!(e.mem.cstr(female), b"female.dds");
    assert_eq!(get(&mut e, &[form(1), int(0)]), Some(b"male.dds".to_vec()));
    assert_eq!(
        get(&mut e, &[form(1), int(1)]),
        Some(b"female.dds".to_vec())
    );

    assert_eq!(set(&mut e, b"past.dds", &[form(1), int(3)]), 0.0);
    assert_eq!(e.mem.u32(armor + 0x70 + 0xd4 + 8), 0);
    assert_eq!(get(&mut e, &[form(1), int(3)]), Some(Vec::new()));

    assert_eq!(set(&mut e, b"note.dds", &[form(2), int(3)]), 1.0);
    assert_eq!(get(&mut e, &[form(2)]), Some(b"note.dds".to_vec()));

    assert_eq!(set(&mut e, b"x.dds", &[form(3)]), 0.0);
    assert_eq!(get(&mut e, &[form(3)]), Some(Vec::new()));
}

/// The game heap's allocate stood in: blocks filled with 0xCC, their sizes kept.
fn heap(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
    let sizes = Rc::new(RefCell::new(Vec::new()));
    let kept = sizes.clone();
    e.register_double(0x00aa_3e40, move |e, a| {
        kept.borrow_mut().push(a[1]);
        let block = e.mem.alloc(a[1]);
        for i in 0..a[1] {
            e.mem.set_u8(block + i, 0xcc);
        }
        block.into_ret()
    });
    sizes
}

/// SetArmorAltTexture: an empty list takes the new swap in its head node, a swap of the index is
/// given the set, another index is appended in a new node; not a texture set, another model or not
/// an armor: 0.
#[test]
fn armor_alt_texture_sets_or_appends() {
    let mut e = engine(true);
    let sizes = heap(&mut e);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    let first = new_form(&mut e, 0xa0, VTBL_TEXTURE_SET, TXST);
    let second = new_form(&mut e, 0xa0, VTBL_TEXTURE_SET, TXST);
    script_ref(&mut e, 1, armor);
    script_ref(&mut e, 2, first);
    script_ref(&mut e, 3, second);
    let set = |e: &mut Engine, which: i32, index: i32, texture: u16| {
        let args = [form(1), int(which), int(index), form(texture)];
        call(e, SET_ARMOR_ALT_TEXTURE, &args).1
    };
    let head = armor + 0x7c + 0x18;

    assert_eq!(set(&mut e, 1, 0, 2), 1.0);
    let swap = e.mem.u32(head);
    assert_eq!((e.mem.u32(swap), e.mem.u32(swap + 4)), (first, 0));
    assert_eq!(e.mem.u8(swap + 8), 0, "the name emptied");
    assert_eq!(e.mem.u32(head + 4), 0);
    assert_eq!(*sizes.borrow(), [0x88]);

    assert_eq!(set(&mut e, 1, 0, 3), 1.0);
    assert_eq!(e.mem.u32(swap), second);
    assert_eq!(sizes.borrow().len(), 1);

    assert_eq!(set(&mut e, 1, 5, 2), 1.0);
    let added = items(&e, head);
    assert_eq!(added.len(), 2);
    assert_eq!(added[0], swap);
    assert_eq!((e.mem.u32(added[1]), e.mem.u32(added[1] + 4)), (first, 5));
    assert_eq!(*sizes.borrow(), [0x88, 0x88, 8]);

    assert_eq!(set(&mut e, 5, 0, 2), 0.0);
    assert_eq!(set(&mut e, 1, 0, 1), 0.0, "not a texture set");
    script_ref(&mut e, 1, first);
    assert_eq!(set(&mut e, 1, 0, 2), 0.0, "not an armor");
    assert_eq!(sizes.borrow().len(), 3);
}

/// ClearWeaponAltTexture: the weapon's own swaps (its list at +0x54): an index takes that swap
/// out, -1 empties the list; no such index or not a weapon: 0.
#[test]
fn weapon_alt_texture_clears_or_removes() {
    let mut e = engine(true);
    e.register_double(0x00aa_4060, |_, _| Ret::default());
    let weapon = new_form(&mut e, 0x388, VTBL_WEAPON, WEAP);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, armor);
    let (s0, s1) = (swap(&mut e, 0), swap(&mut e, 1));
    let next = e.mem.alloc(8);
    e.mem.set_u32(weapon + 0x54, s0);
    e.mem.set_u32(weapon + 0x58, next);
    e.mem.set_u32(next, s1);
    let clear = |e: &mut Engine, which: u16, index: i32| {
        call(e, CLEAR_WEAPON_ALT_TEXTURE, &[form(which), int(index)]).1
    };

    assert_eq!(clear(&mut e, 1, 7), 0.0);
    assert_eq!(clear(&mut e, 2, -1), 0.0);
    assert_eq!(clear(&mut e, 1, 0), 1.0);
    assert_eq!(items(&e, weapon + 0x54), [s1]);
    assert_eq!(clear(&mut e, 1, -1), 1.0);
    assert_eq!(items(&e, weapon + 0x54), [0]);
}

/// SetFactionFlags: the whole flags word (+0x34); not a faction: 0, nothing written.
#[test]
fn faction_flags_are_replaced() {
    let mut e = engine(true);
    let faction = new_form(&mut e, 0x4c, VTBL_FACTION, FACT);
    e.mem.set_u32(faction + 0x34, 0x103);
    script_ref(&mut e, 1, faction);
    assert_eq!(call(&mut e, SET_FACTION_FLAGS, &[form(1), int(4)]).1, 1.0);
    assert_eq!(e.mem.u32(faction + 0x34), 4);
    let stat = new_form(&mut e, 0x50, VTBL_STATIC, STAT);
    script_ref(&mut e, 2, stat);
    assert_eq!(call(&mut e, SET_FACTION_FLAGS, &[form(2), int(1)]).1, 0.0);
    assert_eq!(e.mem.u32(stat + 0x34), 0);
}

/// GetCameraShotTraitNumeric and SetCameraShotTraitNumeric: traits 0 to 2 whole numbers at +0x38,
/// +0x3C, +0x40, traits 3 to 8 floats from +0x48 (the flags at +0x44 left alone); trait 9 sets
/// nothing though the set answers 1, and gets 0; not a camera shot: 0.
#[test]
fn camera_shot_traits_by_kind() {
    let mut e = engine(true);
    let shot = new_form(&mut e, 0x78, VTBL_CAMERA_SHOT, CAMS);
    e.mem.set_u32(shot + 0x44, 0x15);
    script_ref(&mut e, 1, shot);
    let set = |e: &mut Engine, which: i32, v: f64| {
        let args = [form(1), int(which), num(v)];
        call(e, SET_CAMERA_SHOT_TRAIT_NUMERIC, &args).1
    };
    let get = |e: &mut Engine, which: i32| {
        call(e, GET_CAMERA_SHOT_TRAIT_NUMERIC, &[form(1), int(which)]).1
    };

    for (which, value) in [(0, 2.9), (1, 1.0), (2, -1.0)] {
        assert_eq!(set(&mut e, which, value), 1.0);
    }
    for which in 3..9 {
        assert_eq!(set(&mut e, which, f64::from(which) + 0.5), 1.0);
    }
    assert_eq!(
        [0x38, 0x3c, 0x40, 0x44].map(|at| e.mem.u32(shot + at)),
        [2, 1, u32::MAX, 0x15]
    );
    assert_eq!(e.mem.f32(shot + 0x48), 3.5);
    assert_eq!(e.mem.f32(shot + 0x5c), 8.5);
    assert_eq!([0, 1, 2].map(|which| get(&mut e, which)), [2.0, 1.0, -1.0]);
    assert_eq!(get(&mut e, 6), 6.5);
    assert_eq!(get(&mut e, 7), 7.5);

    assert_eq!(set(&mut e, 9, 1.0), 1.0);
    assert_eq!(e.mem.u32(shot + 0x60), 0);
    assert_eq!(get(&mut e, 9), 0.0);
    let stat = new_form(&mut e, 0x78, VTBL_STATIC, STAT);
    script_ref(&mut e, 1, stat);
    assert_eq!(set(&mut e, 6, 1.0), 0.0);
    assert_eq!(get(&mut e, 6), 0.0);
}

/// GetAvailablePerks: an array of the ids of the perks the player (level 10) can take, in the
/// data handler's order: playable, a minimum level from 1 to the player's, a rank left, not a
/// trait, its conditions of function 0x46 holding and its condition list holding.
#[test]
fn available_perks_are_the_ones_the_player_can_take() {
    let mut e = engine(true);
    map_page(&mut e, 0x011c_3f2c);
    map_page(&mut e, 0x011d_ea3c);
    // The exe's `toupper`, which the array's keys are compared through.
    e.register(0x00ec_a7f4, |_, a| {
        u32::from((a[0] as u8).to_ascii_uppercase()).into_ret()
    });
    const LEVEL: u32 = 0x0fff_0030;
    const RANK: u32 = 0x0fff_0034;
    e.register(LEVEL, |_, _| 10u32.into_ret());
    e.register(RANK, |e, a| e.mem.u32(a[1] + 0x4c).into_ret());
    let player = e.mem.alloc(0x100);
    let actor_vtable = e.mem.alloc(0x500);
    e.mem.set_u32(actor_vtable + 0x4a0, RANK);
    e.mem.set_u32(player, actor_vtable);
    let owner_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(owner_vtable + 0x28, LEVEL);
    e.mem.set_u32(player + 0xa4, owner_vtable);
    e.mem.set_u32(0x011d_ea3c, player);
    e.register_double(0x0068_1600, move |e, a| {
        assert_eq!((a[1], a[2]), (player, 0));
        e.mem.u32(a[0] + 0xc).into_ret()
    });
    e.register_double(0x0068_0c60, move |e, a| {
        assert_eq!((a[1], a[2], a[4]), (player, 0, 0));
        u32::from(e.mem.u32(a[0] - 0x40 + 0xc) != 0x108).into_ret()
    });

    // (id, trait, minimum level, ranks, playable, the player's rank, a condition (function, holds))
    let perks = [
        (0x101, 0, 10, 2, 1, 1, None),
        (0x102, 0, 2, 1, 0, 0, None),
        (0x103, 0, 0, 1, 1, 0, None),
        (0x104, 0, 11, 1, 1, 0, None),
        (0x105, 0, 2, 1, 1, 1, None),
        (0x106, 1, 2, 1, 1, 0, None),
        (0x107, 0, 2, 1, 1, 0, Some((0x46, 0))),
        (0x108, 0, 2, 1, 1, 0, None),
        (0x109, 0, 2, 1, 1, 0, Some((0x47, 0))),
        (0x10a, 0, 2, 1, 1, 0, Some((0x46, 1))),
    ];
    let handler = e.mem.alloc(0x200);
    e.mem.set_u32(0x011c_3f2c, handler);
    let mut node = handler + 0x178;
    for (i, (id, is_trait, level, ranks, playable, rank, condition)) in
        perks.into_iter().enumerate()
    {
        let perk = e.mem.alloc(0x50);
        e.mem.set_u32(perk + 0xc, id);
        for (at, byte) in [is_trait, level, ranks, playable].into_iter().enumerate() {
            e.mem.set_u8(perk + 0x38 + at as u32, byte);
        }
        e.mem.set_u32(perk + 0x4c, rank);
        if let Some((function, holds)) = condition {
            let item = e.mem.alloc(0x1c);
            e.mem.set_u32(item + 8, function);
            e.mem.set_u32(item + 0xc, holds);
            e.mem.set_u32(perk + 0x40, item);
        }
        if i != 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, perk);
    }

    let (_, id) = call(&mut e, GET_AVAILABLE_PERKS, &[]);
    let array = id as u32;
    assert_eq!(nvse::vars::array(&e, array).map(|a| a.len()), Some(3));
    let ids = [0.0, 1.0, 2.0].map(|i| {
        let key = nvse::vars::Key::Number(i);
        nvse::vars::get_element(&mut e, array, &key).unwrap().data
    });
    assert_eq!(ids, [0x101, 0x109, 0x10a].map(nvse::vars::Data::Form));
}
