//! The differential test of the platform file's typed functions against their translations: the
//! `BSSystemUtilities` singletons (`engine_typed::crt::platform`), and `operator delete` with the
//! `MemoryManager` getter (`engine_typed::draw_f::memory`). Both families' rows are `Threads::Both`,
//! and nothing here computes a float.
//!
//! The singletons' storage and guard words sit at their `.data` addresses, filled with a pattern
//! first so every byte a constructor leaves alone shows. What stands in: what `__onexit` (under
//! `_atexit`, both this family's) reaches ([`exit_table`]), `MemoryManager::Allocate` (the block or
//! null the case asks for), `MemoryManager::Deallocate` and the network utility's callback, each
//! writing its words to a log; `memset` runs.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, platform};
use engine_typed::draw_f::{self, memory};

/// The `.data` pages of the `MemoryManager` (`011f6238`) and the singletons (`011f71a8` to
/// `011f72f8`).
const DATA: u32 = 0x011f_6000;
/// The page of `__sse2_available` (`01270a6c`), which `memset` reads.
const SSE2_PAGE: u32 = 0x0127_0000;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
/// The stand-ins' log (a count, then their words) and the word `Allocate` answers.
const LOG: u32 = 0x0300_0000;
const ALLOCATED: u32 = 0x0300_0ff0;
/// A heap page for the blocks a case hands over.
const HEAP: u32 = 0x0400_0000;
const BLOCK: u32 = HEAP + 0x100;

/// `_msize` (overridable, so no member of the family), which `__onexit_nolock` asks the exit
/// table's size of.
const MSIZE: u32 = 0x00ec_d31f;
/// The size of the exit table's block.
const EXIT_TABLE_SIZE: u32 = 0x80;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// Where the network utility's callback stands.
const CALLBACK: u32 = 0x0600_0010;

const SYSTEM_UTILITY: u32 = 0x011f_71a8;
const SYSTEM_UTILITY_GUARD: u32 = 0x011f_7240;
const SAVE_DATA_UTILITY: u32 = 0x011f_72a0;
const SAVE_DATA_UTILITY_GUARD: u32 = 0x011f_72e8;
const NETWORK_UTILITY: u32 = 0x011f_7270;
const MSG_DIALOG_UTILITY: u32 = 0x011f_72ec;
const MSG_DIALOG_UTILITY_GUARD: u32 = 0x011f_72f4;

/// Guard words: bit 0 clear (with and without other bits) and set.
const GUARDS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff];

fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 4 * n, tag);
    for (i, word) in (1u32..).zip(words) {
        e.mem.set_u32(LOG + 4 + 4 * (n + i), *word);
    }
    e.mem.set_u32(LOG, n + 1 + words.len() as u32);
}

/// The pages, the pattern over the singletons' storage and the heap page, and the stand-ins.
fn world(e: &mut Engine, sse2: u32) {
    e.map(DATA, 0x2000);
    e.map(SSE2_PAGE, 0x1000);
    e.map(LOG, 0x1000);
    e.map(HEAP, 0x1000);
    for at in (SYSTEM_UTILITY..0x011f_7300).step_by(4) {
        e.mem.set_u32(at, 0xcccc_cccc);
    }
    for at in (HEAP..HEAP + 0x1000).step_by(4) {
        e.mem.set_u32(at, 0xdddd_dddd);
    }
    e.mem.set_u32(SSE2_AVAILABLE, sse2);
    exit_table(e);
    e.register(ALLOCATE, |e, a| {
        log(e, ALLOCATE, &a[..2]);
        Ret {
            eax: e.mem.u32(ALLOCATED),
            ..Ret::default()
        }
    });
    e.register(DEALLOCATE, |e, a| {
        log(e, DEALLOCATE, &a[..2]);
        Ret::default()
    });
    e.register(CALLBACK, |e, a| {
        log(e, CALLBACK, &a[..2]);
        Ret::default()
    });
}

/// What `__onexit` reaches under `_atexit`: the exit lock's section (lock 8 of the table at
/// `011c28a8`) with `EnterCriticalSection` and `LeaveCriticalSection` logging it; the pointers
/// passing unchanged (no thread block: `TlsGetValue` answers 0; no `EncodePointer` or
/// `DecodePointer` in `KERNEL32.DLL`: `GetProcAddress` answers 0); and the exit table
/// (`__onexitbegin`, `__onexitend`) an empty block with room, whose size `_msize` answers. The
/// function is stored in it and answered, so `_atexit` answers 0.
fn exit_table(e: &mut Engine) {
    e.map(0x011c_1000, 0x2000);
    e.map(0x0127_1000, 0x1000);
    e.mem.set_u32(0x011c_28e8, 0x011c_2f00);
    for import in [0x00fd_f05c, 0x00fd_f100] {
        e.register_double(import, move |e, a| {
            log(e, import, &a[..1]);
            Ret::default()
        });
    }
    e.register(0x00fd_f044, |_, _| Ret::default());
    e.register(0x00fd_f198, |_, _| Ret {
        eax: 0x7c80_0000,
        ..Ret::default()
    });
    e.register(0x00fd_f0ac, |_, _| Ret::default());
    let table = e.mem.alloc(EXIT_TABLE_SIZE);
    e.mem.set_u32(0x0127_1a8c, table);
    e.mem.set_u32(0x0127_1a88, table);
    e.register(MSIZE, |e, a| {
        log(e, MSIZE, &a[..1]);
        Ret {
            eax: EXIT_TABLE_SIZE,
            ..Ret::default()
        }
    });
}

trait Common {
    fn crt(self) -> Diff;
    fn draw_f(self) -> Diff;
}

