//! The structured-exception machinery of the translation's `units/crt/seh.rs`
//! (`engine_typed::crt::seh`, batch core-011), each against its translation.
//!
//! What stands in, besides the family's [`world`], each logging its words: `__security_check_cookie`,
//! the `RtlUnwind` thunk, `VirtualQuery`, `_CxxThrowException`, `malloc` (no memory), the
//! funclets the scope tables name (two `__finally` blocks, three filters answering -1, 0 and 1, an
//! `__except` block, a catch funclet), `__DestructExceptionObject` and the thread's terminate
//! handler, which stops the run as the exe's `terminate` never comes back. The rest runs: the
//! crt family's natives (`__alloca_probe`, `_ValidateImageBase`, `_FindPESection`,
//! `_IsNonwritableInCurrentImage` on [`image`], `__exit` and `doexit` with the exit done, `_getptd`)
//! and the translations these blocks reach (`terminate`, `_c_exit`, `__non_rtti_object`'s
//! constructor, `_CallDestructExceptionObject`).

use super::*;
use engine_typed::crt::seh;

/// This file's pages: the frames the frame helpers build and take down, the scope tables, nodes,
/// buffers and records of the unwinds and handlers, the `__except` blocks' frame, a registration
/// node below the thread's stack, and a page that holds no image.
const OWN: u32 = 0x0520_0000;
/// `ESP` at a prolog's entry (its return address, then its words), and the frame an epilog takes
/// down.
const ESP0: u32 = OWN + 0x600;
const EPILOG_EBP: u32 = OWN + 0x1400;
/// `__except_handler4`'s scope table and registration node (the frame is the node + 0x10), a
/// second cookie word, the node `__local_unwind4` links (as its handler reads it) and a `jmp_buf`.
const TABLE4: u32 = OWN + 0x800;
const NODE4: u32 = OWN + 0x900;
const COOKIE2: u32 = OWN + 0x980;
const UNWIND4_NODE: u32 = OWN + 0xa00;
const BUFFER: u32 = OWN + 0xa80;
/// `__except_handler3`'s scope table and node, and the node `__local_unwind2` links.
const TABLE3: u32 = OWN + 0xb00;
const NODE3: u32 = OWN + 0xc00;
const UNWIND2_NODE: u32 = OWN + 0xc80;
/// An exception record, its context and the dispatcher context.
const RECORD: u32 = OWN + 0xd00;
const CONTEXT: u32 = OWN + 0xd40;
const DISPATCHER: u32 = OWN + 0xd80;
/// An `EXCEPTION_POINTERS` and the node `_CallSettingFrame@12` is given.
const POINTERS: u32 = OWN + 0xe00;
const CATCH_NODE: u32 = OWN + 0xe80;
/// The frame of a guarded function whose `__except` block runs.
const BLOCK_EBP: u32 = OWN + 0x1c00;
/// A registration node off the thread's stack, below it (the stack for locals is a heap block,
/// above this file's pages).
const VNODE: u32 = OWN + 0x2800;
/// Memory that holds no image (no `MZ`).
const NO_IMAGE: u32 = OWN + 0x3800;
/// The node whose scope table the first of the moving stand-ins to run moves ([`moving_stand_in`];
/// 0 for none), and how far: the node's `+8` XOR this, so an encoded table moves too.
const MOVE: u32 = OWN + 0x3900;
const MOVED: u32 = 0x1000;

/// The security cookie and its value here.
const SECURITY_COOKIE: u32 = 0x011c_16bc;
const COOKIE: u32 = 0x1234_5678;
/// The pointer to `__DestructExceptionObject` (`010f20a0`).
const DESTRUCT_POINTER: u32 = 0x010f_20a0;
/// The MSVC C++ exception code.
const CXX: u32 = 0xe06d_7363;
/// The try levels that end a chain: -2 (`__except_handler4`) and -1 (`__except_handler3`).
const TOP4: u32 = 0xffff_fffe;
const TOP3: u32 = 0xffff_ffff;

/// The funclets and handlers the stand-ins answer at.
const FIN_A: u32 = 0x0400_0300;
const FIN_B: u32 = 0x0400_0310;
const FILTER_NEG: u32 = 0x0400_0320;
const FILTER_ZERO: u32 = 0x0400_0330;
const FILTER_POS: u32 = 0x0400_0340;
const HANDLER: u32 = 0x0400_0350;
const FUNCLET: u32 = 0x0400_0360;
const DESTRUCT: u32 = 0x0400_0370;
const TERMINATE_HANDLER: u32 = 0x0400_0380;

/// A stand-in that logs its first `n` words under `tag` and answers `answer`.
fn stand_in(e: &mut Engine, addr: u32, tag: u32, n: usize, answer: u32) {
    e.register_double(addr, move |e, a| {
        for w in &a[..n] {
            log(e, tag, *w);
        }
        ret(answer)
    });
}

/// A [`stand_in`] that first moves the scope table of the node [`MOVE`] names, when it names one,
/// by [`MOVED`], and clears [`MOVE`]: another thread's or the funclet's own change to the node,
/// which the code around it reads again.
fn moving_stand_in(e: &mut Engine, addr: u32, tag: u32, n: usize, answer: u32) {
    e.register_double(addr, move |e, a| {
        for w in &a[..n] {
            log(e, tag, *w);
        }
        let node = e.mem.u32(MOVE);
        if node != 0 {
            let table = e.mem.u32(node + 8);
            e.mem.set_u32(node + 8, table ^ MOVED);
            e.mem.set_u32(MOVE, 0);
        }
        ret(answer)
    });
}

