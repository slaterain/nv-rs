//! Tests of `fn_misc`'s commands, called through their records (and their condition evals), on
//! forms built in the test's memory ([`crate::game::fixtures`]), with stand-ins of the game's
//! `Disable`, actor values, carry weight and enable parent functions.

use super::*;
use crate::game::fixtures::{self, form, reference, WEAP};
use crate::game::TYPE_NPC;
use crate::test_support::*;
use std::cell::RefCell;

thread_local! {
    /// What the stand-ins saw: the seam's answer inside `Disable`; the enable parent calls.
    static SEAM: RefCell<Vec<Option<u32>>> = const { RefCell::new(Vec::new()) };
    static CALLS: RefCell<Vec<(u32, u32, u32)>> = const { RefCell::new(Vec::new()) };
}

fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    fixtures::install(&mut e);
    e
}

/// An actor (an NPC's reference) whose actor value owner's `GetActorValue` answers the `float`
/// at `+0x300 + code * 4`, every limb at `condition`.
const GET_AV_STAND_IN: u32 = 0x0fff_000c;
fn actor(e: &mut Engine, condition: f32) -> u32 {
    let base = form(e, TYPE_NPC, 0x0002_0001);
    let a = reference(e, base, true, 0x0003_0001);
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + crate::game::GET_ACTOR_VALUE, GET_AV_STAND_IN);
    e.mem.set_u32(a + crate::game::AV_OWNER, vtable);
    for code in FIRST_LIMB..=LAST_LIMB {
        e.mem.set_f32(a + 0x300 + code * 4, condition);
    }
    e.register(GET_AV_STAND_IN, |e, w| Ret {
        st0: f64::from(e.mem.f32(w[0] - crate::game::AV_OWNER + 0x300 + w[1] * 4)),
        ..Ret::default()
    });
    a
}

/// Each opcode is its `SO_fn_Misc` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (IS_LIMB_CRIPPLED, "IsLimbCrippled"),
        (GET_CALCULATED_MAX_CARRY_WEIGHT, "GetCalculatedMaxCarryWeight"),
        (DISABLE_ALT, "DisableAlt"),
        (SET_ENABLE_PARENT, "SetEnableParent"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "SO_fn_Misc"));
    }
}

/// IsLimbCrippled: limb 0 to 6 (its condition, actor value 0x19 + limb) at or below the
/// threshold 1, above it 0; -1 (the execute's default) any limb; a limb above 6, not an actor,
/// or no reference 0. The eval takes the limb and the threshold as its two parameters (a
/// condition without them asks for limb 0 at 0).
#[test]
fn crippled_limbs_against_the_threshold() {
    let mut e = engine();
    let a = actor(&mut e, 100.0);
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[]), (1, 0.0));
    e.mem.set_f32(a + 0x300 + (FIRST_LIMB + 3) * 4, 0.0);
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[]), (1, 1.0));
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(3)]), (1, 1.0));
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(2)]), (1, 0.0));
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(7)]), (1, 0.0));
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(-1)]), (1, 1.0));
    e.mem.set_f32(a + 0x300 + (FIRST_LIMB + 6) * 4, 50.0);
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(6), int(50)]), (1, 1.0));
    assert_eq!(call_on(&mut e, IS_LIMB_CRIPPLED, a, &[int(6), int(49)]), (1, 0.0));
    assert_eq!(eval(&mut e, IS_LIMB_CRIPPLED, a, 6, 50), 1.0);
    assert_eq!(eval(&mut e, IS_LIMB_CRIPPLED, a, 0, 0), 0.0);
    assert_eq!(eval(&mut e, IS_LIMB_CRIPPLED, a, u32::MAX, 0), 1.0);
    let w = form(&mut e, WEAP, 0x0001_0001);
    let thing = reference(&mut e, w, false, 0x0003_0002);
    assert_eq!(eval(&mut e, IS_LIMB_CRIPPLED, thing, u32::MAX, 1000), 0.0);
    assert_eq!(eval(&mut e, IS_LIMB_CRIPPLED, 0, u32::MAX, 1000), 0.0);
}

/// GetCalculatedMaxCarryWeight: an actor's answer from the game's carry weight with perks; not
/// an actor or no reference: 0.
#[test]
fn carry_weight_with_perks() {
    let mut e = engine();
    e.register(crate::game::MAX_CARRY_WEIGHT, |_, _| Ret {
        st0: 212.5,
        ..Ret::default()
    });
    let a = actor(&mut e, 100.0);
    assert_eq!(call_on(&mut e, GET_CALCULATED_MAX_CARRY_WEIGHT, a, &[]), (1, 212.5));
    assert_eq!(eval(&mut e, GET_CALCULATED_MAX_CARRY_WEIGHT, a, 0, 0), 212.5);
    let w = form(&mut e, WEAP, 0x0001_0001);
    let thing = reference(&mut e, w, false, 0x0003_0002);
    assert_eq!(eval(&mut e, GET_CALCULATED_MAX_CARRY_WEIGHT, thing, 0, 0), 0.0);
    assert_eq!(call(&mut e, GET_CALCULATED_MAX_CARRY_WEIGHT, &[]), (1, 0.0));
}

