//! `BSCore/memorypool` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A `MemoryPool` hands out blocks of one size from a reserved address range
//! (`pHeap`), committing 4 KiB pages with `VirtualAlloc` as it needs them.
//! Free blocks form a doubly linked list (`FreePoolBlock`, written into the
//! free blocks themselves); a per-page `u16` counts the blocks in use, with
//! `0xffff` marking an uncommitted page. Two global tables find pools by
//! block size and by address (one entry per 16 MiB).

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::units::platform::MEMORY_MANAGER;

/// `0040fbf0`: acquires a recursive lock (`this` = the lock; one word, the
/// caller's name). Its release is inlined in every locked function here.
const LOCK: u32 = 0x0040_fbf0;
/// `MemoryManager::Deallocate` (`00aa4060`, `this` = the memory manager).
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `00aa6800`: the pool's destructor body (another unit's range): releases
/// the pages and the page counts.
const POOL_DESTRUCTOR: u32 = 0x00aa_6800;
/// `00aa7260` (`fastcall`, the pool): sorts the free list through `00aa70c0`
/// when it holds more than one block.
const SORT_FREE_LIST: u32 = 0x00aa_7260;
/// `_memset` (CRT, cdecl: block, byte, count).
const MEMSET: u32 = 0x00ec_61c0;
/// Import slots of `VirtualAlloc` and `VirtualFree` (`kernel32`, stdcall).
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const VIRTUAL_FREE: u32 = 0x00fd_f10c;

/// `MEM_COMMIT`, `MEM_DECOMMIT`, `PAGE_READWRITE` (Windows constants the
/// calls pass).
const MEM_COMMIT: u32 = 0x1000;
const MEM_DECOMMIT: u32 = 0x4000;
const PAGE_READWRITE: u32 = 4;
/// Bytes per page the pool commits.
const PAGE_BYTES: u32 = 0x1000;
/// A page's in-use count while the page is not committed.
const PAGE_UNCOMMITTED: u16 = 0xffff;

/// `MemoryPool::pMemoryPoolsBySize` (Xbox PDB, static): 0x100 entries on
/// the PC, indexed by block size / 4.
pub const POOLS_BY_SIZE: u32 = 0x011f_67b8;
/// `MemoryPool::pMemoryPoolsByAddress` (Xbox PDB, static): 0x100 entries
/// on the PC, one per 16 MiB of address space.
pub const POOLS_BY_ADDRESS: u32 = 0x011f_63b8;
/// Entries of each table on the PC.
const TABLE_ENTRIES: u32 = 0x100;

/// Names the callers pass to the lock (never read by it).
const NAME_ALLOCATE: u32 = 0x010a_27dc;
const NAME_FREE: u32 = 0x010a_27f4;
const NAME_FREE_UNUSED_PAGES: u32 = 0x010a_2808;

crate::image! {
    /// `MemoryPool` (Xbox PDB, 0x30 bytes there); 0x80 bytes on the PC (the
    /// creator `00aa3cc0` allocates 0x80), with the lock at +0x20 and the
    /// counters from +0x40. Offsets are the PC code's. Addresses are kept
    /// as `u32`, since the code does arithmetic on them.
    pub struct MemoryPool / MemoryPoolImage: 0x80 {
0x00 pDescription: u32,
0x04 pHeap: u32,
0x08 pFreeHead: u32,
0xc reserved_c: [u8; 20],
0x20 uiOwningThread: u32,
0x24 uiLockCount: u32,
0x28 reserved_28: [u8; 24],
0x40 iAlignedBlockSize: u32,
0x44 iHighCommitedPages: u32,
0x48 pPageRefCount: u32,
0x4C iNumPages: u32,
0x50 iPoolSize: u32,
0x54 iNumFreeBlocks: u32,
0x58 iNumCommittedPages: u32,
0x5c reserved_5c: [u8; 36],
}

    /// `MemoryPool::FreePoolBlock` (Xbox PDB): written into a free block.
    pub struct FreePoolBlock / FreePoolBlockImage: 0x08 {
0x00 pPrevious: u32,
0x04 pNext: u32,
}

    /// `MemoryPoolStats` (Xbox PDB), 0x28 bytes.
    pub struct MemoryPoolStats / MemoryPoolStatsImage: 0x28 {
0x00 pDesc: u32,
0x04 iOverhead: u32,
0x08 iBlockSize: u32,
0x0C iReservedMem: u32,
0x10 iReservedPages: u32,
0x14 iCommittedMem: u32,
0x18 iCommittedPages: u32,
0x1C iHighCommittedPages: u32,
0x20 iFreeBlocks: u32,
0x24 iUsedBlocks: u32,
}
}