/// The family's world, this file's pages (every word set), the cookie and the stand-ins.
fn seh_world(e: &mut Engine) {
    world(e);
    e.map(OWN, 0x4000);
    for i in 0..0x1000u32 {
        e.mem.set_u32(OWN + 4 * i, 0x5200_0000 + i);
    }
    e.mem.set_u32(NO_IMAGE, 0);
    e.mem.set_u32(MOVE, 0);
    e.mem.set_u32(SECURITY_COOKIE, COOKIE);
    e.mem.set_u32(COOKIE2, 0x0bad_c0de);
    stand_in(e, 0x00ec_408c, 0x408c, 1, 0);
    stand_in(e, 0x00ee_8210, 0x8210, 4, 0);
    moving_stand_in(e, FIN_A, 0x300, 1, 0);
    stand_in(e, FIN_B, 0x310, 1, 0);
    stand_in(e, FILTER_NEG, 0x320, 1, 0xffff_ffff);
    moving_stand_in(e, FILTER_ZERO, 0x330, 1, 0);
    stand_in(e, FILTER_POS, 0x340, 1, 1);
    stand_in(e, HANDLER, 0x350, 1, 0x77);
    stand_in(e, FUNCLET, 0x360, 1, 0x0040_7777);
    moving_stand_in(e, DESTRUCT, 0x370, 2, 0);
}

/// A scope-table row: enclosing level, filter, handler.
type ScopeRow = (u32, u32, u32);

/// Scope-table rows from `at`, 12 bytes each.
fn put_rows(e: &mut Engine, at: u32, rows: &[ScopeRow]) {
    for (i, (enclosing, filter, handler)) in rows.iter().enumerate() {
        let row = at + 12 * i as u32;
        e.mem.set_u32(row, *enclosing);
        e.mem.set_u32(row + 4, *filter);
        e.mem.set_u32(row + 8, *handler);
    }
}

/// Four scope-table rows from `at` (12 bytes each: enclosing level, filter, handler): level 0 an
/// `__except` whose filter is `filter0` (enclosing `outer`), level 1 a `__finally`, level 2 an
/// `__except` whose filter continues the search, level 3 a `__finally`.
fn rows(e: &mut Engine, at: u32, outer: u32, filter0: u32) {
    put_rows(
        e,
        at,
        &[
            (outer, filter0, HANDLER),
            (0, 0, FIN_A),
            (1, FILTER_ZERO, HANDLER),
            (2, 0, FIN_B),
        ],
    );
}

/// With `on` set, `node`'s table moves when `FIN_A`, `FILTER_ZERO` or `__DestructExceptionObject`
/// first runs: [`MOVE`] names the node, and the [`rows`] at `at` have a copy [`MOVED`] away in
/// which level 0 is a `__finally` ([`FIN_B`]) and level 2 is outermost, so a table read before the
/// move runs or walks differently from one read again after it.
fn move_table(e: &mut Engine, on: u32, node: u32, at: u32, outer: u32) {
    if on == 0 {
        return;
    }
    e.mem.set_u32(MOVE, node);
    put_rows(
        e,
        at ^ MOVED,
        &[
            (outer, 0, FIN_B),
            (0, 0, FIN_A),
            (outer, FILTER_ZERO, HANDLER),
            (2, 0, FIN_B),
        ],
    );
}

/// `__except_handler4`'s scope table: the `/GS` cookie offset `gs` (-2 for none, else the frame's
/// `-0x20`), its XOR offset 8, the EH cookie at the frame's `-0x30` with XOR offset 4, then the
/// [`rows`] with -2 outermost.
fn table4(e: &mut Engine, gs: u32, filter0: u32) {
    e.mem.set_u32(TABLE4, gs);
    e.mem.set_u32(TABLE4 + 4, 8);
    e.mem.set_u32(TABLE4 + 8, 0xffff_ffd0);
    e.mem.set_u32(TABLE4 + 0xc, 4);
    rows(e, TABLE4 + 0x10, TOP4, filter0);
}

/// [`NODE4`] at `level`, its table encoded with the word at `cookie`.
fn node4(e: &mut Engine, level: u32, cookie: u32) {
    let key = e.mem.u32(cookie);
    e.mem.set_u32(NODE4 + 8, TABLE4 ^ key);
    e.mem.set_u32(NODE4 + 0xc, level);
}

/// [`NODE3`] at `level` over [`TABLE3`] (its [`rows`] with -1 outermost).
fn node3(e: &mut Engine, level: u32, filter0: u32) {
    rows(e, TABLE3, TOP3, filter0);
    e.mem.set_u32(NODE3 + 8, TABLE3);
    e.mem.set_u32(NODE3 + 0xc, level);
}

// ---- The frame helpers ------------------------------------------------------------------------

/// The nine words of `Regs` with `ESP`, `EBP`, `FS:[0]` and `EAX` from the case.
fn regs(eax: u32, esp: u32, ebp: u32, fs0: u32) -> Vec<u32> {
    vec![eax, 0x0c0c, 0x0d0d, 0xb0, esp, ebp, 0x51, 0xd1, fs0]
}

/// Sizes of the locals: some, none, a word, a page's worth, and negative ones whose pushes land
/// over the helper's own slots: the `/GS` word or the return address over the scope table's slot
/// (`EBP-4`), which `__SEH_prolog4` reads again after them.
const LOCALS: &[u32] = &[0x10, 0, 4, 0x100, 0xffff_fff0, 0xffff_ffe4, 0xffff_ffe0];
/// The caller's `EBP` and the chain head.
const CALLER_EBP: &[u32] = &[0xe0, OWN + 0x700];
const CHAIN_HEAD: &[u32] = &[0x0e00_0f00, 0];

#[test]
fn seh_prolog4() {
    Diff::new((0x00ed_1714, seh::seh_prolog4 as AbiFn))
        .common()
        .inputs(&[
            Input::Of(LOCALS),
            Input::Of(CALLER_EBP),
            Input::Of(CHAIN_HEAD),
        ])
        .setup(|e, case| {
            seh_world(e);
            e.mem.set_u32(ESP0, 0x0040_1234);
            e.mem.set_u32(ESP0 + 4, 0x0118_0000);
            e.mem.set_u32(ESP0 + 8, case.word(0));
            regs(7, ESP0, case.word(1), case.word(2))
        })
        .run()
        .assert_same();
}

const PROLOG3_INPUTS: &[Input] = &[
    Input::Of(LOCALS),
    Input::Of(CALLER_EBP),
    Input::Of(CHAIN_HEAD),
];

