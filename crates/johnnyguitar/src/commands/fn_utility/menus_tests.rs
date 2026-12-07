//! Tests of `menus`' commands, called through their records with the game functions they call
//! stood in.

use super::*;
use crate::test_support::{call, engine, int, line, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// Each call of the game functions at `addrs`, in order: the address and the words it got.
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

fn record(e: &mut Engine, addrs: &[u32]) -> Log {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    for &addr in addrs {
        let l = log.clone();
        e.register_double(addr, move |_, a| {
            l.borrow_mut().push((addr, a.to_vec()));
            Ret::default()
        });
    }
    log
}

/// Calls the command with `preset` in the result: the result after it.
fn run(e: &mut Engine, opcode: u32, preset: f64) -> f64 {
    let words = line(e, opcode, &[]);
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (IS_LEVEL_UP_MENU_ENABLED, "IsLevelUpMenuEnabled"),
        (EXIT_GAME_ALT, "ExitGameAlt"),
        (UPDATE_CROSSHAIR_PROMPT, "UpdateCrosshairPrompt"),
        (ROLL_CREDITS, "RollCredits"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// IsLevelUpMenuEnabled reads ToggleLevelUpMenu's switch: 1 by default, 0 once the menu is
/// turned off, 1 again once it is turned on; each answer echoed `IsLevelUpMenuEnabled >> %.f` in
/// console mode.
#[test]
fn the_level_up_menu_switch_is_read_and_echoed() {
    let mut e = engine(true);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    let console = e.mem.alloc(0x10);
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let log = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        log.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    assert_eq!(call(&mut e, IS_LEVEL_UP_MENU_ENABLED, &[]).1, 1.0);
    call(
        &mut e,
        crate::commands::fn_gameplay::menus_hud::TOGGLE_LEVEL_UP_MENU,
        &[int(0)],
    );
    assert_eq!(call(&mut e, IS_LEVEL_UP_MENU_ENABLED, &[]).1, 0.0);
    level_up::set_shown(&mut e, true);
    assert_eq!(call(&mut e, IS_LEVEL_UP_MENU_ENABLED, &[]).1, 1.0);
    let text = b"IsLevelUpMenuEnabled >> %.f".to_vec();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(text.clone(), 1.0), (text.clone(), 0.0), (text, 1.0)]
    );
}

/// RollCredits makes the credits menu with no arguments; the result 0.
#[test]
fn the_credits_menu_is_made() {
    let mut e = engine(true);
    let calls = record(&mut e, &[CREDITS_MENU_CREATE]);
    assert_eq!(run(&mut e, ROLL_CREDITS, 9.0), 0.0);
    assert_eq!(calls.borrow().as_slice(), &[(CREDITS_MENU_CREATE, vec![])]);
}

/// UpdateCrosshairPrompt rebuilds the HUD's information for the reference with no arguments; the
/// result 0.
#[test]
fn the_crosshair_prompt_is_refreshed() {
    let mut e = engine(true);
    let calls = record(&mut e, &[REFRESH_INFO_FOR_REF]);
    assert_eq!(run(&mut e, UPDATE_CROSSHAIR_PROMPT, 9.0), 0.0);
    assert_eq!(calls.borrow().as_slice(), &[(REFRESH_INFO_FOR_REF, vec![])]);
}

/// ExitGameAlt closes the console and then chooses the main menu; the result is not written.
#[test]
fn exiting_closes_the_console_then_chooses_the_main_menu() {
    let mut e = engine(true);
    let calls = record(&mut e, &[CLOSE_CONSOLE, CHOOSE_MAIN_MENU]);
    assert_eq!(run(&mut e, EXIT_GAME_ALT, 9.0), 9.0);
    assert_eq!(
        calls.borrow().as_slice(),
        &[(CLOSE_CONSOLE, vec![]), (CHOOSE_MAIN_MENU, vec![])]
    );
}
