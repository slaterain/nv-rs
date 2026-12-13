//! Tests of `references`' commands, called through their records on references, forms and extra
//! data built in the test's memory, with the game functions they call stood in by functions that
//! record their calls.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{line, s, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;
type Printed = Rc<RefCell<Vec<(Vec<u8>, [u32; 2])>>>;

/// What the call's result holds when a command writes none.
const UNTOUCHED: f64 = 7.5;

/// `BaseExtraList::GetByType`, `Add` and `Remove`, and the exe's empty text.
const GET_BY_TYPE: u32 = 0x0041_0220;
const ADD_EXTRA: u32 = 0x0040_ff60;
const REMOVE_EXTRA: u32 = 0x0041_0020;
const EMPTY: u32 = 0x0101_1584;

/// Where the stand-in for the `Update3D` command's execute is.
const UPDATE_3D_STAND_IN: u32 = 0x0fff_0100;

/// The classes' vtables as the exe has them.
const ACTIVATOR: u32 = 0x0102_9d5c;
const TALKING_ACTIVATOR: u32 = 0x0102_5594;
const ENCOUNTER_ZONE: u32 = 0x0102_cbbc;
const OTHER_CLASS: u32 = 0x0102_c51c;

/// A call to `opcode` as the reference `this` (0: none), the result as the harness left it
/// ([`UNTOUCHED`]).
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, UNTOUCHED);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An extra data list's chain as `BaseExtraList` keeps it: its head at +4, its presence bits from
/// +8, each extra's type at +4 and next at +8.
fn link(e: &mut Engine, list: u32, extra: u32) {
    let head = e.mem.u32(list + 4);
    e.mem.set_u32(extra + 8, head);
    e.mem.set_u32(list + 4, extra);
    let kind = u32::from(e.mem.u8(extra + 4));
    let at = list + 8 + (kind >> 3);
    let bits = e.mem.u8(at);
    e.mem.set_u8(at, bits | 1 << (kind & 7));
}

fn unlink(e: &mut Engine, list: u32, extra: u32) {
    let mut slot = list + 4;
    while e.mem.u32(slot) != 0 {
        let held = e.mem.u32(slot);
        if held == extra {
            let next = e.mem.u32(extra + 8);
            e.mem.set_u32(slot, next);
            break;
        }
        slot = held + 8;
    }
    let kind = u32::from(e.mem.u8(extra + 4));
    let at = list + 8 + (kind >> 3);
    let bits = e.mem.u8(at);
    e.mem.set_u8(at, bits & !(1 << (kind & 7)));
}

fn find(e: &Engine, list: u32, kind: u32) -> u32 {
    let mut held = e.mem.u32(list + 4);
    while held != 0 {
        if u32::from(e.mem.u8(held + 4)) == kind {
            return held;
        }
        held = e.mem.u32(held + 8);
    }
    0
}

/// An engine with the game's heap, an extra data list model behind the three list functions
/// (the two that change a list log their calls), the `Update3D` command's execute stood in
/// (logging the reference and whether a result was passed), and the player's page mapped.
fn setup() -> (Engine, Log, Rc<RefCell<Vec<u32>>>) {
    let (mut e, freed) = engine(true);
    if !e.mem.is_mapped(0x011d_e000) {
        e.map(0x011d_e000, 0x1000);
    }
    let log = Log::default();
    e.register(GET_BY_TYPE, |e, a| find(e, a[0], a[1]).into_ret());
    let l = log.clone();
    e.register_double(ADD_EXTRA, move |e, a| {
        l.borrow_mut().push(format!("add {:x} {:x}", a[0], a[1]));
        link(e, a[0], a[1]);
        a[1].into_ret()
    });
    let l = log.clone();
    e.register_double(REMOVE_EXTRA, move |e, a| {
        l.borrow_mut()
            .push(format!("remove {:x} {:x} {}", a[0], a[1], a[2]));
        unlink(e, a[0], a[1]);
        Ret::default()
    });
    let record = nvse::table::record_of(&e, 0x152d);
    e.mem.set_u32(record + 0x18, UPDATE_3D_STAND_IN);
    let l = log.clone();
    e.register_double(UPDATE_3D_STAND_IN, move |_, a| {
        l.borrow_mut()
            .push(format!("update3d {:x} result={}", a[2], a[6] != 0));
        Ret::default()
    });
    (e, log, freed)
}

/// The console on, each line printed kept with the first two words of its arguments.
fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Printed::default();
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut()
            .push((e.mem.cstr(a[1]), [e.mem.u32(a[2]), e.mem.u32(a[2] + 4)]));
        Ret::default()
    });
    printed
}

