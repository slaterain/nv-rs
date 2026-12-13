//! `NiParticlesData`: its creation functions, RTTI, deleting destructor, equality, binary load
//! and save, and viewer strings.

use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `NiParticlesData::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLES_DATA_RTTI: u32 = 0x011f_5ef0;

layout! {
    /// `NiParticlesData` (Xbox PDB), 0x70 bytes: the fields this unit reads and writes.
    pub struct NiParticlesData: 0x70 {
        /// `NiGeometryData::m_usVertices` (the particle count, 16 bits).
        0x08 m_usVertices: u16,
        0x20 m_pkVertex: u32,
        0x24 m_pkNormal: u32,
        0x28 m_pkColor: u32,
        0x40 m_bIsOldRotatingParticlesObject: u8,
        0x44 m_ausRenderOrder: u32,
        0x48 m_afDepths: u32,
        0x4c m_pfRadii: u32,
        0x50 m_usActive: u16,
        0x54 m_pfSizes: u32,
        0x58 m_pkRotations: u32,
        0x5c m_pfRotationAngles: u32,
        0x60 m_pkRotationAxes: u32,
        0x64 m_pucTextureIndices: u32,
        0x68 m_pkSubTextureOffsets: u32,
        0x6c m_ucSubTextureOffsetCount: u8,
    }
}

/// The memory manager singleton and its `Allocate` (`00aa3e40`, `thiscall`, one word) and
/// `Deallocate` (`00aa4060`, `thiscall`, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `00aa1070` (unnamed in the engine map; `cdecl`, one word): the block allocation
/// `LoadBinary` uses for its float and byte arrays.
const NI_ALLOC: u32 = 0x00aa_1070;
/// `NiGeometryData::LoadBinary` (`00a67ea0`).
const GEOMETRY_DATA_LOAD_BINARY: u32 = 0x00a6_7ea0;
/// `00a41770` (the morph data unit, `cdecl`, `(stream, floats, count)`): reads `count`
/// floats.
const READ_FLOATS: u32 = 0x00a4_1770;
/// `NiColorA::LoadBinary` (`00a69800`) and `NiColor::LoadBinary` (`00a59be0`), `thiscall` on
/// the element, the stream as the argument.
const COLOR_A_LOAD_BINARY: u32 = 0x00a6_9800;
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
/// `_memset` (`00ec61c0`, `cdecl`).
const MEMSET: u32 = 0x00ec_61c0;
/// The four words a rotation without data starts as (`.data`).
const DEFAULT_ROTATION: u32 = 0x011a_9ea4;
/// The `NiRTTI` record whose objects keep old rotation data.
const ROTATIONS_KEPT_RTTI: u32 = 0x011f_5f0c;
/// The object's `GetRTTI` (virtual slot 2).
const SLOT_GET_RTTI: u32 = 0x08;

/// `NiStream::m_uiNifFileVersion` +0xd8, `m_pkIstr` +0x24c, the file's user version at the
/// stream's +4, and the input stream's position (+4) and read function (+8).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_USER_VERSION: u32 = 0x04;
const STREAM_INPUT: u32 = 0x24c;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
/// `NiStream::m_pkOstr` +0x250: the output, write function at +0xc.
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// One read through the stream's read function into `buffer`: the word at `slot` is set to
/// `component` and passed as the component size; the position advances by the bytes read.
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// `MemoryManager::Allocate` of `count` elements of `size` bytes, the size all ones when the
/// product overflows.
fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32()
}

/// Copies `words` words from `from` to `to`, one at a time.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// Sets `count` floats of the array at `array_field` to 1.0 (`FLD1`/`FST`).
fn fill_ones(e: &mut Engine, this: u32, array_field: u32) {
    let mut i = 0u16;
    if i < e.mem.u16(this.wrapping_add(0x08)) {
        loop {
            let array = e.mem.u32(this.wrapping_add(array_field));
            e.mem.set_f32(array.wrapping_add(u32::from(i) * 4), 1.0);
            i = i.wrapping_add(1);
            if i >= e.mem.u16(this.wrapping_add(0x08)) {
                break;
            }
        }
    }
}

/// Runs `load` (`thiscall` on the element, the stream as the argument) on each of the
/// 16-bit-counted elements of `size` bytes in the array at `array_field`, while the index is
/// below the particle count.
fn load_elements(e: &mut Engine, this: u32, stream: u32, array_field: u32, size: u32, load: u32) {
    let mut i = 0u16;
    if i < e.mem.u16(this.wrapping_add(0x08)) {
        loop {
            let array = e.mem.u32(this.wrapping_add(array_field));
            let element = array.wrapping_add(u32::from(i).wrapping_mul(size));
            e.call(load, &args![element, stream]);
            i = i.wrapping_add(1);
            if i >= e.mem.u16(this.wrapping_add(0x08)) {
                break;
            }
        }
    }
}

/// `00aa13e0` (`cdecl`, one word): allocates a block of that size.
const ALLOCATE: u32 = 0x00aa_13e0;
/// `NiGeometryData::NiGeometryData` (Xbox PDB, `00a67c00`; `thiscall`, no stack word).
const GEOMETRY_DATA_CONSTRUCTOR: u32 = 0x00a6_7c00;
/// `NiGeometryData::SetConsistency` (Xbox PDB, `thiscall`, the consistency).
const SET_CONSISTENCY: u32 = 0x00a6_7050;
/// `NiParticlesData`'s vtable (its RTTI names `NiParticlesData`).
const NI_PARTICLES_DATA_VTABLE: u32 = 0x010a_05e4;
/// `NiGeometryData::IsEqual`, `SaveBinary` and `GetViewerStrings` (Xbox PDB, `thiscall`,
/// one stack word each).
const GEOMETRY_DATA_IS_EQUAL: u32 = 0x00a6_7840;
const GEOMETRY_DATA_SAVE_BINARY: u32 = 0x00a6_8520;
const GEOMETRY_DATA_GET_VIEWER_STRINGS: u32 = 0x00a6_88b0;
/// `NiColorA::SaveBinary` (Xbox PDB, `thiscall` on the colour, the stream).
const COLOR_A_SAVE_BINARY: u32 = 0x00a6_98a0;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word) and its pointer (`_ov10`),
/// `unsigned short` (`_ov6`) and `unsigned char` (`_ov4`) overloads (`cdecl`, name and
/// value word).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const GET_VIEWER_STRING_USHORT: u32 = 0x00a7_d490;
const GET_VIEWER_STRING_UCHAR: u32 = 0x00a7_d410;
/// `0096ad30` (`thiscall`, new capacity) and `0096ae90` (`thiscall`, index, pointer to the
/// element): the viewer-string array's set-size and set-at.
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The field names the viewer strings use.
const NAME_RADII: u32 = 0x010a_0724;
const NAME_ACTIVE: u32 = 0x010a_0718;
const NAME_SIZES: u32 = 0x010a_070c;
const NAME_ROTATIONS: u32 = 0x010a_06fc;
const NAME_ROTATION_ANGLES: u32 = 0x010a_06e8;
const NAME_ROTATION_AXES: u32 = 0x010a_06d4;
const NAME_TEXTURE_INDICES: u32 = 0x010a_06c0;
const NAME_SUB_TEXTURE_OFFSET_COUNT: u32 = 0x010a_06a4;
const NAME_SUB_TEXTURE_OFFSETS: u32 = 0x010a_068c;

/// The creation functions' body: a new particles data (0x70 bytes from `00aa13e0`;
/// `NiGeometryData`'s constructor, the vtable, every particle array and count cleared,
/// `m_bIsOldRotatingParticlesObject` cleared, the consistency set to 0, the byte at +0x3c
/// cleared), or 0 when the allocation fails.
fn new_particles_data(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![0x70u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(GEOMETRY_DATA_CONSTRUCTOR, &args![block]);
    e.mem.set_u32(block, NI_PARTICLES_DATA_VTABLE);
    e.mem.set_u32(block + 0x4c, 0);
    e.mem.set_u16(block + 0x50, 0);
    for offset in [0x54u32, 0x58, 0x5c, 0x60, 0x64] {
        e.mem.set_u32(block + offset, 0);
    }
    e.mem.set_u32(block + 0x68, 0);
    e.mem.set_u8(block + 0x6c, 0);
    e.mem.set_u8(block + 0x40, 0);
    e.call(SET_CONSISTENCY, &args![block, 0u32]);
    e.mem.set_u8(block + 0x3c, 0);
    block
}

// Typed from 00a96600
/// Unnamed in the engine map (a function Ghidra did not create; the creation function the
/// stream registers for `NiParticlesData` and `NiAutoNormalParticlesData`): a new particles
/// data ([`new_particles_data`]), or null.
pub fn create(e: &mut Engine) -> Ptr<NiParticlesData> {
    Ptr::new(new_particles_data(e))
}

// Typed from 00a96660
/// Unnamed in the engine map (a function Ghidra did not create; the creation function the
/// stream registers for `NiRotatingParticlesData`): a new particles data
/// ([`new_particles_data`]) with `m_bIsOldRotatingParticlesObject` (+0x40) set. When the
/// allocation fails the exe still writes that byte at address 0x40.
pub fn create_rotating(e: &mut Engine) -> Ptr<NiParticlesData> {
    let object = new_particles_data(e);
    e.mem.set_u8(object.wrapping_add(0x40), 1);
    Ptr::new(object)
}

// Typed from 00a967d0
/// `NiParticlesData::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLES_DATA_RTTI)
}

