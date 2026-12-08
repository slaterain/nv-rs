//! `NiMorphData` (an Xbox PDB NiAnimation source unit): the morph targets a geometry morpher blends,
//! their names, weights, interpolators and vertex arrays, and the class's binary load and save,
//! equality and viewer strings, plus the stream helpers its load and save use.
//!
//! Fields as the code reads them (Xbox PDB; PC offsets): `m_uiNumTargets` +8,
//! `m_uiNumVertsPerTarget` +0xc, `m_aMorphTargets` +0x10 (16-byte targets: vertices +0, name +4,
//! weight +8, interpolator +0xc) and `m_bRelativeTargets` +0x14.
//!
//! **Threads.** The animation family is [`Threads::Both`]; this file does no float arithmetic: it
//! compares vertices through the x87 (as the exe loads them, which quiets a signalling NaN),
//! which the control word's precision does not change.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, Engine};

/// `NiMorphData::ms_RTTI` (the class's `NiRTTI` record).
const NI_MORPH_DATA_RTTI: u32 = 0x011f_3e74;
/// The vtable of `NiMorphData` (the deleting destructor stores it) and the class's size.
const NI_MORPH_DATA_VTABLE: u32 = 0x0109_76fc;
const NI_MORPH_DATA_SIZE: u32 = 0x18;
/// `NiMorphData` fields.
const NUM_TARGETS: u32 = 0x08;
const NUM_VERTS_PER_TARGET: u32 = 0x0c;
const MORPH_TARGETS: u32 = 0x10;
const RELATIVE_TARGETS: u32 = 0x14;
/// `NiMorphData::MorphTarget` (16 bytes).
const MORPH_TARGET_SIZE: u32 = 0x10;
const TARGET_VERTICES: u32 = 0x00;
const TARGET_NAME: u32 = 0x04;
const TARGET_WEIGHT: u32 = 0x08;
const TARGET_INTERPOLATOR: u32 = 0x0c;

/// The fixed-string handle of the empty string (never counted).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// The memory manager singleton and its `Allocate` and `Deallocate`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// The `MorphTarget` constructor and destructor.
const MORPH_TARGET_CONSTRUCT: u32 = 0x00a4_15f0;
const MORPH_TARGET_DESTRUCT: u32 = 0x00a4_1610;
/// The other functions of this unit it calls by address (they are typed in this file too).
const MORPH_TARGET_VECTOR_DELETING_DESTRUCTOR: u32 = 0x00a4_1660;
const MORPH_TARGET_IS_EQUAL: u32 = 0x00a4_17f0;
const MORPH_TARGET_LOAD_BINARY: u32 = 0x00a4_1940;
/// The compiler's vector constructor iterator.
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// `NiObject`'s `LoadBinary` and destructor body, and the sized delete.
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
/// `NiStream::LoadCStringAsFixedString` and `NiStream::LoadFixedString`.
const LOAD_CSTRING_AS_FIXED_STRING: u32 = 0x00a6_4ea0;
const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
/// The float-key tables `LoadBinary` uses for old files: key size bytes, load functions and
/// after-load functions.
const FLOAT_KEY_SIZE_TABLE: u32 = 0x011f_3758;
const FLOAT_KEY_LOAD_TABLE: u32 = 0x011f_3db0;
const FLOAT_KEY_AFTER_LOAD_TABLE: u32 = 0x011f_3780;
/// The Ni allocator, the `NiFloatInterpolator` constructor taking float data, its
/// `ReplaceKeys`, `NiSprintf` and its `"MT %d"` format, the fixed-string handle for a C string
/// and `NiColor::LoadBinary`.
const FLOAT_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_c340;
const FLOAT_INTERPOLATOR_REPLACE_KEYS: u32 = 0x0052_ce40;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const TARGET_NAME_FORMAT: u32 = 0x0109_7788;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
/// The interpolator's virtual slot that collapses it onto its keys.
const SLOT_INTERPOLATOR_COLLAPSE: u32 = 0xbc;
/// The interlocked import slots and `NiRefObject::DeleteThis` (virtual slot 1).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 0x04;

