//! Gamebryo's allocators as the PC build links them (batch gamebryo-049, part a): the translation's
//! `nisystem/allocator_support.rs` (the start-up's allocator holder, its getter and constructor,
//! `BSNiAllocator`'s constructor and the bare `RET` the release build folds empty functions into),
//! `nisystem/bsniallocator.rs` (`BSNiAllocator`, which hands every request to the game's memory
//! manager) and `nisystem/nistandardallocator.rs` (`NiStandardAllocator` with its small-object
//! allocator of 256 `NiFixedAllocator`s, one per block size up to 0x100 bytes).
//!
//! **Native.** The exe's order of reads, stores and calls stays: a size behind a pointer is read
//! again wherever the exe reads it again, since the memory manager's calls may change it. The
//! module's own functions call each other with `typed_call!`; the memory manager (`011f6238`'s
//! allocate, free, reallocate and their tracked forms), the large-block heap (`00aa1130`,
//! `00aa1190`, `00aa1250`, `00aa1170`), the `NiFixedAllocator`'s own members and the
//! critical-section imports are called by address; `memset` and `memcpy` are the family's. The
//! allocators' own virtual slots stay virtual.
//!
//! **Which thread.** Every thread allocates. No floats.

use super::{mem, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The memory manager object (`011f6238`) and its members (thiscall): allocate (`00aa3e40`: size),
/// free (`00aa4060`: block), reallocate (`00aa4150`: block, size), the tracked allocate
/// (`00aa4030`: size and three context words) and the tracked reallocate (`00aa4200`: block, size
/// and three context words).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_REALLOCATE: u32 = 0x00aa_4150;
const MEMORY_ALLOCATE_TRACKED: u32 = 0x00aa_4030;
const MEMORY_REALLOCATE_TRACKED: u32 = 0x00aa_4200;
/// The large-block heap (cdecl): allocate (`00aa1130`: size, alignment), free (`00aa1190`: block),
/// reallocate (`00aa1250`: block, size, alignment) and the chunk array's free (`00aa1170`).
const LARGE_ALLOCATE: u32 = 0x00aa_1130;
const LARGE_FREE: u32 = 0x00aa_1190;
const LARGE_REALLOCATE: u32 = 0x00aa_1250;
const FREE_CHUNKS: u32 = 0x00aa_1170;
/// `NiFixedAllocator`'s members (thiscall): take a block (`00aa35a0`), find a block's chunk
/// (`00aa34b0`: the block) and give a block back (`00aa36f0`: the block).
const FIXED_ALLOCATE: u32 = 0x00aa_35a0;
const FIXED_FIND_CHUNK: u32 = 0x00aa_34b0;
const FIXED_DEALLOCATE: u32 = 0x00aa_36f0;
/// The import slots of `InitializeCriticalSection`, `DeleteCriticalSection`,
/// `EnterCriticalSection` and `LeaveCriticalSection` (stdcall, one word).
const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// The start-up's allocator holder (`011f6080`, a pointer to a one-word block) and the holder of
/// the allocator it was built with (`011f6118`).
const HOLDER: u32 = 0x011f_6080;
const SOURCE_HOLDER: u32 = 0x011f_6118;
/// The size of the block `011f6080` points at.
const HOLDER_SIZE: u32 = 4;
/// The holder's flag byte (+4).
const HOLDER_FLAG: u32 = 4;
/// The allocator's `Initialize` slot.
const INITIALIZE_SLOT: u32 = 0x1c;
/// `BSNiAllocator`'s vtable.
const BS_NI_ALLOCATOR_VTABLE: u32 = 0x010a_2528;

/// `BSNiAllocator`'s aligned kinds: `Allocate` (7), `Deallocate` (10), `Reallocate` (8),
/// `AllocateExternal` (0xd), `DeallocateExternal` (0x10), `ReallocateExternal` (0xe).
const ALIGNED_ALLOCATE: u32 = 7;
const ALIGNED_DEALLOCATE: u32 = 10;
const ALIGNED_REALLOCATE: u32 = 8;
const ALIGNED_ALLOCATE_EXTERNAL: u32 = 0xd;
const ALIGNED_DEALLOCATE_EXTERNAL: u32 = 0x10;
const ALIGNED_REALLOCATE_EXTERNAL: u32 = 0xe;

/// `NiStandardAllocator::ms_pkSmallAlloc` (`011f622c`).
const SMALL_ALLOCATOR: u32 = 0x011f_622c;
/// The small-object allocator's size: 256 `NiFixedAllocator`s and the chunk size word.
const SMALL_ALLOCATOR_SIZE: u32 = 0x10080;
/// The chunk size `Initialize` passes (`0x6400`) and the one the constructor divides by, which is
/// the same constant in the exe, not its argument.
const CHUNK_SIZE: u32 = 0x6400;
/// The number of `NiFixedAllocator`s, the size of one, and the largest block size they take.
const FIXED_COUNT: u32 = 0x100;
const FIXED_SIZE: u32 = 0x100;
const SMALL_LIMIT: u32 = 0x100;
/// The small-object allocator's chunk size word.
const SMALL_CHUNK_SIZE: u32 = FIXED_COUNT * FIXED_SIZE;
/// A `NiFixedAllocator`'s fields: block size, blocks a chunk (byte), chunk array, chunk count,
/// chunk capacity, allocation chunk, deallocation chunk, empty chunk and critical section.
const FIXED_BLOCK_SIZE: u32 = 0x00;
const FIXED_NUM_BLOCKS: u32 = 0x04;
const FIXED_CHUNKS: u32 = 0x08;
const FIXED_NUM_CHUNKS: u32 = 0x0c;
const FIXED_MAX_NUM_CHUNKS: u32 = 0x10;
const FIXED_ALLOC_CHUNK: u32 = 0x14;
const FIXED_DEALLOC_CHUNK: u32 = 0x18;
const FIXED_EMPTY_CHUNK: u32 = 0x1c;
const FIXED_CRITICAL_SECTION: u32 = 0x80;
/// A chunk's size; its first word is its data.
const CHUNK_ENTRY_SIZE: u32 = 8;
/// The most blocks a chunk holds (a byte), and the count a size with none gets: the size times 8.
const MAX_BLOCKS: u32 = 0xff;
const EMPTY_CHUNK_FACTOR: u32 = 8;

/// The size header before a block the caller does not give the size of back.
const HEADER_SIZE: u32 = 4;
/// The alignment that takes a header and the small-object allocator.
const DEFAULT_ALIGNMENT: u32 = 4;
/// "Size not known".
const UNKNOWN_SIZE: u32 = u32::MAX;
/// `NiStandardAllocator`'s event types: aligned allocate (7) and reallocate (8), the aligned free
/// (10), and the external aligned allocate (0xd), free (0x10) and reallocate (0xe).
const EVENT_ALIGNED_ALLOCATE: u32 = 7;
const EVENT_ALIGNED_REALLOCATE: u32 = 8;
const EVENT_ALIGNED_FREE: u32 = 10;
const EVENT_EXTERNAL_ALIGNED_ALLOCATE: u32 = 0xd;
const EVENT_EXTERNAL_ALIGNED_FREE: u32 = 0x10;
const EVENT_EXTERNAL_ALIGNED_REALLOCATE: u32 = 0xe;
/// `NiAllocator`'s `Allocate` (+4) and `Deallocate` (+8) slots.
const ALLOCATE_SLOT: u32 = 4;
const DEALLOCATE_SLOT: u32 = 8;

// Typed from 009fd0f0
/// The holder's allocator (its first word); thiscall, no stack words.
pub fn held_allocator(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr()))
}

