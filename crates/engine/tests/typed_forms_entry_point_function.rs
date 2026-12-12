//! The differential test of `BGSEntryPointFunction`'s unit
//! (`engine_typed::forms::entry_point_function`) against its translation
//! (`bgsentrypointfunction.rs`).
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the file, the compile index, the form
//! map lookup, flag 8, `SetTemporary`, the record writer), the allocator and `__RTDynamicCast`
//! (over RTTI records the world builds), `strlen`, `memset`, the text length, the leaves, the
//! folded getters it borrows (`006b9130`, `00488d50`, `00413f40`, `00500940`), `std::abs`, the
//! form's script, the extra data list's count, script and script locals over a real list, the
//! script referenced object's constructor and the thread word. The objects are blocks of `0x6b`
//! with the fields each test sets and a vtable per class.
//!
//! What stands in: the memory manager (failing on the call a case names), the interlocked imports,
//! the warnings and their count, `RandomFloat`, the container and its fill from a leveled list, the
//! inventory changes, the script's own functions and `Script::Run`, the activate choice's test and
//! menu, the file's chunk calls, the string's set, the list's append, the script variable's
//! constructor and load, and the vtable slots (each answering what the object or the case holds).

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::facegen::FACEGEN;
use engine_typed::forms::{entry_point_function as epf, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::interface::INTERFACE;
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::pathing::PATHING;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use rtti_records::Rtti;

/// Where the stand-ins find their answers and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
/// Answer words, by index.
const A_CHUNK: u32 = 0;
const A_NEW_COUNT: u32 = 1;
const A_NEW_FAILS_AT: u32 = 2;
const A_WARNING_TURN: u32 = 3;
const A_DIFFERS: u32 = 4;
const A_CHANGES: u32 = 5;
const A_ENTRIES: u32 = 6;
const A_RUNS_SCRIPT: u32 = 7;
const A_HAS_EDITOR_ID: u32 = 8;
/// The warning counts the stand-in answers in turn.
const WARNINGS: u32 = CONTROL + 0x80;
/// The bytes the chunk data stand-in hands out.
const CHUNK_BYTES: u32 = CONTROL + 0x100;
/// The vtables, one per class (`VTABLES + 0x200 * class`, the locator in the word before).
const VTABLES: u32 = CONTROL + 0x1004;
/// The form map, its vtable (hash, key test) and its 8 buckets.
const MAP: u32 = CONTROL + 0x3000;
const MAP_VTABLE: u32 = CONTROL + 0x3100;
const MAP_TABLE: u32 = CONTROL + 0x3200;
const RTTI_AREA: u32 = 0x0351_0000;
/// The C runtime's block for the thread and the FLS getter that hands it out.
const THREAD: u32 = 0x0352_0000;
const FLS_GETTER: u32 = 0x00ff_7800;

/// Stand-in function addresses: class `c`'s slot `s` holds `VT_FN + 0x200 * c + s`.
const VT_FN: u32 = 0x00ff_4000;
const MAP_FN: u32 = 0x00ff_7000;

/// The classes: a plain object; the four function datas (their slot +4 answers their index, the
/// data type); a data answering 0x101; a leveled list form; a form with a script (its scriptable
/// part at +0x10); the subject's counter.
const PLAIN: u32 = 0;
const ONE: u32 = 1;
const TWO: u32 = 2;
const LEVELED: u32 = 3;
const CHOICE: u32 = 4;
const WIDE_TYPE: u32 = 5;
const LEVELED_FORM: u32 = 6;
const SCRIPTED: u32 = 7;
const COUNTER: u32 = 8;
const CLASSES: u32 = 9;
/// What a cast of a class finds (type, offset).
const FINDS: [&[(u32, u32)]; CLASSES as usize] = [
    &[],
    &[(TYPE_ONE_VALUE, 0)],
    &[(TYPE_TWO_VALUE, 0)],
    &[(TYPE_LEVELED_LIST, 0)],
    &[(TYPE_ACTIVATE_CHOICE, 0)],
    &[(TYPE_ONE_VALUE, 0)],
    &[(TYPE_LEVELED_ITEM, 0)],
    &[(TYPE_SCRIPTABLE_FORM, 0x10)],
    &[],
];

// The exe's globals.
const EMPTY_TEXT: u32 = 0x0101_1584;
const ARGUMENT_COUNTS: u32 = 0x0119_7400;
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_MAP: u32 = 0x011c_54c0;
const CURRENT_VARIABLE: u32 = 0x011c_b0fc;

// The type descriptors the casts name.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_SCRIPTABLE_FORM: u32 = 0x0118_3254;
const TYPE_LEVELED_ITEM: u32 = 0x0118_6f7c;
const TYPE_DATA: u32 = 0x0119_7440;
const TYPE_ONE_VALUE: u32 = 0x0119_7410;
const TYPE_TWO_VALUE: u32 = 0x0119_7468;
const TYPE_LEVELED_LIST: u32 = 0x0119_7498;
const TYPE_ACTIVATE_CHOICE: u32 = 0x0119_74cc;

const SIG_SCRO: u32 = 0x4f52_4353;
const SIG_SCRV: u32 = 0x5652_4353;
const SIG_SLSD: u32 = 0x4453_4c53;
const SIG_SCVR: u32 = 0x5256_4353;
const SIG_SCHR: u32 = 0x5248_4353;
const SIG_SCDA: u32 = 0x4144_4353;
const SIG_EPF2: u32 = 0x3246_5045;
const SIG_EPF3: u32 = 0x3346_5045;
const SIG_OTHER: u32 = 0x5858_5858;

// A file's current chunk size and its byte-swap byte.
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;

// A form's id and the forms' ids in the map: a leveled list, a plain form; one id it lacks.
const FORM_ID: u32 = 0xc;
const ID_LEVELED: u32 = 0x0000_1b01;
const ID_PLAIN: u32 = 0x0000_1b02;
const ID_MISSING: u32 = 0x0000_1b03;

// A function data's fields: its values, list or label, its result script, its word.
const DATA_SIZE: u32 = 0x60;
const VALUE: u32 = 4;
const SECOND: u32 = 8;
const SCRIPT: u32 = 8;
const WORD: u32 = 0x5c;
/// A form's word the item-added slot (+0xe4) answers.
const ADDED_AT: u32 = 0x20;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_st0(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn none(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn answer(e: &Engine, k: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * k)
}

fn set_answer(e: &mut Engine, k: u32, value: u32) {
    e.mem.set_u32(CONTROL + 4 * k, value);
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A heap block with its size in the word before it.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(b, size);
    b + 4
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x200 * class
}

/// A text in a block of its own.
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let t = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(t, s);
    t
}

/// A list's append of the word at `item`: into an empty first node, else a new node at the end.
fn append(e: &mut Engine, list: u32, item: u32) {
    let value = e.mem.u32(item);
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, value);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let added = e.mem.alloc(8);
    e.mem.set_u32(added, value);
    e.mem.set_u32(node + 4, added);
}

