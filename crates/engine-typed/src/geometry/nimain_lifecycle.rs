//! The NiMain start-up and shut-down objects and the small global-state steps of this batch:
//! the singletons kept in the engine's globals (the built object `00a7e930`/`00a7e940`, the
//! instance `00a7f810`/`00a7f820`, the material-library list `00a8fd80` to `00a8fe20` and
//! `00a8ff30`, the material map's table object `00a8fa50` and its destructor `00a8f730`,
//! `00a8f750`, `00a8f810`), the held interface object's release and flush
//! (`00a819e0` to `00a81a80`), the two block chains and the module's shutdown `00a8a200` to
//! `00a8a280`, the pool block `00a8a620`/`00a8a670` and `NiLinesData` `00a8a680`/`00a8a700`,
//! the geometry's buffer pair `00a8f060`/`00a8f080`, the copy `00a93c00` and the growth size
//! `00a88ac0`.
//!
//! Each keeps the translation's order of reads and stores; a callee that is native in this
//! family goes through `typed_call!`, every other one by address.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `00a59b50` (no stack words): builds the object `00a7e930` keeps.
const BUILD_OBJECT: u32 = 0x00a5_9b50;
/// `011f4aa8`: where `00a7e930` keeps the result.
const BUILT_OBJECT_SLOT: u32 = 0x011f_4aa8;
/// `00aa10f0` (`cdecl`, one word): frees a block.
const FREE_BLOCK: u32 = 0x00aa_10f0;
/// The vtable `00a7f810` stores and the global it keeps the object in.
const INSTANCE_VTABLE: u32 = 0x0109_df2c;
const INSTANCE_SLOT: u32 = 0x011f_4ab4;

// Typed from 00a7e930
/// Stores what the builder `00a59b50` answers in `011f4aa8`.
pub fn build_object(e: &mut Engine) {
    let result = e.call(BUILD_OBJECT, &args![]).u32();
    e.mem.set_u32(BUILT_OBJECT_SLOT, result);
}

// Typed from 00a7e940
/// Frees the block at `011f4aa8` (`00aa10f0`, also for null) and clears the pointer.
pub fn free_object(e: &mut Engine) {
    let block = e.mem.u32(BUILT_OBJECT_SLOT);
    e.call(FREE_BLOCK, &args![block]);
    e.mem.set_u32(BUILT_OBJECT_SLOT, 0);
}

// Typed from 00a7f810
/// A base constructor (`thiscall`): stores the vtable `0109df2c` and keeps `this` at
/// `011f4ab4`. Answers `this`.
pub fn instance_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), INSTANCE_VTABLE);
    e.mem.set_u32(INSTANCE_SLOT, this.addr());
    this
}

// Typed from 00a7f820
/// The matching destructor: stores the vtable `0109df2c` again and clears `011f4ab4`.
pub fn instance_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), INSTANCE_VTABLE);
    e.mem.set_u32(INSTANCE_SLOT, 0);
}

// Typed from 00a8f060
/// Frees the block at `this+0x50` through `00aa10f0` and clears the four words
/// `+0x50..+0x5c` (stored in the order `+0x5c`, `+0x58`, `+0x54`, `+0x50`).
pub fn free_buffer_pair(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr() + 0x50);
    e.call(FREE_BLOCK, &args![block]);
    e.mem.set_u32(this.addr() + 0x5c, 0);
    e.mem.set_u32(this.addr() + 0x58, 0);
    e.mem.set_u32(this.addr() + 0x54, 0);
    e.mem.set_u32(this.addr() + 0x50, 0);
}

// Typed from 00a8f080
/// Stores the two words at +8 and +0xc.
pub fn store_buffer_pair(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.mem.set_u32(this.addr() + 8, first);
    e.mem.set_u32(this.addr() + 0xc, second);
}

/// `011f5e34`: the map of materials by name (the object `00a8f730` destroys).
const HELD_OBJECT_SLOT: u32 = 0x011f_5e34;
/// `011f5d30`: the byte (and object) `00a8f750` answers.
const FLAG_OBJECT: u32 = 0x011f_5d30;

// Typed from 00a8f730
/// When `011f5e34` holds an object, calls its vtable slot 0 with 1 (`thiscall`) and clears
/// the pointer.
pub fn destroy_held_object(e: &mut Engine) {
    let object = e.mem.u32(HELD_OBJECT_SLOT);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    e.mem.set_u32(HELD_OBJECT_SLOT, 0);
}

