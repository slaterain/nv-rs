//! `BSCore/scrapheap` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `ScrapHeap` is a stack-like allocator over one reserved 8 MiB address range
//! that it commits as needed; every block carries an 8-byte header (size and
//! previous block) and freeing marks the block, then pops the freed blocks off
//! the top. `ScrapHeapManager` keeps up to 64 committed ranges that heaps have
//! given back, so the next heap can reuse them.
//!
//! Several functions in this unit call the manager singleton accessor
//! (`00866d10`, `ScrapHeapManager::Instance` (Xbox PDB), another unit) and
//! `VirtualAlloc`/`VirtualFree` through their import slots.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::units::platform::MEMORY_MANAGER;

/// `ScrapHeapManager::Instance` (Xbox PDB), `00866d10`, no arguments: returns
/// the manager, creating it first when `011f63b4` is empty.
const MANAGER_INSTANCE: u32 = 0x0086_6d10;
/// The global holding the manager singleton.
const MANAGER_GLOBAL: u32 = 0x011f_63b4;
/// `00866a90`, `thiscall` on the memory manager (`011f6238`) with three
/// stack words (a zero, the retry count, the address of a flag byte): called
/// when a commit failed; returns the new retry count.
const COMMIT_FAILED: u32 = 0x0086_6a90;
/// `0040fbf0`: acquires a recursive lock (`this` = lock; one unread word).
const LOCK: u32 = 0x0040_fbf0;
/// `MemoryManager::Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`).
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Import slots of `VirtualAlloc` and `VirtualFree` (`kernel32`, stdcall).
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const VIRTUAL_FREE: u32 = 0x00fd_f10c;

/// `MEM_COMMIT`, `MEM_RESERVE`, `MEM_DECOMMIT`, `MEM_RELEASE`,
/// `PAGE_READWRITE` (Windows constants the calls pass).
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_DECOMMIT: u32 = 0x4000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 4;

/// Bytes a heap reserves (`0x800000`), and so the largest it can grow to.
const RESERVED_BYTES: u32 = 0x0080_0000;
/// The size `ScrapHeap::ScrapHeap` initializes a heap with.
const DEFAULT_HEAP_SIZE: u32 = 0x1_0000;
/// Heaps no larger than this are never shrunk.
const SHRINK_FLOOR: u32 = 0x1_0000;
/// Bit 31 of a block header's size word: the block has been freed.
const FREED_FLAG: u32 = 0x8000_0000;
/// Size of a block header (`ScrapHeap::Header`).
const HEADER_BYTES: u32 = 8;
/// Committed ranges the manager can keep (`0x40`).
const MAX_BUFFERS: u32 = 0x40;

/// Names the callers pass to the lock (never read by it).
const NAME_REQUEST_BUFFER: u32 = 0x010a_2724;
const NAME_RELEASE_BUFFER: u32 = 0x010a_2748;
const NAME_FREE_ALL_BUFFERS: u32 = 0x010a_276c;
const NAME_FREE_BUFFERS: u32 = 0x010a_2790;

crate::image! {
    /// `ScrapHeap` (Xbox PDB), 0x14 bytes (`iThreadLock` at +0x10 is not
    /// touched by this unit; 0x14 is also the size `BSScrapMap` gives it).
    /// The pointer fields are kept as `u32` addresses, since the code does
    /// arithmetic on them.
    pub struct ScrapHeap / ScrapHeapImage: 0x14 {
0x00 pMemHeap: u32,
0x04 pCurrentStackLoc: u32,
0x08 pEndHeap: u32,
0x0C pLastBlock: u32,
0x10 reserved_10: [u8; 4],
}

    /// `ScrapHeap::Header` (Xbox PDB): in front of every block.
    pub struct ScrapHeapHeader / ScrapHeapHeaderImage: 0x08 {
0x00 iSize: u32,
0x04 pPrev: u32,
}

    /// `ScrapHeapBuffer` (Xbox PDB): one committed range kept by the manager.
    pub struct ScrapHeapBuffer / ScrapHeapBufferImage: 0x08 {
0x00 pBuffer: u32,
0x04 iCommittedSize: u32,
}

    /// `ScrapHeapManager` (Xbox PDB), 0x240 bytes on the PC (the creation
    /// allocates 0x240): 64 buffers of 8 bytes, then these. The PDB's layout
    /// differs (512-byte table, `BufferLock` at +0x208); the offsets here are
    /// the PC code's.
    pub struct ScrapHeapManager / ScrapHeapManagerImage: 0x240 {
0x0 reserved_0: [u8; 512],
0x200 iBufferCount: u32,
0x204 iBufferTotalSize: u32,
0x208 reserved_208: [u8; 24],
0x220 uiOwningThread: u32,
0x224 uiLockCount: u32,
0x228 reserved_228: [u8; 24],
}
}