// Typed from 00a96a10
/// `NiParticlesData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a96800`, then the sized delete (`00aa1460`, `(this, size)`) of 0x70 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiParticlesData>,
    flags: u32,
) -> Ptr<NiParticlesData> {
    const DESTRUCTOR_BODY: u32 = 0x00a9_6800;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x70u32]);
    }
    this
}

/// Whether `count` floats at `mine` and `theirs` are all equal (`FUCOMPP` on each pair, a NaN
/// never equal), compared in order.
fn floats_equal(e: &Engine, mine: u32, theirs: u32, count: u32) -> bool {
    (0..count).all(|i| {
        let a = f32::from_bits(e.mem.u32(mine.wrapping_add(4 * i)));
        let b = f32::from_bits(e.mem.u32(theirs.wrapping_add(4 * i)));
        a == b
    })
}

// Typed from 00a96a30
/// `NiParticlesData::IsEqual` (Xbox PDB): `NiGeometryData::IsEqual`; the radii present on
/// both or neither and, when present, equal for every vertex (the vertex count, +8); the
/// same active count; the sizes and the rotations likewise present on both or neither and
/// equal for the active particles; then, only by this object's arrays (the other's are read
/// without a check), the rotation angles, rotation axes (3 floats), texture indices (bytes)
/// and the sub-texture offsets (4 floats, this object's count +0x6c) equal.
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticlesData>, other: Ptr<NiParticlesData>) -> bool {
    let mine = this.addr();
    let theirs = other.addr();
    if !e.call(GEOMETRY_DATA_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let radii = e.mem.u32(mine + 0x4c);
    if (radii != 0) != (e.mem.u32(theirs + 0x4c) != 0) {
        return false;
    }
    if radii != 0 {
        let vertices = u32::from(e.mem.u16(mine + 0x08));
        let other_radii = e.mem.u32(theirs + 0x4c);
        if !floats_equal(e, radii, other_radii, vertices) {
            return false;
        }
    }
    let active = e.mem.u16(mine + 0x50);
    if active != e.mem.u16(theirs + 0x50) {
        return false;
    }
    let active = u32::from(active);
    for (field, floats) in [(0x54u32, 1u32), (0x58, 4)] {
        let array = e.mem.u32(mine + field);
        let other_array = e.mem.u32(theirs + field);
        if (array != 0) != (other_array != 0) {
            return false;
        }
        if array != 0 && !floats_equal(e, array, other_array, active * floats) {
            return false;
        }
    }
    for (field, floats) in [(0x5cu32, 1u32), (0x60, 3)] {
        let array = e.mem.u32(mine + field);
        if array != 0 {
            let other_array = e.mem.u32(theirs + field);
            if !floats_equal(e, array, other_array, active * floats) {
                return false;
            }
        }
    }
    let indices = e.mem.u32(mine + 0x64);
    if indices != 0 {
        let other_indices = e.mem.u32(theirs + 0x64);
        for i in 0..active {
            if e.mem.u8(indices.wrapping_add(i)) != e.mem.u8(other_indices.wrapping_add(i)) {
                return false;
            }
        }
    }
    let offsets = e.mem.u32(mine + 0x68);
    if offsets != 0 {
        let count = u32::from(e.mem.u8(mine + 0x6c));
        let other_offsets = e.mem.u32(theirs + 0x68);
        if !floats_equal(e, offsets, other_offsets, count * 4) {
            return false;
        }
    }
    true
}

/// One write through the stream output's write function: `function(file, from, size, count,
/// 1)` with the word at `count` set to `count_value` first, the answer added to the file's
/// position.
fn stream_write(e: &mut Engine, stream: u32, from: u32, size: u32, count: u32, count_value: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(count, count_value);
    let bytes = e.call(write, &args![output, from, size, count, 1u32]).u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a97290
/// `NiParticlesData::SaveBinary` (Xbox PDB): `NiGeometryData::SaveBinary`, then to the
/// stream's output: a byte saying whether there are radii (kept in the low byte of the
/// stream argument's stack word), the active count (2 bytes), one byte each for sizes,
/// rotations, rotation angles, rotation axes and texture indices being present (five stack
/// bytes), the sub-texture offset count (1 byte), and each sub-texture offset
/// (`NiColorA::SaveBinary`). The byte-count word is one local, which the offset loop then
/// keeps its offset in.
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticlesData>, stream: Ptr) {
    let me = this.addr();
    let s = stream.addr();
    e.call(GEOMETRY_DATA_SAVE_BINARY, &args![this, stream]);
    e.with_stack(0x10, |e, frame| {
        // The frame's 0xc bytes of locals (the five flag bytes at +3 .. +7, the byte-count
        // word at +8) and the stream argument's word at +0xc.
        let base = frame.addr();
        let count = base + 8;
        let argument = base + 0xc;
        e.mem.set_u32(argument, s);
        e.mem.set_u8(argument, u8::from(e.mem.u32(me + 0x4c) != 0));
        stream_write(e, s, argument, 1, count, 1);
        stream_write(e, s, me + 0x50, 2, count, 2);
        for (byte, field) in [(3u32, 0x54u32), (4, 0x58), (5, 0x5c), (6, 0x60), (7, 0x64)] {
            let present = u8::from(e.mem.u32(me + field) != 0);
            e.mem.set_u8(base + byte, present);
            stream_write(e, s, base + byte, 1, count, 1);
        }
        stream_write(e, s, me + 0x6c, 1, count, 1);
        let mut i = 0u32;
        if e.mem.u8(me + 0x6c) != 0 {
            e.mem.set_u32(count, 0);
            loop {
                let offset = e.mem.u32(count);
                let color = e.mem.u32(me + 0x68).wrapping_add(offset);
                e.call(COLOR_A_SAVE_BINARY, &args![color, stream]);
                let total = u32::from(e.mem.u8(me + 0x6c));
                e.mem.set_u32(count, offset.wrapping_add(0x10));
                i += 1;
                if i >= total {
                    break;
                }
            }
        }
    });
}

/// Appends the string pointer held in the word at `slot` to the viewer-string array: when
/// the count (`m_usSize`, +0xa) is not below the capacity (`m_usMaxSize`, +8) the array first
/// grows to count + `m_usGrowBy` (+0xe, `0096ad30`); then `0096ae90` stores it at the old
/// count.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32) {
    let count = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if count >= capacity {
        let grow_by = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow_by + count]);
    }
    e.call(ARRAY_SET_AT, &args![strings, count, slot]);
}

