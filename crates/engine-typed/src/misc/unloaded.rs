//! `BGSUnloadedFormBuffer` (Xbox PDB, 4 bytes): one heap block `pBuffer`, a two-byte header
//! (byte 0 carries the size type in its top two bits, byte 1 a version), then the data size in
//! the size type's encoding, then the data.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `BGSUnloadedFormBuffer` (Xbox PDB), 4 bytes.
    pub struct BGSUnloadedFormBuffer / BGSUnloadedFormBufferImage: 0x04 {
        0x00 pBuffer: u32,
    }
}

/// `operator new` (`00401000`, cdecl `(size)`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00401460` (cdecl `(destination, source, count)`).
const COPY: u32 = 0x0040_1460;
/// `00864450` (thiscall, no stack words): initializes the 9-byte record `Save` and `Load` keep
/// on the stack.
const RECORD_INITIALIZER: u32 = 0x0086_4450;
/// `00864520` (thiscall on a header byte): the byte shifted right by 6, the size type.
const HEADER_SIZE_TYPE: u32 = 0x0086_4520;
/// `00865aa0` (thiscall `(header, size_type)`, `RET 4`).
const HEADER_SET_SIZE_TYPE: u32 = 0x0086_5aa0;
/// `BGSSaveLoadFormInfo::SetFormType` (`00853670`, thiscall `(header, form_type)`).
const HEADER_SET_FORM_TYPE: u32 = 0x0085_3670;
/// `00853640` (thiscall): the table word for the low six bits of the byte at `this`.
const FORM_TYPE_OF: u32 = 0x0085_3640;
/// `BGSNumericIDIndex::SetNumericID` (`00853570`, thiscall `(record, id)`).
const SET_NUMERIC_ID: u32 = 0x0085_3570;
/// `BGSSaveLoadFile::Write` / `Read` (`00846330` / `00846300`, thiscall `(file, data, count)`).
const FILE_WRITE: u32 = 0x0084_6330;
const FILE_READ: u32 = 0x0084_6300;
/// `GetSizeTypeForSize` (`00845d40`, cdecl `(size)`).
const SIZE_TYPE_FOR_SIZE: u32 = 0x0084_5d40;
/// `GetSizeTypeSize` (`00845d70`, cdecl `(size_type)`).
const SIZE_TYPE_SIZE: u32 = 0x0084_5d70;
/// `SaveGameSizeToFile` (`00845d80`, cdecl `(file, size, size_type)`).
const SAVE_SIZE_TO_FILE: u32 = 0x0084_5d80;
/// `SaveGameSizeToBuffer` (`00845de0`, cdecl `(buffer, size, size_type)`).
const SAVE_SIZE_TO_BUFFER: u32 = 0x0084_5de0;
/// `LoadGameSizeFromFile` (`00845e50`, cdecl `(file, &size, size_type)`), answers the bytes the
/// size took.
const LOAD_SIZE_FROM_FILE: u32 = 0x0084_5e50;
/// `LoadGameSizeFromBuffer` (`00845ee0`, cdecl `(buffer, &size, size_type)`), the same.
const LOAD_SIZE_FROM_BUFFER: u32 = 0x0084_5ee0;
/// `BGSLoadFormBuffer::BGSLoadFormBuffer` (`008643b0`, thiscall, no stack words).
const LOAD_FORM_BUFFER_CONSTRUCTOR: u32 = 0x0086_43b0;
/// `BGSLoadGameBuffer::SetBuffer` (`008647f0`, thiscall `(buffer, total_size, offset)`).
const LOAD_GAME_BUFFER_SET_BUFFER: u32 = 0x0086_47f0;
/// `0084b450` (thiscall on a `BGSUnloadedFormBuffer`): the byte at `pBuffer + 1`.
const VERSION_BYTE: u32 = 0x0084_b450;
/// `008a8150` (thiscall `(load_form_buffer, byte)`, `RET 4`).
const LOAD_FORM_BUFFER_SET_BYTE: u32 = 0x008a_8150;
/// `BGSLoadFormBuffer::GetVersion` (`008a81c0`, thiscall, byte result).
const LOAD_FORM_BUFFER_GET_VERSION: u32 = 0x008a_81c0;

fn buffer(e: &Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    e.get(this, BGSUnloadedFormBuffer::pBuffer)
}

// Typed from 00537e90
/// `BGSUnloadedFormBuffer::BGSUnloadedFormBuffer` (Xbox PDB): stores `buffer` in `pBuffer`.
pub fn bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    buffer: u32,
) {
    e.set(this, BGSUnloadedFormBuffer::pBuffer, buffer);
}

