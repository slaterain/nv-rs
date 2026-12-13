//! The differential test of every typed function of the scripts family (`engine_typed::scripts`)
//! against its translation: the expression evaluator, the number tests and the operand reader with
//! its two lookups.
//!
//! The expressions are generated: every operator on integer, double and mixed operands (doubles
//! from the harness's list and its float sweep), the text literals, every compiled operand kind
//! (`s l f r G Z n z X`, quoted texts), the errors, the long tokens, parse mode, xNVSE's two
//! changes to this code (its 0x500-byte token buffer with the moved frame, and its command call at
//! the seam `005949d4`), and JIP LN's double precision operators (the seam `00593fbc` behind its
//! patch bit). `real_scda_expressions` (opt-in, needs the game's data) runs every expression of
//! `FalloutNV.esm`'s compiled scripts the same way.
//!
//! What stands in: the CRT's `atol` and `atof` (decimal parsers), `strlen`, the script log, and
//! what the operand reader calls by address (the form lookups, the locals' owners, the inventory,
//! the command table and a command's handler, the parameter parser).

use engine as _;
use engine_core::extend::jip_patches;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::crt;
use engine_typed::scripts::{
    self, condition, dialogue, expression, messages, numbers, quest_data, quest_records, quest_stages,
    race, run_manager, script_args, value, vats,
};

/// The exe's data the code reads: the operator table and error names (`0118c000` page) and the
/// CRT's SSE2 switch.
const TABLE_PAGE: u32 = 0x0118_c000;
const OPERATOR_TABLE: u32 = 0x0118_cad0;
const ERROR_NAMES: u32 = 0x0118_c594;
const SSE2_PAGE: u32 = 0x0127_0000;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
/// The line being run (the "variable not found" report reads it).
const LINE_PAGE: u32 = 0x011c_a000;
const SCRIPT_LINE: u32 = 0x011c_ae50;

/// Where a case's answers for the stand-ins live (read by them, so they need no state).
const CONFIG: u32 = 0x0300_0000;
const ANSWER_LOOKUP: u32 = CONFIG;
const ANSWER_REF_VARS: u32 = CONFIG + 4;
const ANSWER_EXTRA: u32 = CONFIG + 8;
const ANSWER_ITEM: u32 = CONFIG + 12;
const ANSWER_ITEM_LOCALS: u32 = CONFIG + 16;
const ANSWER_QUEST_LOCALS: u32 = CONFIG + 20;
const ANSWER_HANDLER: u32 = CONFIG + 24;
const DEFINITION: u32 = CONFIG + 0x40;
const DEFINITION_FOR: u32 = CONFIG + 28;
/// A command handler's address: new in the setup, the same function on every side.
const HANDLER: u32 = 0x00ff_3000;
/// The script's vtable, its name slot's function and the name it answers.
const SCRIPT_VTABLE: u32 = CONFIG + 0x100;
const NAME_SLOT_FN: u32 = 0x00ff_3010;

const ATOL: u32 = 0x00ec_a6bd;
const ATOF: u32 = 0x00ec_a573;
const STRLEN: u32 = 0x0044_a670;
const SCRIPT_LOG: u32 = 0x005b_5e40;
const SCRIPT_REF_OBJECT_LIST: u32 = 0x005d_43c0;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
const FORM_TYPE_OF: u32 = 0x0040_1170;
const FORM_FLAG_BIT_3: u32 = 0x0040_13e0;
const GLOBAL_VALUE_OF: u32 = 0x0052_6ac0;
const REFERENCE_SCRIPT_VARIABLES: u32 = 0x0056_73e0;
const EXTRA_LIST_REFERENCE_POINTER: u32 = 0x0041_c8d0;
const INVENTORY_ITEM_OF: u32 = 0x0057_6260;
const ITEM_SCRIPT_LOCALS: u32 = 0x004b_dea0;
const RELEASE_ITEM: u32 = 0x0044_59e0;
const GET_FUNCTION_DEFINITION: u32 = 0x005b_1120;
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// A decimal parser over the guest text (`atol`'s and `atof`'s stand-ins).
fn text_of(e: &Engine, at: u32) -> String {
    String::from_utf8_lossy(&e.mem.cstr(at))
        .trim_start()
        .to_string()
}

fn number_end(text: &str, point: bool) -> usize {
    text.char_indices()
        .find(|&(i, c)| {
            !(c.is_ascii_digit() || (point && c == '.') || (i == 0 && (c == '-' || c == '+')))
        })
        .map_or(text.len(), |(i, _)| i)
}

fn atol(e: &mut Engine, a: &[u32]) -> Ret {
    let text = text_of(e, a[0]);
    let end = number_end(&text, false);
    ret(text[..end].parse::<i64>().unwrap_or(0) as i32 as u32)
}

fn atof(e: &mut Engine, a: &[u32]) -> Ret {
    let text = text_of(e, a[0]);
    let end = number_end(&text, true);
    ret_f(text[..end].parse::<f64>().unwrap_or(0.0))
}

/// The exe's data and the stand-ins every case has.
fn world(e: &mut Engine) {
    for page in [TABLE_PAGE, SSE2_PAGE, LINE_PAGE] {
        e.map(page, 0x1000);
    }
    e.map(CONFIG, 0x1000);
    let operators: [(u8, &[u8]); 16] = [
        (0, b"("),
        (0, b")"),
        (1, b"&&"),
        (2, b"||"),
        (3, b"<="),
        (3, b"<"),
        (3, b">="),
        (3, b">"),
        (3, b"=="),
        (3, b"!="),
        (4, b"-"),
        (4, b"+"),
        (5, b"*"),
        (5, b"/"),
        (5, b"%"),
        (6, b"~"),
    ];
    for (number, (precedence, text)) in (0u32..).zip(operators) {
        let entry = OPERATOR_TABLE + number * 8;
        e.mem.set_u32(entry, number);
        e.mem.set_u8(entry + 4, precedence);
        e.mem.write(entry + 5, text);
    }
    for code in 0..6 {
        e.mem.set_u32(ERROR_NAMES + code * 4, 0x5000 + code);
    }
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    e.mem.set_u32(SCRIPT_LINE, 17);
    e.register(ATOL, atol);
    e.register(ATOF, atof);
    e.register(STRLEN, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(SCRIPT_LOG, |_, _| ret(0));
    e.register(SCRIPT_REF_OBJECT_LIST, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    e.register(LOOKUP_FORM_BY_ID, |e, a| {
        ret(if a[0] == 0x77 {
            e.mem.u32(ANSWER_LOOKUP)
        } else {
            0
        })
    });
    e.register(FORM_TYPE_OF, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            u32::from(e.mem.u8(a[0] + 4))
        })
    });
    e.register(FORM_FLAG_BIT_3, |e, a| ret((e.mem.u32(a[0] + 8) >> 3) & 1));
    e.register(GLOBAL_VALUE_OF, |e, a| {
        ret_f(if a[0] == 0 {
            0.0
        } else {
            f64::from(f32::from_bits(e.mem.u32(a[0] + 0x24)))
        })
    });
    e.register(REFERENCE_SCRIPT_VARIABLES, |e, _| {
        ret(e.mem.u32(ANSWER_REF_VARS))
    });
    e.register(EXTRA_LIST_REFERENCE_POINTER, |e, _| {
        ret(e.mem.u32(ANSWER_EXTRA))
    });
    e.register(INVENTORY_ITEM_OF, |e, _| ret(e.mem.u32(ANSWER_ITEM)));
    e.register(ITEM_SCRIPT_LOCALS, |e, _| {
        ret(e.mem.u32(ANSWER_ITEM_LOCALS))
    });
    e.register(RELEASE_ITEM, |_, _| ret(0));
    e.register(GET_FUNCTION_DEFINITION, |e, a| {
        ret(if a[0] == e.mem.u32(DEFINITION_FOR) {
            DEFINITION
        } else {
            0
        })
    });
    e.register(PARSE_PARAMETERS, |_, _| ret(1));
    e.register(HANDLER, |e, a| {
        e.mem.set_f64(a[6], 6.25);
        ret(e.mem.u32(ANSWER_HANDLER))
    });
    e.register(NAME_SLOT_FN, |_, _| ret(0x0050_0000));
    for slot in (0..0x140).step_by(4) {
        e.mem.set_u32(SCRIPT_VTABLE + slot, NAME_SLOT_FN);
    }
}

/// A fresh `CExpression` (0x710 bytes), constructed by the translation.
fn new_expression(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x710);
    e.call(0x0059_3490, &args![this]);
    this
}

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

/// A script variable (id, value).
fn variable(e: &mut Engine, id: u32, value: f64) -> u32 {
    let v = e.mem.alloc(0x10);
    e.mem.set_u32(v, id);
    e.mem.set_f64(v + 8, value);
    v
}

/// Locals with variables 1 (2.5), 2 (-4) and 3 (holding the numeric id 0x77), owned by nothing.
fn locals(e: &mut Engine) -> u32 {
    let one = variable(e, 1, 2.5);
    let two = variable(e, 2, -4.0);
    let three = variable(e, 3, f64::from_bits(0x77));
    let vars = list(e, &[one, two, three]);
    let l = e.mem.alloc(0x14);
    e.mem.set_u32(l + 0xc, vars);
    l
}

/// A form of `kind` with flags.
fn form(e: &mut Engine, kind: u8, flags: u32) -> u32 {
    let f = e.mem.alloc(0x60);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 8, flags);
    e.mem.set_u32(f + 0xc, 0x0012_3456);
    e.mem.set_u32(f + 0x20, 0x9);
    e.mem.set_u32(f + 0x24, 0x4049_0fdb);
    f
}

/// A referenced object: its form (+8) and its variable id (+0xc).
fn referenced(e: &mut Engine, form: u32, variable_id: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    e.mem.set_u32(o + 8, form);
    e.mem.set_u32(o + 0xc, variable_id);
    o
}

/// A script with `objects` as its referenced objects, `flags` its form flags.
fn script(e: &mut Engine, objects: &[u32], flags: u32) -> u32 {
    let s = e.mem.alloc(0x54);
    e.mem.set_u32(s, SCRIPT_VTABLE);
    e.mem.set_u8(s + 4, 0x11);
    e.mem.set_u32(s + 8, flags);
    e.mem.set_u32(s + 0x1c, objects.len() as u32);
    let l = list(e, objects);
    e.mem.set_u32(s + 0x44, l);
    s
}

/// A command record: needs a reference (+0x10), its parameters (+0x14), its handler (+0x18).
fn command(e: &mut Engine, opcode: u32, needs_reference: bool, parameters: u32, handler: u32) {
    e.mem.set_u32(DEFINITION_FOR, opcode);
    e.mem.set_u8(DEFINITION + 0x10, u8::from(needs_reference));
    e.mem.set_u32(DEFINITION + 0x14, parameters);
    e.mem.set_u32(DEFINITION + 0x18, handler);
}

/// A script world for the operand reader: the script with five referenced objects (1 a global, 2
/// a quest_data, 3 a reference with a variable id, 4 one with no form but a variable id, 5 an actor),
/// the locals, and the command 0x1010.
struct ScriptWorld {
    script: u32,
    locals: u32,
}

fn script_world(e: &mut Engine, script_flags: u32) -> ScriptWorld {
    let locals = locals(e);
    let global = form(e, 0x06, 0);
    let quest_data = form(e, 0x47, 0);
    let reference = form(e, 0x3b, 0);
    let actor = form(e, 0x3c, 0);
    let objects = [
        referenced(e, global, 0),
        referenced(e, quest_data, 0),
        referenced(e, reference, 3),
        referenced(e, 0, 2),
        referenced(e, actor, 0),
    ];
    let script = script(e, &objects, script_flags);
    let other_locals = self::locals(e);
    // The quest_data's script locals pointer, read by the typed 0059e300.
    e.mem.set_u32(quest_data + 0x5c, other_locals);
    e.mem.set_u32(ANSWER_LOOKUP, actor);
    e.mem.set_u32(ANSWER_QUEST_LOCALS, other_locals);
    e.mem.set_u32(ANSWER_REF_VARS, other_locals);
    e.mem.set_u32(ANSWER_ITEM_LOCALS, other_locals);
    command(e, 0x1010, false, 0x0060_0000, HANDLER);
    ScriptWorld { script, locals }
}

// ---- Expressions ---------------------------------------------------------------------------------

/// The token of `kind` for template letter `c`: `A`, `B` a double `z` token from the case's floats,
/// `I`, `J` an `n` integer token from its words; anything else as written.
fn token(c: &str, case: &Case, floats: [usize; 2], ints: [usize; 2]) -> Vec<u8> {
    let float = |i: usize| {
        let mut t = vec![b'z'];
        t.extend(case.f64(i).to_bits().to_le_bytes());
        t
    };
    let int = |i: usize| {
        let mut t = vec![b'n'];
        t.extend(case.word(i).to_le_bytes());
        t
    };
    match c {
        "A" => float(floats[0]),
        "B" => float(floats[1]),
        "I" => int(ints[0]),
        "J" => int(ints[1]),
        _ => c.as_bytes().to_vec(),
    }
}

/// The postfix bytes of `template` (tokens separated by spaces), each token after a space.
fn postfix(template: &str, case: &Case, floats: [usize; 2], ints: [usize; 2]) -> Vec<u8> {
    let mut out = Vec::new();
    for t in template.split(' ') {
        out.push(b' ');
        out.extend(token(t, case, floats, ints));
    }
    out
}

/// One evaluation: the expression's bytes copied in, the call's words.
fn eval_words(e: &mut Engine, bytes: &[u8], context: [u32; 4], parse: u32) -> Vec<u32> {
    let this = new_expression(e);
    let data = e.mem.alloc(bytes.len() as u32 + 0x10);
    e.mem.write(data, bytes);
    vec![
        this,
        data,
        context[0],
        context[1],
        context[2],
        context[3],
        bytes.len() as u32,
        parse,
    ]
}

/// xNVSE's two changes to the evaluator, when `on`: its 0x500-byte token buffer (which also moves
/// `Eval`'s token buffer down its grown frame) and its command call at seam `005949d4`.
fn xnvse(e: &mut Engine, on: bool) {
    if on {
        let buffer = e.mem.alloc(0x500);
        e.set_expression_alt_buffer(buffer);
        e.on_site_for_test(0x0059_49d4, xnvse_command_call);
    }
}

/// xNVSE's command call: the operand read on the script's own bytes (here by the game's reader, by
/// address), so a typed and a translated evaluator hand it the same words.
fn xnvse_command_call(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let offset = w[1];
    let at = w[6];
    e.mem.set_u32(offset, 0);
    let ok = e
        .call(
            0x005a_c7a0,
            &args![w[0], at, offset, w[2], w[3], w[4], w[5], 0u32],
        )
        .u32();
    Some(ok)
}

/// JIP LN's double precision operators, when `on`: the patch bits and its operator seam, which
/// here does `+` and `*` itself in doubles (as JIP's handler) and leaves the rest to the exe.
fn jip(e: &mut Engine, on: bool) {
    if on {
        e.set_jip_patches(
            jip_patches::INSTALLED | jip_patches::FIXES | jip_patches::DOUBLE_PRECISION,
        );
        e.on_site_for_test(0x0059_3fbc, jip_operator);
    }
}

fn jip_operator(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let value = |kind: u32, low: u32, high: u32| {
        if kind & 0xff != 0 {
            f64::from_bits(u64::from(low) | u64::from(high) << 32)
        } else {
            f64::from(low as i32)
        }
    };
    let l = value(w[1], w[2], w[3]);
    let r = value(w[4], w[5], w[6]);
    let result = match w[0] + 2 {
        11 => l + r,
        12 => l * r,
        _ => return None,
    };
    e.mem.set_u8(w[7], 1);
    e.mem.set_f64(w[7] + 8, result);
    Some(1)
}

/// The C runtime's members: `atol` and `atof` stand in ([`world`]), so no test names the family and
/// each of its members goes by address on both sides.
fn crt_members() -> Vec<u32> {
    (crt::CRT.funcs)().iter().map(|f| f.0).collect()
}

/// What every `Eval` comparison names: the families and the NaN payloads.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&scripts::SCRIPTS)
            .goes_by_address(&crt_members())
            .family(&leaf::LEAVES)
            .allow_nan_payloads()
            // The command record lookup is the game update family's (typed_game_update.rs).
            .goes_by_address(&[0x005b_1120])
            // A reference's script variables, the cell references' (typed_cell_refs.rs).
            .goes_by_address(&[0x0056_73e0])
    }
}

/// Every operator on two doubles, a double and an integer, and two integers that cannot fault.
const BINARY: &[&str] = &[
    "A B &&",
    "A B ||",
    "A B <=",
    "A B <",
    "A B >=",
    "A B >",
    "A B ==",
    "A B !=",
    "A B -",
    "A B +",
    "A B *",
    "A B /",
    "A ~",
    "A I +",
    "I A -",
    "A I *",
    "I A /",
    "A I <",
    "I A ==",
    "I A &&",
    "A B + I *",
    "A B ~ -",
    "A B * B /",
    "I J +",
    "I J -",
    "I J *",
    "I J <",
    "I J ==",
    "I ~",
    "I I <",
    "I I <=",
    "I I >",
    "I I >=",
    "I I !=",
    "A A <",
    "A A ==",
    "A A >=",
];

#[test]
fn scripts_eval_operators_on_doubles_and_integers() {
    let templates: Vec<u32> = (0..BINARY.len() as u32).collect();
    let templates: &'static [u32] = templates.leak();
    Diff::new(entry!(
        0x0059_3db0,
        expression::eval(Ptr<_>, Ptr<_>, u32, u32, u32, u32, i32, u8) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(templates),
        Input::F64,
        Input::F64,
        Input::Of(&[3, 0x8000_0000, 0xffff_fff9, 0x7fff_ffff, 0]),
        Input::Of(&[1, 5, 0xffff_ffd8]),
        Input::Flag,
    ])
    .max_cases(512)
    .float_sweep(96)
    .setup(|e, case| {
        world(e);
        let bytes = postfix(BINARY[case.word(0) as usize], case, [1, 2], [3, 4]);
        {
            let w = script_world(e, 0);
            eval_words(
                e,
                &bytes,
                [0x0070_0000, 0, w.script, w.locals],
                case.word(5),
            )
        }
    })
    .run()
    .assert_same();
}

/// Steps whose `f64` result is exactly halfway between two 24-bit values while the exact result is
/// not (the main thread's x87 rounds the exact result once; rounding the `f64` again would make the
/// tie): `(left bits, right bits, operator)`. 1 + 2^-24 (kept bit even) and 1 + 3 * 2^-24 (odd) with
/// a residual of either sign; a product and a quotient with a residual far below the double's.
const MIDPOINTS: &[(u64, u64, &str)] = &[
    (0x3FF0_0000_1000_0000, 0x3C32_725D_D1D2_43AC, "+"), // 1 + 2^-24 and 1e-18
    (0x3FF0_0000_1000_0000, 0xBC32_725D_D1D2_43AC, "+"), // and -1e-18
    (0x3FF0_0000_1000_0000, 0x3C32_725D_D1D2_43AC, "-"),
    (0x3FF0_0000_1000_0000, 0xBC32_725D_D1D2_43AC, "-"),
    (0x3FF0_0000_3000_0000, 0x3C32_725D_D1D2_43AC, "+"),
    (0x3FF0_0000_3000_0000, 0x3C32_725D_D1D2_43AC, "-"),
    (0x3FF0_0000_0FFF_FFFF, 0x3FF0_0000_0000_0001, "*"), // 1 + 2^-24 + 2^-76 - 2^-104
    (0x3FF0_0000_3000_0001, 0x3FF0_0000_0000_0001, "/"), // 1 + 3 * 2^-24 - about 3 * 2^-76
    (0x3FF0_0000_0000_0000, 0x4008_0000_0000_0000, "/"), // 1 / 3: no tie, every rounding mode
];

/// The midpoint steps under every control word the exe's arithmetic reads: 53 bits, and 24 bits
/// under each rounding mode (to nearest as on the main thread, down, up, toward zero).
#[test]
fn scripts_eval_midpoints_and_rounding_modes() {
    let cases: Vec<u32> = (0..MIDPOINTS.len() as u32).collect();
    let cases: &'static [u32] = cases.leak();
    Diff::new(entry!(
        0x0059_3db0,
        expression::eval(Ptr<_>, Ptr<_>, u32, u32, u32, u32, i32, u8) -> f64
    ))
    .common()
    .inputs(&[Input::Of(cases)])
    .control_words(&[
        OTHER_THREADS,
        MAIN_THREAD,
        MAIN_THREAD | 0x0400,
        MAIN_THREAD | 0x0800,
        MAIN_THREAD | 0x0c00,
    ])
    .setup(|e, case| {
        world(e);
        let (left, right, operator) = MIDPOINTS[case.word(0) as usize];
        let mut bytes = Vec::new();
        for value in [left, right] {
            bytes.extend(b" z");
            bytes.extend(value.to_le_bytes());
        }
        bytes.push(b' ');
        bytes.extend(operator.as_bytes());
        let w = script_world(e, 0);
        eval_words(e, &bytes, [0x0070_0000, 0, w.script, w.locals], 0)
    })
    .run()
    .assert_same();
}

/// Texts, literals, the modulo and division cases that do not fault, the errors and the long
/// tokens; parse mode, xNVSE and JIP on and off.
const TEXTS: &[&str] = &[
    "3 4 +",
    "3 4 -",
    "6 7 *",
    "7 2 /",
    "7 2 ~ /",
    "7 2 ~ %",
    "7 ~ 2 %",
    "1.5 2 *",
    "1 4.0 /",
    "7.9 2 %",
    "7 2.5 %",
    "7.5 2.5 %",
    "-3 2 %",
    "2 3 4 * +",
    "2147483647 1 +",
    "0.5 ~",
    "1 2 < 3 4 > ||",
    // Equal integer literals, so each comparison's equal case on two integers is seen (the
    // generated `I I` cases did not reach the integer comparisons: a planted `<` to `<=` passed).
    "2 2 <",
    "2 2 <=",
    "2 2 >",
    "2 2 >=",
    "2 2 ==",
    "2 2 !=",
    "2 2.0 ==",
    "1 0 /",
    "1 0 %",
    "1.0 0.0 /",
    "3 0.0 /",
    "3 0.0 %",
    "3.5 0.0 /",
    "3.5 0 /",
    "1 +",
    "+",
    "~",
    "1 2",
    "",
    "1 )",
    "( 1",
    "1 2 (",
    "1.2.3 1 +",
    "-.5 .5 +",
    "12a 1 +",
    "\"text\" 1 +",
    "\"open",
    "1 2 &",
    "1 2 !",
    "1 2 =",
    "1 2 |",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 1 +",
    "1 2 3",
];

/// Which text cases stop: an integer divided by an integer zero in parse mode (it replaces only
/// the divisor's double value, and the integer division reads its low word, 0).
fn text_stops(template: &str, parse: bool) -> bool {
    parse && matches!(template, "1 0 /" | "1 0 %")
}

#[test]
fn scripts_eval_texts_errors_and_extenders() {
    let templates: Vec<u32> = (0..TEXTS.len() as u32).collect();
    let templates: &'static [u32] = templates.leak();
    Diff::new(entry!(
        0x0059_3db0,
        expression::eval(Ptr<_>, Ptr<_>, u32, u32, u32, u32, i32, u8) -> f64
    ))
    .common()
    .inputs(&[Input::Of(templates), Input::Flag, Input::Flag, Input::Flag])
    .max_cases(512)
    .expect_stops(|case| text_stops(TEXTS[case.word(0) as usize], case.word(1) != 0))
    .setup(|e, case| {
        world(e);
        xnvse(e, case.word(2) != 0);
        jip(e, case.word(3) != 0);
        let template = TEXTS[case.word(0) as usize];
        let mut bytes = Vec::new();
        for t in template.split(' ').filter(|t| !t.is_empty()) {
            bytes.push(b' ');
            bytes.extend(t.as_bytes());
        }
        if bytes.is_empty() {
            bytes.push(b' ');
        }
        {
            let w = script_world(e, 0);
            eval_words(
                e,
                &bytes,
                [0x0070_0000, 0, w.script, w.locals],
                case.word(1),
            )
        }
    })
    .run()
    .assert_same();
}

/// Expressions of compiled operands, read through the operand reader (typed too).
const COMPILED: &[&[u8]] = &[
    b" s\x01\x00 1 +",
    b" f\x02\x00 s\x01\x00 *",
    b" l\x09\x00 1 +",
    b" r\x03\x00s\x01\x00 2 *",
    b" r\x02\x00f\x02\x00 1 -",
    b" G\x01\x00 2 +",
    b" Z\x05\x00 1 +",
    b" X\x10\x10\x00\x00 1 +",
    b" r\x05\x00X\x10\x10\x00\x00 1 +",
    b" X\x11\x10\x00\x00 1 +",
    b" n\x07\x00\x00\x00 z\x00\x00\x00\x00\x00\x00\xe0\x3f +",
    b" s\x01\x00 s\x02\x00 + s\x01\x00 * 3 <",
    b" r\x09\x00s\x01\x00 1 +",
    b" q\x01\x00 1 +",
];

