//! The C++ exception-handling frame code (`engine_typed::crt::cxxframe`), each against its
//! translation, on one function's tables: three try blocks, an unwind map of six states with
//! actions, handlers by value, by reference and catch-all, two catchable types and exception
//! specifications in and out of the thrown type, records of a throw, a rethrow, a foreign, COM+,
//! breakpoint and forward-compatible exception.
//!
//! What stands in, each logging its words: `_CxxThrowException`, which returns here (the run stops
//! where the code after it stops), `malloc` (a block of the size asked for), and the routines the
//! runtime has in assembly (`__CreateFrameInfo`, `__FindAndUnlinkFrame`,
//! `__IsExceptionObjectToBeDestroyed`, `_CallCatchBlock2`, `_CallMemberFunction*`,
//! `_UnwindNestedFrames`, `_JumpToContinuation`, `_CallSETranslator`, `_GetRangeOfTrysToCheck`),
//! answering what the case set in [`CTRL`]; the unwind actions, the forward-compatible handler and
//! the thread block's `EncodePointer` (an XOR);
//! the `_inconsistency` hook and the thread's unexpected handler, which return, and its terminate
//! handler, which stops the run as the exe's `terminate` never comes back: a case that reaches
//! `terminate`, `unexpected` or `_inconsistency` stops there. Those three, `std::bad_exception`'s
//! constructor, `_CallSettingFrame`, `__TypeMatch`, `__AdjustPointer`, `IsInExceptionSpec`,
//! `_ValidateRead`, `__DestructExceptionObject` and `___FrameUnwindToState`'s `__finally` block run
//! as they are.

use super::*;
use engine_typed::crt::cxxframe;

/// The page of the tables, records and frames.
const XF: u32 = 0x0512_0000;
/// Type descriptors (`.A`, `.B`, `.C`, an empty name) and `typeid(std::bad_exception)`.
const TYPE_A: u32 = XF;
const TYPE_B: u32 = XF + 0x20;
const TYPE_C: u32 = XF + 0x40;
const TYPE_EMPTY: u32 = XF + 0x60;
const BAD_EXCEPTION_TYPE: u32 = 0x011c_1c8c;
/// Catchable types (properties, type, `PMD` of three words, size, copy constructor): the thrown
/// object's two, then the ones the catch-object tests use.
const CATCH_A: u32 = XF + 0x100;
const CATCH_B: u32 = XF + 0x120;
const C_VB: u32 = XF + 0x140;
const C_SIMPLE4: u32 = XF + 0x160;
const C_SIMPLE8: u32 = XF + 0x180;
const C_COPY: u32 = XF + 0x1a0;
const C_COPY_VB: u32 = XF + 0x1c0;
/// The thrown object's catchable array and its throw information (attributes, destructor,
/// forward-compatible handler, array), and one naming a forward-compatible handler.
const CATCHABLES: u32 = XF + 0x1e0;
const THROW_INFO: u32 = XF + 0x1f0;
const THROW_INFO_FWD: u32 = XF + 0x200;
/// Exception records.
const REC_THROW: u32 = XF + 0x240;
const REC_RETHROW: u32 = XF + 0x280;
const REC_FOREIGN: u32 = XF + 0x2c0;
const REC_COMPLUS: u32 = XF + 0x300;
const REC_BREAK: u32 = XF + 0x340;
const REC_FWD: u32 = XF + 0x380;
const REC_UNWIND: u32 = XF + 0x3c0;
const REC_NULL_OBJECT: u32 = XF + 0x400;
const REC_FWD_NONE: u32 = XF + 0x440;
const REC_CONSOLIDATE: u32 = XF + 0x480;
/// The thrown object (its first word a pointer into itself, its second its virtual base table) and
/// that table.
const OBJECT: u32 = XF + 0x500;
const VBTABLE: u32 = XF + 0x540;
/// Handlers (adjectives, type, displacement, address).
const H_A: u32 = XF + 0x600;
const H_B: u32 = XF + 0x610;
const H_ALL: u32 = XF + 0x620;
const H_ALL_40: u32 = XF + 0x630;
const HB_NOTYPE: u32 = XF + 0x640;
const HB_EMPTY: u32 = XF + 0x650;
const HB_NODISP: u32 = XF + 0x660;
const HB_NODE: u32 = XF + 0x670;
const HB_REF: u32 = XF + 0x680;
/// The try map: `{0, 1, 2}` with `[H_B, H_ALL]`, `{0, 3, 4}` with `[H_ALL]`, `{2, 2, 3}` with
/// `[H_ALL_40]`.
const TRY_MAP: u32 = XF + 0x700;
/// The function information.
const INFO: u32 = XF + 0x780;
/// The registration node, a marker node, and the context and dispatcher context words.
const NODE: u32 = XF + 0x800;
const MARKER: u32 = XF + 0x880;
const CONTEXT: u32 = XF + 0x8c0;
const DISPATCHER: u32 = XF + 0x8d0;
/// Exception specifications: in the thrown type, out of it, out of it naming `std::bad_exception`.
const SPEC_IN: u32 = XF + 0x900;
const SPEC_OUT: u32 = XF + 0x940;
const SPEC_BAD: u32 = XF + 0x980;
/// The exception pointers, a frame for the blocks entered with `EBP`, its kept stack.
const POINTERS: u32 = XF + 0xa00;
const EBP: u32 = XF + 0x1100;
const KEPT_ESP: u32 = XF + 0x1040;
/// What the stand-ins answer: the range of try blocks (start, end), `_CallCatchBlock2`'s
/// continuation, `__IsExceptionObjectToBeDestroyed`'s and the translator's answers.
const CTRL: u32 = XF + 0xf00;
/// The unwind map (far from the rest, so a negative state's entry reads zeros).
const UNWIND_MAP: u32 = XF + 0x2800;

