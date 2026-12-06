//! The game's 32-bit address space.
//!
//! Game objects live here at their real field offsets, and pointers are the
//! 32-bit addresses the game uses. Memory is paged (4 KiB) and sparse: a
//! page exists once something maps it. Reading an unmapped address is a
//! fault that names the address, so a translation that reads data nobody
//! provided stops at once instead of computing with zeros.
//!
//! Layout: every [`Mem`] reserves one block of 4 GB of host address space
//! when it is made, so guest address `a` is host address `base + a`. The
//! block costs no memory until pages of it are used. [`Mem::map`] makes
//! whole pages of it usable (committed, reading zero where new) and
//! [`Mem::unmap`] makes them unusable again, dropping their contents: a
//! small unmap keeps the pages committed, to be zeroed in place if they are
//! mapped again, and a large one hands them back to the system
//! ([`KEEP_SPAN`]). A table of one byte per page (1 MB, in the same block
//! just below the guest space, so `base` finds it too) says which pages are
//! mapped. Every guest access tests the table first, and an unmapped page
//! is the fault above, so no guest access reaches a page that is not
//! mapped.
//!
//! A load or store of one value (at most 8 bytes) tests the bytes of its
//! page and of the next page with one 2-byte load. When both pages are
//! mapped (nearly always) the access is one host load or store at
//! `base + a`, even across the end of the page, since the guest space is
//! one block. The table's address and the data's are both worked out from
//! `base` and `a` alone, neither from the other's result, so the processor
//! starts both loads at once. Otherwise (the last mapped page of a range,
//! or an unmapped page) an out-of-line path tests the page alone and,
//! failing that, goes page by page and faults where the old page table did.
//! (Bytes rather than bits, and one test of the pair rather than tests of
//! the offset in the page and of the page: each of those costs instructions
//! on every access, and measured slower than the old page table on random
//! loads and stores.)
//!
//! Threads (ADR-0015's real threads, `crate::real_threads`): every guest
//! load and store takes `&self`. `Mem` is `Send`, not `Sync`: with real
//! threads no `Mem` is shared; each thread's engine holds its own view
//! ([`Mem::start_sharing`], [`Mem::view`]) of one shared guest space, with
//! the rules below.
//! - The table of mapped pages changes only through `&mut self`
//!   ([`Mem::map`], [`Mem::unmap`], and the heap, which maps), so with
//!   threads stepped no guest access runs during a change, and the page
//!   test stays one plain load folded into its compare. The touch census,
//!   a diagnostic, changes it from a store (`Mem::touch_mark`, through
//!   `&self`): it runs with stepped threads only. `&mut` is not the
//!   stop-the-world real threads need: a parked thread still holds its
//!   `&Engine`, and the compiler keeps `Mem`'s base and diagnostics flag in
//!   registers across stores. So with real threads a view's own fields
//!   (`base`, the diagnostics flags) never change after it is made, and
//!   every change of the table and the heap is made on the shared `Mem`
//!   (its own fields, through a raw pointer) under one lock. Mapping is
//!   safe while other threads run (the pages are committed before the table
//!   says so); handing pages back to the system is not (another thread may
//!   be between its page test and its access), so the shared `Mem` keeps
//!   unmapped pages committed and hands them back only at the thread host's
//!   barrier ([`Mem::hand_back_deferred`]).
//! - Guest values are plain host loads and stores through raw pointers, the
//!   same instructions as the exe's own `mov`s, not atomics: an atomic needs
//!   an aligned address, and a guest address's alignment is known only at
//!   run time, so every access would test it (one instruction more on every
//!   inlined access, measured), and the compiler folds no atomic load into
//!   the instruction that uses it. Measured again for real threads
//!   (2026-11-08, measure/real-threads at1): acquire and release atomics for
//!   aligned accesses and relaxed ones for the page table cost about 6% in
//!   town (one BAAB set with real threads, 51.3 against 54.5 fps; every
//!   atomic run below every plain one), so they stay plain, a deliberate
//!   departure from the migration plan's R1 (ADR-0015, "Guest memory stays
//!   plain"). Two threads that access the same bytes
//!   without synchronisation, one of them writing, are a data race: undefined
//!   behaviour in Rust's and LLVM's model, where the exe's races were
//!   defined by the processor. What we rely on: LLVM emits each raw-pointer
//!   access as a plain move, and moves none across a call it cannot see
//!   through. The game's interlocked operations, critical sections and waits
//!   are such calls (real atomics with real threads), and so a loop in typed
//!   code that waits on guest memory for another thread must contain one
//!   (docs/ENGINE_CRATE.md, "A risk for later"): without it the compiler may
//!   read the memory once and loop forever.
//!
//! The host calls are `VirtualAlloc` and `VirtualFree` on Windows (the
//! block starts with no access, and pages are committed as they are mapped
//! and decommitted as they are handed back), `mmap` on Linux and macOS (the
//! block is readable and writable from the start; see `host` below for
//! why). The block needs a 64-bit host.
//!
//! Layout of the guest space: the whole 4 GB a large-address-aware 32-bit process has on
//! 64-bit Windows (the community's 4 GB patch marks FalloutNV.exe so, and Viva New Vegas
//! needs it), from low to high:
//! - `0x00010000..0x00400000`: nothing (tests map their own memory here);
//! - `0x00400000..0x01409000`: the executable's image; its data sections at their own
//!   addresses (`.rdata` 0x00FDF000, `.data` 0x01183000, ...), mapped from the player's
//!   installed FalloutNV.exe by [`crate::exe`] or set up by a test;
//! - `0x01409000..0x10000000`: `VirtualAlloc` reservations: those the system places (address
//!   0: the scrap heaps' 8 MiB buffers) first fit from 0x01410000 (`units/platform.rs`,
//!   `RESERVE_GAP`; a heap block when it is full, or with `NV_RESERVE_GAP=off`), and those at an
//!   address the caller chooses (the game's `MemoryPool`s would search 16 MB boundaries here,
//!   but the port's memory manager does not make them). Nothing else of the port is placed here
//!   (the census counts any page mapped outside a reservation);
//! - `0x10000000..`[`HEAP_BASE`]: the moved area of the typed migration's stage 2
//!   ([`crate::typed::moved`]): the slab's handles (`0x10000000..0x14000000`) and the buffers'
//!   start-only tokens (`0x14000000..0x18000000`), never mapped (a moved object's bytes are host
//!   memory outside this space), and 16-byte stubs (`0x18000000..0x20000000`, mapped as they are
//!   handed out). `VirtualAlloc` at a chosen address fails here;
//! - [`HEAP_BASE`]`..`[`HEAP_LOW_END`]: the heap's lower range, handed out by [`Mem::alloc`]
//!   (the translation of the game's allocator is `platform`, see `units/platform.rs`; its free
//!   space and the choice of where a block goes are in `mem/heap.rs`). Every heap block, every
//!   game thread's stack and TLS block, every `HeapAlloc`, `malloc` and address-0
//!   `VirtualAlloc` comes from here first;
//! - [`HEAP_LOW_END`]`..`[`HEAP_HIGH_BASE`]: the platform layer's own addresses
//!   ([`PLATFORM_AREA`]): the code addresses of its COM objects and procedures (DirectInput,
//!   DirectSound, DirectShow, Direct3D 9, NVAPI, `GetProcAddress` answers, from 0x7E000000),
//!   module handles (0x7E100000..0x7E130000), the Bink state page (0x7E140000, mapped), the
//!   native Direct3D 9 resources' trapping table (0x7E150000, mapped with the first resource
//!   object), the D3DX handles (from 0x7E300000, never mapped) and the render helpers' TLS
//!   blocks and stacks ([`HELPER_AREA`], 0x7E400000..0x7E800000, mapped when the helpers are
//!   made); then the
//!   built-in script extenders' code
//!   addresses ([`EXTENDER_CODE`], 0x7E800000..0x7F000000) and the built-ins' static data
//!   ([`BUILTIN_DATA`], 0x7F000000..0x80000000: command tables, their strings and parameter
//!   lists; ADR-0016). The heap never comes here, and a
//!   `VirtualAlloc` at a chosen address here fails;
//! - [`HEAP_HIGH_BASE`]`..`[`HEAP_END`]: the heap's upper range, used only once the lower one
//!   cannot serve a request (`mem/heap.rs`), so a run that fits in the lower range places
//!   every block where it did before the upper range existed;
//! - [`HEAP_END`]`..0xFFFF0000`: free for `VirtualAlloc` reservations at a chosen address,
//!   and the freed-block check's words ([`freed_word`], never mapped by the heap);
//! - the last 64 KB: not user space on Windows; the port maps nothing there (tests do, to test
//!   the end of the space).
//!
//! The table of mapped pages is host memory just below the guest space (above), not a guest
//! region. Guest addresses at or above 0x80000000 are ordinary addresses: [`Mem`] takes any
//! `u32`, and the platform's answers describe the 4 GB process (`GetSystemInfo` in
//! `units/platform.rs`, `GlobalMemoryStatus(Ex)` in engine-platform's `process.rs`). Translated
//! code that compares two addresses as signed stays right because no block spans 0x80000000:
//! the platform's addresses separate the ranges.
//!
//! A stopgap, as the 4 GB patch is: the modern systems are what lift the limit for good. A
//! vanilla preset (not built yet) goes at `Heap::cross` and at the platform's two answers.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

mod heap;
mod pools;
mod touch;
pub mod track;

pub use pools::ThreadHeapCensus;
use touch::TOUCH;
pub use touch::{allocating_function, TouchHit, TouchSpec, ALLOC_WRAPPERS};

const PAGE_BITS: u32 = 12;
const PAGE: usize = 1 << PAGE_BITS;
const PAGES: usize = 1 << (32 - PAGE_BITS);

#[cfg(not(target_pointer_width = "64"))]
compile_error!(
    "the guest memory reserves the whole 4 GB guest space at once: it needs a 64-bit host"
);

/// Bytes of the guest space: the whole 32-bit address space. The table of mapped pages
/// ([`TABLE`] bytes) comes just before it in the same host block ([`Space`]).
#[cfg(target_pointer_width = "64")]
const SPACE: usize = 1 << 32;
/// Bytes of the table of mapped pages: one per page, one more for the page past the end of the
/// space (always 0, for [`Mem::fast_at`]'s pair test on the last page), rounded up to 64 KB so
/// the guest space after it starts on a 64 KB boundary of the block. Small enough that its
/// distance below the guest space fits in a load instruction's own offset.
const TABLE: usize = PAGES + (64 << 10);

/// A page's byte in the table of mapped pages when the page is not mapped and holds nothing: on
/// Windows not committed, elsewhere reading zero. Every page starts so.
const UNMAPPED: u8 = 0;
/// A page's byte in the table when the page is mapped: the only state guest accesses use.
const MAPPED: u8 = 1;
/// A page's byte in the table when the page is not mapped but stays committed, possibly still
/// holding the bytes it had ([`KEEP_SPAN`]). Guest accesses fault on it as on an unmapped page;
/// mapped again, it is zeroed in place.
const KEPT: u8 = 2;
/// The table's bytes for a page and the next both mapped ([`Mem::fast_at`]).
const MAPPED_PAIR: u16 = u16::from_ne_bytes([MAPPED, MAPPED]);

/// [`Mem::unmap`] keeps the pages of a call that unmaps at most this many (4 MB) committed,
/// marked [`KEPT`], instead of handing them back to the system: mapped again, they are zeroed
/// in place (a 4 KiB write each) where a page handed back is committed afresh and faults on its
/// first touch. That covers the game's own `VirtualFree`/`VirtualAlloc` churn through
/// `units/platform.rs`: a memory pool's single pages, the C runtime's 32 KB groups and the
/// scrap heaps' halves, which shrink to their floor and grow again by doubling (from 64 KB to
/// at most 8 MB). On Windows, handing back and committing again cost a system call each (the
/// hand-back also interrupts the process's other running threads to drop the page from their
/// address caches) and a fault on the page's first touch. Measured (2026-11-01,
/// `tests::bench_commit_and_decommit`): one page committed, written and decommitted took
/// 4.5 us handed back (8 us with three other threads busy) against 30 ns kept, and 60 to 90 ns
/// with the boxed pages before the flat block; a scrap heap grown from 64 KB to 1 MB and shrunk
/// back took 530 us handed back (920 us busy) against 5 us kept, and 210 us before. A larger
/// unmap (the 8 MB of heap pages under a new reservation) hands its pages back at once.
const KEEP_SPAN: usize = 1024;
/// The most pages (16 MB) kept at once. An unmap that would keep more first hands back kept
/// pages ([`Mem::hand_back_kept`]), the next ones round the space from where the last hand-back
/// stopped: at least as many as it would go over by, and, while it has made fewer than
/// [`KEEP_BATCH_RUNS`] host calls, up to [`KEEP_BATCH`]. Measured 2026-11-02 (standalone release
/// build of this module, three runs each; the round-2 review's patterns):
/// - Handing every kept page back at once (the first version): with 4096 kept pages in 4096
///   runs, one one-page unmap took 1.7 ms and 4096 host calls (3.2-3.5 ms in the test build).
/// - Handing back only what it went over by (the second): a window of 64 pages sliding forward
///   (a page unmapped and one mapped a step) made a host call at every unmap, 2.3-2.6 us a step
///   against 1.7-1.8 us for the first version, and 5.8-6.2 us against 2.0-2.4 us with three
///   other threads busy, which each call interrupts. Its look for the next kept page read the
///   1 MB table, up to all of it when the kept pages lay behind where the last hand-back
///   stopped: 90-130 us for that one unmap.
/// - Now: the window 1.6-1.7 us a step idle and 2.1-2.3 us busy (a host call per 256 unmaps;
///   the unmap that makes it, 1 MB handed back, 0.1-0.2 ms); one whose look goes round the
///   space ([`Mem::kept_groups`]) 2-4 us. With the kept pages scattered, a one-page unmap makes
///   at most [`KEEP_BATCH_RUNS`] host calls. The slowest took 4-6 us on an idle machine (9-14 us
///   with another build running), but 27-79 us with three other threads busy, which each call
///   interrupts (the second version, one call per unmap: 30-44 us busy). The idle figure is the
///   repair's; the others the third review's (600 unmaps past the limit with 4096 kept pages in
///   4096 runs, three rounds, twice).
/// - An unmap of more pages that the next [`KEEP_BATCH_RUNS`] runs of kept pages cannot make
///   room for hands its own pages back instead of keeping them ([`Mem::kept_runs_hold`]), a
///   host call per run of its range. With the kept pages scattered, a 1024-page unmap (half of
///   an 8 MB scrap heap, which the game decommits in one `VirtualFree`) handed back a kept page
///   per page it went over by: 1024 host calls, 0.9-1.2 ms idle and 3.7-3.9 ms with three other
///   threads busy (the fourth review's measurement). Now one call: 0.14-0.27 ms idle and
///   0.21-0.31 ms busy, the old page table's unmap 0.33-0.36 ms (2026-11-02, five rounds each,
///   other builds running).
const KEEP_MAX: usize = 4096;
/// The most kept pages (1 MB) a hand-back at the limit hands back when it needs fewer: a window
/// of pages sliding forward makes one host call per this many one-page unmaps at the limit, not
/// one each ([`KEEP_MAX`]). With 64, the window busy took 2.3-2.5 us a step.
const KEEP_BATCH: usize = 256;
/// The most host calls (runs of kept pages) an unmap at [`KEEP_MAX`] makes handing back kept
/// pages: a hand-back that has what it needs stops after this many short of [`KEEP_BATCH`], and
/// an unmap that this many runs cannot make room for hands its own pages back instead.
const KEEP_BATCH_RUNS: usize = 8;
/// The pages each bit of [`Mem::kept_groups`] stands for.
const KEEP_GROUP: usize = 64;
/// The words of [`Mem::kept_groups`] (2 KB).
const KEEP_GROUP_WORDS: usize = PAGES / KEEP_GROUP / 64;

/// The host's virtual memory calls: reserve a block of address space with no access, commit
/// part of it (readable and writable, zero-filled where new), hand part of it back (its contents
/// dropped; committed again, it reads zero) and release the whole block. A call the system
/// refuses panics with the system's reason: guest memory cannot go on without it.
#[cfg(windows)]
mod host {
    use std::ffi::c_void;
    use windows::Win32::System::Memory::{
        VirtualAlloc, VirtualFree, MEM_COMMIT, MEM_DECOMMIT, MEM_RELEASE, MEM_RESERVE,
        PAGE_NOACCESS, PAGE_READWRITE,
    };

    pub fn reserve(len: usize) -> *mut u8 {
        // SAFETY: a new reservation wherever the system puts it; nothing existing is touched.
        let p = unsafe { VirtualAlloc(None, len, MEM_RESERVE, PAGE_NOACCESS) };
        assert!(
            !p.is_null(),
            "could not reserve {len:#x} bytes of address space for guest memory: {}",
            std::io::Error::last_os_error()
        );
        p.cast()
    }

    /// # Safety
    /// `[p, p + len)` lies inside a block from [`reserve`].
    pub unsafe fn commit(p: *mut u8, len: usize) {
        // Pages already committed keep their contents (the call allows them in the range).
        let r = VirtualAlloc(
            Some(p.cast_const().cast::<c_void>()),
            len,
            MEM_COMMIT,
            PAGE_READWRITE,
        );
        assert!(
            !r.is_null(),
            "could not commit {len:#x} bytes of guest memory: {}",
            std::io::Error::last_os_error()
        );
    }

    /// # Safety
    /// `[p, p + len)` lies inside a block from [`reserve`], and nothing refers into it.
    pub unsafe fn decommit(p: *mut u8, len: usize) {
        // Pages in the range that are not committed are allowed and stay so.
        if let Err(e) = VirtualFree(p.cast::<c_void>(), len, MEM_DECOMMIT) {
            panic!("could not hand back {len:#x} bytes of guest memory: {e}");
        }
    }

    /// # Safety
    /// `p` is a block from [`reserve`] of `len` bytes, and nothing uses it after this.
    pub unsafe fn release(p: *mut u8, _len: usize) {
        // Releasing a whole reservation takes size 0. A failure here (a bad block) leaves only
        // address space behind, so a drop does not panic over it.
        let _ = VirtualFree(p.cast::<c_void>(), 0, MEM_RELEASE);
    }

    /// The runs of `[p, p + len)` (part of a block from [`reserve`]) the system has committed
    /// and has not, as (offset from `p`, bytes, committed): what the tests check the table of
    /// pages against.
    #[cfg(test)]
    pub fn committed_runs(p: *mut u8, len: usize) -> Vec<(usize, usize, bool)> {
        use windows::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION};
        let mut runs = Vec::new();
        let mut at = 0;
        while at < len {
            let mut info = MEMORY_BASIC_INFORMATION::default();
            // SAFETY: a query of the block's own pages, into a structure of the size given.
            let n = unsafe {
                VirtualQuery(
                    Some(p.wrapping_add(at).cast_const().cast::<c_void>()),
                    &mut info,
                    std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
                )
            };
            assert_ne!(n, 0, "VirtualQuery: {}", std::io::Error::last_os_error());
            let end = (info.BaseAddress as usize + info.RegionSize - p as usize).min(len);
            runs.push((at, end - at, info.State == MEM_COMMIT));
            at = end;
        }
        runs
    }
}

/// The host's virtual memory calls, as on Windows above, through the C library's `mmap` and
/// `munmap` (the standard library links it; this workspace has no `libc` dependency, so the
/// few declarations and flag values are here). The flag values are the systems' own: Linux on
/// x86-64, AArch64 and RISC-V, and macOS.
///
/// Here the whole block is readable and writable from the start. The system gives memory to a
/// page only when it is first written, and with `MAP_NORESERVE` does not count the block
/// against the memory it promises (except Linux set to strict overcommit, where a block may be
/// refused), so committing is nothing. Handing back zeroes the bytes, and
/// gives whole aligned 64 KB pieces of them back to the system by laying a fresh mapping over
/// them. (Committing and handing back each 4 KiB page with `mprotect` and a fresh mapping would
/// need the system's own pages to be 4 KiB, which they are not on macOS on Apple silicon,
/// 16 KiB, nor on some 64-bit ARM Linux systems, 16 or 64 KiB; `MAP_FIXED` needs an address on
/// a page of the system's own.)
#[cfg(unix)]
mod host {
    use std::ffi::{c_int, c_void};

    extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: c_int,
            flags: c_int,
            fd: c_int,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> c_int;
    }

    /// The pieces handed back to the system whole: a multiple of every page size the systems
    /// above use.
    const GIVE_BACK: usize = 64 << 10;

    const PROT_READ: c_int = 1;
    const PROT_WRITE: c_int = 2;
    const MAP_PRIVATE: c_int = 0x02;
    const MAP_FIXED: c_int = 0x10;
    #[cfg(all(
        any(target_os = "linux", target_os = "android"),
        any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            target_arch = "riscv64"
        )
    ))]
    const MAP_ANONYMOUS: c_int = 0x20;
    #[cfg(all(
        any(target_os = "linux", target_os = "android"),
        any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            target_arch = "riscv64"
        )
    ))]
    const MAP_NORESERVE: c_int = 0x4000;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const MAP_ANONYMOUS: c_int = 0x1000;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const MAP_NORESERVE: c_int = 0x40;
    #[cfg(not(any(
        all(
            any(target_os = "linux", target_os = "android"),
            any(
                target_arch = "x86_64",
                target_arch = "aarch64",
                target_arch = "riscv64"
            )
        ),
        target_os = "macos",
        target_os = "ios"
    )))]
    compile_error!("guest memory: the mmap flag values for this system are not known here");

    /// What `mmap` answers when it fails (`MAP_FAILED`).
    fn failed(p: *mut c_void) -> bool {
        p as usize == usize::MAX
    }

    /// A fresh readable and writable mapping, all zero, at `addr` (`MAP_FIXED`, replacing what
    /// was there) or (null) wherever the system puts it.
    ///
    /// # Safety
    /// With an address, `[addr, addr + len)` lies inside a block from [`reserve`], on pages of
    /// the system's own, and nothing refers into it.
    unsafe fn fresh(addr: *mut c_void, len: usize) -> *mut c_void {
        let fixed = if addr.is_null() { 0 } else { MAP_FIXED };
        let p = mmap(
            addr,
            len,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE | fixed,
            -1,
            0,
        );
        assert!(
            !failed(p) && (addr.is_null() || p == addr),
            "could not map {len:#x} bytes of address space for guest memory: {}",
            std::io::Error::last_os_error()
        );
        p
    }

    pub fn reserve(len: usize) -> *mut u8 {
        // SAFETY: a new mapping wherever the system puts it; nothing existing is touched.
        unsafe { fresh(std::ptr::null_mut(), len) }.cast()
    }

    /// Nothing to do: the block is readable and writable from the start, and a page not yet
    /// written (or zeroed by [`decommit`]) reads zero.
    ///
    /// # Safety
    /// `[p, p + len)` lies inside a block from [`reserve`].
    pub unsafe fn commit(_p: *mut u8, _len: usize) {}

    /// # Safety
    /// `[p, p + len)` lies inside a block from [`reserve`], and nothing refers into it.
    pub unsafe fn decommit(p: *mut u8, len: usize) {
        // The aligned 64 KB pieces inside the range go back to the system under a fresh
        // mapping (reading zero); the bytes before and after them are zeroed in place.
        let start = p as usize;
        let lo = start.next_multiple_of(GIVE_BACK) - start;
        let hi = (start + len) / GIVE_BACK * GIVE_BACK;
        let hi = hi.saturating_sub(start);
        if lo < hi {
            std::ptr::write_bytes(p, 0, lo);
            fresh(p.add(lo).cast::<c_void>(), hi - lo);
            std::ptr::write_bytes(p.add(hi), 0, len - hi);
        } else {
            std::ptr::write_bytes(p, 0, len);
        }
    }

    /// # Safety
    /// `p` is a block from [`reserve`] of `len` bytes, and nothing uses it after this.
    pub unsafe fn release(p: *mut u8, len: usize) {
        // A failure here leaves only address space behind, so a drop does not panic over it.
        let _ = munmap(p.cast::<c_void>(), len);
    }
}

#[cfg(not(any(windows, unix)))]
compile_error!("guest memory: no virtual memory calls for this host");

/// The host block that holds the guest space, reserved by `host::reserve`: first the table of
/// mapped pages, [`TABLE`] bytes committed when the block is made (so it starts all zero:
/// [`UNMAPPED`]), page `p`'s byte at `base - TABLE + p` ([`MAPPED`], [`KEPT`] or
/// [`UNMAPPED`]); then the [`SPACE`] bytes of the guest space, guest address `a` at host address
/// `base + a`.
/// (The table below the guest space rather than above it: its distance from `base` then fits
/// in the instruction that loads from it, where 4 GB would take an instruction of its own on
/// every access.) Released when dropped; one a differential test's engine took
/// ([`Space::reusing`]) is first kept, all zero again, for the next ones made on the thread
/// ([`SPARES`]) on Linux and macOS.
struct Space {
    /// The host address of guest address 0.
    base: *mut u8,
    /// Whether this `Space` releases the block when dropped: false for a real thread's view of
    /// the shared memory ([`Mem::view`]), whose block the shared `Mem` owns.
    owned: bool,
    /// A bit for each stretch of [`TABLE_STRETCH`] pages whose bytes of the table of mapped pages
    /// [`Mem::set_state`] has written: [`Mem::mapped_pages`] reads only those, and a block kept
    /// for the thread's next `Space` is zeroed only there ([`Space::clear`]). The others read
    /// zero, and reading them would fault a host page of the table in each (256 for the whole
    /// table). All set on a view, whose table the shared `Mem` writes.
    #[cfg(any(test, feature = "test-support"))]
    written: [u64; WRITTEN_WORDS],
    /// Whether the block goes to the thread's [`SPARES`] when dropped ([`Space::reusing`]).
    #[cfg(all(unix, any(test, feature = "test-support")))]
    reuse: bool,
}

/// The pages of a stretch of the table of mapped pages ([`Space::written`]): one host page of
/// the table.
#[cfg(any(test, feature = "test-support"))]
const TABLE_STRETCH: usize = 1 << 12;

/// The words of [`Space::written`].
#[cfg(any(test, feature = "test-support"))]
const WRITTEN_WORDS: usize = PAGES / TABLE_STRETCH / 64;

/// How many blocks [`SPARES`] keeps: each engine of a differential test's case, which live
/// together.
#[cfg(all(unix, any(test, feature = "test-support")))]
const SPARES_KEPT: usize = 4;

#[cfg(all(unix, any(test, feature = "test-support")))]
thread_local! {
    /// Blocks the `Space`s dropped on this thread left, all zero again, for the next `Space`s made
    /// here. The differential test (`typed::diff`) makes and drops thousands of engines a test,
    /// each test on its own thread: reserving and releasing 4 GB of address space for each was
    /// most of what its engines cost the system, and with a suite's tests running side by side
    /// the system serialised those calls (a process changes its address space one call at a
    /// time) and interrupted every other running thread of the process at each release. Measured
    /// 2026-12-06 on theater-pc (16 threads), a block reserved, 24 of its pages written and
    /// released: 0.08 ms on one thread, 3.3 ms with 16 at once.
    static SPARES: std::cell::RefCell<Vec<Space>> = const { std::cell::RefCell::new(Vec::new()) };
}

// SAFETY: a `Space` owns its block alone, as a `Box` owns its allocation: no other value holds
// `base`, and only `Drop` releases it. The reservation is the process's, not a thread's, so the
// thread that owns the `Space` may use and drop it whichever thread made it (the thread host hands
// the engine from one OS thread to the next). Not `Sync`: guest stores go through `&self` as plain
// raw-pointer stores, so two threads sharing one `Mem` could race on guest bytes or on the table,
// undefined behaviour in Rust's model (module documentation, "Threads"); the thread host is where
// sharing will be allowed, under its rules.
unsafe impl Send for Space {}

// A `Mem` can move to another thread; sharing one is the thread host's to allow (module
// documentation, "Threads").
const _: fn() = || {
    fn movable<T: Send>() {}
    movable::<Mem>();
};

/// `m` locked; a lock a panic left poisoned is taken as it is (a diagnostic's findings: the panic
/// stops the run anyway).
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `NV_THREAD_HEAP`, read once: `1` turns the thread heap on in every memory made
/// (`mem/pools.rs`); anything else, or unset, leaves it off here. The host's row reads the same
/// variable and takes only `0` or `1` (another value stops the start), so this accepts only `1`.
fn thread_heap_from_env() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NV_THREAD_HEAP").is_ok_and(|v| v.trim() == "1"))
}

/// `m`'s value through `&mut` (no locking), as [`lock`] takes it.
fn unlocked<T>(m: &mut Mutex<T>) -> &mut T {
    m.get_mut().unwrap_or_else(PoisonError::into_inner)
}

impl Space {
    fn new() -> Self {
        let block = host::reserve(TABLE + SPACE);
        // SAFETY: the table lies inside the block just reserved.
        unsafe { host::commit(block, TABLE) };
        Space {
            base: block.wrapping_add(TABLE),
            owned: true,
            #[cfg(any(test, feature = "test-support"))]
            written: [0; WRITTEN_WORDS],
            #[cfg(all(unix, any(test, feature = "test-support")))]
            reuse: false,
        }
    }

