//! `AudioMarkerData` and `AudioBuoyMarkerData` (Xbox PDB): the data an audio marker extra data
//! holds - two layer percentages, a sound controller and whether to use it - loaded from its
//! record chunks, copied and compared through its base's virtual slots.
//!
//! **Native.** The exe's order of work. The file's chunk walk (`TESFile::GetTESChunk`, the next
//! chunk and a chunk's word) and the full name's load have no native body: called by address. The
//! base class's copy and comparison stay virtual calls. The layer percentages are only moved,
//! through the x87's load and store (a signalling NaN comes out quiet); the comparison reads them
//! as the x87 does, where unordered differs.
//!
//! **Which thread.** Main (the records load there).

use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, Engine};

/// The marker data's fields: the two layer percentages, the controller and its use byte.
const SECOND_LAYER: u32 = 0xc;
const THIRD_LAYER: u32 = 0x10;
const CONTROLLER: u32 = 0x24;
const USE_CONTROLLER: u32 = 0x28;
/// The base class's virtual slots: copy and compare.
const SLOT_COPY_BASE: u32 = 8;
const SLOT_COMPARE_BASE: u32 = 0xc;
/// The chunk tags, in the order the record must have them.
const CHUNK_MMRK: u32 = 0x4b52_4d4d;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_BNAM: u32 = 0x4d41_4e42;
const CHUNK_MNAM: u32 = 0x4d41_4e4d;
const CHUNK_NNAM: u32 = 0x4d41_4e4e;
/// The file's current chunk, the move to the next one, a chunk's word, and the full name's load.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
const LOAD_FULL_NAME: u32 = 0x0048_7050;

/// Moves to the next chunk and checks its tag.
fn next_is(e: &mut Engine, file: u32, tag: u32) -> bool {
    if e.call(NEXT_CHUNK, &args![file]).u32() == 0 {
        return false;
    }
    e.call(GET_TES_CHUNK, &args![file]).u32() == tag
}

// Typed from 00589600
/// `AudioMarkerData::Load` (`thiscall(this, file)`, `RET 4`): false for a null file or as soon as
/// the next chunk is missing or not the expected one. The chunks must be `MMRK`, then `FULL` (the
/// full name, `00487050` on `this`), `CNAM` (a word into the controller), `BNAM` (a word;
/// whether to use the controller is whether it is 1), `MNAM` (into the second layer percentage)
/// and `NNAM` (into the third); true after the last.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if file == 0 {
        return false;
    }
    if e.call(GET_TES_CHUNK, &args![file]).u32() != CHUNK_MMRK {
        return false;
    }
    e.with_stack(4, |e, word| {
        let word = word.addr();
        e.mem.set_u32(word, 0);
        if !next_is(e, file, CHUNK_FULL) {
            return false;
        }
        e.call(LOAD_FULL_NAME, &args![this, file]);
        if !next_is(e, file, CHUNK_CNAM) {
            return false;
        }
        e.call(GET_CHUNK_WORD, &args![file, word]);
        let controller = e.mem.u32(word);
        e.mem.set_u32(this.wrapping_add(CONTROLLER), controller);
        if !next_is(e, file, CHUNK_BNAM) {
            return false;
        }
        e.call(GET_CHUNK_WORD, &args![file, word]);
        let use_controller = u8::from(e.mem.u32(word) == 1);
        e.mem
            .set_u8(this.wrapping_add(USE_CONTROLLER), use_controller);
        if !next_is(e, file, CHUNK_MNAM) {
            return false;
        }
        e.call(
            GET_CHUNK_WORD,
            &args![file, this.wrapping_add(SECOND_LAYER)],
        );
        if !next_is(e, file, CHUNK_NNAM) {
            return false;
        }
        e.call(GET_CHUNK_WORD, &args![file, this.wrapping_add(THIRD_LAYER)]);
        true
    })
}

// Typed from 00589770
/// Copies `other` into this marker data (`thiscall(this, other)`, `RET 4`): the base part through
/// virtual slot 0x8, then the controller, the use-controller byte and the two layer percentages
/// (through the x87's load and store, which quiets a signalling NaN).
pub fn copy(e: &mut Engine, this: u32, other: u32) {
    e.vcall(this, SLOT_COPY_BASE, &args![other]);
    let controller = e.mem.u32(other.wrapping_add(CONTROLLER));
    e.mem.set_u32(this.wrapping_add(CONTROLLER), controller);
    let use_controller = e.mem.u8(other.wrapping_add(USE_CONTROLLER));
    e.mem
        .set_u8(this.wrapping_add(USE_CONTROLLER), use_controller);
    for offset in [SECOND_LAYER, THIRD_LAYER] {
        let value = e.mem.u32(other.wrapping_add(offset));
        e.mem
            .set_u32(this.wrapping_add(offset), x87_quiet_bits(value));
    }
}

// Typed from 005897c0
/// `AudioMarkerData::Compare` (`thiscall(this, other)`, `RET 4`, a byte): true ("differs") when
/// the base comparison (virtual slot 0xc) says so, or the controller, the use-controller byte or
/// either layer percentage differs (unordered differs); false otherwise.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    if e.vcall(this, SLOT_COMPARE_BASE, &args![other]).u8() != 0 {
        return true;
    }
    if e.mem.u32(this.wrapping_add(CONTROLLER)) != e.mem.u32(other.wrapping_add(CONTROLLER)) {
        return true;
    }
    if e.mem.u8(this.wrapping_add(USE_CONTROLLER)) != e.mem.u8(other.wrapping_add(USE_CONTROLLER)) {
        return true;
    }
    for offset in [SECOND_LAYER, THIRD_LAYER] {
        let ours = x87_m32(e.mem.u32(this.wrapping_add(offset)));
        let theirs = x87_m32(e.mem.u32(other.wrapping_add(offset)));
        if theirs != ours {
            return true;
        }
    }
    false
}

// Typed from 00589890
/// `AudioBuoyMarkerData::Load` (`RET 4`, the file): false for a null file, otherwise whether the
/// current chunk (`TESFile::GetTESChunk`) is `MMRK`.
pub fn buoy_load(e: &mut Engine, _this: u32, file: u32) -> bool {
    if file == 0 {
        return false;
    }
    e.call(GET_TES_CHUNK, &args![file]).u32() == CHUNK_MMRK
}