// Typed from 00a8f750
/// The address `011f5d30` when its first byte is not 0 (`MOVSX`, `NEG`, `SBB`, `AND`), else 0.
pub fn flag_object(e: &mut Engine) -> u32 {
    if e.mem.u8(FLAG_OBJECT) != 0 {
        FLAG_OBJECT
    } else {
        0
    }
}

/// The vtables of `NiMaterial` and `NiRefObject`, the map removal `00aa0250`, the counted
/// word at `011f4400` and the empty fixed string's handle.
const NI_MATERIAL_VTABLE: u32 = 0x0109_f73c;
const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const MATERIAL_MAP: u32 = 0x011f_5e34;
const MAP_REMOVE: u32 = 0x00aa_0250;
const OBJECT_COUNT: u32 = 0x011f_4400;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// Import slot of `InterlockedDecrement` (`stdcall`, one word: the address of the count).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Lowers the count at `address` (`InterlockedDecrement`).
fn decrement(e: &mut Engine, address: u32) -> u32 {
    e.call(INTERLOCKED_DECREMENT, &args![address]).u32()
}

/// Releases a fixed-string handle (count at `-8`) unless it is the empty string's.
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.mem.u32(EMPTY_FIXED_STRING) {
        decrement(e, handle.wrapping_sub(8));
    }
}

// Typed from 00a8f810
/// The `NiMaterial` destructor body by the vtables it stores: the class's vtable, its name
/// (+8) taken out of the material map (`00aa0250`), the name handle released (unless it is
/// the empty string's), then `NiRefObject`'s vtable and the object count at `011f4400`
/// lowered.
pub fn material_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_MATERIAL_VTABLE);
    let map = e.mem.u32(MATERIAL_MAP);
    e.call(MAP_REMOVE, &args![map, base + 8]);
    let name = e.mem.u32(base + 8);
    release_fixed_string(e, name);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    decrement(e, OBJECT_COUNT);
}

/// The memory manager (`011f6238`), its allocate `00aa3e40`, the block allocator `00aa1070`
/// and `_memset`.
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const ALLOCATE_BLOCK: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x00ec_61c0;
/// `011f5e34`: where `00a8fa50` keeps its object; `011f5d30` the byte it clears.
const TABLE_OBJECT_SLOT: u32 = 0x011f_5e34;
const TABLE_OBJECT_FLAG: u32 = 0x011f_5d30;

// Typed from 00a8fa50
/// Allocates 0x10 bytes from the memory manager and, when that succeeds, builds a fixed
/// string map: vtable `0109f72c`, 0x25 buckets at +4, a 0x94-byte bucket table at +8 cleared,
/// the word at +0xc zero and the map vtable `0109f798`; keeps it in `011f5e34` (null there
/// when the allocation fails) and clears the byte at `011f5d30`.
pub fn table_object_build(e: &mut Engine) {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, 0x10u32],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(TABLE_OBJECT_SLOT, 0);
        e.mem.set_u8(TABLE_OBJECT_FLAG, 0);
        return;
    }
    e.mem.set_u32(block, 0x0109_f72c);
    e.mem.set_u32(block + 4, 0x25);
    e.mem.set_u32(block + 0xc, 0);
    let buffer = e.call(ALLOCATE_BLOCK, &args![0x94u32]).u32();
    let count = e.mem.u32(block + 4);
    e.mem.set_u32(block + 8, buffer);
    let bytes = count.wrapping_mul(4);
    e.call(MEMSET, &args![buffer, 0u32, bytes]);
    e.mem.set_u32(block, 0x0109_f798);
    e.mem.set_u32(TABLE_OBJECT_SLOT, block);
    e.mem.set_u8(TABLE_OBJECT_FLAG, 0);
}

/// The allocate `00aa13e0`, the library constructor `00a8fce0` and the slot `011f5e40`.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const MATERIAL_LIBRARY_CONSTRUCTOR: u32 = 0x00a8_fce0;
const MATERIAL_LIBRARY_SLOT: u32 = 0x011f_5e40;
/// `011f5e44`: the global array of material libraries (data pointer; count at `011f5e4c`).
const LIBRARY_LIST: u32 = 0x011f_5e44;
/// `011f4400`: the counted word the library constructor increments.
const LIBRARY_COUNT: u32 = 0x011f_4400;