    /// [`Space::new`] for a differential test's engine ([`Mem::new_reusing`]): on Linux and macOS
    /// a block an earlier one on the thread left ([`SPARES`]) when there is one, kept there again
    /// when dropped. Nothing else takes or leaves blocks there, so whatever Cargo's features
    /// unify, the game's own memory is reserved and released as without them.
    #[cfg(any(test, feature = "test-support"))]
    fn reusing() -> Self {
        #[cfg(unix)]
        {
            let spare = SPARES
                .try_with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.pop()))
                .ok()
                .flatten();
            let mut space = spare.unwrap_or_else(Space::new);
            space.reuse = true;
            space
        }
        #[cfg(not(unix))]
        Space::new()
    }

    /// Whether [`Space::written`] marks stretch `k` of the table.
    #[cfg(any(test, feature = "test-support"))]
    fn stretch_written(&self, k: usize) -> bool {
        self.written[k / 64] >> (k % 64) & 1 != 0
    }

    /// Makes the block read as a new one does: every page the table marks other than
    /// [`UNMAPPED`] zeroed where it holds anything, then the table. A page marked so holds zero
    /// already: never written, or handed back ([`host::decommit`]), which zeroes it. Only the
    /// pages that hold something are written (a differential test's engine maps about 300 pages
    /// and writes 10 to 25 of them), so the rest stay unbacked.
    #[cfg(all(unix, any(test, feature = "test-support")))]
    fn clear(&mut self) {
        static ZERO: [u8; PAGE] = [0; PAGE];
        for k in 0..PAGES / TABLE_STRETCH {
            if !self.stretch_written(k) {
                continue;
            }
            let pages = k * TABLE_STRETCH..(k + 1) * TABLE_STRETCH;
            for p in pages.clone() {
                // SAFETY: page `p`'s table byte and its bytes lie in the block, which this `Space`
                // owns alone (`&mut self`).
                unsafe {
                    let page = self.base.wrapping_add(p << PAGE_BITS);
                    if *self.flag(p) != UNMAPPED && std::slice::from_raw_parts(page, PAGE) != ZERO {
                        std::ptr::write_bytes(page, 0, PAGE);
                    }
                }
            }
            // SAFETY: the stretch's bytes lie in the table.
            unsafe { std::ptr::write_bytes(self.flag(pages.start), UNMAPPED, TABLE_STRETCH) };
        }
        self.written = [0; WRITTEN_WORDS];
    }

    /// Zeroes the block ([`Space::clear`]) and keeps it in the thread's [`SPARES`], if they have
    /// room and the thread is not ending; whether it did.
    #[cfg(all(unix, any(test, feature = "test-support")))]
    fn keep_as_spare(&mut self) -> bool {
        let room = SPARES
            .try_with(|s| s.try_borrow().is_ok_and(|s| s.len() < SPARES_KEPT))
            .unwrap_or(false);
        if !room {
            return false;
        }
        self.clear();
        self.owned = false;
        let kept = Space {
            base: self.base,
            owned: true,
            written: [0; WRITTEN_WORDS],
            reuse: false,
        };
        SPARES.with(|s| s.borrow_mut().push(kept));
        true
    }

    /// Where page `p`'s byte of the table of mapped pages is (`p` at most [`PAGES`]). Worked
    /// out from `base` like the guest bytes, so one load of `base` serves both.
    #[inline(always)]
    fn flag(&self, p: usize) -> *mut u8 {
        self.base.wrapping_sub(TABLE).wrapping_add(p)
    }
}

impl Drop for Space {
    fn drop(&mut self) {
        if !self.owned {
            return;
        }
        #[cfg(all(unix, any(test, feature = "test-support")))]
        if self.reuse && self.keep_as_spare() {
            return;
        }
        // SAFETY: the block (which starts with the table) is this `Space`'s own, and nothing uses
        // it after this.
        unsafe { host::release(self.base.wrapping_sub(TABLE), TABLE + SPACE) }
    }
}

/// Real threads (`crate::real_threads`): the one `Mem` every thread's view shares, with the lock
/// its heap and page-table changes are made under. Leaked when sharing starts
/// ([`Mem::start_sharing`]): it lives as long as the process, as the views that point at it may.
#[derive(Clone, Copy)]
struct Shared {
    mem: std::ptr::NonNull<Mem>,
    lock: &'static Mutex<()>,
}

// SAFETY: the shared `Mem` is reached only through `Shared::with`, under its lock, so the views on
// several threads never change it at once; it is never freed (leaked).
unsafe impl Send for Shared {}

impl Shared {
    /// `f` on the shared `Mem`, under its lock.
    fn with<R>(self, f: impl FnOnce(&mut Mem) -> R) -> R {
        let _held = lock(self.lock);
        // SAFETY: see `Shared`: the lock is held, and the leaked `Mem` lives for good.
        f(unsafe { &mut *self.mem.as_ptr() })
    }
}

/// First heap address. Above the executable image (which ends below
/// 0x01410000) and clear of it, so a heap pointer never aliases image data.
pub const HEAP_BASE: u32 = 0x2000_0000;
/// End of the heap's lower range: the platform layer's addresses ([`PLATFORM_AREA`]) start
/// here. (Before the upper range the heap ran to 0x7FFF0000, through the platform's
/// addresses: a heap that grew past 0x7E000000 would have handed out the Bink state page.)
pub const HEAP_LOW_END: u32 = 0x7E00_0000;
/// Start of the heap's upper range, the first address past the 2 GB a 32-bit process has
/// without the large-address-aware flag.
pub const HEAP_HIGH_BASE: u32 = 0x8000_0000;
/// End of the heap (of its upper range). Above it up to 0xFFFF0000 stays free for reservations
/// at a chosen address and for the freed-block check's words ([`freed_word`]).
pub const HEAP_END: u32 = 0xF000_0000;
/// The platform layer's own addresses, between the heap's two ranges (module documentation).
pub const PLATFORM_AREA: std::ops::Range<u32> = HEAP_LOW_END..HEAP_HIGH_BASE;
/// The built-in extenders' code addresses inside [`PLATFORM_AREA`]: their commands' handlers,
/// evals and routines ([`crate::extend::EXECUTE_BASE`] and the rest; ADR-0016). Above every
/// platform object address (the D3DX handles count up from 0x7E300000 in steps of 4).
pub const EXTENDER_CODE: std::ops::Range<u32> = 0x7E80_0000..0x7F00_0000;
/// The built-ins' static data inside [`PLATFORM_AREA`]: command tables, their strings and
/// parameter lists, mapped by the extender that installs (ADR-0016).
pub const BUILTIN_DATA: std::ops::Range<u32> = 0x7F00_0000..HEAP_HIGH_BASE;
/// The render helpers' own memory inside [`PLATFORM_AREA`] (`crate::real_threads::fork_join`; the
/// last slot the drawing helper's, `crate::real_threads::post_draw`): each helper's TLS block and
/// stack for locals, [`HELPER_SLOT`] bytes a helper, mapped when the helpers are made. Outside
/// the heap, so making them takes no heap block and moves none: a run lays the game's memory out
/// the same with the helpers as without. Above the D3DX handles (which count up from 0x7E300000
/// in steps of 4: a quarter of a million of them would reach it) and below [`EXTENDER_CODE`].
pub const HELPER_AREA: std::ops::Range<u32> = 0x7E40_0000..0x7E80_0000;
/// The bytes of [`HELPER_AREA`] one helper has: its TLS block, then its stack.
pub const HELPER_SLOT: u32 = 0x4_0000;
const _: () = assert!(
    PLATFORM_AREA.start < EXTENDER_CODE.start
        && EXTENDER_CODE.end == BUILTIN_DATA.start
        && BUILTIN_DATA.end == PLATFORM_AREA.end
        && PLATFORM_AREA.start < HELPER_AREA.start
        && HELPER_AREA.end <= EXTENDER_CODE.start
        && (HELPER_AREA.end - HELPER_AREA.start) % HELPER_SLOT == 0
);
/// The most bytes one heap block can have: the larger of the heap's two ranges (a block never
/// spans both).
pub const HEAP_LARGEST_BLOCK: u32 = {
    let low = HEAP_LOW_END - HEAP_BASE;
    let high = HEAP_END - HEAP_HIGH_BASE;
    if low > high {
        low
    } else {
        high
    }
};

/// A read or write of memory nobody mapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault(pub u32);

/// Where the store log's marks are ([`Mem::store_log_mark`]): the last 16 bytes of the space, which the
/// game never maps, so no write the log notes is there.
pub const STORE_LOG_MARK: u32 = 0xffff_fff0;

/// The mark kind of a write made while the store log was paused ([`Mem::store_log_pause`]): its bytes are the
/// address and the length, little-endian (where it wrote, not what).
pub const STORE_LOG_QUIET: u32 = 0xf;

/// The read audit's state ([`Mem::read_audit_begin`]): the pages turned to [`TOUCH`]; the pauses in force and the
/// reads noted.
struct ReadAudit {
    turned: Vec<u32>,
    log: Mutex<(u32, Vec<(u32, u32)>)>,
}

/// The store log's state ([`Mem::store_log_begin`]).
struct StoreLog {
    /// Pauses in force ([`Mem::store_log_pause`]): nothing is noted while above 0.
    paused: u32,
    /// The range left out (the caller's scratch).
    skip: (u32, u32),
    /// The writes noted, in order: address and bytes (a run of writes that continue each other is
    /// kept as one).
    writes: Vec<(u32, Vec<u8>)>,
}

impl StoreLog {
    fn note(&mut self, addr: u32, bytes: &[u8]) {
        let end = u64::from(addr) + bytes.len() as u64;
        if addr >= self.skip.0 && end <= u64::from(self.skip.1) {
            return;
        }
        if self.paused > 0 {
            // Paused: only where it wrote, as a mark ([`STORE_LOG_QUIET`]).
            let mut at = addr.to_le_bytes().to_vec();
            at.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            self.writes.push((STORE_LOG_MARK + STORE_LOG_QUIET, at));
            return;
        }
        if let Some((at, run)) = self.writes.last_mut() {
            if u64::from(*at) + run.len() as u64 == u64::from(addr) && run.len() < 4096 {
                run.extend_from_slice(bytes);
                return;
            }
        }
        self.writes.push((addr, bytes.to_vec()));
    }
}

pub struct Mem {
    /// The guest space: one block of host address space, guest address `a` at host address
    /// `base + a`, and just below `base`, in the same block, the table of mapped pages ([`Space`],
    /// module documentation). Guest accesses read and write only pages the table marks
    /// [`MAPPED`]. On Windows the only pages of the guest space committed are those and the ones
    /// the table marks [`KEPT`]; elsewhere the whole block is readable and writable from the
    /// start (`host`).
    space: Space,
    /// How many pages the table marks [`KEPT`] (at most [`KEEP_MAX`]).
    kept: usize,
    /// The page the next hand-back of kept pages starts looking at ([`Mem::hand_back_kept`]).
    keep_hand: usize,
    /// One bit for each [`KEEP_GROUP`] pages (bit `g % 64` of word `g / 64` for pages
    /// `64g..64g + 64`), set exactly when the table marks one of them [`KEPT`]
    /// ([`Mem::set_state`] keeps it so): [`Mem::next_kept`] looks at these 2 KB, not at the
    /// table's 1 MB.
    kept_groups: Box<[u64; KEEP_GROUP_WORDS]>,
    /// How many times [`Mem::map`] and [`Mem::unmap`] have called the host's commit and
    /// hand-back (what the tests count).
    #[cfg(test)]
    host_calls: u32,
    /// The table of mapped pages as it stands, by a number no other table of any `Mem` in the
    /// process has had ([`next_mapping`]): [`Mem::set_state`] draws a new one on every change.
    /// [`Mem::mapped_pages`] keeps its answers by it.
    #[cfg(any(test, feature = "test-support"))]
    mapping: u64,
    /// The heap's live blocks (start -> size, rounded and with any guard, with [`ODD_POOL`] set
    /// for a block of a pool whose size is 4 above a multiple of 8; a table per region of the
    /// heap, [`heap::Regions`], so that no allocation rehashes every live block) and its free
    /// space.
    live: heap::Regions,
    heap: heap::Heap,
    /// The write watch ([`Mem::watch`]); `None` in normal runs (one test per store).
    watch: Option<Box<Watch>>,
    /// The block check ([`Mem::enable_block_check`]); `None` in normal runs.
    check: Option<Box<BlockCheck>>,
    /// The block check looks at every store ([`Mem::enable_block_check`] with `store`).
    check_store: bool,
    /// A store diagnostic or the store track is on (the one test every store makes).
    store_diag: bool,
    /// A store diagnostic is on: the write watch, the block check's store mode, the touch census or
    /// the race census ([`Mem::store_diagnostics`]).
    other_diag: bool,
    /// The store track ([`Mem::enable_track`]); `None` in normal runs. Shared with every view.
    track: Option<std::sync::Arc<track::Track>>,
    /// The touch census ([`Mem::enable_touch`], `mem/touch.rs`); `None` in normal runs.
    touch: Option<Box<touch::Touch>>,
    /// The store log ([`Mem::store_log_begin`]): every write of guest memory through this view while it
    /// is on, in order; `None` in normal runs (behind the one flag every store tests).
    store_log: Option<Box<std::sync::Mutex<StoreLog>>>,
    /// The read audit ([`Mem::read_audit_begin`]): the pages it turned to [`TOUCH`] and the reads noted since.
    read_audit: Option<Box<ReadAudit>>,
    /// The sizes the C runtime's heap blocks and the game's memory manager's were asked for
    /// (`malloc`, `realloc`, `__calloc_crt`, `MemoryManager::Allocate`), as `HeapSize` answers
    /// them for `_msize` ([`Mem::alloc_asked`]). Kept with the heap so one lock covers both
    /// with real threads.
    asked: HashMap<u32, u32>,
    /// The thread heap's tables (`mem/pools.rs`, `NV_THREAD_HEAP`), shared by every view; `None`
    /// with it off.
    pools: Option<std::sync::Arc<pools::Tables>>,
    /// The thread heap's stock of each pool: the shared memory's (with threads stepped, this one's).
    pool_stocks: Option<Box<pools::Stocks>>,
    /// The thread heap's free blocks of this thread (this view's; with threads stepped, everyone's).
    pool_cache: pools::Cache,
    /// Real threads: this `Mem` is a view of the shared one ([`Mem::start_sharing`]): it reads and
    /// writes guest memory itself, through the same block, and does its heap and page-table
    /// changes on the shared one under its lock. `None` otherwise (stepped threads, the tests).
    shared: Option<Shared>,
    /// Real threads, on the shared `Mem`: [`Mem::unmap`] keeps every page committed (marked
    /// [`KEPT`]), handing none back to the system: another thread may be between its page test
    /// and its access. [`Mem::hand_back_deferred`] hands back what is over [`KEEP_MAX`] while
    /// every game thread is stopped (the thread host's barrier).
    defer_hand_back: bool,
    /// The race census (`NV_RACE_CENSUS`, [`Mem::enable_race_census`]); `None` in normal runs.
    race: Option<Box<crate::race_census::RaceCensus>>,
    /// Real threads with the block check on (a diagnostic): this view hands the block check the
    /// function running on its thread, the allocator's path and the thread with each allocation
    /// and free ([`Mem::with_shared`]); `view_frame` and `view_path` are what the check would keep
    /// for this thread.
    view_check: bool,
    /// The block check is on, in this `Mem` or (a view) in the shared one: `check.is_some() ||
    /// view_check`, kept as one flag for the call path's test ([`Mem::block_check_on`]).
    checking: bool,
    view_frame: (u32, u32),
    view_path: Vec<u32>,
    view_thread: u32,
}

/// A number for a table of mapped pages ([`Mem::mapping`]) that no other has had in the process,
/// so a page list kept by it ([`MAPPED_PAGES`]) can't be another `Mem`'s; never 0.
#[cfg(any(test, feature = "test-support"))]
fn next_mapping() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// How many [`Mem::mapped_pages`] answers a thread keeps: each engine of a differential test's
/// case.
#[cfg(any(test, feature = "test-support"))]
const MAPPED_PAGES_KEPT: usize = 4;

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The last [`Mem::mapped_pages`] answers on this thread, by [`Mem::mapping`], latest first.
    static MAPPED_PAGES: std::cell::RefCell<Vec<(u64, Vec<u32>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// A live heap block as the heap census sees it ([`Mem::for_each_census_block`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CensusBlock<'a> {
    pub addr: u32,
    /// The bytes the heap holds for it (rounded, without the block check's guard) and the bytes
    /// asked for.
    pub held: u32,
    pub asked: u32,
    /// The function running when it was allocated (0 unknown).
    pub running: u32,
    /// The engine's calls when the game's allocator handed it out, innermost first (empty for a
    /// block made another way).
    pub path: &'a [u32],
}

/// What a watched range saw ([`Mem::watch`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchKind {
    /// A store that changed the bytes.
    Write,
    /// [`Mem::zero`] changed the bytes.
    Zero,
    /// [`Mem::alloc`] handed (part of) the range out again (zero-filled).
    Alloc,
    /// [`Mem::free`] freed the block holding (part of) the range.
    Free,
}

/// One event in a watched range: the range's start, the address and length touched (at
/// most 8 bytes of a store are kept), the bytes before and after (little-endian).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchHit {
    pub start: u32,
    pub addr: u32,
    pub len: u32,
    pub old: u64,
    pub new: u64,
    pub kind: WatchKind,
}

/// The ranges a diagnostic watches (start -> length and whether only frees count), a
/// count of ranges per page (the store's quick test) and the events not yet taken (behind a
/// lock: a store through `&self` records them).
struct Watch {
    ranges: BTreeMap<u32, (u32, bool)>,
    pages: Vec<u16>,
    hits: Mutex<Vec<WatchHit>>,
}

/// The most events kept before [`Mem::take_watch_hits`] takes them (later ones dropped).
const WATCH_HITS_KEEP: usize = 1 << 16;

/// Bytes of guard after every block while the block check is on ([`Mem::enable_block_check`]).
pub const GUARD: u32 = 16;
/// The byte guards are filled with.
pub const GUARD_BYTE: u8 = 0xFD;

/// Set in a live block's entry (whose size is a multiple of 8) when the block is of one of the
/// exe's pools whose size is 4 above a multiple of 8 (12, 20, 28, ..): its 8-rounded size is
/// the next pool's (16, 24, 32, ..), and the free gives it back to its own quick stack, apart
/// from that pool's.
const ODD_POOL: u32 = 4;

/// The bytes the heap holds for a request of `asked` bytes (without the block check's guard):
/// the block size of the exe's memory pool for it, rounded up to 8 (a 12-byte pool's blocks
/// take 16), or, outside the pools, `asked` rounded up to 8 (`mem/heap.rs`, `pool_size`). So a
/// request of 0x41 bytes is held as 80, the exe's pool for it.
pub fn block_bytes(asked: u32) -> u32 {
    heap::class_bytes(heap::pool_size(asked))
}

/// The block check (a diagnostic, not game behaviour): every heap block (and so every
/// `Engine::with_stack` local) gets [`GUARD`] bytes of [`GUARD_BYTE`] right after the size
/// asked for; a store into them (with `store`) or guard bytes found changed when the block is
/// freed is a write past the block's end, reported with the functions involved.
struct BlockCheck {
    /// Check every store (else only at free).
    store: bool,
    /// Stop (panic) at the first finding instead of only reporting it.
    stop: bool,
    /// Live blocks: size asked for and the function that was running when it was allocated.
    blocks: HashMap<u32, (u32, u32)>,
    /// Guard ranges: start -> (end, block).
    guards: BTreeMap<u32, (u32, u32)>,
    /// Guard ranges per page (the store's quick test).
    pages: Vec<u16>,
    /// The innermost function entered through `Engine::call` and the one that called it (the
    /// engine keeps them up to date).
    current_fn: u32,
    caller_fn: u32,
    /// Findings not yet taken ([`Mem::take_block_reports`]); behind a lock, as a store through
    /// `&self` reports.
    reports: Mutex<Vec<String>>,
    /// With [`Mem::enable_freed_check`]: freed blocks held back from reuse, oldest first
    /// (address, rounded size), each guarded whole so that a store into it is reported, until
    /// more than `quarantine_limit` bytes ([`QUARANTINE_BYTES`]) wait.
    quarantine: Option<std::collections::VecDeque<(u32, u32)>>,
    quarantine_bytes: u64,
    quarantine_limit: u64,
    /// The quarantined blocks: size asked for, the function running when it was allocated and
    /// the one running when it was freed.
    freed: HashMap<u32, (u32, u32, u32)>,
    /// The engine's calls (innermost first) the game's allocator or deallocator gave for the next
    /// block it hands out or frees ([`Mem::note_path`]), the allocation paths of live blocks, and
    /// both paths of quarantined ones.
    pending_path: Vec<u32>,
    alloc_paths: HashMap<u32, Vec<u32>>,
    freed_paths: HashMap<u32, (Vec<u32>, Vec<u32>)>,
    /// Real threads: the game thread a view named for the next allocation or free
    /// ([`Mem::with_shared`]), the thread that allocated each live block, and the threads that
    /// allocated and freed each quarantined one (0: not known).
    thread: u32,
    alloc_threads: HashMap<u32, u32>,
    freed_threads: HashMap<u32, (u32, u32)>,
}

/// Bytes of freed blocks the freed-block check keeps from reuse at most.
const QUARANTINE_BYTES: u64 = 64 << 20;
/// The word a freed block at `addr` is filled with while it waits: [`FREED_WORDS`] with the
/// block's address shifted down by 4, above the heap ([`HEAP_END`]), so a pointer taken from the
/// block leads to unmapped memory, and the read through it names the block
/// ([`Mem::freed_block_of`]). (It was 0xD0000000 while the heap ended below 0x80000000.)
pub fn freed_word(addr: u32) -> u32 {
    FREED_WORDS | (addr >> 4)
}

/// The base of the freed-block check's words: the heap's end, so that a heap address shifted
/// down by 4 (at most 0x0EFFFFFF) lands between it and 0xFF000000.
const FREED_WORDS: u32 = HEAP_END;

/// What a fault at the unmapped address `a` is, when it is one of stage 2's
/// (`typed::moved`): a slab handle or a buffer token (a moved object or array reached by untyped
/// code), a stub page never handed out, the poison area (a moved field followed as a pointer), or
/// a pointer read from a freed slab block. Empty for any other address.
#[cold]
fn moved_note(a: u32) -> String {
    use crate::typed::moved;
    if moved::is_handle(a) {
        return " (stage 2's slab range: if a family is moved, a moved object reached by untyped \
                code)"
            .into();
    }
    if moved::is_token(a) {
        return " (stage 2's buffer tokens: if a family is moved, a moved array reached by \
                untyped code)"
            .into();
    }
    if moved::is_stub(a) {
        return " (stage 2's stub range: if a family is moved, a stub page never handed out)"
            .into();
    }
    if a >= moved::POISON_BASE {
        return match moved::poison_parts(a & !3) {
            Some((family, field)) => format!(
                " (the last 64 KB, which nothing maps: if a family is moved, stage 2's poison of \
                 family {family}'s field +{field:x} or near it, followed as a pointer by untyped \
                 code)"
            ),
            None => " (the last 64 KB, which nothing maps)".into(),
        };
    }
    let freed = (a & 0x0fff_ffff) << 4;
    if a >= FREED_WORDS && moved::is_handle(freed) {
        return format!(
            " (if a family is moved: a pointer read from a freed moved object, at or below \
             {freed:08x})"
        );
    }
    String::new()
}

/// What the freed-block check knows of the quarantined block `block`: its size asked for, the
/// functions running when it was allocated and freed with their paths, and (real threads) the
/// game threads that did each.
fn describe_freed(c: &BlockCheck, block: u32) -> Option<String> {
    let &(asked, owner, freer) = c.freed.get(&block)?;
    let path = |p: &[u32]| {
        p.iter()
            .map(|f| format!("{f:08x}"))
            .collect::<Vec<_>>()
            .join(" < ")
    };
    let (alloc, free) = c.freed_paths.get(&block).cloned().unwrap_or_default();
    let threads = match c.freed_threads.get(&block) {
        Some(&(a, f)) if a != 0 || f != 0 => {
            format!("; allocated on game thread {a}, freed on game thread {f}")
        }
        _ => String::new(),
    };
    Some(format!(
        "{asked:#x} bytes, allocated while {owner:08x} ran (in {}), freed while {freer:08x} ran \
         (in {}){threads}",
        path(&alloc),
        path(&free)
    ))
}
const _: () = assert!(FREED_WORDS & 0x0fff_ffff == 0 && FREED_WORDS >= HEAP_END);

impl Mem {
    /// Turns the block check on (only blocks allocated from now on are guarded). `store`:
    /// look at every store and name the function that writes into a guard; else the guard is
    /// checked when its block is freed. `stop`: panic at the first finding.
    pub fn enable_block_check(&mut self, store: bool, stop: bool) {
        self.checking = true;
        self.check = Some(Box::new(BlockCheck {
            store,
            stop,
            blocks: HashMap::new(),
            guards: BTreeMap::new(),
            pages: if store { vec![0; PAGES] } else { Vec::new() },
            current_fn: 0,
            caller_fn: 0,
            reports: Mutex::new(Vec::new()),
            quarantine: None,
            quarantine_bytes: 0,
            quarantine_limit: QUARANTINE_BYTES,
            freed: HashMap::new(),
            pending_path: Vec::new(),
            alloc_paths: HashMap::new(),
            freed_paths: HashMap::new(),
            thread: 0,
            alloc_threads: HashMap::new(),
            freed_threads: HashMap::new(),
        }));
        self.check_store = store;
        self.store_diag |= store;
        self.other_diag |= store;
    }

    /// With the block check on: the engine's calls `calls` (outermost first, as
    /// `Engine::call_stack` holds them) for the next block the game's allocator hands out or its
    /// deallocator frees, kept (the innermost 10) to name where a freed block came from.
    pub fn note_path(&mut self, calls: &[u32]) {
        if self.view_check {
            // A view of shared memory: handed to the check with the allocation or free.
            self.view_path.clear();
            self.view_path
                .extend_from_slice(&calls[calls.len().saturating_sub(10)..]);
            return;
        }
        if let Some(c) = self.check.as_deref_mut() {
            c.pending_path.clear();
            c.pending_path.extend(calls.iter().rev().take(10));
        }
    }

    /// Adds the freed-block check to the block check (turning that on with `store` when it is
    /// off): a freed block is not handed out again at once but waits, guarded whole, behind
    /// [`QUARANTINE_BYTES`] of later frees; a store into it meanwhile is reported with the
    /// functions that allocated, freed and wrote it (a write through a stale pointer, which a
    /// reused block would take silently; also one through a pointer kept to an ended
    /// `Engine::with_stack` frame, which in the exe would land on the dead stack instead).
    pub fn enable_freed_check(&mut self, stop: bool) {
        if !self.check.as_deref().is_some_and(|c| c.store) {
            self.enable_block_check(true, stop);
        }
        if let Some(c) = self.check.as_deref_mut() {
            c.quarantine.get_or_insert_with(Default::default);
        }
    }

    /// With the freed-block check, keeps the freed block `addr` (rounded `size`, `info` the
    /// size asked for and the allocating function) back and answers the oldest blocks that
    /// leave the quarantine for the free lists; `None` without the check.
    fn quarantine_block(
        &mut self,
        addr: u32,
        size: u32,
        info: Option<(u32, u32)>,
    ) -> Option<Vec<(u32, u32)>> {
        self.check.as_deref()?.quarantine.as_ref()?;
        // Filled with `freed_word`, so a pointer read from a freed object points nowhere and the
        // next access through it stops the run in the function that kept using the object.
        let fill: Vec<u8> = std::iter::repeat(freed_word(addr).to_le_bytes())
            .take(size as usize / 4)
            .flatten()
            .collect();
        let _ = self.try_write_raw(addr, &fill);
        let c = self.check.as_deref_mut()?;
        let queue = c.quarantine.as_mut()?;
        let (asked, owner) = info.unwrap_or((size, 0));
        queue.push_back((addr, size));
        c.quarantine_bytes += u64::from(size);
        c.freed.insert(addr, (asked, owner, c.current_fn));
        let alloc_path = c.alloc_paths.remove(&addr).unwrap_or_default();
        let free_path = std::mem::take(&mut c.pending_path);
        c.freed_paths.insert(addr, (alloc_path, free_path));
        let allocated_on = c.alloc_threads.remove(&addr).unwrap_or(0);
        c.freed_threads.insert(addr, (allocated_on, c.thread));
        c.guards.insert(addr, (addr + size, addr));
        for p in (addr >> PAGE_BITS)..=((addr + size - 1) >> PAGE_BITS) {
            c.pages[p as usize] = c.pages[p as usize].saturating_add(1);
        }
        let mut released = Vec::new();
        while c.quarantine_bytes > c.quarantine_limit {
            let Some((a, s)) = queue.pop_front() else {
                break;
            };
            c.quarantine_bytes -= u64::from(s);
            c.freed.remove(&a);
            c.freed_paths.remove(&a);
            c.freed_threads.remove(&a);
            c.guards.remove(&a);
            for p in (a >> PAGE_BITS)..=((a + s - 1) >> PAGE_BITS) {
                c.pages[p as usize] = c.pages[p as usize].saturating_sub(1);
            }
            released.push((a, s));
        }
        Some(released)
    }

    /// Whether the block check is on (here, or for a view in the shared `Mem`).
    #[inline(always)]
    pub fn block_check_on(&self) -> bool {
        debug_assert_eq!(self.checking, self.check.is_some() || self.view_check);
        self.checking
    }

    /// Sets the function the block check names as running; returns the one before.
    pub fn set_check_fn(&mut self, f: u32) -> u32 {
        if self.view_check {
            return std::mem::replace(&mut self.view_frame.0, f);
        }
        match self.check.as_deref_mut() {
            Some(c) => std::mem::replace(&mut c.current_fn, f),
            None => 0,
        }
    }

    /// Sets the function the block check names as running and its caller (the touch census names
    /// both); returns the two before.
    pub fn set_check_frame(&mut self, f: u32, caller: u32) -> (u32, u32) {
        if self.view_check {
            return std::mem::replace(&mut self.view_frame, (f, caller));
        }
        match self.check.as_deref_mut() {
            Some(c) => (
                std::mem::replace(&mut c.current_fn, f),
                std::mem::replace(&mut c.caller_fn, caller),
            ),
            None => (0, 0),
        }
    }

    /// The running function and its caller as the block check knows them ((0, 0) when it is off).
    fn check_frame(&self) -> (u32, u32) {
        self.check
            .as_deref()
            .map_or((0, 0), |c| (c.current_fn, c.caller_fn))
    }

    /// The size asked for of the live block that starts at `addr`, as the block check knows it.
    fn check_block_asked(&self, addr: u32) -> Option<u32> {
        self.check
            .as_deref()
            .and_then(|c| c.blocks.get(&addr))
            .map(|&(asked, _)| asked)
    }

