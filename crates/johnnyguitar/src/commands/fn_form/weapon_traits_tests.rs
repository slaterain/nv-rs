//! Tests of `fn_form::weapon_traits`'s commands, called through their records, on forms built in
//! the test's memory (their class's vtable first, their type byte at +4, the offsets of
//! `TESObjectWEAP` and `TESObjectARMO` from the game's layout).

use super::super::VTBL_STATIC;
use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

const WEAP: u8 = 0x28;
const ARMO: u8 = 0x18;
const STAT: u8 = 0x20;
const TXST: u8 = 0x07;

/// A form of `size` bytes with the class's vtable and the type byte.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    f
}

fn new_weapon(e: &mut Engine) -> u32 {
    new_form(e, 0x388, VTBL_WEAPON, WEAP)
}

/// A form with an id, as a texture set or a static the commands answer.
fn with_id(e: &mut Engine, vtable: u32, kind: u8, id: u32) -> u32 {
    let f = new_form(e, 0x40, vtable, kind);
    e.mem.set_u32(f + 0xc, id);
    f
}

fn double_at(e: &Engine, list: u32) -> f64 {
    f64::from_bits(u64::from(e.mem.u32(list)) | (u64::from(e.mem.u32(list + 4)) << 32))
}

fn decode_float(e: &Engine, list: u32) -> String {
    double_at(e, list).to_string()
}

fn decode_trait(e: &Engine, list: u32) -> String {
    format!("{} {}", e.mem.u32(list), double_at(e, list + 4))
}

fn decode_text(e: &Engine, list: u32) -> String {
    String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(list))).into_owned()
}

/// Console mode on, each print recorded as its format and the decoded words.
fn console(e: &mut Engine, decode: fn(&Engine, u32) -> String) -> Rc<RefCell<Vec<String>>> {
    let console = e.mem.alloc(0x10);
    e.register_double(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let format = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
        p.borrow_mut()
            .push(format!("{format} | {}", decode(e, a[2])));
        Ret::default()
    });
    printed
}