/// The globals, the vtables and their RTTI records, the form map and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0102_5000,
        0x0118_7000,
        0x0119_7000,
        0x011c_1000,
        0x011c_3000,
        0x011c_4000,
        0x011c_5000,
        0x011c_8000,
        0x011c_a000,
        0x011c_b000,
        0x011c_d000,
        0x011d_4000,
        0x011d_8000,
        0x011d_9000,
        0x011d_d000,
        0x011d_e000,
        0x011f_6000,
        THREAD,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_cstr(EMPTY_TEXT, b"");
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(FORM_MAP, MAP);
    for (k, count) in (0u32..).zip([1, 1, 2]) {
        e.mem.set_u32(ARGUMENT_COUNTS + 4 * k, count);
    }

    // The vtables and their RTTI records; every slot does nothing unless set below.
    Rtti::name_types(
        e,
        &[
            TYPE_TES_FORM,
            TYPE_SCRIPTABLE_FORM,
            TYPE_LEVELED_ITEM,
            TYPE_DATA,
            TYPE_ONE_VALUE,
            TYPE_TWO_VALUE,
            TYPE_LEVELED_LIST,
            TYPE_ACTIVATE_CHOICE,
        ],
    );
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for class in 0..CLASSES {
        let locator = rtti.class(e, FINDS[class as usize], &[TYPE_TES_FORM, TYPE_DATA]);
        Rtti::give(e, vtable(class), locator);
        let functions = VT_FN + 0x200 * class;
        for slot in (0..0x1f0).step_by(4) {
            e.mem.set_u32(vtable(class) + slot, functions + slot);
            e.register(functions + slot, none);
        }
        // The data type (the class, by the object's vtable); whether an item is added (the form's
        // word); the editor id.
        e.register(functions + 4, |e, a| {
            let class = (e.mem.u32(a[0]) - VTABLES) / 0x200;
            ret(if class == WIDE_TYPE { 0x101 } else { class })
        });
        e.register(functions + 0xe4, |e, a| ret(e.mem.u32(a[0] + ADDED_AT)));
        e.register(functions + 0x130, |_, _| ret(EMPTY_TEXT));
    }
    // The subject's counter: three times the count asked for, less 4.
    e.register(VT_FN + 0x200 * COUNTER + 8, |_, a| {
        ret((a[1] as i32).wrapping_mul(3).wrapping_sub(4) as u32)
    });

    // The form map: `this`, then the key; 8 buckets by the key's low bits.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));

    // The memory manager's allocate (failing on the call the case names), free and reallocate.
    e.register(0x00aa_3e40, |e, a| {
        let count = answer(e, A_NEW_COUNT) + 1;
        set_answer(e, A_NEW_COUNT, count);
        if count == answer(e, A_NEW_FAILS_AT) {
            return ret(0);
        }
        ret(heap_block(e, a[1]))
    });
    e.register(0x00aa_4060, |_, _| ret(0));
    e.register(0x00aa_4150, |e, a| {
        let grown = heap_block(e, a[2]);
        if a[1] != 0 {
            let old = e.mem.u32(a[1] - 4).min(a[2]);
            for i in 0..old {
                let b = e.mem.u8(a[1] + i);
                e.mem.set_u8(grown + i, b);
            }
        }
        ret(grown)
    });
    // The interlocked imports and the thread id the extra data lock takes.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    // What `fabs` reaches on a NaN: the thread's block (from the FLS getter, `TlsGetValue`'s
    // answer), `GetLastError` and `SetLastError` keeping no error.
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register(FLS_GETTER, |_, _| ret(THREAD));
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));

    // The warnings, their count (in turn) and their switch.
    e.register(0x005b_5e40, none);
    e.register(0x0043_b2b0, none);
    e.register(0x0046_e8a0, |e, _| {
        let turn = answer(e, A_WARNING_TURN);
        set_answer(e, A_WARNING_TURN, turn + 1);
        ret(e.mem.u32(WARNINGS + 4 * (turn % 8)))
    });
    e.register(0x0047_4cb0, |e, _| ret(answer(e, A_HAS_EDITOR_ID)));
    // `RandomFloat`: the mean of its two floats.
    e.register(0x0047_6b70, |_, a| {
        let low = f64::from(f32::from_bits(a[0]));
        let high = f64::from(f32::from_bits(a[1]));
        ret_st0((low + high) / 2.0)
    });
    // The script: its constructor; its destructor, copy, save, compiled data and `InitItem` do
    // nothing; its compare answers the case's word. The activate choice's test and the menu's add.
    e.register(0x005a_a0f0, |e, a| {
        e.mem.zero(a[0], 0x54);
        e.mem.set_u32(a[0], vtable(PLAIN));
        ret(a[0])
    });
    for addr in [
        0x005a_a1a0,
        0x005a_a420,
        0x005a_be00,
        0x005a_ae70,
        0x005a_b400,
        0x005a_e3d0,
    ] {
        e.register(addr, none);
    }
    e.register(0x005a_b240, |e, _| ret(answer(e, A_DIFFERS)));
    e.register(0x005f_5930, |e, _| ret(answer(e, A_RUNS_SCRIPT)));
    // The script locals made for an extra data list.
    e.register(0x005a_bf60, |e, _| ret(block(e, 0x10)));
}

