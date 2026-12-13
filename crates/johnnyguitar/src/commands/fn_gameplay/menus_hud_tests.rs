//! Tests of `menus_hud`'s commands, called through their records on memory built in the test.

use super::*;
use crate::test_support::{call, int, line, num, RESULT, SCRIPT};
use std::cell::RefCell;
use std::rc::Rc;

/// An argument the reader refuses: a global by script reference 0 (none).
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// An engine with the pages the commands read mapped and the player and interface manager unset.
fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    for page in [PLAYER & !0xfff, INTERFACE_MANAGER & !0xfff] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e
}

/// Calls the command with `preset` in the result: the result after it.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>], preset: f64) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// The words each call of the game function at `addr` got.
fn record(e: &mut Engine, addr: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    calls
}

/// The player is a block of memory.
fn player(e: &mut Engine) -> u32 {
    let player = e.mem.alloc(0x800);
    e.mem.set_u32(PLAYER, player);
    player
}

/// A Pip-Boy manager with `byte028` set and three glow nodes with flags `flags`: the manager and
/// the nodes.
fn pipboy(e: &mut Engine, flags: u32) -> (u32, [u32; 3]) {
    let interface = e.mem.alloc(0x200);
    let manager = e.mem.alloc(0x200);
    e.mem.set_u32(INTERFACE_MANAGER, interface);
    e.mem.set_u32(interface + PIPBOY_MANAGER, manager);
    e.mem.set_u8(manager + PIPBOY_BYTE_028, 1);
    let nodes = [0; 3].map(|_| e.mem.alloc(0x100));
    for (i, node) in nodes.iter().enumerate() {
        e.mem.set_u32(node + NODE_FLAGS, flags);
        e.mem
            .set_u32(manager + PIPBOY_LIGHT_GLOW + 4 * i as u32, *node);
    }
    (manager, nodes)
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (TOGGLE_LEVEL_UP_MENU, "ToggleLevelUpMenu"),
        (STOP_VATS_CAM, "StopVATSCam"),
        (TOGGLE_NTH_PIPBOY_LIGHT, "ToggleNthPipboyLight"),
        (DISABLE_MUZZLE_FLASH_LIGHTS, "DisableMuzzleFlashLights"),
        (DISABLE_MENU_ARROW_KEYS, "DisableMenuArrowKeys"),
        (ENABLE_MENU_ARROW_KEYS, "EnableMenuArrowKeys"),
        (
            SET_DISABLE_PLAYER_CONTROLS_HUD_VISIBILITY_FLAGS,
            "SetDisablePlayerControlsHUDVisibilityFlags",
        ),
        (
            SET_CAMERA_SHAKE_NO_HUD_SHUDDER,
            "SetCameraShakeNoHUDShudder",
        ),
        (SET_HUD_SHUDDER_POWER, "SetHUDShudderPower"),
        (GET_HUD_SHUDDER_POWER, "GetHUDShudderPower"),
        (GET_GRENADE_HOLD_TIME, "GetGrenadeHoldTime"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// ToggleLevelUpMenu: any value but 0 shows the menu, 0 hides it, a failed read changes nothing;
/// the result is never written.
#[test]
fn the_level_up_menu_follows_the_integer() {
    let mut e = engine();
    assert_eq!(run(&mut e, TOGGLE_LEVEL_UP_MENU, &[int(0)], 9.0), 9.0);
    assert!(!level_up::shown(&e));
    run(&mut e, TOGGLE_LEVEL_UP_MENU, &[int(5)], 9.0);
    assert!(level_up::shown(&e));
    run(&mut e, TOGGLE_LEVEL_UP_MENU, &[int(0)], 9.0);
    run(&mut e, TOGGLE_LEVEL_UP_MENU, &[unreadable()], 9.0);
    assert!(!level_up::shown(&e));
}

/// StopVATSCam: the game's `0093e770` on the player with 2 and 0; with no player, no call. The
/// result is not written.
#[test]
fn stopping_the_vats_camera_calls_the_game() {
    let mut e = engine();
    let calls = record(&mut e, STOP_VATS_CAMERA);
    assert_eq!(run(&mut e, STOP_VATS_CAM, &[], 9.0), 9.0);
    assert!(calls.borrow().is_empty());
    let player = player(&mut e);
    run(&mut e, STOP_VATS_CAM, &[], 9.0);
    assert_eq!(calls.borrow().as_slice(), &[vec![player, 2, 0]]);
}

/// ToggleNthPipboyLight: a 0 culls the glow node and a non-zero shows it, only the culled bit
/// changing; the result 1.
#[test]
fn a_pipboy_light_is_culled_or_shown() {
    let mut e = engine();
    let (_, nodes) = pipboy(&mut e, 0x8000);
    assert_eq!(
        call(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &[int(1), int(0)]),
        (1, 1.0)
    );
    assert_eq!(e.mem.u32(nodes[1] + NODE_FLAGS), 0x8001);
    assert_eq!(e.mem.u32(nodes[0] + NODE_FLAGS), 0x8000);
    assert_eq!(
        call(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &[int(1), int(7)]).1,
        1.0
    );
    assert_eq!(e.mem.u32(nodes[1] + NODE_FLAGS), 0x8000);
}

/// ToggleNthPipboyLight answers 0 and changes nothing for an index of 3 or more, a failed read, a
/// manager whose `byte028` is 0, a light without a node, and no Pip-Boy manager or interface
/// manager.
#[test]
fn a_pipboy_light_that_cannot_be_toggled_answers_0() {
    let mut e = engine();
    let (manager, nodes) = pipboy(&mut e, 0);
    e.mem.set_u32(manager + PIPBOY_LIGHT_GLOW + 8, 0);
    for args in [
        vec![int(3), int(0)],
        vec![unreadable(), int(0)],
        vec![int(2), int(0)],
    ] {
        assert_eq!(run(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &args, 9.0), 0.0);
    }
    assert_eq!(nodes.map(|n| e.mem.u32(n + NODE_FLAGS)), [0; 3]);
    e.mem.set_u8(manager + PIPBOY_BYTE_028, 0);
    assert_eq!(
        run(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &[int(0), int(0)], 9.0),
        0.0
    );
    assert_eq!(e.mem.u32(nodes[0] + NODE_FLAGS), 0);
    let interface = e.mem.u32(INTERFACE_MANAGER);
    e.mem.set_u32(interface + PIPBOY_MANAGER, 0);
    assert_eq!(
        run(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &[int(0), int(0)], 9.0),
        0.0
    );
    e.mem.set_u32(INTERFACE_MANAGER, 0);
    assert_eq!(
        run(&mut e, TOGGLE_NTH_PIPBOY_LIGHT, &[int(0), int(0)], 9.0),
        0.0
    );
}

/// DisableMuzzleFlashLights: a mode of 0 to 3 is kept, any other (or no argument, or a failed
/// read) becomes -1; the result is the mode as an unsigned integer, echoed in console mode.
#[test]
fn the_muzzle_flash_lights_mode_is_0_to_3_or_none() {
    let mut e = engine();
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    let console = e.mem.alloc(0x10);
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let log = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        log.borrow_mut().push((e.mem.cstr(a[1]), e.mem.f64(a[2])));
        Ret::default()
    });
    let cases: [(Vec<Vec<u8>>, u32); 8] = [
        (vec![int(0)], 0),
        (vec![int(2)], 2),
        (vec![int(3)], 3),
        (vec![int(4)], u32::MAX),
        (vec![int(-3)], u32::MAX),
        (vec![], u32::MAX),
        (vec![unreadable()], u32::MAX),
        (vec![int(1)], 1),
    ];
    for (args, mode) in cases {
        assert_eq!(
            run(&mut e, DISABLE_MUZZLE_FLASH_LIGHTS, &args, 9.0),
            f64::from(mode)
        );
        assert_eq!(muzzle_flash_lights::mode(&e), mode);
    }
    let text = b"DisableMuzzleFlashLights >> %.f".to_vec();
    assert_eq!(printed.borrow()[3], (text, f64::from(u32::MAX)));
    assert_eq!(printed.borrow().len(), 8);
}

