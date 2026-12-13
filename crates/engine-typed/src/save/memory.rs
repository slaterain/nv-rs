//! The memory manager's save-side helpers (`fallout_misc/memorylevelmanager.rs` and
//! `memorymanagerfile.rs`): the release of objects on the drawing thread's join, and the file
//! memory manager's constructors, destructors and read/write/size/seek forwards.
//!
//! Each function keeps the translation's body and call structure: a callee this family holds
//! goes through `typed_call!`, the rest by address with `e.call`. Integer and pointer work only:
//! every function is exact.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `GarbageCollector::ClearAll`.
const GARBAGE_COLLECTOR_CLEAR_ALL: u32 = 0x0086_8d70;
/// `00450b80` (cdecl, one word) and `00b5fd60` (thiscall) on its object.
const TES_OBJECT_GET: u32 = 0x0045_0b80;
const SHADER_FREE: u32 = 0x00b5_fd60;
/// `00c459d0` (cdecl, one word).
const MAIN_FREE: u32 = 0x00c4_59d0;
/// The two face generation frees (no arguments).
const FACEGEN_FREE_FIRST: u32 = 0x0065_1e30;
const FACEGEN_FREE_SECOND: u32 = 0x0065_1f40;
/// The model loader pointer and its free.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_FREE: u32 = 0x0044_8620;
/// The `TES` pointer and its texture clean-up.
const TES: u32 = 0x011d_ea10;
const TES_CLEAN_UP_UNUSED_TEXTURES: u32 = 0x0045_2490;

// Typed from 00878250
/// `MemoryLevelManager::FreeReleasedObjects` (Xbox PDB): clears the garbage collector, frees the
/// shader and main objects, optionally the face generation, then the model loader and `TES`'s
/// unused textures.
pub fn memory_level_manager_free_released_objects(e: &mut Engine, face_gen: u8) {
    engine_core::draw_thread::finish_at(e, 0x0087_8250);
    e.call(GARBAGE_COLLECTOR_CLEAR_ALL, &args![1u32]);
    let object = e.call(TES_OBJECT_GET, &args![0u32]).u32();
    e.call(SHADER_FREE, &args![object]);
    e.call(MAIN_FREE, &args![0u32]);
    if face_gen != 0 {
        e.call(FACEGEN_FREE_FIRST, &[]);
        e.call(FACEGEN_FREE_SECOND, &[]);
    }
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(MODEL_LOADER_FREE, &args![loader, 1u32]);
    let tes = e.mem.u32(TES);
    e.call(TES_CLEAN_UP_UNUSED_TEXTURES, &args![tes, 0u32]);
}

/// `IMemoryManagerFile`'s vtable.
const I_MEMORY_MANAGER_FILE_VTABLE: u32 = 0x0108_3b00;
/// `MemoryManagerFile`'s vtable.
const MEMORY_MANAGER_FILE_VTABLE: u32 = 0x0108_3ae8;
/// `MemoryManagerFile::File`: the `BSSystemFile` at +4.
const FILE: u32 = 4;

/// `operator delete` (cdecl: block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00b00950` (thiscall on `File`): the embedded file's destructor.
const FILE_DESTRUCTOR: u32 = 0x00b0_0950;
/// `BSSystemFile::DoRead`, `DoWrite`, `DoGetSize` and `DoSeek`.
const DO_READ: u32 = 0x0085_26d0;
const DO_WRITE: u32 = 0x0085_6350;
const DO_GET_SIZE: u32 = 0x0065_c290;
const DO_SEEK: u32 = 0x0087_85e0;

// Typed from 00878430
/// The `IMemoryManagerFile` destructor's body: stores its vtable, answers `this`.
pub fn fn_00878430(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), I_MEMORY_MANAGER_FILE_VTABLE);
    this
}

// Typed from 00878450
/// `IMemoryManagerFile::scalar deleting destructor` (Xbox PDB): destroys, frees on bit 0,
/// answers `this`.
pub fn i_memory_manager_file_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0087_8430, fn_00878430(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00878480
/// `MemoryManagerFile::scalar deleting destructor` (Xbox PDB): destroys (`008784d0`), frees on
/// bit 0, answers `this`.
pub fn memory_manager_file_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0087_84d0, fn_008784d0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008784b0
/// The `IMemoryManagerFile` constructor: stores its vtable, answers `this`.
pub fn fn_008784b0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), I_MEMORY_MANAGER_FILE_VTABLE);
    this
}

// Typed from 008784d0
/// The `MemoryManagerFile` destructor: stores its vtable, destroys `File`, then runs the
/// interface part.
pub fn fn_008784d0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_MANAGER_FILE_VTABLE);
    e.call(FILE_DESTRUCTOR, &args![this.addr().wrapping_add(FILE)]);
    typed_call!(FAMILY, 0x0087_8430, fn_00878430(e, this));
}

// Typed from 00878530
/// `MemoryManagerFile::Read` (Xbox PDB): `File.DoRead(buffer, size)`, the low word of the count.
pub fn memory_manager_file_read(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    e.with_stack(8, |e, count| {
        e.call(
            DO_READ,
            &args![this.addr().wrapping_add(FILE), buffer, size, 0u32, count],
        );
        e.mem.u32(count.addr())
    })
}

// Typed from 00878560
/// `MemoryManagerFile::Write` (Xbox PDB): `File.DoWrite(buffer, size)`, the low word of the
/// count.
pub fn memory_manager_file_write(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    e.with_stack(8, |e, count| {
        e.call(
            DO_WRITE,
            &args![this.addr().wrapping_add(FILE), buffer, size, 0u32, count],
        );
        e.mem.u32(count.addr())
    })
}

// Typed from 00878590
/// `MemoryManagerFile::Size` (Xbox PDB): the low word of `File.DoGetSize`'s size.
pub fn memory_manager_file_size(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(8, |e, size| {
        e.call(DO_GET_SIZE, &args![this.addr().wrapping_add(FILE), size]);
        e.mem.u32(size.addr())
    })
}

// Typed from 008785b0
/// `MemoryManagerFile::Seek` (Xbox PDB): `File.DoSeek(offset, mode 0)` with the offset
/// sign-extended to 64 bits; answers `DoSeek`'s EAX.
pub fn memory_manager_file_seek(e: &mut Engine, this: Ptr, offset: i32) -> u32 {
    let high = (offset >> 31) as u32;
    e.with_stack(8, |e, position| {
        e.call(
            DO_SEEK,
            &args![
                this.addr().wrapping_add(FILE),
                offset as u32,
                high,
                0u32,
                position
            ],
        )
        .u32()
    })
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0087_8250, memory_level_manager_free_released_objects(u8)),
        entry!(0x0087_8430, fn_00878430(Ptr) -> Ptr),
        entry!(
            0x0087_8450,
            i_memory_manager_file_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x0087_8480,
            memory_manager_file_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0087_84b0, fn_008784b0(Ptr) -> Ptr),
        entry!(0x0087_84d0, fn_008784d0(Ptr)),
        entry!(0x0087_8530, memory_manager_file_read(Ptr, u32, u32) -> u32),
        entry!(0x0087_8560, memory_manager_file_write(Ptr, u32, u32) -> u32),
        entry!(0x0087_8590, memory_manager_file_size(Ptr) -> u32),
        entry!(0x0087_85b0, memory_manager_file_seek(Ptr, i32) -> u32),
    ]
}