/// A reference (type 0x3A) of the vtable with room for an actor's fields.
fn reference(e: &mut Engine, vtable: u32, id: u32) -> u32 {
    let refr = e.mem.alloc(0x200);
    e.mem.set_u32(refr, vtable);
    e.mem.set_u8(refr + 4, 0x3a);
    e.mem.set_u32(refr + 0xc, id);
    refr
}

/// An extra of `kind` added to the reference's list.
fn add_extra(e: &mut Engine, refr: u32, kind: u8) -> u32 {
    let extra = e.mem.alloc(0x20);
    e.mem.set_u8(extra + 4, kind);
    link(e, refr + 0x44, extra);
    extra
}

fn has_extra(e: &Engine, refr: u32, kind: u32) -> bool {
    e.mem.u8(refr + 0x44 + 8 + (kind >> 3)) & (1 << (kind & 7)) != 0
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (REMOVE_PRIMITIVE, "RemovePrimitive"),
        (GET_PRIMITIVE_TYPE, "GetPrimitiveType"),
        (GET_LIFE_STATE, "GetLifeState"),
        (GET_TALKING_ACTIVATOR_ACTOR, "GetTalkingActivatorActor"),
        (
            GET_REF_ACTIVATION_PROMPT_OVERRIDE,
            "GetRefActivationPromptOverride",
        ),
        (
            SET_REF_ACTIVATION_PROMPT_OVERRIDE,
            "SetRefActivationPromptOverride",
        ),
        (SET_REF_ENCOUNTER_ZONE, "SetRefEncounterZone"),
        (GET_REF_ENCOUNTER_ZONE, "GetRefEncounterZone"),
        (IS_RADIO_REF_PLAYING, "IsRadioRefPlaying"),
        (TUNE_RADIO_REF, "TuneRadioRef"),
        (GET_CURRENT_FURNITURE_REF, "GetCurrentFurnitureRef"),
        (GET_HOTKEY_SLOT, "GetHotkeySlot"),
        (GET_MINE_ARMED_EX, "GetMineArmedEx"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// RemovePrimitive: the `ExtraPrimitive` taken out of the list with its memory freed
/// (`RemoveExtra(extra, true)`), then the `Update3D` command run on the reference with no
/// calling object but the reference; the result 1.
#[test]
fn remove_primitive_takes_the_extra_off_and_updates_the_3d() {
    let (mut e, log, _) = setup();
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    let extra = add_extra(&mut e, refr, 0x6b);
    assert_eq!(call_on(&mut e, REMOVE_PRIMITIVE, refr, &[]), (1, 1.0));
    assert_eq!(
        *log.borrow(),
        [
            format!("remove {:x} {extra:x} 1", refr + 0x44),
            format!("update3d {refr:x} result=true"),
        ]
    );
    assert!(!has_extra(&e, refr, 0x6b));
}

/// RemovePrimitive without the extra, or without a calling reference: the result 0, nothing
/// removed or updated.
#[test]
fn remove_primitive_without_an_extra_or_a_reference_does_nothing() {
    let (mut e, log, _) = setup();
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    add_extra(&mut e, refr, 0x6a);
    assert_eq!(call_on(&mut e, REMOVE_PRIMITIVE, refr, &[]), (1, 0.0));
    assert_eq!(call_on(&mut e, REMOVE_PRIMITIVE, 0, &[]), (1, 0.0));
    assert!(log.borrow().is_empty());
}

/// GetPrimitiveType: the type word (+4) of the primitive the extra holds (+0xC); 0 for an extra
/// without a primitive, no extra, or no calling reference (the result is written in each case).
#[test]
fn primitive_type_reads_the_primitive() {
    let (mut e, _, _) = setup();
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    let extra = add_extra(&mut e, refr, 0x6b);
    assert_eq!(call_on(&mut e, GET_PRIMITIVE_TYPE, refr, &[]), (1, 0.0));
    let primitive = e.mem.alloc(0x34);
    e.mem.set_u32(primitive + 4, 3);
    e.mem.set_u32(extra + 0xc, primitive);
    assert_eq!(call_on(&mut e, GET_PRIMITIVE_TYPE, refr, &[]), (1, 3.0));
    let bare = reference(&mut e, OTHER_CLASS, 0x0010_0002);
    assert_eq!(call_on(&mut e, GET_PRIMITIVE_TYPE, bare, &[]), (1, 0.0));
    assert_eq!(call_on(&mut e, GET_PRIMITIVE_TYPE, 0, &[]), (1, 0.0));
}

/// GetLifeState on an actor: its `lifeState` (+0x108) as the result, echoed
/// `GetLifeState >> %.f` with the result's double.
#[test]
fn life_state_is_the_actors() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let vtable = class(&mut e, true, true);
    let actor = reference(&mut e, vtable, 0x0010_0001);
    e.mem.set_u32(actor + 0x108, 2);
    assert_eq!(call_on(&mut e, GET_LIFE_STATE, actor, &[]), (1, 2.0));
    let [low, high] = nvse::commands::double_words(2.0);
    assert_eq!(
        *printed.borrow(),
        [(b"GetLifeState >> %.f".to_vec(), [low, high])]
    );
}

/// GetLifeState without an actor (another reference or none): -1, no echo.
#[test]
fn life_state_is_minus_one_without_an_actor() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let vtable = class(&mut e, true, false);
    let refr = reference(&mut e, vtable, 0x0010_0001);
    e.mem.set_u32(refr + 0x108, 2);
    assert_eq!(call_on(&mut e, GET_LIFE_STATE, refr, &[]), (1, -1.0));
    assert_eq!(call_on(&mut e, GET_LIFE_STATE, 0, &[]), (1, -1.0));
    assert!(printed.borrow().is_empty());
}