/// `NiStream` fields: the file version (+0xd8), the input and output streams (+0x24c, +0x250),
/// and a binary stream's position (+4), read function (+8) and write function (+0xc).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// `NiObject`'s `RegisterStreamables`, `IsEqual`, `GetViewerStrings` and `SaveBinary`.
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
/// The stream's `RegisterFixedString` slot and `NiStream::SaveFixedString`.
const SLOT_REGISTER_FIXED_STRING: u32 = 0x20;
const SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
/// Viewer strings: the string makers, the array's resize and `SetAt`, and the labels.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_FIXED: u32 = 0x00a7_d5e0;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
const TEXT_NUM_TARGETS: u32 = 0x0109_77c4;
const TEXT_NUM_VERTS_PER_TARGET: u32 = 0x0109_77ac;
const TEXT_MORPH_TARGETS: u32 = 0x0109_779c;
const TEXT_NAME: u32 = 0x0109_7790;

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

/// One write through the stream's output stream's write function from `buffer`: the word at
/// `slot` is set to `component` and passed as the component size; the position advances by the
/// bytes written.
fn stream_write(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(slot, component);
    let bytes = e
        .call(write, &args![output, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// `MemoryManager::Allocate` of an array of `count` elements of `size` bytes behind a count word:
/// the size all ones when `count * size` overflows or when adding the 4 bytes carries.
fn allocate_counted_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size).saturating_add(4);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32()
}

/// The morph target at `index`, or 0 when `index` is not below the target count.
fn target_at(e: &Engine, data: u32, index: u32, offset: u32) -> u32 {
    if index < e.mem.u32(data.wrapping_add(NUM_TARGETS)) {
        e.mem
            .u32(data.wrapping_add(MORPH_TARGETS))
            .wrapping_add(offset)
    } else {
        0
    }
}

/// The viewer-string array append the compiler inlined with the string in the stack word
/// `slot`: grows the array (16-bit size +0xA, capacity +8, grow-by +0xE) when full, then `SetAt`
/// at the old size with the slot's address.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
}

/// The inline `NiTPrimitiveArray::SetAtGrow` of `string` at the array's size (data +4, 16-bit
/// size +0xA, capacity +8, used count +0xC, grow-by +0xE): grows when full; a slot at or past
/// the (new) size makes the size one more, the used count counting a non-null string; inside it
/// the used count follows the change between null and non-null; then the slot is set.
fn set_at_grow(e: &mut Engine, strings: u32, string: u32) {
    let index = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if index >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + index]);
    }
    let used = strings.wrapping_add(0xc);
    if index >= u32::from(e.mem.u16(strings.wrapping_add(0xa))) {
        e.mem
            .set_u16(strings.wrapping_add(0xa), low_half(index + 1));
        if string != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else if string != 0 {
        let data = e.mem.u32(strings.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index * 4)) == 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else {
        let data = e.mem.u32(strings.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index * 4)) != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(strings.wrapping_add(4));
    e.mem.set_u32(data.wrapping_add(index * 4), string);
}

/// The low 16 bits of a word (a 16-bit size the exe keeps).
#[allow(clippy::cast_possible_truncation)]
fn low_half(word: u32) -> u16 {
    word as u16
}

// Typed from 00a415f0
/// `NiMorphData::MorphTarget::MorphTarget` (Ghidra has no function here; the constructor
/// `LoadBinary` hands the vector constructor iterator): no vertices, the empty fixed string as
/// the name, weight 0.0 and no interpolator. Returns `this`.
pub fn morph_target_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let target = this.addr();
    e.mem.set_u32(target.wrapping_add(TARGET_VERTICES), 0);
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(target.wrapping_add(TARGET_NAME), empty);
    e.mem.set_u32(target.wrapping_add(TARGET_WEIGHT), 0);
    e.mem.set_u32(target.wrapping_add(TARGET_INTERPOLATOR), 0);
    this
}

