//! `NiKeyframeManager` and the animation maps around it: the sequence map the manager keeps
//! (a `NiTStringPointerMap<NiPointer<NiSequence>>`), the old-file link table its `LoadBinary`
//! fills, and the constructors, destructors and streaming of both.
//!
//! Fields as the code reads them (Xbox PDB): `NiKeyframeManager`'s sequence map at +0x34 (bucket
//! count +4, bucket table +8, item count +0xc, copy-strings byte +0x10); the old-file link table
//! `LoadBinary` keeps in the global `011f3fb0` (four primitive arrays at +0, +0x10, +0x20 and
//! +0x30: vtable, data, 16-bit capacity +8, 16-bit size +0xa, 16-bit used count +0xc, 16-bit
//! grow-by +0xe; the second array's 16-bit size at +0x2a is the sequence count); `NiStream`'s
//! NIF file version (+0xd8) and input stream (+0x24c); a `NiBinaryStream`'s position (+4) and
//! read function (+8).
//!
//! **Floats.** This unit does no float arithmetic: it only moves words and pointers, so no x87
//! helper is needed. The one float-shaped value is the string hash, an integer.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `NiKeyframeManager::ms_RTTI` (the class's `NiRTTI` record) is at `011f3fb4`; its vtable and
/// the sequence map's classes' vtables, by RTTI:
/// `NiTStringTemplateMap<NiTPointerMap<..>, NiPointer<NiSequence>>` (`01098f08`),
/// `NiTPointerMap<const char *, NiPointer<NiSequence>>` (`01098ee8`), `NiTMapBase<..>`
/// (`01098ec8`) and `NiTStringPointerMap<NiPointer<NiSequence>>` (`01098f28`); and the
/// `NiTPrimitiveArray<unsigned int>` / `NiTPrimitiveArray<char *>` vtables (`0101a3ac`,
/// `01021024`) with their `NiTArray` bases' (`0101a3a4`, `0102102c`).
const NI_KEYFRAME_MANAGER_VTABLE: u32 = 0x0109_8f4c;
const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0109_8f08;
const POINTER_MAP_VTABLE: u32 = 0x0109_8ee8;
const MAP_BASE_VTABLE: u32 = 0x0109_8ec8;
const STRING_POINTER_MAP_VTABLE: u32 = 0x0109_8f28;
const UINT_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0101_a3ac;
const STRING_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0102_1024;
const UINT_ARRAY_VTABLE: u32 = 0x0101_a3a4;
const STRING_ARRAY_VTABLE: u32 = 0x0102_102c;
/// `NiKeyframeManager` size; its sequence map +0x34 (bucket count +4, buckets +8, count +0xc,
/// copy-strings byte +0x10 of the map).
const NI_KEYFRAME_MANAGER_SIZE: u32 = 0x48;
const SEQUENCE_MAP: u32 = 0x34;
const MAP_BUCKET_COUNT: u32 = 0x04;
const MAP_BUCKETS: u32 = 0x08;
const MAP_COUNT: u32 = 0x0c;
const MAP_COPY_STRINGS: u32 = 0x10;
/// The global the old-file loading keeps its link table in (`011f3fb0`: four arrays, see
/// `fn_00a4d780`) between `LoadBinary` and `LinkObject`.
const OLD_LINKS: u32 = 0x011f_3fb0;
/// Callees: `00b601a0` (unnamed; thiscall on a map), `00aa1070` / `00aa10f0` (cdecl:
/// allocate / free), the memory manager singleton (`011f6238`) with its `Allocate`
/// (`00aa3e40`) and `Deallocate` (`00aa4060`), `00aa13e0` (cdecl, one word: the Ni
/// allocator), the sized delete (`00aa1460`) and `memset` (`00ec61c0`).
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const MEMSET: u32 = 0x00ec_61c0;
/// `NiTimeController`'s constructor (`00a6d220`), destructor (`00a6d290`), `LinkObject`
/// (`00a6d500`) and `LoadBinary` (`00a6d5e0`), thiscall.
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
/// The stream (thiscall): `GetObjectFromLinkID` (`00a63430`), `GetNumberOfLinkIDs`
/// (`00a63460`), `SetNumberOfLinkIDs` (`00a64700`), `LoadCString` (`00a64ce0`, the address
/// to store it at) and `00a645b0` (reads a link ID).
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const SET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_4700;
const LOAD_CSTRING: u32 = 0x00a6_4ce0;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
/// The sequence callees (thiscall): the constructor (`00a47bd0`,
/// `(name, 12, 12)`), `00a47a20` (`(name, object)`), `00a48070` (cdecl, four words: finds a
/// sequence) and `00a473d0` (one word); the map's `SetAt` (`00e927f0`, `(name, sequence)`,
/// the sequence passed counted, by value).
const SEQUENCE_CONSTRUCT: u32 = 0x00a4_7bd0;
const SEQUENCE_ADD: u32 = 0x00a4_7a20;
const FIND_SEQUENCE: u32 = 0x00a4_8070;
const SEQUENCE_SET_NAME: u32 = 0x00a4_73d0;
const MAP_SET_AT: u32 = 0x00e9_27f0;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots) and `DeleteThis` (virtual
/// slot 1).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 0x04;
/// `NiStream::m_uiNifFileVersion` +0xd8 and `m_pkIstr` +0x24c (Xbox PDB names, PC offsets),
/// and the binary stream's position (+4) and read function (+8).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
/// The viewer-string array's resize (`0096ad30`) and `SetAt` (`0096ae90`), thiscall; the
/// old link table uses them on its arrays.
const ARRAY_GROW: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Adds `sequence` to the manager's map under its name (+8): the map's `SetAt` with the
/// sequence passed by value as a counted `NiPointer` (counted here, released by the callee).
fn add_to_map(e: &mut Engine, manager: u32, sequence: u32) {
    let name = e.mem.u32(sequence.wrapping_add(8));
    e.call(INTERLOCKED_INCREMENT, &args![sequence.wrapping_add(4)]);
    e.call(
        MAP_SET_AT,
        &args![manager.wrapping_add(SEQUENCE_MAP), name, sequence],
    );
}

// Typed from 00a4d660
/// `NiTStringTemplateMap<..>::~NiTStringTemplateMap` (Xbox PDB): stores its vtable; when the
/// map copies its strings (+0x10), each bucket's entries' keys are freed (`00aa10f0`; the
/// entries themselves are not); then the `NiTPointerMap` and `NiTMapBase` vtables, each with
/// `00b601a0`, and the bucket array is freed.
pub fn ni_t_string_template_map_destruct(e: &mut Engine, this: Ptr) {
    let map = this.addr();
    let copies = e.mem.u8(map.wrapping_add(MAP_COPY_STRINGS)) != 0;
    e.mem.set_u32(map, STRING_TEMPLATE_MAP_VTABLE);
    if copies {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(map.wrapping_add(MAP_BUCKET_COUNT)) {
            let buckets = e.mem.u32(map.wrapping_add(MAP_BUCKETS));
            let mut entry = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
            while entry != 0 {
                let key = e.mem.u32(entry.wrapping_add(4));
                entry = e.mem.u32(entry);
                e.call(NI_FREE, &args![key]);
            }
            bucket = bucket.wrapping_add(1);
        }
    }
    e.mem.set_u32(map, POINTER_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(map.wrapping_add(MAP_BUCKETS));
    e.call(NI_FREE, &args![buckets]);
}

// Typed from 00a4d6d0
/// Unnamed in the engine map (`thiscall(this, name)`, `RET 4`): a string hash for a table whose
/// bucket count is the word at +4: `h = h * 33 + c` over the bytes of `name` (each
/// sign-extended), then `h % buckets` (unsigned).
pub fn fn_00a4d6d0(e: &mut Engine, this: Ptr, name: Ptr) -> u32 {
    let mut hash = 0u32;
    let mut p = name.addr();
    loop {
        let c = e.mem.u8(p);
        if c == 0 {
            break;
        }
        hash = (hash << 5)
            .wrapping_add(hash)
            .wrapping_add(c as i8 as i32 as u32);
        p = p.wrapping_add(1);
    }
    hash % e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00a4d700
/// Unnamed in the engine map: `NiTMapBase<..>`'s scalar deleting destructor: its vtable,
/// `00b601a0`, the bucket array freed, and the map itself back to the memory manager when bit
/// 0 of `flags` is set. Returns `this`.
pub fn fn_00a4d700(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr().wrapping_add(MAP_BUCKETS));
    e.call(NI_FREE, &args![buckets]);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a4d740
/// Unnamed in the engine map: `NiTPointerMap<..>`'s scalar deleting destructor: its vtable
/// and `00b601a0`, then `NiTMapBase`'s vtable and `00b601a0`, the bucket array freed, and the
/// map itself back to the memory manager when bit 0 of `flags` is set. Returns `this`.
pub fn fn_00a4d740(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), POINTER_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr().wrapping_add(MAP_BUCKETS));
    e.call(NI_FREE, &args![buckets]);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a4d780
/// Unnamed in the engine map: the constructor of the old-file
/// link table `LoadBinary` keeps at `011f3fb0`, four empty primitive arrays (16 bytes each):
/// `unsigned int` at +0, `char *` at +0x10, `unsigned int` at +0x20 and `char *` at +0x30.
/// Each gets a zero data pointer (+4), 16-bit capacity (+8), size (+0xa), used count (+0xc)
/// and grow-by (+0xe) of 1, then its vtable. Returns `this`.
pub fn fn_00a4d780(e: &mut Engine, this: Ptr) -> Ptr {
    let table = this.addr();
    for (offset, vtable) in [
        (0u32, UINT_PRIMITIVE_ARRAY_VTABLE),
        (0x10, STRING_PRIMITIVE_ARRAY_VTABLE),
        (0x20, UINT_PRIMITIVE_ARRAY_VTABLE),
        (0x30, STRING_PRIMITIVE_ARRAY_VTABLE),
    ] {
        let array = table.wrapping_add(offset);
        e.mem.set_u16(array.wrapping_add(8), 0);
        e.mem.set_u16(array.wrapping_add(0xa), 0);
        e.mem.set_u32(array.wrapping_add(4), 0);
        e.mem.set_u16(array.wrapping_add(0xe), 1);
        e.mem.set_u16(array.wrapping_add(0xc), 0);
        e.mem.set_u32(array, vtable);
    }
    this
}

// Typed from 00a4d810
/// `NiKeyframeManager::LinkObject` (Xbox PDB): `NiTimeController::LinkObject`. From file
/// version `0x04010003` on, each linked object (`GetNumberOfLinkIDs`, `GetObjectFromLinkID`)
/// goes into the sequence map under its name. Before, the link table at `011f3fb0` (from
/// `LoadBinary`) makes the sequences: per entry of its third array (a count each) a new
/// `NiSequence` (0x34 bytes, `00a47bd0` with the name from the second array, which is then
/// freed; a failed allocation leaves a null sequence the exe writes through) takes the first
/// array's word (+0x30) and the next linked object (+0x2c, counted), then that many
/// (name from the fourth array, linked object) pairs (`00a47a20`, each name freed), and goes
/// into the map. Then the table's arrays are freed (base vtables stored first) and the table
/// goes back to the memory manager; the global is cleared.
pub fn ni_keyframe_manager_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let manager = this.addr();
    let stream = stream.addr();
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) >= 0x0401_0003 {
        let mut count = e.call(GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
        while count != 0 {
            let sequence = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            add_to_map(e, manager, sequence);
            count = count.wrapping_sub(1);
        }
        return;
    }
    let mut table = e.mem.u32(OLD_LINKS);
    let count = u32::from(e.mem.u16(table.wrapping_add(0x2a)));
    let mut next_entry = 0u32;
    let mut index = 0u32;
    while index < count {
        let names = e.mem.u32(table.wrapping_add(0x14));
        let name = e.mem.u32(names.wrapping_add(index.wrapping_mul(4)));
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x34u32)
        );
        let sequence = if block != 0 {
            e.call(SEQUENCE_CONSTRUCT, &args![block, name, 0xcu32, 0xcu32])
                .u32()
        } else {
            0
        };
        e.call(NI_FREE, &args![name]);
        let words = e.mem.u32(e.mem.u32(OLD_LINKS).wrapping_add(4));
        let word = e.mem.u32(words.wrapping_add(index.wrapping_mul(4)));
        e.mem.set_u32(sequence.wrapping_add(0x30), word);
        let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        let old = e.mem.u32(sequence.wrapping_add(0x2c));
        if old != object {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(sequence.wrapping_add(0x2c), object);
            if object != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
            }
        }
        let counts = e.mem.u32(e.mem.u32(OLD_LINKS).wrapping_add(0x24));
        let mut pairs = e.mem.u32(counts.wrapping_add(index.wrapping_mul(4)));
        while pairs != 0 {
            let entries = e.mem.u32(e.mem.u32(OLD_LINKS).wrapping_add(0x34));
            let entry_name = e.mem.u32(entries.wrapping_add(next_entry.wrapping_mul(4)));
            pairs = pairs.wrapping_sub(1);
            next_entry = next_entry.wrapping_add(1);
            let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            e.call(SEQUENCE_ADD, &args![sequence, entry_name, object]);
            e.call(NI_FREE, &args![entry_name]);
        }
        add_to_map(e, manager, sequence);
        index = index.wrapping_add(1);
        table = e.mem.u32(OLD_LINKS);
    }
    if table != 0 {
        e.mem.set_u32(table.wrapping_add(0x30), STRING_ARRAY_VTABLE);
        let data = e.mem.u32(table.wrapping_add(0x34));
        e.call(NI_FREE, &args![data]);
        let data = e.mem.u32(table.wrapping_add(0x24));
        e.mem.set_u32(table.wrapping_add(0x20), UINT_ARRAY_VTABLE);
        e.call(NI_FREE, &args![data]);
        let data = e.mem.u32(table.wrapping_add(0x14));
        e.mem.set_u32(table.wrapping_add(0x10), STRING_ARRAY_VTABLE);
        e.call(NI_FREE, &args![data]);
        let data = e.mem.u32(table.wrapping_add(4));
        e.mem.set_u32(table, UINT_ARRAY_VTABLE);
        e.call(NI_FREE, &args![data]);
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, table]);
    }
    e.mem.set_u32(OLD_LINKS, 0);
}

