//! Tests of user functions and lambdas (I-7), through the commands' records, with the game's
//! functions they call stood in by small test functions.

use super::call;
use super::*;
use crate::commands::test_support::*;

/// Guest memory for function scripts, their event lists and the lambdas' allocations.
const AREA: u32 = 0x0400_0000;
const FN_SCRIPT: u32 = AREA;
const FN_DATA: u32 = AREA + 0x100;
/// A bump allocator for `FormHeap_Allocate` and the event lists the stand-ins make.
const HEAP: u32 = AREA + 0x8000;
const HEAP_TOP: u32 = AREA + 0x7ffc;
/// A fake vtable for made scripts: `SetFormID` at `+0x128`.
const VTABLE: u32 = AREA + 0x7000;
const SET_FORM_ID_FN: u32 = 0x7eff_e000;

fn alloc(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.u32(HEAP_TOP).max(HEAP);
    e.mem.set_u32(HEAP_TOP, at + size.next_multiple_of(8));
    for i in 0..size {
        e.mem.set_u8(at + i, 0);
    }
    at
}

fn form_heap(e: &mut Engine, a: &[u32]) -> Ret {
    let at = alloc(e, a[0]);
    Ret {
        eax: at,
        ..Ret::default()
    }
}

/// An event list with locals 1 and 2 (`CreateEventList`); counts how many were made at
/// `AREA + 0x7f00`.
fn create_event_list(e: &mut Engine, a: &[u32]) -> Ret {
    let list = alloc(e, 0x14);
    e.mem.set_u32(list, a[0]);
    let mut prev = 0;
    for id in [2u32, 1] {
        let local = alloc(e, 0x10);
        e.mem.set_u32(local, id);
        let node = alloc(e, 8);
        e.mem.set_u32(node, local);
        e.mem.set_u32(node + 4, prev);
        prev = node;
    }
    e.mem.set_u32(list + 0xc, prev);
    let n = e.mem.u32(AREA + 0x7f00);
    e.mem.set_u32(AREA + 0x7f00, n + 1);
    Ret {
        eax: list,
        ..Ret::default()
    }
}

fn destroy_event_list(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(AREA + 0x7f04);
    e.mem.set_u32(AREA + 0x7f04, n + 1);
    Ret::default()
}

/// `LookupFormByID` over the forms the test made (their id at `+0xC`).
fn lookup(e: &mut Engine, a: &[u32]) -> Ret {
    let id = a[0];
    for form in [FN_SCRIPT, SCRIPT] {
        if id != 0 && e.mem.u32(form + 0xc) == id {
            return Ret {
                eax: form,
                ..Ret::default()
            };
        }
    }
    let mut at = HEAP;
    while at < e.mem.u32(HEAP_TOP) {
        if e.mem.u32(at) == VTABLE && e.mem.u32(at + 0xc) == id && id != 0 {
            return Ret {
                eax: at,
                ..Ret::default()
            };
        }
        at += 8;
    }
    Ret::default()
}

fn upper(_: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        eax: u32::from((a[0] as u8).to_ascii_uppercase()),
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The game's `CopyVarList` and `CopyRefList` (`005ab930`, `005ab7f0`).
const COPY_VAR_LIST: u32 = 0x005a_b930;
const COPY_REF_LIST: u32 = 0x005a_b7f0;
/// Where the copies' stand-ins note the words of their last call: three words each, then the
/// number of words passed.
const COPIED_VARS: u32 = AREA + 0x7e80;
const COPIED_REFS: u32 = AREA + 0x7e90;

/// A copy's stand-in that takes its words as the translation does (`entry!` with three words:
/// source list, destination list, destination script): fewer stop the call with the game's
/// message, as in a run (player report: an inline function given to `ar_ForEach`).
fn copy_words(e: &mut Engine, a: &[u32], note: u32) -> Ret {
    let mut i = 0;
    let words: [u32; 3] = std::array::from_fn(|_| <u32 as engine_core::abi::Arg>::take(a, &mut i));
    for (k, w) in words.iter().enumerate() {
        e.mem.set_u32(note + 4 * k as u32, *w);
    }
    e.mem.set_u32(note + 12, a.len() as u32);
    Ret::default()
}

fn copy_var_list(e: &mut Engine, a: &[u32]) -> Ret {
    copy_words(e, a, COPIED_VARS)
}

fn copy_ref_list(e: &mut Engine, a: &[u32]) -> Ret {
    copy_words(e, a, COPIED_REFS)
}

/// `Script`'s constructor: the fake vtable and the script form type.
fn script_constructor(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], VTABLE);
    e.mem.set_u8(a[0] + 4, 0x11);
    Ret {
        eax: a[0],
        ..Ret::default()
    }
}