/// A call with the calling reference `this`: the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let record = nvse::table::record_of(e, opcode);
    let execute = e.mem.u32(record + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn weapon_traits_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_CALCULATED_WEAPON_DPS, "GetCalculatedWeaponDPS"),
        (GET_WEAPON_1ST_PERSON_MODEL, "GetWeapon1stPersonModel"),
        (GET_WEAPON_VATS_TRAIT_NUMERIC, "GetWeaponVATSTraitNumeric"),
        (SET_WEAPON_VATS_TRAIT_NUMERIC, "SetWeaponVATSTraitNumeric"),
        (GET_WEAPON_WORLD_MODEL_PATH, "GetWeaponWorldModelPath"),
        (GET_ARMOR_ALT_TEXTURES, "GetArmorAltTextures"),
        (GET_WEAPON_ALT_TEXTURES, "GetWeaponAltTextures"),
        (REMOVE_SCOPE_MODEL_PATH, "RemoveScopeModelPath"),
        (SET_WEAPON_ALT_TEXTURE, "SetWeaponAltTexture"),
        (GET_ALT_TEXTURES_EX, "GetAltTexturesEx"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// GetWeaponVATSTraitNumeric and SetWeaponVATSTraitNumeric: traits 1 to 3 are the floats at
/// +0x374, +0x378, +0x37C, 4 and 5 the bytes at +0x380, +0x381 (set to 1 for a value above 0, else
/// 0); the getter echoes `%d >> %f` also for another trait (0), the setter answers 0 for another
/// trait; not a weapon: 0, no echo.
#[test]
fn weapon_traits_vats_numeric_round_trips() {
    let mut e = engine(true);
    let printed = console(&mut e, decode_trait);
    let weapon = new_weapon(&mut e);
    script_ref(&mut e, 1, weapon);
    let get = |e: &mut Engine, which: i32| {
        call(e, GET_WEAPON_VATS_TRAIT_NUMERIC, &[form_arg(1), int(which)]).1
    };
    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_WEAPON_VATS_TRAIT_NUMERIC,
            &[form_arg(1), int(which), num(v)],
        )
        .1
    };
    assert_eq!(set(&mut e, 1, 1.5), 1.0);
    assert_eq!(set(&mut e, 2, 2.5), 1.0);
    assert_eq!(set(&mut e, 3, 30.0), 1.0);
    assert_eq!(set(&mut e, 4, 0.5), 1.0);
    assert_eq!(set(&mut e, 5, -3.0), 1.0);
    assert_eq!(e.mem.f32(weapon + 0x374), 1.5);
    assert_eq!(e.mem.f32(weapon + 0x378), 2.5);
    assert_eq!(e.mem.f32(weapon + 0x37c), 30.0);
    assert_eq!(e.mem.u8(weapon + 0x380), 1);
    assert_eq!(e.mem.u8(weapon + 0x381), 0);
    assert_eq!(set(&mut e, 6, 1.0), 0.0);
    assert_eq!(set(&mut e, 0, 1.0), 0.0);

    assert_eq!(get(&mut e, 1), 1.5);
    assert_eq!(get(&mut e, 2), 2.5);
    assert_eq!(get(&mut e, 3), 30.0);
    assert_eq!(get(&mut e, 4), 1.0);
    assert_eq!(get(&mut e, 5), 0.0);
    assert_eq!(get(&mut e, 6), 0.0);
    assert_eq!(
        printed.borrow().as_slice(),
        [
            "GetWeaponVATSTraitNumeric %d >> %f | 1 1.5",
            "GetWeaponVATSTraitNumeric %d >> %f | 2 2.5",
            "GetWeaponVATSTraitNumeric %d >> %f | 3 30",
            "GetWeaponVATSTraitNumeric %d >> %f | 4 1",
            "GetWeaponVATSTraitNumeric %d >> %f | 5 0",
            "GetWeaponVATSTraitNumeric %d >> %f | 6 0",
        ]
    );

    let armor = with_id(&mut e, VTBL_ARMOR, ARMO, 0x1000);
    script_ref(&mut e, 2, armor);
    assert_eq!(
        call(
            &mut e,
            GET_WEAPON_VATS_TRAIT_NUMERIC,
            &[form_arg(2), int(1)]
        )
        .1,
        0.0
    );
    assert_eq!(
        call(
            &mut e,
            SET_WEAPON_VATS_TRAIT_NUMERIC,
            &[form_arg(2), int(1), num(9.0)]
        )
        .1,
        0.0
    );
    assert_eq!(printed.borrow().len(), 6);
}

/// GetWeapon1stPersonModel: the form id of the static of type 0 (+0x250) or 1 to 7 (the array at
/// +0x254 in `SetWeapon1stPersonModel`'s order: mod 1, 2, 12, 3, 13, 23, 123), in the result's low
/// word; 0 for no static. A type above 7 (or negative) or not a weapon leaves the result.
#[test]
fn weapon_traits_first_person_model_reads_the_types() {
    let mut e = engine(true);
    let weapon = new_weapon(&mut e);
    script_ref(&mut e, 1, weapon);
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
        let id = 0x0001_0000 + kind as u32;
        let stat = with_id(&mut e, VTBL_STATIC, STAT, id);
        e.mem.set_u32(weapon + field, stat);
        let (_, r) = call(
            &mut e,
            GET_WEAPON_1ST_PERSON_MODEL,
            &[form_arg(1), int(kind)],
        );
        assert_eq!(r.to_bits() as u32, id, "type {kind}");
    }
    e.mem.set_u32(weapon + 0x260, 0);
    let (_, r) = call(&mut e, GET_WEAPON_1ST_PERSON_MODEL, &[form_arg(1), int(3)]);
    assert_eq!(r.to_bits(), 0, "no static");

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    for args in [
        vec![form_arg(1), int(8)],
        vec![form_arg(1), int(-1)],
        vec![form_arg(2), int(0)],
    ] {
        let (_, r) = call(&mut e, GET_WEAPON_1ST_PERSON_MODEL, &args);
        assert_eq!(r.to_bits(), 0, "left as the call found it");
    }
}