// Typed from 00a97420
/// `NiParticlesData::GetViewerStrings` (Xbox PDB): `NiGeometryData::GetViewerStrings`, then
/// ten strings appended to `strings`: the class name (the first word of
/// `NiParticlesData::ms_RTTI`, `011f5ef0`), the radii pointer, the active count (16 bits),
/// the size, rotation, rotation angle, rotation axis and texture index pointers, the
/// sub-texture offset count (a byte) and the sub-texture offset pointer. Each string pointer
/// is kept in the `strings` argument's stack word, whose address the array's set-at
/// receives.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticlesData>, strings: Ptr) {
    let me = this.addr();
    e.call(GEOMETRY_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_PARTICLES_DATA_RTTI);
        let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        append_viewer_string(e, strings, slot);
        let items = [
            (GET_VIEWER_STRING_POINTER, NAME_RADII, 0x4cu32),
            (GET_VIEWER_STRING_USHORT, NAME_ACTIVE, 0x50),
            (GET_VIEWER_STRING_POINTER, NAME_SIZES, 0x54),
            (GET_VIEWER_STRING_POINTER, NAME_ROTATIONS, 0x58),
            (GET_VIEWER_STRING_POINTER, NAME_ROTATION_ANGLES, 0x5c),
            (GET_VIEWER_STRING_POINTER, NAME_ROTATION_AXES, 0x60),
            (GET_VIEWER_STRING_POINTER, NAME_TEXTURE_INDICES, 0x64),
            (GET_VIEWER_STRING_UCHAR, NAME_SUB_TEXTURE_OFFSET_COUNT, 0x6c),
            (GET_VIEWER_STRING_POINTER, NAME_SUB_TEXTURE_OFFSETS, 0x68),
        ];
        for (function, name, field) in items {
            let value = match function {
                GET_VIEWER_STRING_USHORT => u32::from(e.mem.u16(me + field)),
                GET_VIEWER_STRING_UCHAR => u32::from(e.mem.u8(me + field)),
                _ => e.mem.u32(me + field),
            };
            let text = e.call(function, &args![name, value]).u32();
            e.mem.set_u32(slot, text);
            append_viewer_string(e, strings, slot);
        }
    });
}