/// Stand-ins called through pointers: an unwind action, a catch block, a destructor, a copy
/// constructor, the forward-compatible handler, a translator, `__DestructExceptionObject` through
/// its pointer, the thread block's `EncodePointer`, the thread's terminate and unexpected handlers
/// and the `_inconsistency` hook.
const ACTION: u32 = 0x0e43_0000;
const CATCH_FN: u32 = 0x0e43_0010;
const DTOR_FN: u32 = 0x0e43_0020;
const COPY_FN: u32 = 0x0e43_0030;
const FORWARD_FN: u32 = 0x0e43_0040;
const TRANSLATOR: u32 = 0x0e43_0050;
const DESTROY_FN: u32 = 0x0e43_0060;
const ENCODE: u32 = 0x0e43_0070;
const TERMINATE_HANDLER: u32 = 0x0e43_0080;
const UNEXPECTED_HANDLER: u32 = 0x0e43_0090;
const INCONSISTENCY_HOOK: u32 = 0x0e43_00a0;
const KEY: u32 = 0x3c3c_c3c3;

/// The codes and magic numbers.
const CXX: u32 = 0xe06d_7363;
const MAGIC_1: u32 = 0x1993_0520;
const MAGIC_2: u32 = 0x1993_0521;
const MAGIC_3: u32 = 0x1993_0522;

/// A stand-in at `$addr` logging its word count and words under `$tag`, answering `$answer`.
macro_rules! stand_in {
    ($e:ident, $addr:expr, $tag:expr, |$m:ident, $a:ident| $answer:expr) => {
        $e.register($addr, |$m, $a| {
            log($m, $tag, $a.len() as u32);
            for w in $a {
                log($m, $tag, *w);
            }
            ret($answer)
        })
    };
}

/// The stand-ins, each answering what [`CTRL`] or its words say; the terminate handler stops the
/// run.
fn stand_ins(e: &mut Engine) {
    e.register(TERMINATE_HANDLER, |e, _| {
        log(e, 0x14b4, 0);
        panic!("the terminate handler stopped");
    });
    stand_in!(e, UNEXPECTED_HANDLER, 0x14ed, |_e, _a| 0);
    stand_in!(e, INCONSISTENCY_HOOK, 0x1500, |_e, _a| 0);
    stand_in!(e, 0x00ec_7894, 0x7894, |_e, _a| 0);
    stand_in!(e, 0x00ec_d1c7, 0xd1c7, |e, a| e.mem.alloc(a[0]));
    stand_in!(e, 0x00ec_3f87, 0x3f87, |_e, a| a[0]);
    stand_in!(e, 0x00ec_3fda, 0x3fda, |_e, _a| 0);
    stand_in!(e, 0x00ec_3fb3, 0x3fb3, |e, _a| e.mem.u32(CTRL + 0xc));
    stand_in!(e, 0x00ec_402c, 0x402c, |e, _a| e.mem.u32(CTRL + 8));
    stand_in!(e, 0x00ec_3cd8, 0x3cd8, |_e, _a| 0);
    stand_in!(e, 0x00ec_3cdf, 0x3cdf, |_e, _a| 0);
    stand_in!(e, 0x00ec_3ca6, 0x3ca6, |_e, _a| 0);
    stand_in!(e, 0x00ec_3d9c, 0x3d9c, |e, _a| e.mem.u32(CTRL + 0x10));
    stand_in!(e, 0x00ec_3f12, 0x3f12, |e, a| {
        let start = e.mem.u32(CTRL);
        e.mem.set_u32(a[3], start);
        e.mem.set_u32(a[4], e.mem.u32(CTRL + 4));
        TRY_MAP + 0x14 * start
    });
    stand_in!(e, ACTION, 0x0e00, |_e, a| a[0]);
    stand_in!(e, CATCH_FN, 0x0e01, |_e, _a| 0);
    stand_in!(e, DTOR_FN, 0x0e02, |_e, _a| 0);
    stand_in!(e, COPY_FN, 0x0e03, |_e, _a| 0);
    stand_in!(e, FORWARD_FN, 0x0e04, |_e, _a| 0x77);
    stand_in!(e, TRANSLATOR, 0x0e05, |_e, _a| 0);
    stand_in!(e, DESTROY_FN, 0x0e06, |_e, _a| 0);
    stand_in!(e, ENCODE, 0x0e07, |_e, a| a[0] ^ KEY);
}