/// GetCurrentFurnitureRef: the id of the furniture the actor's process (+0x68) answers
/// (`GetCurrentFurnitureRef`, vtable +0x4C8) in the result's low word, the high word 0.
#[test]
fn current_furniture_is_the_processes() {
    let (mut e, _, _) = setup();
    let vtable = class(&mut e, true, true);
    let actor = reference(&mut e, vtable, 0x0010_0001);
    let furniture = reference(&mut e, OTHER_CLASS, 0x0012_3456);
    let process_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(process_vtable + 0x4c8, 0x0fff_0200);
    e.register_double(0x0fff_0200, move |_, _| furniture.into_ret());
    let process = e.mem.alloc(0x20);
    e.mem.set_u32(process, process_vtable);
    e.mem.set_u32(actor + 0x68, process);
    call_on(&mut e, GET_CURRENT_FURNITURE_REF, actor, &[]);
    assert_eq!(e.mem.f64(RESULT).to_bits(), 0x0012_3456);
}

/// GetCurrentFurnitureRef where there is none: 0 for an actor without a process or whose process
/// answers none, and for a reference that is no actor (its process is not read); the result is
/// left as it was with no calling reference.
#[test]
fn current_furniture_is_zero_without_one() {
    let (mut e, _, _) = setup();
    let actor_class = class(&mut e, true, true);
    let plain_class = class(&mut e, true, false);
    let actor = reference(&mut e, actor_class, 0x0010_0001);
    assert_eq!(
        call_on(&mut e, GET_CURRENT_FURNITURE_REF, actor, &[]),
        (1, 0.0)
    );
    let answer = Rc::new(std::cell::Cell::new(0u32));
    let process_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(process_vtable + 0x4c8, 0x0fff_0200);
    let a = answer.clone();
    e.register_double(0x0fff_0200, move |_, _| a.get().into_ret());
    let process = e.mem.alloc(0x20);
    e.mem.set_u32(process, process_vtable);
    e.mem.set_u32(actor + 0x68, process);
    assert_eq!(
        call_on(&mut e, GET_CURRENT_FURNITURE_REF, actor, &[]),
        (1, 0.0)
    );
    let plain = reference(&mut e, plain_class, 0x0010_0002);
    e.mem.set_u32(plain + 0x68, process);
    answer.set(0x0010_0003);
    assert_eq!(
        call_on(&mut e, GET_CURRENT_FURNITURE_REF, plain, &[]),
        (1, 0.0)
    );
    assert_eq!(
        call_on(&mut e, GET_CURRENT_FURNITURE_REF, 0, &[]),
        (1, UNTOUCHED)
    );
}

/// The `ExtraActivateRef`'s constructor, stood in by the type it gives the extra.
fn activate_ref_constructor(e: &mut Engine, log: &Log) {
    let l = log.clone();
    e.register_double(0x0043_38b0, move |e, a| {
        l.borrow_mut().push(format!("construct {:x}", a[0]));
        e.mem.set_u8(a[0] + 4, 0x53);
        a[0].into_ret()
    });
}

/// SetRefActivationPromptOverride on a reference without the extra: a 0x20-byte `ExtraActivateRef`
/// made in the game's heap, constructed, its prompt (+0x18: text, length +0x1C, room +0x1E) set,
/// and only then added to the reference's list; the result 1.
#[test]
fn set_prompt_makes_the_extra_when_there_is_none() {
    let (mut e, log, freed) = setup();
    activate_ref_constructor(&mut e, &log);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    let (ok, result) = call_on(
        &mut e,
        SET_REF_ACTIVATION_PROMPT_OVERRIDE,
        refr,
        &[s(b"Open the vault")],
    );
    assert_eq!((ok, result), (1, 1.0));
    let extra = e.mem.u32(refr + 0x44 + 4);
    assert_eq!(
        *log.borrow(),
        [
            format!("construct {extra:x}"),
            format!("add {:x} {extra:x}", refr + 0x44)
        ]
    );
    let text = e.mem.u32(extra + 0x18);
    assert_eq!(e.mem.cstr(text), b"Open the vault");
    assert_eq!(e.mem.u16(extra + 0x1c), 14);
    assert_eq!(e.mem.u16(extra + 0x1e), 14);
    assert!(freed.borrow().is_empty());
}

