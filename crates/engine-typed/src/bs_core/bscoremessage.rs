//! `BSCore/bscoremessage` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `BSCoreMessage::~BSCoreMessage` (the body `00aa4c80`, `run_00aa4960.rs`; `thiscall`, no
/// stack words), the heap the deleting destructor frees into (`011f6238`) and its free
/// (`00aa4060`, `thiscall`, one word).
const CORE_MESSAGE_DESTRUCTOR: u32 = 0x00aa_4c80;
const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00aa4d00
/// `BSCoreMessage::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word of flags):
/// the destructor body `00aa4c80`, then with flag bit 0 the block freed into the heap at
/// `011f6238` (`00aa4060`). Answers `this`.
pub fn bs_core_message_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(CORE_MESSAGE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_4d00, bs_core_message_scalar_deleting_destructor(Ptr, u32)-> Ptr)]
}
