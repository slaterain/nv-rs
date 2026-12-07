//! What the systems' tests and their commands' tests share: JohnnyGuitar installed answering
//! "installed" with the game functions the systems call stood in, forms built in the test, and the
//! script's reference list a form argument names.

use crate::test_support::{self, SCRIPT};
use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The stand-ins a form's vtable slots call: true, false.
pub const TRUE_FN: u32 = 0x0f10_0000;
pub const FALSE_FN: u32 = 0x0f10_0010;

/// `test_support::engine(installed)` with the game's heap stood in (each allocation a fresh block,
/// each free logged in the answer), the exe's data pages the systems read mapped, and the two
/// slot stand-ins.
pub fn engine(installed: bool) -> (Engine, Rc<RefCell<Vec<u32>>>) {
    let mut e = test_support::engine(installed);
    for page in [0x011a_0000u32, 0x011c_a000, 0x011f_6000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    let freed = Rc::new(RefCell::new(Vec::new()));
    let log = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        log.borrow_mut().push(a[1]);
        Ret::default()
    });
    e.register(TRUE_FN, |_, _| 1u32.into_ret());
    e.register(FALSE_FN, |_, _| 0u32.into_ret());
    (e, freed)
}

/// A vtable whose `IsReference` (+0xF0) and `IsActor` (+0x100) answer as given.
pub fn class(e: &mut Engine, reference: bool, actor: bool) -> u32 {
    let vtable = e.mem.alloc(0x200);
    let answer = |yes: bool| if yes { TRUE_FN } else { FALSE_FN };
    e.mem.set_u32(vtable + 0xf0, answer(reference));
    e.mem.set_u32(vtable + 0x100, answer(actor));
    vtable
}

/// A form of `vtable`, form type `kind` and id `id`, with room for a reference's fields.
pub fn form(e: &mut Engine, vtable: u32, kind: u8, id: u32) -> u32 {
    let form = e.mem.alloc(0x100);
    e.mem.set_u32(form, vtable);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// The script's reference list holding `forms`: argument `r(1)` names the first.
pub fn refs(e: &mut Engine, forms: &[u32]) {
    let mut node = SCRIPT + 0x44;
    for (i, &form) in forms.iter().enumerate() {
        let var = e.mem.alloc(0x10);
        e.mem.set_u32(var + 8, form);
        e.mem.set_u32(node, var);
        let next = if i + 1 < forms.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// A form argument: reference `index` (from 1) of the script's list.
pub fn r(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A `BSSimpleList` of `items` (its first node answered).
pub fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let first = e.mem.alloc(8);
    let mut node = first;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    first
}

/// The text at a guest address.
pub fn text(e: &Engine, at: u32) -> Vec<u8> {
    e.mem.cstr(at)
}