/// A type descriptor named `name` (after the vtable and spare words, the decorated name).
fn type_descriptor(e: &mut Engine, at: u32, name: &[u8]) {
    e.mem.write(at + 8, name);
    e.mem.set_u8(at + 8 + name.len() as u32, 0);
}

/// A catchable type.
fn catchable(
    e: &mut Engine,
    at: u32,
    properties: u32,
    ty: u32,
    pmd: [u32; 3],
    size: u32,
    copy: u32,
) {
    for (i, w) in (0u32..).zip([properties, ty, pmd[0], pmd[1], pmd[2], size, copy]) {
        e.mem.set_u32(at + 4 * i, w);
    }
}

/// A record: code, flags, parameters, magic, object, throw information.
fn record(e: &mut Engine, at: u32, code: u32, flags: u32, magic: u32, object: u32, info: u32) {
    e.mem.set_u32(at, code);
    e.mem.set_u32(at + 4, flags);
    e.mem.set_u32(at + 0x10, 3);
    e.mem.set_u32(at + 0x14, magic);
    e.mem.set_u32(at + 0x18, object);
    e.mem.set_u32(at + 0x1c, info);
}

/// Words from `at` on.
fn put(e: &mut Engine, at: u32, words: &[u32]) {
    for (i, w) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * i, *w);
    }
}