// Typed from 00a41610
/// `NiMorphData::MorphTarget::~MorphTarget` (unnamed in the engine map; the address
/// `00a41660` calls for one element): the vertex array goes back to the memory manager, the
/// interpolator is released and the name's handle uncounted unless it is the empty string's.
pub fn morph_target_destruct(e: &mut Engine, this: Ptr) {
    let target = this.addr();
    let vertices = e.mem.u32(target.wrapping_add(TARGET_VERTICES));
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, vertices]);
    let interpolator = e.mem.u32(target.wrapping_add(TARGET_INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    let name = e.mem.u32(target.wrapping_add(TARGET_NAME));
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
}

// Typed from 00a41660
/// Unnamed in the engine map: `NiMorphData::MorphTarget`'s vector deleting destructor. With bit
/// 1 of `flags`, `this` is an array whose count is the word before it: from the last element to
/// the first, the vertex array goes back to the memory manager, the interpolator is released and
/// the name's handle uncounted (unless it is the empty string's); then, with bit 0, the block
/// (from the count word) is deallocated, and the block's address is returned. Without bit 1 the
/// one element's destructor (`00a41610`) runs and, with bit 0, `this` is deallocated; `this` is
/// returned.
pub fn morph_target_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let array = this.addr();
    if flags & 2 == 0 {
        e.call(MORPH_TARGET_DESTRUCT, &args![this]);
        if flags & 1 != 0 {
            e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, array]);
        }
        return array;
    }
    let block = array.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut element = count.wrapping_shl(4).wrapping_add(array);
    let mut remaining = count as i32;
    loop {
        remaining = remaining.wrapping_sub(1);
        if remaining < 0 {
            break;
        }
        element = element.wrapping_sub(MORPH_TARGET_SIZE);
        let vertices = e.mem.u32(element.wrapping_add(TARGET_VERTICES));
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, vertices]);
        let interpolator = e.mem.u32(element.wrapping_add(TARGET_INTERPOLATOR));
        if interpolator != 0 {
            release(e, interpolator);
        }
        let name = e.mem.u32(element.wrapping_add(TARGET_NAME));
        if name != e.mem.u32(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    }
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    block
}

// Typed from 00a41710
/// `NiMorphData::RegisterStreamables` (Xbox PDB): false when `NiObject::RegisterStreamables`
/// is; otherwise each morph target's name registers with the stream (its slot `0x20`, the
/// name's address; the count re-read after each). True.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = this.addr();
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < e.mem.u32(data.wrapping_add(NUM_TARGETS)) {
        let target = target_at(e, data, index, offset);
        e.vcall(
            stream.addr(),
            SLOT_REGISTER_FIXED_STRING,
            &args![target.wrapping_add(TARGET_NAME)],
        );
        index += 1;
        offset = offset.wrapping_add(MORPH_TARGET_SIZE);
    }
    true
}

// Typed from 00a41770
/// Unnamed in the engine map (`cdecl`): reads `count` floats into
/// `floats` in one read of `count * 4` bytes, component size 4 (in the first argument's own
/// stack word).
pub fn stream_read_floats(e: &mut Engine, stream: Ptr, floats: u32, count: u32) {
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream);
        let size = count.wrapping_mul(4);
        stream_read(e, stream, floats, size, 4, slot.addr());
    });
}

// Typed from 00a417b0
/// Unnamed in the engine map (`cdecl`): writes `count` floats from
/// `floats` in one write of `count * 4` bytes, component size 4 (in the first argument's own
/// stack word).
pub fn stream_write_floats(e: &mut Engine, stream: Ptr, floats: u32, count: u32) {
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream);
        let size = count.wrapping_mul(4);
        stream_write(e, stream, floats, size, 4, slot.addr());
    });
}