    /// Calls `f` with every live heap block (the heap census, `crate::census`). The sizes asked
    /// for, running functions and paths come from the block check; without it a block's asked size
    /// is its held size and the rest is unknown.
    /// The thread heap's blocks are listed one by one (with the sizes asked for), not its runs.
    pub fn for_each_census_block(&self, mut f: impl FnMut(CensusBlock<'_>)) {
        if let Some(s) = self.shared {
            return s.with(|m| m.for_each_census_block(f));
        }
        let c = self.check.as_deref();
        let tables = self.pools.as_deref();
        for (&addr, &entry) in self.live.iter() {
            let size = entry & !ODD_POOL;
            if tables.is_some_and(|t| t.is_run_block(addr)) {
                continue;
            }
            let info = c.and_then(|c| c.blocks.get(&addr)).copied();
            let (asked, running) = info.unwrap_or((size, 0));
            let held = if info.is_some() {
                size.saturating_sub(GUARD)
            } else {
                size
            };
            let path = c
                .and_then(|c| c.alloc_paths.get(&addr))
                .map_or(&[][..], Vec::as_slice);
            f(CensusBlock {
                addr,
                held,
                asked,
                running,
                path,
            });
        }
        for run in tables.into_iter().flat_map(pools::Tables::runs) {
            for (addr, asked) in run.live() {
                f(CensusBlock {
                    addr,
                    held: run.stride,
                    asked,
                    running: 0,
                    path: &[],
                });
            }
        }
    }

    /// Takes the block check's findings, oldest first.
    pub fn take_block_reports(&mut self) -> Vec<String> {
        self.check
            .as_deref_mut()
            .map(|c| std::mem::take(unlocked(&mut c.reports)))
            .unwrap_or_default()
    }

    fn check_report(&self, text: String) {
        let Some(c) = self.check.as_deref() else {
            return;
        };
        eprintln!("NV_BLOCK_CHECK: {text}");
        if c.stop {
            panic!("NV_BLOCK_CHECK: {text}");
        }
        lock(&c.reports).push(text);
    }

    /// After a guarded block of `asked` bytes at `addr` (`total` bytes in all) was handed out.
    fn check_guard_block(&mut self, addr: u32, asked: u32, total: u32) {
        let start = addr + asked;
        let end = addr + total;
        let fill = vec![GUARD_BYTE; (end - start) as usize];
        let _ = self.try_write_raw(start, &fill);
        let Some(c) = self.check.as_deref_mut() else {
            return;
        };
        c.blocks.insert(addr, (asked, c.current_fn));
        if c.thread != 0 {
            c.alloc_threads.insert(addr, c.thread);
        }
        if !c.pending_path.is_empty() {
            let path = std::mem::take(&mut c.pending_path);
            c.alloc_paths.insert(addr, path);
        } else if c.current_fn != 0 {
            // A block the game's allocator didn't hand out (a `VirtualAlloc`, a platform object's
            // buffer, the C runtime's `malloc`, a `with_stack` local): the running function and its
            // caller are its path, so the heap census can name who asked for it.
            c.alloc_paths.insert(addr, vec![c.current_fn, c.caller_fn]);
        }
        c.guards.insert(start, (end, addr));
        if c.store {
            for p in (start >> PAGE_BITS)..=((end - 1) >> PAGE_BITS) {
                c.pages[p as usize] = c.pages[p as usize].saturating_add(1);
            }
        }
    }

    /// Before a guarded block is freed: its guard checked and dropped.
    fn check_free_block(&mut self, addr: u32) {
        let Some(c) = self.check.as_deref_mut() else {
            return;
        };
        let Some((asked, owner)) = c.blocks.remove(&addr) else {
            return;
        };
        let start = addr + asked;
        let Some((end, _)) = c.guards.remove(&start) else {
            return;
        };
        if c.store {
            for p in (start >> PAGE_BITS)..=((end - 1) >> PAGE_BITS) {
                c.pages[p as usize] = c.pages[p as usize].saturating_sub(1);
            }
        }
        let freer = c.current_fn;
        let mut guard = vec![0u8; (end - start) as usize];
        if self.try_read(start, &mut guard).is_err() {
            return;
        }
        if let Some(i) = guard.iter().position(|&b| b != GUARD_BYTE) {
            let last = guard.iter().rposition(|&b| b != GUARD_BYTE).unwrap_or(i);
            self.check_report(format!(
                "block {addr:08x} ({asked:#x} bytes, allocated while {owner:08x} ran) was written \
                 past its end: +{:#x}..+{:#x} changed (found when it was freed, while {freer:08x} ran)",
                asked + i as u32,
                asked + last as u32 + 1
            ));
        }
    }

    /// A store of `len` bytes at `a` on a page with guards: one that reaches a guard is
    /// reported with the running function.
    #[cold]
    #[inline(never)]
    fn check_store_at(&self, a: u32, len: u32) {
        let Some(c) = self.check.as_deref() else {
            return;
        };
        let last = a.wrapping_add(len.max(1) - 1);
        if c.pages[(a >> PAGE_BITS) as usize] == 0 && c.pages[(last >> PAGE_BITS) as usize] == 0 {
            return;
        }
        let end = (a as u64 + len.max(1) as u64).min(u32::MAX as u64) as u32;
        // The first guard the store reaches: one that starts at or below `a` and runs past it,
        // else the lowest one starting inside the store (a store past a live block's end that
        // also reaches a freed neighbour is named for the live block's guard first).
        let hit = c
            .guards
            .range(..=a)
            .next_back()
            .filter(|(_, &(gend, _))| gend > a)
            .or_else(|| c.guards.range(a.saturating_add(1)..end).next())
            .map(|(&gstart, &(_, block))| (gstart, block));
        let Some((gstart, block)) = hit else {
            return;
        };
        let writer = c.current_fn;
        if let Some(&(asked, owner, freer)) = c.freed.get(&block) {
            self.check_report(format!(
                "{writer:08x} wrote {len} byte(s) at {a:08x}, +{:#x} into block {block:08x} \
                 ({asked:#x} bytes, allocated while {owner:08x} ran) after it was freed while \
                 {freer:08x} ran",
                a.max(gstart) - block
            ));
            return;
        }
        let (asked, owner) = c.blocks.get(&block).copied().unwrap_or((0, 0));
        self.check_report(format!(
            "{writer:08x} wrote {len} byte(s) at {a:08x}, +{:#x} into block {block:08x} \
             ({asked:#x} bytes, allocated while {owner:08x} ran): past its end",
            (a.max(gstart)) - block
        ));
    }
}

impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

/// A view going away (a real thread ending) gives the thread heap blocks waiting in its stacks back to
/// the stock.
impl Drop for Mem {
    fn drop(&mut self) {
        if self.shared.is_some() && self.pools.is_some() {
            for (class, blocks) in self.pool_cache.take_all() {
                self.pool_give_back(class, blocks);
            }
        }
    }
}

impl Mem {
    pub fn new() -> Self {
        Self::with_space(Space::new())
    }

    /// [`Mem::new`] for a differential test's engine ([`crate::typed::diff`], which makes
    /// thousands a test): its block one an earlier one on this thread left ([`Space::reusing`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn new_reusing() -> Self {
        Self::with_space(Space::reusing())
    }

    fn with_space(space: Space) -> Self {
        Mem {
            space,
            kept: 0,
            keep_hand: 0,
            kept_groups: Box::new([0; KEEP_GROUP_WORDS]),
            #[cfg(test)]
            host_calls: 0,
            #[cfg(any(test, feature = "test-support"))]
            mapping: next_mapping(),
            live: Default::default(),
            heap: heap::Heap::new(),
            watch: None,
            check: None,
            check_store: false,
            store_diag: false,
            other_diag: false,
            track: None,
            touch: None,
            store_log: None,
            read_audit: None,
            asked: HashMap::new(),
            pools: thread_heap_from_env().then(|| std::sync::Arc::new(pools::Tables::new())),
            pool_stocks: None,
            pool_cache: Default::default(),
            shared: None,
            defer_hand_back: false,
            race: None,
            view_check: false,
            checking: false,
            view_frame: (0, 0),
            view_path: Vec::new(),
            view_thread: 0,
        }
    }

    /// A `Mem` on the guest space at `base` that doesn't own it (a view, [`Mem::view`]): no heap
    /// of its own, no diagnostics.
    fn view_at(base: *mut u8, shared: Shared) -> Self {
        Mem {
            space: Space {
                base,
                owned: false,
                #[cfg(any(test, feature = "test-support"))]
                written: [!0; WRITTEN_WORDS],
                #[cfg(all(unix, any(test, feature = "test-support")))]
                reuse: false,
            },
            kept: 0,
            keep_hand: 0,
            kept_groups: Box::new([0; KEEP_GROUP_WORDS]),
            #[cfg(test)]
            host_calls: 0,
            #[cfg(any(test, feature = "test-support"))]
            mapping: next_mapping(),
            live: Default::default(),
            heap: heap::Heap::new(),
            watch: None,
            check: None,
            check_store: false,
            store_diag: false,
            other_diag: false,
            track: None,
            touch: None,
            store_log: None,
            read_audit: None,
            asked: HashMap::new(),
            pools: None,
            pool_stocks: None,
            pool_cache: Default::default(),
            shared: Some(shared),
            defer_hand_back: false,
            race: None,
            view_check: false,
            checking: false,
            view_frame: (0, 0),
            view_path: Vec::new(),
            view_thread: 0,
        }
    }

    /// Whether [`Mem::start_sharing`] may run now: not shared yet, no memory diagnostic on.
    pub fn can_share(&self) -> bool {
        self.shared.is_none() && self.watch.is_none() && self.touch.is_none() && self.race.is_none()
    }

    /// Real threads (`crate::real_threads`), or the render helpers with stepped threads: this `Mem`
    /// becomes a view of itself, shared: its
    /// whole state moves to a `Mem` that lives for good, and this one keeps only the guest space's
    /// address. Guest loads and stores stay this one's own (the same instructions); the heap
    /// ([`Mem::alloc`], [`Mem::free`], the asked sizes) and the page table ([`Mem::map`],
    /// [`Mem::unmap`]) go to the shared one under one lock. Hand-backs to the system are deferred
    /// from now on ([`Mem::hand_back_deferred`]). Of the memory diagnostics only the block check
    /// may be on (the others need stepped threads); it then sees allocations and frees, which the
    /// views hand it with their thread's running function ([`Mem::with_shared`]), not stores.
    pub fn start_sharing(&mut self) {
        assert!(self.shared.is_none(), "this memory is shared already");
        assert!(
            self.watch.is_none() && self.touch.is_none() && self.race.is_none(),
            "real threads with a memory diagnostic on"
        );
        let checked = self.check.is_some();
        let shared = Shared {
            mem: std::ptr::NonNull::dangling(),
            lock: Box::leak(Box::new(Mutex::new(()))),
        };
        let mut view = Mem::view_at(self.space.base, shared);
        view.view_check = checked;
        view.pools = self.pools.clone();
        // The thread's free blocks go on with the thread (this memory becomes its view).
        view.pool_cache = std::mem::take(&mut self.pool_cache);
        view.checking = checked;
        view.track = self.track.clone();
        view.store_diag = view.track.is_some();
        let mut owner = std::mem::replace(self, view);
        owner.defer_hand_back = true;
        let owner = std::ptr::NonNull::from(Box::leak(Box::new(owner)));
        if let Some(s) = &mut self.shared {
            s.mem = owner;
        }
    }

    /// Another view of the shared memory (a new real thread's, [`Mem::start_sharing`]).
    pub fn view(&self) -> Mem {
        let shared = self.shared.expect("a view of memory that isn't shared");
        let mut view = Mem::view_at(self.space.base, shared);
        view.pools = self.pools.clone();
        view.view_check = self.view_check;
        view.checking = self.view_check;
        view.track = self.track.clone();
        view.store_diag = view.track.is_some();
        view
    }

    /// Real threads: the game thread this view is (its id), named by the block check.
    pub fn set_view_thread(&mut self, id: u32) {
        self.view_thread = id;
    }

    /// `f` on the shared `Mem`, under its lock; with the block check on, the check first takes
    /// this view's running function, the allocator's path it was given and its thread, so a block
    /// allocated or freed in `f` is named with them.
    fn with_shared<R>(&mut self, s: Shared, f: impl FnOnce(&mut Mem) -> R) -> R {
        if !self.view_check {
            return s.with(f);
        }
        let (running, caller) = self.view_frame;
        let path = std::mem::take(&mut self.view_path);
        let thread = self.view_thread;
        s.with(|m| {
            m.set_check_frame(running, caller);
            if !path.is_empty() {
                m.note_path(&path);
            }
            if let Some(c) = m.check.as_deref_mut() {
                c.thread = thread;
            }
            f(m)
        })
    }

    /// Diagnostic, not game behaviour: the race census ([`crate::race_census`]) counts every
    /// store from now on, writing its report to `path`. Stepped threads only.
    pub fn enable_race_census(&mut self, path: String) {
        self.race = Some(Box::new(crate::race_census::RaceCensus::new(path)));
        self.store_diag = true;
        self.other_diag = true;
    }

    /// The store track ([`track`]): every write through this memory and its views to a page the
    /// track marks tracked sets that page's dirty bit. Made once (a second call answers the same
    /// track), before the memory is shared, so every view carries it; until then nothing pays for it.
    /// `None` once the memory is shared without one (views made earlier could not carry it): the
    /// caller then goes without the track.
    pub fn enable_track(&mut self) -> Option<std::sync::Arc<track::Track>> {
        if let Some(t) = &self.track {
            return Some(t.clone());
        }
        if self.shared.is_some() {
            return None;
        }
        let t = std::sync::Arc::new(track::Track::new());
        self.track = Some(t.clone());
        self.store_diag = true;
        Some(t)
    }

    /// The store track, when it is on ([`Mem::enable_track`]).
    pub fn track(&self) -> Option<&std::sync::Arc<track::Track>> {
        self.track.as_ref()
    }

    /// The race census, when it is on.
    pub fn race_census(&self) -> Option<&crate::race_census::RaceCensus> {
        self.race.as_deref()
    }

    /// Whether a memory diagnostic that needs stepped threads is on: the write watch, the touch
    /// census, the race census. (The block check runs with real threads too, seeing allocations
    /// and frees: [`Mem::start_sharing`].)
    pub fn diagnostics_on(&self) -> bool {
        self.watch.is_some() || self.touch.is_some() || self.race.is_some()
    }

    /// Whether this is a view of shared memory ([`Mem::start_sharing`]).
    pub fn is_shared(&self) -> bool {
        self.shared.is_some()
    }

    /// Real threads: how many pages the shared memory keeps committed past [`KEEP_MAX`], waiting
    /// for [`Mem::hand_back_deferred`]. 0 when not shared.
    pub fn deferred_pages(&self) -> usize {
        match self.shared {
            Some(s) => s.with(|m| m.kept.saturating_sub(KEEP_MAX)),
            None => 0,
        }
    }

    /// Real threads: hands back to the system the kept pages over [`KEEP_MAX`] that
    /// [`Mem::unmap`] deferred. Only while every game thread is stopped (the thread host's
    /// barrier): none is then between its page test and its access. Answers how many pages went.
    pub fn hand_back_deferred(&mut self) -> usize {
        match self.shared {
            Some(s) => s.with(|m| {
                let over = m.kept.saturating_sub(KEEP_MAX);
                if over > 0 {
                    m.hand_back_kept(over);
                }
                over
            }),
            None => 0,
        }
    }

    /// The word at `a` as an atomic, for the interlocked operations of real threads: `None` when
    /// `a` is not 4-aligned (the caller serialises those another way) or its page is not mapped
    /// (the caller's plain access then faults as any access does).
    pub fn atomic_u32(&self, a: u32) -> Option<&std::sync::atomic::AtomicU32> {
        if a % 4 != 0 || !self.page_is_mapped((a >> PAGE_BITS) as usize) {
            return None;
        }
        // The caller's interlocked operation may write the word (the track's one mark before the
        // write: `track::Track::note_atomic`). Behind the one flag every store tests.
        if self.store_diag {
            if let Some(t) = self.track.as_deref() {
                t.note_atomic(a);
            }
        }
        // SAFETY: four bytes of one mapped page (4-aligned), and the guest space's host block is
        // 64 KB aligned, so the host address is 4-aligned too. Mapped pages stay committed while
        // any thread may access them (hand-backs wait for the barrier, `Mem::hand_back_deferred`).
        Some(unsafe { std::sync::atomic::AtomicU32::from_ptr(self.host_at(a).cast()) })
    }

