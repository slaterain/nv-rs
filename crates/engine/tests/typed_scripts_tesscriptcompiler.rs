//! The differential tests of the `tesscriptcompiler.rs` functions of the scripts family
//! (`engine_typed::scripts::tesscriptcompiler`) against their translations: the compile data's
//! constructor and destructor, the line and word readers, the referenced-object list, the block
//! checks, `CompileLine`, `ReplaceVariablesAndFunctions`, `StandardCompile` and
//! `MessageBoxCompile`.
//!
//! What stands in: the list, string, C runtime, table and form helpers (by address), and the
//! line reader `005af3f0` (overridable, so it stays a translation and is doubled here).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::tesscriptcompiler;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn lower(text: &[u8]) -> Vec<u8> {
    text.iter().map(|c| c.to_ascii_lowercase()).collect()
}

/// A C string in a fresh block.
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(at, s);
    at
}

/// The exe's tables and globals the compiler reads.
const CONSOLE_COMMANDS: u32 = 0x0118_e8e0;
const SCRIPT_COMMANDS: u32 = 0x0119_0910;
const BLOCK_TABLE: u32 = 0x0118_cb50;
const BLOCK_TYPES: u32 = 0x0118_e2f0;
const PARAMETER_TYPES: u32 = 0x0118_cdd4;
const COMPILER_NAMES: u32 = 0x0118_ca7c;
const CONSOLE_END_OPCODE: u32 = 0x0119_08f0;
const SCRIPT_TABLE_END_OPCODE: u32 = 0x0119_6d18;
const BLOCK_JUMP: u32 = 0x011c_adbc;
const PLAYER_REF: u32 = 0x011d_ea3c;
const TEXT_PLAYER: u32 = 0x0101_8f54;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;

/// The callees of the unit, by address.
const LIST_POP_FIRST: u32 = 0x0063_f7b0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const VARIABLE_LIST_OF: u32 = 0x005a_8080;
const REF_OBJECT_LIST_OF: u32 = 0x005d_43c0;
const LINE_LIST_OF: u32 = 0x0061_3790;
const REF_OBJECT_DELETE: u32 = 0x005a_a3f0;
const VARIABLE_DELETE: u32 = 0x0061_cb30;
const CALLOCATE: u32 = 0x005a_aee0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MEMSET: u32 = 0x0040_3d30;
const MEMCPY: u32 = 0x0040_1460;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_ASSIGN: u32 = 0x0043_8390;
const STRING_COMPARE: u32 = 0x0040_8a80;
const STRLEN: u32 = 0x00ec_6130;
const TEXT_LENGTH: u32 = 0x0044_a670;
const STRNICMP: u32 = 0x00ec_7ec0;
const ISALNUM: u32 = 0x00ec_89e9;
const ISALPHA: u32 = 0x00ec_86e1;
const STRCHR: u32 = 0x00ec_7690;
const STRTOUL: u32 = 0x00ec_8d33;
const STRCPY_S: u32 = 0x0040_6d30;
const STRICMP: u32 = 0x0040_4dc0;
const VSPRINTF: u32 = 0x0040_7000;
const STRING_PRINTF: u32 = 0x0040_6f60;
const PREPARE_MESSAGE: u32 = 0x0046_4f30;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SCRIPT_LOG: u32 = 0x005b_5e40;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const REFR_INIT_SCRIPT: u32 = 0x0056_5730;
const REFR_SCRIPT: u32 = 0x0056_73c0;
const REFR_PERSISTS: u32 = 0x0056_53d0;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_SCRIPT: u32 = 0x0048_26d0;
const SCRIPT_FIND_VARIABLE: u32 = 0x005a_c6a0;
const GET_GLOBAL: u32 = 0x0046_1700;
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const REF_OBJECT_CONSTRUCT: u32 = 0x0050_0910;
const SCRIPT_HEADER_OF: u32 = 0x0050_0940;
const SCRIPT_COMPILED_FLAG: u32 = 0x007f_7c90;
const SCRIPT_INIT: u32 = 0x005a_af20;
const SCRIPT_TEXT: u32 = 0x0055_b980;
const COPY_REF_OBJECTS: u32 = 0x005a_b7f0;
const NAME_LENGTH: u32 = 0x0047_4cb0;
const GET_NEXT_LINE: u32 = 0x005a_f3f0;
const EXPRESSION_CONSTRUCT: u32 = 0x0059_3490;
const EXPRESSION_TO_POSTFIX: u32 = 0x0059_3500;
const EXPRESSION_DESTRUCT: u32 = 0x0048_3710;
const VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const TOLOWER: u32 = 0x00ec_67aa;
const TOUPPER: u32 = 0x00ec_a7f4;
const ACTOR_VALUE_BY_NAME: u32 = 0x0066_eb40;
const MISC_STAT_BY_NAME: u32 = 0x004d_5eb0;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const CONTAINER_CAN_HOLD_TYPE: u32 = 0x0048_1f30;
const REFR_HAS_CONTAINER: u32 = 0x0055_d310;
const CELL_TEST: u32 = 0x0042_5fd0;
const IS_AN_INTEGER: u32 = 0x004b_1230;
const IS_A_FLOAT: u32 = 0x004b_12d0;
const TEXT_TO_INTEGER: u32 = 0x00ec_a6bd;
const ATOF: u32 = 0x00ec_a573;