/// SetRefActivationPromptOverride on a reference with the extra: nothing made or added; a text that
/// fits the room is copied into the block, a longer one gets a block of its own (the old one
/// freed), and empty text frees the block and clears the string.
#[test]
fn set_prompt_reuses_the_extra_and_the_strings_room() {
    let (mut e, log, freed) = setup();
    activate_ref_constructor(&mut e, &log);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    call_on(
        &mut e,
        SET_REF_ACTIVATION_PROMPT_OVERRIDE,
        refr,
        &[s(b"Open the vault")],
    );
    log.borrow_mut().clear();
    let extra = e.mem.u32(refr + 0x44 + 4);
    let first = e.mem.u32(extra + 0x18);

    let set = |e: &mut Engine, text: &[u8]| {
        call_on(e, SET_REF_ACTIVATION_PROMPT_OVERRIDE, refr, &[s(text)])
    };
    assert_eq!(set(&mut e, b"Open"), (1, 1.0));
    assert_eq!(e.mem.u32(extra + 0x18), first);
    assert_eq!(e.mem.cstr(first), b"Open");
    assert_eq!(e.mem.u16(extra + 0x1c), 4);
    assert_eq!(e.mem.u16(extra + 0x1e), 14);

    assert_eq!(set(&mut e, b"Open the big vault door"), (1, 1.0));
    let second = e.mem.u32(extra + 0x18);
    assert_ne!(second, first);
    assert_eq!(e.mem.cstr(second), b"Open the big vault door");
    assert_eq!(e.mem.u16(extra + 0x1c), 23);
    assert_eq!(e.mem.u16(extra + 0x1e), 23);
    assert_eq!(*freed.borrow(), [first]);

    assert_eq!(set(&mut e, b""), (1, 1.0));
    assert_eq!(e.mem.u32(extra + 0x18), 0);
    assert_eq!(e.mem.u16(extra + 0x1c), 0);
    assert_eq!(e.mem.u16(extra + 0x1e), 0);
    assert_eq!(*freed.borrow(), [first, second]);
    assert!(log.borrow().is_empty());
}

/// SetRefActivationPromptOverride with no calling reference: the result 0, nothing made.
#[test]
fn set_prompt_without_a_reference_does_nothing() {
    let (mut e, log, _) = setup();
    activate_ref_constructor(&mut e, &log);
    assert_eq!(
        call_on(&mut e, SET_REF_ACTIVATION_PROMPT_OVERRIDE, 0, &[s(b"Open")]),
        (1, 0.0)
    );
    assert!(log.borrow().is_empty());
}

/// GetRefActivationPromptOverride: the extra's prompt as a string result, echoed
/// `GetRefActivationPromptOverride >> %s` with the text's address.
#[test]
fn get_prompt_answers_the_text() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    let extra = add_extra(&mut e, refr, 0x53);
    let text = e.mem.alloc(8);
    e.mem.write(text, b"Talk\0");
    e.mem.set_u32(extra + 0x18, text);
    e.mem.set_u16(extra + 0x1c, 4);
    e.mem.set_u16(extra + 0x1e, 4);
    let (ok, result) = call_on(&mut e, GET_REF_ACTIVATION_PROMPT_OVERRIDE, refr, &[]);
    assert_eq!(ok, 1);
    assert_eq!(
        nvse::vars::string(&e, result as u32),
        Some(b"Talk".to_vec())
    );
    let echoed = printed.borrow();
    assert_eq!(echoed.len(), 1);
    assert_eq!(echoed[0].0, b"GetRefActivationPromptOverride >> %s");
    assert_eq!(echoed[0].1[0], text);
}

/// GetRefActivationPromptOverride for a string with no text (length 0): "" (`c_str`'s own),
/// echoed with the empty text's address.
#[test]
fn get_prompt_answers_the_empty_text_for_an_empty_string() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    add_extra(&mut e, refr, 0x53);
    let (_, result) = call_on(&mut e, GET_REF_ACTIVATION_PROMPT_OVERRIDE, refr, &[]);
    assert_eq!(nvse::vars::string(&e, result as u32), Some(Vec::new()));
    assert_eq!(printed.borrow()[0].1[0], EMPTY);
}

