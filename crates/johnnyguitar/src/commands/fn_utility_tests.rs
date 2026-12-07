//! Tests of `fn_utility`'s commands, called through their records.

use super::*;
use crate::test_support::*;

/// A form with JohnnyGuitar's getter in its class's +0x130 and a name in the store.
fn named_form(e: &mut Engine, id: u32, name: &[u8]) -> u32 {
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0x130, crate::GETTER);
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, id);
    engine_core::editor_ids::store(e).add_name(form, name);
    engine_core::editor_ids::store(e).map_insert(form, name);
    form
}

/// EditorIDToFormID: the id of the form the name names (case-blind, through the wrap at
/// 0x483A00), in the result's low word; 0 for an unknown name.
#[test]
fn editor_id_to_form_id_finds_the_form() {
    let mut e = engine(true);
    named_form(&mut e, 0x0001_5a3b, b"DocMitchellRef");
    let (_, r) = call(&mut e, EDITOR_ID_TO_FORM_ID, &[s(b"docmitchellref")]);
    assert_eq!(r.to_bits() as u32, 0x0001_5a3b);
    let (_, r) = call(&mut e, EDITOR_ID_TO_FORM_ID, &[s(b"NoSuchForm")]);
    assert_eq!(r.to_bits() as u32, 0);
}

/// IsDLLLoaded: 0 for the names mods ask about, with the optional flag or without.
#[test]
fn is_dll_loaded_answers_no() {
    let mut e = engine(true);
    for args in [
        vec![s(b"d3dx9_38")],
        vec![s(b"client")],
        vec![s(b"nvhr_avx"), int(1)],
    ] {
        assert_eq!(call(&mut e, IS_DLL_LOADED, &args), (1, 0.0));
    }
}

/// GameGetSecondsPassed: the game timer's +0xC over the global at 011AC3A0 (the exe's 007013E0,
/// stood in here by its body).
#[test]
fn seconds_passed_reads_the_game_timer() {
    let mut e = engine(true);
    e.register(SECONDS_PASSED, |e, a| {
        (e.mem.f32(a[0] + 0xc) / 2.0).into_ret()
    });
    if !e.mem.is_mapped(GAME_TIMER) {
        e.map(GAME_TIMER & !0xfff, 0x1000);
    }
    e.mem.set_f32(GAME_TIMER + 0xc, 3.0);
    let (_, r) = call(&mut e, GAME_GET_SECONDS_PASSED, &[]);
    assert_eq!(r, 1.5);
}

/// GetTimePlayed: the clock less the deferred start's, as milliseconds, seconds or minutes.
#[test]
fn time_played_counts_from_the_deferred_start() {
    let mut e = engine(true);
    let clock = std::rc::Rc::new(std::cell::Cell::new(1_000u32));
    let c = clock.clone();
    e.register_double(TICK_COUNT, move |_, _| c.get().into_ret());
    deferred_init(&mut e);
    clock.set(121_000);
    assert_eq!(call(&mut e, GET_TIME_PLAYED, &[int(0)]).1, 120_000.0);
    assert_eq!(call(&mut e, GET_TIME_PLAYED, &[int(1)]).1, 120.0);
    assert_eq!(call(&mut e, GET_TIME_PLAYED, &[int(2)]).1, 2.0);
    assert_eq!(call(&mut e, GET_TIME_PLAYED, &[int(3)]).1, 0.0);
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (GET_EDITOR_ID, "GetEditorID"),
        (NULL_ARGS, "NullArgs"),
        (GET_TIME_PLAYED, "GetTimePlayed"),
        (EDITOR_ID_TO_FORM_ID, "EditorIDToFormID"),
        (GET_PIP_BOY_MODE, "GetPipBoyMode"),
        (GET_FORM_OVERRIDE_INDEX, "GetFormOverrideIndex"),
        (IS_DLL_LOADED, "IsDLLLoaded"),
        (GAME_GET_SECONDS_PASSED, "GameGetSecondsPassed"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// GetTimePlayed in console mode echoes the result alone (`%f`, 5.28's text) through the console
/// (`ConsoleManager::Print`); a kind other than 0 to 2 leaves the result as the call found it, and
/// that is what is echoed.
#[test]
fn time_played_echoes_the_result_alone() {
    let mut e = engine(true);
    e.register_double(TICK_COUNT, |_, _| 61_000u32.into_ret());
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut()
            .push((a[0], e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    assert_eq!(call(&mut e, GET_TIME_PLAYED, &[int(1)]).1, 61.0);
    // Another kind: the result is not written (here a value the caller left in it).
    let words = line(&mut e, GET_TIME_PLAYED, &[int(5)]);
    e.mem.set_f64(RESULT, 7.5);
    let execute = e
        .mem
        .u32(nvse::table::record_of(&e, GET_TIME_PLAYED) + 0x18);
    e.call(execute, &words);
    assert_eq!(e.mem.f64(RESULT), 7.5);
    assert_eq!(
        printed.borrow().as_slice(),
        &[
            (console, b"%f".to_vec(), 61.0),
            (console, b"%f".to_vec(), 7.5)
        ]
    );
}

/// Real threads: the start is made at the install, so a thread's engine (made from main's
/// afterwards) counts from the start the deferred start wrote on main, not from 0.
#[test]
fn a_threads_engine_shares_the_start() {
    let mut e = engine(true);
    let mut thread = Engine::new();
    e.share_slots_for_test(&mut thread);
    let clock = std::rc::Rc::new(std::cell::Cell::new(1_000u32));
    for engine in [&mut e, &mut thread] {
        let c = clock.clone();
        engine.register_double(TICK_COUNT, move |_, _| c.get().into_ret());
    }
    deferred_init(&mut e);
    clock.set(121_000);
    assert_eq!(time_played(&mut thread, 1), Some(120.0));
}
