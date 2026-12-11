//! `DecalData` (Xbox PDB): the 0x24-byte decal a `BGSImpactData` or a `BGSTextureSet` holds, and
//! its save as a chunk of its own. The byte order it is swapped for is read where the exe's
//! `00401500` reads it (the byte at `011c54ba`, as [`super::tesform`] does), and the swap itself
//! (`00593370`) stays by address.

use super::{tesform, FAMILY};
use engine_core::{args, typed_call, Engine};

/// The target's byte order (`00401500` reads the byte at `011c54ba`), the decal's swap
/// (`00593370`) and the decal's size.
const BIG_ENDIAN: u32 = 0x011c_54ba;
const SWAP_DECAL_DATA: u32 = 0x0059_3370;
const SIZE: u32 = 0x24;

// Typed from 00593320
/// `DecalData::Save` (`thiscall(this, chunk)`, `RET 4`): the 0x24 bytes of `this` as a chunk of
/// signature `chunk` (`TESForm::__AddChunkData`), swapped in place before and after the write when
/// the target stores multi-byte values big-endian.
pub fn save(e: &mut Engine, this: u32, chunk: u32) {
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(SWAP_DECAL_DATA, &args![this]);
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, chunk, this, SIZE)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(SWAP_DECAL_DATA, &args![this]);
    }
}
