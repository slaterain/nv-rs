//! `NiControllerManager` and the animation containers around it: the sequences a manager keeps
//! (an object array, an active set, a name map and a temporary blend pool), the object palette,
//! and the constructors, destructors, streaming, cloning and lookups of both.
//!
//! Fields as the code reads them (Xbox PDB): `NiControllerManager`'s flags (+8), target (+0x2c),
//! sequence array (+0x34, an `NiTArray`), active sequences (+0x44, an `NiTPrimitiveSet`), name map
//! (+0x50, an `NiTStringPointerMap`), listener (+0x64), cumulative flag (+0x68), temporary blend
//! sequences (+0x6c) and palette (+0x78). A sequence's owner (+0x40), state (+0x44), accum root
//! name (+0x5c), name (+8), interpolator count (+0xc) and items (+0x14, 0x10 bytes each).
//! `NiTStringPointerMap`'s bucket count (+4), bucket table (+8), item count (+0xc) and copy flag
//! (+0x10); `NiDefaultAVObjectPalette`'s embedded map (+8) and scene (+0x18); `NiTPrimitiveSet`'s
//! base (+0), capacity (+4) and used count (+8); `NiBinaryStream`'s position (+4), read function
//! (+8) and write function (+0xc).
//!
//! **Floats.** The animation runs on the AI threads as well as main, so a float copied through
//! the x87 is quieted as the exe's `FLD`/`FSTP` does ([`engine_core::x87::x87_quiet`],
//! [`engine_core::x87::x87_quiet_bits`]); there is no arithmetic of its own in this unit.

use engine_core::ptr::Ptr;
use engine_core::types::NiTArray;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `NiControllerManager`'s fields.
const TARGET: u32 = 0x2c;
const SEQUENCE_ARRAY: u32 = 0x34;
const ACTIVE_SEQUENCES: u32 = 0x44;
const STRING_MAP: u32 = 0x50;
const LISTENER: u32 = 0x64;
const CUMULATIVE: u32 = 0x68;
const TEMP_BLEND_SEQS: u32 = 0x6c;
const OBJECT_PALETTE: u32 = 0x78;
/// `NiTStringPointerMap`'s fields.
const MAP_HASH_SIZE: u32 = 4;
const MAP_HASH_TABLE: u32 = 8;
const MAP_COUNT: u32 = 0xc;
const MAP_COPY: u32 = 0x10;
/// `NiDefaultAVObjectPalette`'s fields.
const PALETTE_MAP: u32 = 8;
const PALETTE_SCENE: u32 = 0x18;
/// `NiTPrimitiveSet`'s fields.
const SET_BASE: u32 = 0;
const SET_ALLOCED: u32 = 4;
const SET_USED: u32 = 8;
/// `NiBinaryStream`'s fields.
const STREAM_POSITION: u32 = 4;
const STREAM_READ: u32 = 8;
const STREAM_WRITE: u32 = 0xc;
/// `NiStream`'s input stream, output stream and NIF file version.
const NISTREAM_ISTR: u32 = 0x24c;
const NISTREAM_OSTR: u32 = 0x250;
const NISTREAM_VERSION: u32 = 0xd8;
/// `NiControllerSequence`'s fields.
const SEQUENCE_NAME: u32 = 8;
const SEQUENCE_ITEM_COUNT: u32 = 0xc;
const SEQUENCE_ITEMS: u32 = 0x14;
const SEQUENCE_OWNER: u32 = 0x40;
const SEQUENCE_STATE: u32 = 0x44;
const SEQUENCE_ACCUM_ROOT_NAME: u32 = 0x5c;
/// The size of one item of a sequence's interpolator array.
const INTERP_ITEM_SIZE: u32 = 0x10;

/// The vtables this unit stores and reads.
const NI_AV_OBJECT_PALETTE_VTABLE: u32 = 0x0109_607c;
const NI_DEFAULT_AV_OBJECT_PALETTE_VTABLE: u32 = 0x0109_6284;
const FIXED_STRING_MAP_BASE_VTABLE: u32 = 0x0109_6114;
const FIXED_STRING_MAP_VTABLE: u32 = 0x0109_618c;
const MAP_BASE_VTABLE: u32 = 0x0109_6124;
const POINTER_MAP_VTABLE: u32 = 0x0109_6144;
const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0109_6164;
const ARRAY_VTABLE: u32 = 0x0109_6184;
const OBJECT_ARRAY_VTABLE: u32 = 0x0109_6258;
const STRING_POINTER_MAP_VTABLE: u32 = 0x0109_6260;
const NI_CONTROLLER_MANAGER_VTABLE: u32 = 0x0109_619c;
/// The word that holds the handle of the empty `NiFixedString`, and the static `NiFixedString`
/// at `011f49e0` the sequences are named with.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const STATIC_SEQUENCE_NAME: u32 = 0x011f_49e0;
/// The function-local static `NiPointer` null and its guard word.
const NULL_POINTER_STATIC: u32 = 0x011f_36a4;
const NULL_POINTER_GUARD: u32 = 0x011f_36a8;
const NULL_POINTER_ATEXIT: u32 = 0x00fd_ad30;
/// `"__TempBlendSequence__"`.
const TEXT_TEMP_BLEND_SEQUENCE: u32 = 0x0101_dca8;
/// The memory manager singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// The callees, by exe address.
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x00ec_61c0;
const ATEXIT: u32 = 0x00ec_658f;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const FIXED_STRING_FROM_CHARS: u32 = 0x00a5_b690;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_SET_TARGET: u32 = 0x00a6_d450;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const OBJECT_POST_LINK_OBJECT: u32 = 0x00a8_9af0;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const SEQUENCE_DETACH: u32 = 0x00a3_0880;
const SEQUENCE_ATTACH_TO_TARGET: u32 = 0x00a3_2c70;
const SEQUENCE_CONSTRUCT: u32 = 0x00a3_2a10;
const SEQUENCE_COPY_BLEND_POSE: u32 = 0x00a3_2fa0;
const SEQUENCE_SET_NAME_FROM_TARGET: u32 = 0x004e_eae0;
const SEQUENCE_SET_NAME: u32 = 0x0043_b9f0;
const STRING_MAP_SET_AT: u32 = 0x00a6_42a0;
const STRING_MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const MAP_GET_NEXT: u32 = 0x00b5_7f20;
const MAP_GET_AT: u32 = 0x0085_3130;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const SET_REALLOC: u32 = 0x00e8_e3a0;
const SET_ADD: u32 = 0x00e8_ea60;
const ARRAY_ALLOCATE: u32 = 0x00c1_d790;
const ARRAY_FREE: u32 = 0x00a4_7600;
const ARRAY_REMOVE_AT: u32 = 0x00a4_7540;
const LISTENER_CONSTRUCT: u32 = 0x00a4_14f0;
const LISTENER_DESTRUCT: u32 = 0x00a4_1450;
const PALETTE_FILL: u32 = 0x00a6_e960;
const PALETTE_ITEM_SET: u32 = 0x00a6_e550;
const PALETTE_MAP_REMOVE_AT: u32 = 0x00aa_0250;