/// The family's world, the tables and the stand-ins; the function information with `magic`, `tries`
/// try blocks and the specification `spec`; the node in state `state`; `GetRangeOfTrysToCheck`
/// giving all of them.
fn frame_world(e: &mut Engine, magic: u32, tries: u32, spec: u32, state: u32) {
    world(e);
    e.map(XF, 0x3000);
    stand_ins(e);
    e.mem.set_u32(PTD + 0x1f8, ENCODE);
    e.mem.set_u32(PTD + 0x78, TERMINATE_HANDLER);
    e.mem.set_u32(PTD + 0x7c, UNEXPECTED_HANDLER);
    e.mem.set_u32(0x0126_fe10, INCONSISTENCY_HOOK);
    for (at, name) in [
        (TYPE_A, &b".A"[..]),
        (TYPE_B, &b".B"[..]),
        (TYPE_C, &b".C"[..]),
        (TYPE_EMPTY, &b""[..]),
        (BAD_EXCEPTION_TYPE, &b".?AVbad_exception@std@@"[..]),
    ] {
        type_descriptor(e, at, name);
    }
    catchable(e, CATCH_A, 0, TYPE_A, [0, u32::MAX, 0], 8, 0);
    catchable(e, CATCH_B, 0, TYPE_B, [4, u32::MAX, 0], 8, 0);
    catchable(e, C_VB, 0, TYPE_A, [0, 4, 4], 8, 0);
    catchable(e, C_SIMPLE4, 1, TYPE_A, [8, u32::MAX, 0], 4, 0);
    catchable(e, C_SIMPLE8, 1, TYPE_A, [0, u32::MAX, 0], 8, 0);
    catchable(e, C_COPY, 0, TYPE_A, [0, u32::MAX, 0], 8, COPY_FN);
    catchable(e, C_COPY_VB, 4, TYPE_A, [0, u32::MAX, 0], 8, COPY_FN);
    put(e, CATCHABLES, &[2, CATCH_A, CATCH_B]);
    put(e, THROW_INFO, &[0, DTOR_FN, 0, CATCHABLES]);
    put(e, THROW_INFO_FWD, &[0, 0, FORWARD_FN, CATCHABLES]);
    record(e, REC_THROW, CXX, 0, MAGIC_1, OBJECT, THROW_INFO);
    record(e, REC_RETHROW, CXX, 0, MAGIC_2, 0, 0);
    record(e, REC_FOREIGN, 0xc000_0005, 0, 0, 0, 0);
    record(e, REC_COMPLUS, 0xe043_4f4d, 0, 0, 0, 0);
    record(e, REC_BREAK, 0x8000_0003, 0, 0, 0, 0);
    record(e, REC_FWD, CXX, 0, 0x1993_0523, OBJECT, THROW_INFO_FWD);
    record(e, REC_UNWIND, CXX, 2, MAGIC_1, OBJECT, THROW_INFO);
    record(e, REC_NULL_OBJECT, CXX, 0, MAGIC_3, 0, THROW_INFO);
    record(e, REC_FWD_NONE, CXX, 0, 0x1993_0523, OBJECT, THROW_INFO);
    record(e, REC_CONSOLIDATE, 0x8000_0026, 0, 0, 0, 0);
    put(e, OBJECT, &[OBJECT + 0x10, VBTABLE, 0x1111, 0x2222, 0x3333]);
    put(e, VBTABLE, &[0, 8]);
    for (at, adjectives, ty, displacement) in [
        (H_A, 0, TYPE_A, 0x10),
        (H_B, 0, TYPE_B, 0x10),
        (H_ALL, 0, 0, 0),
        (H_ALL_40, 0x40, TYPE_EMPTY, 0),
        (HB_NOTYPE, 0, 0, 0x10),
        (HB_EMPTY, 0, TYPE_EMPTY, 0x10),
        (HB_NODISP, 0, TYPE_A, 0),
        (HB_NODE, 0x8000_0000, TYPE_A, 0),
        (HB_REF, 8, TYPE_A, 0x10),
    ] {
        put(e, at, &[adjectives, ty, displacement, CATCH_FN]);
    }
    put(
        e,
        TRY_MAP,
        &[0, 1, 2, 2, H_B, 0, 3, 4, 1, H_ALL, 2, 2, 3, 1, H_ALL_40],
    );
    for (state, to, action) in [
        (0u32, u32::MAX, ACTION),
        (1, 0, 0),
        (2, 1, ACTION),
        (3, 2, ACTION),
        (4, 3, 0),
        (5, 4, 0),
    ] {
        put(e, UNWIND_MAP + 8 * state, &[to, action]);
    }
    put(
        e,
        INFO,
        &[magic, 6, UNWIND_MAP, tries, TRY_MAP, 0, 0, spec, 0],
    );
    put(e, NODE - 4, &[0xabcd, 0, 0, state]);
    put(e, SPEC_IN, &[1, SPEC_IN + 0x10, 0, 0, 0, TYPE_A, 0, 0]);
    put(e, SPEC_OUT, &[1, SPEC_OUT + 0x10, 0, 0, 0, TYPE_C, 0, 0]);
    put(
        e,
        SPEC_BAD,
        &[
            2,
            SPEC_BAD + 0x10,
            0,
            0,
            0,
            TYPE_C,
            0,
            0,
            0,
            BAD_EXCEPTION_TYPE,
            0,
            0,
        ],
    );
    put(e, POINTERS, &[REC_THROW, CONTEXT]);
    put(e, CTRL, &[0, tries, 0x4321, 1, 0]);
    put(e, PTD + 0x88, &[0x0bad_0088, 0x0bad_008c]);
    e.mem.write(0x010f_20b0, b"bad exception\0");
}

/// `__ArrayUnwind`: the destructor on each element made, back to front, for each count and size.
#[test]
fn array_unwind() {
    Diff::new(entry!(
        0x00ec_5f70,
        cxxframe::array_unwind(u32, u32, i32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 4, 0xc]), Input::Of(&[0, 1, 3, 0xffff_ffff])])
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        vec![OBJECT + 0x40, case.word(0), case.word(1), DTOR_FN]
    })
    .run()
    .assert_same();
}

/// `__ArrayUnwind`'s filter: a C++ exception (`terminate`: the run stops) or another (0 kept and
/// answered).
#[test]
fn array_unwind_filter() {
    Diff::new(entry!(0x00ec_5f93, cxxframe::array_unwind_filter(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[REC_FOREIGN, REC_THROW])])
        .expect_stops(|case| case.word(0) == REC_THROW)
        .setup(|e, case| {
            frame_world(e, MAGIC_1, 3, 0, 1);
            put(e, POINTERS, &[case.word(0), CONTEXT]);
            e.mem.set_u32(EBP - 0x14, POINTERS);
            vec![EBP]
        })
        .run()
        .assert_same();
}

