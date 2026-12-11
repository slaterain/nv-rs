//! `BSAudio/run_00ad8790` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00ad87c0
/// A method that answers 0 (no PDB name; `this` is not read, no stack
/// words).
pub fn fn_00ad87c0(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

/// `BSAudio`'s destructor body (`00ad7000`, `thiscall`, no stack words: its virtual table
/// `010a323c`, then the member at +0x14), the heap the deleting destructor frees into
/// (`011f6238`) and its free (`00aa4060`, `thiscall`, one word).
const BS_AUDIO_DESTRUCTOR: u32 = 0x00ad_7000;
const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00ad8790
/// Unnamed in the engine map: slot 0 of the `BSAudio` virtual table (`010a323c`, RTTI
/// `.?AVBSAudio@@`), the scalar deleting destructor (`thiscall`, one word of flags): the
/// destructor body `00ad7000`, then with flag bit 0 the block freed into the heap at
/// `011f6238` (`00aa4060`). Answers `this`.
pub fn fn_00ad8790(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(BS_AUDIO_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ad_8790, fn_00ad8790(Ptr, u32)-> Ptr),
        entry!(0x00ad_87c0, fn_00ad87c0(Ptr)-> u32),
    ]
}