/// DisableMenuArrowKeys and EnableMenuArrowKeys switch the arrow keys; the result is not written.
#[test]
fn the_arrow_keys_are_switched() {
    let mut e = engine();
    assert_eq!(run(&mut e, DISABLE_MENU_ARROW_KEYS, &[], 9.0), 9.0);
    assert!(arrow_keys::disabled(&e));
    assert_eq!(run(&mut e, ENABLE_MENU_ARROW_KEYS, &[], 9.0), 9.0);
    assert!(!arrow_keys::disabled(&e));
}

/// SetDisablePlayerControlsHUDVisibilityFlags with a flags argument keeps them and has the HUD
/// recalculated (`00771700` with 1); without one, or with a failed read, the game's flags come
/// back and the HUD is left alone.
#[test]
fn the_hud_flags_are_set_or_put_back() {
    let mut e = engine();
    let update = record(&mut e, UPDATE_HUD_STATE);
    let opcode = SET_DISABLE_PLAYER_CONTROLS_HUD_VISIBILITY_FLAGS;
    assert_eq!(run(&mut e, opcode, &[int(0x1234)], 9.0), 9.0);
    assert_eq!(hud_flags::get(&e), 0x1234);
    assert_eq!(update.borrow().as_slice(), &[vec![1]]);
    run(&mut e, opcode, &[], 9.0);
    assert_eq!(hud_flags::get(&e), hud_flags::DEFAULT);
    hud_flags::set(&mut e, 0x42);
    run(&mut e, opcode, &[unreadable()], 9.0);
    assert_eq!(hud_flags::get(&e), hud_flags::DEFAULT);
    assert_eq!(update.borrow().len(), 1);
}