/// Virtual slots.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_DEACTIVATE: u32 = 0x8c;
const SLOT_HASH_FUNCTION: u32 = 0x04;
const SLOT_IS_KEYS_EQUAL: u32 = 0x08;
const SLOT_DELETE_ITEM: u32 = 0x08;
const SLOT_NEW_ITEM: u32 = 0x04;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// `InterlockedIncrement` of an object's reference count at `+4`.
fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis` (virtual slot 4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the pointer stored at `slot`: when the new pointer
/// differs from the old one (if set) the old is released, the new is stored and (if set) counted.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// [`assign_pointer`] for a new pointer the exe reads again from `source` after releasing the old
/// one (an assignment from a reference).
fn assign_pointer_from(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source) {
        if old != 0 {
            release(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// `InterlockedIncrement` of a pooled string's count (`handle - 8`) unless it is the empty string.
fn fixed_string_add_ref(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// `InterlockedDecrement` of a pooled string's count (`handle - 8`) unless it is the empty string.
fn fixed_string_release(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// The inline `NiFixedString::operator=` for the handle stored at `slot`: when the new handle
/// differs the new one is counted first, then the old one is released and the new one stored.
fn assign_fixed_string(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        fixed_string_add_ref(e, new);
        let old = e.mem.u32(slot);
        fixed_string_release(e, old);
        e.mem.set_u32(slot, new);
    }
}

/// One write through a stream's `NiBinaryStream`: `function(stream, data, size, &sizes, 1)` with
/// the sizes word set to `size`, and the byte count it answers added to the position.
fn write_stream(e: &mut Engine, output: Ptr, data: u32, size: u32) {
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), size);
        let function = e.mem.u32(output.addr() + STREAM_WRITE);
        let done = e
            .call(function, &args![output, data, size, sizes, 1u32])
            .u32();
        let position = e.mem.u32(output.addr() + STREAM_POSITION);
        e.mem
            .set_u32(output.addr() + STREAM_POSITION, position.wrapping_add(done));
    });
}

/// The read counterpart of [`write_stream`].
fn read_stream(e: &mut Engine, input: Ptr, data: u32, size: u32) {
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), size);
        let function = e.mem.u32(input.addr() + STREAM_READ);
        let done = e
            .call(function, &args![input, data, size, sizes, 1u32])
            .u32();
        let position = e.mem.u32(input.addr() + STREAM_POSITION);
        e.mem
            .set_u32(input.addr() + STREAM_POSITION, position.wrapping_add(done));
    });
}

/// The `NiControllerManager` field initialisation both constructors share (everything up to the
/// palette): the time-controller constructor, the vtable, an empty sequence array (growth 10), no
/// active sequences, the sequence-name map with 0x25 buckets, the cumulative flag `cumulative`,
/// no temporary blend sequences and no palette.
fn construct_manager_fields(e: &mut Engine, this: Ptr, cumulative: u8) {
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![this]);
    let a = this.addr();
    e.mem.set_u32(a, NI_CONTROLLER_MANAGER_VTABLE);
    e.mem.set_u32(a + 0x38, 0);
    e.mem.set_u32(a + SEQUENCE_ARRAY, OBJECT_ARRAY_VTABLE);
    e.mem.set_u16(a + 0x3c, 0);
    e.mem.set_u16(a + 0x40, 0);
    e.mem.set_u16(a + 0x42, 10);
    e.mem.set_u16(a + 0x3e, 0);
    e.mem.set_u32(a + ACTIVE_SEQUENCES, 0);
    e.mem.set_u32(a + 0x48, 0);
    e.mem.set_u32(a + 0x4c, 0);
    e.mem.set_u32(a + STRING_MAP, MAP_BASE_VTABLE);
    e.mem.set_u32(a + 0x54, 0x25);
    e.mem.set_u32(a + 0x5c, 0);
    let table = e.call(TABLE_ALLOCATE, &args![0x94u32]).u32();
    e.mem.set_u32(a + 0x58, table);
    let buckets = e.mem.u32(a + 0x54);
    e.call(MEMSET, &args![table, 0u32, buckets * 4]);
    e.mem.set_u8(a + 0x60, 0);
    e.mem.set_u32(a + STRING_MAP, STRING_POINTER_MAP_VTABLE);
    e.mem.set_u8(a + CUMULATIVE, cumulative);
    e.mem.set_u32(a + TEMP_BLEND_SEQS, 0);
    e.mem.set_u32(a + 0x70, 0);
    e.mem.set_u32(a + 0x74, 0);
    e.mem.set_u32(a + OBJECT_PALETTE, 0);
}

/// The end of both constructors: `operator new` through the memory manager for the 0x10-byte
/// animation-note listener (`Allocate(0x10)`), its constructor (whose answer is stored at
/// `+0x64`), or 0 stored when there is no memory.
fn construct_listener(e: &mut Engine, this: Ptr) {
    let listener = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if listener == 0 {
        e.mem.set_u32(this.addr() + LISTENER, 0);
        return;
    }
    let constructed = e.call(LISTENER_CONSTRUCT, &args![listener]).u32();
    e.mem.set_u32(this.addr() + LISTENER, constructed);
}

/// `operator new(0x1c)` and, when that gives memory, the `NiDefaultAVObjectPalette`
/// constructor. Answers the palette or 0.
fn new_palette(e: &mut Engine, scene: u32, hash_size: u32) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1cu32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00a2_ed80,
        default_av_object_palette_construct(e, Ptr::new(object), Ptr::new(scene), hash_size)
    )
    .addr()
}

/// The inline sequence that appends `sequence` to the manager's sequence array through a counted
/// local `NiPointer`: the count goes up, the array adds the local, the count goes down (the
/// object deleted at zero).
fn add_to_sequence_array(e: &mut Engine, this: Ptr, sequence: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), sequence);
        add_ref(e, sequence);
        typed_call!(
            FAMILY,
            0x00a2_ec90,
            sequence_array_add_first_empty(e, this.byte_add(SEQUENCE_ARRAY), local)
        );
        release(e, sequence);
    });
}

/// The inline sequence of a new manager's sequence bookkeeping: the sequence's owner is made
/// `this` when it has none.
fn adopt_sequence(e: &mut Engine, this: Ptr, sequence: u32) {
    if e.mem.u32(sequence + SEQUENCE_OWNER) == 0 {
        e.mem.set_u32(sequence + SEQUENCE_OWNER, this.addr());
    }
}

// Typed from 00a2e1f0
/// `NiAVObjectPalette::_scalar_deleting_destructor_` (Xbox PDB): stores the class vtable, runs
/// `NiObject`'s destructor body and, when bit 0 of `flags` is set, the sized delete of 8 bytes.
/// Answers `this`.
pub fn av_object_palette_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_AV_OBJECT_PALETTE_VTABLE);
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 8u32)
        );
    }
    this
}

// Typed from 00a2e2e0
/// `NiControllerManager::PostLinkObject` (Xbox PDB): runs the `NiObject` post-link function
/// (`(stream)`), then for each non-null sequence (the 16-bit count at `+0x3e`) runs the
/// sequence's `00a32c70` with the manager's target (`+0x2c`).
pub fn controller_manager_post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(OBJECT_POST_LINK_OBJECT, &args![this, stream]);
    let target = e.mem.u32(this.addr() + TARGET);
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                e.call(SEQUENCE_ATTACH_TO_TARGET, &args![sequence, target]);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
}

// Typed from 00a2e320
/// `NiControllerManager::IsEqual` (Xbox PDB): false unless the time-controller comparison holds
/// and the sequence counts (`+0x3e`) are equal. Then every entry of this manager's name map
/// (walked bucket by bucket) must have an entry of the same name in the other's map whose
/// sequence the first one's `IsEqual` (virtual slot 0x5c) accepts; finally each pair of sequences
/// at the same index must be both null and the same, or both set and accepted by the first one's
/// `IsEqual`.
pub fn controller_manager_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let other_sequences: Ptr<NiTArray> = other.byte_add(SEQUENCE_ARRAY).cast();
    if e.get(sequences, NiTArray::m_usSize) != e.get(other_sequences, NiTArray::m_usSize) {
        return false;
    }
    let map = this.byte_add(STRING_MAP);
    let other_map = other.byte_add(STRING_MAP);
    let hash_size = e.mem.u32(map.addr() + MAP_HASH_SIZE);
    let mut position = 0u32;
    if hash_size != 0 {
        let table = e.mem.u32(map.addr() + MAP_HASH_TABLE);
        let mut bucket = 0u32;
        loop {
            let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
            if head != 0 {
                position = head;
                break;
            }
            bucket += 1;
            if bucket >= hash_size {
                break;
            }
        }
    }
    let equal = e.with_stack(0x10, |e, slots| {
        let position_slot = slots.addr();
        let key_slot = slots.addr() + 4;
        let value_slot = slots.addr() + 8;
        let found_slot = slots.addr() + 12;
        e.mem.set_u32(position_slot, position);
        while e.mem.u32(position_slot) != 0 {
            e.call(
                MAP_GET_NEXT,
                &args![map, position_slot, key_slot, value_slot],
            );
            let key = e.mem.u32(key_slot);
            if !e
                .call(MAP_GET_AT, &args![other_map, key, found_slot])
                .bool()
            {
                return false;
            }
            let sequence = e.mem.u32(value_slot);
            let counterpart = e.mem.u32(found_slot);
            if !e.vcall(sequence, SLOT_IS_EQUAL, &args![counterpart]).bool() {
                return false;
            }
        }
        true
    });
    if !equal {
        return false;
    }
    let count = e.get(sequences, NiTArray::m_usSize);
    if count == 0 {
        return true;
    }
    let mut index = 0u32;
    loop {
        let base = e.get(sequences, NiTArray::m_pBase);
        let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        let other_base = e.get(other_sequences, NiTArray::m_pBase);
        let counterpart = e.mem.u32(other_base.wrapping_add(index.wrapping_mul(4)));
        if sequence == 0 || counterpart == 0 {
            if sequence != counterpart {
                return false;
            }
        } else if !e.vcall(sequence, SLOT_IS_EQUAL, &args![counterpart]).bool() {
            return false;
        }
        index += 1;
        if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
            break;
        }
    }
    true
}

// Typed from 00a2e420
/// Unnamed in the engine map (`thiscall`, one float): runs `Deactivate` (virtual slot 0x8c,
/// `(time, 0)`) on every active sequence (the set at `+0x44`, in order) whose state (`+0x44`) is
/// 4. Answers false.
pub fn deactivate_sequences_in_state(e: &mut Engine, this: Ptr, time: f32) -> bool {
    let active = this.byte_add(ACTIVE_SEQUENCES);
    let mut index = 0u32;
    if e.mem.u32(active.addr() + SET_USED) != 0 {
        loop {
            let base = e.mem.u32(active.addr() + SET_BASE);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if e.mem.u32(sequence + SEQUENCE_STATE) == 4 {
                e.vcall(sequence, SLOT_DEACTIVATE, &args![x87_quiet(time), 0u32]);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(active.addr() + SET_USED) {
                break;
            }
        }
    }
    false
}

// Typed from 00a2e460
/// Unnamed in the engine map (`fastcall`): the destructor body of the sequence-name map
/// (`NiTStringPointerMap<NiControllerSequence *>`). Stores the `NiTStringTemplateMap` vtable;
/// when the map owns copies of its keys (`+0x10`), frees every item's key string; then runs
/// `RemoveAll` with the `NiTPointerMap` vtable stored and again with the `NiTMapBase` vtable
/// stored, and frees the bucket table (`+8`).
pub fn string_pointer_map_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), STRING_TEMPLATE_MAP_VTABLE);
    if e.mem.u8(this.addr() + MAP_COPY) != 0 {
        let mut bucket = 0u32;
        if e.mem.u32(this.addr() + MAP_HASH_SIZE) != 0 {
            loop {
                let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
                let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
                while item != 0 {
                    let key = e.mem.u32(item + 4);
                    item = e.mem.u32(item);
                    e.call(TABLE_FREE, &args![key]);
                }
                bucket += 1;
                if bucket >= e.mem.u32(this.addr() + MAP_HASH_SIZE) {
                    break;
                }
            }
        }
    }
    e.mem.set_u32(this.addr(), POINTER_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
}

// Typed from 00a2e4d0
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, char const *, NiControllerSequence *>::
/// _scalar_deleting_destructor_`: stores the map-base vtable, runs `RemoveAll`, frees the bucket
/// table (`+8`) and, when bit 0 of `flags` is set, gives `this` back to the memory manager.
/// Answers `this`.
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a2e510
/// `NiTPointerMap<char const *, NiControllerSequence *>::_scalar_deleting_destructor_`: stores
/// that vtable and runs `RemoveAll`, then the `NiTMapBase` vtable and `RemoveAll` again, frees
/// the bucket table (`+8`) and, when bit 0 of `flags` is set, gives `this` back to the memory
/// manager. Answers `this`.
pub fn pointer_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), POINTER_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a2e550
/// `NiTStringPointerMap<NiControllerSequence *>::_scalar_deleting_destructor_`: runs the
/// destructor body `00a2e460` and, when bit 0 of `flags` is set, gives `this` back to the memory
/// manager. Answers `this`.
pub fn string_pointer_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a2_e460, string_pointer_map_destructor(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a2e570
/// Unnamed in the engine map (`thiscall`, `RET 8`): finds the sequence that uses
/// `interpolator`. Walks the sequences (the 16-bit count at `+0x3e`); each non-null one is
/// counted and, when `only_active` is false or its state (`+0x44`) is not 0, its interpolator
/// array (`+0x14`, `+0xc` items of 0x10 bytes) is searched for a non-null first word equal to
/// `interpolator`. The sequence is released again (the count dropped, the object deleted at
/// zero) and, for a match, answered; otherwise 0.
pub fn find_sequence_using_interpolator(
    e: &mut Engine,
    this: Ptr,
    interpolator: u32,
    only_active: bool,
) -> Ptr {
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                add_ref(e, sequence);
                if !only_active || e.mem.u32(sequence + SEQUENCE_STATE) != 0 {
                    let count = e.mem.u32(sequence + SEQUENCE_ITEM_COUNT);
                    let mut item = 0u32;
                    if count != 0 {
                        let mut slot = e.mem.u32(sequence + SEQUENCE_ITEMS);
                        loop {
                            let candidate = e.mem.u32(slot);
                            if candidate != 0 && candidate == interpolator {
                                release(e, sequence);
                                return Ptr::new(sequence);
                            }
                            item += 1;
                            slot = slot.wrapping_add(INTERP_ITEM_SIZE);
                            if item >= count {
                                break;
                            }
                        }
                    }
                }
                release(e, sequence);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    Ptr::NULL
}

// Typed from 00a2e620
/// Unnamed in the engine map (`fastcall`, `this` = an `NiTArray<NiPointer<NiControllerSequence>>`):
/// the array's `RemoveAll`: releases every non-null element (the 16-bit size at `+0xa`), clears
/// its slot, and sets the size (`+0xa`) and the element count (`+0xc`) to 0.
pub fn sequence_array_remove_all(e: &mut Engine, this: Ptr) {
    let this: Ptr<NiTArray> = this.cast();
    let mut index = 0u16;
    if 0 < e.get(this, NiTArray::m_usSize) {
        loop {
            let base = e.get(this, NiTArray::m_pBase);
            let slot = base.wrapping_add(u32::from(index) * 4);
            let element = e.mem.u32(slot);
            if element != 0 {
                release(e, element);
                e.mem.set_u32(slot, 0);
            }
            index = index.wrapping_add(1);
            if index >= e.get(this, NiTArray::m_usSize) {
                break;
            }
        }
    }
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

// Typed from 00a2e680
/// Unnamed in the engine map (`thiscall`, `RET 8`): `SetAt(index, &element)` of the sequence
/// array. The first time (the guard word bit 0 clear) it sets that bit, stores 0 in the static
/// null pointer and gives `atexit` its destructor. An `index` at or past the size grows the size
/// to `index + 1` and counts the element when it is not the null static; otherwise the element
/// count (`+0xc`) goes down by one when the new element is the null static and the old one is
/// not, and up by one in the opposite case. Then the slot takes the element as a pointer
/// assignment (the old one released, the new one counted; read again from `element` after the
/// release).
#[allow(clippy::cast_possible_truncation)] // the exe's 16-bit size store.
pub fn sequence_array_set_at(e: &mut Engine, this: Ptr, index: u32, element: Ptr) {
    let this: Ptr<NiTArray> = this.cast();
    if e.mem.u8(NULL_POINTER_GUARD) & 1 == 0 {
        let guard = e.mem.u32(NULL_POINTER_GUARD);
        e.mem.set_u32(NULL_POINTER_GUARD, guard | 1);
        e.mem.set_u32(NULL_POINTER_STATIC, 0);
        e.call(ATEXIT, &args![NULL_POINTER_ATEXIT]);
    }
    let size = u32::from(e.get(this, NiTArray::m_usSize));
    if index >= size {
        e.set(this, NiTArray::m_usSize, index.wrapping_add(1) as u16);
        if e.mem.u32(element.addr()) != e.mem.u32(NULL_POINTER_STATIC) {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else {
        let null = e.mem.u32(NULL_POINTER_STATIC);
        let base = e.get(this, NiTArray::m_pBase);
        let old = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if e.mem.u32(element.addr()) == null {
            if old != null {
                let count = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, count.wrapping_add(0xffff));
            }
        } else if old == null {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    }
    let base = e.get(this, NiTArray::m_pBase);
    let slot = base.wrapping_add(index.wrapping_mul(4));
    assign_pointer_from(e, slot, element.addr());
}

// Typed from 00a2e750
/// Unnamed in the engine map (`thiscall`, `RET 4`, `this` = a `NiFixedString`): the assignment
/// from characters. When the new characters are not the current handle, the new handle is
/// stored and the old one is released unless it is the empty string's. Answers `this`.
pub fn fixed_string_assign_chars(e: &mut Engine, this: Ptr, characters: u32) -> Ptr {
    let old = e.mem.u32(this.addr());
    if old != characters {
        let handle = e.call(FIXED_STRING_FROM_CHARS, &args![characters]).u32();
        e.mem.set_u32(this.addr(), handle);
        if old != e.global::<u32>(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_add(0xffff_fff8)]);
        }
    }
    this
}

// Typed from 00a2e790
/// `NiTFixedStringMapBase<DFALL<NiTMapItem<NiFixedString, NiAVObject *>>, NiAVObject *>::
/// _scalar_deleting_destructor_`: stores the class vtable, runs `RemoveAll`, frees the bucket
/// table (`+8`) and, when bit 0 of `flags` is set, gives `this` back to the memory manager.
/// Answers `this`.
pub fn fixed_string_map_base_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), FIXED_STRING_MAP_BASE_VTABLE);
    typed_call!(FAMILY, 0x00aa_01f0, fixed_string_map_remove_all(e, this));
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a2e7d0
/// Unnamed in the engine map (`thiscall`, `RET 8`; the work of
/// `NiControllerManager::RemoveSequence`): looks for `sequence` in the sequence array (counting
/// each entry while it looks). Not found: releases and clears the `NiPointer` at `out`. Found at
/// index `i`: takes it out of the array, drops the entry of the name map whose value is the
/// sequence (walking the buckets item by item, `RemoveAt` with the key), takes it out of the
/// active set (moving the last one into its slot), runs the sequence's `00a30880`, clears its
/// owner (`+0x40`), stores it in `out` as a pointer assignment and releases the walking count.
pub fn take_sequence_out(e: &mut Engine, this: Ptr, sequence: u32, out: Ptr) {
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    let mut found = false;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let entry = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if entry != 0 {
                add_ref(e, entry);
            }
            if entry == sequence {
                found = true;
                break;
            }
            if entry != 0 {
                release(e, entry);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    if !found {
        let old = e.mem.u32(out.addr());
        if old != 0 {
            release(e, old);
            e.mem.set_u32(out.addr(), 0);
        }
        return;
    }
    e.with_stack(4, |e, removed| {
        e.call(ARRAY_REMOVE_AT, &args![sequences, removed, index]);
        let taken = e.mem.u32(removed.addr());
        if taken != 0 {
            release(e, taken);
        }
    });
    let map = this.byte_add(STRING_MAP);
    let hash_size = e.mem.u32(map.addr() + MAP_HASH_SIZE);
    let mut item = 0u32;
    let mut bucket = 0u32;
    if hash_size != 0 {
        let table = e.mem.u32(map.addr() + MAP_HASH_TABLE);
        loop {
            let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
            if head != 0 {
                item = head;
                break;
            }
            bucket += 1;
            if bucket >= hash_size {
                break;
            }
        }
    }
    while item != 0 {
        let value = e.mem.u32(item + 8);
        let key = e.mem.u32(item + 4);
        let mut next = e.mem.u32(item);
        if next == 0 {
            let hashed = e.vcall(map.addr(), SLOT_HASH_FUNCTION, &args![key]).u32();
            let hash_size = e.mem.u32(map.addr() + MAP_HASH_SIZE);
            let mut following = hashed.wrapping_add(1);
            if following < hash_size {
                let table = e.mem.u32(map.addr() + MAP_HASH_TABLE);
                loop {
                    let head = e.mem.u32(table.wrapping_add(following.wrapping_mul(4)));
                    if head != 0 {
                        next = head;
                        break;
                    }
                    following += 1;
                    if following >= hash_size {
                        break;
                    }
                }
            }
        }
        if value == sequence {
            e.call(STRING_MAP_REMOVE_AT, &args![map, key]);
            break;
        }
        item = next;
    }
    let active = this.byte_add(ACTIVE_SEQUENCES);
    let mut slot = 0u32;
    if e.mem.u32(active.addr() + SET_USED) != 0 {
        loop {
            let base = e.mem.u32(active.addr() + SET_BASE);
            if e.mem.u32(base.wrapping_add(slot.wrapping_mul(4))) == sequence {
                let used = e
                    .mem
                    .u32(active.addr() + SET_USED)
                    .wrapping_add(0xffff_ffff);
                e.mem.set_u32(active.addr() + SET_USED, used);
                let base = e.mem.u32(active.addr() + SET_BASE);
                let last = e.mem.u32(base.wrapping_add(used.wrapping_mul(4)));
                e.mem.set_u32(base.wrapping_add(slot.wrapping_mul(4)), last);
            }
            slot = slot.wrapping_add(1);
            if slot >= e.mem.u32(active.addr() + SET_USED) {
                break;
            }
        }
    }
    e.call(SEQUENCE_DETACH, &args![sequence]);
    e.mem.set_u32(sequence + SEQUENCE_OWNER, 0);
    let held = e.mem.u32(out.addr());
    if held != sequence {
        if held != 0 {
            release(e, held);
        }
        e.mem.set_u32(out.addr(), sequence);
        add_ref(e, sequence);
    }
    release(e, sequence);
}

// Typed from 00a2e9a0
/// Unnamed in the engine map (`fastcall`, `this` = the manager): runs the sequence detach
/// function `00a30880` on every non-null sequence and clears its owner (`+0x40`), then empties
/// the sequence array (`00a2e620`) and runs `RemoveAll` on the name map (`+0x50`).
pub fn detach_all_sequences(e: &mut Engine, this: Ptr) {
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                e.call(SEQUENCE_DETACH, &args![sequence]);
                e.mem.set_u32(sequence + SEQUENCE_OWNER, 0);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00a2_e620,
        sequence_array_remove_all(e, sequences.cast())
    );
    e.call(MAP_REMOVE_ALL, &args![this.byte_add(STRING_MAP)]);
}

