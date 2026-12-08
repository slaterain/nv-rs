//! The small form components in the run after `TESForm`'s unit (`run_00487050` and
//! `run_00487400`), each as the exe does it: `TESFullName`'s `FULL` chunk, copy and compare,
//! `TESHealthForm`'s constructor and destructor, the two texture folders' getters, and
//! `TESImageSpaceModifiableForm`'s constructor and save.
//!
//! **Native.** The one-line bodies the exe calls are done in place, each the body it holds
//! (checked in the exe): a file's current chunk size (`00401660`, its word at +0x25c), the base
//! component's constructor (`00402d30`, whose vtable the class's own replaces at once),
//! `TESHealthForm::InitializeDataComponent` (`00487220`, the health set to 100) and the image space
//! form's clear of its modifier (`008c6060`). The empty base destructor (`00483710`) is left out.
//! A form's id (`0084e3a0`) is the leaves' typed call, the RTTI cast the C runtime's, the string
//! compare (`00408a80`) the magic family's and the chunk writer this family's. What stays a call
//! by address: the file's chunk type and data, the string setter, and the name's text, length and
//! set.
//!
//! No floats.

use super::component_parts;
use super::{tesform, FAMILY};
use crate::{crt, magic};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESFile::GetTESChunk` (Xbox PDB) and `TESFile::GetChunkData` (buffer, maximum size, 0 for
/// none).
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_CHUNK_DATA: u32 = 0x0047_2890;
/// The file's current chunk size (`00401660`).
const FILE_CHUNK_SIZE: u32 = 0x25c;
/// The chunk `FULL`.
const CHUNK_FULL: u32 = 0x4c4c_5546;
/// The string setter at `00489100` (`thiscall`: the text, null for none).
const SET_STRING: u32 = 0x0048_9100;
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
/// The name string, a `BSStringT<char>` at +4 of `TESFullName`.
const NAME: u32 = 4;
/// The name's text (`00408da0`, the empty string `01011584` for none), its length (`0048cee0`)
/// and its set (`004037f0`: text, 0).
const NAME_TEXT: u32 = 0x0040_8da0;
const NAME_SET: u32 = 0x0040_37f0;
const HEALTH_FORM_VTABLE: u32 = 0x0101_cb94;
/// `TESHealthForm`'s health and its starting value (`TESHealthForm::InitializeDataComponent`, Xbox
/// PDB, `00487220`).
const HEALTH: u32 = 4;
const START_HEALTH: u32 = 100;
/// The texture folder name and the tree leaves' texture folder (strings in `.rdata`).
const TEXTURES_FOLDER: u32 = 0x0101_7f88;
const LEAVES_FOLDER: u32 = 0x0101_cbb0;
const IMAGE_SPACE_FORM_VTABLE: u32 = 0x0101_cbd8;
/// `TESImageSpaceModifiableForm`'s image space modifier form, cleared by the constructor's call of
/// `008c6060` (folded code: the word at +4 cleared).
const IMAGE_SPACE_MODIFIER: u32 = 4;
/// The chunk `MNAM`.
const CHUNK_MNAM: u32 = 0x4d41_4e4d;

/// `other` as a `TESFullName` (the RTTI cast from `BaseFormComponent`), or 0.
fn as_full_name(e: &mut Engine, other: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other, 0, TYPE_BASE_FORM_COMPONENT, TYPE_TES_FULL_NAME, 0)
    )
}

// Typed from 00487050
/// `TESFullName`'s `FULL` chunk read (`cdecl`: component, file): the chunk read into a stack
/// buffer of its size and set as the name, or a null name for an empty chunk. `_alloca_probe_16`
/// (`00ec5ec0`) rounds the size up to 16 bytes and saturates to all ones when that carries, so a
/// size near 4 GB overflows the stack (the engine's frame stops) before the chunk is read. The /GS
/// cookie check is not modelled.
pub fn load_full_name(e: &mut Engine, component: u32, file: u32) {
    if file == 0 || component == 0 {
        return;
    }
    if e.call(FILE_CHUNK_TYPE, &args![file]).u32() != CHUNK_FULL {
        return;
    }
    if e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE)) == 0 {
        e.call(SET_STRING, &args![component, 0u32]);
        return;
    }
    let size = e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE));
    let reserved = size.checked_add(15).map_or(u32::MAX, |padded| padded & !15);
    // The stack-full stop `with_stack`'s frame makes, before the block check's heap is asked for
    // the saturated size.
    let (base, end) = e.thread_stack();
    assert!(
        reserved < end - base,
        "game thread {}: its stack for locals ({:#x} bytes) is full",
        e.thread_index(),
        end - base
    );
    e.with_stack(reserved, |e, buffer| {
        e.call(FILE_CHUNK_DATA, &args![file, buffer, 0u32]);
        e.call(SET_STRING, &args![component, buffer]);
    });
}

// Typed from 004870f0
/// `TESFullName`'s copy (`thiscall`, `RET 4`): the other component's name, when it is a
/// `TESFullName`.
pub fn copy_full_name(e: &mut Engine, this: u32, other: u32) {
    let source = as_full_name(e, other);
    if source == 0 {
        return;
    }
    let text = e.call(NAME_TEXT, &args![source]).u32();
    e.call(NAME_SET, &args![this.wrapping_add(NAME), text, 0u32]);
}

// Typed from 00487140
/// `TESFullName`'s compare (`thiscall`, `RET 4`): true when they differ.
pub fn full_name_differs(e: &mut Engine, this: u32, other: u32) -> bool {
    let other = as_full_name(e, other);
    if other == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_cee0,
        component_parts::string_part_length(e, this)
    ) == 0
        && typed_call!(
            FAMILY,
            0x0048_cee0,
            component_parts::string_part_length(e, other)
        ) == 0
    {
        return false;
    }
    let mine = typed_call!(
        FAMILY,
        0x0048_cee0,
        component_parts::string_part_length(e, this)
    );
    if mine
        != typed_call!(
            FAMILY,
            0x0048_cee0,
            component_parts::string_part_length(e, other)
        )
    {
        return true;
    }
    let text = e.call(NAME_TEXT, &args![other]).u32();
    typed_call!(
        magic::FAMILY,
        0x0040_8a80,
        magic::effect_setting::str_cmp(e, Ptr::new(this.wrapping_add(NAME)), Ptr::new(text), false)
    ) != 0
}

// Typed from 004871d0
/// `TESHealthForm`'s constructor. Returns `this`.
pub fn construct_health_form(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, HEALTH_FORM_VTABLE);
    e.mem.set_u32(this.wrapping_add(HEALTH), START_HEALTH);
    this
}

// Typed from 00487200
/// `TESHealthForm`'s destructor.
pub fn destruct_health_form(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, HEALTH_FORM_VTABLE);
}

// Typed from 00487400
/// The `"Textures"` folder (`thiscall`, `this` unread).
pub fn textures_folder(_e: &mut Engine, _this: u32) -> u32 {
    TEXTURES_FOLDER
}

// Typed from 00487410
/// The tree leaves' texture folder (`thiscall`, `this` unread).
pub fn leaves_folder(_e: &mut Engine, _this: u32) -> u32 {
    LEAVES_FOLDER
}

// Typed from 00487420
/// `TESImageSpaceModifiableForm`'s constructor. Returns `this`.
pub fn construct_image_space_form(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, IMAGE_SPACE_FORM_VTABLE);
    e.mem.set_u32(this.wrapping_add(IMAGE_SPACE_MODIFIER), 0);
    this
}

// Typed from 00487450
/// `TESImageSpaceModifiableForm`'s record save: the modifier's id as `MNAM`, when it has one.
pub fn save_image_space_form(e: &mut Engine, this: u32) {
    let modifier = e.mem.u32(this.wrapping_add(IMAGE_SPACE_MODIFIER));
    if modifier != 0 {
        let id = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, Ptr::<()>::new(modifier))
        );
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_MNAM, id)
        );
    }
}
