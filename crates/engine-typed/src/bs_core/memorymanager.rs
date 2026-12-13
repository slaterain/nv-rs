//! `BSCore/memorymanager` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::memorypool::{MemoryPool, POOLS_BY_ADDRESS};
use engine_core::prelude::*;
use engine_core::units::platform::MEMORY_MANAGER;

// Typed from 00aa4030
/// Allocation wrapper: forwards only the size but consumes all four stack
/// words (RET 0x10). The final three arguments are unread by this body.
pub fn allocate_with_context(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    e.call(0x00aa_3e40, &args![this, size]).ptr()
}

/// The CRT `free` (`_free`, `00ecd291`, cdecl, one word).
const CRT_FREE: u32 = 0x00ec_d291;

// Typed from 00aa42c0
/// No map name (the sibling of `00aa4030`, the allocation wrapper above): thiscall with two
/// stack words (`RET 8`), the memory manager as `this`. It passes the first word, the block, to
/// the CRT `free` and returns nothing; `this` and the second word are never read.
pub fn fn_00aa42c0(e: &mut Engine, _this: Ptr, block: Ptr, _unused_2: u32) {
    e.call(CRT_FREE, &args![block]);
}

crate::image! {
    /// `MemoryManager` (Xbox PDB, 0x34c bytes there). The PC build has no `m_rlog`,
    /// `pSysmemBlockList`, `pAllocationLog`, `pUsageTracker` or `kContextTracker`, so every
    /// field below sits 0x40 (`bInitialized`) or 0x20c (the rest) lower than in the PDB, as
    /// the PC code's offsets show; the size is the PDB's less 0x20c (not confirmed on the PC).
    pub struct MemoryManager / MemoryManagerImage: 0x140 {
0x000 bInitialized: u8,
0x1 reserved_1: [u8; 1],
0x002 iNumHeaps: u16,
0x004 iNumPhysicalHeaps: u16,
0x6 reserved_6: [u8; 2],
0x008 ppHeaps: u32,
0xc reserved_c: [u8; 280],
0x124 ppPhysicalHeaps: u32,
0x128 reserved_128: [u8; 1],
0x129 bAllowPoolUse: u8,
0x12a reserved_12a: [u8; 22],
}
}

/// `pHeapsByContextA` (Xbox PDB): the 0x108 bytes at `+0xc` the teardown clears.
const HEAPS_BY_CONTEXT: u32 = 0x00c;
const HEAPS_BY_CONTEXT_BYTES: u32 = 0x108;
/// `kThreadScrapHeapMap` (Xbox PDB, a `BSMap<unsigned long,ScrapHeap *>`): its hash size at
/// `+4` and bucket array at `+8`.
const THREAD_SCRAP_HEAP_MAP: u32 = 0x114;
/// The thread block's word at `+0x2b4` (the allocation context the memory manager saves, sets
/// and restores).
const TLS_CONTEXT: u32 = 0x2b4;

/// `MemoryManager::Allocate` (`00aa3e40`, thiscall, one word) and `Deallocate` (`00aa4060`,
/// thiscall, one word), both platform stand-ins.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// `_memset` (`00ec61c0`) and `_memcpy` (`00ec44d0`), cdecl, three words.
const MEMSET: u32 = 0x00ec_61c0;
const MEMCPY: u32 = 0x00ec_44d0;
/// `00483710` (thiscall): the empty base destructor body the map puts in `TESForm`'s unit.
const EMPTY_BASE: u32 = 0x0048_3710;

/// `MemoryPool::InitPools` (`00aa6840`), `MemoryManager::SpecifyMemoryLayout` (`00866e00`,
/// thiscall) and `MemoryManager::SpecifyPools` (`00866770`, thiscall), the map's names.
const MEMORY_POOL_INIT_POOLS: u32 = 0x00aa_6840;
const SPECIFY_MEMORY_LAYOUT: u32 = 0x0086_6e00;
const SPECIFY_POOLS: u32 = 0x0086_6770;