// Typed from 00a8fd80
/// Allocates 0x14 bytes (`00aa13e0`), constructs the object with `00a8fce0` and stores what
/// it answers in `011f5e40`; a failed allocation stores null.
pub fn material_library_create(e: &mut Engine) {
    let block = e.call(NI_ALLOCATE, &args![0x14u32]).u32();
    if block == 0 {
        e.mem.set_u32(MATERIAL_LIBRARY_SLOT, 0);
        return;
    }
    let object = e.call(MATERIAL_LIBRARY_CONSTRUCTOR, &args![block]).u32();
    e.mem.set_u32(MATERIAL_LIBRARY_SLOT, object);
}

// Typed from 00a8fdb0
/// The counterpart of the library constructor: stores the vtable `0109f7f4`, removes `this`
/// from the global array at `011f5e44` (the first entry equal to it takes the last entry,
/// the count at `011f5e4c` going down), releases the name handle at +8, stores the base
/// vtable `0101dce4` and lowers `011f4400`.
pub fn material_library_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0109_f7f4);
    let count = e.mem.u32(LIBRARY_LIST + 8);
    let mut index = 0u32;
    if count > 0 {
        let data = e.mem.u32(LIBRARY_LIST);
        loop {
            if e.mem.u32(data.wrapping_add(4 * index)) == base {
                if index as i32 >= 0 {
                    let last = count.wrapping_sub(1);
                    e.mem.set_u32(LIBRARY_LIST + 8, last);
                    let moved = e.mem.u32(data.wrapping_add(4 * last));
                    e.mem.set_u32(data.wrapping_add(4 * index), moved);
                }
                break;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    let name = e.mem.u32(base + 8);
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        decrement(e, name.wrapping_sub(8));
    }
    e.mem.set_u32(base, 0x0101_dce4);
    decrement(e, LIBRARY_COUNT);
}

/// `011f5e34`: the material map (bucket count at +4, buckets at +8; each node the next, the
/// name handle and the material).
const MATERIAL_MAP_OBJECT: u32 = 0x011f_5e34;

// Typed from 00a8fe20
/// The material of the name held at `name` in the map at `011f5e34`, or 0: an empty handle
/// (the empty string, or a word of 0 at `handle - 4`) answers 0; otherwise the bucket
/// `handle % bucket count` is walked for the node whose key is the handle.
pub fn material_lookup(e: &mut Engine, name: Ptr) -> u32 {
    let handle = e.mem.u32(name.addr());
    if handle == e.mem.u32(EMPTY_FIXED_STRING) || e.mem.u32(handle.wrapping_sub(4)) == 0 {
        return 0;
    }
    let map = e.mem.u32(MATERIAL_MAP_OBJECT);
    let bucket = handle % e.mem.u32(map + 4);
    let mut node = e.mem.u32(e.mem.u32(map + 8).wrapping_add(4 * bucket));
    while node != 0 {
        if handle == e.mem.u32(node + 4) {
            return e.mem.u32(node + 8);
        }
        node = e.mem.u32(node);
    }
    0
}

/// `00a311e0` (`thiscall`, `RET 4`): the library list's reallocation.
const LIST_REALLOC: u32 = 0x00a3_11e0;

// Typed from 00a8ff30
/// Empties the global array of material libraries at `011f5e44` (count at `011f5e4c` set to
/// 0) and gives it capacity 0 (`00a311e0`).
pub fn material_library_clear(e: &mut Engine) {
    e.mem.set_u32(LIBRARY_LIST + 8, 0);
    e.call(LIST_REALLOC, &args![LIBRARY_LIST, 0u32]);
}

/// `00a5dc80` (thiscall, clone and cloning process): the base member copy of `00a93c00`.
const BASE_COPY_MEMBERS: u32 = 0x00a5_dc80;

// Typed from 00a93c00
/// A member copy (`thiscall`, the clone and the cloning process; `RET 8`): the base copy
/// (`00a5dc80`), then the 16-bit word at +0xac and the word at +0xb0 copied into the clone.
pub fn copy_two_fields(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning_process]);
    let half = e.mem.u16(this.addr() + 0xac);
    e.mem.set_u16(clone.addr() + 0xac, half);
    let word = e.mem.u32(this.addr() + 0xb0);
    e.mem.set_u32(clone.addr() + 0xb0, word);
}

// Typed from 00a88ac0
/// A growth size: the first of 0x20, 0x40, 0x80, 0xff, 0x200 and 0x400 that is above `size`
/// (unsigned), else `size + 1`.
pub fn growth_size(_e: &mut Engine, size: u32) -> u32 {
    for step in [0x20u32, 0x40, 0x80, 0xff, 0x200, 0x400] {
        if size < step {
            return step;
        }
    }
    size.wrapping_add(1)
}

