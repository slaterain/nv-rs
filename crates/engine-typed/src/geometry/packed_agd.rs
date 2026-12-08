//! `BSPackedAdditionalGeometryData` (Xbox PDB): the additional geometry data the renderer packs into
//! one shader declaration, and its data blocks (`NiBSPackedAGDDataBlock`), whose buffers the renderer
//! (the object at `011f4748`) allocates, protects and frees through its virtual slots.

use super::layout::{PackedAdditionalGeometryData, PackedDataBlock};
use crate::shader::layout::NiTArray;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The renderer and its slots: allocate (size), protect and unprotect (buffer, size), free (buffer).
const RENDERER: u32 = 0x011f_4748;
const SLOT_ALLOCATE: u32 = 0x12c;
const SLOT_PROTECT: u32 = 0x130;
const SLOT_UNPROTECT: u32 = 0x134;
const SLOT_FREE: u32 = 0x138;
/// The memory manager and its allocate (`thiscall`: size), and `operator new` (`cdecl`: size).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The vtables of the data block and of the class, and their sizes.
const BLOCK_VTABLE: u32 = 0x0109_ded8;
const BLOCK_SIZE: u32 = 0x10;
const DATA_VTABLE: u32 = 0x0102_e1dc;
const DATA_SIZE: u32 = 0x34;
/// `NiAdditionalGeometryData`'s `IsEqual`, `SaveBinary`, `LoadBinary`, `GetViewerStrings` and
/// constructor.
const AGD_IS_EQUAL: u32 = 0x00a7_27f0;
const AGD_SAVE_BINARY: u32 = 0x00a7_3370;
const AGD_LOAD_BINARY: u32 = 0x00a7_3160;
const AGD_GET_VIEWER_STRINGS: u32 = 0x00a7_3e40;
const AGD_CONSTRUCT: u32 = 0x00a7_34c0;
/// `NiStream`'s input and output, and the binary stream's position, read and write functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_POSITION: u32 = 4;
const BINARY_READ: u32 = 8;
const BINARY_WRITE: u32 = 0xc;
/// The viewer strings' callees and texts.
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const CLASS_NAME: u32 = 0x011f_4aac;
const TEXT_SHADER_DECLARATION_INDEX: u32 = 0x0109_deec;

type This = Ptr<PackedAdditionalGeometryData>;
type Block = Ptr<PackedDataBlock>;

/// The renderer's object.
fn renderer(e: &Engine) -> u32 {
    e.mem.u32(RENDERER)
}

/// A null `buffer` means the block's own buffer and size when it owns its data.
fn own_buffer(e: &Engine, block: Block, buffer: u32, size: u32) -> (u32, u32) {
    if buffer == 0 && e.get(block, PackedDataBlock::m_bOwnData) != 0 {
        (
            e.get(block, PackedDataBlock::m_pucDataBlock),
            e.get(block, PackedDataBlock::m_uiDataBlockSize),
        )
    } else {
        (buffer, size)
    }
}

/// The protect and unprotect: the renderer's `slot` with the buffer, unless it is on the BS heap.
fn guard_buffer(e: &mut Engine, block: Block, buffer: u32, size: u32, slot: u32) {
    let (buffer, size) = own_buffer(e, block, buffer, size);
    if e.get(block, PackedDataBlock::m_bBSHeap) == 0 {
        let renderer = renderer(e);
        e.vcall(renderer, slot, &args![buffer, size]);
    }
}

/// Two 4-byte words, the declaration index then the stride, through the stream's binary at
/// `object_field` (its function at `slot`), the element size in the argument's stack word.
fn transfer_words(e: &mut Engine, this: This, stream: Ptr, object_field: u32, slot: u32) {
    e.with_stack(4, |e, size| {
        for field in [
            PackedAdditionalGeometryData::m_uiShaderDeclarationIndex,
            PackedAdditionalGeometryData::m_uiVertexStride,
        ] {
            let binary = e.mem.u32(stream.addr().wrapping_add(object_field));
            let function = e.mem.u32(binary.wrapping_add(slot));
            e.mem.set_u32(size.addr(), 4);
            let data = this.addr().wrapping_add(field.off);
            let moved = e
                .call(function, &args![binary, data, 4u32, size, 1u32])
                .u32();
            let position = e.mem.u32(binary.wrapping_add(BINARY_POSITION));
            e.mem.set_u32(
                binary.wrapping_add(BINARY_POSITION),
                position.wrapping_add(moved),
            );
        }
    });
}

/// The string word at `slot` added at the array's end (`SetSize` when full, then `SetAt`).
fn add_viewer_string(e: &mut Engine, strings: Ptr<NiTArray>, slot: u32) {
    let index = u32::from(e.get(strings, NiTArray::m_usSize));
    if index >= u32::from(e.get(strings, NiTArray::m_usMaxSize)) {
        let grow = u32::from(e.get(strings, NiTArray::m_usGrowBy));
        e.call(
            STRING_ARRAY_SET_SIZE,
            &args![strings, grow.wrapping_add(index)],
        );
    }
    e.call(STRING_ARRAY_SET_AT, &args![strings, index, slot]);
}