impl Common for Diff {
    fn crt(self) -> Diff {
        self.family(&crt::CRT)
    }
    fn draw_f(self) -> Diff {
        self.family(&draw_f::DRAW_F)
    }
}

/// A setup: the world, then `f`'s words.
fn with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e, 0);
        f(e, case)
    }
}

// ---- operator delete and the memory manager ----

#[test]
fn memory_manager() {
    Diff::new(entry!(0x0040_1020, memory::memory_manager() -> Ptr))
        .draw_f()
        .setup(with(|_, _| vec![]))
        .run()
        .assert_same();
}

#[test]
fn operator_delete() {
    Diff::new(entry!(0x0040_1030, memory::operator_delete(Ptr)))
        .draw_f()
        .inputs(&[Input::Of(&[0, BLOCK, 0xffff_fff0])])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

// ---- BSSystemUtility ----

/// The first call builds the object (`memset` on both SSE2 settings), a later one only answers it.
#[test]
fn system_utility() {
    Diff::new(entry!(0x00af_2640, platform::system_utility() -> Ptr))
        .crt()
        .inputs(&[Input::Of(GUARDS), Input::Flag])
        .setup(|e, case| {
            world(e, case.word(1));
            e.mem.set_u32(SYSTEM_UTILITY_GUARD, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_system_utility() {
    Diff::new(entry!(
        0x00af_30a0,
        platform::construct_system_utility(Ptr) -> Ptr
    ))
    .crt()
    .inputs(&[Input::Of(&[SYSTEM_UTILITY, BLOCK + 3]), Input::Flag])
    .setup(|e, case| {
        world(e, case.word(1));
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- BSSaveDataSystemUtility ----

#[test]
fn save_data_utility() {
    Diff::new(entry!(0x00af_2e50, platform::save_data_utility() -> Ptr))
        .crt()
        .inputs(&[Input::Of(GUARDS)])
        .setup(with(|e, case| {
            e.mem.set_u32(SAVE_DATA_UTILITY_GUARD, case.word(0));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn construct_save_data_utility() {
    Diff::new(entry!(
        0x00af_2ed0,
        platform::construct_save_data_utility(Ptr) -> Ptr
    ))
    .crt()
    .inputs(&[Input::Of(&[SAVE_DATA_UTILITY, BLOCK + 1])])
    .setup(with(|_, case| vec![case.word(0)]))
    .run()
    .assert_same();
}

#[test]
fn destruct_save_data_utility() {
    Diff::new(entry!(
        0x00af_2f20,
        platform::destruct_save_data_utility(Ptr)
    ))
    .crt()
    .inputs(&[Input::Of(&[SAVE_DATA_UTILITY, BLOCK + 2])])
    .setup(with(|_, case| vec![case.word(0)]))
    .run()
    .assert_same();
}

// ---- BSMsgDialogSystemUtility ----

#[test]
fn msg_dialog_utility() {
    Diff::new(entry!(0x00af_3020, platform::msg_dialog_utility() -> Ptr))
        .crt()
        .inputs(&[Input::Of(GUARDS)])
        .setup(with(|e, case| {
            e.mem.set_u32(MSG_DIALOG_UTILITY_GUARD, case.word(0));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn construct_msg_dialog_utility() {
    Diff::new(entry!(
        0x00af_33f0,
        platform::construct_msg_dialog_utility(Ptr) -> Ptr
    ))
    .crt()
    .inputs(&[Input::Of(&[MSG_DIALOG_UTILITY, BLOCK + 1])])
    .setup(with(|_, case| vec![case.word(0)]))
    .run()
    .assert_same();
}

/// The receiver is never read: null and a word that is no object answer the same singleton.
#[test]
fn msg_dialog_utility_q_instance() {
    Diff::new(entry!(
        0x0085_26c0,
        platform::msg_dialog_utility_q_instance(Ptr) -> Ptr
    ))
    .crt()
    .inputs(&[Input::Of(&[0, 0xdead_beef]), Input::Of(&[0, 1])])
    .setup(with(|e, case| {
        e.mem.set_u32(MSG_DIALOG_UTILITY_GUARD, case.word(1));
        vec![case.word(0)]
    }))
    .run()
    .assert_same();
}

// ---- BSNetworkSystemUtility ----

/// Made already (the word kept), made now (the block built and stored) and an allocation that answers
/// null (null stored).
#[test]
fn network_utility() {
    Diff::new(entry!(0x00af_2c90, platform::network_utility() -> Ptr))
        .crt()
        .inputs(&[Input::Of(&[0, HEAP + 0x40]), Input::Of(&[BLOCK, 0])])
        .setup(with(|e, case| {
            e.mem.set_u32(NETWORK_UTILITY, case.word(0));
            e.mem.set_u32(ALLOCATED, case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn construct_network_utility() {
    Diff::new(entry!(
        0x00af_2d40,
        platform::construct_network_utility(Ptr) -> Ptr
    ))
    .crt()
    .inputs(&[Input::Of(&[BLOCK, BLOCK + 1])])
    .setup(with(|_, case| vec![case.word(0)]))
    .run()
    .assert_same();
}

/// No callback (stored, not called) and a callback, called with each kind of byte at +0.
#[test]
fn set_network_callback() {
    Diff::new(entry!(
        0x00af_2d70,
        platform::set_network_callback(Ptr, u32)
    ))
    .crt()
    .inputs(&[Input::Of(&[0, CALLBACK]), Input::Of(&[0, 1, 0x80, 0xff])])
    .setup(with(|e, case| {
        e.mem.set_u8(BLOCK, case.word(1) as u8);
        vec![BLOCK, case.word(0)]
    }))
    .run()
    .assert_same();
}