/// GetRefActivationPromptOverride without the extra or a calling reference: the result 0, no
/// string, no echo.
#[test]
fn get_prompt_without_the_extra_answers_zero() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    assert_eq!(
        call_on(&mut e, GET_REF_ACTIVATION_PROMPT_OVERRIDE, refr, &[]),
        (1, 0.0)
    );
    assert_eq!(
        call_on(&mut e, GET_REF_ACTIVATION_PROMPT_OVERRIDE, 0, &[]),
        (1, 0.0)
    );
    assert!(printed.borrow().is_empty());
}

/// The game's `SetEncounterZone` (`00421C60`), logging its list and zone.
fn encounter_zone_setter(e: &mut Engine, log: &Log) {
    let l = log.clone();
    e.register_double(0x0042_1c60, move |_, a| {
        l.borrow_mut().push(format!("zone {:x} {:x}", a[0], a[1]));
        Ret::default()
    });
}

/// SetRefEncounterZone: the game's `SetEncounterZone` on the reference's list with an encounter
/// zone, or with none to clear it; the result 1.
#[test]
fn set_encounter_zone_sets_or_clears() {
    let (mut e, log, _) = setup();
    encounter_zone_setter(&mut e, &log);
    let zone = form(&mut e, ENCOUNTER_ZONE, 0, 0x0010_0010);
    refs(&mut e, &[zone]);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    assert_eq!(
        call_on(&mut e, SET_REF_ENCOUNTER_ZONE, refr, &[r(1)]),
        (1, 1.0)
    );
    assert_eq!(call_on(&mut e, SET_REF_ENCOUNTER_ZONE, refr, &[]), (1, 1.0));
    assert_eq!(
        *log.borrow(),
        [
            format!("zone {:x} {zone:x}", refr + 0x44),
            format!("zone {:x} 0", refr + 0x44)
        ]
    );
}

/// SetRefEncounterZone with a form that is no encounter zone, or without a calling reference: the
/// result 0, nothing set.
#[test]
fn set_encounter_zone_refuses_other_forms_and_no_reference() {
    let (mut e, log, _) = setup();
    encounter_zone_setter(&mut e, &log);
    let other = form(&mut e, OTHER_CLASS, 0x28, 0x0010_0011);
    let zone = form(&mut e, ENCOUNTER_ZONE, 0, 0x0010_0010);
    refs(&mut e, &[other, zone]);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    assert_eq!(
        call_on(&mut e, SET_REF_ENCOUNTER_ZONE, refr, &[r(1)]),
        (1, 0.0)
    );
    assert_eq!(
        call_on(&mut e, SET_REF_ENCOUNTER_ZONE, 0, &[r(2)]),
        (1, 0.0)
    );
    assert!(log.borrow().is_empty());
}

/// GetRefEncounterZone: the id of the zone the `ExtraEncounterZone` holds (+0xC) in the result's
/// low word, the high word 0.
#[test]
fn get_encounter_zone_answers_the_zones_id() {
    let (mut e, _, _) = setup();
    let zone = form(&mut e, ENCOUNTER_ZONE, 0, 0x0010_0010);
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    let extra = add_extra(&mut e, refr, 0x74);
    e.mem.set_u32(extra + 0xc, zone);
    call_on(&mut e, GET_REF_ENCOUNTER_ZONE, refr, &[]);
    assert_eq!(e.mem.f64(RESULT).to_bits(), 0x0010_0010);
}

/// GetRefEncounterZone without the extra, a zone or a calling reference: the result 0.
#[test]
fn get_encounter_zone_answers_zero_without_one() {
    let (mut e, _, _) = setup();
    let refr = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    assert_eq!(call_on(&mut e, GET_REF_ENCOUNTER_ZONE, refr, &[]), (1, 0.0));
    add_extra(&mut e, refr, 0x74);
    assert_eq!(call_on(&mut e, GET_REF_ENCOUNTER_ZONE, refr, &[]), (1, 0.0));
    assert_eq!(call_on(&mut e, GET_REF_ENCOUNTER_ZONE, 0, &[]), (1, 0.0));
}

/// The three game functions a radio reference is asked through, logging each call; what the first
/// two answer is set by the cells.
fn radio_functions(
    e: &mut Engine,
    log: &Log,
    playing: Rc<std::cell::Cell<u32>>,
    state: Rc<std::cell::Cell<u32>>,
) {
    let l = log.clone();
    e.register_double(0x0083_2930, move |_, a| {
        l.borrow_mut().push(format!("playing {:x}", a[0]));
        playing.get().into_ret()
    });
    let l = log.clone();
    e.register_double(0x0047_b250, move |_, a| {
        l.borrow_mut().push(format!("state {:x}", a[0]));
        state.get().into_ret()
    });
    let l = log.clone();
    e.register_double(0x0083_25b0, move |e, a| {
        let base = e.mem.u32(a[0] + 0x20);
        let station = e.mem.u32(base + 0x84);
        l.borrow_mut()
            .push(format!("switch {:x} {} station {:x}", a[0], a[1], station));
        Ret::default()
    });
}