// Typed from 00a2e9f0
/// `NiControllerManager::SaveBinary` (Xbox PDB): runs `NiTimeController::SaveBinary`, writes the
/// cumulative byte (`+0x68`, 1 byte) and the 16-bit sequence count (`+0x3e`) as a 4-byte word
/// through the stream's output stream, saves the link id of each non-null sequence with the
/// stream's virtual slot 0x30 (`SaveLinkID`) and then that of the object palette (`+0x78`).
pub fn controller_manager_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let output = Ptr::new(e.mem.u32(stream.addr() + NISTREAM_OSTR));
    let cumulative = e.mem.u8(this.addr() + CUMULATIVE);
    e.with_stack(8, |e, data| {
        e.mem.set_u8(data.addr(), cumulative);
        write_stream(e, output, data.addr(), 1);
    });
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let count = u32::from(e.get(sequences, NiTArray::m_usSize));
    let output = Ptr::new(e.mem.u32(stream.addr() + NISTREAM_OSTR));
    e.with_stack(8, |e, data| {
        e.mem.set_u32(data.addr(), count);
        write_stream(e, output, data.addr(), 4);
    });
    let mut index = 0u32;
    if count != 0 {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![sequence]);
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    let palette = e.mem.u32(this.addr() + OBJECT_PALETTE);
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![palette]);
}