// Typed from 00866200
/// `BGSUnloadedFormBuffer::Save` (Xbox PDB): writes a 9-byte record to `file` (initialized by
/// `00864450`, numeric id set from `id`, `word` at +3, the buffer's two header bytes at +7 and
/// +8), then the data size (`SaveGameSizeToFile`, in the header's size type) and, if it is not
/// zero, the data.
pub fn bgs_unloaded_form_buffer_save(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    file: u32,
    id: u32,
    word: u32,
) {
    let header = buffer(e, this);
    let mut data = header.wrapping_add(2);
    // The frame from EBP-0x20: the record at -0x1c, the size at -0x8.
    e.with_stack(0x20, |e, frame| {
        let record = frame.addr() + 4;
        let size = frame.addr() + 0x18;
        e.call(RECORD_INITIALIZER, &args![record]);
        e.call(SET_NUMERIC_ID, &args![record, id]);
        e.mem.set_u32(record + 3, word);
        let first = e.mem.u8(header);
        e.mem.set_u8(record + 7, first);
        let second = e.mem.u8(header.wrapping_add(1));
        e.mem.set_u8(record + 8, second);
        e.call(FILE_WRITE, &args![file, record, 9u32]);
        let size_type = e.call(HEADER_SIZE_TYPE, &args![record + 7]).u32();
        e.mem.set_u32(size, 0);
        let taken = e
            .call(LOAD_SIZE_FROM_BUFFER, &args![data, size, size_type])
            .u32();
        data = taken.wrapping_add(data);
        let count = e.mem.u32(size);
        e.call(SAVE_SIZE_TO_FILE, &args![file, count, size_type]);
        if count != 0 {
            e.call(FILE_WRITE, &args![file, data, count]);
        }
    });
}

// Typed from 008662c0
/// `BGSUnloadedFormBuffer::Load` (Xbox PDB): reads the 9-byte record `Save` writes and the data
/// size from `file`, allocates `size + 2 + size bytes`, stores the record's bytes +7 and +8 as
/// the header, the size after it and, if it is not zero, reads the data behind that.
pub fn bgs_unloaded_form_buffer_load(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>, file: u32) {
    // The frame from EBP-0x2c: the record at -0x24, the size at -0x4.
    e.with_stack(0x2c, |e, frame| {
        let record = frame.addr() + 8;
        let size = frame.addr() + 0x28;
        e.call(RECORD_INITIALIZER, &args![record]);
        e.call(FILE_READ, &args![file, record, 9u32]);
        let size_type = e.call(HEADER_SIZE_TYPE, &args![record + 7]).u32();
        e.mem.set_u32(size, 0);
        let taken = e
            .call(LOAD_SIZE_FROM_FILE, &args![file, size, size_type])
            .u32();
        let count = e.mem.u32(size);
        let total = count.wrapping_add(taken).wrapping_add(2);
        let block = e.call(OPERATOR_NEW, &args![total]).u32();
        e.set(this, BGSUnloadedFormBuffer::pBuffer, block);
        let header = buffer(e, this);
        let second = e.mem.u8(record + 8);
        e.mem.set_u8(header.wrapping_add(1), second);
        let first = e.mem.u8(record + 7);
        e.mem.set_u8(header, first);
        let sized = header.wrapping_add(2);
        e.call(SAVE_SIZE_TO_BUFFER, &args![sized, count, size_type]);
        let data = sized.wrapping_add(taken);
        if count != 0 {
            e.call(FILE_READ, &args![file, data, count]);
        }
    });
}

// Typed from 00866390
/// `BGSUnloadedFormBuffer::GetAdvancedBuffer` (Xbox PDB): the address of the data (past the
/// header and the size), or 0 without a buffer.
pub fn bgs_unloaded_form_buffer_get_advanced_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
) -> u32 {
    let header = buffer(e, this);
    if header == 0 {
        return 0;
    }
    let size_type = e.call(HEADER_SIZE_TYPE, &args![header]).u32();
    let size_bytes = e.call(SIZE_TYPE_SIZE, &args![size_type]).u32();
    buffer(e, this).wrapping_add(size_bytes).wrapping_add(2)
}

// Typed from 008663e0
/// `BGSUnloadedFormBuffer::GetSize` (Xbox PDB): the data size stored after the header, or 0
/// without a buffer.
pub fn bgs_unloaded_form_buffer_get_size(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    if buffer(e, this) == 0 {
        return 0;
    }
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let sized = buffer(e, this).wrapping_add(2);
    e.with_stack(4, |e, size| {
        e.call(LOAD_SIZE_FROM_BUFFER, &args![sized, size, size_type]);
        e.mem.u32(size.addr())
    })
}

// Typed from 00866430
/// Unnamed in the engine map: the size type of the buffer's header (`00864520` on `pBuffer`).
pub fn fn_00866430(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    let header = buffer(e, this);
    e.call(HEADER_SIZE_TYPE, &args![header]).u32()
}

// Typed from 00866450
/// Unnamed in the engine map: the bytes of the header's size type plus 9 (the record `Save`
/// writes before the size).
pub fn fn_00866450(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let size_bytes = e.call(SIZE_TYPE_SIZE, &args![size_type]).u32();
    size_bytes.wrapping_add(9)
}

