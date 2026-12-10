//! `BGSHeadPart`'s functions (the Xbox PDB's `bgsheadpart` source unit), each as the exe does it.
//!
//! The form header, the initialized bit, the compile index and the chunk writers are this
//! family's typed calls; the list nodes and form id getters are the leaves family's. The file
//! readers, the model and texture loaders, the list operations, the cast and the logger are
//! calls by address.
//!
//! No floats.

use super::{tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESFile::GetTESForm`: the record type byte.
const GET_TES_FORM: u32 = 0x0047_2660;
/// `TESFile::GetTESChunk`, `NextChunk`, the chunk size and the chunk data reader.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// A 16-bit value of the file, passed to the texture-swap unpacker.
const FILE_WORD: u32 = 0x0040_3570;
/// `TESModel::LoadModelChunk`.
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData`.
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
/// The full-name reader.
const LOAD_FULL_NAME: u32 = 0x0048_7050;
/// Adds the word at the pointer argument to a list (`__thiscall`, `RET 4`).
const LIST_ADD: u32 = 0x005a_e3d0;
/// The form type of a head part record.
const FORM_TYPE_HEAD_PART: u32 = 9;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_HNAM: u32 = 0x4d41_4e48;

/// The extra-part list at +0x48.
const EXTRA_PARTS: u32 = 0x48;

// Typed from 005e7790
/// Adds `part` to the extra-part list at `this + 0x48` (`005ae3d0` with the address of the stack
/// word). `RET 4`.
pub fn add_extra_part(e: &mut Engine, this: Ptr, part: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), part);
        e.call(LIST_ADD, &args![this.addr() + EXTRA_PARTS, slot]);
    });
}

// Typed from 005e7530
/// `BGSHeadPart`'s `Load` (vtable slot +0x20): `RET 4`, `file`. Answers false when the record's
/// form type is not 9; otherwise reads the form header and every chunk and answers true:
/// - `EDID`: a stack buffer of the chunk's size (at most 0x200 read) for virtual slot 0x134;
///   `OBND`: virtual slot 0xe0 with the file;
/// - `FULL`: `00487050` on +0x18; `MODL`, `MODD`, `MOSD`, `MODT`: the model loader on +0x24
///   (each null when `this` is null);
/// - `MODS`: the chunk read into a stack buffer of its size and unpacked as a texture swap on
///   +0x24 with the file's word;
/// - `DATA`: one byte into +0x44; `HNAM`: an extra part id for [`add_extra_part`].
///
/// The exe's stack cookie is not part of the body.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let part = this.addr();
    if e.call(GET_TES_FORM, &args![file]).u32() != FORM_TYPE_HEAD_PART {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, part, file.addr())
    );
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
                    e.vcall(part, 0x134, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(part, 0xe0, &args![file]);
            }
            CHUNK_FULL => {
                let name = if part == 0 { 0 } else { part + 0x18 };
                e.call(LOAD_FULL_NAME, &args![name, file]);
            }
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                let model = if part == 0 { 0 } else { part + 0x24 };
                e.call(LOAD_MODEL_CHUNK, &args![model, file]);
            }
            CHUNK_MODS => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    e.call(GET_CHUNK_DATA, &args![file, buffer, size]);
                    let word = e.call(FILE_WORD, &args![file]).u16();
                    e.call(
                        UNPACK_TEXTURE_SWAP,
                        &args![part + 0x24, buffer, size, u32::from(word)],
                    );
                });
            }
            CHUNK_DATA => {
                e.call(GET_CHUNK_DATA, &args![file, part + 0x44, 1u32]);
            }
            CHUNK_HNAM => {
                let id = e.with_stack(4, |e, id| {
                    e.call(GET_CHUNK_WORD, &args![file, id]);
                    e.mem.u32(id.addr())
                });
                typed_call!(FAMILY, 0x005e_7790, add_extra_part(e, this, id));
            }
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005e77b0
/// `BGSHeadPart::InitItem`: unless `004013e0` answers true, resolves the texture swaps on +0x24
/// and each extra-part id of the list: the id gets the file's compile index, is looked up and
/// cast to `BGSHeadPart`; a found part replaces the id in its node, a missing one prints
/// `Unable to find extra part ...` and is taken out (after a good node: `00905330` on it with
/// the id, the walk going on with that node's next; at the head: `0063f7b0` on the node, which
/// stays the current node). Then `00484ab0(1)`.
pub fn init_item(e: &mut Engine, this: Ptr) {
    let part = this.addr();
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_aa80, &args![part + 0x24, this]);
    let mut node = e.call(0x0062_4700, &args![this]).u32();
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let raw = e.mem.u32(data);
        let (id, found) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), raw);
            let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, part, -1));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            let id = e.mem.u32(slot.addr());
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
            let found = e
                .call(
                    0x00ec_43fb,
                    &args![form, 0u32, 0x0118_3028u32, 0x0118_63b8u32, 0u32],
                )
                .u32();
            (id, found)
        });
        if found == 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, part));
            let name = e.vcall(part, 0x130, &args![]).u32();
            e.call(0x005b_5e40, &args![0x0104_65ecu32, id, name, form_id]);
            if previous != 0 {
                e.with_stack(4, |e, entry| {
                    e.mem.set_u32(entry.addr(), id);
                    e.call(0x0090_5330, &args![previous, entry]);
                });
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                e.call(0x0063_f7b0, &args![node]);
            }
        } else {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), found);
                e.call(0x0072_6c60, &args![node, slot]);
            });
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, part, true));
}

// Typed from 005e7480
/// `BGSHeadPart::Save`: starts the form, saves the full name (+0x18) and the texture-swap model
/// (+0x24, with `MODL`, `MODT`, `MODS`), the byte +0x44 as `DATA`, each extra part (nodes until
/// empty, the next node taken before) as its form id in an `HNAM` chunk, then closes the form.
pub fn save(e: &mut Engine, this: Ptr) {
    let part = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, part));
    e.call(0x0048_7010, &args![part + 0x18]);
    e.call(
        0x0048_a520,
        &args![part + 0x24, CHUNK_MODL, CHUNK_MODT, CHUNK_MODS],
    );
    let flags = u32::from(e.mem.u8(part + 0x44));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, CHUNK_DATA, flags)
    );
    let mut node = e.call(0x0062_4700, &args![this]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let extra_part = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra_part));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_HNAM, id)
        );
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, part));
}
