//! The `BSSystemUtilities` singletons the game reaches through the platform's getters: the system
//! utility, the save data utility and the message dialog utility (function-local statics in `.data`,
//! each built once and its destructor stub given to `_atexit`), and the network utility (a heap block
//! the getter makes once), with their constructors, the save data utility's destructor body and the
//! network utility's callback setter.
//!
//! The getters' SEH frames (and the system utility's security cookie) guard only the constructor
//! call, and no constructor here calls anything that can throw, so they leave nothing behind.

use super::FAMILY;
use engine_core::{args, typed_call, Engine, Ptr};

/// `MemoryManager::Allocate` (`00aa3e40`, `thiscall`, the size; Xbox PDB) on the manager at
/// `011f6238`: the platform layer's heap in its place, and overridable (the heap replacer).
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// `BSSystemUtility` (Xbox PDB): its storage (`011f71a8`, 0x96 bytes),
/// its guard word (`011f7240`, bit 0 = built), its vtable (`010a42b4`) and its `atexit` stub
/// (`00fdc2f0`).
const SYSTEM_UTILITY: u32 = 0x011f_71a8;
const SYSTEM_UTILITY_GUARD: u32 = 0x011f_7240;
const SYSTEM_UTILITY_VTABLE: u32 = 0x010a_42b4;
const SYSTEM_UTILITY_ATEXIT: u32 = 0x00fd_c2f0;

/// `BSSaveDataSystemUtility` (its vtable's RTTI name): its storage (`011f72a0`, 0x48 bytes), its guard
/// word (`011f72e8`), its vtable (`010a4288`) and its `atexit` stub (`00fdc300`).
const SAVE_DATA_UTILITY: u32 = 0x011f_72a0;
const SAVE_DATA_UTILITY_GUARD: u32 = 0x011f_72e8;
const SAVE_DATA_UTILITY_VTABLE: u32 = 0x010a_4288;
const SAVE_DATA_UTILITY_ATEXIT: u32 = 0x00fd_c300;

/// `BSMsgDialogSystemUtility`: its storage (`011f72ec`, 8 bytes), its guard word (`011f72f4`), its
/// vtable (`010a42cc`) and its `atexit` stub (`00fdc310`).
const MSG_DIALOG_UTILITY: u32 = 0x011f_72ec;
const MSG_DIALOG_UTILITY_GUARD: u32 = 0x011f_72f4;
const MSG_DIALOG_UTILITY_VTABLE: u32 = 0x010a_42cc;
const MSG_DIALOG_UTILITY_ATEXIT: u32 = 0x00fd_c310;

/// `BSNetworkSystemUtility`: the word holding its 8-byte block (`011f7270`, null until the getter
/// makes it).
const NETWORK_UTILITY: u32 = 0x011f_7270;

/// The function-local static's first use: when bit 0 of the guard word is clear, sets it and answers
/// true (the getter then builds the object and gives its destructor stub to `_atexit`).
fn first_use(e: &Engine, guard: u32) -> bool {
    let word = e.mem.u32(guard);
    if word & 1 != 0 {
        return false;
    }
    e.mem.set_u32(guard, word | 1);
    true
}

// Typed from 00af2640
/// `BSSystemUtility::QInstance` (Xbox PDB; `cdecl()`): the singleton at `011f71a8`, built by
/// [`construct_system_utility`] on the first call.
pub fn system_utility(e: &mut Engine) -> Ptr {
    if first_use(e, SYSTEM_UTILITY_GUARD) {
        let _: Ptr = typed_call!(
            FAMILY,
            0x00af_30a0,
            construct_system_utility(e, Ptr::new(SYSTEM_UTILITY))
        );
        let _: i32 = typed_call!(
            FAMILY,
            0x00ec_658f,
            super::runtime::atexit(e, Ptr::new(SYSTEM_UTILITY_ATEXIT))
        );
    }
    Ptr::new(SYSTEM_UTILITY)
}

// Typed from 00af30a0
/// The `BSSystemUtility` constructor (`thiscall`, no stack words): the vtable, the words at +0x84,
/// +0x88 and +0x90 and the bytes at +0x8c, +0x94 and +0x95 cleared, then `memset` clears the 0x80
/// bytes from +4. Answers `this`.
pub fn construct_system_utility(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, SYSTEM_UTILITY_VTABLE);
    e.mem.set_u32(t.wrapping_add(0x84), 0);
    e.mem.set_u32(t.wrapping_add(0x88), 0);
    e.mem.set_u8(t.wrapping_add(0x8c), 0);
    e.mem.set_u32(t.wrapping_add(0x90), 0);
    e.mem.set_u8(t.wrapping_add(0x94), 0);
    e.mem.set_u8(t.wrapping_add(0x95), 0);
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_61c0,
        super::mem::memset(e, t.wrapping_add(4), 0, 0x80)
    );
    this
}

