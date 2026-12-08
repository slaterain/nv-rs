//! `NiStringPalette`: the palette of strings an animation's keys name, and its object lifecycle,
//! binary load and save.
//!
//! A `NiStringPalette` is a `NiObject` (its vtable and reference count) with a `char` buffer at
//! +8, its allocated size at +0xC and the end of the used part at +0x10 (Xbox PDB names, the same
//! offsets on PC). A binary stream has its position at +4 and its read and write functions at +8
//! and +0xC; `NiStream`'s input and output streams are at +0x24C and +0x250.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

image! {
    /// `NiStringPalette` (Xbox PDB), 0x14 bytes on PC (the same).
    pub struct NiStringPalette / NiStringPaletteImage: 0x14 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_pcBuffer` (Xbox PDB): `char*`.
        0x08 m_pcBuffer: u32,
        /// `m_uiAllocatedSize` (Xbox PDB).
        0x0C m_uiAllocatedSize: u32,
        /// `m_uiEndOfBuffer` (Xbox PDB).
        0x10 m_uiEndOfBuffer: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes as this unit reads it: the position and the read
    /// and write function pointers.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `m_pfnRead` (Xbox PDB).
        0x08 m_pfnRead: u32,
        /// `m_pfnWrite` (Xbox PDB).
        0x0C m_pfnWrite: u32,
    }
}

/// `NiStringPalette`'s vtable.
const VTABLE: u32 = 0x0109_832c;
/// The class's size, in the allocator's calls.
const OBJECT_SIZE: u32 = 0x14;
/// `operator new` (`cdecl`, the size), the sized delete (`cdecl`, (block, size)), the `char`
/// allocation (`cdecl`, size) and its free (`cdecl`, pointer).
const CHAR_ALLOCATE: u32 = 0x00aa_1070;
const CHAR_FREE: u32 = 0x00aa_10f0;
/// `NiObject`'s constructor (`00a5d3a0`) and destructor body (`00a5d3d0`), `thiscall` without
/// stack words; `NiObject::IsEqual` (`00a5d470`; a bool), the base `SaveBinary` (`00a89af0`)
/// and `NiObject::LoadBinary` (`00a5d610`), `thiscall` with one word.
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
/// `NiStream`'s input (+0x24C) and output (+0x250) binary streams.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;

/// One transfer through a binary stream's read (`m_pfnRead`) or write (`m_pfnWrite`) function:
/// `(binary, buffer, size, &component size, 1)` with the component size in the stack word
/// `component_word`, and the binary stream's position moved on by the answer.
fn transfer(
    e: &mut Engine,
    stream: Ptr,
    reading: bool,
    buffer: u32,
    size: u32,
    component: u32,
    component_word: u32,
) {
    let at = if reading { STREAM_INPUT } else { STREAM_OUTPUT };
    let binary = Ptr::<NiBinaryStream>::new(e.mem.u32(stream.addr().wrapping_add(at)));
    let function = if reading {
        e.get(binary, NiBinaryStream::m_pfnRead)
    } else {
        e.get(binary, NiBinaryStream::m_pfnWrite)
    };
    e.mem.set_u32(component_word, component);
    let done = e
        .call(function, &args![binary, buffer, size, component_word, 1u32])
        .u32();
    let position = e.get(binary, NiBinaryStream::m_uiAbsoluteCurrentPos);
    e.set(
        binary,
        NiBinaryStream::m_uiAbsoluteCurrentPos,
        position.wrapping_add(done),
    );
}

/// Reads from the stream being loaded (`m_pkIstr`, `m_pfnRead`).
fn stream_read(
    e: &mut Engine,
    stream: Ptr,
    buffer: u32,
    size: u32,
    component: u32,
    component_word: u32,
) {
    transfer(e, stream, true, buffer, size, component, component_word);
}

/// Writes to the stream being saved (`m_pkOstr`, `m_pfnWrite`).
fn stream_write(
    e: &mut Engine,
    stream: Ptr,
    buffer: u32,
    size: u32,
    component: u32,
    component_word: u32,
) {
    transfer(e, stream, false, buffer, size, component, component_word);
}

// Typed from 00a470c0
/// `NiStringPalette::IsEqual` (Xbox PDB; `thiscall`, the other object): `NiObject::IsEqual`,
/// the allocated sizes and buffer ends equal, then the first `m_uiAllocatedSize` bytes of the
/// two buffers equal (a word at a time, the rest byte by byte).
pub fn is_equal(e: &mut Engine, this: Ptr<NiStringPalette>, other: Ptr<NiStringPalette>) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let size = e.get(this, NiStringPalette::m_uiAllocatedSize);
    if e.get(other, NiStringPalette::m_uiAllocatedSize) != size
        || e.get(other, NiStringPalette::m_uiEndOfBuffer)
            != e.get(this, NiStringPalette::m_uiEndOfBuffer)
    {
        return false;
    }
    if size == 0 {
        return true;
    }
    let mut mine = e.get(this, NiStringPalette::m_pcBuffer);
    let mut theirs = e.get(other, NiStringPalette::m_pcBuffer);
    let mut left = size;
    while left >= 4 {
        if e.mem.u32(theirs) != e.mem.u32(mine) {
            return false;
        }
        left -= 4;
        mine = mine.wrapping_add(4);
        theirs = theirs.wrapping_add(4);
    }
    for byte in 0..left {
        if e.mem.u8(mine.wrapping_add(byte)) != e.mem.u8(theirs.wrapping_add(byte)) {
            return false;
        }
    }
    true
}

// Typed from 00a47150
/// The creation function of `NiStringPalette` (unnamed in the engine map; by its body the
/// creation function): 0x14 bytes from `operator new`; when that succeeds, the `NiObject`
/// constructor, the class's vtable and an empty buffer. Answers the object, or null.
pub fn create(e: &mut Engine) -> Ptr<NiStringPalette> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(OBJECT_CONSTRUCT, &args![block]);
    let this = Ptr::<NiStringPalette>::new(block);
    e.set(this, NiStringPalette::m_vtable, VTABLE);
    e.set(this, NiStringPalette::m_pcBuffer, 0);
    e.set(this, NiStringPalette::m_uiAllocatedSize, 0);
    e.set(this, NiStringPalette::m_uiEndOfBuffer, 0);
    this
}

// Typed from 00a47190
/// `NiStringPalette::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, the flags): the
/// vtable, the buffer freed (`00aa10f0`), the `NiObject` destructor body, and with bit 0 of
/// `flags` the sized delete of 0x14 bytes. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiStringPalette>,
    flags: u32,
) -> Ptr<NiStringPalette> {
    let buffer = e.get(this, NiStringPalette::m_pcBuffer);
    e.set(this, NiStringPalette::m_vtable, VTABLE);
    e.call(CHAR_FREE, &args![buffer]);
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a47210
/// `NiStringPalette::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base `SaveBinary`
/// (`00a89af0`), the buffer end (4 bytes, from a copy in the stream argument's own stack
/// slot), then for a non-zero end that many bytes of the buffer (component size 1), then the
/// buffer end again from the object; the component size word is the function's local.
pub fn save_binary(e: &mut Engine, this: Ptr<NiStringPalette>, stream: Ptr) {
    e.call(OBJECT_SAVE_BINARY, &args![this, stream]);
    e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let size_word = argument.wrapping_add(4);
        let end = e.get(this, NiStringPalette::m_uiEndOfBuffer);
        e.mem.set_u32(argument, end);
        stream_write(e, stream, argument, 4, 4, size_word);
        let end = e.mem.u32(argument);
        if end != 0 {
            let buffer = e.get(this, NiStringPalette::m_pcBuffer);
            stream_write(e, stream, buffer, end, 1, size_word);
        }
        stream_write(
            e,
            stream,
            this.addr()
                .wrapping_add(NiStringPalette::m_uiEndOfBuffer.off),
            4,
            4,
            size_word,
        );
    });
}

