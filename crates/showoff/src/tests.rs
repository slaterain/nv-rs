//! ShowOff's place in xNVSE's plugins, installed or not (ShowOff NVSE 1.84's `NVSEPlugin_Query`
//! and `MessageHandler`).

use super::*;
use crate::test_support::engine;
use std::cell::RefCell;
use std::rc::Rc;

/// The console's instance and print (`ConsoleManager::GetSingleton`, `ConsoleManager::Print`).
const CONSOLE_INSTANCE: u32 = 0x0071_b160;
const CONSOLE_PRINT: u32 = 0x0071_d0a0;

/// Installed: in xNVSE's list under 1.84's name and version, so `IsPluginInstalled` and
/// `GetPluginVersion` find it by that name (xNVSE compares the whole name: "ShowOff NVSE" is
/// another plugin's); its section of a co-save has its save and load callbacks (no pre-load).
#[test]
fn installed_it_is_in_xnvses_plugins() {
    let e = engine(true);
    assert!(answers_installed(&e));
    assert_eq!(
        nvse::plugins::listed(&e, b"ShowOffNVSE Plugin"),
        Some((NAME, 184))
    );
    assert_eq!(
        nvse::plugins::listed(&e, b"showoffnvse plugin"),
        Some((NAME, 184))
    );
    assert_eq!(nvse::plugins::listed(&e, b"ShowOff NVSE"), None);
    let info = nvse::commands::extender::plugin_info(&e, b"ShowOffNVSE Plugin").unwrap();
    assert_eq!((info.name, info.version), (NAME, VERSION));
    let me = nvse::plugins::by_opcode_base(&e, 0x3c93).unwrap();
    assert_eq!(me.file, "ShowOffNVSE.dll");
    assert!(me.load.is_some() && me.save.is_some() && me.pre_load.is_none());
    assert!(me.new_game.is_none());
}

/// Not installed (every preset): not in xNVSE's list, no plugin record at all.
#[test]
fn not_installed_it_is_absent() {
    let e = engine(false);
    assert!(!answers_installed(&e));
    assert_eq!(nvse::plugins::listed(&e, NAME.as_bytes()), None);
    assert!(nvse::plugins::built_ins(&e).is_empty());
}

/// The deferred start: 1.84's version line, the version as the float `184 / 100`.
#[test]
fn the_deferred_start_prints_its_version() {
    let mut e = engine(true);
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register(CONSOLE_INSTANCE, |_, _| Ret {
        eax: 0x0dea_c000,
        ..Ret::default()
    });
    e.register_double(CONSOLE_PRINT, move |e, w| {
        p.borrow_mut().push((e.mem.cstr(w[1]), e.mem.f64(w[2])));
        Ret::default()
    });
    nvse::plugins::dispatch(&mut e, nvse::plugins::msg::MAIN_GAME_LOOP, 0, 0);
    assert!(printed.borrow().is_empty());
    nvse::plugins::dispatch(&mut e, nvse::plugins::msg::DEFERRED_INIT, 0, 0);
    let printed = printed.borrow();
    assert_eq!(printed.len(), 1);
    assert_eq!(printed[0].0, b"ShowOff xNVSE version: %.2f");
    assert_eq!(printed[0].1, f64::from(1.84f32));
}
