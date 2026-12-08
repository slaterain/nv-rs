//! Gamebryo's memory stream, `NiMemStream` (the Xbox PDB's `NiSystem` unit `nimemstream`): its
//! constructor over the caller's buffer, destructors, `Seek`, `SetEndianSwap`, the call that takes
//! the buffer over, and the plain and byte-swapping read and write functions it stores in
//! `NiBinaryStream`'s `m_pfnRead` and `m_pfnWrite`.
//!
//! Every thread that loads or saves through a stream runs these. The heap's allocate and free, the
//! memory manager's deallocate (overridable), `memcpy`, the component byte swap and the base
//! class's constructor and destructor are called by address.
//!
//! No floats.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `NiMemStream` (Xbox PDB), 0x24 bytes: `NiBinaryStream` (vtable, absolute position, read
    /// and write functions) and the buffer.
    pub struct NiMemStream / NiMemStreamImage: 0x24 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiBinaryStream::m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `NiBinaryStream::m_pfnRead` (Xbox PDB).
        0x08 m_pfnRead: u32,
        /// `NiBinaryStream::m_pfnWrite` (Xbox PDB).
        0x0C m_pfnWrite: u32,
        /// `m_pBuffer` (Xbox PDB).
        0x10 m_pBuffer: u32,
        /// `m_uiPos` (Xbox PDB).
        0x14 m_uiPos: u32,
        /// `m_uiEnd` (Xbox PDB).
        0x18 m_uiEnd: u32,
        /// `m_uiAllocSize` (Xbox PDB).
        0x1C m_uiAllocSize: u32,
        /// `m_bUserMemory` (Xbox PDB): the buffer belongs to the caller.
        0x20 m_bUserMemory: bool,
        /// `m_bFreeze` (Xbox PDB): the buffer was taken and is not freed.
        0x21 m_bFreeze: bool,
    }
}

/// `NiBinaryStream`'s constructor (`00aa1d10`) and destructor (`00aa1d30`), `thiscall`.
const BASE_CONSTRUCTOR: u32 = 0x00aa_1d10;
const BASE_DESTRUCTOR: u32 = 0x00aa_1d30;
/// The `cdecl` allocate (size) and free (block).
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
/// The memory manager and its deallocate (`thiscall`, the block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `NiMemStream`'s vtable.
const VTABLE: u32 = 0x010a_256c;
/// The plain read and write, and the byte-swapping ones, `cdecl` with the stream first.
const READ: u32 = 0x00aa_2e60;
const WRITE: u32 = 0x00aa_2ea0;
const SWAP_READ: u32 = 0x00aa_2ec0;
const SWAP_WRITE: u32 = 0x00aa_2f20;
/// The bit of a deleting destructor's flags that frees the object.
const DELETE_FLAG: u8 = 1;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_2d30, destructor(Ptr<NiMemStream>)),
        entry!(0x00aa_2d60, take_buffer(Ptr<NiMemStream>) -> u32),
        entry!(0x00aa_2d70, seek(Ptr<NiMemStream>, i32)),
        entry!(0x00aa_2d90, scalar_deleting_destructor(Ptr<NiMemStream>, u8) -> Ptr<NiMemStream>),
        entry!(0x00aa_2dd0, write_body(Ptr<NiMemStream>, u32, u32) -> u32),
        entry!(0x00aa_2e60, read(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_2ec0, swap_read(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_2f20, swap_write(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32),
        entry!(0x00aa_2f80, set_endian_swap(Ptr<NiMemStream>, bool)),
        entry!(0x00aa_2fb0, construct(Ptr<NiMemStream>, u32, u32) -> Ptr<NiMemStream>),
    ]
}

/// The destructor's body: the vtable back, the buffer freed unless the caller owns it or took it.
fn destruct(e: &mut Engine, this: Ptr<NiMemStream>) {
    let user_memory = e.get(this, NiMemStream::m_bUserMemory);
    e.set(this, NiMemStream::m_vtable, VTABLE);
    if !user_memory && !e.get(this, NiMemStream::m_bFreeze) {
        let buffer = e.get(this, NiMemStream::m_pBuffer);
        e.call(FREE, &args![buffer]);
    }
}

// Typed from 00aa2d30
/// `NiMemStream::~NiMemStream` (`thiscall`); it jumps on to the base destructor.
pub fn destructor(e: &mut Engine, this: Ptr<NiMemStream>) {
    destruct(e, this);
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 00aa2d60
/// `NiMemStream::Str` (`thiscall`): hands the buffer to the caller, who frees it from then on.
pub fn take_buffer(e: &mut Engine, this: Ptr<NiMemStream>) -> u32 {
    let buffer = e.get(this, NiMemStream::m_pBuffer);
    e.set(this, NiMemStream::m_bFreeze, true);
    buffer
}

// Typed from 00aa2d70
/// `NiMemStream::Seek` (Xbox PDB; `thiscall`, `RET 4`): the move is refused when the new position
/// is negative as a signed word or not below `m_uiAllocSize`.
pub fn seek(e: &mut Engine, this: Ptr<NiMemStream>, offset: i32) {
    let position = e
        .get(this, NiMemStream::m_uiPos)
        .wrapping_add_signed(offset);
    if (position as i32) < 0 || position >= e.get(this, NiMemStream::m_uiAllocSize) {
        return;
    }
    e.set(this, NiMemStream::m_uiPos, position);
    e.set(this, NiMemStream::m_uiAbsoluteCurrentPos, position);
}

// Typed from 00aa2d90
/// `NiMemStream`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags byte).
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiMemStream>,
    flags: u8,
) -> Ptr<NiMemStream> {
    destruct(e, this);
    e.call(BASE_DESTRUCTOR, &args![this]);
    if flags & DELETE_FLAG != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa2dd0
/// The write `00aa2ea0` forwards to (`thiscall`, `RET 8`: source, count). A stream over user memory
/// writes nothing; one without room grows to twice its size, or to the position plus the count when
/// that is more.
pub fn write_body(e: &mut Engine, this: Ptr<NiMemStream>, source: u32, count: u32) -> u32 {
    if e.get(this, NiMemStream::m_bUserMemory) {
        return 0;
    }
    let allocated = e.get(this, NiMemStream::m_uiAllocSize);
    let room = allocated.wrapping_sub(e.get(this, NiMemStream::m_uiPos));
    if count > room {
        let size = if count > allocated.wrapping_add(room) {
            allocated.wrapping_sub(room).wrapping_add(count)
        } else {
            allocated.wrapping_add(allocated)
        };
        let grown = e.call(ALLOCATE, &args![size]).u32();
        let old = e.get(this, NiMemStream::m_pBuffer);
        let end = e.get(this, NiMemStream::m_uiEnd);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, grown, old, end)
        );
        let old = e.get(this, NiMemStream::m_pBuffer);
        e.call(FREE, &args![old]);
        e.set(this, NiMemStream::m_pBuffer, grown);
        e.set(this, NiMemStream::m_uiAllocSize, size);
    }
    let at = e
        .get(this, NiMemStream::m_pBuffer)
        .wrapping_add(e.get(this, NiMemStream::m_uiPos));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, at, source, count)
    );
    let position = e.get(this, NiMemStream::m_uiPos).wrapping_add(count);
    e.set(this, NiMemStream::m_uiPos, position);
    if position > e.get(this, NiMemStream::m_uiEnd) {
        e.set(this, NiMemStream::m_uiEnd, position);
    }
    count
}