// Typed from 00a7f560
/// `NiBSPackedAGDDataBlock::AllocateBuffer` (Xbox PDB; a jump to the renderer's slot 0x12c with the
/// caller's size word): the buffer.
pub fn allocate_buffer(e: &mut Engine, _this: Block, size: u32) -> u32 {
    let renderer = renderer(e);
    e.vcall(renderer, SLOT_ALLOCATE, &args![size]).u32()
}

// Typed from 00a7f570
/// `NiBSPackedAGDDataBlock::ProtectBuffer` (Xbox PDB; `thiscall`, `RET 8`: buffer, size).
pub fn protect_buffer(e: &mut Engine, this: Block, buffer: u32, size: u32) {
    guard_buffer(e, this, buffer, size, SLOT_PROTECT);
}

// Typed from 00a7f5b0
/// `NiBSPackedAGDDataBlock::UnprotectBuffer` (Xbox PDB; `thiscall`, `RET 8`: buffer, size).
pub fn unprotect_buffer(e: &mut Engine, this: Block, buffer: u32, size: u32) {
    guard_buffer(e, this, buffer, size, SLOT_UNPROTECT);
}

// Typed from 00a7f5f0
/// `NiBSPackedAGDDataBlock::FreeBuffer` (Xbox PDB; a jump to the renderer's slot 0x138 with the
/// buffer written back into the caller's word): a null buffer frees the owned one.
pub fn free_buffer(e: &mut Engine, this: Block, buffer: u32) {
    let (buffer, _) = own_buffer(e, this, buffer, 0);
    let renderer = renderer(e);
    e.vcall(renderer, SLOT_FREE, &args![buffer]);
}

// Typed from 00a7f620
/// `BSPackedAdditionalGeometryData::IsEqual` (Xbox PDB; `thiscall`, `RET 4`: other): the base's
/// comparison, then the declaration index and the stride.
pub fn is_equal(e: &mut Engine, this: This, other: This) -> bool {
    if e.call(AGD_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    let index = PackedAdditionalGeometryData::m_uiShaderDeclarationIndex;
    let stride = PackedAdditionalGeometryData::m_uiVertexStride;
    e.get(this, index) == e.get(other, index) && e.get(this, stride) == e.get(other, stride)
}

// Typed from 00a7f650
/// `BSPackedAdditionalGeometryData::CreateAGDDataBlock` (Xbox PDB; plain `RET`): an empty block from
/// the memory manager, or null.
pub fn create_agd_data_block(e: &mut Engine) -> Block {
    let block = Block::new(
        e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, BLOCK_SIZE])
            .u32(),
    );
    if block.is_null() {
        return block;
    }
    e.set(block, PackedDataBlock::m_uiDataBlockSize, 0);
    e.set(block, PackedDataBlock::m_pucDataBlock, 0);
    e.set(block, PackedDataBlock::m_bOwnData, 0);
    e.set(block, PackedDataBlock::vtable, BLOCK_VTABLE);
    e.set(block, PackedDataBlock::m_bBSHeap, 0);
    block
}

// Typed from 00a7f680
/// `BSPackedAdditionalGeometryData::SaveBinary` (Xbox PDB; `thiscall`, `RET 4`: stream).
pub fn save_binary(e: &mut Engine, this: This, stream: Ptr) {
    e.call(AGD_SAVE_BINARY, &args![this, stream]);
    transfer_words(e, this, stream, STREAM_OUTPUT, BINARY_WRITE);
}

// Typed from 00a7f6e0
/// `BSPackedAdditionalGeometryData::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream).
pub fn load_binary(e: &mut Engine, this: This, stream: Ptr) {
    e.call(AGD_LOAD_BINARY, &args![this, stream]);
    transfer_words(e, this, stream, STREAM_INPUT, BINARY_READ);
}

// Typed from 00a7f740
/// The class's create function (plain `RET`): a new instance built on `NiAdditionalGeometryData`'s
/// constructor, or null.
pub fn create_object(e: &mut Engine) -> This {
    let object = This::new(e.call(OPERATOR_NEW, &args![DATA_SIZE]).u32());
    if object.is_null() {
        return object;
    }
    e.call(AGD_CONSTRUCT, &args![object]);
    e.set(object, PackedAdditionalGeometryData::vtable, DATA_VTABLE);
    e.set(
        object,
        PackedAdditionalGeometryData::m_uiShaderDeclarationIndex,
        0,
    );
    e.set(object, PackedAdditionalGeometryData::m_uiVertexStride, 0);
    object
}

// Typed from 00a7f780
/// `BSPackedAdditionalGeometryData::GetViewerStrings` (Xbox PDB; `thiscall`, `RET 4`: string
/// array): the base's strings, the class name and the declaration index, each held in the argument's
/// stack word.
pub fn get_viewer_strings(e: &mut Engine, this: This, strings: Ptr<NiTArray>) {
    e.call(AGD_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(CLASS_NAME);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        e.mem.set_u32(slot.addr(), text);
        add_viewer_string(e, strings, slot.addr());
        let index = e.get(
            this,
            PackedAdditionalGeometryData::m_uiShaderDeclarationIndex,
        );
        let text = e
            .call(
                VIEWER_STRING_UNSIGNED,
                &args![TEXT_SHADER_DECLARATION_INDEX, index],
            )
            .u32();
        e.mem.set_u32(slot.addr(), text);
        add_viewer_string(e, strings, slot.addr());
    });
}