// Typed from 00a29680
/// A bare `RET`: the release build's empty functions, with and without a receiver and with any
/// words pushed, none read.
#[inline(always)]
pub fn empty(_e: &mut Engine) {}

// Typed from 00aa2020
/// The start-up's allocator: a one-word block from the memory manager goes to `011f6080`, the
/// allocator held at `011f6118` into it (both read again after the getter), then a jump to its
/// `Initialize` slot.
pub fn initialize_allocator(e: &mut Engine) {
    let holder = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, HOLDER_SIZE])
        .u32();
    let source = e.mem.u32(SOURCE_HOLDER);
    e.mem.set_u32(HOLDER, holder);
    let allocator = typed_call!(
        FAMILY,
        0x009f_d0f0,
        held_allocator(e, Ptr::<()>::new(source))
    );
    let holder = e.mem.u32(HOLDER);
    e.mem.set_u32(holder, allocator.addr());
    let holder = e.mem.u32(HOLDER);
    let allocator = e.mem.u32(holder);
    e.vcall(allocator, INITIALIZE_SLOT, &args![]);
}

// Typed from 00aa21d0
/// The holder's constructor (`RET 4`): the allocator and a clear flag byte.
pub fn construct_holder(e: &mut Engine, this: Ptr, allocator: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), allocator.addr());
    e.mem.set_u8(this.addr().wrapping_add(HOLDER_FLAG), 0);
    this
}