/// Takes the pool's lock (`0040fbf0` on +0x20) under the given name.
fn lock(e: &mut Engine, this: Ptr<MemoryPool>, name: u32) {
    e.call(LOCK, &args![this.addr().wrapping_add(0x20), name]);
}

/// The lock release the compiler inlined: decrements the count and clears
/// the owner when it reaches 0.
fn unlock(e: &mut Engine, this: Ptr<MemoryPool>) {
    let count = e.get(this, MemoryPool::uiLockCount).wrapping_sub(1);
    e.set(this, MemoryPool::uiLockCount, count);
    if count == 0 {
        e.set(this, MemoryPool::uiOwningThread, 0);
    }
}

/// Address of page `index`'s in-use count.
fn page_count_addr(e: &Engine, this: Ptr<MemoryPool>, index: u32) -> u32 {
    e.get(this, MemoryPool::pPageRefCount)
        .wrapping_add(index.wrapping_mul(2))
}

/// The page holding `block`.
fn page_of(e: &Engine, this: Ptr<MemoryPool>, block: u32) -> u32 {
    block.wrapping_sub(e.get(this, MemoryPool::pHeap)) >> 12
}

/// Entry `index` of a 4-byte global table.
fn table_entry(table: u32, index: u32) -> u32 {
    table.wrapping_add(index.wrapping_mul(4))
}

/// The number of 16 MiB address-table entries the pool's range covers.
fn address_entries(e: &Engine, this: Ptr<MemoryPool>) -> u32 {
    let size = e.get(this, MemoryPool::iPoolSize);
    let mut entries = size >> 24;
    if size % 0x0100_0000 != 0 {
        entries += 1;
    }
    entries
}

// Typed from 00aa6610
/// Commits page `index` of the pool: stores its address in `*page_out` and
/// commits it (`VirtualAlloc(page, 0x1000, MEM_COMMIT, PAGE_READWRITE)`).
/// Returns whether the commit succeeded.
pub fn fn_00aa6610(e: &mut Engine, this: Ptr<MemoryPool>, index: u32, page_out: Ptr) -> bool {
    let page = (index << 12).wrapping_add(e.get(this, MemoryPool::pHeap));
    e.mem.set_u32(page_out.addr(), page);
    let page = e.mem.u32(page_out.addr());
    let result = e
        .call(
            VIRTUAL_ALLOC,
            &args![page, PAGE_BYTES, MEM_COMMIT, PAGE_READWRITE],
        )
        .u32();
    result != 0
}

// Typed from 00aa6650
/// Decommits one page (`VirtualFree(page, 0x1000, MEM_DECOMMIT)`); the pool
/// and the page index the caller passes are not read. Returns whether it
/// succeeded.
pub fn fn_00aa6650(e: &mut Engine, _this: Ptr<MemoryPool>, _unused_1: u32, page: u32) -> bool {
    e.call(VIRTUAL_FREE, &args![page, PAGE_BYTES, MEM_DECOMMIT])
        .u32()
        != 0
}

// Typed from 00aa6840
/// `MemoryPool::InitPools` (Xbox PDB): clears both pool tables.
pub fn memory_pool_init_pools(e: &mut Engine) {
    for i in 0..TABLE_ENTRIES {
        e.mem.set_u32(table_entry(POOLS_BY_SIZE, i), 0);
    }
    for i in 0..TABLE_ENTRIES {
        e.mem.set_u32(table_entry(POOLS_BY_ADDRESS, i), 0);
    }
}