/// The singleton manager (`ScrapHeapManager::Instance`, another unit).
fn instance(e: &mut Engine) -> Ptr<ScrapHeapManager> {
    e.call(MANAGER_INSTANCE, &args![]).ptr()
}

/// Entry `index` of the manager's buffer table.
fn buffer_entry(manager: Ptr<ScrapHeapManager>, index: u32) -> Ptr<ScrapHeapBuffer> {
    manager.cast::<ScrapHeapBuffer>().index(index, 8)
}

/// The manager's lock: the address `BufferLock` sits at.
fn buffer_lock(manager: Ptr<ScrapHeapManager>) -> Ptr {
    manager.byte_add(0x220)
}

/// Takes the buffer lock (`0040fbf0`) under the given call-site name.
fn lock_buffers(e: &mut Engine, manager: Ptr<ScrapHeapManager>, name: u32) {
    e.call(LOCK, &args![buffer_lock(manager), name]);
}

/// The lock release the compiler inlined at the end of every locked
/// function: decrements the count and clears the owner when it reaches 0.
fn unlock_buffers(e: &mut Engine, manager: Ptr<ScrapHeapManager>) {
    let count = e
        .get(manager, ScrapHeapManager::uiLockCount)
        .wrapping_sub(1);
    e.set(manager, ScrapHeapManager::uiLockCount, count);
    if count == 0 {
        // The compiler inlined BSSpinLock's final x86 store here (for example
        // 00aa5bea and 00aa5c68). It must publish the buffer table before
        // another native thread claims the lock, just as 0040fba0 must.
        if e.mem.is_shared() {
            if let Some(owner) = e.mem.atomic_u32(buffer_lock(manager).addr()) {
                owner.store(0, std::sync::atomic::Ordering::Release);
                return;
            }
            std::sync::atomic::fence(std::sync::atomic::Ordering::Release);
        }
        e.set(manager, ScrapHeapManager::uiOwningThread, 0);
    }
}

// Typed from 00aa53f0
/// `ScrapHeap::ScrapHeap` (Xbox PDB): initializes the heap with 0x10000
/// bytes and returns it.
pub fn scrap_heap_scrap_heap(e: &mut Engine, this: Ptr<ScrapHeap>) -> Ptr<ScrapHeap> {
    typed_call!(
        FAMILY,
        0x00aa_57b0,
        scrap_heap_init(e, this, DEFAULT_HEAP_SIZE)
    );
    this
}

// Typed from 00aa5410
/// The constructor taking a size: rounds it up to a multiple of 0x10000
/// (a value already a multiple is kept; otherwise 0x10000 is added and the
/// low 16 bits cleared), initializes the heap with it and returns it.
pub fn fn_00aa5410(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32) -> Ptr<ScrapHeap> {
    let size = if size & 0xffff != 0 {
        size.wrapping_add(0x1_0000) & 0xffff_0000
    } else {
        size
    };
    typed_call!(FAMILY, 0x00aa_57b0, scrap_heap_init(e, this, size));
    this
}