// Typed from 00aa2230
/// `BSNiAllocator`'s constructor: its vtable.
pub fn construct_allocator(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), BS_NI_ALLOCATOR_VTABLE);
    this
}

/// `raw` moved up by `alignment - ((alignment - 1) & raw)` (byte arithmetic, so at least one
/// byte), with that distance in the byte before it.
fn align_block(e: &mut Engine, raw: u32, alignment: u8) -> u32 {
    let shift = alignment.wrapping_sub(alignment.wrapping_sub(1) & raw.to_le_bytes()[0]);
    let aligned = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(aligned.wrapping_sub(1), shift);
    aligned
}

/// The block an aligned `memory` was cut from: the distance in the byte before it, back.
fn unaligned(e: &Engine, memory: u32) -> u32 {
    memory.wrapping_sub(u32::from(e.mem.u8(memory.wrapping_sub(1))))
}

/// `BSNiAllocator`'s allocate (`Allocate` and `AllocateExternal`): the aligned kind takes
/// `*size + alignment` bytes and aligns them, others go to the tracked allocate with the context;
/// then `*size` bytes are cleared, and the block (not `memset`'s answer) comes back.
fn bs_allocate(
    e: &mut Engine,
    aligned_kind: u32,
    size: u32,
    alignment: u32,
    kind: u32,
    context: [u32; 3],
) -> u32 {
    let block = if kind == aligned_kind {
        let bytes = e.mem.u32(size);
        let alignment = e.mem.u8(alignment);
        let raw = e
            .call(
                MEMORY_ALLOCATE,
                &args![MEMORY_MANAGER, u32::from(alignment).wrapping_add(bytes)],
            )
            .u32();
        align_block(e, raw, alignment)
    } else {
        let bytes = e.mem.u32(size);
        e.call(
            MEMORY_ALLOCATE_TRACKED,
            &args![MEMORY_MANAGER, bytes, context[0], context[1], context[2]],
        )
        .u32()
    };
    let bytes = e.mem.u32(size);
    typed_call!(FAMILY, 0x00ec_61c0, mem::memset(e, block, 0, bytes));
    block
}

/// `BSNiAllocator`'s free (`Deallocate` and `DeallocateExternal`): the aligned kind frees nothing
/// for a null `memory` and frees the block it was cut from; the memory manager's answer (or the
/// null) comes back.
fn bs_free(e: &mut Engine, aligned_kind: u32, memory: u32, kind: u32) -> u32 {
    if kind != aligned_kind {
        return e.call(MEMORY_FREE, &args![MEMORY_MANAGER, memory]).u32();
    }
    if memory == 0 {
        return memory;
    }
    let block = unaligned(e, memory);
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]).u32()
}

/// `BSNiAllocator`'s reallocate (`Reallocate` and `ReallocateExternal`): the aligned kind answers 0
/// for a null `memory` (after reading the size and alignment), else reallocates the block it was
/// cut from to `*size + alignment` bytes and aligns the result; others go to the tracked
/// reallocate with the context.
fn bs_reallocate(
    e: &mut Engine,
    aligned_kind: u32,
    memory: u32,
    size: u32,
    alignment: u32,
    kind: u32,
    context: [u32; 3],
) -> u32 {
    if kind != aligned_kind {
        let bytes = e.mem.u32(size);
        return e
            .call(
                MEMORY_REALLOCATE_TRACKED,
                &args![
                    MEMORY_MANAGER,
                    memory,
                    bytes,
                    context[0],
                    context[1],
                    context[2]
                ],
            )
            .u32();
    }
    let bytes = e.mem.u32(size);
    let alignment = e.mem.u8(alignment);
    if memory == 0 {
        return 0;
    }
    let block = unaligned(e, memory);
    let raw = e
        .call(
            MEMORY_REALLOCATE,
            &args![
                MEMORY_MANAGER,
                block,
                u32::from(alignment).wrapping_add(bytes)
            ],
        )
        .u32();
    align_block(e, raw, alignment)
}

// Typed from 00aa2240
/// `BSNiAllocator::Allocate` (`RET 0x1c`: size and alignment by address, kind, an unread word and
/// three context words).
#[allow(clippy::too_many_arguments)] // The receiver and seven stack words.
pub fn bs_ni_allocator_allocate(
    e: &mut Engine,
    _this: Ptr,
    size: Ptr,
    alignment: Ptr,
    kind: u32,
    _unread: u32,
    context_1: u32,
    context_2: u32,
    context_3: u32,
) -> Ptr {
    Ptr::new(bs_allocate(
        e,
        ALIGNED_ALLOCATE,
        size.addr(),
        alignment.addr(),
        kind,
        [context_1, context_2, context_3],
    ))
}