/// `PUSH size; MOV EAX, handler; CALL __EH_prolog3[_catch]`.
fn prolog3_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    seh_world(e);
    e.mem.set_u32(ESP0, 0x0040_1234);
    e.mem.set_u32(ESP0 + 4, case.word(0));
    regs(0x00f3_4e90, ESP0, case.word(1), case.word(2))
}

#[test]
fn eh_prolog3() {
    Diff::new((0x00ec_e255, seh::eh_prolog3 as AbiFn))
        .common()
        .inputs(PROLOG3_INPUTS)
        .setup(prolog3_setup)
        .run()
        .assert_same();
}

/// With the catch form's saved stack pointer.
#[test]
fn eh_prolog3_catch() {
    Diff::new((0x00ec_e288, seh::eh_prolog3_catch as AbiFn))
        .common()
        .inputs(PROLOG3_INPUTS)
        .setup(prolog3_setup)
        .run()
        .assert_same();
}

/// `ESP` some way below the frame, at its saved registers, and far below; `EAX` the guarded
/// function's answer. The registered form answers only `EAX` and `EDX`, so these compare `EAX`
/// passing through and the return address stored at `[EBP]`: the `FS:[0]` restore and the
/// register pops reach no output here (the translation's unit tests check them on its `Regs`).
const EPILOG_INPUTS: &[Input] = &[Input::Of(&[0x40, 0x14, 0x100]), Input::Of(&[0x42, 0])];

fn epilog_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    seh_world(e);
    regs(
        case.word(1),
        EPILOG_EBP - case.word(0),
        EPILOG_EBP,
        0x0e00_0f00,
    )
}

#[test]
fn seh_epilog4() {
    Diff::new((0x00ed_1759, seh::seh_epilog4 as AbiFn))
        .common()
        .inputs(EPILOG_INPUTS)
        .setup(epilog_setup)
        .run()
        .assert_same();
}

#[test]
fn eh_epilog3() {
    Diff::new((0x00ec_e2be, seh::eh_epilog3 as AbiFn))
        .common()
        .inputs(EPILOG_INPUTS)
        .setup(epilog_setup)
        .run()
        .assert_same();
}

/// Sizes that leave `esp + 4 - size` aligned to 8 or not (the size grows by its low bits, all ones
/// when that carries), within the mapped stack and past it. `__alloca_probe` (`00ec8660`) is a CRT
/// native and runs: past the stack its read of the page below stops, as the exe's would fault.
#[test]
fn alloca_probe_8() {
    const STACK: u32 = 0x0528_0000;
    Diff::new(entry!(0x00ec_5ed6, seh::alloca_probe_8(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                0,
                4,
                0x13,
                0xfec,
                0x1000,
                0x2404,
                0x6ff0,
                0x7ffc,
                0x8000,
                0xffff_fff8,
                0xffff_fffc,
                0xffff_ffff,
            ]),
            Input::Of(&[
                STACK + 0x7ff0,
                STACK + 0x7ffc,
                STACK + 0x7ff3,
                STACK + 0x4008,
            ]),
        ])
        .expect_stops(|case| {
            let (size, esp) = (case.word(0), case.word(1));
            let size = size.saturating_add(esp.wrapping_add(4).wrapping_sub(size) & 7);
            esp.saturating_sub(size) < STACK
        })
        .setup(|e, case| {
            world(e);
            e.map(STACK, 0x8000);
            e.mem.set_u32(case.word(1), 0x00ab_cdef);
            case.words()
        })
        .run()
        .assert_same();
}

// ---- The non-local-goto hooks -----------------------------------------------------------------

