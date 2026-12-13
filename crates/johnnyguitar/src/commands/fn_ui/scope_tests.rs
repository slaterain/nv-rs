//! Tests of `fn_ui::scope`'s commands, called through their records, with the game's interface,
//! file finder and `TESModel` functions stood in.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int, line, s, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(name(SET_WEAPON_SCOPE_UI_MODEL), "SetWeaponScopeUIModel");
    assert_eq!(
        name(TOGGLE_WEAPON_SCOPE_UI_MODEL),
        "ToggleWeaponScopeUIModel"
    );
    assert_eq!(name(CLEAR_WEAPON_SCOPE_UI_MODEL), "ClearWeaponScopeUIModel");
}

/// What the stand-ins were called with, in order.
#[derive(Debug, PartialEq)]
enum Called {
    Exist(u32, Vec<u8>, u32, u32, u32),
    Construct(u32),
    SetModel(u32, Vec<u8>),
    Init(u32),
    Visible(u32),
    Clear,
    Destruct(u32),
}

/// The stand-in `SetModel` a constructed model's vtable names.
const SET_MODEL_STAND_IN: u32 = 0x0fff_0040;

/// An engine with the stand-ins registered, each logging its call; the file finder (at
/// `finder`, 0 for none) finds the paths `found` names. The constructor gives the model a vtable
/// whose `SetModel` is the stand-in.
fn scope_engine(
    finder: u32,
    found: &'static [&'static [u8]],
) -> (Engine, Rc<RefCell<Vec<Called>>>) {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(FILE_FINDER & !0xfff) {
        e.map(FILE_FINDER & !0xfff, 0x1000);
    }
    e.mem.set_u32(FILE_FINDER, finder);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(FILE_FINDER_EXIST, move |e, a| {
        let name = e.mem.cstr(a[1]);
        let hit = found.contains(&name.as_slice());
        log.borrow_mut()
            .push(Called::Exist(a[0], name, a[2], a[3], a[4]));
        u32::from(hit).into_ret()
    });
    let model_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(model_vtable + SET_MODEL, SET_MODEL_STAND_IN);
    let log = calls.clone();
    e.register_double(MODEL_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], model_vtable);
        log.borrow_mut().push(Called::Construct(a[0]));
        a[0].into_ret()
    });
    let log = calls.clone();
    e.register_double(SET_MODEL_STAND_IN, move |e, a| {
        log.borrow_mut()
            .push(Called::SetModel(a[0], e.mem.cstr(a[1])));
        Ret::default()
    });
    let log = calls.clone();
    e.register_double(INIT_GUN_SCOPE, move |_, a| {
        log.borrow_mut().push(Called::Init(a[0]));
        Ret::default()
    });
    let log = calls.clone();
    e.register_double(SET_GUN_SCOPE_VISIBLE, move |_, a| {
        log.borrow_mut().push(Called::Visible(a[0]));
        Ret::default()
    });
    let log = calls.clone();
    e.register_double(CLEAR_GUN_SCOPE, move |_, _| {
        log.borrow_mut().push(Called::Clear);
        Ret::default()
    });
    let log = calls.clone();
    e.register_double(MODEL_DESTRUCT, move |_, a| {
        log.borrow_mut().push(Called::Destruct(a[0]));
        Ret::default()
    });
    (e, calls)
}

/// A vtable whose `IsBoundObject` (`nvse::vtable::IS_BOUND_OBJECT`) answers true, as the reader
/// asks of an object argument.
fn bound_class(e: &mut Engine) -> u32 {
    let vtable = class(e, false, false);
    e.mem
        .set_u32(vtable + nvse::vtable::IS_BOUND_OBJECT, TRUE_FN);
    vtable
}

/// Calls `opcode` with the result at `before`: the result after.
fn result_from(e: &mut Engine, before: f64, opcode: u32, args: &[Vec<u8>]) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, before);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// SetWeaponScopeUIModel with a weapon: its scope model (+0x1E8) given to `InitGunScope`, the
/// path not looked up, the result left alone.
#[test]
fn a_weapons_scope_model_is_the_scope() {
    let (mut e, calls) = scope_engine(0x0fff_1000, &[b"scope.nif"]);
    let other = bound_class(&mut e);
    let weapon = form(&mut e, other, WEAPON_TYPE_ID, 0x0010_0001);
    refs(&mut e, &[weapon]);
    let result = result_from(
        &mut e,
        7.0,
        SET_WEAPON_SCOPE_UI_MODEL,
        &[s(b"scope.nif"), r(1)],
    );
    assert_eq!(result, 7.0);
    assert_eq!(*calls.borrow(), [Called::Init(weapon + WEAPON_SCOPE)]);
}