// Typed from 00a2eaa0
/// `NiControllerManager::LoadBinary` (Xbox PDB): runs `NiTimeController::LoadBinary`, reads one
/// byte through the stream's input stream and stores whether it is not 0 as the cumulative flag
/// (`+0x68`), runs `NiStream::ReadMultipleLinkIDs` and, for NIF versions from `0x0a010068` on
/// (`+0xd8` of the stream), makes the object palette (`+0x78`) the object `ResolveLinkID`
/// answers, as a pointer assignment.
pub fn controller_manager_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let input = Ptr::new(e.mem.u32(stream.addr() + NISTREAM_ISTR));
    let flag = e.with_stack(8, |e, data| {
        read_stream(e, input, data.addr(), 1);
        e.mem.u8(data.addr())
    });
    e.mem.set_u8(this.addr() + CUMULATIVE, u8::from(flag != 0));
    e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]);
    if e.mem.u32(stream.addr() + NISTREAM_VERSION) >= 0x0a01_0068 {
        let palette = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
        assign_pointer(e, this.addr() + OBJECT_PALETTE, palette);
    }
}

// Typed from 00a2eb40
/// `NiTFixedStringMap<NiAVObject *>::_scalar_deleting_destructor_`: stores the
/// `NiTFixedStringMap` vtable and runs `RemoveAll`, stores the `NiTFixedStringMapBase` vtable
/// and runs it again, frees the bucket table (`+8`) and, when bit 0 of `flags` is set, gives
/// `this` back to the memory manager. Answers `this`.
pub fn fixed_string_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), FIXED_STRING_MAP_VTABLE);
    typed_call!(FAMILY, 0x00aa_01f0, fixed_string_map_remove_all(e, this));
    e.mem.set_u32(this.addr(), FIXED_STRING_MAP_BASE_VTABLE);
    typed_call!(FAMILY, 0x00aa_01f0, fixed_string_map_remove_all(e, this));
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a2eb80
/// `NiTArray<NiPointer<NiControllerSequence>, NiTNewInterface<..>>::_scalar_deleting_destructor_`:
/// stores the array vtable, frees the element storage (`00a47600`, the first word of the
/// array's pointer at `+4`) and, when bit 0 of `flags` is set, gives `this` back to the memory
/// manager. Answers `this`.
pub fn sequence_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let this: Ptr<NiTArray> = this.cast();
    let elements = e.get(this, NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.call(ARRAY_FREE, &args![elements]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this.cast()
}

// Typed from 00a2ebb0
/// `NiControllerManager::~NiControllerManager` (Xbox PDB; the destructor body): stores the
/// class vtable, empties the sequence array, clears the temporary blend set's count (`+0x74`),
/// destroys the listener when there is one, releases the palette (`+0x78`), frees the temporary
/// blend storage (`00a47600`), runs the name map's destructor body (`00a2e460`), frees the
/// active set's storage (`+0x44`), stores the array vtable at `+0x34` and frees the sequence
/// storage (`00a47600`), then continues in the `NiTimeController` destructor body (`00a6d290`).
pub fn controller_manager_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_CONTROLLER_MANAGER_VTABLE);
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    typed_call!(
        FAMILY,
        0x00a2_e620,
        sequence_array_remove_all(e, sequences.cast())
    );
    let listener = e.mem.u32(this.addr() + LISTENER);
    e.mem.set_u32(this.addr() + 0x74, 0);
    if listener != 0 {
        e.call(LISTENER_DESTRUCT, &args![listener]);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, listener]);
    }
    let palette = e.mem.u32(this.addr() + OBJECT_PALETTE);
    if palette != 0 {
        release(e, palette);
    }
    let blend_storage = e.mem.u32(this.addr() + TEMP_BLEND_SEQS);
    e.call(ARRAY_FREE, &args![blend_storage]);
    typed_call!(
        FAMILY,
        0x00a2_e460,
        string_pointer_map_destructor(e, this.byte_add(STRING_MAP))
    );
    let active_storage = e.mem.u32(this.addr() + ACTIVE_SEQUENCES);
    e.call(TABLE_FREE, &args![active_storage]);
    let elements = e.get(sequences, NiTArray::m_pBase);
    e.mem.set_u32(sequences.addr(), ARRAY_VTABLE);
    e.call(ARRAY_FREE, &args![elements]);
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
}

