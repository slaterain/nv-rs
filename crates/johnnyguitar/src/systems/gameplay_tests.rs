//! Tests of the gameplay patches at their seams, as the translated functions ask them, and of
//! their resets by xNVSE's messages.

use super::*;
use crate::systems::test_forms::engine;
use std::cell::RefCell;
use std::rc::Rc;

/// Every seam of the gameplay patches.
const SITES: [u32; 8] = [
    level_up::SITE.addr(),
    muzzle_flash_lights::SITE.addr(),
    arrow_keys::SITE.addr(),
    combat_music::SITE.addr(),
    media_location::SITE.addr(),
    holotape::SITE.addr(),
    camera_shake::SITE.addr(),
    hud_flags::SITE.addr(),
];

/// The player (`0x11DEA3C`), the interface manager (`0x11D8A80`) and the game's shake strength
/// and time (`0x11DFED4`, `0x11DFED8`) live on these pages.
fn map_globals(e: &mut Engine) {
    for page in [0x011d_8000u32, 0x011d_e000, 0x011d_f000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
}

/// The words of each call to `addr` from here on.
fn record(e: &mut Engine, addr: u32, answer: Ret) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let log = calls.clone();
    e.register_double(addr, move |_, w| {
        log.borrow_mut().push(w.to_vec());
        answer
    });
    calls
}

/// Not installed: no seam has a handler (every one runs the exe's path), a message changes
/// nothing, and the getters give the game's values.
#[test]
fn not_installed_no_gameplay_seam_answers() {
    let (mut e, _) = engine(false);
    for at in SITES {
        assert!(e.site_owners(at).is_empty(), "{at:08x}");
        assert_eq!(e.site(at, &[0, 0, 0]), None, "{at:08x}");
    }
    on_message(&mut e, msg::NEW_GAME);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert!(level_up::shown(&e));
    assert!(!arrow_keys::disabled(&e));
    assert!(!combat_music::disabled(&e));
    assert_eq!(media_location::get(&e), None);
    assert_eq!(hud_flags::get(&e), hud_flags::DEFAULT);
    assert_eq!(muzzle_flash_lights::mode(&e), muzzle_flash_lights::START);
}

/// Installed: each seam is JohnnyGuitar's.
#[test]
fn installed_every_gameplay_seam_is_johnnyguitars() {
    let (e, _) = engine(true);
    for at in SITES {
        assert_eq!(
            e.site_owners(at),
            vec![engine_core::extend::Owner::JohnnyGuitar],
            "{at:08x}"
        );
    }
}

/// The level-up menu: shown (no answer) until switched off, then deferred; on again at a new game
/// and before a load.
#[test]
fn the_level_up_is_deferred_while_the_menu_is_off() {
    let (mut e, _) = engine(true);
    let at = level_up::SITE.addr();
    assert_eq!(e.site(at, &[]), None);
    level_up::set_shown(&mut e, false);
    assert!(e.site(at, &[]).is_some());
    on_message(&mut e, msg::PRE_LOAD_GAME);
    assert!(level_up::shown(&e));
    assert_eq!(e.site(at, &[]), None);
}

/// The arrow keys: every event (not only 1 to 4) becomes 0 while they are off; a new game puts
/// them back.
#[test]
fn every_gamepad_event_is_0_while_the_arrow_keys_are_off() {
    let (mut e, _) = engine(true);
    let at = arrow_keys::SITE.addr();
    assert_eq!(e.site(at, &[3]), None);
    arrow_keys::set_disabled(&mut e, true);
    for event in [0u32, 1, 2, 3, 4, 5, 9] {
        assert_eq!(e.site(at, &[event]), Some(0), "{event}");
    }
    on_message(&mut e, msg::NEW_GAME);
    assert_eq!(e.site(at, &[3]), None);
}

/// The combat music: "not in combat" while it is off, the game's test while it is on; kept
/// through a new game and a load.
#[test]
fn the_combat_test_answers_false_while_the_music_is_off() {
    let (mut e, _) = engine(true);
    let at = combat_music::SITE.addr();
    assert_eq!(e.site(at, &[0x4000]), None);
    combat_music::set_disabled(&mut e, true);
    assert_eq!(e.site(at, &[0x4000]), Some(0));
    on_message(&mut e, msg::NEW_GAME);
    on_message(&mut e, msg::PRE_LOAD_GAME);
    assert!(combat_music::disabled(&e));
}