fn set_form_id(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 0xc, a[1]);
    Ret::default()
}

/// The function body the `Script::Execute` stand-in runs: `SetFunctionValue` over the
/// expression stored at the script's data `+0x40` (a count byte and one expression); counts
/// the runs at `AREA + 0x7f08`; with a nonzero word at `AREA + 0x7f0c`, calls the script again.
fn execute(e: &mut Engine, a: &[u32]) -> Ret {
    let (script, this_obj, list, containing) = (a[0], a[1], a[2], a[3]);
    let n = e.mem.u32(AREA + 0x7f08);
    e.mem.set_u32(AREA + 0x7f08, n + 1);
    if e.mem.u32(AREA + 0x7f0c) != 0 {
        call(e, Caller::internal(script, 0, 0, vec![1, 0]));
        return Ret::default();
    }
    let data = script_data(e, script);
    let record = crate::table::record_of(e, OP_SET_FUNCTION_VALUE);
    let (params, handler) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    e.with_stack(12, |e, f| {
        e.mem.set_u32(f.addr() + 8, 0x40);
        e.call(
            handler,
            &[
                params,
                data,
                this_obj,
                containing,
                script,
                list,
                f.addr(),
                f.addr() + 8,
            ],
        );
    });
    Ret::default()
}

fn setup() -> Engine {
    let mut e = engine_with_table();
    e.map(AREA, 0x2_0000);
    // `DataHandler`'s singleton word (none: the lambda path asks it only for a run-time parent).
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(SCRIPT + 0xc, 0x0500_0d00);
    e.mem.set_u8(SCRIPT + 4, 0x11);
    e.register(0x00ec_a7f4, upper);
    e.register(0x0048_39c0, lookup);
    e.register(FORM_HEAP_ALLOCATE_FOR_TESTS, form_heap);
    e.register(CREATE_EVENT_LIST, create_event_list);
    e.register(EVENT_LIST_DESTROY, destroy_event_list);
    e.register(SCRIPT_EXECUTE, execute);
    e.register(0x005a_a0f0, script_constructor);
    e.register(COPY_VAR_LIST, copy_var_list);
    e.register(COPY_REF_LIST, copy_ref_list);
    e.register(0x0046_4d30, nothing);
    e.register(SET_FORM_ID_FN, set_form_id);
    e.mem.set_u32(VTABLE + 0x128, SET_FORM_ID_FN);
    // The block type table's entry 0x0D.
    e.mem.set_u32(FUNCTION_BLOCK_RECORD + 8, 0x0d);
    install(&mut e);
    e
}

const FORM_HEAP_ALLOCATE_FOR_TESTS: u32 = 0x0040_1000;

fn var(var_type: u8, idx: u16) -> Vec<u8> {
    let mut b = vec![b'V', var_type, 0, 0];
    b.extend_from_slice(&idx.to_le_bytes());
    b
}
fn num(v: f64) -> Vec<u8> {
    let mut b = vec![b'Z'];
    b.extend_from_slice(&v.to_le_bytes());
    b
}
fn script_ref(idx: u16) -> Vec<u8> {
    let mut b = vec![b'R'];
    b.extend_from_slice(&idx.to_le_bytes());
    b
}
fn expression(tokens: &[Vec<u8>]) -> Vec<u8> {
    let body = tokens.concat();
    let mut b = (body.len() as u16 + 2).to_le_bytes().to_vec();
    b.extend(body);
    b
}