// Typed from 00aa39c0
/// `MemoryManager::Initialize` (Xbox PDB): `MemoryPool::InitPools` (called with `ECX` still
/// `this`, which it does not take), `SpecifyMemoryLayout`, `bInitialized = 1`,
/// `SpecifyPools`, `00483710(this)`, and 0 in the thread block's word at `+0x2b4`.
pub fn memory_manager_initialize(e: &mut Engine, this: Ptr<MemoryManager>) {
    e.call(MEMORY_POOL_INIT_POOLS, &args![]);
    e.call(SPECIFY_MEMORY_LAYOUT, &args![this]);
    e.set(this, MemoryManager::bInitialized, 1);
    e.call(SPECIFY_POOLS, &args![this]);
    e.call(EMPTY_BASE, &args![this]);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, 0);
}

/// `00a0c850` (thiscall, three words: the position, the key and the value out-parameters;
/// the map iterator step), `ScrapHeap`'s destructor body `00aa5460` (thiscall), `00ae91f0`
/// (thiscall on the map; unnamed), `00aa5950` and `00aa68a0` (no arguments) and `00aa4a60`
/// (thiscall on the map: the map's destructor shape).
const MAP_STEP: u32 = 0x00a0_c850;
const SCRAP_HEAP_DTOR: u32 = 0x00aa_5460;
const MAP_CLEAR: u32 = 0x00ae_91f0;
const RELEASE: u32 = 0x00aa_5950;
const RELEASE_POOLS: u32 = 0x00aa_68a0;
const MAP_DTOR: u32 = 0x00aa_4a60;

/// Deletes each non-null heap of the array at `array_field` (as many as the `u16` at
/// `count_field`, read for every step) through its vtable slot 0 with 1, clears each entry
/// (the array pointer read again for every access), then hands the array to `Deallocate` on
/// the singleton. Nothing happens when the array pointer is null.
fn delete_heaps(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    array_field: Field<MemoryManager, u32>,
    count_field: Field<MemoryManager, u16>,
) {
    if e.get(this, array_field) == 0 {
        return;
    }
    let mut index: u16 = 0;
    while index < e.get(this, count_field) {
        let heap = e.mem.u32(e.get(this, array_field) + index as u32 * 4);
        if heap != 0 {
            e.vcall(heap, 0, &args![1u32]);
        }
        let slot = e.get(this, array_field) + index as u32 * 4;
        e.mem.set_u32(slot, 0);
        index = index.wrapping_add(1);
    }
    let array = e.get(this, array_field);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, array]);
}

// Typed from 00aa3a40
// Translation incomplete: 00aa3a40 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec47) is not translated
/// Unnamed in the map: the memory manager's teardown (thiscall). Finds the first non-empty
/// bucket of the thread scrap-heap map, then steps through the map with `00a0c850` (position,
/// key and value in a 12-byte stack frame) and, for each non-null `ScrapHeap`, runs
/// `00aa5460` and hands it to `Deallocate` on the singleton. Then `00ae91f0` on the map,
/// `00aa5950()`, `00483710(this)`, `00aa68a0()`, clears `pHeapsByContextA` (0x108 bytes) and
/// `bInitialized`, deletes the `iNumHeaps` heaps of `ppHeaps` and the `iNumPhysicalHeaps` of
/// `ppPhysicalHeaps` (slot 0 with 1) and frees both arrays, and ends with `00aa4a60` on the
/// map. The compiler folded the delete flag of the scrap heaps' destructor to a constant 1, so
/// they are always freed.
pub fn fn_00aa3a40(e: &mut Engine, this: Ptr<MemoryManager>) {
    let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
    let mut first = 0;
    let mut bucket = 0u32;
    while bucket < e.mem.u32(map + 4) {
        let entry = e.mem.u32(e.mem.u32(map + 8) + bucket * 4);
        if entry != 0 {
            first = entry;
            break;
        }
        bucket += 1;
    }
    e.with_stack(0xc, |e, frame| {
        // EBP-0x10: the position; EBP-0x14: the key; EBP-0x18: the value.
        let (position, key, value) = (frame.addr() + 8, frame.addr() + 4, frame.addr());
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.call(MAP_STEP, &args![map, position, key, value]);
            let heap = e.mem.u32(value);
            if heap != 0 {
                e.call(SCRAP_HEAP_DTOR, &args![heap]);
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, heap]);
            }
        }
    });
    e.call(MAP_CLEAR, &args![map]);
    e.call(RELEASE, &args![]);
    e.call(EMPTY_BASE, &args![this]);
    e.call(RELEASE_POOLS, &args![]);
    e.call(
        MEMSET,
        &args![this.addr() + HEAPS_BY_CONTEXT, 0u32, HEAPS_BY_CONTEXT_BYTES],
    );
    e.set(this, MemoryManager::bInitialized, 0);
    delete_heaps(e, this, MemoryManager::ppHeaps, MemoryManager::iNumHeaps);
    delete_heaps(
        e,
        this,
        MemoryManager::ppPhysicalHeaps,
        MemoryManager::iNumPhysicalHeaps,
    );
    e.call(MAP_DTOR, &args![map]);
}