/// `011f5b04`: the held interface-manager object; its busy byte at +0x1b0.
const HELD_INTERFACE_OBJECT: u32 = 0x011f_5b04;
const BUSY: u32 = 0x1b0;
/// `00714900` (no arguments) and `00714960` (`cdecl`, one word).
const HELD_OBJECT_FINISH: u32 = 0x0071_4900;
const HELD_OBJECT_START: u32 = 0x0071_4960;

// Typed from 00a819e0
/// When the object at `011f5b04` exists, runs its virtual slot `+0x9c`, then, when the
/// pointer is still set, its slot `+0` with 1 (the deleting destructor's slot) and clears
/// the pointer.
pub fn release_interface_object(e: &mut Engine) {
    let object = e.mem.u32(HELD_INTERFACE_OBJECT);
    if object == 0 {
        return;
    }
    e.vcall(object, 0x9c, &args![]);
    let object = e.mem.u32(HELD_INTERFACE_OBJECT);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    e.mem.set_u32(HELD_INTERFACE_OBJECT, 0);
}

// Typed from 00a81a20
/// When the object at `011f5b04` exists, sets its byte at +0x1b0 and calls `00714960` with
/// -1.
pub fn start_interface_object(e: &mut Engine) {
    let object = e.mem.u32(HELD_INTERFACE_OBJECT);
    if object == 0 {
        return;
    }
    e.mem.set_u8(object + BUSY, 1);
    e.call(HELD_OBJECT_START, &args![0xffff_ffffu32]);
}

// Typed from 00a81a40
/// The number of entries in the ring of record `index` (records of 16 bytes from +8: the
/// size at +4, the head at +8, the tail at +0xc): 0 when the head is -1, `tail - head` when
/// the head is below the tail, otherwise `size - head + tail` (wrapping).
pub fn ring_count(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let record = (index << 4).wrapping_add(this.addr()).wrapping_add(8);
    let head = e.mem.u32(record + 8);
    if head == 0xffff_ffff {
        return 0;
    }
    let tail = e.mem.u32(record + 0xc);
    if head < tail {
        return tail.wrapping_sub(head);
    }
    e.mem.u32(record + 4).wrapping_sub(head).wrapping_add(tail)
}

// Typed from 00a81a80
/// When the object at `011f5b04` exists and any of its four rings holds entries (rings 0 and
/// 1 counted inline, 2 and 3 by [`ring_count`]), runs its virtual slot `+0xa0` with
/// `(1, object + 0x19c, 0, 0)`; otherwise calls `00714900`. Either way the byte at +0x1b0
/// of the object the pointer then holds is cleared.
pub fn flush_interface_object(e: &mut Engine) {
    let object = e.mem.u32(HELD_INTERFACE_OBJECT);
    if object == 0 {
        return;
    }
    let mut pending = false;
    for index in [0u32, 1] {
        let record = object + 8 + 0x10 * index;
        let head = e.mem.u32(record + 8);
        if head == 0xffff_ffff {
            continue;
        }
        let tail = e.mem.u32(record + 0xc);
        let count = if head < tail {
            tail.wrapping_sub(head)
        } else {
            e.mem.u32(record + 4).wrapping_sub(head).wrapping_add(tail)
        };
        if count != 0 {
            pending = true;
            break;
        }
    }
    if !pending {
        pending = typed_call!(FAMILY, 0x00a8_1a40, ring_count(e, Ptr::new(object), 2)) != 0
            || typed_call!(FAMILY, 0x00a8_1a40, ring_count(e, Ptr::new(object), 3)) != 0;
    }
    if pending {
        e.vcall(object, 0xa0, &args![1u32, object + 0x19c, 0u32, 0u32]);
    } else {
        e.call(HELD_OBJECT_FINISH, &args![]);
    }
    let object = e.mem.u32(HELD_INTERFACE_OBJECT);
    e.mem.set_u8(object.wrapping_add(BUSY), 0);
}