/// A function script: `scn`, `Begin Function` with `params`, then (at data `+0x40`) the
/// `SetFunctionValue` arguments the execute stand-in runs.
fn function_script(e: &mut Engine, at: u32, data: u32, id: u32, params: &[(u16, u8)], body: &[u8]) {
    let mut d = vec![0x1d, 0, 0, 0, 0x10, 0];
    let mut block = vec![0x0d, 0, 0, 0, 0, 0, 1, params.len() as u8];
    for (idx, ty) in params {
        block.extend_from_slice(&idx.to_le_bytes());
        block.push(*ty);
    }
    d.extend_from_slice(&(block.len() as u16).to_le_bytes());
    d.extend(block);
    d.resize(0x40, 0);
    d.extend_from_slice(body);
    e.mem.write(data, &d);
    e.mem.set_u32(at + 0xc, id);
    e.mem.set_u8(at + 4, 0x11);
    e.mem.set_u32(at + 0x30, data);
    e.mem.set_u32(at + 0x20, d.len() as u32);
}

/// Runs `opcode` with `bytes` as its argument data.
fn run(e: &mut Engine, opcode: u32, bytes: &[u8]) -> f64 {
    e.mem.set_u16(DATA, opcode as u16);
    e.mem.set_u16(DATA + 2, bytes.len() as u16);
    e.mem.write(DATA + 4, bytes);
    e.mem.set_u32(OFFSET, 4);
    e.mem.set_f64(RESULT, 0.0);
    let record = crate::table::record_of(e, opcode);
    let (params, execute) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    e.call(execute, &[params, DATA, 0, 0, SCRIPT, LIST, RESULT, OFFSET]);
    e.mem.f64(RESULT)
}

/// `Call fn 3.7 2.5` on `function (int a, float b) SetFunctionValue a + b`: the int argument
/// floored, the result 5.5; the kept event list made once and reset after, its locals 0.
#[test]
fn call_passes_arguments_and_returns_the_value() {
    let mut e = setup();
    let body = [vec![1u8], expression(&[var(1, 1), var(0, 2), vec![14]])].concat();
    function_script(
        &mut e,
        FN_SCRIPT,
        FN_DATA,
        0x0500_0e00,
        &[(1, 1), (2, 0)],
        &body,
    );
    set_script_ref(&mut e, 1, FN_SCRIPT);
    let call_args = [
        vec![1u8],
        expression(&[script_ref(1)]),
        vec![2u8],
        expression(&[num(3.7)]),
        expression(&[num(2.5)]),
    ]
    .concat();
    assert_eq!(run(&mut e, OP_CALL, &call_args), 5.5);
    assert_eq!(e.mem.u32(AREA + 0x7f00), 1, "one event list made");
    assert_eq!(run(&mut e, OP_CALL, &call_args), 5.5);
    assert_eq!(e.mem.u32(AREA + 0x7f00), 1, "the kept list is reused");
    assert_eq!(
        e.mem.u32(AREA + 0x7f04),
        0,
        "the kept list is not destroyed"
    );
    // The real game (`real-results/udf3.txt`): `-3.7` and `2.5` give -1.5 (the int floored).
    let negative = [
        vec![1u8],
        expression(&[script_ref(1)]),
        vec![2u8],
        expression(&[num(-3.7)]),
        expression(&[num(2.5)]),
    ]
    .concat();
    assert_eq!(run(&mut e, OP_CALL, &negative), -1.5);
    let info = manager(&mut e).infos.get(&FN_SCRIPT).cloned().unwrap();
    assert_eq!(
        info.params,
        [
            Param {
                idx: 1,
                var_type: 1
            },
            Param {
                idx: 2,
                var_type: 0
            }
        ]
    );
    let local = event_list_variable(&e, info.event_list, 1);
    assert_eq!(e.mem.f64(local + 8), 0.0, "reset after the call");
    assert!(manager(&mut e).stack.is_empty());
}