/// The `MemoryPool` constructor (`00aa66a0`, thiscall, three words) and destructor body
/// (`00aa6800`, thiscall).
const MEMORY_POOL_CTOR: u32 = 0x00aa_66a0;
const MEMORY_POOL_DTOR: u32 = 0x00aa_6800;

// Typed from 00aa3cc0
// Translation incomplete: 00aa3cc0 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec75) is not translated
/// Unnamed in the map: creates a `MemoryPool` (thiscall, three words: the block size and two
/// words for the pool's constructor). Saves the thread block's context word (`+0x2b4`) and
/// sets it to 3; a block size below 8 only restores it. Otherwise it clears `bAllowPoolUse`,
/// allocates 0x80 bytes from the singleton, constructs the pool there (`00aa66a0(size, first,
/// second)`, 0 when the allocation failed) and, when the pool's `pHeap` (`+4`) is 0, destroys
/// it (`00aa6800`, then `Deallocate`; the delete flag is folded to 1). Then it sets
/// `bAllowPoolUse` and restores the context word. The pool's `+4` is read even when the
/// allocation failed, as the code does.
pub fn fn_00aa3cc0(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    block_size: u32,
    first: u32,
    second: u32,
) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, 3);
    if block_size < 8 {
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_CONTEXT, saved);
        return;
    }
    e.set(this, MemoryManager::bAllowPoolUse, 0);
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x80u32]).u32();
    let pool = if block != 0 {
        e.call(MEMORY_POOL_CTOR, &args![block, block_size, first, second])
            .u32()
    } else {
        0
    };
    if e.mem.u32(pool.wrapping_add(4)) == 0 && pool != 0 {
        e.call(MEMORY_POOL_DTOR, &args![pool]);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, pool]);
    }
    e.set(this, MemoryManager::bAllowPoolUse, 1);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

/// `_realloc` (`00eccf5d`, cdecl: block, size).
const REALLOC: u32 = 0x00ec_cf5d;

// Typed from 00aa4150
/// Unnamed in the map: reallocation (thiscall, two words: the block and the new size, `RET
/// 8`). When `00aa44c0` knows the block's size, allocates `size` bytes with `Allocate` (on
/// `this`), copies the smaller of the two sizes, and frees the old block with `Deallocate` (on
/// `this`); otherwise it is `_realloc(block, size)`. Returns the new block.
pub fn fn_00aa4150(e: &mut Engine, this: Ptr<MemoryManager>, block: u32, size: u32) -> u32 {
    let mut old_size = e.call(0x00aa_44c0, &args![this, block]).u32();
    if old_size == 0 {
        return e.call(REALLOC, &args![block, size]).u32();
    }
    let new_block = e.call(ALLOCATE, &args![this, size]).u32();
    if old_size > size {
        old_size = size;
    }
    e.call(MEMCPY, &args![new_block, block, old_size]);
    e.call(DEALLOCATE, &args![this, block]);
    new_block
}

/// `_malloc` (`00ecd1c7`, cdecl, one word).
const MALLOC: u32 = 0x00ec_d1c7;

