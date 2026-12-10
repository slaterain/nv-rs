//! The memory manager's file class (`MemoryManagerFile`: an `IMemoryManagerFile` holding a
//! `BSSystemFile` at +4) and the level manager's release of freed objects.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `IMemoryManagerFile`'s vtable.
const I_MEMORY_MANAGER_FILE_VTABLE: u32 = 0x0108_3b00;
/// `MemoryManagerFile`'s vtable.
const MEMORY_MANAGER_FILE_VTABLE: u32 = 0x0108_3ae8;
/// The `BSSystemFile` at +4.
const FILE: u32 = 4;

/// `operator delete` (`00401030`, cdecl `(block)`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00b00950`: the embedded file's destructor.
const FILE_DESTRUCTOR: u32 = 0x00b0_0950;
/// `BSSystemFile::DoRead` (`008526d0`, thiscall `(file, buffer, size_low, size_high, &read)`).
const DO_READ: u32 = 0x0085_26d0;
/// `BSSystemFile::DoWrite` (`00856350`, the same shape).
const DO_WRITE: u32 = 0x0085_6350;
/// `BSSystemFile::DoGetSize` (`0065c290`, thiscall `(file, &size)`).
const DO_GET_SIZE: u32 = 0x0065_c290;
/// `BSSystemFile::DoSeek` (`008785e0`, thiscall `(file, offset_low, offset_high, mode, &position)`).
const DO_SEEK: u32 = 0x0087_85e0;

// Typed from 00878430
/// Unnamed in the engine map: the `IMemoryManagerFile` destructor's body, which stores
/// `IMemoryManagerFile`'s vtable (EAX is left holding `this`).
pub fn fn_00878430(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), I_MEMORY_MANAGER_FILE_VTABLE);
    this
}

// Typed from 00878450
/// `IMemoryManagerFile::scalar deleting destructor` (Xbox PDB): runs the destructor and frees
/// the object if bit 0 of `flags` is set. Returns `this`.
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
/// `MemoryManagerFile::scalar deleting destructor` (Xbox PDB): runs the destructor (`008784d0`)
/// and frees the object if bit 0 of `flags` is set. Returns `this`.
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
/// Unnamed in the engine map: the `IMemoryManagerFile` constructor (stores its vtable).
/// Returns `this`.
pub fn fn_008784b0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), I_MEMORY_MANAGER_FILE_VTABLE);
    this
}

// Typed from 008784d0
/// Unnamed in the engine map: the `MemoryManagerFile` destructor. Stores
/// `MemoryManagerFile`'s vtable, destroys `File` (`00b00950`), then runs the
/// `IMemoryManagerFile` part (`00878430`).
pub fn fn_008784d0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_MANAGER_FILE_VTABLE);
    e.call(FILE_DESTRUCTOR, &args![this.addr().wrapping_add(FILE)]);
    typed_call!(FAMILY, 0x0087_8430, fn_00878430(e, this));
}

// Typed from 00878530
/// `MemoryManagerFile::Read` (Xbox PDB): `File.DoRead(buffer, size)` (the size's high word 0);
/// returns the low word of the count it reports.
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
/// `MemoryManagerFile::Write` (Xbox PDB): `File.DoWrite(buffer, size)` (the size's high word 0);
/// returns the low word of the count it reports.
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
/// sign-extended to 64 bits (`CDQ`). Answers `DoSeek`'s `EAX`.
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

/// `GarbageCollector::ClearAll` (`00868d70`, cdecl, one word).
const GARBAGE_COLLECTOR_CLEAR_ALL: u32 = 0x0086_8d70;
/// `00450b80` (cdecl, one word): the object `00b5fd60` then runs on.
const TES_OBJECT_00450B80: u32 = 0x0045_0b80;
const SHADER_FREE_00B5FD60: u32 = 0x00b5_fd60;
/// `00c459d0` (cdecl, one word; `BSMain`).
const MAIN_FREE_00C459D0: u32 = 0x00c4_59d0;
/// `00651e30` and `00651f40` (no arguments; both work on the face generation manager).
const FACEGEN_FREE_00651E30: u32 = 0x0065_1e30;
const FACEGEN_FREE_00651F40: u32 = 0x0065_1f40;
/// The model loader pointer (`011c3b3c`) and `00448620` (thiscall, one word).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_FREE_00448620: u32 = 0x0044_8620;
/// The `TES` pointer (`011dea10`) and `TES::CleanUpUnusedTextures` (`00452490`).
const TES: u32 = 0x011d_ea10;
const TES_CLEAN_UP_UNUSED_TEXTURES: u32 = 0x0045_2490;

// Typed from 00878250
/// `MemoryLevelManager::FreeReleasedObjects` (Xbox PDB; cdecl, one byte):
/// `GarbageCollector::ClearAll(1)`, `00b5fd60` on `00450b80(0)`'s object, `00c459d0(0)`;
/// with `face_gen` the two face generation frees; then `00448620(1)` on the model loader and
/// `TES::CleanUpUnusedTextures(0)`.
pub fn memory_level_manager_free_released_objects(e: &mut Engine, face_gen: u8) {
    engine_core::draw_thread::finish_at(e, 0x0087_8250);
    e.call(GARBAGE_COLLECTOR_CLEAR_ALL, &args![1u32]);
    let object = e.call(TES_OBJECT_00450B80, &args![0u32]).u32();
    e.call(SHADER_FREE_00B5FD60, &args![object]);
    e.call(MAIN_FREE_00C459D0, &args![0u32]);
    if face_gen != 0 {
        e.call(FACEGEN_FREE_00651E30, &[]);
        e.call(FACEGEN_FREE_00651F40, &[]);
    }
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(MODEL_LOADER_FREE_00448620, &args![loader, 1u32]);
    let tes = e.mem.u32(TES);
    e.call(TES_CLEAN_UP_UNUSED_TEXTURES, &args![tes, 0u32]);
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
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