#[test]
fn nlg_notify() {
    Diff::new(entry!(0x00ed_f5ed, seh::nlg_notify(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[HANDLER, 0]),
            Input::Of(&[NODE4 + 0x10, 0xffff_fff0]),
            Input::Of(&[0x101, 1, 0x100]),
        ])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn nlg_notify1() {
    Diff::new(entry!(0x00ed_f5e4, seh::nlg_notify1(u32, u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[FUNCLET, 0]),
            Input::Of(&[0x100, 2]),
            Input::Of(&[CATCH_NODE + 0xc, 0xffff_fff0]),
            Input::Of(&[0x100, 9]),
        ])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn nlg_call() {
    Diff::new(entry!(0x00ed_f60c, seh::nlg_call(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[FUNCLET, FIN_A]), Input::Of(&[NODE4 + 0x10, 0])])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// Each code, 0x100 the one the second notification turns into 2; a node whose frame wraps.
#[test]
fn call_setting_frame() {
    Diff::new(entry!(0x00ed_1550, seh::call_setting_frame(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[FUNCLET, FIN_A]),
            Input::Of(&[CATCH_NODE, 0xffff_fff8]),
            Input::Of(&[0x100, 1, 2, 0x101]),
        ])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

// ---- __except_handler4 ------------------------------------------------------------------------

#[test]
fn eh4_call_filter_func() {
    Diff::new(entry!(0x00ed_872e, seh::eh4_call_filter_func(u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[FILTER_POS, FILTER_ZERO, FILTER_NEG]),
            Input::Of(&[NODE4 + 0x10, 0]),
        ])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn eh4_transfer_to_handler() {
    Diff::new(entry!(0x00ed_8745, seh::eh4_transfer_to_handler(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[HANDLER, FIN_A]), Input::Of(&[NODE4 + 0x10, 0])])
        .setup(|e, case| {
            seh_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

/// A setup of the family's world and this file's, with the case's words.
fn plain_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    seh_world(e);
    case.words()
}

#[test]
fn eh4_global_unwind() {
    Diff::new(entry!(0x00ed_875e, seh::eh4_global_unwind(u32)))
        .common()
        .inputs(&[Input::Of(&[NODE4, 0])])
        .setup(plain_setup)
        .run()
        .assert_same();
}

#[test]
fn global_unwind2() {
    Diff::new(entry!(0x00ed_f4d8, seh::global_unwind2(u32)))
        .common()
        .inputs(&[Input::Of(&[NODE4 + 0x10, 0])])
        .setup(plain_setup)
        .run()
        .assert_same();
}

/// Start levels from the innermost to none (-2), stop levels from all the way (-2) to above every
/// level, and the table decoded with the security cookie or another cookie word.
const LEVELS4: &[u32] = &[3, 2, 1, 0, TOP4];
const STOPS4: &[u32] = &[TOP4, 0, 1, 2, 7];
const COOKIES: &[u32] = &[SECURITY_COOKIE, COOKIE2];

/// With the table moved by `FIN_A` or not ([`move_table`]): it is read again each round.
#[test]
fn local_unwind4() {
    Diff::new(entry!(0x00ed_863c, seh::local_unwind4(u32, u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(LEVELS4),
            Input::Of(STOPS4),
            Input::Of(COOKIES),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            seh_world(e);
            table4(e, TOP4, FILTER_POS);
            node4(e, case.word(0), case.word(2));
            move_table(e, case.word(3), NODE4, TABLE4 + 0x10, TOP4);
            vec![NODE4 + 0x10, case.word(2), NODE4, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn eh4_local_unwind() {
    Diff::new(entry!(
        0x00ed_8778,
        seh::eh4_local_unwind(u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(LEVELS4), Input::Of(STOPS4), Input::Of(COOKIES)])
    .setup(|e, case| {
        seh_world(e);
        table4(e, TOP4, FILTER_POS);
        node4(e, case.word(0), case.word(2));
        vec![NODE4, case.word(1), NODE4 + 0x10, case.word(2)]
    })
    .run()
    .assert_same();
}

/// Outside an unwind and in one (flags 2, 4 or both; 1 and 8 are neither), going on from the
/// level the interrupted node keeps.
#[test]
fn local_unwind4_handler() {
    Diff::new(entry!(
        0x00ed_86cc,
        seh::local_unwind4_handler(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[2, 0, 4, 6, 1, 8]),
        Input::Of(LEVELS4),
        Input::Of(STOPS4),
    ])
    .setup(|e, case| {
        seh_world(e);
        table4(e, TOP4, FILTER_POS);
        node4(e, case.word(1), SECURITY_COOKIE);
        e.mem.set_u32(RECORD + 4, case.word(0));
        e.mem
            .set_u32(UNWIND4_NODE + 8, COOKIE ^ UNWIND4_NODE ^ 0x40);
        e.mem.set_u32(UNWIND4_NODE + 0xc, case.word(2));
        e.mem.set_u32(UNWIND4_NODE + 0x10, NODE4);
        e.mem.set_u32(UNWIND4_NODE + 0x14, SECURITY_COOKIE);
        e.mem.set_u32(UNWIND4_NODE + 0x18, NODE4 + 0x10);
        vec![RECORD, UNWIND4_NODE, CONTEXT, DISPATCHER]
    })
    .run()
    .assert_same();
}

#[test]
fn seh_longjmp_unwind4() {
    Diff::new(entry!(0x00ed_8712, seh::seh_longjmp_unwind4(u32)))
        .common()
        .inputs(&[Input::Of(LEVELS4), Input::Of(STOPS4), Input::Of(COOKIES)])
        .setup(|e, case| {
            seh_world(e);
            table4(e, TOP4, FILTER_POS);
            node4(e, case.word(0), case.word(2));
            e.mem.set_u32(BUFFER, NODE4 + 0x10);
            e.mem.set_u32(BUFFER + 0x18, NODE4);
            e.mem.set_u32(BUFFER + 0x1c, case.word(1));
            e.mem.set_u32(BUFFER + 0x28, case.word(2));
            vec![BUFFER]
        })
        .run()
        .assert_same();
}

/// The record's flags: none, an unwind (2, 0x20, 0x40), and 0x100, outside the byte the handler
/// tests.
const FLAGS4: &[u32] = &[0, 2, 0x20, 0x40, 0x100];

/// Walking from each start level to level 0's filter (each answer), through level 2's, which
/// continues the search; unwinding from each level. Level 0's accepting filter runs the handler
/// path: the C++ exception's destructor when the pointer is set and the image read-only (image
/// variant 1 makes it writable), the unwinds, and the jump to the block, which comes back here, so
/// the run stops. With and without a `/GS` cookie in the frame.
#[test]
fn except_handler4() {
    Diff::new(entry!(0x00ec_c8e0, seh::except_handler4(u32, u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(FLAGS4),
            Input::Of(&[3, 2, 0, TOP4]),
            Input::Of(&[FILTER_POS, FILTER_ZERO, FILTER_NEG]),
            Input::Of(&[CXX, 0xc000_0005]),
            Input::Of(&[DESTRUCT, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[TOP4, 0xffff_ffe0]),
        ])
        .expect_stops(|case| {
            case.word(0) & 0x66 == 0 && case.word(1) != TOP4 && case.word(2) == FILTER_POS
        })
        .setup(|e, case| {
            seh_world(e);
            image(e, case.word(5));
            table4(e, case.word(6), case.word(2));
            node4(e, case.word(1), SECURITY_COOKIE);
            e.mem.set_u32(RECORD, case.word(3));
            e.mem.set_u32(RECORD + 4, case.word(0));
            e.mem.set_u32(DESTRUCT_POINTER, case.word(4));
            vec![RECORD, NODE4, CONTEXT, DISPATCHER]
        })
        .run()
        .assert_same();
}

// ---- __except_handler3 ------------------------------------------------------------------------

/// Start levels from the innermost to none (-1), stop levels from all the way (-1) to above every
/// level.
const LEVELS3: &[u32] = &[3, 2, 1, 0, TOP3];
const STOPS3: &[u32] = &[TOP3, 0, 1, 2, 7];

/// With the table moved by `FIN_A` or not ([`move_table`]): it is read again each round.
#[test]
fn local_unwind2() {
    Diff::new(entry!(0x00ed_f53d, seh::local_unwind2(u32, u32, u32)))
        .common()
        .inputs(&[Input::Of(LEVELS3), Input::Of(STOPS3), Input::Of(&[0, 1])])
        .setup(|e, case| {
            seh_world(e);
            node3(e, case.word(0), FILTER_POS);
            move_table(e, case.word(2), NODE3, TABLE3, TOP3);
            vec![NODE3 + 0x10, NODE3, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn local_unwind2_handler() {
    Diff::new(entry!(
        0x00ed_f4f8,
        seh::local_unwind2_handler(u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[2, 0, 4, 6, 1, 8]),
        Input::Of(LEVELS3),
        Input::Of(STOPS3),
    ])
    .setup(|e, case| {
        seh_world(e);
        node3(e, case.word(1), FILTER_POS);
        e.mem.set_u32(RECORD + 4, case.word(0));
        e.mem
            .set_u32(UNWIND2_NODE - 4, COOKIE ^ UNWIND2_NODE ^ 0x40);
        e.mem.set_u32(UNWIND2_NODE + 0x10, NODE3 + 0x10);
        e.mem.set_u32(UNWIND2_NODE + 0x24, NODE3);
        e.mem.set_u32(UNWIND2_NODE + 0x28, case.word(2));
        vec![RECORD, OWN + 0xcc0, CONTEXT, DISPATCHER, UNWIND2_NODE]
    })
    .run()
    .assert_same();
}

#[test]
fn seh_longjmp_unwind() {
    Diff::new(entry!(0x00ec_e202, seh::seh_longjmp_unwind(u32)))
        .common()
        .inputs(&[Input::Of(LEVELS3), Input::Of(STOPS3)])
        .setup(|e, case| {
            seh_world(e);
            node3(e, case.word(0), FILTER_POS);
            e.mem.set_u32(BUFFER, NODE3 + 0x10);
            e.mem.set_u32(BUFFER + 0x18, NODE3);
            e.mem.set_u32(BUFFER + 0x1c, case.word(1));
            vec![BUFFER]
        })
        .run()
        .assert_same();
}

/// The record's flags for `__except_handler3`: none, an unwind (2, 4, both), and 0x10, which is
/// neither.
const FLAGS3: &[u32] = &[0, 2, 4, 6, 0x10];

/// Unwinding from each level, and outside an unwind the node on the thread's stack as the crt
/// family's `__ValidateEH3RN` judges it: rejected for a table not aligned (0) or in no image
/// (`VirtualQuery` finds a private region: -1), the record then marked; taken up where
/// `VirtualQuery` finds no region (1), and at level -1 without looking. Taken up, the walk goes
/// from the start level down: level 2's filter continues the search, and level 0's either continues
/// it too, which ends the walk, or accepts, which runs the handler path
/// (`_CallDestructExceptionObject` for the C++ exception on [`image`], the unwinds, `__NLG_Notify`)
/// and the block, which comes back here, so the run stops.
#[test]
fn except_handler3_unwinds_and_validates() {
    Diff::new(entry!(0x00ec_e104, seh::except_handler3(u32, u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(FLAGS3),
            Input::Of(&[3, 0, TOP3]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[FILTER_POS, FILTER_ZERO]),
        ])
        .expect_stops(|case| {
            case.word(0) & 6 == 0
                && case.word(1) != TOP3
                && case.word(2) == 1
                && case.word(3) == FILTER_POS
        })
        .setup(|e, case| {
            seh_world(e);
            image(e, 0);
            let (node, limit) = stack_node(e);
            rows(e, TABLE3, TOP3, case.word(3));
            let table = if case.word(0) & 6 == 0 && case.word(2) == 0 {
                TABLE3 | 2
            } else {
                TABLE3
            };
            e.mem.set_u32(node - 8, limit + 0x400);
            e.mem.set_u32(node + 8, table);
            e.mem.set_u32(node + 0xc, case.word(1));
            e.mem.set_u32(CACHE_COUNT, 0);
            e.mem.set_u32(CACHE_LOCK, 0);
            virtual_query(e, case.word(2));
            e.mem.set_u32(RECORD, CXX);
            e.mem.set_u32(RECORD + 4, case.word(0));
            e.mem.set_u32(DESTRUCT_POINTER, DESTRUCT);
            vec![RECORD, node, CONTEXT, DISPATCHER]
        })
        .run()
        .assert_same();
}

/// The walk past `__ValidateEH3RN`, which answers each verdict here (valid above 0): from each
/// start level to level 0's filter through level 2's, which continues the search; level 0's
/// accepting filter runs the handler path (`_CallDestructExceptionObject` for a C++ exception on
/// [`image`], the unwinds, `__NLG_Notify`) and the block, which comes back here, so the run stops.
/// With the table moved ([`move_table`]) by level 2's filter, level 0's, `__DestructExceptionObject`
/// or, for an exception that is not C++, the unwind's `FIN_A`: the table is read again after each
/// filter and after `_CallDestructExceptionObject`, not after the unwinds; level 2's filter then
/// ends the walk.
/// The crt family's `__ValidateEH3RN` cannot stand in for a test (a member of a named family is the
/// native), so no family is named: every `typed_call!` goes by address to the translations, and
/// their direct branches run in the tests above (`_CallDestructExceptionObject`'s in
/// [`except_handler3_unwinds_and_validates`]).
#[test]
fn except_handler3_walks_the_levels() {
    Diff::new(entry!(0x00ec_e104, seh::except_handler3(u32, u32, u32, u32) -> u32))
        .max_calls(MAX_CALLS)
        .max_cases(240)
        .goes_by_address(&[
            0x00ed_f6d0,
            0x00ed_f49f,
            0x00ed_f53d,
            0x00ed_f4d8,
            0x00ed_f5ed,
        ])
        .inputs(&[
            Input::Of(&[1, 0, 0xffff_ffff, 2]),
            Input::Of(LEVELS3),
            Input::Of(&[FILTER_POS, FILTER_ZERO, FILTER_NEG]),
            Input::Of(&[CXX, 0xc000_0005]),
            Input::Of(&[0, 1]),
        ])
        .expect_stops(|case| {
            let start = case.word(1);
            let reaches_level0 = start <= 1 || (case.word(4) == 0 && start != TOP3);
            signed_word(case.word(0)) > 0 && reaches_level0 && case.word(2) == FILTER_POS
        })
        .setup(|e, case| {
            seh_world(e);
            image(e, 0);
            node3(e, case.word(1), case.word(2));
            move_table(e, case.word(4), NODE3, TABLE3, TOP3);
            e.mem.set_u32(RECORD, case.word(3));
            e.mem.set_u32(RECORD + 4, 0);
            e.mem.set_u32(DESTRUCT_POINTER, DESTRUCT);
            stand_in(e, 0x00ed_f6d0, 0xf6d0, 1, case.word(0));
            vec![RECORD, NODE3, CONTEXT, DISPATCHER]
        })
        .run()
        .assert_same();
}

/// A word's bits as a signed word.
fn signed_word(word: u32) -> i32 {
    i32::from_ne_bytes(word.to_ne_bytes())
}

// ---- __ValidateEH3RN --------------------------------------------------------------------------

/// A PE image of three sections: code (`1000`, two pages, executable), read-only data (`3000`)
/// and writable data (`4000`).
const IMG: u32 = 0x0530_0000;
/// Handlers in the code's two pages, one in the read-only data, one in no section.
const H_CODE1: u32 = IMG + 0x1100;
const H_CODE2: u32 = IMG + 0x2100;
const H_DATA: u32 = IMG + 0x3400;
const H_NONE: u32 = IMG + 0x8000;
/// Scope tables (three rows each): one whose handlers and filters all lie in the code, one with
/// a filter in data and a handler in no section, the first's rows in writable data, and one whose
/// row 1 encloses itself.
const TABLE_A: u32 = IMG + 0x3100;
const TABLE_B: u32 = IMG + 0x3180;
const TABLE_W: u32 = IMG + 0x4100;
const TABLE_SELF: u32 = IMG + 0x3200;

/// [`IMG`]: its headers, its three sections and the scope tables in it.
fn pe_image(e: &mut Engine) {
    e.map(IMG, 0x6000);
    e.mem.set_u16(IMG, 0x5a4d);
    e.mem.set_u32(IMG + 0x3c, 0x80);
    let pe = IMG + 0x80;
    e.mem.set_u32(pe, 0x4550);
    e.mem.set_u16(pe + 6, 3);
    e.mem.set_u16(pe + 0x14, 0xe0);
    e.mem.set_u16(pe + 0x18, 0x10b);
    let sections = pe + 0x18 + 0xe0;
    let table = [
        (0x1000, 0x2000, 0x6000_0020),
        (0x3000, 0x1000, 0x4000_0040),
        (0x4000, 0x1000, 0xc000_0040),
    ];
    for (i, (rva, size, flags)) in table.into_iter().enumerate() {
        let s = sections + 0x28 * i as u32;
        e.mem.set_u32(s + 8, size);
        e.mem.set_u32(s + 0xc, rva);
        e.mem.set_u32(s + 0x24, flags);
    }
    let tables: [(u32, [ScopeRow; 3]); 4] = [
        (
            TABLE_A,
            [
                (TOP3, H_CODE2, H_CODE1),
                (0, 0, H_CODE2),
                (1, H_CODE1, H_CODE2),
            ],
        ),
        (
            TABLE_B,
            [(TOP3, H_DATA, H_CODE1), (0, 0, H_NONE), (1, 0, H_CODE1)],
        ),
        (
            TABLE_W,
            [
                (TOP3, H_CODE2, H_CODE1),
                (0, 0, H_CODE2),
                (1, H_CODE1, H_CODE2),
            ],
        ),
        (
            TABLE_SELF,
            [(TOP3, 0, H_CODE1), (1, 0, H_CODE1), (0, 0, H_CODE1)],
        ),
    ];
    for (at, table_rows) in tables {
        put_rows(e, at, &table_rows);
    }
}

/// Each table from each level: the handlers' pages looked up or found in the section found last.
#[test]
fn validate_scope_table_handlers() {
    Diff::new(entry!(
        0x00ed_f610,
        seh::validate_scope_table_handlers(u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[2, 1, 0, TOP3]),
        Input::Of(&[IMG]),
        Input::Of(&[TABLE_A, TABLE_B, TABLE_W]),
    ])
    .setup(|e, case| {
        seh_world(e);
        pe_image(e);
        case.words()
    })
    .run()
    .assert_same();
}

/// How far above the thread's stack's lowest address (its limit) a registration node on it lies:
/// well below every frame a run takes from the stack's top.
const NODE_ON_STACK: u32 = 0x8000;

/// A registration node on the running thread's stack for locals, which `__ValidateEH3RN` reads as
/// the thread's stack (the thread environment block's `StackLimit` and `StackBase`), made here when
/// the thread has none yet; and that stack's limit.
fn stack_node(e: &mut Engine) -> (u32, u32) {
    e.next_stack_local(4);
    let (limit, _) = e
        .guest_stack_region()
        .expect("the thread's stack for locals");
    (limit + NODE_ON_STACK, limit)
}

/// The cache of checked pages (`01270738`: the count, the lock, then the pages and image bases).
const CACHE_COUNT: u32 = 0x0127_0738;
const CACHE_LOCK: u32 = 0x0127_073c;
const CACHE: u32 = 0x0127_0740;

/// The cache as a case sets it: empty; the table's page first; third of three; sixteen other
/// pages; second of two with an image base that is no image.
fn cache(e: &mut Engine, variant: u32, page: u32) {
    let entries: Vec<(u32, u32)> = match variant {
        0 => vec![],
        1 => vec![(page, IMG)],
        2 => vec![(IMG + 0x10_0000, IMG), (IMG + 0x20_0000, IMG), (page, IMG)],
        3 => (0..16).map(|i| (IMG + 0x10_0000 * (i + 1), IMG)).collect(),
        _ => vec![(IMG + 0x10_0000, IMG), (page, NO_IMAGE)],
    };
    e.mem.set_u32(CACHE_COUNT, entries.len() as u32);
    for (i, (p, base)) in entries.into_iter().enumerate() {
        e.mem.set_u32(CACHE + 8 * i as u32, p);
        e.mem.set_u32(CACHE + 8 * i as u32 + 4, base);
    }
}

/// `VirtualQuery` as a case answers it: the image, read-only (0x02); no region; a private
/// region; an allocation base that is no image; the image, writable (0x04).
fn virtual_query(e: &mut Engine, variant: u32) {
    e.register_double(0x00fd_f260, move |e, a| {
        log(e, 0xf260, a[0]);
        log(e, 0xf260, a[2]);
        if variant == 1 {
            return ret(0);
        }
        let info = a[1];
        let (base, protect, kind) = match variant {
            2 => (IMG, 0x02, 0x0002_0000),
            3 => (NO_IMAGE, 0x02, 0x0100_0000),
            4 => (IMG, 0x04, 0x0100_0000),
            _ => (IMG, 0x02, 0x0100_0000),
        };
        e.mem.set_u32(info, a[0] & 0xffff_f000);
        e.mem.set_u32(info + 4, base);
        e.mem.set_u32(info + 0x14, protect);
        e.mem.set_u32(info + 0x18, kind);
        ret(0x1c)
    });
}

/// What a case's table word stands for besides a table: one on the thread's stack, above the node.
const TABLE_ON_STACK: u32 = 0;

/// `__ValidateEH3RN` at its registered address, the thread's stack its stack for locals: each table
/// (in the code's image, unaligned, on the stack, enclosing itself, writable), each highest level,
/// the saved stack pointer (`-8`: within the stack below the node, below the stack's limit, at the
/// node), each state of the cache and each `VirtualQuery` answer, the cache's lock free or taken,
/// the node's own handler in a section or not, and the node on the stack or below it.
#[test]
fn validate_eh3rn() {
    Diff::new(entry!(0x00ed_f6d0, seh::validate_eh3rn(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                TABLE_A,
                TABLE_B,
                TABLE_W,
                TABLE_SELF,
                TABLE_A | 1,
                TABLE_A | 2,
                TABLE_A | 3,
                TABLE_ON_STACK,
            ]),
            Input::Of(&[2, TOP3, 0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1]),
            Input::Of(&[H_CODE1, H_NONE]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            seh_world(e);
            pe_image(e);
            let (on_stack, limit) = stack_node(e);
            let node = if case.word(7) == 0 { on_stack } else { VNODE };
            let table = match case.word(0) {
                TABLE_ON_STACK => on_stack + 0x100,
                table => table,
            };
            let saved_esp = match case.word(2) {
                0 => limit + 0x400,
                1 => limit - 0x10,
                _ => node,
            };
            e.mem.set_u32(node - 8, saved_esp);
            e.mem.set_u32(node + 4, case.word(6));
            e.mem.set_u32(node + 8, table);
            e.mem.set_u32(node + 0xc, case.word(1));
            cache(e, case.word(3), table & 0xffff_f000);
            virtual_query(e, case.word(4));
            e.mem.set_u32(CACHE_LOCK, case.word(5));
            vec![node]
        })
        .run()
        .assert_same();
}

/// Another thread's work on the cache while `__ValidateEH3RN` checks a page it found there (the
/// third of four entries, or of sixteen): `_ValidateImageBase` (`00eddc30`) stands in, answers
/// valid and first leaves the entry where it is, moves it to the last slot with another image
/// base, to the second slot or the first, drops it, or empties the cache. The entry is then found
/// again from the end, or put back with the count grown up to 16. No family is named, so the
/// stand-in is the one called; the calls under it go by address, and their direct branches run in
/// [`validate_eh3rn`].
#[test]
fn validate_eh3rn_cache_moved() {
    Diff::new(entry!(0x00ed_f6d0, seh::validate_eh3rn(u32) -> u32))
        .max_calls(MAX_CALLS)
        .max_cases(160)
        .goes_by_address(&[0x00ed_dc30, 0x00ed_f610, 0x00ed_dc70])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[4, 16])])
        .setup(|e, case| {
            seh_world(e);
            pe_image(e);
            let page = TABLE_A & 0xffff_f000;
            let count = case.word(1);
            e.mem.set_u32(CACHE_COUNT, count);
            e.mem.set_u32(CACHE_LOCK, 0);
            for i in 0..count {
                let p = if i == 2 {
                    page
                } else {
                    IMG + 0x10_0000 * (i + 1)
                };
                e.mem.set_u32(CACHE + 8 * i, p);
                e.mem.set_u32(CACHE + 8 * i + 4, IMG);
            }
            let (node, limit) = stack_node(e);
            e.mem.set_u32(node - 8, limit + 0x400);
            e.mem.set_u32(node + 4, H_CODE1);
            e.mem.set_u32(node + 8, TABLE_A);
            e.mem.set_u32(node + 0xc, 2);
            let variant = case.word(0);
            e.register_double(0x00ed_dc30, move |e, a| {
                log(e, 0xdc30, a[0]);
                let count = e.mem.u32(CACHE_COUNT);
                let swap = |e: &mut Engine, i: u32, j: u32| {
                    for off in [0, 4] {
                        let (x, y) = (CACHE + 8 * i + off, CACHE + 8 * j + off);
                        let (at_x, at_y) = (e.mem.u32(x), e.mem.u32(y));
                        e.mem.set_u32(x, at_y);
                        e.mem.set_u32(y, at_x);
                    }
                };
                match variant {
                    1 => {
                        swap(e, 2, count - 1);
                        e.mem.set_u32(CACHE + 8 * (count - 1) + 4, NO_IMAGE);
                    }
                    2 => swap(e, 2, 1),
                    3 => swap(e, 2, 0),
                    4 => e.mem.set_u32(CACHE + 0x10, IMG + 0x0f00_0000),
                    5 => e.mem.set_u32(CACHE_COUNT, 0),
                    _ => {}
                }
                ret(1)
            });
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn validate_eh3rn_filter() {
    Diff::new(entry!(0x00ed_f8aa, seh::validate_eh3rn_filter(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0xc000_0005, 0xc000_001d, 0])])
        .setup(|e, case| {
            seh_world(e);
            e.mem.set_u32(BLOCK_EBP - 0x14, POINTERS);
            e.mem.set_u32(POINTERS, RECORD);
            e.mem.set_u32(RECORD, case.word(0));
            vec![BLOCK_EBP]
        })
        .run()
        .assert_same();
}

// ---- The __except handler blocks --------------------------------------------------------------

/// The guarded function's frame at [`BLOCK_EBP`]: the stack it kept (`[EBP-0x18]`) 0x40 below,
/// the saved registers and `/GS` word there and the chain head at `EBP-0x10` (this file's words).
fn block_frame(e: &mut Engine) {
    e.mem.set_u32(BLOCK_EBP - 0x18, BLOCK_EBP - 0x40);
}

/// The blocks that set their result and leave: the result word before (`[EBP-0x1c]`) and the
/// try level.
const LEAVING_INPUTS: &[Input] = &[Input::Of(&[1, 0]), Input::Of(&[0, 3])];

fn leaving_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    seh_world(e);
    block_frame(e);
    e.mem.set_u32(BLOCK_EBP - 0x1c, case.word(0));
    e.mem.set_u32(BLOCK_EBP - 4, case.word(1));
    vec![BLOCK_EBP]
}

#[test]
fn array_unwind_except() {
    Diff::new(entry!(0x00ec_5fbc, seh::array_unwind_except(u32) -> u32))
        .common()
        .inputs(LEAVING_INPUTS)
        .setup(leaving_setup)
        .run()
        .assert_same();
}

#[test]
fn tmain_crt_startup_except_ff() {
    Diff::new(entry!(0x00ec_c4c6, seh::tmain_crt_startup_except_ff(u32) -> u32))
        .common()
        .inputs(LEAVING_INPUTS)
        .setup(leaving_setup)
        .run()
        .assert_same();
}

#[test]
fn os_sse_probe_except() {
    Diff::new(entry!(0x00ed_1910, seh::os_sse_probe_except(u32) -> u32))
        .common()
        .inputs(LEAVING_INPUTS)
        .setup(leaving_setup)
        .run()
        .assert_same();
}

/// An unmanaged image (`[EBP-0x1c]` 0) and a managed one, each code. The exit has been done
/// (`0126fde8` set), so `__exit` and `_c_exit` change nothing past their flags.
#[test]
fn tmain_crt_startup_except() {
    Diff::new(entry!(0x00ec_c49c, seh::tmain_crt_startup_except(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0xc000_0094, 0]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            seh_world(e);
            block_frame(e);
            e.mem.set_u32(0x0126_fde8, 1);
            e.mem.set_u32(BLOCK_EBP - 0x24, case.word(0));
            e.mem.set_u32(BLOCK_EBP - 0x1c, case.word(1));
            vec![BLOCK_EBP]
        })
        .run()
        .assert_same();
}

/// `terminate` runs the thread's terminate handler, which stops the run as the exe's never comes
/// back.
fn terminating_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    seh_world(e);
    block_frame(e);
    e.mem.set_u32(PTD + 0x78, TERMINATE_HANDLER);
    e.register(TERMINATE_HANDLER, |e, _| {
        log(e, 0x380, 0);
        panic!("the terminate handler stopped");
    });
    case.words()
}

#[test]
fn destruct_exception_object_except() {
    Diff::new(entry!(
        0x00ec_e53c,
        seh::destruct_exception_object_except(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[BLOCK_EBP])])
    .expect_stops(|_| true)
    .setup(terminating_setup)
    .run()
    .assert_same();
}

#[test]
fn build_catch_object_except() {
    Diff::new(entry!(0x00ec_e9e9, seh::build_catch_object_except(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[BLOCK_EBP])])
        .expect_stops(|_| true)
        .setup(terminating_setup)
        .run()
        .assert_same();
}

/// The object made and its words pushed; `_CxxThrowException` comes back here, so the run stops.
#[test]
fn rt_dyn_cast_except() {
    Diff::new(entry!(0x00ec_44b5, seh::rt_dyn_cast_except(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[BLOCK_EBP])])
        .expect_stops(|_| true)
        .setup(|e, case| {
            seh_world(e);
            block_frame(e);
            e.mem.set_u32(BLOCK_EBP - 0x1c, 5);
            e.register(0x00ec_d1c7, |e, a| {
                log(e, 0xd1c7, a[0]);
                ret(0)
            });
            stand_in(e, 0x00ec_7894, 0x7894, 2, 0);
            case.words()
        })
        .run()
        .assert_same();
}

/// The value with and without the denormals-are-zero bit; any other stops both runs.
#[test]
fn set_fpsr_sse2_except() {
    Diff::new(entry!(0x00ed_5b85, seh::set_fpsr_sse2_except(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0x1fc0, 0x1f80, 0x1f81, 0x1fbf])])
        .expect_stops(|case| case.word(0) & !0x40 != 0x1f80)
        .setup(|e, case| {
            seh_world(e);
            block_frame(e);
            e.mem.set_u32(0x011c_2538, 1);
            e.mem.set_u32(BLOCK_EBP + 8, case.word(0));
            vec![BLOCK_EBP]
        })
        .run()
        .assert_same();
}

/// Out of memory sets the last error; any other code does not.
#[test]
fn init_crit_sec_except() {
    Diff::new(entry!(0x00ed_e1d4, seh::init_crit_sec_except(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0xc000_0017, 0xc000_0005]),
            Input::Of(&[1, 0x55]),
        ])
        .setup(|e, case| {
            seh_world(e);
            block_frame(e);
            e.mem.set_u32(BLOCK_EBP - 0x20, case.word(0));
            e.mem.set_u32(BLOCK_EBP - 0x1c, case.word(1));
            vec![BLOCK_EBP]
        })
        .run()
        .assert_same();
}