/// The `Begin Function` block's record: `Function` copied over block type 0x0D, its opcode
/// kept; its handler answers 1 for a function script, 0 for one whose header is bad.
#[test]
fn begin_function_runs_through_the_block_type_table() {
    let mut e = setup();
    let record = crate::table::record_of(&e, OP_FUNCTION);
    assert_eq!(
        e.mem.u32(FUNCTION_BLOCK_RECORD + 0x18),
        e.mem.u32(record + 0x18)
    );
    assert_eq!(e.mem.u32(FUNCTION_BLOCK_RECORD + 8), 0x0d);
    function_script(&mut e, FN_SCRIPT, FN_DATA, 0x0500_0e00, &[], &[]);
    let handler = e.mem.u32(FUNCTION_BLOCK_RECORD + 0x18);
    e.mem.set_f64(RESULT, 9.0);
    e.call(handler, &[0, FN_DATA, 0, 0, FN_SCRIPT, 0, RESULT, OFFSET]);
    assert_eq!(e.mem.f64(RESULT), 1.0);
}

/// A function calling itself stops at 30 calls deep; every frame is taken down again and the
/// nested calls' own event lists are destroyed.
#[test]
fn nesting_stops_at_thirty() {
    let mut e = setup();
    function_script(
        &mut e,
        FN_SCRIPT,
        FN_DATA,
        0x0500_0e00,
        &[(1, 1), (2, 0)],
        &[],
    );
    e.mem.set_u32(AREA + 0x7f0c, 1);
    call(&mut e, Caller::internal(FN_SCRIPT, 0, 0, vec![1, 0]));
    assert_eq!(e.mem.u32(AREA + 0x7f08), MAX_NEST_DEPTH);
    // The first call has the kept list; each nested one made and destroyed its own.
    assert_eq!(e.mem.u32(AREA + 0x7f00), MAX_NEST_DEPTH);
    assert_eq!(e.mem.u32(AREA + 0x7f04), MAX_NEST_DEPTH - 1);
    assert_eq!(manager(&mut e).depth, 0);
    assert!(manager(&mut e).stack.is_empty());
}

/// Internal callers: an `int` word, a `float`'s bits, a form's id; the alt kind reads the int
/// parameter from float bits, floored.
#[test]
fn internal_callers_convert_their_words() {
    let mut e = setup();
    function_script(
        &mut e,
        FN_SCRIPT,
        FN_DATA,
        0x0500_0e00,
        &[(1, 1), (2, 0)],
        &[],
    );
    e.mem.set_u32(AREA + 0x7f0c, 0);
    // An empty body (count 0): no result.
    let r = call(
        &mut e,
        Caller::internal(FN_SCRIPT, 0, 0, vec![(-7i32) as u32, 2.25f32.to_bits()]),
    );
    assert_eq!(r, None);
    let list = manager(&mut e).infos[&FN_SCRIPT].event_list;
    // Reset after the call: check through a frame that keeps them, the alt caller with a
    // second list (the kept one is busy while a call runs).
    assert_eq!(e.mem.f64(event_list_variable(&e, list, 1) + 8), 0.0);
    let mut seen = Vec::new();
    e.register(SCRIPT_EXECUTE, |e, a| {
        let l1 = event_list_variable(e, a[2], 1);
        let l2 = event_list_variable(e, a[2], 2);
        let v = [e.mem.f64(l1 + 8), e.mem.f64(l2 + 8)];
        e.mem.set_f64(AREA + 0x7e00, v[0]);
        e.mem.set_f64(AREA + 0x7e08, v[1]);
        Ret::default()
    });
    call(
        &mut e,
        Caller::internal(FN_SCRIPT, 0, 0, vec![(-7i32) as u32, 2.25f32.to_bits()]),
    );
    seen.push((e.mem.f64(AREA + 0x7e00), e.mem.f64(AREA + 0x7e08)));
    call(
        &mut e,
        Caller::Internal {
            script: FN_SCRIPT,
            this_obj: 0,
            containing: 0,
            args: vec![3.9f32.to_bits(), 0.5f32.to_bits()],
            alt: true,
            allow_surplus: false,
            event_types: None,
        },
    );
    seen.push((e.mem.f64(AREA + 0x7e00), e.mem.f64(AREA + 0x7e08)));
    assert_eq!(seen, [(-7.0, 2.25), (3.0, 0.5)]);
    // A surplus argument is an error unless allowed: the script does not run.
    e.mem.set_f64(AREA + 0x7e00, 99.0);
    call(&mut e, Caller::internal(FN_SCRIPT, 0, 0, vec![1, 2, 3]));
    assert_eq!(e.mem.f64(AREA + 0x7e00), 99.0);
}

