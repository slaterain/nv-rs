//! The Xbox PDB source unit `SpeedTree/frondengine`, native, first group: the frond engine's
//! level and enabled getters and two `std::vector` clears (the guide vector and the texture
//! vector).
//!
//! The family runs on both thread kinds; these functions do no floating-point work.

use super::branch::checked_iterator;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `CFrondEngine`'s fields these functions read (Xbox PDB; the PC offsets agree): `m_nLevel` and
/// `m_bEnabled`.
const FROND_LEVEL: u32 = 0x48;
const FROND_ENABLED: u32 = 0x4c;
/// The range erases the clears hand their iterators to: the guide vector's (`00b1ea20`) and the
/// texture vector's (`00b1f800`).
const GUIDE_VECTOR_ERASE: u32 = 0x00b1_ea20;
const TEXTURE_VECTOR_ERASE: u32 = 0x00b1_f800;

// Typed from 00b18300
/// Returns `m_nLevel` (`+0x48`) of the frond engine (the engine map gives it no name).
pub fn level(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(FROND_LEVEL))
}

// Typed from 00b18320
/// Returns `m_bEnabled` (`+0x4C`) of the frond engine (the engine map gives it no name).
pub fn enabled(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(FROND_ENABLED))
}

/// `std::vector::clear` as `erase(begin, end)`: both iterators are made through the checked
/// constructor (a null vector or a begin/end outside it takes the invalid-parameter path) and
/// handed to `erase` with a result slot.
fn erase_all(e: &mut Engine, this: Ptr, erase: u32) {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(0x10));
    let last_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector.wrapping_add(0x0c));
    let first_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, out| {
        e.call(
            erase,
            &args![this, out, first_proxy, first, last_proxy, last],
        );
    });
}

// Typed from 00b1de20
/// `clear` of the guide vector (the engine map gives it no name): erases the whole range with
/// `00b1ea20`.
pub fn clear_guide_vector(e: &mut Engine, this: Ptr) {
    erase_all(e, this, GUIDE_VECTOR_ERASE);
}

// Typed from 00b1e2f0
/// `std::vector<SFrondTexture>::clear` (engine map): erases the whole range with `00b1f800`.
pub fn clear_texture_vector(e: &mut Engine, this: Ptr) {
    erase_all(e, this, TEXTURE_VECTOR_ERASE);
}
