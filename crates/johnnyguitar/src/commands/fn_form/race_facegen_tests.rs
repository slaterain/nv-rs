//! Tests of `race_facegen`'s commands, called through their records, on forms built in the test's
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

const ARMO: u8 = 0x18;
const RACE: u8 = 0x0c;
const NPC: u8 = 0x2a;
const WEAP: u8 = 0x28;

/// What the console printed: each line's format and the first four words of its arguments.
type Printed = Rc<RefCell<Vec<(Vec<u8>, [u32; 4])>>>;

/// The console on (`Script::GetConsoleOuput` answering 1) and `ConsoleManager::Print` recording.
fn console_on(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed: Printed = Rc::default();
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = [0, 1, 2, 3].map(|i| e.mem.u32(a[2] + 4 * i));
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The double two words of a console line's arguments hold, from word `at`.
fn double_at(words: &[u32; 4], at: usize) -> f64 {
    f64::from_bits(u64::from(words[at]) | (u64::from(words[at + 1]) << 32))
}

/// A call on `this` (the calling reference), as `call` is.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_FACEGEN_MODEL_FLAG, "GetFacegenModelFlag"),
        (SET_FACEGEN_MODEL_FLAG, "SetFacegenModelFlag"),
        (GET_RACE_BODY_MODEL_PATH, "GetRaceBodyModelPath"),
        (GET_RACE_HEAD_MODEL_PATH, "GetRaceHeadModelPath"),
        (GET_RACE_FLAG, "GetRaceFlag"),
        (SET_RACE_FLAG, "SetRaceFlag"),
        (FACE_GEN_GET_NTH_PROPERTY, "FaceGenGetNthProperty"),
        (FACE_GEN_SET_NTH_PROPERTY, "FaceGenSetNthProperty"),
        (FACE_GEN_REFRESH_APPEARANCE, "FaceGenRefreshAppearance"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// SetFacegenModelFlag and GetFacegenModelFlag: the flag (0 to 3) is one bit of the biped model's
/// `ucFaceGenFlags` (+0x14 of the male model at +0x7C or the female at +0x9C); set by a non-zero
/// enable, cleared by zero, the other bits kept; read as 1 or 0 and echoed with the flag, the sex
/// and the result. A flag above 3, a sex above 1 or a weapon: the result 0, nothing written, no echo.
#[test]
fn facegen_model_flags_are_bits_of_the_biped_model() {
    let mut e = engine(true);
    let printed = console_on(&mut e);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 1, armor);
    let set = |e: &mut Engine, flag: i32, female: i32, enable: i32| {
        call(
            e,
            SET_FACEGEN_MODEL_FLAG,
            &[form(1), int(flag), int(female), int(enable)],
        )
        .1
    };
    let get = |e: &mut Engine, flag: i32, female: i32| {
        call(
            e,
            GET_FACEGEN_MODEL_FLAG,
            &[form(1), int(flag), int(female)],
        )
        .1
    };

    assert_eq!(set(&mut e, 2, 1, 1), 1.0);
    assert_eq!(set(&mut e, 0, 1, 7), 1.0);
    assert_eq!(e.mem.u8(armor + 0xb0), 0b101);
    assert_eq!(e.mem.u8(armor + 0x90), 0, "the male model is untouched");
    assert_eq!(get(&mut e, 2, 1), 1.0);
    assert_eq!(get(&mut e, 1, 1), 0.0);
    assert_eq!(get(&mut e, 2, 0), 0.0);
    assert_eq!(set(&mut e, 2, 1, 0), 1.0);
    assert_eq!(e.mem.u8(armor + 0xb0), 0b001);
    assert_eq!(set(&mut e, 3, 0, 1), 1.0);
    assert_eq!(e.mem.u8(armor + 0x90), 0b1000);

    let echoed = printed.borrow().clone();
    assert_eq!(echoed.len(), 3);
    assert_eq!(echoed[0].0, b"GetFacegenModelFlag %i %i >> %.f");
    assert_eq!((echoed[0].1[0], echoed[0].1[1]), (2, 1));
    assert_eq!(double_at(&echoed[0].1, 2), 1.0);
    assert_eq!(double_at(&echoed[1].1, 2), 0.0);

    for (flag, female) in [(4, 0), (-1, 0), (0, 2), (0, -1)] {
        assert_eq!(get(&mut e, flag, female), 0.0, "{flag} {female}");
        assert_eq!(set(&mut e, flag, female, 1), 0.0, "{flag} {female}");
    }
    assert_eq!(e.mem.u8(armor + 0xb0), 0b001);
    assert_eq!(e.mem.u8(armor + 0x90), 0b1000);
    assert_eq!(printed.borrow().len(), 3, "no echo for a failure");

    let weapon = new_form(&mut e, 0x388, crate::commands::fn_form::VTBL_WEAPON, WEAP);
    script_ref(&mut e, 2, weapon);
    let (_, r) = call(
        &mut e,
        SET_FACEGEN_MODEL_FLAG,
        &[form(2), int(0), int(0), int(1)],
    );
    assert_eq!(r, 0.0);
    let (_, r) = call(&mut e, GET_FACEGEN_MODEL_FLAG, &[form(2), int(0), int(0)]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 3);
}

/// GetRaceFlag answers the flags masked with the bit (the flag's own value, as JohnnyGuitar's
/// `raceFlags & 1 << bit`), a bit counted as `shl` does (33 is 1), and echoes it; SetRaceFlag sets
/// or clears the bit and answers 1. Not a race: 0 and nothing written.
#[test]
fn race_flags_are_masked_and_set() {
    let mut e = engine(true);
    let printed = console_on(&mut e);
    let race = new_form(&mut e, 0x4d0, VTBL_RACE, RACE);
    script_ref(&mut e, 1, race);
    e.mem.set_u32(race + 0x70, 0x8000_0001);

    let get = |e: &mut Engine, bit: i32| call(e, GET_RACE_FLAG, &[form(1), int(bit)]).1;
    assert_eq!(get(&mut e, 0), 1.0);
    assert_eq!(get(&mut e, 1), 0.0);
    assert_eq!(get(&mut e, 31), 2_147_483_648.0);
    assert_eq!(get(&mut e, 32), 1.0, "the count's low five bits");
    assert_eq!(get(&mut e, 33), 0.0);
    let echoed = printed.borrow().clone();
    assert_eq!(echoed[2].0, b"GetRaceFlag >> %.f");
    assert_eq!(double_at(&echoed[2].1, 0), 2_147_483_648.0);

    let set =
        |e: &mut Engine, bit: i32, on: i32| call(e, SET_RACE_FLAG, &[form(1), int(bit), int(on)]).1;
    assert_eq!(set(&mut e, 4, 1), 1.0);
    assert_eq!(e.mem.u32(race + 0x70), 0x8000_0011);
    assert_eq!(set(&mut e, 0, 0), 1.0);
    assert_eq!(e.mem.u32(race + 0x70), 0x8000_0010);
    assert_eq!(set(&mut e, 36, 5), 1.0);
    assert_eq!(e.mem.u32(race + 0x70), 0x8000_0010);
    assert_eq!(set(&mut e, 35, 5), 1.0);
    assert_eq!(e.mem.u32(race + 0x70), 0x8000_0018);

    let lines = printed.borrow().len();
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    assert_eq!(call(&mut e, GET_RACE_FLAG, &[form(2), int(0)]).1, 0.0);
    assert_eq!(
        call(&mut e, SET_RACE_FLAG, &[form(2), int(0), int(1)]).1,
        0.0
    );
    assert_eq!(printed.borrow().len(), lines);
}

/// A race whose models answer `GetModel` (vtable +0x14) with the path at the model's +4, the
/// head model `id` of the sex at +0xB0 + 0xC0 * sex + 0x18 * id and the body model at +0x338 +
/// 0x48 * sex + 0x18 * id.
fn race_with_models(e: &mut Engine) -> (u32, u32) {
    const GET_MODEL_STAND_IN: u32 = 0x0fff_0030;
    e.register(GET_MODEL_STAND_IN, |e, a| e.mem.u32(a[0] + 4).into_ret());
    let model_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(model_vtable + 0x14, GET_MODEL_STAND_IN);
    let race = new_form(e, 0x4d0, VTBL_RACE, RACE);
    let paths = [
        (0x200, &b"Characters\\_Male\\EyeLeft.nif"[..]),
        (0xb0, b"Characters\\_Male\\Head.nif"),
        (0x3b0, b"Characters\\_Male\\HandRight.nif"),
    ];
    for (at, text) in paths {
        let buffer = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(buffer, text);
        e.mem.set_u32(race + at, model_vtable);
        e.mem.set_u32(race + at + 4, buffer);
    }
    // Models with a vtable and no path.
    e.mem.set_u32(race + 0x338, model_vtable);
    e.mem.set_u32(race + 0xb0 + 0x18, model_vtable);
    (race, model_vtable)
}

/// GetRaceHeadModelPath and GetRaceBodyModelPath: the model's `GetModel` path as the string
/// result, echoed with the id and the sex (the body command in 5.28's `GetRaceModelPath` text).
/// A race, an id out of range (8 head, 3 body) or sex above 1, a model without a path or not a
/// race: no string, the result 0, no echo.
#[test]
fn race_model_paths_are_strings() {
    let mut e = engine(true);
    let printed = console_on(&mut e);
    let (race, _) = race_with_models(&mut e);
    script_ref(&mut e, 1, race);
    let text = |e: &Engine, id: f64| nvse::vars::string(e, id as u32).expect("a string");

    let (_, r) = call(&mut e, GET_RACE_HEAD_MODEL_PATH, &[form(1), int(6), int(1)]);
    assert_eq!(text(&e, r), b"Characters\\_Male\\EyeLeft.nif");
    let (_, r) = call(&mut e, GET_RACE_HEAD_MODEL_PATH, &[form(1), int(0), int(0)]);
    assert_eq!(text(&e, r), b"Characters\\_Male\\Head.nif");
    let (_, r) = call(&mut e, GET_RACE_BODY_MODEL_PATH, &[form(1), int(2), int(1)]);
    assert_eq!(text(&e, r), b"Characters\\_Male\\HandRight.nif");

    let echoed = printed.borrow().clone();
    assert_eq!(echoed.len(), 3);
    assert_eq!(echoed[0].0, b"GetRaceHeadModelPath %i %i >> %s");
    assert_eq!((echoed[0].1[0], echoed[0].1[1]), (6, 1));
    assert_eq!(
        e.mem.cstr(echoed[0].1[2]),
        b"Characters\\_Male\\EyeLeft.nif"
    );
    assert_eq!(echoed[2].0, b"GetRaceModelPath %i %i >> %s");
    assert_eq!((echoed[2].1[0], echoed[2].1[1]), (2, 1));

    for (opcode, id, female) in [
        (GET_RACE_HEAD_MODEL_PATH, 8, 0),
        (GET_RACE_HEAD_MODEL_PATH, 0, 2),
        (GET_RACE_HEAD_MODEL_PATH, -1, 0),
        (GET_RACE_HEAD_MODEL_PATH, 1, 0),
        (GET_RACE_BODY_MODEL_PATH, 3, 0),
        (GET_RACE_BODY_MODEL_PATH, 0, 2),
        (GET_RACE_BODY_MODEL_PATH, 0, 0),
    ] {
        let (_, r) = call(&mut e, opcode, &[form(1), int(id), int(female)]);
        assert_eq!(r, 0.0, "{opcode:#x} {id} {female}");
    }
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    let (_, r) = call(&mut e, GET_RACE_HEAD_MODEL_PATH, &[form(2), int(0), int(0)]);
    assert_eq!(r, 0.0);
    assert_eq!(printed.borrow().len(), 3, "no echo for a failure");
}

/// An actor base and the exe's facegen data of it (`TESNPC_GetFaceGenData`, `thiscall`), which
/// answers `data` for it.
fn npc_with_facegen(e: &mut Engine, data: u32) -> u32 {
    let npc = new_form(e, 0x1d0, VTBL_NPC, NPC);
    e.register_double(0x0060_1800, move |_, a| {
        assert_eq!(a, [npc]);
        data.into_ret()
    });
    npc
}

/// FaceGenGetNthProperty: the list (0 to 2) and the property go to the exe's getter as
/// (data, (property - list % 2) / 2, list % 2, property), its `ST0` float is the result and is
/// echoed with two decimals. An actor base that is not an NPC, a list of 3 or an NPC without facegen
/// data: the result 0, the getter not called, no echo.
#[test]
fn facegen_nth_property_is_read_through_the_exe() {
    let mut e = engine(true);
    let printed = console_on(&mut e);
    let data = e.mem.alloc(0x100);
    let npc = npc_with_facegen(&mut e, data);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let c = calls.clone();
    e.register_double(0x0065_2230, move |_, a| {
        c.borrow_mut().push(a.to_vec());
        Ret {
            st0: 1.25,
            ..Ret::default()
        }
    });
    script_ref(&mut e, 1, npc);

    let (_, r) = call(
        &mut e,
        FACE_GEN_GET_NTH_PROPERTY,
        &[form(1), int(1), int(5)],
    );
    assert_eq!(r, 1.25);
    let (_, r) = call(
        &mut e,
        FACE_GEN_GET_NTH_PROPERTY,
        &[form(1), int(2), int(7)],
    );
    assert_eq!(r, 1.25);
    assert_eq!(*calls.borrow(), [[data, 2, 1, 5], [data, 3, 0, 7]]);
    let echoed = printed.borrow().clone();
    assert_eq!(echoed[0].0, b"GetFaceGenNthProperty %.2f");
    assert_eq!(double_at(&echoed[0].1, 0), 1.25);

    let (_, r) = call(
        &mut e,
        FACE_GEN_GET_NTH_PROPERTY,
        &[form(1), int(3), int(0)],
    );
    assert_eq!(r, 0.0);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    let (_, r) = call(
        &mut e,
        FACE_GEN_GET_NTH_PROPERTY,
        &[form(2), int(0), int(0)],
    );
    assert_eq!(r, 0.0);
    let bare = new_form(&mut e, 0x1d0, VTBL_NPC, NPC);
    e.register_double(0x0060_1800, |_, _| 0u32.into_ret());
    script_ref(&mut e, 3, bare);
    let (_, r) = call(
        &mut e,
        FACE_GEN_GET_NTH_PROPERTY,
        &[form(3), int(0), int(0)],
    );
    assert_eq!(r, 0.0);
    assert_eq!(calls.borrow().len(), 2);
    assert_eq!(printed.borrow().len(), 2);
}

/// FaceGenSetNthProperty: the exe's setter gets (data, (property - list % 2) / 2, list, property,
/// the float's bits); the result 1 and `SetFaceGenNthProperty called` echoed. Not an NPC, a list
/// of 3 or an NPC without facegen data: the result 0, the setter not called, no echo.
#[test]
fn facegen_nth_property_is_set_through_the_exe() {
    let mut e = engine(true);
    let printed = console_on(&mut e);
    let data = e.mem.alloc(0x100);
    let npc = npc_with_facegen(&mut e, data);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let c = calls.clone();
    e.register_double(0x0065_2320, move |_, a| {
        c.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    script_ref(&mut e, 1, npc);

    let (_, r) = call(
        &mut e,
        FACE_GEN_SET_NTH_PROPERTY,
        &[form(1), int(1), int(5), num(0.5)],
    );
    assert_eq!(r, 1.0);
    let (_, r) = call(
        &mut e,
        FACE_GEN_SET_NTH_PROPERTY,
        &[form(1), int(2), int(7), num(-2.0)],
    );
    assert_eq!(r, 1.0);
    assert_eq!(
        *calls.borrow(),
        [
            [data, 2, 1, 5, 0.5f32.to_bits()],
            [data, 3, 2, 7, (-2.0f32).to_bits()]
        ]
    );
    assert_eq!(printed.borrow().len(), 2);
    assert_eq!(printed.borrow()[0].0, b"SetFaceGenNthProperty called");

    let (_, r) = call(
        &mut e,
        FACE_GEN_SET_NTH_PROPERTY,
        &[form(1), int(3), int(0), num(1.0)],
    );
    assert_eq!(r, 0.0);
    let armor = new_form(&mut e, 0x190, VTBL_ARMOR, ARMO);
    script_ref(&mut e, 2, armor);
    let (_, r) = call(
        &mut e,
        FACE_GEN_SET_NTH_PROPERTY,
        &[form(2), int(0), int(0), num(1.0)],
    );
    assert_eq!(r, 0.0);
    let bare = new_form(&mut e, 0x1d0, VTBL_NPC, NPC);
    e.register_double(0x0060_1800, |_, _| 0u32.into_ret());
    script_ref(&mut e, 3, bare);
    let (_, r) = call(
        &mut e,
        FACE_GEN_SET_NTH_PROPERTY,
        &[form(3), int(0), int(0), num(1.0)],
    );
    assert_eq!(r, 0.0);
    assert_eq!(calls.borrow().len(), 2);
    assert_eq!(printed.borrow().len(), 2);
}

/// FaceGenRefreshAppearance: on a calling reference whose `IsCharacter` (vtable +0x218) answers
/// true, the exe's refresh (`008D3FA0`) is called on it and the result is 1; on another reference
/// or none: 0, no refresh.
#[test]
fn facegen_refresh_calls_the_exe_for_a_character() {
    let mut e = engine(true);
    const YES: u32 = 0x0fff_0040;
    const NO: u32 = 0x0fff_0044;
    e.register(YES, |_, _| 1u32.into_ret());
    e.register(NO, |_, _| 0u32.into_ret());
    let refreshed = Rc::new(RefCell::new(Vec::new()));
    let r = refreshed.clone();
    e.register_double(0x008d_3fa0, move |_, a| {
        r.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let character_vtable = e.mem.alloc(0x300);
    e.mem.set_u32(character_vtable + 0x218, YES);
    let other_vtable = e.mem.alloc(0x300);
    e.mem.set_u32(other_vtable + 0x218, NO);
    let character = new_form(&mut e, 0x100, character_vtable, 0x3b);
    let other = new_form(&mut e, 0x100, other_vtable, 0x3a);

    assert_eq!(
        call_on(&mut e, FACE_GEN_REFRESH_APPEARANCE, character, &[]).1,
        1.0
    );
    assert_eq!(*refreshed.borrow(), [[character]]);
    assert_eq!(
        call_on(&mut e, FACE_GEN_REFRESH_APPEARANCE, other, &[]).1,
        0.0
    );
    assert_eq!(call_on(&mut e, FACE_GEN_REFRESH_APPEARANCE, 0, &[]).1, 0.0);
    assert_eq!(refreshed.borrow().len(), 1);
}
