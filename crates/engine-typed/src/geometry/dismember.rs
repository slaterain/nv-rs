//! `BSDismemberSkinInstance` (Xbox PDB): the skin instance whose partitions say which body parts a
//! dismembered actor still shows. Its link, streamable registration, comparison, clone, create
//! function, load, save and viewer strings; each runs `NiSkinInstance`'s own first (by address) and
//! then reads or writes the partition array, 4 bytes a partition.

use super::layout::DismemberSkinInstance;
use super::FAMILY;
use crate::shader::layout::NiTArray;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiSkinInstance`'s `LinkObject`, `RegisterStreamables`, `IsEqual`, member copy, `LoadBinary`,
/// `SaveBinary` and `GetViewerStrings`.
const SKIN_LINK_OBJECT: u32 = 0x00a8_6380;
const SKIN_REGISTER_STREAMABLES: u32 = 0x00a8_6460;
const SKIN_IS_EQUAL: u32 = 0x00a8_64d0;
const SKIN_COPY_MEMBERS: u32 = 0x00a8_6660;
const SKIN_LOAD_BINARY: u32 = 0x00a8_6340;
const SKIN_SAVE_BINARY: u32 = 0x00a8_67a0;
const SKIN_GET_VIEWER_STRINGS: u32 = 0x00a8_6920;
/// `operator new` (`cdecl`: size), the `NiObject` constructor (`thiscall`), the `cdecl` allocate
/// (size), and the memory manager with its allocate (`thiscall`: size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const ALLOCATE: u32 = 0x00aa_1070;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// The cloning process's map lookup (`thiscall` on the map: key, address of the result word).
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// The class's virtual table and size.
const VTABLE: u32 = 0x0106_9a84;
const SIZE: u32 = 0x40;
/// The frame id a new instance starts with.
const NO_FRAME: u32 = u32::MAX;
/// A partition: its enabled byte, its state change byte and its body part word.
const PARTITION_SIZE: u32 = 4;
const PARTITION_CHANGE: u32 = 1;
const PARTITION_BODY_PART: u32 = 2;
/// The skin data's bone count.
const SKIN_DATA_BONES: u32 = 0x44;
/// `NiStream`'s input and output objects, its byte that says the items go unswapped, and the
/// binary stream's position, read function and write function.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_NO_SWAP: u32 = 0x1e4;
const BINARY_POSITION: u32 = 4;
const BINARY_READ: u32 = 8;
const BINARY_WRITE: u32 = 0xc;
/// The viewer strings' callees and texts.
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const FORMAT_BOUNDED: u32 = 0x0040_6d00;
const CLASS_NAME: u32 = 0x011f_49d8;
const TEXT_NUM_PARTITIONS: u32 = 0x0109_c7f8;
const TEXT_VISIBLE: u32 = 0x0109_c7f0;
const TEXT_STATE_CHANGE: u32 = 0x0109_c7e0;
const TEXT_EMPTY: u32 = 0x0101_1584;
const TEXT_ENABLED: u32 = 0x0109_c7d8;
const TEXT_DISABLED: u32 = 0x0109_c7cc;
const TEXT_PARTITION_FORMAT: u32 = 0x0109_c7b4;
/// The format buffer, after the string word in the frame.
const FORMAT_BUFFER_SIZE: u32 = 0x40;
const VIEWER_FRAME: u32 = 4 + FORMAT_BUFFER_SIZE;

type This = Ptr<DismemberSkinInstance>;

/// The partitions' bytes as the code asks for them: `MUL`, `SETO`, `NEG`, `OR` give all ones when
/// the product overflows.
fn partition_bytes(count: u32) -> u32 {
    count.saturating_mul(PARTITION_SIZE)
}

/// The partition `index`'s address in the array of `this`.
fn partition(e: &Engine, this: This, index: u32) -> u32 {
    let array = e.get(this, DismemberSkinInstance::pPartitionDataArray);
    array.wrapping_add(index.wrapping_mul(PARTITION_SIZE))
}

/// The constructor `00a6c7c0` inlines, in its store order.
fn construct(e: &mut Engine, object: This) {
    e.call(OBJECT_CONSTRUCTOR, &args![object]);
    e.set(object, DismemberSkinInstance::m_spSkinData, 0);
    e.set(object, DismemberSkinInstance::m_spSkinPartition, 0);
    e.set(object, DismemberSkinInstance::m_pkRootParent, 0);
    e.set(object, DismemberSkinInstance::m_ppkBones, 0);
    e.set(object, DismemberSkinInstance::m_uiFrameID, NO_FRAME);
    for field in [
        DismemberSkinInstance::unknown_1c,
        DismemberSkinInstance::unknown_20,
        DismemberSkinInstance::unknown_24,
        DismemberSkinInstance::unknown_28,
        DismemberSkinInstance::unknown_30,
    ] {
        e.set(object, field, 0);
    }
    e.set(object, DismemberSkinInstance::vtable, VTABLE);
    e.set(object, DismemberSkinInstance::uiPartitionDataArraySize, 0);
    e.set(object, DismemberSkinInstance::pPartitionDataArray, 0);
}

/// The cloning process's lookup of `key` (its map at +0) into the word at `found`.
fn clone_lookup(e: &mut Engine, cloning: Ptr, key: u32, found: Ptr) -> bool {
    let map = e.mem.u32(cloning.addr());
    e.call(CLONE_MAP_LOOKUP, &args![map, key, found]).bool()
}

/// One transfer through the binary stream at `binary` (its function at `slot`), the answer added to
/// its position.
fn transfer(e: &mut Engine, binary: u32, slot: u32, buffer: u32, bytes: u32, sizes: u32, n: u32) {
    let function = e.mem.u32(binary.wrapping_add(slot));
    let moved = e
        .call(function, &args![binary, buffer, bytes, sizes, n])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_POSITION),
        position.wrapping_add(moved),
    );
}

/// The 16-bit word at `at` byte-swapped.
fn swap_word(e: &mut Engine, at: u32) {
    let word = e.mem.u16(at);
    e.mem.set_u16(at, word.swap_bytes());
}

/// `BSWAP` of the word at `at`.
fn swap_dword(e: &mut Engine, at: u32) {
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word.swap_bytes());
}

/// The string word at `slot` added at the array's end (`SetSize` when full, then `SetAt`).
pub(super) fn add_viewer_string(e: &mut Engine, strings: Ptr<NiTArray>, slot: u32) {
    let index = u32::from(e.get(strings, NiTArray::m_usSize));
    if index >= u32::from(e.get(strings, NiTArray::m_usMaxSize)) {
        let grow = u32::from(e.get(strings, NiTArray::m_usGrowBy));
        e.call(
            STRING_ARRAY_SET_SIZE,
            &args![strings, grow.wrapping_add(index)],
        );
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(e, strings.cast(), index, Ptr::new(slot))
    );
}

// Typed from 00a6c670
/// `BSDismemberSkinInstance::LinkObject` (Xbox PDB): a jump to `NiSkinInstance::LinkObject`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(SKIN_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00a6c680
/// `BSDismemberSkinInstance::RegisterStreamables` (Xbox PDB; `thiscall`, `RET 4`: stream): the
/// base's answer byte as a boolean.
pub fn register_streamables(e: &mut Engine, this: This, stream: Ptr) -> bool {
    e.call(SKIN_REGISTER_STREAMABLES, &args![this, stream]).u8() != 0
}

// Typed from 00a6c6a0
/// `BSDismemberSkinInstance::IsEqual` (Xbox PDB; `thiscall`, `RET 4`: other): the base's
/// comparison, the partition count, then each partition's two bytes and word.
pub fn is_equal(e: &mut Engine, this: This, other: This) -> bool {
    if e.call(SKIN_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    let count = e.get(this, DismemberSkinInstance::uiPartitionDataArraySize);
    if count != e.get(other, DismemberSkinInstance::uiPartitionDataArraySize) {
        return false;
    }
    if count == 0 {
        return true;
    }
    let mut theirs = e.get(other, DismemberSkinInstance::pPartitionDataArray);
    let mut mine = e.get(this, DismemberSkinInstance::pPartitionDataArray);
    for _ in 0..count {
        if e.mem.u8(mine) != e.mem.u8(theirs)
            || e.mem.u8(mine.wrapping_add(PARTITION_CHANGE))
                != e.mem.u8(theirs.wrapping_add(PARTITION_CHANGE))
            || e.mem.u16(mine.wrapping_add(PARTITION_BODY_PART))
                != e.mem.u16(theirs.wrapping_add(PARTITION_BODY_PART))
        {
            return false;
        }
        mine = mine.wrapping_add(PARTITION_SIZE);
        theirs = theirs.wrapping_add(PARTITION_SIZE);
    }
    true
}

// Typed from 00a6c720
/// `BSDismemberSkinInstance::CopyMembers` (`thiscall`, `RET 8`: clone, cloning process): the base's
/// copy, the count, a new partition array from the memory manager (null for none) filled field by
/// field with the count read again each pass, then the visible byte.
pub fn copy_members(e: &mut Engine, this: This, clone: This, cloning: Ptr) {
    e.call(SKIN_COPY_MEMBERS, &args![this, clone, cloning]);
    let count = e.get(this, DismemberSkinInstance::uiPartitionDataArraySize);
    e.set(
        clone,
        DismemberSkinInstance::uiPartitionDataArraySize,
        count,
    );
    if e.get(this, DismemberSkinInstance::uiPartitionDataArraySize) == 0 {
        e.set(clone, DismemberSkinInstance::pPartitionDataArray, 0);
    } else {
        let count = e.get(this, DismemberSkinInstance::uiPartitionDataArraySize);
        let array = e
            .call(
                MEMORY_MANAGER_ALLOCATE,
                &args![MEMORY_MANAGER, partition_bytes(count)],
            )
            .u32();
        e.set(clone, DismemberSkinInstance::pPartitionDataArray, array);
        let mut index = 0u32;
        while index < e.get(this, DismemberSkinInstance::uiPartitionDataArraySize) {
            let value = e.mem.u8(partition(e, this, index));
            e.mem.set_u8(partition(e, clone, index), value);
            let value = e.mem.u8(partition(e, this, index) + PARTITION_CHANGE);
            e.mem
                .set_u8(partition(e, clone, index) + PARTITION_CHANGE, value);
            let value = e.mem.u16(partition(e, this, index) + PARTITION_BODY_PART);
            e.mem
                .set_u16(partition(e, clone, index) + PARTITION_BODY_PART, value);
            index += 1;
        }
    }
    let visible = e.get(this, DismemberSkinInstance::bVisiblePartitions);
    e.set(clone, DismemberSkinInstance::bVisiblePartitions, visible);
}

// Typed from 00a6c7c0
/// `BSDismemberSkinInstance::CreateClone` (Xbox PDB; `thiscall`, `RET 4`: cloning process): a new
/// instance, the members copied, then the root parent and each
/// bone mapped through the cloning process (the clone found, else the original). The bone array
/// (`00aa1070`) is sized by the skin data's bone count; the lookup's result word is cleared once.
pub fn create_clone(e: &mut Engine, this: This, cloning: Ptr) -> This {
    let block = e.call(OPERATOR_NEW, &args![SIZE]).u32();
    let clone = This::new(block);
    if block != 0 {
        construct(e, clone);
    }
    typed_call!(FAMILY, 0x00a6_c720, copy_members(e, this, clone, cloning));
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let root = e.get(this, DismemberSkinInstance::m_pkRootParent);
        let root = if clone_lookup(e, cloning, root, found) {
            e.mem.u32(found.addr())
        } else {
            e.get(this, DismemberSkinInstance::m_pkRootParent)
        };
        e.set(clone, DismemberSkinInstance::m_pkRootParent, root);
        let skin_data = e.get(this, DismemberSkinInstance::m_spSkinData);
        let bones = e.mem.u32(skin_data.wrapping_add(SKIN_DATA_BONES));
        let array = e.call(ALLOCATE, &args![bones.wrapping_mul(4)]).u32();
        e.set(clone, DismemberSkinInstance::m_ppkBones, array);
        for index in 0..bones {
            let at = index.wrapping_mul(4);
            let source = e.get(this, DismemberSkinInstance::m_ppkBones);
            let bone = e.mem.u32(source.wrapping_add(at));
            let bone = if clone_lookup(e, cloning, bone, found) {
                e.mem.u32(found.addr())
            } else {
                let source = e.get(this, DismemberSkinInstance::m_ppkBones);
                e.mem.u32(source.wrapping_add(at))
            };
            let target = e.get(clone, DismemberSkinInstance::m_ppkBones);
            e.mem.set_u32(target.wrapping_add(at), bone);
        }
    });
    clone
}

// Typed from 00a6c8a0
/// The class's create function (plain `RET`): a new constructed instance, null when `operator new`
/// fails. Its stores come in another order than [`create_clone`]'s with no call between them.
pub fn create_object(e: &mut Engine) -> This {
    let block = e.call(OPERATOR_NEW, &args![SIZE]).u32();
    let object = This::new(block);
    if block == 0 {
        return object;
    }
    e.call(OBJECT_CONSTRUCTOR, &args![object]);
    for field in [
        DismemberSkinInstance::m_spSkinData,
        DismemberSkinInstance::m_spSkinPartition,
        DismemberSkinInstance::m_pkRootParent,
        DismemberSkinInstance::m_ppkBones,
        DismemberSkinInstance::unknown_1c,
        DismemberSkinInstance::unknown_20,
        DismemberSkinInstance::unknown_24,
        DismemberSkinInstance::unknown_28,
        DismemberSkinInstance::unknown_30,
        DismemberSkinInstance::uiPartitionDataArraySize,
        DismemberSkinInstance::pPartitionDataArray,
    ] {
        e.set(object, field, 0);
    }
    e.set(object, DismemberSkinInstance::m_uiFrameID, NO_FRAME);
    e.set(object, DismemberSkinInstance::vtable, VTABLE);
    object
}

// Typed from 00a6c900
/// `BSDismemberSkinInstance::LoadBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the base's load,
/// the count (one 4-byte component), a new array from the memory manager, the partitions (sizes 1,
/// 1, 2), then the visible byte as the OR of every partition's enabled byte.
pub fn load_binary(e: &mut Engine, this: This, stream: Ptr) {
    e.call(SKIN_LOAD_BINARY, &args![this, stream]);
    let count_field = this.addr() + DismemberSkinInstance::uiPartitionDataArraySize.off;
    let input = e.mem.u32(stream.addr() + STREAM_INPUT);
    e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        transfer(e, input, BINARY_READ, count_field, 4, size.addr(), 1);
    });
    let count = e.get(this, DismemberSkinInstance::uiPartitionDataArraySize);
    let array = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, partition_bytes(count)],
        )
        .u32();
    let bytes = e
        .get(this, DismemberSkinInstance::uiPartitionDataArraySize)
        .wrapping_mul(PARTITION_SIZE);
    e.set(this, DismemberSkinInstance::pPartitionDataArray, array);
    let input = e.mem.u32(stream.addr() + STREAM_INPUT);
    e.with_stack(12, |e, sizes| {
        e.mem.set_u32(sizes.addr(), 1);
        e.mem.set_u32(sizes.addr() + 4, 1);
        e.mem.set_u32(sizes.addr() + 8, 2);
        transfer(e, input, BINARY_READ, array, bytes, sizes.addr(), 3);
    });
    e.set(this, DismemberSkinInstance::bVisiblePartitions, 0);
    let mut item = e.get(this, DismemberSkinInstance::pPartitionDataArray);
    let mut index = 0u32;
    while index < e.get(this, DismemberSkinInstance::uiPartitionDataArraySize) {
        let visible = e.get(this, DismemberSkinInstance::bVisiblePartitions) | e.mem.u8(item);
        e.set(this, DismemberSkinInstance::bVisiblePartitions, visible);
        index += 1;
        item = item.wrapping_add(PARTITION_SIZE);
    }
}