/// `00aa1070` (`cdecl`, the size): the allocator of the pool's buffer.
const POOL_ALLOCATE: u32 = 0x00aa_1070;
/// The `MemoryManager` singleton and its `Deallocate`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The first chain (head, count) and the second.
const FIRST_CHAIN_HEAD: u32 = 0x011c_5f54;
const FIRST_CHAIN_COUNT: u32 = 0x011c_5f58;
const SECOND_CHAIN_HEAD: u32 = 0x011f_6034;
const SECOND_CHAIN_COUNT: u32 = 0x011f_6038;
/// Byte `011f5b80`: set by the module initializer; the shutdown runs only while it is set.
const MODULE_INITIALIZED: u32 = 0x011f_5b80;
/// `00a63520` (`cdecl`, one word): unregisters a class-name string.
const UNREGISTER_NAME: u32 = 0x00a6_3520;
/// `NiLinesData`'s vtable, size and flags offset, and its base constructors.
const NI_LINES_DATA_VTABLE: u32 = 0x0109_f23c;
const NI_LINES_DATA_SIZE: u32 = 0x44;
const LINES_FLAGS: u32 = 0x40;
const GEOMETRY_DATA_CONSTRUCT: u32 = 0x00a6_7b20;
const GEOMETRY_DATA_DEFAULT_CONSTRUCT: u32 = 0x00a6_7c00;

// Typed from 00a8a620
/// The constructor of the 0x10-byte pool block (`thiscall`, one stack word, returns
/// `this`): stores `size`, allocates a buffer of that many bytes (`00aa1070`; null for size
/// 0), sets the free pointer to the buffer and the reference count to 0.
pub fn pool_block_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, size);
    let buffer = if size != 0 {
        e.call(POOL_ALLOCATE, &args![size]).u32()
    } else {
        0
    };
    e.mem.set_u32(base + 4, buffer);
    e.mem.set_u32(base + 8, buffer);
    e.mem.set_u32(base + 0xc, 0);
    this
}

/// Gives every block of the chain starting at `head` back to the memory manager, then clears
/// `head` and `count`.
fn free_chain(e: &mut Engine, head: u32, count: u32) {
    let mut block = e.mem.u32(head);
    while block != 0 {
        let next = e.mem.u32(block);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
        block = next;
    }
    e.mem.set_u32(count, 0);
    e.mem.set_u32(head, 0);
}

// Typed from 00a8a200
/// Frees the chain of blocks headed at `011c5f54` (each block's first word is the next)
/// through `MemoryManager::Deallocate`, then clears `011c5f58` and the head.
pub fn free_first_chain(e: &mut Engine) {
    free_chain(e, FIRST_CHAIN_HEAD, FIRST_CHAIN_COUNT);
}

// Typed from 00a8a240
/// The same for the chain headed at `011f6034`, clearing `011f6038` and the head.
pub fn free_second_chain(e: &mut Engine) {
    free_chain(e, SECOND_CHAIN_HEAD, SECOND_CHAIN_COUNT);
}

/// The 73 class-name strings the shutdown unregisters, in order.
const SHUTDOWN_NAMES: [u32; 73] = [
    0x0109_df08,
    0x0109_d378,
    0x0109_f220,
    0x0109_b4e0,
    0x0109_f210,
    0x0109_f1fc,
    0x0109_f1e4,
    0x0109_f1c8,
    0x0109_dec4,
    0x0109_df58,
    0x0109_f1b4,
    0x0109_f1a8,
    0x0109_cd04,
    0x0109_f190,
    0x0109_b0f8,
    0x0109_ed6c,
    0x0109_ca34,
    0x0109_d890,
    0x0109_f17c,
    0x0109_dab0,
    0x0109_f168,
    0x0109_ecb0,
    0x0109_f158,
    0x0109_f144,
    0x0109_f130,
    0x0109_f124,
    0x0109_d64c,
    0x0109_f118,
    0x0109_d79c,
    0x0109_b6b8,
    0x0109_f10c,
    0x0109_f0f8,
    0x0109_f0e0,
    0x0109_f0d4,
    0x0109_f0c4,
    0x0109_f0a0,
    0x0109_dc94,
    0x0109_de0c,
    0x0109_f090,
    0x0109_f07c,
    0x0109_f064,
    0x0109_f054,
    0x0109_f044,
    0x0109_e314,
    0x0109_e6a0,
    0x0109_e6ec,
    0x0109_e560,
    0x0109_f030,
    0x0109_ea78,
    0x0109_ebd4,
    0x0109_baa4,
    0x0109_f01c,
    0x0109_f010,
    0x0109_cb84,
    0x0109_d43c,
    0x0109_effc,
    0x0109_efec,
    0x0109_efd4,
    0x0109_efc4,
    0x0109_c7a0,
    0x0109_d548,
    0x0109_db9c,
    0x0109_e408,
    0x0109_ce38,
    0x0109_d990,
    0x0109_efac,
    0x0109_ef98,
    0x0109_b7dc,
    0x0109_ef30,
    0x0109_ef70,
    0x0109_ef58,
    0x0109_ef48,
    0x0109_ef84,
];
/// The 19 calls (no arguments) the shutdown makes after the names, before its own chain frees.
const SHUTDOWN_STEPS: [u32; 19] = [
    0x00a9_fda0,
    0x00a9_28b0,
    0x00a5_cf60,
    0x00a9_a120,
    0x00a7_5a40,
    0x00a9_bb60,
    0x00a8_1590,
    0x00a6_f4d0,
    0x00a6_a6f0,
    0x00a8_f620,
    0x00a7_6b30,
    0x00a6_32b0,
    0x00a6_2ae0,
    0x00a9_1930,
    0x00a6_2280,
    0x00a7_e940,
    0x00a8_f730,
    0x00a8_fcc0,
    0x00a8_ff30,
];
/// The last call of the shutdown, reached with a `JMP`.
const SHUTDOWN_LAST_STEP: u32 = 0x00a5_b660;