/// `___FrameUnwindFilter`: COM+ with `_ProcessingThrow` above 0, at 0 or negative; C++ (cleared,
/// then `terminate`: the run stops); another.
#[test]
fn frame_unwind_filter() {
    Diff::new(entry!(0x00ec_e381, cxxframe::frame_unwind_filter(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[REC_COMPLUS, REC_THROW, REC_FOREIGN]),
            Input::Of(&[2, 0, 0xffff_ffff]),
        ])
        .expect_stops(|case| case.word(0) == REC_THROW)
        .setup(|e, case| {
            frame_world(e, MAGIC_1, 3, 0, 1);
            put(e, POINTERS, &[case.word(0), CONTEXT]);
            e.mem.set_u32(PTD + 0x90, case.word(1));
            vec![POINTERS]
        })
        .run()
        .assert_same();
}

/// `___FrameUnwindToState`'s ways, as `(the node's state word, the highest state, the target)`:
/// down the map with and without actions to -1 and to a state; already there; a byte state of -1;
/// a negative byte state and a state past the highest (`_inconsistency`, which ends in `terminate`:
/// the run stops); a whole-word state (highest above 0x80).
const UNWINDS: &[(u32, u32, u32)] = &[
    (3, 6, 0xffff_ffff),
    (3, 6, 1),
    (2, 6, 2),
    (0x1234_56ff, 6, 0xffff_ffff),
    (0x81, 6, 0xffff_ffff),
    (5, 0x90, 0),
    (7, 6, 0),
    (0x0000_0105, 6, 0xffff_ffff),
];

