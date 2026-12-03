//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native: the release
//! of a computed tree's transient data and `SetError`.
//!
//! **Threads.** These run where the tree's geometry and public API run: on the loaders' task
//! threads and on main (see [`super`]): [`engine_core::typed::Threads::Both`]. **Floats.** Neither
//! function does float maths; it copies words and strings, so the x87 is not involved.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const BRANCH_GEOMETRY: u32 = 0x04;
const PROJECTED_SHADOW: u32 = 0x50;
const FROND_GEOMETRY: u32 = 0x60;

/// The calls these functions make: `std::string::_Tidy` (`0044a730`), `MemoryManager::Deallocate`
/// (`00aa4060`) and its singleton (`011f6238`), the string vector's clear (`0044a0a0`), and
/// `SetError`'s `strlen` (`00ec6130`) and `std::string::assign(const char *, count)` (`0044a7f0`)
/// over the static error string (`011f8ba4`).
const STRING_TIDY: u32 = 0x0044_a730;
const DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const CLEAR_STRING_VECTOR: u32 = 0x0044_a0a0;
const STRLEN: u32 = 0x00ec_6130;
const STRING_ASSIGN_TEXT: u32 = 0x0044_a7f0;
const ERROR_STRING: u32 = 0x011f_8ba4;

// Typed from 00b087d0
/// Frees the transient parts of a computed tree (unnamed in the engine map): the projected shadow
/// (`+0x50`: its self-shadow map string at `+0x24` is tidied away, the block is freed and the
/// pointer cleared) and the texture-coordinate vector (`0044a0a0` on `+0x148`) of the branch
/// geometry and of the frond geometry (`+0x60`) when there are any. The exe's delete flag is the
/// compile-time constant 1, so the shadow's block is always freed.
pub fn free_transient_data(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let shadow = e.mem.u32(t.wrapping_add(PROJECTED_SHADOW));
    if shadow != 0 {
        e.call(STRING_TIDY, &args![shadow.wrapping_add(0x24), 1u32, 0u32]);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, shadow]);
        e.mem.set_u32(t.wrapping_add(PROJECTED_SHADOW), 0);
    }
    let geometry = e.mem.u32(t.wrapping_add(BRANCH_GEOMETRY));
    if geometry != 0 {
        e.call(CLEAR_STRING_VECTOR, &args![geometry.wrapping_add(0x148)]);
    }
    let geometry = e.mem.u32(t.wrapping_add(FROND_GEOMETRY));
    if geometry != 0 {
        e.call(CLEAR_STRING_VECTOR, &args![geometry.wrapping_add(0x148)]);
    }
}

// Typed from 00b09270
/// `CSpeedTreeRT::SetError` (Xbox PDB), `cdecl`: stores the message, a C string, in the static
/// error string at `011f8ba4` (`std::string::assign(char *, length)`, `0044a7f0`, with the length
/// from `strlen`, `00ec6130`).
pub fn set_error(e: &mut Engine, message: u32) {
    let length = e.call(STRLEN, &args![message]).u32();
    e.call(STRING_ASSIGN_TEXT, &args![ERROR_STRING, message, length]);
}