// Typed from 00aa68a0
/// Destroys every pool of the by-size table: runs the pool's destructor
/// (`00aa6800`), frees it through the memory manager and clears the entry.
pub fn fn_00aa68a0(e: &mut Engine) {
    for i in 0..TABLE_ENTRIES {
        let entry = table_entry(POOLS_BY_SIZE, i);
        let pool = e.mem.u32(entry);
        if pool != 0 {
            e.call(POOL_DESTRUCTOR, &args![pool]);
            // The inlined scalar deleting destructor's flag is the constant 1.
            e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, pool]);
        }
        e.mem.set_u32(entry, 0);
    }
}

// Typed from 00aa6920
/// Stores the pool in the by-size table at `size / 4`.
pub fn fn_00aa6920(e: &mut Engine, this: Ptr<MemoryPool>, size: u32) {
    e.mem
        .set_u32(table_entry(POOLS_BY_SIZE, size >> 2), this.addr());
}

// Typed from 00aa6950
/// Clears the by-size table's entry at `size / 4` (`this` is not read).
pub fn fn_00aa6950(e: &mut Engine, _this: Ptr, size: u32) {
    e.mem.set_u32(table_entry(POOLS_BY_SIZE, size >> 2), 0);
}

// Typed from 00aa6980
/// Registers the pool: in the by-size table at its block size / 4, and in
/// the by-address table for every 16 MiB its range covers (from the entry
/// of `pHeap`, the size rounded up).
pub fn fn_00aa6980(e: &mut Engine, this: Ptr<MemoryPool>) {
    let size_index = e.get(this, MemoryPool::iAlignedBlockSize) >> 2;
    e.mem
        .set_u32(table_entry(POOLS_BY_SIZE, size_index), this.addr());
    let entries = address_entries(e, this);
    let first = e.get(this, MemoryPool::pHeap) >> 24;
    for i in 0..entries {
        e.mem.set_u32(
            table_entry(POOLS_BY_ADDRESS, first.wrapping_add(i)),
            this.addr(),
        );
    }
}

// Typed from 00aa6a10
/// Unregisters the pool: clears the entries [`fn_00aa6980`] wrote.
pub fn fn_00aa6a10(e: &mut Engine, this: Ptr<MemoryPool>) {
    let size_index = e.get(this, MemoryPool::iAlignedBlockSize) >> 2;
    e.mem.set_u32(table_entry(POOLS_BY_SIZE, size_index), 0);
    let entries = address_entries(e, this);
    let first = e.get(this, MemoryPool::pHeap) >> 24;
    for i in 0..entries {
        e.mem
            .set_u32(table_entry(POOLS_BY_ADDRESS, first.wrapping_add(i)), 0);
    }
}