    /// [`Mem::alloc`], keeping the size asked for (`n`, 1 for 0) for [`Mem::asked_size`]. With the
    /// thread heap on, a block of one of the exe's pools comes from it (`mem/pools.rs`).
    pub fn alloc_asked(&mut self, n: u32) -> u32 {
        if let Some(class) = self.pooled(n) {
            return self.pool_alloc(class, n);
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.alloc_asked(n));
        }
        let block = self.alloc(n);
        self.asked.insert(block, n.max(1));
        block
    }

    /// [`Mem::free`] of a block of [`Mem::alloc_asked`], forgetting its asked size.
    pub fn free_asked(&mut self, addr: u32) {
        if self.pool_free(addr) {
            return;
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.free_asked(addr));
        }
        self.asked.remove(&addr);
        self.free(addr)
    }

    /// The size a block of [`Mem::alloc_asked`] was asked for.
    pub fn asked_size(&self, addr: u32) -> Option<u32> {
        if let Some(asked) = self.pool_asked(addr) {
            return asked;
        }
        match self.shared {
            Some(s) => s.with(|m| m.asked_size(addr)),
            None => self.asked.get(&addr).copied(),
        }
    }

    /// Keeps `size` as the asked size of `addr` ([`Mem::asked_size`]).
    pub fn set_asked(&mut self, addr: u32, size: u32) {
        if let Some(run) = self.pools.as_deref().and_then(|t| t.run_of(addr)) {
            return run.set_asked(addr, size);
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.set_asked(addr, size));
        }
        self.asked.insert(addr, size);
    }

    /// Forgets the asked size of `addr`, answering it. A thread heap block keeps it until it is
    /// freed (the platform's `HeapReAlloc` and `HeapFree` forget, then free).
    pub fn forget_asked(&mut self, addr: u32) -> Option<u32> {
        if let Some(asked) = self.pool_asked(addr) {
            return asked;
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.forget_asked(addr));
        }
        self.asked.remove(&addr)
    }

    /// Turns the thread heap on (`mem/pools.rs`), as `NV_THREAD_HEAP=1` does when the memory is
    /// made: blocks of the exe's pools asked for from now on come from it. Before
    /// [`Mem::start_sharing`].
    pub fn enable_thread_heap(&mut self) {
        assert!(
            self.shared.is_none(),
            "the thread heap is turned on before the memory is shared"
        );
        if self.pools.is_none() {
            self.pools = Some(std::sync::Arc::new(pools::Tables::new()));
        }
    }

    /// Whether the thread heap is on.
    pub fn thread_heap_on(&self) -> bool {
        self.pools.is_some()
    }

    /// The pool a request of `n` bytes is served from by the thread heap: none with it off, outside
    /// the exe's pools, or with a memory diagnostic on (they keep the heap's own path).
    #[inline]
    fn pooled(&self, n: u32) -> Option<usize> {
        if self.pools.is_none()
            || self.store_diag
            || self.check.is_some()
            || self.view_check
            || self.touch.is_some()
        {
            return None;
        }
        heap::pool_index(n)
    }

    /// [`Mem::alloc_asked`] from the thread heap's pool `class`: the top of this thread's stack,
    /// zero-filled.
    fn pool_alloc(&mut self, class: usize, n: u32) -> u32 {
        crate::hitch::heap(false);
        let addr = match self.pool_cache.pop(class) {
            Some(a) => a,
            None => self.pool_restock(class),
        };
        let tables = self.pools.as_deref().expect("the thread heap is on");
        let run = tables
            .run_of(addr)
            .expect("a thread heap block lies in a run");
        run.take(addr, n);
        let stride = run.stride;
        self.zero_raw(addr, stride);
        self.note_written(addr, stride);
        addr
    }

    /// Fills this thread's empty stack of pool `class` from the stock (under the shared memory's
    /// lock with real threads) and takes its top.
    #[cold]
    #[inline(never)]
    fn pool_restock(&mut self, class: usize) -> u32 {
        let mut stack = std::mem::take(self.pool_cache.stack(class));
        match self.shared {
            Some(s) => s.with(|m| m.pool_fill(class, &mut stack)),
            None => self.pool_fill(class, &mut stack),
        }
        let top = stack.pop().expect("a restock gives at least one block");
        *self.pool_cache.stack(class) = stack;
        top
    }

    /// The stock's part of [`Mem::pool_restock`] (the shared memory's, or with threads stepped this
    /// one's): given-back blocks, else fresh slots of the pool's newest run, else a new run, on a
    /// page boundary inside a heap block of its own, live while the run is held. Each 32 MB more
    /// held in runs than at the last line, the census line ([`Mem::thread_heap_census`]).
    fn pool_fill(&mut self, class: usize, out: &mut Vec<u32>) {
        let tables = std::sync::Arc::clone(self.pools.as_ref().expect("the thread heap is on"));
        let mut stocks = self.pool_stocks.take().unwrap_or_default();
        let stride = heap::class_bytes(heap::POOLS[class]);
        let mut made = false;
        stocks.restock(&tables, class, stride, out, || {
            made = true;
            let block = self.alloc(pools::RUN_BLOCK);
            (block, pools::run_start(block))
        });
        if made {
            let census = ThreadHeapCensus::of(&tables, Some(&stocks));
            if census.run_bytes >= stocks.next_line {
                stocks.next_line = census.run_bytes + pools::REPORT_STEP;
                eprintln!("{census}");
            }
        }
        self.pool_stocks = Some(stocks);
    }

    /// Frees `addr` into this thread's stack when it is a thread heap block (answers whether it
    /// was); a stack over its bound gives its oldest blocks back to the stock.
    #[inline]
    fn pool_free(&mut self, addr: u32) -> bool {
        let Some(tables) = self.pools.as_deref() else {
            return false;
        };
        let Some(run) = tables.run_of(addr) else {
            return false;
        };
        crate::hitch::heap(true);
        run.give(addr);
        let class = run.class;
        let stride = run.stride;
        if self.store_diag {
            self.pool_free_noted(addr, stride);
        }
        if let Some(back) = self.pool_cache.push(class, addr) {
            self.pool_give_back(class, back);
        }
        true
    }

    /// A thread heap free seen by a diagnostic turned on after the block was handed out (the
    /// write watch's free, the store track's written bytes): the blocks it hands out meanwhile
    /// keep the heap's own path, but these come back here.
    #[cold]
    #[inline(never)]
    fn pool_free_noted(&self, addr: u32, size: u32) {
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Free);
        }
        self.note_written(addr, size);
    }

    /// Gives `blocks` of pool `class` back to the stock; the runs that gave their memory back
    /// meanwhile have their heap blocks freed (and, each 16 of them, the census line).
    #[cold]
    #[inline(never)]
    fn pool_give_back(&mut self, class: usize, blocks: Vec<u32>) {
        let give = |m: &mut Mem| {
            let tables = std::sync::Arc::clone(m.pools.as_ref().expect("the thread heap is on"));
            let mut stocks = m.pool_stocks.take().unwrap_or_default();
            let freed = stocks.give_back(&tables, class, blocks);
            let report = !freed.is_empty() && stocks.runs_given_back % 16 == 0;
            m.pool_stocks = Some(stocks);
            for block in freed {
                m.free(block);
            }
            if report {
                if let Some(census) = m.thread_heap_census() {
                    eprintln!("{census}");
                }
            }
        };
        match self.shared {
            Some(s) => s.with(give),
            None => give(self),
        }
    }

    /// The thread heap's census (`None` with it off): the runs held and their bytes, the blocks
    /// live in them and their bytes, the runs that gave their memory back.
    pub fn thread_heap_census(&self) -> Option<ThreadHeapCensus> {
        if let Some(s) = self.shared {
            return s.with(|m| m.thread_heap_census());
        }
        let tables = self.pools.as_deref()?;
        Some(ThreadHeapCensus::of(tables, self.pool_stocks.as_deref()))
    }

    /// For an address in a thread heap run, the size its block was asked for (`None` inside: not a
    /// live block); `None` for any other address.
    #[inline]
    fn pool_asked(&self, addr: u32) -> Option<Option<u32>> {
        let run = self.pools.as_deref()?.run_of(addr)?;
        Some(run.asked_of(addr))
    }

    /// Diagnostic, not game behaviour: records events in `[start, start + len)` (stores
    /// that change bytes, zeroing, re-allocation, frees; with `frees_only` just frees) for
    /// [`Mem::take_watch_hits`]. A range already watched at `start` is replaced.
    pub fn watch(&mut self, start: u32, len: u32, frees_only: bool) {
        if len == 0 {
            return;
        }
        self.unwatch(start);
        let w = self.watch.get_or_insert_with(|| {
            Box::new(Watch {
                ranges: BTreeMap::new(),
                pages: vec![0; PAGES],
                hits: Mutex::new(Vec::new()),
            })
        });
        w.ranges.insert(start, (len, frees_only));
        self.store_diag = true;
        self.other_diag = true;
        let last = (start as u64 + len as u64 - 1) >> PAGE_BITS;
        for p in (start >> PAGE_BITS) as u64..=last {
            w.pages[p as usize] = w.pages[p as usize].saturating_add(1);
        }
    }

    /// Stops watching the range that starts at `start` ([`Mem::watch`]).
    pub fn unwatch(&mut self, start: u32) {
        let Some(w) = self.watch.as_deref_mut() else {
            return;
        };
        let Some((len, _)) = w.ranges.remove(&start) else {
            return;
        };
        let last = (start as u64 + len as u64 - 1) >> PAGE_BITS;
        for p in (start >> PAGE_BITS) as u64..=last {
            w.pages[p as usize] = w.pages[p as usize].saturating_sub(1);
        }
    }

    /// Whether watched ranges have events not yet taken.
    #[inline]
    pub fn has_watch_hits(&self) -> bool {
        self.watch
            .as_deref()
            .is_some_and(|w| !lock(&w.hits).is_empty())
    }

    /// Takes the watched ranges' events, oldest first.
    pub fn take_watch_hits(&mut self) -> Vec<WatchHit> {
        self.watch
            .as_deref_mut()
            .map(|w| std::mem::take(unlocked(&mut w.hits)))
            .unwrap_or_default()
    }

    /// Whether `[a, a + len)` touches a page with a watched range.
    #[inline(always)]
    fn watched_page(&self, a: u32, len: u32) -> bool {
        match self.watch.as_deref() {
            None => false,
            Some(w) => {
                let last = a.wrapping_add(len.max(1) - 1);
                w.pages[(a >> PAGE_BITS) as usize] != 0
                    || w.pages[(last >> PAGE_BITS) as usize] != 0
            }
        }
    }

    /// Records `kind` over `[a, a + len)` for each watched range it overlaps; `new` is the
    /// bytes a store writes (zeros otherwise). Unchanged bytes are not an event.
    #[cold]
    #[inline(never)]
    fn watch_note(&self, a: u32, len: u32, new: Option<&[u8]>, kind: WatchKind) {
        let end = a as u64 + len.max(1) as u64;
        let Some(w) = self.watch.as_deref() else {
            return;
        };
        let mut overlaps = Vec::new();
        for (&start, &(rlen, frees_only)) in w
            .ranges
            .range(..=((end - 1).min(u32::MAX as u64) as u32))
            .rev()
        {
            let rend = start as u64 + rlen as u64;
            if rend <= a as u64 {
                // Ranges do not overlap one another, so none further down reaches `a`.
                break;
            }
            if frees_only && kind != WatchKind::Free {
                continue;
            }
            overlaps.push((start, rend));
        }
        for (start, rend) in overlaps {
            let from = (a as u64).max(start as u64) as u32;
            let to = end.min(rend);
            let n = ((to - from as u64) as usize).min(8);
            let mut old = [0u8; 8];
            if self.try_read(from, &mut old[..n]).is_err() {
                continue;
            }
            let mut fresh = [0u8; 8];
            if let Some(bytes) = new {
                let skip = (from - a) as usize;
                let take = n.min(bytes.len().saturating_sub(skip));
                fresh[..take].copy_from_slice(&bytes[skip..skip + take]);
            }
            let (old, fresh) = (u64::from_le_bytes(old), u64::from_le_bytes(fresh));
            if matches!(kind, WatchKind::Write | WatchKind::Zero) && old == fresh {
                continue;
            }
            let mut hits = lock(&w.hits);
            if hits.len() < WATCH_HITS_KEEP {
                hits.push(WatchHit {
                    start,
                    addr: from,
                    len: (to - from as u64) as u32,
                    old,
                    new: fresh,
                    kind,
                });
            }
        }
    }

    /// Makes `[addr, addr + len)` addressable: pages not mapped yet read zero (each run of them
    /// committed with one host call, or, kept by [`Mem::unmap`], zeroed in place); pages already
    /// mapped keep their bytes.
    pub fn map(&mut self, addr: u32, len: u32) {
        if let Some(s) = self.shared {
            return s.with(|m| m.map(addr, len));
        }
        if len == 0 {
            return;
        }
        // Stage 2's slab handles and buffer tokens name host memory, never guest pages
        // (`typed::moved`): mapped, an untyped access of a moved object would read on unseen.
        let never = crate::typed::moved::SLAB_RANGE.start..crate::typed::moved::TOKEN_RANGE.end;
        assert!(
            u64::from(addr) + u64::from(len) <= u64::from(never.start) || addr >= never.end,
            "map of {addr:08x}+{len:x}: the moved area's slab handles and buffer tokens \
             ({:08x}..{:08x}) are never guest memory",
            never.start,
            never.end
        );
        let first = (addr >> PAGE_BITS) as usize;
        let last = ((addr as u64 + len as u64 - 1) >> PAGE_BITS) as usize;
        let end = (last + 1).min(PAGES);
        let mut p = first;
        while p < end {
            let state = self.page_state(p);
            let run = p;
            while p < end && self.page_state(p) == state {
                p += 1;
            }
            let (at, bytes) = (self.host_page(run), (p - run) << PAGE_BITS);
            match state {
                MAPPED | TOUCH => continue,
                KEPT => {
                    // SAFETY: pages `run..p` lie inside the block and are committed (kept); no
                    // guest access reaches a kept page, and `&mut self` excludes every other.
                    unsafe { std::ptr::write_bytes(at, 0, bytes) };
                    self.kept -= p - run;
                }
                _ => {
                    // SAFETY: pages `run..p` lie inside the block (`p <= PAGES`).
                    unsafe { host::commit(at, bytes) };
                    self.count_host_call();
                }
            }
            self.set_state(run, p, MAPPED);
        }
        // The page table this replaced stopped here too, with the pages below the end mapped.
        assert!(
            last < PAGES,
            "map of {addr:08x}+{len:x}: runs past the end of the 4 GB space"
        );
        self.note_written(addr, len);
    }

    /// The store track's mark of a write already made (`track`), behind the one flag every store
    /// tests: with the track off nothing more than that test.
    #[inline(always)]
    fn note_written(&self, addr: u32, len: u32) {
        if self.store_diag && len > 0 {
            if let Some(t) = self.track.as_deref() {
                t.note(addr, len);
            }
            if self.store_log.is_some() {
                self.log_written(addr, len);
            }
        }
    }

    /// [`Mem::note_written`] for the store log: the bytes just written, read back.
    #[cold]
    #[inline(never)]
    fn log_written(&self, addr: u32, len: u32) {
        if let Some(log) = self.store_log.as_deref() {
            let mut bytes = vec![0u8; len as usize];
            if self.try_read(addr, &mut bytes).is_ok() {
                lock(log).note(addr, &bytes);
            }
        }
    }

    /// Starts the store log: from now on every write of guest memory through this view (stores of
    /// every width, [`Mem::write`], [`Mem::zero`], `map`) is noted in order, except into
    /// `[skip_from, skip_to)` (the caller's own scratch, as a thread's stack for locals below its
    /// top); while paused ([`Mem::store_log_pause`]) only where, as a [`STORE_LOG_QUIET`] mark. Interlocked
    /// words and frees are not noted.
    /// A tool of the kept draw records (the typed draw code), off in normal runs.
    pub fn store_log_begin(&mut self, skip_from: u32, skip_to: u32) {
        self.store_log = Some(Box::new(Mutex::new(StoreLog {
            paused: 0,
            skip: (skip_from, skip_to),
            writes: Vec::new(),
        })));
        self.store_diag = true;
    }

    /// Ends the store log: the writes noted, in order (address, bytes).
    pub fn store_log_end(&mut self) -> Vec<(u32, Vec<u8>)> {
        let log = self.store_log.take();
        self.store_diag = self.other_diag || self.track.is_some();
        log.map_or_else(Vec::new, |l| {
            l.into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .writes
        })
    }

    /// Puts a mark into the store log between the writes around it (the owner's own events in the
    /// writes' order): an entry at address [`STORE_LOG_MARK`] `+ kind` (`kind` below 16) whose bytes are
    /// `index`, little-endian. Nothing without the log or while it is paused.
    pub fn store_log_mark(&self, kind: u32, index: u32) {
        if let Some(log) = self.store_log.as_deref() {
            let mut l = lock(log);
            if l.paused == 0 {
                l.writes
                    .push((STORE_LOG_MARK + (kind & 0xf), index.to_le_bytes().to_vec()));
            }
        }
    }

    /// Starts the read audit (a tool of the kept draw records' check, slow: one run with stepped threads only): every
    /// mapped page is turned to [`TOUCH`], so every load and read takes the slow path, where it is noted
    /// ([`Mem::read_audit_end`]); reads while paused ([`Mem::read_audit_pause`]) are not. Nothing with the touch
    /// census on (its pages are [`TOUCH`] already).
    pub fn read_audit_begin(&mut self) {
        if self.touch.is_some() || self.read_audit.is_some() {
            return;
        }
        let mut turned = Vec::new();
        for p in 0..PAGES {
            if self.page_state(p) == MAPPED {
                self.set_state(p, p + 1, TOUCH);
                turned.push(p as u32);
            }
        }
        self.read_audit = Some(Box::new(ReadAudit {
            turned,
            log: Mutex::new((0, Vec::new())),
        }));
    }

    /// Ends the read audit: the pages it turned back to [`MAPPED`] (those still [`TOUCH`]), and the reads noted
    /// (address, length), in order.
    pub fn read_audit_end(&mut self) -> Vec<(u32, u32)> {
        let Some(audit) = self.read_audit.take() else {
            return Vec::new();
        };
        for &p in &audit.turned {
            let p = p as usize;
            if self.page_state(p) == TOUCH {
                self.set_state(p, p + 1, MAPPED);
            }
        }
        audit
            .log
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .1
    }

    /// Pauses (`true`) or resumes (`false`) the read audit's notes; pauses nest.
    pub fn read_audit_pause(&self, pause: bool) {
        if let Some(audit) = self.read_audit.as_deref() {
            let mut l = lock(&audit.log);
            l.0 = if pause {
                l.0 + 1
            } else {
                l.0.saturating_sub(1)
            };
        }
    }

    /// A read of `[a, a + n)` the read audit notes.
    fn audit_note(&self, a: u32, n: usize) {
        if let Some(audit) = self.read_audit.as_deref() {
            let mut l = lock(&audit.log);
            if l.0 == 0 {
                l.1.push((a, n as u32));
            }
        }
    }

    /// Whether the store log is on.
    pub fn store_log_on(&self) -> bool {
        self.store_log.is_some()
    }

    /// Pauses (`true`) or resumes (`false`) the store log; pauses nest. Nothing without the log.
    pub fn store_log_pause(&self, pause: bool) {
        if let Some(log) = self.store_log.as_deref() {
            let mut l = lock(log);
            if pause {
                l.paused += 1;
            } else {
                l.paused = l.paused.saturating_sub(1);
            }
        }
    }

    /// Makes the pages of `[addr, addr + len)` unaddressable again, their contents dropped (a
    /// later [`Mem::map`] reads zero). A call that unmaps at most [`KEEP_SPAN`] pages keeps them
    /// committed (marked [`KEPT`]); a larger one hands them back to the system, with any kept
    /// pages in the range, one host call for each run. So does a smaller one at [`KEEP_MAX`]
    /// that the next [`KEEP_BATCH_RUNS`] runs of kept pages cannot make room for
    /// ([`Mem::kept_runs_hold`]). `addr` and `len` must be page multiples (the `VirtualFree`
    /// stand-in in `units/platform.rs` decommits this way).
    pub fn unmap(&mut self, addr: u32, len: u32) {
        assert!(
            addr % PAGE as u32 == 0 && len % PAGE as u32 == 0,
            "unmap of {addr:08x}+{len:x}: not whole pages"
        );
        if let Some(s) = self.shared {
            return s.with(|m| m.unmap(addr, len));
        }
        // Tagged objects in the range lose their tags (the touch census), so its pages are plainly
        // mapped again first.
        if self.touch.is_some() {
            self.touch_forget(addr, len);
        }
        let first = (addr >> PAGE_BITS) as usize;
        let end = first + (len >> PAGE_BITS) as usize;
        let stop = end.min(PAGES);
        let mapped = (first..stop)
            .filter(|&p| self.page_state(p) == MAPPED)
            .count();
        let over = (self.kept + mapped).saturating_sub(KEEP_MAX);
        if self.defer_hand_back {
            // Real threads: kept, however many (`Mem::defer_hand_back`).
            self.keep_mapped(first, stop, mapped);
        } else if mapped > KEEP_SPAN || (mapped > 0 && over > 0 && !self.kept_runs_hold(over)) {
            // Its own pages go back: more than KEEP_SPAN, or more than the next KEEP_BATCH_RUNS
            // runs of kept pages make room for (handing back a kept page per page it went over
            // by cost a 1024-page unmap at the limit, the kept pages scattered, 1024 host calls).
            self.hand_back(first, stop);
        } else if mapped > 0 {
            if over > 0 {
                self.hand_back_kept(over);
            }
            self.keep_mapped(first, stop, mapped);
        }
        assert!(
            end <= PAGES,
            "unmap of {addr:08x}+{len:x}: runs past the end of the 4 GB space"
        );
        self.note_written(addr, len);
    }

    /// Marks the [`MAPPED`] pages of `first..stop` (`mapped` of them) [`KEPT`].
    fn keep_mapped(&mut self, first: usize, stop: usize, mapped: usize) {
        let mut p = first;
        while p < stop {
            if self.page_state(p) != MAPPED {
                p += 1;
                continue;
            }
            let run = p;
            while p < stop && self.page_state(p) == MAPPED {
                p += 1;
            }
            self.set_state(run, p, KEPT);
        }
        self.kept += mapped;
    }

    /// Hands back at least `need` kept pages (all of them when fewer are kept), and, while it
    /// has made fewer than [`KEEP_BATCH_RUNS`] host calls, up to [`KEEP_BATCH`]: the first ones
    /// the table marks [`KEPT`] from [`Mem::keep_hand`] on, round the space, one host call per
    /// run. The next call goes on from where this one stopped, so every kept page comes round in
    /// turn. Contiguous kept pages go back [`KEEP_BATCH`] in one call, so the unmaps after it
    /// keep their pages without a host call; scattered ones cost an unmap at most
    /// [`KEEP_BATCH_RUNS`] calls ([`Mem::unmap`] calls this only when that many runs hold
    /// `need` pages, [`Mem::kept_runs_hold`]).
    fn hand_back_kept(&mut self, need: usize) {
        let most = need.max(KEEP_BATCH).min(self.kept);
        let need = need.min(most);
        let (mut done, mut runs) = (0, 0);
        let mut p = self.keep_hand;
        while done < most && (done < need || runs < KEEP_BATCH_RUNS) {
            // A run that ended at the last page of the space leaves `p` at `PAGES`: the look
            // goes on from page 0.
            p = self.next_kept(p);
            let run = p;
            while p < PAGES && done < most && self.page_state(p) == KEPT {
                p += 1;
                done += 1;
            }
            self.kept -= p - run;
            self.set_state(run, p, UNMAPPED);
            // SAFETY: pages `run..p` lie inside the block, and no reference into the guest
            // space outlives a call of this module (`&mut self` here).
            unsafe { host::decommit(self.host_page(run), (p - run) << PAGE_BITS) };
            self.count_host_call();
            runs += 1;
        }
        self.keep_hand = p % PAGES;
    }

    /// Whether the first [`KEEP_BATCH_RUNS`] runs of kept pages from [`Mem::keep_hand`] on,
    /// round the space (the runs [`Mem::hand_back_kept`] would hand back, a host call each), hold
    /// at least `need` pages. Each run holds one at least, so a `need` of at most
    /// [`KEEP_BATCH_RUNS`] always fits. `need` is below the kept count (an unmap that keeps its
    /// pages adds at most [`KEEP_SPAN`], fewer than [`KEEP_MAX`]), so the look never comes round
    /// to a page it has counted.
    fn kept_runs_hold(&self, need: usize) -> bool {
        debug_assert!(need < self.kept);
        if need <= KEEP_BATCH_RUNS {
            return true;
        }
        let (mut p, mut held) = (self.keep_hand, 0);
        for _ in 0..KEEP_BATCH_RUNS {
            p = self.next_kept(p);
            while p < PAGES && self.page_state(p) == KEPT {
                p += 1;
                held += 1;
                if held >= need {
                    return true;
                }
            }
        }
        false
    }

    /// The first page at or after `from` (round the space; `from` at most [`PAGES`], which is
    /// page 0 again) that the table marks [`KEPT`]; there must be one. Looks at the rest of
    /// `from`'s group of [`KEEP_GROUP`] pages, then at [`Mem::kept_groups`] for the next group
    /// that holds one, and at that group's pages. A hand-back's run that ends at the last page
    /// of the space leaves its next look at [`PAGES`]: read as a group, that was one past the
    /// end of [`Mem::kept_groups`], and the unmap panicked.
    fn next_kept(&self, from: usize) -> usize {
        debug_assert!(from <= PAGES);
        let from = from % PAGES;
        // SAFETY: the table holds a byte for each of the `PAGES` pages and stays committed while
        // the block lives; it changes only through `&mut self` (module documentation), and
        // nothing changes it while the slice lives.
        let table = unsafe { std::slice::from_raw_parts(self.space.flag(0), PAGES) };
        let group = from / KEEP_GROUP;
        let end = (group + 1) * KEEP_GROUP;
        if self.group_marked(group) {
            if let Some(p) = (from..end).find(|&p| table[p] == KEPT) {
                return p;
            }
        }
        // The groups after it, round the space and back to its own word: the bits below the
        // next group in that word last (its own group's pages before `from` among them).
        let next = group + 1;
        for i in 0..=KEEP_GROUP_WORDS {
            let w = (next / 64 + i) % KEEP_GROUP_WORDS;
            let mut bits = self.kept_groups[w];
            if i == 0 {
                bits &= !0u64 << (next % 64);
            }
            if bits != 0 {
                let g = w * 64 + bits.trailing_zeros() as usize;
                return (g * KEEP_GROUP..(g + 1) * KEEP_GROUP)
                    .find(|&p| table[p] == KEPT)
                    .unwrap_or_else(|| panic!("group {g} is marked with no kept page"));
            }
        }
        panic!("no kept page anywhere ({} counted)", self.kept)
    }

    /// Whether [`Mem::kept_groups`] marks group `g` (pages `64g..64g + 64`).
    #[inline]
    fn group_marked(&self, g: usize) -> bool {
        (self.kept_groups[g / 64] >> (g % 64)) & 1 != 0
    }

    /// Whether the table marks any of group `g`'s pages [`KEPT`].
    fn group_holds_kept(&self, g: usize) -> bool {
        (g * KEEP_GROUP..(g + 1) * KEEP_GROUP).any(|p| self.page_state(p) == KEPT)
    }

    /// Hands back to the system each run of the pages `from..to` that the table marks [`KEPT`]
    /// or [`MAPPED`], one host call per run, and marks them [`UNMAPPED`].
    fn hand_back(&mut self, from: usize, to: usize) {
        let held = |s: u8| s == KEPT || s == MAPPED || s == TOUCH;
        let mut p = from;
        while p < to {
            if !held(self.page_state(p)) {
                p += 1;
                continue;
            }
            let run = p;
            while p < to && held(self.page_state(p)) {
                if self.page_state(p) == KEPT {
                    self.kept -= 1;
                }
                p += 1;
            }
            self.set_state(run, p, UNMAPPED);
            // SAFETY: pages `run..p` lie inside the block, and no reference into the guest
            // space outlives a call of this module (`&mut self` here).
            unsafe { host::decommit(self.host_page(run), (p - run) << PAGE_BITS) };
            self.count_host_call();
        }
    }

    /// Counts a host call of [`Mem::map`] or [`Mem::unmap`] for the tests; nothing otherwise.
    #[inline(always)]
    fn count_host_call(&mut self) {
        #[cfg(test)]
        {
            self.host_calls += 1;
        }
    }

    /// How many times [`Mem::map`] and [`Mem::unmap`] have called the host so far.
    #[cfg(test)]
    pub(crate) fn host_calls(&self) -> u32 {
        self.host_calls
    }

    /// How many pages the table marks [`KEPT`] (the tests' view of the count).
    #[cfg(test)]
    pub(crate) fn kept_pages(&self) -> usize {
        self.kept
    }

    /// Checks the table of pages: the count of kept pages is the number the table marks
    /// [`KEPT`] and within [`KEEP_MAX`], [`Mem::kept_groups`] marks exactly the groups that hold
    /// one, and on Windows the system has committed exactly the pages the table marks
    /// [`MAPPED`] or [`KEPT`].
    #[cfg(test)]
    pub(crate) fn check_pages(&self) {
        let kept = (0..PAGES).filter(|&p| self.page_state(p) == KEPT).count();
        assert_eq!(kept, self.kept, "the kept pages counted");
        assert!(self.kept <= KEEP_MAX);
        for g in 0..PAGES / KEEP_GROUP {
            assert_eq!(
                self.group_marked(g),
                self.group_holds_kept(g),
                "group {g} (pages {:08x}..)",
                (g * KEEP_GROUP) << PAGE_BITS
            );
        }
        #[cfg(windows)]
        for (at, len, committed) in host::committed_runs(self.space.base, SPACE) {
            for p in at >> PAGE_BITS..(at + len) >> PAGE_BITS {
                let state = self.page_state(p);
                assert_eq!(
                    committed,
                    state == MAPPED || state == KEPT || state == TOUCH,
                    "page {:08x} (table {state})",
                    p << PAGE_BITS
                );
            }
        }
    }

    pub fn is_mapped(&self, addr: u32) -> bool {
        self.mapped_at(addr)
    }

    /// The addresses of the mapped pages, lowest first (the differential test, `typed::diff`,
    /// compares whole memories). Kept by [`Mem::mapping`] for the next call while the table stays
    /// as it is: the differential test asks at every call the function under test makes. Not on a
    /// view, whose table the shared `Mem` changes.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn mapped_pages(&self) -> Vec<u32> {
        if self.shared.is_some() {
            return self.mapped_pages_in_table();
        }
        MAPPED_PAGES.with(|kept| {
            let mut kept = kept.borrow_mut();
            if let Some((_, pages)) = kept.iter().find(|(m, _)| *m == self.mapping) {
                return pages.clone();
            }
            let pages = self.mapped_pages_in_table();
            kept.truncate(MAPPED_PAGES_KEPT - 1);
            kept.insert(0, (self.mapping, pages.clone()));
            pages
        })
    }

    /// [`Mem::mapped_pages`], read from the table.
    #[cfg(any(test, feature = "test-support"))]
    fn mapped_pages_in_table(&self) -> Vec<u32> {
        // SAFETY: the table holds a byte for each of the `PAGES` pages and stays committed while
        // the block lives; it changes only through `&mut self` (module documentation), and
        // nothing changes it while the slice lives.
        let table = unsafe { std::slice::from_raw_parts(self.space.flag(0).cast_const(), PAGES) };
        let mut out = Vec::new();
        // A compare per stretch: nearly all of the table is zero, and this also runs in test builds.
        for (k, stretch) in table.chunks_exact(TABLE_STRETCH).enumerate() {
            if !self.space.stretch_written(k) || stretch == [UNMAPPED; TABLE_STRETCH] {
                continue;
            }
            // Again a compare per run of pages, then each page of a run that has one.
            const RUN: usize = 64;
            const _: () = assert!(TABLE_STRETCH % RUN == 0, "a run never crosses a stretch");
            for (r, run) in stretch.chunks_exact(RUN).enumerate() {
                if run == [UNMAPPED; RUN] {
                    continue;
                }
                for (i, state) in run.iter().enumerate() {
                    if *state == MAPPED || *state == TOUCH {
                        out.push(((k * TABLE_STRETCH + r * RUN + i) << PAGE_BITS) as u32);
                    }
                }
            }
        }
        out
    }

    /// The bytes of the mapped page at `page` (an address from [`Mem::mapped_pages`]), copied:
    /// a store through `&self` may change the page while a borrowed slice of it would live.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn page_bytes(&self, page: u32) -> Vec<u8> {
        assert!(self.is_mapped(page) && page & (PAGE as u32 - 1) == 0);
        self.bytes(page, PAGE as u32)
    }

    /// Page `p`'s byte in the table of mapped pages ([`MAPPED`], [`KEPT`] or [`UNMAPPED`]; `p`
    /// an address shifted down by [`PAGE_BITS`], so below [`PAGES`]).
    #[inline(always)]
    fn page_state(&self, p: usize) -> u8 {
        debug_assert!(p < PAGES);
        // SAFETY: the table holds a byte for each of the `PAGES` pages and stays committed while
        // the block lives; it changes only through `&mut self` (module documentation).
        unsafe { *self.space.flag(p) }
    }

    /// Whether page `p` (below [`PAGES`]) is mapped: [`MAPPED`], or [`TOUCH`] (mapped, holding part of
    /// an object the touch census tagged), whose low bit is the same.
    #[inline(always)]
    fn page_is_mapped(&self, p: usize) -> bool {
        self.page_state(p) & MAPPED != 0
    }

    /// The host address of page `p`'s first byte (`p` at most [`PAGES`]).
    fn host_page(&self, p: usize) -> *mut u8 {
        self.space.base.wrapping_add(p << PAGE_BITS)
    }

    /// Sets the table's bytes of pages `from..to` (at most [`PAGES`]) to `state`, and the bits of
    /// [`Mem::kept_groups`] of the groups they lie in: set for [`KEPT`], else cleared for each
    /// group none of whose pages the table still marks so (a group only partly in the range is
    /// looked at, one wholly in it is not).
    fn set_state(&mut self, from: usize, to: usize, state: u8) {
        assert!(from <= to && to <= PAGES);
        // SAFETY: the bytes of pages `from..to` lie in the table, written under `&mut self`.
        unsafe { std::ptr::write_bytes(self.space.flag(from), state, to - from) };
        #[cfg(any(test, feature = "test-support"))]
        {
            self.mapping = next_mapping();
            for k in from / TABLE_STRETCH..to.div_ceil(TABLE_STRETCH) {
                self.space.written[k / 64] |= 1 << (k % 64);
            }
        }
        if from == to {
            return;
        }
        for g in from / KEEP_GROUP..=(to - 1) / KEEP_GROUP {
            let bit = 1u64 << (g % 64);
            if state == KEPT {
                self.kept_groups[g / 64] |= bit;
            } else if self.kept_groups[g / 64] & bit != 0 {
                let whole = g * KEEP_GROUP >= from && (g + 1) * KEEP_GROUP <= to;
                if whole || !self.group_holds_kept(g) {
                    self.kept_groups[g / 64] &= !bit;
                }
            }
        }
    }

    /// Whether the page holding `a` is mapped: the test every access makes first.
    #[inline(always)]
    fn mapped_at(&self, a: u32) -> bool {
        self.page_is_mapped((a >> PAGE_BITS) as usize)
    }

    /// The host address of guest address `a`. Worked out from `a` alone (not from the table of
    /// mapped pages), so a load through it can start before the page's byte is known; it may be
    /// used only once that byte says the page is mapped.
    #[inline(always)]
    fn host_at(&self, a: u32) -> *mut u8 {
        self.space.base.wrapping_add(a as usize)
    }

    /// Reads `buf.len()` bytes; faults on the first unmapped byte.
    pub fn try_read(&self, addr: u32, buf: &mut [u8]) -> Result<(), Fault> {
        self.read_pages(addr, buf, true)
    }

    /// Whether the `bytes.len()` bytes at `addr` are `bytes`, compared where they lie (no copy into a buffer first):
    /// false when they differ or any of them is unmapped. As [`Mem::try_read`] followed by a compare, in one pass;
    /// a read of a page the touch census marked is counted as [`Mem::try_read`] counts it. A tool of the kept draw
    /// records (the typed draw code's test that a record's bytes are still the same, once a draw).
    pub fn same(&self, addr: u32, bytes: &[u8]) -> bool {
        let mut a = addr;
        let mut done = 0;
        while done < bytes.len() {
            let off = (a as usize) & (PAGE - 1);
            let n = (PAGE - off).min(bytes.len() - done);
            let state = self.page_state((a >> PAGE_BITS) as usize);
            if state != MAPPED {
                if state != TOUCH {
                    return false;
                }
                self.touch_note(a, n, false);
            }
            let want = &bytes[done..done + n];
            let here = self.host_at(a);
            let mut i = 0;
            // Eight bytes at a time, then the rest byte by byte: plain loads, as `read_pages` copies (no reference
            // into the guest space is made).
            while i + 8 <= n {
                // SAFETY: `[a + i, a + i + 8)` lies in the one mapped page `[a, a + n)`; `want` is host memory.
                let now = unsafe { std::ptr::read_unaligned(here.add(i).cast::<u64>()) };
                let was = u64::from_ne_bytes(want[i..i + 8].try_into().expect("eight bytes"));
                if now != was {
                    return false;
                }
                i += 8;
            }
            while i < n {
                // SAFETY: `a + i` lies in the one mapped page `[a, a + n)`.
                if unsafe { here.add(i).read() } != want[i] {
                    return false;
                }
                i += 1;
            }
            done += n;
            a = a.wrapping_add(n as u32);
        }
        true
    }

    /// [`Mem::try_read`] for a diagnostic that looks at memory without the touch census counting it
    /// (the census itself, a dump).
    pub fn peek(&self, addr: u32, buf: &mut [u8]) -> Result<(), Fault> {
        self.read_pages(addr, buf, false)
    }

    /// [`Mem::try_read`]; `count`: a read of a page the touch census marked is counted.
    fn read_pages(&self, addr: u32, buf: &mut [u8], count: bool) -> Result<(), Fault> {
        let mut a = addr;
        let mut done = 0;
        while done < buf.len() {
            let off = (a as usize) & (PAGE - 1);
            let n = (PAGE - off).min(buf.len() - done);
            let state = self.page_state((a >> PAGE_BITS) as usize);
            if state != MAPPED {
                if state != TOUCH {
                    return Err(Fault(a));
                }
                if count {
                    self.touch_note(a, n, false);
                }
            }
            // SAFETY: `[a, a + n)` lies in one mapped page; `buf` is host memory of its own (no
            // reference into the guest space leaves this module). A plain copy (module
            // documentation, "Threads").
            unsafe {
                std::ptr::copy_nonoverlapping(self.host_at(a), buf.as_mut_ptr().add(done), n)
            };
            done += n;
            a = a.wrapping_add(n as u32);
        }
        Ok(())
    }

    pub fn try_write(&self, addr: u32, data: &[u8]) -> Result<(), Fault> {
        if self.check_store {
            self.check_store_at(addr, data.len() as u32);
        }
        if self.watched_page(addr, data.len() as u32) {
            self.watch_note(addr, data.len() as u32, Some(data), WatchKind::Write);
        }
        let written = self.try_write_raw(addr, data);
        self.note_written(addr, data.len() as u32);
        written
    }

    /// [`Mem::try_write`] without the write watch.
    fn try_write_raw(&self, addr: u32, data: &[u8]) -> Result<(), Fault> {
        let mut a = addr;
        let mut done = 0;
        while done < data.len() {
            let off = (a as usize) & (PAGE - 1);
            let n = (PAGE - off).min(data.len() - done);
            let state = self.page_state((a >> PAGE_BITS) as usize);
            if state != MAPPED {
                if state != TOUCH {
                    return Err(Fault(a));
                }
                self.touch_note(a, n, true);
            }
            // SAFETY: `[a, a + n)` lies in one mapped page; `data` is host memory of its own (no
            // reference into the guest space leaves this module). A plain copy, as in `read_pages`.
            unsafe { std::ptr::copy_nonoverlapping(data.as_ptr().add(done), self.host_at(a), n) };
            done += n;
            a = a.wrapping_add(n as u32);
        }
        Ok(())
    }

    /// Zeroes `[addr, addr + len)` page by page (what writing `len` zero bytes does, without
    /// a buffer of them). Panics as [`Mem::write`] does on the first unmapped byte, with the
    /// bytes before it zeroed.
    pub fn zero(&self, addr: u32, len: u32) {
        if self.check_store {
            self.check_store_at(addr, len);
        }
        if self.watched_page(addr, len) {
            self.watch_note(addr, len, None, WatchKind::Zero);
        }
        self.zero_raw(addr, len);
        self.note_written(addr, len);
    }

    /// [`Mem::zero`] without the write watch.
    fn zero_raw(&self, addr: u32, len: u32) {
        let mut a = addr;
        let mut left = len as usize;
        while left > 0 {
            let off = (a as usize) & (PAGE - 1);
            let n = (PAGE - off).min(left);
            let state = self.page_state((a >> PAGE_BITS) as usize);
            if state != MAPPED {
                if state != TOUCH {
                    panic!("write to unmapped memory at {a:08x}{}", moved_note(a));
                }
                self.touch_note(a, n, true);
            }
            // SAFETY: `[a, a + n)` lies in one mapped page. A plain write, as in `read_pages`.
            unsafe { std::ptr::write_bytes(self.host_at(a), 0, n) };
            left -= n;
            a = a.wrapping_add(n as u32);
        }
    }

    /// Reads bytes. Panics with the address on a fault: a translated
    /// function touched memory that was never provided.
    pub fn read(&self, addr: u32, buf: &mut [u8]) {
        if let Err(Fault(a)) = self.try_read(addr, buf) {
            self.read_fault(a)
        }
    }

    /// The panic of a read that met the unmapped address `a` ([`Mem::read`]).
    #[cold]
    #[inline(never)]
    fn read_fault(&self, a: u32) -> ! {
        match self.freed_block_of(a) {
            Some(block) => panic!("read of unmapped memory at {a:08x} ({block})"),
            None => panic!("read of unmapped memory at {a:08x}{}", moved_note(a)),
        }
    }

    /// With the freed-block check: the waiting freed block a fault at `a` came from, when `a` is
    /// a [`freed_word`] plus less than 64 KB: the block and what the check knows of it.
    #[cold]
    fn freed_block_of(&self, a: u32) -> Option<String> {
        if let (true, Some(s)) = (self.view_check, self.shared) {
            return s.with(|m| m.freed_block_of(a));
        }
        let c = self.check.as_deref()?;
        c.quarantine.as_ref()?;
        if a < FREED_WORDS {
            return None;
        }
        let word = a & 0x0fff_ffff;
        (0..0x1_0000u32.min(word + 1)).find_map(|offset| {
            let base = (word - offset) << 4;
            [base, base + 8].into_iter().find_map(|block| {
                describe_freed(c, block).map(|what| {
                    format!(
                        "a pointer read from the freed block {block:08x}, plus {offset:#x}: {what}"
                    )
                })
            })
        })
    }

    /// With the freed-block check: what it knows of the freed block that starts at `addr`, while
    /// it waits (`None` for any other address, or without the check).
    pub fn freed_block_info(&self, addr: u32) -> Option<String> {
        if let (true, Some(s)) = (self.view_check, self.shared) {
            return s.with(|m| m.freed_block_info(addr));
        }
        let c = self.check.as_deref()?;
        describe_freed(c, addr).map(|what| format!("the freed block {addr:08x}: {what}"))
    }

    pub fn write(&self, addr: u32, data: &[u8]) {
        if let Err(Fault(a)) = self.try_write(addr, data) {
            panic!("write to unmapped memory at {a:08x}{}", moved_note(a));
        }
    }

    pub fn bytes(&self, addr: u32, len: u32) -> Vec<u8> {
        let mut v = vec![0; len as usize];
        self.read(addr, &mut v);
        v
    }

    /// Whether a load or store of up to 8 bytes at `a` takes the fast path: the page holding `a`
    /// and the page after it are both mapped, so the bytes are mapped wherever in the page they
    /// start, even across its end (the guest space is one host block). One 2-byte load of the
    /// table of mapped pages, whose bytes are exactly 1 for a mapped page; this one test costs
    /// as many instructions as the old page table's null test, where testing the offset in the
    /// page as well (to keep the bytes inside one page) measured slower on random accesses.
    #[inline(always)]
    fn fast_at(&self, a: u32) -> bool {
        // SAFETY: the table has a byte for page `PAGES` too (always 0: the space ends there), so
        // both bytes of the pair lie in it; it changes only through `&mut self` (module
        // documentation), so this plain load races no change of it.
        let pair = unsafe {
            std::ptr::read_unaligned(self.space.flag((a >> PAGE_BITS) as usize).cast::<u16>())
        };
        pair == MAPPED_PAIR
    }

    /// Whether the `n` bytes at `a` lie in one mapped page: the fast path's second chance, for
    /// the last mapped page of a range (whose next page is not mapped).
    #[inline(always)]
    fn in_one_mapped_page(&self, a: u32, n: usize) -> bool {
        // Plainly mapped only: an access to a [`TOUCH`] page goes on to the slow path that counts it.
        (a as usize & (PAGE - 1)) <= PAGE - n
            && self.page_state((a >> PAGE_BITS) as usize) == MAPPED
    }

    /// The `N` bytes at `a` (`N` at most 8): one fixed-size host load at `base + a` when
    /// [`Mem::fast_at`] allows it (no call to `memcpy`, which a variable-length copy costs; the
    /// translated code reads memory hundreds of millions of times a second), else
    /// [`Mem::load_slow`]. Faults (panics) exactly as [`Mem::read`] does.
    #[inline(always)]
    fn load<const N: usize>(&self, a: u32) -> [u8; N] {
        debug_assert!(N <= 8);
        let p = self.host_at(a);
        if self.fast_at(a) {
            // SAFETY: the `N` bytes start in a mapped page and end in it or in the next one,
            // also mapped. A plain load (module documentation, "Threads").
            return unsafe { std::ptr::read_unaligned(p.cast::<[u8; N]>()) };
        }
        self.load_slow(a)
    }

    /// The word at `a` when [`Mem::u32`] reads it without [`Mem::read`] (its page and the next
    /// are mapped, or it lies inside one mapped page), else `None`: for a caller that keeps the
    /// slow path out of its own body (`Engine::vcall`). Reads as [`Mem::load`] does, with no
    /// other effect.
    #[inline(always)]
    pub(crate) fn u32_in_page(&self, a: u32) -> Option<u32> {
        let p = self.host_at(a);
        if self.fast_at(a) || self.in_one_mapped_page(a, 4) {
            // SAFETY: as in `Mem::load` and `Mem::load_slow`: four mapped bytes.
            return Some(u32::from_le_bytes(unsafe {
                std::ptr::read_unaligned(p.cast::<[u8; 4]>())
            }));
        }
        None
    }

    /// [`Mem::load`] when the page after `a`'s is not mapped (or `a`'s is not): still one host
    /// load when the bytes lie inside one mapped page, else [`Mem::read`] across the page
    /// boundary or into the unmapped page.
    #[cold]
    #[inline(never)]
    fn load_slow<const N: usize>(&self, a: u32) -> [u8; N] {
        if self.in_one_mapped_page(a, N) {
            // SAFETY: the `N` bytes lie in one mapped page. A plain load, as in `Mem::load`.
            return unsafe { std::ptr::read_unaligned(self.host_at(a).cast::<[u8; N]>()) };
        }
        let mut b = [0; N];
        self.read(a, &mut b);
        b
    }

    /// The store diagnostics of [`Mem::store`], out of its hot path.
    #[cold]
    #[inline(never)]
    fn store_diagnostics(&self, a: u32, b: &[u8]) {
        if let (true, &[b0, b1, b2, b3]) = (self.touch.is_some(), b) {
            self.touch_store_word(a, u32::from_le_bytes([b0, b1, b2, b3]));
        }
        if self.check_store {
            self.check_store_at(a, b.len() as u32);
        }
        if self.watched_page(a, b.len() as u32) {
            self.watch_note(a, b.len() as u32, Some(b), WatchKind::Write);
        }
        if let Some(r) = &self.race {
            r.store(a, b.len() as u32, self.check_frame().0);
        }
    }

    /// Writes the `N` bytes `b` at `a`, as [`Mem::load`] reads them.
    #[inline(always)]
    fn store<const N: usize>(&self, a: u32, b: [u8; N]) {
        // One test for both diagnostics (the write watch, the block check's store mode), so a
        // normal run pays a single predictable branch per store.
        if self.store_diag {
            return self.store_watched(a, b);
        }
        debug_assert!(N <= 8);
        let p = self.host_at(a);
        if self.fast_at(a) {
            // SAFETY: the `N` bytes start in a mapped page and end in it or in the next one,
            // also mapped. A plain store, as `Mem::load` loads.
            unsafe { std::ptr::write_unaligned(p.cast::<[u8; N]>(), b) };
            return;
        }
        self.store_slow(a, b)
    }

    /// [`Mem::store`] with a store diagnostic or the store track on, out of its hot path: the
    /// diagnostics see the store before it is made, the track marks its pages after.
    #[cold]
    #[inline(never)]
    fn store_watched<const N: usize>(&self, a: u32, b: [u8; N]) {
        if self.other_diag {
            self.store_diagnostics(a, &b);
        }
        if self.fast_at(a) {
            // SAFETY: as in `Mem::store`.
            unsafe { std::ptr::write_unaligned(self.host_at(a).cast::<[u8; N]>(), b) };
        } else {
            self.store_slow(a, b);
        }
        if let Some(t) = self.track.as_deref() {
            t.note(a, N as u32);
        }
        if let Some(log) = self.store_log.as_deref() {
            lock(log).note(a, &b);
        }
    }

    /// [`Mem::store`] off its fast path, as [`Mem::load_slow`] for loads.
    #[cold]
    #[inline(never)]
    fn store_slow<const N: usize>(&self, a: u32, b: [u8; N]) {
        if self.in_one_mapped_page(a, N) {
            // SAFETY: the `N` bytes lie in one mapped page. A plain store, as in `Mem::store`.
            unsafe { std::ptr::write_unaligned(self.host_at(a).cast::<[u8; N]>(), b) };
            return;
        }
        if let Err(Fault(at)) = self.try_write_raw(a, &b) {
            panic!("write to unmapped memory at {at:08x}{}", moved_note(at));
        }
    }

    #[inline]
    pub fn u8(&self, a: u32) -> u8 {
        self.load::<1>(a)[0]
    }
    #[inline]
    pub fn u16(&self, a: u32) -> u16 {
        u16::from_le_bytes(self.load(a))
    }
    #[inline]
    pub fn u32(&self, a: u32) -> u32 {
        u32::from_le_bytes(self.load(a))
    }
    #[inline]
    pub fn u64(&self, a: u32) -> u64 {
        u64::from_le_bytes(self.load(a))
    }
    #[inline]
    pub fn i8(&self, a: u32) -> i8 {
        self.u8(a) as i8
    }
    #[inline]
    pub fn i16(&self, a: u32) -> i16 {
        self.u16(a) as i16
    }
    #[inline]
    pub fn i32(&self, a: u32) -> i32 {
        self.u32(a) as i32
    }
    #[inline]
    pub fn f32(&self, a: u32) -> f32 {
        f32::from_bits(self.u32(a))
    }
    #[inline]
    pub fn f64(&self, a: u32) -> f64 {
        f64::from_bits(self.u64(a))
    }

    #[inline]
    pub fn set_u8(&self, a: u32, v: u8) {
        self.store(a, [v]);
    }
    #[inline]
    pub fn set_u16(&self, a: u32, v: u16) {
        self.store(a, v.to_le_bytes());
    }
    #[inline]
    pub fn set_u32(&self, a: u32, v: u32) {
        self.store(a, v.to_le_bytes());
    }
    /// Publishes earlier guest writes before storing this word (an inlined x86 lock release).
    /// Shared, aligned mapped words use a release atomic store; [`atomic_u32`] preserves the
    /// write track's atomic mark. Unaligned or unmapped shared words retain the ordinary store's
    /// diagnostics and fault behavior after a release fence. Without shared memory the normal
    /// store is used, including write watches and every other store diagnostic.
    #[inline]
    pub fn set_u32_release(&self, a: u32, v: u32) {
        if self.is_shared() {
            if let Some(word) = self.atomic_u32(a) {
                word.store(v, std::sync::atomic::Ordering::Release);
                return;
            }
            std::sync::atomic::fence(std::sync::atomic::Ordering::Release);
        }
        self.set_u32(a, v);
    }
    #[inline]
    pub fn set_u64(&self, a: u32, v: u64) {
        self.store(a, v.to_le_bytes());
    }
    #[inline]
    pub fn set_i8(&self, a: u32, v: i8) {
        self.set_u8(a, v as u8);
    }
    #[inline]
    pub fn set_i16(&self, a: u32, v: i16) {
        self.set_u16(a, v as u16);
    }
    #[inline]
    pub fn set_i32(&self, a: u32, v: i32) {
        self.set_u32(a, v as u32);
    }
    #[inline]
    pub fn set_f32(&self, a: u32, v: f32) {
        self.set_u32(a, v.to_bits());
    }
    #[inline]
    pub fn set_f64(&self, a: u32, v: f64) {
        self.set_u64(a, v.to_bits());
    }

    /// A [`Span`] of the [`SPAN`] bytes from `a`: one test of the table (the page holding `a` and the
    /// next both plainly mapped, as [`Mem::load`]'s fast path tests), then plain reads. `None` when
    /// that test fails (a page not mapped, or one the touch census marked): a caller that only reads
    /// ahead skips it, and anything else reads through [`Mem::u32`] as before.
    #[inline(always)]
    pub fn span(&self, a: u32) -> Option<Span<'_>> {
        if self.fast_at(a) {
            Some(Span {
                host: self.host_at(a),
                _mem: std::marker::PhantomData,
            })
        } else {
            None
        }
    }

    /// NUL-terminated byte string at `a` (without the NUL). Searched a page at a time; a string
    /// that runs into an unmapped page faults at that page's first byte, as reading it byte by
    /// byte does.
    pub fn cstr(&self, a: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut p = a;
        loop {
            if !self.mapped_at(p) {
                self.read_fault(p);
            }
            let n = PAGE - (p as usize & (PAGE - 1));
            let at = self.host_at(p);
            // Each byte read once, through the raw pointer (no slice into guest memory, which a
            // store through `&self` may change), up to the NUL or the page's end.
            let mut found = None;
            for i in 0..n {
                // SAFETY: `p + i` lies in the rest of one mapped page. A plain read (module
                // documentation, "Threads").
                let c = unsafe { at.add(i).read() };
                if c == 0 {
                    found = Some(i);
                    break;
                }
                out.push(c);
            }
            if self.page_state((p >> PAGE_BITS) as usize) == TOUCH {
                self.touch_note(p, found.map_or(n, |len| len + 1), false);
            }
            if found.is_some() {
                return out;
            }
            p = p.wrapping_add(n as u32);
        }
    }

    /// Writes `s` and a NUL at `a`.
    pub fn set_cstr(&self, a: u32, s: &[u8]) {
        self.write(a, s);
        self.set_u8(a.wrapping_add(s.len() as u32), 0);
    }

    /// The highest address the heap has reached: no block was ever handed out at or above it.
    /// Tools that map their own memory inside the heap range above it (the oracle check's
    /// buffer arena at 0x30000000) check that the heap has not reached them. The heap's next
    /// fresh address can be lower: it comes down again when the blocks at the top are freed
    /// (`mem/heap.rs`), and this stays at the highest it has been.
    pub fn heap_top(&self) -> u32 {
        if let Some(s) = self.shared {
            return s.with(|m| m.heap_top());
        }
        self.heap.peak()
    }

    /// The bytes the heap can still hand out, in both its ranges (`GlobalMemoryStatus`'s
    /// available virtual size).
    pub fn heap_available(&self) -> u64 {
        if let Some(s) = self.shared {
            return s.with(|m| m.heap_available());
        }
        self.heap.available()
    }

    /// Allocates `size` bytes (8-byte aligned, zero-filled) on the heap, as a block of the exe's
    /// memory pool for that size ([`block_bytes`]). A freed block of the same pool is reused
    /// first, newest first: from its quick stack (up to 4 KB), or among the first blocks of its
    /// bin; else part of a bigger free block, else fresh memory. A fitting block deeper in its bin
    /// is used only when the top has no room (`mem/heap.rs` has the policy). As in the exe, a
    /// freed small block never comes back for another pool's request (a 12-byte object's block
    /// not for a 16-byte one), unless the quick stacks, over their bound, moved it on.
    pub fn alloc(&mut self, size: u32) -> u32 {
        let timer = crate::hitch::heap_timer();
        let addr = self.alloc_untimed(size);
        crate::hitch::heap_timer_end(timer);
        addr
    }

    /// [`Mem::alloc`] without the hitch log's timing.
    fn alloc_untimed(&mut self, size: u32) -> u32 {
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.alloc(size));
        }
        crate::hitch::heap(false);
        let asked = size;
        let guard = if self.check.is_some() { GUARD } else { 0 };
        let pool = heap::pool_size(size);
        let size = heap::class_bytes(pool) + guard;
        let odd = pool & ODD_POOL;
        let addr = match self.heap.take(size - odd) {
            Some(a) => a,
            None => self.heap_exhausted(size),
        };
        self.map(addr, size);
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Alloc);
        }
        self.zero_raw(addr, size);
        // The zeroed block's pages (the store track), after the zeroing.
        self.note_written(addr, size);
        if let Some(r) = &self.race {
            r.forget(addr, size);
        }
        self.live.insert(addr, size | odd);
        if guard != 0 {
            self.check_guard_block(addr, asked, size);
        }
        if self.touch.is_some() {
            let path = self
                .check
                .as_deref()
                .and_then(|c| c.alloc_paths.get(&addr))
                .cloned()
                .unwrap_or_default();
            self.touch_alloc(addr, asked, &path);
        }
        addr
    }

    /// Frees a block from [`Mem::alloc`]. Freeing 0 does nothing (as the
    /// game's `Deallocate`); freeing anything else that is not a live block
    /// panics.
    pub fn free(&mut self, addr: u32) {
        if addr == 0 {
            return;
        }
        let timer = crate::hitch::heap_timer();
        self.free_untimed(addr);
        crate::hitch::heap_timer_end(timer);
    }

    /// [`Mem::free`] (a block that is not 0) without the hitch log's timing.
    fn free_untimed(&mut self, addr: u32) {
        if self.pool_free(addr) {
            return;
        }
        if self.pools.as_deref().is_some_and(|t| t.is_run_block(addr)) {
            panic!("free of {addr:08x}, which is not a live heap block (a thread heap run's own)");
        }
        if let Some(s) = self.shared {
            return self.with_shared(s, |m| m.free(addr));
        }
        crate::hitch::heap(true);
        let entry = self
            .live
            .remove(&addr)
            .unwrap_or_else(|| panic!("free of {addr:08x}, which is not a live heap block"));
        let size = entry & !ODD_POOL;
        // Tagged objects in the block lose their tags before the freed check fills it.
        if self.touch.is_some() {
            self.touch_forget(addr, size);
        }
        // The watch sees the bytes the block held, before the freed check fills it.
        if self.watched_page(addr, size) {
            self.watch_note(addr, size, None, WatchKind::Free);
        }
        let mut released = None;
        if let Some(c) = self.check.as_deref() {
            let info = c.blocks.get(&addr).copied();
            self.check_free_block(addr);
            released = self.quarantine_block(addr, size, info);
            if released.is_none() {
                if let Some(c) = self.check.as_deref_mut() {
                    c.alloc_paths.remove(&addr);
                    c.alloc_threads.remove(&addr);
                    c.pending_path.clear();
                }
            }
        }
        match released {
            // Blocks leaving the freed-block check's quarantine go straight to the bins, where
            // they merge with their free neighbours.
            Some(blocks) => {
                for (a, s) in blocks {
                    self.heap.release(a, s);
                }
            }
            None => self.heap.give(addr, size - (entry & ODD_POOL)),
        }
        // The block's pages, after the freed check's fill and the bins' links are written.
        self.note_written(addr, size);
    }

    /// Stops with the heap's state: live blocks and bytes, free bytes and blocks with the
    /// largest free block, what waited in the quick stacks when the request came (the request
    /// moved it all to the bins before giving up, so it is counted in the free bytes too), the
    /// bytes in the block check's quarantine, and the sizes holding the most live and the most
    /// free bytes.
    #[cold]
    #[inline(never)]
    fn heap_exhausted(&self, size: u32) -> ! {
        fn most(by_size: HashMap<u32, (u64, u64)>) -> String {
            let mut top: Vec<_> = by_size.into_iter().collect();
            top.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(a.0.cmp(&b.0)));
            top.iter()
                .take(8)
                .map(|(s, (n, b))| format!("{n}x{s}={}MB", b >> 20))
                .collect::<Vec<_>>()
                .join(" ")
        }
        let tally = |sizes: &mut dyn Iterator<Item = u32>| {
            let mut by_size: HashMap<u32, (u64, u64)> = HashMap::new();
            for s in sizes {
                let e = by_size.entry(s).or_default();
                e.0 += 1;
                e.1 += u64::from(s);
            }
            by_size
        };
        let live: u64 = self.live.values().map(|&s| u64::from(s & !ODD_POOL)).sum();
        let quarantine = self.check.as_deref().map_or(0, |c| c.quarantine_bytes);
        let h = &self.heap;
        let waited = h.failed_flush();
        panic!(
            "heap exhausted allocating {size} bytes (live {} blocks {}MB, free {}MB in {} blocks, \
             the largest {} bytes, quick stacks {}KB in {} blocks (moved to the bins first), \
             quarantine {}MB, top {:08x}; most live {}; most free {})",
            self.live.len(),
            live >> 20,
            h.free_bytes() >> 20,
            h.free_blocks(),
            h.largest_free(),
            waited.0 >> 10,
            waited.1,
            quarantine >> 20,
            h.top(),
            most(tally(&mut self.live.values().map(|&s| s & !ODD_POOL))),
            most(tally(&mut h.free_sizes()))
        )
    }

    /// Size of a live heap block.
    pub fn block_size(&self, addr: u32) -> Option<u32> {
        if let Some(run) = self.pools.as_deref().and_then(|t| t.run_of(addr)) {
            return run.asked_of(addr).map(|_| run.stride);
        }
        if let Some(s) = self.shared {
            return s.with(|m| m.block_size(addr));
        }
        if let Some(&(asked, _)) = self.check.as_deref().and_then(|c| c.blocks.get(&addr)) {
            return Some(block_bytes(asked));
        }
        self.live.get(&addr).map(|&s| s & !ODD_POOL)
    }

    /// Checks the heap's bookkeeping against the live blocks and those the freed-block check
    /// holds back (see `heap::Heap::check`).
    #[cfg(test)]
    pub(crate) fn check_heap(&self) {
        let held = self
            .check
            .as_deref()
            .and_then(|c| c.quarantine.as_ref())
            .into_iter()
            .flatten()
            .copied();
        self.heap.check(
            self.live
                .iter()
                .map(|(&a, &s)| (a, s & !ODD_POOL))
                .chain(held),
        );
    }

    /// Takes the rest of the heap's lower range as one live block without mapping its pages:
    /// the next allocation that does not fit in a free block goes to the upper range (the
    /// tests of a heap that has used its lower range). Answers the block, if any was left.
    #[cfg(test)]
    pub(crate) fn fill_lower_range(&mut self) -> Option<(u32, u32)> {
        let taken = self.heap.take_lower_rest();
        if let Some((a, s)) = taken {
            self.live.insert(a, s);
        }
        taken
    }

    /// Takes the rest of both heap ranges as live blocks (one per range) without mapping their
    /// pages: the tests of a full heap.
    #[cfg(test)]
    pub(crate) fn fill_heap(&mut self) {
        for (a, s) in self.heap.take_rest() {
            self.live.insert(a, s);
        }
    }
}