// Typed from 00a2ec50
/// `NiControllerManager::RemoveSequence` (Xbox PDB): runs `00a2e7d0` with `sequence` and a local
/// `NiPointer` (starting null) to receive it, then releases what that holds.
pub fn controller_manager_remove_sequence(e: &mut Engine, this: Ptr, sequence: Ptr) {
    e.with_stack(4, |e, removed| {
        typed_call!(
            FAMILY,
            0x00a2_e7d0,
            take_sequence_out(e, this, sequence.addr(), removed)
        );
        let held = e.mem.u32(removed.addr());
        if held != 0 {
            release(e, held);
        }
    });
}

// Typed from 00a2ec90
/// Unnamed in the engine map (`thiscall`, `RET 4`, `this` = an
/// `NiTArray<NiPointer<NiControllerSequence>>`): `AddFirstEmpty(&element)`. A null element
/// answers `0xffffffff`. When some slot is empty (the element count `+0xc` below the size
/// `+0xa`) the slots are scanned from the last down (as 16-bit signed indexes) for the lowest
/// slot of the top-most run of empty ones; the element is assigned there (the old one released,
/// the new one counted), the element count goes up and the index is answered. Otherwise the
/// element goes after the last: the array is grown first (by the step `+0xe` plus the size) when
/// the size has reached the capacity, then `00a2e680` stores it at the old size, which is
/// answered.
#[allow(clippy::cast_possible_truncation)] // the exe reads the index as a signed 16-bit one.
pub fn sequence_array_add_first_empty(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    let this: Ptr<NiTArray> = this.cast();
    if e.mem.u32(element.addr()) == 0 {
        return 0xffff_ffff;
    }
    let size = e.get(this, NiTArray::m_usSize);
    if e.get(this, NiTArray::m_usESize) < size {
        let mut candidate = u32::from(size);
        let mut index = size.wrapping_sub(1);
        if index as i16 >= 0 {
            let base = e.get(this, NiTArray::m_pBase);
            loop {
                let slot = base.wrapping_add((index as i16 as i32 as u32).wrapping_mul(4));
                if e.mem.u32(slot) == 0 {
                    candidate = u32::from(index);
                } else if i32::from(candidate as u16 as i16) != i32::from(size) {
                    break;
                }
                index = index.wrapping_sub(1);
                if (index as i16) < 0 {
                    break;
                }
            }
        }
        let found = i32::from(candidate as u16 as i16);
        if found != i32::from(size) {
            let base = e.get(this, NiTArray::m_pBase);
            let slot = base.wrapping_add((found as u32).wrapping_mul(4));
            assign_pointer_from(e, slot, element.addr());
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
            return found as u32;
        }
    }
    let size = u32::from(size);
    if size >= u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        let step = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x00a4_7770,
            sequence_array_set_size(e, this.cast(), step + size)
        );
    }
    typed_call!(
        FAMILY,
        0x00a2_e680,
        sequence_array_set_at(e, this.cast(), size, element)
    );
    size
}

// Typed from 00a2ed80
/// Unnamed in the engine map (`thiscall`, `RET 8`): `NiDefaultAVObjectPalette`'s constructor.
/// Runs `NiObject`'s constructor, stores the vtable, the bucket count `hash_size` (`+0xc`), the
/// `NiTFixedStringMapBase` vtable for the embedded map (`+8`) and a zero item count (`+0x14`),
/// makes the zeroed bucket table (`+0x10`, `hash_size * 4` bytes), stores the
/// `NiTFixedStringMap` vtable and the scene (`+0x18`), runs the scene walk that fills the
/// palette and answers `this`.
pub fn default_av_object_palette_construct(
    e: &mut Engine,
    this: Ptr,
    scene: Ptr,
    hash_size: u32,
) -> Ptr {
    e.call(OBJECT_CONSTRUCT, &args![this]);
    let a = this.addr();
    e.mem.set_u32(a, NI_DEFAULT_AV_OBJECT_PALETTE_VTABLE);
    e.mem.set_u32(a + 0xc, hash_size);
    e.mem.set_u32(a + PALETTE_MAP, FIXED_STRING_MAP_BASE_VTABLE);
    e.mem.set_u32(a + 0x14, 0);
    let table = e
        .call(TABLE_ALLOCATE, &args![hash_size.wrapping_mul(4)])
        .u32();
    e.mem.set_u32(a + 0x10, table);
    let buckets = e.mem.u32(a + 0xc);
    e.call(MEMSET, &args![table, 0u32, buckets.wrapping_mul(4)]);
    e.mem.set_u32(a + PALETTE_MAP, FIXED_STRING_MAP_VTABLE);
    e.mem.set_u32(a + PALETTE_SCENE, scene.addr());
    e.call(PALETTE_FILL, &args![this]);
    this
}

// Typed from 00a2edf0
/// `NiDefaultAVObjectPalette::SetScene` (Xbox PDB): stores the scene at `+0x18`.
pub fn default_av_object_palette_set_scene(e: &mut Engine, this: Ptr, scene: Ptr) {
    e.mem.set_u32(this.addr() + PALETTE_SCENE, scene.addr());
}

// Typed from 00a2ee00
/// `NiDefaultAVObjectPalette::GetAVObject` (Xbox PDB): looks the name (the handle that `name`
/// points to; 0 answers 0) up in the embedded map's buckets (`handle % bucket count`), walks the
/// chain (next at +0, key at +4, value at +8) and answers the value of the item whose key is the
/// handle, or 0.
pub fn default_av_object_palette_get_av_object(e: &mut Engine, this: Ptr, name: Ptr) -> u32 {
    let handle = e.mem.u32(name.addr());
    if handle == 0 {
        return 0;
    }
    let map = this.addr() + PALETTE_MAP;
    let bucket = handle % e.mem.u32(map + MAP_HASH_SIZE);
    let table = e.mem.u32(map + MAP_HASH_TABLE);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        if handle == e.mem.u32(item + 4) {
            return e.mem.u32(item + 8);
        }
        item = e.mem.u32(item);
    }
    0
}

// Typed from 00a2ee40
/// `NiDefaultAVObjectPalette::SetAVObject` (Xbox PDB): with no object, removes the name (the
/// handle that `name` points to) from the embedded map; otherwise `SetAt` (`(&name, object)`) on
/// it.
pub fn default_av_object_palette_set_av_object(e: &mut Engine, this: Ptr, name: Ptr, object: Ptr) {
    let map = this.byte_add(PALETTE_MAP);
    if object.is_null() {
        e.call(PALETTE_MAP_REMOVE_AT, &args![map, name]);
    } else {
        typed_call!(
            FAMILY,
            0x00a6_e980,
            fixed_string_map_set_at(e, map, name, object)
        );
    }
}