/// A form of `class` with an id, in the map when `mapped`.
fn form(e: &mut Engine, class: u32, id: u32, mapped: bool) -> u32 {
    let f = block(e, 0x40);
    e.mem.set_u32(f, vtable(class));
    e.mem.set_u32(f + 8, 0);
    e.mem.set_u32(f + FORM_ID, id);
    e.mem.set_u32(f + 0x10, 0);
    e.mem.set_u32(f + 0x14, 0);
    if mapped {
        let node = e.mem.alloc(0xc);
        let bucket = MAP_TABLE + 4 * (id & 7);
        let first = e.mem.u32(bucket);
        e.mem.set_u32(node, first);
        e.mem.set_u32(node + 4, id);
        e.mem.set_u32(node + 8, f);
        e.mem.set_u32(bucket, node);
    }
    f
}

/// A function data of `class`: its two values, a script at +8 its constructor's stand-in gives,
/// the word 0. Class `PLAIN` is a plain object; no data (0) for `NO_DATA`.
const NO_DATA: u32 = 0x100;

fn data(e: &mut Engine, class: u32, value: u32, second: u32) -> u32 {
    if class == NO_DATA {
        return 0;
    }
    let d = block(e, DATA_SIZE);
    e.mem.set_u32(d, vtable(class));
    e.mem.set_u32(d + VALUE, value);
    e.mem.set_u32(d + SECOND, second);
    if class == CHOICE {
        e.mem.set_u32(d + 4, 0);
        e.mem.zero(d + SCRIPT, 0x54);
        e.mem.set_u32(d + SCRIPT, vtable(PLAIN));
        e.mem.set_u16(d + WORD, 0);
    }
    d
}

/// The one-line bodies the natives do in place, which the translations call.
const IN_PLACE: &[u32] = &[
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's byte-swap byte
    0x0040_1500, // the big-endian byte
    0x005d_43c0, // a script's referenced objects
    0x005d_43e0, // a script's variables
    0x0040_1170, // the form type
    0x0040_77c0, // temporary
    0x0046_0140, // the list's first node
    0x0047_c850, // the save/load stub
    0x0040_ec80, // the extra data's base constructor
    0x0096_a2d0, // the empty list's
    0x0068_15c0, // the word at 0
    0x0082_56d0, // the list's empty test
    0x0046_0340, // flag 2
    0x0040_7a90, // the half swap
    0x0041_41e0, // the chunk header's swap
    0x0047_0650, // FORM::Endian
    0x0047_0bb0, // the record version
    0x0047_3070, // the record writer's buffer
    0x0047_3080, // and its size
    0x0047_3250, // the file's compile index
    0x0040_1020, // the memory manager (the reallocation's)
    0x0040_1080, // the word swap
];

/// The families the unit's calls reach, `Script::Run`'s too unless `with_scripts` is off (then
/// `00500940` goes by address), with the in-place bodies but `own` left out of the calls.
fn families(d: Diff, with_scripts: bool, own: &[u32]) -> Diff {
    let ignored: Vec<u32> = IN_PLACE
        .iter()
        .copied()
        .filter(|a| !own.contains(a))
        .collect();
    let d = d
        .family(&FORMS)
        .family(&LEAVES)
        .family(&CRT)
        .family(&DRAW_F)
        .family(&SCENE)
        .family(&DISPATCH)
        .family(&EXTRA_DATA)
        .family(&CELL_REFS)
        .family(&AI)
        .family(&AI_QUERIES)
        .family(&MULTIBOUND)
        .family(&FACEGEN)
        .family(&GAME_UPDATE)
        .family(&INTERFACE)
        .family(&MAGIC)
        .family(&PATHING)
        .ignore_calls(&ignored);
    if with_scripts {
        d.family(&SCRIPTS)
    } else {
        d.goes_by_address(&[0x0050_0940])
    }
}

