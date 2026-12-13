//! The addon node unit of `fallout shared` (batch forms-002): `BGSAddonNode`'s `InitItem`, its
//! record reader and its save, each as the exe does it.
//!
//! `BGSAddonNode` is 0x60 bytes on the PC: the index at +0x50, the sound at +0x54 (a form id
//! until `InitItem`), the four `ADDON_DATA` bytes at +0x58 and the master particle system index at
//! +0x5C; the `TESModelTextureSwap` base is at +0x30.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the form flag test and setter (`004013e0`, `00484ab0`), the model functions
//! (`0048aa80`, `004892d0`, `0048a7b0`, `0048a520`), `TESForm::LoadForm`, the file's chunk
//! readers, the form lookup and cast (`004839c0`, `00ec43fb`), the warning printer and the form's
//! record writer.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `TESForm::GetFile` (Xbox PDB, `00484e60`, `RET 4`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB, `00485d50`, cdecl, two words).
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// Looks up a form by id (`004839c0`, cdecl, one word).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor `.?AVTESForm@@`, the cast's source type.
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// RTTI type descriptor `.?AVTESSound@@`, the cast's target type.
const TYPE_SOUND: u32 = 0x0118_32fc;
/// The warning printer (`005b5e40`, cdecl, variable arguments).
const WARNING: u32 = 0x005b_5e40;
/// `"MASTERFILE: Unable to find sound (%08X) on addon node '%s'."`.
const MISSING_SOUND_FORMAT: u32 = 0x0102_4394;
/// `BGSAddonNode::iMasterParticleSystemCount` (Xbox PDB): the next master particle system index
/// the record reader hands out.
const MASTER_PARTICLE_SYSTEM_COUNT: u32 = 0x011c_8054;

/// `TESFile` chunk reading: the record's form type byte (`00472660`), the current chunk's type
/// (`004726b0`, 0 at the end), the step to the next chunk (`004726f0`, false at the end), the
/// chunk's size (`00401660`), the chunk's data into a buffer (`004727f0`, one word) or with a size
/// (`00472890`, two words), whether the file needs its words swapped (`00401680`), and the `u16`
/// the texture-swap chunk passes on (`00403570`).
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const FILE_SWAPS_ENDIAN: u32 = 0x0040_1680;
const FILE_TEXTURE_SWAP_WORD: u32 = 0x0040_3570;

/// The chunk types the record reader handles (four characters, little-endian).
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_DNAM: u32 = 0x4d41_4e44;
const CHUNK_SNAM: u32 = 0x4d41_4e53;

/// The `TESModelTextureSwap` base inside the node (Xbox PDB +0x40, PC +0x30).
const MODEL_TEXTURE_SWAP: u32 = 0x30;
/// `iIndex` (+0x50), `pSound` (+0x54), `Data` (+0x58) and `iMasterParticleSystemIndex` (+0x5C).
const INDEX: u32 = 0x50;
const SOUND: u32 = 0x54;
const DATA: u32 = 0x58;
const MASTER_INDEX: u32 = 0x5c;

/// `TESForm::StartForm` and `TESForm::CloseForm` (Xbox PDB; `004855a0`, `00485680`, `thiscall` on
/// the form).
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
/// `TESModelTextureSwap::Save` (Xbox PDB name of `0048a520`; `RET 0xc`: the model, texture and
/// texture-swap chunk signatures).
const MODEL_TEXTURE_SWAP_SAVE: u32 = 0x0048_a520;
/// `00485910` (`cdecl`: chunk signature, word): saves a chunk holding one word.
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
/// `TESForm::__AddChunkData` (Xbox PDB name of `00485990`; `cdecl`: chunk signature, address,
/// size).
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
/// `00401500` (`cdecl`, no arguments, `AL`): whether saved data is byte-swapped.
const SWAP_ON_SAVE: u32 = 0x0040_1500;
/// `00512810` (`ECX` = the four `ADDON_DATA` bytes): swaps their byte order.
const SWAP_ADDON_DATA: u32 = 0x0051_2810;
/// The size of the `ADDON_DATA` bytes saved in the `DNAM` chunk.
const ADDON_DATA_SIZE: u32 = 4;