// Typed from 00aa6aa0
/// `MemoryPool::Allocate` (Xbox PDB): under the pool's lock, takes the
/// first free block. With no free block it commits the first uncommitted
/// page (returning 0 when there is none or the commit fails), sets its count
/// to 0, adds all its blocks to the free list and counts the page (raising
/// the high-water mark). The taken block's page count goes up by one. The
/// one stack word (the size the memory manager passes) is not read.
pub fn memory_pool_allocate(e: &mut Engine, this: Ptr<MemoryPool>, _unused_1: u32) -> u32 {
    lock(e, this, NAME_ALLOCATE);
    if e.get(this, MemoryPool::pFreeHead) == 0 {
        let index = typed_call!(FAMILY, 0x00aa_6db0, fn_00aa6db0(e, this));
        if index == u32::MAX {
            unlock(e, this);
            return 0;
        }
        let blocks_per_page = PAGE_BYTES / e.get(this, MemoryPool::iAlignedBlockSize);
        let committed = e.with_stack(4, |e, page_out| {
            let ok = typed_call!(FAMILY, 0x00aa_6610, fn_00aa6610(e, this, index, page_out));
            (ok, e.mem.u32(page_out.addr()))
        });
        let (ok, page) = committed;
        if !ok {
            unlock(e, this);
            return 0;
        }
        let count = page_count_addr(e, this, index);
        e.mem.set_u16(count, 0);
        for i in 0..blocks_per_page {
            let block_size = e.get(this, MemoryPool::iAlignedBlockSize);
            let block = i.wrapping_mul(block_size).wrapping_add(page);
            typed_call!(
                FAMILY,
                0x00aa_6e00,
                memory_pool_add_free_block(e, this, block)
            );
        }
        let pages = e.get(this, MemoryPool::iNumCommittedPages).wrapping_add(1);
        e.set(this, MemoryPool::iNumCommittedPages, pages);
        if pages > e.get(this, MemoryPool::iHighCommitedPages) {
            e.set(this, MemoryPool::iHighCommitedPages, pages);
        }
    }
    let mut block = 0;
    let head = e.get(this, MemoryPool::pFreeHead);
    if head != 0 {
        block = head;
        let next = e.get(Ptr::<FreePoolBlock>::new(head), FreePoolBlock::pNext);
        e.set(this, MemoryPool::pFreeHead, next);
        typed_call!(FAMILY, 0x00aa_6e60, fn_00aa6e60(e, this, head));
        let count = page_count_addr(e, this, page_of(e, this, block));
        let used = e.mem.u16(count).wrapping_add(1);
        e.mem.set_u16(count, used);
    }
    unlock(e, this);
    block
}

// Typed from 00aa6c70
/// `MemoryPool::Free` (Xbox PDB): null does nothing; otherwise, under the
/// pool's lock, puts the block at the head of the free list and lowers its
/// page's count.
pub fn memory_pool_free(e: &mut Engine, this: Ptr<MemoryPool>, block: u32) {
    if block == 0 {
        return;
    }
    lock(e, this, NAME_FREE);
    typed_call!(
        FAMILY,
        0x00aa_6e00,
        memory_pool_add_free_block(e, this, block)
    );
    let count = page_count_addr(e, this, page_of(e, this, block));
    let used = e.mem.u16(count).wrapping_sub(1);
    e.mem.set_u16(count, used);
    unlock(e, this);
}

// Typed from 00aa6d00
/// Fills the `MemoryPoolStats` at `result` (built in a cleared local, then
/// copied): description, overhead (`2 * pages + 0x80`), block size,
/// reserved bytes and pages, committed bytes and pages, the high-water
/// mark, free blocks, and used blocks (committed bytes / block size - free
/// blocks). Returns `result`.
pub fn fn_00aa6d00(e: &mut Engine, this: Ptr<MemoryPool>, result: Ptr) -> Ptr {
    e.with_stack(0x28, |e, local| {
        e.call(MEMSET, &args![local, 0u32, 0x28u32]);
        let stats: Ptr<MemoryPoolStats> = local.cast();
        let pages = e.get(this, MemoryPool::iNumPages);
        let committed = e.get(this, MemoryPool::iNumCommittedPages);
        let block_size = e.get(this, MemoryPool::iAlignedBlockSize);
        let free_blocks = e.get(this, MemoryPool::iNumFreeBlocks);
        let description = e.get(this, MemoryPool::pDescription);
        e.set(stats, MemoryPoolStats::pDesc, description);
        e.set(
            stats,
            MemoryPoolStats::iOverhead,
            pages.wrapping_mul(2).wrapping_add(0x80),
        );
        e.set(stats, MemoryPoolStats::iBlockSize, block_size);
        let pool_size = e.get(this, MemoryPool::iPoolSize);
        e.set(stats, MemoryPoolStats::iReservedMem, pool_size);
        e.set(stats, MemoryPoolStats::iReservedPages, pages);
        e.set(stats, MemoryPoolStats::iCommittedMem, committed << 12);
        e.set(stats, MemoryPoolStats::iCommittedPages, committed);
        let high = e.get(this, MemoryPool::iHighCommitedPages);
        e.set(stats, MemoryPoolStats::iHighCommittedPages, high);
        e.set(stats, MemoryPoolStats::iFreeBlocks, free_blocks);
        let committed_bytes = e.get(stats, MemoryPoolStats::iCommittedMem);
        let block_size = e.get(this, MemoryPool::iAlignedBlockSize);
        let free_blocks = e.get(this, MemoryPool::iNumFreeBlocks);
        e.set(
            stats,
            MemoryPoolStats::iUsedBlocks,
            (committed_bytes / block_size).wrapping_sub(free_blocks),
        );
        for i in 0..10 {
            let word = e.mem.u32(local.addr() + 4 * i);
            e.mem.set_u32(result.addr().wrapping_add(4 * i), word);
        }
    });
    result
}