/// The world every case starts in: the pages the code reads and the doubles of its callees.
fn world(e: &mut Engine) {
    e.map(0x0101_0000, 0x1_0000);
    e.map(0x0103_0000, 0x1_0000);
    e.map(0x0118_0000, 0x2_0000);
    e.map(0x011c_0000, 0x1_0000);
    e.map(0x011d_0000, 0x1_0000);
    e.mem.set_cstr(TEXT_PLAYER, b"Player");
    e.mem.set_u32(SCRIPT_TABLE_END_OPCODE, 0x1280);
    e.mem.set_u32(CONSOLE_END_OPCODE, 0x1cd);
    e.register(LIST_POP_FIRST, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
    e.register(LIST_ADD_TAIL, |e, a| {
        let item = e.mem.u32(a[1]);
        if e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0 {
            e.mem.set_u32(a[0], item);
            return Ret::default();
        }
        let mut node = a[0];
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, item);
        e.mem.set_u32(node + 4, new);
        Ret::default()
    });
    e.register(LIST_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register(LIST_DESTRUCT, ok);
    e.register(VARIABLE_LIST_OF, |_, a| ret(a[0] + 0x3c));
    e.register(REF_OBJECT_LIST_OF, |_, a| ret(a[0] + 0x44));
    e.register(LINE_LIST_OF, |_, a| ret(a[0] + 0x50));
    e.register(STRING_CONSTRUCT, ok);
    e.register(STRING_DESTRUCT, ok);
    e.register(STRING_SET, |e, a| {
        let s = e.mem.cstr(a[1]);
        let copy = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(copy, &s);
        e.mem.set_u32(a[0], copy);
        Ret::default()
    });
    e.register(STRING_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(STRING_COMPARE, |e, a| {
        let mine = e.mem.cstr(e.mem.u32(a[0]));
        ret(u32::from(lower(&mine) != lower(&e.mem.cstr(a[1]))))
    });
    e.register(STRICMP, |e, a| {
        if a[0] == 0 || a[1] == 0 {
            return ret(1);
        }
        ret(u32::from(
            lower(&e.mem.cstr(a[0])) != lower(&e.mem.cstr(a[1])),
        ))
    });
    e.register(STRNICMP, |e, a| {
        let x = lower(&e.mem.cstr(a[0]));
        let y = lower(&e.mem.cstr(a[1]));
        let n = a[2] as usize;
        let cut = |v: &[u8]| v.iter().take(n).copied().collect::<Vec<u8>>();
        ret(u32::from(cut(&x) != cut(&y)))
    });
    e.register(ISALNUM, |_, a| {
        let c = a[0] as i32;
        ret(u32::from(
            (0..256).contains(&c) && (c as u8).is_ascii_alphanumeric(),
        ))
    });
    e.register(ISALPHA, |_, a| {
        let c = a[0] as i32;
        ret(u32::from(
            (0..256).contains(&c) && (c as u8).is_ascii_alphabetic(),
        ))
    });
    e.register(TOLOWER, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    e.register(TOUPPER, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_uppercase()))
    });
    e.register(STRCHR, |e, a| {
        let s = e.mem.cstr(a[0]);
        match s.iter().position(|&c| u32::from(c) == a[1]) {
            Some(i) => ret(a[0] + i as u32),
            None => ret(0),
        }
    });
    e.register(STRCPY_S, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        Ret::default()
    });
    e.register(TEXT_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(STRLEN, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(MEMSET, |e, a| {
        let bytes = vec![a[1] as u8; a[2] as usize];
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(CALLOCATE, |e, a| ret(e.mem.alloc(a[0] * a[1])));
    for addr in [
        OPERATOR_DELETE,
        VSPRINTF,
        STRING_PRINTF,
        CONSOLE_PRINT,
        SCRIPT_LOG,
        REF_OBJECT_DELETE,
        VARIABLE_DELETE,
        EXPRESSION_CONSTRUCT,
        EXPRESSION_DESTRUCT,
    ] {
        e.register(addr, ok);
    }
    e.register(PREPARE_MESSAGE, |_, a| ret(a[0]));
    e.register(FORM_BY_EDITOR_ID, |_, _| ret(0));
    e.register(LOOKUP_FORM, |_, _| ret(0));
    e.register(RT_DYNAMIC_CAST, |_, _| ret(0));
    e.register(FORM_TYPE, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register(GET_GLOBAL, |_, _| ret(0));
    e.register(STRTOUL, |e, a| {
        let s = e.mem.cstr(a[0]);
        let digits: Vec<u8> = s
            .iter()
            .take_while(|c| c.is_ascii_hexdigit())
            .copied()
            .collect();
        e.mem.set_u32(a[1], a[0] + digits.len() as u32);
        ret(u32::from_str_radix(std::str::from_utf8(&digits).unwrap_or("0"), 16).unwrap_or(0))
    });
    e.register(REF_OBJECT_CONSTRUCT, |e, a| {
        e.mem.write(a[0], &[0; 0x10]);
        ret(a[0])
    });
    e.register(SCRIPT_FIND_VARIABLE, |_, _| ret(0));
    e.register(SCRIPT_HEADER_OF, |_, _| ret(0));
    e.register(SCRIPT_COMPILED_FLAG, ok);
    e.register(SCRIPT_INIT, ok);
    e.register(SCRIPT_TEXT, |_, _| ret(0));
    e.register(COPY_REF_OBJECTS, ok);
    e.register(NAME_LENGTH, |_, _| ret(0));
    e.register(REFR_INIT_SCRIPT, ok);
    e.register(REFR_SCRIPT, |_, _| ret(0));
    e.register(REFR_PERSISTS, |_, _| ret(1));
    e.register(FORM_SCRIPT, |_, _| ret(0));
    e.register(GET_NEXT_LINE, |e, a| {
        let (data, line) = (a[0], a[1]);
        let input = e.mem.u32(data);
        let offset = e.mem.u32(data + 4);
        let rest = e.mem.cstr(input.wrapping_add(offset));
        let end = rest
            .iter()
            .position(|&c| c == b'\n' || c == b'\r')
            .unwrap_or(rest.len());
        let s: Vec<u8> = rest[..end].to_vec();
        e.mem.set_cstr(line + 4, &s);
        e.mem.set_u32(line + 0x204, s.len() as u32);
        ret(end as u32 + 1)
    });
    e.register(IS_AN_INTEGER, |_, _| ret(1));
    e.register(IS_A_FLOAT, |_, _| ret(1));
    e.register(TEXT_TO_INTEGER, |_, _| ret(42));
    e.register(ATOF, |_, _| Ret {
        st0: 2.5,
        ..Ret::default()
    });
    e.register(ACTOR_VALUE_BY_NAME, |_, _| ret(0));
    e.register(MISC_STAT_BY_NAME, |_, _| ret(0));
    e.register(VECTOR_CONSTRUCTOR, ok);
    e.register(CONTAINER_CAN_HOLD_TYPE, |_, _| ret(1));
    e.register(REFR_HAS_CONTAINER, |_, _| ret(1));
    e.register(CELL_TEST, |_, _| ret(1));
    e.register(EXPRESSION_TO_POSTFIX, |_, _| ret(0));
}

// ---- Fixtures ------------------------------------------------------------------------------

fn push(e: &mut Engine, list: u32, item: u32) {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, item);
    e.call(LIST_ADD_TAIL, &[list, slot]);
}

/// A compile data made by its own constructor.
fn data(e: &mut Engine) -> u32 {
    let block = e.mem.alloc(0x58);
    e.call(0x005a_e490, &[block]).u32()
}

/// A `SCRIPT_LINE` holding `text`, numbered `number`, with `opcode`.
fn line(e: &mut Engine, number: u32, opcode: u32, text: &[u8]) -> u32 {
    let block = e.mem.alloc(0x41c);
    e.call(0x005a_f370, &[block]);
    e.mem.set_u32(block, number);
    e.mem.set_cstr(block + 4, text);
    e.mem.set_u32(block + 0x204, text.len() as u32);
    e.mem.set_u32(block + 0x410, opcode);
    block
}

/// A word holding `s`.
fn word(e: &mut Engine, s: &[u8]) -> u32 {
    let w = e.mem.alloc(0x214);
    e.call(0x005a_f310, &[w]);
    e.mem.set_cstr(w, s);
    w
}

/// A `SCRIPT_REFERENCED_OBJECT` named `name` with `form` and `variable`.
fn ref_object(e: &mut Engine, name: &[u8], form: u32, variable: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    let t = text(e, name);
    e.mem.set_u32(o, t);
    e.mem.set_u32(o + 8, form);
    e.mem.set_u32(o + 0xc, variable);
    o
}

/// A script variable named `name` with id `id` and its byte at +0x10.
fn variable(e: &mut Engine, name: &[u8], id: u32, flag: u8) -> u32 {
    let v = e.mem.alloc(0x20);
    e.mem.set_u32(v, id);
    e.mem.set_u8(v + 0x10, flag);
    let t = text(e, name);
    e.mem.set_u32(v + 0x18, t);
    v
}

/// A parameter table of (type, optional) entries.
fn parameters(e: &mut Engine, list: &[(u32, u8)]) -> u32 {
    let p = e.mem.alloc(0xc * (list.len() as u32 + 1));
    for (i, (kind, optional)) in list.iter().enumerate() {
        let at = p + 0xc * i as u32;
        e.mem.set_u32(at, 0x0103_0000 + i as u32);
        e.mem.set_u32(at + 4, *kind);
        e.mem.set_u8(at + 8, *optional);
    }
    p
}

/// Puts a command at index 0 of the script command table.
fn command(e: &mut Engine, name: &[u8], opcode: u32) {
    let t = text(e, name);
    e.mem.set_u32(SCRIPT_COMMANDS, t);
    e.mem.set_u32(SCRIPT_COMMANDS + 8, opcode);
}

// ---- The compile data ----------------------------------------------------------------------

#[test]
fn compile_data_constructs_and_destructs() {
    Diff::new(entry!(
        0x005a_e490,
        tesscriptcompiler::script_compile_data_script_compile_data(
            Ptr<tesscriptcompiler::CompileData>,
        ) -> Ptr<
            tesscriptcompiler::CompileData,
        >
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x58);
        e.mem.write(this, &[0xaa; 0x58]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005a_e5c0,
        tesscriptcompiler::script_compile_data_destructor(Ptr<tesscriptcompiler::CompileData>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let d = data(e);
        let l = line(e, 1, 0x10, b"x");
        push(e, d + 0x50, l);
        let item = ref_object(e, b"A", 0x10, 0);
        push(e, d + 0x44, item);
        push(e, d + 0x44, 0);
        let item = variable(e, b"v", 1, 0);
        push(e, d + 0x3c, item);
        vec![d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_data_frees_its_lines() {
    Diff::new(entry!(
        0x005a_e670,
        tesscriptcompiler::fn_005ae670(Ptr<tesscriptcompiler::CompileData>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let which = case.word(0);
        if which >= 1 {
            let item = line(e, 1, 0x10, b"x");
            push(e, d + 0x50, item);
        }
        if which >= 2 {
            push(e, d + 0x50, 0);
        }
        vec![d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_data_frees_its_referenced_objects() {
    Diff::new(entry!(
        0x005a_e6c0,
        tesscriptcompiler::fn_005ae6c0(Ptr<tesscriptcompiler::CompileData>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let which = case.word(0);
        if which >= 1 {
            let item = ref_object(e, b"A", 0x10, 0);
            push(e, d + 0x44, item);
        }
        if which >= 2 {
            push(e, d + 0x44, 0);
        }
        vec![d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_data_frees_its_variables() {
    Diff::new(entry!(
        0x005a_e730,
        tesscriptcompiler::fn_005ae730(Ptr<tesscriptcompiler::CompileData>)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let which = case.word(0);
        if which >= 1 {
            let item = variable(e, b"v", 1, 0);
            push(e, d + 0x3c, item);
        }
        if which >= 2 {
            push(e, d + 0x3c, 0);
        }
        vec![d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_data_get_variable_resolves_words() {
    Diff::new(entry!(
        0x005a_e7a0,
        tesscriptcompiler::script_compile_data_get_variable(
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let item = variable(e, b"speed", 7, 1);
        push(e, d + 0x3c, item);
        let item = variable(e, b"rate", 9, 0);
        push(e, d + 0x3c, item);
        let w = match case.word(0) {
            0 => word(e, b"speed"),
            1 => word(e, b"rate"),
            2 => word(e, b"spee"),
            3 => {
                let w = word(e, b"speed");
                e.mem.set_u32(w + 0x200, 1);
                w
            }
            4 => {
                e.mem.set_u32(d + 0x4c, 0x7700);
                e.register(SCRIPT_FIND_VARIABLE, |e, a| {
                    e.mem.set_u32(a[2], 0x31);
                    ret(0x66)
                });
                word(e, b"other")
            }
            5 => {
                let g = e.mem.alloc(0x10);
                e.mem.set_u8(g + 4, 6);
                e.register_double(GET_GLOBAL, move |_, _| ret(g));
                e.register_double(FORM_BY_EDITOR_ID, move |_, _| ret(g));
                word(e, b"gTimer")
            }
            6 => {
                let form = e.mem.alloc(0x10);
                e.register_double(RT_DYNAMIC_CAST, move |_, a| {
                    ret(u32::from(a[3] == TYPE_TES_OBJECT_REFR) * a[0])
                });
                e.register(REFR_SCRIPT, |_, _| ret(0x7800));
                e.register(SCRIPT_FIND_VARIABLE, |_, a| {
                    ret(u32::from(a[0] == 0x7800) * 0x73)
                });
                let w = word(e, b"done");
                e.mem.set_u32(w + 0x210, form);
                w
            }
            _ => {
                let form = e.mem.alloc(0x10);
                e.mem.set_u8(form + 4, 0x47);
                e.register_double(FORM_TYPE, move |_, _| ret(0x47));
                let w = word(e, b"done");
                e.mem.set_u32(w + 0x210, form);
                w
            }
        };
        vec![d, w]
    })
    .run()
    .assert_same();
}

#[test]
fn script_compiler_checks_the_command_tables() {
    Diff::new(entry!(
        0x005a_ea50,
        tesscriptcompiler::script_compiler_script_compiler(Ptr) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(
            SCRIPT_TABLE_END_OPCODE,
            if case.word(0) != 0 { 0x1280 } else { 0x127f },
        );
        e.mem.set_u32(
            CONSOLE_END_OPCODE,
            if case.word(1) != 0 { 0x1cd } else { 0x1cc },
        );
        vec![0x40]
    })
    .run()
    .assert_same();
}

#[test]
fn script_error_prints_to_the_console_or_the_log() {
    Diff::new((
        0x005a_ea90,
        tesscriptcompiler::script_compiler_script_error_entry as engine_core::AbiFn,
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        e.mem.set_u32(d + 0x1c, 12);
        e.mem.set_u32(d + 8, case.word(1));
        let extra = if case.word(0) != 0 { 0x55 } else { 0 };
        vec![d, 0x0103_7600, extra]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_reads_the_header_and_initialises_the_script() {
    Diff::new(entry!(
        0x005a_eb90,
        tesscriptcompiler::script_compiler_compile(
            Ptr,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        let header = e.mem.alloc(0x14);
        e.mem.set_u8(header + 0x10, 1);
        e.mem.set_u32(header + 0xc, 40);
        e.register_double(SCRIPT_HEADER_OF, move |_, _| ret(header));
        let d = data(e);
        let s = 0x9900;
        let input = match case.word(0) {
            0 => 0,
            1 => text(e, b"zzz\r\n"),
            2 => text(e, b"set x to 1\n"),
            3 => text(e, b"scn T\r\n"),
            _ => 0,
        };
        if case.word(0) == 3 {
            command(e, b"scn", 0x1d);
        }
        if case.word(0) == 4 {
            e.mem.set_u8(d + 0x18, 1);
            let item = ref_object(e, b"C", 0, 0);
            push(e, d + 0x44, item);
        }
        e.mem.set_u32(d, input);
        vec![0, s, d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_respects_the_nvse_seams() {
    Diff::new(entry!(
        0x005a_eb90,
        tesscriptcompiler::script_compiler_compile(
            Ptr,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let header = e.mem.alloc(0x14);
        e.register_double(SCRIPT_HEADER_OF, move |_, _| ret(header));
        let d = data(e);
        match case.word(0) {
            0 => e.on_site_for_test(0x005a_ebb1, |_, _| Some(0)),
            1 => e.on_site_for_test(0x005a_ebb1, |_, _| Some(2)),
            _ => e.on_site_for_test(0x005a_eda0, |_, w| Some(u32::from(w[0] == 0))),
        }
        vec![0, 0x9900, d]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_partial_script_names_and_runs_the_compile() {
    Diff::new(entry!(
        0x005a_edb0,
        tesscriptcompiler::script_compiler_compile_partial_script(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let header = e.mem.alloc(0x14);
        e.register_double(SCRIPT_HEADER_OF, move |_, _| ret(header));
        let source = e.mem.alloc(0x200);
        let vt = e.mem.alloc(0x140);
        e.mem.set_u32(source, vt);
        let name = text(e, b"RefScript");
        e.mem.set_u32(vt + 0x130, 0x0050_0000);
        e.register_double(0x0050_0000, move |_, _| ret(name));
        let compiler = case.word(1);
        if case.word(0) != 0 {
            e.register_double(REFR_SCRIPT, move |_, _| ret(source));
            e.register(NAME_LENGTH, |_, _| ret(9));
        }
        e.mem.set_u32(COMPILER_NAMES + 8, 0x0103_0000);
        e.mem.set_u32(COMPILER_NAMES + 0xc, 0x0103_0004);
        let reference = if case.word(0) != 0 { 0x4500 } else { 0 };
        vec![0, 0x9900, reference, compiler, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn get_next_expression_reads_command_lines() {
    Diff::new(entry!(
        0x005a_eed0,
        tesscriptcompiler::script_compiler_get_next_expression(
            Ptr,
            Ptr<tesscriptcompiler::CompileData>,
        ) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let (input, compiler) = match case.word(0) {
            0 => {
                command(e, b"set", 0x15);
                (text(e, b"  set x to 1\r\n"), 0)
            }
            1 => {
                command(e, b"scn", 0x1d);
                (text(e, b"scn MyScript\n"), 0)
            }
            2 => {
                command(e, b"if", 0x16);
                (text(e, b"if\r\n"), 0)
            }
            3 => {
                let t = text(e, b"tgm");
                e.mem.set_u32(CONSOLE_COMMANDS, t);
                e.mem.set_u32(CONSOLE_COMMANDS + 8, 0x120);
                (text(e, b"tgm\n"), 0)
            }
            4 | 6 => (text(e, b"set x\n"), 0),
            _ => {
                command(e, b"set", 0x15);
                (text(e, b"  set x\n"), 1)
            }
        };
        if case.word(0) == 4 {
            e.mem.set_u32(d + 4, 100);
        }
        e.mem.set_u32(d, input);
        e.mem.set_u32(d + 8, compiler);
        vec![0, d]
    })
    .run()
    .assert_same();
}

#[test]
fn word_and_line_constructors_clear_their_fields() {
    Diff::new(entry!(0x005a_f310, tesscriptcompiler::fn_005af310(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let w = e.mem.alloc(0x214);
            e.mem.write(w, &[0xaa; 0x214]);
            vec![w]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_f370, tesscriptcompiler::script_line_script_line(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let l = e.mem.alloc(0x41c);
            e.mem.write(l, &[0xaa; 0x41c]);
            vec![l]
        })
        .run()
        .assert_same();
}

#[test]
fn get_next_word_reads_plain_quoted_and_reference_words() {
    Diff::new(entry!(
        0x005a_f5f0,
        tesscriptcompiler::script_compiler_get_next_word(
            Ptr<tesscriptcompiler::CompileData>,
            u32,
            u32,
            u32,
            u8,
            u8,
        ) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let w = word(e, b"");
        let pos = e.mem.alloc(4);
        let (t, allow, force) = match case.word(0) {
            0 => (text(e, b"  abc_1, \"two words\" x"), 0, 0),
            1 => (text(e, b"\"two words\" x"), 0, 0),
            2 => (text(e, b"\"open"), 0, 0),
            3 => (text(e, b"Player.GetAV"), 0, 0),
            4 => {
                e.mem.set_u32(PLAYER_REF, 0x14);
                command(e, b"GetAV", 0x1014);
                e.register_double(RT_DYNAMIC_CAST, |_, a| {
                    ret(u32::from(a[3] == TYPE_TES_OBJECT_REFR) * a[0])
                });
                (text(e, b"Player.GetAV"), 1, 0)
            }
            5 => (text(e, b"\"\" x"), 0, 0),
            _ => {
                e.mem.set_u32(PLAYER_REF, 0x14);
                command(e, b"GetAV", 0x1014);
                e.register_double(RT_DYNAMIC_CAST, |_, a| {
                    ret(u32::from(a[3] == TYPE_TES_OBJECT_REFR) * a[0])
                });
                (text(e, b"\"Player\".GetAV"), 1, 0)
            }
        };
        vec![d, w, t, pos, allow, force]
    })
    .run()
    .assert_same();
}

#[test]
fn verify_referenced_object_list_needs_a_form_or_variable() {
    Diff::new(entry!(
        0x005a_fa50,
        tesscriptcompiler::script_compile_data_verify_referenced_object_list(
            Ptr<tesscriptcompiler::CompileData>,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        match case.word(0) {
            1 => {
                let item = ref_object(e, b"A", 0x10, 0);
                push(e, d + 0x44, item);
                let item = ref_object(e, b"B", 0, 3);
                push(e, d + 0x44, item);
            }
            2 => {
                let item = ref_object(e, b"A", 0x10, 0);
                push(e, d + 0x44, item);
                let item = ref_object(e, b"C", 0, 0);
                push(e, d + 0x44, item);
            }
            _ => {}
        }
        vec![d]
    })
    .run()
    .assert_same();
}

#[test]
fn get_referenced_object_finds_or_adds_objects() {
    Diff::new(entry!(
        0x005a_fad0,
        tesscriptcompiler::script_compile_data_get_referenced_object(
            Ptr<tesscriptcompiler::CompileData>,
            u32,
            u8,
            u8,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let a = ref_object(e, b"Door", 0x5000, 7);
        push(e, d + 0x44, a);
        let mut by_variable = 0u8;
        let mut force = 0u8;
        let w = match case.word(0) {
            0 | 1 => {
                let w = word(e, b"door");
                if case.word(0) == 1 {
                    by_variable = 1;
                    e.mem.set_u32(w + 0x20c, 9);
                }
                w
            }
            2 => {
                e.mem.set_u32(PLAYER_REF, 0x14);
                word(e, b"player")
            }
            3 => {
                e.register(LOOKUP_FORM, |_, a| ret(u32::from(a[0] != 0) * 0x6000));
                word(e, b"abc")
            }
            4 => {
                e.register(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
                e.register(REFR_PERSISTS, |_, _| ret(0));
                word(e, b"abd")
            }
            5 => {
                force = 1;
                word(e, b"Thing")
            }
            _ => {
                let form = e.mem.alloc(0x10);
                e.mem.set_u8(form + 4, 3);
                e.register_double(FORM_BY_EDITOR_ID, move |_, _| ret(form));
                word(e, b"Thing")
            }
        };
        vec![d, w, u32::from(by_variable), u32::from(force)]
    })
    .run()
    .assert_same();
}

#[test]
fn strtoul_wrapper_and_object_by_index() {
    Diff::new(entry!(
        0x005a_fe10,
        tesscriptcompiler::fn_005afe10(u32, u32, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let t = match case.word(0) {
            0 => text(e, b"1f"),
            1 => text(e, b""),
            _ => text(e, b"zz"),
        };
        let end = e.mem.alloc(4);
        vec![t, end, 0x10]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005a_fe30,
        tesscriptcompiler::script_compile_data_get_referenced_object_ov2(
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let item = ref_object(e, b"A", 1, 0);
        push(e, d + 0x44, item);
        let item = ref_object(e, b"B", 2, 0);
        push(e, d + 0x44, item);
        e.mem.set_u32(d + 0x2c, 2);
        vec![d, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn valid_variable_names_are_not_forms_or_functions() {
    Diff::new(entry!(
        0x005a_feb0,
        tesscriptcompiler::script_compiler_is_valid_variable_name(u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        world(e);
        command(e, b"set", 0x15);
        let name = match case.word(0) {
            0 => text(e, b"count"),
            1 => text(e, b"Set"),
            2 => text(e, b""),
            3 => 0,
            4 => {
                e.register(FORM_BY_EDITOR_ID, |_, _| ret(0x10));
                text(e, b"count")
            }
            _ => {
                e.on_site_for_test(0x005a_fedb, |_, _| Some(0));
                e.register(FORM_BY_EDITOR_ID, |_, _| ret(0x10));
                text(e, b"count")
            }
        };
        vec![name]
    })
    .run()
    .assert_same();
}

/// Lines in the compile data's line list, numbered from 1, with these opcodes.
fn lines(e: &mut Engine, d: u32, opcodes: &[u32]) -> Vec<u32> {
    let mut out = vec![];
    for (i, op) in opcodes.iter().enumerate() {
        let l = line(e, i as u32 + 1, *op, b"");
        push(e, d + 0x50, l);
        out.push(l);
    }
    out
}

#[test]
fn verify_blocks_checks_begin_and_end() {
    Diff::new(entry!(
        0x005b_1180,
        tesscriptcompiler::script_compiler_verify_blocks(
            Ptr,
            Ptr<tesscriptcompiler::CompileData>,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let ops: &[u32] = match case.word(0) {
            0 => &[0x1d, 0x12, 0x10, 0x15, 0x11],
            1 => &[0x10, 0x10],
            2 => &[0x11],
            _ => &[0x15],
        };
        lines(e, d, ops);
        vec![0, d]
    })
    .run()
    .assert_same();
}

#[test]
fn count_block_and_if_lines() {
    Diff::new(entry!(
        0x005b_12c0,
        tesscriptcompiler::script_compiler_count_block_lines(
            Ptr,
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> i32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let ops: &[u32] = match case.word(0) {
            0 => &[0x10, 0x12, 0x15, 0x16, 0x15, 0x17, 0x15, 0x19, 0x11],
            1 => &[0x10, 0x15],
            2 => &[0x10, 0x10],
            _ => &[0x10, 0xffff],
        };
        let ls = lines(e, d, ops);
        vec![0, d, ls[0]]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005b_13e0,
        tesscriptcompiler::script_compiler_count_if_lines(
            Ptr,
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> i32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let ops: Vec<u32> = match case.word(0) {
            0 => vec![0x16, 0x16, 0x15, 0x19, 0x19],
            1 => vec![0x16, 0x17, 0x15],
            2 => {
                let mut ops = vec![0x16; 11];
                ops.push(0x19);
                ops
            }
            3 => vec![0x16, 0x15],
            _ => vec![0x16, 0xffff],
        };
        let ls = lines(e, d, &ops);
        vec![0, d, ls[0]]
    })
    .run()
    .assert_same();
}

#[test]
fn replace_variables_and_functions_codes_words() {
    Diff::new(entry!(
        0x005b_1570,
        tesscriptcompiler::script_compiler_replace_variables_and_functions(
            Ptr,
            Ptr<tesscriptcompiler::CompileData>,
            u32,
            u32,
            u32,
        ) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let item = variable(e, b"x", 3, 0);
        push(e, d + 0x3c, item);
        command(e, b"GetX", 0x1010);
        let t = match case.word(0) {
            0 => text(e, b"x + 1"),
            1 => text(e, b"GetX"),
            2 => text(e, b"zork"),
            _ => {
                e.mem.set_u16(SCRIPT_COMMANDS + 0x12, 1);
                let p = parameters(e, &[(1, 0)]);
                e.mem.set_u32(SCRIPT_COMMANDS + 0x14, p);
                e.mem.set_u32(SCRIPT_COMMANDS + 0x1c, 0x0103_f000);
                e.register_double(0x0103_f000, |e, a| {
                    let size = e.mem.u32(a[2] + 0x40c);
                    e.mem.set_u8(a[2] + 0x20c + size, 0xaa);
                    e.mem.set_u32(a[2] + 0x40c, size + 1);
                    e.mem.set_u32(a[2] + 0x208, 2);
                    ret(1)
                });
                e.on_site_for_test(0x005b_17dd, |e, w| {
                    e.mem.set_u32(w[0] + 0x410, w[1]);
                    None
                });
                text(e, b"GetX 7")
            }
        };
        let out = e.mem.alloc(0x40);
        let number = e.mem.alloc(4);
        e.mem.set_u32(number, 7);
        vec![0, d, number, t, out]
    })
    .run()
    .assert_same();
}

#[test]
fn get_function_searches_the_three_tables() {
    Diff::new(entry!(
        0x005b_1910,
        tesscriptcompiler::script_compiler_get_function(u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        world(e);
        let block = text(e, b"GameMode");
        e.mem.set_u32(BLOCK_TABLE + 0x28 * 2 + 4, block);
        e.mem.set_u32(BLOCK_TABLE + 0x28 * 2 + 8, 0x10);
        let console = text(e, b"tgm");
        e.mem.set_u32(CONSOLE_COMMANDS + 0x28 * 5, console);
        e.mem.set_u32(CONSOLE_COMMANDS + 0x28 * 5 + 8, 0x105);
        command(e, b"set", 0x15);
        let s = match case.word(0) {
            0 => b"gamemode".to_vec(),
            1 => b"TGM".to_vec(),
            2 => b"nothing".to_vec(),
            3 => b"set".to_vec(),
            4 => {
                e.on_site_for_test(0x005b_19ba, |_, _| Some(1));
                b"anything".to_vec()
            }
            _ => {
                e.on_site_for_test(0x005b_19ba, |_, _| Some(0));
                b"set".to_vec()
            }
        };
        let w = word(e, &s);
        vec![w]
    })
    .run()
    .assert_same();
}

#[test]
fn parentheses_quotes_and_blanks() {
    Diff::new(entry!(
        0x005b_1a90,
        tesscriptcompiler::fn_005b1a90(u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let (t, start) = match case.word(0) {
            0 => (text(e, b"(a (b)) c)"), 0),
            1 => (text(e, b"(a (b))"), 0),
            _ => (text(e, b"(a (b))"), 1),
        };
        vec![t, start]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005b_1b00,
        tesscriptcompiler::fn_005b1b00(u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let (t, start) = match case.word(0) {
            0 => (text(e, b"\"a\" \"b"), 0),
            1 => (text(e, b"\"a\" \"b"), 1),
            2 => (text(e, b"\"a\" \"b\""), 0),
            _ => (text(e, b"\"a\" \"b\""), 5),
        };
        vec![t, start]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005b_1b60,
        tesscriptcompiler::fn_005b1b60(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let t = text(e, b" \t,,x");
        let pos = e.mem.alloc(4);
        vec![t, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_line_compiles_each_kind_of_line() {
    Diff::new(entry!(
        0x005a_ff40,
        tesscriptcompiler::script_compiler_compile_line(
            Ptr,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let script = 0x9900;
        let l = match case.word(0) {
            0 => {
                let item = variable(e, b"x", 3, 0);
                push(e, d + 0x3c, item);
                e.register_double(EXPRESSION_TO_POSTFIX, |e, a| {
                    let p = e.mem.alloc(4);
                    e.mem.write(p, &[1, 2, 3]);
                    e.mem.set_u32(a[2], 3);
                    ret(p)
                });
                line(e, 1, 0x15, b" x to 5")
            }
            1 => {
                let item = variable(e, b"x", 3, 0);
                push(e, d + 0x3c, item);
                line(e, 2, 0x15, b" x 5")
            }
            2 => {
                let name = text(e, b"GameMode");
                e.mem.set_u32(BLOCK_TYPES, name);
                e.mem.set_u16(BLOCK_TYPES + 8, 0);
                let begin = line(e, 1, 0x10, b" GameMode");
                push(e, d + 0x50, begin);
                let item = line(e, 2, 0x11, b"");
                push(e, d + 0x50, item);
                begin
            }
            3 => {
                e.set_global::<u32>(BLOCK_JUMP, 2);
                e.mem.set_u32(d + 0x24, 6);
                let out = e.mem.u32(d + 0x20);
                e.mem.set_u32(out + 6, 4);
                line(e, 3, 0x11, b"")
            }
            4 => {
                e.register_double(VARIABLE_CONSTRUCT, |e, a| {
                    e.mem.write(a[0], &[0; 0x20]);
                    ret(a[0])
                });
                e.mem.set_u32(d + 0x34, 4);
                line(e, 3, 0x14, b" speed")
            }
            5 => line(e, 1, 0x16, b" (x"),
            6 => {
                let item = variable(e, b"x", 3, 0);
                push(e, d + 0x3c, item);
                e.register_double(EXPRESSION_TO_POSTFIX, |e, a| {
                    e.mem.set_u32(a[0], 5);
                    e.mem.set_u32(a[2], 1);
                    ret(0)
                });
                line(e, 1, 0x16, b" x")
            }
            7 => line(e, 1, 0x99, b""),
            8 => {
                let p = parameters(e, &[(1, 0)]);
                e.mem.set_u32(SCRIPT_COMMANDS + 0x12, 1);
                e.mem.set_u32(SCRIPT_COMMANDS + 0x14, p);
                e.mem.set_u32(SCRIPT_COMMANDS + 0x1c, 0x0103_f000);
                e.register_double(0x0103_f000, |e, a| {
                    e.mem.set_u32(0x0118_c000, e.mem.u32(a[2] + 0x208));
                    ret(1)
                });
                e.mem.set_u8(PARAMETER_TYPES + 8, 1);
                line(e, 1, 0x1000, b" 7")
            }
            9 => {
                let item = variable(e, b"x", 3, 0);
                push(e, d + 0x3c, item);
                e.register_double(EXPRESSION_TO_POSTFIX, |e, a| {
                    let p = e.mem.alloc(4);
                    e.mem.write(p, &[7, 8]);
                    e.mem.set_u32(a[2], 2);
                    ret(p)
                });
                let item = line(e, 2, 0x19, b"");
                push(e, d + 0x50, item);
                line(e, 1, 0x16, b" x")
            }
            10 => {
                let item = line(e, 2, 0x19, b"");
                push(e, d + 0x50, item);
                line(e, 1, 0x17, b"")
            }
            11 | 12 => {
                let name = text(e, b"GameMode");
                e.mem.set_u32(BLOCK_TYPES, name);
                e.mem.set_u16(BLOCK_TYPES + 8, 0);
                e.mem.set_u16(BLOCK_TYPES + 0x12, 1);
                let p = parameters(e, &[(1, 0)]);
                e.mem.set_u32(BLOCK_TYPES + 0x14, p);
                e.mem.set_u32(BLOCK_TYPES + 0x1c, 0x0103_f100);
                e.mem
                    .set_u8(BLOCK_TYPES + 0x10, u8::from(case.word(0) == 12));
                e.mem.set_u8(d + 0x38, u8::from(case.word(0) == 12));
                e.register_double(0x0103_f100, |e, a| {
                    let size = e.mem.u32(a[2] + 0x40c);
                    e.mem.set_u16(a[2] + 0x20c + size, 0xabcd);
                    e.mem.set_u32(a[2] + 0x40c, size + 2);
                    ret(1)
                });
                let begin = line(e, 1, 0x10, b" GameMode 7");
                push(e, d + 0x50, begin);
                let item = line(e, 2, 0x11, b"");
                push(e, d + 0x50, item);
                begin
            }
            13 => {
                e.mem.set_u8(SCRIPT_COMMANDS + 0x10, 1);
                e.mem.set_u8(d + 0x38, 1);
                line(e, 1, 0x1000, b"")
            }
            _ => {
                e.mem.set_u8(SCRIPT_COMMANDS + 0x10, 1);
                let item = ref_object(e, b"A", 0, 0);
                push(e, d + 0x44, item);
                e.mem.set_u32(d + 0x2c, 1);
                let l = line(e, 1, 0x1000, b"");
                e.mem.set_u32(l + 0x414, 1);
                l
            }
        };
        vec![0, script, d, l]
    })
    .run()
    .assert_same();
}

#[test]
fn compile_line_respects_its_seams() {
    Diff::new(entry!(
        0x005a_ff40,
        tesscriptcompiler::script_compiler_compile_line(
            Ptr,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
            u32,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let item = variable(e, b"x", 3, 0);
        push(e, d + 0x3c, item);
        e.register_double(EXPRESSION_TO_POSTFIX, |e, a| {
            let p = e.mem.alloc(4);
            e.mem.write(p, &[1, 2, 3]);
            e.mem.set_u32(a[2], 3);
            ret(p)
        });
        let l = if case.word(0) == 0 {
            // The size limit is replaced by the seam's answer.
            e.mem.set_u32(d + 0x24, 0x3ff8);
            e.on_site_for_test(0x005b_0f68, |_, _| Some(1));
            line(e, 1, 0x15, b" x to 5")
        } else {
            // The parentheses check is passed over by the seam's answer.
            e.on_site_for_test(0x005b_0a3f, |_, _| Some(1));
            line(e, 1, 0x16, b" (x")
        };
        vec![0, 0x9900, d, l]
    })
    .run()
    .assert_same();
}

#[test]
fn standard_compile_writes_values_and_objects() {
    Diff::new(entry!(
        0x005b_1ba0,
        tesscriptcompiler::script_compiler_standard_compile(
            u16,
            u32,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        e.mem.set_u8(PARAMETER_TYPES + 8, 1);
        e.mem.set_u8(PARAMETER_TYPES + 0x13 * 8 + 1, 1);
        let form = e.mem.alloc(0x10);
        e.mem.set_u8(form + 4, 6);
        e.register_double(FORM_BY_EDITOR_ID, move |_, _| ret(form));
        let (count, p, text, extra) = match case.word(0) {
            0 => (
                3u32,
                parameters(e, &[(1, 0), (0x13, 0), (1, 1)]),
                &b" 42 gValue"[..],
                0,
            ),
            1 => (1u32, parameters(e, &[(1, 0)]), &b""[..], 0),
            2 => {
                e.mem.set_u8(form + 4, 7);
                (1u32, parameters(e, &[(0x13, 0)]), &b" gOther"[..], 0)
            }
            3 => (1u32, parameters(e, &[(0, 0)]), &b" a b"[..], 0),
            _ => (1u32, parameters(e, &[(3, 0)]), &b" a"[..], 0),
        };
        let l = line(e, 1, 0x1000, text);
        vec![count, p, l, d, extra]
    })
    .run()
    .assert_same();
}

#[test]
fn message_box_compile_text_variables_and_time() {
    // The text wrapper: a quoted text and one variable.
    Diff::new(entry!(
        0x005b_3ca0,
        tesscriptcompiler::fn_005b3ca0(u16, u32, u32, Ptr<tesscriptcompiler::CompileData>) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let d = data(e);
        let item = variable(e, b"x", 3, 0);
        push(e, d + 0x3c, item);
        let p = parameters(e, &[(0, 0)]);
        let l = line(e, 1, 0x1000, b" \"Hits\" x");
        vec![1, p, l, d]
    })
    .run()
    .assert_same();

    // The time wrapper: a message form and a display time.
    Diff::new(entry!(
        0x005b_3c70,
        tesscriptcompiler::fn_005b3c70(u16, u32, u32, Ptr<tesscriptcompiler::CompileData>) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let d = data(e);
        let message = e.mem.alloc(0x40);
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(message + 0x24, vt);
        e.mem.set_u32(vt + 0x10, 0x0050_0000);
        let description = text(e, b"No values");
        e.register_double(0x0050_0000, move |_, _| ret(description));
        e.register_double(FORM_BY_EDITOR_ID, move |_, _| ret(message));
        e.register(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
        e.register(IS_AN_INTEGER, |_, _| ret(1));
        e.register(TEXT_TO_INTEGER, |_, _| ret(5));
        let p = parameters(e, &[(0, 0)]);
        let l = line(e, 1, 0x1000, b" MyMessage 5");
        vec![1, p, l, d]
    })
    .run()
    .assert_same();

    // The buttons wrapper: two button texts.
    Diff::new(entry!(
        0x005b_3c40,
        tesscriptcompiler::fn_005b3c40(u16, u32, u32, Ptr<tesscriptcompiler::CompileData>) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        world(e);
        let d = data(e);
        let message = e.mem.alloc(0x40);
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(message + 0x24, vt);
        e.mem.set_u32(vt + 0x10, 0x0050_0000);
        let description = text(e, b"No values");
        e.register_double(0x0050_0000, move |_, _| ret(description));
        e.register_double(FORM_BY_EDITOR_ID, move |_, _| ret(message));
        e.register(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
        e.register_double(VECTOR_CONSTRUCTOR, |e, a| {
            for i in 0..a[2] {
                e.call(a[3], &[a[0] + i * a[1]]);
            }
            Ret::default()
        });
        let p = parameters(e, &[(0, 0)]);
        let l = line(e, 1, 0x1000, b" MyMessage Yes No");
        vec![1, p, l, d]
    })
    .run()
    .assert_same();

    // The direct entry over the compile data: text flag with a variable, and too few variables.
    Diff::new(entry!(
        0x005b_3cd0,
        tesscriptcompiler::script_compiler_message_box_compile(
            u32,
            u32,
            u32,
            Ptr<tesscriptcompiler::CompileData>,
            u8,
            u8,
        ) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let d = data(e);
        let item = variable(e, b"x", 3, 0);
        push(e, d + 0x3c, item);
        let p = parameters(e, &[(0, 0)]);
        let (text_only, input) = if case.word(0) == 0 {
            (1u8, &b" \"Hits: %.0f %%\" x"[..])
        } else {
            (1, &b" \"%g %g\" x"[..])
        };
        let l = line(e, 1, 0x1000, input);
        vec![1, p, l, d, u32::from(text_only), 0]
    })
    .run()
    .assert_same();
}
