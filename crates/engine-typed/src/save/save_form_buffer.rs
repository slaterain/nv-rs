//! `BGSSaveFormBuffer` (`fallout_misc/bgssaveformbuffer.rs`): the buffer a form is saved
//! through, its header setters and the size it reports.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`. Integer and pointer work only: every function
//! is exact.

use super::FAMILY;
use super::{defines, load_form_buffer, refs, save_file, savegame_buffer, structs};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};

/// `BGSSaveFormBuffer`'s fields (Xbox PDB, PC layout verified at `008659c0`).
const CHANGE_FLAGS: u32 = 0x17;
const FORM_INFO: u32 = 0x1b;
const VERSION: u32 = 0x1c;
const FORM: u32 = 0x20;
/// Size of the form header written ahead of the data.
const HEADER_SIZE: u32 = 9;

// Typed from 008659c0
/// `BGSSaveFormBuffer::BGSSaveFormBuffer` (Xbox PDB): constructs the base buffer and embedded
/// header, installs the derived vtable and clears pForm.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0086_5bd0, savegame_buffer::construct(e, this));
    e.mem.set_u32(this.addr(), 0x0108_2308);
    typed_call!(
        FAMILY,
        0x0086_4450,
        load_form_buffer::construct_header(e, this.byte_add(0x14))
    );
    e.mem.set_u32(this.addr().wrapping_add(FORM), 0);
    this
}

// Typed from 00865b40
/// `BGSSaveFormBuffer::GetReference` (Xbox PDB): virtual GetForm, then the form's reference-type
/// predicate at vtable +0xf0 when non-null.
pub fn get_reference(e: &mut Engine, this: Ptr) -> Ptr {
    let form = e.vcall(this.addr(), 0, &[]).u32();
    if form != 0 && e.vcall(form, 0xf0, &[]).bool() {
        Ptr::new(form)
    } else {
        Ptr::NULL
    }
}

// Typed from 00865b80
/// `BGSSaveFormBuffer::GetActor` (Xbox PDB): virtual GetReference, then the reference's
/// actor-type predicate at vtable +0x100 when non-null.
pub fn get_actor(e: &mut Engine, this: Ptr) -> Ptr {
    let reference = e.vcall(this.addr(), 4, &[]).u32();
    if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
        Ptr::new(reference)
    } else {
        Ptr::NULL
    }
}

// Typed from 00865a30
/// `BGSSaveFormBuffer::Save` (Xbox PDB, `thiscall`, one stack word): takes the written size,
/// its size type, stores the size type in the header's form info, writes the 9-byte header to
/// `file`, then the size in that size type and the buffer's bytes.
pub fn bgs_save_form_buffer_save(e: &mut Engine, this: Ptr, file: Ptr) {
    let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let size_type = typed_call!(
        FAMILY,
        0x0084_5d40,
        defines::get_size_type_for_size(e, size)
    );
    typed_call!(
        FAMILY,
        0x0086_5aa0,
        fn_00865aa0(e, this.byte_add(FORM_INFO), size_type)
    );
    typed_call!(
        FAMILY,
        0x0084_6330,
        save_file::file_write(e, file, this.addr().wrapping_add(0x14), HEADER_SIZE)
    );
    typed_call!(
        FAMILY,
        0x0084_5d80,
        defines::save_game_size_to_file(e, file.addr(), size, size_type)
    );
    typed_call!(
        FAMILY,
        0x0086_5c80,
        savegame_buffer::save_ov2(e, this, file, size)
    );
}

// Typed from 00865aa0
/// Stores a size type in the top two bits of the byte at `form_info` and keeps the low six.
#[allow(clippy::cast_possible_truncation)] // The form info byte, as the exe stores it.
pub fn fn_00865aa0(e: &mut Engine, form_info: Ptr, size_type: u32) {
    let current = u32::from(e.mem.u8(form_info.addr()));
    e.mem.set_u8(
        form_info.addr(),
        ((current & 0x3f) | (size_type << 6)) as u8,
    );
}

// Typed from 00865ad0
/// Fills the buffer's 9-byte header: the form id index, the change flags word at +0x17, the form
/// type and the version byte at +0x1c.
pub fn fn_00865ad0(
    e: &mut Engine,
    this: Ptr,
    form_id_index: u32,
    change_flags: u32,
    form_type: u32,
    version: u8,
) {
    typed_call!(
        FAMILY,
        0x0085_3570,
        refs::set_numeric_id(e, this.byte_add(0x14), form_id_index)
    );
    e.mem
        .set_u32(this.addr().wrapping_add(CHANGE_FLAGS), change_flags);
    typed_call!(
        FAMILY,
        0x0085_3670,
        structs::bgs_save_load_form_info_set_form_type(e, this.byte_add(FORM_INFO), form_type)
    );
    e.mem.set_u8(this.addr().wrapping_add(VERSION), version);
}

// Typed from 00865b10
/// `BGSSaveFormBuffer::GetOverhead` (Xbox PDB): the size of the header (9) plus the bytes the
/// size takes in its size type.
pub fn bgs_save_form_buffer_get_overhead(e: &mut Engine, this: Ptr) -> i32 {
    let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let size_type = typed_call!(
        FAMILY,
        0x0084_5d40,
        defines::get_size_type_for_size(e, size)
    );
    typed_call!(
        FAMILY,
        0x0084_5d70,
        defines::get_size_type_size(e, size_type)
    ) as i32
        + HEADER_SIZE as i32
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_59c0, construct(Ptr) -> Ptr),
        entry!(0x0086_5b40, get_reference(Ptr) -> Ptr),
        entry!(0x0086_5b80, get_actor(Ptr) -> Ptr),
        entry!(0x0086_5a30, bgs_save_form_buffer_save(Ptr, Ptr)),
        entry!(0x0086_5aa0, fn_00865aa0(Ptr, u32)),
        entry!(0x0086_5ad0, fn_00865ad0(Ptr, u32, u32, u32, u8)),
        entry!(0x0086_5b10, bgs_save_form_buffer_get_overhead(Ptr) -> i32),
    ]
}