/// What every Diff here shares ([`families`]).
trait Unit {
    /// For a function that calls none of the in-place bodies itself.
    fn unit(self) -> Diff;
    /// For a function that calls the in-place bodies `own` itself.
    fn calling(self, own: &[u32]) -> Diff;
    /// Without `Script::Run`'s family, for a stand-in of it.
    fn scriptless(self) -> Diff;
}

impl Unit for Diff {
    fn unit(self) -> Diff {
        families(self, true, &[])
    }
    fn calling(self, own: &[u32]) -> Diff {
        families(self, true, own)
    }
    fn scriptless(self) -> Diff {
        families(self, false, &[])
    }
}

/// The arguments' cases: both set, the first null, the second null.
const ARGUMENTS: &[u32] = &[0, 1, 2];

/// The arguments block: the first word `first`, the second a plain object, one of them 0 by case.
fn arguments(e: &mut Engine, case: u32, first: u32) -> u32 {
    let args = e.mem.alloc(8);
    let second = form(e, PLAIN, 0x0400_0001, false);
    e.mem.set_u32(args, if case == 1 { 0 } else { first });
    e.mem.set_u32(args + 4, if case == 2 { 0 } else { second });
    args
}

/// The subject: its counter object at +0xa4.
fn subject(e: &mut Engine) -> u32 {
    let s = block(e, 0xb0);
    e.mem.set_u32(s, vtable(PLAIN));
    e.mem.set_u32(s + 0xa4, vtable(COUNTER));
    s
}

#[test]
fn check_function_arguments() {
    Diff::new(entry!(
        0x005e_5b80,
        epf::check_function_arguments(u32, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 2, 1]),
        Input::Of(&[1, 0, 2, 0x101, 5]),
        Input::Of(&[7]),
        Input::Of(&[0, 2, 1]),
        Input::Of(&[1, 2, 0, 0x101, 0x201]),
        Input::Of(ARGUMENTS),
        Input::Of(&[ONE, NO_DATA, PLAIN, TWO, WIDE_TYPE]),
    ])
    .setup(|e, case| {
        world(e);
        let target = e.mem.alloc(4);
        let args = arguments(e, case.word(5), target);
        let d = data(e, case.word(6), 0, 0);
        vec![
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            args,
            d,
        ]
    })
    .run()
    .assert_same();
}

/// A float entry point function's arguments. Its inputs, the passing ones first: the function
/// type, the count, the arguments, the data's class; the target's float, the data's two values.
fn float_entry(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let s = subject(e);
    let target = e.mem.alloc(4);
    e.mem.set_u32(target, case.f32(4).to_bits());
    let args = arguments(e, case.word(2), target);
    let d = data(
        e,
        case.word(3),
        case.f32(5).to_bits(),
        case.f32(6).to_bits(),
    );
    vec![s, case.word(0), case.word(1), args, d]
}