// Typed from 00a4da00
/// `NiTStringPointerMap<NiPointer<NiSequence>>::_scalar_deleting_destructor_` (Xbox PDB): the
/// string template map's destructor (`00a4d660`), then the map back to the memory manager
/// when bit 0 of `flags` is set. Returns `this`.
pub fn ni_t_string_pointer_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a4_d660,
        ni_t_string_template_map_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a4da20
/// Unnamed in the engine map: the `NiKeyframeManager` constructor: the `NiTimeController`
/// constructor, the vtable, and the sequence map (37 buckets in a new zeroed block of 0x94
/// bytes from `00aa1070`, count 0, strings not copied, the `NiTStringPointerMap` vtable).
/// Returns `this`.
pub fn fn_00a4da20(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![this]);
    let manager = this.addr();
    let map = manager.wrapping_add(SEQUENCE_MAP);
    e.mem.set_u32(manager, NI_KEYFRAME_MANAGER_VTABLE);
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.mem.set_u32(map.wrapping_add(MAP_BUCKET_COUNT), 0x25);
    e.mem.set_u32(map.wrapping_add(MAP_COUNT), 0);
    let buckets = e.call(NI_ALLOC, &args![0x94u32]).u32();
    let size = e
        .mem
        .u32(map.wrapping_add(MAP_BUCKET_COUNT))
        .wrapping_mul(4);
    e.mem.set_u32(map.wrapping_add(MAP_BUCKETS), buckets);
    e.call(MEMSET, &args![buckets, 0u32, size]);
    e.mem.set_u8(map.wrapping_add(MAP_COPY_STRINGS), 0);
    e.mem.set_u32(map, STRING_POINTER_MAP_VTABLE);
    this
}

