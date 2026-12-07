//! Tests of `fn_form`'s commands, called through their records, on forms built in the test's
//! memory (their class's vtable first, their type byte at +4).

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Script reference `index` (from 1) is `form`: the reference list at the script's `+0x44`, each
/// entry's form at `+8` (as `nvse::args` reads an `r` argument).
fn script_ref(e: &mut Engine, index: u16, form: u32) {
    let i = u32::from(index);
    let ref_var = 0x0300_a000 + i * 0x10;
    e.mem.set_u32(ref_var + 8, form);
    e.mem.set_u32(ref_var + 0xc, 0);
    let mut node = SCRIPT + 0x44;
    for at in 1..i {
        let next = e.mem.u32(node + 4);
        node = if next == 0 {
            let made = 0x0300_b000 + (at + 1) * 8;
            e.mem.set_u32(node + 4, made);
            made
        } else {
            next
        };
    }
    e.mem.set_u32(node, ref_var);
}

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