// Typed from 00aa22b0
/// `BSNiAllocator::Deallocate` (`RET 0xc`: block, kind, an unread word).
pub fn bs_ni_allocator_deallocate(
    e: &mut Engine,
    _this: Ptr,
    memory: Ptr,
    kind: u32,
    _unread: u32,
) {
    bs_free(e, ALIGNED_DEALLOCATE, memory.addr(), kind);
}

// Typed from 00aa22f0
/// `BSNiAllocator::Reallocate` (`RET 0x24`: block, size and alignment by address, kind, two unread
/// words, three context words).
#[allow(clippy::too_many_arguments)] // The receiver and nine stack words.
pub fn bs_ni_allocator_reallocate(
    e: &mut Engine,
    _this: Ptr,
    memory: u32,
    size: Ptr,
    alignment: Ptr,
    kind: u32,
    _unread_5: u32,
    _unread_6: u32,
    context_1: u32,
    context_2: u32,
    context_3: u32,
) -> u32 {
    bs_reallocate(
        e,
        ALIGNED_REALLOCATE,
        memory,
        size.addr(),
        alignment.addr(),
        kind,
        [context_1, context_2, context_3],
    )
}

// Typed from 00aa2370
/// `BSNiAllocator::AllocateExternal` (as `Allocate`, aligned kind 0xd).
#[allow(clippy::too_many_arguments)] // The receiver and seven stack words.
pub fn bs_ni_allocator_allocate_external(
    e: &mut Engine,
    _this: Ptr,
    size: Ptr,
    alignment: Ptr,
    kind: u32,
    _unread: u32,
    context_1: u32,
    context_2: u32,
    context_3: u32,
) -> u32 {
    bs_allocate(
        e,
        ALIGNED_ALLOCATE_EXTERNAL,
        size.addr(),
        alignment.addr(),
        kind,
        [context_1, context_2, context_3],
    )
}

// Typed from 00aa23e0
/// `BSNiAllocator::DeallocateExternal` (as `Deallocate`, aligned kind 0x10, the answer kept).
pub fn bs_ni_allocator_deallocate_external(
    e: &mut Engine,
    _this: Ptr,
    memory: u32,
    kind: u32,
    _unread: u32,
) -> u32 {
    bs_free(e, ALIGNED_DEALLOCATE_EXTERNAL, memory, kind)
}

// Typed from 00aa2420
/// `BSNiAllocator::ReallocateExternal` (as `Reallocate`, aligned kind 0xe).
#[allow(clippy::too_many_arguments)] // The receiver and nine stack words.
pub fn bs_ni_allocator_reallocate_external(
    e: &mut Engine,
    _this: Ptr,
    memory: u32,
    size: Ptr,
    alignment: Ptr,
    kind: u32,
    _unread_5: u32,
    _unread_6: u32,
    context_1: u32,
    context_2: u32,
    context_3: u32,
) -> u32 {
    bs_reallocate(
        e,
        ALIGNED_REALLOCATE_EXTERNAL,
        memory,
        size.addr(),
        alignment.addr(),
        kind,
        [context_1, context_2, context_3],
    )
}

/// Writes `size` as a header at `block` and answers the address after it.
fn put_header(e: &mut Engine, block: u32, size: u32) -> u32 {
    e.mem.write(block, &size.to_le_bytes());
    block.wrapping_add(HEADER_SIZE)
}

/// Whether an event type is one of the aligned allocate and reallocate, which take no header and
/// go to the large-block heap.
fn aligned_event(event: u32) -> bool {
    event == EVENT_ALIGNED_ALLOCATE || event == EVENT_ALIGNED_REALLOCATE
}

/// Whether a request with this alignment, size flag and event type gets a header.
fn takes_header(e: &Engine, alignment: u32, accurate_size: u8, event: u32) -> bool {
    e.mem.u32(alignment) == DEFAULT_ALIGNMENT && accurate_size == 0 && !aligned_event(event)
}

/// Adds `by` to the size at `size`.
fn grow(e: &mut Engine, size: u32, by: u32) {
    let grown = e.mem.u32(size).wrapping_add(by);
    e.mem.set_u32(size, grown);
}