/// SetWeaponScopeUIModel with a path the finder finds as a mesh (no form, or one that is not a
/// weapon): a stack model made, given the path, given to `InitGunScope` and destroyed, in that
/// order; the result 1.
#[test]
fn a_found_mesh_is_the_scope() {
    let (mut e, calls) = scope_engine(0x0fff_1000, &[b"Scopes\\Mine.nif"]);
    let other = bound_class(&mut e);
    let armor = form(&mut e, other, 0x18, 0x0010_0002);
    refs(&mut e, &[armor]);
    for args in [
        vec![s(b"Scopes\\Mine.nif")],
        vec![s(b"Scopes\\Mine.nif"), r(1)],
    ] {
        calls.borrow_mut().clear();
        let result = result_from(&mut e, 7.0, SET_WEAPON_SCOPE_UI_MODEL, &args);
        assert_eq!(result, 1.0);
        let calls = calls.borrow();
        let Called::Construct(model) = calls[1] else {
            panic!("{calls:?}");
        };
        assert_eq!(
            *calls,
            [
                Called::Exist(
                    0x0fff_1000,
                    b"Scopes\\Mine.nif".to_vec(),
                    0,
                    SKIP_NONE,
                    ARCHIVE_TYPE_MESHES
                ),
                Called::Construct(model),
                Called::SetModel(model, b"Scopes\\Mine.nif".to_vec()),
                Called::Init(model),
                Called::Destruct(model),
            ]
        );
    }
}

/// SetWeaponScopeUIModel without a weapon: an empty path asks the finder nothing, a path it does
/// not find makes no model, and with no finder nothing is asked; each leaves the result alone.
#[test]
fn no_weapon_and_no_mesh_sets_nothing() {
    let (mut e, calls) = scope_engine(0x0fff_1000, &[b"found.nif"]);
    let result = result_from(&mut e, 7.0, SET_WEAPON_SCOPE_UI_MODEL, &[s(b"")]);
    assert_eq!(result, 7.0);
    assert!(calls.borrow().is_empty());
    let result = result_from(&mut e, 7.0, SET_WEAPON_SCOPE_UI_MODEL, &[s(b"missing.nif")]);
    assert_eq!(result, 7.0);
    assert_eq!(
        *calls.borrow(),
        [Called::Exist(
            0x0fff_1000,
            b"missing.nif".to_vec(),
            0,
            SKIP_NONE,
            ARCHIVE_TYPE_MESHES
        )]
    );
    let (mut e, calls) = scope_engine(0, &[b"found.nif"]);
    let result = result_from(&mut e, 7.0, SET_WEAPON_SCOPE_UI_MODEL, &[s(b"found.nif")]);
    assert_eq!(result, 7.0);
    assert!(calls.borrow().is_empty());
}

/// ToggleWeaponScopeUIModel: `SetGunScopeVisible` with 1 for any value but 0 and 0 for 0; the
/// result 1.
#[test]
fn the_scope_is_shown_or_hidden() {
    let (mut e, calls) = scope_engine(0, &[]);
    for value in [1, 5, -1, 0] {
        let (ok, result) = call(&mut e, TOGGLE_WEAPON_SCOPE_UI_MODEL, &[int(value)]);
        assert_eq!((ok, result), (1, 1.0), "{value}");
    }
    assert_eq!(
        *calls.borrow(),
        [
            Called::Visible(1),
            Called::Visible(1),
            Called::Visible(1),
            Called::Visible(0)
        ]
    );
}

/// ClearWeaponScopeUIModel: the scope hidden, then cleared; the result left alone.
#[test]
fn the_scope_is_hidden_and_cleared() {
    let (mut e, calls) = scope_engine(0, &[]);
    let result = result_from(&mut e, 7.0, CLEAR_WEAPON_SCOPE_UI_MODEL, &[]);
    assert_eq!(result, 7.0);
    assert_eq!(*calls.borrow(), [Called::Visible(0), Called::Clear]);
}