/// GetWeaponWorldModelPath: the world model's (+0x200) path (its string's text pointer at +4) as
/// the string result, echoed `%s`; a model without a path answers "". Not a weapon: nothing
/// assigned, the result 0.
#[test]
fn weapon_traits_world_model_path_is_the_models_text() {
    let mut e = engine(true);
    let printed = console(&mut e, decode_text);
    let weapon = new_weapon(&mut e);
    script_ref(&mut e, 1, weapon);
    let path = b"Weapons\\2HandRifle\\Varmint.nif";
    let text = e.mem.alloc(path.len() as u32 + 1);
    e.mem.write(text, path);
    e.mem.set_u32(weapon + 0x204, text);
    let (_, r) = call(&mut e, GET_WEAPON_WORLD_MODEL_PATH, &[form_arg(1)]);
    assert_eq!(nvse::vars::string(&e, r as u32).unwrap(), path);

    e.mem.set_u32(weapon + 0x204, 0);
    let (_, r) = call(&mut e, GET_WEAPON_WORLD_MODEL_PATH, &[form_arg(1)]);
    assert_eq!(nvse::vars::string(&e, r as u32).unwrap(), b"");
    assert_eq!(
        printed.borrow().as_slice(),
        [
            "GetWeaponWorldModelPath >> %s | Weapons\\2HandRifle\\Varmint.nif",
            "GetWeaponWorldModelPath >> %s | ",
        ]
    );

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    let (_, r) = call(&mut e, GET_WEAPON_WORLD_MODEL_PATH, &[form_arg(2)]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 2);
}

/// RemoveScopeModelPath: the scope model's (+0x1E8) `SetModel` (vtable +0x18) with "" when the
/// weapon has a scope (flags 1 bit 2); the result 1. Without a scope or not a weapon: 0, nothing
/// set.
#[test]
fn weapon_traits_remove_scope_model_path_sets_an_empty_model() {
    let mut e = engine(true);
    let weapon = new_weapon(&mut e);
    let model_vtable = e.mem.alloc(0x20);
    const SET_MODEL_STAND_IN: u32 = 0x0fff_0020;
    e.mem.set_u32(model_vtable + 0x18, SET_MODEL_STAND_IN);
    e.mem.set_u32(weapon + 0x1e8, model_vtable);
    let set = Rc::new(RefCell::new(Vec::new()));
    let s = set.clone();
    e.register_double(SET_MODEL_STAND_IN, move |e, a| {
        s.borrow_mut().push((a[0], e.mem.cstr(a[1])));
        Ret::default()
    });
    script_ref(&mut e, 1, weapon);
    assert_eq!(call(&mut e, REMOVE_SCOPE_MODEL_PATH, &[form_arg(1)]).1, 0.0);
    assert!(set.borrow().is_empty());

    e.mem.set_u8(weapon + 0x100, 4);
    assert_eq!(call(&mut e, REMOVE_SCOPE_MODEL_PATH, &[form_arg(1)]).1, 1.0);
    assert_eq!(*set.borrow(), [(weapon + 0x1e8, Vec::new())]);

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    assert_eq!(call(&mut e, REMOVE_SCOPE_MODEL_PATH, &[form_arg(2)]).1, 0.0);
    assert_eq!(set.borrow().len(), 1);
}

/// A texture swap of `index` with the texture set `set` (0 for none).
fn swap(e: &mut Engine, index: u32, set: u32) -> u32 {
    let s = e.mem.alloc(0x88);
    e.mem.set_u32(s, set);
    e.mem.set_u32(s + 4, index);
    s
}

