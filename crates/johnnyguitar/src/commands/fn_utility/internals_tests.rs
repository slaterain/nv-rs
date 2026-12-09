//! Tests of `internals`' commands, called through their records on memory built in the test.

use super::*;
use crate::systems::test_forms::{class, form, r, refs};
use crate::test_support::{call, int, line, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// Each print's format and the first two words of its arguments.
type Prints = Rc<RefCell<Vec<(Vec<u8>, [u32; 2])>>>;

/// The console there (`ConsoleManager::GetSingleton`), each print kept; console mode `console`.
fn console(e: &mut Engine, console: bool) -> Prints {
    e.register_double(0x005e_23f0, move |_, _| u32::from(console).into_ret());
    let manager = e.mem.alloc(0x10);
    e.register_double(0x0071_b160, move |_, _| manager.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = [e.mem.u32(a[2]), e.mem.u32(a[2] + 4)];
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// Calls the command on the calling reference `this` with `preset` in the result: the result
/// after it.
fn run_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>], preset: f64) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// An argument the reader refuses: a global by script reference 0 (none).
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (GET_JOHNNY_PATCH, "GetJohnnyPatch"),
        (ASM_BREAK, "AsmBreak"),
        (REF_ADDR, "RefAddr"),
        (GET_DEFAULT_HEAP_SIZE, "GetDefaultHeapSize"),
        (REF_ADDR_X_DATA, "RefAddrxData"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// AsmBreak does nothing: the result is not written and nothing is printed.
#[test]
fn the_debugger_break_does_nothing() {
    let (mut e, _) = crate::systems::test_forms::engine(true);
    let printed = console(&mut e, true);
    assert_eq!(run_on(&mut e, ASM_BREAK, 0, &[], 9.0), 9.0);
    assert!(printed.borrow().is_empty());
}

/// RefAddr prints the calling reference's address (out of console mode too) without reading the
/// form; without a calling reference, the form's; nothing for no form or a failed read. The
/// result is not written.
#[test]
fn ref_addr_prints_the_reference_or_the_form() {
    let (mut e, _) = crate::systems::test_forms::engine(true);
    let printed = console(&mut e, false);
    let vtable = class(&mut e, true, false);
    let reference = form(&mut e, vtable, 0x3a, 0x0001_0001);
    let other = form(&mut e, vtable, 0x3a, 0x0001_0002);
    refs(&mut e, &[other]);
    assert_eq!(run_on(&mut e, REF_ADDR, reference, &[r(1)], 9.0), 9.0);
    run_on(&mut e, REF_ADDR, 0, &[r(1)], 9.0);
    run_on(&mut e, REF_ADDR, 0, &[], 9.0);
    run_on(&mut e, REF_ADDR, 0, &[unreadable()], 9.0);
    let format = b"0x%08X".to_vec();
    let printed = printed.borrow();
    assert_eq!(printed.len(), 2);
    assert_eq!(printed[0], (format.clone(), [reference, 0]));
    assert_eq!(printed[1].0, format);
    assert_eq!(printed[1].1[0], other);
}

/// RefAddrxData prints the address of the calling reference's extra data of the type (asked of
/// `GetExtraData` on its list at +0x44), or `Not found` for a type it lacks or one of 147 or
/// more; nothing without a calling reference or for a failed read. The result is not written.
#[test]
fn ref_addr_x_data_prints_the_extra_data_or_not_found() {
    let (mut e, _) = crate::systems::test_forms::engine(true);
    let printed = console(&mut e, false);
    let vtable = class(&mut e, true, false);
    let reference = form(&mut e, vtable, 0x3a, 0x0001_0001);
    let extra = e.mem.alloc(0x10);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    e.register_double(GET_EXTRA_DATA, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        (if a[1] == 0x1c { extra } else { 0 }).into_ret()
    });
    assert_eq!(
        run_on(&mut e, REF_ADDR_X_DATA, reference, &[int(0x1c)], 9.0),
        9.0
    );
    run_on(&mut e, REF_ADDR_X_DATA, reference, &[int(0x1d)], 9.0);
    run_on(&mut e, REF_ADDR_X_DATA, reference, &[int(147)], 9.0);
    run_on(&mut e, REF_ADDR_X_DATA, 0, &[int(0x1c)], 9.0);
    run_on(&mut e, REF_ADDR_X_DATA, reference, &[unreadable()], 9.0);
    let list = reference + 0x44;
    assert_eq!(
        asked.borrow().as_slice(),
        &[vec![list, 0x1c], vec![list, 0x1d]]
    );
    let printed = printed.borrow();
    assert_eq!(printed.len(), 3);
    assert_eq!(printed[0], (b"0x%08X".to_vec(), [extra, 0]));
    assert_eq!(printed[1].0, b"Not found".to_vec());
    assert_eq!(printed[2].0, b"Not found".to_vec());
}

/// GetDefaultHeapSize answers the default heap's initial size, 0x0C800000 bytes, in megabytes
/// (200), echoed with 5.28's text in console mode only.
#[test]
fn the_default_heap_is_200_megabytes() {
    let mut e = crate::test_support::engine(true);
    let printed = console(&mut e, true);
    assert_eq!(call(&mut e, GET_DEFAULT_HEAP_SIZE, &[]).1, 200.0);
    let bits = 200.0f64.to_bits();
    assert_eq!(
        printed.borrow().as_slice(),
        &[(
            b"DefaultHeapInitialAllocMB >> `%f".to_vec(),
            [bits as u32, (bits >> 32) as u32]
        )]
    );
    let mut e = crate::test_support::engine(true);
    let printed = console(&mut e, false);
    assert_eq!(call(&mut e, GET_DEFAULT_HEAP_SIZE, &[]).1, 200.0);
    assert!(printed.borrow().is_empty());
}

/// GetJohnnyPatch: patch 1 is on; 3 to 7 (the ini fixes nv-rs does not make), 8 (`bJIPFixes`)
/// and any other number are off; each echoed `GetJohnnyPatch %d >> %d`. A failed read answers 0
/// with no echo.
#[test]
fn only_patch_1_is_on() {
    let mut e = crate::test_support::engine(true);
    let printed = console(&mut e, true);
    for (patch, on) in [
        (1, 1.0),
        (2, 0.0),
        (3, 0.0),
        (5, 0.0),
        (7, 0.0),
        (8, 0.0),
        (-1, 0.0),
    ] {
        assert_eq!(call(&mut e, GET_JOHNNY_PATCH, &[int(patch)]).1, on);
    }
    let words = line(&mut e, GET_JOHNNY_PATCH, &[unreadable()]);
    e.mem.set_f64(RESULT, 9.0);
    let execute = e
        .mem
        .u32(nvse::table::record_of(&e, GET_JOHNNY_PATCH) + 0x18);
    e.call(execute, &words);
    assert_eq!(e.mem.f64(RESULT), 0.0);
    let format = b"GetJohnnyPatch %d >> %d".to_vec();
    let printed = printed.borrow();
    assert_eq!(printed.len(), 7);
    assert_eq!(printed[0], (format.clone(), [1, 1]));
    assert_eq!(printed[1], (format.clone(), [2, 0]));
    assert_eq!(printed[5], (format.clone(), [8, 0]));
    assert_eq!(printed[6], (format, [u32::MAX, 0]));
}