/// A lambda (`F` token) assigned to a ref variable: a new script form with the next free id
/// of the parent's file, one per expression position and owner, its parent list the
/// evaluating one; calling it runs its single `SetFunctionValue` line on the parent's locals.
#[test]
fn lambdas_become_scripts_on_their_parent_list() {
    let mut e = setup();
    let r = add_local(&mut e, 1, "r", 0.0);
    let x = add_local(&mut e, 2, "x", 4.0);
    // The lambda's own data: scn, Begin Function (no parameters), SetFunctionValue x * 2, End.
    let sfv = [vec![1u8], expression(&[var(0, 2), num(2.0), vec![16]])].concat();
    let mut lambda_data = vec![0x1d, 0, 0, 0, 0x10, 0, 8, 0, 0x0d, 0, 0, 0, 0, 0, 1, 0];
    lambda_data.extend_from_slice(&(OP_SET_FUNCTION_VALUE as u16).to_le_bytes());
    lambda_data.extend_from_slice(&(sfv.len() as u16).to_le_bytes());
    lambda_data.extend(sfv);
    lambda_data.extend([0x11, 0, 0, 0]);
    let mut f = vec![b'F'];
    f.extend_from_slice(&(lambda_data.len() as u32).to_le_bytes());
    f.extend(lambda_data);
    let let_args = [vec![1u8], expression(&[var(4, 1), f.clone(), vec![0]])].concat();
    run(&mut e, 0x1539, &let_args);
    let id = e.mem.u32(r + 8);
    assert_eq!(id, 0x0500_0d01, "the next free id after the parent's");
    let lambda = lookup(&mut e, &[id]).eax;
    assert!(crate::lambda::is_lambda(&e, lambda));
    assert_eq!(crate::lambda::parent_event_list(&e, lambda), LIST);
    run(&mut e, 0x1539, &let_args);
    assert_eq!(e.mem.u32(r + 8), id, "one lambda per position and owner");
    // `Call` on it: the single line runs on the parent's locals.
    let call_args = [vec![1u8], expression(&[var(4, 1)]), vec![0u8]].concat();
    e.register(SCRIPT_EXECUTE, |_, _| {
        panic!("a single-line lambda runs its line directly")
    });
    assert_eq!(run(&mut e, OP_CALL, &call_args), 8.0);
    e.mem.set_f64(x + 8, 10.0);
    assert_eq!(run(&mut e, OP_CALL, &call_args), 20.0);
    // The parent list goes: the lambda has none any more.
    crate::lambda::mark_parent_deleted(&mut e, LIST);
    assert_eq!(crate::lambda::parent_event_list(&e, lambda), 0);
}

/// The script runner's stand-ins: the script's destructor (it ends in `TESForm`'s, which leaves
/// `TESForm`'s vtable, whose name is empty), the event list's (noting, per list, whether the
/// script it points at is still a live block), the event list's constructor and the console.
const FORM_VTABLE: u32 = AREA + 0x7200;
const EMPTY_NAME_FN: u32 = 0x7eff_e008;
const EMPTY_NAME: u32 = AREA + 0x7d00;
const SCRIPT_DESTRUCTOR: u32 = 0x005a_a1a0;