// Typed from 00aa6db0
/// The first uncommitted page (count `0xffff`), or `0xffffffff` when every
/// page is committed.
pub fn fn_00aa6db0(e: &mut Engine, this: Ptr<MemoryPool>) -> u32 {
    let mut index = 0u32;
    while index < e.get(this, MemoryPool::iNumPages) {
        let count = page_count_addr(e, this, index);
        if e.mem.u16(count) == PAGE_UNCOMMITTED {
            return index;
        }
        index += 1;
    }
    u32::MAX
}

// Typed from 00aa6e00
/// `MemoryPool::AddFreeBlock` (Xbox PDB): puts the block at the head of the
/// free list and counts it.
pub fn memory_pool_add_free_block(e: &mut Engine, this: Ptr<MemoryPool>, block: u32) {
    let node: Ptr<FreePoolBlock> = Ptr::new(block);
    e.set(node, FreePoolBlock::pPrevious, 0);
    let head = e.get(this, MemoryPool::pFreeHead);
    e.set(node, FreePoolBlock::pNext, head);
    if head != 0 {
        e.set(
            Ptr::<FreePoolBlock>::new(head),
            FreePoolBlock::pPrevious,
            block,
        );
    }
    e.set(this, MemoryPool::pFreeHead, block);
    let free = e.get(this, MemoryPool::iNumFreeBlocks).wrapping_add(1);
    e.set(this, MemoryPool::iNumFreeBlocks, free);
}

// Typed from 00aa6e60
/// Unlinks a free block from its neighbours (not from `pFreeHead`) and
/// lowers the free-block count.
pub fn fn_00aa6e60(e: &mut Engine, this: Ptr<MemoryPool>, block: u32) {
    let node: Ptr<FreePoolBlock> = Ptr::new(block);
    let previous = e.get(node, FreePoolBlock::pPrevious);
    if previous != 0 {
        let next = e.get(node, FreePoolBlock::pNext);
        e.set(
            Ptr::<FreePoolBlock>::new(previous),
            FreePoolBlock::pNext,
            next,
        );
    }
    let next = e.get(node, FreePoolBlock::pNext);
    if next != 0 {
        let previous = e.get(node, FreePoolBlock::pPrevious);
        e.set(
            Ptr::<FreePoolBlock>::new(next),
            FreePoolBlock::pPrevious,
            previous,
        );
    }
    let free = e.get(this, MemoryPool::iNumFreeBlocks).wrapping_sub(1);
    e.set(this, MemoryPool::iNumFreeBlocks, free);
}