/// The media location controller: the override answers the first call while set (0 too, as a
/// set override); a new game clears it.
#[test]
fn the_override_answers_for_the_players_controller() {
    let (mut e, _) = engine(true);
    let at = media_location::SITE.addr();
    assert_eq!(e.site(at, &[0x7000]), None);
    media_location::set(&mut e, 0x5150);
    assert_eq!(e.site(at, &[0x7000]), Some(0x5150));
    media_location::set(&mut e, 0);
    assert_eq!(e.site(at, &[0x7000]), Some(0));
    on_message(&mut e, msg::NEW_GAME);
    assert_eq!(e.site(at, &[0x7000]), None);
}

/// The holotape stop sound: skipped once after the flag is set, the flag cleared by the stop;
/// a load about to start clears it too.
#[test]
fn the_stop_sound_is_skipped_once_after_the_flag() {
    let (mut e, _) = engine(true);
    let at = holotape::SITE.addr();
    assert_eq!(e.site(at, &[0x700, 0]), None);
    holotape::set_no_stop_sound(&mut e, true);
    assert!(e.site(at, &[0x700, 0]).is_some());
    assert!(!holotape::no_stop_sound(&e));
    assert_eq!(e.site(at, &[0x700, 0]), None);
    holotape::set_no_stop_sound(&mut e, true);
    on_message(&mut e, msg::PRE_LOAD_GAME);
    assert!(!holotape::no_stop_sound(&e));
}

/// The controls HUD flags: 0x1514 until set, then the flags set; a new game writes 0x1514 back.
#[test]
fn the_controls_hud_flags_are_the_game_s_until_set() {
    let (mut e, _) = engine(true);
    let at = hud_flags::SITE.addr();
    assert_eq!(e.site(at, &[]), Some(0x1514));
    hud_flags::set(&mut e, 0x40);
    assert_eq!(e.site(at, &[]), Some(0x40));
    on_message(&mut e, msg::NEW_GAME);
    assert_eq!(e.site(at, &[]), Some(0x1514));
}

/// A muzzle flash with a node at +0xC and a projectile at +0x14 whose light form (+0x74) is
/// `light`, shot by `shooter`.
fn flash(e: &mut Engine, node: u32, light: u32, shooter: u32) -> u32 {
    let projectile = e.mem.alloc(0x80);
    e.mem.set_u32(projectile + 0x74, light);
    let flash = e.mem.alloc(0x20);
    e.mem.set_u32(flash + 0xc, node);
    e.mem.set_u32(flash + 0x14, projectile);
    e.mem.set_u32(flash + 0x1c, shooter);
    flash
}

/// The muzzle flash lights: the game's light making replaced (always an answer); no light from
/// the start (-1) until a new game sets 0 (every flash's); 2 only other shooters', 3 only the
/// player's, any other mode none; nothing without a node or a light form.
#[test]
fn a_muzzle_flash_light_is_made_as_the_mode_allows() {
    let (mut e, _) = engine(true);
    map_globals(&mut e);
    let player = e.mem.alloc(4);
    e.mem.set_u32(0x011d_ea3c, player);
    let made = record(&mut e, 0x0050_d810, 0x0901u32.into_ret());
    let held = record(&mut e, 0x0066_b0d0, Ret::default());
    let at = muzzle_flash_lights::SITE.addr();
    let players = flash(&mut e, 0x0800, 0x0700, player);
    let others = flash(&mut e, 0x0800, 0x0700, 0x0600);
    let lit = |e: &mut Engine, flash: u32| {
        let before = held.borrow().len();
        assert_eq!(e.site(at, &[flash]), Some(0));
        held.borrow().len() > before
    };
    assert!(!lit(&mut e, players));
    on_message(&mut e, msg::NEW_GAME);
    assert!(lit(&mut e, players) && lit(&mut e, others));
    assert_eq!(made.borrow()[0], vec![0x0700, 0, 0x0800, 1]);
    assert_eq!(held.borrow()[0], vec![players + 0x10, 0x0901]);
    for (mode, player_lit, other_lit) in [(1, false, false), (2, false, true), (3, true, false)] {
        muzzle_flash_lights::set_mode(&mut e, mode);
        assert_eq!(lit(&mut e, players), player_lit, "{mode}");
        assert_eq!(lit(&mut e, others), other_lit, "{mode}");
    }
    muzzle_flash_lights::set_mode(&mut e, 0);
    let no_node = flash(&mut e, 0, 0x0700, player);
    let no_light = flash(&mut e, 0x0800, 0, player);
    assert!(!lit(&mut e, no_node) && !lit(&mut e, no_light));
}

