//! `BGSClipRoundsForm`'s functions (the Xbox PDB's `bgscliproundsform` source unit), each as the
//! exe does it.
//!
//! The clip rounds are a byte at +4. The one-byte component getter (`00401170`) is done in place,
//! the setter (`004f15a0`, which JIP LN may replace) is called by address, and so is
//! `__RTDynamicCast` (`00ec43fb`).
//!
//! No floats.

use engine_core::{args, Engine};

/// The clip rounds byte.
const CLIP_ROUNDS: u32 = 4;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) and the type descriptors it casts between
/// (`01183040`, `011868d4`).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_CLIP_ROUNDS_FORM: u32 = 0x0118_68d4;
/// `004f15a0` (`ECX` = object): stores the low byte of its argument at +4. JIP LN may replace it,
/// so it is called by address.
const SET_BYTE_AT_4: u32 = 0x004f_15a0;

/// `other` cast to a `BGSClipRoundsForm`, 0 when it is not one.
fn cast(e: &mut Engine, other: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![
            other,
            0u32,
            TYPE_BASE_FORM_COMPONENT,
            TYPE_BGS_CLIP_ROUNDS_FORM,
            0u32
        ],
    )
    .u32()
}

// Typed from 00475100
/// `BGSClipRoundsForm::InitializeDataComponent`: the clip rounds byte set to 12.
pub fn initialize_data_component(e: &mut Engine, this: u32) {
    e.mem.set_u8(this + CLIP_ROUNDS, 0xc);
}

// Typed from 00475120
/// `BGSClipRoundsForm::CopyComponent` (`RET 4`): when `other` is a `BGSClipRoundsForm`, its clip
/// rounds copied to this one.
pub fn copy_component(e: &mut Engine, this: u32, other: u32) {
    let source = cast(e, other);
    if source == 0 {
        return;
    }
    let rounds = e.mem.u8(source + CLIP_ROUNDS);
    e.call(SET_BYTE_AT_4, &args![this, u32::from(rounds)]);
}

// Typed from 00475170
/// `BGSClipRoundsForm::CompareComponent` (`RET 4`, the answer in `AL`): true ("differs") when
/// `other` is not a `BGSClipRoundsForm` or its clip rounds differ from this one's.
pub fn compare_component(e: &mut Engine, this: u32, other: u32) -> bool {
    let source = cast(e, other);
    if source == 0 {
        return true;
    }
    e.mem.u8(this + CLIP_ROUNDS) != e.mem.u8(source + CLIP_ROUNDS)
}