#[test]
fn frame_unwind_to_state() {
    Diff::new(entry!(
        0x00ec_e3ca,
        cxxframe::frame_unwind_to_state(u32, u32, u32, i32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Of(&[0, 3])])
    .expect_stops(|case| matches!(case.word(0), 4 | 6))
    .setup(|e, case| {
        let (state, max, target) = UNWINDS[case.word(0) as usize];
        frame_world(e, MAGIC_1, 3, 0, state);
        e.mem.set_u32(INFO + 4, max);
        e.mem.set_u32(PTD + 0x90, case.word(1));
        vec![NODE, DISPATCHER, INFO, target]
    })
    .run()
    .assert_same();
}

/// The unexpected call: `_inconsistency` with a current specification (it ends in `terminate`) or
/// `unexpected` (its handler, then `terminate`): the run stops.
#[test]
fn call_unexpected() {
    Diff::new(entry!(0x00ec_e5fc, cxxframe::call_unexpected(u32)))
        .common()
        .inputs(&[Input::Of(&[SPEC_IN]), Input::Of(&[0, SPEC_OUT])])
        .expect_stops(|_| true)
        .setup(|e, case| {
            frame_world(e, MAGIC_1, 3, 0, 1);
            e.mem.set_u32(PTD + 0x94, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Its `catch(...)` block: the specification kept and the rethrow, which returns here: the run
/// stops.
#[test]
fn call_unexpected_catch() {
    Diff::new(entry!(0x00ec_e62d, cxxframe::call_unexpected_catch(u32)))
        .common()
        .inputs(&[Input::Of(&[SPEC_IN, 0])])
        .expect_stops(|_| true)
        .setup(|e, case| {
            frame_world(e, MAGIC_1, 3, 0, 1);
            e.mem.set_u32(EBP + 8, case.word(0));
            vec![EBP]
        })
        .run()
        .assert_same();
}

/// `CallCatchBlock`: a throw, a rethrow and a foreign record, a continuation or none, the object to
/// be destroyed or not.
#[test]
fn call_catch_block() {
    Diff::new(entry!(
        0x00ec_e645,
        cxxframe::call_catch_block(u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[REC_THROW, REC_RETHROW, REC_FOREIGN]),
        Input::Of(&[0x4321, 0]),
        Input::Flag,
    ])
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        e.mem.set_u32(CTRL + 8, case.word(1));
        e.mem.set_u32(CTRL + 0xc, case.word(2));
        vec![CATCH_FN, case.word(0), NODE, CONTEXT, INFO, 2, 0x100]
    })
    .run()
    .assert_same();
}

/// `CallCatchBlock`'s `__except` block after a rethrow, for node states in a try block's catch range
/// (to the state after the try block's high one), outside every one, and a whole-word state; a
/// throw or a foreign record (the continuation is 0, so nothing is destroyed).
#[test]
fn call_catch_block_rethrown() {
    Diff::new(entry!(0x00ec_e6de, cxxframe::call_catch_block_rethrown(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[2, 4, 0, 1, 3]),
            Input::Of(&[REC_THROW, REC_FOREIGN]),
            Input::Of(&[6, 0x90]),
        ])
        .setup(|e, case| {
            frame_world(e, MAGIC_1, 3, 0, case.word(0));
            e.mem.set_u32(INFO + 4, case.word(2));
            e.mem.set_u32(PTD + 0x20c, 1);
            put(
                e,
                EBP - 0x34,
                &[
                    0,
                    0x0bad_0030,
                    0x0bad_002c,
                    0x0e44_0000,
                    0x1234,
                    0,
                    0x7777,
                    KEPT_ESP,
                    2,
                ],
            );
            put(e, EBP + 8, &[case.word(1), NODE, 1, INFO]);
            vec![EBP]
        })
        .run()
        .assert_same();
}

/// `CallCatchBlock`'s `__finally` body: a throw (its object destroyed or not), a rethrow and a
/// foreign record; the destroyed flag, the continuation, the abnormal-termination flag.
#[test]
fn call_catch_block_finally() {
    Diff::new(entry!(
        0x00ec_e76b,
        cxxframe::call_catch_block_finally(u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[REC_THROW, REC_RETHROW, REC_FOREIGN, REC_NULL_OBJECT]),
        Input::Flag,
        Input::Of(&[0x4321, 0]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        e.mem.set_u32(CTRL + 0xc, case.word(3));
        vec![
            NODE,
            case.word(0),
            0x5555,
            0x0e44_0000,
            0x0bad_1088,
            0x0bad_108c,
            case.word(1),
            case.word(2),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

/// The catch-object cases, as `(handler, catchable type, record, node)`: no type, an empty name, no
/// displacement, the node itself, by reference, a simple type of 4 bytes (a pointer, adjusted, or
/// null) and of 8, a class without a copy constructor (with a virtual base) and with one (and a
/// virtual base), a null thrown object and a null node (`_ValidateRead` fails: `_inconsistency`,
/// which ends in `terminate`, so the run stops).
const CATCH_OBJECTS: &[(u32, u32, u32, u32)] = &[
    (HB_NOTYPE, CATCH_A, REC_THROW, NODE),
    (HB_EMPTY, CATCH_A, REC_THROW, NODE),
    (HB_NODISP, CATCH_A, REC_THROW, NODE),
    (HB_NODE, CATCH_A, REC_THROW, NODE),
    (HB_REF, CATCH_B, REC_THROW, NODE),
    (H_A, C_SIMPLE4, REC_THROW, NODE),
    (H_A, C_SIMPLE8, REC_THROW, NODE),
    (H_A, CATCH_B, REC_THROW, NODE),
    (H_A, C_VB, REC_THROW, NODE),
    (H_A, C_COPY, REC_THROW, NODE),
    (H_A, C_COPY_VB, REC_THROW, NODE),
    (H_A, CATCH_A, REC_NULL_OBJECT, NODE),
    (HB_NODE, CATCH_A, REC_THROW, 0),
    (H_A, C_SIMPLE4, REC_FWD, NODE),
];

/// The catch-object case `i`'s words; case 13 has a null pointer as the thrown object's first word.
fn catch_object_words(e: &mut Engine, i: u32) -> Vec<u32> {
    let (handler, catchable, record, node) = CATCH_OBJECTS[i as usize];
    if i == 13 {
        e.mem.set_u32(OBJECT, 0);
    }
    vec![record, node, handler, catchable]
}

#[test]
fn build_catch_object_helper() {
    Diff::new(entry!(
        0x00ec_e7e1,
        cxxframe::build_catch_object_helper(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .expect_stops(|case| matches!(case.word(0), 11 | 12))
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        catch_object_words(e, case.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn build_catch_object() {
    Diff::new(entry!(
        0x00ec_e960,
        cxxframe::build_catch_object(u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .expect_stops(|case| matches!(case.word(0), 11 | 12))
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        catch_object_words(e, case.word(0))
    })
    .run()
    .assert_same();
}

/// `CatchIt`: with a catchable type (the object built) or none, a marker node or none, the first
/// and second try blocks, a continuation or none.
#[test]
fn catch_it() {
    Diff::new(entry!(
        0x00ec_e9f2,
        cxxframe::catch_it(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[CATCH_B, 0]),
        Input::Of(&[0, MARKER]),
        Input::Of(&[TRY_MAP, TRY_MAP + 0x14]),
        Input::Of(&[0x4321, 0]),
    ])
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 3);
        e.mem.set_u32(CTRL + 8, case.word(3));
        vec![
            NODE,
            H_B,
            case.word(2),
            REC_THROW,
            CONTEXT,
            DISPATCHER,
            INFO,
            case.word(0),
            2,
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

/// `FindHandlerForForeignException`: a breakpoint (left alone), a foreign and a COM+ record; no
/// translator, the encoded null, one answering or not; with try blocks or none (where the
/// translator does not take it, `_inconsistency`, which ends in `terminate`: the run stops); states
/// in each try block or none; the ranges `_GetRangeOfTrysToCheck` gives (all, one, none).
#[test]
fn find_handler_for_foreign_exception() {
    Diff::new(entry!(
        0x00ec_ea60,
        cxxframe::find_handler_for_foreign_exception(u32, u32, u32, u32, u32, i32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[REC_FOREIGN, REC_BREAK, REC_COMPLUS]),
        Input::Of(&[0, KEY, TRANSLATOR]),
        Input::Flag,
        Input::Of(&[3, 0]),
        Input::Of(&[1, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, MARKER]),
    ])
    .max_cases(400)
    .expect_stops(|case| {
        let translated =
            case.word(1) == TRANSLATOR && case.word(0) != REC_COMPLUS && case.word(2) != 0;
        case.word(0) != REC_BREAK && case.word(3) == 0 && !translated
    })
    .setup(|e, case| {
        frame_world(e, MAGIC_1, case.word(3), 0, 1);
        e.mem.set_u32(PTD + 0x80, case.word(1));
        e.mem.set_u32(CTRL + 0x10, case.word(2));
        let (start, end) = [(0, 3), (2, 3), (1, 1)][case.word(5) as usize];
        put(e, CTRL, &[start, end]);
        vec![
            case.word(0),
            NODE,
            CONTEXT,
            DISPATCHER,
            INFO,
            case.word(4),
            2,
            case.word(6),
        ]
    })
    .run()
    .assert_same();
}

/// One `FindHandler` scenario: the record, the thread's current exception and specification, the
/// node's state, the try blocks, the magic number and the function's specification, recursive,
/// and whether the run stops (a `std::bad_exception` thrown, the unexpected call, `terminate` or
/// `_inconsistency`, which ends in `terminate`).
struct Search {
    record: u32,
    current: u32,
    current_spec: u32,
    state: u32,
    tries: u32,
    magic: u32,
    spec: u32,
    recursive: u32,
    stops: bool,
}

const fn search(record: u32, current: u32, current_spec: u32, state: u32, tries: u32) -> Search {
    Search {
        record,
        current,
        current_spec,
        state,
        tries,
        magic: MAGIC_1,
        spec: 0,
        recursive: 0,
        stops: false,
    }
}

/// The scenarios: a throw caught by both matching try blocks, recursive too; no try block holding
/// the state, with a specification the exception is in or not (the unexpected call); a rethrow with
/// no current exception, with one (in the current specification, out of it naming
/// `std::bad_exception` or not: `terminate`), with a current one that is a rethrow too
/// (`_inconsistency`); a foreign exception (recursive: `terminate`); no try blocks with a
/// specification left over (`_inconsistency`); a state past the highest (`_inconsistency`); a magic
/// number's recursive bit as a byte; a state below -1 (`_inconsistency`).
const SEARCHES: &[Search] = &[
    search(REC_THROW, 0, 0, 1, 3),
    Search {
        recursive: 1,
        ..search(REC_THROW, 0, 0, 1, 3)
    },
    search(REC_THROW, 0, 0, 5, 3),
    Search {
        magic: MAGIC_2,
        spec: SPEC_IN,
        ..search(REC_THROW, 0, 0, 5, 3)
    },
    Search {
        magic: MAGIC_2,
        spec: SPEC_OUT,
        stops: true,
        ..search(REC_THROW, 0, 0, 5, 3)
    },
    search(REC_RETHROW, 0, 0, 1, 3),
    search(REC_RETHROW, REC_THROW, 0, 1, 3),
    search(REC_RETHROW, REC_THROW, SPEC_IN, 2, 3),
    Search {
        stops: true,
        ..search(REC_RETHROW, REC_THROW, SPEC_BAD, 1, 3)
    },
    Search {
        stops: true,
        ..search(REC_RETHROW, REC_THROW, SPEC_OUT, 1, 3)
    },
    Search {
        stops: true,
        ..search(REC_RETHROW, REC_RETHROW, 0, 1, 0)
    },
    search(REC_FOREIGN, 0, 0, 1, 3),
    Search {
        recursive: 1,
        stops: true,
        ..search(REC_FOREIGN, 0, 0, 1, 3)
    },
    Search {
        stops: true,
        ..search(REC_FOREIGN, 0, SPEC_IN, 1, 0)
    },
    Search {
        stops: true,
        ..search(REC_THROW, 0, 0, 7, 3)
    },
    Search {
        recursive: 0x100,
        ..search(REC_THROW, 0, 0, 2, 3)
    },
    Search {
        stops: true,
        ..search(REC_THROW, 0, 0, 0xffff_fffe, 3)
    },
];

#[test]
fn find_handler() {
    Diff::new(entry!(
        0x00ec_eb54,
        cxxframe::find_handler(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        Input::Of(&[0, MARKER]),
    ])
    .expect_stops(|case| SEARCHES[case.word(0) as usize].stops)
    .setup(|e, case| {
        let s = &SEARCHES[case.word(0) as usize];
        frame_world(e, s.magic, s.tries, s.spec, s.state);
        e.mem.set_u32(INFO + 4, 6);
        e.mem.set_u32(PTD + 0x88, s.current);
        e.mem.set_u32(PTD + 0x8c, CONTEXT + 4);
        e.mem.set_u32(PTD + 0x94, s.current_spec);
        vec![
            s.record,
            NODE,
            CONTEXT,
            DISPATCHER,
            INFO,
            s.recursive,
            2,
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

/// `___InternalCxxFrameHandler`'s ways, as `(record, rethrowing, magic, flags, states, tries, spec,
/// nesting)`: synchronous-only with a foreign exception (at once 1) or rethrowing, or
/// `STATUS_UNWIND_CONSOLIDATE`, or a C++ exception, or a magic below 0x19930522 (the search);
/// unwinding at nesting 0 and deeper, with no states; no try blocks (an old magic, no
/// specification, a specification: the search); a forward-compatible handler, a newer magic
/// without one; a plain search. A foreign exception reaching the search recursively (1, 4, 5, and
/// 13's, whose magic is not a throw's) calls `terminate` there: the run stops.
const HANDLERS: &[[u32; 8]] = &[
    [REC_FOREIGN, 0, MAGIC_3, 1, 6, 3, 0, 0],
    [REC_FOREIGN, 1, MAGIC_3, 1, 6, 3, 0, 0],
    [REC_CONSOLIDATE, 0, MAGIC_3, 1, 6, 0, 0, 0],
    [REC_THROW, 0, MAGIC_3, 1, 6, 3, 0, 0],
    [REC_FOREIGN, 0, MAGIC_2, 1, 6, 3, 0, 0],
    [REC_FOREIGN, 0, MAGIC_3, 0, 6, 3, 0, 0],
    [REC_UNWIND, 0, MAGIC_1, 0, 6, 3, 0, 0],
    [REC_UNWIND, 0, MAGIC_1, 0, 6, 3, 0, 1],
    [REC_UNWIND, 0, MAGIC_1, 0, 0, 3, 0, 0],
    [REC_THROW, 0, MAGIC_1, 0, 6, 0, SPEC_IN, 0],
    [REC_THROW, 0, MAGIC_2, 0, 6, 0, 0, 0],
    [REC_THROW, 0, MAGIC_2, 0, 6, 0, SPEC_IN, 0],
    [REC_FWD, 0, MAGIC_3, 0, 6, 3, 0, 0],
    [REC_FWD_NONE, 0, MAGIC_3, 0, 6, 3, 0, 0],
    [REC_THROW, 0, MAGIC_3 | 0xe000_0000, 0, 6, 3, 0, 0],
];

#[test]
fn internal_cxx_frame_handler() {
    Diff::new(entry!(
        0x00ec_eeb8,
        cxxframe::internal_cxx_frame_handler(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
        Input::Of(&[0, 0x101]),
    ])
    .expect_stops(|case| matches!(case.word(0), 1 | 4 | 5 | 13) && case.word(1) & 0xff != 0)
    .setup(|e, case| {
        let [record, rethrow, magic, flags, states, tries, spec, nesting] =
            HANDLERS[case.word(0) as usize];
        frame_world(e, magic, tries, spec, 1);
        e.mem.set_u32(INFO + 4, states);
        e.mem.set_u32(INFO + 0x20, flags);
        e.mem.set_u32(PTD + 0x20c, rethrow);
        vec![
            record,
            NODE,
            CONTEXT,
            DISPATCHER,
            INFO,
            nesting,
            MARKER,
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

/// `_CallDestructExceptionObject`: a C++ record or another; the pointer null, in a read-only
/// section or a writable one.
#[test]
fn call_destruct_exception_object() {
    Diff::new(entry!(
        0x00ed_f49f,
        cxxframe::call_destruct_exception_object(u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[REC_THROW, REC_FOREIGN]),
        Input::Of(&[DESTROY_FN, 0]),
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .setup(|e, case| {
        frame_world(e, MAGIC_1, 3, 0, 1);
        image(e, case.word(2));
        e.mem.set_u32(0x010f_20a0, case.word(1));
        vec![case.word(0), case.word(3)]
    })
    .run()
    .assert_same();
}