/// A radio reference: its base an activator with the station (0: none).
fn radio(e: &mut Engine, station: u32) -> (u32, u32) {
    let base = form(e, ACTIVATOR, 0x15, 0x0010_0100);
    e.mem.set_u32(base + 0x84, station);
    let refr = reference(e, OTHER_CLASS, 0x0010_0001);
    e.mem.set_u32(refr + 0x20, base);
    (refr, base)
}

/// IsRadioRefPlaying: 1 when the activator base has a station and the game says the radio plays,
/// else 0; without a station the game is not asked.
#[test]
fn radio_playing_asks_the_game_when_there_is_a_station() {
    let (mut e, log, _) = setup();
    let playing = Rc::new(std::cell::Cell::new(0));
    radio_functions(&mut e, &log, playing.clone(), Rc::default());
    let station = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0200);
    let (refr, _) = radio(&mut e, station);
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, refr, &[]), (1, 0.0));
    playing.set(0x0abc_0000);
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, refr, &[]), (1, 1.0));
    assert_eq!(
        *log.borrow(),
        [format!("playing {refr:x}"), format!("playing {refr:x}")]
    );
    log.borrow_mut().clear();
    let (silent, _) = radio(&mut e, 0);
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, silent, &[]), (1, 0.0));
    assert!(log.borrow().is_empty());
}

/// IsRadioRefPlaying for a base that is no activator, a reference without a base, or no calling
/// reference: 0, the game not asked.
#[test]
fn radio_playing_is_zero_for_other_references() {
    let (mut e, log, _) = setup();
    radio_functions(
        &mut e,
        &log,
        Rc::new(std::cell::Cell::new(1)),
        Rc::default(),
    );
    let (refr, base) = radio(&mut e, 0x0010_0200);
    e.mem.set_u32(base, OTHER_CLASS);
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, refr, &[]), (1, 0.0));
    let bare = reference(&mut e, OTHER_CLASS, 0x0010_0002);
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, bare, &[]), (1, 0.0));
    assert_eq!(call_on(&mut e, IS_RADIO_REF_PLAYING, 0, &[]), (1, 0.0));
    assert!(log.borrow().is_empty());
}

/// TuneRadioRef on a playing radio: the activate state asked first, then whether it plays; the
/// radio switched off, the base's station swapped for the new one, switched on, and the base's
/// own station put back. The result is not written.
#[test]
fn tune_radio_swaps_the_station_around_the_restart() {
    let (mut e, log, _) = setup();
    radio_functions(
        &mut e,
        &log,
        Rc::new(std::cell::Cell::new(1)),
        Rc::default(),
    );
    let original = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0200);
    let tuned = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0201);
    refs(&mut e, &[tuned]);
    let (refr, base) = radio(&mut e, original);
    assert_eq!(
        call_on(&mut e, TUNE_RADIO_REF, refr, &[r(1)]),
        (1, UNTOUCHED)
    );
    assert_eq!(
        *log.borrow(),
        [
            format!("state {refr:x}"),
            format!("playing {refr:x}"),
            format!("switch {refr:x} 0 station {original:x}"),
            format!("switch {refr:x} 1 station {tuned:x}"),
        ]
    );
    assert_eq!(e.mem.u32(base + 0x84), original);
}

/// TuneRadioRef without a station: the base's own is the one set.
#[test]
fn tune_radio_without_a_station_uses_the_bases() {
    let (mut e, log, _) = setup();
    radio_functions(
        &mut e,
        &log,
        Rc::new(std::cell::Cell::new(1)),
        Rc::default(),
    );
    let original = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0200);
    let (refr, _) = radio(&mut e, original);
    call_on(&mut e, TUNE_RADIO_REF, refr, &[]);
    assert_eq!(
        log.borrow()[3],
        format!("switch {refr:x} 1 station {original:x}")
    );
}

/// TuneRadioRef on a radio that is not playing: switched only when the activate state is 1 or 2.
#[test]
fn tune_radio_restarts_a_stopped_radio_only_in_the_states_1_and_2() {
    let (mut e, log, _) = setup();
    let state = Rc::new(std::cell::Cell::new(0));
    radio_functions(
        &mut e,
        &log,
        Rc::new(std::cell::Cell::new(0)),
        state.clone(),
    );
    let original = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0200);
    let (refr, _) = radio(&mut e, original);
    for (value, switched) in [(0, false), (1, true), (2, true), (3, false)] {
        state.set(value);
        log.borrow_mut().clear();
        call_on(&mut e, TUNE_RADIO_REF, refr, &[]);
        assert_eq!(log.borrow().len(), if switched { 4 } else { 2 }, "{value}");
    }
}