#[test]
fn scripts_eval_compiled_operands_with_extenders() {
    let templates: Vec<u32> = (0..COMPILED.len() as u32).collect();
    let templates: &'static [u32] = templates.leak();
    Diff::new(entry!(
        0x0059_3db0,
        expression::eval(Ptr<_>, Ptr<_>, u32, u32, u32, u32, i32, u8) -> f64
    ))
    .common()
    .inputs(&[
        Input::Of(templates),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(512)
    .setup(|e, case| {
        world(e);
        xnvse(e, case.word(2) != 0);
        jip(e, case.word(3) != 0);
        let w = script_world(e, 0);
        e.mem.set_u32(ANSWER_HANDLER, case.word(4));
        eval_words(
            e,
            COMPILED[case.word(0) as usize],
            [0x0070_0000, 0, w.script, w.locals],
            case.word(1),
        )
    })
    .run()
    .assert_same();
}

// ---- The tokenizer and the postfix conversion -------------------------------------------------

const SOURCES: &[&[u8]] = &[
    b"  12 + 3",
    b"\t\x01\x80abc def",
    b"<=1",
    b"<1",
    b"!x",
    b"&&&",
    b"a&b",
    b"s\x01\x00rest",
    b"r\x02\x00s\x01\x00 1",
    b"r\x02\x00X\x10\x10\x02\x00\x01\x02 9",
    b"X\x10\x10\x02\x00\x01\x02 9",
    b"X\x00\x05\x02\x00 9",
    b"n\x01\x02\x03\x04 5",
    b"z\x01\x02\x03\x04\x05\x06\x07\x08 5",
    b"\"quoted text\" 5",
    b"\"unclosed",
    b"",
    b"   ",
    b"~5",
    b"5-3",
    b"Gab",
    b"Z\xff\xff",
];

#[test]
fn scripts_next_token() {
    let sources: Vec<u32> = (0..SOURCES.len() as u32).collect();
    let sources: &'static [u32] = sources.leak();
    Diff::new(entry!(
        0x0059_3870,
        expression::next_token(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, bool, Ptr<_>) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&crt_members())
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(sources), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = new_expression(e);
        let source = SOURCES[case.word(0) as usize];
        let text = e.mem.alloc(source.len() as u32 + 0x10);
        e.mem.write(text, source);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, text);
        let out = e.mem.alloc(0x80);
        let kind = e.mem.alloc(4);
        let spaces = if case.word(2) != 0 {
            let s = e.mem.alloc(4);
            e.mem.set_u32(s, 3);
            s
        } else {
            0
        };
        vec![this, cursor, out, kind, case.word(1), spaces]
    })
    .run()
    .assert_same();
}

const INFIX: &[&[u8]] = &[
    b"1 + 2 * 3",
    b"(1 + 2) * 3",
    b"-1 - -2",
    b"a && b || c",
    b"x <= 3 && y != 4",
    b"((((1))))",
    b"(1 + 2",
    b"1 + 2)",
    b"s\x01\x00 * 2",
    b"",
    b"1 2 3",
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + 1",
];

#[test]
fn scripts_to_postfix() {
    let sources: Vec<u32> = (0..INFIX.len() as u32 + 1).collect();
    let sources: &'static [u32] = sources.leak();
    Diff::new(entry!(
        0x0059_3500,
        expression::to_postfix(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&crt_members())
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(sources), Input::Flag])
    .setup(|e, case| {
        world(e);
        xnvse(e, case.word(1) != 0);
        let this = new_expression(e);
        let index = case.word(0) as usize;
        // The last case: 65 open parentheses, past the operator stack's 64 words.
        let deep = [b'('; 65];
        let source: &[u8] = if index < INFIX.len() {
            INFIX[index]
        } else {
            &deep
        };
        let text = e.mem.alloc(source.len() as u32 + 0x10);
        e.mem.write(text, source);
        let length = e.mem.alloc(4);
        e.mem.set_u32(length, source.len() as u32);
        vec![this, text, length]
    })
    .run()
    .assert_same();
}

// ---- The small functions ------------------------------------------------------------------------

