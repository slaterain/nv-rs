//! `NiObjectNET::GetExtraData` (`00a5bdd0`): the extra data object of a name, which the render
//! set-up, the light passes and the geometry's tangents ask for each object they handle.
//!
//! An `NiObjectNET` keeps its extra data sorted by the name's pooled handle: the array (+0x10) and
//! its count (+0x14, a 16-bit word). The search runs inside the extra data's critical section
//! (`011f4380`, the Windows imports by address); each entry's name is the word at the address
//! `00a62660` answers (the folded `this + 8` getter, the animation family's). No floats.

use crate::animation::{self, bspline};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The extra data's critical section and the imports that take and leave it.
const CRITICAL_SECTION: u32 = 0x011f_4380;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The empty `NiFixedString`'s handle.
const EMPTY_NAME: u32 = 0x0109_b220;
/// An `NiObjectNET`'s extra data array and its count.
const EXTRA: u32 = 0x10;
const EXTRA_COUNT: u32 = 0x14;

/// Entry `index` (a sign-extended 16-bit index, as the exe's `MOVSX`) of the array, read afresh.
fn entry_at(e: &Engine, this: u32, index: u16) -> u32 {
    let array = e.mem.u32(this.wrapping_add(EXTRA));
    let offset =
        u32::from_ne_bytes(i32::from(i16::from_ne_bytes(index.to_ne_bytes())).to_ne_bytes())
            .wrapping_mul(4);
    e.mem.u32(array.wrapping_add(offset))
}

// Typed from 00a5bdd0
/// `NiObjectNET::GetExtraData` (Xbox PDB; `thiscall(this, &name)`, `RET 4`): null for the empty name
/// (no lock); otherwise a binary search between 0 and the count less one (signed 16-bit bounds, the
/// middle `(low + high) >> 1` of the sign-extended bounds) by the signed difference of the name's
/// handle (read afresh each step) and the entry's; the entry found, or null, once the lock is left.
pub fn get_extra_data(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let t = this.addr();
    if e.mem.u32(name.addr()) == e.mem.u32(EMPTY_NAME) {
        return Ptr::NULL;
    }
    e.call(ENTER_CRITICAL_SECTION, &args![CRITICAL_SECTION]);
    let mut high = e.mem.u16(t.wrapping_add(EXTRA_COUNT)).wrapping_sub(1);
    let mut low: u16 = 0;
    let mut found = None;
    while i16::from_ne_bytes(low.to_ne_bytes()) <= i16::from_ne_bytes(high.to_ne_bytes()) {
        let key = e.mem.u32(name.addr());
        // `MOVSX` both, `ADD`, `SAR 1`, the low half (`MOVZX`).
        let sum = i32::from(i16::from_ne_bytes(low.to_ne_bytes()))
            + i32::from(i16::from_ne_bytes(high.to_ne_bytes()));
        let half = (sum >> 1).to_le_bytes();
        let middle = u16::from_le_bytes([half[0], half[1]]);
        let entry = entry_at(e, t, middle);
        let at = typed_call!(
            animation::FAMILY,
            0x00a6_2660,
            bspline::degree3_basis(e, Ptr::new(entry))
        );
        let difference = i32::from_ne_bytes(key.wrapping_sub(e.mem.u32(at.addr())).to_ne_bytes());
        if difference == 0 {
            found = Some(middle);
            break;
        }
        if difference > 0 {
            low = middle.wrapping_add(1);
        } else {
            high = middle.wrapping_sub(1);
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![CRITICAL_SECTION]);
    match found {
        Some(index) => Ptr::new(entry_at(e, t, index)),
        None => Ptr::NULL,
    }
}