/// A list whose head node (at `head`) and further nodes hold `items`.
fn list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// The array's elements as (key, form id).
fn contents(e: &mut Engine, array: u32) -> Vec<(f64, u32)> {
    let keys = nvse::vars::array(e, array).unwrap().keys();
    keys.into_iter()
        .map(|key| {
            let Key::Number(n) = key else {
                panic!("a numeric key")
            };
            let element = nvse::vars::get_element(e, array, &Key::Number(n)).unwrap();
            let nvse::vars::Data::Form(id) = element.data else {
                panic!("a form")
            };
            (n, id)
        })
        .collect()
}

/// GetWeaponAltTextures, GetArmorAltTextures and GetAltTexturesEx: the texture sets of the model's
/// swaps (a swap without one is left out), as an array in list order, or for Ex a map of swap
/// index to set; an armor's model is 1 to 4 (male, female biped; male, female world). A wrong form
/// or model still answers an (empty) array.
#[test]
fn weapon_traits_alt_textures_list_the_swaps() {
    let mut e = engine(true);
    let (set_a, set_b) = (
        with_id(&mut e, VTBL_TEXTURE_SET, TXST, 0x0002_0001),
        with_id(&mut e, VTBL_TEXTURE_SET, TXST, 0x0002_0002),
    );
    let weapon = new_weapon(&mut e);
    let swaps = [
        swap(&mut e, 3, set_a),
        swap(&mut e, 5, 0),
        swap(&mut e, 7, set_b),
    ];
    list(&mut e, weapon + 0x3c + 0x18, &swaps);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    let world_swap = swap(&mut e, 1, set_a);
    list(&mut e, armor + 0x70 + 0x4c + 0x18, &[world_swap]);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, armor);

    let (_, array) = call(&mut e, GET_WEAPON_ALT_TEXTURES, &[form_arg(1)]);
    assert_eq!(
        contents(&mut e, array as u32),
        [(0.0, 0x0002_0001), (1.0, 0x0002_0002)]
    );
    let (_, array) = call(&mut e, GET_WEAPON_ALT_TEXTURES, &[form_arg(2)]);
    assert!(contents(&mut e, array as u32).is_empty());

    let (_, array) = call(&mut e, GET_ARMOR_ALT_TEXTURES, &[form_arg(2), int(3)]);
    assert_eq!(contents(&mut e, array as u32), [(0.0, 0x0002_0001)]);
    for args in [vec![form_arg(2), int(1)], vec![form_arg(1), int(3)]] {
        let (_, array) = call(&mut e, GET_ARMOR_ALT_TEXTURES, &args);
        assert!(contents(&mut e, array as u32).is_empty());
    }
    let (_, result) = call(&mut e, GET_ARMOR_ALT_TEXTURES, &[form_arg(2), int(5)]);
    assert_eq!(result, 0.0, "no array for a model that is not there");

    let (_, array) = call(&mut e, GET_ALT_TEXTURES_EX, &[form_arg(1)]);
    assert_eq!(
        contents(&mut e, array as u32),
        [(3.0, 0x0002_0001), (7.0, 0x0002_0002)]
    );
    let (_, array) = call(&mut e, GET_ALT_TEXTURES_EX, &[form_arg(2), int(3)]);
    assert_eq!(contents(&mut e, array as u32), [(1.0, 0x0002_0001)]);
    let (_, result) = call(&mut e, GET_ALT_TEXTURES_EX, &[form_arg(2), int(9)]);
    assert_eq!(result, 0.0, "no array for a model that is not there");
    let other = with_id(&mut e, VTBL_STATIC, STAT, 0x3000);
    script_ref(&mut e, 3, other);
    let (_, array) = call(&mut e, GET_ALT_TEXTURES_EX, &[form_arg(3), int(1)]);
    assert!(array >= 1.0);
    assert!(contents(&mut e, array as u32).is_empty());
}