// Typed from 00aa5460
/// Gives the heap's whole range back to the buffer manager
/// (`ReleaseBuffer`, size = end - start) and clears the start and current
/// location (the end and last block stay).
pub fn fn_00aa5460(e: &mut Engine, this: Ptr<ScrapHeap>) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let end = e.get(this, ScrapHeap::pEndHeap);
    let manager = instance(e);
    typed_call!(
        FAMILY,
        0x00aa_5b70,
        scrap_heap_manager_release_buffer(e, manager, start, end.wrapping_sub(start))
    );
    e.set(this, ScrapHeap::pMemHeap, 0);
    e.set(this, ScrapHeap::pCurrentStackLoc, 0);
}

// Typed from 00aa54a0
/// `ScrapHeap::Allocate` (Xbox PDB): takes `size` bytes from the top of the
/// heap, the returned address aligned to `alignment` (0 = unaligned), after
/// its 8-byte header, which records the size and links the previous block.
/// When the block would reach the end of the committed range and the range
/// is still below 0x800000 bytes, the heap first grows by a doubling of its
/// size that covers the need (`ExpandBuffer`). Returns 0 when it does not
/// fit.
pub fn scrap_heap_allocate(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32, alignment: u32) -> u32 {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    let mut data = top.wrapping_add(HEADER_BYTES);
    let misalignment = if alignment != 0 {
        alignment.wrapping_sub(1) & data
    } else {
        0
    };
    let header = if misalignment != 0 {
        data = alignment.wrapping_sub(misalignment).wrapping_add(data);
        data.wrapping_sub(HEADER_BYTES)
    } else {
        top
    };
    let block_end = data.wrapping_add(size);

    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    let committed = heap_end.wrapping_sub(start);
    if block_end >= heap_end && committed < RESERVED_BYTES {
        let needed = block_end.wrapping_sub(heap_end);
        let mut doubled = committed.wrapping_add(committed);
        let mut extra = committed;
        while extra < needed {
            doubled = doubled.wrapping_shl(1);
            extra = doubled.wrapping_sub(committed);
        }
        let manager = instance(e);
        typed_call!(
            FAMILY,
            0x00aa_5e30,
            scrap_heap_manager_expand_buffer(e, manager, start, committed, extra)
        );
        let heap_end = e.get(this, ScrapHeap::pEndHeap);
        e.set(this, ScrapHeap::pEndHeap, heap_end.wrapping_add(extra));
    }

    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    if block_end < heap_end {
        let header: Ptr<ScrapHeapHeader> = Ptr::new(header);
        e.set(header, ScrapHeapHeader::iSize, size);
        let last = e.get(this, ScrapHeap::pLastBlock);
        e.set(header, ScrapHeapHeader::pPrev, last);
        e.set(this, ScrapHeap::pLastBlock, header.addr());
        e.set(this, ScrapHeap::pCurrentStackLoc, block_end);
        data
    } else {
        0
    }
}

// Typed from 00aa55e0
/// Allocation entry with four stack words (`RET 0x10`): the first is the
/// size and the last the alignment, the two between are never read; it
/// forwards to [`scrap_heap_allocate`].
pub fn fn_00aa55e0(
    e: &mut Engine,
    this: Ptr<ScrapHeap>,
    size: u32,
    _unused_1: u32,
    _unused_2: u32,
    alignment: u32,
) -> u32 {
    e.call(0x00aa_54a0, &args![this, size, alignment]).u32()
}