// Typed from 00a96cf0
/// `NiParticlesData::LoadBinary` (Xbox PDB), after `NiGeometryData`'s load: the radii, the
/// active count, the sizes, the rotations, the rotation angles and axes, and the texture
/// indices and sub-texture offsets, as the file versions decide (see the translation's
/// long note of 2026-12-09 in `niparticlesdata.rs` for each field's version gates).
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticlesData>, stream: Ptr) {
    e.call(GEOMETRY_DATA_LOAD_BINARY, &args![this, stream]);
    let this = this.addr();
    let stream = stream.addr();
    let version = |e: &Engine| e.mem.u32(stream.wrapping_add(STREAM_VERSION));
    let user_version = |e: &Engine| e.mem.u32(stream.wrapping_add(STREAM_USER_VERSION));
    let count = |e: &Engine| e.mem.u16(this.wrapping_add(0x08));
    // Frame: L0 +0, L1 +4, L2 +8, the argument word +0x0c.
    e.with_stack(16, |e, frame| {
        let l0 = frame.addr();
        let flag = l0 + 3;
        let l1 = l0 + 4;
        let l2 = l0 + 8;
        let argument = l0 + 0x0c;
        e.mem.set_u32(argument, stream);
        if version(e) < 0x0401_0007 {
            stream_read(e, stream, l1, 2, 2, l2);
        }
        let radii = e
            .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
            .u32();
        e.mem.set_u32(this.wrapping_add(0x4c), radii);
        if version(e) < 0x0a00_010d {
            stream_read(e, stream, l1, 4, 4, l2);
            let mut i = 0u16;
            if i < count(e) {
                loop {
                    let radii = e.mem.u32(this.wrapping_add(0x4c));
                    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(l1));
                    e.mem.set_u32(radii.wrapping_add(u32::from(i) * 4), value);
                    i = i.wrapping_add(1);
                    if i >= count(e) {
                        break;
                    }
                }
            }
        } else {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 && user_version(e) < 0x13 {
                let radii = e.mem.u32(this.wrapping_add(0x4c));
                e.call(READ_FLOATS, &args![stream, radii, u32::from(count(e))]);
            } else {
                fill_ones(e, this, 0x4c);
            }
        }
        stream_read(e, stream, this.wrapping_add(0x50), 2, 2, l2);
        if version(e) < 0x0401_0007 {
            stream_read(e, stream, this.wrapping_add(0x54), 4, 4, l2);
            let has = u8::from(e.mem.u32(this.wrapping_add(0x54)) != 0);
            e.mem.set_u8(argument, has);
        } else {
            stream_read(e, stream, argument, 1, 1, l2);
        }
        let sizes = e
            .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
            .u32();
        e.mem.set_u32(this.wrapping_add(0x54), sizes);
        if e.mem.u8(argument) != 0 && user_version(e) < 0x13 {
            let bytes = u32::from(count(e)).wrapping_mul(4);
            stream_read(e, stream, sizes, bytes, 4, l2);
        } else {
            fill_ones(e, this, 0x54);
        }
        if e.mem.u8(this.wrapping_add(0x40)) != 0 {
            if version(e) < 0x0401_0000 {
                stream_read(e, stream, this.wrapping_add(0x58), 4, 4, l2);
                let has = u8::from(e.mem.u32(this.wrapping_add(0x58)) != 0);
                e.mem.set_u8(flag, has);
            } else {
                stream_read(e, stream, flag, 1, 1, l2);
            }
            let rotations = allocate_elements(e, u32::from(count(e)), 16);
            e.mem.set_u32(this.wrapping_add(0x58), rotations);
            if e.mem.u8(flag) != 0 {
                let mut i = 0u32;
                if count(e) != 0 {
                    loop {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        e.call(
                            COLOR_A_LOAD_BINARY,
                            &args![rotations.wrapping_add(i * 16), stream],
                        );
                        i += 1;
                        if i >= u32::from(count(e)) {
                            break;
                        }
                    }
                }
            } else {
                let mut i = 0u32;
                if count(e) != 0 {
                    loop {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        let to = rotations.wrapping_add(i * 16);
                        copy_words(e, DEFAULT_ROTATION, to, 4);
                        i += 1;
                        if i >= u32::from(count(e)) {
                            break;
                        }
                    }
                }
            }
        } else if version(e) >= 0x0500_0008 {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 {
                let rotations = allocate_elements(e, u32::from(count(e)), 16);
                e.mem.set_u32(this.wrapping_add(0x58), rotations);
                if user_version(e) < 0x13 {
                    load_elements(e, this, stream, 0x58, 16, COLOR_A_LOAD_BINARY);
                }
                if version(e) <= 0x0a00_0100 {
                    let mut rtti = e.vcall(this, SLOT_GET_RTTI, &args![]).u32();
                    let mut kept = false;
                    while rtti != 0 {
                        if rtti == ROTATIONS_KEPT_RTTI {
                            kept = true;
                            break;
                        }
                        rtti = e.mem.u32(rtti.wrapping_add(4));
                    }
                    if !kept {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, rotations]);
                        e.mem.set_u32(this.wrapping_add(0x58), 0);
                    }
                }
            }
        }
        if version(e) >= 0x0a03_0005 {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 {
                let angles = e
                    .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
                    .u32();
                e.mem.set_u32(this.wrapping_add(0x5c), angles);
                if user_version(e) < 0x13 {
                    let mut i = 0u16;
                    if i < count(e) {
                        loop {
                            let angles = e.mem.u32(this.wrapping_add(0x5c));
                            let at = angles.wrapping_add(u32::from(i) * 4);
                            stream_read(e, stream, at, 4, 4, l2);
                            i = i.wrapping_add(1);
                            if i >= count(e) {
                                break;
                            }
                        }
                    }
                }
            }
            stream_read(e, stream, l1, 1, 1, l2);
            if e.mem.u8(l1) != 0 {
                let axes = allocate_elements(e, u32::from(count(e)), 12);
                e.mem.set_u32(this.wrapping_add(0x60), axes);
                if user_version(e) < 0x13 {
                    load_elements(e, this, stream, 0x60, 12, COLOR_LOAD_BINARY);
                }
            }
        }
        if user_version(e) > 0x11 {
            stream_read(e, stream, l1, 1, 1, l2);
            if e.mem.u8(l1) != 0 {
                let indices = e.call(NI_ALLOC, &args![u32::from(count(e))]).u32();
                e.mem.set_u32(this.wrapping_add(0x64), indices);
                e.call(MEMSET, &args![indices, 0u32, u32::from(count(e))]);
            }
            let offset_count = this.wrapping_add(0x6c);
            stream_read(e, stream, offset_count, 1, 1, l2);
            let offsets = e.mem.u8(offset_count);
            if offsets != 0 {
                let array = e.call(NI_ALLOC, &args![u32::from(offsets) << 4]).u32();
                e.mem.set_u32(this.wrapping_add(0x68), array);
                let mut i = 0u16;
                if e.mem.u8(offset_count) != 0 {
                    loop {
                        let array = e.mem.u32(this.wrapping_add(0x68));
                        e.call(
                            COLOR_A_LOAD_BINARY,
                            &args![array.wrapping_add(u32::from(i) << 4), stream],
                        );
                        i = i.wrapping_add(1);
                        if i >= u16::from(e.mem.u8(offset_count)) {
                            break;
                        }
                    }
                }
            }
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_6600, create() -> Ptr<NiParticlesData>),
        entry!(0x00a9_6660, create_rotating() -> Ptr<NiParticlesData>),
        entry!(
            0x00a9_6a30,
            is_equal(Ptr<NiParticlesData>, Ptr<NiParticlesData>) -> bool
        ),
        entry!(0x00a9_7290, save_binary(Ptr<NiParticlesData>, Ptr)),
        entry!(0x00a9_7420, get_viewer_strings(Ptr<NiParticlesData>, Ptr)),
        entry!(0x00a967d0, get_rtti() -> Ptr),
        entry!(
            0x00a96a10,
            scalar_deleting_destructor(Ptr<NiParticlesData>, u32) -> Ptr<NiParticlesData>
        ),
        entry!(0x00a9_6cf0, load_binary(Ptr<NiParticlesData>, Ptr)),
    ]
}