// Typed from 004f8c90
/// `BGSAddonNode::InitItem` (Xbox PDB): unless `004013e0` answers true, initializes the model
/// (`TESModelTextureSwap::InitItem`, `0048aa80`), resolves the sound form id at `pSound` (the id
/// adjusted to the node's file, then looked up and cast; a warning with the node's name, vtable
/// +0x130, when nothing is found) and calls `00484ab0(1)`.
pub fn bgs_addon_node_init_item(e: &mut Engine, this: Ptr) {
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_aa80, &args![this.addr() + MODEL_TEXTURE_SWAP, this]);
    let sound = e.mem.u32(this.addr() + SOUND);
    if sound != 0 {
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), sound);
            let file = e.call(FORM_GET_FILE, &args![this, 0xffff_ffffu32]).u32();
            e.call(FORM_ADD_COMPILE_INDEX, &args![slot, file]);
            e.mem.u32(slot.addr())
        });
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let cast = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_SOUND, 0u32],
            )
            .u32();
        e.mem.set_u32(this.addr() + SOUND, cast);
        if e.mem.u32(this.addr() + SOUND) == 0 {
            let name = e.vcall(this.addr(), 0x130, &args![]).u32();
            e.call(WARNING, &args![MISSING_SOUND_FORMAT, id, name]);
        }
    }
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 004f8d50
/// The node's record reader (`RET 4`: the `TESFile`): false unless the record's form type byte is
/// `'X'`; otherwise `TESForm::LoadForm` (`00485110`) and each chunk in turn: `EDID` (vtable +0x134
/// with the text), `OBND` (vtable +0xE0 with the file), `MODL`/`MODT`/`MODD`/`MOSD`
/// (`TESModel::LoadModelChunk`, `004892d0`), `MODS` (the texture swaps, `0048a7b0`), `DATA`
/// (`iIndex`), `SNAM` (the sound's form id) and `DNAM` (`Data`, word-swapped by `00512810` when
/// the file asks; then, if `00448bf0` answers true, the next master particle system index).
/// Returns true.
///
/// The `/GS` stack cookie check (`00ec408c`) is not translated.
pub fn fn_004f8d50(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let form_type = e.call(FILE_FORM_TYPE, &args![file]).u8();
    if form_type != 0x58 {
        return false;
    }
    e.call(0x0048_5110, &args![this, file]);
    loop {
        let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_MODL | CHUNK_MODT | CHUNK_MODD | CHUNK_MOSD => {
                let model = if this.is_null() {
                    0
                } else {
                    this.addr() + MODEL_TEXTURE_SWAP
                };
                e.call(0x0048_92d0, &args![model, file]);
            }
            CHUNK_EDID => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    e.call(FILE_CHUNK_DATA_SIZED, &args![file, text, 0x200u32]);
                    e.vcall(this.addr(), 0x134, &args![text]);
                });
            }
            CHUNK_DATA => {
                e.call(FILE_CHUNK_DATA, &args![file, this.addr() + INDEX]);
            }
            CHUNK_OBND => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            CHUNK_MODS => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, data| {
                    e.call(FILE_CHUNK_DATA_SIZED, &args![file, data, size]);
                    let word = e.call(FILE_TEXTURE_SWAP_WORD, &args![file]).u16();
                    e.call(
                        0x0048_a7b0,
                        &args![
                            this.addr() + MODEL_TEXTURE_SWAP,
                            data,
                            size,
                            u32::from(word)
                        ],
                    );
                });
            }
            CHUNK_DNAM => {
                e.call(
                    FILE_CHUNK_DATA_SIZED,
                    &args![file, this.addr() + DATA, 4u32],
                );
                if e.call(FILE_SWAPS_ENDIAN, &args![file]).bool() {
                    e.call(SWAP_ADDON_DATA, &args![this.addr() + DATA]);
                }
                if e.call(0x0044_8bf0, &args![this]).bool() {
                    let index = e.global::<u32>(MASTER_PARTICLE_SYSTEM_COUNT);
                    e.mem.set_u32(this.addr() + MASTER_INDEX, index);
                    let count = e.global::<u32>(MASTER_PARTICLE_SYSTEM_COUNT);
                    e.set_global(MASTER_PARTICLE_SYSTEM_COUNT, count.wrapping_add(1));
                }
            }
            CHUNK_SNAM => {
                let id = e.with_stack(4, |e, slot| {
                    e.call(FILE_CHUNK_DATA, &args![file, slot]);
                    e.mem.u32(slot.addr())
                });
                e.mem.set_u32(this.addr() + SOUND, id);
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 004f8fe0
/// `BGSAddonNode::Save` (Xbox PDB; `thiscall`, no stack word): starts the form record, saves the
/// model (`MODL`, `MODT`, `MODS`), the index (`DATA`), the sound's form id (`SNAM`, only when a
/// sound is set), then the four `ADDON_DATA` bytes (`DNAM`), byte swapped before and swapped back
/// after when `00401500` says so, and closes the record.
pub fn bgs_addon_node_save(e: &mut Engine, this: Ptr) {
    e.call(FORM_START_FORM, &args![this]);
    e.call(
        MODEL_TEXTURE_SWAP_SAVE,
        &args![
            this.addr() + MODEL_TEXTURE_SWAP,
            CHUNK_MODL,
            CHUNK_MODT,
            CHUNK_MODS
        ],
    );
    let index = e.mem.u32(this.addr() + INDEX);
    e.call(ADD_CHUNK_WORD, &args![CHUNK_DATA, index]);
    let sound = e.mem.u32(this.addr() + SOUND);
    if sound != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        e.call(ADD_CHUNK_WORD, &args![CHUNK_SNAM, id]);
    }
    let data = this.addr() + DATA;
    if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
        e.call(SWAP_ADDON_DATA, &args![data]);
    }
    e.call(ADD_CHUNK_DATA, &args![CHUNK_DNAM, data, ADDON_DATA_SIZE]);
    if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
        e.call(SWAP_ADDON_DATA, &args![data]);
    }
    e.call(FORM_CLOSE_FORM, &args![this]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_8c90, bgs_addon_node_init_item(Ptr)),
        entry!(0x004f_8d50, fn_004f8d50(Ptr, Ptr) -> bool),
        entry!(0x004f_8fe0, bgs_addon_node_save(Ptr)),
    ]
}