// Typed from 00aa3090
/// `NiStandardAllocator::GetSizeFromAddress` (cdecl): the header at the address.
pub fn get_size_from_address(e: &mut Engine, address: Ptr) -> u32 {
    e.mem.u32(address.addr())
}

// Typed from 00aa30c0
/// `NiStandardAllocator::Allocate` (`RET 0x1c`: size and alignment by address, event type, whether
/// the caller gives the size back, file, line and function unread). A header adds 4 to `*size`;
/// sizes up to 0x100 at alignment 4 (not the aligned events) come from the small-object
/// allocator, the rest from the large-block heap.
#[allow(clippy::too_many_arguments)] // The receiver and seven stack words.
pub fn ni_standard_allocator_allocate(
    e: &mut Engine,
    _this: Ptr,
    size: Ptr,
    alignment: Ptr,
    event: u32,
    accurate_size: u8,
    _file: u32,
    _line: u32,
    _function: u32,
) -> Ptr {
    let size = size.addr();
    let alignment = alignment.addr();
    let header = takes_header(e, alignment, accurate_size, event);
    if header {
        grow(e, size, HEADER_SIZE);
    }
    let block = if !aligned_event(event)
        && e.mem.u32(size) <= SMALL_LIMIT
        && e.mem.u32(alignment) == DEFAULT_ALIGNMENT
    {
        let small = e.mem.u32(SMALL_ALLOCATOR);
        let wanted = e.mem.u32(size);
        typed_call!(
            FAMILY,
            0x00aa_3810,
            small_allocate(e, Ptr::<()>::new(small), wanted)
        )
        .addr()
    } else {
        let align = e.mem.u32(alignment);
        let wanted = e.mem.u32(size);
        e.call(LARGE_ALLOCATE, &args![wanted, align]).u32()
    };
    if block != 0 && header {
        let total = e.mem.u32(size);
        return Ptr::new(put_header(e, block, total));
    }
    Ptr::new(block)
}

// Typed from 00aa3150
/// `NiStandardAllocator::Deallocate` (`RET 0xc`: block, event type, size or -1). A block with a
/// header (an unknown size, not the aligned events) finds its size there; up to 0x100 bytes go
/// back to the small-object allocator, more to the large-block heap.
pub fn ni_standard_allocator_deallocate(
    e: &mut Engine,
    _this: Ptr,
    block: Ptr,
    event: u32,
    size: u32,
) {
    let mut block = block.addr();
    if block == 0 {
        return;
    }
    let mut size = size;
    if event != EVENT_ALIGNED_FREE && event != EVENT_ALIGNED_REALLOCATE && size == UNKNOWN_SIZE {
        block = block.wrapping_sub(HEADER_SIZE);
        size = typed_call!(
            FAMILY,
            0x00aa_3090,
            get_size_from_address(e, Ptr::<()>::new(block))
        );
    }
    if size <= SMALL_LIMIT {
        let small = e.mem.u32(SMALL_ALLOCATOR);
        typed_call!(
            FAMILY,
            0x00aa_3830,
            small_deallocate(e, Ptr::<()>::new(small), Ptr::<()>::new(block), size)
        );
        return;
    }
    e.call(LARGE_FREE, &args![block]);
}