// Typed from 00a4da90
/// `NiKeyframeManager::_scalar_deleting_destructor_` (Xbox PDB): the sequence map's
/// destructor (`00a4d660`), the `NiTimeController` destructor (`00a6d290`) and, when bit 0 of
/// `flags` is set, the sized delete of 0x48 bytes. Returns `this`.
pub fn ni_keyframe_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let map = Ptr::new(this.addr().wrapping_add(SEQUENCE_MAP));
    typed_call!(
        FAMILY,
        0x00a4_d660,
        ni_t_string_template_map_destruct(e, map)
    );
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_KEYFRAME_MANAGER_SIZE)
        );
    }
    this
}

// Typed from 00a4dac0
/// Unnamed in the engine map (thiscall, three words): finds a
/// sequence (`00a48070` with `(first, third, &found, second)`); none gives false. Otherwise,
/// with a non-null `second`, `00a473d0` runs on the sequence with it; the sequence goes into
/// the map under its name (+8; counted while passed) and its reference is dropped. True.
pub fn fn_00a4dac0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> bool {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, 0);
        e.call(FIND_SEQUENCE, &args![first, third, slot, second]);
        let sequence = e.mem.u32(slot);
        if sequence == 0 {
            return false;
        }
        if second != 0 {
            e.call(SEQUENCE_SET_NAME, &args![sequence, second]);
        }
        let sequence = e.mem.u32(slot);
        let name = e.mem.u32(sequence.wrapping_add(8));
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
        }
        e.call(
            MAP_SET_AT,
            &args![this.addr().wrapping_add(SEQUENCE_MAP), name, sequence],
        );
        let held = e.mem.u32(slot);
        if held != 0 {
            release(e, held);
        }
        true
    })
}