// Typed from 00aa5610
/// `ScrapHeap::Deallocate` (Xbox PDB): marks the block freed (nothing for
/// null or a block already freed), pops freed blocks off the top (the
/// current location becomes the end of the newest live block, or the start
/// of the heap when none is left) and, when more than half of a heap larger
/// than 0x10000 bytes is then unused, decommits that half
/// (`00aa5e90`) and lowers the end by it.
pub fn scrap_heap_deallocate(e: &mut Engine, this: Ptr<ScrapHeap>, block: u32) {
    if block == 0 {
        return;
    }
    let header: Ptr<ScrapHeapHeader> = Ptr::new(block.wrapping_sub(HEADER_BYTES));
    let size_word = e.get(header, ScrapHeapHeader::iSize);
    if size_word & FREED_FLAG != 0 {
        return;
    }
    e.set(header, ScrapHeapHeader::iSize, size_word | FREED_FLAG);

    loop {
        let last = e.get(this, ScrapHeap::pLastBlock);
        if last == 0 {
            let start = e.get(this, ScrapHeap::pMemHeap);
            e.set(this, ScrapHeap::pCurrentStackLoc, start);
            break;
        }
        let last: Ptr<ScrapHeapHeader> = Ptr::new(last);
        let last_size = e.get(last, ScrapHeapHeader::iSize);
        if last_size & FREED_FLAG == 0 {
            let end_of_block = last
                .addr()
                .wrapping_add(last_size)
                .wrapping_add(HEADER_BYTES);
            e.set(this, ScrapHeap::pCurrentStackLoc, end_of_block);
            break;
        }
        let previous = e.get(last, ScrapHeapHeader::pPrev);
        e.set(this, ScrapHeap::pLastBlock, previous);
    }

    let start = e.get(this, ScrapHeap::pMemHeap);
    let heap_end = e.get(this, ScrapHeap::pEndHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    let committed = heap_end.wrapping_sub(start);
    let half = committed >> 1;
    if half < heap_end.wrapping_sub(top) && committed > SHRINK_FLOOR {
        let manager = instance(e);
        typed_call!(
            FAMILY,
            0x00aa_5e90,
            scrap_heap_manager_decommit_tail(e, manager, start, committed, half)
        );
        e.set(this, ScrapHeap::pEndHeap, heap_end.wrapping_sub(half));
    }
}

// Typed from 00aa5710
/// The size recorded in a block's header with the freed flag cleared; 0 for
/// null. `this` is not read.
pub fn fn_00aa5710(e: &mut Engine, _this: Ptr<ScrapHeap>, block: u32) -> u32 {
    if block == 0 {
        return 0;
    }
    let header: Ptr<ScrapHeapHeader> = Ptr::new(block.wrapping_sub(HEADER_BYTES));
    e.get(header, ScrapHeapHeader::iSize) & !FREED_FLAG
}

// Typed from 00aa5740
/// Empties the heap: the current location returns to the start and the
/// last block is cleared. Takes one stack word (`RET 4`) that it never
/// reads.
pub fn fn_00aa5740(e: &mut Engine, this: Ptr<ScrapHeap>, _unused_1: u32) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    e.set(this, ScrapHeap::pCurrentStackLoc, start);
    e.set(this, ScrapHeap::pLastBlock, 0);
}

// Typed from 00aa5770
/// Walks the block chain from the newest block to the oldest when the heap
/// is not empty and does nothing with it (a compiled-out consistency check:
/// the loop only reads each header's previous-block link).
pub fn fn_00aa5770(e: &mut Engine, this: Ptr<ScrapHeap>) {
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    if top != start {
        let mut block = e.get(this, ScrapHeap::pLastBlock);
        while block != 0 {
            block = e.get(Ptr::<ScrapHeapHeader>::new(block), ScrapHeapHeader::pPrev);
        }
    }
}

// Typed from 00aa57b0
/// `ScrapHeap::Init` (Xbox PDB): takes a buffer of `size` bytes from the
/// manager's `RequestBuffer`, which may hand back a larger one and then
/// raises the size in place; the heap spans the size as updated.
pub fn scrap_heap_init(e: &mut Engine, this: Ptr<ScrapHeap>, size: u32) {
    let manager = instance(e);
    // The size is the function's own stack argument, which `RequestBuffer`
    // is given the address of and may overwrite.
    let (start, size) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        let start = typed_call!(
            FAMILY,
            0x00aa_59b0,
            scrap_heap_manager_request_buffer(e, manager, slot)
        );
        (start, e.mem.u32(slot.addr()))
    });
    e.set(this, ScrapHeap::pMemHeap, start);
    e.set(this, ScrapHeap::pCurrentStackLoc, start);
    e.set(this, ScrapHeap::pEndHeap, start.wrapping_add(size));
    e.set(this, ScrapHeap::pLastBlock, 0);
}

