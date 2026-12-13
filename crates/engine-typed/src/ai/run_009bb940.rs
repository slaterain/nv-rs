//! `fallout/ai/run_009bb940`: the release of the Havok object a record keeps at +0x1c
//! (`009bb940`).
//!
//! **Native.** The Havok release is another address's call; nothing here is typed.
//!
//! **Threads and floats.** No floats and no thread-specific state: main and the AI threads run
//! it alike.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `00c905b0` (`thiscall`, no stack word; Havok SDK unit `hkreferencedobject`).
const HAVOK_RELEASE: u32 = 0x00c9_05b0;

// Typed from 009bb940
/// Unnamed in the engine map (`thiscall`, no stack word): when the word at +0x1c holds an
/// object, releases it (`00c905b0`); then clears the word.
pub fn release_object(e: &mut Engine, this: Ptr) {
    let address = this.addr();
    let object = e.mem.u32(address.wrapping_add(0x1c));
    if object != 0 {
        e.call(HAVOK_RELEASE, &args![object]);
    }
    e.mem.set_u32(address.wrapping_add(0x1c), 0);
}