// Typed from 00aa4290
/// Unnamed in the map (the sibling of `00aa42c0`): thiscall with two stack words (`RET 8`);
/// returns `_malloc(size)`. `this` and the second word are never read.
pub fn fn_00aa4290(e: &mut Engine, _this: Ptr, size: u32, _unused_2: u32) -> u32 {
    e.call(MALLOC, &args![size]).u32()
}

/// The import slot of KERNEL32 `GetCurrentThreadId` (`00fdf1d0`).
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
/// `00a1e380` (thiscall, two words: the key and the value out-parameter; the map lookup) and
/// `BSMapBase<void*,BlockMemPage*>::SetAt` (`00aa4860`, thiscall, two words; the map's name for
/// the shared body).
const MAP_GET_AT: u32 = 0x00a1_e380;
const MAP_SET_AT: u32 = 0x00aa_4860;
/// `ScrapHeap::ScrapHeap` (`00aa53f0`, thiscall; the map's name).
const SCRAP_HEAP_CTOR: u32 = 0x00aa_53f0;

// Typed from 00aa42e0
// Translation incomplete: 00aa42e0 - the compiler's exception frame (FS:[0] chain, state at EBP-4, handler 00f1ec9b) is not translated
/// `MemoryManager::GetThreadScrapHeap` (Xbox PDB): looks up the current thread's id in the
/// thread scrap-heap map (`00a1e380`, the result in a stack word cleared first); when there
/// is none, allocates 0x10 bytes from the singleton, constructs a `ScrapHeap` there (0 when
/// the allocation failed) and stores it in the map (`00aa4860`). Returns the heap.
pub fn memory_manager_get_thread_scrap_heap(e: &mut Engine, this: Ptr<MemoryManager>) -> Ptr {
    let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    let map = this.addr() + THREAD_SCRAP_HEAP_MAP;
    e.with_stack(4, |e, heap_at| {
        e.mem.set_u32(heap_at.addr(), 0);
        e.call(MAP_GET_AT, &args![map, thread, heap_at]);
        if e.mem.u32(heap_at.addr()) == 0 {
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x10u32]).u32();
            let heap = if block != 0 {
                e.call(SCRAP_HEAP_CTOR, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(heap_at.addr(), heap);
            let heap = e.mem.u32(heap_at.addr());
            e.call(MAP_SET_AT, &args![map, thread, heap]);
        }
        Ptr::new(e.mem.u32(heap_at.addr()))
    })
}

/// `00aa45a0` and `00aa4610` (thiscall, one word each: the heap that holds a block, or 0) and
/// `__msize` (`00ecd31f`, cdecl, one word).
const HEAP_FOR_BLOCK: u32 = 0x00aa_45a0;
const PHYSICAL_HEAP_FOR_BLOCK: u32 = 0x00aa_4610;
const MSIZE: u32 = 0x00ec_d31f;

// Typed from 00aa44c0
/// Unnamed in the map: the size of a block (thiscall, one word, `RET 4`). When the pool for
/// the block's 16 MiB (`MemoryPool::pMemoryPoolsByAddress[block >> 24]`) holds it (`pHeap <=
/// block < pHeap + iPoolSize`), the pool's `iAlignedBlockSize`; else, when `00aa45a0` or else
/// `00aa4610` finds a heap for it, that heap's vtable slot `0x24` with the block and 0; else
/// `__msize(block)`.
pub fn fn_00aa44c0(e: &mut Engine, this: Ptr<MemoryManager>, block: u32) -> u32 {
    let pool: Ptr<MemoryPool> = Ptr::new(e.mem.u32(POOLS_BY_ADDRESS + (block >> 24) * 4));
    if !pool.is_null() {
        let start = e.get(pool, MemoryPool::pHeap);
        let inside = block >= start && {
            let start = e.get(pool, MemoryPool::pHeap);
            let size = e.get(pool, MemoryPool::iPoolSize);
            block < start.wrapping_add(size)
        };
        if inside {
            return e.get(pool, MemoryPool::iAlignedBlockSize);
        }
    }
    let heap = e.call(HEAP_FOR_BLOCK, &args![this, block]).u32();
    if heap != 0 {
        return e.vcall(heap, 0x24, &args![block, 0u32]).u32();
    }
    let heap = e.call(PHYSICAL_HEAP_FOR_BLOCK, &args![this, block]).u32();
    if heap != 0 {
        return e.vcall(heap, 0x24, &args![block, 0u32]).u32();
    }
    e.call(MSIZE, &args![block]).u32()
}