/// SetWeaponAltTexture: a swap of the index takes the texture set; with none, a new swap (the
/// index, the set, an empty name) is appended: into the head node while it is empty, else in a
/// new node at the end (two game allocations: the swap's 0x88 bytes and the node's 8). The result
/// 1; not a weapon, a non-texture-set or no set: 0, nothing allocated.
#[test]
fn weapon_traits_set_alt_texture_replaces_or_appends() {
    let mut e = engine(true);
    let sizes = Rc::new(RefCell::new(Vec::new()));
    let s = sizes.clone();
    e.register_double(0x00aa_3e40, move |e, a| {
        assert_eq!(a[0], engine_core::units::platform::MEMORY_MANAGER);
        s.borrow_mut().push(a[1]);
        e.mem.alloc(a[1]).into_ret()
    });
    let (set_a, set_b) = (
        with_id(&mut e, VTBL_TEXTURE_SET, TXST, 0x0002_0001),
        with_id(&mut e, VTBL_TEXTURE_SET, TXST, 0x0002_0002),
    );
    let weapon = new_weapon(&mut e);
    script_ref(&mut e, 1, weapon);
    script_ref(&mut e, 2, set_a);
    script_ref(&mut e, 3, set_b);
    let set = |e: &mut Engine, index: i32, txst: u16| {
        call(
            e,
            SET_WEAPON_ALT_TEXTURE,
            &[form_arg(1), int(index), form_arg(txst)],
        )
        .1
    };
    let head = weapon + 0x3c + 0x18;

    assert_eq!(set(&mut e, 5, 2), 1.0);
    let first = e.mem.u32(head);
    assert_eq!(e.mem.u32(first), set_a);
    assert_eq!(e.mem.u32(first + 4), 5);
    assert_eq!(e.mem.u8(first + 8), 0);
    assert_eq!(e.mem.u32(head + 4), 0);
    assert_eq!(*sizes.borrow(), [0x88]);

    assert_eq!(set(&mut e, 6, 3), 1.0);
    let node = e.mem.u32(head + 4);
    let second = e.mem.u32(node);
    assert_eq!((e.mem.u32(second), e.mem.u32(second + 4)), (set_b, 6));
    assert_eq!(e.mem.u32(node + 4), 0);
    assert_eq!(*sizes.borrow(), [0x88, 0x88, 8]);

    assert_eq!(set(&mut e, 5, 3), 1.0);
    assert_eq!(e.mem.u32(first), set_b, "the swap of that index is reused");
    assert_eq!(sizes.borrow().len(), 3);

    let stat = with_id(&mut e, VTBL_STATIC, STAT, 0x3000);
    script_ref(&mut e, 4, stat);
    assert_eq!(set(&mut e, 9, 4), 0.0);
    assert_eq!(
        call(&mut e, SET_WEAPON_ALT_TEXTURE, &[form_arg(1), int(9)],).1,
        0.0
    );
    assert_eq!(
        call(
            &mut e,
            SET_WEAPON_ALT_TEXTURE,
            &[form_arg(4), int(9), form_arg(2)],
        )
        .1,
        0.0
    );
    assert_eq!(sizes.borrow().len(), 3);
}