thread_local! {
    static PRINTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static DESTROYED: std::cell::RefCell<Vec<(u32, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// [`setup`] with JIP's script runner's run of a `gr_` file as far as its handler: `SCRIPT` and
/// `LIST` the runner's temporary script and its list (an array local `a` held from the script's
/// mod), the handler's lambda made on them and kept. Answers the lambda and the array.
fn runner_handler(e: &mut Engine) -> (u32, u32) {
    PRINTED.with(|p| p.take());
    DESTROYED.with(|d| d.take());
    e.register(SCRIPT_DESTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], FORM_VTABLE);
        Ret::default()
    });
    e.register(EVENT_LIST_DESTROY, |e, a| {
        let script = e.mem.u32(a[0]);
        let live = e.mem.block_size(script).is_some();
        DESTROYED.with(|d| d.borrow_mut().push((a[0], live)));
        Ret::default()
    });
    e.register(0x005a_8b80, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register(0x0071_b160, |_, _| Ret {
        eax: AREA + 0x7e00,
        ..Ret::default()
    });
    e.register(0x0071_d0a0, |e, a| {
        let text = crate::table::guest_text(e, e.mem.u32(a[2]));
        PRINTED.with(|p| {
            p.borrow_mut()
                .push(String::from_utf8_lossy(&text).into_owned())
        });
        Ret::default()
    });
    e.register(EMPTY_NAME_FN, |_, _| Ret {
        eax: EMPTY_NAME,
        ..Ret::default()
    });
    e.mem.set_u32(VTABLE + 0x130, EMPTY_NAME_FN);
    e.mem.set_u32(FORM_VTABLE + 0x130, EMPTY_NAME_FN);
    crate::vars::install(e);
    e.ext::<Nvse>().main_thread_recorded = true;
    e.mem.set_u32(SCRIPT, VTABLE);
    e.mem.set_u32(LIST, SCRIPT);
    let r = add_local(e, 1, "r", 0.0);
    add_local(e, 2, "x", 4.0);
    let a = add_local(e, 3, "a", 0.0);
    let array = crate::vars::create_array(e, crate::vars::KEY_NUMBER, true, 5);
    crate::vars::add_reference_double(e, a + 8, array, 5);
    crate::vars::collect(e, LIST, a, crate::vars::VarType::Array);
    let sfv = [vec![1u8], expression(&[var(0, 2)])].concat();
    let mut lambda_data = vec![0x1d, 0, 0, 0, 0x10, 0, 8, 0, 0x0d, 0, 0, 0, 0, 0, 1, 0];
    lambda_data.extend_from_slice(&(OP_SET_FUNCTION_VALUE as u16).to_le_bytes());
    lambda_data.extend_from_slice(&(sfv.len() as u16).to_le_bytes());
    lambda_data.extend(sfv);
    lambda_data.extend([0x11, 0, 0, 0]);
    let mut f = vec![b'F'];
    f.extend_from_slice(&(lambda_data.len() as u32).to_le_bytes());
    f.extend(lambda_data);
    run(
        e,
        0x1539,
        &[vec![1u8], expression(&[var(4, 1), f, vec![0]])].concat(),
    );
    let id = e.mem.u32(r + 8);
    let lambda = lookup(e, &[id]).eax;
    assert!(crate::lambda::is_lambda(e, lambda));
    crate::lambda::save_variables(e, lambda);
    (lambda, array)
}

/// Whether the script `list` pointed at was a live block when the game destroyed the list.
fn destroyed_with_live_script(list: u32) -> Option<bool> {
    DESTROYED.with(|d| {
        d.borrow()
            .iter()
            .find(|(l, _)| *l == list)
            .map(|(_, live)| *live)
    })
}

