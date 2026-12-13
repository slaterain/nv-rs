//! The differential tests of the `tesscript.rs` functions of the scripts family
//! (`engine_typed::scripts::tesscript`) against their translations: the `ScriptLocals`
//! constructors, destructors, reset and both save formats, the `Script` form's constructors and
//! copy, the pending-reference lists, the compile/load/save paths, and the parameter reader's
//! numeric id helpers.
//!
//! What stands in: the game's list, save/load stream, buffer and form helpers (by address), and
//! the virtual slots the code calls.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::{self, tesscript};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Where a case's answers for the stand-ins live (the stand-ins read them from memory).
const CONFIG: u32 = 0x0300_0000;
/// A page of the exe's data the code reads: the save/load game global and its byte.
const SAVE_PAGE: u32 = 0x011d_e000;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;

/// A BSSimpleList of `items` (nodes of two words; an empty list is one zeroed node).
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    if items.is_empty() {
        return e.mem.alloc(8);
    }
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// A `ScriptLocals` with these lists and effect data.
fn locals_raw(e: &mut Engine, actions: u32, variables: u32, effect: u32) -> u32 {
    let this = e.mem.alloc(0x14);
    e.mem.set_u32(this + 8, actions);
    e.mem.set_u32(this + 0xc, variables);
    e.mem.set_u32(this + 0x10, effect);
    this
}

/// A `SCRIPT_LOCAL`: id, value, integer flag.
fn variable(e: &mut Engine, id: u32, value: f64, integer: u32) -> u32 {
    let v = e.mem.alloc(0x18);
    e.mem.set_u32(v, id);
    e.mem.set_f64(v + 8, value);
    e.mem.set_u8(v + 0x10, integer as u8);
    v
}

/// The list helpers as the game's: remove the head, add at the head (taking over another list's
/// head value), append, remove an item, contains.
fn pop_first(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let node = e.mem.u32(this + 4);
    if node == 0 {
        e.mem.set_u32(this, 0);
        return ret(0);
    }
    let value_1 = e.mem.u32(node + 4);
    e.mem.set_u32(this + 4, value_1);
    let value_2 = e.mem.u32(node);
    e.mem.set_u32(this, value_2);
    ret(0)
}

fn add_head(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let other = a[1];
    let incoming = e.mem.u32(other);
    if incoming == 0 {
        return ret(0);
    }
    if e.mem.u32(this) != 0 {
        let node = e.mem.alloc(8);
        let value_3 = e.mem.u32(this);
        e.mem.set_u32(node, value_3);
        let value_4 = e.mem.u32(this + 4);
        e.mem.set_u32(node + 4, value_4);
        e.mem.set_u32(this + 4, node);
    }
    e.mem.set_u32(this, incoming);
    ret(0)
}

fn add_tail(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let item = e.mem.u32(a[1]);
    if item == 0 {
        return ret(0);
    }
    let mut node = this;
    loop {
        let next = e.mem.u32(node + 4);
        if next == 0 {
            break;
        }
        node = next;
    }
    if e.mem.u32(node) != 0 {
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, item);
        e.mem.set_u32(node + 4, new);
    } else {
        e.mem.set_u32(node, item);
    }
    ret(0)
}

fn remove_item(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let wanted = e.mem.u32(a[1]);
    if e.mem.u32(this) == wanted {
        e.call(0x0063_f7b0, &args![this]);
        return ret(0);
    }
    let mut node = this;
    while e.mem.u32(node + 4) != 0 {
        let next = e.mem.u32(node + 4);
        if e.mem.u32(next) == wanted {
            let value_5 = e.mem.u32(next + 4);
            e.mem.set_u32(node + 4, value_5);
            return ret(0);
        }
        node = next;
    }
    ret(0)
}

fn contains_item(e: &mut Engine, a: &[u32]) -> Ret {
    let wanted = e.mem.u32(a[1]);
    let mut node = a[0];
    while node != 0 {
        if e.mem.u32(node) == wanted {
            return ret(1);
        }
        node = e.mem.u32(node + 4);
    }
    ret(0)
}

fn clear_list(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], 0);
    e.mem.set_u32(a[0] + 4, 0);
    ret(0)
}

fn list_count(e: &mut Engine, a: &[u32]) -> Ret {
    let mut count = 0;
    let mut node = a[0];
    while node != 0 {
        count += 1;
        node = e.mem.u32(node + 4);
    }
    ret(count)
}

/// The world every ScriptLocals case has: the exe's globals, the list helpers and the
/// allocator/free doubles (so the heap stays put).
fn locals_world(e: &mut Engine) {
    e.map(CONFIG, 0x1000);
    e.map(SAVE_PAGE, 0x1000);
    e.register(0x0063_f7b0, pop_first);
    e.register(0x005a_e3d0, add_head);
    e.register(0x0090_5820, add_tail);
    e.register(0x0090_5330, remove_item);
    e.register(0x005f_65d0, contains_item);
    e.register(0x0047_0470, clear_list);
    e.register(0x005a_e380, list_count);
    e.register(0x0096_a2d0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0046_ffb0, |_, _| ret(0));
    e.register(0x0047_02f0, |_, _| ret(0));
    e.register(0x0040_1030, |_, _| ret(0));
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
}