/// DisableAlt: the game's `Disable` on the same words, with the enable parent seam answering
/// inside the call only; `Disable`'s answer is the handler's.
#[test]
fn disable_alt_passes_the_enable_parent_for_its_call() {
    let mut e = engine();
    e.register(DISABLE, |e, w| {
        let answer = e.site(0x005c_465d, &[w[2]]);
        SEAM.with(|s| s.borrow_mut().push(answer));
        u32::from(w[2] != 0).into_ret()
    });
    let w = form(&mut e, WEAP, 0x0001_0001);
    let thing = reference(&mut e, w, false, 0x0003_0001);
    assert_eq!(e.site(0x005c_465d, &[thing]), None, "before");
    assert_eq!(call_on(&mut e, DISABLE_ALT, thing, &[int(1)]), (1, 0.0));
    assert_eq!(call(&mut e, DISABLE_ALT, &[]), (0, 0.0));
    assert_eq!(SEAM.with(|s| s.borrow().clone()), vec![Some(1), Some(1)]);
    assert_eq!(e.site(0x005c_465d, &[thing]), None, "after");
}

/// The enable parent stand-ins: a reference's parent the word at `+0x300`; the record setter
/// storing the parent through the child's list; the three list calls recorded (address, list,
/// other).
fn enable_parents(e: &mut Engine) {
    e.register(GET_ENABLE_PARENT, |e, a| e.mem.u32(a[0] + 0x300).into_ret());
    e.register(SET_ENABLE_PARENT_RECORD, |e, a| {
        CALLS.with(|c| c.borrow_mut().push((SET_ENABLE_PARENT_RECORD, a[0], a[1])));
        e.mem.set_u32(a[0] - crate::game::REFR_EXTRA_LIST + 0x300, a[1]);
        Ret::default()
    });
    e.register(REMOVE_ENABLE_STATE_CHILD, |_, a| {
        CALLS.with(|c| c.borrow_mut().push((REMOVE_ENABLE_STATE_CHILD, a[0], a[1])));
        Ret::default()
    });
    e.register(ADD_ENABLE_STATE_CHILD, |_, a| {
        CALLS.with(|c| c.borrow_mut().push((ADD_ENABLE_STATE_CHILD, a[0], a[1])));
        Ret::default()
    });
}

fn calls() -> Vec<(u32, u32, u32)> {
    CALLS.with(|c| c.borrow_mut().split_off(0))
}

/// SetEnableParent: any reference becomes the parent (a reference that does not persist, the
/// reference itself and a loop too, as ShowOff takes them): the reference taken out of its old
/// parent's children, the record set, the reference added to the new parent's children. Without
/// one an existing parent is removed (out of its children, the record removed), and with none
/// nothing is done. A form that is no reference: nothing. The result is not written.
#[test]
fn enable_parents_keep_the_games_records() {
    let mut e = engine();
    enable_parents(&mut e);
    let w = form(&mut e, WEAP, 0x0001_0001);
    let child = reference(&mut e, w, false, 0x0003_0001);
    let parent = reference(&mut e, w, false, 0x0003_0002);
    let other = reference(&mut e, w, false, 0x0003_0003);
    let list = |r: u32| r + crate::game::REFR_EXTRA_LIST;
    let set = |e: &mut Engine, form: u32| {
        script_ref(e, 1, form);
        let mut words = line(e, SET_ENABLE_PARENT, &[form_arg(1)]);
        words[2] = child;
        e.mem.set_f64(RESULT, 5.0);
        let execute = e.mem.u32(nvse::table::record_of(e, SET_ENABLE_PARENT) + 0x18);
        e.call(execute, &words);
        assert_eq!(e.mem.f64(RESULT), 5.0, "the result is not written");
    };

    set(&mut e, parent);
    assert_eq!(
        calls(),
        vec![
            (SET_ENABLE_PARENT_RECORD, list(child), parent),
            (ADD_ENABLE_STATE_CHILD, list(parent), child),
        ]
    );
    set(&mut e, other);
    assert_eq!(
        calls(),
        vec![
            (REMOVE_ENABLE_STATE_CHILD, list(parent), child),
            (SET_ENABLE_PARENT_RECORD, list(child), other),
            (ADD_ENABLE_STATE_CHILD, list(other), child),
        ],
        "a parent that does not persist, from another"
    );
    set(&mut e, w);
    assert!(calls().is_empty(), "no reference");
    set(&mut e, child);
    assert_eq!(calls().len(), 3, "itself");

    assert_eq!(call_on(&mut e, SET_ENABLE_PARENT, child, &[]), (1, 0.0));
    assert_eq!(
        calls(),
        vec![
            (REMOVE_ENABLE_STATE_CHILD, list(child), child),
            (SET_ENABLE_PARENT_RECORD, list(child), 0),
        ]
    );
    assert_eq!(call_on(&mut e, SET_ENABLE_PARENT, child, &[]), (1, 0.0));
    assert!(calls().is_empty(), "no parent to remove");
}