// Typed from 00a417f0
/// `NiMorphData::MorphTarget::IsEqual` (Xbox PDB): every one of `vertex_count` vertices of
/// `other` equals this target's (x, y and z, unordered is unequal), and the name handles are
/// the same.
pub fn morph_target_is_equal(e: &mut Engine, this: Ptr, other: Ptr, vertex_count: u32) -> bool {
    // The vertex arrays are read only when there are vertices to compare.
    let (ours, theirs) = if vertex_count != 0 {
        (
            e.mem.u32(this.addr().wrapping_add(TARGET_VERTICES)),
            e.mem.u32(other.addr().wrapping_add(TARGET_VERTICES)),
        )
    } else {
        (0, 0)
    };
    for vertex in 0..vertex_count {
        let offset = vertex.wrapping_mul(12);
        for lane in [0u32, 4, 8] {
            let mine = x87_load32(e.mem.u32(ours.wrapping_add(offset + lane)));
            let other = x87_load32(e.mem.u32(theirs.wrapping_add(offset + lane)));
            if other != mine {
                return false;
            }
        }
    }
    let name = e.mem.u32(this.addr().wrapping_add(TARGET_NAME));
    name == e.mem.u32(other.addr().wrapping_add(TARGET_NAME))
}

// Typed from 00a418a0
/// `NiMorphData::IsEqual` (Xbox PDB): `NiObject::IsEqual`, the same target count, vertex
/// count and relative-targets byte, then each target `IsEqual` the other's (`00a417f0` on this
/// data's target with the other's and this data's vertex count; a target index past a count
/// gives a null target).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let data = this.addr();
    let other = other.addr();
    let other_count = e.mem.u32(other.wrapping_add(NUM_TARGETS));
    let count = e.mem.u32(data.wrapping_add(NUM_TARGETS));
    if count != other_count
        || e.mem.u32(data.wrapping_add(NUM_VERTS_PER_TARGET))
            != e.mem.u32(other.wrapping_add(NUM_VERTS_PER_TARGET))
        || e.mem.u8(data.wrapping_add(RELATIVE_TARGETS))
            != e.mem.u8(other.wrapping_add(RELATIVE_TARGETS))
    {
        return false;
    }
    let mut offset = 0u32;
    for index in 0..count {
        let theirs = if index < other_count {
            e.mem
                .u32(other.wrapping_add(MORPH_TARGETS))
                .wrapping_add(offset)
        } else {
            0
        };
        let ours = if index < count {
            e.mem
                .u32(data.wrapping_add(MORPH_TARGETS))
                .wrapping_add(offset)
        } else {
            0
        };
        let vertex_count = e.mem.u32(data.wrapping_add(NUM_VERTS_PER_TARGET));
        if !e
            .call(MORPH_TARGET_IS_EQUAL, &args![ours, theirs, vertex_count])
            .bool()
        {
            return false;
        }
        offset = offset.wrapping_add(MORPH_TARGET_SIZE);
    }
    true
}

// Typed from 00a41940
/// `NiMorphData::MorphTarget::LoadBinary` (Xbox PDB): the name (a C string made a fixed string
/// before file version `0x14010001`, a fixed string from then on), the weight (4 bytes) for
/// versions `0x0a010068` up to `0x14010002`, then `vertex_count` vertices (12 bytes each) into
/// a new memory-manager array that becomes the target's, in one read. The component size word
/// is the first argument's own stack word.
pub fn morph_target_load_binary(e: &mut Engine, this: Ptr, stream: Ptr, vertex_count: u32) {
    let target = this.addr();
    let stream = stream.addr();
    let version = e.mem.u32(stream.wrapping_add(STREAM_VERSION));
    let name = target.wrapping_add(TARGET_NAME);
    if version < 0x1401_0001 {
        e.call(LOAD_CSTRING_AS_FIXED_STRING, &args![stream, name]);
    } else {
        e.call(LOAD_FIXED_STRING, &args![stream, name]);
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, stream);
        let version = e.mem.u32(stream.wrapping_add(STREAM_VERSION));
        if (0x0a01_0068..0x1401_0003).contains(&version) {
            stream_read(e, stream, target.wrapping_add(TARGET_WEIGHT), 4, 4, slot);
        }
        let bytes = vertex_count.saturating_mul(12);
        let vertices = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
            .u32();
        e.mem
            .set_u32(target.wrapping_add(TARGET_VERTICES), vertices);
        let size = vertex_count.wrapping_mul(12);
        stream_read(e, stream, vertices, size, 4, slot);
    });
}