// Typed from 00a6c9c0
/// `BSDismemberSkinInstance::SaveBinary` (Xbox PDB; `thiscall`, `RET 4`: stream): the base's save,
/// the count, then the partitions as one 4-byte component. Unless the stream's byte at +0x1e4 is 1,
/// each partition is swapped before the write (its word, then `BSWAP`) and back after it. The size
/// words are the function's local and its stream argument's word.
pub fn save_binary(e: &mut Engine, this: This, stream: Ptr) {
    e.call(SKIN_SAVE_BINARY, &args![this, stream]);
    let count_field = this.addr() + DismemberSkinInstance::uiPartitionDataArraySize.off;
    let swaps = |e: &Engine| e.mem.u8(stream.addr().wrapping_add(STREAM_NO_SWAP)) != 1;
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr() + 4;
        e.mem.set_u32(argument, stream.addr());
        let output = e.mem.u32(stream.addr() + STREAM_OUTPUT);
        e.mem.set_u32(local, 4);
        transfer(e, output, BINARY_WRITE, count_field, 4, local, 1);
        if swaps(e) {
            let mut index = 0u32;
            while index < e.mem.u32(count_field) {
                swap_word(e, partition(e, this, index) + PARTITION_BODY_PART);
                swap_dword(e, partition(e, this, index));
                index += 1;
            }
        }
        let bytes = e.mem.u32(count_field).wrapping_mul(PARTITION_SIZE);
        let array = e.get(this, DismemberSkinInstance::pPartitionDataArray);
        let output = e.mem.u32(stream.addr() + STREAM_OUTPUT);
        e.mem.set_u32(argument, 4);
        transfer(e, output, BINARY_WRITE, array, bytes, argument, 1);
        if swaps(e) {
            let mut index = 0u32;
            while index < e.mem.u32(count_field) {
                swap_dword(e, partition(e, this, index));
                swap_word(e, partition(e, this, index) + PARTITION_BODY_PART);
                index += 1;
            }
        }
    });
}

