//! `BGSLoadFormBuffer` (`fallout_misc/bgsloadformbuffer.rs`): the constructor and the packed
//! header, the lazy form lookup, the file reads and the version getter.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`. Integer and pointer work only: every function
//! is exact.

use super::FAMILY;
use super::{defines, load_game_buffer, refs, save_file};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BGSLoadFormBuffer`'s fields (Xbox PDB; the PC constructor confirms size 0x30).
const FORM_ID: u32 = 0x10;
const SIZE: u32 = 0x20;
const FORM: u32 = 0x24;
const FLAGS: u32 = 0x28;

// Typed from 008643b0
/// Constructs the base, derived header and flags, retaining header padding.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0086_46b0, load_game_buffer::construct(e, this));
    e.mem.set_u32(this.addr(), 0x0108_2028);
    e.mem.set_u32(this.addr().wrapping_add(FORM_ID), 0);
    typed_call!(
        FAMILY,
        0x0086_4450,
        construct_header(e, this.byte_add(0x14))
    );
    e.mem.set_u32(this.addr().wrapping_add(SIZE), 0);
    e.mem.set_u32(this.addr().wrapping_add(FORM), 0);
    e.mem.set_u32(this.addr().wrapping_add(FLAGS), 0);
    e.call(0x0044_dee0, &args![this.addr().wrapping_add(0x2c)]);
    this
}

// Typed from 00864450
/// Constructs `BGSSaveLoadFormHeader` (Xbox PDB), a nine-byte packed header: three-byte
/// FormIDIndex, iChangeFlags at +3, FormInfo at +7, cVersion at +8.
pub fn construct_header(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0084_eaf0, refs::index_new(e, this));
    e.call(0x0044_dee0, &args![this.addr().wrapping_add(3)]);
    typed_call!(
        FAMILY,
        0x0086_4490,
        construct_form_info(e, this.byte_add(7))
    );
    e.mem.set_u8(this.addr().wrapping_add(8), 0);
    this
}

// Typed from 00864490
/// Clears only the header FormInfo byte (Xbox PDB) and returns the receiver.
pub fn construct_form_info(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr(), 0);
    this
}

// Typed from 00864520
/// The top two bits of the byte at `this` (`byte >> 6`, 0 to 3).
pub fn fn_00864520(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr())) >> 6
}

// Typed from 008644b0
/// `BGSLoadFormBuffer::LoadHeader` (Xbox PDB; `thiscall`, `RET 4`: the file): reads the
/// nine-byte header into +0x14, takes the form id from it and reads `iSize` with the size type
/// of the FormInfo byte. Answers the bytes the size read took, or -1 when that count differs
/// from the size read.
pub fn bgs_load_form_buffer_load_header(e: &mut Engine, this: Ptr, file: u32) -> i32 {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0084_6300,
        save_file::file_read(e, Ptr::new(file), base.wrapping_add(0x14), 9)
    );
    let id = typed_call!(
        FAMILY,
        0x0085_3500,
        refs::get_numeric_id(e, Ptr::new(base.wrapping_add(0x14)))
    );
    e.mem.set_u32(base.wrapping_add(FORM_ID), id);
    let size_type = typed_call!(
        FAMILY,
        0x0086_4520,
        fn_00864520(e, Ptr::new(base.wrapping_add(0x1b)))
    );
    let count = typed_call!(
        FAMILY,
        0x0084_5e50,
        defines::load_game_size_from_file(e, file, Ptr::new(base.wrapping_add(0x20)), size_type)
    );
    if count == e.mem.u32(base.wrapping_add(SIZE)) {
        count as i32
    } else {
        -1
    }
}

// Typed from 00864540
/// `BGSLoadFormBuffer::LoadDataFromFile` (Xbox PDB; `thiscall`, `RET 4`): loads `iSize` bytes
/// from the file; answers the count, or -1 when it is not `iSize`.
pub fn bgs_load_form_buffer_load_data_from_file(e: &mut Engine, this: Ptr, file: u32) -> i32 {
    let size = e.mem.u32(this.addr().wrapping_add(SIZE));
    let count = typed_call!(
        FAMILY,
        0x0086_4790,
        load_game_buffer::bgs_load_game_buffer_load_ov2(e, this, file, size)
    );
    if count == e.mem.u32(this.addr().wrapping_add(SIZE)) {
        count as i32
    } else {
        -1
    }
}

// Typed from 00864580
/// `BGSLoadFormBuffer::SkipData` (Xbox PDB; `thiscall`, `RET 8`: file, bytes already read):
/// seeks the file past the rest of the data unless nothing is left.
pub fn bgs_load_form_buffer_skip_data(e: &mut Engine, this: Ptr, file: u32, read: u32) {
    let left = e.mem.u32(this.addr().wrapping_add(SIZE)).wrapping_sub(read);
    if left != 0 {
        let left = e.mem.u32(this.addr().wrapping_add(SIZE)).wrapping_sub(read);
        typed_call!(
            FAMILY,
            0x0084_6490,
            save_file::seek_current(e, Ptr::new(file), left)
        );
    }
}

// Typed from 008645b0
/// `BGSLoadFormBuffer::GetForm` (Xbox PDB): lazily resolves the form ID when flag mask 2
/// allows lookup, then returns the current cached form.
pub fn get_form(e: &mut Engine, this: Ptr) -> Ptr {
    if e.mem.u32(this.addr().wrapping_add(FORM)) == 0
        && typed_call!(FAMILY, 0x0086_45f0, allows_lookup(e, this)) != 0
    {
        let id = e.mem.u32(this.addr().wrapping_add(FORM_ID));
        let form = e.call(0x0048_39c0, &args![id]).ptr::<()>();
        e.mem.set_u32(this.addr().wrapping_add(FORM), form.addr());
    }
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FORM)))
}

// Typed from 008645f0
/// Tests mask 2 in the flags word.
pub fn allows_lookup(e: &mut Engine, this: Ptr) -> u8 {
    u8::from(e.mem.u32(this.addr().wrapping_add(FLAGS)) & 2 != 0)
}

// Typed from 00864610
/// Virtual GetForm, followed by the form's reference predicate (low byte).
pub fn get_reference(e: &mut Engine, this: Ptr) -> Ptr {
    let form = e.vcall(this.addr(), 4, &args![]).u32();
    if form != 0 && e.vcall(form, 0xf0, &args![]).u8() != 0 {
        Ptr::new(form)
    } else {
        Ptr::NULL
    }
}

// Typed from 00864660
/// Virtual GetReference, followed by the reference's actor predicate.
pub fn get_actor(e: &mut Engine, this: Ptr) -> Ptr {
    let reference = e.vcall(this.addr(), 8, &args![]).u32();
    if reference != 0 && e.vcall(reference, 0x100, &args![]).u8() != 0 {
        Ptr::new(reference)
    } else {
        Ptr::NULL
    }
}

// Typed from 008a81c0
/// `BGSLoadFormBuffer::GetVersion` (Xbox PDB): reads the packed header's version byte.
pub fn get_version(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x1c))
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_43b0, construct(Ptr) -> Ptr),
        entry!(0x0086_4450, construct_header(Ptr) -> Ptr),
        entry!(0x0086_4490, construct_form_info(Ptr) -> Ptr),
        entry!(0x0086_4520, fn_00864520(Ptr) -> u32),
        entry!(0x0086_44b0, bgs_load_form_buffer_load_header(Ptr, u32) -> i32),
        entry!(
            0x0086_4540,
            bgs_load_form_buffer_load_data_from_file(Ptr, u32) -> i32
        ),
        entry!(0x0086_4580, bgs_load_form_buffer_skip_data(Ptr, u32, u32)),
        entry!(0x0086_45b0, get_form(Ptr) -> Ptr),
        entry!(0x0086_45f0, allows_lookup(Ptr) -> u8),
        entry!(0x0086_4610, get_reference(Ptr) -> Ptr),
        entry!(0x0086_4660, get_actor(Ptr) -> Ptr),
        entry!(0x008a_81c0, get_version(Ptr) -> u8),
    ]
}