// Typed from 00a2ee70
/// `NiDefaultAVObjectPalette::_scalar_deleting_destructor_` (Xbox PDB): stores the class vtable,
/// then for the embedded map (`+8`) the `NiTFixedStringMap` vtable and `RemoveAll`, the
/// `NiTFixedStringMapBase` vtable and `RemoveAll` again, frees its bucket table, stores the
/// `NiAVObjectPalette` vtable, runs `NiObject`'s destructor body and, when bit 0 of `flags` is
/// set, the sized delete of 0x1c bytes. Answers `this`.
pub fn default_av_object_palette_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem
        .set_u32(this.addr(), NI_DEFAULT_AV_OBJECT_PALETTE_VTABLE);
    let map = this.byte_add(PALETTE_MAP);
    e.mem.set_u32(map.addr(), FIXED_STRING_MAP_VTABLE);
    typed_call!(FAMILY, 0x00aa_01f0, fixed_string_map_remove_all(e, map));
    e.mem.set_u32(map.addr(), FIXED_STRING_MAP_BASE_VTABLE);
    typed_call!(FAMILY, 0x00aa_01f0, fixed_string_map_remove_all(e, map));
    let table = e.mem.u32(map.addr() + MAP_HASH_TABLE);
    e.call(TABLE_FREE, &args![table]);
    e.mem.set_u32(this.addr(), NI_AV_OBJECT_PALETTE_VTABLE);
    e.call(OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x1cu32)
        );
    }
    this
}

// Typed from 00a2eed0
/// Unnamed in the engine map (`fastcall`): `NiControllerManager`'s default constructor. Sets
/// the fields up (the time-controller constructor, an empty sequence array with growth 10, no
/// active sequences, the name map with 0x25 zeroed buckets, cumulative 0, no temporary blend
/// sequences, no palette) and makes the animation-note listener (0x10 bytes from the memory
/// manager, constructed; 0 stored when there is no memory). Answers `this`.
pub fn controller_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_manager_fields(e, this, 0);
    construct_listener(e, this);
    this
}

// Typed from 00a2ef80
/// `NiControllerManager::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a2ebb0`, then the sized delete (0x7c bytes) when bit 0 of `flags` is set. Answers `this`.
pub fn controller_manager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a2_ebb0, controller_manager_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x7cu32)
        );
    }
    this
}

// Typed from 00a2efa0
/// Unnamed in the engine map (`thiscall`, `RET 8`): `NiControllerManager`'s constructor from a
/// target and the cumulative flag. Sets the fields up as `00a2eed0` does, sets the target,
/// makes the palette (`operator new` for 0x1c bytes and `00a2ed80` with the target and 0x4f
/// buckets) and stores it at `+0x78` as a pointer assignment, then makes the listener. Answers
/// `this`.
pub fn controller_manager_construct_with_target(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    cumulative: u8,
) -> Ptr {
    construct_manager_fields(e, this, cumulative);
    e.call(TIME_CONTROLLER_SET_TARGET, &args![this, target]);
    let palette = new_palette(e, target.addr(), 0x4f);
    assign_pointer(e, this.addr() + OBJECT_PALETTE, palette);
    construct_listener(e, this);
    this
}

// Typed from 00a2f0c0
/// Unnamed in the engine map (`thiscall`, `RET 0xc`; the shape of an `AddSequence` with a name
/// and a "store targets" flag, name unconfirmed): answers false when `this` is set and the
/// sequence already has an owner (`+0x40`). Otherwise makes this manager its owner; when its
/// accum root name (`+0x5c`) was empty gives it the target's name; when `store_targets` is set
/// runs the sequence's `00a32c70` with the target and, if that answers false, clears the owner
/// and answers false. When the name handle is not the empty string, gives the sequence that
/// name. Then appends the sequence to the sequence array through a counted local and enters it
/// in the name map under its own name; answers true.
pub fn controller_manager_add_sequence(
    e: &mut Engine,
    this: Ptr,
    sequence: Ptr,
    name: Ptr,
    store_targets: bool,
) -> bool {
    if !this.is_null() && e.mem.u32(sequence.addr() + SEQUENCE_OWNER) != 0 {
        return false;
    }
    let accum_root_name = e.mem.u32(sequence.addr() + SEQUENCE_ACCUM_ROOT_NAME);
    e.mem.set_u32(sequence.addr() + SEQUENCE_OWNER, this.addr());
    if accum_root_name == 0 {
        let target = e.mem.u32(this.addr() + TARGET);
        e.call(SEQUENCE_SET_NAME_FROM_TARGET, &args![sequence, target + 8]);
    }
    if store_targets {
        let target = e.mem.u32(this.addr() + TARGET);
        if !e
            .call(SEQUENCE_ATTACH_TO_TARGET, &args![sequence, target])
            .bool()
        {
            e.mem.set_u32(sequence.addr() + SEQUENCE_OWNER, 0);
            return false;
        }
    }
    if e.mem.u32(name.addr()) != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(SEQUENCE_SET_NAME, &args![sequence, name]);
    }
    add_to_sequence_array(e, this, sequence.addr());
    let sequence_name = e.mem.u32(sequence.addr() + SEQUENCE_NAME);
    e.call(
        STRING_MAP_SET_AT,
        &args![this.byte_add(STRING_MAP), sequence_name, sequence],
    );
    true
}

// Typed from 00a2f170
/// Unnamed in the engine map (`thiscall`, `RET 8`): answers a temporary blend sequence for
/// `source`. Takes the first sequence of the temporary pool (`+0x6c`, count `+0x74`) whose state
/// (`+0x44`) is 0; when there is none makes a new `"__TempBlendSequence__"` of the source's
/// array size (0x74 bytes from `operator new`, a fixed string, the sequence constructor with
/// that size and growth 0xc, the temporary name released), adds it to the pool, and, if it has
/// no owner, makes this manager its owner, gives it the target's name as its accum root name
/// when it has none and the static name `011f49e0` as its own name unless that is the empty
/// string, then appends it to the sequence array and the name map. A reused one gets its detach
/// function, this manager as owner when it had none and the target's name as accum root name,
/// and the flag 1. At the end runs `00a32fa0` on `source` with the temporary sequence, the
/// source's array size, `extra` and the flag, and answers the temporary sequence.
pub fn get_temp_blend_sequence(e: &mut Engine, this: Ptr, source: Ptr, extra: u32) -> Ptr {
    let size = e.mem.u32(source.addr() + SEQUENCE_ITEM_COUNT);
    let pool = this.byte_add(TEMP_BLEND_SEQS);
    let used = e.mem.u32(pool.addr() + SET_USED);
    let mut temp = 0u32;
    if used != 0 {
        let base = e.mem.u32(pool.addr() + SET_BASE);
        let mut index = 0u32;
        loop {
            let candidate = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if e.mem.u32(candidate + SEQUENCE_STATE) == 0 {
                temp = candidate;
                break;
            }
            index += 1;
            if index >= used {
                break;
            }
        }
    }
    let mut flag = 0u32;
    if temp == 0 {
        let object = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x74u32)
        );
        if object != 0 {
            let handle = e
                .call(FIXED_STRING_FROM_CHARS, &args![TEXT_TEMP_BLEND_SEQUENCE])
                .u32();
            let (created, name_handle) = e.with_stack(4, |e, name| {
                e.mem.set_u32(name.addr(), handle);
                let created = e
                    .call(SEQUENCE_CONSTRUCT, &args![object, name, size, 0xcu32])
                    .u32();
                (created, e.mem.u32(name.addr()))
            });
            temp = created;
            fixed_string_release(e, name_handle);
        }
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), temp);
            if temp != 0 {
                add_ref(e, temp);
            }
            e.call(SET_ADD, &args![pool, local]);
            if temp != 0 {
                release(e, temp);
            }
        });
        if e.mem.u32(temp + SEQUENCE_OWNER) == 0 {
            let accum_root_name = e.mem.u32(temp + SEQUENCE_ACCUM_ROOT_NAME);
            e.mem.set_u32(temp + SEQUENCE_OWNER, this.addr());
            if accum_root_name == 0 {
                let target = e.mem.u32(this.addr() + TARGET);
                let target_name = e.mem.u32(target + 8);
                assign_fixed_string(e, temp + SEQUENCE_ACCUM_ROOT_NAME, target_name);
            }
            let static_name = e.mem.u32(STATIC_SEQUENCE_NAME);
            if static_name != e.global::<u32>(EMPTY_FIXED_STRING) {
                assign_fixed_string(e, temp + SEQUENCE_NAME, static_name);
            }
            add_to_sequence_array(e, this, temp);
            let sequence_name = e.mem.u32(temp + SEQUENCE_NAME);
            e.call(
                STRING_MAP_SET_AT,
                &args![this.byte_add(STRING_MAP), sequence_name, temp],
            );
        }
    } else {
        e.call(SEQUENCE_DETACH, &args![temp]);
        adopt_sequence(e, this, temp);
        let target = e.mem.u32(this.addr() + TARGET);
        let target_name = e.mem.u32(target + 8);
        assign_fixed_string(e, temp + SEQUENCE_ACCUM_ROOT_NAME, target_name);
        flag = 1;
    }
    e.call(
        SEQUENCE_COPY_BLEND_POSE,
        &args![source, temp, size, extra, flag],
    );
    Ptr::new(temp)
}