// Typed from 00a6cac0
/// `BSDismemberSkinInstance::GetViewerStrings` (Xbox PDB; `thiscall`, `RET 4`: string array): the
/// base's strings, the class name, the count and the visible byte, then each partition formatted
/// (`"%d = BodyPart %d [%s%s]"`) into a 64-byte buffer, copied and stored with `SetAt` inlined (the
/// size and the non-null count kept as `SetAt` keeps them). The /GS cookie is left out.
pub fn get_viewer_strings(e: &mut Engine, this: This, strings: Ptr<NiTArray>) {
    e.with_stack(VIEWER_FRAME, |e, frame| {
        let slot = frame.addr();
        let buffer = frame.addr() + 4;
        e.call(SKIN_GET_VIEWER_STRINGS, &args![this, strings]);
        let class_name = e.global::<u32>(CLASS_NAME);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let count = e.get(this, DismemberSkinInstance::uiPartitionDataArraySize);
        let text = e
            .call(VIEWER_STRING_UNSIGNED, &args![TEXT_NUM_PARTITIONS, count])
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let visible = u32::from(e.get(this, DismemberSkinInstance::bVisiblePartitions));
        let text = e
            .call(VIEWER_STRING_BOOL, &args![TEXT_VISIBLE, visible])
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let mut index = 0u32;
        while index < e.get(this, DismemberSkinInstance::uiPartitionDataArraySize) {
            let item = partition(e, this, index);
            let change = if e.mem.u8(item + PARTITION_CHANGE) != 0 {
                TEXT_STATE_CHANGE
            } else {
                TEXT_EMPTY
            };
            let state = if e.mem.u8(item) != 0 {
                TEXT_ENABLED
            } else {
                TEXT_DISABLED
            };
            let body_part = u32::from(e.mem.u16(item + PARTITION_BODY_PART));
            e.call(
                FORMAT_BOUNDED,
                &args![
                    buffer,
                    FORMAT_BUFFER_SIZE,
                    TEXT_PARTITION_FORMAT,
                    index,
                    body_part,
                    state,
                    change
                ],
            );
            let text = e.call(VIEWER_STRING_NAME, &args![buffer]).u32();
            let at = e.get(strings, NiTArray::m_usSize);
            if at >= e.get(strings, NiTArray::m_usMaxSize) {
                let grow = u32::from(e.get(strings, NiTArray::m_usGrowBy));
                e.call(
                    STRING_ARRAY_SET_SIZE,
                    &args![strings, grow.wrapping_add(u32::from(at))],
                );
            }
            let element = |e: &Engine| {
                let base = e.get(strings, NiTArray::m_pBase);
                base.wrapping_add(u32::from(at) * 4)
            };
            if at >= e.get(strings, NiTArray::m_usSize) {
                e.set(strings, NiTArray::m_usSize, at.wrapping_add(1));
                if text != 0 {
                    let used = e.get(strings, NiTArray::m_usESize).wrapping_add(1);
                    e.set(strings, NiTArray::m_usESize, used);
                }
            } else if text != 0 {
                if e.mem.u32(element(e)) == 0 {
                    let used = e.get(strings, NiTArray::m_usESize).wrapping_add(1);
                    e.set(strings, NiTArray::m_usESize, used);
                }
            } else if e.mem.u32(element(e)) != 0 {
                let used = e.get(strings, NiTArray::m_usESize).wrapping_sub(1);
                e.set(strings, NiTArray::m_usESize, used);
            }
            let at_element = element(e);
            e.mem.set_u32(at_element, text);
            index += 1;
        }
    });
}
