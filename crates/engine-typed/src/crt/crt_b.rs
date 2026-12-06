//! The C runtime's pointer encoding and the start-up set-ups around it: `__encode_pointer`
//! (`00ed0f17`), `__decode_pointer` (`00ed0f92`), the `__init_pointers` stores (`00ed2c6f`,
//! `00ede17e`, `00ede18d`, `00ede1fc`) and the `__mtinitlocknum` `__finally` block (`00eddf30`).
//!
//! Every thread runs these, so the family's row is `Threads::Both`; none of them does float
//! arithmetic, so there is no float precision to follow.
//!
//! `__encode_pointer` and `__decode_pointer` share `code_pointer`: the thread block's cached
//! `EncodePointer`/`DecodePointer` (`ptd + 0x1f8`/`+ 0x1fc`) when the TLS and FLS slots give one,
//! otherwise `KERNEL32.DLL`'s by name, and the value unchanged when neither exists. The calls the
//! translation makes stay calls here: `__crt_waiting_on_module_handle`, the family's native,
//! through `typed_call!`, the rest by address (`e.call`), so a test can double each one.

use super::FAMILY;
use engine_core::{args, typed_call, Engine};

/// `__encode_pointer`'s and `__decode_pointer`'s cached slots in the thread block.
const ENCODE_SLOT: u32 = 0x1f8;
const DECODE_SLOT: u32 = 0x1fc;

/// The thread's TLS and FLS slots.
const TLS_INDEX: u32 = 0x011c_1cc0;
const FLS_INDEX: u32 = 0x011c_1cbc;

/// The imports the pointer routines reach: `TlsGetValue`, `GetModuleHandleW`, `Sleep` and
/// `GetProcAddress`.
const IMPORT_TLS_GET_VALUE: u32 = 0x00fd_f044;
const IMPORT_GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;

/// `KERNEL32.DLL`'s name and the two function names looked up in it.
const KERNEL32_NAME: u32 = 0x010f_29e8;
const ENCODE_POINTER_NAME: u32 = 0x010f_29d8;
const DECODE_POINTER_NAME: u32 = 0x010f_2a04;

/// `_unlock` (`00edde5f`), the lock the `__finally` block leaves.
const UNLOCK: u32 = 0x00ed_de5f;

/// The four words `__init_pointers`' set-ups store.
const INITP_SLOT_0464: u32 = 0x0127_0464;
const INITP_SLOT_0724: u32 = 0x0127_0724;
const INITP_SLOT_0728: u32 = 0x0127_0728;
const INITP_SLOT_072C: u32 = 0x0127_072c;

/// The `EncodePointer`/`DecodePointer` import of `KERNEL32.DLL`, waiting for the module when it is
/// not loaded yet: its address, 0 without the module.
fn kernel32_function(e: &mut Engine, name: u32) -> u32 {
    let mut module = e
        .call(IMPORT_GET_MODULE_HANDLE_W, &args![KERNEL32_NAME])
        .u32();
    if module == 0 {
        module = typed_call!(
            FAMILY,
            0x00ec_cc25,
            super::thread_data::crt_waiting_on_module_handle(e, KERNEL32_NAME)
        );
        if module == 0 {
            return 0;
        }
    }
    e.call(IMPORT_GET_PROC_ADDRESS, &args![module, name]).u32()
}

/// `EncodePointer`/`DecodePointer` through the thread block's cached copy (`ptd + offset`), else
/// from `KERNEL32.DLL` (`name`); the value passed through it, or unchanged when there is none.
fn code_pointer(e: &mut Engine, value: u32, offset: u32, name: u32) -> u32 {
    let mut function = 0;
    let mut cached = false;
    let tls_index = e.mem.u32(TLS_INDEX);
    if e.call(IMPORT_TLS_GET_VALUE, &args![tls_index]).u32() != 0 {
        let fls_index = e.mem.u32(FLS_INDEX);
        if fls_index != u32::MAX {
            let tls_index = e.mem.u32(TLS_INDEX);
            let get_value = e.call(IMPORT_TLS_GET_VALUE, &args![tls_index]).u32();
            let block = e.call(get_value, &args![fls_index]).u32();
            if block != 0 {
                function = e.mem.u32(block + offset);
                cached = true;
            }
        }
    }
    if !cached {
        function = kernel32_function(e, name);
    }
    if function != 0 {
        e.call(function, &args![value]).u32()
    } else {
        value
    }
}

// Typed from 00ed0f17
/// `__encode_pointer`, cdecl: the pointer through the thread's `EncodePointer` or `KERNEL32.DLL`'s,
/// unchanged without either.
pub fn encode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, ENCODE_SLOT, ENCODE_POINTER_NAME)
}

// Typed from 00ed0f92
/// `__decode_pointer`, cdecl: as [`encode_pointer`] with `DecodePointer` (`+0x1fc`).
pub fn decode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, DECODE_SLOT, DECODE_POINTER_NAME)
}

// Typed from 00ed2c6f
/// One of `__init_pointers`' set-ups (unnamed): stores its argument in `01270464`.
pub fn initp_slot_0464(e: &mut Engine, value: u32) {
    e.mem.set_u32(INITP_SLOT_0464, value);
}

// Typed from 00ede17e
/// One of `__init_pointers`' set-ups (unnamed): stores its argument in `01270724`.
pub fn initp_slot_0724(e: &mut Engine, value: u32) {
    e.mem.set_u32(INITP_SLOT_0724, value);
}

// Typed from 00ede18d
/// One of `__init_pointers`' set-ups (unnamed): stores its argument in `01270728`.
pub fn initp_slot_0728(e: &mut Engine, value: u32) {
    e.mem.set_u32(INITP_SLOT_0728, value);
}

// Typed from 00ede1fc
/// One of `__init_pointers`' set-ups (unnamed): stores its argument in `0127072c`.
pub fn initp_slot_072c(e: &mut Engine, value: u32) {
    e.mem.set_u32(INITP_SLOT_072C, value);
}

// Typed from 00eddf30
/// The `__finally` block of `__mtinitlocknum` (its own function; it uses no frame): `_unlock(0xA)`.
pub fn mtinitlocknum_finally(e: &mut Engine) {
    e.call(UNLOCK, &args![0xau32]);
}