// Typed from 00a472b0
/// `NiStringPalette::LoadBinary` (Xbox PDB; `thiscall`, the stream): `NiObject::LoadBinary`,
/// the allocated size (4 bytes); for a non-zero size a buffer of that size (`00aa1070`) filled
/// from the stream (component size 1); then the buffer end (4 bytes). The component size word
/// is the stream argument's own stack slot.
pub fn load_binary(e: &mut Engine, this: Ptr<NiStringPalette>, stream: Ptr) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    e.with_stack(4, |e, slot| {
        let size_word = slot.addr();
        stream_read(
            e,
            stream,
            this.addr()
                .wrapping_add(NiStringPalette::m_uiAllocatedSize.off),
            4,
            4,
            size_word,
        );
        let size = e.get(this, NiStringPalette::m_uiAllocatedSize);
        if size != 0 {
            let buffer = e.call(CHAR_ALLOCATE, &args![size]).u32();
            let size = e.get(this, NiStringPalette::m_uiAllocatedSize);
            e.set(this, NiStringPalette::m_pcBuffer, buffer);
            stream_read(e, stream, buffer, size, 1, size_word);
        }
        stream_read(
            e,
            stream,
            this.addr()
                .wrapping_add(NiStringPalette::m_uiEndOfBuffer.off),
            4,
            4,
            size_word,
        );
    });
}