/// The HUD shudder requests: each mod's power, 0 dropping it; each frame in game mode the
/// strongest above 0 shakes the HUD; none in menu mode, with none or only negative or NaN ones; a new
/// game drops them all.
#[test]
fn the_strongest_hud_shudder_request_shakes_the_hud_in_game_mode() {
    let (mut e, _) = engine(true);
    map_globals(&mut e);
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_8a80, manager);
    e.mem.set_u32(manager + 0xc, 1);
    let shudders = record(&mut e, 0x0094_c3a0, Ret::default());
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    hud_shake::set(&mut e, 3, -1.0);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert!(shudders.borrow().is_empty());
    hud_shake::set(&mut e, 3, f32::NAN);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert!(shudders.borrow().is_empty());
    hud_shake::set(&mut e, 3, -1.0);
    hud_shake::set(&mut e, 4, 0.5);
    hud_shake::set(&mut e, 7, 2.0);
    assert_eq!(hud_shake::get(&e, 7), 2.0);
    assert_eq!(hud_shake::get(&e, 0xff), 0.0);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert_eq!(*shudders.borrow(), vec![vec![2.0f32.to_bits()]]);
    hud_shake::set(&mut e, 7, 0.0);
    assert_eq!(hud_shake::get(&e, 7), 0.0);
    e.mem.set_u32(manager + 0xc, 2);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert_eq!(shudders.borrow().len(), 1);
    e.mem.set_u32(manager + 0xc, 1);
    on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert_eq!(shudders.borrow()[1], vec![0.5f32.to_bits()]);
    on_message(&mut e, msg::NEW_GAME);
    assert_eq!(hud_shake::get(&e, 4), 0.0);
}

/// The camera shake: while the game's own shake runs, JohnnyGuitar's strength and time are set to
/// 0; otherwise its shake runs on them in the game's places (the game's put back after, the time
/// the shake left kept), and with something left the angles are scaled by it and the rotation
/// turned in place. Nothing without the actor's animation data. The game's code goes on (no
/// answer) either way.
#[test]
fn the_camera_shake_runs_where_the_game_s_has_nothing_left() {
    let (mut e, _) = engine(true);
    map_globals(&mut e);
    let at = camera_shake::SITE.addr();
    camera_shake::set(&mut e, 3.0, 2.0);
    assert_eq!(e.site(at, &[0x7000, 0x7100, 1]), None);
    assert_eq!(camera_shake::get(&e), (0.0, 0.0));

    camera_shake::set(&mut e, 3.0, 2.0);
    e.mem.set_f32(0x011d_fed4, 9.0);
    e.mem.set_f32(0x011d_fed8, 8.0);
    let animation = e.mem.alloc(0x100);
    e.mem.set_f32(animation + 0xd0, 0.25);
    let data = record(&mut e, 0x008b_70d0, 0u32.into_ret());
    assert_eq!(e.site(at, &[0x7000, 0x7100, 0]), None);
    assert_eq!(*data.borrow(), vec![vec![0x7000]]);
    assert_eq!(camera_shake::get(&e), (3.0, 2.0), "no animation data");

    e.register_double(0x008b_70d0, move |_, _| animation.into_ret());
    let shakes = Rc::new(RefCell::new(Vec::new()));
    let log = shakes.clone();
    e.register_double(0x008d_1b30, move |e, w| {
        log.borrow_mut()
            .push((w.to_vec(), e.mem.f32(0x011d_fed4), e.mem.f32(0x011d_fed8)));
        e.mem.set_f32(0x011d_fed8, 1.5);
        Ret {
            st0: 0.5,
            ..Ret::default()
        }
    });
    e.register_double(0x00a5_92c0, |e, w| {
        for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
            e.mem.set_f32(w[1 + i], v);
        }
        Ret::default()
    });
    let euler = record(&mut e, 0x00a5_9540, Ret::default());
    let turned = record(&mut e, 0x0043_f8d0, Ret::default());
    assert_eq!(e.site(at, &[0x7000, 0x7100, 0]), None);
    let (words, strength, time) = shakes.borrow()[0].clone();
    assert_eq!(words[0], 0.25f32.to_bits());
    assert_eq!((strength, time), (3.0, 2.0));
    assert_eq!(camera_shake::get(&e), (3.0, 1.5));
    assert_eq!((e.mem.f32(0x011d_fed4), e.mem.f32(0x011d_fed8)), (9.0, 8.0));
    let matrix = words[1];
    assert_eq!(
        euler.borrow()[0],
        vec![matrix, 0.5f32.to_bits(), 1.0f32.to_bits(), 1.5f32.to_bits()]
    );
    assert_eq!(*turned.borrow(), vec![vec![0x7100, 0x7100, matrix]]);
}