// Typed from 00aa31b0
/// `NiStandardAllocator::Reallocate` (`RET 0x24`: block, size and alignment by address, event
/// type, whether the caller gives sizes back (a whole word passed on, its low byte tested), the
/// previous size or -1, file, line and function). A block with a header (an unknown size, no size
/// given back, not events 10 and 8) finds its previous size there. A grown size that fits the
/// known previous one keeps the block. The aligned events, or both sizes above 0x100, go to the
/// large-block heap; otherwise the allocator's own `Allocate` and, with a known previous size,
/// a copy of the old contents and its own `Deallocate`, with no header written.
#[allow(clippy::too_many_arguments)] // The receiver and nine stack words.
pub fn ni_standard_allocator_reallocate(
    e: &mut Engine,
    this: Ptr,
    block: Ptr,
    size: Ptr,
    alignment: Ptr,
    event: u32,
    accurate_size: u32,
    previous_size: u32,
    file: u32,
    line: u32,
    function: u32,
) -> Ptr {
    let mut block = block.addr();
    let size = size.addr();
    let alignment = alignment.addr();
    let accurate = accurate_size.to_le_bytes()[0];
    let mut previous = previous_size;
    if event != EVENT_ALIGNED_FREE
        && event != EVENT_ALIGNED_REALLOCATE
        && previous == UNKNOWN_SIZE
        && accurate == 0
    {
        block = block.wrapping_sub(HEADER_SIZE);
        previous = typed_call!(
            FAMILY,
            0x00aa_3090,
            get_size_from_address(e, Ptr::<()>::new(block))
        );
    }
    let mut header = takes_header(e, alignment, accurate, event);
    if header {
        grow(e, size, HEADER_SIZE);
    }
    if previous != UNKNOWN_SIZE && e.mem.u32(size) <= previous && header {
        e.mem.set_u32(size, previous);
        return Ptr::new(block.wrapping_add(HEADER_SIZE));
    }
    let result =
        if aligned_event(event) || (previous > SMALL_LIMIT && e.mem.u32(size) > SMALL_LIMIT) {
            let align = e.mem.u32(alignment);
            let wanted = e.mem.u32(size);
            e.call(LARGE_REALLOCATE, &args![block, wanted, align]).u32()
        } else {
            grow(e, size, HEADER_SIZE.wrapping_neg());
            let fresh = e
                .vcall(
                    this.addr(),
                    ALLOCATE_SLOT,
                    &args![size, alignment, event, accurate_size, file, line, function],
                )
                .u32();
            header = false;
            if previous != UNKNOWN_SIZE {
                let from = block.wrapping_add(HEADER_SIZE);
                let count = previous.wrapping_sub(HEADER_SIZE);
                typed_call!(FAMILY, 0x00ec_44d0, mem::memcpy(e, fresh, from, count));
                e.vcall(this.addr(), DEALLOCATE_SLOT, &args![block, event, previous]);
            }
            fresh
        };
    if result != 0 && header {
        let total = e.mem.u32(size);
        return Ptr::new(put_header(e, result, total));
    }
    Ptr::new(result)
}

/// `NiStandardAllocator`'s external allocate and reallocate end: `*size` bytes of the block
/// cleared, `memset`'s answer passed on.
fn clear(e: &mut Engine, block: u32, size: u32) -> Ptr {
    let bytes = e.mem.u32(size);
    Ptr::new(typed_call!(
        FAMILY,
        0x00ec_61c0,
        mem::memset(e, block, 0, bytes)
    ))
}

// Typed from 00aa3300
/// `NiStandardAllocator::AllocateExternal` (`RET 0x1c`, as `Allocate`): `*size` bytes from the
/// memory manager, or for event 0xd `*size + alignment` aligned; cleared.
#[allow(clippy::too_many_arguments)] // The receiver and seven stack words.
pub fn ni_standard_allocator_allocate_external(
    e: &mut Engine,
    _this: Ptr,
    size: Ptr,
    alignment: Ptr,
    event: u32,
    _accurate_size: u8,
    _file: u32,
    _line: u32,
    _function: u32,
) -> Ptr {
    let size = size.addr();
    let wanted = e.mem.u32(size);
    if event != EVENT_EXTERNAL_ALIGNED_ALLOCATE {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, wanted])
            .u32();
        return clear(e, block, size);
    }
    let align = e.mem.u8(alignment.addr());
    let raw = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, u32::from(align).wrapping_add(wanted)],
        )
        .u32();
    let block = align_block(e, raw, align);
    clear(e, block, size)
}