// Typed from 00a8a280
/// The NiMain module's shutdown (no arguments): when `011f5b80` is set, clears it, passes
/// each of 73 class-name strings to `00a63520`, makes the 19 calls, frees the two block
/// chains and ends with `00a5b660`; otherwise does nothing.
pub fn shutdown_module(e: &mut Engine) {
    if e.mem.u8(MODULE_INITIALIZED) == 0 {
        return;
    }
    e.mem.set_u8(MODULE_INITIALIZED, 0);
    for name in SHUTDOWN_NAMES {
        e.call(UNREGISTER_NAME, &args![name]);
    }
    for step in SHUTDOWN_STEPS {
        e.call(step, &args![]);
    }
    typed_call!(FAMILY, 0x00a8_a200, free_first_chain(e));
    typed_call!(FAMILY, 0x00a8_a240, free_second_chain(e));
    e.call(SHUTDOWN_LAST_STEP, &args![]);
}

// Typed from 00a8a670
/// Frees the buffer (+4) of a pool block with `NiFree`.
pub fn pool_block_free(e: &mut Engine, this: Ptr) {
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(FREE_BLOCK, &args![buffer]);
}

// Typed from 00a8a680
/// The `NiLinesData` constructor (by the vtable it stores; `thiscall`, `RET 0x1c`): the
/// vertex count (the low 16 bits of its word), five geometry words and the connection flags.
/// Runs the `NiGeometryData` constructor (`00a67b20`) with the count word, the first
/// geometry word, 0 and the other four, stores the vtable, then the flags at +0x40; with no
/// flags given it allocates one byte per vertex (`00aa1070`) and sets them to 1, 0, 1, 0, ...
/// Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn lines_data_construct(
    e: &mut Engine,
    this: Ptr,
    vertices: u32,
    geometry_1: u32,
    geometry_2: u32,
    geometry_3: u32,
    geometry_4: u32,
    geometry_5: u32,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    e.call(
        GEOMETRY_DATA_CONSTRUCT,
        &args![base, vertices, geometry_1, 0u32, geometry_2, geometry_3, geometry_4, geometry_5],
    );
    e.mem.set_u32(base, NI_LINES_DATA_VTABLE);
    if flags != 0 {
        e.mem.set_u32(base + LINES_FLAGS, flags);
        return this;
    }
    let count = super::low_half(vertices);
    let block = e.call(POOL_ALLOCATE, &args![u32::from(count)]).u32();
    e.mem.set_u32(base + LINES_FLAGS, block);
    let mut i = 0u16;
    while i < count {
        let block = e.mem.u32(base + LINES_FLAGS);
        e.mem.set_u8(
            block.wrapping_add(u32::from(i)),
            !super::low_byte(u32::from(i)) & 1,
        );
        i += 1;
    }
    this
}

// Typed from 00a8a700
/// The creation function of `NiLinesData`: a new 0x44-byte object (`00aa13e0`, the
/// `NiGeometryData` default constructor `00a67c00`, the class's vtable, no flags at +0x40),
/// or null when the allocation fails.
pub fn lines_data_create(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![NI_LINES_DATA_SIZE]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(GEOMETRY_DATA_DEFAULT_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, NI_LINES_DATA_VTABLE);
    e.mem.set_u32(block + LINES_FLAGS, 0);
    Ptr::new(block)
}