/// A player's report (the game stopped opening the Pip-Boy's Stats page: "open function 255b7325"
/// in `Call`, `255b7325` being the text `"%s[%"`): JIP's script runner runs a `gr_` file on a
/// temporary script on its stack and destroys it after; a handler lambda of the file keeps its
/// parent list (a copy once the list is destroyed), whose script word still points at that
/// stack. A `Call` in the lambda that fails names the lambda's parent in its error header: from
/// the copy xNVSE makes of the script when it is destroyed (`MarkScriptAsDeleted`: its id kept,
/// and `TESForm`'s vtable, so no name), never from the stack the script was on, which other
/// calls have written over. The copy lives until the list pointing at it is destroyed, whose
/// clean-up gives up the array local's reference from the script's mod.
#[test]
fn a_lambdas_error_after_its_parent_script_is_destroyed_names_the_parents_copy() {
    let mut e = setup();
    let (lambda, array) = runner_handler(&mut e);
    // The run ends: the list is destroyed (a copy kept for the lambda), then the script.
    e.call(EVENT_LIST_DESTROY, &[LIST, 1]);
    let copy = crate::lambda::parent_event_list(&e, lambda);
    assert_ne!(copy, 0);
    assert_ne!(copy, LIST);
    e.call(SCRIPT_DESTRUCTOR, &[SCRIPT]);
    let script_copy = e.mem.u32(copy);
    assert_ne!(script_copy, SCRIPT);
    assert_eq!(e.mem.u32(script_copy), FORM_VTABLE);
    // The stack it was on, written over by later calls: its first word now leads to the exe's
    // text `"%s[%d]"` where a vtable's `GetName` would be.
    let reused = AREA + 0x7400;
    e.mem.set_u32(SCRIPT, reused);
    e.mem.write(reused + 0x130, b"%s[%d]\0");
    // `Call r` in the lambda, `r` holding a form that is not a script.
    let not_script = alloc(&mut e, 0x40);
    e.mem.set_u32(not_script, VTABLE);
    e.mem.set_u8(not_script + 4, 0x2a);
    e.mem.set_u32(not_script + 0xc, 0x0500_0f00);
    let copied_r = event_list_variable(&e, copy, 1);
    e.mem.set_u32(copied_r + 8, 0x0500_0f00);
    let call_args = [vec![1u8], expression(&[var(4, 1)]), vec![0u8]].concat();
    e.mem.set_u16(DATA, OP_CALL as u16);
    e.mem.set_u16(DATA + 2, call_args.len() as u16);
    e.mem.write(DATA + 4, &call_args);
    e.mem.set_u32(OFFSET, 4);
    let record = crate::table::record_of(&e, OP_CALL);
    let (params, execute) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    e.call(execute, &[params, DATA, 0, 0, lambda, copy, RESULT, OFFSET]);
    let printed = PRINTED.with(|p| p.take());
    let error = printed
        .iter()
        .find(|l| l.contains("Call statement received invalid form"))
        .unwrap_or_else(|| panic!("the error is printed: {printed:?}"));
    assert!(
        error.starts_with("Error in script 05000D00 in mod "),
        "the parent's id, from its copy: {error}"
    );
    // Once no lambda keeps the list, the tick destroys it, the script's copy still there for its
    // clean-up, then frees the copy.
    crate::lambda::unsave_variables(&mut e, lambda);
    crate::lambda::erase_unused_saved_lists(&mut e);
    assert_eq!(destroyed_with_live_script(copy), Some(true));
    assert_eq!(e.mem.block_size(script_copy), None, "the copy freed");
    let refs = crate::vars::array(&e, array).map(|a| a.refs.clone());
    assert_eq!(refs, Some(vec![]), "both lists gave up their references");
}

