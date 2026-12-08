//! `NiStandardizeFilePath` (an Xbox PDB NiAnimation source unit): it copies a
//! path string into a stack buffer, standardizes it and makes the buffer the `NiFixedString` the
//! caller holds.
//!
//! No float maths of its own: the buffer is text, moved and compared as bytes. Runs on both
//! threads.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `_strcpy_s` (`00ec65a6`, cdecl: buffer, size, source).
const STRCPY_S: u32 = 0x00ec_65a6;
/// `00a5b690` (cdecl, one word: a C string): the fixed-string handle for it.
const GET_FIXED_STRING: u32 = 0x00a5_b690;
/// The handle of the empty `NiFixedString` (`0109b220`); a handle's count is 8 bytes before
/// it.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// The `InterlockedDecrement` import slot.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00a57500
/// `NiStandardizeFilePath` (map name; cdecl, one word: an `NiFixedString`): copies the
/// string into a 0x104-byte stack buffer (`_strcpy_s`), standardizes it (`NiPath::Standardize`)
/// and, unless the handle is the buffer's own address, makes the buffer the fixed string (a
/// new handle from `00a5b690`, the old one's reference given up unless it is the empty one).
/// The exe's /GS stack cookie (frame +0x104, checked through `00ec408c`) is not part of this
/// function, as the translation leaves it out too.
pub fn standardize_file_path(e: &mut Engine, string: Ptr) {
    let slot = string.addr();
    e.with_stack(0x108, |e, buffer| {
        let buffer = buffer.addr();
        let text = e.mem.u32(slot);
        e.call(STRCPY_S, &args![buffer, 0x104u32, text]);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_2a00,
            crate::crt::ni_path::standardize(e, Ptr::new(buffer))
        );
        let old = e.mem.u32(slot);
        if old == buffer {
            return;
        }
        let handle = e.call(GET_FIXED_STRING, &args![buffer]).u32();
        e.mem.set_u32(slot, handle);
        if old != e.mem.u32(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
        }
    });
}