/// Copies at most `count` bytes from the position to `destination`, moves on, answers the bytes.
fn copy_out(e: &mut Engine, this: Ptr<NiMemStream>, destination: u32, count: u32) -> u32 {
    let position = e.get(this, NiMemStream::m_uiPos);
    let copied = count.min(e.get(this, NiMemStream::m_uiEnd).wrapping_sub(position));
    let from = e.get(this, NiMemStream::m_pBuffer).wrapping_add(position);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, destination, from, copied)
    );
    let position = e.get(this, NiMemStream::m_uiPos).wrapping_add(copied);
    e.set(this, NiMemStream::m_uiPos, position);
    copied
}

// Typed from 00aa2e60
/// The plain read (`cdecl`: the stream, destination, count, and the component sizes and count it
/// does not use).
pub fn read(
    e: &mut Engine,
    this: Ptr<NiMemStream>,
    destination: u32,
    count: u32,
    _sizes: u32,
    _components: u32,
) -> u32 {
    copy_out(e, this, destination, count)
}

// Typed from 00aa2ec0
/// The byte-swapping read (`cdecl`, as the plain one): it swaps all `count` bytes of the
/// destination, even when fewer were read.
pub fn swap_read(
    e: &mut Engine,
    this: Ptr<NiMemStream>,
    destination: u32,
    count: u32,
    sizes: u32,
    components: u32,
) -> u32 {
    if count == 0 {
        return 0;
    }
    let copied = copy_out(e, this, destination, count);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1de0,
        crate::crt::ni_system::swap_components(
            e,
            Ptr::new(destination),
            count,
            Ptr::new(sizes),
            components
        )
    );
    copied
}

// Typed from 00aa2f20
/// The byte-swapping write (`cdecl`: the stream, source, count, the component sizes and count):
/// swaps a heap copy and writes that.
pub fn swap_write(
    e: &mut Engine,
    this: Ptr<NiMemStream>,
    source: u32,
    count: u32,
    sizes: u32,
    components: u32,
) -> u32 {
    if count == 0 {
        return 0;
    }
    let copy = e.call(ALLOCATE, &args![count]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, copy, source, count)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1de0,
        crate::crt::ni_system::swap_components(
            e,
            Ptr::new(copy),
            count,
            Ptr::new(sizes),
            components
        )
    );
    let written = typed_call!(FAMILY, 0x00aa_2dd0, write_body(e, this, copy, count));
    e.call(FREE, &args![copy]);
    written
}

// Typed from 00aa2f80
/// `NiMemStream::SetEndianSwap` (Xbox PDB; `thiscall`, `RET 4`).
pub fn set_endian_swap(e: &mut Engine, this: Ptr<NiMemStream>, swap: bool) {
    let (read, write) = if swap {
        (SWAP_READ, SWAP_WRITE)
    } else {
        (READ, WRITE)
    };
    e.set(this, NiMemStream::m_pfnRead, read);
    e.set(this, NiMemStream::m_pfnWrite, write);
}

// Typed from 00aa2fb0
/// `NiMemStream::NiMemStream(char*, unsigned int)` (`thiscall`, `RET 8`): a full stream over the
/// caller's buffer.
pub fn construct(
    e: &mut Engine,
    this: Ptr<NiMemStream>,
    buffer: u32,
    size: u32,
) -> Ptr<NiMemStream> {
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.set(this, NiMemStream::m_pBuffer, buffer);
    e.set(this, NiMemStream::m_uiAllocSize, size);
    e.set(this, NiMemStream::m_uiEnd, size);
    e.set(this, NiMemStream::m_vtable, VTABLE);
    e.set(this, NiMemStream::m_uiPos, 0);
    e.set(this, NiMemStream::m_bUserMemory, true);
    e.set(this, NiMemStream::m_bFreeze, false);
    e.set(this, NiMemStream::m_pfnRead, READ);
    e.set(this, NiMemStream::m_pfnWrite, WRITE);
    this
}