// Typed from 00866480
/// `BGSUnloadedFormBuffer::CreateLoadFormBuffer` (Xbox PDB): allocates and constructs a
/// 0x30-byte `BGSLoadFormBuffer` (null if the allocation failed), passes it the header's
/// version byte (`0084b450`, `008a8150`; both run even for a null object) and points it at this
/// buffer (`SetBuffer(pBuffer, size + offset, offset)`, the offset being 2 plus the bytes of
/// the size). Returns the new object.
pub fn bgs_unloaded_form_buffer_create_load_form_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x30u32]).u32();
    let load = if block == 0 {
        0
    } else {
        e.call(LOAD_FORM_BUFFER_CONSTRUCTOR, &args![block]).u32()
    };
    let version = e.call(VERSION_BYTE, &args![this]).u8();
    e.call(LOAD_FORM_BUFFER_SET_BYTE, &args![load, u32::from(version)]);
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let sized = buffer(e, this).wrapping_add(2);
    let (taken, count) = e.with_stack(4, |e, size| {
        let taken = e
            .call(LOAD_SIZE_FROM_BUFFER, &args![sized, size, size_type])
            .u32();
        (taken, e.mem.u32(size.addr()))
    });
    let offset = taken.wrapping_add(2);
    let header = buffer(e, this);
    e.call(
        LOAD_GAME_BUFFER_SET_BUFFER,
        &args![load, header, count.wrapping_add(offset), offset],
    );
    load
}

// Typed from 00866570
/// Unnamed in the engine map (called by `UnloadForm`): fills this buffer from a load form
/// buffer: `Initialize(data, size, form_type, version)` with the version
/// (`BGSLoadFormBuffer::GetVersion`), the form type (`008665b0`), the size (`0084e3a0`) and the
/// data (`00726070`), read in that order. `RET 4`.
pub fn fn_00866570(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>, load: u32) {
    let version = e.call(LOAD_FORM_BUFFER_GET_VERSION, &args![load]).u8();
    let form_type = typed_call!(FAMILY, 0x0086_65b0, fn_008665b0(e, Ptr::new(load)));
    let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, load));
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, load));
    typed_call!(
        FAMILY,
        0x0086_65d0,
        bgs_unloaded_form_buffer_initialize(e, this, data, size, form_type, version)
    );
}

// Typed from 008665b0
/// Unnamed in the engine map: `00853640` on `this + 0x1b` (the table word for the low six bits
/// of that byte).
pub fn fn_008665b0(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FORM_TYPE_OF, &args![this.addr().wrapping_add(0x1b)])
        .u32()
}

// Typed from 008665d0
/// `BGSUnloadedFormBuffer::Initialize` (Xbox PDB): allocates `size + 2 + size bytes`, stores
/// `version` in header byte 1, the size type for `size` and `form_type` in the header
/// (`00865aa0`, `SetFormType`), the size after the header and copies `size` bytes of `data`
/// behind it. `RET 0x10`.
pub fn bgs_unloaded_form_buffer_initialize(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    data: u32,
    size: u32,
    form_type: u32,
    version: u8,
) {
    let size_type = e.call(SIZE_TYPE_FOR_SIZE, &args![size]).u32();
    let size_bytes = e.call(SIZE_TYPE_SIZE, &args![size_type]).u32();
    let total = size.wrapping_add(size_bytes).wrapping_add(2);
    let block = e.call(OPERATOR_NEW, &args![total]).u32();
    e.set(this, BGSUnloadedFormBuffer::pBuffer, block);
    let header = buffer(e, this);
    e.mem.set_u8(header.wrapping_add(1), version);
    e.call(HEADER_SET_SIZE_TYPE, &args![header, size_type]);
    e.call(HEADER_SET_FORM_TYPE, &args![header, form_type]);
    let sized = header.wrapping_add(2);
    e.call(SAVE_SIZE_TO_BUFFER, &args![sized, size, size_type]);
    e.call(COPY, &args![sized.wrapping_add(size_bytes), data, size]);
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0053_7e90,
            bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(Ptr<BGSUnloadedFormBuffer>, u32)
        ),
        entry!(
            0x0086_6200,
            bgs_unloaded_form_buffer_save(Ptr<BGSUnloadedFormBuffer>, u32, u32, u32)
        ),
        entry!(
            0x0086_62c0,
            bgs_unloaded_form_buffer_load(Ptr<BGSUnloadedFormBuffer>, u32)
        ),
        entry!(
            0x0086_6390,
            bgs_unloaded_form_buffer_get_advanced_buffer(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(
            0x0086_63e0,
            bgs_unloaded_form_buffer_get_size(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(0x0086_6430, fn_00866430(Ptr<BGSUnloadedFormBuffer>) -> u32),
        entry!(0x0086_6450, fn_00866450(Ptr<BGSUnloadedFormBuffer>) -> u32),
        entry!(
            0x0086_6480,
            bgs_unloaded_form_buffer_create_load_form_buffer(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(0x0086_6570, fn_00866570(Ptr<BGSUnloadedFormBuffer>, u32)),
        entry!(0x0086_65b0, fn_008665b0(Ptr) -> u32),
        entry!(
            0x0086_65d0,
            bgs_unloaded_form_buffer_initialize(Ptr<BGSUnloadedFormBuffer>, u32, u32, u32, u8)
        ),
    ]
}