#[test]
fn set_value() {
    Diff::new(entry!(0x005e_5c70, epf::set_value(u32, u32, u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[1, 2]),
            Input::Of(ARGUMENTS),
            Input::Of(&[ONE, TWO]),
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .float_sweep(48)
        .setup(float_entry)
        .run()
        .assert_same();
}

#[test]
fn add_value() {
    Diff::new(entry!(0x005e_5cc0, epf::add_value(u32, u32, u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[1, 2]),
            Input::Of(ARGUMENTS),
            Input::Of(&[ONE, TWO]),
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .float_sweep(48)
        .setup(float_entry)
        .run()
        .assert_same();
}

#[test]
fn multiply_value() {
    Diff::new(entry!(
        0x005e_5d20,
        epf::multiply_value(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[ONE, TWO]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(48)
    .setup(float_entry)
    .run()
    .assert_same();
}

#[test]
fn add_random_value() {
    Diff::new(entry!(
        0x005e_5d80,
        epf::add_random_value(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[TWO, ONE]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(48)
    .setup(float_entry)
    .run()
    .assert_same();
}

#[test]
fn add_scaled_count() {
    Diff::new(entry!(
        0x005e_5df0,
        epf::add_scaled_count(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[TWO, ONE]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(48)
    .setup(float_entry)
    .run()
    .assert_same();
}

/// A passing call whose result differs between the exe's x87 and plain math: a scale of 1 + 2^-23,
/// a count of 5 (second value 3.0) and a target of -4.0 give `0x3f80_0004` with the product and sum
/// rounded to 24 bits (control word 0x007f), `0x3f80_0005` at 53 bits or in `f64`.
#[test]
fn add_scaled_count_rounding() {
    Diff::new(entry!(
        0x005e_5df0,
        epf::add_scaled_count(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[1]),
        Input::Of(&[0]),
        Input::Of(&[TWO]),
        Input::F32Swept(0xc080_0000),
        Input::F32Swept(0x3f80_0001),
        Input::F32Swept(0x4040_0000),
    ])
    .setup(float_entry)
    .run()
    .assert_same();
}

/// A passing call whose result differs between the exe's x87 and plain math: values 1.0 and
/// 1 + 2^-23 (the `RandomFloat` stand-in answers 1 + 2^-24) and a target of 2^-60 give
/// `0x3f80_0001` with the sum rounded to 24 bits (control word 0x007f), `0x3f80_0000` at 53 bits
/// or in `f64`.
#[test]
fn add_random_value_rounding() {
    Diff::new(entry!(
        0x005e_5d80,
        epf::add_random_value(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[1]),
        Input::Of(&[0]),
        Input::Of(&[TWO]),
        Input::F32Swept(0x2180_0000),
        Input::F32Swept(0x3f80_0000),
        Input::F32Swept(0x3f80_0001),
    ])
    .setup(float_entry)
    .run()
    .assert_same();
}

#[test]
fn set_absolute() {
    Diff::new(entry!(
        0x005e_5ea0,
        epf::set_absolute(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[NO_DATA, PLAIN, ONE]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(48)
    .setup(float_entry)
    .run()
    .assert_same();
}

#[test]
fn set_negative_absolute() {
    Diff::new(entry!(
        0x005e_5ef0,
        epf::set_negative_absolute(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[NO_DATA, PLAIN, ONE]),
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(48)
    .setup(float_entry)
    .run()
    .assert_same();
}

/// The container entries a leveled list gives, by case: (count, item) with item 0 none, 1 a form
/// not added, 2 a form added, 3 a scripted form added; `None` a node holding no entry, which ends
/// the walk; case 2 is an empty container.
const ENTRY_CASES: &[u32] = &[0, 1, 2, 3, 4];

fn entries(case: u32) -> &'static [Option<(u32, u32)>] {
    match case {
        0 => &[Some((2, 2)), Some((3, 3)), Some((1, 1)), Some((0, 3))],
        1 => &[Some((1, 3)), None, Some((2, 2))],
        2 => &[],
        3 => &[Some((2, 0)), Some((1, 2))],
        _ => &[Some((3, 3))],
    }
}

/// The container's fill and entry list: the case's entries as nodes at +4.
fn container_stand_ins(e: &mut Engine) {
    e.register(0x0048_1610, |e, a| {
        e.mem.zero(a[0], 0xc);
        ret(a[0])
    });
    e.register(0x0048_1680, none);
    e.register(0x0071_7e50, |_, a| ret(a[0] + 4));
    e.register(0x004b_f220, |e, _| ret(answer(e, A_CHANGES)));
    e.register(0x0048_8350, |e, a| {
        let container = a[2];
        let mut node = container + 4;
        for (k, entry) in (0u32..).zip(entries(answer(e, A_ENTRIES))) {
            if k > 0 {
                let next = e.mem.alloc(8);
                e.mem.set_u32(node + 4, next);
                node = next;
            }
            let held = match *entry {
                None => 0,
                Some((count, item)) => {
                    let en = e.mem.alloc(8);
                    e.mem.set_u32(en, count);
                    let form_at = match item {
                        0 => 0,
                        3 => {
                            let f = form(e, SCRIPTED, 0x0400_0100 + k, false);
                            let script = block(e, 0x54);
                            e.mem.set_u32(f + 0x14, script);
                            f
                        }
                        _ => form(e, PLAIN, 0x0400_0100 + k, false),
                    };
                    if form_at != 0 {
                        e.mem.set_u32(form_at + ADDED_AT, u32::from(item >= 2));
                    }
                    e.mem.set_u32(en + 4, form_at);
                    en
                }
            };
            e.mem.set_u32(node, held);
            e.mem.set_u32(node + 4, 0);
        }
        ret(0)
    });
}

#[test]
fn add_leveled_items() {
    Diff::new(entry!(
        0x005e_5f50,
        epf::add_leveled_items(u32, u32, u32, u32, u32)
    ))
    .calling(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 2]),
        Input::Of(ARGUMENTS),
        Input::Of(&[LEVELED, ONE]),
        Input::Of(&[1, 0]),
        Input::Of(ENTRY_CASES),
    ])
    .setup(|e, case| {
        world(e);
        container_stand_ins(e);
        set_answer(e, A_CHANGES, case.word(4));
        set_answer(e, A_ENTRIES, case.word(5));
        let s = subject(e);
        let target = form(e, PLAIN, 0x0400_0002, false);
        let args = arguments(e, case.word(2), target);
        let list = form(e, LEVELED_FORM, 0x0400_0003, false);
        let d = data(e, case.word(3), list, 0);
        vec![s, case.word(0), case.word(1), args, d]
    })
    .run()
    .assert_same();
}

#[test]
fn add_activate_choice() {
    Diff::new(entry!(
        0x005e_61b0,
        epf::add_activate_choice(u32, u32, u32, u32, u32)
    ))
    .scriptless()
    .inputs(&[
        Input::Of(&[2, 0]),
        Input::Of(&[2, 1]),
        Input::Of(ARGUMENTS),
        Input::Of(&[CHOICE, ONE, NO_DATA]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x005a_c1e0, |_, _| ret(1));
        set_answer(e, A_RUNS_SCRIPT, case.word(4));
        let s = subject(e);
        let menu = form(e, PLAIN, 0x0400_0004, false);
        let args = arguments(e, case.word(2), menu);
        let d = data(e, case.word(3), 0, 0);
        vec![s, case.word(0), case.word(1), args, d]
    })
    .run()
    .assert_same();
}

#[test]
fn save_type() {
    Diff::new(entry!(0x005e_6250, epf::save_type(u32)))
        .unit()
        .inputs(&[Input::Of(&[ONE, TWO, LEVELED, CHOICE, WIDE_TYPE])])
        .setup(|e, case| {
            world(e);
            vec![data(e, case.word(0), 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn create_data() {
    Diff::new(entry!(0x005e_6280, epf::create_data(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[1, 2, 3, 4, 0, 5, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_NEW_FAILS_AT, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// A `this` for the constructors and destructors: `0x6b` bytes, with a label for the activate
/// choice's destructor when `labelled`.
fn data_block(e: &mut Engine, labelled: bool) -> u32 {
    let d = block(e, DATA_SIZE);
    e.mem.set_u32(d + 4, 0);
    if labelled {
        let label = heap_block(e, 4);
        e.mem.set_cstr(label, b"abc");
        e.mem.set_u32(d + 4, label);
    }
    d
}

#[test]
fn one_value_construct() {
    Diff::new(entry!(0x005e_63f0, epf::one_value_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn base_construct() {
    Diff::new(entry!(0x005e_6420, epf::base_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn base_destruct() {
    Diff::new(entry!(0x005e_6470, epf::base_destruct(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct() {
    Diff::new(entry!(0x005e_6490, epf::destruct(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn two_value_construct() {
    Diff::new(entry!(0x005e_64b0, epf::two_value_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005e_64e0,
        epf::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let d = heap_block(e, DATA_SIZE);
        vec![d, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn leveled_list_construct() {
    Diff::new(entry!(0x005e_6510, epf::leveled_list_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![data_block(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn activate_choice_construct() {
    Diff::new(entry!(
        0x005e_6540,
        epf::activate_choice_construct(u32) -> u32
    ))
    .unit()
    .setup(|e, _| {
        world(e);
        vec![data_block(e, false)]
    })
    .run()
    .assert_same();
}

#[test]
fn activate_choice_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005e_65d0,
        epf::activate_choice_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        vec![data_block(e, case.word(1) != 0), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn activate_choice_destruct() {
    Diff::new(entry!(0x005e_6600, epf::activate_choice_destruct(u32)))
        .unit()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            vec![data_block(e, case.word(0) != 0)]
        })
        .run()
        .assert_same();
}

/// A duplicate's source of `class`. Its inputs: the allocation failing (then the store to the
/// null copy stops), the source's values.
fn duplicate(e: &mut Engine, case: &Case, class: u32) -> Vec<u32> {
    world(e);
    set_answer(e, A_NEW_FAILS_AT, case.word(0));
    vec![data(e, class, case.f32(1).to_bits(), case.f32(2).to_bits())]
}

#[test]
fn one_value_duplicate() {
    Diff::new(entry!(0x005e_6670, epf::one_value_duplicate(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
        .expect_stops(|case| case.word(0) == 1)
        .setup(|e, case| duplicate(e, case, ONE))
        .run()
        .assert_same();
}

#[test]
fn two_value_duplicate() {
    Diff::new(entry!(0x005e_67f0, epf::two_value_duplicate(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
        .expect_stops(|case| case.word(0) == 1)
        .setup(|e, case| duplicate(e, case, TWO))
        .run()
        .assert_same();
}

#[test]
fn leveled_list_duplicate() {
    Diff::new(entry!(0x005e_69d0, epf::leveled_list_duplicate(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1]), Input::F32, Input::F32])
        .expect_stops(|case| case.word(0) == 1)
        .setup(|e, case| duplicate(e, case, LEVELED))
        .run()
        .assert_same();
}

/// Labels by case: none, empty, "abc", "abd".
fn label(e: &mut Engine, case: u32) -> u32 {
    match case {
        0 => 0,
        1 => text(e, b""),
        2 => text(e, b"abc"),
        _ => text(e, b"abd"),
    }
}

#[test]
fn activate_choice_duplicate() {
    Diff::new(entry!(
        0x005e_6cd0,
        epf::activate_choice_duplicate(u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 0, 1])])
    // The copy's allocation failing stores to it; the label's, with a label, copies to null.
    .expect_stops(|case| case.word(0) == 1 || (case.word(0) == 2 && case.word(1) != 0))
    .setup(|e, case| {
        world(e);
        set_answer(e, A_NEW_FAILS_AT, case.word(0));
        let d = data(e, CHOICE, 0, 0);
        let l = label(e, case.word(1));
        e.mem.set_u32(d + 4, l);
        e.mem.set_u16(d + WORD, 0x8123);
        vec![d]
    })
    .run()
    .assert_same();
}

/// A compare's two sides. Its inputs: the other's class, the two sides' values.
fn value_compare(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let class = case.word(0);
    let mine = data(e, class, case.f32(1).to_bits(), case.f32(2).to_bits());
    let theirs = data(e, class, case.f32(3).to_bits(), case.f32(4).to_bits());
    vec![mine, theirs]
}

#[test]
fn one_value_compare() {
    Diff::new(entry!(0x005e_6700, epf::one_value_compare(u32, u32) -> bool))
        .unit()
        .inputs(&[
            Input::Of(&[ONE, TWO, PLAIN]),
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .float_sweep(32)
        .setup(value_compare)
        .run()
        .assert_same();
}

#[test]
fn two_value_compare() {
    Diff::new(entry!(0x005e_6890, epf::two_value_compare(u32, u32) -> bool))
        .unit()
        .inputs(&[
            Input::Of(&[TWO, ONE, PLAIN]),
            Input::F32,
            Input::F32,
            Input::F32,
            Input::F32,
        ])
        .float_sweep(32)
        .setup(value_compare)
        .run()
        .assert_same();
}

#[test]
fn leveled_list_compare() {
    Diff::new(entry!(
        0x005e_6a60,
        epf::leveled_list_compare(u32, u32) -> bool
    ))
    .unit()
    .inputs(&[Input::Of(&[LEVELED, ONE]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let list = form(e, LEVELED_FORM, 0x0400_0005, false);
        let mine = data(e, LEVELED, list, 0);
        let theirs = data(e, case.word(0), list + 4 * case.word(1), 0);
        vec![mine, theirs]
    })
    .run()
    .assert_same();
}

#[test]
fn activate_choice_compare() {
    Diff::new(entry!(
        0x005e_6d80,
        epf::activate_choice_compare(u32, u32) -> bool
    ))
    .unit()
    .inputs(&[
        Input::Of(&[CHOICE, ONE]),
        Input::Of(&[2, 0, 1, 3]),
        Input::Of(&[2, 0, 1, 3]),
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_DIFFERS, case.word(3));
        let mine = data(e, CHOICE, 0, 0);
        let l = label(e, case.word(1));
        e.mem.set_u32(mine + 4, l);
        e.mem.set_u16(mine + WORD, 5);
        let theirs = data(e, case.word(0), 0, 0);
        let l = label(e, case.word(2));
        e.mem.set_u32(theirs + 4, l);
        e.mem.set_u16(theirs + WORD, 5 + case.word(4) as u16);
        vec![mine, theirs]
    })
    .run()
    .assert_same();
}

#[test]
fn one_value_save() {
    Diff::new(entry!(0x005e_6760, epf::one_value_save(u32)))
        .unit()
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            vec![data(e, ONE, case.f32(0).to_bits(), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn two_value_save() {
    Diff::new(entry!(0x005e_6900, epf::two_value_save(u32)))
        .unit()
        .inputs(&[Input::F32, Input::F32, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(2) as u8);
            vec![data(e, TWO, case.f32(0).to_bits(), case.f32(1).to_bits())]
        })
        .run()
        .assert_same();
}

#[test]
fn leveled_list_save() {
    Diff::new(entry!(0x005e_6ab0, epf::leveled_list_save(u32)))
        .unit()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            let list = if case.word(0) != 0 {
                form(e, LEVELED_FORM, 0x0400_0006, false)
            } else {
                0
            };
            vec![data(e, LEVELED, list, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn activate_choice_save() {
    Diff::new(entry!(0x005e_6e50, epf::activate_choice_save(u32)))
        .unit()
        .inputs(&[
            Input::Of(&[2, 0, 1]),
            Input::Of(&[0x8123, 0, 1]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(2) as u8);
            let d = data(e, CHOICE, 0, 0);
            let l = label(e, case.word(0));
            e.mem.set_u32(d + 4, l);
            e.mem.set_u16(d + WORD, case.word(1) as u16);
            vec![d]
        })
        .run()
        .assert_same();
}

/// The file's chunk calls: the current chunk's tag (the case's), one word, one half into a place,
/// the chunk's bytes (as many as asked, or the chunk's size for 0, from `CHUNK_BYTES`).
fn chunk_stand_ins(e: &mut Engine) {
    e.register(0x0047_26b0, |e, _| ret(answer(e, A_CHUNK)));
    e.register(0x0047_27f0, |e, a| {
        e.mem.set_u32(a[1], 0x0000_1a07);
        ret(1)
    });
    e.register(0x0047_2840, |e, a| {
        e.mem.set_u16(a[1], 0x8123);
        ret(1)
    });
    e.register(0x0047_2890, |e, a| {
        let size = e.mem.u32(a[0] + FILE_CHUNK_SIZE_AT);
        let n = if a[2] == 0 { size } else { a[2].min(size) };
        for k in 0..n {
            let b = e.mem.u8(CHUNK_BYTES + k);
            e.mem.set_u8(a[1] + k, b);
        }
        ret(1)
    });
}

/// A file whose current chunk is `size` bytes, swapped when `swapped`.
fn file(e: &mut Engine, size: u32, swapped: u32) -> u32 {
    let f = block(e, 0x300);
    e.mem.set_u32(f + FILE_CHUNK_SIZE_AT, size);
    e.mem.set_u8(f + FILE_SWAPPED_AT, swapped as u8);
    f
}

/// A load's data of `class` and file. Its inputs: the chunk's size, whether the file swaps, the
/// chunk's two floats.
fn value_load(e: &mut Engine, case: &Case, class: u32) -> Vec<u32> {
    world(e);
    chunk_stand_ins(e);
    e.mem.set_u32(CHUNK_BYTES, case.f32(2).to_bits());
    e.mem.set_u32(CHUNK_BYTES + 4, case.f32(3).to_bits());
    let d = data(e, class, 0x0101_0101, 0x0202_0202);
    vec![d, file(e, case.word(0), case.word(1))]
}

#[test]
fn one_value_load() {
    Diff::new(entry!(0x005e_6790, epf::one_value_load(u32, u32) -> bool))
        .calling(&[0x0040_1080])
        .inputs(&[Input::Of(&[4, 3, 8]), Input::Flag, Input::F32, Input::F32])
        .setup(|e, case| value_load(e, case, ONE))
        .run()
        .assert_same();
}

#[test]
fn two_value_load() {
    Diff::new(entry!(0x005e_6970, epf::two_value_load(u32, u32) -> bool))
        .calling(&[0x0040_1080])
        .inputs(&[Input::Of(&[8, 4, 0xc]), Input::Flag, Input::F32, Input::F32])
        .setup(|e, case| value_load(e, case, TWO))
        .run()
        .assert_same();
}

#[test]
fn leveled_list_load() {
    Diff::new(entry!(0x005e_6b00, epf::leveled_list_load(u32, u32) -> bool))
        .calling(&[0x0040_1080])
        .inputs(&[Input::Of(&[4, 3, 8]), Input::Flag, Input::F32, Input::F32])
        .setup(|e, case| value_load(e, case, LEVELED))
        .run()
        .assert_same();
}

/// `InitItem`'s cases: no id; an id the map holds as a leveled list; one it holds as a plain form,
/// the owner with an editor id or not; one it lacks.
const INIT_CASES: &[u32] = &[0, 1, 2, 3, 4];

#[test]
fn leveled_list_init_item() {
    Diff::new(entry!(0x005e_6b70, epf::leveled_list_init_item(u32, u32)))
        .unit()
        .inputs(&[Input::Of(INIT_CASES)])
        .setup(|e, case| {
            world(e);
            form(e, LEVELED_FORM, ID_LEVELED, true);
            form(e, PLAIN, ID_PLAIN, true);
            let (id, named) = match case.word(0) {
                0 => (0, 0),
                1 => (ID_LEVELED, 0),
                2 => (ID_PLAIN, 1),
                3 => (ID_PLAIN, 0),
                _ => (ID_MISSING, 1),
            };
            set_answer(e, A_HAS_EDITOR_ID, named);
            let owner = form(e, PLAIN, 0x0000_0c01, false);
            vec![data(e, LEVELED, id, 0), owner]
        })
        .run()
        .assert_same();
}

#[test]
fn activate_choice_reset() {
    Diff::new(entry!(0x005e_6c30, epf::activate_choice_reset(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 8, 0x4008, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let d = data(e, CHOICE, 0, 0);
            e.mem.set_u32(d + SCRIPT + 8, case.word(0));
            e.mem.set_u16(d + WORD, 0x8123);
            vec![d]
        })
        .run()
        .assert_same();
}

#[test]
fn set_label() {
    Diff::new(entry!(0x005e_6c60, epf::set_label(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[2, 0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let d = data_block(e, case.word(1) != 0);
            vec![d, label(e, case.word(0))]
        })
        .run()
        .assert_same();
}

/// The activate choice's `Load` chunks.
const LOAD_CHUNKS: &[u32] = &[
    SIG_SCRO, SIG_SCRV, SIG_SLSD, SIG_SCVR, SIG_SCHR, SIG_SCDA, SIG_EPF2, SIG_EPF3, SIG_OTHER,
];

#[test]
fn activate_choice_load() {
    Diff::new(entry!(
        0x005e_6ee0,
        epf::activate_choice_load(u32, u32) -> bool
    ))
    .calling(&[0x0040_1080])
    .inputs(&[
        Input::Of(LOAD_CHUNKS),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0x14, 6, 0]),
    ])
    // The referenced object's allocation failing stores to it; the label's copies to null.
    .expect_stops(|case| {
        case.word(3) == 1 && [SIG_SCRO, SIG_SCRV, SIG_EPF2].contains(&case.word(0))
    })
    .setup(|e, case| {
        world(e);
        chunk_stand_ins(e);
        e.register(0x005e_28b0, |e, a| {
            e.mem.zero(a[0], 0x20);
            ret(a[0])
        });
        e.register(0x005e_2a20, none);
        e.register(0x0090_5820, |e, a| {
            append(e, a[0], a[1]);
            ret(0)
        });
        e.register(0x0040_37f0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        set_answer(e, A_CHUNK, case.word(0));
        set_answer(e, A_NEW_FAILS_AT, case.word(3));
        for k in 0..0x20 {
            e.mem.set_u8(CHUNK_BYTES + k, (0x61 + 3 * k) as u8);
        }
        e.mem.set_u8(CHUNK_BYTES + 5, 0);
        if case.word(2) != 0 {
            let variable = block(e, 0x20);
            e.mem.set_u32(CURRENT_VARIABLE, variable);
        }
        let d = data(e, CHOICE, 0, 0);
        vec![d, file(e, case.word(4), case.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn activate_choice_init_item() {
    Diff::new(entry!(
        0x005e_7230,
        epf::activate_choice_init_item(u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let warnings: [u32; 3] = match case.word(0) {
            0 => [3, 0, 0],
            1 => [3, 2, 0],
            _ => [0, 1, 0],
        };
        for (k, w) in (0u32..).zip(warnings) {
            e.mem.set_u32(WARNINGS + 4 * k, w);
        }
        let owner = form(e, PLAIN, 0x0000_0c02, false);
        vec![data(e, CHOICE, 0, 0), owner]
    })
    .run()
    .assert_same();
}