/// The inline `NiTSet::Add` slot step of `ProcessClone`: when the used count has reached the
/// capacity, `00e8e3a0` reallocates to 1 or double; then takes the slot at the used count and
/// raises it. Answers the slot's address.
fn next_set_slot(e: &mut Engine, set: Ptr) -> u32 {
    let alloced = e.mem.u32(set.addr() + SET_ALLOCED);
    if e.mem.u32(set.addr() + SET_USED) == alloced {
        let new_size = if alloced == 0 {
            1
        } else {
            alloced.wrapping_add(alloced)
        };
        e.call(SET_REALLOC, &args![set, new_size]);
    }
    let used = e.mem.u32(set.addr() + SET_USED);
    let base = e.mem.u32(set.addr() + SET_BASE);
    e.mem.set_u32(set.addr() + SET_USED, used.wrapping_add(1));
    base.wrapping_add(used.wrapping_mul(4))
}

// Typed from 00a2f380
/// Unnamed in the engine map (`thiscall`, `RET 8`): the manager's member copy for a clone,
/// `this` being the source. Runs the `NiTimeController` copy, copies the cumulative flag, makes
/// a clone of each non-null sequence (`CreateClone`, virtual slot 0x48, with `process`) and adds
/// it to the destination through `00a2f0c0` (name `011f49e0`, no stored targets), and clones
/// the palette (`+0x78`) into the destination's as a pointer assignment.
pub fn controller_manager_copy_members(e: &mut Engine, this: Ptr, destination: Ptr, process: Ptr) {
    e.call(
        TIME_CONTROLLER_COPY_MEMBERS,
        &args![this, destination, process],
    );
    let cumulative = e.mem.u8(this.addr() + CUMULATIVE);
    e.mem.set_u8(destination.addr() + CUMULATIVE, cumulative);
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                let clone = e.vcall(sequence, SLOT_CREATE_CLONE, &args![process]).u32();
                typed_call!(
                    FAMILY,
                    0x00a2_f0c0,
                    controller_manager_add_sequence(
                        e,
                        destination,
                        Ptr::new(clone),
                        Ptr::new(STATIC_SEQUENCE_NAME),
                        false
                    )
                );
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    let palette = e.mem.u32(this.addr() + OBJECT_PALETTE);
    if palette != 0 {
        let clone = e.vcall(palette, SLOT_CREATE_CLONE, &args![process]).u32();
        assign_pointer(e, destination.addr() + OBJECT_PALETTE, clone);
    }
}

// Typed from 00a2f420
/// `NiControllerManager::ProcessClone` (Xbox PDB): runs `NiTimeController::ProcessClone`; for
/// each non-null sequence runs its `ProcessClone` (virtual slot 0x68) and its `00a32c70` with the
/// target (`+0x2c`); looks this manager's clone up in the cloning process's map (the first word
/// of `process`); then for each sequence of the temporary pool (`+0x6c`, count `+0x74`) looks
/// it up in the same map with the map's own `HashFunction` (slot 4) and `IsKeysEqual` (slot 8)
/// and adds what it finds (its clone, counted while it is added) to the clone's temporary pool
/// (`+0x6c` of the clone, grown first when full), or, when it has none, the sequence itself;
/// finally runs the palette's `ProcessClone` (virtual slot 0x68).
pub fn controller_manager_process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, process]);
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                e.vcall(sequence, SLOT_PROCESS_CLONE, &args![process]);
                let target = e.mem.u32(this.addr() + TARGET);
                e.call(SEQUENCE_ATTACH_TO_TARGET, &args![sequence, target]);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    let map = e.mem.u32(process.addr());
    let clone = e.with_stack(4, |e, found| {
        e.call(CLONE_MAP_GET_AT, &args![map, this, found]);
        e.mem.u32(found.addr())
    });
    let pool = this.byte_add(TEMP_BLEND_SEQS);
    let mut position = 0u32;
    if e.mem.u32(pool.addr() + SET_USED) != 0 {
        let clone_pool = Ptr::new(clone.wrapping_add(TEMP_BLEND_SEQS));
        loop {
            let pool_base = e.mem.u32(pool.addr() + SET_BASE);
            let map = e.mem.u32(process.addr());
            let offset = position.wrapping_mul(4);
            let sequence = e.mem.u32(pool_base.wrapping_add(offset));
            let bucket = e.vcall(map, SLOT_HASH_FUNCTION, &args![sequence]).u32();
            let table = e.mem.u32(map + MAP_HASH_TABLE);
            let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
            let mut counterpart = None;
            while item != 0 {
                let key = e.mem.u32(item + 4);
                if e.vcall(map, SLOT_IS_KEYS_EQUAL, &args![sequence, key])
                    .bool()
                {
                    counterpart = Some(e.mem.u32(item + 8));
                    break;
                }
                item = e.mem.u32(item);
            }
            match counterpart {
                Some(value) => {
                    if value != 0 {
                        add_ref(e, value);
                    }
                    let slot = next_set_slot(e, clone_pool);
                    assign_pointer(e, slot, value);
                    if value != 0 {
                        release(e, value);
                    }
                }
                None => {
                    let pool_base = e.mem.u32(pool.addr() + SET_BASE);
                    let source = pool_base.wrapping_add(offset);
                    let slot = next_set_slot(e, clone_pool);
                    assign_pointer_from(e, slot, source);
                }
            }
            position = position.wrapping_add(1);
            if position >= e.mem.u32(pool.addr() + SET_USED) {
                break;
            }
        }
    }
    let palette = e.mem.u32(this.addr() + OBJECT_PALETTE);
    if palette != 0 {
        e.vcall(palette, SLOT_PROCESS_CLONE, &args![process]);
    }
}

// Typed from 00a2f610
/// `NiControllerManager::RegisterStreamables` (Xbox PDB): false when
/// `NiTimeController::RegisterStreamables` answers false. Otherwise runs the
/// `RegisterStreamables` (virtual slot 0x54, with the stream) of each non-null sequence and of
/// the palette when there is one; without a palette makes one (0x1c bytes, the constructor with
/// the target and 0x25 buckets) and stores it at `+0x78` as a pointer assignment (not
/// registered). Answers true.
pub fn controller_manager_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    let mut index = 0u32;
    if 0 < e.get(sequences, NiTArray::m_usSize) {
        loop {
            let base = e.get(sequences, NiTArray::m_pBase);
            let sequence = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
            if sequence != 0 {
                e.vcall(sequence, SLOT_REGISTER_STREAMABLES, &args![stream]);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.get(sequences, NiTArray::m_usSize)) {
                break;
            }
        }
    }
    let palette = e.mem.u32(this.addr() + OBJECT_PALETTE);
    if palette != 0 {
        e.vcall(palette, SLOT_REGISTER_STREAMABLES, &args![stream]);
        return true;
    }
    let target = e.mem.u32(this.addr() + TARGET);
    let made = new_palette(e, target, 0x25);
    assign_pointer(e, this.addr() + OBJECT_PALETTE, made);
    true
}

// Typed from 00a2f6c0
/// Unnamed in the engine map: the creation function of `NiControllerManager`: allocates 0x7c
/// bytes (`operator new`) and, when that succeeds, runs the default constructor on them.
/// Answers the object, or null.
pub fn controller_manager_create(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x7cu32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00a2_eed0,
        controller_manager_construct(e, Ptr::new(block))
    )
}