// Typed from 00aa6eb0
/// Releases an unused page: optionally sorts the free list first
/// (`00aa7260`), then cuts the page's blocks out of the free list as one run
/// (from the page's first block to its last, which sorting makes adjacent),
/// uncounts them, decommits the page, marks it uncommitted and lowers the
/// committed-page count.
pub fn fn_00aa6eb0(e: &mut Engine, this: Ptr<MemoryPool>, index: u32, sort: bool) {
    let page = (index << 12).wrapping_add(e.get(this, MemoryPool::pHeap));
    if sort {
        e.call(SORT_FREE_LIST, &args![this]);
    }
    let first: Ptr<FreePoolBlock> = Ptr::new(page);
    let blocks_per_page = PAGE_BYTES / e.get(this, MemoryPool::iAlignedBlockSize);
    let last_offset = blocks_per_page
        .wrapping_sub(1)
        .wrapping_mul(e.get(this, MemoryPool::iAlignedBlockSize));
    let last: Ptr<FreePoolBlock> = Ptr::new(last_offset.wrapping_add(page));
    let previous = e.get(first, FreePoolBlock::pPrevious);
    let after = e.get(last, FreePoolBlock::pNext);
    if previous != 0 {
        e.set(
            Ptr::<FreePoolBlock>::new(previous),
            FreePoolBlock::pNext,
            after,
        );
    } else {
        e.set(this, MemoryPool::pFreeHead, after);
    }
    let after = e.get(last, FreePoolBlock::pNext);
    if after != 0 {
        let previous = e.get(first, FreePoolBlock::pPrevious);
        e.set(
            Ptr::<FreePoolBlock>::new(after),
            FreePoolBlock::pPrevious,
            previous,
        );
    }
    let free = e
        .get(this, MemoryPool::iNumFreeBlocks)
        .wrapping_sub(blocks_per_page);
    e.set(this, MemoryPool::iNumFreeBlocks, free);
    typed_call!(FAMILY, 0x00aa_6650, fn_00aa6650(e, this, index, page));
    let count = page_count_addr(e, this, index);
    e.mem.set_u16(count, PAGE_UNCOMMITTED);
    let pages = e.get(this, MemoryPool::iNumCommittedPages).wrapping_sub(1);
    e.set(this, MemoryPool::iNumCommittedPages, pages);
}

// Typed from 00aa6f90
/// `MemoryPool::FreeUnusedPages` (Xbox PDB): under the pool's lock,
/// releases every committed page with no block in use, sorting the free
/// list once before the first release.
pub fn memory_pool_free_unused_pages(e: &mut Engine, this: Ptr<MemoryPool>) {
    lock(e, this, NAME_FREE_UNUSED_PAGES);
    let mut sorted = false;
    let mut index = 0u32;
    while index < e.get(this, MemoryPool::iNumPages) {
        let count = page_count_addr(e, this, index);
        if e.mem.u16(count) == 0 {
            if !sorted {
                e.call(SORT_FREE_LIST, &args![this]);
                sorted = true;
            }
            typed_call!(FAMILY, 0x00aa_6eb0, fn_00aa6eb0(e, this, index, false));
        }
        index += 1;
    }
    unlock(e, this);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_6610, fn_00aa6610(Ptr<MemoryPool>, u32, Ptr) -> bool),
        entry!(0x00aa_6650, fn_00aa6650(Ptr<MemoryPool>, u32, u32) -> bool),
        entry!(0x00aa_6840, memory_pool_init_pools()),
        entry!(0x00aa_68a0, fn_00aa68a0()),
        entry!(0x00aa_6920, fn_00aa6920(Ptr<MemoryPool>, u32)),
        entry!(0x00aa_6950, fn_00aa6950(Ptr, u32)),
        entry!(0x00aa_6980, fn_00aa6980(Ptr<MemoryPool>)),
        entry!(0x00aa_6a10, fn_00aa6a10(Ptr<MemoryPool>)),
        entry!(
            0x00aa_6aa0,
            memory_pool_allocate(Ptr<MemoryPool>, u32) -> u32
        ),
        entry!(0x00aa_6c70, memory_pool_free(Ptr<MemoryPool>, u32)),
        entry!(0x00aa_6d00, fn_00aa6d00(Ptr<MemoryPool>, Ptr) -> Ptr),
        entry!(0x00aa_6db0, fn_00aa6db0(Ptr<MemoryPool>) -> u32),
        entry!(
            0x00aa_6e00,
            memory_pool_add_free_block(Ptr<MemoryPool>, u32)
        ),
        entry!(0x00aa_6e60, fn_00aa6e60(Ptr<MemoryPool>, u32)),
        entry!(0x00aa_6eb0, fn_00aa6eb0(Ptr<MemoryPool>, u32, bool)),
        entry!(0x00aa_6f90, memory_pool_free_unused_pages(Ptr<MemoryPool>)),
    ]
}