// Typed from 00aa3a10
/// Unnamed in the engine map (no code references it; `thiscall`, no stack words): clears the
/// thread block's word at +0x2b4 (the allocation context, `*(*(FS:[0x2c]) + _tls_index * 4)`
/// with the index at `0126fd98`) and sets the byte at `this` to 1. Answers `this` (left in
/// `EAX`).
pub fn fn_00aa3a10(e: &mut Engine, this: Ptr) -> Ptr {
    let thread = e.tls();
    e.mem.set_u32(thread + TLS_CONTEXT, 0);
    e.mem.set_u8(this.addr(), 1);
    this
}

// Typed from 00aa41e0
/// Unnamed in the engine map (no code references it; `thiscall`, two stack words it does
/// not read, `RET 8`): answers 0.
pub fn fn_00aa41e0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00aa41f0
/// Unnamed in the engine map (no code references it; `thiscall`, three stack words it does
/// not read, `RET 0xc`): does nothing.
pub fn fn_00aa41f0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32, _unused_3: u32) {}

// Typed from 00aa4200
/// Unnamed in the map: the reallocation the `Reallocate` wrapper at `00aa2340` calls
/// (`thiscall`, five stack words, `RET 0x14`; only the block and the new size are read).
/// When `00aa44c0` knows the block's size, allocates `size` bytes with `Allocate` (on
/// `this`), copies the smaller of the two sizes and frees the old block with `Deallocate`
/// (on `this`); otherwise it is `_realloc(block, size)`. Returns the new block.
pub fn fn_00aa4200(
    e: &mut Engine,
    this: Ptr<MemoryManager>,
    block: u32,
    size: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let mut old_size = e.call(0x00aa_44c0, &args![this, block]).u32();
    if old_size == 0 {
        return e.call(REALLOC, &args![block, size]).u32();
    }
    let new_block = e.call(ALLOCATE, &args![this, size]).u32();
    if old_size > size {
        old_size = size;
    }
    e.call(MEMCPY, &args![new_block, block, old_size]);
    e.call(DEALLOCATE, &args![this, block]);
    new_block
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_3a10, fn_00aa3a10(Ptr)-> Ptr),
        entry!(0x00aa_41e0, fn_00aa41e0(Ptr, u32, u32)-> u32),
        entry!(0x00aa_41f0, fn_00aa41f0(Ptr, u32, u32, u32)),
        entry!(
            0x00aa_4200,
            fn_00aa4200(Ptr<MemoryManager>, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_4030, allocate_with_context(Ptr, u32, u32, u32, u32)-> Ptr),
        entry!(0x00aa_42c0, fn_00aa42c0(Ptr, Ptr, u32)),
        entry!(0x00aa_39c0, memory_manager_initialize(Ptr<MemoryManager>)),
        entry!(0x00aa_3a40, fn_00aa3a40(Ptr<MemoryManager>)),
        entry!(0x00aa_3cc0, fn_00aa3cc0(Ptr<MemoryManager>, u32, u32, u32)),
        entry!(
            0x00aa_4150,
            fn_00aa4150(Ptr<MemoryManager>, u32, u32) -> u32
        ),
        entry!(0x00aa_4290, fn_00aa4290(Ptr, u32, u32)-> u32),
        entry!(
            0x00aa_42e0,
            memory_manager_get_thread_scrap_heap(Ptr<MemoryManager>) -> Ptr
        ),
        entry!(0x00aa_44c0, fn_00aa44c0(Ptr<MemoryManager>, u32) -> u32),
    ]
}