// Typed from 00aa5800
/// Counts the blocks not yet freed, walking the chain from the newest
/// block (0 for an empty heap).
pub fn fn_00aa5800(e: &mut Engine, this: Ptr<ScrapHeap>) -> i32 {
    let mut live = 0;
    let start = e.get(this, ScrapHeap::pMemHeap);
    let top = e.get(this, ScrapHeap::pCurrentStackLoc);
    if top != start {
        let mut block = e.get(this, ScrapHeap::pLastBlock);
        while block != 0 {
            let header: Ptr<ScrapHeapHeader> = Ptr::new(block);
            if e.get(header, ScrapHeapHeader::iSize) & FREED_FLAG == 0 {
                live += 1;
            }
            block = e.get(header, ScrapHeapHeader::pPrev);
        }
    }
    live
}

// Typed from 00aa5860
/// `ScrapHeapManager` constructor: no buffers, no total, lock free.
pub fn fn_00aa5860(e: &mut Engine, this: Ptr<ScrapHeapManager>) -> Ptr<ScrapHeapManager> {
    e.set(this, ScrapHeapManager::iBufferCount, 0);
    e.set(this, ScrapHeapManager::iBufferTotalSize, 0);
    e.set(this, ScrapHeapManager::uiOwningThread, 0);
    e.set(this, ScrapHeapManager::uiLockCount, 0);
    this
}

// Typed from 00aa58b0
/// Frees every buffer of the manager (`FreeAllBuffers`).
pub fn fn_00aa58b0(e: &mut Engine, this: Ptr<ScrapHeapManager>) {
    e.call(0x00aa_5c80, &args![this]);
}

// Typed from 00aa58d0
// Translation incomplete: 00aa58d0 - the compiler's exception frame (FS:[0] chain with the /GS cookie value) is not translated.
/// Creates the manager singleton: allocates 0x240 bytes from the memory
/// manager, constructs the manager in them when the allocation succeeded
/// and stores the result (null when it failed) in the singleton global.
pub fn fn_00aa58d0(e: &mut Engine) {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x240u32])
        .ptr::<ScrapHeapManager>();
    let manager = if block.is_null() {
        block
    } else {
        typed_call!(FAMILY, 0x00aa_5860, fn_00aa5860(e, block))
    };
    e.set_global(MANAGER_GLOBAL, manager.addr());
}

// Typed from 00aa5950
/// Destroys the manager singleton: frees all its buffers, releases its
/// memory and clears the singleton global (also when there was none).
pub fn fn_00aa5950(e: &mut Engine) {
    let manager: Ptr<ScrapHeapManager> = Ptr::new(e.global(MANAGER_GLOBAL));
    if !manager.is_null() {
        typed_call!(FAMILY, 0x00aa_58b0, fn_00aa58b0(e, manager));
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, manager]);
    }
    e.set_global(MANAGER_GLOBAL, 0u32);
}