// Typed from 00a4db60
/// `NiKeyframeManager::CreateObject` (registered as the `"NiKeyframeManager"` loader at
/// `00a2bde0`; the engine map has no function here): allocates 0x48 bytes and, when that
/// succeeds, runs the constructor (`00a4da20`) on it. Returns it, or 0.
pub fn ni_keyframe_manager_create_object(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_KEYFRAME_MANAGER_SIZE)
    );
    if block == 0 {
        return 0;
    }
    let created: Ptr = typed_call!(FAMILY, 0x00a4_da20, fn_00a4da20(e, Ptr::new(block)));
    created.addr()
}

/// One read of `size` bytes through the stream's input stream into `buffer`: the word at
/// `slot` is set to `component` and passed as the component size; the position advances.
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

/// The array append the compiler inlined with the value in the stack word `slot`: grows the
/// array (16-bit size +0xA, capacity +8, grow-by +0xE) when full, then `SetAt` at the old
/// size with the slot's address.
fn append(e: &mut Engine, array: u32, slot: u32) {
    let size = u32::from(e.mem.u16(array.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(array.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(array.wrapping_add(0xe)));
        e.call(ARRAY_GROW, &args![array, step.wrapping_add(size)]);
    }
    e.call(ARRAY_SET_AT, &args![array, size, slot]);
}

/// The inline `NiTPrimitiveArray::SetAtGrow` of `value` at the array's size (data +4, 16-bit
/// size +0xA, capacity +8, used count +0xC, grow-by +0xE).
#[allow(clippy::cast_possible_truncation)] // the exe's 16-bit size store.
fn set_at_grow(e: &mut Engine, array: u32, value: u32) {
    let index = u32::from(e.mem.u16(array.wrapping_add(0xa)));
    if index >= u32::from(e.mem.u16(array.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(array.wrapping_add(0xe)));
        e.call(ARRAY_GROW, &args![array, step.wrapping_add(index)]);
    }
    let used = array.wrapping_add(0xc);
    if index >= u32::from(e.mem.u16(array.wrapping_add(0xa))) {
        e.mem
            .set_u16(array.wrapping_add(0xa), index.wrapping_add(1) as u16);
        if value != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else if value != 0 {
        let data = e.mem.u32(array.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index.wrapping_mul(4))) == 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else {
        let data = e.mem.u32(array.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index.wrapping_mul(4))) != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(array.wrapping_add(4));
    e.mem
        .set_u32(data.wrapping_add(index.wrapping_mul(4)), value);
}

// Typed from 00a4db80
/// `NiKeyframeManager::LoadBinary` (Xbox PDB): `NiTimeController::LoadBinary`, a count (4
/// bytes), then that many entries, each starting with a byte. From file version `0x04010003`:
/// a set byte reads two strings (`LoadCString`) and a word, adds the sequence `00a4dac0` finds
/// for them (second string, first string, word) and frees both strings; a clear byte reads a
/// link ID, and the number of those becomes the stream's link-ID count. Before: a string is
/// read first; a set byte reads a second string and a word and adds as above; a clear byte
/// makes a new link table (0x40 bytes, `00a4d780`; the exe writes through a null one when the
/// allocation fails) at `011f3fb0` holding the string, a word, a link ID read, and a count of
/// (string, link ID) pairs read into its arrays. The words and the count byte are read
/// through the stack words the exe uses (the argument's own word holds the byte).
pub fn ni_keyframe_manager_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let stream = stream.addr();
    // Frame (offsets from the stack pointer after the saved registers): words +0x10, +0x14,
    // +0x18, +0x1c, +0x20, +0x28, +0x2c, +0x30, then the argument word +0x38.
    e.with_stack(0x3c, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(offset);
        let argument = at(0x38);
        e.mem.set_u32(argument, stream);
        let old = e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x0401_0003;
        if old {
            stream_read(e, stream, at(0x20), 4, 4, argument);
            let mut remaining = e.mem.u32(at(0x20));
            while remaining != 0 {
                remaining = remaining.wrapping_sub(1);
                e.mem.set_u32(at(0x20), remaining);
                stream_read(e, stream, argument, 1, 1, at(0x1c));
                e.mem.set_u32(at(0x18), 0);
                e.call(LOAD_CSTRING, &args![stream, at(0x18)]);
                if e.mem.u8(argument) != 0 {
                    e.mem.set_u32(at(0x1c), 0);
                    e.call(LOAD_CSTRING, &args![stream, at(0x1c)]);
                    stream_read(e, stream, at(0x2c), 4, 4, at(0x28));
                    let word = e.mem.u32(at(0x2c));
                    let first = e.mem.u32(at(0x18));
                    let second = e.mem.u32(at(0x1c));
                    typed_call!(
                        FAMILY,
                        0x00a4_dac0,
                        fn_00a4dac0(e, this, second, first, word)
                    );
                    let second = e.mem.u32(at(0x1c));
                    e.call(NI_FREE, &args![second]);
                    let first = e.mem.u32(at(0x18));
                    e.call(NI_FREE, &args![first]);
                } else {
                    let block = e
                        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
                        .u32();
                    let table = if block != 0 {
                        let made: Ptr =
                            typed_call!(FAMILY, 0x00a4_d780, fn_00a4d780(e, Ptr::new(block)));
                        made.addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(OLD_LINKS, table);
                    append(e, table.wrapping_add(0x10), at(0x18));
                    stream_read(e, stream, at(0x30), 4, 4, at(0x28));
                    let table = e.mem.u32(OLD_LINKS);
                    append(e, table, at(0x30));
                    e.call(STREAM_READ_LINK_ID, &args![stream]);
                    stream_read(e, stream, at(0x10), 4, 4, at(0x28));
                    let table = e.mem.u32(OLD_LINKS);
                    append(e, table.wrapping_add(0x20), at(0x10));
                    while e.mem.u32(at(0x10)) != 0 {
                        let left = e.mem.u32(at(0x10)).wrapping_sub(1);
                        e.mem.set_u32(at(0x10), left);
                        e.mem.set_u32(at(0x1c), 0);
                        e.call(LOAD_CSTRING, &args![stream, at(0x1c)]);
                        let table = e.mem.u32(OLD_LINKS);
                        let name = e.mem.u32(at(0x1c));
                        set_at_grow(e, table.wrapping_add(0x30), name);
                        e.call(STREAM_READ_LINK_ID, &args![stream]);
                    }
                    let left = e.mem.u32(at(0x10)).wrapping_sub(1);
                    e.mem.set_u32(at(0x10), left);
                }
                remaining = e.mem.u32(at(0x20));
            }
            return;
        }
        stream_read(e, stream, at(0x14), 4, 4, argument);
        let mut links = 0u32;
        while e.mem.u32(at(0x14)) != 0 {
            let left = e.mem.u32(at(0x14)).wrapping_sub(1);
            e.mem.set_u32(at(0x14), left);
            stream_read(e, stream, argument, 1, 1, at(0x30));
            if e.mem.u8(argument) != 0 {
                e.mem.set_u32(at(0x20), 0);
                e.call(LOAD_CSTRING, &args![stream, at(0x20)]);
                e.mem.set_u32(at(0x1c), 0);
                e.call(LOAD_CSTRING, &args![stream, at(0x1c)]);
                stream_read(e, stream, at(0x2c), 4, 4, at(0x30));
                let word = e.mem.u32(at(0x2c));
                let first = e.mem.u32(at(0x20));
                let second = e.mem.u32(at(0x1c));
                typed_call!(
                    FAMILY,
                    0x00a4_dac0,
                    fn_00a4dac0(e, this, second, first, word)
                );
                let first = e.mem.u32(at(0x20));
                e.call(NI_FREE, &args![first]);
                let second = e.mem.u32(at(0x1c));
                e.call(NI_FREE, &args![second]);
            } else {
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                links = links.wrapping_add(1);
            }
        }
        let left = e.mem.u32(at(0x14)).wrapping_sub(1);
        e.mem.set_u32(at(0x14), left);
        e.call(SET_NUMBER_OF_LINK_IDS, &args![stream, links]);
    });
}
