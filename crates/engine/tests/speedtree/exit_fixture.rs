use engine_core::prelude::*;

/// Lock 8's entry in the C runtime's lock table, and the section it is given.
const EXIT_LOCK: u32 = 0x011c_28e8;
const EXIT_LOCK_SECTION: u32 = 0x011c_2f00;
/// The exit table's encoded start and end (`__onexitbegin`, `__onexitend`).
const ONEXIT_BEGIN: u32 = 0x0127_1a8c;
const ONEXIT_END: u32 = 0x0127_1a88;
/// The size of the table's block.
const TABLE_SIZE: u32 = 0x100;
/// `EnterCriticalSection`, `LeaveCriticalSection`, `TlsGetValue`, `GetModuleHandleW` and
/// `GetProcAddress`, and the module handle `GetModuleHandleW` answers for `KERNEL32.DLL`.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const KERNEL32: u32 = 0x7c80_0000;
/// `_msize` (overridable, so no member of the crt family).
const MSIZE: u32 = 0x00ec_d31f;

/// What the C runtime's `__onexit` reaches under `atexit`, which then run as they are on both sides
/// of a comparison that names the crt family (a double over a member would run on one side only):
/// the exit lock's section (the critical-section imports do nothing), and the exit table an empty
/// heap block with room, whose size `_msize` answers. The pointers pass unchanged: through the
/// thread block's null `EncodePointer` and `DecodePointer` where the fixture has a block, else
/// finding neither in `KERNEL32.DLL` (`GetProcAddress` answers 0; `TlsGetValue` answers 0, no
/// block, where nothing else stands in for it). The function is stored in the table and answered,
/// so `atexit` answers 0.
pub fn install_exit_table(e: &mut Engine) {
    e.map(0x011c_1000, 0x2000);
    e.map(0x0127_1000, 0x1000);
    e.mem.set_u32(EXIT_LOCK, EXIT_LOCK_SECTION);
    for import in [
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
        GET_PROC_ADDRESS,
    ] {
        e.register(import, |_, _| Ret::default());
    }
    if !e.is_registered(TLS_GET_VALUE) {
        e.register(TLS_GET_VALUE, |_, _| Ret::default());
    }
    e.register(GET_MODULE_HANDLE_W, |_, _| Ret {
        eax: KERNEL32,
        ..Ret::default()
    });
    let table = e.mem.alloc(TABLE_SIZE);
    e.mem.set_u32(ONEXIT_BEGIN, table);
    e.mem.set_u32(ONEXIT_END, table);
    e.register(MSIZE, |_, _| Ret {
        eax: TABLE_SIZE,
        ..Ret::default()
    });
}