// Typed from 00aa59b0
/// `ScrapHeapManager::RequestBuffer` (Xbox PDB): returns a committed range
/// of at least `*size` bytes. With no kept buffers it reserves and commits a
/// new range (`00aa5ec0`). Otherwise, under the lock, it takes the first
/// kept buffer that is large enough (and then writes that buffer's size to
/// `*size`) or, when none is, the largest one, extended by committing the
/// missing bytes after it (`ExpandBuffer`); `*size` is left as requested in
/// the second case.
pub fn scrap_heap_manager_request_buffer(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    size: Ptr,
) -> u32 {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        let wanted = e.mem.u32(size.addr());
        return typed_call!(FAMILY, 0x00aa_5ec0, fn_00aa5ec0(e, this, wanted));
    }
    lock_buffers(e, this, NAME_REQUEST_BUFFER);
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        let wanted = e.mem.u32(size.addr());
        let buffer = typed_call!(FAMILY, 0x00aa_5ec0, fn_00aa5ec0(e, this, wanted));
        unlock_buffers(e, this);
        return buffer;
    }
    let mut largest_size = 0;
    let mut largest_index = 0;
    let mut index = 0;
    while index < e.get(this, ScrapHeapManager::iBufferCount) {
        let entry = buffer_entry(this, index);
        let committed = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        if committed >= e.mem.u32(size.addr()) {
            e.mem.set_u32(size.addr(), committed);
            let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
            typed_call!(FAMILY, 0x00aa_5f50, fn_00aa5f50(e, this, index));
            unlock_buffers(e, this);
            return buffer;
        }
        if committed > largest_size {
            largest_size = committed;
            largest_index = index;
        }
        index += 1;
    }
    let buffer = e.get(buffer_entry(this, largest_index), ScrapHeapBuffer::pBuffer);
    typed_call!(FAMILY, 0x00aa_5f50, fn_00aa5f50(e, this, largest_index));
    let wanted = e.mem.u32(size.addr());
    typed_call!(
        FAMILY,
        0x00aa_5e30,
        scrap_heap_manager_expand_buffer(
            e,
            this,
            buffer,
            largest_size,
            wanted.wrapping_sub(largest_size)
        )
    );
    unlock_buffers(e, this);
    buffer
}

// Typed from 00aa5b70
/// `ScrapHeapManager::ReleaseBuffer` (Xbox PDB): keeps the range for reuse
/// (appends it to the table and adds its size to the total), or releases
/// it (`FreeBuffer`) when 64 are already kept. The full-table release is
/// done once before the lock is taken and again under it, as the code does.
pub fn scrap_heap_manager_release_buffer(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    buffer: u32,
    size: u32,
) {
    if e.get(this, ScrapHeapManager::iBufferCount) >= MAX_BUFFERS {
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
    }
    lock_buffers(e, this, NAME_RELEASE_BUFFER);
    let count = e.get(this, ScrapHeapManager::iBufferCount);
    if count >= MAX_BUFFERS {
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
    } else {
        let entry = buffer_entry(this, count);
        e.set(entry, ScrapHeapBuffer::pBuffer, buffer);
        e.set(entry, ScrapHeapBuffer::iCommittedSize, size);
        e.set(this, ScrapHeapManager::iBufferCount, count.wrapping_add(1));
        let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
        e.set(
            this,
            ScrapHeapManager::iBufferTotalSize,
            total.wrapping_add(size),
        );
    }
    unlock_buffers(e, this);
}

// Typed from 00aa5c80
/// `ScrapHeapManager::FreeAllBuffers` (Xbox PDB): under the lock, releases
/// every kept range and empties the table (nothing to do when it is
/// empty).
pub fn scrap_heap_manager_free_all_buffers(e: &mut Engine, this: Ptr<ScrapHeapManager>) {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        return;
    }
    lock_buffers(e, this, NAME_FREE_ALL_BUFFERS);
    let mut index = 0;
    while index < e.get(this, ScrapHeapManager::iBufferCount) {
        let entry = buffer_entry(this, index);
        let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
        let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
        index += 1;
    }
    e.set(this, ScrapHeapManager::iBufferCount, 0);
    e.set(this, ScrapHeapManager::iBufferTotalSize, 0);
    unlock_buffers(e, this);
}

