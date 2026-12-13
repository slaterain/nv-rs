//! The console captured, for this file's command tests.

use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The console's prints: each format and the argument words it takes.
pub type Printed = Rc<RefCell<Vec<(String, Vec<u32>)>>>;

/// Captures the console's prints (`ConsoleManager::Print`), with the running line from the console
/// or not.
pub fn capture(e: &mut Engine, console_line: bool) -> Printed {
    if console_line {
        e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    }
    let console = e.mem.alloc(0x10);
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Printed::default();
    let log = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let format = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
        // One word for each conversion, a second for each double.
        let count = format.matches('%').count() + format.matches(".2f").count();
        let words = (0..count as u32).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        log.borrow_mut().push((format, words));
        Ret::default()
    });
    printed
}