/// SetCameraShakeNoHUDShudder sets the strength and the time and answers 1; a failed read answers
/// 0 and sets nothing.
#[test]
fn the_camera_shake_is_set() {
    let mut e = engine();
    let opcode = SET_CAMERA_SHAKE_NO_HUD_SHUDDER;
    assert_eq!(run(&mut e, opcode, &[num(1.5), num(2.0)], 9.0), 1.0);
    assert_eq!(camera_shake::get(&e), (1.5, 2.0));
    assert_eq!(run(&mut e, opcode, &[unreadable(), num(7.0)], 9.0), 0.0);
    assert_eq!(camera_shake::get(&e), (1.5, 2.0));
}

/// SetHUDShudderPower gives the calling script's mod (its id's top byte) a power and answers 1;
/// GetHUDShudderPower reads it, 0 for a mod that asked for none; a power of 0 takes it back.
#[test]
fn a_mod_sets_and_reads_its_hud_shudder_power() {
    let mut e = engine();
    e.mem.set_u32(SCRIPT + 0xc, 0x0100_0801);
    assert_eq!(run(&mut e, SET_HUD_SHUDDER_POWER, &[num(2.5)], 9.0), 1.0);
    assert_eq!(hud_shake::get(&e, 1), 2.5);
    assert_eq!(run(&mut e, GET_HUD_SHUDDER_POWER, &[], 9.0), 2.5);
    e.mem.set_u32(SCRIPT + 0xc, 0x0200_0801);
    assert_eq!(run(&mut e, GET_HUD_SHUDDER_POWER, &[], 9.0), 0.0);
    e.mem.set_u32(SCRIPT + 0xc, 0x0100_0801);
    run(&mut e, SET_HUD_SHUDDER_POWER, &[num(0.0)], 9.0);
    assert_eq!(run(&mut e, GET_HUD_SHUDDER_POWER, &[], 9.0), 0.0);
}

/// SetHUDShudderPower answers 0 and sets nothing for a failed read and for mod index 0xFF (whose
/// power reads 0).
#[test]
fn a_hud_shudder_power_that_cannot_be_set_answers_0() {
    let mut e = engine();
    e.mem.set_u32(SCRIPT + 0xc, 0x0100_0801);
    assert_eq!(
        run(&mut e, SET_HUD_SHUDDER_POWER, &[unreadable()], 9.0),
        0.0
    );
    assert_eq!(hud_shake::get(&e, 1), 0.0);
    e.mem.set_u32(SCRIPT + 0xc, 0xff00_0801);
    assert_eq!(run(&mut e, SET_HUD_SHUDDER_POWER, &[num(3.0)], 9.0), 0.0);
    assert_eq!(hud_shake::get(&e, 0xff), 0.0);
    assert_eq!(run(&mut e, GET_HUD_SHUDDER_POWER, &[], 9.0), 0.0);
}

/// GetGrenadeHoldTime answers the player's `timeGrenadeHeld`; 0 with no player.
#[test]
fn the_grenade_hold_time_is_the_players() {
    let mut e = engine();
    assert_eq!(run(&mut e, GET_GRENADE_HOLD_TIME, &[], 9.0), 0.0);
    let player = player(&mut e);
    e.mem.set_f32(player + TIME_GRENADE_HELD, 1.5);
    assert_eq!(run(&mut e, GET_GRENADE_HOLD_TIME, &[], 9.0), 1.5);
}