// Typed from 00aa5d40
/// `ScrapHeapManager::FreeBuffers` (Xbox PDB): under the lock, releases the
/// newest kept ranges until at least `wanted` bytes are freed or none is
/// left, subtracts what was freed from the total and returns it (0 without
/// taking the lock when the table is empty).
pub fn scrap_heap_manager_free_buffers(
    e: &mut Engine,
    this: Ptr<ScrapHeapManager>,
    wanted: u32,
) -> u32 {
    if e.get(this, ScrapHeapManager::iBufferCount) == 0 {
        return 0;
    }
    lock_buffers(e, this, NAME_FREE_BUFFERS);
    let mut freed = 0u32;
    while e.get(this, ScrapHeapManager::iBufferCount) != 0 && freed < wanted {
        let last = e.get(this, ScrapHeapManager::iBufferCount).wrapping_sub(1);
        let entry = buffer_entry(this, last);
        let buffer = e.get(entry, ScrapHeapBuffer::pBuffer);
        let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
        freed = freed.wrapping_add(size);
        typed_call!(
            FAMILY,
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(e, this, buffer, size)
        );
        e.set(this, ScrapHeapManager::iBufferCount, last);
    }
    let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
    e.set(
        this,
        ScrapHeapManager::iBufferTotalSize,
        total.wrapping_sub(freed),
    );
    unlock_buffers(e, this);
    freed
}

/// Runs `VirtualAlloc(address, size, MEM_COMMIT, PAGE_READWRITE)` until it
/// succeeds; after each failure calls `00866a90` (which may free memory)
/// with the retry count and takes its result as the new count.
fn commit_until_success(e: &mut Engine, address: u32, size: u32) {
    let mut retries = 0u32;
    e.with_stack(4, |e, flag| loop {
        let committed = e
            .call(
                VIRTUAL_ALLOC,
                &args![address, size, MEM_COMMIT, PAGE_READWRITE],
            )
            .u32();
        if committed != 0 {
            break;
        }
        e.mem.set_u8(flag.addr(), 1);
        retries = e
            .call(COMMIT_FAILED, &args![MEMORY_MANAGER, 0u32, retries, flag])
            .u32();
    });
}

// Typed from 00aa5e30
/// `ScrapHeapManager::ExpandBuffer` (Xbox PDB): commits `extra` more bytes
/// directly after the `size` committed ones at `base`, retrying until the
/// system grants it.
pub fn scrap_heap_manager_expand_buffer(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    base: u32,
    size: u32,
    extra: u32,
) {
    commit_until_success(e, base.wrapping_add(size), extra);
}

// Typed from 00aa5e90
/// Decommits the last `amount` bytes of the `size` committed bytes at
/// `base` (`VirtualFree` with `MEM_DECOMMIT`). The Xbox PDB has no name for
/// it.
pub fn scrap_heap_manager_decommit_tail(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    base: u32,
    size: u32,
    amount: u32,
) {
    let tail = base.wrapping_add(size).wrapping_sub(amount);
    e.call(VIRTUAL_FREE, &args![tail, amount, MEM_DECOMMIT]);
}

// Typed from 00aa5ec0
/// Reserves a new 0x800000-byte range and commits its first `size` bytes
/// (retrying like [`scrap_heap_manager_expand_buffer`]); returns the start.
/// `this` is not read.
pub fn fn_00aa5ec0(e: &mut Engine, _this: Ptr<ScrapHeapManager>, size: u32) -> u32 {
    let base = e
        .call(
            VIRTUAL_ALLOC,
            &args![0u32, RESERVED_BYTES, MEM_RESERVE, PAGE_READWRITE],
        )
        .u32();
    commit_until_success(e, base, size);
    base
}

// Typed from 00aa5f30
/// `ScrapHeapManager::FreeBuffer` (Xbox PDB): releases the range at
/// `buffer` (`VirtualFree` with `MEM_RELEASE`). The second stack word is
/// never read.
pub fn scrap_heap_manager_free_buffer(
    e: &mut Engine,
    _this: Ptr<ScrapHeapManager>,
    buffer: u32,
    _unused_1: u32,
) {
    e.call(VIRTUAL_FREE, &args![buffer, 0u32, MEM_RELEASE]);
}