/// The bytes a [`Span`] reaches from its address: one page. [`Mem::span`] tested the page holding
/// the address and the next, so every byte up to the end of the next page is mapped, at least this
/// many from the address.
pub const SPAN: u32 = PAGE as u32;

/// Guest memory from one address after [`Mem::span`]'s single test of the table: words at offsets
/// below [`SPAN`] read as plain host loads, with no test of their own, and the read never faults.
/// Read-only. It borrows the [`Mem`], so while it lives nothing that needs `&mut` of the engine
/// runs (no call into other game code, no map or unmap): a span lives inside one stretch of
/// straight code.
#[derive(Clone, Copy)]
pub struct Span<'m> {
    host: *const u8,
    _mem: std::marker::PhantomData<&'m Mem>,
}

impl Span<'_> {
    /// The word at `off`.
    #[inline(always)]
    pub fn u32(&self, off: u32) -> u32 {
        // A constant offset folds this test away.
        assert!(off <= SPAN - 4, "span read past its end");
        // SAFETY: `Mem::span` found the page holding the span's address and the next mapped, so
        // the `SPAN` bytes from it are, and `[off, off + 4)` lies inside them (above). The span
        // borrows the `Mem`, and the table changes only through `&mut Mem`; with real threads the
        // shared space keeps unmapped pages committed until the thread host's barrier, as for
        // every load (the module's "Threads"). A plain load, as `Mem::load`'s fast path makes.
        u32::from_le_bytes(unsafe {
            std::ptr::read_unaligned(self.host.add(off as usize).cast::<[u8; 4]>())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pages the store track handed over since the last look.
    fn dirty(t: &track::Track) -> Vec<u32> {
        let mut v = Vec::new();
        t.take_dirty(|p| v.push(p));
        v
    }

    /// The store log: stores of every width and bulk writes noted in order with their bytes, runs
    /// that continue each other joined, the skipped range left out, a paused write noted by place only; at its end
    /// the one flag every store tests is off again.
    #[test]
    fn the_store_log_notes_writes_in_order() {
        let mut m = Mem::new();
        m.map(0x10000, 0x3000);
        m.set_u32(0x10000, 1);
        m.store_log_begin(0x12000, 0x13000);
        assert!(m.store_log_on() && m.store_diag);
        m.set_u32(0x10100, 0x1122_3344);
        m.set_u16(0x10104, 0x5566);
        m.store_log_mark(1, 7);
        m.set_u8(0x11000, 7);
        m.set_u32(0x12010, 9);
        m.store_log_pause(true);
        m.set_u32(0x10200, 5);
        m.store_log_pause(false);
        m.write(0x11010, &[1, 2, 3]);
        m.zero(0x11020, 2);
        let log = m.store_log_end();
        assert!(!m.store_log_on() && !m.store_diag);
        assert_eq!(
            log,
            [
                (0x10100, vec![0x44, 0x33, 0x22, 0x11, 0x66, 0x55]),
                (STORE_LOG_MARK + 1, vec![7, 0, 0, 0]),
                (0x11000, vec![7]),
                (
                    STORE_LOG_MARK + STORE_LOG_QUIET,
                    vec![0, 2, 1, 0, 4, 0, 0, 0]
                ),
                (0x11010, vec![1, 2, 3]),
                (0x11020, vec![0, 0]),
            ]
        );
        // Off: nothing more is noted.
        m.set_u32(0x10300, 1);
        assert!(m.store_log_end().is_empty());
    }

    /// The read audit: loads of every width and reads noted in order, paused stretches left out; stores still made;
    /// at its end the pages are plainly mapped again and nothing more is noted.
    #[test]
    fn the_read_audit_notes_reads() {
        let mut m = Mem::new();
        m.map(0x10000, 0x2000);
        m.set_u32(0x10100, 7);
        m.read_audit_begin();
        assert_eq!(m.u32(0x10100), 7);
        m.set_u32(0x10200, 9);
        m.read_audit_pause(true);
        let _ = m.u16(0x10300);
        m.read_audit_pause(false);
        let mut b = [0u8; 3];
        m.read(0x10ffe, &mut b);
        let log = m.read_audit_end();
        assert_eq!(log, [(0x10100, 4), (0x10ffe, 2), (0x11000, 1)]);
        assert_eq!(m.u32(0x10200), 9);
        assert_eq!(m.page_state(0x10), MAPPED);
        let _ = m.u32(0x10100);
        assert!(m.read_audit_end().is_empty());
    }

    /// The store track: stores of every width, writes, zeroing and the interlocked words mark the
    /// tracked pages they touch (both pages of a store across a page end), and only those; taking
    /// the dirty pages clears them; off, nothing is tested.
    #[test]
    fn track_marks_the_tracked_pages_written() {
        let mut m = Mem::new();
        assert!(!m.store_diag, "off: the store test stays the one flag");
        m.map(0x0010_0000, 0x5000);
        let t = m.enable_track().unwrap();
        assert!(
            std::sync::Arc::ptr_eq(&t, &m.enable_track().unwrap()),
            "one track"
        );
        t.set_tracked(0x0010_1000, 0x2000, true);
        assert!(t.is_tracked(0x101) && t.is_tracked(0x102) && !t.is_tracked(0x103));
        assert_eq!(
            dirty(&t),
            vec![0x0010_1000, 0x0010_2000],
            "pages tracked from now on are checked once"
        );
        m.set_u32(0x0010_0010, 1);
        m.set_u8(0x0010_3010, 1);
        assert_eq!(dirty(&t), Vec::<u32>::new(), "untracked pages");
        m.set_u16(0x0010_1ffe, 7);
        assert_eq!(dirty(&t), vec![0x0010_1000]);
        assert_eq!(dirty(&t), Vec::<u32>::new(), "taken: cleared");
        // A store across the end of an untracked page into a tracked one.
        m.set_u32(0x0010_0ffe, 7);
        assert_eq!(dirty(&t), vec![0x0010_1000]);
        m.set_u64(0x0010_2ffc, 7);
        assert_eq!(dirty(&t), vec![0x0010_2000]);
        // What a store writes is written as ever (read before the zeroing below clears it).
        assert_eq!(m.u64(0x0010_2ffc), 7);
        m.set_f64(0x0010_2008, 1.5);
        m.set_u32(0x0010_1008, 1);
        assert_eq!(dirty(&t), vec![0x0010_1000, 0x0010_2000]);
        m.write(0x0010_0ff0, &[1; 0x20]);
        assert_eq!(dirty(&t), vec![0x0010_1000]);
        m.zero(0x0010_0000, 0x4000);
        assert_eq!(dirty(&t), vec![0x0010_1000, 0x0010_2000]);
        m.try_write(0x0010_2000, &[1, 2]).unwrap();
        assert_eq!(dirty(&t), vec![0x0010_2000]);
        assert!(m.atomic_u32(0x0010_1004).is_some());
        assert_eq!(dirty(&t), vec![0x0010_1000], "an interlocked word");
        assert_eq!(
            dirty(&t),
            vec![0x0010_1000],
            "and again at the next take (its operation follows the hand out)"
        );
        assert_eq!(dirty(&t), Vec::<u32>::new(), "then clean");
        t.set_tracked(0x0010_1000, 0x1000, false);
        m.set_u32(0x0010_1004, 9);
        assert_eq!(dirty(&t), Vec::<u32>::new(), "no longer tracked");
        assert_eq!(m.u32(0x0010_1004), 9);
        assert_eq!(m.u64(0x0010_2ffc), 0, "zeroed");
    }

    /// A freed block, and pages unmapped or mapped again, mark the tracked pages they cover.
    #[test]
    fn track_marks_frees_and_page_changes() {
        let mut m = Mem::new();
        let t = m.enable_track().unwrap();
        let block = m.alloc(0x40);
        let page = block & !0xfff;
        t.set_tracked(page, 0x1000, true);
        let _ = dirty(&t);
        m.free(block);
        assert_eq!(dirty(&t), vec![page], "the freed block");
        // The block handed out again is zeroed: its page is marked.
        let again = m.alloc(0x40);
        assert_eq!(again & !0xfff, page, "the same page reused");
        assert_eq!(dirty(&t), vec![page], "the reused block's zeroing");
        m.map(0x0800_0000, 0x2000);
        t.set_tracked(0x0800_1000, 0x1000, true);
        m.unmap(0x0800_0000, 0x2000);
        assert_eq!(dirty(&t), vec![0x0800_1000], "unmapped");
        m.map(0x0800_0000, 0x2000);
        assert_eq!(dirty(&t), vec![0x0800_1000], "mapped again");
    }

    /// Shared (real threads): the memory and every view carry the one track; a view's stores mark it.
    #[test]
    fn track_is_carried_into_every_view() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x2000);
        let t = m.enable_track().unwrap();
        t.set_tracked(0x0010_0000, 0x1000, true);
        m.start_sharing();
        let _ = dirty(&t);
        m.set_u32(0x0010_0004, 1);
        assert_eq!(dirty(&t), vec![0x0010_0000], "the shared memory's own view");
        let v = m.view();
        v.set_u32(0x0010_0008, 1);
        assert_eq!(dirty(&t), vec![0x0010_0000], "a new view");
        // Once shared, a memory without a track cannot get one (views made before could not carry
        // it): the caller goes without.
        let mut other = Mem::new();
        other.start_sharing();
        assert!(other.enable_track().is_none());
    }

    /// [`Mem::same`] is [`Mem::try_read`] and a compare: true only when every byte is mapped and equal, across a
    /// page's end too, for a difference in the eight-byte part, in the tail and in the next page alike.
    #[test]
    fn same_compares_in_place_as_a_read_and_compare() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x2000);
        let at = 0x0010_0ff3u32;
        let bytes: Vec<u8> = (0..37u8)
            .map(|i| i.wrapping_mul(7).wrapping_add(1))
            .collect();
        m.write(at, &bytes);
        assert!(
            m.same(at, &bytes),
            "the bytes written, across the page's end"
        );
        assert!(m.same(at, &[]), "nothing to compare");
        assert!(m.same(at + 3, &bytes[3..14]), "a piece of them");
        for i in [0usize, 7, 8, 12, 13, 14, 36] {
            let mut other = bytes.clone();
            other[i] ^= 0x40;
            assert!(!m.same(at, &other), "byte {i} differs");
            let mut got = vec![0u8; other.len()];
            assert_eq!(
                m.try_read(at, &mut got).is_ok() && got == other,
                m.same(at, &other),
                "as a read and compare (byte {i})"
            );
        }
        // Unmapped: the page after the mapped range, and bytes running into it.
        assert!(!m.same(0x0010_2000, &[0]), "unmapped");
        let end = 0x0010_1ffc;
        let tail = [0u8; 8];
        assert!(!m.same(end, &tail), "running into an unmapped page");
        assert!(m.same(end, &tail[..4]), "the mapped part alone (zero)");
    }

    /// The write watch with the track on: both see a store.
    #[test]
    fn track_and_watch_together() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x1000);
        let t = m.enable_track().unwrap();
        t.set_tracked(0x0010_0000, 0x1000, true);
        let _ = dirty(&t);
        m.watch(0x0010_0000, 8, false);
        m.set_u32(0x0010_0000, 5);
        assert_eq!(dirty(&t), vec![0x0010_0000]);
        assert_eq!(m.take_watch_hits().len(), 1, "the watch saw it");
    }

    #[test]
    fn release_store_preserves_nonshared_track_and_watch() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x1000);
        let t = m.enable_track().unwrap();
        t.set_tracked(0x0010_0000, 0x1000, true);
        let _ = dirty(&t);
        m.watch(0x0010_0000, 8, false);
        m.set_u32_release(0x0010_0004, 0x1234_5678);
        assert_eq!(m.u32(0x0010_0004), 0x1234_5678);
        assert_eq!(dirty(&t), vec![0x0010_0000]);
        let hits = m.take_watch_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(
            (hits[0].addr, hits[0].old, hits[0].new, hits[0].kind),
            (0x0010_0004, 0, 0x1234_5678, WatchKind::Write)
        );
    }

    #[test]
    fn release_store_is_shared_and_keeps_the_track_atomic_mark() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x2000);
        let t = m.enable_track().unwrap();
        t.set_tracked(0x0010_0000, 0x1000, true);
        m.start_sharing();
        let _ = dirty(&t);
        m.set_u32_release(0x0010_0004, 0x8765_4321);
        assert_eq!(dirty(&t), vec![0x0010_0000]);
        let other = m.view();
        assert_eq!(
            other
                .atomic_u32(0x0010_0004)
                .unwrap()
                .load(std::sync::atomic::Ordering::Acquire),
            0x8765_4321
        );
    }

    #[test]
    fn release_store_shared_fallback_retains_unaligned_and_fault_behavior() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x2000);
        m.start_sharing();
        assert!(m.atomic_u32(0x0010_0ffe).is_none());
        m.set_u32_release(0x0010_0ffe, 0x1122_3344);
        assert_eq!(m.view().u32(0x0010_0ffe), 0x1122_3344);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.set_u32_release(0x0020_0000, 0);
        }));
        assert!(
            stopped.is_err(),
            "an unmapped release store must still fault"
        );
    }

    /// A span reads what `Mem::u32` reads, only where its page and the next are plainly mapped.
    #[test]
    fn span_reads_as_u32_where_both_pages_are_mapped() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x3000);
        m.set_u32(0x0010_0ffe, 0x1122_3344);
        m.set_u32(0x0010_1e00, 0x5566_7788);
        let s = m.span(0x0010_0f00).expect("both pages mapped");
        assert_eq!(s.u32(0xfe), 0x1122_3344, "across the page's end");
        assert_eq!(s.u32(0xf00), 0x5566_7788, "in the next page");
        assert_eq!(s.u32(SPAN - 4), m.u32(0x0010_0f00 + SPAN - 4));
        // The last mapped page (the next one is not), an unmapped page, address 0.
        assert!(m.span(0x0010_2000).is_none());
        assert!(m.span(0x0020_0000).is_none());
        assert!(m.span(0).is_none());
    }

    /// A page the touch census tracks (its accesses counted on the slow path) gives no span, so a
    /// read-ahead never reads it and the census counts only the walk's own reads; the page before it
    /// gives none either (its next page is the tracked one).
    #[test]
    fn span_gives_none_on_a_page_the_touch_census_tracks() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x4000);
        m.enable_touch(TouchSpec::default());
        assert!(m.span(0x0010_1000).is_some(), "plainly mapped");
        m.touch_tag_range(0x0010_2000, 0x40, 0, 0);
        assert!(m.span(0x0010_2000).is_none(), "the tracked page");
        assert!(m.span(0x0010_1000).is_none(), "the page before it");
        assert!(m.span(0x0010_0000).is_some(), "two pages before");
    }

    #[test]
    #[should_panic(expected = "span read past its end")]
    fn span_refuses_a_read_past_its_end() {
        let mut m = Mem::new();
        m.map(0x0010_0000, 0x3000);
        let s = m.span(0x0010_0000).expect("mapped");
        let off = std::hint::black_box(SPAN - 3);
        s.u32(off);
    }

    /// The extenders' code addresses and the built-ins' data lie in the platform's area, above
    /// the platform's own code and module addresses, so no heap block can be one of them and no
    /// reservation at a chosen address lands there (ADR-0016).
    #[test]
    fn the_extender_ranges_lie_in_the_platform_area() {
        for code in [
            crate::units::platform::loader::PROC_CODE,
            crate::units::platform::loader::KERNEL32_MODULE,
        ] {
            assert!(PLATFORM_AREA.contains(&code), "{code:08x}");
            assert!(code < EXTENDER_CODE.start, "{code:08x}");
        }
        assert!(PLATFORM_AREA.contains(&EXTENDER_CODE.start));
        assert!(PLATFORM_AREA.contains(&(BUILTIN_DATA.end - 1)));
    }

    /// A word written just past a guarded block is found when the block is freed, with the
    /// functions that allocated and freed it; writes inside it are not.
    #[test]
    fn the_block_check_finds_a_write_past_the_end_at_free() {
        let mut m = Mem::new();
        m.enable_block_check(false, false);
        m.set_check_fn(0x0055_3bb0);
        let a = m.alloc(0x20);
        assert_eq!(m.block_size(a), Some(0x20));
        m.set_u32(a + 0x1c, 7);
        m.free(a);
        assert!(m.take_block_reports().is_empty());
        let b = m.alloc(0x20);
        m.set_u32(b + 0x20, 0);
        m.set_check_fn(0x0040_1000);
        m.free(b);
        let r = m.take_block_reports();
        assert_eq!(r.len(), 1, "{r:?}");
        assert!(r[0].contains("+0x20..+0x24 changed"), "{}", r[0]);
        assert!(r[0].contains("allocated while 00553bb0 ran"), "{}", r[0]);
        assert!(r[0].contains("while 00401000 ran"), "{}", r[0]);
    }

    /// With `store`, the store into the guard is reported at once, naming the writer; the
    /// slack between the size asked and the 8-byte rounding is guarded too.
    #[test]
    fn the_block_check_names_the_writer_with_store() {
        let mut m = Mem::new();
        m.enable_block_check(true, false);
        let a = m.alloc(0x1c);
        m.set_check_fn(0x004e_75d0);
        m.set_u32(a + 0x18, 1);
        assert!(m.take_block_reports().is_empty());
        m.set_u32(a + 0x1c, 2);
        let r = m.take_block_reports();
        assert_eq!(r.len(), 1, "{r:?}");
        assert!(r[0].starts_with("004e75d0 wrote 4 byte(s)"), "{}", r[0]);
        assert!(r[0].contains("+0x1c into block"), "{}", r[0]);
        // A write well outside any block is not a finding.
        let c = m.alloc(0x100);
        m.write(c, &[1; 0x100]);
        assert!(m.take_block_reports().is_empty());
    }

    /// With the check on, `stop` panics at the finding.
    #[test]
    #[should_panic(expected = "NV_BLOCK_CHECK")]
    fn the_block_check_stops_when_asked() {
        let mut m = Mem::new();
        m.enable_block_check(true, true);
        let a = m.alloc(8);
        m.set_u8(a + 8, 1);
    }

    /// With the freed check, a store that runs past a live block's end and on into a freed
    /// neighbour is named for the live block's own guard, which it reaches first.
    #[test]
    fn an_overrun_into_a_freed_neighbour_names_the_overrun_block() {
        let mut m = Mem::new();
        m.enable_freed_check(false);
        let live = m.alloc(0x20);
        let neighbour = m.alloc(0x20);
        assert_eq!(neighbour, live + 0x20 + GUARD);
        m.free(neighbour);
        m.write(live, &[1; 0x34]);
        let reports = m.take_block_reports();
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(
            reports[0].contains(&format!("+0x20 into block {live:08x}"))
                && reports[0].contains("past its end"),
            "{}",
            reports[0]
        );
    }

    /// The write watch records changing stores, frees and re-allocation of a watched range
    /// and nothing outside it; a frees-only range sees only its free.
    #[test]
    fn watch_records_changes_frees_and_reuse() {
        let mut m = Mem::new();
        let a = m.alloc(0x18);
        let b = m.alloc(0x10);
        assert!(!m.has_watch_hits());
        m.watch(a, 0x14, false);
        m.watch(b, 0x10, true);
        m.set_u32(a + 4, 0x1234);
        m.set_u32(a + 4, 0x1234); // unchanged: no event
        m.set_u32(a + 0x14, 9); // past the range
        m.set_u32(b, 7); // frees only
        let hits = m.take_watch_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(
            (
                hits[0].start,
                hits[0].addr,
                hits[0].len,
                hits[0].old,
                hits[0].new,
                hits[0].kind
            ),
            (a, a + 4, 4, 0, 0x1234, WatchKind::Write)
        );
        m.write(a, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(m.take_watch_hits()[0].new, 0x0807_0605_0403_0201);
        m.free(b);
        m.free(a);
        let kinds: Vec<(u32, WatchKind)> = m
            .take_watch_hits()
            .iter()
            .map(|h| (h.start, h.kind))
            .collect();
        assert_eq!(kinds, vec![(b, WatchKind::Free), (a, WatchKind::Free)]);
        assert_eq!(m.alloc(0x18), a);
        let hits = m.take_watch_hits();
        assert_eq!(
            (hits[0].kind, hits[0].old),
            (WatchKind::Alloc, 0x0807_0605_0403_0201)
        );
        m.unwatch(a);
        m.unwatch(b);
        m.set_u32(a, 5);
        assert!(!m.has_watch_hits());
    }

    #[test]
    fn unmapped_reads_fault() {
        let m = Mem::new();
        let mut b = [0; 4];
        assert_eq!(m.try_read(0x0118_3000, &mut b), Err(Fault(0x0118_3000)));
    }

    #[test]
    fn values_cross_pages() {
        let mut m = Mem::new();
        m.map(0x1000, 0x2000);
        m.set_u32(0x1ffe, 0xdead_beef);
        assert_eq!(m.u32(0x1ffe), 0xdead_beef);
        m.set_f64(0x1ffc, 1.25);
        assert_eq!(m.f64(0x1ffc), 1.25);
    }

    /// The fixed-size accessors read and write every width at every offset of a page, and
    /// across the page's end into the next mapped page, as bytes would.
    #[test]
    fn scalar_accessors_match_byte_reads_at_every_offset() {
        let mut m = Mem::new();
        m.map(0x1000, 0x2000);
        for (i, a) in (0x1ff0..0x2010u32).enumerate() {
            m.set_u8(a, i as u8 ^ 0x5a);
        }
        for a in 0x1ff0..0x2008u32 {
            let b = m.bytes(a, 8);
            assert_eq!(m.u8(a), b[0]);
            assert_eq!(m.u16(a), u16::from_le_bytes(b[..2].try_into().unwrap()));
            assert_eq!(m.u32(a), u32::from_le_bytes(b[..4].try_into().unwrap()));
            assert_eq!(m.u64(a), u64::from_le_bytes(b.try_into().unwrap()));
        }
        for a in 0x1ff8..0x2001u32 {
            m.set_u64(a, 0x0102_0304_0506_0708);
            assert_eq!(m.bytes(a, 8), [8, 7, 6, 5, 4, 3, 2, 1]);
            m.set_u16(a, 0xa1b2);
            assert_eq!(m.bytes(a, 2), [0xb2, 0xa1]);
        }
    }

    /// A read of an unmapped page faults with the address, from the fast path and from a
    /// read that crosses into the unmapped page (with the first unmapped byte's address).
    #[test]
    #[should_panic(expected = "read of unmapped memory at 00005000")]
    fn unmapped_scalar_reads_name_the_address() {
        Mem::new().u32(0x5000);
    }

    #[test]
    #[should_panic(expected = "read of unmapped memory at 00002000")]
    fn reads_into_an_unmapped_page_name_its_first_byte() {
        let mut m = Mem::new();
        m.map(0x1000, 0x1000);
        m.u32(0x1ffe);
    }

    /// A write that crosses into an unmapped page writes the mapped part, then faults there.
    #[test]
    fn writes_into_an_unmapped_page_fault_after_the_mapped_part() {
        let mut m = Mem::new();
        m.map(0x1000, 0x1000);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.set_u32(0x1ffe, 0xaabb_ccdd)
        }));
        assert!(r.is_err());
        assert_eq!(m.bytes(0x1ffe, 2), [0xdd, 0xcc]);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let m = Mem::new();
            m.set_u8(0x7000, 1)
        }));
        let why = r.unwrap_err();
        assert_eq!(
            why.downcast_ref::<String>().map(String::as_str),
            Some("write to unmapped memory at 00007000")
        );
    }

    /// `zero` clears a range across pages.
    #[test]
    fn zero_clears_across_pages() {
        let mut m = Mem::new();
        m.map(0x1000, 0x2000);
        m.write(0x1ff0, &[0xff; 0x20]);
        m.zero(0x1ff4, 0x18);
        let b = m.bytes(0x1ff0, 0x20);
        assert_eq!(&b[..4], &[0xff; 4]);
        assert!(b[4..0x1c].iter().all(|&x| x == 0));
        assert_eq!(&b[0x1c..], &[0xff; 4]);
    }

    /// A freed block comes back zeroed for the next request of its pool. (It was a 16-byte
    /// request taking the freed 12-byte block; the exe's pools keep those apart:
    /// `freed_blocks_come_back_only_to_their_exe_pool`.)
    #[test]
    fn heap_reuses_freed_blocks() {
        let mut m = Mem::new();
        let a = m.alloc(12);
        let b = m.alloc(12);
        assert_eq!(b, a + 16);
        m.set_u32(a, 7);
        m.free(a);
        let c = m.alloc(10);
        assert_eq!(c, a);
        assert_eq!(m.u32(c), 0, "reused blocks are zeroed");
        m.free(0);
    }

    #[test]
    fn strings() {
        let mut m = Mem::new();
        let a = m.alloc(16);
        m.set_cstr(a, b"Goodsprings");
        assert_eq!(m.cstr(a), b"Goodsprings");
    }

    /// Freeing 0 does nothing: no block, no change to the heap.
    #[test]
    fn freeing_null_does_nothing() {
        let mut m = Mem::new();
        let a = m.alloc(0x40);
        m.free(0);
        assert_eq!(m.live.len(), 1);
        assert_eq!(m.heap.top(), a + 0x40);
        m.check_heap();
    }

    /// Several freed blocks of one size come back newest first, as before the bins, for sizes
    /// the quick stacks hold and bigger ones (the bins) alike.
    #[test]
    fn same_size_blocks_come_back_newest_first() {
        for size in [0x18, 0x1f8, 0x1000, 0x2000] {
            let mut m = Mem::new();
            let blocks: Vec<u32> = (0..5).map(|_| m.alloc(size)).collect();
            m.free(blocks[1]);
            m.free(blocks[3]);
            assert_eq!(m.alloc(size), blocks[3]);
            assert_eq!(m.alloc(size), blocks[1]);
            assert_eq!(m.alloc(size), blocks[4] + size);
            m.check_heap();
        }
    }

    /// The exe's pools (MemoryManager::SpecifyPools 00866770): a freed block comes back only for
    /// a request of its own pool (12 is not 16, 28 is not 32), newest first. Before, a request of
    /// 16 bytes took a freed 12-byte block: the inventory entry a 16-byte interface object took
    /// in the weapon-mod crash, which the exe's Pool 12 and Pool 16 can't do.
    #[test]
    fn freed_blocks_come_back_only_to_their_exe_pool() {
        let mut m = Mem::new();
        for (freed, other) in [(0xc, 0x10), (0x20, 0x1c), (0x10, 0xc)] {
            let a = m.alloc(freed);
            let _fence = m.alloc(0x40);
            m.free(a);
            assert_ne!(m.alloc(other), a, "{freed:#x} reused by {other:#x}");
            assert_eq!(m.alloc(freed), a);
        }
        m.check_heap();
    }

    /// Every pair of the exe's pools whose blocks the heap holds at the same 8-rounded size (12
    /// and 16, 20 and 24, .., 100 and 104, 596's 600 and none): a freed block of one never serves
    /// the other, both ways, with the block check's guard too; a request of the same pool takes
    /// it back.
    #[test]
    fn pools_that_share_a_rounded_size_stay_apart() {
        let pairs = [
            (12, 16),
            (20, 24),
            (28, 32),
            (36, 40),
            (44, 48),
            (52, 56),
            (76, 80),
            (92, 96),
            (100, 104),
        ];
        for check in [false, true] {
            let mut m = Mem::new();
            if check {
                m.enable_block_check(false, true);
            }
            for (odd, even) in pairs {
                assert_eq!(block_bytes(odd), block_bytes(even));
                for (freed, other) in [(odd, even), (even, odd)] {
                    let a = m.alloc(freed);
                    let _fence = m.alloc(8);
                    m.free(a);
                    let b = m.alloc(other);
                    assert_ne!(b, a, "{freed} reused by {other} (check {check})");
                    assert_eq!(m.alloc(freed), a, "{freed} (check {check})");
                    m.free(b);
                    assert_eq!(m.alloc(other), b);
                }
            }
            m.check_heap();
        }
    }

    /// The pool each request goes to, at every boundary of `MemoryManager::Allocate` (00aa3e40,
    /// its size rounded up to 4, at least 8, then the pool of exactly that size) and its fallback
    /// 00aa4960 (below 300 the pool of the size rounded up to 16; below 0x200 that or the one of
    /// it rounded up to 32; below 0x240 the 576-byte pool; none from there, but the 596-byte
    /// pool's exact size); the block the heap holds is that pool's size rounded up to 8.
    #[test]
    fn requests_go_to_the_exe_pool_for_their_size() {
        for (asked, pool) in [
            (0, 8),
            (1, 8),
            (8, 8),
            (9, 12),
            (12, 12),
            (13, 16),
            (0x3d, 64),
            // 68 has no pool: 80, its size rounded up to 16.
            (0x41, 80),
            (0x44, 80),
            (0x4c, 76),
            (0x51, 96),
            (0x59, 92),
            // 132: no pool of 132 or 144, so the general heap (rounded to 8).
            (0x84, 136),
            (0xed, 240),
            (0xf4, 256),
            (0x101, 272),
            (0x120, 288),
            // From 300 on 00aa4960 tries the size rounded up to 32 as well.
            (0x12c, 304),
            (0x154, 344),
            (0x190, 400),
            (0x1a0, 416),
            (0x1c8, 480),
            (0x1e4, 488),
            (0x1fc, 508),
            (0x1fd, 576),
            (0x23c, 576),
            (0x240, 576),
            (0x241, 0x248),
            (0x254, 596),
            (0x3fc, 0x400),
            (0x1000, 0x1000),
        ] {
            assert_eq!(heap::pool_size(asked), pool, "{asked:#x}");
            assert_eq!(block_bytes(asked), heap::class_bytes(pool), "{asked:#x}");
        }
        // Requests of one pool share its blocks: a freed 0x41-byte block (Pool 80) serves an
        // 80-byte request, and a freed 0x204-byte one (Pool 576) a 0x240-byte one.
        let mut m = Mem::new();
        for (freed, same) in [(0x41, 0x50), (0x204, 0x240)] {
            let a = m.alloc(freed);
            assert_eq!(m.block_size(a), Some(block_bytes(same)));
            let _fence = m.alloc(8);
            m.free(a);
            assert_eq!(m.alloc(same), a);
        }
        m.check_heap();
    }

    /// A big freed block serves smaller requests from its start, zero-filled, and the rest of it
    /// serves the next.
    #[test]
    fn a_big_freed_block_serves_smaller_requests() {
        let mut m = Mem::new();
        let big = m.alloc(4 << 20);
        let after = m.alloc(0x40);
        m.write(big, &[0xab; 0x100]);
        m.free(big);
        let a = m.alloc(1 << 20);
        assert_eq!(a, big);
        assert_eq!(m.bytes(a, 0x100), vec![0; 0x100]);
        assert_eq!(m.alloc(0x300), big + (1 << 20));
        assert_eq!(m.alloc((3 << 20) - 0x300), big + (1 << 20) + 0x300);
        assert_eq!(m.heap_top(), after + 0x40);
        m.check_heap();
    }

    /// Freed blocks at the top lower the heap's next fresh address (merging on the way down);
    /// `heap_top` keeps the highest it reached.
    #[test]
    fn freed_blocks_at_the_top_lower_it() {
        let mut m = Mem::new();
        // Bigger than the quick stacks take, so a freed block goes straight to the bins.
        let a = m.alloc(0x2000);
        let b = m.alloc(0x2000);
        let c = m.alloc(0x2000);
        let peak = m.heap_top();
        m.free(a);
        m.free(c);
        assert_eq!(m.heap.top(), c);
        m.free(b);
        assert_eq!(m.heap.top(), HEAP_BASE);
        assert_eq!(m.heap_top(), peak);
        m.check_heap();
        assert_eq!(m.alloc(0x1000), a);
    }

    /// Blocks leaving the freed-block check's quarantine merge with free neighbours in the bins,
    /// even small ones.
    #[test]
    fn blocks_leaving_the_quarantine_merge() {
        let mut m = Mem::new();
        m.enable_freed_check(false);
        m.check.as_deref_mut().unwrap().quarantine_limit = 0x90;
        let blocks: Vec<u32> = (0..3).map(|_| m.alloc(0x40)).collect();
        let keep = m.alloc(8);
        assert_eq!(blocks[1], blocks[0] + 0x40 + GUARD);
        m.free(blocks[0]);
        assert_eq!(m.heap.free_blocks(), 0, "held back");
        m.free(blocks[1]);
        assert_eq!(m.heap.free_block_at(blocks[0]), Some((blocks[0], 0x50)));
        m.free(blocks[2]);
        assert_eq!(m.heap.free_block_at(blocks[0]), Some((blocks[0], 0xa0)));
        assert_eq!(m.heap.quick_blocks(), 0);
        m.check_heap();
        assert_eq!(m.alloc(0x90), blocks[0]);
        m.free(keep);
        m.check_heap();
        assert!(m.take_block_reports().is_empty());
    }

    /// A full heap stops with its state: live and free bytes, the largest free block, the sizes
    /// holding the most.
    #[test]
    fn heap_exhausted_reports_the_heap() {
        let mut m = Mem::new();
        let _a = m.alloc(0x100);
        let b = m.alloc(1 << 20);
        let _c = m.alloc(0x100);
        m.free(b);
        // The rest of the heap as one block per range, taken without mapping its pages.
        m.fill_heap();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(2 << 20)));
        let why = r.unwrap_err();
        let text = why.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            text.starts_with("heap exhausted allocating 2097152 bytes (live 4 blocks "),
            "{text}"
        );
        assert!(
            text.contains("free 1MB in 1 blocks, the largest 1048576 bytes"),
            "{text}"
        );
        let high = HEAP_END - HEAP_HIGH_BASE;
        assert!(text.contains(&format!("most live 1x{high}=")), "{text}");
        assert!(text.contains("2x256=0MB"), "{text}");
        assert!(
            text.contains("quick stacks 0KB in 0 blocks (moved to the bins first)"),
            "{text}"
        );
        assert!(text.contains("most free 1x1048576=1MB)"), "{text}");
    }

    /// The stop names what waited in the quick stacks when the request came: the request moved
    /// it all to the bins before giving up, so the stacks are empty by the time of the report.
    /// Here 64 freed 0x40-byte blocks, each with a live block after it, cannot make 0x100 bytes.
    #[test]
    fn heap_exhausted_names_what_waited_in_the_quick_stacks() {
        let mut m = Mem::new();
        let blocks: Vec<u32> = (0..64)
            .map(|_| {
                let a = m.alloc(0x40);
                m.alloc(8);
                a
            })
            .collect();
        m.fill_heap();
        for &a in &blocks {
            m.free(a);
        }
        assert_eq!((m.heap.quick_blocks(), m.heap.quick_bytes()), (64, 0x1000));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.alloc(0x100)));
        let text = panic_text(r);
        assert!(
            text.contains(
                "free 0MB in 64 blocks, the largest 64 bytes, quick stacks 4KB in 64 blocks"
            ),
            "{text}"
        );
        assert_eq!(m.heap.quick_blocks(), 0);
    }

    /// A nearly full, fragmented heap serves a request from a free block that fits even when
    /// eight newer, smaller blocks of the same bin sit in front of it (0x2000, 0x2080 and 0x20f8
    /// share a bin).
    #[test]
    fn a_full_heap_serves_a_request_from_deep_in_its_bin() {
        let mut m = Mem::new();
        let fitting = m.alloc(0x20f8);
        m.alloc(8);
        let smaller: Vec<u32> = (0..8)
            .map(|_| {
                let a = m.alloc(0x2000);
                m.alloc(8);
                a
            })
            .collect();
        m.fill_heap();
        m.free(fitting);
        for a in smaller {
            m.free(a);
        }
        m.check_heap();
        assert_eq!(m.alloc(0x2080), fitting);
        assert_eq!(
            m.heap.free_block_at(fitting + 0x2080),
            Some((fitting + 0x2080, 0x78))
        );
        m.check_heap();
    }

    /// Once the lower range is used up, the heap goes on in the upper range, from 0x80000000: a
    /// block there reads and writes like any other (across its pages too) and frees; the lower
    /// range's free blocks still serve first; when the upper range empties, the top goes back
    /// to the lower range.
    #[test]
    fn the_heap_goes_on_above_2_gb_once_the_lower_range_is_used() {
        let mut m = Mem::new();
        let low = m.alloc(0x100);
        assert!(low < HEAP_LOW_END);
        let (filler, _) = m.fill_lower_range().unwrap();
        let a = m.alloc(0x3000);
        assert_eq!(a, HEAP_HIGH_BASE);
        assert!(m.bytes(a, 0x3000).iter().all(|&b| b == 0));
        m.set_u32(a, 0x1122_3344);
        m.set_u64(a + 0xffc, 0x5566_7788_99aa_bbcc);
        m.set_u32(a + 0x2ffc, 0xdead_beef);
        assert_eq!(m.u32(a), 0x1122_3344);
        assert_eq!(m.u64(a + 0xffc), 0x5566_7788_99aa_bbcc);
        assert_eq!(m.u32(a + 0x1000), 0x5566_7788);
        assert_eq!(m.u32(a + 0x2ffc), 0xdead_beef);
        assert_eq!(m.block_size(a), Some(0x3000));
        let b = m.alloc(0x2000);
        assert_eq!(b, a + 0x3000);
        assert_eq!(m.heap_top(), b + 0x2000);
        m.check_heap();
        // A freed block of the lower range serves the next request it fits.
        m.free(low);
        assert_eq!(m.alloc(0x100), low);
        // A freed block up there is reused, zero-filled, and counts as available again.
        let room = m.heap_available();
        m.free(a);
        assert_eq!(m.heap_available(), room + 0x3000);
        assert_eq!(m.alloc(0x3000), a);
        assert_eq!(m.u32(a), 0, "zero-filled");
        assert_eq!(m.heap_available(), room);
        // Freeing the upper blocks merges them and brings the top back to the lower range.
        m.free(a);
        assert_eq!(m.heap.free_block_at(a), Some((a, 0x3000)));
        m.free(b);
        assert_eq!(m.heap.top(), HEAP_LOW_END);
        assert_eq!(m.heap.free_blocks(), 0);
        assert_eq!(m.heap_top(), b + 0x2000, "the peak stays");
        m.check_heap();
        m.free(filler);
        assert_eq!(m.heap.top(), filler);
        m.check_heap();
        assert_eq!(m.alloc(0x3000), filler);
    }

    /// The rest of the lower range above the top, when it is too small for a request, becomes
    /// a free block that later requests take; a block never spans the platform's addresses.
    #[test]
    fn the_lower_range_rest_stays_usable_after_the_move_up() {
        let mut m = Mem::new();
        let (filler, size) = m.fill_lower_range().unwrap();
        m.free(filler);
        assert_eq!(m.heap.top(), HEAP_BASE);
        // Leave 0x2000 bytes at the end of the lower range.
        let big = m.heap.take(size - 0x2000).unwrap();
        m.live.insert(big, size - 0x2000);
        let a = m.alloc(0x3000);
        assert_eq!(a, HEAP_HIGH_BASE);
        assert_eq!(
            m.heap.free_block_at(HEAP_LOW_END - 0x2000),
            Some((HEAP_LOW_END - 0x2000, 0x2000))
        );
        let b = m.alloc(0x1800);
        assert_eq!(b, HEAP_LOW_END - 0x2000);
        m.set_u32(b + 0x17fc, 0x0bad_f00d);
        assert_eq!(m.u32(b + 0x17fc), 0x0bad_f00d);
        assert!(
            !m.is_mapped(HEAP_LOW_END),
            "nothing of the heap is in the platform's area"
        );
        m.check_heap();
        // Too big for the upper range: the heap is exhausted, not wrapped.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.alloc(HEAP_END - HEAP_HIGH_BASE)
        }));
        assert!(panic_text(r).starts_with("heap exhausted"));
    }

    /// The freed-block check's words lie above the heap's upper range, so a pointer read from a
    /// freed block there still faults and names the block.
    #[test]
    fn freed_words_lie_above_the_heap() {
        for a in [HEAP_BASE, HEAP_LOW_END - 8, HEAP_HIGH_BASE, HEAP_END - 8] {
            let w = freed_word(a);
            assert!((HEAP_END..0xff00_0000).contains(&w), "{a:08x}: {w:08x}");
        }
        assert!(PLATFORM_AREA.contains(&HEAP_LOW_END) && !PLATFORM_AREA.contains(&HEAP_HIGH_BASE));
        let mut m = Mem::new();
        m.enable_freed_check(false);
        m.fill_lower_range();
        let a = m.alloc(0x40);
        assert!(a >= HEAP_HIGH_BASE);
        m.free(a);
        assert_eq!(m.u32(a + 4), freed_word(a));
        let named = m.freed_block_of(freed_word(a) + 4).unwrap();
        assert!(named.contains(&format!("freed block {a:08x}")), "{named}");
        assert!(!m.is_mapped(freed_word(a)));
    }

    /// A small pseudo-random generator (xorshift64) for the tests below.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 32) as u32
        }
        fn below(&mut self, n: u32) -> u32 {
            self.next() % n
        }
    }

    /// Random allocations and frees of mixed sizes, checked against a shadow list of the live
    /// blocks: every block is 8-byte aligned, inside `[HEAP_BASE, top)`, disjoint from every
    /// other live block and zero-filled when handed out, and keeps what was written into it;
    /// the heap's own bookkeeping is checked as it goes. With `freed_check`, the freed-block
    /// check holds blocks back and lets them go into the bins.
    fn stress(freed_check: bool, seed: u64) {
        let mut m = Mem::new();
        if freed_check {
            m.enable_freed_check(false);
            m.check.as_deref_mut().unwrap().quarantine_limit = 0x4_0000;
        }
        let big = if freed_check { 0x1_0000 } else { 0x10_0000 };
        let mut rng = Rng(seed);
        let mut shadow: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
        let mut order: Vec<u32> = Vec::new();
        for step in 0..20_000u32 {
            let grow = order.len() < 50 || (order.len() < 3000 && rng.below(100) < 55);
            if grow {
                let asked = match rng.below(100) {
                    0..=4 => 0,
                    5..=74 => rng.below(300),
                    75..=97 => 300 + rng.below(6000),
                    _ => 0x1_0000 + rng.below(big),
                };
                let a = m.alloc(asked);
                let size = *m.live.get(&a).expect("a live block") & !ODD_POOL;
                assert_eq!(a % 8, 0);
                assert!(
                    a >= HEAP_BASE && a + size <= m.heap.top(),
                    "{a:08x}+{size:x}"
                );
                if let Some((&p, &(ps, _))) = shadow.range(..a).next_back() {
                    assert!(p + ps <= a, "{a:08x} overlaps {p:08x}+{ps:x}");
                }
                if let Some((&n, _)) = shadow.range(a..).next() {
                    assert!(a + size <= n, "{a:08x}+{size:x} overlaps {n:08x}");
                }
                assert!(m.bytes(a, asked.min(64)).iter().all(|&x| x == 0));
                let words = asked / 4;
                if words > 0 {
                    m.set_u32(a, step);
                    m.set_u32(a + (words - 1) * 4, step);
                }
                shadow.insert(a, (size, words));
                order.push(a);
            } else {
                let a = order.swap_remove(rng.below(order.len() as u32) as usize);
                let (_, words) = shadow.remove(&a).unwrap();
                if words > 0 {
                    let tag = m.u32(a);
                    assert_eq!(
                        m.u32(a + (words - 1) * 4),
                        tag,
                        "block {a:08x} was overwritten"
                    );
                }
                m.free(a);
            }
            if step % 1000 == 0 {
                m.check_heap();
            }
        }
        m.check_heap();
        for a in order {
            m.free(a);
        }
        m.check_heap();
        assert!(m.take_block_reports().is_empty());
    }

    #[test]
    fn random_allocs_and_frees_never_overlap() {
        stress(false, 0x2545_f491_4f6c_dd1d);
    }

    #[test]
    fn random_allocs_and_frees_never_overlap_with_the_freed_check() {
        stress(true, 0x9e37_79b9_7f4a_7c15);
    }

    /// The allocator before the bins, kept for the comparisons below: fresh blocks from a bump
    /// pointer, and a freed block reused only by a later request of exactly its size, newest
    /// first (indexed by size / 8 up to 4096 bytes, a map above).
    struct OldHeap {
        brk: u32,
        small_free: Vec<Vec<u32>>,
        free: crate::engine::AddrMap<u32, Vec<u32>>,
    }

    impl OldHeap {
        fn new() -> Self {
            OldHeap {
                brk: HEAP_BASE,
                small_free: vec![Vec::new(); 4096 / 8 + 1],
                free: Default::default(),
            }
        }
        #[inline]
        fn list(&mut self, size: u32) -> &mut Vec<u32> {
            if size <= 4096 {
                &mut self.small_free[(size / 8) as usize]
            } else {
                self.free.entry(size).or_default()
            }
        }
        #[inline]
        fn take(&mut self, size: u32) -> u32 {
            if let Some(a) = self.list(size).pop() {
                return a;
            }
            let a = self.brk;
            assert!(
                (a as u64 + size as u64) <= HEAP_END as u64,
                "old heap exhausted"
            );
            self.brk += size;
            a
        }
    }

    /// One step of a replayed pattern: allocate object `id` with `size` bytes, or free it.
    enum Op {
        Alloc(usize, u32),
        Free(usize),
    }

    /// Cells loaded and unloaded as the open world does: each round allocates a cell of 300
    /// objects of varied sizes (70% up to 256 bytes, 25% 1-16 KB, 5% 16-256 KB, any multiple of
    /// 8), unloads the oldest when more than four are loaded, and replaces 200 random objects of
    /// the loaded cells. Answers the steps, each object's size, the most bytes live at once and
    /// the step where the second half of the rounds starts.
    fn cell_churn(rounds: usize) -> (Vec<Op>, Vec<u32>, u64, usize) {
        fn size(rng: &mut Rng) -> u32 {
            match rng.below(100) {
                0..=69 => 8 + rng.below(32) * 8,
                70..=94 => 1024 + rng.below(1920) * 8,
                _ => 16384 + rng.below(30720) * 8,
            }
        }
        let mut rng = Rng(0x0123_4567_89ab_cdef);
        let mut ops = Vec::new();
        let mut sizes: Vec<u32> = Vec::new();
        let mut cells: std::collections::VecDeque<Vec<usize>> = Default::default();
        let (mut live, mut most) = (0u64, 0u64);
        let mut half = 0;
        for round in 0..rounds {
            if round == rounds / 2 {
                half = ops.len();
            }
            let mut cell = Vec::new();
            for _ in 0..300 {
                let s = size(&mut rng);
                ops.push(Op::Alloc(sizes.len(), s));
                cell.push(sizes.len());
                sizes.push(s);
                live += u64::from(s);
                most = most.max(live);
            }
            cells.push_back(cell);
            if cells.len() > 4 {
                for id in cells.pop_front().unwrap() {
                    ops.push(Op::Free(id));
                    live -= u64::from(sizes[id]);
                }
            }
            for _ in 0..200 {
                let c = rng.below(cells.len() as u32) as usize;
                let k = rng.below(cells[c].len() as u32) as usize;
                let old = cells[c][k];
                ops.push(Op::Free(old));
                live -= u64::from(sizes[old]);
                let s = size(&mut rng);
                ops.push(Op::Alloc(sizes.len(), s));
                cells[c][k] = sizes.len();
                sizes.push(s);
                live += u64::from(s);
                most = most.max(live);
            }
        }
        (ops, sizes, most, half)
    }

    /// The fragmentation the open world showed ("heap exhausted" with 901 MB on the free lists):
    /// with sizes that seldom repeat exactly, the old allocator's top keeps climbing with every
    /// cell loaded, while the heap's stays within a small multiple of the bytes live at once and
    /// stops climbing.
    #[test]
    fn churn_of_varied_sizes_keeps_the_heap_bounded() {
        let (ops, sizes, most, half) = cell_churn(60);
        let mut m = Mem::new();
        let mut addrs = vec![0u32; sizes.len()];
        let mut at_half = 0;
        for (i, op) in ops.iter().enumerate() {
            if i == half {
                at_half = m.heap_top() - HEAP_BASE;
            }
            match *op {
                Op::Alloc(id, s) => addrs[id] = m.alloc(s),
                Op::Free(id) => m.free(addrs[id]),
            }
        }
        m.check_heap();
        let new = m.heap_top() - HEAP_BASE;
        let mut old = OldHeap::new();
        let mut old_half = 0;
        for (i, op) in ops.iter().enumerate() {
            if i == half {
                old_half = old.brk - HEAP_BASE;
            }
            match *op {
                Op::Alloc(id, s) => addrs[id] = old.take(s),
                Op::Free(id) => old.list(sizes[id]).push(addrs[id]),
            }
        }
        let old_top = old.brk - HEAP_BASE;
        let mb = |b: u32| f64::from(b) / f64::from(1 << 20);
        eprintln!(
            "most live {:.1} MB; heap top {:.1} MB (half way {:.1}); old allocator {:.1} MB (half \
             way {:.1})",
            most as f64 / f64::from(1 << 20),
            mb(new),
            mb(at_half),
            mb(old_top),
            mb(old_half)
        );
        assert!(
            u64::from(new) <= most * 3 / 2 + heap::QUICK_BYTES,
            "the heap reached {new:#x} bytes for {most:#x} live"
        );
        // Both tops hold whatever waits in the quick stacks, so the climb is measured without
        // an allowance for them.
        assert!(
            u64::from(new) <= u64::from(at_half) * 5 / 4,
            "the heap kept climbing: {at_half:#x} half way, {new:#x} at the end"
        );
        // The pattern is one the old allocator could not hold: it climbs without bound.
        assert!(u64::from(old_top) > most * 5, "{old_top:#x}");
        assert!(old_top > old_half * 3 / 2, "{old_half:#x} -> {old_top:#x}");
    }

    /// What the speed comparison runs on.
    trait Allocator {
        fn alloc(&mut self, size: u32) -> u32;
        fn free(&mut self, addr: u32);
        fn top(&self) -> u32;
    }

    impl Allocator for Mem {
        #[inline]
        fn alloc(&mut self, size: u32) -> u32 {
            Mem::alloc(self, size)
        }
        #[inline]
        fn free(&mut self, addr: u32) {
            Mem::free(self, addr)
        }
        fn top(&self) -> u32 {
            self.heap_top()
        }
    }

    /// [`Mem::alloc`] and [`Mem::free`] as they were with the old allocator (the same steps
    /// around it: rounding, mapping, the watch test, zero-fill, the live map), on a `Mem` used
    /// for its pages.
    struct OldMem {
        mem: Mem,
        heap: OldHeap,
        live: crate::engine::AddrMap<u32, u32>,
    }

    impl Allocator for OldMem {
        #[inline]
        fn alloc(&mut self, size: u32) -> u32 {
            let guard = if self.mem.check.is_some() { GUARD } else { 0 };
            let size = size.max(1).div_ceil(8) * 8 + guard;
            let addr = self.heap.take(size);
            self.mem.map(addr, size);
            if self.mem.watched_page(addr, size) {
                self.mem.watch_note(addr, size, None, WatchKind::Alloc);
            }
            self.mem.zero_raw(addr, size);
            self.live.insert(addr, size);
            addr
        }
        #[inline]
        fn free(&mut self, addr: u32) {
            if addr == 0 {
                return;
            }
            let size = self.live.remove(&addr).expect("live block");
            if self.mem.watched_page(addr, size) {
                self.mem.watch_note(addr, size, None, WatchKind::Free);
            }
            assert!(self.mem.check.is_none());
            self.heap.list(size).push(addr);
        }
        fn top(&self) -> u32 {
            self.heap.brk
        }
    }

    /// `steps` frees of a random one of `slots` live blocks, each followed by an allocation of a
    /// size from `size`, after filling the slots; answers ns per free and allocation.
    fn churn_ns(
        h: &mut impl Allocator,
        slots: usize,
        steps: u32,
        size: fn(&mut Rng) -> u32,
    ) -> f64 {
        let mut rng = Rng(0x5851_f42d_4c95_7f2d);
        let mut live: Vec<u32> = (0..slots).map(|_| h.alloc(size(&mut rng))).collect();
        let t = std::time::Instant::now();
        for _ in 0..steps {
            let i = rng.below(slots as u32) as usize;
            h.free(live[i]);
            live[i] = h.alloc(size(&mut rng));
        }
        let ns = t.elapsed().as_nanos() as f64 / f64::from(steps);
        for a in live {
            h.free(a);
        }
        ns
    }

    /// Not a check: ns per free and allocation of the heap against the allocator before the
    /// bins, the best of three runs each, on small blocks alone, on blocks of 264 bytes to 4 KB
    /// alone (every size, and five sizes) and on a game-like mix (`cargo test --release -p
    /// engine-core --lib heap_speed -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn heap_speed() {
        fn small(rng: &mut Rng) -> u32 {
            8 * (1 + rng.below(32).min(rng.below(32)))
        }
        // Every multiple of 8 from 264 to 4096.
        fn mid(rng: &mut Rng) -> u32 {
            264 + rng.below(480) * 8
        }
        fn five(rng: &mut Rng) -> u32 {
            [264, 512, 1024, 2048, 4096][rng.below(5) as usize]
        }
        // 89% up to 256 bytes, 10% 264 bytes to 4 KB, 1% 1-64 KB (64 sizes of each), 0.005%
        // multi-MB (8454160 is one of the open world's).
        fn game(rng: &mut Rng) -> u32 {
            match rng.below(100_000) {
                0..=88_999 => small(rng),
                89_000..=98_999 => 264 + rng.below(64) * 60,
                99_000..=99_994 => 1024 + rng.below(64) * 1008,
                _ => [1 << 20, (2 << 20) + 16, 4 << 20, 8_454_160][rng.below(4) as usize],
            }
        }
        let mixes: [(&str, fn(&mut Rng) -> u32); 4] = [
            ("small 8-256", small),
            ("mid 264-4096", mid),
            ("five sizes 264-4096", five),
            ("game mix", game),
        ];
        for (name, size) in mixes {
            let (mut old, mut new, mut bins) = (f64::MAX, f64::MAX, f64::MAX);
            let (mut old_top, mut new_top) = (0, 0);
            for _ in 0..3 {
                let mut o = OldMem {
                    mem: Mem::new(),
                    heap: OldHeap::new(),
                    live: Default::default(),
                };
                old = old.min(churn_ns(&mut o, 50_000, 5_000_000, size));
                old_top = o.top() - HEAP_BASE;
                drop(o);
                let mut m = Mem::new();
                new = new.min(churn_ns(&mut m, 50_000, 5_000_000, size));
                new_top = m.top() - HEAP_BASE;
                drop(m);
                let mut m = Mem::new();
                m.heap = heap::Heap::new().without_quick();
                bins = bins.min(churn_ns(&mut m, 50_000, 5_000_000, size));
            }
            eprintln!(
                "heap speed, {name}: old {old:.1} ns, new {new:.1} ns ({:+.0}%), bins alone \
                 {bins:.1} ns ({:+.0}%) per free and allocation; top old {:.1} MB, new {:.1} MB",
                (new / old - 1.0) * 100.0,
                (bins / old - 1.0) * 100.0,
                f64::from(old_top) / f64::from(1 << 20),
                f64::from(new_top) / f64::from(1 << 20)
            );
        }
    }

    /// The text of a caught panic.
    fn panic_text<T>(r: std::thread::Result<T>) -> String {
        let why = r.err().expect("a panic");
        why.downcast_ref::<String>()
            .cloned()
            .or_else(|| why.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    }

    /// Mapping a range again keeps the bytes of its pages already mapped; its new pages read
    /// zero, and the pages around it stay unmapped.
    #[test]
    fn map_keeps_the_bytes_of_pages_already_mapped() {
        let mut m = Mem::new();
        m.map(0x3000, 0x1000);
        m.write(0x3ff0, &[0xab; 0x10]);
        // Pages 0x2000, 0x3000 and 0x4000.
        m.map(0x2800, 0x2000);
        assert!(m.is_mapped(0x2000) && m.is_mapped(0x4fff));
        assert!(!m.is_mapped(0x1fff) && !m.is_mapped(0x5000));
        assert_eq!(m.bytes(0x3ff0, 0x10), [0xab; 0x10]);
        assert_eq!(m.u32(0x3ffc), 0xabab_abab);
        assert!(m.bytes(0x2000, 0x1000).iter().all(|&b| b == 0));
        assert!(m.bytes(0x4000, 0x1000).iter().all(|&b| b == 0));
        assert!(m.bytes(0x3000, 0xff0).iter().all(|&b| b == 0));
    }

    /// Unmapped pages lose their bytes: reads of them fault, and mapped again they read zero;
    /// a range with unmapped pages inside it unmaps as a whole.
    #[test]
    fn unmap_then_map_reads_zero() {
        let mut m = Mem::new();
        m.map(0x1_0000, 0x3000);
        m.write(0x1_0000, &[0x5a; 0x3000]);
        m.unmap(0x1_1000, 0x1000);
        assert!(m.is_mapped(0x1_0fff) && !m.is_mapped(0x1_1000) && m.is_mapped(0x1_2000));
        let mut b = [0; 8];
        assert_eq!(m.try_read(0x1_0ffc, &mut b), Err(Fault(0x1_1000)));
        assert_eq!(m.u32_in_page(0x1_1000), None);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x1_1abc)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00011abc");
        m.map(0x1_1000, 0x1000);
        assert!(m.bytes(0x1_1000, 0x1000).iter().all(|&b| b == 0));
        assert_eq!(m.u32(0x1_0ffc), 0x5a5a_5a5a);
        assert_eq!(m.u32(0x1_2000), 0x5a5a_5a5a);
        m.write(0x1_1000, &[0x77; 0x1000]);
        m.unmap(0x1_0000, 0x8000);
        assert!(!(0x1_0000..0x1_8000u32)
            .step_by(PAGE)
            .any(|a| m.is_mapped(a)));
        m.map(0x1_0000, 0x3000);
        assert!(m.bytes(0x1_0000, 0x3000).iter().all(|&b| b == 0));
    }

    /// A small unmap keeps its pages committed without a host call: they fault like any
    /// unmapped page (on the fast path, the slow path and bulk reads), and mapped again they are
    /// zeroed in place, again without a host call.
    #[test]
    fn small_unmaps_keep_their_pages_and_map_zeroes_them() {
        let mut m = Mem::new();
        m.map(0x10_0000, 0x1_0000);
        assert_eq!(m.host_calls(), 1, "sixteen new pages, one run");
        m.write(0x10_0000, &[0x5a; 0x1_0000]);
        m.unmap(0x10_4000, 0x4000);
        assert_eq!(m.host_calls(), 1, "kept, not handed back");
        assert_eq!(m.kept, 4);
        assert!(m.is_mapped(0x10_3fff) && m.is_mapped(0x10_8000));
        assert!(!m.is_mapped(0x10_4000) && !m.is_mapped(0x10_7fff));
        let mut b = [0; 8];
        assert_eq!(m.try_read(0x10_3ffc, &mut b), Err(Fault(0x10_4000)));
        assert_eq!(m.u32_in_page(0x10_3ffe), None);
        assert_eq!(m.u32_in_page(0x10_4000), None);
        assert_eq!(m.u32(0x10_3ffc), 0x5a5a_5a5a);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x10_3ffe)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00104000");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u64(0x10_5000)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00105000");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.set_u32(0x10_7ffe, 1)));
        assert_eq!(panic_text(r), "write to unmapped memory at 00107ffe");
        // Unmapping kept pages again changes nothing.
        m.unmap(0x10_4000, 0x4000);
        assert_eq!((m.kept, m.host_calls()), (4, 1));
        m.map(0x10_4000, 0x4000);
        assert_eq!(m.host_calls(), 1, "zeroed in place");
        assert_eq!(m.kept, 0);
        assert!(m.bytes(0x10_4000, 0x4000).iter().all(|&b| b == 0));
        assert_eq!(m.u32(0x10_3ffe), 0x5a5a);
        assert_eq!(m.bytes(0x10_8000, 0x8000), vec![0x5a; 0x8000]);
    }

    /// The mapped pages, lowest first, wherever they sit in a run of 64 pages or a stretch of
    /// 4,096: in a run whose first page is unmapped, a run's last page, beside a kept page, a
    /// stretch's last page and a stretch's first page. Asked after each change, and of another
    /// memory in between, it gives the table as it stands.
    #[test]
    fn mapped_pages_lists_every_mapped_page() {
        let mut m = Mem::new();
        let other = Mem::new();
        let pages = [
            0x0104_5000,
            0x0107_f000,
            0x0108_1000,
            0x01ff_f000,
            0x0200_0000,
        ];
        for (i, page) in pages.into_iter().enumerate() {
            m.map(page, 0x1000);
            assert_eq!(m.mapped_pages(), pages[..=i]);
            assert!(other.mapped_pages().is_empty());
        }
        m.map(0x0108_0000, 0x1000);
        assert_eq!(m.mapped_pages().len(), pages.len() + 1);
        m.unmap(0x0108_0000, 0x1000);
        assert_eq!(m.kept, 1);
        assert_eq!(m.mapped_pages(), pages);
    }

    /// One `map` across mapped, kept and unmapped pages keeps the mapped pages' bytes, zeroes
    /// the kept ones in place and commits each run of unmapped ones with one host call.
    #[test]
    fn map_across_mapped_kept_and_unmapped_pages() {
        let mut m = Mem::new();
        // Pages 0x20..0x28: mapped, kept, mapped, unmapped, kept, unmapped, unmapped, mapped.
        m.map(0x2_0000, 0x3000);
        m.map(0x2_4000, 0x1000);
        m.map(0x2_7000, 0x1000);
        m.write(0x2_0000, &[0x11; 0x3000]);
        m.write(0x2_4000, &[0x22; 0x1000]);
        m.write(0x2_7000, &[0x33; 0x1000]);
        m.unmap(0x2_1000, 0x1000);
        m.unmap(0x2_4000, 0x1000);
        assert_eq!((m.kept, m.host_calls()), (2, 3));
        m.map(0x2_0000, 0x8000);
        assert_eq!(
            m.host_calls(),
            5,
            "pages 0x23 and 0x25 to 0x26, one call each"
        );
        assert_eq!(m.kept, 0);
        let b = m.bytes(0x2_0000, 0x8000);
        let page = |i: usize| &b[i * PAGE..(i + 1) * PAGE];
        assert!(page(0).iter().all(|&x| x == 0x11));
        assert!(page(2).iter().all(|&x| x == 0x11));
        assert!(page(7).iter().all(|&x| x == 0x33));
        for i in [1, 3, 4, 5, 6] {
            assert!(page(i).iter().all(|&x| x == 0), "page {i} reads zero");
        }
    }

    /// A small unmap across mapped, kept and unmapped pages keeps the mapped ones (the kept count
    /// grows by those alone) and leaves the others as they were; mapped again, the range reads
    /// zero, with only its unmapped page committed by a host call.
    #[test]
    fn a_small_unmap_across_mapped_kept_and_unmapped_pages() {
        let mut m = Mem::new();
        // Pages 0x30..0x36: mapped, kept, unmapped, mapped, mapped, kept.
        m.map(0x3_0000, 0x2000);
        m.map(0x3_3000, 0x3000);
        m.write(0x3_0000, &[0x44; 0x2000]);
        m.write(0x3_3000, &[0x55; 0x3000]);
        m.unmap(0x3_1000, 0x1000);
        m.unmap(0x3_5000, 0x1000);
        assert_eq!((m.kept, m.host_calls()), (2, 2));
        m.unmap(0x3_0000, 0x6000);
        assert_eq!((m.kept, m.host_calls()), (5, 2));
        assert!(!(0x30..0x36u32).any(|p| m.is_mapped(p << PAGE_BITS)));
        m.map(0x3_0000, 0x6000);
        assert_eq!(
            (m.kept, m.host_calls()),
            (0, 3),
            "page 0x32 alone committed"
        );
        assert!(m.bytes(0x3_0000, 0x6000).iter().all(|&b| b == 0));
    }

    /// An unmap of more than [`KEEP_SPAN`] pages hands them back to the system, with the kept
    /// pages among them, one host call for each run; mapped again they read zero.
    #[test]
    fn large_unmaps_hand_their_pages_back() {
        let mut m = Mem::new();
        let len = (KEEP_SPAN as u32 + 2) << PAGE_BITS;
        m.map(0x100_0000, len);
        m.set_u32(0x100_0000, 7);
        m.set_u32(0x100_3000, 8);
        m.set_u32(0x100_0000 + len - 4, 9);
        m.unmap(0x100_3000, 0x1000);
        assert_eq!((m.kept, m.host_calls()), (1, 1));
        // KEEP_SPAN + 1 mapped pages, and the kept one between them: one run.
        m.unmap(0x100_0000, len);
        assert_eq!((m.kept, m.host_calls()), (0, 2));
        assert!(!m.is_mapped(0x100_0000) && !m.is_mapped(0x100_0000 + len - 1));
        m.map(0x100_0000, len);
        assert_eq!(m.host_calls(), 3);
        assert_eq!(
            (
                m.u32(0x100_0000),
                m.u32(0x100_3000),
                m.u32(0x100_0000 + len - 4)
            ),
            (0, 0, 0)
        );
    }

    /// Kept pages never pass [`KEEP_MAX`]: the unmap that would keep more first hands back the
    /// oldest kept pages (here [`KEEP_BATCH`] of one run, one host call), then keeps its own.
    #[test]
    fn kept_pages_stay_under_the_limit() {
        let mut m = Mem::new();
        const AT: u32 = 0x0800_0000;
        let pages = KEEP_MAX as u32 + 2;
        m.map(AT, pages << PAGE_BITS);
        for i in 0..pages {
            m.set_u32(AT + (i << PAGE_BITS), i + 1);
        }
        for i in 0..KEEP_MAX as u32 {
            m.unmap(AT + (i << PAGE_BITS), 0x1000);
        }
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
        m.unmap(AT + ((KEEP_MAX as u32) << PAGE_BITS), 0x1000);
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - KEEP_BATCH + 1, 2));
        let first = (AT >> PAGE_BITS) as usize;
        assert_eq!(m.page_state(first + KEEP_BATCH - 1), UNMAPPED);
        assert_eq!(m.page_state(first + KEEP_BATCH), KEPT);
        assert!(m.is_mapped(AT + ((pages - 1) << PAGE_BITS)));
        m.check_pages();
        // The pages handed back are committed again in one call, the kept ones zeroed in place.
        m.map(AT, pages << PAGE_BITS);
        assert_eq!((m.kept, m.host_calls()), (0, 3));
        let batch = KEEP_BATCH as u32;
        for i in [0, batch - 1, batch, KEEP_MAX as u32 - 1, KEEP_MAX as u32] {
            assert_eq!(m.u32(AT + (i << PAGE_BITS)), 0, "page {i} reads zero");
        }
        assert_eq!(m.u32(AT + ((pages - 1) << PAGE_BITS)), pages);
        m.check_pages();
    }

    /// One-page unmaps past [`KEEP_MAX`] with the kept pages in one run (a window of pages
    /// sliding forward, as a pool's or a scrap heap's pages can) hand the oldest back
    /// [`KEEP_BATCH`] at a time: one host call per [`KEEP_BATCH`] unmaps, not one each (each
    /// call also interrupts the process's other running threads).
    #[test]
    fn a_window_sliding_past_the_limit_hands_back_kept_pages_in_batches() {
        let mut m = Mem::new();
        const AT: u32 = 0x3000_0000;
        const PAST: u32 = 4 * KEEP_BATCH as u32;
        let pages = KEEP_MAX as u32 + PAST;
        m.map(AT, pages << PAGE_BITS);
        for i in 0..KEEP_MAX as u32 {
            m.unmap(AT + (i << PAGE_BITS), 0x1000);
        }
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
        // (unmaps past the limit before it, host calls it made) for each unmap that made any.
        let mut calls = Vec::new();
        for i in 0..PAST {
            let before = m.host_calls();
            m.unmap(AT + ((KEEP_MAX as u32 + i) << PAGE_BITS), 0x1000);
            if m.host_calls() != before {
                calls.push((i, m.host_calls() - before));
            }
            assert!(m.kept <= KEEP_MAX);
        }
        let first_calls = &calls[..calls.len().min(8)];
        assert_eq!(
            calls.len(),
            4,
            "unmaps that made host calls: {first_calls:?}..."
        );
        let batches: Vec<(u32, u32)> = (0..4).map(|k| (k * KEEP_BATCH as u32, 1)).collect();
        assert_eq!(calls, batches);
        // The oldest pages went back, the newest KEEP_MAX are kept.
        let first = (AT >> PAGE_BITS) as usize;
        assert_eq!(m.page_state(first + PAST as usize - 1), UNMAPPED);
        assert_eq!(m.page_state(first + PAST as usize), KEPT);
        assert_eq!(m.kept, KEEP_MAX);
        m.check_pages();
    }

    /// With the kept pages scattered (every other page kept: 4096 runs), the unmap past
    /// [`KEEP_MAX`] hands back [`KEEP_BATCH_RUNS`] runs, a host call each (handing every kept
    /// page back made 4096 and took about 3 ms); each hand-back goes on from where the last
    /// stopped, the next kept pages round the space. One that goes over by more than those runs
    /// hold hands its own pages back instead, a host call per run of its range (it handed back
    /// a kept page a call, one per page it went over by).
    #[test]
    fn scattered_kept_pages_cost_an_unmap_a_bounded_hand_back() {
        let mut m = Mem::new();
        const AT: u32 = 0x2000_0000;
        let pages = 2 * KEEP_MAX as u32 + 2;
        m.map(AT, pages << PAGE_BITS);
        for i in 0..KEEP_MAX as u32 {
            m.unmap(AT + ((2 * i) << PAGE_BITS), 0x1000);
        }
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
        let page = |i: usize| (AT >> PAGE_BITS) as usize + i;
        let runs = KEEP_BATCH_RUNS;
        let calls = 1 + runs as u32;
        // One page over: the first KEEP_BATCH_RUNS kept pages go, pages 0 to 14.
        m.unmap(AT + ((pages - 1) << PAGE_BITS), 0x1000);
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - runs + 1, calls));
        for p in (0..2 * runs).step_by(2) {
            assert_eq!(m.page_state(page(p)), UNMAPPED, "page {p}");
        }
        assert_eq!(m.page_state(page(2 * runs)), KEPT);
        // The next seven one-page unmaps (pages 1 to 13) keep their pages without a host call.
        for p in 0..runs as u32 - 1 {
            m.unmap(AT + ((2 * p + 1) << PAGE_BITS), 0x1000);
        }
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, calls));
        // Pages 15 to 38: twelve mapped (the odd ones), so twelve over, more than the next
        // KEEP_BATCH_RUNS runs hold (the kept pages 16, 18, ... 30, one each). The range goes
        // back instead, its kept pages (the even ones) with it: one run, one call.
        let from = 2 * runs - 1;
        let hand = m.keep_hand;
        m.unmap(AT + ((from as u32) << PAGE_BITS), 24 << PAGE_BITS);
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX - 12, calls + 1));
        for p in from..from + 24 {
            assert_eq!(m.page_state(page(p)), UNMAPPED, "page {p}");
        }
        assert_eq!(m.page_state(page(from + 25)), KEPT);
        assert_eq!(
            m.keep_hand, hand,
            "no kept page outside the range handed back"
        );
        m.check_pages();
    }

    /// An unmap of up to [`KEEP_SPAN`] pages at [`KEEP_MAX`] makes at most [`KEEP_BATCH_RUNS`]
    /// host calls for the kept pages, however far it goes over. With the kept pages scattered
    /// (4096 runs), a 1024-page unmap (half of an 8 MB scrap heap, which the game decommits in
    /// one `VirtualFree`) made 1024 calls, one per page it went over by, and took 1-4 ms; now its
    /// own pages go back in one call. Where the next runs hold enough (here one run of kept pages
    /// that the hand reaches before the scattered ones), it hands those back and keeps its own.
    #[test]
    fn an_unmap_far_past_the_limit_makes_a_bounded_number_of_host_calls() {
        let mut m = Mem::new();
        const AT: u32 = 0x2000_0000;
        const HALF: u32 = 0x4000_0000;
        let half = KEEP_SPAN as u32;
        m.map(AT, (2 * KEEP_MAX as u32) << PAGE_BITS);
        for i in 0..KEEP_MAX as u32 {
            m.unmap(AT + ((2 * i) << PAGE_BITS), 0x1000);
        }
        assert_eq!((m.kept, m.host_calls()), (KEEP_MAX, 1));
        m.map(HALF, half << PAGE_BITS);
        for i in 0..half {
            m.set_u32(HALF + (i << PAGE_BITS), i + 1);
        }
        let before = m.host_calls();
        m.unmap(HALF, half << PAGE_BITS);
        assert_eq!((m.kept, m.host_calls() - before), (KEEP_MAX, 1));
        assert!(!m.is_mapped(HALF) && m.page_state((HALF >> PAGE_BITS) as usize) == UNMAPPED);
        m.check_pages();
        // Mapped again, its pages read zero (committed afresh, one call).
        m.map(HALF, half << PAGE_BITS);
        assert_eq!(m.host_calls() - before, 2);
        assert!((0..half).all(|i| m.u32(HALF + (i << PAGE_BITS)) == 0));
        // The first 1024 scattered kept pages mapped again, the same number kept in one run
        // below them, where the hand (still at page 0) comes first: the next unmap of the half
        // hands that run back in one call and keeps its own pages.
        let first = (AT >> PAGE_BITS) as usize;
        let run = 0x0800_0000;
        m.map(AT, (2 * half) << PAGE_BITS);
        m.map(run, half << PAGE_BITS);
        m.unmap(run, half << PAGE_BITS);
        assert_eq!((m.kept, m.keep_hand), (KEEP_MAX, 0));
        let before = m.host_calls();
        m.unmap(HALF, half << PAGE_BITS);
        assert_eq!((m.kept, m.host_calls() - before), (KEEP_MAX, 1));
        assert_eq!(m.page_state((run >> PAGE_BITS) as usize), UNMAPPED);
        assert_eq!(m.page_state((HALF >> PAGE_BITS) as usize), KEPT);
        assert_eq!(m.page_state(first + 2 * half as usize), KEPT);
        m.check_pages();
    }

    /// A hand-back whose run of kept pages ends at the last page of the space, short of
    /// [`KEEP_BATCH`] and with host calls to spare ([`KEEP_BATCH_RUNS`]), goes on from page 0.
    /// Its next look started at [`PAGES`], one group past the end of [`Mem::kept_groups`], and
    /// the unmap panicked (index out of bounds). The game can reach it: `units/platform.rs`
    /// takes a fixed reservation that ends at 4 GB, and a memory pool tries 16 MB slots up to
    /// 0xFF000000 and decommits single pages.
    #[test]
    fn a_hand_back_that_reaches_the_end_of_the_space_goes_on_from_its_start() {
        let mut m = Mem::new();
        const LOW: u32 = 0x0800_0000;
        let page = |a: u32| (a >> PAGE_BITS) as usize;
        // The last page of the space, then 4095 pages in one run at LOW: 4096 kept.
        m.map(0xffff_f000, 0x1000);
        m.unmap(0xffff_f000, 0x1000);
        let low_pages = KEEP_MAX as u32 - 1;
        m.map(LOW, low_pages << PAGE_BITS);
        for at in (0..low_pages).step_by(KEEP_SPAN) {
            let len = (low_pages - at).min(KEEP_SPAN as u32);
            m.unmap(LOW + (at << PAGE_BITS), len << PAGE_BITS);
        }
        assert_eq!(m.kept, KEEP_MAX);
        // Unmaps of 1000, 1000, 1000 and 1024 pages below LOW (behind the hand) each hand back
        // as many kept pages at LOW, one run a call, and keep their own: still 4096 kept.
        let behind = [
            (0x0100_0000, 1000),
            (0x0200_0000, 1000),
            (0x0300_0000, 1000),
            (0x0400_0000, 1024),
        ];
        for (at, pages) in behind {
            m.map(at, pages << PAGE_BITS);
            m.unmap(at, pages << PAGE_BITS);
        }
        assert_eq!(m.kept, KEEP_MAX);
        assert_eq!(m.keep_hand, page(LOW) + 4024);
        // 71 kept pages are left at LOW, then the last page of the space. A one-page unmap
        // hands back those 72 (two runs, the second ending at the end of the space), then goes
        // on round the space: the first 184 of the 1000 pages kept at 0x01000000.
        const SINGLE: u32 = 0x0500_0000;
        m.map(SINGLE, 0x1000);
        let before = m.host_calls();
        m.unmap(SINGLE, 0x1000);
        assert_eq!(m.host_calls() - before, 3);
        assert_eq!(m.kept, KEEP_MAX - KEEP_BATCH + 1);
        assert_eq!(m.page_state(page(LOW) + low_pages as usize - 1), UNMAPPED);
        assert_eq!(m.page_state(PAGES - 1), UNMAPPED);
        let wrapped = page(behind[0].0);
        assert_eq!(m.page_state(wrapped + 183), UNMAPPED);
        assert_eq!(m.page_state(wrapped + 184), KEPT);
        assert_eq!(m.keep_hand, wrapped + 184);
        m.check_pages();
    }

    /// The look for the next kept page ([`Mem::next_kept`]) goes round the space through the
    /// groups' bits: from any page it finds the first kept page at or after it, in its own group
    /// or a later one, and round from the start to the pages of its own group before it; a
    /// group whose kept pages are all mapped again loses its bit.
    #[test]
    fn the_look_for_the_next_kept_page_goes_round_the_space() {
        let mut m = Mem::new();
        let last = PAGES - 1;
        let kept = [5, 200, 240, 0x5_0000, last];
        for &p in &kept {
            m.map((p << PAGE_BITS) as u32, 0x1000);
            m.unmap((p << PAGE_BITS) as u32, 0x1000);
        }
        m.check_pages();
        let first_kept_from = |m: &Mem, from: usize| {
            (from..PAGES)
                .chain(0..from)
                .find(|&p| m.page_state(p) == KEPT)
                .expect("a kept page")
        };
        let froms = [
            0,
            5,
            6,
            63,
            64,
            199,
            201,
            241,
            0x4_ffff,
            0x5_0001,
            last - 64,
            last,
        ];
        for from in froms {
            assert_eq!(
                m.next_kept(from),
                first_kept_from(&m, from),
                "from {from:#x}"
            );
        }
        // From the end of the space (where a hand-back's run that ends at the last page leaves
        // its next look): round to the start.
        assert_eq!(m.next_kept(PAGES), first_kept_from(&m, 0));
        // Only pages 5 and 200 kept: from past them the look goes round the space.
        for &p in &kept[2..] {
            m.map((p << PAGE_BITS) as u32, 0x1000);
        }
        m.check_pages();
        assert_eq!(m.kept, 2);
        for (from, want) in [(201, 5), (6, 200), (0x8_0000, 5), (last, 5), (5, 5)] {
            assert_eq!(m.next_kept(from), want, "from {from:#x}");
        }
        // Page 200 alone: from just past it, round the space to it.
        m.map(5 << PAGE_BITS, 0x1000);
        assert_eq!(m.next_kept(201), 200);
        assert_eq!(m.next_kept(0), 200);
        assert_eq!(m.next_kept(PAGES), 200);
        m.check_pages();
    }

    /// The last page of a mapped range (its next page unmapped, so off the pair test) reads and
    /// writes every width at every offset that stays inside it, without touching the next page;
    /// a value that runs one byte further faults at the next page's first byte, a store after
    /// writing the bytes before it.
    #[test]
    fn the_last_page_of_a_range_reaches_its_last_word() {
        let mut m = Mem::new();
        m.map(0x7000, 0x1000);
        m.set_u64(0x7ff8, 0x0102_0304_0506_0708);
        m.set_u32(0x7ffc, 0xcafe_f00d);
        assert_eq!(m.u32(0x7ffc), 0xcafe_f00d);
        assert_eq!(m.u64(0x7ff8), 0xcafe_f00d_0506_0708);
        assert_eq!(m.u16(0x7ffe), 0xcafe);
        assert_eq!(m.u8(0x7fff), 0xca);
        assert_eq!(m.u32_in_page(0x7ffc), Some(0xcafe_f00d));
        assert_eq!(m.u32_in_page(0x7ffd), None);
        for a in 0x7ff0..0x8000u32 {
            m.set_u8(a, a as u8);
        }
        for a in 0x7ff0..0x8000u32 {
            let left = (0x8000 - a) as usize;
            let b = m.bytes(a, left as u32);
            assert_eq!(m.u8(a), b[0]);
            if left >= 2 {
                assert_eq!(m.u16(a), u16::from_le_bytes(b[..2].try_into().unwrap()));
            }
            if left >= 4 {
                assert_eq!(m.u32(a), u32::from_le_bytes(b[..4].try_into().unwrap()));
            }
            if left >= 8 {
                assert_eq!(m.u64(a), u64::from_le_bytes(b[..8].try_into().unwrap()));
            }
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0x7ffd)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00008000");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u64(0x7ff9)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00008000");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.set_u32(0x7ffe, 0x5566_7788)
        }));
        assert_eq!(panic_text(r), "write to unmapped memory at 00008000");
        assert_eq!(m.u16(0x7ffe), 0x7788);
    }

    /// The last page of the 4 GB space is an ordinary page: the fast path reads its last word,
    /// and a value that runs past its end wraps to address 0, as with the page table before.
    #[test]
    fn the_last_page_of_the_space_wraps_to_address_zero() {
        let mut m = Mem::new();
        m.map(0xffff_f000, 0x1000);
        m.set_u32(0xffff_fffc, 0x1122_3344);
        assert_eq!(m.u32(0xffff_fffc), 0x1122_3344);
        assert_eq!(m.u32_in_page(0xffff_fffc), Some(0x1122_3344));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.u32(0xffff_fffe)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00000000");
        m.map(0, 0x1000);
        m.set_u32(0xffff_fffe, 0xaabb_ccdd);
        assert_eq!(m.bytes(0xffff_fffe, 4), [0xdd, 0xcc, 0xbb, 0xaa]);
        assert_eq!(m.u16(0), 0xaabb);
        assert_eq!(m.u32(0xffff_fffe), 0xaabb_ccdd);
        m.unmap(0xffff_f000, 0x1000);
        assert!(!m.is_mapped(0xffff_ffff) && m.is_mapped(0));
    }

    /// A value across two pages mapped by separate calls reads and writes as its bytes do (the
    /// fast path takes it whole, the guest space being one block); `u32_in_page` reads it too.
    #[test]
    fn a_value_across_pages_mapped_apart() {
        let mut m = Mem::new();
        m.map(0x2_1000, 0x1000);
        m.map(0x2_0000, 0x1000);
        m.set_u64(0x2_0ffd, 0x8877_6655_4433_2211);
        assert_eq!(
            m.bytes(0x2_0ffd, 8),
            [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]
        );
        assert_eq!(m.u64(0x2_0ffd), 0x8877_6655_4433_2211);
        assert_eq!(m.u32(0x2_0ffe), 0x5544_3322);
        assert_eq!(m.u32_in_page(0x2_0ffe), Some(0x5544_3322));
        assert_eq!(m.u32_in_page(0x2_1000), Some(0x7766_5544));
        // Unmapping the second page leaves the word across the boundary to the slow path.
        m.unmap(0x2_1000, 0x1000);
        assert_eq!(m.u32_in_page(0x2_0ffe), None);
        assert_eq!(m.u32_in_page(0x2_0ffc), Some(0x3322_1100));
        m.map(0x2_1000, 0x1000);
        assert_eq!(m.u32(0x2_0ffe), 0x3322);
        m.write(0x2_0ffe, b"abc\0");
        assert_eq!(m.cstr(0x2_0ffe), b"abc");
    }

    /// Bulk accesses fault where they did before: a read or write at the first byte of the
    /// first unmapped page (a write after storing the bytes before it), a string that runs
    /// into an unmapped page at that page's first byte, a zeroing likewise after zeroing what
    /// lies before it.
    #[test]
    fn bulk_accesses_fault_at_the_first_unmapped_byte() {
        let mut m = Mem::new();
        m.map(0x4000, 0x2000);
        let mut buf = vec![0; 0x3000];
        assert_eq!(m.try_read(0x4800, &mut buf), Err(Fault(0x6000)));
        assert_eq!(m.try_read(0x3fff, &mut buf[..2]), Err(Fault(0x3fff)));
        assert_eq!(m.try_write(0x5ffe, &[1, 2, 3, 4]), Err(Fault(0x6000)));
        assert_eq!(m.bytes(0x5ffe, 2), [1, 2]);
        m.write(0x5ff0, &[b'x'; 0x10]);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.cstr(0x5ff8)));
        assert_eq!(panic_text(r), "read of unmapped memory at 00006000");
        m.set_u8(0x5ff4, 0);
        assert_eq!(m.cstr(0x5ff0), b"xxxx");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.zero(0x5ff0, 0x20)));
        assert_eq!(panic_text(r), "write to unmapped memory at 00006000");
        assert_eq!(m.bytes(0x5ff0, 0x10), [0; 0x10]);
    }

    /// A dropped `Mem` gives its 4 GB block of address space back: more `Mem`s are made and
    /// dropped here, one after another, than a Windows process's 128 TB could hold at once
    /// (32,768 blocks), each with a page in use.
    #[test]
    fn dropped_mems_give_their_address_space_back() {
        for i in 0..40_000u32 {
            let mut m = Mem::new();
            m.map(0x1000, 4);
            m.set_u32(0x1000, i);
            assert_eq!(m.u32(0x1000), i);
        }
    }

    /// A block a dropped [`Mem::new_reusing`] left for the thread's next one ([`SPARES`]) reads as
    /// a new one: no page mapped, and every byte the last one wrote zero again, a kept page's and those in
    /// another stretch of the table among them. The thread keeps [`SPARES_KEPT`] blocks and
    /// releases the rest; a plain [`Mem::new`]'s block is released.
    #[cfg(unix)]
    #[test]
    fn a_reused_block_holds_nothing_of_the_memory_before() {
        SPARES.with(|s| s.borrow_mut().clear());
        drop(Mem::new());
        assert!(
            SPARES.with(|s| s.borrow().is_empty()),
            "Mem::new keeps no block"
        );
        let mut m = Mem::new_reusing();
        let base = m.space.base;
        m.map(0x0100_0000, 0x3000);
        m.write(0x0100_0000, &[0xaa; 0x3000]);
        m.map(0x7000_0000, 0x1000);
        m.set_u32(0x7000_0ffc, 0xdead_beef);
        m.unmap(0x0100_1000, 0x1000);
        assert_eq!(m.kept, 1);
        drop(m);
        let mut m = Mem::new_reusing();
        assert_eq!(m.space.base, base, "the block is reused");
        assert!(m.mapped_pages().is_empty());
        for page in [0x0100_0000u32, 0x0100_1000, 0x0100_2000, 0x7000_0000] {
            // SAFETY: the page's table byte lies in the block, which `m` owns.
            let flag = unsafe { *m.space.flag((page >> PAGE_BITS) as usize) };
            assert_eq!(flag, UNMAPPED, "{page:08x} reads as never mapped");
        }
        m.check_pages();
        m.map(0x0100_0000, 0x3000);
        m.map(0x7000_0000, 0x1000);
        assert_eq!(m.bytes(0x0100_0000, 0x3000), [0; 0x3000]);
        assert_eq!(m.u32(0x7000_0ffc), 0);
        drop(m);
        let many: Vec<Mem> = (0..SPARES_KEPT + 2).map(|_| Mem::new_reusing()).collect();
        drop(many);
        assert_eq!(SPARES.with(|s| s.borrow().len()), SPARES_KEPT);
    }

    /// `Mem` stays `Send`, as it was with boxed pages (the thread host moves the engine between OS
    /// threads); not `Sync` until the thread host shares it (module documentation, "Threads").
    #[test]
    fn mem_is_send() {
        fn send<T: Send>() {}
        send::<Mem>();
    }

    /// The page table this module used before the flat block (one boxed page per slot), kept
    /// only to compare against in [`bench_random_word_access`].
    struct PagedMem {
        pages: Box<[Option<Box<[u8; PAGE]>>; PAGES]>,
        store_diag: bool,
    }

    #[cold]
    #[inline(never)]
    fn paged_slow(a: u32) -> u32 {
        panic!("the benchmark left its pages at {a:08x}")
    }

    impl PagedMem {
        fn new() -> Self {
            let mut pages = Vec::with_capacity(PAGES);
            pages.resize_with(PAGES, || None);
            PagedMem {
                pages: pages.into_boxed_slice().try_into().expect("PAGES slots"),
                // Not known to the compiler, as `Mem`'s is not: each store tests it.
                store_diag: std::hint::black_box(false),
            }
        }

        fn map(&mut self, addr: u32, len: u32) {
            for p in (addr >> PAGE_BITS)..=((addr + len - 1) >> PAGE_BITS) {
                self.pages[p as usize].get_or_insert_with(|| Box::new([0; PAGE]));
            }
        }

        fn unmap(&mut self, addr: u32, len: u32) {
            for p in (addr >> PAGE_BITS)..((addr + len) >> PAGE_BITS) {
                self.pages[p as usize] = None;
            }
        }

        /// What `units/platform.rs` did for each page it committed before the flat block: map
        /// the page, then write 4 KiB of zeros over it.
        fn commit_page(&mut self, page: u32) {
            self.map(page, PAGE as u32);
            let p = self.pages[(page >> PAGE_BITS) as usize].as_deref_mut();
            p.expect("mapped")
                .copy_from_slice(std::hint::black_box(&[0; PAGE]));
        }

        #[inline(always)]
        fn u32(&self, a: u32) -> u32 {
            let off = (a as usize) & (PAGE - 1);
            if off <= PAGE - 4 {
                if let Some(p) = self.pages[(a >> PAGE_BITS) as usize].as_deref() {
                    let mut b = [0; 4];
                    b.copy_from_slice(&p[off..off + 4]);
                    return u32::from_le_bytes(b);
                }
            }
            paged_slow(a)
        }

        #[inline(always)]
        fn set_u32(&mut self, a: u32, v: u32) {
            if self.store_diag {
                paged_slow(a);
            }
            let off = (a as usize) & (PAGE - 1);
            if off <= PAGE - 4 {
                if let Some(p) = self.pages[(a >> PAGE_BITS) as usize].as_deref_mut() {
                    p[off..off + 4].copy_from_slice(&v.to_le_bytes());
                    return;
                }
            }
            paged_slow(a);
        }
    }

    /// Not a check: what the game's `VirtualAlloc(MEM_COMMIT)` and `VirtualFree(MEM_DECOMMIT)`
    /// cost through `units/platform.rs`, in three versions: the page table before the flat block
    /// (`paged`: a boxed page each, mapped and zeroed page by page), the flat block handing every
    /// page back as it is unmapped and committing it afresh, page by page (`hand back`: the
    /// first version of the flat block), and the flat block as it is now (`now`: one call per
    /// run, small unmaps kept). Two patterns: one page committed, written and decommitted, over
    /// 64 pages in turn (a memory pool's pages), and a scrap heap growing from 64 KB to 1 MB by
    /// doubling, one word written in each page, and shrinking back by halving. Each with the
    /// process otherwise idle and with three other threads busy (as the viewer has: a decommit
    /// then has to interrupt them). Run with `cargo test --release -p engine-core --lib
    /// mem::tests::bench_commit_and_decommit -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bench_commit_and_decommit() {
        use std::hint::black_box;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Instant;
        const BASE: u32 = 0x0400_0000;
        const P: u32 = PAGE as u32;
        // The scrap heap's sizes: grown 64 KB -> 1 MB by doubling, then shrunk back by halving.
        const SIZES: [u32; 5] = [0x1_0000, 0x2_0000, 0x4_0000, 0x8_0000, 0x10_0000];

        /// Best of five, in nanoseconds per round of `f`.
        fn best(rounds: u32, f: &mut dyn FnMut()) -> f64 {
            (0..5)
                .map(|_| {
                    let t = Instant::now();
                    for _ in 0..rounds {
                        f();
                    }
                    t.elapsed().as_secs_f64() * 1e9 / rounds as f64
                })
                .fold(f64::INFINITY, f64::min)
        }

        let pool_paged = |m: &mut PagedMem| {
            for i in 0..64 {
                let page = BASE + i * P;
                m.commit_page(page);
                m.set_u32(page + 8, i);
                m.unmap(page, P);
            }
        };
        let pool_hand_back = |m: &mut Mem| {
            for i in 0..64 {
                let page = BASE + i * P;
                m.map(page, P);
                m.zero(page, P);
                m.set_u32(page + 8, i);
                let p = (page >> PAGE_BITS) as usize;
                m.hand_back(p, p + 1);
            }
        };
        let pool_now = |m: &mut Mem| {
            for i in 0..64 {
                let page = BASE + i * P;
                m.map(page, P);
                m.set_u32(page + 8, i);
                m.unmap(page, P);
            }
        };
        // The scrap heap's first 64 KB stay committed (mapped below, before the rounds).
        const HEAP: u32 = 0x0800_0000;
        let scrap_paged = |m: &mut PagedMem| {
            for w in SIZES.windows(2) {
                for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                    m.commit_page(page);
                    m.set_u32(page, page);
                }
            }
            for w in SIZES.windows(2).rev() {
                m.unmap(HEAP + w[0], w[1] - w[0]);
            }
        };
        let scrap_hand_back = |m: &mut Mem| {
            for w in SIZES.windows(2) {
                for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                    m.map(page, P);
                    m.zero(page, P);
                    m.set_u32(page, page);
                }
            }
            for w in SIZES.windows(2).rev() {
                for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                    let p = (page >> PAGE_BITS) as usize;
                    m.hand_back(p, p + 1);
                }
            }
        };
        let scrap_now = |m: &mut Mem| {
            for w in SIZES.windows(2) {
                m.map(HEAP + w[0], w[1] - w[0]);
                for page in (HEAP + w[0]..HEAP + w[1]).step_by(PAGE) {
                    m.set_u32(page, page);
                }
            }
            for w in SIZES.windows(2).rev() {
                m.unmap(HEAP + w[0], w[1] - w[0]);
            }
        };

        let stop = AtomicBool::new(false);
        for busy in [0, 3] {
            std::thread::scope(|s| {
                for _ in 0..busy {
                    s.spawn(|| {
                        let mut n = 0u64;
                        while !stop.load(Ordering::Relaxed) {
                            n = black_box(n.wrapping_add(1));
                        }
                    });
                }
                for round in 0..3 {
                    let mut paged = PagedMem::new();
                    let mut flat = Mem::new();
                    paged.map(HEAP, SIZES[0]);
                    flat.map(HEAP, SIZES[0]);
                    let a = best(200, &mut || pool_paged(black_box(&mut paged)));
                    let b = best(200, &mut || pool_hand_back(black_box(&mut flat)));
                    let c = best(200, &mut || pool_now(black_box(&mut flat)));
                    println!(
                        "{busy} busy threads, round {round}: one page committed, written and \
                         decommitted, ns per page: paged {:.0}, hand back {:.0}, now {:.0}",
                        a / 64.0,
                        b / 64.0,
                        c / 64.0
                    );
                    let a = best(50, &mut || scrap_paged(black_box(&mut paged)));
                    let b = best(50, &mut || scrap_hand_back(black_box(&mut flat)));
                    let c = best(50, &mut || scrap_now(black_box(&mut flat)));
                    println!(
                        "{busy} busy threads, round {round}: scrap heap 64 KB -> 1 MB -> 64 KB, \
                         us per cycle: paged {:.0}, hand back {:.0}, now {:.0}",
                        a / 1e3,
                        b / 1e3,
                        c / 1e3
                    );
                }
                stop.store(true, Ordering::Relaxed);
            });
            stop.store(false, Ordering::Relaxed);
        }
    }

    /// Not a check: nanoseconds per access of random 4-byte loads, random 4-byte stores and a
    /// chain of dependent loads (each address read from the word before), on the flat block and
    /// on the page table it replaced, over working sets of 1 MB and 64 MB. Run with
    /// `cargo test --release -p engine-core --lib mem::tests::bench_random_word_access --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bench_random_word_access() {
        use std::hint::black_box;
        use std::time::Instant;
        const BASE: u32 = 0x2000_0000;
        const ACCESSES: usize = 1 << 23;
        let mut x = 0x9e37_79b9u32;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        for set in [1u32 << 20, 64 << 20] {
            let mut flat = Mem::new();
            let mut paged = PagedMem::new();
            flat.map(BASE, set);
            paged.map(BASE, set);
            // Both where the compiler cannot follow them (as `flat` is, handed to functions it
            // does not inline), so the loops below reload their fields alike.
            black_box(&mut flat);
            black_box(&mut paged);
            let words = (set / 4) as usize;
            let addrs: Vec<u32> = (0..ACCESSES)
                .map(|_| BASE + ((next() % set) & !3))
                .collect();
            // One cycle through every word of the set in a random order, for the chain.
            let mut order: Vec<u32> = (0..words as u32).map(|w| BASE + w * 4).collect();
            for i in (1..words).rev() {
                order.swap(i, next() as usize % (i + 1));
            }
            for i in 0..words {
                let to = order[(i + 1) % words];
                flat.set_u32(order[i], to);
                paged.set_u32(order[i], to);
            }
            let best = |f: &mut dyn FnMut() -> u32| {
                (0..5)
                    .map(|_| {
                        let t = Instant::now();
                        black_box(f());
                        t.elapsed().as_secs_f64() * 1e9 / ACCESSES as f64
                    })
                    .fold(f64::INFINITY, f64::min)
            };
            // Three rounds, each variant right after the other, so a move of the thread to
            // another kind of core (this machine has two) shows as a round apart.
            for round in 0..3 {
                let flat_load = best(&mut || addrs.iter().fold(0u32, |s, &a| s ^ flat.u32(a)));
                let paged_load = best(&mut || addrs.iter().fold(0u32, |s, &a| s ^ paged.u32(a)));
                let flat_chain = best(&mut || (0..ACCESSES).fold(BASE, |a, _| flat.u32(a)));
                let paged_chain = best(&mut || (0..ACCESSES).fold(BASE, |a, _| paged.u32(a)));
                // Stores write the address back, so the chain stays intact for the next set.
                let flat_store = best(&mut || {
                    for &a in &addrs {
                        flat.set_u32(a, black_box(flat.u32(a)));
                    }
                    0
                });
                let paged_store = best(&mut || {
                    for &a in &addrs {
                        paged.set_u32(a, black_box(paged.u32(a)));
                    }
                    0
                });
                println!(
                    "{} MB set, round {round}, ns per access: random load {flat_load:.2} flat, \
                     {paged_load:.2} paged; dependent load {flat_chain:.2} flat, {paged_chain:.2} \
                     paged; random load and store {flat_store:.2} flat, {paged_store:.2} paged",
                    set >> 20
                );
            }
        }
    }
}