/// A list the game still holds when its script is destroyed points at the script's copy; when
/// the last lambda gives it up, the tick drops it from the kept lists but the copy stays until
/// the game destroys the list, whose clean-up reads it.
#[test]
fn a_kept_list_still_alive_keeps_its_scripts_copy_until_it_is_destroyed() {
    let mut e = setup();
    let (lambda, array) = runner_handler(&mut e);
    e.call(SCRIPT_DESTRUCTOR, &[SCRIPT]);
    let script_copy = e.mem.u32(LIST);
    assert_ne!(script_copy, SCRIPT);
    crate::lambda::unsave_variables(&mut e, lambda);
    crate::lambda::erase_unused_saved_lists(&mut e);
    assert!(!crate::lambda::is_saved(&e, LIST));
    assert!(
        e.mem.block_size(script_copy).is_some(),
        "the list still points at it"
    );
    e.call(EVENT_LIST_DESTROY, &[LIST, 1]);
    assert_eq!(destroyed_with_live_script(LIST), Some(true));
    assert_eq!(e.mem.block_size(script_copy), None, "the copy freed");
    let refs = crate::vars::array(&e, array).map(|a| a.refs.clone());
    assert_eq!(refs, Some(vec![]), "the list gave up its reference");
}

/// A player's report (a modded game stopped near Vault 22: "call has 2 argument words, needs
/// more", in `005ab930` called from `ar_ForEach`'s handler): a mod's script gives `ar_ForEach` an
/// inline function (`ar_ForEach aItems ({iter} => ...)`, an `F` token as its second argument).
/// Evaluating it makes the lambda's script, whose variable and reference lists the game's
/// `CopyVarList` and `CopyRefList` copy from the parent's, each given the three words its
/// translation takes (the stand-ins take them as `entry!` does: two stop the call). The command
/// then walks the array and answers 1; the same position makes no second lambda.
#[test]
fn ar_for_each_with_an_inline_function_makes_its_lambda_with_the_games_words() {
    let mut e = setup();
    add_local(&mut e, 2, "x", 4.0);
    let items = crate::vars::create_array(&mut e, crate::vars::KEY_NUMBER, true, 5);
    for (i, v) in [1.0, 2.0].into_iter().enumerate() {
        crate::vars::set_element(
            &mut e,
            items,
            &crate::vars::Key::Number(i as f64),
            crate::vars::Value::Number(v),
        );
    }
    add_local(&mut e, 3, "items", f64::from(items));
    // The inline function: scn, Begin Function (no parameters), SetFunctionValue x * 2, End.
    let sfv = [vec![1u8], expression(&[var(0, 2), num(2.0), vec![16]])].concat();
    let mut lambda_data = vec![0x1d, 0, 0, 0, 0x10, 0, 8, 0, 0x0d, 0, 0, 0, 0, 0, 1, 0];
    lambda_data.extend_from_slice(&(OP_SET_FUNCTION_VALUE as u16).to_le_bytes());
    lambda_data.extend_from_slice(&(sfv.len() as u16).to_le_bytes());
    lambda_data.extend(sfv);
    lambda_data.extend([0x11, 0, 0, 0]);
    let mut f = vec![b'F'];
    f.extend_from_slice(&(lambda_data.len() as u32).to_le_bytes());
    f.extend(lambda_data);
    let for_each = [vec![2u8], expression(&[var(3, 3)]), expression(&[f])].concat();
    assert_eq!(run(&mut e, 0x1630, &for_each), 1.0, "ar_ForEach ran");
    let lambda = lookup(&mut e, &[0x0500_0d01]).eax;
    assert!(crate::lambda::is_lambda(&e, lambda), "the lambda was made");
    for (note, list) in [(COPIED_VARS, 0x4c), (COPIED_REFS, 0x44)] {
        assert_eq!(e.mem.u32(note + 12), 3, "{list:#x}: the exe's three words");
        assert_eq!(
            [e.mem.u32(note), e.mem.u32(note + 4), e.mem.u32(note + 8)],
            [SCRIPT + list, lambda + list, lambda],
            "{list:#x}: source list, destination list, destination script"
        );
    }
    assert_eq!(run(&mut e, 0x1630, &for_each), 1.0);
    assert_eq!(
        lookup(&mut e, &[0x0500_0d02]).eax,
        0,
        "one lambda per position and owner"
    );
}