// Typed from 00a41a00
/// `NiMorphData::_scalar_deleting_destructor_` (Xbox PDB): stores the vtable, destroys the
/// morph target array (`00a41660` with flags 3) when there is one, runs `NiObject`'s destructor
/// body (`00a5d3d0`), then the sized delete of 0x18 bytes when bit 0 of `flags` is set. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    let targets = e.mem.u32(object.wrapping_add(MORPH_TARGETS));
    e.mem.set_u32(object, NI_MORPH_DATA_VTABLE);
    if targets != 0 {
        e.call(
            MORPH_TARGET_VECTOR_DELETING_DESTRUCTOR,
            &args![targets, 3u32],
        );
    }
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_MORPH_DATA_SIZE)
        );
    }
    this
}

// Typed from 00a41a40
/// `NiMorphData::LoadBinary` (Xbox PDB): `NiObject::LoadBinary`, the target count, the vertex
/// count per target (4 bytes each) and the relative targets byte (`== 1`), then a
/// memory-manager array of that many morph targets behind a count word, each constructed
/// (`00a415f0` through the vector constructor iterator; null when the allocation fails). Each
/// target then loads: from file version `0x0a010068` on with `MorphTarget::LoadBinary`;
/// before, from the old layout: a key count and key type (4 bytes each); with keys, the type's
/// load and after-load functions (the float-key tables) make the keys, a new
/// `NiFloatInterpolator` (`00a3c340` with no data; null when the allocation fails) takes them
/// (`ReplaceKeys`) and becomes the target's interpolator (counted; the old one released), and
/// its slot `0xbc` runs; then the name `"MT <index>"` (`NiSprintf` into a 256-byte stack
/// buffer, made a fixed string, counted into the target, the old name uncounted, then the
/// temporary's count dropped), and the vertices: a new 12-byte array (`NiColor::LoadBinary` per
/// vertex) replacing the target's (the old one deallocated).
///
/// The key size is pushed as a stack word whose low byte is the size; the three bytes above it
/// are a stack slot this function never writes, so they are passed as zero here.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    // Frame (the exe's stack words from ESP+0x10 after its pushes): the first component size
    // word +0 (the loop index later), the loop's component size word +4, the
    // relative-targets byte +0x0b, the key count +0x10, the key type +0x14, then the 256-byte
    // name buffer +0x20.
    e.with_stack(0x120, |e, frame| {
        let component = frame.addr();
        let loop_component = component + 4;
        let relative_byte = component + 0x0b;
        let key_count_word = component + 0x10;
        let key_type_word = component + 0x14;
        let buffer = component + 0x20;
        stream_read(e, stream, object.wrapping_add(NUM_TARGETS), 4, 4, component);
        stream_read(
            e,
            stream,
            object.wrapping_add(NUM_VERTS_PER_TARGET),
            4,
            4,
            component,
        );
        stream_read(e, stream, relative_byte, 1, 1, component);
        let count = e.mem.u32(object.wrapping_add(NUM_TARGETS));
        let relative = u8::from(e.mem.u8(relative_byte) == 1);
        e.mem
            .set_u8(object.wrapping_add(RELATIVE_TARGETS), relative);
        let block = allocate_counted_array(e, count, MORPH_TARGET_SIZE);
        let targets = if block == 0 {
            0
        } else {
            e.mem.set_u32(block, count);
            let array = block.wrapping_add(4);
            e.call(
                VECTOR_CONSTRUCTOR_ITERATOR,
                &args![array, MORPH_TARGET_SIZE, count, MORPH_TARGET_CONSTRUCT],
            );
            array
        };
        e.mem.set_u32(object.wrapping_add(MORPH_TARGETS), targets);
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < e.mem.u32(object.wrapping_add(NUM_TARGETS)) {
            if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) >= 0x0a01_0068 {
                let target = e
                    .mem
                    .u32(object.wrapping_add(MORPH_TARGETS))
                    .wrapping_add(offset);
                let vertex_count = e.mem.u32(object.wrapping_add(NUM_VERTS_PER_TARGET));
                e.call(
                    MORPH_TARGET_LOAD_BINARY,
                    &args![target, stream, vertex_count],
                );
            } else {
                stream_read(e, stream, key_count_word, 4, 4, loop_component);
                stream_read(e, stream, key_type_word, 4, 4, loop_component);
                let key_count = e.mem.u32(key_count_word);
                if key_count != 0 {
                    let key_type = e.mem.u32(key_type_word);
                    let key_size = e.mem.u8(FLOAT_KEY_SIZE_TABLE.wrapping_add(key_type));
                    let load = e
                        .mem
                        .u32(FLOAT_KEY_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
                    let keys = e.call(load, &args![stream, key_count]).u32();
                    let after_load = e
                        .mem
                        .u32(FLOAT_KEY_AFTER_LOAD_TABLE.wrapping_add(key_type.wrapping_mul(4)));
                    e.call(after_load, &args![keys, key_count, u32::from(key_size)]);
                    let made = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, 0x18u32)
                    );
                    let interpolator = if made == 0 {
                        0
                    } else {
                        e.call(FLOAT_INTERPOLATOR_CONSTRUCT, &args![made, 0u32])
                            .u32()
                    };
                    e.call(
                        FLOAT_INTERPOLATOR_REPLACE_KEYS,
                        &args![interpolator, keys, key_count, key_type],
                    );
                    let slot = e
                        .mem
                        .u32(object.wrapping_add(MORPH_TARGETS))
                        .wrapping_add(offset)
                        .wrapping_add(TARGET_INTERPOLATOR);
                    let old = e.mem.u32(slot);
                    if old != interpolator {
                        if old != 0 {
                            release(e, old);
                        }
                        e.mem.set_u32(slot, interpolator);
                        if interpolator != 0 {
                            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
                        }
                    }
                    e.vcall(interpolator, SLOT_INTERPOLATOR_COLLAPSE, &args![]);
                }
                e.call(
                    NI_SPRINTF,
                    &args![buffer, 0x100u32, TARGET_NAME_FORMAT, index],
                );
                let name = e.call(GET_FIXED_STRING, &args![buffer]).u32();
                let name_slot = e
                    .mem
                    .u32(object.wrapping_add(MORPH_TARGETS))
                    .wrapping_add(offset)
                    .wrapping_add(TARGET_NAME);
                if e.mem.u32(name_slot) != name {
                    if name != e.mem.u32(EMPTY_FIXED_STRING) {
                        e.call(INTERLOCKED_INCREMENT, &args![name.wrapping_sub(8)]);
                    }
                    let old = e.mem.u32(name_slot);
                    if old != e.mem.u32(EMPTY_FIXED_STRING) {
                        e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
                    }
                    e.mem.set_u32(name_slot, name);
                }
                if name != e.mem.u32(EMPTY_FIXED_STRING) {
                    e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
                }
                let vertex_count = e.mem.u32(object.wrapping_add(NUM_VERTS_PER_TARGET));
                let bytes = vertex_count.saturating_mul(12);
                let vertices = e
                    .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
                    .u32();
                let mut vertex = 0u32;
                while vertex < e.mem.u32(object.wrapping_add(NUM_VERTS_PER_TARGET)) {
                    e.call(
                        COLOR_LOAD_BINARY,
                        &args![vertices.wrapping_add(vertex.wrapping_mul(12)), stream],
                    );
                    vertex += 1;
                }
                let target = e
                    .mem
                    .u32(object.wrapping_add(MORPH_TARGETS))
                    .wrapping_add(offset);
                let old = e.mem.u32(target.wrapping_add(TARGET_VERTICES));
                e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, old]);
                e.mem
                    .set_u32(target.wrapping_add(TARGET_VERTICES), vertices);
            }
            offset = offset.wrapping_add(MORPH_TARGET_SIZE);
            index += 1;
        }
    });
}