// Typed from 00a2f6e0
/// `NiControllerManager::LinkObject` (Xbox PDB): runs `NiTimeController::LinkObject`, sizes the
/// sequence array to the stream's number of link ids and for each of them takes the sequence
/// `NiStream::GetObjectFromLinkID` answers. A sequence that already has an owner is left alone
/// when `this` is set. Otherwise this manager becomes its owner, it gets the target's name as
/// accum root name when it has none and the static name `011f49e0` as its own name unless that
/// is the empty string, and it is appended to the sequence array (through a counted local) and
/// entered in the name map.
pub fn controller_manager_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let count = e.call(STREAM_GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    let sequences: Ptr<NiTArray> = this.byte_add(SEQUENCE_ARRAY).cast();
    typed_call!(
        FAMILY,
        0x00a4_7770,
        sequence_array_set_size(e, sequences.cast(), count)
    );
    let mut remaining = count;
    if remaining == 0 {
        return;
    }
    loop {
        let sequence = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        if this.is_null() || e.mem.u32(sequence + SEQUENCE_OWNER) == 0 {
            let accum_root_name = e.mem.u32(sequence + SEQUENCE_ACCUM_ROOT_NAME);
            e.mem.set_u32(sequence + SEQUENCE_OWNER, this.addr());
            if accum_root_name == 0 {
                let target = e.mem.u32(this.addr() + TARGET);
                let target_name = e.mem.u32(target + 8);
                assign_fixed_string(e, sequence + SEQUENCE_ACCUM_ROOT_NAME, target_name);
            }
            let static_name = e.mem.u32(STATIC_SEQUENCE_NAME);
            if static_name != e.global::<u32>(EMPTY_FIXED_STRING) {
                assign_fixed_string(e, sequence + SEQUENCE_NAME, static_name);
            }
            add_to_sequence_array(e, this, sequence);
            let sequence_name = e.mem.u32(sequence + SEQUENCE_NAME);
            e.call(
                STRING_MAP_SET_AT,
                &args![this.byte_add(STRING_MAP), sequence_name, sequence],
            );
        }
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00a2f850
/// `NiControllerManager::CreateClone` (Xbox PDB): allocates 0x7c bytes and, when that gives
/// memory, constructs a manager in it; runs the member copy from this manager into it (into
/// address 0 when there was no memory, as the exe does) and answers the clone.
pub fn controller_manager_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x7cu32)
    );
    if object == 0 {
        typed_call!(
            FAMILY,
            0x00a2_f380,
            controller_manager_copy_members(e, this, Ptr::NULL, process)
        );
        return Ptr::NULL;
    }
    let clone = typed_call!(
        FAMILY,
        0x00a2_eed0,
        controller_manager_construct(e, Ptr::new(object))
    );
    typed_call!(
        FAMILY,
        0x00a2_f380,
        controller_manager_copy_members(e, this, clone, process)
    );
    clone
}

// Typed from 00a47770
/// `NiTArray<NiPointer<NiControllerSequence>, NiTNewInterface<..>>::SetSize` (`thiscall`,
/// `RET 4`): nothing when `new_size` is the capacity (`+8`). When it is below the size (`+0xa`)
/// the elements from its low 16 bits up are released and cleared (the element count `+0xc`
/// going down for each) and the size becomes its low 16 bits. The capacity becomes its low 16
/// bits; the storage is a new array into which the old elements are copied as pointer
/// assignments (counted), the slots from the size to the capacity are released and cleared, and
/// the old storage is freed; with a size of 0 the storage pointer is cleared and the old one
/// freed.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the size as a 16-bit count.
pub fn sequence_array_set_size(e: &mut Engine, this: Ptr, new_size: u32) {
    let this: Ptr<NiTArray> = this.cast();
    if new_size == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    let size = u32::from(e.get(this, NiTArray::m_usSize));
    let low = new_size as u16;
    if new_size < size {
        let mut index = low;
        if low < e.get(this, NiTArray::m_usSize) {
            loop {
                let base = e.get(this, NiTArray::m_pBase);
                let slot = base.wrapping_add(u32::from(index) * 4);
                if e.mem.u32(slot) != 0 {
                    let element = e.mem.u32(slot);
                    if element != 0 {
                        release(e, element);
                        e.mem.set_u32(slot, 0);
                    }
                    let count = e.get(this, NiTArray::m_usESize);
                    e.set(this, NiTArray::m_usESize, count.wrapping_add(0xffff));
                }
                index = index.wrapping_add(1);
                if index >= e.get(this, NiTArray::m_usSize) {
                    break;
                }
            }
        }
        e.set(this, NiTArray::m_usSize, low);
    }
    let old_storage = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low);
    if new_size != 0 {
        let storage = e.call(ARRAY_ALLOCATE, &args![u32::from(low)]).u32();
        e.set(this, NiTArray::m_pBase, storage);
        let mut index = 0u16;
        if 0 < e.get(this, NiTArray::m_usSize) {
            loop {
                let offset = u32::from(index) * 4;
                let storage = e.get(this, NiTArray::m_pBase);
                let slot = storage.wrapping_add(offset);
                let current = e.mem.u32(slot);
                if current != e.mem.u32(old_storage.wrapping_add(offset)) {
                    if current != 0 {
                        release(e, current);
                    }
                    let value = e.mem.u32(old_storage.wrapping_add(offset));
                    e.mem.set_u32(slot, value);
                    if value != 0 {
                        add_ref(e, value);
                    }
                }
                index = index.wrapping_add(1);
                if index >= e.get(this, NiTArray::m_usSize) {
                    break;
                }
            }
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        if index < e.get(this, NiTArray::m_usMaxSize) {
            loop {
                let storage = e.get(this, NiTArray::m_pBase);
                let slot = storage.wrapping_add(u32::from(index) * 4);
                let element = e.mem.u32(slot);
                if element != 0 {
                    release(e, element);
                    e.mem.set_u32(slot, 0);
                }
                index = index.wrapping_add(1);
                if index >= e.get(this, NiTArray::m_usMaxSize) {
                    break;
                }
            }
        }
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    e.call(ARRAY_FREE, &args![old_storage]);
}

// Typed from 00a6e980
/// `NiTFixedStringMapBase<DFALL<NiTMapItem<NiFixedString, NiAVObject *>>, NiAVObject *>::SetAt`
/// (`thiscall`, `RET 8`): the bucket is the handle that `key` points to modulo the bucket count
/// (`+4`). An item of the chain (next at +0, key at +4) with the same handle is set with
/// `00a6e550`; otherwise a new item (the map's virtual slot 4) is set the same way, put at the
/// front of the bucket and counted (`+0xc`).
pub fn fixed_string_map_set_at(e: &mut Engine, this: Ptr, key: Ptr, value: Ptr) {
    let handle = e.mem.u32(key.addr());
    let bucket = handle % e.mem.u32(this.addr() + MAP_HASH_SIZE);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        if handle == e.mem.u32(item + 4) {
            e.call(PALETTE_ITEM_SET, &args![this, item, key, value]);
            return;
        }
        item = e.mem.u32(item);
    }
    let created = e.vcall(this.addr(), SLOT_NEW_ITEM, &args![]).u32();
    e.call(PALETTE_ITEM_SET, &args![this, created, key, value]);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(created, head);
    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(4)), created);
    let count = e.mem.u32(this.addr() + MAP_COUNT);
    e.mem
        .set_u32(this.addr() + MAP_COUNT, count.wrapping_add(1));
}

// Typed from 00aa01f0
/// `NiTFixedStringMapBase<DFALL<NiTMapItem<NiFixedString, NiAVObject *>>, NiAVObject *>::
/// RemoveAll` (`fastcall`): for each bucket takes the items off the front of the chain one at a
/// time and gives each to the map's virtual slot 8 (`DeleteItem`); the item count (`+0xc`) is
/// then 0.
pub fn fixed_string_map_remove_all(e: &mut Engine, this: Ptr) {
    let mut bucket = 0u32;
    if e.mem.u32(this.addr() + MAP_HASH_SIZE) != 0 {
        loop {
            let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
            if e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4))) != 0 {
                loop {
                    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
                    let slot = table.wrapping_add(bucket.wrapping_mul(4));
                    let item = e.mem.u32(slot);
                    let next = e.mem.u32(item);
                    e.mem.set_u32(slot, next);
                    e.vcall(this.addr(), SLOT_DELETE_ITEM, &args![item]);
                    let table = e.mem.u32(this.addr() + MAP_HASH_TABLE);
                    if e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4))) == 0 {
                        break;
                    }
                }
            }
            bucket = bucket.wrapping_add(1);
            if bucket >= e.mem.u32(this.addr() + MAP_HASH_SIZE) {
                break;
            }
        }
    }
    e.mem.set_u32(this.addr() + MAP_COUNT, 0);
}

// Typed from 00aa0330
/// `NiTFixedStringMap<NiAVObject *>::DeleteItem` (`thiscall`, `RET 4`, `this` not read): for an
/// item whose key handle (`+4`) is set, replaces it with the handle of the empty fixed string
/// and releases the old one unless it is the empty string's; clears the value (`+8`), releases
/// the key handle that is now there the same way and gives the item back to the memory manager.
pub fn fixed_string_map_delete_item(e: &mut Engine, _this: Ptr, item: Ptr) {
    let key = e.mem.u32(item.addr() + 4);
    if key != 0 {
        let empty = e.call(FIXED_STRING_FROM_CHARS, &args![0u32]).u32();
        e.mem.set_u32(item.addr() + 4, empty);
        fixed_string_release(e, key);
    }
    e.mem.set_u32(item.addr() + 8, 0);
    let current = e.mem.u32(item.addr() + 4);
    fixed_string_release(e, current);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, item]);
}
