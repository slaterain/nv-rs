//! `__fcloseall` and `___crtMessageBoxA` (`engine_typed::crt::files`), each against its translation.
//! `_setmode_nolock` and `_chsize_nolock` are tested with the low-level handles, in
//! `typed_crt_lowio.rs`.
//!
//! What stands in, beyond the glue's world: `fclose` (answering the word the case left in the
//! stream), `free` and `DeleteCriticalSection`, each logging its word; for the message box
//! `LoadLibraryA`, `GetProcAddress` (finding the USER32 functions the case chose) and those
//! functions, each logging its words, and the thread block's `EncodePointer` and `DecodePointer`
//! (an XOR), which the family's `__encode_pointer` and `__decode_pointer` find.

use super::*;
use engine_typed::crt::files;

/// The stream table and the streams.
const STREAMS: u32 = 0x050e_0000;
/// `__piob` and `_nstream`.
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
/// `fclose` (overridable), `free` (overridable) and `DeleteCriticalSection`'s import slot.
const FCLOSE: u32 = 0x00ec_9907;
const FREE: u32 = 0x00ec_d291;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

/// The stream in slot `i`.
fn stream_at(i: u32) -> u32 {
    STREAMS + 0x100 + 0x40 * i
}

/// `__fcloseall` with no streams past the standard three, some, and the dynamically made ones (from
/// index 20); streams in use or not, `fclose` failing, empty slots; a negative count.
#[test]
fn fcloseall() {
    Diff::new(entry!(0x00ed_f400, files::fcloseall() -> u32))
        .common()
        .inputs(&[Input::Of(&[0x16, 0, 3, 5, 0xffff_ffff, 0x15])])
        .setup(|e, case| {
            glue_world(e);
            e.map(STREAMS, 0x1000);
            e.mem.set_u32(PIOB, STREAMS);
            e.mem.set_u32(NSTREAM, case.word(0));
            for (i, flags, closes) in [
                (0u32, 1u32, 0u32),
                (3, 1, 0),
                (4, 2, 0xffff_ffff),
                (5, 0x40, 0),
                (7, 0x80, 0),
                (20, 1, 0),
                (21, 0x40, 0),
            ] {
                let stream = stream_at(i);
                e.mem.set_u32(STREAMS + 4 * i, stream);
                e.mem.set_u32(stream + 0xc, flags);
                e.mem.set_u32(stream + 0x10, closes);
            }
            e.register(FCLOSE, |e, a| {
                log(e, 0x9907, a[0]);
                ret(e.mem.u32(a[0] + 0x10))
            });
            e.register(FREE, |e, a| {
                log(e, 0xd291, a[0]);
                ret(0)
            });
            e.register(DELETE_CRITICAL_SECTION, |e, a| {
                log(e, 0xf058, a[0]);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

/// The encoded USER32 functions' slots.
const MESSAGE_BOX: u32 = 0x0127_0804;
const ACTIVE_WINDOW: u32 = 0x0127_0808;
const LAST_ACTIVE_POPUP: u32 = 0x0127_080c;
const WINDOW_STATION: u32 = 0x0127_0810;
const USER_OBJECT_INFORMATION: u32 = 0x0127_0814;
/// The names they are loaded by.
const NAMES: [u32; 5] = [
    0x010f_f028,
    0x010f_f018,
    0x010f_f004,
    0x010f_efe8,
    0x010f_efd0,
];
/// `LoadLibraryA`'s and `GetProcAddress`'s import slots, USER32's handle and its functions:
/// `MessageBoxA`, `GetActiveWindow`, `GetLastActivePopup`, `GetUserObjectInformationA`,
/// `GetProcessWindowStation`, in the order of [`NAMES`].
const LOAD_LIBRARY_A: u32 = 0x00fd_f0b0;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const USER32: u32 = 0x7e41_0000;
const FUNCTIONS: [u32; 5] = [
    0x0e41_0000,
    0x0e41_0010,
    0x0e41_0020,
    0x0e41_0030,
    0x0e41_0040,
];
/// The thread block's `EncodePointer` and `DecodePointer`, and the key they XOR with.
const ENCODE: u32 = 0x0e42_0000;
const DECODE: u32 = 0x0e42_0010;
const KEY: u32 = 0x5a5a_a5a5;
/// What the case chose: the functions found (a bit each, in the order of [`NAMES`]), the window
/// station's answer and the information's (0 fails, 1 not visible, 2 visible), the active window,
/// the library `LoadLibraryA` answers.
const CHOICE: u32 = OUT + 0x300;

/// The message box's world: the pointer encoding, the imports and USER32's functions.
fn box_world(e: &mut Engine, found: u32, station: u32, active: u32) {
    world(e);
    e.mem.set_u32(PTD + 0x1f8, ENCODE);
    e.mem.set_u32(PTD + 0x1fc, DECODE);
    e.mem.set_u32(CHOICE, found);
    e.mem.set_u32(CHOICE + 4, station);
    e.mem.set_u32(CHOICE + 8, active);
    e.register(ENCODE, |e, a| {
        log(e, 0x0f17, a[0]);
        ret(a[0] ^ KEY)
    });
    e.register(DECODE, |e, a| {
        log(e, 0x0f92, a[0]);
        ret(a[0] ^ KEY)
    });
    e.register(GET_PROC_ADDRESS, |e, a| {
        log(e, 0xf0ac, a[1]);
        let found = e.mem.u32(CHOICE);
        let at = NAMES.iter().position(|n| *n == a[1]);
        ret(match at {
            Some(i) if found >> i & 1 != 0 => FUNCTIONS[i],
            _ => 0,
        })
    });
    e.register(FUNCTIONS[0], |e, a| {
        for w in a {
            log(e, 0x4100, *w);
        }
        ret(7)
    });
    e.register(FUNCTIONS[1], |e, _| {
        log(e, 0x4110, 0);
        ret(e.mem.u32(CHOICE + 8))
    });
    e.register(FUNCTIONS[2], |e, a| {
        log(e, 0x4120, a[0]);
        ret(a[0] ^ 0x0101)
    });
    e.register(FUNCTIONS[3], |e, a| {
        for w in a {
            log(e, 0x4130, *w);
        }
        let information = e.mem.u32(CHOICE + 4) & 3;
        e.mem.set_u32(a[2] + 8, u32::from(information == 2));
        e.mem.set_u32(a[4], 0xc);
        ret(u32::from(information != 0))
    });
    e.register(FUNCTIONS[4], |e, _| {
        log(e, 0x4140, 0);
        ret(e.mem.u32(CHOICE + 4) >> 2)
    });
}

/// `___crtMessageBoxA`: on first use USER32 loaded or not, each function found or not (no
/// `MessageBoxA` answers 0; the station's function only with the information's); later uses with
/// the kept functions; a station that is not visible (a service notification) or either call
/// failing; an owner found or not.
#[test]
fn crt_message_box_a() {
    Diff::new(entry!(
        0x00ee_1c43,
        files::crt_message_box_a(u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[USER32, 0]),
        Input::Of(&[0x1f, 0x1e, 0x1d, 0x1b, 0x17, 0x0f, 0x07, 0x01]),
        Input::Of(&[0x6, 0x4, 0x5, 0x2, 0x1]),
        Input::Of(&[0x2222, 0]),
    ])
    .max_cases(300)
    .setup(|e, case| {
        let found = case.word(2);
        box_world(e, found, case.word(3), case.word(4));
        e.mem.set_u32(CHOICE + 0xc, case.word(1));
        e.register(LOAD_LIBRARY_A, |e, a| {
            log(e, 0xf0b0, a[0]);
            ret(e.mem.u32(CHOICE + 0xc))
        });
        if case.word(0) == 0 {
            for (i, slot) in [
                MESSAGE_BOX,
                ACTIVE_WINDOW,
                LAST_ACTIVE_POPUP,
                USER_OBJECT_INFORMATION,
                WINDOW_STATION,
            ]
            .into_iter()
            .enumerate()
            {
                let function = if found >> i & 1 != 0 { FUNCTIONS[i] } else { 0 };
                e.mem.set_u32(slot, function ^ KEY);
            }
        }
        vec![PAGE + 0x10, PAGE + 0x30, 0x12010]
    })
    .run()
    .assert_same();
}