// Typed from 00a41d90
/// `NiMorphData::SaveBinary` (Xbox PDB): the base's `SaveBinary` (`00a89af0`), the target
/// count and vertex count (4 bytes each), the relative-targets byte (from the argument's own
/// stack word), then per target its name (`NiStream::SaveFixedString`) and, with vertices per
/// target, its vertices (12 bytes each, component size 4).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_SAVE_BINARY, &args![this, stream]);
    let data = this.addr();
    let stream = stream.addr();
    // Frame: the component size words +0 and +4, the argument word +8.
    e.with_stack(12, |e, frame| {
        let component = frame.addr();
        let vertex_component = component + 4;
        let argument = component + 8;
        e.mem.set_u32(argument, stream);
        stream_write(e, stream, data.wrapping_add(NUM_TARGETS), 4, 4, component);
        let verts = data.wrapping_add(NUM_VERTS_PER_TARGET);
        stream_write(e, stream, verts, 4, 4, component);
        let relative = e.mem.u8(data.wrapping_add(RELATIVE_TARGETS));
        e.mem.set_u8(argument, relative);
        stream_write(e, stream, argument, 1, 1, component);
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < e.mem.u32(data.wrapping_add(NUM_TARGETS)) {
            let target = e
                .mem
                .u32(data.wrapping_add(MORPH_TARGETS))
                .wrapping_add(offset);
            let vertex_count = e.mem.u32(data.wrapping_add(NUM_VERTS_PER_TARGET));
            e.call(
                SAVE_FIXED_STRING,
                &args![stream, target.wrapping_add(TARGET_NAME)],
            );
            if vertex_count != 0 {
                let vertices = e.mem.u32(target.wrapping_add(TARGET_VERTICES));
                let size = vertex_count.wrapping_mul(12);
                stream_write(e, stream, vertices, size, 4, vertex_component);
            }
            offset = offset.wrapping_add(MORPH_TARGET_SIZE);
            index += 1;
        }
    });
}