#[test]
fn scripts_construct_and_error() {
    Diff::new(entry!(0x0059_3490, expression::construct(Ptr<_>) -> Ptr<_>))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x710);
            e.mem.set_u32(this, case.word(0));
            e.mem.set_u32(this + 0x504, case.word(0));
            e.mem.set_u32(this + 0x708, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_34d0, expression::set_error(Ptr<_>, u32)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            world(e);
            let this = new_expression(e);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_4b60,
        expression::operator_stack_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x210);
        e.mem.set_u32(this + 0x100, case.word(0));
        e.mem.set_u32(this + 0x200, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_4c60,
        expression::operand_stack_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x210);
        e.mem.set_u32(this + 0x100, case.word(0));
        e.mem.set_u32(this + 0x200, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

/// A stack of either kind with its index at `index`.
fn stack(e: &mut Engine, index: u32) -> u32 {
    let this = e.mem.alloc(0x210);
    for i in 0..0x84 {
        e.mem.set_u32(this + 4 * i, 0x1000 + i);
    }
    e.mem.set_u32(this + 0x100, index);
    e.mem.set_u32(this + 0x200, index);
    this
}

const INDICES: &[u32] = &[u32::MAX, 0, 1, 0x1e, 0x3e, 0x3f];

#[test]
fn scripts_operator_stack() {
    Diff::new(entry!(0x0059_4b80, expression::operator_push(Ptr<_>, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(INDICES), Input::Word])
        .setup(|e, case| vec![stack(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_4bc0, expression::operator_pop(Ptr<_>) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 0x1e, 0x3f])])
        .setup(|e, case| vec![stack(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_4c00,
        expression::operator_is_empty(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(INDICES)])
    .setup(|e, case| vec![stack(e, case.word(0))])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_4c20,
        expression::operator_is_full(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(INDICES)])
    .setup(|e, case| vec![stack(e, case.word(0))])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_4d20,
        expression::operand_is_empty(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(INDICES)])
    .setup(|e, case| vec![stack(e, case.word(0))])
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_4c40, expression::operator_clear(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(INDICES)])
        .setup(|e, case| vec![stack(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_4d40, expression::operand_clear(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(INDICES)])
        .setup(|e, case| vec![stack(e, case.word(0))])
        .run()
        .assert_same();
}

/// An operand stack big enough for 32 operands and the index.
fn operand_stack(e: &mut Engine, index: u32) -> u32 {
    let this = e.mem.alloc(0x210);
    for i in 0..0x84 {
        e.mem.set_u32(this + 4 * i, 0x2000 + i);
    }
    e.mem.set_u32(this + 0x200, index);
    this
}

#[test]
fn scripts_operand_stack() {
    Diff::new(entry!(
        0x0059_4c80,
        expression::operand_push(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 0x1e]),
        Input::Word,
        Input::Of(&[0, 7]),
        Input::Word,
        Input::Of(&[0x3ff0_0000]),
    ])
    .max_cases(128)
    .setup(|e, case| {
        vec![
            operand_stack(e, case.word(0)),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_4cd0,
        expression::operand_pop(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 0x1e])])
    .setup(|e, case| {
        let stack = operand_stack(e, case.word(0));
        let out = e.mem.alloc(0x10);
        vec![stack, out]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_number_tests() {
    const TEXTS: &[&[u8]] = &[
        b"0", b"123", b"-5", b"-", b"", b"12a", b"1.5", b"+1", b"1-", b"-.5", b"5.", b".5", b".",
        b"1.2.3", b"-0.25", b"\x80", b"9\xff",
    ];
    let texts: Vec<u32> = (0..TEXTS.len() as u32).collect();
    let texts: &'static [u32] = texts.leak();
    Diff::new(entry!(0x004b_1230, numbers::is_an_integer(Ptr<_>) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(texts)])
        .setup(|e, case| {
            let text = TEXTS[case.word(0) as usize];
            let at = e.mem.alloc(text.len() as u32 + 4);
            e.mem.write(at, text);
            vec![at]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_12d0, numbers::is_a_float(Ptr<_>) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(texts)])
        .setup(|e, case| {
            let text = TEXTS[case.word(0) as usize];
            let at = e.mem.alloc(text.len() as u32 + 4);
            e.mem.write(at, text);
            vec![at]
        })
        .run()
        .assert_same();
}

// ---- The operand reader and its lookups -------------------------------------------------------

/// Operands for the reader: kind, index or id, and what follows.
const OPERANDS: &[&[u8]] = &[
    b"s\x01\x00",
    b"f\x02\x00",
    b"l\x09\x00",
    b"q\x01\x00",
    b"G\x01\x00",
    b"G\x04\x00",
    b"Z\x05\x00",
    b"Z\x00\x00",
    b"r\x02\x00s\x01\x00",
    b"r\x03\x00f\x02\x00",
    b"r\x04\x00s\x01\x00",
    b"r\x05\x00s\x01\x00",
    b"r\x05\x00X\x10\x10\x00\x00",
    b"r\x02\x00X\x10\x10\x00\x00",
    b"r\x09\x00s\x01\x00",
    b"X\x10\x10\x00\x00",
    b"X\x11\x10\x00\x00",
    b"n\x07\x00\x00\x80",
    b"z\x00\x00\x00\x00\x00\x00\xe0\x3f",
];

#[test]
fn scripts_read_operand() {
    let operands: Vec<u32> = (0..OPERANDS.len() as u32).collect();
    let operands: &'static [u32] = operands.leak();
    Diff::new(entry!(
        0x005a_c7a0,
        value::read_operand(u32, u32, u32, u32, u32, u32, u32, u8) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&crt_members())
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x005b_1120])
    // A reference's script variables, the cell references' (typed_cell_refs.rs).
    .goes_by_address(&[0x0056_73e0])
    .inputs(&[
        Input::Of(operands),
        Input::Flag,
        Input::Of(&[0, 8]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(512)
    .setup(|e, case| {
        world(e);
        let w = script_world(e, case.word(2));
        e.mem.set_u32(ANSWER_HANDLER, case.word(4));
        // The reference's owner: an inventory (with or without the item) or its own variables.
        let item = if case.word(3) == 2 { 0 } else { 0x0080_0000 };
        e.mem.set_u32(
            ANSWER_EXTRA,
            if case.word(3) != 0 { 0x0081_0000 } else { 0 },
        );
        e.mem.set_u32(ANSWER_ITEM, item);
        command(
            e,
            0x1010,
            case.word(5) != 0,
            if case.word(6) != 0 { 0x0060_0000 } else { 0 },
            HANDLER,
        );
        let operand = OPERANDS[case.word(0) as usize];
        let code = e.mem.alloc(0x20);
        e.mem.write(code + 2, operand);
        let offset = e.mem.alloc(4);
        e.mem.set_u32(offset, 2);
        let out = e.mem.alloc(8);
        e.mem.set_u64(out, 0x1111_2222_3333_4444);
        let locals = if case.word(1) != 0 { w.locals } else { 0 };
        vec![
            out,
            code,
            offset,
            0x0070_0000,
            0,
            w.script,
            locals,
            case.word(7),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_referenced_object() {
    Diff::new(entry!(
        0x005a_c4f0,
        value::referenced_object(Ptr<_>, u32, u32) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&crt_members())
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let w = script_world(e, 0);
        let index = case.word(0);
        let locals = if case.word(1) != 0 { w.locals } else { 0 };
        let tls = e.tls();
        // The cache: empty, holding this very lookup, or another index.
        match case.word(2) {
            1 => {
                e.mem.set_u32(tls + 0x288, w.script);
                e.mem.set_u32(tls + 0x280, index);
                e.mem.set_u32(tls + 0x284, locals);
                e.mem.set_u32(tls + 0x27c, 0x0abc_0000);
            }
            2 => {
                e.mem.set_u32(tls + 0x288, w.script);
                e.mem.set_u32(tls + 0x280, index + 1);
                e.mem.set_u32(tls + 0x284, locals);
            }
            _ => {}
        }
        if case.word(3) == 0 {
            e.mem.set_u32(ANSWER_LOOKUP, 0);
        }
        vec![w.script, index, locals]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_get_variable() {
    Diff::new(entry!(
        0x005a_9140,
        value::get_variable(Ptr<_>, u32, Ptr<_>) -> f64
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let w = script_world(e, 0);
        let id = case.word(0);
        let tls = e.tls();
        match case.word(1) {
            // The cache holds this lookup, another id, or a missing variable for this one.
            1 => {
                e.mem.set_u32(tls + 0x278, w.locals);
                e.mem.set_u32(tls + 0x274, id);
                let v = variable(e, id, 9.5);
                e.mem.set_u32(tls + 0x270, v);
            }
            2 => {
                e.mem.set_u32(tls + 0x278, w.locals);
                e.mem.set_u32(tls + 0x274, id + 1);
                e.mem.set_u32(tls + 0x270, 0x0abc_0000);
            }
            3 => {
                e.mem.set_u32(tls + 0x278, w.locals);
                e.mem.set_u32(tls + 0x274, id);
                e.mem.set_u32(tls + 0x270, 0);
            }
            _ => {}
        }
        let script = if case.word(2) != 0 { w.script } else { 0 };
        vec![w.locals, id, script]
    })
    .run()
    .assert_same();
}

// ---- The game's own compiled expressions (opt-in) -----------------------------------------------

/// Every expression of the compiled scripts' `if`, `elseif` and `set` lines (opcodes 0x16, 0x18,
/// 0x15): its bytes after the 16-bit length.
fn expressions_of(code: &[u8], out: &mut Vec<Vec<u8>>) {
    let word = |at: usize| {
        code.get(at..at + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
    };
    let mut at = 0;
    while let (Some(opcode), Some(length)) = (word(at), word(at + 2)) {
        let body = at + 4;
        let end = body + length;
        if end > code.len() {
            break;
        }
        let expression_at = match opcode {
            0x16 | 0x18 => Some(body),
            // `set`: the variable (`s`/`f`/`l` and an id, or `r` and an index first), then the
            // expression's length.
            0x15 => match code.get(body) {
                Some(b'r') => Some(body + 6),
                Some(_) => Some(body + 3),
                None => None,
            },
            _ => None,
        };
        if let Some(start) = expression_at {
            if let Some(size) = word(start) {
                if start + 2 + size <= end && size > 0 {
                    out.push(code[start + 2..start + 2 + size].to_vec());
                }
            }
        }
        at = end;
    }
}

/// `NV_DATA="...\Data" cargo test -p engine --test typed_scripts -- --ignored real_scda`: every
/// expression of `FalloutNV.esm`'s compiled scripts (up to `NV_EXPRESSIONS`, default 3000), typed
/// against translated in the same script world, xNVSE and JIP on and off. Nothing of the game's is
/// stored; the expressions' referenced objects and commands beyond the world's answer as missing.
#[test]
#[ignore = "needs the player's FalloutNV.esm (set NV_DATA)"]
fn real_scda_expressions() {
    use esm::{FourCC, Plugin};
    let data = std::path::PathBuf::from(std::env::var("NV_DATA").expect("NV_DATA"));
    let limit: usize = std::env::var("NV_EXPRESSIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let plugin = Plugin::open(data.join("FalloutNV.esm")).expect("FalloutNV.esm");
    let mut all = Vec::new();
    for entry in plugin.records_of_type(FourCC(*b"SCPT")) {
        let record = plugin.record(entry).expect("SCPT");
        if let Some(code) = record.get(FourCC(*b"SCDA")) {
            expressions_of(&code.data, &mut all);
        }
        if all.len() >= limit {
            break;
        }
    }
    all.truncate(limit);
    assert!(!all.is_empty(), "no expressions found");
    let count = all.len();
    let all: &'static [Vec<u8>] = all.leak();
    let indices: &'static [u32] = (0..count as u32).collect::<Vec<_>>().leak();
    Diff::new(entry!(
        0x0059_3db0,
        expression::eval(Ptr<_>, Ptr<_>, u32, u32, u32, u32, i32, u8) -> f64
    ))
    .common()
    .inputs(&[Input::Of(indices), Input::Flag, Input::Flag])
    .max_cases(count * 4)
    .setup(move |e, case| {
        world(e);
        xnvse(e, case.word(1) != 0);
        jip(e, case.word(2) != 0);
        let w = script_world(e, 0);
        eval_words(
            e,
            &all[case.word(0) as usize],
            [0x0070_0000, 0, w.script, w.locals],
            0,
        )
    })
    .run()
    .assert_same();
    eprintln!("{count} real expressions compared");
}

// ---- The command bodies of tesscriptfunctions_p4 (005c8450 to 005cd910) -------------------------
//
// Each command is the translation's body in typed form; the fixtures are the ones its unit tests
// in engine-fallout-script use (doubles for the callees it reaches by address).

use engine_typed::scripts::commands;

/// The eight words of a command body with `this_obj` and a heap result (preset 7.0).
fn c4_args(e: &mut Engine, this_obj: u32) -> Vec<u32> {
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 7.0);
    vec![1, 2, this_obj, 4, 5, 6, result, 8]
}

/// `ParseParameters` double: returns `ok` and stores `outs` through its output pointers (after
/// the seven fixed words).
fn c4_parse(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(0x005a_ccb0, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

/// Registers doubles that just accept the call.
fn c4_accept(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

#[test]
fn script_commands_p4_condition_twins() {
    // Each is `callee(thisObj, argument, 0, result)` after parsing one argument.
    Diff::new(
        entry!(0x005c_8450, commands::a::script_get_disposition(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        e.register(0x0059_fdb0, |_, a| (a[0] == 0x40).into_ret());
        c4_parse(e, true, &[0x77]);
        c4_args(e, case.word(0))
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_85c0, commands::a::script_get_dead_count(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        e.register(0x005a_01f0, |_, a| (a[0] == 0x40).into_ret());
        c4_parse(e, true, &[0x77]);
        c4_args(e, case.word(0))
    })
    .run()
    .assert_same();
    // Each is `callee(thisObj, 0, 0, result)` with no parsing.
    Diff::new(entry!(0x005c_84b0, commands::a::fn_005c84b0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40])])
        .setup(|e, case| {
            e.register(0x005a_0040, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_84d0, commands::a::fn_005c84d0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40])])
        .setup(|e, case| {
            e.register(0x005a_00c0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_84f0, commands::a::fn_005c84f0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40])])
        .setup(|e, case| {
            e.register(0x005a_0150, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9700, commands::a::fn_005c9700(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40])])
        .setup(|e, case| {
            e.register(0x005a_0260, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9720, commands::a::fn_005c9720(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40])])
        .setup(|e, case| {
            e.register(0x005a_4340, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
}

/// Registers the map marker globals and accessors on `e`: the reference `0x66` has no map
/// marker data; another's data is at its `+0xd0`, its `+0` visible and `+1` travel location.
fn c4_map_world(e: &mut Engine) {
    e.map(0x0101_6000, 0x1000);
    e.set_global(0x0101_62c0, 2.0f32);
    e.register(0x0056_9060, |_, a| {
        (if a[0] == 0x66 { 0 } else { a[0] + 0xd0 }).into_ret()
    });
    e.register(0x0043_8ed0, |e, a| (e.mem.u8(a[0]) != 0).into_ret());
    e.register(0x0043_8ef0, |e, a| (e.mem.u8(a[0] + 1) != 0).into_ret());
    e.register(0x0044_de40, |e, a| {
        e.mem.set_u8(a[0], a[1] as u8);
        Ret::default()
    });
    e.register(0x0044_de80, |e, a| {
        e.mem.set_u8(a[0] + 1, a[1] as u8);
        Ret::default()
    });
    e.register(0x0040_3df0, |_, a| (a[0] + 1).into_ret());
    c4_accept(e, &[0x0070_52f0, 0x0900_0100]);
}

/// A marker reference whose map marker data (at `+0xd0`) is as given, with slot `0x48`.
fn c4_marker(e: &mut Engine, visible: bool, travel: bool) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0x48, 0x0900_0100);
    let marker = e.mem.alloc(0x100);
    e.mem.set_u32(marker, vtable);
    e.mem.set_u8(marker + 0xd0, visible as u8);
    e.mem.set_u8(marker + 0xd1, travel as u8);
    marker
}

#[test]
fn script_commands_p4_show_map() {
    // The marker's state (0: none, 1: hidden without travel, 2: visible with travel) and the flag.
    Diff::new(entry!(0x005c_8620, commands::a::script_show_map(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            c4_map_world(e);
            let marker = match case.word(0) {
                0 => 0x66,
                1 => c4_marker(e, false, false),
                _ => c4_marker(e, true, true),
            };
            c4_parse(e, true, &[marker, case.word(1)]);
            c4_args(e, 0)
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_set_alert() {
    Diff::new(
        entry!(0x005c_9670, commands::a::script_set_alert_function(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0xffff_ffff, 0, 3]), Input::Of(&[0, 0x40, 0x41])])
    .setup(|e, case| {
        e.register(0x008a_5e40, |_, _| Ret::default());
        e.register(0x00ec_43fb, |e, a| {
            (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
                a[0]
            } else {
                0
            })
            .into_ret()
        });
        let vtable = e.mem.alloc(0x100);
        let actor = e.mem.alloc(0x100);
        e.mem.set_u32(actor, vtable);
        e.mem.set_u8(actor + 0xff, 1);
        let reference = match case.word(1) {
            0 => 0,
            0x40 => actor,
            _ => {
                let thing = e.mem.alloc(0x100);
                let vtable = e.mem.alloc(0x100);
                e.mem.set_u32(thing, vtable);
                thing
            }
        };
        c4_parse(e, true, &[case.word(0)]);
        c4_args(e, reference)
    })
    .run()
    .assert_same();
}

/// An object of `size` bytes with a vtable holding the given `(byte offset, function)` slots.
fn c4_object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// `thisObj` for the target commands: 0 none, 1 an actor with a process, 2 no actor, 3 an actor
/// without a process.
fn c4_target_this(e: &mut Engine, kind: u32, actor: u32, idle: u32) -> u32 {
    match kind {
        0 => 0,
        1 => actor,
        3 => idle,
        _ => {
            let thing = e.mem.alloc(0x100);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(thing, vtable);
            thing
        }
    }
}

/// The process/extra-data scene of the target commands: the actor (its byte `+0xfe` says it has a
/// process), the process with slots `0x62c`, `0x648` and `0x7ac`, and a cell-holding target whose
/// slot `0x1f4` is `V_ADDRESS` (the position at `+0xe4`).
fn c4_target_world(e: &mut Engine) -> (u32, u32, u32) {
    e.register(0x00ec_43fb, |e, a| {
        assert_eq!(a[2..], [0x0118_41cc, 0x0118_46d4, 0]);
        (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
            a[0]
        } else {
            0
        })
        .into_ret()
    });
    c4_accept(
        e,
        &[
            0x0041_9dc0,
            0x0056_4db0,
            0x008b_3cd0,
            0x008b_3d30,
            0x0900_0100,
            0x0900_0101,
            0x0900_0102,
            0x0900_0103,
        ],
    );
    e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
    let process = c4_object(
        e,
        0x800,
        &[
            (0x62c, 0x0900_0101),
            (0x648, 0x0900_0102),
            (0x7ac, 0x0900_0103),
        ],
    );
    e.register_double(0x008d_8520, move |e, a| {
        (if e.mem.u8(a[0] + 0xfe) != 0 {
            process
        } else {
            0
        })
        .into_ret()
    });
    let actor = c4_object(e, 0x100, &[(0x48, 0x0900_0100)]);
    e.mem.set_u8(actor + 0xfe, 1);
    e.mem.set_u8(actor + 0xff, 1);
    let idle = c4_object(e, 0x100, &[(0x48, 0x0900_0100)]);
    e.mem.set_u8(idle + 0xff, 1);
    let target = c4_object(e, 0x100, &[(0x1f4, 0x0900_0002)]);
    e.register(0x0900_0002, |_, a| (a[0] + 0xe4).into_ret());
    for (i, value) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(target + 0xe4 + 4 * i as u32, *value);
    }
    (actor, idle, target)
}

#[test]
fn script_commands_p4_target_commands() {
    Diff::new(entry!(0x005c_9790, commands::a::fn_005c9790(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x008d_8520])
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let (actor, idle, target) = c4_target_world(e);
            let target = if case.word(0) != 0 { target } else { 0 };
            let this_obj = c4_target_this(e, case.word(2), actor, idle);
            c4_parse(e, true, &[target, case.word(1)]);
            c4_args(e, this_obj)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_98e0, commands::a::fn_005c98e0(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x008d_8520])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let (actor, idle, _) = c4_target_world(e);
            let this_obj = c4_target_this(e, case.word(0), actor, idle);
            c4_args(e, this_obj)
        })
        .run()
        .assert_same();
    // 005c9740: the parsed object goes to 0060c950(object, 1).
    Diff::new(entry!(0x005c_9740, commands::a::fn_005c9740(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            c4_accept(e, &[0x0060_c950]);
            c4_parse(e, case.word(0) != 0, &[0x1234]);
            c4_args(e, 0)
        })
        .run()
        .assert_same();
    // 005ca4f0: whether the word is non-null.
    Diff::new(entry!(
        0x005c_a4f0,
        commands::a::fn_005ca4f0(Ptr<_>) -> bool
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let cell = e.mem.alloc(4);
        e.mem
            .set_u32(cell, if case.word(0) != 0 { 0x1234 } else { 0 });
        vec![cell]
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_hdr_values() {
    Diff::new(entry!(0x005c_9980, commands::a::fn_005c9980(commands::ScriptArgs) -> bool))
        .inputs(&[Input::F32, Input::F32, Input::Flag])
        .setup(|e, case| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x011a_d000, 0x1000);
            e.register(0x0040_8840, |_, a| f32::from_bits(a[0]).abs().into_ret());
            c4_parse(
                e,
                case.word(2) != 0,
                &[case.f32(0).to_bits(), case.f32(1).to_bits()],
            );
            c4_args(e, 0)
        })
        .run()
        .assert_same();
}

/// Registers the HDR effect scene of the manager commands on `e`: the manager's effect 1 holds
/// the numbers 10.0, 11.0, ... 25.0 in its `pfData` (at `+0x6c`). Answers (manager, effect).
fn c4_hdr_world(e: &mut Engine) -> (u32, u32) {
    let effect = e.mem.alloc(0x80);
    let data = e.mem.alloc(0x40);
    for i in 0..16 {
        e.mem.set_f32(data + 4 * i, 10.0 + i as f32);
    }
    e.mem.set_u32(effect + 0x6c, data);
    let manager = e.mem.alloc(0x10);
    e.register_double(0x004e_3270, move |_, _| manager.into_ret());
    e.register_double(0x004e_bbc0, move |_, a| {
        assert_eq!((a[0], a[1]), (manager, 1));
        effect.into_ret()
    });
    (manager, effect)
}

#[test]
fn script_commands_p4_hdr_accessors() {
    // The manager accessors reach the direct index readers through the family.
    Diff::new(entry!(0x005c_9b30, commands::a::fn_005c9b30(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9b70, commands::a::fn_005c9b70(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9bb0, commands::a::fn_005c9bb0(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9bf0, commands::a::fn_005c9bf0(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9c30, commands::a::fn_005c9c30(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9c70, commands::a::fn_005c9c70(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9cb0, commands::a::fn_005c9cb0(Ptr<_>) -> f32))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let (manager, _) = c4_hdr_world(e);
            vec![manager]
        })
        .run()
        .assert_same();
    // The direct readers of the effect's data.
    Diff::new(entry!(0x005c_9b50, commands::a::fn_005c9b50(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9b90, commands::a::fn_005c9b90(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9bd0, commands::a::fn_005c9bd0(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9c10, commands::a::fn_005c9c10(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9c50, commands::a::fn_005c9c50(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9c90, commands::a::fn_005c9c90(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_9cd0, commands::a::fn_005c9cd0(Ptr<_>) -> f32))
        .setup(|e, _| {
            let (_, effect) = c4_hdr_world(e);
            vec![effect]
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_print_hdr_params() {
    Diff::new(entry!(
        0x005c_9a00,
        commands::a::script_print_hdr_param_function() -> bool
    ))
    .family(&scripts::SCRIPTS)
    .setup(|e, _| {
        for page in [0x011f_9000, 0x011a_d000] {
            e.map(page, 0x1000);
        }
        e.set_global(0x011f_9190, 0.5f32);
        e.set_global(0x011a_d87c, 0.25f32);
        e.set_global(0x011f_9188, 0.75f32);
        e.set_global(0x011f_918c, 0.125f32);
        c4_hdr_world(e);
        c4_accept(e, &[0x0070_3c00]);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_debug_axes() {
    // The bound radius tried: 100, 8, 20 (exactly the default), NaN, and 0 (no bound read).
    const RADII: &[u32] = &[0x42c8_0000, 0x4100_0000, 0x41a0_0000, 0x7fc0_0000, 0];
    Diff::new(entry!(0x005c_9cf0, commands::a::fn_005c9cf0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .goes_by_address(&[0x0043_d450, 0x0041_6870])
        .inputs(&[Input::Of(RADII), Input::Flag, Input::Flag])
        .setup(|e, case| {
            for page in [0x0101_7000, 0x0101_1000, 0x011d_e000] {
                e.map(page, 0x1000);
            }
            e.set_global(0x0101_7b78, 10.0f32);
            e.set_global(0x0101_7868, 20.0f32);
            e.set_global(0x0101_1588, 0.5f64);
            e.set_global(0x011d_ea10, 0x5555u32);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            c4_accept(e, &[0x0040_1050, 0x0044_0460, 0x0045_8e20]);
            e.register(0x0041_4430, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
                }
                a[0].into_ret()
            });
            e.register(0x0041_6870, |e, a| {
                for i in 0..3 {
                    e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
                }
                a[0].into_ret()
            });
            e.register(0x00a7_46e0, |_, a| a[0].into_ret());
            e.register(0x0043_d450, |_, a| (a[0] + 0x20).into_ret());
            let node = e.mem.alloc(0x40);
            if case.word(1) != 0 {
                e.mem.set_u32(node + 0x20 + 0xc, case.word(0));
            }
            let has_3d = case.word(1) != 0;
            e.register_double(0x0900_0200, move |_, _| {
                (if has_3d { node } else { 0 }).into_ret()
            });
            let reference = c4_object(e, 0x100, &[(0x1d0, 0x0900_0200), (0x1f4, 0x0900_0002)]);
            e.register(0x0900_0002, |_, a| (a[0] + 0xe4).into_ret());
            let this_obj = if case.word(2) != 0 { reference } else { 0 };
            c4_args(e, this_obj)
        })
        .run()
        .assert_same();
}

/// The player global (a heap object) in its mapped page, with the controls callee accepted.
fn c4_player_world(e: &mut Engine) -> u32 {
    e.map(0x011d_e000, 0x1000);
    let player = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_ea3c, player);
    c4_accept(e, &[0x0095_f530]);
    player
}

#[test]
fn script_commands_p4_controls() {
    // 0: the presets stay (the parser writes nothing); 1: every flag parsed as non-zero;
    // 2: parameters that do not parse.
    Diff::new(entry!(0x005c_ad20, commands::b::fn_005cad20(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            c4_player_world(e);
            match case.word(0) {
                0 => e.register(0x005a_ccb0, |_, _| true.into_ret()),
                1 => c4_parse(e, true, &[5, 5, 5, 5, 5, 5, 5]),
                _ => c4_parse(e, false, &[]),
            }
            c4_args(e, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ae30, commands::b::fn_005cae30(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            c4_player_world(e);
            match case.word(0) {
                0 => e.register(0x005a_ccb0, |_, _| true.into_ret()),
                1 => c4_parse(e, true, &[5, 5, 5, 5, 5, 5, 5]),
                _ => c4_parse(e, false, &[]),
            }
            c4_args(e, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_af40,
        commands::b::script_get_player_controls_disabled_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        c4_player_world(e);
        e.register(0x005a_02f0, |_, _| true.into_ret());
        match case.word(0) {
            0 => e.register(0x005a_ccb0, |_, _| true.into_ret()),
            1 => c4_parse(e, true, &[5, 0, 5, 0, 5, 0, 5]),
            _ => c4_parse(e, false, &[]),
        }
        c4_args(e, 0)
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_heading_angle() {
    Diff::new(entry!(
        0x005c_b050,
        commands::b::script_get_heading_angle_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Of(&[0, 0x77]), Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        e.register(0x005a_0410, |_, a| (a[1] == 0x77).into_ret());
        c4_parse(e, true, &[case.word(0)]);
        c4_args(e, case.word(1))
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_condition_forwarders() {
    // Each forwards `callee(thisObj, 0, 0, result)`; the callee answers true only for 0x40.
    Diff::new(entry!(0x005c_b660, commands::b::fn_005cb660(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0550, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b6f0, commands::b::fn_005cb6f0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_2a50, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b720, commands::b::fn_005cb720(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0710, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b750, commands::b::fn_005cb750(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0800, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b780, commands::b::fn_005cb780(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_08c0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b7b0, commands::b::fn_005cb7b0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_09b0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b850, commands::b::fn_005cb850(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0b60, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b880, commands::b::fn_005cb880(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0e80, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_b8b0, commands::b::fn_005cb8b0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_0f10, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    // The two commands that parse one argument: the condition's answer is the command's.
    Diff::new(entry!(
        0x005c_b690,
        commands::b::script_is_weapon_in_list_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        e.register(0x005a_05e0, |_, a| (a[1] == 0x77).into_ret());
        c4_parse(e, true, &[0x77]);
        c4_args(e, case.word(0))
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_b7e0,
        commands::b::script_is_weapon_skill_type_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        e.register(0x005a_0ab0, |_, a| (a[1] == 0x77).into_ret());
        c4_parse(e, true, &[0x77]);
        c4_args(e, case.word(0))
    })
    .run()
    .assert_same();
}

// Fake virtual functions of the idle scene.
const V_ANIMATION: u32 = 0x0900_0500;
const V_PROCESS_WORD: u32 = 0x0900_0501;
const V_PLAY_IDLE: u32 = 0x0900_0502;
const V_PROCESS_FLAGS: u32 = 0x0900_0503;
const V_EDITOR_ID: u32 = 0x0900_0504;
const V_FILE: u32 = 0x0900_0505;

/// An idle scene: an actor with a process and an animation, an idle form.
struct C4IdleScene {
    actor: u32,
    process: u32,
    idle: u32,
}

/// Registers the idle scene on `e` (see the translation's unit test): the
/// idle manager answers the idle form, the animation holds nothing at
/// `+0x124`/`+0x128`, and the actor's process is at its `+0xe4`.
fn c4_idle_scene(e: &mut Engine) -> C4IdleScene {
    e.map(0x011c_b000, 0x1000);
    e.map(0x011f_2000, 0x1000);
    // The cast: an actor for the reference cast (its byte at +0xff), an idle
    // for the idle cast (+0xfe) and a camera path for the VATS one (+0xfd).
    e.register(0x00ec_43fb, |e, a| {
        let flag = if a[2] == 0x0118_41cc {
            assert_eq!(a[3], 0x0118_46d4);
            0xff
        } else {
            assert_eq!(a[2], 0x0118_3028);
            match a[3] {
                0x0118_6a18 => 0xfe,
                0x0118_c268 => 0xfd,
                other => panic!("unexpected cast target {other:08x}"),
            }
        };
        (if a[0] != 0 && e.mem.u8(a[0] + flag) == 1 {
            a[0]
        } else {
            0
        })
        .into_ret()
    });
    e.register(V_ANIMATION, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
    e.register(V_PROCESS_WORD, |_, _| 0x77u32.into_ret());
    e.register(V_PLAY_IDLE, |_, _| Ret::default());
    e.register(V_PROCESS_FLAGS, |_, _| Ret::default());
    e.register(V_EDITOR_ID, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
    e.register(V_FILE, |_, _| 0x5555u32.into_ret());
    e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0xe4).into_ret());
    e.register(0x0060_0950, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(0x0049_85f0, |e, a| (e.mem.u8(a[0] + 0x10) == 1).into_ret());
    e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(0x0055_b980, |e, a| e.mem.u32(a[0] + 0x2c).into_ret());
    e.register(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register(0x0049_0e40, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register(0x0059_bb30, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    c4_accept(e, &[0x0070_3c00]);

    let process = c4_object(
        e,
        0xa0,
        &[
            (0x128, V_PROCESS_WORD),
            (0x71c, V_PLAY_IDLE),
            (0x614, V_PROCESS_FLAGS),
        ],
    );
    let actor = c4_object(e, 0x100, &[(0x1e4, V_ANIMATION)]);
    e.mem.set_u8(actor + 0xff, 1);
    e.mem.set_u32(actor + 0xe4, process);
    let animation = e.mem.alloc(0x200);
    e.mem.set_u8(animation + 0x10, 1);
    e.mem.set_u32(actor + 0xe0, animation);
    let idle = c4_object(e, 0x100, &[(0x130, V_EDITOR_ID)]);
    let sub_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(sub_vtable + 0x14, V_FILE);
    e.mem.set_u32(idle + 0x18, sub_vtable);
    e.mem.set_u32(idle + 0xc, 0xfe01);
    e.mem.set_u32(idle + 0xe0, 0x4444);
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(manager, idle);
    e.mem.set_u32(0x011c_b6a0, manager);
    C4IdleScene {
        actor,
        process,
        idle,
    }
}

/// Switches the echo flag of the TLS block.
fn c4_set_echo(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + 0x268, on as u8);
}

/// An object the animation holds: `+0xc` is `value`, `+0x18` the `inner`
/// object, `+0x2c` the idle it plays.
fn c4_held(e: &mut Engine, value: u32, inner: u32, idle: u32) -> u32 {
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object + 0xc, value);
    e.mem.set_u32(object + 0x18, inner);
    e.mem.set_u32(object + 0x2c, idle);
    object
}

#[test]
fn script_commands_p4_pick_idle() {
    // word 0: the animation's done-playing byte (1 done, 0 a special idle playing)
    // word 1: what +0x128 holds (0 nothing, 1 the idle, 2 another idle, 3 the idle to play)
    // word 2: what +0x124 holds (0 nothing, 1 value 2, 2 value 3 no inner, 3 value 3
    //         inner +0x24 set, 4 value 3 inner +0x24 clear)
    // word 3: echo, word 4: thisObj (0 none, 1 actor, 2 no actor, 3 actor without process)
    Diff::new(
        entry!(0x005c_b0c0, commands::b::script_pick_idle_function(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[
        0x008d_8520,
        0x0055_9450,
        0x0084_e3a0,
        0x0072_6070,
        0x0068_15c0,
    ])
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let scene = c4_idle_scene(e);
        let animation = e.mem.u32(scene.actor + 0xe0);
        e.mem.set_u8(animation + 0x10, case.word(0) as u8);
        match case.word(1) {
            1 => {
                let held = c4_held(e, 0, 0, 0x4444);
                e.mem.set_u32(animation + 0x128, held);
            }
            2 => {
                let held = c4_held(e, 0, 0, 0x9999);
                e.mem.set_u32(animation + 0x128, held);
            }
            3 => {
                // The idle already held: `start_idle` returns before anything else.
                let held = c4_held(e, 0, 0, scene.idle);
                e.mem.set_u32(animation + 0x128, held);
            }
            _ => {}
        }
        let inner = e.mem.alloc(0x40);
        e.mem.set_u32(inner + 0x24, 1);
        let held = match case.word(2) {
            0 => 0,
            1 => c4_held(e, 2, 0, 0),
            2 => c4_held(e, 3, 0, 0),
            3 => c4_held(e, 3, inner, 0),
            _ => c4_held(e, 3, inner, 0),
        };
        if case.word(2) == 4 {
            e.mem.set_u32(inner + 0x24, 0);
        }
        e.mem.set_u32(animation + 0x124, held);
        c4_set_echo(e, case.word(3) != 0);
        let this_obj = match case.word(4) {
            0 => 0,
            1 => scene.actor,
            2 => c4_object(e, 0x100, &[]),
            _ => {
                let idle = c4_object(e, 0x100, &[(0x1e4, V_ANIMATION)]);
                e.mem.set_u8(idle + 0xff, 1);
                idle
            }
        };
        if case.word(4) == 3 {
            e.mem.set_u32(this_obj + 0xe4, 0);
        }
        let _ = scene.process;
        c4_args(e, this_obj)
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_play_idle_and_vats() {
    Diff::new(
        entry!(0x005c_b2d0, commands::b::script_play_idle_function(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[0x008d_8520, 0x0055_9450, 0x0084_e3a0, 0x0068_15c0])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let scene = c4_idle_scene(e);
        // The lookup finds the idle form, a form of another kind, or nothing.
        e.mem.set_u8(scene.idle + 0xfe, (case.word(2) == 1) as u8);
        let form = if case.word(2) == 2 { 0 } else { scene.idle };
        e.register_double(0x0048_3a00, move |_, _| form.into_ret());
        c4_set_echo(e, case.word(1) != 0);
        c4_parse(e, case.word(0) != 0, &[]);
        c4_args(e, scene.actor)
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_b580,
        commands::b::script_play_vats_cameras_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_2000, 0x1000);
        e.register(0x00ec_43fb, |e, a| {
            assert_eq!(a[2], 0x0118_3028);
            let flag = if a[3] == 0x0118_c268 { 0xfd } else { 0xfe };
            (if a[0] != 0 && e.mem.u8(a[0] + flag) == 1 {
                a[0]
            } else {
                0
            })
            .into_ret()
        });
        let path = e.mem.alloc(0x100);
        e.mem.set_u8(path + 0xfd, case.word(1) as u8);
        e.register_double(0x0048_3a00, move |_, _| path.into_ret());
        c4_set_echo(e, case.word(2) != 0);
        c4_accept(e, &[0x0070_3c00]);
        c4_parse(e, case.word(0) != 0, &[]);
        c4_args(e, 0x40)
    })
    .run()
    .assert_same();
}

// ---- ShowQuestTargets ---------------------------------------------------------------------------

/// Fake virtual function of the quest_data targets scene: the text stored at `+0xe0`.
const V_TEXT: u32 = 0x0900_0600;

/// A form with a form ID at `+0xc` and editor ID text `text` (its slot 0x130 answers the text).
fn c4_named_form(e: &mut Engine, form_id: u32, text: u32) -> u32 {
    let form = c4_object(e, 0x100, &[(0x130, V_TEXT)]);
    e.mem.set_u32(form + 0xc, form_id);
    e.mem.set_u32(form + 0xe0, text);
    form
}

#[test]
fn script_commands_p4_show_quest_targets() {
    Diff::new(entry!(
        0x005c_b8e0,
        commands::b::script_show_quest_targets_function(commands::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[
        0x0068_15c0,
        0x0072_6070,
        0x0084_e3a0,
        0x007a_f430,
        0x0055_9450,
        0x0044_ddc0,
        0x0044_0d80,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let player = e.mem.alloc(0x20);
        e.mem.set_u32(0x011d_ea3c, player);
        e.register(0x0068_15c0, |_, a| a[0].into_ret());
        e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
        e.register(0x007a_f430, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register(0x0055_8dd0, |e, a| {
            (e.mem.u32(a[0] + 4) + 0x10 * a[1]).into_ret()
        });
        e.register(0x0095_2ba0, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register(0x005a_e380, |_, _| 2u32.into_ret());
        e.register(0x0040_37b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register(0x0040_37f0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x0040_6f60, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x0040_37d0, |_, _| Ret::default());
        c4_accept(e, &[0x0070_3c00]);
        e.register(V_TEXT, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
        // The active quest_data and its name.
        let quest_data = c4_object(e, 0x100, &[(0x138, V_TEXT)]);
        e.mem.set_u32(quest_data + 0xe0, 0x6001);
        e.mem
            .set_u32(player + 0x6b8, if case.word(0) >= 1 { quest_data } else { 0 });
        if case.word(0) == 1 {
            return c4_args(e, 0x40);
        }
        let thing = c4_named_form(e, 0x200, 0x6101);
        // The load-door lookup falls back to the target's own reference; give it a form whose
        // type is not a load door (it reads +0x20 of it).
        e.mem.set_u32(thing + 0x20, thing);
        let holder = c4_named_form(e, 0x201, 0x6102);
        let door = c4_named_form(e, 0x202, 0x6103);
        let door_form = e.mem.alloc(0x40);
        e.mem.set_u8(door_form + 4, 0x1c);
        e.mem.set_u32(door + 0x20, door_form);
        let wrong_door = c4_named_form(e, 0x203, 0x6104);
        let wrong_form = e.mem.alloc(0x40);
        e.mem.set_u8(wrong_form + 4, 0x1d);
        e.mem.set_u32(wrong_door + 0x20, wrong_form);
        let target = |e: &mut Engine, reference_a, reference_b, door: u32| {
            let t = e.mem.alloc(0x40);
            // The target's own reference, which GetReference(0) answers.
            e.mem.set_u32(t + 0xc, reference_a);
            e.mem.set_u32(t + 0x10, reference_a);
            e.mem.set_u32(t + 0x14, reference_b);
            if door != 0 {
                let link = e.mem.alloc(0x10);
                e.mem.set_u32(link, door);
                e.mem.set_u32(t + 0x24, link);
                e.mem.set_u32(t + 0x28, 1);
            }
            t
        };
        let first = target(e, thing, thing, 0);
        let second = target(e, thing, holder, door);
        let third = target(e, 0, holder, wrong_door);
        // A node holds its target at +0, the next node at +4; the third walk
        // meets a node without data after the first.
        let targets: &[u32] = match case.word(0) {
            2 => &[first, second, third],
            _ => &[first, 0, first],
        };
        let mut head = 0;
        for t in targets.iter().rev() {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, *t);
            e.mem.set_u32(node + 4, head);
            head = node;
        }
        e.mem.set_u32(player + 8, head);
        c4_args(e, 0x40)
    })
    .run()
    .assert_same();
}

// ---- Small functions of the third batch ---------------------------------------------------------

#[test]
fn script_commands_p4_small_c_functions() {
    // The active quest_data is the word at +0x6b8.
    Diff::new(entry!(0x005c_bb50, commands::c::fn_005cbb50(Ptr<_>) -> u32))
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let object = e.mem.alloc(0x700);
            e.mem.set_u32(object + 0x6b8, case.word(0));
            vec![object]
        })
        .run()
        .assert_same();
    // A quest_data target gives its first door or its own reference.
    Diff::new(entry!(0x005c_bb70, commands::c::fn_005cbb70(Ptr<_>) -> u32))
        .goes_by_address(&[0x0044_ddc0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
            e.register(0x0055_8dd0, |e, a| {
                (e.mem.u32(a[0] + 4) + 0x10 * a[1]).into_ret()
            });
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(target + 0xc, 0xaaa);
            if case.word(0) != 0 {
                let links = e.mem.alloc(0x20);
                e.mem.set_u32(links, 0xd01);
                e.mem.set_u32(target + 0x24, links);
                e.mem.set_u32(target + 0x28, 2);
            }
            vec![target]
        })
        .run()
        .assert_same();
    // The text copy is a call of __mbsnbcpy with the same words.
    Diff::new(entry!(0x005c_bd90, commands::c::fn_005cbd90(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x00ec_a903, |_, a| a[0].into_ret());
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    // The player's AI package flag is the byte at +0x79b.
    Diff::new(entry!(0x005c_c7a0, commands::c::fn_005cc7a0(Ptr<_>, u8)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let object = e.mem.alloc(0x800);
            e.mem.set_u32(object + 0x79b, case.word(0));
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
    // The flag bit is set through 0047dd50 with bit 2.
    Diff::new(entry!(0x005c_d8f0, commands::c::fn_005cd8f0(Ptr<_>, u8)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            c4_accept(e, &[0x0047_dd50]);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_this_condition_commands() {
    // False without thisObj (or_false), true without it (or_true); the callee's answer otherwise.
    Diff::new(entry!(0x005c_c370, commands::c::fn_005cc370(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_10b0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c3a0, commands::c::fn_005cc3a0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1150, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c3d0, commands::c::fn_005cc3d0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x0059_c860, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c400, commands::c::fn_005cc400(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1210, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c430, commands::c::fn_005cc430(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1770, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c460, commands::c::fn_005cc460(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1900, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c490, commands::c::fn_005cc490(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_19a0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c4c0, commands::c::fn_005cc4c0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1a40, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c910, commands::c::fn_005cc910(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1ad0, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_c940, commands::c::fn_005cc940(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1b80, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_caf0, commands::c::fn_005ccaf0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 0x40, 0x41])])
        .setup(|e, case| {
            e.register(0x005a_1c30, |_, a| (a[0] == 0x40).into_ret());
            c4_args(e, case.word(0))
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_null_condition_commands() {
    Diff::new(entry!(0x005c_d570, commands::c::fn_005cd570(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x005a_1d80, |_, a| (a[3] != 0).into_ret());
            let mut words = c4_args(e, 0x40);
            if case.word(0) == 0 {
                words[6] = 0;
            }
            words
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_d590, commands::c::fn_005cd590(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x005a_1de0, |_, a| (a[3] != 0).into_ret());
            let mut words = c4_args(e, 0x40);
            if case.word(0) == 0 {
                words[6] = 0;
            }
            words
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_d630, commands::c::fn_005cd630(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x005a_1e70, |_, a| (a[3] != 0).into_ret());
            let mut words = c4_args(e, 0x40);
            if case.word(0) == 0 {
                words[6] = 0;
            }
            words
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_quest_log_commands() {
    Diff::new(entry!(0x005c_bbb0, commands::c::fn_005cbbb0(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x0068_15c0, 0x0072_6070, 0x008d_8520])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0118_9000, 0x1000);
            e.register(0x0068_15c0, |_, a| a[0].into_ret());
            e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x005e_3fa0, |e, a| e.mem.u32(a[0] + 0x6c).into_ret());
            e.register(0x0060_fdb0, |e, a| e.mem.u32(a[0] + 0x70).into_ret());
            e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0x68).into_ret());
            e.register(0x004b_1050, |e, a| e.mem.u16(a[0] + 2).into_ret());
            e.register(0x004b_10a0, |e, a| e.mem.u16(a[0]).into_ret());
            e.register(0x004b_1070, |e, a| e.mem.u16(a[0] + 4).into_ret());
            e.register(0x0040_3df0, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0040_8da0, |e, a| e.mem.u32(a[0]).into_ret());
            c4_accept(
                e,
                &[
                    0x0096_a2d0,
                    0x0046_ffb0,
                    0x0040_3d30,
                    0x00ec_a903,
                    0x0070_3c00,
                ],
            );
            let month = e.mem.alloc(8);
            e.mem.set_u32(month + 4, 0x7777);
            e.mem.set_u32(0x0118_9588 + 8, month);
            let entry = |e: &mut Engine, year: u16, name: u32, text: u32| {
                let entry = e.mem.alloc(0x100);
                let date = e.mem.alloc(8);
                e.mem.set_u16(date, 2);
                e.mem.set_u16(date + 2, year);
                e.mem.set_u16(date + 4, 15);
                e.mem.set_u32(entry + 0x68, date);
                let holder = e.mem.alloc(0x40);
                e.mem.set_u32(holder + 0x30, name);
                e.mem.set_u32(entry + 0x6c, holder);
                e.mem.set_u32(entry + 0x70, text);
                entry
            };
            let first = entry(e, 277, 0x5001, 0x6001);
            let second = entry(e, 278, 0x5002, 0x6002);
            e.register_double(0x0060_d8f0, move |e, a| {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, second);
                e.mem.set_u32(a[0], first);
                e.mem.set_u32(a[0] + 4, node);
                Ret::default()
            });
            match case.word(0) {
                0 => c4_parse(e, true, &[0]),
                1 => c4_parse(e, true, &[1]),
                _ => c4_parse(e, false, &[]),
            }
            c4_args(e, 0x40)
        })
        .run()
        .assert_same();
    // The walk ends at a node without data.
    Diff::new(entry!(0x005c_bdb0, commands::c::fn_005cbdb0(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x0068_15c0, 0x0072_6070, 0x008d_8520])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x0118_9000, 0x1000);
            e.register(0x0068_15c0, |_, a| a[0].into_ret());
            e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x005e_3fa0, |e, a| e.mem.u32(a[0] + 0x6c).into_ret());
            e.register(0x0060_fdb0, |e, a| e.mem.u32(a[0] + 0x70).into_ret());
            e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0x68).into_ret());
            e.register(0x004b_1050, |e, a| e.mem.u16(a[0] + 2).into_ret());
            e.register(0x004b_10a0, |e, a| e.mem.u16(a[0]).into_ret());
            e.register(0x004b_1070, |e, a| e.mem.u16(a[0] + 4).into_ret());
            e.register(0x0040_3df0, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0040_8da0, |e, a| e.mem.u32(a[0]).into_ret());
            c4_accept(
                e,
                &[
                    0x0096_a2d0,
                    0x0046_ffb0,
                    0x0040_3d30,
                    0x00ec_a903,
                    0x0070_3c00,
                ],
            );
            let month = e.mem.alloc(8);
            e.mem.set_u32(month + 4, 0x7777);
            e.mem.set_u32(0x0118_9588 + 8, month);
            let entry = e.mem.alloc(0x100);
            let date = e.mem.alloc(8);
            e.mem.set_u16(date, 2);
            e.mem.set_u16(date + 2, 300);
            e.mem.set_u16(date + 4, 15);
            e.mem.set_u32(entry + 0x68, date);
            let holder = e.mem.alloc(0x40);
            e.mem.set_u32(holder + 0x30, 0x5003);
            e.mem.set_u32(entry + 0x6c, holder);
            e.mem.set_u32(entry + 0x70, 0x6003);
            e.register_double(0x0060_d8f0, move |e, a| {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, entry);
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, node);
                Ret::default()
            });
            c4_parse(e, case.word(0) != 0, &[0x4242]);
            c4_args(e, 0x40)
        })
        .run()
        .assert_same();
}

/// Registers the lock scene on `e`: the form's type at `+4`, the lock at `+0xd0`, the door
/// teleport data at `+0xd4`, and the slot `0xc8` of a reference at `0x0900_0700`.
fn c4_lock_world(e: &mut Engine) {
    c4_accept(
        e,
        &[
            0x0047_aec0,
            0x0057_2d30,
            0x0043_0a90,
            0x0057_89b0,
            0x0043_a210,
            0x0050_1a80,
            0x0050_18b0,
            0x0050_1b40,
            0x0050_1930,
            0x0070_3c00,
            0x0900_0700,
        ],
    );
    e.register(0x0056_9160, |e, a| e.mem.u32(a[0] + 0xd0).into_ret());
    e.register(0x0056_90a0, |e, a| {
        let lock = e.mem.alloc(8);
        e.mem.set_u8(lock, 0xff);
        e.mem.set_u32(a[0] + 0xd0, lock);
        lock.into_ret()
    });
    e.register(0x007a_f430, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
    e.register(0x0040_1170, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
    e.register(0x0056_8e50, |e, a| e.mem.u32(a[0] + 0xd4).into_ret());
    e.register(0x0055_d520, |_, _| 0x5eedu32.into_ret());
}

/// A reference with a form of `form_type`, optionally locked, with `teleport` data.
fn c4_lockable(e: &mut Engine, form_type: u8, locked: bool, teleport: u32) -> u32 {
    let reference = c4_object(e, 0x100, &[(0xc8, 0x0900_0700)]);
    let form = e.mem.alloc(0x10);
    e.mem.set_u8(form + 4, form_type);
    e.mem.set_u32(reference + 0x20, form);
    if locked {
        let lock = e.mem.alloc(8);
        e.mem.set_u8(lock, 0xff);
        e.mem.set_u32(reference + 0xd0, lock);
    }
    e.mem.set_u32(reference + 0xd4, teleport);
    reference
}

#[test]
fn script_commands_p4_lock_and_unlock() {
    Diff::new(entry!(0x005c_bf80, commands::c::script_lock_function(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x007a_f430])
        // The level: inside the clamp, above it, and negative.
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0x10, 0x17]),
            Input::Flag,
            Input::Of(&[0, 3, 9, 0xffff_fffc]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            c4_lock_world(e);
            let reference = c4_lockable(e, case.word(1) as u8, case.word(2) != 0, 0x7e1);
            c4_set_echo(e, case.word(5) != 0);
            c4_parse(e, case.word(6) != 0, &[case.word(3), case.word(4)]);
            c4_args(e, if case.word(0) != 0 { reference } else { 0 })
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_c120, commands::c::script_unlock_function(commands::ScriptArgs) -> bool),
    )
    .goes_by_address(&[0x007a_f430])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x10, 0x17]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        c4_lock_world(e);
        let reference = c4_lockable(e, case.word(1) as u8, case.word(2) != 0, 0x7e1);
        c4_set_echo(e, case.word(4) != 0);
        c4_parse(e, case.word(5) != 0, &[case.word(3)]);
        c4_args(e, if case.word(0) != 0 { reference } else { 0 })
    })
    .run()
    .assert_same();
}

// Fake virtual functions of the package scene.
const V_A: u32 = 0x0900_0700;
const V_B: u32 = 0x0900_0701;
const V_C: u32 = 0x0900_0702;
const V_D: u32 = 0x0900_0703;
/// Answers whether the byte at `+0xff` of the object is 1 (an actor).
const V_IS_ACTOR: u32 = 0x0900_0704;
/// Answers the dword at `+0xe0` of the object.
const V_FIELD_E0: u32 = 0x0900_0706;

/// The package scene (see the translation's unit test): the actor with its process
/// (`+0xf8`), the package as the process's current one (`+0xe0`) and the package's procedure
/// type at `+0x18`.
fn c4_package_world(e: &mut Engine) -> (u32, u32, u32) {
    e.map(0x011d_e000, 0x1000);
    e.map(0x011e_0000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.set_global(0x0101_2070, 1.0f64);
    e.register(0x00ec_43fb, |e, a| {
        (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
            a[0]
        } else {
            0
        })
        .into_ret()
    });
    c4_accept(
        e,
        &[
            0x005a_c750,
            0x0067_77b0,
            0x0056_ae10,
            0x0067_4e00,
            0x0069_3d50,
            0x0096_d470,
            0x0096_d450,
            V_A,
            V_B,
            V_C,
            V_D,
        ],
    );
    e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
    e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
    e.register(0x0093_36c0, |e, a| (e.mem.u8(a[0] + 0xfc) != 0).into_ret());
    e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0xf8).into_ret());
    e.register(0x0096_11e0, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register(0x0056_9b80, |_, _| 0x1357u32.into_ret());
    e.register(0x0043_0830, |_, a| (a[0] + 0x24).into_ret());
    e.register(0x008d_6f30, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(0x0057_5d70, |e, a| e.mem.u32(a[0] + 0xd0).into_ret());
    e.register(0x0045_cd60, |e, a| e.mem.u32(a[0] + 0x28).into_ret());
    e.register(0x0086_7da0, |_, a| {
        assert_eq!(a, [0x011d_e7b8]);
        14.5f64.into_ret()
    });
    let process = c4_object(
        e,
        0x100,
        &[
            (0x22c, V_FIELD_E0),
            (0x59c, V_C),
            (0x5a8, V_D),
            (0x598, V_A),
        ],
    );
    let actor = c4_object(
        e,
        0x100,
        &[(0x288, V_B), (0x1f4, 0x0900_0002), (0x2f4, V_B)],
    );
    e.mem.set_u8(actor + 0xff, 1);
    e.register(0x0900_0002, |_, a| (a[0] + 0xe4).into_ret());
    e.mem.set_u32(actor + 0xf8, process);
    e.mem.set_f32(actor + 0x24 + 8, 1.5);
    e.mem.set_u32(actor + 0x40, 0xce11);
    e.mem.set_u32(actor + 0xd0, 0x5ace);
    let package = e.mem.alloc(0x40);
    e.mem.set_u32(package + 0x18, 0xffff_ffff);
    (actor, process, package)
}

#[test]
fn script_commands_p4_replace_package() {
    Diff::new(entry!(0x005c_c4f0, commands::c::fn_005cc4f0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .goes_by_address(&[0x008d_8520, 0x0045_cd60])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0xffff_ffff, 4]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            let (actor, process, package) = c4_package_world(e);
            let old = e.mem.alloc(0x10);
            e.mem
                .set_u32(process + 0xe0, if case.word(3) != 0 { old } else { 0 });
            e.mem.set_u32(process + 0x28, case.word(1));
            e.mem.set_u32(package + 0x18, case.word(2));
            e.mem.set_u8(actor + 0xfc, case.word(0) as u8);
            if case.word(4) != 0 {
                e.mem.set_u32(0x011d_ea3c, actor);
            }
            c4_parse(e, true, &[package]);
            c4_args(e, actor)
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_stop_package() {
    Diff::new(entry!(0x005c_c7c0, commands::c::fn_005cc7c0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .goes_by_address(&[0x008d_8520])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.register(0x00ec_43fb, |e, a| {
                (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
                    a[0]
                } else {
                    0
                })
                .into_ret()
            });
            c4_accept(e, &[0x005a_c750, 0x0041_cc60, 0x0049_8910, V_A, V_B, V_C]);
            e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
            e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
            e.register(0x0088_1510, |e, a| e.mem.u32(a[0] + 0xd0).into_ret());
            e.register(0x0067_4d40, |e, a| (e.mem.u8(a[0] + 0xd4) != 0).into_ret());
            e.register(0x0041_cb10, |_, a| (a[0] + 0x1000).into_ret());
            e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0xf8).into_ret());
            e.register(0x0095_0a60, |_, a| (0xa00 + a[1]).into_ret());
            let process = c4_object(e, 0x100, &[(0x234, V_A), (0x24, V_B)]);
            let actor = c4_object(e, 0x100, &[(0x434, V_C)]);
            e.mem.set_u8(actor + 0xff, 1);
            e.mem.set_u32(actor + 0xf8, process);
            let package = e.mem.alloc(0x40);
            e.mem.set_u8(package + 0xd4, case.word(0) as u8);
            e.mem
                .set_u32(actor + 0xd0, if case.word(1) != 0 { package } else { 0 });
            if case.word(2) != 0 {
                e.mem.set_u32(0x011d_ea3c, actor);
            }
            e.mem.set_u8(actor + 0x79b, 1);
            c4_args(e, actor)
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_flames() {
    Diff::new(
        entry!(0x005c_c970, commands::c::script_add_flames_function(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let reference = c4_flames_world(e, case.word(0) != 0, case.word(1) != 0);
        let answer = case.word(2) as u8;
        e.register_double(0x0057_7e20, move |_, _| answer.into_ret());
        c4_set_echo(e, case.word(3) != 0);
        c4_args(e, if case.word(0) != 0 { reference } else { 0 })
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_ca50, commands::c::script_remove_flames_function(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let reference = c4_flames_world(e, case.word(0) != 0, case.word(1) != 0);
            let answer = case.word(2) as u8;
            e.register_double(0x0057_8300, move |_, _| answer.into_ret());
            c4_set_echo(e, case.word(3) != 0);
            c4_args(e, if case.word(0) != 0 { reference } else { 0 })
        })
        .run()
        .assert_same();
}

/// Registers the flames scene on `e`: a reference whose 3D object (slot `0x1d0`) is at `+0xe0`;
/// the object's node (slot `0xc`) is at its `+0xe0`; `with_object` says whether the 3D object
/// exists, `with_node` whether the object answers a node. Answers the reference.
fn c4_flames_world(e: &mut Engine, with_object: bool, with_node: bool) -> u32 {
    e.register(0x00ec_43fb, |e, a| {
        (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
            a[0]
        } else {
            0
        })
        .into_ret()
    });
    c4_accept(e, &[0x00a5_a040, 0x0043_d410, 0x00a5_9c60, 0x0070_3c00]);
    e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
    let object = c4_object(e, 0x100, &[(0xc, V_FIELD_E0)]);
    e.mem
        .set_u32(object + 0xe0, if with_node { 0x40de } else { 0 });
    let reference = c4_object(e, 0x100, &[(0x1d0, V_FIELD_E0)]);
    e.mem
        .set_u32(reference + 0xe0, if with_object { object } else { 0 });
    reference
}

/// Fake virtual functions of the move scene.
const V_FLAG_FD: u32 = 0x0900_0705;

/// Registers the `MoveTo` scene on `e` (see the translation's unit test) and answers the player.
fn c4_move_world(e: &mut Engine) -> u32 {
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    let player = c4_object(e, 0x900, &[(0x22c, V_FIELD_E0), (0x100, V_IS_ACTOR)]);
    e.mem.set_u32(0x011d_ea3c, player);
    e.register(V_IS_ACTOR, |e, a| (e.mem.u8(a[0] + 0xff) == 1).into_ret());
    e.register(V_FLAG_FD, |e, a| e.mem.u8(a[0] + 0xfd).into_ret());
    e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
    c4_accept(
        e,
        &[
            0x0097_2840,
            0x0088_d640,
            0x0057_57d0,
            0x0057_5770,
            0x0044_0460,
            0x0043_fa80,
            0x00c6_bd00,
            0x0043_d410,
            0x00a5_9c60,
            0x0057_3800,
            0x008b_3ab0,
            0x008b_cd20,
            0x008c_4640,
            0x005b_5e40,
            0x0095_2c30,
            0x0070_3da0,
            0x0070_3c00,
            0x0093_be30,
            V_A,
            V_B,
            V_C,
            V_D,
        ],
    );
    e.register(0x008d_6f30, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(0x0057_5d70, |e, a| e.mem.u32(a[0] + 0xd0).into_ret());
    e.register(0x0043_0830, |_, a| (a[0] + 0x24).into_ret());
    e.register(0x0900_0002, |_, a| (a[0] + 0xe4).into_ret());
    // The process is kept at +0xf0 (the object's +0xf8.. would overlap the +0xfa byte CAN_BE_MOVED reads).
    e.register(0x008d_8520, |e, a| e.mem.u32(a[0] + 0xf0).into_ret());
    e.register(0x0045_11e0, |e, a| {
        (a[1] != 0 && e.mem.u8(a[1]) == 1).into_ret()
    });
    e.register(0x0057_5830, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 0xb0 + 4 * i, word);
        }
        Ret::default()
    });
    e.register(0x0056_fa00, |_, a| a[1].into_ret());
    e.register(0x0093_06d0, |e, a| e.mem.u32(a[0] + 0xf4).into_ret());
    e.register(0x0056_20e0, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 0xb0 + 4 * i, word);
        }
        Ret::default()
    });
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0045_6540, |_, a| a[0].into_ret());
    e.register(0x0042_5fd0, |e, a| (e.mem.u8(a[0] + 1) == 1).into_ret());
    player
}

/// A reference with the given slots; `actor` sets what slot `0x100` answers, `flag` the byte
/// `+0xfd` slot `0xfc` answers.
fn c4_movable(e: &mut Engine, actor: bool, flag: bool) -> u32 {
    let reference = c4_object(
        e,
        0x100,
        &[
            (0xfc, V_FLAG_FD),
            (0x100, V_IS_ACTOR),
            (0x1d0, V_FIELD_E0),
            (0x1f4, 0x0900_0002),
            (0x1c4, V_A),
        ],
    );
    e.mem.set_u8(reference + 0xfd, flag as u8);
    e.mem.set_u8(reference + 0xff, actor as u8);
    reference
}

/// A target at cell `cell` (its byte at `+0` is `loaded`), world space `0x5ace` (when `world`),
/// rotation (0.5, 0.75, 1.25) and position (10, 20, 30).
fn c4_move_target(e: &mut Engine, loaded: bool, world: bool) -> u32 {
    let target = c4_movable(e, false, false);
    let cell = e.mem.alloc(8);
    e.mem.set_u8(cell, loaded as u8);
    e.mem.set_u32(target + 0x40, cell);
    e.mem.set_u32(target + 0xd0, if world { 0x5ace } else { 0 });
    for (i, value) in [0.5f32, 0.75, 1.25].iter().enumerate() {
        e.mem.set_f32(target + 0x24 + 4 * i as u32, *value);
    }
    for (i, value) in [10.0f32, 20.0, 30.0].iter().enumerate() {
        e.mem.set_f32(target + 0xe4 + 4 * i as u32, *value);
    }
    target
}

#[test]
fn script_commands_p4_move_base() {
    // 0: a plain reference in a loaded cell; 1: the target's cell not loaded, the reference's
    // flag set; 2: an actor with a process; 3: an actor without a process; 4: the player;
    // 5: the player whose slot 0x22c says stop; 6: the player into an interior cell;
    // 7: a reference with a loaded own cell, a controller and its flag set.
    Diff::new(entry!(
        0x005c_cb20,
        commands::c::script_move_to_function_base(Ptr<_>, Ptr<_>, f32, f32, f32) -> ()
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[0x008d_8520])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let player = c4_move_world(e);
        let scenario = case.word(0);
        let loaded = scenario != 1;
        let target = c4_move_target(e, loaded, scenario != 1 && scenario != 6);
        let reference = match scenario {
            2 | 3 => c4_movable(e, true, false),
            4 | 5 | 6 => player,
            _ => c4_movable(e, false, scenario == 1 || scenario == 7),
        };
        if scenario == 1 {
            e.set_global(0x0101_6970, 0x7f7f_ffffu32);
        }
        if scenario == 2 {
            let process = c4_object(e, 0x100, &[(0x28, V_B), (0x24, V_C), (0x4bc, V_FIELD_E0)]);
            e.mem.set_u32(process + 0xe0, 1);
            e.mem.set_u32(reference + 0xf0, process);
        }
        if scenario == 5 {
            e.mem.set_u32(player + 0xe0, 1);
        }
        if scenario == 6 {
            // An interior cell: the request names the cell, not a world space.
            let cell = e.mem.u32(target + 0x40);
            e.mem.set_u8(cell + 1, 1);
        }
        if scenario == 7 {
            // A loaded own cell (the reference's slot 0x1c4 is asked) and a controller.
            let own_cell = e.mem.alloc(8);
            e.mem.set_u8(own_cell, 1);
            e.mem.set_u32(reference + 0x40, own_cell);
            let controller = e.mem.alloc(0x100);
            e.mem.set_u32(reference + 0xf4, controller);
        }
        vec![
            reference,
            target,
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_move_to_commands() {
    Diff::new(
        entry!(0x005c_cf50, commands::c::script_move_to_function(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[0x008d_8520, 0x0084_e3a0])
    .inputs(&[
        Input::Of(&[0, 2, 1]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        c4_move_world(e);
        c4_accept(e, &[0x0045_37b0, 0x0087_a8b0, 0x008f_e9e0]);
        e.register(0x0057_2c80, |e, a| (e.mem.u8(a[0] + 0xfa) == 0).into_ret());
        e.register(0x0046_9860, |_, a| (a[1] == 0x77).into_ret());
        e.register(0x0043_d4d0, |_, a| {
            assert_eq!(a, [0x011c_3ea4]);
            (0x011c_3ea4 + 4).into_ret()
        });
        e.register(0x0045_37b0, |_, _| 0x3333u32.into_ret());
        e.register(0x0093_1850, |e, a| e.mem.u32(a[0] + 0xe8).into_ret());
        e.mem.set_u32(0x011c_3f2c, 0x4444);
        let script_form = c4_object(e, 0x100, &[(0x130, V_FIELD_E0)]);
        e.mem.set_u32(
            script_form + 0xc,
            if case.word(4) != 0 { 0x77 } else { 0x66 },
        );
        e.mem.set_u32(script_form + 0xe0, 0x7001);
        let target = c4_move_target(e, true, true);
        let mut reference = c4_movable(e, false, false);
        e.mem.set_u32(0x011c_3ea4 + 4, case.word(0));
        if case.word(0) == 2 {
            reference = c4_movable(e, true, false);
            let process = c4_object(e, 0x100, &[(0x4bc, V_FIELD_E0), (0x28, V_B), (0x24, V_C)]);
            e.mem.set_u32(reference + 0xf0, process);
            e.mem.set_u32(process + 0xe0, 0);
        }
        if case.word(3) != 0 {
            // A reference that cannot be moved: the message, the form ID check and the report.
            e.mem.set_u8(reference + 0xfa, 1);
            e.mem.set_u32(reference + 0xc, 0x55);
            e.mem.set_u32(reference + 0xe0, 0x7002);
            e.mem.set_u32(e.mem.u32(reference) + 0x130, V_FIELD_E0);
            c4_set_echo(e, true);
        }
        c4_parse(
            e,
            case.word(1) != 0,
            &[
                if case.word(2) != 0 { target } else { 0 },
                1.0f32.to_bits(),
                2.0f32.to_bits(),
                3.0f32.to_bits(),
            ],
        );
        let mut words = c4_args(e, reference);
        words[4] = script_form;
        words
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_move_to_fade() {
    Diff::new(entry!(0x005c_d0e0, commands::c::fn_005cd0e0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .goes_by_address(&[0x008d_8520, 0x0084_e3a0])
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            c4_move_world(e);
            c4_accept(e, &[0x0045_37b0, 0x0087_a8b0, 0x008f_e9e0]);
            e.register(0x0057_2c80, |e, a| (e.mem.u8(a[0] + 0xfa) == 0).into_ret());
            e.register(0x0043_d4d0, |_, a| {
                assert_eq!(a, [0x011c_3ea4]);
                (0x011c_3ea4 + 4).into_ret()
            });
            e.register(0x0093_1850, |e, a| e.mem.u32(a[0] + 0xe8).into_ret());
            e.mem.set_u32(0x011c_3ea4 + 4, case.word(0));
            let script_form = c4_object(e, 0x100, &[(0x130, V_FIELD_E0)]);
            e.mem.set_u32(
                script_form + 0xc,
                if case.word(4) != 0 { 0x77 } else { 0x66 },
            );
            let target = c4_move_target(e, true, true);
            let reference = c4_movable(e, case.word(1) != 0, false);
            if case.word(1) != 0 {
                let process = c4_object(e, 0x100, &[(0x4bc, V_FIELD_E0), (0x28, V_B), (0x24, V_C)]);
                e.mem.set_u32(reference + 0xf0, process);
                e.mem.set_u32(reference + 0xe8, case.word(2));
            }
            if case.word(3) != 0 {
                // A reference that cannot be moved: the message, the form ID check and the report.
                e.mem.set_u8(reference + 0xfa, 1);
                e.mem.set_u32(reference + 0xc, 0x55);
                e.mem.set_u32(reference + 0xe0, 0x7002);
                e.mem.set_u32(e.mem.u32(reference) + 0x130, V_FIELD_E0);
                c4_set_echo(e, true);
            }
            c4_parse(
                e,
                true,
                &[
                    if case.word(2) != 2 { target } else { 0 },
                    1.0f32.to_bits(),
                    2.0f32.to_bits(),
                    3.0f32.to_bits(),
                ],
            );
            let mut words = c4_args(e, reference);
            words[4] = script_form;
            words
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_move_to_quest_target() {
    Diff::new(entry!(
        0x005c_d330,
        commands::c::script_move_to_quest_target_function(commands::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .goes_by_address(&[0x008d_8520, 0x0068_15c0, 0x0072_6070, 0x0044_0d80])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let player = c4_move_world(e);
        e.mem.set_u32(player + 0x6b8, u32::from(case.word(0) != 0));
        e.register(0x0095_2ba0, |e, a| e.mem.u32(a[0] + 0x6b0).into_ret());
        e.register(0x0068_15c0, |_, a| a[0].into_ret());
        e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
        // Two targets in the list; the target's own reference is its +0xc.
        let first = e.mem.alloc(0x40);
        let second = e.mem.alloc(0x40);
        let reference_a = c4_move_target(e, true, true);
        let reference_b = c4_move_target(e, true, true);
        // GetReference(1) answers the target's own reference (0xc) when the form's 0x20 flag is
        // clear, as it is here.
        e.mem.set_u32(first + 0xc, reference_a);
        e.mem.set_u32(second + 0xc, reference_b);
        let mut list = 0;
        for target in [second, first] {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, target);
            e.mem.set_u32(node + 4, list);
            list = node;
        }
        e.mem.set_u32(player + 0x6b0, list);
        c4_parse(e, true, &[case.word(1)]);
        c4_args(e, 0x40)
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_process_and_crime() {
    Diff::new(entry!(0x005c_c240, commands::c::fn_005cc240(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Of(&[0, 1, 9]), Input::Flag])
        .setup(|e, case| {
            e.map(0x011e_0000, 0x1000);
            e.register(0x0097_2600, |_, a| (a[1] == 9).into_ret());
            e.register(0x00ec_43fb, |e, a| {
                (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
                    a[0]
                } else {
                    0
                })
                .into_ret()
            });
            let actor = c4_object(e, 0x100, &[]);
            e.mem.set_u8(actor + 0xff, case.word(1) as u8);
            c4_parse(e, true, &[1, 2, case.word(0)]);
            c4_args(e, actor)
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_c2f0, commands::c::script_get_crime_function(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.register(0x005a_0f90, |_, a| (a[1] == 5).into_ret());
        c4_parse(e, case.word(1) != 0, &[case.word(0), 6]);
        c4_args(e, if case.word(2) != 0 { 0x40 } else { 0 })
    })
    .run()
    .assert_same();
}

#[test]
fn script_commands_p4_remaining_commands() {
    // GetIsCurrentPackage: forwards the package when thisObj and it are given.
    Diff::new(entry!(
        0x005c_d440,
        commands::c::script_get_is_current_package_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 0x99])])
    .setup(|e, case| {
        e.register(0x005a_1c90, |_, a| (a[0] == 0x40).into_ret());
        c4_parse(e, true, &[case.word(1)]);
        c4_args(e, if case.word(0) != 0 { 0x40 } else { 0 })
    })
    .run()
    .assert_same();
    // The text goes to the object of slot 0x1b8 through its slot 0x124.
    Diff::new(entry!(0x005c_d4b0, commands::c::fn_005cd4b0(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let target = c4_object(e, 0x100, &[(0x124, V_B)]);
            let this_obj = c4_object(e, 0x100, &[(0x1b8, V_FIELD_E0)]);
            e.mem
                .set_u32(this_obj + 0xe0, if case.word(0) != 0 { target } else { 0 });
            c4_accept(e, &[V_B]);
            e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
            c4_parse(e, case.word(1) != 0, &[]);
            c4_args(e, this_obj)
        })
        .run()
        .assert_same();
    // WakeUpPC stores the hours of a sleeping player.
    Diff::new(
        entry!(0x005c_d5b0, commands::c::script_wake_up_pc_function(commands::ScriptArgs) -> bool),
    )
    .inputs(&[Input::Of(&[0, 6, 0xffff_fffd]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let player = e.mem.alloc(0x700);
        e.mem.set_u32(0x011d_ea3c, player);
        e.register(0x005a_1e50, |e, a| e.mem.u8(a[0] + 0x658).into_ret());
        e.mem.set_u8(player + 0x658, case.word(1) as u8);
        c4_accept(e, &[0x005c_1a00, 0x0070_55c0]);
        c4_parse(e, case.word(2) != 0, &[case.word(0)]);
        c4_args(e, 0)
    })
    .run()
    .assert_same();
    // SelectPlayerSpell: a spell, a book, another form, no form.
    Diff::new(entry!(
        0x005c_d750,
        commands::c::script_select_player_spell_function(commands::ScriptArgs) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let player = e.mem.alloc(0x20);
        e.mem.set_u32(0x011d_ea3c, player);
        c4_accept(e, &[0x0094_c8e0, 0x0094_c950, 0x0070_3c00]);
        e.register(0x00ec_43fb, |e, a| {
            assert_eq!(a[2], 0x0118_3028);
            let offset = match a[3] {
                0x0118_3060 => 0xf0,
                0x0118_a650 => 0xf1,
                other => panic!("unexpected target type {other:08x}"),
            };
            (if e.mem.u8(a[0] + offset) == 1 {
                a[0]
            } else {
                0
            })
            .into_ret()
        });
        e.register(0x0040_8da0, |_, a| (a[0] + 0x100).into_ret());
        let form = e.mem.alloc(0x100);
        let kind = case.word(0);
        e.mem.set_u8(form + 0xf0, u8::from(kind == 1));
        e.mem.set_u8(form + 0xf1, u8::from(kind == 2));
        let form = if kind == 0 { 0 } else { form };
        c4_set_echo(e, case.word(1) != 0);
        c4_parse(e, true, &[form]);
        c4_args(e, 0x40)
    })
    .run()
    .assert_same();
    // The two flag-setting commands.
    Diff::new(entry!(0x005c_d870, commands::c::fn_005cd870(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0, 3, 0xffff_fffe])])
        .setup(|e, case| {
            c4_accept(e, &[0x0047_dd50]);
            c4_parse(
                e,
                true,
                &[if case.word(0) != 0 { 0x1000 } else { 0 }, case.word(1)],
            );
            c4_args(e, 0x40)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_d910, commands::c::fn_005cd910(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag, Input::Of(&[0, 3, 0xffff_fffe])])
        .setup(|e, case| {
            let form = c4_object(e, 0x100, &[(0xcc, V_A)]);
            c4_accept(e, &[V_A]);
            c4_parse(
                e,
                true,
                &[if case.word(0) != 0 { form } else { 0 }, case.word(1)],
            );
            c4_args(e, 0x40)
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_worn_items() {
    Diff::new(entry!(0x005c_d650, commands::c::fn_005cd650(commands::ScriptArgs) -> bool))
        .goes_by_address(&[0x008d_8520, 0x007a_f430])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            e.register(0x00ec_43fb, |e, a| {
                (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
                    a[0]
                } else {
                    0
                })
                .into_ret()
            });
            c4_accept(e, &[0x008a_8010, 0x005f_9e00, 0x0060_6540]);
            e.register(0x0056_6950, |e, a| (e.mem.u8(a[0] + 0xfc) != 0).into_ret());
            e.register(0x007a_f430, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
            e.register(V_FLAG_FD, |e, a| e.mem.u8(a[0] + 0xfd).into_ret());
            e.register(V_FIELD_E0, |e, a| e.mem.u32(a[0] + 0xe0).into_ret());
            let actor = c4_object(e, 0x100, &[(0x21c, V_FLAG_FD), (0x1e8, V_FIELD_E0)]);
            e.mem.set_u8(actor + 0xff, 1);
            let form = e.mem.alloc(0x10);
            e.mem.set_u32(actor + 0x20, form);
            e.mem.set_u32(actor + 0xe0, 0x0ccc);
            e.mem.set_u8(actor + 0xfc, case.word(0) as u8);
            e.mem.set_u8(actor + 0xfd, case.word(1) as u8);
            // The seam around the worn items' renewal (JIP LN NVSE's LockEquipment): a handler
            // records the words it is given, so both bodies must call it.
            e.register(0x00ff_4000, |_, _| Ret::default());
            e.on_site(
                engine_core::extend::SiteSlot::new(engine_core::extend::Owner::Jip, 0x005c_d736),
                |e, a| {
                    e.call(0x00ff_4000, a);
                    None
                },
            );
            c4_parse(e, case.word(2) != 0, &[9]);
            c4_args(e, actor)
        })
        .run()
        .assert_same();
}

#[test]
fn script_commands_p4_mod_disposition() {
    Diff::new(
        entry!(0x005c_8510, commands::a::script_mod_disposition(commands::ScriptArgs) -> bool),
    )
    .inputs(&[
        Input::Of(&[0, 0x77]),
        Input::Of(&[0, 0xffff_fffb]),
        Input::Flag,
    ])
    .setup(|e, case| {
        e.register(0x0059_fdb0, |_, _| true.into_ret());
        e.register(0x0900_0100, |_, _| Ret::default());
        e.register(0x00ec_43fb, |e, a| {
            (if a[0] != 0 && e.mem.u8(a[0] + 0xff) == 1 {
                a[0]
            } else {
                0
            })
            .into_ret()
        });
        c4_parse(e, case.word(2) != 0, &[case.word(0), case.word(1)]);
        let vtable = e.mem.alloc(0x800);
        e.mem.set_u32(vtable + 0x460, 0x0900_0100);
        let actor = e.mem.alloc(0x100);
        e.mem.set_u32(actor, vtable);
        e.mem.set_u8(actor + 0xff, 1);
        c4_args(e, actor)
    })
    .run()
    .assert_same();
}

// ---- The run manager's small members -----------------------------------------------------------

/// The file reader's swap of four and eight bytes, in place.
fn swap_doubles(e: &mut Engine) {
    e.register(0x0040_1080, |e, a| {
        let word = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], word.swap_bytes());
        Ret::default()
    });
    e.register(0x0047_17f0, |e, a| {
        let low = e.mem.u32(a[0]).swap_bytes();
        let high = e.mem.u32(a[0] + 4).swap_bytes();
        e.mem.set_u32(a[0], high);
        e.mem.set_u32(a[0] + 4, low);
        Ret::default()
    });
}

#[test]
fn scripts_profiler_timer_adds_seconds() {
    Diff::new(entry!(
        0x005e_1140,
        run_manager::profiler_add_seconds(Ptr<_>, f32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word, Input::F32])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x34, case.word(0));
        vec![this, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_console_echo_reads_the_thread_byte() {
    Diff::new(entry!(0x005e_23f0, run_manager::console_echo() -> u8))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let tls = e.tls();
            e.mem.set_u32(tls + 0x268, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_runner_reports_an_error() {
    Diff::new(entry!(
        0x005e_2410,
        run_manager::report_error(Ptr<_>, Ptr<_>, u32, run_manager::VarArgs)
    ))
    .family(&scripts::SCRIPTS)
    // The native report reads the console-echo byte in its own body; the translation calls it.
    .ignore_calls(&[0x005e_23f0])
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x20);
        let script = e.mem.alloc(0x60);
        e.mem.set_u32(script + 0x18 + 8, 0x40);
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, case.word(0) as u8);
        let echo = case.word(1);
        e.register_double(0x0040_7000, move |e, a| {
            e.mem.set_u32(a[0], echo);
            Ret::default()
        });
        e.register(0x0046_4f30, |_, a| a[0].into_ret());
        e.register(0x0070_3c00, |_, _| Ret::default());
        e.register(0x005b_5e40, |_, _| Ret::default());
        let arguments = match case.word(2) {
            0 => vec![],
            1 => vec![0x1111],
            _ => vec![0x2222, 0x3333],
        };
        let mut words = vec![this, script, 0x0103_0000];
        words.extend(arguments);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_runner_stores_an_error_code() {
    Diff::new(entry!(
        0x005e_24b0,
        run_manager::set_error_code(Ptr<_>, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, 0xaaaa_aaaa);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_manager_clear_frees_the_runner() {
    Diff::new(entry!(0x005e_2550, run_manager::manager_clear(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = e.mem.alloc(8);
            if case.word(0) != 0 {
                let runner = e.mem.alloc(0x10);
                e.mem.set_u32(this, runner);
            }
            e.mem.set_u32(this + 4, 0x1234);
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_script_variable_swaps_its_words() {
    Diff::new(entry!(
        0x005e_2870,
        run_manager::swap_script_variable(Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        swap_doubles(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, case.word(0));
        e.mem
            .set_u64(this + 8, u64::from(case.word(0)) << 32 | 0x1234);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_script_variable_load_reads_slsd() {
    Diff::new(entry!(
        0x005e_2a20,
        run_manager::script_variable_load(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        swap_doubles(e);
        let this = e.mem.alloc(0x20);
        let file = if case.word(0) == 0 { 0 } else { e.mem.alloc(8) };
        if file != 0 {
            // 1, 2: the SLSD chunk (swapping or not); 3: another chunk.
            let chunk = if case.word(0) == 3 {
                0x4d41_4e43
            } else {
                0x4453_4c53
            };
            e.mem.set_u32(file, chunk);
            e.mem.set_u32(file + 4, u32::from(case.word(0) == 2));
        }
        e.register(0x0047_26b0, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0047_2890, |_, _| Ret::default());
        e.register(0x0040_1680, |e, a| e.mem.u32(a[0] + 4).into_ret());
        vec![this, file]
    })
    .run()
    .assert_same();
}

// ---- The quest_data records' small members ----------------------------------------------------------

/// A list of (item, next) nodes, the last next 0; an empty list is 0.
fn nodes(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// Doubles for the list walk: the leaves (`006815c0`, `008256d0`, `00726070`) are the real native
/// ones, so a node is (item, next) as in the game. Removing the head copies the next node's
/// words into it.
fn list_doubles(e: &mut Engine) {
    e.register(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let (item, after) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + 4))
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
}

/// A stage (0x20 bytes, its item list at +4) whose list holds `items`.
fn stage_with_items(e: &mut Engine, items: &[u32]) -> u32 {
    let stage = e.mem.alloc(0x20);
    list_doubles(e);
    e.register(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    let list = nodes(e, items);
    e.mem.set_u32(stage + 4, list);
    stage
}

/// A stage item (0x74 bytes) whose first byte is `byte` and whose log date is `log_date`.
fn stage_item(e: &mut Engine, byte: u8, log_date: u32) -> u32 {
    let item = e.mem.alloc(0x74);
    e.mem.set_u8(item, byte);
    e.mem.set_u32(item + 0x68, log_date);
    item
}

/// The stand-ins the stage item destructor reaches, and its two globals' page.
fn destructor_doubles(e: &mut Engine) {
    e.map(0x011c_b000, 0x1000);
    for addr in [
        0x0040_37f0,
        0x007b_3fa0,
        0x005a_a1a0,
        0x0068_08b0,
        0x0040_1030,
        0x0046_ffb0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
}

#[test]
fn scripts_stage_data_construct_zeroes_two_bytes() {
    Diff::new(entry!(
        0x0060f240,
        quest_records::stage_data_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_cleanup_clears_the_list_and_the_member() {
    Diff::new(entry!(0x0060f260, quest_records::stage_cleanup(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            destructor_doubles(e);
            let items: Vec<u32> = match case.word(0) {
                0 => vec![],
                1 => vec![stage_item(&mut *e, 1, 0), 0],
                _ => vec![stage_item(&mut *e, 2, 0), stage_item(&mut *e, 0, 0)],
            };
            e.register(0x005d_c980, |e, a| {
                (0xffff_ff00 | u32::from(e.mem.u8(a[0]))).into_ret()
            });
            vec![stage_with_items(e, &items)]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_stage_finds_the_first_item_with_the_byte() {
    Diff::new(entry!(
        0x0060f2c0,
        quest_records::stage_find_item(Ptr<_>, u8) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 2, 3]), Input::Word])
    .setup(|e, case| {
        list_doubles(e);
        e.register(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
        e.register(0x005d_c980, |e, a| {
            (0xffff_ff00 | u32::from(e.mem.u8(a[0]))).into_ret()
        });
        let count = case.word(0);
        let items: Vec<u32> = (0..count).map(|i| stage_item(e, i as u8, 0)).collect();
        let stage = e.mem.alloc(0x20);
        let list = nodes(e, &items);
        e.mem.set_u32(stage + 4, list);
        vec![stage, case.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_clear_item_list_deletes_every_item() {
    Diff::new(entry!(
        0x0060f3a0,
        quest_records::stage_clear_item_list(Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        destructor_doubles(e);
        let items: Vec<u32> = match case.word(0) {
            0 => vec![],
            1 => vec![stage_item(e, 1, 0), 0, stage_item(e, 2, 0)],
            _ => vec![0, stage_item(e, 3, 0)],
        };
        vec![stage_with_items(e, &items)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0060f410,
        quest_records::stage_item_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case| {
        destructor_doubles(e);
        let log_date = if case.word(0) != 0 { e.mem.alloc(4) } else { 0 };
        vec![stage_item(e, 7, log_date), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_destructor_destroys_its_parts() {
    Diff::new(entry!(
        0x0060f5f0,
        quest_records::stage_item_destructor(Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        destructor_doubles(e);
        let log_date = if case.word(0) != 0 { e.mem.alloc(4) } else { 0 };
        vec![stage_item(e, 0, log_date)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_target_constructs_and_destroys() {
    Diff::new(entry!(
        0x0060ff70,
        quest_records::quest_target_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x0068_0890, |_, _| Ret::default());
        e.register(0x006f_48b0, |_, _| Ret::default());
        let target = e.mem.alloc(0x48);
        e.mem.set_u32(target, case.word(0));
        e.mem.set_u32(target + 0xc, case.word(0));
        vec![target]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060ffe0,
        quest_records::quest_target_destructor(Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        e.register(0x006f_4930, |_, _| Ret::default());
        e.register(0x0068_08b0, |_, _| Ret::default());
        vec![e.mem.alloc(0x48)]
    })
    .run()
    .assert_same();
}

// ---- The condition item's own code --------------------------------------------------------------

/// A condition item (0x1c bytes): the flag byte, the comparison word and the function number.
fn condition_item(e: &mut Engine, flags: u8, comparison: u32, function: u16) -> u32 {
    let item = e.mem.alloc(0x1c);
    e.mem.set_u8(item, flags);
    e.mem.set_u32(item + 4, comparison);
    e.mem.set_u16(item + 8, function);
    item
}

#[test]
fn scripts_condition_set_up_covers_the_number_cases() {
    const NUMBERS: &[u32] = &[
        (-1i32) as u32,
        0,
        1,
        0x48,
        0x280,
        0x1000,
        0x1001,
        0x1048,
        0x106b,
        0x10f7,
        0x1136,
        0x127f,
        0x1280,
        0x2000,
    ];
    Diff::new(entry!(
        0x0068_1220,
        condition::condition_set_up(Ptr<_>, i32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(NUMBERS), Input::Of(&[0, 4, 0xff])])
    .setup(|e, case| {
        e.map(0x0101_6000, 0x1000);
        e.mem.set_u32(0x0101_6410, 0x4049_0fdb);
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, case.word(1) as u8);
        vec![item, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_function_data_is_cleared_and_numbered() {
    Diff::new(entry!(
        0x0068_1460,
        condition::condition_set_function(Ptr<_>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        let item = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            e.mem.set_u8(item + i, 0xaa);
        }
        vec![item, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_value_is_the_float_or_the_global() {
    Diff::new(entry!(
        0x0068_1490,
        condition::condition_value(Ptr<_>) -> f32
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 4]), Input::Word])
    .setup(|e, case| {
        e.register(0x0052_6ac0, |_, _| Ret {
            st0: 2.5,
            ..Ret::default()
        });
        let item = condition_item(e, case.word(0) as u8, case.word(1), 0);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_global_flag_is_bit_2() {
    Diff::new(entry!(
        0x0068_14e0,
        condition::condition_uses_global(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_value_setter_keeps_a_global() {
    Diff::new(entry!(
        0x0068_1500,
        condition::condition_set_value(Ptr<_>, f32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 4]), Input::F32])
    .setup(|e, case| {
        let item = condition_item(e, case.word(0) as u8, 0x1234_5678, 0);
        vec![item, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_operator_goes_to_the_top_three_bits() {
    Diff::new(entry!(
        0x0068_1530,
        condition::condition_set_operator(Ptr<_>, i32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[(-1i32) as u32, 0, 1, 5, 6, 7, 0x20])])
    .setup(|e, case| {
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, 0xf5);
        vec![item, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_swap_swaps_three_words_and_the_function_data() {
    Diff::new(entry!(0x0068_1170, condition::condition_swap(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0040_1080, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            e.register(0x0068_1110, |_, _| Ret::default());
            let item = e.mem.alloc(0x1c);
            for offset in [4u32, 8, 0x14, 0x18] {
                e.mem.set_u32(item + offset, case.word(0));
            }
            vec![item]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_condition_evaluate_runs_the_item() {
    const CONDITION: u32 = 0x00ab_c000;
    const NUMBER: u32 = 0x4c;
    const TABLE: u32 = 0x0119_0910;
    const ENTRY_SIZE: u32 = 0x28;
    const SCRATCH: u32 = 0x0b00_0000;

    Diff::new(entry!(
        0x0068_1600,
        condition::condition_evaluate(Ptr<_>, u32, u32, Ptr<_>) -> u8
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 2, 3, 4]),
        Input::Of(&[0, 4]),
        Input::Word,
    ])
    .setup(|e, case| {
        e.map(SCRATCH, 0x40);
        e.map(TABLE, 0x280 * ENTRY_SIZE);
        // Run-on 5 has no subject, so the function's reference is 0 for it.
        let subject = if case.word(0) == 5 {
            0
        } else {
            e.mem.alloc(0x100)
        };
        if subject != 0 {
            let vtable = e.mem.alloc(0x430);
            e.mem.set_u32(subject, vtable);
            e.mem.set_u32(vtable + 0x100, 0x00ab_c100);
            e.mem.set_u32(vtable + 0x42c, 0x00ab_c42c);
            e.register(0x00ab_c100, |_, _| 1u32.into_ret());
            e.register(0x00ab_c42c, |_, _| 0x4242u32.into_ret());
        }
        e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
        e.mem.set_u32(SCRATCH, case.word(2));
        e.register(0x0068_2320, |e, _| e.mem.u32(SCRATCH).into_ret());
        e.register(0x0056_9b80, |_, a| (a[0] + 0x40).into_ret());
        e.mem.set_u8(SCRATCH + 0x18, case.word(3) as u8);
        e.mem.set_u64(SCRATCH + 0x10, 0x3fb9_9999_9999_999a);
        e.register(CONDITION, |e, a| {
            let value = e.mem.u64(SCRATCH + 0x10);
            e.mem.set_u64(a[3], value);
            e.mem.u32(SCRATCH + 0x18).into_ret()
        });
        e.register(0x0052_6ac0, |_, _| Ret {
            st0: 0.1,
            ..Ret::default()
        });
        e.mem.set_u32(SCRATCH + 0x1c, case.word(4));
        e.register(0x0068_1050, |e, _| e.mem.u32(SCRATCH + 0x1c).into_ret());
        e.mem.set_u32(SCRATCH + 0x20, case.word(5));
        e.register(0x005e_c060, |e, _| e.mem.u32(SCRATCH + 0x20).into_ret());
        e.register(0x005e_b680, |e, a| {
            u32::from(e.mem.u16(a[0] + 8)).into_ret()
        });
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, case.word(6) as u8);
        e.mem.set_u32(item + 4, case.word(7));
        e.mem.set_u16(item + 8, NUMBER as u16);
        e.mem.set_u32(item + 0x14, case.word(0));
        e.mem.set_u32(item + 0x18, 0x1818);
        e.mem
            .set_u32(item + 0xc, if case.word(1) != 0 { 0x0c0c } else { 0 });
        let entry = TABLE + NUMBER * ENTRY_SIZE;
        e.mem.set_u32(entry + 0x20, CONDITION);
        // The reference-function byte: with no reference, the function is not called.
        e.mem.set_u8(entry + 0x10, u8::from(case.word(0) == 5));
        let out = e.mem.alloc(4);
        vec![item, subject, 0x7777, out]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_target_init_item_resolves_the_reference() {
    Diff::new(entry!(
        0x00610040,
        quest_records::quest_target_init_item(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x42]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let target = e.mem.alloc(0x48);
        let quest_data = e.mem.alloc(0x6c);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(quest_data, vtable);
        e.mem.set_u32(vtable + 0x130, 0x00ab_0130);
        e.register(0x00ab_0130, |_, _| 0x6000u32.into_ret());
        e.mem.set_u32(quest_data + 0xc, 0x0012_3456);
        e.mem.set_u32(target + 0xc, case.word(0));
        e.register(0x0048_4e60, |_, _| 0x4400u32.into_ret());
        e.register(0x0048_5d50, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register(0x0048_39c0, |_, _| 0x9100u32.into_ret());
        let found = case.word(1) != 0;
        e.register_double(0x00ec_43fb, move |_, a| {
            (if found { a[0] } else { 0 }).into_ret()
        });
        e.register(0x005b_5e40, |_, _| Ret::default());
        let conditions = case.word(2) != 0;
        e.register_double(0x0071_7e50, move |_, a| {
            (if conditions { a[0] + 4 } else { 0 }).into_ret()
        });
        vec![target, quest_data]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_target_loads_a_qsta_chunk() {
    Diff::new(entry!(
        0x00610120,
        quest_records::quest_target_load(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let target = e.mem.alloc(0x48);
        let file = if case.word(0) == 0 { 0 } else { e.mem.alloc(8) };
        if file != 0 {
            // 1, 2: the QSTA chunk (swapping or not); 3: another chunk.
            let chunk = if case.word(0) == 3 {
                0x1111
            } else {
                0x4154_5351
            };
            e.mem.set_u32(file, chunk);
            e.mem.set_u32(file + 4, u32::from(case.word(0) == 2));
        }
        e.register(0x0047_26b0, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0047_2890, |e, a| {
            e.mem.write(a[1], &[0x11, 0x22, 0x33, 0x44, 0x05, 0, 0, 0]);
            Ret::default()
        });
        e.register(0x0040_1680, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        e.register(0x0050_3210, |e, a| {
            let word = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], word.swap_bytes());
            Ret::default()
        });
        vec![target, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_target_flag_bit_0() {
    Diff::new(entry!(
        0x00610190,
        quest_records::quest_target_flag_bit_0(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let target = e.mem.alloc(0x48);
        e.mem.set_u8(target, case.word(0) as u8);
        vec![target]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_target_reference_follows_extra_data() {
    Diff::new(entry!(
        0x006101b0,
        quest_records::quest_target_get_reference(Ptr<_>, u8) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0x700]),
        Input::Flag,
        Input::Of(&[0, 0x800]),
    ])
    .setup(|e, case| {
        let target = e.mem.alloc(0x48);
        let reference = if case.word(1) != 0 {
            let reference = e.mem.alloc(0x10);
            e.mem
                .set_u32(reference + 8, if case.word(2) != 0 { 0x20 } else { 0 });
            reference
        } else {
            0
        };
        e.mem.set_u32(target + 0xc, reference);
        let pointed = case.word(3);
        e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
        e.register_double(0x0041_c8d0, move |_, _| pointed.into_ret());
        vec![target, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The condition list and its items -----------------------------------------------------------

/// The game's `memset` wrapper as a double: destination, value, count.
fn real_memset(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        e.mem.set_u8(a[0] + i, a[1] as u8);
    }
    Ret::default()
}

/// The game's copy as a double: destination, source, size.
fn real_copy(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[1], a[2]);
    e.mem.write(a[0], &bytes);
    Ret::default()
}

/// `memcmp` as a double: 0 when the two blocks are equal, else 1.
fn real_memcmp(e: &mut Engine, a: &[u32]) -> Ret {
    let differ = (0..a[2]).any(|i| e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i));
    u32::from(differ).into_ret()
}

/// A chain of list nodes holding `items`, ending in a zeroed end node; answers the head node.
fn condition_nodes(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    head
}

#[test]
fn scripts_condition_saves_every_item() {
    Diff::new(entry!(0x00680910, condition::condition_save(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
            e.register(0x0068_2270, |_, _| 0u32.into_ret());
            e.register(0x0040_1500, |_, _| 0u32.into_ret());
            e.register(0x0048_5990, |_, _| Ret::default());
            e.register(0x0040_1460, real_copy);
            let items: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x1c)).collect();
            vec![condition_nodes(e, &items)]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_condition_item_at_an_index() {
    Diff::new(entry!(
        0x00680f70,
        condition::condition_get_condition_item(Ptr<_>, i32) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, (-1i32) as u32]),
    ])
    .setup(|e, case| {
        let items: Vec<u32> = (0..case.word(0)).map(|i| e.mem.alloc(0x1c) + i).collect();
        let head = condition_nodes(e, &items);
        vec![head, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_item_copies_its_bytes() {
    Diff::new(entry!(
        0x00681590,
        condition::condition_item_copy(Ptr<_>, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 2]), Input::Word])
    .setup(|e, case| {
        e.register(0x0040_1460, real_copy);
        let source = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            e.mem.set_u8(source + i, (i * case.word(0)) as u8);
        }
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, source);
        let destination = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            e.mem.set_u8(destination + i, 0xaa);
        }
        vec![destination, node, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_items_differ_by_memcmp() {
    Diff::new(entry!(
        0x006815d0,
        condition::condition_items_differ(Ptr<_>, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00ec_4835, real_memcmp);
        let mine = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            e.mem.set_u8(mine + i, 0x11);
        }
        let other_item = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            let byte = if case.word(0) == 1 && i == 3 {
                0x22
            } else {
                0x11
            };
            e.mem.set_u8(other_item + i, byte);
        }
        let node = e.mem.alloc(8);
        e.mem.set_u32(
            node,
            if case.word(0) == 2 {
                0x1234
            } else {
                other_item
            },
        );
        vec![mine, node]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_item_construction_clears_and_sets_up() {
    Diff::new(entry!(
        0x006811e0,
        condition::condition_item_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.register(0x0040_3d30, real_memset);
        let item = e.mem.alloc(0x1c);
        for i in 0..0x1c {
            e.mem.set_u8(item + i, 0xaa);
        }
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_load_reads_one_ctda_chunk() {
    Diff::new(entry!(
        0x00680960,
        condition::condition_load(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x0040_3d30, real_memset);
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0047_2890, |_, _| Ret::default());
        e.register(0x0040_1680, |_, _| 0u32.into_ret());
        e.register(0x0067_e420, |_, _| Ret::default());
        let list = e.mem.alloc(0x40);
        let file = if case.word(0) == 0 { 0 } else { e.mem.alloc(8) };
        if file != 0 {
            let chunk = if case.word(0) == 1 {
                0x4144_5443
            } else {
                0x4d41_4e43
            };
            e.mem.set_u32(file, chunk);
        }
        e.register(0x0047_26b0, |e, a| e.mem.u32(a[0]).into_ret());
        vec![list, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_initializes_every_item() {
    Diff::new(entry!(
        0x00680a20,
        condition::condition_init_item(Ptr<_>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x5000])])
    .setup(|e, case| {
        e.map(0x0119_0910, 0x1000);
        e.mem.set_u32(0x0119_0910 + 3 * 0x28 + 0x20, 1);
        e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
        e.register(0x0068_1fb0, |_, _| Ret::default());
        e.register(0x005e_b680, |e, a| {
            u32::from(e.mem.u16(a[0] + 8)).into_ret()
        });
        let items: Vec<u32> = (0..case.word(0))
            .map(|_| {
                let item = e.mem.alloc(0x1c);
                e.mem.set_u16(item + 8, 3);
                item
            })
            .collect();
        let head = condition_nodes(e, &items);
        vec![head, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_list_copy_makes_new_items() {
    Diff::new(entry!(
        0x00680a70,
        condition::condition_list_copy(Ptr<_>, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        e.register(0x0040_3d30, real_memset);
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0040_1460, real_copy);
        // The item's destructor and the node's, as the exe's two calls stand in: the item is
        // only answered, the node is taken off the chain and its head value moved in.
        e.register(0x007b_3fa0, |_, a| a[0].into_ret());
        e.register(0x0063_f7b0, |e, a| {
            let node = e.mem.u32(a[0] + 4);
            if node == 0 {
                e.mem.set_u32(a[0], 0);
                return Ret::default();
            }
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(a[0] + 4, next);
            let value = e.mem.u32(node);
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        // The list append, for real: the item goes into the first empty node, or a new node
        // after the last one.
        e.register(0x0090_5820, |e, a| {
            let item = e.mem.u32(a[1]);
            if item != 0 {
                let mut node = a[0];
                loop {
                    let next = e.mem.u32(node + 4);
                    if next == 0 {
                        break;
                    }
                    node = next;
                }
                if e.mem.u32(node) != 0 {
                    let created = e.mem.alloc(8);
                    e.mem.set_u32(created, item);
                    e.mem.set_u32(node + 4, created);
                } else {
                    e.mem.set_u32(node, item);
                }
            }
            Ret::default()
        });
        // The list clear, for real: each item deleted, its node taken off.
        e.register(0x0068_0fe0, |e, a| {
            let list = a[0];
            while list != 0 && (e.mem.u32(list) != 0 || e.mem.u32(list + 4) != 0) {
                let item = e.mem.u32(list);
                if item != 0 {
                    e.call(0x007b_3fa0, &args![item, 1u32]);
                }
                e.call(0x0063_f7b0, &args![list]);
            }
            Ret::default()
        });
        // The destination list starts with items of its own, so the clear does something.
        let existing: Vec<u32> = (0..2).map(|_| e.mem.alloc(0x1c)).collect();
        let this = condition_nodes(e, &existing);
        let sources: Vec<u32> = (0..case.word(0)).map(|_| e.mem.alloc(0x1c)).collect();
        let other = condition_nodes(e, &sources);
        vec![this, other, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_lists_differ_in_step() {
    Diff::new(entry!(
        0x00680b70,
        condition::condition_lists_differ(Ptr<_>, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        e.register(0x00ec_4835, real_memcmp);
        let make = |e: &mut Engine, count: u32, differ: bool| -> Vec<u32> {
            (0..count)
                .map(|i| {
                    let item = e.mem.alloc(0x1c);
                    e.mem.set_u8(item, 0x11);
                    if differ && i == 1 {
                        e.mem.set_u8(item, 0x22);
                    }
                    item
                })
                .collect()
        };
        let mine = make(e, case.word(0), false);
        let theirs = make(e, case.word(1), case.word(2) != 0);
        let a = condition_nodes(e, &mine);
        let b = condition_nodes(e, &theirs);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_is_true_is_the_unfiltered_evaluation() {
    Diff::new(entry!(
        0x00680c30,
        condition::condition_is_true(Ptr<_>, u32, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Of(&[0, 0x300])])
    .setup(|e, case| {
        e.map(0x0119_0910, 0x1000);
        e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
        e.register(0x0056_93d0, |_, _| 0u32.into_ret());
        let items: Vec<u32> = (0..case.word(0))
            .map(|_| {
                let item = e.mem.alloc(0x1c);
                e.mem.set_u16(item + 8, 3);
                item
            })
            .collect();
        let head = condition_nodes(e, &items);
        vec![head, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_is_true_ov2_groups_and_filters() {
    /// Item templates: each byte is OR (bit 0), result (bit 1), function number 0x4c (bit 2,
    /// whose failed comparison reports a flag), 0x49 (bit 3, filtered out) or 0x174 (bit 4, the
    /// filter's exception).
    const SHAPES: &[&[u8]] = &[
        &[],
        &[0],
        &[2],
        &[4],
        &[1],
        &[1, 0],
        &[1, 2],
        &[1, 4],
        &[3, 0],
        &[3, 2],
        &[3, 4],
        &[0, 1, 0],
        &[1, 1],
        &[5, 0],
        // An OR item that starts the group with a flag, then a failing non-OR item: the group
        // fails with a flag, so the out byte is set (the or_all_false mutation must show).
        &[5, 4],
        &[8],
        &[0x10],
    ];
    let shapes: Vec<u32> = (0..SHAPES.len() as u32).collect();
    let shapes: &'static [u32] = shapes.leak();
    Diff::new(entry!(
        0x00680c60,
        condition::condition_is_true_ov2(Ptr<_>, u32, u32, Ptr<_>, u8) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(shapes), Input::Of(&[0, 0x400]), Input::Flag])
    .setup(|e, case| {
        // The whole function table, every entry an item uses with the condition function.
        e.map(0x0119_0910, 0x280 * 0x28);
        for number in [0u32, 0x4c, 0x49, 0x174] {
            e.mem
                .set_u32(0x0119_0910 + number * 0x28 + 0x20, 0x00ab_c000);
        }
        e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
        e.register(0x0068_2320, |_, _| 0u32.into_ret());
        e.register(0x0056_93d0, |_, _| 0u32.into_ret());
        e.register(0x005e_c040, |e, a| e.mem.u32(a[0]).into_ret());
        // The condition function: called, with a fixed double result.
        e.register(0x00ab_c000, |e, a| {
            e.mem.set_u64(a[3], 0x3fb9_9999_9999_999a);
            1u32.into_ret()
        });
        e.register(0x0052_6ac0, |_, _| Ret {
            st0: 0.1,
            ..Ret::default()
        });
        // The operator: 2 for a 0x4c item (its failed comparison sets the out byte), 0 otherwise.
        e.register(0x005e_c060, |e, a| {
            (u32::from(e.mem.u16(a[0] + 8) == 0x4c) * 2).into_ret()
        });
        // The comparison: the item's word at +4 says whether it holds.
        e.register(0x0068_1050, |_, a| a[2].into_ret());
        e.register(0x005e_b680, |e, a| {
            u32::from(e.mem.u16(a[0] + 8)).into_ret()
        });
        let shape = SHAPES[case.word(0) as usize];
        let items: Vec<u32> = shape
            .iter()
            .map(|&byte| {
                let item = e.mem.alloc(0x1c);
                e.mem.set_u32(item, u32::from(byte & 1));
                e.mem.set_u32(item + 4, u32::from(byte & 2 != 0));
                let number = if byte & 4 != 0 {
                    0x4c
                } else if byte & 8 != 0 {
                    0x49
                } else if byte & 0x10 != 0 {
                    0x174
                } else {
                    0
                };
                e.mem.set_u16(item + 8, number as u16);
                item
            })
            .collect();
        let head = condition_nodes(e, &items);
        let out = e.mem.alloc(4);
        vec![head, 5, case.word(1), out, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_item_saves_a_swapped_copy() {
    Diff::new(entry!(0x00681840, condition::condition_item_save(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            e.register(0x0040_1460, real_copy);
            e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
            let count = case.word(1);
            e.register_double(0x0068_2270, move |_, _| count.into_ret());
            e.register(0x0068_22a0, |_, a| u32::from(a[1] < 2).into_ret());
            let swap = case.word(2) != 0;
            e.register_double(0x0040_1500, move |_, _| u32::from(swap).into_ret());
            e.register(0x0048_5990, |_, _| Ret::default());
            e.register(0x0040_1080, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            e.register(0x0068_1110, |_, _| Ret::default());
            let item = e.mem.alloc(0x1c);
            e.mem.set_u8(item, case.word(0) as u8);
            let global = e.mem.alloc(0x10);
            e.mem.set_u32(global + 0xc, 0x22);
            e.mem.set_u32(item + 4, global);
            let run_on = e.mem.alloc(0x10);
            e.mem.set_u32(run_on + 0xc, 0x33);
            e.mem.set_u32(item + 0x18, run_on);
            for offset in [0xcu32, 0x10] {
                let param = e.mem.alloc(0x10);
                e.mem.set_u32(param + 0xc, 0x100 + offset);
                e.mem.set_u32(item + offset, param);
            }
            vec![item]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_condition_item_loads_a_ctda_chunk() {
    Diff::new(entry!(
        0x00681950,
        condition::condition_item_load(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 2, 8, 0xa]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, case.word(1) as u8);
        e.register(0x0047_26b0, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0047_2890, |e, a| {
            for i in 0..0x1c {
                e.mem.set_u8(a[1] + i, 0x40 + i as u8);
            }
            Ret::default()
        });
        e.register(0x0040_1680, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(0x0040_1080, |e, a| {
            let word = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], word.swap_bytes());
            Ret::default()
        });
        e.register(0x0068_1110, |_, _| Ret::default());
        e.register(0x0060_0ab0, |_, _| Ret::default());
        let file = if case.word(0) == 3 { 0 } else { e.mem.alloc(8) };
        if file != 0 {
            let chunk = if case.word(0) == 0 {
                0x4d41_4e43
            } else {
                0x4144_5443
            };
            e.mem.set_u32(file, chunk);
            e.mem.set_u32(file + 4, u32::from(case.word(2) != 0));
        }
        vec![item, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_condition_item_resolves_its_reference_and_global() {
    Diff::new(entry!(
        0x006819e0,
        condition::condition_item_init_item(Ptr<_>, u32)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 0x8000]),
        Input::Of(&[0, 0x55]),
        Input::Of(&[0, 0x4c]),
        Input::Of(&[0, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        e.map(0x0000_0000, 0x1000);
        e.map(0x0000_1000, 0x1000);
        // A null owner's vtable: the word at 0 points at one with slot 0x130 set.
        e.mem.set_u32(0, 0x1000);
        e.mem.set_u32(0x1000 + 0x130, 0x00ab_0130);
        e.map(0x0119_0910, 0x1000);
        for function in [0u32, 0x4c] {
            let entry = 0x0119_0910 + function * 0x28;
            e.mem.set_u32(entry, 0xabc0 + function);
            e.mem.set_u32(entry + 0x20, u32::from(function == 0));
        }
        let owner = e.mem.alloc(0x20);
        e.mem.set_u8(owner + 4, 0x47);
        e.mem.set_u32(owner + 0xc, 0x0012_3456);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(owner, vtable);
        e.mem.set_u32(vtable + 0x130, 0x00ab_0130);
        e.register(0x00ab_0130, |_, _| 0x6000u32.into_ret());
        let item = e.mem.alloc(0x1c);
        e.mem.set_u8(item, case.word(3) as u8);
        e.mem.set_u32(item + 4, 0x66);
        e.mem.set_u32(item + 0x18, case.word(1));
        e.mem.set_u16(item + 8, case.word(2) as u16);
        e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
        e.register(0x0068_1fb0, |_, _| Ret::default());
        e.register(0x0048_4e60, |_, _| 0x4400u32.into_ret());
        e.register(0x0048_5d50, |_, _| Ret::default());
        e.register(0x0048_39c0, |_, _| 0x9100u32.into_ret());
        let found = case.word(4) != 0;
        e.register_double(0x00ec_43fb, move |_, a| {
            (if found { a[0] } else { 0 }).into_ret()
        });
        e.register(0x005b_5e40, |_, _| Ret::default());
        e.register(0x005e_b680, |e, a| {
            u32::from(e.mem.u16(a[0] + 8)).into_ret()
        });
        e.register(0x0040_1170, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
        e.register(0x0044_0e30, |_, a| (a[0] + 0x1000).into_ret());
        e.register(0x0089_1170, |_, a| (a[0] + 0x20).into_ret());
        for addr in [
            0x00ec_623a,
            0x00ec_a38d,
            0x0040_37b0,
            0x0040_37d0,
            0x0061_e2b0,
            0x0061_a310,
            0x0061_9d00,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        vec![item, if case.word(0) != 0 { owner } else { 0 }]
    })
    .run()
    .assert_same();
}

// ---- A quest_data stage item's record code -----------------------------------------------------------

/// A file reader over `chunks` (tag, bytes) kept in guest memory: the file object holds the
/// current index (+0), the swap flag (+4), the table of 12-byte entries (tag, size, data at
/// +8) and the chunk count (+0xc). `next chunk` moves on and fails at the end.
fn chunk_file(e: &mut Engine, chunks: &[(u32, Vec<u8>)], swap: bool) -> u32 {
    let file = e.mem.alloc(0x10);
    let table = e.mem.alloc(12 * chunks.len() as u32 + 12);
    for (i, (tag, data)) in chunks.iter().enumerate() {
        let at = table + 12 * i as u32;
        let bytes = e.mem.alloc(data.len() as u32);
        e.mem.write(bytes, data);
        e.mem.set_u32(at, *tag);
        e.mem.set_u32(at + 4, data.len() as u32);
        e.mem.set_u32(at + 8, bytes);
    }
    e.mem.set_u32(file, 0);
    e.mem.set_u32(file + 4, u32::from(swap));
    e.mem.set_u32(file + 8, table);
    e.mem.set_u32(file + 0xc, chunks.len() as u32);
    let entry = |e: &Engine, file: u32| {
        let table = e.mem.u32(file + 8);
        table + 12 * e.mem.u32(file)
    };
    e.register_double(0x0047_26b0, move |e, a| {
        let entry = entry(e, a[0]);
        e.mem.u32(entry).into_ret()
    });
    e.register_double(0x0040_1660, move |e, a| {
        let entry = entry(e, a[0]);
        e.mem.u32(entry + 4).into_ret()
    });
    e.register_double(0x0047_2890, move |e, a| {
        let entry = entry(e, a[0]);
        let size = e.mem.u32(entry + 4);
        let data = e.mem.u32(entry + 8);
        let n = if a[2] == 0 { size } else { size.min(a[2]) };
        let bytes = e.mem.bytes(data, n);
        e.mem.write(a[1], &bytes);
        Ret::default()
    });
    e.register_double(0x0047_27f0, move |e, a| {
        let entry = entry(e, a[0]);
        let data = e.mem.u32(entry + 8);
        let word = e.mem.u32(data);
        e.mem.set_u32(a[1], word);
        Ret::default()
    });
    e.register(0x0047_26f0, |e, a| {
        let index = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], index);
        u32::from(index < e.mem.u32(a[0] + 0xc)).into_ret()
    });
    e.register(0x0040_1680, |e, a| e.mem.u32(a[0] + 4).into_ret());
    file
}

/// The engine doubles a stage item's record code reaches, and the file over `chunks`.
fn stage_world(e: &mut Engine, chunks: &[(u32, Vec<u8>)], swap: bool) -> (u32, u32) {
    let file = chunk_file(e, chunks, swap);
    e.map(0x011c_b000, 0x2000);
    e.register(0x0040_3d30, real_memset);
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0040_1460, real_copy);
    e.register(0x00ec_4835, real_memcmp);
    e.register(0x005e_28b0, |_, a| a[0].into_ret());
    e.register(0x0050_0910, |_, a| a[0].into_ret());
    for addr in [
        0x0041_4220,
        0x005a_ae70,
        0x0090_5820,
        0x0040_37f0,
        0x0048_4e60,
        0x0048_5d50,
        0x0048_39c0,
        0x0057_bd60,
        0x0046_e8a0,
        0x004f_ffe0,
        0x0043_b2b0,
        0x005a_b400,
        0x005b_5e40,
        0x0052_6ac0,
        0x0086_7c60,
        0x0086_7d20,
        0x0086_7d60,
        0x004b_0fc0,
        0x005a_c740,
        0x0041_8830,
        0x0095_29d0,
        0x0095_28c0,
        0x0060_ca30,
        0x0093_73f0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0046_7bb0, |_, _| 0x1234u32.into_ret());
    e.register(0x0118_7000, |_, _| 0u32.into_ret());
    let item = e.mem.alloc(0x74);
    (file, item)
}

#[test]
fn scripts_stage_item_load_reads_each_chunk_kind() {
    // 0: SCHR, 1: SCDA, 2: SLSD, 3: SCVR with a variable, 4: SCVR without, 5: SCRO,
    // 6: SCRV, 7: QSDT, 8: another chunk, 9: QSDT then NAM0.
    Diff::new(entry!(
        0x0060f6a0,
        quest_stages::stage_item_load(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag])
    .setup(|e, case| {
        let kind = case.word(0);
        let chunks: Vec<(u32, Vec<u8>)> = match kind {
            10 => vec![],
            9 => vec![
                (0x5444_5351, vec![3]),
                (0x304d_414e, 0x0001_0203u32.to_le_bytes().to_vec()),
            ],
            8 => vec![(0x1111, vec![])],
            7 => vec![(0x5444_5351, vec![3])],
            6 => vec![(0x5652_4353, 0x55u32.to_le_bytes().to_vec())],
            5 => vec![(0x4f52_4353, 0x55u32.to_le_bytes().to_vec())],
            4 => vec![(0x5256_4353, vec![0; 4])],
            3 => vec![(0x5256_4353, b"fTimer\0".to_vec())],
            2 => vec![(0x4453_4c53, vec![0; 24])],
            1 => vec![(0x4144_4353, vec![1, 2, 3])],
            _ => vec![(0x5248_4353, vec![7; 0x14])],
        };
        let (file, item) = stage_world(e, &chunks, case.word(1) != 0);
        if kind == 4 {
            e.set_global(0x011c_b8ec, 0u32);
        }
        if kind == 3 {
            e.set_global(0x011c_b8ec, 0x7000u32);
        }
        vec![item, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_init_item_resolves_after_the_script() {
    Diff::new(entry!(
        0x0060fa10,
        quest_stages::stage_item_init_item(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2, 3])])
    .setup(|e, case| {
        let item = e.mem.alloc(0x74);
        let quest_data = e.mem.alloc(0x6c);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(quest_data, vtable);
        e.mem.set_u32(vtable + 0x130, 0x00ab_0130);
        e.register(0x00ab_0130, |_, _| 0x6000u32.into_ret());
        e.mem.set_u32(quest_data + 0xc, 0x0012_3456);
        e.mem.set_u32(item + 0x70, case.word(1));
        let conditions = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
        e.register_double(0x0071_7e50, move |_, _| conditions.into_ret());
        e.register(0x0046_e8a0, |_, _| 5u32.into_ret());
        e.register(0x0093_73f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
        e.register(0x0048_d150, |_, a| (a[0] + 0xc).into_ret());
        for addr in [0x0043_b2b0, 0x004f_ffe0, 0x005a_b400, 0x005b_5e40] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0048_4e60, |_, _| 0x4400u32.into_ret());
        e.register(0x0048_5d50, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register(0x0048_39c0, |_, _| 0x9100u32.into_ret());
        // The cast of the next quest_data: nothing found in case 3, so the warning runs.
        let unresolved = case.word(1) == 3;
        e.register_double(0x00ec_43fb, move |_, a| {
            (if unresolved { 0 } else { a[0] }).into_ret()
        });
        e.register(0x0057_bd60, |e, a| {
            e.mem.set_u32(a[0] + 0x70, a[1]);
            Ret::default()
        });
        let stage = e.mem.alloc(0xc);
        e.mem.set_u8(stage, 20);
        vec![item, quest_data, stage]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_set_done_logs_and_runs() {
    Diff::new(entry!(
        0x0060fb60,
        quest_stages::stage_item_set_done(Ptr<_>, u8)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        // The active quest_data is the word at +0x6b8 of the player.
        let player = e.mem.alloc(0x700);
        e.set_global(0x011d_ea3c, player);
        let item = e.mem.alloc(0x74);
        let owner = e.mem.alloc(0x6c);
        e.mem.set_u32(player + 0x6b8, owner);
        let log_date = if case.word(0) & 1 != 0 {
            e.mem.alloc(4)
        } else {
            0
        };
        e.mem.set_u32(item + 0x68, log_date);
        e.mem.set_u32(item + 0x6c, owner);
        e.mem.set_u8(item, (case.word(0) >> 1) as u8);
        e.mem.set_u8(item + 0x65, u8::from(case.word(0) == 5));
        let conditions = e.mem.alloc(8);
        e.mem.set_u32(item + 4, conditions);
        e.register(0x0071_7e50, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(0x0060_ca30, |_, _| Ret::default());
        let owner_vtable = e.mem.alloc(0x60);
        e.mem.set_u32(owner, owner_vtable);
        e.mem.set_u32(owner_vtable + 0x48, 0x7400_0048);
        e.register(0x7400_0048, |_, _| Ret::default());
        e.register(0x0059_e400, |_, _| 0u32.into_ret());
        e.register(0x0077_a480, |_, _| Ret::default());
        e.register(0x005a_c740, |_, _| 0u32.into_ret());
        e.register(0x011d_e7b8, |_, _| 0u32.into_ret());
        e.register(0x0086_7c60, |_, _| 2281u32.into_ret());
        e.register(0x0086_7d20, |_, _| 9u32.into_ret());
        e.register(0x0086_7d60, |_, _| 0xffu32.into_ret());
        e.register(0x004b_0fc0, |_, a| a[0].into_ret());
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0041_8830, |_, _| 0x7700u32.into_ret());
        e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
        e.register(0x0095_29d0, |_, _| Ret::default());
        e.register(0x0095_28c0, |_, _| Ret::default());
        e.register(0x005b_5e40, |_, _| Ret::default());
        let script = item + 0xc;
        let header = script + 0x18;
        e.mem
            .set_u32(header + 8, if case.word(0) >= 2 { 0x40 } else { 0 });
        e.mem.set_u8(header + 0x10, 1);
        vec![item, case.word(1) & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_flag_bits() {
    Diff::new(entry!(
        0x0060fd70,
        quest_stages::stage_item_completes(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let item = e.mem.alloc(0x74);
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060fd90,
        quest_stages::stage_item_fails(Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let item = e.mem.alloc(0x74);
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_item_log_entry_walks_the_record() {
    Diff::new(entry!(
        0x0060fdb0,
        quest_stages::stage_item_get_log_entry(Ptr<_>, u32) -> u32
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011c_b000, 0x2000);
        e.map(0x0118_7000, 0x1000);
        e.mem.set_u8(0x0118_7000 + 0x47 * 0xc, 0x47);
        let chunks: Vec<(u32, Vec<u8>)> = match case.word(0) {
            0 => vec![(0x5444_5351, vec![]), (0x4d41_4e43, b"log\0".to_vec())],
            1 => vec![(0x4d41_4e43, b"log\0".to_vec())],
            2 => vec![(0x5444_5351, vec![]), (0x4d41_4e43, b"log\0".to_vec())],
            3 => vec![(0x5444_5351, vec![]), (0x1111, vec![])],
            4 => vec![(0x5444_5351, vec![]), (0x4d41_4e43, b"log\0".to_vec())],
            _ => vec![(0x1111, vec![])],
        };
        let file = chunk_file(e, &chunks, false);
        e.register_double(0x0048_4e60, move |_, _| file.into_ret());
        e.register(0x0047_39b0, |_, a| a[0].into_ret());
        e.register(0x0047_23a0, |_, a| u32::from(a[1] != 0xbad).into_ret());
        e.register(0x0047_2660, |_, _| 0x47u32.into_ret());
        e.register(0x0040_1170, |_, _| 0x47u32.into_ret());
        e.register(0x0040_37f0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let item = e.mem.alloc(0x74);
        e.mem
            .set_u32(item + 0x60, if case.word(0) == 5 { 0 } else { 0x100 });
        e.mem.set_u8(
            item + 0x64,
            u8::from(case.word(0) == 1 || case.word(1) != 0),
        );
        // The cache: empty, or already holding this item.
        e.set_global(0x011c_b86c, if case.word(0) == 4 { item } else { 0 });
        e.set_global(0x011c_b8a0, 0u32);
        vec![item, 0x9000]
    })
    .run()
    .assert_same();
}

// ---- TESQuest's own record code ----------------------------------------------------------------

/// A quest_data (0x6c bytes) with a vtable whose slot 0x48 reaches `add_change`, its three lists and
/// its data at +0x3c.
fn quest_world(e: &mut Engine, add_change: u32) -> u32 {
    let quest_data = e.mem.alloc(0x6c);
    let vtable = e.mem.alloc(0x60);
    e.mem.set_u32(quest_data, vtable);
    e.mem.set_u32(vtable + 0x48, add_change);
    e.register(add_change, |_, _| Ret::default());
    e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
    e.register(0x005d_43e0, |_, a| (a[0] + 0x4c).into_ret());
    e.register(0x005f_5760, |_, a| (a[0] + 0x54).into_ret());
    e.register(0x005a_8080, |_, a| (a[0] + 0x3c).into_ret());
    e.register(0x0093_73f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
    e.register(0x005d_c960, |e, a| u32::from(e.mem.u8(a[0] + 1)).into_ret());
    quest_data
}

#[test]
fn scripts_quest_set_failed_sets_and_clears_the_bit() {
    Diff::new(entry!(0x0060caf0, quest_data::tes_quest_set_failed(Ptr<_>, u8)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0, 2, 0x40, 0x42])])
        .setup(|e, case| {
            let quest_data = quest_world(e, 0x7400_0048);
            e.mem.set_u8(quest_data + 0x3c, case.word(1) as u8);
            e.register(0x0059_e400, |e, a| {
                (e.mem.u8(a[0] + 0x3c) & 2 != 0).into_ret()
            });
            e.register(0x0077_a480, |_, _| Ret::default());
            vec![quest_data, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_init_item_runs_the_components() {
    Diff::new(entry!(0x0060cba0, quest_data::quest_init_item(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let quest_data = quest_world(e, 0x7400_0048);
            e.mem
                .set_u32(quest_data + 8, if case.word(0) == 0 { 8 } else { 0 });
            e.mem
                .set_u32(quest_data + 0x1c, if case.word(0) >= 2 { 0x8000 } else { 0 });
            e.register(0x0040_13e0, |e, a| e.mem.u32(a[0] + 8).into_ret());
            e.register(0x0048_cd90, |_, _| Ret::default());
            e.register(0x005a_bf60, |_, a| (a[0] + 0x1000).into_ret());
            e.register(0x0087_ce80, |_, _| Ret::default());
            e.register(0x0048_4b90, |_, _| Ret::default());
            let setting = e.mem.alloc(8);
            e.mem.set_u8(setting + 4, u8::from(case.word(0) == 3));
            e.register_double(0x0040_8d60, move |_, _| setting.into_ret());
            e.register(0x0060_c9c0, |_, _| Ret::default());
            e.register(0x0045_5620, |_, _| 1u32.into_ret());
            e.register(0x0048_4ab0, |_, _| Ret::default());
            let stage = e.mem.alloc(0xc);
            e.mem.set_u32(quest_data + 0x44, stage);
            e.mem.set_u32(stage + 4, 0);
            let objective = e.mem.alloc(8);
            e.mem.set_u32(objective, 0x1111);
            e.mem.set_u32(quest_data + 0x4c, objective);
            e.register(0x005e_c210, |_, _| Ret::default());
            vec![quest_data]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_data_bit_4() {
    Diff::new(entry!(0x0060cd00, quest_data::quest_set_data_bit_4(Ptr<_>, u8)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 0x10, 0xff]), Input::Flag])
        .setup(|e, case| {
            let quest_data = quest_world(e, 0x7400_0048);
            e.mem.set_u8(quest_data + 0x3c, case.word(0) as u8);
            vec![quest_data, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_saves_its_components_and_lists() {
    Diff::new(entry!(0x0060cd60, quest_data::tes_quest_save(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let quest_data = quest_world(e, 0x7400_0048);
            for addr in [
                0x0048_55a0,
                0x0048_cca0,
                0x0048_7010,
                0x0048_e370,
                0x0048_5e20,
                0x0048_5680,
                0x0040_1080,
                0x005e_c280,
                0x0048_3710,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            let swap = u32::from(case.word(0) != 0);
            e.register_double(0x0040_1500, move |_, _| swap.into_ret());
            // The condition list stays empty; a stage and objective head node hold an item.
            let stage = e.mem.alloc(8);
            e.mem.set_u32(quest_data + 0x44, stage);
            let objective = e.mem.alloc(8);
            e.mem.set_u32(quest_data + 0x4c, objective);
            if case.word(0) == 2 {
                e.mem.set_u32(stage, 0x22);
                e.mem.set_u32(objective, 0x33);
            }
            vec![quest_data]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_swap_delay_swaps_the_float() {
    Diff::new(entry!(0x0060ce80, quest_data::quest_swap_delay(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0040_1080, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            let data = e.mem.alloc(8);
            e.mem.set_u32(data + 4, case.word(0));
            vec![data]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_load_reads_each_chunk_kind() {
    Diff::new(entry!(
        0x0060ceb0,
        quest_data::quest_load(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let quest_data = quest_world(e, 0x7400_0048);
        let chunks: Vec<(u32, Vec<u8>)> = match case.word(0) {
            0 => vec![(0x1111, vec![])],
            1 => vec![(0x4449_4445, vec![1, 2, 3]), (0x1111, vec![])],
            2 => vec![(0x444e_424f, vec![]), (0x1111, vec![])],
            3 => vec![(0x4952_4353, vec![1, 2, 3, 4]), (0x1111, vec![])],
            4 => vec![(0x4c4c_5546, vec![]), (0x1111, vec![])],
            5 => vec![(0x4e4f_4349, vec![]), (0x1111, vec![])],
            6 => vec![
                (0x4154_4144, vec![1, 2, 3, 4, 5, 6, 7, 8]),
                (0x1111, vec![]),
            ],
            7 => vec![(0x4a42_4f51, vec![]), (0x1111, vec![])],
            8 => vec![(0x4154_5351, vec![]), (0x1111, vec![])],
            9 => vec![
                (0x5844_4e49, vec![7, 1, 0, 0, 0, 0, 0, 0]),
                (0x1111, vec![]),
            ],
            10 => vec![(0x4144_5443, vec![]), (0x1111, vec![])],
            // A stage, then a stage item, which the loader reads on for.
            12 => vec![
                (0x5844_4e49, vec![7, 1, 0, 0, 0, 0, 0, 0]),
                (0x5444_5351, vec![1, 2, 3, 4]),
                (0x1111, vec![]),
            ],
            _ => vec![],
        };
        let file = chunk_file(e, &chunks, case.word(1) != 0);
        let vtable = e.mem.alloc(0x200);
        e.mem.set_u32(quest_data, vtable);
        for (slot, target) in [
            (0x48u32, 0x7400_0048u32),
            (0x134, 0x7400_0134),
            (0xe0, 0x7400_00e0),
        ] {
            e.mem.set_u32(vtable + slot, target);
            e.register(target, |_, _| Ret::default());
        }
        let record = if case.word(0) == 0 { 0x46u32 } else { 0x47 };
        e.register_double(0x0047_2660, move |_, _| record.into_ret());
        for addr in [
            0x0048_5110,
            0x0048_4ab0,
            0x006e_cd40,
            0x0048_cd90,
            0x0048_7050,
            0x0048_e3d0,
            0x0048_61f0,
            0x0040_1080,
            0x005d_43e0,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0048_4e60, |_, _| 0x6000u32.into_ret());
        e.register(0x007d_6bb0, |_, a| (a[0] + 0x14).into_ret());
        e.register(0x005e_c090, |_, a| a[0].into_ret());
        e.register(0x0047_27f0, |_, _| Ret::default());
        e.register(0x0040_1660, |_, _| 4u32.into_ret());
        e.register(0x0090_5820, |_, _| Ret::default());
        e.register(0x0096_a2d0, |_, _| Ret::default());
        e.register(0x0068_0890, |_, _| Ret::default());
        e.register(0x005a_a0f0, |_, _| Ret::default());
        e.register(0x0048_4490, |_, _| Ret::default());
        vec![quest_data, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_stage_item_setters() {
    Diff::new(entry!(
        0x0060d490,
        quest_data::stage_item_set_log_entry(Ptr<_>, u8)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let item = e.mem.alloc(0x74);
        vec![item, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0060d4b0, quest_data::stage_item_set_index(Ptr<_>, u8)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let item = e.mem.alloc(0x74);
            vec![item, case.word(0)]
        })
        .run()
        .assert_same();
}

/// Four stages, numbers 10, 20, 30, 40, done bytes from `words`' bits.
fn staged(e: &mut Engine, words: u32) -> Vec<u32> {
    let mut stages = Vec::new();
    for i in 0..4 {
        let stage = e.mem.alloc(0x0c);
        e.mem.set_u8(stage, (10 * (i + 1)) as u8);
        e.mem.set_u8(stage + 1, ((words >> i) & 1) as u8);
        stages.push(stage);
    }
    stages
}

#[test]
fn scripts_quest_stage_queries() {
    Diff::new(entry!(0x0060d5e0, quest_data::quest_data_bit_3(Ptr<_>) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 8, 0xff])])
        .setup(|e, case| {
            let quest_data = quest_world(e, 0x7400_0048);
            e.mem.set_u8(quest_data + 0x3c, case.word(0) as u8);
            vec![quest_data]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060d700,
        quest_data::tes_quest_current_stage(Ptr<_>) -> u8
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let quest_data = quest_world(e, 0x7400_0048);
        e.mem.set_u8(quest_data + 0x60, case.word(0) as u8);
        vec![quest_data]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060d600,
        quest_data::tes_quest_stage_done_byte(Ptr<_>, u8) -> u8
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[10, 20, 30, 40, 50]), Input::Word])
    .setup(|e, case| {
        let quest_data = quest_world(e, 0x7400_0048);
        let items = staged(e, case.word(1));
        let list = condition_nodes(e, &items);
        e.mem.set_u32(quest_data + 0x44, list);
        vec![quest_data, case.word(0) & 0xff]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060d670,
        quest_data::tes_quest_raise_current_stage(Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 5, 25])])
    .setup(|e, case| {
        let quest_data = quest_world(e, 0x7400_0048);
        let items = staged(e, 0b1010);
        let list = condition_nodes(e, &items);
        e.mem.set_u32(quest_data + 0x44, list);
        e.mem.set_u8(quest_data + 0x60, case.word(0) as u8);
        vec![quest_data]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_set_stage_done_marks_the_stage() {
    Diff::new(entry!(
        0x0060d510,
        quest_data::tes_quest_set_stage_done(Ptr<_>, u8) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[10, 20, 99]), Input::Of(&[0, 2, 0x0a])])
    .setup(|e, case| {
        let quest_data = quest_world(e, 0x7400_0048);
        let stages: Vec<u32> = [10u8, 20]
            .iter()
            .map(|&number| {
                let stage = e.mem.alloc(0xc);
                e.mem.set_u8(stage, number);
                stage
            })
            .collect();
        let list = condition_nodes(e, &stages);
        e.mem.set_u32(quest_data + 0x44, list);
        e.mem.set_u8(quest_data + 0x3c, case.word(1) as u8);
        e.mem.set_u8(quest_data + 0x60, 5);
        e.register(0x0059_e400, |e, a| {
            (e.mem.u8(a[0] + 0x3c) & 2 != 0).into_ret()
        });
        e.register(0x0060_c9c0, |_, _| Ret::default());
        // The stage's items: none, so the mark-done walk ends at once.
        e.register(0x0071_7e50, |_, _| 0u32.into_ret());
        vec![quest_data, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_stage_constructs() {
    Diff::new(entry!(
        0x0060f210,
        quest_data::quest_stage_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x0096_a2d0, |_, _| Ret::default());
        let stage = e.mem.alloc(0xc);
        e.mem.set_u32(stage, case.word(0));
        vec![stage]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060f440,
        quest_data::quest_stage_load_data(Ptr<_>, Ptr<_>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let chunks: Vec<(u32, Vec<u8>)> = match case.word(0) {
            0 => vec![(0x5844_4e49, vec![3, 1, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee])],
            1 => vec![(0x5844_4e49, vec![9, 1])],
            2 => vec![(0x4154_4144, vec![9, 1])],
            _ => vec![],
        };
        let file = if case.word(0) == 3 {
            0
        } else {
            chunk_file(e, &chunks, false)
        };
        let stage = e.mem.alloc(0xc);
        vec![stage, file]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_stage_item_constructs() {
    Diff::new(entry!(
        0x0060f520,
        quest_data::quest_stage_item_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x0040_3d30, real_memset);
        e.register(0x0068_0890, |_, _| Ret::default());
        e.register(0x005a_a0f0, |_, _| Ret::default());
        e.register(0x0048_4ab0, |_, _| Ret::default());
        e.register(0x0048_4490, |_, _| Ret::default());
        let item = e.mem.alloc(0x74);
        for i in 0..0x74 {
            e.mem.set_u8(item + i, 0xaa);
        }
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_stage_init_items_runs_each_item() {
    Diff::new(entry!(0x0060f320, quest_data::stage_init_items(Ptr<_>, Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let stage = e.mem.alloc(0xc);
            // Real items, one null in the middle: an item's InitItem runs, and the skip path stays.
            let items: Vec<u32> = (0..case.word(0))
                .map(|i| if i == 1 { 0 } else { e.mem.alloc(0x74) })
                .collect();
            let list = condition_nodes(e, &items);
            e.mem.set_u32(stage + 4, list);
            // The stage's item list and an item's condition list (none: that half is skipped).
            e.register(0x0071_7e50, |e, a| e.mem.u32(a[0] + 4).into_ret());
            // What a real item's InitItem reaches.
            e.register(0x0046_e8a0, |_, _| 0u32.into_ret());
            e.register(0x0048_d150, |_, a| (a[0] + 0xc).into_ret());
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            for addr in [0x0043_b2b0, 0x004f_ffe0, 0x005a_b400] {
                e.register(addr, |_, _| Ret::default());
            }
            let quest_data = e.mem.alloc(0x6c);
            vec![stage, quest_data]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_stage_mark_done_sets_every_item() {
    Diff::new(entry!(
        0x0060f4a0,
        quest_data::quest_stage_mark_done(Ptr<_>, Ptr<_>, u8)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let stage = e.mem.alloc(0x0c);
        e.mem.set_u8(stage + 1, u8::from(case.word(0) != 0));
        // Real items around one null: SetDone runs (and warns for a logged item whose owner's
        // quest_data bit 3 is clear), and the skip path stays.
        let owner = e.mem.alloc(0x6c);
        let item = |e: &mut Engine| {
            let item = e.mem.alloc(0x74);
            let date = e.mem.alloc(4);
            e.mem.set_u32(item + 0x68, date);
            e.mem.set_u32(item + 0x6c, owner);
            item
        };
        let items = [item(e), 0, item(e)];
        let list = condition_nodes(e, &items);
        e.mem.set_u32(stage + 4, list);
        e.register(0x0071_7e50, |e, a| e.mem.u32(a[0] + 4).into_ret());
        // The warning SetDone prints for an already logged item.
        e.register(0x005b_5e40, |_, _| Ret::default());
        let quest_data = e.mem.alloc(0x6c);
        let flags = u8::from(case.word(1) != 0) * 8;
        e.mem.set_u8(quest_data + 0x3c, flags);
        vec![
            stage,
            if case.word(2) != 0 { quest_data } else { 0 },
            case.word(1) & 1,
        ]
    })
    .run()
    .assert_same();
}

// ---- The VATS value functions -------------------------------------------------------------------

const VATS: u32 = 0x011f_2250;
const PLAYER_POINTER: u32 = 0x011d_ea3c;

/// The VATS world: mode at VATS + 8, an action whose target data is `data`, the console flag,
/// the form (with its vtable slot 0x10c) and the doubles the condition function reaches.
fn vats_world(e: &mut Engine, mode: u32, console: bool, form: u32, data: u32) -> u32 {
    e.map(0x011f_2000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(VATS + 8, mode);
    e.set_global(PLAYER_POINTER, 0x4444u32);
    let action = e.mem.alloc(0x30);
    let actor = e.mem.alloc(0x40);
    e.mem.set_u32(actor + 0x20, 0x9999);
    e.mem.set_u32(action + 0x14, data);
    e.mem.set_u32(action + 0xc, actor);
    e.mem.set_u32(action + 0x10, 0x6666);
    e.mem.set_u32(action, 0x7777);
    e.mem.set_u8(action + 4, 1);
    e.mem.set_u8(action + 6, 1);
    e.mem.set_u8(action + 7, 1);
    e.mem.set_u8(action + 0x24, 1);
    e.register_double(0x009c_71c0, move |_, _| action.into_ret());
    e.register_double(0x007f_5280, move |_, _| action.into_ret());
    if form != 0 {
        let vtable = e.mem.alloc(0x120);
        e.mem.set_u32(form, vtable);
        e.mem.set_u32(vtable + 0x10c, 0x7400_010c);
        e.register(0x7400_010c, |_, _| 0u32.into_ret());
    }
    e.register_double(0x005f_65d0, |e, a| (e.mem.u32(a[1]) == 0x1234).into_ret());
    e.register(0x009a_64d0, |_, _| Ret {
        st0: 123.5,
        ..Ret::default()
    });
    e.register_double(0x0058_cba0, |_, a| (a[1] == 0x40).into_ret());
    e.register_double(0x0070_3d50, move |_, _| u32::from(console).into_ret());
    e.register(0x0070_3c00, |_, _| Ret::default());
    e.register(0x0044_6390, |_, a| (a[0] & 0xffff).into_ret());
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 9.0);
    result
}

#[test]
fn scripts_vats_value_condition_covers_the_values() {
    Diff::new(entry!(
        0x00594e40,
        vats::get_vats_value_condition_function(u32, i32, u32, Ptr<_>) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            0xffff_ffff,
        ]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0x40]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let form = if case.word(1) != 0 { e.mem.alloc(4) } else { 0 };
        let data = e.mem.alloc(0x60);
        e.mem
            .set_u32(data + 0x30, if case.word(3) != 0 { 1 } else { 0x1234 });
        e.mem
            .set_u32(data + 0x50, if case.word(3) != 0 { 0x1234 } else { 0 });
        let mode = case.word(2);
        let result = vats_world(e, mode, case.word(4) != 0, form, data);
        vec![0, case.word(0) as i32 as u32, form, result]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_get_vats_value_parses_then_asks_the_condition() {
    Diff::new(entry!(
        0x00594dc0,
        vats::get_vats_value_function(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0x11]),
        Input::Of(&[0, 0x1234]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let parse = case.word(0);
        let value = case.word(1);
        let form = if case.word(2) != 0 { e.mem.alloc(4) } else { 0 };
        let data = e.mem.alloc(0x60);
        let result = vats_world(e, 0, case.word(3) != 0, form, data);
        e.register_double(PARSE_PARAMETERS, move |e, a| {
            e.mem.set_u32(a[7], value);
            e.mem.set_u32(a[8], form);
            Ret {
                eax: parse,
                ..Ret::default()
            }
        });
        vec![1, 2, 3, 4, 5, 6, result, 8]
    })
    .run()
    .assert_same();
}

// ---- The message-box functions ------------------------------------------------------------------

const MESSAGE_ANSWER: u32 = 0x0118_c684;
const MESSAGE_OWNER: u32 = 0x011c_ac64;
const MESSAGE_PLAYER: u32 = 0x011d_ea3c;
const NO_ANSWER: u32 = 0x0101_a6b0;
const DESCRIPTION_VTABLE: u32 = 0x00ab_0000;
const GET_DESCRIPTION: u32 = 0x00aa_0010;
const FORMAT_TEXT: u32 = 0x00ac_0000;

/// The pages and the outside doubles of the message functions: the globals, the CRT and
/// interface callees, the description part, and the condition evaluation of an item's list.
fn message_world(e: &mut Engine) {
    for page in [
        MESSAGE_ANSWER & !0xfff,
        MESSAGE_OWNER & !0xfff,
        MESSAGE_PLAYER & !0xfff,
        NO_ANSWER & !0xfff,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0119_0910, 0x1000);
    e.set_global(MESSAGE_PLAYER, 0x7777u32);
    e.set_global(NO_ANSWER, -1.0f64);
    e.register(0x0040_3d30, real_memset);
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0x5000);
        e.mem.set_u32(a[0] + 4, 3);
        Ret::default()
    });
    e.register(0x0040_37d0, |_, _| Ret::default());
    e.register(0x0040_48e0, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(0x0046_4f30, |_, a| a[0].into_ret());
    e.register(0x0040_8da0, |e, a| {
        let text = e.mem.u32(a[0] + 4);
        (if text == 0 { 0x0101_1584 } else { text }).into_ret()
    });
    e.register(0x0059_0d00, |e, a| {
        u32::from(e.mem.u32(a[0] + 0x38) & 1 != 0).into_ret()
    });
    e.register(0x0055_b980, |e, a| e.mem.u32(a[0] + 0x2c).into_ret());
    e.register(0x0063_9b40, |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    e.register(0x0070_3e80, |_, _| Ret::default());
    e.register(0x0070_52f0, |_, _| Ret::default());
    e.register(0x0070_3fa0, |_, _| 3u8.into_ret());
    e.register(0x0040_77c0, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x4000 != 0).into_ret()
    });
    e.register(0x0043_6aa0, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register(0x0040_6f60, |_, _| Ret::default());
    e.put_vtable(DESCRIPTION_VTABLE, &[GET_DESCRIPTION; 8]);
    e.register(GET_DESCRIPTION, |_, _| FORMAT_TEXT.into_ret());
    // The condition list's evaluation, as the condition tests set it up.
    e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register(0x0041_3f40, |_, a| (a[0] + 8).into_ret());
    e.register(0x0068_2320, |_, _| 0u32.into_ret());
    e.register(0x0056_93d0, |_, _| 0u32.into_ret());
    e.register(0x005e_c040, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(0x00ab_c000, |e, a| {
        let flag = e.mem.u8(a[2] + 1);
        e.mem.set_u8(a[3], flag);
        e.mem.u32(a[2]).into_ret()
    });
    e.register(0x0052_6ac0, |_, _| Ret {
        st0: 0.1,
        ..Ret::default()
    });
    e.register(0x005e_c060, |_, _| 0u32.into_ret());
    e.register(0x0068_1050, |_, a| a[1].into_ret());
    e.register(0x005e_b680, |e, a| {
        u32::from(e.mem.u16(a[0] + 8)).into_ret()
    });
}

/// A message form: the description part's vtable at +0x24 and the box flag at +0x38.
fn message_form(e: &mut Engine, box_form: bool) -> u32 {
    let form = e.mem.alloc(0x80);
    e.mem.set_u32(form + 0x24, DESCRIPTION_VTABLE);
    e.mem.set_u32(form + 0x38, u32::from(box_form));
    form
}

/// One item of a message's list: its text, and the condition list embedded at +8 that holds
/// (empty) or fails (one zero item).
fn message_item(e: &mut Engine, text: u32, holds: bool) -> u32 {
    let item = e.mem.alloc(0x30);
    e.mem.set_u32(item, text);
    if !holds {
        let condition = e.mem.alloc(0x1c);
        e.mem.set_u16(condition + 8, 3);
        e.mem.set_u32(item + 8, condition);
    }
    item
}

/// The message's item list at form + 0x30: `(text, holds)` per item.
fn message_items(e: &mut Engine, form: u32, items: &[(u32, bool)]) -> u32 {
    let mut next = 0;
    for (text, holds) in items.iter().rev() {
        let item = message_item(e, *text, *holds);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    e.mem.set_u32(form + 0x30, next);
    next
}

/// The eight words of a script command body, with `Script::ParseParameters` answering `parse`
/// and writing `form` for the first argument.
fn message_args(
    e: &mut Engine,
    form: u32,
    has_reference: bool,
    has_script: bool,
    temporary: bool,
    parse: bool,
) -> Vec<u32> {
    e.register_double(PARSE_PARAMETERS, move |e, a| {
        if parse {
            e.mem.set_u32(a[7], form);
            e.mem.set_u32(a[8], 0);
        }
        Ret {
            eax: u32::from(parse),
            ..Ret::default()
        }
    });
    let data = e.mem.alloc(0x20);
    let offset = e.mem.alloc(4);
    let reference = e.mem.alloc(0x20);
    e.mem.set_u32(reference + 0xc, 0x55);
    e.mem
        .set_u32(reference + 8, if temporary { 0x4000 } else { 0 });
    let script = e.mem.alloc(0x20);
    e.mem.set_u32(script + 0xc, 0x66);
    let result = e.mem.alloc(8);
    vec![
        1,
        data,
        if has_reference { reference } else { 0 },
        0,
        if has_script { script } else { 0 },
        0,
        result,
        offset,
    ]
}

#[test]
fn scripts_reset_message_answer_clears_both() {
    Diff::new(entry!(0x005b4940, messages::reset_message_answer()))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 4, 0xff])])
        .setup(|e, case| {
            message_world(e);
            e.set_global(MESSAGE_ANSWER, case.word(0) as u8);
            e.set_global(MESSAGE_OWNER, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_message_answer_callback_stores_the_button() {
    Diff::new(entry!(0x005b4a70, messages::message_answer_callback()))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 3, 0xff])])
        .setup(|e, case| {
            message_world(e);
            e.set_global(MESSAGE_ANSWER, 0u8);
            let button = case.word(0);
            e.register_double(0x0070_3fa0, move |_, _| button.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_format_message_text_reads_the_values() {
    Diff::new(entry!(
        0x005b4960,
        messages::format_message_text(u32, u32, u32, u32, u32, u32, u32, Ptr<_>, u32, u32) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 10, 12, 0xffff]), Input::Flag])
    .setup(|e, case| {
        message_world(e);
        let count = case.word(0) as i16;
        let bad = case.word(1) != 0;
        // Room for every value, so a count above ten reads them all (only ten are formatted).
        let data = e.mem.alloc(2 + 5 * count.max(0) as u32 + 8);
        e.mem.set_u16(data, count as u16);
        let mut at = 2u32;
        for i in 0..count.max(0) as u32 {
            let marker = if bad && i == 1 { 0 } else { b'n' as u32 };
            e.mem.set_u8(data + at, marker as u8);
            e.mem.set_u32(data + at + 1, i + 7);
            at += 5;
        }
        let offset = e.mem.alloc(4);
        let script = e.mem.alloc(4);
        vec![0, data, 1, 2, script, 3, 0, offset, 0x8000, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_show_message_builds_the_text_and_shows_it() {
    Diff::new(entry!(
        0x005b4630,
        messages::show_message(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, case| {
        message_world(e);
        let form = message_form(e, case.word(1) != 0);
        e.mem.set_u32(form + 0x18 + 4, 0x6000);
        let part = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0x2c, part);
        e.mem.set_u32(part + 0x18 + 4, 0x6100);
        e.mem.set_u32(form + 0x3c, 5);
        let items: &[(u32, bool)] = match case.word(5) {
            0 => &[],
            1 => &[(0x4000, true)],
            2 => &[(0x4000, true), (0x4100, false), (0x4200, true)],
            3 => &[
                (0x4000, true),
                (0x4010, true),
                (0x4020, true),
                (0x4030, true),
                (0x4040, true),
                (0x4050, true),
                (0x4060, true),
                (0x4070, true),
                (0x4080, true),
                (0x4090, true),
                (0x40a0, true),
                (0x40b0, true),
            ],
            4 => &[(0, true), (0x4100, true)],
            _ => &[(0x4000, false), (0x4100, false)],
        };
        message_items(e, form, items);
        message_args(
            e,
            form,
            case.word(2) != 0,
            case.word(3) != 0,
            case.word(4) != 0,
            case.word(0) != 0,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_show_text_box_parses_and_shows() {
    Diff::new(entry!(
        0x005b4550,
        messages::show_text_box(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        e.set_global(0x011d_e45c, 0x9999u32);
        let parse = case.word(0) != 0;
        e.register_double(PARSE_PARAMETERS, move |_, _| u32::from(parse).into_ret());
        let state = case.word(1);
        e.register_double(0x005a_9460, move |_, _| state.into_ret());
        e.register(0x004c_69f0, |_, _| 0x4242u32.into_ret());
        e.register(0x0070_3e80, |_, _| Ret::default());
        vec![1, 2, 3, 4, 5, 6, 7, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_message_answer_gives_it_once() {
    Diff::new(entry!(
        0x005b4a80,
        messages::message_answer(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 0x7f, 0xff]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        message_world(e);
        let reference = e.mem.alloc(0x20);
        e.mem.set_u32(reference + 0xc, 0x55);
        e.mem
            .set_u32(reference + 8, if case.word(2) != 0 { 0x4000 } else { 0 });
        let script = e.mem.alloc(0x20);
        e.mem.set_u32(script + 0xc, 0x66);
        e.set_global(MESSAGE_ANSWER, case.word(3) as u8);
        e.set_global(MESSAGE_OWNER, if case.word(4) != 0 { 0x55 } else { 0x66 });
        let result = e.mem.alloc(8);
        vec![
            0,
            0,
            if case.word(0) != 0 { reference } else { 0 },
            0,
            if case.word(1) != 0 { script } else { 0 },
            0,
            result,
            0,
        ]
    })
    .run()
    .assert_same();
}

// ---- The race functions ------------------------------------------------------------------------

const RACE_VTABLE: u32 = 0x0300_0000;
const RACE_SLOT_0: u32 = 0x0300_1000;
const RACE_SLOT_4: u32 = 0x0300_1400;
const RACE_SLOT_18: u32 = 0x0300_1800;

/// `base + stride * a + size * b`.
fn race_element(base: u32, stride: u32, a: u32, size: u32, b: u32) -> u32 {
    base.wrapping_add(stride.wrapping_mul(a))
        .wrapping_add(size.wrapping_mul(b))
}

/// Every model and texture element of a race.
fn race_elements(race: u32) -> Vec<u32> {
    let mut all = vec![];
    for sex in 0..2 {
        for part in 0..8 {
            all.push(race_element(race + 0xb0, 0xc0, sex, 0x18, part));
            all.push(race_element(race + 0x230, 0x60, sex, 0xc, part));
        }
    }
    for sex in 0..2 {
        for part in 0..3 {
            all.push(race_element(race + 0x2f0, 0x24, sex, 0xc, part));
            all.push(race_element(race + 0x338, 0x48, sex, 0x18, part));
        }
        all.push(race_element(race + 0x3c8, 0x18, sex, 0, 0));
    }
    all
}

/// A race with every element's vtable set, the voice globals, the path tables and the model
/// constructors' doubles.
fn race_world(e: &mut Engine) -> u32 {
    e.map(0x011c_b000, 0x1000);
    e.map(0x0119_9fbc, 0x1000);
    e.map(RACE_VTABLE, 0x1000);
    let mut slots = [0u32; 0x20];
    slots[0] = RACE_SLOT_0;
    slots[1] = RACE_SLOT_4;
    slots[6] = RACE_SLOT_18;
    e.put_vtable(RACE_VTABLE, &slots);
    e.register(RACE_SLOT_0, |_, _| Ret::default());
    e.register(RACE_SLOT_4, |_, _| Ret::default());
    e.register(RACE_SLOT_18, |_, _| Ret::default());
    let race = e.mem.alloc(0x524);
    for at in race_elements(race) {
        e.mem.set_u32(at, RACE_VTABLE);
    }
    e.mem.set_u32(0x011c_b298, 0xaaa);
    e.mem.set_u32(0x011c_b29c, 0xbbb);
    for i in 0..0x100 {
        e.mem.set_u32(0x0119_9fbc + 4 * i, 0x0100 + i);
    }
    e.register(0x005d_9fb0, |_, a| (0x0c00 + a[1]).into_ret());
    e.register(0x0065_21e0, |_, _| 0x0defu32.into_ret());
    e.register(0x0065_29a0, |_, _| Ret::default());
    e.register(0x0065_21f0, |_, _| Ret::default());
    e.register(0x0048_9100, |_, _| Ret::default());
    e.register(0x0061_3850, |_, _| Ret::default());
    e.register(0x0061_3950, |_, _| Ret::default());
    race
}

#[test]
fn scripts_race_body_model_and_text() {
    Diff::new(entry!(
        0x0061_04a0,
        race::body_model_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .setup(|e, _| {
        e.register(0x0048_8f50, |_, _| Ret::default());
        let model = e.mem.alloc(0x20);
        vec![model]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_0430, race::race_text(Ptr<_>) -> u32))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let race = e.mem.alloc(0x524);
            e.mem
                .set_u32(race + 0x50c, if case.word(0) != 0 { 0x7000 } else { 0 });
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_race_clear_data_clears_every_element() {
    Diff::new(entry!(0x0061_0ac0, race::race_clear_data(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let race = race_world(e);
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_race_initialize_data_sets_the_defaults() {
    Diff::new(entry!(0x0061_06a0, race::race_initialize_data(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let race = race_world(e);
            e.mem.set_u32(race + 0x504, 0xffff_ffff);
            e.mem.set_u32(race + 0x508, 0xffff_ffff);
            e.mem.set_u32(race + 0x94, 0xffff_ffff);
            e.mem.set_u32(race + 0xa0, 0xffff_ffff);
            e.mem.set_u16(race + 0x4f8, 0xffff);
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_race_construct_builds_the_object() {
    Diff::new(entry!(0x0061_0210, race::race_construct(Ptr<_>) -> Ptr<_>))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let race = race_world(e);
            for addr in [
                0x0048_3370,
                0x0040_2d00,
                0x0048_2c50,
                0x0048_cfe0,
                0x0048_ba00,
                0x0047_ff70,
                0x0096_a2d0,
                0x0040_37b0,
                0x0060_b9e0,
                0x004f_15a0,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x00ec_782f, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u32(a[0] + i * a[1], RACE_VTABLE);
                }
                Ret::default()
            });
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_race_destructor_tears_down_in_order() {
    Diff::new(entry!(0x0061_04c0, race::race_destructor(Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .setup(|e, _| {
            let race = race_world(e);
            for addr in [
                0x0060_13a0,
                0x0040_37d0,
                0x00ec_5fce,
                0x0046_ffb0,
                0x0047_ffa0,
                0x0048_ba70,
                0x0048_d060,
                0x0059_1300,
                0x0048_3630,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_race_deleting_destructor_frees_on_flag_one() {
    Diff::new(entry!(
        0x0061_0470,
        race::race_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let race = race_world(e);
        for addr in [
            0x0060_13a0,
            0x0040_37d0,
            0x00ec_5fce,
            0x0046_ffb0,
            0x0047_ffa0,
            0x0048_ba70,
            0x0048_d060,
            0x0059_1300,
            0x0048_3630,
            0x0040_1030,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        vec![race, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The dialogue commands ---------------------------------------------------------------------

const D_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const D_GUARD_GET: u32 = 0x0043_d4d0;
const D_GUARD_SET: u32 = 0x0045_ce80;
const D_STOP_DIALOGUE: u32 = 0x0093_4250;
const D_PROCESS_TYPE: u32 = 0x0093_1850;
const D_WITH_OTHER: u32 = 0x0057_bd60;
const D_SLEEPING: u32 = 0x0094_df60;
const D_PLAYER: u32 = 0x011d_ea3c;
const D_ESSENTIAL: u32 = 0x0087_f3d0;
const D_ACTOR_STATE: u32 = 0x004f_8960;
const D_CREATE_ITEM: u32 = 0x0061_b320;
const D_FIRST_RESPONSE: u32 = 0x0083_c7b0;
const D_CURRENT_RESPONSE: u32 = 0x0083_c820;
const D_RUN_RESULT: u32 = 0x0083_c850;
const D_PLUS_44: u32 = 0x005d_43c0;
const D_SET_ACTION_FLAG: u32 = 0x005a_c750;
const D_REFR_OBJECT: u32 = 0x005e_3fa0;
const D_SET_TOPIC: u32 = 0x0057_ad20;
const D_SET_TOPIC_INFO: u32 = 0x0057_ace0;
const D_SET_CALLBACK: u32 = 0x00ad_8e60;
const D_SOUND_DTOR: u32 = 0x0048_3710;
const D_CREATE_REFERENCE: u32 = 0x0056_4480;
const D_SET_TEMPORARY: u32 = 0x0048_4490;
const D_SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const D_SET_LOCATION: u32 = 0x0057_5830;
const D_MINUS_ONE: u32 = 0x0101_2054;
const D_PLAYER_FN: u32 = 0x0095_2830;
const D_ITEM_DTOR: u32 = 0x0083_c670;
const D_DELETE: u32 = 0x0040_1030;
const SPEAKER_SLOTS: u32 = 0x7100_0000;
const PROCESS_SLOTS: u32 = 0x7200_0000;

/// An object whose vtable's slots are doubles, one address a slot.
fn slotted(e: &mut Engine, size: u32, base: u32, slots: &[u32]) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x800);
    e.mem.set_u32(object, vtable);
    for slot in slots {
        e.mem.set_u32(vtable + slot, base + slot);
        e.register(base + slot, |_, _| Ret::default());
    }
    object
}

/// The outside doubles of the dialogue commands, and the result pointer.
fn dialogue_common(e: &mut Engine, parsed: [u32; 5], parse: bool, cast: bool) -> u32 {
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 5.0);
    e.register_double(PARSE_PARAMETERS, move |e, a| {
        if parse {
            for (i, value) in parsed.iter().enumerate() {
                if let Some(slot) = a.get(7 + i) {
                    e.mem.set_u32(*slot, *value);
                }
            }
        }
        u32::from(parse).into_ret()
    });
    e.register_double(D_DYNAMIC_CAST, move |_, a| {
        (if cast { a[0] } else { 0 }).into_ret()
    });
    let guard_word = e.mem.alloc(4);
    e.mem.set_u32(guard_word, 0x1234);
    e.register_double(D_GUARD_GET, move |_, _| guard_word.into_ret());
    e.register(D_GUARD_SET, |_, _| Ret::default());
    e.register(D_STOP_DIALOGUE, |_, _| Ret::default());
    e.register(D_PROCESS_TYPE, |_, _| 0u32.into_ret());
    e.register(D_WITH_OTHER, |_, _| Ret::default());
    e.register(D_SLEEPING, |_, _| 0u32.into_ret());
    e.map(D_PLAYER, 4);
    e.set_global(D_PLAYER, 0x9999u32);
    e.register(D_ESSENTIAL, |_, _| 0u32.into_ret());
    e.register(D_ACTOR_STATE, |_, _| 0u32.into_ret());
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(item + 0xc, 0x6601);
    e.register_double(D_CREATE_ITEM, move |_, _| item.into_ret());
    for callee in [
        D_FIRST_RESPONSE,
        D_CURRENT_RESPONSE,
        D_RUN_RESULT,
        D_SET_ACTION_FLAG,
        D_ITEM_DTOR,
        D_DELETE,
        D_SET_TOPIC,
        D_SET_TOPIC_INFO,
        D_SET_CALLBACK,
        D_SOUND_DTOR,
        D_SET_TEMPORARY,
        D_SET_OBJECT_REFERENCE,
        D_SET_LOCATION,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    e.register(D_PLUS_44, |_, a| (a[0] + 0x44).into_ret());
    e.register(D_REFR_OBJECT, |_, _| Ret::default());
    result
}

#[test]
fn scripts_say_to_says_or_runs_the_line() {
    Diff::new(entry!(
        0x005c9100,
        dialogue::say_to(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        let mode = case.word(0);
        let actor = matches!(mode, 0..=5 | 10 | 11);
        let speaks = matches!(mode, 6 | 10);
        let can_speak = mode == 7;
        let target_object = e.mem.alloc(0x80);
        let target = if matches!(mode, 5 | 10) {
            0
        } else {
            target_object
        };
        let fourth = if mode == 1 { 1 } else { 0 };
        let parse = mode != 9;
        let speaker = slotted(
            e,
            0x80,
            SPEAKER_SLOTS,
            &[0x100, 0x22c, 0x1d0, 0xfc, 0x13c, 0x408, 0x1f4, 0x10],
        );
        let process = slotted(e, 0x10, PROCESS_SLOTS, &[0x370, 0x224, 0x648, 0x628, 0x2a4]);
        if actor {
            e.register(SPEAKER_SLOTS + 0x100, |_, _| 1u32.into_ret());
        }
        if mode == 4 {
            e.register(SPEAKER_SLOTS + 0x22c, |_, _| 1u32.into_ret());
        }
        if speaks {
            e.register(SPEAKER_SLOTS + 0x1d0, |_, _| 1u32.into_ret());
        }
        if can_speak {
            e.register(SPEAKER_SLOTS + 0xfc, |_, _| 1u32.into_ret());
        }
        let object = slotted(e, 0x10, 0x7300_0000, &[0x1d0]);
        e.register(0x7300_01d0, |_, _| 1u32.into_ret());
        e.mem
            .set_u32(speaker + 0x68, if mode == 5 { 0 } else { process });
        e.mem.set_u32(target_object + 0x68, process);
        e.mem.set_u32(speaker + 0x28, u32::from(mode == 2));
        let result = dialogue_common(e, [target, 0x8800, 1, fourth, 0], parse, actor);
        if mode == 3 {
            e.register(D_PROCESS_TYPE, |_, _| 1u32.into_ret());
        }
        if mode == 11 {
            e.register(D_ESSENTIAL, |_, _| 1u32.into_ret());
            e.register(D_ACTOR_STATE, |_, _| 6u32.into_ret());
        }
        if can_speak {
            e.register_double(D_REFR_OBJECT, move |_, _| object.into_ret());
        }
        vec![1, 2, speaker, 4, 5, 6, result, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_say_handler_runs_or_says() {
    Diff::new(entry!(
        0x005c8a50,
        dialogue::fn_005c8a50(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, case| {
        let mode = case.word(0);
        let actor = matches!(mode, 0..=4 | 10);
        let has_process = !matches!(mode, 4);
        let refuses = mode == 3;
        let speaks = mode == 6;
        let topic = if mode == 8 { 0 } else { 0x3000 };
        let reference = if mode == 5 { 0x5000 } else { 0 };
        let int_b = if mode == 2 { 7 } else { 0 };
        let process_type = if mode == 2 { 1 } else { 0 };
        let sleeping = mode == 1;
        let parse = mode != 9;
        let speaker = slotted(
            e,
            0x80,
            SPEAKER_SLOTS,
            &[0x10, 0x22c, 0x1d0, 0xfc, 0x13c, 0x408, 0x1f4],
        );
        let process = slotted(
            e,
            0x10,
            PROCESS_SLOTS,
            &[0x370, 0xac, 0x674, 0x648, 0x628, 0x224, 0x2a4, 0x88],
        );
        if has_process {
            e.mem.set_u32(speaker + 0x68, process);
        }
        if refuses {
            e.register(SPEAKER_SLOTS + 0x22c, |_, _| 1u32.into_ret());
        }
        if speaks {
            e.register(SPEAKER_SLOTS + 0x1d0, |_, _| 1u32.into_ret());
        }
        e.map(D_MINUS_ONE, 0x1000);
        e.set_global(D_MINUS_ONE, (-1.0f32).to_bits());
        let result = dialogue_common(e, [topic, 1, reference, int_b, 0], parse, actor);
        e.register_double(D_PROCESS_TYPE, move |_, _| process_type.into_ret());
        if sleeping {
            e.register(D_SLEEPING, |_, _| 1u32.into_ret());
        }
        if mode == 10 {
            e.register(D_ESSENTIAL, |_, _| 1u32.into_ret());
            e.register(D_ACTOR_STATE, |_, _| 6u32.into_ret());
        }
        if mode == 5 {
            e.register_double(D_CREATE_REFERENCE, move |_, _| speaker.into_ret());
        }
        vec![1, 2, speaker, 4, 5, 6, result, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_evp_and_reset_ai_pass_their_flag() {
    Diff::new(entry!(
        0x005c9530,
        dialogue::reset_ai(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let actor = e.mem.alloc(0x80);
        let vtable = e.mem.alloc(0x400);
        e.mem.set_u32(actor, vtable);
        e.mem.set_u32(vtable + 0x360, 0x7000_0360);
        let busy = case.word(3);
        e.register_double(0x7000_0360, move |_, _| busy.into_ret());
        e.mem
            .set_u32(actor + 8, case.word(1) * 0x800 + case.word(2) * 0x20);
        let cast = case.word(0);
        e.register_double(D_DYNAMIC_CAST, move |_, a| {
            (if cast != 0 { a[0] } else { 0 }).into_ret()
        });
        e.register(0x008a_6ce0, |_, _| Ret::default());
        vec![1, 2, actor, 4, 5, 6, 0, 8]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c95a0,
        dialogue::evaluate_package(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let actor = e.mem.alloc(0x80);
        let vtable = e.mem.alloc(0x400);
        e.mem.set_u32(actor, vtable);
        e.mem.set_u32(vtable + 0x360, 0x7000_0360);
        let busy = case.word(3);
        e.register_double(0x7000_0360, move |_, _| busy.into_ret());
        e.mem
            .set_u32(actor + 8, case.word(1) * 0x800 + case.word(2) * 0x20);
        let cast = case.word(0);
        e.register_double(D_DYNAMIC_CAST, move |_, a| {
            (if cast != 0 { a[0] } else { 0 }).into_ret()
        });
        e.register(0x008a_6ce0, |_, _| Ret::default());
        vec![1, 2, actor, 4, 5, 6, 0, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_player_command_hands_the_word_to_the_player() {
    Diff::new(entry!(
        0x005c9610,
        dialogue::player_command(script_args::ScriptArgs) -> bool
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag, Input::Of(&[0, 0x77])])
    .setup(|e, case| {
        e.map(D_PLAYER, 4);
        e.set_global(D_PLAYER, 0x9999u32);
        let parse = case.word(0) != 0;
        let value = case.word(1);
        e.register_double(PARSE_PARAMETERS, move |e, a| {
            if parse {
                e.mem.set_u32(a[7], value);
            }
            u32::from(parse).into_ret()
        });
        e.register(D_PLAYER_FN, |_, _| Ret::default());
        vec![0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_dialogue_item_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x005c90d0,
        dialogue::dialogue_item_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(D_ITEM_DTOR, |_, _| Ret::default());
        e.register(D_DELETE, |_, _| Ret::default());
        let item = e.mem.alloc(0x10);
        vec![item, case.word(0)]
    })
    .run()
    .assert_same();
}
