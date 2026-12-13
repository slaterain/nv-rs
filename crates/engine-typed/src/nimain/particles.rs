//! `NiParticles`: its RTTI, consistency, clone and viewer strings.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `NiParticles::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLES_RTTI: u32 = 0x011f_5f64;
/// `NiGeometryData::SetConsistency` (Xbox PDB, `thiscall`, `RET 4`: the consistency).
const SET_CONSISTENCY: u32 = 0x00a6_7050;
/// `00aa13e0` (`cdecl`, one word): allocates a block of that size.
const ALLOCATE: u32 = 0x00aa_13e0;
/// `00a80540` (`thiscall`, no stack word; the geometry unit): the geometry base
/// constructor.
const GEOMETRY_CONSTRUCTOR: u32 = 0x00a8_0540;
/// `NiLines::CopyMembers` (engine map, `00a80400`; `thiscall`, (clone, cloning process)).
const LINES_COPY_MEMBERS: u32 = 0x00a8_0400;
/// `NiParticles`'s vtable (its RTTI names `NiParticles`).
const NI_PARTICLES_VTABLE: u32 = 0x010a_11d4;
/// `NiGeometry::GetViewerStrings` (`00a80e70`), `NiGetViewerString` (`00a7d330`) and the
/// viewer-string array's grow (`0096ad30`) and set-at (`0096ae90`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a8_0e70;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a9b1b0
/// `NiParticles::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLES_RTTI)
}

// Typed from 00a9b230
/// `NiParticles::CalculateConsistency` (Xbox PDB; `thiscall`, one stack word, which the
/// exe overwrites with 0 rather than reads): a tail jump to
/// `NiGeometryData::SetConsistency(0)` on the model data (+0xb8), whose answer is passed
/// on.
pub fn calculate_consistency(e: &mut Engine, this: Ptr, _unused_0: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 0xb8);
    e.call(SET_CONSISTENCY, &args![data, 0u32]).u32()
}

// Typed from 00a9b250
/// `NiParticles::CreateClone` (Xbox PDB): a new particles object (0xc4 bytes from
/// `00aa13e0`, the geometry base constructor `00a80540`, the vtable `010a11d4`) given this
/// one's members (`NiLines::CopyMembers`, `00a80400`). When the allocation fails the
/// member copy still runs on null and the answer is null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = e.call(ALLOCATE, &args![0xc4u32]).u32();
    if clone != 0 {
        e.call(GEOMETRY_CONSTRUCTOR, &args![clone]);
        e.mem.set_u32(clone, NI_PARTICLES_VTABLE);
        e.call(LINES_COPY_MEMBERS, &args![this, clone, cloning_process]);
        return Ptr::new(clone);
    }
    e.call(LINES_COPY_MEMBERS, &args![this, 0u32, cloning_process]);
    Ptr::new(0)
}

// Typed from 00a9b2e0
/// `NiParticles::GetViewerStrings` (Xbox PDB): runs the parent class's `GetViewerStrings`
/// (`00a80e70`) on `strings`, then appends the class name (the first word of the
/// `NiRTTI` record at `011f5f64`, passed through `NiGetViewerString`) to the viewer-string
/// array: when the 16-bit size (`+0xA`) has reached the capacity (`+0x8`) the array is
/// grown by the step (`+0xE`) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(NI_PARTICLES_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_b230, calculate_consistency(Ptr, u32) -> u32),
        entry!(0x00a9_b250, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_b1b0, get_rtti() -> Ptr),
        entry!(0x00a9_b2e0, get_viewer_strings(Ptr, Ptr)),
    ]
}
