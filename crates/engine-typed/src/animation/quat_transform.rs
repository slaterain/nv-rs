//! `NiQuatTransform`'s binary save and load and its viewer strings (Xbox PDB).
//!
//! The transform (0x20 bytes) has its translation at +0, its rotation (`NiQuaternion`) at +0xc with
//! the `X` at +0x10, and its scale at +0x1c; a part whose tested float is `-FLT_MAX` is unset. The
//! binary functions read and write it through a `NiStream`: the NIF file version at +0xd8, the
//! input binary stream at +0x24c and the output at +0x250. A `NiBinaryStream` has its position at
//! +4, its read function at +8 and its write function at +0xc; the read and write functions take
//! `(stream, buffer, size, &component size, count)` and answer the bytes moved.
//!
//! **Floats.** The functions do no float arithmetic: the parts are copied as words, the unset
//! marker is stored through the x87 (a signalling NaN there would come out quiet,
//! [`x87_quiet_bits`]) and the viewer strings' comparison loads each tested word through the x87
//! (a NaN is never equal, [`super::transform::unset_at`]).

use super::transform::{unset_at, unset_word, ROTATE, ROTATE_X, SCALE};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `NiStream`'s NIF file version (+0xD8), input binary stream (+0x24C) and output binary stream
/// (+0x250) (Xbox PDB names, PC offsets).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
/// A `NiBinaryStream`'s position (+4), read function (+8) and write function (+0xC).
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;
/// The first NIF version whose files no longer carry the set flags: 10.1.0.110.
const VERSION_WITHOUT_FLAGS: u32 = 0x0a01_006e;

/// `NiColor::LoadBinary` and `NiQuaternion::LoadBinary` (`thiscall`, the stream): three and four
/// floats read in place, here the translation and the rotation.
const READ_THREE_FLOATS: u32 = 0x00a5_9be0;
const READ_FOUR_FLOATS: u32 = 0x00a6_9800;
/// `NiColor::SaveBinary` and `NiQuaternion::SaveBinary` (`thiscall`, the stream): three and four
/// floats written in place, here the translation and the rotation.
const WRITE_THREE_FLOATS: u32 = 0x00a6_9780;
const WRITE_FOUR_FLOATS: u32 = 0x00a6_e4a0;
/// `NiGetViewerString` (`cdecl`, the text), its float overload (`cdecl`, (name, float)), and the
/// point's and the quaternion's `GetViewerString` (`thiscall` on the value, the name): each answers
/// a new string.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const QUATERNION_GET_VIEWER_STRING: u32 = 0x00a6_e190;
/// The viewer-string array's `SetSize` (`thiscall`, the new size) and `SetAt` (`thiscall`,
/// (index, address of the string)).
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `"NiQuatTransform"`, `"m_kTranslate"`, `"m_kRotate"` and `"m_fScale"`.
const CLASS_NAME_TEXT: u32 = 0x0109_6bbc;
const TRANSLATE_NAME_TEXT: u32 = 0x0109_6bac;
const ROTATE_NAME_TEXT: u32 = 0x0109_6ba0;
const SCALE_NAME_TEXT: u32 = 0x0109_6b94;

