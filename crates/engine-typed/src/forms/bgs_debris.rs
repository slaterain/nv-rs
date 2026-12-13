//! `BGSDebris`'s functions (the Xbox PDB's `bgsdebris` source unit), each as the exe does it.
//!
//! Its `Load` reads the record with the file functions, the form's slots and the texture
//! list's loader by address; the form header, the initialized bit, the string length and the
//! allocator are this family's or the C runtime's typed calls.
//!
//! No floats.

use super::{debug_string, tesform, FAMILY};
use crate::crt;
use crate::draw_f;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESFile::GetTESForm`: the record type byte.
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESFile::GetTESChunk`: 0 at the end.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
/// Moves to the next chunk; false when there is none.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData_ov3`: buffer and size.
const GET_CHUNK_DATA: u32 = 0x0047_2890;
/// The current chunk's size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// Adds one debris model (percentage, model path, flags) and returns the new entry.
const ADD_DEBRIS_DATA: u32 = 0x004f_a500;
/// `TESTextureList::Load`: the list, the file, the form and the model name.
const TES_TEXTURE_LIST_LOAD: u32 = 0x0048_9940;
/// `"MODELS: No last debris data when loading texture list for debris '%s' (%08X)"`.
const NO_LAST_DATA_WARNING: u32 = 0x0102_4988;
/// `"UNKNOWN"`.
const UNKNOWN_NAME: u32 = 0x0101_5890;
/// The record type `BGSDebris::Load` accepts.
const FORM_TYPE_DEBRIS_RECORD: u32 = 0x52;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_MODT: u32 = 0x5444_4f4d;

// Typed from 004f9f10
/// `BGSDebris::Load` (Xbox PDB): false unless the record type is 0x52;
/// then vtable slot 0x18, `TESForm::LoadForm`, the initialized bit cleared
/// and each chunk of `file` until none is left:
/// - `EDID` (at most 0x200 bytes) to slot 0x134, `OBND` to slot 0xE0;
/// - `DATA`: the chunk read into a new block of its size; when it is not
///   empty its first byte (percentage), the C string after it and the byte
///   after the string (flags, 0 when past the end) go to `004fa500`, whose
///   result is the last debris entry; the block is freed;
/// - `MODT`: the texture list of the last entry (+8, with its model name at
///   +4) loads; without one the warning is logged and a temporary list loads
///   with `"UNKNOWN"` and is destroyed.
///
/// Returns true. The exe's stack cookie is not part of the body.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if e.call(GET_TES_FORM, &args![file]).u8() as u32 != FORM_TYPE_DEBRIS_RECORD {
        return false;
    }
    e.vcall(base, 0x18, &args![]);
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    let mut last = 0u32;
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_EDID => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                // `_alloca_probe_16`: the buffer is the size rounded up to 16 bytes.
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    e.call(GET_CHUNK_DATA, &args![file, buffer, 0x200u32]);
                    e.vcall(base, 0x134, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_DATA => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crt::crt_a::operator_new(e, size)
                )
                .addr();
                e.call(GET_CHUNK_DATA, &args![file, block, size]);
                let end = block.wrapping_add(size);
                let mut cursor = block;
                if cursor < end {
                    let percentage = e.mem.u8(cursor);
                    cursor = cursor.wrapping_add(1);
                    let name = cursor;
                    let length =
                        typed_call!(FAMILY, 0x0044_a670, debug_string::text_length(e, cursor));
                    cursor = cursor.wrapping_add(length).wrapping_add(1);
                    let mut flags = 0u8;
                    if cursor < end {
                        flags = e.mem.u8(cursor);
                    }
                    last = e
                        .call(
                            ADD_DEBRIS_DATA,
                            &args![this, u32::from(percentage), name, u32::from(flags)],
                        )
                        .u32();
                }
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    draw_f::memory::operator_delete(e, Ptr::new(block))
                );
            }
            CHUNK_MODT => {
                if last != 0 {
                    let name = e.mem.u32(last + 4);
                    e.call(TES_TEXTURE_LIST_LOAD, &args![last + 8, file, this, name]);
                } else {
                    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
                    let editor_id = e.vcall(base, 0x130, &args![]).u32();
                    e.call(
                        0x005b_5e40,
                        &args![NO_LAST_DATA_WARNING, editor_id, form_id],
                    );
                    e.with_stack(8, |e, list| {
                        e.call(0x0048_8fd0, &args![list]);
                        e.call(
                            TES_TEXTURE_LIST_LOAD,
                            &args![list, file, this, UNKNOWN_NAME],
                        );
                        e.call(0x0048_8ff0, &args![list]);
                    });
                }
            }
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}