// Typed from 00aa3370
/// `NiStandardAllocator::DeallocateExternal` (`RET 0xc`: block, event type, size unread): a
/// non-null block (moved back to where it was cut from for event 0x10) goes back to the memory
/// manager.
pub fn ni_standard_allocator_deallocate_external(
    e: &mut Engine,
    _this: Ptr,
    block: Ptr,
    event: u32,
    _size: u32,
) {
    let mut block = block.addr();
    if block == 0 {
        return;
    }
    if event == EVENT_EXTERNAL_ALIGNED_FREE {
        block = unaligned(e, block);
    }
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00aa33a0
/// `NiStandardAllocator::ReallocateExternal` (`RET 0x24`, as `Reallocate`): the memory manager
/// reallocates to `*size` bytes, or for event 0xe the block it was cut from to `*size + alignment`
/// aligned (a null block clears `*size` bytes at 0); cleared.
#[allow(clippy::too_many_arguments)] // The receiver and nine stack words.
pub fn ni_standard_allocator_reallocate_external(
    e: &mut Engine,
    _this: Ptr,
    block: Ptr,
    size: Ptr,
    alignment: Ptr,
    event: u32,
    _accurate_size: u8,
    _previous_size: u32,
    _file: u32,
    _line: u32,
    _function: u32,
) -> Ptr {
    let block = block.addr();
    let size = size.addr();
    if event != EVENT_EXTERNAL_ALIGNED_REALLOCATE {
        let wanted = e.mem.u32(size);
        let fresh = e
            .call(MEMORY_REALLOCATE, &args![MEMORY_MANAGER, block, wanted])
            .u32();
        return clear(e, fresh, size);
    }
    let wanted = e.mem.u32(size);
    let align = e.mem.u8(alignment.addr());
    if block == 0 {
        return clear(e, 0, size);
    }
    let start = unaligned(e, block);
    let raw = e
        .call(
            MEMORY_REALLOCATE,
            &args![MEMORY_MANAGER, start, u32::from(align).wrapping_add(wanted)],
        )
        .u32();
    let aligned = align_block(e, raw, align);
    clear(e, aligned, size)
}

// Typed from 00aa3430
/// `NiStandardAllocator::Initialize`: the small-object allocator in a block from the memory
/// manager, constructed with chunk size 0x6400; null when the allocation fails.
pub fn ni_standard_allocator_initialize(e: &mut Engine, _this: Ptr) {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, SMALL_ALLOCATOR_SIZE],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(SMALL_ALLOCATOR, 0);
        return;
    }
    let small = typed_call!(
        FAMILY,
        0x00aa_3760,
        construct_small_allocator(e, Ptr::<()>::new(block), CHUNK_SIZE)
    );
    e.mem.set_u32(SMALL_ALLOCATOR, small.addr());
}

// Typed from 00aa3460
/// `NiStandardAllocator::Shutdown`: the small-object allocator's `NiFixedAllocator`s destroyed
/// from the last to the first and its block freed; `ms_pkSmallAlloc` cleared either way.
pub fn ni_standard_allocator_shutdown(e: &mut Engine, _this: Ptr) {
    let small = e.mem.u32(SMALL_ALLOCATOR);
    if small != 0 {
        for k in (0..FIXED_COUNT).rev() {
            let fixed = small.wrapping_add(k * FIXED_SIZE);
            typed_call!(
                FAMILY,
                0x00aa_3560,
                destroy_fixed_allocator(e, Ptr::<()>::new(fixed))
            );
        }
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, small]);
    }
    e.mem.set_u32(SMALL_ALLOCATOR, 0);
}

// Typed from 00aa3560
/// The `NiFixedAllocator`'s destructor body: each chunk's data freed (the count read again each
/// time), then the chunk array, then its critical section deleted.
pub fn destroy_fixed_allocator(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(this.wrapping_add(FIXED_NUM_CHUNKS)) {
        let chunks = e.mem.u32(this.wrapping_add(FIXED_CHUNKS));
        let data = e
            .mem
            .u32(chunks.wrapping_add(i.wrapping_mul(CHUNK_ENTRY_SIZE)));
        e.call(LARGE_FREE, &args![data]);
        i += 1;
    }
    let chunks = e.mem.u32(this.wrapping_add(FIXED_CHUNKS));
    e.call(FREE_CHUNKS, &args![chunks]);
    e.call(
        IMPORT_DELETE_CRITICAL_SECTION,
        &args![this.wrapping_add(FIXED_CRITICAL_SECTION)],
    );
}

// Typed from 00aa3760
/// The `NiSmallObjectAllocator`'s constructor (`RET 4`: the chunk size, stored): each
/// `NiFixedAllocator` cleared with its critical section initialized, then allocator `i - 1` set to
/// blocks of `i` bytes, `0x6400 / i` a chunk (at most 0xff, `i * 8` when none).
pub fn construct_small_allocator(e: &mut Engine, this: Ptr, chunk_size: u32) -> Ptr {
    let base = this.addr();
    for k in 0..FIXED_COUNT {
        let fixed = base.wrapping_add(k * FIXED_SIZE);
        for field in [
            FIXED_BLOCK_SIZE,
            FIXED_CHUNKS,
            FIXED_NUM_CHUNKS,
            FIXED_MAX_NUM_CHUNKS,
            FIXED_ALLOC_CHUNK,
            FIXED_DEALLOC_CHUNK,
            FIXED_EMPTY_CHUNK,
        ] {
            e.mem.set_u32(fixed.wrapping_add(field), 0);
        }
        e.call(
            IMPORT_INITIALIZE_CRITICAL_SECTION,
            &args![fixed.wrapping_add(FIXED_CRITICAL_SECTION)],
        );
    }
    e.mem
        .set_u32(base.wrapping_add(SMALL_CHUNK_SIZE), chunk_size);
    for i in 1..=FIXED_COUNT {
        let fixed = base.wrapping_add((i - 1) * FIXED_SIZE);
        let per_chunk = CHUNK_SIZE / i;
        for field in [
            FIXED_NUM_CHUNKS,
            FIXED_MAX_NUM_CHUNKS,
            FIXED_CHUNKS,
            FIXED_ALLOC_CHUNK,
        ] {
            e.mem.set_u32(fixed.wrapping_add(field), 0);
        }
        e.mem.set_u32(fixed.wrapping_add(FIXED_BLOCK_SIZE), i);
        let blocks = if per_chunk > MAX_BLOCKS {
            MAX_BLOCKS
        } else if per_chunk == 0 {
            i * EMPTY_CHUNK_FACTOR
        } else {
            per_chunk
        };
        e.mem.set_u8(
            fixed.wrapping_add(FIXED_NUM_BLOCKS),
            blocks.to_le_bytes()[0],
        );
    }
    this
}