/// One transfer of `size` bytes through the stream's input at `stream`: `read` from it into
/// `destination`, the component-size word at `count` set to `size` first; the input's position
/// moves on by the bytes read.
fn read_bytes(e: &mut Engine, stream: u32, destination: u32, size: u32, count: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    e.mem.set_u32(count, size);
    let done = e
        .call(read, &args![input, destination, size, count, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// One transfer of `size` bytes through the stream's output at `stream`: `write` from `source`,
/// the component-size word at `count` set to `size` first; the output's position moves on by the
/// bytes written.
fn write_bytes(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    e.mem.set_u32(count, size);
    let done = e
        .call(write, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(STREAM_POSITION),
        position.wrapping_add(done),
    );
}

/// The inlined `Add` of the viewer-string array (`NiTArray`: capacity +0x8, size +0xA, step
/// +0xE): `text` goes into the stack word at `slot`; when the size has reached the capacity the
/// array is grown to size + step first; then the word's address is stored at the old size
/// (`SetAt`).
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let base = strings.addr();
    let size = u32::from(e.mem.u16(base.wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(base.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(base.wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a38b60
/// `NiQuatTransform::SaveBinary` (Xbox PDB; `thiscall(transform, stream)`): the translation
/// (`00a69780`) and the rotation (`00a6e4a0`), then the 4-byte scale through the output stream,
/// the component size word (the stream argument's own stack slot) set to 4 and the byte count it
/// answers added to the output's position.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(WRITE_THREE_FLOATS, &args![this, stream]);
    e.call(WRITE_FOUR_FLOATS, &args![t.wrapping_add(ROTATE), stream]);
    e.with_stack(4, |e, slot| {
        write_bytes(e, stream.addr(), t.wrapping_add(SCALE), 4, slot.addr());
    });
}

// Typed from 00a38bb0
/// `NiQuatTransform::LoadBinary` (Xbox PDB; `thiscall(transform, stream)`): the translation
/// (`00a59be0`), the rotation (`00a69800`) and the 4-byte scale; files older than version
/// `0x0a01006e` follow with three bytes, whether the translation, the rotation and the scale are
/// set: a 0 makes that part unset (`-FLT_MAX`, `01096b8c`, stored through the x87 in its first
/// checked word).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (t, s) = (this.addr(), stream.addr());
    e.call(READ_THREE_FLOATS, &args![this, stream]);
    e.call(READ_FOUR_FLOATS, &args![t.wrapping_add(ROTATE), stream]);
    // Two stack words: the byte read and the component-size word.
    e.with_stack(8, |e, slots| {
        let byte = slots.addr();
        let count = byte.wrapping_add(4);
        read_bytes(e, s, t.wrapping_add(SCALE), 4, byte);
        if e.mem.u32(s.wrapping_add(STREAM_VERSION)) >= VERSION_WITHOUT_FLAGS {
            return;
        }
        for target in [t, t.wrapping_add(ROTATE_X), t.wrapping_add(SCALE)] {
            read_bytes(e, s, byte, 1, count);
            if e.mem.u8(byte) == 0 {
                let unset = unset_word(e);
                e.mem.set_u32(target, unset);
            }
        }
    });
}

// Typed from 00a38cb0
/// `NiQuatTransform::GetViewerStrings` (Xbox PDB; `thiscall(transform, strings)`): appends
/// `"NiQuatTransform"` to the viewer strings, then the translation's, the rotation's and the
/// scale's strings for the parts that are set (the tested word not equal to the double
/// `-FLT_MAX` at `010241b0`; a NaN is unequal, so it is listed). The scale goes to the float
/// overload through the x87 stack.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let t = this.addr();
    // Two stack words: the local the function reserves and the strings argument's own slot.
    e.with_stack(8, |e, slots| {
        let local = slots.addr();
        let argument = local.wrapping_add(4);
        let text = e.call(NI_GET_VIEWER_STRING, &args![CLASS_NAME_TEXT]).u32();
        append_viewer_string(e, strings, local, text);
        if !unset_at(e, t) {
            let text = e
                .call(POINT3_GET_VIEWER_STRING, &args![t, TRANSLATE_NAME_TEXT])
                .u32();
            append_viewer_string(e, strings, argument, text);
        }
        if !unset_at(e, t.wrapping_add(ROTATE_X)) {
            let text = e
                .call(
                    QUATERNION_GET_VIEWER_STRING,
                    &args![t.wrapping_add(ROTATE), ROTATE_NAME_TEXT],
                )
                .u32();
            append_viewer_string(e, strings, argument, text);
        }
        if !unset_at(e, t.wrapping_add(SCALE)) {
            let scale = x87_quiet_bits(e.mem.u32(t.wrapping_add(SCALE)));
            let text = e
                .call(NI_GET_VIEWER_STRING_FLOAT, &args![SCALE_NAME_TEXT, scale])
                .u32();
            append_viewer_string(e, strings, argument, text);
        }
    });
}