// Typed from 00a41ea0
/// `NiMorphData::GetViewerStrings` (Xbox PDB): `NiObject::GetViewerStrings`, the class name
/// (`011f3e74`), `"m_uiNumTargets"`, `"m_uiNumVertsPerTarget"` and `"MorphTargets"` (held in
/// the argument's own stack word), then per target `"m_pcName"` with its name handle
/// (`00a7d5e0`) stored with the inline `SetAtGrow` (a target index past the count reads
/// through a null target, as the exe does).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = this.addr();
    let strings = strings.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings);
        let class_name = e.mem.u32(NI_MORPH_DATA_RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let count = e.mem.u32(data.wrapping_add(NUM_TARGETS));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_UNSIGNED,
                &args![TEXT_NUM_TARGETS, count],
            )
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let verts = e.mem.u32(data.wrapping_add(NUM_VERTS_PER_TARGET));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_UNSIGNED,
                &args![TEXT_NUM_VERTS_PER_TARGET, verts],
            )
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let text = e
            .call(NI_GET_VIEWER_STRING, &args![TEXT_MORPH_TARGETS])
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < e.mem.u32(data.wrapping_add(NUM_TARGETS)) {
            let target = target_at(e, data, index, offset);
            let name = e.mem.u32(target.wrapping_add(TARGET_NAME));
            let text = e
                .call(NI_GET_VIEWER_STRING_FIXED, &args![TEXT_NAME, name])
                .u32();
            set_at_grow(e, strings, text);
            offset = offset.wrapping_add(MORPH_TARGET_SIZE);
            index += 1;
        }
    });
}

// Typed from 00a57850
/// `NiMorphData::MorphTarget::RegisterStreamables` (Xbox PDB): a jump to the stream's
/// `RegisterFixedString` (its slot `0x20`) with the name's address (`this + 4`); its answer is
/// returned.
pub fn morph_target_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    let name = this.addr().wrapping_add(TARGET_NAME);
    e.vcall(stream.addr(), SLOT_REGISTER_FIXED_STRING, &args![name])
        .bool()
}