/// TuneRadioRef where nothing is done and the game is not asked: a station that is no talking
/// activator, no station at all (the argument and the base's both missing), a base that is no
/// activator, no calling reference.
#[test]
fn tune_radio_refuses_what_it_cannot_tune() {
    let (mut e, log, _) = setup();
    radio_functions(
        &mut e,
        &log,
        Rc::new(std::cell::Cell::new(1)),
        Rc::default(),
    );
    let original = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0200);
    let activator = form(&mut e, ACTIVATOR, 0x15, 0x0010_0201);
    refs(&mut e, &[activator]);
    let (refr, base) = radio(&mut e, original);
    call_on(&mut e, TUNE_RADIO_REF, refr, &[r(1)]);
    let (stationless, _) = radio(&mut e, 0);
    call_on(&mut e, TUNE_RADIO_REF, stationless, &[]);
    e.mem.set_u32(base, OTHER_CLASS);
    call_on(&mut e, TUNE_RADIO_REF, refr, &[]);
    call_on(&mut e, TUNE_RADIO_REF, 0, &[]);
    assert!(log.borrow().is_empty());
}

/// GetTalkingActivatorActor: the id of the activator's actor (+0x90) in the result's low word,
/// echoed `GetTalkingActivatorActor >> 0x%X` with the result's double.
#[test]
fn talking_activator_actor_answers_the_actors_id() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let actor = form(&mut e, OTHER_CLASS, 0x3b, 0x0010_0300);
    let activator = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0301);
    e.mem.set_u32(activator + 0x90, actor);
    refs(&mut e, &[activator]);
    call_on(&mut e, GET_TALKING_ACTIVATOR_ACTOR, 0, &[r(1)]);
    assert_eq!(e.mem.f64(RESULT).to_bits(), 0x0010_0300);
    assert_eq!(
        *printed.borrow(),
        [(
            b"GetTalkingActivatorActor >> 0x%X".to_vec(),
            [0x0010_0300, 0]
        )]
    );
}

/// GetTalkingActivatorActor for an activator without an actor: 0, still echoed; for another kind
/// of form or no form: 0 and no echo.
#[test]
fn talking_activator_actor_is_zero_without_one() {
    let (mut e, _, _) = setup();
    let printed = console(&mut e);
    let activator = form(&mut e, TALKING_ACTIVATOR, 0x16, 0x0010_0301);
    let plain = form(&mut e, ACTIVATOR, 0x15, 0x0010_0302);
    e.mem.set_u32(plain + 0x90, activator);
    refs(&mut e, &[activator, plain]);
    assert_eq!(
        call_on(&mut e, GET_TALKING_ACTIVATOR_ACTOR, 0, &[r(1)]),
        (1, 0.0)
    );
    assert_eq!(printed.borrow().len(), 1);
    assert_eq!(
        call_on(&mut e, GET_TALKING_ACTIVATOR_ACTOR, 0, &[r(2)]),
        (1, 0.0)
    );
    assert_eq!(
        call_on(&mut e, GET_TALKING_ACTIVATOR_ACTOR, 0, &[]),
        (1, 0.0)
    );
    assert_eq!(printed.borrow().len(), 1);
}

/// An inventory reference in `container` for `item` with the extra list `xdata`, its temporary
/// reference answered.
fn inventory_reference(e: &mut Engine, container: u32, item: u32, xdata: u32) -> u32 {
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0055_a2f0, |e, a| {
        let made = e.mem.u32(0x0300_f000);
        e.mem.set_u32(0x0300_f000, made + 1);
        e.mem.set_u32(a[0] + 0xc, 0xff00_0800 + made);
        a[0].into_ret()
    });
    let data = nvse::invref::Data {
        item,
        entry: 0,
        xdata,
    };
    nvse::invref::create(e, container, data, false)
}

/// A hotkey extra (the index at +0xC) in a list of its own.
fn hotkey_list(e: &mut Engine, index: u8) -> u32 {
    let list = e.mem.alloc(0x20);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u8(extra + 4, 0x4a);
    e.mem.set_u8(extra + 0xc, index);
    link(e, list, extra);
    list
}