// Typed from 00aa5f50
/// Removes entry `index` from the buffer table: lowers the count, subtracts
/// the entry's size from the total and, unless it was the last entry, moves
/// the last entry into its place.
pub fn fn_00aa5f50(e: &mut Engine, this: Ptr<ScrapHeapManager>, index: u32) {
    let count = e.get(this, ScrapHeapManager::iBufferCount).wrapping_sub(1);
    e.set(this, ScrapHeapManager::iBufferCount, count);
    let entry = buffer_entry(this, index);
    let total = e.get(this, ScrapHeapManager::iBufferTotalSize);
    let size = e.get(entry, ScrapHeapBuffer::iCommittedSize);
    e.set(
        this,
        ScrapHeapManager::iBufferTotalSize,
        total.wrapping_sub(size),
    );
    if index < count {
        let last = buffer_entry(this, count);
        let last_buffer = e.get(last, ScrapHeapBuffer::pBuffer);
        let last_size = e.get(last, ScrapHeapBuffer::iCommittedSize);
        e.set(entry, ScrapHeapBuffer::pBuffer, last_buffer);
        e.set(entry, ScrapHeapBuffer::iCommittedSize, last_size);
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_53f0,
            scrap_heap_scrap_heap(Ptr<ScrapHeap>) -> Ptr<ScrapHeap>
        ),
        entry!(
            0x00aa_5410,
            fn_00aa5410(Ptr<ScrapHeap>, u32) -> Ptr<ScrapHeap>
        ),
        entry!(0x00aa_5460, fn_00aa5460(Ptr<ScrapHeap>)),
        entry!(
            0x00aa_54a0,
            scrap_heap_allocate(Ptr<ScrapHeap>, u32, u32) -> u32
        ),
        entry!(
            0x00aa_55e0,
            fn_00aa55e0(Ptr<ScrapHeap>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_5610, scrap_heap_deallocate(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5710, fn_00aa5710(Ptr<ScrapHeap>, u32) -> u32),
        entry!(0x00aa_5740, fn_00aa5740(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5770, fn_00aa5770(Ptr<ScrapHeap>)),
        entry!(0x00aa_57b0, scrap_heap_init(Ptr<ScrapHeap>, u32)),
        entry!(0x00aa_5800, fn_00aa5800(Ptr<ScrapHeap>) -> i32),
        entry!(
            0x00aa_5860,
            fn_00aa5860(Ptr<ScrapHeapManager>) -> Ptr<ScrapHeapManager>
        ),
        entry!(0x00aa_58b0, fn_00aa58b0(Ptr<ScrapHeapManager>)),
        entry!(0x00aa_58d0, fn_00aa58d0()),
        entry!(0x00aa_5950, fn_00aa5950()),
        entry!(
            0x00aa_59b0,
            scrap_heap_manager_request_buffer(Ptr<ScrapHeapManager>, Ptr) -> u32
        ),
        entry!(
            0x00aa_5b70,
            scrap_heap_manager_release_buffer(Ptr<ScrapHeapManager>, u32, u32)
        ),
        entry!(
            0x00aa_5c80,
            scrap_heap_manager_free_all_buffers(Ptr<ScrapHeapManager>)
        ),
        entry!(
            0x00aa_5d40,
            scrap_heap_manager_free_buffers(Ptr<ScrapHeapManager>, u32) -> u32
        ),
        entry!(
            0x00aa_5e30,
            scrap_heap_manager_expand_buffer(Ptr<ScrapHeapManager>, u32, u32, u32)
        ),
        entry!(
            0x00aa_5e90,
            scrap_heap_manager_decommit_tail(Ptr<ScrapHeapManager>, u32, u32, u32)
        ),
        entry!(0x00aa_5ec0, fn_00aa5ec0(Ptr<ScrapHeapManager>, u32) -> u32),
        entry!(
            0x00aa_5f30,
            scrap_heap_manager_free_buffer(Ptr<ScrapHeapManager>, u32, u32)
        ),
        entry!(0x00aa_5f50, fn_00aa5f50(Ptr<ScrapHeapManager>, u32)),
    ]
}