#[test]
fn scripts_locals_construct() {
    Diff::new(entry!(
        0x005a_8b80,
        tesscript::script_locals_construct(
            Ptr<tesscript::ScriptLocals>,
        ) -> Ptr<tesscript::ScriptLocals>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[])
    .setup(|e, _| {
        let this = e.mem.alloc(0x14);
        for i in 0..5 {
            e.mem.set_u32(this + 4 * i, 0x1111_2222);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// Which list a case gives: none (0), two items (1) or an empty one (2).
fn some_list(e: &mut Engine, which: u32) -> u32 {
    match which {
        0 => 0,
        1 => {
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            list(e, &[first, second])
        }
        _ => list(e, &[]),
    }
}

#[test]
fn scripts_locals_destructor() {
    Diff::new(entry!(
        0x005a_8bc0,
        tesscript::fn_005a8bc0(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_8c00, 0x005a_8c90])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        locals_world(e);
        let actions = some_list(e, case.word(0));
        let variables = some_list(e, (case.word(0) + 1) % 3);
        let effect = if case.word(1) != 0 { e.mem.alloc(8) } else { 0 };
        vec![locals_raw(e, actions, variables, effect)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_locals_free_lists() {
    Diff::new(entry!(
        0x005a_8c00,
        tesscript::fn_005a8c00(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        let actions = some_list(e, case.word(0));
        vec![locals_raw(e, actions, 0, 0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_8c90,
        tesscript::fn_005a8c90(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        let variables = some_list(e, case.word(0));
        vec![locals_raw(e, 0, variables, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_locals_copy_action_list() {
    Diff::new(entry!(
        0x005a_8f40,
        tesscript::fn_005a8f40(Ptr<tesscript::ScriptLocals>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_8c00])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        locals_world(e);
        let source = e.mem.alloc(0x10);
        let this_actions = if case.word(0) == 3 || case.word(0) == 4 {
            let item = e.mem.alloc(8);
            list(e, &[item])
        } else {
            0
        };
        let this = locals_raw(e, this_actions, 0, 0);
        match case.word(0) {
            0 => {}
            1 => {
                let empty = list(e, &[]);
                e.mem.set_u32(source + 8, empty);
            }
            4 => e.mem.set_u32(source + 8, 0),
            _ => {
                let first = e.mem.alloc(8);
                let second = e.mem.alloc(8);
                e.mem.set_u32(first, 0x11);
                e.mem.set_u32(first + 4, 0x22);
                e.mem.set_u32(second, 0x33);
                e.mem.set_u32(second + 4, 0x44);
                let items = list(e, &[first, second]);
                e.mem.set_u32(source + 8, items);
            }
        }
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_save_file_name_word() {
    Diff::new(entry!(
        0x005a_9460,
        tesscript::fn_005a9460(Ptr) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x1c4, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_variable_is_referenced() {
    Diff::new(entry!(
        0x005a_9480,
        tesscript::fn_005a9480(Ptr<tesscript::ScriptLocals>, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        let master = e.mem.alloc(0x54);
        let objects = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
        e.mem.set_u32(objects[0] + 0xc, 1);
        e.mem.set_u32(objects[1] + 0xc, 2);
        let items = list(e, &objects);
        e.mem.set_u32(master + 0x44, items);
        let this = locals_raw(e, 0, 0, 0);
        if case.word(1) != 0 {
            e.mem.set_u32(this, master);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The vtable of a form and the function its type-name slot answers.
const NAME_SLOT_FN: u32 = 0x00ff_3010;

/// A form of `kind` with a vtable whose type-name slot answers `NAME_SLOT_FN`.
fn form_with_name(e: &mut Engine, kind: u8) -> u32 {
    let form = e.mem.alloc(0x60);
    e.mem.set_u8(form + 4, kind);
    let vtable = e.mem.alloc(0x140);
    for slot in (0..0x140).step_by(4) {
        e.mem.set_u32(vtable + slot, NAME_SLOT_FN);
    }
    e.mem.set_u32(form, vtable);
    e.register(NAME_SLOT_FN, |_, _| ret(0x0050_0000));
    form
}

#[test]
fn scripts_locals_size() {
    Diff::new(entry!(
        0x005a_94f0,
        tesscript::fn_005a94f0(Ptr<tesscript::ScriptLocals>) -> u16
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_9480])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        e.mem.set_u32(SAVE_LOAD_GAME, 0x011d_e000);
        e.mem.set_u32(CONFIG, u32::from(case.word(0)));
        e.mem.set_u8(CONFIG + 4, case.word(1) as u8);
        e.register(0x0086_2110, |e, _| ret(e.mem.u32(CONFIG)));
        e.register(0x0040_8d60, |_, _| ret(CONFIG + 4));
        e.register(0x004f_d3e0, |e, _| ret(e.mem.alloc(0x20)));
        e.register(0x0048_39c0, |e, _| ret(form_with_name(e, 0x11)));
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        let master = e.mem.alloc(0x54);
        let objects = [e.mem.alloc(0x10)];
        e.mem.set_u32(objects[0] + 0xc, 1);
        let items = list(e, &objects);
        e.mem.set_u32(master + 0x44, items);
        let zero = variable(e, 0, 0.0, 0);
        let referenced = variable(e, 1, 5.0, 0);
        let plain = variable(e, 2, 7.0, 0);
        let variables = match case.word(3) {
            0 => vec![zero],
            1 => vec![zero, referenced],
            _ => vec![zero, referenced, plain],
        };
        let variables = list(e, &variables);
        let effect = if case.word(2) != 0 { e.mem.alloc(8) } else { 0 };
        let this = locals_raw(e, 0, variables, effect);
        e.mem.set_u32(this, master);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- The second half of the unit (005aa0f0 to 005acc90) ----------------------------------------

/// A stand-in for `memcpy(dest, source, size)`.
fn copy_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    let (dest, source, size) = (a[0], a[1], a[2]);
    for i in 0..size {
        let byte = e.mem.u8(source.wrapping_add(i));
        e.mem.set_u8(dest.wrapping_add(i), byte);
    }
    ret(dest)
}

/// A stand-in for `memset(ptr, value, size)`.
fn fill_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    let (dest, value, size) = (a[0], a[1] as u8, a[2]);
    for i in 0..size {
        e.mem.set_u8(dest.wrapping_add(i), value);
    }
    ret(dest)
}

/// The globals of the second half: the pending-reference lists and their lock, the fade byte,
/// the zero double, the quest delay setting and its table, counter and divisor, and the
/// process-scripts byte.
const PENDING: u32 = 0x011c_ac00;
const FADE_BYTE_PAGE: u32 = 0x011a_d000;
const DOUBLE_PAGE: u32 = 0x0101_0000;
const PROCESS_PAGE: u32 = 0x0118_c000;

/// The list, allocator, lock and global world of the second half's cases (built on
/// `locals_world`).
fn second_half_world(e: &mut Engine) {
    locals_world(e);
    e.map(PENDING, 0x200);
    e.map(FADE_BYTE_PAGE, 0x1000);
    e.map(DOUBLE_PAGE, 0x3000);
    e.map(PROCESS_PAGE, 0x1000);
    e.register(0x0045_38a0, |_, _| ret(0));
    e.register(0x0045_38c0, |_, _| ret(0));
}

#[test]
fn scripts_numeric_id_words() {
    Diff::new(entry!(
        0x005a_cc70,
        tesscript::script_put_numeric_id_in_double(u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let id = e.mem.alloc(8);
        let value = e.mem.alloc(8);
        e.mem.set_u32(id, case.word(0));
        e.mem.set_u32(id + 4, 0xaaaa_aaaa);
        e.mem.set_u64(value, 0x1111_2222_3333_4444);
        e.register(0x0040_1460, copy_bytes);
        vec![id, value]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005a_cc90, tesscript::fn_005acc90(u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 0x8765_4321, 0xffff_ffff])])
        .setup(|e, case| {
            let id = e.mem.alloc(8);
            let value = e.mem.alloc(8);
            e.mem.set_u32(id, 0xbbbb_bbbb);
            e.mem.set_u32(value, case.word(0));
            e.mem.set_u32(value + 4, 0xcccc_cccc);
            e.register(0x0040_1460, copy_bytes);
            vec![id, value]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_process_scripts_byte() {
    Diff::new(entry!(
        0x005a_c730,
        tesscript::script_set_process_scripts(u8)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 0x7f])])
    .setup(|e, case| {
        e.map(PROCESS_PAGE, 0x1000);
        e.mem.set_u8(0x0118_c685, 0x55);
        case.words()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_c740,
        tesscript::script_get_process_scripts() -> u8
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[])
    .setup(|e, _| {
        e.map(PROCESS_PAGE, 0x1000);
        e.mem.set_u8(0x0118_c685, 0xa5);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_construct() {
    Diff::new(entry!(
        0x005a_a0f0,
        tesscript::script_script(Ptr<tesscript::Script>) -> Ptr<tesscript::Script>
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_a220])
    .inputs(&[])
    .setup(|e, _| {
        locals_world(e);
        e.register(0x0048_3370, |e, a| {
            e.mem.set_u32(a[0] + 4, 0x11);
            ret(0)
        });
        e.register(0x004f_15a0, |e, a| {
            e.mem.set_u8(a[0] + 4, a[1] as u8);
            ret(0)
        });
        e.register(0x0040_3d30, fill_bytes);
        let this = e.mem.alloc(0x54);
        for i in 0..(0x54 / 4) {
            e.mem.set_u32(this + i * 4, 0xdead_beef);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_fields_init() {
    Diff::new(entry!(
        0x005a_a220,
        tesscript::fn_005aa220(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[])
    .setup(|e, _| {
        locals_world(e);
        e.register(0x004f_15a0, |e, a| {
            e.mem.set_u8(a[0] + 4, a[1] as u8);
            ret(0)
        });
        e.register(0x0040_3d30, fill_bytes);
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, 1);
        let this = e.mem.alloc(0x54);
        for i in 0..(0x54 / 4) {
            e.mem.set_u32(this + i * 4, 0xdead_beef);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// A `Script` with data, text, and one item in each list.
fn script_with_lists(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x54);
    let data = e.mem.alloc(8);
    e.mem.set_u32(this + 0x30, data);
    let text = e.mem.alloc(8);
    e.mem.set_u32(this + 0x2c, text);
    let first = e.mem.alloc(0x20);
    let second = e.mem.alloc(0x20);
    let variables = list(e, &[first, second]);
    move_list(e, this + 0x4c, variables);
    let object = e.mem.alloc(0x10);
    let objects = list(e, &[object]);
    e.mem.set_u32(this + 0x44, objects);
    this
}

#[test]
fn scripts_script_destructor_body() {
    Diff::new(entry!(
        0x005a_a1a0,
        tesscript::fn_005aa1a0(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_a2a0, 0x005a_a2e0, 0x005a_a350, 0x005a_a3f0])
    .inputs(&[])
    .setup(|e, _| {
        second_half_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        e.register(0x0048_3630, |_, _| ret(0));
        vec![script_with_lists(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_deleting_destructor() {
    Diff::new(entry!(
        0x005a_a170,
        tesscript::fn_005aa170(Ptr<tesscript::Script>, u32) -> Ptr<tesscript::Script>
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[
        0x005a_a1a0,
        0x005a_a2a0,
        0x005a_a2e0,
        0x005a_a350,
        0x005a_a3f0,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        e.register(0x0048_3630, |_, _| ret(0));
        vec![script_with_lists(e), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_free_variable_list() {
    Diff::new(entry!(
        0x005a_a2e0,
        tesscript::fn_005aa2e0(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x0061_cb30, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let variables = some_list(e, case.word(0));
        move_list(e, this + 0x4c, variables);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_free_reference_list() {
    Diff::new(entry!(
        0x005a_a350,
        tesscript::fn_005aa350(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_a3f0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x007d_9ec0, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let objects = some_list(e, case.word(0));
        e.mem.set_u32(this + 0x44, objects);
        if case.word(1) != 0 {
            let tls = e.tls();
            e.mem.set_u32(tls + 0x288, this);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_referenced_object_destructor() {
    Diff::new(entry!(
        0x005a_a3f0,
        tesscript::fn_005aa3f0(Ptr<tesscript::ScriptReferencedObject>, u32) -> Ptr
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x007d_9ec0, |_, _| ret(0));
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_set_compile_data() {
    Diff::new(entry!(
        0x005a_ae70,
        tesscript::script_set_compile_data(Ptr<tesscript::Script>, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_aee0])
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
        e.register(0x0040_3d30, fill_bytes);
        e.register(0x0040_1460, copy_bytes);
        let this = e.mem.alloc(0x54);
        let value_6 = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, value_6);
        let data = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(data + i * 4, 0x10 + i);
        }
        vec![this, case.word(0), data]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_calloc() {
    Diff::new(entry!(0x005a_aee0, tesscript::fn_005aaee0(u32, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 7])])
        .setup(|e, case| {
            locals_world(e);
            e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
            e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
            e.register(0x0040_3d30, fill_bytes);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_set_text() {
    Diff::new(entry!(
        0x005a_be50,
        tesscript::script_set_text(Ptr<tesscript::Script>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_aee0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x00ec_6130, |e, a| {
            let mut n = 0u32;
            while e.mem.u8(a[0] + n) != 0 {
                n += 1;
            }
            ret(n)
        });
        e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
        e.register(0x0040_3d30, fill_bytes);
        e.register(0x0040_1460, copy_bytes);
        let this = e.mem.alloc(0x54);
        if case.word(0) == 2 {
            let value_7 = e.mem.alloc(8);
            e.mem.set_u32(this + 0x2c, value_7);
        }
        let text = if case.word(0) == 0 {
            0
        } else {
            let text = e.mem.alloc(0x10);
            e.mem.set_u8(text, b'a');
            e.mem.set_u8(text + 1, b'b');
            e.mem.set_u8(text + 2, 0);
            text
        };
        vec![this, text]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_variable_name() {
    Diff::new(entry!(
        0x005a_bed0,
        tesscript::script_get_variable_name(Ptr<tesscript::Script>, u32) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x005b_5e40, |_, _| ret(0));
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let this = script_with_vtable(e, &[(0x130, TYPE_NAME_FN)]);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(first, 1);
        let value_8 = e.mem.alloc(8);
        e.mem.set_u32(first + 0x18, value_8);
        e.mem.set_u32(second, 2);
        let value_9 = e.mem.alloc(8);
        e.mem.set_u32(second + 0x18, value_9);
        let value_10 = list(e, &[first, second]);
        move_list(e, this + 0x4c, value_10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The pending-reference lists ---------------------------------------------------------------

/// The addresses of the four lists and the lock (as the translation has them).
const REFS_ENABLE: u32 = 0x011c_aca8;
const REFS_DISABLE: u32 = 0x011c_ac98;
const REFS_DELETE: u32 = 0x011c_acb8;
const REFS_FADE: u32 = 0x011c_ace8;

/// Makes the list at `at` (a `BSSimpleList` embedded in the globals) hold `items`: the head node
/// is at `at` itself, so the allocated head's contents are moved into it.
fn put_list(e: &mut Engine, at: u32, items: &[u32]) {
    let head = list(e, items);
    move_list(e, at, head);
}

/// Makes the `BSSimpleList` at `at` hold the head of `from` (a list's first node).
fn move_list(e: &mut Engine, at: u32, from: u32) {
    let (item, next) = if from == 0 {
        (0, 0)
    } else {
        (e.mem.u32(from), e.mem.u32(from + 4))
    };
    e.mem.set_u32(at, item);
    e.mem.set_u32(at + 4, next);
}

#[test]
fn scripts_pending_disabled_reference() {
    Diff::new(entry!(
        0x005a_a500,
        tesscript::script_add_pending_disabled_reference(u32, u8)
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_a630, 0x005a_a6d0])
    .inputs(&[Input::Of(&[0, 0x100, 0x200]), Input::Flag])
    .setup(|e, case| {
        second_half_world(e);
        let reference = case.word(0);
        put_list(e, REFS_ENABLE, &[reference, 0x300]);
        put_list(e, REFS_DISABLE, &[0x200]);
        put_list(e, REFS_FADE, &[0x400]);
        vec![reference, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_pending_enabled_reference() {
    Diff::new(entry!(
        0x005a_a580,
        tesscript::script_add_pending_enabled_reference(u32)
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_a680])
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        second_half_world(e);
        let reference = case.word(0);
        put_list(e, REFS_ENABLE, &[0x200]);
        put_list(e, REFS_DISABLE, &[reference, 0x300]);
        vec![reference]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_remove_delayed_reference() {
    Diff::new(entry!(
        0x005a_a5d0,
        tesscript::script_remove_delayed_script_action_reference(u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x100, 0x300])])
    .setup(|e, case| {
        second_half_world(e);
        let reference = case.word(0);
        put_list(e, REFS_ENABLE, &[reference, 0x200]);
        put_list(e, REFS_DISABLE, &[reference]);
        put_list(e, REFS_FADE, &[0x200, reference]);
        put_list(e, REFS_DELETE, &[reference, 0x400]);
        vec![reference]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_is_pending_reference() {
    Diff::new(entry!(
        0x005a_a630,
        tesscript::script_is_pending_disabled_reference(u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        second_half_world(e);
        put_list(e, REFS_DISABLE, &[0x100, 0x200]);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_a680,
        tesscript::script_is_pending_enabled_reference(u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        second_half_world(e);
        put_list(e, REFS_ENABLE, &[0x100, 0x200]);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_a6d0,
        tesscript::script_is_pending_fade_disabled_reference(u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        second_half_world(e);
        put_list(e, REFS_FADE, &[0x100, 0x200]);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

/// The vtable slots the delayed-action walk calls on a reference: the object at `+0x1D0` and the
/// target at `+0x10`.
const SLOT_OBJECT: u32 = 0x1d0;
const SLOT_TARGET: u32 = 0x10;
/// Fixed places in the configuration page of the walk's case.
const WALK_VTABLE: u32 = CONFIG + 0x300;
const WALK_OBJECT: u32 = CONFIG + 0x380;
const WALK_TARGET: u32 = CONFIG + 0x400;
const WALK_OBJECT_FN: u32 = 0x00ff_4100;
const WALK_TARGET_FN: u32 = 0x00ff_4104;

#[test]
fn scripts_run_delayed_actions() {
    Diff::new(entry!(
        0x005a_a720,
        tesscript::script_run_delayed_script_actions_on_references()
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_a8c0, 0x005a_a910])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x0057_3f40, |_, _| ret(0));
        e.register(0x0057_4400, |_, _| ret(0));
        e.register(WALK_OBJECT_FN, |_, a| {
            ret(if a[0] == CONFIG + 0x240 {
                0
            } else {
                WALK_OBJECT
            })
        });
        e.register(WALK_TARGET_FN, |_, _| ret(WALK_TARGET));
        e.mem.set_u32(WALK_VTABLE + SLOT_OBJECT, WALK_OBJECT_FN);
        e.mem.set_u32(WALK_VTABLE + SLOT_TARGET, WALK_TARGET_FN);
        for at in [CONFIG + 0x200, CONFIG + 0x240, CONFIG + 0x280] {
            e.mem.set_u32(at, WALK_VTABLE);
        }
        e.mem.set_u32(WALK_OBJECT, WALK_VTABLE);
        e.mem.set_u8(0x011a_d7b4, case.word(0) as u8);
        e.mem.set_u32(
            WALK_TARGET + 0x30,
            if case.word(1) != 0 { 0x8000 } else { 0 },
        );
        e.mem.set_f32(
            WALK_TARGET + 0xb8,
            if case.word(0) != 0 { 0.0 } else { 1.0 },
        );
        put_list(e, REFS_ENABLE, &[CONFIG + 0x200]);
        put_list(e, REFS_DISABLE, &[CONFIG + 0x280]);
        put_list(e, REFS_FADE, &[CONFIG + 0x240, CONFIG + 0x200]);
        put_list(e, REFS_DELETE, &[CONFIG + 0x280, 0]);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_save_pending_references() {
    Diff::new(entry!(
        0x005a_a930,
        tesscript::script_save_pending_references(Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x100])])
    .setup(|e, case| {
        second_half_world(e);
        put_list(e, REFS_ENABLE, &[0x100, 0x200]);
        put_list(e, REFS_DISABLE, &[0]);
        put_list(e, REFS_DELETE, &[]);
        put_list(e, REFS_FADE, &[0x300]);
        e.register(0x0086_5f20, |e, _| {
            let position = e.mem.u32(CONFIG);
            e.mem.set_u32(CONFIG, position + 4);
            ret(position)
        });
        e.register(0x0086_5df0, |e, a| {
            let position = e.mem.u32(CONFIG + 4);
            e.mem.set_u32(a[0] + position, a[1]);
            e.mem.set_u32(CONFIG + 4, position + 4);
            ret(0)
        });
        e.register(0x0086_5ff0, |e, a| {
            e.mem.set_u32(a[0] + a[2], a[1]);
            ret(0)
        });
        let buffer = e.mem.alloc(0x100);
        vec![buffer + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_load_pending_references() {
    Diff::new(entry!(
        0x005a_aaf0,
        tesscript::script_load_pending_references(Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        second_half_world(e);
        put_list(e, REFS_ENABLE, &[0x100]);
        e.register(0x0055_a2f0, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            ret(0)
        });
        e.register(0x0086_4a60, |e, a| {
            let position = e.mem.u32(CONFIG + 0x10);
            let count = e.mem.u32(a[0] + position);
            e.mem.set_u32(CONFIG + 0x10, position + 4);
            ret(count)
        });
        e.register(0x0086_48a0, |e, a| {
            let position = e.mem.u32(CONFIG + 0x14);
            let id = e.mem.u32(a[0] + position);
            e.mem.set_u32(CONFIG + 0x14, position + 4);
            ret(id)
        });
        e.register(0x0048_39c0, |e, a| ret(e.mem.u32(CONFIG + 0x18) + a[0]));
        e.register(0x00ec_43fb, |_, a| ret(a[0]));
        let buffer = e.mem.alloc(0x100);
        let base = buffer + case.word(0);
        for (i, count) in [2u32, 0, 1, 1].into_iter().enumerate() {
            e.mem.set_u32(base + i as u32 * 4, count);
        }
        for (i, id) in [0x11u32, 0x22, 0x33, 0x44].into_iter().enumerate() {
            e.mem.set_u32(base + 0x10 + i as u32 * 4, id);
        }
        e.mem.set_u32(CONFIG + 0x10, 0);
        e.mem.set_u32(CONFIG + 0x14, 0x10);
        e.mem.set_u32(CONFIG + 0x18, 0x0050_0000);
        vec![base]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_clear_pending_references() {
    Diff::new(entry!(0x005a_ae20, tesscript::fn_005aae20()))
        .family(&scripts::SCRIPTS)
        .inputs(&[])
        .setup(|e, _| {
            second_half_world(e);
            put_list(e, REFS_ENABLE, &[0x100]);
            put_list(e, REFS_DISABLE, &[0x200]);
            put_list(e, REFS_DELETE, &[0x300]);
            put_list(e, REFS_FADE, &[0x400]);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The compiler's output against the script --------------------------------------------------

/// The vtable of a `Script` whose type-name slot (`+0x130`) answers `TYPE_NAME_FN`.
const TYPE_NAME_FN: u32 = 0x00ff_3100;
const TYPE_NAME: u32 = 0x0050_0000;

/// A `Script` with a vtable (type name `TYPE_NAME` unless `other_name`), a header at +0x18 and
/// the two lists at +0x44/+0x4C.
fn script_for_compare(e: &mut Engine, other_name: bool) -> u32 {
    let this = e.mem.alloc(0x54);
    let vtable = e.mem.alloc(0x140);
    for slot in (0..0x140).step_by(4) {
        e.mem.set_u32(vtable + slot, TYPE_NAME_FN);
    }
    e.mem.set_u32(this, vtable);
    e.mem
        .set_u32(CONFIG + 0x710, TYPE_NAME + u32::from(other_name));
    e.register(TYPE_NAME_FN, |e, _| ret(e.mem.u32(CONFIG + 0x710)));
    this
}

/// A node list of `count` items, each a block whose first word is `base + i`.
fn item_list(e: &mut Engine, count: u32, base: u32) -> u32 {
    let mut items = Vec::new();
    for i in 0..count {
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(item, base + i);
        items.push(item);
    }
    list(e, &items)
}

#[test]
fn scripts_buffer_differs() {
    Diff::new(entry!(
        0x005a_b040,
        tesscript::fn_005ab040(Ptr<tesscript::Script>, Ptr<tesscript::ScriptCompileData>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        second_half_world(e);
        let variant = case.word(0);
        let this = script_for_compare(e, variant == 2);
        let header = this + 0x18;
        let buffer = e.mem.alloc(0x58);
        let name_text = e.mem.alloc(0x10);
        e.mem.set_u32(name_text, TYPE_NAME);
        e.mem.set_u32(buffer + 0xc, name_text);
        e.mem
            .set_u32(buffer + 0x10, if variant == 1 { 0 } else { 1 });
        let source_header = buffer + 0x28;
        let value_11 = e.mem.alloc(8);
        e.mem.set_u32(buffer + 0x20, value_11);
        e.mem.set_u32(header + 8, 4);
        e.mem
            .set_u32(source_header + 8, if variant == 3 { 5 } else { 4 });
        e.mem.set_u32(header + 4, 1);
        e.mem
            .set_u32(source_header + 4, if variant == 4 { 2 } else { 1 });
        let output = e.mem.u32(buffer + 0x20);
        let data = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, data);
        for i in 0..4 {
            e.mem.set_u8(output + i, i as u8);
            e.mem.set_u8(data + i, i as u8);
        }
        if variant == 5 {
            e.mem.set_u8(data + 2, 0x99);
        }
        let own_variables = item_list(e, if variant == 6 { 2 } else { 1 }, 0x10);
        let other_variables = item_list(e, 1, 0x10);
        if variant == 7 {
            e.mem.set_u32(other_variables, 0x99);
        }
        move_list(e, this + 0x4c, own_variables);
        e.mem.set_u32(buffer + 0x3c, other_variables);
        let own_refs = item_list(e, 1, 0x20);
        let other_refs = item_list(e, if variant == 8 { 2 } else { 1 }, 0x20);
        if variant == 9 {
            e.mem.set_u32(e.mem.u32(other_refs) + 8, 0x99);
        }
        e.mem.set_u32(this + 0x44, own_refs);
        e.mem.set_u32(buffer + 0x44, other_refs);
        e.register(0x0040_48e0, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(0x0047_4cb0, |_, _| ret(1));
        e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
        e.register(0x005a_8080, |e, a| ret(e.mem.u32(a[0] + 0x3c)));
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x005a_e380, list_count);
        e.register(0x005e_29a0, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
        });
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_compare_result_scripts() {
    Diff::new(entry!(
        0x005a_b240,
        tesscript::script_compare_result_scripts(
            Ptr<tesscript::Script>,
            Ptr<tesscript::Script>,
        ) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        second_half_world(e);
        let variant = case.word(0);
        let this = script_for_compare(e, false);
        let other = script_for_compare(e, false);
        let header = this + 0x18;
        let other_header = other + 0x18;
        e.mem.set_u32(header + 8, 4);
        e.mem
            .set_u32(other_header + 8, if variant == 1 { 5 } else { 4 });
        e.mem.set_u32(header + 4, 1);
        e.mem
            .set_u32(other_header + 4, if variant == 2 { 2 } else { 1 });
        e.mem.set_u8(header + 0x12, 1);
        e.mem
            .set_u8(other_header + 0x12, if variant == 3 { 0 } else { 1 });
        let data = e.mem.alloc(8);
        let other_data = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(other + 0x30, other_data);
        for i in 0..4 {
            e.mem.set_u8(data + i, i as u8);
            e.mem.set_u8(other_data + i, i as u8);
        }
        if variant == 4 {
            e.mem.set_u8(other_data + 2, 0x99);
        }
        let text = e.mem.alloc(8);
        let other_text = e.mem.alloc(8);
        e.mem.set_u8(text, b'a');
        e.mem.set_u8(other_text, b'b');
        e.mem
            .set_u32(this + 0x2c, if variant == 6 { 0 } else { text });
        e.mem
            .set_u32(other + 0x2c, if variant == 7 { 0 } else { other_text });
        if variant == 5 || variant == 8 {
            e.mem.set_u8(other_text, b'a');
        }
        let own_refs = item_list(e, 1, 0x20);
        let other_refs = item_list(e, 1, 0x20);
        if variant == 5 {
            e.mem.set_u32(e.mem.u32(other_refs) + 8, 0x99);
        }
        e.mem.set_u32(this + 0x44, own_refs);
        e.mem.set_u32(other + 0x44, other_refs);
        e.register(0x0055_b980, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
        e.register(0x00ec_6130, |e, a| {
            let mut n = 0u32;
            while e.mem.u8(a[0] + n) != 0 {
                n += 1;
            }
            ret(n)
        });
        e.register(0x0046_9880, |e, a| {
            let mut i = 0u32;
            loop {
                let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
                if x != y {
                    break ret(1u32);
                }
                if x == 0 {
                    break ret(0u32);
                }
                i += 1;
            }
        });
        vec![this, if variant == 0 { 0 } else { other }]
    })
    .run()
    .assert_same();
}

// ---- The script's lists, copies and record ------------------------------------------------------

#[test]
fn scripts_init_item_entry() {
    Diff::new(entry!(
        0x005a_b7d0,
        tesscript::fn_005ab7d0(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005a_b400])
    .inputs(&[Input::Of(&[0, 0x100])])
    .setup(|e, _| {
        e.map(CONFIG, 0x1000);
        e.register(0x0040_13e0, |_, _| ret(1));
        vec![e.mem.alloc(0x54)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_copy_reference_objects() {
    Diff::new(entry!(0x005a_b7f0, tesscript::fn_005ab7f0(u32, u32, u32)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x005a_b8b0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            second_half_world(e);
            e.register(0x0040_37b0, |_, _| ret(0));
            e.register(0x0050_1c10, |_, _| ret(0));
            let items: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x10)).collect();
            let source = match case.word(0) {
                0 => 0,
                1 => list(e, &[]),
                n => list(e, &items[..n as usize]),
            };
            let destination = e.mem.alloc(8);
            vec![source, destination, 0x99]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_reference_object_copy() {
    Diff::new(entry!(
        0x005a_b8b0,
        tesscript::fn_005ab8b0(
            Ptr<tesscript::ScriptReferencedObject>,
            Ptr<tesscript::ScriptReferencedObject>,
        ) -> Ptr<tesscript::ScriptReferencedObject>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x0040_37b0, |_, _| ret(0));
        e.register(0x0050_1c10, |_, _| ret(0));
        let this = e.mem.alloc(0x10);
        let source = e.mem.alloc(0x10);
        e.mem.set_u32(source + 8, case.word(0));
        e.mem.set_u32(source + 0xc, 0x33);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_copy_variables() {
    Diff::new(entry!(0x005a_b930, tesscript::fn_005ab930(u32, u32, u32)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            second_half_world(e);
            e.register(0x005e_2910, |_, a| ret(a[0]));
            let items: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x20)).collect();
            let source = match case.word(0) {
                0 => 0,
                1 => list(e, &[]),
                n => list(e, &items[..n as usize]),
            };
            let destination = e.mem.alloc(8);
            vec![source, destination, 0x99]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_form_save_and_header_chunk() {
    Diff::new(entry!(
        0x005a_bd70,
        tesscript::fn_005abd70(Ptr<tesscript::Script>, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x100, 0x1ff])])
    .setup(|e, case| {
        e.register(0x0048_3d20, |_, a| ret(a[1] & 0xff));
        vec![e.mem.alloc(0x54), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_bd90,
        tesscript::fn_005abd90(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(CONFIG, 0x1000);
        e.mem.set_u32(CONFIG + 0x714, case.word(0));
        e.register(0x0048_55a0, |_, _| ret(0));
        e.register(0x0048_3710, |_, _| ret(0));
        e.register(0x0040_1500, |e, _| ret(e.mem.u32(CONFIG + 0x714)));
        e.register(0x0041_4220, |_, _| ret(0));
        e.register(0x0048_5990, |_, _| ret(0));
        e.register(0x0048_5680, |_, _| ret(0));
        vec![e.mem.alloc(0x54)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_be00,
        tesscript::script_save_result_script(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(CONFIG, 0x1000);
        e.mem.set_u32(CONFIG + 0x714, case.word(0));
        e.register(0x0040_1500, |e, _| ret(e.mem.u32(CONFIG + 0x714)));
        e.register(0x0041_4220, |_, _| ret(0));
        e.register(0x0048_5990, |_, _| ret(0));
        vec![e.mem.alloc(0x54)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_local_copy() {
    Diff::new(entry!(
        0x005a_c150,
        tesscript::fn_005ac150(
            Ptr<tesscript::ScriptLocal>,
            Ptr<tesscript::ScriptLocal>,
        ) -> Ptr<tesscript::ScriptLocal>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x18);
        let source = e.mem.alloc(0x18);
        e.mem.set_u32(source, case.word(0));
        e.mem.set_u8(source + 0x10, case.word(0) as u8);
        e.mem.set_u64(
            source + 8,
            match case.word(0) {
                0 => 0x3ff0_0000_0000_0000,
                1 => 0x7ff0_0000_0000_0001,
                2 => 0xbff8_0000_0000_0000,
                _ => 0xfff8_0000_0012_3456,
            },
        );
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_build_locals() {
    Diff::new(entry!(
        0x005a_c020,
        tesscript::fn_005ac020(Ptr<tesscript::Script>) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_c150])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let items: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x20)).collect();
        let value_12 = list(e, &items);
        move_list(e, this + 0x4c, value_12);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_make_locals_of_script() {
    Diff::new(entry!(
        0x005a_bf60,
        tesscript::fn_005abf60(Ptr<tesscript::Script>) -> Ptr<tesscript::ScriptLocals>
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_c020, 0x005a_c150])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let items: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x20)).collect();
        let value_13 = list(e, &items);
        move_list(e, this + 0x4c, value_13);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_find_variable() {
    Diff::new(entry!(
        0x005a_c6a0,
        tesscript::script_find_variable(Ptr<tesscript::Script>, u32, Ptr) -> u8
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        locals_world(e);
        e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
        let this = e.mem.alloc(0x54);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(first, 1);
        e.mem.set_u8(first + 0x10, 1);
        e.mem.set_u32(first + 0x18, 0x0300_1000);
        e.mem.set_u32(second, 2);
        e.mem.set_u32(second + 0x18, 0x0300_2000);
        let value_14 = list(e, &[first, second]);
        move_list(e, this + 0x4c, value_14);
        let name = match case.word(0) {
            0 => 0,
            1 => 0x0300_1000,
            _ => 0x0300_2000,
        };
        let out = e.mem.alloc(4);
        vec![this, name, out]
    })
    .run()
    .assert_same();
}

// ---- The script record's load ------------------------------------------------------------------

/// A vtable of 0x140 bytes whose slots answer the given stand-ins.
fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x140);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    vtable
}

/// A `Script` with a vtable whose named slots answer stand-ins.
fn script_with_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let this = e.mem.alloc(0x54);
    let vtable = vtable_with(e, slots);
    e.mem.set_u32(this, vtable);
    this
}

/// Where the file's chunks live.
const FILE: u32 = CONFIG + 0x500;

/// Fills the file at `FILE`: record type, chunk types (terminated by 0), sizes, values and the
/// data bytes each chunk reads.
fn build_file(
    e: &mut Engine,
    record_type: u32,
    chunks: &[u32],
    sizes: &[u32],
    values: &[u32],
    data: &[u8],
) {
    e.mem.set_u32(FILE, record_type);
    e.mem.set_u32(FILE + 4, 0);
    for (i, chunk) in chunks.iter().enumerate() {
        e.mem.set_u32(FILE + 8 + i as u32 * 4, *chunk);
    }
    for (i, size) in sizes.iter().enumerate() {
        e.mem.set_u32(FILE + 0x28 + i as u32 * 4, *size);
    }
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(FILE + 0x48 + i as u32 * 4, *value);
    }
    for (i, byte) in data.iter().enumerate() {
        e.mem.set_u8(FILE + 0x100 + i as u32, *byte);
    }
}

/// The `TESFile` stand-ins over the file at `FILE`.
fn register_file(e: &mut Engine, big_endian: u32) {
    e.register(0x0047_2660, |e, _| ret(e.mem.u32(FILE)));
    e.register(0x0047_26b0, |e, _| {
        let i = e.mem.u32(FILE + 4);
        ret(e.mem.u32(FILE + 8 + i * 4))
    });
    e.register(0x0040_1660, |e, _| {
        let i = e.mem.u32(FILE + 4);
        ret(e.mem.u32(FILE + 0x28 + i * 4))
    });
    e.register(0x0047_27f0, |e, a| {
        let i = e.mem.u32(FILE + 4);
        let value_15 = e.mem.u32(FILE + 0x48 + i * 4);
        e.mem.set_u32(a[1], value_15);
        ret(0)
    });
    e.register(0x0047_2890, |e, a| {
        let i = e.mem.u32(FILE + 4);
        let chunk = e.mem.u32(FILE + 0x28 + i * 4);
        let size = if a[2] != 0 { a[2].min(chunk) } else { chunk };
        for j in 0..size {
            let byte = e.mem.u8(FILE + 0x100 + j);
            e.mem.set_u8(a[1] + j, byte);
        }
        ret(0)
    });
    e.register(0x0047_26f0, |e, _| {
        let i = e.mem.u32(FILE + 4) + 1;
        e.mem.set_u32(FILE + 4, i);
        ret(u32::from(e.mem.u32(FILE + 8 + i * 4) != 0))
    });
    e.mem.set_u32(FILE + 0x200, big_endian);
    e.register(0x0040_1680, |e, _| ret(e.mem.u32(FILE + 0x200)));
    e.register(0x0089_1170, |_, _| ret(0x0100_0000));
}

#[test]
fn scripts_script_load() {
    const SET_EDITOR: u32 = 0x00ff_5100;
    const LOAD_BOUNDS: u32 = 0x00ff_5104;
    Diff::new(entry!(
        0x005a_b9f0,
        tesscript::script_load(Ptr<tesscript::Script>, Ptr) -> bool
    ))
    .family_with_doubles(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_aee0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        second_half_world(e);
        let variant = case.word(0);
        let this = script_with_vtable(
            e,
            &[
                (0x130, TYPE_NAME_FN),
                (0x134, SET_EDITOR),
                (0xe0, LOAD_BOUNDS),
            ],
        );
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let value_16 = list(e, &[]);
        e.mem.set_u32(this + 0x44, value_16);
        let value_17 = list(e, &[]);
        move_list(e, this + 0x4c, value_17);
        e.register(SET_EDITOR, |e, a| {
            let value_18 = e.mem.u8(a[1]);
            e.mem.set_u8(CONFIG + 0x740, value_18);
            ret(0)
        });
        e.register(LOAD_BOUNDS, |_, _| ret(0));
        e.register(0x0048_5110, |_, _| ret(0));
        e.register(0x0041_4220, |_, _| ret(0));
        e.register(0x0050_0910, |_, a| ret(a[0]));
        e.register(0x005e_28b0, |_, a| ret(a[0]));
        e.register(0x005e_2a20, |_, _| ret(0));
        e.register(0x0040_37f0, |_, _| ret(0));
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x005b_5e40, |_, _| ret(0));
        e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
        e.register(0x0040_3d30, fill_bytes);
        let data = [b'h', b'e', b'l', b'l', b'o', 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        match variant {
            0 | 8 => build_file(e, 0x11, &[0x5248_4353, 0], &[0x14], &[], &data),
            1 => build_file(e, 0x11, &[0x4449_4445, 0x444e_424f, 0], &[6, 8], &[], &data),
            2 => build_file(e, 0x11, &[0x4453_4c53, 0x5256_4353, 0], &[8, 6], &[], &data),
            3 => build_file(
                e,
                0x11,
                &[0x4f52_4353, 0x5652_4353, 0],
                &[4, 4],
                &[0x1234, 0x5678],
                &data,
            ),
            4 => build_file(
                e,
                0x11,
                &[0x4144_4353, 0x4d41_4e52, 0xdead_beef, 0],
                &[8, 4, 4],
                &[0x9],
                &data,
            ),
            5 => build_file(e, 0x11, &[0], &[], &[], &data),
            6 => build_file(e, 0x5, &[0], &[], &[], &data),
            _ => build_file(
                e,
                0x11,
                &[0x4449_4445, 0x4144_4353, 0x4f52_4353, 0],
                &[6, 8, 4],
                &[0x77],
                &data,
            ),
        }
        register_file(e, u32::from(variant == 8));
        vec![this, FILE]
    })
    .run()
    .assert_same();
}

// ---- CopyResultScript and Init -----------------------------------------------------------------

#[test]
fn scripts_copy_result_script() {
    Diff::new(entry!(
        0x005a_a420,
        tesscript::script_copy_result_script(Ptr<tesscript::Script>, Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[
        0x005a_a350,
        0x005a_a2e0,
        0x005a_a3f0,
        0x005a_b8b0,
        0x005a_aee0,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x0040_1460, copy_bytes);
        e.register(0x0040_3d30, fill_bytes);
        e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0055_b980, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
        e.register(0x00ec_6130, |e, a| {
            let mut n = 0u32;
            while e.mem.u8(a[0] + n) != 0 {
                n += 1;
            }
            ret(n)
        });
        e.register(0x0040_13e0, |_, _| ret(1));
        e.register(0x0048_4ab0, |_, _| ret(0));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        e.register(0x0040_37b0, |_, _| ret(0));
        e.register(0x0050_1c10, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let value_19 = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, value_19);
        let value_20 = list(e, &[]);
        e.mem.set_u32(this + 0x44, value_20);
        let value_21 = list(e, &[]);
        move_list(e, this + 0x4c, value_21);
        let other = e.mem.alloc(0x54);
        e.mem.set_u32(other + 0x18 + 8, 4);
        let value_22 = e.mem.alloc(8);
        e.mem.set_u32(other + 0x30, value_22);
        let value_23 = e.mem.alloc(8);
        e.mem.set_u32(other + 0x2c, value_23);
        let item_24 = e.mem.alloc(0x10);
        let value_24 = list(e, &[item_24]);
        e.mem.set_u32(other + 0x44, value_24);
        let item_25 = e.mem.alloc(0x20);
        let value_25 = list(e, &[item_25]);
        move_list(e, other + 0x4c, value_25);
        vec![this, if case.word(0) != 0 { other } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_init() {
    const INIT_ITEM: u32 = 0x00ff_5200;
    const SET_DELETED: u32 = 0x00ff_5204;
    const SET_EDITED: u32 = 0x00ff_5208;
    const SET_ALTERED: u32 = 0x00ff_520c;
    Diff::new(entry!(
        0x005a_af20,
        tesscript::script_init(Ptr<tesscript::Script>, Ptr<tesscript::ScriptCompileData>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[
        0x005a_b040,
        0x005a_ae70,
        0x005a_a350,
        0x005a_a2e0,
        0x005a_b7f0,
        0x005a_b930,
        0x005a_a3f0,
        0x005a_b8b0,
        0x005a_aee0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        second_half_world(e);
        let variant = case.word(0);
        let this = script_with_vtable(
            e,
            &[
                (0x88, INIT_ITEM),
                (0xc4, SET_DELETED),
                (0x134, SET_EDITED),
                (0xc8, SET_ALTERED),
                (0x130, TYPE_NAME_FN),
            ],
        );
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        e.register(INIT_ITEM, |_, _| ret(0));
        e.register(SET_DELETED, |e, a| {
            e.mem.set_u32(CONFIG + 0x700, a[1]);
            ret(0)
        });
        e.register(SET_EDITED, |e, a| {
            e.mem.set_u32(CONFIG + 0x704, a[1]);
            ret(0)
        });
        e.register(SET_ALTERED, |e, a| {
            e.mem.set_u32(CONFIG + 0x708, a[1]);
            ret(0)
        });
        let buffer = e.mem.alloc(0x58);
        let name_text = e.mem.alloc(8);
        e.mem.set_u32(buffer + 0xc, name_text);
        e.mem
            .set_u32(buffer + 0x10, if variant == 0 { 0 } else { 5 });
        let value_26 = e.mem.alloc(8);
        e.mem.set_u32(buffer + 0x20, value_26);
        e.mem.set_u32(
            buffer + 0x28 + 8,
            match variant {
                3 => 8,
                4 => 0,
                _ => 4,
            },
        );
        e.mem
            .set_u32(this + 0x18 + 8, if variant == 4 { 0 } else { 4 });
        let value_27 = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, value_27);
        let own_var = e.mem.alloc(0x20);
        let other_var = e.mem.alloc(0x20);
        let value_28 = list(e, &[own_var]);
        move_list(e, this + 0x4c, value_28);
        let value_29 = list(e, &[other_var]);
        e.mem.set_u32(buffer + 0x3c, value_29);
        let item_30 = e.mem.alloc(0x10);
        let value_30 = list(e, &[item_30]);
        e.mem.set_u32(this + 0x44, value_30);
        let item_31 = e.mem.alloc(0x10);
        let value_31 = list(e, &[item_31]);
        e.mem.set_u32(buffer + 0x44, value_31);
        e.register(0x0040_48e0, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.mem.set_u32(CONFIG + 0x718, u32::from(variant != 2));
        e.register(0x0047_4cb0, |e, _| ret(e.mem.u32(CONFIG + 0x718)));
        e.register(0x0040_4dc0, move |_, a| ret(u32::from(a[0] != a[1])));
        e.register(0x005a_8080, |e, a| ret(e.mem.u32(a[0] + 0x3c)));
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x005a_e380, list_count);
        e.register(0x005e_29a0, |_, _| ret(0));
        e.register(0x0040_1460, copy_bytes);
        e.register(0x0040_3d30, fill_bytes);
        e.register(0x0040_1020, |e, _| ret(e.mem.alloc(0x100)));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x10))));
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

// ---- InitItem ----------------------------------------------------------------------------------

/// A referenced-object block of the script's list: id at +8, variable id at +0xC.
fn referenced_object(e: &mut Engine, id: u32, variable_id: u32) -> u32 {
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object + 8, id);
    e.mem.set_u32(object + 0xc, variable_id);
    object
}

/// The `InitItem` world: the scope guard, the file, the form lookup and the log.
fn init_item_world(e: &mut Engine) {
    second_half_world(e);
    e.register(0x0040_4eb0, |_, _| ret(0));
    e.register(0x0040_4ee0, |_, _| ret(0));
    e.register(0x0048_4e60, |_, _| ret(0x777));
    e.register(0x0048_4f50, |e, a| {
        e.mem.set_u32(CONFIG + 0x700, a[1]);
        ret(0)
    });
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id.wrapping_add(a[1]));
        ret(0)
    });
    e.register(0x0048_39c0, |_, a| {
        ret(if a[0] == 0x797 { 0 } else { a[0] + 0x1000 })
    });
    e.register(0x005b_5e40, |_, _| ret(0));
    e.register(0x0048_3710, |e, a| {
        e.mem.set_u32(CONFIG + 0x704, a[0]);
        ret(0)
    });
    e.register(0x0048_4ab0, |e, a| {
        e.mem.set_u32(CONFIG + 0x708, a[1]);
        ret(0)
    });
    e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register(0x0040_3e20, |_, _| ret(CONFIG + 0x600));
    e.register(0x0079_2760, |_, _| Ret {
        st0: 0.0,
        ..Ret::default()
    });
}

#[test]
fn scripts_init_item_references() {
    Diff::new(entry!(
        0x005a_b400,
        tesscript::script_init_item(Ptr<tesscript::Script>, Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_item_world(e);
        let variant = case.word(0);
        let this = script_with_vtable(e, &[(0x130, TYPE_NAME_FN)]);
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let header = this + 0x18;
        e.mem.set_u32(header + 8, 8);
        let data = if variant == 4 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(CONFIG + 0x71c, u32::from(variant == 0));
        e.register(0x0040_13e0, |e, _| ret(e.mem.u32(CONFIG + 0x71c)));
        e.mem.set_u32(CONFIG + 0x720, u32::from(variant == 1));
        e.register(0x0040_77c0, |e, _| ret(e.mem.u32(CONFIG + 0x720)));
        let source = if variant == 1 {
            0
        } else {
            let source = e.mem.alloc(0x100);
            e.mem
                .set_u8(source + 4, if variant == 5 { 0x47 } else { 0x11 });
            source
        };
        let objects = match variant {
            2 => vec![
                referenced_object(e, 0, 0),
                referenced_object(e, 0x10, 0),
                referenced_object(e, 0x20, 0),
                referenced_object(e, 0, 3),
            ],
            3 => vec![referenced_object(e, 0x10, 0), referenced_object(e, 0, 3)],
            4 => vec![referenced_object(e, 0x10, 0)],
            _ => vec![],
        };
        e.mem.set_u32(
            header + 4,
            match variant {
                2 => 4,
                3 => 5,
                4 => 1,
                _ => 0,
            },
        );
        let value_32 = list(e, &objects);
        e.mem.set_u32(this + 0x44, value_32);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_init_item_quest_delay() {
    Diff::new(entry!(
        0x005a_b400,
        tesscript::script_init_item(Ptr<tesscript::Script>, Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_item_world(e);
        let variant = case.word(0);
        let this = script_with_vtable(e, &[(0x130, TYPE_NAME_FN)]);
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let header = this + 0x18;
        e.mem.set_u8(header + 0x10, 1);
        e.mem.set_f32(this + 0x38, 1.0);
        e.mem
            .set_f32(CONFIG + 0x600, if variant == 0 { 0.0 } else { 5.0 });
        e.mem.set_f64(0x0101_1590, 8.0);
        e.mem.set_u32(
            0x011c_ad40,
            match variant {
                3 | 4 => 5,
                5 => 3,
                _ => 0,
            },
        );
        e.register(0x0040_13e0, |_, _| ret(0));
        e.register(0x0040_77c0, |_, _| ret(0));
        if variant == 2 || variant == 3 {
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x40, owner);
        }
        e.mem
            .set_f64(CONFIG + 0x728, if variant == 2 { 2.0 } else { 0.0 });
        e.register(0x0079_2760, |e, _| Ret {
            st0: e.mem.f64(CONFIG + 0x728),
            ..Ret::default()
        });
        let value_33 = list(e, &[]);
        e.mem.set_u32(this + 0x44, value_33);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        let source = e.mem.alloc(0x100);
        e.mem.set_u8(source + 4, 0x11);
        vec![this, source]
    })
    .run()
    .assert_same();
}

// ---- CompileAndRun ----------------------------------------------------------------------------

#[test]
fn scripts_compile_and_run() {
    Diff::new(entry!(
        0x005a_c400,
        tesscript::script_compile_and_run(Ptr<tesscript::Script>, u32, u32, u32)
    ))
    // The scripts family is not named: this world answers `005aedb0`
    // (`ScriptCompiler::CompilePartialScript`, a member) with a double, and a Diff may not
    // double a member of a family it names. The run it starts is the kept translation on
    // both sides.
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        second_half_world(e);
        let variant = case.word(0);
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        e.mem
            .set_u32(CONFIG + 0x724, u32::from(variant == 1 || variant == 3));
        e.register(0x005a_edb0, |e, _| ret(e.mem.u32(CONFIG + 0x724)));
        e.register(0x0056_73e0, |_, _| ret(0x1234));
        e.register(0x00ec_658f, |_, _| ret(0));
        e.register(0x0040_b460, |e, a| {
            let value = e.mem.u32(a[0]) + 1;
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x0040_19a0, |e, a| {
            let value = e.mem.u32(a[0]) - 1;
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x005e_0d20, |_, _| ret(1));
        e.register(0x0040_3d30, fill_bytes);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this + 0x18 + 8, 8);
        e.mem.set_u32(0x011c_aed0, 0);
        e.mem.set_u32(0x011c_aed8, 0);
        e.mem.set_u32(0x011c_aedc, 0);
        let mode = if variant == 1 { 1 } else { 0 };
        let reference = if variant == 1 { 0x999 } else { 0 };
        vec![this, 0x1111, mode, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_release_members() {
    Diff::new(entry!(
        0x005a_a2a0,
        tesscript::fn_005aa2a0(Ptr<tesscript::Script>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_a2e0, 0x005a_a350, 0x005a_a3f0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        let this = e.mem.alloc(0x54);
        let data = e.mem.alloc(8);
        e.mem.set_u32(this + 0x30, data);
        if case.word(0) == 2 {
            let text = e.mem.alloc(8);
            e.mem.set_u32(this + 0x2c, text);
        }
        let variables = some_list(e, case.word(0));
        move_list(e, this + 0x4c, variables);
        let objects = some_list(e, (case.word(0) + 1) % 3);
        e.mem.set_u32(this + 0x44, objects);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_fade_reference_state() {
    Diff::new(entry!(0x005a_a8c0, tesscript::fn_005aa8c0(Ptr) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x005a_a910])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            second_half_world(e);
            let this = CONFIG + 0x500;
            e.mem.set_u32(
                this + 0x30,
                match case.word(0) {
                    0 | 1 => 0,
                    _ => 0x8000,
                },
            );
            e.mem.set_u8(0x011a_d7b4, u8::from(case.word(0) != 2));
            e.mem.set_f32(
                this + 0xb8,
                match case.word(0) {
                    3 => 0.0,
                    4 => f32::NAN,
                    _ => 1.0,
                },
            );
            e.mem.set_f64(0x0101_2060, 0.0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_reference_flags() {
    Diff::new(entry!(0x005a_a910, tesscript::fn_005aa910(Ptr) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x8000, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x30, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The locals' old save format, reset and buffer save/load ------------------------------------

/// The stream counter of the old save format's cases (a word in the configuration page) and the
/// byte that says whether the save sizes are logged.
const STREAM_COUNTER: u32 = CONFIG + 0x20;
const SAVE_LOG_BYTE: u32 = CONFIG + 4;

/// The save/load game world: the stream (a counter that the reads and writes advance), the
/// block switch, the file version, the form header and the logging byte.
fn save_world(e: &mut Engine, blocks: bool, version: u8, log: bool) {
    second_half_world(e);
    e.mem.set_u32(SAVE_LOAD_GAME, 0x011d_e000);
    e.mem.set_u32(STREAM_COUNTER, CONFIG + 0x900);
    e.mem.set_u8(SAVE_LOG_BYTE, u8::from(log));
    e.mem.set_u8(0x011d_e000 + 8, version);
    e.mem.set_u32(CONFIG + 0x1c, u32::from(version));
    e.mem.set_u32(CONFIG + 0x18, u32::from(blocks));
    e.register(0x0086_2110, |e, _| ret(e.mem.u32(CONFIG + 0x18)));
    e.register(0x008d_f040, |e, _| ret(e.mem.u32(CONFIG + 0x1c)));
    e.register(0x0082_5c00, |e, _| ret(e.mem.u32(STREAM_COUNTER)));
    e.register(0x0085_79b0, |e, a| {
        let at = e.mem.u32(STREAM_COUNTER);
        for i in 0..a[2] {
            e.mem.set_u8(at + i, e.mem.u8(a[1] + i));
        }
        e.mem.set_u32(STREAM_COUNTER, at + a[2]);
        ret(0)
    });
    e.register(0x0085_79e0, |e, a| {
        let at = e.mem.u32(STREAM_COUNTER);
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, e.mem.u8(at + i));
        }
        e.mem.set_u32(STREAM_COUNTER, at + a[2]);
        ret(0)
    });
    e.register(0x0085_7a10, |e, a| {
        let at = e.mem.u32(STREAM_COUNTER);
        for i in 0..a[2] {
            e.mem.set_u8(at + i, e.mem.u8(a[1] + i));
        }
        e.mem.set_u32(STREAM_COUNTER, at + a[2]);
        ret(0)
    });
    e.register(0x0085_7aa0, |e, a| {
        let at = e.mem.u32(STREAM_COUNTER);
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, e.mem.u8(at + i));
        }
        e.mem.set_u32(STREAM_COUNTER, at + a[2]);
        ret(0)
    });
}

/// A `ScriptLocals` whose variable list is `variables` and whose master script is `master`.
fn locals_with(e: &mut Engine, variables: &[u32], master: u32) -> u32 {
    let this = e.mem.alloc(0x14);
    e.mem.set_u32(this, master);
    let items = list(e, variables);
    e.mem.set_u32(this + 0xc, items);
    this
}

#[test]
fn scripts_old_save_format() {
    Diff::new(entry!(
        0x005a_9670,
        tesscript::fn_005a9670(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_9480])
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        save_world(e, case.word(0) != 0, 0x75, case.word(1) != 0);
        e.register(0x004f_d3e0, |e, _| ret(e.mem.alloc(0x20)));
        e.register(0x0048_39c0, |e, a| ret(a[0] + 0x10));
        e.register(0x0040_1460, copy_bytes);
        let master = e.mem.alloc(0x54);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, 1);
        let objects = list(e, &[object]);
        e.mem.set_u32(master + 0x44, objects);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let vtable = vtable_with(e, &[(0x130, TYPE_NAME_FN)]);
        e.mem.set_u32(master, vtable);
        let zero = variable(e, 0, 0.0, 0);
        let referenced = variable(e, 1, 5.0, 0);
        let plain = variable(e, 2, 7.0, 0);
        let variables = match case.word(2) {
            0 => vec![zero],
            1 => vec![zero, referenced],
            _ => vec![zero, referenced, plain],
        };
        let this = locals_with(e, &variables, master);
        let effect = if case.word(1) != 0 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(this + 0x10, effect);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_old_load_format() {
    Diff::new(entry!(
        0x005a_9950,
        tesscript::fn_005a9950(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let variant = case.word(0);
        save_world(
            e,
            variant != 1,
            if variant == 2 { 0x70 } else { 0x75 },
            false,
        );
        e.mem.set_u32(CONFIG + 0x24, u32::from(variant != 3));
        e.register(0x004f_d3c0, |e, _| {
            if e.mem.u32(CONFIG + 0x24) == 0 {
                return ret(0);
            }
            let header = e.mem.alloc(0x20);
            e.mem.set_u32(header, 0x500);
            ret(header)
        });
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let form = e.mem.alloc(0x100);
        let form_vtable = vtable_with(e, &[(0x130, TYPE_NAME_FN)]);
        e.mem.set_u32(form, form_vtable);
        e.mem.set_u32(CONFIG + 0x2c, form);
        e.register(0x0048_39c0, |e, _| ret(e.mem.u32(CONFIG + 0x2c)));
        e.register(0x005b_5e40, |_, _| ret(0));
        e.register(0x0040_1460, copy_bytes);
        let master = e.mem.alloc(0x54);
        e.register(TYPE_NAME_FN, |_, _| ret(TYPE_NAME));
        let vtable = vtable_with(e, &[(0x130, TYPE_NAME_FN)]);
        e.mem.set_u32(master, vtable);
        let first = variable(e, 1, 0.0, 0);
        let this = locals_with(e, &[first], master);
        // The stream: a block marker and its size (with blocks), the count, the variables and
        // the effect flag.
        let mut stream = e.mem.u32(STREAM_COUNTER);
        if variant != 1 {
            e.mem.set_u32(stream, 0x424c_4f4b);
            e.mem.set_u16(
                stream + 4,
                match variant {
                    4 => 0x10,
                    5 => 0x40,
                    _ => 0x1c,
                },
            );
            stream += 6;
        }
        e.mem.set_u16(stream, 2);
        e.mem.set_u32(stream + 2, 1);
        e.mem.set_f64(stream + 6, 9.0);
        e.mem.set_u32(stream + 14, 0x8000_0002);
        e.mem.set_f64(stream + 18, 11.0);
        e.mem.set_u8(stream + 26, u8::from(variant != 0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_reset_locals() {
    Diff::new(entry!(
        0x005a_9d00,
        tesscript::fn_005a9d00(Ptr<tesscript::ScriptLocals>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_8c90, 0x005a_c150])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        let master = if case.word(0) != 0 {
            let master = e.mem.alloc(0x54);
            let first = e.mem.alloc(0x20);
            let items = list(e, &[first]);
            move_list(e, master + 0x4c, items);
            master
        } else {
            0
        };
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, master);
        let action = e.mem.alloc(8);
        let actions = list(e, &[action]);
        e.mem.set_u32(this + 8, actions);
        let variable_ = e.mem.alloc(0x18);
        let variables = list(e, &[variable_]);
        e.mem.set_u32(this + 0xc, variables);
        let effect = if case.word(1) != 0 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(this + 0x10, effect);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_clear_variable_cache() {
    Diff::new(entry!(0x005a_9d60, tesscript::fn_005a9d60()))
        .family(&scripts::SCRIPTS)
        .inputs(&[])
        .setup(|e, _| {
            let tls = e.tls();
            e.mem.set_u32(tls + 0x270, 0x11);
            e.mem.set_u32(tls + 0x274, 0x22);
            e.mem.set_u32(tls + 0x278, 0x33);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_reset_locals_with_word() {
    Diff::new(entry!(
        0x005a_a090,
        tesscript::fn_005aa090(Ptr<tesscript::ScriptLocals>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_9d00, 0x005a_8c90, 0x005a_c150])
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, case| {
        second_half_world(e);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x0061_cb30, |_, _| ret(0));
        e.register(0x007d_9ec0, |_, _| ret(0));
        e.register(0x0040_4eb0, |_, _| ret(0));
        e.register(0x0040_4ee0, |_, _| ret(0));
        let master = if case.word(0) != 0 {
            let master = e.mem.alloc(0x54);
            let first = e.mem.alloc(0x20);
            let items = list(e, &[first]);
            move_list(e, master + 0x4c, items);
            master
        } else {
            0
        };
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, master);
        let action = e.mem.alloc(8);
        let actions = list(e, &[action]);
        e.mem.set_u32(this + 8, actions);
        let variable_ = e.mem.alloc(0x18);
        let variables = list(e, &[variable_]);
        e.mem.set_u32(this + 0xc, variables);
        let effect = if case.word(1) != 0 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(this + 0x10, effect);
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The buffer's bytes and its read/write cursors (words in the configuration page).
const BUFFER: u32 = CONFIG + 0x800;
const WRITE_CURSOR: u32 = CONFIG + 0x30;
const READ_CURSOR: u32 = CONFIG + 0x34;
const SIZED_START: u32 = CONFIG + 0x38;

/// The `BGSSaveGameBuffer` stand-ins: a cursor that each write advances, the sized-value start
/// and end, the form id and the raw bytes.
fn save_buffer(e: &mut Engine) {
    e.register(0x0086_5f20, |e, _| {
        let position = e.mem.u32(WRITE_CURSOR);
        e.mem.set_u32(SIZED_START, position);
        ret(position)
    });
    e.register(0x0086_5e50, |e, a| {
        let at = e.mem.u32(WRITE_CURSOR);
        for i in 0..a[2] {
            e.mem.set_u8(at + i, e.mem.u8(a[1] + i));
        }
        e.mem.set_u32(WRITE_CURSOR, at + a[2]);
        ret(0)
    });
    e.register(0x0086_5db0, |e, a| {
        let at = e.mem.u32(WRITE_CURSOR);
        e.mem.set_u32(at, a[1]);
        e.mem.set_u32(WRITE_CURSOR, at + 4);
        ret(0)
    });
    e.register(0x0086_5ff0, |e, a| {
        e.mem.set_u32(a[2], a[1]);
        ret(0)
    });
}

/// The `BGSLoadGameBuffer` stand-ins over what `save_buffer` wrote.
fn load_buffer(e: &mut Engine, version: u8) {
    e.register(0x0086_4a60, |e, _| {
        let at = e.mem.u32(READ_CURSOR);
        e.mem.set_u32(READ_CURSOR, at + 4);
        ret(e.mem.u32(at))
    });
    e.register(0x0086_4980, |e, a| {
        let at = e.mem.u32(READ_CURSOR);
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, e.mem.u8(at + i));
        }
        e.mem.set_u32(READ_CURSOR, at + a[2]);
        ret(0)
    });
    e.register(0x0086_48e0, |e, a| {
        let at = e.mem.u32(READ_CURSOR);
        e.mem.set_u32(a[1], e.mem.u32(at));
        e.mem.set_u32(READ_CURSOR, at + 4);
        ret(0)
    });
    let vtable = vtable_with(e, &[(0x00, VERSION_FN), (0x08, REFERENCE_COUNT_FN)]);
    e.mem.set_u32(BUFFER, vtable);
    e.mem.set_u32(CONFIG + 0x3c, u32::from(version));
    e.register(VERSION_FN, |e, _| ret(e.mem.u32(CONFIG + 0x3c)));
    e.register(REFERENCE_COUNT_FN, |_, _| ret(0));
}

const VERSION_FN: u32 = 0x00ff_6100;
const REFERENCE_COUNT_FN: u32 = 0x00ff_6104;

#[test]
fn scripts_locals_save_game() {
    Diff::new(entry!(
        0x005a_9db0,
        tesscript::script_locals_save_game(Ptr<tesscript::ScriptLocals>, Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x005a_9480])
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        second_half_world(e);
        save_buffer(e);
        e.register(0x0040_1460, copy_bytes);
        e.register(0x005a_8ef0, |_, _| ret(1));
        let master = e.mem.alloc(0x54);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, 1);
        let objects = list(e, &[object]);
        e.mem.set_u32(master + 0x44, objects);
        e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        let zero = variable(e, 0, 0.0, 0);
        let referenced = variable(e, 1, 5.0, 0);
        let plain = variable(e, 2, 7.0, 0);
        let variables = match case.word(2) {
            0 => vec![zero],
            1 => vec![zero, referenced],
            _ => vec![zero, referenced, plain],
        };
        let this = locals_with(e, &variables, master);
        e.mem.set_u32(WRITE_CURSOR, BUFFER + 0x40);
        let effect = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(this + 0x10, effect);
        let actions = if case.word(1) != 0 {
            let action = e.mem.alloc(8);
            list(e, &[action])
        } else {
            0
        };
        e.mem.set_u32(this + 8, actions);
        vec![this, BUFFER]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_locals_load_game() {
    Diff::new(entry!(
        0x005a_9f20,
        tesscript::script_locals_load_game(Ptr<tesscript::ScriptLocals>, Ptr)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        second_half_world(e);
        load_buffer(e, if case.word(0) != 0 { 0x15 } else { 0x14 });
        e.register(0x0040_1460, copy_bytes);
        e.register(0x0040_b460, |e, a| {
            let value = e.mem.u32(a[0]) + 1;
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x0040_19a0, |e, a| {
            let value = e.mem.u32(a[0]) - 1;
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register(0x00ec_658f, |_, _| ret(0));
        e.register(0x00fc_b1f0, |_, _| ret(0));
        e.register(0x005e_1160, |_, _| ret(0));
        let master = e.mem.alloc(0x54);
        let zero = variable(e, 0, 0.0, 0);
        let first = variable(e, 1, 0.0, 0);
        let second = variable(e, 2, 0.0, 0);
        let this = locals_with(e, &[zero, first, second], master);
        let actions = if case.word(1) != 0 {
            let action = e.mem.alloc(8);
            let items = list(e, &[action]);
            e.mem.set_u32(this + 8, items);
            items
        } else {
            0
        };
        let _ = actions;
        // What the buffer holds, written by the save format: a count, then the variables.
        let at = BUFFER + 0x40;
        e.mem.set_u32(at, if case.word(2) != 0 { 1 } else { 2 });
        e.mem.set_u32(at + 4, 1);
        e.mem.set_f64(at + 8, 3.0);
        e.mem.set_u32(at + 16, 0x8000_0002);
        e.mem.set_u32(at + 20, 0x44);
        e.mem.set_u8(at + 24, u8::from(case.word(3) != 0));
        e.mem.set_u8(at + 25, u8::from(case.word(3) != 0));
        e.mem.set_u32(READ_CURSOR, at);
        vec![this, BUFFER]
    })
    .run()
    .assert_same();
}