/// GetHotkeySlot: the index of the hotkey extra and 1, for an armor, a weapon or a chem of the
/// player's in an inventory reference.
#[test]
fn hotkey_slot_is_the_index_plus_one_for_the_players_gear() {
    let (mut e, _, _) = setup();
    let player = reference(&mut e, OTHER_CLASS, 0x14);
    e.mem.set_u32(0x011d_ea3c, player);
    for (kind, index) in [(0x18u8, 0u8), (0x28, 4), (0x2f, 7)] {
        let item = form(&mut e, OTHER_CLASS, kind, 0x0010_0400 + u32::from(kind));
        let xdata = hotkey_list(&mut e, index);
        let inv = inventory_reference(&mut e, player, item, xdata);
        assert_eq!(
            call_on(&mut e, GET_HOTKEY_SLOT, inv, &[]),
            (1, f64::from(index) + 1.0),
            "type {kind:x}"
        );
    }
}

/// GetHotkeySlot where it answers 0: a reference that is no inventory reference, an item of
/// another kind, an item that is missing, no extra data list, no hotkey extra, another
/// container's reference, no calling reference.
#[test]
fn hotkey_slot_is_zero_elsewhere() {
    let (mut e, _, _) = setup();
    let player = reference(&mut e, OTHER_CLASS, 0x14);
    e.mem.set_u32(0x011d_ea3c, player);
    let other = reference(&mut e, OTHER_CLASS, 0x0010_0002);
    let weapon = form(&mut e, OTHER_CLASS, 0x28, 0x0010_0401);
    let ammo = form(&mut e, OTHER_CLASS, 0x29, 0x0010_0402);
    let xdata = hotkey_list(&mut e, 2);
    let without_hotkey = e.mem.alloc(0x20);

    let plain = reference(&mut e, OTHER_CLASS, 0x0010_0001);
    assert_eq!(call_on(&mut e, GET_HOTKEY_SLOT, plain, &[]), (1, 0.0));
    assert_eq!(call_on(&mut e, GET_HOTKEY_SLOT, 0, &[]), (1, 0.0));
    for (container, item, list) in [
        (player, ammo, xdata),
        (player, 0, xdata),
        (player, weapon, 0),
        (player, weapon, without_hotkey),
        (other, weapon, xdata),
    ] {
        let inv = inventory_reference(&mut e, container, item, list);
        assert_eq!(call_on(&mut e, GET_HOTKEY_SLOT, inv, &[]), (1, 0.0));
    }
    let inv = inventory_reference(&mut e, player, weapon, xdata);
    assert_eq!(call_on(&mut e, GET_HOTKEY_SLOT, inv, &[]), (1, 3.0));
}

/// A grenade projectile (type 0x3E) of the flags, over a base projectile of its flags (+0x60).
fn mine(e: &mut Engine, kind: u8, flags: u32, base_flags: u16) -> u32 {
    let base = form(e, OTHER_CLASS, 0x33, 0x0010_0500);
    e.mem.set_u16(base + 0x60, base_flags);
    let projectile = form(e, OTHER_CLASS, kind, 0x0010_0501);
    e.mem.set_u32(projectile + 0x20, base);
    e.mem.set_u32(projectile + 0xc8, flags);
    projectile
}

/// GetMineArmedEx: 1 for a grenade projectile not yet triggered (0x200 clear) whose base's flags
/// masked by 0x426 are 0x26; the other flags do not matter.
#[test]
fn mine_is_armed_by_the_flags() {
    let (mut e, _, _) = setup();
    for (flags, base_flags) in [(0, 0x26), (0x1, 0x2e), (0x100, 0x1026)] {
        let armed = mine(&mut e, 0x3e, flags, base_flags);
        assert_eq!(call_on(&mut e, GET_MINE_ARMED_EX, armed, &[]), (1, 1.0));
    }
}

/// GetMineArmedEx leaves the result as it was for a triggered mine, a base with the detonates flag
/// or without one of the three, another kind of projectile, a projectile without a base and no
/// calling reference.
#[test]
fn mine_leaves_the_result_otherwise() {
    let (mut e, _, _) = setup();
    for (kind, flags, base_flags) in [
        (0x3e, 0x200, 0x26),
        (0x3e, 0, 0x426),
        (0x3e, 0, 0x24),
        (0x3e, 0, 0x06),
        (0x3e, 0, 0x22),
        (0x3d, 0, 0x26),
    ] {
        let refr = mine(&mut e, kind, flags, base_flags);
        assert_eq!(
            call_on(&mut e, GET_MINE_ARMED_EX, refr, &[]),
            (1, UNTOUCHED),
            "{kind:x} {flags:x} {base_flags:x}"
        );
    }
    let baseless = mine(&mut e, 0x3e, 0, 0x26);
    e.mem.set_u32(baseless + 0x20, 0);
    assert_eq!(
        call_on(&mut e, GET_MINE_ARMED_EX, baseless, &[]),
        (1, UNTOUCHED)
    );
    assert_eq!(call_on(&mut e, GET_MINE_ARMED_EX, 0, &[]), (1, UNTOUCHED));
}