/// GetCalculatedWeaponDPS: the game's figure (`00645380`, here a stand-in that records its
/// words) for the player's avOwner (+0xA4) with the weapon of the argument at full condition, its
/// weapon entry taken out of the player's process while it runs and put back after; the ammo is
/// the loaded one when the process's weapon entry is this weapon, else the weapon's own (the first
/// of a form list). A calling reference's weapon base is worked at its health. The result is the
/// figure, echoed `%f`; not a weapon: 0, the formula not called.
#[test]
fn weapon_traits_dps_calls_the_formula_for_the_player() {
    let mut e = engine(true);
    let printed = console(&mut e, decode_float);
    const THE_PLAYER: u32 = 0x011d_ea3c;
    if !e.mem.is_mapped(THE_PLAYER) {
        e.map(THE_PLAYER & !0xfff, 0x1000);
    }
    let player = e.mem.alloc(0x200);
    let process = e.mem.alloc(0x200);
    e.mem.set_u32(THE_PLAYER, player);
    e.mem.set_u32(player + 0x68, process);
    let weapon = new_weapon(&mut e);
    let own_ammo = new_form(&mut e, 0x40, 0, 0x29);
    let loaded_ammo = new_form(&mut e, 0x40, 0, 0x29);
    let listed_ammo = new_form(&mut e, 0x40, 0, 0x29);
    e.mem.set_u32(weapon + 0xa8, own_ammo);
    let weapon_entry = e.mem.alloc(0xc);
    e.mem.set_u32(weapon_entry + 8, weapon);
    let ammo_entry = e.mem.alloc(0xc);
    e.mem.set_u32(ammo_entry + 8, loaded_ammo);
    e.mem.set_u32(process + 0x114, weapon_entry);
    e.mem.set_u32(process + 0x118, ammo_entry);

    let seen = Rc::new(RefCell::new(Vec::new()));
    let s = seen.clone();
    e.register_double(0x0064_5380, move |e, a| {
        s.borrow_mut()
            .push((a.to_vec(), e.mem.u32(process + 0x114)));
        12.5f32.into_ret()
    });
    e.register_double(0x0056_8ad0, |_, _| 0.5f32.into_ret());
    script_ref(&mut e, 1, weapon);
    let words = |ammo: u32, condition: f32, info: u32| {
        vec![
            player + 0xa4,
            weapon,
            condition.to_bits(),
            1,
            info,
            0,
            0,
            u32::MAX,
            0,
            0,
            0,
            0,
            ammo,
        ]
    };

    assert_eq!(
        call(&mut e, GET_CALCULATED_WEAPON_DPS, &[form_arg(1)]).1,
        12.5
    );
    assert_eq!(
        seen.borrow()[0],
        (words(loaded_ammo, 1.0, weapon_entry), 0),
        "the loaded ammo, the weapon entry out during the call"
    );
    assert_eq!(e.mem.u32(process + 0x114), weapon_entry);

    let other_entry = e.mem.alloc(0xc);
    e.mem.set_u32(process + 0x114, other_entry);
    call(&mut e, GET_CALCULATED_WEAPON_DPS, &[form_arg(1)]);
    assert_eq!(seen.borrow()[1], (words(own_ammo, 1.0, other_entry), 0));

    let list_form = new_form(&mut e, 0x40, 0, 0x55);
    e.mem.set_u32(list_form + 0x18, listed_ammo);
    e.mem.set_u32(weapon + 0xa8, list_form);
    call(&mut e, GET_CALCULATED_WEAPON_DPS, &[form_arg(1)]);
    assert_eq!(seen.borrow()[2], (words(listed_ammo, 1.0, other_entry), 0));

    let reference = new_form(&mut e, 0x60, 0, 0x3a);
    e.mem.set_u32(reference + 0x20, weapon);
    assert_eq!(
        call_on(&mut e, GET_CALCULATED_WEAPON_DPS, reference, &[]),
        12.5
    );
    assert_eq!(seen.borrow()[3], (words(listed_ammo, 0.5, other_entry), 0));

    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    assert_eq!(
        call(&mut e, GET_CALCULATED_WEAPON_DPS, &[form_arg(2)]).1,
        0.0
    );
    e.mem.set_u32(reference + 0x20, armor);
    assert_eq!(
        call_on(&mut e, GET_CALCULATED_WEAPON_DPS, reference, &[]),
        0.0
    );
    assert_eq!(call(&mut e, GET_CALCULATED_WEAPON_DPS, &[]).1, 0.0);
    assert_eq!(seen.borrow().len(), 4);
    assert_eq!(printed.borrow().len(), 4);
    assert_eq!(printed.borrow()[0], "GetCalculatedWeaponDPS >> %f | 12.5");
}