// Typed from 00af2e50
/// The `BSSaveDataSystemUtility` getter (`cdecl()`): the singleton at `011f72a0`, built by
/// [`construct_save_data_utility`] on the first call.
pub fn save_data_utility(e: &mut Engine) -> Ptr {
    if first_use(e, SAVE_DATA_UTILITY_GUARD) {
        let _: Ptr = typed_call!(
            FAMILY,
            0x00af_2ed0,
            construct_save_data_utility(e, Ptr::new(SAVE_DATA_UTILITY))
        );
        let _: i32 = typed_call!(
            FAMILY,
            0x00ec_658f,
            super::runtime::atexit(e, Ptr::new(SAVE_DATA_UTILITY_ATEXIT))
        );
    }
    Ptr::new(SAVE_DATA_UTILITY)
}

// Typed from 00af2ed0
/// The `BSSaveDataSystemUtility` constructor (`thiscall`, no stack words): the vtable, the bytes at +4
/// and +0xc and the words at +8, +0x2c and +0x44 cleared. Answers `this`.
pub fn construct_save_data_utility(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, SAVE_DATA_UTILITY_VTABLE);
    e.mem.set_u8(t.wrapping_add(4), 0);
    e.mem.set_u32(t.wrapping_add(8), 0);
    e.mem.set_u8(t.wrapping_add(0xc), 0);
    e.mem.set_u32(t.wrapping_add(0x2c), 0);
    e.mem.set_u32(t.wrapping_add(0x44), 0);
    this
}

// Typed from 00af2f20
/// The `BSSaveDataSystemUtility` destructor body (`thiscall`, no stack words): stores the vtable again,
/// nothing else.
pub fn destruct_save_data_utility(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SAVE_DATA_UTILITY_VTABLE);
}

// Typed from 00af3020
/// The `BSMsgDialogSystemUtility` getter (`cdecl()`): the singleton at `011f72ec`, built by
/// [`construct_msg_dialog_utility`] on the first call.
pub fn msg_dialog_utility(e: &mut Engine) -> Ptr {
    if first_use(e, MSG_DIALOG_UTILITY_GUARD) {
        let _: Ptr = typed_call!(
            FAMILY,
            0x00af_33f0,
            construct_msg_dialog_utility(e, Ptr::new(MSG_DIALOG_UTILITY))
        );
        let _: i32 = typed_call!(
            FAMILY,
            0x00ec_658f,
            super::runtime::atexit(e, Ptr::new(MSG_DIALOG_UTILITY_ATEXIT))
        );
    }
    Ptr::new(MSG_DIALOG_UTILITY)
}

// Typed from 00af33f0
/// The `BSMsgDialogSystemUtility` constructor (`thiscall`, no stack words): the vtable, the word at +4
/// cleared. Answers `this`.
pub fn construct_msg_dialog_utility(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), MSG_DIALOG_UTILITY_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 008526c0
/// `BSMsgDialogSystemUtility::QInstance` (`thiscall`, the receiver unread, no stack words): the
/// singleton of [`msg_dialog_utility`].
pub fn msg_dialog_utility_q_instance(e: &mut Engine, _this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00af_3020, msg_dialog_utility(e))
}

// Typed from 00af2c90
/// `BSNetworkSystemUtility::QInstance` (`cdecl()`): when the word at `011f7270` is null, an 8-byte
/// block from `MemoryManager::Allocate`, built by [`construct_network_utility`] (null when the
/// allocation answers null), is stored there. Answers the word.
pub fn network_utility(e: &mut Engine) -> Ptr {
    if e.mem.u32(NETWORK_UTILITY) == 0 {
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 8u32]).u32();
        let made = if block == 0 {
            0
        } else {
            let made: Ptr = typed_call!(
                FAMILY,
                0x00af_2d40,
                construct_network_utility(e, Ptr::new(block))
            );
            made.addr()
        };
        e.mem.set_u32(NETWORK_UTILITY, made);
    }
    Ptr::new(e.mem.u32(NETWORK_UTILITY))
}

// Typed from 00af2d40
/// The `BSNetworkSystemUtility` constructor (`thiscall`, no stack words): the byte at +0 and the word at
/// +4 (its callback) cleared. Answers `this`.
pub fn construct_network_utility(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 00af2d70
/// Sets the `BSNetworkSystemUtility`'s callback (`thiscall(callback)`, `RET 4`): stores it at +4 and,
/// when it is not null, calls it (`cdecl`) with 0 and whether the byte at +0 is nonzero.
pub fn set_network_callback(e: &mut Engine, this: Ptr, callback: u32) {
    e.mem.set_u32(this.addr().wrapping_add(4), callback);
    if callback != 0 {
        let flag = u32::from(e.mem.u8(this.addr()) != 0);
        e.call(callback, &args![0u32, flag]);
    }
}