/// The `NiFixedAllocator` of the small-object allocator `small` for blocks of `size` bytes.
fn fixed_allocator(small: u32, size: u32) -> u32 {
    (size << 8).wrapping_add(small).wrapping_sub(FIXED_SIZE)
}

// Typed from 00aa3810
/// The `NiSmallObjectAllocator`'s allocate (`RET 4`: the size): a block from the
/// `NiFixedAllocator` for that size.
pub fn small_allocate(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    let fixed = fixed_allocator(this.addr(), size);
    e.call(FIXED_ALLOCATE, &args![fixed]).ptr()
}

// Typed from 00aa3830
/// The `NiSmallObjectAllocator`'s deallocate (`RET 8`: block, size): inside the critical section of
/// the `NiFixedAllocator` for that size, the block's chunk becomes its deallocation chunk and the
/// block goes back.
pub fn small_deallocate(e: &mut Engine, this: Ptr, block: Ptr, size: u32) {
    let fixed = fixed_allocator(this.addr(), size);
    let section = fixed.wrapping_add(FIXED_CRITICAL_SECTION);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
    let chunk = e.call(FIXED_FIND_CHUNK, &args![fixed, block]).u32();
    e.mem
        .set_u32(fixed.wrapping_add(FIXED_DEALLOC_CHUNK), chunk);
    e.call(FIXED_DEALLOCATE, &args![fixed, block]);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009f_d0f0, held_allocator(Ptr) -> Ptr),
        entry!(0x00a2_9680, empty()),
        entry!(0x00aa_2020, initialize_allocator()),
        entry!(0x00aa_21d0, construct_holder(Ptr, Ptr) -> Ptr),
        entry!(0x00aa_2230, construct_allocator(Ptr) -> Ptr),
        entry!(
            0x00aa_2240,
            bs_ni_allocator_allocate(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00aa_22b0, bs_ni_allocator_deallocate(Ptr, Ptr, u32, u32)),
        entry!(
            0x00aa_22f0,
            bs_ni_allocator_reallocate(Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00aa_2370,
            bs_ni_allocator_allocate_external(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00aa_23e0,
            bs_ni_allocator_deallocate_external(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x00aa_2420,
            bs_ni_allocator_reallocate_external(Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_3090, get_size_from_address(Ptr) -> u32),
        entry!(
            0x00aa_30c0,
            ni_standard_allocator_allocate(Ptr, Ptr, Ptr, u32, u8, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x00aa_3150,
            ni_standard_allocator_deallocate(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00aa_31b0,
            ni_standard_allocator_reallocate(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x00aa_3300,
            ni_standard_allocator_allocate_external(Ptr, Ptr, Ptr, u32, u8, u32, u32, u32) -> Ptr
        ),
        entry!(
            0x00aa_3370,
            ni_standard_allocator_deallocate_external(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00aa_33a0,
            ni_standard_allocator_reallocate_external(Ptr, Ptr, Ptr, Ptr, u32, u8, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00aa_3430, ni_standard_allocator_initialize(Ptr)),
        entry!(0x00aa_3460, ni_standard_allocator_shutdown(Ptr)),
        entry!(0x00aa_3560, destroy_fixed_allocator(Ptr)),
        entry!(0x00aa_3760, construct_small_allocator(Ptr, u32) -> Ptr),
        entry!(0x00aa_3810, small_allocate(Ptr, u32) -> Ptr),
        entry!(0x00aa_3830, small_deallocate(Ptr, Ptr, u32)),
    ]
}
